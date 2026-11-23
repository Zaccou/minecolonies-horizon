//! Which buttons of a hut screen may fire now, and why the others may not.
//!
//! Java reference: `AbstractWindowSkeleton.registerButton`
//! (`core/client/gui/AbstractWindowSkeleton.java:130`) binds a pane id to a
//! handler; each window then enables or hides a button from a **view** fact —
//! `AbstractWindowWorkerModuleBuilding.java:143-151` reads the level before it
//! opens the hire window, `WindowBarracksBuilding.java:92-96` hides the spies
//! button below level three, `AbstractWindowMainWindow.updateButtonBuild`
//! (`AbstractBuildingMainWindow.java:133-163`) picks the build button's label
//! from the state of the building's **work order**.
//!
//! This module answers exactly those three facts for a click, and nothing else:
//! the rest of a button's refusals are the *server's* answer to the message it
//! sends (`Effect::Sends`), which no screen can know in advance and which
//! `crate::ui::action` already names.
//!
//! **A refusal is never invented here.** Every runtime refusal is a variant the
//! screen already declares on that button ([`crate::ui::Action::refusals`]), and a
//! test walks every screen at every level to hold it: a button that starts
//! refusing for a reason the table does not carry is a table bug, not a new rule.
//!
//! **Two facts the colony record does hold are used.** The **level** comes from
//! the record (`crate::colony::Building::level`, Java's `buildingLevel`), and the
//! **work order** from the record's live orders (`crate::colony::WorkOrder`),
//! which is where `isBuilding`/`isRepairing`/`isDeconstructing` come from
//! (`AbstractBuildingView.java:325-340`).

use crate::colony::{Building as Record, Colony, WorkType};
use crate::ui::{self, Action, Effect, Screen};

use super::HutClick;

/// The level the barracks needs before it shows its spies button: **three**, from
/// `BUILDING_LEVEL_FOR_LIST` (`WindowBarracksBuilding.java:57`, read at `:92-96`
/// and again at `:113`).
pub const SPIES_LEVEL: i32 = 3;

/// The build button's XML id, the one button whose label this module computes
/// (`AbstractBuildingMainWindow.java:71-86`, `:133-163`).
pub const BUILD_ID: &str = "build";

/// Whether one button may fire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: two answers, since a screen fact is either known or it is not
pub enum Availability {
    Open,
    /// The screen's own reason, from its declared set.
    Refused(ui::Refusal),
}

/// One button of a screen, with the label and the state it has now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value
pub struct Offered {
    /// The screen's action, refined from the building's state when the label
    /// depends on it ([`refine`]).
    pub action: Action,
    pub state: Availability,
}

impl Offered {
    /// Whether a click on this button would do something.
    pub fn may(&self) -> bool {
        matches!(self.state, Availability::Open)
    }

    /// The reason it would not, when there is one.
    pub fn refusal(&self) -> Option<ui::Refusal> {
        match self.state {
            Availability::Open => None,
            Availability::Refused(refusal) => Some(refusal),
        }
    }
}

/// Every button of the screen, in the order the window registers them
/// (`AbstractBuildingMainWindow.java:47-51`, then the subclass's own).
pub fn offer(screen: &Screen, hut: &HutClick, record: &Record, colony: &Colony) -> Vec<Offered> {
    screen
        .actions
        .iter()
        .map(|action| Offered {
            action: refine(*action, hut, record, colony),
            state: availability(action, record),
        })
        .collect()
}

/// Whether the screen lets this button fire, from the two facts the record has.
///
/// **Keyed on the effect, not on the pane id.** `hire` is the id of two
/// different buttons: the hut's own, which opens the hire window
/// (`AbstractWindowWorkerModuleBuilding.java:143-151`), and the assign window's
/// row button, whose gate is a free place and the housing mode
/// (`WindowAssignCitizen.java:301-317`) — a different rule this module does not
/// answer. Only the two `Opens` effects carry Java's level test.
pub fn availability(action: &Action, record: &Record) -> Availability {
    match action.effect {
        // A hut that is not built answers the level-0 message and opens nothing.
        // The home's assign button is the same test (`WindowHutLiving.java:113-125`).
        Effect::Opens(ui::screen::HIRE_ID) | Effect::Opens(ui::screen::ASSIGN_ID)
            if record.level == 0 =>
        {
            Availability::Refused(ui::Refusal::NotBuilt)
        }
        // `WindowBarracksBuilding.java:92-96`: below three the button is not drawn
        // at all, which is a refusal with no message (`ui::Refusal::key` is `None`).
        Effect::OpensJava("WindowsBarracksSpies") if record.level < SPIES_LEVEL => {
            Availability::Refused(ui::Refusal::SpiesBelowLevel)
        }
        _ => Availability::Open,
    }
}

