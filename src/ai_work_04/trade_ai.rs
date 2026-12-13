//! One door for the three trades of this module: the carpenter, the sifter and the
//! smelter.
//!
//! Java reference: `core/entity/ai/workers/crafting/EntityAIWorkSawmill.java` (45
//! lines), `EntityAIWorkSifter.java` (223), `EntityAIWorkSmelter.java` (239), all three
//! reached through the two parents `AbstractEntityAICrafting.java` (785) and
//! `AbstractEntityAIUsesFurnace.java` (507).
//!
//! ## Why a door at all
//!
//! The three machines carry three different fact types —
//! [`sawmill::machine`] is a `Machine<CraftState, CraftFacts>`, [`sifter::ai`] a
//! `Machine<SiftState, Scene<SiftFacts>>` and [`smelter::ai`] a
//! `Machine<SmeltState, Scene<SmelterFacts>>` — so nothing could hold them in one
//! field. This struct holds one `Option` per machine and fills exactly one in
//! [`TradeAi::new`], keyed by [`Trade`]. The `match` is the whole of the dispatch:
//! no `Box<dyn …>`, no common trait, so each machine keeps the concrete types its
//! transitions were written against.
//!
//! ## What a tick reads, and what it still cannot carry
//!
//! [`TradeAi::tick`] takes the [`JobFacts`] of the scene: the variant of its own
//! trade (`Sawmill`, `Sifter`, `Smelter`) is the scene it ticks on —
//! [`Scene::new`] with those facts for the sifter and the smelter, and the facts
//! themselves for the carpenter, whose machine takes them without a [`Scene`]
//! wrapper — and answers the state of the base table that [`SiftState::base`] /
//! [`SmeltState::base`] name. A missing or mismatched variant (`Unported`, another
//! trade's facts) falls back to the defaults the door ticked on before the wiring:
//! [`SiftFacts::default`] / [`SmelterFacts::new`] / [`CraftFacts::default`]. The
//! scene (and with it the machine's `Memory`) is built fresh on every tick, so a
//! caller that owns the scene keeps that memory itself — `MANQUANT.md` §1 carries
//! what that costs. `crate::ai::worker::JobAi::for_job` builds this door for the
//! three jobs and ticks it on `WorldFacts::job`.

use crate::ai::facts::JobFacts;
use crate::ai::{Fired, Machine, WorkerState};
use crate::ai_build::crafter::{CraftFacts, CraftState, completion_experience};

use super::facts::{Scene, SiftFacts, SmelterFacts};
use super::sawmill;
use super::sifter;
use super::smelter;
use super::states::{SiftState, SmeltState};
use super::Trade;

/// One tick of a trade, with the scene that tick built instead of discarding it.
///
/// [`TradeAi::tick`] throws the scene away and answers only the base state; a
/// caller that must credit what the tick produced (experience, for the sawmill)
/// calls [`TradeAi::tick_with`] and reads the scene back here. The scene is still
/// local to the tick: it is rendered to the caller, never retained between ticks.
///
/// The sawmill is why this enum carries a scene at all: its machine reads
/// [`CraftFacts`], which has no experience field, and the crafter table's
/// `Execution::Finalized` arm moves to `INVENTORY_FULL` without paying. Java pays
/// on that same tick — `finalizeCraftingTask`
/// (`AbstractEntityAICrafting.java:636-646`, experience at `:643`,
/// `requestCount / 2.0`) — so [`TradeAi::tick_with`] applies
/// [`completion_experience`] when the fired transition is that finalizing one
/// (`CRAFT` → `INVENTORY_FULL`) and writes the amount into the scene's
/// `experience`, where [`TradeTick::experience`] reads it. The sifter and the
/// smelter already write their experience into their scenes; this enum renders
/// all three through the one method.
#[derive(Clone, Debug)]
pub enum TradeTick {
    /// The carpenter: the crafter facts after the tick, in a scene.
    Sawmill {
        /// The scene of this tick — its `experience` carries the finalizing
        /// tick's `finalizeCraftingTask` amount (`:643`).
        scene: Scene<CraftFacts>,
        /// The transition that fired, if any.
        fired: Option<Fired<CraftState>>,
    },
    /// The sifter: the scene of this tick.
    Sifter {
        /// The scene after the tick — it carries `SIFT_XP_GAIN` (`:211`).
        scene: Scene<SiftFacts>,
        /// The transition that fired, if any.
        fired: Option<Fired<SiftState>>,
    },
    /// The smelter: the scene of this tick.
    Smelter {
        /// The scene after the tick — it carries the furnace experience.
        scene: Scene<SmelterFacts>,
        /// The transition that fired, if any.
        fired: Option<Fired<SmeltState>>,
    },
}

