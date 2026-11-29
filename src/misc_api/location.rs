//! How a location is built, what "locatable" means, and how an entity-backed
//! location compares once its entity is gone.
//!
//! Java reference: `api/colony/requestsystem/location/` (3 files, 101 lines) plus
//! the two implementations the interface has, `core/colony/requestsystem/locations/`
//! (`StaticLocation.java` 251, `EntityLocation.java` 255), plus
//! `api/util/constant/SerializationIdentifierConstants.java:11-12` for the two ids.
//!
//! **`ILocation` is not here, on purpose.** The position, the dimension and
//! `isReachableFromLocation` are the request system's own address,
//! `requestsystem_location::Location` (`address.rs:136`), which
//! `rs_management::requester` re-exports — its `is_reachable_from` is
//! `StaticLocation`'s rule, dimensions compared and positions not
//! (`StaticLocation.java:67-70`, test `:385-395`). Writing a second `Location` here
//! would be the fourth answer to a question the crate already answers once.
//!
//! **What is here is the factory's arity rule, and it is two rules.** Java's
//! `ILocationFactory` overrides `getNewInstance` to throw unless the context array
//! is **empty** (`ILocationFactory.java:27-35`: "None is needed."), and
//! `StaticLocation.Factory` overrides *that* to demand **exactly one**, the
//! dimension (`StaticLocation.java:23`, `:179-192`). [`check_context`] is both, with
//! the wanted count as an argument, so one function refuses "too many for the
//! entity factory" and "not one for the static one" without a second copy.
//!
//! **Two silent defaults become refusals.** `StaticLocation`'s no-context overload
//! answers `Level.OVERWORLD` (`:202-205`) and `EntityLocation` answers
//! `BlockPos.ZERO` + `Level.OVERWORLD` when its entity is not in the world
//! (`:76-78`, `:97-99`). Both are the kind of default a save inherits forever: the
//! port refuses by name ([`Refusal::VanishedEntity`], and `Location::new`'s own
//! `NoDimension`), so a hut in a dimension nobody named is an error at build time
//! instead of a hut in the overworld at read time.
//!
//! **`ILocatable` has no implementor in the whole Java tree** — `grep -rn ILocatable`
//! finds its own declaration and nothing else, so nothing implements it, in Java or
//! here. It is ported as the contract it is ([`Locatable`]), with the one behaviour
//! it can add without an implementor: a reachability question asked from the
//! object's own location.

use mod_api::Tag;

use crate::base::ident::Site;
use crate::requestsystem_location::{Location, NoWorld};
use crate::rs_management::Refusal as ModelRefusal;

use super::Refusal;

/// `StaticLocation.NUMBER_OR_CONTEXTS = 1` (`StaticLocation.java:23`).
pub const STATIC_CONTEXTS: usize = 1;

/// `SerializationIdentifierConstants.STATIC_LOCATION_ID` (`:11`) — the short
/// `StandardFactoryController` writes into the envelope's `NType`.
pub const STATIC_LOCATION_ID: i16 = 3;

/// `SerializationIdentifierConstants.ENTITY_LOCATION_ID` (`:12`).
pub const ENTITY_LOCATION_ID: i16 = 4;

/// The key the entity's uuid halves are saved under (`EntityLocation.java:139`).
pub const KEY_ID_MSB: &str = "Id_MSB";

/// The second half (`:140`).
pub const KEY_ID_LSB: &str = "Id_LSB";

/// Exactly `wanted` context arguments, or [`Refusal::ContextCount`].
///
/// `ILocationFactory.java:29-32` throws when the array is not empty;
/// `StaticLocation.java:181-184` throws when it is not exactly one. Same rule, two
/// arities, one function.
pub fn check_context(wanted: usize, context: &[&str]) -> Result<(), Refusal> {
    if context.len() == wanted {
        Ok(())
    } else {
        Err(Refusal::ContextCount {
            given: context.len(),
            wanted,
        })
    }
}

