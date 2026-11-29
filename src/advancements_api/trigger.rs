//! The 16 criterion triggers, as the API registers them: id, class, argument,
//! and the keys of the advancement JSON each one reads.
//!
//! Java reference: `api/advancements/AdvancementTriggers.java` (the 16 fields,
//! `:27-42`, and the registration pass, `:47-65`), `api/util/constant/Constants.java`
//! (the 16 id strings, `:73-88`), and the 42 classes under
//! `api/advancements/<trigger>/` (one `…Trigger` and one `…CriterionInstance` per
//! package, and a `…Listeners` in ten of them and in [`super::listener`]).
//!
//! **Order matters twice, and the two orders differ.** [`Trigger::ALL`] is the
//! **registration** order of `AdvancementTriggers.java:27-42` (that is the order
//! `preInit` registers, `:47-65`, and the order a log reads). `Constants.java`
//! lists the same 16 names in a **different** order: `all_barracks_towers`
//! (line 83) sits before `deep_mine` (84) and `max_fields` (85), while
//! `AdvancementTriggers` constructs `MAX_FIELDS`, then `DEEP_MINE`, then
//! `ALL_TOWERS` (`:37-39`). Neither order is wrong — one is the constant block,
//! the other the initializer — and `tests.rs` pins both so a row cannot be
//! moved silently.
//!
//! **The id is not the class name.** `AllTowersTrigger` registers as
//! `minecolonies:all_barracks_towers` (`Constants.java:83`), and
//! `PlaceStructureTrigger` registers as `…:structure_placed`
//! (`Constants.java:74`). A row's `"trigger"` string is the *id*, never the
//! class.
//!
//! **A trigger is not an advancement.** One trigger serves several rows:
//! `complete_build_request` carries **41** of the 73 criteria the generated data
//! holds, and `open_gui_window` carries **none** — it is registered
//! (`AdvancementTriggers.java:30`, `:52`) and no advancement ever names it.
//! [`Decl::criteria`] is that count, measured on
//! `src/datagen/generated/minecolonies/data/minecolonies/advancements/`.
//!
//! **What a trigger is for the port.** It is the *shape of an announcement*: the
//! argument list of its `trigger(...)` method ([`Argument`]) and the keys its
//! criterion instance can be narrowed with ([`Decl::keys`]). The comparison
//! itself is [`super::criterion::Instance::test`], which hands the pair to
//! `crate::advancements::state::Event::accepts` rather than retyping it.

use crate::advancements::state::Event;

use super::criterion::Argument;

/// The namespace every id of `Constants.java:73-88` is built in
/// (`Constants.MOD_ID`), and the one `new ResourceLocation(Constants.MOD_ID, …)`
/// passes to every criterion instance.
pub const NAMESPACE: &str = "minecolonies";

/// The 16 triggers, **in the order `AdvancementTriggers.java:27-42` constructs
/// them**, which is also the order `preInit` registers them (`:47-65`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum Trigger {
    /// `AdvancementTriggers.java:27`, `Constants.java:73`.
    SupplyPlaced,
    /// `:28`, `Constants.java:74`.
    StructurePlaced,
    /// `:29`, `Constants.java:75`.
    CreateBuildRequest,
    /// `:30`, `Constants.java:76`.
    OpenGuiWindow,
    /// `:31`, `Constants.java:77`.
    ClickGuiButton,
    /// `:32`, `Constants.java:78`.
    CitizenEatFood,
    /// `:33`, `Constants.java:79`.
    BuildingAddRecipe,
    /// `:34`, `Constants.java:80`.
    CompleteBuildRequest,
    /// `:35`, `Constants.java:81`.
    ColonyPopulation,
    /// `:36`, `Constants.java:82`.
    ArmyPopulation,
    /// `:37`, `Constants.java:85`.
    MaxFields,
    /// `:38`, `Constants.java:84`.
    DeepMine,
    /// `:39`, `Constants.java:83`.
    AllBarracksTowers,
    /// `:40`, `Constants.java:86`.
    CitizenBury,
    /// `:41`, `Constants.java:87`.
    CitizenResurrect,
    /// `:42`, `Constants.java:88`.
    UndertakerTotem,
}

