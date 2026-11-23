//! The public surface of a building: what another mod may ask a hut, and why the
//! answer may be no.
//!
//! Java reference: `api/colony/buildings/`, **12 files, 1 457 lines**. Measured on
//! this tree, only **5 are cited anywhere in the port today** — `IBuilding` (547
//! lines), `ICommonBuilding` (65), `IGuardBuilding` (181), `ModBuildings` (125)
//! and `HiringMode` (26). The other seven are not: this module is where they
//! land. [`CLASSES`] is that table, one row per file, and a test holds the count.
//!
//! | File | Lines | The question it asks | Answered in |
//! | --- | ---: | --- | --- |
//! | `IBuilding` | 547 | level, name, claim radius, equipment, seats, tags | [`surface::Surface`] |
//! | `ICommonBuilding` | 65 | the identity any side may read | [`identity::Identity`] |
//! | `IBuildingContainer` | 97 | priority, containers, the tile entity | `buildings_core::container` |
//! | `IBuildingWorker` | 112 | job, skills, hiring mode, rain, food | [`workers`] |
//! | `IBuildingWorkerModule` | 48 | the same, asked of one module | [`workers`] |
//! | `IBuildingWorkerView` | 75 | the client's half of it | [`workers`] (see M-2) |
//! | `ISchematicProvider` | 166 | corners, rotation, style, mirror, max level | [`schematic::Schematic`] |
//! | `IGuardBuilding` | 181 | the post, the patrol, the rally | `buildings_core::guards` |
//! | `IMysticalSite` | 5 | a marker | [`surface::Surface::is_mystical_site`] |
//! | `IRSComponent` | 10 | a marker: a one-block building | [`surface::SingleBlock`] |
//! | `ModBuildings` | 125 | the 54 ids, and 55 declared | `building::kind::Kind` |
//! | `HiringMode` | 26 | four values and four translation keys | [`workers::hiring_key`] |
//!
//! # The four premises of the brief that the source contradicts
//!
//! 1. **"12 files, 5 cited" is right, and the missing work is not a rewrite.** The
//!    rules those seven files state are *already* answered — `claim_radius` in
//!    `colony_buildings::rules`, the patrol ring in `buildings_core::guards`, the
//!    rotation in nothing at all. What no module could answer is *"give me the
//!    building's public face in one object"*: the answer is spread over six
//!    modules and four record types. [`surface::Surface`] **composes** them and
//!    copies no rule. If a number here disagrees with the module that owns it,
//!    the module is right and this file is the bug.
//! 2. **`IBuildingWorkerView.hasEnoughWorkers` has no implementation in this
//!    tree.** Measured: one hit for the name, the declaration
//!    (`api/colony/buildings/IBuildingWorkerView.java:53`); no class overrides it.
//!    So the port must *choose* its meaning, and it chooses the only reading the
//!    neighbouring code supports — `assigned >= getModuleMax`
//!    (`modules/AbstractAssignedCitizenModule.java:105-109` calls that `isFull`).
//!    [`workers::has_enough_workers`] says so and `MANQUANT.md` M-1 records it.
//! 3. **`getRotation()` is not a quarter turn count.** It answers **`-1`** when
//!    the block is not loaded, when the blueprint is missing, or when the primary
//!    offset is wrong (`core/util/BuildingUtils.java:124-152`, five `return -1`),
//!    and `0..=3` otherwise. A bare `int` makes "unknown" and "north" the same
//!    number; [`schematic::Rotation::of`] refuses it by name instead.
//! 4. **`canBeBuiltByBuilder` is asked of the *builder's* hut**, not of the hut
//!    being built (`core/colony/buildings/AbstractBuilding.java:459-463`, where
//!    `this` is the building the order is for, and the override that returns true
//!    is `BuildingBuilder.java:189-192`). Every other kind answers `false`
//!    (`AbstractBuilding.java:534-537`), so it is a rule about one kind, not a
//!    general permission.
//!
//! # What is *not* here, and what each gap costs
//!
//! - **the request system's building half.** `IBuilding` declares `createRequest`,
//!   `getOpenRequests`, `hasWorkerOpenRequests`, `overruleNextOpenRequest…`
//!   (`IBuilding.java:282-369`, 14 methods). They need a colony manager, a token
//!   allocator and a delivery resolver; `crate::requests` has the request and the
//!   queue, not the manager. M-3.
//! - **the tile entity, the capabilities.** `getTileEntity`, `getCapability`,
//!   `registerBlockPosition` (`IBuildingContainer.java:68-97`) are the block
//!   entity's, which `crate::buildings_core::container` models as data. M-4.
//! - **the client's list of worker ids.** `getWorkerId`, `addWorkerId`,
//!   `removeWorkerId` (`IBuildingWorkerView.java:16-46`) are a `Vec<i32>` filled
//!   by a packet handler (`AssignUnassignMessage`), and the port has one side.
//!   M-2.
//! - **`canEat` per kind.** `IBuilding.canEat` defaults to true
//!   (`IBuilding.java:505-508`) and **eight** worker huts override it to protect
//!   their own produce — the farmer refuses its seeds and wheat
//!   (`BuildingFarmer.java:144-160`). [`surface::Surface::can_eat`] asks the
//!   colony-wide food rule (`crate::items::food::citizen_can_eat`) and *not* the
//!   per-kind exception. M-5.
//!
//! **Pure data, pure rules.** No host call: a wasm mod gets no world, no clock and
//! no file, and every answer below is arithmetic on records the caller already
//! holds. That is what lets the whole surface be tested on the host target.

