//! The administration commands around a citizen: inspect, list, kill, teleport,
//! spawn, reload — plus the three general commands (`ranks`, `backup`, `help`) and
//! the seven `/minecolonies kill …` sweeps of vanilla's mobs.
//!
//! Java reference: `core/commands/citizencommands/` (`CommandCitizenInfo`,
//! `CommandCitizenList`, `CommandCitizenKill`, `CommandCitizenTeleport`,
//! `CommandCitizenSpawnNew`, `CommandCitizenReload`), `core/commands/generalcommands/`
//! (`CommandGetRanks`, `CommandBackup`, `CommandHelp`), `core/commands/killcommands/`
//! (six of the seven), and the tree that registers them all, `EntryPoint.java:30-99`.
//!
//! **No host call.** A command that runs has already been parsed by the game's
//! dispatcher (`crates/horizon-mod-vocab/src/command/mod.rs:140-170`); this module
//! decides, on data alone, what the words mean, who may type them, what the player
//! reads, and what the caller must still do. The world actions are named by
//! [`Effect`] and never performed — this crate registers none of these commands
//! yet, and `MANQUANT.md` §6 says what the wiring still needs.
//!
//! **The four pieces.**
//!
//! | File | Question |
//! | --- | --- |
//! | `target` | which colony, which citizen, which player — and the facts the record lacks |
//! | `animals` | which entities a `kill` sweep selects, and how the count is said |
//! | `reply` | what the player reads, with which real values and which click |
//! | `mod` (here) | the tree, the pipeline [`run`], the refusals and the effects |
//!
//! **The order is Java's, and it is not one order.** `IMCOPCommand` checks the
//! operator level **before** anything is resolved (`:20-38`), while
//! `IMCColonyOfficerCommand` resolves the colony inside its own precondition and
//! reads the rank afterwards (`:36-47`) — and `CommandCitizenKill` reads its config
//! switch **after** both, inside `onExecute` (`:37-43`). [`execute`] is that order,
//! one numbered step at a time; a non-operator running `citizens spawnNew 999` is
//! told "Must be OP", never "no colony".
//!
//! **One refusal type, one name.** Java answers a bad usage through Brigadier and
//! a missing right by *not running*, so the port needs its own names:
//! [`Refusal`], whose [`Refusal::name`] is a stable, namespaced string.
//!
//! **And it says them where Java is silent.** That is the one deliberate
//! divergence of this subtree, stated here rather than hidden: a non-manager
//! (`IMCColonyOfficerCommand.java:22-48`), a console non-operator on `help`
//! (`CommandHelp.java:29-33`) and a name nobody answers to in `ranks`
//! (`CommandGetRanks.java:61-68`) all get **no message at all** in Java, just a
//! `0`. The port names the rule instead — a refusal a log can read is worth more
//! than a silence, and the alternative was a command that looks broken. Whoever
//! wires these up should know the sentence a player sees there is the port's, not
//! Java's.
//!
//! **What this module does not do, and why** — `MANQUANT.md`, in full. In one
//! line: no entity tick (so no citizen AI), no entity-class table (so `animals`
//! and `monster` are the host's answer), no colony event manager (so no `raider`),
//! and no creative-mode flag on the actor (so no `modify`).

pub mod animals;
pub mod reply;
pub mod target;

use std::collections::{BTreeMap, BTreeSet};

use mod_api::Text;

use crate::colony::Colony;

pub use crate::commands::syntax::ColonyRef;
pub use crate::commands::{Actor, Fleet};

use super::rules::{self, Requirement};

/// The server-config switch that can turn `citizens kill` off for non-operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: one boolean, matching the one config field these commands read
pub struct Config {
    /// `canPlayerUseKillCitizensCommand` — **false** by default
    /// (`ServerConfiguration.java:156`), so a stock server leaves a citizen's
    /// death to an operator.
    pub kill_citizens: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            kill_citizens: false,
        }
    }
}

impl Config {
    /// The switch on: what a test uses, and what an operator sees anyway.
    pub fn all_enabled() -> Config {
        Config {
            kill_citizens: true,
        }
    }
}

/// Why a command did nothing. Every variant is a rule that fired, never a bare
/// `false`.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// A refusal the colony tree already names: an unknown colony
    /// (`ColonyIdArgument.java:103-117`), an argument that is not the number the
    /// usage takes, or a player who is not a manager
    /// (`IMCColonyOfficerCommand.java:47`).
    Colony(super::Refusal),
    /// `citizens` or `kill` alone: Java's literal carries no executor — it is a
    /// bare `LiteralArgumentBuilder.literal(name)` (`CommandTree.java:27`) that
    /// `build()` hands back untouched (`:60-66`), so the dispatcher answers
    /// "incomplete command".
    MissingSubcommand,
    /// A word no subcommand answers to.
    UnknownSubcommand { word: String },
    /// An `IMCOPCommand` run by a player who is not an operator
    /// (`IMCOPCommand.java:33-37`).
    NotOperator,
    /// The switch of `CommandCitizenKill.java:39-43` is off and the actor is not
    /// an operator.
    DisabledInConfig { flag: &'static str },
    /// `help` run from the console, which Java answers with silence
    /// (`CommandHelp.java:29-33`).
    NotAPlayer,
    /// No citizen of that id in that colony (`CitizenManager.java:484-487`).
    UnknownCitizen { colony: i32, id: i32 },
    /// The citizen's entity is not loaded — unloaded, despawned **or dead**, three
    /// states Java does not tell apart (`CommandCitizenKill.java:55-59`).
    CitizenNotLoaded { colony: i32, id: i32 },
    /// The caller supplied no live record for a citizen the colony holds: a gap in
    /// the caller, not in the save.
    NoFacts { colony: i32, id: i32 },
    /// A name the profile cache does not know (`CommandGetRanks.java:61-68`).
    UnknownPlayer { name: String },
    /// A known player who is not online (`CommandGetRanks.java:70-75`).
    PlayerOffline { name: String },
    /// A colony with no town hall has no arrival position
    /// (`CitizenManager.java:239-243`), and Java dereferences the citizen it never
    /// created (`CommandCitizenSpawnNew.java:34-35`).
    NoArrivalPosition { colony: i32 },
}

impl Refusal {
    /// A stable name for logs and tests, namespaced like a registry entry.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Colony(inner) => inner.name(),
            Self::MissingSubcommand => "citizen.command.missing_subcommand",
            Self::UnknownSubcommand { .. } => "citizen.command.unknown_subcommand",
            Self::NotOperator => "citizen.command.not_operator",
            Self::DisabledInConfig { .. } => "citizen.command.disabled_in_config",
            Self::NotAPlayer => "citizen.command.not_a_player",
            Self::UnknownCitizen { .. } => "citizen.command.unknown_citizen",
            Self::CitizenNotLoaded { .. } => "citizen.command.citizen_not_loaded",
            Self::NoFacts { .. } => "citizen.command.no_facts",
            Self::UnknownPlayer { .. } => "citizen.command.unknown_player",
            Self::PlayerOffline { .. } => "citizen.command.player_offline",
            Self::NoArrivalPosition { .. } => "citizen.command.no_arrival_position",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.name())
    }
}

