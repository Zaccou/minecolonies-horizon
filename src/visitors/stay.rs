//! How long a visit lasts, and what lengthens it.
//!
//! Java reference: `core/entity/ai/visitor/EntityAIVisitor.java:93-107` (the
//! drain), `core/colony/CitizenData.java:1158-1170` (the two moves on a
//! citizen's saturation), `api/util/FoodUtils.java:92-116` (what a mouthful is
//! worth) and `core/entity/visitor/VisitorCitizen.java:453-468` (the one way a
//! player can feed a guest).
//!
//! **There is no stay duration in Java, and the brief's "durée de séjour" is a
//! clock nobody wrote.** A guest leaves when its **saturation** reaches zero
//! (`:97-105`: `if (getSaturation() <= 0) removeCivilian`), and the saturation is
//! the citizen's own, started full at birth (`CitizenData.java:526`,
//! `MAX_SATURATION = 60` at `api/colony/ICitizenData.java:30`). So the visit is a
//! starvation clock and every number below is a division of it.
//!
//! | Number | Value | Java |
//! | --- | ---: | --- |
//! | saturation at birth | 60 | `CitizenData.java:526`, `ICitizenData.java:30` |
//! | taken per check | 0.02 | `EntityAIVisitor.java:95` |
//! | ticks between two checks of one state | 50 | `:77-85` (`TickingTransition(..., 50)`) |
//! | ticks per second | 20 | `Constants.java:21`, reused as `jobs::kinds::TICKS_SECOND` |
//! | full to empty | **3 000 checks**, 150 000 ticks, 7 500 s | `60 / 0.02` |
//!
//! Two hours and five minutes, on paper. **Three multipliers Java applies that a
//! naive reading of `0.02` misses**, and each of them moves that figure:
//!
//! 1. **the config.** `decreaseSaturation` subtracts
//!    `|0.02 × server.foodModifier|` (`CitizenData.java:1168`), so the real drain
//!    per check is `0.02 × foodModifier`. At 2.0 the guest lasts an hour;
//!    at 0.5, twice as long. [`checks_left_with`] takes the factor, and refuses
//!    to answer when it is zero: nothing is subtracted and the guest never leaves.
//! 2. **the colony's activity.** The whole subtraction is under
//!    `if (colony != null && colony.isActive())` (`:1166`): a guest of an
//!    unloaded or inactive colony never starves, and is still there next session.
//!    [`drain`] takes `active`.
//! 3. **the ceiling.** `increaseSaturation` clamps at `MAX_SATURATION` (`:1160`),
//!    so a mouthful offered to a full guest lengthens **nothing**. [`feed`]
//!    returns the clamped value, and [`checks_bought`] answers zero for it.
//!
//! **What a mouthful is worth.** `FoodUtils.getFoodValue` multiplies the item's
//! nutrition by **2** for a MineColonies dish (`IMinecoloniesFoodItem`,
//! `:101-102`) and by the `saturation` research strength otherwise:
//! `nutrition × bonus × (1 + research)`. Bread (5) is 5; a mod dish of 5 is 10;
//! each is more with the research. The guest eats **one item of the player's
//! hand** per right-click and the item leaves the player's inventory
//! (`VisitorCitizen.java:462` → `ItemStackUtils.consumeFood`), whatever the stack
//! size — a stack of sixty-four loaves is sixty-four right-clicks, and 64 × the
//! one-item gain is what a player can buy.
//!
//! **What this file does not do: run the clock.** `crate::entity_ai::visitor`
//! owns the state machine and the one call to `reduce_time`, and it is the only
//! place the drain is wired. A second tick here would be a second truth about the
//! same guest. What is here is the *budget*: how many checks are left, what one
//! dish buys back, and the three conditions under which the answer changes.

use crate::citizens::MAX_SATURATION;
use crate::entity_ai::visitor::SATURATION_PER_CHECK;
use crate::jobs::kinds::TICKS_SECOND;

/// Ticks between two checks of one state: every `TickingTransition` of the
/// visitor machine is built with `50` (`EntityAIVisitor.java:77-85`).
pub const CHECK_TICKS: i32 = 50;
/// Where that number is written.
pub const CHECK_TICKS_SOURCE: &str = "EntityAIVisitor.java:77-85";

/// The factor a MineColonies dish is worth over its nutrition
/// (`FoodUtils.java:101`).
pub const FOOD_DISH_BONUS: f64 = 2.0;
/// Where it is written.
pub const FOOD_DISH_BONUS_SOURCE: &str = "FoodUtils.java:101";

