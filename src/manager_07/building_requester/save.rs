//! The two keys a hut writes beside its own, and the shape inside each.
//!
//! Java reference: `BuildingBasedRequester.java:24-26` (the two key names),
//! `:41-57` (the compound), `:65-70` (the byte form this file does **not** port),
//! `core/colony/requestsystem/locations/StaticLocation.java:117-119`, `:151-175`
//! (a location is a packed long and a dimension name) and
//! `api/colony/requestsystem/token/AbstractTokenFactory.java:17-46` (a token is
//! two longs). Where the requester lives in a hut's own compound:
//! `AbstractBuilding.java:1295`, `:1310-1319` — key `Requestor`
//! (`api/util/constant/NbtTagConstants.java:230`), restored on load or built
//! fresh when the key is absent.
//!
//! **Faithful to the byte, down to the packing.** The location is saved the way
//! `StaticLocation.Factory.serialize` saves it (`:156-157`): `Pos`, one long
//! holding a whole block position, and `Dim`, the dimension's registry name. The
//! reader inverts it with vanilla's `BlockPos.of` (`:172`), so a save written by
//! a Java server reads here as the same position, negative coordinates and all —
//! a hand-rolled `[i32; 3]` string would not.
//!
//! **The colony is not in the file,** because it is not in Java's record: the
//! caller supplies it, and the caller is always right — this compound is read
//! out of a hut that belongs to a colony (`AbstractBuilding.java:1310-1319`).
//!
//! **Two refusals where Java defaults.** A missing `Location` key makes Java read
//! an empty compound and build a location at `0,0,0` in the empty dimension
//! (`:43`, `StaticLocation.java:170-175`); a missing `Id` makes `getLong` answer
//! zero and the token becomes the empty UUID (`:44`). The port refuses both by
//! name rather than inventing a requester that points at nothing:
//! [`Refusal::NoLocation`], [`Refusal::NoId`], and the module's doc says they are
//! the port's.

use mod_api::{Compound, Tag};

use crate::base::ident::Site;
use crate::colony_requests::Token;
// The four tag reads this file shares with the managers of `crate::manager_07`
// (`src/manager_07/nbt.rs:36-62`): `long` widens the narrower widths the way
// `CompoundTag.getLong` does, `compound` only answers when the key holds one, and
// `text_of` is `getString` for a tag already in hand.
use crate::manager_07::nbt;

use super::requester::BuildingRequester;
use super::Refusal;

/// Java's `NBT_LOCATION` (`BuildingBasedRequester.java:25`).
pub const KEY_LOCATION: &str = "Location";
/// Java's `NBT_ID` (`BuildingBasedRequester.java:26`).
pub const KEY_ID: &str = "Id";
/// Where a hut files its requester in its own compound: `TAG_REQUESTOR_ID`
/// (`api/util/constant/NbtTagConstants.java:230`), written at
/// `AbstractBuilding.java:1295` and read at `:1312-1319`.
pub const BUILDING_KEY: &str = "Requestor";

/// `StaticLocation.Factory.NBT_POS` (`:118`).
const LOCATION_POS: &str = "Pos";
/// `StaticLocation.Factory.NBT_DIM` (`:119`).
const LOCATION_DIM: &str = "Dim";
/// `AbstractTokenFactory.NBT_MSB` (`:18`).
const TOKEN_MSB: &str = "Id_MSB";
/// `AbstractTokenFactory.NBT_LSB` (`:19`).
const TOKEN_LSB: &str = "Id_LSB";

/// A block position packed into one `long`, vanilla's `BlockPos.asLong`:
/// `x` on 26 bits at the top, `z` on 26 in the middle, `y` on 12 at the bottom,
/// each masked so a coordinate outside its field wraps instead of corrupting its
/// neighbour.
///
/// **Vanilla, not MineColonies**: the layout lives in `net.minecraft.core.BlockPos`,
/// which `minecolonies-src` does not contain. `StaticLocation.java:156` calls it
/// and that is the citation the port has. The packing half is written a second
/// time in this repository — `ui_window_17::reactivate::as_long`
/// (`src/ui_window_17/reactivate.rs:182-193`) — and is repeated here rather than
/// imported, because that one is a window's seed helper with no unpacking
/// counterpart, and a manager that depends on a window would be a dependency the
/// other way round. `MANQUANT.md` §1 asks for one home in `crate::base::coords`.
pub fn pack(at: [i32; 3]) -> i64 {
    let x = (at[0] & 0x03FF_FFFF) as u64;
    let z = (at[2] & 0x03FF_FFFF) as u64;
    let y = (at[1] & 0xFFF) as u64;
    ((x << 38) | (z << 12) | y) as i64
}

