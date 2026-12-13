//! Le bétonnier : poser la poudre au bout du courant, récolter le béton durci, et ne
//! passer par l'établi que pour la poudre.
//!
//! Java référence `core/entity/ai/workers/crafting/EntityAIConcreteMixer.java` (203
//! lignes), fille d'`AbstractEntityAICrafting` (`:29`). Le métier
//! `Job::ConcreteMixer` existe déjà (`src/jobs/job.rs:95`, `"concretemixer"`).
//!
//! ## Ce que la classe ajoute à la table du parent
//!
//! | Ce qu'elle a | Ligne | Où c'est porté |
//! | --- | --- | --- |
//! | le prédicat `CONCRETE` | `:34-37` | [`facts::is_concrete`] |
//! | deux cibles : `placePowder` et `harvestConcrete` | `:44-51` | [`concrete_mixer::PLACING_TARGET`], [`concrete_mixer::HARVESTING_TARGET`] |
//! | `getSlotWithPowder` | `:143-158` | [`concrete_mixer::get_slot_with_powder`] |
//! | la surcharge d'`executeCraftingAction` | `:167-180` | [`concrete_mixer::execute_crafting_action`] |
//! | `getActionsDoneUntilDumping` | `:183-186` | [`concrete_mixer::actions_done_until_dumping`] |
//! | `performMixingWork` | `:193-202` | [`concrete_mixer::perform_mixing_work`] |
//!
//! Tout le reste — `IDLE`, `START_WORKING`, `QUERY_ITEMS`, `GET_RECIPE`, `CRAFT`,
//! `INVENTORY_FULL`, `GATHERING_REQUIRED_MATERIALS` (`AbstractEntityAICrafting.java:
//! 160-170`) — est la table du parent, **déjà portée** par `crate::ai_build::crafter`
//! (`:876` `register`, `:946` `ai`). Ce module ne la réécrit pas : il l'enveloppe
//! ([`ConcreteState::Base`]) et lui rend la main par une règle de reprise unique.
//!
//! ## La machine
//!
//! ```ignore
//! let mut ai = ConcreteAi::new();                  // entrée : CRAFT
//! let mut scene = ai.scene();
//! scene.facts.craft.has_recipe = true;             // decision de getRecipe, déjà portée
//! scene.facts.recipe_output = HeldItem::block();   // la sortie n'est pas une poudre
//! scene.facts.block_to_mine = Some(Pos::new(2, 64, 2));
//! let outcome = ai.tick(&mut scene);               // CRAFT -> HARVESTING
//! assert_eq!(outcome.goal(), ConcreteState::Harvesting);
//! ```
//!
//! **Ce que la machine ne fait pas.** Aucun appel au monde : poser un bloc, miner,
//! retirer une unité d'une pile, incrémenter `job.getCraftCounter()` et écrire une
//! statistique sont des [`facts::ConcreteAct`] que l'appelant applique. Chaque
//! observation du monde est un champ de [`facts::ConcreteFacts`], et ce que le SDK ne
//! permet pas d'écrire est listé dans `src/ai_work_13/MANQUANT.md`.
//!
//! **Le pont avec le parent.** Quand une règle rend un état de
//! `AbstractEntityAICrafting`, la machine y reste et n'a plus de règle : la table
//! propriétaire (`crafter::ai()`) doit décider. L'appelant dépose sa réponse dans
//! [`facts::Scene::parent_answer`], et la règle `resumeFromParent` de
//! [`concrete_mixer::TRAVERSED`] y ramène la machine au tick suivant. C'est le même
//! partage qu'`ai_work_10` fait avec la table du parent éleveur, et c'est ce qui permet
//! de ne pas recopier six cibles déjà testées.

pub mod concrete_mixer;
pub mod facts;

#[cfg(test)]
mod tests;

use core::fmt;

use crate::ai::facts::WorldFacts;
use crate::ai::state::{Fired, Machine};
use crate::ai_build::crafter::CraftState;

pub use concrete_mixer::{
    ConcreteState, HARVESTING_TARGET, PARENT_ACTIONS_DONE_UNTIL_DUMPING, PLACING_TARGET, Refusal,
    TRAVERSED, Target, actions_done_until_dumping, ai, execute_crafting_action,
    get_slot_with_powder, harvest_concrete, perform_mixing_work, place_powder, register,
};
pub use facts::{BlockKind, ConcreteAct, ConcreteFacts, HeldItem, Scene, is_concrete};

/// `Constants.TICKS_SECOND` (`api/util/constant/Constants.java:21`) : une seconde de
/// jeu, la cadence des deux cibles du métier (`EntityAIConcreteMixer.java:48-49`).
pub const TICKS_SECOND: u32 = 20;

/// `AbstractEntityAICrafting.HIT_DELAY` (`:73`) : la cadence de la cible `CRAFT`
/// (`:169`), donc celle de la surcharge `executeCraftingAction`.
pub const HIT_DELAY: u32 = 10;

