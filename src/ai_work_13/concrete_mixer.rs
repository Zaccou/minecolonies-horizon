//! La machine du bétonnier : trois états, les règles mesurées sur
//! `EntityAIConcreteMixer.java`, et rien de plus.
//!
//! ## La table
//!
//! | # | État | Règle | Cadence | Java |
//! | ---: | --- | --- | ---: | --- |
//! | 1 | `CRAFT` | `executeCraftingAction` (surcharge) | 10 | `EntityAIConcreteMixer.java:167-180`, cible `AbstractEntityAICrafting.java:169` |
//! | 2 | `CONCRETE_MIXER_PLACING` | `placePowder` | 20 | `EntityAIConcreteMixer.java:48`, corps `:64-97` |
//! | 3 | `CONCRETE_MIXER_HARVESTING` | `harvestConcrete` | 20 | `EntityAIConcreteMixer.java:49`, corps `:104-135` |
//!
//! Les six autres cibles du parent — `IDLE`, `START_WORKING`, `QUERY_ITEMS`,
//! `GET_RECIPE`, `INVENTORY_FULL`, `GATHERING_REQUIRED_MATERIALS` — sont la table
//! d'`AbstractEntityAICrafting.java:160-170`, **déjà portée** par
//! `crate::ai_build::crafter`. Ce fichier n'en réécrit aucune : il déclare ces états
//! comme traversés ([`TRAVERSED`]) et une seule règle de reprise, qui rend la main dès
//! que la table propriétaire a déposé sa réponse
//! (`Scene::parent_answer`).
//!
//! **Pourquoi `CRAFT` est l'état d'entrée.** Java démarre en `INIT`, `crate::ai` le
//! mène en `IDLE`, et la table de l'atelier fait `IDLE → START_WORKING → … → CRAFT`
//! (`AbstractEntityAICrafting.java:164-169`) ; tout cela appartient aux deux tables
//! qui le possèdent. La première ligne que **ce métier** écrit est le corps de
//! `executeCraftingAction` (`:167`), appelé depuis `CRAFT` (`AbstractEntityAICrafting.
//! java:566`) : la machine-ci commence donc là où la surcharge prend la main.
//!
//! **Ce que le vocabulaire de Java appelle « l'état courant ».** `placePowder` et
//! `harvestConcrete` finissent sur `getState()` (`:86`, `:96`, `:115`, `:134`) : la
//! machine reste dans l'état d'où elle vient, et le port rend cet état-là, jamais un
//! état inventé.

use crate::ai::ENTITY_AI_TICKRATE;
use crate::ai::state::{Action, Machine, Transition};
use crate::ai_build::crafter::{self, CraftState, Execution};

use super::facts::{ConcreteAct, ConcreteFacts, Scene, is_concrete};
use super::{HIT_DELAY, STACKSIZE, TICKS_SECOND};

/// Les états de cette machine : les trois que le métier possède, et les états de la
/// table du parent, traversés.
///
/// `CraftState` vient de `crate::ai_build::crafter` : l'envelopper plutôt que recopier
/// ses sept noms garde une seule source de vérité pour `IDLE`, `START_WORKING`,
/// `QUERY_ITEMS`, `GET_RECIPE`, `CRAFT`, `INVENTORY_FULL` et
/// `GATHERING_REQUIRED_MATERIALS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
// exhaustive: the parent's seven states plus the two targets this job adds
pub enum ConcreteState {
    /// Un état d'`AbstractEntityAICrafting.java:160-170`, tenu par
    /// `crate::ai_build::crafter`. `Base(CraftState::Craft)` est l'entrée de ce
    /// fichier ; les autres sont traversés.
    Base(CraftState),
    /// `CONCRETE_MIXER_PLACING` : poser une poudre au bout du courant (`:48`).
    Placing,
    /// `CONCRETE_MIXER_HARVESTING` : récolter le béton durci (`:49`).
    Harvesting,
}

impl ConcreteState {
    /// Les deux états que le métier ajoute à la table du parent.
    pub const OWN: [ConcreteState; 2] = [ConcreteState::Placing, ConcreteState::Harvesting];

    /// L'identifiant Java, celui que l'historique d'état imprime
    /// (`AbstractEntityAIBasic.java:475`).
    pub fn java_name(self) -> &'static str {
        match self {
            ConcreteState::Base(state) => state.java_name(),
            ConcreteState::Placing => "CONCRETE_MIXER_PLACING",
            ConcreteState::Harvesting => "CONCRETE_MIXER_HARVESTING",
        }
    }

    /// L'état du parent que celui-ci enveloppe, ou `None` pour les deux états neufs.
    pub fn base(self) -> Option<CraftState> {
        match self {
            ConcreteState::Base(state) => Some(state),
            ConcreteState::Placing | ConcreteState::Harvesting => None,
        }
    }
}

