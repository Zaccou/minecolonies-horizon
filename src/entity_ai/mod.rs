//! Everything in `entity/ai/` that is **not** a trade: the goals a citizen runs as
//! a citizen, the combat layer, the guards, the training academies, the horses and
//! the visitors.
//!
//! Java reference: `com.minecolonies.core.entity.ai`, 93 files. The 36 trades are
//! ported in [`crate::ai_work_01`]..[`crate::ai_work_12`], the base classes in
//! [`crate::ai`] and the builder in [`crate::ai_build`]. This module is the rest.
//!
//! | Module | Java | What it answers |
//! | --- | --- | --- |
//! | [`facts`] | — | what these goals may read, with a [`facts::Tuned`] constant per tunable |
//! | [`goals`] | `AIWorkerState`, `CombatAIStates`, each AI's own enum | every state, its priority table, its trigger, its line |
//! | [`eat`] | `minimal/EntityAIEatTask.java` | nine states: the hut, the restaurant, the seat, the bite |
//! | [`sleep`] | `minimal/EntityAISleep.java` | three states, one bed per citizen, by index |
//! | [`sick`] | `minimal/EntityAISickTask.java` | eight states, a hospital bed, a cure that must be carried |
//! | [`mourn`] | `minimal/EntityAIMournCitizen.java` | seven states, the town hall and the *named* grave |
//! | [`idle`] | `minimal/EntityAICitizenWander.java`, `EntityAICitizenChild.java` | the leisure site and the child's clock |
//! | [`avoid`] | `minimal/EntityAICitizenAvoidEntity.java`, `LookAtEntityGoal.java`, `EntityAIInteractToggleAble.java`, `EntityAIFloat.java` | running away, looking, opening a gate, not drowning |
//! | [`combat`] | `combat/TargetAI.java`, `combat/AttackMoveAI.java`, `combat/CombatUtils.java` | who to hit, how to reach it, when to swing |
//! | [`guard`] | `workers/guard/AbstractEntityAIFight.java`, `AbstractEntityAIGuard.java` | sleeping on duty, fleeing, and the four ways of walking a post |
//! | [`training`] | `workers/guard/training/*` | the archery stand and the combat academy |
//! | [`cavalry`] | `workers/guard/EntityAICavalry.java`, `cavalry/*` | the mount search and the horse going home |
//! | [`visitor`] | `visitor/EntityAIVisitor.java` | the tavern guest who never works and eventually leaves |
//!
//! **Three premises of the brief are wrong** and are corrected rather than
//! worked around (`RAPPORT.md` §1): there is no `EntityAIChaseCitizen.java`, no
//! `EntityAIPlayerAction.java`, and no `entity/ai/targeting/` package. The brief's
//! "construction goals" are the builder's, already in [`crate::ai_build`]; the
//! "raid goals" are the guard's, because a raid reaches a guard through the threat
//! table and [`guard`]. `MANQUANT.md` lists what these goals cannot do.
//!
//! ## The whole priority table, in one place
//!
//! Every table below is a `&[Rule<S>]`: rank, goal, rule name, trigger, tick rate,
//! `fichier.java:ligne`. Where a state has one rule — which is the case of every
//! citizen goal — priority is trivially 1 and the rank records the *registration*
//! order, which is all Java has.
//!
//! | Table | Rules | Machine? |
//! | --- | --- | --- |
//! | [`goals::EAT_TABLE`] | 10 | no — one rule per state, [`eat::step`] |
//! | [`goals::SLEEP_TABLE`] | 4 | no — [`sleep::step`] |
//! | [`goals::SICK_TABLE`] | 9 | no — [`sick::step`] |
//! | [`goals::MOURN_TABLE`] | 8 | no — [`mourn::step`] |
//! | [`goals::WANDER_TABLE`] | 4 | no — [`idle::wander_step`] |
//! | [`goals::CHILD_TABLE`] | 5 | no — [`idle::child_step`], plus the `EVENT` that grows the child up |
//! | [`goals::FLEE_TABLE`] | 3 | no — [`avoid::flee_step`] |
//! | [`goals::COMBAT_TABLE`] | 4 | **yes** — [`combat::machine`] |
//! | [`goals::GUARD_TABLE`] | 14 | **yes** — [`guard::machine`], plus the two abort rules |
//! | [`goals::TRAINING_TABLE`] | 5 | **yes** — [`training::archer_machine`], [`training::combat_machine`] |
//! | [`goals::STABLE_TABLE`] | 5 | **yes** — [`cavalry::stable_machine`] |
//! | [`goals::VISITOR_TABLE`] | 10 | **yes** — [`visitor::machine`] |
//!
//! ## Why some are machines and some are not
//!
//! A state with **one** transition, built with the constant condition `() -> true`,
//! is not a machine: the action *is* the transition, and wrapping it in a `Machine`
//! would only add a tick counter. That is every citizen goal
//! (`EntityAIEatTask.java:148-161` and its siblings). A state with **two** rules —
//! `NO_TARGET` looking for a target at five ticks and at eighty, `GUARD_SLEEP`
//! sleeping and emitting particles, `IDLE` deciding and counting saturation — is a
//! real machine, and priority decides. Those are the six in the right-hand column.
//!
//! **No `mod_api`.** Nothing here imports the SDK: these are decisions and their
//! reasons. What a decision needs to *act* (walk, sit, swing, hurt, place) is named
//! in `MANQUANT.md` with the exact primitive that is missing.
//!
//! **Randomness is a fact.** `getRandom()` appears in `shouldSleep`, `stare`,
//! `searchRestaurant`, `decide`, the gate opener and half a dozen more. Each draw is
//! a field of the facts ([`facts::CitizenFacts::roll`],
//! [`facts::GuardFacts::sleep_roll`], [`facts::ToggleFacts::choice_roll`]…), so
//! every rule below can be replayed and asserted.

