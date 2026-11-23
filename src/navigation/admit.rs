//! When a path job may start, and what a finished one costs the next.
//!
//! `setPathJob` (`MinecoloniesAdvancedPathNavigate.java:273-354`) is the one
//! door every job goes through, and it is mostly guards. Five of them, in
//! Java's order:
//!
//! | # | Guard | Java |
//! | --- | --- | --- |
//! | 1 | a paused navigator starts nothing | `:278-281` |
//! | 2 | a body is put back in its standing pose | `:283-286` |
//! | 3 | a job into a second unloaded cell discards the body | `:291-300` |
//! | 4 | a walk of more than 900 blocks is not attempted | `:310-333` |
//! | 5 | a factor outside `[0.1, 2]` is refused | `:344-348` |
//!
//! and one assignment that is not a guard: the job's destination becomes the
//! navigator's **safe destination** (`:337-340`), which is the goal the stuck
//! handler reads ([`Admission::safe_destination`]).
//!
//! **Two pauses, and they are not the same pause.** The field `pauseTicks`
//! (`:96`) is set three ways: [`Admission::pause`] is `setPauseTicks`
//! (`:1266-1277`), which **caps at `TICKS_SECOND * 120 = 2 400` and falls back
//! to 50**; the too-far guard writes `20 * 300 = 6 000` **straight onto the
//! field** (`:330`) and therefore goes past that cap; and a failed calculation
//! writes `pauseTickBackupAmount`, which grows by ten on every failure in a row
//! and gains fifty more when it hit the node ceiling (`:716-729`). A port that
//! funnelled all three through one setter would cut the 6 000 to 50 and change
//! how long a citizen stands still after asking for the moon.
//!
//! **The divergence: Java stores the speed before checking it.** `:342`
//! assigns `walkSpeedFactor = speedFactor`, and `:344` refuses the job if the
//! factor is out of range — so a refused job leaves the navigator at 5× until
//! the next job overwrites it. The port checks first and stores nothing,
//! because the guard exists precisely to keep such a factor from moving a body
//! (said again in `mod.rs`).

use crate::entity_pathfinding::sq;
use crate::pathfinding::{MAX_NODES, Pos, at};

use super::speed::{BadSpeed, Speed};

/// A second of game time: `Constants.TICKS_SECOND = 20`
/// (`Constants.java:21`).
pub const TICKS_PER_SECOND: i32 = 20;

/// The longest pause `setPauseTicks` accepts before it gives up on the caller:
/// `TICKS_SECOND * 120` (`:1268`).
pub const MAX_PAUSE: i32 = TICKS_PER_SECOND * 120;

/// What an over-long pause becomes: `this.pauseTicks = 50` (`:1271`).
pub const OVERLONG_PAUSE: i32 = 50;

/// The longest walk a job may ask for, in blocks: `distSqr > 900 * 900`
/// (`:310`).
pub const MAX_WALK_DISTANCE: f64 = 900.0;

/// The pause a too-far job leaves behind: `pauseTicks = 20 * 300` (`:330`) —
/// five minutes, and note it is written to the field, not through
/// [`Admission::pause`].
pub const TOO_FAR_PAUSE: i32 = 20 * 300;

/// The pause a first failure leaves behind: `pauseTickBackupAmount = 10`
/// (`:101`).
pub const FAILURE_PAUSE: i32 = 10;

/// How much longer each failure in a row pauses: `pauseTickBackupAmount += 10`
/// (`:719`).
pub const FAILURE_STEP: i32 = 10;

/// What hitting the node ceiling adds: `pauseTicks += 50` (`:721-724`).
pub const NODE_LIMIT_EXTRA: i32 = 50;

/// The stuck level at which `isStuck` answers true:
/// `stuckHandler.getStuckLevel() >= 3` (`:1294`).
pub const STUCK_LEVEL: i32 = 3;

/// The shortest path the terrain feedback learns from: `getPathLength() > 2`
/// (`:709`).
pub const HEURISTIC_MIN_NODES: usize = 3;

