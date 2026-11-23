//! Les **treize modules de plantation spécifiques** de MineColonies : le bambou, le
//! cactus, le cacao, la canne à sucre, le varech, l'herbe marine, la pickle de mer, la
//! baie lumineuse, la vigne, la vigne torsadée, la vigne pleureuse, les plantes
//! écarlates et les plantes biscornues.
//!
//! Java référence, un fichier par culture :
//! `core/colony/buildings/workerbuildings/plantation/modules/specific/` — treize
//! classes de 46 à 117 lignes. Le brief en annonce douze ; le dossier en contient
//! **treize**, dont `WeepingVinesPlantModule.java` (79 lignes) que le brief omet et
//! que ce module porte aussi (voir `PLANTATION_SPECIFIC.md` §1).
//!
//! ## Ce que ces modules sont, et pourquoi ils sont courts
//!
//! Chacun est une **sous-classe mince** d'une des cinq familles de
//! `modules/generic/` : elle ne porte que ses constantes et ses quatre ou cinq
//! surcharges (`isValidHarvestBlock`, une longueur minimale, une chance, un état de
//! plantation). Toute la mécanique — planter au-dessus, récolter tous les deux blocs,
//! dégager ce qui obstrue, jeter un dé pour ne pas tourner en rond sur un champ
//! bonemealé — est dans la famille.
//!
//! Le port garde exactement cette forme :
//!
//! | Étage | Fichier du port | Fichier Java | Lignes Java |
//! | --- | --- | --- | ---: |
//! | famille | [`family::upwards`], [`family::downwards`], [`family::bonemealed`], [`family::percentage`], [`family::treeside`] | `modules/generic/` | 1035 |
//! | culture | [`crops`] (treize fichiers) | `modules/specific/` | 977 |
//! | sélection | ce fichier | `ModBuildingExtensionsInitializer` + `TileEntityPlantationField` | — |
//!
//! **Les cinq familles ne sont portées nulle part ailleurs, et c'est vérifié** :
//! `crate::ai_work_09::planter` lit la *réponse* d'un module
//! (`crate::ai_work_09::facts::FieldWork`) et documente explicitement qu'il ne rejoue
//! pas ses règles ; `crate::jobs::kinds::bois` ne garde que les cinq limites d'action
//! (`:204-206`). Sans cet étage de familles, un bambou ne se distingue pas d'un cactus.
//!
//! ## La règle de sélection, et ce qu'elle devient
//!
//! Java choisit le module **par tag de champ**, et par rien d'autre :
//!
//! ```text
//! TileEntityPlantationField.getPlantationFieldEntryFromFieldTag (:167-180)
//!   pour chaque entrée du registre d'extensions :
//!     produire ses modules, garder celui dont getFieldTag().equals(fieldTag)
//!   si aucun : null                                                      (:179)
//! ```
//!
//! Le tag vient du blueprint, du bloc d'ancrage du champ ; le tag de **travail** est la
//! seconde clé, qui sélectionne les positions marquées dans le blueprint
//! (`BlockPlantationField.java:191`, `BuildingPlantation.java:102`). Les deux
//! vocabulaires sont clos et écrits une fois :
//! `SchematicTagConstants.getPlantationTags()` (`:82-99`), vingt-six chaînes.
//!
//! Le port expose les deux recherches — [`for_field_tag`], [`for_work_tag`] — et une
//! troisième que Java n'a pas, [`for_block`] : « quel module plante ce bloc ». C'est la
//! question du brief, et c'est le seul endroit où un bloc inconnu peut arriver. Les
//! trois rendent un [`Refusal`] **nommé** ; aucune ne rend un `None` muet.
//!
//! ## Ce que ce module ne fait pas
//!
//! - **Aucune écriture au monde.** `setBlockAndUpdate` (`EntityAIWorkPlanter.java:317`),
//!   `mineBlock` (`:371`) et `applyBonemeal` (`:352`) restent dehors : un module répond
//!   une [`Answer`], l'appelant la joue. C'est la même séparation que
//!   `crate::ai_work_09::planter`, qui lit déjà `FieldWork`.
//! - **Aucun cheminement.** `getPositionToWalkTo` rend une position, pas un chemin :
//!   `crate::entity_pathfinding` la reçoit.
//! - **Aucune recherche.** `getRequiredResearchEffect` rend l'identifiant de l'effet
//!   (`minecolonies:effects/plantationjungle`) ; c'est `crate::research` qui répond si
//!   la colonie l'a.
//! - **Aucune requête d'item.** `getPlantsToRequest` rend le compte ; la requête est
//!   `crate::requests`.
//!
//! ## Trois prémisses du brief qui ne tiennent pas
//!
//! 1. **« le cactus refuse un sol qui n'est pas du sable »** — `CactusPlantModule.java`
//!    ne regarde **jamais** le sol : il ne surcharge que `isValidHarvestBlock` (`:35-39`)
//!    et `getRequiredTool` (`:41-45`). La règle du sable est celle de vanilla
//!    (`CactusBlock.canSurvive`), et `EntityAIWorkPlanter.handlePlantingAction`
//!    (`:301-327`) ne la consulte pas : Java pose le cactus et vanilla le casse. Le port
//!    la porte **hors** de la décision, comme précondition nommée
//!    ([`crops::cactus`], [`Refusal::SoilNotSand`]).
//! 2. **« le cacao exige un tronc de jungle dans la bonne direction »** — la moitié
//!    seulement : `getPlantingBlockState` (`:52-63`) cherche le tronc, mais son
//!    `orElse(blockState)` (`:62`) rend un état **sans face** quand il n'y en a pas, et
//!    Java le pose quand même. Le refus est du port ([`Refusal::NoJungleLog`]).
//! 3. **« un refus quand la place est prise »** — Java ne refuse pas : il répond
//!    `CLEAR` et dégage (`UpwardsGrowingPlantModule.java:93-96`). Le port répond aussi
//!    `CLEAR`, **et** nomme l'obstacle ([`Refusal::SpotTaken`]) sans changer l'action.
//!
//! ## Le point de raccordement
//!
//! Le planteur déjà porté lit `crate::ai_work_09::facts::FieldWork`. Le pont est direct :
//!
//! ```ignore
//! let module = plantation_specific::for_field_tag("bamboo_field")?;
//! let answer = module.decide_field_work(&world, work_position);
//! facts.decided = Some(answer.work);          // ce que `workField` lit
//! let _why = answer.why;                      // ce que Java perdait
//! ```

