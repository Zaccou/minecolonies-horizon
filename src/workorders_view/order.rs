//! In what order a list shows the work orders, what keeps one out of it, and what one
//! row says about it.
//!
//! Java reference: `WorkOrderModuleWindow` — `updateWorkOrders` (`:114-137`, the
//! predicate), `sortWorkOrders` (`:142-147`), `getWorkOrderGroup` (`:157-168`),
//! `updateAvailableWorkOrders` (`:176-232`, the row), `selectWorkOrder` (`:239-253`) —
//! `WindowInfoPage.updateWorkOrders`, `sortWorkOrders` and `updatePriority`
//! (`:171-222`, the town hall's list and its two arrows), and the comparator itself,
//! `IWorkOrder.WORK_ORDER_COMPARATOR` (`api/colony/workorders/IWorkOrder.java:19-24`).
//!
//! **Two lists answer different questions about the same orders.** The builder's asks
//! "what may *this* hut take" — claim, level gate, manual/automatic — then groups what
//! is left. The town hall's asks only `shouldShowIn`, because the town hall is where a
//! player *reorders* orders, not where one is assigned. Using one filter where the other
//! belongs shows the wrong set, which is why they are two functions and not one with a
//! flag.
//!
//! **In automatic mode one group is unreachable.** The automatic filter keeps only what
//! this hut holds, so [`Group::Available`] never appears; the manual one keeps the
//! unclaimed orders too, so all three do.

use std::cmp::Ordering;

use super::labels::{self, Text};
use super::view::{ORIGIN, View};

/// The order a list shows: higher priority first, then the **lower** id
/// (`IWorkOrder.java:19-24`: priority reversed, id ascending as the tie-breaker).
///
/// The same rule as `colony::ordre::compare` over the server model; the test walks both
/// so a change to one is caught by the other.
pub fn compare(left: &View, right: &View) -> Ordering {
    right.priority.cmp(&left.priority).then_with(|| left.id.cmp(&right.id))
}

/// Which block of the list an order is drawn in (`WorkOrderModuleWindow.java:157-168`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
// exhaustive: the three groups getWorkOrderGroup answers
pub enum Group {
    /// `0`: the order the hut works on now, drawn first and outlined green
    /// (`:180-184`).
    Current,
    /// `1`: another order this hut holds.
    ClaimedHere,
    /// `2`: an order nobody holds — reachable only in manual mode.
    Available,
}

impl Group {
    /// The number the comparator sorts on (`:145`), which is Java's own index.
    pub fn ordinal(self) -> i32 {
        match self {
            Group::Current => 0,
            Group::ClaimedHere => 1,
            Group::Available => 2,
        }
    }

    /// A stable name, for a log line or a test.
    pub fn name(self) -> &'static str {
        match self {
            Group::Current => "current",
            Group::ClaimedHere => "claimed_here",
            Group::Available => "available",
        }
    }
}

/// The group of one order. Java tests the id first (`:159-162`), then the claim
/// (`:163-166`), so an order that is both current *and* claimed here is `Current` — the
/// only answer that matters for the outline.
pub fn group(view: &View, current: Option<i32>, hut_at: [i32; 3]) -> Group {
    if current == Some(view.id) {
        Group::Current
    } else if view.claimed_by == hut_at {
        Group::ClaimedHere
    } else {
        Group::Available
    }
}

/// The building view a list belongs to: the facts the filter and the row need, which
/// Java reads off `IBuildingView`. `manual` is `BuildingBuilder.MODE == MANUAL_SETTING`
/// (`WorkOrderModuleWindow.java:78`; the keys are `manager_08::work::{MODE_SETTING,
/// MANUAL_SETTING}`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HutView {
    /// `buildingView.getPosition()`.
    pub at: [i32; 3],
    /// `buildingView.getBuildingLevel()`.
    pub level: i32,
    /// The hut takes an order only when a player assigns one.
    pub manual: bool,
    /// `!getAllAssignedCitizens().isEmpty()` — **not** part of the filter, only of the
    /// row's refusal (`:201-205`): a hut with no worker still lists what it may take,
    /// it simply cannot assign any of it.
    pub staffed: bool,
}