/// `StaticLocation.Factory.getNewInstance(controller, pos, context...)`
/// (`StaticLocation.java:179-192`): one context, the dimension, and a position.
///
/// The dimension is a location's *name* in this crate — the string a colony already
/// stores (`colony/colonie.rs:218`, from `dimensionId.location().toString()`,
/// `Colony.java:917`) — so the caller hands the same vocabulary the save does.
pub fn static_location(at: [i32; 3], context: &[&str]) -> Result<Location, Refusal> {
    check_context(STATIC_CONTEXTS, context)?;
    let Some(dimension) = context.first() else {
        // Unreachable while `wanted` is 1, and still a refusal rather than an index:
        // a later edit to `STATIC_CONTEXTS` must not turn this into a panic.
        return Err(Refusal::ContextCount {
            given: 0,
            wanted: STATIC_CONTEXTS,
        });
    };
    // `Location::new`'s rule, still named by the model's own variant: an empty
    // dimension is what `StaticLocation.java:202-205` answers with `Level.OVERWORLD`,
    // and the packing grid `Location::fixed` also refuses belongs to the writer
    // (`requestsystem_location::payload`), not to this factory.
    if dimension.trim().is_empty() {
        return Err(Refusal::Model(ModelRefusal::NoDimension));
    }
    Ok(Location::Fixed(Site::new(*dimension, at)))
}

/// `ILocatable` (`location/ILocatable.java:8-17`): an object a request system can
/// ask where it stands.
///
/// No class in MineColonies implements it (see the module doc), so nothing here
/// implements it either: the trait is the contract, and [`Self::reaches`] is what a
/// caller would do with it.
pub trait Locatable {
    /// `getLocation` (`:16-17`).
    fn location(&self) -> &Location;

    /// `isReachableFromLocation` asked from this object's own location
    /// (`location/ILocation.java:30-36`).
    ///
    /// Both ends must be placeable, and the address type asks a world for the
    /// tracked arm: [`NoWorld`] is the answer this trait needs, so a tracked address
    /// reaches nothing rather than a default position in the overworld
    /// (`EntityLocation.java:76-79`).
    fn reaches(&self, other: &Location) -> bool {
        self.location().is_reachable_from(other, &NoWorld)
    }
}

/// A location described by an entity — Java's `EntityLocation`
/// (`EntityLocation.java:25-131`).
///
/// The position and the dimension are **not stored**: Java resolves the entity
/// again on every read (`checkEntity`, `:40-63`) and answers its `blockPosition()`
/// and its dimension (`:72-105`). The port keeps that shape — a uuid and the
/// look-up result the caller obtained — because this module is data and rules only,
/// and the look-up has its own host methods: `entity_by_uuid`
/// (`host/entities.rs:67`), `entity_block_position` (`:173`) and `entity_level`
/// (`:188`). The uuid crosses over as one value, not two: the SDK's `EntityUuid` is
/// a `u128` (`entity/types.rs:127`) and the save's `Id_MSB`/`Id_LSB` are its two
/// halves, most significant first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrackedEntity {
    msb: i64,
    lsb: i64,
    /// `entity.get()`: `None` when the entity is not in the world.
    live: Option<Location>,
}

impl TrackedEntity {
    /// A tracked entity, from its uuid halves and whatever the caller's look-up
    /// answered — Java's constructor calling `checkEntity` (`:34-38`).
    pub fn new(msb: i64, lsb: i64, live: Option<Location>) -> TrackedEntity {
        TrackedEntity { msb, lsb, live }
    }

    /// The uuid's most significant half (`UUID.getMostSignificantBits`).
    pub fn msb(&self) -> i64 {
        self.msb
    }

    /// The least significant half.
    pub fn lsb(&self) -> i64 {
        self.lsb
    }

    /// Where the entity stands, or [`Refusal::VanishedEntity`] — Java answers
    /// `BlockPos.ZERO` (`:76-78`).
    pub fn at(&self) -> Result<[i32; 3], Refusal> {
        Ok(self.live_site()?.at)
    }

    /// The entity's dimension, or [`Refusal::VanishedEntity`] — Java answers
    /// `Level.OVERWORLD` (`:97-99`).
    pub fn dimension(&self) -> Result<&str, Refusal> {
        Ok(self.live_site()?.dimension.as_str())
    }

    /// The fixed address the look-up answered, or [`Refusal::VanishedEntity`].
    ///
    /// A live entity is a [`Location::Fixed`] by construction — the host answered
    /// its block and its dimension (`EntityLocation.java:72-105`). A tracked
    /// address cannot be placed without a world, and this struct *is* the answer a
    /// world gave, so the only named answer is the one for an entity nothing can
    /// place.
    fn live_site(&self) -> Result<&Site, Refusal> {
        match self.location()? {
            Location::Fixed(site) => Ok(site),
            Location::Tracked(_) => Err(Refusal::VanishedEntity {
                msb: self.msb,
                lsb: self.lsb,
            }),
        }
    }

    /// The location itself, or [`Refusal::VanishedEntity`].
    ///
    /// This is the one place the two Java defaults are replaced: a caller that gets
    /// a location here may compare it, and a caller that gets a refusal knows there
    /// is nothing to compare instead of comparing the origin of the overworld.
    pub fn location(&self) -> Result<&Location, Refusal> {
        self.live.as_ref().ok_or(Refusal::VanishedEntity {
            msb: self.msb,
            lsb: self.lsb,
        })
    }

