use super::super::facts::WorldFacts;
use super::super::state::{Machine, WorkerState};
use super::*;

/// The [`WorkerState`] that names this smelter state, when one does — the join with
/// the fourteen-target base table, as [`work_base`] is for `crate::ai_work_01`.
///
/// The four furnace states and `CRUSH` have no `WorkerState` counterpart, so after one
/// of them [`JobAi::state`] keeps the base state the machine was in before it.
pub(super) fn craft_base(state: crate::ai_work_02::WorkState) -> Option<WorkerState> {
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

/// Copy this tick's citizen skill levels into the kept workshop scene's two
/// trade skills — and nothing else, so the scene's memory (`walkTo`,
/// `EntityAIWorkAlchemist.java:91`) survives.
///
/// The skills are read through the trade's employment (`getModuleForJob()`,
/// `AbstractEntityAIRequestSmelter.java:122`, `:675`), as
/// `WorkAi::scene_with_levels` reads them (`src/ai_work_01/mod.rs:300`): the
/// alchemist's primary is Dexterity and its secondary Mana
/// (`BuildingModules.java:252`), the baker's are Knowledge and Dexterity. A
/// level is bounded to `0..=99` before the `u8` conversion, never truncated.
/// The blacksmith's facts carry no skill (`TradeFacts::Blacksmith`): nothing
/// to fill.
pub(super) fn refresh_work_skills(
    work_scene: &mut crate::ai_work_01::state::Scene,
    trade: crate::ai_work_01::Trade,
    levels: &[i32; 11],
) {
    let job = match trade {
        crate::ai_work_01::Trade::Alchemist => Job::Alchemist,
        crate::ai_work_01::Trade::Baker => Job::Baker,
        crate::ai_work_01::Trade::Blacksmith => Job::Blacksmith,
    };
    if let Some((primary, secondary)) =
        job.employments().find_map(|employment| employment.skills())
    {
        let bounded = |skill: crate::jobs::Skill| -> u8 {
            u8::try_from(
                levels[crate::entity::data::Skills::index(skill)]
                    .clamp(0, crate::jobs::MAX_CITIZEN_LEVEL),
            )
            .unwrap_or(0)
        };
        match &mut work_scene.job {
            crate::ai_work_01::facts::TradeFacts::Alchemist(facts) => {
                facts.primary_skill = bounded(primary);
                facts.secondary_skill = bounded(secondary);
            }
            crate::ai_work_01::facts::TradeFacts::Baker(facts) => {
                facts.primary_skill = bounded(primary);
                facts.secondary_skill = bounded(secondary);
            }
            crate::ai_work_01::facts::TradeFacts::Blacksmith => {}
        }
    }
}

/// The [`WorkerState`] that names this workshop state, when one does — the join with
/// the fourteen-target base table, as [`crate::ai_work_11::TradeState::base`] is for
/// the trade module.
///
/// `QUERY_ITEMS`, `GET_RECIPE` and `CRAFT` have no `WorkerState` counterpart, so after
/// one of them [`JobAi::state`] keeps the base state the machine was in before it.
pub(super) fn work_base(state: crate::ai_work_01::WorkState) -> Option<WorkerState> {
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
pub(super) fn work03_base(state: crate::ai_work_03::TradeState) -> Option<WorkerState> {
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
pub(super) fn concrete_base(state: crate::ai_work_13::ConcreteState) -> Option<WorkerState> {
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

/// Add what one agricultural tick earned to the common scene's experience.
///
/// The farmer's harvest is written into its scene memory
/// (`addExperience(XP_PER_HARVEST)`, `EntityAIWorkFarmer.java:670`) — the same
/// sum the `gather` branch above makes for its own trades; the fisherman shares
/// the scene and writes no harvest there. The florist carries hers on the tick's
/// `Harvest` work (`XP_PER_BLOCK` in `mineBlock`, then `XP_PER_FLOWER`,
/// `EntityAIWorkFlorist.java:277`). The farmer's counter is cleared after the
/// sum, so one harvest on a kept scene is never paid twice.
pub(super) fn credit_agri_experience(
    scene: &mut Scene,
    agri_scene: &mut crate::ai_work_08::AgriScene,
    outcome: &crate::ai_work_08::AgriOutcome,
) {
    match agri_scene {
        crate::ai_work_08::AgriScene::Gather(gather) => {
            scene.experience += gather.memory.farmer.experience;
            gather.memory.farmer.experience = 0.0;
        }
        crate::ai_work_08::AgriScene::Florist(_) => {
            for work in &outcome.works {
                if let crate::ai_work_08::AgriWork::Harvest { experience, .. } = work {
                    scene.experience += *experience;
                }
            }
        }
    }
}

/// Add what one education tick earned to the common scene's experience: the
/// teacher's own share of a lesson (`addExperience(0.1)`,
/// `EntityAIWorkTeacher.java:169`) and each study pass's
/// (`addExperience(XP_PER_STUDYPOS)`, `EntityAIWorkResearcher.java:100`). The
/// pupil's share of a lesson is the pupil's own Intelligence gain (`:162-166`,
/// paid through the request the pupil carries) and is not paid here.
/// `crate::ai_work_06` has no `Effect::xp()` to reuse, unlike `crate::ai_work_12`:
/// the match stays local.
pub(super) fn credit_edu_experience(scene: &mut Scene, outcome: &crate::ai_work_06::EduOutcome) {
    for effect in &outcome.effects {
        match effect {
            crate::ai_work_06::Effect::Studied { xp, .. } => scene.experience += *xp,
            crate::ai_work_06::Effect::Taught { teacher_xp, .. } => {
                scene.experience += *teacher_xp
            }
            _ => {}
        }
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
pub(super) fn inventory_needs_dump(scene: &Scene, state: WorkerState) -> bool {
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
        NeedsItemRule::Structure => crate::ai::builder::structure_check_if_needs_item(scene, state),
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
pub(super) fn should_restart(scene: &Scene, _: WorkerState) -> bool {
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
pub(super) fn waiting_for_something(scene: &mut Scene, state: WorkerState) -> Option<WorkerState> {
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
pub(super) fn wait_for_requests(scene: &mut Scene, _: WorkerState) -> Option<WorkerState> {
    scene.memory.delay = DELAY_REQUESTS as i32; // :536
    look_for_requests(scene)
}

/// `AbstractEntityAIBasic.DELAY_RECHECK` is what `waitForRequests` sets
/// (`:536`); kept under its own name so the two uses of the same number are visible.
pub const DELAY_REQUESTS: u32 = DELAY_RECHECK;

/// `lookForRequests` (`:546-643`).
pub(super) fn look_for_requests(scene: &mut Scene) -> Option<WorkerState> {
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
pub(super) fn get_needed_item(scene: &mut Scene, state: WorkerState) -> Option<WorkerState> {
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
pub(super) fn restart(scene: &mut Scene, _: WorkerState) -> Option<WorkerState> {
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
