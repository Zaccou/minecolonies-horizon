//! The tests of the entity declaration tables.
//!
//! **The one that counts is `the_thirty_six_classes_are_the_thirty_six_types`**: it
//! closes the loop between this module and the type table the port already had, so a
//! class added to one and not the other fails here instead of in a spawn. The rest
//! pins the measurements the tables claim: the 43-file split, the twelve abstract
//! halves, the five swim speeds, the 0.6 × 1.8 box, the six-attribute row, the
//! fifteen sound slots that share one bank, and the eighteen loot tables the eighteen
//! camp types do not have.

use super::declarations::{
    self, DECLARATIONS, Declaration, FILE_COUNT, Group, Kind as DeclKind, PACKAGE, TOTAL_LINES,
    What, abstract_classes, camp_abstracts, core_classes, interfaces, of_group, raid_abstracts,
};
use super::typedecl::{
    self, ATTACK_DAMAGE_DEFAULT, BASE_ATTRIBUTES, CAMP_LOOT_TABLES, EXPERIENCE, LOOT, LOOT_TABLES,
    MONSTER_REGISTRATIONS, RAIDER_SHAPE, SOUNDS, SOUND_BANK, SOUND_FAMILIES, SOUND_SLOTS, TEMPLATES,
    sound_bank,
};
use crate::entity_mobs::constants::{
    BARBARIAN_EXP_DROP, FOLLOW_RANGE, MOB_ATTACK_DAMAGE_DEFAULT, MOB_ATTACK_DAMAGE_MAX,
    MOB_ATTACK_DAMAGE_MIN, MOVEMENT_SPEED,
};
use crate::entity_mobs::types as mtypes;

/// The parent names a row may use without one of the 43 declaring them — three
/// vanilla types and two engine-side ones. `CommandSource` is vanilla's
/// `net.minecraft.commands.CommandSource`, imported at `IBarbarianEntity.java:3` and
/// named as a parent at `:8`, and the same at `IEgyptianEntity.java:8`,
/// `IPirateEntity.java:8` and `INorsemenEntity.java:8`.
const FOREIGN_SUPERS: [&str; 5] = [
    "AbstractFastMinecoloniesEntity",
    "IThreatTableEntity",
    "Enemy",
    "CommandSource",
    "ICapabilitySerializable<CompoundTag>",
];

/// The numeric part of a fact value: `"2.3"` out of `"2.3, named PIRATE_SWIM_BONUS"`.
/// A fact may carry prose after its number; the number is what a test compares, so
/// the extraction stops at the first character that cannot be in a decimal.
fn number_text(value: &str) -> &str {
    let end = value
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(value.len());
    &value[..end]
}

// --- the package: 43 files, their split, the folders -----------------------

/// `find . -name '*.java' | wc -l` = 43, and the table says so.
#[test]
fn the_package_holds_forty_three_files() {
    assert_eq!(DECLARATIONS.len(), FILE_COUNT);
    assert_eq!(FILE_COUNT, 43);
    assert_eq!(TOTAL_LINES, 2_520);
}

/// Two rows for one file would hide a class.
#[test]
fn no_file_is_declared_twice() {
    let mut files: Vec<&str> = DECLARATIONS.iter().map(|row| row.file).collect();
    let len = files.len();
    files.sort_unstable();
    files.dedup();
    assert_eq!(files.len(), len, "a file has two rows");
}

/// The name is the file's stem, for all 43 — `RaiderType.java` declares `RaiderType`.
#[test]
fn every_name_is_the_file_stem() {
    for row in DECLARATIONS {
        let stem = row.file.rsplit('/').next().unwrap_or(row.file);
        assert_eq!(stem, format!("{}.java", row.name), "{}", row.file);
    }
}

/// A row sits in the folder its path names.
#[test]
fn every_file_is_in_its_group_folder() {
    for row in DECLARATIONS {
        assert!(row.file.starts_with(row.group.prefix()), "{}", row.file);
    }
}

/// Every declaration line is a real, positive line number.
#[test]
fn every_line_is_plausible() {
    for row in DECLARATIONS {
        assert!(row.line > 0 && row.line < 1000, "{}", row.file);
    }
}

/// The eight folders partition the 43 rows.
#[test]
fn the_groups_partition_the_table() {
    let sum: usize = Group::ALL.iter().map(|group| of_group(*group).count()).sum();
    assert_eq!(sum, DECLARATIONS.len());
}

