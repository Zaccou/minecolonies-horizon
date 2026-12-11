//! `/minecolonies citizens …` — the ten commands of
//! `core/commands/citizencommands/`, as one tree with one refusal vocabulary.
//!
//! Java reference: `EntryPoint.java:71-81` (the subtree and its order),
//! `CommandArgumentNames.java:6-15` (the argument names), and one file per
//! command. `CommandTree.java:27` builds the literal with **no executor**, which
//! is why every leaf is the only place an answer can come from.
//!
//! **Two owners, one tree — and that is the first thing to say.** Six of the ten
//! files were ported on 17/11 into `src/commands/citizen_admin/` (`info`, `list`,
//! `kill`, `teleport`, `spawnNew`, `reload`), with their own parser, pipeline,
//! refusals and replies. Re-porting them here would be a second copy of the same
//! Java, and the second copy always drifts. So this module is the **front door**
//! of the subtree and it owns the four that were missing:
//!
//! | Word | Where it runs | Java |
//! | --- | --- | --- |
//! | `info`, `list`, `kill`, `teleport`, `spawnNew`, `reload` | `commands::citizen_admin` | six files |
//! | `modify` | [`modify`] | `CommandCitizenModify.java` |
//! | `walk`, `walk stop` | [`track`] | `CommandCitizenTriggerWalkTo.java` |
//! | `trackPath` | [`track`] | `CommandCitizenTrack.java` |
//! | `trackPathType` | [`track`] | `CommandTrackType.java` |
//!
//! [`Spec::owner`] says which of the two answers a word, and `RAPPORT.md` §1 says
//! why this shape and not a full re-port.
//!
//! **No host call.** Words in, [`Answer`] out: the messages, the rule that
//! refused, the effect the caller must still perform. Nothing here registers a
//! command or touches a world — the wiring in `crate::wiring` owns that, and
//! `MANQUANT.md` lists what it still owes.
//!
//! **The order is Java's, and it is not one order.** Three preconditions exist
//! and they read their facts in different orders:
//!
//! | Interface | Order | Line |
//! | --- | --- | --- |
//! | `IMCColonyOfficerCommand` | player → colony → manager | `IMCColonyOfficerCommand.java:24-47` |
//! | `IMCOPCommand` | permission level 4, and nothing else | `IMCOPCommand.java:22-38` |
//! | (none: `walk stop`) | no check at all | `CommandCitizenTriggerWalkTo.java:126` |
//!
//! and `modify` adds two more steps *inside* its own body: the config switch
//! (`CommandCitizenModify.java:101-105`) then creative-or-console (`:107-119`).
//! [`run`] applies them in that order, which is why a friend who types
//! `citizens modify` is told "not a manager" and never "disabled in the config".

pub mod modify;
pub mod reply;
pub mod track;

use std::collections::{BTreeMap, BTreeSet};

use mod_api::Text;

use crate::colony::Colony;
use crate::commands;
use crate::commands::citizen_admin;
use crate::commands::rules;

pub use crate::commands::citizen_admin::target::Sheet;
pub use crate::commands::rules::SourceKind;
pub use crate::commands::syntax::ColonyRef;
pub use crate::commands::{Actor, Fleet};

/// Why a command did nothing. Every variant is a rule that fired, never a bare
/// `false`.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// A refusal the colony tree already names and already words: a bad
    /// argument, an unknown colony (`ColonyIdArgument.java:103-117`), a rank
    /// that is not a manager, a switch turned off
    /// (`ServerConfiguration.java:157`).
    Tree(commands::Refusal),
    /// A refusal of the six commands `commands::citizen_admin` runs: this module
    /// does not translate them, so the sentence a player reads is the one that
    /// module already wrote.
    Ported(citizen_admin::Refusal),
    /// `citizens` alone: the literal carries no executor
    /// (`CommandTree.java:27`, handed back untouched at `:60-67`), so Java's
    /// dispatcher answers "incomplete command".
    MissingSubcommand,
    /// A first word no subcommand of this subtree answers to.
    UnknownSubcommand { word: String },
    /// An `IMCOPCommand` run by a player who is not an operator
    /// (`IMCOPCommand.java:33-37`, `trackPathType` only).
    NotOperator,
    /// `modify` from a source Java's `else` catches
    /// (`CommandCitizenModify.java:111-119`): a survival-mode player, a
    /// command block or its minecart. The console is allowed.
    RequiresCreative,
    /// `walk` or `walk stop` from a source with no entity. Java does not answer
    /// this rule: it evaluates `UUID.fromString("unknown")`
    /// (`CommandCitizenTriggerWalkTo.java:76`, `:141`), which throws
    /// `IllegalArgumentException`, and Brigadier reports the command as failed.
    /// The port names what Java crashes on.
    NotAnEntity,
    /// A **literal** word that is not the one the usage takes: the field of
    /// `modify` (`saturation`, `CommandCitizenModify.java:57`) or its operation
    /// (`=`, `+`, `-`, `:58-72`). Java answers these through Brigadier, which
    /// has no name for a mis-typed literal.
    BadLiteral {
        word: String,
        expected: &'static str,
    },
}

impl Refusal {
    /// A stable name for logs and tests, namespaced like a registry entry.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Tree(inner) => inner.name(),
            Self::Ported(inner) => inner.name(),
            Self::MissingSubcommand => "citizen.command.missing_subcommand",
            Self::UnknownSubcommand { .. } => "citizen.command.unknown_subcommand",
            Self::NotOperator => "citizen.command.not_operator",
            Self::RequiresCreative => "citizen.command.requires_creative",
            Self::NotAnEntity => "citizen.command.not_an_entity",
            Self::BadLiteral { .. } => "citizen.command.bad_literal",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.name())
    }
}

/// The Java interface a command implements, hence its precondition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two interfaces this subtree uses
pub enum Authority {
    /// `IMCOPCommand` (`IMCOPCommand.java:22-38`): permission level 4, first.
    Operator,
    /// `IMCColonyOfficerCommand` (`IMCColonyOfficerCommand.java:24-47`): level 4,
    /// or a player who is a manager of the named colony.
    Manager,
}

/// Which module answers a word. The tree is one; the implementations are two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two implementations that exist
pub enum Owner {
    /// `src/commands/citizen_admin/` — already ported on 17/11, reused here.
    Sibling,
    /// This module, in [`modify`] or [`track`].
    Here,
}

/// The ten commands of `EntryPoint.java:71-81`, in Java's registration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the closed list `EntryPoint.java:72-81` registers
pub enum Subcommand {
    CitizensInfo,
    CitizensKill,
    CitizensList,
    CitizensModify,
    CitizensReload,
    CitizensSpawn,
    CitizensTeleport,
    CitizensWalk,
    CitizensTrack,
    CitizensTrackType,
}

impl Subcommand {
    /// Every command, in the order `EntryPoint.java:72-81` adds them.
    pub const ALL: [Subcommand; 10] = [
        Subcommand::CitizensInfo,
        Subcommand::CitizensKill,
        Subcommand::CitizensList,
        Subcommand::CitizensModify,
        Subcommand::CitizensReload,
        Subcommand::CitizensSpawn,
        Subcommand::CitizensTeleport,
        Subcommand::CitizensWalk,
        Subcommand::CitizensTrack,
        Subcommand::CitizensTrackType,
    ];

