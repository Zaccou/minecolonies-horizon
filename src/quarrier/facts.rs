//! Ce que la carrière a le droit de lire, et ce qu'elle demande d'écrire.
//!
//! Java référence : `core/entity/ai/workers/production/EntityAIQuarrier.java`.
//! `startWorkingAtOwnBuilding` lit `job.findQuarry()` et le module de carrière
//! (`:100-108`) ; `loadRequirements` relit la carrière et son plan (`:134-145`) ;
//! `getShaftPath` lit le nom de schéma, le chemin du blueprint et les tags de la
//! tuile (`:162-196`) ; `structureStep` lit la position de progression (`:264-268`) ;
//! `requestMaterials` lit la hauteur du blueprint et l'état de la demande (`:373-385`) ;
//! `doMining` lit le bloc à miner, les fluides autour et le bloc de remplissage
//! (`:553-598`).
//!
//! **Pourquoi des observations et pas des appels.** Rien ici ne peut lire un bloc,
//! écrire un bloc, miner, déplacer une pile, créer un work order ou marquer une
//! carrière finie : le SDK du port n'expose aucune de ces écritures. L'appelant les
//! fait une fois et inscrit la réponse ; la décision devient une fonction pure de
//! [`QuarrierFacts`], et les scénarios de [`super::tests`] tournent sans monde.
//!
//! **Ce qui est réutilisé au lieu d'être redit.** Le parcours de couche et l'échelle
//! de demande de matériaux sont `crate::blueprint_iterators::layer`
//! ([`next_layer`](crate::blueprint_iterators::next_layer),
//! [`RequestLadder`](crate::blueprint_iterators::RequestLadder)) : [`QuarrierMemory`]
//! en garde l'état, ce fichier n'en recopie aucune règle. Les faits de base du
//! citoyen (position, inventaire, hutte) sont `crate::ai::facts::WorldFacts` et ne
//! sont pas dupliqués ici : seule l'observation qui manque, « suis-je arrivé à la
//! carrière », est un champ.
//!
//! **Absent n'est pas faux.** `quarry: None` est le `null` de `findQuarry()`, pas une
//! carrière finie ; `fill_block: None` est la clé `FILL_BLOCK` absente de la hutte,
//! que Java transformerait en exception (`AbstractEntityAIStructure.java:1152-1155`).

use crate::ai::facts::{Pos, Stage, WorldFacts};
use crate::blueprint_iterators::{RequestLadder, RequestStage};

/// Un bloc, nommé par l'identifiant que le monde lui donne.
///
/// Le port n'a pas de type de bloc (`Block`, `BlockState` sont des classes du jeu) :
/// une observation de bloc est donc une chaîne, et deux blocs sont le même quand les
/// chaînes sont égales — c'est la comparaison de `EntityAIQuarrier.java:354`
/// (`state.getBlock() == info.getBlockInfo().getState().getBlock()`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct BlockKind(pub &'static str);

impl BlockKind {
    /// Le bloc que nomme `name`.
    pub const fn new(name: &'static str) -> BlockKind {
        BlockKind(name)
    }
}

impl core::fmt::Display for BlockKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.0)
    }
}

/// La carrière que le métier a trouvée — `job.findQuarry()` (`:100`, `:134`, `:254`,
/// `:465`).
///
/// Java rend `null` quand aucune hutte de carrière n'a ce citoyen
/// (`JobQuarrier.java:66-84`) ; le port nomme cette absence par
/// `QuarrierFacts::quarry: None`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuarryFacts {
    /// `quarry.getPosition()` (`:142`, `:475`).
    pub position: Pos,
    /// `quarry.getFirstModuleOccurance(QuarryModule.class).isFinished()` (`:108`,
    /// `:135`, `:470`).
    pub finished: bool,
    /// `building.getBuildingLevel()` de la hutte de mineur (`:518`), pas de la carrière.
    pub building_level: u32,
    /// `quarry.getSchematicName()` (`:162`), le repli du chemin de puits.
    pub schematic_name: String,
    /// `quarry.getBlueprintPath()` (`:170`).
    pub blueprint_path: String,
    /// `quarry.getTileEntity() != null` (`:168`) : sans tuile, le repli est le chemin
    /// par défaut, jamais le chemin du blueprint.
    pub has_tile_entity: bool,
    /// Le premier tag de `getPositionedTags().get(BlockPos.ZERO)` (`:184-192`).
    ///
    /// Java fait `break` **à la fin de la première itération**, tag `shaft=` ou non :
    /// seul le premier tag peut nommer un puits.
    pub first_zero_tag: Option<String>,
    /// `quarry.getStructurePack()` (`:142`).
    pub structure_pack: String,
    /// `quarry.getRotation()` (`:142`).
    pub rotation: i32,
}

