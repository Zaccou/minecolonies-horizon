//! What a resolver must answer, and what the retrying and player ones add.
//!
//! Java reference: `api/colony/requestsystem/resolver/IRequestResolver.java` (142
//! lines: the request type, the two-step attempt, the six notifications, the
//! suitability metric, the priority), `IQueuedRequestResolver.java` (20: what a
//! resolver that keeps its own list adds), `IRequestResolverProvider.java` (27: who
//! provides resolvers), `IRequestResolverFactory.java` (13: a factory is an input
//! type and an output type), `retrying/IRetryingRequestResolver.java` (57: the
//! budget, the delay and the request being reassigned) and
//! `player/IPlayerRequestResolver.java` (9, an empty interface).
//!
//! **The interfaces are traits, and that is the whole port.** Java's
//! `IRequestResolver` is a contract with two required questions and nine methods
//! that default to nothing (`:82-129`); the port keeps the defaults as bodies, so an
//! implementation states only what it knows. No resolver is implemented here: the
//! twelve concrete ones are `src/requests_factory/`, the choice among them is
//! `colony_requests::chain` and `requests::resolver`, and the numbers are
//! `colony_requests::bounds`.
//!
//! **The manager argument is not part of the port's signatures.** Every Java method
//! here takes an `IRequestManager` (`:40`, `:58`, `:73`, `:82`, …), and the manager
//! is how a resolver reaches the colony: to look up a building
//! (`BuildingRequestResolver.java:186`), to cancel a child (`:206-213`), to write a
//! request's state. This crate has no manager object to hand out — the same reason
//! `requests::resolver` takes candidates instead of looking them up — so a trait
//! method receives the request (and its id) and answers; what it wants from the
//! colony is a value the caller put in the resolver when it built it. Stated here
//! because it is the one signature change, and because a resolver that needs the
//! colony mid-call is exactly the resolver this port cannot run.
//!
//! **`IRequestResolverFactory` is not re-ported.** `colony_requests::factories`
//! already carries the three location factories with their serialization ids and
//! input/output types (`factories/mod.rs:106-190`), and
//! `rs_management::requester` carries the one non-location factory this module owns
//! (`BuildingBasedRequesterFactory`). A third copy of "a factory has an id, an input
//! and an output" would answer one question three times.
//!
//! **The retry rule, and the premise it rests on that is false.** Java's
//! `canResolveRequest` on the retrying resolver is
//!
//! ```text
//! getCurrentlyBeingReassignedRequest() == null        // idle        → true
//!   || requestToCheck.getId() != current              // another one → true
//!   || getCurrentReassignmentAttempt() < getMaximalTries()
//! ```
//!
//! and `getCurrentReassignmentAttempt()` answers **`-1`** whenever a reassignment is
//! under way (`StandardRetryingRequestResolver.java:74-77`) — so the third disjunct
//! is `-1 < 3`, which is always true, and the method **can never refuse**. What
//! actually stops a fourth attempt is the blacklist the resolver builds for itself
//! once the budget is spent (`:159`): `assignedRequests.get(t) < getMaximalTries() ?
//! {} : {id}`. So [`RetryingResolver::can_resolve_retryable`] is documented as
//! always `true` and the gate is `colony_requests::bounds::Attempt::accepts_more` —
//! read there, never restated here.

use crate::colony_requests::{Token, Type};
use crate::requests::Request;

/// A request resolver — Java's `IRequestResolver`, as a trait.
///
/// The two questions Java calls "vital" are [`Self::attempt`]'s: it answers
/// `Some(children)` when the request can be served (an empty list meaning "nothing
/// else is needed"), and `None` when this resolver cannot, so the caller walks on to
/// the next tier (`IRequestResolver.java:42-58`). The children it files must **not**
/// be assigned yet — the manager assigns them (`:51`), which in this port is
/// [`crate::colony_requests::Assignment::bind`] and
/// `colony_requests::transition::assign_to`.
pub trait Resolver {
    /// The requestable type this resolver can resolve — `getRequestType` (`:31`).
    /// The caller filters on it through [`Type::accepts`], so this method returns
    /// the type *declared*, not the set it belongs to.
    fn request_type(&self) -> Type;

