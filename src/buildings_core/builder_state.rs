//! What a hut under construction remembers: how far the builder got, which
//! blocks of fluid it still has to drain, and which work order it is working.
//!
//! Java reference: `core/colony/buildings/AbstractBuildingStructureBuilder.java`,
//! 572 lines — the class shared by the builder's hut and the three quarries. It is
//! **not** a building of its own: it is the state the structure AI reads between
//! two ticks, and `crate::ai_build` is what drives it.
//!
//! | Question | Java | Here |
//! | --- | --- | --- |
//! | where the builder stopped | `progressPos`, `progressStage` (`:56-61`) | [`Progress`] |
//! | when that is worth saving | `COUNT_TO_STORE_POS = 50` (`:51`, `:374-387`) | [`Progress::set`] |
//! | what fluid must be drained | `fluidsToRemove` (`:71`) | [`Fluids`] |
//! | which order it works | `workOrderId` (`:76`) | [`WorkOrderRef`] |
//! | what cancelling an order undoes | `onWorkOrderCancellation` (`:466-488`) | [`Builder::on_cancellation`] |
//!
//! **The stage number is a save format, not a reading order.** Java saves
//! `progressStage.ordinal()` (`:249`) and reads `BuildingProgressStage.values()[…]`
//! (`:217`) against the **declaration** order of
//! `core/entity/ai/workers/util/BuildingProgressStage.java:6-17`, where `WEAK_SOLID`
//! is the **tenth** value. `crate::ai::facts::Stage` lists the ten stages in the
//! order a placer walks them, which puts `WeakSolid` third — a save written with
//! that ordinal reads back as `BUILD_SOLID`. [`ProgressStage`] is therefore the
//! declaration order, and a test holds `WeakSolid == 9`.
//!
//! **A missing stage is 0, not an error.** Java reads the ordinal without checking
//! the key exists (`:217`): `getInt` answers 0, so a save holding a position and no
//! stage is a `CLEAR` in progress. An ordinal past the end throws
//! `ArrayIndexOutOfBoundsException` out of `deserializeNBT`, which `Colony.loadColony`
//! catches by dropping the whole colony; the port names
//! [`Refusal::UnknownProgressStage`] instead.
//!
//! **The 50-call rule is a write-saving trick, and it is the rule.** Writing the
//! building's tag on every block would save the colony sixty times a second. So
//! `setProgressPos` marks the building dirty only when the counter passes 50, when
//! the position is cleared, or when the stage changes (`:377-385`) — fifty-one
//! identical calls in a row produce no write at all.

use std::collections::BTreeMap;

use mod_api::{Compound, Tag};

use crate::colony::WorkOrder;

use super::nbt::*;
use super::Refusal;

/// How many identical progress updates pass before the hut forces a save
/// (`AbstractBuildingStructureBuilder.java:51`).
pub const COUNT_TO_STORE_POS: i32 = 50;

/// `TAG_PROGRESS_POS` (`api/util/constant/NbtTagConstants.java:673`), written at
/// `:248` through `BlockPosUtil.write` — lower case.
pub const KEY_PROGRESS_POS: &str = "newProgressPos";
/// `TAG_PROGRESS_STAGE` (`:678`).
pub const KEY_PROGRESS_STAGE: &str = "newProgressStage";
/// `TAG_FLUIDS_REMOVE` (`:683`).
pub const KEY_FLUIDS_REMOVE: &str = "fluidsToRemove";
/// The positions inside one fluid record (`:694`).
pub const KEY_FLUIDS_POSITIONS: &str = "positions";
/// The height of one fluid record (`:699`).
pub const KEY_FLUIDS_Y: &str = "yLevel";
/// `TAG_WORK_ORDER` (`core/colony/jobs/AbstractJobStructure.java:32`), read back
/// into the hut at `:49-51`.
pub const KEY_WORK_ORDER: &str = "workorder";

/// The ten stages of `BuildingProgressStage`, **in declaration order**, because
/// that order is what a save stores (`AbstractBuildingStructureBuilder.java:249`).
///
/// Source: `core/entity/ai/workers/util/BuildingProgressStage.java:6-17`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: the ten stages Java declares
pub enum ProgressStage {
    /// 0 — `CLEAR`.
    Clear,
    /// 1 — `BUILD_FRAME`.
    BuildFrame,
    /// 2 — `BUILD_SOLID`.
    BuildSolid,
    /// 3 — `CLEAR_WATER`.
    ClearWater,
    /// 4 — `CLEAR_NON_SOLIDS`.
    ClearNonSolids,
    /// 5 — `DECORATE`.
    Decorate,
    /// 6 — `SPAWN`.
    Spawn,
    /// 7 — `REMOVE`.
    Remove,
    /// 8 — `REMOVE_WATER`.
    RemoveWater,
    /// 9 — `WEAK_SOLID`, **last in the file and not third**, which is the trap.
    WeakSolid,
}