pub mod crops;
pub mod family;
pub mod refusal;
pub mod world;

#[cfg(test)]
mod tests;

use crate::ai::facts::Pos;
use crate::ai_work_09::facts::{FieldWork, PlantAction, ResetState};

pub use refusal::Refusal;
pub use world::{
    above, below, direction_from_delta, east, horizontal_neighbours, north, south, west, BlockId,
    BlockState, Direction, Draw, FieldWorld, Fluid, ItemId, Scripted, Seeded, VineSides,
};

/// `AbstractPlantationModule.DEFAULT_MAX_PLANTS` (`:29`) : le nombre de positions de
/// travail qu'un champ accepte par défaut.
pub const DEFAULT_MAX_PLANTS: u32 = 20;

/// `AbstractPlantationModule.getPlantsToRequest` (`:82-85`) :
/// `ceil(new ItemStack(item).getMaxStackSize() / 4d)`.
pub fn plants_to_request(item: ItemId) -> u32 {
    // `(item.getMaxStackSize() + 3) / 4` est le même `ceil(x / 4)` en entiers.
    (item.max_stack_size() + 3) / 4
}

/// L'outil qu'un module demande, `ModEquipmentTypes` (`api/equipment/
/// ModEquipmentTypes.java`).
///
/// Les treize modules n'en nomment que trois : `none` (`:33`), `axe` (`:36`) et
/// `shears` (`:41`). `getRequiredTool()` est lu par `holdEfficientTool` au moment de
/// casser (`EntityAIWorkPlanter.java:366-369`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tool {
    /// `ModEquipmentTypes.none` (`:33`) : n'importe quoi, même les mains.
    None,
    /// `ModEquipmentTypes.axe` (`:36`).
    Axe,
    /// `ModEquipmentTypes.shears` (`:41`).
    Shears,
}

