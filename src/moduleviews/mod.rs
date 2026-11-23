//! The **module views**: what one module of a hut hands the outside — its values,
//! its bounds, what it accepts and what it refuses.
//!
//! Java reference: `core/colony/buildings/moduleviews/` — **35 files, 3 022 lines**,
//! read line by line. A view is the client half of a module: the server module
//! keeps the truth, and `serializeToView` (`AbstractBuildingModule.writeToBuf`)
//! hands the window a copy. Ninety per cent of a view is therefore a
//! `FriendlyByteBuf` read, a `BOWindow` and a `lang` key, and none of the three
//! exists here.
//!
//! **Why a server-side port ports any of it.** Eighteen of the 35 are carried by
//! this module, and each one carries a rule Java wrote *only* in the view — a rule
//! has no side:
//!
//! | Rule the view owns | Where | Carried by |
//! | --- | --- | --- |
//! | a warehouse takes **two couriers per level** | `CourierAssignmentModuleView.java:116-119` | [`assignment`] |
//! | a miner takes **one**, whatever the level | `MinerAssignmentModuleView.java:116-119` | [`assignment`] |
//! | a citizen may be taken **from a school** and from nowhere else | `WorkerBuildingModuleView.java:155-162` | [`assignment::may_assign_worker`] |
//! | a pupil must be a child, and unassigned | `PupilBuildingModuleView.java:11-14` | [`assignment`] |
//! | a squire may only replace its own trade | `KnightSquireBuildingModuleView.java:12-15`, `ArcherSquireModuleView.java:12-15` | [`assignment`] |
//! | a filtered list **keeps duplicates** and lets the first one go | `ItemListModuleView.java:71-95` | [`lists::FilterList`] |
//! | clearing an entity list sends nothing; clearing an item list asks the server to reset | `EntityListModuleView.java:98-99` against `ItemListModuleView.java:115-120` | [`lists::Clear`] |
//! | a graveyard counts its **named** graves, plot by plot | `GraveyardManagementModuleView.java:139-150` | [`lists::Graveyard`] |
//! | the field list puts taken fields first, then by squared distance, and warns at the bound | `FieldsModuleView.java:180-237` | [`lists::Fields`] |
//! | the tab that lists work reads **every** worker module of the hut | `CrafterRequestTaskModuleView.java:19-29` | [`tasks`] |
//! | five views override the page rule: three hide it, one asks a research, one a flag | `Worker/Living/TownHallSettings/ExpeditionLog/Crafting` | [`panels`] |
//! | the warehouse's storage counter has no ceiling anywhere | `WarehouseOptionsModuleView.java:52-55` | [`panels::StorageUpgrade`] |
//! | a hut hands out one of three fixed sceptres | `BuildingModules.java:164`, `:478`, `:587` | [`panels::TOOLS`] |
//!
//! | File | Question |
//! | --- | --- |
//! | `assignment` | who may sit in a module, how many seats, and when it is full |
//! | `lists` | the two filterable lists, the graveyard's plots, and the field list's order |
//! | `tasks` | what a task tab lists, and which queues feed it |
//! | `panels` | what a module adds to the hut's window: a page, a counter, a tool |
//!
//! **What is *not* here, and this is the point of [`CLASSES`].** Thirteen of the
//! 35 views are already ported elsewhere in the crate — the assignment window
//! (`crate::ui_window_03`), the recipe list (`crate::ui_window_12`), the builder's
//! progress (`crate::ui_window_11`), the settings page (`crate::ui_window_16`),
//! the statistics panel (`crate::ui_window_13`), the stock list
//! (`crate::ui_window_05`), the living house (`crate::ui_window_10`), the flower
//! filter (`crate::colony_buildings::rules`), the *count* a plantation puts on its
//! fields (`crate::plantation_specific::field`) — the list and its order are here —
//! the work-order list (`crate::workorders_view`), the enchanter's stations
//! (`crate::ai_work_12`), and the restaurant menu's number
//! (`crate::colony_buildings::capacity`). This module does not write a second copy
//! of any of them: `CLASSES` names where each one went, and the test below holds
//! the table to the 35 files and 3 022 lines counted in the Java tree.
//!
//! **Nothing here throws on a value, so there is no `Refusal` in this module.**
//! Every rule below answers the way Java does — a `boolean` — and the
//! three views that *do* throw (`CraftingModuleView.removeRecipe/toggle/switchOrder`,
//! `MinerLevelManagementModuleView.doesWorkOrderExist`) are already ported with a
//! named refusal in `crate::ui_window_12::refusal`. A refusal invented here would
//! be a second vocabulary for an answer Java has already given.
//!
//! **No host call, no packet, no window.** Nothing in this module reads a world,
//! a clock or a buffer: a wasm mod has none of the three, and every rule below is
//! a function of numbers, ids and strings. The `serializeToView` half — the
//! field order of the 35 packets — is `MANQUANT.md` §1, because the port has no
//! second side to send to.

