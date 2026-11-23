//! `IStuckHandler` and `IStuckHandlerEntity`: the contract of a body that is
//! going nowhere.
//!
//! Java reference: `api/entity/pathfinding/IStuckHandler.java` (25 lines) and
//! `IStuckHandlerEntity.java` (17). The first declares three members —
//! `checkStuck(navigator)` (`:15`), `resetGlobalStuckTimers()` (`:17`) and
//! `getStuckLevel()` (`:24`) — and the second one default method, `canBeStuck()`
//! (`:13-16`), which answers `true` unless a body overrides it.
//!
//! **The rules are already ported: this file is the contract over them.**
//! [`crate::entity_pathfinding::StuckHandler`] carries `PathingStuckHandler`
//! (712 lines) value for value — the ladder from -5 to 9, the 100-tick delay, the
//! 2400-tick global timeout with 200 ticks per block, the three world-writing
//! rungs handed over as [`Action`] values instead of performed. Nothing here
//! repeats one of those numbers: [`StuckHandler`] is implemented for it with
//! one-line delegations, so a mod that codes against the trait gets those rules
//! and not a second copy of them.
//!
//! # The level is `-5..=9`, and Java's own Javadoc says `0-9`
//!
//! `getStuckLevel` is documented as "the stuck level (0-9) indicating how long
//! the entity is stuck" (`IStuckHandler.java:20-23`). The field it returns starts
//! at **`STARTING_LEVEL = -5`** (`PathingStuckHandler.java:71`), and the
//! negative rungs are a real phase: while `stuckLevel < 0` the handler only skips
//! one path node per action and climbs by one (`:337-353`). A caller that wrote
//! `level == 0` as "not stuck" would read a fresh handler as stuck.
//!
//! The only threshold the core actually tests is `>= 3`:
//! `isStuck()` is `stuckHandler.getStuckLevel() >= 3`
//! (`MinecoloniesAdvancedPathNavigate.java:1296-1297`), which is
//! [`crate::navigation::is_stuck`]. That is [`StuckHandler::is_stuck`], and the
//! ladder's end is [`LAST_RESORT_LEVEL`] (`:421-425`), where the handler hands
//! over [`Action::Complete`] and resets itself.
//!
//! # When the handler abandons — the duration, exactly
//!
//! Two rungs, and both are `PathingStuckHandler`'s:
//!
//! 1. **By time.** While the goal does not change, `globalTimeout += 10` per
//!    check (`:175-181`); past `MIN_TP_DELAY = 2400` ticks **and** past
//!    `timePerBlockDistance = 200` ticks per Manhattan block
//!    (`:183-191`) it is the last resort. A goal ten blocks away is therefore
//!    abandoned at the first check strictly after 2410 ticks, a goal thirty blocks
//!    away at the first after 6010 — and the rule is `>`, not `>=`, so 2400
//!    itself is still "not yet".
//! 2. **By escalation.** Nine rungs of the ladder, ending at
//!    [`LAST_RESORT_LEVEL`] (`:421-425`).
//!
//! [`crate::entity_pathfinding::StuckHandler`] tests both, with those numbers;
//! this file tests only what the *contract* promises about them — that the reset
//! forgets the level and the timeout, that the threshold is 3, and that a body
//! which vetoes is never touched.

use crate::entity_pathfinding::StuckHandler as Ported;
use crate::entity_pathfinding::{Action, Tick};

/// The level a fresh handler reports — `STARTING_LEVEL = -5`
/// (`PathingStuckHandler.java:71`).
///
/// The value lives in `entity_pathfinding::stuck` too, but that module is not
/// re-exported by `entity_pathfinding`'s prelude, and the level range is part of
/// this contract: a caller of [`StuckHandler::stuck_level`] has to be able to
/// name the bottom of it. `MANQUANT.md` §3 asks for the re-export so the two can
/// never drift.
pub const STARTING_LEVEL: i32 = -5;

/// The level the ladder ends at — `lastStuckLevel == 9` hands over the last
/// resort (`PathingStuckHandler.java:421-425`).
pub const LAST_RESORT_LEVEL: i32 = 9;

/// Resets every timer, as `resetGlobalStuckTimers()` promises (`:17`).
///
/// **Reached through the one branch that means the same thing.** Java makes this
/// method public field-writes (`PathingStuckHandler.java:264-269`); the ported
/// handler keeps `reset_global` private (`entity_pathfinding/stuck.rs:539`), but
/// the first thing `checkStuck` does with no path result is call exactly it
/// (`:162-166` → `stuck.rs:334-348`). So the tick below *is* the reset, and
/// `entity_pathfinding::StuckHandler`'s own tests and the ones here drive both.
/// `MANQUANT.md` §3 asks for the one-line public accessor that would remove the
/// indirection.
fn nothing_to_judge() -> Tick {
    Tick {
        has_result: false,
        can_be_stuck: true,
        position: [0, 0, 0],
        destination: None,
        path: None,
        away_roll: 1.0,
        level_roll: 1,
        away_range: 1,
        ladder_coin: false,
    }
}

