//! `Constants` and `ColonyConstants`, the half that answers "how long".
//!
//! Java reference: `api/util/constant/Constants.java:21-35` (the tick constants),
//! `:168` (a glow duration), `api/util/constant/ColonyConstants.java:41-96` (the
//! colony's six update periods, the chunk-unload delay and the hour of
//! milliseconds), plus the two places that *use* them and give them meaning:
//! `core/colony/managers/ColonyPackageManager.java:145-155` (the away counter) and
//! `core/colony/Colony.java:500-506` (the offline gate).
//!
//! # Why arithmetic deserves a file
//!
//! Every one of these numbers is `20 * 60 * n` in Java, and Java evaluates that in
//! `int`. `TICKS_HOUR` is 72 000 and fits; a span of hours does not always — 600
//! hours is 43.2 million and still fits, 30 000 hours is 2.16 billion and wraps to
//! a **negative** duration with no warning. A wasm mod that hands a negative
//! duration to the engine gets a citizen that never wakes up, so the three
//! conversions below are `Result` and name [`TimeRefusal::Overflow`] instead.
//!
//! # The one rule that is not a multiplication
//!
//! `AwayTime` is the "how long has nobody visited this colony" counter of
//! `ColonyPackageManager.updateAwayTime` (`:143-158`). It is a state machine with
//! three quirks worth writing down:
//!
//! - the hour is checked **before** the increment, so the first hour closes on the
//!   **721st** call and not the 720th: the test reads the counter as it was one
//!   tick ago (`:149-153`, and `UPDATE_STATE_INTERVAL` is 100, a divisor of
//!   72 000, so the counter lands on exactly 72 000 and never overshoots);
//! - the reset and the increment happen in the same call, so a fresh hour starts
//!   at 100, not at 0;
//! - an important player coming back zeroes **both** numbers, and only reports a
//!   change when the hour count was non-zero (`:154-159`).

// --------------------------------------------------------------- constants --

/// Ticks in one second, `Constants.TICKS_SECOND` (`Constants.java:21`). Vanilla's
/// tick rate; every other duration in the mod is this number multiplied.
pub const TICKS_SECOND: i32 = 20;

/// Seconds in a minute, `Constants.SECONDS_A_MINUTE` (`Constants.java:22`).
pub const SECONDS_A_MINUTE: i32 = 60;

/// Ticks in one hour, `Constants.TICKS_HOUR` (`Constants.java:33`):
/// `TICKS_SECOND * SECONDS_A_MINUTE * 60` — 72 000.
pub const TICKS_HOUR: i32 = TICKS_SECOND * SECONDS_A_MINUTE * 60;

/// Ticks in forty minutes, `Constants.TICKS_FOURTY_MIN` (`Constants.java:34`,
/// spelled with Java's own typo). The grace period before a colony's chunks start
/// unloading on their own.
pub const TICKS_FORTY_MIN: i32 = TICKS_SECOND * SECONDS_A_MINUTE * 40;

/// Ticks in five minutes, `Constants.TICKS_FIVE_MIN` (`Constants.java:35`).
pub const TICKS_FIVE_MIN: i32 = TICKS_SECOND * SECONDS_A_MINUTE * 5;

/// `Constants.GLOW_EFFECT_DURATION` (`Constants.java:168`): thirty seconds of
/// glowing, the highlight a scroll paints on a citizen.
pub const GLOW_EFFECT_DURATION: i32 = 20 * 30;

/// `ColonyConstants.ONE_HOUR_IN_MILLIS` (`ColonyConstants.java:95`). The gate
/// `Colony.java:503` compares a wall-clock difference against, so it is
/// milliseconds and not ticks: it measures real time, not game time.
pub const ONE_HOUR_MILLIS: i64 = 3_600_000;

/// `ColonyConstants.CHUNK_UNLOAD_DELAY` (`ColonyConstants.java:96`):
/// `20 * 60 * 10` — ten minutes of ticks.
pub const CHUNK_UNLOAD_DELAY: i32 = 20 * 60 * 10;

/// How often a colony recomputes its own state,
/// `ColonyConstants.UPDATE_STATE_INTERVAL` (`ColonyConstants.java:56`).
pub const COLONY_STATE_INTERVAL: i32 = 100;

