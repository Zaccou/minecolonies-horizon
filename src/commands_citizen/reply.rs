//! What the player reads: Java's keys, Java's sentences, and the two lines Java
//! writes as raw literals.
//!
//! Java reference: `CommandTranslationConstants.java:11-73` for the keys,
//! `manual_en_us.json` for the sentences behind them, and
//! `CommandTrackType.java:34`, `:39` for the two messages that are **not**
//! translated — `sendSystemMessage(Component.literal(…))`, typed straight into
//! the code.
//!
//! **Three kinds of line.**
//!
//! | Kind | Example | Here |
//! | --- | --- | --- |
//! | a key, with arguments | `The %s of %s is now %s.` | `Msg::text` |
//! | a raw literal Java builds | `Tracking enabled for pathjobs containing: X` | `Text::literal` |
//! | a port line, for a rule Java leaves to Brigadier or to a crash | "Only a source with an entity can walk" | `port_key` |
//!
//! The `english` of every [`Msg`] is Java's own text, copied from the language
//! file: this crate owns no lang file, so the fallback is the only sentence a
//! player reads until the key is translated, and a paraphrase would be the one
//! thing they ever see. Formatting escapes (`§2`, `§4`) are dropped — a `Text`
//! does not parse legacy codes (`crates/horizon-mod-vocab/src/text/mod.rs:233-236`)
//! — and the words are kept.
//!
//! **The refusals of the six ported commands are not re-worded here.** They are
//! handed to `commands::citizen_admin::reply`, which already owns those
//! sentences; a second copy would be the copy that drifts.

use mod_api::Text;

use crate::commands::citizen_admin;

use super::Refusal;

/// Java's keys, kept verbatim, with the English of `manual_en_us.json`.
pub mod key {
    use crate::commands::reply::Msg;

    /// `CommandTranslationConstants.java:63`, sent by
    /// `CommandCitizenModify.java:86`. Three arguments: the **field**, the
    /// citizen's name, the new value.
    pub const MODIFY_SUCCESS: Msg = Msg {
        key: "com.minecolonies.command.citizenmodify.success",
        english: "The %s of %s is now %s.",
    };
    /// `:71`, sent when tracking starts (`CommandCitizenTrack.java:75`).
    pub const TRACK_ENABLED: Msg = Msg {
        key: "com.minecolonies.command.citizentrack.success.enable",
        english: "Tracking enabled",
    };
    /// `:73`, sent when tracking stops (`:68`).
    pub const TRACK_DISABLED: Msg = Msg {
        key: "com.minecolonies.command.citizentrack.success.disable",
        english: "Tracking disabled",
    };
    /// `:13`, the `IMCOPCommand` refusal (`IMCOPCommand.java:35`).
    pub const NOT_OPERATOR: Msg = Msg {
        key: "com.minecolonies.command.notop",
        english: "Must be OP to use this command.",
    };
    /// `:11`, the creative-mode refusal (`CommandCitizenModify.java:117`).
    pub const REQUIRES_CREATIVE: Msg = Msg {
        key: "com.minecolonies.command.notcreative",
        english: "Must be in Creative Mode to use this command.",
    };
}

/// The port's own lines: the rules Java answers through Brigadier, with silence,
/// or with an exception.
///
/// The keys are `citizens.command.*` — plural — so they cannot collide with the
/// sibling's `citizen.command.*`, whose `usage` line names *its* three trees and
/// not this subtree.
pub mod port_key {
    use crate::commands::reply::Msg;

    /// `citizens` alone (`CommandTree.java:27`: the literal has no executor).
    pub const USAGE: Msg = Msg {
        key: "citizens.command.usage",
        english: "Usage: citizens <info|kill|list|modify|reload|spawnNew|teleport|walk|trackPath|trackPathType>",
    };
    pub const UNKNOWN_SUBCOMMAND: Msg = Msg {
        key: "citizens.command.unknown_subcommand",
        english: "Unknown command: %s",
    };
    /// `UUID.fromString("unknown")` (`CommandCitizenTriggerWalkTo.java:76`, `:141`).
    pub const NOT_AN_ENTITY: Msg = Msg {
        key: "citizens.command.not_an_entity",
        english: "Only a source with an entity can walk, and Java crashes on the console here.",
    };
    /// A mis-typed literal, which Brigadier reports without naming it.
    pub const BAD_LITERAL: Msg = Msg {
        key: "citizens.command.bad_literal",
        english: "Unknown word %s, expected %s",
    };
}

