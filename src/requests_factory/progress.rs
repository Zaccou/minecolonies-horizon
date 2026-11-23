//! What happens to a request once a resolver took it: the work it queues, the book
//! it keeps, and what resets it.
//!
//! Java reference: `resolvers/DeliverymenRequestResolver.java:96-156` (queue it,
//! dequeue it), `resolvers/core/AbstractWarehouseRequestResolver.java:230-234` and
//! `:236-307` (resolved, then the deliveries),
//! `resolvers/core/AbstractCraftingRequestResolver.java:562-579`,
//! `resolvers/core/AbstractCraftingProductionResolver.java:197-259`,
//! `resolvers/PublicWorkerCraftingProductionResolver.java:186-223` (hand it to a
//! crafter, or cancel), `resolvers/PrivateWorkerCraftingProductionResolver.java:72-89`
//! (make it in place), `resolvers/StandardPlayerRequestResolver.java:104-179`,
//! `resolvers/StandardRetryingRequestResolver.java:99-208` (park, count, forget).
//!
//! **The four ways a request leaves a resolver's hands**, because Java keeps them
//! four ways and a caller that knows only one of them leaks:
//!
//! | kind | on resolve | on cancel | on success |
//! | --- | --- | --- | --- |
//! | delivery, pickup | `addRequest` on the warehouse's list (`:111-112`) | `remove` (`:154`) | — |
//! | player | `assignedRequests.add` (`:135`) | `remove` (`:141`) | — |
//! | retrying | park: `delays` + `assignedRequests` (`:109-110`) | both removed (`:125-129`) | both removed (`:181-185`) |
//! | crafting production | the worker's task list, or `fullFillRecipe` | task list (`:325-332`) | task list (`:373-387`) |
//!
//! **What Java leaves untangleable, and the port refuses.**
//! `DeliverymenRequestResolver.resolveRequest` returns **silently** with no
//! warehouse or no courier (`:101-109`): the manager already assigned the request
//! (`RequestHandler.java:244`), nothing is queued, and it waits forever with
//! nobody looking. [`Settle::Cancelled`] says which of the two it was — which is
//! what `PublicWorkerCraftingProductionResolver.resolveForBuilding:210-215`
//! already does with a crafter that went away, and the model the deliveryman half
//! should have followed.

use std::collections::BTreeMap;

use crate::colony_requests::{Attempt, Due, Refusal as BoundRefusal, Retries, Token};
use crate::inventory::ItemName;
use crate::requests::Request;

use super::attempt::{Resolver, Site};
use super::kinds::Kind;
use super::Refusal;

/// The priority a delivery the system files for itself carries —
/// `AbstractDeliverymanRequestable.getDefaultDeliveryPriority(true)`, i.e.
/// `DEFAULT_DELIVERY_PRIORITY = 13` (`:16`, `:56-62`).
///
/// Stated here rather than imported because `colony_requests::bounds` keeps it
/// private: `bounds` is a private module and its `pub use` list
/// (`colony_requests/mod.rs:65-68`) does not name it. See `MANQUANT.md`.
pub const DELIVERY_PRIORITY: i32 = 13;

/// One delivery to file once a resolver has the goods: from where they are to
/// where they were asked for — `new Delivery(...)` at
/// `AbstractWarehouseRequestResolver.java:293-294` and
/// `PublicWorkerCraftingProductionResolver.java:358-360`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Delivery {
    pub from: [i32; 3],
    pub to: [i32; 3],
    pub item: ItemName,
    pub count: u32,
    pub priority: i32,
}

impl Delivery {
    fn new(from: [i32; 3], to: [i32; 3], item: ItemName, count: u32) -> Delivery {
        Delivery { from, to, item, count, priority: DELIVERY_PRIORITY }
    }
}

/// What resolving a request did besides moving its state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the six things a resolver does when it resolves
pub enum Effect {
    /// Nothing but the state move: the goods are already where they are wanted
    /// (the building resolver's own stacks, a warehouse's `RESOLVED`).
    Nothing,
    /// Put it on a warehouse's request list — `WarehouseRequestQueueModule.addRequest`
    /// (`DeliverymenRequestResolver.java:111-112`).
    Enqueue,
    /// Keep it in the player resolver's own set until the player brings it
    /// (`StandardPlayerRequestResolver.java:135`).
    Hold,
    /// Park it with a delay, and count the try
    /// (`StandardRetryingRequestResolver.java:107-111`). The book is
    /// [`RetryBook`]; the caller parks it there.
    Park,
    /// Make it here, `executions` times
    /// (`PrivateWorkerCraftingProductionResolver.java:86-89`).
    Craft { executions: u32 },
    /// Hand it to a crafter's task list
    /// (`PublicWorkerCraftingProductionResolver.java:206-208`).
    HandToWorker,
}

