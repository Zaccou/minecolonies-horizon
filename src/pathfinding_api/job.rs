//! `IPathJob`: what a path job exposes, and the search it runs.
//!
//! Java reference: `api/entity/pathfinding/IPathJob.java` (34 lines). The
//! interface extends `Callable<Path>` (`:15`) and declares five getters:
//! `getResult` (`:21`), `getPathingOptions` (`:27`), `getEntity` (`:29`),
//! `getActualWorld` (`:31`) and `getStart` (`:33`). It has no target, no state,
//! no refusal and no cancellation — those live on `AbstractPathJob.dest` and on
//! `PathResult` (`:94-118`, `:343-352`), which is [`crate::path_results`]' domain.
//!
//! # The three members that survive, and what happened to the other three
//!
//! | Java | Here | Why |
//! | --- | --- | --- |
//! | `getStart()` `:33` | [`PathJob::start`] | a position, no game object |
//! | `getPathingOptions()` `:27` | [`PathJob::options`] | `PathingOptions` is [`crate::entity_pathfinding::Options`], value for value |
//! | `Callable<Path>.call()` `:15` | [`PathJob::run`] | the job holds no world here, so the world is a parameter |
//! | `getResult()` `:21` | **`crate::path_results::Progress`** | the result holder is a state machine of its own (`MANQUANT.md` §1) |
//! | `getEntity()` `:29` | **the caller's body** | a wasm mod holds an entity handle, not a `Mob`; `pathfinding_proxy::Body` is the port's shape |
//! | `getActualWorld()` `:31` | **the caller's `WorldView`** | the module never reads the world; it is handed the four answers it is allowed to ask |
//!
//! **The `Callable` is not a `std::future`.** Java's `call()` runs on the pathing
//! thread and the caller keeps a `Future` in `PathResult`; the port's search is a
//! synchronous function ([`crate::pathfinding::plan_with`]), so [`PathJob::run`]
//! answers [`Result<Path, Refusal>`] and the caller decides where to run it. That
//! is the same split as `PathResult` minus the thread — and the refusal keeps
//! *why* the path stopped, which Java's `canReach` boolean drops.
//!
//! **What [`WalkJob`] is.** One concrete job, the one the port's search answers
//! exactly: `PathJobMoveToLocation` (`pathjobs/PathJobMoveToLocation.java:20-179`).
//! Its prices come from [`crate::entity_pathfinding::Job::options`] and its cap
//! from [`crate::entity_pathfinding::Job::ceiling`], so a job here is *wired* to
//! the fourteen-jobs table instead of restating it. The other thirteen need a
//! goal test the search cannot ask (it knows one exact destination), and
//! `MANQUANT.md` §2 names that cost.
//!
//! **One trap, kept.** Java's walk-to ceiling is the corridor estimate **plus**
//! the range (`PathJobMoveToLocation.java:43`), not the estimate alone; a port
//! that copied `Ceiling::of_corridor` would cut 30 nodes off every citizen walk.

use crate::entity_pathfinding::{Ceiling, Job, Options};
use crate::pathfinding::{Limits, Path, Pos, Refusal, Request, WorldView};

/// What a path job answers — `IPathJob` (`IPathJob.java:15-34`), minus the three
/// members that need a game object (`getEntity`, `getActualWorld`, `getResult`;
/// see the module doc).
///
/// A job is data plus one action: it says where it starts, at what price it
/// walks, and runs its own search when handed a world.
pub trait PathJob {
    /// Where the search begins — `getStart()` (`IPathJob.java:33`).
    ///
    /// Java returns the prepared start, not the body's block position: a citizen
    /// standing in a fence or a carpet starts in the cell it can leave
    /// ([`crate::entity_pathfinding::prepare_start`]).
    fn start(&self) -> Pos;

    /// The prices this job walks at — `getPathingOptions()`
    /// (`IPathJob.java:27`).
    fn options(&self) -> Options;

    /// The search — `Callable<Path>.call()` (`IPathJob.java:15`), run against the
    /// world the caller supplies.
    ///
    /// A refusal is not a failure: it says which of the three reasons stopped the
    /// search ([`Refusal::Unreachable`], [`Refusal::NodeLimit`],
    /// [`Refusal::StartBlocked`]).
    fn run<W: WorldView + ?Sized>(&self, world: &W) -> Result<Path, Refusal>;
}

/// A walk to a place — `PathJobMoveToLocation` (`PathJobMoveToLocation.java:20-179`).
///
/// The target is the job's own field (`AbstractPathJob.dest`, set by the
/// constructor), which is why it is here and not on the trait: no Java interface
/// in this package exposes it.
#[derive(Clone, Debug, PartialEq)]
pub struct WalkJob {
    start: Pos,
    job: Job,
    options: Options,
    ceiling: Ceiling,
}

