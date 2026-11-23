//! `SchematicTagConstants`: the marker vocabulary a blueprint is read with.
//!
//! Java reference: `api/util/constant/SchematicTagConstants.java` (100 lines). A
//! Structurize blueprint marks blocks with a *sign tag* — a literal text on a sign —
//! and the placement code reads those tags to learn where a citizen sits, where a
//! guard's gate is, which block a miner climbs, and which field a plantation works.
//!
//! # Twenty tags here, twenty-six next door, and why
//!
//! The file declares **38** strings: 20 general/marker ones (`:11-50`) and
//! `getPlantationTags()` (`:82-99`), which is 13 field names and 13 crop names —
//! 26 more. The plantation half is **already ported** as
//! [`crate::ai_work_09::plantation_specific::TAGS`] (its file says
//! `SchematicTagConstants.getPlantationTags()` `:82-99` and lists them in Java's
//! order), so this file takes the twenty and **names** the twenty-six rather than
//! copying them:
//!
//! ```text
//! pub const PLANTATION: [&str; 26] = crate::ai_work_09::plantation_specific::TAGS;
//! ```
//!
//! One table, two readers, and a test that the reference still has 26 entries.
//!
//! # `"archer"` means two different things
//!
//! `TAG_ARCHER` (`SchematicTagConstants.java:26`) marks a gate a guard's archer may stand behind;
//! `ARCHER_RAIDER` (`SchematicTagConstants.java:38`) marks the block a raider archer spawns on. Same string,
//! two meanings, chosen by the *place* the sign is in — which is why the sets below
//! are separate and why [`is_known`] cannot tell a caller which one a bare
//! `"archer"` is. A reader that needs the answer has to know what it is reading: a
//! gate, or a raider spawn.
//!
//! # What is not here
//!
//! The tags are text, and the typeahead a player sees is the sign's own text. The
//! port has no `BlockPos`, no sign and no `Level`, so this file is a table and four
//! predicates — no reading, no writing, no `getPlantationTags()` that builds an
//! array on every call.

// ---------------------------------------------------------------- general ----

/// A block a citizen may sit on, `TAG_SITTING` (`SchematicTagConstants.java:11`).
pub const SIT: &str = "sit";

/// A block that is a workstation, `TAG_WORK` (`SchematicTagConstants.java:12`).
pub const WORK: &str = "work";

/// The inside half of a seat, `TAG_SIT_IN` (`SchematicTagConstants.java:13`).
pub const SIT_IN: &str = "sit_in";

/// The outside half of a seat, `TAG_SIT_OUT` (`SchematicTagConstants.java:14`).
pub const SIT_OUT: &str = "sit_out";

/// A block a citizen stands on inside, `TAG_STAND_IN` (`SchematicTagConstants.java:15`).
pub const STAND_IN: &str = "stand_in";

/// A block a citizen stands on outside, `TAG_STAND_OUT` (`SchematicTagConstants.java:16`).
pub const STAND_OUT: &str = "stand_out";

/// The block a building's sign goes on, `BUILDING_SIGN` (`SchematicTagConstants.java:17`).
pub const BUILDING_SIGN: &str = "building_sign";

/// The layer a structure is placed from, `TAG_GROUNDLEVEL` (`SchematicTagConstants.java:18`).
pub const GROUND_LEVEL: &str = "groundlevel";

/// A horizontal frame block, `TAG_H_FRAME` (`SchematicTagConstants.java:19`).
pub const H_FRAME: &str = "hframe";

/// A vertical frame block, `TAG_V_FRAME` (`SchematicTagConstants.java:20`).
pub const V_FRAME: &str = "vframe";

// ------------------------------------------------------------------- gate ----

/// A gate post a knight may use, `TAG_KNIGHT` (`SchematicTagConstants.java:25`).
pub const KNIGHT: &str = "knight";

/// A gate post an archer may use, `TAG_ARCHER` (`SchematicTagConstants.java:26`) — **not** the raider tag
/// below, which is spelled the same.
pub const ARCHER: &str = "archer";

/// A gate block, `TAG_GATE` (`SchematicTagConstants.java:27`).
pub const GATE: &str = "gate";

// --------------------------------------------------------------- military ----

/// A point a guard patrols through, `TAG_PATROL_POINT` (`SchematicTagConstants.java:32`).
pub const PATROL_POINT: &str = "patrol_point";

