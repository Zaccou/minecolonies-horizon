//! An address out of saved data, and an address into it: Java's
//! `ILocationFactory` and the two factories that implement it.
//!
//! Java reference: `api/colony/requestsystem/location/ILocationFactory.java`
//! (46 lines), its parent `factory/IFactory.java` (91), the two implementations
//! `core/colony/requestsystem/locations/StaticLocation.java:114-225` and
//! `EntityLocation.java:136-231`, the ids they report
//! (`api/util/constant/SerializationIdentifierConstants.java:11-12`) and the
//! envelope the controller wraps them in
//! (`api/colony/requestsystem/StandardFactoryController.java:262-312`).
//!
//! | What | Here | Java |
//! | --- | --- | --- |
//! | the contract | [`LocationFactory`] | `ILocationFactory.java:13-46` |
//! | a block in a dimension | [`StaticLocationFactory`] | `StaticLocation.Factory`, `:114-225` |
//! | an id that follows an entity | [`EntityLocationFactory`] | `EntityLocation.Factory`, `:136-231` |
//! | the payload of a save | [`payload`], [`address_in`] | `serialize`/`deserialize`, `:151-175`, `:172-196` |
//! | the envelope around it | [`write`], [`read`] | `StandardFactoryController.java:262-312` |
//!
//! **`ILocationFactory` adds one member to `IFactory`, and the port keeps the
//! addition rather than flattening it.** The member is a second
//! `getNewInstance(controller, input)` (`:45`) — the two-argument form — plus a
//! default that refuses **any** context (`:27-35`). `StaticLocation.Factory`
//! then overrides the varargs form with a rule of its own: exactly one context,
//! and it must be a dimension (`:179-192`), which is what a building passes
//! (`requesters/factories/BuildingBasedRequesterFactory.java:42`).
//! `EntityLocation.Factory` overrides nothing (`:207-212`), so the interface
//! default applies to it verbatim. [`LocationFactory::with_context`] keeps the
//! two rules separate and each implementation cites which Java it follows.
//!
//! **Two members of `IFactory` have no counterpart here, and neither is faked.**
//! The network pair (`IFactory.java:79`, `:90`) needs a `FriendlyByteBuf`, which
//! `mod_api` does not have — the same gap `rs_factory/MANQUANT.md` §1 records.
//! `getFactoryInputType`/`getFactoryOutputType` return a Guava `TypeToken`; the
//! port names the class instead ([`LocationFactory::output`]) because Java's own
//! save format keys on the class name anyway (`TypeTokenFactory.java:45`).
//!
//! **What Java defaults, the port refuses — four times.** `Pos` absent is
//! `getLong` → `0` (`:172`), i.e. the world origin; `Dim` absent is `getString`
//! → `""` and then a `ResourceLocation` built from nothing (`:173-174`);
//! `Id_MSB`/`Id_LSB` absent are two zeroes and then the empty UUID (`:195`); and
//! a context-free static build picks `Level.OVERWORLD` (`:204`). Each is a named
//! variant: [`Refusal::NoPosition`], [`Refusal::NoDimension`],
//! [`Refusal::NoIdentifier`], and `NoDimension` again for the context-free build.
//! A save with a hole in it is corrupt, and an address at the origin is a
//! delivery to a place nothing asked for.
//!
//! **The one thing this module cannot do, stated where it would be done.** The
//! two factories are not registered in [`crate::rs_factory::Controller`]: a
//! controller factory answers `Result<Tag, rs_factory::Refusal>`, and six of the
//! refusals here (a position outside the grid, an entity that is gone, an
//! ambiguous payload, a wrong kind, a missing dimension, a bad context) have no
//! variant in that enum. Mapping them onto `MissingValue` would lose the reason a
//! caller needs — `MANQUANT.md` §3 says what the bridge would take. What *is*
//! shared is the envelope itself: [`write`] and [`read`] use the controller's own
//! keys (`rs_factory::{NEW_TYPE, DATA}`) and a test pins their bytes to
//! `StandardFactoryController.java:267-268`.
//!
//! **Raccord: the packed long is not re-invented.** `BlockPos.asLong` /
//! `BlockPos.of` (`:156`, `:172`) is `manager_07::building_requester::save::{pack, unpack}`
//! (`save.rs:76-91`), the only implementation in this repository, and a test
//! shows a location this module writes reads back byte for byte through a
//! requester that module saved.

use mod_api::{Compound, Tag};

use crate::base::ident::Site;
use crate::colony_requests::Token;
use crate::manager_07::building_requester::save::{pack, unpack};
use crate::rs_factory::{DATA, NEW_TYPE};

use super::{Axis, Location, Refusal, in_grid};

/// `SerializationIdentifierConstants.STATIC_LOCATION_ID` (`:11`) — the `NType`
/// of a `StaticLocation` envelope.
pub const STATIC_LOCATION_ID: i16 = 3;

/// `SerializationIdentifierConstants.ENTITY_LOCATION_ID` (`:12`).
pub const ENTITY_LOCATION_ID: i16 = 4;

/// The two rows of the controller's registration list this module fills
/// (`StandardFactoryControllerInitializer.java:40-41`), in the form
/// `rs_factory::OWNED` already uses. **A list, not a claim**: nothing is
/// installed in that controller yet (`MANQUANT.md` §3).
pub const OWNED: [(&str, i16); 2] = [
    ("StaticLocation.Factory", STATIC_LOCATION_ID),
    ("EntityLocation.Factory", ENTITY_LOCATION_ID),
];

