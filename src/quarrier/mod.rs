//! La carrière : descendre un puits couche par couche, du haut vers le bas.
//!
//! Java référence `core/entity/ai/workers/production/EntityAIQuarrier.java` (703
//! lignes), fille d'`AbstractEntityAIStructureWithWorkOrder` (`:61`). Le métier
//! `Job::Quarrier` existe déjà (`src/jobs/job.rs:118`, `"quarrier"`) ; ce module porte
//! sa table, son état et ses tests. Le câblage dans `for_job` n'est **pas** ici.
//!
//! ## Ce que la classe ajoute à la table du parent
//!
//! | Ce qu'elle a | Ligne | Où c'est porté |
//! | --- | --- | --- |
//! | la porte « carrière présente, pas finie » | `:95-127`, `:461-494` | [`start_working`], [`check_cancelled`] |
//! | la création du work order de puits | `:129-158` | [`load_requirements`] |
//! | le chemin du blueprint de puits (tags `shaft=`) | `:160-198` | [`shaft_path`] |
//! | la descente couche par couche | `:286-333` | [`structure_step`], `blueprint_iterators::layer::next_layer` |
//! | la resynchro de couche sur la progression | `:258-273` | [`structure_step`] |
//! | la demande de matériaux `SOLID`/`DECO` | `:355-460` | [`load_requirements`], `RequestLadder` |
//! | les filtres de pose et de dégagement | `:334-355` | [`skip_building`], [`skip_clearing`] |
//! | `doMining` et le remplissage des fluides | `:551-594` | [`do_mining`] |
//! | les compteurs et les statistiques | `:201-208`, `:515-519`, `:601-612`, `:693-702` | [`actions_until_dumping`], [`total_amount`], [`block_drop_stats`] |
//! | la fin de carrière | `:639-648` | [`complete`] |
//!
//! Le reste — `LOAD_STRUCTURE`, `START_BUILDING`, `MINE_BLOCK`, `BUILDING_STEP`,
//! `COMPLETE_BUILD` et la table des dix-sept états de base — est la table du parent
//! (`AbstractEntityAIStructure.java:170-201`), **déjà portée** par `src/ai_build` et
//! `src/ai_gather/miner.rs` (`src/_audit/METIERS.md:98`). Ce module ne la réécrit pas :
//! il enveloppe ses états ([`QuarrierState::Base`]) et lui rend la main.
//!
//! **Le parcours de couche n'est pas réécrit.** [`structure_step`] appelle
//! `blueprint_iterators::layer::next_layer` et `RequestLadder`, qui portent déjà
//! `EntityAIQuarrier.java:289-333` et `:355-450` (`src/blueprint_iterators/RAPPORT.md:
//! 54`). Ce qui manque au parcours est dans `MANQUANT.md`, jamais un second parcours.
//!
//! **Ce que la machine ne fait pas.** Aucun appel au monde : poser ou casser un bloc,
//! remplir un fluide, créer un work order, marquer une carrière finie et écrire une
//! statistique sont des [`facts::Act`] que l'appelant applique. Chaque observation du
//! monde est un champ de [`facts::QuarrierFacts`].
//!
//! **Le rendu client n'est pas porté.** `updateRenderMetaData` (`:521-549`) et ses
//! constantes `RENDER_META_TORCH`/`RENDER_META_STONE` (`:63-64`) ne décident rien : ils
//! choisissent ce que le modèle du citoyen tient dans la main.
//!
//! ```ignore
//! let mut ai = QuarrierAi::new();
//! let mut scene = ai.scene_with(facts);      // quarry = Some(...), at_quarry = true
//! let outcome = ai.tick(&mut scene);         // START_WORKING -> LOAD_STRUCTURE
//! assert_eq!(outcome.goal(), QuarrierState::Base(WorkerState::LoadStructure));
//! ```

pub mod facts;
pub mod states;

#[cfg(test)]
mod tests;

use core::fmt;

use crate::ai::Stage;
use crate::ai::facts::{Pos, WorldFacts};
use crate::ai::state::{
    Action, Blocking, ENTITY_AI_TICKRATE, Fired, Machine, Transition, WorkerState,
};
use crate::ai::worker::STANDARD_DELAY;
use crate::blueprint_iterators::{LayerTurn, RequestLadder, next_layer};
use crate::jobs::job::Job;

pub use facts::{
    Act, BlockKind, QuarrierFacts, QuarrierMemory, QuarryFacts, RequestPass, Scene, WorkOrderFacts,
    block_drop_stats,
};
pub use states::{QuarrierState, Refusal, stage_state};

/// La clé de métier : `Job::Quarrier` (`src/jobs/job.rs:118`), `"quarrier"`, et la
/// classe Java qui l'implémente (`EntityAIQuarrier.java:61`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Trade;

