//! Which Java class this is, which layer it lives on, and who can hear it.
//!
//! The domain has **two layers that look alike and behave differently**, and the
//! whole module hangs on that split:
//!
//! * a **description** (`core/colony/eventhooks/buildingEvents/`) is a *record*.
//!   It carries copies — a position, a name, a level, a day — is written into the
//!   colony's ring (`EventDescriptionManager.java:53-69`), survives the save
//!   (`:104-117`), and **has no listener at all**: nothing is called when one is
//!   added, and the only reader is the colony event window.
//! * a **posted event** (`api/eventbus/events/colony/buildings/`) is a *notice*.
//!   It carries the live `IBuilding` and no level, no name, no day; it is
//!   delivered to every subscriber of its exact class
//!   (`DefaultEventBus.java:32`) and is gone the moment `post` returns.
//!
//! [`Classe`] is the union of the seven concrete classes of the two packages, so
//! a caller can ask one question ("what level does this event tell me?") of
//! either layer. It **does not re-list what the other modules already know**: the
//! four registry paths and the four display names come from
//! [`crate::manager_04::building_events::Kind`], and the three class names come
//! from [`crate::events::topic::Topic`]. Two tables that must agree are two
//! tables a test can compare, and `tests.rs` compares them.

use crate::events::topic::Topic;
use crate::manager_04::building_events::Kind;

/// The package of the four descriptions
/// (`core/colony/eventhooks/buildingEvents/`).
pub const DESCRIPTION_PACKAGE: &str =
    "com.minecolonies.core.colony.eventhooks.buildingEvents";

/// The package of the three posted events
/// (`api/eventbus/events/colony/buildings/`).
pub const BUS_PACKAGE: &str = "com.minecolonies.api.eventbus.events.colony.buildings";

/// What kind of thing a class is: the split the module is built on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: two layers, and a third would be a new Java package
pub enum Layer {
    /// A save-backed record (`IColonyEventDescription`).
    Log,
    /// A notice on the mod bus (`AbstractBuildingModEvent`).
    Bus,
}

impl Layer {
    /// Whether Java writes it to the colony's compound
    /// (`EventDescriptionManager.java:108-115` only walks the ring).
    pub fn is_persisted(self) -> bool {
        matches!(self, Layer::Log)
    }

    /// Whether a listener is called when it happens
    /// (`DefaultEventBus.java:30-51` only ever sees posted events).
    pub fn is_delivered(self) -> bool {
        matches!(self, Layer::Bus)
    }
}

/// Who hears the event.
///
/// The answer is decided by the layer and by nothing else: no description is
/// posted anywhere, so no subscription can reach one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: mirrors the two layers
pub enum Audience {
    /// Nobody. The record is read back from the save by the colony event window.
    Nobody,
    /// Every subscriber of its **exact** class, and only that class
    /// (`DefaultEventBus.java:32` looks up `event.getClass()`; a subscription to
    /// `AbstractBuildingModEvent` matches nothing — see
    /// [`crate::events::bus::Inert::Family`]).
    ExactClass,
}

/// The seven concrete classes of the building event domain: the four a builder's
/// work order writes, and the three the colony posts about a hut.
///
/// Registry order for the first four (`ModColonyEventDescriptionTypeInitializer.java:32-35`:
/// built, upgraded, repaired, deconstructed); package order for the last three
/// (`AbstractBuildingModEvent`'s three subclasses, `BuildingAddedModEvent.java:8`,
/// `BuildingConstructionModEvent.java:9`, `BuildingRemovedModEvent.java:8`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: seven registrations and three subclasses, both closed in Java
pub enum Classe {
    /// `BuildingBuiltEvent` — a hut reached level 1.
    Built,
    /// `BuildingUpgradedEvent` — a standing hut grew.
    Upgraded,
    /// `BuildingRepairedEvent` — a damaged hut was restored at its level.
    Repaired,
    /// `BuildingDeconstructedEvent` — a hut was taken down.
    Deconstructed,
    /// `BuildingAddedModEvent` — a building entered the colony's manager.
    Added,
    /// `BuildingConstructionModEvent` — a `WorkOrderBuilding` finished.
    Construction,
    /// `BuildingRemovedModEvent` — a building left the colony's manager.
    Removed,
}

impl Classe {
    /// The seven, in Java's order: the four logged, then the three posted.
    pub const ALL: [Classe; 7] = [
        Classe::Built,
        Classe::Upgraded,
        Classe::Repaired,
        Classe::Deconstructed,
        Classe::Added,
        Classe::Construction,
        Classe::Removed,
    ];

    /// The four a work order writes (`AbstractEntityAIStructureWithWorkOrder.java:404-419`).
    pub const LOGGED: [Classe; 4] = [
        Classe::Built,
        Classe::Upgraded,
        Classe::Repaired,
        Classe::Deconstructed,
    ];

    /// The three the colony posts (`RegisteredStructureManager.java:615`, `:680`,
    /// `AbstractEntityAIStructureWithWorkOrder.java:456`).
    pub const POSTED: [Classe; 3] = [Classe::Added, Classe::Construction, Classe::Removed];

    /// The layer it lives on. See the module note: this is the split.
    pub fn layer(self) -> Layer {
        match self {
            Classe::Built | Classe::Upgraded | Classe::Repaired | Classe::Deconstructed => {
                Layer::Log
            }
            Classe::Added | Classe::Construction | Classe::Removed => Layer::Bus,
        }
    }

