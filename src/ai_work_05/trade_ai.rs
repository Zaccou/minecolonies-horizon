//! Une porte unique pour les trois métiers de ce module : le tailleur de pierre,
//! la pierre taillée et l'écolier.
//!
//! Référence Java : `core/entity/ai/workers/crafting/EntityAIWorkStonemason.java`
//! (28 lignes), `EntityAIWorkStoneSmeltery.java` (27 lignes) et
//! `education/EntityAIWorkPupil.java` (224 lignes).
//!
//! ## Pourquoi une porte
//!
//! Les trois machines ont trois types de faits différents —
//! [`crafting_shop::machine`] rend un `Machine<CraftState, CraftFacts>`,
//! [`stone_smeltery::smeltery_machine`] un `Machine<WorkState, Scene>` et
//! [`pupil::ai`] un `Machine<PupilState, PupilScene>` — donc aucun champ ne pouvait
//! les tenir ensemble. Ce fichier tient un `Option` par machine et n'en remplit
//! qu'un dans [`TradeAi::new`], choisi par [`Trade`]. Le `match` est tout le
//! dispatch : pas de `Box<dyn …>`, pas de trait commun, chaque machine garde les
//! types concrets contre lesquels ses transitions sont écrites.
//!
//! ## Ce que la porte ne fait pas encore
//!
//! [`TradeAi::tick_with`] construit la scène du métier aux valeurs par défaut —
//! sauf le `craft_speed_level` du tailleur de pierre, lu sur la feuille du colon
//! (`world.worker.skill_levels`, Creativity) — et tique la machine une fois ;
//! `TradeAi::tick` délègue avec `WorldFacts::default()`. Les autres faits du
//! monde n'existent pas encore :
//! `crate::ai::facts::JobFacts` n'a pas de variante pour ces trois métiers et ce
//! fichier n'est pas à ce ticket. **Cette porte ne branche pas le métier dans
//! `JobAi`** : `for_job` (`src/ai/worker.rs:721`) continue de refuser les trois
//! métiers (`:762`). Elle rend la machine atteignable, tiquable et nommable, rien de
//! plus.

use crate::ai::{Machine, WorkerState, WorldFacts};
use crate::ai_build::crafter::{CraftFacts, CraftState};
use crate::entity::data::Skills;
use crate::jobs::Skill;
use crate::ai_work_02::{Scene, SmelterFacts, WorkState};

use super::Trade;
use super::crafting_shop;
use super::facts::{PupilFacts, PupilScene};
use super::pupil;
use super::state::PupilState;
use super::stone_smeltery;

/// L'IA d'un des trois métiers : son métier et sa machine, rien d'autre.
///
/// Les trois emplacements sont les trois types de machine distincts ; exactement un
/// est `Some`, choisi par [`TradeAi::new`] à partir de [`Trade`]. Les autres restent
/// `None` pour toute la vie de la valeur.
pub struct TradeAi {
    trade: Trade,
    stonemason: Option<Machine<CraftState, CraftFacts>>,
    stone_smeltery: Option<Machine<WorkState, Scene>>,
    pupil: Option<Machine<PupilState, PupilScene>>,
}

impl TradeAi {
    /// La machine de `trade`, dans l'emplacement que son type possède.
    ///
    /// `Stonemason` → [`crafting_shop::machine`] (`AbstractEntityAICrafting`'s table),
    /// `StoneSmeltery` → [`stone_smeltery::smeltery_machine`], `Pupil` →
    /// [`pupil::ai`]. Les trois sont appelées, jamais réenregistrées : leurs tables
    /// sont celles que leurs modules prouvent déjà.
    pub fn new(trade: Trade) -> TradeAi {
        let mut ai = TradeAi {
            trade,
            stonemason: None,
            stone_smeltery: None,
            pupil: None,
        };
        match trade {
            Trade::Stonemason => ai.stonemason = crafting_shop::machine(trade),
            Trade::StoneSmeltery => ai.stone_smeltery = Some(stone_smeltery::smeltery_machine()),
            Trade::Pupil => ai.pupil = Some(pupil::ai()),
        }
        ai
    }