/// What a resolver did with a request it was assigned.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: Java's two outcomes for a resolver that has the request
pub enum Settle {
    /// Java's `updateRequestState(id, RESOLVED)`, plus the work named by the
    /// effect.
    Resolved { effect: Effect },
    /// Java's `updateRequestState(id, FAILED)` — and the silent `return`s that
    /// mean the same thing.
    Cancelled { why: Refusal },
}

impl Settle {
    pub fn effect(&self) -> Option<Effect> {
        match self {
            Settle::Resolved { effect } => Some(*effect),
            Settle::Cancelled { .. } => None,
        }
    }

    pub fn refusal(&self) -> Option<Refusal> {
        match self {
            Settle::Resolved { .. } => None,
            Settle::Cancelled { why } => Some(why.clone()),
        }
    }
}

/// What `resolveRequest` does for this resolver — Java's second half, after
/// [`Resolver::attempt`](super::attempt::Resolver::attempt) answered.
///
/// The state move itself is `colony_requests::transition`'s (`requests::State`'s
/// `Delivered` and `Cancelled`), not restated here: this returns the move's
/// *work*.
pub fn settle(resolver: Resolver<'_>, request: &Request, site: &dyn Site) -> Settle {
    let wanted = request.item().as_str().to_owned();
    match resolver.kind() {
        // `:96-113` queues it — and returns silently with no warehouse or no
        // courier (`:101-109`), which is the leak the module note describes.
        Kind::Delivery | Kind::Pickup => {
            if site.couriers() == 0 {
                Settle::Cancelled { why: Refusal::NoCourier { at: site.at() } }
            } else {
                Settle::Resolved { effect: Effect::Enqueue }
            }
        }
        // `AbstractWarehouseRequestResolver.resolveRequest:230-234`: RESOLVED, and
        // the deliveries are filed by the follow-up, below.
        Kind::Warehouse | Kind::WarehouseConcrete => {
            Settle::Resolved { effect: Effect::Nothing }
        }
        // `AbstractCraftingRequestResolver.resolveForBuilding:576-579`: RESOLVED
        // and nothing else — the production resolver makes it.
        Kind::PrivateCraftingRequest | Kind::PublicCraftingRequest | Kind::Building
        | Kind::Station => Settle::Resolved { effect: Effect::Nothing },
        // `PublicWorkerCraftingProductionResolver.resolveForBuilding:186-223`: with
        // no crafter holding the task Java cancels it (`:210-215`); otherwise the
        // job is told the task is resolved (`:222-223`).
        Kind::PublicCraftingProduction => match resolver.job() {
            None => Settle::Cancelled { why: Refusal::NoJob },
            Some(job) if site.workers(job) == 0 => {
                Settle::Cancelled { why: Refusal::NoWorker { job: job.to_owned() } }
            }
            Some(_) => Settle::Resolved { effect: Effect::HandToWorker },
        },
        // `PrivateWorkerCraftingProductionResolver.resolveForBuilding:72-89`: no
        // module or no recipe is FAILED (`:78-85`), otherwise the recipe is
        // executed once per count.
        Kind::PrivateCraftingProduction => {
            if resolver.job().is_none() {
                return Settle::Cancelled { why: Refusal::NoJob };
            }
            if site.formula(request.item()).is_none() {
                return Settle::Cancelled { why: Refusal::NoRecipe { item: wanted } };
            }
            if !site.fulfillable(request.item(), request.count()) {
                return Settle::Cancelled {
                    why: Refusal::NotFulfillable { item: wanted, count: request.count() },
                };
            }
            Settle::Resolved { effect: Effect::Craft { executions: request.count() } }
        }
        // `StandardPlayerRequestResolver.resolveRequest:104-136`: the creative
        // short-circuit aside, the request is kept until the player brings it.
        Kind::Player => Settle::Resolved { effect: Effect::Hold },
        // `StandardRetryingRequestResolver.resolveRequest:107-111`: the delay is
        // wound back up and the try counted.
        Kind::Retrying => Settle::Resolved { effect: Effect::Park },
    }
}

