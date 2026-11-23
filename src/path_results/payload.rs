//! The two jobs that look for a **place** instead of a path: a tree to chop, a
//! pond to fish.
//!
//! Java reference: `pathresults/TreePathResult.java` (315 bytes) and
//! `pathresults/WaterPathResult.java` (693 bytes) — both are a `PathResult`
//! plus one place, and the classes are small because the interesting part is
//! *when* the place is written, which is in the jobs.
//!
//! | Rule | Java |
//! | --- | --- |
//! | the tree is recorded by the destination test itself, so reaching implies one | `PathJobFindTree.java:175`, inside `isTree`, required by `isAtDestination` (`:139-145`) |
//! | the pond, its state and the stand are written **together**, only after an inner search reached a shore | `PathJobFindWater.java:97-101` |
//! | a pond whose state is `INVALID` never gets that far | `:84` |
//! | the fisherman fishes at `(pond, parent)` | `EntityAIWorkFisherman.java:452` |
//!
//! **The port composes where Java inherits.** `TreePathResult extends PathResult`
//! and `WaterPathResult extends PathResult<PathJobFindWater>`; a Rust type
//! cannot widen that way without a second copy of the state machine, which is
//! [`crate::entity_pathfinding::Progress`]'s job. So the place is its own value
//! and the caller holds the pair — and that is what makes [`TreeFound::demand`]
//! and [`WaterFound::water`] possible at all: they only mean anything *after*
//! [`crate::path_results::Summary::reaches`], and a type that inherited the
//! result would have to ask itself.
//!
//! **`WaterPathResult.isEmpty` is never written in the Java tree.** The field is
//! declared (`WaterPathResult.java:30`), read once — `lastPathResult.isEmpty &&
//! !lastPathResult.isCancelled()` (`EntityAIWorkFisherman.java:413`) — and
//! assigned nowhere: no `PathJobFindWater` branch, no subclass, no reflection.
//! It is therefore `false` for every result that has ever existed, which makes
//! **half of that condition dead code**: the "water too far" interaction it
//! guards can only fire through its `pathResult.failedToReachDestination() &&
//! lastPathResult == null` half. The port keeps the field, because a caller
//! reads it, but it is set explicitly by [`WaterFound::nothing`] and by nothing
//! else — so the value says what the reader always believed it said.

use std::fmt;

use crate::pathfinding::Pos;
use crate::util_api::pond::PondState;

/// The tree a lumberjack job found — `TreePathResult.treeLocation`
/// (`TreePathResult.java:13`).
///
/// Java leaves the field null until the destination test records a tree, so
/// "no tree" is an ordinary answer, not an error: the lumberjack idles or widens
/// its search (`EntityAIWorkLumberjack.java:439-447`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TreeFound {
    tree: Option<Pos>,
}

impl TreeFound {
    /// A search that has not recorded a tree — the field's initial value.
    pub const fn none() -> TreeFound {
        TreeFound { tree: None }
    }

    /// A tree at this position, recorded exactly once
    /// (`getResult().treeLocation = pos.immutable()`, `PathJobFindTree.java:175`).
    pub const fn at(pos: Pos) -> TreeFound {
        TreeFound { tree: Some(pos) }
    }

    /// The tree, when one was recorded.
    pub const fn tree(&self) -> Option<Pos> {
        self.tree
    }

    /// Whether a tree was recorded — the negation of the null check the
    /// lumberjack makes (`:439`).
    pub const fn found(&self) -> bool {
        self.tree.is_some()
    }

    /// The tree, or the named reason there is none.
    ///
    /// Call it **after** the path half reached: `isAtDestination` only accepts a
    /// node whose neighbour is a tree, and `isTree` is what writes the field
    /// (`PathJobFindTree.java:139-177`), so a full search that reached and
    /// recorded nothing is a contradiction. Java does not check it — it reads
    /// the field while the result may still be computing — and the port keeps
    /// both doors: [`TreeFound::found`] for the ordinary question,
    /// [`TreeFound::demand`] for a caller that has already decided the search
    /// reached.
    pub const fn demand(&self) -> Result<Pos, PayloadDefect> {
        match self.tree {
            Some(tree) => Ok(tree),
            None => Err(PayloadDefect::NoTree),
        }
    }
}

