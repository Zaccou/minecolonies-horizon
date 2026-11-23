//! The manager's contract: the five stores it registers, the five handlers it
//! exposes, the ladder a save climbs, and the version it stands at.
//!
//! Java reference: `core/colony/requestsystem/management/IStandardRequestManager.java`
//! (43 lines: seven store accessors, five handler accessors and a version),
//! `manager/StandardRequestManager.java:110` (`version = -1`), `:124-143` (`setup`:
//! five stores, then the player and retrying resolvers), `:145-149`
//! (`registerDataStore`), `:663-668` (`updateIfRequired`), `:672-680` (the getter and
//! setter); `api/colony/requestsystem/management/IUpdateHandler.java` (13 lines),
//! `management/update/UpdateType.java` (10: `RESET`, `DATA_LOAD`),
//! `handlers/UpdateHandler.java` (58: the ladder, and the order it runs in) and
//! `handlers/update/IUpdateStep.java` (20) with its four implementations
//! (`InitialUpdate.java`, 28, and three `ResetRS…`, 27 each).
//!
//! **What the manager is, once the handlers are modules.** Java's
//! `StandardRequestManager` holds five stores and five handler objects, and each
//! handler holds the same manager back (`ProviderHandler.java:24-28`,
//! `UpdateHandler.java:25-27`, …) — a cycle of objects where every rule lives in a
//! `handler`. This crate has the rules already, in modules that take their data as
//! arguments: [`Handler::port`] is the per-accessor table, and it is complete, so
//! "where is the request handler" has one answer per row instead of a fifth copy of
//! the transition table.
//!
//! **The five stores, and the three others.** `setup` registers exactly five
//! (`StandardRequestManager.java:129-133`): the request identities, the resolver
//! identities, the provider→resolver book, the resolver→request book and the
//! requestable-type→resolver book. The other three of `store::Kind` — a building's
//! book, a crafter's and a courier's — are created by the building or the job that
//! owns them, from *its* token, not by the manager. [`MANAGER_STORES`] is the five;
//! [`Manager::setup`] creates the two this module owns, because the other three are
//! `requests::Queue`, `colony_requests::Chain` and `colony_requests::Assignment`
//! (`store::Kind::carrier`).
//!
//! **The ladder, exactly as Java runs it.** Four steps, at versions `0`, `13`, `14`
//! and `15`; every step whose version is **above** the save's version runs, in
//! ascending order (`UpdateHandler.java:43-50`), and the manager's version is set to
//! the step's **before** the step runs (`:47-48`) — so a step that throws leaves the
//! save at that step rather than replaying it forever. Three of the four steps do
//! one thing: on `DATA_LOAD`, reset the whole request system
//! (`ResetRSToStoreJobInResolvers.java:24-27` and its two siblings); the initial one
//! resets **and then re-adds every building as a provider**
//! (`InitialUpdate.java:22-26`) — and note the asymmetry, which is Java's: the
//! re-add is outside the `if`, so it runs for a `RESET` too.
//!
//! **Two silences turned into refusals.** A client never migrates — Java returns at
//! the top (`UpdateHandler.java:38-41`) — and a save from a newer mod runs nothing
//! and keeps its higher number (`:44`); both are [`super::Refusal::ClientSide`] and
//! [`super::Refusal::FromTheFuture`] here, because a client that believes it
//! migrated, or a newer save read by older code, is exactly the state nobody can
//! debug from a log that says nothing.

use std::collections::BTreeSet;

use crate::colony_requests::{Token, Tokens};

use super::store::{Assignments, Body, Kind, Registry};
use super::Refusal;

/// The version of a manager that has never migrated — `private int version = -1`
/// (`StandardRequestManager.java:110`). Below the ladder's first step, so a fresh
/// manager runs all of them.
pub const VERSION_NONE: i32 = -1;

/// The top of the ladder: the highest `updatesToVersion` among Java's four steps
/// (`UpdateHandler.java:18-23`, the maximum taken at `:56`).
pub const TOP_VERSION: i32 = 15;

/// The five stores `setup` registers, in its order
/// (`StandardRequestManager.java:129-133`).
pub const MANAGER_STORES: [Kind; 5] = [
    Kind::RequestIdentities,
    Kind::ResolverIdentities,
    Kind::ProviderResolver,
    Kind::ResolverRequest,
    Kind::TypeResolver,
];

