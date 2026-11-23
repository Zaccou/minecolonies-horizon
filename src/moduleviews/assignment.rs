//! Who may sit in a module, how many seats it has, and when it is full.
//!
//! Java reference: six classes of `moduleviews/`, plus the base they all inherit —
//! `WorkerBuildingModuleView.java` (208 lines, whose window is already
//! `crate::ui_window_03::hire`), `CourierAssignmentModuleView.java` (139),
//! `MinerAssignmentModuleView.java` (138), `PupilBuildingModuleView.java` (15),
//! `StudentBuildingModuleView.java` (15), `KnightSquireBuildingModuleView.java`
//! (16) and `ArcherSquireModuleView.java` (16).
//!
//! **The seat counts are not this file's invention.** Java computes them in
//! `getMaxInhabitants()` of the view, and the port already has the same numbers in
//! `crate::colony_buildings::capacity` (`TwiceLevel` for the courier, `Flat(1)`
//! for the miner): those are the numbers, this is the view that reads them. What
//! was missing is the **admission test** — `canAssign` — because it lives on the
//! client and nowhere else.
//!
//! **Three admission rules, not one.** Java writes three different bodies, and the
//! differences are not cosmetic:
//!
//! | View | Who it accepts | Where |
//! | --- | --- | --- |
//! | `WorkerBuildingModuleView` | any adult, and **also** one employed elsewhere if the employer's own view says it can be hired as this job | `:155-162` |
//! | `PupilBuildingModuleView` | a **child** nobody employs, or one already here | `:11-14` |
//! | `Courier` / `Miner` | not held by another module of the same class in another hut, **and** already carrying the trade | `CourierAssignmentModuleView.java:101-113`, `MinerAssignmentModuleView.java:101-113` |
//!
//! The first rule is the one that surprises: `canBeHiredAs` is `false` by default
//! (`AbstractBuildingModuleView.java:74-77`) and only three classes answer `true` —
//! the student module for **every** job (`StudentBuildingModuleView.java:11-14`)
//! and the two squire modules for their own trade. So a farmer may take a citizen
//! out of a school and out of nowhere else: a builder's module cannot lend its
//! builder to a farm. `crate::ui_window_03::hire` takes `canAssign`'s answer as an
//! input (`hire::Candidate::assignable`) and nothing in the crate computed it;
//! [`may_assign_worker`] is that body.
//!
//! **What is deliberately not repeated.** `isFull()` of the worker view — the
//! `!allowsAssignment() || assigned >= max` of `WorkerBuildingModuleView.java:200`
//! — is in `crate::ui_window_03::hire::State::is_full`, and the living house's
//! `getMax()` is in `crate::ui_window_10::living`. Only the two views that
//! **override** `isFull` are here, and they override it in the same way: neither
//! looks at `allowsAssignment` at all.

use crate::jobs::Job;

/// What a module's own view answers to `canBeHiredAs`: can the citizen sitting in
/// *this* module be taken to be hired as that job?
///
/// `false` by default (`AbstractBuildingModuleView.java:74-77`), `true` for every
/// job in the student module (`StudentBuildingModuleView.java:11-14`), and one job
/// for each squire module (`KnightSquireBuildingModuleView.java:12-15` asks for
/// `ModJobs.knight`, i.e. `Job::Knight`; `ArcherSquireModuleView.java:12-15` asks
/// for `ModJobs.archer`, whose registry id is `ranger`, i.e. `Job::Ranger`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: three bodies in Java — no override, an unconditional true, one job
pub enum Hireable {
    /// No override: the base class's `false`.
    Never,
    /// `return true;` whatever the job.
    Any,
    /// `return jobEntry == ModJobs.<x>.get();`, read as a job of this crate.
    Only(Job),
}

impl Hireable {
    /// `canBeHiredAs(job)`.
    pub fn covers(self, job: Job) -> bool {
        match self {
            Hireable::Never => false,
            Hireable::Any => true,
            Hireable::Only(only) => only == job,
        }
    }
}