pub mod assignment;
pub mod lists;
pub mod panels;
pub mod tasks;

pub use assignment::{Around, Assignment, Hireable, Seen};
pub use lists::{Clear, Family, Field, Fields, FilterList, Graveyard};
pub use panels::{Expedition, PAGE_RULES, StorageUpgrade, TOOLS, Visibility, page_visible, tool};
pub use tasks::{Feed, JobView, ViewClass, Worker, gather};

/// Where one Java class of `moduleviews/` ended up.
///
/// The value is a **claim about the crate**, not a note: `Here` names an item of
/// this module, `Elsewhere` a module and a file, and the test at the bottom of
/// this file checks that no class is silently dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: four outcomes for a file, and a fifth would be a lie
pub enum Ported {
    /// Ported by this module, as the named item.
    Here(&'static str),
    /// Ported by another module of the crate: `(module, file)`.
    Elsewhere(&'static str, &'static str),
    /// The class is a `getWindow()` and an icon: it holds no value and states no
    /// rule, so there is nothing to port. The window itself is in
    /// `crate::client_gui::modules`.
    Window,
    /// Not portable, and why — the gap is in `MANQUANT.md`.
    Missing(&'static str),
}

/// One class of `moduleviews/`: its path, its counted length, and where it lives.
pub struct ClassEntry {
    /// The file name, as `ls` prints it.
    pub java: &'static str,
    /// Lines counted with `wc -l` on the Java tree.
    pub lines: usize,
    pub ported: Ported,
}

/// The **35** classes, one line each, in `ls` order.
pub const CLASSES: &[ClassEntry] = &[
    ClassEntry { java: "ArcherSquireModuleView.java", lines: 16,
                 ported: Ported::Here("assignment::Assignment::ArcherSquire") },
    ClassEntry { java: "BuildingResourcesModuleView.java", lines: 141,
                 ported: Ported::Elsewhere("crate::ui_window_11", "builder") },
    ClassEntry { java: "BuildingStatisticsModuleView.java", lines: 56,
                 ported: Ported::Elsewhere("crate::ui_window_13", "stats") },
    ClassEntry { java: "ColonyConnectionModuleView.java", lines: 51, ported: Ported::Window },
    ClassEntry { java: "CombinedHiringLimitModuleView.java", lines: 16,
                 ported: Ported::Elsewhere("crate::ui_window_16", "stats") },
    ClassEntry { java: "CourierAssignmentModuleView.java", lines: 139,
                 ported: Ported::Here("assignment::Assignment::Courier") },
    ClassEntry { java: "CourierRequestTaskModuleView.java", lines: 33,
                 ported: Ported::Here("tasks::Feed::Couriers") },
    ClassEntry { java: "CrafterRequestTaskModuleView.java", lines: 33,
                 ported: Ported::Here("tasks::Feed::Crafters") },
    ClassEntry { java: "CraftingModuleView.java", lines: 303,
                 ported: Ported::Elsewhere("crate::ui_window_12", "recipes") },
    ClassEntry { java: "DOCraftingModuleView.java", lines: 36,
                 ported: Ported::Missing(
                     "the ingredient predicate is supplied by the module producer \
                      (a `Supplier<OptionalPredicate<ItemStack>>`), and the port has no \
                      registry to ask for it") },
    ClassEntry { java: "EnchanterStationsModuleView.java", lines: 88,
                 ported: Ported::Elsewhere("crate::ai_work_12", "facts") },
    ClassEntry { java: "EntityListModuleView.java", lines: 131,
                 ported: Ported::Here("lists::FilterList") },
    ClassEntry { java: "ExpeditionLogModuleView.java", lines: 71,
                 ported: Ported::Here("panels::Expedition") },
    ClassEntry { java: "FieldsModuleView.java", lines: 238,
                 ported: Ported::Here("lists::Fields") },
    ClassEntry { java: "FloristFlowerListModuleView.java", lines: 70,
                 ported: Ported::Elsewhere("crate::colony_buildings::rules", "Hut::may_filter_flower") },
    ClassEntry { java: "GraveyardManagementModuleView.java", lines: 151,
                 ported: Ported::Here("lists::Graveyard") },
    ClassEntry { java: "ItemListModuleView.java", lines: 152,
                 ported: Ported::Here("lists::FilterList") },
    ClassEntry { java: "KnightSquireBuildingModuleView.java", lines: 16,
                 ported: Ported::Here("assignment::Assignment::KnightSquire") },
    ClassEntry { java: "LivingBuildingModuleView.java", lines: 120,
                 ported: Ported::Elsewhere("crate::ui_window_10", "living") },
    ClassEntry { java: "MinerAssignmentModuleView.java", lines: 138,
                 ported: Ported::Here("assignment::Assignment::Miner") },
    ClassEntry { java: "MinerGuardAssignModuleView.java", lines: 43, ported: Ported::Window },
    ClassEntry { java: "MinerLevelManagementModuleView.java", lines: 116,
                 ported: Ported::Elsewhere("crate::ui_window_12", "miner") },
    ClassEntry { java: "MinimumStockModuleView.java", lines: 82,
                 ported: Ported::Elsewhere("crate::ui_window_05", "minstock") },
    ClassEntry { java: "PupilBuildingModuleView.java", lines: 15,
                 ported: Ported::Here("assignment::Assignment::Pupil") },
    ClassEntry { java: "RequestTaskModuleView.java", lines: 52,
                 ported: Ported::Here("tasks::Feed") },
    ClassEntry { java: "RestaurantMenuModuleView.java", lines: 75,
                 ported: Ported::Elsewhere("crate::colony_buildings::capacity", "MenuPerLevel") },
    ClassEntry { java: "SettingsModuleView.java", lines: 135,
                 ported: Ported::Elsewhere("crate::ui_window_16", "settings") },
    ClassEntry { java: "StudentBuildingModuleView.java", lines: 15,
                 ported: Ported::Here("assignment::Assignment::Student") },
    ClassEntry { java: "ToolModuleView.java", lines: 68, ported: Ported::Here("panels::TOOLS") },
    ClassEntry { java: "TownHallSettingsModuleView.java", lines: 16,
                 ported: Ported::Here("panels::Visibility::Never") },
    ClassEntry { java: "UniversityResearchModuleView.java", lines: 43, ported: Ported::Window },
    ClassEntry { java: "WarehouseOptionsModuleView.java", lines: 66,
                 ported: Ported::Here("panels::StorageUpgrade") },
    ClassEntry { java: "WarehouseRequestTaskModuleView.java", lines: 38,
                 ported: Ported::Here("tasks::Feed::Warehouse") },
    ClassEntry { java: "WorkOrderListModuleView.java", lines: 51,
                 ported: Ported::Elsewhere("crate::workorders_view", "mod") },
    ClassEntry { java: "WorkerBuildingModuleView.java", lines: 208,
                 ported: Ported::Elsewhere("crate::ui_window_03", "hire") },
];

/// How many of the 35 this module ports itself.
pub const PORTED_HERE: usize = 18;

/// How many are carried by another module of the crate.
pub const PORTED_ELSEWHERE: usize = 13;

#[cfg(test)]
mod tests {
    use super::*;

    /// The directory count: `ls moduleviews/ | wc -l`.
    const FILES: usize = 35;
    /// `wc -l moduleviews/*.java | tail -1`.
    const LINES: usize = 3022;

    #[test]
    fn the_table_is_the_whole_directory() {
        assert_eq!(CLASSES.len(), FILES);
        let total: usize = CLASSES.iter().map(|class| class.lines).sum();
        assert_eq!(total, LINES, "the 35 files add up to what wc -l counted");
        for class in CLASSES {
            assert!(class.java.ends_with(".java"), "{}", class.java);
        }
    }

    #[test]
    fn every_file_is_named_once() {
        for (index, class) in CLASSES.iter().enumerate() {
            for other in &CLASSES[index + 1..] {
                assert_ne!(class.java, other.java, "{} twice", class.java);
            }
        }
    }

    #[test]
    fn the_tally_of_where_things_went_holds() {
        let here = CLASSES
            .iter()
            .filter(|class| matches!(class.ported, Ported::Here(_)))
            .count();
        let elsewhere = CLASSES
            .iter()
            .filter(|class| matches!(class.ported, Ported::Elsewhere(..)))
            .count();
        let window = CLASSES
            .iter()
            .filter(|class| matches!(class.ported, Ported::Window))
            .count();
        let missing = CLASSES
            .iter()
            .filter(|class| matches!(class.ported, Ported::Missing(_)))
            .count();
        assert_eq!(here, PORTED_HERE);
        assert_eq!(elsewhere, PORTED_ELSEWHERE);
        assert_eq!(here + elsewhere + window + missing, FILES);
        // One file is not portable, and it is exactly the one whose rule is a
        // predicate handed in by a producer.
        assert_eq!(missing, 1);
        assert_eq!(window, 3, "connection, miner guards, university research");
    }

    #[test]
    fn a_class_ported_here_names_an_item_and_a_class_ported_elsewhere_a_module() {
        for class in CLASSES {
            match class.ported {
                Ported::Here(item) => {
                    assert!(item.contains("::"), "{}: {} is not module::Item", class.java, item)
                }
                Ported::Elsewhere(module, file) => {
                    assert!(!module.is_empty() && !file.is_empty(), "{}", class.java);
                    assert!(
                        module.starts_with("crate::") || module.starts_with("super::"),
                        "{}: {} is not a crate path",
                        class.java,
                        module
                    );
                }
                Ported::Missing(reason) => {
                    assert!(!reason.is_empty(), "{}: a gap needs its reason", class.java)
                }
                Ported::Window => {}
            }
        }
    }

    #[test]
    fn the_files_this_module_answers_for_are_the_18_it_claims() {
        // The five classes of the module doc's table, plus the thirteen around them:
        // each must be reachable through a `Here`, and no other file may be.
        let mine: Vec<&str> = CLASSES
            .iter()
            .filter(|class| matches!(class.ported, Ported::Here(_)))
            .map(|class| class.java)
            .collect();
        for expected in [
            "ArcherSquireModuleView.java",
            "CourierAssignmentModuleView.java",
            "CourierRequestTaskModuleView.java",
            "CrafterRequestTaskModuleView.java",
            "EntityListModuleView.java",
            "ExpeditionLogModuleView.java",
            "FieldsModuleView.java",
            "GraveyardManagementModuleView.java",
            "ItemListModuleView.java",
            "KnightSquireBuildingModuleView.java",
            "MinerAssignmentModuleView.java",
            "PupilBuildingModuleView.java",
            "RequestTaskModuleView.java",
            "StudentBuildingModuleView.java",
            "ToolModuleView.java",
            "TownHallSettingsModuleView.java",
            "WarehouseOptionsModuleView.java",
            "WarehouseRequestTaskModuleView.java",
        ] {
            assert!(mine.contains(&expected), "{expected} is not claimed by this module");
        }
        assert_eq!(mine.len(), PORTED_HERE);
    }
}
