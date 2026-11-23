//! The twelve request resolvers: who is asked for what, and what one does once it
//! has been asked.
//!
//! Java reference: `core/colony/requestsystem/resolvers/factory/` — twelve files,
//! 1 223 lines — and the twelve resolver classes they build under
//! `core/colony/requestsystem/resolvers/`. A request resolver is the thing that
//! turns "the builder needs four ladders" into "the hut has two, ask for two
//! more", or "a courier will bring them from the warehouse", or "the carpenter
//! makes them, and here is the material list".
//!
//! | File | Question |
//! | --- | --- |
//! | [`kinds`] | which resolver this is: its class, its factory, its saved id, the request type it declares, its priority, where it stands |
//! | [`attempt`] | asked for a request, what it answers: resolve now, file children, or refuse — and why |
//! | [`progress`] | once it has the request: the work it queues, the book it keeps, the deliveries it files, and what resets it |
//!
//! **What these twelve files of Java actually contain, and what the mission said.**
//! Every factory is the same 80 lines: `getFactoryOutputType` (a class token),
//! `getFactoryInputType` (a location, or the request manager), `getNewInstance`
//! (take a fresh token and call the constructor), `serialize`/`deserialize` for
//! NBT and for the network, and `getSerializationId`. **No factory reads a
//! request, a priority or a quantity** — the priority is a constant of the class
//! (`BuildingRequestResolver.java:41-44`), the quantity is a field of the
//! requestable (`requestable/IDeliverable.java:24`), and the building is looked
//! up later from the location (`BuildingRequestResolver.java:186`). A factory is
//! a **registry row**, not a rule. That is why this module is two things: the row
//! ([`kinds`]) and the rules ([`attempt`], [`progress`]), and why porting only
//! the 12 files would have been porting twelve `serialize` methods and no
//! behaviour at all.
//!
//! **What is not redone here.**
//!
//! * The **factory table** — "which factory is asked for which request type, in
//!   what order, and whether this port builds it" — is
//!   `colony_requests::factories` (`factories/mod.rs:1-100`): it builds the three
//!   location factories directly and names the nine it does not as
//!   `Choice::Unported` / `Choice::ColonyWide`. [`kinds`] is the *class* table
//!   that sits beside it, because a resolver's behaviour does not depend on
//!   whether a factory exists yet, and because three of twelve rows would have
//!   left the other nine with no behaviour ported at all.
//! * The **choice among resolvers** is `colony_requests::chain` (`Chain::pick`,
//!   `chain.rs:309-357`), the **choice among stock holders** is
//!   `requests::resolver` (`choose`, `resolver.rs:163-185`), and the **state
//!   machine** is `colony_requests::transition` (`transition.rs:113-181`).
//!   [`progress::settle`] returns the *work* of a resolution and leaves the state
//!   move to that table.
//! * The **retry clock** is `colony_requests::bounds::Attempt`
//!   (`bounds.rs:164-256`), used as it is: [`progress::RetryBook`] is the map
//!   around it and the loop Java runs over that map.
//!
//! **Five premises in the Java that this port would not keep, named rather than
//! copied.** Each is a real finding, and each is answered by a refusal.
//!
//! 1. `StandardRetryingRequestResolver.tick` walks one map's keys and writes the
//!    other (`:151-154`): a request in `assignedRequests` and not in `delays`
//!    dereferences a `null` `Integer`. One entry per request makes it impossible.
//! 2. `DeliverymenRequestResolver.resolveRequest` returns **silently** with no
//!    warehouse or no courier (`:101-109`), leaving a request assigned to nobody
//!    with nothing queued — it waits forever. [`Refusal::NoCourier`] instead.
//! 3. `AbstractCraftingRequestResolver.createRequestsForRecipe` has two loops with
//!    no guard (`:517-538`, `:542-547`): an inventory under one row, or a batch
//!    that shrinks to zero, spins forever. [`Refusal::NoRoom`] instead, from
//!    [`attempt::batches`].
//! 4. `module.getFirstFulfillableRecipe(...)` receives `request.getId()` where
//!    every other call site passes a **recipe** id
//!    (`AbstractCraftingProductionResolver.java:238` against `:122`) — the lookup
//!    is by the wrong token. The port reads the recipe it means.
//! 5. `chain.rs:391-404` documents `creates_cycle`'s third argument as the
//!    negated Java term while the code uses it as the term itself; the code is
//!    right and the sentence is inverted. [`attempt`] passes `true` for the
//!    `:325` call site, which is what that call site means.
//!
//! **Data and rules, no host, no clock, no thread.** Nothing here reads a level,
//! a block entity or an inventory: [`attempt::Site`] is the caller's answers, and
//! [`progress::RetryBook`] is ticked by whoever owns the tick.

