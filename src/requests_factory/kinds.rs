//! The twelve resolver classes, and the one question a request asks them.
//!
//! Java reference: the twelve files of
//! `core/colony/requestsystem/resolvers/factory/` (1 223 lines) and the classes
//! they build. Each factory answers three things about its resolver —
//! `getFactoryOutputType` (the class), `getFactoryInputType` (a location, or the
//! request manager), `getSerializationId` (which row a save wrote) — and the
//! class itself answers `getRequestType` and `getPriority`. This file is that
//! table, in one place, so [`super::attempt`] can dispatch on a resolver instead
//! of on a class name.
//!
//! | kind | factory | serial | `getRequestType` | priority |
//! | --- | --- | --- | --- | --- |
//! | [`Kind::Delivery`] | `DeliveryRequestResolverFactory` | 15 | `Delivery` | 100 |
//! | [`Kind::Pickup`] | `PickupRequestResolverFactory` | 16 | `Pickup` | 100 |
//! | [`Kind::Warehouse`] | `WarehouseRequestResolverFactory` | 17 | `IDeliverable` | 150 |
//! | [`Kind::WarehouseConcrete`] | `WarehouseConcreteRequestResolverFactory` | 18 | `IDeliverable` | 150 |
//! | [`Kind::PrivateCraftingRequest`] | `PrivateWorkerCraftingRequestResolverFactory` | 19 | `IDeliverable` | 125 |
//! | [`Kind::PublicCraftingRequest`] | `PublicWorkerCraftingRequestResolverFactory` | 20 | `IDeliverable` | 125 |
//! | [`Kind::PrivateCraftingProduction`] | `PrivateWorkerCraftingProductionResolverFactory` | 21 | `PrivateCrafting` | 100 |
//! | [`Kind::PublicCraftingProduction`] | `PublicWorkerCraftingProductionResolverFactory` | 22 | `PublicCrafting` | 100 |
//! | [`Kind::Building`] | `BuildingRequestResolverFactory` | 23 | `IDeliverable` | 200 |
//! | [`Kind::Station`] | `StationRequestResolverFactory` | 58 | `IDeliverable` | 200 |
//! | [`Kind::Player`] | `StandardPlayerRequestResolverFactory` | 24 | `IRequestable` | 0 |
//! | [`Kind::Retrying`] | `StandardRetryingRequestResolverFactory` | 25 | `IRetryable` | 50 |
//!
//! The order of [`Kind::ALL`] is the order
//! `StandardFactoryControllerInitializer.java:53-64` registers them in, which is
//! the order a save's ids were handed out in and the only tie-break Java has for
//! two resolvers of one priority.
//!
//! **What this file is not.** It is the *class* table, not the factory table:
//! `colony_requests::factories` already owns "which factory answers which request
//! type, in what order, and from what" for the three it builds
//! (`factories/mod.rs:119-138`), and its [`Factory`](crate::colony_requests::factories::Factory)
//! enum is not widened here — two tables of the same thing would drift. What that
//! file records as a named gap (`Choice::Unported`, `Choice::ColonyWide`) is a
//! **kind** here, because the resolver's behaviour is what this module ports and
//! behaviour does not depend on whether a factory exists yet.

use crate::colony_requests::factories::{INPUT, MANAGER_INPUT};
use crate::colony_requests::Type;
use crate::requests::Source;

