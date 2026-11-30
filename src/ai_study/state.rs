//! The states `EntityAIStudy` puts the student in, and the refusals it names.
//!
//! Java reference: `api/entity/ai/statemachine/states/AIWorkerState.java`, one enum
//! for **every** trade (127 values). `EntityAIStudy` adds **no** state of its own: its
//! three constructor targets are `IDLE` (`AIWorkerState.java:15`), `START_WORKING`
//! (`:31`) and `STUDY` (`:439`), and the gathering detour is
//! `GATHERING_REQUIRED_MATERIALS` (`:310`). `STUDY` is also the researcher's
//! (`EntityAIWorkResearcher.java:52`) and the pupil's (`EntityAIWorkPupil.java:76`) —
//! one constant, three AIs — which is why nothing here claims it exclusively.
//!
//! **Why `Base(...)` and not a second copy.** `crate::ai::state::WorkerState` already
//! names the eighteen base states this port gives a table to, and that enum belongs to
//! `crate::ai` (this module writes only inside `src/ai_study`). A base state is
//! [`StudyState::Base`] wrapping the `WorkerState` the AI module already knows;
//! [`StudyState::worker`] gives it back, and no state is spelled twice.
//!
//! **What is *not* here.** The behaviour of a base state — dumping the inventory,
//! waiting for a request, pausing — is `crate::ai::worker::register_base`. This table
//! enters and leaves those states and says so; re-implementing them would be a second
//! copy of a table that already exists and is already tested (`MANQUANT.md` §1 writes
//! down the seam this leaves).

use core::fmt;

use crate::ai::state::WorkerState;

/// One state of the student's table: a base state handed back to `crate::ai`, or the
/// one state this trade shares.
///
/// Java reference: the constant's declaration line is what
/// [`StudyState::java_declaration`] reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
// exhaustive: the five base states this table enters or leaves plus STUDY itself
pub enum StudyState {
    /// A state of `crate::ai::state::WorkerState` — `IDLE`, `START_WORKING`,
    /// `INVENTORY_FULL`, `PAUSED`, `GATHERING_REQUIRED_MATERIALS`.
    Base(WorkerState),
    /// `STUDY` (`AIWorkerState.java:439`) — walk to a bookshelf of the library and
    /// study there for one pass (`EntityAIStudy.java:77`, `:108-189`).
    Study,
}

impl StudyState {
    /// Every state this table can hold in force: the five base states it enters or
    /// leaves, then `STUDY` in `AIWorkerState`'s order.
    ///
    /// `NEEDS_ITEM` is deliberately absent: `EntityAIStudy` does create a request
    /// (`:158`), but the diversion into `NEEDS_ITEM` is the base class's AI-blocking
    /// event target (`AbstractEntityAIBasic.java:236-239`) and its exit is the base
    /// class's `waitForRequests` loop (`:534-546`, `:238`). This table never returns
    /// it itself, so claiming an exit here would be a guess about the request system
    /// (`MANQUANT.md` §2).
    pub const ALL: [StudyState; 6] = [
        StudyState::Base(WorkerState::Idle),
        StudyState::Base(WorkerState::StartWorking),
        StudyState::Base(WorkerState::InventoryFull),
        StudyState::Base(WorkerState::Paused),
        StudyState::Base(WorkerState::GatheringRequiredMaterials),
        StudyState::Study,
    ];

    /// Java's identifier (`AIWorkerState.java`), which is what a state history or the
    /// citizen's nametag shows (`AbstractEntityAIBasic.java:475`).
    pub fn java(self) -> &'static str {
        match self {
            StudyState::Base(state) => state.java_name(),
            StudyState::Study => "STUDY",
        }
    }

    /// The line that declares this state, `AIWorkerState.java:<line>`.
    pub fn java_declaration(self) -> &'static str {
        match self {
            StudyState::Base(_) => "crate::ai::state::WorkerState (see AIWorkerState.java)",
            StudyState::Study => "AIWorkerState.java:439",
        }
    }

    /// `AIWorkerState.isOkayToEat` — the flag `AbstractAISkeleton.canBeInterrupted()`
    /// returns (`AbstractAISkeleton.java:126-129`), which `inventoryNeedsDump` reads
    /// (`AbstractEntityAIBasic.java:411`).
    ///
    /// `STUDY(true)` (`:439`) is constructed with the flag at `true`, so a studying
    /// student can still be interrupted to eat. `GATHERING_REQUIRED_MATERIALS` is
    /// `true` too (`:310`) — only `INVENTORY_FULL` (`:23`) is a "must finish" state.
    pub fn okay_to_eat(self) -> bool {
        match self {
            StudyState::Base(state) => state.okay_to_eat(),
            StudyState::Study => true,
        }
    }

    /// The `WorkerState` behind a base state, `None` for `STUDY`.
    pub fn worker(self) -> Option<WorkerState> {
        match self {
            StudyState::Base(state) => Some(state),
            StudyState::Study => None,
        }
    }
}

impl fmt::Display for StudyState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.java())
    }
}