pub mod avoid;
pub mod cavalry;
pub mod combat;
pub mod druid;
pub mod eat;
pub mod facts;
pub mod goals;
pub mod guard;
pub mod idle;
pub mod mourn;
pub mod sick;
pub mod sleep;
pub mod training;
pub mod visitor;

pub use facts::{
    CavalryFacts, ChildFacts, CitizenFacts, CombatFacts, Disease, FleeFacts, FoodFacts, GuardFacts,
    GuardTask, HomeFacts, HospitalFacts, JobKind, LookFacts, MournFacts, PathState, Research,
    RestaurantFacts, Seat, SiteKind, Threat, ToggleFacts, ToggleKind, TogglePos, TrainingFacts,
    Tuned, TunedF, VisitorFacts, WanderFacts,
};
pub use goals::{
    ChildState, CombatState, EatState, FleeState, GoalRule, GuardGoal, MournState, Rule, SickState,
    SleepState, StableState, Step, TrainingGoal, VisitorState, WanderState, COMBAT_TABLE,
    GUARD_ABORT_GROUP, GUARD_ABORT_TABLE, GUARD_TABLE, SICK_TABLE, SLEEP_TABLE, STABLE_TABLE,
    TRAINING_TABLE, VISITOR_TABLE,
};

use crate::jobs::Job;

/// The trade of a guard, keyed by its job — the key [`guard::machine_for`] takes,
/// and the key [`training::machine_for`] takes for the two trainees.
///
/// Java writes no such enum: a guard's trade **is** its job class
/// (`JobKnight.java:33`, `JobRanger.java:16`, `JobMarksman.java:12`,
/// `JobHuscarl.java:9`), and the guard AI asks that class exactly one question —
/// `getModuleForJob().getJobEntry() == ModJobs.knight.get()`
/// (`AbstractEntityAIGuard.java:771`), the extra 20 blocks of leash [`Trade::knight`]
/// answers. [`crate::manager_02::guard_type`] has the registry row of each trade
/// (`GUARDS`, `:103` and following); this is the same jobs from the AI's side.
/// The two trainees (`JobArcherTraining.java:11`, `JobCombatTraining.java:11`) are
/// not guard types — no row of `ModGuardTypesInitializer` registers them — so
/// they extend this enum without joining [`Trade::ALL`]: their machines are the
/// academies' ([`training`]), not the guard table's. The druid and the cavalryman
/// **are** registered guard types (`ModGuardTypesInitializer.java:69`, `:80`), but
/// their Java classes override the guard (`EntityAIDruid.java:16`,
/// `EntityAICavalry.java:77`): they extend this enum without joining [`Trade::ALL`]
/// either, because their machines are the guard table **plus** their own rules
/// ([`guard::machine_for`]), not the plain table `ALL` has always named.
///
/// The name is `Trade` because that is what the sibling modules call the key
/// (`ai_work_04::Trade`, `ai_work_11::Trade`); [`GuardTrade`] is the same type under
/// the name this module's callers use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: the six guard jobs and the two training jobs whose machines
// entity_ai carries — the druid's three overrides (druid.rs) and the cavalryman's
// mount targets (cavalry.rs) ride on the guard table
pub enum Trade {
    /// `JobKnight` (`JobKnight.java:33`): sword and shield, the barracks' melee guard.
    Knight,
    /// `JobRanger` (`JobRanger.java:16`): the bow (`getEquipmentType`, `:44`).
    Ranger,
    /// `JobMarksman` (`JobMarksman.java:12`), a `JobRanger` with a crossbow (`:25`).
    Marksman,
    /// `JobHuscarl` (`JobHuscarl.java:9`), a `JobKnight` with an axe
    /// (`EntityAIMelee.java:35`) and **no** leash bonus.
    Huscarl,
    /// `JobDruid` (`JobDruid.java:20`): the potion guard, whose AI
    /// (`EntityAIDruid.java:16`) overrides `guardMovement`, `atBuildingActions`
    /// and `updateRenderMetaData` — the three rules [`druid`] ports.
    Druid,
    /// `JobCavalry` (`JobCavalry.java:34`): spear and shield, mounted. Its AI
    /// (`EntityAICavalry.java:77`) adds the `FIND_MOUNT`/`FIND_STABLE` targets
    /// [`cavalry`] ports, and dismounts to sleep.
    Cavalry,
    /// `JobArcherTraining` (`JobArcherTraining.java:11`): the bow trainee of the
    /// archery academy (`EntityAIArcherTraining.java:101-104`), not a guard.
    ArcherTraining,
    /// `JobCombatTraining` (`JobCombatTraining.java:11`): the knight squire of
    /// the combat academy (`EntityAICombatTraining.java:81-86`), not a guard.
    CombatTraining,
}

