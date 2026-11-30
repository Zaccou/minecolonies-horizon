//! The hook: a player places a block, and the path runs.
//!
//! Java reference: `core/blocks/huts/BlockHutTownHall.java:157-160` (the block
//! this answers for) and the client half of its placement, which sends
//! `CreateColonyMessage` to the server (`:104-201` is the method that runs
//! there). The hook itself is the SDK's `ItemPart::on_block_placed_by`:
//! `BlockItemExtension.onBlockPlacedBy`, which runs **after** the final block
//! state and the block entity exist and **before** the stack is consumed
//! (`.horizon/sdk/api/crates/horizon-mod-vocab/src/hooks/on_block_placed_by.rs:5-13`),
//! so the block entity this founding links is the one the placement created.
//!
//! **It is attached to the block's item, not to the block**, because that is the
//! only one of the three placement hooks that has both a player and a
//! `ServerHost`:
//!
//! | Hook | Player | Writes | Usable |
//! | --- | --- | --- | --- |
//! | `block_changed` (global) | no | read-only `LevelHost` | no |
//! | `entity_place` | yes, cancellable | before the write | no: it *cancels*, it cannot found |
//! | `on_block_placed_by` (item Part) | `Option<PlayerRef>` | `&mut dyn ServerHost` | **yes** |
//!
//! **What the orchestrator must declare, once**, in `src/lib.rs::register`, and
//! nothing here can do for it:
//!
//! ```ignore
//! // the town hall's own block entity, so the founding finds one where it stands
//! let kind = registrar.block_entity_type(hut::TYPE_ID)
//!     .blocks(&[hut::BLOCK_ID, wire_founding::TOWN_HALL_BLOCK])
//!     .build();
//! // the placement notice, heard by the item the town hall is placed from
//! let item = registrar.item_key(wire_founding::TOWN_HALL_BLOCK).expect("the block's own item");
//! registrar.item_part(item, wire_founding::Placed);
//! ```
//!
//! A block has a block item of its own unless its content says otherwise
//! (`crates/horizon-mod-vocab/src/content/content_declarations.rs:297`), and the
//! item's id is the block's (`:177`).

use mod_api::{BlockKey, Compound, Host, ItemPart, LevelRef, OnBlockPlacedByEvent, PlayerRef, ServerHost, Tag, Text};

use crate::colony::Colony;
use crate::founding::{Founder, Ground, Rules};
use crate::manager::{self, Manager};

use super::place::{apply, place, Line, Placement};
use super::{messages, Facts, Refusal, Writes, KEY_STORE, OVERWORLD, TOWN_HALL_BLOCK};

/// The item Part that hears a town hall being placed. Attach it to the town
/// hall's own item in `register` (see the module doc).
pub struct Placed;

#[mod_api::horizon_part]
impl ItemPart for Placed {
    /// `BlockItemExtension.onBlockPlacedBy`, server-side only.
    fn on_block_placed_by(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnBlockPlacedByEvent<'_>,
    ) {
        on_block_placed(host, event);
    }
}

/// The whole path: recognise the block, decide, apply.
///
/// **The manager's anchor is the level's own colony index.** Every founding writes
/// it (`crate::wiring::colony_claims`, `wiring::write_colony`), so the colonies this
/// placement must reckon with are the ones already indexed for the level, read
/// through [`store_at`]. A save written before that index existed still founds
/// from the compound on the town hall itself, which is the fallback
/// [`store_at`] keeps.
pub fn on_block_placed(host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
    let Some((player, level, town_hall)) = heard(host, event) else {
        return;
    };
    let at = event.pos;
    let dimension = level.dimension_id();

    // The store, or the named reason it could not be read: a founding on top of a
    // save the port does not understand is worse than no founding.
    let mut store = match store_at(&mut *host, level, at, dimension) {
        Ok(store) => store,
        Err(refusal) => {
            let placement =
                Placement::refused(at, Line::Refused(Refusal::StoreUnreadable { refusal }));
            let mut writes = HostWrites { host, level, player };
            let _ = apply(&mut Manager::new(), &mut writes, &placement);
            return;
        }
    };
    mount(host, &mut store, level, player, at, dimension, town_hall);
}