/// The five handler accessors of `IStandardRequestManager` (`:30-38`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the five handlers the interface exposes
pub enum Handler {
    /// `getProviderHandler` (`:30`) — who provides which resolvers.
    Provider,
    /// `getRequestHandler` (`:32`) — the life of a request, and its assignment.
    Request,
    /// `getResolverHandler` (`:34`) — the resolvers registered, and what they hold.
    Resolver,
    /// `getTokenHandler` (`:36`) — one fresh identity per request.
    Token,
    /// `getUpdateHandler` (`:38`) — the ladder.
    Update,
}

impl Handler {
    /// The five, in the order the interface declares them.
    pub const ALL: [Handler; 5] =
        [Handler::Provider, Handler::Request, Handler::Resolver, Handler::Token, Handler::Update];

    /// The accessor and the Java class that answers it — every one of them lives in
    /// `core/colony/requestsystem/management/handlers/`.
    pub fn java(self) -> (&'static str, &'static str) {
        match self {
            Handler::Provider => ("getProviderHandler", "ProviderHandler"),
            Handler::Request => ("getRequestHandler", "RequestHandler"),
            Handler::Resolver => ("getResolverHandler", "ResolverHandler"),
            Handler::Token => ("getTokenHandler", "TokenHandler"),
            Handler::Update => ("getUpdateHandler", "UpdateHandler"),
        }
    }

    /// Where the port answers the same question. One row per accessor, so nothing
    /// here is a fifth copy of a rule.
    pub fn port(self) -> &'static str {
        match self {
            Handler::Provider => "rs_management::Providers, over colony_requests::Assignment",
            Handler::Request => "colony_requests::transition, with requests::Queue",
            Handler::Resolver => "colony_requests::Assignment, with colony_requests::Chain",
            Handler::Token => "colony_requests::token::Tokens::take",
            Handler::Update => "rs_management::Update, with rs_management::Manager",
        }
    }
}

/// The provider book: which resolvers a provider registered —
/// `IProviderHandler` (`ProviderHandler.java:39-135`).
///
/// Java's `registerProvider` registers every resolver of the provider and then writes
/// the list under the provider's token (`:52-61`); `removeProvider` reads that list,
/// hands each resolver to `ResolverHandler.processResolverForRemoval` — which
/// reassigns what the resolver held, or drops it when it held nothing
/// (`ResolverHandler.java:178-199`) — and then removes the row (`:87-101`).
///
/// **Two rules Java does not have.** A provider registered twice overwrites its list
/// with `put` (`:58`), and the resolvers of the first list stay registered with
/// nothing pointing at them: [`Refusal::DuplicateProvider`] instead. And a provider
/// with **no** resolvers is a real row in Java (`put(id, ImmutableList.of())`), so
/// [`Self::resolvers`] distinguishes "known and empty" from "never heard of" — the
/// distinction the javadoc promises and the code does not keep: `getRegisteredResolvers`
/// documents an `IllegalArgumentException` (`IProviderHandler.java:18-19`) and answers
/// an empty list (`ProviderHandler.java:120-130`). The read keeps the code's
/// behaviour, the write keeps the javadoc's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Providers {
    known: BTreeSet<Token>,
    book: Assignments<Token, Token>,
}

impl Providers {
    pub fn new() -> Providers {
        Providers::default()
    }

    /// Register a provider and the resolvers it provides — `registerProvider`
    /// (`ProviderHandler.java:52-61`). The resolver tokens are bound to the provider
    /// token in the order given.
    pub fn register(&mut self, provider: Token, resolvers: &[Token]) -> Result<(), Refusal> {
        if !self.known.insert(provider) {
            return Err(Refusal::DuplicateProvider { token: provider });
        }
        for resolver in resolvers {
            // A resolver token bound to two providers is the same conflict the
            // assignment store refuses: `ProviderHandler.java:58` would let the
            // second `put` win and leave the first row pointing at it as well.
            if self.book.bind(provider, *resolver).is_err() {
                let _ = self.book.remove(&provider);
                self.known.remove(&provider);
                return Err(Refusal::AlreadyProvided { resolver: *resolver });
            }
        }
        Ok(())
    }

