//! The three files, end to end, on a real search — the checks that would catch
//! a seam that does not line up.
//!
//! Everything here starts from [`crate::pathfinding::plan`] on the ten-by-ten
//! test world, so the `Path` handed to [`Outcome`] is a real one and not a
//! literal: a length, a target and a walk to the last node are all things the
//! search produced.

use crate::navigation::{Admission, Follower};
use crate::pathfinding::fake::Grid;
use crate::pathfinding::{Limits, Node, NodeKind, Path, Refusal, Request, at, plan, plan_with};
use crate::path_results::{Outcome, PayloadDefect, Summary, TreeFound, WaterFound, Why};
use crate::util_api::pond::PondState;

#[test]
fn a_real_walk_is_read_through_every_type_in_this_module() {
    let grid = Grid::new();
    let goal = at(4, 0, 0);
    let path = plan(&grid, at(0, 0, 0), goal).expect("a flat room is walkable");

    let outcome = Outcome::of_result(Ok(path));
    let summary = Summary::of(&outcome, 12, 1.0);
    assert_eq!(summary.length(), Some(5), "five blocks, five nodes");
    assert!(summary.reaches(), "the goal was stood in");
    assert_eq!(summary.target(), Some(goal), "path.getTarget(), the last node");
    assert_eq!(summary.report(), "reaches: true path target: 4, 0, 0");

    let mut follower = Follower::new();
    let mut steps = 0;
    while !summary.done(&follower) {
        let node = summary.current(&follower).expect("not done, so there is one");
        assert_eq!(node.at[2], 0, "the walk stays on z = 0");
        follower.advance(summary.path().expect("a path"));
        steps += 1;
        assert!(steps <= 8, "and it terminates");
    }
    assert_eq!(steps, 5, "one tick per node, start included");
    assert!(summary.next(&follower).is_none(), "past the end");

    let progress = outcome.progress(12).expect("a found result is representable");
    assert!(progress.usable(), "and the state machine agrees");
}

#[test]
fn a_wall_is_impossible_all_the_way_to_the_navigator() {
    let mut grid = Grid::new();
    // Two blocks high: one is a step a body walks up (`MAX_JUMP_STEP = 1`).
    for z in 0..10 {
        grid.set_solid(at(3, 0, z));
        grid.set_solid(at(3, 1, z));
    }
    let refused = plan(&grid, at(0, 0, 0), at(6, 0, 0));
    assert_eq!(
        refused,
        Err(Refusal::Unreachable),
        "a full wall across the room"
    );

    let outcome = Outcome::of_result(refused);
    let summary = Summary::of(&outcome, 84, 1.0);
    assert!(summary.failed() && !summary.reaches());
    assert_eq!(summary.length(), None, "no path to measure");
    assert_eq!(summary.target(), None, "and no target either");
    assert_eq!(
        summary.report(),
        "reaches: false path target: none",
        "the line Java would throw on (:294)"
    );

    let calculated = summary.to_calculated();
    assert!(!calculated.reached);
    let mut admission = Admission::new();
    assert_eq!(
        admission.after_calculation(&calculated),
        Some(10),
        "a failure pauses by the backup (:711-714)"
    );
}

#[test]
fn a_ceiling_refusal_carries_the_numbers_java_would_have_stopped_on() {
    let grid = Grid::new();
    let refused = plan_with(
        &grid,
        &Request::new(at(0, 0, 0), at(6, 0, 0)).with_limits(Limits::new(1)),
    )
    .expect_err("one node of budget cannot cross six blocks");

    let why = Why::of_refusal(refused).expect("a ceiling is a partial reason");
    assert_eq!(
        why,
        Why::Ceiling {
            visited: 4,
            limit: 3
        },
        "1 asked for, plus 1² × 2 for the widest step (`AbstractPathJob.java:373`, `:889-891`)"
    );

    // Java would have returned `finalizePath(bestNode)` here (`:506`): a path
    // that stops short. The port has the refusal, and the caller that wants a
    // partial builds it from the prefix it kept.
    let prefix = Path::new(vec![Node::start(at(0, 0, 0), NodeKind::Walk)]);
    let outcome = Outcome::partial(prefix, why);
    assert_eq!(outcome.verdict().name(), "partial");
    let summary = Summary::of(&outcome, 4, 1.0);
    assert!(
        summary.failed() && summary.has_path(),
        "Java's exact combination"
    );
    assert_eq!(
        outcome.progress(4),
        None,
        "which is the one case Progress cannot hold"
    );
    assert_eq!(outcome.defect(), None, "visited > limit is the honest shape");
}

#[test]
fn a_lumberjack_reads_the_tree_out_of_the_place_its_path_ended_on() {
    let grid = Grid::new();
    let goal = at(2, 0, 3);
    let path = plan(&grid, at(0, 0, 0), goal).expect("a flat room is walkable");
    let end = path.end().expect("a planned path has an end");
    assert_eq!(end, goal, "a standable goal is where the walk ends");

    let outcome = Outcome::found(path);
    let summary = Summary::of(&outcome, 6, 1.0);
    assert!(summary.reaches());

    let tree = TreeFound::at(end);
    assert_eq!(tree.demand(), Ok(end), "trunk and walk end on the same block");
    assert_eq!(TreeFound::none().demand(), Err(PayloadDefect::NoTree));
}

#[test]
fn a_fisherman_reads_the_pond_pair_out_of_a_reached_search() {
    let grid = Grid::new();
    let shore = at(1, 0, 1);
    let path = plan(&grid, at(0, 0, 0), shore).expect("a flat room is walkable");
    let stand = path.end().expect("a planned path has an end");
    assert_eq!(stand, shore, "the shore search ends where he stands");

    let outcome = Outcome::found(path);
    let summary = Summary::of(&outcome, 3, 1.0);
    assert!(summary.reaches(), "the fisherman only asks once it reaches");

    let water = WaterFound::found(at(2, 0, 1), stand, PondState::Valid);
    assert_eq!(water.water(), Ok((at(2, 0, 1), stand)));

    let nothing = WaterFound::nothing();
    let missed = Outcome::impossible(Refusal::Unreachable);
    assert!(Summary::of(&missed, 8_000, 1.0).failed());
    assert_eq!(
        nothing.water(),
        Err(PayloadDefect::NoPond),
        "the other door of :413"
    );
}
