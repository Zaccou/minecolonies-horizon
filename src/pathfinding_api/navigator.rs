//! `IMinecoloniesNavigator` and `IDynamicHeuristicNavigator`: what a navigator
//! promises the caller who gives it work.
//!
//! Java reference: `api/entity/pathfinding/IMinecoloniesNavigator.java` (76
//! lines, eight members) and `IDynamicHeuristicNavigator.java` (12 lines, one
//! member). The rules behind them are already ported — [`crate::navigation`]
//! carries `setPathJob`'s five guards, the pause cap, the terrain feedback and
//! the safe destination; [`crate::entity_pathfinding`] carries the stuck ladder.
//! What did not exist is the thing a mod codes against: one object that answers
//! all of it. [`Installed`] is that object, and it copies no rule — every method
//! is a delegation, and the tests below check the *wiring*, not the arithmetic.
//!
//! | Java | Here | Where the rule lives |
//! | --- | --- | --- |
//! | `setPathJob(job, dest, speed, safe)` `:27-30` | [`Installed::admit_job`] (the job-taking form), [`Navigator::admit`] | `navigation::Admission::admit` (`:329`), five guards, four named refusals |
//! | `setPauseTicks(int)` `:63` | [`Navigator::pause_ticks`] | `Admission::pause` (`:440`), the `MAX_PAUSE` cap |
//! | `getSafeDestination()` `:49` | [`Navigator::safe_destination`] | `Admission::safe_destination` (`:311`) |
//! | `getStuckHandler()` `:70` | [`Navigator::check_stuck`] + [`Navigator::stuck_level`] + [`Installed::stuck`] | `entity_pathfinding::StuckHandler` |
//! | `getPathResult()` `:42` | **the caller's** | `crate::path_results::Progress` |
//! | `getOurEntity()` `:56` | **the caller's** | `pathfinding_proxy::Body` |
//! | `recalc()` `:35` | **refused, named** | `MANQUANT.md` §4 |
//! | `updateNodeReferences()` `:75` | **the follower's** | `navigation::follow` (`Follower` holds the index) |
//! | `getAvgHeuristicModifier()` `IDynamicHeuristicNavigator:11` | [`Navigator::avg_heuristic_modifier`] | `Admission::heuristic` (`:299`) |
//!
//! # `recalc()` is the one member with no place in this port
//!
//! Java's `recalc` does not plan anything: it marks the current result done so
//! the next tick replans (`MinecoloniesAdvancedPathNavigate.java:1155-1170`). The
//! port's contract is a *finished* path handed to the engine
//! (`arismoko/horizon#4443`): nothing here replans behind the engine's back, and
//! the result holder it would mark is [`crate::path_results`]', not the
//! navigator's. [`Navigator`] therefore has no `recalc`, and `MANQUANT.md` §4
//! says what a caller does instead (ask for a new job).
//!
//! # `stop()` is the one place where three things happen at once
//!
//! `MinecoloniesAdvancedPathNavigate.stop()` (`:1133-1152`) cancels the result,
//! drops the vehicle, clears the safe destination and resets the stuck timers.
//! [`Installed::stop`] performs the two halves that belong to this module and
//! returns the rest to the caller, exactly as `pathfinding_proxy` returns a
//! teleport as a [`Step`](crate::pathfinding_proxy::Step) instead of moving the
//! body. A test pins the consequence: after `stop()`, the navigator has no goal
//! and its ladder is back at [`crate::pathfinding_api::stuck::STARTING_LEVEL`].
//!
//! # The heuristic, and why `1 +` matters
//!
//! `AbstractPathJob` builds its estimate as
//! `heuristicMod = 1 + navigator.getAvgHeuristicModifier()`
//! (`AbstractPathJob.java:203-205`), so a fresh navigator (average `1`,
//! `:91`) gives `2` — which is exactly
//! [`crate::entity_pathfinding::HEURISTIC_MODIFIER`]. [`Navigator::heuristic_modifier`]
//! keeps that `1 +` in one place, and a test holds the two numbers together.

