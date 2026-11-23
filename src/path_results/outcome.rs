//! What a finished search is worth: found, partial, impossible — and why.
//!
//! Java reference: `core/entity/pathfinding/pathresults/PathResult.java`
//! (377 lines) and the one line of `AbstractPathJob.search` that decides it,
//! `return finalizePath(bestNode);` (`AbstractPathJob.java:506`).
//!
//! **Java has two booleans, not three cases.** `path != null` and
//! `pathReachesDestination` (`PathResult.java:34`, set only when the
//! destination test accepts a node, `AbstractPathJob.java:381-386`) give four
//! combinations, of which three occur: a path that reaches, a path that stops
//! short, and no path at all. The fourth — "reaches but no path" — cannot
//! happen, because reaching is what sets the flag. [`Verdict`] names the three
//! that do, and [`Outcome`] carries the value with them.
//!
//! **The partial path is not an accident of the port's search.** Java ends
//! `search` in four ways (`:352-508`): the thread is interrupted and it answers
//! `null` (`:355-358`); the node ceiling bites (`:373-379`); the destination
//! test accepted a node and the heuristic was not overestimating (`:381-397`);
//! or the frontier runs dry. **Three of the four fall through to the same
//! `finalizePath(bestNode)`** (`:506`), so a ceiling or a dry frontier returns
//! the best path found so far, which does not reach. `pathReachesDestination`
//! stays false, and the navigator pauses by its growing backup and hands the
//! path on (`MinecoloniesAdvancedPathNavigate.java:711-731`).
//!
//! **Why this file exists next to [`crate::entity_pathfinding::Progress`].**
//! `Progress` is the life of a request — computing, following, complete,
//! cancelled — and its one constructor from a result is
//! `Progress::finished(Ok(path), nodes)`, which sets `Reached::Yes`
//! unconditionally. A partial path fed through it is therefore reported as
//! reaching. Java's own debug line does not trust its `pathReachesDestination`
//! field either: it asks the *path* (`path.canReach()`, `PathResult.java:294`),
//! which is the only place the two answers can differ. The two types are
//! complementary — state over time, versus the value of one finished search —
//! and [`Outcome::progress`] is the seam between them, refusing the case
//! `Progress` cannot hold rather than lying about it.
//!
//! **What the "target" is, and what it is not.** Java's `path.getTarget()` is
//! the block the path **ends on** — `finalizePath` builds it from `targetNode`,
//! the accepted node or the best-effort one
//! (`new Path(Arrays.asList(points), new BlockPos(targetNode.x, …), …)`,
//! `AbstractPathJob.java:1271`). It is **not** the destination the navigator was
//! asked for: that one is `setPathJob(job, dest, …)`'s `dest`, which
//! `PathResult` never stores, which is `null` for a job looking for a place
//! (`walkToTree`, `MinecoloniesAdvancedPathNavigate.java:1191`), and which the
//! navigator keeps as its safe destination
//! ([`crate::navigation::Admission::safe_destination`]). This module keeps the
//! path's end, because that is what Java's result exposes, and does not invent a
//! second place to put the request.

use std::fmt;

use crate::entity_pathfinding::Progress;
use crate::pathfinding::{Path, Pos, Refusal};

/// The three things a finished search can be, in one word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's three-case reading of Java's two booleans
pub enum Verdict {
    /// The search accepted a node that satisfies the job's destination test:
    /// `pathReachesDestination` true (`AbstractPathJob.java:385`), read as
    /// `isPathReachingDestination` (`PathResult.java:115-118`).
    Found,
    /// There is a path and it stops short of the goal — Java's
    /// `path != null && !canReach`, which only the debug line looks at
    /// (`:294`) and which `failedToReachDestination` counts as a failure
    /// (`:107-110`).
    Partial,
    /// There is no path at all: the same `failedToReachDestination`.
    Impossible,
}

impl Verdict {
    /// The name this verdict is written under in a log or a report.
    pub const fn name(self) -> &'static str {
        match self {
            Verdict::Found => "found",
            Verdict::Partial => "partial",
            Verdict::Impossible => "impossible",
        }
    }

    /// Whether the path reaches what the job aimed at — Java's
    /// `pathReachesDestination`, and the only verdict a caller may walk to.
    pub const fn reaches(self) -> bool {
        matches!(self, Verdict::Found)
    }
}