impl Trade {
    /// `Job::Quarrier` (`src/jobs/job.rs:118`).
    pub const JOB: Job = Job::Quarrier;
    /// Le nom du métier dans la colonie : `"quarrier"` (`JobQuarrier.java`, `:24`).
    pub const NAME: &'static str = "quarrier";
    /// La classe Java : `EntityAIQuarrier` (`:61`).
    pub const CLASS: &'static str = "EntityAIQuarrier";

    /// La première ligne que ce module écrit : le parent mène `IDLE` à
    /// `START_WORKING` (`AbstractEntityAIStructure.java:186`), la carrière commence là.
    pub const fn entry() -> QuarrierState {
        QuarrierState::Base(WorkerState::StartWorking)
    }
}

/// `EntityAIQuarrier.MAX_BLOCKS_MINED` (`:69`) : une carrière retourne à la hutte
/// après `niveau × 128` blocs.
pub const MAX_BLOCKS_MINED: u32 = 128;

/// `Constants.TICKS_SECOND` (`api/util/constant/Constants.java:21`), la cadence de
/// `START_WORKING` (`AbstractEntityAIStructure.java:190`).
pub const TICKS_SECOND: u32 = 20;

/// La cadence de `LOAD_STRUCTURE` (`AbstractEntityAIStructure.java:174`).
pub const LOAD_DELAY: u32 = 5;

/// La cadence de `MINE_BLOCK` et de `doMining` (`AbstractEntityAIStructure.java:182`).
pub const MINE_DELAY: u32 = 10;

/// L'identifiant de l'itérateur que la demande impose :
/// `building.getWorkOrder().setIteratorType("default")` (`EntityAIQuarrier.java:363`).
pub const ITERATOR_TYPE: &str = "default";

/// `walkToRandomPosAround(worker, currentBlock, 5, 1.0)` (`:661`) : la portée du
/// déplacement autour du bloc.
pub const WORK_RANGE: i32 = 5;

/// `BlockPosUtil.getDistance(...) <= 5 + 5` (`:668`, `:678`) : au-delà, la carrière
/// revient à `workFrom`.
pub const WORK_FROM_RANGE: i32 = 5;

/// Un chemin de blueprint de puits — `getShaftPath` (`:160-198`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShaftPath {
    /// `Tuple.getA()` (`:142`, `:196`) : le chemin du blueprint.
    pub path: String,
    /// `Tuple.getB()` (`:142`, `:199`) : le nom du work order, le fichier sans
    /// `.blueprint`.
    pub name: String,
}

/// `getShaftPath` (`EntityAIQuarrier.java:160-198`) : où est le blueprint du puits.
///
/// Quatre règles, dans l'ordre de Java :
///
/// 1. le repli est `infrastructure/mineshafts/<schematic>shaft1.blueprint` (`:162`) ;
/// 2. sans tuile, on n'en sort pas (`:168`) ;
/// 3. avec une tuile, le chemin du blueprint remplace `1.blueprint` par
///    `shaft1.blueprint`, sinon `.blueprint` par `shaft.blueprint` (`:170-179`) ;
/// 4. le **premier** tag de la position zéro peut nommer le puits : `shaft=x/y` prend
///    le chemin tel quel, `shaft=x` le place à côté du blueprint de la hutte
///    (`:182-194`) ; `.blueprint` est ajouté s'il manque (`:195-198`).
pub fn shaft_path(quarry: &QuarryFacts) -> ShaftPath {
    // :162
    let mut path = format!(
        "infrastructure/mineshafts/{}shaft1.blueprint",
        quarry.schematic_name
    );
    if quarry.has_tile_entity {
        // :170-171
        path = quarry
            .blueprint_path
            .replace('\\', "/")
            .replace("1.blueprint", "shaft1.blueprint");
        if !path.ends_with("shaft1.blueprint") {
            // :172-176
            path = path.replace(".blueprint", "shaft.blueprint");
        }
        // :182-194 — Java `break`s after the first tag whether it matched or not.
        if let Some(shaft) = quarry
            .first_zero_tag
            .as_deref()
            .and_then(|tag| tag.strip_prefix("shaft="))
        {
            if shaft.contains('/') {
                // :188
                path = shaft.to_string();
            } else {
                // :192
                let prefix = path.rfind('/').map_or("", |slash| &path[..=slash]);
                path = format!("{prefix}{shaft}");
            }
        }
        if !path.ends_with(".blueprint") {
            // :195-198
            path.push_str(".blueprint");
        }
    }
    // :199
    let name = path
        .rsplit('/')
        .next()
        .unwrap_or(path.as_str())
        .replace(".blueprint", "");
    ShaftPath { path, name }
}

/// `setStructurePlacer` (`:495-502`) : la carrière part de la couche du **haut**,
/// `sizeY - 1`.
pub fn initial_layer(height: u16) -> i32 {
    i32::from(height) - 1
}

/// `getActionsDoneUntilDumping` (`:515-519`) : `building.getBuildingLevel() *
/// MAX_BLOCKS_MINED`.
pub fn actions_until_dumping(building_level: u32) -> u32 {
    building_level.saturating_mul(MAX_BLOCKS_MINED)
}

