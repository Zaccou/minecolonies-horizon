//! The facts a job's AI is allowed to read, and nothing else.
//!
//! Java reference: everything a worker AI touches on the way to a decision —
//! `AbstractEntityAIBasic.java` reads its `worker`, its `building`, its `world` and
//! the request system; `EntityAIWorkComposter.java` adds the barrel block entities;
//! `AbstractEntityAIStructure.java` adds the work order and the structure placer's
//! last result. This module is the *shape* of those reads, written as data.
//!
//! **Why data and not calls.** Java's AI is a class with a live `EntityCitizen`, a
//! `Level` and a `TileEntityBarrel` in hand. A wasm mod has none of that here, and a
//! decision that can only be tested inside the game cannot be tested at all — the
//! reporter of a wrong goal would have to be the game. So every field below is
//! something the caller *observed*: this port never asks the world a question,
//! it reads an answer the caller wrote down.
//!
//! **Every field says who fills it and what it means in Java.** A fact that does not
//! name a Java call is a fact this port invented, and there is exactly one class of
//! those: the two random draws (`WorkerFacts::coin`, `WorkerFacts::roll`), because
//! `worker.getRandom()` is not data a host can replay. They are marked as such.
//!
//! **Absent is not false.** [`Blocks::at`] answers [`Block::Air`] for a position
//! nobody reported; that is the answer Java gives for an unrecorded position too
//! (`Level.getBlockState` on air), except that it is *not* the answer for an
//! unloaded chunk — hence [`Blocks::unloaded`], and every rule that cares about
//! loading asks [`Blocks::is_loaded`] rather than guessing.

use core::fmt;

/// A block position. `net.minecraft.core.BlockPos` is the same three `int`s.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Pos {
    /// `BlockPos.getX`.
    pub x: i32,
    /// `BlockPos.getY`.
    pub y: i32,
    /// `BlockPos.getZ`.
    pub z: i32,
}

impl Pos {
    /// A position.
    pub const fn new(x: i32, y: i32, z: i32) -> Pos {
        Pos { x, y, z }
    }

    /// `BlockPosUtil.distSqr` (`api/util/BlockPosUtil.java`), the squared distance
    /// `EntityUtils.isLivingAtSite` compares against `range²`
    /// (`api/util/EntityUtils.java:301-305`).
    pub fn dist_sqr(self, other: Pos) -> i64 {
        let dx = (self.x - other.x) as i64;
        let dy = (self.y - other.y) as i64;
        let dz = (self.z - other.z) as i64;
        dx * dx + dy * dy + dz * dz
    }

    /// `EntityUtils.isLivingAtSite(worker, x, y, z, range)`
    /// (`api/util/EntityUtils.java:301-305`): strictly inside `range`.
    pub fn is_living_at_site(self, other: Pos, range: i32) -> bool {
        self.dist_sqr(other) < (range as i64) * (range as i64)
    }

    /// Arrival as the walk helpers decide it: `BlockPosUtil.dist(pos, desired) <=
    /// range` (`EntityNavigationUtils.java:72`, `:168`), euclidean and **inclusive** —
    /// exactly `range` blocks away counts as arrived, unlike
    /// [`Pos::is_living_at_site`]'s strict `<`. Comparing squared distances is the
    /// same test on integer block positions.
    pub fn is_within_reach(self, other: Pos, range: i32) -> bool {
        self.dist_sqr(other) <= (range as i64) * (range as i64)
    }

    /// `BlockPosUtil.getDistance2D`, the horizontal distance the builder measures
    /// before it decides it is close enough to build (`EntityAIStructureBuilder.java:
    /// 256`).
    pub fn dist_2d(self, other: Pos) -> f64 {
        let dx = (self.x - other.x) as f64;
        let dz = (self.z - other.z) as f64;
        (dx * dx + dz * dz).sqrt()
    }
}

impl From<[i32; 3]> for Pos {
    /// A position as the colony's order stores one (`ordre::WorkOrder::at`).
    fn from(at: [i32; 3]) -> Pos {
        Pos::new(at[0], at[1], at[2])
    }
}

impl fmt::Display for Pos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{},{}", self.x, self.y, self.z)
    }
}

/// The six kinds of block the ported rules tell apart, named after the question
/// they answer.
///
/// Java reference: `net.minecraft.world.level.block.Blocks` for the sentinels the
/// AI compares against — `mineBlock` asks "is this air, bedrock or
/// `IBuilderUndestroyable`?" (`AbstractEntityAIInteract.java:160-166`),
/// `skipRemoval` asks the same (`AbstractEntityAIStructure.java:661-668`), and the
/// composter asks "is there a `TileEntityBarrel` here?"
/// (`EntityAIWorkComposter.java:217-219`).
///
/// **Water is not "any fluid".** `doMining` short-circuits on
/// `worldState.getBlock() == Blocks.WATER` (`AbstractEntityAIStructure.java:717`) —
/// the water block, not `getFluidState().isEmpty()`. Lava is a fluid Java keeps
/// mining, so the two answers are separate here: [`Block::Water`] is Java's water,
/// [`Block::Fluid`] is every other fluid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
// exhaustive: the six answers the ported rules ask for, not the block registry
pub enum Block {
    /// `Blocks.AIR`.
    #[default]
    Air,
    /// `Blocks.WATER`, still or flowing — the one fluid `doMining` skips.
    Water,
    /// Lava and any other fluid: `getFluidState()` is not empty, but the block is
    /// neither air nor water.
    Fluid,
    /// Any ordinary block.
    Solid,
    /// `TileEntityBarrel`, the composter's work station.
    Barrel,
    /// `Blocks.BEDROCK` or an `IBuilderUndestroyable`: nothing to mine, and nothing
    /// a builder may skip.
    Undestroyable,
}

impl Block {
    /// `state.isAir()`.
    pub fn is_air(self) -> bool {
        self == Block::Air
    }

    /// Any fluid at all: `!state.getFluidState().isEmpty()`. True for water too.
    pub fn is_fluid(self) -> bool {
        matches!(self, Block::Water | Block::Fluid)
    }

    /// `state.getBlock() == Blocks.WATER` (`AbstractEntityAIStructure.java:717`).
    /// Lava answers `false`: Java mines through it.
    pub fn is_water(self) -> bool {
        self == Block::Water
    }

    /// What `mineBlock` answers at `AbstractEntityAIInteract.java:160-166`: an air,
    /// bedrock or undestroyable block needs no mining, so the action is already
    /// done.
    pub fn needs_no_mining(self) -> bool {
        matches!(self, Block::Air | Block::Undestroyable)
    }
}

/// What the AI has been told about blocks: its own map, filled by the caller.
///
/// Java reads the level itself; this port reads what a hook wrote down. A position
/// nobody recorded is [`Block::Air`] (Java's own answer for a position that has no
/// block), and a position the caller marks unloaded is *not* air — see
/// [`Blocks::is_loaded`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Blocks {
    entries: Vec<(Pos, Block)>,
    unloaded: Vec<Pos>,
}

impl Blocks {
    /// No blocks at all: every position reads as air, and every chunk reads loaded.
    pub fn new() -> Blocks {
        Blocks::default()
    }

    /// Report what stands at `pos`.
    pub fn set(&mut self, pos: Pos, block: Block) {
        if let Some(slot) = self.entries.iter_mut().find(|(at, _)| *at == pos) {
            slot.1 = block;
            return;
        }
        self.entries.push((pos, block));
    }

