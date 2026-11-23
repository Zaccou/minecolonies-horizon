//! Who works here: the job a module hires, the two skills it levels, the rain
//! rule, the hiring mode, and how many heads are enough.
//!
//! Java reference: `api/colony/buildings/IBuildingWorker.java` (112 lines),
//! `IBuildingWorkerModule.java` (48), `IBuildingWorkerView.java` (75) and
//! `HiringMode.java` (26).
//!
//! **The three files ask one question three times**, at three distances:
//! `IBuildingWorker` of the *hut*, `IBuildingWorkerModule` of the *module*,
//! `IBuildingWorkerView` of what the client *received*. The port has one side, so
//! this module answers for the pair `(hut, module key)`, which is what the two
//! server-side interfaces are keyed by, and names the view half as a gap.
//!
//! # Two contracts in these files that Java itself does not implement
//!
//! Measured on this tree, `grep -rn "getJobName" .` answers **two hits and both are
//! declarations** (`IBuildingWorker.java:66`, `IBuildingWorkerView.java:67`): no
//! class in `core/` overrides it. `hasEnoughWorkers` is the same — one hit,
//! `IBuildingWorkerView.java:53`. Java can hold an unimplemented interface method
//! because nothing calls it; a Rust port cannot, so both are **chosen** here and
//! said so:
//!
//! - [`job_name`] answers the job's registry path, which is what the sibling
//!   `getJobDisplayName` reads the entry for —
//!   `Component.translatable(jobEntry.getTranslationKey())`
//!   (`core/colony/buildings/modules/WorkerBuildingModule.java:250-253`) — minus
//!   the translation, which lives in `assets/`.
//! - [`has_enough_workers`] answers `assigned >= getModuleMax`, the comparison
//!   `AbstractAssignedCitizenModule.isFull` already makes
//!   (`modules/AbstractAssignedCitizenModule.java:105-109`). There is no other
//!   reading in the source: every module that counts citizens counts against that
//!   number.
//!
//! # The job and the skills are `crate::jobs`'s table, not a second one
//!
//! `crate::jobs::employment` carries the 58 rows — one per worker module, with the
//! hut, the module key, the job, the two skills, the declared rain flag and the
//! head-count shape. Every function below is a lookup in it, so a module this table
//! does not know is [`super::Refusal::NoJob`] and not a guessed job.
//!
//! **`canWorkDuringTheRain` is not the declared flag.** Java ORs it with "the hut
//! is at its top level" (`WorkerBuildingModule.java:263-266`); `Employment` keeps
//! the two apart (`works_in_rain` versus `works_in_rain_at`) and
//! [`works_in_rain`] here calls the second, which is the answer a guard needs.

use crate::building::behaviour::modules::{self, Role};
use crate::building::Kind;
use crate::colony_buildings::{Hut, ModuleKey};
use crate::jobs::employment::{self, Employment};
use crate::jobs::{Job, Skill};

use super::Refusal;

/// `api/colony/buildings/HiringMode.java:10-13`, re-exported so a mod names it from
/// the building surface rather than from the packet module that happens to own the
/// wire type.
///
/// **Not a second enum.** `crate::network::buildings` already declares the four
/// values, because a `BuildingHiringModeMessage` carries one; this is the same type,
/// and a second one would be a second thing to keep in step.
pub use crate::network::buildings::HiringMode;

/// The translation key of a hiring mode: `HIRING_MODE_DEFAULT` and its three
/// siblings (`api/util/constant/TranslationConstants.java:484-490`).
///
/// Java stores the key **in the enum constant**
/// (`HiringMode.java:10-13`, `HiringMode(String translationKey)`) and answers it
/// from `getTranslationKey` (`:22-25`). The port cannot add an inherent method to a
/// type another module declares, so the key is a function of the mode — and it
/// lives here rather than in the packet module because it is a *surface* fact: a UI
/// draws it, a packet never sends it.
pub fn hiring_key(mode: HiringMode) -> &'static str {
    match mode {
        HiringMode::Default => "com.minecolonies.coremod.gui.hiringmode.default",
        HiringMode::Auto => "com.minecolonies.coremod.gui.hiringmode.auto",
        HiringMode::Manual => "com.minecolonies.coremod.gui.hiringmode.manual",
        HiringMode::Locked => "com.minecolonies.coremod.gui.hiringmode.locked",
    }
}

/// Whether a hiring mode lets the colony put **new** citizens in the module.
///
/// `LOCKED` does not mean "cannot be changed" — the message handler writes any mode
/// it is given (`core/network/messages/server/colony/building/worker/BuildingHiringModeMessage.java:82-88`,
/// no test on the current value). What it means is that the module is closed to
/// automatic assignment, and the two places that read it say so:
///
/// - a locked **living** module no longer counts its spare beds toward the colony's
///   population ceiling — only the citizens already there are counted
///   (`core/colony/managers/CitizenManager.java:440-448`);
/// - [`crate::colony::Colony`]'s "find a house with a spare bed" skips it outright
///   (`core/colony/managers/RegisteredStructureManager.java:499-508`).
///
/// So the honest name is this one, not "may I change the mode": a caller that
/// refuses the write would be inventing a rule Java does not have.
pub fn mode_takes_new_citizens(mode: HiringMode) -> bool {
    mode != HiringMode::Locked
}