/// `getTotalAmount` (`:601-612`) : jamais moins d'une demi-pile.
///
/// `super_amount` est le compte que `super.getTotalAmount(stack)` rend ; Java garde le
/// plus grand des deux.
pub fn total_amount(super_amount: u32, max_stack_size: u32) -> u32 {
    super_amount.max(max_stack_size / 2)
}

/// `walkToConstructionSite` (`:657-685`) : `BlockPosUtil.getDistance(...) <= 5 + 5`.
///
/// Java compare `<=` (`:668`, `:678`), pas `<` comme `Pos::is_living_at_site` : le
/// port garde la comparaison de la règle.
pub fn within_work_range(here: Pos, block: Pos) -> bool {
    let range = i64::from(WORK_RANGE + WORK_FROM_RANGE);
    here.dist_sqr(block) <= range * range
}

/// Les six voisins de `block`, dans l'ordre de `Direction.values()`
/// (`:556-558`) : `doMining` remplit chaque voisin fluide.
pub fn neighbours(block: Pos) -> [Pos; 6] {
    [
        Pos::new(block.x, block.y - 1, block.z),
        Pos::new(block.x, block.y + 1, block.z),
        Pos::new(block.x, block.y, block.z - 1),
        Pos::new(block.x, block.y, block.z + 1),
        Pos::new(block.x - 1, block.y, block.z),
        Pos::new(block.x + 1, block.y, block.z),
    ]
}

/// `getPosToWorkAt` (`:275-284`) : la position de progression remise dans le monde.
///
/// `progress` est `getProgressPos().getA()`, `origin` le coin du blueprint dans le
/// monde (ce que `getProgressPosInWorld` ajoute) ; `None` est le `NULL_POS` de Java.
pub fn work_at(progress: Option<Pos>, origin: Pos) -> Option<Pos> {
    progress.map(|at| Pos::new(origin.x + at.x, origin.y + at.y, origin.z + at.z))
}

/// `getBuildingToDump` (`:251-256`) : la carrière quand elle existe, la hutte de mineur
/// sinon.
pub fn dump_building(facts: &QuarrierFacts) -> Pos {
    facts
        .quarry
        .as_ref()
        .map_or(facts.miner_hut, |quarry| quarry.position)
}

/// Une cellule vue par les deux filtres de la carrière.
///
/// Le plan est lu une fois par cellule : `info.getBlockInfo().getState()`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CellFacts {
    /// `BlockUtils.isAnySolid(info state)` (`:338`).
    pub blueprint_any_solid: bool,
    /// `isDecoItem(info state.getBlock())` (`:339`).
    pub blueprint_deco_item: bool,
    /// `DONT_TOUCH_PREDICATE.test(...)` (`:340`).
    pub dont_touch: bool,
    /// Le plan dit `ModBlocks.blockFluidSubstitution` (`AbstractEntityAIStructure.java:638`).
    pub blueprint_fluid_substitution: bool,
    /// `handler.getWorld().getBlockState(pos).getBlock() instanceof AirBlock`
    /// (`AbstractEntityAIStructure.java:646`, `state.isAir()`).
    pub world_is_air: bool,
    /// `state.getBlock() instanceof IBuilderUndestroyable`
    /// (`AbstractEntityAIStructure.java:644`).
    pub world_undestroyable: bool,
    /// `state.getBlock() == Blocks.BEDROCK` (`AbstractEntityAIStructure.java:645`).
    pub world_bedrock: bool,
    /// `!state.getFluidState().isEmpty()` (`AbstractEntityAIStructure.java:647`).
    pub world_fluid: bool,
    /// `state.getBlock() == info...getState().getBlock()` (`:354`).
    pub world_same_block: bool,
}

/// `skipBuilding` (`:334-341`) : seuls les blocs pleins du plan sont posés.
pub fn skip_building(cell: &CellFacts) -> bool {
    !cell.blueprint_any_solid || cell.blueprint_deco_item || cell.dont_touch
}

/// `skipClearing` (`:343-355`) : on ne dégage ni le bloc de substitution de fluide, ni
/// l'indestructible, ni le bedrock, ni l'air, ni un fluide — et on saute le bloc quand
/// le monde porte déjà **le même bloc** que le plan, même avec un état différent
/// (clôtures et murs qui se connectent aux blocs pas encore minés).
pub fn skip_clearing(cell: &CellFacts) -> bool {
    let parent = cell.blueprint_fluid_substitution
        || cell.world_undestroyable
        || cell.world_bedrock
        || cell.world_is_air
        || cell.world_fluid;
    parent || cell.world_same_block
}

/// Ce qu'un tick de la carrière a décidé.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// L'état de la machine après ce tick : le but en vigueur.
    pub state: QuarrierState,
    /// La transition qui a tiré, si une a tiré.
    pub fired: Option<Fired<QuarrierState>>,
    /// Le refus enregistré pendant ce tick.
    pub refusal: Option<Refusal>,
    /// Les écritures que la décision demande à l'appelant.
    pub acts: Vec<Act>,
}

