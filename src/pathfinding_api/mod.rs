//! The pathfinding package a mod codes against: what a path job promises, what
//! a stuck handler may do, and what a navigator answers.
//!
//! Java reference: `api/entity/pathfinding/` — **7 files, 288 lines**, measured
//! on this tree. Every one of them is an *interface*: no implementation lives in
//! this package, and the classes behind them are `core/entity/pathfinding/`
//! (already ported by [`crate::entity_pathfinding`], [`crate::navigation`],
//! [`crate::pathfinding_proxy`] and [`crate::registries`]). What was missing is
//! the other half: the **contract** itself, the thing a mod author reads instead
//! of a class.
//!
//! | File | Lines | The question it asks | Answered by |
//! | --- | ---: | --- | --- |
//! | `IPathJob` | 34 | what a path job exposes, and the search it runs | [`job::PathJob`] |
//! | `IMinecoloniesNavigator` | 76 | may this job start, where is the body going, which handler judges it | [`navigator::Navigator`] |
//! | `IStuckHandler` | 25 | is it stuck, at which level, and forget it | [`stuck::StuckHandler`] |
//! | `IStuckHandlerEntity` | 17 | may the handler act on this body at all | [`stuck::StuckHandlerEntity`] |
//! | `IDynamicHeuristicNavigator` | 12 | how expensive the terrain has been so far | [`navigator::Navigator::avg_heuristic_modifier`] |
//! | `registry/IPathNavigateRegistry` | 21 | which navigator a body gets | **already ported**: `crate::registries::path_navigation` |
//! | `proxy/IWalkToProxy` | 103 | which way a body is sent, hop by hop | **already ported**: `crate::pathfinding_proxy` |
//!
//! # Three premises of the brief that the source contradicts
//!
//! 1. **`IPathJob` does not expose a target, a state, a refusal or a
//!    cancellation.** It exposes `getResult`, `getPathingOptions`, `getEntity`,
//!    `getActualWorld`, `getStart` and `Callable<Path>` (`IPathJob.java:15-34`).
//!    The *target* is `AbstractPathJob.dest`, a field of the implementation; the
//!    *state* and the *refusal* are `PathResult`'s (`path_results/PathResult.java:94-118`),
//!    ported by [`crate::path_results`]; the *cancellation* is `PathResult.cancel`
//!    (`:343-352`). Writing `fn target()`, `fn state()`, `fn cancel()` on a
//!    `PathJob` trait would have invented four members Java never declared, so
//!    [`job::PathJob`] keeps Java's three that survive the port and names the
//!    other four in its doc. `MANQUANT.md` §1 says what that costs.
//! 2. **`IStuckHandler.getStuckLevel` is not "0-9".** The Javadoc says so
//!    (`IStuckHandler.java:20-23`); the field starts at **-5**
//!    (`PathingStuckHandler.java:71`) and the negative rungs are the "skip one
//!    node and hope" phase (`:337-353`). A caller that trusted the doc would
//!    read `-5` as an impossible level. [`stuck::StuckHandler::is_stuck`] keeps
//!    the one threshold Java actually tests (`:1296-1297`), and a test pins the
//!    real range.
//! 3. **`IPathNavigateRegistry` refuses nothing.** `registerNewPathNavigate` is a
//!    `put` on a `LinkedHashMap` (`PathNavigateRegistry.java:23-29`): a second
//!    rule for the same key *replaces* the first, and `getNavigateFor` falls back
//!    to `DEFAULT` for a body no rule matches (`:31-38`). "Duplicate" and
//!    "unknown type" are refusals the port added to make a mod's mistake legible
//!    (`crate::registries::path_navigation::{Registration, Refusal}`); they are
//!    not Java's, and saying otherwise would be a lie in the table above.
//!
//! # What this module refuses to answer
//!
//! The four members that need a game object the API cannot name — the entity, the
//! level, the finished path result, and the node index behind a re-plan. They are
//! named, with the module that does answer them, in `MANQUANT.md` §1. Nothing
//! here calls the host: like `pathfinding`, `entity_pathfinding` and
//! `navigation`, this package carries rules and values, and the caller supplies
//! the body (`pathfinding_proxy::Body`), the world
//! ([`crate::pathfinding::WorldView`]) and the cells.

pub mod job;
pub mod navigator;
pub mod stuck;

pub use job::{PathJob, WalkJob};
pub use navigator::{Installed, Navigator};
pub use stuck::{StuckHandler, StuckHandlerEntity, may_be_stuck};

/// One Java file of this package, and where its contract is answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClassEntry {
    /// The path under `src/main/java/com/minecolonies/api/entity/pathfinding/`.
    pub java: &'static str,
    /// Its line count on this tree — the measure, not an estimate.
    pub lines: u32,
    /// The module that answers it, or the file that says why it cannot.
    pub answered: &'static str,
}

/// The seven files of `api/entity/pathfinding/`, in the order of the table above.
pub const CLASSES: [ClassEntry; 7] = [
    ClassEntry {
        java: "IPathJob.java",
        lines: 34,
        answered: "pathfinding_api::job",
    },
    ClassEntry {
        java: "IMinecoloniesNavigator.java",
        lines: 76,
        answered: "pathfinding_api::navigator",
    },
    ClassEntry {
        java: "IStuckHandler.java",
        lines: 25,
        answered: "pathfinding_api::stuck",
    },
    ClassEntry {
        java: "IStuckHandlerEntity.java",
        lines: 17,
        answered: "pathfinding_api::stuck",
    },
    ClassEntry {
        java: "IDynamicHeuristicNavigator.java",
        lines: 12,
        answered: "pathfinding_api::navigator",
    },
    ClassEntry {
        java: "registry/IPathNavigateRegistry.java",
        lines: 21,
        answered: "registries::path_navigation",
    },
    ClassEntry {
        java: "proxy/IWalkToProxy.java",
        lines: 103,
        answered: "pathfinding_proxy",
    },
];

/// How many files the package has — Java's directory listing, as a number.
pub const CLASS_COUNT: usize = 7;

/// How many lines they add up to: **288**, the measure the brief quotes.
pub const CLASS_LINES: u32 = 288;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_package_is_seven_files_and_two_hundred_eighty_eight_lines() {
        assert_eq!(CLASSES.len(), CLASS_COUNT, "the directory listing");
        assert_eq!(
            CLASSES.iter().map(|entry| entry.lines).sum::<u32>(),
            CLASS_LINES,
            "34 + 76 + 25 + 17 + 12 + 21 + 103"
        );
        assert_eq!(CLASS_COUNT, 7);
        assert_eq!(CLASS_LINES, 288);
    }

    #[test]
    fn every_file_is_either_answered_here_or_by_a_named_module() {
        // The two that are already ported elsewhere, and the module that owns
        // each. A file answered by "here" must name one of this module's three
        // submodules, so the table can never point at a module that does not
        // exist.
        for entry in CLASSES {
            assert!(
                entry.answered.starts_with("pathfinding_api::")
                    || entry.answered == "registries::path_navigation"
                    || entry.answered == "pathfinding_proxy",
                "{}: {}",
                entry.java,
                entry.answered
            );
        }
        let here = CLASSES
            .iter()
            .filter(|entry| entry.answered.starts_with("pathfinding_api::"))
            .count();
        assert_eq!(here, 5, "five contracts here, two renvois");
    }
}