/// 10 root files, 1 registry, 6 per family folder and **2** for the drowned.
#[test]
fn the_folder_sizes_are_the_measured_ones() {
    assert_eq!(of_group(Group::Root).count(), 10);
    assert_eq!(of_group(Group::Registry).count(), 1);
    for group in [
        Group::Amazons,
        Group::Barbarians,
        Group::Egyptians,
        Group::Pirates,
        Group::Vikings,
    ] {
        assert_eq!(of_group(group).count(), 6, "{group:?}");
    }
    assert_eq!(of_group(Group::DrownedPirate).count(), 2);
}

/// Fourteen abstract classes: the two roots and twelve family halves.
#[test]
fn fourteen_abstract_classes() {
    assert_eq!(abstract_classes().count(), 14);
    assert_eq!(
        abstract_classes().filter(|row| row.group == Group::Root).count(),
        2
    );
}

/// Twenty-seven interfaces: six root markers, four per family, the registry.
#[test]
fn twenty_seven_interfaces() {
    assert_eq!(interfaces().count(), 27);
    assert_eq!(interfaces().filter(|row| row.group == Group::Registry).count(), 1);
    assert_eq!(interfaces().filter(|row| row.group == Group::Root).count(), 6);
}

/// One enum, one utility class, and no fourth kind.
#[test]
fn one_enum_and_one_utility() {
    let of = |kind: DeclKind| DECLARATIONS.iter().filter(move |row| row.kind == kind).count();
    assert_eq!(of(DeclKind::Enum), 1);
    assert_eq!(of(DeclKind::Utility), 1);
    assert_eq!(
        declarations::by_name("RaiderType").map(|row| row.kind),
        Some(DeclKind::Enum)
    );
}

/// The four kinds partition the 43 rows.
#[test]
fn the_kinds_partition_the_table() {
    let sum = [
        DeclKind::AbstractClass,
        DeclKind::Interface,
        DeclKind::Enum,
        DeclKind::Utility,
    ]
    .iter()
    .map(|kind| DECLARATIONS.iter().filter(|row| row.kind == *kind).count())
    .sum::<usize>();
    assert_eq!(sum, DECLARATIONS.len());
}

/// `drownedpirate/` is the family that declares no marker of its own.
#[test]
fn the_drowned_pirates_declare_no_interface() {
    let rows: Vec<&Declaration> = of_group(Group::DrownedPirate).collect();
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row.kind == DeclKind::AbstractClass));
}

// --- the two halves and the concrete classes -------------------------------

/// Six camp abstracts, six raid abstracts, no overlap.
#[test]
fn the_two_halves_are_six_and_six() {
    assert_eq!(camp_abstracts().count(), 6);
    assert_eq!(raid_abstracts().count(), 6);
    let camps: Vec<&str> = camp_abstracts().map(|row| row.name).collect();
    for row in raid_abstracts() {
        assert!(!camps.contains(&row.name), "{} is on both sides", row.name);
    }
}

/// Every family abstract extends one of the two roots, never a third class.
#[test]
fn every_family_abstract_extends_a_root() {
    for row in abstract_classes().filter(|row| row.group != Group::Root) {
        let superclass = row.supers.first().copied().unwrap_or("");
        assert!(
            superclass == "AbstractEntityMinecoloniesMonster"
                || superclass == "AbstractEntityMinecoloniesRaider",
            "{} extends {superclass}",
            row.name
        );
    }
}

/// The two roots name no concrete subclass of their own.
#[test]
fn the_roots_have_no_direct_implementation() {
    for row in abstract_classes().filter(|row| row.group == Group::Root) {
        assert!(row.core_impls.is_empty(), "{} names a class", row.name);
    }
}

/// Each family abstract is the direct parent of exactly three classes.
#[test]
fn every_family_abstract_carries_three_classes() {
    for row in abstract_classes().filter(|row| row.group != Group::Root) {
        assert_eq!(row.core_impls.len(), 3, "{}: {:?}", row.name, row.core_impls);
        assert!(row.core_impls.iter().all(|class| class.starts_with("Entity")));
    }
}

/// The 36 class names are unique, plus the registry's implementation.
#[test]
fn the_core_classes_are_unique() {
    let all: Vec<&str> = DECLARATIONS
        .iter()
        .flat_map(|row| row.core_impls.iter().copied())
        .collect();
    assert_eq!(all.len(), 37, "36 entities and the AI registry");
    let mut sorted = all.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), all.len(), "a class is named twice");
}

