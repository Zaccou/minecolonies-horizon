//! The base worker AI: the fourteen targets every job inherits, in the order Java
//! checks them, and the worker's own working memory.
//!
//! Java reference: `core/entity/ai/workers/AbstractEntityAIBasic.java:200-260` (the
//! `super.registerTargets(...)` call of the constructor), `:446-465`
//! (`initSafetyChecks`), `:497-517` (`waitingForSomething`), `:409-416`
//! (`inventoryNeedsDump`), `:1157-1206` (`dumpInventory` + `afterDump`), `:1229-1294`
//! (`dumpOneMoreSlot`), `:267-272` (`checkIfNeedsItem`), `:534-643` (`waitForRequests`
//! → `lookForRequests`), `:282-326` (`getNeededItem` → `getStateAfterPickUp`),
//! `:1877-1894` (`shouldRestart` → `restart`), `:1831-1870` (the pause pair),
//! `:1841-1844` (`isStartingPaused`), `:966-1005` (`checkForToolOrWeapon`),
//! `:1405-1433` (`getMostEfficientTool`), `:682-696` (the two skill curves) and
//! `:1441-1451` (`hasNotDelayed`).
//!
//! ## The table, and why this order
//!
//! Java registers fourteen targets; `TickRateStateMachine.tick` walks the three
//! global passes first, then the current state's list, and stops at the first one
//! that moves the machine. Written out, that is:
//!
//! | # | Pass | Rule | Rate | Java |
//! | ---: | --- | --- | ---: | --- |
//! | 1 | `AI_BLOCKING` | `initSafetyChecks` | 1 | `:204` |
//! | 2 | `INIT` | hold in `INIT` (`this::getState`) | 1 | `:205` |
//! | 3 | `AI_BLOCKING` | `updateVisualState` (returns null) | 20 | `:211` |
//! | 4 | `AI_BLOCKING` | `waitingForSomething` | 5 | `:218` |
//! | 5 | `STATE_BLOCKING` | `inventoryNeedsDump` → `INVENTORY_FULL` | 100 | `:225` |
//! | 6 | `INVENTORY_FULL` | `dumpInventory` | 20 | `:226` |
//! | 7 | `AI_BLOCKING` | `checkIfNeedsItem` → `NEEDS_ITEM` | 20 | `:232` |
//! | 8 | `AI_BLOCKING` | completed requests + `cleanAsync()` → `NEEDS_ITEM` | 200 | `:236` |
//! | 9 | `NEEDS_ITEM` | `waitForRequests` | 40 | `:238` |
//! | 10 | `GATHERING_REQUIRED_MATERIALS` | `getNeededItem` | 20 | `:242` |
//! | 11 | `STATE_BLOCKING` | `shouldRestart` → `restart` | 20 | `:247` |
//! | 12 | `PAUSED` | `!isPaused()` → `IDLE` | 20 | `:251` |
//! | 13 | `PAUSED` | `bePaused` | 10 | `:255` |
//! | 14 | `AI_BLOCKING` | `isStartingPaused` → `INVENTORY_FULL` | 20 | `:259` |
//!
//! **Two of the fourteen cannot fire, and the port keeps them anyway.** Target 8's
//! condition is `hasCitizenCompletedRequests(...) && this.cleanAsync()`, and
//! `cleanAsync` ends with `return false` (`:715`) after accepting the async
//! requests it was called for — so the target never transitions, and what it really
//! does is a side effect. Target 3 always returns `null` (`:472-479`), which Java's
//! `transitionToNext` reads as "keep checking this tick"
//! (`BasicStateMachine.java:199-236`), so it only refreshes the nametag. Both are
//! registered, both are tested, and `RAPPORT.md` §5 names them why they are not
//! "cleaned up".
//!
//! **Where a job plugs in.** A trade's AI calls this table's registration in its
//! constructor (`AbstractEntityAIStructure.java:166-200` runs after
//! `AbstractEntityAIBasic`'s), so the base rules are checked first at equal pass and
//! rate. [`super::composter`] and [`super::builder`] are those two additions.
//!
//! **No world, no clock, no random.** Every read is a field of
//! [`super::facts::WorldFacts`]; the two random draws `dumpOneMoreSlot` makes are
//! facts too ([`super::facts::WorkerFacts::coin`], `:roll`), because a decision that
//! depends on `worker.getRandom()` cannot be replayed and therefore cannot be
//! tested. The only thing this module mutates outside [`Scene`] is *nothing*.

use crate::jobs::job::Job;

use super::facts::{Pos, WorldFacts};
use super::state::{
    Action, Blocking, ENTITY_AI_TICKRATE, Fired, Machine, Transition, WorkerState,
};

mod base;

pub use base::{
    BestTool, DELAY_REQUESTS, ToolCheck, after_dump, base_check_if_needs_item, best_tool_slot,
    can_go_idle, check_for_tool, constructor_check, dump_one_more_slot, effective_skill_level,
    has_not_delayed, inverted_effective_skill_level, register_base, set_delay,
};
use base::{
    concrete_base, craft_base, credit_agri_experience, credit_edu_experience, refresh_work_skills,
    work03_base, work_base,
};
#[cfg(test)]
use base::{
    get_needed_item, inventory_needs_dump, look_for_requests, restart, should_restart,
    wait_for_requests, waiting_for_something,
};

/// `AbstractEntityAIBasic.STANDARD_DELAY` (`:100`): the pause after an action that
/// changed the world.
pub const STANDARD_DELAY: u32 = 5;
/// `AbstractEntityAIBasic.REQUEST_DELAY` (`:105`): `TICKS_20 * 3`.
pub const REQUEST_DELAY: u32 = 60;
/// `AbstractEntityAIBasic.PICKUP_ATTEMPTS` (`:110`): how many ticks a worker walks
/// toward a chest before it gives up on that chest.
pub const PICKUP_ATTEMPTS: u32 = 10;
/// `AbstractEntityAIBasic.WALK_DELAY` (`:151`): the delay a restart waits.
pub const WALK_DELAY: u32 = 20;
/// `AbstractEntityAIBasic.NO_TOOL` (`:95`): "this block needs no tool at all".
pub const NO_TOOL: i32 = -10;
/// `AbstractEntityAIBasic.TOOL_NOT_FOUND` (`:90`): "a tool is needed and none is
/// good enough".
pub const TOOL_NOT_FOUND: i32 = -1;
/// `CitizenConstants.ACTIONS_UNTIL_DUMP` (`:166`): the base number of actions before
/// a worker empties its pockets.
pub const ACTIONS_UNTIL_DUMP: u32 = 32;
/// `CitizenConstants.MIN_OPEN_SLOTS` (`:176`): a worker with fewer free slots starts
/// gambling on what to keep (`:1253-1266`).
pub const MIN_OPEN_SLOTS: u32 = 5;
/// `CitizenConstants.CHANCE_TO_DUMP_50` (`:211`): under this stack size the dump
/// draw is a coin.
pub const CHANCE_TO_DUMP_50: u32 = 16;
/// `CitizenConstants.CHANCE_TO_DUMP` (`:216`): above it, one chance in
/// `count / 8`.
pub const CHANCE_TO_DUMP: u32 = 8;
/// `CitizenConstants.DELAY_RECHECK` (`:156`): how long a worker waits between two
/// request checks, and what a missing tool adds to its delay.
pub const DELAY_RECHECK: u32 = 10;
/// `CitizenConstants.EXCEPTION_TIMEOUT` (`:146`): the first pause after an AI error.
pub const EXCEPTION_TIMEOUT: u32 = 100;
/// `CitizenConstants.DEFAULT_RANGE_FOR_DELAY` (`:161`): how close counts as "at the
/// block" while hitting it.
pub const DEFAULT_RANGE_FOR_DELAY: i32 = 4;
/// `EntityNavigationUtils.BUILDING_REACH_DIST`
/// (`core/entity/pathfinding/navigation/EntityNavigationUtils.java:20`): how close
/// counts as at the hut. `AbstractEntityAIBasic.walkToBuilding`
/// (`AbstractEntityAIBasic.java:757-766`) delegates to
/// `EntityNavigationUtils.walkToBuilding`, which passes this constant (`:123`), and
/// arrival is `dist <= distToDesired` (`:72`) — inclusive, measured to the hut's own
/// block. This is the one distance every `walkToBuilding` check uses.
pub const BUILDING_REACH_DIST: i32 = 4;
/// `EntityNavigationUtils.WOKR_IN_BUILDING_DIST` (`:25`, Java's own spelling): how
/// close counts as arrived at a work position inside the building. `walkToWorkPos`
/// (`AbstractEntityAIBasic.java:800-808`) and `walkToTaggedWorkPos` (`:791`) pass it
/// to `walkToPosInBuilding`; arrival is likewise `dist <= 7` (`:72`). It is not the
/// distance `walkToBuilding` ends on.
pub const WOKR_IN_BUILDING_DIST: i32 = 7;
/// `EquipmentLevelConstants.TOOL_LEVEL_WOOD_OR_GOLD` (`:20`): the floor
/// `checkForToolOrWeapon(toolType)` uses.
pub const TOOL_LEVEL_WOOD_OR_GOLD: u8 = 0;

/// Why the AI has nothing to do, named.
///
/// Java has no such type: a worker that cannot proceed `return getState()` and
/// leaves the reason implicit in the branch it took. A caller here has to show it to
/// a player ("why is my builder idle?"), and a test has to assert on it, so every
/// variant carries the line that decides it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: one variant per `return <same state>` Java can make on this table
pub enum Refusal {
    /// `initSafetyChecks`: no job, no citizen data or no building (`:448-451`).
    NotHired,
    /// The citizen's job and its hut disagree (`:453-457`).
    JobAndHutDisagree,
    /// `getExpectedBuildingClass()` refused the hut (`:191-197`).
    WrongBuilding,
    /// A player paused this worker (`:251`).
    Paused,
    /// A worker is still walking and has not arrived: a paused one toward its
    /// pastime (`:1853-1856`), or one that must reach its hut before its chest can be
    /// searched for a tool (`:1094`, `!walkToBuilding()`).
    Navigating,
    /// The hut has no room left in any chest (`:1167-1188`).
    HutFull,
    /// The walk to the chest or the work position did not arrive
    /// (`:300`, `:1232-1235`).
    NotArrived,
    /// No chest of the hut holds the stack the worker was sent for (`:292-296`).
    NoChestWithItem,
    /// The stack was gone when the worker got there (`:307-311`).
    StackGone,
    /// A tool is needed and none is good enough yet (`:993-1002`).
    ToolMissing,
    /// Nothing in the inventory is worth dumping (`:1244-1247`, `:1293`).
    NothingToDump,
    /// The request the worker was waiting for is no longer on offer (`:548-552`).
    RequestDone,
    /// The composter's `compostables` list is empty (`EntityAIWorkComposter.java:
    /// 148-152`).
    CompostablesNotSet,
    /// The composter has no barrel to fill or harvest (`EntityAIWorkComposter.java:
    /// 243-244`).
    NoBarrel,
    /// The builder has no work order (`EntityAIStructureBuilder.java:96-103`).
    NoWorkOrder,
    /// The builder's work order has no blueprint, or the hut lost it
    /// (`AbstractEntityAIStructureWithWorkOrder.java:113-139`).
    NoBlueprint,
    /// The structure cannot be built: no placer, no blueprint, or no order
    /// (`AbstractEntityAIStructure.java:1055-1062`).
    NoStructure,
    /// The blueprint wants materials the worker does not have and cannot ask for
    /// right now (`AbstractEntityAIStructure.java:507-515`).
    MissingMaterials,
    /// The stage or the iterator says there is nothing left at this position
    /// (`AbstractEntityAIStructure.java:340-344`, `:461-464`).
    StageLost,
    /// This job's own AI is not ported; only the base table runs
    /// (`RAPPORT.md` §3).
    TradeNotPorted,
}

impl Refusal {
    /// The Java line that decides this refusal, for a log line or a test failure.
    pub fn java(self) -> &'static str {
        match self {
            Refusal::NotHired => "AbstractEntityAIBasic.java:448-451",
            Refusal::JobAndHutDisagree => "AbstractEntityAIBasic.java:453-457",
            Refusal::WrongBuilding => "AbstractEntityAIBasic.java:191-197",
            Refusal::Paused => "AbstractEntityAIBasic.java:251-255",
            Refusal::Navigating => "AbstractEntityAIBasic.java:1853-1856",
            Refusal::HutFull => "AbstractEntityAIBasic.java:1167-1188",
            Refusal::NotArrived => "AbstractEntityAIBasic.java:1232-1235",
            Refusal::NoChestWithItem => "AbstractEntityAIBasic.java:292-296",
            Refusal::StackGone => "AbstractEntityAIBasic.java:307-311",
            Refusal::ToolMissing => "AbstractEntityAIBasic.java:993-1002",
            Refusal::NothingToDump => "AbstractEntityAIBasic.java:1244-1247",
            Refusal::RequestDone => "AbstractEntityAIBasic.java:548-552",
            Refusal::CompostablesNotSet => "EntityAIWorkComposter.java:148-152",
            Refusal::NoBarrel => "EntityAIWorkComposter.java:243-244",
            Refusal::NoWorkOrder => "EntityAIStructureBuilder.java:96-103",
            Refusal::NoBlueprint => "AbstractEntityAIStructureWithWorkOrder.java:113-139",
            Refusal::NoStructure => "AbstractEntityAIStructure.java:1055-1062",
            Refusal::MissingMaterials => "AbstractEntityAIStructure.java:507-515",
            Refusal::StageLost => "AbstractEntityAIStructure.java:340-344",
            Refusal::TradeNotPorted => "see RAPPORT.md §3",
        }
    }

    /// A stable key for a message the player will read.
    pub fn key(self) -> &'static str {
        match self {
            Refusal::NotHired => "ai.refusal.not_hired",
            Refusal::JobAndHutDisagree => "ai.refusal.job_and_hut_disagree",
            Refusal::WrongBuilding => "ai.refusal.wrong_building",
            Refusal::Paused => "ai.refusal.paused",
            Refusal::Navigating => "ai.refusal.navigating",
            Refusal::HutFull => "ai.refusal.hut_full",
            Refusal::NotArrived => "ai.refusal.not_arrived",
            Refusal::NoChestWithItem => "ai.refusal.no_chest_with_item",
            Refusal::StackGone => "ai.refusal.stack_gone",
            Refusal::ToolMissing => "ai.refusal.tool_missing",
            Refusal::NothingToDump => "ai.refusal.nothing_to_dump",
            Refusal::RequestDone => "ai.refusal.request_done",
            Refusal::CompostablesNotSet => "ai.refusal.compostables_not_set",
            Refusal::NoBarrel => "ai.refusal.no_barrel",
            Refusal::NoWorkOrder => "ai.refusal.no_work_order",
            Refusal::NoBlueprint => "ai.refusal.no_blueprint",
            Refusal::NoStructure => "ai.refusal.no_structure",
            Refusal::MissingMaterials => "ai.refusal.missing_materials",
            Refusal::StageLost => "ai.refusal.stage_lost",
            Refusal::TradeNotPorted => "ai.refusal.trade_not_ported",
        }
    }
}

/// `api/entity/ai/JobStatus.java:3-17` — the three words the building screen shows:
/// idle, working, or stuck on something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: three statuses in Java
pub enum JobStatus {
    /// `IDLE`: nothing to do, or nothing to do *yet*.
    Idle,
    /// `WORKING`.
    Working,
    /// `STUCK`: work exists but something is missing (`AbstractEntityAIBasic.java:
    /// 971`).
    Stuck,
}

impl JobStatus {
    /// Java's identifier.
    pub fn java_name(self) -> &'static str {
        match self {
            JobStatus::Idle => "IDLE",
            JobStatus::Working => "WORKING",
            JobStatus::Stuck => "STUCK",
        }
    }
}

/// The AI's own working memory — every field a `private`/`protected` field of
/// `AbstractEntityAIBasic` that is **not** a fact about the world.
///
/// Java reference: `:116` (`currentWorkingLocation`), `:121` (`delay`), `:126`
/// (`hasDelayed`), `:136` (`exceptionTimer`), `:141` (`slotAt`), `:146`
/// (`dumpedItems`), `:161` (`walkTo`), `:156` (`needsCurrently`), `:166`
/// (`alreadyKept`), `:171` (`pickUpCounter`), `:181` (`workPosIndex`). The last four
/// fields are the structure AI's and the composter's: `pickUpCount`
/// (`AbstractEntityAIStructure.java:154`), `limitReached` (`:96`), `workFrom`
/// (`:134`), `ticksToComplain` and `currentTarget` (`EntityAIWorkComposter.java:
/// 54`, `:64`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Memory {
    /// `delay`: game ticks left before the next action (`:121`). Counted down by
    /// [`waiting_for_something`], which is target 4.
    pub delay: i32,
    /// `hasDelayed`: the one-shot toggle of `hasNotDelayed` (`:126`, `:1441-1451`).
    pub has_delayed: bool,
    /// `exceptionTimer`: doubles after each AI error (`:136`, `:363`).
    pub exception_timer: u32,
    /// `slotAt`: the inventory slot the dump has reached (`:141`).
    pub slot_at: usize,
    /// `dumpedItems`: how many items this dump cycle moved (`:146`).
    pub dumped_items: i32,
    /// `walkTo`: the position the worker is walking to (`:161`).
    pub walk_to: Option<Pos>,
    /// `needsCurrently`: how many items of the current fetch are still missing
    /// (`:156`); `None` means "no fetch in progress".
    pub need: Option<u32>,
    /// `alreadyKept`: how many stacks this dump cycle decided to keep (`:166`). Java
    /// keeps the list, this port keeps the count it needs.
    pub kept: u32,
    /// `pickUpCounter`: failed walks toward the same chest (`:171`).
    pub pickup_counter: u32,
    /// `workPosIndex`: the tagged work position the worker stands on (`:181`),
    /// `-1` before the first pick.
    pub work_pos_index: i32,
    /// The last refusal this AI recorded, on this tick.
    pub refusal: Option<Refusal>,
    /// `AbstractEntityAIStructure.pickUpCount` (`:154`): which needed resource
    /// `PICK_UP` is fetching.
    pub picked: usize,
    /// `AbstractEntityAIStructure.limitReached` (`:365`): the last step hit the
    /// budget, so the next one skips the walk.
    pub limit_reached: bool,
    /// `AbstractEntityAIStructure.workFrom` (`:130`): where the builder stands to
    /// build.
    pub work_from: Option<Pos>,
    /// `EntityAIWorkComposter.ticksToComplain` (`:64`): the complaint throttle.
    pub ticks_to_complain: i32,
    /// `EntityAIWorkComposter.currentTarget` (`:54`): the barrel being worked.
    pub target: Option<Pos>,
    /// `AbstractEntityAIStructure.blockToMine` (`:144`): the block the builder is
    /// breaking before it can place the next one.
    pub block_to_mine: Option<Pos>,
}

impl Default for Memory {
    /// A fresh AI: no delay, no fetch, no barrel, `exceptionTimer = 1` and
    /// `workPosIndex = -1` as Java initialises them (`:136`, `:181`).
    fn default() -> Memory {
        Memory {
            delay: 0,
            has_delayed: false,
            exception_timer: 1,
            slot_at: 0,
            dumped_items: 0,
            walk_to: None,
            need: None,
            kept: 0,
            pickup_counter: 0,
            work_pos_index: -1,
            refusal: None,
            picked: 0,
            limit_reached: false,
            work_from: None,
            ticks_to_complain: 0,
            target: None,
            block_to_mine: None,
        }
    }
}

/// Whether the AI answers `canGoIdle()` (`:1921-1924`, overridden per trade).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two answers ported, one per override in the tree
pub enum IdleRule {
    /// The base class: a worker with a job never idles (`:1923`).
    Never,
    /// `!building.hasWorkOrder()` (`EntityAIStructureBuilder.java:336-339`): a
    /// builder with nothing to build hands its citizen back to the colony.
    WithoutWorkOrder,
}

impl IdleRule {
    /// Evaluate it against the facts.
    pub fn allows(&self, facts: &WorldFacts) -> bool {
        match self {
            IdleRule::Never => false,
            IdleRule::WithoutWorkOrder => facts
                .builder()
                .map(|builder| builder.work_order.is_none())
                .unwrap_or(false),
        }
    }
}

/// Which `checkIfNeedsItem` a trade runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the base rule and the structure AI's narrowing
pub enum NeedsItemRule {
    /// `AbstractEntityAIBasic.checkIfNeedsItem` (`:267-272`).
    Base,
    /// `AbstractEntityAIStructureWithWorkOrder.checkIfNeedsItem` (`:211-217`),
    /// which narrows the base rule before deferring to it.
    Structure,
}

/// Whether the worker may pick material up right after a dump.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the base answer and the builder's override
pub enum AfterDumpPickup {
    /// The base class (`:726-729`): yes, always.
    Always,
    /// `!checkForWorkOrder()` (`EntityAIStructureBuilder.java:137-141`): only when
    /// there is no order to work on.
    WithoutWorkOrder,
}

impl AfterDumpPickup {
    /// Evaluate it against the facts.
    pub fn allows(&self, facts: &WorldFacts) -> bool {
        match self {
            AfterDumpPickup::Always => true,
            AfterDumpPickup::WithoutWorkOrder => facts
                .builder()
                .map(|builder| builder.work_order.is_none())
                .unwrap_or(true),
        }
    }
}

/// The overridable methods of `AbstractEntityAIBasic`, flattened into data.
///
/// Java gets these by subclassing: `getActionsDoneUntilDumping` (`:425-428`),
/// `wantInventoryDumped` (`:435-438`), `afterDump` (`:1213-1222`),
/// `afterRequestPickUp` (`:736-739`), `getStateAfterPickUp` (`:323-326`),
/// `canGoIdle` (`:1921-1924`) and `isAfterDumpPickupAllowed` (`:726-729`). A Rust
/// `struct` cannot be extended by a subclass, so the differences are fields, and
/// every one of them names the class it comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JobProfile {
    /// `getActionsDoneUntilDumping()`.
    pub actions_until_dumping: u32,
    /// `wantInventoryDumped()`: an extra reason to dump, per trade.
    pub want_dump: bool,
    /// `afterDump()` — `None` means the base rule: `PAUSED` when paused, else
    /// `IDLE` (`:1215-1221`).
    pub after_dump: Option<WorkerState>,
    /// `afterRequestPickUp()` — `IDLE` in the base class (`:738`).
    pub after_request_pickup: WorkerState,
    /// `getStateAfterPickUp()` — `START_WORKING` in the base class (`:325`).
    pub state_after_pickup: WorkerState,
    /// `canGoIdle()`.
    pub idle: IdleRule,
    /// `isAfterDumpPickupAllowed()`.
    pub after_dump_pickup: AfterDumpPickup,
    /// Which `checkIfNeedsItem` this trade runs.
    pub needs_item: NeedsItemRule,
}