/// The length at which a path is "typical": `pathLength / 30.0` (`:711`).
pub const HEURISTIC_STEP: f64 = 30.0;

/// The sample window: `50 / factor` (`:712-713`).
pub const HEURISTIC_WINDOW: f64 = 50.0;

/// The starting average heuristic: `heuristicAvg = 1` (`:91`).
pub const HEURISTIC_START: f64 = 1.0;

/// How long a finished result is kept before a caller that forgot it gets it
/// dropped: `TICKS_SECOND * 20 + pauseTickBackupAmount` (`:423`), as a function
/// of the backup amount.
pub const fn forget_after(backup: i32) -> i32 {
    TICKS_PER_SECOND * 20 + backup
}

/// Whether the body counts as stuck — `isStuck`, `:1294`, asked with the
/// handler's level.
pub const fn is_stuck(level: i32) -> bool {
    level >= STUCK_LEVEL
}

/// One job, as the admission rules read it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Demand {
    /// Where the body is: `job.getStart()` (`:310`).
    pub start: Pos,
    /// Where it is asked to go, `None` when Java passes `null` (`walkToTree`,
    /// `:1191`, and the guard at `:308`).
    pub destination: Option<Pos>,
    /// `speedFactor` (`:342`).
    pub speed: f64,
    /// `ourEntity.getPose() == Pose.STANDING` (`:283`).
    pub standing: bool,
    /// `citizen.getCitizenData().getHomePosition()` (`:322`): where a body that
    /// asked for too long a walk is sent. `None` for a mob that has no home —
    /// Java moves it onto the destination instead (`:327`).
    pub home: Option<Pos>,
    /// `safeDestination` (`:337-340`): whether the destination becomes the
    /// navigator's *safe* one — the cell the stuck handler reads as the place the
    /// body is trying to reach (`PathingStuckHandler.java:175`). A walk-away job
    /// passes false (`EntityNavigationUtils.java:208`), a walk-to passes what
    /// its caller asked for.
    pub safe_destination: bool,
}

impl Demand {
    /// A job to walk to `destination` at the ordinary speed, as a safe
    /// destination: what `walkToPos(…, true)` becomes.
    pub const fn to(start: Pos, destination: Pos) -> Demand {
        Demand {
            start,
            destination: Some(destination),
            speed: 1.0,
            standing: true,
            home: None,
            safe_destination: true,
        }
    }

    /// A job with no destination, Java's `dest == null` (`:1191`).
    pub const fn no_destination(start: Pos) -> Demand {
        Demand {
            start,
            destination: None,
            speed: 1.0,
            standing: true,
            home: None,
            safe_destination: true,
        }
    }
}

/// What the world answers about the cells a job names — the two reads behind
/// the unloaded guard (`:291-292`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cells {
    /// `WorldUtil.isBlockLoaded(level, dest)` for the cell this job asks for.
    pub destination_loaded: bool,
    /// The same read for the destination of the job already running, and
    /// whether that job has one at all (`pathResult.getJob() instanceof
    /// IDestinationPathJob`, `:291`).
    pub previous_loaded: Option<bool>,
}

impl Cells {
    /// A tick where nothing is unloaded: both questions answered `true`.
    pub const LOADED: Cells = Cells {
        destination_loaded: true,
        previous_loaded: Some(true),
    };
}

/// Why a job did not start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Refusal {
    /// The navigator is paused, for this many ticks (`:278-281`).
    Paused { ticks: i32 },
    /// The walk is longer than [`MAX_WALK_DISTANCE`], in blocks (`:310-317`).
    /// `send_to` is where the body is put instead — its home when it has one,
    /// the destination otherwise, and nothing for the origin (`:318-328`).
    TooFar {
        blocks: f64,
        send_to: Option<Pos>,
    },
    /// The destination is unloaded, and the job already running was aimed into
    /// an unloaded cell too: Java **discards the body** rather than stand still
    /// in a chunk nobody can load (`:291-300`).
    UnloadedTwice,
    /// The factor is outside `[0.1, 2]` (`:344-348`).
    BadSpeed(BadSpeed),
}

