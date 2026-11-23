//! The 33 slots of the root object, each with its Java line and where its port lives.
//!
//! One row per method of `api/IMinecoloniesAPI.java:42-106` — **32 getters and one
//! void method**, `onRegistryNewRegistry` (`:102`) — and one of five answers:
//!
//! - `Held(_)` the assembler holds it ([`super::api::Handle`]): the colony manager,
//!   the event bus, the research tree, and the 19 registries once created;
//! - `Ported("crate::…")` answered in another module, never copied (rule 6 of
//!   `AGENTS.md`); `api::modules_the_table_names_exist` names the type behind each;
//! - `Missing("M-n …")` not ported, with the `MANQUANT.md` section saying why;
//! - `NullsOnServer("crate::…")` `null` on the server
//!   (`CommonMinecoloniesAPIImpl.java:167`), a registry on the client
//!   (`ClientMinecoloniesAPIImpl.java:9,11-15`);
//! - `Method` a method, not a value.
//!
//! **The registry slots are not a copy of [`super::registries::REGISTRIES`]**: the
//! interface order (`:52…:104`) and the creation order (`:209-325`) disagree, and
//! `the_two_registry_orders_really_differ` keeps the disagreement.

use super::registries::{by_path, Registry};

/// `Constants.MOD_ID` (`api/util/constant/Constants.java:13`).
pub const MOD_ID: &str = "minecolonies";

/// One exposed method of the root object. Variant order is the interface's
/// (`IMinecoloniesAPI.java:42-106`), and [`ENTRIES`] is indexed by `slot as usize`
/// because of it — the `fichier.java:ligne` of each one is the `java` field of its row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: one variant per method of the interface, no more
pub enum Slot {
    ColonyManager,
    CitizenDataManager,
    MobAIRegistry,
    PathNavigateRegistry,
    BuildingDataManager,
    BuildingRegistry,
    BuildingExtensionRegistry,
    JobDataManager,
    JobRegistry,
    InteractionResponseHandlerRegistry,
    GuardTypeDataManager,
    GuardTypeRegistry,
    ModelTypeRegistry,
    Config,
    FurnaceRecipes,
    InteractionResponseHandlerDataManager,
    GlobalResearchTree,
    ResearchRequirementRegistry,
    ResearchEffectRegistry,
    ResearchCostRegistry,
    ColonyEventRegistry,
    ColonyEventDescriptionRegistry,
    RecipeTypeRegistry,
    CraftingTypeRegistry,
    QuestRewardRegistry,
    QuestObjectiveRegistry,
    QuestTriggerRegistry,
    QuestDialogueAnswerRegistry,
    HappinessTypeRegistry,
    HappinessFunctionRegistry,
    OnRegistryNewRegistry,
    EquipmentTypeRegistry,
    EventBus,
}

