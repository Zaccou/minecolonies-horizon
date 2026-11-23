//! Navigation: how a citizen walks — the wish, the tick, and the three ways a
//! body is put back on its feet.
//!
//! **What this module is, next to the three that already exist.** A path is
//! found by [`crate::pathfinding`], asked for through the fourteen jobs of
//! [`crate::entity_pathfinding`], and aimed at through the proxy of
//! [`crate::pathfinding_proxy`]. None of those drives a body: this module is the
//! navigator around them — the admission rules a job passes, the speed it walks
//! at, the waypoint it aims for, the ladder it climbs, and the question an AI
//! asks every tick ("am I there yet?"). It plans nothing and searches nothing.
//!
//! Java reference: `core/entity/pathfinding/navigation/` — five files,
//! 2 836 lines. `PathingStuckHandler` (712) was already ported as
//! [`crate::entity_pathfinding::StuckHandler`], value for value, and is **not**
//! repeated here; what this module adds about being stuck is the two numbers the
//! navigator reads from it ([`STUCK_LEVEL`], and the check cadence in
//! [`Admission`]'s doc).
//!
//! | File | Question | Java |
//! | --- | --- | --- |
//! | `speed` | how fast, and when a factor is refused | `AbstractAdvancedPathNavigate:27`, `MinecoloniesAdvancedPathNavigate:55-58`, `:606-627` |
//! | `admit` | may this job start, and what does a finished one pause | `MinecoloniesAdvancedPathNavigate:273-354`, `:696-737`, `:1266-1277` |
//! | `follow` | which node is the body walking to, and how high to aim | `:1013-1107`, `:518-549` |
//! | `ladder` | how a body enters, climbs and leaves a ladder | `:744-883`, `:1030-1041` |
//! | `movement` | how a wish becomes a step: speed, turn, jump | `MovementHandler.java:56-171` |
//! | `reach` | has it arrived, is it on its way, or should it be sent | `EntityNavigationUtils.java:54-320` |
//!
//! **The tick, in Java's order.** `MinecoloniesAdvancedPathNavigate.tick`
//! (`:390-507`) is the one place all of this is called from, and the order is
//! not free:
//!
//! 1. every tenth tick, ask the stuck handler — it is what a body that is going
//!    nowhere answers (`:392-395`), and the goal it judges is
//!    [`Admission::safe_destination`] (`PathingStuckHandler.java:175`);
//! 2. run the pause clock down (`:398-401`);
//! 3. if a result is still computing, stop here (`:403-408`);
//! 4. if one just finished, hand the path over, learn the terrain and pause on a
//!    failure — [`Admission::after_calculation`] (`:409-414`, `:696-737`);
//! 5. if the path is over, forget the result after [`forget_after`]
//!    (`:416-435`);
//! 6. kill any vertical motion, then try the ladder — [`ladder_step`]
//!    (`:437-441`);
//! 7. one tick in twenty re-reads the road under the body — [`Speed::sample`]
//!    (`:443-453`);
//! 8. follow the path — [`Follower::step`] — and aim at the next node
//!    (`:474-506`).
//!
//! The rails branch (`:461-464`, `:903-1010`) sits between 7 and 8 and is
//! refused; see below.
//!
//! **Where the neighbouring modules take over**, so that nothing here repeats
//! them:
//!
//! - the path a [`Follower`] walks is [`crate::pathfinding::Path`], planned by
//!   [`crate::pathfinding::plan`] and asked for through
//!   [`crate::entity_pathfinding::Job`]; the engine follows it after
//!   `mob_move_to_path` (`host/mobs.rs:338`);
//! - the stuck escalation is [`crate::entity_pathfinding::StuckHandler`] —
//!   [`is_stuck`] reads its level, and its `Action::Complete { teleport }` lands
//!   on [`crate::pathfinding_proxy::find_around`] with Java's radii
//!   (`BlockPosUtil.findAround(world, desired, 10, 10, …)`,
//!   `PathingStuckHandler.java:289`);
//! - the target a body is walked to, and the chain of colony points it hops
//!   through, are [`crate::pathfinding_proxy::Proxy`] and
//!   [`crate::pathfinding_proxy::ColonyFacts`]; [`walk_to_pos`] only answers
//!   whether the body is there yet;
//! - the terrain feedback of [`Admission::heuristic`] is the number
//!   `AbstractPathJob` reads as `heuristicMod = 1 + navigator.getAvgHeuristicModifier()`
//!   (`AbstractPathJob.java:203-205`), and
//!   [`crate::entity_pathfinding::HEURISTIC_MODIFIER`] is `2.0` — which is
//!   exactly that expression at rest, `1 + 1`.
//!
//! **What this module refuses, and why.**
//!
//! - **Rails and minecarts** (`handleRails`, `:903-1010`; 108 lines). A minecart
//!   path needs `BaseRailBlock`'s shape and a `MinecoloniesMinecart` entity the
//!   SDK has no constructor for; [`crate::pathfinding`] refuses rail nodes for
//!   the same reason. Named in `MANQUANT.md` §4.
//! - **The chunk cache** (`CachedChunk`, `world/`): a snapshot a job may read
//!   off-thread. The caller supplies a `WorldView` instead, exactly as
//!   [`crate::pathfinding`] does.
//! - **Path debugging** (`PathfindingUtils.trackingMap`, `:734`, `:1311-1314`):
//!   a network message per reached node, for a viewer this port has not built.
//! - **Discarding a body** (`ourEntity.discard()`, `:298`) and the pose reset
//!   (`:283-286`): both are returned as flags ([`Refusal::UnloadedTwice`],
//!   [`Admit::reset_pose`]) rather than performed, because this module writes
//!   nothing — which is what lets every rule in it be tested with no game.
//!
//! **One divergence, stated.** Java stores a job's speed factor before it checks
//! it (`:342` then `:344`), so a refused job leaves the navigator at 5× until the
//! next one. [`Admission::admit`] refuses without storing, because the guard
//! exists to keep such a factor from moving a body.
//!
//! **No host call anywhere in this module**, like `pathfinding`,
//! `entity_pathfinding` and `pathfinding_proxy`: it carries rules and values,
//! and the caller supplies the body ([`Body`], [`Around`]), the block facts
//! ([`Cell`], `classify::BlockFacts`), the world's answers and the ladder's
//! facing. That is why a citizen's walk can be checked on the host target with no
//! game, no wasm and no prepared resources.

