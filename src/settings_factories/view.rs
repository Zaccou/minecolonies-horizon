//! `ISettingsModuleView`: the client half — what arrives, what is shown, what a click
//! does.
//!
//! Java reference: `ISettingsModuleView.java` (12 lines — an empty marker extending
//! `IBuildingModuleView` and `ICommonSettingsModule`) and its one implementation
//! `SettingsModuleView.java` (135): `deserialize` (`:40-69`), `getSettingsToShow`
//! (`:76-87`), `getSetting` (`:92-95`), `trigger` (`:117-125`), `updateSetting`
//! (`:128-134`).
//!
//! **This is not a second settings container.** `building_settings_api::Settings` is
//! already the map, the update and the save, for both sides — it says so and gives its
//! reason (the sides differ only in who calls `trigger`). What the view adds is three
//! rules that live in `SettingsModuleView` and nowhere else, so they are three functions
//! over `Settings`, not a struct beside it:
//!
//! | Rule | Java | Here |
//! | --- | --- | --- |
//! | a settings payload merges, and a key it no longer holds disappears | `:42-68` | [`merge`] |
//! | an inactive row is shown only if it greys out instead of hiding | `:81` | [`to_show`] |
//! | a click on an inactive setting does nothing and sends nothing | `:120-123` | [`trigger`] |
//!
//! **The merge runs the other way than the save load, and both are Java's.**
//! `SettingsModule.deserializeNBT` hands the *declared* setting to the loaded one
//! (`SettingsModule.java:70`), so the page's own list of names wins.
//! `SettingsModuleView.deserialize` hands the *arriving* setting to the held one
//! (`:65-66`), so the server's list wins. Same two methods (`updateSetting` then
//! `copyValue`), opposite arguments; `module::Settings::apply_one` holds the first
//! direction, [`merge`] the second.

use crate::building_settings_api::{Settings, Shape, Value};

use super::{Refusal, SettingKey};

/// What a settings payload did to the page, by key.
///
/// Every field is a list rather than a count because Java's answers are per key: a save
/// that lost a setting names it (`"Detected Removed Setting"`), and this port names the
/// ones it could not place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MergeReport {
    /// Keys whose value the payload replaced.
    pub updated: Vec<SettingKey>,
    /// Keys the payload no longer holds. **Java removes them** (`:59-62`);
    /// `Settings` has no `remove`, so they are reported and stay (`MANQUANT.md` §4).
    pub removed: Vec<SettingKey>,
    /// Keys the payload holds and the page does not declare. **Java adds them**
    /// (`:52`, `putIfAbsent`); `Settings` is a closed map, so they are reported.
    pub added: Vec<SettingKey>,
    /// A key it could not take, with the stable name of the refusal: `settings.factory.*`
    /// for this module's own rules, and `settings.refusal.*` for a rule the value
    /// module states, which arrives through [`Refusal::FromValue`].
    pub refused: Vec<(SettingKey, String)>,
}

