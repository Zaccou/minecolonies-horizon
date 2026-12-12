//! The hospital's two books: which bed holds which patient, and one file
//! per patient.
//!
//! Java reference: `core/colony/buildings/workerbuildings/BuildingHospital.java`.
//! Both of its states live here — `bedMap: Map<BlockPos, Integer>`,
//! "map from beds to patients, 0 is empty" (`:52-55`), and
//! `patients: Map<Integer, Patient>` (`:58-60`).
//!
//! | What | Java | Here |
//! | --- | --- | --- |
//! | the bed -> patient map, 0 = free | `bedMap` (`:52-55`) | [`BedBook`] |
//! | a bed is registered once, at its head | `registerBlockPosition` (`:150-162`) | [`BedBook::register_bed`], [`BedBook::head_of`] |
//! | every known bed | `getBedList` (`:171-174`) | [`BedBook::beds`] |
//! | a patient takes a bed, 0 releases it | `registerPatient` (`:244-252`) | [`BedBook::register_patient`], [`BedBook::release_patient`] |
//! | the beds a sick citizen may read, free or not | `getBedList` (`:171-174`) and the free test of `findEmptyBed` (`EntityAISickTask.java:194-197`) | [`BedBook::fill_hospital_facts`] |
//! | the bed book on disk | `serializeNBT`/`deserializeNBT` (`:87-141`) | [`BedBook::to_compound`], [`BedBook::from_compound`] |
//! | one file per patient, id + state only | `patients` (`:58-60`), `Patient.java:26-36` | [`PatientBook`] |
//! | a file is created once, never reset | `checkOrCreatePatientFile` (`:230-234`) | [`PatientBook::check_or_create`] |
//! | a file is dropped, a state is set | `removePatientFile` (`:191-193`), `Patient.setState` (`Patient.java:79-82`) | [`PatientBook::remove`], [`PatientBook::set_state`] |
//! | the healer's file effects | `checkOrCreatePatientFile`/`removePatientFile` from `EntityAIWorkHealer.java:115,123` | [`PatientBook::apply`] |
//! | the file book on disk | `serializeNBT`/`deserializeNBT` (`:101-109`, `:130-140`), `Patient.write` (`Patient.java:86-91`) | [`PatientBook::to_compound`], [`PatientBook::from_compound`] |
//!
//! **No world call.** Java's `registerPatient` also calls `setBedOccupation`
//! (`:254-270`), which writes `OCCUPIED` on both halves of the bed. The port
//! has no `set_block` verb, so that half is not imitated here: this book is the
//! association bed -> patient and nothing else, and whoever wires it to a
//! world owes the two block writes.
//!
//! **The file book heals nobody.** Two links stay missing, and neither is
//! this file's: nothing feeds the healer's scene —
//! `ServiceTrade::job_facts()` (`src/ai_work_12/mod.rs:212-218`) builds
//! `HealerFacts::default()`, so in production `decide` sees an empty patient
//! list — and this book alone cannot fill `HealerFacts::patients`
//! (`src/ai_work_12/facts.rs:373`), whose `Patient` view
//! (`src/ai_work_12/facts.rs:250-267`) also carries `disease`, `present`,
//! `sick`, `has_space` and `cures` from the citizens, not from the book.
//! [`PatientBook::apply`] executes the healer's three file effects only; it
//! is a three-variant gate, not a general executor, and no production
//! caller invokes it yet.
//!
//! **Pure and ordered.** Nothing here calls the host. The maps are
//! [`BTreeMap`]s, so [`BedBook::beds`], [`BedBook::free_beds`] and
//! [`PatientBook::patients`] come out sorted, where Java's `HashMap`
//! answers in its own order (`getBedList`, `:171-174`; `getPatients`,
//! `:181-183`).

use std::collections::BTreeMap;

use mod_api::{Compound, Tag};

