//! The result of a path request: what was found, what stopped short, what could
//! not be found — and what a caller may read from it.
//!
//! Java reference: `core/entity/pathfinding/pathresults/` (3 files, 422 lines,
//! 377 of them `PathResult`) and `api/entity/pathfinding/` (5 interfaces,
//! 164 lines) for the shape a result is asked about.
//!
//! **One sentence.** A finished search is [`Outcome`] — found, partial, or
//! impossible with its reason — and [`Summary`] is what a navigator reads from
//! it: the length, the node the body walks to, and whether it arrived.
//!
//! | File | Question | Java |
//! | --- | --- | --- |
//! | [`outcome`] | found, partial, impossible — and why the search stopped | `PathResult.java:34`, `:107-118`, `AbstractPathJob.java:373-506` |
//! | [`summary`] | length, next node, arrival, the debug line, the numbers the navigator books | `PathResult.java:64`, `:141-152`, `:291-297`, `:707-729` |
//! | [`payload`] | the two jobs that look for a place: a tree, a pond | `TreePathResult.java`, `WaterPathResult.java`, `PathJobFindWater.java:97-101` |
//!
//! **What this module does not repeat**, because it is already ported and
//! tested elsewhere — the point of reading it first:
//!
//! - the **state machine** of a request (computing, following, calculated,
//!   complete, cancelled) is [`crate::entity_pathfinding::Progress`], value for
//!   value from `PathResult.java`; this module supplies the one thing it cannot
//!   hold, a path that does not reach, and [`Outcome::progress`] is the seam;
//! - the **path itself** is [`crate::pathfinding::Path`], and the question "is
//!   this path followable at all" is
//!   [`crate::pathfinding::is_walkable_path`];
//! - the **cursor** over a path is [`crate::navigation::Follower`]: one index in
//!   the port, not two. [`Summary::current`] and [`Summary::next`] only ask it;
//! - the numbers `processCompletedCalculationResult` books (`:709-729`) live in
//!   [`crate::navigation::Calculated`], and [`Summary::to_calculated`] is
//!   the bridge between the two — it was missing;
//! - whether a shore is a pond at all is [`crate::util_api::pond`], which owns
//!   [`crate::util_api::pond::PondState`] for the whole port. This module does
//!   not define a second one.
//!
//! **What it refuses, each with its reason.**
//!
//! - **The future and the executor** (`startJob`, `processCalculationResults`,
//!   `PathResult.java:215-309`): the mod is wasm (`Cargo.toml`, `lib.rs`), so
//!   there is no thread to submit to and no `Future` to poll. The search runs on
//!   the caller's thread, inside the hook that asked for it; a caller that wants
//!   to spread it over ticks owns that loop. `MANQUANT.md` §1.
//! - **The debug watchers** (`addTrackingPlayer`, `checkDebugging`,
//!   `:186-272`): not an SDK gap — `player(uuid)` (`host/players.rs:18`) and
//!   `player_tell` (`:648`) exist — but a **scope** one: the search keeps no
//!   debug node list to send, and the port has no viewer to send it to.
//!   `MANQUANT.md` §2.
//! - **The job back-reference** (`setJob`/`getJob`, `:170-183`): Java's
//!   `PathResult<T extends AbstractPathJob>` and `AbstractPathJob.getResult()`
//!   point at each other. In the port the job owns its result, so the reference
//!   goes one way only and a cycle cannot exist.
//! - **`isCalculatingPath`** (`:316-319`): it is `PathResult.isComputing` plus
//!   a look at the future's `isDone()`, and with no future it is
//!   [`crate::entity_pathfinding::Progress::computing`]. Not written twice.
//! - **`IStuckHandlerEntity.canBeStuck`** (`IStuckHandlerEntity.java:13-16`): a
//!   default method returning `true`, for an entity that must not be judged
//!   stuck. No ported entity implements it yet, and
//!   [`crate::entity_pathfinding::StuckHandler`] takes its facts from the
//!   caller, so there is nothing to override. Named in `MANQUANT.md` §3 rather
//!   than added as an unused trait.
//!
//! **No host call anywhere in this module**, like `pathfinding`,
//! `entity_pathfinding`, `pathfinding_proxy` and `navigation`: it carries
//! values and rules, and every world question is the caller's. That is what
//! lets each rule below be checked on the host target with no game, no wasm and
//! no prepared resources.

mod outcome;
mod payload;
mod summary;

#[cfg(test)]
mod tests;

pub use outcome::{Outcome, OutcomeDefect, Verdict, Why};
pub use payload::{PayloadDefect, TreeFound, WaterFound};
pub use summary::Summary;