mod admit;
mod follow;
mod ladder;
mod movement;
mod reach;
mod speed;

pub use admit::{
    Admit, Admission, Calculated, Cells, Demand, FAILURE_PAUSE, FAILURE_STEP, HEURISTIC_MIN_NODES,
    HEURISTIC_START, HEURISTIC_STEP, HEURISTIC_WINDOW, MAX_PAUSE, MAX_WALK_DISTANCE,
    NODE_LIMIT_EXTRA, Outcome, OVERLONG_PAUSE, Refusal, STUCK_LEVEL, TICKS_PER_SECOND,
    TOO_FAR_PAUSE, forget_after, is_stuck,
};
pub use follow::{
    Body, Cell, FALL_BEHIND, Follower, Ground, LOOK_AHEAD, MAX_WAYPOINT_DISTANCE, MIN_Y_DISTANCE,
    REGAIN_DISTANCE, Step, WAYPOINT_MAX_Y, WAYPOINT_Y_PENALTY, centre, reached, smart_ground_y,
};
pub use ladder::{
    Bottom, CLIMB_SPEED, CLIMB_WINDOW, DESCEND_SPEED, ENTER_OFFSET, ENTER_SPEED, ENTER_WINDOW,
    Facing, LADDER_HOLD, LADDER_SHOVE, LadderAction, LadderStep, Mount, Scene, bottom_hold,
};
pub use ladder::step as ladder_step;
pub use movement::{
    Around, DEAD_ZONE_SQUARED, JUMPING_PATIENCE, Motion, Mover, Operation, REFRESH_PERIOD,
    ROTATION_STEP, STRAFE_MIN, WATER_BIAS, WATER_RISE, jump_rule, turn_towards, wrap_degrees,
};
pub use reach::{
    BUILDING_REACH_DIST, CLOSE_DISTANCE, REACHED_DIST, Running, TREE_RANGE_FACTOR, Verdict, Walk,
    WORK_IN_BUILDING_DIST, Where, building_centre, tree_start, walk_away_from,
    walk_close_to_x_near_y, walk_to_building, walk_to_random_around, walk_to_random_pos, walk_to_pos,
};
pub use speed::{
    BadSpeed, DEFAULT_SWIM_FACTOR, DEFAULT_WALK_FACTOR, MAX_SPEED_ALLOWED, MIN_SPEED_ALLOWED,
    ON_PATH_PERIOD, ON_PATH_SPEED_MULTIPLIER, SAFE_TURN_GAP, SAFE_TURN_SPEED, Speed, safe_turn,
};