/// A stuck handler, as the API declares it — `IStuckHandler`
/// (`IStuckHandler.java:8-25`).
///
/// The generic parameter of the Java interface (`<NAV extends PathNavigation &
/// IMinecoloniesNavigator>`, `:8`) is the navigator it judges; here the navigator
/// is not passed to the handler at all: `checkStuck(navigator)` reads five things
/// from it, and those five are the fields of [`Tick`]. A caller fills a tick, the
/// handler judges it — which is what lets every rung be tested with no game.
pub trait StuckHandler {
    /// One look, every ten ticks — `checkStuck` (`:15`), called from
    /// `MinecoloniesAdvancedPathNavigate.tick` (`:392-394`).
    fn check_stuck(&mut self, tick: &Tick) -> Action;

    /// Forget the level, the timeout and the previous goal — `resetGlobalStuckTimers`
    /// (`:17`), which `stop()` calls (`MinecoloniesAdvancedPathNavigate.java:1149`).
    fn reset_global_stuck_timers(&mut self);

    /// The rung of the ladder, `-5..=9` — `getStuckLevel` (`:24`). See the module
    /// doc for why the Javadoc's `0-9` is wrong.
    fn stuck_level(&self) -> i32;

    /// Whether the navigator calls this body stuck — `isStuck()`
    /// (`MinecoloniesAdvancedPathNavigate.java:1296-1297`): level `>= 3`.
    fn is_stuck(&self) -> bool {
        crate::navigation::is_stuck(self.stuck_level())
    }
}

impl StuckHandler for Ported {
    fn check_stuck(&mut self, tick: &Tick) -> Action {
        self.tick(tick)
    }

    fn reset_global_stuck_timers(&mut self) {
        self.tick(&nothing_to_judge());
    }

    fn stuck_level(&self) -> i32 {
        self.level()
    }
}

/// A body the handler is allowed to judge — `IStuckHandlerEntity`
/// (`IStuckHandlerEntity.java:6-17`).
///
/// The default is the whole interface: `canBeStuck()` answers `true`
/// (`:13-16`), and a body overrides it to be left alone. Java asks it *before*
/// anything else, right after "is there a path result at all":
///
/// ```java
/// if (navigator.getOurEntity() instanceof IStuckHandlerEntity && !((IStuckHandlerEntity) navigator.getOurEntity()).canBeStuck())
/// {
///     resetGlobalStuckTimers();
///     return;
/// }
/// ```
///
/// (`PathingStuckHandler.java:168-172`). [`crate::entity_pathfinding::StuckHandler`]
/// reads the answer from [`Tick::can_be_stuck`], and [`may_be_stuck`] is the one
/// bridge from this trait to that field — a caller writes
/// `can_be_stuck: may_be_stuck(entity)` and the veto travels unchanged.
pub trait StuckHandlerEntity {
    /// May the handler act on this body? — `canBeStuck()` (`:13-16`), `true`
    /// unless overridden.
    fn can_be_stuck(&self) -> bool {
        true
    }
}