    /// The word, exactly as `getName()` spells it — not a port alias.
    pub fn name(self) -> &'static str {
        match self {
            Self::CitizensInfo => "info",
            Self::CitizensKill => "kill",
            Self::CitizensList => "list",
            Self::CitizensModify => "modify",
            Self::CitizensReload => "reload",
            Self::CitizensSpawn => "spawnNew",
            Self::CitizensTeleport => "teleport",
            Self::CitizensWalk => "walk",
            Self::CitizensTrack => "trackPath",
            Self::CitizensTrackType => "trackPathType",
        }
    }

    /// The line `getName()` returns from, for the report and for a reader who
    /// wants to check the spelling rather than trust it.
    pub fn name_source(self) -> &'static str {
        match self {
            Self::CitizensInfo => "CommandCitizenInfo.java:167",
            Self::CitizensKill => "CommandCitizenKill.java:77",
            Self::CitizensList => "CommandCitizenList.java:155",
            Self::CitizensModify => "CommandCitizenModify.java:46",
            Self::CitizensReload => "CommandCitizenReload.java:49",
            Self::CitizensSpawn => "CommandCitizenSpawnNew.java:46",
            Self::CitizensTeleport => "CommandCitizenTeleport.java:71",
            Self::CitizensWalk => "CommandCitizenTriggerWalkTo.java:117",
            Self::CitizensTrack => "CommandCitizenTrack.java:87",
            Self::CitizensTrackType => "CommandTrackType.java:47",
        }
    }

    /// The words before the arguments, as `EntryPoint` nests them:
    /// `getLiteral("citizens").then(getLiteral(getName()))`.
    pub fn path(self) -> &'static [&'static str] {
        match self {
            Self::CitizensInfo => &["citizens", "info"],
            Self::CitizensKill => &["citizens", "kill"],
            Self::CitizensList => &["citizens", "list"],
            Self::CitizensModify => &["citizens", "modify"],
            Self::CitizensReload => &["citizens", "reload"],
            Self::CitizensSpawn => &["citizens", "spawnNew"],
            Self::CitizensTeleport => &["citizens", "teleport"],
            Self::CitizensWalk => &["citizens", "walk"],
            Self::CitizensTrack => &["citizens", "trackPath"],
            Self::CitizensTrackType => &["citizens", "trackPathType"],
        }
    }

    /// The arguments, in the SDK's usage syntax
    /// (`crates/horizon-mod-vocab/src/command/types.rs:1-16`).
    ///
    /// Every citizen id is `IntegerArgumentType.integer(1)` (`:86` of `kill`,
    /// `:177` of `info`, …): `0` never reaches a command.
    pub fn tail(self) -> &'static str {
        match self {
            Self::CitizensInfo | Self::CitizensKill | Self::CitizensReload => {
                "<colonyID:word> <citizenID:integer>"
            }
            // The page is `integer(1)` (`CommandCitizenList.java:166`).
            Self::CitizensList => "<colonyID:word> [startpage:integer]",
            // `saturation` then one of three literals then
            // `DoubleArgumentType.doubleArg(0, MAX_SATURATION)`
            // (`CommandCitizenModify.java:57-72`); the value's name is `value`
            // (`:35`).
            Self::CitizensModify => {
                "<colonyID:word> <citizenID:integer> saturation (=|+|-) <value:double>"
            }
            // `CommandCitizenSpawnNew.java:53-54`.
            Self::CitizensSpawn => "<colonyID:word>",
            // `Vec3Argument.vec3()` under the name `location`
            // (`CommandArgumentNames.java:15`, `CommandCitizenTeleport.java:82`,
            // `CommandCitizenTriggerWalkTo.java:129`).
            Self::CitizensTeleport | Self::CitizensWalk => {
                "<colonyID:word> <citizenID:integer> <location:vec3>"
            }
            // `CommandCitizenTrack.java:96-97`.
            Self::CitizensTrack => "<colonyID:word> <citizenID:integer>",
            // `StringArgumentType.word()` under `pathjobname`
            // (`CommandTrackType.java:56`).
            Self::CitizensTrackType => "<pathjobname:word>",
        }
    }

    /// The usages this command adds beyond [`Subcommand::usage`].
    ///
    /// One command has two: `walk` takes a position **or** the word `stop`
    /// (`CommandCitizenTriggerWalkTo.java:126`), and the two are siblings in the
    /// tree, not a sub-argument.
    pub fn alternate_usages(self) -> &'static [&'static str] {
        match self {
            Self::CitizensWalk => &["citizens walk stop"],
            _ => &[],
        }
    }

    /// The interface the command implements.
    pub fn authority(self) -> Authority {
        match self {
            // `IMCOPCommand`: `spawnNew` (`CommandCitizenSpawnNew.java:23`) and
            // `trackPathType` (`CommandTrackType.java:15`).
            Self::CitizensSpawn | Self::CitizensTrackType => Authority::Operator,
            // `IMCColonyOfficerCommand`: the other eight
            // (`CommandCitizenInfo.java:32`, `CommandCitizenKill.java:27`,
            // `CommandCitizenList.java:31`, `CommandCitizenModify.java:33`,
            // `CommandCitizenReload.java:21`, `CommandCitizenTeleport.java:26`,
            // `CommandCitizenTriggerWalkTo.java:35`, `CommandCitizenTrack.java:32`).
            _ => Authority::Manager,
        }
    }

    /// Which module answers it — see [`Owner`] and the module note.
    pub fn owner(self) -> Owner {
        match self {
            Self::CitizensInfo
            | Self::CitizensKill
            | Self::CitizensList
            | Self::CitizensReload
            | Self::CitizensSpawn
            | Self::CitizensTeleport => Owner::Sibling,
            Self::CitizensModify | Self::CitizensWalk | Self::CitizensTrack
            | Self::CitizensTrackType => Owner::Here,
        }
    }

    /// The usage as it will be registered: `citizens info <colonyID:word> …`.
    pub fn usage(self) -> String {
        let words = self.path().join(" ");
        match self.tail() {
            "" => words,
            tail => format!("{words} {tail}"),
        }
    }
}

/// The spec of one command. `SPECS` is the one table: the parser's word list,
/// the usages and the authority all read it, so none of the three can drift.
#[derive(Clone, Copy, Debug)]
// exhaustive: static data, read only
pub struct Spec {
    pub kind: Subcommand,
    pub authority: Authority,
    pub owner: Owner,
    /// Where the rule comes from: the Java file and the lines that decide it.
    /// [`Subcommand::name_source`] is the narrower answer — the line `getName()`
    /// returns from — and this one is the body the port implements.
    pub source: &'static str,
}

impl Spec {
    /// The usage as it will be registered.
    pub fn usage(&self) -> String {
        self.kind.usage()
    }
}