/// The position back out of the long, vanilla's `BlockPos.of`: three sign
/// extensions, so `y = -1` reads back as `-1` and not as `4095`.
pub fn unpack(packed: i64) -> [i32; 3] {
    [
        (packed >> 38) as i32,
        ((packed << 52) >> 52) as i32,
        ((packed << 26) >> 38) as i32,
    ]
}

/// Writes the requester as Java writes it: `Location` as a compound and `Id` as a
/// compound, both nested (`BuildingBasedRequester.java:49-57`).
///
/// The cache is **not** written: Java's `serialize` never touches its `building`
/// field either (`:49-57`), and it is a pointer to a live object there, so a save
/// that carried it would write a hut the loader will build again.
pub fn write(requester: &BuildingRequester) -> Compound {
    let site = requester.site();
    let location = Tag::compound([
        (LOCATION_POS, Tag::Long(pack(site.at))),
        (LOCATION_DIM, Tag::String(site.dimension.as_str().into())),
    ]);
    let id = Tag::compound([
        (TOKEN_MSB, Tag::Long(requester.id().msb())),
        (TOKEN_LSB, Tag::Long(requester.id().lsb())),
    ]);
    Compound::from([
        (KEY_LOCATION.into(), location),
        (KEY_ID.into(), id),
    ])
}