impl JobProfile {
    /// `AbstractEntityAIBasic`'s own answers, before any trade overrides them.
    pub const BASE: JobProfile = JobProfile {
        actions_until_dumping: ACTIONS_UNTIL_DUMP, // :427
        want_dump: false,                          // :437
        after_dump: None,                          // :1213-1222, the paused rule
        after_request_pickup: WorkerState::Idle,   // :738
        state_after_pickup: WorkerState::StartWorking, // :325
        idle: IdleRule::Never,                     // :1923
        after_dump_pickup: AfterDumpPickup::Always, // :728
        needs_item: NeedsItemRule::Base,           // :267-272
    };

    /// What `EntityAIWorkComposter` changes: it dumps after **every** action
    /// (`EntityAIWorkComposter.java:380-384`).
    pub const COMPOSTER: JobProfile = JobProfile {
        actions_until_dumping: 1, // :383
        ..JobProfile::BASE
    };

    /// What `EntityAIStructureBuilder` changes: a huge dump threshold because the
    /// builder's own `PICK_UP` handles materials, `PICK_UP` after a dump, a dump
    /// after each pickup, and idling when there is no order.
    pub const BUILDER: JobProfile = JobProfile {
        actions_until_dumping: 4096,             // EntityAIStructureBuilder.java:50
        after_dump: Some(WorkerState::PickUp),    // :202-205
        after_request_pickup: WorkerState::InventoryFull, // :195-199
        state_after_pickup: WorkerState::PickUp,  // AbstractEntityAIStructure.java:682-685
        idle: IdleRule::WithoutWorkOrder,         // EntityAIStructureBuilder.java:336-339
        after_dump_pickup: AfterDumpPickup::WithoutWorkOrder, // :137-141
        needs_item: NeedsItemRule::Structure,     // AbstractEntityAIStructureWithWorkOrder.java:223-229
        ..JobProfile::BASE
    };
}

/// A job whose trade-specific AI is not ported.
///
/// Returned by [`JobAi::for_job`] rather than a half-built machine: a table of
/// guesses would decide goals Java never decides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unported {
    /// The job that has no table.
    pub job: Job,
}

/// Everything one worker AI owns: its trade, its machine, and nothing else.
///
/// The facts and the memory live in [`Scene`], which the caller owns, so a test can
/// tick an AI over a scene it built and read both afterwards.
///
/// **Four machines, because Java has one enum and the port has four.** The
/// composter and the builder run on [`JobAi::machine`]; the farmer, the fisherman and
/// the florist run on `crate::ai_work_08`, whose states (`FARMER_HOE`,
/// `FLORIST_HARVEST`) [`WorkerState`] does not name and whose `Machine<S, F>` is
/// monomorphic in a state this struct cannot hold (`crate::ai_gather::mod` §« le
/// seam »). The agricultural trades keep their machine in `agri`, and their tick
/// reports the base state they are in or last were in ([`JobAi::tick_agri`] carries
/// the full [`crate::ai_work_08::AgriOutcome`]). The swineherder, the cook and the
/// deliveryman run on `crate::ai_work_11`, whose [`crate::ai_work_11::TradeState`]
/// wraps the states of the modules that already ported their tables; they keep their
/// machine in `trade`, and [`JobAi::tick_trade`] carries the full
/// [`crate::ai_work_11::TradeOutcome`]. The alchemist, the baker and the blacksmith
/// run on `crate::ai_work_01`, whose [`crate::ai_work_01::WorkState`] has craft states
/// `crate::ai_build::crafter::CraftState` names and furnaces and alambics that
/// [`WorkerState`] does not; they keep their machine in `work`, and
/// [`JobAi::tick_work`] carries the full [`crate::ai_work_01::Outcome`]. The planter,
/// the chicken herder and the cowboy run on `crate::ai_work_09`, whose
/// [`crate::ai_work_09::WorkState`] names the plantation states and the herder's
/// breeding and butchering; they keep their machine in `production`, and
/// [`JobAi::tick_production`] carries the full
/// [`crate::ai_work_09::WorkOutcome`]. The researcher and the teacher run on
/// `crate::ai_work_06`; they keep their machine in `edu` and report its base state.
/// The fletcher, the glassblower and the mechanic run on `crate::ai_work_03`, whose
/// [`crate::ai_work_03::TradeState`] wraps the same `CraftState` and adds the four
/// furnace states; they keep their machine in `work03` and report its base state.
/// The enchanter, the healer and the undertaker run on `crate::ai_work_12`, whose
/// [`crate::ai_work_12::ServiceState`] names their work states; they keep their
/// machine in `service` and report its base state. The lumberjack and the miner run
/// on `crate::ai_gather`, whose `GatherState` names the tree and shaft states; they
/// keep their machine in `gather` and report its base state. The rabbit herder, the
/// shepherd and the stablemaster run on `crate::ai_work_10`, whose
/// [`crate::ai_work_10::HerdState`] names their pen states; they keep their machine
/// in `herd` and report its base state. The nether miner and the beekeeper run on
/// `crate::ai_work_07`, whose [`crate::ai_work_07::WorkState`] names the portal and
/// harvest states; they keep their machine in `work07` and report its base state.
/// The knight, the ranger, the marksman, the huscarl, the druid and the
/// cavalryman run on [`crate::entity_ai::guard`], whose
/// [`crate::entity_ai::GuardGoal`] names the guard's own states; they keep
/// their machine in `guard` and report the last goal [`WorkerState`] can name.
/// The druid's and the cavalryman's own rules ride on that table
/// ([`crate::entity_ai::guard::machine_for`]). The archer squire and the knight squire run on
/// [`crate::entity_ai::training`], whose [`crate::entity_ai::TrainingGoal`] names
/// the academies' own states; they keep their machine in `training` and report
/// its base state. The sawmill, the sifter and the smelter run on
/// `crate::ai_work_04`, whose three machines carry three different fact types; they
/// keep their door in `work04`, ticked on the `JobFacts` variant their
/// `WorldFacts` carries, and report its base state. The stonemason and the
/// stone smeltery run on `crate::ai_work_05`; they keep their door in `work05`,
/// ticked on the module's default facts, and report its base state. The
/// concrete mixer runs on `crate::ai_work_13`, whose entry state is the
/// crafting table's `CRAFT`; it
/// keeps its machine in `concrete` and reports its base state. The student runs
/// on `crate::ai_study`, whose `STUDY` state [`WorkerState`] does not name; it
/// keeps its machine in `study` and reports its base state. The pupil runs
/// on `crate::ai_work_05::PupilAi`, whose `STUDY` and `RECESS` states
/// [`WorkerState`] does not name; it keeps its machine in `pupil` and
/// reports its base state. The quarrier runs on `crate::quarrier`, whose
/// three layer states report as `BUILDING_STEP`; it keeps its machine in
/// `quarrier` and reports its base state.
pub struct JobAi {
    job: Job,
    profile: JobProfile,
    machine: Machine<WorkerState, Scene>,
    /// The trade's own machine, for the three agricultural jobs `ai_work_08` ports.
    agri: Option<(crate::ai_work_08::AgriTrade, crate::ai_work_08::AgriAi)>,
    /// The last state of the agricultural machine that [`WorkerState`] can name.
    /// `FARMER_HOE` and the florist's two states have no `WorkerState` counterpart,
    /// so after one of those this field keeps the base state the machine was in
    /// before it, and `Saved::worker` stays a state the citizen machine knows.
    agri_base: WorkerState,
    /// The `ai_work_08` scene kept from one tick to the next: its memory (the
    /// florist's `harvestPosition`, `EntityAIWorkFlorist.java:106`, the farmer's
    /// delay) and its trade facts carry over between ticks, as Java keeps them on
    /// the AI entity, while its world facts are refreshed from the common scene
    /// every tick (see [`JobAi::tick`]). Built lazily on the first tick; `None`
    /// for every other trade.
    agri_scene: Option<crate::ai_work_08::AgriScene>,
    /// The `AgriWork` orders the agricultural ticks so far decided
    /// (`outcome.works`: the florist's `Harvest`/`Compost`/…): collected beside
    /// the credited experience in the `agri` branch of [`JobAi::tick`] and
    /// drained by the caller that owns a world ([`JobAi::take_agri_works`]) —
    /// the pure tick executes none of them.
    agri_works: Vec<crate::ai_work_08::AgriWork>,
    /// The trade's own machine, for the two harvest jobs `ai_gather` ports.
    gather: Option<(crate::ai_gather::GatherTrade, crate::ai_gather::GatherAi)>,
    /// The last state of the harvest machine that [`WorkerState`] can name. The
    /// lumberjack's and the miner's trade states have no counterpart, so after one
    /// of those this field keeps the base state the machine was in before it
    /// ([`crate::ai_gather::GatherState::worker`]).
    gather_base: WorkerState,
    /// The trade's own machine, for the three jobs `ai_work_11` ports.
    trade: Option<(crate::ai_work_11::Trade, crate::ai_work_11::TradeAi)>,
    /// The last state of the trade machine that [`WorkerState`] can name. The cook's
    /// two service states and the courier's four errand states have no counterpart,
    /// so after one of those this field keeps the base state the machine was in
    /// before it ([`crate::ai_work_11::TradeState::base`]).
    trade_base: WorkerState,
    /// The `ai_work_11` scene kept from one tick to the next: its memory (the cook's
    /// serving queues, `EntityAIWorkCook.java:74`, `:79`) and its trade facts survive
    /// a tick, as Java keeps them on the AI entity, while its world facts are
    /// refreshed from the common scene every tick (see [`JobAi::tick`]). Built by
    /// [`JobAi::start_trade`]; `None` for every other trade.
    trade_scene: Option<crate::ai_work_11::Scene>,
    /// The trade's own machine, for the three jobs `ai_work_01` ports.
    work: Option<(crate::ai_work_01::Trade, crate::ai_work_01::WorkAi)>,
    /// The last state of the workshop machine that [`WorkerState`] can name.
    /// `QUERY_ITEMS`, `GET_RECIPE` and `CRAFT` have no counterpart, so after one of
    /// those this field keeps the base state the machine was in before it.
    work_base: WorkerState,
    /// The `ai_work_01` scene kept from one tick to the next: its memory
    /// (`walkTo` toward the stand, `EntityAIWorkAlchemist.java:91`) and its trade
    /// facts survive a tick, as Java keeps them on the AI entity. Built by
    /// [`JobAi::start_work`]; `None` for every other trade.
    work_scene: Option<crate::ai_work_01::state::Scene>,
    /// The trade's own machine, for the three jobs `ai_work_09` ports.
    production: Option<(crate::ai_work_09::WorkTrade, crate::ai_work_09::WorkAi)>,
    /// The last state of the production machine that [`WorkerState`] can name.
    /// `PLANTATION_DECIDE_FIELD_WORK`, the herder's breeding and butchering and the
    /// cowboy's two milking states have no counterpart, so after one of those this
    /// field keeps the base state the machine was in before it
    /// ([`crate::ai_work_09::WorkState::worker`]).
    production_base: WorkerState,
    /// The trade's own machine, for the three jobs `ai_work_02` ports.
    craft: Option<(crate::ai_work_02::Trade, crate::ai_work_02::WorkAi)>,
    /// The last state of the smelter machine that [`WorkerState`] can name. The four
    /// furnace states and `CRUSH` have no counterpart, so after one of those this
    /// field keeps the base state the machine was in before it ([`craft_base`]).
    craft_base: WorkerState,
    /// The trade's own machine, for the two jobs `ai_work_06` ports.
    edu: Option<(crate::ai_work_06::EducationTrade, crate::ai_work_06::EduAi)>,
    /// The last base state the education machine stood in: `STUDY` and `TEACH`
    /// have no [`WorkerState`] counterpart ([`crate::ai_work_06::EduState::worker`]).
    edu_base: WorkerState,
    /// The `ai_work_06` scene kept from one tick to the next: its memory (the
    /// teacher's sitting timer) and its trade facts carry over between ticks, as
    /// Java keeps them on the AI entity, while its world facts are refreshed from
    /// the common scene every tick (see [`JobAi::tick`]). Built lazily on the
    /// first tick; `None` for every other trade.
    edu_scene: Option<crate::ai_work_06::EduScene>,
    /// The trade's own machine, for the three jobs `ai_work_03` ports.
    work03: Option<(crate::ai_work_03::Trade, crate::ai_work_03::TradeAi)>,
    /// The last state of the craft machine that [`WorkerState`] can name. Its seven
    /// shared states are the same `CraftState` the workshop machine uses
    /// ([`work03_base`]); the four furnace states have no counterpart, so after one
    /// of those this field keeps the base state the machine was in before it.
    work03_base: WorkerState,
    /// The `ai_work_03` scene kept from one tick to the next: its memory (the
    /// chosen furnace) and its furnace facts carry over, as Java keeps them on
    /// the AI entity, while its eleven citizen levels are refreshed from the
    /// common scene every tick (see [`JobAi::tick`]). Built lazily on the
    /// first tick; `None` for every other trade.
    work03_scene: Option<crate::ai_work_03::Scene>,
    /// The trade's own machine, for the three jobs `ai_work_12` ports.
    service: Option<(
        crate::ai_work_12::ServiceTrade,
        crate::ai_work_12::ServiceAi,
    )>,
    /// The last state of the service machine that [`WorkerState`] can name. The
    /// enchanter's two work states, the healer's, the undertaker's and `WANDER` have
    /// no counterpart, so after one of those this field keeps the base state the
    /// machine was in before it ([`crate::ai_work_12::ServiceState::worker`]).
    service_base: WorkerState,
    /// The `ai_work_12` scene kept from one tick to the next: its memory (the
    /// healer's current patient, `EntityAIWorkHealer.java:118-215`) and its
    /// trade facts survive a tick, as Java keeps them on the AI entity, while
    /// its world facts are refreshed from the common scene every tick (see
    /// [`JobAi::tick`]). Built lazily on the first tick; `None` for every other
    /// trade.
    service_scene: Option<crate::ai_work_12::ServiceScene>,
    /// The `ai_work_12` memory handed in by the caller ([`JobAi::set_service_memory`])
    /// and read back after a tick ([`JobAi::service_memory`]): a `JobAi` built for one
    /// passage (rebuilt every passage by `crate::wire_tick::citizen`) starts with no
    /// `service_scene`, so without this carry the service scene would restart from
    /// [`crate::ai_work_12::ServiceMemory::default()`] at every passage and lose e.g.
    /// the healer's current patient. The service branch seeds `service_scene.memory`
    /// from it before ticking and rewrites it from the kept scene afterwards.
    service_memory: crate::ai_work_12::ServiceMemory,
    /// The injured players handed in by the caller
    /// ([`JobAi::set_service_players`]), applied to the service scene on its
    /// first tick and then dropped: a rebuilt table has no kept scene, so
    /// without this carry the healer's `players`
    /// (`EntityAIWorkHealer.java:217-220`) would restart empty at every
    /// passage. `None` when no caller handed any — a kept scene then keeps
    /// the players it already holds.
    service_players: Option<Vec<crate::ai_work_12::InjuredPlayer>>,
    /// The hospital's patient files (`patients`, `BuildingHospital.java:58-60`),
    /// kept beside `service_scene`/`service_memory` so the healer's file effects
    /// (`CreatePatientFile`, `DropPatientFile`, `SetPatientState`) land in the
    /// book tick after tick instead of being dropped with the outcome.
    patient_book: crate::colony_buildings::hospital::PatientBook,
    /// The enchanter's stations (`buildingToGatherFrom`,
    /// `EnchanterStationsModule.java:31`), kept beside `service_scene`/
    /// `service_memory` so the enchanter's station effects
    /// (`MarkStationGathered`, `DropStation`) mark the drained station instead
    /// of being dropped with the outcome.
    station_book: crate::colony_buildings::enchanter::StationBook,
    /// The `HealedPlayer` payloads of the service ticks ticked so far
    /// (`player.heal(...)`, `EntityAIWorkHealer.java:463`): id and amount,
    /// collected beside the xp/books in `tick_service_branch` and drained by
    /// the caller that owns a host ([`JobAi::take_service_heals`]) — the pure
    /// tick has none.
    service_heals: Vec<(u32, f64)>,
    /// The `Dug` skill-xp payloads of the service ticks ticked so far
    /// (`addXpToSkill(getPrimarySkill(), XP_PER_DIG, ...)`,
    /// `EntityAIWorkUndertaker.java:270`): (primary skill, xp), collected
    /// beside `scene.experience` in `tick_service_branch` — `Effect::xp()`
    /// deliberately excludes `Dug` from trade xp — and drained by the caller
    /// that owns the citizen's skills sheet
    /// ([`JobAi::take_service_skill_xp`]).
    service_skill_xp: Vec<(crate::jobs::Skill, f64)>,
    /// The trade's own machine, for the three jobs `ai_work_10` ports.
    herd: Option<(crate::ai_work_10::HerdTrade, crate::ai_work_10::HerdAi)>,
    /// The last state of the herd machine that [`WorkerState`] can name. The pen
    /// states — the rabbit herder's breeding, butchering and feeding, and
    /// `SHEPHERD_SHEAR` — have no counterpart, so after one of those this field keeps
    /// the base state the machine was in before it
    /// ([`crate::ai_work_10::HerdState::base`]).
    herd_base: WorkerState,
    /// The trade's own machine, for the two jobs `ai_work_07` ports.
    work07: Option<(crate::ai_work_07::WorkTrade, crate::ai_work_07::WorkAi)>,
    /// The last state of the work07 machine that [`WorkerState`] can name. The
    /// nether miner's five portal states and the beekeeper's harvest have no
    /// counterpart, so after one of those this field keeps the base state the
    /// machine was in before it ([`crate::ai_work_07::WorkState::worker`]).
    work07_base: WorkerState,
    /// The trade's own machine, for the six guard jobs `entity_ai::guard` carries.
    guard: Option<(crate::entity_ai::Trade, crate::entity_ai::guard::GuardAi)>,
    /// The last state of the guard machine that [`WorkerState`] can name.
    /// `GuardGoal::Worker(state)` gives it directly; the eight other goals
    /// (`NoTarget`, `Attacking`, `GuardSleep`…) have no counterpart, so after one of
    /// those this field keeps the base state the machine was in before it.
    guard_base: WorkerState,
    /// The trade's own machine, for the two training jobs `entity_ai::training`
    /// carries — the archer squire and the knight squire.
    training: Option<(
        crate::entity_ai::Trade,
        crate::entity_ai::training::TrainingAi,
    )>,
    /// The last state of the training machine that [`WorkerState`] can name.
    /// `TrainingGoal::Worker(state)` gives it directly; `TrainingWander`,
    /// `CombatTraining` and the academies' own states have no counterpart, so
    /// after one of those this field keeps the base state the machine was in
    /// before it.
    training_base: WorkerState,
    /// The trade's own machine, for the three jobs `ai_work_04` ports.
    work04: Option<(crate::ai_work_04::Trade, crate::ai_work_04::TradeAi)>,
    /// The last state of the ai_work_04 machine that [`WorkerState`] can name.
    /// `SIFT`, `BREAK_ORES`, the four furnace states and the three craft steps
    /// (`QUERY_ITEMS`, `GET_RECIPE`, `CRAFT`) have no counterpart, so after one of
    /// those this field keeps the base state the machine was in before it.
    work04_base: WorkerState,
    /// The sifter scene of the last `work04` tick: rebuilt from that tick's
    /// facts every tick (nothing carries over), kept so the scene the branch
    /// built — skill level read from the citizen's eleven levels included —
    /// stays readable after the tick.
    work04_sift_scene: Option<crate::ai_work_04::facts::Scene<crate::ai_work_04::SiftFacts>>,
    /// The smelter scene of the last `work04` tick, kept like
    /// [`JobAi::work04_sift_scene`].
    work04_smelt_scene: Option<crate::ai_work_04::facts::Scene<crate::ai_work_04::SmelterFacts>>,
    /// The trade's own machine, for the two stone jobs `ai_work_05` ports.
    work05: Option<(crate::ai_work_05::Trade, crate::ai_work_05::TradeAi)>,
    /// The last state of the ai_work_05 machine that [`WorkerState`] can name.
    /// The three craft steps (`QUERY_ITEMS`, `GET_RECIPE`, `CRAFT`) and the five
    /// furnace states have no counterpart, so after one of those this field keeps
    /// the base state the machine was in before it.
    work05_base: WorkerState,
    /// The trade's own machine, for the concrete mixer `ai_work_13` ports.
    concrete: Option<crate::ai_work_13::ConcreteAi>,
    /// The last state of the concrete machine that [`WorkerState`] can name.
    /// `QUERY_ITEMS`, `GET_RECIPE`, `CRAFT` and the two mixing states
    /// (`CONCRETE_MIXER_PLACING`, `CONCRETE_MIXER_HARVESTING`) have no
    /// counterpart, so after one of those this field keeps the base state the
    /// machine was in before it ([`concrete_base`]).
    concrete_base: WorkerState,
    /// The trade's own machine, for the student `ai_study` ports.
    study: Option<crate::ai_study::StudyAi>,
    /// The last state of the student machine that [`WorkerState`] can name.
    /// `STUDY` has no [`WorkerState`] counterpart ([`crate::ai_study::StudyState::worker`]),
    /// so after one of those this field keeps the base state the machine was in
    /// before it.
    study_base: WorkerState,
    /// The `ai_study` memory handed in by the caller ([`JobAi::set_study_memory`])
    /// and read back after a tick ([`JobAi::study_memory`]): the student's walk
    /// budget (`walkDelay`, `EntityAIStudy.java:64`) and chosen shelf survive a
    /// tick, while the per-tick scene rebuilds them from
    /// [`crate::ai_study::StudyMemory::default()`]. The study branch seeds its
    /// scene's memory from it before ticking and rewrites it from the scene
    /// afterwards — same carry as [`JobAi::service_memory`].
    study_memory: crate::ai_study::StudyMemory,
    /// The trade's own machine, for the pupil `ai_work_05::PupilAi` ports.
    pupil: Option<crate::ai_work_05::PupilAi>,
    /// The last state of the pupil machine that [`WorkerState`] can name.
    /// `STUDY` and `RECESS` have no counterpart
    /// ([`crate::ai_work_05::PupilState::worker`]), so after one of those this
    /// field keeps the base state the machine was in before it.
    pupil_base: WorkerState,
    /// The `ai_work_05` pupil memory handed in by the caller
    /// ([`JobAi::set_pupil_memory`]) and read back after a tick
    /// ([`JobAi::pupil_memory`]): the chosen seat (`studyPos`) and the lesson
    /// counters (`sittingTicks`/`maxSittingTicks`) survive a tick, while the
    /// pupil branch rebuilds its scene on the default memory every tick. The
    /// pupil branch seeds its scene's memory from it before ticking and
    /// rewrites it from the scene afterwards — same carry as
    /// [`JobAi::service_memory`].
    pupil_memory: crate::ai_work_05::PupilMemory,
    /// The `PupilAsk` orders the pupil ticks so far decided (the
    /// `WalkToBuilding` of a pupil measured far from its school, the
    /// `WalkToSeat` toward its seat…): collected beside the carried
    /// memory in the pupil branch of [`JobAi::tick`] and drained by the
    /// caller that owns a host ([`JobAi::take_pupil_asks`]) — the pure
    /// tick executes none of them.
    pupil_asks: Vec<crate::ai_work_05::PupilAsk>,
    /// The trade's own machine, for the quarrier `crate::quarrier` ports.
    quarrier: Option<crate::quarrier::QuarrierAi>,
    /// The last state of the quarrier machine that [`WorkerState`] can name.
    /// Its three layer states report as `BUILDING_STEP`
    /// ([`crate::quarrier::QuarrierState::base`], `EntityAIQuarrier.java:230`).
    quarrier_base: WorkerState,
}