    /// The resolvers of a provider, in registration order — `getRegisteredResolvers`
    /// (`:63-77`, `:120-130`). An unknown provider answers nothing, as the code does.
    pub fn resolvers(&self, provider: Token) -> &[Token] {
        self.book.get(&provider)
    }

    /// Whether this book has ever heard of `provider`.
    pub fn knows(&self, provider: Token) -> bool {
        self.known.contains(&provider)
    }

    /// Drop a provider, handing back the resolvers the caller must now process for
    /// removal — `removeProvider` (`:87-101`). An unknown token is
    /// [`Refusal::UnknownProvider`], which is the javadoc's answer
    /// (`IProviderHandler.java:18-19`).
    ///
    /// **The reassignment is the caller's**, deliberately: Java does it inside
    /// `ResolverHandler.processResolverForRemoval` (`:178-199`), which needs the
    /// requests the resolver holds, and those live in
    /// `colony_requests::Assignment::take_all` — reading them here would be this
    /// module reaching into another module's book.
    pub fn remove(&mut self, provider: Token) -> Result<Vec<Token>, Refusal> {
        if !self.known.remove(&provider) {
            return Err(Refusal::UnknownProvider { token: provider });
        }
        Ok(self.book.remove(&provider))
    }

    /// How many providers are registered.
    pub fn len(&self) -> usize {
        self.known.len()
    }

    pub fn is_empty(&self) -> bool {
        self.known.is_empty()
    }
}

/// Which of the two update passes this is — `UpdateType` (`UpdateType.java:8-9`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two Java values
pub enum UpdateType {
    /// `RESET` — the system was reset by its owner.
    Reset,
    /// `DATA_LOAD` — a save was read.
    DataLoad,
}

/// What one step of the ladder does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two bodies Java's four steps have
pub enum Action {
    /// Reset on a load, **and** re-add every building as a provider whatever the
    /// pass is — `InitialUpdate.update` (`InitialUpdate.java:18-27`): the `if` covers
    /// the reset only, the `forEach` after it is unconditional.
    ResetThenReaddProviders,
    /// Reset on a load and nothing else — the three `ResetRS…` steps
    /// (`ResetRSToStoreJobInResolvers.java:24-27`,
    /// `ResetRSToUpdateRestaurantResolver.java:24-27`,
    /// `ResetRSToRemoveAssistantCookResolver.java:24-27`).
    ResetOnLoad,
}

/// One rung of the ladder — `IUpdateStep` (`IUpdateStep.java:7-20`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    /// The version this step brings the save **to** — `updatesToVersion` (`:9`).
    pub to: i32,
    /// The Java class, for a log line that names the step that ran.
    pub name: &'static str,
    pub action: Action,
}

/// Java's four steps, in ladder order
/// (`UpdateHandler.java:18-23`).
///
/// The list is ascending already; [`Update::handle`] sorts anyway, because Java sorts
/// (`:45`) and because a step added out of order must not break the ladder.
pub const STEPS: [Step; 4] = [
    Step { to: 0, name: "InitialUpdate", action: Action::ResetThenReaddProviders },
    Step { to: 13, name: "ResetRSToStoreJobInResolvers", action: Action::ResetOnLoad },
    Step { to: 14, name: "ResetRSToUpdateRestaurantResolver", action: Action::ResetOnLoad },
    Step { to: 15, name: "ResetRSToRemoveAssistantCookResolver", action: Action::ResetOnLoad },
];

impl Step {
    /// Whether this step tells the manager to reset the whole request system on this
    /// pass.
    ///
    /// `Action::ResetOnLoad` resets on a `DATA_LOAD` only
    /// (`ResetRSToStoreJobInResolvers.java:24-27`); the initial step's reset is
    /// behind the same `if` (`InitialUpdate.java:22-25`). A `RESET` pass is started
    /// *because* the system is being reset, so nothing in any step resets again.
    pub fn resets(self, kind: UpdateType) -> bool {
        matches!(
            (self.action, kind),
            (Action::ResetOnLoad, UpdateType::DataLoad)
                | (Action::ResetThenReaddProviders, UpdateType::DataLoad)
        )
    }

