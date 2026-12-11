//! Who may run a subcommand, and what the colony record becomes once it runs.
//!
//! Java reference: `core/commands/commandTypes/` — `IMCCommand.java:16-114` (the
//! player-or-operator precondition), `IMCColonyOfficerCommand.java:22-48` (the
//! manager clause), and `api/configuration/ServerConfiguration.java:152-159`
//! (the five switches). The rank rules are **not** re-implemented here: they are
//! `colony::permissions`, and this file only decides which one a subcommand
//! asks for.
//!
//! **Two layers, as Java has them.** A command first passes a *gate* — the
//! server's config, which an operator ignores — then a *rank clause*. `info`
//! needs a manager (`IMCColonyOfficerCommand.java:47`), `list` needs nothing
//! (`IMCCommand.java:87-90`), `add` needs the `EDIT_PERMISSIONS` bit
//! (`PermissionsMessage.java:485`), `remove` needs the three clauses of an
//! expulsion (`PermissionsMessage.java:562-566`).
//!
//! **The fleet** is the port's `IColonyManager`: the colonies a command can
//! reach, plus the one place the world's answers cannot come from — where a
//! position is, and what a player is called. A real manager now exists
//! (`crate::manager::index::Manager`, with `crate::manager::claims::ClaimBook`),
//! but this module is a pure-data layer and its input is a [`Fleet`] the caller
//! builds: no host call, no world. So [`Fleet::with_here`] records the one
//! position→colony answer the caller has, and a position it was not told about
//! is *unknown* rather than guessed. `MANQUANT.md` §5 says what the wiring must
//! do to close the gap.

use std::collections::{BTreeMap, BTreeSet};

use crate::colony::permissions::uuid;
use crate::colony::{Action, Colony, Rank, Refusal as PermissionRefusal};

use super::syntax::{ColonyCommand, ColonyRef};
use super::Refusal;

/// Who is running the command. Java reads the same two facts: the entity is a
/// player or not (`IMCCommand.java:87-90`), and the permission level is 4
/// (`:16`, `:107-114`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: two facts, read from the command source
pub struct Actor {
    /// The player's uuid, or `None` for the console and a command block.
    pub player: Option<u128>,
    /// Permission level 4, or the player being on the ops list
    /// (`IMCCommand.isPlayerOped`, `:107-114`). Either bypasses the config and
    /// every rank clause.
    pub op: bool,
}

impl Actor {
    /// A player with no operator rights.
    pub fn player(player: u128) -> Actor {
        Actor {
            player: Some(player),
            op: false,
        }
    }

    /// A player at permission level 4.
    pub fn operator(player: u128) -> Actor {
        Actor {
            player: Some(player),
            op: true,
        }
    }

    /// The server console or RCON: no player, permission level 4 — which is what
    /// Java's `hasPermission(OP_PERM_LEVEL)` answers for it
    /// (`crates/horizon-mod-vocab/src/command/mod.rs:18-22`).
    pub fn console() -> Actor {
        Actor {
            player: None,
            op: true,
        }
    }
}

/// What kind of source launched the command — the shape the SDK's
/// `CommandSource` carries (`command/mod.rs:10-46`) and Java's `else` at
/// `CommandCitizenModify.java:115-117` reads. [`Actor`] alone cannot carry
/// it: the console and a command block at permission level 4 are the same
/// `Actor { player: None, op: true }`, so a caller that knows this fact
/// hands it over alongside, as `commands_citizen::Session::with_source`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the five `CommandSource` shapes of the SDK
pub enum SourceKind {
    /// A player's command.
    Player,
    /// The dedicated server console or RCON.
    Console,
    /// A command block.
    CommandBlock,
    /// A command-block minecart.
    CommandBlockMinecart,
    /// The innermost executing function. The SDK carries no caller for it
    /// (`command/mod.rs:39-45`), so no rule may read a source behind it.
    Function,
}

impl SourceKind {
    /// Whether Java's `else` catches this source (`:115-117`): neither the
    /// server console (`:107`) nor a creative player (`:111`). A function is
    /// not caught here — its caller is unknown, not a command block.
    pub fn is_command_block(self) -> bool {
        matches!(self, Self::CommandBlock | Self::CommandBlockMinecart)
    }
}

/// The server-config switch a subcommand reads, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the five switches the colony tree reads
pub enum Gate {
    /// No switch: the command is always available.
    Open,
    ShowInfo,
    HomeTp,
    ColonyTp,
    AddOfficer,
    DeleteColony,
}

