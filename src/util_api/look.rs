//! `LookHandler`: where a citizen's head turns, and how long it remembers a target.
//!
//! Java reference: `api/util/LookHandler.java` (97 lines), a `LookControl` subclass
//! that replaces vanilla's per-tick optional-and-lambda body with arithmetic
//! (`:49-75`), remembers what it was told to look at for five seconds (`:87`, `:95`),
//! and samples the navigation once a second to decide whether the head may swing
//! freely (`:26-29`).
//!
//! # The three numbers that are the whole file
//!
//! | Rule | Java |
//! | --- | --- |
//! | yaw = `atan2(dz, dx) · 180/π − 90` | `:55` |
//! | pitch = `−atan2(dy, √(dx² + dz²)) · 180/π` | `:59-63` |
//! | a look-at lasts `20 · 5` ticks | `:87`, `:95` |
//!
//! The `− 90` in the yaw is not a fudge: Minecraft's yaw is measured from `+Z`
//! clockwise, `atan2(dz, dx)` is measured from `+X` counter-clockwise, so a target
//! straight south (`dx = 0`, `dz > 0`) is yaw **0**, one to the east (`dx > 0`) is
//! yaw **−90**, and one to the west is **+90**. The pitch keeps its sign so that a
//! target above the eyes gives a **negative** `xRot`, which is vanilla's "looking
//! up".
//!
//! # What is vanilla and is a parameter here
//!
//! Three calls in the body belong to `Mth`/`LookControl`, not to this file:
//! `rotateTowards(current, target, maxStep)` (`:55`, `:63`, `:68`),
//! `rotateIfNecessary(headYaw, bodyYaw, maxHeadYaw)` (`:74`) and the `wantedX`/
//! `yMaxRotSpeed` state the control keeps. None of them is in `minecolonies-src`, so
//! [`LookHandler::yaw_towards`] answers the **target** angle and lets the caller turn
//! toward it by however much its own control allows. `MANQUANT.md` §4 says which
//! SDK type would close the gap.
//!
//! # The memory, and the tick it is read on
//!
//! `setLookAt` stores the entity and resets the timer to 100 (`:84-89`); `tick`
//! decrements it as a **post-decrement compared against zero** (`:31`), so the
//! hundredth tick still looks and clears the target on the way out. [`LookMemory`]
//! keeps that order exactly: the tick that reaches 0 returns the target **and**
//! forgets it, so a caller looks at it one last time.

/// How long a look-at is remembered, `lookAtTimer = 20 * 5` (`LookHandler.java:87`,
/// `:95`) — five seconds.
pub const LOOK_MEMORY_TICKS: i32 = 20 * 5;

/// The phase of the second at which the navigation is sampled,
/// `mob.tickCount % 20 == 17` (`LookHandler.java:26`).
///
/// **Seventeen, not zero**: the sample happens three ticks before the end of the
/// second, which is what keeps it out of phase with the tick hook that starts a new
/// navigation.
pub const NAVIGATION_SAMPLE_PHASE: i32 = 17;

/// How far the head turns toward the body per tick when nothing is wanted,
/// `rotateTowards(yHeadRot, yBodyRot, 10.0F)` (`LookHandler.java:68`). Degrees.
pub const BODY_FOLLOW_STEP: f32 = 10.0;

/// The threshold below which a difference is "no direction at all",
/// `Math.abs(dz) > 1.0E-5F || Math.abs(dx) > 1.0E-5F` (`LookHandler.java:53`, `:61`).
pub const DIRECTION_EPSILON: f64 = 1.0E-5;

/// Degrees per radian, the `(180F / (float) Math.PI)` of `LookHandler.java:55` and `:63`.
pub const DEGREES_PER_RADIAN: f64 = 180.0 / std::f64::consts::PI;

/// The yaw that faces `(dx, dz)`, or `None` when the offset is too small to have a
/// direction — `LookHandler.tick` (`:50-57`).
///
/// ```java
/// double dx = this.wantedX - this.mob.getX();
/// double dz = this.wantedZ - this.mob.getZ();
/// if (Math.abs(dz) > 1.0E-5F || Math.abs(dx) > 1.0E-5F) {
///     this.mob.yHeadRot = this.rotateTowards(this.mob.yHeadRot,
///         (float) (Mth.atan2(dz, dx) * (double) (180F / (float) Math.PI)) - 90.0F,
///         this.yMaxRotSpeed);
/// }
/// ```
///
/// The answer is the **target** angle, already in Minecraft's yaw convention; the
/// caller turns toward it by at most its own speed, which is `rotateTowards`'s
/// business and not this file's.
pub fn yaw_towards(dx: f64, dz: f64) -> Option<f32> {
    if !has_direction(dx, dz) {
        return None;
    }
    Some((dz.atan2(dx) * DEGREES_PER_RADIAN) as f32 - 90.0)
}

