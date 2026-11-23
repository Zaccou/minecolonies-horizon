//! What a caller reads from a result: how long the path is, which node is next,
//! and whether the body arrived.
//!
//! Java reference: `PathResult.java:141-144` (`getPathLength`), `:149-152`
//! (`hasPath`), `:107-118` (`failedToReachDestination`,
//! `isPathReachingDestination`), `:59` (`costPerDist`), `:64`
//! (`searchedNodes`) and the debug line at `:291-297`. The cursor is **not**
//! here: it is [`crate::navigation::Follower`], and this module only asks it, so
//! that a path has one index in the port instead of two.
//!
//! **A trap in the naming, worth one paragraph.** Two questions look identical
//! and are not:
//!
//! | Question | Vanilla `Path` | MineColonies navigator | Port |
//! | --- | --- | --- | --- |
//! | the node the body is walking **to** | `getNextNode()` | `currentNode()` (`:1361-1364`) | [`Summary::current`] |
//! | the node **after** that one | — | `nextNode()` (`:1383-1386`) | [`Summary::next`] |
//!
//! MineColonies' `nextNode()` is one further along than vanilla's
//! `getNextNode()`: it is the node used to look a step ahead (ladder entry,
//! fall-behind), not the one the body aims at. A port that mapped the two by
//! name would walk a body one node ahead of where it belongs.
//!
//! **What a result still does not tell you.** The arrival itself is a
//! measurement, not a field: `followThePath` compares the body's box against
//! the node (`:1063-1065`), which is [`crate::navigation::reached`] and
//! [`crate::navigation::Follower::step`]'s business. [`Summary::done`] answers
//! vanilla's `Path.isDone()` — the index passed the end — and that is all a
//! result can know without a body.

use std::fmt;

use crate::navigation::{Calculated, Follower};
use crate::pathfinding::{Node, Path, Pos};

use super::outcome::{Outcome, Verdict};

/// The reading of one finished result, taken together with the two numbers
/// Java keeps on the result rather than on the path.
///
/// `costPerDist` (`PathResult.java:59`) and `searchedNodes` (`:64`) are public
/// fields in Java, filled by the search in `finalizePath`
/// (`AbstractPathJob.java:1265-1270`) and read by the navigator
/// (`MinecoloniesAdvancedPathNavigate.java:707-719`); the port carries them
/// beside the outcome because neither belongs to a path.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Summary<'a> {
    outcome: &'a Outcome,
    searched: u32,
    cost_per_distance: f64,
}

impl<'a> Summary<'a> {
    /// Read a result, with the search's node count and the path's cost per
    /// block.
    ///
    /// `cost_per_distance` is Java's `costPerDist`: the path's total cost
    /// divided by the Manhattan distance from the start to the target node
    /// (`AbstractPathJob.java:1267`), and left at `1` for a path of a single
    /// point, which `finalizePath` does not compute it for (`:1265`), and for a
    /// result the search never finished (`PathResult.java:59`). The navigator
    /// reads it as "not `1`, so this walk was not a plain one" and folds it into
    /// the terrain heuristic (`MinecoloniesAdvancedPathNavigate.java:707-714`).
    pub const fn of(outcome: &'a Outcome, searched: u32, cost_per_distance: f64) -> Summary<'a> {
        Summary {
            outcome,
            searched,
            cost_per_distance,
        }
    }

    /// The result this reads.
    pub const fn outcome(&self) -> &'a Outcome {
        self.outcome
    }

    /// The length in nodes — `getPathLength` (`:141-144`), `None` where Java
    /// would dereference null.
    pub fn length(&self) -> Option<usize> {
        self.outcome.length()
    }

    /// Whether there is a path at all — `hasPath` (`:149-152`). The navigator
    /// guards every `getPathLength` call with it (`:707`).
    pub fn has_path(&self) -> bool {
        self.outcome.path().is_some()
    }

    /// How many nodes the search pulled — `searchedNodes` (`:64`). The
    /// navigator reads it to add fifty ticks of pause when a failure stopped on
    /// the ceiling (`MinecoloniesAdvancedPathNavigate.java:715-719`).
    pub const fn searched(&self) -> u32 {
        self.searched
    }

    /// The path's cost per block — `costPerDist` (`:59`).
    pub const fn cost_per_distance(&self) -> f64 {
        self.cost_per_distance
    }

    /// Whether Java would say the walk succeeded —
    /// `isPathReachingDestination` (`:115-118`): done, a path, and it reaches.
    pub fn reaches(&self) -> bool {
        self.outcome.verdict() == Verdict::Found && self.has_path()
    }

    /// Whether Java would say it failed — `failedToReachDestination`
    /// (`:107-110`): done and not reaching.
    ///
    /// A partial path counts as a failure here, and that is Java's rule: the
    /// flag it reads is `pathReachesDestination`, not the presence of a path.
    pub fn failed(&self) -> bool {
        !self.reaches()
    }