impl fmt::Display for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Why a path stopped short — the half of `finalizePath`'s callers Java leaves
/// implicit.
///
/// Both variants are the *same* code path in Java (`:506`), so a port that only
/// knew [`Refusal`] would answer "unreachable" for a search that merely ran out
/// of budget. Which one it was decides whether asking again with a larger
/// ceiling is worth anything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two ways `search` leaves the loop without reaching
pub enum Why {
    /// The node ceiling bit: `totalNodesVisited > maxNodes + (maxCost²)·2`
    /// (`AbstractPathJob.java:373-379`). The path is the best one found before
    /// the budget ran out, so the goal may still be findable.
    Ceiling {
        /// How many nodes had been pulled off the frontier.
        visited: u32,
        /// The ceiling in force, its `maxCost` relaxation included.
        limit: u32,
    },
    /// The frontier emptied: `while (!nodesToVisit.isEmpty())` ended (`:352`)
    /// without the destination test ever accepting a node. Unlike a ceiling,
    /// this *is* a proof over the explored area.
    Exhausted,
}

impl Why {
    /// The name this reason is written under in a report.
    pub const fn name(self) -> &'static str {
        match self {
            Why::Ceiling { .. } => "node ceiling",
            Why::Exhausted => "frontier exhausted",
        }
    }

    /// The reason the port's own search would give, when it gives one.
    ///
    /// The first version of [`crate::pathfinding`] refuses instead of returning
    /// a best effort, so its two refusals correspond one-to-one to these two
    /// reasons — [`Refusal::NodeLimit`] is a ceiling, [`Refusal::Unreachable`]
    /// is a dry frontier. [`Refusal::StartBlocked`] has no counterpart: it
    /// refuses before the frontier exists, so no path was ever built and there
    /// is nothing partial about it.
    pub const fn of_refusal(refusal: Refusal) -> Option<Why> {
        match refusal {
            Refusal::NodeLimit { visited, limit } => Some(Why::Ceiling { visited, limit }),
            Refusal::Unreachable => Some(Why::Exhausted),
            Refusal::StartBlocked { .. } => None,
        }
    }
}

impl fmt::Display for Why {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Why::Ceiling { visited, limit } => {
                write!(f, "node ceiling: {visited} visited, ceiling {limit}")
            }
            Why::Exhausted => f.write_str("frontier exhausted"),
        }
    }
}

/// The result of one finished search: the three cases, with the reason for the
/// two that are not a plain success.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: three cases, see the module doc
pub enum Outcome {
    /// A path that reaches what the job aimed at.
    Found(Path),
    /// The best path found, which stops short, and why the search stopped.
    Partial {
        /// What `finalizePath(bestNode)` builds (`AbstractPathJob.java:506`).
        path: Path,
        /// The ceiling that bit, or the frontier that ran dry.
        why: Why,
    },
    /// No path at all, and why the search found none.
    Impossible(Refusal),
}

impl Outcome {
    /// The result of a search that reaches.
    pub fn found(path: Path) -> Outcome {
        Outcome::Found(path)
    }

    /// The result of a search that stopped short — the case Java expresses as
    /// "a path, and `canReach()` false".
    pub fn partial(path: Path, why: Why) -> Outcome {
        Outcome::Partial { path, why }
    }

    /// The result of a search that found nothing.
    pub fn impossible(refusal: Refusal) -> Outcome {
        Outcome::Impossible(refusal)
    }

    /// What [`crate::pathfinding::plan`] answers, read as an outcome.
    ///
    /// Its `Ok` is a path that reaches — the port's search refuses a ceiling
    /// instead of returning a best effort, which is exactly why [`Outcome`] has
    /// to be built by hand for [`Verdict::Partial`].
    pub fn of_result(result: Result<Path, Refusal>) -> Outcome {
        match result {
            Ok(path) => Outcome::found(path),
            Err(refusal) => Outcome::impossible(refusal),
        }
    }

    /// Which of the three it is.
    pub const fn verdict(&self) -> Verdict {
        match self {
            Outcome::Found(_) => Verdict::Found,
            Outcome::Partial { .. } => Verdict::Partial,
            Outcome::Impossible(_) => Verdict::Impossible,
        }
    }

    /// Whether a caller may hand this path to an engine —
    /// `isPathReachingDestination` (`PathResult.java:115-118`).
    pub const fn reaches(&self) -> bool {
        self.verdict().reaches()
    }

    /// The path, when there is one — `PathResult.hasPath()` (`:149-152`).
    pub fn path(&self) -> Option<&Path> {
        match self {
            Outcome::Found(path) => Some(path),
            Outcome::Partial { path, .. } => Some(path),
            Outcome::Impossible(_) => None,
        }
    }

    /// The length of the path in nodes — `getPathLength` (`:141-144`), which is
    /// `path.getNodeCount()`, and which Java calls on a path it has already
    /// checked with `hasPath()` (`MinecoloniesAdvancedPathNavigate.java:707`).
    pub fn length(&self) -> Option<usize> {
        self.path().map(Path::len)
    }

    /// Where the walk starts, when there is one.
    pub fn start(&self) -> Option<Pos> {
        self.path().and_then(Path::start)
    }