/// What the caller must still do, once the answer is built. Every variant is a
/// world action this crate cannot perform: no host is called here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the seven world actions these commands order
pub enum Effect {
    /// Nothing outside the answer changed.
    None,
    /// `optionalEntityCitizen.get().die(console)` (`CommandCitizenKill.java:67`).
    ///
    /// The roster removal, the grave and the mourning that follow a death are
    /// **not** repeated here: `crate::entity::death` already owns them
    /// (`EntityCitizen.java:1548-1637`), and this command only orders the death.
    ///
    /// Two contracts the host owes: the damage source is
    /// `damageSources().source(DamageSourceKeys.CONSOLE)` (`:67`), and the three
    /// lines of [`reply::kill_lines`] are sent **before** the death — Java sends
    /// them at `:61-65` and only then calls `die` at `:67`.
    KillCitizen { colony: i32, citizen: i32 },
    /// `entityCitizen.moveTo(...)` and `getNavigation().stop()`
    /// (`CommandCitizenTeleport.java:60-61`).
    ///
    /// Java passes the entity's **own** view rotation back into `moveTo`
    /// (`getViewYRot(1F)`, `getViewXRot(1F)`, `:60`), so the citizen keeps facing
    /// where it faced; a host that moves it with a default yaw would turn every
    /// teleported citizen north. And the move is followed by
    /// `getNavigation().stop()` (`:61`), which forgets the path it was walking.
    TeleportCitizen {
        colony: i32,
        citizen: i32,
        at: [i32; 3],
    },
    /// `spawnOrCreateCivilian(null, world, [], true)`
    /// (`CommandCitizenSpawnNew.java:34`); the new name comes back to
    /// [`reply::spawn`].
    SpawnCitizen { colony: i32 },
    /// `citizenData.updateEntityIfNecessary()` (`CommandCitizenReload.java:40`).
    ReloadCitizen { colony: i32, citizen: i32 },
    /// `BackUpHelper.lastBackupTime = 0; BackUpHelper.backupColonyData()`
    /// (`CommandBackup.java:22-23`); the result comes back to [`reply::backup`].
    Backup,
    /// Remove every entity of the level that the filter selects
    /// (`CommandKillAnimal.java:25-32`); the count comes back to
    /// [`animals::killed`].
    KillEntities { filter: animals::Filter },
}

/// What a command answered, and what the caller must still do.
///
/// `success` is Java's return value, where `0` is "did nothing" and `1` "ran"
/// (`IMCCommand.java:96-98`); `lines` are the messages in the order they are
/// shown — empty when only the world can supply them (`reply`'s module note).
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

/// The three Java interfaces a command can implement, which is where its
/// precondition comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three interfaces `core/commands/commandTypes/` declares
pub enum Authority {
    /// `IMCOPCommand` (`:20-38`): permission level 4, before anything else.
    Operator,
    /// `IMCColonyOfficerCommand` (`:22-48`): level 4, or a colony manager.
    Manager,
    /// `IMCCommand` (`:87-90`): a player, or level 4.
    Everyone,
}

/// One command of the three trees.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the closed list `EntryPoint.java:30-99` registers (minus `raider`)
pub enum Subcommand {
    CitizensInfo,
    CitizensList,
    CitizensKill,
    CitizensTeleport,
    CitizensSpawn,
    CitizensReload,
    Ranks,
    Backup,
    Help,
    KillAnimals,
    KillChicken,
    KillCow,
    KillMonster,
    KillPig,
    KillSheep,
}

impl Subcommand {
    /// Every command, grouped by the tree it belongs to: the six `citizens`
    /// commands, then the three general ones, then the six `kill` sweeps
    /// (`EntryPoint.java:30-37`, `:71-81`, `:93-97`).
    ///
    /// The order **inside** the `citizens` group is the port's, not
    /// `EntryPoint`'s: that tree registers info, kill, list, modify, reload,
    /// spawnNew, teleport, triggerWalkTo, track, trackType (`:72-81`), and the
    /// port lists the six of them it keeps, info first because that is the one a
    /// `list` line links to (`CommandCitizenList.java:34`).
    pub const ALL: [Subcommand; 15] = [
        Subcommand::CitizensInfo,
        Subcommand::CitizensList,
        Subcommand::CitizensKill,
        Subcommand::CitizensTeleport,
        Subcommand::CitizensSpawn,
        Subcommand::CitizensReload,
        Subcommand::Ranks,
        Subcommand::Backup,
        Subcommand::Help,
        Subcommand::KillAnimals,
        Subcommand::KillChicken,
        Subcommand::KillCow,
        Subcommand::KillMonster,
        Subcommand::KillPig,
        Subcommand::KillSheep,
    ];