impl core::fmt::Display for ConcreteState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.java_name())
    }
}

/// Une cible du métier : son état, son nom de règle, la ligne Java qui l'enregistre et
/// sa cadence.
///
/// Le constructeur de `EntityAIConcreteMixer` (`:44-51`) enregistre exactement deux
/// `AITarget`, et chacun porte sa source dans la constante ci-dessous plutôt que dans
/// une ligne de code anonyme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    /// L'état de la cible.
    pub state: ConcreteState,
    /// Le nom Java de la règle (`this::placePowder`).
    pub rule: &'static str,
    /// `EntityAIConcreteMixer.java:48` ou `:49`, la ligne du constructeur.
    pub java: &'static str,
    /// `TICKS_SECOND` (`Constants.java:21`), la cadence des deux cibles.
    pub tick_rate: u32,
}

/// `new AITarget(CONCRETE_MIXER_PLACING, this::placePowder, TICKS_SECOND)`
/// (`EntityAIConcreteMixer.java:48`).
pub const PLACING_TARGET: Target = Target {
    state: ConcreteState::Placing,
    rule: "placePowder",
    java: "EntityAIConcreteMixer.java:48",
    tick_rate: TICKS_SECOND,
};

/// `new AITarget(CONCRETE_MIXER_HARVESTING, this::harvestConcrete, TICKS_SECOND)`
/// (`EntityAIConcreteMixer.java:49`).
pub const HARVESTING_TARGET: Target = Target {
    state: ConcreteState::Harvesting,
    rule: "harvestConcrete",
    java: "EntityAIConcreteMixer.java:49",
    tick_rate: TICKS_SECOND,
};

/// Les états du parent que cette machine traverse : elle y laisse la table
/// propriétaire décider et rend la main dès que la réponse est déposée.
///
/// `CraftState::Craft` n'y est pas : c'est l'état d'entrée, il a sa règle propre.
pub const TRAVERSED: [CraftState; 6] = [
    CraftState::Idle,
    CraftState::StartWorking,
    CraftState::QueryItems,
    CraftState::GetRecipe,
    CraftState::InventoryFull,
    CraftState::GatheringRequiredMaterials,
];

/// Pourquoi un tick n'a pas avancé, nommé.
///
/// Java n'a pas ce type : il `return START_WORKING` ou `return getState()`, et la
/// raison reste dans la branche prise. Chaque variante cite la ligne du `return`
/// qu'elle représente.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: one variant per "cannot go further" branch of the three rules
pub enum Refusal {
    /// `building.getBlockToPlace() == null` (`:67-70`).
    NoBlockToPlace,
    /// `getSlotWithPowder() == -1` et la hutte n'a pas de poudre (`:73`, `:81`).
    NoPowder,
    /// `!walkToWorkPos(pos)` (`:84-87`, `:113-116`).
    Walking,
    /// `building.getBlockToMine() == null` (`:107-111`).
    NoBlockToMine,
    /// `mineBlock(posToMine)` a échoué (`:119`) : la machine reste.
    NotMined,
    /// `currentRecipeStorage == null` (`:169-172`).
    NoRecipe,
}

/// `getSlotWithPowder` (`:143-158`).
///
/// Avec une requête et une recette, seule la poudre **de la recette** compte : si
/// l'entrée de la recette n'est pas une poudre, Java rend `-1` sans regarder
/// l'inventaire (`:148-152`). Sans recette, n'importe quelle poudre fait l'affaire
/// (`:156`).
pub fn get_slot_with_powder(facts: &ConcreteFacts) -> Option<u32> {
    if facts.craft.has_request && facts.craft.has_recipe {
        let input = facts.recipe_input?;
        if is_concrete(&input) {
            facts.recipe_powder_slot
        } else {
            None
        }
    } else {
        facts.first_powder_slot
    }
}

/// `performMixingWork` (`:193-202`) : le bloc à miner d'abord, la pose ensuite.
pub fn perform_mixing_work(facts: &ConcreteFacts) -> ConcreteState {
    if facts.block_to_mine.is_some() {
        ConcreteState::Harvesting // :195-198
    } else {
        ConcreteState::Placing // :201
    }
}

/// `AbstractEntityAICrafting.getActionsDoneUntilDumping` (`:724-727`) : `1` pour
/// chaque crafter, la valeur que `crate::ai_build::crafter::decide` lit déjà
/// (`:284-288`).
pub const PARENT_ACTIONS_DONE_UNTIL_DUMPING: u32 = 1;

