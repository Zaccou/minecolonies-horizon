//! The thirteen keys the integration adds to JourneyMap's own options screen:
//! their ids, their defaults, their sort order, and the refusal of a value that
//! is not one of theirs.
//!
//! Java reference: `v6/JourneymapOptions.java` (165 lines, **identical to
//! `v5`** apart from the import of `journeymap.api.v2.common.option.*`).
//!
//! # What the file is, and what it is not
//!
//! Three border styles, one layer switch (`deathpoints`), one label switch
//! (`colonyname`), four switches about how a colonist's dot is drawn
//! (`colonistNameMinimap`, `colonistNameFullscreen`, `colonistTooltips`,
//! `colonistTeam`), three about which entities appear at all (`guards`,
//! `citizens`, `visitors`) and one colour for raiders. Every one of them is a
//! `BooleanOption` or an `EnumOption` under one category, and each carries a
//! sort order that is the only thing deciding their order on the screen.
//!
//! **The list and the order already exist in this port**, measured, in
//! [`crate::compatibility::markers::SORT_ORDER`]; so do the five defaults that
//! have a named constant. This file does not re-declare them: [`Key::sort_order`]
//! reads `SORT_ORDER`, [`Key::default_value`] reads the `…_DEFAULT` constants,
//! and two tests pin the tables to each other so neither can drift. What this
//! file adds is what the value **is** (a type, not a string), how it is read from
//! a saved key, and the named refusal of a value outside the option's own list.
//!
//! # Out of bounds, and why there is no numeric bound at all
//!
//! Nothing in `JourneymapOptions` is a number: three enums and ten booleans. An
//! `EnumOption<T>` holds a `T`, so an out-of-range value cannot exist inside
//! Java's model — the only place a string becomes an enum is JourneyMap's config
//! loader, which this port does not have and whose fallback it therefore does not
//! reproduce. The refusal here is on the **string**: a word that is not one of
//! the three styles or one of the six raider colours is
//! [`OptionRefusal::NotAChoice`], and the error carries the list it should have
//! been one of. Java's alternative — answer the default and say nothing — is
//! what makes a mistyped property invisible for months.
//!
//! # The keys JourneyMap stores
//!
//! An option's id is the second constructor argument (`"deathpoints"`,
//! `"colonistTeam"`) and its translation key is
//! `PARTIAL_JOURNEY_MAP_INFO + "options." + <id lowercased>` (`:32`, `:35-47`).
//! The two are the same word in a different case for all thirteen, which a test
//! says out loud rather than assuming.

use crate::compatibility::Documented;
use crate::compatibility::markers::{
    BORDER_FULLSCREEN_DEFAULT, BORDER_LOADED_DEFAULT, BORDER_MINIMAP_DEFAULT, BorderStyle,
    DEATHPOINTS_DEFAULT, MarkerOptions, PARTIAL_JOURNEY_MAP_INFO, RAIDER_DEFAULT, RaiderColor,
    SORT_ORDER,
};

/// The options category: `new OptionCategory(MOD_ID, prefix + "category")`
/// (`JourneymapOptions.java:33`).
pub const CATEGORY_KEY: &str = "com.minecolonies.coremod.journeymap.options.category";

/// The three words a border style is written as, `BorderStyle` (`:115-133`).
pub const BORDER_CHOICES: [&str; 3] = ["HIDDEN", "FRAMED", "FILLED"];

/// The six words a raider colour is written as, `RaiderColor` (`:135-164`).
pub const RAIDER_CHOICES: [&str; 6] = ["HOSTILE", "NONE", "YELLOW", "RED", "PURPLE", "ORANGE"];

/// One option of the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum Key {
    BorderFullscreen,
    BorderMinimap,
    BorderLoaded,
    Deathpoints,
    ColonyName,
    ColonistNameFullscreen,
    ColonistNameMinimap,
    ColonistTooltips,
    ColonistTeam,
    Guards,
    Citizens,
    Visitors,
    Raiders,
}

impl Key {
    /// The thirteen options in Java's declaration order, which is also
    /// [`SORT_ORDER`]'s — `:35-47`.
    pub const ALL: [Key; 13] = [
        Key::BorderFullscreen,
        Key::BorderMinimap,
        Key::BorderLoaded,
        Key::Deathpoints,
        Key::ColonyName,
        Key::ColonistNameFullscreen,
        Key::ColonistNameMinimap,
        Key::ColonistTooltips,
        Key::ColonistTeam,
        Key::Guards,
        Key::Citizens,
        Key::Visitors,
        Key::Raiders,
    ];

