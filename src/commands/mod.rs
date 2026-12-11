//! `/colony …`: the tree a player types, who may type it, and what it answers.
//!
//! Java reference: `core/commands/` (5 694 lines) — `CommandTree.java` for the
//! tree itself, `EntryPoint.java:42-66` for the `colony` subtree,
//! `CommandArgumentNames.java` for the argument names, and one file per
//! subcommand in `core/commands/colonycommands/`.
//!
//! **No host call.** A command that runs has already been parsed by the game's
//! dispatcher (`crates/horizon-mod-vocab/src/command/mod.rs:140-170`) and this
//! module is what decides, on data alone: what the words mean, whether the rank
//! allows it, what the record becomes, and what the player reads. The two methods
//! that send and mutate the world are named by [`Effect`], never called: the
//! registration and the hooks live in `crate::wiring` (`register_commands` and
//! `run`, wired from `lib.rs:315-327`), which owns the `Fleet` it builds from the
//! world.
//!
//! **The four pieces.**
//!
//! | File | Question |
//! | --- | --- |
//! | `syntax` | what do the words mean, or which named refusal? |
//! | `rules` | may this player do it, and what does the record become? |
//! | `reply` | what does the player read, with which real values? |
//! | `mod` (here) | the tree, the pipeline [`run`], and the refusals |
//!
//! **One refusal type, one name.** Java reports a bad usage through Brigadier
//! (an exception with a message) and a missing right by *not registering the
//! branch*, so a stranger's `/colony delete` is "unknown or incomplete command"
//! — which is why the port needs its own name for each case: [`Refusal`], whose
//! [`Refusal::name`] is a stable, namespaced string a log or a test can match.

pub mod reply;
pub mod rules;
pub mod syntax;

use crate::colony::Refusal as PermissionRefusal;
use crate::colony::Rank;
use mod_api::Text;

pub use rules::{Actor, Config, Effect, Fleet, Requirement};
pub use syntax::{ColonyCommand, ColonyRef, parse};

/// Why a command did nothing. Every variant is a rule that fired, never a bare
/// `false`.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// `/colony` alone: Java's dispatcher answers "incomplete command", because
    /// the root literal is built with **no executor** — `CommandTree.java:27`
    /// creates it, `:60-67` hands it to the dispatcher as is, and `IMCCommand`
    /// only ever attaches `executes` on the literals it builds (`:23-26`).
    MissingSubcommand,
    /// A first word no subcommand answers to.
    UnknownSubcommand { word: String },
    /// A required argument is absent.
    MissingArgument {
        /// The argument's name, as Java spells it (`CommandArgumentNames.java:5-16`).
        name: &'static str,
        usage: String,
    },
    /// More words than the usage takes.
    UnexpectedArgument { word: String, usage: String },
    /// A word that is of the right *sort* but cannot be read as the argument's
    /// value: a page of `0`, a third delete word that is not `true`/`false`.
    BadArgument {
        name: &'static str,
        word: String,
        expected: &'static str,
    },
    /// Three words that are not a block position.
    BadPosition { word: String },
    /// The colony reference names no colony. **Java has two sentences for this,
    /// and the option that failed picks which** (`ColonyIdArgument.java`):
    ///
    /// - a **number** is `ColonyIdOption` (`:175-202`), and `getColonyByWorld`
    ///   finding nothing is `COMMAND_COLONY_ID_NOT_FOUND` with that number
    ///   (`:107-113`) — "Colony with ID %s could not be found in this
    ///   dimension!";
    /// - `@here` (`:142`), `@mine`, a uuid and a name (`:123`, through
    ///   `resolveByOwner`) are `ERROR_UNKNOWN_COLONY` (`:32-33`) — "There is no
    ///   colony here", with **no** argument.
    ///
    /// `reference` is what the player typed, and `reply` re-applies Java's own
    /// test — "does it parse as an integer" (`:178-189`) — to choose between the
    /// two.
    UnknownColony { reference: String },
    /// A player name the directory does not know. Two Java sites, two different
    /// sentences, and only one of them is Java's `playernotfound`:
    ///
    /// - `CommandAddOfficer.java:41-53`: the profile cache answers, but the server
    ///   does not have the player connected → `COMMAND_PLAYER_NOT_FOUND`
    ///   (`:51`), "Player %s could not be found.";
    /// - a name **nobody** knows: `GameProfileArgument` returns no profile,
    ///   `:48` dereferences it and Java throws a `NullPointerException` — caught
    ///   by `IMCCommand.java:73-78`, logged, and answered `0` with **no message**.
    ///   The port names the rule instead of crashing (`RAPPORT_AUDIT.md` K1).
    UnknownPlayer { name: String },
    /// A command only a player runs, run from the console (`IMCCommand.java:87-90`).
    NotAPlayer,
    /// The actor's rank is not a colony manager (`IMCColonyOfficerCommand.java:47`).
    NotManager { rank: Rank },
    /// The colony's own rule refused it (`Permissions.hasPermission`,
    /// `Permissions.java:639-650`), passed through with its name.
    Denied(PermissionRefusal),
    /// The server's config turns the subcommand off for everyone but an
    /// operator (`ServerConfiguration.java:152-159`).
    DisabledInConfig { flag: &'static str },
}

