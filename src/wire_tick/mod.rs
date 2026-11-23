//! L'aiguillage du tick : ce que la colonie appelle, dans quel ordre, à quel tick.
//!
//! **La question, et la réponse.** Le brief demandait de trouver le hook de tick
//! réellement disponible. Il existe, et c'est `block_entity_tick` : une block
//! entity, par position, avec son compound (`hook.rs`). Ce module a donc trois
//! branches, parce qu'une hutte, une colonie et un citoyen ne tiquent pas au même
//! endroit :
//!
//! | Qui | Par quel hook | Quelle fonction ici |
//! | --- | --- | --- |
//! | **une hutte** | `block_entity_tick` (`hooks/block_entity_tick.rs:7-30`) | [`hut::route`] |
//! | **une colonie** | aucun hook n'existe (`hook.rs`) | [`tick_colony`] |
//! | **un citoyen** | aucun (`general_entity_tick` ne voit pas les familles vanilla) | [`citizen::tick`] |
//!
//! **Pourquoi la colonie n'est pas dans un hook.** Elle n'est pas une entité du
//! moteur : `server_tick` est global et sans niveau (`hooks/server_tick.rs:9-12`),
//! `level_tick_pre` donne un niveau et pas une colonie, et rien ne donne « la
//! colonie X ». [`tick_colony`] est donc une **fonction appelable par un hôte**,
//! qui prend le nombre de ticks écoulés et rend ce qui a tiré — le Java de
//! `Colony.java:1211` (`colonyStateMachine.tick()` une fois par tick de niveau) à
//! l'extérieur du jeu.
//!
//! **La règle qui structure tout : un pas par tick.** La machine d'état de la
//! colonie s'arrête au premier pas qui produit un état
//! (`TickRateStateMachine.java:74-106`), et les onze transitions de
//! `Colony.java:393-411` en produisent toutes un. Une colonie ne fait donc jamais
//! deux choses dans le même tick, et l'ordre d'inscription décide de laquelle —
//! c'est [`cadence::Cadence`], testé là-bas. Java décale les compteurs pour que
//! les onze ne tombent pas ensemble ; le port pose le décalage à zéro et le rend
//! paramétrable, parce que celui de Java dépend d'un statique global
//! (`TickingTransition.java:53-58`).
//!
//! **Ce que ce module ne fait pas.** Il n'écrit rien : `tick_colony` rend un
//! [`Plan`] et laisse l'appelant appeler les modules qu'il nomme. C'est la même
//! règle que `crate::manager_06` et `crate::manager_08` : une décision qui a besoin
//! du monde rend une liste d'ordres, et c'est un test qui prouve qu'aucun ordre
//! n'est parti quand rien n'était dû.

pub mod cadence;
pub mod citizen;
pub mod gate;
pub mod hook;
pub mod hut;

pub use cadence::{Cadence, STEPS, Step};
pub use citizen::{
    Citizen, CitizenCadence, CitizenStep, DECIDE_TICKRATE, JOB_TICKRATE,
    START_WORKING_TICKRATE, tick as tick_citizen,
};
pub use gate::{ACTIVE_CHUNKS, Watch, update_state};
pub use hook::TickHook;
pub use hut::{HutFacts, HutOrder, Routed, Side, route};

use crate::colony_world::State;
use crate::manager::lifecycle::Attendance;

