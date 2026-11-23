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
/// **The manager's anchor is the block entity this placement created.** The port
/// has no world-level store (`crate::wiring`, *Where a colony lives*;
/// `src/wire_founding/MANQUANT.md`), so the colonies a founding must reckon with
/// are read from [`KEY_STORE`] on the town hall itself. From a *fresh* town hall
/// that is an empty store: a second colony elsewhere in the world is invisible to
/// this hook until a world-level store exists, which is the gap `MANQUANT.md`
/// names, not a rule of the port.
pub fn on_block_placed(host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
    let Some((player, level, town_hall)) = heard(host, event) else {
        return;
    };
    let at = event.pos;
    let dimension = level.dimension_id();

    // The store, or the named reason it could not be read: a founding on top of a
    // save the port does not understand is worse than no founding.
    let mut store = match store_at(&*host, level, at, dimension) {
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

/// The manager compound at `at`, or an empty one: `manager::persist::read` on the
/// compound this port writes under [`KEY_STORE`]. A block entity with no such key
/// is a town hall no colony was founded from yet, which is every fresh placement.
fn store_at(
    host: &dyn Host,
    level: LevelRef,
    at: [i32; 3],
    dimension: &str,
) -> Result<Manager, manager::LoadRefusal> {
    let Some(entity) = host.block_entity(level, at) else {
        return Ok(Manager::new());
    };
    let Some(data) = entity.data(host) else {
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
    use mod_api::prelude::ServicesServerHost;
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
        let store = store_at(&host, level, AT, OVERWORLD).expect("nothing to refuse");
        assert!(store.is_empty(), "a fresh town hall holds no colony");

        // And one that holds a compound without the key reads the same way.
        host.level.put_data(AT, crate::hut::initial_data());
        let level = host.level.level();
        let store = store_at(&host, level, AT, OVERWORLD).expect("nothing to refuse");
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
            store_at(&host, level, AT, OVERWORLD),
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
        let store = store_at(&host, level, AT, OVERWORLD).expect("the port's own compound");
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
        let store = store_at(&host, level, AT, "minecraft:the_nether")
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
}
