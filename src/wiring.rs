//! The wiring: where the hooks meet `colony`, `commands` and the world.
//!
//! **One module, because the four hooks would otherwise repeat the same three
//! steps**: read a colony out of the world's data, hand it to `commands` or to
//! the menu, and write it back. Nothing here is a rule — the rules are in
//! `colony` and `commands` — and nothing here is a new host method: every call
//! is declared in `crates/horizon-mod-vocab/src/host/`.
//!
//! # Where a colony lives, and why
//!
//! **The port has no colony store, and this slice does not invent one.** In Java
//! the record is a file the manager writes (`core/colony/ColonyManager`, one
//! `Colonies.dat` per world), and a wasm mod cannot read a save file: there is
//! no `std::fs` here, and the host exposes no world-save handle. What a wasm mod
//! *does* get, and what the hut already writes its own state to, is a **block
//! entity's saved compound** — persistent, chunked, no Wire depth limit
//! (`docs/modding/src/concepts/parts/block-entity-types.md:95-107`).
//!
//! So the port anchors the record where MineColonies anchors the colony in the
//! world: **on the main building**. In Java the town hall's block entity holds
//! the colony's id and every hut points at it (`TileEntityColonyBuilding`); here
//! it holds the record itself, nested under [`KEY_RECORD`], and every hut points
//! at it with the two keys `crate::hut::with_colony` writes:
//!
//! ```text
//! builder's hut (block entity at H)      main building (block entity at M)
//!   colony: 7            ← id             colonyRecord: { id: 7, name: "…",
//!   main:   {x,y,z} = M  ← the anchor       citizens: […], buildings: […] }
//! ```
//!
//! Three consequences, all of them honest costs:
//!
//! - **One copy.** A hut stores two ints and a position, never a second copy of
//!   the record; the record is read through the link each time, and a stale link
//!   (the record's own `id` disagrees with the hut's) is not followed.
//! - **The index, and what changed with it.** A level's colonies are also written
//!   down as `position of the main building -> colony id` in the level's own
//!   attachment (`crate::wiring::colony_claims`), fed by [`write_colony`] — the one
//!   place the record is written — and read by [`World::read`], which is the only
//!   reader that changes. **The record stays the authority**: a colony with no
//!   entry (founded before this index, or whose attachment write was refused) is
//!   still read through the block entity it stands on, exactly as before. What the
//!   index adds is the enumeration `/colony list` needed: with two colonies founded
//!   at two places, it renders two lines.
//! - **An id nobody can reach is `UnknownColony`.** The index names ids and
//!   positions, not records: an entry whose main building no longer holds the
//!   record naming that id is passed over, and the position answers as it did
//!   before.
//! - **A deleted record is an empty compound**, because `merge_data` merges and
//!   cannot remove a key (`crates/horizon-mod-vocab/src/host/block_entities.rs:107-120`).
//!   [`record_in`] reads an id of `0` as "no colony", which is what
//!   `Colony::from_compound` gives an empty compound; the block entity stays.

use std::collections::{BTreeMap, BTreeSet};

use crate::colony::permissions::uuid;
use crate::colony::Colony;
use crate::colony_commands;
use crate::commands::rules::SourceKind;
use crate::commands::{self, Actor, ColonyCommand, ColonyRef, Config, Effect, Fleet};
use crate::commands_general::Players;
use crate::hut;
use crate::manager::Manager;
use crate::research::Tree;
use crate::wire_commands::{self, Access, AccessRefusal, Facts};
use mod_api::{
    Command, CommandArgumentValue, CommandInvocation, CommandSource, Compound, DimensionKey, Flow,
    Host, LevelRef, PermissionLevel, RegisterCommandsEvent, RunModCommandEvent, ServerHost, Tag,
    Text,
};

/// The index of a level's colonies: the module [`World::read`] asks which colonies
/// exist, and the one [`write_colony`] feeds. `#[path]` because `src/lib.rs` belongs
/// to another ticket of this wave; the module path is still `wiring::colony_claims`.
#[path = "colony_claims/mod.rs"]
pub mod colony_claims;

/// The root literal of the tree this module registers, as Java spells it
/// (`CommandTree.java:60-68`).
pub const ROOT: &str = "colony";
/// The key a colony record is nested under, in the main building's compound.
/// Not `colony`: that key, on the main building, is the hut's own link.
pub const KEY_RECORD: &str = "colonyRecord";
/// What separates the click's status line from the colony's summary on the
/// action bar, the only line a right click can show (`crate::menu`).
pub const SEPARATOR: &str = " | ";

/// Why a record could not be written back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal, closed on purpose
pub enum WriteRefusal {
    /// Nothing stands where the record belongs: no block entity there, or the
    /// engine refused the merge (a stale handle, a full compound).
    NoRecordHolder,
}

/// `register_commands`: the ten usages of `commands::SPECS`, aliases included,
/// then the twenty-six of `colony_commands::SPECS` under the same root —
/// twenty-two commands, and `raid` alone carries five shapes because
/// `CommandRaid.build()` is a chain of optional steps.
pub fn register_commands(_host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
    event
        .commands
        .extend(usages().into_iter().map(|usage| Command::new(&usage)));
}

/// Every usage this module registers, under [`ROOT`]: the sibling's first, so a
/// word both trees name (`info`, `delete`…) is still the sibling's, then
/// `colony_commands`' with the root prepended — its own table spells a subcommand
/// alone (`claim <colonyID:word> …`), while `commands::SPECS` already writes
/// `colony …`.
pub fn usages() -> Vec<String> {
    commands::usages()
        .into_iter()
        .chain(
            colony_commands::usages()
                .into_iter()
                .map(|usage| format!("{ROOT} {usage}")),
        )
        .collect()
}

/// `run_mod_command`: `/colony …`, answered by one of the two trees this module
/// registers and written back.
///
/// `Flow::Continue` for a command that is not this tree's: a mod sharing the
/// root literal keeps its own words, and `/mcproto` is answered before this runs
/// (`crate::lib`).
pub fn run(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    if !is_colony(event.command) {
        return Flow::Continue;
    }
    // The index next: it is the level's, and `/colony list` needs it before it
    // knows a single colony. A refused or missing index reads as empty and the
    // block entity under the source answers, which is the old path. A command
    // that is not this tree's pays neither the index nor a host call.
    let claims = colony_claims::read(&mut *host);
    run_with(host, event, &claims)
}

/// The same dispatch, on an index the caller owns: what [`run`] calls once it has
/// read the level's, and what lets a test answer `/colony list` from an index it
/// already holds instead of reading the host's store a second time.
pub fn run_with(
    host: &mut dyn ServerHost,
    event: &mut RunModCommandEvent<'_>,
    claims: &colony_claims::Claims,
) -> Flow {
    let invocation = event.command;
    if !is_colony(invocation) {
        return Flow::Continue;
    }
    let words = words(invocation);
    let asked: Vec<&str> = words.iter().map(String::as_str).collect();

    // `src/commands` keeps the words it answers to — `info`, `list`,
    // `tp`/`teleport`, `add`/`addOfficer`, `delete`, `here`, `remove`, `rename` —
    // and the bare root, so a `/colony info` is still the sibling's answer and a
    // mistyped word keeps the sentence that tree has always sent. Every other
    // word is `colony_commands`'.
    let sibling_owns = match asked.first() {
        Some(word) => commands::spec_for(word).is_some(),
        None => true,
    };
    if sibling_owns {
        run_sibling(host, event, claims, &asked)
    } else {
        run_colony_commands(host, event, claims, &asked)
    }
}

/// The words `src/commands` reads: its `Fleet`, its `run` and its `Effect`.
fn run_sibling(
    host: &mut dyn ServerHost,
    event: &mut RunModCommandEvent<'_>,
    claims: &colony_claims::Claims,
    asked: &[&str],
) -> Flow {
    let invocation = event.command;
    let mut world = World::read(&*host, invocation, claims);
    let actor = actor(event.source);
    let answer = commands::run(&mut world.fleet, actor, Config::default(), asked);
    for line in world.told(&mut *host, &answer, asked, actor) {
        let _ = host.commands().feedback(line);
    }
    if answer.success {
        world.apply(&mut *host, &answer.effect, asked, event.source);
    }
    // The port answered, refusal included: no other mod is asked about a word
    // this tree claimed.
    Flow::Cancel
}

/// The words `colony_commands` reads: parse, then the pipeline, over a `Session`
/// built from the same world read `src/commands` does.
///
/// The session's colony table is the whole fleet the world read (so a command
/// naming an id reaches it), and its claim book holds **one** claim: the main
/// building's chunk, under the colony the source stands on. That is what makes
/// `@here` resolve; the rest of the level's claims are not on this path
/// (`RAPPORT.md`, §4), so `claiminfo` and `chunkstatus` answer from that one
/// chunk and nothing else — see [`World::session`].
fn run_colony_commands(
    host: &mut dyn ServerHost,
    event: &mut RunModCommandEvent<'_>,
    claims: &colony_claims::Claims,
    asked: &[&str],
) -> Flow {
    let invocation = event.command;
    let mut world = World::read(&*host, invocation, claims);
    // Parsed once more than `run` needs, because the roster reads the names the
    // command actually carries; a word that does not parse costs one call and
    // `run` then sends its own refusal.
    let command = colony_commands::parse(asked).ok();
    let session = world.session(&*host, event.source, invocation, command.as_ref());
    let source = colony_commands::Source {
        actor: actor(event.source),
        at: block_of(invocation.position),
    };
    let answer = colony_commands::run(&session, &source, Config::default(), asked);
    // The effect is carried **before** its lines go out: a colony record this
    // wiring cannot find a main building for is a refusal, never a success the
    // world then discards (`World::apply_colony` answers `false` there).
    let carried =
        !answer.success || world.apply_colony(&mut *host, &answer.effect, event.source);
    if carried {
        for line in &answer.lines {
            let _ = host.commands().feedback(line.clone());
        }
    } else {
        let reference = grant_colony(&answer.effect).map_or_else(String::new, |id| id.to_string());
        let refusal =
            colony_commands::Refusal::from(crate::commands::Refusal::UnknownColony { reference });
        for line in colony_commands::reply::refusal(&refusal) {
            let _ = host.commands().feedback(line);
        }
    }
    Flow::Cancel
}