use crate::entity_pathfinding::{
    Action, StuckHandler as Ported, Tick, HEURISTIC_MODIFIER,
};
use crate::navigation::{Admission, Admit, Calculated, Cells, Demand};
use crate::pathfinding::Pos;
use crate::pathfinding_api::job::{PathJob, WalkJob};

/// A navigator, as the API declares it — `IMinecoloniesNavigator`
/// (`IMinecoloniesNavigator.java:14-76`), plus the one member of
/// `IDynamicHeuristicNavigator` (`:11`).
///
/// The four members that need a game object (`getOurEntity`), a path result
/// (`getPathResult`) or a re-plan (`recalc`, `updateNodeReferences`) are not
/// here; see the module doc and `MANQUANT.md` §4.
pub trait Navigator {
    /// The five admission guards, in Java's order — `setPathJob`
    /// (`IMinecoloniesNavigator.java:27-30` → `MinecoloniesAdvancedPathNavigate.java:278-348`).
    ///
    /// A refusal is named: paused, too far, unloaded twice, bad speed
    /// ([`crate::navigation::Refusal`]). A caller that gets a start must cancel
    /// whatever was running first; the guards do not.
    fn admit(&mut self, demand: &Demand, cells: &Cells) -> Admit;

    /// Pause the navigator for `ticks` — `setPauseTicks` (`:63`). A pause longer
    /// than two minutes becomes fifty ticks (`:1266-1277`).
    fn pause_ticks(&mut self, ticks: i32);

    /// How long it still refuses work, in ticks.
    fn paused(&self) -> i32;

    /// The cell the body is trying to reach — `getSafeDestination` (`:49`), the
    /// goal the stuck handler reads (`PathingStuckHandler.java:175`).
    fn safe_destination(&self) -> Option<Pos>;

    /// Set that cell directly — `setSafeDestinationPos`
    /// (`MinecoloniesAdvancedPathNavigate.java:1237-1240`), which the unstuck
    /// handler uses before it walks a body away.
    fn set_safe_destination(&mut self, pos: Option<Pos>);

    /// One look at the body — `getStuckHandler().checkStuck(navigator)`
    /// (`:70` → `:392-394`), every ten ticks.
    fn check_stuck(&mut self, tick: &Tick) -> Action;

    /// The stuck ladder's rung, `-5..=9` — `getStuckHandler().getStuckLevel()`
    /// (`:70`, `PathingStuckHandler.java:708-711`).
    fn stuck_level(&self) -> i32;

    /// Forget the goal and the stuck timers — `stop()` (`:1133-1152`), minus the
    /// result and the vehicle, which are the caller's.
    fn stop(&mut self);

    /// The average heuristic the terrain taught this navigator —
    /// `getAvgHeuristicModifier` (`IDynamicHeuristicNavigator.java:11`), `1` at
    /// rest (`MinecoloniesAdvancedPathNavigate.java:91`).
    fn avg_heuristic_modifier(&self) -> f64;

    /// Whether the navigator calls the body stuck: level `>= 3`
    /// (`MinecoloniesAdvancedPathNavigate.java:1296-1297`).
    fn is_stuck(&self) -> bool {
        crate::navigation::is_stuck(self.stuck_level())
    }

    /// The multiplier a job puts on its estimate —
    /// `1 + navigator.getAvgHeuristicModifier()` (`AbstractPathJob.java:203-205`).
    fn heuristic_modifier(&self) -> f64 {
        1.0 + self.avg_heuristic_modifier()
    }
}

/// A navigator and the stuck handler it installed, as one movable value.
///
/// Java's navigator holds exactly this pair as two fields — `pathResult` and
/// `stuckHandler` (`MinecoloniesAdvancedPathNavigate.java:60-61`) — plus the
/// entity. The port's value holds the two halves that carry no game object; the
/// result and the body stay with the caller.
#[derive(Clone, Debug, PartialEq)]
pub struct Installed {
    admission: Admission,
    stuck: Ported,
}