/// What the assembler can hand out for one slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: five answers, one per kind of row
pub enum Raccord {
    /// Held by the assembler ([`super::api::Handle`]).
    Held(Role),
    /// Ported elsewhere, under this module path (proved by
    /// `super::api::modules_the_table_names_exist`).
    Ported(&'static str),
    /// Not ported: the `MANQUANT.md` section, and what it would need.
    Missing(&'static str),
    /// `null` on the server (`:167`), a real registry on the client (`:9,11-15`).
    NullsOnServer(&'static str),
    /// A method, not a value.
    Method,
}

/// The three values the assembler holds, plus the registries it created.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: one per field-backed `Handle` variant
pub enum Role {
    /// `crate::manager::Manager` — `IColonyManager`.
    Colonies,
    /// `crate::events::EventBus` (`:83`).
    Events,
    /// `crate::research::Tree` — `IGlobalResearchTree` (`:70`).
    Research,
    /// One of the 19 `IForgeRegistry` fields (`:58-81`).
    Registry,
}

impl Raccord {
    /// A stable name, for a log line or a test failure — never a `lang` key.
    pub fn name(self) -> &'static str {
        match self {
            Self::Held(_) => "held",
            Self::Ported(_) => "ported",
            Self::Missing(_) => "missing",
            Self::NullsOnServer(_) => "nulls-on-server",
            Self::Method => "method",
        }
    }
}

/// One row: the slot, its Java citation, and where its port lives.
pub struct Entry {
    /// Which exposed method.
    pub slot: Slot,
    /// `IMinecoloniesAPI.java` line, then the implementation's: `fichier.java:ligne`.
    pub java: &'static str,
    /// Where the answer comes from.
    pub raccord: Raccord,
}

/// `const fn` so a row is one line of the table below.
const fn row(slot: Slot, java: &'static str, raccord: Raccord) -> Entry {
    Entry { slot, java, raccord }
}

impl Slot {
    /// The 33 slots, in interface order.
    pub const ALL: &'static [Slot] = &[
        Slot::ColonyManager,
        Slot::CitizenDataManager,
        Slot::MobAIRegistry,
        Slot::PathNavigateRegistry,
        Slot::BuildingDataManager,
        Slot::BuildingRegistry,
        Slot::BuildingExtensionRegistry,
        Slot::JobDataManager,
        Slot::JobRegistry,
        Slot::InteractionResponseHandlerRegistry,
        Slot::GuardTypeDataManager,
        Slot::GuardTypeRegistry,
        Slot::ModelTypeRegistry,
        Slot::Config,
        Slot::FurnaceRecipes,
        Slot::InteractionResponseHandlerDataManager,
        Slot::GlobalResearchTree,
        Slot::ResearchRequirementRegistry,
        Slot::ResearchEffectRegistry,
        Slot::ResearchCostRegistry,
        Slot::ColonyEventRegistry,
        Slot::ColonyEventDescriptionRegistry,
        Slot::RecipeTypeRegistry,
        Slot::CraftingTypeRegistry,
        Slot::QuestRewardRegistry,
        Slot::QuestObjectiveRegistry,
        Slot::QuestTriggerRegistry,
        Slot::QuestDialogueAnswerRegistry,
        Slot::HappinessTypeRegistry,
        Slot::HappinessFunctionRegistry,
        Slot::OnRegistryNewRegistry,
        Slot::EquipmentTypeRegistry,
        Slot::EventBus,
    ];

    /// The Java method name without `get`: `"colonyManager"`, `"eventBus"`.
    pub fn name(self) -> &'static str {
        match self {
            Self::ColonyManager => "colonyManager",
            Self::CitizenDataManager => "citizenDataManager",
            Self::MobAIRegistry => "mobAIRegistry",
            Self::PathNavigateRegistry => "pathNavigateRegistry",
            Self::BuildingDataManager => "buildingDataManager",
            Self::BuildingRegistry => "buildingRegistry",
            Self::BuildingExtensionRegistry => "buildingExtensionRegistry",
            Self::JobDataManager => "jobDataManager",
            Self::JobRegistry => "jobRegistry",
            Self::InteractionResponseHandlerRegistry => "interactionResponseHandlerRegistry",
            Self::GuardTypeDataManager => "guardTypeDataManager",
            Self::GuardTypeRegistry => "guardTypeRegistry",
            Self::ModelTypeRegistry => "modelTypeRegistry",
            Self::Config => "config",
            Self::FurnaceRecipes => "furnaceRecipes",
            Self::InteractionResponseHandlerDataManager => "interactionResponseHandlerDataManager",
            Self::GlobalResearchTree => "globalResearchTree",
            Self::ResearchRequirementRegistry => "researchRequirementRegistry",
            Self::ResearchEffectRegistry => "researchEffectRegistry",
            Self::ResearchCostRegistry => "researchCostRegistry",
            Self::ColonyEventRegistry => "colonyEventRegistry",
            Self::ColonyEventDescriptionRegistry => "colonyEventDescriptionRegistry",
            Self::RecipeTypeRegistry => "recipeTypeRegistry",
            Self::CraftingTypeRegistry => "craftingTypeRegistry",
            Self::QuestRewardRegistry => "questRewardRegistry",
            Self::QuestObjectiveRegistry => "questObjectiveRegistry",
            Self::QuestTriggerRegistry => "questTriggerRegistry",
            Self::QuestDialogueAnswerRegistry => "questDialogueAnswerRegistry",
            Self::HappinessTypeRegistry => "happinessTypeRegistry",
            Self::HappinessFunctionRegistry => "happinessFunctionRegistry",
            Self::OnRegistryNewRegistry => "onRegistryNewRegistry",
            Self::EquipmentTypeRegistry => "equipmentTypeRegistry",
            Self::EventBus => "eventBus",
        }
    }

