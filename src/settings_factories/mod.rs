//! The setting factories: what a factory accepts, what it seeds, and what it refuses,
//! named.
//!
//! Java reference: `api/colony/buildings/modules/settings/` — the five factory
//! interfaces (`IBoolSettingFactory.java`, `IIntSettingFactory.java`,
//! `IBlockSettingFactory.java`, `IStringSettingFactory.java`,
//! `IRecipeSettingFactory.java`, 39/39/40/32/40 lines), the contract they hand back
//! (`ISetting.java:18-186`, `ISettingKey.java:8-21`, `IStringSetting.java:8-39`,
//! `ICraftingSetting.java:14-47`, `ISettingsModuleView.java:9-12`), and the thirteen
//! implementations in `core/colony/buildings/modules/settings/SettingsFactories.java`
//! (671).
//!
//! | Question | Java | Here |
//! | --- | --- | --- |
//! | which factory builds this class? | `getFactoryOutputType()` + `getSerializationId()` | [`Row`], [`TABLE`] |
//! | what does `getNewInstance(…, context…)` accept? | `instanceof` + arity, `I*SettingFactory.java:16-35` | [`Family::accepts`] |
//! | what does it throw, word for word? | `IllegalArgumentException("…")` | [`Family::arity_message`], [`Family::type_message`] |
//! | what does the one-argument constructor seed? | `BoolSetting.java:40-44` and four more | [`seed`] |
//! | is this key the same key? | `SettingKey.equals`, `:48-60` | [`SettingKey`] |
//! | what does the client module do with them? | `SettingsModuleView.java:40-125` | [`view`] |
//!
//! **The value half already exists and is not repeated here.** `building_settings_api`
//! ports `ISetting.getValue`/`copyValue`/`trigger`/`isActive`/`shouldHideWhenInactive`
//! as [`crate::building_settings_api::Value`], the thirteen classes as
//! `SettingKind` (id + shape + gate + hide rule), what a page declares as
//! `page::Decl`, and the map, update and save as `module::Settings`. What was missing
//! is the **factory side** — the door a value comes in by — and the typed key.
//! `IStringSetting` is `Value::Choice` (`choice`, `choices`, `set_choice`, `cycle`,
//! `adopt_choices`) and `ICraftingSetting` is `Value::Recipe` (`recipe_token`,
//! `set_recipe`); `MANQUANT.md` §2-3 says which half of each has no host.
//!
//! **Two things this port found in Java and does not paper over.**
//!
//! 1. The arity clause only tests `context.length < 2` (`IBoolSettingFactory.java:17`),
//!    so a third argument is silently ignored while the message claims "Only 2".
//! 2. `IStringSettingFactory.java:25-26` casts raw — `(String[]) context[0]`,
//!    `(Integer) context[1]` — with no `instanceof` at all. A wrong type there is a
//!    `ClassCastException`, not the `IllegalArgumentException` the other four throw.
//!    [`Refusal::UncheckedCast`] is that other exception, kept apart on purpose.
//!
//! **The variadic door is dead code in the mod.** Grepping `minecolonies-src` for
//! `.getNewInstance(` finds the five settings factories called only from their own
//! `deserialize` (`SettingsFactories.java:56`, `:80`, `:162`, `:187`, `:269`, `:285`,
//! `:331`, `:345`, `:638`, `:662`) with the concrete overload — never through
//! `StandardFactoryController.getNewInstance(TypeToken, FactoryVoidInput.INSTANCE, …)`
//! (`StandardFactoryController.java:349-357`). The only thing that hands a void input
//! over is `getNewInstance(TypeToken)` (`:360-362`), and it passes **no context at all**,
//! which every settings factory answers with the arity clause. The rules below are
//! therefore the **declared** contract, reachable only by another mod that supplies the
//! two arguments itself; the rules a *save* meets are the ones
//! `building_settings_api::value::from_data` already holds.
//!
//! **The call sites that are missing in this tree (measured T-0160, 10/12/2026).**
//!
//! Outside this directory, only `pub mod settings_factories;` (`src/lib.rs:174`)
//! names the module: no production module calls [`merge`], `trigger`, `to_show`
//! or [`Family::new_instance`]. The sites Java really calls cannot be laid from
//! here, and laying one inside this module would be a hollow call:
//!
//! - `merge` is `SettingsModuleView.deserialize` (`SettingsModuleView.java:40-69`:
//!   `putIfAbsent` `:52`, `updateSetting`/`copyValue` `:65-66`). Its Rust pendant
//!   is hand-paired in `Board::open` (`src/ui_window_16/settings.rs:263-271`),
//!   which looks the five town-hall keys up one by one; and `Board::open` itself
//!   has no production caller — only its tests (`settings.rs:412,436,444`), the
//!   town-hall windows being declarations (`src/ui_window_16/mod.rs:71-73`: no
//!   client, no packet). The seam, for a ticket that owns that file: build
//!   `Settings::of(ModuleKey::TownhallSettings)`, parse the payload with
//!   `SettingKey::parse(…, SettingKind::Bool)`, call `merge`, answer
//!   `Refusal::SettingsModuleMissing` when `report.removed` is non-empty, then
//!   read the five `flag(id)` back in `Row::ALL` order. `trigger`
//!   (`SettingsModuleView.java:117-125`) has the same pendant in
//!   `ui_window_16::settings::trigger` (`settings.rs:223`).
//! - `Family::new_instance` is the variadic door above: unreachable in the mod,
//!   and the buffer half that reaches the concrete factories
//!   (`SettingsModuleView.java:47`, `TriggerSettingMessage.java:74`;
//!   `SettingsFactories.java:80,187,285,345,662`) is the unported
//!   `FriendlyByteBuf` codec (`MANQUANT.md` §6). A save meets only
//!   `value::from_data` (`building_settings_api/value.rs:618`), the concrete
//!   `deserialize` overloads (`SettingsFactories.java:56,162,269,331,638`).
//! - `SettingKey::parse` (`SettingsModule.java:63`, `:68`) is hand-stripped in
//!   `apply_compound` (`building_settings_api/module.rs:272,277`).
//!
//! None of those files is in this ticket's `owns`; until one is, the thirteen
//! classes stay constructible and testable, and never constructed by the game.

