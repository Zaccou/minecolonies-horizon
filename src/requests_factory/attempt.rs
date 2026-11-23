//! What a resolver answers when it is the one that was asked: children to file,
//! "resolve now", or a named refusal.
//!
//! Java reference: `api/.../resolver/IRequestResolver.java:44-58`
//! (`attemptResolveRequest`: `null` = "not me after all", `List.of()` = "resolve
//! now", a token list = "satisfy these first"); `resolvers/BuildingRequestResolver.java:96-133`
//! (hut remainder), `resolvers/StationRequestResolver.java:32-110`,
//! `resolvers/core/AbstractWarehouseRequestResolver.java:71-130` (warehouse sum),
//! `resolvers/WarehouseRequestResolver.java:30-36` +
//! `resolvers/WarehouseConcreteRequestResolver.java:29-64` (which half answers
//! what), `resolvers/DeliverymenRequestResolver.java:37-94`,
//! `resolvers/core/AbstractCraftingRequestResolver.java:292-550` (craft gate and
//! batch split), `resolvers/core/AbstractCraftingProductionResolver.java:92-196`
//! (production gate and material list).
//!
//! Three answers, three [`Step`] variants, one [`Refusal`] — a `null` and an empty
//! list are not the same thing and Java's caller is the only place that tells them
//! apart.
//!
//! **The count means two different things, and both are Java's.** A crafting
//! *request* resolver is asked for goods: `createRequestsForRecipe` divides the
//! item count by the recipe's output and files children counted in **executions**
//! (`:511-547`). A crafting *production* resolver is handed one of those
//! children, so its count is already executions, and it multiplies each ingredient
//! by it (`:161-189`). [`batches`] is the first, [`materials`] the second.
//!
//! **What the caller must answer.** Java looks everything up through the manager;
//! [`Site`] is that lookup with the game taken out, as
//! `requests::resolver::Candidate` (`src/requests/resolver.rs:82-116`) and
//! `colony_requests::factories::Site` (`factories/mod.rs:343-350`) already do.
//! A test overrides only the fact it is about.

use crate::colony_requests::{creates_cycle, Wanted};
use crate::inventory::ItemName;
use crate::requests::Request;

use super::kinds::{Audience, Kind, Shape};
use super::Refusal;

/// One of the twelve resolvers, as this file needs it: the class, and — for the
/// four crafting kinds — the `JobEntry` its factory read from `context[0]`
/// (`PrivateWorkerCraftingRequestResolverFactory.java:48`).
///
/// Not to be confused with `colony_requests::chain::Resolver`, which is the same
/// resolver as the *order* needs it (a token, a tier, a type, a position)
/// (`chain.rs:122-194`). Two views of one thing, kept apart so neither grows a
/// field the other does not want.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Resolver<'a> {
    kind: Kind,
    job: Option<&'a str>,
}

impl<'a> Resolver<'a> {
    /// A resolver of a kind that carries no job — the ten non-crafting ones.
    pub fn new(kind: Kind) -> Resolver<'a> {
        Resolver { kind, job: None }
    }

    /// A crafting resolver, for `job` — the `JobEntry` the factory takes from
    /// `context[0]` (`PublicWorkerCraftingProductionResolverFactory.java:48`).
    pub fn for_job(kind: Kind, job: &'a str) -> Resolver<'a> {
        Resolver { kind, job: Some(job) }
    }

    pub fn kind(self) -> Kind {
        self.kind
    }

    /// The job this resolver was built for. `None` on a crafting kind is
    /// [`Refusal::NoJob`] — Java's `isValid()` answering false
    /// (`AbstractCraftingRequestResolver.java:581-585`).
    pub fn job(self) -> Option<&'a str> {
        self.job
    }

    /// `attemptResolveRequest` for this resolver — what it answers when the chain
    /// has already established that it may
    /// (`canResolveRequest`, which is `colony_requests::factories`' business).
    pub fn attempt(self, request: &Request, site: &dyn Site) -> Step {
        match self.kind {
            Kind::Building => own_hut(request, site),
            Kind::Station => station(request, site),
            Kind::Warehouse => store(request, site, Shape::Loose),
            Kind::WarehouseConcrete => store(request, site, Shape::Concrete),
            Kind::Delivery | Kind::Pickup => courier(request, site),
            Kind::PrivateCraftingRequest | Kind::PublicCraftingRequest => {
                self.craft_goods(request, site)
            }
            Kind::PrivateCraftingProduction | Kind::PublicCraftingProduction => {
                self.craft_production(request, site)
            }
            // `StandardPlayerRequestResolver.attemptResolveRequest:84-94` answers
            // `Lists.newArrayList()` whenever `canResolveRequest` held, and
            // `StandardRetryingRequestResolver.attemptResolveRequest:99-104`
            // answers `ImmutableList.of()` unconditionally: both say "no
            // requirement, take it".
            Kind::Player | Kind::Retrying => Step::Satisfied,
        }
    }

    /// The crafting *request* resolvers: the goods, then the craft that makes
    /// them (`AbstractCraftingRequestResolver.java:292-362`, `:447-550`).
    fn craft_goods(self, request: &Request, site: &dyn Site) -> Step {
        let audience = self.kind.audience().unwrap_or(Audience::Private);
        // `isPublicCrafter || requesterLocation.equals(getLocation())` — a private
        // crafter only answers its own building's need
        // (`AbstractCraftingRequestResolver.java:293-306`).
        if audience == Audience::Private && site.at() != request.requester().at {
            return Step::Refused(Refusal::WrongBuilding {
                requester: request.requester().at,
                site: site.at(),
            });
        }
        let job = match self.job {
            Some(job) => job,
            None => return Step::Refused(Refusal::NoJob),
        };
        // `building.getBuildingLevel() <= 0` (`:318-323`).
        if site.level() <= 0 {
            return Step::Refused(Refusal::NoLevel { level: site.level() });
        }
        // `hasModuleForJob` — a worker module for this job **with somebody
        // assigned** (`:319-323`, `:371-382`).
        if site.workers(job) == 0 {
            return Step::Refused(Refusal::NoWorker { job: job.to_owned() });
        }
        let formula = match site.formula(request.item()) {
            Some(formula) => formula,
            None => {
                return Step::Refused(Refusal::NoRecipe {
                    item: request.item().as_str().to_owned(),
                })
            }
        };
        // `(!isFood || recipe.getIntermediate() != Blocks.FURNACE)` — a generic
        // food request may not be answered by a smelting recipe (`:330-336`) — and
        // a private crafter cannot work at a furnace at all
        // (`PrivateWorkerCraftingRequestResolver.canBuildingCraftRecipe:208-212`).
        if formula.furnace && (site.is_food() || audience == Audience::Private) {
            return Step::Refused(Refusal::NeedsFurnace {
                item: request.item().as_str().to_owned(),
            });
        }
        // `createsCraftingCycle(manager, request, request.getRequest(), request)`
        // (`:325`): the third argument is the request itself, which is why the
        // target may not be compared with its own level of the chain.
        let here = Wanted::new(request.item().clone(), request.count());
        if creates_cycle(&here, &here, true, &site.ancestors()) {
            return Step::Refused(Refusal::CraftingCycle {
                item: request.item().as_str().to_owned(),
            });
        }
        match batches(&formula, request.count(), request.min_count(), site.slots()) {
            // `while (recipeExecutionsCount > 0)` with nothing to do is the empty
            // list, i.e. "resolve now" (`:541-549`).
            Ok(asks) if asks.is_empty() => Step::Satisfied,
            Ok(asks) => Step::Needs(asks),
            Err(why) => Step::Refused(why),
        }
    }

    /// The crafting *production* resolvers: one of the children a request
    /// resolver filed, made in the building that was handed it
    /// (`AbstractCraftingProductionResolver.java:80-196`).
    fn craft_production(self, request: &Request, site: &dyn Site) -> Step {
        // `requesterLocation.equals(getLocation())` (`:81-90`): a production
        // resolver only makes what its own building asked for.
        if site.at() != request.requester().at {
            return Step::Refused(Refusal::WrongBuilding {
                requester: request.requester().at,
                site: site.at(),
            });
        }
        let audience = self.kind.audience().unwrap_or(Audience::Private);
        let job = match self.job {
            Some(job) => job,
            None => return Step::Refused(Refusal::NoJob),
        };
        // `canBuildingCraftStack` — a crafter must be assigned
        // (`PublicWorkerCraftingProductionResolver.java:154-166`).
        if site.workers(job) == 0 {
            return Step::Refused(Refusal::NoWorker { job: job.to_owned() });
        }
        let formula = match site.formula(request.item()) {
            Some(formula) => formula,
            // `craftableCrafting == null` (`:139-143`).
            None => {
                return Step::Refused(Refusal::NoRecipe {
                    item: request.item().as_str().to_owned(),
                })
            }
        };
        if formula.furnace && audience == Audience::Private {
            return Step::Refused(Refusal::NeedsFurnace {
                item: request.item().as_str().to_owned(),
            });
        }
        // `getFirstFulfillableRecipe(...) != null` → `ImmutableList.of()`
        // (`:133-137`): the building already holds everything, so there is nothing
        // to ask for.
        if site.fulfillable(request.item(), request.count()) {
            return Step::Satisfied;
        }
        match materials(&formula, request.count(), request.min_count()) {
            Ok(asks) if asks.is_empty() => Step::Satisfied,
            Ok(asks) => Step::Needs(asks),
            Err(why) => Step::Refused(why),
        }
    }
}

