//! The scenarios: a set of facts, ticked, that walks the **same sequence of states**
//! as Java does — which is the test this module exists for.
//!
//! Each scenario names the Java method whose body it is replaying and asserts on the
//! states in the order the machine entered them, not on a single call. A single call
//! would pass with the branches in any order; a sequence will not.
//!
//! **What a sequence proves, and what it does not.** The order and the branching are
//! Java's. The *timing* is not: `setDelay(STUDY_DELAY)` (`EntityAIStudy.java:187`) is
//! spent by the base class's `waitingForSomething` (`AbstractEntityAIBasic.java:497-517`),
//! which belongs to `crate::ai::worker`'s table and cannot live inside this machine
//! (see `MANQUANT.md` §1). So a loop here is faster than a loop in the game by
//! exactly the delay the base table would have burned, and the scenarios assert the
//! delay *value* instead.
//!
//! **Why 20 game ticks per tick of the counter.** The constructor builds its targets
//! with `TICKS_SECOND` (`EntityAIStudy.java:76-77`) and the machine ticks at
//! `ENTITY_AI_TICKRATE` = 5 (`AbstractEntityCitizen.java:64`), so a study pass runs
//! once every four machine ticks — one second of game time. That is what makes
//! `walkDelay` a second counter.

use crate::ai::facts::{Pos, WorkerFacts, WorldFacts};
use crate::ai::state::WorkerState;
use crate::jobs::job::Job;

use super::facts::{StudyFacts, StudyItem, StudyMemory, StudyScene};
use super::{
    Effect, GOALS, JOB, ONE_IN_X_CHANCE, STUDY_DELAY, StudyAi, StudyOutcome, StudyRefusal,
    StudyState, TICKS_SECOND, at_hut, study,
};

/// Tick `ai` `ticks` times on `scene` and give back every outcome, in order.
fn run(ai: &mut StudyAi, scene: &mut StudyScene, ticks: usize) -> Vec<StudyOutcome> {
    (0..ticks).map(|_| ai.tick(scene)).collect()
}

/// The states a run passed through, with consecutive repeats folded — so a transition
/// that holds its state (`return getState()`) does not hide the ones that moved.
fn states(outcomes: &[StudyOutcome]) -> Vec<StudyState> {
    let mut path: Vec<StudyState> = Vec::new();
    for outcome in outcomes {
        if path.last() != Some(&outcome.state) {
            path.push(outcome.state);
        }
    }
    path
}

/// The whole journey: where the machine started, then every state it stood in.
fn journey(start: StudyState, outcomes: &[StudyOutcome]) -> Vec<StudyState> {
    let mut path = vec![start];
    for state in states(outcomes) {
        if path.last() != Some(&state) {
            path.push(state);
        }
    }
    path
}

/// Every refusal the run recorded, in order, without the repeats.
fn refusals(outcomes: &[StudyOutcome]) -> Vec<StudyRefusal> {
    let mut seen: Vec<StudyRefusal> = Vec::new();
    for outcome in outcomes {
        if let Some(refusal) = outcome.refusal {
            if seen.last() != Some(&refusal) {
                seen.push(refusal);
            }
        }
    }
    seen
}

/// Every effect the run left, in order.
fn effects(outcomes: &[StudyOutcome]) -> Vec<Effect> {
    outcomes
        .iter()
        .flat_map(|outcome| outcome.effects.iter().cloned())
        .collect()
}

/// The rules that actually fired, in order: the transition history Java keeps in its
/// twenty-entry ring (`BasicStateMachine.java:66-70`).
fn rules(outcomes: &[StudyOutcome]) -> Vec<&'static str> {
    outcomes
        .iter()
        .filter_map(|outcome| outcome.fired.map(|fired| fired.rule))
        .collect()
}

/// How many times `rule` ran.
fn passes(outcomes: &[StudyOutcome], rule: &str) -> usize {
    rules(outcomes)
        .into_iter()
        .filter(|fired| *fired == rule)
        .count()
}

/// A library with a bookcase, a student standing at it, and one book it holds.
///
/// `break_roll` 50 is above the book's 20, so the nominal pass keeps its item.
fn nominal() -> StudyScene {
    let job = StudyFacts {
        book_shelf: Pos::new(2, 65, 2),
        at_book_shelf: true,
        items: vec![StudyItem::new("book", 10, 20).held(3)],
        break_roll: 50,
        ..StudyFacts::default()
    };
    StudyScene::new(WorldFacts::new(), job)
}

