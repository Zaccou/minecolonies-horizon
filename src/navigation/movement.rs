//! The move control: how the wish to stand somewhere becomes a step this tick.
//!
//! `MovementHandler` (`navigation/MovementHandler.java`, 172 lines) replaces
//! vanilla's `MoveControl` for a citizen with one complaint in its header —
//! "avoid jumping so much" — and three operations:
//!
//! | Operation | What it does | Java |
//! | --- | --- | --- |
//! | `MOVE_TO` | turn towards the wish, set the speed, and jump only when the ground says so | `:101-143` |
//! | `JUMPING` | keep the speed and wait to land | `:144-156` |
//! | `STRAFE` | push sideways at a normalised speed, and give up the turn when the cell ahead is not walkable | `:64-100` |
//!
//! **Speed here is an attribute product.** `speedValue` is
//! `MOVEMENT_SPEED`'s value (`:52`), refreshed with the step height every twenty
//! ticks (`:58-62`), and the number written to the body is
//! `speedModifier * speedValue` (`:93`, `:116`, `:147`) — the navigator's factor
//! is a *multiplier on the species' own speed*, not a speed.
//!
//! **The jump rule is one conjunction, and the parentheses matter.** Java writes
//! `((A && B) || (C && D)) && !ladder` (`:133-137`): the "is a ladder" escape
//! covers **both** arms, so a body standing in a ladder block never jumps, not
//! even to climb a step. Written as `A && B && !ladder || C && D` a body would
//! jump out of a ladder.
//!
//! **Two fluid reads, and they are not the same one.** `:120` asks whether the
//! feet block's *fluid state* is non-empty — a waterlogged slab counts — to
//! decide whether the body swims up; `:152` asks whether the block itself is a
//! liquid block, to end a jump. [`Around`] carries both as `liquid` and
//! `liquid_block`.
//!
//! **What a caller supplies.** `onGround`, the step height, the body's width and
//! the block at its feet: none of those is in this module. Three of them are
//! readable through the SDK — `entity_on_ground` (`host/entities.rs:255`),
//! `entity_dimensions` (`:347`) and `level_block_state` (`host/levels.rs:330`);
//! the step height is not, and is `MANQUANT.md` §1.

use crate::entity_pathfinding::BlockFacts;
use crate::pathfinding::Pos;

/// How far the body may turn in one tick: `rotlerp(..., 90.0F)` (`:115`).
pub const ROTATION_STEP: f32 = 90.0;

/// How often the step height and the speed attribute are re-read:
/// `tickCount % 20 == 0` (`:58`).
pub const REFRESH_PERIOD: i32 = 20;

/// Under this squared distance the wish counts as reached:
/// `dist < 2.5000003E-7F` (`:108`).
pub const DEAD_ZONE_SQUARED: f64 = 2.5000003e-7;

/// How many ticks a jump may last before a new wish interrupts it:
/// `jumpingticks > 20` (`:167`).
pub const JUMPING_PATIENCE: i32 = 20;

/// The upward motion a swimming body gets per tick:
/// `setDeltaMovement(..., speed * (yDif + 0.3) / d * 0.1, ...)` (`:124-126`).
pub const WATER_RISE: f64 = 0.1;

/// The bias that makes a swimmer rise when it is level: `(yDif + 0.3)` (`:125`).
pub const WATER_BIAS: f64 = 0.3;

/// The smallest lateral magnitude a strafe is normalised to:
/// `if (totalMovement < 1.0F) totalMovement = 1.0F` (`:71-74`).
pub const STRAFE_MIN: f32 = 1.0;

/// Which of the four branches the control is in (`MoveControl.Operation`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    /// Nothing to do: the forward input written this tick is zero
    /// (`:157-160`).
    Wait,
    /// Walk towards the stored wish (`:101-143`).
    MoveTo,
    /// Push sideways (`:64-100`).
    Strafe,
    /// A jump is in the air (`:144-156`).
    Jumping,
}