/// `MIN_SATURATION` (`CitizenData.java:93`): the floor `decreaseSaturation`
/// clamps to, so a saturation cannot pass below zero.
pub const MIN_SATURATION: f64 = 0.0;

/// The checks a full guest has before it leaves, at `foodModifier = 1`
/// (`60 / 0.02`). Three thousand, on paper.
pub const CHECKS_AT_FULL: i64 = 3000;

/// How many drain checks a saturation still has, with no config factor: Java's
/// `foodModifier = 1` (`CitizenData.java:1168` reads the server config).
///
/// Every check takes `SATURATION_PER_CHECK`, and the last one that crosses zero
/// ends the visit (`EntityAIVisitor.java:97`), so the count is a ceiling.
pub fn checks_left(saturation: f64) -> i64 {
    checks_left_with(saturation, 1.0).unwrap_or(i64::MAX)
}

/// The same, with the server's `foodModifier` applied.
///
/// `None` when the factor is zero: `decreaseSaturation` would subtract
/// `|0.02 × 0|`, the saturation would never move, and the guest would stay until
/// the world was deleted. Java does not guard this — it is a config a server owner
/// can set — so the port refuses to answer instead of returning an infinity.
pub fn checks_left_with(saturation: f64, food_modifier: f64) -> Option<i64> {
    let per_check = (SATURATION_PER_CHECK * food_modifier).abs();
    if per_check == 0.0 || !per_check.is_finite() {
        return None;
    }
    if !(saturation > MIN_SATURATION) {
        return Some(0);
    }
    Some((saturation / per_check).ceil() as i64)
}

/// Ticks left before the guest leaves: one check every
/// [`CHECK_TICKS`] (`EntityAIVisitor.java:77-85`), and only while the state
/// reaches `reduceTime` — see `entity_ai::visitor`, which owns that wiring.
pub fn ticks_left(saturation: f64) -> i64 {
    checks_left(saturation).saturating_mul(i64::from(CHECK_TICKS))
}

/// Seconds left: [`ticks_left`] over `Constants.TICKS_SECOND`
/// (`api/util/constant/Constants.java:21`).
pub fn seconds_left(saturation: f64) -> i64 {
    ticks_left(saturation) / i64::from(TICKS_SECOND)
}

/// One check of the drain, as `decreaseSaturation(0.02)` applies it
/// (`EntityAIVisitor.java:95` → `CitizenData.java:1164-1170`).
///
/// **Does nothing when the colony is inactive** (`:1166`), which is the reason a
/// guest can survive a whole session with the colony unloaded. The floor is
/// `MIN_SATURATION`, and the factor is Java's config value.
pub fn drain(saturation: f64, food_modifier: f64, active: bool) -> f64 {
    if !active {
        return saturation;
    }
    let taken = (SATURATION_PER_CHECK * food_modifier).abs();
    (saturation - taken).max(MIN_SATURATION)
}

/// What one item of `nutrition` is worth to a citizen (`FoodUtils.java:92-103`):
/// `nutrition × (2 if a MineColonies dish) × (1 + research)`.
///
/// The research strength is the `saturation` effect's
/// (`:114`), 0 when the colony has not researched it.
pub fn food_value(nutrition: f64, dish: bool, research: f64) -> f64 {
    let bonus = if dish { FOOD_DISH_BONUS } else { 1.0 };
    nutrition * bonus * (1.0 + research)
}

/// `increaseSaturation` (`CitizenData.java:1158-1161`): **adds the absolute
/// value and clamps at the ceiling**, so a full guest gains nothing.
pub fn feed(saturation: f64, gain: f64) -> f64 {
    (saturation + gain.abs()).min(MAX_SATURATION)
}