/// Why the student's pass does not go further, named.
///
/// Java has no such type: each branch that cannot proceed does `return getState()`
/// (or `return GATHERING_REQUIRED_MATERIALS`) and the reason stays in the shape of
/// the `if`. A player asking "why is my student standing at the door" needs it, and a
/// test asserting on a state sequence needs to know *which* branch held, so every
/// variant carries the line that decides it.
///
/// **A refusal is not a failure.** Three of these are recorded on a pass that still
/// *acts* ([`StudyRefusal::still_acts`]): a walk that ran out of budget still studies
/// where it stands (`EntityAIStudy.java:117-122`), a library holding a study item
/// still sends the student to fetch it (`:146-150`), and a student with no study item
/// at all still makes the request and rolls for Intelligence (`:151-162`). They are
/// named so the caller can tell those healthy detours from the two true stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: one variant per branch of the two methods that can stop or degrade
pub enum StudyRefusal {
    /// `walkToBuilding()` answered false (`EntityAIStudy.java:198-200`): the citizen
    /// is still walking to its library. The test is Java's
    /// `BlockPosUtil.dist(...) <= BUILDING_REACH_DIST` = 4
    /// (`EntityNavigationUtils.java:20`, `:123`), **not** the 7 of `walkToWorkPos`.
    NotAtBuilding,
    /// `walkToSafePos(studyPos)` answered false, and `walkDelay` is still under
    /// `STUDY_DELAY` (`EntityAIStudy.java:117-120`): one more second of walking to the
    /// shelf. The reach is 4 (`AbstractEntityAIBasic.java:830-832`), unlike the
    /// researcher's `walkToWorkPos` reach of 7 (`:800-808`).
    NotAtBookshelf,
    /// The walk budget ran out — `walkDelay` stopped growing at `STUDY_DELAY` — so the
    /// pass studies wherever the student stands (`EntityAIStudy.java:122`). It still
    /// acts.
    WalkAbandoned,
    /// A registered study item sits in one of the library's racks
    /// (`EntityAIStudy.java:146-150`): the student goes to fetch it
    /// (`GATHERING_REQUIRED_MATERIALS`) instead of requesting one. It still acts.
    StudyItemInBuilding,
    /// The student holds no study item (`EntityAIStudy.java:140`): it creates the
    /// `StackList` request and rolls the default `ONE_IN_X_CHANCE` Intelligence
    /// attempt (`:158-162`). It still acts.
    NoStudyItemOnHand,
}

impl StudyRefusal {
    /// Whether the pass that recorded this refusal still changed something — an
    /// order, a fetch or an Intelligence roll.
    pub fn still_acts(self) -> bool {
        matches!(
            self,
            StudyRefusal::WalkAbandoned
                | StudyRefusal::StudyItemInBuilding
                | StudyRefusal::NoStudyItemOnHand
        )
    }
}

impl fmt::Display for StudyRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            StudyRefusal::NotAtBuilding => "not at the library",
            StudyRefusal::NotAtBookshelf => "not at the bookshelf yet",
            StudyRefusal::WalkAbandoned => "walk abandoned, studying here",
            StudyRefusal::StudyItemInBuilding => "study item in the library",
            StudyRefusal::NoStudyItemOnHand => "no study item on hand",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn study_is_the_one_state_of_the_trade_and_it_may_be_interrupted() {
        // `AIWorkerState.java:439` — `STUDY(true)`.
        assert_eq!(StudyState::Study.java(), "STUDY");
        assert_eq!(
            StudyState::Study.java_declaration(),
            "AIWorkerState.java:439"
        );
        assert!(StudyState::Study.okay_to_eat());
        assert_eq!(StudyState::Study.worker(), None);
        assert_eq!(StudyState::Study.to_string(), "STUDY");
    }

    #[test]
    fn the_gathering_detour_is_a_base_state_that_may_be_interrupted() {
        // `AIWorkerState.java:310`; `AbstractEntityAIBasic.java:242` registers it and
        // `getNeededItem` returns `getStateAfterPickUp()` (`:323-326`).
        let gathering = StudyState::Base(WorkerState::GatheringRequiredMaterials);
        assert_eq!(gathering.java(), "GATHERING_REQUIRED_MATERIALS");
        assert_eq!(
            gathering.worker(),
            Some(WorkerState::GatheringRequiredMaterials)
        );
        assert!(gathering.okay_to_eat());
        // `INVENTORY_FULL` (`:23`) is the one state that may not be interrupted from.
        assert!(!StudyState::Base(WorkerState::InventoryFull).okay_to_eat());
    }

    #[test]
    fn all_lists_the_five_base_states_this_table_touches_then_study() {
        assert_eq!(StudyState::ALL.len(), 6);
        assert_eq!(StudyState::ALL[0].java(), "IDLE");
        assert_eq!(StudyState::ALL[1].java(), "START_WORKING");
        assert_eq!(StudyState::ALL[2].java(), "INVENTORY_FULL");
        assert_eq!(StudyState::ALL[3].java(), "PAUSED");
        assert_eq!(StudyState::ALL[4].java(), "GATHERING_REQUIRED_MATERIALS");
        assert_eq!(StudyState::ALL[5], StudyState::Study);
        // `NEEDS_ITEM` is the base table's, not this one's.
        assert!(
            !StudyState::ALL
                .iter()
                .any(|state| state.java() == "NEEDS_ITEM")
        );
    }

    #[test]
    fn only_the_three_healthy_detours_still_act() {
        // The two stops are the walk to the hut and the walk to the shelf.
        assert!(!StudyRefusal::NotAtBuilding.still_acts());
        assert!(!StudyRefusal::NotAtBookshelf.still_acts());
        assert!(StudyRefusal::WalkAbandoned.still_acts());
        assert!(StudyRefusal::StudyItemInBuilding.still_acts());
        assert!(StudyRefusal::NoStudyItemOnHand.still_acts());
    }
}