    /// The cheap pre-check — `canResolveRequest` (`:40`): could this resolver serve
    /// that request at all? A `false` here costs no work; a `true` only says
    /// "try", not "yes".
    fn can_resolve(&self, request: &Request) -> bool;

    /// The real attempt — `attemptResolveRequest` (`:44-58`). `Some(children)` means
    /// it can serve the request, with the child request ids it needs first; `None`
    /// means the next resolver is asked.
    ///
    /// Java returns tokens; the port returns ids, the key `requests::Queue` and
    /// `requests::Request` already use (`requests/request.rs:130-146`).
    fn attempt(&mut self, request: &Request) -> Option<Vec<i32>>;

    /// Serve it — `resolveRequest` (`:60-73`), called once the children are done.
    ///
    /// Java declares this `void` and documents a `RuntimeException` for "cannot",
    /// which its own callers catch and treat as a failure
    /// (`RequestHandler.java:517`). The port has no exception channel: a resolver
    /// that cannot serve now should have answered [`Self::attempt`] with `None`, and
    /// one that discovers otherwise reports through its own return value to the
    /// caller that built it.
    fn resolve(&mut self, request: &Request);

    /// It has been assigned to this resolver — `onRequestAssigned` (`:75-85`),
    /// whose Java body is empty. `simulation` is Java's dry-run flag: a resolver
    /// must not change the world when it is set.
    fn on_assigned(&mut self, _request: &Request, _simulation: bool) {}

    /// It is about to be cancelled, **before** the graph is updated —
    /// `onAssignedRequestBeingCancelled` (`:87-93`). This is where a resolver drops
    /// the child requests it filed.
    fn on_being_cancelled(&mut self, request: &Request);

    /// It has been cancelled, **after** the graph is updated —
    /// `onAssignedRequestCancelled` (`:95-101`). This is where a resolver drops its
    /// own book-keeping of it.
    fn on_cancelled(&mut self, request: &Request);

    /// The colony's stock changed — `onColonyUpdate` (`:103-112`), empty in Java.
    /// The predicate says which assigned requests are worth reassigning, and is the
    /// same one `IResolverHandler.onColonyUpdate` hands every resolver
    /// (`ResolverHandler.java:428-431`).
    fn on_colony_update(&mut self, _should_reassign: &dyn Fn(&Request) -> bool) {}

    /// What to file once this request is complete — `getFollowupRequestForCompletion`
    /// (`:114-118`), Java's empty list. A `None` means "no follow-up pass at all",
    /// which only the retrying resolver answers (`StandardRetryingRequestResolver.java:113-119`).
    fn followups(&mut self, _completed: &Request) -> Option<Vec<i32>> {
        Some(Vec::new())
    }

    /// How good a fit this resolver is, lower wins — `getSuitabilityMetric`
    /// (`:120-129`), whose default is `0`.
    ///
    /// The three formulas Java actually uses are already
    /// `requests::resolver::metric` (`resolver.rs:126-140`) and are not restated
    /// here; this method exists for a resolver whose metric is not one of the three.
    fn suitability(&self, _request: &Request) -> i32 {
        0
    }

    /// Higher is asked earlier — `getPriority` (`:131-136`). The six tiers are
    /// [`crate::requests::Source`]'s (`requests/resolver.rs:47-83`).
    fn priority(&self) -> i32;

    /// Whether this resolver still has valid data — `isValid` (`:138-142`). A
    /// crafting resolver built without its job answers `false`
    /// (`AbstractCraftingRequestResolver.java:581-585`).
    fn is_valid(&self) -> bool;
}