impl Outcome {
    /// Le but en vigueur.
    pub fn goal(&self) -> QuarrierState {
        self.state
    }

    /// Pourquoi rien n'a avancé, si le tick a noté une raison.
    pub fn why_not(&self) -> Option<Refusal> {
        self.refusal
    }

    /// Ce que ce tick demande d'écrire au monde.
    pub fn acted(&self) -> &[Act] {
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

    /// La ligne Java de la règle qui a tiré, pour un journal.
    pub fn why(&self) -> Option<&'static str> {
        self.fired.map(|fired| fired.java)
    }
}

/// L'IA d'une carrière : sa machine et rien d'autre.
///
/// Les faits et la mémoire vivent dans [`Scene`], que l'appelant possède : un test
/// remplit une scène, la fait tourner, et relit les deux.
pub struct QuarrierAi {
    machine: Machine<QuarrierState, Scene>,
}

impl fmt::Debug for QuarrierAi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("QuarrierAi")
            .field("machine", &self.machine)
            .finish()
    }
}

impl Default for QuarrierAi {
    fn default() -> Self {
        QuarrierAi::new()
    }
}

impl QuarrierAi {
    /// L'IA à partir de `START_WORKING`, à `ENTITY_AI_TICKRATE`
    /// (`AbstractEntityCitizen.java:64`) : Java démarre en `INIT` et `crate::ai` le mène
    /// à `IDLE`, que la table du parent envoie à `START_WORKING` (`:186`).
    pub fn new() -> QuarrierAi {
        QuarrierAi { machine: ai() }
    }

    /// Une scène vide : aucune carrière, aucune couche.
    pub fn scene(&self) -> Scene {
        Scene::default()
    }

    /// Une scène portant explicitement `facts`.
    pub fn scene_with(&self, facts: QuarrierFacts) -> Scene {
        Scene::new(facts)
    }

    /// Une scène construite depuis `world` — la hutte de mineur que [`WorldFacts`]
    /// porte déjà, et [`QuarrierFacts::default`] pour le reste.
    ///
    /// C'est le site de tick de `JobAi` (`src/ai/worker.rs`, branche quarrier) qui
    /// l'appelle : avant lui, la machine tournait sur `scene()` seule, donc sur une
    /// `Scene::default()`. Ce que `WorldFacts` ne porte pas — la carrière elle-même,
    /// le work order du puits, le bloc à miner — reste au défaut et est nommé dans
    /// `.bureau/questions.md` ; voir [`QuarrierFacts::from_world`].
    pub fn scene_from_world(&self, world: &WorldFacts) -> Scene {
        Scene::new(QuarrierFacts::from_world(world))
    }

    /// L'état dans lequel la machine est.
    pub fn state(&self) -> QuarrierState {
        self.machine.state()
    }

    /// La machine, pour un test qui veut lire ses transitions.
    pub fn machine(&self) -> &Machine<QuarrierState, Scene> {
        &self.machine
    }

    /// Le dernier piège, si un tick est tombé dedans
    /// (`BasicStateMachine.java:220-228`).
    pub fn missing(&self) -> Option<crate::ai::state::MissingTransition<QuarrierState>> {
        self.machine.missing()
    }

    /// `AbstractAISkeleton.resetAI` (`:134-138`) : `stateMachine.reset()`.
    pub fn reset(&mut self) {
        self.machine.reset();
    }

