//! What every pane of a hut screen holds — or the named reason it holds
//! nothing yet.
//!
//! Java reference: the BlockUI XML lays the panes out and the window class fills
//! them by id (`AbstractBuildingMainWindow.java:171-176` for the title,
//! `AbstractWindowWorkerModuleBuilding.java:162-203` for the worker list,
//! `WindowHutLiving.java:87-108` for a home). [`crate::ui::field`] says *which*
//! pane holds what and *where* the value comes from; this module is the other
//! half of that question, answered against what a click can actually read: the
//! colony's record of the building, and the hut's own saved compound.
//!
//! **Three panes can be filled, and the other nine kinds cannot.** A click can
//! read a building's name (`IBuildingView.getBuildingDisplayName`, `:82-87`), its
//! level (`AbstractBuildingMainWindow.java:174-175`) and a home's head count
//! (`WindowHutLiving.java:103-108`). Everything else on these screens is a
//! **building view**: a module's job and skills, the assigned citizens, the
//! requests in the task list, the work order being built, an advancement's
//! progress. This port has no client and no view, and the colony record holds
//! none of it — so a pane that would need one answers a [`Gap`], which is a
//! named absence, not a zero and not an empty string.
//!
//! **The two approximations, stated where they are made.**
//!
//! - The building's **name** is Java's *translation key*
//!   (`BuildingEntry.getTranslationKey`, `api/colony/buildings/registry/BuildingEntry.java:124-127`),
//!   because no custom name is saved anywhere: `WindowHutNameEntry` edits one the
//!   record does not hold (`MANQUANT.md` §1). Java appends the level into the
//!   same pane (`:174-175`), which is why `name` is two fields.
//! - A home's **occupancy** reads the hut's `hired` count (`src/hut.rs`), because
//!   the record does not say who lives where. Java counts `getResidents().size()`
//!   (`WindowHutLiving.java:105`); the port has one counter for both, which
//!   `MANQUANT.md` §3 says out loud.

use crate::building::Kind;
use crate::colony::Building as Record;
use crate::hut;
use crate::ui::{Field, Screen, Source, Value};

use super::HutClick;

/// A pane's value, as this port can produce it.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the three kinds of value a click can read
pub enum Shown {
    /// A translation key: Java's `getBuildingDisplayName` for a hut with no
    /// custom name (`IBuildingView.java:82-87`).
    NameKey(String),
    /// A finished building level, `0..=5` (`AbstractBuildingMainWindow.java:174-175`).
    Level(i32),
    /// "residents / places", or "workers / places" — the hut's single counter
    /// (`WindowHutLiving.java:103-108`).
    Occupancy { held: i32, places: i32 },
}

/// Why a pane has no value: the part of the model it reads is not in the port.
///
/// A variant is **not** a `lang` key and not a sentence: the client's strings live
/// in `assets/minecolonies/lang/`, which this module does not own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own closed set, one per missing source
pub enum Gap {
    /// A building view's module data, by module key (`Source::Module`).
    Module(&'static str),
    /// The colony's **live** half — its raids and its spawn points
    /// (`WindowBarracksBuilding.java:112-145`). The record holds neither.
    LiveColony,
    /// Who works here and who lives here (`Source::Citizen`): a citizen is an id
    /// and a name in the record (`src/colony/colonie.rs`), with no hut on it.
    Assignment,
    /// The colony's request manager (`WindowHutRequestTaskModule.java:63-117`).
    Requests,
    /// The work order being built, as the reserves tab reads it
    /// (`WindowBuilderResModule.java:118-121`); the colony's live orders are in
    /// the record, but no hut points at one.
    WorkOrder,
    /// An advancement's progress, which the client knows and the server's click
    /// does not (`WindowHutBuilderModule.java:55-63`).
    Advancement,
    /// The **client** player's own stacks (`Source::PlayerInventory`,
    /// `WindowBuilderResModule.java:76-97`): a server hook can read an inventory,
    /// but the tab that colours a row is not on any main screen.
    PlayerInventory,
    /// The delivery priority: neither the compound nor the record saves it
    /// (`AbstractBuildingContainer.java:122-125`).
    Priority,
    /// The building's custom name (`WindowHutNameEntry.java:46-76`).
    CustomName,
    /// An item icon, which this module reads no stack for.
    Icon,
    /// A pane of the hut's own compound that holds something the compound does
    /// not save: it carries a style, a level and a head count, nothing else.
    HutData,
}

impl Gap {
    /// A stable name, namespaced so it can never be mistaken for a sentence.
    pub fn name(self) -> &'static str {
        match self {
            Gap::Module(_) => "wire_click.gap.module",
            Gap::LiveColony => "wire_click.gap.colony_live_half",
            Gap::Assignment => "wire_click.gap.assignment",
            Gap::Requests => "wire_click.gap.requests",
            Gap::WorkOrder => "wire_click.gap.work_order",
            Gap::Advancement => "wire_click.gap.advancement",
            Gap::PlayerInventory => "wire_click.gap.player_inventory",
            Gap::Priority => "wire_click.gap.priority",
            Gap::CustomName => "wire_click.gap.custom_name",
            Gap::Icon => "wire_click.gap.icon",
            Gap::HutData => "wire_click.gap.hut_data",
        }
    }
}