    /// The id JourneyMap stores the option under: the second constructor
    /// argument of each `new …Option(category, "<id>", …)` (`:35-47`).
    pub const fn id(self) -> &'static str {
        match self {
            Key::BorderFullscreen => "borderFullscreenStyle",
            Key::BorderMinimap => "borderMinimapStyle",
            Key::BorderLoaded => "borderLoadedStyle",
            Key::Deathpoints => "deathpoints",
            Key::ColonyName => "colonyname",
            Key::ColonistNameFullscreen => "colonistNameFullscreen",
            Key::ColonistNameMinimap => "colonistNameMinimap",
            Key::ColonistTooltips => "colonistTooltips",
            Key::ColonistTeam => "colonistTeam",
            Key::Guards => "guards",
            Key::Citizens => "citizens",
            Key::Visitors => "visitors",
            Key::Raiders => "raiders",
        }
    }

    /// Where the option sits on the screen: the third argument of the
    /// constructor, `setSortOrder(100…303)` (`:35-47`), read from
    /// [`SORT_ORDER`] so the list lives in one place.
    ///
    /// An unknown key answers `0`, which is below every real order (the lowest
    /// is `100`); a test refuses that answer for all thirteen, so the fallback
    /// can never be mistaken for a value.
    pub fn sort_order(self) -> i32 {
        Key::ALL
            .iter()
            .position(|key| *key == self)
            .map_or(0, |index| SORT_ORDER[index].1)
    }

    /// The key the map's own config file would carry:
    /// `PARTIAL_JOURNEY_MAP_INFO + "options." + <id lowercased>` (`:32`).
    pub fn translation_key(self) -> String {
        format!(
            "{PARTIAL_JOURNEY_MAP_INFO}options.{}",
            self.id().to_ascii_lowercase()
        )
    }

    /// The option from its stored id, for a file read: exact, because the id is
    /// what JourneyMap writes and it is case-sensitive.
    pub fn from_id(id: &str) -> Option<Key> {
        Key::ALL.into_iter().find(|key| key.id() == id)
    }

    /// The value the option holds before anyone touches it (`:35-47`).
    ///
    /// Five of the thirteen reuse the constants
    /// [`crate::compatibility::markers`] already documents; the ten booleans are
    /// their own line because each is a `true` written on that line and nowhere
    /// else, which is exactly the fact a reader wants to check.
    pub fn default_value(self) -> Documented<Value> {
        match self {
            Key::BorderFullscreen => Documented::new(
                Value::Border(BORDER_FULLSCREEN_DEFAULT.value),
                BORDER_FULLSCREEN_DEFAULT.source,
            ),
            Key::BorderMinimap => Documented::new(
                Value::Border(BORDER_MINIMAP_DEFAULT.value),
                BORDER_MINIMAP_DEFAULT.source,
            ),
            Key::BorderLoaded => Documented::new(
                Value::Border(BORDER_LOADED_DEFAULT.value),
                BORDER_LOADED_DEFAULT.source,
            ),
            Key::Deathpoints => Documented::new(
                Value::Flag(DEATHPOINTS_DEFAULT.value),
                DEATHPOINTS_DEFAULT.source,
            ),
            Key::ColonyName => Documented::new(Value::Flag(true), "JourneymapOptions.java:39"),
            Key::ColonistNameFullscreen => {
                Documented::new(Value::Flag(true), "JourneymapOptions.java:41")
            }
            Key::ColonistNameMinimap => {
                Documented::new(Value::Flag(true), "JourneymapOptions.java:40")
            }
            Key::ColonistTooltips => Documented::new(Value::Flag(true), "JourneymapOptions.java:42"),
            Key::ColonistTeam => Documented::new(Value::Flag(true), "JourneymapOptions.java:43"),
            Key::Guards => Documented::new(Value::Flag(true), "JourneymapOptions.java:44"),
            Key::Citizens => Documented::new(Value::Flag(true), "JourneymapOptions.java:45"),
            Key::Visitors => Documented::new(Value::Flag(true), "JourneymapOptions.java:46"),
            Key::Raiders => Documented::new(
                Value::Raider(RAIDER_DEFAULT.value),
                RAIDER_DEFAULT.source,
            ),
        }
    }

    /// Reads this option's value from the word a saved config carries, refusing
    /// a word that is not one of the option's own.
    pub fn parse(self, raw: &str) -> Result<Value, OptionRefusal> {
        match self {
            Key::BorderFullscreen | Key::BorderMinimap | Key::BorderLoaded => {
                border_style(raw).map(Value::Border).ok_or(OptionRefusal::NotAChoice {
                    key: self,
                    given: raw.to_owned(),
                    choices: &BORDER_CHOICES,
                })
            }
            Key::Raiders => raider_colour(raw).map(Value::Raider).ok_or(
                OptionRefusal::NotAChoice {
                    key: self,
                    given: raw.to_owned(),
                    choices: &RAIDER_CHOICES,
                },
            ),
            _ => match raw {
                "true" => Ok(Value::Flag(true)),
                "false" => Ok(Value::Flag(false)),
                other => Err(OptionRefusal::NotABoolean {
                    key: self,
                    given: other.to_owned(),
                }),
            },
        }
    }

    /// The key this option takes in Horizon's own Options > Mods page.
    ///
    /// **JourneyMap's ids are not valid Horizon setting keys.** The host accepts
    /// `a-z`, `0-9`, `_`, `-` and `.` only, at most [`SETTING_KEY_MAX`] bytes and
    /// not starting with `.` (`horizon-mod-vocab/src/content/mod_settings.rs:172-179`,
    /// refused as `SettingError::InvalidKey`, `:181`), so `borderFullscreenStyle`
    /// — the string Java stores — cannot be registered as it stands. The port
    /// keeps both: [`Key::id`] is what a JourneyMap file carries, this is what the
    /// engine accepts, and the thirteen are written out rather than converted, so
    /// a surprise in one is a diff and not a silent rename.
    pub const fn setting_key(self) -> &'static str {
        match self {
            Key::BorderFullscreen => "border_fullscreen_style",
            Key::BorderMinimap => "border_minimap_style",
            Key::BorderLoaded => "border_loaded_style",
            Key::Deathpoints => "deathpoints",
            Key::ColonyName => "colonyname",
            Key::ColonistNameFullscreen => "colonist_name_fullscreen",
            Key::ColonistNameMinimap => "colonist_name_minimap",
            Key::ColonistTooltips => "colonist_tooltips",
            Key::ColonistTeam => "colonist_team",
            Key::Guards => "guards",
            Key::Citizens => "citizens",
            Key::Visitors => "visitors",
            Key::Raiders => "raiders",
        }
    }

    /// The translation keys a `SettingKind::Choice` would offer, in the order the
    /// button cycles through them, or `None` for a boolean option — which becomes
    /// a `Toggle` and has no list (`mod_settings.rs:13-17` against `:19-24`).
    ///
    /// The order is the order of [`BORDER_CHOICES`] and [`RAIDER_CHOICES`], which
    /// is Java's declaration order and therefore the order a default index means
    /// something in.
    pub fn choices(self) -> Option<Vec<String>> {
        match self {
            Key::BorderFullscreen | Key::BorderMinimap | Key::BorderLoaded => Some(
                [BorderStyle::Hidden, BorderStyle::Framed, BorderStyle::Filled]
                    .into_iter()
                    .map(border_style_key)
                    .collect(),
            ),
            Key::Raiders => Some(
                [
                    RaiderColor::Hostile,
                    RaiderColor::None,
                    RaiderColor::Yellow,
                    RaiderColor::Red,
                    RaiderColor::Purple,
                    RaiderColor::Orange,
                ]
                .into_iter()
                .map(raider_colour_key)
                .collect(),
            ),
            _ => None,
        }
    }

    /// The index of the default in [`Key::choices`], for a choice option — the
    /// `default: usize` of `SettingKind::Choice`, which the host refuses when it
    /// is not one of the options (`SettingError::InvalidChoice`,
    /// `mod_settings.rs:189-193`).
    ///
    /// This is the host's own shape of "out of bounds", and it agrees with
    /// [`Key::parse`]: a default that is not in the list is a refusal, never a
    /// fallback.
    pub fn default_index(self) -> Option<usize> {
        let choices = self.choices()?;
        let wanted = match self.default_value().value {
            Value::Border(style) => border_style_key(style),
            Value::Raider(colour) => raider_colour_key(colour),
            Value::Flag(_) => return None,
        };
        choices.iter().position(|key| *key == wanted)
    }
}