    /// Whether `other` can be reached from here — `EntityLocation.isReachableFromLocation`
    /// (`:113-118`): the entity must be in the world **and** the dimensions must
    /// match, the position is never compared.
    ///
    /// A vanished entity reaches nothing, which is the half Java gets right and then
    /// undermines by answering `OVERWORLD` from `getDimension()`.
    pub fn reachable_from(&self, other: &Location) -> bool {
        match &self.live {
            Some(live) => live.is_reachable_from(other, &NoWorld),
            None => false,
        }
    }

    /// The saved form — `serialize` (`:174-182`): two longs, least significant half
    /// written first.
    pub fn to_tag(&self) -> Tag {
        Tag::compound([
            (KEY_ID_LSB, Tag::Long(self.lsb)),
            (KEY_ID_MSB, Tag::Long(self.msb)),
        ])
    }
}

/// The uuid halves a tag holds — `deserialize` (`:191-198`).
///
/// [`Refusal::NoUuid`] when either half is missing or not a long: Java's `getLong`
/// would answer `0` and build `new UUID(0, 0)`, the nil uuid no entity in the world
/// has, so a save that lost half of it would come back as a location nothing stands
/// at — and one that compares as reachable from nowhere.
///
/// The halves are returned; resolving them to a live entity is the caller's job
/// (`EntitiesHost::entity_by_uuid`, `host/entities.rs:67`).
pub fn uuid_of(tag: &Tag) -> Result<(i64, i64), Refusal> {
    let msb = match tag.get(KEY_ID_MSB) {
        Some(Tag::Long(value)) => *value,
        _ => return Err(Refusal::NoUuid),
    };
    let lsb = match tag.get(KEY_ID_LSB) {
        Some(Tag::Long(value)) => *value,
        _ => return Err(Refusal::NoUuid),
    };
    Ok((msb, lsb))
}

#[cfg(test)]
mod tests {
    use super::*;

    const OVERWORLD: &str = "minecraft:overworld";
    const NETHER: &str = "minecraft:the_nether";

    fn address(at: [i32; 3], dimension: &str) -> Location {
        Location::Fixed(Site::new(dimension, at))
    }

    fn press() -> Location {
        address([10, 64, 10], OVERWORLD)
    }

    struct Chest {
        at: Location,
    }

    impl Locatable for Chest {
        fn location(&self) -> &Location {
            &self.at
        }
    }

    #[test]
    fn a_static_location_is_one_context_and_the_context_is_the_dimension() {
        // `StaticLocation.java:179-192`.
        let built = static_location([3, 70, -9], &[NETHER]).expect("one context");
        assert_eq!(built.site().map(|site| site.at), Some([3, 70, -9]));
        assert_eq!(built.site().map(|site| site.dimension.as_str()), Some(NETHER));
        // The port's own comparison, not a second one
        // (`requestsystem_location/address.rs`, `StaticLocation.java:66-70`).
        assert!(
            !built.is_reachable_from(&press(), &NoWorld),
            "the nether is not the overworld, whatever the position"
        );
        assert_eq!(
            static_location([0, 0, 0], &[OVERWORLD])
                .map(|at| at.site().map(|site| site.dimension.as_str().to_owned())),
            Ok(Some(OVERWORLD.to_owned()))
        );
    }

    #[test]
    fn the_two_arities_refuse_the_wrong_count_and_never_default_a_dimension() {
        // `StaticLocation.java:181-184` — exactly one.
        assert_eq!(
            static_location([0, 0, 0], &[]),
            Err(Refusal::ContextCount { given: 0, wanted: 1 })
        );
        assert_eq!(
            static_location([0, 0, 0], &[OVERWORLD, NETHER]),
            Err(Refusal::ContextCount { given: 2, wanted: 1 })
        );
        // `ILocationFactory.java:29-32` — the entity factory needs none.
        assert_eq!(check_context(0, &[]), Ok(()));
        assert_eq!(
            check_context(0, &[OVERWORLD]),
            Err(Refusal::ContextCount { given: 1, wanted: 0 })
        );
        // The no-context overload answers OVERWORLD in Java (`:202-205`); here the
        // empty dimension is the model's own refusal, carried whole.
        assert_eq!(
            static_location([1, 2, 3], &["   "]),
            Err(Refusal::Model(ModelRefusal::NoDimension))
        );
    }