/// Whether a kind may be put in `LOCKED` at all: **"only homes can be locked, not
/// workplaces"** — the hire window skips the value when it cycles
/// (`core/client/gui/WindowHireWorker.java:167-172`, the comment is Java's own).
///
/// "Home" is a module, not a kind: a hut is lockable when it carries a
/// [`Role::Resident`] module, which is the residence and the tavern
/// (`LivingBuildingModule.java:20`, `TavernLivingBuildingModule.java:12`), read
/// through `crate::colony_buildings`'s table rather than listed again.
pub fn lockable(kind: Kind) -> bool {
    modules::modules_of(kind).iter().any(|key| {
        matches!(
            modules::module(*key).map(|module| module.role),
            Some(Role::Resident)
        )
    })
}

/// The worker module row of `key` on this hut, or [`Refusal::NoJob`].
///
/// `NoJob` covers both halves of Java's problem: a hut with no worker module at all
/// (`jobs::employment::Refusal::BuildingEmploysNobody`) and a module of a worker hut
/// that takes no citizen — a settings page, an item list, a statistics panel. The
/// two answer the same thing to a caller asking for a job, and
/// [`Refusal::module`] keeps the key either way.
pub fn work_module(hut: &Hut<'_>, key: ModuleKey) -> Result<&'static Employment, Refusal> {
    let rows = employment::employees(hut.kind()).map_err(|_| Refusal::NoJob { key })?;
    rows.iter()
        .find(|row| row.module == key.key())
        .ok_or(Refusal::NoJob { key })
}

/// The job a module hires (`IBuildingWorkerModule.getJobEntry`,
/// `IBuildingWorkerModule.java:47`).
pub fn job_of(hut: &Hut<'_>, key: ModuleKey) -> Result<Job, Refusal> {
    work_module(hut, key).map(|row| row.job)
}

/// `IBuildingWorker.getJobName` — the job's registry path, for the reason in the
/// module note: Java declares the method and implements it nowhere, and the sibling
/// `getJobDisplayName` names the entry.
pub fn job_name(hut: &Hut<'_>, key: ModuleKey) -> Result<&'static str, Refusal> {
    job_of(hut, key).map(Job::path)
}

/// `IBuildingWorkerView.getJobDisplayName` (`IBuildingWorkerView.java:74`): the
/// entry's translation key, `com.minecolonies.job.<path>`
/// (`jobs/job.rs::translation_key`, from `WorkerBuildingModule.java:250-253`).
///
/// A key and not a sentence: the text is in `assets/minecolonies/lang/`, which this
/// module does not own.
pub fn job_display_key(hut: &Hut<'_>, key: ModuleKey) -> Result<String, Refusal> {
    job_of(hut, key).map(Job::translation_key)
}

/// The two skills a module levels, primary first
/// (`IBuildingWorker.getPrimarySkill` / `getSecondarySkill`,
/// `IBuildingWorker.java:88`,`:96`), and `None` for the three rows Java declares
/// without a `WorkerBuildingModule`
/// (`core/colony/buildings/modules/BuildingModules.java:447-449`, `:478-479`,
/// `:587-589` — the cook's crafter module and the two view-only sceptre pages).
///
/// `None` is **not** "no skills": it is "Java states none here", the same
/// distinction `Employment::skills` documents.
pub fn skills_of(hut: &Hut<'_>, key: ModuleKey) -> Result<Option<(Skill, Skill)>, Refusal> {
    work_module(hut, key).map(Employment::skills)
}

/// Whether the worker of this module works in the rain, and `None` when the module
/// declares nothing (`canWorkDuringTheRain`,
/// `WorkerBuildingModule.java:263-266`, `IBuildingWorkerModule.java:25`).
///
/// The hut's own level and its ceiling are both read from the [`Hut`], which is why
/// this takes the hut: at the top level a worker works in the rain whatever the
/// module says.
pub fn works_in_rain(hut: &Hut<'_>, key: ModuleKey) -> Result<Option<bool>, Refusal> {
    match work_module(hut, key)?.works_in_rain() {
        Some(declared) => Ok(Some(hut.works_in_the_rain(declared))),
        None => Ok(None),
    }
}

/// `IBuildingWorkerView.hasEnoughWorkers` (`IBuildingWorkerView.java:53`), which
/// **no class implements**: measured, one hit for the name and it is the
/// declaration.
///
/// The port's reading is the comparison the rest of the source makes —
/// `assigned >= getModuleMax` (`modules/AbstractAssignedCitizenModule.java:105-109`)
/// — and it goes through [`Hut::seats`], so a module the hut does not carry, a hut
/// that is not built and a module that counts nothing refuse by name instead of
/// answering `false`.
pub fn has_enough_workers(
    hut: &Hut<'_>,
    key: ModuleKey,
    assigned: i32,
) -> Result<bool, Refusal> {
    hut.seats(key)
        .map(|seats| assigned >= seats)
        .map_err(Refusal::from)
}
