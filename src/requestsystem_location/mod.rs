//! The address of a requestable object: three contracts, and the refusals each
//! one needs to be a rule instead of a promise.
//!
//! Java reference: `api/colony/requestsystem/location/` — **3 files, 101 lines**
//! (`ILocatable.java` 18, `ILocation.java` 37, `ILocationFactory.java` 46),
//! measured on this tree. Nothing in `src/` named any of the three before this
//! module existed; the port carried `base::ident::Positioned` and `Site`
//! (`base/ident.rs:27-132`) as the cut-down shape of an `ILocation`, and a
//! request's address travelled as that pair. This module is the contract those
//! three files describe, with both implementations Java gives it.
//!
//! | Java | Here | The question it asks |
//! | --- | --- | --- |
//! | `ILocation` (`:11-37`) | [`Location`] | what an address carries, when two are the same, and how it stays a map key |
//! | `ILocatable` (`:8-18`) | [`Locatable`] | what an object exposes, and what it says when it has no stable address |
//! | `ILocationFactory` (`:13-46`) | [`LocationFactory`] | an address out of data, and the refusals that come with it |
//!
//! **The interface is the small part; the two implementations are the contract.**
//! `ILocation` is 37 lines answering three questions, but what an address *is*
//! lives one package over, in `core/colony/requestsystem/locations/`:
//! `StaticLocation.java` (251 lines) is a block in a dimension, `EntityLocation.java`
//! (255) is a `UUID` whose place is read off a live entity. So [`Location`] is an
//! enum with exactly those two arms, and each arm keeps its own identity rule —
//! the type's docs put Java's rule and the port's side by side, because the two
//! disagree and the disagreement is the point.
//!
//! **`ILocatable` is dead code in this tree, and the port says so rather than
//! quietly reviving it.** `grep -rn Locatable minecolonies-src` answers exactly
//! one line: its own declaration. Nothing implements it, nothing extends it,
//! nothing calls it. The signature `ILocation getLocation()` is instead declared
//! again — eleven times, unrelated — on `IRequester` (`requester/IRequester.java:28`),
//! `AbstractRequestResolver` (`resolvers/core/AbstractRequestResolver.java:40`),
//! `StandardPlayerRequestResolver` (`:164`), `StandardRetryingRequestResolver`
//! (`:223`), `BuildingBasedRequester` (`:80`), `AbstractBuilding`
//! (`buildings/AbstractBuilding.java:1946`), `AbstractBuildingView` (`:622`),
//! `AbstractEntityCitizen` (`entity/citizen/AbstractEntityCitizen.java:541`),
//! both citizens (`EntityCitizen.java:963`, `VisitorCitizen.java:151`) and one GUI
//! adapter (`RequestWindowCitizen.java:115`): structural typing Java does not
//! have. [`Locatable`] is therefore the trait the interface was meant to be, with
//! two implementors that exist in this port (a hut, a citizen) and a test for each.
//!
//! **`@NotNull` is not a refusal.** Both getters of `ILocation` (`:19-20`,
//! `:27-28`) and the only method of `ILocatable` promise a non-null answer
//! through a JetBrains annotation, which nothing checks at runtime.
//! `EntityLocation` breaks that promise in the quietest way available: an entity
//! that is gone makes `getInDimensionLocation()` answer `BlockPos.ZERO` and
//! `getDimension()` answer `Level.OVERWORLD` (`:76-79`, `:96-100`) — an address at
//! the world origin that no entity ever had. The port refuses by name
//! ([`Refusal::UnknownEntity`]). That is the divergence a reader will feel, and
//! it is stated at the line where Java writes the zero.
//!
//! **The four refusals the mission asked for, each with the Java it replaces.**
//! [`Refusal::UnknownIdentifier`] is `getFactoryForSerializationId` answering
//! `null` (`StandardFactoryController.java:217`) while its interface promises an
//! exception (`IFactoryController.java:133-137`); [`Refusal::NoDimension`] is
//! `StaticLocation.Factory.getNewInstance` filling in `Level.OVERWORLD`
//! (`StaticLocation.java:204`) and its `deserialize` accepting an empty name
//! (`:170-175`); [`Refusal::OutsideTheGrid`] is `BlockPos.asLong` masking x, y and
//! z (`:156`) so that a coordinate of 33 554 432 is saved as −33 554 432 — **another
//! hut's address**, silently; [`Refusal::NotLocatable`] has no Java counterpart at
//! all, because Java has no case of it.
//!
//! **Raccorded, not duplicated.** [`Location::Fixed`] *is*
//! [`crate::base::ident::Site`], so the dimension name, the equality and
//! `is_reachable` are that module's (`base/ident.rs:38-132`). The packed long is
//! `manager_07::building_requester::save::pack` (`save.rs:76-91`), the only
//! implementation in the repository — that file already counts two copies and
//! asks for one home, so a third was not written (`MANQUANT.md` §1). The envelope
//! is `rs_factory`'s (`rs_factory/controller.rs:278-302`) and a test holds
//! [`write`] to it byte for byte. The identity of a tracked address is
//! [`crate::colony_requests::Token`] (`token.rs:33`), the same 128 bits
//! `AbstractTokenFactory` saves as two longs.
//!
//! **Three measurements that shaped the code.**
//!
//! 1. **A location is a map key, and Java's implementations are not keys.**
//!    `StaticLocation.equals` accepts nothing but a `StaticLocation` (`:79-82`)
//!    and `EntityLocation` inherits `Object.equals`, i.e. identity: two
//!    `EntityLocation`s around one `UUID` are never equal, and their hash codes
//!    differ by construction. The port makes the `UUID` the identity of the
//!    tracked arm, so a reloaded address finds its entry — a fix, named in
//!    [`Location`]'s docs.
//! 2. **`ILocationFactory` adds one thing to `IFactory`: a one-argument
//!    `getNewInstance`, and a default that refuses any context**
//!    (`:27-35`). `StaticLocation.Factory` overrides that default with "exactly
//!    one context, the dimension" (`:179-192`); `EntityLocation.Factory` does not
//!    (`:207-212`). [`LocationFactory`] keeps the split visible instead of
//!    flattening it into one rule that fits neither.
//! 3. **The only caller that passes a context is a building**
//!    (`requesters/factories/BuildingBasedRequesterFactory.java:42`), and the two
//!    resolver call sites pass the colony's dimension
//!    (`StandardRetryingRequestResolver.java:46`,
//!    `StandardPlayerRequestResolverFactory.java:62`). The one caller with no
//!    context passes an **entity** (`EntityCitizen.java:967`,
//!    `VisitorCitizen.java:155`) — which is how a citizen gets an address, and
//!    why [`Locatable`] needs the citizen case.

