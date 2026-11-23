//! What a request asks for: the level each class derives, and the schematic a hut
//! order names.
//!
//! Java reference: `WorkOrderBuilding.create` (`:47-79`), `setCustomName`
//! (`:118-133`), `WorkOrderDecoration.create` (`:22-56`),
//! `WorkOrderPlantationField.create` (`:36-62`) and the `WorkOrderMiner`
//! constructor (`:50-61`).
//!
//! **Three tables look alike and only two agree.** A hut and a decoration read
//! the same switch — a build asks for 1, an upgrade for one more, a removal for 0,
//! a repair for what stands. A plantation field asks for **1 whatever the type**
//! and drops to 0 only for a removal (`:46-50`), so an upgraded field is asked
//! for at level 1 again. A mine level is fixed at *current 0, target 1*
//! (`WorkOrderMiner.java:59`). The port copies all three, because the builder reads the target and
//! the hut shows the difference.
//!
//! **The schematic name is built by removing its last character.** Java takes the
//! hut's blueprint path, deletes `".blueprint"` from it, deletes **one more
//! character**, and appends the level and the extension back
//! (`WorkOrderBuilding.java:64-65`):
//!
//! ```java
//! String schemPath = building.getBlueprintPath().replace(".blueprint", "");
//! schemPath = schemPath.substring(0, schemPath.length() - 1) + targetSchematicLevel + ".blueprint";
//! ```
//!
//! That works because MineColonies names a hut's blueprints `builder1.blueprint`,
//! `builder2.blueprint`, … — the character removed *is* the level digit. On a path
//! that does not follow the convention the removal eats a real character, and the
//! port reproduces that rather than being cleverer than the caller: a schematic
//! name is a file, and guessing which digit mattered would open the wrong one.
//! [`schematic_path`] refuses only the one case Java throws on.
//!
//! **Two level fields, and a removal shows both.** A deconstruction asks for 0,
//! but the schematic it tears down is the building's *current* level
//! (`WorkOrderBuilding.java:63-65`), which is why [`schematic_path`] is given the target except for a
//! removal. [`Order::hut`](super::order::Order::hut) is where that choice lives.

use crate::building::Kind;
use crate::colony::ordre::WorkType;

use super::class::OrderClass;

/// The level a request asks the builder to reach.
///
/// | class | BUILD | UPGRADE | REPAIR | REMOVE | Java |
/// | --- | ---: | ---: | ---: | ---: | --- |
/// | hut | 1 | current + 1 | current | 0 | `WorkOrderBuilding.java:49-61` |
/// | decoration | 1 | current + 1 | current | 0 | `WorkOrderDecoration.java:32-44` |
/// | field | 1 | 1 | 1 | 0 | `WorkOrderPlantationField.java:46-50` |
/// | mine level | 1 | — | — | — | `WorkOrderMiner.java:59` |
///
/// The mine's column is the only one a caller can reach: its constructor fixes
/// `WorkOrderType.BUILD` (`WorkOrderMiner.java:59`), and [`Order::mine`](super::order::Order::mine)
/// takes no type at all.
pub fn target_level(class: OrderClass, work: WorkType, current: i32) -> i32 {
    match class {
        // `int targetLevel = building.getBuildingLevel(); switch (type) { BUILD: 1;
        // UPGRADE: ++; REMOVE: 0 }` (`:49-61`) — a repair is the `default` and keeps
        // the level, which is what makes a repair cost less than an upgrade.
        OrderClass::Building | OrderClass::Decoration => match work {
            WorkType::Build => 1,
            WorkType::Upgrade => current + 1,
            WorkType::Repair => current,
            WorkType::Remove => 0,
        },
        // `int targetLevel = 1; if (type == REMOVE) targetLevel = 0;` (`:46-50`).
        // An upgrade is asked for at 1 — the field's switch has no UPGRADE arm, and
        // the port keeps that arrow as it stands.
        OrderClass::PlantationField => match work {
            WorkType::Remove => 0,
            WorkType::Build | WorkType::Upgrade | WorkType::Repair => 1,
        },
        // `super(…, 0, 1)` (`WorkOrderMiner.java:59`): current 0, target 1, whatever the
        // level was.
        OrderClass::Miner => 1,
    }
}

/// Why a request cannot be turned into an order.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the one way `create` throws
pub enum RequestRefusal {
    /// The blueprint path is empty once `".blueprint"` is gone, so there is no
    /// character left to replace with the level. Java throws
    /// `StringIndexOutOfBoundsException` out of `substring(0, -1)`
    /// (`WorkOrderBuilding.java:65`), which drops the order with the exception as
    /// its only message.
    PathTooShort { path: String },
}

impl RequestRefusal {
    /// A name a caller can switch on, in the same shape the rest of the port uses.
    pub fn name(&self) -> &'static str {
        match self {
            Self::PathTooShort { .. } => "workorder.refusal.path_too_short",
        }
    }
}

