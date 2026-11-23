//! What each of the seven classes carries, and where a listener finds a
//! position and a level.
//!
//! The two layers do not carry the same *kind* of thing. A description carries
//! **copies**: a `BlockPos`, a `String`, an `int`, a `boolean` — frozen at the
//! moment it was written (`AbstractBuildingEvent.java:19-21`,
//! `AbstractEvent.java:14-15`). A posted event carries **one live object**
//! (`AbstractBuildingModEvent.java:14`), and reads the rest out of it.
//!
//! That difference is not cosmetic, and it is the reason this file exists:
//!
//! * **the position** is a field in a description and a *lookup* on a posted
//!   event (`building.getID()`, which is the hut block's position —
//!   `AbstractBuildingModEvent.java:23-25`). A listener that expects
//!   `getEventPos()` on a `BuildingAddedModEvent` will not compile against Java,
//!   and the port says which of the two a class offers.
//! * **the level** is a field in a description, and is **absent** from every
//!   posted event: the three of them carry a building and a work order, never an
//!   `int level`. A listener that wants a number has to read the record — and
//!   which record, in which state, differs per class (see [`LevelSource`]).
//!
//! Nothing here is a serialised field name: those belong to the ring
//! (`manager_04::building_events`, `eventPos`, `buildingName`, `buildingLevel`,
//! `day`, `summarize`) and this module does not write a save.

use super::classe::Classe;

/// The nine things a building event of either layer can carry.
///
/// A **field of the class**, not a serialised tag name: `Champ::Level` is
/// `AbstractBuildingEvent.level`, whose tag is `buildingLevel`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: the union of the nine fields of the five Java classes
pub enum Champ {
    /// `AbstractModEvent.eventId` — the `UUID` handed out at construction.
    EventId,
    /// `AbstractColonyModEvent.colony` — the colony, held by reference.
    Colony,
    /// `AbstractBuildingModEvent.building` — the live `IBuilding`.
    Building,
    /// `AbstractBuildingEvent.eventPos` — a copy of the hut block's position.
    Position,
    /// `AbstractBuildingEvent.buildingName` — the *translation key* of the
    /// work order type, not a player's name for the hut.
    BuildingName,
    /// `AbstractBuildingEvent.level`.
    Level,
    /// `AbstractEvent.day` — stamped by the manager when it is added, never by
    /// the caller.
    Day,
    /// `AbstractEvent.includeInSummary` — `false` for all four, written in the
    /// `super(false, …)` call.
    Summary,
    /// `BuildingConstructionModEvent.workOrder` — the completed order.
    WorkOrder,
}

impl Champ {
    /// The nine, in the order this module reads them.
    pub const ALL: [Champ; 9] = [
        Champ::EventId,
        Champ::Colony,
        Champ::Building,
        Champ::Position,
        Champ::BuildingName,
        Champ::Level,
        Champ::Day,
        Champ::Summary,
        Champ::WorkOrder,
    ];

    /// The Java field, as it is spelled in its class.
    pub fn name(self) -> &'static str {
        match self {
            Champ::EventId => "eventId",
            Champ::Colony => "colony",
            Champ::Building => "building",
            Champ::Position => "eventPos",
            Champ::BuildingName => "buildingName",
            Champ::Level => "level",
            Champ::Day => "day",
            Champ::Summary => "includeInSummary",
            Champ::WorkOrder => "workOrder",
        }
    }

    /// `fichier.java:ligne` of the field declaration — the line to read when the
    /// question is "does it really carry that?".
    pub fn source(self) -> &'static str {
        match self {
            Champ::EventId => "AbstractModEvent.java:15",
            Champ::Colony => "AbstractColonyModEvent.java:16",
            Champ::Building => "AbstractBuildingModEvent.java:14",
            Champ::Position => "AbstractBuildingEvent.java:19",
            Champ::BuildingName => "AbstractBuildingEvent.java:20",
            Champ::Level => "AbstractBuildingEvent.java:21",
            Champ::Day => "AbstractEvent.java:15",
            Champ::Summary => "AbstractEvent.java:14",
            Champ::WorkOrder => "BuildingConstructionModEvent.java:14",
        }
    }
}

/// The five fields of a description: `AbstractBuildingEvent.java:19-21` plus the
/// two of its parent, in the order `serializeNBT` writes them
/// (`AbstractEvent.java:37-38`, then `:62-64`).
static LOGGED: [Champ; 5] = [
    Champ::Position,
    Champ::BuildingName,
    Champ::Level,
    Champ::Day,
    Champ::Summary,
];

/// The three fields of `BuildingAddedModEvent` / `BuildingRemovedModEvent`: the
/// id of its parent of parent, the colony of its parent, and the building
/// (`:15`, `AbstractColonyModEvent.java:16`, `AbstractBuildingModEvent.java:14`).
static POSTED: [Champ; 3] = [Champ::EventId, Champ::Colony, Champ::Building];

/// The four of `BuildingConstructionModEvent`: the same three, plus the order
/// (`BuildingConstructionModEvent.java:14`).
static CONSTRUCTED: [Champ; 4] = [
    Champ::EventId,
    Champ::Colony,
    Champ::Building,
    Champ::WorkOrder,
];