/// The tree, in Java's registration order (`EntryPoint.java:72-81`).
pub const SPECS: [Spec; 10] = [
    // `CommandCitizenInfo` — manager, ported by the sibling.
    Spec {
        kind: Subcommand::CitizensInfo,
        source: "CommandCitizenInfo.java:39-150",
        authority: Authority::Manager,
        owner: Owner::Sibling,
    },
    // `CommandCitizenKill` — manager, plus the switch `canplayerusekillcitizenscommand`
    // read **after** the rank (`CommandCitizenKill.java:39-43`), which the
    // sibling applies.
    Spec {
        kind: Subcommand::CitizensKill,
        source: "CommandCitizenKill.java:35-70",
        authority: Authority::Manager,
        owner: Owner::Sibling,
    },
    // `CommandCitizenList` — manager, no switch.
    Spec {
        kind: Subcommand::CitizensList,
        source: "CommandCitizenList.java:59-84",
        authority: Authority::Manager,
        owner: Owner::Sibling,
    },
    // `CommandCitizenModify` — manager, then the switch and creative.
    Spec {
        kind: Subcommand::CitizensModify,
        source: "CommandCitizenModify.java:91-136",
        authority: Authority::Manager,
        owner: Owner::Here,
    },
    // `CommandCitizenReload` — manager.
    Spec {
        kind: Subcommand::CitizensReload,
        source: "CommandCitizenReload.java:29-43",
        authority: Authority::Manager,
        owner: Owner::Sibling,
    },
    // `CommandCitizenSpawnNew` — operator (`:23`).
    Spec {
        kind: Subcommand::CitizensSpawn,
        source: "CommandCitizenSpawnNew.java:31-39",
        authority: Authority::Operator,
        owner: Owner::Sibling,
    },
    // `CommandCitizenTeleport` — manager.
    Spec {
        kind: Subcommand::CitizensTeleport,
        source: "CommandCitizenTeleport.java:35-65",
        authority: Authority::Manager,
        owner: Owner::Sibling,
    },
    // `CommandCitizenTriggerWalkTo` — manager for the position form; the `stop`
    // form runs with **no** precondition at all (`:126`), which is why
    // [`Command::WalkStop`] carries no colony to authorize against.
    Spec {
        kind: Subcommand::CitizensWalk,
        source: "CommandCitizenTriggerWalkTo.java:48-144",
        authority: Authority::Manager,
        owner: Owner::Here,
    },
    // `CommandCitizenTrack` — manager.
    Spec {
        kind: Subcommand::CitizensTrack,
        source: "CommandCitizenTrack.java:40-81",
        authority: Authority::Manager,
        owner: Owner::Here,
    },
    // `CommandTrackType` — operator (`:15`).
    Spec {
        kind: Subcommand::CitizensTrackType,
        source: "CommandTrackType.java:23-41",
        authority: Authority::Operator,
        owner: Owner::Here,
    },
];

/// The spec of one command. Every variant is in the table, which a test holds, so
/// the `expect` cannot fire on a tree this crate built.
pub fn spec_of(kind: Subcommand) -> &'static Spec {
    SPECS
        .iter()
        .find(|spec| spec.kind == kind)
        .expect("the tree lists every command")
}

/// The spec a typed word names. No aliases: every word here is Java's own
/// `getName()`, so an alias would have to invent a name Java does not answer to.
pub fn spec_for(word: &str) -> Option<&'static Spec> {
    SPECS.iter().find(|spec| spec.kind.name() == word)
}

/// Every usage to register, the second form of `walk` included.
pub fn usages() -> Vec<String> {
    let mut usages = Vec::new();
    for spec in &SPECS {
        usages.push(spec.usage());
        for alternate in spec.kind.alternate_usages() {
            usages.push((*alternate).to_owned());
        }
    }
    usages
}

/// One subcommand with its arguments.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: a closed list of commands, mirrored by `Subcommand::ALL`
pub enum Command {
    /// `modify <colonyID> <citizenID> saturation (=|+|-) <value>`
    Modify {
        colony: ColonyRef,
        citizen: i32,
        adjust: modify::Adjust,
    },
    /// `walk <colonyID> <citizenID> <location>`
    Walk {
        colony: ColonyRef,
        citizen: i32,
        at: [i32; 3],
    },
    /// `walk stop` — the one form with no colony and no precondition (`:126`).
    WalkStop,
    /// `trackPath <colonyID> <citizenID>`
    Track { colony: ColonyRef, citizen: i32 },
    /// `trackPathType <pathjobname>`
    TrackType { name: String },
    /// One of the six commands `commands::citizen_admin` runs. The words are kept
    /// **whole and unparsed**: the sibling's parser is the only one that reads
    /// them, so a refusal it produces quotes its own usage, not a copy of it.
    Ported {
        kind: Subcommand,
        words: Vec<String>,
    },
}

impl Command {
    /// The tree entry this command came from.
    pub fn subcommand(&self) -> Subcommand {
        match self {
            Self::Modify { .. } => Subcommand::CitizensModify,
            Self::Walk { .. } | Self::WalkStop => Subcommand::CitizensWalk,
            Self::Track { .. } => Subcommand::CitizensTrack,
            Self::TrackType { .. } => Subcommand::CitizensTrackType,
            Self::Ported { kind, .. } => *kind,
        }
    }

    /// The colony the command names, or `None` for the three that name none:
    /// `walk stop`, `trackPathType`, and every ported command the sibling
    /// resolves itself.
    pub fn colony(&self) -> Option<&ColonyRef> {
        match self {
            Self::Modify { colony, .. }
            | Self::Walk { colony, .. }
            | Self::Track { colony, .. } => Some(colony),
            Self::WalkStop | Self::TrackType { .. } | Self::Ported { .. } => None,
        }
    }
}

/// What a command answered, and what the caller must still do.
///
/// `success` is Java's return value, where `0` is "did nothing" and `1` "ran"
/// (`IMCCommand.java:96-98`); `lines` are the messages in the order they are
/// shown — **empty** for the four commands of this module that answer nothing:
/// `walk` (`:110`), `walk stop` (`:143`), `trackPath` from a source with no
/// entity (`:45`) and `trackPathType` from one (`:27`).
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

/// Who a player tracks (`PathfindingUtils.trackingMap`: player → entity).
///
/// Java's map holds uuids only, so the toggle in `CommandEntityTrack.java:53`
/// and `CommandCitizenTrack.java:66` compares entity uuids — for a citizen
/// that is `entityCitizen.getUUID()`, for any other entity simply its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two shapes a tracked entity can arrive in here
pub enum TrackTarget {
    /// A citizen of a colony, with its entity uuid when the caller reported
    /// one (`target::Loaded::with_uuid`); `None` keeps the pair as the only
    /// identity a caller without a uuid can give.
    Citizen {
        colony: i32,
        citizen: i32,
        uuid: Option<u128>,
    },
    /// Any entity that is not resolved through a colony record — the
    /// `/mc trackPath <entity>` case (`CommandEntityTrack.java:35-64`), which
    /// the pair key could not express.
    Entity(u128),
}

impl TrackTarget {
    /// The entity uuid, when this target carries one.
    pub fn entity_uuid(self) -> Option<u128> {
        match self {
            TrackTarget::Citizen { uuid, .. } => uuid,
            TrackTarget::Entity(uuid) => Some(uuid),
        }
    }