/// One pane of a screen, filled or named as missing.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: this port's own value
pub struct Rendered {
    pub field: Field,
    pub shown: Result<Shown, Gap>,
}

impl Rendered {
    /// Whether the pane has a value a client could draw.
    pub fn is_shown(&self) -> bool {
        self.shown.is_ok()
    }
}

/// The translation key Java would translate for this building's name.
///
/// `BuildingEntry.getTranslationKey` is `"com." + namespace + ".building." +
/// path` (`BuildingEntry.java:124-127`), which for a kind of this port is
/// `com.minecolonies.building.<name>`.
pub fn display_key(kind: Kind) -> String {
    format!("com.minecolonies.building.{}", kind.name())
}

/// Every pane the screen declares, in its own order, each with its value or its
/// gap. **One entry per pane**, so a caller can compare lengths and never lose
/// one.
pub fn render(screen: &Screen, hut: &HutClick, record: &Record, kind: Kind) -> Vec<Rendered> {
    screen
        .fields
        .iter()
        .map(|field| Rendered {
            field: *field,
            shown: shown(field, hut, record, kind),
        })
        .collect()
}

/// What one pane holds, or why it holds nothing.
pub fn shown(field: &Field, hut: &HutClick, record: &Record, kind: Kind) -> Result<Shown, Gap> {
    // A row's panes belong to a row, and no row of these screens can be built
    // from the record: it stores citizens and buildings, not who is where.
    if field.is_row_pane() {
        return Err(gap_of(field));
    }
    match field.value {
        Value::Name => Ok(Shown::NameKey(display_key(kind))),
        // The **building's** level, not the block's: `getBuildingLevel()` is the
        // colony's fact, and a hut placed and not built is level 0
        // (`AbstractSchematicProvider.java:64`).
        Value::Level => Ok(Shown::Level(record.level)),
        Value::Occupancy => Ok(Shown::Occupancy {
            held: hut.state.hired,
            places: hut::capacity(hut.state.level),
        }),
        _ => Err(gap_of(field)),
    }
}