/// One registered trigger: everything a caller needs to find it in a row, and
/// nothing about what it means.
#[derive(Clone, Copy, Debug)]
// exhaustive: this port's own table, one row per trigger
pub struct Decl {
    /// The enum arm, so a table lookup and an enum can be compared.
    pub trigger: Trigger,
    /// The bare name of `Constants.java` — what the criterion instance passes as
    /// the `ResourceLocation` path.
    pub bare: &'static str,
    /// The full registry id a row's `"trigger"` field holds.
    pub id: &'static str,
    /// The `AdvancementTriggers` field, for a reader coming from the Java side.
    pub field: &'static str,
    /// The criterion-instance class, whose `test(...)` this module ports.
    pub class: &'static str,
    /// The `…Trigger` class of the package: the object
    /// `AdvancementTriggers.java:27-42` constructs and `:47-65` registers,
    /// whose `trigger(player, …)` list is [`Decl::argument`]. Named so the
    /// package's three classes are all on the table, not only the two that
    /// decide a condition.
    pub trigger_class: &'static str,
    /// Where that class is declared, so the name is a citation and not a word.
    pub trigger_source: &'static str,
    /// The `trigger(...)` parameter list, after the `ServerPlayer`.
    pub argument: Argument,
    /// The `conditions` keys `deserializeFromJson` reads, in the order it asks
    /// for them. A key outside this list is **ignored** by Java, silently.
    pub keys: &'static [&'static str],
    /// How many criteria of the generated advancement data name this trigger
    /// (73 in total, 62 advancements).
    pub criteria: usize,
    /// Where the `test(...)` this trigger's criterion performs is written.
    pub test: &'static str,
    /// Where its `deserializeFromJson` is written.
    pub deserialize: &'static str,
    /// Where the id string is defined.
    pub source: &'static str,
}

