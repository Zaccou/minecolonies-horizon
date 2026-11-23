//! One settings page as a value: lookup, update, save, and its place on a building.
//!
//! Java reference: `core/colony/buildings/modules/SettingsModule.java` (121 lines, the
//! server half) and `moduleviews/SettingsModuleView.java` (135, the client half). Both
//! keep the same structure — a `LinkedHashMap<ISettingKey<?>, ISetting<?>>` (`:32`,
//! `:37`) — and both are the one struct below, because what separates them is which
//! side calls `trigger`, and a `Settings` here has no side.
//!
//! | Java | Here |
//! | --- | --- |
//! | `with(key, setting)` (`:49-53`), a `put` | [`Settings::of`], once, from `page` |
//! | `getSetting` (`:35-38`) | [`Settings::value`] |
//! | `getOptionalSetting` (`:41-46`), nothing when inactive | [`Settings::get_if`] |
//! | `getSettingValueOrDefault` (`:117-121`) | [`Settings::flag`], [`Settings::number`] |
//! | `updateSetting` (`:107-114`), a silent drop | [`Settings::set`], which names it |
//! | `serializeNBT` (`:82-93`) / `deserializeNBT` (`:56-79`) | [`Settings::to_compound`] / [`Settings::apply_compound`] |
//!
//! **Two silent drops become answers.** `updateSetting` does nothing when the key is
//! absent (`:109-113`), and `deserializeNBT` logs `"Detected Removed Setting"` and
//! moves on (`:74-77`). A load cannot fail, but it can report: [`Settings::apply_compound`]
//! returns the ids it could not take.
//!
//! **The building connection is one module key, and Java's shape hides the other
//! half.** A settings page *is* a module of the hut — `BuildingEntry` produces it like
//! any other (`BuildingEntry.java:139-145`) — so [`Settings::attach`] puts a
//! `building::Module` under [`Settings::key`] at level 0, the one level every building
//! allows. The **data** does not fit there: `building::Module` saves only its level
//! (`src/building/instance.rs:110-112`), so [`Settings::to_compound`] is what a caller
//! stores beside the building until that module carries an opaque payload
//! (`MANQUANT.md` §1).
//!
//! **The nested layout is real.** `deserializeNBT` reads `compound.getCompound("settings")`
//! when it is there and the compound itself when it is not (`:58`), because a hut saves
//! its modules in one compound while a colony-level page has no wrapper. Both are read.

use crate::building::{Building, Module};
use crate::colony_buildings::ModuleKey;
use crate::colony_requests::Token;
use crate::network::common;
use mod_api::{Compound, Tag};

use super::page;
use super::value::{self, BlockFacts, NAMESPACE, SettingKind, Shape, Value};
use super::Refusal;

/// One setting of a page, with the value it holds and the default it carries.
///
/// The default is **stored, not recomputed**: a save carries it
/// (`SettingsFactories.java:65`, `:323`, `:259`) so that a default which comes from
/// configuration survives a build that would choose another — `DynamicTreesSetting`'s
/// `5` is not the server's `dynamictree.harvestSize` (`DynamicTreesSetting.java:16`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    id: String,
    kind: SettingKind,
    value: Value,
    initial: Value,
}

impl Entry {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn kind(&self) -> SettingKind {
        self.kind
    }

    pub fn value(&self) -> &Value {
        &self.value
    }

    pub fn initial(&self) -> &Value {
        &self.initial
    }

    /// The key a save writes: `"minecolonies:" + id`, the `ResourceLocation` Java
    /// builds in every declaration.
    pub fn key_name(&self) -> String {
        format!("{NAMESPACE}:{}", self.id)
    }

    /// `{NType: <factory id>, Data: <the factory's compound>}`
    /// (`StandardFactoryController.java:263-269`).
    fn saved(&self) -> Compound {
        Compound::from([
            ("NType".into(), Tag::Short(self.kind.serialisation_id())),
            ("Data".into(), common::nested(&self.value.data(&self.initial))),
        ])
    }
}

/// A settings page, with its settings in Java's registration order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    key: ModuleKey,
    entries: Vec<Entry>,
}

impl Settings {
    /// The page of a module key, at its declared defaults.
    ///
    /// [`Refusal::NoSuchPage`] when the key is not a settings module: the twenty-one
    /// are `ModuleKey::is_settings`, and asking a work module for its settings is
    /// Java's null module and then a null dereference.
    pub fn of(key: ModuleKey) -> Result<Settings, Refusal> {
        let declared = page::page_of(key).ok_or_else(|| Refusal::NoSuchPage {
            key: key.key().to_owned(),
        })?;
        let entries = declared
            .decls
            .iter()
            .map(|decl| Entry {
                id: decl.id.to_owned(),
                kind: decl.kind,
                value: decl.value(),
                initial: decl.value(),
            })
            .collect();
        Ok(Settings { key, entries })
    }

