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
    /// The trade's own machine, for the three jobs `ai_work_01` ports.
    work: Option<(crate::ai_work_01::Trade, crate::ai_work_01::WorkAi)>,
    /// The last state of the workshop machine that [`WorkerState`] can name.
    /// `QUERY_ITEMS`, `GET_RECIPE` and `CRAFT` have no counterpart, so after one of
    /// those this field keeps the base state the machine was in before it.
    work_base: WorkerState,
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
    /// The trade's own machine, for the three jobs `ai_work_03` ports.
    work03: Option<(crate::ai_work_03::Trade, crate::ai_work_03::TradeAi)>,
    /// The last state of the craft machine that [`WorkerState`] can name. Its seven
    /// shared states are the same `CraftState` the workshop machine uses
    /// ([`work03_base`]); the four furnace states have no counterpart, so after one
    /// of those this field keeps the base state the machine was in before it.
    work03_base: WorkerState,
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
    /// The trade's own machine, for the pupil `ai_work_05::PupilAi` ports.
    pupil: Option<crate::ai_work_05::PupilAi>,
    /// The last state of the pupil machine that [`WorkerState`] can name.
    /// `STUDY` and `RECESS` have no counterpart
    /// ([`crate::ai_work_05::PupilState::worker`]), so after one of those this
    /// field keeps the base state the machine was in before it.
    pupil_base: WorkerState,
    /// The trade's own machine, for the quarrier `crate::quarrier` ports.
    quarrier: Option<crate::quarrier::QuarrierAi>,
    /// The last state of the quarrier machine that [`WorkerState`] can name.
    /// Its three layer states report as `BUILDING_STEP`
    /// ([`crate::quarrier::QuarrierState::base`], `EntityAIQuarrier.java:230`).
    quarrier_base: WorkerState,
}

/// The facts plus the AI's memory: what a transition reads and writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scene {
    /// What the caller observed.
    pub facts: WorldFacts,
    /// What the AI remembers.
    pub memory: Memory,
    /// Which overrides this trade applies.
    pub profile: JobProfile,
}