impl std::fmt::Display for RequestRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PathTooShort { path } => write!(
                f,
                "{}: {path:?} holds no level digit to replace (WorkOrderBuilding.java:64-65)",
                self.name()
            ),
        }
    }
}

impl std::error::Error for RequestRefusal {}

/// The schematic a hut order asks for, at `level` (`WorkOrderBuilding.java:64-65`).
///
/// The two steps, in Java's order: every `".blueprint"` in the path is deleted
/// (`String.replace` replaces them all), then the **last character** goes, then
/// the level and the extension are appended.
///
/// A path of exactly `".blueprint"` is refused by the second step; Java's own
/// throw is [`RequestRefusal::PathTooShort`].
pub fn schematic_path(path: &str, level: i32) -> Result<String, RequestRefusal> {
    let mut head = path.replace(".blueprint", "");
    // `substring(0, length - 1)`: one character, which on a MineColonies path is
    // the digit the level replaces.
    if head.pop().is_none() {
        return Err(RequestRefusal::PathTooShort {
            path: path.to_owned(),
        });
    }
    Ok(format!("{head}{level}.blueprint"))
}

/// The mirror a hut order is placed with (`WorkOrderBuilding.java:73`):
/// `building.getTileEntity() == null ? building.isMirrored() : building.getTileEntity().isMirrored()`.
///
/// **The placed schematic wins over the building's own flag.** A hut whose block
/// entity remembers a mirrored placement is mirrored, whatever the building record
/// says — the block entity is what the level actually holds, and the order copies
/// the world, not the intent.
pub fn mirror(building_mirrored: bool, placed_mirror: Option<bool>) -> bool {
    // `getTileEntity() == null ? isMirrored() : getTileEntity().isMirrored()`
    placed_mirror.unwrap_or(building_mirrored)
}

/// A building's translation key, `getBuildingType().getTranslationKey()`
/// (`api/colony/buildings/registry/BuildingEntry.java:124-127`):
/// `"com." + namespace + ".building." + path`.
///
/// The namespace is `minecolonies` for every kind this port knows
/// (`building/kind.rs:126-131`, `path()`), and the result is a key the mod's lang
/// file holds — `"com.minecolonies.building.builder"` is
/// `manual_en_us.json:2334`.
pub fn building_key(kind: Kind) -> String {
    format!("com.minecolonies.building.{}", kind.name())
}

/// A schematic and its placement, as the two `create` factories that take no hut
/// read them (`WorkOrderDecoration.java:22-30`,
/// `WorkOrderPlantationField.java:36-44`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Draft<'a> {
    /// `packName`, the structure pack the path lives in.
    pub pack: &'a str,
    /// `path`, the blueprint's path inside the pack.
    pub path: &'a str,
    /// Where the structure goes (`location`).
    pub at: [i32; 3],
    /// `rotation`, in quarter turns.
    pub rotation: i32,
    /// `mirror`, as the caller resolved it.
    pub mirrored: bool,
    /// The level that stands there now; 0 for a decoration that is not built yet.
    pub current_level: i32,
}

/// A hut asking for work: a [`Draft`] plus the three things
/// `WorkOrderBuilding.create` reads off the building (`:66-76`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HutRequest<'a> {
    /// The hut's kind, which names its translation key and, for a parent, the
    /// parent's (`:69`, `:130`).
    pub kind: Kind,
    /// The schematic, the place, the rotation and the mirror.
    pub draft: Draft<'a>,
    /// `building.getCustomName()` (`:120`): empty when the player named nothing.
    pub custom_name: &'a str,
    /// The hut this one stands in — a barracks tower in its barracks — when
    /// `building.hasParent()` and the parent is still in the colony
    /// (`:124-132`).
    pub parent: Option<ParentHut<'a>>,
}