/// The facts plus the AI's memory: what a transition reads and writes.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    /// What the caller observed.
    pub facts: WorldFacts,
    /// What the AI remembers.
    pub memory: Memory,
    /// Which overrides this trade applies.
    pub profile: JobProfile,
    /// Experience awarded by the actions ticked on this scene, accumulated:
    /// `addExperience(BASE_XP_GAIN)` (`EntityAIWorkComposter.java:49`, `:285`,
    /// `:346`) — 1.0 per barrel action, posted by the action itself. Paying it
    /// to the citizen is the caller's; this scene only records the amount.
    pub experience: f64,
}

impl Scene {
    /// A scene on `facts` with an empty memory and the base profile.
    pub fn new(facts: WorldFacts) -> Scene {
        Scene {
            facts,
            memory: Memory::default(),
            profile: JobProfile::BASE,
            experience: 0.0,
        }
    }

    /// A scene with `profile`, for the trade tests.
    pub fn with_profile(facts: WorldFacts, profile: JobProfile) -> Scene {
        Scene {
            profile,
            ..Scene::new(facts)
        }
    }

    /// Record why this tick cannot go further. The last one wins: Java only ever
    /// has one branch in flight.
    pub fn refuse(&mut self, refusal: Refusal) {
        self.memory.refusal = Some(refusal);
    }
}

/// What one tick of a worker AI decided.
///
/// Java's tick returns nothing; the machine keeps a state and a history ring
/// (`BasicStateMachine.java:66-70`). A caller that has to explain a citizen needs
/// both halves: the state now in force ([`Outcome::state`] — the goal), the rule
/// that put it there ([`Outcome::fired`]), and the reason it did not move
/// ([`Outcome::refusal`]). A service tick also leaves its effects on the
/// outcome ([`Outcome::effects`]) for the caller that owns a host; carrying
/// the list executes nothing.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    /// The state the machine is in after this tick: the goal in progress.
    pub state: WorkerState,
    /// The transition that ran, if one did.
    pub fired: Option<Fired<WorkerState>>,
    /// The refusal recorded during this tick, if any.
    pub refusal: Option<Refusal>,
    /// The effects this tick left, for the caller to execute. Only the
    /// service branch fills it (the `ai_work_12` list it just consumed);
    /// every other branch leaves it empty.
    pub effects: Vec<crate::ai_work_12::Effect>,
}

impl Outcome {
    /// The goal in force.
    pub fn goal(&self) -> WorkerState {
        self.state
    }

    /// Why nothing moved, if the tick recorded a reason.
    pub fn why_not(&self) -> Option<Refusal> {
        self.refusal
    }

    /// Whether this tick changed the goal.
    pub fn moved(&self) -> bool {
        matches!(self.fired, Some(fired) if fired.from != fired.to)
    }

    /// Whether the machine fell into a trap state
    /// (`BasicStateMachine.java:220-228`).
    pub fn faulted(&self) -> bool {
        matches!(self.fired, Some(fired) if fired.reset)
    }
}

impl core::fmt::Debug for JobAi {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("JobAi")
            .field("job", &self.job)
            .field("machine", &self.machine)
            .finish()
    }
}

impl JobAi {
    /// The base table alone, with `job`'s name — what every job's AI has before its
    /// own constructor adds anything (`AbstractEntityAIBasic.java:200-260`).
    ///
    /// This is not a stand-in for an unported trade: it is the half of the table the
    /// job really has. A caller that wants the trade too asks [`JobAi::for_job`].
    /// Rust cannot tick the base table alone: `IDLE` has no transition in
    /// `AbstractEntityAIBasic`, every concrete AI registers one
    /// (`EntityAIWorkComposter.java:97`, `AbstractEntityAIStructure.java:186`), so a
    /// machine built on this table stops at `IDLE` with Java's own trap warning
    /// (`BasicStateMachine.java:220-228`). Java's base class is `abstract` for the
    /// same reason. Use [`JobAi::for_job`] to run one, and this to read the table.
    pub fn base(job: Job) -> JobAi {
        let mut machine = Machine::new(WorkerState::Init, ENTITY_AI_TICKRATE);
        register_base(&mut machine);
        JobAi {
            job,
            profile: JobProfile::BASE,
            machine,
            agri: None,
            agri_base: WorkerState::Init,
            agri_scene: None,
            agri_works: Vec::new(),
            gather: None,
            gather_base: WorkerState::Init,
            trade: None,
            trade_base: WorkerState::Init,
            trade_scene: None,
            work: None,
            work_base: WorkerState::Init,
            work_scene: None,
            production: None,
            production_base: WorkerState::Init,
            craft: None,
            craft_base: WorkerState::Init,
            edu: None,
            edu_base: WorkerState::Init,
            edu_scene: None,
            work03: None,
            work03_base: WorkerState::Init,
            work03_scene: None,
            service: None,
            service_base: WorkerState::Init,
            service_scene: None,
            service_memory: crate::ai_work_12::ServiceMemory::default(),
            service_players: None,
            patient_book: crate::colony_buildings::hospital::PatientBook::new(),
            station_book: crate::colony_buildings::enchanter::StationBook::new(),
            service_heals: Vec::new(),
            service_skill_xp: Vec::new(),
            herd: None,
            herd_base: WorkerState::Init,
            work07: None,
            work07_base: WorkerState::Init,
            guard: None,
            guard_base: WorkerState::Init,
            training: None,
            training_base: WorkerState::Init,
            work04: None,
            work04_base: WorkerState::Init,
            work04_sift_scene: None,
            work04_smelt_scene: None,
            work05: None,
            work05_base: WorkerState::Init,
            concrete: None,
            concrete_base: WorkerState::Init,
            study: None,
            study_base: WorkerState::Init,
            study_memory: crate::ai_study::StudyMemory::default(),
            pupil: None,
            pupil_base: WorkerState::Init,
            pupil_memory: crate::ai_work_05::PupilMemory::default(),
            pupil_asks: Vec::new(),
            quarrier: None,
            quarrier_base: WorkerState::Init,
        }
    }

    /// The full AI for `job`: the base table plus the trade's own targets.
    ///
    /// `Err(Unported)` for the 9 jobs whose AI this slice does not carry — see
    /// `RAPPORT.md` §3 for the list and the cost.
    pub fn for_job(job: Job) -> Result<JobAi, Unported> {
        let mut ai = JobAi::base(job);
        match job {
            Job::Composter => {
                ai.profile = JobProfile::COMPOSTER;
                super::composter::register(&mut ai.machine);
            }
            Job::Builder => {
                ai.profile = JobProfile::BUILDER;
                super::builder::register(&mut ai.machine);
            }
            Job::Lumberjack => ai.start_gather(crate::ai_gather::GatherTrade::Lumberjack),
            Job::Miner => ai.start_gather(crate::ai_gather::GatherTrade::Miner),
            Job::Farmer => ai.start_agri(crate::ai_work_08::AgriTrade::Farmer),
            Job::Fisherman => ai.start_agri(crate::ai_work_08::AgriTrade::Fisherman),
            Job::Florist => ai.start_agri(crate::ai_work_08::AgriTrade::Florist),
            Job::SwineHerder => ai.start_trade(crate::ai_work_11::Trade::SwineHerder),
            Job::Cook => ai.start_trade(crate::ai_work_11::Trade::Cook),
            Job::Deliveryman => ai.start_trade(crate::ai_work_11::Trade::Deliveryman),
            Job::Alchemist => ai.start_work(crate::ai_work_01::Trade::Alchemist),
            Job::Baker => ai.start_work(crate::ai_work_01::Trade::Baker),
            Job::Blacksmith => ai.start_work(crate::ai_work_01::Trade::Blacksmith),
            Job::Planter => ai.start_production(crate::ai_work_09::WorkTrade::Planter),
            Job::ChickenHerder => ai.start_production(crate::ai_work_09::WorkTrade::ChickenHerder),
            Job::Cowboy => ai.start_production(crate::ai_work_09::WorkTrade::Cowboy),
            Job::Chef => ai.start_craft(crate::ai_work_02::Trade::Chef),
            Job::Dyer => ai.start_craft(crate::ai_work_02::Trade::Dyer),
            Job::Crusher => ai.start_craft(crate::ai_work_02::Trade::Crusher),
            Job::Researcher => ai.start_education(crate::ai_work_06::EducationTrade::Researcher),
            Job::Teacher => ai.start_education(crate::ai_work_06::EducationTrade::Teacher),
            Job::Fletcher => ai.start_work03(crate::ai_work_03::Trade::Fletcher),
            Job::Glassblower => ai.start_work03(crate::ai_work_03::Trade::Glassblower),
            Job::Mechanic => ai.start_work03(crate::ai_work_03::Trade::Mechanic),
            Job::Enchanter => ai.start_service(crate::ai_work_12::ServiceTrade::Enchanter),
            Job::Healer => ai.start_service(crate::ai_work_12::ServiceTrade::Healer),
            Job::Undertaker => ai.start_service(crate::ai_work_12::ServiceTrade::Undertaker),
            Job::RabbitHerder => ai.start_herd(crate::ai_work_10::HerdTrade::RabbitHerder),
            Job::Shepherd => ai.start_herd(crate::ai_work_10::HerdTrade::Shepherd),
            Job::Stablemaster => ai.start_herd(crate::ai_work_10::HerdTrade::Stablemaster),
            Job::NetherWorker => ai.start_work07(crate::ai_work_07::WorkTrade::Nether),
            Job::Beekeeper => ai.start_work07(crate::ai_work_07::WorkTrade::Beekeeper),
            Job::Knight => ai.start_guard(crate::entity_ai::Trade::Knight),
            Job::Ranger => ai.start_guard(crate::entity_ai::Trade::Ranger),
            Job::Marksman => ai.start_guard(crate::entity_ai::Trade::Marksman),
            Job::Huscarl => ai.start_guard(crate::entity_ai::Trade::Huscarl),
            Job::Druid => ai.start_guard(crate::entity_ai::Trade::Druid),
            Job::Cavalry => ai.start_guard(crate::entity_ai::Trade::Cavalry),
            Job::ArcherTraining => ai.start_training(crate::entity_ai::Trade::ArcherTraining),
            Job::CombatTraining => ai.start_training(crate::entity_ai::Trade::CombatTraining),
            Job::Sawmill => ai.start_work04(crate::ai_work_04::Trade::Sawmill),
            Job::Sifter => ai.start_work04(crate::ai_work_04::Trade::Sifter),
            Job::Smelter => ai.start_work04(crate::ai_work_04::Trade::Smelter),
            Job::StoneMason => ai.start_work05(crate::ai_work_05::Trade::Stonemason),
            Job::StoneSmeltery => ai.start_work05(crate::ai_work_05::Trade::StoneSmeltery),
            Job::ConcreteMixer => ai.start_concrete(),
            Job::Student => ai.start_study(),
            Job::Pupil => ai.start_pupil(),
            Job::Quarrier => ai.start_quarrier(),
            other => return Err(Unported { job: other }),
        }
        Ok(ai)
    }

    /// The full AI for `job`, with its machine resumed at `state` instead of at
    /// `INIT` — the state a caller saved at the previous passage, so that the table
    /// continues where it stopped rather than replaying its entry rules.
    ///
    /// `Err(Unported)` means the same as for [`JobAi::for_job`]. `reset()` still
    /// goes back to `INIT`: only the current state is resumed, not the entry one.
    ///
    /// **Thirty-nine trades ignore `state`.** The lumberjack and the miner keep
    /// their state in `crate::ai_gather`'s machine, the farmer, fisherman, florist,
    /// swineherder, cook, deliveryman, planter, chicken herder and cowboy in
    /// `crate::ai_work_08` / `crate::ai_work_11` / `crate::ai_work_09`'s own machine,
    /// the alchemist, baker and blacksmith in `crate::ai_work_01`'s, the chef,
    /// dyer and crusher in `crate::ai_work_02`'s, the researcher and teacher in
    /// `crate::ai_work_06`'s, the fletcher, glassblower and mechanic in
    /// `crate::ai_work_03`'s, the enchanter, healer and undertaker in
    /// `crate::ai_work_12`'s, the rabbit herder, shepherd and stablemaster in
    /// `crate::ai_work_10`'s, the nether miner and beekeeper in
    /// `crate::ai_work_07`'s, the knight, ranger, marksman and huscarl in
    /// `crate::entity_ai::guard`'s, the sawmill, sifter and smelter in
    /// `crate::ai_work_04`'s, the concrete mixer in `crate::ai_work_13`'s and
    /// the student in `crate::ai_study`'s; the saved
    /// citizen state does not carry those machines' states. They are built exactly as
    /// [`JobAi::for_job`] builds them and start again at their module's entry state
    /// (`IDLE`, or `DECIDE` for the three herd trades). Resuming them is a later
    /// ticket's job, not a silently different behaviour here.
    pub fn at(job: Job, state: WorkerState) -> Result<JobAi, Unported> {
        let mut ai = JobAi::for_job(job)?;
        ai.machine.set_state(state);
        Ok(ai)
    }

    /// [`JobAi::at`] plus the transition countdowns of the previous passage
    /// ([`JobAi::counters`], read off the machine this AI replaces): a cadenced
    /// target of the base table keeps counting down across the rebuild instead
    /// of firing again on its first look (`TickingTransition.java:118-121`).
    ///
    /// `counters` is indexed by transition, so a slice that is not this trade's
    /// table length — another trade's save, or an empty slice from a caller
    /// with nothing saved — is ignored whole and the table starts at zero, as
    /// [`JobAi::at`] builds it ([`Machine::set_counters`]). Only [`JobAi::machine`]
    /// is restored: the module machines (`ai_work_*`, `ai_gather`, `entity_ai`)
    /// keep restarting at their entry state, as before.
    pub fn at_with_counters(
        job: Job,
        state: WorkerState,
        counters: &[i32],
    ) -> Result<JobAi, Unported> {
        let mut ai = JobAi::at(job, state)?;
        ai.machine.set_counters(counters);
        Ok(ai)
    }

