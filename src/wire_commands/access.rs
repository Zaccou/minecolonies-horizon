//! The real access: the colony a `/colony` command reads, where its record
//! stands, and the name of every way that can fail.
//!
//! Java reference: `core/commands/arguments/ColonyIdArgument.java` — `@here`
//! (`:128-152`), `@mine` (`:154-173`) and `getColony` (`:102-111`) — over
//! `core/colony/ColonyManager.java`, whose `getColonyByWorld` (`:233-242`) and
//! `getIColonyByOwner` (`:547-564`) are the two questions `crate::manager` ports.
//!
//! **The store is `crate::manager`, not a list this module keeps.** The world
//! hands over **one** record — the one a block entity holds, or the one a hut's
//! link leads to (`crate::wiring`, *Where a colony lives*) — and this module puts
//! it in a [`Manager`], so "which colony is that id", "which colony does this
//! player own" and "the store does not hold it" are answered by the manager's own
//! rules and come back with its own refusal names. A command can reach no second
//! colony: there is no index to read (`MANQUANT.md` §2), and nothing here
//! pretends there is.
//!
//! **One record, two views, and why.** The record lives in the manager; the
//! [`Fleet`] is a **copy** because `commands::run` mutates it — a rename, a rank,
//! a removal all happen on the fleet — and the caller writes the result back
//! through the [`Holder`], which is what [`crate::wiring::write_colony`] takes
//! (level + position). So a command that changes nothing leaves the manager
//! untouched, which is what makes `commands::run`'s refusals free.

use crate::colony::Colony;
use crate::commands::{self, Actor, ColonyCommand, Fleet, Refusal};
use crate::hut;
use crate::manager::{LookupRefusal, Manager};
use crate::persistence::format;
use crate::research::{Progress, Tree};
use crate::wire_commands::facts::Facts;
use mod_api::{Host, LevelRef, Tag, Text};

/// Why a command read no colony, or read one it may not use.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this layer's own refusal set, closed on purpose
pub enum AccessRefusal {
    /// No block entity at all where the source stands, nor in the block under it:
    /// the position is outside every colony the port can name. Java's `getIColony`
    /// answers null and `@here` throws `ERROR_UNKNOWN_COLONY`
    /// (`ColonyIdArgument.java:139-142`).
    ///
    /// The three other ways the same walk comes back empty are
    /// [`Self::NoRecord`], [`Self::DeletedRecord`] and [`Self::StaleLink`]; Java
    /// cannot tell them apart, this layer can, and [`Self::message`] says which.
    NoColonyHere {
        /// The first position the walk found empty: the block the source stands
        /// in, or the one under it (`:139` — `BlockPos.containing(...)`, plus
        /// this port's under-the-feet fallback).
        at: [i32; 3],
    },
    /// A hut's link names a colony the record it points at does not hold — the
    /// main building was replaced or broken, or the link was edited by hand.
    /// Java follows the link, gets null, and throws `ERROR_UNKNOWN_COLONY`
    /// (`:142`).
    ///
    /// **Not `LookupRefusal::StaleOwner`.** That one is a *chunk claim* naming an
    /// id the store has lost (`src/manager/index.rs:47-50`) and can say which
    /// chunk; a link carries a position, and the record there may hold a
    /// different colony. The same shape, a different question.
    StaleLink {
        /// The id the hut's link names (`hut::KEY_COLONY`).
        id: i32,
        /// The block entity holding the link, which is where it went wrong.
        at: [i32; 3],
    },
    /// A block entity stands here and holds a record, but the record was deleted:
    /// a deletion writes an empty record (`Colony::from_compound` of an empty
    /// compound is an id of `0`) because a merge cannot remove the key
    /// (`src/wiring.rs`, *Where a colony lives*).
    ///
    /// Java's `getIColony` answers null here too, and `@here` throws
    /// `ERROR_UNKNOWN_COLONY` (`ColonyIdArgument.java:139-142`); the difference
    /// from [`Self::NoColonyHere`] is what an operator reading the log needs.
    DeletedRecord {
        /// The block entity holding the emptied record.
        at: [i32; 3],
    },
    /// A block entity stands here, and it holds neither a colony record nor a hut
    /// link that leads to one: a hut placed before it was claimed, a chest, or a
    /// main building whose payload was replaced.
    NoRecord {
        /// The block entity that holds no record.
        at: [i32; 3],
    },
    /// `@mine` from a player who owns no colony: `getIColonyByOwner` answers
    /// null and the argument throws `ERROR_UNKNOWN_COLONY`
    /// (`ColonyIdArgument.java:118-123`, `:165`).
    NoColonyOwned {
        /// The uuid that owns nothing.
        player: u128,
    },
    /// The store's refusal, passed through: an id no colony carries
    /// (`getColonyByWorld`, `:102-111`), a record the store will not take.
    Lookup(LookupRefusal),
    /// The command tree's refusal, passed through: a rank that is not a manager
    /// (`IMCColonyOfficerCommand.java:47`), an action the colony's own
    /// permissions refuse (`Permissions.java:639-650`), a console running a
    /// command only a player runs (`IMCCommand.java:87-90`).
    Denied(Refusal),
}

