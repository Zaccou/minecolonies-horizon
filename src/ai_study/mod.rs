//! The student's goal: walk to a bookshelf of the library, study one pass at it,
//! and do it again — `EntityAIStudy`, the trade `Job::Student` was missing.
//!
//! Java reference: `core/entity/ai/workers/education/EntityAIStudy.java` (204 lines
//! on the Debian source tree) — the constructor's `registerTargets` (`:74-77`),
//! `study` (`:108-189`), `startWorkingAtOwnBuilding` (`:196-203`) — on top of
//! `colony/jobs/JobStudent.java` (41 lines, no state of its own),
//! `colony/buildings/workerbuildings/BuildingLibrary.java` (`getRandomBookShelf`,
//! `:111-124`) and `core/datalistener/StudyItemListener.java` (the `study_items`
//! data pack, `:52`, `:92-107`).
//!
//! ## What the parent actually does
//!
//! `AbstractEntityAISkill.java` is **24 lines**: a class declaration and a constructor
//! that forwards to `super(job)` (`:14-23`). It registers nothing, overrides nothing,
//! and declares no field. Everything this AI inherits comes from
//! `AbstractEntityAIBasic`, which is already ported:
//!
//! | Parent responsibility | Where it lives in this port |
//! | --- | --- |
//! | the fourteen base targets (`AbstractEntityAIBasic.java:204-259`) | `crate::ai::worker::register_base` (`src/ai/worker.rs:1591`) |
//! | `setDelay` / `waitingForSomething` (`:497-517`) | `crate::ai::worker::Memory::base` — the delay is recorded here, spent there |
//! | `walkToBuilding` / `walkToSafePos` (`:757-766`, `:830-832`) | a fact (`at_book_shelf`) plus [`at_hut`]; no pathfinder in the SDK |
//! | the Intelligence roll (`tryLevelUpIntelligence`, `CitizenSkillHandler.java:151-164`) | already ported as `crate::citizen_handlers::skill::intelligence_level_up` (`src/citizen_handlers/skill.rs:171-190`) |
//! | experience helpers | `crate::citizen_handlers::experience` (`addXpToSkill` / `removeXpFromSkill`) |
//! | render meta and the page-turn sound (`:89-102`, `:185`) | **client**: nothing here, see `MANQUANT.md` §4 |
//!
//! So this module adds a table, not a second tick loop: [`StudyState`] is one enum
//! holding the base states plus `STUDY` (as `AIWorkerState` does for all 127 states),
//! and [`StudyAi`] registers three constructor targets and the way back out of the
//! base states it touches.
//!
//! ## The table this adds
//!
//! | # | State | Rule | Rate | Java |
//! | ---: | --- | --- | ---: | --- |
//! | 1 | `IDLE` | → `START_WORKING` | 1 | `EntityAIStudy.java:75` |
//! | 2 | `START_WORKING` | `startWorkingAtOwnBuilding` | 20 | `:76` |
//! | 3 | `STUDY` | `study` | 20 | `:77` |
//!
//! `study` returns `getState()` in every branch but the fetch, so the pass repeats in
//! `STUDY`; `setDelay(STUDY_DELAY)` (`:187`) is what spaces it out, and that delay is
//! the base table's (see the row above). Unlike the researcher
//! (`EntityAIWorkResearcher.java:104` returns `START_WORKING`), the student never
//! re-walks to its hut between two passes.
//!
//! ## The two numbers a player will ask about
//!
//! **`STUDY_DELAY` = 1200** (`:54`) is the pause after every pass, in game ticks —
//! one pass per minute. It is **also** the walk budget (`:117-122`): `walkDelay` grows
//! by `TICKS_SECOND` per attempt, which is sixty seconds of walking, and then the
//! student studies wherever it stands. The reach of that walk is 4
//! (`walkToSafePos` → `AbstractEntityAIBasic.java:830-832`), not the 7 of
//! `walkToWorkPos` — the two helpers are different questions.
//!
//! **`ONE_IN_X_CHANCE` = 8** (`:49`) is the default Intelligence attempt when the
//! student holds nothing (`:161`); with an item it becomes
//! `8 * (10 / skill_increase_chance)` (`:171`), so a `skill_increase_chance` of 10
//! pays at the default rate and one of 20 pays twice as often. A zero in the data
//! pack divides by zero in floating point — **infinite** chance, i.e. always — which
//! [`StudyItem::skill_chance`] reproduces rather than guards.
//!
//! ## What this module does not do
//!
//! It does not walk, carry, request or level up. Every one of those is an [`Effect`]
//! the caller carries out, in Java's order, and every read the pass makes is a field
//! of [`StudyScene`]. `crate::citizen_handlers::skill::intelligence_level_up` is the
//! one ported function the caller can hand [`Effect::Study`] to. No SDK call: nothing
//! here imports `mod_api`.