/// `SettingsModuleView.deserialize` (`:40-69`): merge a payload into the page.
///
/// Two passes, in Java's order. First every arriving key is placed if the page has no
/// such key (`:52`) — the report calls that `added`, because `Settings` cannot grow.
/// Then every key the page holds is either refreshed from the payload or, when the
/// payload has none, forgotten (`:59-62`).
///
/// The refresh is `updateSetting` (the arriving list of names replaces the held one,
/// index pulled down) followed by `copyValue` (the held index becomes the position of
/// the arriving current name): `StringSetting.java:169-181`, `:184-190`. Both steps are
/// already `Value::adopt_choices` and `Value::set_choice`; nothing is re-derived here.
/// A list whose arriving index its own list cannot hold is refused rather than copied:
/// Java calls `getValue` there and throws `IndexOutOfBoundsException`
/// (`StringSetting.java:73-75`).
pub fn merge(settings: &mut Settings, payload: &[(SettingKey, Value)]) -> MergeReport {
    let held: Vec<SettingKey> = settings
        .entries()
        .iter()
        .map(|entry| SettingKey {
            kind: entry.kind(),
            id: entry.id().to_owned(),
        })
        .collect();
    let mut report = MergeReport::default();

    // `settings.putIfAbsent(settingsKey, setting)` (`:52`).
    for (key, _) in payload {
        if !held.contains(key) {
            report.added.push(key.clone());
        }
    }

    for key in &held {
        let Some((_, fresh)) = payload.iter().find(|(candidate, _)| candidate == key) else {
            report.removed.push(key.clone());
            continue;
        };
        let Some(current) = settings.value(key.id()) else {
            continue;
        };
        // A payload of another shape is the value module's own refusal
        // (`Refusal::WrongKind`), because that is what `Settings::set` would answer
        // below; checking first keeps a list from being read as an unreadable list.
        if current.shape() != fresh.shape() {
            let refusal = Refusal::FromValue(crate::building_settings_api::Refusal::WrongKind {
                id: key.id().to_owned(),
                expected: current.shape(),
                found: fresh.shape(),
            });
            report.refused.push((key.clone(), refusal.name().to_owned()));
            continue;
        }
        let mut next = current.clone();
        if matches!(next, Value::Choice { .. }) {
            // `updateSetting`: the arriving names replace the held ones.
            if let Err(refusal) = next.adopt_choices(key.id(), fresh.choices().to_vec()) {
                report.refused.push((key.clone(), refusal.name().to_owned()));
                continue;
            }
            // `copyValue`: the held index becomes the arriving current name.
            let Some(name) = fresh.choice() else {
                let (index, len) = match fresh {
                    Value::Choice { choices, index } => (*index, choices.len()),
                    _ => (0, 0),
                };
                let refusal = Refusal::Unreadable {
                    id: key.id().to_owned(),
                    index,
                    len,
                };
                report.refused.push((key.clone(), refusal.name().to_owned()));
                continue;
            };
            if let Err(refusal) = next.set_choice(key.id(), name) {
                report.refused.push((key.clone(), refusal.name().to_owned()));
                continue;
            }
        } else {
            // `updateSetting` is the default no-op for these four
            // (`ISetting.java:99`); `copyValue` is the whole refresh
            // (`BoolSetting.java:116-122`, `IntSetting.java:122-128`,
            // `BlockSetting.java:171-177`, `RecipeSetting.java:210-216`).
            next = fresh.clone();
        }
        match settings.set(key.id(), next) {
            Ok(()) => report.updated.push(key.clone()),
            Err(refusal) => report.refused.push((
                key.clone(),
                Refusal::FromValue(refusal).name().to_owned(),
            )),
        }
    }

    report
}

/// `getSettingsToShow` (`:76-87`): the rows the window draws, in registration order.
///
/// A setting is drawn when it is active **or** when it does not hide itself while
/// inactive. Which four hide is `SettingKind::hides_when_inactive`
/// (`RecipeSetting.java:204-207`, `DynamicTreesSetting.java:35-38`,
/// `GuardPatrolModeSetting.java:54-57`, `GuardFollowModeSetting.java:52-55`); the other
/// nine are drawn greyed out. `active` is the caller's because `isActive` reads a
/// research, a loaded mod or a sibling setting — `MANQUANT.md` §5.
pub fn to_show(
    settings: &Settings,
    active: impl Fn(&SettingKey) -> bool,
) -> Vec<SettingKey> {
    settings
        .entries()
        .iter()
        .filter_map(|entry| {
            let key = SettingKey {
                kind: entry.kind(),
                id: entry.id().to_owned(),
            };
            (active(&key) || !entry.kind().hides_when_inactive()).then_some(key)
        })
        .collect()
}

/// What one click did, before the message goes out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the four answers a setting's trigger() can give here
pub enum Click {
    /// `BoolSetting.trigger` (`BoolSetting.java:110-113`), with the value it moved to.
    Toggled(bool),
    /// `StringSetting.trigger` (`:139-162`), with the index it moved to.
    Cycled(usize),
    /// `ISetting`'s default `trigger()` is empty (`ISetting.java:62`), and `IntSetting`,
    /// `BlockSetting` and `RecipeSetting` do not override it — the value came from the
    /// text field or the picker before the click, and the message still goes out.
    Nothing,
    /// The setting is switched off: nothing is called and nothing is sent (`:120-121`).
    Inactive,
}