impl AccessRefusal {
    /// A stable name for logs and tests, namespaced like a registry entry. The
    /// two borrowed variants answer with **the name of the rule that decided**,
    /// so one rule has one spelling wherever it is read from.
    pub fn name(&self) -> &'static str {
        match self {
            Self::NoColonyHere { .. } => "wire_commands.refusal.no_colony_here",
            Self::StaleLink { .. } => "wire_commands.refusal.stale_link",
            Self::DeletedRecord { .. } => "wire_commands.refusal.deleted_record",
            Self::NoRecord { .. } => "wire_commands.refusal.no_record",
            Self::NoColonyOwned { .. } => "wire_commands.refusal.no_colony_owned",
            Self::Lookup(refusal) => refusal.name(),
            Self::Denied(refusal) => refusal.name(),
        }
    }

    /// What `/colony info` tells the player: Java's sentence, kept word for word
    /// (`ERROR_UNKNOWN_COLONY`, `manual_en_us.json:393`), then the cause this
    /// layer can name and Java cannot. `None` for the two borrowed variants:
    /// a rank refusal and an unknown id are `commands`' sentences, and the caller
    /// must not paste this one over them.
    ///
    /// **The cause text is this port's, not Java's.** The four situations are one
    /// sentence in Java because `getIColony` answers null for all of them; a port
    /// that knows which one fired says so, and the vanilla sentence is still the
    /// first thing the player reads.
    pub fn message(&self) -> Option<Text> {
        let cause = match self {
            Self::NoColonyHere { .. } => return Some(Text::literal("There is no colony here")),
            Self::NoRecord { at } => {
                format!("no colony record in the block entity at {}", position(*at))
            }
            Self::DeletedRecord { at } => {
                format!("the record at {} was deleted", position(*at))
            }
            Self::StaleLink { id, at } => format!(
                "the hut at {} names colony {id}, but the record there holds another",
                position(*at)
            ),
            Self::NoColonyOwned { .. } | Self::Lookup(_) | Self::Denied(_) => return None,
        };
        Some(
            Text::literal("There is no colony here")
                .append(Text::literal(" ("))
                .append(Text::literal(cause))
                .append(Text::literal(")")),
        )
    }
}

impl std::fmt::Display for AccessRefusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.name())
    }
}

impl std::error::Error for AccessRefusal {}

/// A block position as the port writes one in a sentence: `10 64 10`.
fn position(at: [i32; 3]) -> String {
    format!("{} {} {}", at[0], at[1], at[2])
}

/// Where a colony's record lives, and what the same block entity says about its
/// research. The record itself is **not** copied here: it is the manager's
/// ([`Access::colony`]), so a write-back has one source.
#[derive(Clone, Debug)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Holder {
    /// The colony the record holds (`id`, `NbtTagConstants.java:8`).
    pub id: i32,
    /// The level the record was read in — `wiring::write_colony` takes it back.
    pub level: LevelRef,
    /// The block entity that holds the record, in the flat form
    /// `wiring::write_colony` writes: **the main building**, or the one a hut's
    /// link led to — never the hut itself.
    pub at: [i32; 3],
    /// What the same compound says the colony is researching.
    pub research: Progress,
}