/// What one resolver answered.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: Java's three answers, one variant each
pub enum Step {
    /// `List.of()` — the request can be resolved right now, with no child.
    Satisfied,
    /// A non-empty list of children: these must exist and be served first.
    Needs(Vec<Ask>),
    /// `null` — this resolver cannot do it, and says why. Java has no reason.
    Refused(Refusal),
}

impl Step {
    /// The children this step asks for; empty for both other variants.
    pub fn asks(&self) -> &[Ask] {
        match self {
            Step::Needs(asks) => asks,
            Step::Satisfied | Step::Refused(_) => &[],
        }
    }

    pub fn is_satisfied(&self) -> bool {
        matches!(self, Step::Satisfied)
    }
}

/// A child request a resolver wants served first.
///
/// `count` and `min_count` are in the unit the caller must interpret: **items**
/// for a remainder or a material list, **recipe executions** for a crafting
/// request's batch (`AbstractCraftingRequestResolver.java:544`). Java's child is
/// a `Stack`, a `MinimumStack` or a `PublicCrafting`/`PrivateCrafting`, and that
/// class is what says which; the port's `Request` carries no requestable type
/// (`factories/mod.rs:80-95`), so the unit is the caller's to remember.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub item: ItemName,
    pub count: u32,
    pub min_count: u32,
}

impl Ask {
    pub fn new(item: ItemName, count: u32, min_count: u32) -> Ask {
        Ask { item, count, min_count: min_count.min(count) }
    }
}

/// A recipe, as a resolver reads it: what one execution makes, and out of what.
///
/// The port's own `crafting::CrafterRecipe` (`src/crafting/crafter.rs:142-179`)
/// is the file's model and keeps the inputs as parsed `Input`s; what a resolver
/// needs is different in two ways, and this is that projection rather than a
/// second recipe model: the **stack size** of each item (a vanilla registry fact
/// the port has no table for) and the **role** an ingredient plays in the batch
/// sum. `CrafterRecipe::cleaned_inputs` returns `(item, amount)` and nothing else
/// (`crafter.rs:402-420`), so the role and the stack size have to come from
/// whoever holds the item registry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Formula {
    /// What one execution makes — `recipe.getPrimaryOutput()`.
    pub item: ItemName,
    /// `getPrimaryOutput().getCount()`: how many items one execution makes.
    pub output: u32,
    /// `getPrimaryOutput().getMaxStackSize()`, which only the batch sum reads.
    pub output_stack: u32,
    /// `getIntermediate() == Blocks.FURNACE`
    /// (`AbstractCraftingRequestResolver.java:336`).
    pub furnace: bool,
    /// `getCleanedInput()`, in the recipe's own order.
    pub parts: Vec<Part>,
}

/// One ingredient of a [`Formula`], and how it is counted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub item: ItemName,
    /// Per execution, except for a [`PartKind::Tool`], where it is the
    /// durability an undamaged tool starts with
    /// (`AbstractCraftingProductionResolver.java:175`).
    pub amount: u32,
    /// The item's max stack size, for the batch sum
    /// (`AbstractCraftingRequestResolver.java:529`).
    pub stack: u32,
    pub kind: PartKind,
}