#[test]
fn the_student_runs_idle_start_working_study_and_stays_there() {
    // `EntityAIStudy.java:75-77` then `:188` — `IDLE → START_WORKING → STUDY → STUDY`.
    let mut ai = StudyAi::new();
    let start = ai.state();
    let mut scene = nominal();
    let outcomes = run(&mut ai, &mut scene, 20);

    assert_eq!(
        journey(start, &outcomes),
        vec![
            StudyState::Base(WorkerState::Idle),
            StudyState::Base(WorkerState::StartWorking),
            StudyState::Study,
        ],
        "STUDY holds: `study` returns `getState()`"
    );
    // The first three rules are the constructor's, the rest is the repeating pass.
    let fired = rules(&outcomes);
    assert_eq!(
        &fired[..3],
        &["idleToStudy", "startWorkingAtOwnBuilding", "study"]
    );
    assert!(fired[3..].iter().all(|rule| *rule == "study"));
    assert_eq!(
        passes(&outcomes, "study"),
        5,
        "one pass per four machine ticks"
    );

    // Each pass holds the book, rolls Intelligence at 8 * (10 / 10), and burns
    // saturation (`:170-171`, `:183`) — in that order.
    let produced = effects(&outcomes);
    assert_eq!(produced.len(), 5 * 3);
    for pass in produced.chunks(3) {
        assert_eq!(
            pass[0],
            Effect::HoldItem {
                item: Some("book".to_string())
            }
        );
        assert_eq!(
            pass[1],
            Effect::Study {
                chance: 8.0,
                counts_level: true
            }
        );
        assert_eq!(pass[2], Effect::DecreaseSaturation);
    }
    // `setDelay(STUDY_DELAY)` (`:187`) and `studyPos = null` (`:184`).
    assert_eq!(scene.memory.base.delay, STUDY_DELAY.value as i32);
    assert_eq!(scene.memory.study_pos, None);
    assert!(
        refusals(&outcomes).is_empty(),
        "the happy path refuses nothing"
    );
    assert!(ai.missing().is_none());
}

#[test]
fn a_student_that_never_reaches_the_shelf_stays_in_study_for_one_second_per_pass() {
    // `EntityAIStudy.java:117-120` — `walkDelay < STUDY_DELAY` is `getState()`.
    let mut ai = StudyAi::new();
    let job = StudyFacts {
        at_book_shelf: false,
        items: vec![StudyItem::new("book", 10, 20).held(3)],
        ..StudyFacts::default()
    };
    let start = ai.state();
    let mut scene = StudyScene::new(WorldFacts::new(), job);
    let outcomes = run(&mut ai, &mut scene, 40);

    assert_eq!(
        journey(start, &outcomes),
        vec![
            StudyState::Base(WorkerState::Idle),
            StudyState::Base(WorkerState::StartWorking),
            StudyState::Study,
        ],
        "STUDY holds until the walk budget expires"
    );
    assert_eq!(passes(&outcomes, "study"), 10, "ten of the sixty seconds");
    assert!(effects(&outcomes).is_empty(), "no pass, no book, no roll");
    assert_eq!(refusals(&outcomes), vec![StudyRefusal::NotAtBookshelf]);
    assert_eq!(scene.memory.walk_delay, 10 * TICKS_SECOND.value as i32);
    // The shelf was drawn on the first pass and is kept while walking (`:112-115`).
    assert_eq!(scene.memory.study_pos, Some(Pos::new(0, 64, 0)));
}

#[test]
fn the_sixty_second_budget_is_exactly_sixty_passes_of_twenty_ticks() {
    // `:117-122`: the same `STUDY_DELAY` is the walk budget; the 61st second studies.
    let facts = StudyFacts {
        at_book_shelf: false,
        items: vec![StudyItem::new("book", 10, 20).held(3)],
        break_roll: 50,
        ..StudyFacts::default()
    };
    let world = WorldFacts::new();
    let mut memory = StudyMemory::default();
    for second in 0..(STUDY_DELAY.value / TICKS_SECOND.value) {
        let decision = study(&world, &facts, &mut memory);
        assert_eq!(
            decision.refusal,
            Some(StudyRefusal::NotAtBookshelf),
            "second {second}"
        );
        assert!(decision.effects.is_empty(), "the walk pays nothing yet");
    }
    assert_eq!(memory.walk_delay, STUDY_DELAY.value as i32);

    let decision = study(&world, &facts, &mut memory);
    // The 61st pass abandons the walk, studies where it stands, and says so.
    assert_eq!(decision.refusal, Some(StudyRefusal::WalkAbandoned));
    assert!(
        decision
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::Study { .. }))
    );
    assert_eq!(memory.walk_delay, 0, "the budget is spent, not kept");
}

