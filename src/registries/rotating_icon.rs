//! The icon that turns: what it shows, when it turns, and the two exceptions Java
//! raises instead of refusing.
//!
//! Java reference: `core/client/gui/blockui/RotatingItemIcon.java` (113 lines —
//! the four fields `:22-37`, the constructor `:42-45`, `setItems` `:51-60`,
//! `setDuration` `:68-77`, `drawSelf` `:80-93`, `resetState` `:98-103`,
//! `updateItem` `:108-112`) and the two windows that build one, both in
//! `WindowResearchTree.java` (`:869` and `:911`).
//!
//! **What it is for.** A research requirement often names several acceptable
//! buildings or several acceptable items; the tree shows one 4×4 slot per
//! requirement and cycles through the alternatives, so a 3-building requirement
//! is one icon that turns instead of three that crowd the row. The building
//! variant takes one icon per requirement over `requirement.getBuildings()`
//! (`:869-874`), the item variant one icon per cost over `cost.getItems()`, each
//! stack carrying `cost.getCount()` (`:919-921`).
//!
//! **Three things the code does that its javadoc does not say.**
//!
//! 1. **The period is milliseconds, and the setter's javadoc says ticks.**
//!    `duration` starts at `2000` (`:27`, the field's own comment says
//!    milliseconds) and `drawSelf` compares it against `System.currentTimeMillis()`
//!    (`:82-83`). `setDuration`'s javadoc announces "ticks … defaults to 40 (2
//!    seconds), minimum of 1 tick" (`:62-64`) — a caller following it passes `40`
//!    and gets a 40 ms flicker. [`DEFAULT_DURATION`] is milliseconds and every
//!    constant here says so.
//! 2. **A slow frame loses time.** `lastUpdateMillis = currentMillis` (`:85`), not
//!    `+= duration`: a frame that arrives 5 000 ms after the last turn advances
//!    **one** item and restarts the clock, so a lagging GUI shows fewer items per
//!    minute than a smooth one. Reproduced here, because "fixing" it would show a
//!    different item than Java at the same instant.
//! 3. **Two of the three ways to build one throw.** `setItems` refuses an empty
//!    list (`:53-56`) and `setDuration` refuses `0` (`:70-73`), both with
//!    `IllegalArgumentException`; and an icon that is **never** given items
//!    crashes on its first turn, because `itemIndex %= items.size()` divides by
//!    zero (`:87`) before `updateItem` can index anything. The tree guards the
//!    item list itself (`:914-917`, an empty `getItems()` is logged and skipped)
//!    but nothing guards the building list (`:869-874`).
//!
//! **No clock in this file.** `System.currentTimeMillis()` is the caller's; every
//! method takes the millisecond it is asked at, so a test can turn an icon
//! without waiting and a GUI cannot depend on how long a frame took.

use crate::inventory::Stack;

/// The period between two items, in milliseconds: the `duration` field's
/// initialiser (`RotatingItemIcon.java:27`).
pub const DEFAULT_DURATION: u64 = 2000;

/// The smallest period a caller may set: `setDuration` refuses `0` and anything
/// below it (`:70-73`), and its javadoc calls it "1 tick" (`:64`) — one
/// millisecond here, because the comparison is in milliseconds.
pub const MIN_DURATION: u64 = 1;

/// The slot size the research tree gives one icon, in GUI pixels
/// (`WindowResearchTree.java:872` and `:913`, `DEFAULT_COST_SIZE`).
pub const SLOT_PIXELS: u32 = 4;

/// What `setItems` and `setDuration` refuse, and what a caller may do about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two `IllegalArgumentException` of the Java class
pub enum Refusal {
    /// `setItems(&[])` — "Items list must contain at least one item."
    /// (`RotatingItemIcon.java:53-56`). The icon keeps the items it had.
    EmptyItems,
    /// `setDuration(0)` — "Duration cannot be zero or negative."
    /// (`:70-73`). The icon keeps the period it had.
    ZeroDuration,
}

impl Refusal {
    /// A stable key, in the port's `module.refusal.name` shape.
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::EmptyItems => "registries.refusal.empty_items",
            Refusal::ZeroDuration => "registries.refusal.zero_duration",
        }
    }

    /// The message a log line would carry.
    pub fn reason(&self) -> String {
        match self {
            Refusal::EmptyItems => "a rotating icon needs at least one item".to_owned(),
            Refusal::ZeroDuration => "a rotating icon needs a period of at least 1 ms".to_owned(),
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.reason())
    }
}

impl std::error::Error for Refusal {}