use crate::ai::facts::Pos;
use crate::ai_work_12::{Effect, PatientState};
use crate::entity_ai::facts::HospitalFacts;

/// `TAG_BEDS` (`api/util/constant/NbtTagConstants.java:408`): the key of the
/// bed list in the saved compound.
pub const TAG_BEDS: &str = "beds";
/// `TAG_POS` (`NbtTagConstants.java:51`): the key of a bed's position inside
/// its record.
pub const TAG_POS: &str = "pos";
/// `TAG_ID` (`NbtTagConstants.java:8`): the key of the patient id inside a
/// bed record — 0 for a free bed.
pub const TAG_ID: &str = "id";
/// `TAG_PATIENTS` (`NbtTagConstants.java:413`): the key of the patient file
/// list in the saved compound.
pub const TAG_PATIENTS: &str = "patients";
/// `TAG_STATUS` (`NbtTagConstants.java:72`): the key of a patient file's
/// state inside its record, the [`PatientState`] ordinal.
pub const TAG_STATUS: &str = "status";

/// The hospital's bed book (`bedMap`, `BuildingHospital.java:52-55`): every
/// known bed head and the citizen in it, 0 when the bed is free.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BedBook {
    bed_map: BTreeMap<[i32; 3], i32>,
}

impl BedBook {
    /// An empty book: no bed known yet.
    pub fn new() -> BedBook {
        BedBook::default()
    }

    /// Register a bed at its **head**, free (`:158-161`: put 0 only when the
    /// map does not hold the position yet). A bed already known keeps its
    /// patient: registering again changes nothing and answers `false`.
    ///
    /// Callers holding a foot position normalise it with [`BedBook::head_of`]
    /// first, as `registerBlockPosition` does (`:153-156`).
    pub fn register_bed(&mut self, head: [i32; 3]) -> bool {
        if self.bed_map.contains_key(&head) {
            return false;
        }
        self.bed_map.insert(head, 0);
        true
    }

    /// Put `citizen_id` in `bed` (`registerPatient`, `:244-246`): one
    /// unconditional write, so a second patient on the same bed replaces the
    /// first — on that bed only. The world-side half of Java's method
    /// (`setBedOccupation`, `:254-270`) is not called here.
    pub fn register_patient(&mut self, bed: [i32; 3], citizen_id: i32) {
        self.bed_map.insert(bed, citizen_id);
    }

    /// Give `bed` back (`registerPatient(bedPos, 0)`, `:244-252`): the bed
    /// stays known and reads free again.
    pub fn release_patient(&mut self, bed: [i32; 3]) {
        self.register_patient(bed, 0);
    }

    /// The patient in `bed`, or `None` when the bed is unknown **or** free
    /// (value 0, `:52-55`): a free bed has nobody in it.
    pub fn patient_of(&self, bed: [i32; 3]) -> Option<i32> {
        match self.bed_map.get(&bed) {
            Some(&patient) if patient != 0 => Some(patient),
            _ => None,
        }
    }

    /// Every known bed head, sorted (`getBedList`, `:171-174`).
    pub fn beds(&self) -> Vec<[i32; 3]> {
        self.bed_map.keys().copied().collect()
    }

    /// The known beds holding nobody (value 0 in `bedMap`,
    /// `BuildingHospital.java:52-55`), sorted.
    pub fn free_beds(&self) -> Vec<[i32; 3]> {
        self.bed_map
            .iter()
            .filter(|(_, patient)| **patient == 0)
            .map(|(bed, _)| *bed)
            .collect()
    }