/// **The test that counts.** The 36 classes this table names are the 36 types of
/// `entity_mobs::types::KINDS`, by class name.
#[test]
fn the_thirty_six_classes_are_the_thirty_six_types() {
    let mut from_here: Vec<&str> = core_classes()
        .into_iter()
        .filter(|class| *class != "MobAIRegistry")
        .collect();
    from_here.sort_unstable();
    let mut from_types: Vec<&str> = mtypes::KINDS.iter().map(|kind| kind.java_class).collect();
    from_types.sort_unstable();
    assert_eq!(from_types.len(), 36);
    assert_eq!(from_here, from_types, "a class and a type disagree");
}

/// The camp half of this table is the camp half of the type table.
#[test]
fn the_camp_classes_are_the_camp_types() {
    let mut here: Vec<&str> = camp_abstracts()
        .flat_map(|row| row.core_impls.iter().copied())
        .collect();
    let mut there: Vec<&str> = mtypes::KINDS
        .iter()
        .filter(|kind| kind.camp)
        .map(|kind| kind.java_class)
        .collect();
    here.sort_unstable();
    there.sort_unstable();
    assert_eq!(here, there);
    assert_eq!(mtypes::CAMP_COUNT, 18);
}

/// The raid half of this table is the raid half of the type table.
#[test]
fn the_raid_classes_are_the_raid_types() {
    let mut here: Vec<&str> = raid_abstracts()
        .flat_map(|row| row.core_impls.iter().copied())
        .collect();
    let mut there: Vec<&str> = mtypes::KINDS
        .iter()
        .filter(|kind| !kind.camp)
        .map(|kind| kind.java_class)
        .collect();
    here.sort_unstable();
    there.sort_unstable();
    assert_eq!(here, there);
    assert_eq!(mtypes::RAID_COUNT, 18);
}

/// Only a row that declares a body has implementations; the registry's is the one
/// non-entity.
#[test]
fn interfaces_name_no_entity_class() {
    for row in interfaces() {
        if row.group == Group::Registry {
            assert_eq!(row.core_impls.to_vec(), vec!["MobAIRegistry"]);
            continue;
        }
        assert!(row.core_impls.is_empty(), "{} names a class", row.name);
    }
}

// --- the family facts ------------------------------------------------------

/// The five `RaiderType` values are the five of the port's enum, in order, and the
/// twelve family abstracts only name one of them.
#[test]
fn the_raider_types_are_the_five_of_the_enum() {
    let row = declarations::by_name("RaiderType").expect("the enum is declared");
    let value = row.value(What::RaiderType).expect("the enum lists its values");
    let listed: Vec<&str> = value.split(", ").collect();
    let port: Vec<&str> = mtypes::Family::ALL
        .iter()
        .map(|family| family.java_name())
        .collect();
    assert_eq!(listed, port);
    for family_row in abstract_classes().filter(|row| row.group != Group::Root) {
        let stated = family_row
            .value(What::RaiderType)
            .unwrap_or_else(|| panic!("{} names no RaiderType", family_row.name));
        assert!(port.contains(&stated), "{} states {stated}", family_row.name);
    }
}

/// **The twelve family abstracts are the only rows that answer `getRaiderType()`** —
/// `grep -rl "public RaiderType getRaiderType"` finds exactly those twelve: no
/// interface and neither root — **and the drowned answer `PIRATE`**, the family Java
/// keeps whole by reusing the pirates' markers and the pirates' enum value
/// (`drownedpirate/AbstractDrownedEntityPirateRaider.java:108-111`,
/// `RaiderType.java:9-13`). An interface declares no member at all
/// (`pirates/IArcherPirateEntity.java:5`), so it states no family.
#[test]
fn the_drowned_answer_pirate() {
    let port: Vec<&str> = mtypes::Family::ALL
        .iter()
        .map(|family| family.java_name())
        .collect();

    let abstracts: Vec<&Declaration> = abstract_classes()
        .filter(|row| row.group != Group::Root)
        .collect();
    assert_eq!(abstracts.len(), 12, "the twelve getRaiderType() overrides");
    for row in abstracts {
        let stated = row
            .value(What::RaiderType)
            .unwrap_or_else(|| panic!("{} answers no RaiderType", row.name));
        let family = row
            .group
            .raider_type()
            .unwrap_or_else(|| panic!("{} is in no family folder", row.name));
        assert_eq!(stated, family.java_name(), "{}", row.name);
        assert!(port.contains(&stated), "{} states {stated}", row.name);
    }

    // The surprise: no sixth value, and no drowned marker of its own.
    for row in of_group(Group::DrownedPirate) {
        assert_eq!(row.value(What::RaiderType), Some("PIRATE"), "{}", row.name);
    }
    for row in of_group(Group::Pirates).filter(|row| row.kind == DeclKind::AbstractClass) {
        assert_eq!(row.value(What::RaiderType), Some("PIRATE"), "{}", row.name);
    }
    for row in interfaces() {
        assert!(
            row.value(What::RaiderType).is_none(),
            "{} declares no such method",
            row.name
        );
    }
    for row in abstract_classes().filter(|row| row.group == Group::Root) {
        assert!(row.value(What::RaiderType).is_none(), "{}", row.name);
    }
}

