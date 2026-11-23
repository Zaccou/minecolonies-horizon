//! Which model a citizen wears, and whether its job may dodge.
//!
//! Java reference: `api/entity/citizen/citizenhandlers/ICitizenJobHandler.java`
//! (62 lines, 7 methods) and `core/entity/citizen/citizenhandlers/
//! CitizenJobHandler.java` (166 lines: the model at `:48-90`, the change hook at
//! `:98-121`, avoidance at `:149-153`).
//!
//! **The model is a four-branch switch and a fifty-row table.** A **child** is
//! `child` whatever it does — the branch returns before the job is read (`:50-56`).
//! An **unemployed** citizen is dressed by its **home**, not by its (absent) job:
//! level 3 gives `citizen`, 4 `noble`, 5 `aristocrat`, and anything else — level 1,
//! level 2, or no home at all — `settler` (`:58-82`). And an **employed** one wears
//! its job's model (`:85`, `IJob.getModel`), which is 45 overrides plus
//! `AbstractJob.CITIZEN_ID` as the default, so `Placeholder` wears `citizen` and
//! `StoneMason` wears `crafter` through `AbstractJobCrafter`.
//!
//! **Two model families share one name, and that is Java's.** `cook` is both the
//! chef's and the waiter's model; `smelter` covers the smelter, the crusher and
//! the sifter; `knight` covers three guard jobs whose *classes* differ
//! (`AbstractJobGuard`, `JobKnight`, `JobHuscarl extends JobKnight`) but whose
//! model does not. Reproducing the table means reproducing those collapses —
//! [`job_model`] does, and the tests pin the ones that look like a copy-paste bug.
//!
//! **Avoidance is a guard's privilege, and it reads backwards.** `:150-153` is
//! `job == null || job.allowsAvoidance()`, `AbstractJob.allowsAvoidance` is `true`
//! (`:414-417`), and the only `false` in the tree is `AbstractJobGuard`
//! (`:47-50`). So an **unemployed** citizen always dodges, and the six guard jobs
//! never do — which is why `crate::citizens::is_guard` is the whole rule and this
//! file does not keep a second list of guards.
//!
//! **The change hook is more than the model.** `onJobChanged` also builds the work
//! AI (`job.createAI()`), initialises the entity values (`job.initEntityValues`)
//! and, for a guard, triggers the army-population advancement (`:103-120`). None
//! of the three is here: the AI has no per-entity tick and the advancement needs
//! players. `MANQUANT.md` §3 says what each would cost.
//!
//! **No render metadata and no sync.** Both `setModelDependingOnJob` exits also
//! `setRenderMetadata("")` and write `DATA_MODEL` (`:54`, `:88-89`, `:151-153`).

use crate::citizens::is_guard;
use crate::jobs::Job;

/// `ModModelTypes.SETTLER_ID`: the fallback, and what a citizen with no bed or a
/// level-1 residence wears.
pub const SETTLER: &str = "minecolonies:settler";
/// `ModModelTypes.CITIZEN_ID`: a level-3 residence, and `AbstractJob`'s default.
pub const CITIZEN: &str = "minecolonies:citizen";
/// `ModModelTypes.NOBLE_ID`: a level-4 residence.
pub const NOBLE: &str = "minecolonies:noble";
/// `ModModelTypes.ARISTOCRAT_ID`: a level-5 residence.
pub const ARISTOCRAT: &str = "minecolonies:aristocrat";
/// `ModModelTypes.CHILD_ID`: every child, employed or not.
pub const CHILD: &str = "minecolonies:child";

/// `setModelDependingOnJob` (`:47-90`) without the two writes at the end.
///
/// **Order is the rule**: the child test comes first, then the job, and only an
/// unemployed citizen consults its home level.
pub fn model(child: bool, job: Option<Job>, home_level: Option<i32>) -> &'static str {
    if child {
        return CHILD;
    }
    if let Some(job) = job {
        return job_model(job);
    }
    match home_level {
        Some(3) => CITIZEN,
        Some(4) => NOBLE,
        Some(5) => ARISTOCRAT,
        _ => SETTLER,
    }
}

