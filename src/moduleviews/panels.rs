//! What a module adds to the hut's window: a page in the sidebar, a counter, a tool.
//!
//! Java reference: `TownHallSettingsModuleView.java` (16),
//! `ExpeditionLogModuleView.java` (71), `WarehouseOptionsModuleView.java` (66),
//! `ToolModuleView.java` (68), and — for the four views that never show a page —
//! the `isPageVisible()` overrides they add to `AbstractBuildingModuleView`.
//!
//! **A module shows a page unless it says otherwise.** `IBuildingModuleView.java:28`
//! declares `default boolean isPageVisible() { return true; }`, so the question of
//! this file is the list of exceptions, and there are **five** among the 35 classes:
//!
//! | View | Answer | Where |
//! | --- | --- | --- |
//! | `WorkerBuildingModuleView` | false | `:124-127` |
//! | `LivingBuildingModuleView` | false | `:104-105` |
//! | `TownHallSettingsModuleView` | false | `:15` |
//! | `ExpeditionLogModuleView` | the research is done | `:47-51` |
//! | `CraftingModuleView` | the flag the packet carried | `:179-183` |
//!
//! A sixth override exists and is **not** in that table: the miner's
//! `MinerLevelManagementModuleView.isPageVisible` (`:86-96`) hides the tab while a
//! quarrier holds a seat, and it is ported in `crate::ui_window_12::miner::visible`
//! with the window that needs it.
//!
//! **The town hall's settings page is never a tab.** `TownHallSettingsModuleView`
//! overrides the default to `false` (`:15`) and adds nothing else — the same five
//! settings are read from the town hall's own window. That is why the class is 16
//! lines and why a sidebar built from `isPageVisible()` has no entry for it.
//!
//! **`ToolModuleView` hands out an item chosen by the producer, not by the level.**
//! `new ToolModuleView(ModItems.scepterBeekeeper)` (`BuildingModules.java:164-165`),
//! `scepterLumberjack` (`:478-479`), `scepterGuard` (`:587-590`) — three modules,
//! three fixed items, and the view itself is a `final Item` and a getter
//! (`ToolModuleView.java:23-33`, `:64-67`). The item ids are the registry names the
//! initialiser writes (`ModItemsInitializer.java:249`, `:261`, `:264`).
//!
//! **`DOCraftingModuleView` is the one gap of the 35, and it is in `super::CLASSES`.**
//! It extends `CraftingModuleView` and adds one field: a
//! `Supplier<OptionalPredicate<ItemStack>>` handed in by the producer
//! (`:13-35`). The predicate decides which ingredients the architect's cutter
//! accepts, it lives in the *server* module's registry entry, and the port has no
//! registry call to ask for it — a placeholder would be a rule with no source.

use crate::colony_buildings::key::ModuleKey;

/// How a view answers `isPageVisible()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the default, two constants, and the two conditions Java tests
pub enum Visibility {
    /// No override: `true`, whatever the colony holds (`IBuildingModuleView.java:28`).
    Always,
    /// `return false;`.
    Never,
    /// A research effect is above zero. For the nether worker's log the effect is
    /// the one its entry names (`ExpeditionLogModule.java:46-52`), and the port takes
    /// the already-evaluated answer because `crate::research` owns the manager.
    Unlocked,
    /// A `boolean` the packet carried: `isVisible` in `CraftingModuleView`.
    Flag,
}

/// `page_visible(view)`: the answer for one module of a hut.
pub fn page_visible(visibility: Visibility, unlocked: bool, flag: bool) -> bool {
    match visibility {
        Visibility::Always => true,
        Visibility::Never => false,
        Visibility::Unlocked => unlocked,
        Visibility::Flag => flag,
    }
}

/// The five classes that override the default, with the line that says so.
///
/// One row per override. `MinerLevelManagementModuleView` is absent on purpose: its
/// override is a function of the hut's seats, not of the module, and it is ported
/// with its window.
pub const PAGE_RULES: &[(&str, Visibility, &str)] = &[
    ("WorkerBuildingModuleView", Visibility::Never, "WorkerBuildingModuleView.java:124-127"),
    ("LivingBuildingModuleView", Visibility::Never, "LivingBuildingModuleView.java:104-105"),
    ("TownHallSettingsModuleView", Visibility::Never, "TownHallSettingsModuleView.java:15"),
    ("ExpeditionLogModuleView", Visibility::Unlocked, "ExpeditionLogModuleView.java:47-51"),
    ("CraftingModuleView", Visibility::Flag, "CraftingModuleView.java:179-183"),
];

