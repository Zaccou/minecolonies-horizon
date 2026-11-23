//! What a job saves: the four tags of `AbstractJob.serializeNBT`, and the read
//! that puts them back.
//!
//! Java reference: `core/colony/jobs/AbstractJob.java:188-228` (the two methods),
//! `:53-55` (three tag names) and `api/util/constant/NbtTagConstants.java:574`
//! (the fourth), with `api/util/BlockPosUtil.java:88-96` for the shape of the
//! position and `:190-197` for its read.
//!
//! **Four tags, and not one field of a job class.** A `JobMiner` and a `JobBaker`
//! save exactly the same compound; what differs is the `type` string, which is what
//! selects the class on load:
//!
//! | tag | type | written when | read as |
//! | --- | --- | --- | --- |
//! | `type` | `String`, `minecolonies:builder` | always (`:192`) | the registry lookup, not by the job |
//! | `asyncRequests` | `List` of `Compound` | always, possibly empty (`:193-197`) | empty when absent (`:212-218`) |
//! | `actionsDone` | `Int` | always (`:198`) | `0` when absent (`:219-222`) |
//! | `workPos` | `Compound` `{x,y,z}` ints | **only when the hut is known** (`:200-203`) | absent when absent (`:224-227`) |
//!
//! **What is not a job's own data, and what that costs.** Three of the four values
//! belong to something else: the key is the registry's entry (`JobEntry.getKey`),
//! each async token is a *request token* serialized by
//! `StandardFactoryController` (`:194-197`), and the position is the work
//! building's id. The port carries all four as data and carries **none of the two
//! codecs**: a token stays an opaque [`Tag::Compound`] and the caller hands in only
//! the ones its request manager still resolves, which is the filter Java applies at
//! `:195`. `MANQUANT.md` records the token codec as the one thing missing.
//!
//! **Reading is a replacement, not a merge.** `deserializeNBT` clears the set of
//! async requests *before* looking at the tag (`:211`), so a save without that tag
//! leaves the job with none rather than with the ones it had. [`read`] answers a
//! whole value, which is that rule written down.
//!
//! **Where the port refuses and Java coerces.** `actionsDone` is written as an
//! `Int`, and `CompoundTag.getInt` would read a `Short` or a `Long` as one too —
//! but that coercion lives in the engine's `CompoundTag`, which is not in this
//! repository, so it is marked `a verifier` rather than guessed: the port refuses a
//! tag of another type by name. A missing tag is not a refusal, because in Java it
//! is not an error either — `:219` and `:224` both test `contains` first.

use mod_api::{Compound, Tag};

use super::job::Job;

/// `NbtTagConstants.TAG_JOB_TYPE`, the value `"type"`
/// (`api/util/constant/NbtTagConstants.java:574`).
pub const TAG_JOB_TYPE: &str = "type";

/// `AbstractJob.TAG_ASYNC_REQUESTS` (`core/colony/jobs/AbstractJob.java:53`).
pub const TAG_ASYNC_REQUESTS: &str = "asyncRequests";

/// `AbstractJob.TAG_ACTIONS_DONE` (`core/colony/jobs/AbstractJob.java:54`).
pub const TAG_ACTIONS_DONE: &str = "actionsDone";

/// `AbstractJob.TAG_WORK_POS` (`core/colony/jobs/AbstractJob.java:55`).
pub const TAG_WORK_POS: &str = "workPos";

/// The keys of the nested position compound (`BlockPosUtil.java:91-93`).
pub const TAG_POS_X: &str = "x";
/// See [`TAG_POS_X`].
pub const TAG_POS_Y: &str = "y";
/// See [`TAG_POS_X`].
pub const TAG_POS_Z: &str = "z";

/// The namespace every job key carries: `Constants.MOD_ID`, and what
/// `new ResourceLocation(Constants.MOD_ID, path)` builds
/// (`api/colony/jobs/ModJobs.java:13`).
pub const JOB_NAMESPACE: &str = "minecolonies";

/// The saved state of one job — `AbstractJob`'s four tags as one value.
#[derive(Clone, Debug, PartialEq)]
pub struct SavedJob {
    /// The job the `type` tag names.
    pub job: Job,
    /// The async request tokens, each an opaque compound: the caller passes only
    /// the ones its request manager still resolves (`AbstractJob.java:194-197`).
    pub async_requests: Vec<Compound>,
    /// `actionsDone`: how many actions the worker has taken since its last dump
    /// (`AbstractJob.java:198`, incremented at `:369-379`).
    pub actions_done: i32,
    /// `workPos`: the id of the hut the citizen works at, `None` for a citizen
    /// with no work building (`AbstractJob.java:200-203`).
    pub work_pos: Option<(i32, i32, i32)>,
}