#[test]
fn a_library_holding_a_study_item_sends_the_student_to_fetch_it() {
    // `:140-150` — the first `bSlot > -1` wins, then `return GATHERING_REQUIRED_MATERIALS`.
    let mut ai = StudyAi::new();
    let job = StudyFacts {
        at_book_shelf: true,
        items: vec![StudyItem::new("book", 10, 20).stored()],
        ..StudyFacts::default()
    };
    let start = ai.state();
    let mut scene = StudyScene::new(WorldFacts::new(), job);
    let outcomes = run(&mut ai, &mut scene, 6);

    assert_eq!(
        journey(start, &outcomes),
        vec![
            StudyState::Base(WorkerState::Idle),
            StudyState::Base(WorkerState::StartWorking),
            StudyState::Study,
            StudyState::Base(WorkerState::GatheringRequiredMaterials),
            StudyState::Base(WorkerState::StartWorking),
        ],
        "STUDY hands over to the fetch, which `getNeededItem` ends in START_WORKING"
    );
    assert!(rules(&outcomes).contains(&"getStateAfterPickUp"));
    // One fetch order, carrying the predicate's item and the tuple's 10 (`:149`).
    assert_eq!(
        effects(&outcomes),
        vec![Effect::FetchStudyItem {
            item: "book".to_string(),
            count: 10
        }]
    );
    // The early return skips the bookkeeping: no delay, no saturation (`:150`).
    assert_eq!(scene.memory.base.delay, 0);
    assert_eq!(scene.memory.study_pos, Some(Pos::new(0, 64, 0)));
    assert_eq!(refusals(&outcomes), vec![StudyRefusal::StudyItemInBuilding]);
}

#[test]
fn no_item_anywhere_is_requested_and_the_default_roll_still_pays() {
    // `:151-162` — a `StackList` of every registered item, then the 1-in-8 roll.
    let mut ai = StudyAi::new();
    let job = StudyFacts {
        at_book_shelf: true,
        items: vec![
            StudyItem::new("book", 10, 20),
            StudyItem::new("paper", 10, 10),
        ],
        ..StudyFacts::default()
    };
    let mut scene = StudyScene::new(WorldFacts::new(), job);
    let outcomes = run(&mut ai, &mut scene, 4);

    assert_eq!(outcomes[2].state, StudyState::Study);
    assert_eq!(
        effects(&outcomes),
        vec![
            Effect::RequestStudyItems {
                items: vec![
                    super::StudyStack {
                        item: "book".to_string(),
                        count: 64
                    },
                    super::StudyStack {
                        item: "paper".to_string(),
                        count: 64
                    },
                ],
                amount: 20,
            },
            Effect::Study {
                chance: ONE_IN_X_CHANCE.value as f64,
                counts_level: false,
            },
            Effect::HoldItem { item: None },
            Effect::DecreaseSaturation,
        ],
        "the request, the roll, the empty hand, then the bookkeeping"
    );
    assert_eq!(refusals(&outcomes), vec![StudyRefusal::NoStudyItemOnHand]);
    assert_eq!(scene.memory.base.delay, STUDY_DELAY.value as i32);
}

#[test]
fn the_item_breaks_on_an_inclusive_roll_and_a_zero_chance_still_breaks_on_zero() {
    // `:176` — `nextInt(100) <= breakChance`, so 20 breaks on a roll of 20, and a
    // zero-chance item breaks on the 1% roll of zero.
    let held = |roll: u32, break_chance: u32| StudyFacts {
        at_book_shelf: true,
        items: vec![StudyItem::new("book", 10, break_chance).held(3)],
        break_roll: roll,
        ..StudyFacts::default()
    };
    let consumes = |facts: StudyFacts| {
        let mut scene = StudyScene::new(WorldFacts::new(), facts);
        let decision = study(&WorldFacts::new(), &scene.job, &mut scene.memory);
        decision
            .effects
            .into_iter()
            .any(|effect| matches!(effect, Effect::ConsumeStudyItem { slot: 3, .. }))
    };
    assert!(consumes(held(20, 20)), "20 <= 20");
    assert!(!consumes(held(21, 20)), "21 > 20");
    assert!(consumes(held(0, 0)), "0 <= 0, the quirk of `<=`");
}

