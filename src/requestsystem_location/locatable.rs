//! What an object exposes so that the request system can address it, and what it
//! says when it has no address to give.
//!
//! Java reference: `api/colony/requestsystem/location/ILocatable.java` (18
//! lines) — one method, `@NotNull ILocation getLocation()` (`:16-17`) — and the
//! places that answer the same question without implementing it:
//! `IRequester.java:25-28`, `AbstractRequestResolver.java:37-42`,
//! `AbstractBuilding.java:1944-1948`, `AbstractEntityCitizen.java:541`,
//! `EntityCitizen.java:956-970`, `VisitorCitizen.java:149-157` and
//! `RequestWindowCitizen.java:113-117`.
//!
//! **The interface is never implemented in this tree, and the port does not
//! pretend otherwise.** `grep -rn Locatable minecolonies-src` finds its own
//! declaration and nothing else: no class implements it, no interface extends it,
//! no call site names it. What Java actually does is re-declare the same
//! signature on eleven unrelated types and reach each through its own interface —
//! one name, eleven contracts, and a reader who has to know which one is in hand.
//! [`Locatable`] is the single contract those eleven were spelling out, and the
//! two implementations below are the two kinds of object the request system
//! addresses: a building, and (in Java) a citizen.
//!
//! **The refusal has no Java counterpart, and that is the point.** Java's
//! `@NotNull` is an annotation, checked by nothing; every implementation returns
//! a field, and where the field is lazily built the build can fail on a null
//! server (`EntityCitizen.java:960-969` reads
//! `ServerLifecycleHooks.getCurrentServer().levels` with no guard inside
//! `EntityLocation.checkEntity`, `:47`). [`Locatable::location`] returns a
//! `Result`, so the caller that has no address learns it here instead of at the
//! first dereference.
//!
//! **The two witnesses are not symmetric, and the asymmetry is measured, not
//! chosen.** A hut has an address by construction: `BuildingBasedRequesterFactory`
//! builds it from `building.getPosition()` and `building.getColony().getDimension()`
//! (`:42`). A citizen has one in Java too — but from a **name-based UUID**,
//! `UUID.nameUUIDFromBytes(id + ":" + colonyId + ":" + dimension)` (`CitizenData.java:2100-2106`),
//! which is MD5 (UUID version 3). This crate has no MD5 and `mod_api` has no hash
//! at all, so the port cannot compute that UUID. The citizen is therefore
//! *refused by name* rather than given an id it did not earn — `MANQUANT.md` §2
//! says what would close it, and the alternative (hashing the id with something
//! else) would produce addresses that disagree with every Java save.

use crate::colony::{Building, Citizen, Colony};

use super::{Location, Refusal};

/// Something the request system can address: Java's `ILocatable`
/// (`ILocatable.java:16-17`), spelled with the refusal Java's `@NotNull` never
/// enforced.
pub trait Locatable {
    /// The address, or why this object has none to give.
    fn location(&self) -> Result<Location, Refusal>;
}

/// A hut in its colony: the pair is what can name an address.
///
/// Java splits the same information between a building and its requester:
/// `AbstractBuilding.getLocation()` forwards to `getRequester().getLocation()`
/// (`:1944-1948`), and that requester was built from the building's position and
/// its colony's dimension (`BuildingBasedRequesterFactory.java:42`).
///
/// **Why a pair.** The port's [`Building`] is `{kind, at, level}` — Java's
/// building record also carries no dimension; the colony does (`colonie.rs:211-228`,
/// `Colony.java:917`). So the building alone names a block without saying which
/// world it is in, and the colony alone names a world without a block. The pair
/// is Java's own context argument, and it is a reference pair so that nothing is
/// copied to ask a question.
impl Locatable for (&Colony, &Building) {
    /// `AbstractBuilding.getLocation()` (`:1944-1948`), through the fields Java
    /// reaches it by. **Refuses** a block outside the packed grid, which Java
    /// would wrap into another hut's address on the way to the save
    /// (`StaticLocation.java:156`).
    fn location(&self) -> Result<Location, Refusal> {
        let (colony, building) = *self;
        Location::fixed(colony.dimension.as_str(), building.at)
    }
}