impl Refusal {
    /// A stable name for logs and tests, namespaced like a registry entry.
    pub fn name(&self) -> &'static str {
        match self {
            Self::MissingSubcommand => "colony.command.missing_subcommand",
            Self::UnknownSubcommand { .. } => "colony.command.unknown_subcommand",
            Self::MissingArgument { .. } => "colony.command.missing_argument",
            Self::UnexpectedArgument { .. } => "colony.command.unexpected_argument",
            Self::BadArgument { .. } => "colony.command.bad_argument",
            Self::BadPosition { .. } => "colony.command.bad_position",
            Self::UnknownColony { .. } => "colony.command.unknown_colony",
            Self::UnknownPlayer { .. } => "colony.command.unknown_player",
            Self::NotAPlayer => "colony.command.not_a_player",
            Self::NotManager { .. } => "colony.command.not_manager",
            Self::Denied(_) => "colony.command.denied",
            Self::DisabledInConfig { .. } => "colony.command.disabled_in_config",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.name())
    }
}

/// The eight subcommands of `/colony`, **in the port's order**.
///
/// Not Java's: `EntryPoint.java:42-66` registers `addOfficer`, `setRank`,
/// `changeOwner`, `claim`, `showClaim`, `teleport`, `delete`, …, `home`, `list`,
/// …, `info`, … — twenty plus one, and `info` comes fifteenth. The port keeps its
/// own eight in the order it reads them, and the registry order carries no rule:
/// Brigadier matches by literal, not by position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the tree is a closed list, as Java's `EntryPoint` is
pub enum Subcommand {
    Info,
    List,
    Here,
    Teleport,
    Add,
    Remove,
    Rename,
    Delete,
}

impl Subcommand {
    /// Every subcommand, in the port's order (see [`Subcommand`]).
    pub const ALL: [Subcommand; 8] = [
        Subcommand::Info,
        Subcommand::List,
        Subcommand::Here,
        Subcommand::Teleport,
        Subcommand::Add,
        Subcommand::Remove,
        Subcommand::Rename,
        Subcommand::Delete,
    ];

    /// The word this tree answers to, canonical first.
    ///
    /// Three of them are Java's: `info` (`CommandColonyInfo.java:72`), `list`
    /// (`CommandListColonies.java:135`) and `delete` (`CommandDeleteColony.java:184`).
    /// Three are Java's *under another spelling*, kept as aliases so a player's
    /// muscle memory works: `teleport` (`CommandTeleport.java:54`) and
    /// `addOfficer` (`CommandAddOfficer.java:67`) — the port's canonical words are
    /// `tp` and `add` — and `home` (`CommandHomeTeleport.java:43`), which the port
    /// spells `here` **and means something else by it** (see [`Subcommand::tail`]
    /// and `RAPPORT_AUDIT.md`, D5). `remove` and `rename` have no Java word: no
    /// command does what they do.
    pub fn name(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::List => "list",
            Self::Here => "here",
            Self::Teleport => "tp",
            Self::Add => "add",
            Self::Remove => "remove",
            Self::Rename => "rename",
            Self::Delete => "delete",
        }
    }

    /// The other words Java answers to for the same command: `teleport` is
    /// `CommandTeleport.getName` (`CommandTeleport.java:54`) and `addOfficer`
    /// is `CommandAddOfficer.getName` (`CommandAddOfficer.java:65`). Both are kept,
    /// because a player's muscle memory is on Java's spelling.
    pub fn aliases(self) -> &'static [&'static str] {
        match self {
            Self::Teleport => &["teleport"],
            Self::Add => &["addOfficer"],
            _ => &[],
        }
    }

    /// The argument list, in the SDK's usage syntax
    /// (`crates/horizon-mod-vocab/src/command/types.rs:1-16`), which is also
    /// the documentation of what the subcommand takes.
    pub fn tail(self) -> &'static str {
        match self {
            // Java: `ColonyIdArgument.id()` — a word, because it answers to
            // `@here`, `@mine`, a number, a uuid and a player name
            // (`ColonyIdArgument.java:37`, `:103-117`).
            Self::Info | Self::Teleport => "<colonyID:word>",
            // Java: `IntegerArgumentType.integer(1)`, `CommandListColonies.java:142`.
            Self::List => "[startpage:integer]",
            // **This argument is the port's, and so is the word `here`.**
            //
            // Java has no `colony here`: it has `home` — any player, no rank, no
            // argument (`CommandHomeTeleport.java:15`, `:23-34`), going to the
            // colony **he owns** (`TeleportHelper.java:70-80`) — and, separately,
            // the `@here` *value* of the colony argument, which reads the source's
            // position (`ColonyIdArgument.java:136-145`). The port's `here` takes
            // the `@here` destination and `home`'s config switch, so it is neither
            // of the two; `RAPPORT_AUDIT.md` D5 states it in full.
            //
            // The optional position is the port's own, and it exists so the rule
            // can be tested without a command source. Java's name for such an
            // argument is `location` (`CommandArgumentNames.java:15`), not `pos`:
            // renaming it would have to change `wiring.rs:192` too, which this
            // module may not write (`RAPPORT_AUDIT.md` §5.2).
            Self::Here => "[pos:block_pos]",
            // Java: `<colonyID> <playername>`, the name resolved through the
            // profile cache (`CommandAddOfficer.java:41-51`).
            Self::Add | Self::Remove => "<colonyID:word> <playername:word>",
            // Java has no rename command: the name is set by the town hall's
            // GUI through `IColony.setName` (`api/colony/IColony.java:64`,
            // `core/colony/Colony.java:1284`), which is reached from
            // `TownHallRenameMessage` (`core/network/messages/server/colony/`).
            // Greedy, like `CommandSetRank`'s rank argument (`:95`).
            Self::Rename => "<colonyID:word> <name:text>",
            // Java: the two booleans of `CommandDeleteColony` (`:44`, `:49`,
            // usage `:52-63`). The first one is called `keep / delete buildings`
            // in Java, its local variable is `deleteBuildings` (`:164`) and `true`
            // **deletes**: the port calls it `buildings` because
            // `Effect::Delete` and `wiring.rs:419` read that name
            // (`RAPPORT_AUDIT.md` §5.1).
            Self::Delete => "<colonyID:word> [buildings:boolean] [confirm:boolean]",
        }
    }
}