/// The longest key Horizon accepts, in bytes (`mod_settings.rs:6`).
pub const SETTING_KEY_MAX: usize = 64;

/// Whether Horizon would register this key: `a-z`, `0-9`, `_`, `-`, `.`, at most
/// [`SETTING_KEY_MAX`] bytes, not starting with `.`
/// (`horizon-mod-vocab/src/content/mod_settings.rs:172-179`, `SettingError::InvalidKey`
/// at `:181`).
pub fn is_valid_setting_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= SETTING_KEY_MAX
        && !key.starts_with('.')
        && key
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'-' | b'.'))
}

/// A value the thirteen options can hold: the three shapes are the three
/// constructor kinds (`BooleanOption`, `EnumOption<BorderStyle>`,
/// `EnumOption<RaiderColor>`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum Value {
    Flag(bool),
    Border(BorderStyle),
    Raider(RaiderColor),
}

/// Why a saved key/value pair was not accepted.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum OptionRefusal {
    /// The id is not one of the thirteen (`:35-47`): a key from another mod's
    /// category, or a typo.
    UnknownKey { given: String },
    /// The word is not one of the enum's variants; `choices` is the list it
    /// should have been one of.
    NotAChoice {
        key: Key,
        given: String,
        choices: &'static [&'static str],
    },
    /// A boolean option was given something that is not `true` or `false`.
    NotABoolean { key: Key, given: String },
    /// The value exists but is not of this option's kind — a border style sent
    /// to `guards`.
    WrongType { key: Key },
}