/// What the world said, read once: the store, the fleet `commands::run` mutates,
/// and the one colony the source can reach.
#[derive(Clone, Debug)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Access {
    /// The records the world can name, asked the way Java asks `ColonyManager`.
    manager: Manager,
    /// The same records, for `commands::run`. A copy on purpose: the command
    /// mutates it, and the caller writes the result back through the [`Holder`].
    fleet: Fleet,
    /// The colony the source stands in, when the world named one.
    holder: Option<Holder>,
    /// Why the world named none, when it named none — kept so [`Access::here`]
    /// answers the *first* reason rather than the last one tried.
    absent: Option<AccessRefusal>,
    /// The block the source stands in: what `@here` asks about.
    at: [i32; 3],
    /// The acting player, when the source is one (`ColonyIdArgument.java:165`).
    player: Option<u128>,
}

impl Access {
    /// The colony the source stands in, and where its record is.
    ///
    /// Java: `getIColony(level, BlockPos.containing(source.getPosition()))`
    /// (`ColonyIdArgument.java:139`), which throws `ERROR_UNKNOWN_COLONY` on
    /// null (`:142`). The port reads the block the source stands in, then the one
    /// under it — a player's feet are inside a block, and the block they *stand
    /// on* is the one under them (`src/wiring.rs:272-279`).
    pub fn here(&self) -> Result<(&Colony, &Holder), AccessRefusal> {
        let Some(holder) = self.holder.as_ref() else {
            return Err(self
                .absent
                .clone()
                .unwrap_or(AccessRefusal::NoColonyHere { at: self.at }));
        };
        let colony = self
            .manager
            .record(holder.id)
            .map_err(AccessRefusal::Lookup)?;
        Ok((colony, holder))
    }

    /// The colony the acting player **owns** (`@mine`, `:154-173`): the manager's
    /// `getIColonyByOwner` first, its own rule (`:120`), then the record by id.
    ///
    /// A console has no `@mine`: Java calls `getPlayerOrException()` and the
    /// command fails as a non-player (`:165`), which is
    /// [`Refusal::NotAPlayer`] here.
    ///
    /// `Fleet::resolve(ColonyRef::Mine, …)` answers the same question for the
    /// word `@mine`, and the two cannot disagree: `read` builds the fleet **from**
    /// the manager. This one exists because it answers a *refusal*
    /// ([`AccessRefusal::NoColonyOwned`]), which the fleet's `Option` cannot.
    pub fn mine(&self) -> Result<&Colony, AccessRefusal> {
        let player = self
            .player
            .ok_or(AccessRefusal::Denied(Refusal::NotAPlayer))?;
        let id = self
            .manager
            .owned_by(player)
            .map(|view| view.id)
            .ok_or(AccessRefusal::NoColonyOwned { player })?;
        self.colony(id)
    }

    /// A colony by id, when the store holds it: `getColonyByWorld` (`:102-111`),
    /// whose null is `COMMAND_COLONY_ID_NOT_FOUND` — [`LookupRefusal::UnknownColony`]
    /// here, with the id that was asked for.
    pub fn colony(&self, id: i32) -> Result<&Colony, AccessRefusal> {
        self.manager.record(id).map_err(AccessRefusal::Lookup)
    }

    /// The four numbers of the colony this access read, or the named refusal.
    ///
    /// Java's `/colony info` prints id, name, mayor, citizens and coordinates
    /// (`CommandColonyInfo.java:45-53`); the level, the building count and the
    /// research are the town hall's own view and live in the record and beside
    /// it. [`Facts`] carries all of them, unrendered: the wording belongs to
    /// `commands::reply`, which this module does not own.
    pub fn facts(&self, tree: &Tree) -> Result<Facts, AccessRefusal> {
        let (colony, holder) = self.here()?;
        Ok(Facts::of(colony, &holder.research, tree))
    }