    pub fn key(&self) -> ModuleKey {
        self.key
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// `getSetting` (`:35-38`): the entry, active or not.
    pub fn entry(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    pub fn value(&self, id: &str) -> Option<&Value> {
        self.entry(id).map(Entry::value)
    }

    /// `getOptionalSetting` (`:41-46`): nothing at all when `active` says the setting
    /// is off.
    ///
    /// The predicate is the caller's because every `isActive` in Java reads something
    /// this struct does not hold — a research effect, a loaded mod, a sibling setting
    /// (`value::Gate` names which).
    pub fn get_if(&self, id: &str, active: impl Fn(&Settings) -> bool) -> Option<&Value> {
        if !active(self) {
            return None;
        }
        self.value(id)
    }

    /// `getSettingValueOrDefault` (`:117-121`) for a boolean.
    pub fn flag(&self, id: &str) -> Option<bool> {
        self.value(id).and_then(Value::as_bool)
    }

    /// The same for a number.
    pub fn number(&self, id: &str) -> Option<i32> {
        self.value(id).and_then(Value::as_int)
    }

    /// `updateSetting` (`:107-114`), with the two deaths named: an id this page does
    /// not carry, and a value of another shape.
    ///
    /// Java compares the whole key, class included (`SettingKey.java:48-60`), which is
    /// why a `GuardTaskSetting` cannot be stored over a `StringSetting`. Here the class
    /// is the entry's — it decides the saved id — and only the shape has to agree.
    pub fn set(&mut self, id: &str, value: Value) -> Result<(), Refusal> {
        let entry = self.entry_mut(id)?;
        if value.shape() != entry.kind.shape() {
            return Err(Refusal::WrongKind {
                id: id.to_owned(),
                expected: entry.kind.shape(),
                found: value.shape(),
            });
        }
        if let Value::Choice { choices, index } = &value {
            if !choices.is_empty() && *index >= choices.len() {
                return Err(Refusal::IndexOutOfList {
                    id: id.to_owned(),
                    index: *index,
                    len: choices.len(),
                });
            }
        }
        entry.value = value;
        Ok(())
    }

    /// `BoolSetting.trigger` (`BoolSetting.java:109-113`).
    pub fn toggle(&mut self, id: &str) -> Result<bool, Refusal> {
        self.entry_mut(id)?.value.toggle(id)
    }

    /// The int field's path (`IntSetting.java:84-101`): an empty text is `0`, a number
    /// is itself, a word is refused where Java swallows it.
    pub fn set_text(&mut self, id: &str, text: &str) -> Result<(), Refusal> {
        let number = value::int_of_text(text).ok_or_else(|| Refusal::NotAnInteger {
            id: id.to_owned(),
            text: text.to_owned(),
        })?;
        self.set_int(id, number)
    }

    /// A number set without a text field in between. No bound is checked, because Java
    /// has none.
    pub fn set_int(&mut self, id: &str, number: i32) -> Result<(), Refusal> {
        let entry = self.entry_mut(id)?;
        match &mut entry.value {
            Value::Int(held) => {
                *held = number;
                Ok(())
            }
            other => Err(Refusal::WrongKind {
                id: id.to_owned(),
                expected: Shape::Int,
                found: other.shape(),
            }),
        }
    }

    /// `StringSetting.set` (`:193-196`), refusing the `-1` Java stores.
    pub fn choose(&mut self, id: &str, name: &str) -> Result<(), Refusal> {
        self.entry_mut(id)?.value.set_choice(id, name)
    }

    /// `StringSetting.trigger` (`:139-162`), skipping the indices `allowed` refuses.
    pub fn cycle(&mut self, id: &str, allowed: impl Fn(usize) -> bool) -> Result<usize, Refusal> {
        self.entry_mut(id)?.value.cycle(id, allowed)
    }

    /// `BlockSetting`'s filter, then the store (`:144-151`).
    pub fn set_block(&mut self, id: &str, facts: &BlockFacts<'_>) -> Result<(), Refusal> {
        self.entry_mut(id)?.value.set_block(id, facts)
    }

    /// `RecipeSetting`'s selection (`:177-181`).
    pub fn set_recipe(&mut self, id: &str, token: Token) -> Result<(), Refusal> {
        self.entry_mut(id)?.value.set_recipe(id, token)
    }

    /// The page as Java saves it: one `settingslist` of `{key, value}` records
    /// (`:82-93`), in registration order.
    pub fn to_compound(&self) -> Compound {
        let records: Vec<Compound> = self
            .entries
            .iter()
            .map(|entry| {
                Compound::from([
                    ("key".into(), common::text(&entry.key_name())),
                    ("value".into(), Tag::Compound(entry.saved())),
                ])
            })
            .collect();
        Compound::from([("settingslist".into(), common::records(&records))])
    }

    /// Reads a save into this page, `:56-79`, and answers the ids it could not take.
    ///
    /// Tolerant by design, in Java's own three ways: an id this build no longer
    /// declares is dropped (`:74-77`), a setting saved by a factory of another class is
    /// dropped too (its `SettingKey` cannot match, `:67-73`), and the rest is applied
    /// over the declared defaults — `deserializeNBT` never clears the map first. The
    /// returned ids are Java's `"Detected Removed Setting"` lines, named.
    pub fn apply_compound(&mut self, data: &Compound) -> Vec<String> {
        let source = match data.get(&"settings".into()) {
            Some(Tag::Compound(inner)) => inner,
            _ => data,
        };
        let mut dropped = Vec::new();
        let prefix = format!("{NAMESPACE}:");
        for record in common::records_of(source, "settingslist").unwrap_or_default() {
            let Ok(key) = common::text_of(record, "key") else {
                continue;
            };
            match key.strip_prefix(&prefix).map(str::to_owned) {
                // No namespace is another `ResourceLocation` (`minecraft:fertilize`),
                // which Java drops the same way.
                None => dropped.push(key),
                Some(id) if self.apply_one(&id, record) => {}
                Some(id) => dropped.push(id),
            }
        }
        dropped
    }

    /// Puts this page on a building, as the module it is in Java
    /// (`BuildingEntry.java:139-145`). Refused when the hut already carries a module of
    /// that key (`building::Refusal::ModuleDuplicate`), which is Java's second `put` on
    /// the same producer.
    pub fn attach(&self, building: &mut Building) -> Result<(), crate::building::Refusal> {
        let module = Module::new(self.key.key(), 0)
            .expect("every page key is a declared module name, never empty");
        building.attach_module(module)
    }

    fn entry_mut(&mut self, id: &str) -> Result<&mut Entry, Refusal> {
        let index = self
            .entries
            .iter()
            .position(|entry| entry.id == id)
            .ok_or_else(|| Refusal::UnknownSetting { id: id.to_owned() })?;
        Ok(&mut self.entries[index])
    }

    /// One record. `false` when this page cannot take it.
    fn apply_one(&mut self, id: &str, record: &Compound) -> bool {
        let Some(position) = self.entries.iter().position(|entry| entry.id == id) else {
            return false;
        };
        let kind = self.entries[position].kind;
        let Ok(saved) = common::nested_of(record, "value") else {
            return false;
        };
        // The class comes from the id, and an id this build no longer knows is a class
        // that no longer exists: Java cannot build its key either
        // (`StandardFactoryController.java:282-287`).
        let Some(Tag::Short(stored)) = saved.get(&"NType".into()) else {
            return false;
        };
        if SettingKind::from_id(*stored) != Some(kind) {
            return false;
        }
        let Ok(data) = common::nested_of(&saved, "Data") else {
            return false;
        };
        let Some((loaded, loaded_initial)) = value::from_data(kind, &data) else {
            return false;
        };
        // `StringSetting.updateSetting` (`:169-181`) is called on the *loaded* setting
        // with the *declared* one as argument — so the page's names always replace
        // whatever the save carried, its first name is the default, and the saved index
        // is only pulled down when it no longer fits.
        let (value, initial) = match (loaded, &self.entries[position].value) {
            (Value::Choice { index, .. }, Value::Choice { choices: held, .. }) => {
                let index = if held.is_empty() {
                    index
                } else {
                    index.min(held.len() - 1)
                };
                (
                    Value::Choice {
                        choices: held.clone(),
                        index,
                    },
                    Value::Choice {
                        choices: held.clone(),
                        index: 0,
                    },
                )
            }
            (value, _) => (value, loaded_initial),
        };
        self.entries[position].value = value;
        self.entries[position].initial = initial;
        true
    }
}

#[cfg(test)]
mod tests {
    // `Shape` and `Refusal` come through `super::*`: a glob import reaches the
    // parent's own private imports, and naming them twice is E0252.
    use super::super::value::NotSolid;
    use super::*;
    use crate::building::Kind as HutKind;

    fn farmer() -> Settings {
        Settings::of(ModuleKey::FarmerSettings).expect("a farmer page")
    }

    fn record(key: &str, factory: i16, data: Compound) -> Compound {
        Compound::from([
            ("key".into(), common::text(key)),
            (
                "value".into(),
                Tag::Compound(Compound::from([
                    ("NType".into(), Tag::Short(factory)),
                    ("Data".into(), common::nested(&data)),
                ])),
            ),
        ])
    }

    fn save(records: &[Compound]) -> Compound {
        Compound::from([("settingslist".into(), common::records(records))])
    }

    fn cube(item: &'static str) -> BlockFacts<'static> {
        BlockFacts {
            item,
            is_block_item: true,
            entity_block: false,
            falling: false,
            leaves: false,
            full_cube: true,
            blocks_motion: true,
        }
    }

    #[test]
    fn a_page_starts_at_its_declared_defaults_in_java_s_order() {
        let settings = farmer();
        assert_eq!(settings.key(), ModuleKey::FarmerSettings);
        let ids: Vec<&str> = settings.entries().iter().map(Entry::id).collect();
        assert_eq!(ids, vec!["fertilize", "recipemode"], "the LinkedHashMap order");
        assert_eq!(settings.flag("fertilize"), Some(true));
        assert_eq!(
            settings.value("recipemode").and_then(Value::choice),
            Some("com.minecolonies.core.crafting.setting.priority")
        );
        assert_eq!(settings.value("absent"), None);
        assert_eq!(settings.number("fertilize"), None, "a bool is not a number");
        assert_eq!(settings.entries()[0].key_name(), "minecolonies:fertilize");
    }

    #[test]
    fn a_key_that_is_not_a_settings_page_has_no_page() {
        assert_eq!(
            Settings::of(ModuleKey::BuilderWork).err(),
            Some(Refusal::NoSuchPage {
                key: "builder_work".to_owned()
            })
        );
        for key in ModuleKey::ALL.iter().copied().filter(|key| !key.is_settings()) {
            assert!(Settings::of(key).is_err(), "{key} is not a page");
        }
    }

    #[test]
    fn an_unknown_id_a_wrong_shape_and_an_index_past_the_list_are_all_named() {
        let mut settings = farmer();
        assert_eq!(
            settings.set("absent", Value::Bool(true)),
            Err(Refusal::UnknownSetting {
                id: "absent".to_owned()
            })
        );
        assert_eq!(
            settings.set("fertilize", Value::Int(3)),
            Err(Refusal::WrongKind {
                id: "fertilize".to_owned(),
                expected: Shape::Bool,
                found: Shape::Int
            })
        );
        assert_eq!(settings.flag("fertilize"), Some(true), "a refusal changes nothing");
        assert_eq!(
            settings.set(
                "recipemode",
                Value::Choice {
                    choices: vec!["a".to_owned()],
                    index: 4
                }
            ),
            Err(Refusal::IndexOutOfList {
                id: "recipemode".to_owned(),
                index: 4,
                len: 1
            })
        );
    }

    #[test]
    fn a_bool_a_number_and_a_text_all_go_through_the_page() {
        let mut builder = Settings::of(ModuleKey::BuilderSettings).expect("a builder page");
        assert_eq!(builder.toggle("useshears"), Ok(true));
        assert_eq!(
            builder.set_text("useshears", "5"),
            Err(Refusal::WrongKind {
                id: "useshears".to_owned(),
                expected: Shape::Int,
                found: Shape::Bool
            })
        );
        let mut miner = Settings::of(ModuleKey::MinerSettings).expect("a miner page");
        assert_eq!(miner.number("maxdepth"), Some(-100));
        assert_eq!(miner.set_text("maxdepth", ""), Ok(()));
        assert_eq!(miner.number("maxdepth"), Some(0), "an empty text is zero");
        assert_eq!(miner.set_text("maxdepth", "-64"), Ok(()));
        assert_eq!(miner.number("maxdepth"), Some(-64));
        assert_eq!(
            miner.set_text("maxdepth", "-sixty"),
            Err(Refusal::NotAnInteger {
                id: "maxdepth".to_owned(),
                text: "-sixty".to_owned()
            })
        );
        assert_eq!(miner.number("maxdepth"), Some(-64), "a word changes nothing");
    }

    #[test]
    fn a_builder_page_round_trips_its_bool_its_name_list_and_its_block() {
        let mut settings = Settings::of(ModuleKey::BuilderSettings).expect("a builder page");
        settings
            .choose("mode", "com.minecolonies.core.builder.setting.manual")
            .expect("a declared name");
        settings.toggle("useshears").expect("a bool");
        settings
            .set_block("fillblock", &cube("minecraft:cobblestone"))
            .expect("a full cube");
        let saved = settings.to_compound();
        let rows = common::records_of(&saved, "settingslist").unwrap_or_default();
        assert_eq!(rows.len(), 5, "one record per setting, in registration order");
        assert_eq!(
            common::text_of(rows[0], "key"),
            Ok("minecolonies:mode".to_owned())
        );
        let mut read = Settings::of(ModuleKey::BuilderSettings).expect("a builder page");
        assert_eq!(read.apply_compound(&saved), Vec::<String>::new());
        assert_eq!(read, settings, "value and default both came back");
    }

    #[test]
    fn a_crusher_page_round_trips_its_recipe_token_and_its_two_choice_rows() {
        let mut settings = Settings::of(ModuleKey::CrusherSettings).expect("a crusher page");
        let token = Token::from_halves(0x1234_5678, -9);
        settings.set_recipe("crushermode", token).expect("a recipe");
        settings
            .choose("recipemode", "com.minecolonies.core.crafting.setting.maxstock")
            .expect("a name");
        settings.set_int("dailylimit", 64).expect("a number");
        let mut read = Settings::of(ModuleKey::CrusherSettings).expect("a crusher page");
        assert_eq!(read.apply_compound(&settings.to_compound()), Vec::<String>::new());
        assert_eq!(read, settings);
        assert_eq!(
            read.value("crushermode")
                .and_then(|value| value.recipe_token("crushermode", &[token]).ok()),
            Some(token),
            "the token survived its two longs"
        );
    }

    #[test]
    fn the_nested_settings_compound_is_read_before_the_flat_one() {
        let mut nested = Settings::of(ModuleKey::SmelterSettings).expect("a smelter page");
        nested.set_int("warehousemin", 4).expect("a number");
        let inner = nested.to_compound();
        let flat = save(&[record(
            "minecolonies:warehousemin",
            48,
            Compound::from([("value".into(), common::int(99))]),
        )]);
        let mut outer = flat.clone();
        outer.insert("settings".into(), Tag::Compound(inner));
        let mut read = Settings::of(ModuleKey::SmelterSettings).expect("a smelter page");
        assert_eq!(read.apply_compound(&outer), Vec::<String>::new());
        assert_eq!(read.number("warehousemin"), Some(4), "the nested compound wins");
        assert_eq!(read.apply_compound(&flat), Vec::<String>::new());
        assert_eq!(read.number("warehousemin"), Some(99), "the flat one is the fallback");
    }

    #[test]
    fn a_setting_this_build_no_longer_declares_or_saved_by_another_class_is_dropped() {
        let mut settings = farmer();
        let gone = record(
            "minecolonies:ploughing",
            43,
            Compound::from([("value".into(), common::boolean(true))]),
        );
        assert_eq!(
            settings.apply_compound(&save(&[gone])),
            vec!["ploughing".to_owned()]
        );
        let bare = record(
            "fertilize",
            43,
            Compound::from([("value".into(), common::boolean(false))]),
        );
        assert_eq!(
            settings.apply_compound(&save(&[bare])),
            vec!["fertilize".to_owned()],
            "an un-namespaced key is another ResourceLocation"
        );
        // `fertilize` is a BoolSetting (43); this save says Integer (48).
        let wrong = record(
            "minecolonies:fertilize",
            48,
            Compound::from([("value".into(), common::int(1))]),
        );
        assert_eq!(
            settings.apply_compound(&save(&[wrong])),
            vec!["fertilize".to_owned()]
        );
        assert_eq!(settings.flag("fertilize"), Some(true), "the declared default stands");
    }

    #[test]
    fn an_absent_tag_reads_as_java_s_getboolean_and_a_saved_default_wins() {
        let mut settings = farmer();
        let empty = record("minecolonies:fertilize", 43, Compound::new());
        assert_eq!(settings.apply_compound(&save(&[empty])), Vec::<String>::new());
        assert_eq!(settings.flag("fertilize"), Some(false), "a missing value is false");
        assert_eq!(
            settings.entry("fertilize").map(|entry| entry.initial().as_bool()),
            Some(Some(false)),
            "and a missing default too"
        );
        let mut forester = Settings::of(ModuleKey::ForesterSettings).expect("a forester page");
        assert_eq!(forester.number("dynamictreeharvestsize"), Some(5));
        let row = record(
            "minecolonies:dynamictreeharvestsize",
            57,
            Compound::from([
                ("value".into(), common::int(9)),
                ("default".into(), common::int(2)),
            ]),
        );
        assert_eq!(forester.apply_compound(&save(&[row])), Vec::<String>::new());
        assert_eq!(forester.number("dynamictreeharvestsize"), Some(9));
        assert_eq!(
            forester
                .entry("dynamictreeharvestsize")
                .map(|entry| entry.initial().as_int()),
            Some(Some(2)),
            "the configured default, not the table's 5"
        );
    }

    #[test]
    fn the_declared_names_win_over_the_saved_ones_and_the_index_is_pulled_down() {
        let mut settings = Settings::of(ModuleKey::GuardSettings).expect("a guard page");
        // A save that carried no names, with an index: the index is applied to the
        // page's own four names.
        let bare = record(
            "minecolonies:guardtask",
            52,
            Compound::from([
                ("value".into(), common::int(1)),
                ("settings".into(), common::records(&[])),
            ]),
        );
        assert_eq!(settings.apply_compound(&save(&[bare])), Vec::<String>::new());
        assert_eq!(
            settings.value("guardtask").and_then(Value::choice),
            Some("com.minecolonies.core.guard.setting.guard")
        );
        assert_eq!(
            settings.value("guardtask").map(|value| value.choices().len()),
            Some(4),
            "the declared four, not the save's none"
        );
        // A save written by another build, with foreign names and an index past the
        // page's list: Java keeps the declared names and clamps (updateSetting,
        // :169-181).
        let foreign = record(
            "minecolonies:guardtask",
            52,
            Compound::from([
                ("value".into(), common::int(9)),
                (
                    "settings".into(),
                    common::records(&[
                        Compound::from([("value".into(), common::text("x"))]),
                        Compound::from([("value".into(), common::text("y"))]),
                    ]),
                ),
            ]),
        );
        assert_eq!(settings.apply_compound(&save(&[foreign])), Vec::<String>::new());
        assert_eq!(
            settings.value("guardtask").and_then(Value::choice),
            Some("com.minecolonies.core.guard.setting.patrol_mine"),
            "index 9 clamped to the last of the page's four"
        );
        assert_eq!(
            settings
                .entry("guardtask")
                .map(|entry| entry.initial().choice()),
            Some(Some("com.minecolonies.core.guard.setting.patrol")),
            "the default is the first declared name, not the save's"
        );
    }

    #[test]
    fn a_choice_list_the_port_cannot_name_says_so_and_a_refused_block_is_not_stored() {
        let mut settings = Settings::of(ModuleKey::BuilderSettings).expect("a builder page");
        assert_eq!(
            settings.value("buildmode").map(|value| value.choices().len()),
            Some(0),
            "Structurize holds the names, not this crate"
        );
        assert_eq!(
            settings.cycle("buildmode", |_| true),
            Err(Refusal::NoChoices {
                id: "buildmode".to_owned()
            })
        );
        let mut miner = Settings::of(ModuleKey::MinerSettings).expect("a miner page");
        let mut sand = cube("minecraft:sand");
        sand.falling = true;
        assert_eq!(
            miner.set_block("fillblock", &sand),
            Err(Refusal::NotABlock {
                value: "minecraft:sand".to_owned(),
                why: NotSolid::Falls
            })
        );
        assert_eq!(
            miner.value("fillblock").and_then(Value::as_block),
            Some("minecraft:cobblestone"),
            "the miner's own default, not the builder's dirt"
        );
    }

    #[test]
    fn a_page_attaches_to_a_building_once_and_the_second_time_is_refused() {
        let settings = Settings::of(ModuleKey::TownhallSettings).expect("a town hall page");
        let mut building = Building::new(HutKind::TownHall, [10, 64, 10]);
        assert_eq!(settings.attach(&mut building), Ok(()));
        assert_eq!(
            building.module("townhall_settings").map(Module::level),
            Some(0)
        );
        assert_eq!(
            settings.attach(&mut building),
            Err(crate::building::Refusal::ModuleDuplicate {
                key: "townhall_settings".to_owned()
            })
        );
        assert_eq!(building.level(), 0, "a settings module fits an unbuilt hut");
    }
}