pub mod facts;
pub mod state;

#[cfg(test)]
mod tests;

use core::fmt;

use crate::ai::facts::WorldFacts;
use crate::ai::state::{Action, ENTITY_AI_TICKRATE, Fired, Machine, Transition, WorkerState};
use crate::jobs::job::Job;

pub use facts::{StudyFacts, StudyItem, StudyMemory, StudyScene};
pub use state::{StudyRefusal, StudyState};

/// The job this module is the AI of (`jobs/job.rs:129`).
pub const JOB: Job = Job::Student;

/// `Constants.TICKS_SECOND` (`api/util/constant/Constants.java:21`): the rate both
/// trade targets run at, and the unit `walkDelay` is counted in.
pub const TICKS_SECOND: Constant<u32> = Constant {
    value: 20,
    source: "Constants.java:21",
};

/// `EntityNavigationUtils.BUILDING_REACH_DIST` (`EntityNavigationUtils.java:20`): how
/// close the student counts as **at its library**.
///
/// `walkToBuilding` (`AbstractEntityAIBasic.java:757-766`) calls
/// `EntityNavigationUtils.walkToBuilding` (`:115-124`), which passes this distance to
/// `walkToPosInBuilding`, and the arrival test is
/// `BlockPosUtil.dist(...) <= distToDesired` (`:72`). Comparing the squared distance
/// with `<= range²` is the same test on integer coordinates.
pub const BUILDING_REACH_DIST: Constant<i32> = Constant {
    value: 4,
    source: "EntityNavigationUtils.java:20",
};

/// `EntityAIStudy.java:149`: the count packed next to the fetch predicate —
/// `needsCurrently = new Tuple<>(itemStack -> studyItem.item() == itemStack.getItem(), 10)`.
pub const FETCH_COUNT: Constant<u32> = Constant {
    value: 10,
    source: "EntityAIStudy.java:149",
};

/// One numeric constant with the Java line that declares it.
///
/// The ticket's wording is literal: every constant of this trade carries its `source`
/// next to its value, so a reader never has to guess which of the two 8s or the two
/// 1200s a number came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Constant<T> {
    /// The value Java declares.
    pub value: T,
    /// `fichier.java:ligne` of the declaration.
    pub source: &'static str,
}

/// `EntityAIStudy.STUDY_DELAY` (`:54`): the pause after a pass **and** the walk
/// budget, in game ticks — 60 seconds both ways.
pub const STUDY_DELAY: Constant<u32> = Constant {
    value: 20 * 60,
    source: "EntityAIStudy.java:54",
};

/// `EntityAIStudy.ONE_IN_X_CHANCE` (`:49`): "one in eight" for the default
/// Intelligence attempt, and the multiplier of the item-weighted one (`:171`).
pub const ONE_IN_X_CHANCE: Constant<u32> = Constant {
    value: 8,
    source: "EntityAIStudy.java:49",
};