impl HutView {
    /// A staffed hut in automatic mode.
    pub fn automatic(at: [i32; 3], level: i32) -> HutView {
        HutView { at, level, manual: false, staffed: true }
    }

    /// A staffed hut in manual mode.
    pub fn manual(at: [i32; 3], level: i32) -> HutView {
        HutView { at, level, manual: true, staffed: true }
    }
}

/// Whether the builder's list shows this order (`WorkOrderModuleWindow.java:117-135`).
///
/// `shouldShowIn`, then the level gate, then the claim: **in automatic mode the list is
/// exactly the orders this hut already holds**, because the server assigns those; manual
/// mode also offers the unclaimed ones. Java's `isUnclaimed` tests `BlockPos.ZERO`
/// (`:119`), the origin [`View::is_claimed`] reads.
pub fn listed_in_hut(view: &View, hut: &HutView) -> bool {
    if !view.shows_in(crate::building::Kind::Builder) {
        return false;
    }
    if !view.can_build_ignoring_distance(hut.at, hut.level) {
        return false;
    }
    if hut.manual {
        view.claimed_by == ORIGIN || view.claimed_by == hut.at
    } else {
        view.claimed_by == hut.at
    }
}

/// Whether the town hall's list shows this order (`WindowInfoPage.java:174`):
/// **`shouldShowIn` and nothing else** — no level gate, no claim, no mode. The page lists
/// an order no builder can reach at all, because it is where a player moves one up and
/// down (`:191-222`). A miner order is still absent: its own `shouldShowIn` is `false`.
pub fn listed_in_town_hall(view: &View) -> bool {
    view.shows_in(crate::building::Kind::TownHall)
}

/// Sort the hut's list: group first, then [`compare`] (`:142-147`).
pub fn sort_for_hut(views: &mut [View], current: Option<i32>, hut_at: [i32; 3]) {
    views.sort_by(|left, right| {
        group(left, current, hut_at)
            .ordinal()
            .cmp(&group(right, current, hut_at).ordinal())
            .then_with(|| compare(left, right))
    });
}

/// Sort the town hall's list: [`compare`] alone (`WindowInfoPage.java:181-184`).
pub fn sort_for_colony(views: &mut [View]) {
    views.sort_by(compare);
}

/// Why one row's assign button is turned off, with the message Java shows
/// (`WorkOrderModuleWindow.java:203-215`).
///
/// **The last failing test wins.** Java overwrites `disabledMessage` in three
/// independent `if`s, so an order that is unstaffed *and* claimed *and* out of range
/// prints the third; the order of these variants is *not* a priority, it is the order
/// [`row`] re-runs the tests in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three messages a row can show
pub enum RowRefusal {
    /// `MESSAGE_WARNING_NO_WORKER_ASSIGNED` (`:203`).
    NoWorker,
    /// `MESSAGE_WARNING_ALREADY_CLAIMED` (`:208`).
    AlreadyClaimed,
    /// `MESSAGE_WARNING_CANNOTBUILD` (`:213`).
    CannotBuild,
}

impl RowRefusal {
    /// The lang key of the tooltip (`TranslationConstants.java:832-838`).
    pub fn key(self) -> &'static str {
        match self {
            RowRefusal::NoWorker => labels::NO_WORKER_KEY,
            RowRefusal::AlreadyClaimed => labels::ALREADY_CLAIMED_KEY,
            RowRefusal::CannotBuild => labels::CANNOT_BUILD_KEY,
        }
    }

    /// A stable name, for a log line or a test.
    pub fn name(self) -> &'static str {
        match self {
            RowRefusal::NoWorker => "row.no_worker",
            RowRefusal::AlreadyClaimed => "row.already_claimed",
            RowRefusal::CannotBuild => "row.cannot_build",
        }
    }
}