/// How an ingredient enters the two sums.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: Java's four branches, in the order it tests them
pub enum PartKind {
    /// An ordinary ingredient: `amount × executions`, and a count of stacks by
    /// division (`AbstractCraftingProductionResolver.java:182-185`).
    Plain,
    /// An item the recipe also produces, so one is enough however many
    /// executions run (`:168-172`) — and one slot in the batch sum
    /// (`AbstractCraftingRequestResolver.java:523-526`).
    Secondary,
    /// A tool the worker must hold: how many are needed is
    /// `ceil(executions / durability)` for a damageable one (`:173-177`), and the
    /// amount itself otherwise.
    Tool { durability: u32 },
    /// A container the ingredient comes in — one per ingredient amount, whatever
    /// the recipe count (`:178-181`).
    Container,
}

/// One place a resolver stands, as the resolver reads it.
///
/// Everything defaulted here is "a plain, level-one hut with no stock and no
/// worker", so a test states only the fact it is about. The three methods with no
/// default — [`Site::at`], [`Site::stock`], [`Site::workers`] — are the three no
/// rule can be stated without.
pub trait Site {
    /// Where the resolver stands. `ILocation`'s in-dimension position.
    fn at(&self) -> [i32; 3];

    /// How many of `item` this building holds — `getCountFromBuilding`
    /// (`BuildingRequestResolver.java:104`), after `reservedStacksExcluding`
    /// has taken away what other requests already claimed (`:105-112`).
    ///
    /// Java subtracts the reservations *after* the `canResolveForBuilding`
    /// pre-check (`:93`), so the attempt can come back short after the check
    /// passed; that is exactly what the "ask for the remainder" branch is for.
    fn stock(&self, item: &ItemName) -> u32;

    /// How many citizens of `job` are assigned here.
    ///
    /// `hasModuleForJob` demands a `WorkerBuildingModule` for the resolver's own
    /// job **and** `hasAssignedCitizen()` (`AbstractCraftingRequestResolver.java:371-382`);
    /// `canBuildingCraftStack` demands a crafter among the assigned
    /// (`PublicWorkerCraftingProductionResolver.java:161-165`). Both are this
    /// number being non-zero.
    fn workers(&self, job: &str) -> u32;

    /// The building's level; `1` is the default because most rules do not read it
    /// and a level-zero default would refuse everything in a test about something
    /// else. The one rule that does read it refuses `<= 0`
    /// (`AbstractCraftingRequestResolver.java:318`).
    fn level(&self) -> i32 {
        1
    }

    /// `building instanceof BuildingWareHouse` — the test
    /// `BuildingRequestResolver.canResolveForBuilding` opens with (`:60-63`) and
    /// the one the deliveryman resolvers demand the other way round
    /// (`DeliverymenRequestResolver.java:63-66`).
    fn is_warehouse(&self) -> bool {
        false
    }

    /// Whether the **requester** is a warehouse other than this one —
    /// `DeliverymenRequestResolver.java:45-49` refuses to carry a warehouse's own
    /// delivery, and `AbstractWarehouseRequestResolver.java:89-96` refuses to fill
    /// a warehouse's `MinimumStack` from another warehouse's shelves. One fact,
    /// two rules.
    fn requester_is_other_warehouse(&self) -> bool {
        false
    }

    /// Whether one of this building's assigned citizens works somewhere that has
    /// **this** request — `StationRequestResolver.java:49-59` and `:75-91`. A
    /// station is the building a citizen is housed in, not the one it works in.
    fn station_serves(&self) -> bool {
        false
    }

    /// Whether the request is an `IConcreteDeliverable`
    /// (`requestable/IConcreteDeliverable.java:8-16`) — the `instanceof` the two
    /// warehouse resolvers split on. The port's `Request` does not carry its
    /// requestable (`factories/mod.rs:80-95`), so the caller says which it is, as
    /// it already does for the type in `Demand::kind`.
    fn concrete(&self) -> bool {
        false
    }

    /// Whether the request is a generic `Food`
    /// (`requestable/Food.java:25`), the one type the crafting request resolver
    /// treats differently (`AbstractCraftingRequestResolver.java:330`).
    fn is_food(&self) -> bool {
        false
    }

    /// How many of `item` every warehouse of the colony holds together — the sum
    /// `AbstractWarehouseRequestResolver.canResolveRequest` builds across
    /// `getBuildings()` (`:109-121`).
    fn warehouse_stock(&self, _item: &ItemName) -> u32 {
        0
    }

    /// The warehouse's matching stacks, with the position each sits at — what
    /// `getMatchingItemStacksInWarehouse` answers (`TileEntityWareHouse`), and
    /// what a follow-up delivery is addressed from
    /// (`AbstractWarehouseRequestResolver.java:184`, `:260-304`).
    fn stacks(&self, _item: &ItemName) -> Vec<(u32, [i32; 3])> {
        Vec::new()
    }

    /// `wareHouse.getModule(WAREHOUSE_COURIERS).getAssignedCitizen().isEmpty()`
    /// (`DeliverymenRequestResolver.java:69`).
    fn couriers(&self) -> u32 {
        0
    }

    /// The first recipe that makes `item`, as [`Formula`], or `None` — Java's
    /// `module.getFirstRecipe(predicate)` (`AbstractCraftingRequestResolver.java:333`,
    /// `:478`).
    fn formula(&self, _item: &ItemName) -> Option<Formula> {
        None
    }

    /// Whether the building can already fulfil `count` of `item` from its own
    /// stock and recipe — `module.getFirstFulfillableRecipe(..., count, true)`
    /// (`AbstractCraftingProductionResolver.java:133`).
    fn fulfillable(&self, _item: &ItemName, _count: u32) -> bool {
        false
    }

    /// The request's ancestors, nearest first, for the crafting-loop walk —
    /// Java reaches them through `manager.getRequestForToken(parent)`
    /// (`AbstractCraftingRequestResolver.java:430-435`), the port takes the slice
    /// (`chain.rs:405-412`).
    fn ancestors(&self) -> Vec<Wanted> {
        Vec::new()
    }

    /// `27 + extraSlots` — the citizen's inventory rows,
    /// `CITIZEN_INV_SLOTS` research included (`AbstractCraftingRequestResolver.java:508-509`).
    /// The batch sum keeps one slot per row free, so 27 becomes 24; see [`batches`].
    fn slots(&self) -> u32 {
        27
    }
}

/// The building that asked, answering from its own stock
/// (`BuildingRequestResolver.java:96-133`).
fn own_hut(request: &Request, site: &dyn Site) -> Step {
    // `if (building instanceof BuildingWareHouse) return false` (`:60-63`), and
    // `AbstractBuildingDependentRequestResolver.canResolveRequest:33-37`: this
    // resolver only answers the requests of the building it stands in.
    if site.is_warehouse() || site.at() != request.requester().at {
        return Step::Refused(Refusal::WrongBuilding {
            requester: request.requester().at,
            site: site.at(),
        });
    }
    remainder(request, site)
}