/// `StaticLocation.Factory.NBT_POS` (`:118`) — the whole position in one long.
pub const KEY_POS: &str = "Pos";
/// `StaticLocation.Factory.NBT_DIM` (`:119`) — the dimension's registry name.
pub const KEY_DIM: &str = "Dim";
/// `EntityLocation.Factory.NBT_MSB` (`:139`).
pub const KEY_MSB: &str = "Id_MSB";
/// `EntityLocation.Factory.NBT_LSB` (`:140`).
pub const KEY_LSB: &str = "Id_LSB";

/// The class `getFactoryOutputType` reports for the static factory
/// (`StaticLocation.java:128-131`).
pub const STATIC_OUTPUT: &str =
    "com.minecolonies.core.colony.requestsystem.locations.StaticLocation";
/// The same for the entity factory (`EntityLocation.java:149-152`).
pub const ENTITY_OUTPUT: &str =
    "com.minecolonies.core.colony.requestsystem.locations.EntityLocation";
/// `getFactoryInputType` of the static factory: `TypeToken.of(BlockPos.class)`
/// (`:139-142`).
pub const POSITION_INPUT: &str = "net.minecraft.core.BlockPos";
/// `getFactoryInputType` of the entity factory: `TypeToken.of(Entity.class)`
/// (`:160-163`).
pub const ENTITY_INPUT: &str = "net.minecraft.world.entity.Entity";
/// `TypeConstants.ILOCATION` (`api/util/constant/TypeConstants.java:32`) — the
/// input type of every resolver factory, and the name a caller passes to the
/// controller when it writes an address.
pub const LOCATION_TYPE: &str =
    "com.minecolonies.api.colony.requestsystem.location.ILocation";

/// The payload a fixed address saves: `Pos` as the packed long and `Dim` as the
/// name, exactly as `StaticLocation.Factory.serialize` writes them
/// (`:153-159`).
///
/// **Refuses a position the long cannot hold.** The check is not redundant with
/// [`Location::fixed`]: the enum's variants are public, so a caller can build
/// `Location::Fixed(Site::new(...))` without the constructor, and this is where
/// the bytes are made — where a mask would quietly rename the address
/// (`BlockPos.asLong`, `:156`).
fn fixed_payload(site: &Site) -> Result<Compound, Refusal> {
    in_grid(site.at)?;
    Ok(Compound::from([
        (KEY_POS.into(), Tag::Long(pack(site.at))),
        (KEY_DIM.into(), Tag::String(site.dimension.as_str().into())),
    ]))
}

/// The payload a tracked address saves: the two halves of its id, as
/// `EntityLocation.Factory.serialize` writes them (`:174-181`).
fn tracked_payload(entity: Token) -> Compound {
    Compound::from([
        (KEY_MSB.into(), Tag::Long(entity.msb())),
        (KEY_LSB.into(), Tag::Long(entity.lsb())),
    ])
}

/// The saved payload of an address, without the envelope around it.
pub fn payload(location: &Location) -> Result<Compound, Refusal> {
    match location {
        Location::Fixed(site) => fixed_payload(site),
        Location::Tracked(entity) => Ok(tracked_payload(*entity)),
    }
}

/// The address a payload holds, which way its shape says.
///
/// **The shape decides, and a payload carrying both shapes is refused.** Java
/// never writes both; a compound that does names two addresses at once, and
/// picking one would hide the corruption ([`Refusal::Ambiguous`]).
///
/// A payload carrying **neither** shape names nothing: [`Refusal::NotAnAddress`],
/// where Java's two `deserialize` methods would each read their own missing keys
/// as zero and answer an address at the origin of an empty dimension
/// (`:170-175`, `:191-196`).
pub fn address_in(data: &Compound) -> Result<Location, Refusal> {
    let fixed = data.contains_key(&KEY_POS.into()) || data.contains_key(&KEY_DIM.into());
    let tracked = data.contains_key(&KEY_MSB.into()) || data.contains_key(&KEY_LSB.into());
    match (fixed, tracked) {
        (true, true) => Err(Refusal::Ambiguous),
        (false, false) => Err(Refusal::NotAnAddress),
        (true, false) => {
            let packed = long(data, KEY_POS, Refusal::NoPosition)?;
            let dimension = text(data, KEY_DIM, Refusal::NoDimension)?;
            if dimension.is_empty() {
                // `getString` answers "" for an absent key, and Java then builds
                // a `ResourceLocation` out of it (`:173-174`).
                return Err(Refusal::NoDimension);
            }
            // `unpack` masks, so the result is inside the grid by construction:
            // a long cannot hold a coordinate the grid refuses. The damage a mask
            // can do happens on the way in, in `fixed_payload`.
            Location::fixed(dimension.as_str(), unpack(packed))
        }
        (false, true) => {
            let msb = long(data, KEY_MSB, Refusal::NoIdentifier { key: KEY_MSB })?;
            let lsb = long(data, KEY_LSB, Refusal::NoIdentifier { key: KEY_LSB })?;
            Ok(Location::tracked(Token::from_halves(msb, lsb)))
        }
    }
}