impl std::fmt::Display for OptionRefusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OptionRefusal::UnknownKey { given } => {
                write!(formatter, "unknown journeymap option `{given}`")
            }
            OptionRefusal::NotAChoice { key, given, choices } => write!(
                formatter,
                "`{given}` is not a value of `{}`; expected one of {choices:?}",
                key.id()
            ),
            OptionRefusal::NotABoolean { key, given } => {
                write!(formatter, "`{given}` is not true or false for `{}`", key.id())
            }
            OptionRefusal::WrongType { key } => {
                write!(formatter, "wrong kind of value for `{}`", key.id())
            }
        }
    }
}

/// `BorderStyle` from its name, as Java's enum writes it (`:117-119`).
pub fn border_style(raw: &str) -> Option<BorderStyle> {
    match raw {
        "HIDDEN" => Some(BorderStyle::Hidden),
        "FRAMED" => Some(BorderStyle::Framed),
        "FILLED" => Some(BorderStyle::Filled),
        _ => None,
    }
}

/// `BorderStyle`'s own name back. Not a Java method: the enum's `name()`, which
/// is what a properties file holds.
pub fn border_style_name(style: BorderStyle) -> &'static str {
    match style {
        BorderStyle::Hidden => BORDER_CHOICES[0],
        BorderStyle::Framed => BORDER_CHOICES[1],
        BorderStyle::Filled => BORDER_CHOICES[2],
    }
}

/// `RaiderColor` from its name (`:137-142`).
pub fn raider_colour(raw: &str) -> Option<RaiderColor> {
    match raw {
        "HOSTILE" => Some(RaiderColor::Hostile),
        "NONE" => Some(RaiderColor::None),
        "YELLOW" => Some(RaiderColor::Yellow),
        "RED" => Some(RaiderColor::Red),
        "PURPLE" => Some(RaiderColor::Purple),
        "ORANGE" => Some(RaiderColor::Orange),
        _ => None,
    }
}

/// `RaiderColor`'s own name back (`:137-142`).
pub fn raider_colour_name(colour: RaiderColor) -> &'static str {
    match colour {
        RaiderColor::Hostile => RAIDER_CHOICES[0],
        RaiderColor::None => RAIDER_CHOICES[1],
        RaiderColor::Yellow => RAIDER_CHOICES[2],
        RaiderColor::Red => RAIDER_CHOICES[3],
        RaiderColor::Purple => RAIDER_CHOICES[4],
        RaiderColor::Orange => RAIDER_CHOICES[5],
    }
}

/// The translation key of a border style: `prefix + "borderstyle.<name>"` with
/// the name lowercased (`:117-119`).
pub fn border_style_key(style: BorderStyle) -> String {
    format!(
        "{PARTIAL_JOURNEY_MAP_INFO}borderstyle.{}",
        border_style_name(style).to_ascii_lowercase()
    )
}