impl QuarryFacts {
    /// `quarry.getPosition().below(n)` (`:142`, `:475`).
    pub fn below(&self, n: i32) -> Pos {
        Pos::new(self.position.x, self.position.y - n, self.position.z)
    }
}

/// Le work order de puits que la carrière construit (`:141-145`, `:475`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkOrderFacts {
    /// `building.getWorkOrder().isRequested()` (`AbstractEntityAIStructureWithWorkOrder.java:163`).
    /// Une fois vrai, la carrière a tous ses matériaux et passe à la construction.
    pub requested: bool,
    /// `building.getWorkOrder().getLocation()` (`:475`) : la position demandée, à
    /// comparer à `quarry.getPosition().below(2)`.
    pub location: Pos,
}

/// Le résultat de la dernière passe du placeur, tel que `requestMaterials` le lit
/// (`:407`, `:445`) : `BlockPlacementResult.Result.FINISHED` ou non.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
// exhaustif : les deux réponses que la règle distingue
pub enum RequestPass {
    /// La passe n'est pas finie (`LIMIT_REACHED`, `FAIL`, `SUCCESS` partiel) : la
    /// couche et l'étape restent celles de l'échelle (`:417-420`, `:443-446`).
    #[default]
    Running,
    /// `FINISHED` (`:407`, `:445`) : l'échelle avance d'un cran.
    Finished,
}

/// Ce que la carrière a le droit de lire du monde et de sa hutte.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuarrierFacts {
    /// `job.findQuarry()` (`:100`, `:134`).
    pub quarry: Option<QuarryFacts>,
    /// `walkToBuilding(quarry)` a réussi (`:115-119`) : le citoyen est à la carrière.
    pub at_quarry: bool,
    /// `isThereAStructureToBuild()` (`AbstractEntityAIStructure.java:209`, `:1055-1062`) :
    /// le placeur porte un blueprint et le work order existe. C'est la réponse du parent
    /// que `startWorkingAtOwnBuilding` rend telle quelle (`:120-126`), d'où `START_BUILDING`
    /// après un vidage d'inventaire.
    pub has_structure_to_build: bool,
    /// La position de la hutte de mineur — `building.getPosition()` (`:142`), que le
    /// work order réclame.
    pub miner_hut: Pos,
    /// `building.getWorkOrder()` (`:131`, `:475`).
    pub work_order: Option<WorkOrderFacts>,
    /// `blueprint == null` (`:217-225`) ou `!structure.hasBluePrint()` (`:233-238`) :
    /// le work order existe mais son blueprint n'a pas pu être lu.
    pub blueprint_missing: bool,
    /// `getBluePrint().getSizeY()` (`:373`, `:409`, `:500`).
    pub blueprint_height: u16,
    /// `getProgressPos().getA()` (`:264-268`) : la couche sauvegardée.
    pub progress_pos: Option<Pos>,
    /// `getProgressPos().getB()` (`AbstractEntityAIStructure.java:356-358`) : l'étape de
    /// la couche sauvegardée, que la reprise après un minage restaure.
    pub progress_stage: Option<Stage>,
    /// Le placeur a fini l'étape de la couche (`AbstractEntityAIStructure.java:471`).
    pub step_finished: bool,
    /// Le résultat de la passe de demande en cours (`:407`, `:445`).
    pub request_pass: RequestPass,
    /// `building.getSetting(FILL_BLOCK).getValue().getBlock()` (`:596-599`).
    pub fill_block: Option<BlockKind>,
    /// `walkToConstructionSite(blockToMine)` a réussi (`:574-577`, `:657-685`).
    pub at_work_site: bool,
    /// `world.getFluidState(pos)` non vide pour le voisin `pos` du bloc à miner
    /// (`:558-566`).
    pub fluids_around: Vec<Pos>,
    /// `world.getBlockState(blockToMine).getBlock() instanceof AirBlock` (`:568`).
    pub block_to_mine_is_air: bool,
    /// `mineBlock(blockToMine, ...)` a fini (`:579-586`).
    pub mine_done: bool,
    /// `CompatibilityManager.isOre(state)` du bloc miné (`:697`).
    pub block_to_mine_is_ore: bool,
    /// `worker.level.getMinBuildHeight()` (`:304`).
    pub min_build_height: i32,
    /// `result.getBlockResult().getWorldPos().getY()` de la passe `CLEAR` (`:304`),
    /// la borne que le test de bedrock compare.
    pub cleared_y: Option<i32>,
}