/// The gap a pane falls into, from the pair the pane declares.
pub fn gap_of(field: &Field) -> Gap {
    match (field.value, field.source) {
        // The two panes whose *kind* is the whole answer, whatever it reads.
        (Value::Priority, _) => Gap::Priority,
        (Value::Input, _) => Gap::CustomName,
        (Value::Icon, _) => Gap::Icon,
        (_, Source::Advancement) => Gap::Advancement,
        (_, Source::Request) => Gap::Requests,
        (_, Source::WorkOrder) => Gap::WorkOrder,
        (_, Source::PlayerInventory) => Gap::PlayerInventory,
        (_, Source::Module(key)) => Gap::Module(key),
        // The live colony: raids and spawn points on the barracks, the citizen
        // lists of the hire and assign windows.
        (_, Source::Colony) => Gap::LiveColony,
        (_, Source::Citizen) => Gap::Assignment,
        (_, Source::Hut) | (_, Source::Building) => Gap::HutData,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks;
    use crate::hut::{initial_data, state_of, with_hired, KEY_LEVEL};
    use crate::ui::screen::{HUT_INVENTORY_ID, HUT_LIVING_ID, HUT_NAME_ID, HUT_WORKER_ID, SCREENS};
    use mod_api::Tag;

    const AT: [i32; 3] = [4, 64, -2];

    fn hut(level: i32, hired: i32) -> HutClick {
        let mut data = initial_data();
        data.insert(KEY_LEVEL.into(), Tag::Int(level));
        data.extend(with_hired(hired));
        HutClick {
            at: AT,
            block: blocks::block_of(Kind::Builder).expect("the builder's block"),
            kind: Kind::Builder,
            state: state_of(&data),
        }
    }

    fn record(level: i32) -> Record {
        Record::new("minecolonies:builder", AT, level)
    }

    fn screen(id: &str) -> &'static Screen {
        SCREENS
            .iter()
            .copied()
            .find(|screen| screen.id == id)
            .unwrap_or_else(|| panic!("no screen {id}"))
    }

    #[test]
    fn the_name_pane_reads_the_building_types_translation_key() {
        let pane = screen(HUT_WORKER_ID).field("name").expect("the title pane");
        assert_eq!(
            shown(&pane, &hut(1, 0), &record(3), Kind::Builder),
            Ok(Shown::NameKey(
                "com.minecolonies.building.builder".to_owned()
            ))
        );
        // Java's key, not the block's: `block.minecolonies.blockhutbuilder` is the
        // block's own name and a different string.
        assert_ne!(display_key(Kind::Builder), "block.minecolonies.blockhutbuilder");
        assert_eq!(display_key(Kind::TownHall), "com.minecolonies.building.townhall");
    }

    #[test]
    fn the_level_pane_reads_the_records_level_and_not_the_compounds() {
        let pane = screen(HUT_WORKER_ID).field("name").expect("the title pane");
        // The second write on that pane is the level; the compound says 3.
        let level_pane = screen(HUT_WORKER_ID)
            .fields
            .iter()
            .filter(|field| field.id == "name")
            .nth(1)
            .copied()
            .expect("the level write");
        assert_eq!(pane.value, Value::Name);
        assert_eq!(level_pane.value, Value::Level);
        assert_eq!(
            shown(&level_pane, &hut(3, 0), &record(0), Kind::Builder),
            Ok(Shown::Level(0)),
            "a hut placed and not built is level 0, whatever its compound says"
        );
    }

    #[test]
    fn the_worker_list_and_its_rows_are_two_different_named_gaps() {
        let list = screen(HUT_WORKER_ID).field("workers").expect("the list");
        let row = screen(HUT_WORKER_ID)
            .field("workerName")
            .expect("the row's name pane");
        let click = hut(1, 0);
        assert_eq!(
            shown(&list, &click, &record(1), Kind::Builder),
            Err(Gap::Module("worker"))
        );
        assert_eq!(shown(&row, &click, &record(1), Kind::Builder), Err(Gap::Assignment));
        assert_eq!(Gap::Module("worker").name(), "wire_click.gap.module");
        assert_eq!(Gap::Assignment.name(), "wire_click.gap.assignment");
    }

    #[test]
    fn the_priority_pane_names_a_value_nothing_saves() {
        let pane = screen(HUT_WORKER_ID).field("prioValue").expect("the priority");
        assert_eq!(
            shown(&pane, &hut(2, 1), &record(2), Kind::Farmer),
            Err(Gap::Priority)
        );
        // Not a zero: `PriorityText::Never` would print "never", which is a claim.
        assert_eq!(Gap::Priority.name(), "wire_click.gap.priority");
    }

    #[test]
    fn a_home_counts_its_occupancy_from_the_huts_head_count() {
        let pane = screen(HUT_LIVING_ID)
            .field("assignedlabel")
            .expect("the occupancy pane");
        assert_eq!(
            shown(&pane, &hut(3, 2), &record(3), Kind::Residence),
            Ok(Shown::Occupancy {
                held: 2,
                places: 3
            })
        );
    }

    #[test]
    fn every_pane_of_every_screen_answers_one_entry_with_a_named_gap() {
        for screen in SCREENS {
            let rendered = render(screen, &hut(2, 1), &record(2), Kind::Builder);
            assert_eq!(
                rendered.len(),
                screen.fields.len(),
                "{} lost a pane",
                screen.id
            );
            for entry in &rendered {
                if let Err(gap) = &entry.shown {
                    assert!(
                        gap.name().starts_with("wire_click.gap."),
                        "{}'s {} pane answers {}",
                        screen.id,
                        entry.field.id,
                        gap.name()
                    );
                }
            }
            // The three value panes of this port are exactly the three `Shown`
            // variants, and no screen shows one twice by accident.
            let shown: Vec<&Field> = rendered
                .iter()
                .filter(|entry| entry.is_shown())
                .map(|entry| &entry.field)
                .collect();
            for field in shown {
                assert!(
                    matches!(
                        field.value,
                        Value::Name | Value::Level | Value::Occupancy
                    ),
                    "{}'s {} pane is filled with {:?}",
                    screen.id,
                    field.id,
                    field.value
                );
            }
        }
    }

    #[test]
    fn an_input_pane_and_an_icon_pane_are_two_different_gaps() {
        // The rename window's field, and the all-inventory list's per-row icon.
        let input = screen(HUT_NAME_ID).field("name").expect("the rename field");
        assert_eq!(input.value, Value::Input);
        assert_eq!(
            shown(&input, &hut(1, 0), &record(1), Kind::Builder),
            Err(Gap::CustomName),
            "no custom name is saved, so the field starts empty rather than made up"
        );
        let icon = screen(HUT_INVENTORY_ID)
            .fields
            .iter()
            .find(|field| field.value == Value::Icon)
            .expect("the all-inventory list's icon");
        assert!(icon.is_row_pane());
        assert_eq!(
            shown(icon, &hut(1, 0), &record(1), Kind::Builder),
            Err(Gap::Icon)
        );
        assert_ne!(Gap::Icon.name(), Gap::CustomName.name());
    }
}