/// One of the twelve resolver classes, by the factory that builds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: the twelve factories of this package, and no wildcard
pub enum Kind {
    /// `DeliveryRequestResolver` — a warehouse's deliverymen carrying a `Delivery`
    /// (`DeliveryRequestResolver.java:18-41`).
    Delivery,
    /// `PickupRequestResolver` — a warehouse's deliverymen collecting a `Pickup`
    /// (`PickupRequestResolver.java:18-55`).
    Pickup,
    /// `WarehouseRequestResolver` — every warehouse's stock, for an `IDeliverable`
    /// that is **not** concrete (`WarehouseRequestResolver.java:24-34`).
    Warehouse,
    /// `WarehouseConcreteRequestResolver` — the same for an `IConcreteDeliverable`
    /// (`WarehouseConcreteRequestResolver.java:19-67`).
    WarehouseConcrete,
    /// `PrivateWorkerCraftingRequestResolver` — 2×2 crafts made by the worker who
    /// asked (`PrivateWorkerCraftingRequestResolver.java:29-102`).
    PrivateCraftingRequest,
    /// `PublicWorkerCraftingRequestResolver` — 3×3 crafts, asked from outside and
    /// made by a crafter (`PublicWorkerCraftingRequestResolver.java:32-115`).
    PublicCraftingRequest,
    /// `PrivateWorkerCraftingProductionResolver` — the private worker making what
    /// it was told to (`PrivateWorkerCraftingProductionResolver.java:14-89`).
    PrivateCraftingProduction,
    /// `PublicWorkerCraftingProductionResolver` — the crafter making it
    /// (`PublicWorkerCraftingProductionResolver.java:45-223`).
    PublicCraftingProduction,
    /// `BuildingRequestResolver` — the building that asked, from its own stock
    /// (`BuildingRequestResolver.java:33-201`).
    Building,
    /// `StationRequestResolver` — a building whose assigned citizens work
    /// elsewhere (`StationRequestResolver.java:25-110`).
    Station,
    /// `StandardPlayerRequestResolver` — the player, last of all
    /// (`StandardPlayerRequestResolver.java:39-236`).
    Player,
    /// `StandardRetryingRequestResolver` — the last resort that parks and retries
    /// (`StandardRetryingRequestResolver.java:27-315`).
    Retrying,
}

impl Kind {
    /// The twelve, in `StandardFactoryControllerInitializer.java:53-64` order.
    pub const ALL: [Kind; 12] = [
        Kind::Delivery,
        Kind::Pickup,
        Kind::Warehouse,
        Kind::WarehouseConcrete,
        Kind::PrivateCraftingRequest,
        Kind::PublicCraftingRequest,
        Kind::PrivateCraftingProduction,
        Kind::PublicCraftingProduction,
        Kind::Building,
        Kind::Station,
        Kind::Player,
        Kind::Retrying,
    ];