impl QuarrierFacts {
    /// `cleared_y <= min_build_height` (`:304`).
    pub fn at_bedrock(&self) -> bool {
        self.cleared_y.is_some_and(|y| y <= self.min_build_height)
    }

    /// La carrière a-t-elle encore du travail ? `false` quand elle est absente ou
    /// finie (`:100-114`, `:465-474`).
    pub fn has_work(&self) -> bool {
        self.quarry.as_ref().is_some_and(|quarry| !quarry.finished)
    }

    /// Les faits de la carrière pour `world` — ce que [`WorldFacts`] porte déjà
    /// (`miner_hut`), et le défaut partout ailleurs.
    ///
    /// Extrait, avec sa source Java :
    ///
    /// - `miner_hut` ← `world.building.position`, `building.getPosition()`
    ///   (`EntityAIQuarrier.java:142`, le `claimedBy` du work order du puits ;
    ///   repli de [`super::dump_building`] quand aucune carrière n'est trouvée).
    ///
    /// Tout le reste reste au défaut, faute de source dans `WorldFacts` — rien
    /// n'est inventé : `quarry` (et `at_quarry`, l'arrivée de `walkToBuilding(quarry)`
    /// `:115-119`) est la hutte extérieure que `job.findQuarry()` cherche parmi les
    /// bâtiments de la colonie (`JobQuarrier.java:66-84`), distincte de la hutte de
    /// mineur que `WorldFacts::building` porte (`citizenData.getWorkBuilding()`) ;
    /// ni son identité, ni sa position, ni `finished`, schéma, pack, rotation ou tags
    /// n'y figurent, et il n'existe pas de variante `JobFacts::Quarrier` — le niveau
    /// de la hutte (`building.level`) n'a donc pas de champ libre, il vivrait dans
    /// `QuarryFacts::building_level` (`:518`), que seule une carrière trouvée porterait.
    /// Même absence pour le work order, le blueprint, la progression et le placeur
    /// (`work_order`, `blueprint_missing`, `blueprint_height`, `progress_pos`,
    /// `progress_stage`, `step_finished`, `request_pass`, `has_structure_to_build`),
    /// pour le réglage `FILL_BLOCK` de la hutte (`fill_block`, `:596-599`, que
    /// `BuildingFacts` ne porte pas), et pour les réponses du minage (`at_work_site`,
    /// `fluids_around`, `block_to_mine_is_air`, `mine_done`, `block_to_mine_is_ore`,
    /// `min_build_height`, `cleared_y`) : elles dépendent du `blockToMine` du placeur
    /// (une mémoire, `:553`), de `walkToConstructionSite` (`:657-685`), du résultat
    /// de `mineBlock` (`:579-586`) et de `level.getMinBuildHeight()` (`:304`), qu'aucun
    /// champ de `WorldFacts` ne porte — `working_at` (`currentWorkingLocation`, posé
    /// dans `mineBlock` après l'arrivée, `AbstractEntityAIInteract.java:303`) n'est pas
    /// ce `blockToMine`-là et aucun producteur ne l'écrit : on ne le confond pas.
    /// Détail dans `.bureau/questions.md`.
    pub fn from_world(world: &WorldFacts) -> QuarrierFacts {
        QuarrierFacts {
            miner_hut: world.building.position,
            ..QuarrierFacts::default()
        }
    }
}

/// Ce que la carrière retient entre deux ticks — **pas** un fait du monde.
///
/// Java garde ces valeurs sur l'AI ou l'itérateur : `building.getWorkOrder()` et la
/// couche de `LayerBlueprintIterator` (`:268`, `:289`, `:500`), `requestLayer` et
/// `requestState` (`:74`, `:373-379`), `blockToMine` (`AbstractEntityAIStructure.java:
/// 128`) et `workFrom` (`:658`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuarrierMemory {
    /// `iterator.getLayer()` (`:289`) : la couche où travaille la carrière, `None`
    /// avant `setStructurePlacer` (`:500`).
    pub layer: Option<i32>,
    /// L'échelle de la demande de matériaux (`:375-379`).
    pub request: Option<RequestLadder>,
    /// `blockToMine` (`:553`, `:570`, `:591`).
    pub block_to_mine: Option<Pos>,
    /// `workFrom` (`:658`) : la position d'où le carrier travaille.
    pub work_from: Option<Pos>,
}