mod family;
mod key;
mod view;

pub use family::{Arg, Family, Row, TABLE, row, seed};
pub use key::SettingKey;
pub use view::{Click, MergeReport, merge, to_show, trigger};

use crate::building_settings_api::SettingKind;

/// Why a factory, a key or a view operation was refused, named.
///
/// The first three are Java's own clauses and carry Java's exact sentence
/// ([`Refusal::java_message`]); the rest are **port-side names** for what Java does
/// silently or as a different exception.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: eight rules of this module, plus the value module's passed through
pub enum Refusal {
    /// `context.length < 2` (`IBoolSettingFactory.java:17-21` and four siblings).
    TooFewArguments { family: Family, got: usize },
    /// A checked parameter of another class (`:22-31`).
    WrongArgument {
        family: Family,
        position: usize,
        expected: &'static str,
        found: &'static str,
    },
    /// The string factory's raw cast (`IStringSettingFactory.java:25-26`): Java throws
    /// a `ClassCastException` here, with no message of its own.
    UncheckedCast {
        position: usize,
        expected: &'static str,
        found: &'static str,
    },
    /// A key that is not a `ResourceLocation` at all: an empty path, or one holding a
    /// second colon. `new ResourceLocation("")` throws
    /// (`SettingsModule.java:63`), which is Java's "Detected Removed Setting".
    MalformedKey { key: String },
    /// A well-formed key in another namespace (`minecraft:fertilize`): a valid
    /// `ResourceLocation` that matches no declared key, so it is dropped silently
    /// (`SettingsModule.java:68`).
    ForeignKey { key: String },
    /// No setting of the page has this id (`SettingsModuleView.java:119`, where Java
    /// reads `null` and calls `isActive` on it).
    NotDeclared { id: String },
    /// The id is declared, under another class: `SettingKey.equals` compares the class
    /// too (`SettingKey.java:48-60`), so the two keys are not the same key.
    KeyClass {
        id: String,
        declared: SettingKind,
        given: SettingKind,
    },
    /// A list value whose saved index its own list cannot hold: Java's `getValue`
    /// throws `IndexOutOfBoundsException` (`StringSetting.java:73-75`) while
    /// `SettingsModuleView.deserialize` calls it (`:65-66`).
    Unreadable {
        id: String,
        index: usize,
        len: usize,
    },
    /// A rule the **value** module already names, passed through unchanged so a caller
    /// has one error type: `Settings::set` and `Settings::cycle` answer with
    /// `building_settings_api::Refusal`, and re-wrapping their variants here would be a
    /// second copy of the same sentence.
    FromValue(crate::building_settings_api::Refusal),
}