    /// What stands at `pos`, air when the caller said nothing.
    ///
    /// Java reference: `world.getBlockState(pos)` — an unrecorded position in this
    /// port is the same "nothing here" Java gets from empty space, and the one case
    /// where that is wrong is a chunk the caller marks unloaded
    /// ([`Blocks::mark_unloaded`]).
    pub fn at(&self, pos: Pos) -> Block {
        self.entries
            .iter()
            .find(|(at, _)| *at == pos)
            .map(|(_, block)| *block)
            .unwrap_or(Block::Air)
    }

    /// Mark the chunk holding `pos` as not loaded.
    ///
    /// Java reference: `WorldUtil.isBlockLoaded(world, pos)`
    /// (`AbstractEntityAIBasic.java:583`, `EntityAIWorkComposter.java:115`,
    /// `AbstractEntityAIStructureWithWorkOrder.java:496`). A mod cannot load a
    /// chunk, so the port treats "unloaded" as a fact the caller reports; every rule
    /// that reads it asks [`Blocks::is_loaded`] first.
    pub fn mark_unloaded(&mut self, pos: Pos) {
        if !self.unloaded.contains(&pos) {
            self.unloaded.push(pos);
        }
    }

    /// Whether `pos` is in a loaded chunk. Unrecorded positions are loaded.
    ///
    /// The port compares positions, not chunk keys: a caller that wants whole-chunk
    /// behaviour reports the positions the rules will read (the hut, the barrel,
    /// the work order's site), which is what every Java call site does.
    pub fn is_loaded(&self, pos: Pos) -> bool {
        !self.unloaded.contains(&pos)
    }

    /// How many positions the caller reported.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// True when the caller reported no block at all.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Everything `AbstractEntityAIBasic` reads about the citizen itself.
///
/// Java reference: `AbstractEntityAIBasic.initSafetyChecks` (`:446-465`),
/// `waitingForSomething` (`:497-517`), `isPaused` (`:1831-1834`),
/// `shouldRestart` (`:1877-1880`), `isStartingPaused` (`:1841-1844`),
/// `inventoryNeedsDump`'s deliveryman exemption (`:415`) and
/// `AbstractAISkeleton.canBeInterrupted` (`:126-131`, which reads the state, not a
/// field).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkerFacts {
    /// `citizen.getJob() != null && citizenData != null`: the citizen is hired.
    /// `initSafetyChecks` refuses to leave `INIT` when this is false
    /// (`AbstractEntityAIBasic.java:448-451`).
    pub hired: bool,
    /// `getExpectedBuildingClass().isInstance(citizenData.getWorkBuilding())`
    /// (`AbstractEntityAIBasic.java:191`): the citizen works in a hut of its own
    /// trade. False is the constructor's refusal (`:191-198`), not a state.
    pub job_matches_building: bool,
    /// `citizenData.getJob() != job` (`:453`): the job record on the citizen is this
    /// AI's own. If a player swaps the citizen's job while the AI runs, the two
    /// disagree and `initSafetyChecks` refuses to leave `INIT` (`:453-457`).
    pub job_is_this_ai: bool,
    /// `citizenData.isPaused()` (`:1833`).
    pub paused: bool,
    /// `citizenData.shouldRestart()` (`:1879`): a player asked for a clean restart.
    pub should_restart: bool,
    /// `worker.getNavigation().isDone()` (`:1853`): the walk finished, so a paused
    /// worker may pick a new pastime instead of walking into a wall.
    pub navigation_done: bool,
    /// `job instanceof JobDeliveryman` (`:415`): a courier never dumps, its whole
    /// trade is carrying things.
    pub deliveryman: bool,
    /// `worker.blockPosition()` — the position `isLivingAtSite` measures from
    /// (`:501-505`).
    pub at: Pos,
    /// `currentWorkingLocation` (`:116`): the block being worked on, `None` when the
    /// last action cleared it (`clearWorkTarget`, `:522-526`).
    pub working_at: Option<Pos>,
    /// **Not a Java call.** `worker.getRandom().nextBoolean()` in `dumpOneMoreSlot`
    /// (`:1260`): the port cannot replay a random draw, so the caller supplies it.
    /// `false` is the draw that keeps the item.
    pub coin: bool,
    /// **Not a Java call.** `worker.getRandom().nextInt(stackCount)` in the same
    /// method (`:1264`); meaningful only when the stack is at least
    /// [`super::worker::CHANCE_TO_DUMP_50`] items.
    pub roll: u32,
    /// The citizen's eleven skill levels, in `Skill::ALL` order:
    /// `worker.getCitizenData().getCitizenSkillHandler().getLevel(skill)`
    /// (`AbstractEntityAICrafting.java:736`,
    /// `AbstractEntityAIRequestSmelter.java:122`). Integers only — the skill
    /// leaf (`entity::data::Skills`) also carries `f64` experience, which
    /// `Eq` cannot derive over. Zero is "no leaf reported": a real citizen's
    /// levels are clamped to 1..=99 by the leaf, and the citizen tick
    /// overwrites this array from that leaf on every scene it hands over.
    pub skill_levels: [i32; 11],
}

impl Default for WorkerFacts {
    /// A hired, unpaused worker of the right trade, standing at the origin, holding
    /// nothing, with both random draws and every skill level at zero (no leaf
    /// reported — the citizen tick fills the levels from the saved leaf).
    fn default() -> WorkerFacts {
        WorkerFacts {
            hired: true,
            job_matches_building: true,
            job_is_this_ai: true,
            paused: false,
            should_restart: false,
            navigation_done: true,
            deliveryman: false,
            at: Pos::new(0, 64, 0),
            working_at: None,
            coin: false,
            roll: 0,
            skill_levels: [0; 11],
        }
    }
}

/// The citizen's own inventory, as the AI reads it.
///
/// Java reference: `worker.getInventoryCitizen()` — `isInventoryFull` (`:412`),
/// `getSlots`/`getStackInSlot` (`:1239-1249`), `openSlotCount` (`:1255`),
/// `getItemCountInItemHandler` (`:1683`), and `job.getActionsDone()` (`:413`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InventoryFacts {
    /// `InventoryCitizen.isInventoryFull()` (`:412`).
    pub full: bool,
    /// `InventoryCitizen.getSlots()` (`:1240`).
    pub slots: usize,
    /// `InventoryUtils.openSlotCount(...)` (`:1255`).
    pub open_slots: usize,
    /// `job.getActionsDone()` (`:413`), reset by `clearActionsDone` (`:1311-1314`).
    pub actions_done: u32,
    /// The count of the stack the worker is currently fetching, i.e.
    /// `InventoryUtils.getItemCountInItemHandler(inventory, needsCurrently.getA())`
    /// (`:1809`).
    pub needed_count: u32,
    /// `worker.getItemInHand(MAIN_HAND) == ItemStack.EMPTY`
    /// (`EntityAIWorkComposter.java:254`).
    pub empty_main_hand: bool,
    /// How many items of the hut's compostable list the worker carries
    /// (`EntityAIWorkComposter.java:256-258`). Zero means "go ask the hut".
    pub compostable: u32,
    /// `InventoryCitizen.hasSpace()` (`AbstractEntityAIStructure.java:346`).
    pub has_space: bool,
    /// The non-empty slots, ascending, each with what the hut wants of it. An empty
    /// vector means the inventory holds nothing the dump can move.
    pub dump: Vec<DumpSlot>,
}

impl Default for InventoryFacts {
    /// An empty inventory of 27 slots, no action done, nothing in hand.
    fn default() -> InventoryFacts {
        InventoryFacts {
            full: false,
            slots: 27,
            open_slots: 27,
            actions_done: 0,
            needed_count: 0,
            empty_main_hand: true,
            compostable: 0,
            has_space: true,
            dump: Vec::new(),
        }
    }
}