impl Installed {
    /// A navigator ready for its first job: nothing paused, the heuristic at one,
    /// no safe destination, and the handler a navigator really installs
    /// (`MinecoloniesAdvancedPathNavigate.java:159`:
    /// `withTakeDamageOnStuck(0.2f).withTeleportSteps(6).withTeleportOnFullStuck()`).
    pub fn new() -> Installed {
        Installed {
            admission: Admission::new(),
            stuck: Ported::for_a_navigator(),
        }
    }

    /// The same, with a handler the caller built — a raider's, a bare one, one
    /// that may break blocks (`registries::path_navigation::Profile`).
    pub fn with_stuck(stuck: Ported) -> Installed {
        Installed {
            admission: Admission::new(),
            stuck,
        }
    }

    /// The admission state alone, for a caller that wants the backup amount or
    /// the pause clock (`:96-101`).
    pub const fn admission(&self) -> &Admission {
        &self.admission
    }

    /// The handler itself — `getStuckHandler()` (`IMinecoloniesNavigator.java:70`).
    pub const fn stuck(&self) -> &Ported {
        &self.stuck
    }

    /// What a finished calculation teaches or costs —
    /// `processCompletedCalculationResult` (`MinecoloniesAdvancedPathNavigate.java:696-737`):
    /// the terrain feedback, the growing failure pause and the node-ceiling
    /// surcharge.
    pub fn after_calculation(&mut self, calculated: &Calculated) -> Option<i32> {
        self.admission.after_calculation(calculated)
    }

    /// One tick of the pause clock — `if (pauseTicks > 0) pauseTicks--`
    /// (`:398-401`).
    pub fn tick(&mut self) {
        self.admission.tick();
    }

    /// `setPathJob(job, dest, speed, safeDestination)`
    /// (`MinecoloniesAdvancedPathNavigate.java:273-278`), as `walkTo` calls it
    /// with a fresh `PathJobMoveToLocation`
    /// (`MinecoloniesAdvancedPathNavigate.java:552-562`): the job enters the
    /// navigator, and the demand is read off it — its start is
    /// `job.getStart()` (`:310`, [`PathJob::start`]). `dest` and the safe flag
    /// stay the caller's two arguments, because Java's are not the job's
    /// target: the guard AI passes `null` for `dest` and `true` for safe
    /// (`DruidCombatAI.java:219-221`).
    ///
    /// The five guards are [`Navigator::admit`]'s, unchanged. Starting the
    /// search is not done here: Java hands the job to the executor
    /// (`:348-349`), and the port's search is the caller's synchronous
    /// [`WalkJob::run`]. Two demand fields are the caller's facts and stay at
    /// [`Demand::to`]'s answers: `standing` is `true` (the pose reset
    /// [`Admit`] reports is the caller's half, and a body that is not standing
    /// goes through `admit` with its own demand) and `home` is `None`.
    pub fn admit_job(
        &mut self,
        job: &WalkJob,
        destination: Option<Pos>,
        speed: f64,
        safe_destination: bool,
        cells: &Cells,
    ) -> Admit {
        let demand = Demand {
            start: job.start(),
            destination,
            speed,
            standing: true,
            home: None,
            safe_destination,
        };
        self.admit(&demand, cells)
    }
}

impl Default for Installed {
    fn default() -> Installed {
        Installed::new()
    }
}

impl Navigator for Installed {
    fn admit(&mut self, demand: &Demand, cells: &Cells) -> Admit {
        self.admission.admit(demand, cells)
    }

    fn pause_ticks(&mut self, ticks: i32) {
        self.admission.pause(ticks);
    }

    fn paused(&self) -> i32 {
        self.admission.paused()
    }

    fn safe_destination(&self) -> Option<Pos> {
        self.admission.safe_destination()
    }

    fn set_safe_destination(&mut self, pos: Option<Pos>) {
        self.admission.set_safe_destination(pos);
    }

    fn check_stuck(&mut self, tick: &Tick) -> Action {
        self.stuck.tick(tick)
    }

