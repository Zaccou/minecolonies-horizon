//! 32 tests over the table, the three orders, and every refusal.
//!
//! The count against `IMinecoloniesAPI.java` (33 methods), the registry set against
//! `onRegistryNewRegistry` (19, in creation order), the default keys against the file
//! (13 `null`, 1 `classic`, 1 `knight` after two calls, 4 absent), the construction log
//! against `EXECUTION_ORDER`, and each refusal against the reason it exists for.

use std::collections::BTreeSet;

use mod_api::Identifier;

use super::api::{Api, Flavor, Handle, Proxy, Refusal};
use super::registries::{by_path, Default, FLAGS_SOURCE, ID_RANGE, MODIFIABLE, REGISTRIES, SAVING};
use super::slot::{entry, Raccord, Role, Slot, ENTRIES, EXECUTION_ORDER, FIELDS, MOD_ID};

fn registry_paths() -> Vec<&'static str> {
    ENTRIES
        .iter()
        .filter(|row| row.raccord == Raccord::Held(Role::Registry))
        .filter_map(|row| row.slot.registry_path())
        .collect()
}

// --- the table -------------------------------------------------------------

#[test]
fn the_interface_has_32_getters_and_one_method() {
    // `IMinecoloniesAPI.java:42-100` is 30 getters, `:102` the method, `:104`/`:106` two more.
    assert_eq!(Slot::ALL.len(), 33);
    let methods = ENTRIES.iter().filter(|row| row.raccord == Raccord::Method).count();
    assert_eq!(methods, 1, "onRegistryNewRegistry is the only method (:102)");
    assert_eq!(ENTRIES.len() - methods, 32);
}

#[test]
fn every_slot_has_its_row() {
    assert_eq!(ENTRIES.len(), Slot::ALL.len());
    for (index, slot) in Slot::ALL.iter().enumerate() {
        assert_eq!(ENTRIES[index].slot, *slot, "row {index} is out of order");
        assert_eq!(entry(*slot).slot, *slot, "lookup disagrees with the table");
    }
}

#[test]
fn no_two_slots_share_a_name() {
    let mut names = BTreeSet::new();
    for slot in Slot::ALL {
        let name = slot.name();
        assert!(!name.starts_with("get"), "{name} kept the Java `get`");
        assert!(names.insert(name), "two slots are named {name}");
    }
    assert_eq!(names.len(), 33);
}

#[test]
fn every_row_cites_a_java_file_and_line() {
    for row in ENTRIES.iter() {
        assert!(row.java.contains("IMinecoloniesAPI.java:"), "{}", row.slot.name());
        assert!(row.java.contains("CommonMinecoloniesAPIImpl.java:"), "{}", row.slot.name());
    }
}

#[test]
fn nineteen_registry_slots_and_they_are_the_created_ones() {
    let slots = registry_paths();
    assert_eq!(slots.len(), 19, "onRegistryNewRegistry creates 19 (:209-325)");
    let mut a = slots;
    a.sort_unstable();
    let mut b: Vec<&str> = REGISTRIES.iter().map(|row| row.path).collect();
    b.sort_unstable();
    assert_eq!(a, b, "a name exists on one side only");
}

#[test]
fn the_two_registry_orders_really_differ() {
    // The interface exposes equipment last (`:104`); the creation starts with it (`:209`).
    let interface = registry_paths();
    let creation: Vec<&str> = REGISTRIES.iter().map(|row| row.path).collect();
    assert_ne!(interface, creation);
    assert_eq!(creation[0], "equipmenttypes");
    assert_eq!(interface[interface.len() - 1], "equipmenttypes");
}

#[test]
fn every_registry_slot_finds_its_spec() {
    for slot in Slot::ALL {
        assert_eq!(slot.registry().is_some(), slot.registry_path().is_some(), "{}", slot.name());
    }
}

#[test]
fn the_client_only_slot_is_the_one_java_returns_null_for() {
    let nulls: Vec<Slot> = ENTRIES
        .iter()
        .filter(|row| matches!(row.raccord, Raccord::NullsOnServer(_)))
        .map(|row| row.slot)
        .collect();
    assert_eq!(nulls, vec![Slot::ModelTypeRegistry]);
    let row = entry(Slot::ModelTypeRegistry);
    assert!(row.java.contains(":167"));
    assert!(row.java.contains("ClientMinecoloniesAPIImpl.java:9"));
    assert_eq!(row.raccord, Raccord::NullsOnServer("crate::registries"));
}