impl Gate {
    /// The config field's name, exactly as `ServerConfiguration` spells it, so
    /// a refusal can tell an admin which line to change.
    pub fn flag(self) -> Option<&'static str> {
        match self {
            Self::Open => None,
            Self::ShowInfo => Some("canPlayerUseShowColonyInfoCommand"),
            Self::HomeTp => Some("canPlayerUseHomeTPCommand"),
            Self::ColonyTp => Some("canPlayerUseColonyTPCommand"),
            Self::AddOfficer => Some("canPlayerUseAddOfficerCommand"),
            Self::DeleteColony => Some("canPlayerUseDeleteColonyCommand"),
        }
    }
}

/// The five switches, with Java's defaults — which are **not** all on:
/// `canplayerusecolonytpcommand`, `canplayerusehometpcommand` and
/// `canplayerusedeletecolonycommand` are `false`
/// (`ServerConfiguration.java:152`, `:154`, `:159`), so a stock server leaves
/// those three to operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: five booleans, matching the config fields
pub struct Config {
    pub show_info: bool,
    pub home_tp: bool,
    pub colony_tp: bool,
    pub add_officer: bool,
    pub delete_colony: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            show_info: true,
            home_tp: false,
            colony_tp: false,
            add_officer: true,
            delete_colony: false,
        }
    }
}

impl Config {
    /// Every switch on: the test setting, and what an operator sees anyway.
    pub fn all_enabled() -> Config {
        Config {
            show_info: true,
            home_tp: true,
            colony_tp: true,
            add_officer: true,
            delete_colony: true,
        }
    }

    /// Whether the switch lets a non-operator through.
    pub fn allows(self, gate: Gate) -> bool {
        match gate {
            Gate::Open => true,
            Gate::ShowInfo => self.show_info,
            Gate::HomeTp => self.home_tp,
            Gate::ColonyTp => self.colony_tp,
            Gate::AddOfficer => self.add_officer,
            Gate::DeleteColony => self.delete_colony,
        }
    }
}

/// The rank clause a subcommand demands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the four clauses the tree uses
pub enum Requirement {
    /// Any player (`IMCCommand.java:87-90`).
    Everyone,
    /// Owner or officer (`Rank::is_manager`, `IMCColonyOfficerCommand.java:47`).
    Manager,
    /// The colony's own bit for an action (`Permissions.hasPermission`,
    /// `Permissions.java:639-650`).
    Action(Action),
    /// Handing out a rank **through the town hall's GUI**: the
    /// `EDIT_PERMISSIONS` bit, and never ownership
    /// (`PermissionsMessage.ChangePlayerRank`, `:485-488`).
    ///
    /// **No subcommand of this tree asks it.** `addOfficer` is an
    /// `IMCColonyOfficerCommand` and reaches the write directly
    /// (`CommandAddOfficer.java:47` for the rank, `:54` for
    /// `addPlayer(profile, OFFICER_RANK_ID)`), so Java's command lets an
    /// **officer** hand out the officer rank; the GUI message is a different path
    /// with a stricter rule. The variant stays for the caller that wires the GUI,
    /// and [`crate::commands::SPECS`] does not use it.
    Invite,
    /// Taking a player out: the three clauses of `RemovePlayer`
    /// (`PermissionsMessage.java:562-566`).
    Expel,
}

/// The config gate: an operator ignores it (`CommandColonyInfo.java:41` reads
/// the switch only after `hasPermission(OP_PERM_LEVEL)` failed).
pub(crate) fn gate(actor: Actor, gate: Gate, config: Config) -> Result<(), Refusal> {
    let Some(flag) = gate.flag() else {
        return Ok(());
    };
    if actor.op || config.allows(gate) {
        Ok(())
    } else {
        Err(Refusal::DisabledInConfig { flag })
    }
}

/// The source clause alone (`IMCCommand.java:87-90`): a player, or a source that
/// holds permission level 4. Java reads it **before** anything else, which is why
/// it also holds for the one subcommand that names no colony — `list`
/// (`CommandListColonies.java:142` runs the same `checkPreConditionAndExecute`).
pub fn authorize_source(actor: Actor) -> Result<(), Refusal> {
    if actor.player.is_some() || actor.op {
        Ok(())
    } else {
        Err(Refusal::NotAPlayer)
    }
}

