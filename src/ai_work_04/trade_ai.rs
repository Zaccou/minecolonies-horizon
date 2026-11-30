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
//! ## What a tick can and cannot do yet
//!
//! [`TradeAi::tick`] builds the trade's scene from the observations at their default
//! — [`Scene::new`] with [`SiftFacts::default`] / [`SmelterFacts::new`], and
//! [`CraftFacts::default`] for the carpenter, whose machine ticks on those facts
//! directly — ticks the machine once and answers the state of the base table that
//! [`SiftState::base`] / [`SmeltState::base`] name. The caller that knows the real
//! facts does not exist yet: `crate::ai::facts::JobFacts` has no variant for these
//! three trades and that file is not this ticket's to change. **This door does not
//! wire the trade into `JobAi`**; it only makes the machine reachable, tickable and
//! nameable. `MANQUANT.md` §1 of this module carries the shape the wiring needs.

use crate::ai::{Machine, WorkerState};
use crate::ai_build::crafter::{CraftFacts, CraftState};

use super::facts::{Scene, SiftFacts, SmelterFacts};
use super::sawmill;
use super::sifter;
use super::smelter;
use super::states::{SiftState, SmeltState};
use super::Trade;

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

    /// One AI tick of the trade, answered as a base state a [`crate::ai::JobAi`] can
    /// name.
    ///
    /// The scene is built for this tick — `Scene::new(SiftFacts::default())` for the
    /// sifter, `Scene::new(SmelterFacts::new())` for the smelter (`facts.rs:64`,
    /// `:439`), and `CraftFacts::default()` for the carpenter, whose machine takes the
    /// facts without a [`Scene`] wrapper. No observation is invented: the defaults are
    /// what a trade sees before the caller supplies anything, and supplying them is the
    /// next ticket's job.
    ///
    /// `None` means the machine now stands in a state the base table cannot name — the
    /// sifter's `SIFT` (`AIWorkerState.java:546`), the smelter's `BREAK_ORES`
    /// (`:335`) and its four furnace states — so the caller keeps the last base state
    /// it had. `Some` is that base state, from the conversion functions below.
    pub fn tick(&mut self) -> Option<WorkerState> {
        match self.trade {
            Trade::Sawmill => {
                let machine = self.sawmill.as_mut()?;
                let mut facts = CraftFacts::default();
                let _ = machine.tick(&mut facts);
                sawmill_state(machine.state())
            }
            Trade::Sifter => {
                let machine = self.sifter.as_mut()?;
                let mut scene = Scene::new(SiftFacts::default());
                let _ = machine.tick(&mut scene);
                sifter_state(machine.state())
            }
            Trade::Smelter => {
                let machine = self.smelter.as_mut()?;
                let mut scene = Scene::new(SmelterFacts::new());
                let _ = machine.tick(&mut scene);
                smelt_state(machine.state())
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
        assert_eq!(ai.tick(), Some(WorkerState::StartWorking));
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
        // No observations reach the door yet. The carpenter's queue is empty, so
        // `IDLE`'s `idle` target runs (`:165`) and the state does not move.
        assert_eq!(TradeAi::new(Trade::Sawmill).tick(), Some(WorkerState::Idle));
        // The sifter's `hasWorkToDo` also carries the daily quota
        // (`EntityAIWorkSifter.java:97-100`), and the default quota is unspent, so one
        // tick walks to `START_WORKING` — a state the base table names.
        let mut sifter = TradeAi::new(Trade::Sifter);
        assert_eq!(sifter.tick(), Some(WorkerState::StartWorking));
        // The next tick runs `decide` on `SIFT` (`:91-94`): a trade state with no base
        // counterpart (`AIWorkerState.java:546`), so the door answers `None`.
        assert_eq!(sifter.tick(), None);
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
}