    /// Fill [`HospitalFacts::beds`] and [`HospitalFacts::beds_free`] from
    /// this book: every known bed (`getBedList`, `BuildingHospital.java:171-174`),
    /// in the book's sorted order, with `true` exactly when no patient holds
    /// it — the occupancy half of the free test in `findEmptyBed`
    /// (`EntityAISickTask.java:194-197`, where Java reads the `OCCUPIED` flag
    /// `registerPatient` sets, `BuildingHospital.java:244-247`). A bed taken
    /// by [`BedBook::register_patient`] therefore leaves the free beds, and
    /// [`BedBook::release_patient`] (`registerPatient(bed, 0)`, `:244-252`)
    /// puts it back.
    ///
    /// Only those two fields are written: the hospital's position, the
    /// citizen's own bed and the cure stock stay the caller's to fill. The
    /// other three tests at `EntityAISickTask.java:194-197` (is a bed, is the
    /// head, empty above) are registration facts — a bed enters the book at
    /// its head ([`BedBook::register_bed`]) — not reads this book makes of
    /// the world.
    pub fn fill_hospital_facts(&self, facts: &mut HospitalFacts) {
        let beds = self.beds();
        facts.beds_free = beds
            .iter()
            .map(|bed| self.patient_of(*bed).is_none())
            .collect();
        facts.beds = beds
            .into_iter()
            .map(|bed| Pos::new(bed[0], bed[1], bed[2]))
            .collect();
    }

    /// The head of a bed from its **foot** and the bed's facing
    /// (`:153-156`: a foot registers at `pos.relative(FACING)`). `BedBlock`
    /// FACING is horizontal, so the Y never moves: only X and Z take the
    /// facing's step.
    pub fn head_of(foot: [i32; 3], facing: [i32; 3]) -> [i32; 3] {
        [foot[0] + facing[0], foot[1], foot[2] + facing[2]]
    }

    /// The book as Java writes it (`serializeNBT`, `:114-128`): `beds`, a
    /// list of `{pos, id}` records, the position as the `{x, y, z}` compound
    /// `BlockPosUtil.write` lays out (`api/util/BlockPosUtil.java:88-96`),
    /// `id` an int, 0 for a free bed. The list is written even when empty;
    /// Java writes the key only for a non-empty map (`:117-128`) and reads an
    /// absent one as empty either way (`:90`).
    pub fn to_compound(&self) -> Compound {
        let beds = self
            .bed_map
            .iter()
            .map(|(bed, patient)| {
                Tag::compound([
                    (TAG_POS, crate::hut::position(*bed)),
                    (TAG_ID, Tag::Int(*patient)),
                ])
            })
            .collect();
        Compound::from([(TAG_BEDS.into(), Tag::List(beds))])
    }

    /// Read a book back (`deserializeNBT`, `:87-99`).
    ///
    /// An absent `beds` key is an empty book — Java's `getList` answers an
    /// empty list (`:90`) — and a bed already read is not overwritten by a
    /// later record (`:95-97`). A record without a readable position is
    /// skipped (the port's own: `crate::hut::position_in` answers `None`
    /// where `BlockPosUtil.read`, `api/util/BlockPosUtil.java:190-197`,
    /// would answer the origin); a missing `id` reads 0, as `getInt` does
    /// (`:97`).
    pub fn from_compound(data: &Compound) -> BedBook {
        let mut book = BedBook::new();
        let Some(Tag::List(records)) = data.get(&TAG_BEDS.into()) else {
            return book;
        };
        for record in records {
            let Tag::Compound(record) = record else {
                continue;
            };
            let Some(bed) = crate::hut::position_in(record, TAG_POS) else {
                continue;
            };
            if book.bed_map.contains_key(&bed) {
                continue;
            }
            book.bed_map.insert(bed, int_in(record, TAG_ID).unwrap_or(0));
        }
        book
    }
}

/// The hospital's patient file book (`patients: Map<Integer, Patient>`,
/// `BuildingHospital.java:58-60`): one file per citizen, the citizen id and
/// the file state only — as Java's `Patient` carries nothing else
/// (`Patient.java:26-36`). This is storage, not the healer's `decide` view
/// (`crate::ai_work_12::Patient`, `src/ai_work_12/facts.rs:250-267`), which
/// adds the citizen's disease, presence and cures.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PatientBook {
    files: BTreeMap<u32, PatientState>,
}