    /// Who hears it — [`Audience::Nobody`] for the four records.
    pub fn audience(self) -> Audience {
        match self.layer() {
            Layer::Log => Audience::Nobody,
            // DefaultEventBus.java:32
            Layer::Bus => Audience::ExactClass,
        }
    }

    /// The Java simple name, as the JVM spells it.
    ///
    /// The four are plain lookups because [`Kind`] carries the *display* name
    /// ("Building Built") and not the class name; the three come from
    /// [`Topic`], which is where the bus already keeps them.
    pub fn simple_name(self) -> &'static str {
        match self {
            Classe::Built => "BuildingBuiltEvent",
            Classe::Upgraded => "BuildingUpgradedEvent",
            Classe::Repaired => "BuildingRepairedEvent",
            Classe::Deconstructed => "BuildingDeconstructedEvent",
            Classe::Added => "BuildingAddedModEvent",
            Classe::Construction => "BuildingConstructionModEvent",
            Classe::Removed => "BuildingRemovedModEvent",
        }
    }

    /// The binary name, package included — what a Java `subscribe` writes.
    pub fn java_class(self) -> &'static str {
        match self {
            Classe::Built => {
                "com.minecolonies.core.colony.eventhooks.buildingEvents.BuildingBuiltEvent"
            }
            Classe::Upgraded => {
                "com.minecolonies.core.colony.eventhooks.buildingEvents.BuildingUpgradedEvent"
            }
            Classe::Repaired => {
                "com.minecolonies.core.colony.eventhooks.buildingEvents.BuildingRepairedEvent"
            }
            Classe::Deconstructed => {
                "com.minecolonies.core.colony.eventhooks.buildingEvents.BuildingDeconstructedEvent"
            }
            Classe::Added => {
                "com.minecolonies.api.eventbus.events.colony.buildings.BuildingAddedModEvent"
            }
            Classe::Construction => {
                "com.minecolonies.api.eventbus.events.colony.buildings.BuildingConstructionModEvent"
            }
            Classe::Removed => {
                "com.minecolonies.api.eventbus.events.colony.buildings.BuildingRemovedModEvent"
            }
        }
    }

    /// The package, which is also what tells the two layers apart on sight.
    pub fn package(self) -> &'static str {
        match self.layer() {
            Layer::Log => DESCRIPTION_PACKAGE,
            Layer::Bus => BUS_PACKAGE,
        }
    }

    /// `fichier.java:ligne` of the `class` line itself, so the entry can be found
    /// without searching.
    pub fn declared_at(self) -> &'static str {
        match self {
            Classe::Built => "BuildingBuiltEvent.java:13",
            Classe::Upgraded => "BuildingUpgradedEvent.java:13",
            Classe::Repaired => "BuildingRepairedEvent.java:13",
            Classe::Deconstructed => "BuildingDeconstructedEvent.java:13",
            Classe::Added => "BuildingAddedModEvent.java:8",
            Classe::Construction => "BuildingConstructionModEvent.java:9",
            Classe::Removed => "BuildingRemovedModEvent.java:8",
        }
    }

    /// The port's description kind for the four records, [`None`] for the three
    /// notices (they are not in that ring at all).
    ///
    /// **This is `manager_04::building_events::Kind`, not `manager_04::Kind`.**
    /// The latter is the *ring's* nine-way kind (`manager_04::events::Kind`),
    /// re-exported at the root of the module and carrying the four building
    /// entries among five citizen ones; it has `path` and no display name. The
    /// type below is the four-way one that owns `java_name`
    /// (`manager_04/building_events/mod.rs:149`), `from_work` (`:180`) and
    /// `level` (`:198`), which is what a building event contract is about.
    pub fn kind(self) -> Option<Kind> {
        match self {
            Classe::Built => Some(Kind::Built),
            Classe::Upgraded => Some(Kind::Upgraded),
            Classe::Repaired => Some(Kind::Repaired),
            Classe::Deconstructed => Some(Kind::Deconstructed),
            Classe::Added | Classe::Construction | Classe::Removed => None,
        }
    }

    /// The port's bus topic for the three notices, [`None`] for the four records.
    pub fn topic(self) -> Option<Topic> {
        match self {
            Classe::Built | Classe::Upgraded | Classe::Repaired | Classe::Deconstructed => None,
            Classe::Added => Some(Topic::BuildingAdded),
            Classe::Construction => Some(Topic::BuildingConstruction),
            Classe::Removed => Some(Topic::BuildingRemoved),
        }
    }

    /// The `ResourceLocation` path the registry keys it by
    /// (`ModColonyEventDescriptionTypeInitializer.java:32-35`), and [`None`] for
    /// a notice — a posted class is never registered, so no save ever names it.
    pub fn event_type_id(self) -> Option<&'static str> {
        self.kind().map(Kind::path)
    }

    /// The class a save's path names, or [`None`] for anything the registry does
    /// not hold — including the three notices, which no save can name.
    ///
    /// No suffix guessing: only the four exact paths answer
    /// (`EventDescriptionManager.java:91` looks the registry up and skips a
    /// miss, it never falls back).
    pub fn from_event_type_id(path: &str) -> Option<Classe> {
        Classe::LOGGED
            .into_iter()
            .find(|classe| classe.event_type_id() == Some(path))
    }
}
