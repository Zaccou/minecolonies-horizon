//! The **contract** of a building event: which class it is, what it carries,
//! who writes it, in what order, and what a listener may cancel.
//!
//! Java reference: `core/colony/eventhooks/buildingEvents/` (**433 lines**: the
//! four subclasses and their parent), plus the three classes of
//! `api/eventbus/events/colony/buildings/` that are posted about a hut, plus the
//! three call sites that write them —
//! `core/entity/ai/workers/AbstractEntityAIStructureWithWorkOrder.java:398-461`,
//! `core/colony/managers/RegisteredStructureManager.java:615` and `:680`.
//!
//! ## The premise the brief states, and the half of it that is false
//!
//! The brief describes **one** thing ("les evenements de batiment") carrying a
//! building, a colony, a level and a position. Java has **two** things, and each
//! carries about half of that list:
//!
//! | | description (`Layer::Log`) | posted event (`Layer::Bus`) |
//! | --- | --- | --- |
//! | where | `core/colony/eventhooks/buildingEvents/` | `api/eventbus/events/colony/buildings/` |
//! | counts | 4 classes | 3 classes |
//! | colony | **no** — implied by the ring it sits in | yes, `AbstractColonyModEvent.java:16` |
//! | building | **no** — a position copy | yes, the live `IBuilding` |
//! | position | its own `eventPos` field | `building.getID()`, a lookup |
//! | level | **yes**, an `int` field | **no** — read off the record |
//! | name | yes, the order's translation key | **no** |
//! | day | yes, stamped on add | **no** |
//! | saved | yes | no, gone when `post` returns |
//! | who hears it | **nobody** | every subscriber of its exact class |
//! | cancellable | n/a | **no**, and no event of the mod is |
//!
//! So "what a listener may cancel" has an answer that depends entirely on the
//! layer: for the four records there is no listener to ask; for the three
//! notices there is one and it cannot refuse ([`auditeur`]). The port keeps the
//! split instead of smoothing it — a caller that wants "the level of what just
//! finished" has to come through [`Classe::Construction`] and read the record,
//! because the event it receives does not carry a number.
//!
//! ## What this module is, and what it deliberately is not
//!
//! It is a **table**, not a machine: [`Classe`] names the seven classes,
//! [`charge`] says what each carries, [`ordre`] says when each is written
//! relative to the others, [`auditeur`] says what may be done about it. Nothing
//! here posts, writes or mutates: `manager_04::building_events::complete` already
//! does the writing, and `events::bus` already does the delivery.
//!
//! The wiring is the point. Three answers already exist next door and are
//! **called**, never retyped:
//!
//! | Answer | Already ported in | This module adds |
//! | --- | --- | --- |
//! | the four registry paths, the four display names, "which order makes which" | [`crate::manager_04::building_events::Kind`] | [`Classe::kind`] |
//! | the twenty bus classes, their packages, their families | [`crate::events::topic::Topic`] | [`Classe::topic`] |
//! | the delivery rules: exact class, registration order, isolated failures | [`crate::events::bus`] | who is affected, and by what |
//! | the six writes of a completion, and its refusals | [`crate::manager_04::building_events::complete`] | the order as a queryable [`ordre::Flow`] |
//!
//! Two tables that must agree are two tables a test can compare, and
//! `tests.rs` compares them class by class — that is why the names are listed
//! twice rather than once.
//!
//! ## The files
//!
//! | File | Question |
//! | --- | --- |
//! | `classe` | which class, which layer, which package, who hears it |
//! | `charge` | what each carries, and where a position and a level are found |
//! | `ordre` | the three flows, moment by moment, and where one can stop |
//! | `auditeur` | cancel, veto, undo: the measurements that all say no |
//!
//! **Pure data**: no host call, no clock, no file, no bus. Every rule answers
//! from a `&'static str` that names the line it comes from.
//!
//! **`RAPPORT.md` carries the ledger the brief asks for** — the eighteen Java
//! artifacts of the domain, each with its entry here or the reason it has none —
//! and a test reads that file (`include_str!`) and fails if a name is missing
//! from it. [`MANQUANT.md`](MANQUANT) holds what the port cannot express.

mod auditeur;
mod charge;
mod classe;
mod ordre;

#[cfg(test)]
mod tests;

pub use auditeur::{
    cancellable, effects, mutable_field, observed, Effet, CANCEL_MARKER, CANCEL_MARKER_COUNT,
    CANCEL_MARKER_SOURCE, EXCEPTIONS_ARE_ISOLATED, HANDLER_ORDER, HANDLER_RETURNS_NOTHING,
    POST_RETURNS_NOTHING, READ_AFTER_DELIVERY,
};
pub use charge::{
    carries, fields, level_held_by, level_source, position_source, Champ, LevelSource, OrderField,
    PositionSource,
};
pub use classe::{Audience, Classe, Layer, BUS_PACKAGE, DESCRIPTION_PACKAGE};
pub use ordre::{Flow, Moment, ENTRY_REFUSAL};

/// How many concrete classes the domain has: four records and three notices.
///
/// The brief's 433 lines are the five files of `buildingEvents/`; the three
/// posted classes are 75 more lines in another package, and they are in scope
/// because "what a listener may cancel" is a question about *them*.
pub const CLASSES_IN_DOMAIN: usize = 7;

/// The three Java call sites that write the seven classes
/// (`AbstractEntityAIStructureWithWorkOrder.java:398-461`,
/// `RegisteredStructureManager.java:615`, `:680`) — one flow each, and a test
/// pins that no fourth exists.
pub const FLOWS_IN_DOMAIN: usize = 3;