impl Click {
    /// Whether `SettingsModuleView.trigger` sends its message after this. It does for
    /// every active row (`:122-123`), including the three that changed nothing.
    pub fn sends(&self) -> bool {
        !matches!(self, Click::Inactive)
    }
}

/// `SettingsModuleView.trigger` (`:117-125`): check the key, check the setting is
/// active, then let the setting act.
///
/// Java dereferences `settings.get(key)` without a null test (`:119`); the port names
/// that case. `allowed` is the setting's own `isIndexAllowed` (`StringSetting.java:164-167`),
/// narrowed by the beekeeper to refuse `BOTH` without `BEEKEEP_2`
/// (`BeekeeperCollectionSetting.java:62-66`).
pub fn trigger(
    settings: &mut Settings,
    key: &SettingKey,
    active: impl Fn(&SettingKey) -> bool,
    allowed: impl Fn(usize) -> bool,
) -> Result<Click, Refusal> {
    let declared = settings
        .entry(key.id())
        .map(|entry| entry.kind())
        .ok_or_else(|| Refusal::NotDeclared {
            id: key.id().to_owned(),
        })?;
    key.admits(declared)?;
    if !active(key) {
        return Ok(Click::Inactive);
    }
    match declared.shape() {
        Shape::Bool => settings
            .toggle(key.id())
            .map(Click::Toggled)
            .map_err(Refusal::FromValue),
        Shape::Choice => settings
            .cycle(key.id(), allowed)
            .map(Click::Cycled)
            .map_err(Refusal::FromValue),
        Shape::Int | Shape::Block | Shape::Recipe => Ok(Click::Nothing),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building_settings_api::SettingKind;
    use crate::colony_buildings::ModuleKey;

    fn guard() -> Settings {
        Settings::of(ModuleKey::GuardSettings).expect("a guard page")
    }

    fn farmer() -> Settings {
        Settings::of(ModuleKey::FarmerSettings).expect("a farmer page")
    }

    fn key(kind: SettingKind, id: &str) -> SettingKey {
        SettingKey::new(kind, id).expect("a declared path")
    }

    #[test]
    fn a_payload_replaces_the_values_it_holds_and_the_defaults_stay_the_page_s_own() {
        let mut settings = farmer();
        let report = merge(
            &mut settings,
            &[(key(SettingKind::Bool, "fertilize"), Value::Bool(false))],
        );
        assert_eq!(report.updated, vec![key(SettingKind::Bool, "fertilize")]);
        assert_eq!(settings.flag("fertilize"), Some(false));
        assert_eq!(
            settings.entry("fertilize").map(|entry| entry.initial().as_bool()),
            Some(Some(true)),
            "copyValue copies the value only (BoolSetting.java:116-122)"
        );
        assert_eq!(
            report.removed,
            vec![key(SettingKind::CrafterRecipe, "recipemode")],
            "a key the payload no longer holds is Java's removal (:59-62)"
        );
    }

    #[test]
    fn the_arriving_names_win_over_the_declared_ones_in_this_direction_only() {
        let mut settings = farmer();
        let names: Vec<String> = vec!["x".to_owned(), "y".to_owned()];
        let fresh = Value::Choice {
            choices: names,
            index: 1,
        };
        let report = merge(
            &mut settings,
            &[(key(SettingKind::CrafterRecipe, "recipemode"), fresh)],
        );
        assert_eq!(report.refused, Vec::new());
        let held = settings.value("recipemode").expect("a declared choice");
        assert_eq!(
            held.choices(),
            ["x".to_owned(), "y".to_owned()].as_slice(),
            "the server's list replaced the page's"
        );
        assert_eq!(held.choice(), Some("y"), "copyValue follows the arriving name");
    }

    #[test]
    fn an_arriving_index_its_own_list_cannot_hold_is_refused_not_copied() {
        let mut settings = guard();
        let fresh = Value::Choice {
            choices: vec!["only".to_owned()],
            index: 9,
        };
        let report = merge(
            &mut settings,
            &[(key(SettingKind::GuardTask, "guardtask"), fresh)],
        );
        assert_eq!(
            report.refused,
            vec![(
                key(SettingKind::GuardTask, "guardtask"),
                "settings.factory.unreadable".to_owned()
            )]
        );
        assert_eq!(
            settings.value("guardtask").and_then(Value::choice),
            Some("com.minecolonies.core.guard.setting.patrol"),
            "a refused entry leaves the held value alone"
        );
    }

    #[test]
    fn a_key_the_page_does_not_declare_is_reported_because_java_would_have_added_it() {
        let mut settings = farmer();
        let report = merge(
            &mut settings,
            &[(key(SettingKind::Bool, "ploughing"), Value::Bool(true))],
        );
        assert_eq!(report.added, vec![key(SettingKind::Bool, "ploughing")]);
        assert_eq!(settings.value("ploughing"), None, "Settings is a closed map");
        assert_eq!(report.updated, Vec::new());
        assert_eq!(
            report.removed.len(),
            2,
            "both farmer settings are absent from this payload"
        );
    }

    #[test]
    fn an_inactive_row_is_hidden_only_by_the_four_kinds_that_say_so() {
        let settings = guard();
        let all = to_show(&settings, |_| true);
        assert_eq!(all.len(), 5, "an active page shows its five rows");
        let shown = to_show(&settings, |key| {
            key.id() != "patrolmode" && key.id() != "followmode"
        });
        let ids: Vec<&str> = shown.iter().map(SettingKey::id).collect();
        assert_eq!(
            ids,
            vec!["guardtask", "retreat", "hiretrainee"],
            "the two mode rows disappear, the three greyed-out ones stay (:81)"
        );
        let none = to_show(&settings, |_| false);
        let left: Vec<&str> = none.iter().map(SettingKey::id).collect();
        assert_eq!(
            left,
            vec!["guardtask", "retreat", "hiretrainee"],
            "the two modes hide themselves; the three others are greyed out, not dropped"
        );
    }

    #[test]
    fn a_click_toggles_a_bool_cycles_a_list_and_resends_a_number_unchanged() {
        let mut settings = guard();
        assert_eq!(
            trigger(&mut settings, &key(SettingKind::Bool, "retreat"), |_| true, |_| true),
            Ok(Click::Toggled(false))
        );
        assert_eq!(
            settings.flag("retreat"),
            Some(false),
            "the click toggled before any message"
        );
        assert_eq!(
            trigger(
                &mut settings,
                &key(SettingKind::GuardTask, "guardtask"),
                |_| true,
                |_| true
            ),
            Ok(Click::Cycled(1))
        );
        assert!(Click::Cycled(1).sends());
        let mut crusher = Settings::of(ModuleKey::CrusherSettings).expect("a crusher page");
        assert_eq!(
            trigger(
                &mut crusher,
                &key(SettingKind::Int, "dailylimit"),
                |_| true,
                |_| true
            ),
            Ok(Click::Nothing)
        );
        assert_eq!(crusher.number("dailylimit"), Some(0), "a number never changes on a click");
        assert!(Click::Nothing.sends(), "the message still goes out (:122-123)");
    }

    #[test]
    fn a_click_on_an_inactive_setting_changes_nothing_sends_nothing_and_the_key_is_checked() {
        let mut settings = guard();
        assert_eq!(
            trigger(
                &mut settings,
                &key(SettingKind::Bool, "retreat"),
                |_| false,
                |_| true
            ),
            Ok(Click::Inactive)
        );
        assert_eq!(settings.flag("retreat"), Some(true), "an inactive click is not a toggle");
        assert!(!Click::Inactive.sends());
        assert_eq!(
            trigger(
                &mut settings,
                &key(SettingKind::Int, "retreat"),
                |_| true,
                |_| true
            ),
            Err(Refusal::KeyClass {
                id: "retreat".to_owned(),
                declared: SettingKind::Bool,
                given: SettingKind::Int
            })
        );
        assert_eq!(
            trigger(&mut settings, &key(SettingKind::Bool, "absent"), |_| true, |_| true),
            Err(Refusal::NotDeclared {
                id: "absent".to_owned()
            })
        );
    }
}