/// The pitch that faces an offset `dy` above the eyes at a horizontal distance
/// `dxz`, or `None` when there is nothing to aim at — `LookHandler.tick`
/// (`:58-64`).
///
/// ```java
/// double dEy = this.wantedY - this.mob.getEyeY();
/// double xzlenght = Math.sqrt(dx * dx + dz * dz);
/// if (Math.abs(dEy) > 1.0E-5F || Math.abs(xzlenght) > 1.0E-5F) {
///     this.mob.setXRot(this.rotateTowards(this.mob.getXRot(),
///         (float) -(Mth.atan2(dEy, xzlenght) * (double) (180F / (float) Math.PI)),
///         this.xMaxRotAngle));
/// }
/// ```
///
/// Negated on purpose: a target above the eyes is *up*, and vanilla's `xRot` is
/// negative when looking up.
pub fn pitch_towards(dy: f64, dxz: f64) -> Option<f32> {
    if !has_direction(dy, dxz) {
        return None;
    }
    Some(-((dy.atan2(dxz) * DEGREES_PER_RADIAN) as f32))
}

/// `Math.sqrt(dx * dx + dz * dz)`, the `xzlenght` of `:59`.
pub fn horizontal_distance(dx: f64, dz: f64) -> f64 {
    (dx * dx + dz * dz).sqrt()
}

/// Whether both components are small enough to be "no direction": Java's test is an
/// **or** of two `abs(...) > epsilon`, so this is the negation of that.
fn has_direction(a: f64, b: f64) -> bool {
    a.abs() > DIRECTION_EPSILON || b.abs() > DIRECTION_EPSILON
}

/// Whether this tick samples the navigation — `mob.tickCount % 20 == 17`
/// (`:26-29`).
///
/// Rust's `%` and Java's `%` both keep the sign of the dividend, so a negative tick
/// count never samples — which is Java's behaviour and is pinned by a test rather
/// than "fixed" into a `rem_euclid`, because a `tickCount` that went negative is a
/// bug worth seeing.
pub fn samples_navigation(tick_count: i32) -> bool {
    tick_count % 20 == NAVIGATION_SAMPLE_PHASE
}

/// What a citizen is looking at, and for how much longer — the `lookingAt` and
/// `lookAtTimer` pair of `LookHandler` (`:15-16`).
///
/// The target is an **entity id**, not a handle: the caller resolves it, exactly as
/// the rest of this port does with colonies and citizens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
// exhaustive: the two fields Java keeps
pub struct LookMemory {
    target: Option<i32>,
    timer: i32,
}

impl LookMemory {
    /// Nothing remembered: `lookingAt == null` and a timer of zero.
    pub const fn new() -> LookMemory {
        LookMemory {
            target: None,
            timer: 0,
        }
    }

    /// Remember an entity for [`LOOK_MEMORY_TICKS`] —
    /// `setLookAt(Entity)` (`:84-89`).
    pub fn set(&mut self, target: i32) {
        self.target = Some(target);
        self.timer = LOOK_MEMORY_TICKS;
    }

    /// The entity remembered right now, if any.
    pub const fn target(&self) -> Option<i32> {
        self.target
    }

    /// Ticks left before it is forgotten.
    pub const fn timer(&self) -> i32 {
        self.timer
    }