/// The six swim speeds, each twin pair agreeing with the port's `Stock`.
#[test]
fn the_swim_speeds_match_the_stock_table() {
    for group in Group::FAMILIES {
        let expected = group.stock().expect("a family has a stock").swim_speed().v();
        for row in of_group(group).filter(|row| row.kind == DeclKind::AbstractClass) {
            let value = row.value(What::Swim).unwrap_or_else(|| panic!("{}", row.name));
            let stated: f64 = number_text(value)
                .parse()
                .unwrap_or_else(|_| panic!("{} states {value:?}", row.name));
            assert!((stated - expected).abs() < f64::EPSILON, "{}", row.name);
        }
    }
}

/// Five swim pools, the drowned being the one that differs from its family.
#[test]
fn the_six_speeds_are_the_measured_ones() {
    let mut speeds: Vec<String> = Group::FAMILIES
        .iter()
        .map(|group| {
            let row = of_group(*group)
                .find(|row| row.kind == DeclKind::AbstractClass)
                .expect("a family has an abstract");
            let value = row.value(What::Swim).expect("a family states its swim speed");
            number_text(value).to_owned()
        })
        .collect();
    speeds.sort();
    assert_eq!(speeds, ["1.7", "1.9", "2.0", "2.3", "2.3", "3.0"]);
}

/// Three pools roll a texture; the other three state 0.
#[test]
fn the_texture_counts_are_four_four_three_and_zero() {
    let counts: Vec<&str> = Group::FAMILIES
        .iter()
        .map(|group| {
            let row = of_group(*group)
                .find(|row| row.kind == DeclKind::AbstractClass)
                .expect("a family has an abstract");
            row.value(What::Textures)
                .expect("a family states its roll")
                .split(|c: char| !c.is_ascii_digit())
                .next()
                .unwrap_or("0")
        })
        .collect();
    assert_eq!(counts, ["0", "0", "4", "0", "4", "3"]);
}

/// A camp abstract writes its numbers in the constructor, a raid one never does.
#[test]
fn only_the_camp_half_writes_stats_in_the_constructor() {
    for row in camp_abstracts() {
        let value = row.value(What::Stats).expect("a camp states its stats");
        assert!(value.contains("in the constructor"), "{}: {value:?}", row.name);
    }
    for row in raid_abstracts() {
        let value = row.value(What::Stats).expect("a raid row states its stats");
        assert!(value.starts_with("none"), "{} states {value:?}", row.name);
    }
}

/// The equipment call belongs to the base, once.
#[test]
fn the_equipment_call_belongs_to_the_base() {
    let names: Vec<&str> = DECLARATIONS
        .iter()
        .filter(|row| row.facts_of(What::Equipment).next().is_some())
        .map(|row| row.name)
        .collect();
    assert_eq!(names, ["AbstractEntityMinecoloniesMonster", "RaiderMobUtils"]);
}

/// The drowned are the only family whose ambient sound is not a `RaiderSounds` entry.
#[test]
fn the_drowned_are_the_only_ambient_outliers() {
    let mut drowned = 0;
    for group in Group::FAMILIES {
        for row in of_group(group).filter(|row| row.kind == DeclKind::AbstractClass) {
            let value = row.value(What::Ambient).unwrap_or_else(|| panic!("{}", row.name));
            if value.contains("DROWNED_AMBIENT") {
                assert_eq!(group, Group::DrownedPirate);
                drowned += 1;
            } else {
                assert!(value.contains("1 in 100"), "{}: {value}", row.name);
            }
        }
    }
    assert_eq!(drowned, 2);
}

/// Only the norsemen override the voice pitch.
#[test]
fn only_the_norsemen_state_a_pitch() {
    let rows: Vec<&Declaration> = DECLARATIONS
        .iter()
        .filter(|row| row.facts_of(What::Pitch).next().is_some())
        .collect();
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row.group == Group::Vikings));
}