/// How often the request system ticks,
/// `ColonyConstants.UPDATE_RS_INTERVAL` (`ColonyConstants.java:60`). **Eleven**,
/// a prime: the request system deliberately does not line up with anything else.
pub const COLONY_RS_INTERVAL: i32 = 11;

/// How often a waypoint is revalidated,
/// `ColonyConstants.CHECK_WAYPOINT_EVERY` (`ColonyConstants.java:41`).
pub const WAYPOINT_CHECK_INTERVAL: i32 = 100;

/// How often the close subscribers are updated,
/// `ColonyConstants.UPDATE_SUBSCRIBERS_INTERVAL` (`ColonyConstants.java:46`).
pub const SUBSCRIBERS_INTERVAL: i32 = 20;

/// How often the colony's travellers move,
/// `ColonyConstants.UPDATE_TRAVELING_INTERVAL` (`ColonyConstants.java:51`).
pub const TRAVELLERS_INTERVAL: i32 = 20;

/// How often the colony's day/night state is updated,
/// `ColonyConstants.UPDATE_DAYTIME_INTERVAL` (`ColonyConstants.java:64`).
pub const DAYTIME_INTERVAL: i32 = 20;

// --------------------------------------------------------------- refusals --

/// A duration the port would not compute. Java never answers this: it wraps.
// exhaustive: one rule, one reason
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeRefusal {
    /// `value` ticks do not fit in an `i64`.
    Overflow {
        /// Which conversion refused, for a message that names it.
        what: &'static str,
        /// The input, in its own unit.
        value: i64,
    },
}

impl TimeRefusal {
    /// One line a caller can log, naming the conversion and the number.
    pub fn reason(&self) -> String {
        match self {
            TimeRefusal::Overflow { what, value } => {
                format!("{what}: {value} does not fit a tick count")
            }
        }
    }
}

// ------------------------------------------------------------ conversions --

fn scaled(value: i64, per_unit: i32, what: &'static str) -> Result<i64, TimeRefusal> {
    value
        .checked_mul(i64::from(per_unit))
        .ok_or(TimeRefusal::Overflow { what, value })
}

/// Seconds as ticks: Java writes `seconds * TICKS_SECOND`.
///
/// Widened to `i64` on both sides: a span of a hundred million seconds is a
/// legitimate colony lifetime (three years of game time) and does not fit an
/// `i32` count of ticks.
pub fn seconds_to_ticks(seconds: i64) -> Result<i64, TimeRefusal> {
    scaled(seconds, TICKS_SECOND, "seconds_to_ticks")
}

/// Minutes as ticks: `minutes * TICKS_SECOND * 60` (`AbstractTileEntityGrave.java:53`).
pub fn minutes_to_ticks(minutes: i64) -> Result<i64, TimeRefusal> {
    scaled(minutes, TICKS_SECOND * SECONDS_A_MINUTE, "minutes_to_ticks")
}

/// Hours as ticks.
pub fn hours_to_ticks(hours: i64) -> Result<i64, TimeRefusal> {
    scaled(hours, TICKS_HOUR, "hours_to_ticks")
}

/// Ticks as whole seconds, **truncated**: Java's `ticks / TICKS_SECOND`
/// (`AbstractTileEntityGrave.java:53` and dozens of others).
///
/// Truncation and not rounding: 19 ticks is zero seconds in Java, so a caller that
/// wants "how many seconds have passed" counts 0 until the twentieth tick. Rust's
/// `/` on `i64` truncates toward zero exactly like Java's, including for negatives.
pub fn ticks_to_seconds(ticks: i64) -> i64 {
    ticks / i64::from(TICKS_SECOND)
}

/// Ticks as milliseconds: one tick is `1000 / 20 = 50` ms.
///
/// The conversion Java does by hand at every `* 50L` site; it refuses an overflow
/// for the same reason the other three do.
pub fn ticks_to_millis(ticks: i64) -> Result<i64, TimeRefusal> {
    scaled(ticks, 1000 / TICKS_SECOND, "ticks_to_millis")
}

