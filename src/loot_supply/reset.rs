//! Les deux remises à zéro du système de requêtes : ce qu'elles effacent, dans
//! quel ordre, et ce qui survit.
//!
//! Java reference: `core/commands/colonycommands/requestsystem/CommandRSReset.java`
//! (54 lines) and `CommandRSResetAll.java` (39) — the two commands; their gate,
//! `core/commands/commandTypes/IMCCommand.java:87-90` (a player, or permission
//! level 4, `:16`) for the first and `IMCOPCommand.java:20-38` (level 4, or an
//! op-listed player) for the second; the switch `canPlayerUseResetCommand`
//! (`api/configuration/ServerConfiguration.java:59`, `:160` — **default false**);
//! the act itself, `StandardRequestManager.reset()` (`:413-424`) which is
//! `setup()` (`:124-143`) then `version = -1` then `handleUpdate(RESET)`; and the
//! step that makes a reset more than a wipe, `InitialUpdate.java:18-27`.
//!
//! **What a reset destroys, and why the list is eight names and not two.** Java's
//! `setup()` assigns a **new** `IDataStoreManager` (`:126`) — a new map — so every
//! store the old one held is unreachable from that line on: the five the manager
//! registers (`:129-133`), **and** the three a building or a job created for
//! itself from its own token, because those live in the same map
//! (`AbstractBuilding.getDataStore` reads
//! `colony.getRequestManager().getDataStoreManager().get(rsDataStoreToken, …)`,
//! `AbstractBuilding.java:1331-1334`). A building keeps its `rsDataStoreToken` in
//! its own NBT (`:1321-1324`) and gets the store back **empty** the next time it
//! asks, since `get` builds a missing store (`StandardDataStoreManager.java:48-54`).
//! So `src/loot_supply`'s [`Reset::wiped`] names what the manager itself held; the
//! six others die the same death, silently, one level down.
//!
//! **What survives.** The colony, its buildings, its citizens and their jobs — the
//! system that *asks*, not the system that answers. And exactly two identities:
//! the two built-in resolvers are not minted, they are **derived from the colony
//! id** — `getID() * -1` (`StandardPlayerRequestResolverFactory.java:69`) and
//! `getID() * -20000` (`StandardRetryingRequestResolver.java:30`, `:45`) — so they
//! come back under the same tokens, which is the one thing a reset does not
//! renumber. [`player_token`] and [`crate::colony_requests::Token::retrying`] are
//! the two.
//!
//! **The order, and the step that reads the pass.** `handleUpdate(RESET)` walks the four
//! steps of `UpdateHandler.java:17-23` from `-1`, so all four run, ascending, with
//! the version written **before** each (`:48-49`): the save ends at 15, never at
//! `-1`. On the `RESET` pass the three `ResetRS…` steps do nothing (each is guarded
//! by `type == UpdateType.DATA_LOAD`) and `InitialUpdate` still re-adds every
//! building as a provider, because its `forEach` sits **outside** its `if`
//! (`InitialUpdate.java:22-26`). That asymmetry is why a reset does not recurse:
//! `applied.resets(UpdateType::Reset)` is empty, and `applied.resets(DataLoad)` is
//! all four.

use crate::colony_requests::{Resolver, Token, Tokens};
use crate::commands::rules::{authorize_source, Actor};
use crate::commands::Refusal as CommandRefusal;
use crate::rs_management::{Applied, Kind, Manager, Refusal as LadderRefusal, Update};

/// The first command's literal (`CommandRSReset.java:45`).
pub const RESET_NAME: &str = "requestsystem-reset";
/// The second's (`CommandRSResetAll.java:37`).
pub const RESET_ALL_NAME: &str = "requestsystem-reset-all";

/// The switch the **first** command reads, spelled as `ServerConfiguration` spells
/// it (`:160`: `canplayeruseresetcommand`, `false`). The second reads no switch at
/// all.
pub const RESET_FLAG: &str = "canplayeruseresetcommand";