    /// May `actor` read this colony for `command`?
    ///
    /// **The clause is the tree's own**, read from `commands::SPECS`, so a
    /// subcommand added there is gated without this file changing, and the
    /// refusal is [`crate::commands::rules::authorize`]'s: a rank that is not a
    /// manager, an action the colony refuses, an operator who passes anyway
    /// (`IMCCommand.java:22-27`). `target` is the player a grant or an expulsion
    /// names, as `commands::run` passes it.
    ///
    /// `commands::run` asks the same clause before it renders; asking it here too
    /// costs a pure lookup and answers the numbers **without** `commands`, which
    /// a caller assembling its own view needs.
    pub fn require(
        &self,
        actor: Actor,
        command: &ColonyCommand,
        target: Option<u128>,
    ) -> Result<(), AccessRefusal> {
        let spec = commands::spec_of(command.subcommand());
        if command.colony().is_none() {
            // `list` is the one subcommand that names no colony
            // (`CommandListColonies.java:22`, a plain `IMCCommand`) and the one
            // the table gives `Requirement::Everyone`: no record can change that
            // answer, so none is read.
            return Ok(());
        }
        let (colony, _) = self.here()?;
        commands::rules::authorize(colony, actor, spec.authority, target)
            .map_err(AccessRefusal::Denied)
    }

    /// The fleet `commands::run` takes, to run the words on.
    ///
    /// `at` and `player` are **not** re-exposed: the caller passed both to
    /// [`read`], so an accessor here would be a second copy of its own argument.
    pub fn fleet(&mut self) -> &mut Fleet {
        &mut self.fleet
    }
}

/// Reads the world once.
///
/// **Never refuses.** `/colony list` runs where no colony stands
/// (`CommandListColonies.java:22`) and would be refused by a refusal here, so the
/// reason is kept for [`Access::here`] and the fleet is simply empty. This is
/// `wiring::World::read`'s choice (`src/wiring.rs:349-379`), with the reason
/// kept.
///
/// `player` is `None` for the console and a command block; a command that needs
/// `@mine` says so through [`Access::mine`].
pub fn read(host: &dyn Host, level: LevelRef, at: [i32; 3], player: Option<u128>) -> Access {
    let mut access = Access {
        manager: Manager::new(),
        fleet: Fleet::new(Vec::new()),
        holder: None,
        absent: None,
        at,
        player,
    };
    let (colony, holder) = match anchor(host, level, at) {
        Ok(found) => found,
        Err(refusal) => {
            access.absent = Some(refusal);
            return access;
        }
    };
    let id = colony.id;
    let research = research_at(host, level, holder);
    if let Err(refusal) = access.manager.insert(colony) {
        // One record, and `record_in` already dropped an id of `0`, so the store
        // can only refuse a taken id — which cannot happen with one insert. The
        // branch exists because `insert` is the API and a panic is not an answer.
        access.absent = Some(AccessRefusal::Lookup(refusal));
        return access;
    }
    let colonies: Vec<Colony> = access.manager.colonies().cloned().collect();
    access.fleet = Fleet::new(colonies).with_here(at, id);
    access.holder = Some(Holder {
        id,
        level,
        at: holder,
        research,
    });
    access
}

/// The colony record a source can reach, and the position that holds it.
///
/// The first position that holds a record wins; a stale link refuses at once
/// (following it would read a colony the hut does not own). When neither
/// position holds one, the **first** cause is the answer — a player standing in
/// air above a main building that is gone hears about the air, not about the
/// block under it.
fn anchor(
    host: &dyn Host,
    level: LevelRef,
    at: [i32; 3],
) -> Result<(Colony, [i32; 3]), AccessRefusal> {
    let mut first = None;
    for pos in [at, [at[0], at[1] - 1, at[2]]] {
        match reached(host, level, pos) {
            Reached::Record(colony, holder) => return Ok((colony, holder)),
            Reached::Stale { id } => return Err(AccessRefusal::StaleLink { id, at: pos }),
            Reached::NoBlockEntity => {
                first.get_or_insert(AccessRefusal::NoColonyHere { at: pos });
            }
            Reached::Deleted => {
                first.get_or_insert(AccessRefusal::DeletedRecord { at: pos });
            }
            Reached::NoRecord => {
                first.get_or_insert(AccessRefusal::NoRecord { at: pos });
            }
        }
    }
    Err(first.unwrap_or(AccessRefusal::NoColonyHere { at }))
}

