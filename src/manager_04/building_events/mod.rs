//! "A hut was built", "a hut was taken down": the four descriptions a colony
//! writes when a builder's work order ends, and the four reactions Java has to
//! them.
//!
//! Java reference: `core/colony/eventhooks/buildingEvents/` (433 lines) —
//! `AbstractBuildingEvent.java:17-123` (the three fields, the compound, the two
//! abstract parents) and the four subclasses — plus the one place that *emits*
//! them, `core/entity/ai/workers/AbstractEntityAIStructureWithWorkOrder.java:373-461`,
//! the message that goes with them
//! (`core/entity/ai/workers/builder/EntityAIStructureBuilder.java:296-333`),
//! the type-to-key table (`api/colony/workorders/WorkOrderType.java:8-33`), the
//! registry that names them
//! (`apiimp/initializer/ModColonyEventDescriptionTypeInitializer.java:32-35`) and
//! the state a finished level unlocks (`core/colony/buildings/AbstractBuilding.java:653-668`,
//! `:939-975`, `api/colony/buildings/IBuilding.java:460-467`).
//!
//! Le census des événements de bâtiment vit dans `docs/building_events_api.md` ;
//! ce module est l'écrivain ([`complete`], `complete.rs:252`), la livraison
//! est `crate::events::bus`. Voir aussi `src/_audit/ORPHELINS.md` §9
//! (l'ancienne table des événements de bâtiment, morte par construction).
//!
//! | File | Question |
//! | --- | --- |
//! | here | the four types, the registry names, and which work order makes which one |
//! | [`message`] | what the player reads, and the two keys Java picks |
//! | [`direction`] | "north-west of the town hall": Java's degrees, ported whole |
//! | [`complete`] | the write sequence of `executeSpecificCompleteActions`, and its refusals |
//!
//! **The premise the brief states, and the half of it that is false.** "Qui l'a
//! construit ou detruit" is **not in the event**. `AbstractBuildingEvent` has
//! exactly three fields — `eventPos`, `buildingName`, `level`
//! (`AbstractBuildingEvent.java:19-21`) — and no author anywhere in the file; the
//! record is written by the colony, about a position, for the colony's event
//! log. The author exists one level up: the *work order* the builder completed
//! carries `claimedBy` (the builder's hut, `AbstractWorkOrder.java:398-411`), and
//! the `BuildingConstructionModEvent` posted at `:456` hands that order over
//! (`BuildingConstructionModEvent.java:14`, `:33`). So [`message::Builder`] is
//! where a "who" lives, the description carries none, and a test pins that.
//!
//! **What a completion actually writes, in Java's order** (and the order is the
//! rule — `complete::complete` is that sequence, one call per line of `:398-460`):
//!
//! 1. the player's message (`:398` → `EntityAIStructureBuilder.java:296-333`);
//! 2. the description, **one per completion**, with a level that depends on the
//!    work order type (`:404`, `:409`, `:414`, `:419`);
//! 3. the order leaves the manager (`:424` → `AbstractBuildingStructureBuilder.java:557-561`
//!    → `AbstractWorkOrder.java:857`);
//! 4. **then** the building is looked up in the colony (`:428`) — a missing one
//!    is a log line and nothing else, so the description of step 2 survives
//!    while the level write does not;
//! 5. the level, or the teardown (`:439-455`);
//! 6. the bus event (`:456`), and only when the order was a `WorkOrderBuilding`.
//!
//! **The 4 constants that matter for a level** are not one rule but four:
//! `BUILD` writes `1` in the constructor itself (`BuildingBuiltEvent.java:36`),
//! `UPGRADE` writes `wo.getTargetLevel()` (`:409`), `REPAIR` and `REMOVE` write
//! `wo.getCurrentLevel()` (`:414`, `:419`). [`Kind::level`] keeps all four.
//!
//! **Three divergences, each named where it costs something.**
//!
//! 1. **The port's [`WorkOrder`](crate::colony::WorkOrder) has no `currentLevel`**.
//!    Java's `REPAIR`/`REMOVE` descriptions read that snapshot
//!    (`AbstractWorkOrder.java:484-487`, copied at `WorkOrderBuilding.java:73-75`),
//!    so the port reads the standing record's level instead
//!    (`crate::building::Building::level`) — the same number, because the
//!    description is written *before* the level moves (`:404` against `:448`).
//!    A caller who moves the level first gets a different description, which is
//!    why `complete` does the two in one call.
//! 2. **`WorkOrder` carries no custom name either** (`WorkOrderBuilding.java:34-40`,
//!    read at `:136-151`), so the message names the *kind's* translation key
//!    (`WorkOrder.building`) where Java would print "the player's name for that
//!    hut", and loses the `"parent / building"` prefix of `:149`.
//! 3. **A replayed completion is refused by name.** Java does not survive it: the
//!    order is gone, so `building.getWorkOrder()` is `null` and `:375` /
//!    `AbstractBuildingStructureBuilder.java:559` dereference it — an NPE, not a
//!    refusal. [`complete::Refusal::UnknownOrder`] says which id.
//!
//! **`src/persistence/workshop.rs` is the reason the colony's list is written
//! here.** That module *refuses* a colony whose light building list disagrees
//! with the records (`check_identity`, `:144-167`), so a completion that raised a
//! hut's level and left `Colony::buildings` behind would cost the whole save; the
//! level write therefore updates both, and a test pins them equal.
//!
//! **Pure data, pure rules**: no host call, no clock, no file. The bus is passed
//! in as a `&EventBus` and may be absent (`complete::Post::Unposted`). What the
//! port cannot send — the message's recipient, the statistics counter, the chunk
//! claims of a finished level — is in [`MANQUANT.md`](MANQUANT) with what it cost.

