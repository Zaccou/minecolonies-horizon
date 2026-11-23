//! The work order view: **which orders a player sees, in what order, with what state,
//! and what hides them.**
//!
//! Java reference: `core/colony/workorders/view/` — 5 files, 493 lines
//! (`AbstractWorkOrderView` 312, `WorkOrderBuildingView` 81, `WorkOrderDecorationView`
//! 42, `WorkOrderPlantationFieldView` 36, `WorkOrderMinerView` 22) — plus the two windows
//! that consume them (`WorkOrderModuleWindow.java`, `WindowInfoPage.java:171-222`) and
//! the comparator they sort with (`IWorkOrder.java:19-24`).
//!
//! | File | Question |
//! | --- | --- |
//! | [`view`] | what one order carries on the client, and which hut lists it |
//! | [`order`] | in what order, which group, what keeps one out, what a row says |
//! | [`labels`] | every label by lang key, and the `%s`/`%d` renderer they need |
//! | `MANQUANT.md` | what this slice cannot do, with the Java lines |
//!
//! **The list is two questions, not one.** The builder's tab asks *what may this hut
//! take*: `shouldShowIn`, the level gate, and the claim under the hut's manual or
//! automatic mode ([`order::listed_in_hut`], `WorkOrderModuleWindow.java:117-135`). The
//! town hall's page asks only `shouldShowIn` ([`order::listed_in_town_hall`],
//! `WindowInfoPage.java:174`) because it is where a player *reorders* orders. The two
//! sets differ: an order another hut holds and this one cannot reach is absent from the
//! first and present in the second.
//!
//! # Four things the source says that a reader would not guess
//!
//! 1. **A miner order is listed nowhere.** `WorkOrderMinerView.shouldShowIn` answers
//!    `false` for every view (`:17-21`), and the only two callers filter with exactly
//!    that method. A mineshaft level is taken by the miner's own AI; no window shows it.
//! 2. **A plantation field has no `UPGRADE` label.** Its switch has three arms and a
//!    `default` (`WorkOrderPlantationFieldView.java:22-28`), where the decoration's has
//!    four (`WorkOrderDecorationView.java:20-35`). An upgraded field prints its bare
//!    name; the port keeps that output.
//! 3. **The last row cannot be moved down.** `WindowInfoPage.updatePriority` guards the
//!    down button with `i <= workOrders.size()` and then reads `workOrders.get(i + 1)`
//!    (`:206-208`): on the last row that is out of bounds and throws. What saves the
//!    player is the **button**, hidden on the last row (`:270-273`), not the guard — the
//!    throw is one stale list away. [`order::MoveRefusal::Last`] names it.
//!
//! 4. **`getDistance2D` is not a distance.** It is `|dx| + |dz|`
//!    (`BlockPosUtil.java:423-429`) — Manhattan, height ignored, whatever the name says
//!    ([`labels::distance_2d`]).
//!
//! Two smaller ones: `AbstractWorkOrderView.setID` is an **empty method**
//! (`:123-127`), and the wire writes `stage == null ? 0` (`AbstractWorkOrder.java:765`),
//! so a stage-less order reads back as `CLEAR` and the reader cannot tell them apart.
//!
//! # Where this connects, and where it deliberately does not
//!
//! Reused, not duplicated: `colony::ordre::WorkType` and `::compare` (the model and the
//! comparator), `ai::{OrderKind, Stage}` (the builder's view of the same enum, and the
//! ten stages), `building::{Kind, MAX_BUILDING_LEVEL}`, and
//! `manager_08::work::can_build_ignoring_distance` (the level gate, cross-checked by a
//! test). `src/ui`, `src/requests` and `src/quests` hold nothing a work order view reads:
//! the list is its own window, `WorkOrderModuleWindow`, opened by the `workorderlist`
//! module (`BuildingModules.java:442-443`, `WorkOrderListModuleView.java:41-44`) and not
//! by one of the hut screens `src/ui` describes. `MANQUANT.md` §1 says so with the lines.

pub mod labels;
pub mod order;
pub mod view;