/// Why a saved compound cannot be read as a job.
///
/// Each variant is a value, not a panic: every one is reachable from a tag that a
/// data pack, an old save or a hand edit can produce.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum NbtRefusal {
    /// The tag handed in is not a compound at all.
    NotACompound,
    /// No `type` key: Java's registry lookup has nothing to resolve.
    MissingType,
    /// `type` holds something other than a string (`putString` writes a string,
    /// `AbstractJob.java:192`).
    TypeNotAString,
    /// The key is well formed and names no registered job — including a key in
    /// another mod's namespace. The key itself is the caller's, not the refusal's.
    UnknownJob,
    /// `actionsDone` is present but is not an `Int` (see the module note).
    ActionsDoneNotAnInt,
    /// `asyncRequests` is present and is not a list of compounds (`:214`).
    AsyncRequestsNotAListOfCompounds,
    /// `workPos` is present but is not a compound (`BlockPosUtil.java:192`).
    WorkPosNotACompound,
    /// A coordinate of `workPos` is present but is not an `Int`
    /// (`BlockPosUtil.java:193-195`).
    WorkPosCoordinateNotAnInt,
}

impl NbtRefusal {
    /// A stable name, for a log line or a test.
    pub fn name(self) -> &'static str {
        match self {
            NbtRefusal::NotACompound => "nbt.not_a_compound",
            NbtRefusal::MissingType => "nbt.missing_type",
            NbtRefusal::TypeNotAString => "nbt.type_not_a_string",
            NbtRefusal::UnknownJob => "nbt.unknown_job",
            NbtRefusal::ActionsDoneNotAnInt => "nbt.actions_done_not_an_int",
            NbtRefusal::AsyncRequestsNotAListOfCompounds => "nbt.async_not_a_list",
            NbtRefusal::WorkPosNotACompound => "nbt.work_pos_not_a_compound",
            NbtRefusal::WorkPosCoordinateNotAnInt => "nbt.work_pos_coordinate_not_an_int",
        }
    }
}

impl std::fmt::Display for NbtRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for NbtRefusal {}

/// The key Java writes for a job, `minecolonies:builder` (`AbstractJob.java:192`).
///
/// Built from the path, so it cannot disagree with [`Job::path`] — the same reason
/// [`Job::translation_key`] is built and not stored.
pub fn key_of(job: Job) -> String {
    format!("{JOB_NAMESPACE}:{}", job.path())
}

/// The four tags of one job as the compound `serializeNBT` writes
/// (`AbstractJob.java:188-206`).
///
/// The key is written first, then the async list (**always**, even empty: Java
/// calls `put` unconditionally at `:193`), then the action count, then the position
/// only when there is one (`:200`).
pub fn write(saved: &SavedJob) -> Tag {
    let mut compound = Compound::new();
    compound.insert(
        TAG_JOB_TYPE.into(),
        Tag::String(key_of(saved.job).as_str().into()),
    );
    compound.insert(
        TAG_ASYNC_REQUESTS.into(),
        Tag::List(
            saved
                .async_requests
                .iter()
                .cloned()
                .map(Tag::Compound)
                .collect(),
        ),
    );
    compound.insert(TAG_ACTIONS_DONE.into(), Tag::Int(saved.actions_done));
    if let Some((x, y, z)) = saved.work_pos {
        // `BlockPosUtil.write` builds a nested compound with three ints
        // (`api/util/BlockPosUtil.java:88-96`), not a long and not an int array.
        let mut pos = Compound::new();
        pos.insert(TAG_POS_X.into(), Tag::Int(x));
        pos.insert(TAG_POS_Y.into(), Tag::Int(y));
        pos.insert(TAG_POS_Z.into(), Tag::Int(z));
        compound.insert(TAG_WORK_POS.into(), Tag::Compound(pos));
    }
    Tag::Compound(compound)
}

/// The job a saved compound names, without reading anything else — the lookup a
/// loader does before it can build the class (`AbstractJob.java:192`).
pub fn read_job(tag: &Tag) -> Result<Job, NbtRefusal> {
    if !matches!(tag, Tag::Compound(_)) {
        return Err(NbtRefusal::NotACompound);
    }
    let key = match tag.get(TAG_JOB_TYPE) {
        Some(Tag::String(key)) => key.to_string_lossy(),
        Some(_) => return Err(NbtRefusal::TypeNotAString),
        None => return Err(NbtRefusal::MissingType),
    };
    Job::from_saved_key(&key).ok_or(NbtRefusal::UnknownJob)
}