mod complete;
mod direction;
mod message;

#[cfg(test)]
mod tests;

pub use complete::{complete, Finished, Post, Refusal, RefusalSubject, Unlock};
pub use direction::Direction;
pub use message::{
    Builder, Message, Worker, KEY_BUILD_COMPLETE, KEY_MANUAL_SUFFIX, KEY_POSITION_DISTANCE,
    KEY_REMOVAL_COMPLETE, KEY_REPAIR_COMPLETE, STYLE_COLOUR,
};

use crate::colony::WorkOrder;
use crate::manager_04::events::Kind as RingKind;

/// The four registered description types, in the registry's own order
/// (`ModColonyEventDescriptionTypeInitializer.java:32-35`: built, upgraded,
/// repaired, deconstructed).
///
/// The **citizen** events next to them in that registry are
/// [`RingKind::CitizenBorn`] and friends, already ported in
/// [`super::events`]; this enum is only the four a builder's order produces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: four registrations, and a fifth would be a migration
pub enum Kind {
    /// `BuildingBuiltEvent` (`:18`).
    Built,
    /// `BuildingUpgradedEvent` (`:18`).
    Upgraded,
    /// `BuildingRepairedEvent` (`:19`).
    Repaired,
    /// `BuildingDeconstructedEvent` (`:19`).
    Deconstructed,
}

impl Kind {
    /// The four, in registry order.
    pub const ALL: [Kind; 4] = [
        Kind::Built,
        Kind::Upgraded,
        Kind::Repaired,
        Kind::Deconstructed,
    ];

