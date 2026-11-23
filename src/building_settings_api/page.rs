//! The twenty-one settings pages, and the thirty-six keys they carry.
//!
//! Java reference: `core/colony/buildings/modules/BuildingModules.java` — the one
//! table that declares every module of every hut, and where the settings are filled
//! in, one `.with(key, new SomeSetting(…))` per row. The pages are the
//! `ModuleProducer<SettingsModule, SettingsModuleView>` rows (`:55`, `:117`, `:129`,
//! `:141`, `:159`, `:174`, `:183`, `:202`, `:219`, `:230`, `:240`, `:284`, `:363`,
//! `:434`, `:471`, `:500`, `:520`, `:526`, `:590`, `:597`, `:626`); the keys are the
//! thirty-six `ISettingKey` constants declared beside the buildings and the screens.
//!
//! | Question | Answer |
//! | --- | --- |
//! | how many pages? | 21, the same 21 `colony_buildings::key::ModuleKey::is_settings` names |
//! | how many declarations? | 61 — a page may carry a setting another page also carries |
//! | how many distinct ids? | 36, because `fillblock` and `warehousemin` are declared twice |
//!
//! **A key's default is not a property of the key.** `warehousemin` starts at `16`
//! for the composter (`:119`) and `0` for the smeltery (`:364`); `fillblock` starts
//! as `minecraft:dirt` for the builder (`:439`) and `minecraft:cobblestone` for the
//! miner (`:502`). A table keyed by id alone would have to pick one, and either
//! choice is wrong for a hut. [`Decl`] is therefore per page.
//!
//! **`colony_buildings/MANQUANT.md:46` says 25 keys and the tree holds 36.** That
//! list stops at the town hall and omits the guard page's five (they live in
//! `AbstractBuildingGuards.java:68-77`, not in a building file), the beekeeper's, the
//! nether worker's, the shepherd's two, the stable's interval, the tavern's and the
//! composter's `producedirt`. The count here is measured, and a test holds it.

use crate::colony_buildings::ModuleKey;

use super::value::{Initial, SettingKind, Value};

/// One page: a settings module, and the settings it registers, in Java's order.
///
/// The order is not cosmetic: `SettingsModule` keeps a `LinkedHashMap`
/// (`SettingsModule.java:32`), the save writes it in that order (`:85-91`) and the
/// window renders it in that order (`SettingsModuleView.java:76-87`).
#[derive(Debug)]
pub struct Page {
    pub key: ModuleKey,
    pub decls: &'static [Decl],
}

/// One setting a page registers: the key's id, its class, and what it starts at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decl {
    /// The `ResourceLocation` path: `new ResourceLocation(MOD_ID, "fertilize")`
    /// (`BuildingFarmer.java:70`), stored without the `minecolonies:` prefix.
    pub id: &'static str,
    /// The class, which is half the key (`SettingKey.java:58-59`) and the saved id.
    pub kind: SettingKind,
    pub initial: Initial,
}

impl Decl {
    /// The value this declaration starts at.
    pub fn value(self) -> Value {
        self.initial.value()
    }
}

impl Page {
    /// The declaration of a setting, by id.
    pub fn decl(&self, id: &str) -> Option<&'static Decl> {
        self.decls.iter().find(|decl| decl.id == id)
    }
}

/// The page a module key names, if it is a settings module at all. Named `page_of`
/// because `page` is the module this lives in (`colony_buildings::catalog::spec_of`
/// takes the same suffix for the same reason).
pub fn page_of(key: ModuleKey) -> Option<&'static Page> {
    PAGES.iter().find(|page| page.key == key)
}