/// What one of the 35 classes answers, by its own name.
///
/// An unknown name is [`Visibility::Always`], which is the interface's default —
/// not a hedge: of the 35, 29 classes state nothing and inherit it.
pub fn visibility_of(view: &str) -> Visibility {
    PAGE_RULES
        .iter()
        .find(|(name, _, _)| *name == view)
        .map(|(_, visibility, _)| *visibility)
        .unwrap_or(Visibility::Always)
}

/// `ExpeditionLogModuleView`, reduced to the two flags it owns.
///
/// The log itself is `crate::colony_buildings::expedition_log` — the same
/// `ExpeditionLog` class, with its six statuses and its NBT. What the view adds is
/// **the gate** and **one boolean that is true after a sync**.
///
/// **A locked module keeps the log it already had.** Java reads the flags first and
/// only deserialises the log when unlocked (`:27-31`), so a nether worker that loses
/// its research leaves the last log on screen rather than an empty one. The port's
/// struct does not hold the log — there is one log, in `expedition_log` — so the
/// behaviour it must keep is the flag pair, and the caller keeps the log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Expedition {
    /// Read from the packet first (`:27`); `isPageVisible()` returns it (`:50`).
    pub unlocked: bool,
    /// `updated` (`:20`): set at the end of every `deserialize` (`:32`), whatever
    /// the unlock said.
    pub updated: bool,
}

impl Expedition {
    /// A view before its first packet: locked, and nothing to redraw.
    pub fn new() -> Expedition {
        Expedition { unlocked: false, updated: false }
    }

    /// The effect of one `deserialize` (`:24-33`).
    pub fn sync(unlocked: bool) -> Expedition {
        Expedition { unlocked, updated: true }
    }

    /// `checkAndResetUpdated()` (`:35-40`): true once per sync, and the flag is
    /// cleared on the way out — the window uses it to know whether to rebuild.
    pub fn check_and_reset_updated(&mut self) -> bool {
        let was = self.updated;
        self.updated = false;
        was
    }

    /// `isPageVisible()` (`:47-51`).
    pub fn page_visible(&self) -> bool {
        page_visible(Visibility::Unlocked, self.unlocked, false)
    }
}

impl Default for Expedition {
    fn default() -> Expedition {
        Expedition::new()
    }
}

/// `WarehouseOptionsModuleView`'s one number: the storage upgrade counter.
///
/// It starts at 0 and `incrementStorageUpgrade()` adds one (`:22`, `:52-55`), with
/// **no ceiling in the view and none in the module either** (`WarehouseModule.java:62-65`
/// is the same `++`). What a level costs and whether it may be bought is the
/// warehouse's own rule, not this counter's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StorageUpgrade(i32);

impl StorageUpgrade {
    /// The value a fresh warehouse shows (`:22`).
    pub fn new() -> StorageUpgrade {
        StorageUpgrade(0)
    }

    /// `incrementStorageUpgrade()` (`:52-55`).
    pub fn increment(&mut self) -> i32 {
        self.0 += 1;
        self.0
    }

    /// `getStorageUpgradeLevel()` (`:62-65`).
    pub fn level(self) -> i32 {
        self.0
    }
}

/// The three tools a hut hands to its worker, one row per `ToolModuleView`
/// producer.
///
/// `(module key, item the view carries)`. The item is fixed at registration and the
/// view never computes it; the ids are `ModItemsInitializer.java:249`, `:261`,
/// `:264`.
pub const TOOLS: &[(ModuleKey, &str)] = &[
    // BuildingModules.java:164-165 — `new ToolModuleView(ModItems.scepterBeekeeper)`
    (ModuleKey::BeekeeperTool, "minecolonies:scepterbeekeeper"),
    // BuildingModules.java:478-479 — the forester's key is `forester_zone`
    (ModuleKey::ForesterTool, "minecolonies:scepterlumberjack"),
    // BuildingModules.java:587-590
    (ModuleKey::GuardTool, "minecolonies:scepterguard"),
];