impl Tool {
    /// Le chemin d'enregistrement, `ModEquipmentTypes` enregistre sous
    /// `minecolonies:equipmenttypes`.
    pub const fn path(self) -> &'static str {
        match self {
            Tool::None => "minecolonies:equipmenttypes/none",
            Tool::Axe => "minecolonies:equipmenttypes/axe",
            Tool::Shears => "minecolonies:equipmenttypes/shears",
        }
    }
}

/// La réponse d'un module à `decideFieldWork(world, position)` : l'action Java, et le
/// nom de ce qui a manqué.
///
/// Java référence : `IPlantationModule.PlantationModuleResult` (`:209-439`). Le champ
/// [`Answer::work`] est **exactement** ce que Java construit, dans le type que le
/// planteur déjà porté lit (`crate::ai_work_09::facts::FieldWork`) ; [`Answer::why`] est
/// l'ajout du port et ne change aucune décision :
///
/// | Action | `why` |
/// | --- | --- |
/// | `PLANT`, `HARVEST`, `BONEMEAL` | `None` : c'est le travail normal |
/// | `CLEAR` | `Some(SpotTaken)` : Java dégage, le port dit quoi |
/// | `NONE` | `Some(...)` **toujours** : un `NONE` muet n'existe pas ici |
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answer {
    /// Ce que `getAction()`, `getActionPosition()` et `getResetState()` répondent.
    pub work: FieldWork,
    /// Pourquoi il n'y a pas de travail ordinaire ici, quand il n'y en a pas.
    pub why: Option<Refusal>,
}

impl Answer {
    /// `new Builder().<action>(at).pickNewPosition()` : les cinq familles finissent
    /// toutes par `pickNewPosition()` (voir [`ResetState::Position`]).
    pub fn done(working_position: Pos, action: PlantAction, at: Pos) -> Answer {
        Answer {
            work: FieldWork {
                working_position,
                action,
                action_position: Some(at),
                reset: ResetState::Position,
            },
            why: None,
        }
    }

    /// `new Builder().clear(at).pickNewPosition()` : la position est occupée, Java
    /// dégage, le port nomme l'obstacle.
    pub fn clear(working_position: Pos, at: Pos) -> Answer {
        Answer {
            work: FieldWork {
                working_position,
                action: PlantAction::Clear,
                action_position: Some(at),
                reset: ResetState::Position,
            },
            why: Some(Refusal::SpotTaken { at }),
        }
    }

    /// `PlantationModuleResult.NONE` (`IPlantationModule.java:214`) :
    /// `new Builder().pickNewField()`, donc `ResetState::Field` — et le refus qui dit
    /// pourquoi ce champ n'a rien à faire.
    pub fn none(working_position: Pos, why: Refusal) -> Answer {
        Answer {
            work: FieldWork::none(working_position),
            why: Some(why),
        }
    }

    /// L'action, pour un appelant qui ne veut que ça.
    pub fn action(&self) -> PlantAction {
        self.work.action
    }
}