    /// The registry path, for the 19 registry slots only: the second argument of
    /// `new ResourceLocation(Constants.MOD_ID, …)` (`:209-325`).
    pub fn registry_path(self) -> Option<&'static str> {
        match self {
            Self::BuildingRegistry => Some("buildings"),
            Self::BuildingExtensionRegistry => Some("buildingextensions"),
            Self::JobRegistry => Some("jobs"),
            Self::InteractionResponseHandlerRegistry => Some("interactionresponsehandlers"),
            Self::GuardTypeRegistry => Some("guardtypes"),
            Self::ResearchRequirementRegistry => Some("researchrequirementtypes"),
            Self::ResearchEffectRegistry => Some("researcheffecttypes"),
            Self::ResearchCostRegistry => Some("researchcosttypes"),
            Self::ColonyEventRegistry => Some("colonyeventtypes"),
            Self::ColonyEventDescriptionRegistry => Some("colonyeventdesctypes"),
            Self::RecipeTypeRegistry => Some("recipetypeentries"),
            Self::CraftingTypeRegistry => Some("craftingtypes"),
            Self::QuestRewardRegistry => Some("questrewards"),
            Self::QuestObjectiveRegistry => Some("questobjectives"),
            Self::QuestTriggerRegistry => Some("questtriggers"),
            Self::QuestDialogueAnswerRegistry => Some("questanswerresults"),
            Self::HappinessTypeRegistry => Some("happinessfactortypes"),
            Self::HappinessFunctionRegistry => Some("happinessfunction"),
            Self::EquipmentTypeRegistry => Some("equipmenttypes"),
            _ => None,
        }
    }

    /// The spec of the registry this slot is, when it is one.
    pub fn registry(self) -> Option<&'static Registry> {
        by_path(self.registry_path()?)
    }
}