impl WalkJob {
    /// A walk from `start` to `target`, searching `range` blocks around it —
    /// `new PathJobMoveToLocation(world, start, target, range)`
    /// (`PathJobMoveToLocation.java:36-44`).
    ///
    /// The cap is the job's: corridor estimate plus range (`:43`).
    pub fn new(start: Pos, target: Pos, range: i32) -> WalkJob {
        let job = Job::MoveToLocation {
            destination: target,
            range,
        };
        WalkJob {
            start,
            options: job.options(),
            ceiling: job.ceiling(start),
            job,
        }
    }

    /// The same walk at a job's own prices — `setPathingOptions` /
    /// `pathingOptions.importFrom(other)`, which a job calls before its search
    /// (`PathJobPathway.java:50` sets five at once).
    pub fn with_options(mut self, options: Options) -> WalkJob {
        self.options = options;
        self
    }

    /// The same walk with a replaced cap — a job that overrides `maxNodes`
    /// instead of estimating it (`PathJobRaiderPathing.java:56`,
    /// `PathJobSignConnection.java:18`).
    pub fn with_ceiling(mut self, ceiling: Ceiling) -> WalkJob {
        self.ceiling = ceiling;
        self
    }

    /// The job row this walk uses, for a caller that wants to ask its goal test
    /// ([`Job::is_at_destination`]) or its ceiling.
    pub const fn job(&self) -> &Job {
        &self.job
    }

    /// The cap in force, `maxNodes` (`AbstractPathJob.java:193`).
    pub const fn ceiling(&self) -> Ceiling {
        self.ceiling
    }

    /// The request this job would run, before it runs it: start, goal, the
    /// prices [`PathJob::options`] narrows to, and the cap. Public because a
    /// caller that owns the search (a worker pool, a test) may want it.
    pub fn request(&self) -> Request {
        Request::new(self.start, self.target())
            .with_costs(self.options.costs())
            .with_limits(Limits::new(self.ceiling.base))
    }

    /// Its target, `AbstractPathJob.dest` — a field, not an interface member.
    pub fn target(&self) -> Pos {
        match &self.job {
            Job::MoveToLocation { destination, .. } => *destination,
            // Every other variant is built by another constructor; a walk job
            // always holds this one, and the fallback keeps the method total
            // without a panic on data.
            _ => self.start,
        }
    }
}

impl PathJob for WalkJob {
    fn start(&self) -> Pos {
        self.start
    }

    fn options(&self) -> Options {
        self.options
    }