/// What the control must be told about the body and the block it stands in —
/// every world read of `MovementHandler.tick`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Around {
    /// `mob.getX()`, `getY()`, `getZ()`.
    pub at: [f64; 3],
    /// `mob.getYRot()`, the heading the turn starts from (`:115`).
    pub yaw: f32,
    /// `mob.onGround()` (`:133`, `:152`), read through `entity_on_ground`
    /// (`host/entities.rs:255`).
    pub on_ground: bool,
    /// The block the body's feet are in, as `classify::BlockFacts` describes it
    /// (`:132-136`).
    pub feet: BlockFacts,
    /// The block at the feet is a ladder, `block.isLadder(state, level, pos,
    /// mob)` (`:137`).
    pub ladder: bool,
    /// `!blockstate.getFluidState().isEmpty()` (`:120`): the feet cell holds a
    /// fluid at all, waterlogged blocks included.
    pub liquid: bool,
    /// `PathfindingUtils.isWater(level, blockPosition().above(), null, null)`
    /// (`:120`): the cell above holds water a body may swim in.
    pub water_above: bool,
    /// `blockstate.liquid()` (`:152`): the block **itself** is a liquid block —
    /// a different question from [`Around::liquid`].
    pub liquid_block: bool,
}

/// What the control decided, in the verbs an entity answers to.
///
/// **The two inputs are `Option`al because Java only writes them on some
/// branches.** `MOVE_TO` sets the yaw and the speed and leaves `zza` alone —
/// the mob's own AI owns the forward input — while `STRAFE` writes both and the
/// last `else` writes `zza` zero (`:157-160`). `None` means "Java did not touch
/// it this tick".
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    /// The operation the control is in after this tick.
    pub operation: Operation,
    /// `mob.setSpeed`, the attribute product (`:93`, `:116`, `:147`).
    pub speed: f32,
    /// `mob.setZza`, forward input, written by `STRAFE` (`:97`) and by the two
    /// zeroes (`:110`, `:159`).
    pub forward: Option<f32>,
    /// `mob.setXxa`, sideways input, written by `STRAFE` only (`:98`).
    pub right: Option<f32>,
    /// `mob.setYRot`, when the tick turned the body (`:115`).
    pub yaw: Option<f32>,
    /// The `y` to add to the body's motion — `setDeltaMovement` in water
    /// (`:125`).
    pub rise: Option<f64>,
    /// `mob.getJumpControl().jump()` (`:140`).
    pub jump: bool,
}

impl Motion {
    /// The zero forward input of Java's dead-zone return and of its last `else`
    /// (`:110`, `:159`).
    const fn stop(operation: Operation, speed: f32) -> Motion {
        Motion {
            operation,
            speed,
            forward: Some(0.0),
            right: None,
            yaw: None,
            rise: None,
            jump: false,
        }
    }

    /// A tick that writes no move input at all.
    const fn untouched(operation: Operation, speed: f32) -> Motion {
        Motion {
            operation,
            speed,
            forward: None,
            right: None,
            yaw: None,
            rise: None,
            jump: false,
        }
    }
}

/// `MovementHandler`'s own state: the attribute triple, the operation, the wish
/// and the jump counter (`:31-45`, `:56-171`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mover {
    step_height: f32,
    speed_value: f32,
    width: f32,
    operation: Operation,
    jumping: i32,
    wanted: [f64; 3],
    modifier: f64,
    forward: f32,
    right: f32,
}

impl Mover {
    /// A control for a body whose step height, `MOVEMENT_SPEED` value and width
    /// are these — `MovementHandler`'s constructor (`:47-53`) plus the
    /// `getBbWidth()` the jump rule reads (`:133`).
    pub const fn new(step_height: f32, speed_value: f32, width: f32) -> Mover {
        Mover {
            step_height,
            speed_value,
            width,
            operation: Operation::Wait,
            jumping: 0,
            wanted: [0.0, 0.0, 0.0],
            modifier: 0.0,
            forward: 0.0,
            right: 0.0,
        }
    }