/// The deliveries a resolver files once the goods are in — Java's
/// `getFollowupRequestForCompletion`.
///
/// Two kinds file any: the warehouse, one delivery per matching stack
/// (`AbstractWarehouseRequestResolver.java:236-307`), and the public crafter,
/// which hands the made stack to whoever asked for it
/// (`PublicWorkerCraftingProductionResolver.java:334-371`). The other ten answer
/// `null`, and `null` and an empty list are the same thing here.
///
/// **One simplification, stated.** Java builds one `Delivery` per **delivered
/// `ItemStack`** (`:289-297`), and a `requests::Request` keeps a bare count
/// (`requests/request.rs:196-198`), so the crafter's chunk size is the recipe's
/// output stack size and the whole count when nothing says better. It cannot
/// change the number of items delivered, only how they are grouped. `MANQUANT.md`
/// names what a real split would need.
pub fn followup(resolver: Resolver<'_>, request: &Request, site: &dyn Site) -> Vec<Delivery> {
    match resolver.kind() {
        Kind::Warehouse | Kind::WarehouseConcrete => from_the_shelves(request, site),
        Kind::PublicCraftingProduction => from_the_crafter(request, site),
        _ => Vec::new(),
    }
}

/// One delivery per matching warehouse stack, up to the count asked for —
/// `AbstractWarehouseRequestResolver.java:254-304`.
fn from_the_shelves(request: &Request, site: &dyn Site) -> Vec<Delivery> {
    let mut remaining = request.count();
    let mut deliveries = Vec::new();
    for (count, at) in site.stacks(request.item()) {
        if remaining == 0 {
            break;
        }
        // `:285-287` — `Math.min(remainingCount, leftOver)`.
        let take = count.min(remaining);
        if take == 0 {
            continue;
        }
        deliveries.push(Delivery::new(at, request.requester().at, request.item().clone(), take));
        remaining -= take;
    }
    deliveries
}

/// The crafter's goods, carried to whoever asked — unless that is the building
/// they were made in (`PublicWorkerCraftingProductionResolver.java:350-353`).
fn from_the_crafter(request: &Request, site: &dyn Site) -> Vec<Delivery> {
    if site.at() == request.requester().at {
        return Vec::new();
    }
    let chunk = site
        .formula(request.item())
        .map(|formula| formula.output_stack)
        .unwrap_or_else(|| request.count().max(1))
        .max(1);
    let mut remaining = request.count();
    let mut deliveries = Vec::new();
    while remaining > 0 {
        let take = chunk.min(remaining);
        deliveries.push(Delivery::new(site.at(), request.requester().at, request.item().clone(), take));
        remaining -= take;
    }
    deliveries
}

/// The retrying resolver's memory, one entry per parked request.
///
/// Java keeps two maps keyed by token — `assignedRequests` for the try count and
/// `delays` for the clock (`StandardRetryingRequestResolver.java:38-39`) — and
/// every write touches both, which is why one entry per request is the same data
/// with fewer ways to disagree. `bounds::Attempt` is that entry and is **not**
/// reimplemented here (`colony_requests/bounds.rs:164-256`); this type is the map
/// around it, plus the loop `tick` runs.
///
/// **The NPE Java risks, and does not have here.** `tick` walks
/// `getAllAssignedRequests()` (`:198-201`, i.e. the keys of `assignedRequests`)
/// and does `delays.remove(t); delays.put(t, --current);` (`:151-154`) — a
/// request in one map and not the other dereferences `null`. Every write in Java
/// touches both, so it does not happen today; one entry per request is what makes
/// it impossible tomorrow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetryBook {
    budget: Retries,
    held: BTreeMap<i32, Attempt>,
}

impl RetryBook {
    /// A book with `budget` per request.
    pub fn new(budget: Retries) -> RetryBook {
        RetryBook { budget, held: BTreeMap::new() }
    }

    /// The budget Java ships with — three parks of twelve hundred ticks
    /// (`StandardRetryingRequestResolver.java:31-32`).
    pub fn java() -> RetryBook {
        RetryBook::new(Retries::java())
    }