    #[test]
    fn a_locatable_answers_where_it_stands_and_reaches_by_dimension() {
        let chest = Chest { at: press() };
        assert_eq!(chest.location().site().map(|site| site.at), Some([10, 64, 10]));
        // Same dimension, a thousand blocks away, and the position is not compared.
        let far = address([90_000, -40, 5], OVERWORLD);
        assert!(chest.reaches(&far), "StaticLocation.java:67-70");
        let elsewhere = address([10, 64, 10], NETHER);
        assert!(!chest.reaches(&elsewhere), "one block over in another dimension");
        // A tracked address has no place without a world, so `NoWorld` answers
        // "unreachable" instead of the origin of the overworld.
        let tracked = Location::tracked(crate::colony_requests::Token::from_halves(1, 2));
        assert!(!chest.reaches(&tracked), "a tracked end is not placeable here");
    }

    #[test]
    fn a_live_entity_compares_like_a_static_location_in_the_same_dimension() {
        let tracked = TrackedEntity::new(7, -3, Some(press()));
        // `EntityLocation.java:72-105` — both reads come from the entity.
        assert_eq!(tracked.at(), Ok([10, 64, 10]));
        assert_eq!(tracked.dimension(), Ok(OVERWORLD));
        assert!(tracked.reachable_from(&address([0, 0, 0], OVERWORLD)));
        assert!(!tracked.reachable_from(&address([10, 64, 10], NETHER)));
        assert_eq!(tracked.msb(), 7);
        assert_eq!(tracked.lsb(), -3);
    }

    #[test]
    fn a_vanished_entity_is_refused_rather_than_placed_at_the_origin_of_the_overworld() {
        let gone = TrackedEntity::new(7, -3, None);
        // `:76-78` and `:97-99` are the two defaults this port replaces.
        assert_eq!(
            gone.at(),
            Err(Refusal::VanishedEntity { msb: 7, lsb: -3 })
        );
        assert_eq!(gone.dimension(), Err(Refusal::VanishedEntity { msb: 7, lsb: -3 }));
        assert_eq!(gone.location(), Err(Refusal::VanishedEntity { msb: 7, lsb: -3 }));
        // `:117` — a vanished entity reaches nothing, even from the overworld.
        assert!(!gone.reachable_from(&address([0, 0, 0], OVERWORLD)));
        // And the refusal names the uuid, so a log line says which entity.
        assert_eq!(
            Refusal::VanishedEntity { msb: 7, lsb: -3 }.name(),
            "misc_api.refusal.vanished"
        );
    }

    #[test]
    fn an_entity_location_round_trips_through_two_longs_and_a_half_one_is_refused() {
        let tracked = TrackedEntity::new(0x0123_4567_89ab_cdef, -42, Some(press()));
        let tag = tracked.to_tag();
        assert_eq!(uuid_of(&tag), Ok((0x0123_4567_89ab_cdef, -42)));
        assert_eq!(tag.get(KEY_ID_MSB), Some(&Tag::Long(0x0123_4567_89ab_cdef)));
        assert_eq!(tag.get(KEY_ID_LSB), Some(&Tag::Long(-42)));

        let half = Tag::compound([(KEY_ID_MSB, Tag::Long(1))]);
        assert_eq!(uuid_of(&half), Err(Refusal::NoUuid), "Id_LSB is not optional");
        let wrong_kind = Tag::compound([
            (KEY_ID_MSB, Tag::Int(1)),
            (KEY_ID_LSB, Tag::Long(2)),
        ]);
        assert_eq!(uuid_of(&wrong_kind), Err(Refusal::NoUuid));
        assert_eq!(uuid_of(&Tag::Int(1)), Err(Refusal::NoUuid), "not even a compound");
        assert_eq!(Refusal::NoUuid.name(), "misc_api.refusal.uuid");
    }

    #[test]
    fn the_two_location_factories_have_the_two_java_serialization_ids() {
        // `SerializationIdentifierConstants.java:11-12`.
        assert_eq!(STATIC_LOCATION_ID, 3);
        assert_eq!(ENTITY_LOCATION_ID, 4);
        assert_ne!(STATIC_LOCATION_ID, ENTITY_LOCATION_ID);
        // The requester factory is 14 (`rs_management::SERIAL`), so a save can tell
        // a location from a requester by the row alone.
        assert_ne!(STATIC_LOCATION_ID, crate::rs_management::SERIAL);
        assert_ne!(ENTITY_LOCATION_ID, crate::rs_management::SERIAL);
        assert_eq!(STATIC_CONTEXTS, 1, "StaticLocation.java:23");
    }
}