/// The one button a row may carry (`:217-231`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two labels Java sets on the row's button
pub enum Label {
    /// "Assign" (`:224`), manual mode only.
    Assign,
    /// "Cancel" (`:219`), when this hut holds the order.
    Cancel,
}

impl Label {
    /// The lang key of the word (`:219`, `:224`).
    pub fn key(self) -> &'static str {
        match self {
            Label::Assign => labels::ASSIGN_KEY,
            Label::Cancel => labels::CANCEL_KEY,
        }
    }
}

/// One row of the list, as `updateAvailableWorkOrders` paints it.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// The order the hut works on is outlined green (`:180-184`).
    pub outlined: bool,
    /// The row's name: [`labels::display_name`].
    pub name: Text,
    /// The position column, in blocks.
    pub distance: i64,
    /// The button's text, or `None` where Java sets **no** text and the XML's own label
    /// stays — the automatic row this hut does not hold, which [`listed_in_hut`] never
    /// shows and [`listed_in_town_hall`] has no buttons for.
    pub label: Option<Label>,
    /// The refusal message, computed for every row like Java's `disabledMessage`. **It is
    /// not always applied**: see [`Row::disabled`].
    pub refusal: Option<RowRefusal>,
    /// Whether the button is turned off — `setEnabled(false)`, which Java does **only**
    /// inside the manual `Assign` branch (`:226-230`). A `Cancel` row keeps a working
    /// button even when it has a refusal, because Java sets its text and nothing else
    /// (`:217-220`).
    pub disabled: bool,
}

/// Build one row (`WorkOrderModuleWindow.java:176-232`). `current` is the id the hut is
/// working on — the window's `currentWorkOrderId`, read once per refresh at `:116`.
pub fn row(view: &View, hut: &HutView, current: Option<i32>) -> Row {
    let mut refusal = None;
    let mut button_enabled = true;
    // Three independent `if`s in Java's order: the message is overwritten, so the last
    // test that fails is the one that shows.
    if !hut.staffed {
        refusal = Some(RowRefusal::NoWorker);
        button_enabled = false;
    }
    if view.claimed_by != ORIGIN {
        refusal = Some(RowRefusal::AlreadyClaimed);
        button_enabled = false;
    }
    if !view.can_build_ignoring_distance(hut.at, hut.level) {
        refusal = Some(RowRefusal::CannotBuild);
        button_enabled = false;
    }

    // `if (claimedBy.equals(position)) Cancel else if (manual) Assign`.
    let (label, disabled) = if view.claimed_by == hut.at {
        (Some(Label::Cancel), false)
    } else if hut.manual {
        (Some(Label::Assign), !button_enabled)
    } else {
        (None, false)
    };

    Row {
        // `if (order.getID() == currentWorkOrderId) workOrderBox.setColor(0, 170, 0)`.
        outlined: current == Some(view.id),
        name: labels::display_name(view),
        distance: labels::distance_2d(view.location, hut.at),
        label,
        refusal,
        disabled,
    }
}

/// Which arrow of the town hall's priority column was clicked (`:191-222`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two buttons Java registers on a row
pub enum Step {
    /// `BUTTON_UP`: the order goes above the one before it.
    Up,
    /// `BUTTON_DOWN`: below the one after it.
    Down,
}

/// Why an arrow was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own closed set
pub enum MoveRefusal {
    /// No row of this list has that id.
    NotFound { id: i32 },
    /// The first row cannot go up: Java's `i > 0` guard does nothing at all (`:201`).
    First,
    /// The last row cannot go down. **Java's guard is wrong**: it reads
    /// `i <= workOrders.size()` and the next line is `workOrders.get(i + 1)`, out of
    /// bounds for the last row (`:206-208`). What keeps a player from it is the
    /// **button**, hidden on the last row (`:270-273`) — so the throw is reachable only
    /// through a row drawn before the list grew. The port refuses by name either way.
    Last,
}