#[test]
fn a_student_far_from_the_library_never_leaves_start_working() {
    // `:198-200` — `if (!walkToBuilding()) return getState();`.
    let mut ai = StudyAi::new();
    let world = WorldFacts {
        worker: WorkerFacts {
            at: Pos::new(50, 64, 50),
            ..WorkerFacts::default()
        },
        ..WorldFacts::new()
    };
    let start = ai.state();
    let mut scene = StudyScene::new(world, StudyFacts::default());
    let outcomes = run(&mut ai, &mut scene, 3);

    assert_eq!(
        journey(start, &outcomes),
        vec![
            StudyState::Base(WorkerState::Idle),
            StudyState::Base(WorkerState::StartWorking),
        ]
    );
    assert_eq!(outcomes[1].refusal, Some(StudyRefusal::NotAtBuilding));
    assert_eq!(
        outcomes[1].state,
        StudyState::Base(WorkerState::StartWorking)
    );
}

#[test]
fn reset_puts_the_student_back_in_idle() {
    // `AbstractAISkeleton.resetAI` (`:134-138`).
    let mut ai = StudyAi::new();
    let mut scene = nominal();
    run(&mut ai, &mut scene, 8);
    assert_eq!(ai.state(), StudyState::Study);
    ai.reset();
    assert_eq!(ai.state(), StudyState::Base(WorkerState::Idle));
}

#[test]
fn every_state_of_the_table_can_be_left() {
    let ai = StudyAi::new();
    for state in StudyState::ALL {
        assert!(ai.machine().can_leave(state), "{state} has no exit");
    }
}

#[test]
fn the_constants_and_the_goal_table_name_their_java_lines() {
    // `:49`, `:54`, `:75-77`.
    assert_eq!(STUDY_DELAY.value, 1200);
    assert_eq!(STUDY_DELAY.source, "EntityAIStudy.java:54");
    assert_eq!(ONE_IN_X_CHANCE.value, 8);
    assert_eq!(ONE_IN_X_CHANCE.source, "EntityAIStudy.java:49");
    assert_eq!(JOB, Job::Student);

    assert_eq!(GOALS.len(), 3);
    assert_eq!(GOALS[0].state, StudyState::Base(WorkerState::Idle));
    assert_eq!(GOALS[0].rule, "idleToStudy");
    assert_eq!(GOALS[0].source, "EntityAIStudy.java:75");
    assert_eq!(GOALS[0].tick_rate, 1);
    assert_eq!(GOALS[1].state, StudyState::Base(WorkerState::StartWorking));
    assert_eq!(GOALS[1].source, "EntityAIStudy.java:76");
    assert_eq!(GOALS[1].tick_rate, TICKS_SECOND.value);
    assert_eq!(GOALS[2].state, StudyState::Study);
    assert_eq!(GOALS[2].source, "EntityAIStudy.java:77");
    assert_eq!(GOALS[2].tick_rate, TICKS_SECOND.value);
}

#[test]
fn the_hut_reach_is_four_blocks_and_inclusive() {
    // `EntityNavigationUtils.java:20`, `:72` — `<= 4`, euclidean.
    let at = |x: i32, z: i32| {
        let facts = WorldFacts {
            worker: WorkerFacts {
                at: Pos::new(x, 64, z),
                ..WorkerFacts::default()
            },
            ..WorldFacts::new()
        };
        at_hut(&facts)
    };
    assert!(at(0, 0), "on the hut block");
    assert!(at(4, 0), "exactly four blocks away");
    assert!(!at(5, 0), "five is too far");
    assert!(!at(3, 3), "3² + 3² = 18 > 16");
}

#[test]
fn the_scene_takes_its_shelf_from_the_library_hut() {
    // `BuildingLibrary.java:111-124` — no bookcase, the shelf is the hut.
    let mut world = WorldFacts::new();
    world.building.position = Pos::new(10, 64, 10);
    let scene = StudyAi::new().scene(world);
    assert_eq!(scene.job.book_shelf, Pos::new(10, 64, 10));
}

#[test]
fn the_scene_measures_arrival_at_the_shelf_in_four_blocks() {
    // `AbstractEntityAIBasic.java:830-832` — `walkToSafePos` reaches 4 blocks.
    let at = |z: i32| {
        let mut world = WorldFacts::new();
        world.building.position = Pos::new(10, 64, 10);
        world.worker.at = Pos::new(10, 64, z);
        StudyAi::new().scene(world).job.at_book_shelf
    };
    assert!(at(12), "two blocks from the shelf");
    assert!(at(14), "exactly four blocks away");
    assert!(!at(20), "ten blocks from the shelf");
}

#[test]
fn a_scene_without_a_reported_hut_does_not_claim_arrival_at_the_shelf() {
    // Hut and citizen both at the `(0, 64, 0)` defaults: nothing was reported,
    // so the scene must not claim the student is already at the shelf.
    let scene = StudyAi::new().scene(WorldFacts::new());
    assert!(!scene.job.at_book_shelf);
}