/// One non-empty slot of the worker's inventory, with what the hut wants of it.
///
/// Java reference: `AbstractEntityAIBasic.dumpOneMoreSlot` (`:1230-1294`) reads
/// `getStackInSlot(slotAt).isEmpty()` (`:1242-1250`), `stackToDump.getCount()`
/// (`:1258`, `:1264`) and `building.buildingRequiresCertainAmountOfItem(stack,
/// alreadyKept, true, jobEntry)` (`:1271`). The last one is the hut's own rule and
/// stays the caller's: this port reads the *answer*, not the rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DumpSlot {
    /// `slotAt`: the slot index.
    pub index: usize,
    /// `stackToDump.getCount()`.
    pub count: u32,
    /// How many of that stack the hut still wants, i.e. what
    /// `buildingRequiresCertainAmountOfItem` answers.
    pub wanted: u32,
}

/// What the worker's hut answers about its chests, its requests and its equipment.
///
/// Java reference: `AbstractEntityAIBasic`'s `building` reads — `hasCitizenCompleted
/// Requests` (`:236`), `hasOpenSyncRequest` (`:270`), `getPickUpPriority` (`:1179`),
/// `getMaxEquipmentLevel` (`:1086`), `getPositionOfChestWithItemStack` (`:292`),
/// `getOpenRequestsOfTypeFiltered` (`:982`), and `InventoryUtils.isBuildingFull`
/// (`:1167`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuildingFacts {
    /// `citizenData.getWorkBuilding() != null` (`:191`, `:448`).
    pub exists: bool,
    /// `InventoryUtils.isBuildingFull(building)` (`:1167`): no room left in any of
    /// its chests.
    pub full: bool,
    /// `building.getPickUpPriority()` (`:1179`): above zero, a pickup request is
    /// worth creating when the worker dumps.
    pub pickup_priority: i32,
    /// `building.getMaxEquipmentLevel()` (`:1086`, `:997`).
    pub max_equipment_level: u8,
    /// `building.getBuildingLevel()` (`AbstractBuilding.java:679`; declared
    /// `ICommonBuilding.java:20`, returned by `AbstractSchematicProvider.java:474-477`,
    /// the superclass chain of `AbstractBuilding.java:103`): the hut's own level,
    /// which the ceiling above derives from but does not preserve. `0` means no
    /// hut was reported — written only under `Some(hut_level)`, like
    /// `max_equipment_level` — and a reported hut is clamped 1..=5 at hire
    /// (`hut::clamp_level`), so `0` is never a real hut's level here.
    pub level: u8,
    /// `building.hasOpenSyncRequest(citizenData)` (`:270`): something the worker is
    /// waiting for is still being fetched.
    pub has_open_sync_request: bool,
    /// `building.hasCitizenCompletedRequests(citizenData)` (`:236`, `:553`).
    pub completed_requests: u32,
    /// Of those, the ones that are **not** async — `hasCitizenCompletedRequestsToPickup`
    /// (`api/colony/buildings/AbstractBuilding.java:1565-1579`), which is what
    /// `checkIfNeedsItem` reads (`:271`).
    pub completed_sync: u32,
    /// Of those, the async ones — `cleanAsync` walks exactly them
    /// (`AbstractEntityAIBasic.java:703-716`).
    pub completed_async: u32,
    /// Of those, the ones `canBeDelivered()` (`:559-567`). The rest are marked
    /// accepted and forgotten.
    pub completed_deliverable: u32,
    /// `building.getTileEntity().getPositionOfChestWithItemStack(predicate)`
    /// (`:292`): where to walk to pick the needed stack up, `None` when no chest
    /// holds one.
    pub chest_with_needed: Option<Pos>,
    /// `InventoryUtils.isEquipmentInItemHandler(inventory, tool, min, max)`
    /// (`:1088`): the worker already carries a good enough tool.
    pub citizen_has_tool: bool,
    /// `retrieveToolInHut` (`:1104-1140`): a chest of the hut holds one.
    pub container_has_tool: bool,
    /// `building.getOpenRequestsOfTypeFiltered(citizen, Tool.class, …)` (`:982`).
    pub open_tool_requests: u32,
    /// `building.getCompletedRequestsOfTypeFiltered(…, Tool.class, …)` (`:987`).
    pub completed_tool_requests: u32,
    /// `building.getPosition()` — where `walkToBuilding` walks (`:765`).
    pub position: Pos,
    /// `world.getBlockEntity(pickupLocation) != null` (`:587-591`): the hut, or the
    /// station resolver's block, is there to take the delivery from.
    pub pickup_has_entity: bool,
    /// `InventoryUtils.areAllItemsInItemHandlerList(request.getDeliveries(),
    /// validHandlers)` (`:607`): the requested items really are within reach.
    pub pickup_items_present: bool,
}

impl Default for BuildingFacts {
    /// A hut of the right trade, empty and not full, that asks for no request and
    /// carries no tool, at the origin.
    fn default() -> BuildingFacts {
        BuildingFacts {
            exists: true,
            full: false,
            pickup_priority: 0,
            max_equipment_level: 1,
            level: 0,
            has_open_sync_request: false,
            completed_requests: 0,
            completed_sync: 0,
            completed_async: 0,
            completed_deliverable: 0,
            chest_with_needed: None,
            citizen_has_tool: false,
            container_has_tool: false,
            open_tool_requests: 0,
            completed_tool_requests: 0,
            position: Pos::new(0, 64, 0),
            pickup_has_entity: false,
            pickup_items_present: false,
        }
    }
}

/// One barrel of a composter's hut.
///
/// Java reference: `TileEntityBarrel` — `isDone()` (`EntityAIWorkComposter.java:222`),
/// `checkIfWorking()` (`:234`), `addItem` (`:284`), `retrieveCompost` (`:314`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Barrel {
    /// Where it stands in the hut.
    pub at: Pos,
    /// `isDone()`: the compost is ready; harvesting wins over filling
    /// (`:215-229`).
    pub done: bool,
    /// `checkIfWorking()`: it is already composting, so it is not fillable
    /// (`:234`).
    pub working: bool,
}

impl Barrel {
    /// A finished barrel at `at`.
    pub fn done(at: Pos) -> Barrel {
        Barrel {
            at,
            done: true,
            working: false,
        }
    }

    /// A barrel that will take compostables now.
    pub fn empty(at: Pos) -> Barrel {
        Barrel {
            at,
            done: false,
            working: false,
        }
    }

    /// A barrel that is composting and cannot be filled or harvested yet.
    pub fn busy(at: Pos) -> Barrel {
        Barrel {
            at,
            done: false,
            working: true,
        }
    }
}

/// What the composter's hut and worker say, in addition to [`BuildingFacts`].
///
/// Java reference: `EntityAIWorkComposter` — `building.getBarrels()` (`:113`, `:215`,
/// `:231`), the `compostables` item list module (`:147-152`), and
/// `building.hasWorkerOpenRequests(citizen.getId())` (`:174`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComposterFacts {
    /// `building.getBarrels()`, in the order the hut reports them — the order is the
    /// rule: the first finished barrel is the one harvested (`:215-229`).
    pub barrels: Vec<Barrel>,
    /// The `compostables` item list is empty (`:147-152`): the worker complains and
    /// waits, it does not invent a list.
    pub compostable_list_empty: bool,
    /// `building.hasWorkerOpenRequests(citizen.getId())` (`:174`).
    pub has_worker_open_requests: bool,
    /// `worker.getCitizenSkillHandler().getLevel(primarySkill)` (`:111`), which sets
    /// how many extra barrel ticks one AI tick buys.
    pub primary_skill: u8,
}