/// What the view's window knows about one citizen — the sub-slice of
/// `ICitizenDataView` the admission tests read, and nothing else.
///
/// `crate::ui_window_03::hire::Candidate` is the same citizen for another window:
/// it carries a name, a home and a pause flag, and **no job**, because the
/// assignment screen never asks. `job: None` is `getJobView() == null`, which the
/// courier and miner tests read twice (`:112`) and the worker test never reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seen {
    /// `getId()`.
    pub id: i32,
    /// `isChild()`.
    pub child: bool,
    /// `getWorkBuilding()`, `None` for a citizen the colony has not hired.
    pub work: Option<[i32; 3]>,
    /// `getJobView().getEntry()`, `None` when the citizen has no job view.
    pub job: Option<Job>,
}

/// What the window knows about the **other** modules of the colony.
///
/// Two of Java's three admission tests walk the whole building list
/// (`getClientBuildingManager().getBuildings()`), each asking a different question
/// of it: the worker test wants a view that can be hired as *this job*, the courier
/// and miner tests want a module **of their own class** that already holds the
/// citizen. Both lists are passed in rather than re-derived, because the port's
/// `crate::building::Building` holds one worker and one module list per hut and
/// cannot answer "what does the view of hut X say" on its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Around<'a> {
    /// The hut whose module is asking (`buildingView.getId()`), the one the
    /// courier test excludes from its walk (`:105`).
    pub here: [i32; 3],
    /// `getAssignedCitizens()` of the module asking, in ids (`:159`).
    pub here_ids: &'a [i32],
    /// Every **other** module of the same class in the colony, and the ids it holds
    /// — the courier's and the miner's second `canAssign` condition.
    pub rivals: &'a [([i32; 3], &'a [i32])],
    /// Every building, with what its worker modules answer to `canBeHiredAs` for
    /// this module's job — the worker test's third condition (`:160-161`).
    pub hireable: &'a [([i32; 3], Hireable)],
}

impl<'a> Around<'a> {
    /// Nobody else: the citizen's own hut is the only one that exists.
    pub const ALONE: Around<'static> = Around {
        here: [0, 0, 0],
        here_ids: &[],
        rivals: &[],
        hireable: &[],
    };
}

/// The six assignment views this module answers for.
///
/// `WorkerBuildingModuleView` and `LivingBuildingModuleView` are deliberately
/// absent: their window is `crate::ui_window_03` and `crate::ui_window_10`, and
/// with them the two rules those modules own (`isFull`, `getMax`). What is here is
/// the two views that override the seat count, and the four subclasses that
/// override an admission test.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: six views, and a seventh would need its own Java body
pub enum Assignment {
    /// `CourierAssignmentModuleView`: two seats per level, couriers only, one hut.
    Courier,
    /// `MinerAssignmentModuleView`: one seat, quarriers only, one quarry.
    Miner,
    /// `PupilBuildingModuleView`: children, unassigned.
    Pupil,
    /// `StudentBuildingModuleView`: any job may take one of its students.
    Student,
    /// `KnightSquireBuildingModuleView`: a knight, and only a knight.
    KnightSquire,
    /// `ArcherSquireModuleView`: an archer (`ranger`), and only that.
    ArcherSquire,
}

impl Assignment {
    /// All six, for the tests that hold the table.
    pub const ALL: [Assignment; 6] = [
        Assignment::Courier,
        Assignment::Miner,
        Assignment::Pupil,
        Assignment::Student,
        Assignment::KnightSquire,
        Assignment::ArcherSquire,
    ];

