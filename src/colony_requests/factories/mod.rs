//! Which factory gives a request its resolver, from what, and in what order.
//!
//! Java reference: `api/colony/requestsystem/resolver/IRequestResolverFactory.java`
//! (a factory is a serialization id, an output type and an input type),
//! `api/colony/requestsystem/StandardFactoryController.java:221-230` (factories
//! registered **by id in a map**), `core/colony/requestsystem/init/StandardFactoryControllerInitializer.java:53-66`
//! (the registration list), and the six factories this file ports:
//! `resolvers/factory/BuildingRequestResolverFactory.java`,
//! `StationRequestResolverFactory.java`,
//! `WarehouseRequestResolverFactory.java`,
//! `WarehouseConcreteRequestResolverFactory.java`,
//! `DeliveryRequestResolverFactory.java`, `PickupRequestResolverFactory.java`.
//! The rules a resolver then applies are read from
//! `resolvers/BuildingRequestResolver.java:41-68`,
//! `resolvers/StationRequestResolver.java:25-100`,
//! `resolvers/core/AbstractWarehouseRequestResolver.java:58-127,339-342`,
//! `resolvers/DeliveryRequestResolver.java:26-41`,
//! `resolvers/PickupRequestResolver.java:39-55`,
//! `resolvers/DeliverymenRequestResolver.java:38-66` and
//! `resolvers/core/AbstractBuildingDependentRequestResolver.java:29-41`.
//!
//! **What a Java factory actually reads, and what it does not.**
//! `getNewInstance(controller, ILocation, Object... context)` takes **the
//! location and nothing else** (`BuildingRequestResolverFactory.java:41-45`);
//! its input type is `ILOCATION` (`:33-37`) and its output type is the resolver
//! class (`:27-30`). It then asks the controller for **one fresh token**
//! (`:44`) and calls `new BuildingRequestResolver(location, token)`. So:
//!
//! * the **priority** is *not* a factory input — it is a constant of the
//!   resolver class (`BuildingRequestResolver.java:41-44` returns
//!   `CONST_BUILDING_RESOLVER_PRIORITY`);
//! * the **quantity** is *not* a factory input either — the count lives on the
//!   requestable (`requestable/IDeliverable.java:24`), and the factory never
//!   sees it;
//! * the **building** is not the factory's argument in Java: the factory gets a
//!   bare `ILocation`, and the resolver finds its building later by looking the
//!   position up (`BuildingRequestResolver.java:186`).
//!
//! The mission brief said a factory "reads the building, the request type, the
//! priority and the quantity". Half of that is true of the *resolver* and not of
//! the *factory*; the port keeps Java's split — [`Site`] is the building the
//! caller resolved for us, [`Factory::priority`] is the class constant, and the
//! count is on the request and is read by nobody here. It is stated rather than
//! quietly corrected so a later reader does not "fix" it back.
//!
//! **What Java does *not* have, and the port adds.** There is **no dispatch from
//! a request to a factory**: `RequestHandler` asks *resolvers* in priority order
//! (`RequestHandler.java:158-161`), and the resolvers were built when the colony
//! loaded, by the building itself (`WorkerBuildingModule.java:286`,
//! `NoPrivateCrafterWorkerModule.java:34`) or by the request manager
//! (`StandardPlayerRequestResolverFactory.java:52-71`: input `IRequestManager`,
//! not a location). So three things here are the port's, and are labelled as
//! such:
//!
//! 1. [`dispatch`] — a request type to the ordered list of factories that could
//!    answer it. The **order is Java's**: descending resolver priority, exactly
//!    the sort `RequestHandler.java:158-159` applies, with the declaration order
//!    of `chain.rs` breaking a tie. A `Stack` reaches the building resolver
//!    (200) before the warehouse (150) before a crafting resolver (125); a
//!    `Delivery` only ever reaches a deliveryman (100).
//! 2. [`construct`] — "which factory answers this demand at this building".
//!    Java builds the resolver regardless of any request; the port is asked the
//!    opposite question, so it walks [`dispatch`] and lets each factory apply
//!    the rule its resolver applies in `canResolveRequest`.
//! 3. the **named refusals** of [`FactoryRefusal`]. Java answers `false` from
//!    `canResolveRequest` and the caller walks on; fourteen kinds of "false" all
//!    look the same in a log, which is the bug this file is meant to make
//!    visible.
//!
//! **The table is complete, and an unported factory is named, not skipped.**
//! Every type of `chain::Type` has a row: a [`Choice::Ported`] factory this port
//! has, a [`Choice::Unported`] factory Java has and this port does not (yet),
//! or a [`Choice::ColonyWide`] one that is not built from a location at all
//! (`getFactoryInputType` is `IRequestManager` —
//! `StandardPlayerRequestResolverFactory.java:44-48`,
//! `StandardRetryingRequestResolverFactory.java:40-44`). A type whose row is
//! empty — impossible with the rows below, and refused by
//! [`FactoryRefusal::NoFactory`] if a later edit makes it possible — would be a
//! `Type` nobody can serve, and a silent `None` there is how a request rots in
//! the queue.
//!
//! **Precedence when nobody builds.** A location factory Java has but the port
//! lacks (`Choice::Unported`) is reported **before** a refusal from a ported
//! factory, because "the factory that would answer here is missing" is the real
//! blocker; a colony-wide resolver (`Choice::ColonyWide`) is reported **after**
//! it, because that one is not a candidate at this building at all — it is the
//! colony's last resort. So a `Stack` filed by a warehouse reports the missing
//! warehouse factory, while a `Delivery` filed by a plain hut reports that the
//! hut refuses delivery resolvers.
//!
//! **The seam this file cannot close.** `requests::Request` carries no
//! requestable type (`requests/request.rs:130-140`): Java's `IRequest` knows its
//! `IRequestable` and therefore its class. A request sitting in
//! `requests::Queue` therefore cannot say whether it is a `Delivery` or a
//! `Stack`, and [`Demand`] takes the type **beside** the request instead of
//! guessing one. `MANQUANT.md` says what a `Request::kind` would need.

use mod_api::{Compound, Tag};

use crate::requests::{Queue, Request, Source};

use super::bounds::Capacity;
use super::chain::{Resolver, Type};
use super::token::{Token, Tokens};
use super::Refusal;

/// The input type of every factory in this file — `ILOCATION`
/// (`BuildingRequestResolverFactory.java:33-37`,
/// `DeliveryRequestResolverFactory.java:30-34`,
/// `PickupRequestResolverFactory.java:32-36`). Six factories, one input.
pub const INPUT: &str = "ILocation";

/// The saved token of a resolver — `NBT_TOKEN`
/// (`WarehouseRequestResolverFactory.java:18`, and the same key in the station
/// and concrete-warehouse factories). What is under it is the token factory's
/// own compound (`Id_MSB`/`Id_LSB`, `token.rs`).
pub const NBT_TOKEN: &str = "Token";

/// The saved location of a resolver — `NBT_LOCATION`
/// (`WarehouseRequestResolverFactory.java:19`, same key in the other two).
/// What is under it is the position the port already saves everywhere
/// (`requests::nbt`, three ints `x`/`y`/`z`); `chain::Resolver` carries no
/// dimension, so neither does this.
pub const NBT_LOCATION: &str = "Location";

/// The token compound's halves — `AbstractTokenFactory.java:18-19,42-43`,
/// already `Token::msb`/`lsb`'s names in the port (`token.rs:68-77`).
const TOKEN_MSB: &str = "Id_MSB";
const TOKEN_LSB: &str = "Id_LSB";

/// The input type of the two factories that are **not** built from a building —
/// `IRequestManager` (`StandardPlayerRequestResolverFactory.java:44-48`,
/// `StandardRetryingRequestResolverFactory.java:40-44`). Said out loud because
/// it is the reason they have no row a [`Site`] could satisfy.
pub const MANAGER_INPUT: &str = "IRequestManager";

/// The warehouse hut block, in the port's own naming
/// (`src/building/behaviour/casse.rs:442`). Needed by the one `canResolveRequest`
/// rule that reads the **requester** rather than the resolver:
/// `DeliverymenRequestResolver.java:40-44` refuses a delivery whose requester is
/// a warehouse other than the resolver's own.
pub const WAREHOUSE: &str = "minecolonies:blockhutwarehouse";

/// A request resolver factory, reduced to what a colony has to decide about it.
///
/// One variant per Java class this file ports. Each one's saved form is the
/// two keys every Java factory writes — `Token`, then `Location`
/// ([`Factory::to_compound`]) — because that is what a save re-reads by
/// serialization id to rebuild the resolver, and it is the only serialization
/// of a *resolver* this port needs: a resolver is an identity, a kind and a
/// position (`chain::Resolver`). The packet form (`FriendlyByteBuf`, present
/// in every Java factory too) stays unported: nothing here writes to a network.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the six factories this file ports, and no wildcard
pub enum Factory {
    /// `BuildingRequestResolverFactory` — the building that asked, answering
    /// from its own stock (`BuildingRequestResolver.java:20-50`).
    Building,
    /// `StationRequestResolverFactory` — a station building (the quarry's
    /// `QuarryModule`), answering for a citizen assigned to it through another
    /// building (`StationRequestResolver.java:25-100`, extends
    /// `BuildingRequestResolver`).
    Station,
    /// `WarehouseRequestResolverFactory` — a warehouse answering a
    /// deliverable from the colony's combined stock
    /// (`AbstractWarehouseRequestResolver.java:58-127`).
    Warehouse,
    /// `WarehouseConcreteRequestResolverFactory` — the same warehouse answer,
    /// but counting only concrete deliverables
    /// (`WarehouseConcreteRequestResolver.java:39-78`); the counting rule is
    /// the supply side's, not the factory's.
    WarehouseConcrete,
    /// `DeliveryRequestResolverFactory` — a warehouse's deliverymen
    /// (`DeliveryRequestResolver.java:20-41`).
    Delivery,
    /// `PickupRequestResolverFactory` — a warehouse's deliverymen collecting
    /// from a hut (`PickupRequestResolver.java:18-55`).
    Pickup,
}

impl Factory {
    /// The six, in descending resolver priority. `Building` and `Station`
    /// are `200`, the two warehouse factories `150`; the two deliveryman
    /// factories are `100`, and `Delivery` comes before `Pickup` because that
    /// is the order Java registers them in
    /// (`StandardFactoryControllerInitializer.java:53-54`) — a tie, broken the
    /// one way this port always breaks one (`chain.rs:38-42`).
    pub const ALL: [Factory; 6] = [
        Factory::Building,
        Factory::Station,
        Factory::Warehouse,
        Factory::WarehouseConcrete,
        Factory::Delivery,
        Factory::Pickup,
    ];