/// The lines of a refusal, in the order they are shown.
pub fn refusal(refusal: &Refusal) -> Vec<Text> {
    match refusal {
        // The colony tree's own: an unknown colony, a bad argument, a rank.
        Refusal::Tree(inner) => crate::commands::reply::refusal(inner),
        // The six ported commands: the sibling's sentences, untouched.
        Refusal::Ported(inner) => citizen_admin::reply::refusal(inner),
        Refusal::MissingSubcommand => vec![port_key::USAGE.text(Vec::new())],
        Refusal::UnknownSubcommand { word } => vec![
            port_key::UNKNOWN_SUBCOMMAND.text(vec![Text::literal(word.as_str())]),
            port_key::USAGE.text(Vec::new()),
        ],
        Refusal::NotOperator => vec![key::NOT_OPERATOR.text(Vec::new())],
        Refusal::RequiresCreative => vec![key::REQUIRES_CREATIVE.text(Vec::new())],
        Refusal::NotAnEntity => vec![port_key::NOT_AN_ENTITY.text(Vec::new())],
        Refusal::BadLiteral { word, expected } => vec![port_key::BAD_LITERAL.text(vec![
            Text::literal(word.as_str()),
            Text::literal(*expected),
        ])],
    }
}

/// `The %s of %s is now %s.` — the field, the citizen, the value
/// (`CommandCitizenModify.java:84-86`).
///
/// The first argument is [`super::modify::FIELD`] and not the operation: Java
/// reads the node at index 5 of the parsed command, which is the `saturation`
/// literal, and the operation sits at index 6.
pub fn modify_success(field: &str, citizen: &str, value: f64) -> Text {
    key::MODIFY_SUCCESS.text(vec![
        Text::literal(field),
        Text::literal(citizen),
        Text::literal(java_double(value)),
    ])
}

/// `Tracking enabled` (`CommandCitizenTrack.java:75`).
pub fn track_enabled() -> Text {
    key::TRACK_ENABLED.text(Vec::new())
}

/// `Tracking disabled` (`:68`).
pub fn track_disabled() -> Text {
    key::TRACK_DISABLED.text(Vec::new())
}

/// `Removed tracking for player` — a raw literal
/// (`CommandTrackType.java:34`), not a key.
pub fn track_type_cleared() -> Text {
    Text::literal("Removed tracking for player")
}

/// `Tracking enabled for pathjobs containing: <name>` — also a raw literal
/// (`CommandTrackType.java:39`), concatenated exactly as Java concatenates it.
pub fn track_type_enabled(name: &str) -> Text {
    Text::literal(format!("Tracking enabled for pathjobs containing: {name}"))
}

