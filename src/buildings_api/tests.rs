//! The surface, held to the source.
//!
//! Every test names the Java line or the invariant it pins. **No test asserts a
//! number this module invented**: where a count comes from `crate::colony_buildings`
//! or `crate::jobs`, the test says so and the number is that module's, so a change
//! there fails here for a reason.

use super::*;
use crate::building::{Building, Kind, Site, Stage};
use crate::buildings_core::Guard;
use crate::colony::{OrderState, WorkOrder, WorkType};
use crate::colony_buildings::{Hut, ModuleKey};
use crate::jobs::{self, Job};

/// A hut at `level`, built, at `[10, 64, 10]` in a 3×3×3 box.
fn surface_of(kind: Kind, level: i32) -> Surface<'static> {
    let building: &'static Building = Box::leak(Box::new(built(kind, level)));
    Surface::new(
        building,
        Site::alone(building.at(), [3, 3, 3]),
        Schematic::new("medieval", "hut1", false, Rotation::None),
        Locations::new(),
    )
}

fn built(kind: Kind, level: i32) -> Building {
    let mut building = Building::new(kind, [10, 64, 10]);
    building.complete(level).expect("a level in 1..=5");
    building
}

/// The `Hut` over a leaked record, for the free functions of `workers`.
fn hut_of(kind: Kind, level: i32) -> &'static Hut<'static> {
    let building: &'static Building = Box::leak(Box::new(built(kind, level)));
    Box::leak(Box::new(Hut::new(building)))
}

fn order(at: [i32; 3], state: OrderState, target: i32) -> WorkOrder {
    let mut order = WorkOrder::new(1, "minecolonies:builder", at, WorkType::Upgrade, target);
    order.state = state;
    order
}

// ---- the table ------------------------------------------------------------

/// `wc -l` on `api/colony/buildings/*.java` answers 1 457 over 12 files, and the
/// brief's "12 fichiers, 1 457 lignes" is that measurement.
#[test]
fn the_twelve_files_weigh_1457_lines() {
    assert_eq!(CLASSES.len(), 12);
    let total: usize = CLASSES.iter().map(|entry| entry.lines).sum();
    assert_eq!(total, CLASS_LINES);
    assert_eq!(total, 1_457);
}

/// A row whose `ported_as` is empty would be a file this module claims to answer and
/// does not.
#[test]
fn every_row_names_where_it_was_answered() {
    for entry in CLASSES {
        assert!(!entry.ported_as.is_empty(), "{}", entry.java);
        assert!(
            entry.java.starts_with("api/colony/buildings/"),
            "{}",
            entry.java
        );
        assert!(entry.lines > 0, "{}", entry.java);
    }
}

// ---- the identity ---------------------------------------------------------

/// `AbstractBuilding.java:241-248`: an empty custom name answers the type's
/// translation key, and the key is `com.minecolonies.building.<path>`
/// (`BuildingEntry.java:124-127`).
#[test]
fn an_unnamed_hut_shows_its_types_key() {
    assert_eq!(
        identity::display_name("", Kind::Builder),
        "com.minecolonies.building.builder"
    );
    assert_eq!(
        identity::display_name("", Kind::TownHall),
        "com.minecolonies.building.townhall"
    );
}

/// The same branch, the other way: a name the player gave wins over the key.
#[test]
fn a_named_hut_shows_the_name() {
    assert_eq!(identity::display_name("Atelier", Kind::Builder), "Atelier");
}

/// `getPosition` is the identity (`RegisteredStructureManager.java:566`), the path
/// is what the `type` key holds, and a hut nobody named is not named.
#[test]
fn the_identity_carries_the_path_the_place_and_no_colony() {
    let building = built(Kind::Builder, 2);
    let identity = Identity::of(&building, None);
    assert_eq!(identity.key, "minecolonies:builder");
    assert_eq!(identity.at, [10, 64, 10]);
    assert_eq!(identity.colony, None);
    assert!(!identity.is_named());
    assert_eq!(identity.kind(), Some(Kind::Builder));
    assert_eq!(identity.prestige, 0, "carried, never computed");
}

/// A path from a mod this port does not know does not become a kind: Java answers
/// `null` from the registry and builds a placeholder
/// (`BuildingDataManager.java:38-44`).
#[test]
fn a_path_from_another_mod_names_no_kind() {
    let identity = Identity {
        key: "othermod:tower".to_owned(),
        display: "x".to_owned(),
        custom: String::new(),
        at: [0, 0, 0],
        prestige: 0,
        colony: None,
    };
    assert_eq!(identity.kind(), None);
}

