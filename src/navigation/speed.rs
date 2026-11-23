//! How fast a body is told to walk, and when that speed is refused.
//!
//! `AbstractAdvancedPathNavigate` keeps two factors — `walkSpeedFactor`
//! (`:27`) and `swimSpeedFactor` (`:86`) — and `MinecoloniesAdvancedPathNavigate`
//! multiplies them into the `speedModifier` the move control really uses
//! (`:606-616`). Three rules ride on top of that pair:
//!
//! | Rule | Java |
//! | --- | --- |
//! | a factor outside `[0.1, 2]` is refused, the old one kept | `setSpeedModifier`, `:619-627` |
//! | in water the walk factor is multiplied by the swim factor | `getSpeedFactor`, `:606-616` |
//! | one tick in twenty re-reads the block under the body and pays the road bonus | `:443-453` |
//!
//! **The road bonus is a *replacement*, not a multiplier of the last value.**
//! `speedModifier = ON_PATH_SPEED_MULTIPLIER * getSpeedFactor()` (`:447`) starts
//! again from the factors every time, which is why a body leaving a road drops
//! back to its own speed at the next sample instead of drifting down from
//! `1.3 ×`. [`Speed::sample`] keeps that shape and takes the tick's draw as an
//! argument, because a port cannot roll a die and stay testable (`stuck` takes
//! its draws the same way).

use crate::pathfinding::Pos;

/// What a body on a colony road walks at, on top of its own factor:
/// `ON_PATH_SPEED_MULTIPLIER = 1.3D` (`MinecoloniesAdvancedPathNavigate.java:55`).
pub const ON_PATH_SPEED_MULTIPLIER: f64 = 1.3;

/// The fastest factor a caller may ask for: `MAX_SPEED_ALLOWED = 2`
/// (`:57`).
pub const MAX_SPEED_ALLOWED: f64 = 2.0;

/// The slowest factor a caller may ask for: `MIN_SPEED_ALLOWED = 0.1`
/// (`:58`).
pub const MIN_SPEED_ALLOWED: f64 = 0.1;

/// The walk factor a navigator starts with: `walkSpeedFactor = 1.0D`
/// (`AbstractAdvancedPathNavigate.java:27`).
pub const DEFAULT_WALK_FACTOR: f64 = 1.0;

/// The swim factor a navigator starts with: `swimSpeedFactor = 1.0`
/// (`MinecoloniesAdvancedPathNavigate.java:86`).
pub const DEFAULT_SWIM_FACTOR: f64 = 1.0;

/// The speed a body slows to when a step changes height while it still has
/// sideways momentum: `moveSpeed = 0.6` (`:501`).
pub const SAFE_TURN_SPEED: f64 = 0.6;

/// The height change that makes the next step a turn: `Math.abs(wantedY - Y)
/// > 0.6` (`:496`).
pub const SAFE_TURN_GAP: f64 = 0.6;

/// How often the road bonus is re-read: `ColonyConstants.rand.nextInt(20) == 0`
/// (`:443`) — one tick in twenty.
pub const ON_PATH_PERIOD: u32 = 20;

/// A factor the navigator will not walk at (`:621-624`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BadSpeed {
    /// Above [`MAX_SPEED_ALLOWED`], with the value that was asked for.
    TooFast(f64),
    /// Below [`MIN_SPEED_ALLOWED`], with the value that was asked for.
    TooSlow(f64),
}

impl BadSpeed {
    /// The factor that was refused.
    pub const fn factor(self) -> f64 {
        match self {
            BadSpeed::TooFast(factor) | BadSpeed::TooSlow(factor) => factor,
        }
    }

    /// The name this refusal is written under in a report.
    pub const fn name(self) -> &'static str {
        match self {
            BadSpeed::TooFast(_) => "too fast",
            BadSpeed::TooSlow(_) => "too slow",
        }
    }
}

/// The navigator's speed state: the two factors and the modifier built from
/// them (`AbstractAdvancedPathNavigate.java:27`, `:86`,
/// `MinecoloniesAdvancedPathNavigate.java:91`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Speed {
    walk: f64,
    swim: f64,
    modifier: f64,
}

impl Default for Speed {
    /// A navigator that has just been made: both factors one, the modifier
    /// one (`:27`, `:86`, `:614`).
    fn default() -> Speed {
        Speed {
            walk: DEFAULT_WALK_FACTOR,
            swim: DEFAULT_SWIM_FACTOR,
            modifier: DEFAULT_WALK_FACTOR,
        }
    }
}

impl Speed {
    /// A navigator at its default speeds.
    pub fn new() -> Speed {
        Speed::default()
    }

    /// The walk factor, `walkSpeedFactor`.
    pub const fn walk(&self) -> f64 {
        self.walk
    }

    /// The swim factor, `swimSpeedFactor`.
    pub const fn swim(&self) -> f64 {
        self.swim
    }

