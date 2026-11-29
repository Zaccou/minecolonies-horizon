//! `/minecolonies colony …` — the twenty-two commands of
//! `core/commands/colonycommands/` (1 997 lines), as one tree with one refusal
//! vocabulary.
//!
//! Java reference: `EntryPoint.java:42-66` (the `colony` subtree, **in its order**),
//! `CommandArgumentNames.java:5-16` (the argument names), the three interfaces of
//! `core/commands/commandTypes/` for the preconditions, and one file per command.
//! `CommandTree.java:27` builds the literal with **no executor**, so a bare
//! `/minecolonies colony` answers "incomplete command" and every answer comes from a
//! leaf.
//!
//! **Five of the twenty-two are already ported, and are not ported again.**
//! `src/commands/` answers `info`, `list`, `teleport`, `delete` and `addOfficer`
//! (the last two spelled `tp`/`add` there, with Java's spelling as an alias). This
//! module names them ([`Subcommand::delegated`]) and [`run`] refuses to answer them
//! ([`Refusal::Delegated`]), so the one implementation stays the one
//! implementation — the same bargain `commands_general` makes with
//! `commands::citizen_admin`.
//!
//! **Four are refused with a named reason**, because the port has nothing to write
//! them into: `export`, `loadBackup` and `loadAllColoniesFromBackup` need a file
//! system a wasm mod does not have (`BackUpHelper.java:380-540`), and `resetStats`
//! needs the statistics manager no module ports (`CommandColonyResetStats.java:33`).
//! Their syntax and their precondition **are** ported and tested: a refused command
//! still has rules.
//!
//! **Thirteen are answered here**, and what each changes leaves as an [`Effect`] —
//! never performed. No host call, no clock, no thread, no file: every rule below is
//! answered in a test with no game, which is `crate::commands`' choice too.
//!
//! | File | What it answers |
//! | --- | --- |
//! | [`grant`] | `setRank`, `setowner`, `setAbandoned` — the three that rewrite the member list |
//! | [`flags`] | `setDeleteable`, `canSpawnRaiders` — the two booleans |
//! | [`chunk`] | `claim`, `reclaimchunks`, `claiminfo`, `chunkstatus` — the ground |
//! | [`raids`] | `raid`, `raidhistory` |
//! | [`report`] | `printStats` |
//! | [`reply`] | what the player reads, with Java's keys and Java's own English |
//! | `mod` (here) | the table, the parser, [`run`], `home`, and the refusals |
//!
//! **The precondition is an interface, and the order is the interface's.** Java has
//! three, and they read their facts in different orders — which is why a stranger
//! who types `colony delete` on a server whose switch is off is told "disabled in
//! the config" and never "not a manager":
//!
//! | Interface | Order | Line |
//! | --- | --- | --- |
//! | `IMCCommand` | a player, or permission level 4 | `IMCCommand.java:87-90` |
//! | `IMCOPCommand` | level 4; else a player is told, a non-player is not | `IMCOPCommand.java:20-38` |
//! | `IMCColonyOfficerCommand` | level 4; else player → colony → manager | `IMCColonyOfficerCommand.java:22-48` |
//!
//! and six commands read a server-config switch — five switches, because `info` and
//! `raidhistory` share `canPlayerUseShowColonyInfoCommand` — **one of them before the
//! rank clause and five after** (`CommandDeleteColony.java:148-157` overrides
//! `checkPreCondition`; `CommandColonyInfo.java:41`, `CommandTeleport.java:35`,
//! `CommandAddOfficer.java:30-34` and `CommandColonyRaidsInfo.java:33` read theirs
//! inside `onExecute`, and `CommandHomeTeleport.java:32` is the fifth). [`Spec`]'s
//! `config_first` is that distinction.
//!
//! **`home` is the one command with no op bypass.** `CommandHomeTeleport.java:32-36`
//! reads `canPlayerUseHomeTPCommand` and returns, without ever asking whether the
//! sender is an operator — so an operator without the switch in `server.toml` is
//! refused, where the other four switches let him through
//! (`CommandColonyInfo.java:41` is `!hasPermission(OP_PERM_LEVEL) && !config`).
//! `crate::commands::rules::gate` bakes the bypass in, so [`home`] does not call it.
//!
//! **`home` is also registered twice.** `EntryPoint.java:51` puts it in the colony
//! subtree and `:65` puts it at the root, so `/minecolonies home` and
//! `/minecolonies colony home` are one command with two addresses; the port keeps
//! the one entry ([`Subcommand::Home`]) and `RAPPORT.md` §3 says so.
//!
//! **One refusal, one name.** Java reports a bad usage through Brigadier (an
//! exception with a message), a missing right by returning `0` after a sentence or
//! in silence, and five of these commands by **swallowing a `Throwable`**
//! (`IMCCommand.java:73-78`). The port names each rule instead of reproducing the
//! silence: [`Refusal`], whose [`Refusal::name`] is a stable, namespaced string a
//! log or a test can match. Where a refusal is the port's own because Java is
//! silent, `RAPPORT.md` §2 says so line by line.

pub mod chunk;
pub mod flags;
pub mod grant;
pub mod raids;
pub mod reply;
pub mod report;

use std::collections::BTreeMap;

use mod_api::Text;

use crate::colony::permissions::uuid;
use crate::colony::{Colony, Rank};
use crate::commands::rules::{self, Actor, Config, Gate, Requirement};
use crate::commands::syntax::colony_ref;
use crate::commands_general::Players;
use crate::manager::{Manager, Proximity};
use crate::manager_03::raid;
use crate::research::Progress;

pub use crate::commands::syntax::ColonyRef;

/// Why a command did nothing. Every variant is a rule that fired, never a bare
/// `false`.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// A refusal the colony tree already names and already words: a bad argument,
    /// an unknown colony (`ColonyIdArgument.java:56-70`), a rank that is not a
    /// manager, a switch turned off (`ServerConfiguration.java:152-159`). Passed
    /// through unchanged, so the sentence a player reads is the one
    /// `crate::commands::reply` already wrote.
    Tree(crate::commands::Refusal),
    /// A command of this subtree a **sibling module** answers. Never shown to a
    /// player: it means the wiring asked the wrong module.
    Delegated {
        command: &'static str,
        module: &'static str,
    },
    /// A command the port cannot perform, with the reason. The whole point of the
    /// variant: `export` is not "not yet", it is "a wasm mod has no file system".
    Unsupported {
        command: &'static str,
        why: &'static str,
    },
    /// A player without permission level 4 running an `IMCOPCommand`
    /// (`IMCOPCommand.java:20-38`): "Must be OP to use this command."
    /// `crate::commands::rules` has no such clause (none of its subcommands is
    /// operator-only), so the port names it here.
    NotOperator,
    /// `claim` with a `range` above `maxColonySize`
    /// (`CommandClaimChunks.java:47-51`). Two numbers, because the sentence Java
    /// sends names neither of them.
    ClaimTooLarge { id: i32, range: i32, max: u32 },
    /// More chunks held than `CHUNKS_TO_CLAIM_THRESHOLD`
    /// (`CommandClaimChunks.java:61-65`, `Constants.java:68`).
    ClaimMaxChunks { held: usize, threshold: usize },
    /// The world has no chunk capability at all
    /// (`CommandClaimChunks.java:54-59`, `CommandReclaimChunks.java:46-50`): Java
    /// logs `UNABLE_TO_FIND_WORLD_CAP_TEXT` and answers `0` in silence. The port
    /// has no capability to lose — the claim book is the manager's — so this
    /// variant exists for the caller that *does* lose one.
    NoChunkStorage,
    /// A player the profile cache knows, connected or not, whom the server does not
    /// have in its world: `CommandAddOfficer.java:48-53`,
    /// `CommandSetRank.java:45-50`, `CommandChangeOwner.java:40-45`. Java's
    /// sentence is `COMMAND_PLAYER_NOT_FOUND` — "Player %s could not be found."
    ///
    /// **Distinct from [`crate::commands::Refusal::UnknownPlayer`]**, which is the
    /// name nobody answers to: Java dereferences that `null` profile
    /// (`CommandAddOfficer.java:48`) and the `NullPointerException` is swallowed by
    /// `IMCCommand.java:73-78`, so the player reads nothing at all.
    PlayerOffline { name: String },
    /// `setRank` with a word that names no rank: Java sends the **literal**
    /// "Rank does not exist" (`CommandSetRank.java:68-72`), a key it never made.
    RankUnknown { name: String },
    /// `raid <colony> <time> <type>` with a type that is not a registered raid
    /// event (`CommandRaid.java:117-126`). Java throws
    /// `ERROR_INVALID_COLONY_EVENT_TYPE` **inside** the handler, so
    /// `IMCCommand.java:73-78` swallows it and the player reads nothing; the port
    /// keeps the sentence the exception carries.
    RaidTypeUnknown { name: String },
    /// `raid <colony> <time>` with a time that is neither `now` nor `tonight`:
    /// `CommandRaid.java:167-171` switches and the default arm answers `0` with no
    /// message at all. The port names it.
    RaidTimeUnknown { word: String },
    /// `/minecolonies [colony] home` from a player who owns no colony in the
    /// dimension he stands in (`TeleportHelper.java:72-77`). Java then sends
    /// `COMMAND_COLONY_ID_NOT_FOUND` **with no argument** (`TeleportHelper.java:75`),
    /// so the player reads the template with its `%s` still in it; the port sends
    /// the same key with the value it means.
    NoOwnedColony { player: u128 },
}

impl Refusal {
    /// A stable name for logs and tests, namespaced like a registry entry.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Tree(inner) => inner.name(),
            Self::Delegated { .. } => "colony.command.delegated",
            Self::Unsupported { .. } => "colony.command.unsupported",
            Self::NotOperator => "colony.command.not_operator",
            Self::ClaimTooLarge { .. } => "colony.command.claim.too_large",
            Self::ClaimMaxChunks { .. } => "colony.command.claim.max_chunks",
            Self::NoChunkStorage => "colony.command.claim.no_chunk_storage",
            Self::PlayerOffline { .. } => "colony.command.player_offline",
            Self::RankUnknown { .. } => "colony.command.rank_unknown",
            Self::RaidTypeUnknown { .. } => "colony.command.raid.type_unknown",
            Self::RaidTimeUnknown { .. } => "colony.command.raid.time_unknown",
            Self::NoOwnedColony { .. } => "colony.command.home.no_owned_colony",
        }
    }
}