// ---- the rotation ---------------------------------------------------------

/// `(4 + worldRotation - structureRotation) % 4` (`BuildingUtils.java:148`), read as
/// four quarter turns.
#[test]
fn the_four_quarter_turns_and_their_degrees() {
    let degrees: Vec<i32> = Rotation::ALL
        .iter()
        .copied()
        .map(Rotation::degrees)
        .collect();
    assert_eq!(degrees, vec![0, 90, 180, 270]);
    for (index, rotation) in Rotation::ALL.iter().copied().enumerate() {
        assert_eq!(Rotation::of(index as i32), Ok(rotation));
        assert_eq!(rotation.quarter_turns() as usize, index);
    }
}

/// The five `return -1` of `getRotationFromBlueprint` (`BuildingUtils.java:124-152`):
/// a number that means "I could not read it" must never be read as "north".
#[test]
fn minus_one_is_unknown_and_not_north() {
    assert_eq!(Rotation::of(-1), Err(Refusal::RotationUnknown { value: -1 }));
    assert_ne!(Rotation::of(-1).map(Rotation::degrees), Ok(0));
    assert_eq!(
        Refusal::RotationUnknown { value: -1 }.name(),
        "building.api.refusal.rotation_unknown"
    );
}

/// A fifth turn is a blueprint that lied, and it is refused by name too.
#[test]
fn a_fifth_turn_is_refused_too() {
    assert_eq!(Rotation::of(4), Err(Refusal::RotationUnknown { value: 4 }));
    assert_eq!(Rotation::of(255), Err(Refusal::RotationUnknown { value: 255 }));
}

/// `rotation_of` is the one conversion, so a caller never holds the raw number.
#[test]
fn the_saved_number_becomes_a_rotation_or_a_refusal() {
    assert_eq!(surface::rotation_of(3), Ok(Rotation::CounterClockwise));
    assert_eq!(
        surface::rotation_of(-1),
        Err(Refusal::RotationUnknown { value: -1 })
    );
}

// ---- the schematic --------------------------------------------------------

/// `getSchematicName` is the kind's name for every kind: the initialiser passes the
/// registry path (`ModBuildingsInitializer.java:247`, `:521`, `:631`) and both
/// overrides restate it (`DefaultBuildingInstance.java:44-47`,
/// `BuildingMysticalSite.java:34-37`).
#[test]
fn the_schematic_name_is_the_kinds_name_for_all_54() {
    for kind in Kind::ALL {
        assert_eq!(Schematic::schematic_name(*kind), kind.name());
    }
}

/// `getMaxBuildingLevel` is the kind's own ceiling, not the global 5: a tavern stops
/// at 3, a postbox and a quarry at 1, a stash at 0
/// (`crate::colony_buildings::catalog`).
#[test]
fn a_tavern_stops_at_three_and_a_stash_at_zero() {
    assert_eq!(Schematic::max_level(Kind::Builder), 5);
    assert_eq!(Schematic::max_level(Kind::Tavern), 3);
    assert_eq!(Schematic::max_level(Kind::Postbox), 1);
    assert_eq!(Schematic::max_level(Kind::SimpleQuarry), 1);
    assert_eq!(Schematic::max_level(Kind::Stash), 0);
}

/// The port-side path split, which is honest about being port-side: it is here
/// because the one place Java rewrites a numbered path is the rotation fallback
/// (`BuildingUtils.java:139-142`).
#[test]
fn the_base_path_strips_the_level_suffix() {
    let schematic = |path: &str| Schematic::new("medieval", path, false, Rotation::None);
    assert_eq!(schematic("builder3").base_path(), Some("builder"));
    assert_eq!(schematic("builder").base_path(), None);
    assert_eq!(schematic("").base_path(), None);
    assert_eq!(schematic("1").base_path(), None);
}

/// `isDeconstructed` is the stage and not the built flag:
/// `AbstractSchematicProvider.java:142-145` sets one and leaves the other.
#[test]
fn a_deconstructed_hut_is_recognised_from_the_stage() {
    let mut building = built(Kind::Builder, 3);
    assert!(!Schematic::is_deconstructed(&building));
    building.deconstruct();
    assert!(Schematic::is_deconstructed(&building));
    assert_eq!(building.stage(), Stage::Deconstructed);
    assert!(building.can_assign_citizens(), "Java keeps isBuilt true");
}