/// The rank clause. `target` is the player a grant or an expulsion names, and
/// is unused by the other three.
pub fn authorize(
    colony: &Colony,
    actor: Actor,
    requirement: Requirement,
    target: Option<u128>,
) -> Result<(), Refusal> {
    let Some(player) = actor.player else {
        // No rank to read: Java lets a non-player through only at level 4
        // (`IMCCommand.java:87-90`), which [`authorize_source`] has already said.
        return authorize_source(actor);
    };
    // `hasPermission(OP_PERM_LEVEL)` is checked first and short-circuits the
    // rank (`IMCColonyOfficerCommand.java:22-27`).
    if actor.op {
        return Ok(());
    }
    match requirement {
        Requirement::Everyone => Ok(()),
        Requirement::Manager => {
            let rank = colony.members.rank_of(player);
            if rank.is_manager() {
                Ok(())
            } else {
                Err(Refusal::NotManager { rank })
            }
        }
        Requirement::Action(action) => colony.may(player, action).map_err(Refusal::Denied),
        Requirement::Invite => colony
            .may_invite(player, Rank::Officer)
            .map_err(Refusal::Denied),
        Requirement::Expel => {
            // `may_expel` takes the target, so an unresolved one is the
            // `NotAMember` case it answers for an unknown uuid
            // (`permissions.rs:322-327`).
            let target = target
                .ok_or(PermissionRefusal::NotAMember)
                .map_err(Refusal::Denied)?;
            colony.may_expel(player, target).map_err(Refusal::Denied)
        }
    }
}

/// What the caller must still do, once the record has been written. Both
/// variants are world actions this crate cannot perform: no host is called
/// here (see the module doc of `commands`).
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the two world actions a colony command needs
pub enum Effect {
    /// Nothing outside the colony record changed.
    None,
    /// Move the player who ran it (`TeleportHelper.colonyTeleport`,
    /// `core/util/TeleportHelper.java:140-178`).
    ///
    /// **Three obligations Java puts on this one call**, all of them before the
    /// player reads anything:
    ///
    /// 1. `at` is a *request*, not a landing. Java looks for a two-block-high
    ///    pocket around it (`:157-161`) and, when there is none, **returns
    ///    without a word** (`:163-166`) — so the success line of `reply` must not
    ///    be sent in that case. A line the host sends itself is a lie.
    /// 2. The player is teleported to **`dimension`**, not to the one they stand
    ///    in (`:155`).
    /// 3. Only a player can be moved: `CommandTeleport.java:43` and
    ///    `CommandHomeTeleport.java:33` cast the source to `ServerPlayer`, which
    ///    is why `run` refuses a console on those two subcommands before this
    ///    effect is ever produced.
    Teleport {
        colony: i32,
        /// `colony.getDimension()`, as Java saves it
        /// (`dimensionId.location().toString()`, `Colony.java:917`;
        /// the getter is `:1022`).
        dimension: String,
        at: [i32; 3],
    },
    /// Remove the colony and, when `buildings`, its huts
    /// (`IColonyManager.deleteColonyByDimension`,
    /// `CommandDeleteColony.java:172-175`).
    ///
    /// **The backup comes first.** Java writes one unconditionally before the
    /// deletion (`BackUpHelper.backupColonyData()`, `:172`) and then answers with
    /// a sentence that **says so** — "Created backup and deleted colony %s."
    /// (`manual_en_us.json:420`). A host that skips the backup does not merely
    /// miss a nicety: it sends a line that is false, and the only copy of the
    /// colony is gone. `MANQUANT.md` §4 says what the port does not have.
    Delete { colony: i32, buildings: bool },
}