/// `getActionsDoneUntilDumping` (`EntityAIConcreteMixer.java:183-186`) : en récolte,
/// le maximum de béton posé ; partout ailleurs, la valeur du parent.
pub fn actions_done_until_dumping(state: ConcreteState, facts: &ConcreteFacts) -> u32 {
    if state == ConcreteState::Harvesting {
        facts.max_concrete_placed
    } else {
        PARENT_ACTIONS_DONE_UNTIL_DUMPING
    }
}

/// `placePowder` (`:64-97`), branche par branche.
pub fn place_powder(scene: &mut Scene) -> Option<ConcreteState> {
    // :66-70 — pas de bloc à poser : la table générale reprend.
    let Some(pos) = scene.facts.block_to_place else {
        scene.refuse(Refusal::NoBlockToPlace);
        return Some(ConcreteState::Base(CraftState::StartWorking));
    };
    // :72-82 — l'emplacement de la poudre, puis les deux sorties du `-1`.
    let Some(slot) = get_slot_with_powder(&scene.facts) else {
        if scene.facts.powder_in_building > 0 {
            // :75-78 — la hutte en a : demander une pile et aller la chercher.
            scene
                .acts
                .push(ConcreteAct::NeedsPowder { count: STACKSIZE });
            scene.memory.need = Some(STACKSIZE);
            return Some(ConcreteState::Base(CraftState::GatheringRequiredMaterials));
        }
        // :81 — nulle part : la table générale reprend.
        scene.refuse(Refusal::NoPowder);
        return Some(ConcreteState::Base(CraftState::StartWorking));
    };
    // :84-87 — `!walkToWorkPos(pos)`: rendre `getState()`, donc rester ici.
    if !scene.facts.at_work_pos {
        scene.memory.walk_to = Some(pos);
        scene.refuse(Refusal::Walking);
        return Some(ConcreteState::Placing);
    }
    scene.memory.walk_to = None;
    // :89-94 — la pile est lue, une unité retirée, et le bloc posé seulement si le
    // retrait a été accepté. L'écriture est une [`ConcreteAct`] pour l'appelant.
    if scene.facts.powder_reduced {
        scene.acts.push(ConcreteAct::PlacedPowder {
            pos,
            slot,
            block: scene.facts.slot_block,
        });
    }
    // :96 — `return getState()`.
    Some(ConcreteState::Placing)
}

/// `harvestConcrete` (`:104-135`), branche par branche.
pub fn harvest_concrete(scene: &mut Scene) -> Option<ConcreteState> {
    // :106-111 — plus de bloc à miner : remettre le compteur d'actions à zéro.
    let Some(pos) = scene.facts.block_to_mine else {
        scene.acts.push(ConcreteAct::ResetActionsDone);
        scene.refuse(Refusal::NoBlockToMine);
        return Some(ConcreteState::Base(CraftState::StartWorking));
    };
    // :113-116 — `!walkToWorkPos(posToMine)` : rester.
    if !scene.facts.at_work_pos {
        scene.memory.walk_to = Some(pos);
        scene.refuse(Refusal::Walking);
        return Some(ConcreteState::Harvesting);
    }
    scene.memory.walk_to = None;
    // :118-119 — l'état du bloc est lu **avant** le minage, et le minage peut échouer.
    let Some(block) = scene.facts.mined_block else {
        scene.refuse(Refusal::NotMined);
        return Some(ConcreteState::Harvesting);
    };
    if !scene.facts.mine_succeeded {
        scene.refuse(Refusal::NotMined);
        return Some(ConcreteState::Harvesting); // :134
    }
    scene.acts.push(ConcreteAct::MinedBlock { pos });
    // :121 — la statistique de l'atelier, une par bloc cassé.
    scene.acts.push(ConcreteAct::CountedCrafted { block });
    // :123-131 — la livraison ne concerne que la sortie de la recette courante.
    if scene.facts.craft.has_request
        && scene.facts.craft.has_recipe
        && scene.facts.primary_output == Some(block)
    {
        scene.acts.push(ConcreteAct::Delivered { block }); // :125
        let to = scene.facts.craft.craft_counter.saturating_add(1); // :126
        scene.acts.push(ConcreteAct::CraftCounterIncremented { to });
        // :127-130 — compteur au maximum **et** la hutte n'a plus de bloc à miner
        // (seconde lecture, `:127`).
        if to >= scene.facts.craft.max_crafting_count && scene.facts.block_to_mine_after.is_none() {
            scene.acts.push(ConcreteAct::Finalized);
            return Some(ConcreteState::Base(CraftState::InventoryFull));
        }
    }
    // :134 — `return getState()`.
    Some(ConcreteState::Harvesting)
}

/// `placePowder` (`:64-97`), adapté à la forme d'une cible.
fn place_action(scene: &mut Scene, _state: ConcreteState) -> Option<ConcreteState> {
    place_powder(scene)
}