    /// Whether two targets name the same entity, the way
    /// `trackingMap.getOrDefault(player, random).equals(entity)` decides
    /// (`CommandEntityTrack.java:53`): equal uuids are the same entity, and
    /// a missing entry never equals anything. When either side has no uuid
    /// the citizen pair is the fallback — the only identity such a caller
    /// reported — so a pair recorded before its uuid was known still toggles
    /// off instead of silently overwriting itself.
    pub fn is_same_entity(self, other: TrackTarget) -> bool {
        match (self.entity_uuid(), other.entity_uuid()) {
            (Some(left), Some(right)) => left == right,
            _ => matches!(
                (self, other),
                (
                    TrackTarget::Citizen {
                        colony: left_colony,
                        citizen: left_citizen,
                        ..
                    },
                    TrackTarget::Citizen {
                        colony: right_colony,
                        citizen: right_citizen,
                        ..
                    },
                ) if left_colony == right_colony && left_citizen == right_citizen
            ),
        }
    }
}

/// What the caller must still do. Every variant is an action this crate cannot
/// perform: no host is called here.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: the world actions these four commands order
pub enum Effect {
    /// Nothing outside the answer changed — which includes `walk` in another
    /// dimension (`:72` guards the whole body) and a silent source.
    None,
    /// The sibling's effect, passed through untouched: a kill, a teleport, a
    /// respawn, a reload. **Its `None` never arrives here** — [`ported_effect`]
    /// collapses it into this enum's own [`Effect::None`], because a refusal and
    /// a command that changed nothing are the same answer for a caller.
    Ported(citizen_admin::Effect),
    /// `setSaturation` / `increaseSaturation` / `decreaseSaturation`
    /// (`CommandCitizenModify.java:61-72`), with the value that rule produced.
    SetSaturation {
        colony: i32,
        citizen: i32,
        saturation: f64,
    },
    /// `PathfindingUtils.trackingMap.put(player, entity)`
    /// (`CommandCitizenTrack.java:76`, `CommandEntityTrack.java:63`): the
    /// target is a [`TrackTarget`], so a non-citizen entity is tracked by its
    /// bare uuid exactly as Java's `Map<UUID, UUID>` holds it.
    TrackCitizen { player: u128, target: TrackTarget },
    /// `trackingMap.remove(player)` **and** the empty `SyncPathMessage`
    /// (`CommandCitizenTrack.java:69-71`): stopping tracking also wipes the paths
    /// already drawn on that client, which is why the variant is not just a map
    /// removal.
    UntrackCitizen { player: u128 },
    /// `PathfindingUtils.trackByType.put(name, player)`
    /// (`CommandTrackType.java:38`).
    TrackType { player: u128, name: String },
    /// Every key of `trackByType` whose value is this player, removed
    /// (`CommandTrackType.java:33`).
    ClearTrackedTypes { player: u128 },
    /// `walkToPos(…, 4, true)` as a one-time AI event, or a plain navigation
    /// move (`CommandCitizenTriggerWalkTo.java:81-107`).
    Walk {
        colony: i32,
        citizen: i32,
        at: [i32; 3],
        order: track::Walk,
    },
    /// `walkingPosMap.remove(player)` (`CommandCitizenTriggerWalkTo.java:142`).
    StopWalking { player: u128 },
}

/// The server-config switches this subtree reads.
#[derive(Clone, Copy, Debug, PartialEq)]
// exhaustive: the fields these four commands read
pub struct Config {
    /// `canPlayerUseModifyCitizensCommand` — **false** by default
    /// (`ServerConfiguration.java:157`), so a stock server leaves saturation to
    /// an operator.
    pub modify_citizens: bool,
    /// `foodModifier` (`ServerConfiguration.java:135`), default `1.0`, which
    /// `decreaseSaturation` multiplies into every drop (`CitizenData.java:1168`).
    pub food_modifier: f64,
    /// `canPlayerUseKillCitizensCommand` (`ServerConfiguration.java:156`),
    /// **forwarded** to the sibling for `citizens kill`: this module runs the
    /// parser and the switch lives on the command the sibling owns.
    pub kill_citizens: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            modify_citizens: false,
            food_modifier: 1.0,
            kill_citizens: false,
        }
    }
}

impl Config {
    /// Every switch on: the test setting, and what an operator sees anyway.
    pub fn all_enabled() -> Config {
        Config {
            modify_citizens: true,
            food_modifier: 1.0,
            kill_citizens: true,
        }
    }

    /// The two switches the sibling reads, in its own type.
    pub(crate) fn forwarded(self) -> citizen_admin::Config {
        citizen_admin::Config {
            kill_citizens: self.kill_citizens,
        }
    }
}

/// The colonies a command can reach, plus the answers only the world has.
///
/// The sibling's [`citizen_admin::Session`] is reused, not re-wrapped: it already
/// holds the fleet, the source's dimension, the online list and one [`Sheet`] per
/// citizen. This type adds the three answers the four commands here need and the
/// record does not hold: a citizen's saturation (`CitizenData.saturation`), who
/// tracks which entity (`PathfindingUtils.trackingMap`), and three facts of the
/// moment — the game time, the colony's activity, and who is in creative mode.
#[derive(Clone, Debug)]
// exhaustive: this port's own view of the manager plus the world's answers
pub struct Session {
    inner: citizen_admin::Session,
    /// `(colony, citizen)` → `citizenData.getSaturation()`.
    saturations: BTreeMap<(i32, i32), f64>,
    /// `PathfindingUtils.trackingMap`, keyed by the port's own
    /// [`TrackTarget`] (see [`Effect::TrackCitizen`]).
    tracked: BTreeMap<u128, TrackTarget>,
    /// `level.getGameTime()`, which the walk event reads twice
    /// (`CommandCitizenTriggerWalkTo.java:79`, `:85`).
    game_time: u64,
    /// `colony.isActive()` (`CitizenData.java:1166`): a decrease is ignored on an
    /// inactive colony. The colony record has no such flag (`MANQUANT.md` §3).
    active: bool,
    /// `getPlayer().isCreative()` (`CommandCitizenModify.java:111`).
    creative: BTreeSet<u128>,
    /// What kind of source ran the command (`CommandCitizenModify.java:107`):
    /// [`Actor`] cannot tell the console from a command block at permission
    /// level 4, so the caller records it here like the other facts above.
    /// `Player` by default — the shape every caller that does not record it
    /// already behaved as.
    source: SourceKind,
}

impl Session {
    /// A session in one dimension, over a fleet, with no live record at all.
    pub fn new(fleet: Fleet, level: &str) -> Session {
        Session {
            inner: citizen_admin::Session::new(fleet, level),
            saturations: BTreeMap::new(),
            tracked: BTreeMap::new(),
            game_time: 0,
            active: true,
            creative: BTreeSet::new(),
            source: SourceKind::Player,
        }
    }

    /// Records a player the server holds — the sibling's answer, kept as is.
    pub fn with_online(self, player: u128) -> Session {
        let Session {
            inner,
            saturations,
            tracked,
            game_time,
            active,
            creative,
            source,
        } = self;
        Session {
            inner: inner.with_online(player),
            saturations,
            tracked,
            game_time,
            active,
            creative,
            source,
        }
    }

