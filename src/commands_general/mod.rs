//! The nine commands of `/minecolonies` that are about the source, not a colony:
//! `whoami`, `whereami`, `resetsupplies`, `forceunloadchunks`, `prune-world-now`,
//! `scan`, and the three its sibling module already answers.
//!
//! Java reference: `core/commands/generalcommands/` — 9 files, 1 050 lines
//! (`CommandWhoAmI`, `CommandWhereAmI`, `CommandResetPlayerSupplies`,
//! `CommandUnloadForcedChunks`, `CommandPruneWorld`, `ScanCommand`, `CommandGetRanks`,
//! `CommandBackup`, `CommandHelp`) — registered flat under the root literal by
//! `EntryPoint.java:91-99`, and **not** under `mc`: `ScanCommand` is the one of the
//! nine the alias tree does not carry (`:110-118`).
//!
//! **No host call.** A command that runs has already been parsed by the game's
//! dispatcher (`crates/horizon-mod-vocab/src/command/mod.rs:140-170`); this module
//! decides, on data alone, what the words mean, who may type them, what the player
//! reads, and what the caller must still do. The world actions are named by
//! [`Effect`] and never performed — `MANQUANT.md` §1 says what the wiring still owes.
//!
//! **The four files.**
//!
//! | File | Question |
//! | --- | --- |
//! | `reply` | what the player reads, with Java's keys and Java's own English |
//! | `scan` | the box, the volume and the file name of one `/scan` |
//! | `prune` | which region files the prune deletes, and which it keeps |
//! | `mod` (here) | the table, the parser, [`run`], the refusals and the effects |
//!
//! **Raccordable, so raccordé.** None of the four lookups these commands need is
//! re-implemented: the colony a player owns (`getIColonyByOwner`) is
//! [`crate::manager::Manager::owned_by`], the closest colony (`getClosestColony`) is
//! [`crate::manager::Manager::closest`], "is this position inside a colony"
//! (`isCoordinateInAnyColony`) is [`crate::manager::Manager::is_in_any_colony`], and
//! the buildings the prune protects come from `Colony::buildings`. The three commands
//! the sibling module ported (`ranks`, `backup`, `help`) are **not** ported again:
//! [`route`] names `commands::citizen_admin` for them and [`run`] refuses to answer
//! them, so the one implementation stays the one implementation.
//!
//! **The order is Java's, and each command's own.** `IMCOPCommand` asks for level 4
//! before anything is read (`resetsupplies`, `prune-world-now`), `IMCCommand` asks for
//! a player or level 4 (`whoami`, `whereami`), `CommandUnloadForcedChunks` asks for a
//! **creative player**, and `ScanCommand` — a Structurize `AbstractCommand`, not a
//! MineColonies one — asks for nothing at all: its creative test only prints and
//! returns nothing (`ScanCommand.java:278-281`), so a non-creative player's scan still
//! runs. [`run`] follows that, command by command, and the report states the five
//! places where the port *does not* follow Java's silence.
//!
//! **One refusal type, one name.** Java answers a bad usage through Brigadier, a
//! missing right by *not running*, and two of the six by **throwing** (`prune`'s
//! radius, `prune`'s region names, `whoami`/`whereami` from a console) — all three
//! come back as `0` with a log line and no sentence. The port needs its own names:
//! [`Refusal`], whose [`Refusal::name`] is a stable, namespaced string.

pub mod prune;
pub mod reply;
pub mod scan;

use std::collections::{BTreeMap, BTreeSet};

use mod_api::Text;

use crate::commands::{rules, Actor, Refusal as ColonyRefusal};
use crate::manager::Manager;

/// What the server configuration says about a scan.
///
/// One field, because one of the nine commands reads one setting — and it is not
/// MineColonies' config at all: `schematicBlockLimit` is Structurize's
/// (`structurize/config/ServerConfiguration.java:50`, `:78`), default **100000**,
/// clamped by Forge between 1000 and 1000000. `CommandPruneWorld` and the rest read
/// nothing but permission levels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: one integer, matching the one config field these commands read
pub struct Config {
    /// `schematicBlockLimit`: the largest box, in blocks, a scan may copy
    /// (`ScanCommand.java:132`).
    pub schematic_block_limit: i32,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            schematic_block_limit: 100_000,
        }
    }
}

impl Config {
    /// The largest limit the config accepts (`:78`), for a test that wants the
    /// refusal out of the way.
    pub fn unlimited() -> Config {
        Config {
            schematic_block_limit: 1_000_000,
        }
    }
}

/// Why a command did nothing. Every variant is a rule that fired, never a bare
/// `false`.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// A refusal the colony tree already names: a source that is neither a player nor
    /// level 4 (`IMCCommand.java:87-90`), an argument that is not the number a usage
    /// takes, or a colony that is not there. Passed through unchanged.
    Colony(ColonyRefusal),
    /// No word after the root literal. Every one of the nine is a bare literal with
    /// no executor, so Java's dispatcher answers "incomplete command"
    /// (`CommandTree.java:27`, `:60-67`).
    MissingSubcommand,
    /// A word no command of this tree answers to.
    UnknownSubcommand { word: String },
    /// A required argument is absent.
    MissingArgument {
        name: &'static str,
        usage: String,
    },
    /// More words than the usage takes.
    UnexpectedArgument { word: String, usage: String },
    /// A word of the right sort that cannot be read as the argument's value: the
    /// prune's stage below 1, its radius outside 100..=5000
    /// (`CommandPruneWorld.java:171-173`).
    BadArgument {
        name: &'static str,
        word: String,
        expected: &'static str,
    },
    /// Three words that are not a block position.
    BadPosition { word: String },
    /// A player without permission level 4 running an `IMCOPCommand`, and **a player
    /// only**: `IMCOPCommand.java:20-38` answers a non-player without level 4 in
    /// silence, which is [`Refusal::NotAPlayer`]'s case below.
    NotOperator,
    /// The source is not a player, in a command that needs one. Two Java shapes:
    /// `CommandWhereAmI.java:27` calls `blockPosition()` on a null entity and
    /// `CommandWhoAmI.java:36` casts it to `Player` — both throw, both are caught by
    /// `IMCCommand.java:73-78`, and the player reads nothing. `resetsupplies` and
    /// `prune-world-now` reach the same silence through
    /// `IMCOPCommand.java:28-31`.
    NotAPlayer,
    /// A player who is not in creative mode, which `CommandUnloadForcedChunks`
    /// requires (`:44-48`) and `ScanCommand` only warns about (`:278-281`).
    NotCreative,
    /// The source has no block position to read — the console, in `whereami`
    /// (`CommandWhereAmI.java:27`).
    NoPosition,
    /// A name the roster does not know, or a player who is not connected:
    /// `PlayerList.getPlayerByName` answers `null` for both
    /// (`CommandResetPlayerSupplies.java:30-43`).
    UnknownPlayer { name: String },
    /// A name no **profile cache** answers to, which Brigadier refuses before the
    /// command runs (`ScanCommand.java:328`) — a different sentence from
    /// [`Refusal::UnknownPlayer`], because it is a different layer.
    ProfileUnknown { name: String },
    /// A scan whose player is neither named nor the source: Java sends Structurize's
    /// "Couldn't find player to save the scan!" (`ScanCommand.java:289`, `:299`).
    NoScanPlayer,
    /// `prune-world-now <stage>` with `stage >= 3` and no radius: Java calls
    /// `IntegerArgumentType.getInteger(context, RADIUS_ARG)` on a branch where the
    /// argument does not exist (`:75`) and the `IllegalArgumentException` is swallowed
    /// by `IMCCommand.java:73-78`.
    RadiusRequired,
    /// `prune-world-now` in a level with no `region` folder: `listFiles()` answered
    /// `null` and `:97` dereferenced it.
    NoRegionFolder { dimension: String },
    /// A region file whose second or third part is not a number (`:108-109`).
    BadRegionName {
        file: String,
        part: &'static str,
        word: String,
    },
    /// A command of this tree that its **sibling** module answers. Never shown to a
    /// player: it means the wiring asked the wrong module.
    Delegated {
        command: &'static str,
        module: &'static str,
    },
}

impl Refusal {
    /// A stable name for logs and tests, namespaced like a registry entry.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Colony(inner) => inner.name(),
            Self::MissingSubcommand => "general.command.missing_subcommand",
            Self::UnknownSubcommand { .. } => "general.command.unknown_subcommand",
            Self::MissingArgument { .. } => "general.command.missing_argument",
            Self::UnexpectedArgument { .. } => "general.command.unexpected_argument",
            Self::BadArgument { .. } => "general.command.bad_argument",
            Self::BadPosition { .. } => "general.command.bad_position",
            Self::NotOperator => "general.command.not_operator",
            Self::NotAPlayer => "general.command.not_a_player",
            Self::NotCreative => "general.command.not_creative",
            Self::NoPosition => "general.command.no_position",
            Self::UnknownPlayer { .. } => "general.command.unknown_player",
            Self::ProfileUnknown { .. } => "general.command.profile_unknown",
            Self::NoScanPlayer => "general.command.no_scan_player",
            Self::RadiusRequired => "general.command.prune.radius_required",
            Self::NoRegionFolder { .. } => "general.command.prune.no_region_folder",
            Self::BadRegionName { .. } => "general.command.prune.bad_region_name",
            Self::Delegated { .. } => "general.command.delegated",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.name())
    }
}