/// The answer [`Tick::can_be_stuck`] wants, asked of the entity
/// (`PathingStuckHandler.java:168-172`).
pub fn may_be_stuck(entity: &impl StuckHandlerEntity) -> bool {
    entity.can_be_stuck()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity_pathfinding::StuckHandler as Port;
    use crate::pathfinding::at;

    /// A look at a body that has no path and a goal fifty blocks away: every
    /// check reaches the ladder instead of the "no result" shortcut.
    fn stuck_look() -> Tick {
        Tick {
            has_result: true,
            can_be_stuck: true,
            position: at(0, 0, 0),
            destination: Some(at(50, 0, 0)),
            path: None,
            away_roll: 0.9,
            level_roll: 1,
            away_range: 25,
            ladder_coin: false,
        }
    }

    /// Drive a handler until it reports a level at or above `aim`, with a bound
    /// so a broken ladder fails the test instead of hanging it.
    fn climb_to<H: StuckHandler>(handler: &mut H, look: &Tick, aim: i32) -> i32 {
        for _ in 0..400 {
            handler.check_stuck(look);
            if handler.stuck_level() >= aim {
                return handler.stuck_level();
            }
        }
        handler.stuck_level()
    }

    #[test]
    fn a_fresh_handler_reports_minus_five_and_is_not_stuck() {
        let handler = Port::new();
        assert_eq!(
            handler.stuck_level(),
            STARTING_LEVEL,
            "the field's initial value, not the Javadoc's 0 (:71)"
        );
        assert_eq!(handler.stuck_level(), -5);
        assert!(!handler.is_stuck(), "-5 is not >= 3 (:1296)");
    }

    #[test]
    fn the_level_documented_as_zero_to_nine_really_runs_from_minus_five() {
        // The Javadoc says 0-9 (`IStuckHandler.java:20-23`); the source says
        // otherwise, and a caller must not read 0 as "not stuck yet".
        assert_eq!(STARTING_LEVEL, -5, "PathingStuckHandler.java:71");
        assert_eq!(LAST_RESORT_LEVEL, 9, ":421-425");
        let mut handler = Port::new();
        let look = stuck_look();
        handler.check_stuck(&look);
        assert!(
            handler.stuck_level() < 0,
            "the first rung is still negative (:337-353)"
        );
        assert!(!handler.is_stuck(), "and it does not count as stuck");
    }

    #[test]
    fn the_navigators_stuck_threshold_is_three_not_one() {
        // `isStuck()` is `getStuckLevel() >= 3` (`MinecoloniesAdvancedPathNavigate.java:1296`).
        // The reading is `crate::navigation::is_stuck`, kept in one place.
        assert!(!crate::navigation::is_stuck(-5));
        assert!(!crate::navigation::is_stuck(2));
        assert!(crate::navigation::is_stuck(3), "exactly three");
        assert!(crate::navigation::is_stuck(LAST_RESORT_LEVEL));
    }

    #[test]
    fn the_ladder_reaches_the_navigators_threshold_and_flips_is_stuck() {
        let mut handler = Port::new();
        let look = stuck_look();
        let mut before = handler.stuck_level();
        let mut flipped = None;
        for _ in 0..400 {
            handler.check_stuck(&look);
            let level = handler.stuck_level();
            if !crate::navigation::is_stuck(before) && crate::navigation::is_stuck(level) {
                flipped = Some(level);
                break;
            }
            before = level;
        }
        assert_eq!(
            flipped,
            Some(3),
            "the first level that counts as stuck is 3, never 2 or 4"
        );
    }

    #[test]
    fn the_reset_forgets_the_level_and_the_timeout() {
        let mut handler = Port::new();
        let look = stuck_look();
        // Two checks of the same goal to start the timeout, then a climbed level.
        climb_to(&mut handler, &look, 3);
        assert!(handler.global_timeout() > 0, "the timeout is running");
        assert!(handler.is_stuck(), "and the body counts as stuck");

        handler.reset_global_stuck_timers();

        assert_eq!(
            handler.global_timeout(),
            0,
            "globalTimeout = 0 (PathingStuckHandler.java:266)"
        );
        assert_eq!(
            handler.stuck_level(),
            STARTING_LEVEL,
            "stuckLevel = STARTING_LEVEL (:269, via :444-451)"
        );
        assert!(!handler.is_stuck(), "so the body is not stuck any more");
    }

    #[test]
    fn a_reset_with_nothing_to_judge_is_the_same_reset() {
        // The equivalence `nothing_to_judge` relies on: `checkStuck` with no
        // path result *is* the reset (`:162-166`).
        let mut by_trait = Port::new();
        let mut by_check = Port::new();
        let look = stuck_look();
        climb_to(&mut by_trait, &look, 3);
        climb_to(&mut by_check, &look, 3);

        by_trait.reset_global_stuck_timers();
        by_check.check_stuck(&nothing_to_judge());

        assert_eq!(by_trait.stuck_level(), by_check.stuck_level());
        assert_eq!(by_trait.global_timeout(), by_check.global_timeout());
    }

    #[test]
    fn an_entity_that_vetoes_is_left_alone_even_by_an_armed_handler() {
        // A handler that may break, ladder, bridge, teleport and hurt — nothing
        // happens, because `canBeStuck()` is asked first (`:168-172`).
        let mut handler = Port::for_a_navigator().allowing(true, true, true);
        let mut look = stuck_look();
        look.can_be_stuck = may_be_stuck(&Vetoing);
        for _ in 0..400 {
            assert_eq!(handler.check_stuck(&look), Action::None);
        }
        assert_eq!(
            handler.stuck_level(),
            STARTING_LEVEL,
            "and the timers are reset on every check"
        );
        assert_eq!(handler.global_timeout(), 0);
    }

    #[test]
    fn the_same_armed_handler_acts_once_the_entity_allows_it() {
        // The other side of the veto: the only difference is `can_be_stuck`, so
        // the gate — not the switches — decided the test above.
        let mut handler = Port::for_a_navigator().allowing(true, true, true);
        let mut look = stuck_look();
        look.can_be_stuck = may_be_stuck(&Allowing);
        let mut acted = false;
        for _ in 0..400 {
            if handler.check_stuck(&look) != Action::None {
                acted = true;
                break;
            }
        }
        assert!(acted, "an allowed body gets unstuck actions");
    }

    #[test]
    fn the_default_answer_of_a_body_is_that_it_may_be_stuck() {
        // `canBeStuck()` has a default body that returns true
        // (`IStuckHandlerEntity.java:13-16`), and a struct that writes nothing
        // must inherit it.
        assert!(Allowing.can_be_stuck(), "the default");
        assert!(may_be_stuck(&Allowing));
        assert!(!may_be_stuck(&Vetoing), "a body may say no");
    }

    /// A body that says nothing: it inherits the default, `true`.
    struct Allowing;

    impl StuckHandlerEntity for Allowing {}

    /// A body that vetoes every unstuck action — `setCanBeStuck(false)`
    /// (`api/entity/other/AbstractFastMinecoloniesEntity.java:91-96`).
    struct Vetoing;

    impl StuckHandlerEntity for Vetoing {
        fn can_be_stuck(&self) -> bool {
            false
        }
    }
}