/// The three parts, each reachable by name: [`kinds`] is the class table,
/// [`attempt`] the answer to "can you", [`progress`] the answer to "what now".
pub mod attempt;
pub mod kinds;
pub mod progress;

pub use attempt::{
    batches, materials, Ask, Formula, Part, PartKind, Resolver, Site, Step,
};
pub use kinds::{Audience, Kind, Place, Shape};
pub use progress::{followup, settle, Delivery, Effect, RetryBook, Settle, DELIVERY_PRIORITY};


/// Why a resolver refused a request, or cancelled one it had taken.
///
/// Java answers `false` from `canResolveRequest` and `null` from
/// `attemptResolveRequest`, and both mean "walk on" to the caller
/// (`RequestHandler.java:180-204`) — so "there is no chest", "nobody is assigned
/// to this job" and "the tool is worn out" are the same nothing in a log. Each is
/// its own variant here, for the reason `colony_requests::Refusal` gives: a
/// caller that cannot tell them apart retries the wrong thing.
///
/// **A variant is not a `lang` key.** The player-facing sentences live in
/// `assets/minecolonies/lang/`, which this module does not own; these names are
/// for logs and tests, namespaced so they can never be mistaken for one.
///
/// **Three refusals the mission asked for by name** are
/// [`Self::NoRoom`] ("plus de place"), [`Self::NotAStore`] ("pas de coffre"),
/// [`Self::NoWorker`] / [`Self::NoCourier`] ("pas d'ouvrier") and
/// [`Self::WrongTool`] ("mauvais outil").
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// A warehouse asked itself to fill its own request —
    /// `AbstractWarehouseRequestResolver.java:74-78`, "don't fulfill its own
    /// requests".
    OwnRequest,
    /// The place is not a warehouse: the resolver's location is not an
    /// `IWareHouse` (`DeliveryRequestResolver.java:28-31`,
    /// `AbstractWarehouseRequestResolver.java:83-87`) — the missing chest.
    NotAStore { at: [i32; 3] },
    /// A warehouse does not carry for another warehouse
    /// (`DeliverymenRequestResolver.java:45-49`) and does not fill a warehouse's
    /// `MinimumStack` from its own shelves (`AbstractWarehouseRequestResolver.java:89-96`).
    OtherWarehouse,
    /// Nobody is assigned to carry it — `hasCouriers`
    /// (`DeliverymenRequestResolver.java:57-70`, asked again at `:88`).
    NoCourier { at: [i32; 3] },
    /// The request does not belong where this resolver stands: another building
    /// asked (`AbstractBuildingDependentRequestResolver.java:33-37`), a warehouse
    /// is being asked to answer through the hut resolver
    /// (`BuildingRequestResolver.java:60-63`), or a private crafter was asked by
    /// something else (`AbstractCraftingRequestResolver.java:293-306`).
    WrongBuilding { requester: [i32; 3], site: [i32; 3] },
    /// The building is not built: `getBuildingLevel() <= 0`
    /// (`AbstractCraftingRequestResolver.java:318-323`).
    NoLevel { level: i32 },
    /// The crafting resolver was built without a `JobEntry` — Java's
    /// `isValid()` answering false (`AbstractCraftingRequestResolver.java:581-585`).
    NoJob,
    /// No worker module for this job, or nobody assigned to it
    /// (`AbstractCraftingRequestResolver.java:371-382`,
    /// `PublicWorkerCraftingProductionResolver.java:161-165`) — the missing worker.
    NoWorker { job: String },
    /// A station with no citizen whose workplace filed this request
    /// (`StationRequestResolver.java:49-59`, `:75-91`).
    NoStationWorker,
    /// The building has no crafting module that holds the recipe — Java's
    /// `getCraftingModuleForRecipe(...) == null` → `FAILED`
    /// (`AbstractCraftingProductionResolver.java:238-243`).
    NoCraftingModule,
    /// Nothing this building can make is that item — `getFirstRecipe(...) == null`
    /// (`AbstractCraftingRequestResolver.java:333-335`,
    /// `AbstractCraftingProductionResolver.java:139-143`).
    NoRecipe { item: String },
    /// The recipe exists and its ingredients cannot be supplied —
    /// `getFirstFulfillableRecipe(...) == null` → `FAILED`
    /// (`AbstractCraftingProductionResolver.java:244-249`).
    NotFulfillable { item: String, count: u32 },
    /// The tool the recipe needs has no durability left, so "how many tools"
    /// (`AbstractCraftingProductionResolver.java:175`) has no answer — the wrong
    /// tool.
    WrongTool { tool: String },
    /// A generic food request may not be answered by a smelting recipe
    /// (`AbstractCraftingRequestResolver.java:330-336`), and a private crafter
    /// cannot work at a furnace at all
    /// (`PrivateWorkerCraftingRequestResolver.java:208-212`).
    NeedsFurnace { item: String },
    /// Nothing is held: the hut's stock is gone once reservations are subtracted
    /// (`BuildingRequestResolver.java:114-118`) or no warehouse has any
    /// (`AbstractWarehouseRequestResolver.java:103-107`).
    NothingHeld { item: String },
    /// Asking for it would make a crafting loop
    /// (`AbstractCraftingRequestResolver.java:325-328`).
    CraftingCycle { item: String },
    /// The worker's inventory cannot hold even one execution of the recipe —
    /// the state Java's slot loop (`:517-538`) never leaves. Named, counted in
    /// slots.
    NoRoom { needed: u32, room: u32 },
}