    /// The Java class this variant ports.
    pub fn java(self) -> &'static str {
        match self {
            Assignment::Courier => "CourierAssignmentModuleView.java",
            Assignment::Miner => "MinerAssignmentModuleView.java",
            Assignment::Pupil => "PupilBuildingModuleView.java",
            Assignment::Student => "StudentBuildingModuleView.java",
            Assignment::KnightSquire => "KnightSquireBuildingModuleView.java",
            Assignment::ArcherSquire => "ArcherSquireModuleView.java",
        }
    }

    /// `getJobEntry()` — and only for the two views that answer it themselves.
    ///
    /// The four subclasses do not override it: their job is the `jobEntry` field
    /// the packet carries (`WorkerBuildingModuleView.java:102`), so `None` here
    /// means "the module's synced job", not "no job".
    pub fn hires(self) -> Option<Job> {
        match self {
            // `return ModJobs.delivery.get();` (:135-138), the one job whose entry
            // carries a `DmanJobView` (`ModJobsInitializer.java:40-42`).
            Assignment::Courier => Some(Job::Deliveryman),
            // `return ModJobs.quarrier.get();` (:134-137).
            Assignment::Miner => Some(Job::Quarrier),
            Assignment::Pupil
            | Assignment::Student
            | Assignment::KnightSquire
            | Assignment::ArcherSquire => None,
        }
    }

    /// `canBeHiredAs(job)` — what this module lends.
    pub fn hireable(self) -> Hireable {
        match self {
            // The two assignment views extend `AbstractBuildingModuleView`
            // (`CourierAssignmentModuleView.java:29`, `MinerAssignmentModuleView.java:29`)
            // and override nothing: the base's `false`.
            Assignment::Courier | Assignment::Miner => Hireable::Never,
            // `PupilBuildingModuleView` extends `WorkerBuildingModuleView`
            // (`:8`) and overrides only `canAssign`.
            Assignment::Pupil => Hireable::Never,
            Assignment::Student => Hireable::Any,
            Assignment::KnightSquire => Hireable::Only(Job::Knight),
            Assignment::ArcherSquire => Hireable::Only(Job::Ranger),
        }
    }

    /// `getMaxInhabitants()` at this level.
    ///
    /// `synced` is the `maxInhabitants` field of the packet, which starts at 1
    /// (`WorkerBuildingModuleView.java:44`) and is overwritten by `readInt`
    /// (`:100`). The two overriding views **ignore it**, and one of them reads it
    /// first and drops it: `CourierAssignmentModuleView.java:65` calls `buf.readInt()`
    /// and throws the value away, so a server that changed its mind about the
    /// formula would not be believed by the window. That is faithful, and it is
    /// why [`Assignment::Courier`] takes its number from the level.
    pub fn max_inhabitants(self, level: i32, synced: i32) -> i32 {
        match self {
            // `return this.buildingView.getBuildingLevel() * 2;` (:116-119).
            // Java multiplies a negative level without flinching; the port clamps,
            // as `crate::building::clamp_level` already does at the door.
            Assignment::Courier => level.max(0) * 2,
            // `return 1;` (:116-119).
            Assignment::Miner => 1,
            // The four subclasses inherit the synced field and its default of 1.
            Assignment::Pupil
            | Assignment::Student
            | Assignment::KnightSquire
            | Assignment::ArcherSquire => synced,
        }
    }

    /// `isFull()` — for the two views that override it, `None` for the four that
    /// inherit `WorkerBuildingModuleView.java:198-201` (in `crate::ui_window_03`).
    ///
    /// **`allowsAssignment` is not read here, and Java's override is why.** The
    /// base tests the hut's flag *or* a full module; both overrides replace that
    /// body with a bare `assigned >= max`, so a warehouse whose assignment is
    /// disabled still reports a free courier seat as free.
    pub fn is_full(self, assigned: usize, max: i32) -> Option<bool> {
        match self {
            Assignment::Courier => Some(assigned as i32 >= max),
            Assignment::Miner => Some(assigned as i32 >= max),
            Assignment::Pupil
            | Assignment::Student
            | Assignment::KnightSquire
            | Assignment::ArcherSquire => None,
        }
    }

    /// `canAssign(citizen)`.
    ///
    /// `module_job` is the job the module asks for — the field for the four
    /// subclasses, [`Self::hires`] for the two that override it.
    pub fn may_assign(self, module_job: Job, seen: &Seen, around: &Around<'_>) -> bool {
        match self {
            Assignment::Pupil => pupil(seen, around),
            Assignment::Courier | Assignment::Miner => {
                // The loop over the other buildings' modules of this class
                // (`:103-110`), then the three conjuncts of `:112`, in Java's order:
                // `!data.isChild()`, `getJobView() != null`, and the entry equal to
                // the job this view hires. Comparing two `Option<Job>` is the last
                // two at once — `seen.job == self.hires()` is false for a missing
                // view, and `hires()` is always `Some` here — but the child test is
                // its own conjunct and cannot be folded into either.
                not_held_elsewhere(seen, around) && !seen.child && seen.job == self.hires()
            }
            Assignment::Student | Assignment::KnightSquire | Assignment::ArcherSquire => {
                may_assign_worker(module_job, seen, around)
            }
        }
    }
}