impl ProgressStage {
    /// Every stage, in saved order.
    pub const ALL: [ProgressStage; 10] = [
        ProgressStage::Clear,
        ProgressStage::BuildFrame,
        ProgressStage::BuildSolid,
        ProgressStage::ClearWater,
        ProgressStage::ClearNonSolids,
        ProgressStage::Decorate,
        ProgressStage::Spawn,
        ProgressStage::Remove,
        ProgressStage::RemoveWater,
        ProgressStage::WeakSolid,
    ];

    /// The number a save holds: `ordinal()` (`:249`), a **field position**, not a
    /// name — which is why reordering the enum would corrupt every save.
    pub fn ordinal(self) -> i32 {
        match self {
            ProgressStage::Clear => 0,
            ProgressStage::BuildFrame => 1,
            ProgressStage::BuildSolid => 2,
            ProgressStage::ClearWater => 3,
            ProgressStage::ClearNonSolids => 4,
            ProgressStage::Decorate => 5,
            ProgressStage::Spawn => 6,
            ProgressStage::Remove => 7,
            ProgressStage::RemoveWater => 8,
            ProgressStage::WeakSolid => 9,
        }
    }

    /// `BuildingProgressStage.values()[ordinal]`, with [`None`] where Java throws.
    pub fn from_ordinal(ordinal: i32) -> Option<ProgressStage> {
        ProgressStage::ALL.get(usize::try_from(ordinal).ok()?).copied()
    }

    /// Java's identifier.
    pub fn java_name(self) -> &'static str {
        match self {
            ProgressStage::Clear => "CLEAR",
            ProgressStage::BuildFrame => "BUILD_FRAME",
            ProgressStage::BuildSolid => "BUILD_SOLID",
            ProgressStage::ClearWater => "CLEAR_WATER",
            ProgressStage::ClearNonSolids => "CLEAR_NON_SOLIDS",
            ProgressStage::Decorate => "DECORATE",
            ProgressStage::Spawn => "SPAWN",
            ProgressStage::Remove => "REMOVE",
            ProgressStage::RemoveWater => "REMOVE_WATER",
            ProgressStage::WeakSolid => "WEAK_SOLID",
        }
    }
}

/// Where the builder got to, and how close that is to being worth a save.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Progress {
    pos: Option<[i32; 3]>,
    stage: Option<ProgressStage>,
    counter: i32,
}

impl Progress {
    pub fn new() -> Progress {
        Progress::default()
    }

    /// `getProgress` (`:394-402`): `None` until the builder has placed a block, and
    /// a position always comes with its stage — see [`Progress::set`].
    pub fn get(&self) -> Option<([i32; 3], ProgressStage)> {
        Some((self.pos?, self.stage?))
    }

    /// `setProgressPos` (`:374-387`). Returns **whether the hut must be saved**.
    ///
    /// The three reasons are Java's own, in Java's order: the counter passed
    /// [`COUNT_TO_STORE_POS`], the position is being cleared, or the stage changed.
    /// Nothing else marks the building dirty, so fifty-one identical updates in a
    /// row cost one save.
    ///
    /// **A position without a stage is refused.** Java's signature takes a
    /// `BuildingProgressStage` that a caller may pass as `null`, and its `serializeNBT`
    /// then throws on `progressStage.ordinal()` (`:249`); the port stops it at the
    /// door instead.
    pub fn set(&mut self, pos: Option<[i32; 3]>, stage: Option<ProgressStage>) -> Result<bool, Refusal> {
        if let (Some(at), None) = (pos, stage) {
            return Err(Refusal::ProgressWithoutStage { at });
        }
        let dirty = self.counter > COUNT_TO_STORE_POS || pos.is_none() || stage != self.stage;
        if dirty {
            self.counter = 0;
        } else {
            self.counter += 1;
        }
        self.pos = pos;
        self.stage = stage;
        Ok(dirty)
    }