/// The water a fisherman job found — `WaterPathResult` (`:10-31`), field for
/// field: `pond`, `parent` (the stand), `pondState`, `isEmpty`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WaterFound {
    pond: Option<Pos>,
    stand: Option<Pos>,
    state: PondState,
    empty: bool,
}

impl WaterFound {
    /// A pond, where to stand, and how good the water is — the three writes of
    /// `PathJobFindWater.java:99-101`, which happen together or not at all.
    pub const fn found(pond: Pos, stand: Pos, state: PondState) -> WaterFound {
        WaterFound {
            pond: Some(pond),
            stand: Some(stand),
            state,
            empty: false,
        }
    }

    /// A search that found no water: no pond, no stand, and `empty` true.
    pub const fn nothing() -> WaterFound {
        WaterFound {
            pond: None,
            stand: None,
            state: PondState::Invalid,
            empty: true,
        }
    }

    /// `pathResult.pond` (`:452`): the block the hook is thrown at.
    pub const fn pond(&self) -> Option<Pos> {
        self.pond
    }

    /// `pathResult.parent` (`:454`): the shore block the fisherman stands on —
    /// `path.getTarget()` of the inner shore search (`:101`).
    pub const fn stand(&self) -> Option<Pos> {
        self.stand
    }

    /// `pathResult.pondState` (`:100`), read by the fisherman as
    /// `SUBOPTIMAL` (`:295`).
    pub const fn state(&self) -> PondState {
        self.state
    }

    /// `pathResult.isEmpty` (`:31`), read at `:413`.
    pub const fn is_empty(&self) -> bool {
        self.empty
    }

    /// The pair the fisherman works from: `(pond, parent)`, `getA()` and
    /// `getB()` of `new Tuple<>(pathResult.pond, pathResult.parent)`
    /// (`EntityAIWorkFisherman.java:452`).
    ///
    /// Refused rather than patched when the payload could not come from the job:
    /// a pond with no stand (they are written together, `:99-101`), a pond whose
    /// state is `Invalid` (the job refuses those before it searches for a shore,
    /// `:84`), no pond at all (the fisherman only asks once the result reached,
    /// `:446-457`), or an `empty` pond that has one.
    pub const fn water(&self) -> Result<(Pos, Pos), PayloadDefect> {
        match (self.pond, self.stand) {
            (Some(pond), Some(stand)) => {
                if matches!(self.state, PondState::Invalid) {
                    return Err(PayloadDefect::InvalidPond);
                }
                if self.empty {
                    return Err(PayloadDefect::EmptyWithPond);
                }
                Ok((pond, stand))
            }
            (Some(_), None) => Err(PayloadDefect::PondWithoutStand),
            (None, _) => Err(PayloadDefect::NoPond),
        }
    }
}

/// What is wrong with a place a job claims to have found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the four inconsistent payloads these types can see
pub enum PayloadDefect {
    /// The search reached, and no tree was recorded — impossible for
    /// `PathJobFindTree`, whose `isAtDestination` requires `isTree` to have
    /// returned true (`:175`, `:129-136`).
    NoTree,
    /// The fisherman asked for water and the result holds no pond
    /// (`PathJobFindWater.java:99` never ran).
    NoPond,
    /// A pond without the shore block it was found with
    /// (`PathJobFindWater.java:101` writes both).
    PondWithoutStand,
    /// A pond the job could not have accepted: `pondState == INVALID` is
    /// refused before the shore search (`:84`).
    InvalidPond,
    /// A pond marked empty (`isEmpty` true and a pond set).
    EmptyWithPond,
}

impl PayloadDefect {
    /// The name this defect is written under in a report.
    pub const fn name(self) -> &'static str {
        match self {
            PayloadDefect::NoTree => "no tree",
            PayloadDefect::NoPond => "no pond",
            PayloadDefect::PondWithoutStand => "pond without stand",
            PayloadDefect::InvalidPond => "invalid pond",
            PayloadDefect::EmptyWithPond => "empty pond with a pond",
        }
    }
}