    /// Un tick : `TickRateStateMachine.tick` (`:72-106`) sur la table de la carrière.
    ///
    /// Efface le refus et les écritures du tick précédent, puis rend ce que la machine
    /// a décidé. **Le contrat d'appel** : dans un état de couche, l'étape du parent
    /// (`crate::ai_build`) a dû tourner d'abord et sa réponse être déposée dans
    /// `QuarrierFacts::step_finished`.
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

/// `checkIfCanceled` (`AbstractEntityAIStructure.java:170` : `AIEventTarget(
/// STATE_BLOCKING, this::checkIfCanceled, IDLE, 1)`, corps
/// `EntityAIQuarrier.java:461-494`).
///
/// Trois raisons d'annuler : plus de carrière (`:465-469`), carrière finie
/// (`:470-474`), work order qui ne porte plus sur `position.below(2)` (`:475-486`).
/// L'annulation retire le work order (`:483-485`), efface la progression (`:488`) et
/// `blockToMine` (`:487`), puis rend `IDLE`.
fn check_cancelled(scene: &mut Scene, _from: QuarrierState) -> Option<QuarrierState> {
    let reason = match scene.facts.quarry.as_ref() {
        None => Refusal::NoQuarry,
        Some(quarry) if quarry.finished => Refusal::QuarryFinished,
        Some(quarry) => match &scene.facts.work_order {
            Some(order) if order.location != quarry.below(2) => Refusal::ShaftMoved,
            _ => return None,
        },
    };
    scene.refusal = Some(reason);
    if scene.facts.work_order.is_some() {
        // :483-485
        scene.acts.push(Act::RemoveWorkOrder);
    }
    // :487-490
    scene.acts.push(Act::ClearProgressPos);
    scene.memory.layer = None;
    scene.memory.request = None;
    scene.memory.block_to_mine = None;
    Some(QuarrierState::Base(WorkerState::Idle))
}

/// `startWorkingAtOwnBuilding` (`EntityAIQuarrier.java:95-127`).
fn start_working(scene: &mut Scene, _from: QuarrierState) -> Option<QuarrierState> {
    // :100-105 — pas de carrière : le citoyen y va et le joueur est prévenu.
    let Some(quarry) = scene.facts.quarry.as_ref() else {
        scene.refusal = Some(Refusal::NoQuarry);
        return Some(QuarrierState::Base(WorkerState::Idle));
    };
    // :107-114
    if quarry.finished {
        scene.refusal = Some(Refusal::QuarryFinished);
        return Some(QuarrierState::Base(WorkerState::Idle));
    }
    // :115-119
    if !scene.facts.at_quarry {
        scene.refusal = Some(Refusal::NotAtQuarry);
        return Some(QuarrierState::Base(WorkerState::StartWorking));
    }
    // :120-126 — la réponse du parent (`AbstractEntityAIStructure.java:207-213`) est
    // rendue telle quelle : `START_BUILDING` dès qu'un blueprint et un work order sont
    // chargés, sinon `IDLE`, que la carrière mappe vers `LOAD_STRUCTURE`.
    if scene.facts.has_structure_to_build {
        return Some(QuarrierState::Base(WorkerState::StartBuilding));
    }
    Some(QuarrierState::Base(WorkerState::LoadStructure))
}

/// `startBuilding` (`AbstractEntityAIStructure.java:292-299`), atteint par la reprise
/// après un vidage d'inventaire (`EntityAIQuarrier.java:120-126`) : le placeur garde
/// son blueprint, donc on reprend `BUILDING_STEP` sur la couche et l'étape sauvegardées
/// au lieu de repasser par `loadRequirements`.
fn start_building(scene: &mut Scene, _from: QuarrierState) -> Option<QuarrierState> {
    // :294-297 — plus de structure chargée : le parent redemande le blueprint.
    if !scene.facts.has_structure_to_build {
        return Some(QuarrierState::Base(WorkerState::LoadStructure));
    }
    // :299 — `BUILDING_STEP` ; `structureStep` relit `getProgressPos()`
    // (`EntityAIQuarrier.java:258-273`), donc la couche n'est pas remise au sommet.
    Some(stage_state(
        scene.facts.progress_stage.unwrap_or(Stage::BuildSolid),
    ))
}

/// `loadRequirements` (`:129-158`) puis la demande de matériaux
/// (`requestMaterials`, `:355-460`).
fn load_requirements(scene: &mut Scene, _from: QuarrierState) -> Option<QuarrierState> {
    // :134-138
    let Some(quarry) = scene.facts.quarry.as_ref() else {
        scene.refusal = Some(Refusal::NoQuarry);
        return Some(QuarrierState::Base(WorkerState::Idle));
    };
    if quarry.finished {
        scene.refusal = Some(Refusal::QuarryFinished);
        return Some(QuarrierState::Base(WorkerState::Idle));
    }
    if scene.facts.work_order.is_none() {
        // :140-145 — le work order du puits, réclamé par la hutte de mineur.
        let shaft = shaft_path(quarry);
        let act = Act::AddShaftWorkOrder {
            structure_pack: quarry.structure_pack.clone(),
            path: shaft.path,
            name: shaft.name,
            rotation: quarry.rotation,
            location: quarry.below(2),
            claimed_by: scene.facts.miner_hut,
        };
        scene.acts.push(act);
        return Some(QuarrierState::Base(WorkerState::LoadStructure));
    }
    // `:217-225`, `:233-238` — blueprint absent : Java annule le chargement, retire le
    // work order (`AbstractEntityAIStructureWithWorkOrder.java:540-544`) et reste sur
    // place ; le refus nomme la raison.
    if scene.facts.blueprint_missing {
        scene.refusal = Some(Refusal::NoBlueprint);
        scene.acts.push(Act::RemoveWorkOrder);
        return Some(QuarrierState::Base(WorkerState::LoadStructure));
    }
    // :373 — `requestLayer = sizeY - 1`, donc une hauteur nulle n'a pas de couche.
    let height = scene.facts.blueprint_height;
    if height == 0 {
        scene.refusal = Some(Refusal::EmptyBlueprint);
        return Some(QuarrierState::Base(WorkerState::LoadStructure));
    }
    // `AbstractEntityAIStructureWithWorkOrder.java:163-165` : dès que le work order
    // est demandé, le parent appelle `afterStructureLoading()`. La carrière surcharge
    // cette méthode (`EntityAIQuarrier.java:614-619`) et rend `BUILDING_STEP`, donc
    // cette entrée ne passe pas par `START_BUILDING` ; celui-ci n'arrive que par la
    // reprise de `startWorkingAtOwnBuilding` (`start_building`).
    if scene
        .facts
        .work_order
        .as_ref()
        .is_some_and(|order| order.requested)
    {
        scene.memory.layer = Some(initial_layer(height)); // :500
        scene.memory.request = None;
        return Some(QuarrierState::BuildSolid);
    }
    // :357-460 — l'échelle de demande.
    if scene.memory.request.is_none() {
        scene.memory.request = Some(RequestLadder::new(height)); // :373-375
        scene.acts.push(Act::ResetNeededResources); // :371
        scene.acts.push(Act::SetIteratorType); // :363
    }
    if scene.facts.request_pass == RequestPass::Finished {
        // :407-455 — la passe a fini : l'échelle avance, l'appel suivant teste `done`.
        if let Some(ladder) = scene.memory.request.as_mut() {
            ladder.pass_finished();
        }
        scene.facts.request_pass = RequestPass::Running;
        return Some(QuarrierState::Base(WorkerState::LoadStructure));
    }
    let Some(ladder) = scene.memory.request.as_ref() else {
        scene.refusal = Some(Refusal::NoLayer);
        return Some(QuarrierState::Base(WorkerState::LoadStructure));
    };
    if ladder.done() {
        // :382-387 — tout a été vu : le parent marque le work order demandé
        // (`AbstractEntityAIStructureWithWorkOrder.java:214-215`).
        scene.acts.push(Act::MarkRequested);
        return Some(QuarrierState::Base(WorkerState::LoadStructure));
    }
    // :390-446 — une passe sur la couche et l'étape de l'échelle.
    let layer = ladder.layer();
    let stage = ladder.stage();
    scene.acts.push(Act::RequestMaterials { layer, stage });
    Some(QuarrierState::Base(WorkerState::LoadStructure))
}

/// `structureStep` (`EntityAIQuarrier.java:258-273`) et `goToNextStage`
/// (`:286-333`), pour les trois étapes de couche.
fn structure_step(scene: &mut Scene, from: QuarrierState) -> Option<QuarrierState> {
    // :258-273 — l'itérateur est remis sur le `y` de la progression sauvegardée.
    if let Some(progress) = scene.facts.progress_pos {
        scene.memory.layer = Some(progress.y);
    }
    if !scene.facts.step_finished {
        // L'étape elle-même est `crate::ai_build`'s (parent `:334-535`) : la machine
        // attend sa réponse.
        return Some(from);
    }
    let Some(layer) = scene.memory.layer else {
        // :289, :500 — `setStructurePlacer` n'a pas encore posé de couche.
        scene.refusal = Some(Refusal::NoLayer);
        return Some(from);
    };
    let height = scene.facts.blueprint_height;
    let at_bedrock = scene.facts.at_bedrock(); // :304
    // L'étape est celle du placeur **après** `super.goToNextStage` (`:310-316`).
    let (stage_after, had_next_stage, next_state) = match from {
        QuarrierState::BuildSolid => (Stage::Decorate, true, QuarrierState::Decorate),
        QuarrierState::Decorate => (Stage::Clear, true, QuarrierState::Clear),
        // :294-302 — plus d'étape après `CLEAR` : on descend d'une couche et on repart
        // en `BUILD_SOLID`.
        QuarrierState::Clear => (Stage::Clear, false, QuarrierState::BuildSolid),
        _ => return None,
    };
    match next_layer(layer, height, had_next_stage, at_bedrock, stage_after) {
        Err(refusal) => {
            scene.refusal = Some(quarrier_layer_refusal(refusal));
            Some(from)
        }
        // :294-299 et :304-309
        Ok(LayerTurn::Finished) => Some(QuarrierState::Complete),
        // :300, :328
        Ok(LayerTurn::To(next)) => {
            scene.memory.layer = Some(next);
            Some(next_state)
        }
        // :317-324 — la décoration de la couche du haut n'existe pas : on passe
        // directement au dégagement de la couche courante.
        Ok(LayerTurn::SkipDecoration) => Some(QuarrierState::Clear),
    }
}

/// La seule variante que `next_layer` rend en erreur est `LayerOutOfRange`
/// (`src/blueprint_iterators/layer.rs:339-345`, `:380-385`) ; l'autre est nommée pour
/// que le `match` reste exhaustif.
fn quarrier_layer_refusal(refusal: crate::blueprint_iterators::Refusal) -> Refusal {
    match refusal {
        crate::blueprint_iterators::Refusal::LayerOutOfRange { layer, height } => {
            Refusal::LayerOutOfRange { layer, height }
        }
        _ => Refusal::EmptyBlueprint,
    }
}

/// `doMining` (`:551-594`), avec `triggerMinedBlock` (`:693-702`) pour les
/// statistiques.
fn do_mining(scene: &mut Scene, _from: QuarrierState) -> Option<QuarrierState> {
    // :590 — `return BUILDING_STEP` ; l'étape est celle de la progression sauvegardée.
    let resume = stage_state(scene.facts.progress_stage.unwrap_or(Stage::BuildSolid));
    let Some(target) = scene.memory.block_to_mine else {
        // :553-556
        return Some(resume);
    };
    // :558-566 — chaque voisin fluide est rempli avec le bloc de remplissage ; Java ne
    // lit `FILL_BLOCK` que dans cette boucle (`:596-599`), donc sans voisin fluide le
    // réglage n'est jamais demandé.
    if !scene.facts.fluids_around.is_empty() {
        let Some(fill) = scene.facts.fill_block else {
            // :596-599 — `getSetting(FILL_BLOCK).getValue()` lèverait côté Java.
            scene.refusal = Some(Refusal::NoFillBlock);
            return Some(QuarrierState::Base(WorkerState::MineBlock));
        };
        for pos in &scene.facts.fluids_around {
            scene.acts.push(Act::FillFluid {
                pos: *pos,
                block: fill,
            });
        }
    }
    // :568-572 — le bloc n'est plus là : `blockToMine = null`, retour au plan.
    if scene.facts.block_to_mine_is_air {
        scene.memory.block_to_mine = None;
        return Some(resume);
    }
    // :574-577
    if !scene.facts.at_work_site {
        scene.refusal = Some(Refusal::NotAtWorkSite);
        return Some(QuarrierState::Base(WorkerState::MineBlock));
    }
    // :579-586 — `mineBlock` n'a pas fini : la main balance et le tick reste.
    if !scene.facts.mine_done {
        scene.acts.push(Act::Swing);
        scene.refusal = Some(Refusal::MiningIncomplete);
        return Some(QuarrierState::Base(WorkerState::MineBlock));
    }
    // :591
    scene.memory.block_to_mine = None;
    scene.acts.push(Act::Mined {
        pos: target,
        ore: scene.facts.block_to_mine_is_ore,
    });
    // :693-702 — `triggerMinedBlock`, appelé par le parent juste après `mineBlock`.
    if scene.facts.block_to_mine_is_ore {
        scene.acts.push(Act::IncrementStat {
            key: "ORES_MINED".to_string(),
            amount: 1,
        });
    }
    scene.acts.push(Act::IncrementStat {
        key: "BLOCKS_MINED".to_string(),
        amount: 1,
    });
    Some(resume)
}

/// `executeSpecificCompleteActions` (`:639-648`) puis `completeBuild` → `IDLE`
/// (`AbstractEntityAIStructure.java:278-283`).
fn complete(scene: &mut Scene, _from: QuarrierState) -> Option<QuarrierState> {
    if scene.facts.quarry.is_some() {
        // :643-646
        scene.acts.push(Act::MarkQuarryFinished);
    }
    // :282
    Some(QuarrierState::Base(WorkerState::Idle))
}

/// La table de la carrière, telle que le parent la déclare pour ce métier
/// (`AbstractEntityAIStructure.java:170-201`).
pub fn register(machine: &mut Machine<QuarrierState, Scene>) {
    // `new AIEventTarget(STATE_BLOCKING, this::checkIfCanceled, IDLE, 1)` (`:170`).
    machine.add(Transition::event(
        Blocking::StateBlocking,
        "checkIfCanceled",
        "EntityAIQuarrier.java:461-494",
        1,
        Action::Run(check_cancelled),
    ));
    // `new AITarget(IDLE, START_WORKING, 10)` (`:186`).
    machine.add(Transition::goto(
        QuarrierState::Base(WorkerState::Idle),
        QuarrierState::Base(WorkerState::StartWorking),
        "hasWorkToDo",
        "AbstractEntityAIStructure.java:186",
        10,
    ));
    // `new AITarget(START_WORKING, this::startWorkingAtOwnBuilding, TICKS_SECOND)` (`:190`).
    machine.add(Transition::target(
        QuarrierState::Base(WorkerState::StartWorking),
        "startWorkingAtOwnBuilding",
        "EntityAIQuarrier.java:95-127",
        TICKS_SECOND,
        Action::Run(start_working),
    ));
    // `new AITarget(START_BUILDING, this::startBuilding, 1)` (`:178`) : la reprise
    // après un vidage rend `BUILDING_STEP`, sans repasser par `LOAD_STRUCTURE`.
    machine.add(Transition::target(
        QuarrierState::Base(WorkerState::StartBuilding),
        "startBuilding",
        "AbstractEntityAIStructure.java:292-299",
        1,
        Action::Run(start_building),
    ));
    // `new AITarget(LOAD_STRUCTURE, this::loadRequirements, 5)` (`:174`).
    machine.add(Transition::target(
        QuarrierState::Base(WorkerState::LoadStructure),
        "loadRequirements",
        "EntityAIQuarrier.java:129-158",
        LOAD_DELAY,
        Action::Run(load_requirements),
    ));
    // `new AITarget(BUILDING_STEP, this::structureStep, STANDARD_DELAY)` (`:194`) : les
    // trois étapes de couche sont la même méthode, seule la couche change.
    for state in [
        QuarrierState::BuildSolid,
        QuarrierState::Decorate,
        QuarrierState::Clear,
    ] {
        machine.add(Transition::target(
            state,
            "structureStep",
            "EntityAIQuarrier.java:258-333",
            STANDARD_DELAY,
            Action::Run(structure_step),
        ));
    }
    // `new AITarget(MINE_BLOCK, this::doMining, 10)` (`:182`).
    machine.add(Transition::target(
        QuarrierState::Base(WorkerState::MineBlock),
        "doMining",
        "EntityAIQuarrier.java:551-594",
        MINE_DELAY,
        Action::Run(do_mining),
    ));
    // `new AITarget(COMPLETE_BUILD, this::completeBuild, STANDARD_DELAY)` (`:198`).
    machine.add(Transition::target(
        QuarrierState::Complete,
        "completeBuild",
        "EntityAIQuarrier.java:639-648",
        STANDARD_DELAY,
        Action::Run(complete),
    ));
}

/// Une machine de carrière, à partir de `START_WORKING` et à `ENTITY_AI_TICKRATE`
/// (`AbstractEntityCitizen.java:64`).
pub fn ai() -> Machine<QuarrierState, Scene> {
    let mut machine = Machine::new(Trade::entry(), ENTITY_AI_TICKRATE);
    register(&mut machine);
    machine
}

#[cfg(test)]
mod scene_from_world_tests {
    use crate::ai::facts::{Block, WorldFacts};