/// Le trait commun aux treize modules spécifiques — la surface de
/// `IPlantationModule` (`api/colony/buildingextensions/plantation/
/// IPlantationModule.java`) plus la clé de sélection par bloc.
///
/// **Chaque méthode porte sa ligne Java**, et les méthodes avec un corps par défaut
/// portent le corps de la classe qui le donne : `AbstractPlantationModule` (le défaut de
/// tous), une famille de `modules/generic/` (le défaut d'une famille), ou rien quand la
/// culture surcharge toujours.
///
/// Ce qui n'est **pas** dans le trait, et pourquoi :
///
/// - `hashCode` / `equals` (`AbstractPlantationModule.java:159-180`) : en Java ils
///   comparent le tag de champ pour dédupliquer les extensions d'une colonie. Le port
///   n'a pas de collection d'extensions ; [`for_field_tag`] est la déduplication, et
///   elle refuse un doublon (voir [`tests`]).
/// - `applyBonemeal` (`:137-143`) et `getValidBonemeal` : le premier est une écriture au
///   monde (`BoneMealItem.applyBonemeal`), le second est porté parce qu'il décide *si*
///   l'action est possible.
pub trait SpecificModule {
    /// L'entrée du registre d'extensions (`BuildingExtensionRegistries.java:24-37`), par
    /// exemple `plantation_bamboo`. C'est la clé du blueprint, au-dessus du tag de champ.
    fn extension(&self) -> &'static str;

    /// `getFieldTag()` (`AbstractPlantationModule.java:63-67`) : le tag que porte le
    /// bloc d'ancrage du champ.
    fn field_tag(&self) -> &'static str;

    /// `getWorkTag()` (`:69-73`) : le tag que portent les positions de travail.
    fn work_tag(&self) -> &'static str;

    /// `getItem()` (`:75-79`) : ce que le module plante et récolte.
    fn item(&self) -> ItemId;

    /// Le **bloc** que ce module pose, quand il plante.
    ///
    /// Java n'a pas cette méthode : le bloc n'est jamais une clé, il est
    /// `BlockUtils.getBlockStateFromStack(new ItemStack(getItem()))`
    /// (`EntityAIWorkPlanter.java:316`), c'est-à-dire le bloc de l'item. Le port la porte
    /// parce que la question du brief — « quel module répond à quel bloc à planter » —
    /// n'a pas d'autre réponse : un cactus sème `minecraft:cactus`, le cacao sème
    /// `minecraft:cocoa` alors que son item est `minecraft:cocoa_beans`.
    fn planted_block(&self) -> BlockId;

    /// `getPlantsToRequest()` (`AbstractPlantationModule.java:82-85`) : un quart de pile.
    fn plants_to_request(&self) -> u32 {
        plants_to_request(self.item())
    }

