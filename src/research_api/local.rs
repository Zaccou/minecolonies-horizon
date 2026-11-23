//! The queries the mod makes on **one colony's** record of the tree, and on the
//! effect strengths that follow from it.
//!
//! Java reference: `api/research/ILocalResearchTree.java` (109 lines),
//! `api/research/IResearchEffectManager.java` (36) and their implementations
//! `core/research/{LocalResearchTree,ResearchEffectManager}.java`.
//!
//! # What the interface is for
//!
//! Nine methods, and the two that are not a lookup are the two that change the
//! colony: `attemptBeginResearch` and `attemptResetResearch` (`ILocalResearchTree.java:70-79`). Those are
//! `research::progress::{begin, cancel, undo}` — the rules and the charge — and
//! they are **not** repeated here. What is left is the reading side: what is
//! running, what is finished, and the three questions that look like one.
//!
//! # Three ways to ask "is it done", and one of them lies
//!
//! | Java | Answer for an id the tree does not hold |
//! | --- | --- |
//! | `isComplete(id)` (`:108`) | **false** — a `Set::contains` |
//! | `hasCompletedResearch(id)` (`:74-85`) | **true** — "we'll act as though it was completed" |
//! | `getCompletedList()` (`:101`) | the list does not carry it |
//!
//! The second is not a typo, it is a policy: a data pack that removes a research
//! must not wall off everything downstream of it (`:80`, and the same rule is
//! `gate::requirements_met`). [`has_completed`] keeps it and says so; a caller who
//! wants plain set membership has [`is_complete`]. Every place that used the wrong
//! one is in `RAPPORT.md`.
//!
//! # The effect manager, and the promise it does not keep
//!
//! `IResearchEffectManager.getEffectStrength` documents "1 by default for
//! researches effects which do not have values configured, or zero if it isn't
//! present" (`IResearchEffectManager.java:12-17`) — and then the one
//! implementation returns **0** for anything it does not hold, with no other
//! branch (`core/research/ResearchEffectManager.java:21-30`). The port follows the
//! code: [`strength`] is `research::progress::Effects::strength`, which is 0.0 for
//! an absent effect. The promised 1.0 is kept as [`PROMISED_STRENGTH`], so the
//! discrepancy is a constant a test can point at instead of a sentence in a
//! report.
//!
//! `applyEffect` keeps the **strongest by magnitude** — equal keeps the one
//! already held, because `overrides` is a strict `>` on `Math.abs`
//! (`GlobalResearchEffect.java:130-133`) — and that is
//! `Effects::apply`'s documented rule already; [`apply`] is its name here.

use crate::research::progress::{Effects, Progress, State};
use crate::research::tree::{Research, Tree};
use crate::research::branch::Branch;

/// The strength the interface promises for a configured-but-valueless effect
/// (`IResearchEffectManager.java:12-17`). The code answers 0; see the module
/// documentation.
pub const PROMISED_STRENGTH: f64 = 1.0;

/// One research in progress, as the university window needs it: the id, how far
/// along it is, and the row behind it when the tree still holds one.
#[derive(Clone, Debug, PartialEq)]
pub struct Running<'a> {
    pub id: &'a str,
    /// The record's `progress`, in study actions (`ILocalResearch.java:16`).
    pub progress: u32,
    /// The row, when the tree holds it. A save can name a research a data pack
    /// removed; `Progress::unknown` reports those ids and this is `None` for them.
    pub research: Option<&'a Research>,
}

impl Running<'_> {
    /// How many study actions the run needs, **from the row**.
    ///
    /// `LocalResearch.research` compares against
    /// `getBranchData(this.branch).getBaseTime(this.depth)`
    /// (`core/research/LocalResearch.java:58-62`) — the **record's** branch and
    /// depth, which `Progress` stores but does not expose. For a record written by
    /// `begin` or `record` from this same tree the two readings are equal; for a
    /// save whose row moved they are not, and this accessor is then the row's
    /// answer, not the record's. `MANQUANT.md` carries the gap.
    pub fn target(&self) -> Option<u32> {
        self.research.map(Research::ticks)
    }

    /// The run as a fraction in `0.0..=1.0`, or `None` when there is no row — the
    /// GUI's progress bar, with no division by zero for the unlockable branch
    /// whose `base-time` is 0.
    pub fn share(&self) -> Option<f64> {
        let target = self.target()?;
        if target == 0 {
            return Some(0.0);
        }
        Some(f64::from(self.progress) / f64::from(target))
    }
}