/// The station: a building whose citizens work somewhere else
/// (`StationRequestResolver.java:32-110`).
fn station(request: &Request, site: &dyn Site) -> Step {
    // `:65-73` — a warehouse, a building that already holds a request for its own
    // citizen, a building with a `WorkerBuildingModule` (that is a workplace) or
    // one that assigns nobody is not a station.
    if site.is_warehouse() || !site.station_serves() {
        return Step::Refused(Refusal::NoStationWorker);
    }
    // Past the gate the rest is the building resolver's own attempt, which
    // `StationRequestResolver` inherits (`:25`) — so a station that holds one of
    // the items still asks for the remainder.
    remainder(request, site)
}

/// The tail both building-shaped resolvers share, once their own gate has passed.
///
/// Three branches, in Java's order: nothing at all is `null` (`:114-118`), enough
/// is the empty list (`:120-128`), and a shortfall is a child for exactly the
/// missing count (`:130-132`).
fn remainder(request: &Request, site: &dyn Site) -> Step {
    let available = site.stock(request.item());
    if available == 0 {
        // "Most likely the reserved amount consumed everything. Backtrack." —
        // `:114-118`.
        return Step::Refused(Refusal::NothingHeld {
            item: request.item().as_str().to_owned(),
        });
    }
    // `totalAvailable >= totalRequested` (`:120`) or
    // `totalAvailable >= getMinimumCount()` (`:125`): the second is the live one,
    // since `Request` keeps `min_count <= count` (`requests/request.rs:159`).
    if available >= request.count() || available >= request.min_count() {
        return Step::Satisfied;
    }
    let missing = request.count() - available;
    Step::Needs(vec![Ask::new(request.item().clone(), missing, missing)])
}

/// A warehouse filling a deliverable (`AbstractWarehouseRequestResolver.java:71-130`).
fn store(request: &Request, site: &dyn Site, shape: Shape) -> Step {
    // `requestToCheck.getRequester().getLocation().equals(getLocation())` —
    // "Don't fulfill its own requests" (`:74-78`).
    if site.at() == request.requester().at {
        return Step::Refused(Refusal::OwnRequest);
    }
    if !site.is_warehouse() {
        return Step::Refused(Refusal::NotAStore { at: site.at() });
    }
    // A warehouse does not fill another warehouse's `MinimumStack` (`:89-96`).
    if site.requester_is_other_warehouse() {
        return Step::Refused(Refusal::OtherWarehouse);
    }
    // The two halves of the pair, each answering zero for the other's request:
    // `WarehouseRequestResolver.java:31-35` and
    // `WarehouseConcreteRequestResolver.java:30-33`. A count of zero is what the
    // `:103-107` test sees, so it is the same refusal.
    let asked = if site.concrete() { Shape::Concrete } else { Shape::Loose };
    if asked != shape {
        return Step::Refused(Refusal::NothingHeld {
            item: request.item().as_str().to_owned(),
        });
    }
    let total = site.warehouse_stock(request.item());
    if total == 0 {
        return Step::Refused(Refusal::NothingHeld {
            item: request.item().as_str().to_owned(),
        });
    }
    // `:116` returns true at the full count, `:122` at the minimum.
    if total >= request.count() || total >= request.min_count() {
        return Step::Satisfied;
    }
    let missing = request.count() - total;
    Step::Needs(vec![Ask::new(request.item().clone(), missing, missing)])
}

/// A delivery or a pickup: carried by a courier, never made (`DeliverymenRequestResolver.java:37-94`).
fn courier(_request: &Request, site: &dyn Site) -> Step {
    // `DeliveryRequestResolver.canResolveRequest:28-31` and
    // `PickupRequestResolver.canResolveRequest:39-45` both look their location up
    // as an `IWareHouse` and answer false when it is not one.
    if !site.is_warehouse() {
        return Step::Refused(Refusal::NotAStore { at: site.at() });
    }
    // `:45-49` — the requester is a warehouse, and not this one.
    if site.requester_is_other_warehouse() {
        return Step::Refused(Refusal::OtherWarehouse);
    }
    // `hasCouriers` (`:57-70`), asked again by `attemptResolveRequest` (`:88`):
    // with nobody assigned there is nobody to carry it.
    if site.couriers() == 0 {
        return Step::Refused(Refusal::NoCourier { at: site.at() });
    }
    Step::Satisfied
}

/// The batch split of a crafting request (`AbstractCraftingRequestResolver.java:498-550`).
///
/// `count` is the number of **items** the colony wants, `slots` the crafter's
/// inventory size. The children are counted in **executions**, and each one is
/// capped so the ingredients for it fit in the worker's inventory: one slot per
/// row is kept free, which is Java's `(27 + extra) - (27 + extra) % 8`
/// (`:509`).
///
/// **Two loops in Java have no guard, and this one refuses instead.**
///
/// * The slot loop (`:517-538`) shrinks `batchSize` by the ratio it overshot and
///   stops when the batch fits. With an inventory under one row, `maxSlots` is
///   `0`, and the first branch of an ingredient that is also a secondary output
///   adds one slot **whatever the batch size** (`:523-526`) — so `stacksNeeded`
///   stays above `maxSlots` and the loop spins forever. [`Refusal::NoRoom`] is
///   that state, named.
/// * The request loop (`:542-547`) subtracts `batchSize`, not the size actually
///   asked for. A batch that shrank to zero would file a request for zero
///   executions and never advance. [`Refusal::NoRoom`] again.
pub fn batches(
    formula: &Formula,
    count: u32,
    min_count: u32,
    slots: u32,
) -> Result<Vec<Ask>, Refusal> {
    // `:511-512` — `(int) Math.ceil((double) count / requestStack.getCount())`.
    // A recipe that makes nothing per execution cannot be batched at all; Java
    // divides by zero and gets a `double` infinity, which `(int)` turns into
    // `Integer.MAX_VALUE`. Refusing is the port's answer, and it is a real one:
    // `result` is `None` for a loot-table recipe (`crafting/crafter.rs:151-156`).
    if formula.output == 0 {
        return Err(Refusal::NoRecipe { item: formula.item.as_str().to_owned() });
    }
    if count == 0 {
        return Ok(Vec::new());
    }
    let max_slots = (slots - slots % 8) as i64;
    let executions = ceil_div(count, formula.output);
    let min_executions = ceil_div(min_count, formula.output);
    let mut batch = executions;
    let mut total_slots = i64::MAX;

    while total_slots > max_slots {
        let needed = slots_needed(formula, batch);
        if needed > max_slots {
            // `:535` — `Math.floor(batchSize * (maxSlots / stacksNeeded))`.
            let shrunk = (i64::from(batch) * max_slots) / needed;
            if shrunk < 1 || shrunk >= i64::from(batch) {
                return Err(Refusal::NoRoom {
                    needed: u32::try_from(needed).unwrap_or(u32::MAX),
                    room: u32::try_from(max_slots).unwrap_or(0),
                });
            }
            batch = u32::try_from(shrunk).unwrap_or(1);
        }
        total_slots = total_slots.min(needed);
    }

    let mut asks = Vec::new();
    let mut left = executions;
    let mut min_left = min_executions;
    while left > 0 {
        let asked = batch.min(left);
        // `:544` — `Math.max(1, Math.min(batchSize, minRecipeExecutionsCount))`: a
        // child is never satisfied by nothing.
        let floor = batch.min(min_left).max(1);
        asks.push(Ask::new(formula.item.clone(), asked, floor));
        left -= asked;
        // `:546` — the minimum follows the same schedule as the total.
        min_left = if min_left > batch { min_left - batch } else { 0 };
    }
    Ok(asks)
}