/// One target of the constructor's `registerTargets` (`:74-77`), with the line that
/// registers it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Goal {
    /// The state the target watches.
    pub state: StudyState,
    /// The rule this port names it by.
    pub rule: &'static str,
    /// `EntityAIStudy.java:ligne` of the `new AITarget(...)`.
    pub source: &'static str,
    /// `TickingTransition.tickRate`.
    pub tick_rate: u32,
}

/// The three goals `EntityAIStudy` registers, in Java's order (`:75-77`).
pub const GOALS: [Goal; 3] = [
    Goal {
        state: StudyState::Base(WorkerState::Idle),
        rule: "idleToStudy",
        source: "EntityAIStudy.java:75",
        tick_rate: 1,
    },
    Goal {
        state: StudyState::Base(WorkerState::StartWorking),
        rule: "startWorkingAtOwnBuilding",
        source: "EntityAIStudy.java:76",
        tick_rate: TICKS_SECOND.value,
    },
    Goal {
        state: StudyState::Study,
        rule: "study",
        source: "EntityAIStudy.java:77",
        tick_rate: TICKS_SECOND.value,
    },
];

/// One stack of the `StackList` the student asks for (`:154-158`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudyStack {
    /// The item registry id (`StudyItem.id`).
    pub item: String,
    /// `item.getDefaultInstance().getMaxStackSize()` (`:154`).
    pub count: u32,
}

/// The decision one pass returns: the next state, the refusal, and the orders.
pub type Decision = crate::decisions::DecisionWithEffects<StudyState, StudyRefusal, Effect>;

/// What one pass asks the caller to do — an order, not a fact and not a memory.
///
/// Java performs these in place, with the citizen and the building in hand: it fills
/// `needsCurrently` (`:149`), creates a `StackList` request (`:158`), sets the item in
/// hand (`:162`, `:170`), rolls Intelligence (`:161`, `:171`), breaks the item
/// (`:176-180`) and burns saturation (`:183`). None of that is a decision, so each one
/// leaves the machine as an [`Effect`] and the caller either carries it out or drops
/// it.
///
/// **The orders Java writes that have no variant here**, and where the caller must
/// put them instead — each is a write, none of them is a branch, so none can change
/// what the machine decides:
///
/// | Java | Where it belongs |
/// | --- | --- |
/// | `building.getModule(STATS_MODULE).increment(INT_LEVELED)` (`:173`) | with the caller that applies [`Effect::Study`], only when it answered "leveled" and `counts_level` is set |
/// | `increment(ITEM_USED + ";" + item.getDescriptionId())` (`:179`) | with the caller that applies [`Effect::ConsumeStudyItem`] |
/// | `worker.queueSound(BOOK_PAGE_TURN, …)` (`:185`) | the client, on a pass that set its delay |
/// | `setDelay(STUDY_DELAY)` (`:187`) | recorded as `memory.base.delay`; the base table spends it (`AbstractEntityAIBasic.java:497-517`) |
///
/// `worker.setCanPickUpLoot(true)` (`:79`) is set once in the constructor, not per
/// pass, and has no decision in it either.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: the six orders this trade can give
pub enum Effect {
    /// `needsCurrently = new Tuple<>(predicate, 10)` (`:149`) followed by
    /// `return GATHERING_REQUIRED_MATERIALS` (`:150`).
    FetchStudyItem {
        /// The item whose predicate the fetch uses (`:149`).
        item: String,
        /// [`FETCH_COUNT`] = 10 (`:149`).
        count: u32,
    },
    /// `checkIfRequestForItemExistOrCreate(new StackList(itemsToRequest, "Study Items",
    /// amountToRequest))` (`:158`).
    RequestStudyItems {
        /// One stack per registered item, of its maximum size (`:152-157`).
        items: Vec<StudyStack>,
        /// The `StackList` count (`:153-158`), see `StudyFacts::request_amount`.
        amount: u32,
    },
    /// `worker.setItemInHand(MAIN_HAND, …)` (`:162`, `:170`): one of the item, or
    /// `ItemStack.EMPTY` when the student holds none.
    HoldItem {
        /// The item registry id, `None` for the empty hand.
        item: Option<String>,
    },
    /// `data.getCitizenSkillHandler().tryLevelUpIntelligence(data.getRandom(), chance, data)`
    /// (`:161`, `:171`).
    Study {
        /// The `customChance` argument, in Java's own unit — see
        /// [`StudyItem::skill_chance`].
        chance: f64,
        /// Whether the caller must increment `INT_LEVELED` when the roll answers
        /// `true` (`:171-174`). `false` in the request branch, where Java ignores the
        /// answer (`:161`).
        counts_level: bool,
    },
    /// `data.getInventory().extractItem(chosenSlot, 1, false)` (`:178`): the item broke.
    ConsumeStudyItem {
        /// The slot the item was taken from (`:168`, `:178`).
        slot: usize,
        /// The item registry id, for the `ITEM_USED` statistic (`:179`).
        item: String,
    },
    /// `worker.decreaseSaturationForContinuousAction()` (`:183`).
    DecreaseSaturation,
}