// ---- the tags -------------------------------------------------------------

/// `getOrDefault(tagName, emptyList())` (`AbstractBuildingContainer.java:196-204`):
/// a tag a hut does not carry is an empty list, not a refusal.
#[test]
fn an_unknown_tag_answers_an_empty_list_and_not_a_refusal() {
    let tags = Locations::new();
    assert!(tags.all(SchematicTag::WORK).is_empty());
    assert!(!tags.declares(SchematicTag::WORK));
    assert!(tags.is_empty());
}

/// `getFirstLocationFromTag` is `@Nullable` (`:184-191`), and the port names the
/// absence rather than answering a position nobody could tell from a real one.
#[test]
fn the_first_position_of_a_missing_tag_is_named() {
    let tags = Locations::new();
    assert_eq!(
        tags.first(SchematicTag::SITTING),
        Err(Refusal::NoLocationForTag {
            tag: "sit".to_owned()
        })
    );
    assert_eq!(
        Refusal::NoLocationForTag {
            tag: "sit".to_owned()
        }
        .name(),
        "building.api.refusal.no_location_for_tag"
    );
}

/// A declared tag answers its positions in declaration order, and the first one.
#[test]
fn a_declared_tag_answers_its_positions() {
    let mut tags = Locations::new();
    tags.declare(SchematicTag::WORK, vec![[1, 64, 1], [2, 64, 1]]);
    assert_eq!(
        tags.all(SchematicTag::WORK).to_vec(),
        vec![[1, 64, 1], [2, 64, 1]]
    );
    assert_eq!(tags.first(SchematicTag::WORK), Ok([1, 64, 1]));
    assert!(tags.declares(SchematicTag::WORK));
    assert_eq!(tags.len(), 1);
}

/// A hut that was upgraded has **one** set of tags, not two: the map is replaced, as
/// Java's `put` on the cached map replaces.
#[test]
fn declaring_again_replaces_the_positions() {
    let mut tags = Locations::new();
    tags.declare(SchematicTag::WORK, vec![[1, 64, 1]]);
    tags.declare(SchematicTag::WORK, vec![[9, 65, 9]]);
    assert_eq!(tags.all(SchematicTag::WORK).to_vec(), vec![[9, 65, 9]]);
    assert_eq!(tags.len(), 1, "one tag, replaced");
    assert_eq!(tags.tags().count(), 1);
}

/// `BuildingGateHouse.java:118` counts two knights and two archers; the port hands
/// both counts together so a rule cannot read one twice.
#[test]
fn the_gate_posts_are_counted_in_pairs() {
    let mut tags = Locations::new();
    tags.declare(
        SchematicTag::KNIGHT,
        vec![[1, 64, 1], [2, 64, 1], [3, 64, 1]],
    );
    tags.declare(SchematicTag::ARCHER, vec![[4, 64, 1], [5, 64, 1]]);
    assert_eq!(tags.gate_posts(), (3, 2));
}

/// `getPlantationTags` is one flat array of twenty-six walked two at a time
/// (`SchematicTagConstants.java:82-99`): thirteen pairs, and each is its own
/// partner's partner.
#[test]
fn every_plantation_tag_has_exactly_one_partner() {
    assert_eq!(tags::PLANTATION_TAGS.len(), 13);
    for (field, crop) in tags::PLANTATION_TAGS {
        assert_ne!(field, crop);
        assert_eq!(tags::plantation_partner(field), Some(*crop));
        assert_eq!(tags::plantation_partner(crop), Some(*field));
    }
    assert_eq!(tags::plantation_partner("sit"), None);
}

/// The strings themselves, against `SchematicTagConstants.java:11-50` and
/// `NbtTagConstants.java:408`.
#[test]
fn the_tag_names_are_the_java_constants() {
    assert_eq!(SchematicTag::SITTING, "sit");
    assert_eq!(SchematicTag::WORK, "work");
    assert_eq!(SchematicTag::SIT_IN, "sit_in");
    assert_eq!(SchematicTag::SIT_OUT, "sit_out");
    assert_eq!(SchematicTag::STAND_IN, "stand_in");
    assert_eq!(SchematicTag::STAND_OUT, "stand_out");
    assert_eq!(SchematicTag::SIGN, "building_sign");
    assert_eq!(SchematicTag::PATROL_POINT, "patrol_point");
    assert_eq!(SchematicTag::BEDS, "beds");
}

