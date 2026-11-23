//! Where a hut sits in its blueprint: the rotation, the style, the mirror, and the
//! one number of those that Java spells as a sentinel.
//!
//! Java reference: `api/colony/buildings/ISchematicProvider.java` — `getCorners`
//! `:27`, `getRotation` `:67`, `getStructurePack` `:74`, `getBlueprintPath` `:88`,
//! `setIsMirrored` `:124`, `isMirrored` `:131`, `getSchematicName` `:138`,
//! `getMaxBuildingLevel` `:145`, `isDeconstructed` `:152`.
//!
//! **This is the data half, and it comes from the blueprint, not from the record.**
//! Java reads the style and the path off the block entity's blueprint data provider
//! (`core/colony/buildings/AbstractSchematicProvider.java:439-440`,
//! `:449-465`), which is a block entity — a thing a wasm mod does not get. So the
//! port takes the two strings as arguments and keeps them beside the building
//! record; [`Schematic::new`] is the shape a caller fills from whatever it read.
//!
//! **`getRotation()` is a quarter-turn index and `-1` means unknown.** The five
//! `return -1` of `getRotationFromBlueprint`
//! (`core/util/BuildingUtils.java:124-152`) are the block not being loaded, a
//! missing blueprint, a missing primary offset twice, and an exception. The real
//! answer is `(4 + worldRotation - structureRotation) % 4` (`:148`), so `0..=3`.
//! [`Rotation::of`] refuses the sentinel by name instead of letting `-1` mean
//! "north" — [`super::Refusal::RotationUnknown`].
//!
//! **`getSchematicName` is the kind's own name.** Every initialiser entry passes
//! the registry path as the schematic name —
//! `new DefaultBuildingInstance(colony, pos, "residence", 5)`
//! (`apiimp/initializer/ModBuildingsInitializer.java:247`), `"tavern"` (`:521`),
//! `SIMPLE_QUARRY_ID` (`:631`) — and the two classes that override it restate the
//! same string (`DefaultBuildingInstance.java:44-47` returns the field,
//! `BuildingMysticalSite.java:34-37` returns `"mysticalsite"`). That is why
//! [`Schematic::schematic_name`] takes the kind and builds nothing.
//!
//! **`getMaxBuildingLevel` is not the global 5.** A tavern stops at 3, a postbox
//! and a quarry at 1, a stash at 0 (`crate::colony_buildings::catalog`); the port
//! reads the kind's row rather than the constant.

use crate::building::Kind;

use super::Refusal;

/// A quarter turn of a building around the vertical axis.
///
/// Java has no type for it: [`crate::building::Building`] is stored with a
/// `rotation` in the block state (`0..=3`) and `getRotation` answers an `int`. The
/// enum is what makes the `-1` sentinel unrepresentable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: four quarter turns, and the fifth value is the refusal
pub enum Rotation {
    /// `0`: the blueprint's own orientation.
    None,
    /// `1`: a quarter turn clockwise — `90°` in the block state's terms.
    Clockwise,
    /// `2`: half a turn, `180°`.
    Half,
    /// `3`: three quarters, `270°`.
    CounterClockwise,
}

impl Rotation {
    /// Every rotation, in the order Java's number goes.
    pub const ALL: [Rotation; 4] = [
        Rotation::None,
        Rotation::Clockwise,
        Rotation::Half,
        Rotation::CounterClockwise,
    ];

    /// The rotation a quarter-turn index names, or
    /// [`Refusal::RotationUnknown`].
    ///
    /// **Refuses `-1` and nothing else is a guess**: `getRotationFromBlueprint`
    /// returns `-1` for "I could not read the blueprint"
    /// (`core/util/BuildingUtils.java:124-152`), and any value outside `0..=3` is a
    /// blueprint that lied. Both are the same answer to a caller: do not draw this
    /// hut at an angle you invented.
    pub fn of(quarter_turns: i32) -> Result<Rotation, Refusal> {
        match quarter_turns {
            0 => Ok(Rotation::None),
            1 => Ok(Rotation::Clockwise),
            2 => Ok(Rotation::Half),
            3 => Ok(Rotation::CounterClockwise),
            other => Err(Refusal::RotationUnknown { value: other }),
        }
    }