    /// The Java class this variant ports, for a log line that names it.
    pub fn name(self) -> &'static str {
        match self {
            Factory::Building => "BuildingRequestResolverFactory",
            Factory::Station => "StationRequestResolverFactory",
            Factory::Warehouse => "WarehouseRequestResolverFactory",
            Factory::WarehouseConcrete => "WarehouseConcreteRequestResolverFactory",
            Factory::Delivery => "DeliveryRequestResolverFactory",
            Factory::Pickup => "PickupRequestResolverFactory",
        }
    }

    /// The class the factory builds — `getFactoryOutputType`
    /// (`BuildingRequestResolverFactory.java:27-30`,
    /// `StationRequestResolverFactory.java:27-31`,
    /// `WarehouseRequestResolverFactory.java:24-30`,
    /// `WarehouseConcreteRequestResolverFactory.java:24-30`,
    /// `DeliveryRequestResolverFactory.java:24-27`,
    /// `PickupRequestResolverFactory.java:32-35`).
    pub fn output(self) -> &'static str {
        match self {
            Factory::Building => "BuildingRequestResolver",
            Factory::Station => "StationRequestResolver",
            Factory::Warehouse => "WarehouseRequestResolver",
            Factory::WarehouseConcrete => "WarehouseConcreteRequestResolver",
            Factory::Delivery => "DeliveryRequestResolver",
            Factory::Pickup => "PickupRequestResolver",
        }
    }

    /// `getFactoryInputType` — `ILOCATION` for all six
    /// (`BuildingRequestResolverFactory.java:33-37`, and the same in the
    /// station, warehouse and concrete-warehouse factories).
    pub fn input(self) -> &'static str {
        INPUT
    }

    /// `getSerializationId`, from `SerializationIdentifierConstants`:
    /// `BUILDER_BASED_RESOLVER_ID = 23` (`:31`),
    /// `STATION_REQUEST_RESOLVER_ID = 58` (`:66`),
    /// `WAREHOUSE_REQUEST_RESOLVER_ID = 17` (`:25`),
    /// `WAREHOUSE_CONCRETE_REQUEST_RESOLVER_ID = 18` (`:26`),
    /// `DELIVERY_REQUEST_RESOLVER_ID = 15` (`:23`),
    /// `PICKUP_REQUEST_RESOLVER_ID = 16` (`:24`).
    ///
    /// Kept because it is the only thing that tells a save which factory wrote
    /// a resolver (`StandardFactoryController.java:225-229`).
    pub fn serial(self) -> i16 {
        match self {
            Factory::Building => 23,
            Factory::Station => 58,
            Factory::Warehouse => 17,
            Factory::WarehouseConcrete => 18,
            Factory::Delivery => 15,
            Factory::Pickup => 16,
        }
    }

    /// The requestable type the produced resolver declares — `getRequestType`:
    /// `TypeConstants.DELIVERABLE` (`BuildingRequestResolver.java:47-50`, which
    /// the station inherits by extending it — `StationRequestResolver.java:25`;
    /// `AbstractWarehouseRequestResolver.java:58-61` for both warehouse
    /// resolvers),
    /// `TypeConstants.DELIVERY` (`DeliveryRequestResolver.java:38-41`),
    /// `TypeConstants.PICKUP` (`PickupRequestResolver.java:52-55`).
    pub fn serves(self) -> Type {
        match self {
            Factory::Building
            | Factory::Station
            | Factory::Warehouse
            | Factory::WarehouseConcrete => Type::Deliverable,
            Factory::Delivery => Type::Delivery,
            Factory::Pickup => Type::Pickup,
        }
    }

    /// Which priority tier the produced resolver belongs to: `200` for the
    /// building (`BuildingRequestResolver.java:41-44`) and for the station,
    /// which inherits that `getPriority` unchanged; `150` for the two
    /// warehouse resolvers (`AbstractWarehouseRequestResolver.java:339-342`,
    /// `CONST_WAREHOUSE_RESOLVER_PRIORITY`); and `100` for the two
    /// deliveryman resolvers, which inherit `AbstractRequestResolver.getPriority`
    /// (`core/AbstractRequestResolver.java:59-62`) and never override it.
    pub fn kind(self) -> Source {
        match self {
            Factory::Building | Factory::Station => Source::Building,
            Factory::Warehouse | Factory::WarehouseConcrete => Source::Warehouse,
            Factory::Delivery | Factory::Pickup => Source::Default,
        }
    }

    /// [`Self::kind`]'s number (`RSConstants.java:11-16`).
    pub fn priority(self) -> i32 {
        self.kind().priority()
    }

    /// Build the resolver this factory produces for `demand` at `site`, taking
    /// one identity from `tokens` — `getNewInstance`
    /// (`BuildingRequestResolverFactory.java:41-45`: the location, then
    /// `factoryController.getNewInstance(TypeConstants.ITOKEN)`).
    ///
    /// The checks are the resolver's own `canResolveRequest`, in the order the
    /// Java applies them: who asked, whether this resolver type even serves
    /// that request, whether this building is the right kind of building, and
    /// whether it still has room. A refusal names which of the four it was.
    ///
    /// **The token is only taken when everything else holds.** Java mints one
    /// in the constructor call, and an id handed out for a resolver that was
    /// then thrown away is a gap in the sequence nobody can explain later.
    pub fn build(
        self,
        demand: Demand<'_>,
        site: &Site<'_>,
        tokens: &mut Tokens,
    ) -> Result<Resolver, FactoryRefusal> {
        let requester = demand.request().requester();
        // Every request in Java comes from an `IRequester`
        // (`requester/IRequester.java:26-31`); the port's is a building kind and
        // a position (`requests/request.rs:112-122`), and an empty kind is the
        // save that could not name one (`requests/request.rs:336`). A resolver
        // built for nobody would then stand at nobody's building.
        if requester.building.trim().is_empty() {
            return Err(FactoryRefusal::NoBuilding { id: demand.id() });
        }
        // `IRequestResolver.canResolveRequest` starts by asking whether this
        // resolver's declared type reaches the request at all
        // (`RequestHandler.java:132-156` builds the candidate list that way).
        // The port states the same membership once, in `chain::Type::accepts`,
        // and reuses it instead of restating "which type is which".
        if !self.serves().accepts(demand.kind()) {
            return Err(FactoryRefusal::TypeNotAccepted {
                building: site.name().to_owned(),
                kind: demand.kind(),
            });
        }
        self.admits(demand, site)?;
        // The ceiling itself is `bounds::Capacity`'s, not restated here: Java has
        // none (`WarehouseRequestQueueModule.java:68-72`), the default admits
        // everything, and the refusal is renamed so a caller of the factory sees
        // "this resolver is full" rather than "this queue is full".
        if let Err(Refusal::QueueFull { limit }) = site.capacity().admits(site.held()) {
            return Err(FactoryRefusal::ResolverFull {
                building: site.name().to_owned(),
                held: site.held(),
                limit,
            });
        }
        Ok(Resolver::building(tokens.take(), self.kind(), site.at()).serving(self.serves()))
    }

    /// The building-side half of `canResolveRequest`: is this the right building
    /// for this resolver, and is it the building that asked?
    ///
    /// One rule per resolver family, all quoted at the check itself. What
    /// [`Site`] cannot say — the station's citizen-and-module conditions
    /// (`StationRequestResolver.java:33,65`), the warehouses' stock totals
    /// (`AbstractWarehouseRequestResolver.java:72`) — is not restated here:
    /// it is the supply side's question (`chain::Supply`), and `MANQUANT.md`
    /// (§2) names the gap rather than this file inventing a site field for it.
    fn admits(self, demand: Demand<'_>, site: &Site<'_>) -> Result<(), FactoryRefusal> {
        let requester = demand.request().requester();
        match self {
            // `BuildingRequestResolver.canResolveForBuilding` opens with
            // `if (building instanceof BuildingWareHouse) return false;`
            // (`:60-63`): a warehouse never answers a deliverable from its own
            // shelves through this resolver, it has a warehouse resolver for
            // that.
            Factory::Building => {
                if site.is_warehouse() {
                    return Err(FactoryRefusal::TypeNotAccepted {
                        building: site.name().to_owned(),
                        kind: demand.kind(),
                    });
                }
                // `AbstractBuildingDependentRequestResolver.canResolveRequest`
                // (`:33-37`): the resolver only answers the requests of **the
                // building it stands in** — `requesterLocation.equals(getLocation())`.
                if site.at() != requester.at {
                    return Err(FactoryRefusal::Elsewhere {
                        requester: requester.at,
                        site: site.at(),
                    });
                }
            }
            // `StationRequestResolver` extends `BuildingRequestResolver`
            // (`:25`) but overrides `canResolveRequest` (`:33`): there is
            // **no** `AbstractBuildingDependent` equality to apply — the
            // request reaches the station through a citizen assigned to both
            // buildings, which `Site` does not model. What survives of
            // `canResolveForBuilding` (`:65`) at this seam is its first
            // check (`:67`): a warehouse station answers nothing.
            Factory::Station => {
                if site.is_warehouse() {
                    return Err(FactoryRefusal::TypeNotAccepted {
                        building: site.name().to_owned(),
                        kind: demand.kind(),
                    });
                }
            }
            // `AbstractWarehouseRequestResolver.canResolveRequest` (`:72`):
            // the resolver stands in a `BuildingWareHouse` — a plain hut is
            // not one — and it does not fulfil its **own** requests (`:76`:
            // "Don't fulfill its own requests"). The stock count that
            // follows (`getWarehouseInternalCount`, `:69`, the concrete
            // variant's `IConcreteDeliverable` rule included) is supply, not
            // site, and no deliveryman is consulted here: `hasCouriers`
            // belongs to `DeliverymenRequestResolver` (`:57-66`), the
            // carrier, not to the warehouse resolver that promises the stock.
            Factory::Warehouse | Factory::WarehouseConcrete => {
                if !site.is_warehouse() {
                    return Err(FactoryRefusal::TypeNotAccepted {
                        building: site.name().to_owned(),
                        kind: demand.kind(),
                    });
                }
                if requester.at == site.at() {
                    return Err(FactoryRefusal::TypeNotAccepted {
                        building: site.name().to_owned(),
                        kind: demand.kind(),
                    });
                }
            }
            // `DeliveryRequestResolver` and `PickupRequestResolver` both begin by
            // looking the location up as an `IWareHouse` and answering `false`
            // when it is not one (`DeliveryRequestResolver.java:28-31`,
            // `PickupRequestResolver.java:39-45`); `DeliverymenRequestResolver.
            // hasCouriers` then demands at least one assigned courier
            // (`:57-66`).
            Factory::Delivery | Factory::Pickup => {
                let Role::Warehouse { couriers } = site.role() else {
                    return Err(FactoryRefusal::TypeNotAccepted {
                        building: site.name().to_owned(),
                        kind: demand.kind(),
                    });
                };
                if couriers == 0 {
                    return Err(FactoryRefusal::NoCourier {
                        building: site.name().to_owned(),
                    });
                }
                // `DeliverymenRequestResolver.java:40-44`: a request filed *by* a
                // warehouse is not carried by that warehouse's own deliverymen —
                // unless it is the same warehouse, which is the one case where
                // the two locations are equal.
                if requester.building == WAREHOUSE && requester.at != site.at() {
                    return Err(FactoryRefusal::TypeNotAccepted {
                        building: site.name().to_owned(),
                        kind: demand.kind(),
                    });
                }
            }
        }
        Ok(())
    }

    /// The saved form of a resolver this factory built — `serialize`
    /// (`WarehouseRequestResolverFactory.java:49-58`: `NBT_TOKEN` first, then
    /// `NBT_LOCATION`; the same two keys, in the same order, in
    /// `StationRequestResolverFactory.java:49-58` and
    /// `WarehouseConcreteRequestResolverFactory.java:49-58`).
    ///
    /// `None` when `resolver` is not one of this factory's — it stands
    /// nowhere, or it declares another factory's type or tier. The guard can
    /// only go that far: `chain::Resolver` carries no factory identity, so a
    /// station resolver and a building resolver (likewise the two warehouse
    /// ones) are the same record but for the token, and it is the
    /// serialization id ([`Self::serial`]) a save uses to choose the factory
    /// that re-reads it — `StandardFactoryController.java:225-229`.
    pub fn to_compound(self, resolver: Resolver) -> Option<Compound> {
        if resolver.kind() != self.kind() || resolver.serves() != self.serves() {
            return None;
        }
        let at = resolver.at()?;
        let token = resolver.token();
        Some(Compound::from([
            (
                NBT_TOKEN.into(),
                Tag::compound([
                    (TOKEN_MSB, Tag::Long(token.msb())),
                    (TOKEN_LSB, Tag::Long(token.lsb())),
                ]),
            ),
            (
                NBT_LOCATION.into(),
                Tag::compound([
                    ("x", Tag::Int(at[0])),
                    ("y", Tag::Int(at[1])),
                    ("z", Tag::Int(at[2])),
                ]),
            ),
        ]))
    }

    /// Reads a resolver back — `deserialize`
    /// (`WarehouseRequestResolverFactory.java:60-70`: the token first, then
    /// the location, into `new WarehouseRequestResolver(location, token)`;
    /// same shape at `StationRequestResolverFactory.java:60-70`).
    ///
    /// A token half or a coordinate missing or of another kind is `None`,
    /// never zero: an identity invented at the origin would be a resolver
    /// nobody built. The resolver that comes back is this factory's own
    /// ([`Self::kind`], [`Self::serves`]) at the saved token and place.
    pub fn from_compound(self, data: &Compound) -> Option<Resolver> {
        let token = data.get(&NBT_TOKEN.into())?;
        let msb = long_in(token, TOKEN_MSB)?;
        let lsb = long_in(token, TOKEN_LSB)?;
        let location = data.get(&NBT_LOCATION.into())?;
        let at = [
            int_in(location, "x")?,
            int_in(location, "y")?,
            int_in(location, "z")?,
        ];
        Some(
            Resolver::building(Token::from_halves(msb, lsb), self.kind(), at)
                .serving(self.serves()),
        )
    }
}