/// A resolver that keeps the list of what it holds — Java's `IQueuedRequestResolver`.
///
/// The player resolver and the retrying one are the two: both hold requests no
/// building owns, so no data store of a building does it for them. A building
/// resolver's list lives in `colony_requests::Assignment` instead, which is why this
/// trait is not on [`Resolver`].
pub trait Queued: Resolver {
    /// Everything assigned here — `getAllAssignedRequests` (`:14`).
    fn assigned(&self) -> &[i32];

    /// The request system was reset: forget everything — `onSystemReset` (`:19`).
    fn on_system_reset(&mut self);
}

/// The retrying resolver — Java's `IRetryingRequestResolver`.
///
/// It is a [`Queued`] resolver whose requests are parked for a delay and then
/// reassigned; the two numbers, the clock and the blacklist are
/// `colony_requests::bounds`'s, and this trait only states what a caller may ask.
pub trait RetryingResolver: Queued {
    /// How many times one request may be parked —
    /// `getMaximalTries` (`:19-24`), `MAX_TRIES = 3`
    /// (`StandardRetryingRequestResolver.java:31`).
    fn max_tries(&self) -> u32;

    /// How long one park is worth, in ticks — `getMaximalDelayBetweenRetriesInTicks`
    /// (`:26-31`), `RETRY_DELAY = 1200` (`StandardRetryingRequestResolver.java:32`).
    fn max_delay(&self) -> i32;

    /// The request being reassigned right now —
    /// `getCurrentlyBeingReassignedRequest` (`:50-56`).
    fn current(&self) -> Option<i32>;

    /// Whether a reassignment is under way — `isReassigning` (`:40-48`), the
    /// interface's only default body: "the current request is not null".
    fn is_reassigning(&self) -> bool {
        self.current().is_some()
    }

    /// What `getCurrentReassignmentAttempt` answers (`:33-38`): `None` when no
    /// reassignment is under way, and **`-1` while one is** (`:76`).
    ///
    /// Java's method returns an `int` and, outside a reassignment, evaluates
    /// `assignedRequests.get(null) + 1` — an unboxing of `null`, so it throws instead
    /// of answering. The `Option` is that hole closed; the `-1` is kept because it is
    /// what makes [`Self::can_resolve_retryable`] vacuous.
    fn reassignment_attempt(&self) -> Option<i32> {
        if self.is_reassigning() { Some(-1) } else { None }
    }

    /// The whole of Java's `canResolveRequest` (`:93-96`), which is
    /// `current == null || id != current || reassignment_attempt() < max_tries()`
    /// — and therefore always `true`, because the third term is `-1 < 3` whenever it
    /// is reached. Read the module doc: the real gate is
    /// `colony_requests::bounds::Attempt::accepts_more`, exercised by
    /// `Attempt::blocklist`.
    fn can_resolve_retryable(&self) -> bool {
        true
    }
}

/// The player resolver — Java's `IPlayerRequestResolver`, nine lines with no method
/// of its own: it is a [`Queued`] resolver over `IRequestable`.
///
/// Two facts define it, and neither is a method here: it declares
/// [`Type::Requestable`], so it is asked for everything (`:6`,
/// `StandardPlayerRequestResolver.java:59-62`), and its tier is the last one,
/// [`Source::Player`] — `STANDARD_PLAYER_REQUEST_PRIORITY = 0`
/// (`StandardPlayerRequestResolver.java:151-154`). Java's implementation then sends
/// a packet to a player; that half needs the network and is
/// `requests_factory`'s `MANQUANT.md` M-9.
pub trait PlayerResolver: Queued {}

/// Something that provides resolvers — Java's `IRequestResolverProvider`: a
/// building, a citizen, or the manager itself.
///
/// Java hands out resolver **objects** (`getResolvers`, `:26`); the port hands out
/// their tokens, because a resolver's identity is its token and everything else
/// about it is `colony_requests::chain::Resolver`. The provider's own token is what
/// [`super::store::Kind::ProviderResolver`] keys its resolvers by.
pub trait Provider {
    /// The provider's identity inside the request system — `getId` (`:19`).
    fn id(&self) -> Token;