    /// The resolver class, as Java spells it — `getFactoryOutputType`
    /// (`BuildingRequestResolverFactory.java:27-30` and the eleven others).
    pub fn java(self) -> &'static str {
        match self {
            Kind::Delivery => "DeliveryRequestResolver",
            Kind::Pickup => "PickupRequestResolver",
            Kind::Warehouse => "WarehouseRequestResolver",
            Kind::WarehouseConcrete => "WarehouseConcreteRequestResolver",
            Kind::PrivateCraftingRequest => "PrivateWorkerCraftingRequestResolver",
            Kind::PublicCraftingRequest => "PublicWorkerCraftingRequestResolver",
            Kind::PrivateCraftingProduction => "PrivateWorkerCraftingProductionResolver",
            Kind::PublicCraftingProduction => "PublicWorkerCraftingProductionResolver",
            Kind::Building => "BuildingRequestResolver",
            Kind::Station => "StationRequestResolver",
            Kind::Player => "StandardPlayerRequestResolver",
            Kind::Retrying => "StandardRetryingRequestResolver",
        }
    }

    /// The factory that builds it — the file this package's mission comes from.
    pub fn factory(self) -> &'static str {
        match self {
            Kind::Delivery => "DeliveryRequestResolverFactory",
            Kind::Pickup => "PickupRequestResolverFactory",
            Kind::Warehouse => "WarehouseRequestResolverFactory",
            Kind::WarehouseConcrete => "WarehouseConcreteRequestResolverFactory",
            Kind::PrivateCraftingRequest => "PrivateWorkerCraftingRequestResolverFactory",
            Kind::PublicCraftingRequest => "PublicWorkerCraftingRequestResolverFactory",
            Kind::PrivateCraftingProduction => "PrivateWorkerCraftingProductionResolverFactory",
            Kind::PublicCraftingProduction => "PublicWorkerCraftingProductionResolverFactory",
            Kind::Building => "BuildingRequestResolverFactory",
            Kind::Station => "StationRequestResolverFactory",
            Kind::Player => "StandardPlayerRequestResolverFactory",
            Kind::Retrying => "StandardRetryingRequestResolverFactory",
        }
    }

    /// `getSerializationId`, from `SerializationIdentifierConstants` — the only
    /// thing that tells a save which factory wrote a resolver
    /// (`StandardFactoryController.java:221-230`).
    ///
    /// Each number is the constant's own: `DELIVERY_REQUEST_RESOLVER_ID = 15`
    /// (`:23`), `PICKUP…= 16` (`:24`), `WAREHOUSE…= 17` (`:25`),
    /// `WAREHOUSE_CONCRETE…= 18` (`:26`), `PRIVATE_WORKER_CRAFTING_REQUEST…= 19`
    /// (`:27`), `PUBLIC_WORKER_CRAFTING_REQUEST…= 20` (`:28`),
    /// `PRIVATE_WORKER_CRAFTING_PRODUCTION…= 21` (`:29`),
    /// `PUBLIC_WORKER_CRAFTING_PRODUCTION…= 22` (`:30`),
    /// `BUILDER_BASED_RESOLVER_ID = 23` (`:31`),
    /// `STANDARD_PLAYER_REQUEST_RESOLVER_ID = 24` (`:32`),
    /// `STANDARD_RETRYING_REQUEST_RESOLVER_ID = 25` (`:33`),
    /// `STATION_REQUEST_RESOLVER_ID = 58` (`:66`).
    pub fn serial(self) -> i16 {
        match self {
            Kind::Delivery => 15,
            Kind::Pickup => 16,
            Kind::Warehouse => 17,
            Kind::WarehouseConcrete => 18,
            Kind::PrivateCraftingRequest => 19,
            Kind::PublicCraftingRequest => 20,
            Kind::PrivateCraftingProduction => 21,
            Kind::PublicCraftingProduction => 22,
            Kind::Building => 23,
            Kind::Player => 24,
            Kind::Retrying => 25,
            Kind::Station => 58,
        }
    }

    /// The kind a saved id names, or `None`: guessing would put a warehouse's
    /// resolution on a crafter's shoulders.
    pub fn from_serial(serial: i16) -> Option<Kind> {
        Kind::ALL.into_iter().find(|kind| kind.serial() == serial)
    }

    /// `getRequestType` — the only requestable type this resolver is even asked
    /// for (`RequestHandler.java:132-156`).
    ///
    /// The two crafters declare `IDeliverable` and not `ICraftingRequestable`:
    /// they are asked for the *goods*, and file the crafting request themselves
    /// (`AbstractCraftingRequestResolver.java:80-83`). The two production
    /// resolvers declare `PublicCrafting`/`PrivateCrafting`
    /// (`AbstractCraftingProductionResolver.java:54-58`), which the port folds
    /// into one [`Type::Crafting`] (`chain.rs:82-84`).
    pub fn serves(self) -> Type {
        match self {
            Kind::Delivery => Type::Delivery,
            Kind::Pickup => Type::Pickup,
            Kind::Warehouse
            | Kind::WarehouseConcrete
            | Kind::PrivateCraftingRequest
            | Kind::PublicCraftingRequest
            | Kind::Building
            | Kind::Station => Type::Deliverable,
            Kind::PrivateCraftingProduction | Kind::PublicCraftingProduction => Type::Crafting,
            Kind::Player => Type::Requestable,
            Kind::Retrying => Type::Retryable,
        }
    }

    /// The priority tier the class answers at (`RSConstants.java:11-16`), as the
    /// [`Source`] the rest of the port sorts by.
    ///
    /// Only three classes override `getPriority`: the building (`200`,
    /// `BuildingRequestResolver.java:41-44`), the warehouse (`150`,
    /// `core/AbstractWarehouseRequestResolver.java:338-342`) and the two crafting
    /// *request* resolvers (`125`, `PublicWorkerCraftingRequestResolver.java:99-103`,
    /// `PrivateWorkerCraftingRequestResolver.java:86-90`). Everything else keeps
    /// `AbstractRequestResolver.getPriority` (`core/AbstractRequestResolver.java:58-62`,
    /// `100`), the player is `0` (`StandardPlayerRequestResolver.java:150-154`) and
    /// the retrying one is `50` (`StandardRetryingRequestResolver.java:139-143`).
    ///
    /// `Station` inherits the building's number because it *is* a
    /// `BuildingRequestResolver` (`StationRequestResolver.java:25`) and does not
    /// override it; `Player` is not a `Source::Default` at `100` but
    /// [`Source::Player`], the last attempt.
    pub fn tier(self) -> Source {
        match self {
            Kind::Building | Kind::Station => Source::Building,
            Kind::Warehouse | Kind::WarehouseConcrete => Source::Warehouse,
            Kind::PrivateCraftingRequest | Kind::PublicCraftingRequest => Source::Crafting,
            Kind::Delivery
            | Kind::Pickup
            | Kind::PrivateCraftingProduction
            | Kind::PublicCraftingProduction => Source::Default,
            Kind::Player => Source::Player,
            Kind::Retrying => Source::Retrying,
        }
    }

    /// [`Self::tier`]'s number, read from the one place the port states it
    /// (`requests/resolver.rs:57-80`).
    pub fn priority(self) -> i32 {
        self.tier().priority()
    }

    /// `getFactoryInputType`: what a factory is handed to build this resolver.
    ///
    /// Ten take an `ILocation` and stand in a building; the player and retrying
    /// resolvers take the request manager itself
    /// (`StandardPlayerRequestResolverFactory.java:44-48`,
    /// `StandardRetryingRequestResolverFactory.java:40-44`) and are the colony's,
    /// not a building's. The two names are
    /// [`colony_requests::factories`](crate::colony_requests::factories)'s, not
    /// restated here.
    pub fn input(self) -> &'static str {
        match self {
            Kind::Player | Kind::Retrying => MANAGER_INPUT,
            _ => INPUT,
        }
    }

    /// Where a resolver of this kind stands, which is what
    /// [`super::attempt::Site`] has to describe.
    pub fn place(self) -> Place {
        match self {
            Kind::Player | Kind::Retrying => Place::Colony,
            Kind::Delivery | Kind::Pickup | Kind::Warehouse | Kind::WarehouseConcrete => {
                Place::Warehouse
            }
            Kind::PrivateCraftingRequest
            | Kind::PublicCraftingRequest
            | Kind::PrivateCraftingProduction
            | Kind::PublicCraftingProduction
            | Kind::Building
            | Kind::Station => Place::Hut,
        }
    }

    /// Whether the resolver carries a `JobEntry` — the four crafting kinds, whose
    /// factories take it from `context[0]`
    /// (`PrivateWorkerCraftingRequestResolverFactory.java:48`,
    /// `PublicWorkerCraftingProductionResolverFactory.java:48`).
    ///
    /// A resolver built without one is *invalid*, not useless:
    /// `AbstractCraftingRequestResolver.isValid` answers `jobEntry != null`
    /// (`:581-585`). [`super::Refusal::NoJob`] is that state.
    pub fn carries_job(self) -> bool {
        matches!(
            self,
            Kind::PrivateCraftingRequest
                | Kind::PublicCraftingRequest
                | Kind::PrivateCraftingProduction
                | Kind::PublicCraftingProduction
        )
    }

    /// Who may ask this crafting resolver: nobody but its own building for the
    /// private ones, anyone in the colony for the public ones — Java's
    /// `isPublicCrafter` field (`core/AbstractCraftingRequestResolver.java:226-251`,
    /// set to `true` at `PublicWorkerCraftingRequestResolver.java:40-43` and to
    /// `false` at `PrivateWorkerCraftingRequestResolver.java:41-44`).
    pub fn audience(self) -> Option<Audience> {
        match self {
            Kind::PrivateCraftingRequest | Kind::PrivateCraftingProduction => {
                Some(Audience::Private)
            }
            Kind::PublicCraftingRequest | Kind::PublicCraftingProduction => Some(Audience::Public),
            _ => None,
        }
    }

    /// Which half of the warehouse pair this is, or `None`.
    ///
    /// The two are not variants of one rule: `WarehouseRequestResolver` answers
    /// `0` for an `IConcreteDeliverable` (`WarehouseRequestResolver.java:31-35`)
    /// and `WarehouseConcreteRequestResolver` answers `0` for anything else
    /// (`WarehouseConcreteRequestResolver.java:30-33`). See [`Shape`].
    pub fn shape(self) -> Option<Shape> {
        match self {
            Kind::Warehouse => Some(Shape::Loose),
            Kind::WarehouseConcrete => Some(Shape::Concrete),
            _ => None,
        }
    }
}