    /// The block the path ends on — Java's `path.getTarget()`
    /// (`AbstractPathJob.java:1271`), `None` when there is no path.
    ///
    /// **Not the destination that was asked for**: that is `setPathJob`'s
    /// `dest`, which `PathResult` never keeps and which is `null` for a job
    /// looking for a place. The navigator holds it as
    /// [`crate::navigation::Admission::safe_destination`].
    pub fn target(&self) -> Option<Pos> {
        self.outcome.end()
    }

    /// Vanilla's `Path.isDone()`: the index has reached the node count, so the
    /// body has walked every node.
    ///
    /// **Not** `PathResult.isDone()` (`:326-338`), which asks whether the
    /// *calculation* finished and was processed — that one is
    /// [`crate::entity_pathfinding::Progress::done`]. A result with no path is
    /// vacuously past its end, which is how Java's `moveTo(null, …)` reads as
    /// "stop" (`MinecoloniesAdvancedPathNavigate.java:731`).
    pub fn done(&self, follower: &Follower) -> bool {
        self.outcome
            .path()
            .is_none_or(|path| follower.index() >= path.len())
    }

    /// The node the body walks towards — vanilla's `getNextNode()`,
    /// MineColonies' `currentNode()` (`:1361-1364`).
    pub fn current(&self, follower: &Follower) -> Option<Node> {
        follower.current(self.outcome.path()?)
    }

    /// The node after that one — MineColonies' `nextNode()` (`:1383-1386`),
    /// one further than vanilla's name suggests.
    pub fn next(&self, follower: &Follower) -> Option<Node> {
        follower.next(self.outcome.path()?)
    }

    /// Any node by index, `None` past the end.
    pub fn node_at(&self, index: usize) -> Option<Node> {
        self.outcome.path()?.nodes().get(index).copied()
    }

    /// The numbers `processCompletedCalculationResult` hands to the
    /// navigator's bookkeeping (`:707-729`), in
    /// [`crate::navigation::Calculated`]'s shape.
    ///
    /// **The bridge the two modules were missing.** `Calculated` documents its
    /// `path_len` as `pathResult.getPathLength()` (`:709`) and reads it
    /// unconditionally; Java only calls `getPathLength()` under `hasPath()`
    /// (`:707`), and `admit` reads the length only in its `reached` branch, so
    /// the zero filled here is never looked at. It is filled rather than
    /// omitted because `Calculated` is a `Copy` value the navigator builds every
    /// tick, not an `Option` it unwraps.
    pub fn to_calculated(&self) -> Calculated {
        Calculated {
            reached: self.reaches(),
            nodes: self.searched,
            path_len: self.length().unwrap_or(0),
            cost_per_distance: self.cost_per_distance,
        }
    }

    /// The debug line Java logs and sends to its watchers (`:291-297`):
    /// `"reaches: <bool> path target: <pos>"`.
    ///
    /// Java reads it off the path, `path.canReach()` and `path.getTarget()`, and
    /// does so **after** `path = pathCalculation.get()` (`:283`) — which is null
    /// when the search was interrupted and answered `null`
    /// (`AbstractPathJob.java:355-358`), so the whole block throws inside
    /// `if (!watchers.isEmpty())` (`:289`), i.e. only when someone is watching.
    /// The port writes `none` for the target and `false` for `reaches`, which is
    /// what a result with no path means.
    pub fn report(&self) -> String {
        format!(
            "reaches: {} path target: {}",
            self.reaches(),
            write_pos(self.target())
        )
    }

    /// The path, when there is one.
    pub fn path(&self) -> Option<&'a Path> {
        self.outcome.path()
    }
}

impl fmt::Display for Summary<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let length = match self.length() {
            Some(nodes) => format!("{nodes} nodes"),
            None => "no path".to_string(),
        };
        write!(
            f,
            "{} ({length}, {} searched): {}",
            self.outcome.verdict(),
            self.searched,
            self.report()
        )
    }
}

