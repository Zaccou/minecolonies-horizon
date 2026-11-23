//! The five factories: the arity clause, the type clause, and the defaults.
//!
//! Java reference: the five `I*SettingFactory.java` interfaces (their
//! `getNewInstance(IFactoryController, FactoryVoidInput, Object... context)` default
//! methods) and the thirteen `getFactoryOutputType`/`getSerializationId`/`getNewInstance`
//! triples in `SettingsFactories.java`.
//!
//! **Position 0 is the value, position 1 is the default — whatever the parameter names
//! say.** The interfaces name them `def` and `current` and call
//! `getNewInstance(def, current)` (`IBoolSettingFactory.java:32-34`); the
//! implementations name the same two parameters `value` and `def` and build
//! `new BoolSetting(value, def)` (`SettingsFactories.java:98-101`). Reading the two
//! files together, `context[0]` becomes the **value** and `context[1]` the **default**,
//! and the `deserialize` path agrees: `getNewInstance(nbt.getBoolean("value"),
//! nbt.getBoolean("default"))` (`:56`) lands in the same two positions. The interfaces'
//! parameter names are the odd ones out; positions are what the code does.
//!
//! **Defaults are a constructor rule, not a factory rule.** A factory never invents a
//! default: `BoolSetting(init)` sets value and default to the same argument
//! (`BoolSetting.java:40-44`), `StringSetting(String…)` starts at index 0 (`:53-57`),
//! `RecipeSetting(module)` has no selected recipe yet (`RecipeSetting.java:48-51`).
//! [`seed`] is those five constructors, one function.

use crate::building_settings_api::{SettingKind, Value};
use crate::colony_requests::Token;

use super::Refusal;

/// One of the five factory interfaces — the things `getNewInstance` is called through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: the five settings factory interfaces Java declares
pub enum Family {
    /// `IBoolSettingFactory.java:11`, `BoolSettingFactory` (`SettingsFactories.java:87`).
    Bool,
    /// `IIntSettingFactory.java:11`, `IntSettingFactory` (`:349`) and
    /// `DynamicTreesSettingFactory` (`:529`).
    Int,
    /// `IStringSettingFactory.java:14`, the one factory of the eight
    /// `StringSetting` subclasses (`:194`, `:376`, `:402`, `:428`, `:454`, `:480`,
    /// `:506`, `:556`).
    String,
    /// `IBlockSettingFactory.java:12`, `BlockSettingFactory` (`:220`).
    Block,
    /// `IRecipeSettingFactory.java:12`, `RecipeSettingFactory` (`:582`).
    Recipe,
}

impl Family {
    /// All five, in the order the api package lists them.
    pub const ALL: [Family; 5] = [
        Family::Bool,
        Family::Int,
        Family::String,
        Family::Block,
        Family::Recipe,
    ];

    /// Which interface builds a class. Total: every one of the thirteen extends one of
    /// the five bases (`BoolSetting`, `IntSetting`, `StringSetting`/`StringSettingWithDesc`,
    /// `BlockSetting`, `RecipeSetting`) — see `SettingsFactories.java:33`, `:113`,
    /// `:298`, `:582` and the thirteen registered factories.
    pub fn of(kind: SettingKind) -> Family {
        match kind {
            SettingKind::Bool => Family::Bool,
            SettingKind::Block => Family::Block,
            SettingKind::Int | SettingKind::DynamicTrees => Family::Int,
            SettingKind::Recipe => Family::Recipe,
            // StringSetting and its seven subclasses, all through
            // `AbstractStringSettingsFactory` (`SettingsFactories.java:113`).
            SettingKind::String
            | SettingKind::StringWithDescription
            | SettingKind::PatrolMode
            | SettingKind::GuardTask
            | SettingKind::FollowMode
            | SettingKind::BeekeeperCollection
            | SettingKind::CrafterRecipe
            | SettingKind::BuilderMode => Family::String,
        }
    }