/// The colony a hut names, read back through its link: the id the hut stores,
/// the record at the main building, and `None` when the two disagree.
///
/// `None` covers two cases a caller must tell apart: a hut that belongs to no
/// colony (`state.colony` is `None`), and a hut whose colony is gone
/// (`state.colony` is `Some`). `crate::hire` refuses the second and keeps the
/// first on the hut's own count.
pub fn colony_of(
    host: &dyn Host,
    level: LevelRef,
    state: &hut::State,
) -> Option<(Colony, [i32; 3])> {
    let (id, main) = (state.colony?, state.main?);
    let colony = record_at(host, level, main)?;
    (colony.id == id).then_some((colony, main))
}

/// Drop the citizens whose entity is no longer in the level.
///
/// The port's citizen is a vanilla `wandering_trader` wearing the mod's type
/// (`src/citizen.rs:1`): a zombie kills it like any other mob. The SDK does
/// announce deaths (`hook:living_death`), but a citizen carries no colony link
/// to find its record from, so the record is pruned where it is counted — the
/// colony's list is the count (`src/hire.rs`). A citizen with no entity is
/// kept: nothing proves it dead.
pub fn prune_dead(host: &dyn Host, level: LevelRef, colony: &mut Colony) {
    // Nothing to prove dead: a citizen with no entity is kept either way, so
    // a colony whose citizens carry none never spends the level scan — and
    // never asks it of a host that has not provided it.
    if colony
        .citizens
        .iter()
        .all(|citizen| citizen.entity.is_none())
    {
        return;
    }
    let Some(all) = level.all_entities(host) else {
        return;
    };
    let alive: BTreeSet<u32> = all.into_iter().map(|entity| entity.id()).collect();
    colony
        .citizens
        .retain(|citizen| match citizen.entity {
            Some(id) => alive.contains(&id),
            None => true,
        });
}

/// The id the next citizen of `colony` takes: the highest saved id plus one,
/// recomputed on read and never stored, exactly as the work-order counter is
/// (`WorkManager.java:274`, `:305-311`).
pub fn next_citizen_id(colony: &Colony) -> i32 {
    colony
        .citizens
        .iter()
        .map(|citizen| citizen.id)
        .max()
        .unwrap_or(0)
        + 1
}

/// Writes `colony` back where it was read: one merge of one key, so the block
/// entity keeps whatever else it holds.
///
/// **The one writer of the index too** (`crate::wiring::colony_claims`): once the
/// record is written, the level names it at `at`, or forgets the position when the
/// record was emptied (`colony.id` of `0`, see [`record_in`]). The record goes
/// first because it stays the authority: an index write the store refuses leaves a
/// readable colony, only one `/colony list` cannot enumerate (the rule in
/// `colony_claims`).
pub fn write_colony(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [i32; 3],
    colony: &Colony,
) -> Result<(), WriteRefusal> {
    let entity = host
        .block_entity(level, at)
        .ok_or(WriteRefusal::NoRecordHolder)?;
    let payload = Compound::from([(KEY_RECORD.into(), Tag::Compound(colony.to_compound()))]);
    entity
        .merge_data(&mut *host, payload)
        .map_err(|_| WriteRefusal::NoRecordHolder)?;
    if colony.id > 0 {
        let _ = colony_claims::remember(&mut *host, at, colony.id);
    } else {
        let _ = colony_claims::forget(&mut *host, at);
    }
    Ok(())
}

/// The colony's summary on a click, built by the same `commands::reply` the
/// command answers with: the status line, then every line of `info`.
///
/// A right click has one channel for text — the action bar
/// (`PlayerRef::action_bar`) — and one line is all it shows, so the lines are
/// joined instead of sent one after another, where each would overwrite the
/// last.
pub fn summary(status: Text, colony: &Colony) -> Text {
    let fleet = Fleet::new(vec![colony.clone()]);
    let command = ColonyCommand::Info {
        colony: ColonyRef::Id(colony.id),
    };
    let mut line = status;
    for part in commands::reply::render(&fleet, Some(colony), &command) {
        line = line.append(Text::literal(SEPARATOR)).append(part);
    }
    line
}

/// Whether `invocation` is this tree's: the root literal, and nothing else.
pub fn is_colony(invocation: &CommandInvocation) -> bool {
    invocation
        .literals
        .first()
        .is_some_and(|root| root == ROOT)
}

/// The words `commands::parse` reads, rebuilt from the dispatcher's invocation:
/// the literals after the root, then every argument **in parse order**, which is
/// the order `CommandArgumentValue` is documented to arrive in
/// (`crates/horizon-mod-vocab/src/command/mod.rs:147-154`).
///
/// `BlockPos` becomes three words because that is what the tree's usage says
/// (`here [pos:block_pos]`), and `parse` already resolves `~` — the value it
/// receives is the resolved block, so the three words are exact.
pub fn words(invocation: &CommandInvocation) -> Vec<String> {
    let mut words: Vec<String> = invocation.literals.iter().skip(1).cloned().collect();
    for argument in &invocation.arguments {
        words.extend(value_words(&argument.value));
    }
    words
}

/// The actor a command source is, with Java's two facts: a player or not, and
/// permission level 4 (`IMCCommand.java:16`, `:87-114`).
pub fn actor(source: &CommandSource) -> Actor {
    if let CommandSource::Player { player, permission } = source {
        return match permission {
            PermissionLevel::Owners => Actor::operator(player.uuid()),
            _ => Actor::player(player.uuid()),
        };
    }
    if source.permission() == PermissionLevel::Owners {
        Actor::console()
    } else {
        Actor {
            player: None,
            op: false,
        }
    }
}

/// The shape of a command source, for the one caller that reads more than
/// Java's two facts: `citizens modify` allows the console and a creative
/// player, and refuses everything else (`CommandCitizenModify.java:107-119`)
/// — a distinction [`actor`] cannot carry, since a command block at level 4
/// is the same actor as the console. A `Function` keeps its own shape: the
/// SDK carries no caller for it, so nothing here invents one. `CommandSource`
/// is `#[non_exhaustive]`, so a shape this port does not know yet falls into
/// the same `Function` reading — unknown caller, judged on [`Actor`] alone —
/// rather than being invented as a command block or as the console.
pub fn source_kind(source: &CommandSource) -> SourceKind {
    match source {
        CommandSource::Player { .. } => SourceKind::Player,
        CommandSource::Console { .. } => SourceKind::Console,
        CommandSource::CommandBlock { .. } => SourceKind::CommandBlock,
        CommandSource::CommandBlockMinecart { .. } => SourceKind::CommandBlockMinecart,
        CommandSource::Function { .. } => SourceKind::Function,
        _ => SourceKind::Function,
    }
}

/// The words one argument is, or none when the kind names no word the tree
/// declares — `parse` then says which word is missing, which is better than a
/// word this module made up.
fn value_words(value: &CommandArgumentValue) -> Vec<String> {
    match value {
        CommandArgumentValue::String(word) => vec![word.clone()],
        CommandArgumentValue::Integer(number) => vec![number.to_string()],
        CommandArgumentValue::Boolean(flag) => vec![flag.to_string()],
        CommandArgumentValue::BlockPos(at) => {
            vec![at[0].to_string(), at[1].to_string(), at[2].to_string()]
        }
        CommandArgumentValue::Custom { value, .. } => vec![value.clone()],
        CommandArgumentValue::Player(player) => vec![uuid::to_text(player.uuid())],
        _ => Vec::new(),
    }
}

/// The record a block entity holds, when it holds one: a colony whose `id` is
/// `0` is a record that was deleted, and reads as no colony at all.
///
/// `pub(crate)` because `crate::wire_commands` is the second reader of the same
/// key and has no business spelling it twice (`MANQUANT.md` §1 there).
pub(crate) fn record_in(data: &Compound) -> Option<Colony> {
    let Some(Tag::Compound(inner)) = data.get(&KEY_RECORD.into()) else {
        return None;
    };
    let colony = Colony::from_compound(inner);
    (colony.id > 0).then_some(colony)
}

/// The record at `at`, when a block entity stands there and holds one.
fn record_at(host: &dyn Host, level: LevelRef, at: [i32; 3]) -> Option<Colony> {
    let entity = host.block_entity(level, at)?;
    let data = entity.data(host)?;
    record_in(&data)
}

/// **The stand-in for `getIColony(level, pos)`.** The port has no claim map, so
/// `/colony` reads the colony whose block entity the command source stands in,
/// or the one it stands on — a player's feet are inside a block, and the block
/// they stand on is the one under them. `/execute positioned <pos> run colony …`
/// names any other.
///
/// The read itself is [`crate::wire_commands::read`], which reads the same two
/// positions and names the reason when neither holds a colony. What used to be
/// here (`colony_at`, `anchor_at`) was the same walk with the cause thrown away.