    /// The index Java stores, `0..=3`.
    pub fn quarter_turns(self) -> u8 {
        self as u8
    }

    /// The angle in degrees, which is what a renderer wants and never what the
    /// saved data holds.
    pub fn degrees(self) -> i32 {
        90 * i32::from(self.quarter_turns())
    }
}

/// The schematic facts of one hut: what a caller read from the blueprint, kept
/// together so a UI or a rule can be handed one value instead of four.
///
/// **Not a second truth.** Nothing here is derived: the two strings and the two
/// flags are exactly what Java's provider hands back, and the max level and the
/// schematic name are read from the kind's row at call time.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Schematic {
    /// The structure pack the blueprint came from, e.g. `medieval`
    /// (`AbstractSchematicProvider.java:449-465`).
    pub structure_pack: String,
    /// The blueprint's path inside the pack, e.g. `builder1`
    /// (`AbstractSchematicProvider.java:148-166`, saved under `TAG_PATH` at `:169`).
    pub blueprint_path: String,
    /// Whether the structure is mirrored (`isBuildingMirrored`,
    /// `AbstractSchematicProvider.java:493-501`).
    pub mirrored: bool,
    /// The quarter turn, or why there is none.
    pub rotation: Rotation,
}

impl Schematic {
    pub fn new(
        structure_pack: &str,
        blueprint_path: &str,
        mirrored: bool,
        rotation: Rotation,
    ) -> Schematic {
        Schematic {
            structure_pack: structure_pack.to_owned(),
            blueprint_path: blueprint_path.to_owned(),
            mirrored,
            rotation,
        }
    }

    /// The name Java's `getSchematicName` answers: the kind's registry path, with
    /// no namespace and no folder (`DefaultBuildingInstance.java:44-47`).
    ///
    /// It is the same string as [`Kind::name`], which is why this is a function of
    /// the kind and not a field: two places to store it would be two places to
    /// disagree.
    pub fn schematic_name(kind: Kind) -> &'static str {
        kind.name()
    }

    /// How far this kind may be upgraded: the kind's own row, not the global 5
    /// (`ISchematicProvider.java:145`, overridden by the tavern at 3, the postbox
    /// and the quarries at 1, the stash at 0 — `crate::colony_buildings::catalog`).
    pub fn max_level(kind: Kind) -> i32 {
        crate::colony_buildings::spec_of(kind).max_level
    }

    /// Whether the hut is a hole in the ground: `isDeconstructed`
    /// (`ISchematicProvider.java:152`), which Java sets without clearing
    /// `isBuilt` (`AbstractSchematicProvider.java:142-145`).
    pub fn is_deconstructed(building: &crate::building::Building) -> bool {
        building.stage() == crate::building::Stage::Deconstructed
    }

    /// The blueprint path with its level suffix stripped.
    ///
    /// **A helper of this port's own, not a Java contract**: nothing in Java splits
    /// a blueprint path this way. It is here because the one place Java *does*
    /// rewrite a numbered path is the rotation fallback — `"0.blueprint"` replaced
    /// by `"1.blueprint"` when the level's file is absent
    /// (`core/util/BuildingUtils.java:139-142`) — and a caller that wants to ask
    /// "do these two huts use the same structure at different levels" needs the
    /// same reading. Answers `None` when the path carries no trailing digit, so
    /// "no number" is not confused with "number zero".
    pub fn base_path(&self) -> Option<&str> {
        let trimmed = self
            .blueprint_path
            .trim_end_matches(|c: char| c.is_ascii_digit());
        if trimmed.len() == self.blueprint_path.len() || trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    }
}