/// The ten stages of `BuildingProgressStage`, in the order of one build.
///
/// Java reference: `core/entity/ai/workers/util/BuildingProgressStage.java:6-17`.
/// The order the placer walks them in is **not** the declaration order: it is the
/// array each work order type is given (`AbstractEntityAIStructure.java:767-786`),
/// which [`Stages::of`] reproduces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: the ten stages Java declares
pub enum Stage {
    /// `CLEAR` — break what was there before.
    Clear,
    /// `BUILD_FRAME` — the scaffold, if the blueprint tags one.
    BuildFrame,
    /// `BUILD_SOLID` — the walls and floors.
    BuildSolid,
    /// `WEAK_SOLID` — panes, fences, things that are not fully solid.
    WeakSolid,
    /// `CLEAR_WATER` — drain water inside the outline.
    ClearWater,
    /// `CLEAR_NON_SOLIDS` — remove plants and snow.
    ClearNonSolids,
    /// `DECORATE`.
    Decorate,
    /// `SPAWN` — the blueprint's entities.
    Spawn,
    /// `REMOVE` — a deconstruction.
    Remove,
    /// `REMOVE_WATER`.
    RemoveWater,
}

impl Stage {
    /// Java's identifier, which is also what a saved work order stores.
    pub fn java_name(self) -> &'static str {
        match self {
            Stage::Clear => "CLEAR",
            Stage::BuildFrame => "BUILD_FRAME",
            Stage::BuildSolid => "BUILD_SOLID",
            Stage::WeakSolid => "WEAK_SOLID",
            Stage::ClearWater => "CLEAR_WATER",
            Stage::ClearNonSolids => "CLEAR_NON_SOLIDS",
            Stage::Decorate => "DECORATE",
            Stage::Spawn => "SPAWN",
            Stage::Remove => "REMOVE",
            Stage::RemoveWater => "REMOVE_WATER",
        }
    }
}

/// The stage list a work order type gets, and the count the hut shows.
///
/// Java reference: `AbstractEntityAIStructure.java:762-786` — three arrays and three
/// `setTotalStages` calls, and they do not agree with each other: the six-stage array
/// for an upgrade reports **5**, the eight-stage array for a new build reports **6**.
/// Both are copied as they are, because the town hall's progress bar reads the
/// reported number, not the array's length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stages {
    /// The array the placer walks.
    pub stages: &'static [Stage],
    /// `building.setTotalStages(...)`, what the hut reports as the total.
    pub reported_total: u8,
}

impl Stages {
    /// A deconstruction: `{REMOVE_WATER, REMOVE}`, reported as 2 (`:767-770`).
    pub const REMOVAL: Stages = Stages {
        stages: &[Stage::RemoveWater, Stage::Remove],
        reported_total: 2,
    };
    /// A repair or an upgrade: `{BUILD_SOLID, WEAK_SOLID, CLEAR_WATER,
    /// CLEAR_NON_SOLIDS, DECORATE, SPAWN}`, reported as 5 (`:775-778`).
    pub const UPGRADE: Stages = Stages {
        stages: &[
            Stage::BuildSolid,
            Stage::WeakSolid,
            Stage::ClearWater,
            Stage::ClearNonSolids,
            Stage::Decorate,
            Stage::Spawn,
        ],
        reported_total: 5,
    };
    /// A new building: `{CLEAR, BUILD_FRAME, BUILD_SOLID, WEAK_SOLID, CLEAR_WATER,
    /// CLEAR_NON_SOLIDS, DECORATE, SPAWN}`, reported as 6 (`:782-786`).
    pub const NEW_BUILD: Stages = Stages {
        stages: &[
            Stage::Clear,
            Stage::BuildFrame,
            Stage::BuildSolid,
            Stage::WeakSolid,
            Stage::ClearWater,
            Stage::ClearNonSolids,
            Stage::Decorate,
            Stage::Spawn,
        ],
        reported_total: 6,
    };

    /// Every stage of this list, in the order the placer walks it.
    pub fn list(&self) -> &'static [Stage] {
        self.stages
    }

    /// `BuildingStructureHandler.nextStage` (`BuildingStructureHandler.java:144-147`):
    /// `++stage < stages.length`, so the last stage answers `false` and the work order
    /// is complete.
    pub fn next(&self, stage: Stage) -> Option<Stage> {
        let at = self.stages.iter().position(|known| *known == stage)?;
        self.stages.get(at + 1).copied()
    }

    /// `BuildingStructureHandler.allowReplace()` (`BuildingStructureHandler.java:317`):
    /// `getStage() != null && getStage() != CLEAR` — a stage that is still work.
    pub fn is_work(&self, stage: Stage) -> bool {
        stage != Stage::Clear
    }
}

/// What kind of order a builder is working on, under the name Java gives it.
///
/// Java reference: `api/colony/workorders/WorkOrderType.java` — the four the builder
/// meets, and the one rule they change: a `REMOVE` order is requested as soon as its
/// blueprint loads (`AbstractEntityAIStructureWithWorkOrder.java:117`, `:139-141`).
///
/// **Not a copy.** The type is the port's own [`crate::colony::ordre::WorkType`] — the
/// one `workorders_core::Order` saves as `workOrderType` — read here under Java's name,
/// so the builder's decision and the saved order cannot disagree on what `REMOVE`
/// means.
pub use crate::colony::ordre::WorkType as OrderKind;

/// A builder's work order, as the AI reads it — **the port's own order**, not a copy.
///
/// Java reference: `IBuilderWorkOrder` — `getLocation` (`EntityAIStructureBuilder.java:
/// 169`) and `getWorkOrderType` (`:117`) are [`WorkOrder::at`] and [`WorkOrder::work`].
///
/// **The other two reads stay with the AI, because that is where the port keeps
/// them.** `workorders_core::Order` holds one Java order in two halves, and its
/// `base` is this record. It deliberately does not save `isRequested` (`:131`) nor the
/// loaded blueprint (`:110`) — `workorders_core/order.rs` says why: they are the
/// builder's working memory, and copying them there would give the port two writers
/// of one fact. So `isRequested` is [`BuilderFacts::requested`] and the blueprint is
/// [`BuilderFacts::has_blueprint`], both facts of the scene the caller fills.
pub use crate::colony::ordre::WorkOrder;

/// `AbstractEntityAIStructure.java:762-786`: which stage list an order type walks.
///
/// The table belongs to the AI, so it lives here even though the type is the
/// colony's — `ai_build::order` reads the same method.
impl OrderKind {
    /// `workOrder.getWorkOrderType()` against the three stage arrays.
    pub fn stages(self) -> Stages {
        match self {
            OrderKind::Remove => Stages::REMOVAL,
            OrderKind::Upgrade | OrderKind::Repair => Stages::UPGRADE,
            OrderKind::Build => Stages::NEW_BUILD,
        }
    }

    /// `workOrder.getWorkOrderType() == WorkOrderType.REMOVE` (`:117`).
    pub fn is_removal(self) -> bool {
        self == OrderKind::Remove
    }
}

#[cfg(test)]
impl WorkOrder {
    /// A fresh `BUILD` order at `at`, level 0 to 1 — the shortest order a builder test
    /// can hold. Tests only: a real order comes from
    /// [`crate::workorders_core::Order::hut`], which names its schematic.
    pub fn new_build(at: Pos) -> WorkOrder {
        WorkOrder::new(0, "", [at.x, at.y, at.z], OrderKind::Build, 1)
    }
}