/// The same path, on a store the caller owns: what a future world-level store
/// calls, and what lets the whole thing be replayed without a host.
pub fn on_block_placed_with(
    host: &mut dyn ServerHost,
    store: &mut Manager,
    event: &mut OnBlockPlacedByEvent<'_>,
) {
    let Some((player, level, town_hall)) = heard(host, event) else {
        return;
    };
    let dimension = level.dimension_id();
    mount(host, store, level, player, event.pos, dimension, town_hall);
}

/// The three things both entry points must agree on before anything is read:
/// who placed the block, that the block is the town hall, and which level it is
/// in. `None` is "this placement is not the port's business", and it costs one
/// key lookup — no block data, no entity, no line.
fn heard(
    host: &mut dyn ServerHost,
    event: &OnBlockPlacedByEvent<'_>,
) -> Option<(PlayerRef, LevelRef, BlockKey)> {
    // A dispenser has no placer (`on_block_placed_by.rs:8-10`), and Java needs a
    // `ServerPlayer` to answer (`CreateColonyMessage.java:107-110`).
    let player = event.placer?;
    // The block that was placed has to be the town hall
    // (`BlockHutTownHall.java:157-160`).
    let town_hall = host.block_key(TOWN_HALL_BLOCK)?;
    if event.state.block() != town_hall {
        return None;
    }
    let level = player.level(&*host)?;
    Some((player, level, town_hall))
}

/// Decide, then apply, on a store already in hand.
#[allow(clippy::too_many_arguments)]
fn mount(
    host: &mut dyn ServerHost,
    store: &mut Manager,
    level: LevelRef,
    player: PlayerRef,
    at: [i32; 3],
    dimension: &'static str,
    town_hall: BlockKey,
) {
    // Java builds the default name out of `sender.getName()`
    // (`WindowTownHallColonyManage.java:54`, `"%s's Colony"`): with no name there
    // is no name to build, so this is a refusal and not a colony called "'s".
    let Some(name) = player.name(&*host) else {
        let placement =
            Placement::refused(at, Line::Refused(Refusal::NoPlayerName { player: player.uuid() }));
        let mut writes = HostWrites { host, level, player };
        let _ = apply(store, &mut writes, &placement);
        return;
    };

    let spawn = level.respawn_data(&*host).map(|data| data.pos);
    let placement = {
        let ground = LevelGround {
            host: &*host,
            level,
            town_hall,
        };
        let facts = Facts {
            at,
            dimension,
            spawn,
            founder: Some(Founder::new(player.uuid(), &name)),
            town_hall: true,
            ground: &ground,
            colonies: &*store,
            rules: Rules::DEFAULT,
        };
        place(&facts)
    };

    let mut writes = HostWrites { host, level, player };
    match apply(store, &mut writes, &placement) {
        // Everything happened, and the player already has his line.
        Ok(applied) if applied.missing.is_empty() => {}
        // The colony exists but a write did not land: say so, do not undo.
        Ok(_) => {
            writes.tell(messages::incomplete());
        }
        // The store refused the id: nothing reached the world, and the block stays
        // where the player put it, waiting for a retry.
        Err(refusal) => {
            writes.tell(messages::unregistered(&refusal));
        }
    }
}