    /// Where it ends — which is Java's `path.getTarget()`
    /// (`AbstractPathJob.java:1271`): the goal, or a neighbour of it when the
    /// goal cannot be stood in (`PathJobMoveToLocation.java:56-65`), or the best
    /// node reached when the path is partial.
    pub fn end(&self) -> Option<Pos> {
        self.path().and_then(Path::end)
    }

    /// Why the search found nothing, when it found nothing.
    pub const fn refusal(&self) -> Option<Refusal> {
        match self {
            Outcome::Impossible(refusal) => Some(*refusal),
            _ => None,
        }
    }

    /// Why the path stops short, when it does.
    pub const fn why(&self) -> Option<Why> {
        match self {
            Outcome::Partial { why, .. } => Some(*why),
            _ => None,
        }
    }

    /// Whether the value contradicts something Java's own search guarantees.
    ///
    /// Two rules, both read from `AbstractPathJob.finalizePath`:
    ///
    /// - a path always has at least one point: `pathLength` starts at `1` for
    ///   the start node (`:1181`) and `points[0]` is filled before the loop
    ///   (`:1198`), so an outcome carrying no node cannot come from it;
    /// - a ceiling that bit visited *more* than its ceiling
    ///   (`totalNodesVisited > maxNodes + …`, `:373`) — a [`Why::Ceiling`]
    ///   claiming otherwise names a bound that never bit.
    pub fn defect(&self) -> Option<OutcomeDefect> {
        if self.path().is_some_and(Path::is_empty) {
            return Some(OutcomeDefect::EmptyPath);
        }
        if let Some(Why::Ceiling { visited, limit }) = self.why() {
            if visited < limit {
                return Some(OutcomeDefect::CeilingNotReached { visited, limit });
            }
        }
        None
    }

    /// The same result as a [`Progress`], and `None` for a partial.
    ///
    /// **The one case `Progress` cannot hold.** `Progress::finished` maps
    /// `Ok(path)` to `Reached::Yes`, so a partial fed through it is reported as
    /// reaching. Until `Progress` gains a constructor that takes the path's own
    /// `can_reach`, this refuses instead of lying.
    pub fn progress(&self, searched: u32) -> Option<Progress> {
        match self {
            Outcome::Found(path) => Some(Progress::finished(Ok(path.clone()), searched)),
            Outcome::Impossible(refusal) => Some(Progress::finished(Err(*refusal), searched)),
            Outcome::Partial { .. } => None,
        }
    }
}

/// What is wrong with an [`Outcome`] that could not have come from Java's
/// search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two broken values this type can see
pub enum OutcomeDefect {
    /// A path with no node in it (`AbstractPathJob.java:1181`, `:1198`).
    EmptyPath,
    /// A ceiling that claims a bound it never reached
    /// (`AbstractPathJob.java:373`).
    CeilingNotReached {
        /// The node count claimed as visited.
        visited: u32,
        /// The ceiling claimed to have bitten.
        limit: u32,
    },
}

impl OutcomeDefect {
    /// The name this defect is written under in a report.
    pub const fn name(self) -> &'static str {
        match self {
            OutcomeDefect::EmptyPath => "empty path",
            OutcomeDefect::CeilingNotReached { .. } => "ceiling not reached",
        }
    }
}