    /// `:58-62`: every twentieth tick the step height and the speed attribute
    /// are re-read, so a potion or a block change lands within a second.
    pub fn refresh(&mut self, tick_count: i32, step_height: f32, speed_value: f32) {
        if tick_count % REFRESH_PERIOD == 0 {
            self.step_height = step_height;
            self.speed_value = speed_value;
        }
    }

    /// The operation the control is in — read by [`Mover::set_wanted`]'s rule
    /// and by a caller that wants to know whether a jump is in the air.
    pub const fn operation(&self) -> Operation {
        self.operation
    }

    /// How many ticks the current jump has lasted (`:146`).
    pub const fn jumping(&self) -> i32 {
        self.jumping
    }

    /// The stored wish, `MoveControl.getWantedX/Y/Z`.
    pub const fn wanted(&self) -> [f64; 3] {
        self.wanted
    }

    /// The step height in force, `mob.getStepHeight()`.
    pub const fn step_height(&self) -> f32 {
        self.step_height
    }

    /// `setWantedPosition` (`:163-171`): store the wish and its speed factor,
    /// and **do not disturb a jump in the air** unless the wish changed or the
    /// jump has lasted more than [`JUMPING_PATIENCE`] ticks.
    pub fn set_wanted(&mut self, at: [f64; 3], speed: f64) {
        let keep_jump =
            self.operation == Operation::Jumping && self.wanted == at && self.jumping <= JUMPING_PATIENCE;
        self.wanted = at;
        self.modifier = speed;
        if !keep_jump {
            self.operation = Operation::MoveTo;
        }
    }

    /// Vanilla's `MoveControl.strafe(forward, right)`: the two inputs the strafe
    /// branch reads (`:69-70`).
    pub fn strafe(&mut self, forward: f32, right: f32) {
        self.forward = forward;
        self.right = right;
        self.operation = Operation::Strafe;
    }

    /// One tick of `MovementHandler.tick` (`:56-161`).
    ///
    /// `walkable` answers `NodeEvaluator.getBlockPathType(...) == WALKABLE` for
    /// the one cell the strafe branch asks about (`:86-89`). It is only called
    /// in the strafe branch, so a caller with no node evaluator can pass a
    /// closure over the world's own surface answer.
    pub fn tick<F>(&mut self, around: &Around, walkable: F) -> Motion
    where
        F: Fn(Pos) -> bool,
    {
        match self.operation {
            Operation::Strafe => self.strafe_tick(around, &walkable),
            Operation::MoveTo => self.move_tick(around),
            Operation::Jumping => self.jump_tick(around),
            Operation::Wait => Motion::untouched(Operation::Wait, self.speed()),
        }
    }

    /// The attribute product Java writes on every branch that moves:
    /// `speedModifier * speedValue` (`:93`, `:116`, `:147`).
    fn speed(&self) -> f32 {
        (self.modifier * f64::from(self.speed_value)) as f32
    }

    /// `:64-100`.
    fn strafe_tick<F>(&mut self, around: &Around, walkable: &F) -> Motion
    where
        F: Fn(Pos) -> bool,
    {
        let attribute = self.speed_value;
        let mut speed = self.speed();
        let mut forward = self.forward;
        let mut right = self.right;

        // `:70-78`: normalise the pair to at least one, then scale it by the
        // speed. These two locals feed the rotation and the walkable test only;
        // Java never writes them back to the fields (`:97-98` writes the raw
        // pair), so a unit input is turned into the speed here but comes out as
        // `1.0` below.
        let mut total = (forward * forward + right * right).sqrt();
        if total < STRAFE_MIN {
            total = STRAFE_MIN;
        }
        total = speed / total;
        forward *= total;
        right *= total;

        // `:79-82`: rotate the pair into the body's heading.
        let radians = around.yaw * (std::f32::consts::PI / 180.0);
        let sin = radians.sin();
        let cos = radians.cos();
        let rot1 = forward * cos - right * sin;
        let rot2 = right * cos + forward * sin;

        // `:86-94`: a turn into a cell the node evaluator refuses is abandoned —
        // the body goes straight ahead at its own speed instead. Java writes the
        // two fields here (`:91-92`), so they survive into the tick's output.
        let cell = [
            (around.at[0] + f64::from(rot1)).floor() as i32,
            around.at[1].floor() as i32,
            (around.at[2] + f64::from(rot2)).floor() as i32,
        ];
        if !walkable(cell) {
            speed = attribute;
            self.forward = 1.0;
            self.right = 0.0;
        }

        self.operation = Operation::Wait;
        // `:96-98`: what Java writes is `setSpeed(speed)` and then the **stored**
        // fields — `setZza(this.strafeForwards)`, `setXxa(this.strafeRight)` —
        // not the normalised `forward`/`right` locals of `:77-78`, which only
        // feed the rotation and the walkable test. The stored pair is what the
        // push above changed (`:91-92`) and it is what a refused turn writes.
        Motion {
            operation: Operation::Wait,
            speed,
            forward: Some(self.forward),
            right: Some(self.right),
            yaw: None,
            rise: None,
            jump: false,
        }
    }