impl From<crate::commands::Refusal> for Refusal {
    fn from(inner: crate::commands::Refusal) -> Refusal {
        Refusal::Tree(inner)
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

/// The precondition a command inherits from the interface it implements. The names
/// are the interfaces', not the port's invention.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three interfaces of `core/commands/commandTypes/`
pub enum Authority {
    /// `IMCCommand` (`:87-90`): a player, or permission level 4.
    Player,
    /// `IMCColonyOfficerCommand` (`:22-48`): level 4, otherwise the colony's rank
    /// must be a manager — owner or officer (`Rank::is_manager`).
    Officer,
    /// `IMCOPCommand` (`:20-38`): level 4, and a player without it is told so.
    Operator,
}

/// One of the twenty-two, in `EntryPoint.java:44-65`'s order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the twenty-two files of `core/commands/colonycommands/`
pub enum Subcommand {
    AddOfficer,
    SetRank,
    SetOwner,
    Claim,
    ClaimInfo,
    Teleport,
    Delete,
    CanSpawnRaiders,
    Raid,
    Home,
    List,
    SetDeletable,
    ReclaimChunks,
    LoadBackup,
    LoadAllBackups,
    Info,
    PrintStats,
    ResetStats,
    RaidHistory,
    ChunkStatus,
    SetAbandoned,
    Export,
}

impl Subcommand {
    /// Every command, in Java's registration order.
    pub const ALL: [Subcommand; 22] = [
        Subcommand::AddOfficer,
        Subcommand::SetRank,
        Subcommand::SetOwner,
        Subcommand::Claim,
        Subcommand::ClaimInfo,
        Subcommand::Teleport,
        Subcommand::Delete,
        Subcommand::CanSpawnRaiders,
        Subcommand::Raid,
        Subcommand::Home,
        Subcommand::List,
        Subcommand::SetDeletable,
        Subcommand::ReclaimChunks,
        Subcommand::LoadBackup,
        Subcommand::LoadAllBackups,
        Subcommand::Info,
        Subcommand::PrintStats,
        Subcommand::ResetStats,
        Subcommand::RaidHistory,
        Subcommand::ChunkStatus,
        Subcommand::SetAbandoned,
        Subcommand::Export,
    ];

    /// The word this command answers to — each is its `getName()`, **case
    /// included**: `setRank` (`CommandSetRank.java:86`) and `setDeleteable`
    /// (`CommandSetDeletable.java:44`) are not lower case, and Brigadier literals
    /// are case sensitive.
    pub fn name(self) -> &'static str {
        match self {
            Self::AddOfficer => "addOfficer",              // CommandAddOfficer.java:67
            Self::SetRank => "setRank",                    // CommandSetRank.java:86
            Self::SetOwner => "setowner",                  // CommandChangeOwner.java:63
            Self::Claim => "claim",                        // CommandClaimChunks.java:87
            Self::ClaimInfo => "claiminfo",                // CommandShowClaim.java:126
            Self::Teleport => "teleport",                  // CommandTeleport.java:54
            Self::Delete => "delete",                      // CommandDeleteColony.java:42
            Self::CanSpawnRaiders => "canSpawnRaiders",    // CommandCanRaiderSpawn.java:43
            Self::Raid => "raid",                          // CommandRaid.java:213
            Self::Home => "home",                          // CommandHomeTeleport.java:43
            Self::List => "list",                          // CommandListColonies.java:135
            Self::SetDeletable => "setDeleteable",         // CommandSetDeletable.java:44
            Self::ReclaimChunks => "reclaimchunks",        // CommandReclaimChunks.java:66
            Self::LoadBackup => "loadBackup",              // CommandLoadBackup.java:40
            Self::LoadAllBackups => "loadAllColoniesFromBackup", // CommandLoadAllBackups.java:32
            Self::Info => "info",                          // CommandColonyInfo.java:72
            Self::PrintStats => "printStats",              // CommandColonyPrintStats.java:131
            Self::ResetStats => "resetStats",              // CommandColonyResetStats.java:69
            Self::RaidHistory => "raidhistory",            // CommandColonyRaidsInfo.java:54
            Self::ChunkStatus => "chunkstatus",            // CommandColonyChunks.java:72
            Self::SetAbandoned => "setAbandoned",          // CommandSetAbandoned.java:53
            Self::Export => "export",                      // CommandExportColony.java:38
        }
    }

    /// The arguments, in the SDK's usage syntax
    /// (`crates/horizon-mod-vocab/src/command/types.rs:1-16`), which is also the
    /// documentation of what each takes.
    ///
    /// `colonyID` is a **word**, never a number: `ColonyIdArgument.id()` answers to
    /// `@here`, `@mine`, an id, a uuid and a player name
    /// (`ColonyIdArgument.java:37`, `:134-256`).
    pub fn tail(self) -> &'static str {
        match self {
            // Delegated: the sibling's table already says what these take, and one
            // copy of the syntax is worth more than two that can drift.
            Self::AddOfficer => crate::commands::Subcommand::Add.tail(),
            Self::Teleport => crate::commands::Subcommand::Teleport.tail(),
            Self::Delete => crate::commands::Subcommand::Delete.tail(),
            Self::Info => crate::commands::Subcommand::Info.tail(),
            Self::List => crate::commands::Subcommand::List.tail(),
            // `CommandSetRank.build()` (`:92-105`): `greedyString()`, because the
            // suggestion is `"<id> <name>"` and the player may type either.
            Self::SetRank => "<colonyID:word> <playername:player> <rank:text>",
            // `CommandChangeOwner.build()` (`:66-72`).
            Self::SetOwner => "<colonyID:word> <playername:player>",
            // `CommandClaimChunks.java:88-90`: `integer(0, 10)` then `bool()`.
            Self::Claim => "<colonyID:word> <range:integer> <add:boolean>",
            // `CommandShowClaim.build()` (`:128-132`): the position is optional, and
            // the bare literal runs too.
            Self::ClaimInfo => "[location:block_pos]",
            // `CommandCanRaiderSpawn.java:54-58`.
            Self::CanSpawnRaiders => "<colonyID:word> <canSpawn:boolean>",
            // `CommandRaid.build()` (`:135-166`), the longest chain of this subtree:
            // a time, then optional type, ships, amount and location.
            Self::Raid => {
                "<colonyID:word> <raidtime:word> [raidtype:word] [allowships:boolean] \
                 [raidamount:integer] [raidlocation:block_pos]"
            }
            // `CommandHomeTeleport` overrides no `build()`: one literal, no argument.
            Self::Home | Self::LoadAllBackups => "",
            // `CommandSetDeletable.build()` (`:51-58`).
            Self::SetDeletable => "<colonyID:word> <deletable:boolean>",
            Self::ReclaimChunks
            | Self::LoadBackup
            | Self::PrintStats
            | Self::ResetStats
            | Self::RaidHistory
            | Self::ChunkStatus
            | Self::SetAbandoned
            | Self::Export => "<colonyID:word>",
        }
    }

    /// The usage as it will be registered.
    pub fn usage(self) -> String {
        let tail = self.tail();
        if tail.is_empty() {
            self.name().to_owned()
        } else {
            format!("{} {}", self.name(), tail)
        }
    }

    /// Every usage to register. One for twenty-one of them; **five** for `raid`,
    /// because `CommandRaid.build()` is a chain of optional steps (`:135-166`) and
    /// not one shape.
    pub fn usages(self) -> Vec<String> {
        if self != Self::Raid {
            return vec![self.usage()];
        }
        let head = "raid <colonyID:word> <raidtime:word>";
        vec![
            head.to_owned(),
            format!("{head} <raidtype:word>"),
            format!("{head} <raidtype:word> <allowships:boolean>"),
            format!("{head} <raidtype:word> <allowships:boolean> <raidamount:integer>"),
            format!(
                "{head} <raidtype:word> <allowships:boolean> <raidamount:integer> \
                 <raidlocation:block_pos>"
            ),
        ]
    }

    /// The interface the command implements, hence its precondition.
    pub fn authority(self) -> Authority {
        match self {
            // `IMCColonyOfficerCommand`: `CommandAddOfficer.java:23`,
            // `CommandChangeOwner.java:22`, `CommandTeleport.java:27`,
            // `CommandDeleteColony.java:36`, `CommandColonyInfo.java:22`,
            // `CommandColonyChunks.java:29`, `CommandSetAbandoned.java:20`.
            Self::AddOfficer
            | Self::SetOwner
            | Self::Teleport
            | Self::Delete
            | Self::Info
            | Self::ChunkStatus
            | Self::SetAbandoned => Authority::Officer,
            // `IMCOPCommand`: `CommandSetRank.java:21`,
            // `CommandCanRaiderSpawn.java:17`, `CommandRaid.java:37`,
            // `CommandClaimChunks.java:28`, `CommandReclaimChunks.java:26`,
            // `CommandShowClaim.java:27`, `CommandLoadBackup.java:18`,
            // `CommandLoadAllBackups.java:12`, `CommandColonyPrintStats.java:31`,
            // `CommandColonyResetStats.java:26`, `CommandColonyRaidsInfo.java:26`,
            // `CommandSetDeletable.java:20`, `CommandExportColony.java:24`.
            Self::SetRank
            | Self::CanSpawnRaiders
            | Self::Raid
            | Self::Claim
            | Self::ReclaimChunks
            | Self::ClaimInfo
            | Self::LoadBackup
            | Self::LoadAllBackups
            | Self::PrintStats
            | Self::ResetStats
            | Self::RaidHistory
            | Self::SetDeletable
            | Self::Export => Authority::Operator,
            // `IMCCommand`: `CommandHomeTeleport.java:15` and
            // `CommandListColonies.java:36` implement the bare interface.
            Self::Home | Self::List => Authority::Player,
        }
    }

    /// The server-config switch the command reads, if any. Five switches, read by six
    /// commands: `ServerConfiguration.java:152-159`.
    pub fn gate(self) -> Gate {
        match self {
            Self::AddOfficer => Gate::AddOfficer,
            Self::Info => Gate::ShowInfo,
            // `CommandColonyRaidsInfo.java:33` reads the **same** switch as `info`, and
            // can never fire: the class is an `IMCOPCommand`, so a source that is not an
            // operator was refused before this line (`raids::history` proves it).
            Self::RaidHistory => Gate::ShowInfo,
            Self::Teleport => Gate::ColonyTp,
            Self::Delete => Gate::DeleteColony,
            // `CommandHomeTeleport.java:32`. **No op bypass** — see the module note.
            Self::Home => Gate::HomeTp,
            _ => Gate::Open,
        }
    }

    /// The sibling subcommand that answers this word, if this module does not.
    ///
    /// Five of the twenty-two were ported with `/colony …` on 17/11. The port keeps
    /// **one** implementation: [`run`] refuses with [`Refusal::Delegated`] and names
    /// the module, and a test holds the two tables together.
    pub fn delegated(self) -> Option<crate::commands::Subcommand> {
        use crate::commands::Subcommand as Sibling;
        match self {
            Self::AddOfficer => Some(Sibling::Add),
            Self::Teleport => Some(Sibling::Teleport),
            Self::Delete => Some(Sibling::Delete),
            Self::Info => Some(Sibling::Info),
            Self::List => Some(Sibling::List),
            _ => None,
        }
    }