/// An address wrapped in the controller's envelope, ready to be saved:
/// `NType` is the factory's short id and `Data` its payload
/// (`StandardFactoryController.java:262-271`).
pub fn write(location: &Location) -> Result<Compound, Refusal> {
    let (id, data) = match location {
        Location::Fixed(site) => (STATIC_LOCATION_ID, fixed_payload(site)?),
        Location::Tracked(entity) => (ENTITY_LOCATION_ID, tracked_payload(*entity)),
    };
    Ok(Compound::from([
        (NEW_TYPE.into(), Tag::Short(id)),
        (DATA.into(), Tag::Compound(data)),
    ]))
}

/// The address an envelope holds (`StandardFactoryController.java:274-312`).
///
/// **The id is resolved before the payload is read**, as Java does: an unknown
/// `NType` is refused for its id even when `Data` is missing or corrupt, because
/// "no factory for this id" is the real cause and the payload may belong to a
/// factory this build does not have.
pub fn read(envelope: &Compound) -> Result<Location, Refusal> {
    let id = match envelope.get(&NEW_TYPE.into()) {
        Some(Tag::Short(id)) => *id,
        Some(_) => return Err(Refusal::NotAShort { key: NEW_TYPE }),
        None => return Err(Refusal::NoSerializationId),
    };
    if id != STATIC_LOCATION_ID && id != ENTITY_LOCATION_ID {
        return Err(Refusal::UnknownIdentifier { id });
    }
    let data = match envelope.get(&DATA.into()) {
        Some(Tag::Compound(data)) => data,
        Some(_) => return Err(Refusal::NotACompound { key: DATA }),
        None => return Err(Refusal::NoData),
    };
    if id == STATIC_LOCATION_ID {
        StaticLocationFactory::new().address(data)
    } else {
        EntityLocationFactory::new().address(data)
    }
}

/// A factory whose output is an address: Java's `ILocationFactory`, restricted
/// to the members a location factory actually has.
///
/// **No controller argument.** Java hands `IFactoryController` to both
/// `getNewInstance` forms (`:27`, `:45`) because a factory *may* ask it for a
/// fresh token — `BuildingBasedRequesterFactory` does exactly that
/// (`:44`). Neither location factory reads it: they call a constructor
/// (`StaticLocation.java:191`, `EntityLocation.java:211`). The port does not take
/// an argument no implementation reads; a caller that needs the controller
/// already holds it.
pub trait LocationFactory {
    /// The Java class name, for a refusal or a ledger. Not a `lang` key.
    fn name(&self) -> &'static str;

    /// `getFactoryOutputType` (`IFactory.java:22`), as the class name
    /// `Class.getName()` would have answered (`TypeTokenFactory.java:45`).
    fn output(&self) -> &'static str;

    /// `getSerializationId` (`IFactory.java:36`) — the short that goes into
    /// `NType` (`StandardFactoryController.java:267`).
    fn serialization_id(&self) -> i16;

    /// `getNewInstance(controller, input)` (`ILocationFactory.java:45`), with no
    /// context. **Not the interface's varargs default**: this is the form
    /// `StaticLocation.Factory` implements (`:202-205`) and
    /// `EntityLocation.Factory` implements (`:207-212`).
    fn get_location(&self, input: &Tag) -> Result<Location, Refusal>;

    /// The context-carrying form. Java's interface default refuses any context
    /// (`:29-32`); `StaticLocation.Factory` overrides it with "exactly one, the
    /// dimension" (`:179-192`). Each implementation below cites which one it is.
    fn with_context(&self, input: &Tag, context: &[Tag]) -> Result<Location, Refusal>;

    /// `serialize(controller, output)` (`IFactory.java:58`): the payload the
    /// controller nests under `Data`.
    fn payload(&self, location: &Location) -> Result<Compound, Refusal>;

    /// `deserialize(controller, nbt)` (`IFactory.java:69`).
    fn address(&self, data: &Compound) -> Result<Location, Refusal>;
}

/// `StaticLocation.Factory` (`:114-225`): a block position in a dimension.
///
/// Its input is a **position**, and the dialogue between the two forms is Java's
/// own: [`Self::get_location`] is the one-argument overload Java fills with
/// `Level.OVERWORLD` (`:204`), [`Self::with_context`] is the one a building
/// calls with its colony's dimension.
pub struct StaticLocationFactory;

impl StaticLocationFactory {
    pub fn new() -> Self {
        StaticLocationFactory
    }
}

impl Default for StaticLocationFactory {
    fn default() -> Self {
        Self::new()
    }
}