    /// The interface's Java name, for a log line and for the tests that hold this table.
    pub fn interface_name(self) -> &'static str {
        match self {
            Family::Bool => "IBoolSettingFactory",
            Family::Int => "IIntSettingFactory",
            Family::String => "IStringSettingFactory",
            Family::Block => "IBlockSettingFactory",
            Family::Recipe => "IRecipeSettingFactory",
        }
    }

    /// The exact text of `throw new IllegalArgumentException(...)` for the arity
    /// clause. Four files say "are"; `IStringSettingFactory.java:22` says "is" — the
    /// message a mod author reads in the log is that sentence, so it is kept verbatim.
    pub fn arity_message(self) -> &'static str {
        match self {
            Family::String => {
                "Unsupported context - Not correct number of parameters. Only 2 is allowed!"
            }
            _ => "Unsupported context - Not correct number of parameters. Only 2 are allowed!",
        }
    }

    /// The Java class the `instanceof` tests at one position, or `None` where Java
    /// tests nothing.
    ///
    /// `IStringSettingFactory` has **no** clause at all (`:25-26` casts raw), and every
    /// interface stops after index 1 (`< 2`, not `== 2`), so a third argument is
    /// unchecked for all five.
    pub fn checked_class(self, position: usize) -> Option<&'static str> {
        match (self, position) {
            (Family::Bool, 0) | (Family::Bool, 1) => Some("java.lang.Boolean"),
            (Family::Int, 0) | (Family::Int, 1) => Some("java.lang.Integer"),
            (Family::Block, 0) | (Family::Block, 1) => Some("net.minecraft.world.item.BlockItem"),
            (Family::Recipe, 0) => {
                Some("com.minecolonies.api.colony.requestsystem.token.IToken")
            }
            (Family::Recipe, 1) => Some("java.lang.String"),
            _ => None,
        }
    }

    /// The exact text of the type clause at one position, or `None` where there is no
    /// clause to quote.
    pub fn type_message(self, position: usize) -> Option<&'static str> {
        match (self, position) {
            (Family::Bool, 0) => Some("First parameter is supposed to be a Boolean!"),
            (Family::Bool, 1) => Some("Second parameter is supposed to be a Boolean!"),
            (Family::Int, 0) => Some("First parameter is supposed to be an Integer!"),
            (Family::Int, 1) => Some("Second parameter is supposed to be an Integer!"),
            (Family::Block, 0) => Some("First parameter is supposed to be a BlockItem!"),
            (Family::Block, 1) => Some("Second parameter is supposed to be a BlockItem!"),
            (Family::Recipe, 0) => Some("First parameter is supposed to be an IToken<?>!"),
            (Family::Recipe, 1) => Some("Second parameter is supposed to be a String!"),
            _ => None,
        }
    }

    /// The `IllegalArgumentException` half of `getNewInstance`: `context.length < 2`
    /// first, then the two `instanceof` tests, in that order (`:17-31`).
    ///
    /// A third argument is accepted and ignored, as Java does — the message says
    /// "Only 2" but the clause is `< 2`.
    pub fn accepts(self, context: &[Arg<'_>]) -> Result<(), Refusal> {
        if context.len() < 2 {
            return Err(Refusal::TooFewArguments {
                family: self,
                got: context.len(),
            });
        }
        for position in 0..2 {
            let Some(expected) = self.checked_class(position) else {
                // `IStringSettingFactory` and every position past the second: no clause.
                continue;
            };
            let found = context[position].java_class();
            if found != expected {
                return Err(Refusal::WrongArgument {
                    family: self,
                    position,
                    expected,
                    found,
                });
            }
        }
        Ok(())
    }

    /// The whole factory call: the clauses, then the constructor (`:35`, `:38`).
    pub fn new_instance(self, context: &[Arg<'_>]) -> Result<(Value, Value), Refusal> {
        self.accepts(context)?;
        self.build(context)
    }

    fn build(self, context: &[Arg<'_>]) -> Result<(Value, Value), Refusal> {
        if context.len() < 2 {
            return Err(Refusal::TooFewArguments {
                family: self,
                got: context.len(),
            });
        }
        match self {
            // `new BoolSetting(value, def)` (`SettingsFactories.java:100`).
            Family::Bool => {
                let Arg::Bool(value) = context[0] else {
                    return Err(unchecked(context, 0, "java.lang.Boolean"));
                };
                let Arg::Bool(default) = context[1] else {
                    return Err(unchecked(context, 1, "java.lang.Boolean"));
                };
                Ok((Value::Bool(value), Value::Bool(default)))
            }
            // `new IntSetting(value, def)` (`:360-363`).
            Family::Int => {
                let Arg::Int(value) = context[0] else {
                    return Err(unchecked(context, 0, "java.lang.Integer"));
                };
                let Arg::Int(default) = context[1] else {
                    return Err(unchecked(context, 1, "java.lang.Integer"));
                };
                Ok((Value::Int(value), Value::Int(default)))
            }
            // `new BlockSetting(value, def)` (`:248-251`) — the item's registry name,
            // which the port holds as text; see `MANQUANT.md` §1.
            Family::Block => {
                let Arg::Block(value) = context[0] else {
                    return Err(unchecked(context, 0, "net.minecraft.world.item.BlockItem"));
                };
                let Arg::Block(default) = context[1] else {
                    return Err(unchecked(context, 1, "net.minecraft.world.item.BlockItem"));
                };
                Ok((Value::Block(value.to_owned()), Value::Block(default.to_owned())))
            }
            // `new StringSetting(settings, current)` (`:162`, `StringSetting.java:65-69`):
            // the index is stored as given, and the default is the first name
            // (`:77-81`) — not the current one.
            Family::String => {
                let Arg::Names(names) = context[0] else {
                    return Err(unchecked(context, 0, "java.lang.String[]"));
                };
                let Arg::Int(index) = context[1] else {
                    return Err(unchecked(context, 1, "java.lang.Integer"));
                };
                let choices: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
                Ok((
                    Value::Choice {
                        choices: choices.clone(),
                        index: index.max(0) as usize,
                    },
                    Value::Choice { choices, index: 0 },
                ))
            }
            // `new RecipeSetting(index, craftingModuleId)` (`:638`,
            // `RecipeSetting.java:59-63`): a selected token, and the module it was
            // chosen in.
            Family::Recipe => {
                let Arg::Token(token) = context[0] else {
                    return Err(unchecked(
                        context,
                        0,
                        "com.minecolonies.api.colony.requestsystem.token.IToken",
                    ));
                };
                let Arg::Text(module) = context[1] else {
                    return Err(unchecked(context, 1, "java.lang.String"));
                };
                Ok((
                    Value::Recipe {
                        module: module.to_owned(),
                        token: Some(token),
                    },
                    // A recipe setting has no default token on the wire
                    // (`SettingsFactories.java:617-626` writes `value` and `token`,
                    // never a `default`).
                    Value::Recipe {
                        module: module.to_owned(),
                        token: None,
                    },
                ))
            }
        }
    }
}

/// One argument of `Object... context`, with only the six Java classes the five
/// factories ever test. A container that is not one of them cannot be passed by
/// mistake: the caller has to name what Java's `instanceof` would see.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the six classes the five factories look for
pub enum Arg<'a> {
    /// `java.lang.Boolean`.
    Bool(bool),
    /// `java.lang.Integer`.
    Int(i32),
    /// `net.minecraft.world.item.BlockItem`, by item registry name.
    Block(&'a str),
    /// `java.lang.String[]`, the list a `StringSetting` is built from.
    Names(&'a [&'a str]),
    /// `java.lang.String`.
    Text(&'a str),
    /// `com.minecolonies.api.colony.requestsystem.token.IToken`.
    Token(Token),
}

impl Arg<'_> {
    /// The class `instanceof` would answer with, as a name for a refusal.
    pub fn java_class(&self) -> &'static str {
        match self {
            Arg::Bool(_) => "java.lang.Boolean",
            Arg::Int(_) => "java.lang.Integer",
            Arg::Block(_) => "net.minecraft.world.item.BlockItem",
            Arg::Names(_) => "java.lang.String[]",
            Arg::Text(_) => "java.lang.String",
            Arg::Token(_) => "com.minecolonies.api.colony.requestsystem.token.IToken",
        }
    }
}