/// What one block entity says about a colony.
// exhaustive: the four ways the walk can end at one position, plus the record
enum Reached {
    /// No block entity here.
    NoBlockEntity,
    /// A block entity that holds neither a record nor a link that leads to one.
    NoRecord,
    /// An emptied record: the key is there, the colony was deleted.
    Deleted,
    /// The record, and the block entity that holds it.
    Record(Colony, [i32; 3]),
    /// A hut whose link names a colony the record there does not hold.
    Stale { id: i32 },
}

/// Two shapes, one question, exactly as `wiring::colony_of` asks it
/// (`src/wiring.rs:255-265`): the main building holds the record itself; a hut
/// holds the link and the record is one hop away.
fn reached(host: &dyn Host, level: LevelRef, at: [i32; 3]) -> Reached {
    let Some(entity) = host.block_entity(level, at) else {
        return Reached::NoBlockEntity;
    };
    let Some(data) = entity.data(host) else {
        return Reached::NoRecord;
    };
    // The key is present but reads no colony: a record written empty by a
    // deletion (`wiring::record_in` reads an id of `0` as no colony). Told apart
    // from a block entity that never held the key at all.
    if let Some(Tag::Compound(_)) = data.get(&crate::wiring::KEY_RECORD.into()) {
        return match crate::wiring::record_in(&data) {
            Some(colony) => Reached::Record(colony, at),
            None => Reached::Deleted,
        };
    }
    let state = hut::state_of(&data);
    let (Some(id), Some(_)) = (state.colony, state.main) else {
        return Reached::NoRecord;
    };
    // `wiring::colony_of` follows the link and refuses one it cannot trust: a
    // record whose own `id` disagrees with the hut's (`src/wiring.rs:118-126`).
    match crate::wiring::colony_of(host, level, &state) {
        Some((colony, main)) => Reached::Record(colony, main),
        None => Reached::Stale { id },
    }
}