    /// The countdown of every transition of [`JobAi::machine`], in registration
    /// order — to hand to the next passage's [`JobAi::at_with_counters`].
    pub fn counters(&self) -> impl Iterator<Item = i32> + '_ {
        self.machine.counters()
    }

    /// The `ai_work_12` memory carried into this AI ([`JobAi::set_service_memory`]),
    /// rewritten from the service scene after every service tick: the healer's
    /// current patient, the enchanter's drain target, the undertaker's burial
    /// position (`crate::ai_work_12::ServiceMemory`). A caller that rebuilds its
    /// `JobAi` between passages — `crate::wire_tick::citizen` does, at every passage —
    /// hands the previous passage's value to the new table with
    /// [`JobAi::set_service_memory`] and reads the new one back here, instead of
    /// losing it with the discarded `service_scene`. [`ServiceMemory::base`] is not
    /// part of what a compound carries (see
    /// [`crate::ai_work_12::ServiceMemory::to_compound`]): whoever persisted it
    /// refills it from the common scene's memory before handing it over.
    ///
    /// [`ServiceMemory::base`]: crate::ai_work_12::ServiceMemory::base
    /// [`ServiceMemory::to_compound`]: crate::ai_work_12::ServiceMemory::to_compound
    pub fn service_memory(&self) -> crate::ai_work_12::ServiceMemory {
        self.service_memory
    }

    /// Hand this AI the `ai_work_12` memory of the previous passage: the service
    /// branch seeds its scene's memory from it before ticking, so a rebuilt table
    /// resumes e.g. the healer's patient instead of picking a fresh one. On a table
    /// that is not a service trade the value is only carried and read back
    /// unchanged ([`JobAi::service_memory`]).
    pub fn set_service_memory(&mut self, memory: crate::ai_work_12::ServiceMemory) {
        self.service_memory = memory;
    }

    /// Hand this AI the injured players the caller read near the hut
    /// (`EntityAIWorkHealer.java:217-220`): the service branch applies them
    /// to its scene before ticking — a fresh scene through
    /// [`crate::ai_work_12::ServiceAi::scene_with_players`], a kept one by
    /// replacing its healer facts' `players` — and drops the hand-in, so a
    /// kept scene carries them tick after tick until the caller hands a new
    /// list. On a table that is not the healer the list is only carried and
    /// dropped at the first service tick.
    pub fn set_service_players(&mut self, players: Vec<crate::ai_work_12::InjuredPlayer>) {
        self.service_players = Some(players);
    }

    /// Drain the `HealedPlayer` payloads (player id, amount) collected by the
    /// service ticks so far, in tick order: the caller that owns a host plays
    /// them on the world (`crate::wire_tick::citizen::heal_players`) and the
    /// vec restarts empty, so a payload is played at most once per drain.
    /// Undrained, the vec keeps every tick's payloads — the wire site drains
    /// it after every tick.
    pub fn take_service_heals(&mut self) -> Vec<(u32, f64)> {
        std::mem::take(&mut self.service_heals)
    }

    /// Drain the `Dug` skill-xp payloads (primary skill, xp) collected by
    /// the service ticks so far, in tick order: the caller that owns the
    /// citizen's skills sheet credits them (`skill::grant`, the port of
    /// `addXpToSkill(getPrimarySkill(), XP_PER_DIG, ...)`,
    /// `EntityAIWorkUndertaker.java:270`) and the vec restarts empty, so a
    /// payload is credited at most once per drain — the same patron as
    /// [`JobAi::take_service_heals`]. Undrained, the vec keeps every tick's
    /// payloads.
    pub fn take_service_skill_xp(&mut self) -> Vec<(crate::jobs::Skill, f64)> {
        std::mem::take(&mut self.service_skill_xp)
    }

    /// Drain the `AgriWork` orders collected by the agricultural ticks so
    /// far, in tick order: the caller that owns a world plays them on it and
    /// the vec restarts empty, so an order is played at most once per drain.
    /// Undrained, the vec keeps every tick's orders — the same patron as
    /// [`JobAi::take_service_heals`]. The pure tick executes none of them.
    pub fn take_agri_works(&mut self) -> Vec<crate::ai_work_08::AgriWork> {
        std::mem::take(&mut self.agri_works)
    }

    /// Drain the `PupilAsk` orders collected by the pupil ticks so far,
    /// in tick order: the caller that owns a host plays them on the
    /// world (`WalkToBuilding` walks to the school — see
    /// `crate::wire_tick::citizen`) and the vec restarts empty, so an
    /// order is played at most once per drain. The pure tick executes
    /// none of them — same patron as [`JobAi::take_agri_works`].
    /// `WalkToSeat` is carried here too, without any executor at the
    /// site: its target carpet (`PupilFacts::carpets`) has no
    /// production writer yet.
    pub fn take_pupil_asks(&mut self) -> Vec<crate::ai_work_05::PupilAsk> {
        std::mem::take(&mut self.pupil_asks)
    }

    /// The `ai_study` memory carried into this AI ([`JobAi::set_study_memory`]),
    /// rewritten from the study scene after every study tick: the walk budget
    /// that expires into studying in place (`walkDelay`,
    /// `EntityAIStudy.java:64`) and the shelf chosen for the pass
    /// (`crate::ai_study::StudyMemory`). A caller that rebuilds its `JobAi`
    /// between passages — `crate::wire_tick::citizen` does, at every passage —
    /// hands the previous passage's value to the new table with
    /// [`JobAi::set_study_memory`] and reads the new one back here, instead of
    /// restarting the budget at zero every passage.
    /// [`StudyMemory::base`](crate::ai_study::StudyMemory::base) is not part
    /// of what a compound carries (see
    /// [`crate::ai_study::StudyMemory::to_compound`]): whoever persisted it
    /// refills it from the common scene's memory before handing it over.
    pub fn study_memory(&self) -> crate::ai_study::StudyMemory {
        self.study_memory
    }

    /// Hand this AI the `ai_study` memory of the previous passage: the study
    /// branch seeds its scene's memory from it before ticking, so a rebuilt
    /// table resumes the walk budget and shelf instead of restarting at the
    /// default. On a table that is not the student trade the value is only
    /// carried and read back unchanged ([`JobAi::study_memory`]).
    pub fn set_study_memory(&mut self, memory: crate::ai_study::StudyMemory) {
        self.study_memory = memory;
    }

    /// The `ai_work_05` pupil memory carried into this AI
    /// ([`JobAi::set_pupil_memory`]), rewritten from the pupil scene after
    /// every pupil tick: the seat chosen for the lesson and the seconds
    /// already sat through it (`sittingTicks`, `EntityAIWorkPupil.java:57`).
    /// A caller that rebuilds its `JobAi` between passages hands the previous
    /// passage's value to the new table with [`JobAi::set_pupil_memory`] and
    /// reads the new one back here, instead of restarting every lesson at
    /// `sittingTicks == 0` — the state that sends `study` back to asking for a
    /// seat (`NeedsSeat`) at every passage.
    pub fn pupil_memory(&self) -> crate::ai_work_05::PupilMemory {
        self.pupil_memory
    }

    /// Hand this AI the `ai_work_05` pupil memory of the previous passage: the
    /// pupil branch seeds its scene's memory from it before ticking, so a
    /// rebuilt table resumes the lesson in progress instead of taking a fresh
    /// seat. On a table that is not the pupil trade the value is only carried
    /// and read back unchanged ([`JobAi::pupil_memory`]).
    pub fn set_pupil_memory(&mut self, memory: crate::ai_work_05::PupilMemory) {
        self.pupil_memory = memory;
    }

    /// The trade this AI belongs to.
    pub fn job(&self) -> Job {
        self.job
    }

    /// Build the agricultural machine of `trade` — the farmer, the fisherman and the
    /// florist, whose tables live in `crate::ai_work_08` and not in
    /// [`JobAi::machine`].
    fn start_agri(&mut self, trade: crate::ai_work_08::AgriTrade) {
        let agri = crate::ai_work_08::AgriAi::new(trade);
        // Both machines of the module start in `IDLE`, a base state
        // (`GatherAi::new`, `FloristAi::new`): the reported state is exact until the
        // first tick, and the trade's own state after it.
        if let Some(base) = agri.state().worker() {
            self.agri_base = base;
        }
        self.agri = Some((trade, agri));
    }

    /// Build the harvest machine of `trade` — the lumberjack and the miner, whose
    /// tables live in `crate::ai_gather` and not in [`JobAi::machine`].
    fn start_gather(&mut self, trade: crate::ai_gather::GatherTrade) {
        let gather = crate::ai_gather::GatherAi::new(trade);
        // The machine starts in `IDLE` (`GatherAi::new`): the reported state is
        // exact until the first tick, and the trade's own state after it.
        if let Some(base) = gather.state().worker() {
            self.gather_base = base;
        }
        self.gather = Some((trade, gather));
    }

    /// Build the trade machine of `trade` — the swineherder, the cook and the
    /// deliveryman, whose tables live in `crate::ai_work_11` and not in
    /// [`JobAi::machine`].
    fn start_trade(&mut self, trade: crate::ai_work_11::Trade) {
        let ai = crate::ai_work_11::TradeAi::new(trade);
        // The three machines start in `IDLE` (`Trade::initial_state`): the reported
        // state is exact until the first tick.
        if let Some(base) = ai.state().base() {
            self.trade_base = base;
        }
        self.trade_scene = Some(ai.scene(WorldFacts::default()));
        self.trade = Some((trade, ai));
    }

    /// Build the workshop machine of `trade` — the alchemist, the baker and the
    /// blacksmith, whose tables live in `crate::ai_work_01` and not in
    /// [`JobAi::machine`].
    fn start_work(&mut self, trade: crate::ai_work_01::Trade) {
        let ai = crate::ai_work_01::WorkAi::new(trade);
        // The three machines start in `IDLE` (`WorkAi::new`): the reported state is
        // exact until the first tick, and the trade's own state after it.
        if let Some(base) = work_base(ai.state()) {
            self.work_base = base;
        }
        self.work_scene = Some(ai.scene());
        self.work = Some((trade, ai));
    }

    /// Build the production machine of `trade` — the planter, the chicken herder and
    /// the cowboy, whose tables live in `crate::ai_work_09` and not in
    /// [`JobAi::machine`].
    fn start_production(&mut self, trade: crate::ai_work_09::WorkTrade) {
        let ai = crate::ai_work_09::WorkAi::new(trade);
        // The three machines start in `IDLE` (`WorkAi::new`): the reported state is
        // exact until the first tick, and the trade's own state after it.
        if let Some(base) = ai.state().worker() {
            self.production_base = base;
        }
        self.production = Some((trade, ai));
    }

    /// Build the smelter machine of `trade` — the chef, the dyer and the crusher,
    /// whose tables live in `crate::ai_work_02` and not in [`JobAi::machine`].
    fn start_craft(&mut self, trade: crate::ai_work_02::Trade) {
        let ai = crate::ai_work_02::WorkAi::new(trade);
        // The three machines start in `IDLE` (`WorkAi::new`): the reported state is
        // exact until the first tick, and the trade's own state after it.
        if let Some(base) = craft_base(ai.state()) {
            self.craft_base = base;
        }
        self.craft = Some((trade, ai));
    }

    /// Build the education machine of `trade` — the researcher and the teacher,
    /// whose tables live in `crate::ai_work_06` and not in [`JobAi::machine`].
    fn start_education(&mut self, trade: crate::ai_work_06::EducationTrade) {
        let ai = crate::ai_work_06::EduAi::new(trade);
        // Both machines start in `IDLE` (`EduAi::new`): the reported state is exact
        // until the first tick, and the trade's own state after it.
        if let Some(base) = ai.state().worker() {
            self.edu_base = base;
        }
        self.edu = Some((trade, ai));
    }

    /// Build the crafting machine of `trade` — the fletcher, the glassblower and the
    /// mechanic, whose tables live in `crate::ai_work_03` and not in
    /// [`JobAi::machine`].
    fn start_work03(&mut self, trade: crate::ai_work_03::Trade) {
        let ai = crate::ai_work_03::TradeAi::new(trade);
        // The three machines start in `IDLE` (`TradeAi::new`): the reported state is
        // exact until the first tick, and the trade's own state after it.
        if let Some(base) = work03_base(ai.state()) {
            self.work03_base = base;
        }
        self.work03 = Some((trade, ai));
    }

    /// Build the service machine of `trade` — the enchanter, the healer and the
    /// undertaker, whose tables live in `crate::ai_work_12` and not in
    /// [`JobAi::machine`].
    fn start_service(&mut self, trade: crate::ai_work_12::ServiceTrade) {
        let ai = crate::ai_work_12::ServiceAi::new(trade);
        // The three machines start in `Base(Idle)` (`ServiceAi::new`): the reported
        // state is exact until the first tick. After it the machine may be in a trade
        // state that `WorkerState` does not name, so the base stays `IDLE` until the
        // machine crosses a base state again.
        if let Some(base) = ai.state().worker() {
            self.service_base = base;
        }
        self.service = Some((trade, ai));
    }

    /// Build the herd machine of `trade` — the rabbit herder, the shepherd and the
    /// stablemaster, whose tables live in `crate::ai_work_10` and not in
    /// [`JobAi::machine`].
    fn start_herd(&mut self, trade: crate::ai_work_10::HerdTrade) {
        let ai = crate::ai_work_10::HerdAi::new(trade);
        // `HerdAi::new` starts in `Base(Decide)` (`AbstractEntityAIHerder.java:143`),
        // which `WorkerState` names; the reported state still starts at `INIT`, like
        // the saved citizen state, until the first tick reports the machine's base.
        self.herd_base = WorkerState::Init;
        self.herd = Some((trade, ai));
    }

    /// Build the guard machine of `trade` — the knight, the ranger, the marksman,
    /// the huscarl, the druid and the cavalryman, whose table lives in
    /// [`crate::entity_ai::guard`] and not in [`JobAi::machine`].
    ///
    /// `machine_for` starts in `Worker(IDLE)` (`guard::machine`), which
    /// `WorkerState` names; the reported state still starts at `INIT`, like the
    /// saved citizen state, until the first tick reports the machine's goal.
    fn start_guard(&mut self, trade: crate::entity_ai::Trade) {
        self.guard_base = WorkerState::Init;
        self.guard = Some((trade, crate::entity_ai::guard::machine_for(trade)));
    }

    /// Build the training machine of `trade` — the archer squire and the knight
    /// squire, whose tables live in [`crate::entity_ai::training`] and not in
    /// [`JobAi::machine`].
    ///
    /// `training::machine_for` starts in `Worker(IDLE)` (the academies'
    /// machines), which `WorkerState` names; the reported state still starts
    /// at `INIT`, like the saved citizen state, until the first tick reports
    /// the machine's goal.
    fn start_training(&mut self, trade: crate::entity_ai::Trade) {
        // `training::machine_for` answers `None` for the four guard trades,
        // whose tables are `entity_ai::guard`'s; those trades do not come
        // through this door (`Job::ArcherTraining`/`Job::CombatTraining` do).
        let Some(ai) = crate::entity_ai::training::machine_for(trade) else {
            return;
        };
        self.training_base = WorkerState::Init;
        self.training = Some((trade, ai));
    }

    /// Build the crafting machine of `trade` — the sawmill, the sifter and the
    /// smelter, whose tables live in `crate::ai_work_04` and not in
    /// [`JobAi::machine`].
    fn start_work04(&mut self, trade: crate::ai_work_04::Trade) {
        let ai = crate::ai_work_04::TradeAi::new(trade);
        // The three machines start in `IDLE` (`TradeAi::new`): the reported state is
        // exact until the first tick, and the trade's own state after it.
        if let Some(base) = ai.state() {
            self.work04_base = base;
        }
        self.work04 = Some((trade, ai));
    }

    /// Build the crafting machine of `trade` — the stonemason and the stone
    /// smeltery, whose tables live in `crate::ai_work_05` and not in
    /// [`JobAi::machine`].
    fn start_work05(&mut self, trade: crate::ai_work_05::Trade) {
        let ai = crate::ai_work_05::TradeAi::new(trade);
        // Both machines start in `IDLE` (`TradeAi::new`: the stonemason's bench
        // machine and the smeltery's `Base(Idle)`), which `WorkerState` names:
        // the reported state is exact until the first tick. `TradeAi` exposes no
        // `state()`, so this entry state is named here rather than read back.
        self.work05_base = WorkerState::Idle;
        self.work05 = Some((trade, ai));
    }

    /// Build the work machine of `trade` — the nether miner and the beekeeper,
    /// whose tables live in `crate::ai_work_07` and not in [`JobAi::machine`].
    fn start_work07(&mut self, trade: crate::ai_work_07::WorkTrade) {
        // `WorkAi::new` answers `None` for the composter, whose table is
        // `crate::ai::composter`'s over [`WorkerState`]; that trade does not come
        // through this door (`Job::Composter` is wired on its own module).
        let Some(ai) = crate::ai_work_07::WorkAi::new(trade) else {
            return;
        };
        // The profile follows the trade: `EntityAIWorkNether` dumps after one action
        // and picks up into `START_WORKING` (`EntityAIWorkNether.java:158-162`), the
        // beekeeper at its own threshold (`:118-122`).
        self.profile = trade.profile();
        // Both machines start in `Base(Idle)` (`WorkAi::half`), which `WorkerState`
        // names: the reported state is exact until the first tick, and the trade's
        // own state after it.
        if let Some(base) = ai.state().worker() {
            self.work07_base = base;
        }
        self.work07 = Some((trade, ai));
    }

    /// Build the concrete machine — the concrete mixer, whose table lives in
    /// `crate::ai_work_13` and not in [`JobAi::machine`].
    ///
    /// `ConcreteAi::new` starts in `Base(CRAFT)` (`ai_work_13`'s entry state),
    /// which `WorkerState` does not name; the reported state still starts at
    /// `INIT`, like the saved citizen state, until the first tick reports a
    /// base state the machine crosses ([`concrete_base`]).
    fn start_concrete(&mut self) {
        self.concrete_base = WorkerState::Init;
        self.concrete = Some(crate::ai_work_13::ConcreteAi::new());
    }

    /// Build the student machine — the student, whose table lives in
    /// `crate::ai_study` and not in [`JobAi::machine`].
    fn start_study(&mut self) {
        let ai = crate::ai_study::StudyAi::new();
        // `StudyAi::new` starts in `Base(IDLE)`: the reported state is exact
        // until the first tick. After it the machine may be in `STUDY`, which
        // `WorkerState` does not name, so the base stays `IDLE` until the
        // machine crosses a base state again
        // ([`crate::ai_study::StudyState::worker`]).
        if let Some(base) = ai.state().worker() {
            self.study_base = base;
        }
        self.study = Some(ai);
    }

    /// Build the pupil machine — the pupil, whose table lives in
    /// `crate::ai_work_05::PupilAi` and not in [`JobAi::machine`].
    fn start_pupil(&mut self) {
        let ai = crate::ai_work_05::PupilAi::new();
        // `PupilAi::new` starts in `Base(IDLE)` (`EntityAIWorkPupil.java:73`):
        // the reported state is exact until the first tick. After it the
        // machine may be in `STUDY` or `RECESS`, which `WorkerState` does not
        // name, so the base stays the last base state it crossed
        // ([`crate::ai_work_05::PupilState::worker`]).
        if let Some(base) = ai.state().worker() {
            self.pupil_base = base;
        }
        self.pupil = Some(ai);
    }

    /// Build the quarrier machine — the quarrier, whose table lives in
    /// `crate::quarrier` and not in [`JobAi::machine`].
    fn start_quarrier(&mut self) {
        let ai = crate::quarrier::QuarrierAi::new();
        // `QuarrierAi::new` starts in `Base(START_WORKING)` (`Trade::entry`):
        // the reported state is exact until the first tick, and the trade's
        // own state after it ([`crate::quarrier::QuarrierState::base`]).
        if let Some(base) = ai.state().base() {
            self.quarrier_base = base;
        }
        self.quarrier = Some(ai);
    }

    /// The overrides this trade applies ([`JobProfile`]).
    pub fn profile(&self) -> JobProfile {
        self.profile
    }

    /// A scene on `facts`, already carrying this trade's overrides — the pairing a
    /// caller must not get wrong: the machine is the trade's, so the profile must be
    /// too.
    pub fn scene(&self, facts: WorldFacts) -> Scene {
        Scene::with_profile(facts, self.profile)
    }

    /// The state the AI is in (`AbstractAISkeleton.getState`, `:120-126`).
    ///
    /// For an agricultural trade this is the last base state its machine occupied:
    /// the machine's own state may be `FARMER_HOE`, which [`WorkerState`] does not
    /// name. [`JobAi::agri_state`] gives the trade's own answer. The smelter trades
    /// answer the same way: the furnace states and `CRUSH` are not `WorkerState`s, so
    /// [`JobAi::craft_state`] gives the trade's own answer. The education trades
    /// answer the same way: `STUDY` and `TEACH` have no [`WorkerState`], see
    /// [`JobAi::edu_state`]. The three service trades answer the same way: their
    /// work states have no [`WorkerState`], see [`crate::ai_work_12::ServiceState`].
    /// The three herd trades answer the same way: their pen states have no
    /// [`WorkerState`], see [`crate::ai_work_10::HerdState`].
    /// The nether miner and the beekeeper answer the same way: their portal and
    /// harvest states have no [`WorkerState`], see
    /// [`crate::ai_work_07::WorkState`].
    /// The six guards answer the same way: `NO_TARGET`, `ATTACKING` and the five
    /// `GUARD_*` goals have no [`WorkerState`], see [`JobAi::guard_state`]. The
    /// two trainees answer the same way: `TRAINING_WANDER`, `COMBAT_TRAINING`
    /// and the academies' own goals have no [`WorkerState`], see
    /// [`JobAi::training_state`]. The
    /// sawmill, the sifter and the smelter answer the same way: `SIFT`,
    /// `BREAK_ORES`, the furnace states and the craft steps have no
    /// [`WorkerState`], so their last base state is kept here. The stonemason
    /// and the stone smeltery answer the same way: the craft steps and the
    /// furnace states have no [`WorkerState`], so their last base state is kept
    /// here. The concrete
    /// mixer answers the same way: `CRAFT`, `QUERY_ITEMS`, `GET_RECIPE` and
    /// the two mixing states have no [`WorkerState`], see
    /// [`JobAi::concrete_state`]. The student answers the same way: `STUDY`
    /// has no [`WorkerState`], see [`JobAi::study_state`]. The pupil answers
    /// the same way: `STUDY` and `RECESS` have no [`WorkerState`], so their
    /// last base state is kept here. The quarrier answers the same way: its
    /// three layer states have no [`WorkerState`] of their own and report as
    /// `BUILDING_STEP` ([`crate::quarrier::QuarrierState::base`]).
    pub fn state(&self) -> WorkerState {
        if self.work04.is_some() {
            return self.work04_base;
        }
        if self.work05.is_some() {
            return self.work05_base;
        }
        if self.guard.is_some() {
            return self.guard_base;
        }
        if self.training.is_some() {
            return self.training_base;
        }
        if self.concrete.is_some() {
            return self.concrete_base;
        }
        if self.study.is_some() {
            return self.study_base;
        }
        if self.pupil.is_some() {
            return self.pupil_base;
        }
        if self.quarrier.is_some() {
            return self.quarrier_base;
        }
        if self.work07.is_some() {
            return self.work07_base;
        }
        if self.herd.is_some() {
            return self.herd_base;
        }
        match (
            self.agri.as_ref(),
            self.gather.as_ref(),
            self.trade.as_ref(),
            self.work.as_ref(),
            self.work03.as_ref(),
            self.production.as_ref(),
            self.craft.as_ref(),
            self.edu.as_ref(),
            self.service.as_ref(),
        ) {
            (Some(_), _, _, _, _, _, _, _, _) => self.agri_base,
            (None, Some(_), _, _, _, _, _, _, _) => self.gather_base,
            (None, None, Some(_), _, _, _, _, _, _) => self.trade_base,
            (None, None, None, Some(_), _, _, _, _, _) => self.work_base,
            (None, None, None, None, Some(_), _, _, _, _) => self.work03_base,
            (None, None, None, None, None, Some(_), _, _, _) => self.production_base,
            (None, None, None, None, None, None, Some(_), _, _) => self.craft_base,
            (None, None, None, None, None, None, None, Some(_), _) => self.edu_base,
            (None, None, None, None, None, None, None, None, Some(_)) => self.service_base,
            (None, None, None, None, None, None, None, None, None) => self.machine.state(),
        }
    }

    /// The trade's own state for the three agricultural jobs — `crate::ai_work_08`'s
    /// vocabulary, which names `FARMER_HOE` and the florist's states.
    ///
    /// `None` for the composter and the builder: their state is [`JobAi::state`].
    pub fn agri_state(&self) -> Option<crate::ai_work_08::AgriState> {
        self.agri.as_ref().map(|(_, ai)| ai.state())
    }

    /// The trade's own state for the swineherder, the cook and the deliveryman —
    /// `crate::ai_work_11`'s [`crate::ai_work_11::TradeState`], which names the cook's
    /// two service states and the courier's errands.
    ///
    /// `None` for the other eleven jobs: their state is [`JobAi::state`].
    pub fn trade_state(&self) -> Option<crate::ai_work_11::TradeState> {
        self.trade.as_ref().map(|(_, ai)| ai.state())
    }

    /// The trade's own state for the alchemist, the baker and the blacksmith —
    /// `crate::ai_work_01`'s [`crate::ai_work_01::WorkState`], which names the
    /// brewing stand and furnace states.
    ///
    /// `None` for the other eleven jobs: their state is [`JobAi::state`].
    pub fn work_state(&self) -> Option<crate::ai_work_01::WorkState> {
        self.work.as_ref().map(|(_, ai)| ai.state())
    }

    /// The trade's own state for the fletcher, the glassblower and the mechanic —
    /// `crate::ai_work_03`'s [`crate::ai_work_03::TradeState`], which names the same
    /// seven crafter states plus the four furnace states.
    ///
    /// `None` for every other job: their state is [`JobAi::state`].
    pub fn work03_state(&self) -> Option<crate::ai_work_03::TradeState> {
        self.work03.as_ref().map(|(_, ai)| ai.state())
    }

    /// The trade's own state for the planter, the chicken herder and the cowboy —
    /// `crate::ai_work_09`'s [`crate::ai_work_09::WorkState`], which names the
    /// plantation states and the herder's breeding and butchering.
    ///
    /// `None` for the other eleven jobs: their state is [`JobAi::state`].
    pub fn production_state(&self) -> Option<crate::ai_work_09::WorkState> {
        self.production.as_ref().map(|(_, ai)| ai.state())
    }

    /// The trade's own state for the chef, the dyer and the crusher —
    /// `crate::ai_work_02`'s [`crate::ai_work_02::WorkState`], which names the four
    /// furnace states and `CRUSH`.
    ///
    /// `None` for the other fifteen jobs: their state is [`JobAi::state`].
    pub fn craft_state(&self) -> Option<crate::ai_work_02::WorkState> {
        self.craft.as_ref().map(|(_, ai)| ai.state())
    }

    /// The researcher's and the teacher's own state — `crate::ai_work_06`'s
    /// [`crate::ai_work_06::EduState`], which names `STUDY` and `TEACH`. `None` for
    /// the other seventeen jobs ([`JobAi::state`]).
    pub fn edu_state(&self) -> Option<crate::ai_work_06::EduState> {
        self.edu.as_ref().map(|(_, ai)| ai.state())
    }

    /// The rabbit herder's, the shepherd's and the stablemaster's own state —
    /// `crate::ai_work_10`'s [`crate::ai_work_10::HerdState`], which names the pen
    /// states. `None` for the other twenty-five jobs ([`JobAi::state`]).
    pub fn herd_state(&self) -> Option<crate::ai_work_10::HerdState> {
        self.herd.as_ref().map(|(_, ai)| ai.state())
    }

    /// The nether miner's and the beekeeper's own state —
    /// `crate::ai_work_07`'s [`crate::ai_work_07::WorkState`], which names the
    /// portal and harvest states. `None` for the other thirty-four jobs
    /// ([`JobAi::state`]).
    pub fn work07_state(&self) -> Option<crate::ai_work_07::WorkState> {
        self.work07.as_ref().map(|(_, ai)| ai.state())
    }

    /// The knight's, the ranger's, the marksman's, the huscarl's, the druid's
    /// and the cavalryman's own state — [`crate::entity_ai::GuardGoal`], which
    /// names `NO_TARGET`, `ATTACKING`, the five `GUARD_*` goals and the
    /// cavalryman's `FIND_MOUNT`/`FIND_STABLE`. `None` for every other job
    /// ([`JobAi::state`]).
    pub fn guard_state(&self) -> Option<crate::entity_ai::GuardGoal> {
        self.guard.as_ref().map(|(_, ai)| ai.state())
    }

    /// The archer squire's and the knight squire's own state —
    /// [`crate::entity_ai::TrainingGoal`], which names `TRAINING_WANDER`,
    /// `COMBAT_TRAINING` and the academies' own goals. `None` for every other
    /// job: their state is [`JobAi::state`].
    pub fn training_state(&self) -> Option<crate::entity_ai::TrainingGoal> {
        self.training.as_ref().map(|(_, ai)| ai.state())
    }

    /// The concrete mixer's own state — `crate::ai_work_13`'s
    /// [`crate::ai_work_13::ConcreteState`], which names `CRAFT` and the two
    /// mixing states. `None` for every other job: their state is
    /// [`JobAi::state`].
    pub fn concrete_state(&self) -> Option<crate::ai_work_13::ConcreteState> {
        self.concrete.as_ref().map(|ai| ai.state())
    }

    /// The student's own state — `crate::ai_study`'s
    /// [`crate::ai_study::StudyState`], which names `STUDY`. `None` for every
    /// other job: their state is [`JobAi::state`].
    pub fn study_state(&self) -> Option<crate::ai_study::StudyState> {
        self.study.as_ref().map(|ai| ai.state())
    }

    /// `AbstractAISkeleton.resetAI` (`:145-152`): back to `INIT`, and Java also
    /// clears the render metadata (an effect, not a decision).
    ///
    /// An agricultural machine resets to its own entry state, `IDLE`
    /// (`crate::ai_gather::GatherAi::new`, `crate::ai_work_08::FloristAi::new`).
    pub fn reset(&mut self) {
        self.machine.reset();
        if let Some((_, agri)) = self.agri.as_mut() {
            agri.reset();
        }
        self.agri_base = self
            .agri
            .as_ref()
            .and_then(|(_, agri)| agri.state().worker())
            .unwrap_or(self.agri_base);
        self.agri_scene = None;
        if let Some((_, gather)) = self.gather.as_mut() {
            gather.reset();
        }
        self.gather_base = self
            .gather
            .as_ref()
            .and_then(|(_, gather)| gather.state().worker())
            .unwrap_or(self.gather_base);
        if let Some((_, trade)) = self.trade.as_mut() {
            trade.reset();
        }
        self.trade_base = self
            .trade
            .as_ref()
            .and_then(|(_, trade)| trade.state().base())
            .unwrap_or(self.trade_base);
        let trade_facts = self.trade.as_ref().map(|(trade, _)| trade.job_facts());
        if let Some(job) = trade_facts {
            self.trade_scene = Some(crate::ai_work_11::Scene::new(WorldFacts::default(), job));
        }
        if let Some((_, work)) = self.work.as_mut() {
            work.reset();
        }
        self.work_base = self
            .work
            .as_ref()
            .and_then(|(_, work)| work_base(work.state()))
            .unwrap_or(self.work_base);
        let work_scene = self.work.as_ref().map(|(_, work)| work.scene());
        if let Some(scene) = work_scene {
            self.work_scene = Some(scene);
        }
        if let Some((_, production)) = self.production.as_mut() {
            production.reset();
        }
        self.production_base = self
            .production
            .as_ref()
            .and_then(|(_, production)| production.state().worker())
            .unwrap_or(self.production_base);
        if let Some((_, craft)) = self.craft.as_mut() {
            craft.reset();
        }
        self.craft_base = self
            .craft
            .as_ref()
            .and_then(|(_, craft)| craft_base(craft.state()))
            .unwrap_or(self.craft_base);
        if let Some((_, edu)) = self.edu.as_mut() {
            edu.reset();
        }
        self.edu_base = self
            .edu
            .as_ref()
            .and_then(|(_, edu)| edu.state().worker())
            .unwrap_or(self.edu_base);
        self.edu_scene = None;
        if let Some((_, work03)) = self.work03.as_mut() {
            work03.reset();
        }
        self.work03_base = self
            .work03
            .as_ref()
            .and_then(|(_, work03)| work03_base(work03.state()))
            .unwrap_or(self.work03_base);
        self.work03_scene = None;
        if let Some((_, service)) = self.service.as_mut() {
            service.reset();
        }
        self.service_scene = None;
        self.service_memory = crate::ai_work_12::ServiceMemory::default();
        self.service_base = self
            .service
            .as_ref()
            .and_then(|(_, service)| service.state().worker())
            .unwrap_or(self.service_base);
        if let Some((_, herd)) = self.herd.as_mut() {
            herd.reset();
        }
        self.herd_base = self
            .herd
            .as_ref()
            .and_then(|(_, herd)| herd.state().base())
            .unwrap_or(self.herd_base);
        if let Some((_, work07)) = self.work07.as_mut() {
            work07.reset();
        }
        self.work07_base = self
            .work07
            .as_ref()
            .and_then(|(_, work07)| work07.state().worker())
            .unwrap_or(self.work07_base);
        if let Some((_, guard)) = self.guard.as_mut() {
            guard.reset();
        }
        self.guard_base = self
            .guard
            .as_ref()
            .and_then(|(_, guard)| match guard.state() {
                crate::entity_ai::GuardGoal::Worker(state) => Some(state),
                _ => None,
            })
            .unwrap_or(self.guard_base);
        if let Some((_, training)) = self.training.as_mut() {
            training.reset();
        }
        self.training_base = self
            .training
            .as_ref()
            .and_then(|(_, training)| match training.state() {
                crate::entity_ai::TrainingGoal::Worker(state) => Some(state),
                _ => None,
            })
            .unwrap_or(self.training_base);
        if let Some((_, work04)) = self.work04.as_mut() {
            work04.reset();
        }
        self.work04_base = self
            .work04
            .as_ref()
            .and_then(|(_, work04)| work04.state())
            .unwrap_or(self.work04_base);
        if let Some((trade, ai)) = self.work05.as_mut() {
            // `TradeAi` has no `reset()`: rebuilding it is the way back to its
            // entry state, `IDLE` for both stone trades (see `start_work05`).
            *ai = crate::ai_work_05::TradeAi::new(*trade);
            self.work05_base = WorkerState::Idle;
        }
        if let Some(ai) = self.concrete.as_mut() {
            ai.reset();
        }
        if self.concrete.is_some() {
            // The entry state is `CRAFT`, which [`WorkerState`] does not name,
            // so a reset reports `INIT` again, exactly as `start_concrete`
            // left it — the entry state has no base to fall back on.
            self.concrete_base = self
                .concrete
                .as_ref()
                .and_then(|ai| concrete_base(ai.state()))
                .unwrap_or(WorkerState::Init);
        }
        if let Some(ai) = self.study.as_mut() {
            ai.reset();
        }
        self.study_memory = crate::ai_study::StudyMemory::default();
        self.study_base = self
            .study
            .as_ref()
            .and_then(|ai| ai.state().worker())
            .unwrap_or(self.study_base);
        if let Some(ai) = self.pupil.as_mut() {
            ai.reset();
        }
        self.pupil_memory = crate::ai_work_05::PupilMemory::default();
        self.pupil_base = self
            .pupil
            .as_ref()
            .and_then(|ai| ai.state().worker())
            .unwrap_or(self.pupil_base);
        if let Some(ai) = self.quarrier.as_mut() {
            ai.reset();
        }
        self.quarrier_base = self
            .quarrier
            .as_ref()
            .and_then(|ai| ai.state().base())
            .unwrap_or(self.quarrier_base);
    }

    /// One AI tick (`AbstractAISkeleton.tick`, `:63-66` → `TickRateStateMachine.tick`).
    ///
    /// The refusal is cleared first, so [`Outcome::why_not`] only ever answers about
    /// this tick.
    ///
    /// A trap is not silent: `BasicStateMachine.transitionToNext` reports it through
    /// `onException` **before** resetting (`:220-229`), and
    /// `AbstractEntityAIBasic.onException` (`:353-390`) turns that into a pause —
    /// `delay = EXCEPTION_TIMEOUT * exceptionTimer`, the same delay pushed onto the
    /// transition that led there, then `exceptionTimer *= 2`. So the second trap waits
    /// twice as long, which is what stops a broken AI from spinning every tick.
    ///
    /// **An agricultural trade ticks its own kept scene.** The branch keeps its
    /// scene on `JobAi` (`agri_scene`): its world facts are refreshed from the
    /// caller's scene on every tick, but its trade facts and its memory — the
    /// florist's picked flower, the farmer's delay — carry over, as Java keeps
    /// them on the AI entity. One tick follows, with the arrival and the walk
    /// target measured on the refreshed scene (`measured_answers`/`walk_target`,
    /// T-0312/T-0313); the experience the tick produced (the farmer's harvest
    /// written into its scene
    /// memory, the florist's `Harvest` work) is added to the common scene's, by
    /// [`credit_agri_experience`], and the tick's `AgriWork` orders themselves
    /// are buffered on `JobAi` for [`JobAi::take_agri_works`] — this tick
    /// executes none of them. [`Outcome`] reports the base state
    /// ([`JobAi::state`]) and carries neither the agri transition nor the agri
    /// refusal — a caller that needs those asks [`JobAi::tick_agri`] with a scene it
    /// owns. `JobProfile` stays `BASE`: `crate::ai_work_08` keeps its own thresholds
    /// (`cycle::threshold`) rather than a second `JobProfile`.
    ///
    /// **A `crate::ai_work_11` trade ticks its own kept scene.** The swineherder, the
    /// cook and the deliveryman keep their scene on `JobAi` (`trade_scene`): its world
    /// facts are refreshed from the caller's scene on every tick, but its trade facts
    /// and its memory — the cook's serving queues among them — carry over, as Java
    /// keeps them on the AI entity. One tick with no world answers follows; the trade
    /// scene's own experience and the tick's [`crate::ai_work_11::Effect::xp`] (the
    /// cook's service payment, `EntityAIWorkCook.java:244`, `:301`) are added to the
    /// common scene's, so the cook and the deliveryman are paid where Java pays them.
    /// [`Outcome`] reports the base state ([`JobAi::state`]) and carries neither the
    /// trade's transition nor its refusal — a caller that needs those asks
    /// [`JobAi::tick_trade`] with a scene it owns.
    ///
    /// **An `crate::ai_work_01` trade ticks its own kept scene.** The alchemist, the
    /// baker and the blacksmith keep their scene on `JobAi` (`work_scene`): its
    /// memory and its trade facts carry over between ticks, as Java keeps them on
    /// the AI entity (`walkTo`, `EntityAIWorkAlchemist.java:91`). One tick follows;
    /// the trade scene's own experience — `BASE_XP_GAIN` per potion slot extracted
    /// (`EntityAIWorkAlchemist.java:842`) — is added to the common scene's.
    /// [`Outcome`] reports the base state ([`JobAi::state`]) and carries neither the
    /// trade's transition nor its refusal — a caller that needs those asks
    /// [`JobAi::tick_work`] with a scene it owns.
    ///
    /// **An `crate::ai_work_09` trade ticks the same way.** The planter, the chicken
    /// herder and the cowboy get the module's default scene (`WorkAi::scene`) and one
    /// tick with no world answers; [`Outcome`] reports the base state
    /// ([`JobAi::state`]) and carries neither the trade's transition nor its refusal —
    /// a caller that needs those asks [`JobAi::tick_production`] with a scene it owns.
    ///
    /// **An `crate::ai_work_02` trade ticks the same way.** The chef, the dyer and the
    /// crusher get the module's default scene on the trade's own facts
    /// (`Scene::new(trade.job_facts())`) and one tick; [`Outcome`] reports the base
    /// state ([`JobAi::state`]) and carries neither the trade's transition nor its
    /// refusal.
    ///
    /// **An `crate::ai_work_06` trade ticks its own kept scene.** The researcher
    /// and the teacher keep their scene on `JobAi` (`edu_scene`): its world facts
    /// are refreshed from the caller's scene on every tick, but its trade facts
    /// and its memory carry over, as Java keeps them on the AI entity. One tick
    /// follows; the tick's own experience — the teacher's share of a lesson, a
    /// study pass's — is added to the common scene's by
    /// [`credit_edu_experience`], and the pupil's share is not (it is the pupil's
    /// own gain). [`Outcome`] reports the base state and carries neither
    /// transition nor refusal.
    ///
    /// **An `crate::ai_work_03` trade ticks its own kept scene.** The fletcher,
    /// the glassblower and the mechanic keep their scene on `JobAi`
    /// (`work03_scene`): its memory and furnace facts carry over between ticks,
    /// as Java keeps them on the AI entity, while its eleven citizen levels are
    /// refreshed from the common scene (`TradeAi::scene_from`, T-0262) — the
    /// level the furnace cap reads (`AbstractEntityAIRequestSmelter.java:675`).
    /// One tick follows; [`Outcome`] reports the base state and carries neither
    /// transition nor refusal.
    ///
    /// **An `crate::ai_work_12` trade ticks its own kept scene.** The enchanter, the
    /// healer and the undertaker keep their scene on `JobAi` (`service_scene`):
    /// its world facts are refreshed from the caller's scene on every tick, but
    /// its trade facts and memory carry over, as Java keeps them on the AI
    /// entity. The tick's [`crate::ai_work_12::Effect::xp`] values are added to
    /// the common scene's, so the healer and the enchanter are paid where Java
    /// pays them; [`Outcome`] reports the base state ([`JobAi::state`]) and
    /// carries neither the trade's transition nor its refusal.
    ///
    /// **An `crate::ai_gather` trade ticks the same way.** The lumberjack and the
    /// miner get the module's default scene (`GatherAi::scene`) on the facts the
    /// caller passed and one tick; [`Outcome`] reports the base state and carries
    /// neither the trade's transition nor its refusal.
    ///
    /// **An `crate::ai_work_10` trade ticks the same way.** The rabbit herder, the
    /// shepherd and the stablemaster get the module's default scene
    /// (`HerdAi::scene`) on the facts the caller passed and one tick; [`Outcome`]
    /// reports the base state and carries neither the trade's transition nor its
    /// refusal.
    ///
    /// **An `crate::ai_work_07` trade ticks the same way.** The nether miner and the
    /// beekeeper get the module's default scene (`WorkAi::scene`) on the facts the
    /// caller passed and one tick; [`Outcome`] reports the base state and carries
    /// neither the trade's transition nor its refusal.
    ///
    /// **A guard ticks the same way.** The knight, the ranger, the marksman and the
    /// huscarl get `GuardAi::scene_from(scene.facts)` — the citizen's position, its
    /// hut and its tool, which `WorldFacts` carries, with `GuardFacts`' defaults for
    /// the rest — and one tick; [`Outcome`] reports the last goal [`WorkerState`]
    /// names and carries neither the guard's transition nor its refusal.
    ///
    /// **A trainee ticks the same way.** The archer squire and the knight squire
    /// get `TrainingAi::scene_from(scene.facts)` — the citizen's position and its
    /// tool, which `WorldFacts` carries, with `TrainingFacts`' defaults for the
    /// rest — and one tick; [`Outcome`] reports the last goal [`WorkerState`]
    /// names and carries neither the academy's transition nor its refusal.
    ///
    /// **An `crate::ai_work_04` trade ticks on its own facts.** The sawmill, the
    /// sifter and the smelter get the `JobFacts` variant the caller's `WorldFacts`
    /// carries (`scene.facts.job`) and one tick; [`Outcome`] reports the base state
    /// and carries neither transition nor refusal. A scene whose `job` is
    /// `Unported` — or another trade's variant — ticks the module's defaults,
    /// exactly what the door answered before the wiring.
    ///
    /// **An `crate::ai_work_05` trade ticks the same way.** The stonemason and
    /// the stone smeltery get the module's default facts (`TradeAi::tick` builds
    /// its own scene, no `JobFacts` variant carries theirs yet) and one tick;
    /// [`Outcome`] reports the base state and carries neither transition nor
    /// refusal.
    ///
    /// **An `crate::ai_work_13` trade ticks the same way.** The concrete mixer
    /// gets `ConcreteAi::scene_from_world(scene.facts)` — the facts
    /// `WorldFacts` already carries (its building, its arrival, its walk, its
    /// actions done, its primary-skill level), with `ConcreteFacts`' defaults
    /// for the rest (the hut's water positions, the recipe, the powder slots,
    /// which `WorldFacts` does not carry) — and one tick; [`Outcome`]
    /// reports the base state and carries neither transition nor refusal.
    ///
    /// **An `crate::ai_study` trade ticks the same way.** The student gets the
    /// module's default scene on the facts the caller passed (`StudyAi::scene`)
    /// and one tick; [`Outcome`] reports the base state and carries neither
    /// transition nor refusal.
    ///
    /// **A pupil ticks the same way.** It gets a default pupil scene
    /// (`PupilScene::new` on the default facts) on the facts the caller
    /// passed, its arrival at the school measured on those facts
    /// ([`crate::ai_work_05::facts::PupilScene::measure_at_building`]),
    /// and one tick; its `PupilAsk` orders are buffered for
    /// [`JobAi::take_pupil_asks`]. [`Outcome`] reports the last base state,
    /// which does not move while the machine stands in `STUDY` or `RECESS`.
    ///
    /// **A quarrier ticks the same way.** It gets
    /// `QuarrierAi::scene_from_world(scene.facts)` — the miner hut position
    /// `WorldFacts` already carries (`building.getPosition()`, the shaft work
    /// order's `claimedBy`), with `QuarrierFacts`' defaults for the rest (the
    /// quarry itself, the shaft work order and the block to mine, which
    /// `WorldFacts` does not carry) — and one tick; [`Outcome`] reports the base
    /// state (`BUILDING_STEP` for a layer state) and carries neither transition
    /// nor refusal.
    pub fn tick(&mut self, scene: &mut Scene) -> Outcome {
        if let Some((_, ai)) = self.herd.as_mut() {
            let mut herd_scene = ai.scene(scene.facts.clone());
            let outcome = ai.tick(&mut herd_scene);
            scene.experience += herd_scene.experience;
            if let Some(base) = outcome.state.base() {
                self.herd_base = base;
            }
            return Outcome {
                state: self.herd_base,
                fired: None,
                refusal: None,
                effects: Vec::new(),
            };
        }
        if let Some((trade, agri)) = self.agri.as_mut() {
            // The scene is kept on `JobAi`: only its world facts are refreshed from
            // the common scene — its trade facts and memory carry over between ticks
            // (the florist's `harvestPosition`, `EntityAIWorkFlorist.java:106`).
            let mut agri_scene = match self.agri_scene.take() {
                Some(kept) => kept,
                None => trade.scene(scene.facts.clone()),
            };
            match &mut agri_scene {
                crate::ai_work_08::AgriScene::Gather(gather) => {
                    gather.facts = scene.facts.clone();
                }
                crate::ai_work_08::AgriScene::Florist(florist) => {
                    florist.world = scene.facts.clone();
                }
            }
            // The florist's target is pushed to the common scene before the tick,
            // measured on the state the machine is in: `play_memory_orders`
            // (`src/wire_tick/citizen.rs:1506`) walks the citizen to `walk_to`
            // after the machine pass, and a cleared target (`None` included) must
            // stop being pushed. The arrival is measured the same way (T-0312),
            // instead of the all-false default that refused `NotAtTarget` forever.
            let state = agri.state();
            scene.memory.walk_to =
                crate::ai_work_08::facts::walk_target(state, &agri_scene);
            let answers =
                crate::ai_work_08::facts::measured_answers(state, &agri_scene);
            let outcome = agri.tick(&mut agri_scene, answers);
            credit_agri_experience(scene, &mut agri_scene, &outcome);
            // The tick's orders are kept, not executed here: the credit above
            // has just read them (the florist's `Harvest` experience is paid
            // there, once), and the caller that owns a world drains them with
            // [`JobAi::take_agri_works`] — the same patron as `service_heals`.
            self.agri_works.extend(outcome.works);
            self.agri_scene = Some(agri_scene);
            if let Some(base) = outcome.state.worker() {
                self.agri_base = base;
            }
            return Outcome {
                state: self.agri_base,
                fired: None,
                refusal: None,
                effects: Vec::new(),
            };
        }
        if let Some((_, ai)) = self.gather.as_mut() {
            let mut gather_scene = ai.scene(scene.facts.clone());
            let outcome = ai.tick(&mut gather_scene);
            scene.experience += gather_scene.memory.lumberjack.experience;
            scene.experience += gather_scene.memory.farmer.experience;
            if let Some(base) = outcome.state.worker() {
                self.gather_base = base;
            }
            return Outcome {
                state: self.gather_base,
                fired: None,
                refusal: None,
                effects: Vec::new(),
            };
        }
        if let Some((_, ai)) = self.trade.as_mut() {
            // The scene is kept on `JobAi`: only its world facts are refreshed from
            // the common scene — its trade facts and memory carry over between ticks
            // (the cook's serving queues, `EntityAIWorkCook.java:74`, `:79`).
            let mut trade_scene = match self.trade_scene.take() {
                Some(kept) => kept,
                None => ai.scene(WorldFacts::default()),
            };
            trade_scene.facts = scene.facts.clone();
            let outcome = ai.tick(&mut trade_scene);
            // The courier writes its experience into its scene
            // (`EntityAIWorkDeliveryman.java:186`, `:461`); the cook carries its
            // payment on the tick's effect instead (`EntityAIWorkCook.java:244`,
            // `:301`). The two never overlap on one tick, so both land here.
            scene.experience += trade_scene.experience;
            trade_scene.experience = 0.0;
            if let Some(effect) = outcome.effect {
                scene.experience += effect.xp();
            }
            self.trade_scene = Some(trade_scene);
            if let Some(base) = outcome.state.base() {
                self.trade_base = base;
            }
            return Outcome {
                state: self.trade_base,
                fired: None,
                refusal: None,
                effects: Vec::new(),
            };
        }
        if let Some((trade, ai)) = self.work.as_mut() {
            // The scene is kept on `JobAi`: its memory and trade facts carry over
            // between ticks (`walkTo`, `EntityAIWorkAlchemist.java:91`).
            let mut work_scene = match self.work_scene.take() {
                Some(kept) => kept,
                None => ai.scene_with_levels(&scene.facts.worker.skill_levels),
            };
            // Only the two trade skills are refreshed from this tick's citizen
            // levels: the kept scene (its memory included) is mutated in place,
            // never rebuilt, so a level gained between ticks is seen on the next.
            refresh_work_skills(&mut work_scene, *trade, &scene.facts.worker.skill_levels);
            let outcome = ai.tick(&mut work_scene);
            // `addExperience(BASE_XP_GAIN)` per potion slot extracted
            // (`EntityAIWorkAlchemist.java:842`), written into the trade scene's
            // memory by the extraction action.
            scene.experience += work_scene.memory.experience;
            work_scene.memory.experience = 0.0;
            self.work_scene = Some(work_scene);
            if let Some(base) = work_base(outcome.state) {
                self.work_base = base;
            }
            return Outcome {
                state: self.work_base,
                fired: None,
                refusal: None,
                effects: Vec::new(),
            };
        }
        if let Some((_, ai)) = self.work03.as_mut() {
            // The scene is kept on `JobAi`: its memory and furnace facts carry
            // over between ticks, as Java keeps them on the AI entity; only the
            // eleven citizen levels are refreshed from this tick's facts — the
            // scene is built by `scene_from` on the first tick (T-0262) and its
            // skills are rewritten every tick, so a level gained or lost
            // between ticks is the one the furnace cap reads (`:675`).
            let mut work03_scene = match self.work03_scene.take() {
                Some(kept) => kept,
                None => ai.scene_from(scene.facts.clone()),
            };
            work03_scene.skills =
                crate::ai_work_03::Skills::from_levels(scene.facts.worker.skill_levels);
            let outcome = ai.tick(&mut work03_scene);
            self.work03_scene = Some(work03_scene);
            if let Some(base) = work03_base(outcome.state) {
                self.work03_base = base;
            }
            return Outcome {
                state: self.work03_base,
                fired: None,
                refusal: None,
                effects: Vec::new(),
            };
        }
        if let Some((_, ai)) = self.edu.as_mut() {
            // The scene is kept on `JobAi`: only its world facts are refreshed from
            // the common scene — its trade facts and memory carry over between ticks
            // (the teacher's sitting timer, `EntityAIWorkTeacher.java:133-143`).
            let mut edu_scene = match self.edu_scene.take() {
                Some(kept) => kept,
                None => ai.scene(scene.facts.clone()),
            };
            edu_scene.facts = scene.facts.clone();
            let outcome = ai.tick(&mut edu_scene);
            credit_edu_experience(scene, &outcome);
            self.edu_scene = Some(edu_scene);
            if let Some(base) = outcome.state.worker() {
                self.edu_base = base;
            }
            return Outcome {
                state: self.edu_base,
                fired: None,
                refusal: None,
                effects: Vec::new(),
            };
        }
        if let Some((_, ai)) = self.production.as_mut() {
            let mut production_scene = ai.scene(scene.facts.clone());
            let outcome = ai.tick(&mut production_scene);
            scene.experience += production_scene.memory.experience;
            if let Some(base) = outcome.state.worker() {
                self.production_base = base;
            }
            return Outcome {
                state: self.production_base,
                fired: None,
                refusal: None,
                effects: Vec::new(),
            };
        }
        if let Some((trade, ai)) = self.craft.as_mut() {
            let mut craft_scene = crate::ai_work_02::Scene::new(
                trade.job_facts_with_levels(&scene.facts.worker.skill_levels),
            );
            let outcome = ai.tick(&mut craft_scene);
            scene.experience += craft_scene.memory.experience;
            if let Some(base) = craft_base(outcome.state) {
                self.craft_base = base;
            }
            return Outcome {
                state: self.craft_base,
                fired: None,
                refusal: None,
                effects: Vec::new(),
            };
        }
        if let Some(service_outcome) = self.tick_service_branch(scene) {
            return Outcome {
                state: self.service_base,
                fired: None,
                refusal: None,
                effects: service_outcome.effects,
            };
        }
        if let Some((_, ai)) = self.work07.as_mut() {
            let mut work07_scene = ai.scene(scene.facts.clone());
            let outcome = ai.tick(&mut work07_scene);
            scene.experience += work07_scene.memory.experience;
            if let Some(base) = outcome.state.worker() {
                self.work07_base = base;
            }
            return Outcome {
                state: self.work07_base,
                fired: None,
                refusal: None,
                effects: Vec::new(),
            };
        }
        if let Some((_, ai)) = self.work04.as_mut() {
            // The sifter's and smelter's scenes are ticked on a scene owned
            // here, so their experience climbs to the common scene. The sawmill
            // goes through `tick_with` (T-0368): its door applies
            // `finalizeCraftingTask`'s experience
            // (`AbstractEntityAICrafting.java:643`) to the returned scene, summed
            // below like its sister branches.
            match ai.trade() {
                crate::ai_work_04::Trade::Sifter => {
                    let mut sift = match &scene.facts.job {
                        super::facts::JobFacts::Sifter(sift) => sift.clone(),
                        _ => crate::ai_work_04::facts::SiftFacts::default(),
                    };
                    // The sieve speed reads the citizen's secondary skill
                    // (`EntityAIWorkSifter.java:188`) on this tick's eleven
                    // levels, through the trade's own constructor
                    // (`Trade::job_facts_with_levels`, T-0271) — only that
                    // level is taken from it, the carried facts above keep
                    // the caller's observations. A carried job of another
                    // trade keeps the default facts, with the same level.
                    if let super::facts::JobFacts::Sifter(with_levels) = ai
                        .trade()
                        .job_facts_with_levels(&scene.facts.worker.skill_levels)
                    {
                        sift.secondary_skill_level = with_levels.secondary_skill_level;
                    }
                    let mut work04_scene = crate::ai_work_04::facts::Scene::new(sift);
                    if let Some(machine) = ai.sifter() {
                        let _ = machine.tick(&mut work04_scene);
                    }
                    scene.experience += work04_scene.experience;
                    self.work04_sift_scene = Some(work04_scene);
                }
                crate::ai_work_04::Trade::Smelter => {
                    let mut smelt = match &scene.facts.job {
                        super::facts::JobFacts::Smelter(smelt) => smelt.clone(),
                        _ => crate::ai_work_04::facts::SmelterFacts::default(),
                    };
                    // Same reading for the furnace acceleration, which reads
                    // the primary skill (`AbstractEntityAIUsesFurnace.java:285`,
                    // the class `EntityAIWorkSmelter` extends):
                    // the level comes from `Trade::job_facts_with_levels`
                    // (T-0271) on this tick's levels, the rest of the carried
                    // facts (or the empty default, no furnace invented) stands.
                    if let super::facts::JobFacts::Smelter(with_levels) = ai
                        .trade()
                        .job_facts_with_levels(&scene.facts.worker.skill_levels)
                    {
                        smelt.primary_skill_level = with_levels.primary_skill_level;
                    }
                    let mut work04_scene = crate::ai_work_04::facts::Scene::new(smelt);
                    if let Some(machine) = ai.smelter() {
                        let _ = machine.tick(&mut work04_scene);
                    }
                    scene.experience += work04_scene.experience;
                    self.work04_smelt_scene = Some(work04_scene);
                }
                crate::ai_work_04::Trade::Sawmill => {
                    if let Some(tick) = ai.tick_with(&scene.facts.job) {
                        scene.experience += tick.experience();
                    }
                }
            }
            if let Some(base) = ai.state() {
                self.work04_base = base;
            }
            return Outcome {
                state: self.work04_base,
                fired: None,
                refusal: None,
                effects: Vec::new(),
            };
        }
        if let Some((_, ai)) = self.work05.as_mut() {
            // T-0311 : `tick_with` rend la scène du tick au lieu de la jeter ;
            // l'expérience du fondeur s'y lit, comme dans les branches
            // `gather` et `production`. L'état de base suit, via `state()`.
            if let Some(tick) = ai.tick_with(&scene.facts) {
                scene.experience += tick.experience();
            }
            if let Some(base) = ai.state() {
                self.work05_base = base;
            }
            return Outcome {
                state: self.work05_base,
                fired: None,
                refusal: None,
                effects: Vec::new(),
            };
        }
        if let Some((_, ai)) = self.guard.as_mut() {
            let mut guard_scene = ai.scene_from(&scene.facts);
            ai.tick(&mut guard_scene);
            scene.experience += guard_scene.experience;
            if let crate::entity_ai::GuardGoal::Worker(base) = ai.state() {
                self.guard_base = base;
            }
            return Outcome {
                state: self.guard_base,
                fired: None,
                refusal: None,
                effects: Vec::new(),
            };
        }
        if let Some((_, ai)) = self.training.as_mut() {
            let mut training_scene = ai.scene_from(&scene.facts);
            ai.tick(&mut training_scene);
            scene.experience += training_scene.experience;
            if let crate::entity_ai::TrainingGoal::Worker(base) = ai.state() {
                self.training_base = base;
            }
            return Outcome {
                state: self.training_base,
                fired: None,
                refusal: None,
                effects: Vec::new(),
            };
        }
        if let Some(ai) = self.concrete.as_mut() {
            let mut concrete_scene = ai.scene_from_world(&scene.facts);
            let outcome = ai.tick(&mut concrete_scene);
            if let Some(base) = concrete_base(outcome.state) {
                self.concrete_base = base;
            }
            return Outcome {
                state: self.concrete_base,
                fired: None,
                refusal: None,
                effects: Vec::new(),
            };
        }
        if let Some(ai) = self.study.as_mut() {
            let mut study_scene = ai.scene(scene.facts.clone());
            // A rebuilt table starts with no kept scene: seed from the carried
            // memory so the walk budget survives the rebuild (see
            // [`JobAi::set_study_memory`]).
            study_scene.memory = self.study_memory;
            let outcome = ai.tick(&mut study_scene);
            self.study_memory = study_scene.memory;
            if let Some(base) = outcome.state.worker() {
                self.study_base = base;
            }
            return Outcome {
                state: self.study_base,
                fired: None,
                refusal: None,
                effects: Vec::new(),
            };
        }
        if let Some(ai) = self.pupil.as_mut() {
            let mut pupil_scene =
                crate::ai_work_05::PupilScene::new(crate::ai_work_05::PupilFacts::default());
            pupil_scene.world = scene.facts.clone();
            // A rebuilt scene starts on the default memory: seed from the
            // carried memory so the seat and the lesson's seconds survive the
            // rebuild (see [`JobAi::set_pupil_memory`]).
            pupil_scene.memory = self.pupil_memory;
            // Arrival at the school is measured on the scene's world
            // every tick — not left at the default `true`, which let
            // the pupil study from anywhere in the colony: far from
            // its school it now refuses `NotAtBuilding` and asks to
            // walk there (`WalkToBuilding`, buffered below for the
            // caller that owns a host).
            pupil_scene.measure_at_building();
            let outcome = ai.tick(&mut pupil_scene);
            self.pupil_asks.extend(pupil_scene.asks.iter().copied());
            self.pupil_memory = pupil_scene.memory;
            if let Some(base) = outcome.state.worker() {
                self.pupil_base = base;
            }
            return Outcome {
                state: self.pupil_base,
                fired: None,
                refusal: None,
                effects: Vec::new(),
            };
        }
        if let Some(ai) = self.quarrier.as_mut() {
            let mut quarrier_scene = ai.scene_from_world(&scene.facts);
            let outcome = ai.tick(&mut quarrier_scene);
            if let Some(base) = outcome.state.base() {
                self.quarrier_base = base;
            }
            return Outcome {
                state: self.quarrier_base,
                fired: None,
                refusal: None,
                effects: Vec::new(),
            };
        }
        scene.memory.refusal = None;
        let fired = self.machine.tick(scene);
        if matches!(fired, Some(trace) if trace.reset) {
            self.on_exception(scene);
        }
        Outcome {
            state: self.machine.state(),
            fired,
            refusal: scene.memory.refusal,
            effects: Vec::new(),
        }
    }

    /// The `ai_work_12` branch of [`JobAi::tick`], keeping its outcome: the
    /// kept scene (or a fresh one, with the caller's hand-in
    /// [`JobAi::set_service_players`] applied), the carried-memory seeding,
    /// the effect xp and the books — everything the branch did inline before
    /// [`JobAi::tick_service`] needed the outcome it used to discard.
    ///
    /// `None` for every job that is not a service trade.
    fn tick_service_branch(
        &mut self,
        scene: &mut Scene,
    ) -> Option<crate::ai_work_12::ServiceOutcome> {
        let (_, ai) = self.service.as_mut()?;
        // The scene is kept on `JobAi`: only its world facts are refreshed
        // from the common scene — its trade facts and memory carry over
        // between ticks (the healer's current patient,
        // `EntityAIWorkHealer.java:118-215`).
        let mut service_scene = match self.service_scene.take() {
            Some(mut kept) => {
                // The caller's injured players (`set_service_players`),
                // when handed in: they replace the kept scene's list —
                // a player who left the hut's reach is no longer healed.
                if let Some(players) = self.service_players.take() {
                    if let crate::ai_work_12::ServiceJob::Healer(facts) = &mut kept.job {
                        facts.players = players;
                    }
                }
                kept
            }
            None => match self.service_players.take() {
                Some(players) => ai.scene_with_players(scene.facts.clone(), players),
                None => ai.scene(scene.facts.clone()),
            },
        };
        service_scene.facts = scene.facts.clone();
        // A rebuilt table starts with no kept scene (or a caller's fresh
        // memory): seed from the carried memory so the trade's own memory —
        // the healer's current patient — survives the rebuild.
        service_scene.memory = self.service_memory;
        let outcome = ai.tick(&mut service_scene);
        // Java pays on the effect: the enchanter's `Drained`
        // (`EntityAIWorkEnchanter.java:88`, paid at `:427`), the healer's
        // `Treated` (`EntityAIWorkHealer.java:336`, `:379`, `:433`) and
        // `HealedPlayer`/`HealedRemote` (`:464`, `:501`).
        // `Effect::xp()` deliberately excludes `Dug` (`mod.rs:509-514`):
        // its xp is Strength skill experience from
        // `addXpToSkill(getPrimarySkill(), XP_PER_DIG, ...)`
        // (`EntityAIWorkUndertaker.java:270`), not trade experience.
        for effect in &outcome.effects {
            scene.experience += effect.xp();
            // Beyond the xp, three effects have a home on this scene or in
            // the two books kept above: the enchanter's counted action
            // (`incrementActionsDoneAndDecSaturation`,
            // `EntityAIWorkEnchanter.java:281`, `:445`) climbs the common
            // counter `inventory_needs_dump` reads (`base.rs`, `:413`), the
            // healer's file effects land in the patient book, and the
            // enchanter's station effects in the station book. An effect
            // neither book accepts keeps its `xp()` and nothing else.
            if let crate::ai_work_12::Effect::ActionsDone { count } = effect {
                scene.facts.inventory.actions_done += count;
            }
            // `HealedPlayer` (`player.heal(amount)`, `:463`) has no home on
            // this scene or in the books: it is collected for the caller
            // that owns a host to play after the tick
            // ([`JobAi::take_service_heals`]).
            if let crate::ai_work_12::Effect::HealedPlayer { player, amount, .. } = effect {
                self.service_heals.push((*player, *amount));
            }
            // `Dug` (`addXpToSkill(getPrimarySkill(), XP_PER_DIG, ...)`,
            // `EntityAIWorkUndertaker.java:270`): skill xp, not trade xp —
            // `Effect::xp()` above already left it out of
            // `scene.experience`. Collected for the caller that owns the
            // skills sheet ([`JobAi::take_service_skill_xp`]); the primary
            // skill is read from this job's employment row (`skills_of`).
            if let crate::ai_work_12::Effect::Dug { xp, .. } = effect {
                if let Ok((skill, _)) = crate::jobs::kinds::skills_of(self.job) {
                    self.service_skill_xp.push((skill, *xp));
                }
            }
            self.patient_book.apply(effect);
            self.station_book.apply(effect);
        }
        // Read the tick's memory back into the carry before storing the
        // scene, so a rebuilt table (which drops the scene with it) resumes
        // from what this passage left.
        self.service_memory = service_scene.memory;
        self.service_scene = Some(service_scene);
        if let Some(base) = outcome.state.worker() {
            self.service_base = base;
        }
        Some(outcome)
    }

    /// The module's default scene for this trade, on `facts` — the pairing
    /// [`JobAi::tick`] makes on its own, for a caller that wants to own the scene.
    ///
    /// `None` for the composter and the builder: they have no agricultural scene.
    pub fn agri_scene(&self, facts: WorldFacts) -> Option<crate::ai_work_08::AgriScene> {
        self.agri.as_ref().map(|(trade, _)| trade.scene(facts))
    }

    /// One tick of the agricultural machine on a scene the caller owns, with
    /// the arrival measured on that scene ([`crate::ai_work_08::facts::measured_answers`],
    /// as in [`JobAi::tick`]) — the tick [`JobAi::tick`] runs, keeping its
    /// [`crate::ai_work_08::AgriOutcome`].
    ///
    /// `None` for the composter and the builder: their machine is [`JobAi::tick`]'s.
    pub fn tick_agri(
        &mut self,
        scene: &mut crate::ai_work_08::AgriScene,
    ) -> Option<crate::ai_work_08::AgriOutcome> {
        let (_, agri) = self.agri.as_mut()?;
        let outcome = agri.tick(
            scene,
            crate::ai_work_08::facts::measured_answers(agri.state(), scene),
        );
        if let Some(base) = outcome.state.worker() {
            self.agri_base = base;
        }
        Some(outcome)
    }

    /// A fresh default scene for this trade, on `facts` — for a caller that wants to
    /// own the scene [`JobAi::tick`] keeps and refreshes instead.
    ///
    /// `None` for the other eleven jobs: they have no `crate::ai_work_11` scene.
    pub fn trade_scene(&self, facts: WorldFacts) -> Option<crate::ai_work_11::Scene> {
        self.trade.as_ref().map(|(_, ai)| ai.scene(facts))
    }

    /// One tick of the trade machine on a scene the caller owns, with no world
    /// answers — the tick [`JobAi::tick`] runs, keeping its
    /// [`crate::ai_work_11::TradeOutcome`].
    ///
    /// `None` for the other eleven jobs: their machine is [`JobAi::tick`]'s.
    pub fn tick_trade(
        &mut self,
        scene: &mut crate::ai_work_11::Scene,
    ) -> Option<crate::ai_work_11::TradeOutcome> {
        let (_, ai) = self.trade.as_mut()?;
        let outcome = ai.tick(scene);
        if let Some(base) = outcome.state.base() {
            self.trade_base = base;
        }
        Some(outcome)
    }

    /// The module's default scene for this trade — `crate::ai_work_01`'s `WorkAi::scene`
    /// takes no facts, so this is all the scene there is.
    ///
    /// `None` for the other eleven jobs: they have no `crate::ai_work_01` scene.
    pub fn work_scene(&self) -> Option<crate::ai_work_01::state::Scene> {
        self.work.as_ref().map(|(_, ai)| ai.scene())
    }

    /// One tick of the workshop machine on a scene the caller owns, keeping its
    /// [`crate::ai_work_01::Outcome`].
    ///
    /// `None` for the other eleven jobs: their machine is [`JobAi::tick`]'s.
    pub fn tick_work(
        &mut self,
        scene: &mut crate::ai_work_01::state::Scene,
    ) -> Option<crate::ai_work_01::Outcome> {
        let (_, ai) = self.work.as_mut()?;
        let outcome = ai.tick(scene);
        if let Some(base) = work_base(outcome.state) {
            self.work_base = base;
        }
        Some(outcome)
    }

    /// The module's default scene for this trade, on `facts` — the pairing
    /// [`JobAi::tick`] makes on its own, for a caller that wants to own the scene.
    ///
    /// `None` for the other eleven jobs: they have no `crate::ai_work_09` scene.
    pub fn production_scene(&self, facts: WorldFacts) -> Option<crate::ai_work_09::WorkScene> {
        self.production.as_ref().map(|(_, ai)| ai.scene(facts))
    }

    /// One tick of the production machine on a scene the caller owns, with no world
    /// answers — the tick [`JobAi::tick`] runs, keeping its
    /// [`crate::ai_work_09::WorkOutcome`].
    ///
    /// `None` for the other eleven jobs: their machine is [`JobAi::tick`]'s.
    pub fn tick_production(
        &mut self,
        scene: &mut crate::ai_work_09::WorkScene,
    ) -> Option<crate::ai_work_09::WorkOutcome> {
        let (_, ai) = self.production.as_mut()?;
        let outcome = ai.tick(scene);
        if let Some(base) = outcome.state.worker() {
            self.production_base = base;
        }
        Some(outcome)
    }

    /// One tick of the service machine on the common scene the caller owns,
    /// keeping its [`crate::ai_work_12::ServiceOutcome`] — the tick
    /// [`JobAi::tick`] runs (kept scene, the [`JobAi::set_service_players`]
    /// hand-in applied, effect xp and books included), instead of the
    /// base [`Outcome`] [`JobAi::tick`] returns, whose `effects` now carry
    /// the same list.
    ///
    /// `None` for every other job: their machine is [`JobAi::tick`]'s.
    pub fn tick_service(
        &mut self,
        scene: &mut Scene,
    ) -> Option<crate::ai_work_12::ServiceOutcome> {
        self.tick_service_branch(scene)
    }

    /// The kept service scene, mutably — for a caller that keeps this AI
    /// alive across ticks and must pose a trade fact the scene builders do
    /// not measure (the healer's `at_target`, its arrival at the patient:
    /// no production producer measures it yet).
    ///
    /// `None` until the first service tick has built the scene, and for
    /// every other job.
    pub fn service_scene_mut(&mut self) -> Option<&mut crate::ai_work_12::ServiceScene> {
        self.service_scene.as_mut()
    }

    /// The module's default scene for this trade. The tick path builds its
    /// scene from the world instead (`ConcreteAi::scene_from_world` in
    /// [`JobAi::tick`]); this hands a caller-owned default scene to
    /// [`JobAi::tick_concrete`], to complete with the facts `WorldFacts`
    /// does not carry.
    ///
    /// `None` for every other job: they have no `crate::ai_work_13` scene.
    pub fn concrete_scene(&self) -> Option<crate::ai_work_13::Scene> {
        self.concrete.as_ref().map(|ai| ai.scene())
    }

    /// One tick of the concrete machine on a scene the caller owns, keeping its
    /// [`crate::ai_work_13::Outcome`].
    ///
    /// `None` for every other job: their machine is [`JobAi::tick`]'s.
    pub fn tick_concrete(
        &mut self,
        scene: &mut crate::ai_work_13::Scene,
    ) -> Option<crate::ai_work_13::Outcome> {
        let ai = self.concrete.as_mut()?;
        let outcome = ai.tick(scene);
        if let Some(base) = concrete_base(outcome.state) {
            self.concrete_base = base;
        }
        Some(outcome)
    }

    /// The module's default scene for this trade, on `facts` — the pairing
    /// [`JobAi::tick`] makes on its own, for a caller that wants to own the scene.
    ///
    /// `None` for every other job: they have no `crate::ai_study` scene.
    pub fn study_scene(&self, facts: WorldFacts) -> Option<crate::ai_study::StudyScene> {
        self.study.as_ref().map(|ai| ai.scene(facts))
    }

    /// One tick of the student machine on a scene the caller owns, keeping its
    /// [`crate::ai_study::StudyOutcome`].
    ///
    /// `None` for every other job: their machine is [`JobAi::tick`]'s.
    pub fn tick_study(
        &mut self,
        scene: &mut crate::ai_study::StudyScene,
    ) -> Option<crate::ai_study::StudyOutcome> {
        let ai = self.study.as_mut()?;
        let outcome = ai.tick(scene);
        if let Some(base) = outcome.state.worker() {
            self.study_base = base;
        }
        Some(outcome)
    }

    /// `AbstractEntityAIBasic.onException` (`:353-390`): wait
    /// `EXCEPTION_TIMEOUT × exceptionTimer` ticks, then double the timer. Returns the
    /// timeout applied.
    ///
    /// Java writes `setDelay(FMLEnvironment.production ? timeout : EXCEPTION_TIMEOUT)`
    /// (`:360-361`): what is *applied* is the doubled timeout in production and the
    /// plain `EXCEPTION_TIMEOUT` in a dev world, while what is *logged* is always
    /// `timeout`. The port keeps the production branch — a worker in a running colony
    /// is the case that matters — and returns the same number it applied, so a caller
    /// cannot report a pause the AI did not take.
    pub fn on_exception(&mut self, scene: &mut Scene) -> u32 {
        let timeout = EXCEPTION_TIMEOUT.saturating_mul(scene.memory.exception_timer);
        scene.memory.delay = timeout as i32;
        scene.memory.exception_timer = scene.memory.exception_timer.saturating_mul(2);
        // `setCurrentDelay(...)` (`:361`) on the machine's last transition.
        let _ = self.machine.set_current_delay(timeout);
        timeout
    }

    /// The machine, for a caller that wants to add a target or inspect the table.
    pub fn machine(&self) -> &Machine<WorkerState, Scene> {
        &self.machine
    }

    /// The machine, mutably.
    pub fn machine_mut(&mut self) -> &mut Machine<WorkerState, Scene> {
        &mut self.machine
    }
}