    /// `getRequiredResearchEffect()` (`:87-91`) : `None` quand la culture n'en demande
    /// aucune (c'est le défaut de `AbstractPlantationModule`, `:87-91`).
    fn required_research(&self) -> Option<&'static str> {
        None
    }

    /// `getRequiredTool()` : la culture répond toujours, aucune ne prend le défaut.
    fn required_tool(&self) -> Tool;

    /// `getValidBonemeal()` (`AbstractPlantationModule.java:120-124`) : la liste vide par
    /// défaut, c'est-à-dire « cette culture ne se bonemeale pas ».
    fn valid_bonemeal(&self) -> &'static [ItemId] {
        &[]
    }

    /// `getMaxWorkingPositions()` (`:115-118`) : vingt par défaut, la constante
    /// `DEFAULT_MAX_PLANTS` de `:29`. **Une seule famille la surcharge** — les cultures
    /// bonemealées en demandent 121 (`BoneMealedPlantModule.java:181-184`), et la pickle
    /// de mer 10 (`SeapicklePlantModule.java:97-101`).
    fn max_working_positions(&self) -> u32 {
        DEFAULT_MAX_PLANTS
    }

    /// `getActionLimit()` : le nombre d'actions avant de rendre le champ
    /// (`EntityAIWorkPlanter.java:239`, `:458`). Chaque famille répond la sienne — 5, 1
    /// ou 10 — et aucune culture ne la surcharge.
    fn action_limit(&self) -> u32;

    /// `getValidWorkingPositions(world, positions)` (`AbstractPlantationModule.java:93-107`) :
    /// les positions que le module accepte sur ce champ, dans l'ordre, à hauteur de
    /// [`SpecificModule::max_working_positions`].
    ///
    /// Le défaut est celui d'`AbstractPlantationModule` (`:98-106`) : il tronque la liste
    /// **sans la mélanger**. La famille arborescente le surcharge (`TreeSidePlantModule.
    /// java:155-170`) et a besoin du tirage, d'où le paramètre.
    fn valid_working_positions(
        &self,
        world: &FieldWorld,
        positions: &[Pos],
        draw: &mut dyn Draw,
    ) -> Vec<Pos> {
        let _ = (world, draw);
        let limit = self.max_working_positions() as usize;
        positions.iter().take(limit).copied().collect()
    }

    /// `getNextWorkingPosition(world)` (`IPlantationModule.java:69-75`) : la prochaine
    /// position à travailler, ou `None` — que le planteur déjà porté nomme
    /// `WorkRefusal::NoWorkPosition` (`crate::ai_work_09::planter`).
    ///
    /// Java lit `PlantationField.getWorkingPositions()` ; le port les reçoit en paramètre
    /// parce qu'il n'a pas d'extension à interroger.
    fn next_working_position(
        &self,
        world: &FieldWorld,
        positions: &[Pos],
        draw: &mut dyn Draw,
    ) -> Option<Pos>;

    /// `decideFieldWork(world, working_position)` (`IPlantationModule.java:60-67`).
    fn decide_field_work(&self, world: &FieldWorld, working_position: Pos) -> Answer;

    /// `getPositionToWalkTo(world, working_position)` (`:100-107`) : le défaut rend la
    /// position reçue (`AbstractPlantationModule.java:127-130`).
    ///
    /// **Ce que Java lui passe n'est pas la position de travail** : `EntityAIWorkPlanter`
    /// l'appelle avec `activeModuleResult.getActionPosition()`
    /// (`EntityAIWorkPlanter.java:209`). Une récolte de bambou se récolte donc à
    /// `above(2)` et la marche vise le voisin **de ce bloc-là**, pas du sol. Un appelant
    /// qui passerait la position de travail obtiendrait une autre case ; c'est la seule
    /// raison pour laquelle le paramètre garde le nom Java (`workingPosition`) tout en
    /// portant l'action.
    fn position_to_walk_to(&self, world: &FieldWorld, working_position: Pos) -> Pos {
        let _ = world;
        working_position
    }

    /// `getPlantingBlockState(world, workPosition, blockState)` (`:109-116`) : l'état que
    /// le module veut poser. Le défaut rend l'état reçu
    /// (`AbstractPlantationModule.java:132-136`), et deux cultures le changent — le cacao
    /// y met sa face (`CocoaPlantModule.java:52-63`), la vigne ses cinq faces
    /// (`VinePlantModule.java:52-60`).
    fn planting_state(
        &self,
        world: &FieldWorld,
        _work_position: Pos,
        state: BlockState,
    ) -> BlockState {
        let _ = world;
        state
    }

    /// Ce que vanilla exige pour que ce que le module pose **tienne**, et que ni le
    /// module ni `handlePlantingAction` ne vérifient.
    ///
    /// Ce n'est pas une règle de MineColonies : c'est la règle de survie du bloc posé
    /// (`CactusBlock.canSurvive`, `CocoaBlock.canSurvive`), lue ici pour ne pas perdre
    /// l'item qu'un `setBlockAndUpdate` (`EntityAIWorkPlanter.java:317`) poserait puis
    /// verrait casser. Le défaut ne vérifie rien, comme Java.
    fn precondition(
        &self,
        world: &FieldWorld,
        _work_position: Pos,
        _action_position: Pos,
    ) -> Result<(), Refusal> {
        let _ = world;
        Ok(())
    }
}