impl Refusal {
    /// The name this refusal is written under in a report.
    pub const fn name(self) -> &'static str {
        match self {
            Refusal::Paused { .. } => "paused",
            Refusal::TooFar { .. } => "too far",
            Refusal::UnloadedTwice => "destination unloaded twice",
            Refusal::BadSpeed(bad) => bad.name(),
        }
    }
}

/// Whether the job starts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    /// Start it.
    Go,
    /// Do not start it, and why.
    Refused(Refusal),
}

/// The answer of the admission rules, plus the one side effect Java performs
/// before it decides anything else.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Admit {
    /// `ourEntity.setPose(Pose.STANDING)` (`:283-286`): true whenever the pause
    /// guard let the call through, **whether or not the job then starts** —
    /// Java resets the pose before it looks at the destination.
    pub reset_pose: bool,
    /// Whether a job may start.
    pub outcome: Outcome,
}

impl Admit {
    /// Whether the job may start.
    pub const fn starts(&self) -> bool {
        matches!(self.outcome, Outcome::Go)
    }

    /// The refusal, when there is one.
    pub const fn refusal(&self) -> Option<Refusal> {
        match self.outcome {
            Outcome::Go => None,
            Outcome::Refused(refusal) => Some(refusal),
        }
    }
}

/// A finished calculation, as `processCompletedCalculationResult`
/// (`:696-737`) reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Calculated {
    /// `pathResult.hasPath()` / `failedToReachDestination()` — true when the
    /// search reached what it aimed at.
    pub reached: bool,
    /// `pathResult.searchedNodes` (`:68`), for the node-ceiling surcharge.
    pub nodes: u32,
    /// `pathResult.getPathLength()` (`:709`).
    pub path_len: usize,
    /// `pathResult.costPerDist` (`:709`): the path's cost per block, `1` when
    /// it is a plain walk.
    pub cost_per_distance: f64,
}

/// The navigator's own memory: the pause, the growing backup, the terrain
/// feedback, and the safe destination (`:96-101`, `:91`, `:70`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Admission {
    paused: i32,
    backup: i32,
    heuristic: f64,
    safe: Option<Pos>,
}

impl Default for Admission {
    /// A navigator that has just been made: nothing paused, the first failure
    /// costing [`FAILURE_PAUSE`], the heuristic at one, no safe destination
    /// (`:96-101`, `:91`, `:71`).
    fn default() -> Admission {
        Admission {
            paused: 0,
            backup: FAILURE_PAUSE,
            heuristic: HEURISTIC_START,
            safe: None,
        }
    }
}

impl Admission {
    /// A navigator ready to take its first job.
    pub fn new() -> Admission {
        Admission::default()
    }

    /// How long the navigator still refuses work, in ticks (`:96`).
    pub const fn paused(&self) -> i32 {
        self.paused
    }

    /// What the next failure in a row would pause for (`:101`).
    pub const fn backup(&self) -> i32 {
        self.backup
    }

    /// The average heuristic the terrain taught this navigator
    /// (`getAvgHeuristicModifier`, `:1260-1263`).
    pub const fn heuristic(&self) -> f64 {
        self.heuristic
    }

    /// `getSafeDestination` (`:1231-1234`): the cell the body is trying to
    /// reach, or `None` for Java's `BlockPos.ZERO`.
    ///
    /// **This is the stuck handler's goal.** `checkStuck` reads it to measure a
    /// timeout and to teleport (`PathingStuckHandler.java:175-186`), so a
    /// navigator that never sets it can never be un-stuck by teleport — the
    /// `Tick::destination` of [`crate::entity_pathfinding::StuckHandler`] is
    /// this value.
    pub const fn safe_destination(&self) -> Option<Pos> {
        self.safe
    }