#[cfg(test)]
#[path = "worker_tests.rs"]
mod tests;

/// Les cas agri/edu de T-0309 vivent ici plutôt que dans `worker_tests.rs` :
/// le ticket ne possède que `src/ai/worker.rs` (« Tout autre fichier est refusé
/// par la porte »), alors que sa section preuve nomme `worker_tests.rs`.
/// Le périmètre tranche ; les cas restent sous `ai::worker::`.
#[cfg(test)]
mod agri_edu_experience_tests {
    use super::*;

    /// Tique jusqu'à ce que la scène commune ait reçu de l'expérience, au plus
    /// `max` ticks : les actions payantes sont derrière des états à délai
    /// (`TICKS_SECOND`, `AFTER_TASK_DELAY`…), jamais au premier tick.
    /// Copie locale de `tests::ticks_until_paid` (`worker_tests.rs`) : les deux
    /// modules tests sont frères, l'originale n'est pas visible d'ici.
    fn ticks_until_paid(ai: &mut JobAi, scene: &mut Scene, max: usize) -> bool {
        for _ in 0..max {
            ai.tick(scene);
            if scene.experience > 0.0 {
                return true;
            }
        }
        false
    }

    /// **Le fermier remonte son expérience de récolte à la scène commune.** La
    /// branche `agri` tiquait la scène du fermier puis ne lisait que
    /// `outcome.state` : le `memory.farmer.experience` écrit par
    /// `addExperience(XP_PER_HARVEST)` (`EntityAIWorkFarmer.java:670`) était
    /// jeté. La scène gardée reçoit les mêmes faits que
    /// `farmer::tests::a_harvest_pays_half_an_xp` (première cellule `(1, 1)` de
    /// la spirale, terre et culture mûre, `mine_done`) ; `JobFacts` n'a pas de
    /// variante fermier, c'est la scène gardée qui porte les faits du métier.
    #[test]
    fn a_farmer_says_its_harvest_experience_to_the_common_scene() {
        use crate::ai::facts::Pos;
        use crate::ai_gather::facts::{FarmerFacts, GatherBlock, GatherBlocks, GatherScene};
        use crate::ai_gather::{FieldFacts, FieldStage, GatherJob};
        use crate::ai_work_08::AgriScene;

        let mut ai = JobAi::for_job(Job::Farmer).expect("porté par ai_work_08");
        let mut blocks = GatherBlocks::new();
        blocks.set(Pos::new(1, 64, 1), GatherBlock::Dirt);
        blocks.set(Pos::new(1, 65, 1), GatherBlock::Crop { ripe: true });
        let facts = FarmerFacts {
            building_level: 1,
            field: Some(FieldFacts {
                position: Pos::new(0, 65, 0),
                stage: FieldStage::Planted,
                radius: [3, 3, 3, 3],
                has_seed: true,
                seed_slot: Some(4),
                seed_is_crop: false,
                part_of_field: true,
            }),
            has_extensions: true,
            compost_in_inventory: 2,
            has_hoe: true,
            at_cell: true,
            mine_done: true,
            primary_skill: 20,
            blocks,
            ..FarmerFacts::default()
        };
        ai.agri_scene = Some(AgriScene::Gather(Box::new(GatherScene::new(
            WorldFacts::new(),
            GatherJob::Farmer(facts),
        ))));
        let mut scene = ai.scene(WorldFacts::new());
        assert!(
            ticks_until_paid(&mut ai, &mut scene, 500),
            "le fermier ne récolte jamais sur ces faits : il reste {:?}",
            ai.state()
        );
        assert_eq!(
            scene.experience,
            crate::ai_gather::farmer::XP_PER_HARVEST,
            "`addExperience(XP_PER_HARVEST)` par récolte (`EntityAIWorkFarmer.java:670`)"
        );
        // La scène est gardée d'un tick à l'autre : son compteur est vidé après
        // sommation, sinon la même récolte serait payée deux fois.
        match &ai.agri_scene {
            Some(AgriScene::Gather(gather)) => assert_eq!(
                gather.memory.farmer.experience, 0.0,
                "le compteur du fermier est remis à zéro après la sommation"
            ),
            _ => panic!("la scène gardée du fermier doit rester une scène `Gather`"),
        }
    }

