//! Which of the three view classes a job gets, for all fifty.
//!
//! Java reference: `apiimp/initializer/ModJobsInitializer.java:23-333` — every one
//! of the 51 `JobEntry.Builder`s calls `setJobViewProducer` once, and the lambda it
//! passes is `DefaultJobView::new`, `CrafterJobView::new` or `DmanJobView::new`.
//!
//! **This is a table, and the port has to carry it because nothing derives it.**
//! The view class is not a property of the job's *class*: `JobFarmer` gets a
//! `CrafterJobView` (`:58`) while `JobFisherman` gets a `DefaultJobView` (`:70`),
//! and both are ordinary workers. It is not a property of the hut either — the
//! chef's hut and the lumberjack's have nothing in common but a craft module. It is
//! one decision per registry entry, written once in the initialiser, and a port
//! that guessed it from "does this job craft" would be right for 20 jobs by
//! coincidence and wrong the day Java changes one.
//!
//! | View class | Entries | Distinct jobs | Where |
//! | --- | --- | --- | --- |
//! | `CrafterJobView` | 21 | **20** | `:52`, `:58`, `:64`, `:76`, `:178`, `:184`, `:190`, `:196`, `:202`, `:208`, `:220`, `:250`, `:256`, `:262`, `:268`, `:274`, `:286`, `:298`, `:304`, `:322`, `:328` |
//! | `DmanJobView` | 1 | 1 | `:40` |
//! | `DefaultJobView` | 29 | **29** | the other 29 entries |
//! | total | **51** | **50** | — |
//!
//! The 21 entries produce 20 jobs because `cookassistant` (`:298`) and `chef`
//! (`:328`) both build a `JobChef` — the deprecated id `crate::jobs::Job` folds into
//! `Job::Chef`, so the table below has one row for it, sourced at the live entry.
//!
//! **Pure data.** A [`ViewRow`] is a job, a class name and the line that says so,
//! which is what a test can read back. [`view_of`] refuses a job the table does not
//! hold instead of guessing `DefaultJobView`: an incomplete table is a port bug,
//! and a silent fallback would hide it as "this job has no extended view".

use crate::jobs::Job;

/// The three `setJobViewProducer` lambdas of the initialiser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: three classes, three producers, one table
pub enum JobViewKind {
    /// `DefaultJobView::new` (`DefaultJobView.java:17`).
    Default,
    /// `CrafterJobView::new` (`CrafterJobView.java:14`).
    Crafter,
    /// `DmanJobView::new` (`DmanJobView.java:14`).
    Deliveryman,
}

impl JobViewKind {
    /// The Java class name, as `setJobViewProducer` writes it.
    pub fn class(self) -> &'static str {
        match self {
            JobViewKind::Default => "DefaultJobView",
            JobViewKind::Crafter => "CrafterJobView",
            JobViewKind::Deliveryman => "DmanJobView",
        }
    }

    /// Whether the class carries a request-system data store — the two that add a
    /// field and an accessor over `DefaultJobView` (`CrafterJobView.java:43-58`,
    /// `DmanJobView.java:43-58`).
    pub fn carries_data_store(self) -> bool {
        !matches!(self, JobViewKind::Default)
    }
}

/// One row of the table: the job, its view class, and `fichier.java:ligne`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: a table row, not a `mod_api` type
pub struct ViewRow {
    pub job: Job,
    pub kind: JobViewKind,
    /// The `register(...)` line of the entry in
    /// `apiimp/initializer/ModJobsInitializer.java`; the `setJobViewProducer` call
    /// is the line after it.
    pub source: &'static str,
}

/// A job the table does not hold. Not a player-facing state: it is the port's own
/// guard against a table that stopped covering the registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: one field, the job that was asked for
pub struct MissingView {
    pub job: Job,
}

impl MissingView {
    pub fn name(&self) -> &'static str {
        "views.kind.missing_row"
    }
}

impl std::fmt::Display for MissingView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({})", self.name(), self.job.path())
    }
}

