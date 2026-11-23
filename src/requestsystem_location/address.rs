//! What an address carries, when two are the same, and where it points.
//!
//! Java reference: `api/colony/requestsystem/location/ILocation.java:11-37` (the
//! contract) and its two implementations,
//! `core/colony/requestsystem/locations/StaticLocation.java:20-105` and
//! `EntityLocation.java:25-130`. The interface asks three questions —
//! `getInDimensionLocation` (`:20`), `getDimension` (`:28`),
//! `isReachableFromLocation` (`:36`) — and each implementation answers them
//! differently enough that one struct cannot hold both.
//!
//! | Java | Here | Identity |
//! | --- | --- | --- |
//! | `StaticLocation` (`:20-105`) | [`Location::Fixed`]`(`[`Site`]`)` | the dimension and the block, exactly |
//! | `EntityLocation` (`:25-130`) | [`Location::Tracked`]`(`[`Token`]`)` | the id, and nothing else |
//!
//! **The equality is exact because the address is a map key, and Java's two
//! implementations cannot both be keys.** `StaticLocation.equals` compares the
//! dimension by identity and the position by value and refuses any other class
//! (`:73-91`); `EntityLocation` declares neither, so it inherits
//! `Object.equals`/`hashCode` — *reference* identity. Two `EntityLocation`s built
//! around one UUID are therefore unequal in Java, and a `HashMap` keyed by one
//! loses an entry the moment the address is rebuilt from a save, which is
//! precisely what `deserialize` does (`:191-198`). The port makes the UUID the
//! identity of the tracked arm, so that reloading an address finds what it
//! named. `Location::Fixed` keeps Java's value equality, and the two arms are
//! never equal to each other, as in Java. **This is a fix, not a faithful copy**,
//! and it is the one place where "the same address" changes meaning.
//!
//! **Reachability is one comparison, and Java's is asymmetric.** `StaticLocation`
//! answers "same dimension" (`:66-70`) whatever the distance — the deliveryman
//! may walk there — and `EntityLocation` answers "the entity is still there and
//! then same dimension" (`:113-118`). Ask the living side about the dead one and
//! Java answers on the dead one's *fallback* dimension, which is
//! `Level.OVERWORLD`; ask the dead one and it answers `false`. [`Location::is_reachable_from`]
//! is symmetric: both ends must be placeable, and the comparison is
//! [`crate::base::ident::is_reachable`] once they are.
//!
//! **A tracked address needs the world to answer.** Java caches a
//! `WeakReference<Entity>` (`:31-32`) and rescans every loaded level while it is
//! empty (`:40-63`); a wasm guest has no entity handle to cache and no server to
//! scan, so the caller answers through [`Entities`] — the same split
//! `requests_factory::attempt::Site` already makes for stock. The cost, stated:
//! a guest asks on every call where Java asks once per entity join.

use std::cmp::Ordering;
use std::fmt;

use crate::base::ident::{is_reachable, Site};
use crate::base::Dimension;
use crate::colony_requests::Token;

use super::Refusal;

/// The largest x or z the packed long holds: 26 bits, `BlockPos.asLong`'s top and
/// middle fields (`StaticLocation.java:156` calls it; the class is vanilla and is
/// not in `minecolonies-src`, so the line cited is the caller).
pub const MAX_XZ: i32 = (1 << 25) - 1;

/// The smallest x or z: −33 554 432, the other end of the same 26 bits.
pub const MIN_XZ: i32 = -(1 << 25);

/// The largest y: 12 bits, `BlockPos.asLong`'s bottom field.
pub const MAX_Y: i32 = (1 << 11) - 1;

/// The smallest y: −2 048, the other end of the same 12 bits.
pub const MIN_Y: i32 = -(1 << 11);

/// Which axis a refused coordinate sat on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: three axes
pub enum Axis {
    X,
    Y,
    Z,
}

