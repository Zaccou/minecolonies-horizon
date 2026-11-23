//! What a row says, by lang key: the four action labels, the three refusals, the
//! distance, and the `%s`/`%d` renderer they need.
//!
//! Java reference: `BUILDER_ACTION_*` (`api/util/constant/TranslationConstants.java:428-434`,
//! used at `WorkOrderBuildingView.java:50-65` and `WorkOrderDecorationView.java:20-35`),
//! the three row refusals (`TranslationConstants.java:832-838`, used at
//! `WorkOrderModuleWindow.java:201-215`), the distance label (`:198-199`), the two button
//! words (`:219-224`), their text in `lang/manual_en_us.json` (`:819-822`, `:285-288`,
//! `:606-607`, `:2188`), and `BlockPosUtil.getDistance2D` (`:423-429`).
//!
//! **A label is a component, not a string.** Java builds `Component.translatable(key,
//! args…)` and resolves it when it is drawn; [`Text`] keeps that shape because the
//! arguments are components too — `Building %s` takes a name that may be a key *or* a
//! player's custom name (`WorkOrderBuildingView.java:34`).
//!
//! **This port has no lang table.** [`FORMATS`] holds the strings `manual_en_us.json`
//! gives the six keys that take arguments, so a caller can render without one; a key it
//! does not hold renders as **itself**, Minecraft's own fallback for a missing
//! translation, so that is not an error here.

use crate::colony::ordre::WorkType;

use super::view::{KindData, View, ViewKind};

/// `BUILDER_ACTION_BUILDING` (`TranslationConstants.java:428`).
pub const BUILDING_KEY: &str = "com.minecolonies.coremod.action.builder.building";
/// `BUILDER_ACTION_UPGRADING` (`:430`).
pub const UPGRADING_KEY: &str = "com.minecolonies.coremod.action.builder.upgrading";
/// `BUILDER_ACTION_REPAIRING` (`:432`).
pub const REPAIRING_KEY: &str = "com.minecolonies.coremod.action.builder.repairing";
/// `BUILDER_ACTION_REMOVING` (`:434`).
pub const REMOVING_KEY: &str = "com.minecolonies.coremod.action.builder.removing";
/// `MESSAGE_WARNING_NO_WORKER_ASSIGNED` (`:832`).
pub const NO_WORKER_KEY: &str = "tile.blockhut.noworkerassigned";
/// `MESSAGE_WARNING_ALREADY_CLAIMED` (`:834`).
pub const ALREADY_CLAIMED_KEY: &str = "tile.blockhut.alreadyclaimed";
/// `MESSAGE_WARNING_CANNOTBUILD` (`:838`).
pub const CANNOT_BUILD_KEY: &str = "tile.blockhut.cannotbuild";
/// The distance of a row (`WorkOrderModuleWindow.java:198-199`).
pub const DISTANCE_KEY: &str = "com.minecolonies.coremod.gui.blocks.distance";
/// The assign button (`:224`).
pub const ASSIGN_KEY: &str = "com.minecolonies.coremod.gui.builder.select";
/// The cancel button (`:219`).
pub const CANCEL_KEY: &str = "com.minecolonies.coremod.gui.builder.cancel";
/// The parent/child separator: **a literal format used as a key**,
/// `Component.translatable("%s / %s", …)` (`WorkOrderBuildingView.java:45`).
pub const JOIN_KEY: &str = "%s / %s";

/// The strings the six argument-taking keys stand for, as `manual_en_us.json` writes
/// them (`:819-822`, `:2188`). The file is the authority.
pub const FORMATS: &[(&str, &str)] = &[
    (BUILDING_KEY, "Building %s"),
    (UPGRADING_KEY, "Upgrading %s\n%d > %d"),
    (REPAIRING_KEY, "Repairing %s"),
    (REMOVING_KEY, "Removing %s"),
    (JOIN_KEY, "%s / %s"),
    (DISTANCE_KEY, "%d blocks"),
];

/// One component: a translation key with its arguments, or a literal.
///
/// `Component.translatable` against `Component.literal` — a custom building name is a
/// **literal** and must not be looked up (`WorkOrderBuildingView.java:34`, `:44`).
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the two component kinds these labels use
pub enum Text {
    /// `Component.translatable(key, args…)`; `args` may be empty.
    Key { key: String, args: Vec<Arg> },
    /// `Component.literal(text)`, printed as it stands.
    Literal(String),
}

/// One argument of a key.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the two argument kinds the six formats take
pub enum Arg {
    /// `%s`.
    Text(Text),
    /// `%d` — the two levels of an upgrade (`WorkOrderBuildingView.java:57`).
    Number(i32),
}

