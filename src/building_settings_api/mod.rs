//! The settings a player changes on a hut: what each value is, what it starts at,
//! what is refused, and what a save carries.
//!
//! Java reference: `api/colony/buildings/modules/settings/` — **10 files, 495 lines** —
//! and the fourteen implementations of `core/colony/buildings/modules/settings/` that
//! give those five interfaces their values. Two files carry the contract rather than
//! the screen: `SettingsModule.java` (121, the map, the update, the save) and
//! `SettingsFactories.java` (671, what a value looks like on disk).
//!
//! | File | Question |
//! | --- | --- |
//! | `value` | what a setting holds, what it starts at, and the four rules Java states |
//! | `page` | which of the 21 settings modules carries which of the 61 declarations |
//! | `module` | a page as a value: lookup, update, save, and its place on a building |
//!
//! **No screen.** `ISetting` is half GUI: `getLayoutItem`, `setupHandler` and `render`
//! (`ISetting.java:20-57`) take `Pane`, `BOWindow` and `IBuildingView`, and none of
//! the three exists in `mod_api`. What is left is the value half — `getValue`,
//! `copyValue`, `updateSetting`, `trigger`, `isActive`, `shouldHideWhenInactive`,
//! `getInactiveReason`, `getDefault`, and the index bound `StringSetting` puts on
//! itself. That is what is ported.
//!
//! **The ten API files say nothing about what a player actually sees**, because the
//! values are declared next to the buildings: `.with(key, new BoolSetting(true))` in
//! `BuildingModules.java:55-628`. `page` is that table, and `colony_buildings/
//! MANQUANT.md:46` names it as the missing half of `ModuleKey::is_settings`.
//!
//! **Three premises the brief had, and what the tree says.**
//!
//! 1. *« les bornes »*: there are none on a number. `IntSetting` is a text field that
//!    parses (`IntSetting.java:84-101`) and no factory carries a range; the only
//!    bounds are a choice index and the block filter. [`Refusal`] has no
//!    `OutOfRange { min, max }` for that reason.
//! 2. *25 setting keys*: there are 36 ids over 61 declarations, listed in `page`.
//! 3. *« le contrat, pas l'écran »* holds, with one exception worth knowing: Java
//!    serialises a setting to the client (`SettingsModule.serializeToView`, `:96-104`)
//!    through the same factories as the NBT. The port keeps the NBT half only —
//!    `MANQUANT.md` §3.

mod module;
mod page;
mod value;

pub use module::{Entry, Settings};
pub use page::{Decl, PAGES, Page, SHARED, page_of};
pub use value::{
    BlockFacts, Gate, Initial, NAMESPACE, NotSolid, SettingKind, Shape, Value, int_of_text,
};

/// Why a settings operation was refused, named.
///
/// Every variant is a rule Java states, except the three marked **port-side**: Java
/// drops a bad update silently or throws, and this port answers instead.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// The module key is not a settings page at all. Java's `getModule` answers
    /// null and the caller dereferences it.
    NoSuchPage { key: String },
    /// No setting of this page has this id. **Port-side name** for Java's silent
    /// `if (settings.containsKey(settingKey))` and nothing else
    /// (`SettingsModule.java:109-113`).
    UnknownSetting { id: String },
    /// The value has another shape than the setting. Java compares the class as
    /// half the key (`SettingKey.java:58-59`) and drops the update the same way.
    WrongKind {
        id: String,
        expected: Shape,
        found: Shape,
    },
    /// A name the list does not hold. **Port-side**: Java stores `index = -1` here
    /// and throws on the next read (`StringSetting.java:193-196`, `:73-75`).
    NotAChoice { id: String, value: String },
    /// An index past the list handed to `Settings::set`. Java cannot reach this
    /// from its own UI, and a bad save is clamped at the door instead
    /// (`value::from_data`).
    IndexOutOfList {
        id: String,
        index: usize,
        len: usize,
    },
    /// A list of names with no name: `getDefault` would read `settings.get(0)` of an
    /// empty list (`StringSetting.java:77-81`) and throw.
    NoChoices { id: String },
    /// Every index refused by `isIndexAllowed`, which the beekeeper narrows to
    /// `BOTH` without `BEEKEEP_2` (`BeekeeperCollectionSetting.java:62-66`).
    /// **Port-side name** for Java's "reset to 0 and log" (`:157-161`), which can
    /// leave a setting on an index it refuses.
    NoAllowedChoice { id: String },
    /// A block the filter will not store (`BlockSetting.java:129-142`).
    NotABlock { value: String, why: NotSolid },
    /// A recipe setting with no recipe to fall back to: Java's `getRecipes().get(0)`
    /// on an empty list (`RecipeSetting.java:77`, `:94`).
    NoRecipe { id: String },
    /// A text field that is not a number. Java swallows the exception and changes
    /// nothing (`IntSetting.java:97-100`); the port says which text it refused.
    NotAnInteger { id: String, text: String },
}

impl Refusal {
    /// A stable name, namespaced like a registry entry so it can never be mistaken
    /// for a player-facing sentence (those are `lang` keys, `assets/` owns them).
    pub fn name(&self) -> &'static str {
        match self {
            Self::NoSuchPage { .. } => "settings.refusal.no_such_page",
            Self::UnknownSetting { .. } => "settings.refusal.unknown_setting",
            Self::WrongKind { .. } => "settings.refusal.wrong_kind",
            Self::NotAChoice { .. } => "settings.refusal.not_a_choice",
            Self::IndexOutOfList { .. } => "settings.refusal.index_out_of_list",
            Self::NoChoices { .. } => "settings.refusal.no_choices",
            Self::NoAllowedChoice { .. } => "settings.refusal.no_allowed_choice",
            Self::NotABlock { .. } => "settings.refusal.not_a_block",
            Self::NoRecipe { .. } => "settings.refusal.no_recipe",
            Self::NotAnInteger { .. } => "settings.refusal.not_an_integer",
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
    fn every_refusal_has_its_own_name() {
        let id = String::from("fertilize");
        let all = [
            Refusal::NoSuchPage { key: id.clone() },
            Refusal::UnknownSetting { id: id.clone() },
            Refusal::WrongKind {
                id: id.clone(),
                expected: Shape::Bool,
                found: Shape::Int,
            },
            Refusal::NotAChoice {
                id: id.clone(),
                value: String::from("nope"),
            },
            Refusal::IndexOutOfList {
                id: id.clone(),
                index: 4,
                len: 2,
            },
            Refusal::NoChoices { id: id.clone() },
            Refusal::NoAllowedChoice { id: id.clone() },
            Refusal::NotABlock {
                value: String::from("minecraft:sand"),
                why: NotSolid::Falls,
            },
            Refusal::NoRecipe { id: id.clone() },
            Refusal::NotAnInteger {
                id,
                text: String::from("five"),
            },
        ];
        for (index, refusal) in all.iter().enumerate() {
            assert!(refusal.name().starts_with("settings.refusal."));
            assert_eq!(refusal.to_string(), refusal.name(), "Display is the name");
            for other in &all[index + 1..] {
                assert_ne!(
                    refusal.name(),
                    other.name(),
                    "two refusals share a name, so a log line cannot tell them apart"
                );
            }
        }
    }
}