/// A long under `key` in `tag` — a token half, written by
/// [`Factory::to_compound`] as a `Long`. An `Int` widens, as Java's
/// `CompoundTag.getLong` accepts the narrower integer widths; anything else
/// is `None`.
fn long_in(tag: &Tag, key: &str) -> Option<i64> {
    match tag.get(key) {
        Some(Tag::Long(value)) => Some(*value),
        Some(Tag::Int(value)) => Some(i64::from(*value)),
        _ => None,
    }
}

/// An int under `key` in `tag`, in whichever width it was saved — the same
/// tolerance `requests::nbt` keeps for a position (`requests/nbt.rs`).
/// `requests::nbt` itself is private to its module, so the three reads are
/// restated here rather than widened from outside this file's fence.
fn int_in(tag: &Tag, key: &str) -> Option<i32> {
    match tag.get(key) {
        Some(Tag::Int(value)) => Some(*value),
        Some(Tag::Byte(value)) => Some(i32::from(*value)),
        Some(Tag::Short(value)) => Some(i32::from(*value)),
        Some(Tag::Long(value)) => i32::try_from(*value).ok(),
        _ => None,
    }
}

/// One building, as the factories read it: where it stands, what kind it is, and
/// how much room its resolver still has.
///
/// Java passes an `ILocation` and looks the rest up through the manager
/// (`BuildingRequestResolver.java:186`, `DeliverymenRequestResolver.java:52-66`).
/// The port's modules make no game call, so the caller hands the answers over —
/// that is the same split `requests::resolver::Candidate` already makes for
/// stock (`src/requests/resolver.rs:82-116`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Site<'a> {
    name: &'a str,
    at: [i32; 3],
    role: Role,
    held: usize,
    capacity: Capacity,
}

/// What sort of building stands at a [`Site`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: a building either is a warehouse or it is not
pub enum Role {
    /// Any building that is not a warehouse — the case
    /// `BuildingRequestResolver.java:60-63` separates out.
    Hut,
    /// A warehouse, and how many deliverymen are assigned to it
    /// (`DeliverymenRequestResolver.java:57-66`).
    Warehouse { couriers: u32 },
}

impl<'a> Site<'a> {
    /// A plain building: what `WorkerBuildingModule.java:286` and
    /// `NoPrivateCrafterWorkerModule.java:34` give a `BuildingRequestResolver`.
    pub fn hut(name: &'a str, at: [i32; 3]) -> Site<'a> {
        Site {
            name,
            at,
            role: Role::Hut,
            held: 0,
            capacity: Capacity::unbounded(),
        }
    }

    /// A warehouse with `couriers` deliverymen — the only building the two
    /// deliveryman factories accept (`DeliverymenRequestResolver.java:57-66`).
    pub fn warehouse(name: &'a str, at: [i32; 3], couriers: u32) -> Site<'a> {
        Site {
            name,
            at,
            role: Role::Warehouse { couriers },
            held: 0,
            capacity: Capacity::unbounded(),
        }
    }

    /// The same site already holding `held` requests — what the suitability
    /// metric reads in Java (`DeliverymenRequestResolver.java:68-76`) and what
    /// the port's capacity guard counts.
    pub fn with_held(mut self, held: usize) -> Site<'a> {
        self.held = held;
        self
    }

    /// The same site with a ceiling on how many requests it may hold. Not a Java
    /// rule: `WarehouseRequestQueueModule.addRequest` appends without looking
    /// (`:68-72`), and [`Capacity::unbounded`] — the default — is exactly that.
    pub fn with_capacity(mut self, capacity: Capacity) -> Site<'a> {
        self.capacity = capacity;
        self
    }

    pub fn name(&self) -> &'a str {
        self.name
    }

    pub fn at(&self) -> [i32; 3] {
        self.at
    }

    pub fn role(&self) -> Role {
        self.role
    }

    pub fn held(&self) -> usize {
        self.held
    }

    pub fn capacity(&self) -> Capacity {
        self.capacity
    }

    /// Whether this building is a warehouse — the test
    /// `BuildingRequestResolver.java:60-63` makes.
    pub fn is_warehouse(&self) -> bool {
        matches!(self.role, Role::Warehouse { .. })
    }

    /// How many deliverymen are assigned here; zero for anything but a warehouse.
    pub fn couriers(&self) -> u32 {
        match self.role {
            Role::Hut => 0,
            Role::Warehouse { couriers } => couriers,
        }
    }
}

/// A concrete request, as the factories see it: the demand and its type.
///
/// The type is **beside** the request and not inside it — see the module's seam
/// note. Everything else is read from `requests::Request` itself, so there is
/// one description of a request in the crate and not a second, thinner one here.
#[derive(Clone, Copy, Debug)]
pub struct Demand<'a> {
    request: &'a Request,
    kind: Type,
}

impl<'a> Demand<'a> {
    pub fn new(request: &'a Request, kind: Type) -> Demand<'a> {
        Demand { request, kind }
    }

    /// The demand filed in `queue` under `id`, of type `kind`. A queue with no
    /// such request is [`FactoryRefusal::UnknownDemand`] — the id names the
    /// entry that is not there, which is what a log needs.
    pub fn from_queue(queue: &'a Queue, id: i32, kind: Type) -> Result<Demand<'a>, FactoryRefusal> {
        match queue.get(id) {
            Some(request) => Ok(Demand::new(request, kind)),
            None => Err(FactoryRefusal::UnknownDemand { id }),
        }
    }

    pub fn request(&self) -> &'a Request {
        self.request
    }

    /// The requestable type this demand is — supplied by the caller because the
    /// model does not store it (module seam note).
    pub fn kind(&self) -> Type {
        self.kind
    }

    pub fn id(&self) -> i32 {
        self.request.id()
    }

    /// How many are still missing (`requests/request.rs:205-208`). Passed on for
    /// a caller that wants it; **no factory here reads it**, because no Java
    /// factory does (`requestable/IDeliverable.java:24` is the request's field).
    pub fn wanted(&self) -> u32 {
        self.request.outstanding()
    }

    /// The priority the *request* carries (`requests/request.rs:188-190`), not
    /// the resolver's tier. Same warning as [`Self::wanted`].
    pub fn priority(&self) -> i32 {
        self.request.priority()
    }

    /// Where the building that asked stands — the only field of the request a
    /// factory reads, through `requester/` (`BuildingRequestResolver.java:26-38`).
    pub fn requester_at(&self) -> [i32; 3] {
        self.request.requester().at
    }
}

/// One row of [`dispatch`]: a factory that could answer a request of a given
/// type, and whether this port has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: a row is ported, unported, or not location-based at all
pub enum Choice {
    /// A factory this file builds from a [`Site`].
    Ported(Factory),
    /// A factory Java has for this type and this port does not have yet. It
    /// takes an `ILocation` (`getFactoryInputType`), so it is a candidate **at
    /// this building** — its absence is the reason something is not built here.
    Unported {
        /// The Java class, named so the gap can be closed by its name.
        java: &'static str,
        /// Its `getSerializationId`, from `SerializationIdentifierConstants`.
        serial: i16,
        /// The resolver priority it answers at (`RSConstants.java:11-16`).
        priority: i32,
    },
    /// A factory that is not built from a location: it takes the request manager
    /// itself (`StandardPlayerRequestResolverFactory.java:44-48`,
    /// `StandardRetryingRequestResolverFactory.java:40-44`), so no [`Site`] can
    /// ask for it. The colony creates it once, outside this file.
    ColonyWide {
        java: &'static str,
        serial: i16,
        priority: i32,
    },
}

impl Choice {
    /// The resolver priority this row answers at — the sort key Java applies at
    /// `RequestHandler.java:158-159`.
    pub fn priority(self) -> i32 {
        match self {
            Choice::Ported(factory) => factory.priority(),
            Choice::Unported { priority, .. } | Choice::ColonyWide { priority, .. } => priority,
        }
    }