/// Whether a block position fits the bits the save has for it.
///
/// **The refusal lives on the writing side, and that is deliberate.** Reading a
/// packed long cannot fail this way — [`crate::manager_07::building_requester::save::unpack`]
/// masks, so the value is inside the grid by construction. What masks can do is
/// turn one address into another: `BlockPos.asLong` is
/// `(x & 0x3FFFFFF) << 38 | (z & 0x3FFFFFF) << 12 | (y & 0xFFF)`, so
/// `x = 33 554 432` is saved as `x = −33 554 432` — **a hut at another hut's
/// coordinates**, silently, and a request delivered to the wrong building. The
/// port refuses at the two places an address is made: [`Location::fixed`] and
/// [`super::payload`].
pub fn in_grid(at: [i32; 3]) -> Result<(), Refusal> {
    for (axis, value, low, high) in [
        (Axis::X, at[0], MIN_XZ, MAX_XZ),
        (Axis::Y, at[1], MIN_Y, MAX_Y),
        (Axis::Z, at[2], MIN_XZ, MAX_XZ),
    ] {
        if value < low || value > high {
            return Err(Refusal::OutsideTheGrid {
                axis,
                value: i64::from(value),
            });
        }
    }
    Ok(())
}

/// What the world has to answer for a tracked address: the two lookups
/// `EntityLocation.checkEntity` makes — every level of the current server, then
/// `world.getEntity(uuid)` (`:40-63`).
///
/// The answer is a [`Site`] and not an entity, because a [`Site`] is all a
/// location ever needed from one: its block and its dimension (`:72-105`). A
/// caller that holds live entities answers for the ones it has and `None` for the
/// rest — which is what `checkEntity` ends up doing when the entity has left.
pub trait Entities {
    /// Where the entity stands, or `None` once it is gone.
    fn place_of(&self, entity: Token) -> Option<Site>;
}

/// A world that holds no entity at all, for a caller that only ever asks a fixed
/// address where it stands.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoWorld;

impl Entities for NoWorld {
    fn place_of(&self, _entity: Token) -> Option<Site> {
        None
    }
}

/// One address: Java's `ILocation`, with both of its implementations.
///
/// Java's interface is the promise; what a caller stores is one of the two
/// classes. The port keeps both in one enum so that "the address of a request"
/// is a single type a `BTreeMap` can key on, and so that a caller that cannot
/// place the tracked arm gets a refusal instead of an address at the origin.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
// exhaustive: `ILocation` has exactly two implementations in Java (`StaticLocation`, `EntityLocation`)
pub enum Location {
    /// `StaticLocation` (`:20-105`): a block in a dimension, fixed for ever. Java
    /// saves it as `Pos` (the packed long) and `Dim` (the name)
    /// (`:151-159`).
    Fixed(Site),
    /// `EntityLocation` (`:25-130`): it follows an entity, so its dimension and
    /// its block are whatever that entity has *now* — Java stores neither, only
    /// the UUID (`:28-29`, saved as `Id_MSB`/`Id_LSB` at `:174-181`).
    Tracked(Token),
}

impl Location {
    /// A fixed address. **Refuses** a position the save cannot hold, which Java
    /// accepts and then wraps (`:156`).
    pub fn fixed(dimension: impl Into<Dimension>, at: [i32; 3]) -> Result<Location, Refusal> {
        in_grid(at)?;
        Ok(Location::Fixed(Site::new(dimension, at)))
    }

    /// A tracked address: an entity id and nothing else (`:34-38`). Infallible —
    /// any 128 bits name *some* entity, and whether the world holds it is
    /// [`Self::place`]'s question, not this one's.
    pub fn tracked(entity: Token) -> Location {
        Location::Tracked(entity)
    }

    /// The fixed address, when this is one.
    pub fn site(&self) -> Option<&Site> {
        match self {
            Location::Fixed(site) => Some(site),
            Location::Tracked(_) => None,
        }
    }