/// A `double` the way `String.valueOf(double)` prints it.
///
/// The value travels through `COMMAND_CITIZEN_MODIFY_SUCCESS` as a **string**
/// argument in Java (`CommandCitizenModify.java:62`, `:67`, `:72` all call
/// `String.valueOf(citizen.getSaturation())`), so `42.0` reads as `42.0` and not
/// as `42` — which is what Rust's `f64::to_string` would print, and it is
/// visible to the player. Whole numbers therefore get their `.0` back.
///
/// The guard is the range: a saturation is always in `[0, 60]`, where Java's
/// `Double.toString` and Rust's `{}` agree apart from that trailing `.0`.
pub fn java_double(value: f64) -> String {
    if value.is_finite() && value == value.trunc() && value.abs() < 1e7 {
        format!("{value:.1}")
    } else {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands;
    use mod_api::text::TextContent;

    /// The translation key of a component, which is what a test should hold.
    fn key_of(text: &Text) -> &str {
        if let TextContent::Translatable { key, .. } = &text.content {
            key
        } else {
            panic!("expected a translatable component, got {:?}", text.content)
        }
    }

    /// The English fallback, which is the only sentence a player reads today.
    fn english_of(text: &Text) -> &str {
        if let TextContent::Translatable {
            fallback: Some(fallback),
            ..
        } = &text.content
        {
            fallback
        } else {
            panic!("expected a fallback string, got {:?}", text.content)
        }
    }

    /// The literal text, for the two lines Java does not translate.
    fn literal_of(text: &Text) -> &str {
        if let TextContent::Literal(value) = &text.content {
            value
        } else {
            panic!("expected a literal component, got {:?}", text.content)
        }
    }

    #[test]
    fn java_prints_a_whole_double_with_its_point_zero() {
        assert_eq!(java_double(42.0), "42.0");
        assert_eq!(java_double(0.0), "0.0");
        assert_eq!(java_double(60.0), "60.0");
        assert_eq!(java_double(12.5), "12.5");
        assert_eq!(java_double(42.25), "42.25");
    }

    #[test]
    fn the_modify_line_names_the_field_not_the_operation() {
        let text = modify_success("saturation", "Ada", 42.0);
        assert_eq!(key_of(&text), "com.minecolonies.command.citizenmodify.success");
        assert_eq!(english_of(&text), "The %s of %s is now %s.");
        if let TextContent::Translatable { arguments, .. } = &text.content {
            assert_eq!(arguments.len(), 3);
            assert_eq!(literal_of(&arguments[0]), "saturation");
            assert_eq!(literal_of(&arguments[1]), "Ada");
            assert_eq!(literal_of(&arguments[2]), "42.0");
        } else {
            panic!("expected a translatable component");
        }
    }

    #[test]
    fn the_two_tracking_lines_are_javas_keys() {
        assert_eq!(
            key_of(&track_enabled()),
            "com.minecolonies.command.citizentrack.success.enable"
        );
        assert_eq!(
            key_of(&track_disabled()),
            "com.minecolonies.command.citizentrack.success.disable"
        );
        assert_eq!(english_of(&track_enabled()), "Tracking enabled");
        assert_eq!(english_of(&track_disabled()), "Tracking disabled");
    }

    #[test]
    fn the_two_track_path_type_lines_are_raw_literals() {
        // `Component.literal(…)`, so no key and no fallback: Java's own text.
        assert_eq!(literal_of(&track_type_cleared()), "Removed tracking for player");
        assert_eq!(
            literal_of(&track_type_enabled("PathJobBuilder")),
            "Tracking enabled for pathjobs containing: PathJobBuilder"
        );
    }

    #[test]
    fn a_bad_literal_names_the_word_and_what_was_expected() {
        let lines = refusal(&Refusal::BadLiteral {
            word: "*".to_owned(),
            expected: "=, + or -",
        });
        assert_eq!(lines.len(), 1);
        assert_eq!(key_of(&lines[0]), "citizens.command.bad_literal");
        if let TextContent::Translatable { arguments, .. } = &lines[0].content {
            assert_eq!(literal_of(&arguments[0]), "*");
            assert_eq!(literal_of(&arguments[1]), "=, + or -");
        } else {
            panic!("expected a translatable component");
        }
    }

    #[test]
    fn an_unknown_word_prints_the_usage_of_this_subtree() {
        let lines = refusal(&Refusal::UnknownSubcommand {
            word: "spawn".to_owned(),
        });
        assert_eq!(lines.len(), 2);
        assert_eq!(key_of(&lines[0]), "citizens.command.unknown_subcommand");
        assert_eq!(key_of(&lines[1]), "citizens.command.usage");
        assert!(
            english_of(&lines[1]).contains("trackPathType"),
            "the usage must be this subtree's, not the colony tree's"
        );
    }

    #[test]
    fn the_two_interface_refusals_are_javas_sentences() {
        assert_eq!(
            key_of(&refusal(&Refusal::NotOperator)[0]),
            "com.minecolonies.command.notop"
        );
        assert_eq!(
            key_of(&refusal(&Refusal::RequiresCreative)[0]),
            "com.minecolonies.command.notcreative"
        );
        assert_eq!(
            english_of(&refusal(&Refusal::RequiresCreative)[0]),
            "Must be in Creative Mode to use this command."
        );
    }

    #[test]
    fn a_tree_refusal_keeps_the_colony_trees_wording() {
        // Delegation, not a copy: the same component the colony tree produces.
        assert_eq!(
            refusal(&Refusal::Tree(commands::Refusal::NotAPlayer)),
            commands::reply::refusal(&commands::Refusal::NotAPlayer)
        );
    }

    #[test]
    fn a_ported_refusal_keeps_the_siblings_wording() {
        let inner = citizen_admin::Refusal::UnknownCitizen { colony: 7, id: 9 };
        assert_eq!(
            refusal(&Refusal::Ported(inner.clone())),
            citizen_admin::reply::refusal(&inner)
        );
    }
}