/// The 50 rows, in the initialiser's registration order — which is the order the
/// registry's indices follow, and therefore the order a wire could name them in.
pub const JOB_VIEW_ROWS: &[ViewRow] = &[
    // ModJobsInitializer.java:28 — `PLACEHOLDER`
    row(Job::Placeholder, JobViewKind::Default, "ModJobsInitializer.java:28"),
    // :34 — `BUILDER`
    row(Job::Builder, JobViewKind::Default, "ModJobsInitializer.java:34"),
    // :40 — `DELIVERY`, the one `DmanJobView`
    row(Job::Deliveryman, JobViewKind::Deliveryman, "ModJobsInitializer.java:40"),
    // :46 — `MINER`
    row(Job::Miner, JobViewKind::Default, "ModJobsInitializer.java:46"),
    // :52 — `LUMBERJACK`
    row(Job::Lumberjack, JobViewKind::Crafter, "ModJobsInitializer.java:52"),
    // :58 — `FARMER`, a crafter view though the farmer is no crafter
    row(Job::Farmer, JobViewKind::Crafter, "ModJobsInitializer.java:58"),
    // :64 — `UNDERTAKER`
    row(Job::Undertaker, JobViewKind::Crafter, "ModJobsInitializer.java:64"),
    // :70 — `FISHERMAN`, the counter-example to "all workers craft"
    row(Job::Fisherman, JobViewKind::Default, "ModJobsInitializer.java:70"),
    // :76 — `BAKER`
    row(Job::Baker, JobViewKind::Crafter, "ModJobsInitializer.java:76"),
    // :82 — `COOK`
    row(Job::Cook, JobViewKind::Default, "ModJobsInitializer.java:82"),
    // :88 — `SHEPHERD`
    row(Job::Shepherd, JobViewKind::Default, "ModJobsInitializer.java:88"),
    // :94 — `COWBOY`
    row(Job::Cowboy, JobViewKind::Default, "ModJobsInitializer.java:94"),
    // :100 — `STABLEMASTER`
    row(Job::Stablemaster, JobViewKind::Default, "ModJobsInitializer.java:100"),
    // :106 — `SWINE_HERDER`
    row(Job::SwineHerder, JobViewKind::Default, "ModJobsInitializer.java:106"),
    // :112 — `CHICKEN_HERDER`
    row(Job::ChickenHerder, JobViewKind::Default, "ModJobsInitializer.java:112"),
    // :118 — `SMELTER`
    row(Job::Smelter, JobViewKind::Default, "ModJobsInitializer.java:118"),
    // :124 — `ARCHER`, whose registry path is `ranger`
    row(Job::Ranger, JobViewKind::Default, "ModJobsInitializer.java:124"),
    // :130 — `KNIGHT`
    row(Job::Knight, JobViewKind::Default, "ModJobsInitializer.java:130"),
    // :136 — `MARKSMAN`
    row(Job::Marksman, JobViewKind::Default, "ModJobsInitializer.java:136"),
    // :142 — `HUSCARL`
    row(Job::Huscarl, JobViewKind::Default, "ModJobsInitializer.java:142"),
    // :148 — `CAVALRY`
    row(Job::Cavalry, JobViewKind::Default, "ModJobsInitializer.java:148"),
    // :154 — `COMPOSTER`
    row(Job::Composter, JobViewKind::Default, "ModJobsInitializer.java:154"),
    // :160 — `STUDENT`
    row(Job::Student, JobViewKind::Default, "ModJobsInitializer.java:160"),
    // :166 — `ARCHER_TRAINING`
    row(Job::ArcherTraining, JobViewKind::Default, "ModJobsInitializer.java:166"),
    // :172 — `KNIGHT_TRAINING`
    row(Job::CombatTraining, JobViewKind::Default, "ModJobsInitializer.java:172"),
    // :178 — `SAWMILL`
    row(Job::Sawmill, JobViewKind::Crafter, "ModJobsInitializer.java:178"),
    // :184 — `BLACKSMITH`
    row(Job::Blacksmith, JobViewKind::Crafter, "ModJobsInitializer.java:184"),
    // :190 — `STONEMASON`
    row(Job::StoneMason, JobViewKind::Crafter, "ModJobsInitializer.java:190"),
    // :196 — `STONE_SMELTERY`
    row(Job::StoneSmeltery, JobViewKind::Crafter, "ModJobsInitializer.java:196"),
    // :202 — `CRUSHER`
    row(Job::Crusher, JobViewKind::Crafter, "ModJobsInitializer.java:202"),
    // :208 — `SIFTER`
    row(Job::Sifter, JobViewKind::Crafter, "ModJobsInitializer.java:208"),
    // :214 — `FLORIST`
    row(Job::Florist, JobViewKind::Default, "ModJobsInitializer.java:214"),
    // :220 — `ENCHANTER`
    row(Job::Enchanter, JobViewKind::Crafter, "ModJobsInitializer.java:220"),
    // :226 — `RESEARCHER`
    row(Job::Researcher, JobViewKind::Default, "ModJobsInitializer.java:226"),
    // :232 — `HEALER`
    row(Job::Healer, JobViewKind::Default, "ModJobsInitializer.java:232"),
    // :238 — `PUPIL`
    row(Job::Pupil, JobViewKind::Default, "ModJobsInitializer.java:238"),
    // :244 — `TEACHER`
    row(Job::Teacher, JobViewKind::Default, "ModJobsInitializer.java:244"),
    // :250 — `GLASSBLOWER`
    row(Job::Glassblower, JobViewKind::Crafter, "ModJobsInitializer.java:250"),
    // :256 — `DYER`
    row(Job::Dyer, JobViewKind::Crafter, "ModJobsInitializer.java:256"),
    // :262 — `FLETCHER`
    row(Job::Fletcher, JobViewKind::Crafter, "ModJobsInitializer.java:262"),
    // :268 — `MECHANIC`
    row(Job::Mechanic, JobViewKind::Crafter, "ModJobsInitializer.java:268"),
    // :274 — `PLANTER`
    row(Job::Planter, JobViewKind::Crafter, "ModJobsInitializer.java:274"),
    // :280 — `RABBIT`
    row(Job::RabbitHerder, JobViewKind::Default, "ModJobsInitializer.java:280"),
    // :286 — `CONCRETE`
    row(Job::ConcreteMixer, JobViewKind::Crafter, "ModJobsInitializer.java:286"),
    // :292 — `BEEKEEPER`
    row(Job::Beekeeper, JobViewKind::Default, "ModJobsInitializer.java:292"),
    // :304 — `NETHERWORKER`
    row(Job::NetherWorker, JobViewKind::Crafter, "ModJobsInitializer.java:304"),
    // :310 — `QUARRY_MINER`
    row(Job::Quarrier, JobViewKind::Default, "ModJobsInitializer.java:310"),
    // :316 — `DRUID`
    row(Job::Druid, JobViewKind::Default, "ModJobsInitializer.java:316"),
    // :322 — `ALCHEMIST`
    row(Job::Alchemist, JobViewKind::Crafter, "ModJobsInitializer.java:322"),
    // :328 — `CHEF`; `cookassistant` at :298 also builds a `JobChef` and gets the
    // same class, which is why the 51 entries give 50 rows
    row(Job::Chef, JobViewKind::Crafter, "ModJobsInitializer.java:328"),
];