    pub fn budget(&self) -> Retries {
        self.budget
    }

    /// `resolveRequest` (`:107-111`): the delay is wound back up and the try
    /// counted, once more than the budget allows it is refused by the bound layer
    /// ([`BoundRefusal::TryBudgetSpent`]).
    pub fn park(&mut self, id: i32) -> Result<(), BoundRefusal> {
        let budget = self.budget;
        self.held.entry(id).or_insert_with(|| Attempt::new(budget)).park(id)
    }

    /// One tick: every delay goes down by one, and the requests that read
    /// **exactly** zero are the ones to reassign now (`:150-158`).
    ///
    /// A request whose delay has already fired goes past zero and never fires
    /// again (`Attempt::tick` keeps Java's `== 0`, `bounds.rs:207-210`), so a
    /// caller that ignores one of these ids does not get it back — which is Java's
    /// behaviour and the reason the list is the return value.
    pub fn tick(&mut self) -> Vec<i32> {
        let mut due = Vec::new();
        for (id, attempt) in self.held.iter_mut() {
            if attempt.tick() == Due::Now {
                due.push(*id);
            }
        }
        due
    }

    /// The request went to another resolver: forget it (`:181-185`).
    pub fn settle(&mut self, id: i32) -> bool {
        self.held.remove(&id).is_some()
    }

    /// The request was cancelled: forget it (`:123-130`).
    pub fn abandon(&mut self, id: i32) -> bool {
        self.held.remove(&id).is_some()
    }

    /// `onSystemReset` (`:203-208`): both maps emptied, nothing remembered.
    pub fn reset(&mut self) {
        self.held.clear();
    }

    pub fn holds(&self, id: i32) -> bool {
        self.held.contains_key(&id)
    }

    pub fn tries(&self, id: i32) -> Option<u32> {
        self.held.get(&id).map(Attempt::tries)
    }

    pub fn delay(&self, id: i32) -> Option<i32> {
        self.held.get(&id).map(Attempt::delay)
    }

    pub fn len(&self) -> usize {
        self.held.len()
    }

    pub fn is_empty(&self) -> bool {
        self.held.is_empty()
    }

    /// The blacklist to hand a chain's `skip` for one request
    /// (`StandardRetryingRequestResolver.java:159`): this resolver's own token
    /// once the budget is spent, nothing before that.
    ///
    /// `colony_requests::Chain::pick` takes exactly this list (`chain.rs:319-328`),
    /// so the third park of a request is the last one it can get here.
    pub fn blacklist(&self, id: i32, own: Token) -> Vec<Token> {
        self.held.get(&id).map(|attempt| attempt.blocklist(own)).unwrap_or_default()
    }
}