    /// The entity id, when this address tracks one.
    pub fn entity(&self) -> Option<Token> {
        match self {
            Location::Tracked(entity) => Some(*entity),
            Location::Fixed(_) => None,
        }
    }

    /// Where it points, now: Java's `getDimension()` and
    /// `getInDimensionLocation()` (`:20`, `:28`) as one answer.
    ///
    /// A fixed address answers without the world. A tracked one asks
    /// [`Entities`], and **refuses** when the entity is gone where Java answers
    /// the origin of the overworld (`:76-79`, `:96-100`).
    pub fn place(&self, world: &dyn Entities) -> Result<Site, Refusal> {
        match self {
            Location::Fixed(site) => Ok(site.clone()),
            Location::Tracked(entity) => world
                .place_of(*entity)
                .ok_or(Refusal::UnknownEntity { entity: *entity }),
        }
    }

    /// May a thing at `other` reach a thing here? Java's
    /// `isReachableFromLocation` (`:36`), with the distance ignored (`:66-70`):
    /// two huts two thousand blocks apart in one dimension are reachable, because
    /// a deliveryman can walk.
    ///
    /// **Both ends have to exist.** A tracked address whose entity is gone is
    /// unreachable from anywhere, and anything is unreachable from it — Java's
    /// answer depends on which side you ask (`:113-118` against `:66-70`), and an
    /// asymmetric "reachable" is not a relation a caller can reason about.
    pub fn is_reachable_from(&self, other: &Location, world: &dyn Entities) -> bool {
        let (Ok(mine), Ok(theirs)) = (self.place(world), other.place(world)) else {
            return false;
        };
        is_reachable(&mine, &theirs)
    }
}

impl fmt::Display for Location {
    /// Java's own text, where Java has one.
    ///
    /// `StaticLocation.toString` is
    /// `"Dim: " + dimension.location() + " " + x + " " + y + " " + z + " "`
    /// (`:101-105`), **trailing space included** — and that string is shown in a
    /// window (`ItemBannerRallyGuards.java:124`, `ui_window_01::rally` carries it
    /// as `Tower::location`), so the bytes matter.
    ///
    /// `EntityLocation` has no `toString`: Java prints the class and an identity
    /// hash (`EntityLocation@1b6d3586`), which changes on every run. The port
    /// prints the id instead, so a log line or a row stays comparable.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Location::Fixed(site) => write!(
                f,
                "Dim: {} {} {} {} ",
                site.dimension.as_str(),
                site.at[0],
                site.at[1],
                site.at[2]
            ),
            Location::Tracked(entity) => write!(f, "Entity: {:032x}", entity.as_u128()),
        }
    }
}

/// A total order, for the `BTreeMap`s this crate saves with.
///
/// Java has none: a `HashMap` of locations iterates in hash order, which is why
/// nothing in Java relies on the order. The port's saves are `BTreeMap`s
/// (`mod_api::Compound`), so a set of addresses has to sort: fixed addresses
/// first, by dimension then by block, then tracked ones by id. The order says
/// nothing about the world — it exists so that two runs write the same bytes.
impl PartialOrd for Location {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Location {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Location::Fixed(mine), Location::Fixed(theirs)) => mine
                .dimension
                .as_str()
                .cmp(theirs.dimension.as_str())
                .then_with(|| mine.at.cmp(&theirs.at)),
            (Location::Tracked(mine), Location::Tracked(theirs)) => {
                mine.as_u128().cmp(&theirs.as_u128())
            }
            (Location::Fixed(_), Location::Tracked(_)) => Ordering::Less,
            (Location::Tracked(_), Location::Fixed(_)) => Ordering::Greater,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    const OVERWORLD: &str = "minecraft:overworld";
    const NETHER: &str = "minecraft:the_nether";

    /// A world that answers for exactly one entity, to prove the tracked arm.
    struct One {
        entity: Token,
        site: Site,
    }

    impl Entities for One {
        fn place_of(&self, entity: Token) -> Option<Site> {
            (entity == self.entity).then(|| self.site.clone())
        }
    }

