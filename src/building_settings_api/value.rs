//! What a setting holds, what it starts at, and the four rules Java states about it.
//!
//! Java reference: `api/colony/buildings/modules/settings/ISetting.java` (186 lines,
//! the contract) and the fourteen classes of
//! `core/colony/buildings/modules/settings/` that implement it.
//!
//! | Question | Java | Here |
//! | --- | --- | --- |
//! | which class is this? | `setting.getClass()`, half the key (`SettingKey.java:58-59`) | [`SettingKind`] |
//! | what does it hold? | one field per class | [`Value`] |
//! | what does it start at? | the constructor's `def` | [`Initial`] |
//! | what is refused? | `isIndexAllowed`, the block filter, `Integer.parseInt` | [`Value::cycle`], [`BlockFacts`], [`int_of_text`] |
//!
//! **`SettingKind` is thirteen values, not eight.** A save writes no class name but
//! a short — the factory's `getSerializationId` (`StandardFactoryController.java:267`)
//! — and the reader looks the factory up by it (`:274-288`). Thirteen ids exist
//! (`SerializationIdentifierConstants.java:51-67`); an unknown one makes Java throw
//! inside `deserialize`, and `SettingsModule` catches it and drops the entry as a
//! *removed setting* (`SettingsModule.java:64-77`). The id is the setting's identity
//! on disk, and [`SettingKind::from_id`] reads it back.
//!
//! **Java has no bounds on an int.** `IntSetting` is a text field that parses
//! (`IntSetting.java:84-101`); nothing clamps it and no factory carries a range. The
//! only real bounds in this API are a choice index
//! (`0 <= index < settings.size()`, `StringSetting.java:164-167`), the block filter's
//! six clauses (`BlockSetting.java:129-142`), and the parse itself: empty is `0`,
//! unparsable changes nothing (`IntSetting.java:87-100`). No `min`/`max` is invented.
//!
//! **Two Java behaviours become refusals here, and both are bugs Java has.** A
//! `StringSetting` set to a name it does not hold stores `index = -1`
//! (`StringSetting.java:193-196`) and the next `getValue` throws (`:73-75`). A
//! `trigger` that finds no allowed index resets to `0` *even when 0 is refused*, with
//! a log line (`:157-161`). [`Value::set_choice`] and [`Value::cycle`] refuse instead.

use crate::colony_requests::Token;
use crate::network::common;
use mod_api::{Compound, Tag};

use super::Refusal;

/// The namespace of every setting key: `new ResourceLocation(Constants.MOD_ID, …)` in
/// all thirty-six declarations, and `Constants.MOD_ID` is `"minecolonies"`
/// (`api/util/constant/Constants.java:13`).
pub const NAMESPACE: &str = "minecolonies";

/// `SerializationIdentifierConstants.STANDARD_TOKEN_ID` (`:8`), the only token
/// factory this port can read: `StandardToken` is a `UUID` saved as two longs
/// (`AbstractTokenFactory.java:25-26`, `:42-43`), which is `requests::Token`.
pub const STANDARD_TOKEN_ID: i16 = 0;

/// The thirteen setting classes, by the id a save carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
// exhaustive: the thirteen factories Java registers, closed on purpose
pub enum SettingKind {
    Bool,
    /// `StringSetting` (`StringSetting.java:31`), the plain list of names.
    String,
    Block,
    Int,
    /// `StringSettingWithDesc`: same shape as [`Self::String`], apart because its
    /// factory id is (`SettingsFactories.java:376`).
    StringWithDescription,
    PatrolMode,
    GuardTask,
    FollowMode,
    BeekeeperCollection,
    CrafterRecipe,
    BuilderMode,
    DynamicTrees,
    /// `RecipeSetting` (`RecipeSetting.java:32`): a recipe token, not a name.
    Recipe,
}

impl SettingKind {
    /// All thirteen, for the tests that hold the table.
    pub const ALL: [SettingKind; 13] = [
        SettingKind::Bool,
        SettingKind::String,
        SettingKind::Block,
        SettingKind::Int,
        SettingKind::StringWithDescription,
        SettingKind::PatrolMode,
        SettingKind::GuardTask,
        SettingKind::FollowMode,
        SettingKind::BeekeeperCollection,
        SettingKind::CrafterRecipe,
        SettingKind::BuilderMode,
        SettingKind::DynamicTrees,
        SettingKind::Recipe,
    ];