    /// `:101-143`.
    fn move_tick(&mut self, around: &Around) -> Motion {
        // `:103`: the wish is consumed now, whatever happens below.
        self.operation = Operation::Wait;

        let x = self.wanted[0] - around.at[0];
        let y = self.wanted[1] - around.at[1];
        let z = self.wanted[2] - around.at[2];
        let squared = x * x + y * y + z * z;

        // `:108-112`: already there.
        if squared < DEAD_ZONE_SQUARED {
            return Motion::stop(Operation::Wait, self.speed());
        }

        // `:114-116`: turn towards the wish, 90° at most, then set the speed.
        let heading = (z.atan2(x) * (180.0 / std::f64::consts::PI)) as f32 - 90.0;
        let yaw = turn_towards(around.yaw, heading, ROTATION_STEP);
        let speed = self.speed();

        // `:120-129`: swimming wins over walking — a body in water rises and
        // never jumps.
        if around.liquid && around.water_above {
            let rise = if y == 0.0 {
                None
            } else {
                let length = squared.sqrt();
                Some(f64::from(speed) * ((y + WATER_BIAS) / length) * WATER_RISE)
            };
            return Motion {
                operation: Operation::Wait,
                speed,
                forward: None,
                right: None,
                yaw: Some(yaw),
                rise,
                jump: false,
            };
        }

        // `:131-143`: jump only when the ground in front needs it, and never
        // from a ladder.
        let mut motion = Motion {
            operation: Operation::Wait,
            speed,
            forward: None,
            right: None,
            yaw: Some(yaw),
            rise: None,
            jump: false,
        };
        if jump_rule(around, (x, y, z), f64::from(self.step_height), f64::from(self.width)) {
            self.jumping = 0;
            self.operation = Operation::Jumping;
            motion.operation = Operation::Jumping;
            motion.jump = true;
        }
        motion
    }

    /// `:144-156`.
    fn jump_tick(&mut self, around: &Around) -> Motion {
        self.jumping += 1;
        let speed = self.speed();
        // `:152-155`: back on the ground, or standing in a liquid block, ends
        // the jump.
        if around.on_ground || around.liquid_block {
            self.operation = Operation::Wait;
        }
        Motion {
            operation: self.operation,
            speed,
            forward: None,
            right: None,
            yaw: None,
            rise: None,
            jump: false,
        }
    }
}