/// What one tick of the student's AI decided: the goal now in force, the rule that
/// chose it, the refusal if it went no further, and the orders it left.
#[derive(Clone, Debug, PartialEq)]
pub struct StudyOutcome {
    /// The goal in force after this tick.
    pub state: StudyState,
    /// The transition that ran, if one did.
    pub fired: Option<Fired<StudyState>>,
    /// The refusal recorded during this tick, if any.
    pub refusal: Option<StudyRefusal>,
    /// The orders this tick left for the caller.
    pub effects: Vec<Effect>,
}

impl StudyOutcome {
    /// The goal in force.
    pub fn goal(&self) -> StudyState {
        self.state
    }

    /// Why nothing moved, if the tick recorded a reason.
    pub fn why_not(&self) -> Option<StudyRefusal> {
        self.refusal
    }

    /// Whether this tick changed the goal.
    pub fn moved(&self) -> bool {
        matches!(self.fired, Some(fired) if fired.from != fired.to)
    }

    /// Whether the machine fell into a trap state (`BasicStateMachine.java:220-228`).
    pub fn faulted(&self) -> bool {
        matches!(self.fired, Some(fired) if fired.reset)
    }

    /// The Java line of the rule that ran, for a log line.
    pub fn why(&self) -> Option<&'static str> {
        self.fired.map(|fired| fired.java)
    }
}

/// One student AI: the machine, nothing else.
pub struct StudyAi {
    machine: Machine<StudyState, StudyScene>,
}

impl fmt::Debug for StudyAi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StudyAi")
            .field("machine", &self.machine)
            .finish()
    }
}

impl Default for StudyAi {
    fn default() -> StudyAi {
        StudyAi::new()
    }
}

impl StudyAi {
    /// The student's AI, starting in `IDLE` at `ENTITY_AI_TICKRATE`
    /// (`AbstractEntityCitizen.java:64`).
    ///
    /// Java starts in `INIT`, and `initSafetyChecks` (`AbstractEntityAIBasic.java:446-465`)
    /// sends it to `IDLE`; `INIT` and those checks belong to `crate::ai`, so this
    /// machine starts where that one arrives.
    pub fn new() -> StudyAi {
        let mut machine = Machine::new(StudyState::Base(WorkerState::Idle), ENTITY_AI_TICKRATE);
        register(&mut machine);
        StudyAi { machine }
    }

    /// A scene on `world`, whose student facts are read off it: the shelf is
    /// the library hut's position and arrival is measured within 4 blocks
    /// ([`StudyFacts::from_world`]).
    pub fn scene(&self, world: WorldFacts) -> StudyScene {
        let job = StudyFacts::from_world(&world);
        StudyScene::new(world, job)
    }

    /// A scene on `world` and `job`.
    pub fn scene_with(&self, world: WorldFacts, job: StudyFacts) -> StudyScene {
        StudyScene::new(world, job)
    }

    /// The state the machine is in (`AbstractAISkeleton.getState`, `:106-109`).
    pub fn state(&self) -> StudyState {
        self.machine.state()
    }