impl MoveRefusal {
    /// A stable name, for a log line or a test.
    pub fn name(self) -> &'static str {
        match self {
            MoveRefusal::NotFound { .. } => "move.not_found",
            MoveRefusal::First => "move.first",
            MoveRefusal::Last => "move.last",
        }
    }
}

/// The priority to send after one click of an arrow: Java's `previous.getPriority() + 1`
/// going up and `next.getPriority() - 1` going down (`:201-208`).
///
/// The value is **the neighbour's, not the row's**: the sender re-sorts locally and posts
/// `WorkOrderChangeMessage` with this number, so the order lands on the other side of its
/// neighbour even when the two were tied — which means **a row tied with every other one
/// jumps to the top on a single "up", not one place**: the value written is `5 + 1`, above
/// all the other `5`s.
pub fn reprioritised(views: &[View], id: i32, step: Step) -> Result<i32, MoveRefusal> {
    let index = views.iter().position(|view| view.id == id).ok_or(MoveRefusal::NotFound { id })?;
    match step {
        Step::Up => {
            let previous = index.checked_sub(1).ok_or(MoveRefusal::First)?;
            views.get(previous).map(|view| view.priority + 1).ok_or(MoveRefusal::First)
        }
        Step::Down => {
            let next = views.get(index + 1).ok_or(MoveRefusal::Last)?;
            Ok(next.priority - 1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::ordre::{self, WorkOrder, WorkType};
    use crate::workorders_view::view::KindData;

    const HUT: [i32; 3] = [10, 64, 10];
    const OTHER: [i32; 3] = [20, 64, 10];

    fn view(id: i32, priority: i32, claimed_by: [i32; 3]) -> View {
        let mut view =
            View::empty(id, KindData::Building { custom_name: String::new(), parent: None });
        view.priority = priority;
        view.claimed_by = claimed_by;
        view.location = [30, 64, 30];
        view.target_level = 1;
        view
    }

    fn ids(views: &[View]) -> Vec<i32> {
        views.iter().map(|view| view.id).collect()
    }

    /// Do what the message would do: write the answered priority, then re-sort.
    fn apply(list: &mut [View], id: i32, step: Step) {
        match reprioritised(list, id, step) {
            Ok(priority) => match list.iter_mut().find(|view| view.id == id) {
                Some(view) => view.set_priority(priority),
                None => panic!("{id} was there a moment ago"),
            },
            Err(refusal) => panic!("{}", refusal.name()),
        }
        sort_for_colony(list);
    }

    #[test]
    fn the_order_is_priority_down_then_id_up_and_it_is_the_servers_comparator() {
        let high = view(7, 5, ORIGIN);
        let low = view(9, 1, ORIGIN);
        let earlier = view(3, 1, ORIGIN);
        assert_eq!(compare(&high, &low), Ordering::Less);
        assert_eq!(compare(&low, &high), Ordering::Greater);
        assert_eq!(compare(&low, &earlier), Ordering::Greater, "same priority, higher id later");
        assert_eq!(compare(&low, &low.clone()), Ordering::Equal);

        // The cross-check against `colony::ordre::compare` (IWorkOrder.java:19-24).
        for (left_id, left_prio, right_id, right_prio) in
            [(7, 5, 9, 1), (3, 1, 9, 1), (4, -2, 4, -2), (1, 0, 2, 0)]
        {
            let mut left_order =
                WorkOrder::new(left_id, "minecolonies:builder", ORIGIN, WorkType::Build, 1);
            left_order.priority = left_prio;
            let mut right_order =
                WorkOrder::new(right_id, "minecolonies:builder", ORIGIN, WorkType::Build, 1);
            right_order.priority = right_prio;
            assert_eq!(
                compare(&view(left_id, left_prio, ORIGIN), &view(right_id, right_prio, ORIGIN)),
                ordre::compare(&left_order, &right_order)
            );
        }
    }

    #[test]
    fn the_three_groups_in_javas_order() {
        assert_eq!(group(&view(4, 0, HUT), Some(4), HUT), Group::Current, "the id beats the claim");
        assert_eq!(group(&view(5, 0, HUT), Some(4), HUT), Group::ClaimedHere);
        assert_eq!(group(&view(6, 0, ORIGIN), Some(4), HUT), Group::Available);
        assert_eq!(group(&view(4, 0, HUT), None, HUT), Group::ClaimedHere, "no current order");
        assert_eq!(
            [Group::Current.ordinal(), Group::ClaimedHere.ordinal(), Group::Available.ordinal()],
            [0, 1, 2]
        );
        // The current order comes first even with the lowest priority.
        let mut list =
            vec![view(1, 9, ORIGIN), view(4, -1, HUT), view(5, 8, HUT), view(6, 7, ORIGIN)];
        sort_for_hut(&mut list, Some(4), HUT);
        assert_eq!(ids(&list), [4, 5, 1, 6]);
    }

    #[test]
    fn only_what_this_builder_can_take_is_listed_and_the_mode_decides_the_claim() {
        let automatic = HutView::automatic(HUT, 1);
        let manual = HutView::manual(HUT, 1);
        let free = view(1, 0, ORIGIN);
        let held = view(2, 0, HUT);
        let elsewhere = view(3, 0, OTHER);

        assert!(!listed_in_hut(&free, &automatic), "automatic lists only what it holds");
        assert!(listed_in_hut(&held, &automatic));
        assert!(!listed_in_hut(&elsewhere, &automatic));
        assert!(listed_in_hut(&free, &manual), "manual offers the unclaimed ones");
        assert!(listed_in_hut(&held, &manual));
        assert!(!listed_in_hut(&elsewhere, &manual), "never another hut's");

        // The level gate is the second test.
        let mut too_high = view(4, 0, HUT);
        too_high.target_level = 3;
        assert!(!listed_in_hut(&too_high, &HutView::automatic(HUT, 2)));
        assert!(listed_in_hut(&too_high, &HutView::automatic(HUT, 3)));
        assert!(listed_in_hut(&too_high, &HutView::automatic(HUT, 5)), "the top level");
        // Two different questions: the gate says "may this hut build it", the filter
        // says "is it listed". A hut standing on the order's own position passes the
        // gate at any level (`:310`) and is still not listed, because an automatic hut
        // lists only what it holds.
        let on_site = HutView::automatic([30, 64, 30], 1);
        assert!(too_high.can_build_ignoring_distance(on_site.at, on_site.level));
        assert!(!listed_in_hut(&too_high, &on_site));
        // Unclaimed, a manual hut on that position does list it — and a hut across the
        // colony still cannot, since level 1 is below the order's target of 3.
        let mut free_high = too_high.clone();
        free_high.claimed_by = ORIGIN;
        assert!(listed_in_hut(&free_high, &HutView::manual([30, 64, 30], 1)));
        assert!(!listed_in_hut(&free_high, &HutView::manual(HUT, 1)));
        // A staffless hut still lists: `staffed` is the row's business, not the filter's.
        let staffless = HutView { at: HUT, level: 1, manual: false, staffed: false };
        assert!(listed_in_hut(&held, &staffless));
    }

    #[test]
    fn a_group_two_row_never_appears_in_automatic_mode() {
        let automatic = HutView::automatic(HUT, 1);
        let mut list =
            vec![view(1, 0, ORIGIN), view(2, 4, HUT), view(3, 9, OTHER), view(4, 1, HUT)];
        list.retain(|view| listed_in_hut(view, &automatic));
        assert_eq!(ids(&list), [2, 4], "only the two this hut holds");
        for view in &list {
            assert_ne!(group(view, Some(4), HUT), Group::Available, "group 2 is unreachable");
        }
        // The manual list does reach it.
        let manual = HutView::manual(HUT, 1);
        let mut list = vec![view(1, 0, ORIGIN), view(2, 4, HUT), view(3, 9, OTHER)];
        list.retain(|view| listed_in_hut(view, &manual));
        assert_eq!(
            list.iter().map(|view| group(view, None, HUT)).collect::<Vec<Group>>(),
            [Group::Available, Group::ClaimedHere]
        );
    }

    #[test]
    fn the_town_hall_lists_what_no_hut_can_assign_and_never_a_miner() {
        let mut claimed_elsewhere = view(1, 0, OTHER);
        claimed_elsewhere.target_level = 5;
        assert!(!listed_in_hut(&claimed_elsewhere, &HutView::automatic(HUT, 1)));
        assert!(listed_in_town_hall(&claimed_elsewhere));

        // A miner order: its own `shouldShowIn` is false, so neither list has it.
        let mut miner = view(2, 0, ORIGIN);
        miner.kind = KindData::Miner;
        assert!(!listed_in_town_hall(&miner));
        assert!(!listed_in_hut(&miner, &HutView::manual(HUT, 1)));

        let mut list = vec![view(1, 0, ORIGIN), view(2, 9, OTHER), view(3, 9, HUT)];
        sort_for_colony(&mut list);
        assert_eq!(ids(&list), [2, 3, 1]);
    }

    #[test]
    fn the_three_refusals_and_the_last_one_wins() {
        assert_eq!(
            row(&view(1, 0, HUT), &HutView::automatic(HUT, 1), None).refusal,
            Some(RowRefusal::AlreadyClaimed)
        );
        // An unclaimed order in a hut with no worker: the first message, and only it.
        let staffless = HutView { at: HUT, level: 1, manual: false, staffed: false };
        assert_eq!(row(&view(9, 0, ORIGIN), &staffless, None).refusal, Some(RowRefusal::NoWorker));

        // Unstaffed *and* out of range: Java's third `if` overwrites the first message.
        let mut out_of_range = view(2, 0, HUT);
        out_of_range.target_level = 4;
        assert_eq!(
            row(&out_of_range, &HutView { at: HUT, level: 1, manual: false, staffed: false }, None)
                .refusal,
            Some(RowRefusal::CannotBuild),
            "three ifs, each overwriting the message (:203-215)"
        );
        assert_eq!(RowRefusal::NoWorker.key(), "tile.blockhut.noworkerassigned");
        assert_eq!(RowRefusal::AlreadyClaimed.key(), "tile.blockhut.alreadyclaimed");
        assert_eq!(RowRefusal::CannotBuild.key(), "tile.blockhut.cannotbuild");
        assert_eq!(RowRefusal::NoWorker.name(), "row.no_worker");
    }

    #[test]
    fn the_button_says_cancel_when_this_hut_holds_it_and_assign_only_in_manual_mode() {
        // Automatic and staffless: the label is Cancel, and the refusal does not disable it.
        let staffless_auto = HutView { at: HUT, level: 1, manual: false, staffed: false };
        let cancel = row(&view(1, 0, HUT), &staffless_auto, None);
        assert_eq!(cancel.label, Some(Label::Cancel));
        assert_eq!(
            cancel.refusal,
            Some(RowRefusal::AlreadyClaimed),
            "the claim is the second test and overwrites the first message"
        );
        assert!(!cancel.disabled, "the Cancel branch only sets the text (:217-220)");

        // Manual, unclaimed: Assign, enabled because nothing refuses it.
        let assign = row(&view(2, 0, ORIGIN), &HutView::manual(HUT, 1), None);
        assert_eq!(assign.label, Some(Label::Assign));
        assert!(!assign.disabled);
        assert_eq!(assign.refusal, None);

        // Manual, no worker: Assign, disabled, with the message.
        let refused =
            row(&view(2, 0, ORIGIN), &HutView { at: HUT, level: 1, manual: true, staffed: false }, None);
        assert_eq!(refused.label, Some(Label::Assign));
        assert!(refused.disabled, "setEnabled(false) is in the manual branch only (:226-230)");

        // Automatic, not this hut's: no label at all, Java sets no text.
        assert_eq!(row(&view(3, 0, OTHER), &HutView::automatic(HUT, 1), None).label, None);
        assert_eq!(Label::Assign.key(), "com.minecolonies.coremod.gui.builder.select");
        assert_eq!(Label::Cancel.key(), "com.minecolonies.coremod.gui.builder.cancel");
    }

    #[test]
    fn the_current_order_is_outlined_and_a_row_carries_its_distance() {
        let hut = HutView::automatic(HUT, 1);
        let first = row(&view(1, 0, HUT), &hut, Some(1));
        assert_eq!(first.distance, 40, "30,64,30 against 10,64,10: 20 + 20, height ignored");
        assert_eq!(first.name.key_of(), Some(labels::BUILDING_KEY));
        assert!(first.outlined, "the hut's current order is outlined green (:180-184)");
        assert!(!row(&view(2, 0, HUT), &hut, Some(1)).outlined);
        assert!(!row(&view(1, 0, HUT), &hut, None).outlined, "no current order");
    }

    #[test]
    fn moving_up_takes_the_priority_above_the_previous_row() {
        // Distinct priorities: one click moves a row above its neighbour, and only there.
        let mut list = vec![view(1, 5, ORIGIN), view(2, 4, ORIGIN), view(3, 3, ORIGIN)];
        sort_for_colony(&mut list);
        assert_eq!(ids(&list), [1, 2, 3]);
        assert_eq!(reprioritised(&list, 3, Step::Up), Ok(5), "previous.priority + 1 (:203)");
        apply(&mut list, 3, Step::Up);
        assert_eq!(ids(&list), [1, 3, 2], "5 ties with row 1, and the lower id comes first");
        // Down writes next.priority - 1 (`:208`) and puts it back where it was.
        assert_eq!(reprioritised(&list, 3, Step::Down), Ok(3));
        apply(&mut list, 3, Step::Down);
        assert_eq!(ids(&list), [1, 2, 3]);

        // **With every priority equal, "up" is not one place.** The value written is the
        // neighbour's + 1, and the neighbour is tied, so the row jumps above every row it
        // was tied with — Java's arithmetic, not a rounding of it.
        let mut tied = vec![view(1, 5, ORIGIN), view(2, 5, ORIGIN), view(3, 5, ORIGIN)];
        sort_for_colony(&mut tied);
        assert_eq!(ids(&tied), [1, 2, 3]);
        assert_eq!(reprioritised(&tied, 3, Step::Up), Ok(6));
        apply(&mut tied, 3, Step::Up);
        assert_eq!(ids(&tied), [3, 1, 2]);
    }

    #[test]
    fn moving_off_the_ends_is_refused_where_java_does_nothing_or_throws() {
        let list = vec![view(1, 0, ORIGIN), view(2, 0, ORIGIN), view(3, 0, ORIGIN)];
        assert_eq!(reprioritised(&list, 1, Step::Up), Err(MoveRefusal::First));
        assert_eq!(
            reprioritised(&list, 3, Step::Down),
            Err(MoveRefusal::Last),
            "WindowInfoPage.java:206-208 would throw IndexOutOfBoundsException, were the button not hidden on the last row (:270-273)"
        );
        assert_eq!(reprioritised(&list, 3, Step::Up), Ok(1));
        assert_eq!(reprioritised(&list, 1, Step::Down), Ok(-1));
        assert_eq!(MoveRefusal::First.name(), "move.first");
        assert_eq!(MoveRefusal::Last.name(), "move.last");
    }

    #[test]
    fn an_order_nobody_knows_is_refused_in_either_direction() {
        let list = vec![view(1, 0, ORIGIN)];
        assert_eq!(reprioritised(&list, 9, Step::Up), Err(MoveRefusal::NotFound { id: 9 }));
        assert_eq!(reprioritised(&list, 9, Step::Down), Err(MoveRefusal::NotFound { id: 9 }));
        assert_eq!(reprioritised(&[], 1, Step::Up), Err(MoveRefusal::NotFound { id: 1 }));
        assert_eq!(MoveRefusal::NotFound { id: 9 }.name(), "move.not_found");
    }
}