/// La scène d'un tick : les observations, la mémoire de l'AI et les écritures que ce
/// tick demande.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scene {
    /// Ce que le monde et la hutte disent.
    pub facts: QuarrierFacts,
    /// Ce que l'AI retient.
    pub memory: QuarrierMemory,
    /// Les écritures que la décision demande à l'appelant.
    pub acts: Vec<Act>,
    /// Le dernier refus, effacé au début de chaque tick.
    pub refusal: Option<super::states::Refusal>,
}

impl Scene {
    /// Une scène sur `facts`, mémoire vide, aucune écriture.
    pub fn new(facts: QuarrierFacts) -> Scene {
        Scene {
            facts,
            memory: QuarrierMemory::default(),
            acts: Vec::new(),
            refusal: None,
        }
    }
}

/// Une écriture que la carrière demande : Java l'exécute, le port la rend.
///
/// Chaque variante cite la ligne qui l'écrit. L'appelant les applique dans l'ordre ;
/// aucune ne dépend d'une autre.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustif : une variante par écriture des méthodes portées
pub enum Act {
    /// `new WorkOrderMiner(...)` + `setClaimedBy` + `addWorkOrder` + `setWorkOrder`
    /// (`:141-145`).
    AddShaftWorkOrder {
        /// `quarry.getStructurePack()` (`:142`).
        structure_pack: String,
        /// `shaft.getA()` (`:142`), le chemin du blueprint de puits.
        path: String,
        /// `shaft.getB()` (`:142`), le nom du work order.
        name: String,
        /// `quarry.getRotation()` (`:142`).
        rotation: i32,
        /// `quarry.getPosition().below(2)` (`:142`).
        location: Pos,
        /// `building.getPosition()` (`:142`), la hutte qui réclame le work order.
        claimed_by: Pos,
    },
    /// `buildingWorker.resetNeededResources()` (`:371`).
    ResetNeededResources,
    /// `building.getWorkOrder().setIteratorType("default")` (`:363`).
    SetIteratorType,
    /// Une passe de `GET_RES_REQUIREMENTS` sur `(layer, stage)` (`:390-446`), dont le
    /// résultat revient dans `QuarrierFacts::request_pass`.
    RequestMaterials {
        /// `requestLayer` (`:373`, `:413`, `:418`, `:448`).
        layer: i32,
        /// `RequestStage` de l'échelle (`:374`, `:420`, `:447`).
        stage: RequestStage,
    },
    /// `building.getWorkOrder().setRequested(true)` (`AbstractEntityAIStructureWithWorkOrder.java:
    /// 214-215`).
    MarkRequested,
    /// `setBlockFromInventory(pos, getMainFillBlock())` : remplir un fluide voisin
    /// (`:558-566`, `:626-637`).
    FillFluid {
        /// La position du fluide.
        pos: Pos,
        /// Le bloc de remplissage (`:596-599`).
        block: BlockKind,
    },
    /// `worker.swing(MAIN_HAND)` quand `mineBlock` n'a pas fini (`:585`).
    Swing,
    /// Le bloc a été miné ; `ore` dit si `triggerMinedBlock` compte aussi
    /// `ORES_MINED` (`:579-591`, `:693-702`).
    Mined {
        /// La position minée.
        pos: Pos,
        /// `CompatibilityManager.isOre(state)` (`:697`).
        ore: bool,
    },
    /// `getWorkManager().removeWorkOrder(building.getWorkOrder())` (`:483-485`).
    RemoveWorkOrder,
    /// `building.setProgressPos(null, null)` (`:488`).
    ClearProgressPos,
    /// `quarry.getFirstModuleOccurance(QuarryModule.class).setFinished()` (`:643-646`).
    MarkQuarryFinished,
    /// `StatisticsManager.increment(key, day)` (`:206`, `:699`, `:701`).
    IncrementStat {
        /// La clé de statistique : `ITEM_OBTAINED;<descriptionId>`, `ORES_MINED` ou
        /// `BLOCKS_MINED`.
        key: String,
        /// Le montant ajouté.
        amount: u32,
    },
}

/// `onBlockDropReception` (`:201-208`) : une statistique `ITEM_OBTAINED;<id>` par
/// pile reçue, avec son compte.
pub fn block_drop_stats(drops: &[(&str, u32)]) -> Vec<Act> {
    drops
        .iter()
        .map(|(id, count)| Act::IncrementStat {
            key: format!("ITEM_OBTAINED;{id}"),
            amount: *count,
        })
        .collect()
}
