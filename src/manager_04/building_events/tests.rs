//! The four types, their registry names, and which finished order makes which.
//!
//! One test per ported rule: the registry (`ModColonyEventDescriptionTypeInitializer.java:32-35`),
//! the names (`getName()` in each class), the summary flag (`super(false, …)` in
//! each constructor), the work-order switch
//! (`AbstractEntityAIStructureWithWorkOrder.java:400-422`) and the four levels
//! (`:404`, `:409`, `:414`, `:419`).

use super::*;
use crate::colony::{WorkOrder, WorkType};
use crate::manager_04::events::{Description, Kind as RingKind};

const SITE: [i32; 3] = [12, 64, -3];

fn order(work: WorkType, target: i32) -> WorkOrder {
    WorkOrder::new(5, "minecolonies:builder", SITE, work, target)
}

#[test]
fn the_four_types_keep_the_registry_order_its_paths_and_its_names() {
    // `ModColonyEventDescriptionTypeInitializer.java:32-35`, in that order.
    assert_eq!(
        Kind::ALL,
        [Kind::Built, Kind::Upgraded, Kind::Repaired, Kind::Deconstructed]
    );
    let paths: Vec<&str> = Kind::ALL.iter().map(|kind| kind.path()).collect();
    assert_eq!(
        paths,
        [
            "building_built",
            "building_upgraded",
            "building_repaired",
            "building_deconstructed"
        ]
    );
    // `BuildingBuiltEvent.java:48`, `BuildingUpgradedEvent.java:49`,
    // `BuildingRepairedEvent.java:50`, `BuildingDeconstructedEvent.java:50`.
    let names: Vec<&str> = Kind::ALL.iter().map(|kind| kind.java_name()).collect();
    assert_eq!(
        names,
        [
            "Building Built",
            "Building Upgraded",
            "Building Repaired",
            "Building Deconstructed"
        ]
    );
    for kind in Kind::ALL {
        assert_eq!(Kind::from_path(kind.path()), Some(kind), "the only door in");
        // The same path the colony's ring already knows (`src/manager_04/events.rs:124-136`):
        // one string, two modules, and a test that they agree.
        assert_eq!(kind.path(), kind.ring().path());
        assert!(!kind.ring().is_citizen(), "four building descriptions, no citizen");
    }
    assert_eq!(Kind::from_path("building_built "), None, "no trimming, no guessing");
    assert_eq!(Kind::from_path("citizen_born"), None, "a citizen event is not one of these");
}

#[test]
fn the_ring_kind_is_the_one_the_colony_already_saves() {
    assert_eq!(Kind::Built.ring(), RingKind::BuildingBuilt);
    assert_eq!(Kind::Upgraded.ring(), RingKind::BuildingUpgraded);
    assert_eq!(Kind::Repaired.ring(), RingKind::BuildingRepaired);
    assert_eq!(Kind::Deconstructed.ring(), RingKind::BuildingDeconstructed);
    // Four distinct variants: a mapping that collapsed two would lose events.
    let rings: Vec<RingKind> = Kind::ALL.iter().map(|kind| kind.ring()).collect();
    for (index, ring) in rings.iter().enumerate() {
        assert!(
            !rings[..index].contains(ring),
            "{ring:?} is the answer for two types"
        );
    }
}

#[test]
fn no_building_event_asks_to_be_summarised() {
    // Every constructor passes `false` (`BuildingBuiltEvent.java:36`,
    // `BuildingUpgradedEvent.java:37`, `BuildingRepairedEvent.java:38`,
    // `BuildingDeconstructedEvent.java:38`), and `AbstractEvent` saves the flag.
    for kind in Kind::ALL {
        let description = Description::new(kind.ring())
            .with_position(SITE)
            .with_subject("minecolonies:builder")
            .with_level(1);
        assert!(!description.summarised, "{kind:?} asked for a summary line");
        assert!(!kind.ring().default_summarised(), "{kind:?}");
        assert_eq!(
            kind.ring().summary_key(),
            None,
            "{kind:?} has no summary key, so a count would print a blank"
        );
    }
}