pub mod identity;
pub mod refusal;
pub mod schematic;
pub mod surface;
pub mod tags;
pub mod workers;

pub use identity::Identity;
pub use refusal::Refusal;
pub use schematic::{Rotation, Schematic};
pub use surface::{Production, SingleBlock, Surface};
pub use tags::{Locations, SchematicTag};
pub use workers::{
    HiringMode, has_enough_workers, hiring_key, job_display_key, job_name, job_of, lockable,
    mode_takes_new_citizens, skills_of, work_module, works_in_rain,
};

/// One Java file of this slice, and where its contract is answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClassEntry {
    /// The path under `src/main/java/com/minecolonies/`.
    pub java: &'static str,
    /// The line count, measured on this tree.
    pub lines: usize,
    /// The Rust item that answers it: `module::Item`, or the module that owns the
    /// rule when this slice only routes to it.
    pub ported_as: &'static str,
}

/// The **12** files of `api/colony/buildings/` and no others: the five
/// sub-directories (`modules/`, `views/`, `registry/`, `workerbuildings/`,
/// `modules/settings`) are other slices.
///
/// The order is the one `ls` gives, which is also alphabetical, so a new file in
/// that folder lands at a predictable row.
pub const CLASSES: &[ClassEntry] = &[
    ClassEntry {
        java: "api/colony/buildings/HiringMode.java",
        lines: 26,
        ported_as: "workers::HiringMode + workers::hiring_key",
    },
    ClassEntry {
        java: "api/colony/buildings/IBuilding.java",
        lines: 547,
        ported_as: "surface::Surface",
    },
    ClassEntry {
        java: "api/colony/buildings/IBuildingContainer.java",
        lines: 97,
        ported_as: "buildings_core::container::Container",
    },
    ClassEntry {
        java: "api/colony/buildings/IBuildingWorker.java",
        lines: 112,
        ported_as: "workers + surface::Surface::assigned",
    },
    ClassEntry {
        java: "api/colony/buildings/IBuildingWorkerModule.java",
        lines: 48,
        ported_as: "workers::work_module",
    },
    ClassEntry {
        java: "api/colony/buildings/IBuildingWorkerView.java",
        lines: 75,
        ported_as: "workers::has_enough_workers (M-2 for the id list)",
    },
    ClassEntry {
        java: "api/colony/buildings/ICommonBuilding.java",
        lines: 65,
        ported_as: "identity::Identity",
    },
    ClassEntry {
        java: "api/colony/buildings/IGuardBuilding.java",
        lines: 181,
        ported_as: "buildings_core::guards::Guard",
    },
    ClassEntry {
        java: "api/colony/buildings/IMysticalSite.java",
        lines: 5,
        ported_as: "surface::Surface::is_mystical_site",
    },
    ClassEntry {
        java: "api/colony/buildings/IRSComponent.java",
        lines: 10,
        ported_as: "surface::SingleBlock",
    },
    ClassEntry {
        java: "api/colony/buildings/ISchematicProvider.java",
        lines: 166,
        ported_as: "schematic::Schematic",
    },
    ClassEntry {
        java: "api/colony/buildings/ModBuildings.java",
        lines: 125,
        ported_as: "building::kind::Kind",
    },
];

/// The total the twelve files weigh, so a row added or removed is caught:
/// `wc -l` on that folder answers 1 457.
pub const CLASS_LINES: usize = 1_457;

#[cfg(test)]
mod tests;