/// The jump decision of `:133-138`, with Java's parentheses.
///
/// ```text
/// ( ( yDif > stepHeight || (yDif > 0 && !onGround) ) && xDif² + zDif² < max(1, width) )
///   || ( shape non-empty && y < shapeTop + blockY && !door && !fence && !gate )
///      && !ladder
/// ```
///
/// `delta` is `(xDif, yDif, zDif)`, `step_height` is `mob.getStepHeight()` and
/// `width` is `mob.getBbWidth()`; the block's own `y` is the body's, which is
/// where Java reads `blockpos.getY()` from (`:117`).
pub fn jump_rule(around: &Around, delta: (f64, f64, f64), step_height: f64, width: f64) -> bool {
    let (x, y, z) = delta;
    let horizontal = x * x + z * z;
    let block_y = around.at[1].floor();

    let climbs = (y > step_height || (y > 0.0 && !around.on_ground))
        && horizontal < width.max(1.0);
    let feet = &around.feet;
    let blocked = !feet.shape_empty
        && around.at[1] < f64::from(feet.shape_top) + block_y
        && !feet.door_or_gate
        && !feet.fence_or_wall;

    (climbs || blocked) && !around.ladder
}

/// `LivingEntity.rotlerp`, the turn of `:115`: move `from` towards `to` by at
/// most `step` degrees, across the ±180 seam.
pub fn turn_towards(from: f32, to: f32, step: f32) -> f32 {
    let mut delta = wrap_degrees(to - from);
    if delta > step {
        delta = step;
    }
    if delta < -step {
        delta = -step;
    }
    from + delta
}