/// What one execution of `formula`, `batch` times over, needs in slots —
/// `AbstractCraftingRequestResolver.java:518-531`.
fn slots_needed(formula: &Formula, batch: u32) -> i64 {
    let made = i64::from(formula.output) * i64::from(batch);
    let mut needed = ceil_div_i64(made, i64::from(formula.output_stack.max(1)));
    for part in &formula.parts {
        match part.kind {
            // `:523-526` — an ingredient that is also an output takes one slot
            // whenever it is needed at all.
            PartKind::Secondary => needed += 1,
            // `:527-530` — everything else, a tool or a container included: Java
            // sends them down this branch too, because the test above only looks
            // at the secondary outputs.
            PartKind::Plain | PartKind::Tool { .. } | PartKind::Container => {
                let wanted = i64::from(part.amount) * i64::from(batch);
                needed += ceil_div_i64(wanted, i64::from(part.stack.max(1)));
            }
        }
    }
    needed
}

/// The material list of a crafting production request
/// (`AbstractCraftingProductionResolver.java:154-189`).
///
/// `executions` is this request's own count, which for a `PublicCrafting` or
/// `PrivateCrafting` is already in executions — see the module note. Four cases,
/// in Java's order: an ingredient the recipe also produces is asked for once; a
/// tool is asked for `ceil(executions / durability)`; a container once per
/// ingredient amount; and everything else multiplied by the executions.
pub fn materials(
    formula: &Formula,
    executions: u32,
    min_executions: u32,
) -> Result<Vec<Ask>, Refusal> {
    let mut asks = Vec::new();
    for part in &formula.parts {
        let (count, min_count) = match part.kind {
            PartKind::Secondary | PartKind::Container => (part.amount, part.amount),
            PartKind::Tool { durability } => {
                // `:175` — `Math.ceil((double) count / ingredient.getRemainingDurablityValue())`.
                // A tool with no durability left is not a tool; Java divides by
                // zero and gets infinity, then `(int)` clamps it to
                // `Integer.MAX_VALUE` and asks for two billion pickaxes.
                if durability == 0 {
                    return Err(Refusal::WrongTool { tool: part.item.as_str().to_owned() });
                }
                let needed = ceil_div(executions, durability);
                (needed.max(1), needed.max(1))
            }
            PartKind::Plain => {
                let total = part.amount.saturating_mul(executions);
                let floor = part.amount.saturating_mul(min_executions);
                (total, floor)
            }
        };
        if count == 0 {
            continue;
        }
        asks.push(Ask::new(part.item.clone(), count, min_count));
    }
    Ok(asks)
}

/// `ceil(value / by)`, saturating: a request for more than an `i32` of anything is
/// a corrupt save, not a panic.
fn ceil_div(value: u32, by: u32) -> u32 {
    if by == 0 {
        return value;
    }
    value / by + u32::from(value % by != 0)
}