/// The body of `WorkerBuildingModuleView.canAssign` (`:155-162`), which the three
/// subclasses inherit and `crate::ui_window_03` takes as an input.
///
/// Java, in its own order:
///
/// 1. `!citizen.isChild()` (`:157`);
/// 2. `getWorkBuilding() == null` (`:158`);
/// 3. or the citizen is already here (`:159`);
/// 4. or the hut it works in has a worker view answering
///    `canBeHiredAs(this job)` (`:160-161`). The `getBuilding(...) != null` guard
///    of `:160` is folded into the lookup here: a hut the colony map does not hold
///    contributes no row to `around.hireable`.
pub fn may_assign_worker(module_job: Job, seen: &Seen, around: &Around<'_>) -> bool {
    if seen.child {
        return false;
    }
    if seen.work.is_none() {
        return true;
    }
    if around.here_ids.contains(&seen.id) {
        return true;
    }
    around
        .hireable
        .iter()
        .any(|(building, hireable)| Some(*building) == seen.work && hireable.covers(module_job))
}

/// `PupilBuildingModuleView.canAssign` (`:11-14`): a child, and either nobody's or
/// already this module's. The `getAssignedCitizens().contains(...)` half means a
/// pupil already assigned stays assignable, which is what keeps the row's "done"
/// button lit on the citizen that is already there.
fn pupil(seen: &Seen, around: &Around<'_>) -> bool {
    seen.child && (seen.work.is_none() || around.here_ids.contains(&seen.id))
}