impl PatientBook {
    /// An empty book: no file yet.
    pub fn new() -> PatientBook {
        PatientBook::default()
    }

    /// Open `citizen`'s file if it does not exist yet
    /// (`checkOrCreatePatientFile`, `:230-234`): a new file starts at
    /// [`PatientState::New`] (`Patient.java:32-36`), and an existing file's
    /// state is **never reset** — answering `false`, as
    /// [`BedBook::register_bed`] does for a known bed.
    pub fn check_or_create(&mut self, citizen: u32) -> bool {
        if self.files.contains_key(&citizen) {
            return false;
        }
        self.files.insert(citizen, PatientState::New);
        true
    }

    /// Drop `citizen`'s file (`removePatientFile`, `:191-193`): `true` when
    /// a file was there to drop, `false` — nothing changed — when the
    /// citizen is unknown.
    pub fn remove(&mut self, citizen: u32) -> bool {
        self.files.remove(&citizen).is_some()
    }

    /// Set the state of `citizen`'s file (`Patient.setState`,
    /// `Patient.java:79-82`): `false`, and the book unchanged, when the
    /// citizen has no file to set state on.
    pub fn set_state(&mut self, citizen: u32, state: PatientState) -> bool {
        match self.files.get_mut(&citizen) {
            Some(current) => {
                *current = state;
                true
            }
            None => false,
        }
    }

    /// The state of `citizen`'s file, or `None` when the citizen has none.
    pub fn get(&self, citizen: u32) -> Option<PatientState> {
        self.files.get(&citizen).copied()
    }

    /// Every file, sorted by citizen id (`getPatients`, `:181-183` — Java's
    /// `HashMap` guarantees no order; the `BTreeMap` does).
    pub fn patients(&self) -> Vec<(u32, PatientState)> {
        self.files
            .iter()
            .map(|(citizen, state)| (*citizen, *state))
            .collect()
    }

    /// Execute one of the healer's file effects
    /// (`src/ai_work_12/mod.rs:417-432`): create the file
    /// (`EntityAIWorkHealer.java:115`), drop it (`:123`), or set its state
    /// (`Patient.java:79-82`). Answers the underlying operation's result —
    /// a file created, dropped or set — so creating an existing file,
    /// dropping/setting an unknown one all answer `false`. Any other
    /// variant is refused: `false`, and the book is left untouched. This
    /// is a three-variant gate, not a general executor.
    pub fn apply(&mut self, effect: &Effect) -> bool {
        match effect {
            Effect::CreatePatientFile { citizen } => self.check_or_create(*citizen),
            Effect::DropPatientFile { citizen } => self.remove(*citizen),
            Effect::SetPatientState { patient, state } => self.set_state(*patient, *state),
            _ => false,
        }
    }

    /// The book as Java writes it (`serializeNBT`, `:130-140`): `patients`,
    /// a list of `{id, status}` records (`Patient.write`,
    /// `Patient.java:86-91`), both ints, `status` the state ordinal. An
    /// empty book writes **no key at all** (`:130`), unlike
    /// [`BedBook::to_compound`].
    pub fn to_compound(&self) -> Compound {
        if self.files.is_empty() {
            return Compound::new();
        }
        let records = self
            .files
            .iter()
            .map(|(citizen, state)| {
                Tag::compound([
                    (TAG_ID, Tag::Int(*citizen as i32)),
                    (TAG_STATUS, Tag::Int(state_ordinal(*state))),
                ])
            })
            .collect();
        Compound::from([(TAG_PATIENTS.into(), Tag::List(records))])
    }