/// `Mth.wrapDegrees`: the shortest signed angle.
pub fn wrap_degrees(angle: f32) -> f32 {
    let mut wrapped = angle % 360.0;
    if wrapped >= 180.0 {
        wrapped -= 360.0;
    }
    if wrapped < -180.0 {
        wrapped += 360.0;
    }
    wrapped
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat() -> Around {
        Around {
            at: [0.5, 64.0, 0.5],
            yaw: 0.0,
            on_ground: true,
            feet: BlockFacts {
                shape_empty: true,
                ..BlockFacts::default()
            },
            ladder: false,
            liquid: false,
            water_above: false,
            liquid_block: false,
        }
    }

    fn step_block() -> BlockFacts {
        BlockFacts {
            shape_empty: false,
            shape_top: 1.0,
            ..BlockFacts::default()
        }
    }

    #[test]
    fn the_attributes_are_reread_one_tick_in_twenty() {
        let mut mover = Mover::new(0.6, 0.25, 0.6);
        mover.refresh(1, 1.0, 0.5);
        mover.set_wanted([5.5, 64.0, 0.5], 1.0);
        assert_eq!(
            mover.tick(&flat(), |_| true).speed,
            0.25,
            "not the refreshed 0.5: tick 1 is too early (:58)"
        );
        mover.refresh(20, 1.0, 0.5);
        mover.set_wanted([5.5, 64.0, 0.5], 1.0);
        assert_eq!(
            mover.tick(&flat(), |_| true).speed,
            0.5,
            "tick 20 re-reads the attribute (:58)"
        );
    }

    #[test]
    fn the_step_height_is_reread_with_the_attribute() {
        let mut mover = Mover::new(0.5, 0.25, 0.6);
        mover.refresh(0, 1.0, 0.25);
        assert_eq!(mover.step_height(), 1.0);
    }

    #[test]
    fn the_turn_is_limited_to_ninety_degrees_a_tick() {
        assert_eq!(turn_towards(0.0, -90.0, ROTATION_STEP), -90.0);
        // A target behind the body: the turn is clamped to one step.
        assert_eq!(turn_towards(0.0, 170.0, ROTATION_STEP), 90.0);
        // Across the seam: 350° to 10° is twenty degrees the short way.
        assert_eq!(turn_towards(350.0, 10.0, 90.0), 370.0);
    }

    #[test]
    fn wrapping_takes_the_short_way_round() {
        assert_eq!(wrap_degrees(370.0), 10.0);
        assert_eq!(wrap_degrees(-370.0), -10.0);
        assert_eq!(wrap_degrees(180.0), -180.0);
        assert_eq!(wrap_degrees(-180.0), -180.0);
    }

    #[test]
    fn walking_east_turns_the_body_to_minus_ninety() {
        let mut mover = Mover::new(0.6, 0.25, 0.6);
        mover.set_wanted([5.5, 64.0, 0.5], 1.0);
        let motion = mover.tick(&flat(), |_| true);
        assert_eq!(motion.yaw, Some(-90.0), "atan2(0, 5) - 90 (:114)");
        assert_eq!(motion.speed, 0.25, "modifier x attribute (:116)");
        assert_eq!(
            motion.forward, None,
            "MOVE_TO never writes zza: the mob's AI owns the forward input"
        );
        assert!(!motion.jump, "flat ground");
    }

    #[test]
    fn a_wish_already_reached_writes_a_zero_forward() {
        let mut mover = Mover::new(0.6, 0.25, 0.6);
        mover.set_wanted([0.5, 64.0, 0.5], 1.0);
        let motion = mover.tick(&flat(), |_| true);
        assert_eq!(motion.forward, Some(0.0), ":110-111");
        assert_eq!(motion.yaw, None, "and nothing turns");
        assert_eq!(motion.operation, Operation::Wait);
        assert_eq!(mover.operation(), Operation::Wait);
    }

    #[test]
    fn a_step_higher_than_the_step_height_makes_the_body_jump() {
        let mut mover = Mover::new(0.5, 0.25, 0.6);
        mover.set_wanted([0.5, 65.0, 0.5], 1.0);
        let motion = mover.tick(&flat(), |_| true);
        assert!(motion.jump, ":133 (yDif > stepHeight)");
        assert_eq!(motion.operation, Operation::Jumping);
        assert_eq!(mover.jumping(), 0, "the counter starts at zero (:139)");
    }

    #[test]
    fn a_step_within_the_step_height_does_not() {
        let mut mover = Mover::new(0.6, 0.25, 0.6);
        mover.set_wanted([0.5, 64.5, 0.5], 1.0);
        assert!(!mover.tick(&flat(), |_| true).jump, "0.5 is not > 0.6 (:133)");
    }

    #[test]
    fn a_body_off_the_ground_jumps_at_any_rise() {
        let mut mover = Mover::new(0.6, 0.25, 0.6);
        mover.set_wanted([0.5, 64.2, 0.5], 1.0);
        let air = Around {
            on_ground: false,
            ..flat()
        };
        assert!(mover.tick(&air, |_| true).jump, "yDif > 0 && !onGround (:133)");
    }

    #[test]
    fn a_far_away_wish_never_jumps() {
        // The lateral condition `xDif² + zDif² < max(1, width)` refuses a jump
        // for a target far to the side (:133).
        let mut mover = Mover::new(1.0, 0.25, 0.6);
        mover.set_wanted([4.5, 66.0, 0.5], 1.0);
        assert!(!mover.tick(&flat(), |_| true).jump);
    }

    #[test]
    fn a_block_in_the_body_s_cell_makes_it_jump_out() {
        let mut mover = Mover::new(0.6, 0.25, 0.6);
        mover.set_wanted([0.5, 64.0, 2.5], 1.0);
        let mut around = flat();
        around.feet = step_block();
        assert!(mover.tick(&around, |_| true).jump, ":134-136");
    }

    #[test]
    fn a_door_a_fence_or_a_gate_is_not_jumped_into() {
        for feet in [
            BlockFacts {
                door_or_gate: true,
                ..step_block()
            },
            BlockFacts {
                fence_or_wall: true,
                ..step_block()
            },
        ] {
            let mut mover = Mover::new(0.6, 0.25, 0.6);
            mover.set_wanted([0.5, 64.0, 2.5], 1.0);
            let mut around = flat();
            around.feet = feet;
            assert!(
                !mover.tick(&around, |_| true).jump,
                ":135-136 refuses doors, fences and fence gates"
            );
        }
    }

    #[test]
    fn a_body_in_a_ladder_never_jumps_even_to_climb_a_step() {
        let mut mover = Mover::new(0.5, 0.25, 0.6);
        mover.set_wanted([0.5, 65.0, 0.5], 1.0);
        let mut around = flat();
        around.ladder = true;
        assert!(
            !mover.tick(&around, |_| true).jump,
            "`&& !ladder` covers both arms of the disjunction (:137)"
        );
        // And it survives the shape arm too.
        let mut blocked = flat();
        blocked.ladder = true;
        blocked.feet = step_block();
        let mut mover = Mover::new(0.6, 0.25, 0.6);
        mover.set_wanted([0.5, 64.0, 2.5], 1.0);
        assert!(!mover.tick(&blocked, |_| true).jump);
    }

    #[test]
    fn a_jump_lasts_until_the_body_lands() {
        let mut mover = Mover::new(0.5, 0.25, 0.6);
        mover.set_wanted([0.5, 65.0, 0.5], 1.0);
        mover.tick(&flat(), |_| true);
        assert_eq!(mover.operation(), Operation::Jumping);

        let air = Around {
            on_ground: false,
            ..flat()
        };
        let flying = mover.tick(&air, |_| true);
        assert_eq!(flying.operation, Operation::Jumping, "still in the air");
        assert_eq!(mover.jumping(), 1);
        assert_eq!(flying.speed, 0.25, "the speed is kept (:147)");

        let landed = mover.tick(&flat(), |_| true);
        assert_eq!(landed.operation, Operation::Wait, "onGround ends it (:152)");
    }

    #[test]
    fn a_liquid_block_ends_a_jump() {
        let mut mover = Mover::new(0.5, 0.25, 0.6);
        mover.set_wanted([0.5, 65.0, 0.5], 1.0);
        mover.tick(&flat(), |_| true);
        let water = Around {
            on_ground: false,
            liquid_block: true,
            ..flat()
        };
        assert_eq!(
            mover.tick(&water, |_| true).operation,
            Operation::Wait,
            "blockstate.liquid() ends the jump (:152)"
        );
    }

    #[test]
    fn a_waterlogged_block_alone_does_not_end_a_jump() {
        let mut mover = Mover::new(0.5, 0.25, 0.6);
        mover.set_wanted([0.5, 65.0, 0.5], 1.0);
        mover.tick(&flat(), |_| true);
        let flooded = Around {
            on_ground: false,
            liquid: true,
            liquid_block: false,
            ..flat()
        };
        assert_eq!(
            mover.tick(&flooded, |_| true).operation,
            Operation::Jumping,
            "a non-empty fluid state is :120's question, not :152's"
        );
    }

    #[test]
    fn a_new_wish_interrupts_a_jump_but_the_same_one_does_not() {
        let mut mover = Mover::new(0.5, 0.25, 0.6);
        mover.set_wanted([0.5, 65.0, 0.5], 1.0);
        mover.tick(&flat(), |_| true);
        assert_eq!(mover.operation(), Operation::Jumping);
        mover.set_wanted([0.5, 65.0, 0.5], 1.0);
        assert_eq!(
            mover.operation(),
            Operation::Jumping,
            "the same wish leaves the jump alone (:167)"
        );
        mover.set_wanted([0.5, 65.0, 3.5], 1.0);
        assert_eq!(mover.operation(), Operation::MoveTo, "a different wish takes over");
    }

    #[test]
    fn a_jump_that_lasted_too_long_is_given_up_on() {
        let mut mover = Mover::new(0.5, 0.25, 0.6);
        mover.set_wanted([0.5, 65.0, 0.5], 1.0);
        mover.tick(&flat(), |_| true);
        let air = Around {
            on_ground: false,
            ..flat()
        };
        for _ in 0..JUMPING_PATIENCE {
            mover.tick(&air, |_| true);
        }
        assert_eq!(mover.jumping(), JUMPING_PATIENCE);
        mover.set_wanted([0.5, 65.0, 0.5], 1.0);
        assert_eq!(
            mover.operation(),
            Operation::Jumping,
            "20 ticks exactly is still inside (:167 is a strict >)"
        );
        mover.tick(&air, |_| true);
        mover.set_wanted([0.5, 65.0, 0.5], 1.0);
        assert_eq!(mover.operation(), Operation::MoveTo, "21 ticks is past it");
    }

    #[test]
    fn swimming_rises_instead_of_jumping() {
        let mut mover = Mover::new(0.6, 0.25, 0.6);
        mover.set_wanted([0.5, 65.5, 0.5], 1.0);
        let water = Around {
            liquid: true,
            water_above: true,
            ..flat()
        };
        let motion = mover.tick(&water, |_| true);
        assert!(!motion.jump, "a swimmer never jumps (:120-129 returns)");
        // 0.25 * ((1.5 + 0.3) / 1.5) * 0.1
        let expected = 0.25 * ((1.5 + WATER_BIAS) / 1.5) * WATER_RISE;
        match motion.rise {
            Some(rise) => assert!((rise - expected).abs() < 1e-9, "{rise} vs {expected}"),
            None => panic!("a climbing swimmer rises"),
        }
    }

    #[test]
    fn a_level_swimmer_writes_no_rise() {
        let mut mover = Mover::new(0.6, 0.25, 0.6);
        mover.set_wanted([5.5, 64.0, 0.5], 1.0);
        let water = Around {
            liquid: true,
            water_above: true,
            ..flat()
        };
        assert_eq!(
            mover.tick(&water, |_| true).rise,
            None,
            "yDif == 0 skips the write (:122)"
        );
    }

    #[test]
    fn a_waterlogged_feet_cell_without_water_above_is_not_swimming() {
        let mut mover = Mover::new(0.5, 0.25, 0.6);
        mover.set_wanted([0.5, 65.0, 0.5], 1.0);
        let flooded = Around {
            liquid: true,
            water_above: false,
            ..flat()
        };
        assert!(
            mover.tick(&flooded, |_| true).jump,
            "both halves of :120 are needed, so this is still a walk"
        );
    }

    #[test]
    fn a_strafe_writes_back_the_input_it_stored() {
        // `MovementHandler.java:77-78` scales a **local** pair for the rotation
        // only; `:97-98` writes the stored fields, so 0.3 stays 0.3. The old
        // expectation here (0.075) was the scaled local, which Java never
        // hands to the body.
        let mut mover = Mover::new(0.6, 0.25, 0.6);
        mover.strafe(0.3, 0.0);
        let motion = mover.tick(&flat(), |_| true);
        assert_eq!(motion.forward, Some(0.3), "setZza(strafeForwards) (:97)");
        assert_eq!(motion.right, Some(0.0), "setXxa(strafeRight) (:98)");
        assert_eq!(motion.operation, Operation::Wait, "strafe ends at WAIT (:99)");
    }

    #[test]
    fn a_unit_strafe_writes_back_a_unit() {
        // Same rule: a unit input is normalised to the speed for the rotation
        // (`:77-78`) and then written raw (`:97`).
        let mut mover = Mover::new(0.6, 0.25, 0.6);
        mover.strafe(1.0, 0.0);
        assert_eq!(
            mover.tick(&flat(), |_| true).forward,
            Some(1.0),
            "setZza(strafeForwards) (:97)"
        );
    }

    #[test]
    fn a_strafe_into_a_refused_cell_goes_straight_ahead() {
        let mut mover = Mover::new(0.6, 0.25, 0.6);
        mover.strafe(0.0, 1.0);
        let motion = mover.tick(&flat(), |_| false);
        assert_eq!(motion.forward, Some(1.0), "forward is forced to 1 (:91)");
        assert_eq!(motion.right, Some(0.0), "and the sideways input to 0 (:92)");
        assert_eq!(motion.speed, 0.25, "at the attribute speed (:93)");
    }

    #[test]
    fn a_strafe_asks_about_the_cell_it_would_turn_into() {
        let mut mover = Mover::new(0.6, 0.25, 0.6);
        mover.strafe(1.0, 0.0);
        let asked = std::cell::Cell::new(None::<Pos>);
        mover.tick(&flat(), |pos| {
            asked.set(Some(pos));
            true
        });
        assert_eq!(
            asked.get(),
            Some([0, 64, 0]),
            "x + rot1 and z + rot2, floored (:86-88)"
        );
    }
}
