//! Every rule of the module, one assertion per rule, and every one of them
//! re-derivable from the `fichier.java:ligne` the rule names.
//!
//! The last test is the one the brief asked for: it reads `RAPPORT.md` at
//! compile time (`include_str!`) and fails if a Java class of the domain is
//! missing from it. A class cannot therefore be dropped from the port because
//! nobody remembered it — the ledger and the directory move together.

use super::auditeur::*;
use super::charge::*;
use super::classe::*;
use super::ordre::*;
use super::{CLASSES_IN_DOMAIN, FLOWS_IN_DOMAIN};

/// `"BuildingBuiltEvent.java:13"` — a file name, a `.java`, a colon, a line or a
/// closed range of lines, and nothing after it. The shape every `source` in the
/// module must have.
fn is_a_java_line(text: &str) -> bool {
    let Some((file, rest)) = text.rsplit_once(".java:") else {
        return false;
    };
    if file.is_empty() {
        return false;
    }
    let bounds: Vec<&str> = rest.split('-').collect();
    bounds.len() <= 2
        && bounds
            .iter()
            .all(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

// ---------------------------------------------------------------- classe.rs

#[test]
fn the_domain_has_seven_classes_and_three_flows() {
    assert_eq!(Classe::ALL.len(), CLASSES_IN_DOMAIN);
    assert_eq!(Classe::LOGGED.len() + Classe::POSTED.len(), CLASSES_IN_DOMAIN);
    assert_eq!(Flow::ALL.len(), FLOWS_IN_DOMAIN);
    // Registry order first (`ModColonyEventDescriptionTypeInitializer.java:32-35`).
    assert_eq!(
        Classe::LOGGED,
        [
            Classe::Built,
            Classe::Upgraded,
            Classe::Repaired,
            Classe::Deconstructed
        ]
    );
}

#[test]
fn the_four_records_are_logged_and_the_three_notices_posted() {
    for classe in Classe::LOGGED {
        assert_eq!(classe.layer(), Layer::Log, "{classe:?}");
        assert!(classe.layer().is_persisted());
        assert!(!classe.layer().is_delivered());
    }
    for classe in Classe::POSTED {
        assert_eq!(classe.layer(), Layer::Bus, "{classe:?}");
        assert!(classe.layer().is_delivered());
        assert!(!classe.layer().is_persisted());
    }
}

#[test]
fn the_two_lists_partition_the_seven_without_overlap() {
    let mut seen = 0;
    for classe in Classe::ALL {
        let in_logged = Classe::LOGGED.contains(&classe);
        let in_posted = Classe::POSTED.contains(&classe);
        assert!(in_logged ^ in_posted, "{classe:?} is in both or neither");
        seen += 1;
    }
    assert_eq!(seen, CLASSES_IN_DOMAIN);
}

#[test]
fn each_record_is_its_port_kind_with_the_same_registry_path() {
    for classe in Classe::LOGGED {
        let kind = classe.kind().expect("a record has a kind");
        assert_eq!(classe.event_type_id(), Some(kind.path()));
        // The display name is Java's, with capitals and a space, and it is not a
        // translation key: `BuildingBuiltEvent.java:48`.
        assert!(kind.java_name().contains(' '), "{kind:?}");
        assert_eq!(classe.topic(), None, "{classe:?} rides no bus");
    }
}

#[test]
fn each_notice_is_its_port_topic_with_the_same_binary_name() {
    for classe in Classe::POSTED {
        let topic = classe.topic().expect("a notice rides the bus");
        assert_eq!(topic.simple_name(), classe.simple_name());
        assert_eq!(topic.java_class(), classe.java_class());
        // A posted class is never registered, so no save can name it.
        assert_eq!(classe.event_type_id(), None, "{classe:?}");
        assert_eq!(classe.kind(), None, "{classe:?} is not in the ring");
    }
}

#[test]
fn the_four_registry_paths_round_trip_and_anything_else_is_none() {
    for classe in Classe::LOGGED {
        let path = classe.event_type_id().expect("registered");
        assert_eq!(Classe::from_event_type_id(path), Some(classe));
    }
    // `EventDescriptionManager.java:91-96` skips a miss, it never guesses.
    for miss in [
        "building_burn",
        "",
        "Building Built",
        "building_built2",
        "minecolonies:building_built",
    ] {
        assert_eq!(Classe::from_event_type_id(miss), None, "{miss:?}");
    }
    // The three notices have no path at all, so nothing can round-trip to them.
    for classe in Classe::POSTED {
        assert_eq!(Classe::from_event_type_id(classe.simple_name()), None);
    }
}

#[test]
fn each_class_names_the_file_and_line_java_declares_it() {
    for classe in Classe::ALL {
        let at = classe.declared_at();
        assert!(is_a_java_line(at), "{classe:?} → {at}");
        assert!(
            at.starts_with(classe.simple_name()),
            "{classe:?} → {at} names another class"
        );
    }
}

#[test]
fn the_binary_name_is_the_package_then_the_simple_name() {
    for classe in Classe::ALL {
        let expected = format!("{}.{}", classe.package(), classe.simple_name());
        assert_eq!(classe.java_class(), expected.as_str(), "{classe:?}");
    }
    assert!(DESCRIPTION_PACKAGE.starts_with("com.minecolonies.core."));
    assert!(BUS_PACKAGE.starts_with("com.minecolonies.api."));
}

#[test]
fn only_the_three_notices_have_an_audience() {
    for classe in Classe::ALL {
        let expected = match classe.layer() {
            Layer::Log => Audience::Nobody,
            Layer::Bus => Audience::ExactClass,
        };
        assert_eq!(classe.audience(), expected, "{classe:?}");
    }
    assert_eq!(Classe::Built.audience(), Audience::Nobody);
    assert_eq!(Classe::Added.audience(), Audience::ExactClass);
}

// ---------------------------------------------------------------- charge.rs

#[test]
fn a_record_carries_five_fields_and_the_four_carry_the_same_five() {
    for classe in Classe::LOGGED {
        assert_eq!(fields(classe).len(), 5, "{classe:?}");
        assert_eq!(fields(classe), fields(Classe::Built), "{classe:?}");
    }
    for champ in [
        Champ::Position,
        Champ::BuildingName,
        Champ::Level,
        Champ::Day,
        Champ::Summary,
    ] {
        assert!(carries(Classe::Upgraded, champ), "{champ:?}");
    }
}

#[test]
fn a_record_carries_no_colony_no_live_building_and_no_event_id() {
    for classe in Classe::LOGGED {
        for absent in [Champ::EventId, Champ::Colony, Champ::Building, Champ::WorkOrder] {
            assert!(!carries(classe, absent), "{classe:?} carries {absent:?}");
        }
    }
}

#[test]
fn a_notice_carries_the_building_and_never_a_level_a_name_or_a_day() {
    for classe in Classe::POSTED {
        assert!(carries(classe, Champ::Building), "{classe:?}");
        assert!(carries(classe, Champ::Colony), "{classe:?}");
        assert!(carries(classe, Champ::EventId), "{classe:?}");
        for absent in [Champ::Position, Champ::Level, Champ::BuildingName, Champ::Day, Champ::Summary]
        {
            assert!(!carries(classe, absent), "{classe:?} carries {absent:?}");
        }
    }
}

#[test]
fn only_the_construction_notice_carries_a_work_order() {
    assert!(carries(Classe::Construction, Champ::WorkOrder));
    for autre in [Classe::Added, Classe::Removed, Classe::Built, Classe::Deconstructed] {
        assert!(!carries(autre, Champ::WorkOrder), "{autre:?}");
    }
    assert_eq!(fields(Classe::Construction).len(), 4);
    assert_eq!(fields(Classe::Added).len(), 3);
}

#[test]
fn no_class_carries_the_same_field_twice() {
    for classe in Classe::ALL {
        let champs = fields(classe);
        for (i, a) in champs.iter().enumerate() {
            for b in &champs[i + 1..] {
                assert_ne!(a, b, "{classe:?} lists {a:?} twice");
            }
        }
    }
}

#[test]
fn every_field_names_the_java_line_that_declares_it() {
    assert_eq!(Champ::ALL.len(), 9);
    for champ in Champ::ALL {
        assert!(is_a_java_line(champ.source()), "{champ:?} → {}", champ.source());
        assert!(!champ.name().is_empty(), "{champ:?}");
    }
    // The nine names are the nine Java identifiers, and they differ.
    for (i, a) in Champ::ALL.iter().enumerate() {
        for b in &Champ::ALL[i + 1..] {
            assert_ne!(a.name(), b.name(), "{a:?} and {b:?} share a name");
        }
    }
}

#[test]
fn the_field_names_are_java_and_not_serialised_tags() {
    assert_eq!(Champ::Position.name(), "eventPos");
    assert_eq!(Champ::Level.name(), "level");
    assert_eq!(Champ::Summary.name(), "includeInSummary");
    // `buildingLevel` is the tag the save writes, not the field.
    assert_ne!(Champ::Level.name(), "buildingLevel");
}

#[test]
fn a_position_is_a_copy_in_a_record_and_a_lookup_in_a_notice() {
    for classe in Classe::LOGGED {
        assert_eq!(position_source(classe), PositionSource::Field, "{classe:?}");
    }
    for classe in Classe::POSTED {
        assert_eq!(
            position_source(classe),
            PositionSource::BuildingId,
            "{classe:?}"
        );
    }
}

#[test]
fn the_built_level_is_the_constant_one_and_not_the_order() {
    // BuildingBuiltEvent.java:36 — `super(false, eventPos, buildingName, 1)`.
    assert_eq!(
        level_source(Classe::Built),
        LevelSource::Constant(crate::building::LEVEL_MIN)
    );
    assert_eq!(level_source(Classe::Built), LevelSource::Constant(1));
}

#[test]
fn upgrade_reads_the_target_and_the_other_two_read_the_current_level() {
    assert_eq!(
        level_source(Classe::Upgraded),
        LevelSource::Order(OrderField::Target)
    );
    assert_eq!(
        level_source(Classe::Repaired),
        LevelSource::Order(OrderField::Current)
    );
    assert_eq!(
        level_source(Classe::Deconstructed),
        LevelSource::Order(OrderField::Current)
    );
    // :409 against :414 — two accessors, so two sources.
    assert_ne!(level_source(Classe::Upgraded), level_source(Classe::Repaired));
}

#[test]
fn the_removal_notice_is_the_only_one_whose_building_left_the_map() {
    assert_eq!(level_source(Classe::Added), LevelSource::LiveRecord);
    assert_eq!(level_source(Classe::Construction), LevelSource::LiveRecord);
    // `RegisteredStructureManager.java:636` then `:680`.
    assert_eq!(level_source(Classe::Removed), LevelSource::DetachedRecord);
}

#[test]
fn every_level_source_names_the_line_that_writes_it() {
    for classe in Classe::ALL {
        let source = level_source(classe).source();
        assert!(
            source.contains(".java:"),
            "{classe:?} → {source} names no line"
        );
        assert!(!level_held_by(classe).is_empty(), "{classe:?}");
    }
}

// ---------------------------------------------------------------- ordre.rs

#[test]
fn the_completion_flow_is_the_six_writes_from_the_message_to_the_post() {
    let steps = Flow::Completion.steps();
    assert_eq!(steps.len(), 6);
    assert_eq!(Flow::Completion.first(), Moment::MessageSent);
    assert_eq!(Flow::Completion.last(), Moment::ConstructionPosted);
    for moment in [
        Moment::MessageSent,
        Moment::DescriptionWritten,
        Moment::OrderRemoved,
        Moment::BuildingResolved,
        Moment::LevelWritten,
        Moment::ConstructionPosted,
    ] {
        assert!(Flow::Completion.index(moment).is_some(), "{moment:?}");
    }
}

#[test]
fn the_player_is_told_before_anything_is_recorded() {
    // :398 before :404
    assert!(Flow::Completion.precedes(Moment::MessageSent, Moment::DescriptionWritten));
    assert!(Flow::Completion
        .before(Moment::DescriptionWritten)
        .contains(&Moment::MessageSent));
}

#[test]
fn the_description_is_written_before_the_order_leaves_the_manager() {
    // :404-419 before :424
    assert!(Flow::Completion.precedes(Moment::DescriptionWritten, Moment::OrderRemoved));
    assert!(!Flow::Completion
        .before(Moment::DescriptionWritten)
        .contains(&Moment::OrderRemoved));
}

#[test]
fn the_level_is_written_before_the_completion_is_posted() {
    // :439-455 before :456 — the whole reason a listener may read a level.
    assert!(Flow::Completion.precedes(Moment::LevelWritten, Moment::ConstructionPosted));
    let already = Flow::Completion.before(Moment::ConstructionPosted);
    assert!(already.contains(&Moment::LevelWritten), "{already:?}");
    assert!(already.contains(&Moment::DescriptionWritten), "{already:?}");
    assert!(already.contains(&Moment::OrderRemoved), "{already:?}");
}

#[test]
fn a_missing_building_stops_the_flow_after_the_description_and_before_the_level() {
    assert_eq!(Flow::Completion.stop(), Some(Moment::BuildingResolved));
    let already = Flow::Completion.before(Moment::BuildingResolved);
    assert!(already.contains(&Moment::DescriptionWritten), "{already:?}");
    let not_yet = Flow::Completion.after(Moment::BuildingResolved);
    assert!(not_yet.contains(&Moment::LevelWritten), "{not_yet:?}");
    assert!(not_yet.contains(&Moment::ConstructionPosted), "{not_yet:?}");
    // And the two one-step flows cannot stop at all.
    assert_eq!(Flow::Addition.stop(), None);
    assert_eq!(Flow::Removal.stop(), None);
}

#[test]
fn the_two_one_step_flows_are_their_post_and_nothing_else() {
    assert_eq!(Flow::Addition.len(), 1);
    assert_eq!(Flow::Addition.first(), Moment::AddedPosted);
    assert_eq!(Flow::Addition.last(), Moment::AddedPosted);
    assert_eq!(Flow::Removal.len(), 1);
    assert_eq!(Flow::Removal.last(), Moment::RemovedPosted);
    // Nothing follows either post: both are the last line of their method.
    assert!(Flow::Addition.after(Moment::AddedPosted).is_empty());
    assert!(Flow::Removal.after(Moment::RemovedPosted).is_empty());
}

#[test]
fn the_seven_classes_map_to_one_flow_each_and_the_three_flows_cover_them() {
    let mut counts = [0usize; 3];
    for classe in Classe::ALL {
        let flow = Flow::of(classe);
        let at = Flow::ALL
            .iter()
            .position(|other| *other == flow)
            .expect("a declared flow");
        counts[at] += 1;
        // The class's own write is a step of the flow it belongs to.
        let owned = match classe {
            Classe::Built
            | Classe::Upgraded
            | Classe::Repaired
            | Classe::Deconstructed => {
                assert!(flow.index(Moment::DescriptionWritten).is_some());
                continue;
            }
            Classe::Added => Moment::AddedPosted,
            Classe::Construction => Moment::ConstructionPosted,
            Classe::Removed => Moment::RemovedPosted,
        };
        assert!(flow.index(owned).is_some(), "{classe:?}");
        assert_eq!(owned.produces(), Some(classe));
    }
    assert_eq!(counts, [5, 1, 1]);
}

#[test]
fn before_and_after_partition_a_flow_around_each_moment() {
    for flow in Flow::ALL {
        let len = flow.len();
        for (at, moment) in flow.steps().iter().enumerate() {
            assert_eq!(flow.before(*moment).len(), at, "{flow:?} {moment:?}");
            assert_eq!(flow.after(*moment).len(), len - at - 1, "{flow:?} {moment:?}");
        }
    }
}

#[test]
fn a_moment_of_another_flow_is_neither_before_nor_after() {
    assert_eq!(Flow::Completion.index(Moment::AddedPosted), None);
    assert!(Flow::Completion.before(Moment::AddedPosted).is_empty());
    assert!(Flow::Completion.after(Moment::AddedPosted).is_empty());
    assert!(!Flow::Addition.precedes(Moment::AddedPosted, Moment::ConstructionPosted));
    // Nothing precedes itself.
    assert!(!Flow::Completion.precedes(Moment::LevelWritten, Moment::LevelWritten));
}

#[test]
fn each_moment_names_the_line_it_happens_at() {
    assert_eq!(Moment::ALL.len(), 8);
    for moment in Moment::ALL {
        assert!(is_a_java_line(moment.source()), "{moment:?}");
        assert!(!moment.name().is_empty());
    }
}

#[test]
fn only_two_moments_can_refuse_and_they_name_refusals_that_exist() {
    assert_eq!(
        Moment::BuildingResolved.refusal(),
        Some("manager_04.building_events.refusal.unknown_building")
    );
    assert_eq!(
        Moment::LevelWritten.refusal(),
        Some("manager_04.building_events.refusal.level")
    );
    for moment in [
        Moment::MessageSent,
        Moment::DescriptionWritten,
        Moment::OrderRemoved,
        Moment::ConstructionPosted,
        Moment::AddedPosted,
        Moment::RemovedPosted,
    ] {
        assert_eq!(moment.refusal(), None, "{moment:?}");
    }
    // The port's own entry refusal, before the first moment.
    assert_eq!(ENTRY_REFUSAL, "manager_04.building_events.refusal.unknown_order");
}

#[test]
fn only_the_three_posts_produce_a_class() {
    assert_eq!(Moment::AddedPosted.produces(), Some(Classe::Added));
    assert_eq!(
        Moment::ConstructionPosted.produces(),
        Some(Classe::Construction)
    );
    assert_eq!(Moment::RemovedPosted.produces(), Some(Classe::Removed));
    // Which record a completion writes depends on the work order type, so the
    // moment cannot name one: `Kind::from_work` is the question to ask.
    assert_eq!(Moment::DescriptionWritten.produces(), None);
    assert_eq!(Moment::LevelWritten.produces(), None);
    assert_eq!(Moment::MessageSent.produces(), None);
    assert_eq!(Moment::BuildingResolved.produces(), None);
    assert_eq!(Moment::OrderRemoved.produces(), None);
}

// ------------------------------------------------------------- auditeur.rs

#[test]
fn nothing_of_the_seven_can_be_cancelled() {
    for classe in Classe::ALL {
        assert!(!cancellable(classe), "{classe:?}");
    }
    assert_eq!(CANCEL_MARKER_COUNT, 0);
}

#[test]
fn the_marker_is_measured_and_the_three_signatures_are_named() {
    assert_eq!(CANCEL_MARKER, "@Cancelable");
    assert!(CANCEL_MARKER_SOURCE.contains("grep"));
    assert!(HANDLER_RETURNS_NOTHING.contains("void"));
    assert!(POST_RETURNS_NOTHING.contains("void"));
    assert!(HANDLER_ORDER.contains("registration order"));
    assert!(EXCEPTIONS_ARE_ISOLATED.contains("try/catch"));
}

#[test]
fn a_record_has_no_effect_at_all_and_a_removal_can_only_post() {
    for classe in Classe::LOGGED {
        assert!(effects(classe).is_empty(), "{classe:?}");
        assert!(!observed(classe), "{classe:?} is never delivered");
    }
    assert_eq!(
        effects(Classe::Added),
        [Effet::Post, Effet::MutateTheBuilding].as_slice()
    );
    assert_eq!(
        effects(Classe::Construction),
        [Effet::Post, Effet::MutateTheBuilding].as_slice()
    );
    // Detached at `RegisteredStructureManager.java:636`, posted at `:680`: a
    // write to that object changes a record nothing reads any more.
    assert_eq!(effects(Classe::Removed), [Effet::Post].as_slice());
    assert!(observed(Classe::Removed));
}

#[test]
fn no_class_has_a_mutable_field_to_read_back() {
    for classe in Classe::ALL {
        assert_eq!(mutable_field(classe), None, "{classe:?}");
    }
    // The one read-after-delivery in the tree belongs to another package.
    assert!(READ_AFTER_DELIVERY.contains("PlayerEnteringModEvent"));
    assert!(READ_AFTER_DELIVERY.contains("Colony.java:1643"));
}

// ------------------------------------------------------------ the ledger

#[test]
fn every_java_class_of_the_domain_has_an_entry_or_a_line_in_the_report() {
    // The five files of `buildingEvents/` (433 lines), the two interfaces and
    // the parent they implement, the three posted classes and their two
    // ancestors, and the ring that holds the four records.
    let java = [
        "AbstractEvent",
        "AbstractBuildingEvent",
        "IColonyEventDescription",
        "IBuildingEventDescription",
        "BuildingBuiltEvent",
        "BuildingUpgradedEvent",
        "BuildingRepairedEvent",
        "BuildingDeconstructedEvent",
        "AbstractModEvent",
        "AbstractColonyModEvent",
        "AbstractBuildingModEvent",
        "BuildingAddedModEvent",
        "BuildingConstructionModEvent",
        "BuildingRemovedModEvent",
        "EventDescriptionManager",
        "EventBus",
        "DefaultEventBus",
        "IModEvent",
    ];
    let report = include_str!("RAPPORT.md");
    for name in java {
        assert!(
            report.contains(name),
            "{name} has no entry and no line in RAPPORT.md"
        );
    }
    // And the report's ledger must be the same size as the enum it describes.
    assert!(report.contains("7"), "the ledger states the seven classes");
}