    /// Read a book back (`deserializeNBT`, `:101-109`).
    ///
    /// An absent `patients` key is an empty book — Java's `getList` answers
    /// an empty list (`:103`) — and a citizen already read is not
    /// overwritten by a later record (`:106`). A missing `id` or `status`
    /// reads 0, as `getInt` does (`Patient.java:43-45`); a record whose id
    /// is negative or whose status is outside `0..3` is skipped — the
    /// port's own guard, where Java would index `PatientState.values()`
    /// unchecked (`Patient.java:45`) and a negative citizen id cannot be
    /// held by a `u32` key.
    pub fn from_compound(data: &Compound) -> PatientBook {
        let mut book = PatientBook::new();
        let Some(Tag::List(records)) = data.get(&TAG_PATIENTS.into()) else {
            return book;
        };
        for record in records {
            let Tag::Compound(record) = record else {
                continue;
            };
            let Some(citizen) = int_in(record, TAG_ID).unwrap_or(0).try_into().ok() else {
                continue;
            };
            let Some(state) = state_from_ordinal(int_in(record, TAG_STATUS).unwrap_or(0)) else {
                continue;
            };
            if book.files.contains_key(&citizen) {
                continue;
            }
            book.files.insert(citizen, state);
        }
        book
    }
}

/// The ordinal Java writes for `state` (`PatientState.ordinal()`,
/// `Patient.java:16-21`, used at `Patient.java:90`): `NEW` 0, `REQUESTED` 1,
/// `TREATED` 2 — the declaration order of [`PatientState`].
fn state_ordinal(state: PatientState) -> i32 {
    match state {
        PatientState::New => 0,
        PatientState::Requested => 1,
        PatientState::Treated => 2,
    }
}

/// The state an ordinal names (`PatientState.values()[...]`,
/// `Patient.java:45`), or `None` outside `0..3`.
fn state_from_ordinal(ordinal: i32) -> Option<PatientState> {
    match ordinal {
        0 => Some(PatientState::New),
        1 => Some(PatientState::Requested),
        2 => Some(PatientState::Treated),
        _ => None,
    }
}