/// Les treize modules, dans l'ordre de `ModBuildingExtensionsInitializer.java:25-71`
/// (canne, cactus, bambou, cacao, vigne, varech, herbe marine, pickle, baie, vigne
/// pleureuse, vigne torsadée, écarlate, biscornue).
pub const MODULES: [&'static dyn SpecificModule; 13] = [
    &crops::SugarCane,
    &crops::Cactus,
    &crops::Bamboo,
    &crops::Cocoa,
    &crops::Vine,
    &crops::Kelp,
    &crops::Seagrass,
    &crops::SeaPickle,
    &crops::GlowBerries,
    &crops::WeepingVines,
    &crops::TwistingVines,
    &crops::CrimsonPlants,
    &crops::WarpedPlants,
];

/// Les treize modules, pour un appelant qui les énumère.
pub fn modules() -> &'static [&'static dyn SpecificModule] {
    &MODULES
}

/// Les vingt-six tags du vocabulaire de plantation,
/// `SchematicTagConstants.getPlantationTags()` (`:82-99`), dans son ordre.
pub const TAGS: [&str; 26] = [
    "sugar_field",
    "sugar",
    "cactus_field",
    "cactus",
    "bamboo_field",
    "bamboo",
    "cocoa_field",
    "cocoa",
    "vine_field",
    "vine",
    "kelp_field",
    "kelp",
    "seagrass_field",
    "seagrass",
    "seapickle_field",
    "seapickle",
    "glowb_field",
    "glowb_vine",
    "weepv_field",
    "weepv_vine",
    "twistv_field",
    "twistv_vine",
    "crimsonp_field",
    "crimsonp_ground",
    "warpedp_field",
    "warpedp_ground",
];

/// Le module qui déclare ce tag de champ.
///
/// Java référence : `TileEntityPlantationField.getPlantationFieldEntryFromFieldTag`
/// (`:167-180`) — même parcours, même clé, et le `orElse(null)` de `:179` devient un
/// refus nommé.
pub fn for_field_tag(tag: &'static str) -> Result<&'static dyn SpecificModule, Refusal> {
    MODULES
        .iter()
        .find(|module| module.field_tag() == tag)
        .copied()
        .ok_or(Refusal::NoModuleForFieldTag { tag })
}

/// Le module qui déclare ce tag de travail.
///
/// Java n'a pas cette recherche : le tag de travail sert à lire les positions marquées
/// du blueprint (`BlockPlantationField.java:191`), et un tag sans position n'imprime
/// qu'un avertissement (`:192-197`). Le port l'ajoute pour que les deux moitiés du
/// vocabulaire de `SchematicTagConstants` aient une porte, et pour que la seconde clé
/// refuse au lieu de rendre `null`.
pub fn for_work_tag(tag: &'static str) -> Result<&'static dyn SpecificModule, Refusal> {
    MODULES
        .iter()
        .find(|module| module.work_tag() == tag)
        .copied()
        .ok_or(Refusal::NoModuleForWorkTag { tag })
}

/// Le module qui plante ce bloc.
///
/// **Recherche propre au port** : Java ne choisit jamais un module par bloc, il le
/// choisit par tag de champ (`TileEntityPlantationField.java:170`). Le prédicat est
/// [`SpecificModule::planted_block`], dont la valeur vient de l'item du module
/// (`ModBuildingExtensionsInitializer.java:25-71`) sauf pour le cacao, dont l'item est la
/// fève et le bloc la cabosse.
///
/// [`SpecificModule::extension`], de son côté, n'est pas une clé de recherche : c'est
/// l'entrée du registre d'extensions (`BuildingExtensionRegistries.java:24-37`), que le
/// blueprint nomme et dont le module rend le tag de champ
/// (`TileEntityPlantationField.java:167-180`). Une entrée sans module n'existe pas :
/// `ModBuildingExtensionsInitializer.java:25-71` en met un par entrée.
pub fn for_block(block: BlockId) -> Result<&'static dyn SpecificModule, Refusal> {
    MODULES
        .iter()
        .find(|module| module.planted_block() == block)
        .copied()
        .ok_or(Refusal::NoModuleForBlock { block })
}