/// The offline span to hand to `processOfflineTime`, in seconds, or `None` when
/// the colony was away for an hour or less (`Colony.java:500-506`):
///
/// ```java
/// final long pastTime = currTime - lastOnlineTime;
/// if (pastTime > ONE_HOUR_IN_MILLIS) { ... processOfflineTime(pastTime / 1000); }
/// ```
///
/// The comparison is **strictly** greater: exactly one hour is not processed, and
/// a millisecond more is. A negative difference (a clock that went backwards) is
/// not processed either, which is why the answer is `None` rather than a
/// saturating zero — the caller must not read "0 seconds of catch-up" as a fact.
pub fn offline_seconds(past_millis: i64) -> Option<i64> {
    if past_millis > ONE_HOUR_MILLIS {
        Some(past_millis / 1000)
    } else {
        None
    }
}

// -------------------------------------------------------------- away time --

/// The colony's "nobody has visited for N hours" counter —
/// `ColonyPackageManager.updateAwayTime` (`ColonyPackageManager.java:143-158`).
///
/// Fed one call per [`COLONY_STATE_INTERVAL`] tick, with the answer to "is an
/// important player online". `on_state_tick` answers whether the colony should be
/// marked dirty, which is what Java does inside the two branches that change a
/// number and nowhere else.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AwayTime {
    ticks_passed: i32,
    hours: i32,
}

impl AwayTime {
    /// A colony that has just been visited.
    pub const fn new() -> AwayTime {
        AwayTime {
            ticks_passed: 0,
            hours: 0,
        }
    }

    /// Ticks accumulated inside the current, unfinished hour.
    pub const fn ticks_passed(&self) -> i32 {
        self.ticks_passed
    }

    /// Whole hours nobody was online.
    pub const fn hours(&self) -> i32 {
        self.hours
    }