    /// The update counter, for the test that pins the fifty-one.
    pub fn counter(&self) -> i32 {
        self.counter
    }

    /// `serializeNBT`'s two keys (`:246-250`), written **only when there is a
    /// position**: a hut nobody has built yet carries neither tag.
    pub fn to_compound_into(&self, data: &mut Compound) {
        if let (Some(at), Some(stage)) = (self.pos, self.stage) {
            data.insert(KEY_PROGRESS_POS.into(), position(at));
            data.insert(KEY_PROGRESS_STAGE.into(), Tag::Int(stage.ordinal()));
        }
    }

    /// `deserializeNBT`'s two keys (`:214-218`).
    ///
    /// The stage is read **only when a position is**: a lone `newProgressStage` in a
    /// save is ignored, exactly as Java ignores it. An ordinal past the end of the
    /// enum is the one thing Java cannot survive (`values()[i]` throws and the
    /// colony is dropped), and it is the one thing this returns as an error.
    pub fn from_compound(data: &Compound) -> Result<Progress, Refusal> {
        let Some(at) = position_either(data, KEY_PROGRESS_POS) else {
            return Ok(Progress::new());
        };
        // `getInt` on an absent key is 0, so "position, no stage" is a CLEAR (`:217`).
        let ordinal = int(data, KEY_PROGRESS_STAGE).unwrap_or(0);
        let stage = ProgressStage::from_ordinal(ordinal)
            .ok_or(Refusal::UnknownProgressStage { ordinal })?;
        Ok(Progress {
            pos: Some(at),
            stage: Some(stage),
            counter: 0,
        })
    }
}

/// The fluid blocks the builder still has to drain, grouped by height.
///
/// Java keeps a `LinkedHashMap<Integer, List<BlockPos>>` (`:71`) written by the
/// structure AI and read by the placer. The port keys it by height in a `BTreeMap`:
/// the heights are independent, so a sorted order is as good as an insertion one and
/// makes a save deterministic.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Fluids {
    by_level: BTreeMap<i32, Vec<[i32; 3]>>,
}

impl Fluids {
    pub fn new() -> Fluids {
        Fluids::default()
    }

    /// Adds one block to drain at this height.
    pub fn add(&mut self, y: i32, at: [i32; 3]) {
        self.by_level.entry(y).or_default().push(at);
    }

    pub fn positions(&self, y: i32) -> &[[i32; 3]] {
        self.by_level.get(&y).map(Vec::as_slice).unwrap_or(&[])
    }

    /// `getFluidsToRemove` (`:417-420`).
    pub fn levels(&self) -> impl Iterator<Item = (&i32, &Vec<[i32; 3]>)> {
        self.by_level.iter()
    }

    pub fn is_empty(&self) -> bool {
        self.by_level.is_empty()
    }

    pub fn clear(&mut self) {
        self.by_level.clear();
    }

    /// `serializeNBT` (`:252-261`): a list of `{yLevel, positions}`, written **even
    /// when empty**, which is what every hut that never met water saves.
    pub fn to_tag(&self) -> Tag {
        let mut records = Vec::new();
        for (y, positions) in &self.by_level {
            records.push(Tag::Compound(Compound::from([
                (KEY_FLUIDS_Y.into(), Tag::Int(*y)),
                (KEY_FLUIDS_POSITIONS.into(), position_list(positions)),
            ])));
        }
        Tag::List(records)
    }

    /// `deserializeNBT` (`:220-234`): the list replaces whatever was there — Java
    /// calls `clear()` before reading — and a record without a height is skipped.
    pub fn from_tag(tag: &Tag) -> Fluids {
        let mut fluids = Fluids::new();
        if let Tag::List(records) = tag {
            for record in records {
                let Tag::Compound(record) = record else {
                    continue;
                };
                let Some(y) = int(record, KEY_FLUIDS_Y) else {
                    continue;
                };
                for at in record
                    .get(&KEY_FLUIDS_POSITIONS.into())
                    .map(positions_of)
                    .unwrap_or_default()
                {
                    fluids.add(y, at);
                }
            }
        }
        fluids
    }
}

/// Which work order this hut is working, as an id.
///
/// Java keeps a bare `int workOrderId` (`:76`) and resolves it through the colony's
/// work manager on every read (`:521-534`) — **and clears it when the resolution
/// fails**, which is why the getter takes `&mut self` here too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct WorkOrderRef {
    id: i32,
}