    /// Le métier que cette IA exerce.
    pub fn trade(&self) -> Trade {
        self.trade
    }

    /// La machine du tailleur de pierre, quand c'est son IA.
    ///
    /// `&mut` plutôt que `&` : la machine n'est utile qu'à travers
    /// [`Machine::tick`], qui prend les faits de la table.
    pub fn stonemason(&mut self) -> Option<&mut Machine<CraftState, CraftFacts>> {
        self.stonemason.as_mut()
    }

    /// La machine de la pierre taillée, quand c'est son IA.
    pub fn stone_smeltery(&mut self) -> Option<&mut Machine<WorkState, Scene>> {
        self.stone_smeltery.as_mut()
    }

    /// La machine de l'écolier, quand c'est son IA.
    pub fn pupil(&mut self) -> Option<&mut Machine<PupilState, PupilScene>> {
        self.pupil.as_mut()
    }

    /// L'état de la machine du tailleur de pierre, quand c'est son IA —
    /// `CraftState::Idle` à l'entrée, sans tick : lire ne fait pas avancer
    /// la machine.
    pub fn stonemason_state(&self) -> Option<CraftState> {
        self.stonemason.as_ref().map(|machine| machine.state())
    }

    /// L'état de la machine de la pierre taillée, quand c'est son IA —
    /// `WorkState::Base(CraftState::Idle)` à l'entrée, sans tick.
    pub fn stone_smeltery_state(&self) -> Option<WorkState> {
        self.stone_smeltery.as_ref().map(|machine| machine.state())
    }

    /// L'état de la machine de l'écolier, quand c'est son IA —
    /// `PupilState::Base(WorkerState::Idle)` à l'entrée, sans tick.
    pub fn pupil_state(&self) -> Option<PupilState> {
        self.pupil.as_ref().map(|machine| machine.state())
    }

    /// L'état de base dans lequel la machine se tient maintenant, sans tick :
    /// la même conversion que [`TradeAi::tick`], rendue avant qu'aucun tick
    /// ait tourné.
    ///
    /// `None` quand la machine se tient dans un état que la table de base ne
    /// nomme pas — les mêmes états pour lesquels `tick()` rend `None` : la
    /// conversion est celle de `tick()`, factorisée par les accesseurs
    /// par métier et les fonctions `craft_state` / `work_state` /
    /// `pupil_state` ci-dessous, jamais recopiée.
    pub fn state(&self) -> Option<WorkerState> {
        match self.trade {
            Trade::Stonemason => self.stonemason_state().and_then(craft_state),
            Trade::StoneSmeltery => self.stone_smeltery_state().and_then(work_state),
            Trade::Pupil => self.pupil_state().and_then(pupil_state),
        }
    }

    /// `AbstractAISkeleton.resetAI` (`:134-138`) : la machine du métier
    /// revient à son état d'entrée, comme `QuarrierAi::reset`
    /// (`src/quarrier/mod.rs:392`) et `PupilAi::reset`
    /// (`src/ai_work_05/pupil.rs:700`) — par [`Machine::reset`], qui remet
    /// la machine à son `init` sans effacer les countdowns.
    pub fn reset(&mut self) {
        match self.trade {
            Trade::Stonemason => {
                if let Some(machine) = self.stonemason.as_mut() {
                    machine.reset();
                }
            }
            Trade::StoneSmeltery => {
                if let Some(machine) = self.stone_smeltery.as_mut() {
                    machine.reset();
                }
            }
            Trade::Pupil => {
                if let Some(machine) = self.pupil.as_mut() {
                    machine.reset();
                }
            }
        }
    }

    /// Un tick du métier, rendu comme un état de base qu'un [`crate::ai::JobAi`]
    /// peut nommer — la scène d'un colon sans feuille.
    ///
    /// Délègue à [`TradeAi::tick_with`] avec `WorldFacts::default()` : tous les
    /// niveaux de compétences à zéro, donc `craft_speed_level` à zéro pour le
    /// tailleur de pierre.
    pub fn tick(&mut self) -> Option<WorkerState> {
        self.tick_with(&WorldFacts::default())
    }