    /// Records one citizen's live facts — the sibling's answer, kept as is.
    pub fn with_sheet(self, colony: i32, sheet: Sheet) -> Session {
        let Session {
            inner,
            saturations,
            tracked,
            game_time,
            active,
            creative,
            source,
        } = self;
        Session {
            inner: inner.with_sheet(colony, sheet),
            saturations,
            tracked,
            game_time,
            active,
            creative,
            source,
        }
    }

    /// Records a citizen's saturation, as `ICitizenData` holds it.
    pub fn with_saturation(mut self, colony: i32, citizen: i32, saturation: f64) -> Session {
        self.saturations.insert((colony, citizen), saturation);
        self
    }

    /// Records who tracks which entity, as `PathfindingUtils.trackingMap`
    /// holds it — what a caller does with [`Effect::TrackCitizen`].
    pub fn with_tracking(mut self, player: u128, target: TrackTarget) -> Session {
        self.tracked.insert(player, target);
        self
    }

    /// Records the tick the command runs on.
    pub fn with_game_time(mut self, game_time: u64) -> Session {
        self.game_time = game_time;
        self
    }

    /// Records whether the colony is active (`CitizenData.java:1166`).
    pub fn with_active(mut self, active: bool) -> Session {
        self.active = active;
        self
    }

    /// Records a player standing in creative mode.
    pub fn with_creative(mut self, player: u128) -> Session {
        self.creative.insert(player);
        self
    }

    /// Records what kind of source ran the command — the caller's
    /// `CommandSource` read as a [`SourceKind`] (`crate::wiring::source_kind`
    /// does that mapping), which a command block needs to reach `modify`.
    pub fn with_source(mut self, source: SourceKind) -> Session {
        self.source = source;
        self
    }

    /// The sibling's session, for the sheets and the dimension.
    pub fn inner(&self) -> &citizen_admin::Session {
        &self.inner
    }

    /// The dimension the command runs in (`context.getSource().getLevel()`).
    pub fn level(&self) -> &str {
        self.inner.level()
    }

    /// The tick the command runs on.
    pub fn game_time(&self) -> u64 {
        self.game_time
    }

    /// Whether the colony is active.
    pub fn is_active(&self) -> bool {
        self.active
    }

    /// Whether the player stands in creative mode.
    pub fn is_creative(&self, player: u128) -> bool {
        self.creative.contains(&player)
    }

    /// What kind of source ran the command.
    pub fn source(&self) -> SourceKind {
        self.source
    }

    /// A citizen's saturation, when the caller recorded one.
    pub fn saturation(&self, colony: i32, citizen: i32) -> Option<f64> {
        self.saturations.get(&(colony, citizen)).copied()
    }

    /// The entity a player tracks, if any.
    pub fn tracked(&self, player: u128) -> Option<TrackTarget> {
        self.tracked.get(&player).copied()
    }
}

/// Read the words after `/minecolonies citizens`. A usage a refusal names is the
/// one the table declares, so an error can never quote a command that does not
/// exist.
pub fn parse(words: &[&str]) -> Result<Command, Refusal> {
    let Some(word) = words.first().copied() else {
        return Err(Refusal::MissingSubcommand);
    };
    let spec = spec_for(word).ok_or_else(|| Refusal::UnknownSubcommand {
        word: word.to_owned(),
    })?;
    let args = &words[1..];
    match spec.kind {
        Subcommand::CitizensModify => modify::parse(args),
        Subcommand::CitizensWalk => track::parse_walk(args),
        Subcommand::CitizensTrack => track::parse_track(args),
        Subcommand::CitizensTrackType => track::parse_track_type(args),
        // The sibling's parser is the only one that reads these six, so the
        // words are handed over whole (see [`Command::Ported`]).
        kind => Ok(Command::Ported {
            kind,
            words: words.iter().map(|word| (*word).to_owned()).collect(),
        }),
    }
}

/// **The pipeline.** Words in, answer out; nothing here needs a game.
pub fn run(session: &Session, actor: Actor, config: Config, words: &[&str]) -> Answer {
    let command = match parse(words) {
        Ok(command) => command,
        Err(refusal) => return Answer::refused(&refusal),
    };
    match execute(session, actor, config, &command) {
        Ok(answer) => answer,
        Err(refusal) => Answer::refused(&refusal),
    }
}

/// The steps, in Java's order, each refusal named.
fn execute(
    session: &Session,
    actor: Actor,
    config: Config,
    command: &Command,
) -> Result<Answer, Refusal> {
    match command {
        // The six the sibling owns: one call, its own order and its own words.
        Command::Ported { words, .. } => {
            let mut full: Vec<&str> = Vec::with_capacity(words.len() + 1);
            full.push("citizens");
            full.extend(words.iter().map(String::as_str));
            let answer = citizen_admin::run(session.inner(), actor, config.forwarded(), &full);
            Ok(Answer {
                success: answer.success,
                lines: answer.lines,
                effect: ported_effect(answer.effect),
            })
        }
        Command::Modify {
            colony,
            citizen,
            adjust,
        } => {
            let colony = officer_gate(session, actor, colony)?;
            // `CommandCitizenModify.java:107-119`: the console passes, a player
            // must be creative, and the `else` catches a command block or a
            // minecart — which are the same `Actor` as the console, so the
            // source kind is the only thing that can refuse them here. The
            // order is Java's: a non-player that passed `officer_gate` holds
            // permission level 4, so the switch at `:101-105` is already
            // bypassed exactly as `modify::execute` bypasses it, and the
            // creative check is next. A function carries no caller, so it is
            // not refused here (`MANQUANT.md` §2).
            if session.source().is_command_block() {
                return Err(Refusal::RequiresCreative);
            }
            modify::execute(session, actor, config, colony, *citizen, *adjust)
        }
        Command::Track { colony, citizen } => {
            let colony = officer_gate(session, actor, colony)?;
            track::execute_track(session, actor, colony, *citizen)
        }
        Command::Walk { colony, citizen, at } => {
            let colony = officer_gate(session, actor, colony)?;
            track::execute_walk(session, actor, colony, *citizen, *at)
        }
        // `walk stop` runs with no precondition (`:126`): nothing to authorize.
        Command::WalkStop => track::execute_walk_stop(actor),
        // `IMCOPCommand`, checked inside: the operator clause comes before the
        // "is there a player at all" question (`IMCOPCommand.java:22-38`).
        Command::TrackType { name } => track::execute_track_type(actor, name),
    }
}

/// The sibling's effect, in this module's vocabulary — **with its own "nothing"
/// left as this module's `None`**.
///
/// `citizen_admin::Effect::None` and this module's `Effect::None` are the same
/// fact, and a refusal is exactly that fact: `citizen_admin::Answer::refused`
/// builds `effect: Effect::None` for every rule that fired
/// (`src/commands/citizen_admin/mod.rs`, `impl Answer`), and Java returns `0`
/// having changed nothing (`IMCCommand.java:96-98`). Wrapping that `None` in
/// `Ported(..)` would say "the sibling did something, and it is nothing" — a
/// second shape for the same answer, which is what a caller comparing answers
/// cannot afford.
fn ported_effect(effect: citizen_admin::Effect) -> Effect {
    match effect {
        citizen_admin::Effect::None => Effect::None,
        other => Effect::Ported(other),
    }
}