impl Default for WorkOrderRef {
    fn default() -> Self {
        WorkOrderRef { id: 0 }
    }
}

impl WorkOrderRef {
    /// No order. Java's `0` (`:497-498`).
    pub fn none() -> WorkOrderRef {
        WorkOrderRef::default()
    }

    pub fn id(self) -> i32 {
        self.id
    }

    pub fn is_none(self) -> bool {
        self.id == 0
    }

    /// `getWorkOrder` (`:521-534`) and `hasWorkOrder` (`:505-513`): the order the
    /// id names, **if it exists and is claimed by this hut**. Both failures set the
    /// id back to 0, which is what Java does — a hut whose order was cancelled
    /// under it must not keep pointing at a ghost.
    pub fn order<'a>(&mut self, orders: &'a [WorkOrder], hut: [i32; 3]) -> Option<&'a WorkOrder> {
        if self.id == 0 {
            return None;
        }
        let found = orders.iter().find(|order| order.id == self.id);
        match found {
            Some(order) if order.claimed_by() == Some(hut) => Some(order),
            _ => {
                self.id = 0;
                None
            }
        }
    }

    /// `hasWorkOrder` (`:505-513`).
    pub fn has(&mut self, orders: &[WorkOrder], hut: [i32; 3]) -> bool {
        self.order(orders, hut).is_some()
    }

    /// `setWorkOrder(order)` (`:541-552`). Java stores the id and checks nothing:
    /// the claim test lives in the getter. A caller that binds an order claimed by
    /// another hut has its link dropped at the next read, which is Java's behaviour
    /// and a test below.
    pub fn bind(&mut self, order: &WorkOrder) {
        self.id = order.id;
    }

    /// `setWorkOrder(null)` (`:543-547`), which also resets the needed resources —
    /// that half is [`crate::ai_build`]'s map, and [`Builder::on_cancellation`] says
    /// where in the order it happens.
    pub fn release(&mut self) {
        self.id = 0;
    }
}

/// One thing Java does, in order, when a work order is cancelled (`:466-488`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own set, closed on purpose
pub enum Step {
    /// `cancelAllRequestsOfCitizenOrBuilding(citizen)` (`:476`), once per assigned
    /// citizen.
    CancelCitizenRequests,
    /// `workerAI.resetCurrentStructure()` (`:479`), once per citizen whose job is a
    /// **structure** job (`AbstractJobStructure`).
    ResetStructure,
    /// `setWorkOrder(null)` (`:484`), which also calls `resetNeededResources()`
    /// (`:543-547`).
    ReleaseWorkOrder,
    /// `setProgressPos(null, null)` (`:486`).
    ResetProgress,
    /// `cancelAllRequestsOfCitizenOrBuilding(null)` (`:487`): the building's own.
    CancelAllRequests,
}

/// The structure-builder state of one hut: progress, fluids, work order.
///
/// One record rather than three arguments because `AbstractBuildingStructureBuilder`
/// is one class, and because the three are saved into the same compound.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Builder {
    progress: Progress,
    fluids: Fluids,
    work_order: WorkOrderRef,
}

impl Builder {
    pub fn new() -> Builder {
        Builder::default()
    }

    pub fn progress(&self) -> &Progress {
        &self.progress
    }

    /// `setProgressPos`, with its dirty answer. See [`Progress::set`].
    pub fn set_progress(
        &mut self,
        pos: Option<[i32; 3]>,
        stage: Option<ProgressStage>,
    ) -> Result<bool, Refusal> {
        self.progress.set(pos, stage)
    }

    pub fn fluids(&self) -> &Fluids {
        &self.fluids
    }

    pub fn fluids_mut(&mut self) -> &mut Fluids {
        &mut self.fluids
    }

    pub fn work_order(&self) -> WorkOrderRef {
        self.work_order
    }