/// The parent a hut order prints before the hut's own name (`:129-130`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParentHut<'a> {
    /// `parentBuilding.getBuildingType()`, whose key is the fallback name.
    pub kind: Kind,
    /// `parentBuilding.getCustomName()`, empty when the player named nothing.
    pub custom_name: &'a str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hut_asks_for_one_level_above_its_own_on_an_upgrade() {
        assert_eq!(target_level(OrderClass::Building, WorkType::Upgrade, 3), 4);
        assert_eq!(target_level(OrderClass::Building, WorkType::Upgrade, 0), 1);
    }

    #[test]
    fn a_hut_build_starts_at_one_and_a_removal_ends_at_zero() {
        assert_eq!(target_level(OrderClass::Building, WorkType::Build, 4), 1);
        assert_eq!(target_level(OrderClass::Building, WorkType::Remove, 4), 0);
    }

    #[test]
    fn a_repair_asks_for_the_level_the_hut_already_has() {
        assert_eq!(target_level(OrderClass::Building, WorkType::Repair, 3), 3);
        assert_eq!(target_level(OrderClass::Building, WorkType::Repair, 0), 0);
    }

    #[test]
    fn a_decoration_reads_the_same_table_as_a_hut() {
        for work in WorkType::ALL {
            for current in [0, 1, 4] {
                assert_eq!(
                    target_level(OrderClass::Decoration, work, current),
                    target_level(OrderClass::Building, work, current),
                    "{work:?} at level {current}"
                );
            }
        }
    }

    #[test]
    fn a_plantation_field_ignores_the_upgrade_level() {
        // `int targetLevel = 1; if (type == REMOVE) targetLevel = 0;` (:46-50).
        assert_eq!(target_level(OrderClass::PlantationField, WorkType::Upgrade, 3), 1);
        assert_eq!(target_level(OrderClass::PlantationField, WorkType::Repair, 3), 1);
        assert_eq!(target_level(OrderClass::PlantationField, WorkType::Build, 3), 1);
        assert_eq!(target_level(OrderClass::PlantationField, WorkType::Remove, 3), 0);
        assert_ne!(
            target_level(OrderClass::PlantationField, WorkType::Upgrade, 3),
            target_level(OrderClass::Building, WorkType::Upgrade, 3),
            "a field is laid out again, it is not upgraded"
        );
    }

    #[test]
    fn a_mine_level_is_always_the_first_whatever_was_asked() {
        for work in WorkType::ALL {
            assert_eq!(target_level(OrderClass::Miner, work, 5), 1);
        }
    }

    #[test]
    fn the_schematic_takes_its_level_from_the_file_name() {
        assert_eq!(
            schematic_path("minecolonies:builder1.blueprint", 2).as_deref(),
            Ok("minecolonies:builder2.blueprint")
        );
        assert_eq!(
            schematic_path("minecolonies:builder4.blueprint", 1).as_deref(),
            Ok("minecolonies:builder1.blueprint"),
            "a build from level 4 down to 1 is the level-1 schematic"
        );
    }

    #[test]
    fn a_removal_asks_for_the_schematic_of_the_level_it_tears_down() {
        // `final int targetSchematicLevel = type == REMOVE ? getBuildingLevel() : targetLevel;`
        // (`WorkOrderBuilding.java:63`) — the order asks for 0, the schematic is the
        // hut that stands there.
        let schematic_level = 3;
        assert_eq!(
            schematic_path("minecolonies:townhall3.blueprint", schematic_level).as_deref(),
            Ok("minecolonies:townhall3.blueprint"),
            "a removal of level 3 reads the level-3 blueprint"
        );
        assert_ne!(
            schematic_path("minecolonies:townhall3.blueprint", schematic_level).as_deref(),
            schematic_path("minecolonies:townhall3.blueprint", 0).as_deref(),
            "asking for the level-0 schematic would open a file that does not exist"
        );
    }

    #[test]
    fn a_path_without_a_level_digit_is_cut_the_way_java_cuts_it() {
        // Java removes one character whatever it is (:65). The port does not
        // pretend to know better: the wrong file is better than an invented name.
        assert_eq!(
            schematic_path("decorations/well.blueprint", 2).as_deref(),
            Ok("decorations/wel2.blueprint")
        );
        assert_eq!(
            schematic_path("a.blueprint.blueprint", 1).as_deref(),
            Ok("1.blueprint"),
            "every `.blueprint` is deleted (`String.replace` takes them all), then one character"
        );
    }

    #[test]
    fn an_empty_path_is_refused_rather_than_panicking() {
        let refusal = schematic_path("", 1);
        assert_eq!(
            refusal,
            Err(RequestRefusal::PathTooShort { path: String::new() })
        );
        assert_eq!(
            schematic_path(".blueprint", 1),
            Err(RequestRefusal::PathTooShort {
                path: ".blueprint".into()
            }),
            "nothing is left of `.blueprint` once it is deleted"
        );
        // A name on its own survives: it is one character short, not empty.
        assert_eq!(schematic_path("x", 1).as_deref(), Ok("1.blueprint"));
        let refusal = RequestRefusal::PathTooShort { path: "".into() };
        assert_eq!(refusal.name(), "workorder.refusal.path_too_short");
        assert!(refusal.to_string().contains("path_too_short"));
    }

    #[test]
    fn the_mirror_of_the_placed_schematic_wins_over_the_huts_field() {
        assert!(mirror(false, Some(true)), "the block entity decides");
        assert!(!mirror(true, Some(false)), "the block entity decides");
        assert!(mirror(true, None), "no block entity: the field decides");
        assert!(!mirror(false, None));
    }

    #[test]
    fn a_huts_translation_key_is_its_registry_path_under_com_minecolonies() {
        assert_eq!(building_key(Kind::Builder), "com.minecolonies.building.builder");
        assert_eq!(building_key(Kind::Plantation), "com.minecolonies.building.plantation");
        assert_eq!(building_key(Kind::TownHall), "com.minecolonies.building.townhall");
    }
}