#[test]
fn every_missing_slot_names_its_section() {
    let mut sections = BTreeSet::new();
    for row in ENTRIES.iter() {
        if let Raccord::Missing(reason) = row.raccord {
            assert!(reason.starts_with("M-"), "{}", row.slot.name());
            assert!(reason.len() > 40, "{} says nothing", row.slot.name());
            assert!(sections.insert(&reason[..3]), "two slots share {}", &reason[..3]);
        }
    }
    assert_eq!(sections.len(), 2, "two slots are not ported: M-1 and M-2");
}

#[test]
fn every_ported_slot_names_a_crate_module() {
    let mut modules = BTreeSet::new();
    for row in ENTRIES.iter() {
        if let Raccord::Ported(module) = row.raccord {
            assert!(module.starts_with("crate::"), "{}", row.slot.name());
            modules.insert(module);
        }
    }
    let expected: BTreeSet<&str> = [
        "crate::colony_modules",
        "crate::jobs",
        "crate::manager_01",
        "crate::manager_02",
        "crate::registries",
        "crate::util::furnace",
    ]
    .into_iter()
    .collect();
    assert_eq!(modules, expected);
}

// --- the registries --------------------------------------------------------

#[test]
fn the_registry_table_is_the_java_creation_order() {
    let expected = [
        "equipmenttypes",
        "buildings",
        "buildingextensions",
        "jobs",
        "guardtypes",
        "interactionresponsehandlers",
        "colonyeventtypes",
        "colonyeventdesctypes",
        "craftingtypes",
        "recipetypeentries",
        "researchrequirementtypes",
        "researcheffecttypes",
        "researchcosttypes",
        "questobjectives",
        "questrewards",
        "questtriggers",
        "questanswerresults",
        "happinessfactortypes",
        "happinessfunction",
    ];
    let found: Vec<&str> = REGISTRIES.iter().map(|row| row.path).collect();
    assert_eq!(found, expected.to_vec());
}

#[test]
fn thirteen_null_keys_one_classic_one_knight_and_four_none() {
    let count = |wanted: Default| REGISTRIES.iter().filter(|row| row.default == wanted).count();
    assert_eq!(count(Default::Null), 13);
    assert_eq!(count(Default::Classic), 1);
    assert_eq!(count(Default::Knight), 1);
    assert_eq!(count(Default::None), 4);
    assert_eq!(REGISTRIES.len(), 19);
}

#[test]
fn guardtypes_keeps_its_second_default_key() {
    // `:239` sets `null`, `:242` overwrites it with `ModGuardTypes.KNIGHT_ID`.
    let guard = by_path("guardtypes").expect("created at :237-244");
    assert_eq!(guard.default, Default::Knight);
    assert_eq!(guard.default.id(), Some("minecolonies:knight"));
    assert!(guard.source.contains(":239") && guard.source.contains(":242"));
    assert_eq!(by_path("recipetypeentries").map(|row| row.default), Some(Default::Classic));
}

#[test]
fn every_default_key_is_a_minecolonies_identifier() {
    for row in REGISTRIES.iter() {
        if let Some(key) = row.default.id() {
            let id = Identifier::parse_namespaced(key).unwrap_or_else(|| panic!("{}: {key}", row.path));
            assert_eq!(id.namespace(), MOD_ID, "{}", row.path);
        }
    }
}

#[test]
fn every_registry_name_is_a_valid_resource_location() {
    // `new ResourceLocation(Constants.MOD_ID, "…")` throws on an invalid path.
    for row in REGISTRIES.iter() {
        let id = Identifier::from_parts(MOD_ID, row.path).unwrap_or_else(|error| panic!("{}: {error}", row.path));
        assert_eq!(id.path(), row.path);
        assert!(row.source.contains(".java:"), "{} has no source", row.path);
    }
}

#[test]
fn saving_is_off_and_the_id_range_is_java_s() {
    assert!(!SAVING);
    assert!(MODIFIABLE);
    assert_eq!(ID_RANGE, (0, 2_147_483_646));
    assert_eq!(ID_RANGE.1, i32::MAX - 1);
    assert!(FLAGS_SOURCE.contains(":212-214"));
}

// --- the construction order ------------------------------------------------

#[test]
fn an_api_is_built_in_the_java_order() {
    let api = Api::common();
    let expected: Vec<&'static str> = EXECUTION_ORDER.iter().take(10).copied().collect();
    assert_eq!(api.steps().to_vec(), expected);
    assert_eq!(api.flavor(), Flavor::Common);
    assert!(!api.registries_created());
}