/// The answer of **one** structure step, which is all the AI needs from the placer.
///
/// Java reference: `BlockPlacementResult.Result` (`blockui/placement/
/// BlockPlacementResult.java`) as `AbstractEntityAIStructure.structureStep` reads it
/// (`:461-535`): `FAIL` is only logged, `FINISHED` advances the stage, `LIMIT_REACHED`
/// stores the iterator position, `MISSING_ITEMS` asks for materials, `BREAK_BLOCK`
/// sends the builder to `MINE_BLOCK`, and everything else keeps the state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the outcomes `structureStep` branches on
pub enum Placement {
    /// A block was placed, or a step taken: stay in `BUILDING_STEP` (`:517-534`).
    Placed,
    /// `FINISHED`: the stage is over (`:467-482`).
    Finished,
    /// `FAIL`: logged and treated as "not finished" (`:461-464`).
    Fail,
    /// `LIMIT_REACHED`: the step budget ran out; remember where we stopped
    /// (`:483-487`).
    LimitReached,
    /// `MISSING_ITEMS`: the blueprint wants something the builder does not have
    /// (`:507-515`).
    MissingItems,
    /// `BREAK_BLOCK`: there is a block in the way, go mine it (`:520-525`).
    BreakBlock(Pos),
}

/// The [`Placement`] a walk step means, for the three steps a walk can return.
///
/// Java reference: `AbstractEntityAIStructure.structureStep` (`:461-535`) branches
/// on `BlockPlacementResult.Result`. The walk's values map onto its three branches
/// that do not need the world: a new block keeps the builder in its step
/// (`:517-534`), `FINISHED` advances the stage (`:467-482`), and `LIMIT_REACHED`
/// stores the iterator position (`:483-487`).
///
/// `FAIL`, `MISSING_ITEMS` and `BREAK_BLOCK` are not reachable here: they are
/// answers of the *placer*, not of the iterator, so no [`Step`] produces them.
///
/// [`Step`]: crate::blueprint_iterators::Step
pub fn placement_of(step: crate::blueprint_iterators::Step) -> Placement {
    match step {
        crate::blueprint_iterators::Step::Cell(_) => Placement::Placed,
        crate::blueprint_iterators::Step::Finished => Placement::Finished,
        crate::blueprint_iterators::Step::ConfigLimit => Placement::LimitReached,
    }
}

/// One cell of a blueprint walk, at `layer`, and the [`Placement`] it means.
///
/// Java reference: `AbstractBlueprintIterator.iterateWithCondition` (`:91-119`)
/// through `LayerBlueprintIterator`. The skip predicate is the two `continue`s of
/// the Java loop (`:105-113`) written as one test: a cell the blueprint wants
/// empty **and** that the world reports as air has nothing to do, so the walk
/// moves on. The other half matters too — a blueprint-air cell whose world block
/// is still there is returned, because the builder has to break it.
///
/// **Order matters.** `setLayer` resets the progress to `NULL_POS`
/// (`LayerBlueprintIterator.java:81`), so [`Layer::set_layer`] goes before
/// [`Layer::set_progress`]; passing the position the previous call returned
/// resumes the walk where it stopped. `ConfigLimit` carries no position: the
/// walk spent its budget without finding a cell, and only [`Step::Cell`] has one.
///
/// The caller reads `blocks` in the blueprint's own frame, as the cell positions
/// are structure-local; translating them to world coordinates is not this
/// function's job.
///
/// [`Layer::set_layer`]: crate::blueprint_iterators::Layer::set_layer
/// [`Layer::set_progress`]: crate::blueprint_iterators::Layer::set_progress
/// [`Step::Cell`]: crate::blueprint_iterators::Step::Cell
pub fn next_cell(
    blueprint: &crate::blueprint::format::Blueprint,
    blocks: &Blocks,
    layer: i32,
    progress: Option<Pos>,
) -> Result<(Placement, Option<Pos>), crate::blueprint_iterators::Refusal> {
    let mut walk = crate::blueprint_iterators::Layer::new(
        crate::blueprint_iterators::Order::Default,
        blueprint.size,
    )?;
    walk.set_layer(layer)?;
    walk.set_progress(progress.map(|at| crate::blueprint::format::Pos::new(at.x, at.y, at.z)));

    let mut skip = |at: crate::blueprint::format::Pos| -> bool {
        let blueprint_wants_air = u16::try_from(at.x)
            .ok()
            .zip(u16::try_from(at.y).ok())
            .zip(u16::try_from(at.z).ok())
            .and_then(|((x, y), z)| blueprint.state_at(x, y, z))
            .is_some_and(|state| state.is_air());
        blueprint_wants_air && blocks.at(Pos::new(at.x, at.y, at.z)).is_air()
    };

    let step = walk.next(&mut skip);
    let cell = match step {
        crate::blueprint_iterators::Step::Cell(at) => Some(Pos::new(at.x, at.y, at.z)),
        _ => None,
    };
    Ok((placement_of(step), cell))
}

/// Everything `EntityAIStructureBuilder` and its two parents read.
///
/// Java reference: `AbstractEntityAIStructure` (the structure AI),
/// `AbstractEntityAIStructureWithWorkOrder` (the material request) and
/// `EntityAIStructureBuilder` (the mob purge, `canGoIdle`, `isAfterDumpPickupAllowed`).
#[derive(Clone, Debug)]
pub struct BuilderFacts {
    /// `building.getWorkOrder()`, `None` when the hut has none (`:98`).
    ///
    /// The port's own order ([`crate::colony::ordre::WorkOrder`]), which
    /// `workorders_core::Order` carries in its `base` — see [`WorkOrder`].
    pub work_order: Option<WorkOrder>,
    /// `wo.isRequested()` (`AbstractEntityAIStructureWithWorkOrder.java:131`): the
    /// materials have been asked for once already (`:139`). The builder's working
    /// memory, kept here for the reason [`WorkOrder`] gives.
    pub requested: bool,
    /// `wo.getBlueprint() == null` (`:110`, `:482`): the order names no schematic the
    /// placer could load, so the structure is unbuildable until it is asked again.
    /// [`BuilderFacts::has_blueprint`] is the Java predicate.
    pub blueprint_lost: bool,
    /// `wo.getBlueprint()` (`AbstractEntityAIStructureWithWorkOrder.java:110`,
    /// `:482`): the loaded schematic itself, when the caller has loaded one.
    /// `structure_step` walks it to choose its next cell; `None` means no
    /// blueprint rides with the scene, and the caller-supplied
    /// [`BuilderFacts::placement`] is read instead. Loading the bytes is the
    /// caller's work, never this module's.
    pub blueprint: Option<std::sync::Arc<crate::blueprint::format::Blueprint>>,
    /// The stage the placer is on: `building.getProgress()`'s second half
    /// (`:360-363`), `None` before the first step.
    pub stage: Option<Stage>,
    /// `building.getProgress()`'s first half: where the iterator stopped
    /// (`:357`).
    pub progress: Option<Pos>,
    /// `limitReached` (`:365`, `:372`): the previous step hit its budget, so the walk
    /// is skipped once.
    pub limit_reached: bool,
    /// The result of the step the caller just executed, `None` before any.
    pub placement: Option<Placement>,
    /// `hasListOfResInInvOrRequest(...) == RECALC` (`:509`): the material list must be
    /// recomputed, which sends the builder back to `LOAD_STRUCTURE`.
    pub recalculate: bool,
    /// `building.getNeededResources()` is empty: nothing left to fetch
    /// (`AbstractEntityAIStructureWithWorkOrder.java:213-215`).
    pub needed_resources_empty: bool,
    /// The hut's chest holds the resource `PICK_UP` is looking for
    /// (`AbstractEntityAIStructure.java:262`).
    pub needed_in_hut: bool,
    /// How many resources `PICK_UP` still wants to fetch
    /// (`neededItemsList.size()`, `:251`).
    pub pickup_pending: usize,
    /// The building the work order points at still exists in the colony
    /// (`EntityAIStructureBuilder.java:115-120`) — Java asks the colony's building
    /// manager, which is not a fact this AI can read itself.
    pub order_building_exists: bool,
    /// `building.hasPurgedMobsToday()` (`EntityAIStructureBuilder.java:182`).
    pub purged_mobs_today: bool,
    /// `building.getBuildingLevel() >= LEVEL_TO_PURGE_MOBS` (`:168`).
    pub level_purges_mobs: bool,
    /// `worker.getCitizenData().isRequestAsync(requestId)` (`AbstractEntityAIBasic.java:
    /// 594`) — whether the pickup in flight was asked for asynchronously.
    pub pickup_is_async: bool,
    /// `structurePlacer != null` (`AbstractEntityAIStructure.java:294`, `:1057`): the
    /// blueprint is loaded into a placer this worker holds.
    pub placer: bool,
    /// `loadingBlueprint` (`AbstractEntityAIStructure.java:101`): the asynchronous
    /// load is in flight, so `LOAD_STRUCTURE` must wait
    /// (`AbstractEntityAIStructureWithWorkOrder.java:113-116`).
    pub loading_blueprint: bool,
    /// `walkToConstructionSite(block)` (`EntityAIStructureBuilder.java:208-270`):
    /// true once the builder stands where it can reach the block.
    pub at_construction_site: bool,
    /// `mineBlock(blockToMine, workFrom)` (`AbstractEntityAIInteract.java:151-243`):
    /// true once the block is actually broken — which takes two calls, because the
    /// first one only starts the swing (`:139-145`).
    pub mining_done: bool,
}