/// What the caller must still do, once the answer is built. Every variant is a world
/// action this crate cannot perform: no host is called here.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the five world actions these commands order
pub enum Effect {
    /// Nothing outside the answer changed.
    None,
    /// `player.awardStat(Stats.ITEM_USED.get(ModItems.supplyChest), -1)`
    /// (`CommandResetPlayerSupplies.java:45`).
    ///
    /// **The whole reset is that one subtraction**, and the sign is the point:
    /// `awardStat` adds to the counter Java keeps for the used item, and MineColonies
    /// reads that counter to decide whether the player already placed a supply camp or
    /// ship. The port therefore owes a *signed award* — a host that set the counter to
    /// zero "instead" would not be doing the same thing, and must say so rather than
    /// substitute one for the other. What the counter does with the negative value is
    /// vanilla's business, not this command's; the port orders the award Java orders.
    ResetSupplies { player: u128 },
    /// `((ServerLevel) world).setChunkForced(x, z, false)` for **every** chunk in
    /// `chunkMap.visibleChunkMap` (`CommandUnloadForcedChunks.java:33-36`).
    ///
    /// Java walks the chunk map — the chunks loaded *for this source* — and not the
    /// forced-chunk list, so a forced chunk outside the caller's view is not touched
    /// by this command. The host owes the same walk, and the port names it rather than
    /// asking for "every forced chunk", which would be a different (larger) operation.
    UnloadForcedChunks { dimension: String },
    /// Delete the region files of the plan, then answer with
    /// [`reply::prune_deleted`], [`reply::prune_failed`] and [`reply::prune_total`]
    /// (`CommandPruneWorld.java:113-127`).
    ///
    /// **The list is computed here, the deletion happens there**: the port has no
    /// filesystem hook, so [`Session::with_regions`] takes the listing and
    /// [`prune::plan`] decides. Order matters: Java prints the per-file lines *while*
    /// deleting, then the total, and a file it could not delete is a line, not a
    /// failure.
    PruneWorld {
        dimension: String,
        regions: Vec<prune::Region>,
    },
    /// Copy the box into a `.blueprint` for `player` (`ScanCommand.java:158-174`).
    ///
    /// Four obligations, each from a line of the Java:
    ///
    /// 1. the blueprint is **named** `file` — `.blueprint` included, style directory
    ///    and all — and the message Java sends carries
    ///    `fileName.toLowerCase(Locale.US)` (`:174`), so a name typed in capitals is
    ///    saved lower case;
    /// 2. `anchor` is the position the player gave as `anchor_pos`, or `None`; the
    ///    primary block offset of the blueprint is what `BlueprintUtil.createBlueprint`
    ///    computes from it (`:160`), and it is Java's to compute — this crate does not
    ///    guess a default and does not pretend the anchor is the box's middle;
    /// 3. `style` non-empty means the second half of Java runs too: the jigsaw rename
    ///    and the `.nbt` export of `:180-272`, which this crate **cannot** order —
    ///    `MANQUANT.md` §4;
    /// 4. entities are included: `saveEntities` is `true` on this path (`:304`).
    Scan {
        player: u128,
        from: [i32; 3],
        to: [i32; 3],
        anchor: Option<[i32; 3]>,
        file: String,
        style: Option<String>,
    },
}

/// What a command answered, and what the caller must still do.
///
/// `success` is Java's return value, where `0` is "did nothing" and `1` "ran"
/// (`IMCCommand.java:96-98`) — with **three exceptions this port states instead of
/// copying**, because the port's `success` is what gates the [`Effect`]
/// (`wiring.rs:103`):
///
/// - `whereami` answers `0` on every path, including the two that print a sentence
///   (`CommandWhereAmI.java:33`, `:41`, `:49`). The port keeps the `0`: no effect is
///   lost, and the lines are shown whatever `success` says.
/// - `prune-world-now` answers `0` **after deleting files** (`:128`). The port answers
///   `true` there: a `false` would drop the deletion the player was told about.
/// - `scan` answers `1` even when its own body refused to save anything
///   (`:305` after `:126`/`:134`). The port keeps the `1` and the lying sentence, in
///   Java's order, because a caller cannot unsay it.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: this port's own answer, built only by `run`
pub struct Answer {
    pub success: bool,
    pub lines: Vec<Text>,
    pub effect: Effect,
}

impl Answer {
    /// The answer of a refusal: the rule that fired, said out loud.
    pub fn refused(refusal: &Refusal) -> Answer {
        Answer {
            success: false,
            lines: reply::refusal(refusal),
            effect: Effect::None,
        }
    }
}

/// The precondition a command inherits from the interface it implements.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the four preconditions these nine commands have
pub enum Authority {
    /// `IMCCommand` (`:87-90`): a player, or permission level 4.
    Everyone,
    /// `IMCOPCommand` (`:20-38`): level 4, and a player without it is told so.
    Operator,
    /// `CommandUnloadForcedChunks.checkPreCondition` (`:44-48`): a player **in
    /// creative mode**, nothing else.
    CreativePlayer,
    /// No precondition at all: `ScanCommand` extends Structurize's `AbstractCommand`
    /// (`:61`), whose `build()` only wires the arguments, and its own creative test
    /// prints and carries on (`:278-281`).
    Unchecked,
}

/// One of the nine, in the order `EntryPoint.java:91-99` registers them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the nine files of `core/commands/generalcommands/`
pub enum Subcommand {
    WhereAmI,
    WhoAmI,
    Ranks,
    ForceUnloadChunks,
    Backup,
    ResetSupplies,
    Help,
    Scan,
    PruneWorldNow,
}

impl Subcommand {
    /// Every command, in Java's registration order.
    pub const ALL: [Subcommand; 9] = [
        Subcommand::WhereAmI,
        Subcommand::WhoAmI,
        Subcommand::Ranks,
        Subcommand::ForceUnloadChunks,
        Subcommand::Backup,
        Subcommand::ResetSupplies,
        Subcommand::Help,
        Subcommand::Scan,
        Subcommand::PruneWorldNow,
    ];

    /// The word this command answers to — each is its `getName()`:
    /// `CommandWhereAmI.java:58`, `CommandWhoAmI.java:54`, `CommandGetRanks.java:132`,
    /// `CommandUnloadForcedChunks.java:58`, `CommandBackup.java:40`,
    /// `CommandResetPlayerSupplies.java:63`, `CommandHelp.java:49`, `ScanCommand.java:66`,
    /// `CommandPruneWorld.java:164`.
    pub fn name(self) -> &'static str {
        match self {
            Self::WhereAmI => "whereami",
            Self::WhoAmI => "whoami",
            Self::Ranks => "ranks",
            Self::ForceUnloadChunks => "forceunloadchunks",
            Self::Backup => "backup",
            Self::ResetSupplies => "resetsupplies",
            Self::Help => "help",
            Self::Scan => "scan",
            Self::PruneWorldNow => "prune-world-now",
        }
    }

    /// The arguments, in the SDK's usage syntax
    /// (`crates/horizon-mod-vocab/src/command/types.rs:1-16`), which is also the
    /// documentation of what each takes.
    ///
    /// `scan` is the one that does not fit on one line: Java's tree branches, and
    /// [`Subcommand::usages`] spells the five branches out.
    pub fn tail(self) -> &'static str {
        match self {
            // `CommandWhoAmI` and `CommandWhereAmI` override no `build()`: the bare
            // literal (`IMCCommand.java:23-26`).
            Self::WhereAmI | Self::WhoAmI => "",
            // `CommandUnloadForcedChunks.build()` (`:61-65`) is
            // `newLiteral(getName()).executes(...)` and nothing else: one literal, **no
            // argument**, exactly like `backup` and `help` — the one difference is the
            // precondition it overrides (`:44-48`, a creative player).
            Self::ForceUnloadChunks => "",
            // `StringArgumentType.string()` (`CommandResetPlayerSupplies.java:54`): one
            // word, quotes allowed.
            Self::ResetSupplies => "<playername:word>",
            // `CommandPruneWorld.java:170-174`: `integer(1)`, then `integer(100, 5000)`.
            Self::PruneWorldNow => "[stage:integer] [radius:integer]",
            // The shortest branch of `ScanCommand.build()` (`:351-365`).
            Self::Scan => "<pos1:block_pos> <pos2:block_pos>",
            // Answered by the sibling module; its own table says what it takes.
            Self::Ranks => crate::commands::citizen_admin::Subcommand::Ranks.tail(),
            Self::Backup => crate::commands::citizen_admin::Subcommand::Backup.tail(),
            Self::Help => crate::commands::citizen_admin::Subcommand::Help.tail(),
        }
    }

    /// The usage as it will be registered, for a command that takes one.
    pub fn usage(self) -> String {
        let tail = self.tail();
        if tail.is_empty() {
            self.name().to_owned()
        } else {
            format!("{} {}", self.name(), tail)
        }
    }

    /// Every usage to register for this command. One for eight of them; **five** for
    /// `scan`, because `ScanCommand.build()` is a branch, not a chain
    /// (`:353-364`): the anchor and the player argument are siblings, and Brigadier
    /// tries them in the order they are declared — `anchor_pos` first, which is why
    /// `scan 0 0 0 1 1 1 2 2 2` is an anchor and not a player called `2`.
    pub fn usages(self) -> Vec<String> {
        if self != Self::Scan {
            return vec![self.usage()];
        }
        let box_and_anchor = "<pos1:block_pos> <pos2:block_pos>";
        vec![
            self.usage(),
            format!("scan {box_and_anchor} <anchor_pos:block_pos>"),
            format!("scan {box_and_anchor} <player:word>"),
            format!("scan {box_and_anchor} <player:word> <filename:word>"),
            format!("scan {box_and_anchor} <player:word> <filename:word> <anchor_pos:block_pos>"),
        ]
    }

    /// The interface the command implements, hence its precondition.
    pub fn authority(self) -> Authority {
        match self {
            // `IMCCommand` (`CommandWhoAmI.java:16`, `CommandWhereAmI.java:15`).
            Self::WhoAmI | Self::WhereAmI => Authority::Everyone,
            // `IMCOPCommand`: `CommandResetPlayerSupplies.java:19`,
            // `CommandPruneWorld.java:27`.
            Self::ResetSupplies | Self::PruneWorldNow => Authority::Operator,
            // A player in creative mode, and nothing else (`:44-48`).
            Self::ForceUnloadChunks => Authority::CreativePlayer,
            // Structurize's `AbstractCommand`, no precondition of its own.
            Self::Scan => Authority::Unchecked,
            // The sibling's table: `ranks` and `backup` are `IMCOPCommand`
            // (`CommandGetRanks.java:27`, `CommandBackup.java:12`), `help` is a plain
            // `IMCCommand` (`CommandHelp.java:15`).
            Self::Ranks | Self::Backup => Authority::Operator,
            Self::Help => Authority::Everyone,
        }
    }

    /// The sibling command that answers this word, if this module does not.
    ///
    /// Three of the nine were ported with the citizen commands — `ranks`, `backup` and
    /// `help` are in `commands::citizen_admin` because they are the three general
    /// commands a citizen admin session needs. The port keeps **one** implementation:
    /// [`route`] names the sibling, [`run`] refuses to answer, and a test holds the
    /// two tables together.
    pub fn delegated(self) -> Option<crate::commands::citizen_admin::Subcommand> {
        use crate::commands::citizen_admin::Subcommand as Sibling;
        match self {
            Self::Ranks => Some(Sibling::Ranks),
            Self::Backup => Some(Sibling::Backup),
            Self::Help => Some(Sibling::Help),
            _ => None,
        }
    }
}

/// One command of the tree: what it takes, and what it demands.
#[derive(Clone, Copy, Debug)]
// exhaustive: static data, read only
pub struct Spec {
    pub kind: Subcommand,
    pub authority: Authority,
}