#[test]
fn the_work_order_type_decides_the_description_one_to_one() {
    // `AbstractEntityAIStructureWithWorkOrder.java:400-422`, one `case` per line.
    assert_eq!(Kind::from_work(WorkType::Build), Kind::Built, ":402-406");
    assert_eq!(Kind::from_work(WorkType::Upgrade), Kind::Upgraded, ":407-411");
    assert_eq!(Kind::from_work(WorkType::Repair), Kind::Repaired, ":412-416");
    assert_eq!(Kind::from_work(WorkType::Remove), Kind::Deconstructed, ":417-421");
    // Total and injective over the four values of `WorkType` (`WorkOrderType.java:8-13`).
    let produced: Vec<Kind> = WorkType::ALL.iter().map(|work| Kind::from_work(*work)).collect();
    assert_eq!(produced.len(), 4);
    let mut sorted = produced.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), 4, "two work types would share one description");
}

#[test]
fn a_build_description_is_level_one_whatever_the_order_says() {
    // `BuildingBuiltEvent.java:36`: the level is written in the constructor, and
    // `:404` passes no level at all.
    assert_eq!(Kind::Built.level(&order(WorkType::Build, 1), 0), 1);
    assert_eq!(
        Kind::Built.level(&order(WorkType::Build, 4), 3),
        1,
        "the order's target level is ignored for a build"
    );
    assert_eq!(
        Kind::Built.level(&order(WorkType::Build, 0), 5),
        1,
        "even a nonsense order answers 1"
    );
    assert_eq!(Kind::Built.level(&order(WorkType::Build, 1), 0), crate::building::LEVEL_MIN);
}

#[test]
fn an_upgrade_takes_the_target_and_the_other_two_take_the_standing_level() {
    // `:409` — `wo.getTargetLevel()`.
    assert_eq!(Kind::Upgraded.level(&order(WorkType::Upgrade, 3), 2), 3);
    assert_eq!(Kind::Upgraded.level(&order(WorkType::Upgrade, 5), 4), 5);
    // `:414`, `:419` — `wo.getCurrentLevel()`, which is the level the hut stood
    // at (divergence 1: the port reads it off the record).
    assert_eq!(Kind::Repaired.level(&order(WorkType::Repair, 2), 2), 2);
    assert_eq!(Kind::Repaired.level(&order(WorkType::Repair, 99), 2), 2);
    assert_eq!(Kind::Deconstructed.level(&order(WorkType::Remove, 0), 4), 4);
    assert_eq!(
        Kind::Deconstructed.level(&order(WorkType::Remove, 0), 4),
        4,
        "a removal's target_level is 0 in Java (WorkOrderBuilding.java:58-60) and is not read"
    );
}

#[test]
fn only_a_deconstruction_takes_the_hut_down() {
    // The two arms of the switch at `:439-455`.
    assert!(!Kind::Built.takes_down());
    assert!(!Kind::Upgraded.takes_down());
    assert!(!Kind::Repaired.takes_down());
    assert!(Kind::Deconstructed.takes_down());
}

#[test]
fn build_and_upgrade_share_a_message_key_and_the_mapping_is_three_keys_for_four_types() {
    // `WorkOrderType.java:10-11` pass the same constant twice.
    assert_eq!(Kind::Built.completion_key(), Kind::Upgraded.completion_key());
    assert_ne!(Kind::Built.completion_key(), Kind::Repaired.completion_key());
    assert_ne!(Kind::Repaired.completion_key(), Kind::Deconstructed.completion_key());
    assert_eq!(Kind::Repaired.completion_key(), KEY_REPAIR_COMPLETE);
    assert_eq!(Kind::Deconstructed.completion_key(), KEY_REMOVAL_COMPLETE);
}