/// The translation key of a raider colour: `prefix + "raidercolor.<name>"` with
/// the name lowercased, and `PURPLE`/`ORANGE` keeping the option's name even
/// though the colour they hold is vanilla's light purple and gold
/// (`:137-142`).
pub fn raider_colour_key(colour: RaiderColor) -> String {
    format!(
        "{PARTIAL_JOURNEY_MAP_INFO}raidercolor.{}",
        raider_colour_name(colour).to_ascii_lowercase()
    )
}

/// Reads one stored pair: the id first, then the value (`from_id`, then
/// [`Key::parse`]).
pub fn read(id: &str, raw: &str) -> Result<(Key, Value), OptionRefusal> {
    let key = Key::from_id(id).ok_or_else(|| OptionRefusal::UnknownKey {
        given: id.to_owned(),
    })?;
    Ok((key, key.parse(raw)?))
}

/// Writes a value into the option set, refusing a value of the wrong kind.
///
/// Java has one field per option and one setter per field, so a wrong kind
/// cannot be written; the port has one enum for thirteen options and has to say
/// when the enum and the key disagree.
pub fn apply(options: &mut MarkerOptions, key: Key, value: Value) -> Result<(), OptionRefusal> {
    match (key, value) {
        (Key::BorderFullscreen, Value::Border(style)) => options.border_fullscreen = style,
        (Key::BorderMinimap, Value::Border(style)) => options.border_minimap = style,
        (Key::BorderLoaded, Value::Border(style)) => options.border_loaded = style,
        (Key::Deathpoints, Value::Flag(flag)) => options.deathpoints = flag,
        (Key::ColonyName, Value::Flag(flag)) => options.colony_name = flag,
        (Key::ColonistNameFullscreen, Value::Flag(flag)) => options.colonist_name_fullscreen = flag,
        (Key::ColonistNameMinimap, Value::Flag(flag)) => options.colonist_name_minimap = flag,
        (Key::ColonistTooltips, Value::Flag(flag)) => options.colonist_tooltips = flag,
        (Key::ColonistTeam, Value::Flag(flag)) => options.colonist_team = flag,
        (Key::Guards, Value::Flag(flag)) => options.guards = flag,
        (Key::Citizens, Value::Flag(flag)) => options.citizens = flag,
        (Key::Visitors, Value::Flag(flag)) => options.visitors = flag,
        (Key::Raiders, Value::Raider(colour)) => options.raiders = colour,
        _ => return Err(OptionRefusal::WrongType { key }),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `borderFullscreenStyle` → `border_fullscreen_style`: the conversion the
    /// thirteen `setting_key` arms are pinned to.
    fn snake(id: &str) -> String {
        let mut out = String::new();
        for character in id.chars() {
            if character.is_ascii_uppercase() {
                out.push('_');
                out.push(character.to_ascii_lowercase());
            } else {
                out.push(character);
            }
        }
        out
    }

    #[test]
    fn the_thirteen_ids_are_the_ones_journeymap_stores() {
        // `:35-47`, second constructor argument.
        assert_eq!(Key::ALL.len(), 13);
        assert_eq!(Key::BorderFullscreen.id(), "borderFullscreenStyle");
        assert_eq!(Key::ColonyName.id(), "colonyname");
        assert_eq!(Key::Raiders.id(), "raiders");
        for key in Key::ALL {
            assert_eq!(Key::from_id(key.id()), Some(key), "{key:?} does not read back");
        }
        assert_eq!(Key::from_id("borderfullscreenstyle"), None, "case-sensitive");
        assert_eq!(Key::from_id("jei"), None);
    }

    #[test]
    fn the_table_is_the_one_the_marker_model_measured() {
        // `crate::compatibility::markers::SORT_ORDER`, measured from `:35-47`:
        // same names, same order, and every sort order read from it.
        let names: Vec<&str> = Key::ALL.iter().map(|key| key.id()).collect();
        let measured: Vec<&str> = SORT_ORDER.iter().map(|(name, _)| *name).collect();
        assert_eq!(names, measured, "the two tables have drifted");
        let orders: Vec<i32> = Key::ALL.iter().map(|key| key.sort_order()).collect();
        assert_eq!(orders, SORT_ORDER.iter().map(|(_, order)| *order).collect::<Vec<i32>>());
        assert!(orders.iter().all(|order| *order >= 100), "0 means a key missing from ALL");
    }

    #[test]
    fn every_translation_key_is_the_id_lowercased_under_the_options_prefix() {
        // `prefix + "colonistnameminimap"` and the id `"colonistNameMinimap"` (`:40`).
        for key in Key::ALL {
            let expected = format!("{}options.{}", PARTIAL_JOURNEY_MAP_INFO, key.id().to_ascii_lowercase());
            assert_eq!(key.translation_key(), expected);
        }
        assert_eq!(
            Key::ColonistNameMinimap.translation_key(),
            "com.minecolonies.coremod.journeymap.options.colonistnameminimap"
        );
        assert_eq!(CATEGORY_KEY, "com.minecolonies.coremod.journeymap.options.category");
    }

    #[test]
    fn applying_the_thirteen_defaults_reproduces_marker_options_default() {
        // `:35-47` against `MarkerOptions::default()`, which is the same list.
        let mut options = MarkerOptions::default();
        // Make everything wrong first, so the defaults have to do real work.
        options.border_fullscreen = BorderStyle::Hidden;
        options.deathpoints = false;
        options.raiders = RaiderColor::None;
        options.guards = false;
        for key in Key::ALL {
            let default = key.default_value();
            assert!(
                default.source.contains("JourneymapOptions.java:"),
                "{key:?} has no line"
            );
            apply(&mut options, key, default.value).expect("a default always applies");
        }
        assert_eq!(options, MarkerOptions::default());
    }

    #[test]
    fn a_border_style_reads_and_writes_back_as_the_same_word() {
        // `:117-119`.
        for word in BORDER_CHOICES {
            let style = border_style(word).expect("a listed choice parses");
            assert_eq!(border_style_name(style), word);
            assert_eq!(Key::BorderMinimap.parse(word), Ok(Value::Border(style)));
        }
        assert_eq!(border_style("filled"), None, "Java's enum names are upper case");
        assert_eq!(border_style("FULL"), None);
    }

    #[test]
    fn a_raider_colour_reads_and_writes_back_as_the_same_word() {
        // `:137-142`.
        for word in RAIDER_CHOICES {
            let colour = raider_colour(word).expect("a listed choice parses");
            assert_eq!(raider_colour_name(colour), word);
            assert_eq!(Key::Raiders.parse(word), Ok(Value::Raider(colour)));
        }
        assert_eq!(raider_colour("LIGHT_PURPLE"), None, "the option calls it PURPLE");
        assert_eq!(raider_colour("gold"), None, "the option calls it ORANGE");
    }

    #[test]
    fn a_value_outside_the_list_is_refused_and_the_error_names_the_list() {
        // The one place a string becomes an enum, and the refusal it earns.
        let refusal = Key::BorderLoaded.parse("GLOWING").expect_err("not a style");
        assert_eq!(
            refusal,
            OptionRefusal::NotAChoice {
                key: Key::BorderLoaded,
                given: "GLOWING".to_owned(),
                choices: &BORDER_CHOICES
            }
        );
        let message = refusal.to_string();
        assert!(message.contains("GLOWING") && message.contains("FRAMED"), "{message}");
        let raiders = Key::Raiders.parse("BLUE").expect_err("not a raider colour");
        match raiders {
            OptionRefusal::NotAChoice { choices, .. } => assert_eq!(choices.len(), 6),
            other => panic!("wrong refusal: {other:?}"),
        }
    }

    #[test]
    fn a_boolean_option_only_takes_true_or_false() {
        assert_eq!(Key::Guards.parse("true"), Ok(Value::Flag(true)));
        assert_eq!(Key::Guards.parse("false"), Ok(Value::Flag(false)));
        assert_eq!(
            Key::Guards.parse("1"),
            Err(OptionRefusal::NotABoolean {
                key: Key::Guards,
                given: "1".to_owned()
            })
        );
        assert!(Key::Guards.parse("TRUE").is_err(), "Java's Boolean.parseBoolean would say true; a typo detector must not");
    }

    #[test]
    fn an_unknown_id_is_refused_by_name() {
        assert_eq!(
            read("bordercolour", "RED"),
            Err(OptionRefusal::UnknownKey {
                given: "bordercolour".to_owned()
            })
        );
        assert_eq!(read("raiders", "PURPLE"), Ok((Key::Raiders, Value::Raider(RaiderColor::Purple))));
        assert_eq!(
            read("citizens", "nope"),
            Err(OptionRefusal::NotABoolean {
                key: Key::Citizens,
                given: "nope".to_owned()
            })
        );
    }

    #[test]
    fn a_value_of_the_wrong_kind_is_refused() {
        let mut options = MarkerOptions::default();
        assert_eq!(
            apply(&mut options, Key::Guards, Value::Border(BorderStyle::Filled)),
            Err(OptionRefusal::WrongType { key: Key::Guards })
        );
        assert_eq!(
            apply(&mut options, Key::Raiders, Value::Flag(true)),
            Err(OptionRefusal::WrongType { key: Key::Raiders })
        );
        assert_eq!(options, MarkerOptions::default(), "a refused write wrote nothing");
    }

    #[test]
    fn turning_every_option_off_is_a_state_the_map_understands() {
        // The three layer switches and the three entity switches, written through
        // `apply` in the order the screen shows them.
        let mut options = MarkerOptions::default();
        for key in Key::ALL {
            let off = match key.default_value().value {
                Value::Flag(_) => Value::Flag(false),
                Value::Border(_) => Value::Border(BorderStyle::Hidden),
                Value::Raider(_) => Value::Raider(RaiderColor::None),
            };
            apply(&mut options, key, off).expect("every option has an off state");
        }
        assert!(!options.any_border());
        assert!(!options.deathpoints && !options.guards && !options.citizens && !options.visitors);
    }

    #[test]
    fn an_enum_translation_key_is_built_from_its_own_name() {
        // `:117-119`, `:137-142`.
        assert_eq!(
            border_style_key(BorderStyle::Framed),
            "com.minecolonies.coremod.journeymap.borderstyle.framed"
        );
        assert_eq!(
            raider_colour_key(RaiderColor::Orange),
            "com.minecolonies.coremod.journeymap.raidercolor.orange"
        );
        // The option is ORANGE and the colour is vanilla's GOLD: the key follows
        // the option, the colour follows the game.
        assert_eq!(RaiderColor::Orange.color(), crate::compatibility::markers::Color::Legacy("gold"));
    }

    #[test]
    fn journeymap_ids_are_not_horizon_setting_keys_and_the_port_holds_both() {
        // `Something.withAnUpper` is refused by the host (`SettingError::InvalidKey`,
        // `horizon-mod-vocab/src/content/mod_settings.rs:181`).
        assert!(!is_valid_setting_key(Key::BorderFullscreen.id()));
        assert!(is_valid_setting_key(Key::BorderFullscreen.setting_key()));
        for key in Key::ALL {
            assert!(
                is_valid_setting_key(key.setting_key()),
                "{:?} would be refused at registration",
                key.setting_key()
            );
            assert_eq!(key.setting_key(), snake(key.id()), "the setting key is the id, snake-cased");
        }
        assert!(!is_valid_setting_key(".hidden"), "a leading dot is refused");
        assert!(!is_valid_setting_key(""), "an empty key is refused");
        assert!(!is_valid_setting_key(&"a".repeat(SETTING_KEY_MAX + 1)), "too long");
        assert!(is_valid_setting_key(&"a".repeat(SETTING_KEY_MAX)), "exactly the limit");
    }

    #[test]
    fn the_choice_options_offer_their_default_in_the_list_at_a_known_index() {
        // `SettingKind::Choice { options, default }` (`mod_settings.rs:19-24`),
        // refused as `InvalidChoice` when the default is not one of them (`:189-193`).
        let border = Key::BorderFullscreen.choices().expect("a style is a choice");
        assert_eq!(border.len(), 3);
        assert_eq!(border[0], border_style_key(BorderStyle::Hidden));
        assert_eq!(Key::BorderFullscreen.default_index(), Some(2), "FILLED is third");
        let raiders = Key::Raiders.choices().expect("a colour is a choice");
        assert_eq!(raiders.len(), 6);
        assert_eq!(Key::Raiders.default_index(), Some(0), "HOSTILE is first");
        assert_eq!(Key::Guards.choices(), None, "a boolean is a Toggle");
        assert_eq!(Key::Guards.default_index(), None);
        for key in Key::ALL {
            if let Some(index) = key.default_index() {
                let choices = key.choices().unwrap_or_default();
                assert!(index < choices.len(), "{key:?}: the default is not in the list");
            }
        }
    }
}