/// Build a row, so the table reads as data.
const fn row(job: Job, kind: JobViewKind, source: &'static str) -> ViewRow {
    ViewRow { job, kind, source }
}

/// The row a job has, or [`MissingView`] when the table is incomplete.
pub fn view_of(job: Job) -> Result<&'static ViewRow, MissingView> {
    JOB_VIEW_ROWS
        .iter()
        .find(|row| row.job == job)
        .ok_or(MissingView { job })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fifty_rows_one_per_job_and_the_fifty_first_entry_folded_in() {
        assert_eq!(JOB_VIEW_ROWS.len(), 50, "51 entries, 50 distinct jobs");
        for (index, row) in JOB_VIEW_ROWS.iter().enumerate() {
            for other in &JOB_VIEW_ROWS[index + 1..] {
                assert_ne!(row.job, other.job, "{} has two rows", row.job.path());
            }
            assert_eq!(view_of(row.job).map(|found| found.job), Ok(row.job));
        }
        for job in Job::ALL {
            assert!(view_of(*job).is_ok(), "{} is missing", job.path());
        }
    }

    #[test]
    fn the_21_crafter_entries_are_20_jobs_because_the_chef_has_two_ids() {
        let crafter: Vec<&str> = JOB_VIEW_ROWS
            .iter()
            .filter(|row| row.kind == JobViewKind::Crafter)
            .map(|row| row.job.path())
            .collect();
        assert_eq!(crafter.len(), 20);
        // The two ids, one job: `:298` builds a `JobChef` for `cookassistant`.
        assert!(crafter.contains(&"chef"));
        assert!(!crafter.contains(&"cookassistant"));
        assert_eq!(
            crate::jobs::Job::from_saved_path("cookassistant"),
            Some(Job::Chef)
        );
    }

    #[test]
    fn the_farmer_crafts_and_the_fisherman_does_not() {
        // Both are plain workers; only the initialiser tells them apart, which is
        // why this table exists instead of a rule.
        assert_eq!(view_of(Job::Farmer).map(|row| row.kind), Ok(JobViewKind::Crafter));
        assert_eq!(view_of(Job::Fisherman).map(|row| row.kind), Ok(JobViewKind::Default));
        assert_eq!(view_of(Job::Cook).map(|row| row.kind), Ok(JobViewKind::Default));
    }

    #[test]
    fn only_two_classes_carry_a_data_store() {
        assert!(!JobViewKind::Default.carries_data_store());
        assert!(JobViewKind::Crafter.carries_data_store());
        assert!(JobViewKind::Deliveryman.carries_data_store());
        assert_eq!(JobViewKind::Deliveryman.class(), "DmanJobView");
        assert_eq!(JobViewKind::Crafter.class(), "CrafterJobView");
        assert_eq!(JobViewKind::Default.class(), "DefaultJobView");
    }

    #[test]
    fn every_row_names_its_line_in_the_initialiser() {
        for row in JOB_VIEW_ROWS {
            assert!(
                row.source.starts_with("ModJobsInitializer.java:"),
                "{} has no source",
                row.job.path()
            );
        }
        assert_eq!(
            view_of(Job::Deliveryman).map(|row| row.source),
            Ok("ModJobsInitializer.java:40")
        );
    }

    #[test]
    fn a_missing_row_is_named_and_not_guessed() {
        let missing = MissingView { job: Job::Builder };
        assert_eq!(missing.name(), "views.kind.missing_row");
        assert_eq!(missing.to_string(), "views.kind.missing_row (builder)");
    }
}