mod address;
mod factory;
mod locatable;

pub use address::{
    Axis, Entities, Location, MAX_XZ, MAX_Y, MIN_XZ, MIN_Y, NoWorld, in_grid,
};
pub use factory::{
    ENTITY_INPUT, ENTITY_LOCATION_ID, ENTITY_OUTPUT, KEY_DIM, KEY_LSB, KEY_MSB, KEY_POS,
    LOCATION_TYPE, OWNED, POSITION_INPUT, STATIC_LOCATION_ID, STATIC_OUTPUT,
    EntityLocationFactory, LocationFactory, StaticLocationFactory, address_in, payload, read,
    write,
};
pub use locatable::Locatable;

/// Why an address could not be read, built or given, named.
///
/// **A variant is not a `lang` key.** None of these strings is shown to a player:
/// they name a corrupt save, a vanished entity or a caller that passed the wrong
/// shape, and the player sees the consequence, not the cause. The
/// `rs.location.refusal.` prefix keeps them out of the `assets/minecolonies/lang/`
/// namespace by construction.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// The envelope's `NType` is neither 3 nor 4. Java's
    /// `getFactoryForSerializationId` answers `null` here
    /// (`StandardFactoryController.java:217`) and the caller dereferences it.
    UnknownIdentifier { id: i16 },
    /// An envelope with no `NType` and no legacy `Type`
    /// (`StandardFactoryController.java:277-301` falls through both branches).
    NoSerializationId,
    /// `NType` is present and is not a short — Java reads it as one and throws
    /// (`StandardFactoryController.java:279`).
    NotAShort { key: &'static str },
    /// An envelope with an id and no `Data` (`StandardFactoryController.java:305`).
    NoData,
    /// `Data` holds something that is not a compound, or a payload was handed a
    /// tag of another kind (`StandardFactoryController.java:305`).
    NotACompound { key: &'static str },
    /// A fixed address with no dimension. **Java's answer is `Level.OVERWORLD`**
    /// — `StaticLocation.Factory.getNewInstance(factoryController, blockPos)`
    /// (`:202-205`) and `deserialize` with an empty `Dim` (`:170-175`), both of
    /// which place the thing at the origin of a dimension it never named.
    NoDimension,
    /// A fixed payload with no `Pos`. Java reads `getLong` → `0` and builds the
    /// address at the origin (`:172`).
    NoPosition,
    /// A factory input that is not a position at all: the port's `BlockPos` is
    /// `{x, y, z}`, not a class, so a tag of another kind names nothing.
    NotAPosition,
    /// A tracked address with no entity id: `Id_MSB` or `Id_LSB` absent. Java's
    /// `getLong` answers `0` for each half (`:195`), i.e. the empty UUID.
    NoIdentifier { key: &'static str },
    /// A coordinate or a packed long of another width. `CompoundTag.getLong`
    /// widens; it does not accept text.
    NotAnInteger { key: &'static str },
    /// A `Dim` that is not text (`getString` answers `""` in Java, `:173`).
    NotText { key: &'static str },
    /// A coordinate the packed long cannot hold: x or z outside ±2^25, y outside
    /// ±2^11. **Java wraps it** (`BlockPos.asLong`, `:156`), which turns one
    /// address into another — the reason this is a refusal and not a mask.
    OutsideTheGrid { axis: Axis, value: i64 },
    /// One payload naming both shapes at once — a `Pos`/`Dim` pair *and* an
    /// `Id_MSB`/`Id_LSB` pair. Java cannot write it; the port refuses to pick.
    Ambiguous,
    /// A compound naming neither shape: no `Pos`/`Dim`, no `Id_MSB`/`Id_LSB`.
    /// Java's two `deserialize` methods would each read their own missing keys as
    /// zeros and answer an address at the origin (`:170-175`, `:191-196`).
    NotAnAddress,
    /// A tracked address whose entity is not in the world. **Java answers
    /// `BlockPos.ZERO` and `Level.OVERWORLD`** (`:76-79`, `:96-100`): an address
    /// at the origin that nothing ever occupied.
    UnknownEntity { entity: crate::colony_requests::Token },
    /// More context tags than the factory takes. Java's interface default throws
    /// on any context (`ILocationFactory.java:29-32`) and `StaticLocation.Factory`
    /// throws unless there is exactly one (`:181-184`).
    UnsupportedContext { factory: &'static str, given: usize },
    /// A context tag offered as the dimension is not a name. Java tests
    /// `context[0] instanceof ResourceKey` and throws (`:186-189`).
    NotADimension { factory: &'static str },
    /// A factory asked to write an address of the other kind — the static factory
    /// handed a tracked address, or the reverse.
    WrongKind { factory: &'static str },
    /// An object with no stable address to give. **No Java counterpart**: Java
    /// always answers something, and for a citizen that something is a name-based
    /// UUID the port cannot compute (`MANQUANT.md` §2).
    NotLocatable { what: &'static str },
}

impl Refusal {
    /// A stable name, namespaced so it can never be mistaken for a player-facing
    /// sentence (those are `lang` keys, and `assets/` owns them).
    pub fn name(&self) -> &'static str {
        match self {
            Self::UnknownIdentifier { .. } => "rs.location.refusal.unknown_identifier",
            Self::NoSerializationId => "rs.location.refusal.no_serialization_id",
            Self::NotAShort { .. } => "rs.location.refusal.not_a_short",
            Self::NoData => "rs.location.refusal.no_data",
            Self::NotACompound { .. } => "rs.location.refusal.not_a_compound",
            Self::NoDimension => "rs.location.refusal.no_dimension",
            Self::NoPosition => "rs.location.refusal.no_position",
            Self::NotAPosition => "rs.location.refusal.not_a_position",
            Self::NoIdentifier { .. } => "rs.location.refusal.no_identifier",
            Self::NotAnInteger { .. } => "rs.location.refusal.not_an_integer",
            Self::NotText { .. } => "rs.location.refusal.not_text",
            Self::OutsideTheGrid { .. } => "rs.location.refusal.outside_the_grid",
            Self::Ambiguous => "rs.location.refusal.ambiguous",
            Self::NotAnAddress => "rs.location.refusal.not_an_address",
            Self::UnknownEntity { .. } => "rs.location.refusal.unknown_entity",
            Self::UnsupportedContext { .. } => "rs.location.refusal.unsupported_context",
            Self::NotADimension { .. } => "rs.location.refusal.not_a_dimension",
            Self::WrongKind { .. } => "rs.location.refusal.wrong_kind",
            Self::NotLocatable { .. } => "rs.location.refusal.not_locatable",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every variant has its own name, and every name carries the namespace the
    /// module doc promises. A refusal that shares a name with another is a log
    /// line that cannot tell two causes apart — the reason the enum has one
    /// variant per cause in the first place.
    #[test]
    fn every_refusal_is_named_once_and_outside_the_lang_namespace() {
        let all = [
            Refusal::UnknownIdentifier { id: 5 },
            Refusal::NoSerializationId,
            Refusal::NotAShort { key: KEY_MSB },
            Refusal::NoData,
            Refusal::NotACompound { key: KEY_DIM },
            Refusal::NoDimension,
            Refusal::NoPosition,
            Refusal::NotAPosition,
            Refusal::NoIdentifier { key: KEY_LSB },
            Refusal::NotAnInteger { key: KEY_POS },
            Refusal::NotText { key: KEY_DIM },
            Refusal::OutsideTheGrid { axis: Axis::Y, value: 2_048 },
            Refusal::Ambiguous,
            Refusal::NotAnAddress,
            Refusal::UnknownEntity {
                entity: crate::colony_requests::Token::from_halves(1, 2),
            },
            Refusal::UnsupportedContext {
                factory: "StaticLocation.Factory",
                given: 2,
            },
            Refusal::NotADimension {
                factory: "StaticLocation.Factory",
            },
            Refusal::WrongKind {
                factory: "StaticLocation.Factory",
            },
            Refusal::NotLocatable { what: "citizen" },
        ];
        assert_eq!(all.len(), 19, "one entry per variant of the enum");
        let mut names: Vec<&str> = all.iter().map(Refusal::name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), all.len(), "two variants share a name");
        for name in names {
            assert!(
                name.starts_with("rs.location.refusal."),
                "{name} escaped the refusal namespace"
            );
        }
    }
}