/// The action with the label and the effect the building's state gives it.
///
/// **Only the build button changes**, and it changes completely: Java decides by
/// reading its own label back (`AbstractBuildingMainWindow.java:67-71`), so the
/// label *is* the state and [`crate::ui::BuildLabel`] carries both the key and the
/// effect. Every other button of these screens keeps the table's own value.
pub fn refine(action: Action, hut: &HutClick, record: &Record, colony: &Colony) -> Action {
    if action.id != BUILD_ID {
        return action;
    }
    let (building, repairing, removing) = work_orders(colony, hut.at);
    let label = ui::build_label(building, record.level, repairing, removing);
    Action {
        id: action.id,
        label: label.key(),
        effect: label.effect(),
        refusals: action.refusals,
    }
}

/// The three flags Java's view computes from the building's work order, in its
/// own order of tests (`AbstractBuildingView.java:325-340`):
/// **building** (`isBuilding`: the order's target level is above the current
/// one, which is a `BUILD` or an `UPGRADE`), **repairing** (`isRepairing`) and
/// **deconstructing** (`isDeconstructing`).
///
/// A finished or called-off order is not live (`OrderState::is_live`), and Java
/// has removed it by then (`WorkManager.java:80-95`), so only live orders count.
pub fn work_orders(colony: &Colony, at: [i32; 3]) -> (bool, bool, bool) {
    let mut building = false;
    let mut repairing = false;
    let mut removing = false;
    for order in colony
        .orders
        .iter()
        .filter(|order| order.at == at && order.state.is_live())
    {
        match order.work {
            // `WorkOrderBuilding.java:45-59`: a BUILD targets level 1 and an
            // UPGRADE the level above, so both raise the building.
            WorkType::Build | WorkType::Upgrade => building = true,
            WorkType::Repair => repairing = true,
            // `:52-54`: a removal's target level is 0, which is exactly Java's
            // `isDeconstructing` test.
            WorkType::Remove => removing = true,
        }
    }
    (building, repairing, removing)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks;
    use crate::building::Kind;
    use crate::hut::{initial_data, state_of, with_hired};
    use crate::ui::screen::{HUT_BARRACKS_ID, HUT_BUILDER_ID, HUT_LIVING_ID, SCREENS};

    const AT: [i32; 3] = [4, 64, -2];

    fn hut() -> HutClick {
        let mut data = initial_data();
        data.extend(with_hired(0));
        HutClick {
            at: AT,
            block: blocks::block_of(Kind::Builder).expect("the builder's block"),
            kind: Kind::Builder,
            state: state_of(&data),
        }
    }

    fn record(level: i32) -> Record {
        Record::new("minecolonies:builder", AT, level)
    }

    fn colony() -> Colony {
        Colony::new(7, "Bridgewater", "minecraft:overworld", [0, 70, 0], 1)
    }

    fn screen(id: &str) -> &'static Screen {
        ui::screen_by_id(id).expect("a screen of the table")
    }

    fn offered(screen: &Screen, record: &Record, colony: &Colony, id: &str) -> Offered {
        offer(screen, &hut(), record, colony)
            .into_iter()
            .find(|offered| offered.action.id == id)
            .unwrap_or_else(|| panic!("{} has no {id}", screen.id))
    }

    #[test]
    fn a_hut_that_is_not_built_refuses_hire_and_assign() {
        let builder = screen(HUT_BUILDER_ID);
        let hire = offered(builder, &record(0), &colony(), "hire");
        assert_eq!(hire.state, Availability::Refused(ui::Refusal::NotBuilt));
        assert!(!hire.may());
        assert_eq!(hire.refusal().and_then(|refusal| refusal.key()), Some("com.minecolonies.coremod.gui.workerhuts.level0"));
        // The home's assign button is the same test on the same level.
        let home = screen(HUT_LIVING_ID);
        let assign = offered(home, &record(0), &colony(), "assign");
        assert_eq!(assign.state, Availability::Refused(ui::Refusal::NotBuilt));
        // And a level-1 hut of the same kind is not refused.
        assert!(offered(builder, &record(1), &colony(), "hire").may());
    }

    #[test]
    fn a_built_hut_offers_its_hire_button_and_the_others_that_have_no_gate() {
        let builder = screen(HUT_BUILDER_ID);
        let colony = colony();
        let all = offer(builder, &hut(), &record(2), &colony);
        assert!(all.iter().all(Offered::may), "{all:?}");
        // `recall` has no precondition at all in Java: it sends and the server may
        // refuse (`RecallCitizenMessage.java:97-99`).
        assert_eq!(
            offered(builder, &record(2), &colony, "recall").state,
            Availability::Open
        );
    }

    #[test]
    fn the_barracks_hides_its_spies_below_level_three() {
        let barracks = screen(HUT_BARRACKS_ID);
        let colony = colony();
        for level in 0..SPIES_LEVEL {
            let spies = offered(barracks, &record(level), &colony, "hireSpies");
            assert_eq!(
                spies.state,
                Availability::Refused(ui::Refusal::SpiesBelowLevel),
                "level {level}"
            );
            assert_eq!(spies.refusal().and_then(|refusal| refusal.key()), None);
        }
        for level in SPIES_LEVEL..=5 {
            assert!(offered(barracks, &record(level), &colony, "hireSpies").may());
        }
        assert_eq!(SPIES_LEVEL, 3, "WindowBarracksBuilding.java:57");
    }

    #[test]
    fn the_build_button_reads_the_colonys_live_work_orders() {
        let builder = screen(HUT_BUILDER_ID);
        let mut colony = colony();
        let label_of = |colony: &Colony, level: i32| {
            offered(builder, &record(level), colony, BUILD_ID).action
        };

        // No order at all: "build or repair", and the click opens the build tool.
        let idle = label_of(&colony, 1);
        assert_eq!(idle.label, "com.minecolonies.coremod.gui.workerhuts.buildrepair");
        assert_eq!(idle.effect, Effect::OpensJava("WindowBuildBuilding"));

        // A BUILD on a hut that is not built, then an UPGRADE on a built one.
        colony.place_order("minecolonies:builder", AT, WorkType::Build, 1);
        let building = label_of(&colony, 0);
        assert_eq!(building.label, "com.minecolonies.coremod.gui.workerhuts.cancelbuild");
        assert_eq!(building.effect, Effect::Sends("BuildRequestMessage"));

        colony.place_order("minecolonies:builder", AT, WorkType::Upgrade, 3);
        let upgrading = label_of(&colony, 2);
        assert_eq!(upgrading.label, "com.minecolonies.coremod.gui.workerhuts.cancelupgrade");

        colony.place_order("minecolonies:builder", AT, WorkType::Repair, 2);
        let repairing = label_of(&colony, 2);
        assert_eq!(repairing.label, "com.minecolonies.coremod.gui.workerhuts.cancelrepair");

        colony.place_order("minecolonies:builder", AT, WorkType::Remove, 0);
        let removing = label_of(&colony, 2);
        assert_eq!(
            removing.label,
            "com.minecolonies.coremod.gui.workerhuts.canceldeconstruction"
        );

        // A called-off order is not live any more, so the button goes back to idle.
        let id = colony.place_order("minecolonies:builder", AT, WorkType::Build, 1);
        assert_eq!(colony.cancel_order(1, id), Ok(()));
        assert_eq!(label_of(&colony, 2).label, idle.label);
    }

    #[test]
    fn no_button_is_refused_for_a_reason_it_does_not_declare() {
        let colony = colony();
        for screen in SCREENS {
            for level in 0..=5 {
                let record = record(level);
                for offered in offer(screen, &hut(), &record, &colony) {
                    if let Availability::Refused(refusal) = offered.state {
                        assert!(
                            offered.action.refusals.contains(&refusal),
                            "{}.{} refuses with {refusal} at level {level}, which it does not declare",
                            screen.id,
                            offered.action.id
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn every_button_of_a_screen_is_offered_once_in_the_windows_order() {
        let colony = colony();
        for screen in SCREENS {
            let offered = offer(screen, &hut(), &record(1), &colony);
            let ids: Vec<&str> = offered.iter().map(|offered| offered.action.id).collect();
            let declared: Vec<&str> = screen.actions.iter().map(|action| action.id).collect();
            assert_eq!(ids, declared, "{}", screen.id);
            // The four facts of one button, carried through untouched.
            for (given, table) in offered.iter().zip(screen.actions) {
                assert_eq!(given.action.id, table.id);
                assert_eq!(given.action.refusals, table.refusals);
                if table.id != BUILD_ID {
                    assert_eq!(given.action.label, table.label);
                    assert_eq!(given.action.effect, table.effect);
                }
            }
        }
    }
}