/// Where a resolver of a given kind stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three places a resolver can stand
pub enum Place {
    /// In a hut — any building but a warehouse.
    Hut,
    /// In a warehouse, the only building with deliverymen and shelves.
    Warehouse,
    /// Nowhere: the player and retrying resolvers are the colony's.
    Colony,
}

/// Which half of the warehouse pair a resolver is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two warehouse resolvers
pub enum Shape {
    /// `WarehouseRequestResolver` — a deliverable that is not concrete, i.e. one
    /// matched by a predicate rather than a fixed list.
    Loose,
    /// `WarehouseConcreteRequestResolver` — an `IConcreteDeliverable`
    /// (`requestable/IConcreteDeliverable.java:8-16`).
    Concrete,
}

/// Who may file a request a crafting resolver answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: Java's isPublicCrafter is a boolean, and only crafters have one
pub enum Audience {
    /// Any building in the colony (`isPublicCrafter = true`).
    Public,
    /// Only the building the resolver stands in (`isPublicCrafter = false`).
    Private,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_twelve_serials_are_the_constants_and_no_two_share_one() {
        // SerializationIdentifierConstants.java:23-33, :66.
        let expected = [
            (Kind::Delivery, 15),
            (Kind::Pickup, 16),
            (Kind::Warehouse, 17),
            (Kind::WarehouseConcrete, 18),
            (Kind::PrivateCraftingRequest, 19),
            (Kind::PublicCraftingRequest, 20),
            (Kind::PrivateCraftingProduction, 21),
            (Kind::PublicCraftingProduction, 22),
            (Kind::Building, 23),
            (Kind::Player, 24),
            (Kind::Retrying, 25),
            (Kind::Station, 58),
        ];
        assert_eq!(expected.len(), Kind::ALL.len(), "every kind has a serial");
        for (kind, serial) in expected {
            assert_eq!(kind.serial(), serial, "{}", kind.java());
            assert_eq!(Kind::from_serial(serial), Some(kind));
            for other in Kind::ALL {
                if other != kind {
                    assert_ne!(other.serial(), serial, "{} and {}", other.java(), kind.java());
                }
            }
        }
        assert_eq!(Kind::from_serial(0), None, "no resolver has id zero");
        assert_eq!(Kind::from_serial(14), None, "14 is a requester, not a resolver");
        assert_eq!(Kind::from_serial(26), None, "26 is a recipe storage");
    }