/// The 16 rows. Read [`Decl::criteria`] as "how much of the data hangs here".
///
/// A `static`, not a `const`: [`Trigger::decl`] answers a **reference**, and a
/// reference into a `const` array would be a reference to a temporary built at
/// each call site, which does not outlive it.
pub static TRIGGERS: [Decl; 16] = [
    // `Constants.java:73`, constructed `AdvancementTriggers.java:27`.
    Decl {
        trigger: Trigger::SupplyPlaced,
        bare: "supply_placed",
        id: "minecolonies:supply_placed",
        field: "PLACE_SUPPLY",
        class: "PlaceSupplyCriterionInstance",
        trigger_class: "PlaceSupplyTrigger",
        trigger_source: "PlaceSupplyTrigger.java:14",
        argument: Argument::None,
        keys: &[],
        criteria: 2,
        test: "PlaceSupplyListeners.java:16-19",
        deserialize: "PlaceSupplyTrigger.java:34-39",
        source: "Constants.java:73",
    },
    Decl {
        trigger: Trigger::StructurePlaced,
        bare: "structure_placed",
        id: "minecolonies:structure_placed",
        field: "PLACE_STRUCTURE",
        class: "PlaceStructureCriterionInstance",
        trigger_class: "PlaceStructureTrigger",
        trigger_source: "PlaceStructureTrigger.java:14",
        argument: Argument::Hut,
        keys: &["hut_name"],
        criteria: 1,
        test: "PlaceStructureCriterionInstance.java:42-50",
        deserialize: "PlaceStructureCriterionInstance.java:52-62",
        source: "Constants.java:74",
    },
    Decl {
        trigger: Trigger::CreateBuildRequest,
        bare: "create_build_request",
        id: "minecolonies:create_build_request",
        field: "CREATE_BUILD_REQUEST",
        class: "CreateBuildRequestCriterionInstance",
        trigger_class: "CreateBuildRequestTrigger",
        trigger_source: "CreateBuildRequestTrigger.java:13",
        argument: Argument::HutAndLevel,
        keys: &["hut_name", "level"],
        criteria: 1,
        test: "CreateBuildRequestCriterionInstance.java:56-69",
        deserialize: "CreateBuildRequestCriterionInstance.java:71-87",
        source: "Constants.java:75",
    },
    Decl {
        trigger: Trigger::OpenGuiWindow,
        bare: "open_gui_window",
        id: "minecolonies:open_gui_window",
        field: "OPEN_GUI_WINDOW",
        class: "OpenGuiWindowCriterionInstance",
        trigger_class: "OpenGuiWindowTrigger",
        trigger_source: "OpenGuiWindowTrigger.java:14",
        argument: Argument::Window,
        keys: &["window_resource_location"],
        // Registered and never named by a row: the 62 advancements use 15 of 16.
        criteria: 0,
        test: "OpenGuiWindowCriterionInstance.java:43-46",
        deserialize: "OpenGuiWindowCriterionInstance.java:48-58",
        source: "Constants.java:76",
    },
    Decl {
        trigger: Trigger::ClickGuiButton,
        bare: "click_gui_button",
        id: "minecolonies:click_gui_button",
        field: "CLICK_GUI_BUTTON",
        class: "ClickGuiButtonCriterionInstance",
        trigger_class: "ClickGuiButtonTrigger",
        trigger_source: "ClickGuiButtonTrigger.java:11",
        argument: Argument::ButtonAndWindow,
        keys: &["button_id", "window_resource_location"],
        criteria: 3,
        test: "ClickGuiButtonCriterionInstance.java:56-68",
        deserialize: "ClickGuiButtonCriterionInstance.java:70-85",
        source: "Constants.java:77",
    },
    Decl {
        trigger: Trigger::CitizenEatFood,
        bare: "citizen_eat_food",
        id: "minecolonies:citizen_eat_food",
        field: "CITIZEN_EAT_FOOD",
        class: "CitizenEatFoodCriterionInstance",
        trigger_class: "CitizenEatFoodTrigger",
        trigger_source: "CitizenEatFoodTrigger.java:11",
        argument: Argument::Item,
        keys: &["items"],
        criteria: 2,
        test: "CitizenEatFoodCriterionInstance.java:39-54",
        deserialize: "CitizenEatFoodCriterionInstance.java:56-66",
        source: "Constants.java:78",
    },
    Decl {
        trigger: Trigger::BuildingAddRecipe,
        bare: "building_add_recipe",
        id: "minecolonies:building_add_recipe",
        field: "BUILDING_ADD_RECIPE",
        class: "BuildingAddRecipeCriterionInstance",
        trigger_class: "BuildingAddRecipeTrigger",
        trigger_source: "BuildingAddRecipeTrigger.java:15",
        argument: Argument::Recipe,
        keys: &["items", "crafting_size"],
        criteria: 7,
        test: "BuildingAddRecipeCriterionInstance.java:57-80",
        deserialize: "BuildingAddRecipeCriterionInstance.java:82-97",
        source: "Constants.java:79",
    },
    Decl {
        trigger: Trigger::CompleteBuildRequest,
        bare: "complete_build_request",
        id: "minecolonies:complete_build_request",
        field: "COMPLETE_BUILD_REQUEST",
        class: "CompleteBuildRequestCriterionInstance",
        trigger_class: "CompleteBuildRequestTrigger",
        trigger_source: "CompleteBuildRequestTrigger.java:11",
        argument: Argument::HutAndLevel,
        keys: &["hut_name", "level"],
        // 41 of the 73 criteria: the tree is mostly "a hut reached a level".
        criteria: 41,
        test: "CompleteBuildRequestCriterionInstance.java:56-68",
        deserialize: "CompleteBuildRequestCriterionInstance.java:70-86",
        source: "Constants.java:80",
    },
    Decl {
        trigger: Trigger::ColonyPopulation,
        bare: "colony_population",
        id: "minecolonies:colony_population",
        field: "COLONY_POPULATION",
        class: "ColonyPopulationCriterionInstance",
        trigger_class: "ColonyPopulationTrigger",
        trigger_source: "ColonyPopulationTrigger.java:11",
        argument: Argument::Count,
        keys: &["population_count"],
        criteria: 5,
        test: "ColonyPopulationCriterionInstance.java:36-40",
        deserialize: "ColonyPopulationCriterionInstance.java:42-48",
        source: "Constants.java:81",
    },
    Decl {
        trigger: Trigger::ArmyPopulation,
        bare: "army_population",
        id: "minecolonies:army_population",
        field: "ARMY_POPULATION",
        class: "ArmyPopulationCriterionInstance",
        trigger_class: "ArmyPopulationTrigger",
        trigger_source: "ArmyPopulationTrigger.java:14",
        argument: Argument::Count,
        keys: &["population_count"],
        criteria: 3,
        test: "ArmyPopulationCriterionInstance.java:36-40",
        deserialize: "ArmyPopulationCriterionInstance.java:42-48",
        source: "Constants.java:82",
    },
    Decl {
        trigger: Trigger::MaxFields,
        bare: "max_fields",
        id: "minecolonies:max_fields",
        field: "MAX_FIELDS",
        class: "MaxFieldsCriterionInstance",
        trigger_class: "MaxFieldsTrigger",
        trigger_source: "MaxFieldsTrigger.java:15",
        argument: Argument::None,
        keys: &[],
        criteria: 1,
        test: "MaxFieldsTrigger.java:28-35",
        deserialize: "MaxFieldsTrigger.java:37-42",
        source: "Constants.java:85",
    },
    Decl {
        trigger: Trigger::DeepMine,
        bare: "deep_mine",
        id: "minecolonies:deep_mine",
        field: "DEEP_MINE",
        class: "DeepMineCriterionInstance",
        trigger_class: "DeepMineTrigger",
        trigger_source: "DeepMineTrigger.java:15",
        argument: Argument::None,
        keys: &[],
        criteria: 1,
        test: "DeepMineTrigger.java:28-35",
        deserialize: "DeepMineTrigger.java:37-42",
        source: "Constants.java:84",
    },
    Decl {
        trigger: Trigger::AllBarracksTowers,
        bare: "all_barracks_towers",
        id: "minecolonies:all_barracks_towers",
        field: "ALL_TOWERS",
        class: "AllTowersCriterionInstance",
        trigger_class: "AllTowersTrigger",
        trigger_source: "AllTowersTrigger.java:15",
        argument: Argument::None,
        keys: &[],
        criteria: 1,
        test: "AllTowersTrigger.java:30-37",
        deserialize: "AllTowersTrigger.java:39-44",
        source: "Constants.java:83",
    },
    Decl {
        trigger: Trigger::CitizenBury,
        bare: "citizen_bury",
        id: "minecolonies:citizen_bury",
        field: "CITIZEN_BURY",
        class: "CitizenBuryCriterionInstance",
        trigger_class: "CitizenBuryTrigger",
        trigger_source: "CitizenBuryTrigger.java:15",
        argument: Argument::None,
        keys: &[],
        criteria: 1,
        test: "CitizenBuryTrigger.java:28-35",
        deserialize: "CitizenBuryTrigger.java:37-42",
        source: "Constants.java:86",
    },
    Decl {
        trigger: Trigger::CitizenResurrect,
        bare: "citizen_resurrect",
        id: "minecolonies:citizen_resurrect",
        field: "CITIZEN_RESURRECT",
        class: "CitizenResurrectCriterionInstance",
        trigger_class: "CitizenResurrectTrigger",
        trigger_source: "CitizenResurrectTrigger.java:15",
        argument: Argument::None,
        keys: &[],
        criteria: 1,
        test: "CitizenResurrectTrigger.java:28-35",
        deserialize: "CitizenResurrectTrigger.java:37-42",
        source: "Constants.java:87",
    },
    Decl {
        trigger: Trigger::UndertakerTotem,
        bare: "undertaker_totem",
        id: "minecolonies:undertaker_totem",
        field: "UNDERTAKER_TOTEM",
        class: "UndertakerTotemCriterionInstance",
        trigger_class: "UndertakerTotemTrigger",
        trigger_source: "UndertakerTotemTrigger.java:15",
        argument: Argument::None,
        keys: &[],
        criteria: 1,
        test: "UndertakerTotemTrigger.java:28-35",
        deserialize: "UndertakerTotemTrigger.java:37-42",
        source: "Constants.java:88",
    },
];