/// Reads a requester back, in the colony the caller is reading a hut of.
///
/// A read is tolerant about *widths* and strict about *absence*: `nbt::long`
/// accepts an `Int` where a `Long` was written, as `CompoundTag.getLong` does,
/// and a missing key is a named refusal rather than a zero.
pub fn read(data: &Compound, colony: i32) -> Result<BuildingRequester, Refusal> {
    let location = nbt::compound(data, KEY_LOCATION).ok_or(Refusal::NoLocation)?;
    let at = nbt::long(location, LOCATION_POS)
        .map(unpack)
        .ok_or(Refusal::NoLocation)?;
    let dimension = location
        .get(&LOCATION_DIM.into())
        .and_then(nbt::text_of)
        .ok_or(Refusal::NoLocation)?;
    let id = nbt::compound(data, KEY_ID).ok_or(Refusal::NoId)?;
    let (Some(msb), Some(lsb)) = (nbt::long(id, TOKEN_MSB), nbt::long(id, TOKEN_LSB)) else {
        return Err(Refusal::NoId);
    };
    Ok(BuildingRequester::new(
        colony,
        Site::new(dimension.as_str(), at),
        Token::from_halves(msb, lsb),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::{Building, Colony};

    const HUT: [i32; 3] = [10, 64, 10];
    const HUT_KIND: &str = "minecolonies:blockhutbuilder";
    const OVERWORLD: &str = "minecraft:overworld";

    fn colony() -> Colony {
        let mut colony = Colony::new(7, "Bridgewater", OVERWORLD, [0, 70, 0], 1);
        colony.buildings.push(Building::new(HUT_KIND, HUT, 3));
        colony
    }

    /// The headline round trip: what a hut saves, the hut reads back — the two
    /// keys of `:25-26`, the location of `StaticLocation.java:156-157`, the token
    /// of `AbstractTokenFactory.java:42-43`.
    #[test]
    fn a_saved_requester_reads_back_with_its_location_and_its_id() {
        let colony = colony();
        let requester = BuildingRequester::on_building(
            &colony,
            [-3, 71, 1208],
            Token::from_halves(0x0123_4567, -0x00AB_CDEF),
        );

        let saved = write(&requester);
        let location = nbt::compound(&saved, KEY_LOCATION).expect("Location is a compound");
        assert_eq!(nbt::long(location, LOCATION_POS), Some(pack([-3, 71, 1208])));
        assert_eq!(
            location.get(&LOCATION_DIM.into()).and_then(nbt::text_of).as_deref(),
            Some(OVERWORLD),
            "the dimension's registry name, StaticLocation.java:157"
        );
        let id = nbt::compound(&saved, KEY_ID).expect("Id is a compound");
        assert_eq!(nbt::long(id, TOKEN_MSB), Some(0x0123_4567));
        assert_eq!(nbt::long(id, TOKEN_LSB), Some(-0x00AB_CDEF));

        let back = read(&saved, 7).expect("both keys are there");
        assert_eq!(back, requester, "same colony, same site, same identity");
        assert_eq!(back.site().at, [-3, 71, 1208]);
        assert_eq!(back.id(), Token::from_halves(0x0123_4567, -0x00AB_CDEF));
        assert!(back.cached().is_none(), "the cache is not a saved field");
    }

    /// The packing is vanilla's, so the two halves of the long have to land where
    /// `BlockPos.asLong` puts them and come back out.
    #[test]
    fn the_packed_position_round_trips_including_the_negative_ones() {
        for at in [
            [0, 0, 0],
            [1, 0, 0],
            [0, -1, 0],
            [-1, 0, 0],
            [-3, 71, 1208],
            [30_000_000, 255, -30_000_000],
            [-30_000_000, -64, 30_000_000],
        ] {
            assert_eq!(unpack(pack(at)), at, "{at:?}");
        }
        assert_eq!(pack([1, 0, 0]), 1 << 38, "x on 26 bits at the top");
        assert_eq!(pack([0, 0, 1]), 1 << 12, "z on 26 in the middle");
        assert_eq!(pack([0, 1, 0]), 1, "y on 12 at the bottom");
        assert_eq!(unpack(pack([0, -1, 0])), [0, -1, 0], "sign extension, not 4095");
    }

    /// A save with a hole is a named refusal, not a requester at the origin.
    #[test]
    fn a_saved_requester_without_a_location_or_an_id_is_refused_by_name() {
        assert_eq!(read(&Compound::new(), 7).err(), Some(Refusal::NoLocation));

        // A location with no `Pos`: Java would read 0 and build a hut-key at the
        // world origin (`StaticLocation.java:172-174`).
        let without_pos = Compound::from([(
            KEY_LOCATION.into(),
            Tag::compound([(LOCATION_DIM, Tag::String(OVERWORLD.into()))]),
        )]);
        assert_eq!(read(&without_pos, 7).err(), Some(Refusal::NoLocation));

        // A location with no `Dim`.
        let without_dim = Compound::from([(
            KEY_LOCATION.into(),
            Tag::compound([(LOCATION_POS, Tag::Long(0))]),
        )]);
        assert_eq!(read(&without_dim, 7).err(), Some(Refusal::NoLocation));

        // Both keys but a token that is not one.
        let without_id = Compound::from([(
            KEY_LOCATION.into(),
            Tag::compound([
                (LOCATION_POS, Tag::Long(pack(HUT))),
                (LOCATION_DIM, Tag::String(OVERWORLD.into())),
            ]),
        )]);
        assert_eq!(read(&without_id, 7).err(), Some(Refusal::NoId));
    }

    /// The width tolerance is `getLong`'s, and it is not a tolerance about keys.
    #[test]
    fn a_narrower_integer_reads_as_the_long_it_was_written_as() {
        // `pack([0, 64, 0]) == 64`, so a `Tag::Int` can hold this whole position.
        let narrow = Compound::from([
            (
                KEY_LOCATION.into(),
                Tag::compound([
                    (LOCATION_POS, Tag::Int(64)),
                    (LOCATION_DIM, Tag::String(OVERWORLD.into())),
                ]),
            ),
            (
                KEY_ID.into(),
                Tag::compound([(TOKEN_MSB, Tag::Byte(0)), (TOKEN_LSB, Tag::Short(9))]),
            ),
        ]);
        let requester = read(&narrow, 7).expect("the widths are narrower, the keys are there");
        assert_eq!(requester.id(), Token::from_halves(0, 9));
        assert_eq!(requester.at(), [0, 64, 0], "the same position, read from an Int");
        assert_eq!(pack([0, 64, 0]), 64);
    }
}