/// The int stored under `key`, in whichever width NBT saved it — the same
/// reading `hut::number` does (`src/hut.rs:365-372`).
fn int_in(data: &Compound, key: &str) -> Option<i32> {
    match data.get(&key.into()) {
        Some(Tag::Int(value)) => Some(*value),
        Some(Tag::Byte(value)) => Some(i32::from(*value)),
        Some(Tag::Short(value)) => Some(i32::from(*value)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: [i32; 3] = [11, 64, 10];
    const FOOT: [i32; 3] = [10, 64, 10];

    #[test]
    fn registering_a_bed_twice_keeps_one_free_bed() {
        // `if (!bedMap.containsKey(...)) put(pos, 0)` (`:158-161`).
        let mut book = BedBook::new();
        assert!(book.register_bed(HEAD));
        assert!(!book.register_bed(HEAD));
        assert_eq!(book.beds(), vec![HEAD]);
        assert_eq!(book.free_beds(), vec![HEAD]);
        assert_eq!(book.patient_of(HEAD), None);
    }

    #[test]
    fn registering_a_known_bed_does_not_evict_its_patient() {
        let mut book = BedBook::new();
        book.register_bed(HEAD);
        book.register_patient(HEAD, 7);
        assert!(!book.register_bed(HEAD));
        assert_eq!(book.patient_of(HEAD), Some(7));
        assert!(book.free_beds().is_empty());
    }

    #[test]
    fn a_second_patient_takes_the_bed_from_the_first_on_that_bed_only() {
        // `bedMap.put(bedPos, citizenId)` (`:246`): the write is per bed.
        let other = [20, 64, 10];
        let mut book = BedBook::new();
        book.register_bed(HEAD);
        book.register_bed(other);
        book.register_patient(HEAD, 1);
        book.register_patient(other, 2);
        book.register_patient(HEAD, 3);
        assert_eq!(book.patient_of(HEAD), Some(3));
        assert_eq!(book.patient_of(other), Some(2));
    }

    #[test]
    fn releasing_a_patient_gives_the_bed_back_to_the_free_beds() {
        // `registerPatient(bedPos, 0)` (`:244-252`).
        let mut book = BedBook::new();
        book.register_bed(HEAD);
        book.register_patient(HEAD, 7);
        assert!(book.free_beds().is_empty());
        book.release_patient(HEAD);
        assert_eq!(book.patient_of(HEAD), None);
        assert_eq!(book.free_beds(), vec![HEAD]);
        assert_eq!(book.beds(), vec![HEAD]);
    }

    #[test]
    fn an_unknown_bed_has_no_patient_and_is_not_free() {
        let book = BedBook::new();
        assert_eq!(book.patient_of(HEAD), None);
        assert!(book.beds().is_empty());
        assert!(book.free_beds().is_empty());
    }

    #[test]
    fn a_foot_and_its_head_count_as_one_bed() {
        // A foot registers at `pos.relative(FACING)` (`:153-156`), so the
        // block on both halves lands on the same key.
        let east = [1, 0, 0];
        let mut book = BedBook::new();
        assert!(book.register_bed(BedBook::head_of(FOOT, east)));
        assert!(!book.register_bed(HEAD));
        assert_eq!(book.beds(), vec![HEAD]);
    }

    #[test]
    fn head_of_steps_to_the_facing_on_the_four_sides_and_never_moves_y() {
        // `BedBlock.FACING` is horizontal (`:155`).
        assert_eq!(BedBook::head_of(FOOT, [0, 0, -1]), [10, 64, 9]);
        assert_eq!(BedBook::head_of(FOOT, [0, 0, 1]), [10, 64, 11]);
        assert_eq!(BedBook::head_of(FOOT, [1, 0, 0]), [11, 64, 10]);
        assert_eq!(BedBook::head_of(FOOT, [-1, 0, 0]), [9, 64, 10]);
    }

    #[test]
    fn beds_and_free_beds_come_out_sorted() {
        let mut book = BedBook::new();
        book.register_bed([20, 64, 10]);
        book.register_bed(HEAD);
        book.register_bed([5, 64, 10]);
        book.register_patient(HEAD, 7);
        assert_eq!(book.beds(), vec![[5, 64, 10], HEAD, [20, 64, 10]]);
        assert_eq!(book.free_beds(), vec![[5, 64, 10], [20, 64, 10]]);
    }

    #[test]
    fn hospital_facts_carry_every_bed_and_a_taken_bed_leaves_the_free_ones() {
        // `getBedList` (`BuildingHospital.java:171-174`) for `beds`, and the
        // occupancy half of `findEmptyBed`'s free test
        // (`EntityAISickTask.java:194-197`) for `beds_free`, same order.
        let other = [20, 64, 10];
        let mut book = BedBook::new();
        book.register_bed(other);
        book.register_bed(HEAD);
        book.register_patient(HEAD, 7);

        let mut facts = HospitalFacts {
            pos: Some(Pos::new(0, 64, 0)),
            cure_present: vec![true],
            ..HospitalFacts::default()
        };
        book.fill_hospital_facts(&mut facts);
        assert_eq!(
            facts.beds,
            vec![Pos::new(HEAD[0], HEAD[1], HEAD[2]), Pos::new(20, 64, 10)]
        );
        assert_eq!(facts.beds_free, vec![false, true]);
        // Only the two bed fields are written.
        assert_eq!(facts.pos, Some(Pos::new(0, 64, 0)));
        assert_eq!(facts.cure_present, vec![true]);

        // `registerPatient(bed, 0)` (`:244-252`): the bed is free again.
        book.release_patient(HEAD);
        book.fill_hospital_facts(&mut facts);
        assert_eq!(facts.beds_free, vec![true, true]);
    }

    #[test]
    fn the_book_round_trips_through_nbt_with_a_free_bed_at_zero() {
        let mut book = BedBook::new();
        book.register_bed(HEAD);
        book.register_bed([20, 64, 10]);
        book.register_patient(HEAD, 7);

        let data = book.to_compound();
        // The Java keys, exactly: `beds` (`NbtTagConstants.java:408`), each
        // record `{pos, id}` (`:51`, `:8`), `pos` the `{x, y, z}` compound.
        let Some(Tag::List(records)) = data.get(&TAG_BEDS.into()) else {
            panic!("beds is not a list");
        };
        assert_eq!(records.len(), 2);
        let mut seen = Vec::new();
        for record in records {
            let Tag::Compound(record) = record else {
                panic!("a bed record is not a compound");
            };
            let bed = crate::hut::position_in(record, TAG_POS).expect("a readable pos");
            let id = int_in(record, TAG_ID).expect("a readable id");
            seen.push((bed, id));
            assert_eq!(record.get(&TAG_POS.into()), Some(&crate::hut::position(bed)));
        }
        seen.sort();
        assert_eq!(seen, vec![(HEAD, 7), ([20, 64, 10], 0)]);

        assert_eq!(BedBook::from_compound(&data), book);
    }

    #[test]
    fn an_empty_book_writes_an_empty_list_and_reads_back_empty() {
        let book = BedBook::new();
        let data = book.to_compound();
        assert_eq!(data.get(&TAG_BEDS.into()), Some(&Tag::List(Vec::new())));
        assert_eq!(BedBook::from_compound(&data), book);
        // A save with no `beds` key at all (Java writes none for an empty
        // map, `:117-128`) reads as the same empty book (`:90`).
        assert_eq!(BedBook::from_compound(&Compound::new()), book);
    }

    #[test]
    fn a_bed_read_twice_keeps_the_first_patient() {
        // `if (!bedMap.containsKey(bedPos))` on read (`:95-97`).
        let record = |id| {
            Tag::compound([
                (TAG_POS, crate::hut::position(HEAD)),
                (TAG_ID, Tag::Int(id)),
            ])
        };
        let data = Compound::from([(
            TAG_BEDS.into(),
            Tag::List(vec![record(5), record(9)]),
        )]);
        let book = BedBook::from_compound(&data);
        assert_eq!(book.beds(), vec![HEAD]);
        assert_eq!(book.patient_of(HEAD), Some(5));
    }

    #[test]
    fn creating_a_patient_file_twice_keeps_one_file_and_its_state() {
        // `if (!patients.containsKey(citizenId)) put(...)` (`:230-234`): a
        // second check never resets the file already there.
        let mut book = PatientBook::new();
        assert!(book.check_or_create(11));
        assert_eq!(book.patients(), vec![(11, PatientState::New)]);
        assert!(book.set_state(11, PatientState::Requested));
        assert!(!book.check_or_create(11));
        assert_eq!(book.patients(), vec![(11, PatientState::Requested)]);
        assert_eq!(book.get(11), Some(PatientState::Requested));
        assert_eq!(book.get(12), None);
    }

    #[test]
    fn removing_a_patient_file_drops_it_and_only_it() {
        // `patients.remove(patient.getId())` (`:191-193`).
        let mut book = PatientBook::new();
        book.check_or_create(11);
        book.check_or_create(4);
        assert!(book.remove(11));
        assert_eq!(book.get(11), None);
        assert_eq!(book.patients(), vec![(4, PatientState::New)]);
        assert!(!book.remove(11));
        assert_eq!(book.patients(), vec![(4, PatientState::New)]);
    }

    #[test]
    fn setting_state_changes_a_known_file_and_refuses_an_unknown_citizen() {
        // `Patient.setState` (`Patient.java:79-82`) on a file that exists;
        // an unknown citizen has no file to set and nothing changes.
        let mut book = PatientBook::new();
        book.check_or_create(11);
        assert!(book.set_state(11, PatientState::Treated));
        assert_eq!(book.get(11), Some(PatientState::Treated));
        let before = book.clone();
        assert!(!book.set_state(99, PatientState::Requested));
        assert_eq!(book, before);
    }

    #[test]
    fn the_patient_book_round_trips_through_nbt_and_an_empty_one_writes_no_key() {
        let mut book = PatientBook::new();
        book.check_or_create(11);
        book.check_or_create(4);
        book.check_or_create(7);
        book.set_state(11, PatientState::Treated);
        book.set_state(7, PatientState::Requested);
        // Sorted by citizen, where `getPatients` (`:181-183`) follows the
        // `HashMap`'s own order.
        assert_eq!(
            book.patients(),
            vec![
                (4, PatientState::New),
                (7, PatientState::Requested),
                (11, PatientState::Treated),
            ]
        );

        let data = book.to_compound();
        // The Java keys, exactly: `patients` (`NbtTagConstants.java:413`),
        // each record `{id, status}` (`Patient.write`, `Patient.java:86-91`).
        let Some(Tag::List(records)) = data.get(&TAG_PATIENTS.into()) else {
            panic!("patients is not a list");
        };
        assert_eq!(records.len(), 3);
        let mut seen = Vec::new();
        for record in records {
            let Tag::Compound(record) = record else {
                panic!("a patient record is not a compound");
            };
            let id = int_in(record, TAG_ID).expect("a readable id");
            let status = int_in(record, TAG_STATUS).expect("a readable status");
            seen.push((id, status));
        }
        seen.sort();
        assert_eq!(seen, vec![(4, 0), (7, 1), (11, 2)]);

        assert_eq!(PatientBook::from_compound(&data), book);

        // `if (!patients.isEmpty())` (`:130`): an empty book writes no key,
        // and a save with no `patients` key reads back empty either way.
        let empty = PatientBook::new();
        let data = empty.to_compound();
        assert_eq!(data.get(&TAG_PATIENTS.into()), None);
        assert_eq!(PatientBook::from_compound(&data), empty);
        assert_eq!(PatientBook::from_compound(&Compound::new()), empty);
    }

    #[test]
    fn a_patient_read_twice_keeps_the_first_state() {
        // `if (!patients.containsKey(patientId))` on read (`:104-108`).
        let record = |status| {
            Tag::compound([
                (TAG_ID, Tag::Int(11)),
                (TAG_STATUS, Tag::Int(status)),
            ])
        };
        let data = Compound::from([(
            TAG_PATIENTS.into(),
            Tag::List(vec![record(1), record(2)]),
        )]);
        let book = PatientBook::from_compound(&data);
        assert_eq!(book.patients(), vec![(11, PatientState::Requested)]);
    }

    #[test]
    fn apply_executes_the_three_file_effects_and_refuses_anything_else() {
        // The healer's file effects (`src/ai_work_12/mod.rs:417-432`).
        let mut book = PatientBook::new();
        let create = Effect::CreatePatientFile { citizen: 11 };
        assert!(book.apply(&create));
        assert_eq!(book.patients(), vec![(11, PatientState::New)]);
        // Creating again changes nothing and answers `false`, like
        // `check_or_create` on a known citizen.
        assert!(!book.apply(&create));
        assert_eq!(book.patients(), vec![(11, PatientState::New)]);

        let set = Effect::SetPatientState {
            patient: 11,
            state: PatientState::Treated,
        };
        assert!(book.apply(&set));
        assert_eq!(book.get(11), Some(PatientState::Treated));
        let unknown = Effect::SetPatientState {
            patient: 99,
            state: PatientState::New,
        };
        assert!(!book.apply(&unknown));

        let drop = Effect::DropPatientFile { citizen: 11 };
        assert!(book.apply(&drop));
        assert!(book.patients().is_empty());
        assert!(!book.apply(&drop));

        // Any other variant is refused, book untouched.
        book.check_or_create(4);
        let before = book.clone();
        assert!(!book.apply(&Effect::Say { key: "healer.test" }));
        assert_eq!(book, before);
    }
}