    /// One tick: the entity to look at **this** tick, if any —
    /// `if (lookingAt != null && lookAtTimer-- > 0) { super.setLookAt(lookingAt);
    /// if (lookAtTimer == 0) { lookingAt = null; } }` (`:31-38`).
    ///
    /// The last tick of the five seconds returns the target **and** clears it: the
    /// post-decrement makes `1 > 0` true, the assignment leaves 0, and the inner
    /// `if` forgets. After that, `None` for ever.
    pub fn on_tick(&mut self) -> Option<i32> {
        let target = self.target?;
        if self.timer <= 0 {
            // Unreachable through `set`, which always writes 100; Java would have
            // decremented to -1 and kept the target forever, and this answers
            // nothing instead of looking at a stale memory.
            self.target = None;
            return None;
        }
        self.timer -= 1;
        if self.timer == 0 {
            self.target = None;
        }
        Some(target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1.0e-4
    }

    /// The four cardinal directions, in Minecraft's yaw convention: south is 0,
    /// east is −90, north is −180, west is +90.
    #[test]
    fn the_four_cardinals_have_minecrafts_yaws() {
        let south = yaw_towards(0.0, 1.0).expect("dz is a direction");
        assert!(close(south, 0.0), "south is yaw 0, got {south}");

        let east = yaw_towards(1.0, 0.0).expect("dx is a direction");
        assert!(close(east, -90.0), "east is yaw -90, got {east}");

        let west = yaw_towards(-1.0, 0.0).expect("dx is a direction");
        assert!(close(west, 90.0), "west is yaw 90, got {west}");

        let north = yaw_towards(0.0, -1.0).expect("dz is a direction");
        assert!(close(north.abs(), 180.0), "north is yaw +/-180, got {north}");
    }

    /// A diagonal is 45° off the axis it leans from.
    #[test]
    fn a_diagonal_is_forty_five_degrees_off() {
        let north_east = yaw_towards(1.0, -1.0).expect("both are a direction");
        assert!(close(north_east, -135.0), "got {north_east}");
        let south_east = yaw_towards(1.0, 1.0).expect("both are a direction");
        assert!(close(south_east, -45.0), "got {south_east}");
    }

    /// Below the epsilon there is no direction at all (`:53`).
    #[test]
    fn a_negligible_offset_has_no_yaw() {
        assert_eq!(yaw_towards(0.0, 0.0), None);
        assert_eq!(yaw_towards(1.0e-6, -1.0e-6), None);
        assert_eq!(yaw_towards(DIRECTION_EPSILON, 0.0), None);
        // One component above the epsilon is enough: Java's test is an `or`.
        assert!(yaw_towards(DIRECTION_EPSILON * 2.0, 0.0).is_some());
    }

    /// Pitch is negated: a target above the eyes is a negative `xRot`, a target
    /// below is positive, and level is zero (`:63`).
    #[test]
    fn pitch_is_negative_when_looking_up() {
        let up = pitch_towards(1.0, 0.0).expect("dy is a direction");
        assert!(close(up, -90.0), "straight up is -90, got {up}");

        let down = pitch_towards(-1.0, 0.0).expect("dy is a direction");
        assert!(close(down, 90.0), "straight down is 90, got {down}");

        let level = pitch_towards(0.0, 2.0).expect("dxz is a direction");
        assert!(close(level, 0.0), "level is 0, got {level}");

        // Up and to one side at 45°: half of ninety, still negative.
        let diagonal = pitch_towards(1.0, 1.0).expect("both are a direction");
        assert!(close(diagonal, -45.0), "got {diagonal}");
    }

    /// No offset at all is no pitch, and the horizontal distance is the `sqrt` Java
    /// computes inline (`:59`).
    #[test]
    fn pitch_needs_something_to_aim_at() {
        assert_eq!(pitch_towards(0.0, 0.0), None);
        assert_eq!(pitch_towards(1.0e-7, 1.0e-7), None);
        assert_eq!(horizontal_distance(3.0, 4.0), 5.0);
        assert_eq!(horizontal_distance(0.0, 0.0), 0.0);
        // The pitch of a 3-4-5 triangle.
        let pitch = pitch_towards(5.0, 12.0).expect("both are a direction");
        assert!(close(pitch, -22.619_865), "got {pitch}");
    }

    /// The navigation is sampled once a second, three ticks before the second ends
    /// (`:26`).
    #[test]
    fn the_navigation_is_sampled_at_the_seventeenth_tick() {
        assert!(!samples_navigation(0));
        assert!(!samples_navigation(16));
        assert!(samples_navigation(17));
        assert!(!samples_navigation(18));
        assert!(!samples_navigation(19));
        assert!(samples_navigation(37));
        assert!(samples_navigation(20 * 1000 + 17));
        // Java's `%` keeps the sign, so a negative counter never samples — a
        // `tickCount` below zero is a bug, and the port shows it instead of
        // wrapping it into a phase.
        assert!(!samples_navigation(-3));
        assert!(!samples_navigation(-1));
    }

    /// Five seconds of memory, and the hundredth tick still looks (`:31-38`).
    #[test]
    fn a_look_at_lasts_a_hundred_ticks_and_ends_with_one_last_look() {
        let mut memory = LookMemory::new();
        assert_eq!(memory.target(), None);
        assert_eq!(memory.on_tick(), None);

        memory.set(42);
        assert_eq!(memory.target(), Some(42));
        assert_eq!(memory.timer(), LOOK_MEMORY_TICKS);

        for tick in 1..LOOK_MEMORY_TICKS {
            assert_eq!(memory.on_tick(), Some(42), "tick {tick}");
        }
        assert_eq!(memory.timer(), 1);
        // The last tick looks once more and forgets on the way out.
        assert_eq!(memory.on_tick(), Some(42));
        assert_eq!(memory.target(), None);
        assert_eq!(memory.timer(), 0);
        assert_eq!(memory.on_tick(), None);
    }

    /// Setting a new target restarts the five seconds.
    #[test]
    fn a_new_target_restarts_the_timer() {
        let mut memory = LookMemory::new();
        memory.set(1);
        for _ in 0..90 {
            memory.on_tick();
        }
        assert_eq!(memory.timer(), 10);
        memory.set(2);
        assert_eq!(memory.timer(), LOOK_MEMORY_TICKS);
        assert_eq!(memory.target(), Some(2));
        assert_eq!(memory.on_tick(), Some(2));
    }

    /// The constants are the ones the Java lines spell out.
    #[test]
    fn the_constants_are_the_java_numbers() {
        assert_eq!(LOOK_MEMORY_TICKS, 100);
        assert_eq!(NAVIGATION_SAMPLE_PHASE, 17);
        assert_eq!(BODY_FOLLOW_STEP, 10.0);
        assert!(close(DEGREES_PER_RADIAN as f32, 180.0 / std::f32::consts::PI));
    }
}