    /// Whether this step re-adds every building as a provider — the initial one, and
    /// on **both** passes: the `forEach` is outside the `if`
    /// (`InitialUpdate.java:26`).
    pub fn readds_providers(self) -> bool {
        self.action == Action::ResetThenReaddProviders
    }
}

/// What one migration did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Applied {
    /// The version the save had.
    pub from: i32,
    /// The version it has now: the highest step that ran, or `from` when none did.
    pub to: i32,
    /// The steps that ran, in the order they ran — with their actions, so the caller
    /// can execute them ([`Step::resets`], [`Step::readds_providers`]).
    pub ran: Vec<Step>,
}

impl Applied {
    /// Whether nothing ran.
    pub fn is_noop(&self) -> bool {
        self.ran.is_empty()
    }

    /// The versions the steps brought the save to, in order — `[0, 13, 14, 15]` for a
    /// fresh save.
    pub fn versions(&self) -> Vec<i32> {
        self.ran.iter().map(|step| step.to).collect()
    }

    /// The steps that reset the system on this pass, in order — `Step::resets` with
    /// the pass the caller ran.
    pub fn resets(&self, kind: UpdateType) -> Vec<i32> {
        self.ran.iter().filter(|step| step.resets(kind)).map(|step| step.to).collect()
    }
}

/// The update handler — `UpdateHandler` (`:15-57`), as data: a ladder and the order
/// it runs in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Update {
    steps: Vec<Step>,
}

impl Update {
    /// Java's ladder: the four steps of [`STEPS`], at versions `0`, `13`, `14`, `15`.
    pub fn java() -> Update {
        Update { steps: STEPS.to_vec() }
    }

    /// A ladder of the caller's own, for a test or for a port that adds a step. The
    /// list need not be sorted; [`Self::handle`] sorts it as Java does.
    pub fn with_steps(steps: Vec<Step>) -> Update {
        Update { steps }
    }

    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// The highest version this ladder reaches — `UpdateHandler.getCurrentVersion`'s
    /// `max(...)` (`:54-57`).
    ///
    /// Java calls `.get()` on the result of a `max` over a constant list, which
    /// throws for an empty one; a ladder with no rung tops at [`VERSION_NONE`], so
    /// an empty ladder migrates nothing instead of killing the load.
    pub fn top(&self) -> i32 {
        self.steps.iter().map(|step| step.to).max().unwrap_or(VERSION_NONE)
    }

    /// Which steps a save at `current` must run, in order — the filter and the sort
    /// of `handleUpdate` (`:43-50`). Nothing is applied here: the caller owns the
    /// version, exactly as Java's handler writes it through the manager.
    pub fn due(&self, current: i32) -> Vec<Step> {
        let mut due: Vec<Step> = self.steps.iter().copied().filter(|step| step.to > current).collect();
        due.sort_by_key(|step| step.to);
        due
    }

    /// Migrate a save at `current` — `handleUpdate` (`:36-51`).
    ///
    /// `client` is Java's `manager.getColony().isRemote()` (`:38`): a client runs
    /// nothing and is [`Refusal::ClientSide`]. A save above the ladder is
    /// [`Refusal::FromTheFuture`] — see the module doc for why that is a refusal and
    /// not a silence.
    ///
    /// The **pass** is not an argument: Java hands the `UpdateType` to each step
    /// (`:49`), and here that hand-off is [`Step::resets`], read by whoever executes
    /// the [`Applied::ran`] list. Nothing in the versions depends on it.
    pub fn handle(&self, current: i32, client: bool) -> Result<Applied, Refusal> {
        if client {
            return Err(Refusal::ClientSide);
        }
        let top = self.top();
        if current > top {
            return Err(Refusal::FromTheFuture { saved: current, top });
        }
        let ran = self.due(current);
        let to = ran.last().map(|step| step.to).unwrap_or(current);
        Ok(Applied { from: current, to, ran })
    }
}

impl Default for Update {
    fn default() -> Update {
        Update::java()
    }
}

/// The manager, reduced to what it owns and nothing else: its stores and the version
/// of its save — `IStandardRequestManager`'s seven store accessors and its
/// `get/setCurrentVersion` (`:15-42`), with the five handler accessors in
/// [`Handler`].
///
/// The accessors for the three stores carried elsewhere are not methods here: a
/// method `requests()` returning `requests::Queue` would need the queue, and the
/// queue belongs to whoever ticks the colony. [`Handler::port`] says where each
/// answer is; that table is the port of the interface, and it is checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manager {
    stores: Registry,
    version: i32,
}