    /// The last trap, if a tick fell into one (`BasicStateMachine.java:220-228`).
    pub fn missing(&self) -> Option<crate::ai::state::MissingTransition<StudyState>> {
        self.machine.missing()
    }

    /// `AbstractAISkeleton.resetAI` (`:134-138`).
    pub fn reset(&mut self) {
        self.machine.reset();
    }

    /// The machine itself, for a caller that wants to read the table.
    pub fn machine(&self) -> &Machine<StudyState, StudyScene> {
        &self.machine
    }

    /// One AI tick (`AbstractAISkeleton.tick`, `:61-65`).
    pub fn tick(&mut self, scene: &mut StudyScene) -> StudyOutcome {
        scene.refusal = None;
        scene.effects.clear();
        let fired = self.machine.tick(scene);
        StudyOutcome {
            state: self.machine.state(),
            fired,
            refusal: scene.refusal,
            effects: core::mem::take(&mut scene.effects),
        }
    }
}

/// `EntityAIStudy.startWorkingAtOwnBuilding` (`:196-203`): get to the library, then
/// go study.
///
/// `walkToBuilding()` answered false is `return getState()` (`:198-200`), so the
/// refusal is [`StudyRefusal::NotAtBuilding`] and the state does not move — the
/// caller's navigation walks this tick.
///
/// **It does not pick a shelf.** Unlike the researcher (`EntityAIWorkResearcher.java:
/// 118-121`), `EntityAIStudy` picks `studyPos` only inside `study` (`:112-115`), so
/// `memory.study_pos` is left alone here and the first `STUDY` tick chooses it.
pub fn start_working(facts: &WorldFacts) -> Decision {
    if !at_hut(facts) {
        // `if (!walkToBuilding()) return getState();` (`:198-200`).
        return Decision::refuse(StudyRefusal::NotAtBuilding);
    }
    Decision::go(StudyState::Study) // `return STUDY;` (`:202`)
}