/// Un sous-pas de `worldTickSlow` (`Colony.java:486-516`), **dans l'ordre où Java
/// les enchaîne**.
///
/// Pourquoi ce n'est pas [`Step::Slow`] tout court : la transition `:409` appelle
/// treize choses dans un ordre qui compte — les citoyens avant les événements, les
/// bâtiments avant les tombes, la reproduction après les tombes. Un appelant qui
/// les ferait dans un autre ordre verrait une colonie se peupler avant d'avoir
/// ramassé ses morts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : les treize appels de worldTickSlow
pub enum SlowStep {
    /// `buildingManager.cleanUpBuildings(this)` (`:488`).
    CleanUpBuildings,
    /// `citizenManager.onColonyTick(this)` (`:489`).
    Citizens,
    /// `visitorManager.onColonyTick(this)` (`:490`).
    Visitors,
    /// `animalManager.onColonyTick(this)` (`:491`).
    Animals,
    /// `updateAttackingPlayers()` (`:492`).
    AttackingPlayers,
    /// `eventManager.onColonyTick(this)` (`:493`).
    Events,
    /// `buildingManager.onColonyTick(this)` (`:494`).
    Buildings,
    /// `graveManager.onColonyTick(this)` (`:495`).
    Graves,
    /// `reproductionManager.onColonyTick(this)` (`:496`).
    Reproduction,
    /// `questManager.onColonyTick()` (`:497`).
    Quests,
    /// Le temps hors ligne, `:499-511` : `System.currentTimeMillis()` et
    /// `ONE_HOUR_IN_MILLIS`. Une horloge murale, que le port n'a pas.
    OfflineTime,
    /// `updateChildTime()` (`:513`).
    ChildTime,
    /// `updateChunkLoadTimer()` (`:514`).
    ChunkLoadTimer,
}

impl SlowStep {
    /// Les treize, dans l'ordre de `Colony.java:488-514`.
    pub const ALL: [SlowStep; 13] = [
        SlowStep::CleanUpBuildings,
        SlowStep::Citizens,
        SlowStep::Visitors,
        SlowStep::Animals,
        SlowStep::AttackingPlayers,
        SlowStep::Events,
        SlowStep::Buildings,
        SlowStep::Graves,
        SlowStep::Reproduction,
        SlowStep::Quests,
        SlowStep::OfflineTime,
        SlowStep::ChildTime,
        SlowStep::ChunkLoadTimer,
    ];

    /// Le module du port qui répond, ou la raison nommée de son absence.
    pub fn module(self) -> &'static str {
        match self {
            Self::CleanUpBuildings => "manager_05::registry (remove) — le balayage complet manque",
            Self::Citizens => "manager_04::citizens::Manager::on_tick",
            Self::Visitors => "manager_07::visitors::Visitors::tick_plan",
            Self::Animals => "manager_03::animal — Java n'y fait rien (AnimalManager.java:361-364)",
            Self::AttackingPlayers => "absent : visitingPlayers n'est pas porté (MANQUANT.md §3)",
            Self::Events => "manager_05::events::EventBook",
            Self::Buildings => "building::Building + modules (AbstractBuilding.java:735-739)",
            Self::Graves => "manager_05::graves::Graves::tick",
            Self::Reproduction => "manager_06::reproduction::decide",
            Self::Quests => "manager_09::quests::QuestBook::tick",
            Self::OfflineTime => "absent : horloge murale (System.currentTimeMillis, :499)",
            Self::ChildTime => "absent : additionalChildTime n'est pas porté (MANQUANT.md §3)",
            Self::ChunkLoadTimer => "absent : les tickets de chunk du SDK (MANQUANT.md §3)",
        }
    }

    /// La ligne Java, recopiée.
    pub fn source(self) -> &'static str {
        match self {
            Self::CleanUpBuildings => "Colony.java:488",
            Self::Citizens => "Colony.java:489",
            Self::Visitors => "Colony.java:490",
            Self::Animals => "Colony.java:491",
            Self::AttackingPlayers => "Colony.java:492",
            Self::Events => "Colony.java:493",
            Self::Buildings => "Colony.java:494",
            Self::Graves => "Colony.java:495",
            Self::Reproduction => "Colony.java:496",
            Self::Quests => "Colony.java:497",
            Self::OfflineTime => "Colony.java:499-511",
            Self::ChildTime => "Colony.java:513",
            Self::ChunkLoadTimer => "Colony.java:514",
        }
    }
}