    fn stuck_level(&self) -> i32 {
        self.stuck.level()
    }

    /// `:1148-1149`, in Java's order: the goal is cleared, then the timers. The
    /// pause is **not** touched — `stop()` writes no pause, and a navigator that
    /// was paused stays paused until the clock runs out or a caller clears it.
    fn stop(&mut self) {
        self.admission.stop();
        crate::pathfinding_api::stuck::StuckHandler::reset_global_stuck_timers(&mut self.stuck);
    }

    fn avg_heuristic_modifier(&self) -> f64 {
        self.admission.heuristic()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity_pathfinding::Action;
    use crate::navigation::{Outcome, Refusal, MAX_PAUSE, OVERLONG_PAUSE, TOO_FAR_PAUSE};
    use crate::pathfinding::at;

    #[test]
    fn a_fresh_navigator_takes_a_plain_walk() {
        let mut navigator = Installed::new();
        let admit = navigator.admit(&Demand::to(at(0, 64, 0), at(5, 64, 0)), &Cells::LOADED);
        assert!(admit.starts(), "setPathJob lets an ordinary job through");
        assert_eq!(admit.refusal(), None);
        assert_eq!(navigator.paused(), 0);
        assert_eq!(navigator.safe_destination(), Some(at(5, 64, 0)));
    }

    #[test]
    fn a_pause_past_two_minutes_becomes_fifty_ticks_and_blocks_the_next_job() {
        let mut navigator = Installed::new();
        navigator.pause_ticks(MAX_PAUSE + 1);
        assert_eq!(
            navigator.paused(),
            OVERLONG_PAUSE,
            "setPauseTicks caps at MAX_PAUSE (:1268-1271)"
        );
        let admit = navigator.admit(&Demand::to(at(0, 64, 0), at(5, 64, 0)), &Cells::LOADED);
        assert_eq!(
            admit.outcome,
            Outcome::Refused(Refusal::Paused {
                ticks: OVERLONG_PAUSE
            }),
            "and the pause guard is the first one asked (:278-281)"
        );
    }

    #[test]
    fn a_pause_of_zero_lets_the_job_through_again() {
        // The unstuck handler clears the pause before it walks a body away
        // (`PathingStuckHandler.java:382`).
        let mut navigator = Installed::new();
        navigator.pause_ticks(200);
        assert!(!navigator.admit(&Demand::to(at(0, 0, 0), at(1, 0, 0)), &Cells::LOADED).starts());
        navigator.pause_ticks(0);
        assert!(navigator.admit(&Demand::to(at(0, 0, 0), at(1, 0, 0)), &Cells::LOADED).starts());
    }

    #[test]
    fn a_paused_navigator_keeps_the_goal_it_had() {
        // The pause guard returns before the safe-destination assignment
        // (`:278-281` before `:335-340`).
        let mut navigator = Installed::new();
        navigator.admit(&Demand::to(at(0, 0, 0), at(5, 0, 0)), &Cells::LOADED);
        navigator.pause_ticks(100);
        navigator.admit(&Demand::to(at(0, 0, 0), at(9, 0, 0)), &Cells::LOADED);
        assert_eq!(
            navigator.safe_destination(),
            Some(at(5, 0, 0)),
            "a refused job must not move the goal"
        );
    }

    #[test]
    fn a_walk_too_far_is_refused_and_is_not_the_goal() {
        // `:310-333` returns before `:335-340`, so the goal stays where it was
        // and the navigator pauses for five minutes.
        let mut navigator = Installed::new();
        navigator.admit(&Demand::to(at(0, 0, 0), at(5, 0, 0)), &Cells::LOADED);
        let far = Demand::to(at(0, 64, 0), at(0, 64, 1000));
        let admit = navigator.admit(&far, &Cells::LOADED);
        assert!(matches!(admit.refusal(), Some(Refusal::TooFar { .. })));
        assert_eq!(navigator.paused(), TOO_FAR_PAUSE, ":330 writes 6000");
        assert_eq!(
            navigator.safe_destination(),
            Some(at(5, 0, 0)),
            "the refused destination never became the goal"
        );
    }

    #[test]
    fn a_job_that_does_not_ask_for_a_safe_destination_leaves_the_old_one() {
        // `if (safeDestination) safeDestinationPos = dest` (`:337-340`): a
        // walk-away passes false (`EntityNavigationUtils.java:208`).
        let mut navigator = Installed::new();
        navigator.admit(&Demand::to(at(0, 0, 0), at(5, 0, 0)), &Cells::LOADED);
        let mut away = Demand::to(at(0, 0, 0), at(3, 0, 0));
        away.safe_destination = false;
        assert!(navigator.admit(&away, &Cells::LOADED).starts());
        assert_eq!(navigator.safe_destination(), Some(at(5, 0, 0)));
    }

    #[test]
    fn stop_clears_the_goal_and_resets_the_stuck_ladder() {
        // `:1148-1149`: `safeDestinationPos = BlockPos.ZERO;`
        // `stuckHandler.resetGlobalStuckTimers();`
        let mut navigator = Installed::new();
        navigator.admit(&Demand::to(at(0, 0, 0), at(50, 0, 0)), &Cells::LOADED);
        let look = Tick {
            has_result: true,
            can_be_stuck: true,
            position: at(0, 0, 0),
            destination: navigator.safe_destination(),
            path: None,
            away_roll: 0.9,
            level_roll: 1,
            away_range: 25,
            ladder_coin: false,
        };
        for _ in 0..400 {
            navigator.check_stuck(&look);
            if navigator.stuck_level() >= 3 {
                break;
            }
        }
        assert!(navigator.is_stuck(), "the body counts as stuck first");

        navigator.stop();

        assert_eq!(navigator.safe_destination(), None, "the goal is cleared");
        assert_eq!(
            navigator.stuck_level(),
            crate::pathfinding_api::stuck::STARTING_LEVEL,
            "and the ladder is back at -5"
        );
        assert!(!navigator.is_stuck());
    }

    #[test]
    fn stop_does_not_clear_the_pause() {
        // `stop()` writes no pause (`:1133-1152`); a caller that wants one
        // cleared says so (`setPauseTicks(0)`).
        let mut navigator = Installed::new();
        navigator.pause_ticks(120);
        navigator.stop();
        assert_eq!(navigator.paused(), 120);
    }

    #[test]
    fn the_heuristic_starts_at_one_and_gives_java_s_two() {
        let navigator = Installed::new();
        assert_eq!(
            navigator.avg_heuristic_modifier(),
            1.0,
            "heuristicAvg = 1 (MinecoloniesAdvancedPathNavigate.java:91)"
        );
        assert_eq!(
            navigator.heuristic_modifier(),
            HEURISTIC_MODIFIER,
            "1 + 1 is the 2.0 every job starts with (AbstractPathJob.java:203-205)"
        );
        assert_eq!(HEURISTIC_MODIFIER, 2.0);
    }

    #[test]
    fn a_long_expensive_path_raises_the_modifier_the_job_will_use() {
        let mut navigator = Installed::new();
        let expensive = Calculated {
            reached: true,
            nodes: 100,
            path_len: 3,
            cost_per_distance: 2.0,
        };
        assert_eq!(navigator.after_calculation(&expensive), None, "it reached");
        let learned = navigator.avg_heuristic_modifier();
        assert!(learned > 1.0, "the terrain taught it {learned}");
        assert!(navigator.heuristic_modifier() > HEURISTIC_MODIFIER);
    }

    #[test]
    fn a_failed_job_pauses_through_the_trait_and_the_clock_runs_it_down() {
        let mut navigator = Installed::new();
        let failed = Calculated {
            reached: false,
            nodes: 100,
            path_len: 0,
            cost_per_distance: 1.0,
        };
        assert_eq!(navigator.after_calculation(&failed), Some(10));
        assert_eq!(navigator.paused(), 10);
        for _ in 0..10 {
            navigator.tick();
        }
        assert_eq!(navigator.paused(), 0, "and then it takes work again");
    }

    #[test]
    fn the_handler_a_navigator_installs_is_the_one_a_citizen_runs() {
        // `MinecoloniesAdvancedPathNavigate.java:159`.
        let mut navigator = Installed::new();
        assert_eq!(
            navigator.stuck().level(),
            crate::pathfinding_api::stuck::STARTING_LEVEL,
            "a fresh ladder"
        );
        assert_eq!(navigator.check_stuck(&Tick {
            has_result: false,
            can_be_stuck: true,
            position: at(0, 0, 0),
            destination: None,
            path: None,
            away_roll: 1.0,
            level_roll: 1,
            away_range: 1,
            ladder_coin: false,
        }), Action::None, "nothing to judge, nothing done");
    }

    #[test]
    fn walk_to_admits_its_own_job() {
        // `walkTo` (`MinecoloniesAdvancedPathNavigate.java:552-562`): the job
        // is built from start and desiredPos, then handed to setPathJob with
        // that same pos as dest.
        let mut navigator = Installed::new();
        let job = WalkJob::new(at(0, 64, 0), at(5, 64, 0), 30);
        let admit = navigator.admit_job(&job, Some(at(5, 64, 0)), 1.0, true, &Cells::LOADED);
        assert!(admit.starts(), "setPathJob lets an ordinary job through");
        assert_eq!(
            navigator.safe_destination(),
            Some(at(5, 64, 0)),
            "the destination becomes the goal (:337-340)"
        );
    }

    #[test]
    fn a_job_too_far_is_refused_from_its_own_start_and_target() {
        // Nothing but the job is supplied: the distance guard reads
        // `job.getStart()` (`:310`) against its destination, and pauses five
        // minutes (`:330`) without moving the goal.
        let mut navigator = Installed::new();
        let near = WalkJob::new(at(0, 64, 0), at(5, 64, 0), 30);
        assert!(
            navigator
                .admit_job(&near, Some(at(5, 64, 0)), 1.0, true, &Cells::LOADED)
                .starts()
        );
        let far = WalkJob::new(at(0, 64, 0), at(0, 64, 1000), 30);
        let admit = navigator.admit_job(&far, Some(at(0, 64, 1000)), 1.0, true, &Cells::LOADED);
        assert!(
            matches!(admit.refusal(), Some(Refusal::TooFar { .. })),
            "a thousand blocks is past the ceiling"
        );
        assert_eq!(navigator.paused(), TOO_FAR_PAUSE, ":330 writes 6000");
        assert_eq!(
            navigator.safe_destination(),
            Some(at(5, 64, 0)),
            "a refused job must not move the goal"
        );
    }

    #[test]
    fn a_job_admitted_without_a_destination_starts_and_leaves_no_goal() {
        // The guard AI passes dest = null (`DruidCombatAI.java:219-221`): the
        // destination guards are skipped, and a safe destination of `None`
        // records no goal.
        let mut navigator = Installed::new();
        let job = WalkJob::new(at(0, 64, 0), at(5, 64, 0), 30);
        let admit = navigator.admit_job(&job, None, 1.0, true, &Cells::LOADED);
        assert!(admit.starts());
        assert_eq!(navigator.safe_destination(), None);
    }

    #[test]
    fn an_admitted_job_then_runs_to_its_target() {
        // Java hands the admitted job to the executor (`:348-349`); the port's
        // search is synchronous, so the caller runs it — admit first, then run.
        let mut navigator = Installed::new();
        let job = WalkJob::new(at(1, 0, 1), at(8, 0, 1), 10);
        let admit = navigator.admit_job(&job, Some(at(8, 0, 1)), 1.0, true, &Cells::LOADED);
        assert!(admit.starts());
        let grid = crate::pathfinding::fake::Grid::new();
        let path = job.run(&grid).expect("a flat, empty world");
        assert_eq!(path.end(), Some(at(8, 0, 1)), "and ends on its target");
    }
}