impl fmt::Display for PayloadDefect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PayloadDefect::NoTree => f.write_str("no tree: the search reached without one"),
            PayloadDefect::NoPond => f.write_str("no pond: the result holds no water"),
            PayloadDefect::PondWithoutStand => {
                f.write_str("pond without stand: the shore block was never recorded")
            }
            PayloadDefect::InvalidPond => {
                f.write_str("invalid pond: the job refuses INVALID water before a shore search")
            }
            PayloadDefect::EmptyWithPond => {
                f.write_str("empty pond with a pond: isEmpty is not meant to be written")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pathfinding::at;

    #[test]
    fn a_lumberjack_without_a_tree_idles_instead_of_failing() {
        let none = TreeFound::none();
        assert!(!none.found());
        assert_eq!(none.tree(), None);
        assert_eq!(
            none.demand(),
            Err(PayloadDefect::NoTree),
            "the caller that already knows it reached wants the reason named"
        );
    }

    #[test]
    fn the_recorded_tree_is_the_block_the_destination_test_found() {
        let found = TreeFound::at(at(12, 70, -3));
        assert!(found.found());
        assert_eq!(found.tree(), Some(at(12, 70, -3)));
        assert_eq!(found.demand(), Ok(at(12, 70, -3)));
    }

    #[test]
    fn the_pond_pair_is_written_in_javas_order() {
        let water = WaterFound::found(at(4, 62, 4), at(9, 63, 9), PondState::Valid);
        assert_eq!(water.pond(), Some(at(4, 62, 4)), "getA(): fished at");
        assert_eq!(water.stand(), Some(at(9, 63, 9)), "getB(): stood on");
        assert_eq!(
            water.water(),
            Ok((at(4, 62, 4), at(9, 63, 9))),
            "new Tuple<>(pond, parent) (:452)"
        );
        assert!(!water.is_empty(), "a found pond is not empty");
    }

    #[test]
    fn a_suboptimal_pond_is_still_fishable() {
        let water = WaterFound::found(at(1, 62, 1), at(2, 63, 2), PondState::Suboptimal);
        assert_eq!(water.state(), PondState::Suboptimal);
        assert_eq!(
            water.water(),
            Ok((at(1, 62, 1), at(2, 63, 2))),
            "flowing water is fished from the surface, not refused (:26)"
        );
    }

    #[test]
    fn water_searched_and_not_found_is_the_empty_result() {
        let nothing = WaterFound::nothing();
        assert!(nothing.is_empty());
        assert_eq!(nothing.pond(), None);
        assert_eq!(nothing.stand(), None);
        assert_eq!(nothing.state(), PondState::Invalid);
        assert_eq!(nothing.water(), Err(PayloadDefect::NoPond));
    }

    #[test]
    fn a_state_the_job_would_have_refused_is_a_defect() {
        let broken = WaterFound::found(at(1, 62, 1), at(2, 63, 2), PondState::Invalid);
        assert_eq!(
            broken.water(),
            Err(PayloadDefect::InvalidPond),
            "INVALID water never reaches :99 (:84)"
        );
    }

    #[test]
    fn the_defects_a_job_cannot_produce_are_named_not_patched() {
        let no_stand = WaterFound {
            pond: Some(at(1, 62, 1)),
            stand: None,
            state: PondState::Valid,
            empty: false,
        };
        assert_eq!(no_stand.water(), Err(PayloadDefect::PondWithoutStand));

        let empty_with_pond = WaterFound {
            pond: Some(at(1, 62, 1)),
            stand: Some(at(2, 63, 2)),
            state: PondState::Valid,
            empty: true,
        };
        assert_eq!(empty_with_pond.water(), Err(PayloadDefect::EmptyWithPond));
        assert!(empty_with_pond.is_empty(), "and it still says so");
    }

    #[test]
    fn the_defects_name_themselves() {
        assert_eq!(PayloadDefect::NoTree.name(), "no tree");
        assert_eq!(
            PayloadDefect::PondWithoutStand.to_string(),
            "pond without stand: the shore block was never recorded"
        );
        assert_eq!(
            format!("{}", PayloadDefect::EmptyWithPond),
            "empty pond with a pond: isEmpty is not meant to be written"
        );
    }
}