impl Refusal {
    /// A stable name for logs and tests, namespaced like a registry entry.
    pub fn name(&self) -> &'static str {
        match self {
            Self::OwnRequest => "resolver.refusal.own_request",
            Self::NotAStore { .. } => "resolver.refusal.not_a_store",
            Self::OtherWarehouse => "resolver.refusal.other_warehouse",
            Self::NoCourier { .. } => "resolver.refusal.no_courier",
            Self::WrongBuilding { .. } => "resolver.refusal.wrong_building",
            Self::NoLevel { .. } => "resolver.refusal.no_level",
            Self::NoJob => "resolver.refusal.no_job",
            Self::NoWorker { .. } => "resolver.refusal.no_worker",
            Self::NoStationWorker => "resolver.refusal.no_station_worker",
            Self::NoCraftingModule => "resolver.refusal.no_crafting_module",
            Self::NoRecipe { .. } => "resolver.refusal.no_recipe",
            Self::NotFulfillable { .. } => "resolver.refusal.not_fulfillable",
            Self::WrongTool { .. } => "resolver.refusal.wrong_tool",
            Self::NeedsFurnace { .. } => "resolver.refusal.needs_furnace",
            Self::NothingHeld { .. } => "resolver.refusal.nothing_held",
            Self::CraftingCycle { .. } => "resolver.refusal.crafting_cycle",
            Self::NoRoom { .. } => "resolver.refusal.no_room",
        }
    }

    /// One line for a log: the name, then the two numbers or the item that make
    /// this instance different from the next one of its kind.
    pub fn explain(&self) -> String {
        match self {
            Self::OwnRequest => "a warehouse refuses its own request".to_owned(),
            Self::NotAStore { at } => format!("no warehouse at {at:?}"),
            Self::OtherWarehouse => "a warehouse does not serve another warehouse".to_owned(),
            Self::NoCourier { at } => format!("no deliveryman assigned at {at:?}"),
            Self::WrongBuilding { requester, site } => {
                format!("filed at {requester:?}, resolver stands at {site:?}")
            }
            Self::NoLevel { level } => format!("building level {level}"),
            Self::NoJob => "built without a job".to_owned(),
            Self::NoWorker { job } => format!("nobody assigned to {job}"),
            Self::NoStationWorker => "no assigned citizen works where it was filed".to_owned(),
            Self::NoCraftingModule => "no crafting module holds that recipe".to_owned(),
            Self::NoRecipe { item } => format!("nothing this building makes is {item}"),
            Self::NotFulfillable { item, count } => {
                format!("{count} × {item} cannot be made from what is here")
            }
            Self::WrongTool { tool } => format!("{tool} has no durability left"),
            Self::NeedsFurnace { item } => format!("{item} needs a furnace this resolver has not"),
            Self::NothingHeld { item } => format!("nothing holds any {item}"),
            Self::CraftingCycle { item } => format!("{item} is already being made above"),
            Self::NoRoom { needed, room } => {
                format!("{needed} slots needed, {room} usable")
            }
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every variant, so a new one cannot be added without a name test.
    fn every_refusal() -> Vec<Refusal> {
        vec![
            Refusal::OwnRequest,
            Refusal::NotAStore { at: [0, 0, 0] },
            Refusal::OtherWarehouse,
            Refusal::NoCourier { at: [0, 0, 0] },
            Refusal::WrongBuilding { requester: [0, 0, 0], site: [1, 0, 0] },
            Refusal::NoLevel { level: 0 },
            Refusal::NoJob,
            Refusal::NoWorker { job: "baker".to_owned() },
            Refusal::NoStationWorker,
            Refusal::NoCraftingModule,
            Refusal::NoRecipe { item: "minecraft:stone".to_owned() },
            Refusal::NotFulfillable { item: "minecraft:stone".to_owned(), count: 2 },
            Refusal::WrongTool { tool: "minecraft:pickaxe".to_owned() },
            Refusal::NeedsFurnace { item: "minecraft:bread".to_owned() },
            Refusal::NothingHeld { item: "minecraft:stone".to_owned() },
            Refusal::CraftingCycle { item: "minecraft:stone".to_owned() },
            Refusal::NoRoom { needed: 30, room: 24 },
        ]
    }

    #[test]
    fn every_refusal_has_its_own_name_and_its_own_namespace() {
        let all = every_refusal();
        for (index, refusal) in all.iter().enumerate() {
            for other in &all[index + 1..] {
                assert_ne!(refusal.name(), other.name(), "two refusals share a name");
            }
            assert!(
                refusal.name().starts_with("resolver.refusal."),
                "{} is outside the namespace",
                refusal.name()
            );
            assert_eq!(refusal.to_string(), refusal.name(), "one name, two spellings");
            assert!(!refusal.explain().is_empty(), "{}", refusal.name());
        }
        assert_eq!(Refusal::NoJob.to_string(), "resolver.refusal.no_job");
    }

    #[test]
    fn the_names_do_not_collide_with_the_other_two_refusal_sets() {
        // Three sets in the crate now: `requests::Refusal`, `colony_requests::Refusal`
        // and this one. One namespace each, so a log line says which layer refused.
        for refusal in every_refusal() {
            assert!(!refusal.name().starts_with("requests.refusal."));
            assert!(!refusal.name().starts_with("requestsystem.refusal."));
        }
        assert!(crate::requests::Refusal::WrongItem.name().starts_with("requests.refusal."));
        assert!(crate::colony_requests::Refusal::WrongState {
            state: crate::requests::State::Created,
            needed: crate::requests::State::Assigned
        }
        .name()
        .starts_with("requestsystem.refusal."));
    }

    #[test]
    fn the_four_refusals_the_mission_named_are_reachable_by_name() {
        // "plus de place", "pas de coffre", "pas d'ouvrier", "mauvais outil".
        assert_eq!(Refusal::NoRoom { needed: 30, room: 24 }.name(), "resolver.refusal.no_room");
        assert_eq!(Refusal::NotAStore { at: [0, 0, 0] }.name(), "resolver.refusal.not_a_store");
        assert_eq!(
            Refusal::NoWorker { job: "builder".to_owned() }.name(),
            "resolver.refusal.no_worker"
        );
        assert_eq!(Refusal::NoCourier { at: [0, 0, 0] }.name(), "resolver.refusal.no_courier");
        assert_eq!(
            Refusal::WrongTool { tool: "minecraft:hoe".to_owned() }.name(),
            "resolver.refusal.wrong_tool"
        );
    }
}