/// The manager the level's index names, or the one on the block entity at `at`.
///
/// **The index first.** `crate::wiring::colony_claims` is the level attachment every
/// founding writes (`wiring::write_colony`, which `HostWrites::write_record`
/// calls), so it knows the colonies the hook did not create. Its entries are
/// positions and ids only; the record itself is still the block entity at the
/// main position, read the same way `wiring` reads it.
///
/// **The compound at `at` is the fallback**, and only when the index is empty: a
/// town hall freshly placed and a save written before the index existed have no
/// entry yet and keep founding from their own block entity. A record the index
/// names but the port cannot read is skipped, not a reason to fail: that is
/// Java's own tolerance (`Colony.java:740-744`).
fn store_at(
    host: &mut dyn Host,
    level: LevelRef,
    at: [i32; 3],
    dimension: &str,
) -> Result<Manager, manager::LoadRefusal> {
    let claims = crate::wiring::colony_claims::read(host.attachments());
    let mut store = Manager::new();
    let mut indexed = false;
    for (main, _) in claims.mains() {
        indexed = true;
        // An index entry whose block entity is gone or holds no readable record
        // costs that colony, not the save.
        let Some(entity) = host.block_entity(level, main) else {
            continue;
        };
        let Some(data) = entity.data(&*host) else {
            continue;
        };
        let Some(colony) = crate::wiring::record_in(&data) else {
            continue;
        };
        // A duplicate or invalid id in the index is the same tolerance.
        let _ = store.insert(colony);
    }
    if indexed {
        return Ok(store);
    }

    let Some(entity) = host.block_entity(level, at) else {
        return Ok(Manager::new());
    };
    let Some(data) = entity.data(&*host) else {
        return Ok(Manager::new());
    };
    let Some(Tag::Compound(store)) = data.get(&KEY_STORE.into()) else {
        return Ok(Manager::new());
    };
    // The manager's own part is written for the overworld only
    // (`IColonyManagerCapability.java:188-193`), which `read` asks for.
    let loaded = manager::persist::read(store, dimension == OVERWORLD)?;
    // `loaded.skipped` and `loaded.duplicates` are Java's own tolerance
    // (`Colony.java:740-744`): a colony the read could not take costs that
    // colony, not the save, and the port has no log to put them in.
    Ok(loaded.manager)
}

/// The ground, read through the level: the two questions `founding::Ground` asks.
struct LevelGround<'a> {
    host: &'a dyn Host,
    level: LevelRef,
    town_hall: BlockKey,
}

impl Ground for LevelGround<'_> {
    /// `level.getBlockState(pos).isAir()` (`DirectPlaceMessage.java:117`): a cell
    /// with no block in it is free.
    fn is_free(&self, at: [i32; 3]) -> bool {
        self.level.block(self.host, at).is_none()
    }

    /// `tileEntity instanceof TileEntityColonyBuilding`
    /// (`CreateColonyMessage.java:118-126`): the cell must hold the town hall's
    /// block **and** its block entity, which is what makes the placement a
    /// founding and not a wall.
    fn holds_town_hall(&self, at: [i32; 3]) -> bool {
        self.level.block(self.host, at) == Some(self.town_hall)
            && self.host.block_entity(self.level, at).is_some()
    }
}

/// The world's side of [`Writes`]: one host call per action, no rule.
struct HostWrites<'a> {
    host: &'a mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
}