/// How many checks one mouthful buys the guest: the difference in
/// [`checks_left`] before and after, at `foodModifier = 1`.
///
/// Zero for a guest already at the ceiling — the clamp at `:1160` is why offering
/// food to a full guest is a wasted item, and this is the number that says so.
pub fn checks_bought(saturation: f64, gain: f64) -> i64 {
    let before = checks_left(saturation);
    let after = checks_left(feed(saturation, gain));
    (after - before).max(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_guest_has_exactly_three_thousand_checks() {
        // 60 / 0.02, `ICitizenData.java:30` and `EntityAIVisitor.java:95`.
        assert_eq!(checks_left(60.0), CHECKS_AT_FULL);
        assert_eq!(ticks_left(60.0), 150_000);
        assert_eq!(seconds_left(60.0), 7_500);
        assert_eq!(seconds_left(60.0) / 3600, 2, "two hours");
    }

    #[test]
    fn the_last_check_crosses_zero_and_that_is_why_the_count_is_a_ceiling() {
        // 0.05 / 0.02 = 2.5: three checks, the third at -0.01 <= 0 (`:97`).
        assert_eq!(checks_left(0.05), 3);
        assert!(drain(drain(drain(0.05, 1.0, true), 1.0, true), 1.0, true) <= 0.0);
        // An exact multiple does not need one more.
        assert_eq!(checks_left(0.06), 3);
        assert_eq!(checks_left(0.0), 0, "already starving: nothing left");
        assert_eq!(checks_left(-1.0), 0, "never negative, `MIN_SATURATION` is 0");
    }

    #[test]
    fn the_server_config_factor_divides_the_visit() {
        // `CitizenData.java:1168` — `0.02 * foodModifier`.
        assert_eq!(checks_left_with(60.0, 1.0), Some(3000));
        assert_eq!(checks_left_with(60.0, 2.0), Some(1500), "an hour instead of two");
        assert_eq!(checks_left_with(60.0, 0.5), Some(6000), "twice as long");
    }

    #[test]
    fn a_zero_factor_never_ends_the_visit_and_the_port_says_so() {
        // Java does not guard the config: 0.02 * 0 = 0, the saturation never
        // moves, `:97` never fires.
        assert_eq!(checks_left_with(60.0, 0.0), None);
        assert_eq!(checks_left_with(60.0, -1.0), Some(3000), "`Math.abs` on the factor");
        assert_eq!(drain(60.0, 0.0, true), 60.0, "nothing is subtracted");
    }

    #[test]
    fn an_inactive_colony_does_not_feed_its_guests_on_the_clock() {
        // `CitizenData.java:1166`: `colony != null && colony.isActive()`.
        assert_eq!(drain(60.0, 1.0, false), 60.0);
        assert!(
            (drain(60.0, 1.0, true) - 59.98).abs() < 1e-9,
            "one check takes 0.02, and 0.02 is not exact in binary"
        );
        assert_eq!(drain(0.0, 1.0, true), MIN_SATURATION, "the floor, `:93`");
    }

    #[test]
    fn a_minecolonies_dish_is_worth_double_its_nutrition() {
        // `FoodUtils.java:101-102`.
        assert_eq!(food_value(5.0, false, 0.0), 5.0, "bread");
        assert_eq!(food_value(5.0, true, 0.0), 10.0, "a mod dish of the same size");
        assert_eq!(food_value(5.0, false, 0.5), 7.5, "the research adds half");
        assert_eq!(food_value(0.0, true, 3.0), 0.0, "no nutrition, no gain");
    }

    #[test]
    fn food_on_a_full_guest_buys_nothing_because_of_the_ceiling() {
        // `CitizenData.java:1160`: `Math.min(MAX_SATURATION, ...)`.
        assert_eq!(feed(60.0, 10.0), 60.0);
        assert_eq!(checks_bought(60.0, 10.0), 0, "the item is wasted");
        // From 10, a ten-point dish buys a third of the visit back.
        assert_eq!(feed(10.0, 10.0), 20.0);
        assert_eq!(checks_bought(10.0, food_value(5.0, true, 0.0)), 500);
        assert_eq!(checks_bought(0.0, 1.0), 50, "one point is fifty checks");
    }

    #[test]
    fn a_negative_gain_still_feeds_because_java_takes_the_absolute_value() {
        // `CitizenData.java:1160` — `saturation + Math.abs(extraSaturation)`.
        assert_eq!(feed(10.0, -5.0), 15.0);
        assert_eq!(checks_bought(10.0, -5.0), 250);
    }

    #[test]
    fn one_mouthful_is_one_item_however_deep_the_stack() {
        // `VisitorCitizen.java:462`: `consumeFood` eats the stack **in hand** and
        // `finishUsingItem` takes one; the stack size never multiplies the gain.
        let loaf = food_value(5.0, false, 0.0);
        let mut saturation = 0.0;
        for _ in 0..4 {
            saturation = feed(saturation, loaf);
            assert!(saturation <= MAX_SATURATION);
        }
        assert_eq!(saturation, 20.0, "four loaves, four mouthfuls");
        assert_eq!(checks_bought(0.0, loaf), 250, "one loaf is 5 points");
    }
}