/// The table: 33 rows, interface order, `ENTRIES[i].slot == Slot::ALL[i]`.
pub static ENTRIES: [Entry; 33] = [
    row(Slot::ColonyManager, "IMinecoloniesAPI.java:42; CommonMinecoloniesAPIImpl.java:54,85-90", Raccord::Held(Role::Colonies)),
    row(Slot::CitizenDataManager, "IMinecoloniesAPI.java:44; CommonMinecoloniesAPIImpl.java:55,92-97", Raccord::Ported("crate::manager_01")),
    row(Slot::MobAIRegistry, "IMinecoloniesAPI.java:46; CommonMinecoloniesAPIImpl.java:56,99-104", Raccord::Missing("M-1 — IMobAIRegistry registers Function<mob, Goal> producers; a wasm mod cannot hand a game entity to a closure")),
    row(Slot::PathNavigateRegistry, "IMinecoloniesAPI.java:48; CommonMinecoloniesAPIImpl.java:57,106-111 -> IPathNavigateRegistry.java:22-23", Raccord::Ported("crate::registries")),
    row(Slot::BuildingDataManager, "IMinecoloniesAPI.java:50; CommonMinecoloniesAPIImpl.java:61,113-118", Raccord::Ported("crate::manager_02")),
    row(Slot::BuildingRegistry, "IMinecoloniesAPI.java:52; CommonMinecoloniesAPIImpl.java:59,120-125,216-222", Raccord::Held(Role::Registry)),
    row(Slot::BuildingExtensionRegistry, "IMinecoloniesAPI.java:54; CommonMinecoloniesAPIImpl.java:60,127-132,223-229", Raccord::Held(Role::Registry)),
    row(Slot::JobDataManager, "IMinecoloniesAPI.java:56; CommonMinecoloniesAPIImpl.java:62,134-138", Raccord::Ported("crate::jobs")),
    row(Slot::JobRegistry, "IMinecoloniesAPI.java:58; CommonMinecoloniesAPIImpl.java:64,140-144,230-236", Raccord::Held(Role::Registry)),
    row(Slot::InteractionResponseHandlerRegistry, "IMinecoloniesAPI.java:60; CommonMinecoloniesAPIImpl.java:66,146-150,245-251", Raccord::Held(Role::Registry)),
    row(Slot::GuardTypeDataManager, "IMinecoloniesAPI.java:62; CommonMinecoloniesAPIImpl.java:63,152-156", Raccord::Ported("crate::manager_02")),
    row(Slot::GuardTypeRegistry, "IMinecoloniesAPI.java:64; CommonMinecoloniesAPIImpl.java:65,158-162,237-244", Raccord::Held(Role::Registry)),
    row(Slot::ModelTypeRegistry, "IMinecoloniesAPI.java:66; CommonMinecoloniesAPIImpl.java:164-168 (null at :167); ClientMinecoloniesAPIImpl.java:9,11-15", Raccord::NullsOnServer("crate::registries")),
    row(Slot::Config, "IMinecoloniesAPI.java:68; CommonMinecoloniesAPIImpl.java:170-174 -> core/MineColonies.java:291", Raccord::Missing("M-2 — `Configuration` is a Forge config tree (`server.*`, `client.*`); the port has no config and prices nothing at zero")),
    row(Slot::FurnaceRecipes, "IMinecoloniesAPI.java:70; CommonMinecoloniesAPIImpl.java:176-180 -> core/util/FurnaceRecipes.java:91", Raccord::Ported("crate::util::furnace")),
    row(Slot::InteractionResponseHandlerDataManager, "IMinecoloniesAPI.java:72; CommonMinecoloniesAPIImpl.java:67,182-186; IInteractionResponseHandlerDataManager.java:13,29", Raccord::Ported("crate::colony_modules")),
    row(Slot::GlobalResearchTree, "IMinecoloniesAPI.java:74; CommonMinecoloniesAPIImpl.java:70 (static),188-192", Raccord::Held(Role::Research)),
    row(Slot::ResearchRequirementRegistry, "IMinecoloniesAPI.java:76; CommonMinecoloniesAPIImpl.java:71,194-195,276-280", Raccord::Held(Role::Registry)),
    row(Slot::ResearchEffectRegistry, "IMinecoloniesAPI.java:78; CommonMinecoloniesAPIImpl.java:72,197-198,281-285", Raccord::Held(Role::Registry)),
    row(Slot::ResearchCostRegistry, "IMinecoloniesAPI.java:80; CommonMinecoloniesAPIImpl.java:73,200-204,286-290", Raccord::Held(Role::Registry)),
    row(Slot::ColonyEventRegistry, "IMinecoloniesAPI.java:82; CommonMinecoloniesAPIImpl.java:68,328-332,252-257", Raccord::Held(Role::Registry)),
    row(Slot::ColonyEventDescriptionRegistry, "IMinecoloniesAPI.java:84; CommonMinecoloniesAPIImpl.java:69,334-338,258-263", Raccord::Held(Role::Registry)),
    row(Slot::RecipeTypeRegistry, "IMinecoloniesAPI.java:86; CommonMinecoloniesAPIImpl.java:74,340-344,270-275", Raccord::Held(Role::Registry)),
    row(Slot::CraftingTypeRegistry, "IMinecoloniesAPI.java:88; CommonMinecoloniesAPIImpl.java:75,346-350,265-269", Raccord::Held(Role::Registry)),
    row(Slot::QuestRewardRegistry, "IMinecoloniesAPI.java:90; CommonMinecoloniesAPIImpl.java:77,352-356,297-302", Raccord::Held(Role::Registry)),
    row(Slot::QuestObjectiveRegistry, "IMinecoloniesAPI.java:92; CommonMinecoloniesAPIImpl.java:76,358-362,291-296", Raccord::Held(Role::Registry)),
    row(Slot::QuestTriggerRegistry, "IMinecoloniesAPI.java:94; CommonMinecoloniesAPIImpl.java:78,364-368,303-308", Raccord::Held(Role::Registry)),
    row(Slot::QuestDialogueAnswerRegistry, "IMinecoloniesAPI.java:96; CommonMinecoloniesAPIImpl.java:79,370-374,309-314", Raccord::Held(Role::Registry)),
    row(Slot::HappinessTypeRegistry, "IMinecoloniesAPI.java:98; CommonMinecoloniesAPIImpl.java:80,376-380,315-320", Raccord::Held(Role::Registry)),
    row(Slot::HappinessFunctionRegistry, "IMinecoloniesAPI.java:100; CommonMinecoloniesAPIImpl.java:81,382-386,321-325", Raccord::Held(Role::Registry)),
    row(Slot::OnRegistryNewRegistry, "IMinecoloniesAPI.java:102; CommonMinecoloniesAPIImpl.java:206-326; core/MineColonies.java:184-188", Raccord::Method),
    row(Slot::EquipmentTypeRegistry, "IMinecoloniesAPI.java:104; CommonMinecoloniesAPIImpl.java:58,388-392,209-215", Raccord::Held(Role::Registry)),
    row(Slot::EventBus, "IMinecoloniesAPI.java:106; CommonMinecoloniesAPIImpl.java:83,394-398", Raccord::Held(Role::Events)),
];