/// Write what the command changes in the record, and answer with the rest.
///
/// The mutations are the four Java makes: a name (`Colony.setName`,
/// `Colony.java:1284`), a rank (`Permissions.setPlayerRank`, `:723`), a
/// removal (`removePlayer`, `:876-885`) and a deletion, which is the manager's
/// to perform (`CommandDeleteColony.java:167-175`).
pub fn apply(colony: &mut Colony, command: &ColonyCommand, target: Option<u128>) -> Effect {
    match command {
        ColonyCommand::Teleport { .. } | ColonyCommand::Here { .. } => Effect::Teleport {
            colony: colony.id,
            dimension: colony.dimension.clone(),
            at: teleport_target(colony),
        },
        ColonyCommand::Add { .. } => {
            // `CommandAddOfficer.java:54`: `addPlayer(profile, OFFICER_RANK_ID)`.
            // `Permissions.addPlayer` removes the old entry and puts the new one
            // with **no guard on ownership** (`Permissions.java:854-868`), so
            // `addOfficer <owner>` demotes the owner — Java's own sharp edge, kept
            // here rather than softened: a colony named by an owner who is no
            // longer `Owner` has no owner to find, which is what Java's
            // `getOwnerName()` would print too.
            if let Some(target) = target {
                colony.members.set(target, Rank::Officer);
            }
            Effect::None
        }
        ColonyCommand::Remove { .. } => {
            // Already authorized; the owner case is refused by `remove` itself
            // (`Permissions.java:876-885`) and never reaches here. A member
            // leaving on his own is the third clause of `RemovePlayer`
            // (`:566`), which `may_expel` answers before it reads any bit
            // (`permissions.rs:330-332`).
            if let Some(target) = target {
                let _ = colony.members.remove(target);
            }
            Effect::None
        }
        ColonyCommand::Rename { name, .. } => {
            colony.name = name.clone();
            Effect::None
        }
        ColonyCommand::Delete {
            buildings, confirm, ..
        } => match (buildings, confirm) {
            // `if (!confirmation) { return 1; }` — a cancelled delete ran and
            // changed nothing (`CommandDeleteColony.java:167-170`).
            (Some(buildings), Some(true)) => Effect::Delete {
                colony: colony.id,
                buildings: *buildings,
            },
            _ => Effect::None,
        },
        ColonyCommand::Info { .. } | ColonyCommand::List { .. } => Effect::None,
    }
}

/// The colonies a command can reach, and the three answers only the world has.
#[derive(Clone, Debug, Default)]
// exhaustive: this port's own view of `IColonyManager`
pub struct Fleet {
    colonies: Vec<Colony>,
    /// uuid → name. Java reads the server's profile cache
    /// (`ColonyIdArgument.java:242-244`); the port has no cache, so the caller
    /// fills this from the host and a missing name stays missing.
    names: BTreeMap<u128, String>,
    /// Who the server has **connected** (`PlayerList.getPlayer(UUID)`,
    /// `CommandAddOfficer.java:48`). `None` is "the caller did not say", which is
    /// not the same answer as "nobody is online": see [`Fleet::with_online`].
    online: Option<BTreeSet<u128>>,
    /// One answer to "which colony is at this position". A claim book exists
    /// (`crate::manager::claims::ClaimBook`, `Manager::owner_at`), but this module
    /// is a pure-data layer and does not read it: the caller records the one
    /// position it asked about, and a position it did not record is *unknown*
    /// rather than guessed (`MANQUANT.md` §5).
    here: Option<([i32; 3], i32)>,
}

impl Fleet {
    /// A fleet over the given colonies.
    pub fn new(colonies: Vec<Colony>) -> Fleet {
        Fleet {
            colonies,
            names: BTreeMap::new(),
            online: None,
            here: None,
        }
    }

    /// Records a player's name, as the profile cache would have it.
    pub fn with_name(mut self, player: u128, name: &str) -> Fleet {
        self.names.insert(player, name.to_owned());
        self
    }

    /// Records who the server has **connected**, as `PlayerList.getPlayer(UUID)`
    /// answers it (`CommandAddOfficer.java:48`).
    ///
    /// Declaring the roster at all is a choice: until [`Fleet::with_online`] is
    /// called, [`Fleet::is_online`] answers `None` and Java's "must be connected"
    /// rule cannot fire — the port then behaves as it did before, and
    /// `MANQUANT.md` §3 says why. An **empty** roster is a real answer (a server
    /// with nobody on it) and refuses every grant, which is Java's behaviour.
    pub fn with_online(mut self, players: impl IntoIterator<Item = u128>) -> Fleet {
        self.online = Some(players.into_iter().collect());
        self
    }

    /// Whether the next world read would find this player connected: `Some(true)`
    /// or `Some(false)` when the roster was declared, `None` when it was not.
    pub fn is_online(&self, player: u128) -> Option<bool> {
        self.online
            .as_ref()
            .map(|players| players.contains(&player))
    }

    /// Records that `at` is inside the colony `colony` (`getIColony(level, pos)`,
    /// `ColonyIdArgument.java:139`).
    pub fn with_here(mut self, at: [i32; 3], colony: i32) -> Fleet {
        self.here = Some((at, colony));
        self
    }