    /// The `NType` a save writes (`SerializationIdentifierConstants.java:51-67`).
    pub fn serialisation_id(self) -> i16 {
        match self {
            SettingKind::Bool => 43,
            SettingKind::String => 46,
            SettingKind::Block => 47,
            SettingKind::Int => 48,
            SettingKind::StringWithDescription => 50,
            SettingKind::PatrolMode => 51,
            SettingKind::GuardTask => 52,
            SettingKind::FollowMode => 53,
            SettingKind::BeekeeperCollection => 54,
            SettingKind::CrafterRecipe => 55,
            SettingKind::BuilderMode => 56,
            SettingKind::DynamicTrees => 57,
            SettingKind::Recipe => 59,
        }
    }

    /// The class an id names, or `None` for an id this build does not know — Java's
    /// `IllegalArgumentException` out of `getFactoryForOutput`
    /// (`StandardFactoryController.java:282-287`) and then its removed setting.
    pub fn from_id(id: i16) -> Option<SettingKind> {
        SettingKind::ALL
            .iter()
            .copied()
            .find(|kind| kind.serialisation_id() == id)
    }

    /// What the value looks like, as opposed to which class carries it: the eight
    /// choice classes share [`Shape::Choice`], and only the saved id tells them apart.
    pub fn shape(self) -> Shape {
        match self {
            SettingKind::Bool => Shape::Bool,
            SettingKind::Int | SettingKind::DynamicTrees => Shape::Int,
            SettingKind::Block => Shape::Block,
            SettingKind::Recipe => Shape::Recipe,
            _ => Shape::Choice,
        }
    }

    /// What switches the setting on (`ISetting.isActive`, `ISetting.java:69-72`,
    /// `:164-167`).
    pub fn gate(self) -> Gate {
        match self {
            SettingKind::CrafterRecipe => Gate::Research("minecolonies:effects/recipemodeunlock"),
            SettingKind::BuilderMode => Gate::Research("minecolonies:effects/buildermodeunlock"),
            SettingKind::DynamicTrees => Gate::Mod("dynamictrees"),
            SettingKind::Recipe => Gate::Recipes,
            SettingKind::PatrolMode => Gate::Sibling {
                setting: "guardtask",
                value: "com.minecolonies.core.guard.setting.patrol",
            },
            SettingKind::FollowMode => Gate::Sibling {
                setting: "guardtask",
                value: "com.minecolonies.core.guard.setting.follow",
            },
            _ => Gate::Always,
        }
    }

    /// Whether the row disappears instead of greying out while inactive
    /// (`ISetting.java:81-84`): four classes override it
    /// (`RecipeSetting.java:204-207`, `DynamicTreesSetting.java:35-38`,
    /// `GuardPatrolModeSetting.java:54-57`, `GuardFollowModeSetting.java:52-55`),
    /// `BuilderModeSetting` does not.
    pub fn hides_when_inactive(self) -> bool {
        matches!(
            self,
            SettingKind::Recipe
                | SettingKind::DynamicTrees
                | SettingKind::PatrolMode
                | SettingKind::FollowMode
        )
    }
}

/// What a value looks like. Five, for thirteen classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: five shapes, one per factory family
pub enum Shape {
    Bool,
    Int,
    Choice,
    Block,
    Recipe,
}