    /// **Le fleuriste remonte l'expérience de sa cueillette à la scène commune.**
    /// `Harvest { experience }` vaut `XP_PER_BLOCK + XP_PER_FLOWER`
    /// (`EntityAIWorkFlorist.java:277`) et la branche `agri` le jetait. Le
    /// `Harvest` ne peut pas naître sous `JobAi::tick`, qui mesure l'arrivée
    /// (`measured_answers`, T-0313) mais laisse `mined: false` — et le tick
    /// n'a pas d'observation du monde pour le remplir : le scénario rejoue donc
    /// `a_harvest_scenario_searches_walks_acts_then_searches_again`
    /// (`crate::ai_work_08::tests`) sur `AgriAi`, puis passe le `Harvest`
    /// produit par la même fonction de crédit que la branche.
    #[test]
    fn a_florist_says_its_harvest_experience_to_the_common_scene() {
        use crate::ai::facts::Pos;
        use crate::ai_work_08::{
            AgriAi, AgriScene, AgriTrade, AgriWork, FloristFacts, GoalAnswers, PlantGround,
        };

        let mut agri = AgriAi::new(AgriTrade::Florist);
        let mut agri_scene = AgriScene::florist_with(
            WorldFacts::new(),
            FloristFacts::ready(1)
                .with_ground(PlantGround::with_flower(Pos::new(1, 64, 1)))
                .with_compost(2),
        );
        let mut common = Scene::new(WorldFacts::new());
        let mut harvested = None;
        for index in 0..30 {
            let answers = if index >= 7 {
                GoalAnswers::broken()
            } else if index >= 3 {
                GoalAnswers::arrived()
            } else {
                GoalAnswers::default()
            };
            let outcome = agri.tick(&mut agri_scene, answers);
            credit_agri_experience(&mut common, &mut agri_scene, &outcome);
            if let Some(AgriWork::Harvest { experience, .. }) = outcome
                .works
                .iter()
                .find(|work| matches!(work, AgriWork::Harvest { .. }))
            {
                harvested = Some(*experience);
                break;
            }
        }
        let experience = harvested.expect("le fleuriste ne cueille jamais sur ce scénario");
        assert_eq!(
            experience,
            crate::ai_work_08::florist::harvest_experience(),
            "`XP_PER_BLOCK + XP_PER_FLOWER` (`EntityAIWorkFlorist.java:277`)"
        );
        assert_eq!(
            common.experience, experience,
            "la branche `agri` somme l'`Harvest {{ experience }}` du tick sur la scène commune"
        );
    }