/// `IMCColonyOfficerCommand.checkPreCondition` (`:22-47`), in its own order:
/// **player**, then **colony**, then **manager**.
///
/// The order is a rule, not a detail: a friend who types `trackPath 999 1` is
/// told there is no colony 999, because Java resolves the colony before it reads
/// the rank (`:36-44` then `:47`). Resolving the colony first is also what makes
/// an operator's answer the same as a member's for a valid colony.
///
/// For a non-operator source with no entity, Java returns `false` **without a
/// message** (`:30-34`); the port names the rule instead, as the sibling does
/// (`citizen_admin/RAPPORT_AUDIT.md`, K1).
fn officer_gate<'a>(
    session: &'a Session,
    actor: Actor,
    reference: &ColonyRef,
) -> Result<&'a Colony, Refusal> {
    if actor.player.is_none() && !actor.op {
        return Err(Refusal::Tree(commands::Refusal::NotAPlayer));
    }
    // `ColonyIdArgument.getColony` (`:39`), with the sibling's per-dimension rule
    // for a number and `@here` (`target::resolve_colony`).
    let colony = citizen_admin::target::resolve_colony(
        &session.inner().fleet,
        reference,
        actor,
        session.level(),
    )
    .map_err(Refusal::Ported)?;
    rules::authorize(colony, actor, rules::Requirement::Manager, None)
        .map_err(Refusal::Tree)?;
    Ok(colony)
}

/// The colony argument, in `ColonyIdArgument`'s option order.
fn colony_arg(words: &[&str], index: usize, usage: &str) -> Result<ColonyRef, Refusal> {
    Ok(crate::commands::syntax::colony_ref(required(
        words, index, "colonyID", usage,
    )?))
}

/// The citizen argument: `IntegerArgumentType.integer(1)`, so `0` and below never
/// reach a command (`CommandCitizenKill.java:86` and its nine siblings).
fn citizen_id(words: &[&str], index: usize, usage: &str) -> Result<i32, Refusal> {
    let word = required(words, index, "citizenID", usage)?;
    word.parse::<i32>()
        .ok()
        .filter(|id| *id >= 1)
        .ok_or_else(|| {
            Refusal::Tree(commands::Refusal::BadArgument {
                name: "citizenID",
                word: word.to_owned(),
                expected: "an integer of at least 1",
            })
        })
}

/// Three words that are a point, floored to blocks.
///
/// Java takes `Vec3Argument.vec3()` — decimals allowed, `~` resolved by the
/// dispatcher — and converts to a `BlockPos` before moving anything
/// (`CommandCitizenTeleport.java:55-60`), so a decimal is truncated exactly as
/// [`block_coordinate`] truncates it.
fn position(words: &[&str], index: usize, usage: &str) -> Result<[i32; 3], Refusal> {
    let mut at = [0i32; 3];
    for (axis, slot) in at.iter_mut().enumerate() {
        let word = required(words, index + axis, "location", usage)?;
        *slot = block_coordinate(word).ok_or_else(|| {
            Refusal::Tree(commands::Refusal::BadArgument {
                name: "location",
                word: word.to_owned(),
                expected: "a coordinate",
            })
        })?;
    }
    Ok(at)
}

/// One coordinate, floored: `BlockPos.containing(double)`.
fn block_coordinate(word: &str) -> Option<i32> {
    let value = word.parse::<f64>().ok()?;
    if !value.is_finite() {
        return None;
    }
    let floored = value.floor();
    if floored < f64::from(i32::MIN) || floored > f64::from(i32::MAX) {
        return None;
    }
    // The range was checked against the two bounds a moment ago.
    Some(floored as i32)
}

/// One argument, by position.
fn required<'a>(
    words: &[&'a str],
    index: usize,
    name: &'static str,
    usage: &str,
) -> Result<&'a str, Refusal> {
    words
        .get(index)
        .copied()
        .ok_or_else(|| Refusal::Tree(commands::Refusal::MissingArgument {
            name,
            usage: usage.to_owned(),
        }))
}