    /// The factory this row is about, in a form a log can print: the ported
    /// factory's Java name, or the unported class's own.
    pub fn java(self) -> &'static str {
        match self {
            Choice::Ported(factory) => factory.name(),
            Choice::Unported { java, .. } | Choice::ColonyWide { java, .. } => java,
        }
    }

    /// The ported factory, or `None` for a row this port cannot build.
    pub fn ported(self) -> Option<Factory> {
        match self {
            Choice::Ported(factory) => Some(factory),
            Choice::Unported { .. } | Choice::ColonyWide { .. } => None,
        }
    }
}

/// Every deliverable-shaped type reaches the same six resolvers, in this order:
/// the building itself (200), a station (200, a `BuildingRequestResolver`
/// subclass — `StationRequestResolver.java:25`), a warehouse (150, twice: the
/// general and the "concrete" one, serials 17 and 18), then the two crafting
/// *request* resolvers (125, `PrivateWorkerCraftingRequestResolver.java:87-90`,
/// `PublicWorkerCraftingRequestResolver.java:100-103`), which declare
/// `IDeliverable` (`core/AbstractCraftingRequestResolver.java:80-83`). The
/// first four rows are ported; the two crafting rows stay `Unported` because
/// their resolver classes are not ported — marking them ported would lie on
/// the fallback path `construct` reports (`MANQUANT.md` §2).
const DELIVERABLE: &[Choice] = &[
    Choice::Ported(Factory::Building),
    Choice::Ported(Factory::Station),
    Choice::Ported(Factory::Warehouse),
    Choice::Ported(Factory::WarehouseConcrete),
    Choice::Unported {
        java: "PrivateWorkerCraftingRequestResolverFactory",
        serial: 19,
        priority: 125,
    },
    Choice::Unported {
        java: "PublicWorkerCraftingRequestResolverFactory",
        serial: 20,
        priority: 125,
    },
];

/// A `Delivery` is not an `IDeliverable` (`IDeliverable.java:9` is the other way
/// round), so exactly one factory serves it, at 100, plus the colony-wide player
/// resolver every type falls back to.
const DELIVERY: &[Choice] = &[
    Choice::Ported(Factory::Delivery),
    Choice::ColonyWide {
        java: "StandardPlayerRequestResolverFactory",
        serial: 24,
        priority: 0,
    },
];

/// Same shape as [`DELIVERY`], with `PickupRequestResolver.java:52-55` instead.
const PICKUP: &[Choice] = &[
    Choice::Ported(Factory::Pickup),
    Choice::ColonyWide {
        java: "StandardPlayerRequestResolverFactory",
        serial: 24,
        priority: 0,
    },
];

/// A crafting *production* request is served by the two production resolvers,
/// which extend `AbstractRequestResolver` and never override its priority
/// (`core/AbstractCraftingProductionResolver.java:32-58`), so they answer at 100.
const CRAFTING: &[Choice] = &[
    Choice::Unported {
        java: "PrivateWorkerCraftingProductionResolverFactory",
        serial: 21,
        priority: 100,
    },
    Choice::Unported {
        java: "PublicWorkerCraftingProductionResolverFactory",
        serial: 22,
        priority: 100,
    },
    Choice::ColonyWide {
        java: "StandardPlayerRequestResolverFactory",
        serial: 24,
        priority: 0,
    },
];

/// A bare `IRequestable` is reached by the player resolver only — the one
/// resolver that declares exactly that (`StandardPlayerRequestResolver.java:59-62`).
const REQUESTABLE: &[Choice] = &[Choice::ColonyWide {
    java: "StandardPlayerRequestResolverFactory",
    serial: 24,
    priority: 0,
}];

/// `IRetryable` reaches the retrying resolver (50,
/// `StandardRetryingRequestResolver.java:140-143`) and then the player one.
const RETRYABLE: &[Choice] = &[
    Choice::ColonyWide {
        java: "StandardRetryingRequestResolverFactory",
        serial: 25,
        priority: 50,
    },
    Choice::ColonyWide {
        java: "StandardPlayerRequestResolverFactory",
        serial: 24,
        priority: 0,
    },
];

/// The eight types of `chain::Type`, listed so a test can prove the table has no
/// hole. `chain::Type` has no `ALL` of its own and this file may not add one
/// there; the list is the only copy.
pub const TYPES: [Type; 8] = [
    Type::Requestable,
    Type::Retryable,
    Type::Deliverable,
    Type::Delivery,
    Type::Pickup,
    Type::Tool,
    Type::Food,
    Type::Crafting,
];

/// The factories that could answer a request of `kind`, in the order they are
/// tried: descending resolver priority, then declaration order —
/// `RequestHandler.java:158-161`.
///
/// `Tool` and `Food` are `IDeliverable`s (`requestable/Tool.java:22`,
/// `requestable/Food.java:25`), so they share the deliverable row rather than
/// getting a row of their own; that is what `Type::accepts` already says
/// (`chain.rs:86-113`), and repeating the list would let the two drift apart.
pub fn dispatch(kind: Type) -> &'static [Choice] {
    match kind {
        Type::Requestable => REQUESTABLE,
        Type::Retryable => RETRYABLE,
        Type::Deliverable | Type::Tool | Type::Food => DELIVERABLE,
        Type::Delivery => DELIVERY,
        Type::Pickup => PICKUP,
        Type::Crafting => CRAFTING,
    }
}

/// Build the resolver for `demand` at `site`, by the first factory that answers.
///
/// This is the whole point of the file: a request with no resolver stays in the
/// queue forever, and delivery, pickup and construction all wait on it. The walk
/// is [`dispatch`]'s order, and the precedence when nothing builds is the
/// module's documented one: a missing location factory first, then the refusal a
/// ported factory gave, then a colony-wide resolver.
pub fn construct(
    demand: Demand<'_>,
    site: &Site<'_>,
    tokens: &mut Tokens,
) -> Result<Resolver, FactoryRefusal> {
    let mut refused: Option<FactoryRefusal> = None;
    let mut missing: Option<FactoryRefusal> = None;
    let mut colony_wide: Option<FactoryRefusal> = None;

    for choice in dispatch(demand.kind()) {
        match *choice {
            Choice::Ported(factory) => match factory.build(demand, site, tokens) {
                Ok(resolver) => return Ok(resolver),
                // The first ported refusal is kept: it is the answer the nearest
                // building gave, and a later one is a lower tier that only got
                // asked because the higher one said no.
                Err(cause) => refused = refused.or(Some(cause)),
            },
            Choice::Unported { java, serial, .. } => {
                missing = missing.or(Some(FactoryRefusal::NotPorted {
                    kind: demand.kind(),
                    java,
                    serial,
                }));
            }
            Choice::ColonyWide { java, serial, .. } => {
                colony_wide = colony_wide.or(Some(FactoryRefusal::ColonyWide {
                    kind: demand.kind(),
                    java,
                    serial,
                }));
            }
        }
    }

    if let Some(cause) = missing {
        return Err(cause);
    }
    if let Some(cause) = refused {
        return Err(cause);
    }
    if let Some(cause) = colony_wide {
        return Err(cause);
    }
    // Unreachable with the rows above; here so that an emptied row is a refusal
    // with a name rather than a `None` a caller would never notice.
    Err(FactoryRefusal::NoFactory {
        kind: demand.kind(),
    })
}

/// Why a factory did not produce a resolver, named.
///
/// Java answers `false` and moves on (`IRequestResolver.canResolveRequest:34-40`),
/// so "the warehouse has no courier", "this is not the building that asked" and
/// "another building is already full" are the same `false` in a log. Each is its
/// own variant here, for the reason `colony_requests::Refusal` gives: a caller
/// that cannot tell them apart retries the wrong thing.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum FactoryRefusal {
    /// The request names no building: `requests::Requester::building` is empty,
    /// which is what a save with a missing `type` reads back as
    /// (`requests/request.rs:336`). Java has no such request —
    /// `requester/IRequester.java:26-31` always yields a location — so this is
    /// the port refusing its own repaired data instead of building a resolver at
    /// nobody's hut.
    NoBuilding { id: i32 },
    /// The building that asked is not the building the resolver stands in —
    /// `AbstractBuildingDependentRequestResolver.java:33-37` demands the two
    /// locations be equal.
    Elsewhere { requester: [i32; 3], site: [i32; 3] },
    /// This building cannot host this kind of resolver: a warehouse refuses the
    /// building and station resolvers (`BuildingRequestResolver.java:60-63`,
    /// `StationRequestResolver.java:67`), a plain hut refuses the warehouse
    /// ones, a warehouse does not deliver to another warehouse
    /// (`DeliverymenRequestResolver.java:40-44`), and a warehouse does not
    /// fulfil its own requests (`AbstractWarehouseRequestResolver.java:76`).
    ///
    /// `building` is always the **site** — the place the resolver would stand —
    /// because the variant is about hosting; the request's own side of the rule
    /// (which type it is, who filed it) is in `kind` and in the demand.
    TypeNotAccepted { building: String, kind: Type },
    /// The warehouse is the right building for a deliveryman resolver and has no
    /// deliveryman assigned — `DeliverymenRequestResolver.hasCouriers`
    /// (`:57-66`).
    NoCourier { building: String },
    /// The resolver already holds the most it may. **Not a Java rule**: the
    /// warehouse queue is an unbounded `List` (`WarehouseRequestQueueModule.java:68-72`)
    /// and this is the port's own ceiling ([`Capacity`]), off by default.
    ResolverFull {
        building: String,
        held: usize,
        limit: usize,
    },
    /// Java has a factory for this type, it takes an `ILocation`, and this port
    /// does not have it. `java` and `serial` name exactly what to port.
    NotPorted {
        kind: Type,
        java: &'static str,
        serial: i16,
    },
    /// The only resolver that would answer this type is created from the request
    /// manager, not from a building (`StandardPlayerRequestResolverFactory.java:44-48`),
    /// so no [`Site`] can ask for it. `construct` is the wrong door for it.
    ColonyWide {
        kind: Type,
        java: &'static str,
        serial: i16,
    },
    /// No factory at all for this type. Java has none either; the port says so
    /// rather than answering `None`.
    NoFactory { kind: Type },
    /// The queue holds no request with this id.
    UnknownDemand { id: i32 },
}