    fn hut(at: [i32; 3]) -> Location {
        Location::fixed(OVERWORLD, at).expect("inside the grid")
    }

    /// `StaticLocation.equals` (`:73-91`): the dimension and the block, and
    /// nothing else. Two coordinates that differ by one block are two addresses.
    #[test]
    fn a_fixed_address_is_equal_only_to_the_same_block_in_the_same_dimension() {
        assert_eq!(hut([10, 64, -3]), hut([10, 64, -3]));
        assert_ne!(hut([10, 64, -3]), hut([11, 64, -3]));
        assert_ne!(hut([10, 64, -3]), hut([10, 63, -3]));
        assert_ne!(
            hut([10, 64, -3]),
            Location::fixed(NETHER, [10, 64, -3]).expect("inside the grid"),
            "the same block in two dimensions is two addresses (Java compares the ResourceKey)"
        );
    }

    /// The port's fix, made explicit: Java's `EntityLocation` inherits
    /// `Object.equals`, so two addresses around one UUID are unequal there and
    /// equal here. Without this, a reloaded request would name an address no map
    /// holds.
    #[test]
    fn a_tracked_address_is_equal_by_its_id_and_never_to_a_fixed_one() {
        let id = Token::from_halves(0x0123_4567, -0x00AB_CDEF);
        assert_eq!(Location::tracked(id), Location::tracked(id));
        assert_ne!(
            Location::tracked(id),
            Location::tracked(Token::from_halves(0x0123_4567, -0x00AB_CDEE))
        );
        assert_ne!(Location::tracked(id), hut([0, 0, 0]));
        assert_eq!(Location::tracked(id).entity(), Some(id));
        assert_eq!(Location::tracked(id).site(), None);
    }

    /// The equality is a map key's equality: an address rebuilt from its data
    /// finds the entry the first one wrote, in both map flavours the crate uses.
    #[test]
    fn the_hash_agrees_with_the_equality_so_an_address_is_a_map_key() {
        let first = hut([-3, 71, 1208]);
        let rebuilt = Location::Fixed(Site::new(OVERWORLD, [-3, 71, 1208]));
        assert_eq!(first, rebuilt);

        let mut ordered = BTreeMap::new();
        ordered.insert(first.clone(), "builder's hut");
        assert_eq!(ordered.get(&rebuilt), Some(&"builder's hut"));

        let mut hashed = std::collections::HashMap::new();
        hashed.insert(Location::tracked(Token::from_halves(9, 8)), "courier");
        assert_eq!(
            hashed.get(&Location::tracked(Token::from_halves(9, 8))),
            Some(&"courier"),
            "the tracked arm is a key too — Java's is not, see the module doc"
        );
    }

    /// `StaticLocation.isReachableFromLocation` (`:66-70`): the dimension alone,
    /// and the distance is not part of the question.
    #[test]
    fn java_compares_the_dimension_alone_for_reachability() {
        let near = hut([0, 70, 0]);
        let far = hut([2_000, 4, -9_999]);
        assert!(near.is_reachable_from(&far, &NoWorld));
        assert!(far.is_reachable_from(&near, &NoWorld));
        assert!(near.is_reachable_from(&near, &NoWorld));
    }

    #[test]
    fn the_nether_is_not_reachable_from_the_overworld_even_at_the_same_block() {
        let overworld = hut([0, 70, 0]);
        let nether = Location::fixed(NETHER, [0, 70, 0]).expect("inside the grid");
        assert!(!overworld.is_reachable_from(&nether, &NoWorld));
        assert!(!nether.is_reachable_from(&overworld, &NoWorld));
    }