impl TradeTick {
    /// The experience this tick awarded, to be summed into the common scene of
    /// the citizen exercising the trade.
    pub fn experience(&self) -> f64 {
        match self {
            TradeTick::Sawmill { scene, .. } => scene.experience,
            TradeTick::Sifter { scene, .. } => scene.experience,
            TradeTick::Smelter { scene, .. } => scene.experience,
        }
    }
}

/// The AI of one of the three trades: its trade and its machine, nothing else.
///
/// The three slots are the three distinct machine types; exactly one is `Some`,
/// chosen by [`TradeAi::new`] from [`Trade`]. The others stay `None` for the life of
/// the value.
pub struct TradeAi {
    trade: Trade,
    sawmill: Option<Machine<CraftState, CraftFacts>>,
    sifter: Option<Machine<SiftState, Scene<SiftFacts>>>,
    smelter: Option<Machine<SmeltState, Scene<SmelterFacts>>>,
}

impl TradeAi {
    /// The machine of `trade`, in the slot that machine's type owns.
    ///
    /// `Sawmill` → [`sawmill::machine`] (`AbstractEntityAICrafting`'s table),
    /// `Sifter` → [`sifter::ai`], `Smelter` → [`smelter::ai`]. The three are called,
    /// never re-registered: their tables are the ones their modules already prove.
    pub fn new(trade: Trade) -> TradeAi {
        let mut ai = TradeAi {
            trade,
            sawmill: None,
            sifter: None,
            smelter: None,
        };
        match trade {
            Trade::Sawmill => ai.sawmill = Some(sawmill::machine()),
            Trade::Sifter => ai.sifter = Some(sifter::ai()),
            Trade::Smelter => ai.smelter = Some(smelter::ai()),
        }
        ai
    }

    /// The trade this AI runs.
    pub fn trade(&self) -> Trade {
        self.trade
    }

    /// The carpenter's machine, when this is a carpenter's AI.
    ///
    /// `&mut` rather than `&`: the machine is only useful through
    /// [`Machine::tick`], which takes the facts of the table.
    pub fn sawmill(&mut self) -> Option<&mut Machine<CraftState, CraftFacts>> {
        self.sawmill.as_mut()
    }

    /// The sifter's machine, when this is a sifter's AI.
    pub fn sifter(&mut self) -> Option<&mut Machine<SiftState, Scene<SiftFacts>>> {
        self.sifter.as_mut()
    }

    /// The smelter's machine, when this is a smelter's AI.
    pub fn smelter(&mut self) -> Option<&mut Machine<SmeltState, Scene<SmelterFacts>>> {
        self.smelter.as_mut()
    }

    /// The base state the machine now stands in, when the base table names it — the
    /// answer [`TradeAi::tick`] gives after one tick, before any tick has run.
    ///
    /// `None` for a machine of a trade [`TradeAi::new`] did not build, and for the
    /// trade states with no base counterpart (`sawmill_state` / `sifter_state` /
    /// `smelt_state` below).
    pub fn state(&self) -> Option<WorkerState> {
        match self.trade {
            Trade::Sawmill => self
                .sawmill
                .as_ref()
                .and_then(|machine| sawmill_state(machine.state())),
            Trade::Sifter => self
                .sifter
                .as_ref()
                .and_then(|machine| sifter_state(machine.state())),
            Trade::Smelter => self
                .smelter
                .as_ref()
                .and_then(|machine| smelt_state(machine.state())),
        }
    }

    /// Back to the machine's entry state (`AbstractAISkeleton.resetAI`).
    pub fn reset(&mut self) {
        if let Some(machine) = self.sawmill.as_mut() {
            machine.reset();
        }
        if let Some(machine) = self.sifter.as_mut() {
            machine.reset();
        }
        if let Some(machine) = self.smelter.as_mut() {
            machine.reset();
        }
    }