/// The level a command runs in: the acting player's, else the one the invocation
/// names. Both are answers the host gives; nothing here builds a `LevelRef`.
fn level_of(host: &dyn ServerHost, key: DimensionKey) -> Option<LevelRef> {
    let playing = host.players().acting_player();
    let reads: &dyn Host = host;
    if let Some(player) = playing {
        if let Some(level) = player.level(reads) {
            return Some(level);
        }
    }
    host.levels()
        .list_levels()
        .into_iter()
        .find(|level| level.dimension() == key)
}

/// The block a position is in, floored: `invocation.position` is the source's
/// exact position, and a negative `-0.5` must be block `-1`, not block `0`.
fn block_of(position: [f64; 3]) -> [i32; 3] {
    [
        position[0].floor() as i32,
        position[1].floor() as i32,
        position[2].floor() as i32,
    ]
}

/// The centre of a block, which is where a teleport lands.
fn centre(at: [i32; 3]) -> [f64; 3] {
    [
        f64::from(at[0]) + 0.5,
        f64::from(at[1]),
        f64::from(at[2]) + 0.5,
    ]
}

/// Whether the command writes the record: the three subcommands that change it
/// (`add`, `remove`, `rename`), and not the ones that only read it. `delete` is
/// [`Effect::Delete`], which is not a merge.
fn writes_the_record(words: &[&str]) -> bool {
    matches!(
        commands::parse(words),
        Ok(ColonyCommand::Add { .. }
            | ColonyCommand::Remove { .. }
            | ColonyCommand::Rename { .. })
    )
}

/// The colony a grant effect rewrites: `setRank`, `setowner` and `setAbandoned`,
/// the three [`colony_commands::grant::apply`] carries. `None` for every other
/// effect, which writes no member list.
fn grant_colony(effect: &colony_commands::Effect) -> Option<i32> {
    match effect {
        colony_commands::Effect::SetRank { colony, .. }
        | colony_commands::Effect::SetOwner { colony, .. }
        | colony_commands::Effect::Abandon { colony, .. } => Some(*colony),
        _ => None,
    }
}

/// What the world said: the fleet the command runs on, and where its record is.
struct World {
    /// The colonies a command can reach: every colony the level's index names,
    /// with the one under the source added when the index does not name it (a
    /// colony founded before the index existed). Id ascending, the order
    /// `list` pages through.
    fleet: Fleet,
    /// The colony the command's source stands on, read by
    /// [`crate::wire_commands::read`]: where its record stands, what that
    /// compound says about its research, and — when the world named none — the
    /// named refusal [`World::refusal`] hands back. `None` only when the world
    /// named no level at all.
    access: Option<Access>,
    /// The level the command runs in, also when no colony stands at the source:
    /// `colony_commands::Session` names it for `@mine` and the record reads.
    level: Option<LevelRef>,
    /// Where each colony's record stands, by id: the main building the record was
    /// read at. Built beside [`World::fleet`], so **every colony a command can
    /// name has an entry here** — [`World::apply_colony`] writes at this position
    /// and never at the anchor's, which belongs to whichever colony the source
    /// stands on.
    mains: BTreeMap<i32, [i32; 3]>,
}

impl World {
    /// The colony the command's source stands on: its level, the position of the
    /// block entity that holds its record, and its id — the id is what
    /// [`World::apply`] writes back, so a fleet of several colonies cannot make it
    /// write the wrong one.
    fn anchor(&self) -> Option<(LevelRef, [i32; 3], i32)> {
        let (colony, holder) = self.access.as_ref()?.here().ok()?;
        Some((holder.level, holder.at, colony.id))
    }

    /// Why the world named no colony where the source stands, when it named none:
    /// the rule that fired, not the "There is no colony here" every cause used to
    /// collapse into.
    fn refusal(&self) -> Option<AccessRefusal> {
        self.access.as_ref()?.here().err()
    }

    /// The four numbers of the colony the source stands in, read by the same
    /// access: `None` when the world named no colony or the shipped research
    /// table does not load.
    fn facts(&self) -> Option<Facts> {
        let tree = Tree::load().ok()?;
        self.access.as_ref()?.facts(&tree).ok()
    }

    /// The lines the player is told for this answer.
    ///
    /// Two answers carry more than the command tree can write. `/colony info` on
    /// a colony the read could name appends the town hall's numbers from
    /// [`Facts`] — `commands::reply` has no wording for them and is not this
    /// ticket's file — then one line per citizen from the record's `entity` and
    /// the attachment on it ([`wire_commands::citizen_lines`]). And an `info` that
    /// asked about the colony it stands in, where the read named none, sends the
    /// cause [`World::refusal`] carries instead of the one sentence Java uses for
    /// all four: the four situations are indistinguishable in
    /// `CommandColonyInfo`, and this is the layer that can tell them.
    fn told(
        &self,
        host: &mut dyn ServerHost,
        answer: &commands::Answer,
        asked: &[&str],
        actor: Actor,
    ) -> Vec<Text> {
        let Ok(ColonyCommand::Info { colony }) = commands::parse(asked) else {
            return answer.lines.clone();
        };
        if !answer.success {
            // Only an `@here` the fleet could not resolve: a rank, a console or a
            // bad word is `commands`' sentence and stays untouched.
            let here = matches!(colony, ColonyRef::Here { .. });
            if here && self.fleet.resolve(&colony, actor).is_err() {
                if let Some(message) = self.refusal().and_then(|refusal| refusal.message()) {
                    return vec![message];
                }
            }
            return answer.lines.clone();
        }
        // The numbers are the anchored colony's. An `info 42` naming another
        // colony keeps the command's own lines: the access has no index to read 42
        // with (`wire_commands/MANQUANT.md` §2).
        if self.fleet.resolve(&colony, actor).ok() != self.anchor().map(|(_, _, id)| id) {
            return answer.lines.clone();
        }
        let Some(facts) = self.facts() else {
            return answer.lines.clone();
        };
        let mut lines = answer.lines.clone();
        lines.extend(facts_lines(&facts));
        if let Some((colony, _)) = self.access.as_ref().and_then(|access| access.here().ok()) {
            lines.extend(wire_commands::citizen_lines(host, colony));
        }
        lines
    }

    /// Reads the world: **the colonies the level's index names**, the one the
    /// command's source stands on, and the one answer `@here` has — plus the one
    /// player name the words may carry.
    ///
    /// The index is what makes `/colony list` complete. It names a position and an
    /// id; the record is still read at that position, and an entry whose main
    /// building no longer holds the record naming that id is passed over — the
    /// record is the authority, and a stale index costs one line, never a wrong
    /// colony.
    ///
    /// A colony the index does not name is still reachable the old way: when the
    /// source stands on its main building, the access reads it and it joins the
    /// fleet. That is the "addition, not a migration" of the module doc.
    ///
    /// `commands::run` resolves `add`/`remove`'s `playername` through the fleet,
    /// as Java does through `GameProfileCache` (`CommandAddOfficer.java:41-51`),
    /// and the port has no cache: the host does. Only the name the command
    /// actually carries is looked up, so a command that names no player costs no
    /// host call, and a name nobody answers to stays missing —
    /// `Refusal::UnknownPlayer` is then the rule that fires, not a guess.
    fn read(
        host: &dyn ServerHost,
        invocation: &CommandInvocation,
        claims: &colony_claims::Claims,
    ) -> World {
        let Some(level) = level_of(host, invocation.dimension) else {
            return World {
                fleet: Fleet::new(Vec::new()),
                access: None,
                level: None,
                mains: BTreeMap::new(),
            };
        };
        let at = block_of(invocation.position);
        let reads: &dyn Host = host;
        // Every colony the index names, read at its main building, id ascending.
        let mut colonies: Vec<Colony> = Vec::new();
        let mut mains: BTreeMap<i32, [i32; 3]> = BTreeMap::new();
        for (main, id) in claims.mains() {
            let Some(colony) = record_at(reads, level, main).filter(|colony| colony.id == id) else {
                continue;
            };
            mains.entry(id).or_insert(main);
            colonies.push(colony);
        }
        colonies.sort_by_key(|colony| colony.id);

        // The colony the source stands on, and the name of the reason when it
        // stands in none: `wire_commands::read` walks the same two positions the
        // old `anchor_at` walked (the block, then the one under the feet), follows
        // a hut's link, and keeps the cause the walk used to drop.
        let access = wire_commands::read(reads, level, at, None);
        let stood = access
            .here()
            .map(|(colony, holder)| (colony.clone(), holder.at, colony.id))
            .ok();

        let here = match stood {
            Some((colony, main, id)) => {
                if !colonies.iter().any(|known| known.id == colony.id) {
                    colonies.push(colony);
                }
                // The record was read here; if the index already named this id at
                // another position, that entry wins — the fleet's copy was read
                // there, and this block only handed back the same id.
                mains.entry(id).or_insert(main);
                Some(id)
            }
            None => None,
        };
        colonies.sort_by_key(|colony| colony.id);
        // Un citoyen mort ne compte plus dans la liste que `/colony info` lit.
        for colony in colonies.iter_mut() {
            prune_dead(reads, level, colony);
        }

        let mut fleet = Fleet::new(colonies);
        if let Some(id) = here {
            fleet = fleet.with_here(at, id);
        }
        let words = words(invocation);
        let asked: Vec<&str> = words.iter().map(String::as_str).collect();
        if let Ok(ColonyCommand::Add { player, .. } | ColonyCommand::Remove { player, .. }) =
            commands::parse(&asked)
        {
            if let Some(found) = host.players().player_by_name(&player) {
                fleet = fleet.with_name(found.uuid(), &player);
            }
        }
        World {
            fleet,
            access: Some(access),
            level: Some(level),
            mains,
        }
    }