    /// `setSafeDestinationPos` (`:1237-1240`): a caller that decides the goal
    /// itself, as the unstuck handler does before it walks a body away.
    pub fn set_safe_destination(&mut self, pos: Option<Pos>) {
        self.safe = pos;
    }

    /// `setPathJob`'s five guards, in Java's order (`:278-348`).
    ///
    /// **What it does not do**: cancel the job already running, and stop the
    /// navigation (`:302-306`). Java does both *after* the unloaded guard and
    /// before the distance guard, so a caller that gets [`Outcome::Go`] must
    /// cancel and stop before it plans; a caller that gets a refusal leaves the
    /// running job where it is. That split is the whole reason `reset_pose` is
    /// reported rather than performed: this module writes nothing.
    pub fn admit(&mut self, demand: &Demand, cells: &Cells) -> Admit {
        // 1. A paused navigator starts nothing (`:278-281`).
        if self.paused > 0 {
            return Admit {
                reset_pose: false,
                outcome: Outcome::Refused(Refusal::Paused { ticks: self.paused }),
            };
        }

        // 2. Back on its feet (`:283-286`).
        let reset_pose = !demand.standing;

        // 3. A second unloaded destination (`:288-305`).
        if demand.destination.is_some()
            && !cells.destination_loaded
            && cells.previous_loaded == Some(false)
        {
            return Admit {
                reset_pose,
                outcome: Outcome::Refused(Refusal::UnloadedTwice),
            };
        }

        // 4. The 900-block ceiling (`:310-333`).
        if let Some(destination) = demand.destination {
            let square = sq(demand.start, destination);
            let ceiling = (MAX_WALK_DISTANCE * MAX_WALK_DISTANCE) as i64;
            if square > ceiling {
                let blocks = (square as f64).sqrt();
                let send_to = if destination == at(0, 0, 0) {
                    // `if (!dest.equals(BlockPos.ZERO))` (`:318`): the origin is
                    // "no destination", so nobody is moved.
                    None
                } else {
                    Some(demand.home.unwrap_or(destination))
                };
                self.paused = TOO_FAR_PAUSE;
                return Admit {
                    reset_pose,
                    outcome: Outcome::Refused(Refusal::TooFar { blocks, send_to }),
                };
            }
        }

        // `:335-340`: remember the goal the stuck handler will read. Java only
        // assigns when the job says it is safe, and keeps the previous one
        // otherwise (`if (safeDestination) safeDestinationPos = dest;`) — and it
        // does so **before** the speed check, so even a job refused for its speed
        // leaves its goal behind.
        if demand.safe_destination {
            self.safe = demand.destination;
        }

        // 5. The speed, checked before it is stored (`:342-348`).
        if let Err(bad) = Speed::check(demand.speed) {
            return Admit {
                reset_pose,
                outcome: Outcome::Refused(Refusal::BadSpeed(bad)),
            };
        }

        Admit {
            reset_pose,
            outcome: Outcome::Go,
        }
    }

    /// `stop` (`:1133-1152`): the navigator forgets its goal — `safeDestinationPos
    /// = BlockPos.ZERO` (`:1148`). The path result and the stuck timers are the
    /// caller's halves of the same method.
    pub fn stop(&mut self) {
        self.safe = None;
    }
    /// `processCompletedCalculationResult`'s two bookkeeping rules (`:709-729`),
    /// minus the `moveTo` at the end which is the caller's.
    ///
    /// The terrain feedback only learns from a path that is long enough to say
    /// something (`> 2` nodes) and whose price is not the plain walk's
    /// (`costPerDist != 1`). A failure pauses by the growing backup, with fifty
    /// ticks more when the search stopped on the node ceiling.
    ///
    /// Returns the pause it set, `None` when the job reached.
    pub fn after_calculation(&mut self, calculated: &Calculated) -> Option<i32> {
        if !calculated.reached {
            let pause = self.backup;
            self.backup += FAILURE_STEP;
            let extra = if calculated.nodes >= MAX_NODES {
                NODE_LIMIT_EXTRA
            } else {
                0
            };
            self.paused = pause + extra;
            return Some(self.paused);
        }

        if calculated.path_len >= HEURISTIC_MIN_NODES && calculated.cost_per_distance != 1.0 {
            let factor = 1.0 + calculated.path_len as f64 / HEURISTIC_STEP;
            let window = HEURISTIC_WINDOW / factor;
            self.heuristic -= self.heuristic / window;
            self.heuristic += calculated.cost_per_distance / window;
        }
        self.backup = FAILURE_PAUSE;
        None
    }