/// Java's cast gone wrong: the string factory's `(String[])`/`(Integer)`, or a caller
/// that reached `build` with a shape the clauses let through.
fn unchecked(context: &[Arg<'_>], position: usize, expected: &'static str) -> Refusal {
    Refusal::UncheckedCast {
        position,
        expected,
        found: context
            .get(position)
            .map_or("nothing", |arg| arg.java_class()),
    }
}

/// The one-argument constructors: what a setting starts at when a page writes only a
/// value.
///
/// | class | rule | Java |
/// | --- | --- | --- |
/// | `BoolSetting(init)` | default is the value | `BoolSetting.java:40-44` |
/// | `IntSetting(init)` | default is the value | `IntSetting.java:35-39` |
/// | `BlockSetting(init)` | default is the value | `BlockSetting.java:60-64` |
/// | `StringSetting(names…)` | index 0, and the default is always the first name | `StringSetting.java:53-57`, `:77-81` |
/// | `RecipeSetting(module)` | no recipe selected | `RecipeSetting.java:48-51` |
pub fn seed(value: &Value) -> Value {
    match value {
        Value::Bool(_) | Value::Int(_) | Value::Block(_) => value.clone(),
        Value::Choice { choices, .. } => Value::Choice {
            choices: choices.clone(),
            index: 0,
        },
        Value::Recipe { module, .. } => Value::Recipe {
            module: module.clone(),
            token: None,
        },
    }
}

/// One row of `SettingsFactories.java`: a class, the interface that builds it, the
/// class it builds, and where.
pub struct Row {
    pub kind: SettingKind,
    pub family: Family,
    /// `getFactoryOutputType()`, the `TypeToken` of the class produced.
    pub output: &'static str,
    /// The `IFactory` implementation.
    pub factory: &'static str,
    /// Where that implementation is registered.
    pub at: &'static str,
}

/// The thirteen factories, in the order `SettingsFactories.java` declares them.
pub const TABLE: [Row; 13] = [
    Row { kind: SettingKind::Bool, family: Family::Bool, output: "BoolSetting", factory: "BoolSettingFactory", at: "SettingsFactories.java:87" },
    Row { kind: SettingKind::String, family: Family::String, output: "StringSetting", factory: "StringSettingsFactory", at: "SettingsFactories.java:194" },
    Row { kind: SettingKind::Block, family: Family::Block, output: "BlockSetting", factory: "BlockSettingFactory", at: "SettingsFactories.java:220" },
    Row { kind: SettingKind::Int, family: Family::Int, output: "IntSetting", factory: "IntSettingFactory", at: "SettingsFactories.java:349" },
    Row { kind: SettingKind::StringWithDescription, family: Family::String, output: "StringSettingWithDesc", factory: "StringWithDescSettingsFactory", at: "SettingsFactories.java:376" },
    Row { kind: SettingKind::PatrolMode, family: Family::String, output: "GuardPatrolModeSetting", factory: "GuardPatrolModeSettingFactory", at: "SettingsFactories.java:402" },
    Row { kind: SettingKind::GuardTask, family: Family::String, output: "GuardTaskSetting", factory: "GuardTaskSettingFactory", at: "SettingsFactories.java:428" },
    Row { kind: SettingKind::FollowMode, family: Family::String, output: "GuardFollowModeSetting", factory: "GuardFollowModeSettingFactory", at: "SettingsFactories.java:454" },
    Row { kind: SettingKind::CrafterRecipe, family: Family::String, output: "CrafterRecipeSetting", factory: "CrafterRecipeSettingFactory", at: "SettingsFactories.java:480" },
    Row { kind: SettingKind::BuilderMode, family: Family::String, output: "BuilderModeSetting", factory: "BuilderModeSettingFactory", at: "SettingsFactories.java:506" },
    Row { kind: SettingKind::DynamicTrees, family: Family::Int, output: "DynamicTreesSetting", factory: "DynamicTreesSettingFactory", at: "SettingsFactories.java:529" },
    Row { kind: SettingKind::BeekeeperCollection, family: Family::String, output: "BeekeeperCollectionSetting", factory: "BeekeeperCollectionSettingsFactory", at: "SettingsFactories.java:556" },
    Row { kind: SettingKind::Recipe, family: Family::Recipe, output: "RecipeSetting", factory: "RecipeSettingFactory", at: "SettingsFactories.java:582" },
];

/// The row of a class, or `None` — which for the thirteen known kinds never happens
/// (`TABLE` holds one row each; a test says so).
pub fn row(kind: SettingKind) -> Option<&'static Row> {
    TABLE.iter().find(|row| row.kind == kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    static MODES: [&str; 3] = ["manual", "auto", "both"];

    fn token() -> Token {
        Token::new(0xDEAD_BEEF)
    }

    #[test]
    fn a_bool_breaks_on_its_two_booleans_in_the_other_order_than_it_names_them() {
        // `context[0]` is the *default* to the interface and the *value* to the
        // implementation (`IBoolSettingFactory.java:32-34`, `SettingsFactories.java:100`).
        assert_eq!(
            Family::Bool.new_instance(&[Arg::Bool(true), Arg::Bool(false)]),
            Ok((Value::Bool(true), Value::Bool(false)))
        );
    }

    #[test]
    fn a_short_context_is_the_one_message_four_files_share_and_the_fifth_spells_otherwise() {
        let short = Family::Bool.new_instance(&[Arg::Bool(true)]);
        assert_eq!(
            short,
            Err(Refusal::TooFewArguments {
                family: Family::Bool,
                got: 1
            })
        );
        assert_eq!(
            Family::Bool.new_instance(&[]),
            Err(Refusal::TooFewArguments {
                family: Family::Bool,
                got: 0
            }),
            "an empty context is short too, not a panic on context[0]"
        );
        assert!(Family::Bool
            .arity_message()
            .ends_with("Only 2 are allowed!"));
        assert!(
            Family::String.arity_message().ends_with("Only 2 is allowed!"),
            "IStringSettingFactory.java:22 says 'is', the other four say 'are'"
        );
    }

    #[test]
    fn a_third_argument_is_accepted_and_ignored_even_though_the_message_says_only_two() {
        assert_eq!(
            Family::Int.new_instance(&[Arg::Int(7), Arg::Int(1), Arg::Text("ignored")]),
            Ok((Value::Int(7), Value::Int(1))),
            "the clause is `context.length < 2` (:17), never `!= 2`"
        );
    }

    #[test]
    fn each_checked_family_refuses_the_other_class_at_the_right_position() {
        assert_eq!(
            Family::Int.new_instance(&[Arg::Bool(true), Arg::Int(1)]),
            Err(Refusal::WrongArgument {
                family: Family::Int,
                position: 0,
                expected: "java.lang.Integer",
                found: "java.lang.Boolean"
            })
        );
        assert_eq!(
            Family::Block.new_instance(&[Arg::Block("minecraft:stone"), Arg::Text("stone")]),
            Err(Refusal::WrongArgument {
                family: Family::Block,
                position: 1,
                expected: "net.minecraft.world.item.BlockItem",
                found: "java.lang.String"
            })
        );
        assert_eq!(
            Family::Recipe.new_instance(&[Arg::Text("custom"), Arg::Text("custom")]),
            Err(Refusal::WrongArgument {
                family: Family::Recipe,
                position: 0,
                expected: "com.minecolonies.api.colony.requestsystem.token.IToken",
                found: "java.lang.String"
            })
        );
    }

    #[test]
    fn the_string_factory_has_no_type_clause_so_a_wrong_class_is_a_cast_not_a_refusal() {
        assert_eq!(
            Family::String.accepts(&[Arg::Bool(true), Arg::Bool(false)]),
            Ok(()),
            "IStringSettingFactory tests nothing (:25-26), it casts raw"
        );
        assert_eq!(
            Family::String.new_instance(&[Arg::Bool(true), Arg::Bool(false)]),
            Err(Refusal::UncheckedCast {
                position: 0,
                expected: "java.lang.String[]",
                found: "java.lang.Boolean"
            }),
            "the same failure, as the ClassCastException Java throws"
        );
        assert_eq!(
            Family::String.new_instance(&[Arg::Names(&MODES), Arg::Text("1")]),
            Err(Refusal::UncheckedCast {
                position: 1,
                expected: "java.lang.Integer",
                found: "java.lang.String"
            })
        );
    }

    #[test]
    fn a_string_setting_starts_at_the_index_it_is_given_and_defaults_to_the_first_name() {
        let (value, default) =
            Family::String.new_instance(&[Arg::Names(&MODES), Arg::Int(2)]).expect("a list");
        assert_eq!(value.choice(), Some("both"));
        assert_eq!(
            default.choice(),
            Some("manual"),
            "getDefault is settings.get(0), not the current name (:77-81)"
        );
        assert_eq!(value.choices().len(), 3, "the names are copied, count kept");
        let (negative, _) = Family::String
            .new_instance(&[Arg::Names(&MODES), Arg::Int(-4)])
            .expect("a list");
        assert_eq!(
            negative.choice(),
            Some("manual"),
            "an int Java would store as is has no usize here; 0 is the port's floor"
        );
    }

    #[test]
    fn a_recipe_setting_carries_its_token_and_its_default_carries_none() {
        let (value, default) = Family::Recipe
            .new_instance(&[Arg::Token(token()), Arg::Text("custom")])
            .expect("a recipe");
        assert_eq!(
            value,
            Value::Recipe {
                module: "custom".to_owned(),
                token: Some(token())
            }
        );
        assert_eq!(
            default,
            Value::Recipe {
                module: "custom".to_owned(),
                token: None
            },
            "a saved recipe setting writes no default (SettingsFactories.java:617-626)"
        );
    }

    #[test]
    fn a_block_setting_keeps_the_registry_name_on_both_sides() {
        assert_eq!(
            Family::Block
                .new_instance(&[Arg::Block("minecraft:dirt"), Arg::Block("minecraft:cobblestone")]),
            Ok((
                Value::Block("minecraft:dirt".to_owned()),
                Value::Block("minecraft:cobblestone".to_owned())
            ))
        );
    }

    #[test]
    fn the_thirteen_classes_name_thirteen_factories_and_eight_share_one() {
        assert_eq!(TABLE.len(), 13);
        for kind in SettingKind::ALL {
            let row = row(kind).unwrap_or_else(|| panic!("{kind:?} has no factory row"));
            assert_eq!(row.family, Family::of(kind), "{kind:?} family");
            assert!(
                row.factory.ends_with("Factory"),
                "{} names a class that is not a factory",
                row.factory
            );
            assert!(
                row.at.starts_with("SettingsFactories.java:"),
                "{} has no source",
                row.output
            );
        }
        for family in Family::ALL {
            assert!(
                family.interface_name().starts_with('I')
                    && family.interface_name().ends_with("Factory"),
                "{} is not an interface name",
                family.interface_name()
            );
        }
        let mut outputs: Vec<&str> = TABLE.iter().map(|row| row.output).collect();
        outputs.sort_unstable();
        outputs.dedup();
        assert_eq!(outputs.len(), 13, "two classes share an output name");
        let mut ids: Vec<i16> = TABLE.iter().map(|row| row.kind.serialisation_id()).collect();
        ids.sort_unstable();
        assert_eq!(ids, vec![43, 46, 47, 48, 50, 51, 52, 53, 54, 55, 56, 57, 59]);
    }

    #[test]
    fn seeding_follows_the_one_argument_constructor_of_each_family() {
        assert_eq!(seed(&Value::Bool(true)), Value::Bool(true), "value is its own default");
        assert_eq!(seed(&Value::Int(-100)), Value::Int(-100));
        assert_eq!(
            seed(&Value::Block("minecraft:dirt".to_owned())),
            Value::Block("minecraft:dirt".to_owned())
        );
        let choices = vec!["manual".to_owned(), "auto".to_owned()];
        assert_eq!(
            seed(&Value::Choice {
                choices: choices.clone(),
                index: 1
            })
            .choice(),
            Some("manual"),
            "new StringSetting(names…) starts at index 0 (:53-57)"
        );
        assert_eq!(
            seed(&Value::Recipe {
                module: "custom".to_owned(),
                token: Some(token())
            }),
            Value::Recipe {
                module: "custom".to_owned(),
                token: None
            },
            "new RecipeSetting(module) selects nothing (RecipeSetting.java:48-51)"
        );
    }
}