/// `Constants.STACKSIZE` (`api/util/constant/Constants.java:23`), lu par
/// `needsCurrently = new Tuple<>(CONCRETE, STACKSIZE)` (`EntityAIConcreteMixer.java:77`).
pub const STACKSIZE: u32 = 64;

/// Ce qu'un tick de cette machine a décidé.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// L'état de la machine après ce tick : le but en cours.
    pub state: ConcreteState,
    /// La transition qui a tiré, si une a tiré.
    pub fired: Option<Fired<ConcreteState>>,
    /// Le refus enregistré pendant ce tick.
    pub refusal: Option<Refusal>,
    /// Les écritures que la décision demande à l'appelant.
    pub acts: Vec<ConcreteAct>,
}

impl Outcome {
    /// Le but en vigueur.
    pub fn goal(&self) -> ConcreteState {
        self.state
    }

    /// Pourquoi rien n'a avancé, si le tick a noté une raison.
    pub fn why_not(&self) -> Option<Refusal> {
        self.refusal
    }

    /// Ce que ce tick demande d'écrire au monde.
    pub fn acted(&self) -> &[ConcreteAct] {
        &self.acts
    }

    /// Vrai quand ce tick a changé le but.
    pub fn moved(&self) -> bool {
        matches!(self.fired, Some(fired) if fired.from != fired.to)
    }

    /// Vrai quand la machine est tombée dans un état piège
    /// (`BasicStateMachine.java:220-228`).
    pub fn faulted(&self) -> bool {
        matches!(self.fired, Some(fired) if fired.reset)
    }

    /// Vrai quand ce tick a rendu la main à la table du parent.
    pub fn handed_back(&self) -> bool {
        self.state.base().is_some() && self.state.base() != Some(CraftState::Craft)
    }
}

/// L'IA d'un bétonnier : sa machine et rien d'autre.
///
/// Les faits et la mémoire vivent dans [`Scene`], que l'appelant possède : un test
/// remplit une scène, la fait tourner, et relit les deux.
pub struct ConcreteAi {
    machine: Machine<ConcreteState, Scene>,
}

impl fmt::Debug for ConcreteAi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConcreteAi")
            .field("machine", &self.machine)
            .finish()
    }
}

impl Default for ConcreteAi {
    fn default() -> ConcreteAi {
        ConcreteAi::new()
    }
}

impl ConcreteAi {
    /// L'IA à partir de `CRAFT`, à `ENTITY_AI_TICKRATE` (`AbstractEntityCitizen.java:
    /// 64`) : l'état d'entrée de la surcharge.
    pub fn new() -> ConcreteAi {
        ConcreteAi {
            machine: concrete_mixer::ai(),
        }
    }

    /// Une scène vide : un bétonnier dans sa hutte, sans recette ni bloc.
    pub fn scene(&self) -> Scene {
        Scene::new(ConcreteFacts::default())
    }

    /// Une scène portant explicitement `facts`.
    pub fn scene_with(&self, facts: ConcreteFacts) -> Scene {
        Scene::new(facts)
    }

    /// Une scène construite depuis `world` — les faits que [`WorldFacts`] porte
    /// déjà, et [`ConcreteFacts::default`] pour le reste.
    ///
    /// C'est le site de tick de `JobAi` (`src/ai/worker.rs`, branche concrete) qui
    /// l'appelle : avant lui, la machine tournait sur `scene()` seule, donc sur une
    /// scène vide. Ce que `WorldFacts` ne porte pas — les positions d'eau de la
    /// hutte, la recette, le contenu des emplacements — reste au défaut et est
    /// nommé dans `.bureau/questions.md` ; voir [`ConcreteFacts::from_world`].
    pub fn scene_from_world(&self, world: &WorldFacts) -> Scene {
        Scene::new(ConcreteFacts::from_world(world))
    }

    /// L'état dans lequel la machine est.
    pub fn state(&self) -> ConcreteState {
        self.machine.state()
    }

    /// La machine, pour un test qui veut lire ses transitions.
    pub fn machine(&self) -> &Machine<ConcreteState, Scene> {
        &self.machine
    }

    /// `AbstractAISkeleton.resetAI` (`:134-138`) : `stateMachine.reset()`.
    pub fn reset(&mut self) {
        self.machine.reset();
    }

    /// Un tick : `TickRateStateMachine.tick` (`:72-106`) sur la table du métier.
    ///
    /// Efface le refus et les écritures du tick précédent, puis rend ce que la machine
    /// a décidé. **Le contrat d'appel** : dans un état traversé, la table du parent
    /// (`crate::ai_build::crafter`) a dû tourner d'abord et sa réponse être déposée par
    /// [`Scene::parent_said`].
    pub fn tick(&mut self, scene: &mut Scene) -> Outcome {
        scene.refusal = None;
        scene.acts.clear();
        let fired = self.machine.tick(scene);
        Outcome {
            state: self.machine.state(),
            fired,
            refusal: scene.refusal,
            acts: core::mem::take(&mut scene.acts),
        }
    }
}