    /// `setPauseTicks` (`:1266-1277`): a pause longer than [`MAX_PAUSE`] is not
    /// honoured, it becomes [`OVERLONG_PAUSE`].
    ///
    /// This is **not** the door the too-far guard uses: that one writes
    /// [`TOO_FAR_PAUSE`] onto the field directly (`:330`) and is allowed past
    /// this cap.
    pub fn pause(&mut self, ticks: i32) {
        self.paused = if ticks > MAX_PAUSE { OVERLONG_PAUSE } else { ticks };
    }

    /// One tick of the pause clock: `if (pauseTicks > 0) pauseTicks--`
    /// (`:398-401`).
    pub fn tick(&mut self) {
        if self.paused > 0 {
            self.paused -= 1;
        }
    }

    /// `setPauseTicks(0)` — the unstuck handler clears the pause before it walks
    /// the body away (`PathingStuckHandler.java:382`).
    pub fn clear_pause(&mut self) {
        self.paused = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demand(start: Pos, destination: Pos) -> Demand {
        Demand::to(start, destination)
    }

    #[test]
    fn a_fresh_navigator_takes_its_first_job() {
        let mut admission = Admission::new();
        let admit = admission.admit(&demand(at(0, 64, 0), at(5, 64, 0)), &Cells::LOADED);
        assert_eq!(
            admit,
            Admit {
                reset_pose: false,
                outcome: Outcome::Go
            }
        );
        assert!(admit.starts() && admit.refusal().is_none());
        assert_eq!(admission.paused(), 0);
        assert_eq!(admission.backup(), FAILURE_PAUSE, ":101");
    }

    #[test]
    fn a_body_lying_down_is_put_back_on_its_feet() {
        let mut admission = Admission::new();
        let mut ask = demand(at(0, 64, 0), at(5, 64, 0));
        ask.standing = false;
        let admit = admission.admit(&ask, &Cells::LOADED);
        assert!(admit.reset_pose, "setPose(STANDING) (:283-286)");
        assert!(admit.starts());
    }

    #[test]
    fn a_paused_navigator_starts_nothing_and_touches_nothing() {
        let mut admission = Admission::new();
        admission.pause(40);
        let mut ask = demand(at(0, 64, 0), at(5, 64, 0));
        ask.standing = false;
        let admit = admission.admit(&ask, &Cells::LOADED);
        assert_eq!(admit.outcome, Outcome::Refused(Refusal::Paused { ticks: 40 }));
        assert!(
            !admit.reset_pose,
            "the pause guard is checked before the pose (:278 before :283)"
        );
        assert_eq!(Refusal::Paused { ticks: 40 }.name(), "paused");
    }

    #[test]
    fn the_pause_clock_runs_down_one_tick_at_a_time() {
        let mut admission = Admission::new();
        admission.pause(2);
        admission.tick();
        assert_eq!(admission.paused(), 1);
        admission.tick();
        assert_eq!(admission.paused(), 0);
        admission.tick();
        assert_eq!(admission.paused(), 0, "and stops at zero");
        assert!(admission.admit(&demand(at(0, 64, 0), at(1, 64, 0)), &Cells::LOADED).starts());
    }

    #[test]
    fn a_nine_hundred_block_walk_is_allowed_and_a_longer_one_is_not() {
        let mut admission = Admission::new();
        assert!(
            admission
                .admit(&demand(at(0, 64, 0), at(900, 64, 0)), &Cells::LOADED)
                .starts(),
            "900 exactly is not *greater* than 900 (:310)"
        );
        let mut longer = Admission::new();
        let admit = longer.admit(&demand(at(0, 64, 0), at(901, 64, 0)), &Cells::LOADED);
        match admit.outcome {
            Outcome::Refused(Refusal::TooFar { blocks, send_to }) => {
                assert!((blocks - 901.0).abs() < 1e-9, ":314 takes the root");
                assert_eq!(send_to, Some(at(901, 64, 0)), "no home: the destination");
            }
            other => panic!("expected a too-far refusal, got {other:?}"),
        }
        assert_eq!(
            longer.paused(),
            TOO_FAR_PAUSE,
            ":330 writes 6 000 onto the field"
        );
    }

    #[test]
    fn a_too_far_citizen_is_sent_home() {
        let mut admission = Admission::new();
        let mut ask = demand(at(0, 64, 0), at(0, 64, 2000));
        ask.home = Some(at(12, 70, -4));
        match admission.admit(&ask, &Cells::LOADED).outcome {
            Outcome::Refused(Refusal::TooFar { send_to, .. }) => {
                assert_eq!(send_to, Some(at(12, 70, -4)), ":320-324 send it home");
            }
            other => panic!("expected too far, got {other:?}"),
        }
    }

    #[test]
    fn a_too_far_job_into_the_origin_moves_nobody() {
        let mut admission = Admission::new();
        // The origin is Java's "no destination", so the guard still pauses but
        // the body stays where it is (`:318`).
        match admission
            .admit(&demand(at(0, 64, 0), at(0, 0, 0)), &Cells::LOADED)
            .outcome
        {
            // `(0,0,0)` is only 64 blocks away here: the guard does not fire.
            Outcome::Go => {}
            other => panic!("64 blocks is not too far, got {other:?}"),
        }
        let mut far = Admission::new();
        match far
            .admit(&demand(at(0, 64, 2000), at(0, 0, 0)), &Cells::LOADED)
            .outcome
        {
            Outcome::Refused(Refusal::TooFar { send_to, .. }) => {
                assert_eq!(send_to, None, "BlockPos.ZERO is not a place to put a body");
            }
            other => panic!("expected too far, got {other:?}"),
        }
        assert_eq!(far.paused(), TOO_FAR_PAUSE);
    }

    #[test]
    fn the_too_far_pause_ignores_the_cap_that_a_plain_pause_obeys() {
        let mut capped = Admission::new();
        capped.pause(TOO_FAR_PAUSE);
        assert_eq!(
            capped.paused(),
            OVERLONG_PAUSE,
            "6 000 through setPauseTicks is cut to 50 (:1268-1271)"
        );
        let mut guard = Admission::new();
        guard.admit(&demand(at(0, 64, 0), at(0, 64, 1000)), &Cells::LOADED);
        assert_eq!(
            guard.paused(),
            TOO_FAR_PAUSE,
            "but :330 writes the field and passes"
        );
    }

    #[test]
    fn a_pause_of_two_minutes_exactly_is_still_honoured() {
        let mut admission = Admission::new();
        admission.pause(MAX_PAUSE);
        assert_eq!(admission.paused(), MAX_PAUSE, "> MAX_PAUSE refuses (:1268)");
        admission.pause(MAX_PAUSE + 1);
        assert_eq!(admission.paused(), OVERLONG_PAUSE);
    }

    #[test]
    fn a_bad_speed_is_refused_and_nothing_is_stored() {
        let mut admission = Admission::new();
        let mut ask = demand(at(0, 64, 0), at(5, 64, 0));
        ask.speed = 5.0;
        assert_eq!(
            admission.admit(&ask, &Cells::LOADED).outcome,
            Outcome::Refused(Refusal::BadSpeed(BadSpeed::TooFast(5.0)))
        );
        ask.speed = 0.0;
        assert_eq!(
            admission.admit(&ask, &Cells::LOADED).outcome,
            Outcome::Refused(Refusal::BadSpeed(BadSpeed::TooSlow(0.0)))
        );
        assert_eq!(admission.paused(), 0, "a bad speed pauses nothing");
    }

    #[test]
    fn a_job_without_a_destination_skips_the_distance_guard() {
        // `walkToTree` passes `null` (`:1191`) and `:308` guards on it.
        let mut admission = Admission::new();
        let mut ask = Demand::no_destination(at(0, 64, 0));
        ask.speed = 1.0;
        assert!(admission.admit(&ask, &Cells::LOADED).starts());
    }

    #[test]
    fn an_unloaded_destination_is_only_fatal_the_second_time() {
        let mut admission = Admission::new();
        let ask = demand(at(0, 64, 0), at(5, 64, 0));
        let once = Cells {
            destination_loaded: false,
            previous_loaded: Some(true),
        };
        assert!(admission.admit(&ask, &once).starts(), "the body still tries");
        let twice = Cells {
            destination_loaded: false,
            previous_loaded: Some(false),
        };
        assert_eq!(
            admission.admit(&ask, &twice).outcome,
            Outcome::Refused(Refusal::UnloadedTwice),
            ":291-300 discards the body"
        );
        let no_previous = Cells {
            destination_loaded: false,
            previous_loaded: None,
        };
        assert!(
            admission.admit(&ask, &no_previous).starts(),
            "a job with no destination says nothing about loading (:291)"
        );
    }

    #[test]
    fn each_failure_pauses_ten_ticks_longer_than_the_last() {
        let mut admission = Admission::new();
        let failed = Calculated {
            reached: false,
            nodes: 100,
            path_len: 0,
            cost_per_distance: 1.0,
        };
        assert_eq!(admission.after_calculation(&failed), Some(10), ":718");
        assert_eq!(admission.backup(), 20);
        assert_eq!(admission.after_calculation(&failed), Some(20));
        assert_eq!(admission.after_calculation(&failed), Some(30));
        assert_eq!(admission.backup(), 40);
    }

    #[test]
    fn a_search_that_hit_the_node_ceiling_pauses_fifty_ticks_more() {
        let mut admission = Admission::new();
        let exhausted = Calculated {
            reached: false,
            nodes: MAX_NODES,
            path_len: 0,
            cost_per_distance: 1.0,
        };
        assert_eq!(
            admission.after_calculation(&exhausted),
            Some(FAILURE_PAUSE + NODE_LIMIT_EXTRA),
            ":721-724"
        );
    }

    #[test]
    fn a_reaching_job_forgets_the_backup() {
        let mut admission = Admission::new();
        let failed = Calculated {
            reached: false,
            nodes: 0,
            path_len: 0,
            cost_per_distance: 1.0,
        };
        admission.after_calculation(&failed);
        admission.after_calculation(&failed);
        assert_eq!(admission.backup(), 30);
        let reached = Calculated {
            reached: true,
            nodes: 40,
            path_len: 5,
            cost_per_distance: 1.0,
        };
        assert_eq!(admission.after_calculation(&reached), None);
        assert_eq!(admission.backup(), FAILURE_PAUSE, ":728");
        assert_eq!(
            admission.paused(),
            20,
            "the pause a failure left is not cleared by a success: Java only \
             touches pauseTicks when it sets it (:306-354, :696-737)"
        );
    }

    #[test]
    fn a_long_expensive_path_teaches_the_heuristic() {
        let mut admission = Admission::new();
        assert_eq!(admission.heuristic(), 1.0, ":91");
        let mut expensive = Calculated {
            reached: true,
            nodes: 400,
            path_len: 30,
            cost_per_distance: 1.5,
        };
        admission.after_calculation(&expensive);
        // factor = 1 + 30/30 = 2, window = 50/2 = 25: 1 - 1/25 + 1.5/25.
        assert!((admission.heuristic() - 1.02).abs() < 1e-12, "{:?}", admission.heuristic());

        // A plain walk teaches nothing.
        let plain = Calculated {
            reached: true,
            nodes: 400,
            path_len: 30,
            cost_per_distance: 1.0,
        };
        admission.after_calculation(&plain);
        assert!((admission.heuristic() - 1.02).abs() < 1e-12, "costPerDist != 1 (:709)");

        // Nor does a two-node path.
        expensive.path_len = 2;
        admission.after_calculation(&expensive);
        assert!((admission.heuristic() - 1.02).abs() < 1e-12, "pathLength > 2 (:709)");
    }

    #[test]
    fn a_short_expensive_path_moves_the_average_further() {
        let mut admission = Admission::new();
        admission.after_calculation(&Calculated {
            reached: true,
            nodes: 10,
            path_len: 3,
            cost_per_distance: 2.0,
        });
        // factor = 1 + 3/30 = 1.1, window = 50/1.1 = 45.4545…
        let window = 50.0 / 1.1;
        let expected = 1.0 - 1.0 / window + 2.0 / window;
        assert!((admission.heuristic() - expected).abs() < 1e-12);
    }

    #[test]
    fn the_result_is_kept_for_four_hundred_ticks_plus_the_backup() {
        assert_eq!(forget_after(10), 410, "TICKS_SECOND * 20 + 10 (:423)");
        assert_eq!(forget_after(50), 450);
    }

    #[test]
    fn a_body_is_stuck_from_the_third_level() {
        assert!(!is_stuck(2), ":1294 wants >= 3");
        assert!(is_stuck(3));
        assert!(is_stuck(9));
    }

    #[test]
    fn the_safe_destination_is_the_one_the_stuck_handler_reads() {
        let mut admission = Admission::new();
        assert_eq!(admission.safe_destination(), None, "nothing asked yet");
        admission.admit(&demand(at(0, 64, 0), at(5, 64, 0)), &Cells::LOADED);
        assert_eq!(
            admission.safe_destination(),
            Some(at(5, 64, 0)),
            "a safe job sets the goal (:337-340)"
        );

        // A job that is not safe keeps the previous goal.
        let mut walk_away = demand(at(0, 64, 0), at(30, 64, 0));
        walk_away.safe_destination = false;
        admission.admit(&walk_away, &Cells::LOADED);
        assert_eq!(
            admission.safe_destination(),
            Some(at(5, 64, 0)),
            "walkAwayFrom passes false (EntityNavigationUtils.java:208)"
        );

        admission.stop();
        assert_eq!(admission.safe_destination(), None, "stop clears it (:1148)");
    }

    #[test]
    fn a_callers_own_goal_can_be_imposed() {
        let mut admission = Admission::new();
        admission.set_safe_destination(Some(at(1, 2, 3)));
        assert_eq!(
            admission.safe_destination(),
            Some(at(1, 2, 3)),
            "setSafeDestinationPos (:1237-1240)"
        );
    }

    #[test]
    fn a_refused_job_does_not_set_the_goal() {
        let mut admission = Admission::new();
        admission.admit(&demand(at(0, 64, 0), at(0, 64, 1000)), &Cells::LOADED);
        assert_eq!(
            admission.safe_destination(),
            None,
            "the too-far guard returns before :337"
        );
    }

    #[test]
    fn clearing_the_pause_lets_the_next_job_in() {
        let mut admission = Admission::new();
        admission.pause(TOO_FAR_PAUSE);
        assert_eq!(admission.paused(), OVERLONG_PAUSE);
        admission.clear_pause();
        assert!(
            admission
                .admit(&demand(at(0, 64, 0), at(2, 64, 0)), &Cells::LOADED)
                .starts(),
            "the unstuck handler walks away from a cleared pause (:382)"
        );
    }
}