impl Manager {
    /// A manager with its two stores and no version yet — `setup`
    /// (`StandardRequestManager.java:124-143`) reduced to the stores this module
    /// owns: the provider book and the requestable-type book, each under a freshly
    /// minted token ([`Registry::create`], `registerDataStore`, `:145-149`).
    ///
    /// Java's `setup` also builds the player and retrying resolvers and registers
    /// them (`:135-142`). Those two are `requests_factory`'s
    /// (`kinds.rs`, `StandardPlayerRequestResolver` / `StandardRetryingRequestResolver`)
    /// and registering them is `colony_requests::Chain`'s, so neither is redone here.
    pub fn setup(tokens: &mut Tokens) -> Manager {
        let mut stores = Registry::new();
        stores.create(tokens, Body::Providers(Assignments::new()));
        stores.create(tokens, Body::Types(Assignments::new()));
        Manager { stores, version: VERSION_NONE }
    }

    pub fn stores(&self) -> &Registry {
        &self.stores
    }

    pub fn stores_mut(&mut self) -> &mut Registry {
        &mut self.stores
    }

    /// The version of the save this manager is holding — `getCurrentVersion`
    /// (`:672-676`). [`VERSION_NONE`] until it has migrated once.
    pub fn version(&self) -> i32 {
        self.version
    }

    /// Set it — `setCurrentVersion` (`:678-681`), which Java's update handler calls
    /// **before** each step runs (`UpdateHandler.java:47-48`).
    pub fn set_version(&mut self, version: i32) {
        self.version = version;
    }

    /// Whether this manager's save is behind the ladder —
    /// `updateIfRequired`'s `version < updateHandler.getCurrentVersion()`
    /// (`:663-668`).
    pub fn required(&self, update: &Update) -> bool {
        self.version < update.top()
    }