/// Everything `deserializeNBT` reads, as one value (`AbstractJob.java:208-228`).
///
/// A missing `asyncRequests` or `actionsDone` is not a refusal: Java tests
/// `contains` before reading (`:212`, `:219`) and the port answers the default.
/// A `workPos` that is present must have the shape `BlockPosUtil.read` expects.
pub fn read(tag: &Tag) -> Result<SavedJob, NbtRefusal> {
    let job = read_job(tag)?;

    let async_requests = match tag.get(TAG_ASYNC_REQUESTS) {
        Some(Tag::List(items)) => items
            .iter()
            .map(|item| match item {
                Tag::Compound(inner) => Ok(inner.clone()),
                // `NBTUtils.streamCompound` reads a list *of compounds*; a list
                // that holds anything else is not one (`:214`).
                _ => Err(NbtRefusal::AsyncRequestsNotAListOfCompounds),
            })
            .collect::<Result<Vec<_>, _>>()?,
        // `getList` on a missing or non-list tag answers an empty list.
        _ => Vec::new(),
    };

    let actions_done = match tag.get(TAG_ACTIONS_DONE) {
        Some(Tag::Int(value)) => *value,
        Some(_) => return Err(NbtRefusal::ActionsDoneNotAnInt),
        None => 0,
    };

    let work_pos = match tag.get(TAG_WORK_POS) {
        Some(pos @ Tag::Compound(_)) => Some((
            coordinate(pos, TAG_POS_X)?,
            coordinate(pos, TAG_POS_Y)?,
            coordinate(pos, TAG_POS_Z)?,
        )),
        Some(_) => return Err(NbtRefusal::WorkPosNotACompound),
        None => None,
    };

    Ok(SavedJob {
        job,
        async_requests,
        actions_done,
        work_pos,
    })
}