/// `RotatingItemIcon` as a value: the list, the period, the index, and the
/// millisecond of the last turn.
///
/// **An icon with no items is legal until it is asked what it shows.** Java's
/// constructor (`:42-45`) takes no argument and does not call `resetState`, so a
/// fresh icon has an empty list and index `0`; only a turn or a `setItems` looks
/// at the list. [`Icon::new`] keeps that, [`Icon::shown`] answers `None`, and
/// [`Icon::tick`] does nothing — where Java would throw.
#[derive(Clone, Debug, PartialEq)]
pub struct Icon {
    /// `items`: the alternatives, in the order the requirement lists them.
    slots: Vec<Stack>,
    /// `duration`: the period, in milliseconds.
    duration: u64,
    /// `itemIndex`: which of `slots` is on screen.
    index: usize,
    /// `lastUpdateMillis`: when the last turn happened.
    last: u64,
}

impl Icon {
    /// `new RotatingItemIcon()` (`:42-45`): no items, the default period, index
    /// `0`, and the clock started now.
    pub const fn new(now: u64) -> Icon {
        Icon {
            slots: Vec::new(),
            duration: DEFAULT_DURATION,
            index: 0,
            last: now,
        }
    }

    /// `setItems` (`:51-60`): the alternatives, then back to the first one.
    ///
    /// An empty list is refused **before** anything is assigned, as Java's throw
    /// is (`:53-56`): the icon keeps the items it was showing.
    pub fn set_items(&mut self, slots: Vec<Stack>, now: u64) -> Result<(), Refusal> {
        if slots.is_empty() {
            return Err(Refusal::EmptyItems);
        }
        self.slots = slots;
        self.reset(now);
        Ok(())
    }

    /// `setDuration` (`:68-77`): the period in **milliseconds**, then back to the
    /// first item — Java resets on a period change too (`:76`).
    pub fn set_duration(&mut self, duration: u64, now: u64) -> Result<(), Refusal> {
        if duration < MIN_DURATION {
            return Err(Refusal::ZeroDuration);
        }
        self.duration = duration;
        self.reset(now);
        Ok(())
    }

    /// `resetState` (`:98-103`): index `0`, clock now, and `updateItem` re-applied.
    fn reset(&mut self, now: u64) {
        self.index = 0;
        self.last = now;
    }

    /// The period in milliseconds.
    pub fn duration(&self) -> u64 {
        self.duration
    }

    /// The index `itemIndex` holds, always below [`Icon::len`] once items are set.
    pub fn index(&self) -> usize {
        self.index
    }

    /// How many alternatives there are.
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    /// Whether no alternative has been given yet.
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    /// The alternatives, in the order they were set.
    pub fn slots(&self) -> &[Stack] {
        &self.slots
    }

    /// `updateItem`'s outcome (`:108-112`): what the slot currently shows.
    ///
    /// `None` only before any item was set — Java's `items.get(itemIndex)` would
    /// throw there, and the GUI must draw nothing instead.
    pub fn shown(&self) -> Option<&Stack> {
        self.slots.get(self.index)
    }