/// What one class of the domain carries, field by field.
pub fn fields(classe: Classe) -> &'static [Champ] {
    match classe {
        Classe::Built | Classe::Upgraded | Classe::Repaired | Classe::Deconstructed => &LOGGED,
        Classe::Added | Classe::Removed => &POSTED,
        Classe::Construction => &CONSTRUCTED,
    }
}

/// Whether one class carries a field, which is the question a caller actually
/// asks ("can I read a level off this?").
pub fn carries(classe: Classe, champ: Champ) -> bool {
    fields(classe).contains(&champ)
}

/// Where the position of the hut is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: the field, or the lookup; there is no third way in Java
pub enum PositionSource {
    /// Its own `eventPos` copy (`AbstractBuildingEvent.java:19`), written by the
    /// caller and never refreshed — a record read back from a save answers the
    /// position as it was, even if the hut has moved since.
    Field,
    /// `building.getID()`, the hut block's position
    /// (`AbstractBuildingModEvent.java:23-25` hands the building over), read at
    /// the moment the listener runs.
    BuildingId,
}

/// Where a listener gets the position from.
pub fn position_source(classe: Classe) -> PositionSource {
    match classe.layer() {
        super::classe::Layer::Log => PositionSource::Field,
        super::classe::Layer::Bus => PositionSource::BuildingId,
    }
}

/// Which level of the work order a description copies, when it copies one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: the two accessors Java calls at :409 and :414/:419
pub enum OrderField {
    /// `wo.getTargetLevel()` — where the order was taking the hut.
    Target,
    /// `wo.getCurrentLevel()` — where the hut stood when the order was placed.
    Current,
}

impl OrderField {
    /// `fichier.java:ligne` of the call site.
    pub fn source(self) -> &'static str {
        match self {
            OrderField::Target => "AbstractEntityAIStructureWithWorkOrder.java:409",
            OrderField::Current => "AbstractEntityAIStructureWithWorkOrder.java:414",
        }
    }
}

/// Where the number comes from, class by class.
///
/// The four arms are four different rules and the module refuses to look like
/// one: the built event does not read the order at all, the upgraded one reads
/// the target, the other two read the current level, and the three notices carry
/// **no number whatsoever**.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: the four sources Java actually has
pub enum LevelSource {
    /// A constant written in the constructor: `1`
    /// (`BuildingBuiltEvent.java:36` — `super(false, eventPos, buildingName, 1)`).
    Constant(i32),
    /// A copy of one of the order's two levels.
    Order(OrderField),
    /// No field: the level lives in the building, which the colony still holds,
    /// and it is the **post-write** value — the level was written at `:448-449`
    /// before the post at `:456`, and `upgradeBuildingLevelToSchematicData` at
    /// `:573` before the post at `:615`.
    ///
    /// One arm of `:439-455` writes no level at all: on a `REMOVE`,
    /// `setDeconstructed` runs (`:453`) and that method only sets a flag
    /// (`AbstractSchematicProvider.java:142-145`), so the number a listener reads
    /// is the level the hut still stood at. Same source, different value — which
    /// is exactly why [`Classe::Construction`] cannot answer "was this a build or
    /// a removal?" either: the event does not say, and
    /// `events::payload::ColonieEvent::BuildingConstruction` documents that.
    LiveRecord,
    /// No field, and the object has left the colony's map: `removeBuilding`
    /// replaces the map at `RegisteredStructureManager.java:636` and posts 44
    /// lines later at `:680`, so a listener holds a detached building. The
    /// instance still answers `getBuildingLevel()`; a **lookup by position in the
    /// colony does not** — it finds nothing.
    DetachedRecord,
}

impl LevelSource {
    /// `fichier.java:ligne` of the write that makes this the answer.
    pub fn source(self) -> &'static str {
        match self {
            LevelSource::Constant(_) => "BuildingBuiltEvent.java:36",
            LevelSource::Order(field) => field.source(),
            LevelSource::LiveRecord => {
                "AbstractEntityAIStructureWithWorkOrder.java:448-449 then :456; \
                 RegisteredStructureManager.java:573 then :615"
            }
            LevelSource::DetachedRecord => "RegisteredStructureManager.java:636 then :680",
        }
    }
}

/// Where the level is, for each of the seven. Total: every class can be asked.
pub fn level_source(classe: Classe) -> LevelSource {
    match classe {
        // :36, the constant, not the order
        Classe::Built => LevelSource::Constant(crate::building::LEVEL_MIN),
        // :409
        Classe::Upgraded => LevelSource::Order(OrderField::Target),
        // :414
        Classe::Repaired => LevelSource::Order(OrderField::Current),
        // :419
        Classe::Deconstructed => LevelSource::Order(OrderField::Current),
        // :448-449 written before the post at :456
        Classe::Construction => LevelSource::LiveRecord,
        // :573 written before the post at :615
        Classe::Added => LevelSource::LiveRecord,
        // :636, the map is replaced before the post at :680
        Classe::Removed => LevelSource::DetachedRecord,
    }
}

/// The name of the record that carries the value, for a caller that wants to
/// follow the reference: the class whose field answers, or the building.
pub fn level_held_by(classe: Classe) -> &'static str {
    match level_source(classe) {
        LevelSource::Constant(_) | LevelSource::Order(_) => "AbstractBuildingEvent.java:21",
        LevelSource::LiveRecord | LevelSource::DetachedRecord => {
            "AbstractBuildingModEvent.java:14"
        }
    }
}