impl LocationFactory for StaticLocationFactory {
    fn name(&self) -> &'static str {
        OWNED[0].0
    }

    fn output(&self) -> &'static str {
        STATIC_OUTPUT
    }

    fn serialization_id(&self) -> i16 {
        STATIC_LOCATION_ID
    }

    /// `getNewInstance(factoryController, blockPos)` (`StaticLocation.java:202-205`).
    ///
    /// **Refused, and this is the divergence of the module.** Java answers
    /// `new StaticLocation(input, Level.OVERWORLD)`: a hut the caller forgot to
    /// place in a dimension silently becomes a hut in the overworld, at those
    /// coordinates. [`Refusal::NoDimension`] instead — a caller that did not say
    /// where the thing is does not know, and a delivery to the overworld is a
    /// delivery to the wrong world.
    fn get_location(&self, input: &Tag) -> Result<Location, Refusal> {
        let _ = position_in(input)?;
        Err(Refusal::NoDimension)
    }

    /// `getNewInstance(factoryController, blockPos, context...)` (`:179-192`):
    /// `NUMBER_OR_CONTEXTS` is 1, and the one is the dimension.
    fn with_context(&self, input: &Tag, context: &[Tag]) -> Result<Location, Refusal> {
        if context.len() != 1 {
            return Err(Refusal::UnsupportedContext {
                factory: self.name(),
                given: context.len(),
            });
        }
        let dimension = match &context[0] {
            Tag::String(name) => name.to_string_lossy(),
            _ => {
                return Err(Refusal::NotADimension {
                    factory: self.name(),
                });
            }
        };
        if dimension.is_empty() {
            return Err(Refusal::NoDimension);
        }
        Location::fixed(dimension.as_str(), position_in(input)?)
    }

    fn payload(&self, location: &Location) -> Result<Compound, Refusal> {
        match location {
            Location::Fixed(site) => fixed_payload(site),
            Location::Tracked(_) => Err(Refusal::WrongKind {
                factory: self.name(),
            }),
        }
    }

    fn address(&self, data: &Compound) -> Result<Location, Refusal> {
        match address_in(data)? {
            fixed @ Location::Fixed(_) => Ok(fixed),
            Location::Tracked(_) => Err(Refusal::WrongKind {
                factory: self.name(),
            }),
        }
    }
}

/// `EntityLocation.Factory` (`:136-231`): an id whose place is read from the
/// world, saved as two longs.
pub struct EntityLocationFactory;

impl EntityLocationFactory {
    pub fn new() -> Self {
        EntityLocationFactory
    }
}

impl Default for EntityLocationFactory {
    fn default() -> Self {
        Self::new()
    }
}

impl LocationFactory for EntityLocationFactory {
    fn name(&self) -> &'static str {
        OWNED[1].0
    }

    fn output(&self) -> &'static str {
        ENTITY_OUTPUT
    }

    fn serialization_id(&self) -> i16 {
        ENTITY_LOCATION_ID
    }

    /// `getNewInstance(factoryController, entity)` (`:207-212`) keeps
    /// `entity.getUUID()`. The port's input is the id in the shape Java saves it
    /// (`Id_MSB`/`Id_LSB`), because a wasm guest holds ids and not entities.
    fn get_location(&self, input: &Tag) -> Result<Location, Refusal> {
        let data = match input {
            Tag::Compound(data) => data,
            _ => {
                return Err(Refusal::NotACompound { key: KEY_MSB });
            }
        };
        let msb = long(data, KEY_MSB, Refusal::NoIdentifier { key: KEY_MSB })?;
        let lsb = long(data, KEY_LSB, Refusal::NoIdentifier { key: KEY_LSB })?;
        Ok(Location::tracked(Token::from_halves(msb, lsb)))
    }

    /// **No override in Java** (`:207-212`), so the interface's default applies:
    /// any context at all is refused (`ILocationFactory.java:29-32`), message and
    /// all ("Unsupported context - Too many parameters. None is needed.!").
    fn with_context(&self, input: &Tag, context: &[Tag]) -> Result<Location, Refusal> {
        if !context.is_empty() {
            return Err(Refusal::UnsupportedContext {
                factory: self.name(),
                given: context.len(),
            });
        }
        self.get_location(input)
    }

    fn payload(&self, location: &Location) -> Result<Compound, Refusal> {
        match location {
            Location::Tracked(entity) => Ok(tracked_payload(*entity)),
            Location::Fixed(_) => Err(Refusal::WrongKind {
                factory: self.name(),
            }),
        }
    }

    fn address(&self, data: &Compound) -> Result<Location, Refusal> {
        match address_in(data)? {
            tracked @ Location::Tracked(_) => Ok(tracked),
            Location::Fixed(_) => Err(Refusal::WrongKind {
                factory: self.name(),
            }),
        }
    }
}

/// A position as a factory input: the port's `{x, y, z}`, which is how
/// `requests::nbt::position` already writes one (`src/requests/nbt.rs:21-25`).
fn position_in(tag: &Tag) -> Result<[i32; 3], Refusal> {
    let data = match tag {
        Tag::Compound(data) => data,
        _ => return Err(Refusal::NotAPosition),
    };
    Ok([
        coordinate(data, "x", Axis::X)?,
        coordinate(data, "y", Axis::Y)?,
        coordinate(data, "z", Axis::Z)?,
    ])
}

/// One axis of a position, refused by its own name when it is not a whole
/// coordinate of a block.
fn coordinate(data: &Compound, key: &'static str, axis: Axis) -> Result<i32, Refusal> {
    let value = long(data, key, Refusal::NoPosition)?;
    i32::try_from(value).map_err(|_| Refusal::OutsideTheGrid { axis, value })
}

/// `CompoundTag.getLong`: an integer in whichever width it was saved, and a
/// refusal for both "absent" and "not a number".
///
/// **Four other modules already carry this read and none of them is public**
/// (`requests/nbt.rs:38-41`, `colony/nbt.rs`, `persistence/nbt.rs`,
/// `manager_07/nbt.rs:38-47` — the last one is `mod nbt;`, private). The copy here
/// is the fifth and the last: `MANQUANT.md` §1 asks for one home in `base::nbt`.
fn long(data: &Compound, key: &'static str, absent: Refusal) -> Result<i64, Refusal> {
    match data.get(&key.into()) {
        None => Err(absent),
        Some(Tag::Long(value)) => Ok(*value),
        Some(Tag::Int(value)) => Ok(i64::from(*value)),
        Some(Tag::Short(value)) => Ok(i64::from(*value)),
        Some(Tag::Byte(value)) => Ok(i64::from(*value)),
        Some(_) => Err(Refusal::NotAnInteger { key }),
    }
}