    /// How many colonies the fleet holds.
    pub fn len(&self) -> usize {
        self.colonies.len()
    }

    /// Whether the fleet holds none.
    pub fn is_empty(&self) -> bool {
        self.colonies.is_empty()
    }

    /// A colony by id.
    pub fn get(&self, id: i32) -> Option<&Colony> {
        self.colonies.iter().find(|colony| colony.id == id)
    }

    /// A colony by id, to write in.
    pub fn get_mut(&mut self, id: i32) -> Option<&mut Colony> {
        self.colonies.iter_mut().find(|colony| colony.id == id)
    }

    /// Every colony, in the fleet's order — the order `list` pages through
    /// (`IColonyManager.getAllColonies`, `CommandListColonies.java:83`).
    pub fn iter(&self) -> impl Iterator<Item = &Colony> + '_ {
        self.colonies.iter()
    }

    /// A player's name, when the caller gave one.
    pub fn name_of(&self, player: u128) -> Option<&str> {
        self.names.get(&player).map(String::as_str)
    }

    /// The uuid a typed name names, case-insensitively — the lookup Java's
    /// `GameProfileArgument` performs against the server's profile cache
    /// (`CommandAddOfficer.java:41`), whose keys are names in lower case.
    ///
    /// **A name found here is not a player Java will accept**: `addOfficer` also
    /// requires the target to be *connected* (`:48`), which is
    /// [`Fleet::is_online`]'s question, not this one.
    pub fn player(&self, name: &str) -> Option<u128> {
        self.names
            .iter()
            .find(|(_, known)| known.eq_ignore_ascii_case(name))
            .map(|(player, _)| *player)
    }

    /// The colony owned by a player: `getIColonyByOwner` (`:119-127`).
    pub fn owned_by(&self, player: u128) -> Option<&Colony> {
        self.colonies
            .iter()
            .find(|colony| owner(colony) == Some(player))
    }

    /// **The resolution.** Which colony id does this reference name?
    /// `Ok(id)` is the answer; every error is the rule that fired, and the
    /// string in it is what the player typed.
    pub fn resolve(&self, reference: &ColonyRef, actor: Actor) -> Result<i32, Refusal> {
        match reference {
            ColonyRef::Here { at } => match self.here {
                Some((known, id))
                    if at.is_none_or(|asked| asked == known) && self.get(id).is_some() =>
                {
                    Ok(id)
                }
                _ => Err(Refusal::UnknownColony {
                    reference: match at {
                        Some(at) => position_text(*at),
                        None => "@here".to_owned(),
                    },
                }),
            },
            ColonyRef::Mine => {
                let player = actor.player.ok_or(Refusal::NotAPlayer)?;
                self.owned_by(player)
                    .map(|colony| colony.id)
                    .ok_or_else(|| Refusal::UnknownColony {
                        reference: "@mine".to_owned(),
                    })
            }
            ColonyRef::Id(id) => self
                .get(*id)
                .map(|colony| colony.id)
                .ok_or_else(|| Refusal::UnknownColony {
                    reference: id.to_string(),
                }),
            ColonyRef::OwnerUuid(owner) => self
                .owned_by(*owner)
                .map(|colony| colony.id)
                .ok_or_else(|| Refusal::UnknownColony {
                    reference: uuid::to_text(*owner),
                }),
            ColonyRef::OwnerName(name) => {
                // Two distinct Java errors: a name nobody answers to is
                // `ERROR_UNKNOWN_PLAYER`, a name that answers but owns nothing
                // is `ERROR_UNKNOWN_COLONY` (`:119-121`, `:250-254`).
                let owner = self
                    .player(name)
                    .ok_or_else(|| Refusal::UnknownPlayer { name: name.clone() })?;
                self.owned_by(owner)
                    .map(|colony| colony.id)
                    .ok_or_else(|| Refusal::UnknownColony {
                        reference: name.clone(),
                    })
            }
        }
    }
}

/// The colony's owner: the one member whose rank is [`Rank::Owner`]
/// (`Permissions.getOwner`, `Permissions.java:538`).
pub fn owner(colony: &Colony) -> Option<u128> {
    colony
        .members
        .iter()
        .find(|(_, rank)| *rank == Rank::Owner)
        .map(|(player, _)| player)
}