    /// The factor the last [`Speed::factor`] or [`Speed::sample`] produced —
    /// `speedModifier`, which is what the move control is handed (`:493`,
    /// `:731`).
    pub const fn modifier(&self) -> f64 {
        self.modifier
    }

    /// Whether a factor is one the navigator accepts: `speedFactor >
    /// MAX_SPEED_ALLOWED || speedFactor < MIN_SPEED_ALLOWED` refuses, so both
    /// bounds are inside (`:621`).
    pub fn check(factor: f64) -> Result<(), BadSpeed> {
        if factor > MAX_SPEED_ALLOWED {
            Err(BadSpeed::TooFast(factor))
        } else if factor < MIN_SPEED_ALLOWED {
            Err(BadSpeed::TooSlow(factor))
        } else {
            Ok(())
        }
    }

    /// `setSpeedModifier` (`:619-627`): a factor out of range is refused and
    /// **the old one is kept** — Java logs and returns without assigning.
    ///
    /// **A caller that wants Java's other door** (a job's own factor, checked
    /// in `setPathJob`, `:344`) gets the same answer from this method and must
    /// not assign on `Err`; [`super::admit`] does exactly that.
    pub fn set_walk(&mut self, factor: f64) -> Result<(), BadSpeed> {
        Speed::check(factor)?;
        self.walk = factor;
        Ok(())
    }

    /// `setSwimSpeedFactor` (`:1254-1257`): **not** range-checked in Java —
    /// the swim factor is set by a job that knows what it is doing (`Job::
    /// Fisherman` and its `withSwimCost`), and the only check is on the walk
    /// factor the caller passes with it. Ported as it is, with the same
    /// absence of a guard, because a clamp here would change the speed of a
    /// swimmer Java lets through.
    pub fn set_swim(&mut self, factor: f64) {
        self.swim = factor;
    }

    /// `getSpeedFactor` (`:606-616`): in water the walk factor is multiplied by
    /// the swim factor, otherwise the walk factor stands alone. The answer is
    /// stored as the modifier, as Java does.
    pub fn factor(&mut self, in_water: bool) -> f64 {
        self.modifier = if in_water {
            self.walk * self.swim
        } else {
            self.walk
        };
        self.modifier
    }

    /// The one-in-twenty road re-read (`:443-453`).
    ///
    /// `roll` is the tick's `ColonyConstants.rand.nextInt(20)`: only `0`
    /// re-reads, which is one tick in [`ON_PATH_PERIOD`]. `on_path` is
    /// `WorkerUtil.isPathBlock`'s answer about the block **under the body**
    /// (`findBlockUnderEntity`, `:891-897`), which is a colony question the
    /// caller answers — the port does not guess it.
    pub fn sample(&mut self, roll: u32, in_water: bool, on_path: bool) -> f64 {
        if roll == 0 {
            let factor = self.factor(in_water);
            self.modifier = if on_path {
                ON_PATH_SPEED_MULTIPLIER * factor
            } else {
                factor
            };
        }
        self.modifier
    }
}