    /// The reason a command is not answered here at all, when it is not.
    ///
    /// The three backup commands are one reason and not three: `BackUpHelper` opens
    /// `<world>/minecolonies/…` with `java.nio` (`:380-540`), and a wasm mod has no
    /// `std::fs` — the port's save is a compound in the town hall's block entity
    /// (`crate::wiring`, *Where a colony lives*).
    pub fn unsupported(self) -> Option<&'static str> {
        match self {
            Self::Export => Some("BackUpHelper.exportColony writes a zip on disk (:487-540)"),
            Self::LoadBackup => Some("BackUpHelper.loadColonyBackup reads a colony file (:404-461)"),
            Self::LoadAllBackups => {
                Some("BackUpHelper.loadAllBackups lists the backup folder (:380-402)")
            }
            Self::ResetStats => {
                Some("no statistics manager is ported (CommandColonyResetStats.java:33)")
            }
            _ => None,
        }
    }
}

/// One command of the tree: what it demands, and in which order.
#[derive(Clone, Copy, Debug)]
// exhaustive: static data, read only
pub struct Spec {
    pub kind: Subcommand,
    pub authority: Authority,
    pub gate: Gate,
    /// Whether the config switch is read **before** the rank clause. True for
    /// `delete` only: `CommandDeleteColony.java:148-157` overrides
    /// `checkPreCondition` and reads the switch, then calls the interface's own
    /// check; the other four read it inside `onExecute`, i.e. after.
    pub config_first: bool,
}

/// The tree. **The one table**: `SPECS` decides the usages, the parser's word list
/// and the three authority checks, so none of them can drift.
pub const SPECS: [Spec; 22] = [
    Spec { kind: Subcommand::AddOfficer, authority: Authority::Officer, gate: Gate::AddOfficer, config_first: false },
    Spec { kind: Subcommand::SetRank, authority: Authority::Operator, gate: Gate::Open, config_first: false },
    Spec { kind: Subcommand::SetOwner, authority: Authority::Officer, gate: Gate::Open, config_first: false },
    Spec { kind: Subcommand::Claim, authority: Authority::Operator, gate: Gate::Open, config_first: false },
    Spec { kind: Subcommand::ClaimInfo, authority: Authority::Operator, gate: Gate::Open, config_first: false },
    Spec { kind: Subcommand::Teleport, authority: Authority::Officer, gate: Gate::ColonyTp, config_first: false },
    Spec { kind: Subcommand::Delete, authority: Authority::Officer, gate: Gate::DeleteColony, config_first: true },
    Spec { kind: Subcommand::CanSpawnRaiders, authority: Authority::Operator, gate: Gate::Open, config_first: false },
    Spec { kind: Subcommand::Raid, authority: Authority::Operator, gate: Gate::Open, config_first: false },
    Spec { kind: Subcommand::Home, authority: Authority::Player, gate: Gate::HomeTp, config_first: false },
    Spec { kind: Subcommand::List, authority: Authority::Player, gate: Gate::Open, config_first: false },
    Spec { kind: Subcommand::SetDeletable, authority: Authority::Operator, gate: Gate::Open, config_first: false },
    Spec { kind: Subcommand::ReclaimChunks, authority: Authority::Operator, gate: Gate::Open, config_first: false },
    Spec { kind: Subcommand::LoadBackup, authority: Authority::Operator, gate: Gate::Open, config_first: false },
    Spec { kind: Subcommand::LoadAllBackups, authority: Authority::Operator, gate: Gate::Open, config_first: false },
    Spec { kind: Subcommand::Info, authority: Authority::Officer, gate: Gate::ShowInfo, config_first: false },
    Spec { kind: Subcommand::PrintStats, authority: Authority::Operator, gate: Gate::Open, config_first: false },
    Spec { kind: Subcommand::ResetStats, authority: Authority::Operator, gate: Gate::Open, config_first: false },
    Spec { kind: Subcommand::RaidHistory, authority: Authority::Operator, gate: Gate::ShowInfo, config_first: false },
    Spec { kind: Subcommand::ChunkStatus, authority: Authority::Officer, gate: Gate::Open, config_first: false },
    Spec { kind: Subcommand::SetAbandoned, authority: Authority::Officer, gate: Gate::Open, config_first: false },
    Spec { kind: Subcommand::Export, authority: Authority::Operator, gate: Gate::Open, config_first: false },
];

/// The entry of the table a command comes from.
pub fn spec_of(kind: Subcommand) -> &'static Spec {
    SPECS
        .iter()
        .find(|spec| spec.kind == kind)
        .expect("SPECS carries every Subcommand")
}

/// The entry a word names, if any.
pub fn spec_for(word: &str) -> Option<&'static Spec> {
    SPECS.iter().find(|spec| spec.kind.name() == word)
}

/// Every usage to register, in the table's order.
pub fn usages() -> Vec<String> {
    SPECS.iter().flat_map(|spec| spec.kind.usages()).collect()
}

/// Who types the command, and where he stands.
///
/// Two fields, because that is all Java reads that the colony record does not
/// carry: the source's identity and rank ([`Actor`], from
/// `crate::commands::rules`) and `sender.blockPosition()`
/// (`CommandClaimChunks.java:68`), which is the centre of a `/colony claim`.
/// The dimension the command runs in is [`Session::level`], one place, so a caller
/// cannot hand in two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two facts a command source adds to the actor
pub struct Source {
    pub actor: Actor,
    /// `sender.blockPosition()`. `[0, 0, 0]` for the console, which reads it
    /// nowhere: the two commands that use a position need a player, and refuse
    /// without one before reading it.
    pub at: [i32; 3],
}

impl Source {
    /// A player with no operator rights.
    pub fn player(player: u128, at: [i32; 3]) -> Source {
        Source {
            actor: Actor::player(player),
            at,
        }
    }

    /// A player at permission level 4 — or on the ops list, which the port's
    /// [`Actor`] conflates, as `crate::commands::rules` explains.
    pub fn operator(player: u128, at: [i32; 3]) -> Source {
        Source {
            actor: Actor::operator(player),
            at,
        }
    }

    /// The server console or RCON: no player, level 4, no position.
    pub fn console() -> Source {
        Source {
            actor: Actor::console(),
            at: [0, 0, 0],
        }
    }
}

/// Everything a command reads that the crate cannot read for itself.
///
/// **One colony store, not two.** The colonies and their claims come from
/// [`Manager`], which is the only place the port answers "which colony owns this
/// block" (`crate::manager::index`) — `crate::commands::rules::Fleet` carries the
/// colonies *and* one recorded position, which is fine for a tree that never reads
/// a claim but would be a second, divergent answer here: `/colony claim` writes the
/// very book `Fleet` cannot see.
#[derive(Clone, Debug)]
// exhaustive: this port's own view of a server, one command deep
pub struct Session {
    manager: Manager,
    level: String,
    players: Players,
    /// Per colony, the raid manager `core/colony/events/raid/RaidManager.java`
    /// keeps — `can_have_raider_events`, its history, `next_raid`. `manager_03`
    /// ports the rules; this map is the caller's, because the colony record has no
    /// field for it (`crate::colony` has no `raiderManager`, and `RAPPORT.md` §4
    /// says what that costs).
    raids: BTreeMap<i32, raid::Manager>,
    /// Per colony, `colony.getResearchManager().getResearchTree()`, read by
    /// `printStats` for its completed count (`CommandColonyPrintStats.java:118-120`).
    research: BTreeMap<i32, Progress>,
    /// `maxColonySize` and the founding distances (`crate::manager::proximity`).
    proximity: Proximity,
    /// `level.getGameTime()` in ticks, which `raidhistory` subtracts from the raid's
    /// own time (`CommandColonyRaidsInfo.java:41`).
    now: i64,
}

impl Session {
    /// A session in one dimension, over one manager, with no raid state, no
    /// research, the default proximity and a clock at zero.
    pub fn new(manager: Manager, level: &str) -> Session {
        Session {
            manager,
            level: level.to_owned(),
            players: Players::new(),
            raids: BTreeMap::new(),
            research: BTreeMap::new(),
            proximity: Proximity::DEFAULT,
            now: 0,
        }
    }

    /// The player directory.
    pub fn with_players(mut self, players: Players) -> Session {
        self.players = players;
        self
    }

    /// One colony's raid manager, as `Colony.getRaiderManager()` holds it.
    pub fn with_raid_manager(mut self, colony: i32, manager: raid::Manager) -> Session {
        self.raids.insert(colony, manager);
        self
    }

    /// One colony's research progress, as its research tree holds it.
    pub fn with_research(mut self, colony: i32, progress: Progress) -> Session {
        self.research.insert(colony, progress);
        self
    }

    /// The founding distances and `maxColonySize`.
    pub fn with_proximity(mut self, proximity: Proximity) -> Session {
        self.proximity = proximity;
        self
    }

    /// The tick the command runs on.
    pub fn with_now(mut self, ticks: i64) -> Session {
        self.now = ticks;
        self
    }

    /// The colonies, their ids and their claims.
    pub fn manager(&self) -> &Manager {
        &self.manager
    }

    /// The dimension the command runs in: `context.getSource().getLevel()`.
    pub fn level(&self) -> &str {
        &self.level
    }

    pub fn players(&self) -> &Players {
        &self.players
    }

    pub fn proximity(&self) -> &Proximity {
        &self.proximity
    }

    pub fn now(&self) -> i64 {
        self.now
    }

    /// One colony's raid manager, when the caller declared one. **An undeclared
    /// colony is not "a colony that cannot be raided"**: `RaidManager`'s constructor
    /// starts from `INITIAL_CAN_HAVE_RAIDER_EVENTS = true` (`RaidManager.java:130-160`),
    /// which [`Session::raider_events`] applies.
    pub fn raid_manager(&self, colony: i32) -> Option<&raid::Manager> {
        self.raids.get(&colony)
    }

    /// `colony.getRaiderManager().canHaveRaiderEvents()`, with Java's default for a
    /// colony the caller did not record.
    pub fn raider_events(&self, colony: i32) -> bool {
        self.raids.get(&colony).map_or(
            raid::INITIAL_CAN_HAVE_RAIDER_EVENTS,
            raid::Manager::can_have_raider_events,
        )
    }

    /// One colony's research progress, when the caller declared one.
    pub fn research(&self, colony: i32) -> Option<&Progress> {
        self.research.get(&colony)
    }
}

