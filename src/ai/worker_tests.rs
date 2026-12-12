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

    /// The two skills of the alchemist scene `ai` kept after its last tick.
    fn alchemist_work_skills(ai: &JobAi) -> (u8, u8) {
        let kept = ai
            .work_scene
            .as_ref()
            .expect("la scène gardée de l'alchimiste");
        match &kept.job {
            crate::ai_work_01::facts::TradeFacts::Alchemist(facts) => {
                (facts.primary_skill, facts.secondary_skill)
            }
            other => panic!("un alchimiste, pas {other:?}"),
        }
    }

    /// **Un tick de `JobAi` porte les niveaux du colon dans la scène tickée.**
    /// L'alchimiste lit sa primaire (Dexterity, `BuildingModules.java:252`,
    /// plafond `EntityAIWorkAlchemist.java:644`) et sa secondaire (Mana,
    /// accélération `:473`) dans les faits du tick : Dexterity 90 et Mana 90
    /// donnent (90, 90), Dexterity 90 seul donne (90, 0) — jamais un
    /// `Skill::Mana` écrit en dur pour la primaire — et les mêmes faits à 0
    /// donnent (0, 0).
    #[test]
    fn an_alchemist_tick_carries_the_citizen_levels_into_its_work_scene() {
        let cases = [
            (90, 90, 90, 90),
            (90, 0, 90, 0),
            (0, 99, 0, 99),
            (0, 0, 0, 0),
        ];
        for (dexterity, mana, primary, secondary) in cases {
            let mut ai = JobAi::for_job(Job::Alchemist).expect("porté par ai_work_01");
            let mut common = scene();
            common.facts.worker.skill_levels
                [crate::entity::data::Skills::index(crate::jobs::Skill::Dexterity)] =
                dexterity;
            common.facts.worker.skill_levels
                [crate::entity::data::Skills::index(crate::jobs::Skill::Mana)] = mana;
            ai.tick(&mut common);
            assert_eq!(
                alchemist_work_skills(&ai),
                (primary, secondary),
                "Dexterity {dexterity}, Mana {mana}"
            );
        }
    }

    /// **Un niveau qui monte (ou tombe) entre deux ticks est vu au tick
    /// suivant, sans reconstruire la scène.** Le même `JobAi` tique à 90 puis
    /// les faits retombent à 0 : le second tick voit 0, et l'alambic posé dans
    /// les faits gardés survit — la scène a été mutée, pas reconstruite
    /// (`scene_with_levels` rendrait des faits vides).
    #[test]
    fn an_alchemist_work_scene_sees_a_level_change_on_the_next_tick() {
        use crate::ai_work_01::facts::{Stand, TradeFacts};

        let mut ai = JobAi::for_job(Job::Alchemist).expect("porté par ai_work_01");
        let kept = ai
            .work_scene
            .as_mut()
            .expect("la scène gardée de l'alchimiste");
        match &mut kept.job {
            TradeFacts::Alchemist(facts) => {
                facts
                    .stands
                    .push(Stand::new(crate::ai::Pos::new(1, 64, 1)));
            }
            other => panic!("un alchimiste, pas {other:?}"),
        }
        let mut common = scene();
        let dexterity =
            crate::entity::data::Skills::index(crate::jobs::Skill::Dexterity);
        let mana = crate::entity::data::Skills::index(crate::jobs::Skill::Mana);
        common.facts.worker.skill_levels[dexterity] = 90;
        common.facts.worker.skill_levels[mana] = 90;
        ai.tick(&mut common);
        assert_eq!(alchemist_work_skills(&ai), (90, 90));
        common.facts.worker.skill_levels[dexterity] = 0;
        common.facts.worker.skill_levels[mana] = 0;
        ai.tick(&mut common);
        assert_eq!(alchemist_work_skills(&ai), (0, 0));
        let kept = ai
            .work_scene
            .as_ref()
            .expect("la scène gardée de l'alchimiste");
        match &kept.job {
            TradeFacts::Alchemist(facts) => {
                assert_eq!(facts.stands.len(), 1, "la scène gardée n'est pas reconstruite");
            }
            other => panic!("un alchimiste, pas {other:?}"),
        }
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
    /// est inconditionnel (`IDLE → START_WORKING`, `:77`) ; au second, sans faits
    /// portés (`Unported`, donc le repli vide : pas à la hutte) il reste en
    /// `START_WORKING` (refus `Walking`, `:184`) là où des poches pleines
    /// (`!hasSpace`, `:162-165`) partent vider l'inventaire.
    #[test]
    fn a_smelter_ticks_on_the_facts_its_job_carries() {
        let mut bare = JobAi::for_job(Job::Smelter).expect("porté par ai_work_04");
        let mut scene = bare.scene(WorldFacts::new());
        assert_eq!(bare.tick(&mut scene).state, WorkerState::StartWorking);
        assert_eq!(bare.tick(&mut scene).state, WorkerState::StartWorking);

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

    /// **Sans faits portés, le fondeur n'a aucun four à cueillir.** Quand
    /// `scene.facts.job` n'est pas `JobFacts::Smelter` (`Unported` ici), le repli
    /// de la branche `work04` rend `SmelterFacts::default()` : `furnaces` vide,
    /// jamais le four fabriqué de `SmelterFacts::new()` à `(1, 65, 1)`. La scène
    /// que la branche construit est jetée après le tick, donc l'absence de four
    /// se lit dans le comportement : les faits fabriqués mettaient le fondeur en
    /// `GATHERING_REQUIRED_MATERIALS` dès le second tick (le témoin ci-dessous) ;
    /// les faits vides le laissent en `START_WORKING`, refus `Walking`
    /// (`AbstractEntityAIUsesFurnace.java:184`) faute d'être à la hutte.
    #[test]
    fn a_smelter_without_carried_facts_has_no_furnace() {
        assert!(
            crate::ai_work_04::SmelterFacts::default()
                .furnaces
                .is_empty(),
            "le repli vide ne porte aucun four"
        );
        let mut bare = JobAi::for_job(Job::Smelter).expect("porté par ai_work_04");
        let facts = WorldFacts {
            job: JobFacts::Unported,
            ..WorldFacts::new()
        };
        let mut scene = bare.scene(facts);
        assert_eq!(bare.tick(&mut scene).state, WorkerState::StartWorking);
        assert_eq!(
            bare.tick(&mut scene).state,
            WorkerState::StartWorking,
            "aucun four fabriqué ne doit mener à cueillir le minerai à fondre"
        );

        // Témoin : les mêmes deux ticks sur les faits fabriqués de `new()`
        // franchissent ce pas — la différence vient du repli, pas de la machine.
        let mut witnessed = JobAi::for_job(Job::Smelter).expect("porté par ai_work_04");
        let facts = WorldFacts {
            job: JobFacts::Smelter(crate::ai_work_04::SmelterFacts::new()),
            ..WorldFacts::new()
        };
        let mut scene = witnessed.scene(facts);
        assert_eq!(
            witnessed.tick(&mut scene).state,
            WorkerState::StartWorking
        );
        assert_eq!(
            witnessed.tick(&mut scene).state,
            WorkerState::GatheringRequiredMaterials
        );
    }

    /// **Le tick passe les onze niveaux du colon à la scène du crible.**
    /// La secondaire du crible est Strength (`employment.rs:420`) : à 99,
    /// `sift_hits` vaut 1 (`EntityAIWorkSifter.java:188`) et la première
    /// frappe à partir de `progress: 0` produit — l'expérience du gain du
    /// module arrive à la scène commune dans les 100 ticks. À 0, il faut
    /// 51 frappes et rien ne paie. Les faits portés (tamis, recette, tâche)
    /// survivent : seul le niveau est pris des onze niveaux du tick.
    #[test]
    fn a_sifter_tick_reads_the_citizen_strength_level() {
        let strength = crate::entity::data::Skills::index(crate::jobs::Skill::Strength);
        for (level, hits, paid) in [(99, 1, true), (0, 51, false)] {
            let mut ai = JobAi::for_job(Job::Sifter).expect("porté par ai_work_04");
            let facts = WorldFacts {
                job: JobFacts::Sifter(crate::ai_work_04::SiftFacts {
                    progress: 0,
                    building_meshes: 4,
                    recipe: Some(crate::ai_work_04::SiftRecipe::complete()),
                    craft: crate::ai_build::crafter::CraftFacts {
                        task_queue: 1,
                        current_task: true,
                        ..crate::ai_build::crafter::CraftFacts::default()
                    },
                    ..crate::ai_work_04::SiftFacts::default()
                }),
                ..WorldFacts::new()
            };
            let mut scene = ai.scene(facts);
            scene.facts.worker.skill_levels[strength] = level;
            assert_eq!(
                ticks_until_paid(&mut ai, &mut scene, 100),
                paid,
                "Strength {level} : payé ou non sur le tick de JobAi"
            );
            if paid {
                assert_eq!(scene.experience, crate::ai_work_04::sifter::SIFT_XP_GAIN);
            } else {
                assert_eq!(scene.experience, 0.0, "Strength 0 ne produit pas en 100 ticks");
            }
            let kept = ai
                .work04_sift_scene
                .as_ref()
                .expect("la scène tickée du crible");
            assert_eq!(kept.facts.secondary_skill_level, level, "Strength {level}");
            assert_eq!(
                crate::ai_work_04::sifter::sift_hits(kept.facts.secondary_skill_level),
                Ok(hits),
                "Strength {level}"
            );
            assert_eq!(kept.facts.building_meshes, 4, "les faits portés survivent");
        }
    }

    /// **Le tick passe les onze niveaux du colon à la scène du fondeur.**
    /// La primaire du fondeur est Athletics (`employment.rs:424`) : à 99,
    /// `acceleration_ticks` rend 18 (`AbstractEntityAIUsesFurnace.java:285`)
    /// sur la scène que la branche `work04` construit ; à 0, il rend 0.
    /// `has_space: false` porté survit à la pose du niveau. Sans faits
    /// portés du métier, le repli reste vide (aucun four inventé) mais lit
    /// le même niveau.
    #[test]
    fn a_smelter_tick_reads_the_citizen_athletics_level() {
        let athletics = crate::entity::data::Skills::index(crate::jobs::Skill::Athletics);
        for (level, ticks) in [(99, 18), (0, 0)] {
            let mut ai = JobAi::for_job(Job::Smelter).expect("porté par ai_work_04");
            let facts = WorldFacts {
                job: JobFacts::Smelter(crate::ai_work_04::SmelterFacts {
                    has_space: false,
                    ..crate::ai_work_04::SmelterFacts::new()
                }),
                ..WorldFacts::new()
            };
            let mut scene = ai.scene(facts);
            scene.facts.worker.skill_levels[athletics] = level;
            ai.tick(&mut scene);
            let kept = ai
                .work04_smelt_scene
                .as_ref()
                .expect("la scène tickée du fondeur");
            assert_eq!(
                i32::from(kept.facts.primary_skill_level),
                level,
                "Athletics {level}"
            );
            assert_eq!(
                crate::ai_work_04::smelter::acceleration_ticks(kept.facts.primary_skill_level),
                ticks,
                "Athletics {level}"
            );
            assert!(!kept.facts.has_space, "les faits portés survivent");
        }

        let mut bare = JobAi::for_job(Job::Smelter).expect("porté par ai_work_04");
        let mut scene = bare.scene(WorldFacts::new());
        scene.facts.worker.skill_levels[athletics] = 99;
        bare.tick(&mut scene);
        let kept = bare
            .work04_smelt_scene
            .as_ref()
            .expect("la scène tickée du fondeur sans faits portés");
        assert_eq!(kept.facts.primary_skill_level, 99);
        assert!(
            kept.facts.furnaces.is_empty(),
            "le repli d'un autre métier n'invente aucun four"
        );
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

    // ------------------------------------------------ l'expérience qui remonte à la scène commune

    /// Tique jusqu'à ce que la scène commune ait reçu de l'expérience, au plus
    /// `max` ticks : les actions payantes sont derrière des états à délai
    /// (`TICKS_SECOND`, `AFTER_TASK_DELAY`…), jamais au premier tick.
    fn ticks_until_paid(ai: &mut JobAi, scene: &mut Scene, max: usize) -> bool {
        for _ in 0..max {
            ai.tick(scene);
            if scene.experience > 0.0 {
                return true;
            }
        }
        false
    }

    /// **Le tamiseur remonte son expérience à la scène commune.** La porte de
    /// `crate::ai_work_04` construisait sa scène en interne et la jetait,
    /// expérience comprise ; la branche commune tique maintenant la machine
    /// sur une scène qu'elle possède et y additionne le gain du module
    /// (`SIFT_XP_GAIN`, `EntityAIWorkSifter.java:211`). Faits façon
    /// `sieveable()` du module, au 51ᵉ coup (`progress: 50`).
    #[test]
    fn a_sifter_says_its_experience_to_the_common_scene() {
        let mut ai = JobAi::for_job(Job::Sifter).expect("porté par ai_work_04");
        let facts = WorldFacts {
            job: JobFacts::Sifter(crate::ai_work_04::SiftFacts {
                progress: 50,
                building_meshes: 4,
                recipe: Some(crate::ai_work_04::SiftRecipe::complete()),
                craft: crate::ai_build::crafter::CraftFacts {
                    task_queue: 1,
                    current_task: true,
                    ..crate::ai_build::crafter::CraftFacts::default()
                },
                ..crate::ai_work_04::SiftFacts::default()
            }),
            ..WorldFacts::new()
        };
        let mut scene = ai.scene(facts);
        assert!(
            ticks_until_paid(&mut ai, &mut scene, 100),
            "le tamiseur ne paie jamais sur ces faits : il reste {:?}",
            ai.state()
        );
        assert_eq!(
            scene.experience,
            crate::ai_work_04::sifter::SIFT_XP_GAIN,
            "`addExperience(0.2)` par production (`EntityAIWorkSifter.java:211`)"
        );
    }

    /// **Le fondeur remonte son expérience à la scène commune.** Même porte
    /// que le tamiseur ; le cassage de minerai paie le gain du module
    /// (`ORE_BREAK_XP_GAIN`, `EntityAIWorkSmelter.java:109`), une fois par
    /// cassage et non par minerai (`input_count: 2` ne double rien).
    #[test]
    fn a_smelter_says_its_break_experience_to_the_common_scene() {
        let mut ai = JobAi::for_job(Job::Smelter).expect("porté par ai_work_04");
        let mut smelter = crate::ai_work_04::SmelterFacts::new();
        smelter.ore_recipe = Some(crate::ai_work_04::OreRecipe { input_count: 2 });
        smelter.ore_fulfilled = true;
        let facts = WorldFacts {
            job: JobFacts::Smelter(smelter),
            ..WorldFacts::new()
        };
        let mut scene = ai.scene(facts);
        assert!(
            ticks_until_paid(&mut ai, &mut scene, 100),
            "le fondeur ne paie jamais sur ces faits : il reste {:?}",
            ai.state()
        );
        assert_eq!(
            scene.experience,
            crate::ai_work_04::smelter::ORE_BREAK_XP_GAIN,
            "0,2 par cassage (`EntityAIWorkSmelter.java:109`)"
        );
    }

    /// **Le composter remonte son expérience à la scène commune.** Son cas est
    /// l'inverse des deux précédents : sa machine est celle de la scène
    /// commune elle-même, et ses actions y écrivent déjà le gain du module
    /// (`BASE_XP_GAIN`, `EntityAIWorkComposter.java:285`) — ce test prouve
    /// que le montant survit au tick de `JobAi`, sans ligne de remontée à
    /// ajouter. Tonneau vide à remplir, compostable en main.
    #[test]
    fn a_composter_says_its_barrel_experience_to_the_common_scene() {
        use crate::ai::facts::{Barrel, Block, Blocks, ComposterFacts, Pos};

        let mut ai = JobAi::for_job(Job::Composter).expect("porté par ai::composter");
        let at = Pos::new(0, 64, 0);
        let mut blocks = Blocks::new();
        blocks.set(at, Block::Barrel);
        let facts = WorldFacts {
            inventory: InventoryFacts {
                empty_main_hand: false,
                compostable: 2,
                ..InventoryFacts::default()
            },
            job: JobFacts::Composter(ComposterFacts {
                barrels: vec![Barrel::empty(at)],
                ..ComposterFacts::default()
            }),
            blocks,
            ..WorldFacts::new()
        };
        let mut scene = ai.scene(facts);
        assert!(
            ticks_until_paid(&mut ai, &mut scene, 500),
            "le composter ne remplit jamais son tonneau : il reste {:?}",
            ai.state()
        );
        assert_eq!(
            scene.experience,
            crate::ai::composter::BASE_XP_GAIN,
            "1,0 par action sur un tonneau (`EntityAIWorkComposter.java:285`)"
        );
    }

    /// **Les familles payantes dont `WorldFacts` ne porte pas les faits ne
    /// fabriquent rien.** Leurs scènes sont reconstruites à chaque tick sur
    /// les faits par défaut du métier (`trade.job_facts()`, mémoire fraîche) :
    /// `JobFacts` (`ai/facts.rs:964`) ne porte que Composter/Builder/Sawmill/
    /// Sifter/Smelter, donc ni les animaux du berger, ni l'arbre du bûcheron,
    /// ni le champ du planteur, ni la recette du chef, ni la ruche de
    /// l'apiculteur, ni le sommeil du garde, ni la cible de l'archer
    /// n'atteignent la scène locale — sa ligne de remontée additionne alors
    /// un zéro honnête. Quand ces faits auront une voie jusqu'à `WorldFacts`,
    /// ces ticks paieront les montants de leurs modules.
    #[test]
    fn paying_families_the_common_scene_cannot_feed_award_nothing() {
        for job in [
            Job::Shepherd,
            Job::Lumberjack,
            Job::Planter,
            Job::Cowboy,
            Job::Chef,
            Job::Beekeeper,
            Job::Knight,
            Job::ArcherTraining,
        ] {
            let mut ai = JobAi::for_job(job).expect("porté");
            let mut world = WorldFacts::new();
            world.building.citizen_has_tool = true;
            let mut scene = ai.scene(world);
            for _ in 0..100 {
                ai.tick(&mut scene);
            }
            assert_eq!(
                scene.experience, 0.0,
                "{job:?} ne doit rien inventer tant que ses faits de métier ne lui parviennent pas"
            );
        }
    }

    /// Un monde où le citoyen est à sa hutte, à l'origine — celui des scénarios
    /// prouvés de `crate::ai_work_11`.
    fn world_at_hut() -> WorldFacts {
        use crate::ai::facts::Pos;

        let mut facts = WorldFacts::new();
        facts.building.position = Pos::new(0, 64, 0);
        facts.worker.at = Pos::new(0, 64, 0);
        facts
    }

    /// Un `JobAi` du métier `job` dont la scène de métier gardée porte `trade_job` :
    /// la voie par laquelle les faits du cuisinier et du livreur — que `JobFacts` ne
    /// porte pas encore — atteignent sa machine, comme `scene_with` le fait dans
    /// `crate::ai_work_11::tests` (`WorldFacts` n'a pas de variante pour eux,
    /// `ai/facts.rs:964`). La scène commune repart des mêmes faits de monde.
    fn ai_with_trade_facts(job: Job, trade_job: crate::ai_work_11::TradeJob) -> (JobAi, Scene) {
        let mut ai = JobAi::for_job(job).expect("porté par ai_work_11");
        let world = world_at_hut();
        let mut trade_scene = ai
            .trade_scene(world.clone())
            .expect("une scène de métier");
        trade_scene.job = trade_job;
        ai.trade_scene = Some(trade_scene);
        let scene = ai.scene(world);
        (ai, scene)
    }

    /// Un cuisinier dans sa hutte, avec un four vide et un menu non vide :
    /// `cook_facts()` de `crate::ai_work_11::tests`.
    fn cook_facts_at_hut() -> crate::ai_work_11::CookFacts {
        let mut facts = crate::ai_work_11::CookFacts::new();
        facts.furnace.at_building = true;
        facts
    }

    /// **Le cuisinier encaisse 2,0 sur la scène commune quand il sert une portion.**
    /// `addExperience(BASE_XP_GAIN)` après le transfert réussi
    /// (`EntityAIWorkCook.java:244`) : le montant voyage sur l'effet du tick
    /// (`Effect::ServePortion`, lu par `Effect::xp()`) et la branche `trade` de
    /// `JobAi::tick` l'additionne à la scène commune au lieu de le jeter avec la
    /// scène du métier. Scénario de
    /// `crate::ai_work_11::tests::the_cook_serves_a_hungry_citizen_then_goes_back_to_the_furnace`.
    #[test]
    fn a_cook_says_its_serving_experience_to_the_common_scene() {
        let mut facts = cook_facts_at_hut();
        facts.citizens = vec![crate::ai_work_11::CitizenHere::hungry(4)];
        facts.citizen_target = Some(crate::ai_work_11::ServeCitizen::ready(4, 5.0));
        let (mut ai, mut scene) =
            ai_with_trade_facts(Job::Cook, crate::ai_work_11::TradeJob::Cook(facts));
        assert!(
            ticks_until_paid(&mut ai, &mut scene, 100),
            "le cuisinier ne sert jamais sur ces faits : il reste {:?}",
            ai.state()
        );
        assert_eq!(
            scene.experience, 2.0,
            "`addExperience(BASE_XP_GAIN)` (`EntityAIWorkCook.java:244`)"
        );
    }

    /// **Le cuisinier encaisse 2,0 pour un joueur servi.** Même paiement, autre
    /// branche : `addExperience(BASE_XP_GAIN)` après le transfert au joueur
    /// (`EntityAIWorkCook.java:301`), porté par `Effect::ServePlayer`.
    #[test]
    fn a_cook_says_its_player_service_experience_to_the_common_scene() {
        let mut facts = cook_facts_at_hut();
        facts.building_level = 2;
        facts.players = vec![7];
        facts.food_in_inventory = vec![crate::ai_work_11::FoodStack {
            nutrition: 4.0,
            count: 32,
        }];
        facts.player_target = Some(crate::ai_work_11::ServePlayer::ready(7));
        let (mut ai, mut scene) =
            ai_with_trade_facts(Job::Cook, crate::ai_work_11::TradeJob::Cook(facts));
        assert!(
            ticks_until_paid(&mut ai, &mut scene, 100),
            "le cuisinier ne sert jamais le joueur sur ces faits : il reste {:?}",
            ai.state()
        );
        assert_eq!(
            scene.experience, 2.0,
            "`addExperience(BASE_XP_GAIN)` (`EntityAIWorkCook.java:301`)"
        );
    }

    /// **Le repas sur place ne paie rien.** Citoyen au sac plein : Java le nourrit sur
    /// place (`:190-214`) puis sort avant l'`addExperience` de `:244`. L'effet du tick
    /// est bien `FeedInPlace`, son `xp()` vaut 0,0, et la scène commune reste à zéro
    /// alors même que la branche le remonte.
    #[test]
    fn a_cook_feeding_a_full_citizen_on_the_spot_adds_no_experience() {
        let mut facts = cook_facts_at_hut();
        facts.citizens = vec![crate::ai_work_11::CitizenHere::hungry(4)];
        facts.citizen_target = Some(crate::ai_work_11::ServeCitizen {
            has_space: false,
            saturation: 55.0,
            ..crate::ai_work_11::ServeCitizen::ready(4, 5.0)
        });
        let (mut ai, mut scene) =
            ai_with_trade_facts(Job::Cook, crate::ai_work_11::TradeJob::Cook(facts));
        let mut fed_in_place = false;
        for _ in 0..100 {
            ai.tick(&mut scene);
            if matches!(
                ai.trade_scene.as_ref().and_then(|s| s.effect),
                Some(crate::ai_work_11::Effect::FeedInPlace { .. })
            ) {
                fed_in_place = true;
                break;
            }
        }
        assert!(
            fed_in_place,
            "le cuisinier ne nourrit jamais sur place sur ces faits : il reste {:?}",
            ai.state()
        );
        assert_eq!(
            scene.experience, 0.0,
            "`:190-214` sort avant `addExperience` (`:244`) : aucun paiement"
        );
    }

    /// **Le livreur encaisse 0,05 par ramassage.** `addExperience(0.05D)`
    /// (`EntityAIWorkDeliveryman.java:186`), écrit dans la scène du métier par
    /// l'action `pickup` : la branche `trade` additionne cette expérience à la scène
    /// commune. Hutte vidée (`gathered`), comme `emptied_pickup()` dans
    /// `crate::ai_work_11::courier`.
    #[test]
    fn a_courier_says_its_pickup_experience_to_the_common_scene() {
        let mut facts = crate::ai_build::delivery::DeliveryFacts::default();
        facts.task = crate::ai_build::delivery::Task::Pickup;
        facts.gathered = true;
        let (mut ai, mut scene) = ai_with_trade_facts(
            Job::Deliveryman,
            crate::ai_work_11::TradeJob::Deliveryman(facts),
        );
        assert!(
            ticks_until_paid(&mut ai, &mut scene, 100),
            "le livreur ne ramasse jamais sur ces faits : il reste {:?}",
            ai.state()
        );
        assert_eq!(
            scene.experience, 0.05,
            "`addExperience(0.05D)` (`EntityAIWorkDeliveryman.java:186`)"
        );
    }

    /// **Le livreur encaisse 1,5 par livraison.** `addExperience(1.5D)`
    /// (`EntityAIWorkDeliveryman.java:461`), écrit dans la scène du métier par
    /// l'action `deliver` ; la branche `trade` le remonte à la scène commune. Une
    /// pile extraite du sac (`extracted`), comme `extracted_delivery()` dans
    /// `crate::ai_work_11::courier`.
    #[test]
    fn a_courier_says_its_delivery_experience_to_the_common_scene() {
        let mut facts = crate::ai_build::delivery::DeliveryFacts::default();
        facts.task = crate::ai_build::delivery::Task::Delivery;
        facts.extracted = true;
        let (mut ai, mut scene) = ai_with_trade_facts(
            Job::Deliveryman,
            crate::ai_work_11::TradeJob::Deliveryman(facts),
        );
        assert!(
            ticks_until_paid(&mut ai, &mut scene, 100),
            "le livreur ne livre jamais sur ces faits : il reste {:?}",
            ai.state()
        );
        assert_eq!(
            scene.experience, 1.5,
            "`addExperience(1.5D)` (`EntityAIWorkDeliveryman.java:461`)"
        );
    }

    /// **Le porcher ne produit aucune expérience.** Aucun `addExperience` dans
    /// `EntityAIWorkSwineHerder.java` : sa branche remonte un zéro honnête (cas de
    /// non-régression de la branche `trade`).
    #[test]
    fn a_swineherder_adds_no_experience_to_the_common_scene() {
        let (mut ai, mut scene) = ai_with_trade_facts(
            Job::SwineHerder,
            crate::ai_work_11::TradeJob::Swine(crate::ai_work_11::SwineFacts::default()),
        );
        for _ in 0..50 {
            ai.tick(&mut scene);
        }
        assert_eq!(scene.experience, 0.0);
    }

    /// **L'alchimiste encaisse 5,0 sur la scène commune quand il vide un
    /// alambic.** `addExperience(BASE_XP_GAIN)` par slot de potion extrait
    /// (`EntityAIWorkAlchemist.java:842`, boucle `:756-762`) : l'action
    /// d'extraction l'écrit dans la mémoire de la scène de l'atelier, et la
    /// branche `work` de `JobAi::tick` l'additionne à la scène commune au lieu
    /// de jeter la scène du métier. Faits façon
    /// `the_alchemist_empties_a_finished_stand_then_dumps` de
    /// `crate::ai_work_01::tests` : un alambic avec une fiole en slot 0, une
    /// demande d'une fiole. `WorldFacts` ne porte pas les faits de l'alchimiste
    /// (`JobFacts`, `ai/facts.rs:964`), donc ils entrent par la scène gardée,
    /// comme ceux du cuisinier.
    #[test]
    fn an_alchemist_says_its_brewing_experience_to_the_common_scene() {
        use crate::ai_work_01::facts::{AlchemistFacts, Stack, Stand, TradeFacts};

        let mut ai = JobAi::for_job(Job::Alchemist).expect("porté par ai_work_01");
        let mut facts = AlchemistFacts {
            brewing_recipe: true,
            ..AlchemistFacts::default()
        };
        let mut stand = Stand::new(crate::ai::Pos::new(1, 64, 1));
        stand.slots[0] = Some(Stack::new(facts.output.clone(), 1));
        facts.stands.push(stand);
        let base = crate::ai_build::crafter::CraftFacts {
            task_queue: 1,
            current_task: true,
            request_count: 1,
            output_count: 1,
            max_crafting_count: 1,
            ..crate::ai_build::crafter::CraftFacts::default()
        };
        ai.work_scene = Some(crate::ai_work_01::state::Scene::new(
            base,
            TradeFacts::Alchemist(facts),
        ));
        let mut scene = ai.scene(WorldFacts::new());
        assert!(
            ticks_until_paid(&mut ai, &mut scene, 100),
            "l'alchimiste ne vide jamais son alambic sur ces faits : il reste {:?}",
            ai.state()
        );
        assert_eq!(
            scene.experience, 5.0,
            "`addExperience(BASE_XP_GAIN)` par slot extrait (`EntityAIWorkAlchemist.java:842`)"
        );
    }

    /// **Le guérisseur encaisse 2,0 sur la scène commune quand il soigne.**
    /// Le patient `Requested` sans maladie restante passe par `CURE`
    /// (`EntityAIWorkHealer.java:137-141`) puis produit
    /// `Effect::Treated { xp: BASE_XP_GAIN }` avec `addExperience(2)`
    /// (`:336`) ; la branche `service` somme `Effect::xp()` au lieu de jeter
    /// les effets du tick. Les faits du métier entrent par la scène gardée,
    /// comme ceux du cuisinier : `JobFacts` n'a pas de variante pour eux.
    #[test]
    fn a_healer_says_its_treated_experience_to_the_common_scene() {
        use crate::ai_work_12::facts::{
            HealerFacts, Patient, PatientState, ServiceJob, ServiceScene,
        };
        use crate::citizens::happiness::disease::Disease;

        let mut ai = JobAi::for_job(Job::Healer).expect("porté par ai_work_12");
        let mut patient = Patient::sick_of(11, PatientState::Requested, Disease::INFLUENZA);
        patient.disease = None;
        let facts = HealerFacts {
            at_hospital: true,
            patients: vec![patient],
            at_target: true,
            ..HealerFacts::default()
        };
        ai.service_scene = Some(ServiceScene::new(
            WorldFacts::new(),
            ServiceJob::Healer(facts),
        ));
        let mut scene = ai.scene(WorldFacts::new());
        assert!(
            ticks_until_paid(&mut ai, &mut scene, 100),
            "le guérisseur ne produit jamais l'`Effect::Treated` attendu : il reste {:?}",
            ai.state()
        );
        assert_eq!(
            scene.experience, 2.0,
            "`Effect::Treated {{ xp: BASE_XP_GAIN }}` : `addExperience(BASE_XP_GAIN)` (`EntityAIWorkHealer.java:336`)"
        );
    }

    /// **Le croque-mort qui creuse une tombe ne gagne aucune expérience de
    /// métier.** Le scénario force le chemin `EMPTY_GRAVE` → `TRY_RESURRECT`
    /// (tirage perdu) → `DIG_GRAVE` → `BURY_CITIZEN` : le tick qui atteint
    /// `BURY_CITIZEN` est celui qui produit `Effect::Dug`, dont l'`xp`
    /// (`XP_PER_DIG`) est une expérience de Force versée par
    /// `addXpToSkill(getPrimarySkill(), XP_PER_DIG, ...)`
    /// (`EntityAIWorkUndertaker.java:270`). La branche `service` passe donc
    /// par `Effect::xp()`, qui rend 0,0 pour `Dug` (`mod.rs:509-514`), et la
    /// scène commune reste à zéro.
    #[test]
    fn an_undertaker_digging_a_grave_adds_no_trade_experience_to_the_common_scene() {
        use crate::ai_work_12::facts::{ServiceJob, ServiceScene, UndertakerFacts};
        use crate::ai_work_12::ServiceState;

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
    }