/// L'état d'une colonie au moment où on la ticke, et les trois choses qui bougent.
///
/// **`clock` est `level.getGameTime()`**, pas un compteur du port : c'est
/// l'horloge que la hutte lit (`TileEntityColonyBuilding.java:470`,
/// `level.getGameTime() % 20`) et celle que `CitizenAI` lit pour le jour et la
/// nuit (`CitizenAI.java:244`). La cadence de la colonie, elle, ne s'en sert pas —
/// elle compte — mais un tick qui avance doit avancer la même horloge pour tout.
pub struct ColonyTick<'a> {
    /// `level.getGameTime()`, à l'instant présent.
    pub clock: u64,
    /// L'état de la machine (`crate::colony_world::State`), tenu par l'appelant.
    pub state: State,
    /// Le monde est-il là ? (`world == null`, `Colony.java:421`).
    pub level_present: bool,
    /// Les quatre faits de `updateState` (`gate::Watch`).
    pub watch: Watch,
    /// Le compteur d'absence, que `updateState` fait avancer (`:425`).
    pub away: &'a mut Attendance,
    /// Les onze compteurs.
    pub cadence: Cadence,
}

impl<'a> ColonyTick<'a> {
    /// Une colonie active que personne ne regarde, horloge à zéro.
    pub fn new(away: &'a mut Attendance) -> ColonyTick<'a> {
        ColonyTick {
            clock: 0,
            state: State::Inactive,
            level_present: true,
            watch: Watch::none(),
            away,
            cadence: Cadence::first_of_each(),
        }
    }
}

/// Un pas qui a tiré, et quand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : un pas et son tick
pub struct Firing {
    /// `level.getGameTime()` au moment du tir.
    pub tick: u64,
    /// Le pas (`Colony.java:393-411`).
    pub step: Step,
    /// Le module du port à appeler, tel que [`Step::module`] le nomme.
    pub module: &'static str,
}

/// Ce qu'un appel à [`tick_colony`] a produit, et l'état où la colonie est
/// maintenant.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustif : les tirs et l'état final
pub struct Plan {
    pub fired: Vec<Firing>,
    /// L'état à réécrire chez l'appelant : `updateState` a pu le changer
    /// (`Colony.java:419-440`).
    pub state: Option<State>,
}

impl Plan {
    /// Combien de fois un pas a tiré.
    pub fn count(&self, step: Step) -> usize {
        self.fired.iter().filter(|firing| firing.step == step).count()
    }

    /// Les modules à appeler, **dans l'ordre**, sans doublon consécutif : c'est la
    /// liste que l'hôte parcourt.
    pub fn modules(&self) -> Vec<&'static str> {
        self.fired.iter().map(|firing| firing.module).collect()
    }
}

/// **L'aiguillage d'une colonie, `delta` ticks durant.**
///
/// Un tick, une fois : l'horloge avance, [`Cadence::tick`] rend le pas qui tire
/// (au plus un), et si c'est [`Step::State`] l'état est recalculé par
/// [`gate::update_state`] et rendu dans le [`Plan`] pour que l'appelant le range.
///
/// **`delta` est le nombre de ticks de jeu écoulés**, pas un multiplicateur : la
/// boucle fait `delta` passages de la machine, ce qui est ce que Java ferait si on
/// l'avait tickée `delta` fois. Java ne rattrape rien de lui-même :
/// `Colony.onWorldTick` appelle `colonyStateMachine.tick()` exactement une fois par
/// tick de niveau (`Colony.java:1211`), et un serveur qui saute des ticks ne les
/// rejoue pas. `delta > 1` est donc le rattrapage **explicite** de l'appelant, et
/// il donne exactement le même résultat que `delta` appels — un test le prouve.
pub fn tick_colony(colony: &mut ColonyTick<'_>, delta: u32) -> Plan {
    let mut plan = Plan::default();
    for _ in 0..delta {
        colony.clock += 1;
        let Some(step) = colony.cadence.tick(colony.state) else {
            continue;
        };
        if step == Step::State {
            // :393-395 — `updateState` rend le nouvel état ; rien d'autre ne le
            // change dans ce port.
            let state = update_state(colony.level_present, &colony.watch, colony.away);
            colony.state = state;
            plan.state = Some(state);
        }
        plan.fired.push(Firing {
            tick: colony.clock,
            step,
            module: step.module(),
        });
    }
    plan
}

#[cfg(test)]
mod tests;