/// What the words after `/minecolonies colony` said.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: the twenty-two commands, and no shape Java does not accept
pub enum Command {
    /// One of the five a sibling module runs. The words are **not** kept: the
    /// sibling's parser is the only one that reads them, and [`run`] refuses before
    /// it could.
    Delegated { kind: Subcommand },
    /// `home` — no argument, and the colony is the one the caller owns.
    Home,
    SetRank {
        colony: ColonyRef,
        player: String,
        rank: String,
    },
    SetOwner {
        colony: ColonyRef,
        player: String,
    },
    SetAbandoned {
        colony: ColonyRef,
    },
    SetDeletable {
        colony: ColonyRef,
        allowed: bool,
    },
    CanSpawnRaiders {
        colony: ColonyRef,
        allowed: bool,
    },
    Claim {
        colony: ColonyRef,
        range: i32,
        add: bool,
    },
    ReclaimChunks {
        colony: ColonyRef,
    },
    ClaimInfo {
        at: Option<[i32; 3]>,
    },
    ChunkStatus {
        colony: ColonyRef,
    },
    Raid {
        colonies: ColonySelection,
        time: RaidTime,
        settings: raid::Settings,
    },
    RaidHistory {
        colony: ColonyRef,
    },
    PrintStats {
        colony: ColonyRef,
    },
    ResetStats {
        colony: ColonyRef,
    },
    LoadBackup {
        colony: ColonyRef,
    },
    LoadAllBackups,
    Export {
        colony: ColonyRef,
    },
}

impl Command {
    /// The tree entry this command came from.
    pub fn subcommand(&self) -> Subcommand {
        match self {
            Self::Delegated { kind } => *kind,
            Self::Home => Subcommand::Home,
            Self::SetRank { .. } => Subcommand::SetRank,
            Self::SetOwner { .. } => Subcommand::SetOwner,
            Self::SetAbandoned { .. } => Subcommand::SetAbandoned,
            Self::SetDeletable { .. } => Subcommand::SetDeletable,
            Self::CanSpawnRaiders { .. } => Subcommand::CanSpawnRaiders,
            Self::Claim { .. } => Subcommand::Claim,
            Self::ReclaimChunks { .. } => Subcommand::ReclaimChunks,
            Self::ClaimInfo { .. } => Subcommand::ClaimInfo,
            Self::ChunkStatus { .. } => Subcommand::ChunkStatus,
            Self::Raid { .. } => Subcommand::Raid,
            Self::RaidHistory { .. } => Subcommand::RaidHistory,
            Self::PrintStats { .. } => Subcommand::PrintStats,
            Self::ResetStats { .. } => Subcommand::ResetStats,
            Self::LoadBackup { .. } => Subcommand::LoadBackup,
            Self::LoadAllBackups => Subcommand::LoadAllBackups,
            Self::Export { .. } => Subcommand::Export,
        }
    }

    /// The colony the command names, or `None` for the four that name none:
    /// `home` (the caller's own colony), `claiminfo` (a position), `loadAll…`
    /// (every backup) and the delegated words, which the sibling resolves.
    pub fn colony(&self) -> Option<&ColonyRef> {
        match self {
            Self::SetRank { colony, .. }
            | Self::SetOwner { colony, .. }
            | Self::SetAbandoned { colony }
            | Self::SetDeletable { colony, .. }
            | Self::CanSpawnRaiders { colony, .. }
            | Self::Claim { colony, .. }
            | Self::ReclaimChunks { colony }
            | Self::ChunkStatus { colony }
            | Self::RaidHistory { colony }
            | Self::PrintStats { colony }
            | Self::ResetStats { colony }
            | Self::LoadBackup { colony }
            | Self::Export { colony } => Some(colony),
            Self::Raid { colonies, .. } => colonies.one(),
            Self::Delegated { .. } | Self::Home | Self::ClaimInfo { .. } | Self::LoadAllBackups => {
                None
            }
        }
    }
}

/// The colony argument of `raid`, which is the one command whose argument answers
/// to `@all` (`MultiColonyIdArgument.java:38-40`).
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the two shapes `MultiColonyIdArgument` has
pub enum ColonySelection {
    /// `@here`, `@mine`, an id, a uuid or a name — `ColonyIdArgument`'s five
    /// options (`:37`).
    One(ColonyRef),
    /// `@all` (`:38-40`).
    All,
}

impl ColonySelection {
    /// The single reference, when this selection is one.
    pub fn one(&self) -> Option<&ColonyRef> {
        match self {
            Self::One(reference) => Some(reference),
            Self::All => None,
        }
    }
}

/// `now` or `tonight` (`CommandArgumentNames.java:11-13`), the two words
/// `CommandRaid.build()` suggests (`:137`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two constants Java compares against
pub enum RaidTime {
    /// `RAID_NOW` (`:11`).
    Now,
    /// `RAID_TONIGHT` (`:12`).
    Tonight,
}

impl RaidTime {
    /// The word, as `CommandArgumentNames` spells it.
    pub fn word(self) -> &'static str {
        match self {
            Self::Now => "now",
            Self::Tonight => "tonight",
        }
    }
}

/// What a command answered, and what the caller must still do.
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

    /// A command that ran, with the changed record as its effect.
    pub fn changed(effect: Effect, lines: Vec<Text>) -> Answer {
        Answer {
            success: true,
            lines,
            effect,
        }
    }

    /// A command that has nothing left to do.
    pub fn reported(lines: Vec<Text>) -> Answer {
        Answer {
            success: true,
            lines,
            effect: Effect::None,
        }
    }
}

/// What the caller must still do. Every variant is a write this crate cannot
/// perform: the colony record is plain data the caller owns, and the world is the
/// caller's.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: the writes these twenty-two commands order
pub enum Effect {
    /// Nothing outside the answer changed.
    None,
    /// `Permissions.setPlayerRank` (`Permissions.java:723-754`), and through it
    /// `addPlayer` (`:854-868`): the entry is replaced, **with no guard on
    /// ownership**, so `setRank <owner> Officer` demotes the owner — Java's own
    /// sharp edge, kept rather than softened. `previous` is the rank the player
    /// held, which is what makes that visible to a test.
    SetRank {
        colony: i32,
        player: u128,
        previous: Rank,
        now: Rank,
    },
    /// `Permissions.setOwner` (`:499-517`): **the old owner leaves the list** —
    /// `players.remove(getOwner())`, not a demotion — and the new one is put with
    /// the owner rank. `from` is who that was, `None` for a colony with no owner.
    SetOwner {
        colony: i32,
        from: Option<u128>,
        to: u128,
    },
    /// `Permissions.setOwnerAbandoned` (`:518-529`) and the officer grant of
    /// `CommandSetAbandoned.java:38-41`: the current owner is removed, a uuid nobody
    /// holds becomes the owner, and the sender keeps the officer rank when he was a
    /// manager.
    Abandon {
        colony: i32,
        from: Option<u128>,
        officer: Option<u128>,
    },
    /// `Colony.setCanBeAutoDeleted` (`core/colony/Colony.java:1361-1364`).
    SetDeletable {
        colony: i32,
        allowed: bool,
        previous: Option<bool>,
    },
    /// `colony.getRaiderManager().setCanHaveRaiderEvents`
    /// (`RaidManager.java:225-229`) and the `markDirty` of
    /// `CommandCanRaiderSpawn.java:41` — **in that order**, which is why the effect
    /// carries no dirty flag of its own: the setter has none either, and the
    /// command adds one after it.
    SetRaiderEvents {
        colony: i32,
        allowed: bool,
        previous: bool,
    },
    /// `ChunkDataHelper.staticClaimInRange` (`:321-348`) for one colony, the box
    /// already computed: `add` claims, `!add` unclaims
    /// (`IColonyTagCapability.removeColony`, `:146-167`, which also drops the
    /// colony's building claims in those chunks).
    ///
    /// `force_owner` is `true` only for `/colony claim`, which passes it
    /// (`CommandClaimChunks.java:75`) — so a claim there **takes ownership** even
    /// over another colony's, where a founding and a reclaim let the current owner
    /// keep it (`IColonyTagCapability.addColony`, `:128-143`).
    ClaimChunks {
        colony: i32,
        dimension: String,
        center: [i32; 3],
        chunks: Vec<[i32; 2]>,
        add: bool,
        force_owner: bool,
    },
    /// `BackUpHelper.reclaimChunks` (`:468-479`): the colony's founding box, then
    /// every building's own box at its level's radius
    /// (`ChunkDataHelper.claimBuildingChunks`, `:152-162`).
    ReclaimChunks {
        colony: i32,
        dimension: String,
        ground: Vec<[i32; 2]>,
        buildings: Vec<chunk::BuildingClaim>,
    },
    /// `colony.getRaiderManager().raiderEvent(settings)`
    /// (`CommandRaid.java:174-196`): a **forced** attempt, whose spawn search is the
    /// world's. The answer carries no line, because Java's line depends on the
    /// result (`COMMAND_RAID_NOW_SUCCESS` / `_FAILURE`, `:186-192`) and only the
    /// caller has it — [`reply::raid_now_success`] and [`reply::raid_now_failure`]
    /// build those two.
    StartRaid {
        colonies: Vec<i32>,
        settings: raid::Settings,
    },
    /// `setRaidNextNight(settings)` (`RaidManager.java:231-235`) — one write per
    /// colony, and one line per colony, as Java sends them
    /// (`CommandRaid.java:200-205`).
    ScheduleRaid {
        colonies: Vec<i32>,
        settings: raid::Settings,
    },
    /// `TeleportHelper.colonyTeleport` (`:135-153`) to the colony the player
    /// **owns** (`homeTeleport`, `:70-80`), landing on the town hall
    /// (`crate::commands::rules::teleport_target`).
    TeleportToColony {
        player: u128,
        colony: i32,
        dimension: String,
        at: [i32; 3],
    },
}

// ---------------------------------------------------------------------------
// The parser.
// ---------------------------------------------------------------------------