    /// Un tick du métier, avec le monde du colon sous la main.
    ///
    /// La scène reste construite pour ce tick aux valeurs par défaut —
    /// `CraftFacts::default()` pour le tailleur de pierre,
    /// `Scene::chef(SmelterFacts::default())` pour la pierre taillée,
    /// `PupilScene::new(PupilFacts::default())` pour l'écolier — avec une
    /// exception : le `craft_speed_level` du tailleur de pierre est lu sur la
    /// feuille du colon (`world.worker.skill_levels`), par [`craft_speed_level`].
    /// Java lit ce niveau à chaque recette (`AbstractEntityAICrafting.java:734-738`) ;
    /// le défaut le figeait à zéro, donc trente coups par recette quel que soit
    /// le colon. Les deux autres métiers ne lisent rien dans `world` : leurs
    /// scènes par défaut sont inchangées.
    ///
    /// `None` signifie que la machine se tient maintenant dans un état que la table
    /// de base ne nomme pas — les trois pas d'atelier (`QUERY_ITEMS`, `GET_RECIPE`,
    /// `CRAFT`), les cinq états de four, `STUDY` et `RECESS` — donc l'appelant garde
    /// le dernier état de base qu'il avait. `Some` est cet état de base, rendu par les
    /// fonctions de conversion ci-dessous.
    pub fn tick_with(&mut self, world: &WorldFacts) -> Option<WorkerState> {
        match self.trade {
            Trade::Stonemason => {
                let speed = craft_speed_level(self.trade, world);
                let machine = self.stonemason.as_mut()?;
                let mut facts = CraftFacts::default();
                facts.craft_speed_level = speed;
                let _ = machine.tick(&mut facts);
            }
            Trade::StoneSmeltery => {
                let machine = self.stone_smeltery.as_mut()?;
                let mut scene = Scene::chef(SmelterFacts::default());
                let _ = machine.tick(&mut scene);
            }
            Trade::Pupil => {
                let machine = self.pupil.as_mut()?;
                let mut scene = PupilScene::new(PupilFacts::default());
                let _ = machine.tick(&mut scene);
            }
        }
        self.state()
    }
}

/// Le niveau de la compétence de taille du métier, lu sur la feuille du colon
/// (`world.worker.skill_levels`, dans l'ordre de `Skill::ALL`, indexé par
/// `Skills::index`).
///
/// Java : le tailleur de pierre est déclaré dans la forme à cinq arguments de
/// `BuildingModules.java:367`
/// (`new CraftingWorkerBuildingModule(ModJobs.stoneMason.get(), Skill.Creativity, Skill.Dexterity, false, b -> 1)`),
/// et cette forme pose `craftingSpeedSkill = primary`
/// (`CraftingWorkerBuildingModule.java:41-42`) — la compétence de taille du
/// tailleur de pierre est donc Creativity, pas Dexterity. La formule qui lit
/// ce niveau (`AbstractEntityAICrafting.java:734-738`) est portée par
/// `crate::ai_build::work_time::craft_hits`.
///
/// Seul `Trade::Stonemason` a un `craft_speed_level` à remplir ici ; les deux
/// autres métiers de la porte rendent zéro (la pierre taillée passe par
/// `SmelterFacts`, hors de ce ticket). Un niveau négatif — feuille corrompue —
/// est borné à zéro avant usage : `craft_hits` refuse un négatif
/// (`src/ai_build/work_time.rs:312`).
pub(super) fn craft_speed_level(trade: Trade, world: &WorldFacts) -> i32 {
    match trade {
        Trade::Stonemason => {
            world.worker.skill_levels[Skills::index(Skill::Creativity)].max(0)
        }
        Trade::StoneSmeltery | Trade::Pupil => 0,
    }
}