/// A block as Java's `toShortString()` writes it, and `none` when there is no
/// position at all.
fn write_pos(pos: Option<Pos>) -> String {
    match pos {
        Some(pos) => format!("{}, {}, {}", pos[0], pos[1], pos[2]),
        None => "none".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::navigation::Admission;
    use crate::pathfinding::{Node, NodeKind, Refusal, at};
    use crate::path_results::Why;

    fn a_path(nodes: usize) -> Path {
        Path::new(
            (0..nodes)
                .map(|i| Node::new(at(i as i32, 0, 0), NodeKind::Walk, i as f64))
                .collect(),
        )
    }

    #[test]
    fn the_length_is_the_node_count_and_is_guarded() {
        let outcome = Outcome::found(a_path(4));
        let summary = Summary::of(&outcome, 40, 1.0);
        assert_eq!(summary.length(), Some(4));
        assert!(summary.has_path());
        let refused = Outcome::impossible(Refusal::Unreachable);
        let empty = Summary::of(&refused, 8_000, 1.0);
        assert_eq!(empty.length(), None, "Java asks hasPath() first (:707)");
        assert!(!empty.has_path());
    }

    #[test]
    fn reached_and_failed_are_the_same_question_answered_twice() {
        let outcome = Outcome::found(a_path(2));
        let summary = Summary::of(&outcome, 1, 1.0);
        assert!(summary.reaches() && !summary.failed());

        let partial = Outcome::partial(a_path(2), Why::Exhausted);
        let short = Summary::of(&partial, 900, 1.0);
        assert!(
            short.failed() && !short.reaches(),
            "a path that stops short fails (:107-110 reads the flag, not the path)"
        );
        assert!(short.has_path(), "and the path is still there");
    }

    #[test]
    fn the_cursor_answers_both_questions_without_a_second_index() {
        let outcome = Outcome::found(a_path(3));
        let summary = Summary::of(&outcome, 5, 1.0);
        let mut follower = Follower::new();
        assert_eq!(summary.current(&follower).map(|n| n.at), Some(at(0, 0, 0)));
        assert_eq!(
            summary.next(&follower).map(|n| n.at),
            Some(at(1, 0, 0)),
            "nextNode(), one past the node the body walks to"
        );
        assert!(!summary.done(&follower));
        let path = summary.path().expect("a path");
        assert!(
            !follower.advance(path),
            "1 of 3: advancePath only answers true on the last node"
        );
        assert_eq!(summary.current(&follower).map(|n| n.at), Some(at(1, 0, 0)));
        assert_eq!(summary.node_at(1).map(|n| n.at), Some(at(1, 0, 0)));
        assert!(!follower.advance(path), "2 of 3");
        assert!(follower.advance(path), "3 of 3, the last one");
        assert!(summary.done(&follower), "index == len is Path.isDone()");
        assert_eq!(summary.current(&follower), None, "past the end");
        assert_eq!(summary.next(&follower), None);
        follower.jump_to(path, 9);
        assert_eq!(follower.index(), 3, "jump_to clamps to the length");
    }

    #[test]
    fn a_result_without_a_path_is_vacuously_done() {
        let refused = Outcome::impossible(Refusal::Unreachable);
        let summary = Summary::of(&refused, 12, 1.0);
        assert!(
            summary.done(&Follower::new()),
            "Java's moveTo(null) means stop"
        );
        assert_eq!(summary.current(&Follower::new()), None);
        assert_eq!(summary.node_at(0), None);
    }

    #[test]
    fn the_reported_line_is_the_one_java_logs() {
        let outcome = Outcome::found(a_path(5));
        let summary = Summary::of(&outcome, 3, 1.0);
        assert_eq!(summary.target(), Some(at(4, 0, 0)));
        assert_eq!(summary.report(), "reaches: true path target: 4, 0, 0");

        let refused = Outcome::impossible(Refusal::Unreachable);
        assert_eq!(
            Summary::of(&refused, 1, 1.0).report(),
            "reaches: false path target: none",
            "Java throws here: path is null (:294)"
        );
    }

    #[test]
    fn the_display_carries_the_three_numbers() {
        let outcome = Outcome::found(a_path(5));
        let summary = Summary::of(&outcome, 120, 1.0);
        assert_eq!(
            summary.to_string(),
            "found (5 nodes, 120 searched): reaches: true path target: 4, 0, 0"
        );
        let refused = Outcome::impossible(Refusal::Unreachable);
        assert_eq!(
            Summary::of(&refused, 8_000, 1.0).to_string(),
            "impossible (no path, 8000 searched): reaches: false path target: none"
        );
    }

    #[test]
    fn the_walk_is_handed_to_the_navigator_as_calculated() {
        let outcome = Outcome::found(a_path(9));
        let summary = Summary::of(&outcome, 300, 1.0);
        let calculated = summary.to_calculated();
        assert!(calculated.reached);
        assert_eq!(calculated.nodes, 300);
        assert_eq!(calculated.path_len, 9, "getPathLength (:709)");
        assert_eq!(calculated.cost_per_distance, 1.0);

        let mut admission = Admission::new();
        assert_eq!(
            admission.after_calculation(&calculated),
            None,
            "a walk that reaches resets the backup and pauses nothing (:719-729)"
        );
        assert_eq!(admission.backup(), 10);
    }

    #[test]
    fn a_failure_reaches_the_navigator_with_the_numbers_it_pauses_on() {
        let refused = Outcome::impossible(Refusal::NodeLimit {
            visited: 8_001,
            limit: 8_000,
        });
        let summary = Summary::of(&refused, 8_001, 1.0);
        let calculated = summary.to_calculated();
        assert!(!calculated.reached);
        assert_eq!(
            calculated.path_len, 0,
            "never read: Java guards it with hasPath()"
        );

        let mut admission = Admission::new();
        let paused = admission
            .after_calculation(&calculated)
            .expect("a failure pauses (:711-718)");
        assert_eq!(paused, 10 + 50, "backup 10, plus fifty on the ceiling");
        assert_eq!(admission.backup(), 20, "and the next failure costs ten more");
    }

    #[test]
    fn the_cost_per_distance_is_kept_beside_the_path() {
        let outcome = Outcome::found(a_path(2));
        let summary = Summary::of(&outcome, 2, 1.75);
        assert_eq!(summary.cost_per_distance(), 1.75);
        assert_eq!(summary.to_calculated().cost_per_distance, 1.75);
        assert_eq!(summary.outcome().verdict(), Verdict::Found);
    }
}