    /// The dimension a `colony_commands::Session` runs in, which `@mine` compares
    /// against the record's own (`owned_colony`). `None` when the world named no
    /// level: the session then reaches no colony, and every word that needs one is
    /// refused as `UnknownColony`.
    fn dimension(&self) -> &'static str {
        self.level.map(|level| level.dimension_id()).unwrap_or("")
    }

    /// The `colony_commands::Session`: every colony the world read, in a `Manager`
    /// (the store its resolver and its claim questions read), and the roster the
    /// command's own names need.
    ///
    /// **The claim book holds one chunk on purpose.** The port keeps no claim store
    /// on this path (`RAPPORT.md`, §4), so the only claim this wiring can state is
    /// the one the read proved: the main building's chunk belongs to the colony the
    /// source stands on (`World::read` found it at or under the source). Seeding it
    /// is what lets `resolve(@here)` answer that colony instead of `UnknownColony`.
    /// Everything else stays empty and is declared as such: `claiminfo` shows that
    /// one chunk and no other, `chunkstatus` counts that one claim, and
    /// `claim`/`reclaim` still have no store to write.
    fn session(
        &self,
        host: &dyn ServerHost,
        source: &CommandSource,
        invocation: &CommandInvocation,
        command: Option<&colony_commands::Command>,
    ) -> colony_commands::Session {
        let mut manager = Manager::new();
        for colony in self.fleet.iter() {
            // A record with id `0` is a deleted one and `insert` refuses it, as
            // the store's own rule says; the fleet only holds records that read.
            let _ = manager.insert(colony.clone());
        }
        if let Some((level, main, id)) = self.anchor() {
            // Radius 0: the single chunk the main building stands in.
            let _ = manager.claim_ground(level.dimension_id(), main, 0, id);
        }
        colony_commands::Session::new(manager, self.dimension())
            .with_players(roster(host, source, invocation, command))
    }

    /// Writes what a `colony_commands` answer asks for. The three member writes
    /// (`setRank`, `setowner`, `setAbandoned`) and the `home` teleport are the
    /// ones this wiring can carry: the record is here and the player's entity is
    /// reachable. The claim book, the raid manager and the auto-delete flag have
    /// no store on this path, so those effects stop at the answer (`RAPPORT.md`,
    /// §4).
    ///
    /// **A member write lands at the main building of the colony the effect names**,
    /// never at the anchor's: an officer standing in colony 1 who runs
    /// `setRank 2 …` writes colony 2's record where colony 2 lives, and
    /// `write_colony` reindexes that block under id 2. `false` says no main
    /// building is known for that colony — the caller then refuses instead of
    /// announcing a write it did not make.
    fn apply_colony(
        &mut self,
        host: &mut dyn ServerHost,
        effect: &colony_commands::Effect,
        source: &CommandSource,
    ) -> bool {
        match effect {
            colony_commands::Effect::None => true,
            // `TeleportHelper.colonyTeleport` (`:140-195`) landing on the town
            // hall, and the one line the caller owes once the player stands there
            // (`reply::teleport_success`, which `home` leaves to its caller).
            colony_commands::Effect::TeleportToColony {
                colony, dimension, at, ..
            } => {
                let Some(player) = player_of(source) else {
                    return true;
                };
                player
                    .entity()
                    .teleport_to_level(&mut *host, dimension, centre(*at), None);
                let name = self
                    .fleet
                    .get(*colony)
                    .map(|found| found.name.clone())
                    .unwrap_or_else(|| colony.to_string());
                let _ = host.commands().feedback(colony_commands::reply::teleport_success(&name));
                true
            }
            // `grant::apply` is the module's own reference implementation: it
            // answers `false` for every effect that is not one of these three.
            other => {
                let Some(id) = grant_colony(other) else {
                    return true;
                };
                let Some(main) = self.mains.get(&id).copied() else {
                    return false;
                };
                let Some(level) = self.level else {
                    return false;
                };
                let Some(colony) = self.fleet.get_mut(id) else {
                    return false;
                };
                if !colony_commands::grant::apply(colony, other) {
                    return true;
                }
                write_colony(&mut *host, level, main, colony).is_ok()
            }
        }
    }

    /// Writes the record back, and performs the two world actions a colony
    /// command asks for. Nothing is written when the world named no colony: the
    /// command then never reached the record (it was refused), and a failed
    /// answer is not a reason to touch the world.
    fn apply(
        &self,
        host: &mut dyn ServerHost,
        effect: &Effect,
        words: &[&str],
        source: &CommandSource,
    ) {
        let Some((level, main, id)) = self.anchor() else {
            return;
        };
        let Some(colony) = self.fleet.get(id) else {
            return;
        };
        match effect {
            Effect::None => {
                if writes_the_record(words) {
                    let _ = write_colony(&mut *host, level, main, colony);
                }
            }
            // `TeleportHelper.colonyTeleport` (`core/util/TeleportHelper.java:140-195`):
            // the entity keeps its motion, and the call is `Entity.teleport`, not
            // a move — a player is told by the game, not by this mod.
            Effect::Teleport { dimension, at, .. } => {
                let Some(player) = player_of(source) else {
                    return;
                };
                player
                    .entity()
                    .teleport_to_level(&mut *host, dimension, centre(*at), None);
            }
            // The record goes, and, when the player said so, the huts with it
            // (`CommandDeleteColony.java:172-175`). The block entity stays: a
            // merge cannot remove a key, so the record is written empty and
            // `record_in` reads an id of `0` as no colony.
            Effect::Delete { buildings, .. } => {
                if *buildings {
                    for building in &colony.buildings {
                        level.remove_block(&mut *host, building.at, false);
                    }
                }
                let empty = Colony::from_compound(&Compound::new());
                let _ = write_colony(&mut *host, level, main, &empty);
            }
        }
    }
}

/// The three lines `/colony info` adds to the command tree's own: the town hall's
/// level, the building count, and the researches running.
///
/// `Facts::citizens` is not repeated: `commands::reply::info` already prints
/// `Citizens: n` from the same record, and
/// `the_info_numbers_are_the_records_own` pins the two together.
fn facts_lines(facts: &Facts) -> Vec<Text> {
    vec![
        Text::literal(format!("Level: {}", facts.level)),
        Text::literal(format!("Buildings: {}", facts.buildings)),
        Text::literal(research_line(facts)),
    ]
}

/// `Research: none`, or one `id done/total` per running research — id ascending,
/// the order `Progress` keeps them in, so two reads of one record agree.
fn research_line(facts: &Facts) -> String {
    if facts.research.is_empty() {
        return if facts.finished == 0 {
            "Research: none".to_owned()
        } else {
            format!("Research: none ({} finished)", facts.finished)
        };
    }
    let running: Vec<String> = facts
        .research
        .iter()
        .map(|running| match running.known {
            Some(known) => format!("{} {}/{}", running.id, running.done, known.total),
            None => format!("{} {}/?", running.id, running.done),
        })
        .collect();
    format!("Research: {}", running.join(", "))
}

/// The player a source is, when it is one: the console and a command block have
/// no entity to move.
fn player_of(source: &CommandSource) -> Option<mod_api::PlayerRef> {
    match source {
        CommandSource::Player { player, .. } => Some(*player),
        _ => None,
    }
}

/// The roster a `colony_commands::Session` reads: who the command names, and who
/// is on the server. Built the way [`World::read`] fills `Fleet::names` — the host
/// answers one name at a time, and a name nobody answers to stays missing, so
/// `Refusal::UnknownPlayer` is the rule that fires.
///
/// A `player` argument arrives as a uuid, not a name, and the host exposes no
/// name for a uuid: it is registered under its own text, which is what
/// `Permissions` prints for a player the roster has no name for
/// (`owner_name`).
fn roster(
    host: &dyn ServerHost,
    source: &CommandSource,
    invocation: &CommandInvocation,
    command: Option<&colony_commands::Command>,
) -> Players {
    let mut players = Players::new();
    if let CommandSource::Player { player, .. } = source {
        players = online(players, player.uuid());
    }
    for argument in &invocation.arguments {
        if let CommandArgumentValue::Player(player) = &argument.value {
            players = online(players, player.uuid());
        }
    }
    if let Some(command) = command {
        for name in named_players(command) {
            if let Some(found) = host.players().player_by_name(name) {
                players = online(players, found.uuid()).with_name(found.uuid(), name);
            }
        }
    }
    players
}

/// A player the roster knows and holds: `Players::with_online` is
/// `PlayerList.getPlayer(UUID)`, which `setRank`/`setowner` require
/// (`CommandSetRank.java:45-50`).
fn online(players: Players, player: u128) -> Players {
    players
        .with_name(player, &uuid::to_text(player))
        .with_online(player)
}