/// Written by hand, not derived: [`crate::blueprint::format::Blueprint`] cannot
/// be `Eq` (its cells carry `f64` positions), so the derived impls cannot cover
/// the `blueprint` field.
/// Two facts are equal when every field matches and, for the blueprint, both
/// carry the *same loaded schematic* (`Arc::ptr_eq`) or neither carries one.
impl PartialEq for BuilderFacts {
    fn eq(&self, other: &BuilderFacts) -> bool {
        let same_blueprint = match (&self.blueprint, &other.blueprint) {
            (None, None) => true,
            (Some(left), Some(right)) => std::sync::Arc::ptr_eq(left, right),
            _ => false,
        };
        same_blueprint
            && self.work_order == other.work_order
            && self.requested == other.requested
            && self.blueprint_lost == other.blueprint_lost
            && self.stage == other.stage
            && self.progress == other.progress
            && self.limit_reached == other.limit_reached
            && self.placement == other.placement
            && self.recalculate == other.recalculate
            && self.needed_resources_empty == other.needed_resources_empty
            && self.needed_in_hut == other.needed_in_hut
            && self.pickup_pending == other.pickup_pending
            && self.order_building_exists == other.order_building_exists
            && self.purged_mobs_today == other.purged_mobs_today
            && self.level_purges_mobs == other.level_purges_mobs
            && self.pickup_is_async == other.pickup_is_async
            && self.placer == other.placer
            && self.loading_blueprint == other.loading_blueprint
            && self.at_construction_site == other.at_construction_site
            && self.mining_done == other.mining_done
    }
}

impl Eq for BuilderFacts {}

impl Default for BuilderFacts {
    /// A hut with no work order, no stage, and nothing to fetch — the idle builder.
    fn default() -> BuilderFacts {
        BuilderFacts {
            work_order: None,
            requested: false,
            blueprint_lost: false,
            blueprint: None,
            stage: None,
            progress: None,
            limit_reached: false,
            placement: None,
            recalculate: false,
            needed_resources_empty: true,
            needed_in_hut: false,
            pickup_pending: 0,
            order_building_exists: true,
            purged_mobs_today: false,
            level_purges_mobs: false,
            pickup_is_async: false,
            placer: false,
            loading_blueprint: false,
            at_construction_site: false,
            mining_done: false,
        }
    }
}

impl BuilderFacts {
    /// A builder's facts as the port's order hands them over: the order's `base` half
    /// is what the AI reads, and the order's own schematic decides whether there is a
    /// blueprint to load.
    ///
    /// This is the one projection from [`crate::workorders_core::Order`]; nothing is
    /// copied out of it beyond `base`, so the builder and the saved order cannot
    /// disagree on what is asked (`:98`, `:110`, `:117`).
    pub fn for_order(order: &crate::workorders_core::Order) -> BuilderFacts {
        BuilderFacts {
            // `IBuilderWorkOrder.getLocation`/`getWorkOrderType` (`:169`, `:117`) read
            // the colony's half of the order.
            work_order: Some(order.base.clone()),
            // `wo.getBlueprint() != null` (`:110`): an order names its schematic
            // unless the request came back without one.
            blueprint_lost: order.path.is_empty(),
            // A fresh order has asked for nothing yet (`:139-141` requests a removal
            // here).
            requested: false,
            ..BuilderFacts::default()
        }
    }

    /// `wo.getBlueprint() != null` (`AbstractEntityAIStructureWithWorkOrder.java:110`,
    /// `:482`): the order has a structure the placer can load.
    pub fn has_blueprint(&self) -> bool {
        self.work_order.is_some() && !self.blueprint_lost
    }
}

/// The job-specific half of the facts.
///
/// A job whose AI is not ported gets [`JobFacts::Unported`], not an empty
/// [`JobFacts::Composter`]: the difference between "this worker has no barrels
/// today" and "this port cannot say what this worker does" must not be lost.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: the six jobs this slice gives a table to, plus "not ported"
pub enum JobFacts {
    /// A composter's hut and barrels.
    Composter(ComposterFacts),
    /// A builder's work order and structure.
    Builder(BuilderFacts),
    /// A sawmill's (carpenter's) crafting facts — the `AbstractEntityAICrafting`
    /// table its machine ticks on directly (`EntityAIWorkSawmill.java`).
    Sawmill(crate::ai_build::crafter::CraftFacts),
    /// A sifter's hut quota, meshes and recipe (`EntityAIWorkSifter.java`).
    Sifter(crate::ai_work_04::SiftFacts),
    /// A smelter's furnaces, counts and ore module
    /// (`AbstractEntityAIUsesFurnace.java` + `EntityAIWorkSmelter.java`).
    Smelter(crate::ai_work_04::SmelterFacts),
    /// A herder's pen: the animals inside its hut's box
    /// (`AbstractEntityAIHerder.searchForAnimals`, `WorldUtil.getEntitiesWithinBuilding`).
    /// Carries no `Eq`: `PenFacts` reads `f32` healths.
    Pen(crate::ai_work_10::PenFacts),
    /// This job's AI is not ported; the base table still runs, and this is how a
    /// caller knows not to expect a trade-specific goal.
    Unported,
}

impl Default for JobFacts {
    fn default() -> JobFacts {
        JobFacts::Unported
    }
}

