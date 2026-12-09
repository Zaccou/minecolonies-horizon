//! Les états de la carrière et les refus qu'elle nomme.
//!
//! Java référence : `api/entity/ai/statemachine/states/AIWorkerState.java` pour les
//! états de base (`IDLE:15`, `INVENTORY_FULL:23`, `START_WORKING:31`, `MINE_BLOCK:43`,
//! `LOAD_STRUCTURE:47`, `BUILDING_STEP:51`, `COMPLETE_BUILD:55`) et
//! `EntityAIQuarrier.java` pour l'étape de couche.
//!
//! **Pourquoi l'étape de couche est un état ici.** Java n'a pas de constante
//! `AIWorkerState` par étape : le quarrier laisse la table de structure au parent et
//! change `BuildingProgressStage` sous `BUILDING_STEP` — les trois étapes de son
//! handler sont `{BUILD_SOLID, DECORATE, CLEAR}` (`EntityAIQuarrier.java:230`). Le
//! port nomme ces trois étapes comme trois états pour que « la descente couche par
//! couche » soit lisible et testable, et [`QuarrierState::base`] rend le
//! `BUILDING_STEP` que la table du parent connaît. Aucun autre état n'est inventé :
//! `crate::ai::state::WorkerState` porte les noms de base.
//!
//! **Pourquoi un refus propre.** Chaque branche qui n'avance pas fait `return IDLE`
//! ou `return getState()` en Java, et la raison reste dans la forme du `if`. Un refus
//! nommé dit *laquelle*, et chaque variante cite la ligne qui la décide.

use core::fmt;

use crate::ai::Stage;
use crate::ai::state::WorkerState;

/// Un état de la carrière : un état de base rendu à `crate::ai`, l'étape d'une couche,
/// ou la fin de la carrière.
///
/// Java référence : `AIWorkerState.java` pour [`QuarrierState::Base`], et
/// `EntityAIQuarrier.java:230` pour les trois étapes de couche.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
// exhaustif : les états de base traversés, les trois étapes de couche et la fin
pub enum QuarrierState {
    /// Un état de `crate::ai::state::WorkerState` — `IDLE`, `START_WORKING`,
    /// `START_BUILDING`, `LOAD_STRUCTURE`, `MINE_BLOCK`.
    Base(WorkerState),
    /// `BUILD_SOLID` de la couche : poser les blocs pleins du plan
    /// (`EntityAIQuarrier.java:230`, `:397-403`).
    BuildSolid,
    /// `DECORATE` de la couche **au-dessus** de celle qu'on vient de poser —
    /// `:313-315`.
    Decorate,
    /// `CLEAR` de la couche **en dessous** — `:315-316`, `:343-355`.
    Clear,
    /// `COMPLETE_BUILD` : la dernière couche est finie ou le bedrock est atteint
    /// (`AbstractEntityAIStructure.java:471-476`), puis la carrière est marquée finie
    /// (`:639-648`).
    Complete,
}

impl QuarrierState {
    /// Les états que la carrière peut prendre, dans l'ordre où un tick les rencontre.
    pub const ALL: [QuarrierState; 9] = [
        QuarrierState::Base(WorkerState::Idle),
        QuarrierState::Base(WorkerState::StartWorking),
        QuarrierState::Base(WorkerState::StartBuilding),
        QuarrierState::Base(WorkerState::LoadStructure),
        QuarrierState::BuildSolid,
        QuarrierState::Decorate,
        QuarrierState::Clear,
        QuarrierState::Base(WorkerState::MineBlock),
        QuarrierState::Complete,
    ];

    /// L'identifiant Java, celui que l'historique d'état imprime
    /// (`AbstractEntityAIBasic.java:475`).
    ///
    /// Les trois étapes de couche n'ont pas de constantes à elles : Java les exécute
    /// sous `BUILDING_STEP`, et c'est ce nom qu'un historique afficherait.
    pub fn java_name(self) -> &'static str {
        match self {
            QuarrierState::Base(state) => state.java_name(),
            QuarrierState::BuildSolid | QuarrierState::Decorate | QuarrierState::Clear => {
                "BUILDING_STEP"
            }
            QuarrierState::Complete => "COMPLETE_BUILD",
        }
    }

    /// Le bloc qui déclare cet état.
    pub fn java_declaration(self) -> &'static str {
        match self {
            QuarrierState::Base(_) => "AIWorkerState.java (see crate::ai::state::WorkerState)",
            QuarrierState::BuildSolid | QuarrierState::Decorate | QuarrierState::Clear => {
                "EntityAIQuarrier.java:230"
            }
            QuarrierState::Complete => "AIWorkerState.java:55",
        }
    }

    /// L'état de la table du parent que celui-ci recouvre, quand il y en a un.
    ///
    /// C'est la jointure entre la table de la carrière et celle de
    /// `AbstractEntityAIStructure` (`src/ai_build`, `src/ai_gather/miner.rs`) : les
    /// trois étapes de couche sont toutes des `BUILDING_STEP` vus par le parent.
    pub fn base(self) -> Option<WorkerState> {
        match self {
            QuarrierState::Base(state) => Some(state),
            QuarrierState::BuildSolid | QuarrierState::Decorate | QuarrierState::Clear => {
                Some(WorkerState::BuildingStep)
            }
            QuarrierState::Complete => Some(WorkerState::CompleteBuild),
        }
    }

    /// L'étape de `BuildingProgressStage` que cet état exécute, pour les trois états de
    /// couche (`EntityAIQuarrier.java:230`).
    pub fn stage(self) -> Option<Stage> {
        match self {
            QuarrierState::BuildSolid => Some(Stage::BuildSolid),
            QuarrierState::Decorate => Some(Stage::Decorate),
            QuarrierState::Clear => Some(Stage::Clear),
            _ => None,
        }
    }
}