// The names the lists below hold. A list entry is a translation key, not English:
// `StringSetting.getDisplayText` renders `Component.translatable`
// (`StringSetting.java:133-136`) and the save stores what the list held.
static CRAFTER: [&str; 2] = [
    "com.minecolonies.core.crafting.setting.priority",
    "com.minecolonies.core.crafting.setting.maxstock",
];
static BEEKEEPER: [&str; 3] = [
    "com.minecolonies.core.apiary.setting.honeycomb",
    "com.minecolonies.core.apiary.setting.honey",
    "com.minecolonies.core.apiary.setting.both",
];
static GUARD_TASK: [&str; 4] = [
    "com.minecolonies.core.guard.setting.patrol",
    "com.minecolonies.core.guard.setting.guard",
    "com.minecolonies.core.guard.setting.follow",
    "com.minecolonies.core.guard.setting.patrol_mine",
];
/// `new GuardTaskSetting(PATROL, GUARD, FOLLOW)` for the stable (`:204`). Java writes
/// the three out again at that site; so does this table.
static GUARD_TASK_THREE: [&str; 3] = [
    "com.minecolonies.core.guard.setting.patrol",
    "com.minecolonies.core.guard.setting.guard",
    "com.minecolonies.core.guard.setting.follow",
];
/// `new GuardTaskSetting(GUARD)` for a gate guard (`:598`).
static GUARD_TASK_ONE: [&str; 1] = ["com.minecolonies.core.guard.setting.guard"];
static PATROL_MODE: [&str; 2] = [
    "com.minecolonies.core.guard.setting.patrol.auto",
    "com.minecolonies.core.guard.setting.patrol.manual",
];
static FOLLOW_MODE: [&str; 2] = [
    "com.minecolonies.core.guard.setting.follow.tight",
    "com.minecolonies.core.guard.setting.follow.loose",
];
static MILK: [&str; 2] = [
    "item.minecolonies.large_milk_bottle",
    "item.minecraft.milk_bucket",
];
static BUILDER_MODE: [&str; 2] = [
    "com.minecolonies.core.builder.setting.automatic",
    "com.minecolonies.core.builder.setting.manual",
];

/// The two ids more than one page declares, with the two defaults Java gives each.
pub const SHARED: [(&str, &str); 2] = [
    (
        "fillblock",
        "minecraft:dirt for the builder, minecraft:cobblestone for the miner",
    ),
    ("warehousemin", "16 for the composter, 0 for the smeltery"),
];