/// The whole scene one worker AI decision reads.
///
/// This is the port's `WorldFacts`: a worker, its inventory, its hut, its blocks, and
/// the facts of its trade. [`Scene`] in `worker` pairs it with the AI's own working
/// memory, which is not a fact about the world.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldFacts {
    /// The citizen.
    pub worker: WorkerFacts,
    /// Its inventory.
    pub inventory: InventoryFacts,
    /// Its hut.
    pub building: BuildingFacts,
    /// The blocks the rules will ask about.
    pub blocks: Blocks,
    /// Its trade.
    pub job: JobFacts,
}

impl WorldFacts {
    /// A hired worker of the right trade, at the origin, with an empty hut and an
    /// empty inventory — the shortest way to write one fact.
    pub fn new() -> WorldFacts {
        WorldFacts::default()
    }

    /// The composter's facts, if this is a composter.
    pub fn composter(&self) -> Option<&ComposterFacts> {
        match &self.job {
            JobFacts::Composter(facts) => Some(facts),
            _ => None,
        }
    }

    /// The builder's facts, if this is a builder.
    pub fn builder(&self) -> Option<&BuilderFacts> {
        match &self.job {
            JobFacts::Builder(facts) => Some(facts),
            _ => None,
        }
    }

    /// The sawmill's facts, if this is a sawmill.
    pub fn sawmill(&self) -> Option<&crate::ai_build::crafter::CraftFacts> {
        match &self.job {
            JobFacts::Sawmill(facts) => Some(facts),
            _ => None,
        }
    }

    /// The sifter's facts, if this is a sifter.
    pub fn sifter(&self) -> Option<&crate::ai_work_04::SiftFacts> {
        match &self.job {
            JobFacts::Sifter(facts) => Some(facts),
            _ => None,
        }
    }

    /// The smelter's facts, if this is a smelter.
    pub fn smelter(&self) -> Option<&crate::ai_work_04::SmelterFacts> {
        match &self.job {
            JobFacts::Smelter(facts) => Some(facts),
            _ => None,
        }
    }