/// The hostile marker is on the base and on every family marker.
#[test]
fn the_hostility_is_declared_once_per_layer() {
    let base = declarations::by_name("AbstractEntityMinecoloniesMonster").expect("declared");
    assert!(base.value(What::Hostile).is_some());
    for family in [
        "IAmazonEntity",
        "IBarbarianEntity",
        "IEgyptianEntity",
        "IPirateEntity",
        "INorsemenEntity",
    ] {
        let row = declarations::by_name(family).expect("a family marker is declared");
        assert!(row.value(What::Hostile).is_some(), "{family} is not hostile");
    }
}

/// `ICustomAttackSound` has no mob implementation — the spear is the only one.
#[test]
fn the_custom_attack_sound_is_not_a_mob_marker() {
    let row = declarations::by_name("ICustomAttackSound").expect("declared");
    assert!(row.core_impls.is_empty());
    assert!(row.note.contains("SpearEntity"));
}

/// The two chief-and-archer markers, and no third.
#[test]
fn two_chiefs_are_also_archers() {
    let mut both: Vec<&str> = DECLARATIONS
        .iter()
        .filter(|row| {
            row.supers.contains(&"IChiefMobEntity")
                && row
                    .supers
                    .iter()
                    .any(|parent| parent.starts_with("IArcher") || parent.starts_with("IPharao"))
        })
        .map(|row| row.name)
        .collect();
    both.sort_unstable();
    assert_eq!(both, ["IAmazonChief", "IPharaoEntity"]);
}

/// `IRangedMobEntity`'s two defaults, with their values.
#[test]
fn the_ranged_marker_defaults_are_one_and_true() {
    let row = declarations::by_name("IRangedMobEntity").expect("declared");
    let defaults: Vec<&str> = row.facts_of(What::Default).map(|fact| fact.value).collect();
    assert_eq!(
        defaults,
        ["getAttackDelayModifier() = 1", "penetrateFluids() = true"]
    );
}

/// The registry declares four abstracts and two defaults, in Java's shape.
#[test]
fn the_ai_registry_declares_four_methods_and_two_defaults() {
    let row = declarations::by_name("IMobAIRegistry").expect("declared");
    assert_eq!(row.facts_of(What::Abstract).count(), 4);
    assert_eq!(row.facts_of(What::Default).count(), 2);
    assert_eq!(row.core_impls.to_vec(), vec!["MobAIRegistry"]);
}

// --- the table's own hygiene ----------------------------------------------

/// Every row states something.
#[test]
fn every_row_states_at_least_one_fact() {
    for row in DECLARATIONS {
        assert!(!row.facts.is_empty(), "{} states nothing", row.file);
    }
}

/// Every abstract class states at least three facts.
#[test]
fn every_abstract_class_states_at_least_three_facts() {
    for row in abstract_classes() {
        assert!(row.facts.len() >= 3, "{}", row.file);
    }
}

/// Every fact cites a line of the row's own file.
#[test]
fn every_fact_cites_a_line_of_its_own_file() {
    for row in DECLARATIONS {
        for fact in row.facts {
            assert!(fact.source.starts_with(&format!("{}:", row.file)), "{}", row.file);
            let line = fact.source.rsplit(':').next().unwrap_or("");
            assert!(line.parse::<u32>().is_ok_and(|line| line > 0), "{}", fact.source);
        }
    }
}

/// No fact is empty.
#[test]
fn no_fact_is_empty() {
    for row in DECLARATIONS {
        for fact in row.facts {
            assert!(!fact.value.trim().is_empty(), "{}: {:?}", row.file, fact.what);
        }
    }
}

/// Every question the table asks is asked at least once.
#[test]
fn every_what_is_used() {
    for what in What::ALL {
        assert!(
            DECLARATIONS
                .iter()
                .any(|row| row.facts_of(what).next().is_some()),
            "no row answers {what:?}"
        );
    }
}

/// A parent is one of the 43 rows or one of the four foreign names.
#[test]
fn every_parent_is_declared_here_or_foreign() {
    let declared: Vec<&str> = DECLARATIONS.iter().map(|row| row.name).collect();
    for row in DECLARATIONS {
        for parent in row.supers {
            assert!(
                declared.contains(parent) || FOREIGN_SUPERS.contains(parent),
                "{} extends {parent}",
                row.name
            );
        }
    }
}

/// `by_file`, `by_name` and `path` answer for every row; a miss is `None`.
#[test]
fn the_lookups_answer_for_all_forty_three() {
    for row in DECLARATIONS {
        assert_eq!(
            declarations::by_file(row.file).map(|found| found.name),
            Some(row.name)
        );
        assert_eq!(
            declarations::by_name(row.name).map(|found| found.file),
            Some(row.file)
        );
        assert!(row.path().starts_with(PACKAGE) && row.path().ends_with(".java"));
    }
    assert!(declarations::by_file("NoSuch.java").is_none());
    assert!(declarations::by_name("NoSuchClass").is_none());
}