    /// One state tick. Returns whether the colony is now dirty.
    ///
    /// The order of the two operations in the empty branch is Java's: **test the
    /// hour, then increment**, so the counter is reset to 0 and immediately carries
    /// the 100 ticks of the tick that closed the hour. The increment wraps like
    /// Java's `int` rather than panicking: a counter that reached two billion ticks
    /// is 33 000 real hours of an empty colony, and Java answers a negative number
    /// there — the port answers the same thing instead of a debug-build panic.
    pub fn on_state_tick(&mut self, important_player_online: bool) -> bool {
        if !important_player_online {
            let mut dirty = false;
            if self.ticks_passed >= TICKS_HOUR {
                self.ticks_passed = 0;
                self.hours = self.hours.wrapping_add(1);
                dirty = true;
            }
            self.ticks_passed = self.ticks_passed.wrapping_add(COLONY_STATE_INTERVAL);
            dirty
        } else if self.hours != 0 {
            // `:154-159`: a returning player resets both, and is only a change when
            // there was an hour to erase.
            self.hours = 0;
            self.ticks_passed = 0;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The five products Java evaluates once, checked against the arithmetic the
    /// Java source spells out (`Constants.java:33-35`, `ColonyConstants.java:96`).
    #[test]
    fn the_derived_constants_are_the_java_products() {
        assert_eq!(TICKS_HOUR, 72_000);
        assert_eq!(TICKS_FORTY_MIN, 48_000);
        assert_eq!(TICKS_FIVE_MIN, 6_000);
        assert_eq!(CHUNK_UNLOAD_DELAY, 12_000);
        assert_eq!(minutes_to_ticks(1), Ok(20 * 60));
        assert_eq!(hours_to_ticks(1), Ok(72_000));
    }

    /// The second is twenty ticks, and the three conversions agree with each other
    /// on it.
    #[test]
    fn one_second_is_twenty_ticks_and_fifty_milliseconds_is_one() {
        assert_eq!(seconds_to_ticks(1), Ok(20));
        assert_eq!(ticks_to_millis(1), Ok(50));
        assert_eq!(ticks_to_millis(20), Ok(1000));
        assert_eq!(ticks_to_seconds(20), 1);
    }

    /// Java's `/` truncates, and so does this: 39 ticks is one second, not two.
    #[test]
    fn ticks_to_seconds_truncates_like_java() {
        assert_eq!(ticks_to_seconds(0), 0);
        assert_eq!(ticks_to_seconds(19), 0);
        assert_eq!(ticks_to_seconds(20), 1);
        assert_eq!(ticks_to_seconds(39), 1);
        assert_eq!(ticks_to_seconds(40), 2);
        // Java's `/` on a negative truncates toward zero as well.
        assert_eq!(ticks_to_seconds(-39), -1);
    }

    /// A span that leaves `i64` is refused by name, where Java wraps silently.
    #[test]
    fn an_overflowing_span_is_refused_and_named() {
        assert_eq!(
            seconds_to_ticks(i64::MAX),
            Err(TimeRefusal::Overflow {
                what: "seconds_to_ticks",
                value: i64::MAX,
            })
        );
        let refusal = seconds_to_ticks(i64::MAX).err().map(|r| r.reason());
        assert_eq!(
            refusal.as_deref(),
            Some("seconds_to_ticks: 9223372036854775807 does not fit a tick count")
        );
        // The largest second count that still fits: i64::MAX / 20.
        let fits = i64::MAX / 20;
        assert_eq!(seconds_to_ticks(fits), Ok(fits * 20));
        assert!(seconds_to_ticks(fits + 1).is_err());
    }

    /// A hundred million seconds is three years of game time and must not wrap —
    /// this is the case the widening to `i64` exists for.
    #[test]
    fn a_three_year_span_still_fits() {
        assert_eq!(seconds_to_ticks(100_000_000), Ok(2_000_000_000));
        assert_eq!(hours_to_ticks(1_000_000), Ok(72_000_000_000));
    }

    /// The offline gate is strictly greater than an hour, and a clock that goes
    /// backwards is not a catch-up.
    #[test]
    fn the_offline_gate_is_strictly_more_than_one_hour() {
        assert_eq!(offline_seconds(0), None);
        assert_eq!(offline_seconds(-5_000), None);
        assert_eq!(offline_seconds(ONE_HOUR_MILLIS - 1), None);
        assert_eq!(offline_seconds(ONE_HOUR_MILLIS), None);
        assert_eq!(offline_seconds(ONE_HOUR_MILLIS + 1), Some(3600));
        assert_eq!(offline_seconds(2 * ONE_HOUR_MILLIS), Some(7200));
    }

    /// 720 state ticks with nobody online fills the counter to exactly one hour but
    /// does **not** close it; the 721st does, because the test reads the counter as
    /// it was one tick ago. Then the counter restarts at 100, not 0.
    #[test]
    fn an_hour_away_closes_on_the_seven_hundred_and_twenty_first_tick() {
        let mut away = AwayTime::new();
        for _ in 0..720 {
            assert_eq!(away.hours(), 0);
            assert!(!away.on_state_tick(false));
        }
        assert_eq!(away.ticks_passed(), TICKS_HOUR);
        assert_eq!(away.hours(), 0);

        assert!(away.on_state_tick(false));
        assert_eq!(away.hours(), 1);
        assert_eq!(away.ticks_passed(), COLONY_STATE_INTERVAL);

        // The second hour is 720 ticks, not 721: it starts at 100.
        for _ in 0..719 {
            assert_eq!(away.hours(), 1);
            assert!(!away.on_state_tick(false));
        }
        assert!(away.on_state_tick(false));
        assert_eq!(away.hours(), 2);
        assert_eq!(away.ticks_passed(), COLONY_STATE_INTERVAL);
    }

    /// A player coming back erases both numbers, and only reports a change if an
    /// hour had been counted.
    #[test]
    fn a_returning_player_resets_and_only_reports_a_real_change() {
        let mut away = AwayTime::new();
        for _ in 0..100 {
            away.on_state_tick(false);
        }
        assert_eq!(away.ticks_passed(), 100 * COLONY_STATE_INTERVAL);
        // No hour had closed yet: nothing to erase, nothing dirty.
        assert!(!away.on_state_tick(true));
        assert_eq!(away.ticks_passed(), 100 * COLONY_STATE_INTERVAL);

        let mut away = AwayTime::new();
        for _ in 0..721 {
            away.on_state_tick(false);
        }
        assert_eq!(away.hours(), 1);
        assert!(away.on_state_tick(true));
        assert_eq!(away.hours(), 0);
        assert_eq!(away.ticks_passed(), 0);
        // A second online tick changes nothing and says so.
        assert!(!away.on_state_tick(true));
    }

    /// The counter never advances while somebody is online: ten thousand ticks of a
    /// visited colony are ten thousand zeroes.
    #[test]
    fn an_online_colony_never_advances() {
        let mut away = AwayTime::new();
        for _ in 0..10_000 {
            assert!(!away.on_state_tick(true));
        }
        assert_eq!(away.hours(), 0);
        assert_eq!(away.ticks_passed(), 0);
        assert_eq!(away, AwayTime::default());
    }
}