    /// `drawSelf`'s rotation (`:80-93`), without the draw.
    ///
    /// Answers the new index when this call turned the icon, `None` when it did
    /// not — either because the period has not elapsed or because no item has
    /// been given yet. **Both `None` cases are one answer on purpose**: a GUI
    /// draws the slot the same way in both, and telling them apart would be a
    /// distinction only a test wants.
    ///
    /// **A clock that went backwards does not turn the icon.** Java compares
    /// `currentMillis - lastUpdateMillis >= duration`, which is negative then, so
    /// a system clock correction skips one period instead of spinning.
    pub fn tick(&mut self, now: u64) -> Option<usize> {
        if self.slots.is_empty() {
            return None;
        }
        if now.saturating_sub(self.last) < self.duration {
            return None;
        }
        // `:85-87`: the clock restarts at *this* frame, and the index advances by
        // one item, wrapping — never by the number of periods missed.
        self.last = now;
        self.index = (self.index + 1) % self.slots.len();
        Some(self.index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::ItemName;

    fn stack(item: &str, count: u32) -> Stack {
        Stack::new(ItemName::new(item).expect("a namespaced item id"), count)
            .expect("a positive count")
    }

    /// The three building alternatives of one research requirement: oak at
    /// level 1, brick at 2, stone at 3 — `new ItemStack(block, level)`
    /// (`WindowResearchTree.java:869-874`).
    fn three_buildings() -> Vec<Stack> {
        vec![
            stack("minecraft:oak_planks", 1),
            stack("minecraft:bricks", 2),
            stack("minecraft:stone_bricks", 3),
        ]
    }

    #[test]
    fn a_fresh_icon_shows_nothing_and_has_the_two_second_period() {
        let icon = Icon::new(0);
        assert_eq!(icon.duration(), DEFAULT_DURATION);
        assert_eq!(icon.duration(), 2000);
        assert_eq!(icon.index(), 0);
        assert!(icon.is_empty());
        assert_eq!(icon.shown(), None);
        assert_eq!(SLOT_PIXELS, 4);
    }

    #[test]
    fn set_items_shows_the_first_alternative() {
        let mut icon = Icon::new(0);
        icon.set_items(three_buildings(), 0).expect("three items");
        assert_eq!(icon.len(), 3);
        assert_eq!(icon.shown().map(Stack::count), Some(1));
        assert_eq!(
            icon.shown().map(|s| s.item().as_str().to_owned()),
            Some("minecraft:oak_planks".to_owned())
        );
    }

    #[test]
    fn the_icon_turns_exactly_at_the_period_and_not_one_millisecond_before() {
        let mut icon = Icon::new(0);
        icon.set_items(three_buildings(), 0).expect("three items");
        assert_eq!(icon.tick(1999), None);
        assert_eq!(icon.tick(2000), Some(1));
        assert_eq!(icon.shown().map(Stack::count), Some(2));
    }

    #[test]
    fn three_alternatives_turn_three_times_and_come_back_to_the_first() {
        let mut icon = Icon::new(0);
        icon.set_items(three_buildings(), 0).expect("three items");
        let counts: Vec<Option<u32>> = (1..=3)
            .map(|step| {
                icon.tick(step * DEFAULT_DURATION);
                icon.shown().map(Stack::count)
            })
            .collect();
        assert_eq!(counts, vec![Some(2), Some(3), Some(1)]);
        assert_eq!(icon.index(), 0);
    }

    #[test]
    fn a_slow_frame_advances_one_item_and_restarts_the_clock_the_way_java_does() {
        let mut icon = Icon::new(0);
        icon.set_items(three_buildings(), 0).expect("three items");
        // 5 000 ms late: one turn, not two, and the next one is due at 7 000.
        assert_eq!(icon.tick(5000), Some(1));
        assert_eq!(icon.tick(6999), None);
        assert_eq!(icon.tick(7000), Some(2));
    }

    #[test]
    fn a_clock_that_went_backwards_does_not_turn_the_icon() {
        let mut icon = Icon::new(10_000);
        icon.set_items(three_buildings(), 10_000).expect("three items");
        assert_eq!(icon.tick(1), None);
        assert_eq!(icon.index(), 0);
        // And the period is still measured from the last real turn.
        assert_eq!(icon.tick(12_000), Some(1));
    }

    #[test]
    fn an_empty_list_is_refused_before_anything_is_replaced() {
        let mut icon = Icon::new(0);
        icon.set_items(three_buildings(), 0).expect("three items");
        icon.tick(DEFAULT_DURATION);
        let refused = icon.set_items(Vec::new(), 9999).expect_err("empty is refused");
        assert_eq!(refused, Refusal::EmptyItems);
        assert_eq!(refused.name(), "registries.refusal.empty_items");
        // State untouched: same item, same index, same clock.
        assert_eq!(icon.len(), 3);
        assert_eq!(icon.index(), 1);
        assert_eq!(icon.tick(3999), None);
    }

    #[test]
    fn a_zero_period_is_refused_and_one_millisecond_is_accepted() {
        let mut icon = Icon::new(0);
        icon.set_items(three_buildings(), 0).expect("three items");
        let refused = icon
            .set_duration(0, 500)
            .expect_err("a period of zero would turn every frame");
        assert_eq!(refused, Refusal::ZeroDuration);
        assert_eq!(refused.name(), "registries.refusal.zero_duration");
        assert_eq!(icon.duration(), DEFAULT_DURATION);

        icon.set_duration(1, 500).expect("1 ms is the documented minimum");
        assert_eq!(icon.duration(), 1);
        assert_eq!(icon.tick(501), Some(1));
    }

    #[test]
    fn changing_the_period_sends_the_icon_back_to_the_first_item() {
        let mut icon = Icon::new(0);
        icon.set_items(three_buildings(), 0).expect("three items");
        icon.tick(DEFAULT_DURATION);
        assert_eq!(icon.index(), 1);
        icon.set_duration(500, 9000).expect("500 ms");
        assert_eq!(icon.index(), 0);
        // The clock restarted at 9 000: 9 499 is too early, 9 500 is not.
        assert_eq!(icon.tick(9499), None);
        assert_eq!(icon.tick(9500), Some(1));
    }

    #[test]
    fn an_icon_never_given_items_ticks_instead_of_dividing_by_zero() {
        // Java: `itemIndex %= items.size()` on an empty list — `:87` — throws as
        // soon as the period elapses. The port answers "nothing to draw".
        let mut icon = Icon::new(0);
        assert_eq!(icon.tick(999_999), None);
        assert_eq!(icon.shown(), None);
        assert_eq!(icon.duration(), DEFAULT_DURATION);
    }

    #[test]
    fn a_single_alternative_stays_on_itself_forever() {
        let mut icon = Icon::new(0);
        icon.set_items(vec![stack("minecraft:air", 1)], 0)
            .expect("an unknown building is an AIR stack, `:869-874`");
        for step in 1..=5 {
            assert_eq!(icon.tick(step * DEFAULT_DURATION), Some(0));
        }
        assert_eq!(icon.index(), 0);
        assert_eq!(icon.len(), 1);
    }
}