#[test]
fn the_static_tree_comes_before_the_first_field() {
    // `:70` is a `static`: it exists before the first `new`, whatever the line order.
    assert_eq!(EXECUTION_ORDER[0], "globalResearchTree");
    assert_eq!(FIELDS.len(), 10);
    let statics: Vec<&str> = FIELDS.iter().filter(|f| f.statique).map(|f| f.name).collect();
    assert_eq!(statics, vec!["globalResearchTree"]);
    assert!(FIELDS[8].java.contains(":70"));
    let fields: Vec<&str> = FIELDS.iter().filter(|f| !f.statique).map(|f| f.name).collect();
    let expected: Vec<&'static str> = EXECUTION_ORDER.iter().skip(1).take(9).copied().collect();
    assert_eq!(fields, expected);
    assert_eq!((fields[0], fields[8]), ("colonyManager", "eventBus"));
}

#[test]
fn the_registry_creation_is_the_last_step() {
    let mut proxy = Proxy::new();
    proxy.set_api_instance(Api::common()).expect("first write");
    assert_eq!(proxy.api().map(|api| api.steps().len()), Ok(11));
    assert_eq!(proxy.api().map(|api| api.steps()[10]), Ok("setApiInstance"));
    let created = proxy.api_mut().and_then(|api| api.on_registry_new_registry()).expect("19 valid names");
    assert_eq!(created, 19);
    let steps: Result<Vec<&'static str>, Refusal> = proxy.api().map(|api| api.steps().to_vec());
    assert_eq!(steps, Ok(EXECUTION_ORDER.to_vec()));
}

// --- what the object answers, and what it refuses --------------------------

#[test]
fn every_held_slot_hands_its_value() {
    let api = Api::common();
    match api.handle(Slot::ColonyManager) {
        Ok(Handle::Colonies(manager)) => assert!(manager.is_empty()),
        _ => panic!("colonyManager is held"),
    }
    match api.handle(Slot::EventBus) {
        Ok(Handle::Events(_)) => {}
        _ => panic!("eventBus is held"),
    }
    match api.handle(Slot::GlobalResearchTree) {
        Ok(Handle::Research(tree)) => assert!(tree.len() > 200, "the 217-row table"),
        _ => panic!("globalResearchTree is held"),
    }
    assert!(api.research_tree().is_ok());
}

#[test]
fn a_registry_read_before_the_event_is_refused_by_name() {
    let api = Api::common();
    assert_eq!(api.handle(Slot::BuildingRegistry).err(), Some(Refusal::RegistryNotCreated { name: "buildings" }));
    assert_eq!(api.handle(Slot::JobRegistry).err(), Some(Refusal::RegistryNotCreated { name: "jobs" }));
}

#[test]
fn creating_the_registries_opens_all_nineteen() {
    let mut api = Api::common();
    assert_eq!(api.on_registry_new_registry(), Ok(19));
    assert!(api.registries_created());
    for row in REGISTRIES.iter() {
        let slot = Slot::ALL.iter().copied().find(|slot| slot.registry_path() == Some(row.path));
        match slot.map(|slot| api.handle(slot)) {
            Some(Ok(Handle::Registry(spec))) => assert_eq!(spec.path, row.path),
            Some(Ok(_)) => panic!("{} is not a registry", row.path),
            Some(Err(refusal)) => panic!("{} is refused: {refusal}", row.path),
            None => panic!("{} has no slot", row.path),
        }
    }
}

#[test]
fn the_registries_cannot_be_created_twice() {
    let mut api = Api::common();
    assert_eq!(api.on_registry_new_registry(), Ok(19));
    assert_eq!(api.on_registry_new_registry(), Err(Refusal::RegistriesAlreadyCreated));
    assert!(api.handle(Slot::BuildingRegistry).is_ok(), "a refused second call changes nothing");
}

#[test]
fn the_model_registry_is_null_on_the_server() {
    assert_eq!(
        Api::common().handle(Slot::ModelTypeRegistry).err(),
        Some(Refusal::NullOnThisSide { slot: Slot::ModelTypeRegistry })
    );
    // On the client the same slot is answered, one module away (`ClientMinecoloniesAPIImpl.java:9`):
    // `crate::registries::model_type::on(Side)` refuses on the server and answers on the client,
    // which is the same rule as `CommonMinecoloniesAPIImpl.java:167`.
    assert_eq!(
        Api::client().handle(Slot::ModelTypeRegistry).err(),
        Some(Refusal::Elsewhere { slot: Slot::ModelTypeRegistry, module: "crate::registries" })
    );
}

#[test]
fn a_missing_slot_is_refused_with_its_reason() {
    match Api::common().handle(Slot::MobAIRegistry) {
        Err(Refusal::NotPorted { slot, reason }) => {
            assert_eq!(slot, Slot::MobAIRegistry);
            assert!(reason.starts_with("M-1"));
        }
        _ => panic!("mobAIRegistry is not ported"),
    }
    match Api::common().handle(Slot::Config) {
        Err(Refusal::NotPorted { reason, .. }) => assert!(reason.starts_with("M-2")),
        _ => panic!("config is not ported"),
    }
}