/// `IMCCommand.OP_PERM_LEVEL` (`:16`), the level an operator holds and the level
/// `hasPermission` answers for the console.
pub const OP_PERM_LEVEL: i32 = 4;

/// The sentence the first command sends back, with the colony's name
/// (`CommandTranslationConstants.java:122`).
pub const RESET_SUCCESS: &str = "com.minecolonies.command.rsreset.success";
/// The second's, with no argument (`:124`) — and note the fixed "in 1.618 seconds":
/// the number is a joke in the string, never a measurement.
pub const RESET_ALL_SUCCESS: &str = "com.minecolonies.command.rsresetall.success";

/// The server's switch for [`may_reset`]. One field, because one command reads one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    /// `canPlayerUseResetCommand`, **false** by stock
    /// (`ServerConfiguration.java:160`), so a stock server leaves the reset to
    /// operators.
    pub reset_command: bool,
}

impl Default for Config {
    fn default() -> Config {
        Config { reset_command: false }
    }
}

/// Why a reset did not happen, named.
///
/// Not `Copy`, unlike its siblings: one variant carries `commands::Refusal`, which
/// is a `Clone` and not a `Copy` — the same refusal, not a copy of it.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// The command layer's own gate refused, unchanged — `NotAPlayer` for the
    /// source clause, `DisabledInConfig` for the switch. The refusal is not
    /// re-worded here: it is `src/commands`' answer to the same question.
    Gate(CommandRefusal),
    /// `IMCOPCommand` requires permission level 4 or an op-listed player
    /// (`IMCOPCommand.java:22-27`). Java sends `COMMAND_REQUIRES_OP` to a player
    /// and answers `false` silently to anything else; one variant covers both,
    /// because the port has no player to send a sentence to.
    NotOperator,
    /// A client asked for a reset. Java would wipe its local system and leave it
    /// at version `-1` — `setup()` runs, `handleUpdate` returns at its first line
    /// (`UpdateHandler.java:38-41`) — and the port refuses instead, as
    /// `rs_management` already does for a migration: a client that believes it
    /// rebuilt a system is the bug that silence hides.
    ClientSide,
    /// The ladder refused the fresh manager, which can only be
    /// `Refusal::FromTheFuture` from a caller-supplied `Update` whose top sits
    /// below `-1`.
    Ladder(LadderRefusal),
    /// The source handed to [`reset`] restarted below an identity the old map
    /// still held, so `setup()` re-minted a token the reset is wiping. Java cannot
    /// reach this: every identity is `UUID.randomUUID()`
    /// (`TokenHandler.java:36`), and `setup()` mints without looking at the map it
    /// dropped (`StandardRequestManager.java:126`). A counter can, so the port says
    /// so instead of answering a manager whose store answers under a wiped name.
    ReusedToken { token: Token, highest: Token },
}