impl FactoryRefusal {
    /// A stable name for logs and tests, namespaced like the rest of
    /// `colony_requests` so it can never be mistaken for a `lang` key.
    pub fn name(&self) -> &'static str {
        match self {
            Self::NoBuilding { .. } => "requestsystem.factory.no_building",
            Self::Elsewhere { .. } => "requestsystem.factory.elsewhere",
            Self::TypeNotAccepted { .. } => "requestsystem.factory.type",
            Self::NoCourier { .. } => "requestsystem.factory.no_courier",
            Self::ResolverFull { .. } => "requestsystem.factory.full",
            Self::NotPorted { .. } => "requestsystem.factory.unported",
            Self::ColonyWide { .. } => "requestsystem.factory.colony_wide",
            Self::NoFactory { .. } => "requestsystem.factory.none",
            Self::UnknownDemand { .. } => "requestsystem.factory.unknown",
        }
    }

    /// One line for a log, with the detail the name alone cannot carry: which
    /// building, which type, which Java class, which limit.
    ///
    /// Separate from [`Display`](std::fmt::Display), which stays the bare name
    /// like every other refusal in this crate.
    pub fn explain(&self) -> String {
        match self {
            Self::NoBuilding { id } => {
                format!("request {id} names no building to stand a resolver in")
            }
            Self::Elsewhere { requester, site } => format!(
                "the resolver stands at {site:?} but the request comes from {requester:?}"
            ),
            Self::TypeNotAccepted { building, kind } => {
                format!("{building} does not host a {} resolver", type_name(*kind))
            }
            Self::NoCourier { building } => {
                format!("{building} has no deliveryman assigned")
            }
            Self::ResolverFull { building, held, limit } => {
                format!("{building} already holds {held} requests, its limit is {limit}")
            }
            Self::NotPorted { kind, java, serial } => format!(
                "{} would be answered by {java} (serialization id {serial}), which this port does not have",
                type_name(*kind)
            ),
            Self::ColonyWide { kind, java, serial } => format!(
                "{} is only answered by {java} (serialization id {serial}), which is built from {MANAGER_INPUT}, not from a building",
                type_name(*kind)
            ),
            Self::NoFactory { kind } => {
                format!("{} has no factory at all", type_name(*kind))
            }
            Self::UnknownDemand { id } => format!("no request {id} in the queue"),
        }
    }
}

impl std::fmt::Display for FactoryRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for FactoryRefusal {}