// ----------------------------------------------------------------- raider ----

/// Where a melee raider spawns, `NORMAL_RAIDER` (`SchematicTagConstants.java:37`).
pub const NORMAL_RAIDER: &str = "normal";

/// Where a raider archer spawns, `ARCHER_RAIDER` (`SchematicTagConstants.java:38`).
pub const ARCHER_RAIDER: &str = "archer";

/// Where a raid boss spawns, `BOSS_RAIDER` (`SchematicTagConstants.java:39`).
pub const BOSS_RAIDER: &str = "boss";

// ------------------------------------------------------------------ miner ----

/// The block a miner's shaft climbs on, `TAG_COBBLE` (`SchematicTagConstants.java:44`).
pub const COBBLE: &str = "cobble";

/// The block a miner's ladder stands on, `TAG_LADDER` (`SchematicTagConstants.java:45`).
pub const LADDER: &str = "ladder";

// ---------------------------------------------------------------- leisure ----

/// A leisure block a citizen uses on a break, `TAG_LEISURE` (`SchematicTagConstants.java:50`).
pub const LEISURE: &str = "leisure";

// -------------------------------------------------------------- the sets ----

/// The ten general markers (`SchematicTagConstants.java:11-20`), in declaration order.
pub const GENERAL: [&str; 10] = [
    SIT,
    WORK,
    SIT_IN,
    SIT_OUT,
    STAND_IN,
    STAND_OUT,
    BUILDING_SIGN,
    GROUND_LEVEL,
    H_FRAME,
    V_FRAME,
];

/// The three gate tags (`SchematicTagConstants.java:25-27`).
pub const GATES: [&str; 3] = [KNIGHT, ARCHER, GATE];

/// The three raider spawn tags (`SchematicTagConstants.java:37-39`).
pub const RAIDER_SPAWNS: [&str; 3] = [NORMAL_RAIDER, ARCHER_RAIDER, BOSS_RAIDER];

/// The two miner tags (`SchematicTagConstants.java:44-45`).
pub const MINER: [&str; 2] = [COBBLE, LADDER];

/// The twenty-six plantation tags, **referenced** and not copied:
/// `getPlantationTags()` (`SchematicTagConstants.java:82-99`) as ported in
/// [`crate::ai_work_09::plantation_specific::TAGS`].
pub const PLANTATION: [&str; 26] = crate::ai_work_09::plantation_specific::TAGS;

/// Whether `tag` is one of the twenty-six plantation field/crop tags — the question
/// `getPlantationTags()` exists to answer (`:82-99`).
pub fn is_plantation(tag: &str) -> bool {
    PLANTATION.contains(&tag)
}

/// Whether `tag` is one of the three raider spawn tags (`:37-39`).
pub fn is_raider_spawn(tag: &str) -> bool {
    RAIDER_SPAWNS.contains(&tag)
}

/// Whether `tag` is one of the three gate tags (`:25-27`).
pub fn is_gate(tag: &str) -> bool {
    GATES.contains(&tag)
}