/// [`Trade`] under the name the guard tickets use.
pub use Trade as GuardTrade;

impl Trade {
    /// The four guard trades, in the order the `minecolonies:guardtypes` registry
    /// registers them (`ModGuardTypesInitializer.java:25`, `:36`, `:47`, `:58`).
    /// The two training trades are **not** here: the registry registers no
    /// trainee. The druid (`:69`) and the cavalryman (`:80`) are registered too,
    /// but their machines add their own rules to the guard table, so `ALL` stays
    /// the plain guard table's four trades, as it has always named them.
    pub const ALL: [GuardTrade; 4] = [
        GuardTrade::Knight,
        GuardTrade::Ranger,
        GuardTrade::Marksman,
        GuardTrade::Huscarl,
    ];

    /// The job this trade is — `crate::jobs::Job`, whose guard rows carry the same
    /// trade (`src/jobs/kinds/militaire.rs`).
    pub fn job(self) -> Job {
        match self {
            Trade::Knight => Job::Knight,
            Trade::Ranger => Job::Ranger,
            Trade::Marksman => Job::Marksman,
            Trade::Huscarl => Job::Huscarl,
            Trade::Druid => Job::Druid,
            Trade::Cavalry => Job::Cavalry,
            Trade::ArcherTraining => Job::ArcherTraining,
            Trade::CombatTraining => Job::CombatTraining,
        }
    }

    /// The Java class this trade's job is, and the line that declares it.
    pub fn java(self) -> &'static str {
        match self {
            Trade::Knight => "JobKnight.java:33",
            Trade::Ranger => "JobRanger.java:16",
            Trade::Marksman => "JobMarksman.java:12",
            Trade::Huscarl => "JobHuscarl.java:9",
            Trade::Druid => "JobDruid.java:20",
            Trade::Cavalry => "JobCavalry.java:34",
            Trade::ArcherTraining => "JobArcherTraining.java:11",
            Trade::CombatTraining => "JobCombatTraining.java:11",
        }
    }

    /// The `knight` flag of `AbstractEntityAIGuard.java:771`: `true` for the knight
    /// **only**, and read by [`guard::persecution_distance`] and
    /// [`guard::can_help`] as their `knight: bool` parameter.
    ///
    /// **The test is on the job entry, not on the class.** `JobHuscarl extends
    /// JobKnight` (`JobHuscarl.java:9`) yet `:771` compares
    /// `getModuleForJob().getJobEntry()` to `ModJobs.knight`, and a huscarl's entry is
    /// `ModJobs.huscarl`; its leash is 10, not 30. `src/jobs/kinds/militaire.rs:19`
    /// records the same reading ("plus 20 for a knight and a knight only") and `:380`
    /// gives the huscarl the bare `MAX_GUARD_DERIVATION`. `JobMarksman extends
    /// JobRanger` (`JobMarksman.java:12`) is a ranger for the same reason. The
    /// two trainees are not guards at all — `:771` never asks about them — so
    /// they answer `false` like every trade but the knight.
    pub fn knight(self) -> bool {
        match self {
            Trade::Knight => true,
            Trade::Ranger
            | Trade::Marksman
            | Trade::Huscarl
            | Trade::Druid
            | Trade::Cavalry
            | Trade::ArcherTraining
            | Trade::CombatTraining => false,
        }
    }
}

#[cfg(test)]
mod tests;

pub mod threat;