/// No word past `taken`.
fn only(words: &[&str], taken: usize, usage: &str) -> Result<(), Refusal> {
    match words.get(taken) {
        Some(word) => Err(Refusal::Tree(commands::Refusal::UnexpectedArgument {
            word: (*word).to_owned(),
            usage: usage.to_owned(),
        })),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::{Building, Citizen as RecordCitizen, Rank};
    use crate::commands::citizen_admin::target::Loaded;
    use crate::jobs::Job;

    const OWNER: u128 = 1;
    const OFFICER: u128 = 2;
    const FRIEND: u128 = 3;
    const STRANGER: u128 = 4;

    /// `Bridgewater`, id 7, three citizens and one of each rank that matters.
    fn colony() -> Colony {
        let mut colony = Colony::new(7, "Bridgewater", "minecraft:overworld", [0, 70, 0], OWNER);
        colony.members.set(OFFICER, Rank::Officer);
        colony.members.set(FRIEND, Rank::Friend);
        colony.citizens.push(RecordCitizen::new(1, "Ada"));
        colony.citizens.push(RecordCitizen::new(2, "Bram"));
        colony.citizens.push(RecordCitizen::new(3, "Cato"));
        colony.buildings.push(Building::new(
            "minecolonies:blockhuttownhall",
            [4, 71, 4],
            1,
        ));
        colony
    }

    /// One colony and three citizens: one idle, one working, one with no entity
    /// at all — the three branches the four commands take.
    fn session() -> Session {
        Session::new(Fleet::new(vec![colony()]), "minecraft:overworld")
            .with_sheet(
                7,
                Sheet::new(1, [0, 64, 0])
                    .with_entity(Loaded::new([1, 64, 1], 20.0, 20.0).with_uuid(1001)),
            )
            .with_sheet(
                7,
                Sheet::new(2, [0, 64, 0])
                    .with_entity(Loaded::new([2, 64, 1], 20.0, 20.0))
                    .with_job(Job::Builder),
            )
            .with_sheet(7, Sheet::new(3, [0, 64, 0]))
            .with_saturation(7, 1, 30.0)
            .with_game_time(1200)
    }

    /// The sibling's tree entry for one of the six ported words.
    fn sibling(kind: Subcommand) -> citizen_admin::Subcommand {
        match kind {
            Subcommand::CitizensInfo => citizen_admin::Subcommand::CitizensInfo,
            Subcommand::CitizensKill => citizen_admin::Subcommand::CitizensKill,
            Subcommand::CitizensList => citizen_admin::Subcommand::CitizensList,
            Subcommand::CitizensReload => citizen_admin::Subcommand::CitizensReload,
            Subcommand::CitizensSpawn => citizen_admin::Subcommand::CitizensSpawn,
            Subcommand::CitizensTeleport => citizen_admin::Subcommand::CitizensTeleport,
            other => panic!("{other:?} is not ported by the sibling"),
        }
    }

    #[test]
    fn the_tree_is_the_ten_files_of_the_java_package() {
        assert_eq!(Subcommand::ALL.len(), 10);
        for kind in Subcommand::ALL {
            assert!(!kind.name().is_empty());
            assert!(
                !kind.name_source().is_empty(),
                "{kind:?} must name the line its spelling comes from"
            );
            assert_eq!(kind.path().to_vec(), vec!["citizens", kind.name()]);
        }
        // The order is `EntryPoint.java:72-81`, not alphabetical: `kill` is
        // registered second and `modify` fourth.
        assert_eq!(Subcommand::ALL[1], Subcommand::CitizensKill);
        assert_eq!(Subcommand::ALL[3], Subcommand::CitizensModify);
    }

    #[test]
    fn every_command_has_exactly_one_spec() {
        assert_eq!(SPECS.len(), Subcommand::ALL.len());
        for kind in Subcommand::ALL {
            let spec = spec_of(kind);
            assert_eq!(spec.kind, kind);
            assert_eq!(spec_for(kind.name()).map(|spec| spec.kind), Some(kind));
            assert!(
                spec.source.contains(".java:"),
                "{kind:?} must name the Java lines it implements, not just exist"
            );
        }
        assert!(spec_for("spawn").is_none(), "`spawn` is not Java's word");
    }

    #[test]
    fn the_six_ported_commands_quote_the_siblings_own_usage() {
        for kind in Subcommand::ALL {
            if kind.owner() != Owner::Sibling {
                continue;
            }
            assert_eq!(
                kind.usage(),
                sibling(kind).usage(),
                "{kind:?} must register the usage the sibling already declares"
            );
        }
    }

    #[test]
    fn walk_has_a_second_usage_and_no_other_command_does() {
        assert_eq!(
            Subcommand::CitizensWalk.alternate_usages().to_vec(),
            vec!["citizens walk stop"]
        );
        for kind in Subcommand::ALL {
            if kind != Subcommand::CitizensWalk {
                assert!(kind.alternate_usages().is_empty());
            }
        }
        assert_eq!(usages().len(), 11, "ten commands plus `walk stop`");
    }

    #[test]
    fn the_authorities_are_the_ones_the_interfaces_declare() {
        assert_eq!(Subcommand::CitizensSpawn.authority(), Authority::Operator);
        assert_eq!(
            Subcommand::CitizensTrackType.authority(),
            Authority::Operator
        );
        for kind in Subcommand::ALL {
            if kind != Subcommand::CitizensSpawn && kind != Subcommand::CitizensTrackType {
                assert_eq!(kind.authority(), Authority::Manager);
            }
        }
    }

    #[test]
    fn the_root_alone_and_an_unknown_word_are_named_refusals() {
        assert_eq!(parse(&[]), Err(Refusal::MissingSubcommand));
        assert_eq!(
            parse(&["destroy", "7"]),
            Err(Refusal::UnknownSubcommand {
                word: "destroy".to_owned()
            })
        );
    }

    #[test]
    fn a_ported_word_is_handed_over_whole() {
        assert_eq!(
            parse(&["info", "7", "1"]),
            Ok(Command::Ported {
                kind: Subcommand::CitizensInfo,
                words: vec!["info".to_owned(), "7".to_owned(), "1".to_owned()]
            })
        );
        // Not validated here: the sibling's parser owns these words.
        assert_eq!(
            parse(&["teleport", "7", "1", "x"]),
            Ok(Command::Ported {
                kind: Subcommand::CitizensTeleport,
                words: vec![
                    "teleport".to_owned(),
                    "7".to_owned(),
                    "1".to_owned(),
                    "x".to_owned()
                ]
            })
        );
    }

    #[test]
    fn the_four_remaining_words_are_parsed_here() {
        assert!(matches!(
            parse(&["modify", "7", "1", "saturation", "=", "10"]),
            Ok(Command::Modify { .. })
        ));
        assert!(matches!(
            parse(&["walk", "7", "1", "0", "64", "0"]),
            Ok(Command::Walk { .. })
        ));
        assert_eq!(parse(&["walk", "stop"]), Ok(Command::WalkStop));
        assert_eq!(
            parse(&["trackPath", "7", "1"]),
            Ok(Command::Track {
                colony: ColonyRef::Id(7),
                citizen: 1
            })
        );
        assert_eq!(
            parse(&["trackPathType", "PathJobBuilder"]),
            Ok(Command::TrackType {
                name: "PathJobBuilder".to_owned()
            })
        );
    }

    #[test]
    fn a_ported_command_answers_with_the_siblings_words() {
        let answer = run(
            &session(),
            Actor::player(OWNER),
            Config::all_enabled(),
            &["info", "7", "99"],
        );
        assert!(!answer.success);
        assert_eq!(
            answer,
            Answer::refused(&Refusal::Ported(citizen_admin::Refusal::UnknownCitizen {
                colony: 7,
                id: 99
            }))
        );
    }

    #[test]
    fn a_ported_command_keeps_the_siblings_rank_rule() {
        let answer = run(
            &session(),
            Actor::player(FRIEND),
            Config::all_enabled(),
            &["kill", "7", "1"],
        );
        assert_eq!(
            answer,
            Answer::refused(&Refusal::Ported(citizen_admin::Refusal::Colony(
                commands::Refusal::NotManager {
                    rank: Rank::Friend
                }
            )))
        );
    }

    #[test]
    fn spawn_new_stays_operator_only() {
        let answer = run(
            &session(),
            Actor::player(OWNER),
            Config::all_enabled(),
            &["spawnNew", "7"],
        );
        assert_eq!(
            answer,
            Answer::refused(&Refusal::Ported(citizen_admin::Refusal::NotOperator))
        );
    }

    #[test]
    fn the_kill_switch_is_forwarded_to_the_sibling() {
        // A manager, a valid citizen, and the switch off: the refusal is the
        // sibling's, which proves `Config::forwarded` carries it.
        let answer = run(
            &session(),
            Actor::player(OWNER),
            Config::default(),
            &["kill", "7", "1"],
        );
        assert_eq!(
            answer,
            Answer::refused(&Refusal::Ported(
                citizen_admin::Refusal::DisabledInConfig {
                    flag: "canPlayerUseKillCitizensCommand"
                }
            ))
        );
    }

    #[test]
    fn a_ported_kill_carries_the_siblings_effect() {
        let answer = run(
            &session(),
            Actor::player(OWNER),
            Config::all_enabled(),
            &["kill", "7", "1"],
        );
        assert!(answer.success);
        assert_eq!(
            answer.effect,
            Effect::Ported(citizen_admin::Effect::KillCitizen {
                colony: 7,
                citizen: 1
            })
        );
    }

    #[test]
    fn a_manager_command_refuses_a_friend_after_resolving_the_colony() {
        assert_eq!(
            run(
                &session(),
                Actor::player(FRIEND),
                Config::all_enabled(),
                &["trackPath", "7", "1"]
            ),
            Answer::refused(&Refusal::Tree(commands::Refusal::NotManager {
                rank: Rank::Friend
            }))
        );
    }

    #[test]
    fn an_unknown_colony_is_refused_before_the_rank() {
        // A stranger and a colony that does not exist: Java resolves the colony
        // inside the precondition (`IMCColonyOfficerCommand.java:36-44`) and only
        // then reads the rank (`:47`).
        assert_eq!(
            run(
                &session(),
                Actor::player(STRANGER),
                Config::all_enabled(),
                &["trackPath", "999", "1"]
            ),
            Answer::refused(&Refusal::Ported(citizen_admin::Refusal::Colony(
                commands::Refusal::UnknownColony {
                    reference: "999".to_owned()
                }
            )))
        );
    }

    #[test]
    fn a_source_with_no_player_and_no_op_rights_is_refused_by_name() {
        let console = Actor {
            player: None,
            op: false,
        };
        assert_eq!(
            run(
                &session(),
                console,
                Config::all_enabled(),
                &["trackPath", "7", "1"]
            ),
            Answer::refused(&Refusal::Tree(commands::Refusal::NotAPlayer))
        );
    }

    #[test]
    fn modify_from_a_command_block_or_its_minecart_requires_creative() {
        // `CommandCitizenModify.java:115-117`: the `else` after the console
        // (`:107`) and the creative player (`:111`). A block at level 4 is
        // the console's `Actor`, so only the recorded source refuses it.
        for source in [SourceKind::CommandBlock, SourceKind::CommandBlockMinecart] {
            assert_eq!(
                run(
                    &session().with_source(source),
                    Actor::console(),
                    Config::all_enabled(),
                    &["modify", "7", "1", "saturation", "=", "10"],
                ),
                Answer::refused(&Refusal::RequiresCreative),
                "{source:?} falls into Java's else"
            );
        }
    }

    #[test]
    fn modify_from_the_console_still_passes() {
        // `:107-110`: `source instanceof MinecraftServer` is allowed outright.
        let answer = run(
            &session().with_source(SourceKind::Console),
            Actor::console(),
            Config::all_enabled(),
            &["modify", "7", "1", "saturation", "=", "10"],
        );
        assert!(answer.success);
        assert_eq!(
            answer.effect,
            Effect::SetSaturation {
                colony: 7,
                citizen: 1,
                saturation: 10.0,
            }
        );
    }

    #[test]
    fn modify_from_a_function_keeps_todays_behaviour() {
        // A `Function` source carries no caller (`command/mod.rs:39-45`), so
        // it is not refused in a command block's place: today's answer stands
        // until the SDK names who called it (`MANQUANT.md` §2).
        let answer = run(
            &session().with_source(SourceKind::Function),
            Actor::console(),
            Config::all_enabled(),
            &["modify", "7", "1", "saturation", "=", "10"],
        );
        assert!(answer.success);
    }

    #[test]
    fn modify_from_a_survival_player_still_requires_creative() {
        // `:111-119`, through `modify::execute`: an operator skips the rank
        // and the switch, never the creative clause.
        assert_eq!(
            run(
                &session(),
                Actor::operator(STRANGER),
                Config::all_enabled(),
                &["modify", "7", "1", "saturation", "=", "10"],
            ),
            Answer::refused(&Refusal::RequiresCreative)
        );
    }

    #[test]
    fn an_operator_skips_the_rank_clause() {
        let answer = run(
            &session(),
            Actor::operator(STRANGER),
            Config::all_enabled(),
            &["trackPath", "7", "1"],
        );
        assert!(answer.success);
        assert_eq!(
            answer.effect,
            Effect::TrackCitizen {
                player: STRANGER,
                target: TrackTarget::Citizen {
                    colony: 7,
                    citizen: 1,
                    uuid: Some(1001),
                },
            }
        );
    }

    #[test]
    fn walk_stop_needs_no_permission_and_no_colony() {
        // `CommandCitizenTriggerWalkTo.java:126`: the `stop` literal is registered
        // with a bare `executes`, without `checkPreConditionAndExecute`.
        let answer = run(
            &session(),
            Actor::player(STRANGER),
            Config::default(),
            &["walk", "stop"],
        );
        assert!(answer.success);
        assert_eq!(answer.lines, Vec::new());
        assert_eq!(answer.effect, Effect::StopWalking { player: STRANGER });
    }

    #[test]
    fn walk_stop_from_the_console_is_refused_instead_of_crashing() {
        // Java evaluates `UUID.fromString("unknown")` here (`:141`) and throws.
        assert_eq!(
            run(
                &session(),
                Actor::console(),
                Config::default(),
                &["walk", "stop"]
            ),
            Answer::refused(&Refusal::NotAnEntity)
        );
    }

    #[test]
    fn track_path_type_is_operator_only() {
        assert_eq!(
            run(
                &session(),
                Actor::player(OWNER),
                Config::all_enabled(),
                &["trackPathType", "PathJobBuilder"]
            ),
            Answer::refused(&Refusal::NotOperator)
        );
    }

    #[test]
    fn track_path_type_from_the_console_answers_nothing() {
        // `IMCOPCommand.java:22` lets a level-4 source through, and the body
        // returns 1 without a message when there is no player (`:25-28`).
        let answer = run(
            &session(),
            Actor::console(),
            Config::all_enabled(),
            &["trackPathType", "clear"],
        );
        assert!(answer.success);
        assert_eq!(answer.lines, Vec::new());
        assert_eq!(answer.effect, Effect::None);
    }

    #[test]
    fn every_refusal_has_a_stable_name() {
        let names = [
            (Refusal::MissingSubcommand, "citizen.command.missing_subcommand"),
            (
                Refusal::UnknownSubcommand {
                    word: "x".to_owned(),
                },
                "citizen.command.unknown_subcommand",
            ),
            (Refusal::NotOperator, "citizen.command.not_operator"),
            (
                Refusal::RequiresCreative,
                "citizen.command.requires_creative",
            ),
            (Refusal::NotAnEntity, "citizen.command.not_an_entity"),
            (
                Refusal::BadLiteral {
                    word: "*".to_owned(),
                    expected: "=, + or -",
                },
                "citizen.command.bad_literal",
            ),
            (
                Refusal::Tree(commands::Refusal::NotAPlayer),
                "colony.command.not_a_player",
            ),
            (
                Refusal::Ported(citizen_admin::Refusal::NotOperator),
                "citizen.command.not_operator",
            ),
        ];
        for (refusal, expected) in names {
            assert_eq!(refusal.name(), expected);
            assert_eq!(refusal.to_string(), expected);
        }
    }

    #[test]
    fn a_position_is_floored_the_way_block_pos_contains_it() {
        assert_eq!(block_coordinate("64"), Some(64));
        assert_eq!(block_coordinate("64.9"), Some(64));
        assert_eq!(block_coordinate("-0.5"), Some(-1));
        assert_eq!(block_coordinate("NaN"), None);
        assert_eq!(block_coordinate("inf"), None);
        assert_eq!(block_coordinate("~"), None, "relative is the dispatcher's job");
        assert_eq!(block_coordinate("1e40"), None);
    }

    #[test]
    fn a_citizen_id_starts_at_one() {
        assert_eq!(
            parse(&["trackPath", "7", "0"]),
            Err(Refusal::Tree(commands::Refusal::BadArgument {
                name: "citizenID",
                word: "0".to_owned(),
                expected: "an integer of at least 1"
            }))
        );
    }
}