/// `getResearchInProgress()` (`ILocalResearchTree.java:48`): every running
/// research, in **id order**.
///
/// Java copies a `HashMap`'s values (`LocalResearchTree.java:124-128`), so its
/// order is a hash order and changes with the map's size. The port's records are a
/// `BTreeMap` keyed by id, which is stable; a caller that needs the order the
/// studies *began* has no source for it in either tree, because neither record
/// keeps a timestamp.
pub fn in_progress<'a>(progress: &'a Progress, tree: &'a Tree) -> Vec<Running<'a>> {
    progress
        .running()
        .map(|id| Running {
            id,
            progress: progress.progress_of(id),
            research: tree.get(id),
        })
        .collect()
}

/// `getCompletedList()` (`ILocalResearchTree.java:101`): a copy of the finished ids, in id order.
pub fn completed(progress: &Progress) -> Vec<&str> {
    progress.finished().collect()
}

/// `isComplete(id)` (`ILocalResearchTree.java:108`): plain set membership, so an id the tree does
/// not hold answers **false**.
pub fn is_complete(progress: &Progress, id: &str) -> bool {
    progress.is_finished(id)
}

/// `hasCompletedResearch(id)` (`:74-85`): set membership **when the tree holds the
/// id**, and `true` when it does not.
///
/// The `tree` argument is what makes the difference visible; Java reaches the
/// same tree through the static `IGlobalResearchTree.getInstance()` (`:76`).
pub fn has_completed(progress: &Progress, tree: &Tree, id: &str) -> bool {
    if tree.get(id).is_some() {
        progress.is_finished(id)
    } else {
        true
    }
}

/// `branchFinishedHighestLevel(branch)` (`:118-122`): has this branch taken its
/// depth-6 research?
///
/// Java fills the set when a depth-6 record is **added**, whatever its state
/// (`:112-115`), so a *running* depth-6 research closes the branch too, and empties
/// it when that record is removed (`:307-310`). `Progress::branch_ceiling` is that
/// reading; this is its boolean.
pub fn branch_finished_highest_level(progress: &Progress, branch: Branch) -> bool {
    progress.branch_ceiling(branch).is_some()
}

/// `getResearch(branch, id)` (`:64-72`): the colony's record of one research, as
/// a state.
///
/// Two conditions, in this order: a record exists (a `NotStarted` reading is the
/// *absence* of one, `Progress::state`'s default), and the row the tree holds is in
/// the branch asked for. Java keys its outer map by the branch **stored in the
/// record** (`LocalResearchFactory.java:50-51`); the port compares the branch of
/// the row, because a record's branch is not exposed — the same gap as
/// [`Running::target`].
pub fn record(progress: &Progress, tree: &Tree, branch: Branch, id: &str) -> Option<State> {
    let research = tree.get(id)?;
    if research.branch != branch {
        return None;
    }
    match progress.state(id) {
        State::NotStarted => None,
        state => Some(state),
    }
}

/// `getEffectStrength(id)` (`IResearchEffectManager.java:12-17`, `ResearchEffectManager.java:21-30`): the strength a
/// colony holds for one effect, **0.0 when it holds none**.
pub fn strength(effects: &Effects, id: &str) -> f64 {
    effects.strength(id)
}

/// `applyEffect(effect)` (`IResearchEffectManager.java:24`, `ResearchEffectManager.java:32-47`): keep it if it is the strongest by magnitude.
pub fn apply(effects: &mut Effects, id: &str, strength: f64) {
    effects.apply(id, strength);
}