/// Read the words after `/minecolonies colony`. The usage a refusal names is the
/// one the table declares, so an error can never quote a command that does not
/// exist.
pub fn parse(words: &[&str]) -> Result<Command, Refusal> {
    let Some(word) = words.first().copied() else {
        return Err(Refusal::Tree(
            crate::commands::Refusal::MissingSubcommand,
        ));
    };
    let spec = spec_for(word).ok_or_else(|| {
        Refusal::Tree(crate::commands::Refusal::UnknownSubcommand {
            word: word.to_owned(),
        })
    })?;
    let rest = &words[1..];
    let usage = spec.kind.usage();

    // Five words are the sibling's: it parses them, and `run` refuses.
    if spec.kind.delegated().is_some() {
        return Ok(Command::Delegated { kind: spec.kind });
    }

    match spec.kind {
        Subcommand::Home | Subcommand::LoadAllBackups => {
            only(rest, 0, &usage)?;
            Ok(if spec.kind == Subcommand::Home {
                Command::Home
            } else {
                Command::LoadAllBackups
            })
        }
        Subcommand::ClaimInfo => {
            let at = match rest.len() {
                0 => None,
                3 => Some(position(rest)?),
                len if len < 3 => {
                    return Err(Refusal::Tree(
                        crate::commands::Refusal::MissingArgument {
                            name: "location",
                            usage,
                        },
                    ));
                }
                _ => {
                    return Err(Refusal::Tree(
                        crate::commands::Refusal::UnexpectedArgument {
                            word: rest[3].to_owned(),
                            usage,
                        },
                    ));
                }
            };
            Ok(Command::ClaimInfo { at })
        }
        Subcommand::Claim => {
            let colony = colony_ref(arg(rest, 0, "colonyID", &usage)?);
            let range_word = arg(rest, 1, "range", &usage)?;
            let range = integer(range_word, "range")?;
            // `IntegerArgumentType.integer(0, 10)` (`CommandClaimChunks.java:88`):
            // outside that, Brigadier refuses **before** the command runs, which is
            // why the port refuses at parse time too.
            if !(chunk::CLAIM_RANGE_MIN..=chunk::CLAIM_RANGE_MAX).contains(&range) {
                return Err(Refusal::Tree(crate::commands::Refusal::BadArgument {
                    name: "range",
                    word: range_word.to_owned(),
                    expected: "an integer between 0 and 10",
                }));
            }
            let add = boolean(arg(rest, 2, "add", &usage)?, "add")?;
            only(rest, 3, &usage)?;
            Ok(Command::Claim { colony, range, add })
        }
        Subcommand::SetRank => {
            let colony = colony_ref(arg(rest, 0, "colonyID", &usage)?);
            let player = arg(rest, 1, "playername", &usage)?.to_owned();
            // `greedyString()` (`CommandSetRank.java:94`): everything left is the
            // rank, spaces included — which is what makes `1 Officer` readable.
            let rank = rest.get(2..).map(|words| words.join(" ")).unwrap_or_default();
            if rank.trim().is_empty() {
                return Err(Refusal::Tree(
                    crate::commands::Refusal::MissingArgument {
                        name: "rank",
                        usage,
                    },
                ));
            }
            Ok(Command::SetRank {
                colony,
                player,
                rank,
            })
        }
        Subcommand::SetOwner => {
            let colony = colony_ref(arg(rest, 0, "colonyID", &usage)?);
            let player = arg(rest, 1, "playername", &usage)?.to_owned();
            only(rest, 2, &usage)?;
            Ok(Command::SetOwner { colony, player })
        }
        Subcommand::SetDeletable | Subcommand::CanSpawnRaiders => {
            let colony = colony_ref(arg(rest, 0, "colonyID", &usage)?);
            let word = match spec.kind {
                Subcommand::SetDeletable => "deletable",
                _ => "canSpawn",
            };
            let allowed = boolean(arg(rest, 1, word, &usage)?, word)?;
            only(rest, 2, &usage)?;
            Ok(if spec.kind == Subcommand::SetDeletable {
                Command::SetDeletable { colony, allowed }
            } else {
                Command::CanSpawnRaiders { colony, allowed }
            })
        }
        Subcommand::ReclaimChunks
        | Subcommand::ChunkStatus
        | Subcommand::RaidHistory
        | Subcommand::PrintStats
        | Subcommand::ResetStats
        | Subcommand::LoadBackup
        | Subcommand::Export
        | Subcommand::SetAbandoned => {
            let colony = colony_ref(arg(rest, 0, "colonyID", &usage)?);
            only(rest, 1, &usage)?;
            Ok(match spec.kind {
                Subcommand::ReclaimChunks => Command::ReclaimChunks { colony },
                Subcommand::ChunkStatus => Command::ChunkStatus { colony },
                Subcommand::RaidHistory => Command::RaidHistory { colony },
                Subcommand::PrintStats => Command::PrintStats { colony },
                Subcommand::ResetStats => Command::ResetStats { colony },
                Subcommand::LoadBackup => Command::LoadBackup { colony },
                Subcommand::Export => Command::Export { colony },
                _ => Command::SetAbandoned { colony },
            })
        }
        Subcommand::Raid => parse_raid(rest, &usage),
        // Handled above: a delegated word never reaches this match, and `run`
        // refuses it. The arm exists so a new `Subcommand` cannot be added without
        // the compiler asking what it parses.
        Subcommand::AddOfficer
        | Subcommand::Teleport
        | Subcommand::Delete
        | Subcommand::Info
        | Subcommand::List => Ok(Command::Delegated { kind: spec.kind }),
    }
}

/// `raid <colonyID> <raidtime> [raidtype [allowships [raidamount [raidlocation]]]]`
/// (`CommandRaid.java:135-166`).
fn parse_raid(rest: &[&str], usage: &str) -> Result<Command, Refusal> {
    let selection = match arg(rest, 0, "colonyID", usage)? {
        "@all" => ColonySelection::All,
        word => ColonySelection::One(colony_ref(word)),
    };
    let time = match arg(rest, 1, "raidtime", usage)? {
        "now" => RaidTime::Now,
        "tonight" => RaidTime::Tonight,
        // Java's switch answers `0` in silence here (`:167-171`); the port names
        // the word instead.
        word => {
            return Err(Refusal::RaidTimeUnknown {
                word: word.to_owned(),
            })
        }
    };
    // `new IRaiderManager.RaidSettings(true, type, ships, amount, location)`: every
    // branch of the tree forces the raid (`:41-67`), and the shallowest one
    // (`onExecute`, `:172-175`) forces it with no type and ships allowed.
    let mut settings = raid::Settings {
        forced: true,
        ..raid::Settings::default()
    };
    if let Some(word) = rest.get(2).copied() {
        settings.raid_type = Some(word.to_owned());
    }
    if let Some(word) = rest.get(3).copied() {
        settings.allow_ships = boolean(word, "allowships")?;
    }
    if let Some(word) = rest.get(4).copied() {
        let amount = integer(word, "raidamount")?;
        // `IntegerArgumentType.integer(1)` (`:145`): `0` refuses before the run.
        if amount < 1 {
            return Err(Refusal::Tree(crate::commands::Refusal::BadArgument {
                name: "raidamount",
                word: word.to_owned(),
                expected: "an integer of at least 1",
            }));
        }
        settings.raider_amount = Some(amount);
    }
    // A block position is **three words** (`BlockPosArgument.blockPos()` reads three
    // numbers), so the last branch of the chain takes the length from 5 to 8.
    match rest.len() {
        2..=5 => {}
        6 | 7 => {
            return Err(Refusal::Tree(
                crate::commands::Refusal::MissingArgument {
                    name: "raidlocation",
                    usage: usage.to_owned(),
                },
            ))
        }
        8 => settings.location = Some(position(&rest[5..8])?),
        _ => {
            return Err(Refusal::Tree(
                crate::commands::Refusal::UnexpectedArgument {
                    word: rest[8].to_owned(),
                    usage: usage.to_owned(),
                },
            ))
        }
    }
    Ok(Command::Raid {
        colonies: selection,
        time,
        settings,
    })
}

/// A required word at `index`, or Java's missing-argument refusal.
fn arg<'a>(
    rest: &[&'a str],
    index: usize,
    name: &'static str,
    usage: &str,
) -> Result<&'a str, Refusal> {
    rest.get(index).copied().ok_or_else(|| {
        Refusal::Tree(crate::commands::Refusal::MissingArgument {
            name,
            usage: usage.to_owned(),
        })
    })
}

/// No more words than `count`.
fn only(rest: &[&str], count: usize, usage: &str) -> Result<(), Refusal> {
    if let Some(word) = rest.get(count) {
        return Err(Refusal::Tree(
            crate::commands::Refusal::UnexpectedArgument {
                word: (*word).to_owned(),
                usage: usage.to_owned(),
            },
        ));
    }
    Ok(())
}

/// An integer, or the refusal that names the argument.
fn integer(word: &str, name: &'static str) -> Result<i32, Refusal> {
    word.parse::<i32>()
        .map_err(|_| {
            Refusal::Tree(crate::commands::Refusal::BadArgument {
                name,
                word: word.to_owned(),
                expected: "an integer",
            })
        })
}

/// `BoolArgumentType.bool()`: `true` or `false`, and nothing else.
fn boolean(word: &str, name: &'static str) -> Result<bool, Refusal> {
    match word {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(Refusal::Tree(crate::commands::Refusal::BadArgument {
            name,
            word: word.to_owned(),
            expected: "true or false",
        })),
    }
}

/// Three words that are a block position. `~` and `^` are resolved against the
/// source by the dispatcher before a mod sees them
/// (`crates/horizon-mod-vocab/src/command/mod.rs:92-100`), so a raw `~` here is a
/// caller's mistake, not a relative coordinate.
fn position(words: &[&str]) -> Result<[i32; 3], Refusal> {
    let mut at = [0i32; 3];
    for (axis, word) in words.iter().take(3).enumerate() {
        at[axis] = word.parse::<i32>().map_err(|_| {
            Refusal::Tree(crate::commands::Refusal::BadPosition {
                word: (*word).to_owned(),
            })
        })?;
    }
    Ok(at)
}

// ---------------------------------------------------------------------------
// The pipeline.
// ---------------------------------------------------------------------------

/// **The pipeline.** Words in, answer out; nothing here needs a game.
pub fn run(session: &Session, source: &Source, config: Config, words: &[&str]) -> Answer {
    let command = match parse(words) {
        Ok(command) => command,
        Err(refusal) => return Answer::refused(&refusal),
    };
    match execute(session, source, config, &command) {
        Ok(answer) => answer,
        Err(refusal) => Answer::refused(&refusal),
    }
}