    /// The literal words before the arguments, as `EntryPoint` nests them:
    /// `getLiteral("citizens").then(getLiteral(getName()))`.
    pub fn path(self) -> &'static [&'static str] {
        match self {
            Self::CitizensInfo => &["citizens", "info"],
            Self::CitizensList => &["citizens", "list"],
            Self::CitizensKill => &["citizens", "kill"],
            // `CommandCitizenTeleport.getName` (`:73`).
            Self::CitizensTeleport => &["citizens", "teleport"],
            // `CommandCitizenSpawnNew.getName` (`:47`).
            Self::CitizensSpawn => &["citizens", "spawnNew"],
            Self::CitizensReload => &["citizens", "reload"],
            Self::Ranks => &["ranks"],
            Self::Backup => &["backup"],
            Self::Help => &["help"],
            Self::KillAnimals => &["kill", "animals"],
            Self::KillChicken => &["kill", "chicken"],
            Self::KillCow => &["kill", "cow"],
            Self::KillMonster => &["kill", "monster"],
            Self::KillPig => &["kill", "pig"],
            Self::KillSheep => &["kill", "sheep"],
        }
    }

    /// The arguments, in the SDK's usage syntax
    /// (`crates/horizon-mod-vocab/src/command/types.rs:1-16`), which is also the
    /// documentation of what each takes.
    pub fn tail(self) -> &'static str {
        match self {
            // `IntegerArgumentType.integer(1)` for the citizen id
            // (`CommandCitizenInfo.java:177`) and `ColonyIdArgument.id()`.
            Self::CitizensInfo | Self::CitizensKill | Self::CitizensReload => {
                "<colonyID:word> <citizenID:integer>"
            }
            // `CommandCitizenList.java:164-166`: the page is `integer(1)`.
            Self::CitizensList => "<colonyID:word> [startpage:integer]",
            // `Vec3Argument.vec3()` (`CommandCitizenTeleport.java:82`), under the
            // argument name `location` (`CommandArgumentNames.java:15`).
            Self::CitizensTeleport => "<colonyID:word> <citizenID:integer> <location:vec3>",
            // `CommandCitizenSpawnNew.java:53-54`.
            Self::CitizensSpawn => "<colonyID:word>",
            // `GameProfileArgument.gameProfile()` then `integer()` with **no**
            // lower bound (`CommandGetRanks.java:139-141`), unlike the page of
            // `citizens list`.
            Self::Ranks => "<playername:word> [startpage:integer]",
            // `CommandBackup` and `CommandHelp` override no `build()`: they are
            // the bare literal (`IMCCommand.java:23-26`).
            Self::Backup | Self::Help => "",
            // `CommandKillAnimal.java:41-44` and its five siblings: no argument.
            Self::KillAnimals
            | Self::KillChicken
            | Self::KillCow
            | Self::KillMonster
            | Self::KillPig
            | Self::KillSheep => "",
        }
    }

    /// The interface the command implements, hence its precondition.
    pub fn authority(self) -> Authority {
        match self {
            // All three are `IMCColonyOfficerCommand`: info (`:32`), list (`:31`),
            // kill (`:27`), teleport (`:26`), reload (`:21`).
            Self::CitizensInfo
            | Self::CitizensList
            | Self::CitizensKill
            | Self::CitizensTeleport
            | Self::CitizensReload => Authority::Manager,
            // `spawnNew` is `IMCOPCommand` (`:23`) and so are `ranks` (`:27`) and
            // `backup` (`:12`).
            Self::CitizensSpawn | Self::Ranks | Self::Backup => Authority::Operator,
            // The seven kill sweeps are `IMCOPCommand` (`:11` for `animals` and
            // `monster`, `:10` for the four exact-type ones).
            Self::KillAnimals
            | Self::KillChicken
            | Self::KillCow
            | Self::KillMonster
            | Self::KillPig
            | Self::KillSheep => Authority::Operator,
            // `CommandHelp` is a plain `IMCCommand` (`:15`).
            Self::Help => Authority::Everyone,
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

/// The spec of one command. `SPECS` is the one table: the usages, the parser's
/// word list and the authority all read it, so none of the three can drift.
#[derive(Clone, Copy, Debug)]
// exhaustive: static data, read only
pub struct Spec {
    pub kind: Subcommand,
}

/// The tree. Same shape as the sibling module's `SPECS`, and the same reason: one
/// row per command, no second list of words.
pub const SPECS: [Spec; 15] = [
    Spec {
        kind: Subcommand::CitizensInfo,
    },
    Spec {
        kind: Subcommand::CitizensList,
    },
    Spec {
        kind: Subcommand::CitizensKill,
    },
    Spec {
        kind: Subcommand::CitizensTeleport,
    },
    Spec {
        kind: Subcommand::CitizensSpawn,
    },
    Spec {
        kind: Subcommand::CitizensReload,
    },
    Spec {
        kind: Subcommand::Ranks,
    },
    Spec {
        kind: Subcommand::Backup,
    },
    Spec {
        kind: Subcommand::Help,
    },
    Spec {
        kind: Subcommand::KillAnimals,
    },
    Spec {
        kind: Subcommand::KillChicken,
    },
    Spec {
        kind: Subcommand::KillCow,
    },
    Spec {
        kind: Subcommand::KillMonster,
    },
    Spec {
        kind: Subcommand::KillPig,
    },
    Spec {
        kind: Subcommand::KillSheep,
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

/// Every usage to register, which is what a future `register_commands` hands to
/// `Command::new` (`crates/horizon-mod-vocab/src/hooks/register_commands.rs`).
pub fn usages() -> Vec<String> {
    SPECS.iter().map(|spec| spec.kind.usage()).collect()
}

/// One subcommand with its arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: a closed list of commands, mirrored by `Subcommand::ALL`
pub enum Command {
    /// `citizens info <colonyID> <citizenID>`
    CitizensInfo { colony: ColonyRef, citizen: i32 },
    /// `citizens list <colonyID> [startpage]`
    CitizensList { colony: ColonyRef, page: i32 },
    /// `citizens kill <colonyID> <citizenID>`
    CitizensKill { colony: ColonyRef, citizen: i32 },
    /// `citizens teleport <colonyID> <citizenID> <location>`
    CitizensTeleport {
        colony: ColonyRef,
        citizen: i32,
        at: [i32; 3],
    },
    /// `citizens spawnNew <colonyID>`
    CitizensSpawn { colony: ColonyRef },
    /// `citizens reload <colonyID> <citizenID>`
    CitizensReload { colony: ColonyRef, citizen: i32 },
    /// `ranks <playername> [startpage]`
    Ranks { player: String, page: i32 },
    /// `backup`
    Backup,
    /// `help`
    Help,
    /// `kill <animals|chicken|cow|monster|pig|sheep>`
    Kill { filter: animals::Filter },
}

impl Command {
    /// The tree entry this command came from.
    pub fn subcommand(&self) -> Subcommand {
        match self {
            Self::CitizensInfo { .. } => Subcommand::CitizensInfo,
            Self::CitizensList { .. } => Subcommand::CitizensList,
            Self::CitizensKill { .. } => Subcommand::CitizensKill,
            Self::CitizensTeleport { .. } => Subcommand::CitizensTeleport,
            Self::CitizensSpawn { .. } => Subcommand::CitizensSpawn,
            Self::CitizensReload { .. } => Subcommand::CitizensReload,
            Self::Ranks { .. } => Subcommand::Ranks,
            Self::Backup => Subcommand::Backup,
            Self::Help => Subcommand::Help,
            Self::Kill { filter } => match filter {
                animals::Filter::Animals => Subcommand::KillAnimals,
                animals::Filter::Chicken => Subcommand::KillChicken,
                animals::Filter::Cow => Subcommand::KillCow,
                animals::Filter::Monster => Subcommand::KillMonster,
                animals::Filter::Pig => Subcommand::KillPig,
                animals::Filter::Sheep => Subcommand::KillSheep,
            },
        }
    }

    /// The authority the tree entry declares.
    pub fn authority(&self) -> Authority {
        self.subcommand().authority()
    }

    /// The colony the command names, or `None` for the commands that name none:
    /// the six kill sweeps, `ranks`, `backup` and `help`.
    pub fn colony(&self) -> Option<&ColonyRef> {
        match self {
            Self::CitizensInfo { colony, .. }
            | Self::CitizensList { colony, .. }
            | Self::CitizensKill { colony, .. }
            | Self::CitizensTeleport { colony, .. }
            | Self::CitizensSpawn { colony }
            | Self::CitizensReload { colony, .. } => Some(colony),
            Self::Ranks { .. } | Self::Backup | Self::Help | Self::Kill { .. } => None,
        }
    }
}

/// The colonies a command can reach, the level it runs in, the players who are
/// online, and one sheet per citizen.
///
/// `Fleet` is the sibling module's — the colonies, their names and the one
/// position→colony answer. The other three are the answers only the world has and
/// this crate must not guess: the source's dimension
/// (`CommandCitizenTeleport.java:58`), the online list
/// (`CommandGetRanks.java:70`), and what `ICitizenData` holds beyond the record.
#[derive(Clone, Debug)]
// exhaustive: this port's own view of the manager plus the three world answers
pub struct Session {
    pub fleet: Fleet,
    /// `context.getSource().getLevel()`, as the dimension id it names.
    level: String,
    /// The uuids `PlayerList.getPlayer` answers for.
    online: BTreeSet<u128>,
    /// `(colony, citizen)` → the live facts.
    sheets: BTreeMap<(i32, i32), target::Sheet>,
}

impl Session {
    /// A session in one dimension, over a fleet, with nobody online and no sheet.
    pub fn new(fleet: Fleet, level: &str) -> Session {
        Session {
            fleet,
            level: level.to_owned(),
            online: BTreeSet::new(),
            sheets: BTreeMap::new(),
        }
    }

    /// Records a player the server holds.
    pub fn with_online(mut self, player: u128) -> Session {
        self.online.insert(player);
        self
    }

    /// Records one citizen's live facts.
    pub fn with_sheet(mut self, colony: i32, sheet: target::Sheet) -> Session {
        self.sheets.insert((colony, sheet.citizen), sheet);
        self
    }

    /// The dimension the command runs in.
    pub fn level(&self) -> &str {
        &self.level
    }

    /// Whether the server holds this player.
    pub fn is_online(&self, player: u128) -> bool {
        self.online.contains(&player)
    }

    /// One citizen's live facts, refused when the sheet was filed under another id
    /// than the one it carries.
    pub fn sheet(&self, colony: i32, citizen: i32) -> Option<&target::Sheet> {
        self.sheets
            .get(&(colony, citizen))
            .filter(|sheet| sheet.citizen == citizen)
    }
}

/// Read the words after the root literal `/minecolonies`. A usage a refusal names
/// is the one the table declares, so an error can never quote a command that does
/// not exist.
pub fn parse(words: &[&str]) -> Result<Command, Refusal> {
    let Some(word) = words.first().copied() else {
        return Err(Refusal::MissingSubcommand);
    };
    match word {
        "citizens" => parse_citizens(&words[1..]),
        "kill" => parse_kill(&words[1..]),
        "ranks" => {
            let usage = Subcommand::Ranks.usage();
            let player = required(words, 1, "playername", &usage)?;
            let page = page(words, 2, false)?;
            only(words, 3, &usage)?;
            Ok(Command::Ranks {
                player: player.to_owned(),
                page,
            })
        }
        "backup" => {
            only(words, 1, &Subcommand::Backup.usage())?;
            Ok(Command::Backup)
        }
        "help" => {
            only(words, 1, &Subcommand::Help.usage())?;
            Ok(Command::Help)
        }
        _ => Err(Refusal::UnknownSubcommand {
            word: word.to_owned(),
        }),
    }
}

/// The six commands under `citizens`. `words` starts **after** the literal
/// `citizens`, so `words[0]` is `info`, `list`, … and the arguments follow.
fn parse_citizens(words: &[&str]) -> Result<Command, Refusal> {
    let Some(word) = words.first().copied() else {
        return Err(Refusal::MissingSubcommand);
    };
    // The arguments, once the subcommand's own word is consumed.
    let args = &words[1..];
    match word {
        "info" => {
            let usage = Subcommand::CitizensInfo.usage();
            let colony = colony_arg(args, 0, &usage)?;
            let citizen = citizen_id(args, 1, &usage)?;
            only(args, 2, &usage)?;
            Ok(Command::CitizensInfo { colony, citizen })
        }
        "list" => {
            let usage = Subcommand::CitizensList.usage();
            let colony = colony_arg(args, 0, &usage)?;
            // `IntegerArgumentType.integer(1)` (`CommandCitizenList.java:166`).
            let page = page(args, 1, true)?;
            only(args, 2, &usage)?;
            Ok(Command::CitizensList { colony, page })
        }
        "kill" => {
            let usage = Subcommand::CitizensKill.usage();
            let colony = colony_arg(args, 0, &usage)?;
            let citizen = citizen_id(args, 1, &usage)?;
            only(args, 2, &usage)?;
            Ok(Command::CitizensKill { colony, citizen })
        }
        "teleport" => {
            let usage = Subcommand::CitizensTeleport.usage();
            let colony = colony_arg(args, 0, &usage)?;
            let citizen = citizen_id(args, 1, &usage)?;
            let at = position(args, 2, &usage)?;
            only(args, 5, &usage)?;
            Ok(Command::CitizensTeleport {
                colony,
                citizen,
                at,
            })
        }
        "spawnNew" => {
            let usage = Subcommand::CitizensSpawn.usage();
            let colony = colony_arg(args, 0, &usage)?;
            only(args, 1, &usage)?;
            Ok(Command::CitizensSpawn { colony })
        }
        "reload" => {
            let usage = Subcommand::CitizensReload.usage();
            let colony = colony_arg(args, 0, &usage)?;
            let citizen = citizen_id(args, 1, &usage)?;
            only(args, 2, &usage)?;
            Ok(Command::CitizensReload { colony, citizen })
        }
        _ => Err(Refusal::UnknownSubcommand {
            word: word.to_owned(),
        }),
    }
}

/// The six ported kill sweeps. `words` starts **after** the literal `kill`.
fn parse_kill(words: &[&str]) -> Result<Command, Refusal> {
    let Some(word) = words.first().copied() else {
        return Err(Refusal::MissingSubcommand);
    };
    let filter = animals::Filter::from_word(word).ok_or_else(|| Refusal::UnknownSubcommand {
        word: word.to_owned(),
    })?;
    only(words, 2, &Subcommand::KillAnimals.usage())?;
    Ok(Command::Kill { filter })
}

/// The colony argument, in `ColonyIdArgument`'s option order (the sibling
/// module's `colony_ref`).
fn colony_arg(words: &[&str], index: usize, usage: &str) -> Result<ColonyRef, Refusal> {
    Ok(super::syntax::colony_ref(required(
        words, index, "colonyID", usage,
    )?))
}

/// The citizen argument: `IntegerArgumentType.integer(1)`, so `0` and below never
/// reach a command (`CommandCitizenKill.java:86`).
fn citizen_id(words: &[&str], index: usize, usage: &str) -> Result<i32, Refusal> {
    let word = required(words, index, "citizenID", usage)?;
    word.parse::<i32>()
        .ok()
        .filter(|id| *id >= 1)
        .ok_or_else(|| {
            Refusal::Colony(super::Refusal::BadArgument {
                name: "citizenID",
                word: word.to_owned(),
                expected: "an integer of at least 1",
            })
        })
}

/// A page, defaulting to one when absent.
///
/// `at_least_one` is the difference between the two Java arguments: `citizens
/// list` takes `integer(1)` (`CommandCitizenList.java:166`) and `ranks` takes
/// `integer()` with no bound (`CommandGetRanks.java:140`), which is why a ranks
/// page of `0` is accepted and then clamped (`:87-90`).
fn page(words: &[&str], index: usize, at_least_one: bool) -> Result<i32, Refusal> {
    let Some(word) = words.get(index).copied() else {
        return Ok(1);
    };
    word.parse::<i32>()
        .ok()
        .filter(|value| !at_least_one || *value >= 1)
        .ok_or_else(|| {
            Refusal::Colony(super::Refusal::BadArgument {
                name: "startpage",
                word: word.to_owned(),
                expected: if at_least_one {
                    "an integer of at least 1"
                } else {
                    "an integer"
                },
            })
        })
}

/// Three words that are a point, floored to blocks.
///
/// Java takes `Vec3Argument.vec3()` — decimals allowed, `~` resolved by the
/// dispatcher — and converts to a `BlockPos` before moving the citizen
/// (`CommandCitizenTeleport.java:55-60`), so a decimal is truncated exactly as
/// [`block_coordinate`] truncates it.
fn position(words: &[&str], index: usize, usage: &str) -> Result<[i32; 3], Refusal> {
    let mut at = [0i32; 3];
    for (axis, slot) in at.iter_mut().enumerate() {
        let word = required(words, index + axis, "location", usage)?;
        *slot = block_coordinate(word).ok_or_else(|| {
            Refusal::Colony(super::Refusal::BadArgument {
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
        .ok_or_else(|| super::Refusal::MissingArgument {
            name,
            usage: usage.to_owned(),
        })
        .map_err(Refusal::Colony)
}

/// No word past `taken`.
fn only(words: &[&str], taken: usize, usage: &str) -> Result<(), Refusal> {
    match words.get(taken) {
        Some(word) => Err(Refusal::Colony(super::Refusal::UnexpectedArgument {
            word: (*word).to_owned(),
            usage: usage.to_owned(),
        })),
        None => Ok(()),
    }
}

/// **The pipeline.** Words in, answer out; nothing here needs a game.
pub fn run(session: &Session, actor: Actor, config: Config, words: &[&str]) -> Answer {
    match execute(session, actor, config, words) {
        Ok(answer) => answer,
        Err(refusal) => Answer::refused(&refusal),
    }
}

/// The steps, in Java's order, each refusal named.
fn execute(
    session: &Session,
    actor: Actor,
    config: Config,
    words: &[&str],
) -> Result<Answer, Refusal> {
    let command = parse(words)?;

    // 1. `IMCOPCommand.checkPreCondition` (`:20-38`) runs before the colony is
    //    resolved — that interface resolves it in `onExecute`, not in the
    //    precondition. A non-operator is told "Must be OP", never "no colony".
    if command.authority() == Authority::Operator && !actor.op {
        return Err(Refusal::NotOperator);
    }

    // 2. The colony (`ColonyIdArgument.getColony`, `:103-117`), which an officer
    //    command resolves inside its own precondition
    //    (`IMCColonyOfficerCommand.java:36-44`) — per dimension for a number and
    //    `@here`, by owner otherwise (`:107`, `:139-144`, `:120-127`).
    let colony = match command.colony() {
        Some(reference) => Some(target::resolve_colony(
            &session.fleet,
            reference,
            actor,
            session.level(),
        )?),
        None => None,
    };

    // 3. The rank (`IMCColonyOfficerCommand.java:24-47`), after the colony and
    //    before anything else the command does.
    if command.authority() == Authority::Manager {
        let colony = colony.expect("a manager clause always names a colony");
        rules::authorize(colony, actor, Requirement::Manager, None).map_err(Refusal::Colony)?;
    }

    // 4. The config switch of `citizens kill`
    //    (`CommandCitizenKill.java:37-43`): after the rank, before the citizen.
    if matches!(&command, Command::CitizensKill { .. }) {
        gate_kill(actor, config)?;
    }

    // 5. The work.
    match &command {
        Command::CitizensInfo { citizen, .. } => {
            let colony = colony.expect("info names a colony");
            let target = target::citizen(colony, *citizen)?;
            let sheet = sheet(session, colony, target.id)?;
            Ok(Answer {
                success: true,
                lines: reply::info(colony, &target, sheet),
                effect: Effect::None,
            })
        }
        Command::CitizensList { page, .. } => {
            let colony = colony.expect("list names a colony");
            Ok(Answer {
                success: true,
                lines: reply::list(session, colony, *page),
                effect: Effect::None,
            })
        }
        Command::CitizensKill { citizen, .. } => {
            let colony = colony.expect("kill names a colony");
            let target = target::citizen(colony, *citizen)?;
            let sheet = sheet(session, colony, target.id)?;
            // `CommandCitizenKill.java:53-59`: no entity, no kill.
            let at = match &sheet.entity {
                Some(entity) => entity.position,
                None => {
                    return Err(Refusal::CitizenNotLoaded {
                        colony: colony.id,
                        id: target.id,
                    })
                }
            };
            Ok(Answer {
                success: true,
                lines: reply::kill_lines(&target, at),
                effect: Effect::KillCitizen {
                    colony: colony.id,
                    citizen: target.id,
                },
            })
        }
        Command::CitizensTeleport { citizen, at, .. } => {
            let colony = colony.expect("teleport names a colony");
            let target = target::citizen(colony, *citizen)?;
            let sheet = sheet(session, colony, target.id)?;
            // `CommandCitizenTeleport.java:46-52`.
            if sheet.entity.is_none() {
                return Err(Refusal::CitizenNotLoaded {
                    colony: colony.id,
                    id: target.id,
                });
            }
            // `:58-64`: `if (source.getLevel() == entityCitizen.level)` — another
            // level moves nothing and still answers 1, silently.
            //
            // Java reads the **entity's** level, the port the **colony's**
            // dimension: the citizen entity is spawned in the colony's own world
            // (`CitizenManager.java:270-300`, called from `spawnOrCreateCivilian`
            // with `colony.getWorld()`, `CommandCitizenSpawnNew.java:34`) and
            // nothing in Java moves a citizen between levels, so the two agree in
            // every reachable state. Reading the colony keeps the rule on data — a
            // `Sheet` that carried a disagreeing level would be a caller's lie.
            let effect = if session.level() == colony.dimension {
                Effect::TeleportCitizen {
                    colony: colony.id,
                    citizen: target.id,
                    at: *at,
                }
            } else {
                Effect::None
            };
            Ok(Answer {
                success: true,
                lines: Vec::new(),
                effect,
            })
        }
        Command::CitizensSpawn { .. } => {
            let colony = colony.expect("spawn names a colony");
            // `CitizenManager.java:238-242`: with no spawn position given, Java
            // falls back to the town hall's — and answers `null` without one
            // (`:264`), which `CommandCitizenSpawnNew.java:34-35` then
            // dereferences.
            if rules::town_hall(colony).is_none() {
                return Err(Refusal::NoArrivalPosition { colony: colony.id });
            }
            Ok(Answer {
                success: true,
                lines: Vec::new(),
                effect: Effect::SpawnCitizen { colony: colony.id },
            })
        }
        Command::CitizensReload { citizen, .. } => {
            let colony = colony.expect("reload names a colony");
            let target = target::citizen(colony, *citizen)?;
            Ok(Answer {
                success: true,
                lines: vec![reply::reload(target.id)],
                effect: Effect::ReloadCitizen {
                    colony: colony.id,
                    citizen: target.id,
                },
            })
        }
        Command::Ranks { player, page } => {
            let uuid = target::player(&session.fleet, player)?;
            target::online(&session.online, uuid, player)?;
            Ok(Answer {
                success: true,
                lines: reply::ranks(session, uuid, *page),
                effect: Effect::None,
            })
        }
        Command::Backup => Ok(Answer {
            success: true,
            lines: Vec::new(),
            effect: Effect::Backup,
        }),
        Command::Help => {
            // `CommandHelp.java:29-33`: a sender that is not a player is answered
            // with nothing at all.
            if actor.player.is_none() {
                return Err(Refusal::NotAPlayer);
            }
            Ok(Answer {
                success: true,
                lines: reply::help(),
                effect: Effect::None,
            })
        }
        Command::Kill { filter } => Ok(Answer {
            success: true,
            lines: Vec::new(),
            effect: Effect::KillEntities { filter: *filter },
        }),
    }
}

/// The citizen's live facts, or the caller's gap named.
fn sheet<'a>(
    session: &'a Session,
    colony: &Colony,
    citizen: i32,
) -> Result<&'a target::Sheet, Refusal> {
    session
        .sheet(colony.id, citizen)
        .ok_or(Refusal::NoFacts {
            colony: colony.id,
            id: citizen,
        })
}

/// `!context.getSource().hasPermission(OP_PERM_LEVEL) &&
/// !MineColonies.getConfig().getServer().canPlayerUseKillCitizensCommand.get()`
/// (`CommandCitizenKill.java:39-43`): an operator ignores the switch.
fn gate_kill(actor: Actor, config: Config) -> Result<(), Refusal> {
    if actor.op || config.kill_citizens {
        Ok(())
    } else {
        Err(Refusal::DisabledInConfig {
            flag: "canPlayerUseKillCitizensCommand",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::{Building, Citizen as RecordCitizen, Rank};

    const OWNER: u128 = 1;
    const OFFICER: u128 = 2;
    const FRIEND: u128 = 3;
    const STRANGER: u128 = 4;

    /// `Bridgewater`, id 7, three citizens, one of each rank that matters.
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
        colony.buildings.push(Building::new(
            "minecolonies:blockhutbuilder",
            [10, 64, 10],
            1,
        ));
        colony
    }

    fn session() -> Session {
        let fleet = Fleet::new(vec![colony()])
            .with_name(OWNER, "Ada")
            .with_name(FRIEND, "Cy");
        Session::new(fleet, "minecraft:overworld")
            .with_online(OWNER)
            .with_sheet(7, sheets(1))
            .with_sheet(7, sheets(2))
            .with_sheet(7, sheets(3))
    }

    /// One sheet per citizen, all three loaded, so `list` prints two lines each.
    fn sheets(citizen: i32) -> target::Sheet {
        let name = match citizen {
            1 => "Ada",
            2 => "Bram",
            _ => "Cato",
        };
        target::Sheet::new(citizen, [0, 64, 0])
            .with_entity(target::Loaded::new([citizen, 64, 0], 20.0, 20.0))
            .with_job(crate::jobs::Job::Builder)
            .with_work([10, 64, 10])
            .with_home([4, 71, 4])
            .with_food(target::Food {
                full_history: true,
                quality: 1,
                diversity: 1,
                last_eaten: vec![name.to_owned()],
            })
    }

    fn text(answer: &Answer) -> Vec<String> {
        answer.lines.iter().map(reply::plain).collect()
    }

    #[test]
    fn the_tree_lists_every_command_once_and_every_usage_is_registrable() {
        assert_eq!(SPECS.len(), Subcommand::ALL.len());
        for (spec, kind) in SPECS.iter().zip(Subcommand::ALL) {
            assert_eq!(spec.kind, kind, "the table is in tree order");
            assert_eq!(spec_of(kind).kind, kind);
            let usage = kind.usage();
            assert!(
                usage.starts_with(&kind.path().join(" ")),
                "{usage} does not start with its own words"
            );
        }
        let usages = usages();
        assert_eq!(usages.len(), 15);
        assert!(usages.contains(&"citizens info <colonyID:word> <citizenID:integer>".to_owned()));
        assert!(usages.contains(&"citizens spawnNew <colonyID:word>".to_owned()));
        assert!(usages.contains(&"citizens teleport <colonyID:word> <citizenID:integer> <location:vec3>".to_owned()));
        assert!(usages.contains(&"ranks <playername:word> [startpage:integer]".to_owned()));
        assert!(usages.contains(&"backup".to_owned()));
        assert!(usages.contains(&"kill sheep".to_owned()));
    }

    #[test]
    fn the_arguments_are_read_the_way_the_usages_declare_them() {
        assert_eq!(
            parse(&["citizens", "info", "7", "3"]),
            Ok(Command::CitizensInfo {
                colony: ColonyRef::Id(7),
                citizen: 3
            })
        );
        assert_eq!(
            parse(&["citizens", "list", "7"]),
            Ok(Command::CitizensList {
                colony: ColonyRef::Id(7),
                page: 1
            })
        );
        assert_eq!(
            parse(&["citizens", "list", "7", "2"]),
            Ok(Command::CitizensList {
                colony: ColonyRef::Id(7),
                page: 2
            })
        );
        assert_eq!(
            parse(&["citizens", "teleport", "@here", "1", "1", "64", "-3"]),
            Ok(Command::CitizensTeleport {
                colony: ColonyRef::Here { at: None },
                citizen: 1,
                at: [1, 64, -3]
            })
        );
        assert_eq!(
            parse(&["citizens", "spawnNew", "7"]),
            Ok(Command::CitizensSpawn {
                colony: ColonyRef::Id(7)
            })
        );
        assert_eq!(
            parse(&["ranks", "Ada"]),
            Ok(Command::Ranks {
                player: "Ada".to_owned(),
                page: 1
            })
        );
        assert_eq!(parse(&["backup"]), Ok(Command::Backup));
        assert_eq!(parse(&["help"]), Ok(Command::Help));
        assert_eq!(
            parse(&["kill", "animals"]),
            Ok(Command::Kill {
                filter: animals::Filter::Animals
            })
        );
    }

    #[test]
    fn a_root_alone_or_a_word_no_subcommand_answers_to_is_named() {
        assert_eq!(parse(&[]), Err(Refusal::MissingSubcommand));
        assert_eq!(
            parse(&["citizens"]),
            Err(Refusal::MissingSubcommand),
            "Java's literal has no executor (CommandTree.java:25-29)"
        );
        assert_eq!(
            parse(&["destroy", "7"]),
            Err(Refusal::UnknownSubcommand {
                word: "destroy".to_owned()
            })
        );
        assert_eq!(
            parse(&["citizens", "spawn", "7"]),
            Err(Refusal::UnknownSubcommand {
                word: "spawn".to_owned()
            }),
            "the Java name is `spawnNew` (CommandCitizenSpawnNew.java:47)"
        );
        assert_eq!(
            parse(&["kill", "raider"]),
            Err(Refusal::UnknownSubcommand {
                word: "raider".to_owned()
            }),
            "raider needs the colony event manager the port has not"
        );
    }

    #[test]
    fn an_argument_that_is_missing_surplus_or_not_of_its_kind_is_refused() {
        assert_eq!(
            parse(&["citizens", "info", "7"]),
            Err(Refusal::Colony(super::super::Refusal::MissingArgument {
                name: "citizenID",
                usage: "citizens info <colonyID:word> <citizenID:integer>".to_owned()
            }))
        );
        assert_eq!(
            parse(&["citizens", "info", "7", "1", "extra"]),
            Err(Refusal::Colony(super::super::Refusal::UnexpectedArgument {
                word: "extra".to_owned(),
                usage: "citizens info <colonyID:word> <citizenID:integer>".to_owned()
            }))
        );
        assert_eq!(
            parse(&["citizens", "kill", "7", "0"]),
            Err(Refusal::Colony(super::super::Refusal::BadArgument {
                name: "citizenID",
                word: "0".to_owned(),
                expected: "an integer of at least 1"
            })),
            "`IntegerArgumentType.integer(1)` refuses 0 before the command runs"
        );
        assert_eq!(
            parse(&["citizens", "list", "7", "0"]),
            Err(Refusal::Colony(super::super::Refusal::BadArgument {
                name: "startpage",
                word: "0".to_owned(),
                expected: "an integer of at least 1"
            }))
        );
        assert_eq!(
            parse(&["citizens", "teleport", "7", "1", "1", "2", "z"]),
            Err(Refusal::Colony(super::super::Refusal::BadArgument {
                name: "location",
                word: "z".to_owned(),
                expected: "a coordinate"
            }))
        );
    }

    #[test]
    fn a_ranks_page_of_zero_is_accepted_because_that_argument_has_no_lower_bound() {
        // `IntegerArgumentType.integer()` (`CommandGetRanks.java:140`).
        assert_eq!(
            parse(&["ranks", "Ada", "0"]),
            Ok(Command::Ranks {
                player: "Ada".to_owned(),
                page: 0
            })
        );
        assert_eq!(
            parse(&["ranks", "Ada", "-3"]),
            Ok(Command::Ranks {
                player: "Ada".to_owned(),
                page: -3
            })
        );
    }

    #[test]
    fn a_decimal_coordinate_is_floored_the_way_a_block_position_is() {
        assert_eq!(block_coordinate("1.9"), Some(1));
        assert_eq!(block_coordinate("-0.5"), Some(-1));
        assert_eq!(block_coordinate("64"), Some(64));
        assert_eq!(block_coordinate("~"), None);
        assert_eq!(block_coordinate("NaN"), None);
    }

    /// **The test that counts.** A list over a colony of three citizens renders
    /// the three, in order, with the fields Java prints.
    #[test]
    fn a_list_over_three_citizens_renders_the_three_with_javas_fields_in_order() {
        let session = session();
        let answer = run(
            &session,
            Actor::player(OWNER),
            Config::all_enabled(),
            &["citizens", "list", "7"],
        );
        assert!(answer.success);
        assert_eq!(
            text(&answer),
            [
                "   ------------------ page 1 of 1 ------------------",
                "ID:  1  Name:  Ada",
                "Citizen position: x=1 y=64 z=0",
                "ID:  2  Name:  Bram",
                "Citizen position: x=2 y=64 z=0",
                "ID:  3  Name:  Cato",
                "Citizen position: x=3 y=64 z=0",
                " ---------------- <- prev | next ->  ----------------",
            ]
        );
        assert_eq!(answer.effect, Effect::None);
    }

    /// **The other half of the test that counts.** An unknown id is refused by
    /// name, never answered with an empty list.
    #[test]
    fn a_kill_on_an_unknown_id_is_refused_by_name_not_answered_with_an_empty_list() {
        let session = session();
        let answer = run(
            &session,
            Actor::player(OWNER),
            Config::all_enabled(),
            &["citizens", "kill", "7", "99"],
        );
        assert!(!answer.success);
        assert_eq!(
            text(&answer),
            [
                "Wrong citizen ID, no citizen found.",
                "Colony 7 has no citizen 99.",
            ]
        );
        assert_eq!(answer.effect, Effect::None, "no death is ordered");
        assert!(answer.lines.len() > 1, "not an empty list");
    }

    #[test]
    fn info_answers_with_the_citizens_lines_and_changes_nothing() {
        let session = session();
        let answer = run(
            &session,
            Actor::player(OWNER),
            Config::all_enabled(),
            &["citizens", "info", "7", "2"],
        );
        assert!(answer.success);
        let lines = text(&answer);
        assert_eq!(lines[0], "ID:  2  Name:  Bram");
        assert_eq!(lines[1], "Citizen position: x=2 y=64 z=0");
        assert_eq!(lines[2], "Health: 20.0 Max Health: 20.0");
        assert_eq!(lines[3], "Home position: x=4 y=71 z=4");
        assert_eq!(lines[4], "Work position: x=10 y=64 z=10");
        assert_eq!(lines[5], "Job: com.minecolonies.job.builder");
        assert_eq!(lines[6], "Stuck level: 0");
        assert_eq!(answer.effect, Effect::None);
    }

    #[test]
    fn info_without_a_sheet_names_the_callers_gap_instead_of_inventing_a_position() {
        let session = Session::new(Fleet::new(vec![colony()]), "minecraft:overworld");
        let answer = run(
            &session,
            Actor::player(OWNER),
            Config::all_enabled(),
            &["citizens", "info", "7", "1"],
        );
        assert!(!answer.success);
        assert_eq!(
            text(&answer),
            ["No live record was supplied for citizen 1 of colony 7."]
        );
        assert_eq!(answer.effect, Effect::None);
    }

    #[test]
    fn a_friend_may_not_inspect_a_citizen_and_a_stranger_may_not_even_reach_the_colony() {
        let session = session();
        let friend = run(
            &session,
            Actor::player(FRIEND),
            Config::all_enabled(),
            &["citizens", "info", "7", "1"],
        );
        assert!(!friend.success);
        assert_eq!(
            text(&friend),
            ["Your rank (Friend) is not a colony manager"],
            "IMCColonyOfficerCommand.java:47"
        );

        let stranger = run(
            &session,
            Actor::player(STRANGER),
            Config::all_enabled(),
            &["citizens", "info", "7", "1"],
        );
        assert!(!stranger.success);
        assert_eq!(
            text(&stranger),
            ["Your rank (Neutral) is not a colony manager"]
        );
    }

    #[test]
    fn an_officer_may_inspect_but_only_an_operator_may_spawn() {
        let session = session();
        let inspected = run(
            &session,
            Actor::player(OFFICER),
            Config::all_enabled(),
            &["citizens", "info", "7", "1"],
        );
        assert!(inspected.success, "an officer is a manager");

        let refused = run(
            &session,
            Actor::operator(OFFICER),
            Config::all_enabled(),
            &["citizens", "spawnNew", "7"],
        );
        assert!(refused.success, "IMCOPCommand lets an operator through");

        let plain = run(
            &session,
            Actor::player(OFFICER),
            Config::all_enabled(),
            &["citizens", "spawnNew", "7"],
        );
        assert!(!plain.success);
        assert_eq!(text(&plain), ["Must be OP to use this command."]);
    }

    #[test]
    fn the_operator_clause_runs_before_the_colony_is_resolved() {
        // `IMCOPCommand.java:20-38` has no colony argument at all: a non-operator
        // naming colony 999 is told "Must be OP", not "no colony".
        let session = session();
        let answer = run(
            &session,
            Actor::player(OWNER),
            Config::all_enabled(),
            &["citizens", "spawnNew", "999"],
        );
        assert_eq!(text(&answer), ["Must be OP to use this command."]);
    }

    #[test]
    fn the_kill_switch_stops_a_manager_unless_he_is_an_operator() {
        let session = session();
        let refused = run(
            &session,
            Actor::player(OWNER),
            Config::default(),
            &["citizens", "kill", "7", "1"],
        );
        assert!(!refused.success);
        assert_eq!(
            text(&refused),
            ["This command is disabled in the config."],
            "Java's message names no config line (CommandCitizenKill.java:41)"
        );
        assert_eq!(refused.effect, Effect::None);

        let allowed = run(
            &session,
            Actor::operator(OWNER),
            Config::default(),
            &["citizens", "kill", "7", "1"],
        );
        assert!(allowed.success);
        assert_eq!(
            allowed.effect,
            Effect::KillCitizen {
                colony: 7,
                citizen: 1
            }
        );
    }

    #[test]
    fn kill_orders_the_death_and_prints_the_three_lines_before_it() {
        let session = session();
        let answer = run(
            &session,
            Actor::player(OWNER),
            Config::all_enabled(),
            &["citizens", "kill", "7", "1"],
        );
        assert!(answer.success);
        assert_eq!(
            text(&answer),
            [
                "ID:  1  Name:  Ada",
                "Citizen position: x=1 y=64 z=0",
                "Has been killed.",
            ]
        );
        assert_eq!(
            answer.effect,
            Effect::KillCitizen {
                colony: 7,
                citizen: 1
            }
        );
    }

    #[test]
    fn a_citizen_whose_entity_is_not_loaded_cannot_be_killed() {
        // `CommandCitizenKill.java:53-59`: a dead citizen and an unloaded one are
        // the same answer.
        let session = Session::new(Fleet::new(vec![colony()]), "minecraft:overworld")
            .with_sheet(7, target::Sheet::new(1, [0, 0, 0]));
        let answer = run(
            &session,
            Actor::player(OWNER),
            Config::all_enabled(),
            &["citizens", "kill", "7", "1"],
        );
        assert!(!answer.success);
        assert_eq!(
            text(&answer),
            [
                "Citizen entity not loaded!",
                "Citizen 1 of colony 7 has no loaded entity.",
            ]
        );
        assert_eq!(answer.effect, Effect::None);
    }

    #[test]
    fn teleport_moves_the_citizen_and_says_nothing() {
        // `CommandCitizenTeleport.java:60-64`: no message, return 1.
        let session = session();
        let answer = run(
            &session,
            Actor::player(OWNER),
            Config::all_enabled(),
            &["citizens", "teleport", "7", "2", "9", "70", "-9"],
        );
        assert!(answer.success);
        assert!(answer.lines.is_empty());
        assert_eq!(
            answer.effect,
            Effect::TeleportCitizen {
                colony: 7,
                citizen: 2,
                at: [9, 70, -9]
            }
        );
    }

    #[test]
    fn teleport_from_another_dimension_changes_nothing_and_still_ran() {
        // `CommandCitizenTeleport.java:58-64`: `if (source.getLevel() ==
        // entityCitizen.level)` — else nothing moves and 1 is returned.
        //
        // The colony must be named `@mine` here, not by its id: a number is looked
        // up in the source's own world (`ColonyIdArgument.java:107`), so
        // `teleport 7 …` from the nether never reaches `:58` — it is refused as an
        // unknown colony. `@mine` goes through the owner index, which ignores the
        // level on a server (`:120-127`, `ColonyManager.java:518-520`), and *that*
        // is the path Java's `:58` guards.
        let session = Session::new(
            Fleet::new(vec![colony()]),
            "minecraft:the_nether",
        )
        .with_sheet(7, sheets(2));
        let answer = run(
            &session,
            Actor::player(OWNER),
            Config::all_enabled(),
            &["citizens", "teleport", "@mine", "2", "9", "70", "-9"],
        );
        assert!(answer.success);
        assert!(answer.lines.is_empty());
        assert_eq!(answer.effect, Effect::None);
    }

    #[test]
    fn a_citizen_of_another_dimension_is_not_reached_by_id() {
        // `ColonyIdArgument.java:107` → `ColonyManager.java:233-243`: the same id
        // in another world is not found, so `kill` from the nether is refused
        // before any citizen is looked for.
        let session = Session::new(
            Fleet::new(vec![colony()]),
            "minecraft:the_nether",
        )
        .with_sheet(7, sheets(2));
        let cases: [&[&str]; 5] = [
            &["citizens", "info", "7", "2"],
            &["citizens", "list", "7"],
            &["citizens", "kill", "7", "2"],
            &["citizens", "teleport", "7", "2", "9", "70", "-9"],
            &["citizens", "reload", "7", "2"],
        ];
        for words in cases {
            let answer = run(
                &session,
                Actor::player(OWNER),
                Config::all_enabled(),
                words,
            );
            assert!(!answer.success, "{words:?}");
            assert_eq!(
                text(&answer),
                ["Colony with ID 7 could not be found in this dimension!"],
                "{words:?}"
            );
            assert_eq!(answer.effect, Effect::None, "{words:?}");
        }
    }

    #[test]
    fn teleport_refuses_a_citizen_with_no_entity() {
        let session = Session::new(Fleet::new(vec![colony()]), "minecraft:overworld")
            .with_sheet(7, target::Sheet::new(2, [0, 0, 0]));
        let answer = run(
            &session,
            Actor::player(OWNER),
            Config::all_enabled(),
            &["citizens", "teleport", "7", "2", "9", "70", "-9"],
        );
        assert_eq!(
            answer.lines.get(0).map(reply::plain).as_deref(),
            Some("Citizen entity not loaded!")
        );
    }

    #[test]
    fn spawn_orders_the_creation_and_only_names_the_citizen_once_the_host_answers() {
        let session = session();
        let answer = run(
            &session,
            Actor::operator(OWNER),
            Config::all_enabled(),
            &["citizens", "spawnNew", "7"],
        );
        assert!(answer.success);
        assert!(
            answer.lines.is_empty(),
            "Java prints the new name (:35), which the port cannot know yet"
        );
        assert_eq!(answer.effect, Effect::SpawnCitizen { colony: 7 });
        assert_eq!(
            reply::plain(&reply::spawn("Dee")),
            "Spawned new citizen (Dee)."
        );
    }

    #[test]
    fn spawn_refuses_a_colony_with_no_arrival_position() {
        // `CitizenManager.java:238-242` finds no town hall position to fall back
        // to and `:264` answers `null`, which `CommandCitizenSpawnNew.java:34-35`
        // dereferences.
        let mut colony = colony();
        colony.buildings.clear();
        let session = Session::new(Fleet::new(vec![colony]), "minecraft:overworld");
        let answer = run(
            &session,
            Actor::operator(OWNER),
            Config::all_enabled(),
            &["citizens", "spawnNew", "7"],
        );
        assert!(!answer.success);
        assert_eq!(
            text(&answer),
            ["Colony 7 has no town hall, so a new citizen has nowhere to appear."]
        );
        assert_eq!(answer.effect, Effect::None);
    }

    #[test]
    fn reload_updates_the_entity_and_names_the_id() {
        // `CommandCitizenReload.java:40-41`.
        let session = session();
        let answer = run(
            &session,
            Actor::player(OWNER),
            Config::all_enabled(),
            &["citizens", "reload", "7", "3"],
        );
        assert!(answer.success);
        assert_eq!(text(&answer), ["Updated entity for citizen ID 3."]);
        assert_eq!(
            answer.effect,
            Effect::ReloadCitizen {
                colony: 7,
                citizen: 3
            }
        );
    }

    #[test]
    fn ranks_lists_the_colonies_of_a_player_who_is_online() {
        let fleet = Fleet::new(vec![colony()]).with_name(FRIEND, "Cy");
        let session = Session::new(fleet, "minecraft:overworld").with_online(FRIEND);
        let answer = run(
            &session,
            Actor::operator(FRIEND),
            Config::all_enabled(),
            &["ranks", "Cy"],
        );
        assert!(answer.success);
        assert_eq!(
            text(&answer),
            [
                "   ------------------ page 1 of 1 ------------------",
                "ID: 7  Name: Bridgewater  Rank: Friend",
                " ---------------- <- prev | next ->  ----------------",
            ]
        );
        assert_eq!(answer.effect, Effect::None);
    }

    #[test]
    fn ranks_refuses_a_name_nobody_answers_to_and_a_player_who_is_offline() {
        let session = Session::new(
            Fleet::new(vec![colony()]).with_name(OWNER, "Ada"),
            "minecraft:overworld",
        );
        let unknown = run(
            &session,
            Actor::operator(OWNER),
            Config::all_enabled(),
            &["ranks", "Zoe"],
        );
        assert_eq!(text(&unknown), ["Player Zoe could not be found."]);
        assert_eq!(unknown.success, false);

        let offline = run(
            &session,
            Actor::operator(OWNER),
            Config::all_enabled(),
            &["ranks", "Ada"],
        );
        assert_eq!(text(&offline), ["Player Ada could not be found."]);
        assert_eq!(offline.success, false);
    }

    #[test]
    fn backup_orders_a_backup_and_leaves_the_line_to_the_host() {
        let session = session();
        let answer = run(
            &session,
            Actor::operator(OWNER),
            Config::all_enabled(),
            &["backup"],
        );
        assert!(answer.success);
        assert!(answer.lines.is_empty());
        assert_eq!(answer.effect, Effect::Backup);
        assert_eq!(
            reply::plain(&reply::backup(true)),
            "Successfully backed up colony data!"
        );
        assert_eq!(
            reply::plain(&reply::backup(false)),
            "Failed to back up colony data!"
        );
    }

    #[test]
    fn help_answers_a_player_and_refuses_the_console_by_name() {
        let session = session();
        let player = run(
            &session,
            Actor::player(OWNER),
            Config::all_enabled(),
            &["help"],
        );
        assert!(player.success);
        assert_eq!(player.lines.len(), 4);

        let console = run(
            &session,
            Actor::console(),
            Config::all_enabled(),
            &["help"],
        );
        assert!(!console.success);
        assert_eq!(text(&console), ["Only a player can run this command"]);
    }

    #[test]
    fn each_kill_sweep_orders_the_removal_of_its_own_filter() {
        for filter in animals::Filter::ALL {
            let session = session();
            let answer = run(
                &session,
                Actor::operator(OWNER),
                Config::all_enabled(),
                &["kill", filter.word()],
            );
            assert!(answer.success, "{filter:?}");
            assert!(answer.lines.is_empty(), "the count is the host's");
            assert_eq!(answer.effect, Effect::KillEntities { filter }, "{filter:?}");
        }
    }

    #[test]
    fn a_player_who_is_not_an_operator_cannot_sweep_the_level() {
        let session = session();
        let answer = run(
            &session,
            Actor::player(OWNER),
            Config::all_enabled(),
            &["kill", "cow"],
        );
        assert!(!answer.success);
        assert_eq!(text(&answer), ["Must be OP to use this command."]);
        assert_eq!(answer.effect, Effect::None);
    }

    #[test]
    fn every_refusal_has_its_own_namespaced_name() {
        let cases = [
            Refusal::Colony(super::super::Refusal::UnknownColony {
                reference: "9".to_owned(),
            }),
            Refusal::MissingSubcommand,
            Refusal::UnknownSubcommand {
                word: "spawn".to_owned(),
            },
            Refusal::NotOperator,
            Refusal::DisabledInConfig {
                flag: "canPlayerUseKillCitizensCommand",
            },
            Refusal::NotAPlayer,
            Refusal::UnknownCitizen { colony: 7, id: 9 },
            Refusal::CitizenNotLoaded { colony: 7, id: 9 },
            Refusal::NoFacts { colony: 7, id: 9 },
            Refusal::UnknownPlayer {
                name: "Zoe".to_owned(),
            },
            Refusal::PlayerOffline {
                name: "Ada".to_owned(),
            },
            Refusal::NoArrivalPosition { colony: 7 },
        ];
        assert_eq!(cases.len(), 12);
        for case in cases {
            let name = case.name();
            assert!(
                name.starts_with("citizen.command.") || name.starts_with("colony.command."),
                "{name} is not namespaced"
            );
            assert_eq!(
                Answer::refused(&case).effect,
                Effect::None,
                "{case:?} changes nothing"
            );
            assert!(!Answer::refused(&case).success);
        }
    }

    #[test]
    fn a_session_files_a_sheet_under_the_citizen_it_carries() {
        let session = Session::new(Fleet::new(vec![colony()]), "minecraft:overworld")
            .with_sheet(7, target::Sheet::new(1, [0, 0, 0]));
        assert!(session.sheet(7, 1).is_some());
        assert!(session.sheet(7, 2).is_none());
        assert!(session.sheet(8, 1).is_none(), "another colony, no sheet");
        assert_eq!(session.level(), "minecraft:overworld");
    }
}