    use super::*;

    // Hors `tests.rs` : le périmètre du ticket (T-0379) ne couvre que
    // `facts.rs`, `mod.rs` et `src/ai/worker.rs`.

    #[test]
    fn scene_from_world_reads_the_miner_hut_position() {
        // `building.getPosition()` (`EntityAIQuarrier.java:142`) : la hutte de
        // mineur que `WorldFacts` porte est le `claimedBy` du work order du puits.
        let mut world = WorldFacts::new();
        world.building.position = Pos::new(8, 64, 8);
        let scene = QuarrierAi::new().scene_from_world(&world);
        assert_eq!(scene.facts.miner_hut, Pos::new(8, 64, 8));
        assert_eq!(
            QuarrierFacts::from_world(&world).miner_hut,
            Pos::new(8, 64, 8)
        );
    }

    #[test]
    fn scene_from_world_invents_no_quarry_work_order_or_mining_fact() {
        // Ni le niveau de la hutte, ni un bloc d'eau déclaré, ni le
        // `working_at` du citoyen ne créent une carrière, un work order ou un
        // fait de minage : `findQuarry()` (`JobQuarrier.java:66-84`) cherche un
        // autre bâtiment, et le `blockToMine` est une mémoire du placeur
        // (`:553`), pas `currentWorkingLocation` (`:303` de l'interact).
        let mut world = WorldFacts::new();
        world.building.position = Pos::new(8, 64, 8);
        world.building.level = 3;
        world.worker.working_at = Some(Pos::new(1, 60, 1));
        world.blocks.set(Pos::new(1, 60, 2), Block::Water);
        world.blocks.set(Pos::new(1, 60, 1), Block::Solid);
        let facts = QuarrierFacts::from_world(&world);
        assert_eq!(facts.quarry, None);
        assert!(!facts.at_quarry);
        assert!(!facts.has_structure_to_build);
        assert_eq!(facts.work_order, None);
        assert!(!facts.blueprint_missing);
        assert_eq!(facts.blueprint_height, 0);
        assert_eq!(facts.progress_pos, None);
        assert_eq!(facts.progress_stage, None);
        assert!(!facts.step_finished);
        assert_eq!(facts.request_pass, RequestPass::Running);
        assert_eq!(facts.fill_block, None);
        assert!(!facts.at_work_site);
        assert!(facts.fluids_around.is_empty());
        assert!(!facts.block_to_mine_is_air);
        assert!(!facts.mine_done);
        assert!(!facts.block_to_mine_is_ore);
        assert_eq!(facts.min_build_height, 0);
        assert_eq!(facts.cleared_y, None);
    }

    #[test]
    fn a_world_scene_ticks_and_carries_the_miner_hut() {
        // Le site de tick de `JobAi` passe par `scene_from_world` : sans
        // carrière (fait que le monde ne porte pas), `startWorkingAtOwnBuilding`
        // refuse `NoQuarry` (`:100-105`) et rend `IDLE`, et la hutte extraite
        // survit dans la scène tiquée.
        let mut world = WorldFacts::new();
        world.building.position = Pos::new(8, 64, 8);
        let mut ai = QuarrierAi::new();
        let mut scene = ai.scene_from_world(&world);
        let outcome = ai.tick(&mut scene);
        assert_eq!(outcome.goal(), QuarrierState::Base(WorkerState::Idle));
        assert_eq!(outcome.why_not(), Some(Refusal::NoQuarry));
        assert_eq!(scene.facts.miner_hut, Pos::new(8, 64, 8));
    }
}