impl Refusal {
    /// A stable name for logs and tests, namespaced like a registry entry.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Gate(_) => "loot_supply.reset.gate",
            Self::NotOperator => "loot_supply.reset.not_operator",
            Self::ClientSide => "loot_supply.reset.client_side",
            Self::Ladder(_) => "loot_supply.reset.ladder",
            Self::ReusedToken { .. } => "loot_supply.reset.reused_token",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

/// `CommandRSReset`'s two checks, in Java's order (`CommandRSReset.java:27-32`):
/// the source clause from the command layer, then the switch — and an operator
/// **ignores** the switch, because `hasPermission(OP_PERM_LEVEL)` short-circuits
/// it.
///
/// The source clause is [`authorize_source`], not a second copy of it: the same
/// function answers for the whole `/colony` tree.
pub fn may_reset(actor: Actor, config: Config) -> Result<(), Refusal> {
    authorize_source(actor).map_err(Refusal::Gate)?;
    if actor.op || config.reset_command {
        Ok(())
    } else {
        Err(Refusal::Gate(CommandRefusal::DisabledInConfig { flag: RESET_FLAG }))
    }
}

/// `CommandRSResetAll`'s only check: an operator (`IMCOPCommand.java:20-38`).
///
/// No switch, no colony argument, no name. `Actor::op` is exactly Java's
/// disjunction — "permission level 4" or "a player on the ops list"
/// (`IMCCommand.java:107-114`) — so the two branches collapse into one test, and
/// the second command cannot be unlocked by any config line.
pub fn may_reset_all(actor: Actor) -> Result<(), Refusal> {
    if actor.op {
        Ok(())
    } else {
        Err(Refusal::NotOperator)
    }
}

/// The identity of the player resolver — `colony.getID() * -1`
/// (`StandardPlayerRequestResolverFactory.java:34` for the scale, `:69` for the
/// product), kept with Java's `int` arithmetic: the product wraps for the one id
/// that overflows, `i32::MIN`, and the convention is [`Token::retrying`]'s.
pub fn player_token(colony: i32) -> Token {
    Token::new(colony.wrapping_mul(-1) as i64 as u128)
}

/// What one reset left behind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reset {
    /// The manager that replaced the old one: two stores under fresh tokens, at
    /// the top of the ladder. The caller keeps it.
    pub manager: Manager,
    /// The stores the old manager held, in token order — what `setup()` made
    /// unreachable (`StandardRequestManager.java:126`). Not the six others of
    /// [`Kind::ALL`]: a building's and a job's store live in the same map and die
    /// with it, but they were never in the manager's own hands.
    pub wiped: Vec<(Kind, Token)>,
    /// What the ladder ran, from `-1`.
    pub applied: Applied,
    /// The two built-ins, in `setup`'s registration order — the player resolver
    /// then the retrying one (`StandardRequestManager.java:135-142`).
    pub resolvers: [Resolver; 2],
}

impl Reset {
    /// The version the fresh manager stands at: the top of the ladder, because
    /// every step ran (`UpdateHandler.java:48-49`). Never `-1` — that is the value
    /// a reset **writes** at `:422` before the ladder starts, not the value it
    /// leaves.
    pub fn version(&self) -> i32 {
        self.applied.to
    }

    /// Whether the reset re-added the buildings as providers — true on every reset,
    /// `InitialUpdate.java:26` being outside the `if`.
    pub fn readds_providers(&self) -> bool {
        self.applied.ran.first().map(|step| step.readds_providers()).unwrap_or(false)
    }
}