/// A citizen: Java gives it an entity address, this port cannot, and says which
/// piece is missing.
///
/// Java's citizen **is** an entity: `EntityCitizen.getLocation()` lazily builds
/// `factoryController.getNewInstance(TypeConstants.ILOCATION, this)` (`:956-970`),
/// which routes to `EntityLocation.Factory.getNewInstance(controller, entity)`
/// and keeps `entity.getUUID()` (`EntityLocation.java:207-212`). The UUID is not
/// the entity's own id — it is derived, `UUID.nameUUIDFromBytes` over
/// `id + ":" + colonyId + ":" + dimension` (`CitizenData.java:2100-2106`), so
/// the same citizen in a reloaded colony gets the same address.
///
/// The port's [`Citizen`] is `{id, name}` (`colonie.rs:118-121`): it holds the
/// first ingredient and the colony holds the second and third, but name-based
/// UUID means MD5, which is absent. A citizen is therefore [`Refusal::NotLocatable`]
/// rather than addressable at an id the port invented.
impl Locatable for (&Colony, &Citizen) {
    fn location(&self) -> Result<Location, Refusal> {
        Err(Refusal::NotLocatable { what: "citizen" })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony_requests::Token;
    use crate::manager_07::building_requester::BuildingRequester;
    use crate::requestsystem_location::{Axis, MAX_XZ};

    const OVERWORLD: &str = "minecraft:overworld";
    const HUT: &str = "minecolonies:blockhutbuilder";

    fn colony() -> Colony {
        let mut colony = Colony::new(7, "Bridgewater", OVERWORLD, [0, 70, 0], 1);
        colony.buildings.push(Building::new(HUT, [10, 64, 10], 3));
        colony
    }

    /// `AbstractBuilding.getLocation()` (`:1944-1948`) reaches the address
    /// through the requester the building was built with; the pair reaches the
    /// same block in the same dimension, which is what
    /// `BuildingBasedRequesterFactory.java:42` passes.
    #[test]
    fn a_hut_names_its_own_block_and_its_colony_s_dimension() {
        let colony = colony();
        let hut = &colony.buildings[0];
        let location = (&colony, hut).location().expect("inside the grid");
        assert_eq!(
            location,
            Location::fixed(OVERWORLD, [10, 64, 10]).expect("inside the grid")
        );
        let site = location.site().expect("a fixed address");
        assert_eq!(site.dimension.as_str(), OVERWORLD, "Colony.java:917");
        assert_eq!(site.at, [10, 64, 10], "building.getPosition()");
    }

    /// The raccord that matters: the address a hut gives here is the one the
    /// requester already saved in `manager_07`. If those two ever disagree, a
    /// request is filed against an address the hut does not answer to.
    #[test]
    fn a_hut_gives_the_same_address_its_requester_carries() {
        let colony = colony();
        let hut = &colony.buildings[0];
        let requester = BuildingRequester::on_building(&colony, hut.at, Token::from_halves(1, 2));
        assert_eq!(
            requester.site(),
            (&colony, hut)
                .location()
                .expect("inside the grid")
                .site()
                .expect("a fixed address")
        );
        assert_eq!(
            requester.site().dimension.as_str(),
            colony.dimension.as_str(),
            "the colony's dimension, not a constant"
        );
    }

    /// **The refusal Java does not have.** A citizen has an entity address in
    /// Java (`CitizenData.java:2100-2106` derives the UUID from
    /// `id + ":" + colonyId + ":" + dimension`), and the port cannot compute it:
    /// name-based UUID is MD5, and there is none. Refused, not invented.
    #[test]
    fn a_citizen_has_no_address_and_says_which_piece_is_missing() {
        let colony = colony();
        let citizen = Citizen::new(3, "Marie");
        assert_eq!(
            (&colony, &citizen).location(),
            Err(Refusal::NotLocatable { what: "citizen" })
        );
        assert_eq!(
            Refusal::NotLocatable { what: "citizen" }.name(),
            "rs.location.refusal.not_locatable"
        );
    }

    /// A block the save cannot hold is refused here rather than wrapped into
    /// another hut's coordinates on the way to disk (`StaticLocation.java:156`).
    /// The axis is named, so the caller learns which coordinate is out.
    #[test]
    fn a_hut_outside_the_packed_grid_refuses_its_address() {
        let mut colony = colony();
        colony.buildings[0].at = [MAX_XZ + 1, 64, 10];
        let hut = &colony.buildings[0];
        assert_eq!(
            (&colony, hut).location().err(),
            Some(Refusal::OutsideTheGrid {
                axis: Axis::X,
                value: i64::from(MAX_XZ) + 1
            })
        );
    }
}