fn ceil_div_i64(value: i64, by: i64) -> i64 {
    if by == 0 {
        return value;
    }
    value / by + i64::from(value % by != 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::requests::Requester;

    const HUT: [i32; 3] = [10, 64, 10];
    const OTHER: [i32; 3] = [20, 64, 10];

    fn item(name: &str) -> ItemName {
        ItemName::new(name).expect("a valid name")
    }

    fn ladder() -> ItemName {
        item("minecraft:ladder")
    }

    fn asking(count: u32, min_count: u32, at: [i32; 3]) -> Request {
        Request::new(1, ladder(), count, min_count, Requester::new("minecolonies:blockhutbuilder", at))
            .expect("a non-zero request")
    }

    /// A site that answers only what a test sets: every default of [`Site`] is
    /// then exercised by the tests that do not set it.
    #[derive(Default)]
    struct At {
        at: [i32; 3],
        stock: u32,
        workers: u32,
        level: i32,
        warehouse: bool,
        other_warehouse: bool,
        station: bool,
        concrete: bool,
        food: bool,
        warehouse_stock: u32,
        couriers: u32,
        formula: Option<Formula>,
        fulfillable: bool,
        ancestors: Vec<Wanted>,
    }

    impl At {
        fn hut() -> At {
            At { at: HUT, level: 1, ..At::default() }
        }

        fn warehouse() -> At {
            At { at: HUT, level: 1, warehouse: true, couriers: 1, ..At::default() }
        }

        fn holding(mut self, count: u32) -> At {
            self.stock = count;
            self
        }

        fn with_workers(mut self, count: u32) -> At {
            self.workers = count;
            self
        }

        fn with_formula(mut self, formula: Formula) -> At {
            self.formula = Some(formula);
            self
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

        fn level(&self) -> i32 {
            self.level
        }

        fn is_warehouse(&self) -> bool {
            self.warehouse
        }

        fn requester_is_other_warehouse(&self) -> bool {
            self.other_warehouse
        }

        fn station_serves(&self) -> bool {
            self.station
        }

        fn concrete(&self) -> bool {
            self.concrete
        }

        fn is_food(&self) -> bool {
            self.food
        }

        fn warehouse_stock(&self, _item: &ItemName) -> u32 {
            self.warehouse_stock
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

        fn ancestors(&self) -> Vec<Wanted> {
            self.ancestors.clone()
        }
    }

    fn stone() -> ItemName {
        item("minecraft:stone")
    }

    fn recipe(output: u32) -> Formula {
        Formula {
            item: item("minecraft:stone_bricks"),
            output,
            output_stack: 64,
            furnace: false,
            parts: vec![Part { item: stone(), amount: 1, stack: 64, kind: PartKind::Plain }],
        }
    }

    /// A recipe whose output cannot stack, so every execution needs one slot of
    /// its own: the cheapest way to make the 24-slot cap bite.
    fn unstackable() -> Formula {
        Formula { output_stack: 1, ..recipe(1) }
    }

    #[test]
    fn the_hut_that_asked_answers_from_its_own_stock() {
        let request = asking(4, 4, HUT);
        let hut = Resolver::new(Kind::Building);
        assert_eq!(hut.attempt(&request, &At::hut().holding(4)), Step::Satisfied);
        assert_eq!(hut.attempt(&request, &At::hut().holding(9)), Step::Satisfied);
        // Two of four is not nothing: Java asks for the two that are missing
        // (`BuildingRequestResolver.java:130-132`).
        assert_eq!(
            hut.attempt(&request, &At::hut().holding(2)),
            Step::Needs(vec![Ask::new(ladder(), 2, 2)])
        );
        assert_eq!(
            hut.attempt(&request, &At::hut().holding(0)),
            Step::Refused(Refusal::NothingHeld { item: "minecraft:ladder".to_owned() })
        );
    }

    #[test]
    fn a_hut_that_settles_for_less_is_satisfied_at_its_minimum() {
        // `:125` — `totalAvailable >= getMinimumCount()` is enough to resolve now.
        let request = asking(10, 3, HUT);
        assert_eq!(
            Resolver::new(Kind::Building).attempt(&request, &At::hut().holding(3)),
            Step::Satisfied
        );
        assert_eq!(
            Resolver::new(Kind::Building).attempt(&request, &At::hut().holding(2)),
            Step::Needs(vec![Ask::new(ladder(), 8, 8)])
        );
    }

    #[test]
    fn a_hut_never_answers_another_buildings_request_nor_a_warehouses() {
        let elsewhere = asking(4, 4, OTHER);
        assert_eq!(
            Resolver::new(Kind::Building).attempt(&elsewhere, &At::hut().holding(64)),
            Step::Refused(Refusal::WrongBuilding { requester: OTHER, site: HUT })
        );
        let here = asking(4, 4, HUT);
        assert_eq!(
            Resolver::new(Kind::Building).attempt(&here, &At::warehouse().holding(64)),
            Step::Refused(Refusal::WrongBuilding { requester: HUT, site: HUT }),
            "a warehouse answers through its own resolver (`:60-63`)"
        );
    }

    #[test]
    fn the_station_needs_a_citizen_that_works_where_the_request_came_from() {
        let request = asking(4, 4, HUT);
        let station = Resolver::new(Kind::Station);
        assert_eq!(
            station.attempt(&request, &At::hut().holding(4)),
            Step::Refused(Refusal::NoStationWorker)
        );
        let mut serving = At::hut().holding(1);
        serving.station = true;
        // The station's gate is one item (`StationRequestResolver.java:109`), but
        // its attempt is the building's, so a shortfall is still a remainder.
        assert_eq!(station.attempt(&request, &serving), Step::Needs(vec![Ask::new(ladder(), 3, 3)]));
        let mut full = At::hut().holding(4);
        full.station = true;
        assert_eq!(station.attempt(&request, &full), Step::Satisfied);
    }

    #[test]
    fn a_warehouse_sums_every_warehouse_and_never_answers_itself() {
        let request = asking(10, 4, OTHER);
        let mut store = At::warehouse();
        store.warehouse_stock = 10;
        assert_eq!(store.at, HUT);
        assert_eq!(Resolver::new(Kind::Warehouse).attempt(&request, &store), Step::Satisfied);

        let own = asking(10, 4, HUT);
        assert_eq!(
            Resolver::new(Kind::Warehouse).attempt(&own, &store),
            Step::Refused(Refusal::OwnRequest),
            "AbstractWarehouseRequestResolver.java:74-78"
        );

        store.warehouse_stock = 4;
        assert_eq!(
            Resolver::new(Kind::Warehouse).attempt(&request, &store),
            Step::Satisfied,
            "the minimum is enough (`:122`)"
        );
        store.warehouse_stock = 3;
        assert_eq!(
            Resolver::new(Kind::Warehouse).attempt(&request, &store),
            Step::Needs(vec![Ask::new(ladder(), 7, 7)])
        );
        store.warehouse_stock = 0;
        assert_eq!(
            Resolver::new(Kind::Warehouse).attempt(&request, &store),
            Step::Refused(Refusal::NothingHeld { item: "minecraft:ladder".to_owned() })
        );
    }

    #[test]
    fn the_two_warehouse_resolvers_each_ignore_the_others_kind_of_request() {
        let request = asking(4, 4, OTHER);
        let nothing = Step::Refused(Refusal::NothingHeld { item: "minecraft:ladder".to_owned() });

        let mut loose = At::warehouse();
        loose.warehouse_stock = 64;
        assert_eq!(Resolver::new(Kind::Warehouse).attempt(&request, &loose), Step::Satisfied);
        assert_eq!(
            Resolver::new(Kind::WarehouseConcrete).attempt(&request, &loose),
            nothing,
            "WarehouseConcreteRequestResolver.java:30-33 answers zero for a loose deliverable"
        );

        let mut concrete = At::warehouse();
        concrete.warehouse_stock = 64;
        concrete.concrete = true;
        assert_eq!(
            Resolver::new(Kind::WarehouseConcrete).attempt(&request, &concrete),
            Step::Satisfied
        );
        assert_eq!(
            Resolver::new(Kind::Warehouse).attempt(&request, &concrete),
            Step::Refused(Refusal::NothingHeld { item: "minecraft:ladder".to_owned() }),
            "WarehouseRequestResolver.java:31-35 answers zero for a concrete one"
        );
    }

    #[test]
    fn a_warehouse_refuses_another_warehouses_minimum_stack_and_a_non_warehouse() {
        let request = asking(4, 4, OTHER);
        let mut other = At::warehouse();
        other.warehouse_stock = 64;
        other.other_warehouse = true;
        assert_eq!(
            Resolver::new(Kind::Warehouse).attempt(&request, &other),
            Step::Refused(Refusal::OtherWarehouse)
        );
        let mut plain = At::hut();
        plain.warehouse_stock = 64;
        assert_eq!(
            Resolver::new(Kind::Warehouse).attempt(&request, &plain),
            Step::Refused(Refusal::NotAStore { at: HUT })
        );
    }

    #[test]
    fn a_delivery_is_refused_without_a_courier_and_taken_with_one() {
        let request = asking(1, 1, OTHER);
        let delivery = Resolver::new(Kind::Delivery);
        assert_eq!(delivery.attempt(&request, &At::warehouse()), Step::Satisfied);
        assert_eq!(
            delivery.attempt(&request, &At::hut()),
            Step::Refused(Refusal::NotAStore { at: HUT })
        );
        let mut idle = At::warehouse();
        idle.couriers = 0;
        assert_eq!(
            delivery.attempt(&request, &idle),
            Step::Refused(Refusal::NoCourier { at: HUT })
        );
        let mut other_warehouse = At::warehouse();
        other_warehouse.other_warehouse = true;
        assert_eq!(
            delivery.attempt(&request, &other_warehouse),
            Step::Refused(Refusal::OtherWarehouse)
        );
        assert_eq!(
            Resolver::new(Kind::Pickup).attempt(&request, &At::warehouse()),
            Step::Satisfied
        );
    }

    #[test]
    fn a_private_crafter_only_answers_its_own_building_and_a_public_one_anywhere() {
        let elsewhere = asking(4, 4, OTHER);
        let site = At::hut().with_workers(1).with_formula(recipe(1));
        assert_eq!(
            Resolver::for_job(Kind::PrivateCraftingRequest, "baker").attempt(&elsewhere, &site),
            Step::Refused(Refusal::WrongBuilding { requester: OTHER, site: HUT })
        );
        match Resolver::for_job(Kind::PublicCraftingRequest, "baker").attempt(&elsewhere, &site) {
            Step::Needs(asks) => assert_eq!(asks, vec![Ask::new(item("minecraft:stone_bricks"), 4, 4)]),
            other => panic!("a public crafter is asked from anywhere: {other:?}"),
        }
    }

    #[test]
    fn a_crafter_without_a_job_a_level_or_a_worker_is_refused_by_name() {
        let request = asking(1, 1, HUT);
        let ready = At::hut().with_workers(1).with_formula(recipe(1));
        assert_eq!(
            Resolver::new(Kind::PublicCraftingRequest).attempt(&request, &ready),
            Step::Refused(Refusal::NoJob),
            "isValid() is `jobEntry != null` (`:581-585`)"
        );
        assert_eq!(
            Resolver::for_job(Kind::PublicCraftingRequest, "baker")
                .attempt(&request, &At::hut().with_formula(recipe(1))),
            Step::Refused(Refusal::NoWorker { job: "baker".to_owned() })
        );
        let mut no_level = At::hut().with_workers(1).with_formula(recipe(1));
        no_level.level = -1;
        assert_eq!(
            Resolver::for_job(Kind::PublicCraftingRequest, "baker").attempt(&request, &no_level),
            Step::Refused(Refusal::NoLevel { level: -1 })
        );
        assert_eq!(
            Resolver::for_job(Kind::PublicCraftingRequest, "baker")
                .attempt(&request, &At::hut().with_workers(1)),
            Step::Refused(Refusal::NoRecipe { item: "minecraft:ladder".to_owned() })
        );
    }

    #[test]
    fn a_furnace_recipe_is_refused_for_food_and_for_a_private_crafter() {
        let request = asking(1, 1, HUT);
        let furnace = Formula { furnace: true, ..recipe(1) };
        let site = At::hut().with_workers(1).with_formula(furnace.clone());
        let mut food = At::hut().with_workers(1).with_formula(furnace);
        food.food = true;
        let refused = Step::Refused(Refusal::NeedsFurnace { item: "minecraft:ladder".to_owned() });
        assert_eq!(
            Resolver::for_job(Kind::PublicCraftingRequest, "baker").attempt(&request, &food),
            refused,
            "AbstractCraftingRequestResolver.java:330-336"
        );
        assert_eq!(
            Resolver::for_job(Kind::PrivateCraftingRequest, "baker").attempt(&request, &site),
            Step::Refused(Refusal::NeedsFurnace { item: "minecraft:ladder".to_owned() }),
            "PrivateWorkerCraftingRequestResolver.java:208-212"
        );
        // The same recipe is fine for a public crafter answering something else.
        assert!(matches!(
            Resolver::for_job(Kind::PublicCraftingRequest, "baker").attempt(&request, &site),
            Step::Needs(_)
        ));
    }

    #[test]
    fn a_crafting_loop_is_refused_before_any_batch_is_filed() {
        let request = asking(4, 4, HUT);
        let mut site = At::hut().with_workers(1).with_formula(recipe(1));
        site.ancestors = vec![Wanted::new(ladder(), 4)];
        let refused = Step::Refused(Refusal::CraftingCycle { item: "minecraft:ladder".to_owned() });
        assert_eq!(
            Resolver::for_job(Kind::PublicCraftingRequest, "baker").attempt(&request, &site),
            refused
        );
        // An ancestor asking for *more* than this request is progress, not a loop
        // (`chain.rs:426`).
        site.ancestors = vec![Wanted::new(ladder(), 9)];
        assert!(matches!(
            Resolver::for_job(Kind::PublicCraftingRequest, "baker").attempt(&request, &site),
            Step::Needs(_)
        ));
    }

    #[test]
    fn a_crafting_request_asks_in_executions_not_in_items() {
        // 64 items at 4 per execution is 16 executions, and 16 slots of one each
        // still fit in the 24 usable rows (`:509`).
        let request = asking(64, 64, HUT);
        let site = At::hut().with_workers(1).with_formula(recipe(4));
        assert_eq!(
            Resolver::for_job(Kind::PublicCraftingRequest, "baker").attempt(&request, &site),
            Step::Needs(vec![Ask::new(item("minecraft:stone_bricks"), 16, 16)])
        );
    }

    #[test]
    fn the_batch_sum_keeps_one_slot_per_row_free_and_asks_for_everything_once() {
        // An unstackable output needs one slot per execution, so 30 of them do not
        // fit in the 24 usable rows and the batch is capped and repeated.
        let asks = batches(&unstackable(), 30, 30, 27).expect("30 executions fit in batches");
        assert_eq!(asks.iter().map(|ask| ask.count).sum::<u32>(), 30);
        assert!(asks.iter().all(|ask| ask.count <= 24), "24 rows are usable: {asks:?}");
        assert_eq!(asks.iter().map(|ask| ask.count).collect::<Vec<u32>>(), vec![23, 7]);
        assert!(asks.iter().all(|ask| ask.min_count >= 1), "never a minimum of zero");
    }

    #[test]
    fn an_ingredient_that_is_also_an_output_costs_one_slot_whatever_the_batch() {
        let mut with_secondary = unstackable();
        with_secondary.parts.push(Part {
            item: item("minecraft:bucket"),
            amount: 1,
            stack: 1,
            kind: PartKind::Secondary,
        });
        let larger = batches(&unstackable(), 100, 100, 27).expect("no secondary").remove(0);
        let smaller = batches(&with_secondary, 100, 100, 27).expect("a secondary").remove(0);
        assert!(
            smaller.count < larger.count,
            "one more slot taken is one fewer execution per batch: {} vs {}",
            smaller.count,
            larger.count
        );
        let total: u32 = batches(&with_secondary, 100, 100, 27)
            .expect("still batches")
            .iter()
            .map(|ask| ask.count)
            .sum();
        assert_eq!(total, 100);
    }

    #[test]
    fn an_inventory_that_cannot_hold_one_execution_is_refused_not_looped() {
        // Six rows is zero usable rows, and a secondary output still needs one:
        // Java's `while` at `:517` never terminates here.
        let mut formula = recipe(1);
        formula.parts.push(Part {
            item: item("minecraft:bucket"),
            amount: 1,
            stack: 1,
            kind: PartKind::Secondary,
        });
        assert_eq!(
            batches(&formula, 4, 4, 6),
            Err(Refusal::NoRoom { needed: 3, room: 0 })
        );
        // A recipe that makes nothing cannot be batched at all: Java divides by
        // zero and asks for `Integer.MAX_VALUE` executions.
        assert_eq!(
            batches(&recipe(0), 4, 4, 27),
            Err(Refusal::NoRecipe { item: "minecraft:stone_bricks".to_owned() })
        );
        assert_eq!(batches(&recipe(1), 0, 0, 27), Ok(Vec::<Ask>::new()), "nothing to ask");
    }

    #[test]
    fn the_production_resolver_lists_materials_once_per_execution() {
        assert_eq!(
            materials(&recipe(2), 5, 2).expect("a plain ingredient"),
            vec![Ask::new(stone(), 5, 2)]
        );

        let mut with_extras = recipe(1);
        with_extras.parts = vec![
            Part { item: stone(), amount: 2, stack: 64, kind: PartKind::Plain },
            Part { item: item("minecraft:bucket"), amount: 1, stack: 1, kind: PartKind::Secondary },
            Part { item: item("minecraft:water_bucket"), amount: 1, stack: 1, kind: PartKind::Container },
            Part { item: item("minecraft:iron_pickaxe"), amount: 250, stack: 1, kind: PartKind::Tool { durability: 250 } },
        ];
        let counts: Vec<(u32, u32)> = materials(&with_extras, 10, 10)
            .expect("ten executions")
            .iter()
            .map(|ask| (ask.count, ask.min_count))
            .collect();
        assert_eq!(
            counts,
            vec![(20, 20), (1, 1), (1, 1), (1, 1)],
            "plain×executions, one secondary, one container, ceil(10/250) tools"
        );

        // Ten executions of a tool with four uses left is three tools
        // (`AbstractCraftingProductionResolver.java:175`).
        let mut worn = recipe(1);
        worn.parts = vec![Part {
            item: item("minecraft:flint_and_steel"),
            amount: 4,
            stack: 1,
            kind: PartKind::Tool { durability: 4 },
        }];
        assert_eq!(
            materials(&worn, 10, 0).expect("a worn tool"),
            vec![Ask::new(item("minecraft:flint_and_steel"), 3, 3)]
        );
    }

    #[test]
    fn a_tool_with_no_durability_left_is_the_wrong_tool() {
        let mut formula = recipe(1);
        formula.parts = vec![Part {
            item: item("minecraft:iron_pickaxe"),
            amount: 0,
            stack: 1,
            kind: PartKind::Tool { durability: 0 },
        }];
        assert_eq!(
            materials(&formula, 1, 1),
            Err(Refusal::WrongTool { tool: "minecraft:iron_pickaxe".to_owned() })
        );
    }

    #[test]
    fn a_production_resolver_only_makes_what_its_own_building_asked_for() {
        let elsewhere = asking(2, 2, OTHER);
        let site = At::hut().with_workers(1).with_formula(recipe(1));
        let production = Resolver::for_job(Kind::PublicCraftingProduction, "baker");
        assert_eq!(
            production.attempt(&elsewhere, &site),
            Step::Refused(Refusal::WrongBuilding { requester: OTHER, site: HUT })
        );
        let here = asking(2, 2, HUT);
        assert_eq!(
            production.attempt(&here, &site),
            Step::Needs(vec![Ask::new(stone(), 2, 2)])
        );
        // Everything already in the building's stock: nothing to ask
        // (`AbstractCraftingProductionResolver.java:133-137`).
        let mut full = At::hut().with_workers(1).with_formula(recipe(1));
        full.fulfillable = true;
        assert_eq!(production.attempt(&here, &full), Step::Satisfied);
        assert_eq!(
            production.attempt(&here, &At::hut().with_formula(recipe(1))),
            Step::Refused(Refusal::NoWorker { job: "baker".to_owned() })
        );
    }

    #[test]
    fn the_player_and_the_retrying_resolvers_ask_for_nothing() {
        let request = asking(4, 4, HUT);
        let bare = At::hut();
        for kind in [Kind::Player, Kind::Retrying] {
            assert_eq!(Resolver::new(kind).attempt(&request, &bare), Step::Satisfied);
        }
        assert_eq!(Step::Satisfied.asks(), &[]);
        assert!(Step::Satisfied.is_satisfied());
        assert!(!Step::Refused(Refusal::NoJob).is_satisfied());
    }

    #[test]
    fn an_ask_never_settles_for_more_than_it_asks_for() {
        assert_eq!(Ask::new(ladder(), 4, 9).min_count, 4);
        assert_eq!(Ask::new(ladder(), 4, 2).min_count, 2);
        assert_eq!(ceil_div(10, 4), 3);
        assert_eq!(ceil_div(8, 4), 2);
        assert_eq!(ceil_div(0, 4), 0);
        assert_eq!(ceil_div(10, 0), 10, "a zero divisor is left alone, not a panic");
        assert_eq!(ceil_div_i64(100, 64), 2);
    }
}