    /// **Seule la part du professeur est payée.** `Effect::Taught` porte les
    /// deux parts d'une leçon (`EntityAIWorkTeacher.java:162-169`) : celle de
    /// l'élève appartient à l'élève, pas au professeur — la branche `edu`
    /// somme `teacher_xp` seul. Le 0,25 est fabriqué : la production réelle
    /// du module paie toujours `TEACHER_XP` = 0,1 (`teacher.rs:70`), c'est
    /// l'intégration juste dessous qui la vérifie. `Effect::Studied` (le
    /// chercheur) est sommé en entier (`EntityAIWorkResearcher.java:100`).
    #[test]
    fn an_education_tick_pays_only_the_teachers_share() {
        use crate::ai_work_06::{EduOutcome, EduState, Effect};

        let mut common = Scene::new(WorldFacts::new());
        let taught = EduOutcome {
            state: EduState::Teach,
            fired: None,
            refusal: None,
            effects: vec![Effect::Taught {
                pupil: 9,
                pupil_xp: 0.1,
                teacher_xp: 0.25,
            }],
        };
        credit_edu_experience(&mut common, &taught);
        assert_eq!(
            common.experience, 0.25,
            "`teacher_xp` seul : 0,25, pas 0,35 — `pupil_xp` est le gain de l'élève (`:162-166`)"
        );

        let studied = EduOutcome {
            state: EduState::Study,
            fired: None,
            refusal: None,
            effects: vec![Effect::Studied {
                xp: 0.5,
                research: None,
            }],
        };
        credit_edu_experience(&mut common, &studied);
        assert_eq!(
            common.experience, 0.75,
            "le passage d'étude du chercheur est sommé en entier (`EntityAIWorkResearcher.java:100`)"
        );
    }

    /// **L'instituteur en production réelle remonte 0,1, pas la leçon de
    /// l'élève.** Même scénario que
    /// `a_teacher_runs_idle_start_working_decide_teach_and_back`
    /// (`crate::ai_work_06::tests`, mana 99 : une seconde de leçon) ; la part
    /// de l'élève y vaut 1,5 (`teach_xp`, `teacher.rs:163`), donc une
    /// sommation qui paierait les deux parts lirait 1,6 ici.
    #[test]
    fn a_teacher_says_only_its_own_share_to_the_common_scene() {
        use crate::ai::facts::Pos;
        use crate::ai_work_06::facts::{EduJob, EduScene, Pupil, TeacherFacts};

        let mut ai = JobAi::for_job(Job::Teacher).expect("porté par ai_work_06");
        let job = EduJob::Teacher(TeacherFacts {
            paper_in_inventory: 1,
            pupils: vec![Pupil::seated(9, Pos::new(5, 65, 5))],
            mana_level: 99,
            teacher_seated: true,
            ..TeacherFacts::default()
        });
        ai.edu_scene = Some(EduScene::new(WorldFacts::new(), job));
        let mut scene = ai.scene(WorldFacts::new());
        assert!(
            ticks_until_paid(&mut ai, &mut scene, 100),
            "l'instituteur ne donne jamais sa leçon sur ces faits : il reste {:?}",
            ai.state()
        );
        assert_eq!(
            scene.experience,
            crate::ai_work_06::teacher::TEACHER_XP,
            "`addExperience(0.1)` pour le professeur (`EntityAIWorkTeacher.java:169`), sans les 1,5 de l'élève"
        );
    }

    /// Une fleuriste dont la seule terre non compostée est `target` (du compost
    /// en main, des ciseaux, le citoyen à son défaut `(0, 64, 0)`) : `decide`
    /// retient cette terre comme position de compost, à portée du citoyen ssi
    /// `target` est à sept blocs ou moins (`WOKR_IN_BUILDING_DIST`).
    fn florist_job_with_compost_target(target: crate::ai::facts::Pos) -> (JobAi, Scene) {
        use crate::ai_work_08::{AgriScene, FloristFacts, PlantGround};

        let mut ai = JobAi::for_job(Job::Florist).expect("porté par ai_work_08");
        let mut agri_scene = AgriScene::florist_with(
            WorldFacts::new(),
            FloristFacts::ready(1)
                .with_ground(PlantGround::composted_dirt(target))
                .with_compost(2),
        );
        agri_scene
            .florist_scene_mut()
            .expect("scène de fleuriste")
            .memory
            .compost_position = Some(target);
        ai.agri_scene = Some(agri_scene);
        let scene = ai.scene(WorldFacts::new());
        (ai, scene)
    }

    /// L'état courant de la machine agricole portée par `ai`.
    fn florist_state(ai: &JobAi) -> crate::ai_work_08::AgriState {
        ai.agri
            .as_ref()
            .expect("un fleuriste porte sa machine agri")
            .1
            .state()
    }

    /// **À portée, la fleuriste est vue arrivée et sa cible est poussée.**
    /// Avant T-0313, la branche passait `GoalAnswers::default()` : `compost`
    /// refusait `NotAtTarget` à chaque tick (`florist.rs:399`) — l'action ne
    /// comptait jamais — et rien n'écrivait `scene.memory.walk_to`, donc
    /// `play_memory_orders` ne faisait jamais marcher le citoyen. Ici, à trois
    /// blocs de sa terre, `compost` passe le garde d'arrivée (il compte son
    /// action, `world.inventory.actions_done`) et, **au même tick**,
    /// la scène commune porte encore la cible poussée avant le tick.
    #[test]
    fn a_florist_in_reach_of_its_compost_land_arrives_and_walks_to_it() {
        use crate::ai::facts::Pos;
        use crate::ai_work_08::{AgriScene, AgriState};

        let target = Pos::new(3, 64, 0);
        let (mut ai, mut scene) = florist_job_with_compost_target(target);
        let mut saw_compost_state = false;
        let mut arrived = false;
        for _ in 0..500 {
            ai.tick(&mut scene);
            if florist_state(&ai) == AgriState::FloristCompost {
                saw_compost_state = true;
            }
            if let Some(AgriScene::Florist(florist)) = &ai.agri_scene {
                if florist.world.inventory.actions_done > 0 {
                    assert_eq!(
                        scene.memory.walk_to,
                        Some(target),
                        "au tick où `compost` compte son action (garde `florist.rs:399` passée), la scène commune porte encore la cible poussée avant le tick"
                    );
                    arrived = true;
                    break;
                }
            }
        }
        assert!(
            saw_compost_state,
            "la fleuriste doit décider de composter sa terre : elle reste {:?}",
            florist_state(&ai)
        );
        assert!(
            arrived,
            "à trois blocs, `compost` doit passer le garde d'arrivée et compter son action"
        );
    }

    /// **Hors portée, la marche reste due.** À vingt blocs, `at_target` mesuré
    /// reste faux : `compost` refuse `NotAtTarget` et la machine reste
    /// `FLORIST_COMPOST` tick après tick, compteur d'actions à zéro
    /// (`florist.rs:408` suit le garde) — mais `walk_to` garde la cible, pour
    /// que `play_memory_orders` pousse le `move_to` qui la fera arriver
    /// (`walkToWorkPos`, `EntityAIWorkFlorist.java:223`).
    #[test]
    fn a_florist_out_of_reach_of_its_compost_land_keeps_walking_to_it_without_arriving() {
        use crate::ai::facts::Pos;
        use crate::ai_work_08::{AgriScene, AgriState};

        let target = Pos::new(20, 64, 0);
        let (mut ai, mut scene) = florist_job_with_compost_target(target);
        let mut ticks = 0;
        while florist_state(&ai) != AgriState::FloristCompost && ticks < 500 {
            ai.tick(&mut scene);
            ticks += 1;
        }
        assert_eq!(
            florist_state(&ai),
            AgriState::FloristCompost,
            "la fleuriste doit décider de composter sa terre"
        );
        // Assez de ticks pour que l'action `compost` soit due plusieurs fois
        // (`COMPOST_DELAY` = 20, tickrate 5).
        for _ in 0..200 {
            ai.tick(&mut scene);
        }
        assert_eq!(
            florist_state(&ai),
            AgriState::FloristCompost,
            "hors portée, `compost` refuse `NotAtTarget` et reste dans son état"
        );
        assert_eq!(
            scene.memory.walk_to,
            Some(target),
            "la marche reste due : `walk_to` garde la cible tant que le citoyen n'est pas arrivé"
        );
        let Some(AgriScene::Florist(florist)) = &ai.agri_scene else {
            panic!("la scène conservée sur `JobAi` doit être celle du fleuriste");
        };
        assert_eq!(
            florist.world.inventory.actions_done, 0,
            "hors portée, le garde `!at_target` (`florist.rs:399`) refuse avant l'incrément (`florist.rs:408`) : le compteur d'actions ne bouge jamais"
        );
    }

    /// **La branche `agri` garde les ordres du tick au lieu de les jeter.**
    /// Avant T-0365, `outcome.works` n'était lu par personne : le `Compost`
    /// décidé par le tick mourait avec lui. Même scène que
    /// `a_florist_in_reach_of_its_compost_land_arrives_and_walks_to_it` (terre
    /// à trois blocs, compost en main) : au tick où `compost` compte son
    /// action, son ordre est dans le tampon, et `take_agri_works` le rend —
    /// une fois, le drainage vide le tampon.
    #[test]
    fn a_florist_tick_buffers_the_compost_order_it_decides() {
        use crate::ai::facts::Pos;
        use crate::ai_work_08::{AgriScene, AgriWork};

        let target = Pos::new(3, 64, 0);
        let (mut ai, mut scene) = florist_job_with_compost_target(target);
        let mut composted = false;
        for _ in 0..500 {
            ai.tick(&mut scene);
            if let Some(AgriScene::Florist(florist)) = &ai.agri_scene {
                if florist.world.inventory.actions_done > 0 {
                    composted = true;
                    break;
                }
            }
        }
        assert!(
            composted,
            "à trois blocs, `compost` doit poser son ordre : elle reste {:?}",
            florist_state(&ai)
        );
        let works = ai.take_agri_works();
        assert!(
            works.contains(&AgriWork::Compost {
                position: target,
                flower: "minecraft:poppy".to_string(),
                chance: crate::ai_work_08::florist::growth_chance(1),
            }),
            "le tampon doit rendre le `Compost` décidé par le tick : {works:?}"
        );
        assert!(
            ai.take_agri_works().is_empty(),
            "le drainage vide le tampon : un second appel ne rend rien"
        );
    }

    /// **Le `Harvest` du fleuriste est gardé, et son xp n'est payée qu'une
    /// fois.** Le `Harvest` ne peut pas naître sous `JobAi::tick`, qui mesure
    /// l'arrivée (`measured_answers`, T-0313) mais laisse `mined: false` —
    /// même limite que `a_florist_says_its_harvest_experience_to_the_common_scene`
    /// ci-dessus. Le scénario rejoue donc la cueillette sur la machine que
    /// `JobAi` porte, puis applique les deux lignes post-tick de la branche
    /// (crédit, puis tampon) : l'ordre est rendu par `take_agri_works`, et
    /// l'expérience créditée reste `harvest_experience`, pas son double.
    #[test]
    fn a_florist_harvest_is_buffered_and_its_xp_paid_once() {
        use crate::ai::facts::Pos;
        use crate::ai_work_08::{
            AgriScene, AgriWork, FloristFacts, GoalAnswers, PlantGround,
        };

        let mut ai = JobAi::for_job(Job::Florist).expect("porté par ai_work_08");
        let mut agri_scene = AgriScene::florist_with(
            WorldFacts::new(),
            FloristFacts::ready(1)
                .with_ground(PlantGround::with_flower(Pos::new(1, 64, 1)))
                .with_compost(2),
        );
        let mut common = Scene::new(WorldFacts::new());
        let mut harvested = false;
        for index in 0..30 {
            let answers = if index >= 7 {
                GoalAnswers::broken()
            } else if index >= 3 {
                GoalAnswers::arrived()
            } else {
                GoalAnswers::default()
            };
            let outcome = {
                let (_, agri) = ai
                    .agri
                    .as_mut()
                    .expect("un fleuriste porte sa machine agri");
                agri.tick(&mut agri_scene, answers)
            };
            let has_harvest = outcome
                .works
                .iter()
                .any(|work| matches!(work, AgriWork::Harvest { .. }));
            credit_agri_experience(&mut common, &mut agri_scene, &outcome);
            ai.agri_works.extend(outcome.works);
            if has_harvest {
                harvested = true;
                break;
            }
        }
        assert!(harvested, "le fleuriste ne cueille jamais sur ce scénario");
        assert_eq!(
            ai.take_agri_works(),
            vec![AgriWork::Harvest {
                position: Pos::new(1, 65, 1),
                experience: crate::ai_work_08::florist::harvest_experience(),
            }],
            "le tampon rend le `Harvest` cueilli (`pos.above()`, `EntityAIWorkFlorist.java:354`)"
        );
        assert_eq!(
            common.experience,
            crate::ai_work_08::florist::harvest_experience(),
            "l'xp du `Harvest` est créditée une fois par `credit_agri_experience`, pas une seconde par le tampon"
        );
        assert!(
            ai.take_agri_works().is_empty(),
            "après drainage, le tampon ne rend plus rien"
        );
    }

    /// **Un tick non-agri ne remplit pas le tampon.** Le mineur tourne sur la
    /// branche `gather`, qui ne touche pas `agri_works` : après son tick, le
    /// drainage rend un vec vide.
    #[test]
    fn a_non_agri_tick_buffers_no_agri_work() {
        let mut ai = JobAi::for_job(Job::Miner).expect("porté par ai_gather");
        let mut scene = ai.scene(WorldFacts::new());
        ai.tick(&mut scene);
        assert!(
            ai.take_agri_works().is_empty(),
            "un tick non-agri ne décide aucun ordre agricole"
        );
    }

    /// **La branche pupil garde les demandes du tick au lieu de les jeter.**
    /// Loin de son école (mesurée sur les faits de la scène commune à
    /// chaque tick), l'écolier refuse et demande `WalkToBuilding` : après
    /// ses ticks, le tampon le rend une fois, et le drainage le vide.
    #[test]
    fn a_pupil_tick_far_from_school_buffers_its_walk_ask() {
        use crate::ai::Pos;
        use crate::ai_work_05::PupilAsk;

        let mut facts = WorldFacts::new();
        facts.worker.at = Pos::new(100, 64, 0);
        facts.building.position = Pos::new(0, 64, 0);
        let mut ai = JobAi::for_job(Job::Pupil).expect("l'écolier est porté");
        let mut scene = ai.scene(facts);
        for _ in 0..40 {
            ai.tick(&mut scene);
        }
        let asks = ai.take_pupil_asks();
        assert!(
            asks.contains(&PupilAsk::WalkToBuilding),
            "loin de l'école, la marche doit être tamponnée : {asks:?}"
        );
        assert!(
            ai.take_pupil_asks().is_empty(),
            "le drainage vide le tampon : un second appel ne rend rien"
        );
    }

    /// **À portée de l'école, la marche n'est plus demandée.** Même
    /// scène, écolier à `BUILDING_REACH_DIST` exacts de la position de
    /// l'école : plus aucun `WalkToBuilding` tamponné.
    #[test]
    fn a_pupil_tick_at_school_buffers_no_walk_ask() {
        use crate::ai::Pos;
        use crate::ai_work_05::PupilAsk;

        let mut facts = WorldFacts::new();
        facts.worker.at = Pos::new(4, 64, 0);
        facts.building.position = Pos::new(0, 64, 0);
        let mut ai = JobAi::for_job(Job::Pupil).expect("l'écolier est porté");
        let mut scene = ai.scene(facts);
        for _ in 0..40 {
            ai.tick(&mut scene);
        }
        let asks = ai.take_pupil_asks();
        assert!(
            !asks.contains(&PupilAsk::WalkToBuilding),
            "à portée, plus de marche vers l'école : {asks:?}"
        );
    }
}

/// Les cas `work05` de T-0311 vivent ici plutôt que dans `worker_tests.rs` :
/// le ticket ne possède que `src/ai/worker.rs` (« Tout autre fichier est refusé
/// par la porte »), alors que sa section preuve nomme `worker_tests.rs`.
/// Même précédent que T-0309 juste au-dessus ; le périmètre tranche.
#[cfg(test)]
mod work05_experience_tests {
    use super::*;

    /// Écrit dans la scène du fondeur ce que `retrieveProductFromFurnace`
    /// y écrit en production (`scene.memory.experience += BASE_XP_GAIN`,
    /// `AbstractEntityAIRequestSmelter.java:622`, portée par `ai_work_02`).
    ///
    /// Testée en production réelle dans `ai_work_05` (`trade_ai.rs`,
    /// `experience_reads_only_the_smelter_scene`), cette écriture ne peut pas
    /// passer par `JobAi::tick` : `tick_with` construit sa scène aux défauts
    /// (`JobFacts` n'a pas de variante pour `ai_work_05`, voir `MANQUANT.md`
    /// §7), donc aucun four ni aucune requête n'y attendent une sortie. On
    /// enregistre donc la même écriture comme transition de test sur la
    /// machine du fondeur — elle tourne dans la scène que `tick_with`
    /// construit, et c'est la branche qui est éprouvée : elle somme ce que
    /// le tick a rendu.
    fn pay_like_a_retrieved_output(
        scene: &mut crate::ai_work_02::Scene,
        _: crate::ai_work_02::WorkState,
    ) -> Option<crate::ai_work_02::WorkState> {
        scene.memory.experience += crate::ai_work_02::smelter::BASE_XP_GAIN;
        Some(crate::ai_work_02::WorkState::base(
            crate::ai_build::crafter::CraftState::Idle,
        ))
    }