/// The town hall's position, when the record holds one.
///
/// Two spellings meet here, and only one of them is what Java saves: a building's
/// `type` is its **building type** registry name (`AbstractBuilding.java:379`
/// writes `getBuildingType().getRegistryName().toString()`), and the town hall's
/// id is `"townhall"` (`ModBuildings.java:37`) — so the saved value is
/// `minecolonies:townhall`. The other spelling, `minecolonies:blockhuttownhall`,
/// is the **block** the hut is made of, which is what this port's own fixtures use
/// (`colony` tests, `wiring` fixtures); it is read here so a teleport still lands
/// on either, but a fixture that says `blockhut…` is not what Java would have
/// written. `MANQUANT.md` §5 names the modules that own those fixtures.
pub fn town_hall(colony: &Colony) -> Option<[i32; 3]> {
    colony
        .buildings
        .iter()
        .find(|building| is_town_hall(&building.kind))
        .map(|building| building.at)
}

/// Where a teleport lands: the town hall, else the colony's centre
/// (`TeleportHelper.colonyTeleport`, `core/util/TeleportHelper.java:142-153`).
pub fn teleport_target(colony: &Colony) -> [i32; 3] {
    town_hall(colony).unwrap_or(colony.center)
}

fn is_town_hall(kind: &str) -> bool {
    let path = kind.strip_prefix("minecolonies:").unwrap_or(kind);
    path.strip_prefix("blockhut").unwrap_or(path) == "townhall"
}