/// Why a format could not be rendered. Java throws one exception per case; here they are
/// named, so a caller can log one instead of losing the row.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own closed set
pub enum FormatRefusal {
    /// The pattern wants an argument the call did not give.
    MissingArgument { at: usize },
    /// `%d` was given a component: Java's `IllegalFormatConversionException`.
    NotANumber { at: usize },
    /// `%1$s` and friends — this renderer fills arguments in order only, and says so
    /// rather than silently dropping the index.
    Positional,
    /// A conversion this renderer does not implement.
    Unsupported { specifier: char },
}

impl FormatRefusal {
    /// A stable name, for a log line or a test.
    pub fn name(&self) -> &'static str {
        match self {
            FormatRefusal::MissingArgument { .. } => "format.missing_argument",
            FormatRefusal::NotANumber { .. } => "format.not_a_number",
            FormatRefusal::Positional => "format.positional",
            FormatRefusal::Unsupported { .. } => "format.unsupported",
        }
    }
}

impl Text {
    /// `Component.translatable(key)`, no arguments.
    pub fn key(key: &str) -> Text {
        Text::Key { key: key.to_owned(), args: Vec::new() }
    }

    /// `Component.translatable(key, args…)`.
    pub fn with(key: &str, args: Vec<Arg>) -> Text {
        Text::Key { key: key.to_owned(), args }
    }

    /// `Component.literal(text)`.
    pub fn literal(text: &str) -> Text {
        Text::Literal(text.to_owned())
    }

    /// The key of a [`Text::Key`], `None` for a literal: what a caller asks to know
    /// *which* label this is without rendering it.
    pub fn key_of(&self) -> Option<&str> {
        match self {
            Text::Key { key, .. } => Some(key.as_str()),
            Text::Literal(_) => None,
        }
    }

    /// Flatten the component, translating through `lookup` and filling the `%s`/`%d` of
    /// each pattern in argument order. A key `lookup` does not know renders as the key —
    /// Minecraft's fallback, so [`FORMATS`] is a convenience and not a requirement.
    pub fn render_with(
        &self,
        lookup: &dyn Fn(&str) -> Option<String>,
    ) -> Result<String, FormatRefusal> {
        match self {
            Text::Literal(text) => Ok(text.clone()),
            Text::Key { key, args } => {
                let pattern = lookup(key).unwrap_or_else(|| key.clone());
                render(&pattern, args, lookup)
            }
        }
    }
}

/// Fill one translated pattern: `%%` a percent sign, `%n` a newline, `%s` any argument,
/// `%d` a number — Java's `String.format`, which **ignores extra arguments**.
pub fn render(
    pattern: &str,
    args: &[Arg],
    lookup: &dyn Fn(&str) -> Option<String>,
) -> Result<String, FormatRefusal> {
    let mut out = String::with_capacity(pattern.len());
    let mut chars = pattern.chars();
    let mut used = 0usize;
    while let Some(current) = chars.next() {
        if current != '%' {
            out.push(current);
            continue;
        }
        let Some(specifier) = chars.next() else {
            return Err(FormatRefusal::Unsupported { specifier: '%' });
        };
        match specifier {
            '%' => out.push('%'),
            'n' => out.push('\n'),
            's' => {
                let arg = args.get(used).ok_or(FormatRefusal::MissingArgument { at: used })?;
                out.push_str(&render_arg(arg, lookup)?);
                used += 1;
            }
            'd' => {
                let at = used;
                let arg = args.get(at).ok_or(FormatRefusal::MissingArgument { at })?;
                match arg {
                    Arg::Number(number) => out.push_str(&number.to_string()),
                    Arg::Text(_) => return Err(FormatRefusal::NotANumber { at }),
                }
                used += 1;
            }
            digit if digit.is_ascii_digit() => return Err(FormatRefusal::Positional),
            other => return Err(FormatRefusal::Unsupported { specifier: other }),
        }
    }
    Ok(out)
}

fn render_arg(arg: &Arg, lookup: &dyn Fn(&str) -> Option<String>) -> Result<String, FormatRefusal> {
    match arg {
        Arg::Number(number) => Ok(number.to_string()),
        Arg::Text(text) => text.render_with(lookup),
    }
}