/// `CraftState` → l'état de `AIWorkerState` que la table de base nomme.
///
/// Les sept états de l'atelier sont ceux de `CraftState` ; quatre sont aussi des
/// constantes d'`AIWorkerState` — `IDLE` (`AIWorkerState.java:15`), `START_WORKING`
/// (`:31`), `INVENTORY_FULL` (`:23`) et `GATHERING_REQUIRED_MATERIALS` (`:310`) — et
/// les trois pas d'atelier ne le sont pas : `GET_RECIPE` (`:518`), `QUERY_ITEMS`
/// (`:523`) et `CRAFT` (`:528`) n'ont pas de variante dans `WorkerState`, exactement
/// le partage que `crate::ai_work_03::state` et `crate::ai_work_04::trade_ai`
/// enregistrent pour le même enum.
fn craft_state(state: CraftState) -> Option<WorkerState> {
    match state {
        CraftState::Idle => Some(WorkerState::Idle), // `AIWorkerState.java:15`
        CraftState::StartWorking => Some(WorkerState::StartWorking), // `:31`
        CraftState::InventoryFull => Some(WorkerState::InventoryFull), // `:23`
        CraftState::GatheringRequiredMaterials => {
            Some(WorkerState::GatheringRequiredMaterials) // `:310`
        }
        // `GET_RECIPE` (`:518`), `QUERY_ITEMS` (`:523`), `CRAFT` (`:528`) : états
        // du métier, sans contrepartie de base.
        CraftState::QueryItems | CraftState::GetRecipe | CraftState::Craft => None,
    }
}

/// `WorkState` → l'état de `AIWorkerState` que la table de base nomme.
///
/// `WorkState::Base` est un état d'atelier, déjà converti par [`craft_state`]. Les
/// cinq états propres au four et au concasseur n'ont pas de contrepartie :
/// `FILL_UP_FURNACES` (`AIWorkerState.java:305`), `RETRIEVING_END_PRODUCT_FROM_FURNACE`
/// (`:315`), `RETRIEVING_UNRELATED_PRODUCT_FROM_FURNACE` (`:320`),
/// `ADD_FUEL_TO_FURNACE` (`:330`) et `CRUSH` (`:537`).
fn work_state(state: WorkState) -> Option<WorkerState> {
    match state {
        WorkState::Base(craft) => craft_state(craft),
        WorkState::FillUpFurnaces
        | WorkState::RetrievingEndProduct
        | WorkState::RetrievingUnrelatedProduct
        | WorkState::AddFuelToFurnace
        | WorkState::Crush => None,
    }
}