    /// The resolvers it provides — `getResolvers` (`:26`), as tokens.
    fn resolvers(&self) -> &[Token];
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony_requests::{
        Attempt, MAX_TRIES, RETRY_DELAY_TICKS, Resolver as Placed, Retries,
    };
    use crate::inventory::ItemName;
    use crate::requests::{Requester, Source};

    const HUT: [i32; 3] = [10, 64, 10];

    /// A resolver that answers whatever the test set, so the contract's defaults and
    /// its required questions can both be exercised. Not a resolver of the mod: the
    /// twelve of `requests_factory` are.
    struct Stub {
        serves: Type,
        tier: i32,
        valid: bool,
        can: bool,
        answer: Option<Vec<i32>>,
        current: Option<i32>,
        assigned: Vec<i32>,
        resolved: Vec<i32>,
        being_cancelled: usize,
        cancelled: usize,
        assigned_calls: usize,
    }

    impl Stub {
        fn new(serves: Type) -> Stub {
            Stub {
                serves,
                tier: Source::Default.priority(),
                valid: true,
                can: true,
                answer: Some(Vec::new()),
                current: None,
                assigned: Vec::new(),
                resolved: Vec::new(),
                being_cancelled: 0,
                cancelled: 0,
                assigned_calls: 0,
            }
        }
    }

    impl Resolver for Stub {
        fn request_type(&self) -> Type {
            self.serves
        }
        fn can_resolve(&self, _request: &Request) -> bool {
            self.can
        }
        fn attempt(&mut self, _request: &Request) -> Option<Vec<i32>> {
            self.answer.clone()
        }
        fn resolve(&mut self, request: &Request) {
            self.resolved.push(request.id());
        }
        fn on_assigned(&mut self, _request: &Request, _simulation: bool) {
            self.assigned_calls += 1;
        }
        fn on_being_cancelled(&mut self, _request: &Request) {
            self.being_cancelled += 1;
        }
        fn on_cancelled(&mut self, _request: &Request) {
            self.cancelled += 1;
        }
        fn priority(&self) -> i32 {
            self.tier
        }
        fn is_valid(&self) -> bool {
            self.valid
        }
    }

    impl Queued for Stub {
        fn assigned(&self) -> &[i32] {
            &self.assigned
        }
        fn on_system_reset(&mut self) {
            self.assigned.clear();
        }
    }

    impl RetryingResolver for Stub {
        fn max_tries(&self) -> u32 {
            MAX_TRIES
        }
        fn max_delay(&self) -> i32 {
            RETRY_DELAY_TICKS
        }
        fn current(&self) -> Option<i32> {
            self.current
        }
    }

    struct ProviderStub {
        id: Token,
        resolvers: Vec<Token>,
    }

    impl Provider for ProviderStub {
        fn id(&self) -> Token {
            self.id
        }
        fn resolvers(&self) -> &[Token] {
            &self.resolvers
        }
    }

    fn always(_request: &Request) -> bool {
        true
    }

    fn asking(id: i32) -> Request {
        Request::new(
            id,
            ItemName::new("minecraft:ladder").expect("a valid name"),
            4,
            4,
            Requester::new("minecolonies:blockhutbuilder", HUT),
        )
        .expect("a nonzero request")
    }

    #[test]
    fn the_four_defaults_are_the_ones_the_java_interface_declares() {
        // IRequestResolver.java:114-129 — an empty follow-up list, a metric of zero,
        // and two notifications that do nothing.
        let mut stub = Stub::new(Type::Deliverable);
        let request = asking(1);
        assert_eq!(stub.followups(&request), Some(Vec::new()), "Lists.newArrayList (java:117)");
        assert_eq!(stub.suitability(&request), 0, "java:126-129");
        stub.on_assigned(&request, true);
        stub.on_colony_update(&always);
        assert_eq!(stub.assigned_calls, 1, "the Java body is empty, so nothing else moved");
        assert!(stub.resolved.is_empty());
    }