/// The twenty-one pages in `ModuleKey`'s order, each with its declarations in Java's
/// registration order.
pub static PAGES: &[Page] = &[
    // `SETTINGS_CRAFTER_RECIPE` — "craft_settings" (`BuildingModules.java:55-58`),
    // registered by every crafter hut, one row.
    Page { key: ModuleKey::CraftSettings, decls: &[
        Decl { id: "recipemode", kind: SettingKind::CrafterRecipe, initial: Initial::Choice(&CRAFTER, 0) },
    ]},
    // `COMPOSTER_SETTINGS` — "composter_settings" (`:117-120`).
    Page { key: ModuleKey::ComposterSettings, decls: &[
        Decl { id: "producedirt", kind: SettingKind::Bool, initial: Initial::Bool(false) },
        Decl { id: "warehousemin", kind: SettingKind::Int, initial: Initial::Int(16) },
    ]},
    // `FARMER_SETTINGS` — "farmer_settings" (`:129-132`). Which crops a field grows is
    // an item list (`farmer_fields`), not a setting.
    Page { key: ModuleKey::FarmerSettings, decls: &[
        Decl { id: "fertilize", kind: SettingKind::Bool, initial: Initial::Bool(true) },
        Decl { id: "recipemode", kind: SettingKind::CrafterRecipe, initial: Initial::Choice(&CRAFTER, 0) },
    ]},
    // `PLANTATION_SETTINGS` — "plantation_settings" (`:141-143`).
    Page { key: ModuleKey::PlantationSettings, decls: &[
        Decl { id: "recipemode", kind: SettingKind::CrafterRecipe, initial: Initial::Choice(&CRAFTER, 0) },
    ]},
    // `BEEKEEPER_SETTINGS` — "beekeeper_settings" (`:159-163`).
    Page { key: ModuleKey::BeekeeperSettings, decls: &[
        Decl { id: "breeding", kind: SettingKind::Bool, initial: Initial::Bool(true) },
        Decl { id: "beekeeper", kind: SettingKind::BeekeeperCollection, initial: Initial::Choice(&BEEKEEPER, 0) },
    ]},
    // `CHICKENHERDER_SETTINGS_BREEDING` — "chickenherder_breeding_settings" (`:174-177`).
    Page { key: ModuleKey::ChickenHerderSettings, decls: &[
        Decl { id: "breeding", kind: SettingKind::Bool, initial: Initial::Bool(true) },
    ]},
    // `COWHERDER_SETTINGS` — "cowherder_settings" (`:183-188`).
    Page { key: ModuleKey::CowHerderSettings, decls: &[
        Decl { id: "breeding", kind: SettingKind::Bool, initial: Initial::Bool(true) },
        Decl { id: "milking_amount", kind: SettingKind::Int, initial: Initial::Int(1) },
        Decl { id: "stewing_amount", kind: SettingKind::Int, initial: Initial::Int(1) },
        Decl { id: "milking_days", kind: SettingKind::Int, initial: Initial::Int(1) },
        Decl { id: "milk_item", kind: SettingKind::String, initial: Initial::Choice(&MILK, 0) },
    ]},
    // `STABLE_SETTINGS` — "stable_settings" (`:202-209`): the guard page's five plus
    // breeding and the patrol interval, which makes it the longest page.
    Page { key: ModuleKey::StableSettings, decls: &[
        Decl { id: "breeding", kind: SettingKind::Bool, initial: Initial::Bool(true) },
        Decl { id: "guardtask", kind: SettingKind::GuardTask, initial: Initial::Choice(&GUARD_TASK_THREE, 0) },
        Decl { id: "retreat", kind: SettingKind::Bool, initial: Initial::Bool(true) },
        Decl { id: "hiretrainee", kind: SettingKind::Bool, initial: Initial::Bool(true) },
        Decl { id: "patrolmode", kind: SettingKind::PatrolMode, initial: Initial::Choice(&PATROL_MODE, 0) },
        Decl { id: "patrolinterval", kind: SettingKind::Int, initial: Initial::Int(6) },
        Decl { id: "followmode", kind: SettingKind::FollowMode, initial: Initial::Choice(&FOLLOW_MODE, 0) },
    ]},
    // `RABBITHERDER_SETTINGS` — "rabbitherder_settings" (`:219-220`).
    Page { key: ModuleKey::RabbitHerderSettings, decls: &[
        Decl { id: "breeding", kind: SettingKind::Bool, initial: Initial::Bool(true) },
    ]},
    // `SHEPERD_SETTINGS` — "sheperd_settings", Java's typo kept (`:230-233`).
    Page { key: ModuleKey::ShepherdSettings, decls: &[
        Decl { id: "breeding", kind: SettingKind::Bool, initial: Initial::Bool(true) },
        Decl { id: "dyeing", kind: SettingKind::Bool, initial: Initial::Bool(true) },
        Decl { id: "shearing", kind: SettingKind::Bool, initial: Initial::Bool(true) },
    ]},
    // `SWINEHERDER_SETTINGS` — "swineherder_settings" (`:240-241`).
    Page { key: ModuleKey::SwineHerderSettings, decls: &[
        Decl { id: "breeding", kind: SettingKind::Bool, initial: Initial::Bool(true) },
    ]},
    // `CRUSHER_SETTINGS` — "crusher_settings" (`:284-287`).
    Page { key: ModuleKey::CrusherSettings, decls: &[
        Decl { id: "recipemode", kind: SettingKind::CrafterRecipe, initial: Initial::Choice(&CRAFTER, 0) },
        Decl { id: "crushermode", kind: SettingKind::Recipe, initial: Initial::Recipe("custom") },
        Decl { id: "dailylimit", kind: SettingKind::Int, initial: Initial::Int(0) },
    ]},
    // `SMELTER_SETTINGS` — "smelter_settings" (`:363-364`): the composter's id, at
    // another default.
    Page { key: ModuleKey::SmelterSettings, decls: &[
        Decl { id: "warehousemin", kind: SettingKind::Int, initial: Initial::Int(0) },
    ]},
    // `BUILDER_SETTINGS` — "builder_settings" (`:434-439`).
    Page { key: ModuleKey::BuilderSettings, decls: &[
        // AUTO_SETTING, MANUAL_SETTING (`BuildingBuilder.java:48-49`).
        Decl { id: "mode", kind: SettingKind::String, initial: Initial::Choice(&BUILDER_MODE, 0) },
        Decl { id: "recipemode", kind: SettingKind::CrafterRecipe, initial: Initial::Choice(&CRAFTER, 0) },
        // Structurize's iterator keys, which this crate does not carry.
        Decl { id: "buildmode", kind: SettingKind::BuilderMode, initial: Initial::External },
        Decl { id: "useshears", kind: SettingKind::Bool, initial: Initial::Bool(false) },
        Decl { id: "fillblock", kind: SettingKind::Block, initial: Initial::Block("minecraft:dirt") },
    ]},
    // `FORESTER_SETTINGS` — "forester_settings" (`:471-477`).
    Page { key: ModuleKey::ForesterSettings, decls: &[
        Decl { id: "replant", kind: SettingKind::Bool, initial: Initial::Bool(true) },
        Decl { id: "restrict", kind: SettingKind::Bool, initial: Initial::Bool(false) },
        Decl { id: "defoliate", kind: SettingKind::Bool, initial: Initial::Bool(false) },
        Decl { id: "recipemode", kind: SettingKind::CrafterRecipe, initial: Initial::Choice(&CRAFTER, 0) },
        // `DynamicTreesSetting()` is `super(5)` (`DynamicTreesSetting.java:16`).
        Decl { id: "dynamictreeharvestsize", kind: SettingKind::DynamicTrees, initial: Initial::Int(5) },
        Decl { id: "useshears", kind: SettingKind::Bool, initial: Initial::Bool(false) },
    ]},
    // `MINER_SETTINGS` — "miner_settings" (`:500-504`).
    Page { key: ModuleKey::MinerSettings, decls: &[
        Decl { id: "recipemode", kind: SettingKind::CrafterRecipe, initial: Initial::Choice(&CRAFTER, 0) },
        Decl { id: "fillblock", kind: SettingKind::Block, initial: Initial::Block("minecraft:cobblestone") },
        // `MINING_LEVELS` ends at the diamond layer (`BuildingMiner.java:63`).
        Decl { id: "maxdepth", kind: SettingKind::Int, initial: Initial::Int(-100) },
        Decl { id: "useshears", kind: SettingKind::Bool, initial: Initial::Bool(false) },
    ]},
    // `TAVERN_SETTINGS` — "tavern_settings" (`:520-522`).
    Page { key: ModuleKey::TavernSettings, decls: &[
        Decl { id: "playmusic", kind: SettingKind::Bool, initial: Initial::Bool(true) },
    ]},
    // `TOWNHALL_SETTINGS` — "townhall_settings" (`:526-531`), five booleans, all true.
    // Its view is `TownHallSettingsModuleView`, the only row of the table that is not
    // `SettingsModuleView` (`:532`), which changes nothing here.
    Page { key: ModuleKey::TownhallSettings, decls: &[
        Decl { id: "kidspawn", kind: SettingKind::Bool, initial: Initial::Bool(true) },
        Decl { id: "enterleave", kind: SettingKind::Bool, initial: Initial::Bool(true) },
        Decl { id: "autohousing", kind: SettingKind::Bool, initial: Initial::Bool(true) },
        Decl { id: "autohiring", kind: SettingKind::Bool, initial: Initial::Bool(true) },
        Decl { id: "tape", kind: SettingKind::Bool, initial: Initial::Bool(true) },
    ]},
    // `GUARD_SETTINGS` — "guard_settings" (`:590-595`): four task names, where the
    // stable gets three and a gate guard one.
    Page { key: ModuleKey::GuardSettings, decls: &[
        Decl { id: "guardtask", kind: SettingKind::GuardTask, initial: Initial::Choice(&GUARD_TASK, 0) },
        Decl { id: "retreat", kind: SettingKind::Bool, initial: Initial::Bool(true) },
        Decl { id: "hiretrainee", kind: SettingKind::Bool, initial: Initial::Bool(true) },
        Decl { id: "patrolmode", kind: SettingKind::PatrolMode, initial: Initial::Choice(&PATROL_MODE, 0) },
        Decl { id: "followmode", kind: SettingKind::FollowMode, initial: Initial::Choice(&FOLLOW_MODE, 0) },
    ]},
    // `GATE_GUARD_SETTINGS` — "gate_guard_settings" (`:597-600`). A gate guard can
    // only **guard**: one task, and neither mode that needs the other two.
    Page { key: ModuleKey::GateGuardSettings, decls: &[
        Decl { id: "guardtask", kind: SettingKind::GuardTask, initial: Initial::Choice(&GUARD_TASK_ONE, 0) },
        Decl { id: "retreat", kind: SettingKind::Bool, initial: Initial::Bool(true) },
        Decl { id: "hiretrainee", kind: SettingKind::Bool, initial: Initial::Bool(true) },
    ]},
    // `NETHERWORKER_SETTINGS` — "netherworker_settings" (`:626-628`).
    Page { key: ModuleKey::NetherWorkerSettings, decls: &[
        Decl { id: "recipemode", kind: SettingKind::CrafterRecipe, initial: Initial::Choice(&CRAFTER, 0) },
        Decl { id: "closeportal", kind: SettingKind::Bool, initial: Initial::Bool(true) },
    ]},
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony_buildings::HUTS;
    use crate::building_settings_api::value::Shape;
    use std::collections::BTreeSet;

    #[test]
    fn the_pages_are_exactly_the_settings_modules_the_module_table_declares() {
        let declared: Vec<ModuleKey> = ModuleKey::ALL
            .iter()
            .copied()
            .filter(|key| key.is_settings())
            .collect();
        let pages: Vec<ModuleKey> = PAGES.iter().map(|page| page.key).collect();
        assert_eq!(declared.len(), 21, "Java declares twenty-one settings pages");
        assert_eq!(pages, declared, "same keys, and in the same order");
    }

    #[test]
    fn every_page_is_named_by_its_key_and_no_key_appears_twice() {
        let mut seen = BTreeSet::new();
        for page in PAGES {
            assert!(page.key.is_settings(), "{} is not a settings page", page.key);
            assert!(seen.insert(page.key.key()), "{} has two pages", page.key);
            assert!(!page.decls.is_empty(), "{} carries no setting", page.key);
        }
        assert!(
            page_of(ModuleKey::BuilderWork).is_none(),
            "a work module is not a page"
        );
    }

    #[test]
    fn no_page_declares_a_setting_twice_and_each_declaration_agrees_with_itself() {
        for page in PAGES {
            let mut ids = BTreeSet::new();
            for decl in page.decls {
                assert!(ids.insert(decl.id), "{} declares {} twice", page.key, decl.id);
                let expected = match decl.initial {
                    Initial::Bool(_) => Shape::Bool,
                    Initial::Int(_) => Shape::Int,
                    Initial::Choice(..) | Initial::External => Shape::Choice,
                    Initial::Block(_) => Shape::Block,
                    Initial::Recipe(_) => Shape::Recipe,
                };
                assert_eq!(decl.kind.shape(), expected, "{}/{}", page.key, decl.id);
            }
        }
    }

    #[test]
    fn the_table_holds_sixty_one_declarations_over_thirty_six_ids() {
        let declarations: usize = PAGES.iter().map(|page| page.decls.len()).sum();
        assert_eq!(declarations, 61);
        let ids: BTreeSet<&str> = PAGES
            .iter()
            .flat_map(|page| page.decls.iter().map(|decl| decl.id))
            .collect();
        assert_eq!(ids.len(), 36);
    }

    #[test]
    fn the_two_ids_java_declares_twice_carry_two_defaults() {
        let default_of = |key: ModuleKey, id: &str| page_of(key).and_then(|page| page.decl(id)).map(|decl| decl.initial);
        assert_eq!(
            default_of(ModuleKey::BuilderSettings, "fillblock"),
            Some(Initial::Block("minecraft:dirt"))
        );
        assert_eq!(
            default_of(ModuleKey::MinerSettings, "fillblock"),
            Some(Initial::Block("minecraft:cobblestone"))
        );
        assert_eq!(
            default_of(ModuleKey::ComposterSettings, "warehousemin"),
            Some(Initial::Int(16))
        );
        assert_eq!(
            default_of(ModuleKey::SmelterSettings, "warehousemin"),
            Some(Initial::Int(0))
        );
        assert_eq!(SHARED.len(), 2, "the two ids this test just held");
    }

    #[test]
    fn every_page_belongs_to_at_least_one_hut_the_catalog_knows_and_the_guard_rows_narrow() {
        let carried: BTreeSet<ModuleKey> =
            HUTS.iter().flat_map(|hut| hut.modules.iter().copied()).collect();
        for page in PAGES {
            assert!(
                carried.contains(&page.key),
                "{} is declared by no hut in `colony_buildings::catalog`",
                page.key
            );
        }
        let names = |key: ModuleKey| {
            page_of(key)
                .and_then(|page| page.decl("guardtask"))
                .map(|decl| match decl.initial {
                    Initial::Choice(names, _) => names.len(),
                    _ => 0,
                })
        };
        assert_eq!(names(ModuleKey::GuardSettings), Some(4));
        assert_eq!(names(ModuleKey::StableSettings), Some(3), "no patrol_mine");
        assert_eq!(names(ModuleKey::GateGuardSettings), Some(1), "guard only");
        assert_eq!(names(ModuleKey::MinerSettings), None, "no guard task at all");
    }
}