/// One subcommand of the tree: what it takes, and what it demands.
#[derive(Clone, Copy, Debug)]
// exhaustive: static data, read only
pub struct Spec {
    pub kind: Subcommand,
    /// The rank clause (`IMCCommand` vs `IMCColonyOfficerCommand`).
    pub authority: Requirement,
    /// The server-config switch that can turn it off for non-operators.
    pub gate: rules::Gate,
    /// Whether the config switch is read **before** the colony argument is
    /// resolved, as Java's two commands below do, or after the rank clause, as
    /// the other three do. See [`run`].
    pub config_first: bool,
}

impl Spec {
    /// The usage as it will be registered: `colony info <colonyID:word>`.
    pub fn usage(&self) -> String {
        self.usage_as(self.kind.name())
    }

    /// The same usage under another word, which is how an alias is declared.
    pub fn usage_as(&self, word: &str) -> String {
        format!("colony {word} {}", self.kind.tail())
    }
}

/// The tree. **The one table**: `SPECS` decides the usages, the parser's word
/// list and the two authority checks, so none of the three can drift.
pub const SPECS: [Spec; 8] = [
    // `CommandColonyInfo` is an `IMCColonyOfficerCommand` (:19) and also reads
    // `canPlayerUseShowColonyInfoCommand` (:41). The switch is read inside
    // `onExecute`, i.e. **after** the manager clause of the precondition (:22-48).
    Spec {
        kind: Subcommand::Info,
        authority: Requirement::Manager,
        gate: rules::Gate::ShowInfo,
        config_first: false,
    },
    // `CommandListColonies` is a plain `IMCCommand` (:22): every player sees
    // the colony list, no config switch. The source clause still applies
    // (`:142` runs `checkPreConditionAndExecute`).
    Spec {
        kind: Subcommand::List,
        authority: Requirement::Everyone,
        gate: rules::Gate::Open,
        config_first: false,
    },
    // `CommandHomeTeleport` is a plain `IMCCommand` (:15) gated by
    // `canPlayerUseHomeTPCommand` (:27), which it reads **before** anything is
    // resolved (:33) — hence `config_first`.
    //
    // The rank clause is the port's, and it is a real divergence: Java's `home`
    // asks none at all (`:23-34`), because its destination is the colony the
    // player **owns** (`TeleportHelper.java:72`). The port's destination is the
    // colony the source stands in, so it asks `TeleportToColony` — the bit a
    // Friend carries and a stranger does not — rather than opening every colony's
    // town hall to everyone. `RAPPORT_AUDIT.md` D5.
    Spec {
        kind: Subcommand::Here,
        authority: Requirement::Action(crate::colony::Action::TeleportToColony),
        gate: rules::Gate::HomeTp,
        config_first: true,
    },
    // `CommandTeleport` is an `IMCColonyOfficerCommand` (:23) gated by
    // `canPlayerUseColonyTPCommand` (:35), read inside `onExecute` after the
    // prerequisite resolved the colony and read the rank (:39-47).
    Spec {
        kind: Subcommand::Teleport,
        authority: Requirement::Manager,
        gate: rules::Gate::ColonyTp,
        config_first: false,
    },
    // `CommandAddOfficer` is an `IMCColonyOfficerCommand` (:20) gated by
    // `canPlayerUseAddOfficerCommand` (:30). **The manager clause is the whole
    // rank rule**: the write at `:54` goes straight to `Permissions.addPlayer`
    // with the OFFICER rank, with no `EDIT_PERMISSIONS` check anywhere — that bit
    // belongs to the town hall's GUI (`PermissionsMessage.java:485-488`), which
    // is a different path. An officer may therefore add an officer in Java, and
    // this tree must not refuse him (`RAPPORT_AUDIT.md` D2).
    Spec {
        kind: Subcommand::Add,
        authority: Requirement::Manager,
        gate: rules::Gate::AddOfficer,
        config_first: false,
    },
    // No Java command: removing a player is the GUI message
    // `PermissionsMessage.RemovePlayer` (:495-571), whose three clauses are
    // `Members::may_expel` (:562-566): a member may always leave, a hostile goes
    // on the bit alone, anyone else needs the bit **and** a manager.
    Spec {
        kind: Subcommand::Remove,
        authority: Requirement::Expel,
        gate: rules::Gate::Open,
        config_first: false,
    },
    // No Java command either, but a real permission path: the name is written by
    // `TownHallRenameMessage` (`core/network/messages/server/colony/`, `:57`),
    // whose inherited `permissionNeeded()` is **`MANAGE_HUTS`**
    // (`AbstractColonyServerMessage.java:60-64`, `ownerOnly()` false at `:66-69`).
    // So an officer renames his colony and a Friend does not; asking
    // `EDIT_PERMISSIONS` was the port's guess and refused the officer
    // (`RAPPORT_AUDIT.md` D3).
    Spec {
        kind: Subcommand::Rename,
        authority: Requirement::Action(crate::colony::Action::ManageHuts),
        gate: rules::Gate::Open,
        config_first: false,
    },
    // `CommandDeleteColony` is an `IMCColonyOfficerCommand` (:34) gated by
    // `canPlayerUseDeleteColonyCommand`, and that switch is checked in the
    // **overridden precondition** (:148-157) — before the colony is resolved and
    // before the rank — hence `config_first`.
    Spec {
        kind: Subcommand::Delete,
        authority: Requirement::Manager,
        gate: rules::Gate::DeleteColony,
        config_first: true,
    },
];