/// The row of one slot — indexed, because [`ENTRIES`] is in [`Slot::ALL`] order
/// (`every_slot_has_its_row` pins the two together).
pub fn entry(slot: Slot) -> &'static Entry {
    &ENTRIES[slot as usize]
}

/// One field of `CommonMinecoloniesAPIImpl`, for the construction order.
pub struct Field {
    /// Which slot it backs.
    pub slot: Slot,
    /// The Java field name, which is not always the getter's: `interactionDataManager`
    /// backs `getInteractionResponseHandlerDataManager` (`:67,182-186`).
    pub name: &'static str,
    /// `CommonMinecoloniesAPIImpl.java:ligne`.
    pub java: &'static str,
    /// `true` for the one `static` (`:70`), set before any instance exists.
    pub statique: bool,
}

/// The ten non-registry fields, **in declaration order** (`:54-57`, `:61-63`, `:67`,
/// `:70`, `:83`). The 19 `IForgeRegistry` fields are interleaved in the file and are
/// `null` until `onRegistryNewRegistry`, so nothing is built for them here.
pub static FIELDS: [Field; 10] = [
    Field { slot: Slot::ColonyManager, name: "colonyManager", java: "CommonMinecoloniesAPIImpl.java:54", statique: false },
    Field { slot: Slot::CitizenDataManager, name: "citizenDataManager", java: "CommonMinecoloniesAPIImpl.java:55", statique: false },
    Field { slot: Slot::MobAIRegistry, name: "mobAIRegistry", java: "CommonMinecoloniesAPIImpl.java:56", statique: false },
    Field { slot: Slot::PathNavigateRegistry, name: "pathNavigateRegistry", java: "CommonMinecoloniesAPIImpl.java:57", statique: false },
    Field { slot: Slot::BuildingDataManager, name: "buildingDataManager", java: "CommonMinecoloniesAPIImpl.java:61", statique: false },
    Field { slot: Slot::JobDataManager, name: "jobDataManager", java: "CommonMinecoloniesAPIImpl.java:62", statique: false },
    Field { slot: Slot::GuardTypeDataManager, name: "guardTypeDataManager", java: "CommonMinecoloniesAPIImpl.java:63", statique: false },
    Field { slot: Slot::InteractionResponseHandlerDataManager, name: "interactionDataManager", java: "CommonMinecoloniesAPIImpl.java:67", statique: false },
    Field { slot: Slot::GlobalResearchTree, name: "globalResearchTree", java: "CommonMinecoloniesAPIImpl.java:70", statique: true },
    Field { slot: Slot::EventBus, name: "eventBus", java: "CommonMinecoloniesAPIImpl.java:83", statique: false },
];

/// What happens, in the order it happens: the ten fields, the proxy write, the
/// registries.
///
/// **The static comes first for a reason that is not the file's order.** Java runs
/// static initialisers at class initialisation, before the first `new` (`:70`), so
/// `globalResearchTree` exists when the constructor's fields run — while `:54-83`
/// shows it in the middle.
///
/// **The last two steps are not the constructor's.** `setApiInstance` is called from
/// `core/MineColonies.java:171-172`; `onRegistryNewRegistry` runs later still, on the
/// `NewRegistryEvent` (`:184-188`). Between them `:170` runs
/// `InteractionValidatorInitializer.init()`, which the port does not have
/// (`MANQUANT.md` M-3) and which fills a registry rather than the object.
pub const EXECUTION_ORDER: [&str; 12] = [
    "globalResearchTree",
    "colonyManager",
    "citizenDataManager",
    "mobAIRegistry",
    "pathNavigateRegistry",
    "buildingDataManager",
    "jobDataManager",
    "guardTypeDataManager",
    "interactionDataManager",
    "eventBus",
    "setApiInstance",
    "onRegistryNewRegistry",
];