/// A position as the player typed it, for a refusal.
fn position_text(at: [i32; 3]) -> String {
    format!("{} {} {}", at[0], at[1], at[2])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::Building;

    const OWNER: u128 = 1;
    const OFFICER: u128 = 2;
    const FRIEND: u128 = 3;
    const STRANGER: u128 = 4;

    fn colony() -> Colony {
        let mut colony = Colony::new(7, "Bridgewater", "minecraft:overworld", [0, 70, 0], OWNER);
        colony.members.set(OFFICER, Rank::Officer);
        colony.members.set(FRIEND, Rank::Friend);
        colony.buildings.push(Building::new(
            "minecolonies:blockhuttownhall",
            [4, 71, 4],
            1,
        ));
        colony
    }

    /// One colony, one known name, one known position.
    ///
    /// **Not `fleet`**, for the same reason as `mod.rs`'s `bridgewater`: a test
    /// that binds this fixture to a local called `fleet` shadows the function for
    /// the rest of its body, and a second call is `E0618`. The same trap applies
    /// to `colony()` below — its callers bind it once and never ask twice.
    fn rules_fleet() -> Fleet {
        Fleet::new(vec![colony()])
            .with_name(OWNER, "Ada")
            .with_name(FRIEND, "Cy")
            .with_here([0, 64, 0], 7)
    }

    #[test]
    fn javas_defaults_leave_colony_and_home_teleport_and_delete_to_operators() {
        let config = Config::default();
        assert_eq!(
            (
                config.show_info,
                config.home_tp,
                config.colony_tp,
                config.add_officer,
                config.delete_colony
            ),
            (true, false, false, true, false),
            "`ServerConfiguration.java:152` (colonyTP), `:154` (homeTP), `:155` (showInfo), `:158` (addOfficer), `:159` (deleteColony)"
        );
        assert!(!config.allows(Gate::DeleteColony));
        assert!(config.allows(Gate::Open), "a command with no switch is on");
        assert_eq!(Gate::Open.flag(), None);
        assert_eq!(
            Gate::DeleteColony.flag(),
            Some("canPlayerUseDeleteColonyCommand")
        );
    }

    #[test]
    fn an_operator_ignores_the_switch_and_a_player_does_not() {
        let off = Config::default();
        assert_eq!(
            gate(Actor::player(OWNER), Gate::ColonyTp, off),
            Err(Refusal::DisabledInConfig {
                flag: "canPlayerUseColonyTPCommand"
            })
        );
        assert_eq!(gate(Actor::operator(OWNER), Gate::ColonyTp, off), Ok(()));
        assert_eq!(gate(Actor::player(OWNER), Gate::Open, off), Ok(()));
    }

    #[test]
    fn the_rank_ladder_answers_the_four_clauses() {
        let colony = colony();
        let manager = |requirement, actor| authorize(&colony, actor, requirement, None);

        assert_eq!(
            manager(Requirement::Manager, Actor::player(OWNER)),
            Ok(())
        );
        assert_eq!(
            manager(Requirement::Manager, Actor::player(OFFICER)),
            Ok(())
        );
        assert_eq!(
            manager(Requirement::Manager, Actor::player(FRIEND)),
            Err(Refusal::NotManager { rank: Rank::Friend })
        );
        assert_eq!(
            manager(Requirement::Everyone, Actor::player(STRANGER)),
            Ok(()),
            "a stranger may list the colonies"
        );
        assert_eq!(
            manager(
                Requirement::Action(Action::TeleportToColony),
                Actor::player(FRIEND)
            ),
            Ok(()),
            "the friend mask carries the teleport bit"
        );
        assert_eq!(
            manager(
                Requirement::Action(Action::TeleportToColony),
                Actor::player(STRANGER)
            ),
            Err(Refusal::Denied(PermissionRefusal::LacksAction {
                rank: Rank::Neutral,
                action: Action::TeleportToColony
            }))
        );
        assert_eq!(
            manager(Requirement::Invite, Actor::player(OFFICER)),
            Err(Refusal::Denied(PermissionRefusal::LacksAction {
                rank: Rank::Officer,
                action: Action::EditPermissions
            })),
            "the command's manager clause is not enough to hand out a rank"
        );
    }

    #[test]
    fn an_expulsion_needs_the_target_and_the_owner_is_never_expelled() {
        let colony = colony();
        assert_eq!(
            authorize(
                &colony,
                Actor::player(OWNER),
                Requirement::Expel,
                Some(FRIEND)
            ),
            Ok(())
        );
        assert_eq!(
            authorize(
                &colony,
                Actor::player(FRIEND),
                Requirement::Expel,
                Some(OFFICER)
            ),
            Err(Refusal::Denied(PermissionRefusal::LacksAction {
                rank: Rank::Friend,
                action: Action::EditPermissions
            }))
        );
        assert_eq!(
            authorize(
                &colony,
                Actor::player(OWNER),
                Requirement::Expel,
                Some(OWNER)
            ),
            Err(Refusal::Denied(PermissionRefusal::TargetIsOwner))
        );
        assert_eq!(
            authorize(&colony, Actor::player(OWNER), Requirement::Expel, None),
            Err(Refusal::Denied(PermissionRefusal::NotAMember))
        );
    }

    #[test]
    fn the_console_has_no_rank_and_only_an_operator_passes() {
        let colony = colony();
        assert_eq!(
            authorize(&colony, Actor::console(), Requirement::Manager, None),
            Ok(()),
            "the console runs at level 4"
        );
        let unprivileged = Actor {
            player: None,
            op: false,
        };
        assert_eq!(
            authorize(&colony, unprivileged, Requirement::Everyone, None),
            Err(Refusal::NotAPlayer)
        );
    }

    #[test]
    fn a_source_is_a_player_or_level_four_and_nothing_else() {
        assert_eq!(authorize_source(Actor::player(STRANGER)), Ok(()));
        assert_eq!(authorize_source(Actor::operator(STRANGER)), Ok(()));
        assert_eq!(authorize_source(Actor::console()), Ok(()));
        assert_eq!(
            authorize_source(Actor {
                player: None,
                op: false,
            }),
            Err(Refusal::NotAPlayer),
            "`IMCCommand.java:87-90`, the clause `list` would otherwise never meet"
        );
    }

    /// `CommandAddOfficer.java:48` asks `PlayerList.getPlayer(UUID)`: the roster is
    /// a third answer, and an undeclared one is *unknown*, not empty.
    #[test]
    fn the_online_roster_is_unknown_until_the_caller_declares_it() {
        let undeclared = rules_fleet();
        assert_eq!(undeclared.is_online(OWNER), None);
        let declared = rules_fleet().with_online([OWNER]);
        assert_eq!(declared.is_online(OWNER), Some(true));
        assert_eq!(declared.is_online(FRIEND), Some(false));
        let empty = rules_fleet().with_online(Vec::<u128>::new());
        assert_eq!(
            empty.is_online(OWNER),
            Some(false),
            "a server with nobody on refuses every grant, as Java does"
        );
    }

    #[test]
    fn the_fleet_resolves_the_five_references_and_names_what_it_cannot() {
        let fleet = rules_fleet();
        let ada = Actor::player(OWNER);
        assert_eq!(fleet.resolve(&ColonyRef::Here { at: None }, ada), Ok(7));
        assert_eq!(
            fleet.resolve(
                &ColonyRef::Here {
                    at: Some([0, 64, 0])
                },
                ada
            ),
            Ok(7)
        );
        assert_eq!(
            fleet.resolve(&ColonyRef::Here { at: Some([9, 9, 9]) }, ada),
            Err(Refusal::UnknownColony {
                reference: "9 9 9".to_owned()
            })
        );
        assert_eq!(fleet.resolve(&ColonyRef::Mine, ada), Ok(7));
        assert_eq!(
            fleet.resolve(&ColonyRef::Mine, Actor::player(STRANGER)),
            Err(Refusal::UnknownColony {
                reference: "@mine".to_owned()
            })
        );
        assert_eq!(fleet.resolve(&ColonyRef::Id(7), ada), Ok(7));
        assert_eq!(
            fleet.resolve(&ColonyRef::Id(8), ada),
            Err(Refusal::UnknownColony {
                reference: "8".to_owned()
            })
        );
        assert_eq!(fleet.resolve(&ColonyRef::OwnerUuid(OWNER), ada), Ok(7));
        assert_eq!(
            fleet.resolve(&ColonyRef::OwnerName("ADA".to_owned()), ada),
            Ok(7),
            "names are read case-insensitively"
        );
        assert_eq!(
            fleet.resolve(&ColonyRef::OwnerName("Zoe".to_owned()), ada),
            Err(Refusal::UnknownPlayer {
                name: "Zoe".to_owned()
            })
        );
        assert_eq!(
            fleet.resolve(&ColonyRef::OwnerName("Cy".to_owned()), ada),
            Err(Refusal::UnknownColony {
                reference: "Cy".to_owned()
            }),
            "Cy exists but owns nothing: Java tells the two errors apart"
        );
    }

    #[test]
    fn a_teleport_lands_on_the_town_hall_and_falls_back_to_the_centre() {
        let mut colony = colony();
        assert_eq!(town_hall(&colony), Some([4, 71, 4]));
        assert_eq!(teleport_target(&colony), [4, 71, 4]);
        colony.buildings.clear();
        assert_eq!(town_hall(&colony), None);
        assert_eq!(teleport_target(&colony), [0, 70, 0]);
        // The other spelling of the same building.
        colony
            .buildings
            .push(Building::new("minecolonies:townhall", [8, 72, 8], 2));
        assert_eq!(teleport_target(&colony), [8, 72, 8]);
    }

    /// `Permissions.addPlayer(GameProfile, Rank)` removes the entry and puts the
    /// new rank back with **no ownership guard** (`Permissions.java:854-868`), so
    /// `addOfficer <owner>` demotes the owner — and the colony then has no `Owner`
    /// rank left, which is what `getOwnerEntry()`/`owner()` would find too.
    #[test]
    fn add_demotes_the_owner_because_java_has_no_guard_there() {
        let mut colony = colony();
        assert_eq!(owner(&colony), Some(OWNER));
        let added = ColonyCommand::Add {
            colony: ColonyRef::Id(7),
            player: "Ada".to_owned(),
        };
        apply(&mut colony, &added, Some(OWNER));
        assert_eq!(colony.members.rank_of(OWNER), Rank::Officer);
        assert_eq!(owner(&colony), None);
    }

    #[test]
    fn apply_writes_a_rename_a_rank_and_a_removal_and_never_the_owner() {
        let mut colony = colony();

        let renamed = ColonyCommand::Rename {
            colony: ColonyRef::Id(7),
            name: "New Bridge".to_owned(),
        };
        assert_eq!(apply(&mut colony, &renamed, None), Effect::None);
        assert_eq!(colony.name, "New Bridge");

        let added = ColonyCommand::Add {
            colony: ColonyRef::Id(7),
            player: "Cy".to_owned(),
        };
        apply(&mut colony, &added, Some(STRANGER));
        assert_eq!(colony.members.rank_of(STRANGER), Rank::Officer);

        let removed = ColonyCommand::Remove {
            colony: ColonyRef::Id(7),
            player: "Cy".to_owned(),
        };
        apply(&mut colony, &removed, Some(FRIEND));
        assert!(!colony.members.contains(FRIEND));

        apply(&mut colony, &removed, Some(OWNER));
        assert!(colony.members.contains(OWNER), "an owner is never removed");
    }
}