/// The item a tool module hands out, or `None` for a key that is not one.
pub fn tool(key: ModuleKey) -> Option<&'static str> {
    TOOLS
        .iter()
        .find(|(module, _)| *module == key)
        .map(|(_, item)| *item)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_view_that_says_nothing_shows_its_page() {
        // `IBuildingModuleView.java:28`.
        assert_eq!(visibility_of("SettingsModuleView"), Visibility::Always);
        assert_eq!(visibility_of("ItemListModuleView"), Visibility::Always);
        assert_eq!(visibility_of("NeverHeardOfIt"), Visibility::Always);
        assert!(page_visible(Visibility::Always, false, false));
    }

    #[test]
    fn the_five_overrides_are_the_five_java_writes() {
        // `PAGE_RULES` against the five bodies quoted in the module note.
        assert_eq!(visibility_of("WorkerBuildingModuleView"), Visibility::Never);
        assert_eq!(visibility_of("LivingBuildingModuleView"), Visibility::Never);
        assert_eq!(visibility_of("TownHallSettingsModuleView"), Visibility::Never);
        assert_eq!(visibility_of("ExpeditionLogModuleView"), Visibility::Unlocked);
        assert_eq!(visibility_of("CraftingModuleView"), Visibility::Flag);
        // A `Never` page is hidden whatever the packet said; the other two read
        // their own argument, and ignore the one they do not own.
        assert!(!page_visible(Visibility::Never, true, true));
        assert!(page_visible(Visibility::Unlocked, true, false));
        assert!(!page_visible(Visibility::Unlocked, false, true));
        assert!(page_visible(Visibility::Flag, false, true));
        assert!(!page_visible(Visibility::Flag, true, false));
    }

    #[test]
    fn the_page_table_is_short_and_every_row_names_its_line() {
        assert_eq!(PAGE_RULES.len(), 5);
        for (view, visibility, source) in PAGE_RULES {
            assert!(view.ends_with("ModuleView"), "{view} is not a view class");
            // `Pattern` is not generic over `&&str`: the row must be unwrapped.
            assert!(
                source.starts_with(*view),
                "{view}: {source} names another file"
            );
            assert!(source.contains(".java:"), "{view}: {source}");
            assert_eq!(visibility_of(view), *visibility, "{view}");
        }
        // The miner's override is not in this table: it depends on the hut's seats,
        // and it lives with its window (`crate::ui_window_12::miner::visible`).
        assert!(
            !PAGE_RULES
                .iter()
                .any(|(view, _, _)| *view == "MinerLevelManagementModuleView"),
            "the miner's page is a function of the hut, not of the module"
        );
    }

    #[test]
    fn a_synced_log_is_updated_once_and_the_question_clears_it() {
        // `:35-40`.
        let mut log = Expedition::new();
        assert!(!log.check_and_reset_updated(), "nothing synced yet");
        log = Expedition::sync(true);
        assert!(log.unlocked);
        assert!(log.check_and_reset_updated());
        assert!(!log.check_and_reset_updated(), "the flag was cleared");
    }

    #[test]
    fn a_locked_sync_still_marks_the_view_updated_and_hides_the_page() {
        // `:27-32`: the flag is written after the branch, so a locked packet also
        // sets it; `:47-51` then hides the page.
        let mut log = Expedition::sync(false);
        assert!(!log.unlocked);
        assert!(log.check_and_reset_updated(), "the window still rebuilds");
        assert!(!log.page_visible());
        assert!(Expedition::sync(true).page_visible());
    }

    #[test]
    fn the_storage_counter_starts_at_zero_and_has_no_ceiling() {
        // `:22`, `:52-55`, and `WarehouseModule.java:62-65`.
        let mut upgrade = StorageUpgrade::new();
        assert_eq!(upgrade.level(), 0);
        assert_eq!(upgrade.increment(), 1);
        assert_eq!(upgrade.increment(), 2);
        for _ in 0..998 {
            upgrade.increment();
        }
        assert_eq!(upgrade.level(), 1000, "nothing in Java refuses the thousandth");
        assert_eq!(StorageUpgrade::default(), StorageUpgrade::new());
    }

    #[test]
    fn there_are_three_tool_modules_and_each_hands_out_its_own_item() {
        // `BuildingModules.java:164-165`, `:478-479`, `:587-590`.
        assert_eq!(TOOLS.len(), 3);
        assert_eq!(tool(ModuleKey::BeekeeperTool), Some("minecolonies:scepterbeekeeper"));
        assert_eq!(tool(ModuleKey::ForesterTool), Some("minecolonies:scepterlumberjack"));
        assert_eq!(tool(ModuleKey::GuardTool), Some("minecolonies:scepterguard"));
        for (key, item) in TOOLS {
            assert!(item.starts_with("minecolonies:"), "{}: {item}", key.key());
            assert!(key.is_view_only(), "{} is only a view", key.key());
        }
    }

    #[test]
    fn a_module_that_is_not_a_tool_has_no_item() {
        // The other 154 keys hand out nothing.
        assert_eq!(tool(ModuleKey::StatsModule), None);
        assert_eq!(tool(ModuleKey::FloristItems), None);
        for (key, _) in TOOLS {
            assert_ne!(*key, ModuleKey::StatsModule);
        }
    }
}