/// `harvestConcrete` (`:104-135`), adapté à la forme d'une cible.
fn harvest_action(scene: &mut Scene, _state: ConcreteState) -> Option<ConcreteState> {
    harvest_concrete(scene)
}

/// `executeCraftingAction` (`:167-180`), adapté à la forme d'une cible.
fn execute_action(scene: &mut Scene, _state: ConcreteState) -> Option<ConcreteState> {
    execute_crafting_action(scene)
}

/// `executeCraftingAction` (`:167-180`) : la poudre suit le parent, tout le reste va
/// au mélange.
pub fn execute_crafting_action(scene: &mut Scene) -> Option<ConcreteState> {
    // :169-172 — pas de recette : la table générale reprend.
    if !scene.facts.craft.has_recipe {
        scene.refuse(Refusal::NoRecipe);
        return Some(ConcreteState::Base(CraftState::StartWorking));
    }
    // :173-179 — la sortie de la recette n'est pas une poudre : on ne frappe pas
    // l'établi, on va poser ou récolter.
    if !is_concrete(&scene.facts.recipe_output) {
        return Some(perform_mixing_work(&scene.facts));
    }
    // :176 — `super.executeCraftingAction(toolSlot)`, déjà porté par
    // `crate::ai_build::crafter::execute` ; le port ne recopie que la traduction des
    // quatre sorties en états.
    match crafter::execute(&scene.facts.craft) {
        // `AbstractEntityAICrafting.java:581-589`
        Execution::RecipeFailed => Some(ConcreteState::Base(CraftState::StartWorking)),
        // `AbstractEntityAICrafting.java:609-619`
        Execution::Finalized => Some(ConcreteState::Base(CraftState::InventoryFull)),
        // `AbstractEntityAICrafting.java:621-631`
        Execution::ToolBroke => Some(ConcreteState::Base(CraftState::StartWorking)),
        // `AbstractEntityAICrafting.java:634`
        Execution::Again => Some(ConcreteState::Base(CraftState::GetRecipe)),
    }
}

/// « La table propriétaire vient de déposer sa réponse » (`Scene::parent_answer`).
fn parent_answered(scene: &Scene, _state: ConcreteState) -> bool {
    scene.parent_answer.is_some()
}

/// Reprendre dans l'état que le parent a répondu, et effacer la réponse.
fn resume(scene: &mut Scene, _state: ConcreteState) -> Option<ConcreteState> {
    scene.parent_answer.take().map(ConcreteState::Base)
}

/// Les trois états du métier, puis la reprise des six états traversés.
///
/// `CRAFT` n'est pas traversé : c'est l'entrée, et sa règle est la surcharge.
pub fn register(machine: &mut Machine<ConcreteState, Scene>) {
    // `EntityAIConcreteMixer.java:167-180` — la surcharge de `executeCraftingAction`,
    // dont l'appelant Java est `AbstractEntityAICrafting.java:566`, dans la cible
    // `CRAFT` (`:169`, cadence `HIT_DELAY = 10`).
    machine.add(Transition::target(
        ConcreteState::Base(CraftState::Craft),
        "executeCraftingAction",
        "EntityAIConcreteMixer.java:167-180",
        HIT_DELAY,
        Action::Run(execute_action),
    ));
    // `:48` et `:49` — les deux constantes de cible, chacune avec sa source.
    for target in [PLACING_TARGET, HARVESTING_TARGET] {
        let action: fn(&mut Scene, ConcreteState) -> Option<ConcreteState> = match target.state {
            ConcreteState::Placing => place_action,
            ConcreteState::Harvesting => harvest_action,
            ConcreteState::Base(_) => continue,
        };
        machine.add(Transition::target(
            target.state,
            target.rule,
            target.java,
            target.tick_rate,
            Action::Run(action),
        ));
    }
    // Les six états traversés : une seule règle de reprise, sans condition métier.
    // Elle attend `Scene::parent_answer` ; la table qui possède l'état décide.
    for state in TRAVERSED {
        machine.add(Transition::target_when(
            ConcreteState::Base(state),
            "resumeFromParent",
            "AbstractEntityAICrafting.java:164-169",
            1,
            parent_answered,
            Action::Run(resume),
        ));
    }
}

/// Une machine de bétonnier, à partir de `CRAFT` et à `ENTITY_AI_TICKRATE`
/// (`AbstractEntityCitizen.java:64`).
pub fn ai() -> Machine<ConcreteState, Scene> {
    let mut machine = Machine::new(ConcreteState::Base(CraftState::Craft), ENTITY_AI_TICKRATE);
    register(&mut machine);
    machine
}
