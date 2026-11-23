//! What a client keeps of a job: its registry entry, the name that entry gives it,
//! and the requests the job is not waiting for.
//!
//! Java reference: `core/colony/jobs/views/DefaultJobView.java` (93 lines) and the
//! interface it implements, `api/colony/jobs/IJobView.java` (42 lines).
//!
//! | Accessor | Answers | Java |
//! | --- | --- | --- |
//! | [`JobView::entry`] | the registry entry | `getEntry` `:62-66`, field `:32` |
//! | [`JobView::name`] | the **translation key**, `com.minecolonies.job.builder` | `getName` `:56-60` |
//! | [`JobView::async_requests`] | the tokens the job does not wait for | `getAsyncRequests` `:82-86` |
//! | [`JobView::colony`] | which colony it belongs to, as an id | `getColonyView` `:72-75`, `protected` |
//! | [`JobView::citizen`] | **nothing**, and it says so | the argument is dropped `:39-42` |
//! | [`JobView::set_entry`] | a new entry on this copy | `setEntry` `:88-92` |
//!
//! # Three things the source says that the brief does not
//!
//! 1. **The view does not know its citizen.** `DefaultJobView`'s constructor takes
//!    an `ICitizenDataView` and stores only the colony (`:39-42`); the citizen
//!    argument is never read. So "which citizen holds this job" is not a question a
//!    job view can answer, in Java either — [`JobView::citizen`] answers
//!    [`Refusal::NoCitizen`] rather than an `Option` that would read like a bug.
//! 2. **`getName` is the key, not the text.** It returns
//!    `entry.getTranslationKey()` (`:59`), which `JobEntry` builds as
//!    `"com." + namespace + ".job." + path` (`api/colony/jobs/registry/JobEntry.java:129`).
//!    The English string is a lang line; [`crate::jobs::Job::display`] has it, and
//!    this view deliberately does **not** return it: a window that printed it would
//!    show English to a French player.
//! 3. **`entry` is `null` until `deserialize` runs.** The field has no initialiser
//!    (`:32`), the constructor sets no entry (`:39-42`), and `getName` dereferences
//!    it (`:59`): a view that is built and read before its packet arrives throws
//!    `NullPointerException`. The port has no null, so the entry is a constructor
//!    argument and the crash state does not exist. What *is* refused by name is a
//!    key that names no job, which Java never sees because its wire carries a
//!    registry **index** (`:53`, `buffer.readRegistryId()`) and not a key.
//!
//! **The async set is replaced, never merged.** `deserialize` clears it first
//! (`:47`) and then adds what the buffer holds, so a job whose last request was
//! resolved ends with none rather than with the old one. [`JobView::decode`] builds
//! a whole value, which is that rule written down.

use crate::colony_requests::Token;
use crate::jobs::Job;

/// Why a job view will not answer.
///
/// Each variant is a state the port can name; two of them are states Java has and
/// crashes on, and the third is a lookup Java does not perform.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// The key handed to [`JobView::decode`] names no registered job — including a
    /// key in another mod's namespace. Java's wire carries an index instead
    /// (`DefaultJobView.java:53`), so it has no branch here; a save does, and
    /// `crate::jobs::Job::from_saved_key` is the same lookup (`AbstractJob.java:192`).
    UnknownEntry { found: String },
    /// "Which citizen holds this job." Java's constructor takes the citizen and
    /// drops it (`DefaultJobView.java:39-42`), so the answer does not exist on
    /// either side.
    NoCitizen,
}

impl Refusal {
    /// A stable name, namespaced like a registry entry: a log line has to be
    /// searchable and can never be mistaken for a player-facing sentence.
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::UnknownEntry { .. } => "views.job.unknown_entry",
            Refusal::NoCitizen => "views.job.no_citizen",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())?;
        if let Refusal::UnknownEntry { found } = self {
            write!(f, " ({found})")?;
        }
        Ok(())
    }
}

impl std::error::Error for Refusal {}

/// `DefaultJobView`: the job a citizen holds, as the client's copy of it.
///
/// The entry is not optional here, which is the one deliberate difference from
/// Java: see the module note, point 3.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the four fields Java keeps, minus the citizen it drops
pub struct JobView {
    entry: Job,
    async_requests: Vec<Token>,
    colony: i32,
}

impl JobView {
    /// A view with no async request, which is what a fresh job has (`:22`).
    pub fn new(colony: i32, entry: Job) -> JobView {
        JobView {
            entry,
            async_requests: Vec::new(),
            colony,
        }
    }

    /// `deserialize`'s two reads (`:44-54`), in Java's order: the async tokens
    /// first, the registry entry last.
    ///
    /// The key is accepted with or without its namespace, because that is what
    /// [`Job::from_saved_key`] does for a save; a key naming no job is
    /// [`Refusal::UnknownEntry`] and **produces no view**, where Java would build
    /// one with a null entry and throw on the first `getName`.
    pub fn decode(colony: i32, key: &str, async_requests: Vec<Token>) -> Result<JobView, Refusal> {
        let entry = Job::from_saved_key(key).ok_or_else(|| Refusal::UnknownEntry {
            found: key.to_owned(),
        })?;
        Ok(JobView {
            entry,
            async_requests,
            colony,
        })
    }