/// Whether `tag` is one of the twenty this file declares — the general ten, the
/// three gates, the patrol point, the three raider spawns, the two miner tags and
/// `leisure`.
///
/// **This is the port's composition and not a Java method.** Java never asks the
/// question: each reader picks its own constant. The port needs it because a
/// blueprint reader that meets a sign has to decide whether the text is a marker it
/// understands before it stores it, and re-listing twenty strings at that call site
/// is how the two tables would drift apart.
///
/// The plantation tags are **not** included, deliberately: they are a separate
/// vocabulary with its own predicate, [`is_plantation`], and a field tag is never a
/// general marker.
pub fn is_known(tag: &str) -> bool {
    GENERAL.contains(&tag)
        || GATES.contains(&tag)
        || RAIDER_SPAWNS.contains(&tag)
        || MINER.contains(&tag)
        || tag == PATROL_POINT
        || tag == LEISURE
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The twenty strings, each against the Java line that declares it.
    #[test]
    fn the_twenty_strings_are_the_ones_the_java_lines_declare() {
        assert_eq!(SIT, "sit"); // :11
        assert_eq!(WORK, "work"); // :12
        assert_eq!(SIT_IN, "sit_in"); // :13
        assert_eq!(SIT_OUT, "sit_out"); // :14
        assert_eq!(STAND_IN, "stand_in"); // :15
        assert_eq!(STAND_OUT, "stand_out"); // :16
        assert_eq!(BUILDING_SIGN, "building_sign"); // :17
        assert_eq!(GROUND_LEVEL, "groundlevel"); // :18
        assert_eq!(H_FRAME, "hframe"); // :19
        assert_eq!(V_FRAME, "vframe"); // :20
        assert_eq!(KNIGHT, "knight"); // :25
        assert_eq!(ARCHER, "archer"); // :26
        assert_eq!(GATE, "gate"); // :27
        assert_eq!(PATROL_POINT, "patrol_point"); // :32
        assert_eq!(NORMAL_RAIDER, "normal"); // :37
        assert_eq!(ARCHER_RAIDER, "archer"); // :38
        assert_eq!(BOSS_RAIDER, "boss"); // :39
        assert_eq!(COBBLE, "cobble"); // :44
        assert_eq!(LADDER, "ladder"); // :45
        assert_eq!(LEISURE, "leisure"); // :50
    }

    /// No tag carries a capital or a space: they are read back off a sign's text,
    /// which the mod compares with `equals`.
    #[test]
    fn every_tag_is_lower_case_ascii() {
        for tag in GENERAL
            .iter()
            .chain(GATES.iter())
            .chain(RAIDER_SPAWNS.iter())
            .chain(MINER.iter())
            .chain([PATROL_POINT, LEISURE].iter())
        {
            assert!(
                tag.chars().all(|c| c.is_ascii_lowercase() || c == '_'),
                "{tag:?} is not a lower-case sign tag"
            );
        }
    }

    /// `"archer"` is both a gate tag and a raider tag, and both predicates say so —
    /// the ambiguity is Java's and it is kept (`:26`, `:38`).
    #[test]
    fn archer_belongs_to_two_vocabularies() {
        assert_eq!(ARCHER, ARCHER_RAIDER);
        assert!(is_gate("archer"));
        assert!(is_raider_spawn("archer"));
        assert!(is_known("archer"));
        // The other two gate tags are not raider tags, and vice versa.
        assert!(!is_raider_spawn("knight"));
        assert!(!is_raider_spawn("gate"));
        assert!(!is_gate("normal"));
        assert!(!is_gate("boss"));
    }

    /// The plantation table is the one from `ai_work_09`, and it has 26 entries in
    /// `getPlantationTags()`'s order (`:82-99`).
    #[test]
    fn the_plantation_table_is_the_one_already_ported() {
        assert_eq!(PLANTATION.len(), 26);
        assert_eq!(PLANTATION, crate::ai_work_09::plantation_specific::TAGS);
        assert_eq!(PLANTATION[0], "sugar_field");
        assert_eq!(PLANTATION[1], "sugar");
        assert_eq!(PLANTATION[25], "warpedp_ground");
        assert!(is_plantation("sugar_field"));
        assert!(is_plantation("seapickle"));
        assert!(!is_plantation("sit"));
        // The two vocabularies do not overlap.
        for tag in PLANTATION {
            assert!(!is_known(tag), "{tag:?} is both a plantation tag and a marker");
        }
    }

    /// `is_known` covers the twenty and refuses a near miss.
    #[test]
    fn is_known_covers_the_twenty_and_nothing_else() {
        for tag in GENERAL
            .iter()
            .chain(GATES.iter())
            .chain(RAIDER_SPAWNS.iter())
            .chain(MINER.iter())
            .chain([PATROL_POINT, LEISURE].iter())
        {
            assert!(is_known(tag), "{tag:?} should be known");
        }
        assert!(!is_known(""));
        assert!(!is_known("Sit"));
        assert!(!is_known("sit "));
        assert!(!is_known("sitting"));
        assert!(!is_known("patrol"));
        assert!(!is_known("minecolonies:sit"));
    }

    /// The three sets are the sizes the Java groups have: ten general, three gate,
    /// three raider, two miner.
    #[test]
    fn the_sets_have_the_sizes_the_java_groups_have() {
        assert_eq!(GENERAL.len(), 10);
        assert_eq!(GATES.len(), 3);
        assert_eq!(RAIDER_SPAWNS.len(), 3);
        assert_eq!(MINER.len(), 2);
        // …which is twenty when the patrol point and leisure are added.
        assert_eq!(
            GENERAL.len() + GATES.len() + RAIDER_SPAWNS.len() + MINER.len() + 2,
            20
        );
    }
}