/// The safe-turn speed, `Option`al because Java overrules the speed only in one
/// configuration (`:496-502`):
///
/// ```text
/// |wantedY - y| > 0.6 && previousNode() != null
///   && (  (previous.x != current.x && |dz| > |dx|)
///      || (previous.z != current.z && |dx| > |dz|) )
/// ```
///
/// The two inner clauses say: the step crosses an axis the body is *not*
/// travelling along, so it must not carry perpendicular momentum into the
/// height change. `previous` is the node behind the body, `current` the one it
/// walks towards; `delta` is `mob.getDeltaMovement()`.
pub fn safe_turn(gap: f64, previous: Option<Pos>, current: Pos, delta: [f64; 3]) -> Option<f64> {
    let previous = previous?;
    if gap <= SAFE_TURN_GAP {
        return None;
    }
    let across_x = previous[0] != current[0] && delta[2].abs() > delta[0].abs();
    let across_z = previous[2] != current[2] && delta[0].abs() > delta[2].abs();
    (across_x || across_z).then_some(SAFE_TURN_SPEED)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pathfinding::at;

    #[test]
    fn a_fresh_navigator_walks_at_one() {
        let mut speed = Speed::new();
        assert_eq!(speed.walk(), DEFAULT_WALK_FACTOR, ":27");
        assert_eq!(speed.swim(), DEFAULT_SWIM_FACTOR, ":86");
        assert_eq!(speed.factor(false), 1.0, ":614");
        assert_eq!(speed.modifier(), 1.0);
    }

    #[test]
    fn both_bounds_of_a_speed_factor_are_inside() {
        let mut speed = Speed::new();
        assert_eq!(speed.set_walk(2.0), Ok(()), "2 is allowed (:57)");
        assert_eq!(speed.walk(), 2.0);
        assert_eq!(speed.set_walk(0.1), Ok(()), "0.1 is allowed (:58)");
        assert_eq!(speed.walk(), 0.1);
    }

    #[test]
    fn a_refused_factor_leaves_the_old_one_in_place() {
        let mut speed = Speed::new();
        speed.set_walk(1.5).expect("1.5 is allowed");
        assert_eq!(
            speed.set_walk(2.01),
            Err(BadSpeed::TooFast(2.01)),
            "one hundredth past the cap (:621)"
        );
        assert_eq!(speed.walk(), 1.5, "and Java keeps the old factor (:626)");
        assert_eq!(speed.set_walk(0.09), Err(BadSpeed::TooSlow(0.09)));
        assert_eq!(speed.walk(), 1.5);
    }

    #[test]
    fn the_refusal_names_the_value_it_refused() {
        assert_eq!(BadSpeed::TooFast(9.0).factor(), 9.0);
        assert_eq!(BadSpeed::TooSlow(0.0).name(), "too slow");
        assert_eq!(BadSpeed::TooFast(9.0).name(), "too fast");
    }

    #[test]
    fn water_multiplies_the_two_factors() {
        let mut speed = Speed::new();
        speed.set_walk(0.8).expect("in range");
        speed.set_swim(1.5);
        assert_eq!(speed.factor(false), 0.8, "on land the swim factor is idle");
        assert!(
            (speed.factor(true) - 1.2).abs() < 1e-12,
            "0.8 x 1.5 in water (:608-611)"
        );
        assert!(
            (speed.modifier() - 1.2).abs() < 1e-12,
            "and the modifier follows"
        );
    }

    #[test]
    fn the_swim_factor_is_not_range_checked() {
        let mut speed = Speed::new();
        speed.set_swim(5.0);
        assert_eq!(speed.swim(), 5.0, ":1254-1257 has no guard");
    }

    #[test]
    fn one_tick_in_twenty_pays_the_road_bonus() {
        let mut speed = Speed::new();
        speed.set_walk(1.2).expect("in range");
        assert_eq!(
            speed.sample(7, false, false),
            1.0,
            "before the draw fires, the modifier is still the fresh default"
        );
        assert_eq!(speed.sample(0, false, true), 1.3 * 1.2, ":447");
        assert_eq!(speed.modifier(), 1.3 * 1.2);
        assert!(
            (speed.sample(0, false, false) - 1.2).abs() < 1e-12,
            "leaving the road replaces the bonus, it does not decay (:451)"
        );
    }

    #[test]
    fn the_bonus_applies_to_the_water_factor_too() {
        let mut speed = Speed::new();
        speed.set_walk(1.0).expect("in range");
        speed.set_swim(1.5);
        assert_eq!(
            speed.sample(0, true, true),
            1.3 * 1.5,
            "1.3 x (walk x swim) (:447 reads getSpeedFactor)"
        );
    }

    #[test]
    fn a_step_across_the_axis_of_travel_slows_to_six_tenths() {
        // Moving along x, the step turns across z: |dx| > |dz| and the nodes
        // differ on z (:497-498).
        let previous = at(0, 64, 0);
        let current = at(0, 65, 1);
        assert_eq!(
            safe_turn(0.7, Some(previous), current, [0.2, 0.0, 0.02]),
            Some(SAFE_TURN_SPEED),
            ":496-501"
        );
        // And the mirrored case, moving along z (:497).
        let previous = at(0, 64, 0);
        let current = at(1, 65, 0);
        assert_eq!(
            safe_turn(0.7, Some(previous), current, [0.02, 0.0, 0.2]),
            Some(0.6)
        );
    }

    #[test]
    fn a_flat_step_keeps_its_speed() {
        let previous = at(0, 64, 0);
        let current = at(0, 64, 1);
        assert_eq!(
            safe_turn(0.6, Some(previous), current, [0.2, 0.0, 0.02]),
            None,
            "0.6 exactly is not *greater* than 0.6 (:496)"
        );
        assert_eq!(safe_turn(0.0, Some(previous), current, [0.2, 0.0, 0.02]), None);
    }

    #[test]
    fn without_a_previous_node_the_turn_is_not_slowed() {
        let current = at(0, 65, 1);
        assert_eq!(
            safe_turn(2.0, None, current, [0.2, 0.0, 0.02]),
            None,
            "previousNode() != null is part of the condition (:496)"
        );
    }

    #[test]
    fn carrying_no_perpendicular_momentum_keeps_the_speed() {
        // The nodes differ on z but the body moves along z: the rule wants the
        // *other* axis to dominate (:497).
        let previous = at(0, 64, 0);
        let current = at(0, 65, 1);
        assert_eq!(
            safe_turn(0.7, Some(previous), current, [0.02, 0.0, 0.2]),
            None
        );
    }
}