/// A family's `Group` names the port's `Family` and `Stock` the same way Java does.
#[test]
fn the_groups_name_the_port_families() {
    for group in Group::FAMILIES {
        let family = group.raider_type().expect("a family has a RaiderType");
        let stock = group.stock().expect("a family has a stock");
        assert_eq!(stock.raider_type(), family);
    }
    assert!(Group::Root.raider_type().is_none());
    assert!(Group::Registry.stock().is_none());
}

// --- the types: category, box, attributes ---------------------------------

/// 36 registered types, one shape, and the count is the `build(...)` count.
#[test]
fn the_thirty_six_types_share_one_shape() {
    assert_eq!(mtypes::KINDS.len(), 36);
    assert_eq!(MONSTER_REGISTRATIONS.v(), 36);
    assert_eq!(RAIDER_SHAPE.category, "MONSTER");
}

/// The box is the citizen's 0.6 × 1.8, not the taller box of the `minecraft:zombie`
/// the port's `entity_type` files copy — the gap `MANQUANT.md` M-1 records.
#[test]
fn the_box_is_the_citizen_box_not_the_zombies() {
    assert!((RAIDER_SHAPE.width.v() - 0.6).abs() < f64::EPSILON);
    assert!((RAIDER_SHAPE.height.v() - 1.8).abs() < f64::EPSILON);
    assert!(RAIDER_SHAPE.width.v() < RAIDER_SHAPE.height.v());
}

/// Tracking and update interval, the two numbers an entity tracker reads.
#[test]
fn the_tracking_and_update_interval_are_declared() {
    assert_eq!(RAIDER_SHAPE.tracking_range.v(), 256);
    assert_eq!(RAIDER_SHAPE.update_frequency.v(), 2);
}

/// The three templates the port copies, each one the type table names.
#[test]
fn the_templates_are_the_three_of_the_type_table() {
    assert_eq!(TEMPLATES.len(), 3);
    for template in TEMPLATES {
        assert!(mtypes::KINDS.iter().any(|kind| kind.template == template));
    }
}

/// Six attributes, each namespaced and sourced.
#[test]
fn the_attribute_row_has_six_rows() {
    assert_eq!(BASE_ATTRIBUTES.len(), 6);
    for row in BASE_ATTRIBUTES {
        assert!(row.source.contains(".java:"));
        assert!(row.id.contains(':'), "{}", row.id);
    }
}

/// `follow_range` is `FOLLOW_RANGE * 2` = 70, and `movement_speed` is written 0.25.
#[test]
fn the_follow_range_is_doubled_and_the_speed_is_written() {
    let find = |id: &str| {
        BASE_ATTRIBUTES
            .iter()
            .find(|row| row.id == id)
            .unwrap_or_else(|| panic!("{id} is missing"))
    };
    assert_eq!(find("minecraft:follow_range").base.map(|b| b.v()), Some(70.0));
    assert!((FOLLOW_RANGE.v() * 2.0 - 70.0).abs() < f64::EPSILON);
    assert_eq!(
        find("minecraft:movement_speed").base.map(|b| b.v()),
        Some(MOVEMENT_SPEED.v())
    );
}

/// `max_health` and `armor` are added **without** a value.
#[test]
fn health_and_armor_keep_the_vanilla_default() {
    for id in ["minecraft:max_health", "minecraft:armor"] {
        let row = BASE_ATTRIBUTES
            .iter()
            .find(|row| row.id == id)
            .unwrap_or_else(|| panic!("{id} is missing"));
        assert!(row.base.is_none(), "{id} pins a base");
    }
}

/// The mod's attribute carries its bounds, and they are the port's constants.
#[test]
fn the_mod_attribute_carries_its_bounds() {
    let row = BASE_ATTRIBUTES
        .iter()
        .find(|row| row.id == "minecolonies:mc_mob_damage")
        .expect("the row has the mod attribute");
    assert_eq!(row.base.map(|b| b.v()), Some(MOB_ATTACK_DAMAGE_DEFAULT.v()));
    assert_eq!(row.min.map(|b| b.v()), Some(MOB_ATTACK_DAMAGE_MIN.v()));
    assert_eq!(row.max.map(|b| b.v()), Some(MOB_ATTACK_DAMAGE_MAX.v()));
    assert_eq!(row.source, "api/entity/mobs/RaiderMobUtils.java:45");
}