/// The tree. **The one table**: `SPECS` decides the usages, the parser's word list
/// and the three authority checks, so none of them can drift.
pub const SPECS: [Spec; 9] = [
    // `CommandWhereAmI` — plain `IMCCommand` (`:15`), and its body reads the source as
    // an entity, so a console dies on `:27`.
    Spec {
        kind: Subcommand::WhereAmI,
        authority: Authority::Everyone,
    },
    // `CommandWhoAmI` — plain `IMCCommand` (`:16`), same cast at `:32`.
    Spec {
        kind: Subcommand::WhoAmI,
        authority: Authority::Everyone,
    },
    // `CommandGetRanks` — `IMCOPCommand` (`:27`). Delegated.
    Spec {
        kind: Subcommand::Ranks,
        authority: Authority::Operator,
    },
    // `CommandUnloadForcedChunks` — `IMCCommand` whose precondition it overrides
    // (`:43-48`): a creative player.
    Spec {
        kind: Subcommand::ForceUnloadChunks,
        authority: Authority::CreativePlayer,
    },
    // `CommandBackup` — `IMCOPCommand` (`:12`). Delegated.
    Spec {
        kind: Subcommand::Backup,
        authority: Authority::Operator,
    },
    // `CommandResetPlayerSupplies` — `IMCOPCommand` (`:19`).
    Spec {
        kind: Subcommand::ResetSupplies,
        authority: Authority::Operator,
    },
    // `CommandHelp` — plain `IMCCommand` (`:15`), and its body answers a non-player
    // with silence (`:29-33`). Delegated.
    Spec {
        kind: Subcommand::Help,
        authority: Authority::Everyone,
    },
    // `ScanCommand` — Structurize's `AbstractCommand`, no precondition (`:61`).
    Spec {
        kind: Subcommand::Scan,
        authority: Authority::Unchecked,
    },
    // `CommandPruneWorld` — `IMCOPCommand` (`:27`).
    Spec {
        kind: Subcommand::PruneWorldNow,
        authority: Authority::Operator,
    },
];

/// The spec of one command. Every variant is in the table, which a test holds, so the
/// lookup cannot come back empty on a tree this crate built.
pub fn spec_of(kind: Subcommand) -> &'static Spec {
    SPECS
        .iter()
        .find(|spec| spec.kind == kind)
        .expect("the tree lists every command")
}

/// The spec a typed word names. Aliases: none — the nine names of `getName()` are
/// the only words Java answers to.
pub fn spec_for(word: &str) -> Option<&'static Spec> {
    SPECS.iter().find(|spec| spec.kind.name() == word)
}

/// Every usage to register, `scan`'s five branches included.
///
/// **Four of them are for level 4 at registration** — `resetsupplies`,
/// `prune-world-now`, `ranks`, `backup` — and the SDK carries that per usage
/// (`Command::op(usage, level)` in
/// `crates/horizon-mod-vocab/src/command/types.rs`). This module still checks
/// [`Authority`] **at run time**, because the registration level is the tree's shape
/// and the precondition is the command's rule: a level-4 console passes
/// `IMCOPCommand.java:20-27`, a *player* without level 4 is refused with a message
/// (`:28-37`), and a command-block source is refused in silence (`:28-31`). The wiring
/// applies the level; `MANQUANT.md` §1 says what it still has to do.
pub fn usages() -> Vec<String> {
    SPECS.iter().flat_map(|spec| spec.kind.usages()).collect()
}

/// The module that answers the three delegated words, named once so the answer and
/// the routing cannot disagree about it.
pub const DELEGATE: &str = "commands::citizen_admin";

/// Which module answers a word of `/minecolonies`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two modules that answer these nine words, and nobody
pub enum Route {
    General(Subcommand),
    /// `commands::citizen_admin` owns it: [`Subcommand::delegated`] says which of its
    /// rows.
    CitizenAdmin(crate::commands::citizen_admin::Subcommand),
    /// No command of this tree, and not the sibling's either.
    Unknown,
}

/// The routing table for the nine words: this module, or the sibling's.
pub fn route(word: &str) -> Route {
    match spec_for(word) {
        Some(spec) => match spec.kind.delegated() {
            Some(sibling) => Route::CitizenAdmin(sibling),
            None => Route::General(spec.kind),
        },
        None => Route::Unknown,
    }
}

/// Who is running the command: the two facts [`Actor`] carries, plus the four Java
/// reads off a `CommandSourceStack` that the colony tree never asks for.
///
/// `creative` is the one this tree needs and [`Actor`] does not carry: the creative
/// flag is not a permission level (`CommandUnloadForcedChunks.java:47` asks both, and
/// an operator in survival fails it). `at` and `name` are the source's own, and
/// `dimension` is the level it runs in — Java takes it from
/// `context.getSource().getLevel()` (`CommandPruneWorld.java:79`) and from
/// `sender.level` (`CommandUnloadForcedChunks.java:32`).
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own view of a command source
pub struct Source {
    pub actor: Actor,
    pub creative: bool,
    /// `sender.blockPosition()` — `None` for the console.
    pub at: Option<[i32; 3]>,
    /// `sender.getDisplayName().getString()` (`CommandWhoAmI.java:42`) — empty for the
    /// console.
    pub name: String,
    /// The level the command runs in, as Java saves a dimension id.
    pub dimension: String,
}

impl Source {
    /// A player, in survival.
    pub fn player(player: u128, name: &str, at: [i32; 3], dimension: &str) -> Source {
        Source {
            actor: Actor::player(player),
            creative: false,
            at: Some(at),
            name: name.to_owned(),
            dimension: dimension.to_owned(),
        }
    }

    /// A player at permission level 4, in survival.
    pub fn operator(player: u128, name: &str, at: [i32; 3], dimension: &str) -> Source {
        Source {
            actor: Actor::operator(player),
            creative: false,
            at: Some(at),
            name: name.to_owned(),
            dimension: dimension.to_owned(),
        }
    }

    /// The same source, in creative mode.
    pub fn as_creative(mut self) -> Source {
        self.creative = true;
        self
    }

    /// The console: no player, level 4, no position, no name.
    pub fn console(dimension: &str) -> Source {
        Source {
            actor: Actor::console(),
            creative: false,
            at: None,
            name: String::new(),
            dimension: dimension.to_owned(),
        }
    }
}

/// The player directory these commands read, and nothing else.
///
/// Java asks two different things of it, and they are not the same list:
/// `PlayerList.getPlayerByName` answers for **connected** players
/// (`CommandResetPlayerSupplies.java:30`) and `GameProfileArgument` reads the **profile
/// cache**, which also knows players who are offline (`ScanCommand.java:328`). One
/// roster carries both, because a connected player is always in the cache.
///
/// `commands::Fleet` carries the same three answers for the colony tree; this module
/// does not use it, because `Fleet` also carries a second colony store and this tree
/// reads the colonies and their claims from one place only,
/// [`crate::manager::Manager`]. If the two are later folded together, this struct is
/// the one place to change.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustive: this port's own view of the player list
pub struct Players {
    names: BTreeMap<u128, String>,
    online: BTreeSet<u128>,
}

impl Players {
    pub fn new() -> Players {
        Players::default()
    }

    /// Records a player the profile cache knows — connected or not.
    pub fn with_name(mut self, player: u128, name: &str) -> Players {
        self.names.insert(player, name.to_owned());
        self
    }

    /// Records a player the server holds in its world.
    pub fn with_online(mut self, player: u128) -> Players {
        self.online.insert(player);
        self
    }

    /// The uuid a typed name names, case-insensitively: the profile cache's keys are
    /// names in lower case (`GameProfileCache`).
    pub fn by_name(&self, name: &str) -> Option<u128> {
        self.names
            .iter()
            .find(|(_, known)| known.eq_ignore_ascii_case(name))
            .map(|(player, _)| *player)
    }

    /// Whether the server holds this player: `PlayerList.getPlayer(UUID)`.
    pub fn is_online(&self, player: u128) -> bool {
        self.online.contains(&player)
    }

    /// `PlayerList.getPlayerByName` (`CommandResetPlayerSupplies.java:30`): one answer
    /// for "nobody is called that" and for "he is offline", because the two are one
    /// `null` in Java.
    pub fn connected(&self, name: &str) -> Option<u128> {
        self.by_name(name).filter(|player| self.is_online(*player))
    }

    /// A player's name, when the roster knows one.
    pub fn name_of(&self, player: u128) -> Option<&str> {
        self.names.get(&player).map(String::as_str)
    }
}

/// Everything a command reads that the crate cannot read for itself: the colonies and
/// their claims, the level, the player roster, the region listing, and the clock the
/// default scan name is built from.
#[derive(Clone, Debug)]
// exhaustive: this port's own view of a server, one command deep
pub struct Session {
    manager: Manager,
    level: String,
    players: Players,
    /// The names in `<world>/region/`, as `File.listFiles()` would answer them.
    /// `None` is "the caller did not list it", which `prune` needs and the other five
    /// never read.
    regions: Option<Vec<String>>,
    /// `System.currentTimeMillis()`, read by `ScanCommand.java:138-139` and — because
    /// of the bug the port keeps — never used.
    now: i64,
}

impl Session {
    /// A session in one level, over one manager, with nobody online and no listing.
    pub fn new(manager: Manager, level: &str) -> Session {
        Session {
            manager,
            level: level.to_owned(),
            players: Players::new(),
            regions: None,
            now: 0,
        }
    }

    /// The player directory.
    pub fn with_players(mut self, players: Players) -> Session {
        self.players = players;
        self
    }

    /// The `region` folder's listing (`CommandPruneWorld.java:97`).
    pub fn with_regions(mut self, regions: Vec<String>) -> Session {
        self.regions = Some(regions);
        self
    }

    /// The clock, in milliseconds.
    pub fn with_now(mut self, millis: i64) -> Session {
        self.now = millis;
        self
    }

    pub fn manager(&self) -> &Manager {
        &self.manager
    }

    pub fn level(&self) -> &str {
        &self.level
    }

    pub fn players(&self) -> &Players {
        &self.players
    }

    pub fn regions(&self) -> Option<&[String]> {
        self.regions.as_deref()
    }

    pub fn now(&self) -> i64 {
        self.now
    }
}