/// The player names a `colony_commands` command carries: the two commands that
/// take one, and the colony references that name an owner (`@owner` is a uuid,
/// a name is `ColonyIdArgument`'s fifth option).
fn named_players(command: &colony_commands::Command) -> Vec<&str> {
    match command {
        colony_commands::Command::SetRank { player, .. }
        | colony_commands::Command::SetOwner { player, .. } => vec![player.as_str()],
        _ => match command.colony() {
            Some(ColonyRef::OwnerName(name)) => vec![name.as_str()],
            _ => Vec::new(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::{Building, Citizen};
    use crate::commands::reply;
    use crate::harness::FakeHost;
    use mod_api::prelude::*;
    use mod_api::{
        AttachmentStore, Attachments, BackendMutRef, BackendRef, BlockEntityRef, CommandArgument,
        Commands, Levels, Players,
    };

    const OWNER: u128 = 7;
    const HUT: [i32; 3] = [4, 64, -2];
    const MAIN: [i32; 3] = [10, 64, 10];
    const ID: i32 = 7;

    /// A harness host with its attachment store visible to the test: the level
    /// index `crate::wiring::colony_claims` keeps, which `FakeHost` now holds too
    /// but does not expose. Everything else is forwarded to it, so this adds the
    /// accessor and changes nothing.
    struct StoreHost {
        host: FakeHost,
        store: Attachments,
    }

    impl StoreHost {
        fn new() -> StoreHost {
            StoreHost {
                host: FakeHost::new(),
                store: Attachments::default(),
            }
        }

        /// The index the level holds, as [`run`] reads it.
        fn claims(&mut self) -> colony_claims::Claims {
            colony_claims::read(&mut self.store)
        }
    }

    impl Host for StoreHost {
        fn backend(&self) -> Option<BackendRef<'_>> {
            self.host.backend()
        }
    }

    impl ServerHost for StoreHost {
        fn backend_mut(&mut self) -> Option<BackendMutRef<'_>> {
            self.host.backend_mut()
        }
    }

    impl BlockEntitiesHost for StoreHost {
        fn block_entity(&self, level: LevelRef, pos: [i32; 3]) -> Option<BlockEntityRef> {
            self.host.block_entity(level, pos)
        }
    }

    impl ModStateHost for StoreHost {
        fn attachments(&mut self) -> &mut dyn AttachmentStore {
            &mut self.store
        }
    }

    impl ServicesServerHost for StoreHost {
        fn commands(&mut self) -> &mut dyn Commands {
            self.host.commands()
        }
        fn levels(&self) -> &dyn Levels {
            self.host.levels()
        }
        fn players(&self) -> &dyn Players {
            self.host.players()
        }
    }

    mod_api::impl_host_areas!(StoreHost, except(block_entities, mod_state));
    mod_api::impl_server_host_areas!(StoreHost, except(services));

    /// `Bridgewater`, id 7, one citizen and one hut.
    fn colony() -> Colony {
        let mut colony = Colony::new(ID, "Bridgewater", "minecraft:overworld", MAIN, OWNER);
        colony.citizens.push(Citizen::new(1, "Ada"));
        colony.buildings.push(Building::new(hut::BLOCK_ID, HUT, 1));
        colony
    }

    /// A world holding the record at `MAIN` and the link at `HUT`.
    fn world() -> FakeHost {
        let mut host = FakeHost::new();
        host.level.put_block(MAIN, hut::BLOCK_ID, None);
        host.level.put_data(
            MAIN,
            Compound::from([(
                KEY_RECORD.into(),
                Tag::Compound(colony().to_compound()),
            )]),
        );
        host.level.put_block(HUT, hut::BLOCK_ID, None);
        host.level.put_data(HUT, hut::initial_data());
        let link = hut::with_colony(ID, MAIN);
        assert!(host.level.merge_at(HUT, link));
        host
    }

    fn text(answer: &Text) -> String {
        reply::plain(answer)
    }

    #[test]
    fn the_words_of_an_invocation_are_the_ones_the_parser_reads() {
        let info = CommandInvocation::new(
            vec![ROOT.to_owned(), "info".to_owned()],
            vec![CommandArgument::new(
                "colonyID".to_owned(),
                CommandArgumentValue::String("7".to_owned()),
            )],
            DimensionKey::OVERWORLD,
            [0.5, 64.0, 0.5],
        );
        assert!(is_colony(&info));
        assert_eq!(words(&info), ["info", "7"]);

        // `here`: a block position is three words, and it is the one usage that
        // takes one.
        let here = CommandInvocation::new(
            vec![ROOT.to_owned(), "here".to_owned()],
            vec![CommandArgument::new(
                "pos".to_owned(),
                CommandArgumentValue::BlockPos([-3, 71, 1208]),
            )],
            DimensionKey::OVERWORLD,
            [0.5, 64.0, 0.5],
        );
        assert_eq!(words(&here), ["here", "-3", "71", "1208"]);
        assert_eq!(
            commands::parse(&["here", "-3", "71", "1208"])
                .map(|command| command.subcommand().name()),
            Ok("here")
        );

        // `delete` keeps the order the dispatcher delivered: the colony, then the
        // two booleans (`CommandDeleteColony.java:44`, `:49`).
        let delete = CommandInvocation::new(
            vec![ROOT.to_owned(), "delete".to_owned()],
            vec![
                CommandArgument::new(
                    "colonyID".to_owned(),
                    CommandArgumentValue::Integer(7),
                ),
                CommandArgument::new(
                    "buildings".to_owned(),
                    CommandArgumentValue::Boolean(true),
                ),
                CommandArgument::new(
                    "confirm".to_owned(),
                    CommandArgumentValue::Boolean(false),
                ),
            ],
            DimensionKey::OVERWORLD,
            [0.5, 64.0, 0.5],
        );
        assert_eq!(words(&delete), ["delete", "7", "true", "false"]);

        // The root alone is this tree's, and says so.
        let bare = CommandInvocation::new(
            vec![ROOT.to_owned()],
            Vec::new(),
            DimensionKey::OVERWORLD,
            [0.5, 64.0, 0.5],
        );
        assert!(words(&bare).is_empty());
        assert!(is_colony(&bare));

        // Another root is not, and is left to whoever registered it.
        let foreign = CommandInvocation::new(
            vec!["othermod".to_owned(), "colony".to_owned()],
            Vec::new(),
            DimensionKey::OVERWORLD,
            [0.5, 64.0, 0.5],
        );
        assert!(!is_colony(&foreign));
    }

    #[test]
    fn the_actor_is_the_two_facts_java_reads() {
        let owner = mod_api::__private::game::player_ref(
            mod_api::EntityRef::new(mod_api::WorldEpoch::new(1), 100),
            OWNER,
        );
        assert_eq!(
            actor(&CommandSource::Player {
                player: owner,
                permission: PermissionLevel::Owners
            }),
            Actor::operator(OWNER)
        );
        assert_eq!(
            actor(&CommandSource::Player {
                player: owner,
                permission: PermissionLevel::All
            }),
            Actor::player(OWNER)
        );
        assert_eq!(
            actor(&CommandSource::Console {
                permission: PermissionLevel::Owners
            }),
            Actor::console()
        );
        assert_eq!(
            actor(&CommandSource::Console {
                permission: PermissionLevel::All
            }),
            Actor {
                player: None,
                op: false
            },
            "the console at level 0 is nobody"
        );
    }

    #[test]
    fn the_source_kind_keeps_the_command_block_apart_from_the_console() {
        // `CommandCitizenModify.java:107-119`: same actor at level 4, opposite
        // answers — the kind is the fact that tells them apart.
        let owner = mod_api::__private::game::player_ref(
            mod_api::EntityRef::new(mod_api::WorldEpoch::new(1), 100),
            OWNER,
        );
        let cart = mod_api::EntityRef::new(mod_api::WorldEpoch::new(1), 101);
        assert_eq!(
            source_kind(&CommandSource::Player {
                player: owner,
                permission: PermissionLevel::All
            }),
            SourceKind::Player
        );
        assert_eq!(
            source_kind(&CommandSource::Console {
                permission: PermissionLevel::Owners
            }),
            SourceKind::Console
        );
        assert_eq!(
            source_kind(&CommandSource::CommandBlock {
                position: [0, 64, 0],
                level: DimensionKey::OVERWORLD,
                permission: PermissionLevel::Owners
            }),
            SourceKind::CommandBlock
        );
        assert_eq!(
            source_kind(&CommandSource::CommandBlockMinecart {
                entity: cart,
                permission: PermissionLevel::Owners
            }),
            SourceKind::CommandBlockMinecart
        );
        assert_eq!(
            source_kind(&CommandSource::Function {
                id: mod_api::Identifier::parse("minecolonies:test").expect("a literal id parses"),
                permission: PermissionLevel::Owners
            }),
            SourceKind::Function,
            "a function carries no caller to refuse in its place"
        );
        assert!(SourceKind::CommandBlock.is_command_block());
        assert!(SourceKind::CommandBlockMinecart.is_command_block());
        assert!(!SourceKind::Console.is_command_block());
        assert!(!SourceKind::Function.is_command_block());
    }

    #[test]
    fn the_next_citizen_id_is_the_highest_saved_one_plus_one() {
        let mut colony = colony();
        assert_eq!(next_citizen_id(&colony), 2, "Ada is 1");
        colony.citizens.clear();
        assert_eq!(next_citizen_id(&colony), 1, "an empty colony starts at 1");
        colony.citizens.push(Citizen::new(9, "Ada"));
        colony.citizens.push(Citizen::new(4, "Bram"));
        assert_eq!(next_citizen_id(&colony), 10, "the highest, not the last");
    }

    #[test]
    fn a_hut_link_reads_the_record_of_its_main_building() {
        let host = world();
        let level = host.level.level();
        let state = hut::state_of(host.level.data_at(HUT).unwrap());
        assert_eq!(state.colony, Some(ID));
        assert_eq!(state.main, Some(MAIN));

        let (read, main) = colony_of(&host, level, &state).expect("the link is followed");
        assert_eq!(main, MAIN);
        assert_eq!(read.id, ID);
        assert_eq!(read.name, "Bridgewater");
        assert_eq!(read.citizens.len(), 1);
        assert_eq!(read.center, MAIN);
    }

    #[test]
    fn a_hut_without_a_link_and_a_link_that_lies_read_as_no_colony() {
        let host = world();
        let level = host.level.level();

        // A hut placed before the link existed: five keys, no colony.
        let unlinked = hut::state_of(&hut::initial_data());
        assert_eq!(colony_of(&host, level, &unlinked), None);

        // The record's id is not the id the hut stores: the main building was
        // replaced, and the port does not follow a link it cannot trust.
        let mut lying = unlinked.clone();
        lying.colony = Some(ID + 1);
        lying.main = Some(MAIN);
        assert_eq!(colony_of(&host, level, &lying), None);

        // The link is there, the main building is not.
        let mut broken = lying;
        broken.colony = Some(ID);
        broken.main = Some([99, 99, 99]);
        assert_eq!(colony_of(&host, level, &broken), None);
    }

    #[test]
    fn writing_a_record_makes_it_readable_and_a_deleted_one_reads_as_none() {
        let mut host = StoreHost {
            host: world(),
            store: Attachments::default(),
        };
        let level = host.host.level.level();

        let mut colony = colony();
        colony.citizens.push(Citizen::new(2, "Bram"));
        write_colony(&mut host, level, MAIN, &colony).expect("the record holder stands");
        let read = record_at(&host, level, MAIN).expect("it reads back");
        assert_eq!(read, colony);

        // The block entity's other keys survive a merge of one.
        assert_eq!(
            host.host.level.data_at(MAIN).unwrap().len(),
            1,
            "one key, replaced"
        );

        // Deleting is writing an empty record: a merge cannot remove a key.
        let empty = Colony::from_compound(&Compound::new());
        write_colony(&mut host, level, MAIN, &empty).expect("written");
        assert_eq!(record_at(&host, level, MAIN), None, "id 0 is no colony");
        assert_eq!(host.claims().len(), 0, "and its index entry went with it");

        // And nothing stands here: the refusal is named, not a bare false.
        assert_eq!(
            write_colony(&mut host, level, [0, 0, 0], &colony),
            Err(WriteRefusal::NoRecordHolder)
        );
    }

    /// The `ID:` lines `/colony list` answered through [`run`], ignoring what the
    /// host recorded before this call.
    fn listed(host: &mut StoreHost) -> Vec<String> {
        let seen = host.host.calls().len();
        let invocation = CommandInvocation::new(
            vec![ROOT.to_owned(), "list".to_owned()],
            Vec::new(),
            DimensionKey::OVERWORLD,
            [0.5, 64.0, 0.5],
        );
        let source = CommandSource::Console {
            permission: PermissionLevel::Owners,
        };
        let mut event = RunModCommandEvent {
            source: &source,
            command: &invocation,
            cancelled: false,
        };
        assert_eq!(run(host, &mut event), Flow::Cancel);
        host.host
            .calls()
            .into_iter()
            .skip(seen)
            .filter_map(|call| match call {
                crate::harness::Call::Feedback(line) => {
                    let line = text(&line);
                    line.starts_with("ID:").then_some(line)
                }
                _ => None,
            })
            .collect()
    }

    /// **The ticket's proof on the path the game takes**: `write_colony` is the one
    /// writer of the index, and `/colony list` reads it through `run`.
    #[test]
    fn writing_two_colonies_feeds_the_index_the_list_pages_through() {
        let mut host = StoreHost::new();
        let level = host.host.level.level();
        let elsewhere = [40, 70, -30];
        let second = Colony::new(8, "Rivendell", "minecraft:overworld", elsewhere, OWNER);
        for (at, colony) in [(MAIN, colony()), (elsewhere, second)] {
            host.host.level.put_block(at, hut::BLOCK_ID, None);
            // The harness finds a block entity only where saved data stands, as
            // the engine does; the record is what `write_colony` adds to it.
            host.host.level.put_data(at, Compound::new());
            write_colony(&mut host, level, at, &colony).expect("the record holder stands");
        }

        // Two records written at two main buildings: the index names both and
        // `/colony list` renders one line each — what the colony under the source
        // alone could never do.
        let claims = host.claims();
        assert_eq!(claims.len(), 2, "one entry per written record");
        let lines = listed(&mut host);
        assert_eq!(lines.len(), 2, "two colonies, two lines: {lines:?}");
        assert!(lines[0].starts_with("ID: 7"), "{lines:?}");
        assert!(lines[1].starts_with("ID: 8"), "{lines:?}");

        // Deleting is writing the empty record: the index loses the position, and
        // the line with it.
        let empty = Colony::from_compound(&Compound::new());
        write_colony(&mut host, level, MAIN, &empty).expect("written");
        let claims = host.claims();
        assert_eq!(claims.len(), 1, "the emptied record forgot its position");
        let lines = listed(&mut host);
        assert_eq!(lines.len(), 1, "the deleted colony is gone: {lines:?}");
        assert!(lines[0].starts_with("ID: 8"), "{lines:?}");

        // An entry whose main building no longer holds the record is passed over:
        // the index still names it, and the record stays the authority.
        host.host.level.put_data(elsewhere, Compound::new());
        let claims = host.claims();
        assert_eq!(claims.len(), 1, "the index itself is not rewritten");
        let lines = listed(&mut host);
        assert!(lines.is_empty(), "a stale entry costs its line: {lines:?}");
    }

    #[test]
    fn a_colony_command_from_the_console_is_refused_through_the_wiring() {
        let mut host = world();
        // The source stands in the main building's block, and it is a **player**:
        // `here` teleports, and `CommandHomeTeleport.java:33` (as
        // `CommandTeleport.java:43`) casts the source to `ServerPlayer` — a
        // console is not a source Java can move. Level 4 is kept because
        // `IMCColonyOfficerCommand.checkPreCondition:24-27` lets an operator
        // through before it reads any rank, and `rules::gate` does the same, so
        // `Config::default()` (where `canPlayerUseHomeTPCommand` is `false`,
        // `ServerConfiguration.java:154`) still lets him reach the record.
        let invocation = CommandInvocation::new(
            vec![ROOT.to_owned(), "here".to_owned()],
            Vec::new(),
            DimensionKey::OVERWORLD,
            [
                f64::from(MAIN[0]) + 0.5,
                f64::from(MAIN[1]),
                f64::from(MAIN[2]) + 0.5,
            ],
        );
        let source = CommandSource::Console {
            permission: PermissionLevel::Owners,
        };
        let mut event = RunModCommandEvent {
            source: &source,
            command: &invocation,
            cancelled: false,
        };
        // `here` teleports, and a console has nobody to move: `CommandHomeTeleport.java:33`
        // casts the source to `ServerPlayer` (as `CommandTeleport.java:43`), and
        // `IMCCommand.checkPreConditionAndExecute:73-78` swallows the exception, so Java
        // sends nothing at all. The port names the rule instead. The teleport itself is
        // not exercised here: the harness has no landing, and `entity_teleport_to_level`
        // is unavailable during `Packages` — the sentence is all this test reads. The
        // index is empty, as `run` reads it on a level where nothing was founded: this
        // proof is the refusal, not the enumeration.
        assert_eq!(
            run_with(&mut host, &mut event, &colony_claims::Claims::new()),
            Flow::Cancel
        );
        let told: Vec<String> = host
            .calls()
            .into_iter()
            .filter_map(|call| match call {
                crate::harness::Call::Feedback(line) => Some(text(&line)),
                _ => None,
            })
            .collect();
        assert_eq!(told, ["Only a player can run this command"]);
    }

    #[test]
    fn a_word_the_tree_does_not_know_is_refused_by_the_parser_and_nothing_is_written() {
        let mut host = world();
        let invocation = CommandInvocation::new(
            vec![ROOT.to_owned(), "destroy".to_owned()],
            Vec::new(),
            DimensionKey::OVERWORLD,
            [
                f64::from(MAIN[0]) + 0.5,
                f64::from(MAIN[1]),
                f64::from(MAIN[2]) + 0.5,
            ],
        );
        let source = CommandSource::Console {
            permission: PermissionLevel::Owners,
        };
        let mut event = RunModCommandEvent {
            source: &source,
            command: &invocation,
            cancelled: false,
        };
        // Nothing founded on this level: the index is empty, as `run` reads it
        // when no record was ever written.
        assert_eq!(
            run_with(&mut host, &mut event, &colony_claims::Claims::new()),
            Flow::Cancel
        );
        let told: Vec<String> = host
            .calls()
            .into_iter()
            .filter_map(|call| match call {
                crate::harness::Call::Feedback(line) => Some(text(&line)),
                _ => None,
            })
            .collect();
        assert_eq!(told[0], "Unknown colony subcommand: destroy");
        assert!(
            !host.tags().contains(&"block_entity_merge_data"),
            "a refused command writes nothing"
        );
    }

    #[test]
    fn the_summary_is_the_status_line_then_the_info_lines() {
        let status = Text::translate("block.minecolonies.blockhutbuilder.status", Vec::new());
        let shown = summary(status, &colony());
        assert_eq!(
            shown.children.iter().map(text).collect::<Vec<String>>(),
            [
                SEPARATOR.to_owned(),
                format!("ID: {ID} Name: Bridgewater"),
                SEPARATOR.to_owned(),
                format!("Mayor: {}", uuid::to_text(OWNER)),
                SEPARATOR.to_owned(),
                "Citizens: 1".to_owned(),
                SEPARATOR.to_owned(),
                format!("Coordinates: x={} y={} z={}", MAIN[0], MAIN[1], MAIN[2]),
                SEPARATOR.to_owned(),
                "Members:".to_owned(),
                SEPARATOR.to_owned(),
                format!("Owner: {}", uuid::to_text(OWNER)),
            ],
            "the same lines `colony info` answers with, joined on one action-bar line"
        );
    }

    fn at_main() -> [f64; 3] {
        [
            f64::from(MAIN[0]) + 0.5,
            f64::from(MAIN[1]),
            f64::from(MAIN[2]) + 0.5,
        ]
    }

    /// Run one `/colony …` through the hook, as an operator, and read what the
    /// player would have been told.
    fn left(host: &mut FakeHost, invocation: &CommandInvocation) -> Vec<String> {
        let source = CommandSource::Console {
            permission: PermissionLevel::Owners,
        };
        let mut event = RunModCommandEvent {
            source: &source,
            command: invocation,
            cancelled: false,
        };
        assert_eq!(run(host, &mut event), Flow::Cancel);
        host.calls()
            .into_iter()
            .filter_map(|call| match call {
                crate::harness::Call::Feedback(line) => Some(text(&line)),
                _ => None,
            })
            .collect()
    }

    /// The one `colonyID` argument every usage of the tree takes.
    fn colony_id(id: i32) -> Vec<CommandArgument> {
        vec![CommandArgument::new(
            "colonyID".to_owned(),
            CommandArgumentValue::String(id.to_string()),
        )]
    }

    #[test]
    fn the_root_registers_the_twenty_two_commands_of_colony_commands() {
        let registered = usages();
        let ours: Vec<String> = colony_commands::usages()
            .into_iter()
            .map(|usage| format!("{ROOT} {usage}"))
            .collect();
        for usage in &ours {
            assert!(registered.contains(usage), "`{usage}` is registered as is");
        }
        let mut words: Vec<&str> = ours
            .iter()
            .filter_map(|usage| usage.split(' ').nth(1))
            .collect();
        words.sort_unstable();
        words.dedup();
        assert_eq!(
            words.len(),
            colony_commands::Subcommand::ALL.len(),
            "the twenty-two commands of `Subcommand::ALL`, under the one root"
        );
        assert_eq!(ours.len(), 26, "`raid` alone carries five shapes");
    }

    #[test]
    fn a_word_of_the_colony_commands_tree_is_answered_by_it() {
        let mut host = world();
        // `printStats` exists only in `colony_commands`' table, and its first line
        // has Java's missing space (`CommandColonyPrintStats.java:48`) where
        // `commands::reply::info` writes `ID: 7 Name:` — so the sentence alone says
        // which tree answered.
        let invocation = CommandInvocation::new(
            vec![ROOT.to_owned(), "printStats".to_owned()],
            colony_id(ID),
            DimensionKey::OVERWORLD,
            at_main(),
        );
        assert_eq!(left(&mut host, &invocation)[0], "ID: 7Name: Bridgewater");
    }

    #[test]
    fn a_word_five_commands_share_is_still_the_siblings_answer() {
        let mut host = world();
        let invocation = CommandInvocation::new(
            vec![ROOT.to_owned(), "info".to_owned()],
            colony_id(ID),
            DimensionKey::OVERWORLD,
            at_main(),
        );
        assert_eq!(
            left(&mut host, &invocation)[0],
            "ID: 7 Name: Bridgewater",
            "`commands::reply::info` on the same record; `colony_commands::run` \
             refuses `info` as delegated"
        );
    }

    #[test]
    fn the_five_delegated_words_are_claimed_by_the_sibling_tree() {
        let mut delegated = 0;
        for kind in colony_commands::Subcommand::ALL {
            if let Some(sibling) = kind.delegated() {
                delegated += 1;
                assert_eq!(
                    commands::spec_for(kind.name()).map(|spec| spec.kind),
                    Some(sibling),
                    "`{}` is the sibling's word, so the routing sends it there",
                    kind.name()
                );
            }
        }
        assert_eq!(delegated, 5, "info, list, teleport, delete, addOfficer");
    }

    #[test]
    fn a_grant_effect_rewrites_the_record_the_sibling_commands_read() {
        let mut host = world();
        let level = host.level.level();
        let invocation = CommandInvocation::new(
            vec![ROOT.to_owned(), "setRank".to_owned()],
            Vec::new(),
            DimensionKey::OVERWORLD,
            at_main(),
        );
        let mut read_world = World::read(&host, &invocation, &colony_claims::Claims::new());
        let source = CommandSource::Console {
            permission: PermissionLevel::Owners,
        };
        assert!(read_world.apply_colony(
            &mut host,
            &colony_commands::Effect::SetRank {
                colony: ID,
                player: 99,
                previous: crate::colony::Rank::Neutral,
                now: crate::colony::Rank::Officer,
            },
            &source,
        ));
        let written = record_at(&host, level, MAIN).expect("the record is still there");
        assert_eq!(written.members.rank_of(99), crate::colony::Rank::Officer);
    }

    /// `left`, on the host that owns the level's index: `/colony …` as an
    /// operator, read back as the lines the player would see.
    fn left_indexed(host: &mut StoreHost, invocation: &CommandInvocation) -> Vec<String> {
        let source = CommandSource::Console {
            permission: PermissionLevel::Owners,
        };
        let mut event = RunModCommandEvent {
            source: &source,
            command: invocation,
            cancelled: false,
        };
        assert_eq!(run(host, &mut event), Flow::Cancel);
        host.host
            .calls()
            .into_iter()
            .filter_map(|call| match call {
                crate::harness::Call::Feedback(line) => Some(text(&line)),
                _ => None,
            })
            .collect()
    }

    /// Two colonies written through the one writer, so the level's index names
    /// both: Bridgewater at [`MAIN`] (id 7), Rivendell at `elsewhere` (id 8).
    fn two_colonies() -> (StoreHost, [i32; 3]) {
        let mut host = StoreHost::new();
        let level = host.host.level.level();
        let elsewhere = [40, 70, -30];
        let second = Colony::new(8, "Rivendell", "minecraft:overworld", elsewhere, OWNER);
        // Player 99 is Bridgewater's officer: the one an officer-only word lets
        // through, and nobody in Rivendell — so abandoning Rivendell does not
        // give them a rank there.
        let mut bridgewater = colony();
        bridgewater.members.set(99, crate::colony::Rank::Officer);
        for (at, colony) in [(MAIN, bridgewater), (elsewhere, second)] {
            host.host.level.put_block(at, hut::BLOCK_ID, None);
            host.host.level.put_data(at, Compound::new());
            write_colony(&mut host, level, at, &colony).expect("the record holder stands");
        }
        (host, elsewhere)
    }

    /// The player standing in colony 1 and running a member write for colony 2:
    /// the record of 2 is written **where 2 lives**, and colony 1 keeps both its
    /// block and its index entry.
    #[test]
    fn a_member_write_lands_on_the_main_of_the_colony_it_names() {
        let (mut host, elsewhere) = two_colonies();
        let level = host.host.level.level();
        let invocation = CommandInvocation::new(
            vec![ROOT.to_owned(), "setAbandoned".to_owned()],
            colony_id(8),
            DimensionKey::OVERWORLD,
            at_main(),
        );
        let source = CommandSource::Player {
            player: mod_api::__private::game::player_ref(
                mod_api::EntityRef::new(mod_api::WorldEpoch::new(1), 100),
                99,
            ),
            permission: PermissionLevel::Owners,
        };
        let mut event = RunModCommandEvent {
            source: &source,
            command: &invocation,
            cancelled: false,
        };
        assert_eq!(run(&mut host, &mut event), Flow::Cancel);

        let written = record_at(&host, level, elsewhere).expect("Rivendell's record is still there");
        assert_eq!(written.name, "Rivendell");
        assert_eq!(
            written.members.rank_of(OWNER),
            crate::colony::Rank::Neutral,
            "the abandoned owner left colony 2"
        );
        assert_eq!(
            written.members.rank_of(99),
            crate::colony::Rank::Neutral,
            "the officer of colony 1 gained nothing in colony 2"
        );
        let untouched = record_at(&host, level, MAIN).expect("Bridgewater's record is still there");
        assert_eq!(
            untouched.members.rank_of(OWNER),
            crate::colony::Rank::Owner,
            "colony 1 was never written"
        );
        // And `write_colony` did not reindex colony 2 onto colony 1's block.
        let claims = host.claims();
        assert_eq!(claims.colony_at(MAIN), Some((MAIN, ID)));
        assert_eq!(claims.colony_at(elsewhere), Some((elsewhere, 8)));
    }

    /// The same write from a source outside every colony: the index names colony
    /// 2, so its record is reachable even though no anchor stands here.
    #[test]
    fn a_write_outside_every_colony_reaches_the_colony_it_names() {
        let (mut host, elsewhere) = two_colonies();
        let level = host.host.level.level();
        let invocation = CommandInvocation::new(
            vec![ROOT.to_owned(), "setAbandoned".to_owned()],
            colony_id(8),
            DimensionKey::OVERWORLD,
            [0.5, 64.0, 0.5],
        );
        let told = left_indexed(&mut host, &invocation);
        assert_eq!(
            told[0], "Set [abandoned] as owner of colony Rivendell",
            "the answer is sent"
        );
        let written = record_at(&host, level, elsewhere).expect("Rivendell's record is still there");
        assert_eq!(
            written.members.rank_of(OWNER),
            crate::colony::Rank::Neutral,
            "the write happened with no anchor at all"
        );
        let untouched = record_at(&host, level, MAIN).expect("Bridgewater's record is still there");
        assert_eq!(untouched.members.rank_of(OWNER), crate::colony::Rank::Owner);
    }

    /// `@here` reads the claim book, and the book holds the one chunk the read
    /// proved: the main building's. Standing on it names its colony.
    #[test]
    fn standing_on_a_main_building_resolves_here_to_that_colony() {
        let mut host = StoreHost::new();
        let level = host.host.level.level();
        host.host.level.put_block(MAIN, hut::BLOCK_ID, None);
        host.host.level.put_data(MAIN, Compound::new());
        write_colony(&mut host, level, MAIN, &colony()).expect("the record holder stands");
        let invocation = CommandInvocation::new(
            vec![ROOT.to_owned(), "chunkstatus".to_owned()],
            vec![CommandArgument::new(
                "colonyID".to_owned(),
                CommandArgumentValue::String("@here".to_owned()),
            )],
            DimensionKey::OVERWORLD,
            at_main(),
        );
        let told = left_indexed(&mut host, &invocation);
        assert_eq!(
            told[0], "ID: 7 Name: Bridgewater",
            "`@here` resolved to the anchored colony instead of `UnknownColony`"
        );
        assert_eq!(
            told[1], "Loaded chunks: 1",
            "the one claim this wiring can state, and no invented ones"
        );
    }

    /// Run `/colony info @here` from `at`, as the console, and read the lines.
    fn info_here(host: &mut FakeHost, at: [f64; 3]) -> Vec<String> {
        let invocation = CommandInvocation::new(
            vec![ROOT.to_owned(), "info".to_owned()],
            vec![CommandArgument::new(
                "colonyID".to_owned(),
                CommandArgumentValue::String("@here".to_owned()),
            )],
            DimensionKey::OVERWORLD,
            at,
        );
        left(host, &invocation)
    }

    /// The name the read hands back for the same invocation, read on its own.
    fn refusal_of(host: &FakeHost, at: [f64; 3]) -> Option<&'static str> {
        let invocation = CommandInvocation::new(
            vec![ROOT.to_owned(), "info".to_owned()],
            vec![CommandArgument::new(
                "colonyID".to_owned(),
                CommandArgumentValue::String("@here".to_owned()),
            )],
            DimensionKey::OVERWORLD,
            at,
        );
        World::read(host, &invocation, &colony_claims::Claims::new())
            .refusal()
            .map(|refusal| refusal.name())
    }

    /// The command's own lines are untouched, and the town hall's numbers are
    /// appended from the same record — citizens included, which is the number
    /// `commands::reply::info` already prints.
    #[test]
    fn info_appends_the_four_numbers_of_the_record_it_read() {
        let mut host = FakeHost::new();
        let mut town = colony();
        town.set_level(3);
        town.citizens.push(Citizen::new(2, "Bram"));
        host.level.put_block(MAIN, hut::BLOCK_ID, None);
        host.level.put_data(
            MAIN,
            Compound::from([(
                KEY_RECORD.into(),
                Tag::Compound(town.to_compound()),
            )]),
        );

        let facts = wire_commands::read(&host, host.level.level(), MAIN, None)
            .facts(&Tree::load().expect("the shipped table loads"))
            .expect("the record stands here");
        assert_eq!(
            (facts.id, facts.level, facts.citizens, facts.buildings),
            (ID, 3, 2, 1),
            "the numbers are the record's own"
        );

        let told = info_here(&mut host, at_main());
        let before: Vec<String> = vec![
            "ID: 7 Name: Bridgewater".to_owned(),
            format!("Mayor: {}", uuid::to_text(OWNER)),
            "Citizens: 2".to_owned(),
            format!("Coordinates: x={} y={} z={}", MAIN[0], MAIN[1], MAIN[2]),
        ];
        assert_eq!(
            told[..4],
            before[..],
            "the four lines `commands::reply::info` wrote before this change"
        );
        assert_eq!(
            told[6..9],
            ["Level: 3", "Buildings: 1", "Research: none"],
            "then the numbers only the record can answer — after the member list"
        );
        assert_eq!(
            told[9..],
            [
                "Citizen 1: Job: none, Refusal: none",
                "Citizen 2: Job: none, Refusal: none",
            ],
            "then one line per citizen, in record order; neither names an entity"
        );
        assert_eq!(
            told[2],
            format!("Citizens: {}", facts.citizens),
            "the citizens line and `Access::facts` are the same record"
        );
    }

    /// One line per citizen, in record order: the job and the refusal the
    /// attachment holds, then `none` / `none` for a citizen whose record names no
    /// entity. The record's `entity` key is what ties the two together.
    #[test]
    fn info_names_each_citizens_job_and_refusal_in_record_order() {
        use crate::jobs::Job;
        use crate::wire_tick::citizen::{Saved, CITIZEN};
        use mod_api::Holder;

        let mut host = FakeHost::new();
        let mut town = colony();
        town.citizens[0] = Citizen::new(1, "Ada").with_entity(1);
        town.citizens.push(Citizen::new(2, "Bram"));
        host.level.put_block(MAIN, hut::BLOCK_ID, None);
        host.level.put_data(
            MAIN,
            Compound::from([(KEY_RECORD.into(), Tag::Compound(town.to_compound()))]),
        );
        // Citizen 1 is alive in this world: without its mob in the level,
        // `World::read`'s `prune_dead` would drop it from the record it reads.
        host.level.spawn(1, crate::citizen::KIND, Vec::new());
        let mut refused = Saved::with_job(Job::Builder);
        refused.unported = Some(Job::Builder);
        CITIZEN
            .set(host.attachments(), Holder::Entity(1), refused)
            .expect("the attachment store answers");

        let told = info_here(&mut host, at_main());
        assert_eq!(
            told[9..],
            [
                "Citizen 1: Job: Builder, Refusal: Builder",
                "Citizen 2: Job: none, Refusal: none",
            ],
            "a Builder that refused, then an unattached citizen: none / none"
        );
    }

    /// One test per way the walk ends with no colony: the shared Java sentence,
    /// then the cause. Four situations Java cannot tell apart, four names here.
    #[test]
    fn an_info_where_no_block_entity_stands_names_the_walk_and_java_sentence() {
        let mut host = FakeHost::new();
        assert_eq!(
            info_here(&mut host, [1.5, 64.0, 3.5]),
            ["There is no colony here"],
            "Java's sentence alone: there is nothing here to describe"
        );
        assert_eq!(
            refusal_of(&host, [1.5, 64.0, 3.5]),
            Some("wire_commands.refusal.no_colony_here")
        );
    }

    #[test]
    fn an_info_on_a_block_entity_with_no_record_names_no_record() {
        let mut host = FakeHost::new();
        host.level.put_block(MAIN, hut::BLOCK_ID, None);
        host.level.put_data(
            MAIN,
            Compound::from([("unrelated".into(), Tag::Int(1))]),
        );
        assert_eq!(
            info_here(&mut host, at_main()),
            ["There is no colony here (no colony record in the block entity at 10 64 10)"],
            "a block entity that holds neither a record nor a link"
        );
        assert_eq!(
            refusal_of(&host, at_main()),
            Some("wire_commands.refusal.no_record")
        );
    }

    #[test]
    fn an_info_on_a_deleted_record_names_the_deletion() {
        let mut host = FakeHost::new();
        host.level.put_block(MAIN, hut::BLOCK_ID, None);
        host.level.put_data(
            MAIN,
            Compound::from([(KEY_RECORD.into(), Tag::Compound(Compound::new()))]),
        );
        assert_eq!(
            info_here(&mut host, at_main()),
            ["There is no colony here (the record at 10 64 10 was deleted)"],
            "the key is there and the colony is gone"
        );
        assert_eq!(
            refusal_of(&host, at_main()),
            Some("wire_commands.refusal.deleted_record")
        );
    }

    #[test]
    fn an_info_on_a_hut_whose_link_lies_names_the_stale_link() {
        let mut host = world();
        // The hut at HUT says colony 8; the record at MAIN holds 7.
        host.level.put_block(HUT, hut::BLOCK_ID, None);
        host.level.put_data(HUT, hut::initial_data());
        assert!(host.level.merge_at(HUT, hut::with_colony(ID + 1, MAIN)));
        assert_eq!(
            info_here(&mut host, [4.5, 64.0, -1.5]),
            [
                "There is no colony here (the hut at 4 64 -2 names colony 8, \
                 but the record there holds another)"
            ],
            "the link is not followed: the record is another colony's"
        );
        assert_eq!(
            refusal_of(&host, [4.5, 64.0, -1.5]),
            Some("wire_commands.refusal.stale_link")
        );
    }
}