/// The research the block entity at `at` holds, where Java writes it: one level
/// down the colony's compound, under `TAG_RESEARCH` (`Colony.java:960-962`,
/// `NbtTagConstants.java:536`), read back with the same guard — no key is a
/// colony that researched nothing (`Colony.java:786-788`).
///
/// Nothing in this crate writes it today (`MANQUANT.md` §3): a colony whose
/// record was written by `wiring::write_colony` has no research, and an empty
/// [`Progress`] then means "not written", not "researched nothing".
fn research_at(host: &dyn Host, level: LevelRef, at: [i32; 3]) -> Progress {
    let Some(entity) = host.block_entity(level, at) else {
        return Progress::new();
    };
    let Some(data) = entity.data(host) else {
        return Progress::new();
    };
    match data.get(&format::KEY_RESEARCH.into()) {
        Some(Tag::Compound(inner)) => Progress::from_compound(inner),
        _ => Progress::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::{Building, Citizen, Rank};
    use crate::commands::ColonyRef;
    use crate::harness::FakeHost;
    use crate::research::{State, Tree};
    use mod_api::Compound;

    const OWNER: u128 = 7;
    const STRANGER: u128 = 9;
    const HUT: [i32; 3] = [4, 64, -2];
    const MAIN: [i32; 3] = [10, 64, 10];
    const ID: i32 = 7;

    /// `Bridgewater`, id 7, one citizen and one hut.
    fn colony() -> Colony {
        let mut colony = Colony::new(ID, "Bridgewater", "minecraft:overworld", MAIN, OWNER);
        colony.citizens.push(Citizen::new(1, "Ada"));
        colony
            .buildings
            .push(Building::new(hut::BLOCK_ID, HUT, 1));
        colony
    }

    /// The record, in the flat form `wiring::write_colony` writes, on `at`.
    fn put_record(host: &mut FakeHost, at: [i32; 3], colony: &Colony) {
        host.level.put_block(at, hut::BLOCK_ID, None);
        host.level.put_data(
            at,
            Compound::from([(
                crate::wiring::KEY_RECORD.into(),
                Tag::Compound(colony.to_compound()),
            )]),
        );
    }

    /// A world whose main building holds the record.
    fn world() -> FakeHost {
        let mut host = FakeHost::new();
        put_record(&mut host, MAIN, &colony());
        host
    }

    /// The same world, plus a hut at [`HUT`] linked to `id` at `main`.
    fn hut_linked(id: i32, main: [i32; 3]) -> FakeHost {
        let mut host = world();
        host.level.put_block(HUT, hut::BLOCK_ID, None);
        host.level.put_data(HUT, hut::initial_data());
        assert!(host.level.merge_at(HUT, hut::with_colony(id, main)));
        host
    }

    /// One research in progress, from the shipped table.
    fn progress() -> Progress {
        let tree = Tree::load().expect("the shipped table loads");
        let row = tree.get("technology/softshoes").expect("the tree knows it");
        let mut progress = Progress::new();
        progress.record(row, State::InProgress, 12);
        progress
    }

    /// The research compound, as `Colony.java:960-962` nests it.
    fn research_compound(progress: &Progress) -> Compound {
        Compound::from([(
            format::KEY_RESEARCH.into(),
            Tag::Compound(progress.to_compound()),
        )])
    }

    #[test]
    fn the_record_a_main_building_holds_is_the_colony_the_source_stands_in() {
        let host = world();
        let level = host.level.level();
        let access = read(&host, level, MAIN, Some(OWNER));
        let (colony, holder) = access.here().expect("the record stands here");
        assert_eq!((colony.id, colony.name.as_str()), (ID, "Bridgewater"));
        assert_eq!(holder.id, ID);
        assert_eq!(holder.at, MAIN, "the block entity that holds it");
        assert_eq!(holder.level, level, "the level it was read in");
    }

    #[test]
    fn a_hut_reads_the_record_of_the_main_building_its_link_names() {
        let host = hut_linked(ID, MAIN);
        let level = host.level.level();
        let access = read(&host, level, HUT, Some(OWNER));
        let (colony, holder) = access.here().expect("the link is followed");
        assert_eq!(colony.id, ID);
        assert_eq!(
            holder.at, MAIN,
            "the record, not the hut: what a write goes back to"
        );
    }

    #[test]
    fn a_hut_whose_link_names_no_record_is_stale_and_named() {
        let host = hut_linked(ID + 1, MAIN);
        let level = host.level.level();
        let access = read(&host, level, HUT, Some(OWNER));
        assert_eq!(
            access.here().map(|(colony, _)| colony.id),
            Err(AccessRefusal::StaleLink { id: ID + 1, at: HUT }),
            "the hut says 8, the record there says 7"
        );
        assert_eq!(
            access.here().map(|(colony, _)| colony.id).unwrap_err().name(),
            "wire_commands.refusal.stale_link"
        );
    }

    #[test]
    fn a_hut_with_no_link_reads_as_no_record() {
        let mut host = world();
        host.level.put_block(HUT, hut::BLOCK_ID, None);
        host.level.put_data(HUT, hut::initial_data());
        let level = host.level.level();
        let access = read(&host, level, HUT, Some(OWNER));
        assert_eq!(
            access.here().map(|(colony, _)| colony.id),
            Err(AccessRefusal::NoRecord { at: HUT }),
            "a hut placed before the link existed (`hut::initial_data`), not a stale one"
        );
    }

    #[test]
    fn a_record_deleted_to_id_zero_reads_as_a_deleted_record() {
        let mut host = FakeHost::new();
        host.level.put_block(MAIN, hut::BLOCK_ID, None);
        host.level.put_data(
            MAIN,
            Compound::from([(
                crate::wiring::KEY_RECORD.into(),
                Tag::Compound(Compound::new()),
            )]),
        );
        let level = host.level.level();
        let access = read(&host, level, MAIN, Some(OWNER));
        assert_eq!(
            access.here().map(|(colony, _)| colony.id),
            Err(AccessRefusal::DeletedRecord { at: MAIN }),
            "a deletion writes an empty record: a merge cannot remove the key"
        );
    }

    /// The four ways the walk names no colony are four messages: Java's sentence
    /// first, then the cause — and the same sentence, word for word, in all four.
    #[test]
    fn the_four_empty_walks_answer_four_messages_with_java_sentence_first() {
        let cases = [
            (AccessRefusal::NoColonyHere { at: MAIN }, "wire_commands.refusal.no_colony_here"),
            (AccessRefusal::NoRecord { at: MAIN }, "wire_commands.refusal.no_record"),
            (AccessRefusal::DeletedRecord { at: MAIN }, "wire_commands.refusal.deleted_record"),
            (AccessRefusal::StaleLink { id: ID, at: HUT }, "wire_commands.refusal.stale_link"),
        ];
        let mut messages = Vec::new();
        for (refusal, name) in cases {
            assert_eq!(refusal.name(), name);
            let message = refusal.message().expect("a cause this layer names");
            let plain = crate::commands::reply::plain(&message);
            assert!(
                plain.starts_with("There is no colony here"),
                "Java's sentence comes first: {plain}"
            );
            messages.push(plain);
        }
        messages.sort();
        messages.dedup();
        assert_eq!(messages.len(), 4, "one message per cause: {messages:?}");
        assert_eq!(
            AccessRefusal::NoColonyHere { at: MAIN }
                .message()
                .map(|text| crate::commands::reply::plain(&text)),
            Some("There is no colony here".to_owned()),
            "the commonest cause says exactly what Java says"
        );
    }

    #[test]
    fn a_position_no_block_entity_stands_at_answers_no_colony_here() {
        let host = FakeHost::new();
        let level = host.level.level();
        let mut access = read(&host, level, [1, 2, 3], None);
        assert_eq!(access.fleet().len(), 0, "nothing to run a command on");
        assert_eq!(
            access.here().map(|(colony, _)| colony.id),
            Err(AccessRefusal::NoColonyHere { at: [1, 2, 3] })
        );
    }

    #[test]
    fn the_record_below_the_feet_is_read_when_the_feet_block_holds_none() {
        let host = world();
        let level = host.level.level();
        let above = [MAIN[0], MAIN[1] + 1, MAIN[2]];
        let access = read(&host, level, above, Some(OWNER));
        assert_eq!(
            access.here().map(|(colony, _)| colony.id),
            Ok(ID),
            "the block stood on, not the air inside the player's feet"
        );
    }

    #[test]
    fn the_colony_the_player_owns_is_asked_of_the_manager() {
        let host = world();
        let level = host.level.level();
        assert_eq!(
            read(&host, level, MAIN, Some(OWNER))
                .mine()
                .map(|colony| colony.id),
            Ok(ID)
        );
        assert_eq!(
            read(&host, level, MAIN, Some(STRANGER))
                .mine()
                .map(|colony| colony.id),
            Err(AccessRefusal::NoColonyOwned { player: STRANGER }),
            "`resolveByOwner` answers ERROR_UNKNOWN_COLONY, ColonyIdArgument.java:118-123"
        );
        assert_eq!(
            read(&host, level, MAIN, None).mine().map(|colony| colony.id),
            Err(AccessRefusal::Denied(Refusal::NotAPlayer)),
            "a console has no @mine: getPlayerOrException, :165"
        );
    }

    #[test]
    fn the_store_names_the_colony_it_does_not_hold() {
        let host = world();
        let level = host.level.level();
        let access = read(&host, level, MAIN, Some(OWNER));
        assert_eq!(
            access.colony(ID).map(|colony| colony.name.as_str()),
            Ok("Bridgewater")
        );
        assert_eq!(
            access.colony(ID + 1).map(|colony| colony.id),
            Err(AccessRefusal::Lookup(LookupRefusal::UnknownColony {
                id: ID + 1
            })),
            "the manager's own refusal, with the id that was asked for"
        );
    }

    #[test]
    fn the_rank_clause_is_the_tables_and_a_friend_is_refused_info() {
        let host = world();
        let level = host.level.level();
        let access = read(&host, level, MAIN, Some(STRANGER));
        let info = ColonyCommand::Info {
            colony: ColonyRef::Here { at: None },
        };
        assert_eq!(access.require(Actor::player(OWNER), &info, None), Ok(()));
        assert_eq!(
            access.require(Actor::player(STRANGER), &info, None),
            Err(AccessRefusal::Denied(Refusal::NotManager {
                rank: Rank::Neutral
            })),
            "a stranger is Neutral, and `info` is an IMCColonyOfficerCommand"
        );
        assert_eq!(
            access.require(Actor::operator(STRANGER), &info, None),
            Ok(()),
            "hasPermission(OP_PERM_LEVEL) short-circuits the rank, IMCCommand.java:22-27"
        );
        assert_eq!(
            access
                .require(
                    Actor::player(OWNER),
                    &ColonyCommand::List { page: 1 },
                    None
                ),
            Ok(()),
            "`list` names no colony and is Requirement::Everyone: nothing is read"
        );
    }

    #[test]
    fn the_holder_is_where_a_write_goes_back_and_the_research_stays_beside_it() {
        let mut host = world();
        assert!(host.level.merge_at(MAIN, research_compound(&progress())));
        let level = host.level.level();
        let access = read(&host, level, MAIN, Some(OWNER));
        let (_, holder) = access.here().expect("the record stands here");
        assert_eq!(holder.research.len(), 1, "read beside the record");

        let mut renamed = colony();
        renamed.name = "New Bridge".to_owned();
        crate::wiring::write_colony(&mut host, holder.level, holder.at, &renamed)
            .expect("the holder stands where it was read");

        let again = read(&host, level, MAIN, Some(OWNER));
        assert_eq!(
            again.here().map(|(colony, _)| colony.name.clone()),
            Ok("New Bridge".to_owned())
        );
        assert_eq!(
            again.here().map(|(_, holder)| holder.research.len()),
            Ok(1),
            "one key is merged, the research beside it is kept"
        );
    }

    #[test]
    fn the_research_is_read_where_the_record_stands_not_on_the_hut() {
        let mut host = hut_linked(ID, MAIN);
        // The real one, beside the record, and a decoy on the hut itself.
        assert!(host.level.merge_at(MAIN, research_compound(&progress())));
        assert!(host
            .level
            .merge_at(HUT, research_compound(&Progress::new())));
        let level = host.level.level();
        let access = read(&host, level, HUT, Some(OWNER));
        assert_eq!(
            access.here().map(|(_, holder)| holder.research.len()),
            Ok(1),
            "the hut's own compound holds no colony: the record's is the one that counts"
        );
    }

    #[test]
    fn the_fleet_holds_the_colony_and_answers_here() {
        let host = world();
        let level = host.level.level();
        let mut access = read(&host, level, MAIN, Some(OWNER));
        let fleet = access.fleet();
        assert_eq!(fleet.len(), 1, "one colony, because the port has no index");
        assert_eq!(
            fleet.resolve(&ColonyRef::Here { at: None }, Actor::player(OWNER)),
            Ok(ID)
        );
        assert_eq!(
            fleet.resolve(
                &ColonyRef::Here {
                    at: Some([0, 64, 0])
                },
                Actor::player(OWNER)
            ),
            Err(Refusal::UnknownColony {
                reference: "0 64 0".to_owned()
            }),
            "a position the store was not told about is unknown, never guessed"
        );
    }
}