    #[test]
    fn an_attempt_that_answers_no_children_is_a_yes_and_a_none_is_a_walk_on() {
        // IRequestResolver.java:42-58: an empty list means "no requirements", `null`
        // means "the next resolver is tried".
        let mut stub = Stub::new(Type::Deliverable);
        let request = asking(2);
        assert_eq!(stub.attempt(&request), Some(Vec::new()), "empty is an answer");
        assert!(stub.can_resolve(&request));
        stub.answer = Some(vec![7, 8]);
        assert_eq!(stub.attempt(&request), Some(vec![7, 8]), "and here are the children");
        stub.answer = None;
        assert_eq!(stub.attempt(&request), None, "no answer at all");
        stub.can = false;
        assert!(!stub.can_resolve(&request), "the cheap pre-check said so");
    }

    #[test]
    fn the_two_cancel_notifications_are_separate_halves_around_the_graph_update() {
        // IRequestResolver.java:87-101: "being cancelled" runs before the graph is
        // updated, "cancelled" after. A resolver that merged them would drop its
        // children at the wrong moment.
        let mut stub = Stub::new(Type::Deliverable);
        let request = asking(3);
        stub.on_being_cancelled(&request);
        assert_eq!((stub.being_cancelled, stub.cancelled), (1, 0), "not yet cancelled");
        stub.on_cancelled(&request);
        assert_eq!((stub.being_cancelled, stub.cancelled), (1, 1), "and now both halves");
    }

    #[test]
    fn a_queued_resolver_lists_what_it_holds_and_a_reset_empties_it() {
        let mut stub = Stub::new(Type::Retryable);
        stub.assigned = vec![4, 9];
        assert_eq!(stub.assigned(), &[4, 9][..], "in the order it received them");
        stub.on_system_reset();
        assert!(stub.assigned().is_empty(), "onSystemReset (java:19)");
    }

    #[test]
    fn javas_retry_precheck_can_only_say_yes_and_the_budget_is_the_real_gate() {
        // StandardRetryingRequestResolver.java:74-77 answers -1 while reassigning, so
        // :93-96's third term is -1 < 3 and the method never refuses. What stops a
        // fourth park is the self-blacklist at :159 — `Attempt`, not this.
        let mut stub = Stub::new(Type::Retryable);
        assert!(!stub.is_reassigning(), "idle: the first disjunct already answers true");
        assert!(stub.can_resolve_retryable());
        stub.current = Some(12);
        assert!(stub.is_reassigning());
        assert_eq!(stub.reassignment_attempt(), Some(-1), "java:76");
        assert!(stub.can_resolve_retryable(), "and still a yes: -1 < 3");

        let mut attempt = Attempt::new(Retries::java());
        for _ in 0..MAX_TRIES {
            assert!(attempt.accepts_more(), "a park is allowed");
            attempt.park(12).expect("a park within the budget");
        }
        assert!(!attempt.accepts_more(), "the fourth is not — :159 blacklists the resolver");
        assert_eq!(attempt.blocklist(Token::new(42)), vec![Token::new(42)]);
    }

    #[test]
    fn the_budget_and_the_delay_are_bounds_own_numbers_not_a_second_copy() {
        let stub = Stub::new(Type::Retryable);
        assert_eq!(stub.max_tries(), MAX_TRIES, "StandardRetryingRequestResolver.java:31");
        assert_eq!(stub.max_delay(), RETRY_DELAY_TICKS, ":32");
        assert_eq!(stub.max_tries(), 3);
        assert_eq!(stub.max_delay(), 1200);
        assert_eq!(
            Retries::java().lifetime(),
            i32::try_from(stub.max_tries()).expect("3 fits") * stub.max_delay(),
            "three parks of twelve hundred ticks"
        );
    }