    /// `AbstractPathJob.search` (`:345-508`), on the request above.
    ///
    /// The goal test is the search's own — exact when the target can be stood
    /// in, a √2 slack when it cannot (`PathJobMoveToLocation.java:56-65`), which
    /// is what [`Job::is_at_destination`] answers for this variant. A test pins
    /// the two together; for the other thirteen jobs the search has no
    /// equivalent (`MANQUANT.md` §2).
    fn run<W: WorldView + ?Sized>(&self, world: &W) -> Result<Path, Refusal> {
        crate::pathfinding::plan_with(world, &self.request())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity_pathfinding::{GoalFacts, Reach};
    use crate::pathfinding::at;
    use crate::pathfinding::fake::Grid;

    /// A `GoalFacts` with every optional answer at its default: the grid needs
    /// nothing beyond the `WorldView` it already implements.
    impl GoalFacts for Grid {}

    /// A wall two blocks high across the whole ten-by-ten: nothing passes.
    fn walled() -> Grid {
        let mut grid = Grid::new();
        for z in 0..10 {
            grid.set_solid(at(5, 0, z));
            grid.set_solid(at(5, 1, z));
        }
        grid
    }

    #[test]
    fn a_walk_job_answers_the_three_members_ipathjob_keeps() {
        let job = WalkJob::new(at(1, 0, 1), at(8, 0, 1), 30);
        assert_eq!(job.start(), at(1, 0, 1), "getStart (:33)");
        assert_eq!(
            job.options(),
            Job::MoveToLocation {
                destination: at(8, 0, 1),
                range: 30
            }
            .options(),
            "getPathingOptions (:27), wired to the jobs table"
        );
        assert_eq!(job.target(), at(8, 0, 1), "AbstractPathJob.dest");
    }

    #[test]
    fn a_plain_walk_runs_at_the_prices_java_gives_it() {
        let options = WalkJob::new(at(0, 0, 0), at(4, 0, 0), 10).options();
        assert_eq!(options, Options::default(), "new PathingOptions()");
        assert_eq!(options.jump, 2.0, "jumpCost = 2 (PathingOptions.java:18)");
        assert!(!options.doors, "enterDoors = false (:96)");
        assert!(options.gates, "enterGates = true (:101)");
        assert!(options.drop_allowed, "canDrop = true (:125)");
    }

    #[test]
    fn a_jobs_own_prices_reach_the_search() {
        // The five `PathJobPathway` sets (`PathJobPathway.java:50`), used here
        // for their *prices* only: this job still walks to one cell.
        let road = Job::Pathway {
            end: at(4, 0, 0),
            colony: 1,
        }
        .options();
        let job = WalkJob::new(at(0, 0, 0), at(4, 0, 0), 10).with_options(road);
        let costs = job.request().costs;
        assert_eq!(costs.jump, 30.0, "withJumpCost(30)");
        assert_eq!(costs.swim, 5.0, "withSwimCost(5)");
        assert!(costs.can_swim, "withCanSwim(true)");
        assert!(costs.enter_doors, "withCanEnterDoors(true)");
        assert!(costs.enter_gates, "withCanEnterGates(true)");
    }

    #[test]
    fn the_cap_of_a_walk_to_is_its_corridor_plus_its_range() {
        // corridor (0,0,0)->(10,0,0): direct 12, radius 3 → 300 + 192 + 216 = 708
        // (`AbstractPathJob.java:271-283`), then `maxNodes += range`
        // (`PathJobMoveToLocation.java:43`).
        let job = WalkJob::new(at(0, 0, 0), at(10, 0, 0), 30);
        assert_eq!(job.ceiling().base, 738, "708 + 30, not 708");
        assert_eq!(
            job.request().limits.max_nodes,
            738,
            "the request carries the cap, not `Limits::default()`"
        );
        let without_range = WalkJob::new(at(0, 0, 0), at(10, 0, 0), 0);
        assert_eq!(without_range.ceiling().base, 708, "a zero range adds nothing");
    }

    #[test]
    fn a_walk_returns_the_path_its_request_asks_for() {
        let grid = Grid::new();
        let job = WalkJob::new(at(1, 0, 1), at(8, 0, 1), 10);
        let path = job.run(&grid).expect("a flat, empty world");
        assert_eq!(path.start(), Some(at(1, 0, 1)), "it starts where told");
        assert_eq!(path.end(), Some(at(8, 0, 1)), "and ends on its target");
        assert!(path.len() > 1, "a walk to another cell has steps");
        assert!(path.total_cost() > 0.0, "and a price");
    }

    #[test]
    fn the_jobs_goal_test_agrees_with_the_search() {
        let grid = Grid::new();
        let job = WalkJob::new(at(1, 0, 1), at(8, 0, 1), 10);
        let path = job.run(&grid).expect("a flat, empty world");
        let end = path.end().expect("a path has an end");
        assert!(
            job.job()
                .is_at_destination(&grid, job.start(), Reach::alone(end)),
            "the cell the search stopped on is the job's destination"
        );
        assert!(
            !job.job()
                .is_at_destination(&grid, job.start(), Reach::alone(at(6, 0, 1))),
            "two blocks short is not the destination"
        );
    }

    #[test]
    fn a_wall_without_a_gap_is_a_named_refusal() {
        let grid = walled();
        let job = WalkJob::new(at(1, 0, 1), at(8, 0, 1), 10);
        assert_eq!(
            job.run(&grid),
            Err(Refusal::Unreachable),
            "Java answers null and PathResult.failedToReachDestination"
        );
        assert_eq!(Refusal::Unreachable.name(), "unreachable");
    }

    #[test]
    fn a_body_inside_a_block_is_refused_before_the_search_starts() {
        let mut grid = Grid::new();
        grid.set_solid(at(1, 0, 1));
        let job = WalkJob::new(at(1, 0, 1), at(8, 0, 1), 10);
        assert_eq!(
            job.run(&grid),
            Err(Refusal::StartBlocked { at: at(1, 0, 1) }),
            "the cell it stands in stops it, and it says which"
        );
    }

    #[test]
    fn a_cap_of_one_node_stops_the_search_by_name() {
        let grid = Grid::new();
        // The goal is fourteen blocks away, so the search must pop at least
        // fifteen nodes; a cap of one (plus the widest-step relaxation, at most
        // nine) cannot get there.
        let small = Ceiling::of_corridor(at(1, 0, 1), at(8, 0, 8)).override_to(1);
        let job = WalkJob::new(at(1, 0, 1), at(8, 0, 8), 10).with_ceiling(small);
        match job.run(&grid) {
            Err(Refusal::NodeLimit { visited, limit }) => {
                assert!(limit <= 9, "the cap in force, not the corridor's");
                assert_eq!(
                    visited,
                    limit + 1,
                    "the search stops on the first node past the cap (ceiling.rs::spent)"
                );
            }
            other => panic!("a cap of one node must stop the search, got {other:?}"),
        }
    }

    #[test]
    fn the_same_job_run_twice_answers_the_same_path() {
        let grid = Grid::new();
        let job = WalkJob::new(at(1, 0, 1), at(8, 0, 1), 10);
        assert_eq!(
            job.run(&grid),
            job.run(&grid),
            "a job is data: no counter, no clock, no hidden state"
        );
    }
}