#[test]
fn a_ported_slot_points_at_its_module() {
    let pairs = [
        (Slot::CitizenDataManager, "crate::manager_01"),
        (Slot::BuildingDataManager, "crate::manager_02"),
        (Slot::GuardTypeDataManager, "crate::manager_02"),
        (Slot::JobDataManager, "crate::jobs"),
        (Slot::FurnaceRecipes, "crate::util::furnace"),
        (Slot::InteractionResponseHandlerDataManager, "crate::colony_modules"),
        (Slot::PathNavigateRegistry, "crate::registries"),
    ];
    for (slot, module) in pairs {
        assert_eq!(Api::common().handle(slot).err(), Some(Refusal::Elsewhere { slot, module }));
    }
}

#[test]
fn the_absents_are_thirty_then_eleven() {
    let mut api = Api::common();
    assert_eq!(api.absents().len(), 30, "33 slots minus the three held values");
    assert_eq!(api.on_registry_new_registry(), Ok(19));
    let left: Vec<Slot> = api.absents().into_iter().map(|(slot, _)| slot).collect();
    assert_eq!(
        left,
        vec![
            Slot::CitizenDataManager,
            Slot::MobAIRegistry,
            Slot::PathNavigateRegistry,
            Slot::BuildingDataManager,
            Slot::JobDataManager,
            Slot::GuardTypeDataManager,
            Slot::ModelTypeRegistry,
            Slot::Config,
            Slot::FurnaceRecipes,
            Slot::InteractionResponseHandlerDataManager,
            Slot::OnRegistryNewRegistry,
        ]
    );
}

#[test]
fn a_method_slot_is_not_a_value() {
    assert_eq!(
        Api::common().handle(Slot::OnRegistryNewRegistry).err(),
        Some(Refusal::NotAValue { slot: Slot::OnRegistryNewRegistry })
    );
}

// --- the proxy -------------------------------------------------------------

#[test]
fn the_proxy_refuses_every_slot_before_set_api_instance() {
    let mut proxy = Proxy::new();
    assert!(!proxy.is_initialised());
    assert_eq!(proxy.api_mut().err(), Some(Refusal::NotInitialised));
    for slot in Slot::ALL {
        assert_eq!(
            proxy.handle(*slot).err(),
            Some(Refusal::NotInitialised),
            "{} before setApiInstance",
            slot.name()
        );
    }
}

#[test]
fn the_proxy_refuses_a_second_instance() {
    let mut proxy = Proxy::new();
    assert_eq!(proxy.set_api_instance(Api::common()), Ok(()));
    assert_eq!(proxy.set_api_instance(Api::client()), Err(Refusal::AlreadyInitialised));
    // The first object is still the one handed out (`MinecoloniesAPIProxy.java:49-52`).
    assert_eq!(proxy.api().map(|api| api.flavor()), Ok(Flavor::Common));
}

#[test]
fn the_client_object_answers_like_the_common_one_elsewhere() {
    let client = Api::client();
    assert_eq!((client.flavor().name(), client.flavor().java()), ("ClientMinecoloniesAPIImpl", "core/MineColonies.java:171"));
    assert!(matches!(client.handle(Slot::ColonyManager), Ok(Handle::Colonies(_))));
    assert_eq!(
        client.handle(Slot::BuildingRegistry).err(),
        Some(Refusal::RegistryNotCreated { name: "buildings" })
    );
}

#[test]
fn every_refusal_has_its_own_code() {
    let all = [
        Refusal::NotInitialised,
        Refusal::AlreadyInitialised,
        Refusal::RegistryNotCreated { name: "jobs" },
        Refusal::RegistriesAlreadyCreated,
        Refusal::BadRegistryName { name: "jobs", detail: "invalid identifier path".to_owned() },
        Refusal::BadDefaultKey { name: "jobs", key: "other:null" },
        Refusal::ResearchTree { error: crate::research::LoadError::FieldCount { row: 1, found: 3 } },
        Refusal::NullOnThisSide { slot: Slot::ModelTypeRegistry },
        Refusal::NotPorted { slot: Slot::Config, reason: "M-2" },
        Refusal::Elsewhere { slot: Slot::JobDataManager, module: "crate::jobs" },
        Refusal::NotAValue { slot: Slot::OnRegistryNewRegistry },
    ];
    let mut codes = BTreeSet::new();
    for refusal in all.iter() {
        let code = refusal.code();
        assert!(codes.insert(code), "two refusals share {code}");
        assert!(refusal.to_string().starts_with(code), "{code} does not open its own message");
    }
    assert_eq!(codes.len(), 11);
}