    /// The herder's pen, if this is a herder.
    pub fn pen(&self) -> Option<&crate::ai_work_10::PenFacts> {
        match &self.job {
            JobFacts::Pen(facts) => Some(facts),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_position_measures_the_way_the_java_helpers_do() {
        let origin = Pos::new(0, 64, 0);
        assert_eq!(origin.dist_sqr(Pos::new(3, 68, 0)), 9 + 16);
        // `EntityUtils.isLivingAtSite` is a strict comparison
        // (`EntityUtils.java:301-305`).
        assert!(origin.is_living_at_site(Pos::new(3, 64, 0), 4));
        assert!(!origin.is_living_at_site(Pos::new(4, 64, 0), 4));
        // `walkToPos`/`walkCloseToXNearY` arrival is inclusive
        // (`EntityNavigationUtils.java:72`, `:168`): exactly `range` counts, and a
        // diagonal past `range` (3,3 = 4.24) does not.
        assert!(origin.is_within_reach(Pos::new(4, 64, 0), 4));
        assert!(!origin.is_within_reach(Pos::new(3, 64, 3), 4));
        assert!(!origin.is_within_reach(Pos::new(5, 64, 0), 4));
        // `getDistance2D` ignores Y (`EntityAIStructureBuilder.java:256`).
        assert_eq!(Pos::new(0, 64, 0).dist_2d(Pos::new(3, 200, 4)), 5.0);
    }

    #[test]
    fn an_unreported_block_is_air_and_an_unloaded_one_is_not_air() {
        // Java asks the level; this port asks what the caller wrote down, and the
        // difference between "empty" and "not loaded" is `is_loaded`.
        let mut blocks = Blocks::new();
        assert_eq!(blocks.at(Pos::new(1, 2, 3)), Block::Air);
        assert!(blocks.is_loaded(Pos::new(1, 2, 3)));

        blocks.set(Pos::new(1, 2, 3), Block::Solid);
        assert_eq!(blocks.at(Pos::new(1, 2, 3)), Block::Solid);
        assert_eq!(blocks.len(), 1);

        blocks.mark_unloaded(Pos::new(1, 2, 3));
        assert!(!blocks.is_loaded(Pos::new(1, 2, 3)));
        assert_eq!(blocks.at(Pos::new(1, 2, 3)), Block::Solid, "still reported");
    }

    #[test]
    fn only_air_and_bedrock_need_no_mining() {
        // `AbstractEntityAIInteract.java:160-166`.
        assert!(Block::Air.needs_no_mining());
        assert!(Block::Undestroyable.needs_no_mining());
        assert!(!Block::Solid.needs_no_mining());
        assert!(!Block::Barrel.needs_no_mining());
        assert!(
            !Block::Water.needs_no_mining(),
            "water is removed by its stage, not mined"
        );
        assert!(!Block::Fluid.needs_no_mining(), "lava is mined, not skipped");
    }

    #[test]
    fn water_and_lava_are_two_answers_because_java_names_two() {
        // `AbstractEntityAIStructure.java:717` skips `Blocks.WATER` and nothing else:
        // `Block::is_fluid` answers "any fluid", `Block::is_water` answers Java's test.
        assert!(Block::Water.is_water());
        assert!(Block::Water.is_fluid());
        assert!(!Block::Fluid.is_water(), "lava is not water");
        assert!(Block::Fluid.is_fluid());
        assert!(!Block::Air.is_water());
    }

    #[test]
    fn the_three_stage_arrays_are_copied_with_their_two_disagreeing_counts() {
        // `AbstractEntityAIStructure.java:767-786`: 2/2, 6 stages reported as 5, and
        // 8 stages reported as 6.
        assert_eq!(Stages::REMOVAL.list().len(), 2);
        assert_eq!(Stages::REMOVAL.reported_total, 2);
        assert_eq!(Stages::UPGRADE.list().len(), 6);
        assert_eq!(Stages::UPGRADE.reported_total, 5);
        assert_eq!(Stages::NEW_BUILD.list().len(), 8);
        assert_eq!(Stages::NEW_BUILD.reported_total, 6);
        assert_eq!(OrderKind::Build.stages(), Stages::NEW_BUILD);
        assert_eq!(OrderKind::Upgrade.stages(), Stages::UPGRADE);
        assert_eq!(OrderKind::Repair.stages(), Stages::UPGRADE);
        assert_eq!(OrderKind::Remove.stages(), Stages::REMOVAL);
        assert!(OrderKind::Remove.is_removal());
        assert!(!OrderKind::Build.is_removal());
    }

    #[test]
    fn the_last_stage_has_no_successor_and_the_first_one_is_clear() {
        // `BuildingStructureHandler.nextStage` (`:144-147`).
        assert_eq!(
            Stages::NEW_BUILD.next(Stage::Clear),
            Some(Stage::BuildFrame)
        );
        assert_eq!(Stages::NEW_BUILD.next(Stage::Spawn), None);
        assert_eq!(Stages::REMOVAL.next(Stage::Remove), None);
        assert_eq!(Stages::REMOVAL.next(Stage::RemoveWater), Some(Stage::Remove));
        // A stage that is not in the list has no successor either.
        assert_eq!(Stages::REMOVAL.next(Stage::Decorate), None);
        // `is_work` is false only for CLEAR (`BuildingStructureHandler.java:317`,
        // `allowReplace()`).
        assert!(!Stages::NEW_BUILD.is_work(Stage::Clear));
        assert!(Stages::NEW_BUILD.is_work(Stage::BuildSolid));
        assert_eq!(Stage::ClearNonSolids.java_name(), "CLEAR_NON_SOLIDS");
    }

    #[test]
    fn a_barrel_is_harvestable_when_done_and_fillable_only_when_not_working() {
        let at = Pos::new(4, 65, 0);
        assert!(Barrel::done(at).done);
        assert!(!Barrel::done(at).working);
        assert!(!Barrel::empty(at).done);
        assert!(!Barrel::empty(at).working);
        assert!(Barrel::busy(at).working, "a working barrel is not fillable");
    }

    #[test]
    fn the_default_world_is_a_hired_worker_in_the_right_hut_with_nothing_to_do() {
        let facts = WorldFacts::new();
        assert!(facts.worker.hired);
        assert!(facts.worker.job_matches_building);
        assert!(!facts.worker.paused);
        assert!(!facts.worker.deliveryman);
        assert!(!facts.inventory.full);
        assert_eq!(facts.inventory.slots, 27);
        assert!(facts.building.exists);
        assert!(!facts.building.full);
        assert_eq!(facts.building.max_equipment_level, 1);
        assert_eq!(facts.building.pickup_priority, 0);
        assert!(facts.blocks.is_empty());
        // A job whose AI is not ported is not the same as "no facts today".
        assert_eq!(facts.job, JobFacts::Unported);
        assert!(facts.composter().is_none());
        assert!(facts.builder().is_none());
    }

    #[test]
    fn the_three_crafting_trades_carry_their_facts_through_world_facts() {
        let sawmill = WorldFacts {
            job: JobFacts::Sawmill(crate::ai_build::crafter::CraftFacts {
                task_queue: 1,
                ..crate::ai_build::crafter::CraftFacts::default()
            }),
            ..WorldFacts::new()
        };
        assert_eq!(sawmill.sawmill().map(|facts| facts.task_queue), Some(1));
        assert!(sawmill.sifter().is_none());
        assert!(sawmill.smelter().is_none());

        let sifter = WorldFacts {
            job: JobFacts::Sifter(crate::ai_work_04::SiftFacts {
                daily_quantity: 64,
                ..crate::ai_work_04::SiftFacts::default()
            }),
            ..WorldFacts::new()
        };
        assert_eq!(sifter.sifter().map(|facts| facts.daily_quantity), Some(64));
        assert!(sifter.sawmill().is_none());
        assert!(sifter.smelter().is_none());

        let smelter = WorldFacts {
            job: JobFacts::Smelter(crate::ai_work_04::SmelterFacts::new()),
            ..WorldFacts::new()
        };
        assert!(smelter.smelter().is_some());
        assert!(smelter.sawmill().is_none());
        assert!(smelter.sifter().is_none());
    }

    /// A palette entry with no properties — enough for a blueprint built by hand.
    fn state(id: &str) -> crate::blueprint::format::StateRef {
        std::sync::Arc::new(crate::blueprint::format::BlockState {
            name: id.to_owned(),
            properties: Default::default(),
        })
    }

    /// A blueprint built in memory, `cells` in the parser's order: y, then z, then x
    /// (`Blueprint::block_at`).
    fn blueprint(size: (u16, u16, u16), cells: &[&str]) -> crate::blueprint::format::Blueprint {
        let (sx, sy, sz) = size;
        let mut blocks = Vec::with_capacity(cells.len());
        for (index, id) in cells.iter().enumerate() {
            let x = index % usize::from(sx);
            let z = (index / usize::from(sx)) % usize::from(sz);
            let y = index / (usize::from(sx) * usize::from(sz));
            blocks.push(crate::blueprint::format::Block {
                pos: crate::blueprint::format::Pos::new(x as i32, y as i32, z as i32),
                palette_index: 0,
                state: state(id),
            });
        }
        crate::blueprint::format::Blueprint {
            format_version: 1,
            data_version: 3465,
            size: crate::blueprint::format::Size {
                x: sx,
                y: sy,
                z: sz,
            },
            name: None,
            architects: Vec::new(),
            required_mods: Vec::new(),
            primary_offset: None,
            palette: Vec::new(),
            blocks,
            block_entities: Vec::new(),
            entities: Vec::new(),
        }
    }

    #[test]
    fn a_walk_step_maps_to_the_placement_structure_step_reads() {
        // `AbstractEntityAIStructure.java:467-487` and `:517-534`.
        assert_eq!(
            placement_of(crate::blueprint_iterators::Step::Cell(
                crate::blueprint::format::Pos::new(3, 64, 5)
            )),
            Placement::Placed
        );
        assert_eq!(
            placement_of(crate::blueprint_iterators::Step::Finished),
            Placement::Finished
        );
        assert_eq!(
            placement_of(crate::blueprint_iterators::Step::ConfigLimit),
            Placement::LimitReached
        );
    }

    #[test]
    fn a_two_cell_layer_walks_both_cells_then_finishes() {
        let structure = blueprint((2, 1, 1), &["minecraft:stone", "minecraft:stone"]);
        let world = Blocks::new();
        let (first, at) = next_cell(&structure, &world, 0, None).expect("layer 0 exists");
        assert_eq!((first, at), (Placement::Placed, Some(Pos::new(0, 0, 0))));
        let (second, at) = next_cell(&structure, &world, 0, at).expect("layer 0 exists");
        assert_eq!((second, at), (Placement::Placed, Some(Pos::new(1, 0, 0))));
        let (end, at) = next_cell(&structure, &world, 0, at).expect("layer 0 exists");
        assert_eq!((end, at), (Placement::Finished, None));
    }

    #[test]
    fn a_cell_the_blueprint_and_the_world_call_air_is_skipped() {
        // `AbstractBlueprintIterator.java:105-113`, both `continue`s as one test.
        let structure = blueprint(
            (3, 1, 1),
            &["minecraft:stone", "minecraft:air", "minecraft:stone"],
        );
        // Every unreported position is air (`Blocks::at`).
        let world = Blocks::new();
        let (first, at) = next_cell(&structure, &world, 0, None).expect("layer 0 exists");
        assert_eq!((first, at), (Placement::Placed, Some(Pos::new(0, 0, 0))));
        let (next, at) = next_cell(&structure, &world, 0, at).expect("layer 0 exists");
        assert_eq!(
            (next, at),
            (Placement::Placed, Some(Pos::new(2, 0, 0))),
            "the air cell is skipped, not returned"
        );
    }

    #[test]
    fn a_blueprint_air_cell_the_world_still_holds_is_not_skipped() {
        // The second half of the predicate: the builder has to break it.
        let structure = blueprint((2, 1, 1), &["minecraft:air", "minecraft:stone"]);
        let mut world = Blocks::new();
        world.set(Pos::new(0, 0, 0), Block::Solid);
        let (placement, at) = next_cell(&structure, &world, 0, None).expect("layer 0 exists");
        assert_eq!(
            (placement, at),
            (Placement::Placed, Some(Pos::new(0, 0, 0)))
        );
    }

    #[test]
    fn an_all_air_layer_finishes_on_the_first_call() {
        let structure = blueprint((2, 1, 1), &["minecraft:air", "minecraft:air"]);
        let world = Blocks::new();
        assert_eq!(
            next_cell(&structure, &world, 0, None).expect("layer 0 exists"),
            (Placement::Finished, None)
        );
    }

    #[test]
    fn a_layer_outside_the_blueprint_is_refused() {
        let structure = blueprint((1, 1, 1), &["minecraft:stone"]);
        let world = Blocks::new();
        assert_eq!(
            next_cell(&structure, &world, 1, None),
            Err(crate::blueprint_iterators::Refusal::LayerOutOfRange {
                layer: 1,
                height: 1
            })
        );
    }
}