/// The name a row prints — what `getDisplayName()` builds, and **the four classes do not
/// agree**:
///
/// | view | prefix | source |
/// | --- | --- | --- |
/// | building | all four actions | `WorkOrderBuildingView.java:50-65` |
/// | decoration | all four actions | `WorkOrderDecorationView.java:20-35` |
/// | plantation field | build, repair, remove — **not upgrade** | `WorkOrderPlantationFieldView.java:22-28` |
/// | miner | none at all | `WorkOrderMinerView.java:12-15` |
///
/// The field's switch has three arms and a `default`, so an `UPGRADE` on a field prints
/// the bare name. A field is laid out, not upgraded; the port keeps the output Java
/// produces rather than the one it implies.
pub fn display_name(view: &View) -> Text {
    match &view.kind {
        // `Component.translatable(getTranslationKey())` and nothing else (`:14`).
        KindData::Miner => Text::key(&view.translation_key),
        KindData::Decoration | KindData::PlantationField => {
            prefixed(view, Text::key(&view.translation_key))
        }
        KindData::Building { custom_name, parent } => {
            let base = if custom_name.is_empty() {
                Text::key(&view.translation_key)
            } else {
                Text::literal(custom_name) // `Component.literal` (`:34`): not a key.
            };
            // `if (parentTranslationKey.isEmpty())` — the **key** decides (`:37`).
            let named = match parent {
                Some(parent) if !parent.translation_key.is_empty() => {
                    let parent_text = if parent.custom_name.is_empty() {
                        Text::key(&parent.translation_key)
                    } else {
                        Text::literal(&parent.custom_name)
                    };
                    Text::with(JOIN_KEY, vec![Arg::Text(parent_text), Arg::Text(base)])
                }
                _ => base,
            };
            prefixed(view, named)
        }
    }
}

/// The action prefix. A miner never gets here and a field has no `UPGRADE` arm, which is
/// why the guard is here and not in the three Java switches.
fn prefixed(view: &View, name: Text) -> Text {
    match view.work_order {
        WorkType::Build => Text::with(BUILDING_KEY, vec![Arg::Text(name)]),
        WorkType::Upgrade if view.kind() != ViewKind::PlantationField => Text::with(
            UPGRADING_KEY,
            vec![Arg::Text(name), Arg::Number(view.current_level), Arg::Number(view.target_level)],
        ),
        WorkType::Upgrade => name,
        WorkType::Repair => Text::with(REPAIRING_KEY, vec![Arg::Text(name)]),
        WorkType::Remove => Text::with(REMOVING_KEY, vec![Arg::Text(name)]),
    }
}

/// `BlockPosUtil.getDistance2D` (`api/util/BlockPosUtil.java:423-429`): **the sum of the
/// two axis differences, not a Euclidean distance**, whatever the name suggests.
///
/// `requests::distance` is a different rule — a 3D Euclidean distance for the
/// deliveryman's suitability metric — and is not what this label prints.
pub fn distance_2d(from: [i32; 3], to: [i32; 3]) -> i64 {
    let dx = (i64::from(from[0]) - i64::from(to[0])).abs();
    let dz = (i64::from(from[2]) - i64::from(to[2])).abs();
    dx + dz
}

/// The **town hall's** row flattens the name onto one line: Java sets the pane to
/// `getDisplayName().getString().replace("\n", ": ")` (`WindowInfoPage.java:292`), which
/// is what turns an upgrade's two-line `Upgrading %s\n%d > %d` into
/// `Upgrading Farm: 2 > 3`. The builder's row does **not** do this: it hands the component
/// itself to the pane (`WorkOrderModuleWindow.java:197`).
pub fn one_line(text: &str) -> String {
    text.replace('\n', ": ")
}

/// The row's position label, `%d blocks`, with that distance (`:198-199`).
pub fn distance_text(distance: i64) -> Text {
    Text::with(DISTANCE_KEY, vec![Arg::Number(distance as i32)])
}

#[cfg(test)]
mod tests {
    use super::*;
    // `KindData`, `View`, `ViewKind` and `WorkType` come in through `super::*`.
    use crate::workorders_view::view::Parent;

    /// The lang file, as far as these labels are concerned.
    fn lang(key: &str) -> Option<String> {
        FORMATS.iter().find(|(known, _)| *known == key).map(|(_, text)| (*text).to_owned())
    }

    fn show(text: &Text) -> String {
        text.render_with(&lang).unwrap_or_else(|refusal| refusal.name().to_owned())
    }

    fn order(kind: KindData, work: WorkType) -> View {
        let mut view = View::empty(1, kind);
        view.work_order = work;
        view.translation_key = "com.minecolonies.coremod.building.farm".into();
        view.current_level = 2;
        view.target_level = 3;
        view
    }

    fn plain_building() -> KindData {
        KindData::Building { custom_name: String::new(), parent: None }
    }