    /// `getEntry` (`:62-66`).
    pub fn entry(&self) -> Job {
        self.entry
    }

    /// `getName` (`:56-60`): the **translation key**, built by `JobEntry`
    /// (`JobEntry.java:129`), never the English text.
    pub fn name(&self) -> String {
        self.entry.translation_key()
    }

    /// `getAsyncRequests` (`:82-86`). Java hands out its own mutable `HashSet`;
    /// the port hands out a slice, so a caller cannot clear the job's set by
    /// accident — the one place the port is stricter than the source.
    pub fn async_requests(&self) -> &[Token] {
        &self.async_requests
    }

    /// `getColonyView` (`:72-75`), reduced to the id: the port has no colony view,
    /// and Java's method is `protected` anyway, so no caller outside the package
    /// reads it.
    pub fn colony(&self) -> i32 {
        self.colony
    }

    /// "Which citizen holds this job" — answered with a named refusal, because
    /// Java's constructor drops the citizen it is given (`:39-42`).
    pub fn citizen(&self) -> Result<i32, Refusal> {
        Err(Refusal::NoCitizen)
    }

    /// `setEntry` (`IJobView.java:37-41`, `DefaultJobView.java:88-92`).
    ///
    /// **This is a writer, and the brief's "read-only" is false because of it.** It
    /// patches the client's copy and nothing else: no colony, no citizen and no
    /// async set moves, which the test below pins. Java's setter also accepts
    /// `null` (`:91`) and makes the next `getName` throw; the port takes a [`Job`],
    /// so that state is not expressible.
    pub fn set_entry(&mut self, entry: Job) {
        self.entry = entry;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jobs::Job;

    #[test]
    fn the_name_is_the_translation_key_and_not_the_display_name() {
        let view = JobView::new(4, Job::Builder);
        assert_eq!(view.name(), "com.minecolonies.job.builder", "JobEntry.java:129");
        // `Job::display` is the English text; a view must not answer it.
        assert_ne!(view.name(), Job::Builder.display());
        // The two jobs whose path and text disagree the most.
        assert_eq!(JobView::new(0, Job::Cook).name(), "com.minecolonies.job.cook");
        assert_eq!(Job::Cook.display(), "Waiter");
    }

    #[test]
    fn a_key_that_names_no_job_is_refused_and_says_what_it_read() {
        assert_eq!(
            JobView::decode(1, "minecolonies:nobody", Vec::new()),
            Err(Refusal::UnknownEntry {
                found: "minecolonies:nobody".to_owned()
            })
        );
        assert_eq!(
            JobView::decode(1, "othermod:builder", Vec::new()).unwrap_err().name(),
            "views.job.unknown_entry"
        );
    }

    #[test]
    fn a_bare_path_and_a_namespaced_key_name_the_same_job() {
        // The wire carries an index, a save carries `minecolonies:builder`
        // (`AbstractJob.java:192`), a hand-written tag usually carries `builder`.
        for key in ["builder", "minecolonies:builder"] {
            let view = JobView::decode(7, key, Vec::new()).expect(key);
            assert_eq!(view.entry(), Job::Builder);
            assert_eq!(view.colony(), 7);
        }
    }

    #[test]
    fn the_chef_id_from_before_the_split_decodes_to_the_chef() {
        // `ModJobsInitializer.java:298-302` produces a `JobChef` for that id.
        let view = JobView::decode(0, "minecolonies:cookassistant", Vec::new())
            .expect("a save written before the split still loads");
        assert_eq!(view.entry(), Job::Chef);
        assert_eq!(view.name(), "com.minecolonies.job.chef");
    }

    #[test]
    fn the_async_set_is_replaced_wholesale() {
        // `deserialize` clears before it reads (`:47`), so a job with no pending
        // request ends with none — not with the two it had.
        let two = vec![Token::new(1), Token::new(2)];
        let first = JobView::decode(0, "builder", two).expect("builder");
        assert_eq!(first.async_requests().len(), 2);
        let second = JobView::decode(0, "builder", Vec::new()).expect("builder");
        assert!(second.async_requests().is_empty());
    }

    #[test]
    fn the_view_cannot_say_whose_job_it_is() {
        // The constructor takes an `ICitizenDataView` and drops it (`:39-42`).
        let view = JobView::new(2, Job::Farmer);
        assert_eq!(view.citizen(), Err(Refusal::NoCitizen));
        assert_eq!(Refusal::NoCitizen.name(), "views.job.no_citizen");
    }

    #[test]
    fn set_entry_patches_the_copy_and_nothing_else() {
        let mut view = JobView::decode(3, "builder", vec![Token::new(9)]).expect("builder");
        view.set_entry(Job::Chef);
        assert_eq!(view.entry(), Job::Chef);
        assert_eq!(view.name(), "com.minecolonies.job.chef");
        // Nothing else moved: the colony, the async set.
        assert_eq!(view.colony(), 3);
        assert_eq!(view.async_requests(), &[Token::new(9)]);
    }
}