    /// Migrate if the save is behind, and record where it landed —
    /// `updateIfRequired` (`:663-668`) driving `handleUpdate`.
    ///
    /// **The pass is always a `DATA_LOAD`**, because that is what Java does here:
    /// `updateIfRequired` calls `reset(UpdateType.DATA_LOAD)` (`:666`). A manager
    /// that is already at the top does nothing and answers an [`Applied::is_noop`]
    /// report rather than a refusal: "there was nothing to do" is not an error, and
    /// Java's load path runs this on every single load. A client is refused even
    /// when behind — Java's client returns before it looks at the version
    /// (`UpdateHandler.java:38-41`), and letting it migrate here would make the two
    /// disagree.
    pub fn load(&mut self, update: &Update, client: bool) -> Result<Applied, Refusal> {
        if client {
            return Err(Refusal::ClientSide);
        }
        if !self.required(update) {
            return Ok(Applied { from: self.version, to: self.version, ran: Vec::new() });
        }
        let applied = update.handle(self.version, client)?;
        self.version = applied.to;
        Ok(applied)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUILDER: Token = Token::new(11);

    #[test]
    fn the_ladder_is_the_four_steps_java_has_and_the_initial_one_re_adds_providers() {
        assert_eq!(STEPS.len(), 4, "UpdateHandler.java:18-23");
        assert_eq!(STEPS.iter().map(|step| step.to).collect::<Vec<_>>(), vec![0, 13, 14, 15]);
        assert_eq!(
            STEPS.iter().map(|step| step.name).collect::<Vec<_>>(),
            vec![
                "InitialUpdate",
                "ResetRSToStoreJobInResolvers",
                "ResetRSToUpdateRestaurantResolver",
                "ResetRSToRemoveAssistantCookResolver"
            ]
        );
        assert_eq!(STEPS[0].action, Action::ResetThenReaddProviders, "InitialUpdate.java:22-26");
        for step in &STEPS[1..] {
            assert_eq!(step.action, Action::ResetOnLoad, "{}", step.name);
        }
        assert_eq!(Update::java().steps(), &STEPS[..]);
        assert_eq!(Update::default(), Update::java());
    }

    #[test]
    fn the_top_of_the_ladder_is_fifteen_and_an_empty_ladder_migrates_nothing() {
        assert_eq!(Update::java().top(), TOP_VERSION);
        assert_eq!(TOP_VERSION, 15, "UpdateHandler.java:54-57 takes the maximum");
        assert_eq!(Update::with_steps(Vec::new()).top(), VERSION_NONE, "Java would throw here");
        assert!(Update::with_steps(Vec::new()).due(VERSION_NONE).is_empty());
        let custom = Update::with_steps(vec![
            Step { to: 4, name: "four", action: Action::ResetOnLoad },
            Step { to: 2, name: "two", action: Action::ResetOnLoad },
        ]);
        assert_eq!(custom.top(), 4);
        assert_eq!(
            custom.due(VERSION_NONE).iter().map(|s| s.to).collect::<Vec<_>>(),
            vec![2, 4],
            "the sort of :45, whatever order the list is in"
        );
    }

    #[test]
    fn a_fresh_manager_stands_at_minus_one_with_the_two_stores_it_owns() {
        let mut tokens = Tokens::new();
        let mut manager = Manager::setup(&mut tokens);
        assert_eq!(manager.version(), VERSION_NONE, "StandardRequestManager.java:110");
        assert_eq!(VERSION_NONE, -1);
        assert_eq!(manager.stores().len(), 2, "the two this module creates");
        let kinds: Vec<Kind> = manager.stores().ids().filter_map(|id| manager.stores().kind_of(id)).collect();
        assert_eq!(kinds, vec![Kind::ProviderResolver, Kind::TypeResolver]);
        // The five Java registers are all accounted for by a type in the crate.
        for kind in MANAGER_STORES {
            assert!(kind.carrier().is_carried(), "{} has no owner", kind.java());
        }
        manager.set_version(15);
        assert_eq!(manager.version(), 15);
    }

    #[test]
    fn a_manager_is_behind_until_it_reaches_the_top_and_not_after() {
        let update = Update::java();
        let mut manager = Manager::setup(&mut Tokens::new());
        assert!(manager.required(&update), "-1 < 15");
        manager.set_version(14);
        assert!(manager.required(&update), "14 < 15: one step left");
        manager.set_version(15);
        assert!(!manager.required(&update), "UpdateHandler.java:663-668");
    }

    #[test]
    fn a_load_from_a_fresh_manager_runs_all_four_steps_in_order_and_lands_on_fifteen() {
        let update = Update::java();
        let mut manager = Manager::setup(&mut Tokens::new());
        let applied = manager.load(&update, false).expect("a server migrates");
        assert_eq!((applied.from, applied.to), (VERSION_NONE, 15));
        assert_eq!(applied.versions(), vec![0, 13, 14, 15], "ascending, as :45 sorts them");
        assert_eq!(
            applied.resets(UpdateType::DataLoad),
            vec![0, 13, 14, 15],
            "every step resets the system when a save is read"
        );
        assert_eq!(
            applied.resets(UpdateType::Reset),
            Vec::<i32>::new(),
            "and none does on a reset: that pass is already a reset (InitialUpdate.java:22)"
        );
        assert_eq!(applied.ran[0].name, "InitialUpdate");
        assert!(applied.ran[0].readds_providers(), "InitialUpdate.java:26, outside the if");
        assert!(!applied.ran[1].readds_providers(), "only the initial step does");
        assert!(!applied.is_noop());
        assert_eq!(manager.version(), 15, "and the manager now stands there");
    }

    #[test]
    fn only_the_steps_above_the_save_run() {
        let update = Update::java();
        let mut manager = Manager::setup(&mut Tokens::new());
        manager.set_version(14);
        let applied = manager.load(&update, false).expect("one step left");
        assert_eq!((applied.from, applied.to), (14, 15));
        assert_eq!(applied.versions(), vec![15]);
        manager.set_version(13);
        assert_eq!(manager.load(&update, false).expect("two left").versions(), vec![14, 15]);
        manager.set_version(0);
        assert_eq!(
            manager.load(&update, false).expect("three left").versions(),
            vec![13, 14, 15],
            "step 0 already ran, so it does not run again"
        );
    }

    #[test]
    fn a_manager_at_the_top_does_nothing_and_that_is_not_a_refusal() {
        let update = Update::java();
        let mut manager = Manager::setup(&mut Tokens::new());
        manager.set_version(15);
        let applied = manager.load(&update, false).expect("nothing to do");
        assert!(applied.is_noop());
        assert_eq!((applied.from, applied.to), (15, 15));
        assert!(applied.ran.is_empty());
        assert_eq!(manager.version(), 15);
    }

    #[test]
    fn a_client_never_migrates_even_when_it_is_behind() {
        // UpdateHandler.java:38-41 returns before looking at the version.
        let update = Update::java();
        let mut manager = Manager::setup(&mut Tokens::new());
        assert_eq!(manager.load(&update, true), Err(Refusal::ClientSide));
        assert_eq!(manager.version(), VERSION_NONE, "and its version did not move");
        assert_eq!(update.handle(VERSION_NONE, true), Err(Refusal::ClientSide));
    }

    #[test]
    fn a_save_from_a_newer_mod_is_named_instead_of_run_through_older_code() {
        // UpdateHandler.java:44 filters on `> currentVersion` and keeps the higher
        // number, so a v16 save is read by code that knows 15.
        let update = Update::java();
        assert_eq!(
            update.handle(16, false),
            Err(Refusal::FromTheFuture { saved: 16, top: 15 })
        );
        assert!(update.handle(15, false).expect("nothing above 15").ran.is_empty());
        let mut manager = Manager::setup(&mut Tokens::new());
        manager.set_version(99);
        assert!(!manager.required(&update), "a manager above the ladder is not behind it");
        assert_eq!(manager.load(&update, false).map(|a| a.is_noop()), Ok(true));
    }

    #[test]
    fn the_five_handler_accessors_each_name_a_class_and_a_port_answer() {
        for (index, handler) in Handler::ALL.iter().enumerate() {
            for other in &Handler::ALL[index + 1..] {
                assert_ne!(handler.java(), other.java(), "two handlers share an accessor");
            }
            let (accessor, class) = handler.java();
            assert!(accessor.starts_with("get"), "{accessor}");
            assert!(class.ends_with("Handler"), "{class}");
            assert!(!handler.port().is_empty(), "{class} has no answer in this crate");
        }
        assert_eq!(Handler::Update.java(), ("getUpdateHandler", "UpdateHandler"));
        assert_eq!(Handler::Token.port(), "colony_requests::token::Tokens::take");
    }

    #[test]
    fn a_provider_is_registered_with_its_resolvers_and_handed_back_on_removal() {
        // ProviderHandler.java:52-61 then :87-101.
        let mut providers = Providers::new();
        assert!(providers.is_empty());
        assert_eq!(
            providers.register(BUILDER, &[Token::new(1), Token::new(2)]),
            Ok(())
        );
        assert_eq!(providers.resolvers(BUILDER), &[Token::new(1), Token::new(2)][..], "in order");
        assert!(providers.knows(BUILDER));
        assert_eq!(providers.len(), 1);
        assert_eq!(providers.remove(BUILDER), Ok(vec![Token::new(1), Token::new(2)]));
        assert!(!providers.knows(BUILDER));
        assert!(providers.resolvers(BUILDER).is_empty());
        assert_eq!(providers.remove(BUILDER), Err(Refusal::UnknownProvider { token: BUILDER }));
    }

    #[test]
    fn a_provider_with_no_resolver_is_a_row_and_a_second_registration_is_refused() {
        let mut providers = Providers::new();
        let empty = Token::new(20);
        providers.register(empty, &[]).expect("a building with nothing to resolve");
        assert!(providers.knows(empty), "Java's put(id, ImmutableList.of()) is a row");
        assert!(providers.resolvers(empty).is_empty(), "known and empty");
        assert!(!providers.knows(Token::new(21)));
        assert_eq!(providers.len(), 1);

        // ProviderHandler.java:58's `put` would overwrite the first list and leave its
        // resolvers registered with nothing pointing at them.
        assert_eq!(
            providers.register(BUILDER, &[Token::new(3)]),
            Ok(())
        );
        assert_eq!(
            providers.register(BUILDER, &[Token::new(4)]),
            Err(Refusal::DuplicateProvider { token: BUILDER })
        );
        assert_eq!(providers.resolvers(BUILDER), &[Token::new(3)][..], "the first list stands");
        assert_eq!(providers.len(), 2);
    }
}