/// The two kinds that carry no module at all carry nothing to read tags for.
#[test]
fn reads_tags_is_false_only_for_the_two_kinds_with_no_module() {
    assert!(!tags::reads_tags(Kind::MysticalSite));
    assert!(!tags::reads_tags(Kind::Stash));
    assert!(tags::reads_tags(Kind::Builder));
    assert!(tags::reads_tags(Kind::TownHall));
}

// ---- the hiring mode ------------------------------------------------------

/// `HiringMode.java:10-13` with four keys, `TranslationConstants.java:484-490`.
#[test]
fn the_four_hiring_modes_have_four_keys() {
    let keys: Vec<&str> = HiringMode::ALL.iter().copied().map(hiring_key).collect();
    assert_eq!(keys.len(), 4);
    let mut unique = keys.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), 4, "two modes share a key");
    for key in keys {
        assert!(key.starts_with("com.minecolonies.coremod.gui.hiringmode."));
    }
}

/// `LOCKED` is the only mode that takes nobody new
/// (`CitizenManager.java:440-448`, `RegisteredStructureManager.java:499-508`).
#[test]
fn locked_is_the_only_mode_that_takes_nobody_new() {
    for mode in HiringMode::ALL {
        assert_eq!(
            mode_takes_new_citizens(mode),
            mode != HiringMode::Locked,
            "{mode:?}"
        );
    }
}

/// "Only homes can be locked, not workplaces" — Java's own comment
/// (`WindowHireWorker.java:167-172`), and "home" is a resident module.
#[test]
fn only_homes_can_be_locked() {
    assert!(lockable(Kind::Residence));
    assert!(lockable(Kind::Tavern), "the tavern has a living module");
    assert!(!lockable(Kind::Builder));
    assert!(!lockable(Kind::TownHall));
    assert!(!lockable(Kind::GuardTower));
}

// ---- the workers ----------------------------------------------------------

/// `IBuildingWorkerModule.getJobEntry` (`:47`): a worker module names its job.
#[test]
fn a_worker_module_names_its_job() {
    let hut = hut_of(Kind::Builder, 1);
    assert_eq!(workers::job_of(hut, ModuleKey::BuilderWork), Ok(Job::Builder));
}

/// A data module takes no citizen, so it has no job: [`Refusal::NoJob`] and not a
/// guessed job (`IBuildingWorkerModule.java:18`, which a settings page does not
/// answer).
#[test]
fn a_data_module_has_no_job_and_says_so() {
    let hut = hut_of(Kind::Builder, 1);
    let refusal =
        workers::job_of(hut, ModuleKey::MinStock).expect_err("a stock list hires nobody");
    assert_eq!(refusal, Refusal::NoJob { key: ModuleKey::MinStock });
    assert_eq!(refusal.module(), Some(ModuleKey::MinStock));
    assert_eq!(refusal.name(), "building.api.refusal.no_job");
}

/// A hut with no worker module at all — the town hall — refuses the same way, which
/// is Java's failed cast.
#[test]
fn a_hut_with_no_worker_refuses_with_no_job() {
    let hut = hut_of(Kind::TownHall, 1);
    let refusal =
        workers::job_of(hut, ModuleKey::MinStock).expect_err("a town hall hires nobody");
    assert_eq!(refusal.name(), "building.api.refusal.no_job");
}

/// `getJobName` (declared, never implemented) answers the path, and
/// `getJobDisplayName` the entry's key (`WorkerBuildingModule.java:250-253`).
#[test]
fn the_job_name_is_the_path_and_the_display_is_the_key() {
    let hut = hut_of(Kind::Builder, 1);
    assert_eq!(workers::job_name(hut, ModuleKey::BuilderWork), Ok("builder"));
    assert_eq!(
        workers::job_display_key(hut, ModuleKey::BuilderWork),
        Ok("com.minecolonies.job.builder".to_owned())
    );
}

/// `canWorkDuringTheRain` is `level >= max || declared`
/// (`WorkerBuildingModule.java:263-266`): a builder at the top level works in the
/// rain although its module declares it does not.
#[test]
fn the_rain_rule_reads_the_top_level_not_the_flag() {
    let low = hut_of(Kind::Builder, 1);
    let top = hut_of(Kind::Builder, 5);
    assert_eq!(workers::works_in_rain(low, ModuleKey::BuilderWork), Ok(Some(false)));
    assert_eq!(workers::works_in_rain(top, ModuleKey::BuilderWork), Ok(Some(true)));
}