/// `StandardRequestManager.reset()` (`:413-424`), as one call.
///
/// `manager` is **borrowed**, not consumed: Java replaces the manager's internals
/// and the caller keeps the object; a refused or failed reset must leave the caller
/// with the manager it had.
///
/// The three acts of Java, in its order: the old map is dropped (`:126`, measured
/// in [`Reset::wiped`]), a fresh one is built, `version` goes to `-1` and the
/// ladder runs — which is [`Manager::load`], because `-1` is below every step.
/// What is *not* modelled is the pass: `Update::handle` takes no `UpdateType`, so
/// the caller reads it off [`Reset::applied`] ([`Applied::resets`]).
///
/// `tokens` must be the **colony's** source — the one
/// `TokenHandler.generateNewToken` fills, `UUID.randomUUID()` per identity
/// (`TokenHandler.java:36`), which [`crate::colony_requests::Tokens`] models as one
/// counter per colony — and never a fresh one. Java's `setup()` can mint without
/// looking at the map it just dropped; a counter restarted at `1` would re-mint the
/// identities the reset wipes, and nothing downstream could tell. This is the one
/// argument of this function the caller can get wrong.
pub fn reset(
    manager: &Manager,
    tokens: &mut Tokens,
    update: &Update,
    colony: i32,
    client: bool,
) -> Result<Reset, Refusal> {
    if client {
        return Err(Refusal::ClientSide);
    }
    let wiped: Vec<(Kind, Token)> = manager
        .stores()
        .ids()
        .filter_map(|id| manager.stores().kind_of(id).map(|kind| (kind, id)))
        .collect();
    let mut fresh = Manager::setup(tokens);
    // `setup()` must stand **above** everything the old map held, or the new store
    // answers under an identity the reset is wiping and the wipe undoes itself. A
    // `UUID` gives that for free (`TokenHandler.java:36`); a counter gives it only
    // if the caller's source continued — so the one argument a caller can get wrong
    // is checked rather than documented.
    if let Some(highest) = wiped.iter().map(|(_, token)| *token).max() {
        for id in fresh.stores().ids() {
            if id <= highest {
                return Err(Refusal::ReusedToken { token: id, highest });
            }
        }
    }
    let applied = fresh.load(update, client).map_err(Refusal::Ladder)?;
    Ok(Reset {
        manager: fresh,
        wiped,
        applied,
        resolvers: [Resolver::player(player_token(colony)), Resolver::retrying(colony)],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rs_management::{MANAGER_STORES, TOP_VERSION, VERSION_NONE, UpdateType};

    fn manager() -> Manager {
        Manager::setup(&mut Tokens::new())
    }

    #[test]
    fn the_two_names_the_switch_and_the_two_sentences_are_javas() {
        assert_eq!(RESET_NAME, "requestsystem-reset", "CommandRSReset.java:45");
        assert_eq!(RESET_ALL_NAME, "requestsystem-reset-all", "CommandRSResetAll.java:37");
        assert_eq!(RESET_FLAG, "canplayeruseresetcommand", "ServerConfiguration.java:160");
        assert_eq!(OP_PERM_LEVEL, 4, "IMCCommand.java:16");
        assert_eq!(RESET_SUCCESS, "com.minecolonies.command.rsreset.success");
        assert_eq!(RESET_ALL_SUCCESS, "com.minecolonies.command.rsresetall.success");
        // Stock: off, so both commands answer operators only, by two different
        // routes — one switch, one permission.
        assert!(!Config::default().reset_command, "ServerConfiguration.java:160 defines it false");
    }

    #[test]
    fn a_player_needs_the_switch_and_an_operator_ignores_it() {
        let off = Config::default();
        let on = Config { reset_command: true };
        assert_eq!(
            may_reset(Actor::player(7), off),
            Err(Refusal::Gate(CommandRefusal::DisabledInConfig { flag: RESET_FLAG })),
            "CommandRSReset.java:27-32"
        );
        assert_eq!(may_reset(Actor::player(7), on), Ok(()));
        // `hasPermission(OP_PERM_LEVEL)` short-circuits the switch.
        assert_eq!(may_reset(Actor::operator(7), off), Ok(()));
        // The console is level 4, so it passes `IMCCommand.checkPreCondition` too.
        assert_eq!(may_reset(Actor::console(), on), Ok(()));
    }

    #[test]
    fn the_source_clause_is_read_before_the_switch() {
        // A source that is neither a player nor an operator: Java's
        // `checkPreCondition` answers false and `onExecute` never runs, so the
        // config is not even consulted.
        let nobody = Actor { player: None, op: false };
        assert_eq!(
            may_reset(nobody, Config { reset_command: true }),
            Err(Refusal::Gate(CommandRefusal::NotAPlayer)),
            "IMCCommand.java:87-90 runs before CommandRSReset.java:27"
        );
    }

    #[test]
    fn reset_all_needs_an_operator_and_no_switch_can_open_it() {
        assert_eq!(
            may_reset_all(Actor::player(7)),
            Err(Refusal::NotOperator),
            "IMCOPCommand.java:22-27"
        );
        assert_eq!(may_reset_all(Actor::operator(7)), Ok(()));
        assert_eq!(may_reset_all(Actor::console()), Ok(()));
        // And the two commands really are different: what the first allows with a
        // switch on, the second refuses.
        assert!(may_reset(Actor::player(7), Config { reset_command: true }).is_ok());
        assert!(may_reset_all(Actor::player(7)).is_err());
    }

    #[test]
    fn a_reset_wipes_every_store_the_old_manager_held_and_renumbers_them() {
        // **One token source per colony**, and it is the same one before and after
        // the reset: `TokenHandler.generateNewToken` draws a `UUID`
        // (`TokenHandler.java:36`), so Java's `setup()` can mint without ever
        // meeting an identity it just dropped. A counter restored to `1` would hand
        // the fresh manager the very tokens the reset wipes — the wipe would look
        // like it had not happened. The source is the colony's, not the reset's.
        let mut colony = Tokens::new();
        let old = Manager::setup(&mut colony);
        let held: Vec<Token> = old.stores().ids().collect();
        let highest = held.iter().copied().max().expect("a manager holds two stores");
        let reset = super::reset(&old, &mut colony, &Update::java(), 7, false)
            .expect("a server resets");
        assert_eq!(reset.wiped.len(), 2, "the two this module's manager owns");
        assert_eq!(
            reset.wiped.iter().map(|(kind, _)| *kind).collect::<Vec<_>>(),
            vec![Kind::ProviderResolver, Kind::TypeResolver]
        );
        // The old tokens are gone: the fresh manager holds two stores, and neither
        // is under a token the old one used.
        assert_eq!(reset.manager.stores().len(), 2);
        assert_eq!(
            reset.wiped.iter().map(|(_, token)| *token).collect::<Vec<_>>(),
            held,
            "the wiped tokens are exactly the old manager's"
        );
        for (_, token) in &reset.wiped {
            assert!(*token <= highest, "{token} was never the old manager's");
            assert!(reset.manager.stores().get(*token).is_none(), "{token} came back");
        }
        // And the fresh stores stand **above** everything handed out before, which
        // is what a `UUID` gives for free and a counter gives only if it continues.
        for id in reset.manager.stores().ids() {
            assert!(id > highest, "{id} was already handed out before the reset");
        }
        // The old manager is untouched: it was borrowed, not consumed.
        assert_eq!(old.stores().len(), 2, "a refused or finished reset keeps the caller's manager");
    }

    #[test]
    fn the_six_stores_a_building_or_a_job_owns_die_with_the_same_map() {
        // The two the manager holds, plus the six it does not: the list is Java's
        // eight, and `setup()` drops the map that holds all of them.
        assert_eq!(Kind::ALL.len(), 8);
        assert_eq!(MANAGER_STORES.len(), 5);
        let owned = [Kind::ProviderResolver, Kind::TypeResolver];
        assert_eq!(Kind::ALL.iter().filter(|kind| !owned.contains(*kind)).count(), 6);
        for kind in [Kind::Building, Kind::CrafterJob, Kind::DeliveryJob] {
            assert!(!owned.contains(&kind));
            assert!(Kind::ALL.contains(&kind), "{} is not a store", kind.java());
        }
    }

    #[test]
    fn a_reset_ends_at_the_top_of_the_ladder_not_at_minus_one() {
        let mut colony = Tokens::new();
        let old = Manager::setup(&mut colony);
        let reset = super::reset(&old, &mut colony, &Update::java(), 7, false)
            .expect("a server");
        assert_eq!(reset.applied.from, VERSION_NONE, "reset() writes version = -1 first");
        assert_eq!(
            reset.applied.to,
            TOP_VERSION,
            "each step writes its own version before running"
        );
        assert_eq!(reset.version(), 15, "so the save leaves the reset at 15, never at -1");
        assert_eq!(reset.manager.version(), 15);
        assert!(!reset.applied.is_noop());
    }

    #[test]
    fn a_reset_runs_the_four_steps_once_re_adds_the_buildings_and_does_not_recurse() {
        let mut colony = Tokens::new();
        let old = Manager::setup(&mut colony);
        let reset = super::reset(&old, &mut colony, &Update::java(), 7, false)
            .expect("a server");
        assert_eq!(reset.applied.versions(), vec![0, 13, 14, 15]);
        assert!(reset.readds_providers(), "InitialUpdate.java:26 is outside its if");
        // The pass is RESET: no step resets again, or the call would never return.
        assert_eq!(reset.applied.resets(UpdateType::Reset), Vec::<i32>::new());
        // On a *load*, all four do reset — the same ladder, the other pass.
        assert_eq!(reset.applied.resets(UpdateType::DataLoad), vec![0, 13, 14, 15]);
    }

    #[test]
    fn the_two_built_ins_come_back_under_the_tokens_the_colony_id_derives() {
        // The same colony source both times: two resets in a row are two resets of
        // one colony, not two colonies.
        let mut colony = Tokens::new();
        let old = Manager::setup(&mut colony);
        let before = super::reset(&old, &mut colony, &Update::java(), 7, false)
            .expect("a server");
        let after = super::reset(&before.manager, &mut colony, &Update::java(), 7, false)
            .expect("twice is still a server");
        // Derived, not minted: the two identities a reset does not renumber.
        assert_eq!(before.resolvers[0].token(), player_token(7));
        assert_eq!(before.resolvers[1].token(), Token::retrying(7));
        let tokens = |reset: &Reset| reset.resolvers.map(Resolver::token);
        assert_eq!(tokens(&after), tokens(&before));
        // `getID() * -1` and `getID() * -20000`: two scales, two tokens.
        assert_eq!(player_token(7).as_u128(), (-7_i64) as u128);
        assert_ne!(player_token(7), Token::retrying(7));
        // The player resolver takes every type, the retrying one only `IRetryable`
        // (`StandardPlayerRequestResolver.java:59-62`,
        // `StandardRetryingRequestResolver.java:87-90`).
        assert_eq!(before.resolvers[0].serves(), crate::colony_requests::Type::Requestable);
        assert_eq!(before.resolvers[1].serves(), crate::colony_requests::Type::Retryable);
    }

    #[test]
    fn a_source_that_restarts_at_one_is_refused_instead_of_re_minting() {
        // The trap, exactly: `old` took 1 and 2 from one source, and a second source
        // starts again at 1 — so the fresh manager would sit on the tokens the reset
        // has just wiped, and `stores().get(1)` would answer a store the wipe was
        // supposed to have removed. Java is immune (`UUID.randomUUID()`); the port
        // refuses, and names both ends.
        let old = manager();
        assert_eq!(
            super::reset(&old, &mut Tokens::new(), &Update::java(), 7, false),
            Err(Refusal::ReusedToken { token: Token::new(1), highest: Token::new(2) })
        );
        assert_eq!(old.stores().len(), 2, "the caller's manager is untouched");
    }

    #[test]
    fn a_client_is_refused_and_keeps_the_manager_it_had() {
        let old = manager();
        assert_eq!(
            super::reset(&old, &mut Tokens::new(), &Update::java(), 7, true),
            Err(Refusal::ClientSide)
        );
        assert_eq!(old.stores().len(), 2, "nothing was dropped from the caller's manager");
        assert_eq!(old.version(), VERSION_NONE, "and its version is untouched");
    }

    #[test]
    fn every_refusal_has_its_own_name() {
        let all = [
            Refusal::Gate(CommandRefusal::NotAPlayer),
            Refusal::NotOperator,
            Refusal::ClientSide,
            Refusal::Ladder(LadderRefusal::ClientSide),
            Refusal::ReusedToken { token: Token::new(1), highest: Token::new(2) },
        ];
        for (index, refusal) in all.iter().enumerate() {
            for other in &all[index + 1..] {
                assert_ne!(refusal.name(), other.name(), "two refusals share a name");
            }
            assert!(refusal.name().starts_with("loot_supply.reset."));
        }
        assert_eq!(Refusal::NotOperator.to_string(), "loot_supply.reset.not_operator");
    }
}