    /// One AI tick of the trade on `facts`, answered as a base state a
    /// [`crate::ai::JobAi`] can name.
    ///
    /// Delegates to [`TradeAi::tick_with`] and discards the returned scene:
    /// only the base state survives, exactly as before `tick_with` existed. A
    /// caller that must credit what the tick produced — the sawmill's
    /// experience — calls `tick_with` instead.
    ///
    /// `None` means the machine now stands in a state the base table cannot name — the
    /// sifter's `SIFT` (`AIWorkerState.java:546`), the smelter's `BREAK_ORES`
    /// (`:335`) and its four furnace states — so the caller keeps the last base state
    /// it had. `Some` is that base state, from the conversion functions below.
    pub fn tick(&mut self, facts: &JobFacts) -> Option<WorkerState> {
        self.tick_with(facts)?;
        self.state()
    }

    /// One AI tick of the trade on `facts`, with the scene of the tick rendered
    /// back in a [`TradeTick`] instead of discarded.
    ///
    /// Only the variant of this trade is read: `JobFacts::Sawmill` for the carpenter,
    /// `::Sifter` for the sifter, `::Smelter` for the smelter. The scene is built for
    /// this tick — `Scene::new` on those facts for all three trades; the carpenter's
    /// machine takes the scene's facts. `Unported` (or another trade's variant)
    /// answers the defaults the door ticked on before the wiring —
    /// `CraftFacts::default()`, `SiftFacts::default()`, `SmelterFacts::new()` — so a
    /// base `WorldFacts` keeps the pre-wiring behaviour instead of inventing
    /// observations. No observation is invented either way: every field of the
    /// variant is one the caller observed.
    ///
    /// The carpenter's scene is where the experience lands: `CraftFacts` has no
    /// experience field and the crafter table does not pay on finalizing, so
    /// this door applies Java's `finalizeCraftingTask` rule
    /// (`AbstractEntityAICrafting.java:636-646`) itself — when the tick fires
    /// `CRAFT` → `INVENTORY_FULL`, the unique `finalizeCraftingTask` path,
    /// [`completion_experience`] of the pre-tick `(request_count,
    /// inventory_needs_dump, has_request)` is written into the scene's
    /// `experience`. The sifter's and smelter's machines already write theirs
    /// there. [`TradeTick::experience`] reads all three the same way.
    ///
    /// `None` now means only that the trade's machine is absent — the slot
    /// [`TradeAi::new`] did not fill — which `new` makes impossible for the
    /// trade asked. The base state stays readable through [`TradeAi::state`]
    /// after the call, with the same `None` meaning as [`TradeAi::tick`]'s.
    pub fn tick_with(&mut self, facts: &JobFacts) -> Option<TradeTick> {
        match self.trade {
            Trade::Sawmill => {
                let machine = self.sawmill.as_mut()?;
                let craft = match facts {
                    JobFacts::Sawmill(craft) => craft.clone(),
                    _ => CraftFacts::default(),
                };
                // Read before the tick: `finalizeCraftingTask` tests these
                // after `resetValues()` zeroes the job counters (`:639`,
                // `:641`), and `completion_experience` says only these two —
                // the dump flag and the open request — can still refuse.
                let request_count = craft.request_count;
                let inventory_needs_dump = craft.inventory_needs_dump;
                let has_request = craft.has_request;
                let mut scene = Scene::new(craft);
                let fired = machine.tick(&mut scene.facts);
                let finalized = matches!(
                    fired,
                    Some(Fired {
                        from: CraftState::Craft,
                        to: CraftState::InventoryFull,
                        reset: false,
                        ..
                    })
                );
                if finalized {
                    if let Some(xp) = completion_experience(
                        request_count,
                        inventory_needs_dump,
                        has_request,
                    ) {
                        scene.experience += xp; // `:643`
                    }
                }
                Some(TradeTick::Sawmill { scene, fired })
            }
            Trade::Sifter => {
                let machine = self.sifter.as_mut()?;
                let sift = match facts {
                    JobFacts::Sifter(sift) => sift.clone(),
                    _ => SiftFacts::default(),
                };
                let mut scene = Scene::new(sift);
                let fired = machine.tick(&mut scene);
                Some(TradeTick::Sifter { scene, fired })
            }
            Trade::Smelter => {
                let machine = self.smelter.as_mut()?;
                let smelt = match facts {
                    JobFacts::Smelter(smelt) => smelt.clone(),
                    _ => SmelterFacts::new(),
                };
                let mut scene = Scene::new(smelt);
                let fired = machine.tick(&mut scene);
                Some(TradeTick::Smelter { scene, fired })
            }
        }
    }
}