/// A worker row Java declares **without a `WorkerBuildingModule`** declares nothing
/// about rain, and the port answers `None`, not `false`.
///
/// The three such rows are the two quarries and the warehouse's couriers
/// (`crate::jobs::employment`, from `BuildingModules.java`: `simple_quarry`,
/// `medium_quarry`, `COURIER_ASSIGNMENT` carry `-` where the others carry a
/// `WorkerBuildingModule`). A module that is not a worker row at all — a stock list —
/// is [`Refusal::NoJob`] instead, which is the test above this one.
#[test]
fn a_module_without_a_worker_module_declares_nothing_about_rain() {
    let hut = hut_of(Kind::SimpleQuarry, 1);
    assert_eq!(workers::works_in_rain(hut, ModuleKey::SimpleQuarry), Ok(None));
    assert_eq!(
        workers::works_in_rain(hut, ModuleKey::MinStock),
        Err(Refusal::NoJob {
            key: ModuleKey::MinStock
        })
    );
}

/// `hasEnoughWorkers` (declared, never implemented) reads `assigned >= getModuleMax`.
#[test]
fn enough_workers_compares_against_the_module_max() {
    let hut = hut_of(Kind::Builder, 1);
    assert_eq!(workers::has_enough_workers(hut, ModuleKey::BuilderWork, 0), Ok(false));
    assert_eq!(workers::has_enough_workers(hut, ModuleKey::BuilderWork, 1), Ok(true));
    assert_eq!(workers::has_enough_workers(hut, ModuleKey::BuilderWork, 2), Ok(true));
}

/// A module the hut does not carry never answers `false`: it refuses, with the name
/// `crate::colony_buildings` gave it.
#[test]
fn a_module_the_hut_lacks_refuses_by_the_other_modules_name() {
    let hut = hut_of(Kind::Builder, 1);
    let refusal = workers::has_enough_workers(hut, ModuleKey::FarmerWork, 0)
        .expect_err("a builder carries no farm");
    assert_eq!(refusal.name(), "building.module.refusal.not_on_this_hut");
    assert_eq!(refusal.module(), Some(ModuleKey::FarmerWork));
}

// ---- the surface: level and identity -------------------------------------

/// `canAssignCitizens` is `level > 0 && isBuilt()` (`IBuilding.java:464-467`): a hut
/// placed and not built takes nobody.
#[test]
fn an_unbuilt_hut_cannot_take_a_citizen() {
    let building = Building::new(Kind::Builder, [10, 64, 10]);
    let surface = Surface::new(
        &building,
        Site::alone(building.at(), [3, 3, 3]),
        Schematic::new("medieval", "builder1", false, Rotation::None),
        Locations::new(),
    );
    assert_eq!(surface.level(), 0);
    assert!(!surface.can_assign_citizens());
    assert!(!surface.is_built());
}

/// The same hut once the builder finished level 1.
#[test]
fn a_built_hut_can_take_a_citizen() {
    let surface = surface_of(Kind::Builder, 1);
    assert_eq!(surface.level(), 1);
    assert!(surface.can_assign_citizens());
    assert!(surface.is_built());
    assert!(!surface.is_deconstructed());
}

/// The name follows the record: the type's key until a player renames it
/// (`AbstractBuilding.java:241-248`).
#[test]
fn the_display_name_is_the_key_until_someone_renames() {
    assert_eq!(
        surface_of(Kind::Builder, 1).display_name(),
        "com.minecolonies.building.builder"
    );
    let renamed: &'static Building = Box::leak(Box::new({
        let mut building = built(Kind::Builder, 1);
        building.set_custom_name("Atelier");
        building
    }));
    let surface = Surface::new(
        renamed,
        Site::alone(renamed.at(), [3, 3, 3]),
        Schematic::new("medieval", "builder1", false, Rotation::None),
        Locations::new(),
    );
    assert_eq!(surface.display_name(), "Atelier");
    assert!(surface.identity(None).is_named());
}

/// `isInBuilding` carries **one block of slack** on every side
/// (`AbstractSchematicProvider.java:518-520`).
#[test]
fn a_point_one_block_outside_the_schematic_is_still_inside() {
    let surface = surface_of(Kind::Builder, 1);
    assert!(surface.is_in_building([10, 64, 10]), "the hut block");
    assert!(surface.is_in_building([12, 66, 12]), "the far corner");
    assert!(surface.is_in_building([9, 63, 9]), "one block out, still in");
    assert!(!surface.is_in_building([8, 64, 10]), "two blocks out");
}