fn execute(
    session: &Session,
    source: &Source,
    config: Config,
    command: &Command,
) -> Result<Answer, Refusal> {
    let spec = spec_of(command.subcommand());

    // The sibling answers these five. Refused before **any** fact is read: the
    // wiring that built this session may hold a manager the sibling does not.
    if spec.kind.delegated().is_some() {
        return Err(Refusal::Delegated {
            command: spec.kind.name(),
            module: "commands",
        });
    }

    // `delete` reads its switch **before** the rank clause
    // (`CommandDeleteColony.java:148-157`), and it is the only one: every other gate
    // is read inside `onExecute`, i.e. after.
    if spec.config_first {
        rules::gate(source.actor, spec.gate, config)?;
    }

    // **The precondition comes before the body, and for an officer command the colony
    // is resolved inside it** — `IMCColonyOfficerCommand.java:36-44` reads the colony
    // to read the rank, so a stranger's `/colony chunkstatus 99` is Java's silent
    // `false` on the rank clause, never "no such colony".
    let mut resolved = None;
    match spec.authority {
        Authority::Officer => {
            let reference = command
                .colony()
                .ok_or(Refusal::Tree(crate::commands::Refusal::NotAPlayer))?;
            let colony = resolve(session, reference, source.actor, source.at)?;
            authorize(Authority::Officer, Some(colony), source.actor)?;
            resolved = Some(colony);
        }
        other => authorize(other, None, source.actor)?,
    }

    // **The colony is read before the late switch, because Java's `onExecute`
    // does.** `CommandColonyInfo.java:40` resolves and `:41` reads the switch;
    // `CommandColonyRaidsInfo.java:30-38` does the same. `teleport` and `addOfficer`
    // read theirs first (`CommandTeleport.java:33-43`) — and all four are delegated,
    // so the order that reaches this line is the pair that resolves first.
    if resolved.is_none() {
        if let Some(reference) = command.colony() {
            resolved = Some(resolve(session, reference, source.actor, source.at)?);
        }
    }

    // The switch, and for `home` **without** the op bypass the other four have
    // (`CommandHomeTeleport.java:32-36`).
    if !spec.config_first {
        if spec.kind == Subcommand::Home {
            if !config.allows(Gate::HomeTp) {
                return Err(Refusal::Tree(
                    crate::commands::Refusal::DisabledInConfig {
                        flag: "canPlayerUseHomeTPCommand",
                    },
                ));
            }
        } else {
            rules::gate(source.actor, spec.gate, config)?;
        }
    }

    if let Some(why) = spec.kind.unsupported() {
        return Err(Refusal::Unsupported {
            command: spec.kind.name(),
            why,
        });
    }

    match command {
        Command::Home => home(session, source),
        Command::ClaimInfo { at } => chunk::claim_info(session, at.unwrap_or(source.at)),
        // `raid` names **no** colony when it says `@all`, so it resolves its own
        // selection (see [`raids::raid`]) — after the precondition, as Java's
        // `onExecute` does.
        Command::Raid {
            colonies,
            time,
            settings,
        } => raids::raid(session, colonies, *time, settings, source),
        _ => {
            let colony = match resolved {
                Some(colony) => colony,
                // Every command that reaches this match resolved its colony above.
                None => return Err(Refusal::Tree(crate::commands::Refusal::NotAPlayer)),
            };
            match command {
                Command::SetRank { player, rank, .. } => grant::set_rank(session, colony, player, rank),
                Command::SetOwner { player, .. } => grant::set_owner(session, colony, player),
                Command::SetAbandoned { .. } => grant::set_abandoned(colony, source.actor),
                Command::SetDeletable { allowed, .. } => flags::set_deletable(session, colony, *allowed),
                Command::CanSpawnRaiders { allowed, .. } => {
                    flags::set_raider_events(session, colony, *allowed)
                }
                Command::Claim { range, add, .. } => {
                    chunk::claim(session, colony, source, *range, *add)
                }
                Command::ReclaimChunks { .. } => chunk::reclaim(session, colony),
                Command::ChunkStatus { .. } => chunk::chunk_status(session, colony),
                Command::RaidHistory { .. } => raids::history(session, colony),
                Command::PrintStats { .. } => report::print_stats(session, colony),
                // Refused above, by `delegated()` and by `unsupported()`.
                Command::Delegated { .. }
                | Command::ResetStats { .. }
                | Command::LoadBackup { .. }
                | Command::LoadAllBackups
                | Command::Export { .. } => unreachable!("refused before this match"),
                // Handled before the colony lookup.
                Command::Home
                | Command::ClaimInfo { .. }
                | Command::Raid { .. } => unreachable!("handled above"),
            }
        }
    }
}

/// The three preconditions, in Java's order. `colony` is `None` only for a command
/// that names none, which no `Officer` or `Operator` command is.
fn authorize(
    authority: Authority,
    colony: Option<&Colony>,
    actor: Actor,
) -> Result<(), Refusal> {
    match authority {
        // `IMCCommand.checkPreCondition` (`:87-90`): a player, or level 4.
        Authority::Player => rules::authorize_source(actor).map_err(Refusal::Tree),
        // `IMCColonyOfficerCommand.checkPreCondition` (`:22-48`): level 4 first,
        // then a player, then the colony's rank. The colony resolution Java performs
        // at `:36-44` happened before this call, and a failure there is one of the
        // port's named refusals instead of Java's silent `false`.
        Authority::Officer => match colony {
            Some(colony) => {
                rules::authorize(colony, actor, Requirement::Manager, None).map_err(Refusal::Tree)
            }
            None => Err(Refusal::Tree(crate::commands::Refusal::NotAPlayer)),
        },
        // `IMCOPCommand.checkPreCondition` (`:20-38`): level 4 passes, including the
        // console; a player below it is told; a non-player below it is not.
        Authority::Operator => {
            if actor.op {
                Ok(())
            } else if actor.player.is_some() {
                Err(Refusal::NotOperator)
            } else {
                Err(Refusal::Tree(crate::commands::Refusal::NotAPlayer))
            }
        }
    }
}

/// `/minecolonies [colony] home`: the colony the player **owns**, in the dimension
/// he stands in (`TeleportHelper.homeTeleport`, `:70-80`), or a named refusal.
///
/// Java's `getIColonyByOwner(level, player)` is dimension-scoped, which
/// `Manager::owned_by` is not: the dimension is applied here, or a player standing
/// in the nether would be sent to his overworld hall by a command whose own source
/// could not see it.
fn home(session: &Session, source: &Source) -> Result<Answer, Refusal> {
    let player = source
        .actor
        .player
        .ok_or(Refusal::Tree(crate::commands::Refusal::NotAPlayer))?;
    let colony = owned_colony(session, player).ok_or(Refusal::NoOwnedColony { player })?;
    let at = rules::teleport_target(colony);
    Ok(Answer::changed(
        Effect::TeleportToColony {
            player,
            colony: colony.id,
            dimension: colony.dimension.clone(),
            at,
        },
        // `TeleportHelper.colonyTeleport` (`:177`) sends `COMMAND_TELEPORT_SUCCESS`
        // once the player stands in the colony, so the line belongs to the caller
        // that moved him — `reply::teleport_success` builds it, and the effect
        // carries the destination.
        Vec::new(),
    ))
}

/// **The colony resolution**, `ColonyIdArgument`'s five options against the real
/// claim book.
///
/// `crate::commands::rules::Fleet::resolve` answers the same question over a
/// recorded position (`Fleet::with_here`), because that module reads no claims.
/// This one does — `/colony claim` writes them — so `@here` is the chunk's owner and
/// not a value the caller had to remember to pass.
pub fn resolve<'a>(
    session: &'a Session,
    reference: &ColonyRef,
    actor: Actor,
    at: [i32; 3],
) -> Result<&'a Colony, Refusal> {
    let unknown = |reference: String| {
        Refusal::Tree(crate::commands::Refusal::UnknownColony { reference })
    };
    let level = session.level();
    match reference {
        ColonyRef::Here { at: asked } => {
            let position = asked.unwrap_or(at);
            session.manager.record_at(level, position).map_err(|_| {
                unknown(match asked {
                    Some(at) => position_text(*at),
                    None => "@here".to_owned(),
                })
            })
        }
        ColonyRef::Mine => {
            let player = actor
                .player
                .ok_or(Refusal::Tree(crate::commands::Refusal::NotAPlayer))?;
            owned_colony(session, player).ok_or_else(|| unknown("@mine".to_owned()))
        }
        // A number that names a colony in another dimension is Java's
        // `getColonyByWorld` finding nothing (`ColonyIdArgument.java:56-70`), and
        // the sentence is the number's.
        ColonyRef::Id(id) => session
            .manager
            .record_in(level, *id)
            .map_err(|_| unknown(id.to_string())),
        ColonyRef::OwnerUuid(owner) => {
            owned_colony(session, *owner).ok_or_else(|| unknown(uuid::to_text(*owner)))
        }
        ColonyRef::OwnerName(name) => {
            let owner = session.players.by_name(name).ok_or_else(|| {
                Refusal::Tree(crate::commands::Refusal::UnknownPlayer {
                    name: name.clone(),
                })
            })?;
            owned_colony(session, owner).ok_or_else(|| unknown(name.clone()))
        }
    }
}

/// The colony a player owns **in this session's dimension**, or `None`.
pub fn owned_colony<'a>(session: &'a Session, player: u128) -> Option<&'a Colony> {
    let id = session.manager.owned_by(player)?.id;
    session
        .manager
        .record(id)
        .ok()
        .filter(|colony| colony.dimension == session.level())
}

/// A position as the player typed it, for a refusal.
pub fn position_text(at: [i32; 3]) -> String {
    format!("{} {} {}", at[0], at[1], at[2])
}