    /// **La branche `work05` somme l'expérience du tick dans la scène
    /// commune.** Sur le modèle des branches `gather` et `production` :
    /// avant T-0311, `tick_with` jetait la scène et la branche ne gardait
    /// que l'état de base, donc `scene.experience` ne bougeait jamais.
    #[test]
    fn the_work05_branch_sums_the_tick_experience_into_the_common_scene() {
        let mut ai = JobAi::for_job(Job::StoneSmeltery).expect("porté par ai_work_05");
        {
            let (_, trade_ai) = ai.work05.as_mut().expect("la pierre taillée est branchée");
            let machine = trade_ai
                .stone_smeltery()
                .expect("une pierre taillée tient la table du four");
            machine.add(Transition::target(
                crate::ai_work_02::WorkState::base(crate::ai_build::crafter::CraftState::Idle),
                "t0311_test_retrieve_product",
                "T-0311 : AbstractEntityAIRequestSmelter.java:622",
                1,
                Action::Run(pay_like_a_retrieved_output),
            ));
        }
        let mut scene = ai.scene(WorldFacts::new());
        assert_eq!(scene.experience, 0.0, "rien avant le tick");
        ai.tick(&mut scene);
        assert_eq!(
            scene.experience,
            crate::ai_work_02::smelter::BASE_XP_GAIN,
            "la branche `work05` somme `TradeTick::experience()` dans la scène commune"
        );
        ai.tick(&mut scene);
        assert_eq!(
            scene.experience,
            2.0 * crate::ai_work_02::smelter::BASE_XP_GAIN,
            "somme, pas assignation : chaque tick ajoute son expérience"
        );
    }
}

/// Les cas `work03` de T-0263 vivent ici plutôt que dans `worker_tests.rs` :
/// le ticket ne possède que `src/ai/worker.rs` (« Tout autre fichier est refusé
/// par la porte »). Même précédent que T-0309/T-0311 ci-dessus ; les cas
/// restent sous `ai::worker::`.
#[cfg(test)]
mod work03_facts_tests {
    use super::*;

    /// Un souffleur de verre dont la scène gardée porte les faits de hutte
    /// (recette de cuisson chargée, deux fours qui brûlent, un troisième
    /// garni) mais **onze compétences à zéro** — celles de `Scene::new` :
    /// seul le rafraîchissement de la branche `work03` dans `JobAi::tick`
    /// peut les lever aux niveaux des faits communs. Même jeu de fours que
    /// `the_furnace_cap_reads_the_primary_skill_from_the_world_facts`
    /// (`crate::ai_work_03::smelter::tests`), passé par la scène gardée
    /// plutôt que par `TradeAi::tick` directement.
    fn glassblower_with_levels(levels: [i32; 11]) -> (JobAi, Scene) {
        use crate::ai_build::materials::NeedKey;
        use crate::ai_work_03::{Furnace, FurnaceStack, Trade};

        let mut ai = JobAi::for_job(Job::Glassblower).expect("porté par ai_work_03");
        let mut seeded = crate::ai_work_03::Scene::new(Trade::Glassblower);
        seeded.base.task_queue = 1;
        seeded.base.current_task = true;
        seeded.base.at_building = true;
        seeded.base.has_recipe = true;
        seeded.base.has_request = true;
        seeded.base.at_work_position = true;

        let coal = || FurnaceStack::new(NeedKey::plain("minecraft:coal"), 8);
        let sand = || FurnaceStack::new(NeedKey::plain("minecraft:sand"), 3);
        let mut burning_a = Furnace::empty(crate::ai::Pos::new(1, 64, 1));
        burning_a.lit = true;
        burning_a.fuel = Some(coal());
        burning_a.smeltable = Some(sand());
        let mut burning_b = Furnace::empty(crate::ai::Pos::new(2, 64, 1));
        burning_b.lit = true;
        burning_b.fuel = Some(coal());
        burning_b.smeltable = Some(sand());
        let mut fuelled = Furnace::empty(crate::ai::Pos::new(3, 64, 1));
        fuelled.fuel = Some(coal());
        fuelled.smeltable = Some(sand());

        let facts = seeded
            .smelter
            .as_mut()
            .expect("une scène de souffleur de verre porte les faits de four");
        facts.intermediate_is_furnace = true;
        facts.smeltable = Some(NeedKey::plain("minecraft:sand"));
        facts.output = Some(NeedKey::plain("minecraft:glass"));
        facts.fuel_list = vec![NeedKey::plain("minecraft:coal")];
        facts.furnaces = vec![burning_a, burning_b, fuelled];

        ai.work03_scene = Some(seeded);
        let mut common = ai.scene(WorldFacts::new());
        common.facts.worker.skill_levels = levels;
        (ai, common)
    }

    /// Tique `JobAi` jusqu'à sortir de `CRAFT` vers `START_WORKING` (au plus
    /// 200 ticks, le temps des rythmes de transition) : rend
    /// `(vu_en_craft, sorti_de_craft)`.
    fn craft_run(levels: [i32; 11]) -> (bool, bool) {
        use crate::ai_build::crafter::CraftState;
        use crate::ai_work_03::TradeState;

        let craft = TradeState::Base(CraftState::Craft);
        let start_working = TradeState::Base(CraftState::StartWorking);
        let (mut ai, mut common) = glassblower_with_levels(levels);
        let mut saw_craft = false;
        let mut previous = None;
        for _ in 0..200 {
            ai.tick(&mut common);
            let now = ai.work03_state();
            if now == Some(craft) {
                saw_craft = true;
            }
            if previous == Some(craft) && now == Some(start_working) {
                return (saw_craft, true);
            }
            previous = now;
        }
        (saw_craft, false)
    }

    /// **La branche `work03` de `JobAi::tick` passe les niveaux du colon à
    /// sa scène gardée.** À vingt partout, la compétence de vitesse de
    /// fabrication du souffleur de verre (`Focus`,
    /// `BuildingModules.java:316-323`) vaut vingt : `craft_hits` tombe à
    /// zéro (`AbstractEntityAICrafting.java:734-738`), la recette passe au
    /// premier tick de `CRAFT` et la machine sort de `CRAFT` — ce que la
    /// scène à zéros de `Scene::new` ne ferait jamais (trente coups à
    /// frapper, `progress` restant à zéro dans ces faits). Le refus de
    /// fours saturés lit la même scène (`:675`, vu par le test de
    /// `ai_work_03`) : sans le rafraîchissement, les deux cas se
    /// ressembleraient et celui-ci échouerait.
    #[test]
    fn the_work03_branch_passes_the_citizen_levels_to_its_kept_scene() {
        let (saw_craft, left_craft) = craft_run([20; 11]);
        assert!(saw_craft, "le souffleur de verre doit atteindre CRAFT");
        assert!(
            left_craft,
            "à niveau vingt, CRAFT exécute au premier coup et rend la main à START_WORKING"
        );
    }

    /// **À zéro dans les faits, le même jeu reste en `CRAFT`.** Le plancher
    /// de `Skills::from_levels` borne chaque niveau à un, soit trente coups
    /// à frapper (`craft_hits(1)`) : le scénario ne bouge jamais, ce qui
    /// prouve que le cas à vingt tient aux niveaux passés par la branche,
    /// pas aux faits de hutte seuls.
    #[test]
    fn a_zero_level_glassblower_stays_crafting_in_the_work03_branch() {
        let (saw_craft, left_craft) = craft_run([0; 11]);
        assert!(saw_craft, "le souffleur de verre doit atteindre CRAFT");
        assert!(
            !left_craft,
            "à niveau zéro, CRAFT frappe encore : la machine ne sort jamais de CRAFT"
        );
    }
}

/// Les cas service de T-0348 vivent ici plutôt que dans `worker_tests.rs` :
/// le ticket ne possède que `src/ai/worker.rs` (« Tout autre fichier est refusé
/// par la porte »). Même précédent que T-0309/T-0311 ci-dessus ; les cas
/// restent sous `ai::worker::`.
#[cfg(test)]
mod service_effects_tests {
    use super::*;

    /// Tique l'enchanteur jusqu'à ce que le compteur d'actions de la scène
    /// commune atteigne `target`, au plus `max` ticks.
    fn ticks_until_actions_done(
        ai: &mut JobAi,
        scene: &mut Scene,
        target: u32,
        max: usize,
    ) -> bool {
        for _ in 0..max {
            ai.tick(scene);
            if scene.facts.inventory.actions_done >= target {
                return true;
            }
        }
        false
    }

    /// **Un drain compté fait monter le compteur, marque la station, et un
    /// second drain payant le fait monter encore.** Le scénario pose la
    /// mémoire de l'enchanteur au dernier tick de drain
    /// (`MAX_PROGRESS_TICKS - 1`, `EntityAIWorkEnchanter.java:375`) : le tick
    /// payant émet `MarkStationGathered` et `ActionsDone { count: 1 }`
    /// (`resetDraining`, `:441`, `:445`). Le compteur vit sur la scène
    /// commune, donc le second drain — réarmé parce que `resetDraining`
    /// oublie la cible (`:443`) — le rend à 2 d'un tick à l'autre, seuil
    /// d'enchanteur étant 1, ce qui rend `inventory_needs_dump` atteignable.
    #[test]
    fn an_enchanter_drain_counts_actions_and_marks_the_station_gathered() {
        use crate::ai_work_12::facts::{DrainWorker, EnchanterFacts, ServiceJob, ServiceScene};

        let at = Pos::new(4, 64, 4);
        let mut ai = JobAi::for_job(Job::Enchanter).expect("porté par ai_work_12");
        let facts = EnchanterFacts {
            past_six_thousand: true,
            building_level: 1,
            drain_stations: vec![at],
            drainable: vec![at],
            books_in_inventory: 1,
            drain_building_exists: true,
            at_drain_building: true,
            workers: vec![DrainWorker::present(3, Pos::new(1, 64, 1))],
            book_in_hand: true,
            ..EnchanterFacts::default()
        };
        ai.service_scene = Some(ServiceScene::new(
            WorldFacts::new(),
            ServiceJob::Enchanter(facts),
        ));
        ai.station_book.add_worker([at.x, at.y, at.z]);
        assert!(
            ai.station_book.not_gathered().contains(&[at.x, at.y, at.z]),
            "la station part non drainée (`addWorker`, `EnchanterStationsModule.java:130-134`)"
        );

        let arm_drain = |ai: &mut JobAi| {
            let mut memory = ai.service_memory();
            memory.enchanter.drain_target = Some(at);
            memory.enchanter.drain_citizen = Some(3);
            memory.enchanter.progress_ticks =
                crate::ai_work_12::enchanter::MAX_PROGRESS_TICKS - 1;
            ai.set_service_memory(memory);
        };
        arm_drain(&mut ai);

        let mut scene = ai.scene(WorldFacts::new());
        assert!(
            ticks_until_actions_done(&mut ai, &mut scene, 1, 500),
            "le drain ne paie jamais son action : il reste {:?}",
            ai.state()
        );
        assert_eq!(
            scene.facts.inventory.actions_done, 1,
            "`incrementActionsDoneAndDecSaturation` (`EntityAIWorkEnchanter.java:445`) : +1"
        );
        assert!(
            !ai.station_book.not_gathered().contains(&[at.x, at.y, at.z]),
            "`setAsGathered` (`:441`) : la station n'est plus drainable"
        );

        arm_drain(&mut ai);
        assert!(
            ticks_until_actions_done(&mut ai, &mut scene, 2, 500),
            "le second drain ne paie jamais son action : il reste {:?}",
            ai.state()
        );
        assert_eq!(
            scene.facts.inventory.actions_done, 2,
            "deux ticks payants de suite : le compteur survit d'un tick à l'autre"
        );
        assert!(
            scene.facts.inventory.actions_done
                >= crate::ai_work_12::ServiceTrade::Enchanter.actions_until_dumping(),
            "seuil enchanteur 1 (`getActionsDoneUntilDumping`, `:214-218`) atteint : \
             le vidage du service (`dump_due`, même règle que `inventory_needs_dump`, \
             base.rs:463) devient atteignable"
        );
    }

    /// **Le guérisseur ouvre le dossier puis pose son état dans le livre.**
    /// Le citoyen malade présent dans la hutte reçoit
    /// `CreatePatientFile` au passage `decide` (`:115`), puis `requestCure`
    /// pose `SetPatientState { Requested }` (`:289-292`) ; le livre tenu sur
    /// `JobAi` doit rendre `Requested` à la fin, ce qui prouve les deux
    /// routages à la suite sur le même tick de service.
    #[test]
    fn a_healer_tick_opens_the_patient_file_and_sets_its_state() {
        use crate::ai_work_12::facts::{
            HealerFacts, Patient, PatientState, ServiceJob, ServiceScene,
        };
        use crate::citizens::happiness::disease::Disease;

        let mut ai = JobAi::for_job(Job::Healer).expect("porté par ai_work_12");
        let facts = HealerFacts {
            at_hospital: true,
            sick_nearby: vec![11],
            patients: vec![Patient::sick_of(
                11,
                PatientState::New,
                Disease::INFLUENZA,
            )],
            at_target: true,
            ..HealerFacts::default()
        };
        ai.service_scene = Some(ServiceScene::new(
            WorldFacts::new(),
            ServiceJob::Healer(facts),
        ));
        let mut scene = ai.scene(WorldFacts::new());
        let mut settled = false;
        for _ in 0..500 {
            ai.tick(&mut scene);
            if ai.patient_book.get(11) == Some(PatientState::Requested) {
                settled = true;
                break;
            }
        }
        assert!(
            settled,
            "le dossier du patient 11 n'atteint jamais REQUESTED : il reste {:?}, livre {:?}",
            ai.state(),
            ai.patient_book.get(11)
        );
        assert_eq!(
            ai.patient_book.get(11),
            Some(PatientState::Requested),
            "`Patient.setState(REQUESTED)` (`EntityAIWorkHealer.java:289-292`) lu dans le livre"
        );
    }

    /// **Le tick payant de l'enchanteur laisse ses effets sur l'`Outcome`.**
    /// Même drain armé que le cas ci-dessus (`resetDraining`,
    /// `EntityAIWorkEnchanter.java:441-445`) : le tick qui fait monter le
    /// compteur doit porter `ActionsDone { count: 1 }` dans
    /// `outcome.effects`, la liste que la branche vient de consommer
    /// (T-0361). Porter la liste n'exécute rien : seul l'xp et les livres
    /// restent appliqués par la branche, comme avant.
    #[test]
    fn a_service_drain_carries_its_effects_on_the_outcome() {
        use crate::ai_work_12::facts::{DrainWorker, EnchanterFacts, ServiceJob, ServiceScene};

        let at = Pos::new(4, 64, 4);
        let mut ai = JobAi::for_job(Job::Enchanter).expect("porté par ai_work_12");
        let facts = EnchanterFacts {
            past_six_thousand: true,
            building_level: 1,
            drain_stations: vec![at],
            drainable: vec![at],
            books_in_inventory: 1,
            drain_building_exists: true,
            at_drain_building: true,
            workers: vec![DrainWorker::present(3, Pos::new(1, 64, 1))],
            book_in_hand: true,
            ..EnchanterFacts::default()
        };
        ai.service_scene = Some(ServiceScene::new(
            WorldFacts::new(),
            ServiceJob::Enchanter(facts),
        ));
        let mut memory = ai.service_memory();
        memory.enchanter.drain_target = Some(at);
        memory.enchanter.drain_citizen = Some(3);
        memory.enchanter.progress_ticks =
            crate::ai_work_12::enchanter::MAX_PROGRESS_TICKS - 1;
        ai.set_service_memory(memory);

        let mut scene = ai.scene(WorldFacts::new());
        let mut paid = None;
        for _ in 0..500 {
            let outcome = ai.tick(&mut scene);
            if scene.facts.inventory.actions_done >= 1 {
                paid = Some(outcome);
                break;
            }
        }
        let outcome = paid.expect("le drain ne paie jamais son action");
        assert!(
            !outcome.effects.is_empty(),
            "le tick payant laisse sa liste sur l'Outcome (T-0361)"
        );
        assert!(
            outcome.effects.iter().any(|effect| {
                matches!(
                    effect,
                    crate::ai_work_12::Effect::ActionsDone { count: 1 }
                )
            }),
            "`ActionsDone {{ count: 1 }}` (`EntityAIWorkEnchanter.java:445`) \
             dans la liste portée : {:?}",
            outcome.effects
        );
    }

    /// **Un tick non-service laisse la liste vide.** La branche `edu` de
    /// l'instituteur (même scène prouvée que le cas éducation ci-dessus)
    /// construit son `Outcome` sans effets : seul le service remplit le
    /// champ (T-0361).
    #[test]
    fn a_non_service_tick_carries_no_effects_on_the_outcome() {
        use crate::ai::facts::Pos;
        use crate::ai_work_06::facts::{EduJob, EduScene, Pupil, TeacherFacts};

        let mut ai = JobAi::for_job(Job::Teacher).expect("porté par ai_work_06");
        let job = EduJob::Teacher(TeacherFacts {
            paper_in_inventory: 1,
            pupils: vec![Pupil::seated(9, Pos::new(5, 65, 5))],
            mana_level: 99,
            teacher_seated: true,
            ..TeacherFacts::default()
        });
        ai.edu_scene = Some(EduScene::new(WorldFacts::new(), job));
        let mut scene = ai.scene(WorldFacts::new());
        let outcome = ai.tick(&mut scene);
        assert!(
            outcome.effects.is_empty(),
            "branche non-service : liste vide, lu {:?}",
            outcome.effects
        );
    }
}

/// Les cas `work04` de T-0368 vivent ici plutôt que dans `worker_tests.rs` :
/// le ticket ne possède que `src/ai/worker.rs` et
/// `src/ai_work_04/trade_ai.rs` (« Tout autre fichier est refusé par la
/// porte »). Même précédent que T-0309/T-0311 ci-dessus ; le périmètre tranche.
#[cfg(test)]
mod work04_sawmill_experience_tests {
    use super::*;

    /// **Le tick finalisant du scieur somme son expérience sur la scène
    /// commune.** Quatre ticks de la table du crafter
    /// (`IDLE` → `START_WORKING` → `QUERY_ITEMS` → `CRAFT`) : les trois
    /// premiers ne paient rien, le quatrième est `finalizeCraftingTask`
    /// (`AbstractEntityAICrafting.java:636-646`) et verse la moitié de la
    /// requête de 8 — 4,0 au `:643` — que la branche `Sawmill` somme comme
    /// le tamisier (`:2281`) et le fondeur (`:2305`).
    #[test]
    fn a_finalizing_sawmill_tick_sums_its_experience_on_the_common_scene() {
        use crate::ai_build::crafter::{CraftFacts, Input};

        let mut ai = JobAi::for_job(Job::Sawmill).expect("porté par ai_work_04");
        let facts = WorldFacts {
            job: crate::ai::facts::JobFacts::Sawmill(CraftFacts {
                task_queue: 1,
                current_task: true,
                has_recipe: true,
                has_request: true,
                progress: 30, // skill 0 needs 30 hits (`:734-738`)
                max_crafting_count: 1,
                craft_counter: 0,
                dumped: true,
                inventory_needs_dump: true,
                request_count: 8,
                inputs: vec![Input::item(1, 0, 8)],
                ..CraftFacts::default()
            }),
            ..WorldFacts::new()
        };
        let mut scene = ai.scene(facts);
        let mut paid = None;
        for _ in 0..10 {
            let outcome = ai.tick(&mut scene);
            if scene.experience > 0.0 {
                paid = Some(outcome);
                break;
            }
        }
        let outcome = paid.expect("le tick finalisant ne paie jamais son expérience");
        assert_eq!(
            scene.experience, 4.0,
            "moitié de la requête de 8 (`AbstractEntityAICrafting.java:643`)"
        );
        assert_eq!(
            outcome.state,
            WorkerState::InventoryFull,
            "le tick payant est `finalizeCraftingTask` (`:646`)"
        );
    }
}

/// Les cas `Dug` de T-0387 vivent ici plutôt que dans `worker_tests.rs` :
/// le ticket ne possède que `src/ai/worker.rs` (« Tout autre fichier est
/// refusé par la porte »), alors que le scénario du croque-mort y est déjà
/// écrit. Même précédent que les modules T-0309/T-0311 ci-dessus ; le
/// périmètre tranche.
#[cfg(test)]
mod dug_skill_xp_tests {
    use super::*;

    /// **Le croque-mort qui creuse une tombe collecte son XP de Force à
    /// part, sans toucher l'XP de métier.** Même scénario forcé que
    /// `tests::an_undertaker_digging_a_grave_adds_no_trade_experience_to_the_common_scene`
    /// (`worker_tests.rs`) : le tick qui atteint `BURY_CITIZEN` produit
    /// `Effect::Dug { xp: XP_PER_DIG }`, un gain de Force
    /// (`addXpToSkill(getPrimarySkill(), XP_PER_DIG, ...)`,
    /// `EntityAIWorkUndertaker.java:270`), pas un gain de métier. La
    /// branche `service` le laisse donc hors de `scene.experience`
    /// (`Effect::xp()` rend 0,0 pour `Dug`) et le tamponne pour
    /// [`JobAi::take_service_skill_xp`], qui le rend une fois puis vide.
    #[test]
    fn an_undertaker_digging_a_grave_collects_strength_xp_apart_from_trade_xp() {
        use crate::ai_work_12::ServiceState;
        use crate::ai_work_12::facts::{ServiceJob, ServiceScene, UndertakerFacts};
        use crate::jobs::Skill;
        use crate::jobs::kinds::service::XP_PER_DIG;

        let mut ai = JobAi::for_job(Job::Undertaker).expect("porté par ai_work_12");
        let facts = UndertakerFacts {
            grave_to_work_on: Some(crate::ai::Pos::new(3, 64, 3)),
            grave_is_grave: true,
            grave_empty: true,
            at_grave: true,
            dig_done: true,
            // Un seul geste d'effort atteint les 400 points de mana requis ;
            // le tirage à 1,0 perd toujours et envoie creuser (`:378`).
            mana_level: 400,
            resurrect_roll: 1.0,
            ..UndertakerFacts::default()
        };
        ai.service_scene = Some(ServiceScene::new(
            WorldFacts::new(),
            ServiceJob::Undertaker(facts),
        ));
        let mut scene = ai.scene(WorldFacts::new());
        let mut dug = false;
        for _ in 0..500 {
            ai.tick(&mut scene);
            if matches!(
                ai.service.as_ref().map(|(_, service)| service.state()),
                Some(ServiceState::BuryCitizen)
            ) {
                dug = true;
                break;
            }
        }
        assert!(
            dug,
            "le croque-mort n'atteint jamais BURY_CITIZEN après `Effect::Dug` : il reste {:?}",
            ai.service.as_ref().map(|(_, service)| service.state())
        );
        assert_eq!(
            scene.experience, 0.0,
            "`Effect::Dug` porte l'expérience de Force (`addXpToSkill`, `EntityAIWorkUndertaker.java:270`), pas l'expérience de métier"
        );
        assert_eq!(
            ai.take_service_skill_xp(),
            vec![(Skill::Strength, XP_PER_DIG)],
            "la Force du croque-mort (`skills_of(Undertaker)`), tamponnée pour le site qui possède la feuille"
        );
        assert!(
            ai.take_service_skill_xp().is_empty(),
            "le drain vide la file : un `Dug` n'est crédité qu'une fois"
        );
    }
}