/// `getBuildingLevelEquivalent` is the level, except the gatehouse's three rungs
/// standing for 1, 3 and 5 (`BuildingGateHouse.java:98-107`).
#[test]
fn the_gatehouse_counts_as_five_at_its_third_rung() {
    assert_eq!(surface_of(Kind::GateHouse, 1).level_equivalent(), 1);
    assert_eq!(surface_of(Kind::GateHouse, 2).level_equivalent(), 3);
    assert_eq!(surface_of(Kind::GateHouse, 3).level_equivalent(), 5);
    assert_eq!(surface_of(Kind::Builder, 3).level_equivalent(), 3);
}

// ---- the surface: work orders --------------------------------------------

/// `canBeBuiltByBuilder` is true only for the builder's hut, and only one level above
/// it (`BuildingBuilder.java:189-192`, `AbstractBuilding.java:534-537`).
#[test]
fn only_a_builders_hut_reaches_one_level_above_itself() {
    let builder = surface_of(Kind::Builder, 3);
    assert!(builder.can_be_built_by_builder(4));
    assert!(!builder.can_be_built_by_builder(5));
    assert!(!builder.can_be_built_by_builder(3));
    assert!(!surface_of(Kind::TownHall, 3).can_be_built_by_builder(4));
}

/// An order at another hut's position is not this hut's construction: Java holds the
/// order on the building, a colony holds one list.
#[test]
fn a_work_order_at_another_hut_is_not_this_huts() {
    let surface = surface_of(Kind::Builder, 1);
    let elsewhere = order([50, 64, 50], OrderState::Open, 2);
    assert!(!surface.pending_construction(Some(&elsewhere)));
    assert_eq!(
        surface.current_work_order_level(Some(&elsewhere)),
        surface::NO_WORK_ORDER
    );
}

/// A finished order is not pending: Java has removed it by then
/// (`WorkManager.java:80-95`), the port keeps it in the list.
#[test]
fn a_finished_order_is_not_pending() {
    let surface = surface_of(Kind::Builder, 1);
    for state in [OrderState::Done, OrderState::Cancelled] {
        let done = order([10, 64, 10], state, 2);
        assert!(!surface.pending_construction(Some(&done)), "{state:?}");
    }
}

/// `NO_WORK_ORDER` is **`-1`**, not `0` (`BuildingConstants.java:16`), and the
/// requested level is the order's target.
#[test]
fn the_work_order_level_is_minus_one_without_an_order() {
    assert_eq!(surface::NO_WORK_ORDER, -1);
    let surface = surface_of(Kind::Builder, 1);
    assert_eq!(
        surface.current_work_order_level(None),
        surface::NO_WORK_ORDER
    );
    let asked = order([10, 64, 10], OrderState::Open, 3);
    assert!(surface.pending_construction(Some(&asked)));
    assert_eq!(surface.current_work_order_level(Some(&asked)), 3);
}

/// A claimed order is still live, and still this hut's.
#[test]
fn a_claimed_order_is_still_this_huts() {
    let surface = surface_of(Kind::Builder, 1);
    let claimed = order([10, 64, 10], OrderState::Claimed { by: [0, 0, 0] }, 2);
    assert!(surface.pending_construction(Some(&claimed)));
}

// ---- the surface: modules ------------------------------------------------

/// `BuildingEntry.java:139-145` registers every module when the hut is produced, with
/// no level test: a level-1 builder already lists its crafting module.
#[test]
fn the_modules_are_the_kinds_table_at_every_level() {
    let hut = surface_of(Kind::Builder, 1);
    let wanted = crate::colony_buildings::modules_of(Kind::Builder);
    assert_eq!(hut.modules().len(), wanted.len());
    assert!(hut.has_module(ModuleKey::BuilderCraft));
    assert!(!hut.has_module(ModuleKey::FarmerWork));
}

/// A key out of a saved compound is parsed, and a typo is
/// [`Refusal::UnknownModuleKey`] — a different bug from a module the hut lacks.
#[test]
fn a_saved_module_key_that_no_producer_declares_is_named() {
    let surface = surface_of(Kind::Builder, 1);
    assert_eq!(surface.module_key("builder_craft"), Ok(ModuleKey::BuilderCraft));
    assert_eq!(
        surface.module_key("builder_cratf"),
        Err(Refusal::UnknownModuleKey {
            key: "builder_cratf".to_owned()
        })
    );
}