/// The `attack_damage` row is the no-op Java wrote, kept as written.
#[test]
fn the_attack_damage_row_is_the_vanilla_default() {
    let row = BASE_ATTRIBUTES
        .iter()
        .find(|row| row.id == "minecraft:attack_damage")
        .expect("the row has an attack damage");
    assert_eq!(row.base.map(|b| b.v()), Some(ATTACK_DAMAGE_DEFAULT.v()));
    assert!((ATTACK_DAMAGE_DEFAULT.v() - 2.0).abs() < f64::EPSILON);
}

// --- the sounds: fifteen slots, one bank ----------------------------------

/// Five families × three moments.
#[test]
fn fifteen_sound_slots_and_no_more() {
    assert_eq!(SOUNDS.len(), 15);
    assert_eq!(SOUND_FAMILIES.len() * SOUND_SLOTS.len(), 15);
}

/// The event ids are unique and namespaced.
#[test]
fn the_sound_events_are_unique_and_namespaced() {
    let mut events: Vec<&str> = SOUNDS.iter().map(|slot| slot.event).collect();
    let len = events.len();
    events.sort_unstable();
    events.dedup();
    assert_eq!(events.len(), len, "an event is declared twice");
    for slot in SOUNDS {
        assert!(slot.event.starts_with("minecolonies:mob."), "{}", slot.event);
        assert!(slot.source.contains(".java:"));
    }
}

/// The sound families are the five of `RaiderType`, in order.
#[test]
fn the_sound_families_are_the_raider_types() {
    let port: Vec<&str> = mtypes::Family::ALL
        .iter()
        .map(|family| family.java_name())
        .collect();
    assert_eq!(SOUND_FAMILIES.to_vec(), port);
}

/// **All fifteen slots play the barbarian's six samples**: `sounds.json` binds
/// `mob.amazon.say`, `mob.egyptian.hurt` and the rest to
/// `minecolonies:mob/barbarian/*`. A port that ships a pirate voice invents content.
#[test]
fn the_five_families_share_the_barbarian_bank() {
    for slot in SOUNDS {
        let bank = sound_bank(slot.slot);
        assert!(!bank.is_empty(), "{} has no bank", slot.event);
        for sample in bank {
            assert!(
                SOUND_BANK.contains(sample),
                "{} plays {sample}, not in the bank",
                slot.event
            );
        }
    }
}

/// The three banks are one, four and one sample.
#[test]
fn the_banks_are_one_four_and_one_sample() {
    assert_eq!(sound_bank("say").len(), 1);
    assert_eq!(sound_bank("hurt").len(), 4);
    assert_eq!(sound_bank("death").len(), 1);
    assert_eq!(SOUND_BANK.len(), 6);
    assert!(sound_bank("shout").is_empty());
}

// --- the loot: eighteen tables, none for the camp half --------------------

/// Eighteen tables, one per raid type, in the provider's order.
#[test]
fn eighteen_loot_tables_for_the_eighteen_raid_types() {
    assert_eq!(LOOT.len(), LOOT_TABLES);
    assert_eq!(LOOT_TABLES, 18);
    let mut here: Vec<&str> = LOOT.iter().map(|table| table.path).collect();
    let mut raid: Vec<&str> = mtypes::KINDS
        .iter()
        .filter(|kind| !kind.camp)
        .map(|kind| kind.path)
        .collect();
    here.sort_unstable();
    raid.sort_unstable();
    assert_eq!(here, raid);
}

/// The camp half has no table, and the count says so.
#[test]
fn no_camp_type_has_a_loot_table() {
    assert_eq!(CAMP_LOOT_TABLES, 0);
    for kind in mtypes::KINDS.iter().filter(|kind| kind.camp) {
        assert!(typedecl::loot_for(kind.path).is_none(), "{}", kind.path);
    }
}

/// Every table can roll the ancient tome — the one drop all 18 share.
#[test]
fn every_table_can_drop_the_ancient_tome() {
    for table in LOOT {
        assert!(
            table
                .entries
                .iter()
                .any(|entry| entry.item == "minecolonies:ancienttome"),
            "{} has no tome",
            table.path
        );
    }
}

/// `rolls = 1` everywhere but the norsemen chief, which asks for two draws.
#[test]
fn the_norsemen_chief_draws_twice() {
    let two: Vec<&str> = LOOT
        .iter()
        .filter(|table| table.rolls == 2)
        .map(|table| table.path)
        .collect();
    assert_eq!(two, ["norsemenchief"]);
    assert!(LOOT.iter().filter(|table| table.rolls == 2).count() == 1);
}