/// One coordinate of the position compound, `0` when the key is absent — what
/// `CompoundTag.getInt` answers for a key that is not there
/// (`BlockPosUtil.java:193-195` reads three keys unconditionally).
fn coordinate(pos: &Tag, key: &str) -> Result<i32, NbtRefusal> {
    match pos.get(key) {
        Some(Tag::Int(value)) => Ok(*value),
        Some(_) => Err(NbtRefusal::WorkPosCoordinateNotAnInt),
        None => Ok(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saved() -> SavedJob {
        SavedJob {
            job: Job::Builder,
            async_requests: Vec::new(),
            actions_done: 7,
            work_pos: Some((10, 64, -3)),
        }
    }

    fn with_type(key: &str) -> Tag {
        let mut compound = Compound::new();
        compound.insert(TAG_JOB_TYPE.into(), Tag::String(key.into()));
        Tag::Compound(compound)
    }

    #[test]
    fn the_four_tag_names_are_the_ones_java_writes() {
        assert_eq!(TAG_JOB_TYPE, "type", "NbtTagConstants.java:574");
        assert_eq!(TAG_ASYNC_REQUESTS, "asyncRequests", "AbstractJob.java:53");
        assert_eq!(TAG_ACTIONS_DONE, "actionsDone", "AbstractJob.java:54");
        assert_eq!(TAG_WORK_POS, "workPos", "AbstractJob.java:55");
        assert_eq!(key_of(Job::Builder), "minecolonies:builder");
    }

    #[test]
    fn a_round_trip_gives_the_same_job_back() {
        let tag = write(&saved());
        assert_eq!(read(&tag), Ok(saved()));
    }

    #[test]
    fn the_position_is_a_nested_compound_with_three_ints() {
        let tag = write(&saved());
        let pos = tag.get(TAG_WORK_POS).expect("a workPos");
        assert!(
            matches!(pos, Tag::Compound(_)),
            "workPos is not a compound: {pos:?}"
        );
        assert_eq!(pos.get("x"), Some(&Tag::Int(10)));
        assert_eq!(pos.get("y"), Some(&Tag::Int(64)));
        assert_eq!(pos.get("z"), Some(&Tag::Int(-3)));
        // and a job with no hut writes no `workPos` at all (`:200-203`).
        let homeless = SavedJob {
            work_pos: None,
            ..saved()
        };
        let tag = write(&homeless);
        assert_eq!(tag.get(TAG_WORK_POS), None);
        assert_eq!(read(&tag), Ok(homeless));
    }

    #[test]
    fn the_async_list_is_written_even_when_it_is_empty_and_the_action_count_is_an_int() {
        let tag = write(&saved());
        assert_eq!(tag.get(TAG_ASYNC_REQUESTS), Some(&Tag::List(Vec::new())));
        assert_eq!(tag.get(TAG_ACTIONS_DONE), Some(&Tag::Int(7)));
    }

    #[test]
    fn a_missing_tag_answers_the_default_instead_of_refusing() {
        // Only the type: what `deserializeNBT` sees for a job that never ran.
        let read_back = read(&with_type("minecolonies:miner")).expect("the type is enough");
        assert_eq!(read_back.job, Job::Miner);
        assert_eq!(read_back.actions_done, 0);
        assert_eq!(read_back.work_pos, None);
        assert!(read_back.async_requests.is_empty());
    }

    #[test]
    fn the_deprecated_id_loads_a_chef() {
        // ModJobsInitializer.java:298-302 produces a `JobChef` for `cookassistant`.
        assert_eq!(read_job(&with_type("minecolonies:cookassistant")), Ok(Job::Chef));
    }

    #[test]
    fn every_refusal_is_named_and_reachable() {
        assert_eq!(read(&Tag::Int(1)), Err(NbtRefusal::NotACompound));
        assert_eq!(
            read(&Tag::Compound(Compound::new())),
            Err(NbtRefusal::MissingType)
        );

        let mut not_a_string = Compound::new();
        not_a_string.insert(TAG_JOB_TYPE.into(), Tag::Int(3));
        assert_eq!(
            read(&Tag::Compound(not_a_string)),
            Err(NbtRefusal::TypeNotAString)
        );

        assert_eq!(
            read(&with_type("minecolonies:nobody")),
            Err(NbtRefusal::UnknownJob)
        );
        // another mod's namespace is not this registry
        assert_eq!(
            read(&with_type("othermod:builder")),
            Err(NbtRefusal::UnknownJob)
        );
        // a bare path is read as this mod's (`Job::from_saved_key`)
        assert_eq!(read_job(&with_type("builder")), Ok(Job::Builder));

        let mut bad_count = match with_type("minecolonies:farmer") {
            Tag::Compound(compound) => compound,
            _ => unreachable!(),
        };
        bad_count.insert(TAG_ACTIONS_DONE.into(), Tag::Long(7));
        assert_eq!(
            read(&Tag::Compound(bad_count)),
            Err(NbtRefusal::ActionsDoneNotAnInt)
        );

        let mut bad_pos = match with_type("minecolonies:farmer") {
            Tag::Compound(compound) => compound,
            _ => unreachable!(),
        };
        bad_pos.insert(TAG_WORK_POS.into(), Tag::Int(3));
        assert_eq!(
            read(&Tag::Compound(bad_pos)),
            Err(NbtRefusal::WorkPosNotACompound)
        );

        let mut bad_coord = match with_type("minecolonies:farmer") {
            Tag::Compound(compound) => compound,
            _ => unreachable!(),
        };
        let mut pos = Compound::new();
        pos.insert(TAG_POS_X.into(), Tag::Int(1));
        pos.insert(TAG_POS_Y.into(), Tag::Double(0));
        pos.insert(TAG_POS_Z.into(), Tag::Int(2));
        bad_coord.insert(TAG_WORK_POS.into(), Tag::Compound(pos));
        assert_eq!(
            read(&Tag::Compound(bad_coord)),
            Err(NbtRefusal::WorkPosCoordinateNotAnInt)
        );
    }

    #[test]
    fn a_list_that_is_not_made_of_compounds_is_not_an_async_list() {
        let mut compound = match with_type("minecolonies:farmer") {
            Tag::Compound(compound) => compound,
            _ => unreachable!(),
        };
        compound.insert(TAG_ASYNC_REQUESTS.into(), Tag::List(vec![Tag::Int(1)]));
        assert_eq!(
            read(&Tag::Compound(compound)),
            Err(NbtRefusal::AsyncRequestsNotAListOfCompounds)
        );
    }

    #[test]
    fn an_opaque_token_comes_back_untouched() {
        // The port does not decode a request token; it must not lose it either.
        let mut token = Compound::new();
        token.insert("id".into(), Tag::String("abc".into()));
        let with_token = SavedJob {
            async_requests: vec![token.clone()],
            ..saved()
        };
        let tag = write(&with_token);
        let read_back = read(&tag).expect("a token round trip");
        assert_eq!(read_back.async_requests, vec![token]);
    }
}