    #[test]
    fn the_keys_and_their_text_are_the_lang_files() {
        // manual_en_us.json:819-822, :2188, and the literal join (WorkOrderBuildingView.java:45).
        assert_eq!(lang(BUILDING_KEY).as_deref(), Some("Building %s"));
        assert_eq!(lang(UPGRADING_KEY).as_deref(), Some("Upgrading %s\n%d > %d"));
        assert_eq!(lang(REPAIRING_KEY).as_deref(), Some("Repairing %s"));
        assert_eq!(lang(REMOVING_KEY).as_deref(), Some("Removing %s"));
        assert_eq!(lang(DISTANCE_KEY).as_deref(), Some("%d blocks"));
        assert_eq!(lang(JOIN_KEY).as_deref(), Some("%s / %s"));
        assert_eq!(lang(NO_WORKER_KEY), None, "the refusals take no argument");
        assert_eq!(ASSIGN_KEY, "com.minecolonies.coremod.gui.builder.select");
        assert_eq!(CANCEL_KEY, "com.minecolonies.coremod.gui.builder.cancel");
        assert_eq!(NO_WORKER_KEY, "tile.blockhut.noworkerassigned");
        assert_eq!(ALREADY_CLAIMED_KEY, "tile.blockhut.alreadyclaimed");
        assert_eq!(CANNOT_BUILD_KEY, "tile.blockhut.cannotbuild");
        for key in [BUILDING_KEY, UPGRADING_KEY, REMOVING_KEY, DISTANCE_KEY] {
            assert!(key.starts_with("com.minecolonies."), "{key} is not a lang key");
        }
    }

    #[test]
    fn an_upgrade_reads_the_name_then_the_two_levels() {
        let text = display_name(&order(plain_building(), WorkType::Upgrade));
        assert_eq!(text.key_of(), Some(UPGRADING_KEY));
        assert_eq!(
            show(&text),
            "Upgrading com.minecolonies.coremod.building.farm\n2 > 3",
            "a key renders as itself when nothing translates it"
        );
        match text {
            Text::Key { args, .. } => assert_eq!(args.len(), 3, "name, current, target (:57)"),
            Text::Literal(_) => panic!("an upgrade is a translation"),
        }
    }

    #[test]
    fn each_action_picks_its_own_key() {
        for (work, key) in [
            (WorkType::Build, BUILDING_KEY),
            (WorkType::Repair, REPAIRING_KEY),
            (WorkType::Remove, REMOVING_KEY),
        ] {
            assert_eq!(display_name(&order(plain_building(), work)).key_of(), Some(key));
        }
        assert_eq!(
            show(&display_name(&order(plain_building(), WorkType::Repair))),
            "Repairing com.minecolonies.coremod.building.farm"
        );
    }

    #[test]
    fn a_custom_name_is_a_literal_and_a_parent_reads_parent_slash_child() {
        let view = order(
            KindData::Building {
                custom_name: "My Farm".into(),
                parent: Some(Parent {
                    custom_name: String::new(),
                    translation_key: "com.minecolonies.coremod.building.townhall".into(),
                }),
            },
            WorkType::Build,
        );
        assert_eq!(
            show(&display_name(&view)),
            "Building com.minecolonies.coremod.building.townhall / My Farm",
            "the parent renders from its key, the child is the literal (:44-45)"
        );
        // A custom parent name beats the parent's key, as `Component.literal` does.
        let mut both = view.clone();
        both.kind = KindData::Building {
            custom_name: "My Farm".into(),
            parent: Some(Parent {
                custom_name: "North Hall".into(),
                translation_key: "com.minecolonies.coremod.building.townhall".into(),
            }),
        };
        assert_eq!(show(&display_name(&both)), "Building North Hall / My Farm");
    }

    #[test]
    fn a_parent_with_no_key_shows_no_parent_even_with_a_name() {
        let view = order(
            KindData::Building {
                custom_name: String::new(),
                parent: Some(Parent { custom_name: "North Hall".into(), translation_key: String::new() }),
            },
            WorkType::Build,
        );
        assert_eq!(
            show(&display_name(&view)),
            "Building com.minecolonies.coremod.building.farm",
            "WorkOrderBuildingView.java:37 branches on the key, not on the name"
        );
    }

    #[test]
    fn a_plantation_field_has_no_upgrade_prefix_and_a_decoration_does() {
        let field = order(KindData::PlantationField, WorkType::Upgrade);
        assert_eq!(
            display_name(&field).key_of(),
            Some("com.minecolonies.coremod.building.farm"),
            "WorkOrderPlantationFieldView.java:22-28 has three arms and a default"
        );
        assert_eq!(
            display_name(&order(KindData::Decoration, WorkType::Upgrade)).key_of(),
            Some(UPGRADING_KEY)
        );
        // The field still takes the three arms it has.
        assert_eq!(
            display_name(&order(KindData::PlantationField, WorkType::Build)).key_of(),
            Some(BUILDING_KEY)
        );
        assert_eq!(
            display_name(&order(KindData::PlantationField, WorkType::Repair)).key_of(),
            Some(REPAIRING_KEY)
        );
    }