/// `CraftState` → the state of `AIWorkerState` the base table names.
///
/// `AbstractEntityAICrafting`'s seven states are `CraftState`'s; four of them are
/// `AIWorkerState` constants too — `IDLE` (`AIWorkerState.java:15`), `START_WORKING`
/// (`:31`), `INVENTORY_FULL` (`:23`) and `GATHERING_REQUIRED_MATERIALS` (`:310`) — and
/// the three craft steps are not (`GET_RECIPE` `:518`, `QUERY_ITEMS` `:523`, `CRAFT`
/// `:528` have no `WorkerState` variant), exactly the split
/// `crate::ai_work_03::state` records for the same enum.
fn sawmill_state(state: CraftState) -> Option<WorkerState> {
    match state {
        CraftState::Idle => Some(WorkerState::Idle), // `AIWorkerState.java:15`
        CraftState::StartWorking => Some(WorkerState::StartWorking), // `:31`
        CraftState::InventoryFull => Some(WorkerState::InventoryFull), // `:23`
        CraftState::GatheringRequiredMaterials => {
            Some(WorkerState::GatheringRequiredMaterials) // `:310`
        }
        // `GET_RECIPE` (`:518`), `QUERY_ITEMS` (`:523`), `CRAFT` (`:528`): trade
        // states, no base counterpart.
        CraftState::QueryItems | CraftState::GetRecipe | CraftState::Craft => None,
    }
}

/// `SiftState` → the state of `AIWorkerState` the base table names.
///
/// The join is already written and tested in [`SiftState::base`]; this function only
/// puts it on the door. `IDLE` (`AIWorkerState.java:15`), `START_WORKING` (`:31`) and
/// `INVENTORY_FULL` (`:23`) have a counterpart, `SIFT` (`:546`) does not.
fn sifter_state(state: SiftState) -> Option<WorkerState> {
    state.base()
}