    /// A tracked address answers through the world, and both of Java's getters
    /// are read from that one answer (`:72-105`).
    #[test]
    fn a_tracked_address_resolves_through_the_world() {
        let courier = Token::from_halves(3, 4);
        let world = One {
            entity: courier,
            site: Site::new(OVERWORLD, [7, 70, -12]),
        };
        let location = Location::tracked(courier);
        let place = location.place(&world).expect("the world holds it");
        assert_eq!(place.dimension.as_str(), OVERWORLD);
        assert_eq!(place.at, [7, 70, -12]);
        assert!(location.is_reachable_from(&hut([0, 70, 0]), &world));
        assert!(!location.is_reachable_from(
            &Location::fixed(NETHER, [0, 0, 0]).expect("inside the grid"),
            &world
        ));
    }

    /// **The divergence**: Java answers `BlockPos.ZERO` and `Level.OVERWORLD`
    /// (`:76-79`, `:96-100`). The port refuses, so a delivery is never sent to
    /// the world origin for an entity that no longer exists.
    #[test]
    fn an_entity_that_left_the_world_is_refused_by_name() {
        let gone = Token::from_halves(5, 6);
        let location = Location::tracked(gone);
        assert_eq!(
            location.place(&NoWorld),
            Err(Refusal::UnknownEntity { entity: gone })
        );
        assert_eq!(
            Refusal::UnknownEntity { entity: gone }.name(),
            "rs.location.refusal.unknown_entity"
        );
        assert!(
            !location.is_reachable_from(&hut([0, 0, 0]), &NoWorld),
            "an address that cannot be placed is reachable from nowhere"
        );
        assert!(
            !hut([0, 0, 0]).is_reachable_from(&location, &NoWorld),
            "and the comparison is symmetric, unlike Java's (:113-118 against :66-70)"
        );
    }

    /// The grid is the packed long's, and it is refused on the way in. Each axis
    /// has its own bound and its own name in the refusal, so a caller learns
    /// which coordinate it has to move.
    #[test]
    fn a_position_outside_the_packed_grid_is_refused_by_its_axis() {
        assert_eq!(
            Location::fixed(OVERWORLD, [MAX_XZ + 1, 0, 0]).err(),
            Some(Refusal::OutsideTheGrid {
                axis: Axis::X,
                value: i64::from(MAX_XZ) + 1
            })
        );
        assert_eq!(
            Location::fixed(OVERWORLD, [0, MAX_Y + 1, 0]).err(),
            Some(Refusal::OutsideTheGrid {
                axis: Axis::Y,
                value: i64::from(MAX_Y) + 1
            })
        );
        assert_eq!(
            Location::fixed(OVERWORLD, [0, 0, MIN_XZ - 1]).err(),
            Some(Refusal::OutsideTheGrid {
                axis: Axis::Z,
                value: i64::from(MIN_XZ) - 1
            })
        );
        assert!(Location::fixed(OVERWORLD, [MAX_XZ, MAX_Y, MIN_XZ]).is_ok());
        assert!(Location::fixed(OVERWORLD, [MIN_XZ, MIN_Y, MAX_XZ]).is_ok());
    }

    /// `StaticLocation.toString` (`:101-105`), trailing space and all: that
    /// string is a window's row text, not a debug convenience.
    #[test]
    fn the_display_is_java_s_own_text() {
        assert_eq!(hut([10, 64, -3]).to_string(), "Dim: minecraft:overworld 10 64 -3 ");
        assert_eq!(
            Location::fixed(NETHER, [0, 0, 0]).expect("inside the grid").to_string(),
            "Dim: minecraft:the_nether 0 0 0 "
        );
    }

    /// Java prints a class name and an identity hash for the tracked arm, which
    /// differs on every run. The port's text is the id, so two renders of one
    /// address are the same string.
    #[test]
    fn a_tracked_address_displays_the_same_text_twice() {
        let location = Location::tracked(Token::from_halves(0, 0xFF));
        assert_eq!(location.to_string(), "Entity: 000000000000000000000000000000ff");
        assert_eq!(location.to_string(), Location::tracked(Token::from_halves(0, 0xFF)).to_string());
        assert!(!location.to_string().contains('@'));
    }
}