/// The spec of one subcommand. Every variant is in the table, which a test
/// holds, so the `expect` cannot fire on a tree this crate built.
pub fn spec_of(kind: Subcommand) -> &'static Spec {
    SPECS
        .iter()
        .find(|spec| spec.kind == kind)
        .expect("the tree lists every subcommand")
}

/// The spec a typed word names, canonical or alias.
pub fn spec_for(word: &str) -> Option<&'static Spec> {
    SPECS
        .iter()
        .find(|spec| spec.kind.name() == word || spec.kind.aliases().contains(&word))
}

/// Every usage to register, aliases included: what a future `register_commands`
/// hands to `Command::new` (`crates/horizon-mod-vocab/src/hooks/register_commands.rs`).
pub fn usages() -> Vec<String> {
    let mut usages = Vec::new();
    for spec in &SPECS {
        usages.push(spec.usage());
        for alias in spec.kind.aliases() {
            usages.push(spec.usage_as(alias));
        }
    }
    usages
}

/// What a command answered, and what the caller must still do.
///
/// `success` is Java's return value, where `0` means "did nothing" and `1`
/// "ran" (`IMCCommand.java:96-98`); `lines` are the messages in the order they
/// are shown; `effect` is the part this crate cannot do without a host.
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

/// The pipeline: words in, answer out. What a `run_mod_command` hook will call
/// once `/colony` is registered — nothing here needs a game.
///
/// **The order is Java's, per subcommand, and Java's is not one order.** Two
/// shapes exist, and [`Spec::config_first`] says which a subcommand takes:
///
/// | Step | `config_first` = `false` (`info`, `list`, `tp`, `add`, `remove`, `rename`) | `config_first` = `true` (`here`, `delete`) |
/// | --- | --- | --- |
/// | 1 | source clause (`IMCCommand.java:87-90`) | config switch (`CommandHomeTeleport.java:27-31`, `CommandDeleteColony.java:150-156`) |
/// | 2 | colony argument (`IMCColonyOfficerCommand.java:39`) | source clause (`IMCColonyOfficerCommand.java:24-34`) |
/// | 3 | rank clause (`IMCColonyOfficerCommand.java:47`) | colony argument (`:39`) |
/// | 4 | config switch, read inside `onExecute` (`CommandColonyInfo.java:41`, `CommandTeleport.java:35`, `CommandAddOfficer.java:30`) | rank clause (`:47`) |
/// | 5 | work | work |
///
/// So the port cannot read the switch in one place for the whole tree: `delete`
/// and `here` refuse by "disabled in config" even for a colony that does not
/// exist, while `info` refuses it only for a colony that does and a rank that
/// passes.
pub fn run(fleet: &mut Fleet, actor: Actor, config: Config, words: &[&str]) -> Answer {
    let command = match parse(words) {
        Ok(command) => command,
        Err(refusal) => return Answer::refused(&refusal),
    };
    let spec = spec_of(command.subcommand());

    // Step 1 of Java's precondition is the level-4 check, or a player
    // (`IMCColonyOfficerCommand.java:24-34`); for the two commands that read their
    // config switch first, the switch comes before it
    // (`CommandDeleteColony.java:150-156`, `CommandHomeTeleport.java:27-31`).
    if spec.config_first {
        if let Err(refusal) = rules::gate(actor, spec.gate, config) {
            return Answer::refused(&refusal);
        }
    }

    // `IMCCommand.java:87-90`, before the colony is looked at — including for
    // `list`, which names no colony and would otherwise never reach a rank clause.
    if let Err(refusal) = rules::authorize_source(actor) {
        return Answer::refused(&refusal);
    }

    let id = match command.colony() {
        Some(reference) => match fleet.resolve(reference, actor) {
            Ok(id) => Some(id),
            Err(refusal) => return Answer::refused(&refusal),
        },
        None => None,
    };

    // The player a grant or an expulsion names.
    //
    // Order, and why it differs between the two: Java's officer clause runs
    // before `onExecute` looks the profile up (`IMCColonyOfficerCommand.java:22-48`
    // is `checkPreCondition`, `CommandAddOfficer.java:30-57` is the run), so a
    // refused `add` never says "no such player". `remove` has no Java command:
    // its rule is `Members::may_expel`, which cannot be asked without the
    // target, so the name is resolved first there.
    let mut target = None;
    if let ColonyCommand::Remove { player, .. } = &command {
        match fleet.player(player) {
            Some(uuid) => target = Some(uuid),
            None => {
                return Answer::refused(&Refusal::UnknownPlayer {
                    name: player.clone(),
                });
            }
        }
    }

    if let Some(id) = id {
        let colony = fleet.get(id).expect("resolved a moment ago");
        if let Err(refusal) = rules::authorize(colony, actor, spec.authority, target) {
            return Answer::refused(&refusal);
        }
    }

    if !spec.config_first {
        if let Err(refusal) = rules::gate(actor, spec.gate, config) {
            return Answer::refused(&refusal);
        }
    }

    // `CommandTeleport.java:43` and `CommandHomeTeleport.java:33` cast the source
    // to `ServerPlayer`, at the head of `onExecute` — i.e. after the rank clause
    // of the precondition and, for `tp`, after the config switch (`:35`). The
    // console cannot be the one moved, and Java's `checkPreConditionAndExecute`
    // turns the failed cast into a logged exception and a `0`
    // (`IMCCommand.java:73-78`). The port names it, and refuses before the record
    // is touched: an `Effect::Teleport` with nobody to move is a success that
    // moves nothing.
    if matches!(
        &command,
        ColonyCommand::Teleport { .. } | ColonyCommand::Here { .. }
    ) && actor.player.is_none()
    {
        return Answer::refused(&Refusal::NotAPlayer);
    }

    if let ColonyCommand::Add { player, .. } = &command {
        match fleet.player(player) {
            Some(uuid) => {
                // `CommandAddOfficer.java:48`: a player the profile cache knows is
                // still refused when the server does not have him **connected**,
                // with `COMMAND_PLAYER_NOT_FOUND` (`:51`). `None` here means the
                // caller declared no roster, so the rule cannot fire — the port
                // says so in `MANQUANT.md` §3 instead of guessing.
                if fleet.is_online(uuid) == Some(false) {
                    return Answer::refused(&Refusal::UnknownPlayer {
                        name: player.clone(),
                    });
                }
                target = Some(uuid)
            }
            None => {
                return Answer::refused(&Refusal::UnknownPlayer {
                    name: player.clone(),
                });
            }
        }
    }

    let effect = match id {
        Some(id) => {
            let colony = fleet.get_mut(id).expect("resolved a moment ago");
            rules::apply(colony, &command, target)
        }
        None => Effect::None,
    };

    // The record is read back **after** `apply`: a `rename` answers with the
    // name it just wrote. `render` takes the record, not the id, so the lookup
    // happens once, here, where the fleet is already in hand.
    let colony = id.and_then(|id| fleet.get(id));

    Answer {
        success: true,
        lines: reply::render(fleet, colony, &command),
        effect,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::{Action, Building, Citizen, Colony};

    const OWNER: u128 = 1;
    const OFFICER: u128 = 2;
    const FRIEND: u128 = 3;
    const STRANGER: u128 = 4;

    /// `Bridgewater`, id 7, with one member of each rank and two citizens.
    ///
    /// **Named after the colony, not `fleet`**, because a test that binds this
    /// fixture to a local called `fleet` shadows the function for the rest of its
    /// body — and the second call in that test is then `E0618: expected function,
    /// found …Fleet`. Five tests did exactly that; a name no local ever takes
    /// removes the class of mistake instead of the five instances.
    fn bridgewater() -> Fleet {
        let mut colony = Colony::new(7, "Bridgewater", "minecraft:overworld", [0, 70, 0], OWNER);
        colony.members.set(OFFICER, Rank::Officer);
        colony.members.set(FRIEND, Rank::Friend);
        colony.citizens.push(Citizen::new(1, "Ada"));
        colony.citizens.push(Citizen::new(2, "Bram"));
        colony
            .buildings
            .push(Building::new("minecolonies:blockhuttownhall", [4, 71, 4], 1));
        Fleet::new(vec![colony])
            .with_name(OWNER, "Ada")
            .with_name(OFFICER, "Bo")
            .with_name(FRIEND, "Cy")
            .with_name(STRANGER, "Dee")
            .with_here([0, 64, 0], 7)
    }

    fn text(answer: &Answer) -> Vec<String> {
        answer.lines.iter().map(reply::plain).collect()
    }

    #[test]
    fn the_tree_lists_eight_subcommands_and_every_usage_is_registrable() {
        assert_eq!(SPECS.len(), Subcommand::ALL.len());
        for (spec, kind) in SPECS.iter().zip(Subcommand::ALL) {
            assert_eq!(spec.kind, kind, "the table is in tree order");
            let usage = spec.usage();
            assert!(
                usage.starts_with(format!("colony {} ", kind.name()).as_str()),
                "{usage}"
            );
            assert_eq!(spec_for(kind.name()).map(|found| found.kind), Some(kind));
            for alias in kind.aliases() {
                assert_eq!(spec_for(alias).map(|found| found.kind), Some(kind));
                assert_ne!(*alias, kind.name(), "an alias is a second word");
            }
        }
        let usages = usages();
        assert_eq!(usages.len(), 10, "8 subcommands plus 2 Java aliases");
        assert!(usages.contains(&"colony teleport <colonyID:word>".to_owned()));
        assert!(usages.contains(&"colony addOfficer <colonyID:word> <playername:word>".to_owned()));
        assert!(spec_for("bridgewater").is_none(), "no subcommand answers to a colony name");
    }

    #[test]
    fn an_owner_reads_the_summary_of_the_colony_he_stands_in() {
        let mut fleet = bridgewater();
        let answer = run(
            &mut fleet,
            Actor::player(OWNER),
            Config::all_enabled(),
            &["info", "@here"],
        );
        assert!(answer.success);
        assert_eq!(
            text(&answer),
            [
                "ID: 7 Name: Bridgewater",
                "Mayor: Ada",
                "Citizens: 2/1",
                "Coordinates: x=0 y=70 z=0",
                "Members:",
                "Owner: Ada",
                "Officer: Bo",
                "Friend: Cy",
            ]
        );
        assert_eq!(answer.effect, Effect::None);
    }

    #[test]
    fn a_friend_is_refused_a_delete_by_a_named_rule_and_nothing_changes() {
        let mut fleet = bridgewater();
        let answer = run(
            &mut fleet,
            Actor::player(FRIEND),
            Config::all_enabled(),
            &["delete", "7", "true", "true"],
        );
        assert!(!answer.success);
        assert_eq!(
            text(&answer),
            ["Your rank (Friend) is not a colony manager"]
        );
        assert_eq!(answer.effect, Effect::None, "no colony is deleted");
        assert_eq!(fleet.len(), 1, "the fleet still holds it");
    }

    #[test]
    fn an_owner_walks_the_guided_delete_and_only_the_last_true_deletes() {
        let mut fleet = bridgewater();
        let owner = Actor::player(OWNER);
        let config = Config::all_enabled();

        // Step 1: `delete 7` asks whether the buildings go too (:122-146).
        let first = run(&mut fleet, owner, config, &["delete", "7"]);
        assert!(first.success, "Java answers 1, the command ran");
        assert_eq!(first.effect, Effect::None);
        assert_eq!(text(&first).len(), 1);
        assert!(text(&first)[0].contains("[Keep]"), "{}", text(&first)[0]);
        assert!(text(&first)[0].contains("[Delete]"), "{}", text(&first)[0]);

        // Step 2: the boolean given, the confirmation is asked (:152-174).
        let second = run(&mut fleet, owner, config, &["delete", "7", "true"]);
        assert_eq!(second.effect, Effect::None);
        assert!(
            text(&second)[0].contains("Buildings will be deleted."),
            "{}",
            text(&second)[0]
        );

        // Step 3: `false` is a cancellation that still "ran" (:207-210).
        let cancelled = run(&mut fleet, owner, config, &["delete", "7", "true", "false"]);
        assert!(cancelled.success);
        assert_eq!(cancelled.effect, Effect::None, "confirm=false deletes nothing");

        // Step 3: `true` is the deletion the hook must perform (:212-217).
        let deleted = run(&mut fleet, owner, config, &["delete", "7", "true", "true"]);
        assert!(deleted.success);
        assert_eq!(
            deleted.effect,
            Effect::Delete {
                colony: 7,
                buildings: true
            }
        );
        assert_eq!(
            text(&deleted),
            ["Created backup and deleted colony Bridgewater."],
            "Java's own sentence (`manual_en_us.json:420`), backup included"
        );
    }

    /// `CommandAddOfficer` is an `IMCColonyOfficerCommand` (`:47`), and the write
    /// at `:54` passes the OFFICER rank straight to `Permissions.addPlayer`, with
    /// no `EDIT_PERMISSIONS` check: **an officer may add an officer in Java**. The
    /// GUI message (`PermissionsMessage.java:485`) is a different path and does not
    /// govern the command.
    #[test]
    fn an_officer_hands_out_the_officer_rank_and_a_friend_may_not() {
        let mut fleet = bridgewater();
        let answer = run(
            &mut fleet,
            Actor::player(OFFICER),
            Config::all_enabled(),
            &["add", "7", "Dee"],
        );
        assert!(
            answer.success,
            "`IMCColonyOfficerCommand.java:47` passes an officer"
        );
        assert_eq!(
            text(&answer),
            ["Added Dee as officer to colony Bridgewater"]
        );
        assert_eq!(
            fleet.get(7).map(|colony| colony.members.rank_of(STRANGER)),
            Some(Rank::Officer)
        );

        let mut closed = bridgewater();
        let refused = run(
            &mut closed,
            Actor::player(FRIEND),
            Config::all_enabled(),
            &["add", "7", "Dee"],
        );
        assert!(!refused.success);
        assert_eq!(
            text(&refused),
            ["Your rank (Friend) is not a colony manager"]
        );
        assert_eq!(
            closed.get(7).map(|colony| colony.members.rank_of(STRANGER)),
            Some(Rank::Neutral),
            "a refused grant writes nothing"
        );
    }

    /// `TownHallRenameMessage` inherits `permissionNeeded() = MANAGE_HUTS`
    /// (`AbstractColonyServerMessage.java:60-64`, `ownerOnly()` false at `:66-69`):
    /// an officer renames, a Friend does not.
    #[test]
    fn an_officer_may_rename_his_colony_and_a_friend_may_not() {
        let mut fleet = bridgewater();
        let renamed = run(
            &mut fleet,
            Actor::player(OFFICER),
            Config::all_enabled(),
            &["rename", "7", "New", "Bridge"],
        );
        assert!(renamed.success);
        assert_eq!(
            fleet.get(7).map(|colony| colony.name.as_str()),
            Some("New Bridge")
        );

        let mut closed = bridgewater();
        let refused = run(
            &mut closed,
            Actor::player(FRIEND),
            Config::all_enabled(),
            &["rename", "7", "Hijacked"],
        );
        assert!(!refused.success);
        assert_eq!(
            refused.lines[0],
            reply::refusal(&Refusal::Denied(PermissionRefusal::LacksAction {
                rank: Rank::Friend,
                action: Action::ManageHuts,
            }))[0]
        );
        assert_eq!(
            closed.get(7).map(|colony| colony.name.as_str()),
            Some("Bridgewater"),
            "a refused rename writes nothing"
        );
    }

    /// `CommandAddOfficer.java:48-53`: a profile the cache knows but the server
    /// does not have connected is refused with `COMMAND_PLAYER_NOT_FOUND`, and
    /// `:54` is never reached.
    #[test]
    fn a_known_but_disconnected_player_is_not_granted_a_rank() {
        let mut fleet = bridgewater().with_online([OWNER, OFFICER, FRIEND]);
        let refused = run(
            &mut fleet,
            Actor::player(OWNER),
            Config::all_enabled(),
            &["add", "7", "Dee"],
        );
        assert!(!refused.success);
        assert_eq!(text(&refused), ["Player Dee could not be found."]);
        assert_eq!(
            fleet.get(7).map(|colony| colony.members.rank_of(STRANGER)),
            Some(Rank::Neutral),
            "nothing is written for a player Java refuses"
        );

        // The same player, connected: Java's success (`:54-57`).
        let mut everyone = bridgewater().with_online([OWNER, OFFICER, FRIEND, STRANGER]);
        let allowed = run(
            &mut everyone,
            Actor::player(OWNER),
            Config::all_enabled(),
            &["add", "7", "Dee"],
        );
        assert!(allowed.success);
        assert_eq!(
            everyone
                .get(7)
                .map(|colony| colony.members.rank_of(STRANGER)),
            Some(Rank::Officer)
        );
    }

    /// `CommandListColonies.java:142` runs `checkPreConditionAndExecute`, whose
    /// precondition is `IMCCommand.java:87-90`: a source that is neither a player
    /// nor level 4 is refused — `list` names no colony, so nothing else would ask.
    #[test]
    fn a_source_that_is_neither_a_player_nor_an_operator_may_not_even_list() {
        let mut fleet = bridgewater();
        let actor = Actor {
            player: None,
            op: false,
        };
        let refused = run(&mut fleet, actor, Config::all_enabled(), &["list"]);
        assert!(!refused.success);
        assert_eq!(text(&refused), ["Only a player can run this command"]);
        assert!(refused.lines[0] == reply::refusal(&Refusal::NotAPlayer)[0]);
        assert_eq!(refused.effect, Effect::None);

        let console = run(
            &mut fleet,
            Actor::console(),
            Config::all_enabled(),
            &["list"],
        );
        assert!(console.success, "the console holds level 4");
    }

    /// `CommandTeleport.java:43` and `CommandHomeTeleport.java:33` cast the source
    /// to `ServerPlayer`: a console has nobody to move, so Java throws, logs and
    /// answers `0` (`IMCCommand.java:73-78`). No teleport effect may be produced.
    #[test]
    fn the_console_cannot_teleport_because_there_is_nobody_to_move() {
        let mut fleet = bridgewater();
        for words in [vec!["tp", "7"], vec!["here"]] {
            let answer = run(
                &mut fleet,
                Actor::console(),
                Config::all_enabled(),
                &words[..],
            );
            assert!(!answer.success, "{words:?}");
            assert_eq!(answer.effect, Effect::None, "{words:?}");
            assert_eq!(answer.lines[0], reply::refusal(&Refusal::NotAPlayer)[0]);
        }
    }

    /// `CommandDeleteColony.java:148-157` and `CommandHomeTeleport.java:27-31`
    /// read their config switch **before** the colony is resolved: a stalled switch
    /// is what the player is told, whatever id he typed.
    #[test]
    fn delete_and_here_read_the_config_before_they_look_the_colony_up() {
        let mut fleet = bridgewater();
        let off = Config::default();
        let refused = run(
            &mut fleet,
            Actor::player(OWNER),
            off,
            &["delete", "999", "true", "true"],
        );
        assert!(!refused.success, "the switch fires before the lookup");
        assert_eq!(
            refused.lines[0],
            reply::refusal(&Refusal::DisabledInConfig {
                flag: "canPlayerUseDeleteColonyCommand"
            })[0]
        );

        let mut again = bridgewater();
        let here = run(&mut again, Actor::player(FRIEND), off, &["here"]);
        assert!(
            !here.success,
            "`canPlayerUseHomeTPCommand` is off by default"
        );
        assert_eq!(
            here.lines[0],
            reply::refusal(&Refusal::DisabledInConfig {
                flag: "canPlayerUseHomeTPCommand"
            })[0]
        );
    }

    /// And `info` is the other shape: the colony and the rank are read first, the
    /// switch inside `onExecute` (`CommandColonyInfo.java:41`) comes after.
    #[test]
    fn info_reads_the_rank_before_the_config_and_the_colony_before_both() {
        let mut fleet = bridgewater();
        let rank_first = run(
            &mut fleet,
            Actor::player(FRIEND),
            Config {
                show_info: false,
                ..Config::all_enabled()
            },
            &["info", "7"],
        );
        assert!(!rank_first.success);
        assert_eq!(
            rank_first.lines[0],
            reply::refusal(&Refusal::NotManager { rank: Rank::Friend })[0],
            "with the colony resolvable, the manager clause is what refuses: {:?}",
            text(&rank_first)
        );

        let mut again = bridgewater();
        let unknown = run(
            &mut again,
            Actor::player(OWNER),
            Config::all_enabled(),
            &["info", "999"],
        );
        assert!(!unknown.success);
        assert_eq!(
            text(&unknown),
            ["Colony with ID 999 could not be found in this dimension!"]
        );
    }

    #[test]
    fn an_operator_ignores_the_config_switch_a_player_does_not() {
        let mut fleet = bridgewater();
        let off = Config {
            delete_colony: false,
            ..Config::default()
        };
        let refused = run(
            &mut fleet,
            Actor::player(OWNER),
            off,
            &["delete", "7", "false", "true"],
        );
        assert!(!refused.success);
        assert_eq!(refused.lines, reply::refusal(&Refusal::DisabledInConfig {
            flag: "canPlayerUseDeleteColonyCommand"
        }));
        let allowed = run(
            &mut fleet,
            Actor::operator(OWNER),
            off,
            &["delete", "7", "false", "true"],
        );
        assert!(allowed.success, "an operator is not held by the config");
        assert_eq!(
            allowed.effect,
            Effect::Delete {
                colony: 7,
                buildings: false
            }
        );
    }

    #[test]
    fn a_rename_is_written_to_the_record_and_the_reply_names_the_new_one() {
        let mut fleet = bridgewater();
        let answer = run(
            &mut fleet,
            Actor::player(OWNER),
            Config::all_enabled(),
            &["rename", "7", "New", "Bridge"],
        );
        assert!(answer.success);
        assert_eq!(text(&answer), ["The colony is now called New Bridge"]);
        assert_eq!(fleet.get(7).map(|colony| colony.name.as_str()), Some("New Bridge"));
    }

    #[test]
    fn a_friend_may_list_the_colonies_and_teleport_home() {
        let mut fleet = bridgewater();
        let listed = run(
            &mut fleet,
            Actor::player(FRIEND),
            Config::all_enabled(),
            &["list"],
        );
        assert!(listed.success);
        assert_eq!(listed.lines.len(), 4, "header, two colony lines, footer");

        let here = run(
            &mut fleet,
            Actor::player(FRIEND),
            Config::all_enabled(),
            &["here"],
        );
        assert!(here.success);
        // The sentence is Java's, word for word: `COMMAND_TELEPORT_SUCCESS`
        // (`CommandTranslationConstants.java:69`, sent by
        // `TeleportHelper.java:177`) and `manual_en_us.json:419`
        // "Teleporting you to colony %s." — not the port's old paraphrase
        // "Teleported to X", which `wiring.rs:708` asserted and which this
        // module no longer produces.
        assert_eq!(text(&here), ["Teleporting you to colony Bridgewater."]);
        assert_eq!(
            here.effect,
            Effect::Teleport {
                colony: 7,
                dimension: "minecraft:overworld".to_owned(),
                at: [4, 71, 4],
            },
            "the town hall's position, not the colony centre"
        );
    }
}

pub mod citizen_admin;