/// `EntityAIStudy.study` (`:108-189`): one study pass at a bookshelf.
///
/// The walk comes first (`:112-122`), the item choice second (`:124-181`), and the
/// bookkeeping last (`:183-188`) — in that order, because a pass that cannot walk
/// still studies after the budget expires, and a pass that uses an item still pays
/// its saturation and sets its delay. The one early return is the library fetch
/// (`:150`), which leaves before the bookkeeping exactly as Java does.
pub fn study(_facts: &WorldFacts, trade: &StudyFacts, memory: &mut StudyMemory) -> Decision {
    if memory.study_pos.is_none() {
        // `if (studyPos == null) studyPos = building.getRandomBookShelf();` (`:112-115`).
        memory.study_pos = Some(trade.book_shelf);
    }

    if !trade.at_book_shelf && memory.walk_delay < STUDY_DELAY.value as i32 {
        // `walkDelay += TICKS_SECOND; return getState();` (`:117-120`).
        memory.walk_delay += TICKS_SECOND.value as i32;
        return Decision::refuse(StudyRefusal::NotAtBookshelf);
    }

    // `:122` — `walkDelay = 0`, and the pass goes on *where the student stands*.
    // Java does not walk a second time; it stops asking. This is the branch that makes
    // a library without a bookcase (its shelf is the hut's own position,
    // `BuildingLibrary.java:111-124`) still pay its Intelligence attempt.
    let abandoned_walk = !trade.at_book_shelf;
    memory.walk_delay = 0;

    // `return getState();` (`:188`) — the state the pass ends in, whatever happened.
    let mut decision = Decision::go(StudyState::Study);

    let available = trade.available();
    if available.is_empty() {
        // `:140-150` — a study item in the library is fetched, not requested.
        if let Some(item) = trade.in_building_item() {
            decision = decision
                .because(StudyRefusal::StudyItemInBuilding)
                .going(StudyState::Base(WorkerState::GatheringRequiredMaterials));
            decision.effects.push(Effect::FetchStudyItem {
                item: item.id.clone(),
                count: FETCH_COUNT.value,
            });
            // `return GATHERING_REQUIRED_MATERIALS;` (`:150`) — no bookkeeping, as in
            // Java: `walkDelay` was reset at `:122`, `studyPos` stays for the return.
            return decision;
        }

        // `:151-162` — ask for one stack of every registered item, then roll the
        // default Intelligence attempt with an empty hand.
        decision = decision.because(StudyRefusal::NoStudyItemOnHand);
        decision.effects.push(Effect::RequestStudyItems {
            items: trade.request_stacks(),
            amount: trade.request_amount(),
        });
        decision.effects.push(Effect::Study {
            chance: ONE_IN_X_CHANCE.value as f64,
            counts_level: false, // `:161` ignores the answer
        });
        decision.effects.push(Effect::HoldItem { item: None }); // `:162`
    } else if let Some(chosen) = trade.chosen() {
        // `:167-181` — hold the item, roll for Intelligence, and break it maybe.
        decision.effects.push(Effect::HoldItem {
            item: Some(chosen.id.clone()), // `:170`
        });
        decision.effects.push(Effect::Study {
            chance: chosen.skill_chance(), // `:171`
            counts_level: true,            // `:171-174`
        });
        // `if (world.random.nextInt(100) <= chosenItem.breakChance())` (`:176`) — the
        // comparison is **inclusive**, so a roll of zero breaks a zero-chance item.
        if trade.break_roll <= chosen.break_chance {
            if let Some(slot) = chosen.slot {
                decision.effects.push(Effect::ConsumeStudyItem {
                    slot, // `:168`, `:178`
                    item: chosen.id.clone(),
                });
            }
        }
    }

    // `:183-187` — the saturation, the forgotten shelf and the delay. The sound
    // (`:185`) is the client's, see the table on [`Effect`].
    decision.effects.push(Effect::DecreaseSaturation); // `:183`
    memory.study_pos = None; // `:184`
    memory.base.delay = STUDY_DELAY.value as i32; // `setDelay(STUDY_DELAY);` (`:187`)

    if abandoned_walk {
        // `because` keeps the first reason, so a real refusal recorded above wins.
        decision = decision.because(StudyRefusal::WalkAbandoned);
    }
    decision
}

/// `walkToBuilding()` (`AbstractEntityAIBasic.java:757-766`): the student is within
/// [`BUILDING_REACH_DIST`] of its hut.
///
/// Java's test is `BlockPosUtil.dist(worker.blockPosition(), building.getPosition())
/// <= 4` — euclidean, **non-strict** (`EntityNavigationUtils.java:72`, `:123`,
/// `BlockPosUtil.java:563-569`). Comparing the squared distance with `<= range²` is
/// the same test on integer coordinates, so a student exactly four blocks away counts
/// as arrived, as it does in Java.
pub fn at_hut(facts: &WorldFacts) -> bool {
    let reach = i64::from(BUILDING_REACH_DIST.value);
    facts.worker.at.dist_sqr(facts.building.position) <= reach * reach
}

/// The `START_WORKING` action: split the scene into the two fields the decision
/// needs, record the refusal, and keep the state when Java returns `getState()`.
fn start_working_action(scene: &mut StudyScene, state: StudyState) -> Option<StudyState> {
    let StudyScene { facts, refusal, .. } = scene;
    let decision = start_working(facts);
    *refusal = decision.refusal;
    decision.next.or(Some(state))
}

/// The `STUDY` action: the same split, plus the orders.
fn study_action(scene: &mut StudyScene, state: StudyState) -> Option<StudyState> {
    let StudyScene {
        facts,
        job,
        memory,
        refusal,
        effects,
    } = scene;
    let decision = study(facts, job, memory);
    *refusal = decision.refusal;
    *effects = decision.effects;
    decision.next.or(Some(state))
}