/// `getModuleMax` through the surface is the same number `Hut::seats` answers — one
/// rule, and the surface only wraps its refusal.
#[test]
fn the_seats_of_a_module_are_the_huts_seats() {
    let surface = surface_of(Kind::Builder, 2);
    assert_eq!(surface.seats(ModuleKey::BuilderWork), Ok(1));
    assert_eq!(surface.hut().seats(ModuleKey::BuilderWork), Ok(1));
}

/// `getAllAssignedCitizen` is the record's single slot, and the limitation is stated
/// rather than hidden.
#[test]
fn the_assigned_list_is_the_records_one_slot() {
    assert!(surface_of(Kind::Builder, 1).assigned().is_empty());
    let mut building = built(Kind::Builder, 1);
    building.hire(7).expect("one free seat");
    let surface = Surface::new(
        &building,
        Site::alone(building.at(), [3, 3, 3]),
        Schematic::new("medieval", "builder1", false, Rotation::None),
        Locations::new(),
    );
    assert_eq!(surface.assigned(), vec![7]);
}

// ---- the surface: production --------------------------------------------

/// A builder's crafting list is `2^level` (`AbstractCraftingBuildingModule.java:178`
/// with `SimpleCraftingModule`'s "not many" at `SimpleCraftingModule.java:46-49`), and
/// the **furnace** module produces no recipe list at all.
///
/// The furnace is the **cook's** and the baker's module, not the blacksmith's: the
/// port's table attaches `furnace` to the cook and `baker_smelt` to the baker
/// (`crate::building::behaviour::modules`, from
/// `apiimp/initializer/ModBuildingsInitializer.java`), so asking a blacksmith for one
/// is a refusal — this test asked for it before and was wrong.
#[test]
fn a_builder_learns_two_to_the_level_recipes_and_a_furnace_none() {
    let builder = surface_of(Kind::Builder, 3)
        .production(ModuleKey::BuilderCraft)
        .expect("the builder carries its crafting module");
    assert_eq!(builder.recipes, 8, "2^3");
    assert_eq!(builder.key, ModuleKey::BuilderCraft);
    assert_eq!(builder.keeps, None);

    let furnace = surface_of(Kind::Cook, 3)
        .production(ModuleKey::Furnace)
        .expect("the cook carries a furnace");
    assert_eq!(furnace.recipes, 0, "a furnace learns no recipes");
    assert_eq!(
        furnace.keeps, None,
        "a furnace keeps stacks of fuel, not a per-dish stock"
    );
}

/// A crafter that learns many recipes has five times the plain formula at the same
/// level, through the same call.
#[test]
fn a_many_recipe_crafter_has_five_times_the_plain_formula() {
    let builder = surface_of(Kind::Builder, 3)
        .production(ModuleKey::BuilderCraft)
        .expect("builder craft");
    let blacksmith = surface_of(Kind::Blacksmith, 3)
        .production(ModuleKey::BlacksmithCraft)
        .expect("blacksmith craft");
    assert_eq!(blacksmith.recipes, builder.recipes * 5);
}

/// A module the hut does not carry is refused by the name the other module gave it.
#[test]
fn producing_from_a_module_the_hut_lacks_is_refused() {
    let refusal = surface_of(Kind::Builder, 3)
        .production(ModuleKey::FarmerWork)
        .expect_err("a builder grows nothing");
    assert_eq!(refusal.name(), "building.module.refusal.not_on_this_hut");
}

/// Every product a hut lists is a crafting module the hut carries, and a smithy has
/// at least one.
#[test]
fn every_product_is_a_crafting_module() {
    let surface = surface_of(Kind::Blacksmith, 2);
    let products = surface.products();
    assert!(!products.is_empty());
    for product in &products {
        assert!(product.key.crafts(), "{:?}", product.key);
        assert!(surface.has_module(product.key));
    }
    assert!(surface_of(Kind::Postbox, 1).products().is_empty());
}

/// The two modules Java gives a per-dish stock report one
/// (`RestaurantMenuModule.java:212-215`).
#[test]
fn a_restaurant_keeps_a_stock_of_each_dish() {
    let cook = surface_of(Kind::Cook, 2);
    let production = cook
        .production(ModuleKey::RestaurantMenu)
        .expect("the cook has a menu");
    assert_eq!(production.keeps, Some(2), "one per level");
}

// ---- the surface: markers, guard, equipment -----------------------------