/// One command of the tree, with its arguments read out of the words.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: a closed list of nine commands, mirrored by `Subcommand::ALL`
pub enum Command {
    WhoAmI,
    WhereAmI,
    /// Delegated: the words after it are the sibling's to read (`ranks <playername>
    /// [startpage]`), so this module does not look at them.
    Ranks,
    ResetSupplies {
        player: String,
    },
    ForceUnloadChunks,
    /// Delegated, `backup`.
    Backup,
    /// Delegated, `help`.
    Help,
    PruneWorldNow {
        /// `[stage:integer]`, `0` when absent (`CommandPruneWorld.java:47`).
        stage: i32,
        /// `[radius:integer]`, `None` when absent — which is what makes stage 3 fail
        /// at `:75`.
        radius: Option<i32>,
    },
    Scan {
        from: [i32; 3],
        to: [i32; 3],
        anchor: Option<[i32; 3]>,
        player: Option<String>,
        file: Option<String>,
    },
}

impl Command {
    /// The command this one is, as the table names it.
    pub fn subcommand(&self) -> Subcommand {
        match self {
            Self::WhoAmI => Subcommand::WhoAmI,
            Self::WhereAmI => Subcommand::WhereAmI,
            Self::Ranks => Subcommand::Ranks,
            Self::ResetSupplies { .. } => Subcommand::ResetSupplies,
            Self::ForceUnloadChunks => Subcommand::ForceUnloadChunks,
            Self::Backup => Subcommand::Backup,
            Self::Help => Subcommand::Help,
            Self::PruneWorldNow { .. } => Subcommand::PruneWorldNow,
            Self::Scan { .. } => Subcommand::Scan,
        }
    }
}

/// Read the words after the root literal `/minecolonies`. A usage a refusal names is
/// the one the table declares, so an error can never quote a command that does not
/// exist.
pub fn parse(words: &[&str]) -> Result<Command, Refusal> {
    let Some(word) = words.first().copied() else {
        return Err(Refusal::MissingSubcommand);
    };
    let rest = &words[1..];
    match word {
        // The bare literal: `IMCCommand.java:23-26` attaches no argument to either.
        "whoami" => no_arguments(rest, Subcommand::WhoAmI).map(|()| Command::WhoAmI),
        "whereami" => no_arguments(rest, Subcommand::WhereAmI).map(|()| Command::WhereAmI),
        "forceunloadchunks" => {
            no_arguments(rest, Subcommand::ForceUnloadChunks).map(|()| Command::ForceUnloadChunks)
        }
        // Delegated: the sibling reads `ranks <playername> [startpage]`.
        "ranks" => Ok(Command::Ranks),
        "backup" => no_arguments(rest, Subcommand::Backup).map(|()| Command::Backup),
        "help" => no_arguments(rest, Subcommand::Help).map(|()| Command::Help),
        "resetsupplies" => {
            let spec = Subcommand::ResetSupplies;
            let usage = spec.usage();
            let player = required(rest, 0, "playername", &usage)?;
            only(rest, 1, &usage)?;
            Ok(Command::ResetSupplies {
                player: player.to_owned(),
            })
        }
        "prune-world-now" => parse_prune(rest),
        "scan" => parse_scan(rest),
        other => Err(Refusal::UnknownSubcommand {
            word: other.to_owned(),
        }),
    }
}

/// The pipeline: words in, answer out.
///
/// **The order is Java's, per command**, and the two shapes are not one shape:
///
/// | Step | `IMCOPCommand` (`resetsupplies`, `prune`) | `IMCCommand` (`whoami`, `whereami`) | `CreativePlayer` (`forceunloadchunks`) | `Unchecked` (`scan`) |
/// | --- | --- | --- | --- | --- |
/// | 1 | level 4 (`:20-38`), "Must be OP" for a player | player or level 4 (`:87-90`) | player **and** creative (`:44-48`), silently | the creative *warning* (`:278-281`), which does not stop |
/// | 2 | the work | the source cast to a player, then the work | the work | the player the scan is for (`:283-301`), then the anchor (`:122`), the volume (`:131`), the name (`:138`) |
///
/// A word of the sibling's three commands is refused here, never answered: [`route`]
/// is how the wiring knows to hand it over.
pub fn run(session: &Session, source: &Source, config: Config, words: &[&str]) -> Answer {
    let command = match parse(words) {
        Ok(command) => command,
        Err(refusal) => return Answer::refused(&refusal),
    };
    let spec = spec_of(command.subcommand());

    if spec.kind.delegated().is_some() {
        // `ranks`, `backup` and `help` have one implementation, in the sibling module.
        // Answering them here would be a second one.
        return Answer::refused(&Refusal::Delegated {
            command: spec.kind.name(),
            module: DELEGATE,
        });
    }

    // Step 1 of every Java precondition, in the four shapes the table declares.
    if let Err(refusal) = authorize(spec.authority, source) {
        return Answer::refused(&refusal);
    }

    match command {
        // `CommandWhoAmI.java:26-30`: the source must be a player, and the cast is what
        // Java's `0` is about. Then `getIColonyByOwner` (`:32`) — **every** colony,
        // any dimension (`ColonyManager.java:548-560` walks `getAllColonies()`).
        Command::WhoAmI => {
            let Some(player) = source.actor.player else {
                return Answer::refused(&Refusal::NotAPlayer);
            };
            match session.manager.owned_by(player) {
                Some(colony) => Answer {
                    success: true,
                    lines: reply::whoami(&source.name, colony.name, colony.id, colony.center),
                    effect: Effect::None,
                },
                // `:34-38`: the sentence, then `0`.
                None => Answer {
                    success: false,
                    lines: reply::whoami_no_colony(&source.name),
                    effect: Effect::None,
                },
            }
        }
        // `CommandWhereAmI.java:25-49`. Every path returns `0`, and the two that print
        // something print it all the same.
        Command::WhereAmI => {
            if source.actor.player.is_none() {
                return Answer::refused(&Refusal::NotAPlayer);
            }
            let Some(at) = source.at else {
                return Answer::refused(&Refusal::NoPosition);
            };
            // `getClosestColony` (`:28`) and `isCoordinateInAnyColony` (`:38`) — the
            // manager answers both, with Java's own rule that a claimed chunk whose
            // colony was deleted has **no** closest colony rather than the nearest
            // survivor (`ColonyManager.java:484-488`).
            let Some(colony) = session.manager.closest(&session.level, at) else {
                return Answer {
                    success: false,
                    lines: reply::whereami_no_colony(),
                    effect: Effect::None,
                };
            };
            let distance = distance_2d(at, colony.center);
            if !session.manager.is_in_any_colony(&session.level, at) {
                return Answer {
                    success: false,
                    lines: reply::whereami_close(distance),
                    effect: Effect::None,
                };
            }
            Answer {
                success: false,
                lines: reply::whereami_in(colony.name, colony.id, distance),
                effect: Effect::None,
            }
        }
        // `CommandResetPlayerSupplies.java:29-48`.
        Command::ResetSupplies { player } => {
            // `PlayerList.getPlayerByName`: connected players only, one `null` for the
            // two ways of not being there (`:30-43`).
            let Some(target) = session.players.connected(&player) else {
                return Answer {
                    success: false,
                    lines: reply::refusal(&Refusal::UnknownPlayer { name: player }),
                    effect: Effect::None,
                };
            };
            // `:45` then `:46-47`: the stat goes down by one, the line is sent to the
            // source **and** to the player, who is the same person when an operator
            // resets his own.
            Answer {
                success: true,
                lines: reply::reset_supplies(source.actor.player == Some(target)),
                effect: Effect::ResetSupplies { player: target },
            }
        }
        // `CommandUnloadForcedChunks.java:29-40`.
        Command::ForceUnloadChunks => Answer {
            success: true,
            lines: reply::unload_forced_chunks(),
            effect: Effect::UnloadForcedChunks {
                dimension: source.dimension.clone(),
            },
        },
        // `CommandPruneWorld.java:44-129`.
        Command::PruneWorldNow { stage, radius } => {
            // `:69-73`: the warning, one stage at a time, and a `0`.
            if stage < 3 {
                return Answer {
                    success: false,
                    lines: reply::prune_warning(stage + 1),
                    effect: Effect::None,
                };
            }
            // `:75`: the radius is read here and **nowhere checks that it was given**.
            let Some(radius) = radius else {
                return Answer::refused(&Refusal::RadiusRequired);
            };
            let Some(files) = session.regions() else {
                return Answer::refused(&Refusal::NoRegionFolder {
                    dimension: session.level.clone(),
                });
            };
            match prune::plan(&session.manager, &session.level, radius, files) {
                Err(refusal) => Answer::refused(&prune_refusal(refusal)),
                // `:113-128`: the deletion is the caller's, and Java answers `0` after
                // doing it — the port answers `true` (see [`Answer`]).
                Ok(regions) => Answer {
                    success: true,
                    lines: Vec::new(),
                    effect: Effect::PruneWorld {
                        dimension: session.level.clone(),
                        regions,
                    },
                },
            }
        }
        // `ScanCommand.java:275-307`.
        Command::Scan {
            from,
            to,
            anchor,
            player,
            file,
        } => run_scan(session, source, config, from, to, anchor, player, file),
        // Refused above; the arm keeps the match exhaustive.
        Command::Ranks | Command::Backup | Command::Help => Answer::refused(&Refusal::Delegated {
            command: spec.kind.name(),
            module: DELEGATE,
        }),
    }
}

/// The two refusals of [`prune::plan`], carried into this module's set unchanged.
fn prune_refusal(refusal: prune::Refusal) -> Refusal {
    match refusal {
        prune::Refusal::NoRegionFolder { dimension } => Refusal::NoRegionFolder { dimension },
        prune::Refusal::BadCoordinate { file, part, word } => {
            Refusal::BadRegionName { file, part, word }
        }
    }
}