impl fmt::Display for OutcomeDefect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OutcomeDefect::EmptyPath => {
                f.write_str("empty path: finalizePath always keeps its start node")
            }
            OutcomeDefect::CeilingNotReached { visited, limit } => {
                write!(f, "ceiling not reached: {visited} visited, ceiling {limit}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pathfinding::{Node, NodeKind, at};

    fn a_path(nodes: usize) -> Path {
        Path::new(
            (0..nodes)
                .map(|i| Node::new(at(i as i32, 0, 0), NodeKind::Walk, i as f64))
                .collect(),
        )
    }

    #[test]
    fn a_planned_path_is_found_and_reaches() {
        let outcome = Outcome::of_result(Ok(a_path(3)));
        assert_eq!(outcome.verdict(), Verdict::Found);
        assert!(outcome.reaches());
        assert_eq!(outcome.length(), Some(3), "getPathLength is the node count");
        assert_eq!(outcome.start(), Some(at(0, 0, 0)));
        assert_eq!(
            outcome.end(),
            Some(at(2, 0, 0)),
            "Java's path target is the last node (:1271)"
        );
        assert_eq!((outcome.why(), outcome.refusal()), (None, None));
        assert_eq!(outcome.defect(), None);
    }

    #[test]
    fn a_refused_plan_is_impossible_and_keeps_its_reason() {
        let outcome = Outcome::of_result(Err(Refusal::Unreachable));
        assert_eq!(outcome.verdict(), Verdict::Impossible);
        assert!(!outcome.reaches());
        assert_eq!(outcome.path(), None);
        assert_eq!(outcome.length(), None, "Java guards this with hasPath()");
        assert_eq!(outcome.end(), None, "no path, no target");
        assert_eq!(outcome.refusal(), Some(Refusal::Unreachable));
        assert_eq!(outcome.why(), None, "a refusal is not a partial path");
    }

    #[test]
    fn a_partial_keeps_its_path_and_says_where_it_stopped() {
        let outcome = Outcome::partial(
            a_path(4),
            Why::Ceiling {
                visited: 8_400,
                limit: 8_000,
            },
        );
        assert_eq!(outcome.verdict(), Verdict::Partial);
        assert!(!outcome.reaches(), "a path that stops short is not usable");
        assert_eq!(outcome.length(), Some(4));
        assert_eq!(
            outcome.why(),
            Some(Why::Ceiling {
                visited: 8_400,
                limit: 8_000
            })
        );
        assert_eq!(outcome.refusal(), None, "the search did not fail, it stopped");
        assert_eq!(
            outcome.end(),
            Some(at(3, 0, 0)),
            "its target is where it actually got to"
        );
    }

    #[test]
    fn a_ceiling_refusal_and_a_partial_ceiling_carry_the_same_numbers() {
        let refused = Refusal::NodeLimit {
            visited: 8_001,
            limit: 8_000,
        };
        assert_eq!(
            Why::of_refusal(refused),
            Some(Why::Ceiling {
                visited: 8_001,
                limit: 8_000
            }),
            "the port refuses where Java returns a path, same bound"
        );
        assert_eq!(Why::of_refusal(Refusal::Unreachable), Some(Why::Exhausted));
        assert_eq!(
            Why::of_refusal(Refusal::StartBlocked { at: at(1, 2, 3) }),
            None,
            "nothing was ever searched, so nothing is partial"
        );
    }

    #[test]
    fn an_empty_path_is_a_defect_java_cannot_produce() {
        let outcome = Outcome::found(a_path(0));
        assert_eq!(outcome.length(), Some(0));
        assert_eq!(outcome.defect(), Some(OutcomeDefect::EmptyPath));
        let partial = Outcome::partial(a_path(0), Why::Exhausted);
        assert_eq!(
            partial.defect(),
            Some(OutcomeDefect::EmptyPath),
            "the defect is checked before the reason"
        );
    }

    #[test]
    fn a_ceiling_that_did_not_bite_is_a_defect() {
        let lying = Outcome::partial(a_path(2), Why::Ceiling { visited: 10, limit: 8_000 });
        assert_eq!(
            lying.defect(),
            Some(OutcomeDefect::CeilingNotReached {
                visited: 10,
                limit: 8_000
            })
        );
        let honest = Outcome::partial(a_path(2), Why::Ceiling { visited: 8_001, limit: 8_000 });
        assert_eq!(honest.defect(), None, "visited > limit is what :373 says");
        assert_eq!(
            Outcome::partial(a_path(2), Why::Exhausted).defect(),
            None,
            "a dry frontier has no bound to contradict"
        );
    }

    #[test]
    fn a_found_result_becomes_a_usable_progress() {
        let outcome = Outcome::found(a_path(2));
        let progress = outcome.progress(12).expect("found is representable");
        assert!(progress.usable(), "a path that reaches is handable");
        assert_eq!(progress.nodes(), 12, "searchedNodes");
        assert_eq!(progress.path(), outcome.path());
    }

    #[test]
    fn an_impossible_result_becomes_a_failed_progress() {
        let outcome = Outcome::impossible(Refusal::Unreachable);
        let progress = outcome.progress(40).expect("a refusal is representable");
        assert!(progress.failed() && !progress.usable());
        assert_eq!(progress.refusal(), Some(Refusal::Unreachable));
        assert_eq!(progress.nodes(), 40);
    }

    #[test]
    fn a_partial_refuses_the_progress_bridge() {
        let outcome = Outcome::partial(a_path(2), Why::Exhausted);
        assert_eq!(
            outcome.progress(9),
            None,
            "Progress::finished(Ok(..)) would claim Reached::Yes"
        );
    }

    #[test]
    fn every_verdict_has_a_name_and_only_one_reaches() {
        assert_eq!(Verdict::Found.to_string(), "found");
        assert_eq!(Verdict::Partial.to_string(), "partial");
        assert_eq!(Verdict::Impossible.to_string(), "impossible");
        assert!(Verdict::Found.reaches());
        assert!(!Verdict::Partial.reaches() && !Verdict::Impossible.reaches());
    }

    #[test]
    fn the_reasons_name_themselves() {
        assert_eq!(
            Why::Ceiling {
                visited: 8_001,
                limit: 8_000
            }
            .to_string(),
            "node ceiling: 8001 visited, ceiling 8000"
        );
        assert_eq!(Why::Exhausted.to_string(), "frontier exhausted");
        assert_eq!(OutcomeDefect::EmptyPath.name(), "empty path");
    }
}