/// `CompoundTag.getString`, with absence told apart from a tag of another kind.
fn text(data: &Compound, key: &'static str, absent: Refusal) -> Result<String, Refusal> {
    match data.get(&key.into()) {
        None => Err(absent),
        Some(Tag::String(value)) => Ok(value.to_string_lossy()),
        Some(_) => Err(Refusal::NotText { key }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::{Building, Colony};
    use crate::manager_07::building_requester::BuildingRequester;
    use crate::requestsystem_location::MAX_XZ;

    const OVERWORLD: &str = "minecraft:overworld";

    fn hut() -> Location {
        Location::fixed(OVERWORLD, [10, 64, -3]).expect("inside the grid")
    }

    fn courier() -> Location {
        Location::tracked(Token::from_halves(0x0123_4567, -0x00AB_CDEF))
    }

    /// `StaticLocation.Factory.serialize` (`:153-159`) and its `deserialize`
    /// (`:170-175`), in that order: the address that goes in is the one that
    /// comes out.
    #[test]
    fn a_static_address_round_trips_through_its_payload() {
        let location = hut();
        let data = payload(&location).expect("inside the grid");
        assert_eq!(address_in(&data), Ok(location));
        assert_eq!(data.len(), 2, "Pos and Dim, nothing else");
        assert_eq!(
            data.get(&KEY_POS.into()),
            Some(&Tag::Long(pack([10, 64, -3]))),
            "`compound.putLong(NBT_POS, ...asLong())`, StaticLocation.java:156"
        );
        assert_eq!(
            data.get(&KEY_DIM.into()),
            Some(&Tag::String(OVERWORLD.into())),
            "`compound.putString(NBT_DIM, ...location().toString())`, :157"
        );
    }

    /// The position is **one packed long**, not three ints: a save written here
    /// has to be readable by Java's `BlockPos.of(nbt.getLong(...))` (`:172`), and
    /// the port's other position convention (`{x, y, z}`, `requests/nbt.rs:23`)
    /// would not be.
    #[test]
    fn the_saved_position_is_the_packed_long_not_three_ints() {
        let data = payload(&hut()).expect("inside the grid");
        assert!(matches!(data.get(&KEY_POS.into()), Some(Tag::Long(_))));
        for axis in ["x", "y", "z"] {
            assert!(
                !data.contains_key(&axis.into()),
                "{axis} has no key of its own in StaticLocation's compound"
            );
        }
        // Negative coordinates are where a hand-rolled packing would go wrong.
        for at in [[-3, 71, 1208], [30_000_000, 255, -30_000_000], [0, -64, 0]] {
            let location = Location::fixed(OVERWORLD, at).expect("inside the grid");
            assert_eq!(address_in(&payload(&location).expect("inside the grid")), Ok(location));
        }
    }

    /// `EntityLocation.Factory.serialize` (`:174-181`): the two halves of the
    /// UUID, and no dimension at all — Java stores none, because the entity
    /// carries it (`:28-29`).
    #[test]
    fn an_entity_address_round_trips_through_its_two_halves() {
        let location = courier();
        let data = payload(&location).expect("an id always writes");
        assert_eq!(data.len(), 2, "Id_MSB and Id_LSB, nothing else");
        assert_eq!(data.get(&KEY_MSB.into()), Some(&Tag::Long(0x0123_4567)));
        assert_eq!(data.get(&KEY_LSB.into()), Some(&Tag::Long(-0x00AB_CDEF)));
        assert_eq!(address_in(&data), Ok(location));
    }

    /// Java's `getString` answers `""` for an absent key and then builds a
    /// `ResourceLocation` from nothing (`:173-174`). Empty names nothing.
    #[test]
    fn a_payload_without_a_dimension_is_refused() {
        let without = Compound::from([(KEY_POS.into(), Tag::Long(0))]);
        assert_eq!(address_in(&without), Err(Refusal::NoDimension));
        let empty = Compound::from([
            (KEY_POS.into(), Tag::Long(0)),
            (KEY_DIM.into(), Tag::String("".into())),
        ]);
        assert_eq!(address_in(&empty), Err(Refusal::NoDimension));
    }

    /// Java's `getLong` answers `0` for an absent `Pos` and builds the address at
    /// the world origin (`:172`).
    #[test]
    fn a_payload_without_a_position_is_refused() {
        let without = Compound::from([(KEY_DIM.into(), Tag::String(OVERWORLD.into()))]);
        assert_eq!(address_in(&without), Err(Refusal::NoPosition));
    }

    #[test]
    fn a_position_of_another_kind_is_refused_and_named_by_its_key() {
        let wrong = Compound::from([
            (KEY_POS.into(), Tag::String("10 64 -3".into())),
            (KEY_DIM.into(), Tag::String(OVERWORLD.into())),
        ]);
        assert_eq!(
            address_in(&wrong),
            Err(Refusal::NotAnInteger { key: KEY_POS })
        );
    }

    #[test]
    fn a_dimension_of_another_kind_is_refused_and_named_by_its_key() {
        let wrong = Compound::from([
            (KEY_POS.into(), Tag::Long(0)),
            (KEY_DIM.into(), Tag::Int(3)),
        ]);
        assert_eq!(address_in(&wrong), Err(Refusal::NotText { key: KEY_DIM }));
    }

    /// Java's `getLong` reads each half missing as `0` (`:195`), i.e. the empty
    /// UUID — an address no entity ever had.
    #[test]
    fn an_entity_payload_missing_a_half_is_refused() {
        let half = Compound::from([(KEY_MSB.into(), Tag::Long(1))]);
        assert_eq!(
            address_in(&half),
            Err(Refusal::NoIdentifier { key: KEY_LSB })
        );
    }

    /// Java cannot write both shapes; a compound that holds both names two
    /// addresses, and picking one hides the corruption.
    #[test]
    fn a_payload_naming_both_shapes_is_refused() {
        let both = Compound::from([
            (KEY_POS.into(), Tag::Long(0)),
            (KEY_DIM.into(), Tag::String(OVERWORLD.into())),
            (KEY_MSB.into(), Tag::Long(0)),
            (KEY_LSB.into(), Tag::Long(1)),
        ]);
        assert_eq!(address_in(&both), Err(Refusal::Ambiguous));
        assert_eq!(
            Refusal::Ambiguous.name(),
            "rs.location.refusal.ambiguous",
            "the cause is not 'a missing key', and its name says so"
        );
    }

    #[test]
    fn a_payload_naming_neither_shape_is_refused() {
        assert_eq!(address_in(&Compound::new()), Err(Refusal::NotAnAddress));
    }

    /// `StandardFactoryController.serialize` (`:262-271`): the id under `NType`,
    /// the payload under `Data`, and nothing else.
    #[test]
    fn the_envelope_carries_the_serialization_id_and_the_data() {
        let envelope = write(&hut()).expect("inside the grid");
        assert_eq!(envelope.len(), 2);
        assert_eq!(
            envelope.get(&NEW_TYPE.into()),
            Some(&Tag::Short(3)),
            "StaticLocation.Factory.getSerializationId, SerializationIdentifierConstants.java:11"
        );
        assert!(matches!(envelope.get(&DATA.into()), Some(Tag::Compound(_))));
        assert_eq!(read(&envelope), Ok(hut()));
    }

    #[test]
    fn the_envelope_of_an_entity_address_carries_its_own_id() {
        let envelope = write(&courier()).expect("an id always writes");
        assert_eq!(
            envelope.get(&NEW_TYPE.into()),
            Some(&Tag::Short(4)),
            "EntityLocation.Factory.getSerializationId, :12"
        );
        assert_eq!(read(&envelope), Ok(courier()));
    }

    /// **The id is resolved before the payload is read**, as Java does
    /// (`:277-301` then `:305`): an unknown `NType` is refused for its id even
    /// when `Data` is absent, because "no factory for this id" is the real cause.
    #[test]
    fn an_unknown_serialization_id_is_refused_before_its_payload_is_read() {
        let bare = Compound::from([(NEW_TYPE.into(), Tag::Short(5))]);
        assert_eq!(
            read(&bare),
            Err(Refusal::UnknownIdentifier { id: 5 })
        );
        // 60 is MinimumStackRequestFactory's id in the same table: a real
        // neighbour, not a made-up number.
        let with_data = Compound::from([
            (NEW_TYPE.into(), Tag::Short(60)),
            (DATA.into(), Tag::Compound(Compound::new())),
        ]);
        assert_eq!(
            read(&with_data),
            Err(Refusal::UnknownIdentifier { id: 60 })
        );
    }

    #[test]
    fn an_envelope_without_a_serialization_id_is_refused() {
        assert_eq!(read(&Compound::new()), Err(Refusal::NoSerializationId));
        let legacy_only = Compound::from([(DATA.into(), Tag::Compound(Compound::new()))]);
        assert_eq!(read(&legacy_only), Err(Refusal::NoSerializationId));
    }

    #[test]
    fn an_ntype_of_another_kind_is_refused() {
        let wrong = Compound::from([(NEW_TYPE.into(), Tag::Int(3))]);
        assert_eq!(read(&wrong), Err(Refusal::NotAShort { key: NEW_TYPE }));
    }

    #[test]
    fn a_data_that_is_not_a_compound_is_refused_then_a_missing_one_too() {
        let wrong = Compound::from([
            (NEW_TYPE.into(), Tag::Short(STATIC_LOCATION_ID)),
            (DATA.into(), Tag::Int(0)),
        ]);
        assert_eq!(read(&wrong), Err(Refusal::NotACompound { key: DATA }));
        let absent = Compound::from([(NEW_TYPE.into(), Tag::Short(STATIC_LOCATION_ID))]);
        assert_eq!(read(&absent), Err(Refusal::NoData));
    }

    /// The two ids are read off the controller's own table, not chosen here. A
    /// save written by one side and read by the other depends on this agreeing.
    #[test]
    fn the_two_ids_are_the_ones_the_registration_table_holds() {
        for (name, id) in OWNED {
            assert!(
                crate::rs_factory::DECLARED.contains(&name),
                "{name} is not in StandardFactoryControllerInitializer's list"
            );
            let table = crate::rs_factory::VERIFIED_IDS
                .into_iter()
                .find(|(declared, _)| *declared == name)
                .map(|(_, id)| id);
            assert_eq!(table, Some(id), "{name}");
        }
        assert_eq!(StaticLocationFactory::new().serialization_id(), 3);
        assert_eq!(EntityLocationFactory::new().serialization_id(), 4);
    }

    #[test]
    fn the_output_names_are_java_s_own_class_names() {
        assert_eq!(
            StaticLocationFactory::new().output(),
            "com.minecolonies.core.colony.requestsystem.locations.StaticLocation"
        );
        assert_eq!(
            EntityLocationFactory::new().output(),
            "com.minecolonies.core.colony.requestsystem.locations.EntityLocation"
        );
        assert_eq!(StaticLocationFactory::new().name(), "StaticLocation.Factory");
        assert_eq!(EntityLocationFactory::new().name(), "EntityLocation.Factory");
        assert_eq!(
            POSITION_INPUT, "net.minecraft.core.BlockPos",
            "TypeToken.of(BlockPos.class), StaticLocation.java:139-142"
        );
        assert_eq!(
            ENTITY_INPUT, "net.minecraft.world.entity.Entity",
            "TypeToken.of(Entity.class), EntityLocation.java:160-163"
        );
        assert!(
            LOCATION_TYPE.ends_with("requestsystem.location.ILocation"),
            "TypeConstants.ILOCATION, TypeConstants.java:32"
        );
    }

    /// `StaticLocation.Factory.getNewInstance` (`:179-192`): `NUMBER_OR_CONTEXTS`
    /// is 1, and the one is the dimension. Zero, two, or a non-name are three
    /// different refusals, not one.
    #[test]
    fn the_static_factory_takes_exactly_one_context_and_it_is_the_dimension() {
        let factory = StaticLocationFactory::new();
        let at = Tag::compound([
            ("x", Tag::Int(10)),
            ("y", Tag::Int(64)),
            ("z", Tag::Int(-3)),
        ]);
        let expected = Location::fixed(OVERWORLD, [10, 64, -3]).expect("inside the grid");

        assert_eq!(
            factory.with_context(&at, &[Tag::String(OVERWORLD.into())]),
            Ok(expected)
        );
        assert_eq!(
            factory.with_context(&at, &[]).err(),
            Some(Refusal::UnsupportedContext {
                factory: "StaticLocation.Factory",
                given: 0
            }),
            "the interface default's message, said as a value (ILocationFactory.java:29-32)"
        );
        assert_eq!(
            factory
                .with_context(
                    &at,
                    &[Tag::String(OVERWORLD.into()), Tag::String(OVERWORLD.into())]
                )
                .err(),
            Some(Refusal::UnsupportedContext {
                factory: "StaticLocation.Factory",
                given: 2
            })
        );
        assert_eq!(
            factory.with_context(&at, &[Tag::Int(7)]).err(),
            Some(Refusal::NotADimension {
                factory: "StaticLocation.Factory"
            }),
            "`if (!(context[0] instanceof ResourceKey)) throw`, :186-189"
        );
        assert_eq!(
            factory.with_context(&at, &[Tag::String("".into())]).err(),
            Some(Refusal::NoDimension)
        );
    }

    /// **The divergence**: `getNewInstance(factoryController, blockPos)` answers
    /// `new StaticLocation(input, Level.OVERWORLD)` (`:202-205`). A hut in the
    /// overworld because nobody said otherwise is a hut in the wrong world.
    #[test]
    fn the_static_factory_does_not_pick_the_overworld_for_the_caller() {
        let factory = StaticLocationFactory::new();
        let at = Tag::compound([("x", Tag::Int(1)), ("y", Tag::Int(2)), ("z", Tag::Int(3))]);
        assert_eq!(factory.get_location(&at), Err(Refusal::NoDimension));
        assert_eq!(
            factory.get_location(&Tag::Int(0)).err(),
            Some(Refusal::NotAPosition)
        );
    }

    /// `EntityLocation.Factory` does not override the varargs form
    /// (`:207-212`), so the interface default applies verbatim: **any** context
    /// is refused.
    #[test]
    fn the_entity_factory_refuses_any_context() {
        let factory = EntityLocationFactory::new();
        let id = Tag::compound([(KEY_MSB, Tag::Long(1)), (KEY_LSB, Tag::Long(2))]);
        assert_eq!(
            factory.with_context(&id, &[]),
            Ok(Location::tracked(Token::from_halves(1, 2)))
        );
        assert_eq!(
            factory.with_context(&id, &[Tag::String(OVERWORLD.into())]).err(),
            Some(Refusal::UnsupportedContext {
                factory: "EntityLocation.Factory",
                given: 1
            })
        );
    }

    /// The entity factory's input is the id in the shape Java saves it, because
    /// `getNewInstance` keeps `entity.getUUID()` (`:211`) and a guest holds ids.
    #[test]
    fn the_entity_factory_reads_its_id_from_the_input_and_names_what_is_missing() {
        let factory = EntityLocationFactory::new();
        assert_eq!(
            factory.get_location(&Tag::Long(0)).err(),
            Some(Refusal::NotACompound { key: KEY_MSB })
        );
        let half = Tag::compound([(KEY_MSB, Tag::Long(9))]);
        assert_eq!(
            factory.get_location(&half).err(),
            Some(Refusal::NoIdentifier { key: KEY_LSB })
        );
    }

    /// A position the long cannot hold is refused where the bytes are made —
    /// including for a location built by hand, since the enum's variants are
    /// public and [`Location::fixed`] is not the only way in.
    #[test]
    fn a_position_outside_the_grid_is_refused_on_the_way_to_the_save() {
        let mut site = Site::new(OVERWORLD, [0, 0, 0]);
        site.at = [MAX_XZ + 1, 0, 0];
        let by_hand = Location::Fixed(site);
        let expected = Refusal::OutsideTheGrid {
            axis: Axis::X,
            value: i64::from(MAX_XZ) + 1,
        };
        assert_eq!(payload(&by_hand).err(), Some(expected.clone()));
        assert_eq!(write(&by_hand).err(), Some(expected));

        let far = Tag::compound([
            ("x", Tag::Long(33_554_432)),
            ("y", Tag::Int(64)),
            ("z", Tag::Int(0)),
        ]);
        assert_eq!(
            StaticLocationFactory::new()
                .with_context(&far, &[Tag::String(OVERWORLD.into())])
                .err(),
            Some(Refusal::OutsideTheGrid {
                axis: Axis::X,
                value: 33_554_432
            }),
            "the Java long holds 26 bits of x, not 32"
        );
    }

    /// Each factory writes its own kind and refuses the other, in both
    /// directions: `serialize` takes an object of its output type, so the wrong
    /// one is a caller's bug and not a corrupt file.
    #[test]
    fn each_factory_refuses_the_other_kind() {
        let fixed = StaticLocationFactory::new();
        let tracked = EntityLocationFactory::new();
        assert_eq!(
            fixed.payload(&courier()).err(),
            Some(Refusal::WrongKind {
                factory: "StaticLocation.Factory"
            })
        );
        assert_eq!(
            tracked.payload(&hut()).err(),
            Some(Refusal::WrongKind {
                factory: "EntityLocation.Factory"
            })
        );
        let fixed_data = payload(&hut()).expect("inside the grid");
        assert_eq!(
            tracked.address(&fixed_data).err(),
            Some(Refusal::WrongKind {
                factory: "EntityLocation.Factory"
            })
        );
        let tracked_data = payload(&courier()).expect("an id always writes");
        assert_eq!(
            fixed.address(&tracked_data).err(),
            Some(Refusal::WrongKind {
                factory: "StaticLocation.Factory"
            })
        );
    }

    /// The width tolerance is `getLong`'s: a save written by hand with an `Int`
    /// reads, and it means the same block. This is the one place the port
    /// accepts something Java would not have written.
    #[test]
    fn a_narrower_integer_reads_as_the_long_it_was_meant_to_be() {
        // `pack([0, 64, 0])` is 64, so an `Int` can hold this whole position.
        let narrow = Compound::from([
            (KEY_POS.into(), Tag::Int(64)),
            (KEY_DIM.into(), Tag::String(OVERWORLD.into())),
        ]);
        assert_eq!(unpack(64), [0, 64, 0]);
        assert_eq!(
            address_in(&narrow),
            Ok(Location::fixed(OVERWORLD, [0, 64, 0]).expect("inside the grid"))
        );
        let narrow_halves = Compound::from([
            (KEY_MSB.into(), Tag::Byte(0)),
            (KEY_LSB.into(), Tag::Short(9)),
        ]);
        assert_eq!(
            address_in(&narrow_halves),
            Ok(Location::tracked(Token::from_halves(0, 9)))
        );
    }

    /// The raccord, measured on bytes: the address this module writes is the one
    /// `manager_07::building_requester::save` already saves beside a hut, so the
    /// packing and the key names cannot drift apart.
    ///
    /// **And the difference, which is theirs to fix.** That module writes the
    /// bare payload under `Location` (`save.rs:101-104`) where Java writes the
    /// envelope — `BuilderBasedRequester.serialize` calls
    /// `controller.serialize(getLocation())` (`BuildingBasedRequester.java:53`),
    /// which nests `{NType, Data}` (`StandardFactoryController.java:262-271`).
    /// [`read`] therefore refuses their compound, by name. Wiring that file to
    /// [`write`] is a one-line change, and it is outside this folder.
    #[test]
    fn a_saved_requester_location_is_the_payload_this_module_writes() {
        let mut colony = Colony::new(7, "Bridgewater", OVERWORLD, [0, 70, 0], 1);
        colony.buildings.push(Building::new("minecolonies:blockhutbuilder", [10, 64, 10], 3));
        let requester =
            BuildingRequester::on_building(&colony, [10, 64, 10], Token::from_halves(1, 2));

        let saved = crate::manager_07::building_requester::save::write(&requester);
        let their_location = match saved.get(&"Location".into()) {
            Some(Tag::Compound(data)) => data,
            _ => panic!("save::write nests Location as a compound"),
        };
        let mine = Location::fixed(OVERWORLD, [10, 64, 10]).expect("inside the grid");

        assert_eq!(
            payload(&mine).expect("inside the grid"),
            their_location.to_owned(),
            "same two keys, same packed long — one address, one encoding"
        );
        assert_eq!(address_in(their_location), Ok(mine));
        assert_eq!(
            read(their_location),
            Err(Refusal::NoSerializationId),
            "their compound is the payload; Java writes the envelope around it"
        );
    }
}