/// The body of `/minecolonies scan`, in the order `ScanCommand.java:275-307` runs it.
fn run_scan(
    session: &Session,
    source: &Source,
    config: Config,
    from: [i32; 3],
    to: [i32; 3],
    anchor: Option<[i32; 3]>,
    player: Option<String>,
    file: Option<String>,
) -> Answer {
    let mut lines = Vec::new();

    // `:278-281`: the creative test **prints and returns nothing**. A non-creative
    // player reads the message and the scan goes on — Java's own behaviour, kept.
    if source.actor.player.is_some() && !source.creative {
        lines.extend(reply::scan_no_permission());
    }

    // `:283-301`, the player the blueprint is saved for.
    let target = match &player {
        // `:284-292`: a named player is looked up **by uuid** in the connected list.
        Some(name) => match session.players.by_name(name) {
            Some(uuid) if session.players.is_online(uuid) => uuid,
            // A name the profile cache knows but the server does not hold.
            Some(_) => return Answer::refused(&Refusal::NoScanPlayer),
            // `:328`: a name nobody answers to never reaches `execute`, because
            // Brigadier's `GameProfileArgument` throws first.
            None => return Answer::refused(&Refusal::ProfileUnknown { name: name.clone() }),
        },
        // `:293-296`: otherwise the source, which must be a player.
        None => match source.actor.player {
            Some(player) => player,
            // `:297-300`: neither, and Structurize's own sentence.
            None => return Answer::refused(&Refusal::NoScanPlayer),
        },
    };

    let bounds = scan::Bounds::from_corners(from, to);

    // `:122-129`: an anchor outside the box saves nothing — and `:305` says it saved.
    if let Some(anchor) = anchor {
        if !bounds.contains(anchor) {
            lines.push(reply::scan_anchor_outside());
            lines.push(reply::scan_success());
            return Answer {
                success: true,
                lines,
                effect: Effect::None,
            };
        }
    }

    // `:131-136`: the same for a box over the limit.
    if bounds.volume() > i64::from(config.schematic_block_limit) {
        lines.push(reply::scan_too_big(config.schematic_block_limit));
        lines.push(reply::scan_success());
        return Answer {
            success: true,
            lines,
            effect: Effect::None,
        };
    }

    // `:138-153`: the name, and the style the first `/`-part selects. Java passes
    // `null` here on this branch and throws at `:141`; the port builds the name the
    // code meant (`RAPPORT_COMMANDES_GENERALES.md` D4).
    let default = reply::default_scan_name(&session.now().to_string());
    let file = scan::file_name(file.as_deref(), &default);
    let style = scan::style(&file).map(str::to_owned);

    lines.push(reply::scan_success());
    Answer {
        success: true,
        lines,
        effect: Effect::Scan {
            player: target,
            from,
            to,
            anchor,
            file,
            style,
        },
    }
}

/// The four preconditions, one clause each.
fn authorize(authority: Authority, source: &Source) -> Result<(), Refusal> {
    match authority {
        // `IMCCommand.java:87-90`, through the sibling's own implementation.
        Authority::Everyone => rules::authorize_source(source.actor).map_err(Refusal::Colony),
        // `IMCOPCommand.java:20-38`: level 4 passes; a player without it is told; a
        // non-player without it is refused in silence, which the port names.
        Authority::Operator => {
            if source.actor.op {
                Ok(())
            } else if source.actor.player.is_none() {
                Err(Refusal::NotAPlayer)
            } else {
                Err(Refusal::NotOperator)
            }
        }
        // `CommandUnloadForcedChunks.java:44-48`: **both**, and no message for either.
        Authority::CreativePlayer => match source.actor.player {
            None => Err(Refusal::NotAPlayer),
            Some(_) if !source.creative => Err(Refusal::NotCreative),
            Some(_) => Ok(()),
        },
        // `ScanCommand` has no precondition at all; its creative test is a warning and
        // lives in `run_scan`.
        Authority::Unchecked => Ok(()),
    }
}

/// The distance `BlockPosUtil.getDistance2D` computes (`api/util/BlockPosUtil.java:423-429`).
///
/// **Manhattan, not Euclidean**, and the name does not say so: Java adds the two
/// absolute differences, and the y axis is not read at all (`CommandWhereAmI.java:36`
/// even rewrites the y coordinate to the colony's, which changes nothing). A player 3
/// blocks east and 4 north of the centre reads "approx 7.00", not 5.
pub fn distance_2d(first: [i32; 3], second: [i32; 3]) -> f64 {
    let x = (i64::from(first[0]) - i64::from(second[0])).abs();
    let z = (i64::from(first[2]) - i64::from(second[2])).abs();
    (x + z) as f64
}

/// The words of a command that takes none: anything after the literal is Java's
/// "incorrect argument" (`IMCCommand.java:23-26`).
fn no_arguments(rest: &[&str], kind: Subcommand) -> Result<(), Refusal> {
    only(rest, 0, &kind.usage())
}

/// Three words that are a block position, starting at `index`.
///
/// `~` and `^` are not read here: the dispatcher resolves them against the source
/// before a mod sees them (`crates/horizon-mod-vocab/src/command/mod.rs:92-100`), the
/// same rule `commands::syntax` states for `here [pos]`.
fn position(
    words: &[&str],
    index: usize,
    name: &'static str,
    usage: &str,
) -> Result<[i32; 3], Refusal> {
    let mut at = [0i32; 3];
    for axis in 0..3 {
        let word = words
            .get(index + axis)
            .copied()
            .ok_or_else(|| Refusal::MissingArgument {
                name,
                usage: usage.to_owned(),
            })?;
        at[axis] = word.parse::<i32>().map_err(|_| Refusal::BadPosition {
            word: word.to_owned(),
        })?;
    }
    Ok(at)
}

/// One required word.
fn required<'a>(
    rest: &[&'a str],
    index: usize,
    name: &'static str,
    usage: &str,
) -> Result<&'a str, Refusal> {
    rest.get(index)
        .copied()
        .ok_or_else(|| Refusal::MissingArgument {
            name,
            usage: usage.to_owned(),
        })
}

/// Nothing beyond `count` words.
fn only(rest: &[&str], count: usize, usage: &str) -> Result<(), Refusal> {
    match rest.get(count) {
        None => Ok(()),
        Some(word) => Err(Refusal::UnexpectedArgument {
            word: (*word).to_owned(),
            usage: usage.to_owned(),
        }),
    }
}

/// A word that must be an integer in `min..=max`.
///
/// Brigadier — what `CommandPruneWorld.java:171-173` hands these words to — answers
/// **two different errors**, and the port keeps them apart:
///
/// - the word carries no digits at all (`x`): `Expected integer`, from
///   `StringReader.readInt`, which throws before any parse;
/// - it looks numeric but is not an `int` (`1.5`): `Invalid integer '1.5'`, the same
///   method's other raise;
/// - it is a number but outside the bounds: `Integer must not be less than 1` /
///   `Integer must not be more than 5000`, `BuiltInExceptions.integerTooLow` /
///   `integerTooHigh` (brigadier 1.3.11, strings read out of `BuiltInExceptions.class`
///   in the jar — no source tree in the workspace).
///
/// The port's sentence is "«name» cannot be «word» (expected …)", so the first two
/// give `"an integer"` and `out_of_range` is the phrase that completes the third.
fn integer(
    word: &str,
    name: &'static str,
    min: i32,
    max: i32,
    out_of_range: &'static str,
) -> Result<i32, Refusal> {
    let value = word.parse::<i32>().map_err(|_| Refusal::BadArgument {
        name,
        word: word.to_owned(),
        expected: "an integer",
    })?;
    if value < min || value > max {
        return Err(Refusal::BadArgument {
            name,
            word: word.to_owned(),
            expected: out_of_range,
        });
    }
    Ok(value)
}

/// `prune-world-now [stage] [radius]` (`CommandPruneWorld.java:168-174`).
///
/// The bounds are Brigadier's, from the two `IntegerArgumentType.integer(...)` calls:
/// `integer(1)` on the stage (`:171`) and `integer(100, 5000)` on the radius (`:173`).
fn parse_prune(rest: &[&str]) -> Result<Command, Refusal> {
    let usage = Subcommand::PruneWorldNow.usage();
    only(rest, 2, &usage)?;
    let stage = match rest.first() {
        None => 0,
        Some(word) => integer(word, "stage", 1, i32::MAX, "an integer of at least 1")?,
    };
    let radius = match rest.get(1) {
        None => None,
        Some(word) => Some(integer(
            word,
            "radius",
            100,
            5000,
            "an integer between 100 and 5000",
        )?),
    };
    Ok(Command::PruneWorldNow { stage, radius })
}

/// `scan …` (`ScanCommand.java:351-365`).
///
/// The branch is read the way Brigadier reads it: `anchor_pos` is declared **first**
/// (`:357`) and `player` second (`:359`), so three words that are a position are the
/// anchor and everything else starts the player branch. The anchor's second
/// occurrence, after the file name, is the last word of the tree (`:363`).
fn parse_scan(rest: &[&str]) -> Result<Command, Refusal> {
    // `:351-365`: the first two arguments are the ones every branch takes.
    let usage = Subcommand::Scan.usage();
    let from = position(rest, 0, "pos1", &usage)?;
    let to = position(rest, 3, "pos2", &usage)?;
    let tail: &[&str] = if rest.len() > 6 { &rest[6..] } else { &[] };

    if tail.is_empty() {
        return Ok(Command::Scan {
            from,
            to,
            anchor: None,
            player: None,
            file: None,
        });
    }

    // `:357-358`: the anchor branch, tried first.
    if is_position(tail) {
        let anchor = position(tail, 0, "anchor_pos", &usage)?;
        only(tail, 3, &usage)?;
        return Ok(Command::Scan {
            from,
            to,
            anchor: Some(anchor),
            player: None,
            file: None,
        });
    }

    // `:359-364`: the player branch, then the optional file name, then the optional
    // second anchor.
    let player = tail[0];
    match tail.len() {
        1 => Ok(Command::Scan {
            from,
            to,
            anchor: None,
            player: Some(player.to_owned()),
            file: None,
        }),
        2 => Ok(Command::Scan {
            from,
            to,
            anchor: None,
            player: Some(player.to_owned()),
            file: Some(tail[1].to_owned()),
        }),
        5 => Ok(Command::Scan {
            from,
            to,
            anchor: Some(position(tail, 2, "anchor_pos", &usage)?),
            player: Some(player.to_owned()),
            file: Some(tail[1].to_owned()),
        }),
        // Two words after the player, or four or six: no branch of Java's tree takes
        // them. The word that has no place is the first one past the longest prefix
        // that does.
        _ => {
            let accepted = if tail.len() >= 6 && is_position(&tail[2..]) {
                5
            } else {
                2
            };
            Err(Refusal::UnexpectedArgument {
                word: tail
                    .get(accepted)
                    .copied()
                    .unwrap_or(player)
                    .to_owned(),
                usage,
            })
        }
    }
}