/// The owner's name, as `Permissions.getOwnerName()` answers it.
///
/// The port's [`crate::colony::Members`] stores ranks, not names: the name comes
/// from the session's roster, and an owner the roster does not know reads as his
/// uuid — `colony::permissions::uuid::to_text`, which is Java's `UUID.toString`
/// (`Permissions.java:581`). An abandoned colony reads as `[abandoned]`, the name
/// `Permissions.setOwnerAbandoned` writes (`:522`) — the port has no name field, so
/// [`grant::ABANDONED_OWNER`] stands in for Java's random uuid.
pub fn owner_name(session: &Session, colony: &Colony) -> String {
    match rules::owner(colony) {
        Some(player) if player == grant::ABANDONED_OWNER => "[abandoned]".to_owned(),
        Some(player) => session
            .players
            .name_of(player)
            .map(str::to_owned)
            .unwrap_or_else(|| uuid::to_text(player)),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::Building;

    const OVERWORLD: &str = "minecraft:overworld";
    const NETHER: &str = "minecraft:the_nether";
    const OWNER: u128 = 1;
    const OFFICER: u128 = 2;
    const FRIEND: u128 = 3;
    const STRANGER: u128 = 4;

    fn bridgewater() -> Manager {
        let mut colony = Colony::new(7, "Bridgewater", OVERWORLD, [0, 70, 0], OWNER);
        colony
            .buildings
            .push(Building::new("minecolonies:blockhuttownhall", [0, 70, 0], 1));
        colony.members.set(OFFICER, Rank::Officer);
        colony.members.set(FRIEND, Rank::Friend);
        let mut manager = Manager::new();
        manager.insert(colony).expect("a free id");
        manager
            .claim_ground(OVERWORLD, [0, 70, 0], 1, 7)
            .expect("a known colony");
        manager
    }

    fn session() -> Session {
        Session::new(bridgewater(), OVERWORLD).with_players(
            Players::new()
                .with_name(OWNER, "Ada")
                .with_name(OFFICER, "Bo")
                .with_name(FRIEND, "Cy")
                .with_name(STRANGER, "Dee")
                .with_online(OWNER)
                .with_online(OFFICER),
        )
    }

    /// The words a command needs from a valid caller, so a test of the
    /// precondition is not a test of the parser.
    fn words(kind: Subcommand) -> Vec<&'static str> {
        match kind {
            Subcommand::Home | Subcommand::LoadAllBackups => vec![kind.name()],
            Subcommand::Claim => vec![kind.name(), "@mine", "1", "true"],
            Subcommand::ClaimInfo => vec![kind.name()],
            Subcommand::Raid => vec![kind.name(), "@mine", "tonight"],
            Subcommand::SetRank => vec![kind.name(), "@mine", "Dee", "Friend"],
            Subcommand::SetOwner => vec![kind.name(), "@mine", "Dee"],
            Subcommand::SetDeletable => vec![kind.name(), "@mine", "true"],
            Subcommand::CanSpawnRaiders => vec![kind.name(), "@mine", "true"],
            _ => vec![kind.name(), "@mine"],
        }
    }

    fn text(answer: &Answer) -> Vec<String> {
        answer.lines.iter().map(reply::resolve).collect()
    }

    #[test]
    fn the_tree_has_the_twenty_two_commands_in_java_registration_order() {
        assert_eq!(SPECS.len(), 22);
        assert_eq!(Subcommand::ALL.len(), 22);
        for (spec, kind) in SPECS.iter().zip(Subcommand::ALL) {
            assert_eq!(
                spec.kind, kind,
                "the table is in EntryPoint.java:44-65's order"
            );
            assert_eq!(spec.kind.authority(), spec.authority);
            assert_eq!(spec.kind.gate(), spec.gate);
            for usage in kind.usages() {
                assert!(usage.starts_with(kind.name()), "{usage}");
                assert!(!usage.contains("  "), "{usage}");
            }
            assert_eq!(spec_for(kind.name()).map(|found| found.kind), Some(kind));
        }
        assert_eq!(
            usages().len(),
            21 + 5,
            "twenty-one single usages, and raid's five branches"
        );
        assert!(spec_for("add").is_none(), "`add` is the sibling's word");
        assert!(spec_for("Bridgewater").is_none());
    }

    /// The argument kinds `register_commands` reads: the eighteen built-ins of
    /// `argument_kinds.rs:16-35`, and on top a `resource:<registry>` or the namespaced
    /// id of a kind a mod registered (`native_server.rs:95-130`). `greedy` is not one
    /// of them: `text` is the greedy string (`argument_kinds.rs:129-131`).
    const KINDS: [&str; 18] = [
        "word",
        "text",
        "integer",
        "number",
        "boolean",
        "player",
        "entity",
        "entities",
        "players",
        "item",
        "block_pos",
        "vec3",
        "vec3_uncentered",
        "column_pos",
        "rotation",
        "dimension",
        "nbt",
        "id",
    ];

    #[test]
    fn every_usage_is_a_command_the_api_can_register() {
        // `Command::new` is a plain record in this SDK (`command/types.rs:43-48`); the
        // refusal the game applies is `usage_nodes`' (`native_server.rs:75-130`), so the
        // kind check below repeats it on the same accepted set.
        for usage in usages() {
            let command = mod_api::Command::new(&usage);
            assert_eq!(command.usage, usage);
            for word in usage.split_whitespace() {
                let Some(argument) = word.strip_prefix('<').or_else(|| word.strip_prefix('['))
                else {
                    continue;
                };
                let argument = argument
                    .strip_suffix('>')
                    .or_else(|| argument.strip_suffix(']'))
                    .expect("every argument opens and closes");
                let (name, kind) = argument
                    .split_once(':')
                    .expect("every argument is <name:kind>");
                assert!(!name.is_empty(), "`{usage}`: an argument has a name");
                assert!(
                    KINDS.contains(&kind) || kind.contains(':'),
                    "`{usage}`: unknown kind `{kind}`"
                );
            }
        }
        assert_eq!(
            Subcommand::ALL.len(),
            22,
            "the table at src/colony_commands/mod.rs:252"
        );
        assert_eq!(
            usages().len(),
            26,
            "twenty-one single usages, and raid's five branches"
        );
        assert_eq!(Subcommand::Raid.usages().len(), 5);
    }

    #[test]
    fn every_word_is_getname_and_two_of_them_are_not_lower_case() {
        assert_eq!(Subcommand::SetRank.name(), "setRank");
        assert_eq!(Subcommand::SetDeletable.name(), "setDeleteable");
        assert_eq!(Subcommand::SetOwner.name(), "setowner");
        assert_eq!(
            Subcommand::LoadAllBackups.name(),
            "loadAllColoniesFromBackup"
        );
        assert_eq!(Subcommand::ClaimInfo.name(), "claiminfo");
        // Two names a caller could plausibly guess, and which no command answers to.
        assert!(spec_for("setdeleteable").is_none());
        assert!(spec_for("setOwner").is_none());
    }

    #[test]
    fn five_commands_are_the_sibling_modules_and_are_refused_with_its_name() {
        let session = session();
        for (kind, sibling) in [
            (Subcommand::AddOfficer, crate::commands::Subcommand::Add),
            (Subcommand::Teleport, crate::commands::Subcommand::Teleport),
            (Subcommand::Delete, crate::commands::Subcommand::Delete),
            (Subcommand::Info, crate::commands::Subcommand::Info),
            (Subcommand::List, crate::commands::Subcommand::List),
        ] {
            assert_eq!(kind.delegated(), Some(sibling));
            assert_eq!(
                kind.tail(),
                sibling.tail(),
                "the usage is the sibling's, not a second copy"
            );
            let answer = run(
                &session,
                &Source::operator(OWNER, [0, 70, 0]),
                Config::all_enabled(),
                &[kind.name()],
            );
            assert!(!answer.success);
            assert_eq!(
                answer.effect,
                Effect::None,
                "a delegated command changes nothing here"
            );
            assert_eq!(
                answer.lines,
                reply::refusal(&Refusal::Delegated {
                    command: kind.name(),
                    module: "commands"
                })
            );
        }
        for kind in Subcommand::ALL {
            if kind.delegated().is_some() {
                assert!(
                    kind.unsupported().is_none(),
                    "delegated wins over unsupported: {}",
                    kind.name()
                );
            }
        }
    }

    #[test]
    fn the_four_unsupported_commands_refuse_after_reading_the_precondition() {
        let session = session();
        let mut seen = 0;
        for kind in Subcommand::ALL {
            let Some(why) = kind.unsupported() else { continue };
            seen += 1;
            let words = words(kind);
            // A stranger is refused by the **precondition**, not by the missing
            // module: Java's `checkPreConditionAndExecute` runs the check first.
            let refused = run(
                &session,
                &Source::player(STRANGER, [0, 70, 0]),
                Config::default(),
                &words,
            );
            assert!(!refused.success);
            assert_ne!(
                refused.lines,
                reply::refusal(&Refusal::Unsupported {
                    command: kind.name(),
                    why
                }),
                "{} is an IMCOPCommand: the op clause comes first",
                kind.name()
            );
            // An operator reaches the refusal, and it names the reason.
            let answer = run(
                &session,
                &Source::operator(OWNER, [0, 70, 0]),
                Config::all_enabled(),
                &words,
            );
            assert_eq!(
                answer.lines,
                reply::refusal(&Refusal::Unsupported {
                    command: kind.name(),
                    why
                })
            );
        }
        assert_eq!(seen, 4);
    }

    #[test]
    fn an_operator_only_command_tells_a_player_and_says_nothing_to_a_console() {
        // `IMCOPCommand.java:22-38`.
        assert_eq!(
            authorize(Authority::Operator, None, Actor::player(STRANGER)),
            Err(Refusal::NotOperator)
        );
        assert_eq!(
            authorize(Authority::Operator, None, Actor::operator(STRANGER)),
            Ok(())
        );
        assert_eq!(
            authorize(Authority::Operator, None, Actor::console()),
            Ok(()),
            "the console holds permission level 4"
        );
        assert_eq!(
            authorize(
                Authority::Operator,
                None,
                Actor {
                    player: None,
                    op: false
                }
            ),
            Err(Refusal::Tree(crate::commands::Refusal::NotAPlayer)),
            "a source that is neither a player nor level 4 is Java's silent false"
        );
    }

    #[test]
    fn an_officer_command_needs_a_manager_and_an_op_passes_without_one() {
        let session = session();
        let colony = session.manager.record(7).expect("7 is Bridgewater");
        assert_eq!(
            authorize(Authority::Officer, Some(colony), Actor::player(OWNER)),
            Ok(())
        );
        assert_eq!(
            authorize(Authority::Officer, Some(colony), Actor::player(OFFICER)),
            Ok(()),
            "an officer is a colony manager (Permissions.java:191)"
        );
        assert_eq!(
            authorize(Authority::Officer, Some(colony), Actor::player(FRIEND)),
            Err(Refusal::Tree(crate::commands::Refusal::NotManager {
                rank: Rank::Friend
            }))
        );
        assert_eq!(
            authorize(Authority::Officer, Some(colony), Actor::player(STRANGER)),
            Err(Refusal::Tree(crate::commands::Refusal::NotManager {
                rank: Rank::Neutral
            }))
        );
        assert_eq!(
            authorize(
                Authority::Officer,
                Some(colony),
                Actor::operator(STRANGER)
            ),
            Ok(()),
            "hasPermission(OP_PERM_LEVEL) short-circuits the rank (:22-27)"
        );
    }

    #[test]
    fn a_plain_player_command_accepts_the_console_and_refuses_a_source_that_is_neither() {
        assert_eq!(
            authorize(Authority::Player, None, Actor::console()),
            Ok(()),
            "IMCCommand.java:87-90 tests the permission level, and the console has 4"
        );
        assert_eq!(
            authorize(
                Authority::Player,
                None,
                Actor {
                    player: None,
                    op: false
                }
            ),
            Err(Refusal::Tree(crate::commands::Refusal::NotAPlayer))
        );
        assert_eq!(
            authorize(Authority::Player, None, Actor::player(STRANGER)),
            Ok(())
        );
    }

    #[test]
    fn home_reads_its_switch_without_the_op_bypass_the_other_four_have() {
        let session = session();
        // The stock server has `canPlayerUseHomeTPCommand = false`
        // (`ServerConfiguration.java:154`), and an operator is refused too, where
        // `CommandColonyInfo.java:41`'s shape would let him through.
        let refused = run(
            &session,
            &Source::operator(OWNER, [0, 70, 0]),
            Config::default(),
            &["home"],
        );
        assert!(!refused.success);
        assert_eq!(
            refused.lines,
            reply::refusal(&Refusal::Tree(
                crate::commands::Refusal::DisabledInConfig {
                    flag: "canPlayerUseHomeTPCommand"
                }
            ))
        );

        // With the switch on, the owner is moved to his town hall.
        let answer = run(
            &session,
            &Source::player(OWNER, [0, 70, 0]),
            Config {
                home_tp: true,
                ..Config::default()
            },
            &["home"],
        );
        assert!(answer.success);
        assert_eq!(
            answer.effect,
            Effect::TeleportToColony {
                player: OWNER,
                colony: 7,
                dimension: OVERWORLD.to_owned(),
                at: [0, 70, 0],
            }
        );
    }

    #[test]
    fn home_finds_only_the_colony_the_player_owns_in_his_own_dimension() {
        let session = session();
        let open = Config {
            home_tp: true,
            ..Config::default()
        };
        // A friend owns nothing: `getIColonyByOwner` answers null and Java sends
        // `COMMAND_COLONY_ID_NOT_FOUND` with no argument (:75).
        let refused = run(&session, &Source::player(FRIEND, [0, 70, 0]), open, &["home"]);
        assert_eq!(
            refused.lines,
            reply::refusal(&Refusal::NoOwnedColony { player: FRIEND })
        );

        // The owner, standing in the nether, has no colony there: Java's lookup is
        // `getIColonyByOwner(level, player)`, which `Manager::owned_by` is not.
        let mut nether = session.clone();
        nether.level = NETHER.to_owned();
        let refused = run(&nether, &Source::player(OWNER, [0, 70, 0]), open, &["home"]);
        assert_eq!(
            refused.lines,
            reply::refusal(&Refusal::NoOwnedColony { player: OWNER })
        );
    }

    #[test]
    fn the_bare_literal_and_an_unknown_word_are_refused_by_the_tree() {
        let session = session();
        assert_eq!(
            run(
                &session,
                &Source::player(OWNER, [0, 70, 0]),
                Config::default(),
                &[]
            ),
            Answer::refused(&Refusal::Tree(
                crate::commands::Refusal::MissingSubcommand
            ))
        );
        assert_eq!(
            run(
                &session,
                &Source::player(OWNER, [0, 70, 0]),
                Config::default(),
                &["clai"]
            ),
            Answer::refused(&Refusal::Tree(
                crate::commands::Refusal::UnknownSubcommand {
                    word: "clai".to_owned()
                }
            ))
        );
    }

    #[test]
    fn the_parser_keeps_the_greedy_rank_whole_and_refuses_an_empty_one() {
        assert_eq!(
            parse(&["setRank", "7", "Bo", "1", "Officer"]),
            Ok(Command::SetRank {
                colony: ColonyRef::Id(7),
                player: "Bo".to_owned(),
                rank: "1 Officer".to_owned(),
            })
        );
        assert_eq!(
            parse(&["setRank", "7", "Bo"]),
            Err(Refusal::Tree(crate::commands::Refusal::MissingArgument {
                name: "rank",
                usage: Subcommand::SetRank.usage(),
            }))
        );
    }

    #[test]
    fn claim_takes_a_range_of_zero_to_ten_and_a_bool() {
        assert_eq!(
            parse(&["claim", "7", "5", "true"]),
            Ok(Command::Claim {
                colony: ColonyRef::Id(7),
                range: 5,
                add: true,
            })
        );
        assert_eq!(
            parse(&["claim", "7", "11", "true"]),
            Err(Refusal::Tree(crate::commands::Refusal::BadArgument {
                name: "range",
                word: "11".to_owned(),
                expected: "an integer between 0 and 10",
            }))
        );
        assert_eq!(
            parse(&["claim", "7", "5", "yes"]),
            Err(Refusal::Tree(crate::commands::Refusal::BadArgument {
                name: "add",
                word: "yes".to_owned(),
                expected: "true or false",
            }))
        );
    }

    #[test]
    fn claiminfo_takes_a_position_or_nothing_and_nothing_else() {
        assert_eq!(parse(&["claiminfo"]), Ok(Command::ClaimInfo { at: None }));
        assert_eq!(
            parse(&["claiminfo", "1", "64", "-3"]),
            Ok(Command::ClaimInfo {
                at: Some([1, 64, -3])
            })
        );
        assert_eq!(
            parse(&["claiminfo", "1", "64"]),
            Err(Refusal::Tree(crate::commands::Refusal::MissingArgument {
                name: "location",
                usage: Subcommand::ClaimInfo.usage(),
            }))
        );
    }

    #[test]
    fn raid_parses_its_five_shapes_and_always_forces_the_raid() {
        let Ok(Command::Raid {
            colonies,
            time,
            settings,
        }) = parse(&["raid", "7", "tonight"])
        else {
            panic!("the shortest branch of CommandRaid.build() must parse");
        };
        assert_eq!(colonies, ColonySelection::One(ColonyRef::Id(7)));
        assert_eq!(time, RaidTime::Tonight);
        assert!(settings.forced, "every branch of :41-67 forces the raid");
        assert_eq!(settings.raid_type, None);
        assert!(
            settings.allow_ships,
            "RaidSettings.defaultRaidSettings() (:203-206)"
        );
        assert_eq!(settings.raider_amount, None);
        assert_eq!(settings.location, None);

        // `@all` is the option `MultiColonyIdArgument` adds, and only `/raid` has it.
        // The location is **three** words, as `BlockPosArgument` reads them.
        assert_eq!(
            parse(&[
                "raid",
                "@all",
                "now",
                "barbarian_raid",
                "false",
                "12",
                "1",
                "2",
                "3"
            ]),
            Ok(Command::Raid {
                colonies: ColonySelection::All,
                time: RaidTime::Now,
                settings: raid::Settings {
                    forced: true,
                    raid_type: Some("barbarian_raid".to_owned()),
                    allow_ships: false,
                    raider_amount: Some(12),
                    location: Some([1, 2, 3]),
                },
            })
        );
        // Half a position is a missing argument, not a position with zeros.
        assert_eq!(
            parse(&["raid", "7", "now", "barbarian_raid", "true", "12", "1"]),
            Err(Refusal::Tree(crate::commands::Refusal::MissingArgument {
                name: "raidlocation",
                usage: Subcommand::Raid.usage(),
            }))
        );
        assert_eq!(
            parse(&["raid", "7", "tomorrow"]),
            Err(Refusal::RaidTimeUnknown {
                word: "tomorrow".to_owned()
            })
        );
        assert_eq!(
            parse(&["raid", "7", "now", "barbarian_raid", "true", "0"]),
            Err(Refusal::Tree(crate::commands::Refusal::BadArgument {
                name: "raidamount",
                word: "0".to_owned(),
                expected: "an integer of at least 1",
            }))
        );
    }

    #[test]
    fn a_command_that_names_a_colony_resolves_all_five_of_colonyidarguments_options() {
        let session = session();
        let actor = Actor::player(OWNER);
        assert_eq!(
            resolve(&session, &ColonyRef::Id(7), actor, [0, 70, 0]).map(|colony| colony.id),
            Ok(7)
        );
        assert_eq!(
            resolve(&session, &ColonyRef::Mine, actor, [0, 70, 0]).map(|colony| colony.id),
            Ok(7)
        );
        assert_eq!(
            resolve(
                &session,
                &ColonyRef::OwnerName("ada".to_owned()),
                actor,
                [0, 70, 0]
            )
            .map(|colony| colony.id),
            Ok(7),
            "the profile cache's keys are lower case, and the lookup ignores case"
        );
        assert_eq!(
            resolve(&session, &ColonyRef::OwnerUuid(OWNER), actor, [0, 70, 0])
                .map(|colony| colony.id),
            Ok(7)
        );
        // `@here` is the claim book's answer, the one `/colony claim` writes.
        assert_eq!(
            resolve(&session, &ColonyRef::Here { at: None }, actor, [0, 70, 0])
                .map(|colony| colony.id),
            Ok(7)
        );
        // A chunk nobody owns is Java's "There is no colony here".
        assert_eq!(
            resolve(
                &session,
                &ColonyRef::Here { at: None },
                actor,
                [900, 70, 900]
            ),
            Err(Refusal::Tree(crate::commands::Refusal::UnknownColony {
                reference: "@here".to_owned()
            }))
        );
        // A name nobody answers to is `ERROR_UNKNOWN_PLAYER`, not `UNKNOWN_COLONY`.
        assert_eq!(
            resolve(
                &session,
                &ColonyRef::OwnerName("Nobody".to_owned()),
                actor,
                [0, 70, 0]
            ),
            Err(Refusal::Tree(crate::commands::Refusal::UnknownPlayer {
                name: "Nobody".to_owned()
            }))
        );
    }

    #[test]
    fn an_id_of_another_dimension_is_the_numbers_own_sentence() {
        let mut session = session();
        let mut elsewhere = Colony::new(8, "Elsewhere", NETHER, [0, 70, 0], OFFICER);
        elsewhere.members.set(OFFICER, Rank::Owner);
        session.manager.insert(elsewhere).expect("a free id");
        assert_eq!(
            resolve(&session, &ColonyRef::Id(8), Actor::player(OWNER), [0, 70, 0]),
            Err(Refusal::Tree(crate::commands::Refusal::UnknownColony {
                reference: "8".to_owned()
            }))
        );
    }

    #[test]
    fn a_refusal_always_carries_a_namespaced_name() {
        for refusal in [
            Refusal::NotOperator,
            Refusal::NoChunkStorage,
            Refusal::ClaimTooLarge {
                id: 7,
                range: 11,
                max: 5,
            },
            Refusal::ClaimMaxChunks {
                held: 5001,
                threshold: 5000,
            },
            Refusal::PlayerOffline {
                name: "Bo".to_owned(),
            },
            Refusal::RankUnknown {
                name: "Wizard".to_owned(),
            },
            Refusal::RaidTypeUnknown {
                name: "dragon".to_owned(),
            },
            Refusal::RaidTimeUnknown {
                word: "later".to_owned(),
            },
            Refusal::NoOwnedColony { player: OWNER },
            Refusal::Unsupported {
                command: "export",
                why: "no filesystem",
            },
            Refusal::Delegated {
                command: "info",
                module: "commands",
            },
        ] {
            assert!(
                refusal.name().starts_with("colony.command."),
                "{}",
                refusal.name()
            );
            assert!(!refusal.name().contains(' '), "{}", refusal.name());
        }
    }

    #[test]
    fn the_owners_name_is_the_rosters_and_an_abandoned_colony_reads_as_java_writes_it() {
        let session = session();
        let colony = session.manager.record(7).expect("Bridgewater");
        assert_eq!(owner_name(&session, colony), "Ada");
        let mut abandoned = colony.clone();
        abandoned.members.set(grant::ABANDONED_OWNER, Rank::Owner);
        abandoned.members.set(OWNER, Rank::Officer);
        assert_eq!(owner_name(&session, &abandoned), "[abandoned]");
    }

    /// Every command of the tree reaches **a** decision: no word of the table can
    /// panic, and each one either refuses or answers.
    #[test]
    fn every_word_of_the_table_is_decided() {
        let session = session();
        for kind in Subcommand::ALL {
            let words = words(kind);
            let answer = run(
                &session,
                &Source::operator(OWNER, [0, 70, 0]),
                Config::all_enabled(),
                &words,
            );
            assert!(
                answer.success || !answer.lines.is_empty(),
                "{} neither ran nor said why",
                kind.name()
            );
            let _ = text(&answer);
        }
    }
}