/// `PupilState` → l'état de `AIWorkerState` que la table de base nomme.
///
/// `PupilState::Base` porte déjà le `WorkerState` ; `STUDY` (`AIWorkerState.java:439`)
/// et `RECESS` (`:624`) sont les deux états propres à l'écolier et n'ont pas de
/// contrepartie.
fn pupil_state(state: PupilState) -> Option<WorkerState> {
    match state {
        PupilState::Base(base) => Some(base),
        PupilState::Study | PupilState::Recess => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stonemason_fills_the_crafting_slot_and_a_queued_task_leaves_idle() {
        let mut ai = TradeAi::new(Trade::Stonemason);
        assert_eq!(ai.trade(), Trade::Stonemason);
        assert!(ai.stone_smeltery().is_none());
        assert!(ai.pupil().is_none());
        let machine = ai
            .stonemason()
            .expect("un tailleur de pierre tient la table d'atelier");
        assert_eq!(machine.state(), CraftState::Idle);
        // `AbstractEntityAICrafting.java:164` : une tâche en file et une tâche
        // courante suffisent à `hasWorkToDo` pour répondre `START_WORKING`.
        let mut facts = CraftFacts {
            task_queue: 1,
            current_task: true,
            ..CraftFacts::default()
        };
        machine.tick(&mut facts);
        assert_eq!(machine.state(), CraftState::StartWorking);
    }

    #[test]
    fn a_stone_smeltery_fills_the_furnace_slot_and_a_queued_task_leaves_idle() {
        let mut ai = TradeAi::new(Trade::StoneSmeltery);
        assert_eq!(ai.trade(), Trade::StoneSmeltery);
        assert!(ai.stonemason().is_none());
        assert!(ai.pupil().is_none());
        let machine = ai
            .stone_smeltery()
            .expect("une pierre taillée tient la table du four");
        assert_eq!(machine.state(), WorkState::Base(CraftState::Idle));
        // La table d'atelier est celle de `AbstractEntityAICrafting.java:164` :
        // une tâche en file fait sortir de `IDLE`.
        let mut scene = Scene::chef(SmelterFacts::default());
        scene.craft.task_queue = 1;
        scene.craft.current_task = true;
        machine.tick(&mut scene);
        assert_eq!(machine.state(), WorkState::Base(CraftState::StartWorking));
    }

    #[test]
    fn a_pupil_fills_the_school_slot_and_one_tick_leaves_idle() {
        let mut ai = TradeAi::new(Trade::Pupil);
        assert_eq!(ai.trade(), Trade::Pupil);
        assert!(ai.stonemason().is_none());
        assert!(ai.stone_smeltery().is_none());
        let machine = ai.pupil().expect("un écolier tient sa propre table");
        assert_eq!(machine.state(), PupilState::Base(WorkerState::Idle));
        // `EntityAIWorkPupil.java:73` : `IDLE` va à `START_WORKING` au rythme 1.
        let mut scene = PupilScene::new(PupilFacts::default());
        machine.tick(&mut scene);
        assert_eq!(machine.state(), PupilState::Base(WorkerState::StartWorking));
    }

    #[test]
    fn the_three_trades_of_trade_all_are_covered_one_slot_each() {
        for trade in Trade::ALL {
            let mut ai = TradeAi::new(trade);
            assert_eq!(ai.trade(), trade);
            let filled = [
                ai.stonemason().is_some(),
                ai.stone_smeltery().is_some(),
                ai.pupil().is_some(),
            ];
            assert_eq!(
                filled.iter().filter(|filled| **filled).count(),
                1,
                "{trade:?} remplit exactement une machine"
            );
            assert_eq!(ai.trade().job(), trade.job());
        }
    }

    #[test]
    fn a_stonemason_does_not_fill_the_stone_smellerys_slot() {
        let mut ai = TradeAi::new(Trade::Stonemason);
        assert!(ai.stonemason().is_some());
        assert!(ai.stone_smeltery().is_none());
        assert!(ai.pupil().is_none());
    }

    #[test]
    fn a_default_tick_names_the_base_state_each_machine_keeps() {
        // Le tailleur de pierre n'a rien en file : `idle` (`:165`) le laisse en
        // `IDLE`.
        assert_eq!(
            TradeAi::new(Trade::Stonemason).tick(),
            Some(WorkerState::Idle)
        );
        // La pierre taillée non plus.
        assert_eq!(
            TradeAi::new(Trade::StoneSmeltery).tick(),
            Some(WorkerState::Idle)
        );
        // L'écolier, lui, sort toujours d'`IDLE` (`EntityAIWorkPupil.java:73`).
        assert_eq!(
            TradeAi::new(Trade::Pupil).tick(),
            Some(WorkerState::StartWorking)
        );
    }

    #[test]
    fn every_state_of_the_three_tables_has_a_named_base_or_none() {
        // Les quatre états partagés de l'atelier sont nommés, les trois pas ne le
        // sont pas.
        for state in CraftState::ALL {
            let named = matches!(
                state,
                CraftState::Idle
                    | CraftState::StartWorking
                    | CraftState::InventoryFull
                    | CraftState::GatheringRequiredMaterials
            );
            assert_eq!(craft_state(state).is_some(), named, "{state:?}");
        }
        // Les douze états du four : `Base` passe par `craft_state`, les cinq autres
        // n'ont pas de contrepartie.
        for state in WorkState::ALL {
            let expected = match state {
                WorkState::Base(craft) => craft_state(craft).is_some(),
                _ => false,
            };
            assert_eq!(work_state(state).is_some(), expected, "{state:?}");
        }
        // L'écolier : `Base` porte le `WorkerState`, `STUDY` et `RECESS` non.
        for state in PupilState::ALL {
            assert_eq!(pupil_state(state), state.worker(), "{state:?}");
        }
    }

    #[test]
    fn per_trade_state_accessors_name_the_entry_state_without_ticking() {
        let mason = TradeAi::new(Trade::Stonemason);
        assert_eq!(mason.stonemason_state(), Some(CraftState::Idle));
        assert_eq!(mason.stone_smeltery_state(), None);
        assert_eq!(mason.pupil_state(), None);

        let smeltery = TradeAi::new(Trade::StoneSmeltery);
        assert_eq!(smeltery.stonemason_state(), None);
        assert_eq!(
            smeltery.stone_smeltery_state(),
            Some(WorkState::Base(CraftState::Idle))
        );
        assert_eq!(smeltery.pupil_state(), None);

        // Lire deux fois ne tique pas : un tick sortirait l'écolier d'`IDLE`
        // (`EntityAIWorkPupil.java:73`), ce que `state()` ne doit pas faire.
        let pupil = TradeAi::new(Trade::Pupil);
        assert_eq!(pupil.stonemason_state(), None);
        assert_eq!(pupil.stone_smeltery_state(), None);
        assert_eq!(pupil.state(), Some(WorkerState::Idle));
        assert_eq!(
            pupil.pupil_state(),
            Some(PupilState::Base(WorkerState::Idle))
        );
        assert_eq!(
            pupil.pupil_state(),
            Some(PupilState::Base(WorkerState::Idle))
        );
    }

    #[test]
    fn state_names_the_entry_state_and_agrees_with_tick() {
        for trade in Trade::ALL {
            let mut ai = TradeAi::new(trade);
            assert_eq!(ai.state(), Some(WorkerState::Idle), "{trade:?} entry");
            assert_eq!(ai.tick(), ai.state(), "{trade:?} after one tick");
        }
    }

    #[test]
    fn reset_returns_each_machine_to_its_entry_state() {
        for trade in Trade::ALL {
            let mut ai = TradeAi::new(trade);
            // Chaque machine sort d'`IDLE` par le tick que son test d'entrée
            // utilise déjà : tâche en file pour l'atelier et le four, un
            // tick à vide pour l'écolier.
            match trade {
                Trade::Stonemason => {
                    {
                        let machine = ai
                            .stonemason()
                            .expect("un tailleur de pierre tient la table d'atelier");
                        let mut facts = CraftFacts {
                            task_queue: 1,
                            current_task: true,
                            ..CraftFacts::default()
                        };
                        machine.tick(&mut facts);
                    }
                    assert_eq!(ai.stonemason_state(), Some(CraftState::StartWorking));
                }
                Trade::StoneSmeltery => {
                    {
                        let machine = ai
                            .stone_smeltery()
                            .expect("une pierre taillée tient la table du four");
                        let mut scene = Scene::chef(SmelterFacts::default());
                        scene.craft.task_queue = 1;
                        scene.craft.current_task = true;
                        machine.tick(&mut scene);
                    }
                    assert_eq!(
                        ai.stone_smeltery_state(),
                        Some(WorkState::Base(CraftState::StartWorking))
                    );
                }
                Trade::Pupil => {
                    {
                        let machine = ai.pupil().expect("un écolier tient sa propre table");
                        let mut scene = PupilScene::new(PupilFacts::default());
                        machine.tick(&mut scene);
                    }
                    assert_eq!(
                        ai.pupil_state(),
                        Some(PupilState::Base(WorkerState::StartWorking))
                    );
                }
            }
            assert_eq!(
                ai.state(),
                Some(WorkerState::StartWorking),
                "{trade:?} moved"
            );

            ai.reset();

            assert_eq!(ai.state(), Some(WorkerState::Idle), "{trade:?} reset");
            match trade {
                Trade::Stonemason => {
                    assert_eq!(ai.stonemason_state(), Some(CraftState::Idle))
                }
                Trade::StoneSmeltery => assert_eq!(
                    ai.stone_smeltery_state(),
                    Some(WorkState::Base(CraftState::Idle))
                ),
                Trade::Pupil => {
                    assert_eq!(ai.pupil_state(), Some(PupilState::Base(WorkerState::Idle)))
                }
            }
        }
    }
}