impl Trigger {
    /// The 16 arms, in registration order.
    pub const ALL: [Trigger; 16] = [
        Trigger::SupplyPlaced,
        Trigger::StructurePlaced,
        Trigger::CreateBuildRequest,
        Trigger::OpenGuiWindow,
        Trigger::ClickGuiButton,
        Trigger::CitizenEatFood,
        Trigger::BuildingAddRecipe,
        Trigger::CompleteBuildRequest,
        Trigger::ColonyPopulation,
        Trigger::ArmyPopulation,
        Trigger::MaxFields,
        Trigger::DeepMine,
        Trigger::AllBarracksTowers,
        Trigger::CitizenBury,
        Trigger::CitizenResurrect,
        Trigger::UndertakerTotem,
    ];

    /// This trigger's row of [`TRIGGERS`].
    pub fn decl(self) -> &'static Decl {
        // Indexed rather than searched: `TRIGGERS` is in `ALL`'s order and the
        // test `the_table_has_sixteen_rows_in_registration_order` re-checks that
        // on every run, so the two cannot drift.
        &TRIGGERS[self as usize]
    }

    /// The full id a row's `"trigger"` field holds (`Decl::id`).
    pub fn id(self) -> &'static str {
        self.decl().id
    }

    /// The bare path Java passes to `new ResourceLocation(Constants.MOD_ID, …)`.
    pub fn bare(self) -> &'static str {
        self.decl().bare
    }

    /// `AdvancementTriggers.<field>` (`:27-42`).
    pub fn field(self) -> &'static str {
        self.decl().field
    }

    /// The criterion-instance class whose `test(...)` decides.
    pub fn class(self) -> &'static str {
        self.decl().class
    }

    /// The `…Trigger` class of the package: the object that fires, as opposed
    /// to the instance that decides ([`Self::class`]).
    pub fn trigger_class(self) -> &'static str {
        self.decl().trigger_class
    }

    /// The `trigger(...)` parameter list after the player.
    pub fn argument(self) -> Argument {
        self.decl().argument
    }

    /// The `conditions` keys the criterion reads. A key outside this list is
    /// ignored by Java as well — `deserializeFromJson` asks, it does not scan.
    pub fn keys(self) -> &'static [&'static str] {
        self.decl().keys
    }

    /// How many criteria of the generated data name this trigger.
    pub fn criteria(self) -> usize {
        self.decl().criteria
    }

    /// **The resolution.** Parses a row's `"trigger"` string.
    ///
    /// Only the full id is accepted, because that is the only spelling the
    /// generated data ever writes (`"minecolonies:complete_build_request"`).
    /// A bare name is refused rather than guessed: `"complete_build_request"`
    /// in a `"trigger"` field is a hand-edited file, and silently repairing it
    /// would hide the edit. A vanilla trigger (`minecraft:placed_block`, used by
    /// `production/post_and_stash`) is refused too, by name: this table is the
    /// mod's 16, and [`Refusal::OtherNamespace`] says so instead of pretending
    /// the row is broken.
    pub fn from_id(id: &str) -> Result<Trigger, Refusal> {
        if let Some(row) = TRIGGERS.iter().find(|row| row.id == id) {
            return Ok(row.trigger);
        }
        if let Some((namespace, _path)) = id.split_once(':') {
            if namespace != NAMESPACE {
                return Err(Refusal::OtherNamespace {
                    id: id.to_owned(),
                });
            }
            return Err(Refusal::UnknownTrigger {
                id: id.to_owned(),
            });
        }
        Err(Refusal::BareName { id: id.to_owned() })
    }

    /// The trigger an [`Event`] belongs to, which is what a recorder needs to
    /// find the rows a stored event can answer.
    ///
    /// Two events have **no** trigger of this table: `BlockPlaced` is vanilla's
    /// `minecraft:placed_block` (one row, `production/post_and_stash`), and the
    /// two measurements (`Population`, `Army`) are not events at all — they are
    /// [`crate::advancements::condition::Condition::Population`] and `::Army`,
    /// answered from [`crate::advancements::state::ColonyState`], never recorded.
    pub fn of_event(event: &Event) -> Option<Trigger> {
        Some(match event {
            Event::SupplyPlaced => Trigger::SupplyPlaced,
            Event::StructurePlaced { .. } => Trigger::StructurePlaced,
            Event::BuildRequested { .. } => Trigger::CreateBuildRequest,
            Event::BuildCompleted { .. } => Trigger::CompleteBuildRequest,
            Event::RecipeAdded { .. } => Trigger::BuildingAddRecipe,
            Event::GuiClicked { .. } => Trigger::ClickGuiButton,
            Event::GuiOpened { .. } => Trigger::OpenGuiWindow,
            Event::FoodEaten { .. } => Trigger::CitizenEatFood,
            Event::CitizenBuried => Trigger::CitizenBury,
            Event::CitizenResurrected => Trigger::CitizenResurrect,
            Event::UndertakerTotem => Trigger::UndertakerTotem,
            Event::DeepMine => Trigger::DeepMine,
            Event::MaxFields => Trigger::MaxFields,
            Event::AllBarracksTowers => Trigger::AllBarracksTowers,
            // Vanilla, and not one of the 16: see the doc above.
            Event::BlockPlaced { .. } => return None,
        })
    }
}