/// A weight of zero would be an entry that can never be picked.
#[test]
fn every_weight_is_at_least_one() {
    for table in LOOT {
        for entry in table.entries {
            assert!(entry.weight >= 1, "{}", table.path);
        }
    }
}

/// A table is at least a "nothing" roll and one item, with a positive total.
#[test]
fn every_table_has_a_positive_total() {
    for table in LOOT {
        assert!(table.entries.len() >= 2, "{}", table.path);
        assert!(table.total_weight() > 0, "{}", table.path);
        assert!(
            table.entries.iter().any(|entry| entry.item == "minecraft:empty"),
            "{} can never roll nothing",
            table.path
        );
    }
}

/// The table ids are `minecolonies:entities/<path>`.
#[test]
fn the_table_ids_use_the_entities_prefix() {
    for table in LOOT {
        assert_eq!(table.id(), format!("minecolonies:entities/{}", table.path));
        assert!(table.file().ends_with(&format!("{}.json", table.path)));
        assert!(table.file().contains("loot_tables/entities"));
    }
}

/// The amazon's readable shares: nothing 80 %, bow 15 %, tome 5 %.
#[test]
fn the_amazon_shares_are_eighty_fifteen_and_five() {
    let table = typedecl::loot_for("amazon").expect("the amazon has a table");
    assert_eq!(table.per_mille("minecraft:empty"), Some(800));
    assert_eq!(table.per_mille("minecraft:bow"), Some(150));
    assert_eq!(table.per_mille("minecolonies:ancienttome"), Some(50));
    assert_eq!(table.per_mille("minecraft:diamond"), None);
}

/// The two pirate captains share one pool of eleven entries: nothing, eight armour
/// pieces, a scimitar and a tome. **The comparison is on the entries**, not on the
/// table: `chiefpirate` and `drownedchiefpirate` differ by their path and by the
/// `registerLoot(...)` line that writes them
/// (`DefaultEntityLootProvider.java:108` against `:151`) and by nothing else.
#[test]
fn the_pirate_captains_have_the_same_eleven_entry_pool() {
    let chief = typedecl::loot_for("chiefpirate").expect("declared");
    let drowned = typedecl::loot_for("drownedchiefpirate").expect("declared");
    assert_eq!(chief.entries.len(), 11);
    assert_eq!(chief.entries, drowned.entries, "the two pools differ");
    assert_ne!(chief.path, drowned.path);
    assert_ne!(chief.source, drowned.source);
    let armour = chief
        .entries
        .iter()
        .filter(|entry| entry.item.starts_with("minecolonies:pirate_"))
        .count();
    assert_eq!(armour, 8);
}

/// The pharaoh's arrows are the two counted entries, with their two ranges.
#[test]
fn the_pharaoh_arrows_are_counted_with_looting() {
    let table = typedecl::loot_for("pharao").expect("declared");
    let counted: Vec<&typedecl::LootEntry> = table
        .entries
        .iter()
        .filter(|entry| entry.count.is_some())
        .collect();
    assert_eq!(counted.len(), 2);
    for entry in counted {
        assert_eq!(entry.count, Some((1, 16)));
        assert_eq!(entry.looting, Some((1, 32)));
    }
}

/// Quality is on the chief drops, and the leather's is the highest.
#[test]
fn quality_is_on_the_chief_drops() {
    let mut with_quality = 0;
    let mut highest = 0;
    let mut tables = 0;
    for table in LOOT {
        let before = with_quality;
        for entry in table.entries.iter().filter(|entry| entry.quality > 0) {
            with_quality += 1;
            highest = highest.max(entry.quality);
        }
        if with_quality > before {
            tables += 1;
        }
    }
    // chiefbarbarian 1, chiefpirate 9, drownedchiefpirate 9, norsemenchief 2, pharao 1.
    assert_eq!(with_quality, 22);
    assert_eq!(tables, 5);
    assert_eq!(highest, 5);
}

/// A raid raider gives 5 experience, from the constructor both halves share.
#[test]
fn a_raider_gives_five_experience() {
    assert_eq!(EXPERIENCE.v(), 5);
    assert_eq!(EXPERIENCE.v(), BARBARIAN_EXP_DROP.v());
    assert_eq!(typedecl::EXPERIENCE_SOURCES.len(), 2);
    for source in typedecl::EXPERIENCE_SOURCES {
        assert!(source.starts_with("api/entity/mobs/"));
    }
}