/// `IRSComponent` has exactly two implementations (`Stash.java:16`,
/// `PostBox.java:31`), and asking a real hut for it is a category error.
#[test]
fn the_single_block_marker_is_the_postbox_and_the_stash() {
    assert_eq!(surface_of(Kind::Stash, 1).single_block(), Ok(SingleBlock::Stash));
    assert_eq!(
        surface_of(Kind::Postbox, 1).single_block(),
        Ok(SingleBlock::Postbox)
    );
    assert_eq!(
        surface_of(Kind::Builder, 1).single_block(),
        Err(Refusal::NotASingleBlock { kind: Kind::Builder })
    );
}

/// `IMysticalSite` has no method: the question is the kind (`IMysticalSite.java:1-5`).
#[test]
fn the_mystical_site_is_the_marker_and_nothing_else() {
    assert!(surface_of(Kind::MysticalSite, 1).is_mystical_site());
    assert!(!surface_of(Kind::Graveyard, 1).is_mystical_site());
}

/// `IGuardBuilding` is implemented by `AbstractBuildingGuards` and its two subclasses
/// (`AbstractBuildingGuards.java:63`), so a builder is not a guard hut.
#[test]
fn a_guard_hut_hands_back_its_guard_state() {
    let guard: &'static Guard = Box::leak(Box::new(Guard::new([10, 64, 10])));
    assert_eq!(surface_of(Kind::GuardTower, 1).as_guard(guard), Ok(guard));
    assert_eq!(surface_of(Kind::BarracksTower, 1).as_guard(guard), Ok(guard));
    assert_eq!(
        surface_of(Kind::Builder, 1).as_guard(guard),
        Err(Refusal::NotAGuardHut { kind: Kind::Builder })
    );
}

/// `getMaxEquipmentLevel` (`IBuilding.java:447-458`): the level between the floor and
/// the ceiling, `i32::MAX` at the top.
#[test]
fn the_equipment_ceiling_is_the_level_and_max_at_the_top() {
    assert_eq!(surface_of(Kind::Builder, 1).max_equipment_level(), 1);
    assert_eq!(surface_of(Kind::Builder, 3).max_equipment_level(), 3);
    assert_eq!(
        surface_of(Kind::Builder, 5).max_equipment_level(),
        jobs::TOOL_LEVEL_MAXIMUM
    );
}

/// The claim radius of a hut is its kind's rule at its level, not a constant
/// (`crate::colony_buildings::claim_radius`).
#[test]
fn the_claim_radius_comes_from_the_kind() {
    assert_eq!(surface_of(Kind::GuardTower, 1).claim_radius(), 2);
    assert_eq!(surface_of(Kind::GuardTower, 5).claim_radius(), 5);
    assert_eq!(surface_of(Kind::TownHall, 5).claim_radius(), 5);
}

/// Only the warehouse sorts, and only from level 3
/// (`BuildingWareHouse.java:194-197`).
#[test]
fn only_the_warehouse_sorts_and_from_level_three() {
    assert_eq!(
        surface_of(Kind::Warehouse, 1).can_sort(),
        Err(Refusal::Building(
            crate::colony_buildings::Refusal::LevelTooLow {
                kind: Kind::Warehouse,
                key: ModuleKey::WarehouseOptions,
                level: 1,
                needed: 3,
            }
        ))
    );
    assert_eq!(surface_of(Kind::Warehouse, 3).can_sort(), Ok(()));
    assert!(surface_of(Kind::Builder, 5).can_sort().is_err());
}

/// The tags a caller reads off a surface, and the refusal Java marks `@Nullable`.
#[test]
fn a_surface_reads_its_tags_through_the_hut() {
    let building: &'static Building = Box::leak(Box::new(built(Kind::Builder, 1)));
    let mut tags = Locations::new();
    tags.declare(SchematicTag::WORK, vec![[11, 64, 11]]);
    let surface = Surface::new(
        building,
        Site::alone(building.at(), [3, 3, 3]),
        Schematic::new("medieval", "builder1", false, Rotation::None),
        tags,
    );
    assert_eq!(surface.tag_all(SchematicTag::WORK).to_vec(), vec![[11, 64, 11]]);
    assert_eq!(surface.tag_first(SchematicTag::WORK), Ok([11, 64, 11]));
    assert_eq!(
        surface.tag_first(SchematicTag::SITTING),
        Err(Refusal::NoLocationForTag {
            tag: "sit".to_owned()
        })
    );
}