/// Why a `"trigger"` string was not accepted.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// A known namespace, an id no trigger declares.
    UnknownTrigger { id: String },
    /// `minecraft:…` and friends: a vanilla trigger, not this table's business.
    OtherNamespace { id: String },
    /// No namespace at all, so nothing this mod registers can match it.
    BareName { id: String },
}

impl Refusal {
    /// A stable name for logs and tests.
    pub fn name(&self) -> &'static str {
        match self {
            Self::UnknownTrigger { .. } => "trigger.refusal.unknown",
            Self::OtherNamespace { .. } => "trigger.refusal.other_namespace",
            Self::BareName { .. } => "trigger.refusal.bare_name",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_has_sixteen_rows_in_registration_order() {
        assert_eq!(TRIGGERS.len(), 16);
        assert_eq!(Trigger::ALL.len(), TRIGGERS.len());
        for (index, trigger) in Trigger::ALL.iter().enumerate() {
            assert_eq!(TRIGGERS[index].trigger, *trigger, "row {index}");
            // `decl` indexes with `self as usize`; this is the assumption.
            assert_eq!(trigger.decl().trigger, *trigger);
        }
        // `AdvancementTriggers.java:27-42`: supply first, undertaker last.
        assert_eq!(Trigger::ALL[0], Trigger::SupplyPlaced);
        assert_eq!(Trigger::ALL[15], Trigger::UndertakerTotem);
    }

    #[test]
    fn the_constant_block_and_the_initializer_disagree_on_three_rows() {
        // `Constants.java:83-85` lists all_barracks_towers, deep_mine, max_fields;
        // `AdvancementTriggers.java:37-39` constructs max_fields, deep_mine,
        // all_towers. Both orders are real, so both are written down.
        let constants_order: Vec<&str> = vec!["all_barracks_towers", "deep_mine", "max_fields"];
        let registration_order: Vec<&str> = vec!["max_fields", "deep_mine", "all_barracks_towers"];
        assert_ne!(constants_order, registration_order);
        // And the table follows registration, not the constant block.
        assert_eq!(Trigger::ALL[10].bare(), "max_fields");
        assert_eq!(Trigger::ALL[11].bare(), "deep_mine");
        assert_eq!(Trigger::ALL[12].bare(), "all_barracks_towers");
        // Their line numbers are the proof of the first list.
        assert_eq!(Trigger::AllBarracksTowers.decl().source, "Constants.java:83");
        assert_eq!(Trigger::DeepMine.decl().source, "Constants.java:84");
        assert_eq!(Trigger::MaxFields.decl().source, "Constants.java:85");
    }

    #[test]
    fn every_row_names_its_trigger_class_at_the_line_that_declares_it() {
        for trigger in Trigger::ALL {
            let row = trigger.decl();
            assert!(row.trigger_class.ends_with("Trigger"), "{}", row.trigger_class);
            // The citation is a file and a line, and the file is the class's.
            let expected = format!("{}Trigger.java:", row.trigger_class.trim_end_matches("Trigger"));
            assert!(row.trigger_source.starts_with(&expected), "{}", row.trigger_source);
            assert!(
                row.trigger_source
                    .rsplit_once(':')
                    .is_some_and(|(_, line)| !line.is_empty()
                        && line.chars().all(|c| c.is_ascii_digit())),
                "{}",
                row.trigger_source
            );
        }
        // The two whose class name is not the id's, stated once more here.
        assert_eq!(
            Trigger::AllBarracksTowers.trigger_class(),
            "AllTowersTrigger"
        );
        assert_eq!(
            Trigger::StructurePlaced.trigger_class(),
            "PlaceStructureTrigger"
        );
    }

    #[test]
    fn the_class_name_is_not_the_id_and_two_rows_prove_it() {
        // `AllTowersTrigger` -> `all_barracks_towers`.
        assert_eq!(Trigger::AllBarracksTowers.class(), "AllTowersCriterionInstance");
        assert_eq!(Trigger::AllBarracksTowers.id(), "minecolonies:all_barracks_towers");
        // `PlaceStructureTrigger` -> `structure_placed`.
        assert_eq!(Trigger::StructurePlaced.class(), "PlaceStructureCriterionInstance");
        assert_eq!(Trigger::StructurePlaced.id(), "minecolonies:structure_placed");
        // Every id is the namespace plus the bare name, without exception.
        for trigger in Trigger::ALL {
            assert_eq!(trigger.id(), format!("{}:{}", NAMESPACE, trigger.bare()));
        }
    }

    #[test]
    fn a_row_is_found_by_its_full_id_and_nothing_else_is_guessed() {
        assert_eq!(
            Trigger::from_id("minecolonies:complete_build_request"),
            Ok(Trigger::CompleteBuildRequest)
        );
        assert_eq!(
            Trigger::from_id("minecolonies:all_barracks_towers"),
            Ok(Trigger::AllBarracksTowers)
        );
        // A bare name is a hand-edited file, not a resolution.
        assert_eq!(
            Trigger::from_id("complete_build_request"),
            Err(Refusal::BareName {
                id: "complete_build_request".to_owned()
            })
        );
        // Vanilla's `placed_block` is named as such.
        assert_eq!(
            Trigger::from_id("minecraft:placed_block"),
            Err(Refusal::OtherNamespace {
                id: "minecraft:placed_block".to_owned()
            })
        );
        // Our namespace, no such trigger.
        assert_eq!(
            Trigger::from_id("minecolonies:no_such_trigger"),
            Err(Refusal::UnknownTrigger {
                id: "minecolonies:no_such_trigger".to_owned()
            })
        );
    }

    #[test]
    fn the_argument_of_each_trigger_is_the_one_java_declares() {
        use Argument::*;
        // The three `trigger(player, int)` / two-string ones.
        assert_eq!(Trigger::ColonyPopulation.argument(), Count);
        assert_eq!(Trigger::ArmyPopulation.argument(), Count);
        assert_eq!(Trigger::CreateBuildRequest.argument(), HutAndLevel);
        assert_eq!(Trigger::CompleteBuildRequest.argument(), HutAndLevel);
        // The six that take no argument after the player.
        for trigger in [
            Trigger::SupplyPlaced,
            Trigger::MaxFields,
            Trigger::DeepMine,
            Trigger::AllBarracksTowers,
            Trigger::CitizenBury,
            Trigger::CitizenResurrect,
            Trigger::UndertakerTotem,
        ] {
            assert_eq!(trigger.argument(), None, "{trigger:?}");
        }
        // And the ones a condition can narrow.
        assert_eq!(Trigger::StructurePlaced.argument(), Hut);
        assert_eq!(Trigger::ClickGuiButton.argument(), ButtonAndWindow);
        assert_eq!(Trigger::OpenGuiWindow.argument(), Window);
        assert_eq!(Trigger::CitizenEatFood.argument(), Item);
        assert_eq!(Trigger::BuildingAddRecipe.argument(), Recipe);
    }

    #[test]
    fn a_trigger_without_keys_can_only_be_registered_open() {
        for trigger in Trigger::ALL {
            let has_keys = !trigger.keys().is_empty();
            // `keys` and `argument` agree: nothing to narrow with, nothing passed.
            assert_eq!(
                has_keys,
                trigger.argument() != Argument::None,
                "{trigger:?}: keys {has_keys}, argument {:?}",
                trigger.argument()
            );
        }
        assert!(Trigger::SupplyPlaced.keys().is_empty());
        assert_eq!(Trigger::CompleteBuildRequest.keys(), &["hut_name", "level"][..]);
        assert_eq!(
            Trigger::ClickGuiButton.keys(),
            &["button_id", "window_resource_location"][..]
        );
        assert_eq!(Trigger::BuildingAddRecipe.keys(), &["items", "crafting_size"][..]);
    }

    #[test]
    fn one_trigger_carries_no_advancement_and_forty_one_hang_on_one() {
        assert_eq!(Trigger::OpenGuiWindow.criteria(), 0);
        assert_eq!(Trigger::CompleteBuildRequest.criteria(), 41);
        let total: usize = Trigger::ALL.iter().map(|trigger| trigger.criteria()).sum();
        // The mod's own criteria; the two vanilla `placed_block` criteria of
        // `production/post_and_stash` are not in this table.
        assert_eq!(total, 71);
        assert_eq!(total + 2, 73);
        // Only the registered-and-unused one is at zero.
        let unused: Vec<&str> = Trigger::ALL
            .iter()
            .filter(|trigger| trigger.criteria() == 0)
            .map(|trigger| trigger.bare())
            .collect();
        assert_eq!(unused, ["open_gui_window"]);
    }

    #[test]
    fn every_event_of_the_engine_belongs_to_a_trigger_or_is_named_vanilla() {
        let events = [
            Event::SupplyPlaced,
            Event::StructurePlaced { hut: "townhall" },
            Event::BuildRequested { hut: "builder", level: 1 },
            Event::BuildCompleted { hut: "builder", level: 1 },
            Event::RecipeAdded { output: "minecraft:torch", grid: 2 },
            Event::GuiClicked { button: "fulfill", window: "minecolonies:gui/citizen/requests.xml" },
            Event::GuiOpened { window: "minecolonies:gui/citizen/requests.xml" },
            Event::FoodEaten { item: None },
            Event::CitizenBuried,
            Event::CitizenResurrected,
            Event::UndertakerTotem,
            Event::DeepMine,
            Event::MaxFields,
            Event::AllBarracksTowers,
        ];
        let mut seen: Vec<Trigger> = events
            .iter()
            .map(|event| Trigger::of_event(event).expect("a trigger for the event"))
            .collect();
        seen.sort_unstable();
        let mut all = Trigger::ALL.to_vec();
        all.sort_unstable();
        // The 14 event-shaped triggers; `colony_population` and
        // `army_population` are measurements and have no event.
        assert_eq!(seen.len(), 14);
        assert!(all.contains(&Trigger::ColonyPopulation));
        assert!(!seen.contains(&Trigger::ColonyPopulation));
        assert!(!seen.contains(&Trigger::ArmyPopulation));
        // Vanilla, and said so.
        assert_eq!(
            Trigger::of_event(&Event::BlockPlaced { block: "minecolonies:blockstash" }),
            None
        );
    }
}
