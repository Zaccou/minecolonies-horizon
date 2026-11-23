//! Why the public surface said no, named.
//!
//! Java reference: `api/colony/buildings/`, one line per variant. **No variant is
//! invented**: each is a `null`, a `-1`, a silent `return` or a thrown
//! `IllegalStateException` in the source, and the port turns each into a name so a
//! log line and a test can tell two refusals apart.
//!
//! **A refusal is not a player message.** The `lang` keys are Java's
//! (`WARNING_*`, `BUILDER_NECESSARY`) and they live in `assets/minecolonies/lang/`,
//! which this module does not own. A name here is namespaced like a registry entry
//! so it can never be mistaken for a sentence.
//!
//! **What this enum wraps instead of restating.** The rules of a module — not on
//! this hut, not built yet, full, not an assignment, not a crafting module — are
//! [`crate::colony_buildings::Refusal`]'s, and this enum carries them as
//! [`Refusal::Building`] so one refusal keeps one spelling wherever it surfaces.
//! What it adds is the refusals of *this* slice: the ones a mod asks for when it
//! holds a building and wants something the building is not.

use crate::building::Kind;
use crate::colony_buildings::ModuleKey;

/// A refusal the public surface of a building opposes.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// A rule `crate::colony_buildings` already names: the module is not on this
    /// hut, the hut is not standing, the module is full. Passed through, never
    /// respelled.
    Building(crate::colony_buildings::Refusal),
    /// The registry path a saved hut carries names no kind this port knows.
    ///
    /// Java's `BuildingDataManager.createFrom` reads the `type` key and hands it to
    /// the forge registry, which answers `null` and lets the caller build a
    /// `MissingBuilding` placeholder (`core/colony/buildings/registry/BuildingDataManager.java:38-44`).
    /// A port that answered a default kind instead would silently turn a missing
    /// mod's hut into a builder.
    UnknownKind { path: String },
    /// A module key that no `ModuleProducer` declares.
    ///
    /// Java never parses a key: it looks a producer object up in a map
    /// (`AbstractBuilding.java:190-200`) and answers `null` for a producer the hut
    /// does not carry. A *key* is what the saved compound holds
    /// (`api/colony/buildings/registry/BuildingEntry.java:227-230`), so the port
    /// must parse one, and a typo is not the same bug as a module the hut lacks.
    UnknownModuleKey { key: String },
    /// The hut carries no worker module, so there is no job to name: Java casts to
    /// `IBuildingWorker` and a caste that fails is a `ClassCastException`
    /// (`core/colony/buildings/workerbuildings/BuildingMysticalSite.java:11`, a
    /// building that is not one). The port names it.
    NotAWorkerHut { kind: Kind },
    /// The hut is not a guard hut, so a patrol cannot be asked of it: Java's
    /// `IGuardBuilding.checkIfGuardShouldTakeDamage` tests `instanceof` and blocks
    /// the access on the answer (`api/colony/buildings/IGuardBuilding.java:26-30`).
    NotAGuardHut { kind: Kind },
    /// The kind is not a one-block building, so `IRSComponent` does not describe
    /// it. The marker says "this building is a single block, skip the schematic
    /// and the corner pass" (`core/colony/managers/RegisteredStructureManager.java:595`),
    /// and asking a real hut for it is a category error, not an empty answer.
    NotASingleBlock { kind: Kind },
    /// A schematic tag this hut declares no position for, asked through the getter
    /// that cannot answer an empty list: Java's `getFirstLocationFromTag` is
    /// `@Nullable` and returns `null` (`core/colony/buildings/AbstractBuildingContainer.java:184-191`).
    ///
    /// **Distinct from "this hut declares no such tag"**: the tag is a free string
    /// out of a blueprint, so "empty list" is a legitimate answer and
    /// [`crate::buildings_api::Locations::all`] gives it. This variant is only for
    /// the callers that must have one position.
    NoLocationForTag { tag: String },
    /// The module takes no citizen with a job, so it has none to name: a settings
    /// page, an item list, a statistics panel (`api/colony/buildings/modules/IBuildingModule.java:14-22`,
    /// which every module implements and none of those three fills with a job).
    NoJob { key: ModuleKey },
    /// The hut's rotation is unknown. Java answers **`-1`** from
    /// `getRotationFromBlueprint` in five separate cases — block not loaded, no
    /// blueprint, wrong primary offset — and a caller that stores the number as a
    /// quarter turn would read "unknown" as "north"
    /// (`core/util/BuildingUtils.java:124-152`).
    RotationUnknown { value: i32 },
}

impl Refusal {
    /// A stable name for logs and tests, namespaced like a registry entry.
    ///
    /// The wrapped [`crate::colony_buildings::Refusal`] answers its own name, which
    /// is the point of the wrapper: one refusal, one spelling.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Building(inner) => inner.name(),
            Self::UnknownKind { .. } => "building.api.refusal.unknown_kind",
            Self::UnknownModuleKey { .. } => "building.api.refusal.unknown_module_key",
            Self::NotAWorkerHut { .. } => "building.api.refusal.not_a_worker_hut",
            Self::NotAGuardHut { .. } => "building.api.refusal.not_a_guard_hut",
            Self::NotASingleBlock { .. } => "building.api.refusal.not_a_single_block",
            Self::NoLocationForTag { .. } => "building.api.refusal.no_location_for_tag",
            Self::NoJob { .. } => "building.api.refusal.no_job",
            Self::RotationUnknown { .. } => "building.api.refusal.rotation_unknown",
        }
    }

    /// The module the refusal is about, when it is about one. The wrapped
    /// [`crate::colony_buildings::Refusal`] answers its own, so a caller that logs
    /// the module does not have to match twice.
    pub fn module(&self) -> Option<ModuleKey> {
        match self {
            Self::Building(inner) => inner.module(),
            Self::UnknownModuleKey { .. }
            | Self::NotAWorkerHut { .. }
            | Self::NotAGuardHut { .. }
            | Self::NotASingleBlock { .. }
            | Self::UnknownKind { .. }
            | Self::NoLocationForTag { .. }
            | Self::RotationUnknown { .. } => None,
            Self::NoJob { key } => Some(*key),
        }
    }

    /// The kind the refusal is about, when this enum names one.
    ///
    /// `None` for a [`Refusal::Building`] even when the inner refusal carries a
    /// kind: reading it would mean re-matching the other module's twelve variants
    /// here, which is exactly the duplication the wrapper exists to avoid. A caller
    /// that needs it matches on [`Refusal::Building`] and asks that enum.
    pub fn kind(&self) -> Option<Kind> {
        match self {
            Self::NotAWorkerHut { kind }
            | Self::NotAGuardHut { kind }
            | Self::NotASingleBlock { kind } => Some(*kind),
            Self::Building(_)
            | Self::UnknownKind { .. }
            | Self::UnknownModuleKey { .. }
            | Self::NoLocationForTag { .. }
            | Self::NoJob { .. }
            | Self::RotationUnknown { .. } => None,
        }
    }
}

impl From<crate::colony_buildings::Refusal> for Refusal {
    fn from(inner: crate::colony_buildings::Refusal) -> Refusal {
        Refusal::Building(inner)
    }
}