    #[test]
    fn a_miner_order_prints_its_key_and_nothing_else() {
        for work in WorkType::ALL {
            let text = display_name(&order(KindData::Miner, work));
            assert_eq!(
                text.key_of(),
                Some("com.minecolonies.coremod.building.farm"),
                "WorkOrderMinerView.java:12-15, whatever the action"
            );
            match text {
                Text::Key { args, .. } => assert!(args.is_empty()),
                Text::Literal(_) => panic!("a miner prints the translation key"),
            }
        }
    }

    #[test]
    fn the_distance_is_manhattan_and_ignores_height() {
        assert_eq!(distance_2d([0, 64, 0], [3, 64, 4]), 7, "3 + 4, not 5");
        assert_eq!(distance_2d([0, 64, 0], [0, 200, 0]), 0, "the y axis is not counted");
        assert_eq!(distance_2d([10, 64, 10], [10, 64, 10]), 0);
        assert_eq!(distance_2d([-5, 0, 0], [5, 0, 0]), 10, "the difference is absolute");
        assert_eq!(distance_2d([i32::MIN, 0, 0], [i32::MAX, 0, 0]), 4_294_967_295);
        let text = distance_text(7);
        assert_eq!(text.key_of(), Some(DISTANCE_KEY));
        assert_eq!(show(&text), "7 blocks");
    }

    #[test]
    fn the_renderer_fills_the_patterns_and_refuses_the_four_mistakes() {
        let name = Text::literal("Farm");
        assert_eq!(show(&Text::with(BUILDING_KEY, vec![Arg::Text(name.clone())])), "Building Farm");
        assert_eq!(
            show(&Text::with(UPGRADING_KEY, vec![Arg::Text(name), Arg::Number(1), Arg::Number(2)])),
            "Upgrading Farm\n1 > 2",
            "the pattern holds a newline, not the two characters"
        );
        // A number through %s, as String.format allows.
        assert_eq!(show(&Text::with(DISTANCE_KEY, vec![Arg::Number(3)])), "3 blocks");
        assert_eq!(show(&Text::with(BUILDING_KEY, vec![Arg::Number(3)])), "Building 3");

        assert_eq!(
            render("x %s y", &[], &lang),
            Err(FormatRefusal::MissingArgument { at: 0 }),
            "String.format throws MissingFormatArgumentException"
        );
        assert_eq!(
            render("%d", &[Arg::Text(Text::literal("Farm"))], &lang),
            Err(FormatRefusal::NotANumber { at: 0 })
        );
        assert_eq!(render("%1$s", &[Arg::Number(1)], &lang), Err(FormatRefusal::Positional));
        assert_eq!(render("%q", &[], &lang), Err(FormatRefusal::Unsupported { specifier: 'q' }));
        assert_eq!(render("x %", &[], &lang), Err(FormatRefusal::Unsupported { specifier: '%' }));
        assert_eq!(FormatRefusal::Positional.name(), "format.positional");
        assert_eq!(FormatRefusal::NotANumber { at: 2 }.name(), "format.not_a_number");
    }

    #[test]
    fn the_town_hall_flattens_the_name_onto_one_line_and_the_builder_does_not() {
        let upgrade = display_name(&order(plain_building(), WorkType::Upgrade));
        let flat = show(&upgrade);
        assert!(flat.contains('\n'), "the pattern holds a real newline");
        assert_eq!(one_line(&flat), "Upgrading com.minecolonies.coremod.building.farm: 2 > 3");
        // A name with no newline comes back untouched.
        assert_eq!(one_line("Building Farm"), "Building Farm");
    }

    #[test]
    fn extra_arguments_are_ignored_and_escapes_are_honoured() {
        assert_eq!(
            render("100%% %s", &[Arg::Text(Text::literal("a")), Arg::Number(9)], &lang),
            Ok("100% a".to_owned()),
            "String.format ignores what the pattern does not use"
        );
        assert_eq!(render("a%nb", &[], &lang), Ok("a\nb".to_owned()));
        assert_eq!(
            render("%s", &[Arg::Text(Text::key("no.such.key"))], &lang),
            Ok("no.such.key".to_owned()),
            "a missing translation renders as its key"
        );
        assert_eq!(render("", &[], &lang), Ok(String::new()));
    }
}