/// The name a log uses for a requestable type. The `Type` enum is `chain`'s and
/// has no `as_str`; this is the one place the port spells them.
fn type_name(kind: Type) -> &'static str {
    match kind {
        Type::Requestable => "IRequestable",
        Type::Retryable => "IRetryable",
        Type::Deliverable => "IDeliverable",
        Type::Delivery => "Delivery",
        Type::Pickup => "Pickup",
        Type::Tool => "Tool",
        Type::Food => "Food",
        Type::Crafting => "AbstractCrafting",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony_requests::{assign_to, Assignment, Step};
    use crate::inventory::ItemName;
    use crate::requests::{Queue, Requester, State};

    const HUT: [i32; 3] = [10, 64, 10];
    const DEPOT: [i32; 3] = [40, 64, 10];

    fn ladder() -> ItemName {
        ItemName::new("minecraft:ladder").expect("a valid name")
    }

    fn asking(id: i32, count: u32, at: [i32; 3], building: &str) -> Request {
        Request::new(id, ladder(), count, 1, Requester::new(building, at))
            .expect("a nonzero request")
    }

    /// The ordinary case: a hut asking its own building for a deliverable.
    fn worker_request() -> Request {
        asking(1, 8, HUT, "minecolonies:blockhutbuilder")
    }

    /// A delivery filed by that same hut, carried by a warehouse's deliverymen.
    fn courier_request() -> Request {
        asking(2, 4, HUT, "minecolonies:blockhutbuilder")
    }

    fn hut() -> Site<'static> {
        Site::hut("minecolonies:blockhutbuilder", HUT)
    }

    fn depot() -> Site<'static> {
        Site::warehouse(WAREHOUSE, DEPOT, 2)
    }

    fn factory_of(resolver: &Resolver) -> Option<Factory> {
        Factory::ALL.into_iter().find(|factory| {
            factory.serves() == resolver.serves() && factory.kind() == resolver.kind()
        })
    }

    #[test]
    fn the_six_factories_are_the_ones_the_java_registers() {
        let expected = [
            (
                Factory::Building,
                "BuildingRequestResolverFactory",
                "BuildingRequestResolver",
                23,
            ),
            (
                Factory::Station,
                "StationRequestResolverFactory",
                "StationRequestResolver",
                58,
            ),
            (
                Factory::Warehouse,
                "WarehouseRequestResolverFactory",
                "WarehouseRequestResolver",
                17,
            ),
            (
                Factory::WarehouseConcrete,
                "WarehouseConcreteRequestResolverFactory",
                "WarehouseConcreteRequestResolver",
                18,
            ),
            (
                Factory::Delivery,
                "DeliveryRequestResolverFactory",
                "DeliveryRequestResolver",
                15,
            ),
            (
                Factory::Pickup,
                "PickupRequestResolverFactory",
                "PickupRequestResolver",
                16,
            ),
        ];
        for (factory, name, output, serial) in expected {
            assert_eq!(factory.name(), name);
            assert_eq!(factory.output(), output);
            assert_eq!(factory.serial(), serial, "SerializationIdentifierConstants");
            assert_eq!(factory.input(), INPUT, "getFactoryInputType is ILocation");
        }
        assert_eq!(Factory::ALL.len(), 6);
    }

    #[test]
    fn the_priorities_and_types_are_the_resolver_classes_own() {
        assert_eq!(
            Factory::Building.priority(),
            200,
            "CONST_BUILDING_RESOLVER_PRIORITY"
        );
        assert_eq!(
            Factory::Station.priority(),
            200,
            "inherited from BuildingRequestResolver:41-44"
        );
        assert_eq!(
            Factory::Warehouse.priority(),
            150,
            "CONST_WAREHOUSE_RESOLVER_PRIORITY, AbstractWarehouseRequestResolver:339"
        );
        assert_eq!(Factory::WarehouseConcrete.priority(), 150);
        assert_eq!(
            Factory::Delivery.priority(),
            100,
            "AbstractRequestResolver:59-62"
        );
        assert_eq!(Factory::Pickup.priority(), 100);
        assert_eq!(
            Factory::Building.serves(),
            Type::Deliverable,
            "BuildingRequestResolver:47-50"
        );
        assert_eq!(
            Factory::Station.serves(),
            Type::Deliverable,
            "StationRequestResolver extends BuildingRequestResolver:25"
        );
        assert_eq!(Factory::Warehouse.serves(), Type::Deliverable);
        assert_eq!(Factory::WarehouseConcrete.serves(), Type::Deliverable);
        assert_eq!(Factory::Station.kind(), Source::Building);
        assert_eq!(Factory::Warehouse.kind(), Source::Warehouse);
        assert_eq!(Factory::WarehouseConcrete.kind(), Source::Warehouse);
        assert_eq!(
            Factory::Delivery.serves(),
            Type::Delivery,
            "DeliveryRequestResolver:38-41"
        );
        assert_eq!(
            Factory::Pickup.serves(),
            Type::Pickup,
            "PickupRequestResolver:52-55"
        );
        assert_eq!(
            Factory::Building.kind().priority(),
            Factory::Building.priority()
        );
    }

    #[test]
    fn every_type_of_the_chain_has_a_row_and_the_rows_are_ordered() {
        for kind in TYPES {
            let row = dispatch(kind);
            assert!(!row.is_empty(), "{kind:?} has no row at all");
            for pair in row.windows(2) {
                assert!(
                    pair[0].priority() >= pair[1].priority(),
                    "{kind:?}: {:?} at {} is listed before {:?} at {}",
                    pair[0].java(),
                    pair[0].priority(),
                    pair[1].java(),
                    pair[1].priority()
                );
            }
        }
        // A `Tool` is an `IDeliverable`, so it shares that row rather than
        // getting one of its own (chain::Type::supertypes).
        assert_eq!(dispatch(Type::Tool), dispatch(Type::Deliverable));
        assert_eq!(dispatch(Type::Food), dispatch(Type::Deliverable));
    }

    #[test]
    fn a_ported_row_only_ever_declares_a_type_that_accepts_its_request() {
        // The table and `chain::Type::accepts` must agree, or the factory would
        // build a resolver the chain then refuses to ask.
        for kind in TYPES {
            for choice in dispatch(kind) {
                if let Some(factory) = choice.ported() {
                    assert!(
                        factory.serves().accepts(kind),
                        "{} on a {kind:?} row",
                        factory.name()
                    );
                }
            }
        }
    }

    #[test]
    fn the_deliverable_row_is_javas_six_tiers_in_order() {
        let row: Vec<&str> = dispatch(Type::Deliverable)
            .iter()
            .map(|c| c.java())
            .collect();
        assert_eq!(
            row,
            vec![
                "BuildingRequestResolverFactory",
                "StationRequestResolverFactory",
                "WarehouseRequestResolverFactory",
                "WarehouseConcreteRequestResolverFactory",
                "PrivateWorkerCraftingRequestResolverFactory",
                "PublicWorkerCraftingRequestResolverFactory",
            ]
        );
        let priorities: Vec<i32> = dispatch(Type::Deliverable)
            .iter()
            .map(|c| c.priority())
            .collect();
        assert_eq!(priorities, vec![200, 200, 150, 150, 125, 125]);
    }

    #[test]
    fn serials_58_17_and_18_are_ported_and_19_20_stay_unported() {
        let row = dispatch(Type::Deliverable);
        for (factory, serial) in [
            (Factory::Station, 58),
            (Factory::Warehouse, 17),
            (Factory::WarehouseConcrete, 18),
        ] {
            assert_eq!(factory.serial(), serial);
            assert!(
                row.iter().any(|choice| choice.ported() == Some(factory)),
                "serial {serial} must render a ported factory, not a refusal"
            );
            assert!(
                !row.iter().any(|choice| matches!(
                    choice,
                    &Choice::Unported { serial: s, .. } if *s == serial
                )),
                "serial {serial} is no longer Unported"
            );
        }
        // The two crafting rows stay Unported: their resolver classes are not
        // ported, and a ported row there would lie on the fallback path.
        for (java, serial) in [
            ("PrivateWorkerCraftingRequestResolverFactory", 19),
            ("PublicWorkerCraftingRequestResolverFactory", 20),
        ] {
            assert!(
                row.iter().any(|choice| matches!(
                    choice,
                    &Choice::Unported { serial: s, java: j, .. }
                        if *s == serial && *j == java
                )),
                "{java} (serial {serial}) stays Unported"
            );
        }
    }

    #[test]
    fn station_and_warehouse_factories_mint_fresh_tokens_and_round_trip_their_resolver() {
        const STATION: [i32; 3] = [20, 64, 20];
        // The station stands at its own hut and answers a request filed
        // elsewhere (its `canResolveRequest` override has no location
        // equality — see `admits`); the warehouse pair stand at the depot
        // answering the builder hut's request.
        let cases = [
            (
                Factory::Station,
                asking(21, 8, HUT, "minecolonies:blockhutbuilder"),
                Site::hut("minecolonies:blockhutquarry", STATION),
            ),
            (
                Factory::Warehouse,
                asking(22, 8, HUT, "minecolonies:blockhutbuilder"),
                depot(),
            ),
            (
                Factory::WarehouseConcrete,
                asking(23, 8, HUT, "minecolonies:blockhutbuilder"),
                depot(),
            ),
        ];
        let mut tokens = Tokens::new();
        for (factory, request, site) in cases {
            let first = factory
                .build(Demand::new(&request, Type::Deliverable), &site, &mut tokens)
                .expect("built at its site");
            let second = factory
                .build(Demand::new(&request, Type::Deliverable), &site, &mut tokens)
                .expect("built again");
            // `getNewInstance(controller, location)` mints a fresh token every
            // time (StationRequestResolverFactory.java:41-45,
            // WarehouseRequestResolverFactory.java:38-47).
            assert_ne!(
                first.token(),
                second.token(),
                "{}: two constructions, two tokens",
                factory.name()
            );
            assert_eq!(
                (first.at(), second.at()),
                (Some(site.at()), Some(site.at()))
            );
            for resolver in [first, second] {
                let data = factory
                    .to_compound(resolver)
                    .expect("this factory's resolver saves as Token, then Location");
                assert_eq!(
                    factory.from_compound(&data),
                    Some(resolver),
                    "{}: the NBT round trip keeps token and location",
                    factory.name()
                );
            }
        }
        assert_eq!(
            Factory::Warehouse.to_compound(Resolver::player(Token::new(9))),
            None,
            "a resolver that stands nowhere does not save"
        );
        assert_eq!(Factory::Station.from_compound(&Compound::new()), None);
    }

    #[test]
    fn the_station_refuses_a_warehouse_and_the_warehouses_refuse_a_hut_and_their_own_requests() {
        let mut tokens = Tokens::new();
        let own = asking(24, 8, DEPOT, WAREHOUSE);
        assert_eq!(
            Factory::Station.build(Demand::new(&own, Type::Deliverable), &depot(), &mut tokens),
            Err(FactoryRefusal::TypeNotAccepted {
                building: WAREHOUSE.to_owned(),
                kind: Type::Deliverable,
            }),
            "StationRequestResolver.java:67"
        );
        let request = worker_request();
        for factory in [Factory::Warehouse, Factory::WarehouseConcrete] {
            assert_eq!(
                factory.build(
                    Demand::new(&request, Type::Deliverable),
                    &hut(),
                    &mut tokens
                ),
                Err(FactoryRefusal::TypeNotAccepted {
                    building: "minecolonies:blockhutbuilder".to_owned(),
                    kind: Type::Deliverable,
                }),
                "{} needs a BuildingWareHouse",
                factory.name()
            );
            assert_eq!(
                factory.build(Demand::new(&own, Type::Deliverable), &depot(), &mut tokens),
                Err(FactoryRefusal::TypeNotAccepted {
                    building: WAREHOUSE.to_owned(),
                    kind: Type::Deliverable,
                }),
                "{} does not fulfil its own requests (AbstractWarehouseRequestResolver.java:76)",
                factory.name()
            );
        }
        assert_eq!(tokens.peek().as_u128(), 1, "refusals mint no token");
    }

    #[test]
    fn a_warehouse_resolver_needs_no_courier_where_a_deliveryman_one_does() {
        let request = worker_request();
        let empty = Site::warehouse(WAREHOUSE, DEPOT, 0);
        let mut tokens = Tokens::new();
        for factory in [Factory::Warehouse, Factory::WarehouseConcrete] {
            let resolver = factory
                .build(
                    Demand::new(&request, Type::Deliverable),
                    &empty,
                    &mut tokens,
                )
                .expect("the warehouse resolver promises stock; it carries nothing");
            assert_eq!(resolver.priority(), 150);
        }
        assert!(
            Factory::Delivery
                .build(Demand::new(&request, Type::Delivery), &empty, &mut tokens)
                .is_err(),
            "contrast: DeliverymenRequestResolver.hasCouriers (:57-66)"
        );
    }

    #[test]
    fn a_delivery_row_holds_one_location_factory_and_the_player_fallback() {
        let row = dispatch(Type::Delivery);
        assert_eq!(row.len(), 2);
        assert_eq!(row[0].ported(), Some(Factory::Delivery));
        assert!(matches!(row[1], Choice::ColonyWide { priority: 0, .. }));
        assert_eq!(dispatch(Type::Pickup)[0].ported(), Some(Factory::Pickup));
    }

    #[test]
    fn a_crafting_request_has_no_ported_factory_and_the_row_says_which_two() {
        let row = dispatch(Type::Crafting);
        assert!(row.iter().all(|choice| choice.ported().is_none()));
        let names: Vec<&str> = row.iter().map(|c| c.java()).collect();
        assert_eq!(
            names[..2],
            [
                "PrivateWorkerCraftingProductionResolverFactory",
                "PublicWorkerCraftingProductionResolverFactory",
            ]
        );
        assert_eq!(
            dispatch(Type::Requestable).len(),
            1,
            "only the player resolver"
        );
        assert_eq!(
            dispatch(Type::Retryable)[0].priority(),
            50,
            "the retrying resolver"
        );
    }

    #[test]
    fn the_building_factory_builds_a_200_resolver_where_the_request_comes_from() {
        let request = worker_request();
        let mut tokens = Tokens::new();
        let resolver = Factory::Building
            .build(
                Demand::new(&request, Type::Deliverable),
                &hut(),
                &mut tokens,
            )
            .expect("a hut answers its own deliverable");
        assert_eq!(resolver.serves(), Type::Deliverable);
        assert_eq!(resolver.kind(), Source::Building);
        assert_eq!(resolver.priority(), 200);
        assert_eq!(resolver.at(), Some(HUT));
        assert!(resolver.is_positional());
        assert_eq!(resolver.token().as_u128(), 1, "the first identity");
        assert_eq!(factory_of(&resolver), Some(Factory::Building));
    }

    #[test]
    fn a_delivery_factory_builds_a_deliveryman_resolver_at_its_warehouse() {
        let request = courier_request();
        let mut tokens = Tokens::new();
        let resolver = Factory::Delivery
            .build(Demand::new(&request, Type::Delivery), &depot(), &mut tokens)
            .expect("a warehouse with couriers carries deliveries");
        assert_eq!(resolver.serves(), Type::Delivery);
        assert_eq!(
            resolver.kind(),
            Source::Default,
            "AbstractRequestResolver:59-62"
        );
        assert_eq!(resolver.priority(), 100);
        assert_eq!(
            resolver.at(),
            Some(DEPOT),
            "the resolver stands in the warehouse"
        );
        assert_eq!(factory_of(&resolver), Some(Factory::Delivery));
    }

    #[test]
    fn a_pickup_factory_builds_a_pickup_resolver_and_not_a_delivery_one() {
        let request = courier_request();
        let mut tokens = Tokens::new();
        let resolver = Factory::Pickup
            .build(Demand::new(&request, Type::Pickup), &depot(), &mut tokens)
            .expect("a warehouse with couriers collects too");
        assert_eq!(resolver.serves(), Type::Pickup);
        assert_eq!(factory_of(&resolver), Some(Factory::Pickup));
        assert_eq!(
            Factory::Pickup.build(Demand::new(&request, Type::Delivery), &depot(), &mut tokens),
            Err(FactoryRefusal::TypeNotAccepted {
                building: WAREHOUSE.to_owned(),
                kind: Type::Delivery,
            }),
            "PickupRequestResolver declares Pickup and nothing else"
        );
    }

    #[test]
    fn each_resolver_takes_the_next_identity_and_a_refusal_takes_none() {
        let request = courier_request();
        let mut tokens = Tokens::new();
        let first = Factory::Delivery
            .build(Demand::new(&request, Type::Delivery), &depot(), &mut tokens)
            .expect("built");
        let second = Factory::Pickup
            .build(Demand::new(&request, Type::Pickup), &depot(), &mut tokens)
            .expect("built");
        assert_eq!(first.token().as_u128(), 1);
        assert_eq!(second.token().as_u128(), 2);
        assert_ne!(first.token(), second.token());
        // A refusal must not burn an id: the next build still gets three.
        let no_courier = Site::warehouse(WAREHOUSE, DEPOT, 0);
        assert!(Factory::Delivery
            .build(
                Demand::new(&request, Type::Delivery),
                &no_courier,
                &mut tokens
            )
            .is_err());
        assert_eq!(tokens.peek().as_u128(), 3);
    }

    #[test]
    fn a_request_that_names_no_building_is_refused_by_id() {
        let request = asking(9, 2, HUT, "");
        let mut tokens = Tokens::new();
        assert_eq!(
            Factory::Building.build(
                Demand::new(&request, Type::Deliverable),
                &hut(),
                &mut tokens
            ),
            Err(FactoryRefusal::NoBuilding { id: 9 })
        );
        assert_eq!(tokens.peek().as_u128(), 1, "no identity was handed out");
    }

    #[test]
    fn the_building_resolver_only_answers_the_building_it_stands_in() {
        let request = worker_request();
        let mut tokens = Tokens::new();
        let elsewhere = Site::hut("minecolonies:blockhutbuilder", [99, 64, 99]);
        assert_eq!(
            Factory::Building.build(
                Demand::new(&request, Type::Deliverable),
                &elsewhere,
                &mut tokens
            ),
            Err(FactoryRefusal::Elsewhere {
                requester: HUT,
                site: [99, 64, 99]
            })
        );
        assert_eq!(tokens.peek().as_u128(), 1);
    }

    #[test]
    fn a_warehouse_refuses_the_building_resolver_and_says_why() {
        let request = asking(3, 8, DEPOT, WAREHOUSE);
        let mut tokens = Tokens::new();
        assert_eq!(
            Factory::Building.build(
                Demand::new(&request, Type::Deliverable),
                &depot(),
                &mut tokens
            ),
            Err(FactoryRefusal::TypeNotAccepted {
                building: WAREHOUSE.to_owned(),
                kind: Type::Deliverable,
            }),
            "BuildingRequestResolver.java:60-63"
        );
    }

    #[test]
    fn a_hut_that_is_not_a_warehouse_refuses_deliveries_and_pickups() {
        let request = worker_request();
        let mut tokens = Tokens::new();
        for factory in [Factory::Delivery, Factory::Pickup] {
            let kind = factory.serves();
            assert_eq!(
                factory.build(Demand::new(&request, kind), &hut(), &mut tokens),
                Err(FactoryRefusal::TypeNotAccepted {
                    building: "minecolonies:blockhutbuilder".to_owned(),
                    kind,
                }),
                "{} needs an IWareHouse",
                factory.name()
            );
        }
    }

    #[test]
    fn a_warehouse_with_no_deliveryman_refuses_both_deliveryman_factories() {
        let request = courier_request();
        let empty = Site::warehouse(WAREHOUSE, DEPOT, 0);
        let mut tokens = Tokens::new();
        for factory in [Factory::Delivery, Factory::Pickup] {
            assert_eq!(
                factory.build(Demand::new(&request, factory.serves()), &empty, &mut tokens),
                Err(FactoryRefusal::NoCourier {
                    building: WAREHOUSE.to_owned()
                }),
                "hasCouriers:57-66"
            );
        }
        assert_eq!(empty.couriers(), 0);
        assert_eq!(depot().couriers(), 2);
        assert_eq!(hut().couriers(), 0, "a plain hut has none");
    }

    #[test]
    fn a_warehouse_does_not_carry_a_request_filed_by_another_warehouse() {
        let other = [70, 64, 70];
        let request = asking(4, 2, other, WAREHOUSE);
        let mut tokens = Tokens::new();
        assert_eq!(
            Factory::Delivery.build(Demand::new(&request, Type::Delivery), &depot(), &mut tokens),
            Err(FactoryRefusal::TypeNotAccepted {
                building: WAREHOUSE.to_owned(),
                kind: Type::Delivery,
            }),
            "DeliverymenRequestResolver.java:40-44"
        );
        // The same warehouse asking itself is allowed: the two locations are equal.
        let own = asking(5, 2, DEPOT, WAREHOUSE);
        assert!(Factory::Delivery
            .build(Demand::new(&own, Type::Delivery), &depot(), &mut tokens)
            .is_ok());
    }

    #[test]
    fn a_factory_refuses_a_request_type_it_does_not_serve() {
        let request = worker_request();
        let mut tokens = Tokens::new();
        assert_eq!(
            Factory::Building.build(Demand::new(&request, Type::Delivery), &hut(), &mut tokens),
            Err(FactoryRefusal::TypeNotAccepted {
                building: "minecolonies:blockhutbuilder".to_owned(),
                kind: Type::Delivery,
            }),
            "Type::Deliverable does not accept a Delivery"
        );
    }

    #[test]
    fn a_resolver_at_its_ceiling_refuses_the_next_request() {
        let request = courier_request();
        let mut tokens = Tokens::new();
        let full = depot().with_held(3).with_capacity(Capacity::with_limit(3));
        assert_eq!(
            Factory::Delivery.build(Demand::new(&request, Type::Delivery), &full, &mut tokens),
            Err(FactoryRefusal::ResolverFull {
                building: WAREHOUSE.to_owned(),
                held: 3,
                limit: 3,
            })
        );
        let room = depot().with_held(2).with_capacity(Capacity::with_limit(3));
        assert!(Factory::Delivery
            .build(Demand::new(&request, Type::Delivery), &room, &mut tokens)
            .is_ok());
        let zero = depot().with_capacity(Capacity::with_limit(0));
        assert!(matches!(
            Factory::Delivery.build(Demand::new(&request, Type::Delivery), &zero, &mut tokens),
            Err(FactoryRefusal::ResolverFull { limit: 0, .. })
        ));
    }

    #[test]
    fn javas_default_is_no_ceiling_at_all() {
        let request = courier_request();
        let mut tokens = Tokens::new();
        let busy = depot().with_held(1_000_000);
        assert_eq!(busy.capacity(), Capacity::unbounded());
        assert!(Factory::Delivery
            .build(Demand::new(&request, Type::Delivery), &busy, &mut tokens)
            .is_ok());
    }

    #[test]
    fn a_delivery_in_the_queue_comes_out_with_a_resolver_from_the_delivery_factory() {
        let mut queue = Queue::new();
        queue.push(courier_request()).expect("filed once");
        let demand = Demand::from_queue(&queue, 2, Type::Delivery).expect("request 2 is filed");
        assert_eq!(demand.id(), 2);
        assert_eq!(demand.kind(), Type::Delivery);
        assert_eq!(demand.wanted(), 4, "four are still missing");
        assert_eq!(demand.requester_at(), HUT);

        let mut tokens = Tokens::new();
        let resolver = construct(demand, &depot(), &mut tokens).expect("a warehouse answers");
        assert_eq!(
            dispatch(Type::Delivery)[0],
            Choice::Ported(Factory::Delivery),
            "the first factory of the row is the one that answered"
        );
        assert_eq!(factory_of(&resolver), Some(Factory::Delivery));
        assert_eq!(resolver.serves(), Type::Delivery);
        assert_eq!(resolver.at(), Some(DEPOT));
        // And the factory applied its own rule rather than the walk inventing one.
        assert_eq!(
            resolver,
            Factory::Delivery
                .build(
                    Demand::from_queue(&queue, 2, Type::Delivery).expect("still filed"),
                    &depot(),
                    &mut Tokens::with_next(1),
                )
                .expect("the same answer")
        );
    }

    #[test]
    fn the_built_delivery_resolver_takes_the_request_out_of_the_queue() {
        let mut queue = Queue::new();
        queue.push(courier_request()).expect("filed once");
        let demand = Demand::from_queue(&queue, 2, Type::Delivery).expect("filed");
        let mut tokens = Tokens::new();
        let resolver = construct(demand, &depot(), &mut tokens).expect("built");
        let mut request = queue.remove(2).expect("the queue held it");
        let mut book = Assignment::new();
        assert_eq!(request.state(), State::Created);
        assert_eq!(
            assign_to(&mut request, &mut book, resolver),
            Ok(Step::Assigned { at: DEPOT })
        );
        assert_eq!(request.assigned_to(), Some(DEPOT));
        assert_eq!(book.holder_of(2), Some(resolver.token()));
        assert!(queue.is_empty(), "it left the queue to be carried");
    }

    #[test]
    fn a_deliverable_at_a_plain_hut_is_answered_by_the_building_factory() {
        let request = worker_request();
        let mut tokens = Tokens::new();
        let resolver = construct(
            Demand::new(&request, Type::Deliverable),
            &hut(),
            &mut tokens,
        )
        .expect("the building resolver answers first");
        assert_eq!(resolver.kind(), Source::Building);
        assert_eq!(resolver.at(), Some(HUT));
    }

    #[test]
    fn a_deliverable_at_a_warehouse_is_answered_by_the_warehouse_factory() {
        // Filed by the builder hut, asked at the depot: the building resolver
        // refuses a warehouse (`BuildingRequestResolver.java:60-63`), the
        // station refuses one too (`StationRequestResolver.java:67`), and the
        // warehouse tier (150) is the first that answers.
        let request = asking(6, 8, HUT, "minecolonies:blockhutbuilder");
        let mut tokens = Tokens::new();
        let resolver = construct(
            Demand::new(&request, Type::Deliverable),
            &depot(),
            &mut tokens,
        )
        .expect("the warehouse tier answers a hut's deliverable");
        assert_eq!(resolver.kind(), Source::Warehouse);
        assert_eq!(resolver.priority(), 150);
        assert_eq!(resolver.at(), Some(DEPOT));
        assert_eq!(factory_of(&resolver), Some(Factory::Warehouse));
        assert_eq!(
            resolver,
            Factory::Warehouse
                .build(
                    Demand::new(&request, Type::Deliverable),
                    &depot(),
                    &mut Tokens::with_next(1),
                )
                .expect("the same answer, built directly")
        );
        // The warehouse's **own** request is refused by the warehouse tier
        // (`AbstractWarehouseRequestResolver.java:76`); what remains above it
        // in the walk is the still-unported crafting tier, and the missing
        // factory is reported first, as documented.
        let own = asking(6, 8, DEPOT, WAREHOUSE);
        let mut tokens = Tokens::new();
        assert_eq!(
            construct(Demand::new(&own, Type::Deliverable), &depot(), &mut tokens),
            Err(FactoryRefusal::NotPorted {
                kind: Type::Deliverable,
                java: "PrivateWorkerCraftingRequestResolverFactory",
                serial: 19,
            })
        );
    }

    #[test]
    fn a_deliverable_filed_elsewhere_is_answered_by_the_station_factory() {
        // The building factory refuses a request filed elsewhere
        // (`AbstractBuildingDependentRequestResolver.java:33-37`); the station
        // overrides that check (`StationRequestResolver.java:33`), so at a
        // hut site the 200 station tier answers instead.
        const STATION: [i32; 3] = [20, 64, 20];
        let request = worker_request();
        let station = Site::hut("minecolonies:blockhutquarry", STATION);
        let mut tokens = Tokens::new();
        let resolver = construct(
            Demand::new(&request, Type::Deliverable),
            &station,
            &mut tokens,
        )
        .expect("the station tier answers where the building tier refuses");
        assert_eq!(resolver.at(), Some(STATION));
        assert_eq!(resolver.priority(), 200);
        assert_eq!(
            resolver,
            Factory::Station
                .build(
                    Demand::new(&request, Type::Deliverable),
                    &station,
                    &mut Tokens::with_next(1),
                )
                .expect("the same answer, built directly")
        );
    }

    #[test]
    fn a_type_with_no_port_factory_is_refused_by_name_citing_the_type() {
        let request = asking(7, 1, HUT, "minecolonies:blockhutbuilder");
        let mut tokens = Tokens::new();
        let refusal = construct(Demand::new(&request, Type::Crafting), &hut(), &mut tokens)
            .expect_err("nothing in this port can answer a crafting production request");
        assert_eq!(
            refusal,
            FactoryRefusal::NotPorted {
                kind: Type::Crafting,
                java: "PrivateWorkerCraftingProductionResolverFactory",
                serial: 21,
            }
        );
        assert_eq!(refusal.name(), "requestsystem.factory.unported");
        let sentence = refusal.explain();
        assert!(sentence.contains("AbstractCrafting"), "{sentence}");
        assert!(
            sentence.contains("PrivateWorkerCraftingProductionResolverFactory"),
            "{sentence}"
        );
        assert!(sentence.contains("21"), "{sentence}");
    }

    #[test]
    fn the_player_resolver_is_colony_wide_and_never_built_from_a_building() {
        let request = asking(8, 1, HUT, "minecolonies:blockhutbuilder");
        let mut tokens = Tokens::new();
        assert_eq!(
            construct(
                Demand::new(&request, Type::Requestable),
                &hut(),
                &mut tokens
            ),
            Err(FactoryRefusal::ColonyWide {
                kind: Type::Requestable,
                java: "StandardPlayerRequestResolverFactory",
                serial: 24,
            })
        );
        assert!(FactoryRefusal::ColonyWide {
            kind: Type::Requestable,
            java: "StandardPlayerRequestResolverFactory",
            serial: 24,
        }
        .explain()
        .contains(MANAGER_INPUT));
        assert_eq!(tokens.peek().as_u128(), 1);
    }

    #[test]
    fn a_refusal_from_the_nearest_building_beats_the_colony_wide_fallback() {
        // A Delivery filed by a plain hut: the deliveryman factory is the only
        // location candidate and it says no, so its refusal is the answer — not
        // the player resolver that would come after it in Java.
        let request = courier_request();
        let mut tokens = Tokens::new();
        let refusal = construct(Demand::new(&request, Type::Delivery), &hut(), &mut tokens)
            .expect_err("a hut does not carry its own delivery");
        assert_eq!(
            refusal,
            FactoryRefusal::TypeNotAccepted {
                building: "minecolonies:blockhutbuilder".to_owned(),
                kind: Type::Delivery,
            }
        );
    }

    #[test]
    fn an_unknown_id_in_the_queue_is_refused_with_that_id() {
        let queue = Queue::new();
        assert_eq!(
            Demand::from_queue(&queue, 42, Type::Delivery).err(),
            Some(FactoryRefusal::UnknownDemand { id: 42 })
        );
        let mut tokens = Tokens::new();
        let request = courier_request();
        let mut queue = Queue::new();
        queue.push(request.clone()).expect("filed");
        assert!(Demand::from_queue(&queue, 2, Type::Pickup).is_ok());
        assert!(construct(Demand::new(&request, Type::Pickup), &depot(), &mut tokens).is_ok());
    }

    #[test]
    fn nothing_is_built_when_nothing_can_be() {
        let mut tokens = Tokens::new();
        // A pickup filed by a warehouse with no deliveryman: every candidate
        // refuses or is missing, and the one ported refusal is returned.
        let request = asking(10, 1, HUT, "minecolonies:blockhutbuilder");
        let empty = Site::warehouse(WAREHOUSE, DEPOT, 0);
        assert_eq!(
            construct(Demand::new(&request, Type::Pickup), &empty, &mut tokens),
            Err(FactoryRefusal::NoCourier {
                building: WAREHOUSE.to_owned()
            })
        );
        assert_eq!(tokens.peek().as_u128(), 1);
    }

    #[test]
    fn the_factory_reads_the_site_and_not_the_count_or_the_priority() {
        // `getNewInstance` takes a location and a token
        // (BuildingRequestResolverFactory.java:41-45): two demands that differ
        // only in item count and priority must give the same resolver shape.
        let mut small = asking(11, 1, HUT, "minecolonies:blockhutbuilder");
        let mut large = asking(12, 64, HUT, "minecolonies:blockhutbuilder");
        large.set_priority(9);
        let small_demand = Demand::new(&small, Type::Deliverable);
        let large_demand = Demand::new(&large, Type::Deliverable);
        assert_eq!((small_demand.wanted(), small_demand.priority()), (1, 0));
        assert_eq!((large_demand.wanted(), large_demand.priority()), (64, 9));
        let mut tokens = Tokens::new();
        let a = Factory::Building
            .build(small_demand, &hut(), &mut tokens)
            .expect("built");
        let b = Factory::Building
            .build(large_demand, &hut(), &mut tokens)
            .expect("built");
        assert_eq!(
            (a.serves(), a.kind(), a.at()),
            (b.serves(), b.kind(), b.at()),
            "same site, same factory, same tier"
        );
        small
            .cancel()
            .expect("nothing depends on the request afterwards");
    }

    #[test]
    fn two_sites_keep_two_independent_resolvers() {
        let request = courier_request();
        let mut tokens = Tokens::new();
        let near = Site::warehouse("minecolonies:blockhutwarehouse", [12, 64, 10], 1);
        let far = Site::warehouse("minecolonies:blockhutwarehouse", [200, 64, 10], 1)
            .with_capacity(Capacity::with_limit(1));
        let a = construct(Demand::new(&request, Type::Delivery), &near, &mut tokens).expect("near");
        let b = construct(Demand::new(&request, Type::Delivery), &far, &mut tokens).expect("far");
        assert_ne!(a.token(), b.token());
        assert_eq!((a.at(), b.at()), (Some([12, 64, 10]), Some([200, 64, 10])));
        // One kept request per site is the site's business, not the factory's.
        assert!(construct(
            Demand::new(&request, Type::Delivery),
            &far.clone().with_held(1),
            &mut tokens
        )
        .is_err());
        assert!(construct(Demand::new(&request, Type::Delivery), &near, &mut tokens).is_ok());
    }

    #[test]
    fn every_refusal_has_its_own_name_and_its_own_detail() {
        let all = [
            FactoryRefusal::NoBuilding { id: 1 },
            FactoryRefusal::Elsewhere {
                requester: HUT,
                site: DEPOT,
            },
            FactoryRefusal::TypeNotAccepted {
                building: WAREHOUSE.to_owned(),
                kind: Type::Delivery,
            },
            FactoryRefusal::NoCourier {
                building: WAREHOUSE.to_owned(),
            },
            FactoryRefusal::ResolverFull {
                building: WAREHOUSE.to_owned(),
                held: 3,
                limit: 3,
            },
            FactoryRefusal::NotPorted {
                kind: Type::Crafting,
                java: "X",
                serial: 21,
            },
            FactoryRefusal::ColonyWide {
                kind: Type::Requestable,
                java: "Y",
                serial: 24,
            },
            FactoryRefusal::NoFactory { kind: Type::Food },
            FactoryRefusal::UnknownDemand { id: 5 },
        ];
        let mut names: Vec<&'static str> = all.iter().map(|r| r.name()).collect();
        for name in &names {
            assert!(name.starts_with("requestsystem.factory."), "{name}");
        }
        names.sort_unstable();
        let count = names.len();
        names.dedup();
        assert_eq!(names.len(), count, "two refusals share a name");
        for refusal in all {
            assert!(!refusal.explain().is_empty());
            assert_eq!(
                refusal.to_string(),
                refusal.name(),
                "Display is the bare name"
            );
        }
        assert!(FactoryRefusal::NoFactory { kind: Type::Food }
            .explain()
            .contains("Food"));
        assert!(FactoryRefusal::NoCourier {
            building: WAREHOUSE.to_owned()
        }
        .explain()
        .contains("deliveryman"));
        assert!(FactoryRefusal::UnknownDemand { id: 5 }
            .explain()
            .contains('5'));
    }

    #[test]
    fn a_site_reports_what_it_is() {
        let hut = hut();
        assert!(!hut.is_warehouse());
        assert_eq!(
            (hut.name(), hut.at(), hut.held()),
            ("minecolonies:blockhutbuilder", HUT, 0)
        );
        let depot = depot();
        assert!(depot.is_warehouse());
        assert_eq!(depot.role(), Role::Warehouse { couriers: 2 });
        assert_eq!(depot.clone().with_held(4).held(), 4);
        assert_eq!(
            depot
                .clone()
                .with_capacity(Capacity::with_limit(7))
                .capacity()
                .limit(),
            Some(7)
        );
    }

    #[test]
    fn the_type_names_are_the_java_interfaces() {
        let names: Vec<&str> = TYPES.iter().map(|kind| type_name(*kind)).collect();
        assert_eq!(
            names,
            vec![
                "IRequestable",
                "IRetryable",
                "IDeliverable",
                "Delivery",
                "Pickup",
                "Tool",
                "Food",
                "AbstractCrafting",
            ]
        );
        // No two types share a name, or a log line would be ambiguous.
        let mut sorted = names.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), names.len());
    }

    #[test]
    fn a_choice_reports_the_factory_behind_it() {
        let ported = Choice::Ported(Factory::Building);
        assert_eq!(ported.java(), "BuildingRequestResolverFactory");
        assert_eq!(ported.priority(), 200);
        assert_eq!(ported.ported(), Some(Factory::Building));
        let unported = Choice::Unported {
            java: "PrivateWorkerCraftingRequestResolverFactory",
            serial: 19,
            priority: 125,
        };
        assert_eq!(unported.ported(), None);
        assert_eq!(
            unported.java(),
            "PrivateWorkerCraftingRequestResolverFactory"
        );
        // Serial 17 is ported now; its row reports the factory behind it.
        let warehouse = Choice::Ported(Factory::Warehouse);
        assert_eq!(warehouse.ported(), Some(Factory::Warehouse));
        assert_eq!(warehouse.ported().expect("ported").serial(), 17);
        let wide = Choice::ColonyWide {
            java: "StandardPlayerRequestResolverFactory",
            serial: 24,
            priority: 0,
        };
        assert_eq!(wide.ported(), None);
        assert_eq!(wide.priority(), 0);
    }
}