/// Whether three words of the tail are a position — the test Brigadier applies when it
/// chooses between the `anchor_pos` and `player` children of `scan`.
fn is_position(words: &[&str]) -> bool {
    words.len() >= 3
        && words[0].parse::<i32>().is_ok()
        && words[1].parse::<i32>().is_ok()
        && words[2].parse::<i32>().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::{Building, Colony};

    const OVERWORLD: &str = "minecraft:overworld";
    const OWNER: u128 = 1;
    const FRIEND: u128 = 2;
    const STRANGER: u128 = 3;

    /// `Bridgewater`, id 7, town hall at the origin, one member of each rank, and one
    /// chunk claimed — so `whereami` has an answer to read.
    fn bridgewater() -> Manager {
        let mut colony = Colony::new(7, "Bridgewater", OVERWORLD, [0, 70, 0], OWNER);
        colony.buildings.push(Building::new(
            "minecolonies:blockhuttownhall",
            [0, 70, 0],
            1,
        ));
        colony.members.set(FRIEND, crate::colony::Rank::Friend);
        let mut manager = Manager::new();
        manager.insert(colony).expect("a free id");
        manager
            .claim_ground(OVERWORLD, [0, 70, 0], 1, 7)
            .expect("a known colony");
        manager
    }

    fn over_bridgewater() -> Session {
        Session::new(bridgewater(), OVERWORLD).with_players(
            Players::new()
                .with_name(OWNER, "Ada")
                .with_name(FRIEND, "Cy")
                .with_name(STRANGER, "Dee")
                .with_online(OWNER)
                .with_online(FRIEND),
        )
    }

    fn text(answer: &Answer) -> Vec<String> {
        answer.lines.iter().map(reply::resolve).collect()
    }

    #[test]
    fn the_tree_has_nine_commands_and_every_usage_is_registrable() {
        assert_eq!(SPECS.len(), Subcommand::ALL.len());
        for (spec, kind) in SPECS.iter().zip(Subcommand::ALL) {
            assert_eq!(spec.kind, kind, "the table is in Java's order");
            assert_eq!(spec.kind.authority(), spec.authority);
            let usages = kind.usages();
            assert!(!usages.is_empty());
            for usage in &usages {
                assert!(usage.starts_with(kind.name()), "{usage}");
                assert!(!usage.contains("  "), "{usage}");
            }
            assert_eq!(spec_for(kind.name()).map(|found| found.kind), Some(kind));
        }
        assert_eq!(usages().len(), 8 + 5, "eight single usages, and scan's five branches");
        assert!(spec_for("bridgewater").is_none());
    }

    /// `CommandUnloadForcedChunks.build()` (`:61-65`) is a bare literal: the command
    /// takes **no** argument, and its usage is the one word. A test of its own, because
    /// the match it lives in is the one this module got wrong once.
    #[test]
    fn forceunloadchunks_takes_no_argument() {
        assert_eq!(Subcommand::ForceUnloadChunks.tail(), "");
        assert_eq!(Subcommand::ForceUnloadChunks.usage(), "forceunloadchunks");
        assert_eq!(
            Subcommand::ForceUnloadChunks.authority(),
            Authority::CreativePlayer,
            "and its precondition is the creative flag, not the literal's shape"
        );
        assert_eq!(
            parse(&["forceunloadchunks", "0"]),
            Err(Refusal::UnexpectedArgument {
                word: "0".to_owned(),
                usage: "forceunloadchunks".to_owned(),
            })
        );
    }

    /// `ScanCommand.build()` (`:353-364`) is a branch: five executable usages, and the
    /// anchor comes before the player because that is the order Brigadier tries.
    #[test]
    fn scan_registers_five_branches_and_not_one_chain() {
        let usages = Subcommand::Scan.usages();
        assert_eq!(usages.len(), 5);
        assert_eq!(usages[0], "scan <pos1:block_pos> <pos2:block_pos>");
        assert_eq!(
            usages[1],
            "scan <pos1:block_pos> <pos2:block_pos> <anchor_pos:block_pos>"
        );
        assert_eq!(
            usages[4],
            "scan <pos1:block_pos> <pos2:block_pos> <player:word> <filename:word> <anchor_pos:block_pos>"
        );
    }

    /// Three of the nine were ported with the citizen commands; this table says which,
    /// and the sibling's own table has to agree about the word and about who may run
    /// it.
    #[test]
    fn the_three_delegated_words_route_to_the_sibling_and_agree_with_its_table() {
        for (word, sibling) in [
            ("ranks", crate::commands::citizen_admin::Subcommand::Ranks),
            ("backup", crate::commands::citizen_admin::Subcommand::Backup),
            ("help", crate::commands::citizen_admin::Subcommand::Help),
        ] {
            assert_eq!(route(word), Route::CitizenAdmin(sibling));
            let mine = spec_for(word).expect("a row");
            let theirs = crate::commands::citizen_admin::spec_of(sibling);
            assert_eq!(mine.kind.name(), sibling.path().join(" "), "the same word");
            assert_eq!(
                mine.kind.tail(),
                sibling.tail(),
                "the same arguments, from the one table that declares them"
            );
            let sibling_authority = match theirs.kind.authority() {
                crate::commands::citizen_admin::Authority::Operator => Authority::Operator,
                crate::commands::citizen_admin::Authority::Everyone => Authority::Everyone,
                // None of the three is a colony-manager command.
                crate::commands::citizen_admin::Authority::Manager => Authority::Unchecked,
            };
            assert_eq!(mine.authority, sibling_authority, "{word}");
        }
        assert_eq!(route("whoami"), Route::General(Subcommand::WhoAmI));
        assert_eq!(route("raids"), Route::Unknown);
    }

    /// Answering a delegated word here would be a second implementation.
    #[test]
    fn run_refuses_the_three_words_it_does_not_own() {
        let session = over_bridgewater();
        let source = Source::operator(OWNER, "Ada", [0, 70, 0], OVERWORLD);
        for word in ["ranks", "backup", "help"] {
            let answer = run(&session, &source, Config::default(), &[word]);
            assert!(!answer.success, "{word}");
            assert_eq!(
                text(&answer),
                [format!("{word} is answered by commands::citizen_admin, not here")]
            );
            assert_eq!(answer.effect, Effect::None);
        }
    }

    #[test]
    fn whoami_reads_the_colony_the_source_owns() {
        let session = over_bridgewater();
        let answer = run(
            &session,
            &Source::player(OWNER, "Ada", [3, 64, 3], OVERWORLD),
            Config::default(),
            &["whoami"],
        );
        assert!(answer.success);
        assert_eq!(
            text(&answer),
            ["You are Ada. Your colony is Bridgewater with ID 7 at position x: 0 y: 70 z: 0."]
        );
        assert_eq!(answer.effect, Effect::None);
    }

    /// `getIColonyByOwner` is about **ownership**: a Friend of the colony owns nothing
    /// and reads the no-colony sentence (`CommandWhoAmI.java:32-38`).
    #[test]
    fn whoami_answers_a_member_who_owns_nothing_with_the_second_sentence() {
        let session = over_bridgewater();
        let answer = run(
            &session,
            &Source::player(FRIEND, "Cy", [3, 64, 3], OVERWORLD),
            Config::default(),
            &["whoami"],
        );
        assert!(!answer.success, "`CommandWhoAmI.java:37` returns 0");
        assert_eq!(text(&answer), ["You are Cy. You do not have a colony."]);
    }

    /// The console passes `IMCCommand`'s level-4 clause and then fails the cast at
    /// `:32`; Java catches it and answers 0 with nothing.
    #[test]
    fn whoami_and_whereami_name_the_console_refusal_java_swallows() {
        let session = over_bridgewater();
        let console = Source::console(OVERWORLD);
        for word in ["whoami", "whereami"] {
            let answer = run(&session, &console, Config::default(), &[word]);
            assert!(!answer.success, "{word}");
            assert_eq!(answer.lines[0], reply::refusal(&Refusal::NotAPlayer)[0]);
            assert_eq!(answer.lines.len(), 1, "{word}");
            assert_eq!(answer.effect, Effect::None);
        }
        assert_eq!(Refusal::NotAPlayer.name(), "general.command.not_a_player");
    }

    /// Inside the claim: the name, the id **as a string**, and the Manhattan distance
    /// with two decimals — and `0`, because Java returns `0` on this path too
    /// (`CommandWhereAmI.java:49`).
    #[test]
    fn whereami_inside_a_colony_prints_the_third_sentence_and_answers_zero() {
        let session = over_bridgewater();
        let answer = run(
            &session,
            &Source::player(OWNER, "Ada", [3, 64, 4], OVERWORLD),
            Config::default(),
            &["whereami"],
        );
        assert!(!answer.success, "Java answers 0 here");
        assert_eq!(
            text(&answer),
            ["You're inside colony Bridgewater with ID 7. The colony center is approx 7.00 blocks away."]
        );
        assert_eq!(answer.effect, Effect::None);
    }

    /// The distance is |dx| + |dz|, not the hypotenuse: 3 east and 4 north is 7.
    #[test]
    fn the_distance_is_manhattan_and_ignores_the_y_axis() {
        assert_eq!(distance_2d([3, 64, 4], [0, 70, 0]), 7.0);
        assert_eq!(distance_2d([0, 0, 0], [0, 255, 0]), 0.0);
        assert_eq!(distance_2d([-5, 0, 0], [5, 0, 0]), 10.0);
    }

    /// Just outside the claim, with a colony nearby: the closest-colony sentence.
    #[test]
    fn whereami_outside_every_claim_names_the_closest_colony_and_its_distance() {
        let session = over_bridgewater();
        // Chunk (1,0) is claimed (radius 1 around 0,0); (5,5) is not.
        let answer = run(
            &session,
            &Source::player(OWNER, "Ada", [5 * 16, 70, 5 * 16], OVERWORLD),
            Config::default(),
            &["whereami"],
        );
        assert!(!answer.success);
        assert_eq!(
            text(&answer),
            ["You're not inside any colony. The closest colony is approx 160.00 blocks away."]
        );
    }

    /// With no colony in the level at all, `getClosestColony` answers `null` and the
    /// first sentence is the one (`CommandWhereAmI.java:30-34`).
    #[test]
    fn whereami_with_no_colony_anywhere_prints_no_close_colony() {
        let session = Session::new(Manager::new(), OVERWORLD);
        let answer = run(
            &session,
            &Source::player(OWNER, "Ada", [0, 70, 0], OVERWORLD),
            Config::default(),
            &["whereami"],
        );
        assert!(!answer.success);
        assert_eq!(text(&answer), ["No close colony."]);
    }

    /// `resetsupplies` needs level 4 (`IMCOPCommand.java:20-38`), and a player without
    /// it is told in Java's words.
    #[test]
    fn resetsupplies_needs_an_operator_and_refuses_a_player_in_javas_words() {
        let session = over_bridgewater();
        let answer = run(
            &session,
            &Source::player(OWNER, "Ada", [0, 70, 0], OVERWORLD),
            Config::default(),
            &["resetsupplies", "Cy"],
        );
        assert!(!answer.success);
        assert_eq!(text(&answer), ["Must be OP to use this command."]);
        assert_eq!(answer.effect, Effect::None);
    }

    /// The operator resets his **own** supplies: Java sends the line to the source
    /// (`:46`) and to the player (`:47`), and they are the same person.
    #[test]
    fn resetsupplies_orders_the_stat_and_prints_the_line_twice_for_the_operator() {
        let session = over_bridgewater();
        let answer = run(
            &session,
            &Source::operator(OWNER, "Ada", [0, 70, 0], OVERWORLD),
            Config::default(),
            &["resetsupplies", "Ada"],
        );
        assert!(answer.success);
        assert_eq!(
            text(&answer),
            [
                "Successfully reset the Supply Camp and Ship placement.",
                "Successfully reset the Supply Camp and Ship placement."
            ]
        );
        assert_eq!(answer.effect, Effect::ResetSupplies { player: OWNER });
    }

    #[test]
    fn resetsupplies_prints_one_line_when_the_target_is_somebody_else() {
        let session = over_bridgewater();
        let answer = run(
            &session,
            &Source::operator(OWNER, "Ada", [0, 70, 0], OVERWORLD),
            Config::default(),
            &["resetsupplies", "Cy"],
        );
        assert!(answer.success);
        assert_eq!(answer.lines.len(), 1);
        assert_eq!(answer.effect, Effect::ResetSupplies { player: FRIEND });
    }

    /// `PlayerList.getPlayerByName` answers only for **connected** players: a name the
    /// cache knows but the server does not hold is the same `null` as a name nobody
    /// knows (`CommandResetPlayerSupplies.java:30-43`).
    #[test]
    fn resetsupplies_refuses_an_offline_player_and_an_unknown_name_alike() {
        let session = over_bridgewater();
        let source = Source::operator(OWNER, "Ada", [0, 70, 0], OVERWORLD);
        for name in ["Dee", "Nobody"] {
            let answer = run(&session, &source, Config::default(), &["resetsupplies", name]);
            assert!(!answer.success, "{name}");
            assert_eq!(
                text(&answer),
                [format!("Player {name} could not be found.")]
            );
            assert_eq!(answer.effect, Effect::None, "{name}");
        }
    }

    /// `CommandUnloadForcedChunks.java:44-48`: a **creative player**, both halves.
    #[test]
    fn forceunloadchunks_needs_a_creative_player_and_says_so() {
        let session = over_bridgewater();
        let survival = run(
            &session,
            &Source::player(OWNER, "Ada", [0, 70, 0], OVERWORLD),
            Config::default(),
            &["forceunloadchunks"],
        );
        assert!(!survival.success);
        assert_eq!(
            text(&survival),
            ["Only a player in creative mode can run this command."]
        );

        let console = run(
            &session,
            &Source::console(OVERWORLD),
            Config::default(),
            &["forceunloadchunks"],
        );
        assert!(!console.success);
        assert_eq!(console.lines[0], reply::refusal(&Refusal::NotAPlayer)[0]);

        let creative = run(
            &session,
            &Source::player(OWNER, "Ada", [0, 70, 0], OVERWORLD).as_creative(),
            Config::default(),
            &["forceunloadchunks"],
        );
        assert!(creative.success);
        assert_eq!(text(&creative), ["Successfully removed forceload flag!"]);
        assert_eq!(
            creative.effect,
            Effect::UnloadForcedChunks {
                dimension: OVERWORLD.to_owned()
            }
        );
    }

    /// Even an operator in survival fails it: the flag is not a permission level.
    #[test]
    fn an_operator_in_survival_is_not_creative_enough() {
        let session = over_bridgewater();
        let answer = run(
            &session,
            &Source::operator(OWNER, "Ada", [0, 70, 0], OVERWORLD),
            Config::default(),
            &["forceunloadchunks"],
        );
        assert!(!answer.success);
        assert_eq!(answer.effect, Effect::None);
    }

    /// `CommandPruneWorld.java:69-73`: below stage 3 the command only warns, and the
    /// number it names is the one to type next.
    #[test]
    fn prune_warns_three_times_before_it_deletes_anything() {
        let session = over_bridgewater().with_regions(vec!["r.9.9.mca".to_owned()]);
        let source = Source::operator(OWNER, "Ada", [0, 70, 0], OVERWORLD);
        for (words, next) in [
            (vec!["prune-world-now"], 1),
            (vec!["prune-world-now", "1"], 2),
            (vec!["prune-world-now", "2", "100"], 3),
        ] {
            let answer = run(&session, &source, Config::default(), &words);
            assert!(!answer.success, "{words:?}");
            assert_eq!(answer.effect, Effect::None, "{words:?}");
            assert!(
                text(&answer)[0].contains(&format!("with {next} as the first parameter")),
                "{words:?} → {:?}",
                text(&answer)
            );
        }
    }

    /// `:75` reads the radius unconditionally once the stage is 3, and the argument is
    /// not there: Java throws and `IMCCommand.java:73-78` swallows it.
    #[test]
    fn prune_stage_three_without_a_radius_is_the_refusal_java_throws() {
        let session = over_bridgewater().with_regions(vec!["r.9.9.mca".to_owned()]);
        let answer = run(
            &session,
            &Source::operator(OWNER, "Ada", [0, 70, 0], OVERWORLD),
            Config::default(),
            &["prune-world-now", "3"],
        );
        assert!(!answer.success);
        assert_eq!(
            answer.lines[0],
            reply::refusal(&Refusal::RadiusRequired)[0]
        );
        assert_eq!(answer.effect, Effect::None, "nothing is deleted");
        assert_eq!(
            Refusal::RadiusRequired.name(),
            "general.command.prune.radius_required"
        );
    }

    /// Stage 3 with a radius: the plan, then the deletion.
    ///
    /// The town hall stands at the origin, so the protected box at radius 100 is
    /// region `-1..0`: `r.0.0` and `r.-1.-1` stay, and only the files beyond that box
    /// are planned (`prune::keeps`).
    #[test]
    fn prune_stage_three_deletes_what_the_plan_selected() {
        let listing = vec![
            "r.0.0.mca".to_owned(),
            "r.9.9.mca".to_owned(),
            "r.-1.-1.mca".to_owned(),
            "r.-6.-6.mca".to_owned(),
            "level.dat".to_owned(),
        ];
        let session = over_bridgewater().with_regions(listing);
        let answer = run(
            &session,
            &Source::operator(OWNER, "Ada", [0, 70, 0], OVERWORLD),
            Config::default(),
            &["prune-world-now", "3", "100"],
        );
        assert!(
            answer.success,
            "the port answers true where Java answers 0 after deleting (see `Answer`)"
        );
        assert!(answer.lines.is_empty(), "the per-file lines are the host's");
        match answer.effect {
            Effect::PruneWorld {
                dimension,
                regions,
            } => {
                assert_eq!(dimension, OVERWORLD);
                assert_eq!(regions.len(), 2, "{regions:?}");
                assert_eq!(regions[0].name, "r.9.9.mca");
                assert_eq!(regions[1].name, "r.-6.-6.mca");
            }
            other => panic!("expected a prune, got {other:?}"),
        }
    }

    #[test]
    fn prune_without_a_listing_is_named_and_deletes_nothing() {
        let session = over_bridgewater();
        let answer = run(
            &session,
            &Source::operator(OWNER, "Ada", [0, 70, 0], OVERWORLD),
            Config::default(),
            &["prune-world-now", "3", "100"],
        );
        assert!(!answer.success);
        assert_eq!(
            text(&answer),
            ["There is no region folder to prune in minecraft:overworld"]
        );
        assert_eq!(answer.effect, Effect::None);
    }

    #[test]
    fn prune_stops_where_java_throws_on_a_bad_file_name() {
        let session = over_bridgewater().with_regions(vec![
            "r.9.9.mca".to_owned(),
            "r.zero.0.mca".to_owned(),
        ]);
        let answer = run(
            &session,
            &Source::operator(OWNER, "Ada", [0, 70, 0], OVERWORLD),
            Config::default(),
            &["prune-world-now", "3", "500"],
        );
        assert!(!answer.success);
        assert_eq!(
            text(&answer),
            ["Region file r.zero.0.mca has no numeric position x (zero)"]
        );
        assert_eq!(answer.effect, Effect::None, "no half-done deletion");
    }

    /// `:171-173`: Brigadier's own bounds, refused before the command sees them — and
    /// **two kinds of error**, as Brigadier itself has them: a word with no digits is
    /// `Expected integer`, a number outside the bounds is `Integer must not be less
    /// than 1` / `must not be more than 5000`.
    #[test]
    fn prune_refuses_a_stage_below_one_and_a_radius_out_of_range() {
        let session = over_bridgewater();
        let source = Source::operator(OWNER, "Ada", [0, 70, 0], OVERWORLD);
        for (words, name, expected) in [
            (
                vec!["prune-world-now", "0"],
                "stage",
                "an integer of at least 1",
            ),
            (
                vec!["prune-world-now", "3", "99"],
                "radius",
                "an integer between 100 and 5000",
            ),
            (
                vec!["prune-world-now", "3", "5001"],
                "radius",
                "an integer between 100 and 5000",
            ),
            // `x` is not a number at all: Brigadier's other message, which must not
            // be confused with the bounds one.
            (vec!["prune-world-now", "x"], "stage", "an integer"),
        ] {
            let answer = run(&session, &source, Config::default(), &words);
            assert!(!answer.success, "{words:?}");
            let refusal = parse(&words).expect_err("refused");
            assert_eq!(
                refusal,
                Refusal::BadArgument {
                    name,
                    word: words[words.len() - 1].to_owned(),
                    expected,
                },
                "{words:?}"
            );
            assert_eq!(answer.effect, Effect::None);
        }
        assert!(parse(&["prune-world-now", "3", "100"]).is_ok());
        assert!(parse(&["prune-world-now", "3", "5000"]).is_ok());
    }

    /// A creative player's scan with no name: `SCAN_.blueprint`, the name Java's
    /// expression builds — Java itself throws at `:141` on this branch (D4), and the
    /// port answers instead of crashing a command Brigadier cannot catch.
    #[test]
    fn a_creative_scan_writes_the_default_name_and_orders_the_copy() {
        let session = over_bridgewater().with_now(1_700_000_000_000);
        let answer = run(
            &session,
            &Source::player(OWNER, "Ada", [0, 70, 0], OVERWORLD).as_creative(),
            Config::default(),
            &["scan", "0", "0", "0", "4", "4", "4"],
        );
        assert!(answer.success);
        assert_eq!(text(&answer), ["Scan successfully saved"]);
        assert_eq!(
            answer.effect,
            Effect::Scan {
                player: OWNER,
                from: [0, 0, 0],
                to: [4, 4, 4],
                anchor: None,
                file: "SCAN_.blueprint".to_owned(),
                style: None,
            }
        );
    }

    /// `ScanCommand.java:278-281`: the message, then the scan — Java does not stop.
    #[test]
    fn a_non_creative_player_is_warned_and_the_scan_runs_anyway() {
        let session = over_bridgewater();
        let answer = run(
            &session,
            &Source::player(OWNER, "Ada", [0, 70, 0], OVERWORLD),
            Config::default(),
            &["scan", "0", "0", "0", "4", "4", "4"],
        );
        assert!(answer.success, "Java returns 1");
        assert_eq!(
            text(&answer),
            [
                "com.structurize.command.scan.no.perm",
                "Scan successfully saved"
            ],
            "the key Java passes to `Component.literal`, then its success"
        );
        assert!(matches!(answer.effect, Effect::Scan { .. }));
    }

    /// `:122-129`: an anchor outside the box saves nothing — and `:305` says it saved.
    #[test]
    fn a_scan_whose_anchor_is_outside_the_box_saves_nothing_and_still_says_it_did() {
        let session = over_bridgewater();
        let answer = run(
            &session,
            &Source::player(OWNER, "Ada", [0, 70, 0], OVERWORLD).as_creative(),
            Config::default(),
            &["scan", "0", "0", "0", "4", "4", "4", "9", "9", "9"],
        );
        assert!(answer.success);
        assert_eq!(
            text(&answer),
            [
                "The Scan Tool's anchor position is outside the scanned area! Please move it using shift + right-click!",
                "Scan successfully saved"
            ]
        );
        assert_eq!(answer.effect, Effect::None);
    }

    /// `:131-136`, with the limit from the config.
    #[test]
    fn a_scan_over_the_block_limit_saves_nothing_and_names_the_limit() {
        let session = over_bridgewater();
        let answer = run(
            &session,
            &Source::player(OWNER, "Ada", [0, 70, 0], OVERWORLD).as_creative(),
            Config {
                schematic_block_limit: 10,
            },
            &["scan", "0", "0", "0", "4", "4", "4"],
        );
        assert!(answer.success);
        assert_eq!(
            text(&answer),
            [
                "Schematic too big, max allowed volume is 10 blocks",
                "Scan successfully saved"
            ]
        );
        assert_eq!(answer.effect, Effect::None, "nothing is copied");
    }

    /// `:283-301`: the named player must be **connected**, and the profile cache is the
    /// other list — a name nobody knows never reaches the command.
    #[test]
    fn a_scan_for_an_offline_player_is_structurizes_sentence_and_an_unknown_name_is_brigadiers() {
        let session = over_bridgewater();
        let source = Source::player(OWNER, "Ada", [0, 70, 0], OVERWORLD).as_creative();

        let offline = run(
            &session,
            &source,
            Config::default(),
            &["scan", "0", "0", "0", "4", "4", "4", "Dee"],
        );
        assert!(!offline.success);
        assert_eq!(
            text(&offline),
            ["Couldn't find player to save the scan!"]
        );
        assert_eq!(offline.effect, Effect::None);

        let unknown = run(
            &session,
            &source,
            Config::default(),
            &["scan", "0", "0", "0", "4", "4", "4", "Nobody"],
        );
        assert!(!unknown.success);
        assert_eq!(text(&unknown), ["That player does not exist"]);
        assert_eq!(
            Refusal::ProfileUnknown {
                name: "Nobody".to_owned()
            }
            .name(),
            "general.command.profile_unknown"
        );
    }

    #[test]
    fn a_scan_named_after_another_connected_player_is_saved_for_him() {
        let session = over_bridgewater();
        let answer = run(
            &session,
            &Source::player(OWNER, "Ada", [0, 70, 0], OVERWORLD).as_creative(),
            Config::default(),
            &["scan", "0", "0", "0", "4", "4", "4", "Cy", "medieval/house"],
        );
        assert!(answer.success);
        match answer.effect {
            Effect::Scan {
                player,
                file,
                style,
                anchor,
                ..
            } => {
                assert_eq!(player, FRIEND, "the blueprint is Cy's");
                assert_eq!(file, "medieval/house.blueprint");
                assert_eq!(style.as_deref(), Some("medieval"));
                assert_eq!(anchor, None);
            }
            other => panic!("expected a scan, got {other:?}"),
        }
    }

    #[test]
    fn the_console_cannot_scan_without_naming_a_player() {
        let session = over_bridgewater();
        let answer = run(
            &session,
            &Source::console(OVERWORLD),
            Config::default(),
            &["scan", "0", "0", "0", "4", "4", "4"],
        );
        assert!(!answer.success);
        // No creative warning: the creative test only fires for a player source.
        assert_eq!(text(&answer), ["Couldn't find player to save the scan!"]);
        assert_eq!(answer.effect, Effect::None);
    }

    /// The anchor branch comes before the player branch, so a numeric third argument is
    /// an anchor and never a player called `2` (`:357-359`).
    #[test]
    fn three_numeric_words_after_the_box_are_the_anchor() {
        let anchor = parse(&["scan", "0", "0", "0", "4", "4", "4", "2", "2", "2"])
            .expect("a parse");
        assert_eq!(
            anchor,
            Command::Scan {
                from: [0, 0, 0],
                to: [4, 4, 4],
                anchor: Some([2, 2, 2]),
                player: None,
                file: None,
            }
        );
        let named = parse(&["scan", "0", "0", "0", "4", "4", "4", "Cy"])
            .expect("a parse");
        assert_eq!(
            named,
            Command::Scan {
                from: [0, 0, 0],
                to: [4, 4, 4],
                anchor: None,
                player: Some("Cy".to_owned()),
                file: None,
            }
        );
    }

    #[test]
    fn a_scan_takes_an_anchor_after_the_file_name_and_nothing_else() {
        let full = parse(&[
            "scan", "0", "0", "0", "4", "4", "4", "Cy", "house", "1", "1", "1",
        ])
        .expect("a parse");
        assert_eq!(
            full,
            Command::Scan {
                from: [0, 0, 0],
                to: [4, 4, 4],
                anchor: Some([1, 1, 1]),
                player: Some("Cy".to_owned()),
                file: Some("house".to_owned()),
            }
        );
        assert!(parse(&["scan", "0", "0", "0", "4", "4", "4", "Cy", "house", "1"]).is_err());
        assert!(parse(&["scan", "0", "0", "0", "4", "4", "4", "Cy", "house", "1", "1"]).is_err());
    }

    #[test]
    fn a_scan_without_two_positions_is_a_missing_argument_or_a_bad_position() {
        assert_eq!(
            parse(&["scan", "0", "0", "0"]),
            Err(Refusal::MissingArgument {
                name: "pos2",
                usage: "scan <pos1:block_pos> <pos2:block_pos>".to_owned(),
            })
        );
        assert_eq!(
            parse(&["scan", "0", "zero", "0", "4", "4", "4"]),
            Err(Refusal::BadPosition {
                word: "zero".to_owned()
            })
        );
    }

    #[test]
    fn an_unknown_word_and_a_bare_root_are_two_named_refusals() {
        assert_eq!(parse(&[]), Err(Refusal::MissingSubcommand));
        assert_eq!(
            parse(&["raids"]),
            Err(Refusal::UnknownSubcommand {
                word: "raids".to_owned()
            })
        );
        let session = over_bridgewater();
        let answer = run(
            &session,
            &Source::operator(OWNER, "Ada", [0, 70, 0], OVERWORLD),
            Config::default(),
            &[],
        );
        assert_eq!(answer.lines[0], reply::refusal(&Refusal::MissingSubcommand)[0]);
    }

    #[test]
    fn a_command_that_takes_nothing_refuses_a_second_word() {
        for (words, usage) in [
            (vec!["whoami", "Ada"], "whoami"),
            (vec!["whereami", "Ada"], "whereami"),
            (vec!["forceunloadchunks", "Ada"], "forceunloadchunks"),
            (vec!["help", "Ada"], "help"),
            (vec!["backup", "Ada"], "backup"),
        ] {
            match parse(&words) {
                Err(Refusal::UnexpectedArgument { word, usage: said }) => {
                    assert_eq!(word, "Ada", "{words:?}");
                    assert_eq!(said, usage, "{words:?}");
                }
                other => panic!("{words:?} → {other:?}"),
            }
        }
    }

    /// `resetsupplies` takes one word and stops (`CommandResetPlayerSupplies.java:52-55`).
    #[test]
    fn resetsupplies_takes_one_name() {
        assert_eq!(
            parse(&["resetsupplies"]),
            Err(Refusal::MissingArgument {
                name: "playername",
                usage: "resetsupplies <playername:word>".to_owned(),
            })
        );
        assert_eq!(
            parse(&["resetsupplies", "Ada", "Cy"]),
            Err(Refusal::UnexpectedArgument {
                word: "Cy".to_owned(),
                usage: "resetsupplies <playername:word>".to_owned(),
            })
        );
    }

    #[test]
    fn the_player_directory_answers_the_two_questions_java_asks_of_it() {
        let players = Players::new()
            .with_name(OWNER, "Ada")
            .with_name(STRANGER, "Dee")
            .with_online(OWNER);
        assert_eq!(players.by_name("ada"), Some(OWNER), "case-insensitive");
        assert_eq!(players.connected("Ada"), Some(OWNER));
        assert_eq!(players.by_name("Dee"), Some(STRANGER), "in the cache");
        assert_eq!(players.connected("Dee"), None, "not connected");
        assert_eq!(players.connected("Nobody"), None);
        assert_eq!(players.name_of(OWNER), Some("Ada"));
    }

    /// `whereami` reads the **level's** colonies: a colony in another dimension is
    /// neither the closest one nor the one the source stands in.
    #[test]
    fn a_colony_of_another_level_is_neither_closest_nor_where_the_source_stands() {
        let mut manager = bridgewater();
        let mut nether = Colony::new(8, "Ashen", "minecraft:the_nether", [0, 70, 0], OWNER);
        nether.buildings.push(Building::new(
            "minecolonies:blockhuttownhall",
            [0, 70, 0],
            1,
        ));
        manager.insert(nether).expect("a free id");
        manager
            .claim_ground("minecraft:the_nether", [0, 70, 0], 1, 8)
            .expect("a known colony");
        let session = Session::new(manager, "minecraft:the_nether")
            .with_players(Players::new().with_name(OWNER, "Ada").with_online(OWNER));
        let answer = run(
            &session,
            &Source::player(OWNER, "Ada", [2, 70, 2], "minecraft:the_nether"),
            Config::default(),
            &["whereami"],
        );
        assert!(
            text(&answer)[0].contains("Ashen"),
            "the nether colony answers, not colony 7: {:?}",
            text(&answer)
        );
    }
}