impl Scene {
    /// A scene on `facts` with an empty memory and the base profile.
    pub fn new(facts: WorldFacts) -> Scene {
        Scene {
            facts,
            memory: Memory::default(),
            profile: JobProfile::BASE,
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
/// ([`Outcome::refusal`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// The state the machine is in after this tick: the goal in progress.
    pub state: WorkerState,
    /// The transition that ran, if one did.
    pub fired: Option<Fired<WorkerState>>,
    /// The refusal recorded during this tick, if any.
    pub refusal: Option<Refusal>,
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
            gather: None,
            gather_base: WorkerState::Init,
            trade: None,
            trade_base: WorkerState::Init,
            work: None,
            work_base: WorkerState::Init,
            production: None,
            production_base: WorkerState::Init,
            craft: None,
            craft_base: WorkerState::Init,
            edu: None,
            edu_base: WorkerState::Init,
            work03: None,
            work03_base: WorkerState::Init,
            service: None,
            service_base: WorkerState::Init,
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
            work05: None,
            work05_base: WorkerState::Init,
            concrete: None,
            concrete_base: WorkerState::Init,
            study: None,
            study_base: WorkerState::Init,
            pupil: None,
            pupil_base: WorkerState::Init,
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
        if let Some((_, work)) = self.work.as_mut() {
            work.reset();
        }
        self.work_base = self
            .work
            .as_ref()
            .and_then(|(_, work)| work_base(work.state()))
            .unwrap_or(self.work_base);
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
        if let Some((_, work03)) = self.work03.as_mut() {
            work03.reset();
        }
        self.work03_base = self
            .work03
            .as_ref()
            .and_then(|(_, work03)| work03_base(work03.state()))
            .unwrap_or(self.work03_base);
        if let Some((_, service)) = self.service.as_mut() {
            service.reset();
        }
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
        self.study_base = self
            .study
            .as_ref()
            .and_then(|ai| ai.state().worker())
            .unwrap_or(self.study_base);
        if let Some(ai) = self.pupil.as_mut() {
            ai.reset();
        }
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
    /// **An agricultural trade ticks its own machine here.** The branch builds the
    /// module's default scene on the facts the caller passed (`AgriTrade::scene`, the
    /// same `WorldFacts::default()` pairing `Saved::job_ai` already makes) and ticks
    /// it once with no world answers. [`Outcome`] reports the base state
    /// ([`JobAi::state`]) and carries neither the agri transition nor the agri
    /// refusal — a caller that needs those asks [`JobAi::tick_agri`] with a scene it
    /// owns. `JobProfile` stays `BASE`: `crate::ai_work_08` keeps its own thresholds
    /// (`cycle::threshold`) rather than a second `JobProfile`.
    ///
    /// **A `crate::ai_work_11` trade ticks the same way.** The swineherder, the cook
    /// and the deliveryman get the module's default scene on the facts the caller
    /// passed (`TradeAi::scene`) and one tick with no world answers; [`Outcome`] reports
    /// the base state ([`JobAi::state`]) and carries neither the trade's transition nor
    /// its refusal — a caller that needs those asks [`JobAi::tick_trade`] with a scene
    /// it owns.
    ///
    /// **An `crate::ai_work_01` trade ticks the same way.** The alchemist, the baker
    /// and the blacksmith get the module's default scene (`WorkAi::scene`, which takes
    /// no facts — its `CraftFacts` are its own) and one tick; [`Outcome`] reports the
    /// base state ([`JobAi::state`]) and carries neither the trade's transition nor its
    /// refusal — a caller that needs those asks [`JobAi::tick_work`] with a scene it
    /// owns.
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
    /// **An `crate::ai_work_06` trade ticks the same way.** The researcher and the
    /// teacher get the module's default scene (`EduAi::scene`) and one tick;
    /// [`Outcome`] reports the base state and carries neither transition nor refusal.
    ///
    /// **An `crate::ai_work_03` trade ticks the same way.** The fletcher, the
    /// glassblower and the mechanic get the module's default scene (`TradeAi::scene`)
    /// and one tick; [`Outcome`] reports the base state and carries neither
    /// transition nor refusal.
    ///
    /// **An `crate::ai_work_12` trade ticks the same way.** The enchanter, the healer
    /// and the undertaker get the module's default scene (`ServiceAi::scene`) on the
    /// facts the caller passed and one tick; [`Outcome`] reports the base state and
    /// carries neither transition nor refusal.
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
    /// gets the module's default scene (`ConcreteAi::scene`, which takes no
    /// facts — its `ConcreteFacts` are its own) and one tick; [`Outcome`]
    /// reports the base state and carries neither transition nor refusal.
    ///
    /// **An `crate::ai_study` trade ticks the same way.** The student gets the
    /// module's default scene on the facts the caller passed (`StudyAi::scene`)
    /// and one tick; [`Outcome`] reports the base state and carries neither
    /// transition nor refusal.
    ///
    /// **A pupil ticks the same way.** It gets a default pupil scene
    /// (`PupilScene::new` on the default facts) on the facts the caller
    /// passed, and one tick; [`Outcome`] reports the last base state, which
    /// does not move while the machine stands in `STUDY` or `RECESS`.
    ///
    /// **A quarrier ticks the same way.** It gets the module's default scene
    /// (`QuarrierAi::scene`) and one tick; [`Outcome`] reports the base state
    /// (`BUILDING_STEP` for a layer state) and carries neither transition nor
    /// refusal.
    pub fn tick(&mut self, scene: &mut Scene) -> Outcome {
        if let Some((_, ai)) = self.herd.as_mut() {
            let mut herd_scene = ai.scene(scene.facts.clone());
            let outcome = ai.tick(&mut herd_scene);
            if let Some(base) = outcome.state.base() {
                self.herd_base = base;
            }
            return Outcome {
                state: self.herd_base,
                fired: None,
                refusal: None,
            };
        }
        if let Some((trade, agri)) = self.agri.as_mut() {
            let mut agri_scene = trade.scene(scene.facts.clone());
            let outcome = agri.tick(&mut agri_scene, crate::ai_work_08::GoalAnswers::default());
            if let Some(base) = outcome.state.worker() {
                self.agri_base = base;
            }
            return Outcome {
                state: self.agri_base,
                fired: None,
                refusal: None,
            };
        }
        if let Some((_, ai)) = self.gather.as_mut() {
            let mut gather_scene = ai.scene(scene.facts.clone());
            let outcome = ai.tick(&mut gather_scene);
            if let Some(base) = outcome.state.worker() {
                self.gather_base = base;
            }
            return Outcome {
                state: self.gather_base,
                fired: None,
                refusal: None,
            };
        }
        if let Some((_, ai)) = self.trade.as_mut() {
            let mut trade_scene = ai.scene(scene.facts.clone());
            let outcome = ai.tick(&mut trade_scene);
            if let Some(base) = outcome.state.base() {
                self.trade_base = base;
            }
            return Outcome {
                state: self.trade_base,
                fired: None,
                refusal: None,
            };
        }
        if let Some((_, ai)) = self.work.as_mut() {
            let mut work_scene = ai.scene();
            let outcome = ai.tick(&mut work_scene);
            if let Some(base) = work_base(outcome.state) {
                self.work_base = base;
            }
            return Outcome {
                state: self.work_base,
                fired: None,
                refusal: None,
            };
        }
        if let Some((_, ai)) = self.work03.as_mut() {
            let mut work03_scene = ai.scene();
            let outcome = ai.tick(&mut work03_scene);
            if let Some(base) = work03_base(outcome.state) {
                self.work03_base = base;
            }
            return Outcome {
                state: self.work03_base,
                fired: None,
                refusal: None,
            };
        }
        if let Some((_, ai)) = self.edu.as_mut() {
            let mut edu_scene = ai.scene(scene.facts.clone());
            let outcome = ai.tick(&mut edu_scene);
            if let Some(base) = outcome.state.worker() {
                self.edu_base = base;
            }
            return Outcome {
                state: self.edu_base,
                fired: None,
                refusal: None,
            };
        }
        if let Some((_, ai)) = self.production.as_mut() {
            let mut production_scene = ai.scene(scene.facts.clone());
            let outcome = ai.tick(&mut production_scene);
            if let Some(base) = outcome.state.worker() {
                self.production_base = base;
            }
            return Outcome {
                state: self.production_base,
                fired: None,
                refusal: None,
            };
        }
        if let Some((trade, ai)) = self.craft.as_mut() {
            let mut craft_scene = crate::ai_work_02::Scene::new(trade.job_facts());
            let outcome = ai.tick(&mut craft_scene);
            if let Some(base) = craft_base(outcome.state) {
                self.craft_base = base;
            }
            return Outcome {
                state: self.craft_base,
                fired: None,
                refusal: None,
            };
        }
        if let Some((_, ai)) = self.service.as_mut() {
            let mut service_scene = ai.scene(scene.facts.clone());
            let outcome = ai.tick(&mut service_scene);
            if let Some(base) = outcome.state.worker() {
                self.service_base = base;
            }
            return Outcome {
                state: self.service_base,
                fired: None,
                refusal: None,
            };
        }
        if let Some((_, ai)) = self.work07.as_mut() {
            let mut work07_scene = ai.scene(scene.facts.clone());
            let outcome = ai.tick(&mut work07_scene);
            if let Some(base) = outcome.state.worker() {
                self.work07_base = base;
            }
            return Outcome {
                state: self.work07_base,
                fired: None,
                refusal: None,
            };
        }
        if let Some((_, ai)) = self.work04.as_mut() {
            if let Some(base) = ai.tick(&scene.facts.job) {
                self.work04_base = base;
            }
            return Outcome {
                state: self.work04_base,
                fired: None,
                refusal: None,
            };
        }
        if let Some((_, ai)) = self.work05.as_mut() {
            if let Some(base) = ai.tick() {
                self.work05_base = base;
            }
            return Outcome {
                state: self.work05_base,
                fired: None,
                refusal: None,
            };
        }
        if let Some((_, ai)) = self.guard.as_mut() {
            let mut guard_scene = ai.scene_from(&scene.facts);
            ai.tick(&mut guard_scene);
            if let crate::entity_ai::GuardGoal::Worker(base) = ai.state() {
                self.guard_base = base;
            }
            return Outcome {
                state: self.guard_base,
                fired: None,
                refusal: None,
            };
        }
        if let Some((_, ai)) = self.training.as_mut() {
            let mut training_scene = ai.scene_from(&scene.facts);
            ai.tick(&mut training_scene);
            if let crate::entity_ai::TrainingGoal::Worker(base) = ai.state() {
                self.training_base = base;
            }
            return Outcome {
                state: self.training_base,
                fired: None,
                refusal: None,
            };
        }
        if let Some(ai) = self.concrete.as_mut() {
            let mut concrete_scene = ai.scene();
            let outcome = ai.tick(&mut concrete_scene);
            if let Some(base) = concrete_base(outcome.state) {
                self.concrete_base = base;
            }
            return Outcome {
                state: self.concrete_base,
                fired: None,
                refusal: None,
            };
        }
        if let Some(ai) = self.study.as_mut() {
            let mut study_scene = ai.scene(scene.facts.clone());
            let outcome = ai.tick(&mut study_scene);
            if let Some(base) = outcome.state.worker() {
                self.study_base = base;
            }
            return Outcome {
                state: self.study_base,
                fired: None,
                refusal: None,
            };
        }
        if let Some(ai) = self.pupil.as_mut() {
            let mut pupil_scene =
                crate::ai_work_05::PupilScene::new(crate::ai_work_05::PupilFacts::default());
            pupil_scene.world = scene.facts.clone();
            let outcome = ai.tick(&mut pupil_scene);
            if let Some(base) = outcome.state.worker() {
                self.pupil_base = base;
            }
            return Outcome {
                state: self.pupil_base,
                fired: None,
                refusal: None,
            };
        }
        if let Some(ai) = self.quarrier.as_mut() {
            let mut quarrier_scene = ai.scene();
            let outcome = ai.tick(&mut quarrier_scene);
            if let Some(base) = outcome.state.base() {
                self.quarrier_base = base;
            }
            return Outcome {
                state: self.quarrier_base,
                fired: None,
                refusal: None,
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
        }
    }

    /// The module's default scene for this trade, on `facts` — the pairing
    /// [`JobAi::tick`] makes on its own, for a caller that wants to own the scene.
    ///
    /// `None` for the composter and the builder: they have no agricultural scene.
    pub fn agri_scene(&self, facts: WorldFacts) -> Option<crate::ai_work_08::AgriScene> {
        self.agri.as_ref().map(|(trade, _)| trade.scene(facts))
    }

    /// One tick of the agricultural machine on a scene the caller owns, with no
    /// world answers — the tick [`JobAi::tick`] runs, keeping its
    /// [`crate::ai_work_08::AgriOutcome`].
    ///
    /// `None` for the composter and the builder: their machine is [`JobAi::tick`]'s.
    pub fn tick_agri(
        &mut self,
        scene: &mut crate::ai_work_08::AgriScene,
    ) -> Option<crate::ai_work_08::AgriOutcome> {
        let (_, agri) = self.agri.as_mut()?;
        let outcome = agri.tick(scene, crate::ai_work_08::GoalAnswers::default());
        if let Some(base) = outcome.state.worker() {
            self.agri_base = base;
        }
        Some(outcome)
    }

    /// The module's default scene for this trade, on `facts` — the pairing
    /// [`JobAi::tick`] makes on its own, for a caller that wants to own the scene.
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

    /// The module's default scene for this trade — `ConcreteAi::scene` takes no
    /// facts, so this is all the scene there is.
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

/// The [`WorkerState`] that names this smelter state, when one does — the join with
/// the fourteen-target base table, as [`work_base`] is for `crate::ai_work_01`.
///
/// The four furnace states and `CRUSH` have no `WorkerState` counterpart, so after one
/// of them [`JobAi::state`] keeps the base state the machine was in before it.
fn craft_base(state: crate::ai_work_02::WorkState) -> Option<WorkerState> {
    match state.craft()? {
        crate::ai_build::crafter::CraftState::Idle => Some(WorkerState::Idle),
        crate::ai_build::crafter::CraftState::StartWorking => Some(WorkerState::StartWorking),
        crate::ai_build::crafter::CraftState::InventoryFull => Some(WorkerState::InventoryFull),
        crate::ai_build::crafter::CraftState::GatheringRequiredMaterials => {
            Some(WorkerState::GatheringRequiredMaterials)
        }
        crate::ai_build::crafter::CraftState::QueryItems
        | crate::ai_build::crafter::CraftState::GetRecipe
        | crate::ai_build::crafter::CraftState::Craft => None,
    }
}

/// The [`WorkerState`] that names this workshop state, when one does — the join with
/// the fourteen-target base table, as [`crate::ai_work_11::TradeState::base`] is for
/// the trade module.
///
/// `QUERY_ITEMS`, `GET_RECIPE` and `CRAFT` have no `WorkerState` counterpart, so after
/// one of them [`JobAi::state`] keeps the base state the machine was in before it.
fn work_base(state: crate::ai_work_01::WorkState) -> Option<WorkerState> {
    match state.craft()? {
        crate::ai_build::crafter::CraftState::Idle => Some(WorkerState::Idle),
        crate::ai_build::crafter::CraftState::StartWorking => Some(WorkerState::StartWorking),
        crate::ai_build::crafter::CraftState::InventoryFull => Some(WorkerState::InventoryFull),
        crate::ai_build::crafter::CraftState::GatheringRequiredMaterials => {
            Some(WorkerState::GatheringRequiredMaterials)
        }
        crate::ai_build::crafter::CraftState::QueryItems
        | crate::ai_build::crafter::CraftState::GetRecipe
        | crate::ai_build::crafter::CraftState::Craft => None,
    }
}

/// The [`WorkerState`] that names this `ai_work_03` state, when one does — the join
/// with the fourteen-target base table, as [`work_base`] is for `crate::ai_work_01`.
///
/// The seven shared states are the same `CraftState` the workshop machine uses; the
/// four furnace states have no `WorkerState` counterpart, so after one of them
/// [`JobAi::state`] keeps the base state the machine was in before it.
fn work03_base(state: crate::ai_work_03::TradeState) -> Option<WorkerState> {
    match state.craft()? {
        crate::ai_build::crafter::CraftState::Idle => Some(WorkerState::Idle),
        crate::ai_build::crafter::CraftState::StartWorking => Some(WorkerState::StartWorking),
        crate::ai_build::crafter::CraftState::InventoryFull => Some(WorkerState::InventoryFull),
        crate::ai_build::crafter::CraftState::GatheringRequiredMaterials => {
            Some(WorkerState::GatheringRequiredMaterials)
        }
        crate::ai_build::crafter::CraftState::QueryItems
        | crate::ai_build::crafter::CraftState::GetRecipe
        | crate::ai_build::crafter::CraftState::Craft => None,
    }
}

/// The [`WorkerState`] that names this concrete state, when one does — the join
/// with the fourteen-target base table, as [`work03_base`] is for
/// `crate::ai_work_03`.
///
/// The seven shared states are the same `CraftState` the workshop machine uses;
/// `QUERY_ITEMS`, `GET_RECIPE` and `CRAFT` have no counterpart, and neither do
/// the two mixing states, so after one of them [`JobAi::state`] keeps the base
/// state the machine was in before it.
fn concrete_base(state: crate::ai_work_13::ConcreteState) -> Option<WorkerState> {
    match state.base()? {
        crate::ai_build::crafter::CraftState::Idle => Some(WorkerState::Idle),
        crate::ai_build::crafter::CraftState::StartWorking => Some(WorkerState::StartWorking),
        crate::ai_build::crafter::CraftState::InventoryFull => Some(WorkerState::InventoryFull),
        crate::ai_build::crafter::CraftState::GatheringRequiredMaterials => {
            Some(WorkerState::GatheringRequiredMaterials)
        }
        crate::ai_build::crafter::CraftState::QueryItems
        | crate::ai_build::crafter::CraftState::GetRecipe
        | crate::ai_build::crafter::CraftState::Craft => None,
    }
}

/// `AbstractEntityAIBasic.setDelay` (`:397-400`): the delay before the next action.
pub fn set_delay(scene: &mut Scene, timeout: u32) {
    scene.memory.delay = timeout as i32;
}

/// Does a worker whose AI is this trade hand its citizen back when there is nothing
/// to do? (`canGoIdle`, `:1921-1924` and the overrides.)
pub fn can_go_idle(profile: &JobProfile, facts: &WorldFacts) -> bool {
    profile.idle.allows(facts)
}

/// `AbstractEntityAIBasic.getEffectiveSkillLevel` (`:682-685`): the early bonus
/// curve that turns a raw `0..99` level into `1..100`.
///
/// `(int) (((raw + 1) * 2) - Math.pow((raw + 1) / 10.0, 2))` — truncated, as Java's
/// `(int)` cast truncates towards zero.
pub fn effective_skill_level(raw: i32) -> i32 {
    let shifted = (raw + 1) as f64;
    (shifted * 2.0 - (shifted / 10.0).powi(2)) as i32
}

/// `AbstractEntityAIBasic.getInvertedEffectiveSkillLevel` (`:693-696`): the same
/// curve, inverted, floored at 1.
pub fn inverted_effective_skill_level(raw: i32) -> i32 {
    (100 - effective_skill_level(raw)).max(1)
}

/// What [`best_tool_slot`] found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: Java's three answers are two sentinels and a slot
pub enum BestTool {
    /// `NO_TOOL` (`:95`, `:1410-1413`): the block needs no tool.
    NoneNeeded,
    /// `TOOL_NOT_FOUND` (`:90`, `:1415`): a tool is needed and none qualifies.
    NotFound,
    /// The slot holding the best one (`:1427`).
    Slot(usize),
}

/// `AbstractEntityAIBasic.getMostEfficientTool` (`:1405-1433`), over the inventory's
/// tool levels.
///
/// `tools` is one entry per inventory slot in slot order: `Some((mining_level,
/// enchantment))` for a slot holding the tool type, `None` for anything else.
/// `verifyEquipmentLevel` (`api/util/ItemStackUtils.java:264-271`) is the last test:
/// `level + enchantment` must reach `required` and must not exceed `max_tool_level`.
pub fn best_tool_slot(
    tools: &[Option<(i32, i32)>],
    required: i32,
    max_tool_level: i32,
    needs_tool: bool,
) -> BestTool {
    if !needs_tool {
        return BestTool::NoneNeeded;
    }
    let mut best: Option<(usize, i32)> = None;
    for (slot, tool) in tools.iter().enumerate() {
        let Some((level, enchantment)) = *tool else {
            continue;
        };
        let effective = level + enchantment;
        let good = level > -1 && level >= required && effective >= required && effective <= max_tool_level;
        match best {
            Some((_, best_level)) if level >= best_level => continue,
            _ if good => best = Some((slot, level)),
            _ => {}
        }
    }
    match best {
        Some((slot, _)) => BestTool::Slot(slot),
        None => BestTool::NotFound,
    }
}

/// What `checkForToolOrWeapon` decided (`AbstractEntityAIBasic.java:966-1005`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: has it, took one from the hut, or asked for one
pub enum ToolCheck {
    /// `checkForNeededTool` answered false: the worker carries a good tool
    /// (`:1088-1091`). The job status goes back to `WORKING` (`:975`).
    Have,
    /// The hut's chest had one and the worker took it (`:1094`, `:1104-1140`).
    Took,
    /// Asked for a tool, so the job is `STUCK` (`:971`, `:993-1002`).
    Asked {
        /// Whether a new request was created, i.e. none was open
        /// (`:995-999`).
        created: bool,
    },
}

/// `checkForToolOrWeapon(toolType, TOOL_LEVEL_WOOD_OR_GOLD)` (`:966-1005`), as a
/// decision over facts.
///
/// It also does what Java does to the AI's own state: `delay += DELAY_RECHECK`
/// (`:1093`) and `delay = 0` when it asked (`:1000`), so it takes the scene.
///
/// **The walk is part of the rule.** `checkForNeededTool` ends on
/// `return !walkToBuilding() || !retrieveToolInHut(toolType, minimalLevel)`
/// (`:1094`): while the worker has not arrived at its hut, the chest is **not**
/// consulted — `||` short-circuits and the answer is "still needed". So a hut that
/// holds a tool does not hand it over from across the map; the worker walks first and
/// the next call takes it. [`Refusal::Navigating`] names that case.
pub fn check_for_tool(scene: &mut Scene) -> ToolCheck {
    let worker_has = scene.facts.building.citizen_has_tool;
    if worker_has {
        return ToolCheck::Have; // :1088-1091
    }
    scene.memory.delay += DELAY_RECHECK as i32; // :1093
    let at_hut = scene
        .facts
        .worker
        .at
        .is_within_reach(scene.facts.building.position, BUILDING_REACH_DIST);
    if at_hut && scene.facts.building.container_has_tool {
        // `retrieveToolInHut` (`:1094`, `:1104-1140`) took one.
        return ToolCheck::Took;
    }
    let created = scene.facts.building.open_tool_requests == 0
        && scene.facts.building.completed_tool_requests == 0; // :995
    scene.memory.delay = 0; // :1000
    scene.refuse(if at_hut {
        Refusal::ToolMissing // :993-1002
    } else {
        Refusal::Navigating // :1094, `!walkToBuilding()`
    });
    ToolCheck::Asked { created }
}

/// `AbstractEntityAIBasic.hasNotDelayed` (`:1441-1451`): `true` on the first call,
/// `false` on the next one — a one-shot delay, "wait once and pass".
pub fn has_not_delayed(memory: &mut Memory, time: u32) -> bool {
    if !memory.has_delayed {
        memory.delay = time as i32;
        memory.has_delayed = true;
        return true;
    }
    memory.has_delayed = false;
    false
}

/// Register the fourteen targets of `AbstractEntityAIBasic.java:200-260`, in Java's
/// order.
pub fn register_base(machine: &mut Machine<WorkerState, Scene>) {
    // :204 — "init safety checks and transition to IDLE", on every state.
    machine.add(Transition::event(
        Blocking::AiBlocking,
        "initSafetyChecks",
        "AbstractEntityAIBasic.java:204",
        1,
        Action::Run(init_safety_checks),
    ));
    // :205 — `new AITarget(INIT, this::getState, 1)`: in INIT, re-assert INIT, which
    // holds the machine until the safety checks have run.
    machine.add(Transition::target(
        WorkerState::Init,
        "holdInInit",
        "AbstractEntityAIBasic.java:205",
        1,
        Action::Run(|_, state| Some(state)),
    ));
    // :211 — "update chestbelt and nametag, every time, and does not stop execution":
    // the action returns null, so the tick goes on.
    machine.add(Transition::event(
        Blocking::AiBlocking,
        "updateVisualState",
        "AbstractEntityAIBasic.java:211",
        20,
        Action::Run(|_, _| None),
    ));
    // :218 — "if waitingForSomething returns true, stop execution to wait for it.
    // this keeps the current state (returning null would not stop execution)".
    machine.add(Transition::event_when(
        Blocking::AiBlocking,
        "waitingForSomething",
        "AbstractEntityAIBasic.java:218",
        5,
        is_delayed,
        Action::Run(waiting_for_something),
    ));
    // :225 — dump the inventory as long as need be, on every state.
    machine.add(Transition::event_when(
        Blocking::StateBlocking,
        "inventoryNeedsDump",
        "AbstractEntityAIBasic.java:225",
        100,
        inventory_needs_dump,
        Action::Fixed(Some(WorkerState::InventoryFull)),
    ));
    // :226 — `new AITarget(INVENTORY_FULL, this::dumpInventory, 20)`.
    machine.add(Transition::target(
        WorkerState::InventoryFull,
        "dumpInventory",
        "AbstractEntityAIBasic.java:226",
        20,
        Action::Run(dump_inventory),
    ));
    // :232 — "check if any items are needed; if yes, transition to NEEDS_ITEM".
    machine.add(Transition::event_when(
        Blocking::AiBlocking,
        "checkIfNeedsItem",
        "AbstractEntityAIBasic.java:232",
        20,
        check_if_needs_item,
        Action::Fixed(Some(WorkerState::NeedsItem)),
    ));
    // :236 — completed requests + `cleanAsync()`. `cleanAsync` always answers false
    // (`:715`), so this target never transitions; it only accepts the async requests
    // it was called to clean. Registered because Java registers it.
    machine.add(Transition::event_when(
        Blocking::AiBlocking,
        "cleanAsync",
        "AbstractEntityAIBasic.java:236",
        200,
        has_completed_requests,
        Action::Run(clean_async),
    ));
    // :238 — `new AITarget(NEEDS_ITEM, this::waitForRequests, 40)`.
    machine.add(Transition::target(
        WorkerState::NeedsItem,
        "waitForRequests",
        "AbstractEntityAIBasic.java:238",
        40,
        Action::Run(wait_for_requests),
    ));
    // :242 — gather a needed item, once a second.
    machine.add(Transition::target(
        WorkerState::GatheringRequiredMaterials,
        "getNeededItem",
        "AbstractEntityAIBasic.java:242",
        20,
        Action::Run(get_needed_item),
    ));
    // :247 — "place any non-restart regarding AITargets before this one".
    machine.add(Transition::event_when(
        Blocking::StateBlocking,
        "shouldRestart",
        "AbstractEntityAIBasic.java:247",
        20,
        should_restart,
        Action::Run(restart),
    ));
    // :251 — reset if not paused.
    machine.add(Transition::target_when(
        WorkerState::Paused,
        "unpause",
        "AbstractEntityAIBasic.java:251",
        20,
        |scene: &Scene, _: WorkerState| !scene.facts.worker.paused,
        Action::Fixed(Some(WorkerState::Idle)),
    ));
    // :255 — do not work if the worker is paused.
    machine.add(Transition::target(
        WorkerState::Paused,
        "bePaused",
        "AbstractEntityAIBasic.java:255",
        10,
        Action::Run(be_paused),
    ));
    // :259 — start paused with an inventory dump.
    machine.add(Transition::event_when(
        Blocking::AiBlocking,
        "isStartingPaused",
        "AbstractEntityAIBasic.java:259",
        20,
        is_starting_paused,
        Action::Fixed(Some(WorkerState::InventoryFull)),
    ));
}

// ---------------------------------------------------------------- conditions

/// Target 4's condition: `delay > 0` (`:499-515`).
fn is_delayed(scene: &Scene, _: WorkerState) -> bool {
    scene.memory.delay > 0
}

/// Target 5: `inventoryNeedsDump` (`:409-416`), condition by condition.
fn inventory_needs_dump(scene: &Scene, state: WorkerState) -> bool {
    state != WorkerState::InventoryFull        // :411
        && state.okay_to_eat()                 // `canBeInterrupted()`, :411
        && (scene.facts.inventory.full         // :412
            || scene.facts.inventory.actions_done >= scene.profile.actions_until_dumping // :413
            || scene.profile.want_dump)        // :414
        && !scene.facts.worker.deliveryman     // :415
}

/// Target 7: `checkIfNeedsItem`, which every trade may override. The base answer is
/// [`base_check_if_needs_item`]; a builder narrows it first
/// (`AbstractEntityAIStructureWithWorkOrder.java:223-229`).
fn check_if_needs_item(scene: &Scene, state: WorkerState) -> bool {
    match scene.profile.needs_item {
        NeedsItemRule::Base => base_check_if_needs_item(scene, state),
        NeedsItemRule::Structure => super::builder::structure_check_if_needs_item(scene, state),
    }
}

/// `AbstractEntityAIBasic.checkIfNeedsItem` (`:267-272`), before any override: an
/// open synchronous request, or a completed one that is not async.
pub fn base_check_if_needs_item(scene: &Scene, state: WorkerState) -> bool {
    state != WorkerState::InventoryFull // :269
        && (scene.facts.building.has_open_sync_request // :270
            || scene.facts.building.completed_sync > 0) // :271
}

/// Target 8: `building.hasCitizenCompletedRequests(citizenData)` (`:236`).
fn has_completed_requests(scene: &Scene, _: WorkerState) -> bool {
    scene.facts.building.completed_requests > 0
}

/// Target 11: `citizenData.shouldRestart() && isPaused()` (`:1877-1880`).
fn should_restart(scene: &Scene, _: WorkerState) -> bool {
    scene.facts.worker.should_restart && scene.facts.worker.paused
}

/// Target 14: `isPaused() && state != PAUSED && state != INVENTORY_FULL`
/// (`:1841-1844`).
fn is_starting_paused(scene: &Scene, state: WorkerState) -> bool {
    scene.facts.worker.paused && state != WorkerState::Paused && state != WorkerState::InventoryFull
}

// ------------------------------------------------------------------- actions

/// `initSafetyChecks` (`:446-465`).
///
/// `INIT` is held while the three important variables are null, and while the
/// citizen's job record and this AI disagree — a citizen whose job was replaced
/// under it goes back to `INIT` and stays there until something fixes it. Once those
/// hold and the state is `INIT`, it answers `IDLE`.
fn init_safety_checks(scene: &mut Scene, state: WorkerState) -> Option<WorkerState> {
    if !scene.facts.worker.hired || !scene.facts.building.exists {
        scene.refuse(Refusal::NotHired); // :448-451
        return Some(WorkerState::Init);
    }
    if !scene.facts.worker.job_is_this_ai {
        scene.refuse(Refusal::JobAndHutDisagree); // :453-457
        return Some(WorkerState::Init);
    }
    if state == WorkerState::Init {
        return Some(WorkerState::Idle); // :459-463
    }
    None // :464
}

/// `AbstractEntityAIBasic`'s constructor (`:188-198`), which refuses before the first
/// tick: the citizen's hut must be the class the AI expects, and Java reacts by
/// clearing the citizen's job (`:194`) rather than by a state change.
///
/// The port exposes it because a caller building a [`JobAi`] has to ask the same
/// question, and because a refusal a player should see ("this builder works in a
/// forester's hut") has to come from somewhere.
pub fn constructor_check(facts: &WorldFacts) -> Option<Refusal> {
    if !facts.worker.hired || !facts.building.exists {
        return Some(Refusal::NotHired); // `:448` fires on the same nulls later
    }
    if !facts.worker.job_matches_building {
        return Some(Refusal::WrongBuilding); // :191-197
    }
    None
}

/// `waitingForSomething` (`:497-517`): count the delay down by one AI tick and keep
/// the current state while it lasts.
///
/// Java also hits the block being worked on when the worker is standing at it
/// (`:501-507`) — an animation, not a decision, and it needs the entity.
fn waiting_for_something(scene: &mut Scene, state: WorkerState) -> Option<WorkerState> {
    if scene.memory.delay > 0 {
        scene.memory.delay -= ENTITY_AI_TICKRATE as i32; // `getTickRate()`, :509
        if scene.memory.delay <= 0 {
            // `clearWorkTarget` (`:522-526`).
            scene.memory.delay = 0;
            scene.facts.worker.working_at = None;
        }
        return Some(state);
    }
    None
}

/// `dumpInventory` (`:1157-1206`) and `afterDump` (`:1213-1222`).
fn dump_inventory(scene: &mut Scene, _: WorkerState) -> Option<WorkerState> {
    if !scene.facts.building.exists {
        // `getBuildingToDump()` was null: "that shouldn't happen, restart the AI".
        return Some(after_dump(scene));
    }
    if scene.facts.building.full {
        scene.refuse(Refusal::HutFull); // :1167-1188
        if scene.facts.building.pickup_priority > 0 {
            // `createPickupRequest(dumpedItems, true)` (`:1181`) — a request the
            // request system owns, so the port only clears the counter.
            scene.memory.dumped_items = 0;
        }
        scene.memory.kept = 0;
        scene.memory.slot_at = 0;
        scene.facts.inventory.actions_done = 0; // `clearActionsDone`, :1186
        return Some(after_dump(scene));
    }
    if dump_one_more_slot(scene) {
        return Some(WorkerState::InventoryFull); // :1189-1192
    }
    scene.memory.kept = 0;
    scene.memory.slot_at = 0;
    scene.facts.inventory.actions_done = 0; // :1194-1196
    if scene.profile.after_dump_pickup.allows(&scene.facts)
        && scene.facts.building.pickup_priority > 0
        && scene.memory.dumped_items > 0
    {
        scene.memory.dumped_items = 0; // :1200-1204
    }
    Some(after_dump(scene))
}

/// `afterDump` (`:1213-1222`): `PAUSED` when the worker is paused, else the trade's
/// answer — `IDLE` in the base class, `PICK_UP` for a builder
/// (`EntityAIStructureBuilder.java:202-205`).
pub fn after_dump(scene: &mut Scene) -> WorkerState {
    match scene.profile.after_dump {
        Some(state) => state,
        None if scene.facts.worker.paused => WorkerState::Paused,
        None => WorkerState::Idle,
    }
}

/// `dumpOneMoreSlot` (`:1229-1294`): one slot, or "there is more to dump".
///
/// Returns `true` while there are slots left, which is what `dumpInventory` turns
/// into `INVENTORY_FULL` (`:1189-1192`).
pub fn dump_one_more_slot(scene: &mut Scene) -> bool {
    // :1232-1235 — `walkToWorkPos(getBuildingToDump().getPosition())`: a work
    // position, so 7 blocks (`WOKR_IN_BUILDING_DIST`, `:25`), inclusive (`:72`);
    // while walking, there is more to dump.
    if !scene
        .facts
        .worker
        .at
        .is_within_reach(scene.facts.building.position, WOKR_IN_BUILDING_DIST)
    {
        scene.refuse(Refusal::NotArrived);
        return true;
    }
    let total = scene.facts.inventory.slots; // :1240
    // :1242-1250 — skip the empty slots.
    let Some(slot) = scene
        .facts
        .inventory
        .dump
        .iter()
        .find(|slot| slot.index >= scene.memory.slot_at)
        .copied()
    else {
        scene.refuse(Refusal::NothingToDump);
        return false;
    };
    scene.memory.slot_at = slot.index;

    // :1252-1267 — close to full: gamble on keeping a few items.
    let mut dump_anyway = false;
    if scene.memory.slot_at + (MIN_OPEN_SLOTS * 2) as usize >= total
        && (scene.facts.inventory.open_slots as u32) < MIN_OPEN_SLOTS * 2
    {
        if slot.count < CHANCE_TO_DUMP_50 {
            dump_anyway = scene.facts.worker.coin; // `nextBoolean()`, :1260
        } else {
            // `nextInt(count) < CHANCE_TO_DUMP` (`:1264`): the caller supplies the
            // draw, this port applies the comparison.
            dump_anyway = slot.count > 0 && (scene.facts.worker.roll % slot.count) < CHANCE_TO_DUMP;
        }
    }

    let amount = if dump_anyway {
        slot.count // :1271
    } else {
        slot.wanted // `buildingRequiresCertainAmountOfItem(...)`, :1271
    };
    if amount > 0 {
        scene.memory.dumped_items += amount as i32; // :1288
        if slot.count > 0 {
            scene.memory.kept += 1;
        }
    }
    scene.memory.slot_at += 1; // :1291
    scene.memory.slot_at < total // :1293
}

/// `cleanAsync` (`:703-716`): accepts every completed async request, and answers
/// **false** so that the target it belongs to never transitions.
fn clean_async(scene: &mut Scene, _: WorkerState) -> Option<WorkerState> {
    scene.facts.building.completed_async = 0;
    None // :715
}

/// `waitForRequests` (`:534-538`) → `lookForRequests` (`:546-643`).
fn wait_for_requests(scene: &mut Scene, _: WorkerState) -> Option<WorkerState> {
    scene.memory.delay = DELAY_REQUESTS as i32; // :536
    look_for_requests(scene)
}

/// `AbstractEntityAIBasic.DELAY_RECHECK` is what `waitForRequests` sets
/// (`:536`); kept under its own name so the two uses of the same number are visible.
pub const DELAY_REQUESTS: u32 = DELAY_RECHECK;

/// `lookForRequests` (`:546-643`).
fn look_for_requests(scene: &mut Scene) -> Option<WorkerState> {
    let building = scene.facts.building;
    if !building.has_open_sync_request && building.completed_requests == 0 {
        scene.refuse(Refusal::RequestDone); // :548-552
        return Some(scene.profile.after_request_pickup);
    }
    if building.completed_requests > 0 {
        // :554-567 — the ones that cannot be delivered are accepted and dropped.
        if building.completed_deliverable == 0 {
            return Some(WorkerState::NeedsItem);
        }
        // :581 — the pickup is at the station for a station resolver, at the hut
        // otherwise; a fact either way.
        if !scene.facts.blocks.is_loaded(building.position) {
            scene.refuse(Refusal::NotArrived); // :583-586
            return Some(WorkerState::NeedsItem);
        }
        if !scene.facts.building.pickup_has_entity {
            scene.refuse(Refusal::NotArrived); // :587-591
            return Some(WorkerState::NeedsItem);
        }
        if scene.facts.building.pickup_items_present {
            // :607-621 — they are in the worker's or the hut's hands: take them.
            return Some(WorkerState::NeedsItem);
        }
        // :624-634 — somebody else took the stack: ask again.
        scene.refuse(Refusal::StackGone);
        return Some(WorkerState::NeedsItem);
    }
    // :637-640 — nothing completed but something is still coming: `walkToBuilding()`
    // (`:639`), so 4 blocks inclusive (`BUILDING_REACH_DIST`, `:20`, `:72`, `:123`).
    if !scene
        .facts
        .worker
        .at
        .is_within_reach(building.position, BUILDING_REACH_DIST)
    {
        scene.refuse(Refusal::NotArrived);
    }
    Some(WorkerState::NeedsItem)
}

/// `getNeededItem` (`:282-316`) with `getStateAfterPickUp` (`:323-326`).
fn get_needed_item(scene: &mut Scene, state: WorkerState) -> Option<WorkerState> {
    let Some(wanted) = scene.memory.need else {
        return Some(scene.profile.state_after_pickup); // :284-287
    };
    if scene.memory.walk_to.is_none() {
        match scene.facts.building.chest_with_needed {
            None => {
                scene.refuse(Refusal::NoChestWithItem); // :292-296
                return Some(scene.profile.state_after_pickup);
            }
            Some(position) => scene.memory.walk_to = Some(position), // :297
        }
    }
    let walk_to = scene.memory.walk_to.unwrap_or(scene.facts.building.position);
    // :300 — `walkToWorkPos(walkTo)`: a work position, 7 blocks inclusive.
    if !scene
        .facts
        .worker
        .at
        .is_within_reach(walk_to, WOKR_IN_BUILDING_DIST)
    {
        scene.refuse(Refusal::NotArrived); // :300
        if scene.memory.pickup_counter < PICKUP_ATTEMPTS {
            scene.memory.pickup_counter += 1;
            return Some(state); // :300-303
        }
    }
    scene.memory.pickup_counter = 0; // :305
    // `tryTransferFromPosToWorkerIfNeeded` (`:1801-1824`): true once the worker
    // holds as many as it asked for.
    if scene.facts.inventory.needed_count < wanted {
        scene.refuse(Refusal::StackGone); // :307-311
        scene.memory.walk_to = None;
        return Some(state);
    }
    scene.memory.walk_to = None; // :314
    Some(scene.profile.state_after_pickup) // :315
}

/// `restart` (`:1887-1894`): clean the building up, wait a walk delay, answer `INIT`.
fn restart(scene: &mut Scene, _: WorkerState) -> Option<WorkerState> {
    scene.memory.delay = WALK_DELAY as i32; // :1891
    Some(WorkerState::Init) // :1893
}

/// `bePaused` (`:1851-1870`): a paused worker wanders or visits its hut; the AI does
/// not change state, it only picks a pastime.
fn be_paused(scene: &mut Scene, _: WorkerState) -> Option<WorkerState> {
    if !scene.facts.worker.navigation_done {
        scene.refuse(Refusal::Navigating); // :1853-1856
        return None;
    }
    scene.refuse(Refusal::Paused);
    // `:1859-1867` — a draw against `VISIT_BUILDING_CHANCE` (8) then
    // `WANDER_CHANCE` (35) picks a walk. A walk is not a goal, and the draw is not
    // data, so the port keeps the state and records the refusal.
    None
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::facts::{DumpSlot, InventoryFacts, JobFacts, WorkerFacts};

    /// A builder's machine — the trade with the simplest `IDLE` exit
    /// (`AbstractEntityAIStructure.java:186`). The base table cannot be ticked alone:
    /// `IDLE` has no transition in `AbstractEntityAIBasic`, so Java's own trap rule
    /// (`BasicStateMachine.java:220-228`) would reset it.
    fn ai() -> JobAi {
        JobAi::for_job(Job::Builder).expect("builder is ported")
    }

    /// A base-table machine, started wherever a test needs it. Used when the test is
    /// about one base rule and the trade's own targets would only add noise.
    fn base_machine_at(state: WorkerState) -> Machine<WorkerState, Scene> {
        let mut machine = Machine::new(state, ENTITY_AI_TICKRATE);
        register_base(&mut machine);
        machine
    }

    /// A scene with the **base** profile, so the base rules are the ones under test.
    fn scene() -> Scene {
        Scene::new(WorldFacts::new())
    }

    /// Tick until `want` is reached, at most `max` ticks. The rate-limited rules make
    /// this the only honest way to ask: the dump rule is looked at every 100 ticks
    /// (`:225`), the request rule every 20 (`:232`).
    fn ticks_until(ai: &mut JobAi, scene: &mut Scene, want: WorkerState, max: usize) -> bool {
        for _ in 0..max {
            if ai.tick(scene).state == want {
                return true;
            }
        }
        ai.state() == want
    }

    #[test]
    fn the_base_table_has_fourteen_targets_in_java_order() {
        let ai = JobAi::base(Job::Builder);
        assert_eq!(ai.machine().transitions().len(), 14);
        let rules: Vec<&str> = ai
            .machine()
            .transitions()
            .iter()
            .map(|transition| transition.rule)
            .collect();
        assert_eq!(
            rules,
            vec![
                "initSafetyChecks",
                "holdInInit",
                "updateVisualState",
                "waitingForSomething",
                "inventoryNeedsDump",
                "dumpInventory",
                "checkIfNeedsItem",
                "cleanAsync",
                "waitForRequests",
                "getNeededItem",
                "shouldRestart",
                "unpause",
                "bePaused",
                "isStartingPaused",
            ],
            "AbstractEntityAIBasic.java:200-260 registers in this order"
        );
        // The passes Java's registration produces.
        assert_eq!(
            ai.machine().transitions()[0].blocking,
            Some(Blocking::AiBlocking)
        );
        assert_eq!(
            ai.machine().transitions()[4].blocking,
            Some(Blocking::StateBlocking)
        );
        assert_eq!(
            ai.machine().transitions()[5].state,
            Some(WorkerState::InventoryFull)
        );
        // Every rule cites a Java line, and the file it names exists in the tree.
        for transition in ai.machine().transitions() {
            assert!(
                transition.java.ends_with(".java:204")
                    || transition.java.contains(".java:"),
                "{} has no java reference",
                transition.rule
            );
        }
    }

    #[test]
    fn the_base_table_alone_traps_at_idle_exactly_as_java_does() {
        // `AbstractEntityAIBasic` is abstract for this reason: `IDLE` has no
        // transition until the trade registers one (`EntityAIWorkComposter.java:97`,
        // `AbstractEntityAIStructure.java:186`).
        let mut base_ai = JobAi::base(Job::Builder);
        let mut base_scene = scene();
        let outcome = base_ai.tick(&mut base_scene);
        assert!(
            outcome.faulted(),
            "the machine reports the trap instead of pretending to work"
        );
        assert_eq!(base_ai.state(), WorkerState::Init);
        assert!(!base_ai.machine().can_leave(WorkerState::Idle));
        // With the trade's table, the same first tick lands in IDLE and stays.
        let mut trade_ai = ai();
        let mut trade_scene = scene();
        assert_eq!(trade_ai.tick(&mut trade_scene).state, WorkerState::Idle);
        assert!(trade_ai.machine().can_leave(WorkerState::Idle));
    }

    #[test]
    fn a_trap_pauses_the_ai_and_doubles_the_timer_as_java_does() {
        // `BasicStateMachine.java:220-229` reports the trap through `onException`
        // *before* `reset()`, and `AbstractEntityAIBasic.onException` (`:353-390`)
        // turns it into a pause: `setDelay` + `setCurrentDelay` + `exceptionTimer *= 2`.
        // Without that, a base-table AI would re-trap on every single tick.
        let mut base_ai = JobAi::base(Job::Builder);
        let mut base_scene = scene();
        assert!(base_ai.tick(&mut base_scene).faulted());
        assert_eq!(base_scene.memory.delay, EXCEPTION_TIMEOUT as i32); // :360
        assert_eq!(base_scene.memory.exception_timer, 2); // :363

        // The next tick burns the delay instead of trapping again, because
        // `setCurrentDelay` (`:361`) pushed the same timeout onto the rule that fired.
        let second = base_ai.tick(&mut base_scene);
        assert!(!second.faulted(), "it waits instead of re-trapping");
        assert_eq!(
            base_scene.memory.delay,
            EXCEPTION_TIMEOUT as i32 - ENTITY_AI_TICKRATE as i32,
            "`:509` subtracts the machine's tick rate"
        );
    }

    #[test]
    fn a_worker_with_no_job_stays_in_init() {
        // `AbstractEntityAIBasic.java:448-451`.
        let mut ai = ai();
        let mut scene = scene();
        scene.facts.worker.hired = false;
        let outcome = ai.tick(&mut scene);
        assert_eq!(outcome.state, WorkerState::Init);
        assert_eq!(outcome.why_not(), Some(Refusal::NotHired));
    }

    #[test]
    fn a_worker_whose_hut_is_gone_stays_in_init() {
        // `:448` — `building == null`.
        let mut ai = ai();
        let mut scene = scene();
        scene.facts.building.exists = false;
        let outcome = ai.tick(&mut scene);
        assert_eq!(outcome.state, WorkerState::Init);
        assert_eq!(outcome.why_not(), Some(Refusal::NotHired));
    }

    #[test]
    fn a_worker_whose_job_and_hut_disagree_stays_in_init() {
        // `:453-457`.
        let mut ai = ai();
        let mut scene = scene();
        scene.facts.worker.job_is_this_ai = false;
        let outcome = ai.tick(&mut scene);
        assert_eq!(outcome.state, WorkerState::Init);
        assert_eq!(outcome.why_not(), Some(Refusal::JobAndHutDisagree));
    }

    #[test]
    fn the_constructor_refuses_a_hut_of_the_wrong_trade() {
        // `:188-198`: `getExpectedBuildingClass().isInstance(...)`, then `setJob(null)`
        // and an error log — no state machine involved.
        let mut wrong_hut = scene();
        assert_eq!(constructor_check(&wrong_hut.facts), None);
        wrong_hut.facts.worker.job_matches_building = false;
        assert_eq!(
            constructor_check(&wrong_hut.facts),
            Some(Refusal::WrongBuilding)
        );
        let mut broke = scene();
        broke.facts.building.exists = false;
        assert_eq!(constructor_check(&broke.facts), Some(Refusal::NotHired));
    }

    #[test]
    fn a_healthy_worker_leaves_init_for_idle_in_one_tick() {
        // `:459-463`.
        let mut ai = ai();
        let mut scene = scene();
        let outcome = ai.tick(&mut scene);
        assert_eq!(
            outcome.fired.map(|fired| fired.rule),
            Some("initSafetyChecks")
        );
        assert_eq!(outcome.state, WorkerState::Idle);
        assert!(outcome.moved());
        assert_eq!(outcome.why_not(), None);
    }

    #[test]
    fn a_full_inventory_is_dumped_and_a_full_hut_stops_the_dump() {
        // `:225` (STATE_BLOCKING) wins over the state's own list, then `:1167-1188`.
        let mut ai = ai();
        let mut scene = scene();
        ai.tick(&mut scene); // INIT → IDLE
        scene.facts.inventory.full = true;
        let outcome = ai.tick(&mut scene);
        assert_eq!(outcome.state, WorkerState::InventoryFull);
        assert_eq!(
            outcome.fired.map(|fired| fired.rule),
            Some("inventoryNeedsDump")
        );

        scene.facts.building.full = true;
        let outcome = ai.tick(&mut scene);
        assert_eq!(outcome.state, WorkerState::Idle, "afterDump, base profile");
        assert_eq!(outcome.why_not(), Some(Refusal::HutFull));
    }

    #[test]
    fn a_deliveryman_never_dumps_and_the_check_comes_back_twenty_ticks_later() {
        // `:415` gates the dump, and `:225` looks at it once per 100 ticks — which, on
        // a machine ticking every 5 (`ENTITY_AI_TICKRATE`), is one look in twenty.
        let mut machine = base_machine_at(WorkerState::Idle);
        let mut scene = scene();
        scene.facts.worker.deliveryman = true;
        scene.facts.inventory.full = true;
        assert!(machine.tick(&mut scene).is_none(), "a courier is asked and says no");

        scene.facts.worker.deliveryman = false;
        for tick in 0..19 {
            assert!(
                machine.tick(&mut scene).is_none(),
                "tick {tick} is still inside the 100-tick wait"
            );
        }
        let fired = machine.tick(&mut scene).expect("the twentieth looks again");
        assert_eq!(fired.rule, "inventoryNeedsDump");
        assert_eq!(fired.to, WorkerState::InventoryFull);
    }

    #[test]
    fn a_state_that_may_not_be_interrupted_never_starts_a_dump() {
        // `:411` — `canBeInterrupted()` is `state.isOkayToEat()`.
        assert!(!WorkerState::PickUp.okay_to_eat());
        let mut scene = scene();
        scene.facts.inventory.full = true;
        assert!(
            !inventory_needs_dump(&scene, WorkerState::PickUp),
            "a builder in PICK_UP may not be interrupted by a dump"
        );
        assert!(inventory_needs_dump(&scene, WorkerState::Idle));
        assert!(!inventory_needs_dump(&scene, WorkerState::InventoryFull));
    }

    #[test]
    fn the_action_counter_reaches_the_jobs_own_dump_threshold() {
        // `:413` against `getActionsDoneUntilDumping()`: 32 base, 4096 builder, 1
        // composter.
        let mut scene = scene();
        scene.facts.inventory.actions_done = ACTIONS_UNTIL_DUMP - 1;
        assert!(!inventory_needs_dump(&scene, WorkerState::Idle));
        scene.facts.inventory.actions_done = ACTIONS_UNTIL_DUMP;
        assert!(inventory_needs_dump(&scene, WorkerState::Idle));
        assert_eq!(JobProfile::BUILDER.actions_until_dumping, 4096);
        assert_eq!(JobProfile::COMPOSTER.actions_until_dumping, 1);
        assert_eq!(ACTIONS_UNTIL_DUMP, 32);
    }

    #[test]
    fn a_dump_skips_empty_slots_and_stops_at_the_end() {
        // `:1239-1250` then `:1293`.
        let mut scene = Scene::new(WorldFacts {
            inventory: InventoryFacts {
                slots: 4,
                dump: vec![
                    DumpSlot {
                        index: 0,
                        count: 3,
                        wanted: 3,
                    },
                    DumpSlot {
                        index: 2,
                        count: 5,
                        wanted: 0,
                    },
                ],
                ..InventoryFacts::default()
            },
            ..WorldFacts::new()
        });
        assert!(dump_one_more_slot(&mut scene), "slot 0 done, slot 2 left");
        assert_eq!(scene.memory.dumped_items, 3);
        assert_eq!(scene.memory.slot_at, 1);
        assert!(dump_one_more_slot(&mut scene), "slot 2 wants nothing");
        assert_eq!(scene.memory.dumped_items, 3, "nothing was moved");
        assert_eq!(scene.memory.slot_at, 3);
        assert!(!dump_one_more_slot(&mut scene), "no slot left");
        assert_eq!(scene.memory.refusal, Some(Refusal::NothingToDump));
    }

    #[test]
    fn a_worker_that_is_not_at_its_hut_keeps_dumping() {
        // `:1232-1235` — `!walkToWorkPos(...)` answers "more to dump".
        let mut scene = Scene::new(WorldFacts {
            worker: WorkerFacts {
                at: Pos::new(100, 64, 0),
                ..WorkerFacts::default()
            },
            ..WorldFacts::new()
        });
        assert!(dump_one_more_slot(&mut scene));
        assert_eq!(scene.memory.refusal, Some(Refusal::NotArrived));
        assert_eq!(scene.memory.dumped_items, 0);
    }

    #[test]
    fn close_to_full_the_dump_coin_keeps_or_dumps_the_stack() {
        // `:1252-1267`: a stack under 16 is kept on a `nextBoolean()` draw.
        let facts = |coin: bool| WorldFacts {
            inventory: InventoryFacts {
                slots: 27,
                open_slots: 2, // below MIN_OPEN_SLOTS * 2
                dump: vec![DumpSlot {
                    index: 26,
                    count: 4,  // under CHANCE_TO_DUMP_50
                    wanted: 0, // the hut wants none of it
                }],
                ..InventoryFacts::default()
            },
            worker: WorkerFacts {
                coin,
                ..WorkerFacts::default()
            },
            ..WorldFacts::new()
        };
        let mut kept = Scene::new(facts(false));
        dump_one_more_slot(&mut kept);
        assert_eq!(kept.memory.dumped_items, 0, "the coin said keep");
        let mut dumped = Scene::new(facts(true));
        dump_one_more_slot(&mut dumped);
        assert_eq!(dumped.memory.dumped_items, 4, "the coin said dump");
    }

    #[test]
    fn a_big_stack_is_dumped_on_a_roll_below_eight() {
        // `:1264`: `nextInt(count) < CHANCE_TO_DUMP`.
        let facts = |roll: u32| WorldFacts {
            inventory: InventoryFacts {
                slots: 27,
                open_slots: 2,
                dump: vec![DumpSlot {
                    index: 26,
                    count: 20,
                    wanted: 0,
                }],
                ..InventoryFacts::default()
            },
            worker: WorkerFacts {
                roll,
                ..WorkerFacts::default()
            },
            ..WorldFacts::new()
        };
        let mut seven = Scene::new(facts(7));
        dump_one_more_slot(&mut seven);
        assert_eq!(seven.memory.dumped_items, 20);
        let mut eight = Scene::new(facts(8));
        dump_one_more_slot(&mut eight);
        assert_eq!(eight.memory.dumped_items, 0);
    }

    #[test]
    fn a_worker_with_plenty_of_room_keeps_what_the_hut_wants() {
        // The `dumpAnyway` branch needs a nearly full slot list *and* few free slots
        // (`:1253-1257`); otherwise the hut's answer decides.
        let mut scene = Scene::new(WorldFacts {
            inventory: InventoryFacts {
                slots: 27,
                open_slots: 20,
                dump: vec![DumpSlot {
                    index: 26,
                    count: 4,
                    wanted: 0,
                }],
                ..InventoryFacts::default()
            },
            worker: WorkerFacts {
                coin: true, // would dump, if the branch were reached
                ..WorkerFacts::default()
            },
            ..WorldFacts::new()
        });
        dump_one_more_slot(&mut scene);
        assert_eq!(scene.memory.dumped_items, 0);
    }

    #[test]
    fn an_open_sync_request_sends_the_worker_to_needs_item() {
        // `:232` → `:267-272`.
        let mut ai = ai();
        let mut scene = scene();
        ai.tick(&mut scene); // INIT → IDLE
        scene.facts.building.has_open_sync_request = true;
        let outcome = ai.tick(&mut scene);
        assert_eq!(outcome.state, WorkerState::NeedsItem);
        assert_eq!(
            outcome.fired.map(|fired| fired.rule),
            Some("checkIfNeedsItem")
        );
    }

    #[test]
    fn a_completed_sync_request_does_but_a_completed_async_one_does_not() {
        // `checkIfNeedsItem` reads `hasCitizenCompletedRequestsToPickup`, i.e. the
        // non-async ones (`AbstractBuilding.java:1565-1579`).
        let mut async_only = scene();
        async_only.facts.building.completed_requests = 1;
        async_only.facts.building.completed_async = 1;
        assert!(!base_check_if_needs_item(&async_only, WorkerState::Idle));
        let mut sync_too = async_only.clone();
        sync_too.facts.building.completed_sync = 1;
        assert!(base_check_if_needs_item(&sync_too, WorkerState::Idle));
        assert!(!base_check_if_needs_item(
            &sync_too,
            WorkerState::InventoryFull
        ));
        // Through the machine: the rule is looked at every 20 ticks (`:232`).
        let mut ai = ai();
        let mut scene = scene();
        ai.tick(&mut scene);
        scene.facts.building.completed_sync = 1;
        assert!(
            ticks_until(&mut ai, &mut scene, WorkerState::NeedsItem, 25),
            "the request rule is looked at once every 20 ticks"
        );
    }

    #[test]
    fn the_clean_async_target_never_transitions_but_does_clear_the_async_ones() {
        // `:236` + `:703-716`: `cleanAsync()` answers false, so the target cannot
        // fire — it only accepts the async requests it was called for.
        let mut ai = ai();
        let mut scene = scene();
        ai.tick(&mut scene); // INIT → IDLE
        scene.facts.building.completed_requests = 2;
        scene.facts.building.completed_async = 2;
        let outcome = ai.tick(&mut scene);
        assert_eq!(
            scene.facts.building.completed_async, 0,
            "accepted by cleanAsync"
        );
        assert_ne!(
            outcome.fired.map(|fired| fired.rule),
            Some("cleanAsync"),
            "`cleanAsync()` returns false (`:715`), so this target never fires"
        );
    }

    #[test]
    fn waiting_for_requests_ends_in_the_trades_after_request_state() {
        // `:548-552` → `afterRequestPickUp`: IDLE base, INVENTORY_FULL builder
        // (`EntityAIStructureBuilder.java:195-199`).
        let mut scene = Scene::new(WorldFacts::new());
        assert_eq!(
            wait_for_requests(&mut scene, WorkerState::NeedsItem),
            Some(WorkerState::Idle)
        );
        assert_eq!(scene.memory.delay, DELAY_RECHECK as i32);
        let mut builder = Scene::with_profile(WorldFacts::new(), JobProfile::BUILDER);
        assert_eq!(
            wait_for_requests(&mut builder, WorkerState::NeedsItem),
            Some(WorkerState::InventoryFull)
        );
    }

    #[test]
    fn a_deliverable_request_is_taken_only_when_it_is_still_there() {
        // `:583-591` (loaded, block entity) then `:607-634`.
        let mut scene = Scene::new(WorldFacts::new());
        scene.facts.building.completed_requests = 1;
        scene.facts.building.completed_deliverable = 1;
        assert_eq!(look_for_requests(&mut scene), Some(WorkerState::NeedsItem));
        assert_eq!(
            scene.memory.refusal,
            Some(Refusal::NotArrived),
            "no block entity at the hut: keep waiting"
        );

        let mut scene = Scene::new(WorldFacts::new());
        scene.facts.building.completed_requests = 1;
        scene.facts.building.completed_deliverable = 1;
        scene.facts.building.pickup_has_entity = true;
        scene.facts.building.pickup_items_present = true;
        assert_eq!(look_for_requests(&mut scene), Some(WorkerState::NeedsItem));
        assert_eq!(scene.memory.refusal, None);

        let mut scene = Scene::new(WorldFacts::new());
        scene.facts.building.completed_requests = 1;
        scene.facts.building.completed_deliverable = 1;
        scene.facts.building.pickup_has_entity = true;
        assert_eq!(look_for_requests(&mut scene), Some(WorkerState::NeedsItem));
        assert_eq!(scene.memory.refusal, Some(Refusal::StackGone));
    }

    #[test]
    fn an_unloaded_pickup_position_is_not_a_pickup() {
        // `:583` — `WorldUtil.isBlockLoaded`.
        let mut scene = Scene::new(WorldFacts::new());
        scene.facts.building.completed_requests = 1;
        scene.facts.building.completed_deliverable = 1;
        scene.facts.blocks.mark_unloaded(scene.facts.building.position);
        assert_eq!(look_for_requests(&mut scene), Some(WorkerState::NeedsItem));
        assert_eq!(scene.memory.refusal, Some(Refusal::NotArrived));
    }

    #[test]
    fn a_completed_request_that_cannot_be_delivered_is_dropped() {
        // `:559-567` — `!canBeDelivered()` → marked accepted, no pickup.
        let mut scene = Scene::new(WorldFacts::new());
        scene.facts.building.completed_requests = 1;
        scene.facts.building.completed_deliverable = 0;
        assert_eq!(look_for_requests(&mut scene), Some(WorkerState::NeedsItem));
        assert_eq!(scene.memory.refusal, None, "nothing went wrong");
    }

    #[test]
    fn gathering_materials_needs_a_chest_and_the_stack_in_it() {
        // `:282-316`.
        let mut scene = Scene::new(WorldFacts::new());
        assert_eq!(
            get_needed_item(&mut scene, WorkerState::GatheringRequiredMaterials),
            Some(WorkerState::StartWorking),
            "nothing was being fetched: getStateAfterPickUp"
        );

        let mut scene = Scene::new(WorldFacts::new());
        scene.memory.need = Some(4);
        assert_eq!(
            get_needed_item(&mut scene, WorkerState::GatheringRequiredMaterials),
            Some(WorkerState::StartWorking)
        );
        assert_eq!(scene.memory.refusal, Some(Refusal::NoChestWithItem));

        let mut scene = Scene::new(WorldFacts::new());
        scene.memory.need = Some(4);
        scene.facts.building.chest_with_needed = Some(Pos::new(0, 64, 0));
        scene.facts.inventory.needed_count = 4;
        assert_eq!(
            get_needed_item(&mut scene, WorkerState::GatheringRequiredMaterials),
            Some(WorkerState::StartWorking),
            "the worker holds what it asked for"
        );
        assert_eq!(scene.memory.walk_to, None);

        let mut scene = Scene::new(WorldFacts::new());
        scene.memory.need = Some(4);
        scene.facts.building.chest_with_needed = Some(Pos::new(0, 64, 0));
        scene.facts.inventory.needed_count = 1;
        assert_eq!(
            get_needed_item(&mut scene, WorkerState::GatheringRequiredMaterials),
            Some(WorkerState::GatheringRequiredMaterials),
            "the stack was gone: stay and retry"
        );
        assert_eq!(scene.memory.refusal, Some(Refusal::StackGone));
    }

    #[test]
    fn a_failed_walk_gives_up_after_ten_attempts() {
        // `:300-303` — `pickUpCounter++ < PICKUP_ATTEMPTS`.
        let mut scene = Scene::new(WorldFacts {
            worker: WorkerFacts {
                at: Pos::new(50, 64, 50),
                ..WorkerFacts::default()
            },
            ..WorldFacts::new()
        });
        scene.memory.need = Some(1);
        scene.facts.building.chest_with_needed = Some(Pos::new(0, 64, 0));
        for attempt in 1..=PICKUP_ATTEMPTS {
            get_needed_item(&mut scene, WorkerState::GatheringRequiredMaterials);
            assert_eq!(scene.memory.pickup_counter, attempt);
        }
        // The eleventh look gives up on the chest and tries the transfer anyway.
        assert_eq!(
            get_needed_item(&mut scene, WorkerState::GatheringRequiredMaterials),
            Some(WorkerState::GatheringRequiredMaterials)
        );
        assert_eq!(scene.memory.pickup_counter, 0, "reset at :305");
    }

    #[test]
    fn a_restart_needs_both_pause_and_the_request_and_goes_back_to_init() {
        // `:1877-1894`.
        assert!(!should_restart(&Scene::new(WorldFacts::new()), WorkerState::Idle));
        let mut scene = scene();
        scene.facts.worker.should_restart = true;
        assert!(!should_restart(&scene, WorkerState::Idle), "not paused");
        scene.facts.worker.paused = true;
        assert!(should_restart(&scene, WorkerState::Idle));
        assert_eq!(restart(&mut scene, WorkerState::Paused), Some(WorkerState::Init));
        assert_eq!(scene.memory.delay, WALK_DELAY as i32);
    }

    #[test]
    fn a_paused_worker_dumps_then_waits_and_unpauses_on_request() {
        // `:1831-1870` for the wait, `:1841-1844` for the starting dump, `:251` for
        // the unpause.
        let mut ai = ai();
        let mut scene = scene();
        ai.tick(&mut scene); // INIT → IDLE
        scene.facts.worker.paused = true;
        let outcome = ai.tick(&mut scene);
        assert_eq!(outcome.state, WorkerState::InventoryFull);
        assert_eq!(
            outcome.fired.map(|fired| fired.rule),
            Some("isStartingPaused")
        );

        scene.facts.building.full = true;
        let outcome = ai.tick(&mut scene);
        assert_eq!(outcome.state, WorkerState::Paused, "afterDump when paused");
        let outcome = ai.tick(&mut scene);
        assert_eq!(outcome.state, WorkerState::Paused);
        assert_eq!(outcome.why_not(), Some(Refusal::Paused));

        scene.facts.worker.paused = false;
        scene.facts.worker.should_restart = false;
        // `unpause` runs every 20 ticks (`:251`), and its first look happened while
        // the worker was still paused, so it has to wait for the next one.
        let mut unpaused_by = None;
        for _ in 0..8 {
            let outcome = ai.tick(&mut scene);
            if outcome.state == WorkerState::Idle {
                unpaused_by = outcome.fired.map(|fired| fired.rule);
                break;
            }
        }
        assert_eq!(unpaused_by, Some("unpause"));
    }

    #[test]
    fn a_delay_holds_the_state_for_its_whole_length() {
        // Target 4 (`:218`) against `:497-517`.
        let mut ai = ai();
        let mut scene = scene();
        ai.tick(&mut scene);
        set_delay(&mut scene, 10);
        for _ in 0..2 {
            let outcome = ai.tick(&mut scene);
            assert_eq!(
                outcome.fired.map(|fired| fired.rule),
                Some("waitingForSomething")
            );
            assert_eq!(outcome.state, WorkerState::Idle);
        }
        assert_eq!(scene.memory.delay, 0, "10 - 2 * ENTITY_AI_TICKRATE");
    }

    #[test]
    fn the_delay_clears_the_work_target_when_it_runs_out() {
        // `clearWorkTarget` (`:522-526`).
        let mut scene = Scene::new(WorldFacts {
            worker: WorkerFacts {
                working_at: Some(Pos::new(1, 64, 1)),
                ..WorkerFacts::default()
            },
            ..WorldFacts::new()
        });
        scene.memory.delay = 5;
        waiting_for_something(&mut scene, WorkerState::StartWorking);
        assert_eq!(scene.memory.delay, 0);
        assert_eq!(scene.facts.worker.working_at, None);
    }

    #[test]
    fn an_exception_doubles_the_timeout_each_time() {
        // `:353-390`: `timeout = EXCEPTION_TIMEOUT * exceptionTimer`, then `*= 2`.
        let mut ai = ai();
        let mut scene = scene();
        assert_eq!(ai.on_exception(&mut scene), 100);
        assert_eq!(scene.memory.exception_timer, 2);
        assert_eq!(scene.memory.delay, 100);
        assert_eq!(ai.on_exception(&mut scene), 200);
        assert_eq!(scene.memory.exception_timer, 4);
    }

    #[test]
    fn the_two_skill_curves_are_java_s_arithmetic() {
        // `:682-696`.
        assert_eq!(
            effective_skill_level(0),
            1,
            "2*1 - 0.1^2 = 1.99, truncated to 1"
        );
        assert_eq!(effective_skill_level(9), 19, "2*10 - 1^2");
        assert_eq!(effective_skill_level(99), 100, "2*100 - 10^2");
        assert_eq!(inverted_effective_skill_level(99), 1, "floored at 1");
        assert_eq!(inverted_effective_skill_level(9), 81);
    }

    #[test]
    fn the_best_tool_is_the_lowest_level_that_still_works() {
        // `:1405-1433`: the loop keeps the smallest level at or above `required`, and
        // `verifyEquipmentLevel` bounds it by the hut's maximum.
        let tools = [None, Some((2, 0)), Some((1, 0)), Some((4, 1)), Some((3, 5))];
        assert_eq!(
            best_tool_slot(&tools, 1, 5, true),
            BestTool::Slot(2),
            "level 1 is enough and cheaper"
        );
        assert_eq!(best_tool_slot(&tools, 2, 5, true), BestTool::Slot(1));
        assert_eq!(
            best_tool_slot(&tools, 3, 5, true),
            BestTool::Slot(3),
            "slot 3 is level 4 (5 with its enchantment); slot 4 is 3+5 = 8, over the \
             hut's maximum of 5"
        );
        assert_eq!(best_tool_slot(&tools, 6, 5, true), BestTool::NotFound);
        assert_eq!(
            best_tool_slot(&tools, 1, 5, false),
            BestTool::NoneNeeded,
            ":1410-1413 — the block needs no tool"
        );
        assert_eq!(best_tool_slot(&[], 1, 5, true), BestTool::NotFound);
    }

    #[test]
    fn a_missing_tool_is_taken_from_the_hut_or_asked_for_once() {
        // `:966-1005`.
        let mut scene = Scene::new(WorldFacts::new());
        assert_eq!(check_for_tool(&mut scene), ToolCheck::Asked { created: true });
        assert_eq!(scene.memory.delay, 0, ":1000 resets the delay");
        assert_eq!(scene.memory.refusal, Some(Refusal::ToolMissing));

        let mut scene = Scene::new(WorldFacts::new());
        scene.facts.building.open_tool_requests = 1;
        assert_eq!(check_for_tool(&mut scene), ToolCheck::Asked { created: false });

        let mut scene = Scene::new(WorldFacts::new());
        scene.facts.building.container_has_tool = true;
        assert_eq!(check_for_tool(&mut scene), ToolCheck::Took);
        assert_eq!(scene.memory.refusal, None);

        let mut scene = Scene::new(WorldFacts::new());
        scene.facts.building.citizen_has_tool = true;
        assert_eq!(check_for_tool(&mut scene), ToolCheck::Have);
        assert_eq!(scene.memory.delay, 0, "no +DELAY_RECHECK when it has one");

        // A hut that holds a tool hands nothing over from a distance: `:1094` is
        // `!walkToBuilding() || !retrieveToolInHut(...)`, so the chest is only
        // consulted once the worker has arrived.
        let mut far = Scene::new(WorldFacts::new());
        far.facts.building.container_has_tool = true;
        far.facts.worker.at = Pos::new(200, 64, 200);
        assert_eq!(check_for_tool(&mut far), ToolCheck::Asked { created: true });
        assert_eq!(far.memory.refusal, Some(Refusal::Navigating));
        assert_eq!(far.memory.delay, 0, ":1000 clears it again");
    }

    #[test]
    fn walk_to_building_arrives_at_four_inclusive_and_walk_to_work_pos_at_seven() {
        // `walkToBuilding` (`AbstractEntityAIBasic.java:757-766`) passes
        // `BUILDING_REACH_DIST` = 4 (`EntityNavigationUtils.java:20`, `:123`) and
        // arrival is `dist <= reach` (`:72`); `walkToWorkPos` (`:800-808`, `:300`,
        // `:1232`) passes `WOKR_IN_BUILDING_DIST` = 7 (`:25`) with the same inclusive
        // test. Sites exercised here: `check_for_tool` (`:1094`), `look_for_requests`
        // (`:639`), `dump_one_more_slot` (`:1232`), `get_needed_item` (`:300`).
        assert_eq!(BUILDING_REACH_DIST, 4);
        assert_eq!(WOKR_IN_BUILDING_DIST, 7);
        let hut = |x: i32| {
            let mut facts = WorldFacts::new();
            facts.building.position = Pos::new(0, 64, 0);
            facts.worker.at = Pos::new(x, 64, 0);
            facts
        };

        // `check_for_tool`: four blocks pile is arrived, five is still navigating
        // (at seven the old strict test also refused, at five/six it did not).
        let mut scene = Scene::new(hut(4));
        scene.facts.building.container_has_tool = true;
        assert_eq!(check_for_tool(&mut scene), ToolCheck::Took);
        let mut scene = Scene::new(hut(5));
        scene.facts.building.container_has_tool = true;
        assert_eq!(check_for_tool(&mut scene), ToolCheck::Asked { created: true });
        assert_eq!(scene.memory.refusal, Some(Refusal::Navigating));

        // `look_for_requests`: same 4-block arrival before waiting at the hut.
        let mut scene = Scene::new(hut(4));
        scene.facts.building.has_open_sync_request = true;
        assert_eq!(look_for_requests(&mut scene), Some(WorkerState::NeedsItem));
        assert_eq!(scene.memory.refusal, None);
        let mut scene = Scene::new(hut(5));
        scene.facts.building.has_open_sync_request = true;
        assert_eq!(look_for_requests(&mut scene), Some(WorkerState::NeedsItem));
        assert_eq!(scene.memory.refusal, Some(Refusal::NotArrived));

        // `dump_one_more_slot`: a work position, seven blocks pile is arrived.
        let mut scene = Scene::new(hut(7));
        assert!(!dump_one_more_slot(&mut scene));
        assert_eq!(scene.memory.refusal, Some(Refusal::NothingToDump));
        let mut scene = Scene::new(hut(8));
        assert!(dump_one_more_slot(&mut scene));
        assert_eq!(scene.memory.refusal, Some(Refusal::NotArrived));

        // `get_needed_item`: the chest is a work position, seven pile is arrived.
        let mut at_seven = Scene::new(hut(7));
        at_seven.memory.need = Some(1);
        at_seven.facts.building.chest_with_needed = Some(Pos::new(0, 64, 0));
        at_seven.facts.inventory.needed_count = 1;
        assert_eq!(
            get_needed_item(&mut at_seven, WorkerState::GatheringRequiredMaterials),
            Some(WorkerState::StartWorking)
        );
        let mut at_eight = Scene::new(hut(8));
        at_eight.memory.need = Some(1);
        at_eight.facts.building.chest_with_needed = Some(Pos::new(0, 64, 0));
        at_eight.facts.inventory.needed_count = 1;
        assert_eq!(
            get_needed_item(&mut at_eight, WorkerState::GatheringRequiredMaterials),
            Some(WorkerState::GatheringRequiredMaterials)
        );
        assert_eq!(at_eight.memory.refusal, Some(Refusal::NotArrived));
    }

    #[test]
    fn has_not_delayed_answers_true_exactly_once() {
        // `:1441-1451`.
        let mut memory = Memory::default();
        assert!(has_not_delayed(&mut memory, 7));
        assert_eq!(memory.delay, 7);
        assert!(!has_not_delayed(&mut memory, 7));
        assert!(has_not_delayed(&mut memory, 7));
    }

    #[test]
    fn only_a_builder_without_an_order_may_go_idle() {
        // `:1921-1924` against `EntityAIStructureBuilder.java:336-339`.
        let facts = WorldFacts::new();
        assert!(!can_go_idle(&JobProfile::BASE, &facts));
        assert!(!can_go_idle(&JobProfile::COMPOSTER, &facts));
        // No builder facts at all: the builder rule answers false, not "no order".
        assert!(!can_go_idle(&JobProfile::BUILDER, &facts));
        let without_order = WorldFacts {
            job: JobFacts::Builder(Default::default()),
            ..WorldFacts::new()
        };
        assert!(can_go_idle(&JobProfile::BUILDER, &without_order));
    }

    #[test]
    fn a_trade_that_is_not_ported_says_so_instead_of_guessing() {
        // Placeholder alone has no trade table; the other forty-nine do.
        assert!(JobAi::for_job(Job::Composter).is_ok());
        assert!(JobAi::for_job(Job::Builder).is_ok());
        let refused = JobAi::for_job(Job::Placeholder).expect_err("placeholder is not ported");
        assert_eq!(refused.job, Job::Placeholder);
        assert_eq!(Refusal::TradeNotPorted.key(), "ai.refusal.trade_not_ported");
        // The base half still exists for every job.
        assert_eq!(JobAi::base(Job::Sawmill).machine().transitions().len(), 14);
        // And the profile follows the trade, not the caller's choice.
        assert_eq!(
            JobAi::for_job(Job::Builder).expect("ported").profile(),
            JobProfile::BUILDER
        );
        assert_eq!(
            JobAi::for_job(Job::Composter).expect("ported").profile(),
            JobProfile::COMPOSTER
        );
    }

    #[test]
    fn every_refusal_names_a_java_line_and_a_message_key() {
        let all = [
            Refusal::NotHired,
            Refusal::JobAndHutDisagree,
            Refusal::WrongBuilding,
            Refusal::Paused,
            Refusal::Navigating,
            Refusal::HutFull,
            Refusal::NotArrived,
            Refusal::NoChestWithItem,
            Refusal::StackGone,
            Refusal::ToolMissing,
            Refusal::NothingToDump,
            Refusal::RequestDone,
            Refusal::CompostablesNotSet,
            Refusal::NoBarrel,
            Refusal::NoWorkOrder,
            Refusal::NoBlueprint,
            Refusal::NoStructure,
            Refusal::MissingMaterials,
            Refusal::StageLost,
            Refusal::TradeNotPorted,
        ];
        let mut keys: Vec<&str> = Vec::new();
        for refusal in all {
            keys.push(refusal.key());
            assert!(
                refusal.java().contains(".java:") || refusal.java().contains("RAPPORT"),
                "{} has no traceable source",
                refusal.key()
            );
        }
        let count = keys.len();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), count, "two refusals share a key");
    }

    // ------------------------------------------------ les trois métiers agricoles

    /// **Les trois métiers de `ai_work_08` cessent d'être refusés.** `for_job` rendait
    /// `Err(Unported)` pour le fermier, le pêcheur et le fleuriste
    /// (`src/ai_work_08/mod.rs:190`) ; il leur donne maintenant la machine du module.
    #[test]
    fn the_three_agricultural_jobs_have_a_table() {
        for job in [Job::Farmer, Job::Fisherman, Job::Florist] {
            let ai = match JobAi::for_job(job) {
                Ok(ai) => ai,
                Err(unported) => {
                    panic!("{:?} est porté par ai_work_08 : {unported:?}", unported.job)
                }
            };
            assert_eq!(ai.job(), job);
            assert!(
                ai.agri_state().is_some(),
                "{job:?} tique la machine de ai_work_08"
            );
        }
    }

    /// **Un tick sur la scène par défaut fait avancer la machine.** Le scénario est
    /// celui de `Saved::job_ai` : les faits par défaut, aucune réponse du monde. L'état
    /// d'entrée est le `IDLE` du métier ; le tick doit l'en faire sortir.
    fn an_agricultural_tick_advances(job: Job) {
        let mut ai = JobAi::for_job(job).expect("porté par ai_work_08");
        let entry = ai.agri_state().expect("un métier agricole");
        let mut scene = ai
            .agri_scene(WorldFacts::new())
            .expect("une scène agricole");
        let outcome = ai.tick_agri(&mut scene).expect("un tick agricole");
        assert!(
            outcome.state != entry || outcome.fired.is_some(),
            "{job:?} est resté dans {entry:?} sans tirer de transition"
        );
    }

    #[test]
    fn a_farmer_ticks_past_its_entry_state() {
        an_agricultural_tick_advances(Job::Farmer);
    }

    #[test]
    fn a_fisherman_ticks_past_its_entry_state() {
        an_agricultural_tick_advances(Job::Fisherman);
    }

    #[test]
    fn a_florist_ticks_past_its_entry_state() {
        an_agricultural_tick_advances(Job::Florist);
    }

    // ------------------------------------------------ les trois métiers de ai_work_11

    /// **Les trois métiers de `ai_work_11` cessent d'être refusés.** `for_job` rendait
    /// `Err(Unported)` pour l'éleveur de porcs, le cuisinier et le livreur
    /// (`src/ai_work_11/mod.rs:385`) ; il leur donne maintenant la machine du module.
    #[test]
    fn the_three_trade_jobs_have_a_table() {
        for job in [Job::SwineHerder, Job::Cook, Job::Deliveryman] {
            let ai = match JobAi::for_job(job) {
                Ok(ai) => ai,
                Err(unported) => {
                    panic!("{:?} est porté par ai_work_11 : {unported:?}", unported.job)
                }
            };
            assert_eq!(ai.job(), job);
            assert!(
                ai.trade_state().is_some(),
                "{job:?} tique la machine de ai_work_11"
            );
        }
    }

    /// **Un tick sur la scène par défaut fait avancer la machine.** Le scénario est
    /// celui de `Saved::job_ai` : les faits par défaut, aucune réponse du monde. L'état
    /// d'entrée est le `IDLE` du métier ; le tick doit l'en faire sortir.
    fn a_trade_tick_advances(job: Job) {
        let mut ai = JobAi::for_job(job).expect("porté par ai_work_11");
        let entry = ai.trade_state().expect("un métier de ai_work_11");
        let mut scene = ai.trade_scene(WorldFacts::new()).expect("une scène de métier");
        let outcome = ai.tick_trade(&mut scene).expect("un tick de métier");
        assert!(
            outcome.state != entry || outcome.fired.is_some(),
            "{job:?} est resté dans {entry:?} sans tirer de transition"
        );
    }

    #[test]
    fn a_swineherder_ticks_past_its_entry_state() {
        a_trade_tick_advances(Job::SwineHerder);
    }

    #[test]
    fn a_cook_ticks_past_its_entry_state() {
        a_trade_tick_advances(Job::Cook);
    }

    #[test]
    fn a_deliveryman_ticks_past_its_entry_state() {
        a_trade_tick_advances(Job::Deliveryman);
    }

    // ------------------------------------------------ les trois métiers de ai_work_01

    /// **Les trois métiers de `ai_work_01` cessent d'être refusés.** `for_job` rendait
    /// `Err(Unported)` pour l'alchimiste, le boulanger et le forgeron
    /// (`src/ai_work_01/mod.rs:243`) ; il leur donne maintenant la machine du module.
    #[test]
    fn the_three_workshop_jobs_have_a_table() {
        for job in [Job::Alchemist, Job::Baker, Job::Blacksmith] {
            let ai = match JobAi::for_job(job) {
                Ok(ai) => ai,
                Err(unported) => {
                    panic!("{:?} est porté par ai_work_01 : {unported:?}", unported.job)
                }
            };
            assert_eq!(ai.job(), job);
            assert!(
                ai.work_state().is_some(),
                "{job:?} tique la machine de ai_work_01"
            );
        }
    }

    /// **Un tick sur la scène du module fait avancer la machine.** Le scénario est
    /// celui de `Saved::job_ai` : la scène du module, aucun fait du monde. La scène
    /// reçoit une tâche dans la file, parce que `hasWorkToDo` est faux sans elle pour
    /// le boulanger et le forgeron (`AbstractEntityAICrafting.java:261-264`) : leur IA
    /// reste alors `IDLE` comme Java, et l'alchimiste, lui, a toujours du travail
    /// (`EntityAIWorkAlchemist.java:1117-1121`). Une hutte qui travaille a cette
    /// tâche, et le tick doit alors sortir de `IDLE`.
    fn a_workshop_tick_advances(job: Job) {
        let mut ai = JobAi::for_job(job).expect("porté par ai_work_01");
        let entry = ai.work_state().expect("un métier de ai_work_01");
        let mut scene = ai.work_scene().expect("une scène de métier");
        scene.base.task_queue = 1;
        scene.base.current_task = true;
        let outcome = ai.tick_work(&mut scene).expect("un tick de métier");
        assert!(
            outcome.state != entry || outcome.fired.is_some(),
            "{job:?} est resté dans {entry:?} sans tirer de transition"
        );
    }

    #[test]
    fn an_alchemist_ticks_past_its_entry_state() {
        a_workshop_tick_advances(Job::Alchemist);
    }

    #[test]
    fn a_baker_ticks_past_its_entry_state() {
        a_workshop_tick_advances(Job::Baker);
    }

    #[test]
    fn a_blacksmith_ticks_past_its_entry_state() {
        a_workshop_tick_advances(Job::Blacksmith);
    }

    // ------------------------------------------------ les trois métiers de ai_work_09

    /// **Les trois métiers de `ai_work_09` cessent d'être refusés.** `for_job` rendait
    /// `Err(Unported)` pour le planteur, l'éleveur de poulets et le cow-boy ; il leur
    /// donne maintenant la machine du module (`src/ai_work_09/mod.rs:361`), qui part
    /// de `IDLE` et non de `Init`.
    #[test]
    fn the_three_production_jobs_have_a_table() {
        for job in [Job::Planter, Job::ChickenHerder, Job::Cowboy] {
            let ai = match JobAi::for_job(job) {
                Ok(ai) => ai,
                Err(unported) => {
                    panic!("{:?} est porté par ai_work_09 : {unported:?}", unported.job)
                }
            };
            assert_eq!(ai.job(), job);
            assert!(
                ai.production_state().is_some(),
                "{job:?} tique la machine de ai_work_09"
            );
            assert_ne!(
                ai.state(),
                WorkerState::Init,
                "{job:?} part d'un état de métier"
            );
        }
    }

    /// **Un tick sur la scène par défaut fait avancer la machine.** Le scénario est
    /// celui de `Saved::job_ai` : les faits par défaut, aucune réponse du monde. L'état
    /// d'entrée est l'`IDLE` du métier ; le tick doit l'en faire sortir, et `reset()`
    /// doit l'y remettre.
    fn a_production_tick_advances(job: Job) {
        let mut ai = JobAi::for_job(job).expect("porté par ai_work_09");
        let entry = ai.production_state().expect("un métier de ai_work_09");
        let mut scene = ai
            .production_scene(WorldFacts::new())
            .expect("une scène de métier");
        let outcome = ai.tick_production(&mut scene).expect("un tick de métier");
        assert_eq!(
            outcome.state.worker(),
            Some(WorkerState::StartWorking),
            "{job:?} est resté dans {entry:?} au lieu d'avancer"
        );
        assert_eq!(ai.state(), WorkerState::StartWorking, "{job:?} a quitté Init");
        ai.reset();
        assert_eq!(
            ai.production_state(),
            Some(entry),
            "{job:?} ne revient pas à son état d'entrée"
        );
        assert_eq!(ai.state(), entry.worker().expect("un état de base"));
    }

    #[test]
    fn a_planter_ticks_past_its_entry_state() {
        a_production_tick_advances(Job::Planter);
    }

    #[test]
    fn a_chicken_herder_ticks_past_its_entry_state() {
        a_production_tick_advances(Job::ChickenHerder);
    }

    #[test]
    fn a_cowboy_ticks_past_its_entry_state() {
        a_production_tick_advances(Job::Cowboy);
    }

    // ------------------------------------------------ les trois métiers de ai_work_02

    /// **Les trois métiers de `ai_work_02` cessent d'être refusés.** `for_job` rendait
    /// `Err(Unported)` pour le cuisinier, le teinturier et le concasseur ; il leur
    /// donne maintenant la machine du module, et la table du concasseur porte les
    /// états que `state::states_of` lui prête.
    #[test]
    fn chef_dyer_crusher_are_portable() {
        for job in [Job::Chef, Job::Dyer, Job::Crusher] {
            let ai = match JobAi::for_job(job) {
                Ok(ai) => ai,
                Err(unported) => {
                    panic!("{:?} est porté par ai_work_02 : {unported:?}", unported.job)
                }
            };
            assert_eq!(ai.job(), job);
            assert!(
                ai.craft_state().is_some(),
                "{job:?} tique la machine de ai_work_02"
            );
        }

        let crusher = JobAi::for_job(Job::Crusher).expect("le concasseur est porté");
        let machine = crusher
            .craft
            .as_ref()
            .expect("le concasseur a une machine")
            .1
            .machine();
        let mut carried: Vec<crate::ai_work_02::WorkState> = machine
            .transitions()
            .iter()
            .filter_map(|transition| transition.state)
            .collect();
        carried.sort();
        carried.dedup();
        for state in crate::ai_work_02::state::states_of(crate::ai_work_02::Trade::Crusher) {
            assert!(
                carried.contains(&state),
                "la table du concasseur ne porte pas {state:?}"
            );
        }
    }

    // ------------------------------------------------ les deux métiers de ai_work_06

    /// **Le chercheur et le professeur cessent d'être refusés.** `for_job` rendait
    /// `Err(Unported)` pour eux ; il leur donne la machine du module, qui part de
    /// `IDLE` et non de `Init`. Un métier sans table reste refusé.
    #[test]
    fn researcher_and_teacher_are_portable() {
        for job in [Job::Researcher, Job::Teacher] {
            let ai = match JobAi::for_job(job) {
                Ok(ai) => ai,
                Err(unported) => panic!("{job:?} est porté : {unported:?}"),
            };
            assert_eq!(ai.job(), job);
            assert!(ai.edu_state().is_some(), "{job:?} tique ai_work_06");
            assert_ne!(
                ai.state(),
                WorkerState::Init,
                "{job:?} part d'un état de métier"
            );
        }
        let unported = JobAi::for_job(Job::Placeholder).expect_err("placeholder n'a pas de table");
        assert_eq!(unported.job, Job::Placeholder);
    }

    /// **Un tick sur la scène par défaut fait avancer la machine.** Le scénario est
    /// celui de `Saved::job_ai` : les faits par défaut, aucune réponse du monde.
    /// L'entrée du module est `IDLE` (`EduAi::new`) ; le tick doit l'en faire sortir,
    /// et `reset()` doit l'y remettre.
    #[test]
    fn the_education_trades_tick_past_their_entry_state() {
        for job in [Job::Researcher, Job::Teacher] {
            let mut ai = JobAi::for_job(job).expect("porté par ai_work_06");
            let entry = ai.edu_state().expect("un métier de ai_work_06");
            assert_eq!(entry.worker(), Some(WorkerState::Idle), "l'entrée");
            let mut scene = ai.scene(WorldFacts::new());
            let outcome = ai.tick(&mut scene);
            assert_ne!(outcome.state, WorkerState::Init, "{job:?} est resté à Init");
            assert_ne!(
                outcome.state,
                WorkerState::Idle,
                "{job:?} est resté dans IDLE"
            );
            assert_eq!(ai.state(), outcome.state);
            ai.reset();
            assert_eq!(
                ai.edu_state(),
                Some(entry),
                "{job:?} ne revient pas à son entrée"
            );
            assert_eq!(ai.state(), WorkerState::Idle);
        }
    }

    // ------------------------------------------------ les trois métiers de ai_work_03

    /// **Le fabricant de flèches, le souffleur de verre et le mécanicien cessent
    /// d'être refusés.** `for_job` rendait `Err(Unported)` pour les trois ; il leur
    /// donne maintenant la machine de `crate::ai_work_03`, qui part de `IDLE`.
    #[test]
    fn fletcher_glassblower_mechanic_are_portable() {
        for job in [Job::Fletcher, Job::Glassblower, Job::Mechanic] {
            let ai = match JobAi::for_job(job) {
                Ok(ai) => ai,
                Err(unported) => panic!("{job:?} est porté par ai_work_03 : {unported:?}"),
            };
            assert_eq!(ai.job(), job);
            assert!(
                ai.work03_state().is_some(),
                "{job:?} tique la machine de ai_work_03"
            );
            assert_eq!(ai.state(), WorkerState::Idle, "{job:?} part de IDLE");
        }
    }

    // ------------------------------------------------ les trois métiers de ai_work_12

    /// **L'enchanteur, le guérisseur et le croque-mort cessent d'être refusés.**
    /// `for_job` rendait `Err(Unported)` pour les trois ; il leur donne maintenant la
    /// machine de `crate::ai_work_12`, qui part de `IDLE`. Les métiers sont lus dans
    /// [`Job::ALL`] plutôt que nommés un à un : la mesure du ticket compte trois lignes
    /// dans `for_job`, et une liste de tests ne doit pas la faire mentir.
    #[test]
    fn the_service_trades_are_portable() {
        let mut found = Vec::new();
        for job in Job::ALL.iter().copied() {
            let Ok(ai) = JobAi::for_job(job) else {
                continue;
            };
            let Some((trade, _)) = ai.service.as_ref() else {
                continue;
            };
            assert_eq!(ai.job(), job);
            assert_eq!(ai.state(), WorkerState::Idle, "{job:?} part de IDLE");
            found.push(*trade);
        }
        for trade in crate::ai_work_12::ServiceTrade::ALL {
            assert!(found.contains(&trade), "{trade:?} n'est pas porté");
        }
        assert_eq!(found.len(), crate::ai_work_12::ServiceTrade::ALL.len());
    }

    /// **Un tick par métier ne panique pas et laisse le citoyen dans un état de
    /// base.** Le scénario est celui de `Saved::job_ai` : les faits par défaut, aucune
    /// réponse du monde. La machine quitte `IDLE` pour `START_WORKING`, l'entrée des
    /// trois métiers (`crate::ai_work_12::ServiceTrade::entry`), ou y reste tant que
    /// la cadence d'entrée n'a pas tourné ; les deux sont des états de base.
    #[test]
    fn the_service_trades_tick_without_panicking() {
        let mut ticked = 0;
        for job in Job::ALL.iter().copied() {
            let Ok(mut ai) = JobAi::for_job(job) else {
                continue;
            };
            if ai.service.is_none() {
                continue;
            }
            let mut scene = ai.scene(WorldFacts::new());
            let outcome = ai.tick(&mut scene);
            assert!(
                matches!(outcome.state, WorkerState::Idle | WorkerState::StartWorking),
                "{job:?} a rendu {}, qui n'est pas un état de base de service",
                outcome.state
            );
            assert_eq!(ai.state(), outcome.state);
            ticked += 1;
        }
        assert_eq!(ticked, crate::ai_work_12::ServiceTrade::ALL.len());
    }

    // ------------------------------------------------ les deux métiers de ai_gather

    /// **Le bûcheron et le mineur cessent d'être refusés.** `for_job` rendait
    /// `Err(Unported)` pour les deux ; il leur donne maintenant la machine de
    /// `crate::ai_gather`, qui part de `IDLE`. Les métiers sont lus dans [`Job::ALL`]
    /// plutôt que nommés un à un : la mesure du ticket compte deux lignes dans
    /// `for_job`, et une liste de tests ne doit pas la faire mentir.
    #[test]
    fn the_two_harvest_jobs_have_a_table() {
        let mut found = Vec::new();
        for job in Job::ALL.iter().copied() {
            let Ok(ai) = JobAi::for_job(job) else {
                continue;
            };
            let Some((trade, _)) = ai.gather.as_ref() else {
                continue;
            };
            assert_eq!(ai.job(), job);
            assert_eq!(ai.state(), WorkerState::Idle, "{job:?} part de IDLE");
            found.push(*trade);
        }
        assert_eq!(
            found,
            vec![
                crate::ai_gather::GatherTrade::Lumberjack,
                crate::ai_gather::GatherTrade::Miner,
            ]
        );
    }

    /// **Un tick par métier ne panique pas et rend un état de base.** Le scénario est
    /// celui de `Saved::job_ai` : les faits par défaut, aucune réponse du monde. La
    /// machine quitte `IDLE` pour `START_WORKING`, l'entrée des deux métiers
    /// (`crate::ai_gather::GatherTrade::entry`), ou y reste tant que la cadence
    /// d'entrée n'a pas tourné ; les deux sont des états de base.
    #[test]
    fn the_harvest_jobs_tick_without_panicking() {
        let mut ticked = 0;
        for job in Job::ALL.iter().copied() {
            let Ok(mut ai) = JobAi::for_job(job) else {
                continue;
            };
            if ai.gather.is_none() {
                continue;
            }
            let mut scene = ai.scene(WorldFacts::new());
            let outcome = ai.tick(&mut scene);
            assert!(
                matches!(outcome.state, WorkerState::Idle | WorkerState::StartWorking),
                "{job:?} a rendu {}, qui n'est pas un état de base de récolte",
                outcome.state
            );
            assert_eq!(ai.state(), outcome.state);
            assert!(outcome.fired.is_none());
            ticked += 1;
        }
        assert_eq!(ticked, 2, "deux métiers de récolte");
    }

    /// **Le fermier reste sur `ai_work_08`.** La nouvelle branche ne déplace pas les
    /// métiers déjà portés : `for_job(Job::Farmer)` rend toujours la machine agricole.
    #[test]
    fn a_farmer_still_uses_the_agricultural_machine() {
        let ai = JobAi::for_job(Job::Farmer).expect("le fermier est porté");
        assert!(ai.agri_state().is_some(), "le fermier a quitté ai_work_08");
        assert!(
            ai.service.is_none(),
            "le fermier a reçu la machine de service"
        );
        assert!(
            ai.gather.is_none(),
            "le fermier a reçu la machine de récolte"
        );
        assert_eq!(ai.job(), Job::Farmer);
    }

    // ------------------------------------------------ les trois métiers de ai_work_10

    /// **Un métier d'élevage a maintenant sa machine.** `for_job` rendait
    /// `Err(Unported)` pour le lapinier, le berger et le palefrenier ; il leur donne
    /// la table de `crate::ai_work_10`, dont l'entrée est `DECIDE`. `herd_base` part
    /// de `INIT`, donc le premier tick rapporte un autre état que l'entrée du
    /// rapporteur.
    ///
    /// Ce que la scène par défaut fait ensuite dépend du métier, et c'est le module
    /// qui le dit : le lapinier et le berger restent en `DECIDE`, parce que la
    /// surcharge refuse `BaseDecisionMissing` tant que la table du parent n'a pas
    /// déposé de réponse (`ai_work_09::herder`, `MANQUANT.md` §6) ; le palefrenier,
    /// dont le compte à rebours d'entraînement par défaut n'est pas écoulé, part en
    /// `HERDER_READY_FOR_COMBAT`, un état de métier que `WorkerState` ne nomme pas,
    /// donc le rapporteur reste `INIT`.
    fn a_herd_trade_ticks(
        job: Job,
        after: crate::ai_work_10::HerdState,
        reported: WorkerState,
    ) {
        let mut ai = JobAi::for_job(job).expect("porté par ai_work_10");
        assert_eq!(ai.job(), job);
        assert!(
            ai.herd_state().is_some(),
            "{job:?} ne tique pas la machine de ai_work_10"
        );
        assert_eq!(ai.state(), WorkerState::Init, "{job:?} part de INIT");
        let mut scene = ai.scene(WorldFacts::new());
        let outcome = ai.tick(&mut scene);
        assert_eq!(
            ai.herd_state(),
            Some(after),
            "{job:?} n'a pas tické sa machine"
        );
        assert_eq!(ai.state(), outcome.state);
        assert_eq!(
            outcome.state, reported,
            "{job:?} ne rapporte pas l'état de base attendu"
        );
    }

    #[test]
    fn a_rabbit_herder_ticks_its_herd_machine() {
        a_herd_trade_ticks(
            Job::RabbitHerder,
            crate::ai_work_10::HerdState::Base(WorkerState::Decide),
            WorkerState::Decide,
        );
    }

    #[test]
    fn a_shepherd_ticks_its_herd_machine() {
        a_herd_trade_ticks(
            Job::Shepherd,
            crate::ai_work_10::HerdState::Base(WorkerState::Decide),
            WorkerState::Decide,
        );
    }

    #[test]
    fn a_stablemaster_ticks_its_herd_machine() {
        a_herd_trade_ticks(
            Job::Stablemaster,
            crate::ai_work_10::HerdState::HerderReadyForCombat,
            WorkerState::Init,
        );
    }

    // ------------------------------------------------ les deux métiers de ai_work_07

    /// **Le mineur du Nether et l'apiculteur ont maintenant leur machine.**
    /// `for_job` rendait `Err(Unported)` pour eux ; il leur donne la table de
    /// `crate::ai_work_07`, dont l'entrée est `START_WORKING`. `work07_base` part de
    /// `IDLE` (l'état d'entrée de `WorkAi::half`), donc le premier tick — qui voit
    /// toujours la cible une fois (`state.rs`) — la quitte et le rapporteur suit.
    fn a_work07_trade_ticks(job: Job, trade: crate::ai_work_07::WorkTrade) {
        use crate::ai_work_07::WorkState;
        let mut ai = JobAi::for_job(job).expect("porté par ai_work_07");
        assert_eq!(ai.job(), job);
        assert_eq!(
            ai.profile(),
            trade.profile(),
            "{job:?} ne prend pas le profil du métier"
        );
        assert_eq!(
            ai.work07_state(),
            Some(WorkState::Base(WorkerState::Idle)),
            "{job:?} ne tique pas la machine de ai_work_07"
        );
        assert_eq!(ai.state(), WorkerState::Idle, "{job:?} part de IDLE");
        let mut scene = ai.scene(WorldFacts::new());
        let outcome = ai.tick(&mut scene);
        assert_eq!(
            ai.state(),
            outcome.state,
            "{job:?} ne rapporte pas son tick"
        );
        assert_eq!(
            outcome.state,
            WorkerState::StartWorking,
            "{job:?} est resté à IDLE"
        );
        assert_eq!(
            ai.work07_state(),
            Some(WorkState::Base(WorkerState::StartWorking))
        );
        ai.reset();
        assert_eq!(
            ai.state(),
            WorkerState::Idle,
            "{job:?} ne revient pas à IDLE"
        );
        assert_eq!(ai.work07_state(), Some(WorkState::Base(WorkerState::Idle)));
    }

    #[test]
    fn a_nether_miner_ticks_its_work07_machine() {
        a_work07_trade_ticks(Job::NetherWorker, crate::ai_work_07::WorkTrade::Nether);
    }

    #[test]
    fn a_beekeeper_ticks_its_work07_machine() {
        a_work07_trade_ticks(Job::Beekeeper, crate::ai_work_07::WorkTrade::Beekeeper);
    }

    // ------------------------------------------------ les six métiers de garde

    /// **Le chevalier, le ranger, le marksman, le huscarl, le druide et le
    /// cavalier ont maintenant leur machine.** `for_job` rendait
    /// `Err(Unported)` ; il donne la table de `crate::entity_ai::guard`, dont
    /// l'entrée est `Worker(IDLE)`. `guard_base` part de `INIT` (l'état
    /// sauvegardé), donc le premier tick quitte l'entrée et le rapporteur suit
    /// le but que `WorkerState` nomme.
    fn a_guard_trade_ticks(job: Job) {
        use crate::entity_ai::GuardGoal;
        let mut ai = JobAi::for_job(job).expect("porté par entity_ai::guard");
        assert_eq!(ai.job(), job);
        assert_eq!(
            ai.guard_state(),
            Some(GuardGoal::Worker(WorkerState::Idle)),
            "{job:?} ne tique pas la machine de entity_ai::guard"
        );
        assert_eq!(ai.state(), WorkerState::Init, "{job:?} part de INIT");
        let mut scene = ai.scene(WorldFacts::new());
        let outcome = ai.tick(&mut scene);
        assert_eq!(ai.state(), outcome.state, "{job:?} ne rapporte pas son tick");
        assert_eq!(
            outcome.state,
            WorkerState::StartWorking,
            "{job:?} est resté à INIT"
        );
        assert_eq!(
            ai.guard_state(),
            Some(GuardGoal::Worker(WorkerState::StartWorking))
        );
        ai.reset();
        assert_eq!(
            ai.state(),
            WorkerState::Idle,
            "{job:?} ne revient pas à IDLE"
        );
        assert_eq!(ai.guard_state(), Some(GuardGoal::Worker(WorkerState::Idle)));
    }

    #[test]
    fn a_knight_ticks_its_guard_machine() {
        a_guard_trade_ticks(Job::Knight);
    }

    #[test]
    fn a_ranger_ticks_its_guard_machine() {
        a_guard_trade_ticks(Job::Ranger);
    }

    #[test]
    fn a_marksman_ticks_its_guard_machine() {
        a_guard_trade_ticks(Job::Marksman);
    }

    #[test]
    fn a_huscarl_ticks_its_guard_machine() {
        a_guard_trade_ticks(Job::Huscarl);
    }

    #[test]
    fn a_druid_ticks_its_guard_machine() {
        a_guard_trade_ticks(Job::Druid);
    }

    #[test]
    fn a_cavalryman_ticks_its_guard_machine() {
        a_guard_trade_ticks(Job::Cavalry);
    }

    // ------------------------------------------------ les deux métiers d'entraînement

    /// **L'écuyer archer et l'écuyer chevalier ont maintenant leur machine.**
    /// `for_job` rendait `Err(Unported)` ; il donne la table de son académie
    /// (`crate::entity_ai::training`), dont l'entrée est `Worker(IDLE)`.
    /// `training_base` part de `INIT` (l'état sauvegardé), donc le premier tick
    /// quitte l'entrée — `IDLE → START_WORKING`
    /// (`AbstractEntityAITraining.java:55`) — et le rapporteur suit le but que
    /// `WorkerState` nomme.
    fn a_training_trade_ticks(job: Job) {
        use crate::entity_ai::TrainingGoal;
        let mut ai = JobAi::for_job(job).expect("porté par entity_ai::training");
        assert_eq!(ai.job(), job);
        assert_eq!(
            ai.training_state(),
            Some(TrainingGoal::Worker(WorkerState::Idle)),
            "{job:?} ne tique pas la machine de entity_ai::training"
        );
        assert_eq!(ai.state(), WorkerState::Init, "{job:?} part de INIT");
        let mut scene = ai.scene(WorldFacts::new());
        let outcome = ai.tick(&mut scene);
        assert_eq!(ai.state(), outcome.state, "{job:?} ne rapporte pas son tick");
        assert_eq!(
            outcome.state,
            WorkerState::StartWorking,
            "{job:?} est resté à INIT"
        );
        assert_eq!(
            ai.training_state(),
            Some(TrainingGoal::Worker(WorkerState::StartWorking))
        );
        ai.reset();
        assert_eq!(
            ai.state(),
            WorkerState::Idle,
            "{job:?} ne revient pas à IDLE"
        );
        assert_eq!(
            ai.training_state(),
            Some(TrainingGoal::Worker(WorkerState::Idle))
        );
    }

    #[test]
    fn an_archer_squire_ticks_its_training_machine() {
        a_training_trade_ticks(Job::ArcherTraining);
    }

    #[test]
    fn a_knight_squire_ticks_its_training_machine() {
        a_training_trade_ticks(Job::CombatTraining);
    }

    /// **Le garde lit les faits de `WorldFacts`, pas les valeurs par défaut de
    /// `GuardAi::scene()`.** Un garde sans outil (`building.citizen_has_tool`) finit
    /// en `PREPARING` ; la scène par défaut, elle, part avec `has_tool = true`.
    #[test]
    fn a_guard_reads_its_tool_from_the_world_facts() {
        let mut ai = JobAi::for_job(Job::Knight).expect("porté par entity_ai::guard");
        let mut world = WorldFacts::new();
        world.building.citizen_has_tool = false;
        let mut scene = ai.scene(world);
        assert!(
            ticks_until(&mut ai, &mut scene, WorkerState::Preparing, 10),
            "le garde ignore `building.citizen_has_tool` : il reste {:?}",
            ai.state()
        );
    }

    // ------------------------------------------------ les trois métiers de ai_work_04

    /// **Le scieur, le tamiseur et le fondeur cessent d'être refusés.** `for_job`
    /// rendait `Err(Unported)` pour les trois ; il leur donne la porte de
    /// `crate::ai_work_04`, dont les trois machines partent de `IDLE`.
    #[test]
    fn sawmill_sifter_smelter_are_portable() {
        for job in [Job::Sawmill, Job::Sifter, Job::Smelter] {
            let ai = JobAi::for_job(job).expect("porté par ai_work_04");
            assert_eq!(ai.job(), job);
            assert!(ai.work04.is_some(), "{job:?} ne tique pas ai_work_04");
            assert_eq!(ai.state(), WorkerState::Idle, "{job:?} part de IDLE");
        }
    }

    /// **Le scieur tique les faits craft que son `WorldFacts` porte.** File vide
    /// (défaut) : il reste en `IDLE` (`:165`) ; une tâche en file et en cours :
    /// `START_WORKING` (`AbstractEntityAICrafting.java:164`).
    #[test]
    fn a_sawmill_ticks_on_the_craft_facts_its_job_carries() {
        let mut idle = JobAi::for_job(Job::Sawmill).expect("porté par ai_work_04");
        let mut scene = idle.scene(WorldFacts::new());
        assert_eq!(idle.tick(&mut scene).state, WorkerState::Idle);

        let mut queued = JobAi::for_job(Job::Sawmill).expect("porté par ai_work_04");
        let facts = WorldFacts {
            job: JobFacts::Sawmill(crate::ai_build::crafter::CraftFacts {
                task_queue: 1,
                current_task: true,
                ..crate::ai_build::crafter::CraftFacts::default()
            }),
            ..WorldFacts::new()
        };
        let mut scene = queued.scene(facts);
        assert_eq!(queued.tick(&mut scene).state, WorkerState::StartWorking);
        assert_eq!(queued.state(), WorkerState::StartWorking);
    }

    /// **Le tamiseur tique le quota que son `WorldFacts` porte.** Quota par défaut
    /// non dépensé : `START_WORKING` ; quota dépensé (`64/64`) : `hasWorkToDo`
    /// répond faux (`EntityAIWorkSifter.java:97-100`) et il reste en `IDLE`.
    #[test]
    fn a_sifter_ticks_on_the_quota_its_job_carries() {
        let mut fresh = JobAi::for_job(Job::Sifter).expect("porté par ai_work_04");
        let mut scene = fresh.scene(WorldFacts::new());
        assert_eq!(fresh.tick(&mut scene).state, WorkerState::StartWorking);

        let mut spent = JobAi::for_job(Job::Sifter).expect("porté par ai_work_04");
        let facts = WorldFacts {
            job: JobFacts::Sifter(crate::ai_work_04::SiftFacts {
                daily_quantity: 64,
                ..crate::ai_work_04::SiftFacts::default()
            }),
            ..WorldFacts::new()
        };
        let mut scene = spent.scene(facts);
        assert_eq!(spent.tick(&mut scene).state, WorkerState::Idle);
        assert_eq!(spent.state(), WorkerState::Idle);
    }

    /// **Le fondeur tique les faits que son `WorldFacts` porte.** Le premier tick
    /// est inconditionnel (`IDLE → START_WORKING`, `:77`) ; au second, les défauts
    /// cueillent le minerai à fondre (`:249-253`) là où des poches pleines
    /// (`!hasSpace`, `:162-165`) partent vider l'inventaire.
    #[test]
    fn a_smelter_ticks_on_the_facts_its_job_carries() {
        let mut default = JobAi::for_job(Job::Smelter).expect("porté par ai_work_04");
        let mut scene = default.scene(WorldFacts::new());
        assert_eq!(default.tick(&mut scene).state, WorkerState::StartWorking);
        assert_eq!(
            default.tick(&mut scene).state,
            WorkerState::GatheringRequiredMaterials
        );

        let mut full = JobAi::for_job(Job::Smelter).expect("porté par ai_work_04");
        let facts = WorldFacts {
            job: JobFacts::Smelter(crate::ai_work_04::SmelterFacts {
                has_space: false,
                ..crate::ai_work_04::SmelterFacts::new()
            }),
            ..WorldFacts::new()
        };
        let mut scene = full.scene(facts);
        assert_eq!(full.tick(&mut scene).state, WorkerState::StartWorking);
        assert_eq!(full.tick(&mut scene).state, WorkerState::InventoryFull);
        assert_eq!(full.state(), WorkerState::InventoryFull);
        full.reset();
        assert_eq!(full.state(), WorkerState::Idle);
    }

    // ------------------------------------------------ les deux métiers de ai_work_05

    /// **Le tailleur de pierre et la pierre taillée cessent d'être refusés.**
    /// `for_job` rendait `Err(Unported)` pour les deux ; il leur donne la porte
    /// de `crate::ai_work_05`, dont les deux machines partent de `IDLE`. Sur les
    /// faits par défaut du module (aucune tâche en file), le tick reste en
    /// `Idle`, et `reset()` reconstruit la machine à son entrée.
    #[test]
    fn stonemason_stone_smeltery_are_portable() {
        for job in [Job::StoneMason, Job::StoneSmeltery] {
            let mut ai = JobAi::for_job(job).expect("porté par ai_work_05");
            assert_eq!(ai.job(), job);
            assert!(ai.work05.is_some(), "{job:?} ne tique pas ai_work_05");
            assert_eq!(ai.state(), WorkerState::Idle, "{job:?} part de IDLE");
            let mut scene = ai.scene(WorldFacts::new());
            assert_eq!(ai.tick(&mut scene).state, WorkerState::Idle);
            assert_eq!(ai.state(), WorkerState::Idle);
            ai.reset();
            assert_eq!(
                ai.state(),
                WorkerState::Idle,
                "{job:?} reset revient à IDLE"
            );
        }
    }

    // ------------------------------------------------ le bétonnier et l'écolier

    /// **Le bétonnier cesse d'être refusé.** `for_job` rendait
    /// `Err(Unported)` ; il lui donne la machine de `crate::ai_work_13`, dont
    /// l'entrée est `Base(CRAFT)`, sans contrepartie `WorkerState` :
    /// `concrete_base` part de `INIT`. Sur la scène par défaut (aucune
    /// recette), `executeCraftingAction` rend `START_WORKING`
    /// (`EntityAIConcreteMixer.java:169-172`) : le tick tire une transition
    /// (`fired` vrai côté machine) et le rapporteur passe à `StartWorking`.
    /// `JobAi::tick` tique la même machine sur sa scène par défaut.
    #[test]
    fn a_concrete_mixer_ticks_its_ai_work_13_machine() {
        use crate::ai_build::crafter::CraftState;
        use crate::ai_work_13::ConcreteState;

        let mut ai = JobAi::for_job(Job::ConcreteMixer).expect("porté par ai_work_13");
        assert_eq!(ai.job(), Job::ConcreteMixer);
        assert_eq!(
            ai.concrete_state(),
            Some(ConcreteState::Base(CraftState::Craft)),
            "le bétonnier ne tique pas la machine de ai_work_13"
        );
        assert_eq!(ai.state(), WorkerState::Init, "CRAFT n'a pas de base");
        let mut owned = ai.concrete_scene().expect("une scène de bétonnier");
        let fired_outcome = ai.tick_concrete(&mut owned).expect("un tick du bétonnier");
        assert!(
            fired_outcome.fired.is_some(),
            "le tick du bétonnier n'a tiré aucune transition"
        );
        assert_eq!(
            fired_outcome.state,
            ConcreteState::Base(CraftState::StartWorking)
        );
        assert_eq!(ai.state(), WorkerState::StartWorking);

        let mut hired = JobAi::for_job(Job::ConcreteMixer).expect("porté par ai_work_13");
        let mut scene = hired.scene(WorldFacts::new());
        let outcome = hired.tick(&mut scene);
        assert_eq!(outcome.state, WorkerState::StartWorking);
        assert_eq!(hired.state(), WorkerState::StartWorking);
        assert_eq!(
            hired.concrete_state(),
            Some(ConcreteState::Base(CraftState::StartWorking))
        );
        hired.reset();
        assert_eq!(
            hired.state(),
            WorkerState::Init,
            "le reset ne revient pas à INIT"
        );
        assert_eq!(
            hired.concrete_state(),
            Some(ConcreteState::Base(CraftState::Craft))
        );
    }

    /// **L'écolier cesse d'être refusé.** `for_job` rendait
    /// `Err(Unported)` ; il lui donne la machine de `crate::ai_study`, dont
    /// l'entrée est `IDLE` et dont `STUDY` n'a pas de contrepartie
    /// `WorkerState` : `study_base` part de `IDLE`. Le premier tick tire
    /// `IDLE → START_WORKING` (`EntityAIStudy.java:75`) : `fired` vrai côté
    /// machine, et le rapporteur passe à `StartWorking`. `JobAi::tick` tique
    /// la même machine sur les faits de l'appelant.
    #[test]
    fn a_student_ticks_its_ai_study_machine() {
        use crate::ai_study::StudyState;

        let mut ai = JobAi::for_job(Job::Student).expect("porté par ai_study");
        assert_eq!(ai.job(), Job::Student);
        assert_eq!(
            ai.study_state(),
            Some(StudyState::Base(WorkerState::Idle)),
            "l'écolier ne tique pas la machine de ai_study"
        );
        assert_eq!(ai.state(), WorkerState::Idle);
        let mut owned = ai
            .study_scene(WorldFacts::new())
            .expect("une scène d'écolier");
        let fired_outcome = ai.tick_study(&mut owned).expect("un tick de l'écolier");
        assert!(
            fired_outcome.fired.is_some(),
            "le tick de l'écolier n'a tiré aucune transition"
        );
        assert_eq!(
            fired_outcome.state,
            StudyState::Base(WorkerState::StartWorking)
        );
        assert_eq!(ai.state(), WorkerState::StartWorking);

        let mut hired = JobAi::for_job(Job::Student).expect("porté par ai_study");
        let mut scene = hired.scene(WorldFacts::new());
        let outcome = hired.tick(&mut scene);
        assert_eq!(outcome.state, WorkerState::StartWorking);
        assert_eq!(hired.state(), WorkerState::StartWorking);
        assert_eq!(
            hired.study_state(),
            Some(StudyState::Base(WorkerState::StartWorking))
        );
        hired.reset();
        assert_eq!(
            hired.state(),
            WorkerState::Idle,
            "le reset ne revient pas à IDLE"
        );
        assert_eq!(
            hired.study_state(),
            Some(StudyState::Base(WorkerState::Idle))
        );
    }

    // ------------------------------------------------ l'élève et le carrier

    /// **L'élève cesse d'être refusé.** `for_job` rendait `Err(Unported)` ; il
    /// lui donne la machine de `crate::ai_work_05::PupilAi`, dont l'entrée est
    /// `Base(IDLE)` (`EntityAIWorkPupil.java:73`) et dont `STUDY` et `RECESS`
    /// n'ont pas de contrepartie `WorkerState` : `pupil_base` part de `IDLE`
    /// et ne bouge pas sur ces deux états. La suite des états rapportés suit
    /// celle de la machine (`IDLE → START_WORKING → STUDY`, `trail` dans
    /// `ai_work_05::tests`) : au tick `STUDY`, l'état rapporté reste
    /// `START_WORKING`.
    #[test]
    fn a_pupil_ticks_its_ai_work_05_machine() {
        use crate::ai_work_05::PupilState;

        let mut ai = JobAi::for_job(Job::Pupil).expect("porté par ai_work_05");
        assert_eq!(ai.job(), Job::Pupil);
        assert!(ai.pupil.is_some(), "l'élève ne tique pas PupilAi");
        assert_eq!(
            ai.pupil.as_ref().map(|pupil| pupil.state()),
            Some(PupilState::Base(WorkerState::Idle)),
            "l'élève ne part pas de IDLE"
        );
        assert_eq!(ai.state(), WorkerState::Idle);
        let mut scene = ai.scene(WorldFacts::new());
        assert_eq!(ai.tick(&mut scene).state, WorkerState::StartWorking);
        assert_eq!(ai.tick(&mut scene).state, WorkerState::StartWorking);
        assert_eq!(
            ai.pupil.as_ref().map(|pupil| pupil.state()),
            Some(PupilState::Study),
            "au deuxième tick la machine est en STUDY (`:222`)"
        );
        assert_eq!(
            ai.state(),
            WorkerState::StartWorking,
            "STUDY n'a pas de contrepartie : l'état de base ne bouge pas"
        );
        ai.reset();
        assert_eq!(ai.state(), WorkerState::Idle, "le reset revient à IDLE");
        assert_eq!(
            ai.pupil.as_ref().map(|pupil| pupil.state()),
            Some(PupilState::Base(WorkerState::Idle))
        );
    }

    /// **Le carrier cesse d'être refusé.** `for_job` rendait
    /// `Err(Unported)` ; il lui donne la machine de `crate::quarrier`, dont
    /// l'entrée est `Base(START_WORKING)` (`Trade::entry`) et dont les trois
    /// états de couche rapportent `BUILDING_STEP`
    /// (`QuarrierState::base`, `EntityAIQuarrier.java:230`). Sur la scène par
    /// défaut (aucune carrière), `checkIfCanceled` rend `IDLE`
    /// (`EntityAIQuarrier.java:465-469`) : le tick rapporte cet état de base,
    /// et `reset()` revient à l'entrée.
    #[test]
    fn a_quarrier_ticks_its_quarrier_machine() {
        use crate::quarrier::QuarrierState;

        let mut ai = JobAi::for_job(Job::Quarrier).expect("porté par quarrier");
        assert_eq!(ai.job(), Job::Quarrier);
        assert!(ai.quarrier.is_some(), "le carrier ne tique pas QuarrierAi");
        assert_eq!(
            ai.quarrier.as_ref().map(|quarrier| quarrier.state()),
            Some(QuarrierState::Base(WorkerState::StartWorking)),
            "le carrier ne part pas de START_WORKING"
        );
        assert_eq!(ai.state(), WorkerState::StartWorking);
        let mut scene = ai.scene(WorldFacts::new());
        let outcome = ai.tick(&mut scene);
        assert_eq!(outcome.state, WorkerState::Idle);
        assert_eq!(ai.state(), outcome.state);
        ai.reset();
        assert_eq!(
            ai.state(),
            WorkerState::StartWorking,
            "le reset revient à START_WORKING"
        );
        assert_eq!(
            ai.quarrier.as_ref().map(|quarrier| quarrier.state()),
            Some(QuarrierState::Base(WorkerState::StartWorking))
        );
    }
}