/// `afterDump` (`AbstractEntityAIBasic.java:1213-1222`): the exit of
/// `dumpInventory`. `PAUSED` when the citizen is paused (`:1215-1220`), `IDLE`
/// otherwise (`:1221`).
fn after_dump(scene: &mut StudyScene, _state: StudyState) -> Option<StudyState> {
    Some(StudyState::Base(if scene.facts.worker.paused {
        WorkerState::Paused
    } else {
        WorkerState::Idle
    }))
}

/// The student's table: the three constructor targets (`:75-77`) and the exit of the
/// three base states this trade enters or can be pulled into.
///
/// **This is not a second `register_base`.** `crate::ai::worker` already carries the
/// fourteen base targets over `WorkerState`, and this machine cannot hold them
/// (different state and facts types). What is registered here is only the way *back*
/// out of the base states the constructor does not own.
pub fn register(machine: &mut Machine<StudyState, StudyScene>) {
    // `:75` — `new AITarget(IDLE, START_WORKING, 1)`.
    machine.add(Transition::goto(
        GOALS[0].state,
        StudyState::Base(WorkerState::StartWorking),
        GOALS[0].rule,
        GOALS[0].source,
        GOALS[0].tick_rate,
    ));
    // `:76` — `new AITarget(START_WORKING, this::startWorkingAtOwnBuilding, TICKS_SECOND)`.
    machine.add(Transition::target(
        GOALS[1].state,
        GOALS[1].rule,
        GOALS[1].source,
        GOALS[1].tick_rate,
        Action::Run(start_working_action),
    ));
    // `:77` — `new AITarget(STUDY, this::study, TICKS_SECOND)`.
    machine.add(Transition::target(
        GOALS[2].state,
        GOALS[2].rule,
        GOALS[2].source,
        GOALS[2].tick_rate,
        Action::Run(study_action),
    ));

    // `new AITarget(INVENTORY_FULL, this::dumpInventory, 20)` (`AbstractEntityAIBasic.java:221`)
    // ending in `afterDump` (`:1213-1222`). The paused branch is tested first, as
    // Java does (`:1215`), and `Machine` walks a state's list in registration order.
    machine.add(Transition::target_when(
        StudyState::Base(WorkerState::InventoryFull),
        "afterDumpPaused",
        "AbstractEntityAIBasic.java:1215-1220",
        TICKS_SECOND.value,
        |scene: &StudyScene, _state: StudyState| scene.facts.worker.paused,
        Action::Fixed(Some(StudyState::Base(WorkerState::Paused))),
    ));
    machine.add(Transition::target(
        StudyState::Base(WorkerState::InventoryFull),
        "afterDump",
        "AbstractEntityAIBasic.java:1213-1222",
        TICKS_SECOND.value,
        Action::Run(after_dump),
    ));
    // `new AITarget(PAUSED, () -> !this.isPaused(), () -> IDLE, TICKS_SECOND)`
    // (`AbstractEntityAIBasic.java:251`): the condition is `!isPaused()`, and
    // `bePaused` (`:255`, rate 10) never leaves `PAUSED`.
    machine.add(Transition::target_when(
        StudyState::Base(WorkerState::Paused),
        "unpause",
        "AbstractEntityAIBasic.java:251",
        TICKS_SECOND.value,
        |scene: &StudyScene, _state: StudyState| !scene.facts.worker.paused,
        Action::Fixed(Some(StudyState::Base(WorkerState::Idle))),
    ));
    // `new AITarget(GATHERING_REQUIRED_MATERIALS, this::getNeededItem, TICKS_SECOND)`
    // (`:242`), which answers `getStateAfterPickUp()`, `START_WORKING` (`:323-326`).
    machine.add(Transition::goto(
        StudyState::Base(WorkerState::GatheringRequiredMaterials),
        StudyState::Base(WorkerState::StartWorking),
        "getStateAfterPickUp",
        "AbstractEntityAIBasic.java:242, :323-326",
        TICKS_SECOND.value,
    ));
}