    #[test]
    fn the_reassignment_attempt_is_none_when_idle_and_minus_one_while_reassigning() {
        let mut stub = Stub::new(Type::Retryable);
        assert_eq!(stub.reassignment_attempt(), None, "Java would throw here (:76)");
        stub.current = Some(5);
        assert_eq!(stub.reassignment_attempt(), Some(-1));
        assert_eq!(stub.current(), Some(5));
        stub.current = None;
        assert_eq!(stub.reassignment_attempt(), None, "and back to nobody");
    }

    #[test]
    fn the_player_resolver_is_the_last_tier_and_declares_the_widest_type() {
        // IPlayerRequestResolver.java:6 is `IQueuedRequestResolver<IRequestable>`, and
        // StandardPlayerRequestResolver.java:151-154 puts it at priority 0.
        assert_eq!(Source::Player.priority(), 0, "STANDARD_PLAYER_REQUEST_PRIORITY");
        for other in Source::ALL {
            assert!(Source::Player.priority() <= other.priority(), "{other:?} outranks nobody");
        }
        assert!(Type::Requestable.accepts(Type::Delivery), "it is asked for everything");
        assert!(Type::Requestable.accepts(Type::Crafting));
    }

    #[test]
    fn the_retrying_resolver_declares_retryable_so_it_never_gets_a_delivery() {
        // StandardRetryingRequestResolver.java:87-90 returns TypeConstants.RETRYABLE,
        // and IDeliverable extends IRetryable (IDeliverable.java:9) while a Delivery
        // does not.
        assert!(Type::Retryable.accepts(Type::Retryable));
        assert!(Type::Retryable.accepts(Type::Deliverable), "a Stack is retryable");
        assert!(!Type::Retryable.accepts(Type::Delivery), "a Delivery is not");
        assert!(!Type::Retryable.accepts(Type::Crafting));
    }

    #[test]
    fn a_priority_is_the_tier_the_chain_already_places() {
        // The interface says "the higher, the earlier" (:131-136); the six numbers are
        // `Source`'s and the placement is `chain::Resolver`'s. One table, read twice.
        let token = Token::new(1);
        let mut stub = Stub::new(Type::Deliverable);
        for tier in [Source::Building, Source::Warehouse, Source::Crafting, Source::Default] {
            let placed = Placed::building(token, tier, HUT);
            stub.tier = tier.priority();
            assert_eq!(placed.priority(), tier.priority(), "{tier:?}");
            assert_eq!(placed.priority(), stub.priority(), "the interface and the chain agree");
        }
        assert_eq!(Placed::player(token).priority(), Source::Player.priority());
        assert_eq!(Placed::retrying(1).priority(), Source::Retrying.priority());
    }

    #[test]
    fn a_provider_hands_out_the_tokens_it_provides() {
        let provider = ProviderStub { id: Token::new(7), resolvers: vec![Token::new(8), Token::new(9)] };
        assert_eq!(provider.id(), Token::new(7), "getId (java:19)");
        assert_eq!(provider.resolvers(), &[Token::new(8), Token::new(9)][..], "getResolvers (java:26)");
    }

    #[test]
    fn the_contract_survives_being_held_behind_a_pointer() {
        // A resolver is stored by its provider and called through the interface; the
        // defaults must not be generic, or `dyn` would not compile.
        let mut stub = Stub::new(Type::Deliverable);
        let request = asking(6);
        {
            let boxed: &mut dyn Resolver = &mut stub;
            boxed.resolve(&request);
            assert_eq!(boxed.priority(), Source::Default.priority());
            assert!(boxed.is_valid());
            assert_eq!(boxed.followups(&request), Some(Vec::new()));
        }
        assert_eq!(stub.resolved, vec![6], "resolveRequest reached the implementation");
    }
}