    /// The path of its `ResourceLocation`, which the registry keys on
    /// (`ModColonyEventDescriptionTypeInitializer.java:32-35`) and the save
    /// writes (`EventDescriptionManager.java:111`).
    pub fn path(self) -> &'static str {
        match self {
            Kind::Built => "building_built",
            Kind::Upgraded => "building_upgraded",
            Kind::Repaired => "building_repaired",
            Kind::Deconstructed => "building_deconstructed",
        }
    }

    /// `getName()`, the string the colony event window shows
    /// (`BuildingBuiltEvent.java:48`, `BuildingUpgradedEvent.java:49`,
    /// `BuildingRepairedEvent.java:50`, `BuildingDeconstructedEvent.java:50`).
    ///
    /// Spelled with capital letters and a space in Java, and **not** a
    /// translation key: the port keeps it as an identifier for a log line, never
    /// as player text.
    pub fn java_name(self) -> &'static str {
        match self {
            Kind::Built => "Building Built",
            Kind::Upgraded => "Building Upgraded",
            Kind::Repaired => "Building Repaired",
            Kind::Deconstructed => "Building Deconstructed",
        }
    }

    /// The [`super::events::Kind`] this description is kept as, so a colony's
    /// ring holds one type of record and not two.
    pub fn ring(self) -> RingKind {
        match self {
            Kind::Built => RingKind::BuildingBuilt,
            Kind::Upgraded => RingKind::BuildingUpgraded,
            Kind::Repaired => RingKind::BuildingRepaired,
            Kind::Deconstructed => RingKind::BuildingDeconstructed,
        }
    }

    /// The type a path names, or `None` for anything else — the four only.
    pub fn from_path(path: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|kind| kind.path() == path)
    }

    /// Which description one finished work order produces:
    /// `AbstractEntityAIStructureWithWorkOrder.java:400-422`, one `case` per line.
    ///
    /// The mapping is one-to-one and total — `crate::colony::WorkType` has
    /// exactly the four values of `WorkOrderType` (`api/colony/workorders/WorkOrderType.java:8-13`)
    /// — so there is no "no description" answer to invent.
    pub fn from_work(work: crate::colony::WorkType) -> Kind {
        match work {
            crate::colony::WorkType::Build => Kind::Built,
            crate::colony::WorkType::Upgrade => Kind::Upgraded,
            crate::colony::WorkType::Repair => Kind::Repaired,
            crate::colony::WorkType::Remove => Kind::Deconstructed,
        }
    }

    /// The level the description carries.
    ///
    /// * `BUILD` — `1`, written **in the constructor**, not taken from the order
    ///   (`BuildingBuiltEvent.java:36`: `super(false, eventPos, buildingName, 1)`).
    /// * `UPGRADE` — the order's target level (`:409`).
    /// * `REPAIR` and `REMOVE` — `wo.getCurrentLevel()` (`:414`, `:419`), which is
    ///   the level the hut stood at when the order was placed
    ///   (`WorkOrderBuilding.java:73-75`). The port reads the record's level:
    ///   divergence 1 of the module note.
    pub fn level(self, order: &WorkOrder, standing_level: i32) -> i32 {
        match self {
            // BuildingBuiltEvent.java:36
            Kind::Built => crate::building::LEVEL_MIN,
            // :409
            Kind::Upgraded => order.target_level,
            // :414, :419 — `wo.getCurrentLevel()`
            Kind::Repaired | Kind::Deconstructed => standing_level,
        }
    }

    /// Whether the completion raises the hut or takes it down: the two arms of
    /// the switch at `:439-455` (`BUILD`/`UPGRADE`/`REPAIR` call
    /// `onUpgradeComplete` + `setBuildingLevel`; `REMOVE` calls
    /// `setDeconstructed`).
    pub fn takes_down(self) -> bool {
        matches!(self, Kind::Deconstructed)
    }

    /// The message key its completion sends, from the work order type's own
    /// table (`WorkOrderType.java:10-13`): **`BUILD` and `UPGRADE` share one**,
    /// which is the one place a caller could wrongly assume four keys.
    pub fn completion_key(self) -> &'static str {
        match self {
            // WorkOrderType.java:10, :11 (same constant twice)
            Kind::Built | Kind::Upgraded => message::KEY_BUILD_COMPLETE,
            // :12
            Kind::Repaired => message::KEY_REPAIR_COMPLETE,
            // :13
            Kind::Deconstructed => message::KEY_REMOVAL_COMPLETE,
        }
    }
}