/// `SmeltState` → the state of `AIWorkerState` the base table names.
///
/// The join is [`SmeltState::base`]: `IDLE` (`AIWorkerState.java:15`),
/// `START_WORKING` (`:31`), `INVENTORY_FULL` (`:23`) and
/// `GATHERING_REQUIRED_MATERIALS` (`:310`) have a counterpart; `FILL_UP_FURNACES`
/// (`:305`), `RETRIEVING_END_PRODUCT_FROM_FURNACE` (`:315`),
/// `RETRIEVING_USED_FUEL_FROM_FURNACE` (`:325`) and `BREAK_ORES` (`:335`) do not.
fn smelt_state(state: SmeltState) -> Option<WorkerState> {
    state.base()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_work_04::facts::SiftRecipe;

    #[test]
    fn a_sawmill_fills_the_crafter_slot_and_one_tick_leaves_idle() {
        let mut ai = TradeAi::new(Trade::Sawmill);
        assert_eq!(ai.trade(), Trade::Sawmill);
        assert!(ai.sifter().is_none());
        assert!(ai.smelter().is_none());
        let machine = ai.sawmill().expect("a carpenter holds the crafter table");
        assert_eq!(machine.state(), CraftState::Idle);
        // `AbstractEntityAICrafting.java:164`: one queued task is enough for
        // `hasWorkToDo` to answer `START_WORKING`.
        let mut facts = CraftFacts {
            task_queue: 1,
            current_task: true,
            ..CraftFacts::default()
        };
        machine.tick(&mut facts);
        assert_eq!(machine.state(), CraftState::StartWorking);
    }

    #[test]
    fn a_sifter_fills_the_sifter_slot_and_one_tick_leaves_idle() {
        let mut ai = TradeAi::new(Trade::Sifter);
        assert!(ai.sawmill().is_none());
        assert!(ai.smelter().is_none());
        let machine = ai.sifter().expect("a sifter holds the sifter table");
        assert_eq!(machine.state(), SiftState::Idle);
        let mut scene = Scene::new(SiftFacts {
            building_meshes: 4,
            recipe: Some(SiftRecipe::complete()),
            craft: CraftFacts {
                task_queue: 1,
                current_task: true,
                ..CraftFacts::default()
            },
            ..SiftFacts::default()
        });
        machine.tick(&mut scene);
        assert_eq!(machine.state(), SiftState::StartWorking); // `:164`
        // `:166` then the sifter's `decide` (`EntityAIWorkSifter.java:91-94`).
        machine.tick(&mut scene);
        assert_eq!(machine.state(), SiftState::Sift);
        // `SIFT` is not a base state (`AIWorkerState.java:546`): the door says `None`.
        assert_eq!(sifter_state(machine.state()), None);
    }

    #[test]
    fn a_smelter_fills_the_smelter_slot_and_its_tick_names_start_working() {
        let mut ai = TradeAi::new(Trade::Smelter);
        assert!(ai.sawmill().is_none());
        assert!(ai.sifter().is_none());
        // `AbstractEntityAIUsesFurnace.java:77`: `IDLE` goes to `START_WORKING`
        // unconditionally, so one tick with the default observations is enough.
        assert_eq!(
            ai.tick(&JobFacts::Unported),
            Some(WorkerState::StartWorking)
        );
    }

    #[test]
    fn the_three_trades_of_trade_all_are_covered_one_slot_each() {
        for trade in Trade::ALL {
            let mut ai = TradeAi::new(trade);
            assert_eq!(ai.trade(), trade);
            let filled = [
                ai.sawmill().is_some(),
                ai.sifter().is_some(),
                ai.smelter().is_some(),
            ];
            assert_eq!(
                filled.iter().filter(|filled| **filled).count(),
                1,
                "{trade:?} fills exactly one machine"
            );
            assert_eq!(ai.trade().job(), trade.job());
        }
    }

    #[test]
    fn a_carpenter_does_not_fill_the_smelters_slot() {
        let mut ai = TradeAi::new(Trade::Sawmill);
        assert!(ai.sawmill().is_some());
        assert!(ai.smelter().is_none());
        assert!(ai.sifter().is_none());
    }

    #[test]
    fn a_tick_on_the_default_scene_names_the_base_state_the_machine_now_stands_in() {
        // `Unported` is the pre-wiring scene: the defaults. The carpenter's queue is
        // empty, so `IDLE`'s `idle` target runs (`:165`) and the state does not move.
        assert_eq!(
            TradeAi::new(Trade::Sawmill).tick(&JobFacts::Unported),
            Some(WorkerState::Idle)
        );
        // The sifter's `hasWorkToDo` also carries the daily quota
        // (`EntityAIWorkSifter.java:97-100`), and the default quota is unspent, so one
        // tick walks to `START_WORKING` — a state the base table names.
        let mut sifter = TradeAi::new(Trade::Sifter);
        assert_eq!(
            sifter.tick(&JobFacts::Unported),
            Some(WorkerState::StartWorking)
        );
        // The next tick runs `decide` on `SIFT` (`:91-94`): a trade state with no base
        // counterpart (`AIWorkerState.java:546`), so the door answers `None`.
        assert_eq!(sifter.tick(&JobFacts::Unported), None);
    }

    /// **Non-default facts change the tick, trade by trade.** Each pair below ticks a
    /// fresh door once (twice for the smelter, whose `IDLE` goes to `START_WORKING`
    /// unconditionally, `:77`) on the defaults and on one observed fact, and the two
    /// answers differ — the door reads its variant instead of the defaults.
    #[test]
    fn non_default_facts_move_each_trade_differently_than_the_defaults() {
        // Sawmill: one queued task is work (`AbstractEntityAICrafting.java:164`).
        let mut default = TradeAi::new(Trade::Sawmill);
        assert_eq!(default.tick(&JobFacts::Unported), Some(WorkerState::Idle));
        let mut queued = TradeAi::new(Trade::Sawmill);
        let queued_facts = CraftFacts {
            task_queue: 1,
            current_task: true,
            ..CraftFacts::default()
        };
        assert_eq!(
            queued.tick(&JobFacts::Sawmill(queued_facts)),
            Some(WorkerState::StartWorking)
        );

        // Sifter: a spent quota is no work (`EntityAIWorkSifter.java:97-100`), where
        // the default (unspent) quota walks to `START_WORKING`.
        let mut default = TradeAi::new(Trade::Sifter);
        assert_eq!(
            default.tick(&JobFacts::Unported),
            Some(WorkerState::StartWorking)
        );
        let mut spent = TradeAi::new(Trade::Sifter);
        let spent_facts = SiftFacts {
            daily_quantity: 64,
            ..SiftFacts::default()
        };
        assert_eq!(
            spent.tick(&JobFacts::Sifter(spent_facts)),
            Some(WorkerState::Idle)
        );

        // Smelter: pockets full (`!hasSpace`, `EntityAIWorkSmelter.java:162-165`)
        // dumps from `START_WORKING` where the default gathers smeltable (`:249-253`).
        let mut default = TradeAi::new(Trade::Smelter);
        default.tick(&JobFacts::Unported);
        assert_eq!(
            default.tick(&JobFacts::Unported),
            Some(WorkerState::GatheringRequiredMaterials)
        );
        let mut full = TradeAi::new(Trade::Smelter);
        full.tick(&JobFacts::Unported);
        let full_facts = SmelterFacts {
            has_space: false,
            ..SmelterFacts::new()
        };
        assert_eq!(
            full.tick(&JobFacts::Smelter(full_facts)),
            Some(WorkerState::InventoryFull)
        );
    }

    #[test]
    fn state_names_the_entry_state_and_reset_returns_to_it() {
        for trade in Trade::ALL {
            let mut ai = TradeAi::new(trade);
            assert_eq!(ai.state(), Some(WorkerState::Idle), "{trade:?} entry");
            ai.tick(&JobFacts::Unported);
            ai.reset();
            assert_eq!(ai.state(), Some(WorkerState::Idle), "{trade:?} after reset");
        }
    }

    #[test]
    fn every_state_of_the_three_tables_has_a_named_base_or_none() {
        // The four shared crafter states are named, the three craft steps are not.
        for state in CraftState::ALL {
            let named = matches!(
                state,
                CraftState::Idle
                    | CraftState::StartWorking
                    | CraftState::InventoryFull
                    | CraftState::GatheringRequiredMaterials
            );
            assert_eq!(sawmill_state(state).is_some(), named, "{state:?}");
        }
        // The two join functions agree with the maps `states.rs` already tests.
        for state in SiftState::ALL {
            assert_eq!(sifter_state(state), state.base());
        }
        for state in SmeltState::ALL {
            assert_eq!(smelt_state(state), state.base());
        }
    }

    /// A carpenter one hit from finishing a request of eight: skill 0 needs
    /// 30 hits (`AbstractEntityAICrafting.java:734-738`, as in the crafter
    /// table's own finalize test), one planned run, and the dump pending —
    /// exactly the shape `finalizeCraftingTask` pays on (`:636-646`).
    fn finishing_craft_facts() -> CraftFacts {
        CraftFacts {
            task_queue: 1,
            current_task: true,
            has_recipe: true,
            has_request: true,
            progress: 30,
            max_crafting_count: 1,
            craft_counter: 0,
            dumped: true,
            inventory_needs_dump: true,
            request_count: 8,
            inputs: vec![crate::ai_build::crafter::Input::item(1, 0, 8)],
            ..CraftFacts::default()
        }
    }

    /// **The finalizing sawmill tick returns its experience in the scene.**
    /// `IDLE` → `START_WORKING` → `QUERY_ITEMS` → `CRAFT` pay nothing; the
    /// `CRAFT` → `INVENTORY_FULL` tick is `finalizeCraftingTask`
    /// (`AbstractEntityAICrafting.java:636-646`), whose experience is half the
    /// request's count (`:643`): 8 / 2 = 4.0, read back off the scene.
    #[test]
    fn a_finalizing_sawmill_tick_returns_the_experience_in_its_scene() {
        let mut ai = TradeAi::new(Trade::Sawmill);
        let facts = JobFacts::Sawmill(finishing_craft_facts());
        for step in 1..=3 {
            let tick = ai.tick_with(&facts).expect("the sawmill has its machine");
            assert_eq!(tick.experience(), 0.0, "tick {step} before finalizing");
        }
        let tick = ai.tick_with(&facts).expect("the sawmill has its machine");
        assert_eq!(tick.experience(), 4.0, "8 / 2 at `:643`");
        match tick {
            TradeTick::Sawmill { scene, fired } => {
                assert_eq!(scene.experience, 4.0, "the scene carries the amount");
                assert!(
                    matches!(
                        fired,
                        Some(Fired {
                            from: CraftState::Craft,
                            to: CraftState::InventoryFull,
                            reset: false,
                            ..
                        })
                    ),
                    "the finalizing transition, got {fired:?}"
                );
            }
            other => panic!("a sawmill tick, got {other:?}"),
        }
    }

    /// **A sawmill tick without action returns no experience.** `Unported` is
    /// the idle default scene: nothing is crafted, nothing is finalized, the
    /// scene's experience stays at zero.
    #[test]
    fn a_sawmill_tick_without_action_returns_no_experience() {
        let mut ai = TradeAi::new(Trade::Sawmill);
        let tick = ai
            .tick_with(&JobFacts::Unported)
            .expect("the sawmill has its machine");
        assert_eq!(tick.experience(), 0.0);
        match tick {
            TradeTick::Sawmill { scene, .. } => {
                assert_eq!(scene.experience, 0.0);
            }
            other => panic!("a sawmill tick, got {other:?}"),
        }
    }
}