impl Default for RetryBook {
    fn default() -> RetryBook {
        RetryBook::java()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony_requests::Resolver as Chained;
    use crate::colony_requests::{Chain, Supply, Type};
    use crate::requests::{Requester, State};
    use super::super::attempt::{Ask, Formula, Part, PartKind, Step};

    const HUT: [i32; 3] = [10, 64, 10];
    const SHELF: [i32; 3] = [12, 64, 10];

    fn item(name: &str) -> ItemName {
        ItemName::new(name).expect("a valid name")
    }

    fn ladder() -> ItemName {
        item("minecraft:ladder")
    }

    fn asking(count: u32, at: [i32; 3]) -> Request {
        Request::new(1, ladder(), count, count, Requester::new("minecolonies:blockhutbuilder", at))
            .expect("a non-zero request")
    }

    #[derive(Default)]
    struct At {
        at: [i32; 3],
        stock: u32,
        couriers: u32,
        workers: u32,
        formula: Option<Formula>,
        fulfillable: bool,
        stacks: Vec<(u32, [i32; 3])>,
    }

    impl At {
        fn hut() -> At {
            At { at: HUT, ..At::default() }
        }

        fn warehouse() -> At {
            At { at: HUT, couriers: 1, ..At::default() }
        }
    }

    impl Site for At {
        fn at(&self) -> [i32; 3] {
            self.at
        }

        fn stock(&self, _item: &ItemName) -> u32 {
            self.stock
        }

        fn workers(&self, _job: &str) -> u32 {
            self.workers
        }

        fn couriers(&self) -> u32 {
            self.couriers
        }

        fn formula(&self, _item: &ItemName) -> Option<Formula> {
            self.formula.clone()
        }

        fn fulfillable(&self, _item: &ItemName, _count: u32) -> bool {
            self.fulfillable
        }

        fn stacks(&self, _item: &ItemName) -> Vec<(u32, [i32; 3])> {
            self.stacks.clone()
        }
    }

    fn recipe() -> Formula {
        Formula {
            item: ladder(),
            output: 1,
            output_stack: 16,
            furnace: false,
            parts: vec![Part {
                item: item("minecraft:stick"),
                amount: 7,
                stack: 64,
                kind: PartKind::Plain,
            }],
        }
    }

    #[test]
    fn parking_the_same_request_twice_winds_the_clock_again() {
        let mut book = RetryBook::java();
        assert!(book.is_empty());
        assert_eq!(book.park(7), Ok(()));
        assert_eq!((book.tries(7), book.delay(7)), (Some(1), Some(1200)));
        assert_eq!(book.tick(), Vec::<i32>::new());
        assert_eq!(book.delay(7), Some(1199));
        // A second park, before the clock fired, starts it again (`:109-110`).
        assert_eq!(book.park(7), Ok(()));
        assert_eq!((book.tries(7), book.delay(7)), (Some(2), Some(1200)));
        assert_eq!(book.len(), 1, "one request, one entry");
        assert!(book.holds(7));
        assert!(!book.holds(8));
        assert_eq!(book.tries(8), None);
        assert_eq!(book.delay(8), None);
        assert_eq!(book.budget(), Retries::java());
        assert_eq!(RetryBook::default(), RetryBook::java());
    }

    #[test]
    fn a_tick_hands_back_exactly_the_requests_whose_delay_reached_zero() {
        let mut book = RetryBook::new(Retries::new(3, 3));
        book.park(1).expect("park");
        book.park(2).expect("park");
        assert_eq!(book.tick(), Vec::<i32>::new(), "the first tick of three");
        book.park(3).expect("a later park has its own clock");
        assert_eq!(book.tick(), Vec::<i32>::new(), "the second tick");
        // The first two were parked two ticks earlier, so they fire first; the
        // third request is one behind them.
        assert_eq!(book.tick(), vec![1, 2], "the third tick of the first two");
        assert_eq!(book.tick(), vec![3], "and the third request's own third tick");
        assert_eq!(book.tick(), Vec::<i32>::new(), "an id is handed back once, and never again");
        assert_eq!(book.delay(1), Some(-2), "Java's `== 0` test (`:157`) lets it go past");
    }

    #[test]
    fn a_settled_request_is_forgotten_whichever_way_it_left() {
        let mut book = RetryBook::java();
        book.park(1).expect("park");
        book.park(2).expect("park");
        assert!(book.settle(1), "moved to another resolver");
        assert!(!book.settle(1), "and only once");
        assert!(book.abandon(2), "cancelled");
        assert!(book.is_empty());
        assert_eq!(book.tick(), Vec::<i32>::new());
        let mut fresh = RetryBook::java();
        for _ in 0..3 {
            fresh.park(9).expect("park");
        }
        fresh.reset();
        assert!(fresh.is_empty(), "onSystemReset empties everything (`:203-208`)");
        assert!(fresh.park(9).is_ok(), "and the budget starts again");
    }

    #[test]
    fn the_fourth_park_is_refused_by_the_bound_layer() {
        let mut book = RetryBook::java();
        for _ in 0..3 {
            book.park(4).expect("three parks");
        }
        assert_eq!(
            book.park(4),
            Err(BoundRefusal::TryBudgetSpent { id: 4 }),
            "MAX_RETRIES = 3 (StandardRetryingRequestResolver.java:31)"
        );
        assert_eq!(book.tries(4), Some(3), "a refused park counts nothing");
    }

    #[test]
    fn the_blacklist_the_chain_skips_is_the_books_own() {
        // Three parks is the last try this resolver may have: `:159` puts its own
        // token on the blacklist, and `Chain::pick`'s `skip` is where it goes.
        let own = Token::retrying(1);
        let mut book = RetryBook::java();
        assert_eq!(
            book.blacklist(7, own),
            Vec::<Token>::new(),
            "nothing parked, nothing skipped"
        );
        book.park(7).expect("park");
        assert_eq!(book.blacklist(7, own), Vec::<Token>::new());
        book.park(7).expect("park");
        book.park(7).expect("park");
        assert_eq!(book.blacklist(7, own), vec![own]);

        struct Anything;
        impl Supply for Anything {
            fn can_resolve(&self, _resolver: &Chained) -> bool {
                true
            }
            fn attempt(&self, _resolver: &Chained) -> Option<Vec<i32>> {
                Some(vec![])
            }
            fn metric(&self, _resolver: &Chained) -> i32 {
                0
            }
        }

        let chain = Chain::new(vec![Chained::retrying(1), Chained::player(Token::new(99))]);
        let both = chain.pick(Type::Retryable, &Anything, &[]);
        assert_eq!(both.holder(), Some(own), "50 before 0");
        let skipped = chain.pick(Type::Retryable, &Anything, &book.blacklist(7, own));
        assert_eq!(skipped.holder(), Some(Token::new(99)), "spent, so the player is asked");
    }

    #[test]
    fn every_building_resolver_resolves_without_an_effect() {
        let request = asking(4, HUT);
        let site = At::hut();
        for kind in [
            Kind::Building,
            Kind::Station,
            Kind::Warehouse,
            Kind::WarehouseConcrete,
            Kind::PrivateCraftingRequest,
            Kind::PublicCraftingRequest,
        ] {
            assert_eq!(
                settle(Resolver::for_job(kind, "baker"), &request, &site),
                Settle::Resolved { effect: Effect::Nothing },
                "{}",
                kind.java()
            );
        }
    }

    #[test]
    fn a_delivery_is_queued_or_cancelled_by_name() {
        let request = asking(1, HUT);
        assert_eq!(
            settle(Resolver::new(Kind::Delivery), &request, &At::warehouse()),
            Settle::Resolved { effect: Effect::Enqueue }
        );
        assert_eq!(
            settle(Resolver::new(Kind::Pickup), &request, &At::hut()),
            Settle::Cancelled { why: Refusal::NoCourier { at: HUT } },
            "Java returns silently here (`DeliverymenRequestResolver.java:106-109`)"
        );
    }

    #[test]
    fn a_public_craft_is_handed_to_a_worker_and_a_private_one_is_made_in_place() {
        let request = asking(3, HUT);
        let busy = At { workers: 1, formula: Some(recipe()), fulfillable: true, ..At::hut() };
        assert_eq!(
            settle(Resolver::for_job(Kind::PublicCraftingProduction, "baker"), &request, &busy),
            Settle::Resolved { effect: Effect::HandToWorker }
        );
        assert_eq!(
            settle(Resolver::for_job(Kind::PrivateCraftingProduction, "baker"), &request, &busy),
            Settle::Resolved { effect: Effect::Craft { executions: 3 } }
        );
        assert_eq!(
            settle(Resolver::for_job(Kind::PublicCraftingProduction, "baker"), &request, &At::hut()),
            Settle::Cancelled { why: Refusal::NoWorker { job: "baker".to_owned() } },
            "PublicWorkerCraftingProductionResolver.java:210-215 cancels it"
        );
    }

    #[test]
    fn a_private_craft_fails_when_the_recipe_or_the_materials_are_gone() {
        let request = asking(2, HUT);
        assert_eq!(
            settle(Resolver::for_job(Kind::PrivateCraftingProduction, "baker"), &request, &At::hut()),
            Settle::Cancelled { why: Refusal::NoRecipe { item: "minecraft:ladder".to_owned() } },
            "PrivateWorkerCraftingProductionResolver.java:78-85"
        );
        let no_materials = At { workers: 1, formula: Some(recipe()), ..At::hut() };
        assert_eq!(
            settle(
                Resolver::for_job(Kind::PrivateCraftingProduction, "baker"),
                &request,
                &no_materials
            ),
            Settle::Cancelled {
                why: Refusal::NotFulfillable { item: "minecraft:ladder".to_owned(), count: 2 }
            }
        );
        assert_eq!(
            settle(Resolver::new(Kind::PrivateCraftingProduction), &request, &no_materials),
            Settle::Cancelled { why: Refusal::NoJob }
        );
    }

    #[test]
    fn the_player_holds_it_and_the_retrying_resolver_parks_it() {
        let request = asking(1, HUT);
        assert_eq!(
            settle(Resolver::new(Kind::Player), &request, &At::hut()),
            Settle::Resolved { effect: Effect::Hold }
        );
        let parked = settle(Resolver::new(Kind::Retrying), &request, &At::hut());
        assert_eq!(parked, Settle::Resolved { effect: Effect::Park });
        assert_eq!(parked.effect(), Some(Effect::Park));
        assert_eq!(parked.refusal(), None);
        let refused = settle(Resolver::new(Kind::Pickup), &request, &At::hut());
        assert_eq!(refused.effect(), None);
        assert!(refused.refusal().is_some());
    }

    #[test]
    fn a_warehouse_follows_up_with_one_delivery_per_shelf_up_to_the_count() {
        let request = asking(20, HUT);
        let site = At { stacks: vec![(16, SHELF), (16, [13, 64, 10])], ..At::warehouse() };
        let deliveries = followup(Resolver::new(Kind::Warehouse), &request, &site);
        assert_eq!(deliveries.len(), 2, "16 then the 4 that were still missing");
        assert_eq!((deliveries[0].count, deliveries[1].count), (16, 4));
        assert_eq!(deliveries[0].from, SHELF);
        assert_eq!(deliveries[0].to, HUT);
        assert_eq!(deliveries[0].item, ladder());
        assert_eq!(deliveries[0].priority, DELIVERY_PRIORITY);
        assert!(deliveries.iter().all(|delivery| delivery.priority == 13));
        // Nothing on the shelves, nothing to file — and the same for a kind that
        // never files a follow-up.
        assert!(followup(Resolver::new(Kind::Warehouse), &request, &At::warehouse()).is_empty());
        assert!(followup(Resolver::new(Kind::Building), &request, &site).is_empty());
    }

    #[test]
    fn a_public_craft_delivers_to_the_parent_unless_it_asked_here() {
        let request = asking(20, HUT);
        let site = At { at: SHELF, workers: 1, formula: Some(recipe()), ..At::default() };
        let deliveries = followup(
            Resolver::for_job(Kind::PublicCraftingProduction, "baker"),
            &request,
            &site,
        );
        assert_eq!(deliveries.len(), 2, "20 items at 16 per stack");
        assert_eq!((deliveries[0].count, deliveries[1].count), (16, 4));
        assert_eq!((deliveries[0].from, deliveries[0].to), (SHELF, HUT));
        // Asked from where it is made: nothing to carry
        // (`PublicWorkerCraftingProductionResolver.java:350-353`).
        let here = At { at: HUT, workers: 1, formula: Some(recipe()), ..At::default() };
        assert!(followup(
            Resolver::for_job(Kind::PublicCraftingProduction, "baker"),
            &request,
            &here
        )
        .is_empty());
        // A private craft never leaves the building.
        assert!(followup(
            Resolver::for_job(Kind::PrivateCraftingProduction, "baker"),
            &request,
            &site
        )
        .is_empty());
    }

    #[test]
    fn the_whole_step_from_attempt_to_settle_and_the_state_it_asks_for() {
        let mut request = asking(4, HUT);
        request.assign(HUT).expect("a fresh request can be assigned");
        // A hut holding two of four asks for the two that are missing, and stops
        // there: the chain asks the next resolver only if this one refused.
        let step = Resolver::new(Kind::Building).attempt(&request, &At { stock: 2, ..At::hut() });
        assert_eq!(step, Step::Needs(vec![Ask::new(ladder(), 2, 2)]));
        // A warehouse that has them queues a delivery instead.
        let site = At { stacks: vec![(4, SHELF)], ..At::warehouse() };
        assert_eq!(
            settle(Resolver::new(Kind::Delivery), &request, &site),
            Settle::Resolved { effect: Effect::Enqueue }
        );
        let deliveries = followup(Resolver::new(Kind::Warehouse), &request, &site);
        assert_eq!(deliveries.len(), 1);
        assert_eq!((deliveries[0].count, deliveries[0].from), (4, SHELF));
        // None of that moved the request's own state: `colony_requests::transition`
        // owns the moves, this file only says which work goes with them.
        assert_eq!(request.state(), State::Assigned);
    }
}