impl Refusal {
    /// A stable name, namespaced like a registry entry so it can never be taken for a
    /// player-facing sentence (`assets/` owns those).
    pub fn name(&self) -> &'static str {
        match self {
            Self::TooFewArguments { .. } => "settings.factory.too_few_arguments",
            Self::WrongArgument { .. } => "settings.factory.wrong_argument",
            Self::UncheckedCast { .. } => "settings.factory.unchecked_cast",
            Self::MalformedKey { .. } => "settings.factory.malformed_key",
            Self::ForeignKey { .. } => "settings.factory.foreign_key",
            Self::NotDeclared { .. } => "settings.factory.not_declared",
            Self::KeyClass { .. } => "settings.factory.key_class",
            Self::Unreadable { .. } => "settings.factory.unreadable",
            Self::FromValue(refusal) => refusal.name(),
        }
    }

    /// The sentence Java puts in its exception, when the refusal is one of its three
    /// clauses — `None` for a `ClassCastException` (the JVM builds that text) and for
    /// the port-side names, which have no Java sentence to quote.
    pub fn java_message(&self) -> Option<&'static str> {
        match self {
            Self::TooFewArguments { family, .. } => Some(family.arity_message()),
            Self::WrongArgument {
                family, position, ..
            } => family.type_message(*position),
            _ => None,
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
        let id = String::from("guardtask");
        let all = [
            Refusal::TooFewArguments {
                family: Family::Bool,
                got: 1,
            },
            Refusal::WrongArgument {
                family: Family::Int,
                position: 0,
                expected: "java.lang.Integer",
                found: "java.lang.Boolean",
            },
            Refusal::UncheckedCast {
                position: 0,
                expected: "java.lang.String[]",
                found: "java.lang.Integer",
            },
            Refusal::MalformedKey {
                key: String::new(),
            },
            Refusal::ForeignKey {
                key: String::from("minecraft:fertilize"),
            },
            Refusal::NotDeclared { id: id.clone() },
            Refusal::KeyClass {
                id: id.clone(),
                declared: SettingKind::Bool,
                given: SettingKind::Int,
            },
            Refusal::Unreadable {
                id,
                index: 9,
                len: 2,
            },
            Refusal::FromValue(crate::building_settings_api::Refusal::NoChoices {
                id: String::from("buildmode"),
            }),
        ];
        for (index, refusal) in all.iter().enumerate() {
            // Every name is namespaced, and the delegated one keeps the value module's
            // prefix on purpose (`settings.refusal.*`), which no name here shares.
            assert!(refusal.name().starts_with("settings."), "{}", refusal.name());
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

    #[test]
    fn only_java_s_own_clauses_quote_a_java_sentence() {
        assert_eq!(
            Refusal::TooFewArguments {
                family: Family::Block,
                got: 0
            }
            .java_message(),
            Some(
                "Unsupported context - Not correct number of parameters. Only 2 are allowed!"
            )
        );
        assert_eq!(
            Refusal::WrongArgument {
                family: Family::Recipe,
                position: 1,
                expected: "java.lang.String",
                found: "java.lang.Integer"
            }
            .java_message(),
            Some("Second parameter is supposed to be a String!"),
            "the text an author sees in the log, without the log's prefix"
        );
        assert_eq!(
            Refusal::UncheckedCast {
                position: 0,
                expected: "java.lang.String[]",
                found: "java.lang.Boolean"
            }
            .java_message(),
            None,
            "a ClassCastException carries no sentence of the factory's"
        );
        assert_eq!(
            Refusal::NotDeclared {
                id: String::from("absent")
            }
            .java_message(),
            None,
            "Java dereferences null here, it does not throw with a message"
        );
    }

    #[test]
    fn the_five_families_and_the_thirteen_classes_agree() {
        let mut counted = 0;
        for kind in SettingKind::ALL {
            let family = Family::of(kind);
            assert!(
                Family::ALL.contains(&family),
                "{kind:?} names a family outside the five"
            );
            counted += 1;
        }
        assert_eq!(counted, 13, "thirteen classes, five factories");
        assert_eq!(
            SettingKind::ALL
                .iter()
                .filter(|kind| Family::of(**kind) == Family::String)
                .count(),
            8,
            "the eight StringSetting subclasses share one factory"
        );
    }
}