    #[test]
    fn the_registration_order_is_the_initializers_and_each_kind_appears_once() {
        // StandardFactoryControllerInitializer.java:53-64.
        let order: Vec<i16> = Kind::ALL.iter().map(|kind| kind.serial()).collect();
        assert_eq!(order, vec![15, 16, 17, 18, 19, 20, 21, 22, 23, 58, 24, 25]);
        for (index, kind) in Kind::ALL.iter().enumerate() {
            assert!(
                !Kind::ALL[index + 1..].contains(kind),
                "{} appears twice",
                kind.java()
            );
        }
    }

    #[test]
    fn the_priorities_are_the_five_numbers_of_rsconstants() {
        // RSConstants.java:11-16, and the three classes that override the default.
        for (kind, expected) in [
            (Kind::Building, 200),
            (Kind::Station, 200),
            (Kind::Warehouse, 150),
            (Kind::WarehouseConcrete, 150),
            (Kind::PrivateCraftingRequest, 125),
            (Kind::PublicCraftingRequest, 125),
            (Kind::Delivery, 100),
            (Kind::Pickup, 100),
            (Kind::PrivateCraftingProduction, 100),
            (Kind::PublicCraftingProduction, 100),
            (Kind::Retrying, 50),
            (Kind::Player, 0),
        ] {
            assert_eq!(kind.priority(), expected, "{}", kind.java());
            assert_eq!(kind.priority(), kind.tier().priority(), "one number, one place");
        }
    }

    #[test]
    fn each_kind_declares_the_request_type_its_class_declares() {
        for kind in [Kind::Building, Kind::Station, Kind::Warehouse, Kind::WarehouseConcrete] {
            assert_eq!(kind.serves(), Type::Deliverable, "{}", kind.java());
        }
        for kind in [Kind::PrivateCraftingRequest, Kind::PublicCraftingRequest] {
            assert_eq!(kind.serves(), Type::Deliverable, "{}", kind.java());
        }
        assert_eq!(Kind::Delivery.serves(), Type::Delivery);
        assert_eq!(Kind::Pickup.serves(), Type::Pickup);
        assert_eq!(Kind::PrivateCraftingProduction.serves(), Type::Crafting);
        assert_eq!(Kind::PublicCraftingProduction.serves(), Type::Crafting);
        assert_eq!(Kind::Player.serves(), Type::Requestable);
        assert_eq!(Kind::Retrying.serves(), Type::Retryable);
        // A declared type always accepts itself — the membership test the chain
        // applies (`chain.rs:110-112`).
        for kind in Kind::ALL {
            assert!(
                kind.serves().accepts(kind.serves()),
                "{} declares a type its own membership test rejects",
                kind.java()
            );
        }
        // The player is the only kind that takes everything, the retrying one the
        // only kind that takes a retryable and not a delivery.
        assert!(Kind::Player.serves().accepts(Type::Crafting));
        assert!(Kind::Player.serves().accepts(Type::Pickup));
        assert!(!Kind::Retrying.serves().accepts(Type::Delivery));
        assert!(Kind::Retrying.serves().accepts(Type::Deliverable), "a deliverable is retryable");
    }