impl fmt::Display for QuarrierState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.java_name())
    }
}

/// L'état de la carrière qui exécute une étape de couche donnée.
///
/// Les sept autres `BuildingProgressStage` ne figurent pas dans le handler de la
/// carrière (`EntityAIQuarrier.java:230` : `BUILD_SOLID`, `DECORATE`, `CLEAR`
/// seulement) ; une étape qui n'est pas l'une des trois retombe sur `BUILD_SOLID`,
/// comme Java retombe sur `default` dans le `switch` de `goToNextStage` (`:326-328`).
pub fn stage_state(stage: Stage) -> QuarrierState {
    match stage {
        Stage::Decorate => QuarrierState::Decorate,
        Stage::Clear => QuarrierState::Clear,
        _ => QuarrierState::BuildSolid,
    }
}

/// Pourquoi la carrière n'a pas avancé, nommé.
///
/// Une variante par branche qui rend `IDLE` ou `getState()` sans agir ; la doc cite la
/// ligne du `return`, et [`Refusal::key`] donne la clé de message que l'appelant
/// traduit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustif : un refus par branche de la classe, plus deux refus de port
pub enum Refusal {
    /// `findQuarry() == null` : aucune hutte de carrière n'a ce citoyen (`:100-105`,
    /// `:465-469`).
    NoQuarry,
    /// Le module de carrière est fini (`:107-114`, `:470-474`).
    QuarryFinished,
    /// `walkToBuilding(quarry)` a échoué : le citoyen n'est pas encore arrivé
    /// (`:115-119`).
    NotAtQuarry,
    /// Le work order ne porte plus sur `quarry.getPosition().below(2)` : la hutte de
    /// mineur a été déplacée (`:475-486`).
    ShaftMoved,
    /// Le work order existe mais son blueprint n'a pas pu être chargé — Java annule et
    /// journalise (`:213-225`, `:233-238`).
    NoBlueprint,
    /// Le blueprint a une hauteur nulle : `requestLayer = sizeY - 1` vaudrait `-1` et
    /// `setLayer(-1)` lèverait (`:373`, `LayerBlueprintIterator.java:228`).
    EmptyBlueprint,
    /// `getSetting(FILL_BLOCK)` ne rend aucun bloc ; Java lèverait au `.getValue()`
    /// (`:596-599`, `AbstractEntityAIStructure.java:1152-1155`).
    NoFillBlock,
    /// `walkToConstructionSite` n'a pas réussi : le bloc à miner est à plus de
    /// `5 + 5` blocs (`:574-577`, `:657-685`).
    NotAtWorkSite,
    /// `mineBlock` n'a pas fini : le tick balance la main et reste (`:579-586`).
    MiningIncomplete,
    /// `setStructurePlacer` n'a pas encore posé de couche (`:289`, `:500`).
    NoLayer,
    /// La couche demandée sort du volume : Java indexe `structure[layer]`
    /// (`LayerBlueprintIterator.java:228`) et lève ; le port refuse.
    LayerOutOfRange {
        /// La couche refusée.
        layer: i32,
        /// La hauteur du blueprint.
        height: u16,
    },
}

impl Refusal {
    /// La ligne Java qui décide ce refus.
    pub fn java(self) -> &'static str {
        match self {
            Refusal::NoQuarry => "EntityAIQuarrier.java:100-105",
            Refusal::QuarryFinished => "EntityAIQuarrier.java:107-114",
            Refusal::NotAtQuarry => "EntityAIQuarrier.java:115-119",
            Refusal::ShaftMoved => "EntityAIQuarrier.java:475-486",
            Refusal::NoBlueprint => "EntityAIQuarrier.java:213-225",
            Refusal::EmptyBlueprint => "EntityAIQuarrier.java:373",
            Refusal::NoFillBlock => "EntityAIQuarrier.java:596-599",
            Refusal::NotAtWorkSite => "EntityAIQuarrier.java:656-685",
            Refusal::MiningIncomplete => "EntityAIQuarrier.java:579-586",
            Refusal::NoLayer => "EntityAIQuarrier.java:500",
            Refusal::LayerOutOfRange { .. } => "LayerBlueprintIterator.java:228",
        }
    }

    /// Une clé stable pour un message que le joueur lira, comme
    /// `crate::ai::worker::Refusal::key`.
    pub fn key(self) -> &'static str {
        match self {
            Refusal::NoQuarry => "quarrier.refusal.no_quarry",
            Refusal::QuarryFinished => "quarrier.refusal.quarry_finished",
            Refusal::NotAtQuarry => "quarrier.refusal.not_at_quarry",
            Refusal::ShaftMoved => "quarrier.refusal.shaft_moved",
            Refusal::NoBlueprint => "quarrier.refusal.no_blueprint",
            Refusal::EmptyBlueprint => "quarrier.refusal.empty_blueprint",
            Refusal::NoFillBlock => "quarrier.refusal.no_fill_block",
            Refusal::NotAtWorkSite => "quarrier.refusal.not_at_work_site",
            Refusal::MiningIncomplete => "quarrier.refusal.mining_incomplete",
            Refusal::NoLayer => "quarrier.refusal.no_layer",
            Refusal::LayerOutOfRange { .. } => "quarrier.refusal.layer_out_of_range",
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.key())
    }
}