/// What switches a setting on (`ISetting.isActive`, `:69-72`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the four conditions Java states, plus none
pub enum Gate {
    /// No override: usable whatever the colony has.
    Always,
    /// The crafting module the setting names holds a recipe
    /// (`RecipeSetting.java:184-188`).
    Recipes,
    /// A research effect, by the id `getEffectStrength` is asked for
    /// (`ResearchConstants.java:157`, `:166-167`).
    Research(&'static str),
    /// A mod that has to be loaded (`DynamicTreesSetting.java:31`).
    Mod(&'static str),
    /// Another setting of the page, and the one name that switches it on
    /// (`GuardFollowModeSetting.java:42`).
    Sibling {
        setting: &'static str,
        value: &'static str,
    },
}

/// What a page starts a setting at: the argument of every `.with(...)` in
/// `BuildingModules.java`, and the `def` half of each two-argument constructor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: one per shape, plus the list the port cannot name
pub enum Initial {
    Bool(bool),
    Int(i32),
    /// The names, in Java's order, and the index that starts selected. Java's
    /// *default* is always the first name (`StringSetting.java:77-81`), which is why
    /// a save never carries one for a list.
    Choice(&'static [&'static str], usize),
    /// A block item's registry name, `minecraft:dirt`.
    Block(&'static str),
    /// The crafting module id a `RecipeSetting` reads its list from
    /// (`new RecipeSetting("custom")`, `BuildingModules.java:286`), no selection.
    Recipe(&'static str),
    /// A list the port cannot name: `BuilderModeSetting` takes its names from
    /// Structurize's iterator registry (`BuilderModeSetting.java:33`, `:45`), which
    /// is not in this crate. Key, class and saved index are kept; the names arrive
    /// by [`Value::adopt_choices`].
    External,
}

impl Initial {
    /// The value a page starts with.
    pub fn value(self) -> Value {
        match self {
            Initial::Bool(value) => Value::Bool(value),
            Initial::Int(value) => Value::Int(value),
            Initial::Choice(names, index) => Value::Choice {
                choices: names.iter().map(|name| (*name).to_owned()).collect(),
                index,
            },
            Initial::Block(item) => Value::Block(item.to_owned()),
            Initial::Recipe(module) => Value::Recipe {
                module: module.to_owned(),
                token: None,
            },
            Initial::External => Value::Choice {
                choices: Vec::new(),
                index: 0,
            },
        }
    }
}

/// One setting's value.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the port's own model of the thirteen classes
pub enum Value {
    Bool(bool),
    Int(i32),
    /// `StringSetting` and its seven relatives (`StringSetting.java:41-46`).
    ///
    /// A value a **page** holds has `index` inside `0..choices.len()` whenever the
    /// list is non-empty. A value decoded from a save may not: Java's constructor
    /// takes the index without checking it (`:66-70`), and the page clamps it on load
    /// (`module::Settings::apply_one`). An empty list is [`Initial::External`] before
    /// its names arrive, and every method that needs a name refuses it as
    /// [`Refusal::NoChoices`].
    Choice { choices: Vec<String>, index: usize },
    /// A block item by registry name (`BlockSetting.java:43-53`). The *item*, not the
    /// state: Java stores a `BlockItem` (`:83-86`) and saves the item id
    /// (`SettingsFactories.java:258`).
    Block(String),
    /// A recipe by token, and the crafting module it is chosen in
    /// (`RecipeSetting.java:37-42`).
    Recipe { module: String, token: Option<Token> },
}

impl Value {
    pub fn shape(&self) -> Shape {
        match self {
            Value::Bool(_) => Shape::Bool,
            Value::Int(_) => Shape::Int,
            Value::Choice { .. } => Shape::Choice,
            Value::Block(_) => Shape::Block,
            Value::Recipe { .. } => Shape::Recipe,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_int(&self) -> Option<i32> {
        match self {
            Value::Int(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_block(&self) -> Option<&str> {
        match self {
            Value::Block(item) => Some(item),
            _ => None,
        }
    }

    /// The chosen name. `None` while the list is not known, and `None` for an index the
    /// list cannot hold — a value read from a save, where Java's `getValue` would throw
    /// (`StringSetting.java:73-75`).
    pub fn choice(&self) -> Option<&str> {
        match self {
            Value::Choice { choices, index } => choices.get(*index).map(String::as_str),
            _ => None,
        }
    }

    pub fn choices(&self) -> &[String] {
        match self {
            Value::Choice { choices, .. } => choices,
            _ => &[],
        }
    }

    fn wrong_shape(&self, id: &str, expected: Shape) -> Refusal {
        Refusal::WrongKind {
            id: id.to_owned(),
            expected,
            found: self.shape(),
        }
    }

    /// `BoolSetting.trigger` (`BoolSetting.java:109-113`): the one setting whose
    /// change needs no argument.
    pub fn toggle(&mut self, id: &str) -> Result<bool, Refusal> {
        match self {
            Value::Bool(value) => {
                *value = !*value;
                Ok(*value)
            }
            other => Err(other.wrong_shape(id, Shape::Bool)),
        }
    }

    /// `StringSetting.set` (`StringSetting.java:193-196`), refusing the `-1` Java
    /// stores for a name it does not hold.
    pub fn set_choice(&mut self, id: &str, name: &str) -> Result<(), Refusal> {
        let found = self.shape();
        let Value::Choice { choices, index } = self else {
            return Err(Refusal::WrongKind {
                id: id.to_owned(),
                expected: Shape::Choice,
                found,
            });
        };
        match choices.iter().position(|choice| choice == name) {
            Some(position) => {
                *index = position;
                Ok(())
            }
            None => Err(Refusal::NotAChoice {
                id: id.to_owned(),
                value: name.to_owned(),
            }),
        }
    }

    /// `StringSetting.trigger` (`StringSetting.java:139-162`): the next *allowed*
    /// index, at most one full turn.
    ///
    /// The predicate is `isIndexAllowed`, which the beekeeper narrows to refuse `BOTH`
    /// until `BEEKEEP_2` is researched (`BeekeeperCollectionSetting.java:62-66`).
    pub fn cycle(&mut self, id: &str, allowed: impl Fn(usize) -> bool) -> Result<usize, Refusal> {
        let found = self.shape();
        let Value::Choice { choices, index } = self else {
            return Err(Refusal::WrongKind {
                id: id.to_owned(),
                expected: Shape::Choice,
                found,
            });
        };
        if choices.is_empty() {
            return Err(Refusal::NoChoices { id: id.to_owned() });
        }
        let length = choices.len();
        for step in 1..=length {
            let candidate = (*index + step) % length;
            if allowed(candidate) {
                *index = candidate;
                return Ok(candidate);
            }
        }
        Err(Refusal::NoAllowedChoice { id: id.to_owned() })
    }

    /// `StringSetting.updateSetting` (`:169-181`): a save or a server replaces the
    /// names, and the index is pulled down when it no longer fits. Java would leave
    /// `index = -1` on an empty list (`:176-179`); the port refuses one.
    pub fn adopt_choices(&mut self, id: &str, names: Vec<String>) -> Result<(), Refusal> {
        if names.is_empty() {
            return Err(Refusal::NoChoices { id: id.to_owned() });
        }
        let found = self.shape();
        let Value::Choice { choices, index } = self else {
            return Err(Refusal::WrongKind {
                id: id.to_owned(),
                expected: Shape::Choice,
                found,
            });
        };
        *choices = names;
        if *index >= choices.len() {
            *index = choices.len() - 1;
        }
        Ok(())
    }

    /// The recipe a setting means, given the recipes its crafting module holds
    /// (`RecipeSetting.getValue`, `:66-79`). Java **rewrites** the selection from a
    /// getter (`:77`); here the fallback is returned and the caller stores it with
    /// [`Value::set_recipe`].
    pub fn recipe_token(&self, id: &str, available: &[Token]) -> Result<Token, Refusal> {
        let found = self.shape();
        let Value::Recipe { token, .. } = self else {
            return Err(Refusal::WrongKind {
                id: id.to_owned(),
                expected: Shape::Recipe,
                found,
            });
        };
        if let Some(token) = token {
            if available.contains(token) {
                return Ok(*token);
            }
        }
        available
            .first()
            .copied()
            .ok_or_else(|| Refusal::NoRecipe { id: id.to_owned() })
    }

    pub fn set_recipe(&mut self, id: &str, token: Token) -> Result<(), Refusal> {
        match self {
            Value::Recipe { token: held, .. } => {
                *held = Some(token);
                Ok(())
            }
            other => Err(other.wrong_shape(id, Shape::Recipe)),
        }
    }

    /// `BlockSetting`'s filter, the only place a candidate block is judged
    /// (`BlockSetting.java:126-152`).
    pub fn set_block(&mut self, id: &str, facts: &BlockFacts<'_>) -> Result<(), Refusal> {
        facts.admit()?;
        match self {
            Value::Block(item) => {
                *item = facts.item.to_owned();
                Ok(())
            }
            other => Err(other.wrong_shape(id, Shape::Block)),
        }
    }

    /// The factory compound a save holds: `SettingsFactories.java:54-67`, `:134-147`,
    /// `:255-260`, `:319-324`, `:617-625`. `initial` is the entry's default, which
    /// four of the five shapes write beside the value; a list's default is its first
    /// name, so it is not written.
    pub fn data(&self, initial: &Value) -> Compound {
        match self {
            Value::Bool(value) => Compound::from([
                ("value".into(), common::boolean(*value)),
                (
                    "default".into(),
                    common::boolean(initial.as_bool().unwrap_or(false)),
                ),
            ]),
            Value::Int(value) => Compound::from([
                ("value".into(), common::int(*value)),
                (
                    "default".into(),
                    common::int(initial.as_int().unwrap_or_default()),
                ),
            ]),
            Value::Choice { choices, index } => {
                let names: Vec<Compound> = choices
                    .iter()
                    .map(|name| Compound::from([("value".into(), common::text(name))]))
                    .collect();
                Compound::from([
                    ("value".into(), common::int(*index as i32)),
                    ("settings".into(), common::records(&names)),
                ])
            }
            Value::Block(item) => Compound::from([
                ("value".into(), common::text(item)),
                (
                    "default".into(),
                    common::text(initial.as_block().unwrap_or_default()),
                ),
            ]),
            Value::Recipe { module, token } => {
                let mut data = Compound::from([("value".into(), common::text(module))]);
                if let Some(token) = token {
                    data.insert("token".into(), token_tag(*token));
                }
                data
            }
        }
    }
}

/// What the game must answer about a candidate block, because `BlockSetting`'s
/// filter asks exactly these six questions (`BlockSetting.java:129-142`) and none of
/// them can be answered without the block registry:
///
/// | clause | Java |
/// | --- | --- |
/// | the item is a block | `item instanceof BlockItem` |
/// | it holds no block entity | `block instanceof EntityBlock` |
/// | it does not fall | `block instanceof FallingBlock` |
/// | it is not a leaf | `state.is(BlockTags.LEAVES)` |
/// | its shape is a full cube | `getShape(…).equals(Shapes.block())` |
/// | it has a collision | `state.blocksMotion()` |
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockFacts<'a> {
    /// The registry name the setting would store.
    pub item: &'a str,
    pub is_block_item: bool,
    pub entity_block: bool,
    pub falling: bool,
    pub leaves: bool,
    pub full_cube: bool,
    pub blocks_motion: bool,
}

impl BlockFacts<'_> {
    /// Admits or refuses the block, in Java's own order — which matters, because a
    /// falling leaf is refused as *falling* and never reaches the shape test.
    pub fn admit(&self) -> Result<(), Refusal> {
        let why = if !self.is_block_item {
            NotSolid::NotABlockItem
        } else if self.entity_block {
            NotSolid::HasBlockEntity
        } else if self.falling {
            NotSolid::Falls
        } else if self.leaves {
            NotSolid::IsLeaf
        } else if !self.full_cube {
            NotSolid::NotFullCube
        } else if !self.blocks_motion {
            NotSolid::NoCollision
        } else {
            return Ok(());
        };
        Err(Refusal::NotABlock {
            value: self.item.to_owned(),
            why,
        })
    }
}

/// Which clause of the block filter refused, in `BlockSetting`'s order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the filter's six clauses
pub enum NotSolid {
    NotABlockItem,
    HasBlockEntity,
    Falls,
    IsLeaf,
    NotFullCube,
    NoCollision,
}

/// `IntSetting`'s text field (`IntSetting.java:84-101`): empty is `0`, a number is
/// itself, anything else changes nothing. Java swallows the exception (`:97-100`);
/// the caller names it.
pub fn int_of_text(text: &str) -> Option<i32> {
    if text.is_empty() {
        return Some(0);
    }
    text.parse().ok()
}

/// A token as the request system saves one: `{NType: 0, Data: {Id_LSB, Id_MSB}}`
/// (`AbstractTokenFactory.java:42-43`, `:55-59`, `StandardFactoryController.java:263-269`).
fn token_tag(token: Token) -> Tag {
    Tag::compound([
        ("NType", Tag::Short(STANDARD_TOKEN_ID)),
        (
            "Data",
            Tag::compound([
                ("Id_LSB", common::long(token.lsb())),
                ("Id_MSB", common::long(token.msb())),
            ]),
        ),
    ])
}

/// The token inside a saved recipe setting, when it is one this port can read. An id
/// it does not know is the `null` Java reads back (`RecipeSetting.java:632-637`).
fn token_of(data: &Compound) -> Option<Token> {
    let nested = common::nested_of(data, "token").ok()?;
    match nested.get(&"NType".into()) {
        Some(Tag::Short(STANDARD_TOKEN_ID)) => {}
        _ => return None,
    }
    let inner = common::nested_of(&nested, "Data").ok()?;
    Some(Token::from_halves(
        common::long_of(&inner, "Id_MSB").ok()?,
        common::long_of(&inner, "Id_LSB").ok()?,
    ))
}

/// Reads a factory compound back: `SettingsFactories.java:54-67`, `:150-163`,
/// `:264-270`, `:327-332`, `:628-639`. `None` when the compound cannot be a value of
/// this kind at all — the caller drops the entry and names it.
///
/// **Absent tags read the way `getBoolean`/`getInt`/`getString` read them**: a missing
/// `value` is `false`/`0`/empty, not "keep what I had" (`:56`, `:331`, `:637`). A save
/// written by this module always carries them.
pub fn from_data(kind: SettingKind, data: &Compound) -> Option<(Value, Value)> {
    let boolean = |key: &'static str| common::bool_of(data, key).unwrap_or(false);
    let integer = |key: &'static str| common::int_of(data, key).unwrap_or_default();
    Some(match kind {
        SettingKind::Bool => (
            Value::Bool(boolean("value")),
            Value::Bool(boolean("default")),
        ),
        SettingKind::Int | SettingKind::DynamicTrees => (
            Value::Int(integer("value")),
            Value::Int(integer("default")),
        ),
        SettingKind::Block => {
            let value = common::text_of(data, "value").ok().filter(|id| !id.is_empty())?;
            let default = common::text_of(data, "default").unwrap_or_else(|_| value.clone());
            (Value::Block(value), Value::Block(default))
        }
        SettingKind::Recipe => {
            let module = common::text_of(data, "value").ok()?;
            let token = token_of(data);
            (
                Value::Recipe {
                    module: module.clone(),
                    token,
                },
                Value::Recipe {
                    module,
                    token: None,
                },
            )
        }
        _ => {
            // The names come from the save, which is how a page synced from a server
            // learns a list the port did not compose (`:169-181`). On the page itself
            // the *declared* names win and only the index is kept — Java calls
            // `updateSetting` on the loaded setting with the declared one as argument,
            // see `module::Settings::apply_one`.
            let mut choices = Vec::new();
            for record in common::records_of(data, "settings").unwrap_or_default() {
                choices.push(common::text_of(record, "value").unwrap_or_default());
            }
            // The index is read as it was saved, **not clamped**: Java's constructor
            // takes `currentIndex` without a bound check (`StringSetting.java:66-70`).
            // The page clamps it against its own names when it loads
            // (`module::Settings::apply_one`, Java's `updateSetting` at `:169-181`).
            // A negative index cannot be a `usize` and reads as `0`.
            let index = integer("value").max(0) as usize;
            (
                Value::Choice {
                    choices: choices.clone(),
                    index,
                },
                Value::Choice { choices, index: 0 },
            )
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    static TASKS: [&str; 4] = [
        "com.minecolonies.core.guard.setting.patrol",
        "com.minecolonies.core.guard.setting.guard",
        "com.minecolonies.core.guard.setting.follow",
        "com.minecolonies.core.guard.setting.patrol_mine",
    ];

    fn solid() -> BlockFacts<'static> {
        BlockFacts {
            item: "minecraft:stone",
            is_block_item: true,
            entity_block: false,
            falling: false,
            leaves: false,
            full_cube: true,
            blocks_motion: true,
        }
    }

    #[test]
    fn the_thirteen_classes_carry_the_ids_a_save_writes() {
        let mut ids: Vec<i16> = SettingKind::ALL.iter().map(|k| k.serialisation_id()).collect();
        ids.sort_unstable();
        assert_eq!(ids, vec![43, 46, 47, 48, 50, 51, 52, 53, 54, 55, 56, 57, 59]);
        for kind in SettingKind::ALL {
            assert_eq!(SettingKind::from_id(kind.serialisation_id()), Some(kind));
        }
        assert_eq!(SettingKind::from_id(44), None, "44 is not a setting factory");
        let choices = SettingKind::ALL
            .iter()
            .filter(|kind| kind.shape() == Shape::Choice)
            .count();
        assert_eq!(choices, 8, "eight classes are lists of names");
    }

    #[test]
    fn a_gate_is_the_condition_java_states_and_four_rows_hide_themselves() {
        assert_eq!(SettingKind::Bool.gate(), Gate::Always);
        assert_eq!(SettingKind::Recipe.gate(), Gate::Recipes);
        assert_eq!(
            SettingKind::CrafterRecipe.gate(),
            Gate::Research("minecolonies:effects/recipemodeunlock")
        );
        assert_eq!(SettingKind::DynamicTrees.gate(), Gate::Mod("dynamictrees"));
        assert_eq!(
            SettingKind::PatrolMode.gate(),
            Gate::Sibling {
                setting: "guardtask",
                value: TASKS[0]
            }
        );
        let hiding: Vec<SettingKind> = SettingKind::ALL
            .iter()
            .copied()
            .filter(|kind| kind.hides_when_inactive())
            .collect();
        assert_eq!(
            hiding,
            vec![
                SettingKind::PatrolMode,
                SettingKind::FollowMode,
                SettingKind::DynamicTrees,
                SettingKind::Recipe
            ],
            "BuilderMode greys out where these four disappear"
        );
    }

    #[test]
    fn a_bool_toggles_and_keeps_the_default_it_was_built_with() {
        let mut value = Initial::Bool(true).value();
        assert_eq!(value.toggle("breeding"), Ok(false));
        let data = value.data(&Initial::Bool(true).value());
        assert_eq!(common::bool_of(&data, "value"), Ok(false));
        assert_eq!(common::bool_of(&data, "default"), Ok(true));
        assert_eq!(value.toggle("breeding"), Ok(true), "the toggle undone");
    }

    #[test]
    fn an_empty_text_is_zero_a_number_is_itself_a_word_changes_nothing() {
        assert_eq!(int_of_text(""), Some(0));
        assert_eq!(int_of_text("-100"), Some(-100));
        assert_eq!(int_of_text("abc"), None, "NumberFormatException, swallowed by Java");
        assert_eq!(int_of_text(" 5"), None, "Integer.parseInt refuses the space too");
        assert_eq!(int_of_text("5x"), None);
    }

    #[test]
    fn a_choice_set_to_a_name_it_does_not_hold_is_refused_not_minus_one() {
        let mut value = Initial::Choice(&TASKS, 0).value();
        assert_eq!(value.set_choice("guardtask", TASKS[2]), Ok(()));
        assert_eq!(value.choice(), Some(TASKS[2]));
        assert_eq!(
            value.set_choice("guardtask", "com.minecolonies.core.guard.setting.none"),
            Err(Refusal::NotAChoice {
                id: "guardtask".to_owned(),
                value: "com.minecolonies.core.guard.setting.none".to_owned()
            })
        );
        assert_eq!(value.choice(), Some(TASKS[2]), "a refused name changes nothing");
    }

    #[test]
    fn cycle_takes_the_next_allowed_index_and_names_the_case_where_none_is() {
        let mut value = Initial::Choice(&TASKS, 1).value();
        assert_eq!(value.cycle("guardtask", |_| true), Ok(2));
        assert_eq!(value.cycle("guardtask", |index| index != 2), Ok(3));
        assert_eq!(value.cycle("guardtask", |index| index != 3), Ok(0));
        assert_eq!(
            value.cycle("guardtask", |_| false),
            Err(Refusal::NoAllowedChoice {
                id: "guardtask".to_owned()
            })
        );
        assert_eq!(value.choice(), Some(TASKS[0]), "the index Java would have moved");
    }

    #[test]
    fn adopting_a_shorter_list_pulls_the_index_down_and_an_empty_list_is_refused() {
        let mut value = Initial::Choice(&TASKS, 3).value();
        assert_eq!(value.adopt_choices("guardtask", vec!["z".to_owned()]), Ok(()));
        assert_eq!(value.choice(), Some("z"), "index 3 clamped to the last name");
        assert_eq!(
            value.adopt_choices("guardtask", Vec::new()),
            Err(Refusal::NoChoices {
                id: "guardtask".to_owned()
            })
        );
        assert_eq!(value.choice(), Some("z"), "a refused list changes nothing");
    }

    #[test]
    fn the_block_filter_refuses_in_java_s_order() {
        assert_eq!(solid().admit(), Ok(()));
        let mut facts = solid();
        facts.is_block_item = false;
        assert_eq!(
            facts.admit(),
            Err(Refusal::NotABlock {
                value: "minecraft:stone".to_owned(),
                why: NotSolid::NotABlockItem
            })
        );
        // Sand falls *and* is not a full cube: the falling clause answers first.
        let mut facts = solid();
        facts.falling = true;
        facts.full_cube = false;
        assert_eq!(
            facts.admit(),
            Err(Refusal::NotABlock {
                value: "minecraft:stone".to_owned(),
                why: NotSolid::Falls
            })
        );
        let mut value = Initial::Block("minecraft:dirt").value();
        let mut facts = solid();
        facts.leaves = true;
        assert_eq!(
            value.set_block("fillblock", &facts),
            Err(Refusal::NotABlock {
                value: "minecraft:stone".to_owned(),
                why: NotSolid::IsLeaf
            })
        );
        assert_eq!(
            value.as_block(),
            Some("minecraft:dirt"),
            "a refused block is not stored"
        );
        facts.item = "minecraft:cobblestone";
        facts.leaves = false;
        assert_eq!(value.set_block("fillblock", &facts), Ok(()));
    }

    #[test]
    fn a_recipe_setting_keeps_its_token_or_falls_back_to_the_first_and_says_so() {
        let first = Token::new(1);
        let second = Token::new(2);
        let mut value = Initial::Recipe("custom").value();
        assert_eq!(
            value.recipe_token("crushermode", &[first, second]),
            Ok(first),
            "nothing selected reads as the first recipe (RecipeSetting.java:77)"
        );
        assert_eq!(value.set_recipe("crushermode", second), Ok(()));
        assert_eq!(value.recipe_token("crushermode", &[first]), Ok(first));
        assert_eq!(
            value.recipe_token("crushermode", &[]),
            Err(Refusal::NoRecipe {
                id: "crushermode".to_owned()
            })
        );
        assert_eq!(
            value.toggle("crushermode"),
            Err(Refusal::WrongKind {
                id: "crushermode".to_owned(),
                expected: Shape::Bool,
                found: Shape::Recipe
            })
        );
    }

    #[test]
    fn every_shape_round_trips_through_its_factory_compound() {
        let cases: Vec<(SettingKind, Value, Value)> = vec![
            (SettingKind::Bool, Value::Bool(true), Value::Bool(false)),
            (SettingKind::Int, Value::Int(-100), Value::Int(6)),
            (
                SettingKind::GuardTask,
                Initial::Choice(&TASKS, 1).value(),
                Initial::Choice(&TASKS, 0).value(),
            ),
            (
                SettingKind::Block,
                Value::Block("minecraft:cobblestone".to_owned()),
                Value::Block("minecraft:dirt".to_owned()),
            ),
            (
                SettingKind::Recipe,
                Value::Recipe {
                    module: "custom".to_owned(),
                    token: Some(Token::from_halves(7, 9)),
                },
                Value::Recipe {
                    module: "custom".to_owned(),
                    token: None,
                },
            ),
        ];
        for (kind, value, initial) in cases {
            let data = value.data(&initial);
            let (read, read_initial) = from_data(kind, &data).expect("a value of its own kind");
            assert_eq!(read, value, "{kind:?} value");
            assert_eq!(read_initial, initial, "{kind:?} default");
        }
    }

    #[test]
    fn an_index_past_the_list_is_kept_as_saved_and_a_missing_one_reads_zero() {
        let names: Vec<Compound> = ["a", "b"]
            .iter()
            .map(|name| Compound::from([("value".into(), common::text(name))]))
            .collect();
        let mut data = Compound::from([("settings".into(), common::records(&names))]);
        data.insert("value".into(), common::int(9));
        let (value, _) = from_data(SettingKind::String, &data).expect("two names");
        assert_eq!(
            value.choice(),
            None,
            "index 9 of two names: Java's constructor keeps it and `getValue` throws (:73-75)"
        );
        let (value, _) = from_data(
            SettingKind::String,
            &Compound::from([("settings".into(), common::records(&names))]),
        )
        .expect("no index at all");
        assert_eq!(value.choice(), Some("a"), "absent index is 0");
        let (empty, _) = from_data(
            SettingKind::String,
            &Compound::from([("settings".into(), common::records(&[]))]),
        )
        .expect("a save that carried no names");
        assert_eq!(empty.choices().len(), 0, "the page keeps its own");
        assert_eq!(
            from_data(
                SettingKind::Block,
                &Compound::from([("value".into(), common::text(""))])
            ),
            None,
            "an empty item id names no block"
        );
    }
}