    /// `getWorkOrder` (`:521-534`), stale link included.
    pub fn order<'a>(&mut self, orders: &'a [WorkOrder], hut: [i32; 3]) -> Option<&'a WorkOrder> {
        self.work_order.order(orders, hut)
    }

    /// `hasWorkOrder` (`:505-513`).
    pub fn has_order(&mut self, orders: &[WorkOrder], hut: [i32; 3]) -> bool {
        self.work_order.has(orders, hut)
    }

    /// `setWorkOrder(order)` (`:541-552`).
    pub fn bind(&mut self, order: &WorkOrder) {
        self.work_order.bind(order);
    }

    /// `setWorkOrder(null)` (`:543-547`), and nothing else.
    pub fn release(&mut self) {
        self.work_order.release();
    }

    /// `complete(citizen)` (`:557-561`): the order is marked done **and then** the
    /// link is cleared. `onCompleted` is the work manager's business
    /// (`WorkOrder::complete`), and its refusal means the hut believed a claim the
    /// order does not have.
    pub fn complete(&mut self, orders: &mut [WorkOrder], hut: [i32; 3]) -> Result<(), Refusal> {
        let id = self.work_order.id;
        if id == 0 {
            return Err(Refusal::NoWorkOrder { id });
        }
        let Some(order) = orders.iter_mut().find(|order| order.id == id) else {
            self.work_order.release();
            return Err(Refusal::NoWorkOrder { id });
        };
        if order.claimed_by() != Some(hut) {
            let claimed_by = order.claimed_by();
            self.work_order.release();
            return Err(Refusal::OrderNotMine { id, claimed_by });
        }
        order
            .complete()
            .map_err(|_| Refusal::OrderNotMine { id, claimed_by: order.claimed_by() })?;
        self.work_order.release();
        Ok(())
    }

    /// `onWorkOrderCancellation` (`:466-488`), as the ordered list of what a caller
    /// must do.
    ///
    /// An order that is not this hut's produces **nothing at all**: Java returns on
    /// the id test before touching a citizen (`:468-471`), and a hut that cleared its
    /// progress because somebody else's order was cancelled would lose a build.
    ///
    /// `assigned` is the count of assigned citizens (their requests are cancelled);
    /// `structure_jobs` is how many of them hold a structure job (their AI is reset).
    /// Java walks one list and tests each citizen's job.
    pub fn on_cancellation(
        &mut self,
        cancelled: &WorkOrder,
        assigned: usize,
        structure_jobs: usize,
    ) -> Vec<Step> {
        if self.work_order.id == 0 || self.work_order.id != cancelled.id {
            return Vec::new();
        }
        let mut steps = Vec::with_capacity(assigned + structure_jobs + 3);
        for _ in 0..assigned {
            steps.push(Step::CancelCitizenRequests);
        }
        for _ in 0..structure_jobs {
            steps.push(Step::ResetStructure);
        }
        steps.push(Step::ReleaseWorkOrder);
        steps.push(Step::ResetProgress);
        steps.push(Step::CancelAllRequests);
        // The two writes Java makes after the loop: the link and the progress.
        self.work_order.release();
        self.progress = Progress::new();
        steps
    }

    /// The three groups of keys `serializeNBT` writes (`:242-269`): progress only
    /// when there is one, fluids always, the work order only when it is not 0.
    pub fn to_compound(&self) -> Compound {
        let mut data = Compound::new();
        self.progress.to_compound_into(&mut data);
        data.insert(KEY_FLUIDS_REMOVE.into(), self.fluids.to_tag());
        if self.work_order.id != 0 {
            data.insert(KEY_WORK_ORDER.into(), Tag::Int(self.work_order.id));
        }
        data
    }

    /// The inverse. Only a bad stage ordinal can fail; everything else is skipped,
    /// as the rest of the port skips a record it cannot read.
    pub fn from_compound(data: &Compound) -> Result<Builder, Refusal> {
        let progress = Progress::from_compound(data)?;
        let fluids = data
            .get(&KEY_FLUIDS_REMOVE.into())
            .map(Fluids::from_tag)
            .unwrap_or_default();
        let work_order = WorkOrderRef {
            id: int(data, KEY_WORK_ORDER).unwrap_or(0),
        };
        Ok(Builder {
            progress,
            fluids,
            work_order,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::{WorkOrder, WorkType};

    const HUT: [i32; 3] = [10, 70, -3];

    fn claimed(id: i32, hut: [i32; 3]) -> WorkOrder {
        let mut order = WorkOrder::new(id, "minecolonies:builder", hut, WorkType::Build, 2);
        order.claim(hut).expect("a fresh order");
        order
    }

    #[test]
    fn the_saved_ordinal_is_the_declaration_order_not_the_walking_order() {
        // BuildingProgressStage.java:6-17 puts WEAK_SOLID tenth; `ai::facts::Stage`
        // lists it third because that is the order a placer walks. A save uses the
        // first, and this is the test that keeps the two apart.
        assert_eq!(ProgressStage::WeakSolid.ordinal(), 9);
        assert_eq!(ProgressStage::BuildSolid.ordinal(), 2);
        assert_eq!(ProgressStage::Clear.ordinal(), 0);
        assert_eq!(ProgressStage::ALL.len(), 10);
        for (index, stage) in ProgressStage::ALL.iter().enumerate() {
            assert_eq!(stage.ordinal(), index as i32, "{stage:?}");
            assert_eq!(ProgressStage::from_ordinal(index as i32), Some(*stage));
        }
        assert_eq!(ProgressStage::from_ordinal(10), None);
        assert_eq!(ProgressStage::from_ordinal(-1), None);
        assert_eq!(ProgressStage::java_name(ProgressStage::WeakSolid), "WEAK_SOLID");
    }

    #[test]
    fn fifty_one_identical_updates_cost_one_write_and_the_fifty_second_another() {
        let mut progress = Progress::new();
        let pos = [11, 70, -3];
        let stage = ProgressStage::BuildSolid;
        // The first call: the stage changes from nothing, so it is dirty.
        assert_eq!(progress.set(Some(pos), Some(stage)), Ok(true));
        assert_eq!(progress.counter(), 0);
        // The next **fifty-one** calls are identical, so the counter climbs 1..=51
        // and none of them writes: the test is `progressCounter > COUNT_TO_STORE_POS`
        // (`:377`), so the fifty-first still finds 50 at the door.
        for expected in 1..=COUNT_TO_STORE_POS + 1 {
            assert_eq!(progress.set(Some(pos), Some(stage)), Ok(false), "call {expected}");
            assert_eq!(progress.counter(), expected);
        }
        // The fifty-second identical call finds 51 and forces the save (`:377-380`).
        assert_eq!(progress.set(Some(pos), Some(stage)), Ok(true));
        assert_eq!(progress.counter(), 0);
    }

    #[test]
    fn clearing_the_position_or_changing_the_stage_is_always_a_write() {
        let mut progress = Progress::new();
        progress.set(Some([1, 70, 1]), Some(ProgressStage::Decorate)).expect("a position");
        progress.set(Some([1, 70, 2]), Some(ProgressStage::Decorate)).expect("same stage");
        assert_eq!(
            progress.set(Some([1, 70, 2]), Some(ProgressStage::Spawn)),
            Ok(true),
            "a new stage is worth a save"
        );
        assert_eq!(
            progress.set(None, None),
            Ok(true),
            "clearing the position is worth a save (`blockPos == null`)"
        );
        assert_eq!(progress.get(), None);
    }

    #[test]
    fn a_position_without_a_stage_is_refused_instead_of_throwing_at_save_time() {
        let mut progress = Progress::new();
        assert_eq!(
            progress.set(Some([1, 2, 3]), None),
            Err(Refusal::ProgressWithoutStage { at: [1, 2, 3] })
        );
        assert_eq!(progress.get(), None, "a refusal writes nothing");
    }

    #[test]
    fn the_progress_saves_only_with_a_position_and_a_lone_stage_is_ignored() {
        let mut progress = Progress::new();
        let mut data = Compound::new();
        progress.to_compound_into(&mut data);
        assert!(data.is_empty(), "nothing to save before the first block");

        progress
            .set(Some([11, 70, -3]), Some(ProgressStage::ClearWater))
            .expect("a position");
        progress.to_compound_into(&mut data);
        assert_eq!(int(&data, KEY_PROGRESS_STAGE), Some(3));
        assert_eq!(
            position_of(data.get(&KEY_PROGRESS_POS.into()).expect("written")),
            Some([11, 70, -3])
        );
        assert_eq!(Progress::from_compound(&data).map(|read| read.get()), Ok(Some(([11, 70, -3], ProgressStage::ClearWater))));

        // A stage with no position is not a progress: Java reads it only after the
        // position (`:214-218`).
        let lone = Compound::from([(KEY_PROGRESS_STAGE.into(), Tag::Int(5))]);
        assert_eq!(Progress::from_compound(&lone).map(|read| read.get()), Ok(None));
    }

    #[test]
    fn a_missing_stage_reads_as_clear_and_a_bad_ordinal_is_named() {
        // `getInt` on an absent key is 0 (`:217`), which is CLEAR.
        let data = Compound::from([(KEY_PROGRESS_POS.into(), position([4, 70, 4]))]);
        assert_eq!(
            Progress::from_compound(&data).map(|read| read.get()),
            Ok(Some(([4, 70, 4], ProgressStage::Clear)))
        );
        // Java throws ArrayIndexOutOfBounds here and the colony is dropped.
        let bad = Compound::from([
            (KEY_PROGRESS_POS.into(), position([4, 70, 4])),
            (KEY_PROGRESS_STAGE.into(), Tag::Int(11)),
        ]);
        assert_eq!(
            Progress::from_compound(&bad),
            Err(Refusal::UnknownProgressStage { ordinal: 11 })
        );
    }

    #[test]
    fn a_progress_round_trips_through_a_builder() {
        let mut builder = Builder::new();
        builder
            .set_progress(Some([11, 71, -3]), Some(ProgressStage::Decorate))
            .expect("a position");
        builder.fluids_mut().add(68, [11, 68, -3]);
        builder.fluids_mut().add(68, [12, 68, -3]);
        builder.fluids_mut().add(64, [11, 64, -3]);
        let read = Builder::from_compound(&builder.to_compound()).expect("a readable save");
        assert_eq!(read, builder);
        assert_eq!(read.fluids().positions(68), &[[11, 68, -3], [12, 68, -3]]);
        assert_eq!(read.fluids().positions(64), &[[11, 64, -3]]);
        assert!(read.fluids().positions(70).is_empty());
        assert!(!read.fluids().is_empty());
    }

    #[test]
    fn the_fluid_list_is_written_even_empty_and_replaces_what_was_there() {
        let empty = Fluids::new();
        assert_eq!(empty.to_tag(), Tag::List(Vec::new()), "written unconditionally (:261)");

        let mut fluids = Fluids::new();
        fluids.add(70, [1, 70, 1]);
        // A record with no height, and one with no positions list, are skipped.
        let mixed = Tag::List(vec![
            Tag::Compound(Compound::from([
                (KEY_FLUIDS_Y.into(), Tag::Int(70)),
                (KEY_FLUIDS_POSITIONS.into(), position_list(&[[1, 70, 1], [2, 70, 1]])),
            ])),
            Tag::Compound(Compound::from([(KEY_FLUIDS_POSITIONS.into(), position_list(&[[9, 70, 9]]))])),
            Tag::String("nope".into()),
        ]);
        let read = Fluids::from_tag(&mixed);
        assert_eq!(read.positions(70), &[[1, 70, 1], [2, 70, 1]]);
        assert_eq!(read.levels().count(), 1, "the height-less record is dropped");
        assert_eq!(read, Fluids::from_tag(&mixed), "reading is stable");
        assert_ne!(read, fluids, "the list replaces, it does not merge (:222)");
    }

    #[test]
    fn a_work_order_link_is_only_as_good_as_its_claim() {
        let order = claimed(7, HUT);
        let orders = vec![order.clone()];
        let mut link = WorkOrderRef::none();
        assert_eq!(link.id(), 0);
        assert!(link.is_none());
        link.bind(&order);
        assert_eq!(link.id(), 7);
        assert!(link.has(&orders, HUT));
        assert_eq!(link.order(&orders, HUT).map(|order| order.id), Some(7));

        // Another hut's claim: the link is dropped and the id goes back to zero
        // (`:528-533`), which is Java's silent reset.
        let mut stranger = WorkOrderRef::none();
        stranger.bind(&order);
        assert!(!stranger.has(&orders, [99, 70, 99]));
        assert_eq!(stranger.id(), 0);

        // An id no order answers: the same reset (`:523-527`).
        let mut ghost = WorkOrderRef::none();
        ghost.bind(&WorkOrder::new(404, "minecolonies:builder", HUT, WorkType::Build, 1));
        assert!(ghost.order(&orders, HUT).is_none());
        assert_eq!(ghost.id(), 0);
        // And 0 never even looks at the list.
        assert!(WorkOrderRef::none().order(&orders, HUT).is_none());
    }

    #[test]
    fn a_bound_order_round_trips_and_zero_is_not_written() {
        let builder = Builder::new();
        let data = builder.to_compound();
        assert!(
            data.get(&KEY_WORK_ORDER.into()).is_none(),
            "an id of 0 is not saved (:263)"
        );

        let mut builder = Builder::new();
        builder.bind(&claimed(12, HUT));
        assert_eq!(int(&builder.to_compound(), KEY_WORK_ORDER), Some(12));
        let read = Builder::from_compound(&builder.to_compound()).expect("a readable save");
        assert_eq!(read.work_order().id(), 12);
        assert_eq!(read, builder);
        builder.release();
        assert!(builder.work_order().is_none());
    }

    #[test]
    fn completing_an_order_marks_it_done_then_clears_the_link() {
        let mut orders = vec![claimed(3, HUT)];
        let mut builder = Builder::new();
        builder.bind(&orders[0]);
        assert_eq!(builder.complete(&mut orders, HUT), Ok(()));
        assert_eq!(orders[0].claimed_by(), None, "the order is finished");
        assert!(builder.work_order().is_none());

        // Nothing bound: named, not silent.
        assert_eq!(
            builder.complete(&mut orders, HUT),
            Err(Refusal::NoWorkOrder { id: 0 })
        );
        // A link to an order that is gone clears itself.
        let mut orders = vec![claimed(4, HUT)];
        let mut builder = Builder::new();
        builder.bind(&orders[0]);
        orders.clear();
        assert_eq!(
            builder.complete(&mut orders, HUT),
            Err(Refusal::NoWorkOrder { id: 4 })
        );
        assert!(builder.work_order().is_none());
        // An order another hut claimed: refused, and the link cleared.
        let other = [50, 70, 50];
        let mut orders = vec![claimed(5, other)];
        let mut builder = Builder::new();
        builder.bind(&orders[0]);
        assert_eq!(
            builder.complete(&mut orders, HUT),
            Err(Refusal::OrderNotMine { id: 5, claimed_by: Some(other) })
        );
        assert!(builder.work_order().is_none());
        assert_eq!(orders[0].claimed_by(), Some(other), "and the order is untouched");
    }

    #[test]
    fn cancelling_someone_elses_order_undoes_nothing() {
        let mut builder = Builder::new();
        builder
            .set_progress(Some([11, 70, -3]), Some(ProgressStage::BuildFrame))
            .expect("a position");
        builder.bind(&claimed(1, HUT));
        let other = WorkOrder::new(2, "minecolonies:builder", [9, 70, 9], WorkType::Upgrade, 2);
        assert!(
            builder.on_cancellation(&other, 3, 2).is_empty(),
            "Java returns on the id test before touching anybody (:468-471)"
        );
        assert!(builder.progress().get().is_some(), "the build is not lost");
        assert_eq!(builder.work_order().id(), 1);
    }

    #[test]
    fn cancelling_our_order_runs_java_steps_in_java_order() {
        let orders = vec![claimed(9, HUT)];
        let mut builder = Builder::new();
        builder
            .set_progress(Some([11, 70, -3]), Some(ProgressStage::BuildSolid))
            .expect("a position");
        builder.bind(&orders[0]);
        let steps = builder.on_cancellation(&orders[0], 2, 1);
        assert_eq!(
            steps,
            vec![
                Step::CancelCitizenRequests,
                Step::CancelCitizenRequests,
                Step::ResetStructure,
                Step::ReleaseWorkOrder,
                Step::ResetProgress,
                Step::CancelAllRequests,
            ],
            "citizens' requests, structure jobs' AI, the link, the progress, the building's own"
        );
        // The two writes Java makes after the loop (`:484-486`).
        assert!(builder.work_order().is_none());
        assert_eq!(builder.progress().get(), None);
        // The order itself is *not* completed here: it is cancelled by whoever
        // cancelled it, and that is the work manager's call.
        assert_eq!(orders[0].claimed_by(), Some(HUT));
    }

    #[test]
    fn a_builder_round_trips_all_three_groups() {
        let mut builder = Builder::new();
        builder
            .set_progress(Some([11, 71, -3]), Some(ProgressStage::Spawn))
            .expect("a position");
        builder.fluids_mut().add(30, [11, 30, -3]);
        builder.bind(&claimed(21, HUT));
        let data = builder.to_compound();
        assert_eq!(int(&data, KEY_PROGRESS_STAGE), Some(6), "SPAWN is the seventh value");
        assert_eq!(int(&data, KEY_WORK_ORDER), Some(21));
        let read = Builder::from_compound(&data).expect("a readable save");
        assert_eq!(read, builder);
        // And an empty save is an empty builder, not an error.
        assert_eq!(Builder::from_compound(&Compound::new()), Ok(Builder::new()));
    }
}