/// `removeAllEffects()` (`IResearchEffectManager.java:35`, `ResearchEffectManager.java:49-52`): forget every strength, so a caller can reapply
/// the whole finished list. `Progress::rebuild_effects` is the one caller that has
/// to do this (`LocalResearchTree.resetEffects`, `:318-341`).
pub fn clear_effects(effects: &mut Effects) {
    effects.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::research::progress::State;

    fn tree() -> Tree {
        Tree::load().expect("the shipped table loads")
    }

    /// An empty colony runs nothing and has finished nothing — and the two lists
    /// are empty rather than absent.
    #[test]
    fn an_empty_colony_has_nothing_to_show() {
        let tree = tree();
        let progress = Progress::new();
        assert!(in_progress(&progress, &tree).is_empty());
        assert!(completed(&progress).is_empty());
        assert!(!is_complete(&progress, "civilian/keen"));
    }

    /// One running research: its id, its progress, its row and the row's target.
    #[test]
    fn a_running_research_carries_its_progress_and_its_target() {
        let tree = tree();
        let keen = tree.get("civilian/keen").expect("civilian/keen exists");
        let mut progress = Progress::new();
        progress.record(keen, State::InProgress, 5);
        let running = in_progress(&progress, &tree);
        assert_eq!(running.len(), 1);
        assert_eq!(running[0].id, "civilian/keen");
        assert_eq!(running[0].progress, 5);
        assert_eq!(running[0].research.map(|row| row.id), Some("civilian/keen"));
        assert_eq!(running[0].target(), Some(keen.ticks()));
        assert_eq!(running[0].target(), Some(72), "depth 1, base-time 1.0");
        assert_eq!(running[0].share(), Some(5.0 / 72.0));
    }

    /// Two records come back in **id order**, not in the order they were written:
    /// Java's copy of a `HashMap` has no order at all, and the port's `BTreeMap`
    /// does.
    #[test]
    fn the_running_list_is_in_id_order() {
        let tree = tree();
        let mut progress = Progress::new();
        let swift = tree.get("civilian/swift").expect("exists");
        let bookworm = tree.get("civilian/bookworm").expect("exists");
        progress.record(swift, State::InProgress, 1);
        progress.record(bookworm, State::InProgress, 2);
        let ids: Vec<&str> = in_progress(&progress, &tree)
            .iter()
            .map(|running| running.id)
            .collect();
        assert_eq!(ids, vec!["civilian/bookworm", "civilian/swift"]);
    }

    /// A run on a research the tree no longer holds still appears, with no row —
    /// that is a save from a data pack that went away.
    #[test]
    fn a_record_for_a_row_the_tree_lost_has_no_target() {
        let tree = tree();
        let keen = tree.get("civilian/keen").expect("exists");
        let mut orphan = Progress::new();
        orphan.record(keen, State::InProgress, 3);
        // The same record read against a tree that does not hold the row.
        let empty = Tree::parse("").expect("an empty table loads");
        let running = in_progress(&orphan, &empty);
        assert_eq!(running.len(), 1);
        assert_eq!(running[0].id, "civilian/keen");
        assert_eq!(running[0].research, None);
        assert_eq!(running[0].target(), None);
        assert_eq!(running[0].share(), None);
    }

    /// The unlockable branch's `base-time` is 0, so its target is 0 and a share
    /// would divide by it. `share` answers 0.0 instead of `NaN` or a panic.
    #[test]
    fn a_zero_target_does_not_divide_by_zero() {
        let tree = tree();
        let mesh = tree.get("unlockable/stringmesh").expect("exists");
        assert_eq!(mesh.ticks(), 0, "base-time 0.0");
        let mut progress = Progress::new();
        progress.record(mesh, State::InProgress, 0);
        let running = in_progress(&progress, &tree);
        assert_eq!(running[0].share(), Some(0.0));
    }

    /// The finished list holds finished ids only, in id order.
    #[test]
    fn the_completed_list_holds_the_finished_ones() {
        let tree = tree();
        let mut progress = Progress::new();
        progress.record(tree.get("civilian/keen").unwrap(), State::Finished, 72);
        progress.record(tree.get("civilian/swift").unwrap(), State::InProgress, 9);
        assert_eq!(completed(&progress), vec!["civilian/keen"]);
        assert!(is_complete(&progress, "civilian/keen"));
        assert!(!is_complete(&progress, "civilian/swift"));
        assert!(progress.is_running("civilian/swift"));
    }

    /// The three readings of "is it done" disagree on exactly one input: an id no
    /// row holds. `isComplete` is false, `hasCompletedResearch` is true, and the
    /// completed list does not carry it.
    #[test]
    fn the_unknown_id_is_where_the_two_readings_differ() {
        let tree = tree();
        let progress = Progress::new();
        assert!(!is_complete(&progress, "civilian/removedbyadatapack"));
        assert!(has_completed(&progress, &tree, "civilian/removedbyadatapack"));
        assert!(!completed(&progress).contains(&"civilian/removedbyadatapack"));
        // And on a row the tree holds, the two agree.
        assert!(!is_complete(&progress, "civilian/keen"));
        assert!(!has_completed(&progress, &tree, "civilian/keen"));
        let mut done = Progress::new();
        done.record(tree.get("civilian/keen").unwrap(), State::Finished, 72);
        assert!(is_complete(&done, "civilian/keen"));
        assert!(has_completed(&done, &tree, "civilian/keen"));
    }

    /// `branchFinishedHighestLevel` counts a **running** depth-6 research as
    /// closing the branch (`LocalResearchTree.java:112-115`), which is the rule
    /// `canResearch` reads (`:165`).
    #[test]
    fn a_running_depth_six_research_closes_its_branch() {
        let tree = tree();
        let academic = tree.get("civilian/academic").expect("depth 6");
        assert_eq!(academic.depth, crate::research::MAX_DEPTH);
        let mut progress = Progress::new();
        assert!(!branch_finished_highest_level(&progress, Branch::Civilian));
        progress.record(academic, State::InProgress, 0);
        assert!(branch_finished_highest_level(&progress, Branch::Civilian));
        assert!(
            !branch_finished_highest_level(&progress, Branch::Combat),
            "another branch is untouched"
        );
    }

    /// `getResearch(branch, id)`: the record must exist **and** the row must be in
    /// that branch, so `civilian/moq` — a technology research filed under
    /// `civilian/` — answers only for `Technology`.
    #[test]
    fn a_local_record_is_asked_for_by_branch() {
        let tree = tree();
        let moq = tree.get("civilian/moq").expect("exists");
        let mut progress = Progress::new();
        assert_eq!(record(&progress, &tree, Branch::Technology, "civilian/moq"), None);
        progress.record(moq, State::InProgress, 1);
        assert_eq!(
            record(&progress, &tree, Branch::Technology, "civilian/moq"),
            Some(State::InProgress)
        );
        assert_eq!(record(&progress, &tree, Branch::Civilian, "civilian/moq"), None);
        assert_eq!(
            record(&progress, &tree, Branch::Technology, "civilian/nope"),
            None
        );
    }

    /// The effect strength of an effect the colony does not hold is **0.0**, which
    /// is what the code returns — not the 1.0 the interface promises.
    #[test]
    fn an_absent_effect_is_strength_zero_not_one() {
        let effects = Effects::new();
        assert_eq!(strength(&effects, "levelingmultiplier"), 0.0);
        assert_eq!(PROMISED_STRENGTH, 1.0, "what the javadoc says");
        assert_ne!(strength(&effects, "levelingmultiplier"), PROMISED_STRENGTH);
    }

    /// Applying keeps the strongest by magnitude, and an equal magnitude does not
    /// replace what is held (`overrides` is a strict `>`).
    #[test]
    fn applying_keeps_the_strongest() {
        let mut effects = Effects::new();
        apply(&mut effects, "levelingmultiplier", 0.1);
        assert_eq!(strength(&effects, "levelingmultiplier"), 0.1);
        apply(&mut effects, "levelingmultiplier", 0.5);
        assert_eq!(strength(&effects, "levelingmultiplier"), 0.5);
        apply(&mut effects, "levelingmultiplier", 0.2);
        assert_eq!(strength(&effects, "levelingmultiplier"), 0.5);
        // A negative of the same magnitude does not win either: `Math.abs` first,
        // then a strict `>`.
        apply(&mut effects, "levelingmultiplier", -0.5);
        assert_eq!(strength(&effects, "levelingmultiplier"), 0.5);
    }

    /// Clearing forgets every strength, which is what a caller who re-applies the
    /// finished list needs (`removeAllEffects`).
    #[test]
    fn clearing_forgets_every_strength() {
        let mut effects = Effects::new();
        apply(&mut effects, "levelingmultiplier", 0.5);
        apply(&mut effects, "farmingmultiplier", 0.1);
        assert_eq!(effects.len(), 2);
        clear_effects(&mut effects);
        assert!(effects.is_empty());
        assert_eq!(strength(&effects, "levelingmultiplier"), 0.0);
    }
}