/// `IJob.getModel` for every job that has one, and `CITIZEN` for the three that
/// do not (`Placeholder`, and the two guards that inherit `AbstractJob`'s answer).
///
/// The source of each row is the job class's `getModel` override; the group of
/// three that answer `citizen` is the group with no override at all.
pub fn job_model(job: Job) -> &'static str {
    match job {
        // No override: `AbstractJob.getModel` (`AbstractJob.java:118-122`).
        Job::Placeholder => CITIZEN,
        Job::Alchemist => "minecolonies:alchemist",
        // `JobArcherTraining` and `JobRanger` both answer `ARCHER_GUARD_ID`; a
        // `JobMarksman extends JobRanger` inherits it.
        Job::ArcherTraining | Job::Marksman | Job::Ranger => "minecolonies:archer",
        Job::Baker => "minecolonies:baker",
        Job::Beekeeper => "minecolonies:beekeeper",
        Job::Blacksmith => "minecolonies:blacksmith",
        Job::Builder => "minecolonies:builder",
        // `JobKnight` answers `KNIGHT_GUARD_ID`; `JobHuscarl extends JobKnight`.
        Job::Cavalry | Job::CombatTraining | Job::Huscarl | Job::Knight => {
            "minecolonies:knight"
        }
        // `JobChef` and `JobCook` share the cook's model (`JobChef.java:29-32`).
        Job::Chef | Job::Cook => "minecolonies:cook",
        Job::ChickenHerder => "minecolonies:chickenfarmer",
        Job::Composter => "minecolonies:composter",
        Job::ConcreteMixer => "minecolonies:concretemixer",
        Job::Cowboy | Job::Stablemaster => "minecolonies:cowfarmer",
        // `AbstractJobCrafter` answers `CRAFTER_ID` (`:94-98`); both of these
        // inherit it instead of overriding.
        Job::StoneMason | Job::StoneSmeltery => "minecolonies:crafter",
        // `JobCrusher`, `JobSifter` and `JobSmelter` each override to it.
        Job::Crusher | Job::Sifter | Job::Smelter => "minecolonies:smelter",
        Job::Deliveryman => "minecolonies:courier",
        Job::Druid => "minecolonies:druid",
        Job::Dyer => "minecolonies:dyer",
        Job::Enchanter => "minecolonies:enchanter",
        Job::Farmer => "minecolonies:farmer",
        Job::Fisherman => "minecolonies:fisherman",
        Job::Fletcher => "minecolonies:fletcher",
        Job::Florist => "minecolonies:florist",
        Job::Glassblower => "minecolonies:glassblower",
        Job::Healer => "minecolonies:healer",
        Job::Lumberjack => "minecolonies:forester",
        Job::Mechanic => "minecolonies:mechanist",
        Job::Miner | Job::Quarrier => "minecolonies:miner",
        Job::NetherWorker => "minecolonies:netherworker",
        Job::Planter => "minecolonies:planter",
        Job::Pupil => CHILD,
        Job::RabbitHerder => "minecolonies:rabbitherder",
        Job::Researcher | Job::Student => "minecolonies:student",
        Job::Sawmill => "minecolonies:carpenter",
        Job::Shepherd => "minecolonies:sheepfarmer",
        Job::SwineHerder => "minecolonies:pigfarmer",
        Job::Teacher => "minecolonies:teacher",
        Job::Undertaker => "minecolonies:undertaker",
    }
}

/// `shouldRunAvoidance` (`:149-153`): everybody dodges except a guard.
pub fn allows_avoidance(job: Option<Job>) -> bool {
    job.map_or(true, |job| !is_guard(job))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::citizens::GUARD_JOBS;

    #[test]
    fn every_job_names_a_model_and_every_model_is_namespaced() {
        assert_eq!(Job::ALL.len(), 50);
        for job in Job::ALL {
            let path = job_model(*job);
            assert!(
                path.starts_with("minecolonies:"),
                "{} wears {path}",
                job.path()
            );
            assert!(path.len() > "minecolonies:".len());
        }
    }

    #[test]
    fn the_models_that_look_like_a_copy_paste_bug_are_javas() {
        assert_eq!(job_model(Job::Chef), job_model(Job::Cook), "JobChef:29");
        assert_eq!(job_model(Job::Crusher), job_model(Job::Smelter));
        assert_eq!(job_model(Job::Sifter), job_model(Job::Smelter));
        assert_eq!(job_model(Job::Quarrier), job_model(Job::Miner));
        assert_eq!(job_model(Job::StoneMason), "minecolonies:crafter");
        assert_eq!(job_model(Job::StoneSmeltery), "minecolonies:crafter");
        assert_eq!(job_model(Job::Stablemaster), "minecolonies:cowfarmer");
        assert_eq!(job_model(Job::Placeholder), CITIZEN, "AbstractJob's default");
    }

    #[test]
    fn a_child_is_a_child_before_its_job_is_read() {
        assert_eq!(model(true, Some(Job::Builder), Some(5)), CHILD);
        assert_eq!(model(true, None, None), CHILD);
        assert_eq!(job_model(Job::Pupil), CHILD, "JobPupil.java:26-29");
    }

    #[test]
    fn the_unemployed_are_dressed_by_their_home_and_nothing_else() {
        assert_eq!(model(false, None, Some(3)), CITIZEN);
        assert_eq!(model(false, None, Some(4)), NOBLE);
        assert_eq!(model(false, None, Some(5)), ARISTOCRAT);
        for level in [None, Some(0), Some(1), Some(2), Some(6)] {
            assert_eq!(model(false, None, level), SETTLER, "level {level:?}");
        }
    }

    #[test]
    fn a_job_overrides_the_home_it_sleeps_in() {
        assert_eq!(model(false, Some(Job::Miner), Some(5)), "minecolonies:miner");
        assert_eq!(model(false, Some(Job::Farmer), None), "minecolonies:farmer");
    }

    #[test]
    fn everybody_dodges_except_the_six_guard_jobs() {
        assert!(allows_avoidance(None), ":152 — no job, no reason to stand");
        assert!(allows_avoidance(Some(Job::Farmer)));
        for job in GUARD_JOBS {
            assert!(!allows_avoidance(Some(job)), "{} dodges", job.path());
        }
        let standing: Vec<Job> = Job::ALL
            .iter()
            .copied()
            .filter(|job| !allows_avoidance(Some(*job)))
            .collect();
        assert_eq!(standing.len(), 6, "AbstractJobGuard is the only `false`");
    }
}