/// The walk over the colony's modules of the same class (`:103-110`): true when the
/// citizen is in none of them but this one.
///
/// Java skips its **own** building by id (`m -> !m.buildingView.getId().equals(...)`),
/// and asks `getModuleViewMatching` for the first match per building. The port takes
/// the already-flattened list, so the same skip is one comparison.
fn not_held_elsewhere(seen: &Seen, around: &Around<'_>) -> bool {
    !around
        .rivals
        .iter()
        .any(|(building, ids)| *building != around.here && ids.contains(&seen.id))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hut at a fixed position, for the colonial map.
    const HUT: [i32; 3] = [10, 64, 10];
    const OTHER: [i32; 3] = [40, 64, 10];

    fn adult(id: i32) -> Seen {
        Seen { id, child: false, work: None, job: None }
    }

    fn child(id: i32) -> Seen {
        Seen { id, child: true, work: None, job: None }
    }

    #[test]
    fn the_three_bodies_of_can_be_hired_as_are_the_three_java_has() {
        // AbstractBuildingModuleView.java:74-77 and the three overrides.
        assert!(!Hireable::Never.covers(Job::Farmer));
        assert!(Hireable::Any.covers(Job::Farmer));
        assert!(Hireable::Any.covers(Job::Knight));
        assert!(Hireable::Only(Job::Knight).covers(Job::Knight));
        assert!(!Hireable::Only(Job::Knight).covers(Job::Ranger));
        for view in Assignment::ALL {
            assert!(view.java().ends_with("ModuleView.java"), "{}", view.java());
        }
        assert_eq!(Assignment::Student.hireable(), Hireable::Any);
        assert_eq!(Assignment::KnightSquire.hireable(), Hireable::Only(Job::Knight));
        // `ModJobs.archer` is registered under the path `ranger` (ModJobs.java:28),
        // which is `Job::Ranger` and not `Job::ArcherTraining`.
        assert_eq!(Assignment::ArcherSquire.hireable(), Hireable::Only(Job::Ranger));
        assert_ne!(Job::Ranger, Job::ArcherTraining);
        assert_eq!(Assignment::Pupil.hireable(), Hireable::Never);
    }

    #[test]
    fn a_warehouse_takes_two_couriers_per_level() {
        // CourierAssignmentModuleView.java:116-119.
        for level in 0..=5 {
            assert_eq!(Assignment::Courier.max_inhabitants(level, 1), level * 2, "level {level}");
        }
        assert_eq!(Assignment::Courier.max_inhabitants(3, 0), 6);
        // The level-0 answer is 0, and that is what makes a fresh warehouse full:
        // `0 >= 0`. Java does not guard it and neither does the port.
        assert_eq!(
            Assignment::Courier.is_full(0, 0),
            Some(true),
            "a level-0 warehouse has no courier seat, and it is full"
        );
    }

    #[test]
    fn the_courier_seat_count_ignores_the_synced_field() {
        // `CourierAssignmentModuleView.java:65` reads the int and drops it.
        for synced in [-7, 0, 1, 4, 99] {
            assert_eq!(Assignment::Courier.max_inhabitants(2, synced), 4);
        }
        // A negative level never reaches Java's formula from its own code; the port
        // clamps rather than answering -2 seats.
        assert_eq!(Assignment::Courier.max_inhabitants(-3, 1), 0);
    }

    #[test]
    fn a_quarry_takes_one_miner_and_the_squires_take_the_synced_field() {
        // MinerAssignmentModuleView.java:116-119.
        for level in [-1, 0, 1, 5] {
            assert_eq!(Assignment::Miner.max_inhabitants(level, 7), 1, "level {level}");
        }
        // The four subclasses inherit WorkerBuildingModuleView.java:44 (`= 1`) and
        // :100 (the packet), so the synced value wins.
        for view in [
            Assignment::Pupil,
            Assignment::Student,
            Assignment::KnightSquire,
            Assignment::ArcherSquire,
        ] {
            assert_eq!(view.max_inhabitants(5, 1), 1);
            assert_eq!(view.max_inhabitants(5, 4), 4, "{:?}", view);
        }
    }

    #[test]
    fn the_two_overriding_views_have_a_full_test_and_the_four_do_not() {
        assert_eq!(Assignment::Miner.is_full(0, 1), Some(false));
        assert_eq!(Assignment::Miner.is_full(1, 1), Some(true));
        assert_eq!(Assignment::Courier.is_full(5, 6), Some(false));
        assert_eq!(Assignment::Courier.is_full(6, 6), Some(true));
        // `assigned >= max` is the whole body: two seats taken of two is full even
        // though the hut may have closed its assignment (Java's override drops the
        // base's `allowsAssignment` test).
        assert_eq!(Assignment::Courier.is_full(2, 2), Some(true));
        for view in [
            Assignment::Pupil,
            Assignment::Student,
            Assignment::KnightSquire,
            Assignment::ArcherSquire,
        ] {
            assert_eq!(view.is_full(9, 1), None, "{:?} inherits the base", view);
        }
    }

    #[test]
    fn a_child_is_never_a_worker() {
        // WorkerBuildingModuleView.java:157.
        let kid = child(4);
        assert!(!may_assign_worker(Job::Farmer, &kid, &Around::ALONE));
    }

    #[test]
    fn a_jobless_adult_is_assignable_and_so_is_one_already_here() {
        // `:158` and `:159`.
        assert!(may_assign_worker(Job::Farmer, &adult(1), &Around::ALONE));
        let mut here = adult(1);
        here.work = Some(HUT);
        let around = Around { here: HUT, here_ids: &[1], ..Around::ALONE };
        assert!(may_assign_worker(Job::Farmer, &here, &around));
    }

    #[test]
    fn a_citizen_employed_elsewhere_is_refused_unless_its_hut_lends_it() {
        // `:160-161`: the third branch asks the *employer's* view whether it can be
        // hired as this job, and the base answer is `false`.
        let mut busy = adult(2);
        busy.work = Some(OTHER);
        let never = Around {
            here: HUT,
            hireable: &[(OTHER, Hireable::Never)],
            ..Around::ALONE
        };
        assert!(
            !may_assign_worker(Job::Farmer, &busy, &never),
            "a builder's module cannot lend its builder to a farm"
        );
        // A school can: StudentBuildingModuleView says true to every job.
        let school = Around {
            here: HUT,
            hireable: &[(OTHER, Hireable::Any)],
            ..Around::ALONE
        };
        assert!(may_assign_worker(Job::Farmer, &busy, &school));
        // A knight can: only where the job asked for is the knight's.
        let barracks = Around {
            here: HUT,
            hireable: &[(OTHER, Hireable::Only(Job::Knight))],
            ..Around::ALONE
        };
        assert!(may_assign_worker(Job::Knight, &busy, &barracks));
        assert!(!may_assign_worker(Job::Farmer, &busy, &barracks));
        // The hut a citizen works in must be the one that answered: another hut's
        // school does not lend this one.
        let elsewhere_school = Around {
            here: HUT,
            hireable: &[([9, 9, 9], Hireable::Any)],
            ..Around::ALONE
        };
        assert!(!may_assign_worker(Job::Farmer, &busy, &elsewhere_school));
    }

    #[test]
    fn a_pupil_is_a_child_and_the_school_does_not_take_its_own_worker() {
        // PupilBuildingModuleView.java:11-14.
        assert!(may_assign_worker(Job::Student, &adult(3), &Around::ALONE));
        assert!(!Assignment::Pupil.may_assign(Job::Pupil, &adult(3), &Around::ALONE));
        assert!(Assignment::Pupil.may_assign(Job::Pupil, &child(3), &Around::ALONE));
        // A child that works elsewhere is not a pupil here, unless it is already here.
        let mut working = child(3);
        working.work = Some(OTHER);
        assert!(!Assignment::Pupil.may_assign(Job::Pupil, &working, &Around::ALONE));
        let around = Around { here: HUT, here_ids: &[3], ..Around::ALONE };
        assert!(Assignment::Pupil.may_assign(Job::Pupil, &working, &around));
    }

    #[test]
    fn a_courier_is_a_deliveryman_that_no_other_warehouse_holds() {
        // CourierAssignmentModuleView.java:101-113.
        let mut courier = adult(5);
        courier.job = Some(Job::Deliveryman);
        assert!(Assignment::Courier.may_assign(Job::Deliveryman, &courier, &Around::ALONE));
        // The trade is required: the window will not propose a farmer.
        let farmer = Seen { job: Some(Job::Farmer), ..adult(6) };
        assert!(!Assignment::Courier.may_assign(Job::Deliveryman, &farmer, &Around::ALONE));
        let no_view = adult(7);
        assert!(!Assignment::Courier.may_assign(Job::Deliveryman, &no_view, &Around::ALONE));
        // A child is refused whatever its trade.
        let kid = Seen { job: Some(Job::Deliveryman), ..child(8) };
        assert!(!Assignment::Courier.may_assign(Job::Deliveryman, &kid, &Around::ALONE));
        // Held by another warehouse: refused. Held by *this* one: not a rival.
        let rival = Around { here: HUT, rivals: &[(OTHER, &[5])], ..Around::ALONE };
        assert!(!Assignment::Courier.may_assign(Job::Deliveryman, &courier, &rival));
        let own = Around { here: HUT, rivals: &[(HUT, &[5])], ..Around::ALONE };
        assert!(Assignment::Courier.may_assign(Job::Deliveryman, &courier, &own));
        // Another trade's rival list is not consulted: a miner held elsewhere does
        // not block a courier, because each class walks its own modules.
        assert_eq!(Assignment::Courier.hires(), Some(Job::Deliveryman));
    }

    #[test]
    fn a_miner_is_a_quarrier_and_the_two_assignment_views_read_different_trades() {
        // MinerAssignmentModuleView.java:101-113 against CourierAssignmentModuleView.
        let mut quarrier = adult(9);
        quarrier.job = Some(Job::Quarrier);
        assert!(Assignment::Miner.may_assign(Job::Quarrier, &quarrier, &Around::ALONE));
        assert!(!Assignment::Courier.may_assign(Job::Deliveryman, &quarrier, &Around::ALONE));
        let mut courier = adult(9);
        courier.job = Some(Job::Deliveryman);
        assert!(!Assignment::Miner.may_assign(Job::Quarrier, &courier, &Around::ALONE));
        let rival = Around { here: HUT, rivals: &[(OTHER, &[9])], ..Around::ALONE };
        assert!(!Assignment::Miner.may_assign(Job::Quarrier, &quarrier, &rival));
        assert_eq!(Assignment::Miner.hires(), Some(Job::Quarrier));
    }

    #[test]
    fn the_four_subclasses_answer_the_worker_body() {
        // Student/Knight/Archer inherit `canAssign` and override only `canBeHiredAs`;
        // Pupil overrides the body. So a student module takes a **jobless** adult and
        // refuses a child (`WorkerBuildingModuleView.java:157`), like every worker
        // module.
        //
        // The job each view is asked for is its module's synced `jobEntry`
        // (`WorkerBuildingModuleView.java:192`), and for the two squire views it is
        // *not* the trade they lend: `student_work` runs
        // `WorkerBuildingModule(ModJobs.student, ...)` (`BuildingModules.java:409-412`),
        // `archery_work` runs `ModJobs.archerInTraining` (`:538-540`) and
        // `knight_training` runs `ModJobs.knightInTraining` (`:542-547`) — registered
        // as `archertraining` and `combattraining` (`ModJobs.java:35-36`). A squire
        // module never asks for a student, so asking it as one tests a state the
        // registry cannot build, and it skips the `canBeHiredAs` branch of `:160-161`,
        // which reads the job that is asked for.
        let alone = Around::ALONE;
        for (view, module_job) in [
            (Assignment::Student, Job::Student),
            (Assignment::KnightSquire, Job::CombatTraining),
            (Assignment::ArcherSquire, Job::ArcherTraining),
        ] {
            assert!(view.may_assign(module_job, &adult(11), &alone), "{:?}", view);
            assert!(!view.may_assign(module_job, &child(11), &alone), "{:?}", view);
        }
        // A citizen another hut already employs is refused, because the third
        // branch of `:160-161` asks the *employer's* view and `Around::ALONE` holds
        // none. The student module's `Any` answer is what it **lends**, not what it
        // may take: it does not open the door to this module.
        let busy = Seen { work: Some(OTHER), job: Some(Job::Student), ..adult(11) };
        assert!(!Assignment::Student.may_assign(Job::Student, &busy, &alone));
        // With a school lending its students, the same citizen is assignable.
        let school = Around { here: HUT, hireable: &[(OTHER, Hireable::Any)], ..Around::ALONE };
        assert!(Assignment::Student.may_assign(Job::Student, &busy, &school));
    }

    #[test]
    fn the_two_overriding_views_do_not_declare_a_job_of_their_own() {
        // The four subclasses read the synced `jobEntry`; only courier and miner
        // return one from `getJobEntry()`.
        assert_eq!(Assignment::Courier.hires(), Some(Job::Deliveryman));
        for view in [
            Assignment::Pupil,
            Assignment::Student,
            Assignment::KnightSquire,
            Assignment::ArcherSquire,
        ] {
            assert_eq!(view.hires(), None, "{:?}", view);
        }
    }
}