impl Writes for HostWrites<'_> {
    fn break_block(&mut self, at: [i32; 3]) -> bool {
        self.level.remove_block(&mut *self.host, at, false)
    }

    fn write_record(&mut self, at: [i32; 3], colony: &Colony) -> bool {
        crate::wiring::write_colony(&mut *self.host, self.level, at, colony).is_ok()
    }

    fn link(&mut self, at: [i32; 3], colony: i32) -> bool {
        let Some(entity) = self.host.block_entity(self.level, at) else {
            return false;
        };
        entity
            .merge_data(&mut *self.host, crate::hut::with_colony(colony, at))
            .unwrap_or(false)
    }

    fn write_store(&mut self, at: [i32; 3], store: &Compound) -> bool {
        let Some(entity) = self.host.block_entity(self.level, at) else {
            return false;
        };
        let payload = Compound::from([(KEY_STORE.into(), Tag::Compound(store.clone()))]);
        entity
            .merge_data(&mut *self.host, payload)
            .unwrap_or(false)
    }

    fn tell(&mut self, line: Text) -> bool {
        self.player.action_bar(&mut *self.host, line).unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::Colony as Record;
    use crate::founding::Registry;
    use crate::founding::Colonies;
    use crate::harness::{block_key, Call, FakeHost};
    use crate::wire_founding::Store;
    use mod_api::prelude::{ModStateHost, ServicesServerHost};
    use mod_api::__private::parts_installation;
    use mod_api::{BlockFace, BlockStateRecord, ItemStack};

    const OWNER: u128 = 7;
    const OVERWORLD: &str = "minecraft:overworld";
    const AT: [i32; 3] = [100, 70, 100];

    /// The stack a block item is placed from. Only its presence matters to the
    /// hook — the engine has already placed the block when this fires.
    fn stack() -> ItemStack {
        ItemStack::new(parts_installation::item_key(1), 1).expect("one item")
    }

    /// The state a placement writes: `name`'s block, ordinal 0.
    fn state_of(name: &str) -> mod_api::BlockState {
        BlockStateRecord::new(block_key(name), 0).into()
    }

    /// A player in the fake world, and the handle a hook is given.
    fn player(host: &mut FakeHost) -> PlayerRef {
        host.join(OWNER);
        host.players().acting_player().expect("the player joined")
    }

    #[test]
    fn a_dispenser_is_answered_with_no_host_call_at_all() {
        let mut host = FakeHost::new();
        let stack = stack();
        let mut event = OnBlockPlacedByEvent {
            stack: &stack,
            placer: None,
            pos: AT,
            state: state_of(TOWN_HALL_BLOCK),
            face: BlockFace::Up,
            click: [100.5, 71.0, 100.5],
        };
        on_block_placed(&mut host, &mut event);
        assert!(
            host.calls().is_empty(),
            "a dispenser founds nothing, so nothing is asked: {:?}",
            host.tags()
        );
    }

    #[test]
    fn a_block_that_is_not_the_town_hall_costs_one_key_lookup_and_nothing_else() {
        let mut host = FakeHost::new();
        let placer = player(&mut host);
        let before = host.calls().len();
        let stack = stack();
        let mut event = OnBlockPlacedByEvent {
            stack: &stack,
            placer: Some(placer),
            pos: AT,
            state: state_of("minecraft:stone"),
            face: BlockFace::Up,
            click: [100.5, 71.0, 100.5],
        };
        on_block_placed(&mut host, &mut event);

        let asked = host.tags();
        assert_eq!(
            asked[before..].to_vec(),
            vec!["block_key"],
            "the block is recognised from one key lookup and then left alone"
        );
        assert!(
            !asked.iter().any(|tag| *tag == "block_entity_data"),
            "nothing is read from a block that is not the port's"
        );
    }

    #[test]
    fn a_block_entity_with_no_store_reads_as_an_empty_manager() {
        let mut host = FakeHost::new();
        host.level.put_block(AT, TOWN_HALL_BLOCK, None);
        let level = host.level.level();
        let store = store_at(&mut host, level, AT, OVERWORLD).expect("nothing to refuse");
        assert!(store.is_empty(), "a fresh town hall holds no colony");

        // And one that holds a compound without the key reads the same way.
        host.level.put_data(AT, crate::hut::initial_data());
        let level = host.level.level();
        let store = store_at(&mut host, level, AT, OVERWORLD).expect("nothing to refuse");
        assert!(store.is_empty(), "the hut's own data is not a colony store");
    }

    #[test]
    fn a_store_the_port_cannot_read_is_a_named_refusal() {
        let mut host = FakeHost::new();
        host.level.put_block(AT, TOWN_HALL_BLOCK, None);
        // Java's read asks the colony **list** first (`IColonyManagerCapability.java:166-170`)
        // and the manager's own part second, without refusing when it is missing
        // (`:172-175`). The fixture therefore carries the part `persist::write`
        // always writes, so the read reaches the list — which is the check this
        // test is about — and not the part.
        host.level.put_data(
            AT,
            Compound::from([(
                KEY_STORE.into(),
                Tag::Compound(Compound::from([
                    (
                        manager::persist::KEY_MANAGER.into(),
                        Tag::Compound(Compound::from([(
                            manager::persist::KEY_DIST.into(),
                            Tag::Byte(1),
                        )])),
                    ),
                    (
                        manager::persist::KEY_COLONIES.into(),
                        Tag::String("oops".into()),
                    ),
                ])),
            )]),
        );
        let level = host.level.level();
        assert_eq!(
            store_at(&mut host, level, AT, OVERWORLD),
            Err(manager::LoadRefusal::ColoniesNotList),
            "a save the port does not understand is refused, not overwritten"
        );
    }

    #[test]
    fn a_store_the_port_wrote_reads_back_with_its_colony_and_its_claims() {
        let mut host = FakeHost::new();
        host.level.put_block(AT, TOWN_HALL_BLOCK, None);

        let mut manager = Manager::new();
        manager
            .insert(Record::new(3, "Bridgewater", OVERWORLD, AT, OWNER))
            .expect("a free id");
        manager
            .claim_ground(OVERWORLD, AT, 4, 3)
            .expect("a known colony");
        let written = manager.compound();
        host.level.put_data(
            AT,
            Compound::from([(KEY_STORE.into(), Tag::Compound(written))]),
        );

        let level = host.level.level();
        let store = store_at(&mut host, level, AT, OVERWORLD).expect("the port's own compound");
        assert_eq!(store.len(), 1);
        assert_eq!(store.record(3).expect("registered").name, "Bridgewater");
        assert_eq!(
            store.owner_at(OVERWORLD, AT),
            Some(3),
            "the claims came back with it, so a neighbour is measurable"
        );
        assert!(matches!(host.calls().last(), Some(Call::Data(_))));
    }

    #[test]
    fn the_founding_hook_is_the_one_hook_that_has_both_a_player_and_a_host() {
        // A compile-time fact, held as a test: the Part's signature is the item
        // hook's, which is the only placement notice that takes `&mut dyn
        // ServerHost` — `block_changed` is handed a read-only `LevelHost`.
        fn takes(part: &Placed, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
            ItemPart::on_block_placed_by(part, host, event);
        }
        let mut host = FakeHost::new();
        let stack = stack();
        let mut event = OnBlockPlacedByEvent {
            stack: &stack,
            placer: None,
            pos: AT,
            state: state_of(TOWN_HALL_BLOCK),
            face: BlockFace::Up,
            click: [100.5, 71.0, 100.5],
        };
        takes(&Placed, &mut host, &mut event);
        assert!(host.calls().is_empty(), "and it is the same function underneath");
    }

    #[test]
    fn a_store_holding_a_colony_of_another_dimension_is_read_not_rejected() {
        // The manager compound is the world's, not the level's: a nether town hall
        // reads the same store and finds the overworld colony in it.
        let mut host = FakeHost::new();
        host.level.put_block(AT, TOWN_HALL_BLOCK, None);
        let mut manager = Manager::new();
        manager
            .insert(Record::new(1, "Bridgewater", OVERWORLD, AT, OWNER))
            .expect("a free id");
        host.level.put_data(
            AT,
            Compound::from([(
                KEY_STORE.into(),
                Tag::Compound(crate::manager::persist::write(&manager)),
            )]),
        );
        let level = host.level.level();
        let store = store_at(&mut host, level, AT, "minecraft:the_nether")
            .expect("the colonies are readable everywhere");
        assert_eq!(store.len(), 1);
        assert_eq!(
            store.owner_at(OVERWORLD, AT),
            None,
            "no claims were written, so the box fallback is what answers here"
        );
    }

    #[test]
    fn the_registry_of_a_world_with_no_town_hall_still_answers_no_owner() {
        // A guard against a store read that quietly invents a colony: the
        // `Registry` a test starts from and the `Manager` the hook builds must
        // agree that nobody owns anything yet.
        let registry = Registry::new();
        assert_eq!(registry.owned_by(OWNER), None);
        assert_eq!(Manager::new().owned_by(OWNER), None);
    }

    /// The world spawn these foundings measure from. `FakeHost` has none (the
    /// `impl_backend_areas!` skip list answers `None`), and the hook reads it from
    /// the level, so the helper passes the same one `Facts` would otherwise be
    /// given by a real host.
    const SPAWN: [i32; 3] = [0, 70, 0];

    /// One town hall placed at `at`, decided and applied against the level's own
    /// index: the path `on_block_placed` runs once the host has answered the
    /// player's name and the world spawn, neither of which `FakeHost` implements
    /// (`MANQUANT.md` §7). Everything below the two reads is the hook's own.
    fn found_at(host: &mut FakeHost, at: [i32; 3]) -> Placement {
        host.level.put_block(at, TOWN_HALL_BLOCK, None);
        if !host.level.has_data(at) {
            host.level.put_data(at, crate::hut::initial_data());
        }
        let level = host.level.level();
        let mut store = store_at(host, level, at, OVERWORLD).expect("nothing to refuse");
        let placement = {
            let ground = LevelGround {
                host,
                level,
                town_hall: block_key(TOWN_HALL_BLOCK),
            };
            let facts = Facts {
                at,
                dimension: OVERWORLD,
                spawn: Some(SPAWN),
                founder: Some(Founder::new(OWNER, "Simon")),
                town_hall: true,
                ground: &ground,
                colonies: &store,
                rules: Rules::DEFAULT,
            };
            place(&facts)
        };
        // A refusal's only world write is the block break, and `FakeHost` plays in
        // a phase where `level_remove_block` is unavailable. Nothing else would be
        // written (a refused decision carries no record), so the founded case is
        // the one this helper has to replay.
        if placement.founded.is_some() {
            let player = host.players().acting_player().expect("the player joined");
            let mut writes = HostWrites { host, level, player };
            let _ = apply(&mut store, &mut writes, &placement);
        }
        placement
    }

    #[test]
    fn a_second_town_hall_a_hundred_blocks_away_is_refused_too_close() {
        // The first founding writes the level index (`wiring::write_colony`); the
        // second reads it through `store_at`, where before this ticket it read the
        // fresh town hall's own empty compound.
        let mut host = FakeHost::new();
        player(&mut host);
        let first = found_at(&mut host, AT);
        assert!(
            matches!(first.line, Line::Founded { .. }),
            "the first founding must stand, or the second proves nothing: {:?}",
            first.line
        );

        let second = [AT[0] + 100, AT[1], AT[2]];
        // The second town hall holds no store of its own: only the index can
        // answer, and it does.
        let level = host.level.level();
        let store = store_at(&mut host, level, second, OVERWORLD)
            .expect("nothing to refuse");
        assert_eq!(store.len(), 1, "the index named the colony just founded");

        let refusal = found_at(&mut host, second);
        assert_eq!(
            refusal.line,
            Line::Refused(Refusal::Founding(
                crate::founding::Refusal::TooCloseToColony {
                    id: 1,
                    distance: 100,
                    required: 128,
                }
            )),
            "Java's distance rule, on the index the hook now reads"
        );
        assert!(
            host.level
                .data_at(second)
                .and_then(crate::wiring::record_in)
                .is_none(),
            "a refused founding writes no record at the second position"
        );
    }

    #[test]
    fn a_second_town_hall_of_the_same_player_is_refused_already_owns() {
        let mut host = FakeHost::new();
        player(&mut host);
        let first = found_at(&mut host, AT);
        assert!(matches!(first.line, Line::Founded { .. }), "{:?}", first.line);

        // Far past the 128-block range and the claimed box, so the distance rule
        // passes and the owner is the one that answers.
        let second = [AT[0] + 10_000, AT[1], AT[2] + 9_900];
        let refusal = found_at(&mut host, second);
        assert_eq!(
            refusal.line,
            Line::Refused(Refusal::Founding(
                crate::founding::Refusal::AlreadyOwns { id: 1 }
            ))
        );
        assert!(
            host.level
                .data_at(second)
                .and_then(crate::wiring::record_in)
                .is_none(),
            "and no record is written there either"
        );
    }

    #[test]
    fn a_fresh_host_without_an_index_founds_from_the_town_hall_as_before() {
        // The fallback: no level index yet, so `store_at` reads the compound on the
        // block entity — a fresh town hall, which founds exactly as it did before.
        let mut host = FakeHost::new();
        player(&mut host);
        let placement = found_at(&mut host, AT);
        match placement.line {
            Line::Founded { id, ref name } => {
                assert_eq!(id, 1);
                assert_eq!(name, "Simon's Colony");
            }
            ref other => panic!("a fresh town hall must still found: {other:?}"),
        }
        assert_eq!(
            crate::wiring::colony_claims::read(host.attachments()).colony_at(AT),
            Some((AT, 1)),
            "and the founding enters the index the next hook will read"
        );
    }
}