    #[test]
    fn the_two_colony_resolvers_take_the_manager_and_the_ten_others_a_location() {
        for kind in Kind::ALL {
            let expected = match kind {
                Kind::Player | Kind::Retrying => MANAGER_INPUT,
                _ => INPUT,
            };
            assert_eq!(kind.input(), expected, "{}", kind.java());
            assert_eq!(kind.input().is_empty(), false);
        }
        assert_eq!(INPUT, "ILocation");
        assert_eq!(MANAGER_INPUT, "IRequestManager");
    }

    #[test]
    fn a_resolvers_place_follows_what_it_needs_to_stand_in() {
        assert_eq!(Kind::Building.place(), Place::Hut);
        assert_eq!(Kind::Station.place(), Place::Hut);
        for kind in [Kind::Delivery, Kind::Pickup, Kind::Warehouse, Kind::WarehouseConcrete] {
            assert_eq!(kind.place(), Place::Warehouse, "{}", kind.java());
        }
        for kind in [
            Kind::PrivateCraftingRequest,
            Kind::PublicCraftingRequest,
            Kind::PrivateCraftingProduction,
            Kind::PublicCraftingProduction,
        ] {
            assert_eq!(kind.place(), Place::Hut, "{}", kind.java());
        }
        // The two that take the manager stand nowhere: `Place::Colony` is the
        // "no position" the chain already models (`chain.rs:122-128`).
        for kind in [Kind::Player, Kind::Retrying] {
            assert_eq!(kind.place(), Place::Colony, "{}", kind.java());
            assert_eq!(kind.input(), MANAGER_INPUT, "{}", kind.java());
        }
    }

    #[test]
    fn exactly_the_four_crafting_kinds_carry_a_job_and_have_an_audience() {
        for kind in Kind::ALL {
            let expected = matches!(
                kind,
                Kind::PrivateCraftingRequest
                    | Kind::PublicCraftingRequest
                    | Kind::PrivateCraftingProduction
                    | Kind::PublicCraftingProduction
            );
            assert_eq!(kind.carries_job(), expected, "{}", kind.java());
            assert_eq!(kind.audience().is_some(), expected, "{}", kind.java());
        }
        assert_eq!(Kind::PrivateCraftingRequest.audience(), Some(Audience::Private));
        assert_eq!(Kind::PrivateCraftingProduction.audience(), Some(Audience::Private));
        assert_eq!(Kind::PublicCraftingRequest.audience(), Some(Audience::Public));
        assert_eq!(Kind::PublicCraftingProduction.audience(), Some(Audience::Public));
        assert_eq!(Kind::Building.audience(), None);
    }

    #[test]
    fn the_warehouse_pair_is_split_by_shape_and_nothing_else_is() {
        assert_eq!(Kind::Warehouse.shape(), Some(Shape::Loose));
        assert_eq!(Kind::WarehouseConcrete.shape(), Some(Shape::Concrete));
        for kind in Kind::ALL {
            if kind != Kind::Warehouse && kind != Kind::WarehouseConcrete {
                assert_eq!(kind.shape(), None, "{}", kind.java());
            }
        }
        // A save cannot turn one into the other: different serials, same tier.
        assert_ne!(Kind::Warehouse.serial(), Kind::WarehouseConcrete.serial());
        assert_eq!(Kind::Warehouse.tier(), Kind::WarehouseConcrete.tier());
    }

    #[test]
    fn every_kind_names_a_distinct_class_and_a_distinct_factory() {
        for (index, kind) in Kind::ALL.iter().enumerate() {
            for other in &Kind::ALL[index + 1..] {
                assert_ne!(kind.java(), other.java(), "two kinds, one class");
                assert_ne!(kind.factory(), other.factory(), "two kinds, one factory");
            }
            assert!(kind.java().contains("Resolver"), "{}", kind.java());
            assert!(kind.factory().ends_with("Factory"), "{}", kind.factory());
        }
    }
}