pub use labels::{
    display_name, distance_2d, distance_text, one_line, render, Arg, FormatRefusal, Text,
    ALREADY_CLAIMED_KEY,
    ASSIGN_KEY, BUILDING_KEY, CANCEL_KEY, CANNOT_BUILD_KEY, DISTANCE_KEY, FORMATS, JOIN_KEY,
    NO_WORKER_KEY, REMOVING_KEY, REPAIRING_KEY, UPGRADING_KEY,
};
pub use order::{
    compare, group, listed_in_hut, listed_in_town_hall, reprioritised, row, sort_for_colony,
    sort_for_hut, Group, HutView, Label, MoveRefusal, Row, RowRefusal, Step,
};
pub use view::{
    stage_from_ordinal, stage_ordinal, strip_pack_prefix, work_type_of, Bounds, KindData, Parent,
    View, ViewKind, ORIGIN, STAGE_ORDINALS,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::ordre::WorkType;

    /// A builder's hut holding one order, seeing three others, of the four kinds.
    fn colony() -> Vec<View> {
        let at = [10, 64, 10];
        let mut current = View::empty(
            1,
            KindData::Building { custom_name: "My Farm".into(), parent: None },
        );
        current.claimed_by = at;
        current.priority = 0;
        current.location = [10, 64, 10];
        current.current_level = 1;
        current.target_level = 2;
        current.work_order = WorkType::Upgrade;

        let mut queued = View::empty(2, KindData::Decoration);
        queued.claimed_by = at;
        queued.priority = 5;
        queued.location = [20, 64, 10];
        queued.translation_key = "com.minecolonies.coremod.deco.well".into();

        let mut free = View::empty(3, KindData::PlantationField);
        free.priority = 9;
        free.location = [30, 64, 30];
        free.translation_key = "com.minecolonies.coremod.field.wheat".into();

        let mut elsewhere = View::empty(4, KindData::Building {
            custom_name: String::new(),
            parent: None,
        });
        elsewhere.claimed_by = [99, 64, 99];
        elsewhere.priority = 99;
        elsewhere.location = [40, 64, 40];
        elsewhere.translation_key = "com.minecolonies.coremod.building.miner".into();

        let mut miner = View::empty(5, KindData::Miner);
        miner.priority = 100;
        miner.location = [50, 64, 50];

        vec![current, queued, free, elsewhere, miner]
    }

    #[test]
    fn what_the_builder_sees_in_manual_mode_and_in_which_order() {
        let hut = HutView::manual([10, 64, 10], 1);
        let mut visible: Vec<View> = colony().into_iter().filter(|view| listed_in_hut(view, &hut)).collect();
        sort_for_hut(&mut visible, Some(1), hut.at);
        // 1 is current, 2 is claimed here at priority 5, 3 is free at 9; 4 is another
        // hut's and 5 is a miner, which no list shows.
        assert_eq!(visible.iter().map(|view| view.id).collect::<Vec<i32>>(), [1, 2, 3]);

        let rows: Vec<Row> =
            visible.iter().map(|view| row(view, &hut, Some(1))).collect();
        assert!(rows[0].outlined, "the hut's current order");
        assert_eq!(rows[0].label, Some(Label::Cancel), "this hut holds it");
        // The second row is also this hut's, so it reads Cancel and its refusal is
        // computed but never applied (WorkOrderModuleWindow.java:217-220).
        assert_eq!(rows[1].label, Some(Label::Cancel));
        assert_eq!(rows[1].refusal, Some(RowRefusal::AlreadyClaimed));
        assert!(!rows[1].disabled);
        // The third is unclaimed, so manual mode offers it.
        assert_eq!(rows[2].label, Some(Label::Assign));
        assert_eq!(rows[2].refusal, None, "unclaimed, in range, staffed");
        assert!(!rows[2].disabled);
        // Distances are Manhattan from the hut, height ignored.
        assert_eq!(rows[0].distance, 0);
        assert_eq!(rows[1].distance, 10);
        assert_eq!(rows[2].distance, 40);
        assert_eq!(
            display_name(&visible[2]).key_of(),
            Some(BUILDING_KEY),
            "a field builds, it does not upgrade"
        );
    }

    #[test]
    fn what_the_same_hut_sees_in_automatic_mode_and_what_the_town_hall_sees() {
        let hut = HutView::automatic([10, 64, 10], 1);
        let mut visible: Vec<View> = colony().into_iter().filter(|view| listed_in_hut(view, &hut)).collect();
        sort_for_hut(&mut visible, Some(1), hut.at);
        // Automatic: only what the server assigned, so the free field is not offered.
        assert_eq!(visible.iter().map(|view| view.id).collect::<Vec<i32>>(), [1, 2]);
        assert!(visible.iter().all(|view| group(view, Some(1), hut.at) != Group::Available));

        // The town hall shows the other hut's order too, and the field, but never a miner.
        let mut town: Vec<View> = colony().into_iter().filter(listed_in_town_hall).collect();
        sort_for_colony(&mut town);
        assert_eq!(town.iter().map(|view| view.id).collect::<Vec<i32>>(), [4, 3, 2, 1]);
        assert!(town.iter().all(|view| view.kind() != ViewKind::Miner));
    }
}
