//! La table des treize cultures : ce que chaque module spécifique sait faire d'une
//! culture, et rien d'autre.
//!
//! Java référence : `core/colony/buildings/workerbuildings/plantation/modules/specific/`
//! — treize classes, 977 lignes au total. Chacune est une **sous-classe mince** de l'une
//! des cinq familles de `modules/generic/` : elle ne porte que ses constantes et quatre
//! ou cinq surcharges.
//!
//! ## Ce que cette table est, et ce qu'elle n'est pas
//!
//! La **règle exécutable** des treize cultures est déjà portée une fois, par
//! `crate::ai_work_09::plantation_specific` (les treize fichiers `crops/` et les cinq
//! `family/`). Ce fichier ne la rejoue pas : il en est la **face donnée**. Deux raisons,
//! et la seconde est la vraie :
//!
//! 1. un appelant qui veut afficher « ce champ fait pousser du bambou, il lui faut une
//!    hache, il se récolte à six blocs » ne peut pas piloter un `decideFieldWork` pour
//!    l'apprendre ;
//! 2. les valeurs d'une culture ne sont lisibles **nulle part** dans l'API du module :
//!    `getMinimumPlantLength` et `getMaximumPlantLength` sont des méthodes protégées de
//!    la famille, pas de [`SpecificModule`]. La table les nomme.
//!
//! Ce qui est **déjà** une méthode du trait n'est pas recopié ici : `field_tag`,
//! `work_tag`, `item`, `planted_block`, `required_research`, `required_tool`,
//! `max_working_positions`, `action_limit`, `valid_bonemeal` et `plants_to_request`
//! délèguent à [`Crop::module`]. Une seule vérité, donc : celle qui décide.
//!
//! Ce qui est recopié — la longueur de récolte, le plafond, la chance, le prédicat de
//! récolte — est **tenu en accord par les tests de ce fichier**, qui pilotent le vrai
//! module : une colonne d'un bloc de moins que le minimum n'est pas récoltée, une de
//! plus l'est ; chaque bloc que la table déclare récoltable l'est ; un bloc qu'elle ne
//! déclare pas est dégagé. Une divergence casse un test au lieu de mentir.
//!
//! ## Trois prémisses du brief qui ne tiennent pas, mesurées ici
//!
//! - **« douze fichiers »** : il y en a **treize**. `WeepingVinesPlantModule.java`
//!   (79 lignes) manque à la liste du brief, et c'est lui qui fait tomber le total
//!   juste : 977 lignes (`java_lines` de chaque ligne, additionnées par un test).
//! - **« temps de pousse »** : ces treize fichiers n'en portent **aucun**. La pousse
//!   est celle de vanilla — `randomTick` de chaque bloc, ou `BoneMealItem` pour les
//!   quatre cultures bonemealées. Le seul nombre de croissance qu'ils écrivent est le
//!   **seuil de récolte** (`getMinimumPlantLength`), et c'est ce que [`Growth`] porte.
//! - **« rendement »** : aucun non plus. Ce qui tombe est la table de butin vanilla du
//!   bloc cassé (`EntityAIWorkPlanter.java:371` casse et laisse `Block.dropResources`
//!   faire) ; MineColonies ne connaît que le nombre de plants qu'il **demande**
//!   (`getPlantsToRequest`, un quart de pile) et le nombre de blocs par action
//!   (`getActionLimit`). `MANQUANT.md` §2 dit ce qu'il faudrait pour porter le butin.
//!
//! **« biome »** n'existe pas davantage : aucun des treize modules ne lit un biome, et
//! `BuildingPlantation` n'en filtre aucun. Ce que les cultures exigent est un **support**
//! vanilla — de l'eau pour le varech (`KelpPlantModule.java:56-60`), de l'air au-dessus
//! du sol pour les bonemealées, un tronc de jungle pour le cacao
//! (`CocoaPlantModule.java:52-63`) — et ce support est une règle de survie de bloc que
//! MineColonies ne teste pas. `MANQUANT.md` §1.
//!
//! ## Ce que la table ne dit pas, et qui est dit ailleurs
//!
//! - **la décision** (`PLANT`, `HARVEST`, `CLEAR`, `BONEMEAL`, `NONE`) :
//!   [`SpecificModule::decide_field_work`].
//! - **les tags** : [`SpecificModule::field_tag`] et [`SpecificModule::work_tag`], dont
//!   le vocabulaire clos est `SchematicTagConstants.getPlantationTags()`
//!   (`:82-99`), vingt-six chaînes.
//! - **l'état de plantation** du cacao et de la vigne : `planting_state`, qui a besoin
//!   du monde et pas d'une table.

use crate::ai_work_09::plantation_specific::{
    BlockId, BlockState, DEFAULT_MAX_PLANTS, Fluid, ItemId, MODULES, SpecificModule, Tool,
};

/// Une des treize cultures, dans l'ordre de `ModBuildingExtensionsInitializer.java:25-71`
/// — l'ordre du registre, donc celui du réseau.
///
/// L'ordre n'est pas décoratif : [`Crop::module`] lit `MODULES` par cet indice, et un
/// test vérifie que la culture i rend bien le module i (`extension()`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: treize entrées de registre, et une quatorzième serait un fichier Java
pub enum Crop {
    SugarCane,
    Cactus,
    Bamboo,
    Cocoa,
    Vine,
    Kelp,
    Seagrass,
    SeaPickle,
    GlowBerries,
    WeepingVines,
    TwistingVines,
    CrimsonPlants,
    WarpedPlants,
}

impl Crop {
    /// Les treize, dans l'ordre du registre.
    pub const ALL: [Crop; 13] = [
        Crop::SugarCane,
        Crop::Cactus,
        Crop::Bamboo,
        Crop::Cocoa,
        Crop::Vine,
        Crop::Kelp,
        Crop::Seagrass,
        Crop::SeaPickle,
        Crop::GlowBerries,
        Crop::WeepingVines,
        Crop::TwistingVines,
        Crop::CrimsonPlants,
        Crop::WarpedPlants,
    ];

    /// L'indice dans `ModBuildingExtensionsInitializer.java:25-71`.
    pub const fn index(self) -> usize {
        match self {
            Crop::SugarCane => 0,
            Crop::Cactus => 1,
            Crop::Bamboo => 2,
            Crop::Cocoa => 3,
            Crop::Vine => 4,
            Crop::Kelp => 5,
            Crop::Seagrass => 6,
            Crop::SeaPickle => 7,
            Crop::GlowBerries => 8,
            Crop::WeepingVines => 9,
            Crop::TwistingVines => 10,
            Crop::CrimsonPlants => 11,
            Crop::WarpedPlants => 12,
        }
    }

    /// Le module qui porte cette culture — la règle exécutable, pas une copie.
    ///
    /// L'indice est [`Crop::index`], tenu égal à `MODULES` par un test.
    pub fn module(self) -> &'static dyn SpecificModule {
        MODULES[self.index()]
    }

    /// La ligne de table de cette culture.
    pub fn spec(self) -> &'static CropSpec {
        &SPECS[self.index()]
    }

    /// L'entrée du registre d'extensions (`BuildingExtensionRegistries.java:24-37`),
    /// par exemple `plantation_bamboo` : la clé que le blueprint nomme.
    pub fn extension(self) -> &'static str {
        self.module().extension()
    }

    /// `getFieldTag()` (`AbstractPlantationModule.java:63-67`).
    pub fn field_tag(self) -> &'static str {
        self.module().field_tag()
    }

    /// `getWorkTag()` (`:69-73`).
    pub fn work_tag(self) -> &'static str {
        self.module().work_tag()
    }

    /// `getItem()` (`:75-79`) : ce que le module plante **et** récolte.
    pub fn item(self) -> ItemId {
        self.module().item()
    }

    /// Le bloc posé, qui n'est pas toujours l'item : le cacao sème une cabosse depuis une
    /// fève (`ModBuildingExtensionsInitializer.java:37`).
    pub fn planted_block(self) -> BlockId {
        self.module().planted_block()
    }

    /// `getRequiredResearchEffect()` (`:87-91`) : `None` pour les trois cultures que
    /// Java ne gate sur rien.
    pub fn research(self) -> Option<&'static str> {
        self.module().required_research()
    }

    /// Le même effet, sans le namespace : `plantationjungle` plutôt que
    /// `minecolonies:effects/plantationjungle`. C'est la forme que
    /// `crate::research::effect::category` et `crate::colony_buildings::capacity` lisent.
    pub fn research_effect(self) -> Option<&'static str> {
        self.research().map(|id| {
            id.strip_prefix(RESEARCH_PREFIX)
                .expect("les cinq effets de plantation sont enregistres sous ce prefixe")
        })
    }

    /// `getRequiredTool()` : la culture répond toujours, aucune ne prend le défaut.
    pub fn tool(self) -> Tool {
        self.module().required_tool()
    }

    /// `getValidBonemeal()` (`:120-124`) : vide pour onze cultures.
    pub fn bonemeal(self) -> &'static [ItemId] {
        self.module().valid_bonemeal()
    }

    /// `getMaxWorkingPositions()` (`:115-118`) : vingt, sauf 121 et 10.
    pub fn max_working_positions(self) -> u32 {
        self.module().max_working_positions()
    }

    /// `getActionLimit()` : dix, un ou cinq selon la famille.
    pub fn action_limit(self) -> u32 {
        self.module().action_limit()
    }

    /// `getPlantsToRequest()` (`:82-85`) : `ceil(maxStack / 4)`.
    pub fn plants_to_request(self) -> u32 {
        self.module().plants_to_request()
    }

    /// La forme de croissance et ses deux seuils — voir [`Growth`].
    pub fn growth(self) -> Growth {
        self.spec().growth
    }

    /// Le prédicat de récolte — voir [`Harvest`].
    pub fn harvest(self) -> Harvest {
        self.spec().harvest
    }

    /// `isValidHarvestBlock(blockState)` de cette culture, tel que [`Harvest`] le
    /// reconstruit.
    pub fn accepts_harvest(self, state: BlockState) -> bool {
        self.harvest().accepts(state)
    }

    /// `getMinimumPlantLength()` : le seuil de récolte, quand la culture en a un.
    ///
    /// `None` pour les six qui ne comptent pas en blocs — les quatre bonemealées, la
    /// vigne et le cacao.
    pub fn min_length(self) -> Option<u32> {
        match self.growth() {
            Growth::Up { min, .. } | Growth::Down { min, .. } => Some(min),
            Growth::Bonemeal { .. } | Growth::Share { .. } | Growth::LogSide => None,
        }
    }

    /// `getMaximumPlantLength()` : le plafond de la colonne, `None` pour les neuf qui
    /// n'en ont pas — les cinq cultures qui ne comptent pas en blocs, et les trois
    /// colonnes sans plafond (canne, cactus, baie lumineuse).
    pub fn max_length(self) -> Option<u32> {
        match self.growth() {
            Growth::Up { max, .. } | Growth::Down { max, .. } => max,
            Growth::Bonemeal { .. } | Growth::Share { .. } | Growth::LogSide => None,
        }
    }

    /// `getPercentageChance()` (`BoneMealedPlantModule.java:163-166`) : la chance qu'un
    /// champ bonemealé demande du travail à un tick donné.
    pub fn chance(self) -> Option<u32> {
        match self.growth() {
            Growth::Bonemeal { chance } => Some(chance),
            _ => None,
        }
    }

    /// `getMinimumPlantPercentage()` (`VinePlantModule.java:68-72`) : la part du champ
    /// que la vigne doit laisser en place pour continuer à s'étendre.
    pub fn minimum_percent(self) -> Option<u32> {
        match self.growth() {
            Growth::Share { minimum_percent } => Some(minimum_percent),
            _ => None,
        }
    }

    /// Le fichier Java de cette culture (`modules/specific/<fichier>`).
    pub fn java(self) -> &'static str {
        self.spec().java
    }

    /// Sa taille, en lignes.
    pub fn java_lines(self) -> u32 {
        self.spec().java_lines
    }

    /// La ligne de `ModBuildingExtensionsInitializer.java` qui crée son entrée.
    pub fn initializer(self) -> &'static str {
        self.spec().initializer
    }
}

/// Le préfixe des identifiants d'effet de recherche (`ResearchConstants.java:152-156`
/// les construit avec `Constants.MOD_ID` et `"effects/"`).
pub const RESEARCH_PREFIX: &str = "minecolonies:effects/";

/// Comment la culture pousse, et à partir de quand elle se récolte.
///
/// Les quatre formes de colonne sont celles de `modules/generic/` ; la cinquième,
/// [`Growth::Share`], n'a pas de longueur du tout et compte une **part** de positions.
/// Chaque variante porte le nom de la famille Java dans sa doc, et les deux seuils sont
/// les deux méthodes protégées que la famille laisse à la culture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: les cinq familles de modules/generic/, et une sixieme serait une classe
pub enum Growth {
    /// `UpwardsGrowingPlantModule` : la culture monte depuis le bloc de travail, qui est
    /// le sol. Récolte à `above(2)` (`:63-65`), plantation à `above()` (`:67`).
    ///
    /// `min` est `getMinimumPlantLength()` (`:179-182`, défaut 3) ; `max` est
    /// `getMaximumPlantLength()` (`:190-193`, défaut `None`) et sert au tirage de
    /// `getNextWorkingPosition` (`:142-157`), jamais à `decideFieldWork`.
    Up { min: u32, max: Option<u32> },
    /// `DownwardsGrowingPlantModule` : la culture descend depuis le bloc de travail, qui
    /// est le plafond. Récolte à `below(2)` (`:63-66`), plantation à `below()` (`:67`).
    Down { min: u32, max: Option<u32> },
    /// `BoneMealedPlantModule` : le champ est un sol ; le bonemeal s'applique sur la
    /// position de travail et la récolte tombe sur `above()` (`:60-69`).
    ///
    /// `chance` est `getPercentageChance()` (`:132`) : le dé jeté à chaque demande de
    /// position pour qu'un champ plein ou vide ne retienne pas le planteur.
    Bonemeal { chance: u32 },
    /// `PercentageHarvestPlantModule` : la culture s'accroche là où elle est, et le
    /// module en laisse une part vivre pour qu'elle s'étende
    /// (`getMinimumPlantPercentage`, `VinePlantModule.java:68-72`).
    Share { minimum_percent: u32 },
    /// `TreeSidePlantModule` : la culture se pend à une face de tronc ; tout se décide
    /// sur la position de travail elle-même (`:50-68`).
    LogSide,
}

/// Les blocs qu'une culture reconnaît comme **récoltables**, et la propriété d'état que
/// Java interroge en plus du bloc.
///
/// Java écrit ce prédicat une fois par culture dans `isValidHarvestBlock` ; le port le
/// range en cinq formes, parce qu'il y a cinq formes et pas treize. Chacune porte la
/// ligne qui l'écrit, et [`Harvest::accepts`] rejoue exactement ce que la ligne dit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: cinq formes de isValidHarvestBlock dans modules/specific/
pub enum Harvest {
    /// Une liste fermée de blocs : `blockState.getBlock() == Blocks.X` ou `||`.
    Blocks(&'static [BlockId]),
    /// Une liste fermée **dans l'eau** : `blockState.getFluidState().is(Fluids.WATER) &&
    /// (SEAGRASS || TALL_SEAGRASS)` (`SeagrassPlantModule.java:71-74`). Un seagrass posé
    /// hors de l'eau ne compte donc pas.
    Waterlogged(&'static [BlockId]),
    /// Tout ce qui n'est pas de l'air : le défaut de `BoneMealedPlantModule.java:101-104`,
    /// que les deux plantes du Nether ne surchargent pas.
    AnyNonAir,
    /// Une pickle de mer d'au moins `ripe`, **et tout autre bloc non-air** : la surcharge
    /// de `SeapicklePlantModule.java:80-88` retombe sur le défaut dès que le bloc n'est
    /// pas une pickle — un bloc de pierre au-dessus du sol est donc « récoltable ».
    SeaPickles { ripe: u8 },
    /// Une cabosse mûre : `!cocoa.isRandomlyTicking(blockState)`
    /// (`CocoaPlantModule.java:77-86`), c'est-à-dire `age >= 2` sur les trois âges
    /// vanilla. **Le cacao plus jeune n'est ni récoltable ni dégageable** : le module ne
    /// dégage que ce qui n'est pas du cacao (`:71-75`), donc il ne reste que `NONE`.
    RipeCocoa { ripe_age: u8 },
}

impl Harvest {
    /// `isValidHarvestBlock(blockState)`, pour cette forme.
    pub fn accepts(self, state: BlockState) -> bool {
        match self {
            Harvest::Blocks(blocks) => blocks.contains(&state.id),
            Harvest::Waterlogged(blocks) => {
                state.fluid == Fluid::Water && blocks.contains(&state.id)
            }
            Harvest::AnyNonAir => !state.is_air(),
            Harvest::SeaPickles { ripe } => {
                if state.id == BlockId::SEA_PICKLE {
                    state.pickles >= ripe
                } else {
                    !state.is_air()
                }
            }
            Harvest::RipeCocoa { ripe_age } => state.id == BlockId::COCOA && state.age >= ripe_age,
        }
    }
}

/// Une ligne de la table : ce que le fichier Java de la culture dit, et que son module
/// ne dit pas par une méthode publique.
///
/// Les champs recopiés d'une méthode du trait n'y sont **pas** : voir le module de ce
/// fichier. Ce qui reste est la provenance (fichier, lignes, ligne d'initialisation) et
/// les deux valeurs que la famille garde pour elle (seuils, prédicat).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CropSpec {
    /// La culture de la ligne.
    pub crop: Crop,
    /// Son fichier dans `modules/specific/`.
    pub java: &'static str,
    /// Sa taille en lignes — les 977 du dossier, réparties.
    pub java_lines: u32,
    /// La ligne de `ModBuildingExtensionsInitializer.java` qui crée l'entrée et son
    /// module : `new BambooPlantModule(field, BAMBOO_FIELD, BAMBOO_CROP, Items.BAMBOO)`.
    pub initializer: &'static str,
    /// La forme de croissance et ses seuils.
    pub growth: Growth,
    /// Le prédicat de récolte.
    pub harvest: Harvest,
}

/// Les blocs de récolte du bambou : `Blocks.BAMBOO || Blocks.BAMBOO_SAPLING`
/// (`BambooPlantModule.java:50-54`). Le jeune bambou compte comme du bambou — Java
/// refuse de le traiter comme un obstacle.
const BAMBOO_BLOCKS: &[BlockId] = &[BlockId::BAMBOO, BlockId::BAMBOO_SAPLING];
/// `KelpPlantModule.java:62-66`.
const KELP_BLOCKS: &[BlockId] = &[BlockId::KELP, BlockId::KELP_PLANT];
/// `SeagrassPlantModule.java:71-74`.
const SEAGRASS_BLOCKS: &[BlockId] = &[BlockId::SEAGRASS, BlockId::TALL_SEAGRASS];
/// `GlowBerriesPlantModule.java:39-43`.
const GLOW_BERRY_BLOCKS: &[BlockId] = &[BlockId::CAVE_VINES, BlockId::CAVE_VINES_PLANT];
/// `WeepingVinesPlantModule.java:52-56`.
const WEEPING_BLOCKS: &[BlockId] = &[BlockId::WEEPING_VINES, BlockId::WEEPING_VINES_PLANT];
/// `TwistingVinesPlantModule.java:52-56`.
const TWISTING_BLOCKS: &[BlockId] = &[BlockId::TWISTING_VINES, BlockId::TWISTING_VINES_PLANT];
/// `SugarCanePlantModule.java:35-39`.
const SUGAR_CANE_BLOCKS: &[BlockId] = &[BlockId::SUGAR_CANE];
/// `CactusPlantModule.java:35-39`.
const CACTUS_BLOCKS: &[BlockId] = &[BlockId::CACTUS];
/// `VinePlantModule.java:63-67`.
const VINE_BLOCKS: &[BlockId] = &[BlockId::VINE];

/// `DownwardsGrowingPlantModule.DEFAULT_MINIMUM_PLANT_LENGTH` (`:32`) : trois blocs, le
/// défaut des deux familles de colonne.
pub const DEFAULT_MIN_LENGTH: u32 = 3;

/// `BoneMealedPlantModule.DEFAULT_PERCENTAGE_CHANCE` (`:32`) : cinquante pour cent.
pub const DEFAULT_CHANCE: u32 = 50;

/// `BambooPlantModule.MAX_HEIGHT` (`:35`) — `BambooStalkBlock.MAX_HEIGHT`, seize en
/// 1.20.1. **Valeur vanilla, hors sources** : `MANQUANT.md` §3.
pub const BAMBOO_MAX_HEIGHT: u32 = 16;

/// `GrowingPlantHeadBlock.MAX_AGE`, tel que `KelpPlantModule.java:38`,
/// `TwistingVinesPlantModule.java:36` et `WeepingVinesPlantModule.java:45` le lisent :
/// vingt-cinq en 1.20.1. **Valeur vanilla, hors sources** : `MANQUANT.md` §3.
pub const HEAD_MAX_AGE: u32 = 25;

/// `SeaPickleBlock.MAX_PICKLES` (`SeapicklePlantModule.java:82`) : quatre.
pub const MAX_PICKLES: u8 = 4;

/// `CocoaBlock` mûrit en trois âges et `isRandomlyTicking` est faux au dernier
/// (`CocoaPlantModule.java:77-86`) : deux.
pub const COCOA_RIPE_AGE: u8 = 2;

/// La citation de [`DEFAULT_MIN_LENGTH`] : le défaut des deux familles de colonne.
pub const DEFAULT_MIN_LENGTH_SOURCE: &str =
    "UpwardsGrowingPlantModule.java:32, DownwardsGrowingPlantModule.java:32";

/// La citation de [`DEFAULT_CHANCE`].
pub const DEFAULT_CHANCE_SOURCE: &str = "BoneMealedPlantModule.java:32";

/// La citation de [`BAMBOO_MAX_HEIGHT`] : la ligne qui lit la constante de vanilla.
pub const BAMBOO_MAX_HEIGHT_SOURCE: &str = "BambooPlantModule.java:35";

/// La citation de [`HEAD_MAX_AGE`] : **trois** modules lisent la même constante.
pub const HEAD_MAX_AGE_SOURCE: &str =
    "KelpPlantModule.java:38, TwistingVinesPlantModule.java:36, WeepingVinesPlantModule.java:45";

/// La citation de [`MAX_PICKLES`].
pub const MAX_PICKLES_SOURCE: &str = "SeapicklePlantModule.java:82";

/// La citation de [`COCOA_RIPE_AGE`].
pub const COCOA_RIPE_AGE_SOURCE: &str = "CocoaPlantModule.java:77-86";

/// Les treize lignes, dans l'ordre de [`Crop::ALL`].
pub const SPECS: &[CropSpec] = &[
    // `ModBuildingExtensionsInitializer.java:27`
    CropSpec {
        crop: Crop::SugarCane,
        java: "SugarCanePlantModule.java",
        java_lines: 46,
        initializer: "ModBuildingExtensionsInitializer.java:27",
        growth: Growth::Up {
            min: DEFAULT_MIN_LENGTH,
            max: None,
        },
        harvest: Harvest::Blocks(SUGAR_CANE_BLOCKS),
    },
    // `:30`
    CropSpec {
        crop: Crop::Cactus,
        java: "CactusPlantModule.java",
        java_lines: 46,
        initializer: "ModBuildingExtensionsInitializer.java:30",
        growth: Growth::Up {
            min: DEFAULT_MIN_LENGTH,
            max: None,
        },
        harvest: Harvest::Blocks(CACTUS_BLOCKS),
    },
    // `:33` — les deux seuils sont les seules surcharges avec le prédicat
    CropSpec {
        crop: Crop::Bamboo,
        java: "BambooPlantModule.java",
        java_lines: 79,
        initializer: "ModBuildingExtensionsInitializer.java:33",
        growth: Growth::Up {
            min: 6,
            max: Some(BAMBOO_MAX_HEIGHT),
        },
        harvest: Harvest::Blocks(BAMBOO_BLOCKS),
    },
    // `:37` — le seul module qui ne se décide pas sur une colonne
    CropSpec {
        crop: Crop::Cocoa,
        java: "CocoaPlantModule.java",
        java_lines: 87,
        initializer: "ModBuildingExtensionsInitializer.java:37",
        growth: Growth::LogSide,
        harvest: Harvest::RipeCocoa {
            ripe_age: COCOA_RIPE_AGE,
        },
    },
    // `:40` — le seul module qui compte une part de positions
    CropSpec {
        crop: Crop::Vine,
        java: "VinePlantModule.java",
        java_lines: 79,
        initializer: "ModBuildingExtensionsInitializer.java:40",
        growth: Growth::Share {
            minimum_percent: 20,
        },
        harvest: Harvest::Blocks(VINE_BLOCKS),
    },
    // `:43`
    CropSpec {
        crop: Crop::Kelp,
        java: "KelpPlantModule.java",
        java_lines: 107,
        initializer: "ModBuildingExtensionsInitializer.java:43",
        growth: Growth::Up {
            min: 2,
            max: Some(HEAD_MAX_AGE),
        },
        harvest: Harvest::Blocks(KELP_BLOCKS),
    },
    // `:47`
    CropSpec {
        crop: Crop::Seagrass,
        java: "SeagrassPlantModule.java",
        java_lines: 87,
        initializer: "ModBuildingExtensionsInitializer.java:47",
        growth: Growth::Bonemeal {
            chance: DEFAULT_CHANCE,
        },
        harvest: Harvest::Waterlogged(SEAGRASS_BLOCKS),
    },
    // `:51` — 10 positions au lieu de 121, et une pickle non mûre se bonemeale
    CropSpec {
        crop: Crop::SeaPickle,
        java: "SeapicklePlantModule.java",
        java_lines: 117,
        initializer: "ModBuildingExtensionsInitializer.java:51",
        growth: Growth::Bonemeal {
            chance: DEFAULT_CHANCE,
        },
        harvest: Harvest::SeaPickles { ripe: MAX_PICKLES },
    },
    // `:55`
    CropSpec {
        crop: Crop::GlowBerries,
        java: "GlowBerriesPlantModule.java",
        java_lines: 55,
        initializer: "ModBuildingExtensionsInitializer.java:55",
        growth: Growth::Down {
            min: DEFAULT_MIN_LENGTH,
            max: None,
        },
        harvest: Harvest::Blocks(GLOW_BERRY_BLOCKS),
    },
    // `:59`
    CropSpec {
        crop: Crop::WeepingVines,
        java: "WeepingVinesPlantModule.java",
        java_lines: 79,
        initializer: "ModBuildingExtensionsInitializer.java:59",
        growth: Growth::Down {
            min: 2,
            max: Some(HEAD_MAX_AGE),
        },
        harvest: Harvest::Blocks(WEEPING_BLOCKS),
    },
    // `:63`
    CropSpec {
        crop: Crop::TwistingVines,
        java: "TwistingVinesPlantModule.java",
        java_lines: 79,
        initializer: "ModBuildingExtensionsInitializer.java:63",
        growth: Growth::Up {
            min: 2,
            max: Some(HEAD_MAX_AGE),
        },
        harvest: Harvest::Blocks(TWISTING_BLOCKS),
    },
    // `:67`
    CropSpec {
        crop: Crop::CrimsonPlants,
        java: "CrimsonPlantsPlantModule.java",
        java_lines: 58,
        initializer: "ModBuildingExtensionsInitializer.java:67",
        growth: Growth::Bonemeal { chance: 35 },
        harvest: Harvest::AnyNonAir,
    },
    // `:71`
    CropSpec {
        crop: Crop::WarpedPlants,
        java: "WarpedPlantsPlantModule.java",
        java_lines: 58,
        initializer: "ModBuildingExtensionsInitializer.java:71",
        growth: Growth::Bonemeal { chance: 35 },
        harvest: Harvest::AnyNonAir,
    },
];

/// La ligne d'une culture — totale par construction, [`SPECS`] a treize entrées.
pub fn spec(crop: Crop) -> &'static CropSpec {
    &SPECS[crop.index()]
}

/// Les treize lignes, pour un appelant qui les énumère.
pub fn specs() -> &'static [CropSpec] {
    SPECS
}

/// Le nombre de positions de travail par défaut d'un champ, quand la culture ne
/// surcharge pas : `AbstractPlantationModule.DEFAULT_MAX_PLANTS` (`:29`), vingt.
///
/// Ré-exporté ici parce que la table s'y réfère, et pour qu'un appelant qui compte des
/// positions n'ait pas à nommer `ai_work_09`.
pub const DEFAULT_MAX_WORKING_POSITIONS: u32 = DEFAULT_MAX_PLANTS;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::facts::Pos;
    use crate::ai_work_09::facts::PlantAction;
    use crate::ai_work_09::plantation_specific::{FieldWorld, above, below};

    const BASE: Pos = Pos::new(4, 64, 4);

    /// Une colonne de `height` blocs de `block` au-dessus de la position de travail.
    fn column(block: BlockId, height: u32) -> FieldWorld {
        let mut world = FieldWorld::new();
        for step in 1..=height {
            world.set(above(BASE, step as i32), BlockState::of(block));
        }
        world
    }

    /// La même, en dessous.
    fn hanging_column(block: BlockId, height: u32) -> FieldWorld {
        let mut world = FieldWorld::new();
        for step in 1..=height {
            world.set(below(BASE, step as i32), BlockState::of(block));
        }
        world
    }

    fn action(crop: Crop, world: &FieldWorld) -> PlantAction {
        crop.module().decide_field_work(world, BASE).action()
    }

    #[test]
    fn the_thirteen_crops_are_the_thirteen_registered_modules_in_order() {
        assert_eq!(Crop::ALL.len(), 13);
        let expected = [
            "plantation_sugar_cane",
            "plantation_cactus",
            "plantation_bamboo",
            "plantation_cocoa_beans",
            "plantation_vines",
            "plantation_kelp",
            "plantation_seagrass",
            "plantation_sea_pickles",
            "plantation_glowberries",
            "plantation_weeping_vines",
            "plantation_twisting_vines",
            "plantation_crimson_plants",
            "plantation_warped_plants",
        ];
        for (index, crop) in Crop::ALL.iter().enumerate() {
            assert_eq!(crop.index(), index, "{crop:?} is out of registry order");
            assert_eq!(
                crop.extension(),
                expected[index],
                "{crop:?} does not answer the entry of its own row"
            );
            assert_eq!(crop.spec().crop, *crop, "{crop:?} spec row is another crop");
        }
    }

    #[test]
    fn the_java_of_the_thirteen_files_is_the_977_lines_of_the_brief() {
        let total: u32 = SPECS.iter().map(|spec| spec.java_lines).sum();
        assert_eq!(
            total, 977,
            "modules/specific/ is 977 lines, and the brief counts twelve files \
             because it omits WeepingVinesPlantModule.java (79)"
        );
        for spec in SPECS {
            assert!(spec.java.ends_with(".java"), "{}", spec.java);
            assert!(spec.java_lines >= 46, "{} is suspiciously short", spec.java);
        }
    }

    #[test]
    fn every_crop_extension_is_a_registered_plantation_field() {
        for crop in Crop::ALL {
            let kind = crate::manager_02::ExtensionKind::from_path(crop.extension())
                .unwrap_or_else(|| panic!("{} is not a registered extension", crop.extension()));
            assert_eq!(
                kind.field,
                crate::manager_02::Field::Plantation,
                "{} is not a plantation payload",
                crop.extension()
            );
        }
    }

    #[test]
    fn three_crops_need_no_research_and_ten_share_four_effects() {
        let mut bare = Vec::new();
        let mut jungle = Vec::new();
        let mut sea = Vec::new();
        let mut nether = Vec::new();
        let mut exotic = Vec::new();
        for crop in Crop::ALL {
            let Some(effect) = crop.research_effect() else {
                bare.push(crop);
                continue;
            };
            assert!(
                crate::research::effect::category(effect).is_some(),
                "{crop:?} names the effect {effect}, which the research data does not declare"
            );
            match effect {
                "plantationjungle" => jungle.push(crop),
                "plantationsea" => sea.push(crop),
                "plantationnether" => nether.push(crop),
                "plantationexotic" => exotic.push(crop),
                other => panic!("{crop:?} names an unexpected effect {other}"),
            }
        }
        assert_eq!(bare, vec![Crop::SugarCane, Crop::Cactus, Crop::SeaPickle]);
        assert_eq!(jungle, vec![Crop::Bamboo, Crop::Cocoa, Crop::Vine]);
        assert_eq!(sea, vec![Crop::Kelp, Crop::Seagrass]);
        assert_eq!(
            nether,
            vec![
                Crop::WeepingVines,
                Crop::TwistingVines,
                Crop::CrimsonPlants,
                Crop::WarpedPlants
            ]
        );
        assert_eq!(exotic, vec![Crop::GlowBerries]);
    }

    #[test]
    fn the_thirteen_modules_state_three_tools_and_no_other() {
        let axes: Vec<Crop> = Crop::ALL
            .iter()
            .copied()
            .filter(|crop| crop.tool() == Tool::Axe)
            .collect();
        let shears: Vec<Crop> = Crop::ALL
            .iter()
            .copied()
            .filter(|crop| crop.tool() == Tool::Shears)
            .collect();
        assert_eq!(axes, vec![Crop::Bamboo, Crop::Cocoa]);
        assert_eq!(shears, vec![Crop::Vine]);
        let hands = Crop::ALL
            .iter()
            .filter(|crop| crop.tool() == Tool::None)
            .count();
        assert_eq!(hands, 10, "ten crops declare ModEquipmentTypes.none");
    }

    #[test]
    fn the_working_position_limit_is_twenty_121_and_ten() {
        assert_eq!(DEFAULT_MAX_WORKING_POSITIONS, 20);
        for crop in Crop::ALL {
            let expected = match crop {
                // BoneMealedPlantModule.java:181-184 asks for an 11 x 11 field
                Crop::Seagrass | Crop::CrimsonPlants | Crop::WarpedPlants => 121,
                // SeapicklePlantModule.java:97-101 caps at ten
                Crop::SeaPickle => 10,
                _ => 20,
            };
            assert_eq!(crop.max_working_positions(), expected, "{crop:?}");
        }
    }

    #[test]
    fn the_action_limit_follows_the_five_families() {
        for crop in Crop::ALL {
            let expected = match crop.growth() {
                Growth::Up { .. } | Growth::Down { .. } => 10,
                Growth::Bonemeal { .. } => 1,
                Growth::Share { .. } | Growth::LogSide => 5,
            };
            assert_eq!(crop.action_limit(), expected, "{crop:?}");
        }
    }

    #[test]
    fn a_field_asks_for_a_quarter_stack_of_the_crop() {
        // `(maxStack + 3) / 4` with a 64 stack is 16, for every one of the thirteen.
        for crop in Crop::ALL {
            assert_eq!(crop.plants_to_request(), 16, "{crop:?}");
        }
    }

    #[test]
    fn four_crops_carry_a_maximum_height_and_the_others_do_not() {
        let with_max: Vec<(Crop, Option<u32>)> = Crop::ALL
            .iter()
            .copied()
            .map(|crop| (crop, crop.max_length()))
            .filter(|(_, max)| max.is_some())
            .collect();
        assert_eq!(
            with_max,
            vec![
                (Crop::Bamboo, Some(BAMBOO_MAX_HEIGHT)),
                (Crop::Kelp, Some(HEAD_MAX_AGE)),
                (Crop::WeepingVines, Some(HEAD_MAX_AGE)),
                (Crop::TwistingVines, Some(HEAD_MAX_AGE)),
            ],
            "four crops carry a maximum, not five"
        );
        // ... and the ones that do not are exactly the six that go through the simple
        // `canHarvest` branch (`UpwardsGrowingPlantModule.java:158-162`).
        assert_eq!(Crop::SugarCane.max_length(), None);
        assert_eq!(Crop::Cactus.max_length(), None);
        assert_eq!(Crop::GlowBerries.max_length(), None);
    }

    #[test]
    fn the_minimum_length_is_three_except_for_the_four_overrides() {
        for crop in Crop::ALL {
            let expected = match crop {
                // BambooPlantModule.java:30, 56-60
                Crop::Bamboo => Some(6),
                // KelpPlantModule.java:44, :68-72 ; TwistingVinesPlantModule.java:33
                Crop::Kelp | Crop::TwistingVines => Some(2),
                // WeepingVinesPlantModule.java:42
                Crop::WeepingVines => Some(2),
                // le défaut des deux familles de colonne, `:32`
                Crop::SugarCane | Crop::Cactus | Crop::GlowBerries => Some(DEFAULT_MIN_LENGTH),
                _ => None,
            };
            assert_eq!(crop.min_length(), expected, "{crop:?}");
        }
    }

    #[test]
    fn a_column_one_block_short_of_the_minimum_is_not_harvested() {
        for crop in Crop::ALL {
            let Some(min) = crop.min_length() else {
                continue;
            };
            let Some(block) = first_harvest_block(crop) else {
                continue;
            };
            let short = column_of(crop, block, min - 1);
            assert_eq!(
                action(crop, &short),
                PlantAction::None,
                "{crop:?} harvests a column of {} blocks, one short of {min}",
                min - 1
            );
            let ready = column_of(crop, block, min);
            assert_eq!(
                action(crop, &ready),
                PlantAction::Harvest,
                "{crop:?} refuses to harvest a column of {min} blocks"
            );
        }
    }

    #[test]
    fn every_block_the_table_declares_harvestable_is_harvested() {
        for crop in Crop::ALL {
            let (blocks, in_water) = match crop.harvest() {
                Harvest::Blocks(blocks) => (blocks, false),
                Harvest::Waterlogged(blocks) => (blocks, true),
                _ => continue,
            };
            for block in blocks {
                let state = if in_water {
                    BlockState::water(*block)
                } else {
                    BlockState::of(*block)
                };
                assert!(
                    crop.accepts_harvest(state),
                    "{crop:?} refuses {block}, which its own table lists"
                );
                // ... et le module le récolte vraiment, à la hauteur de son seuil : pour
                // une colonne il faut la remplir, au-dessus du sol ou sous le plafond.
                let world = match crop.growth() {
                    Growth::Up { min, .. } => column(*block, min),
                    Growth::Down { min, .. } => hanging_column(*block, min),
                    Growth::Share { .. } | Growth::LogSide => FieldWorld::new().with(BASE, state),
                    Growth::Bonemeal { .. } => FieldWorld::new().with(above(BASE, 1), state),
                };
                assert_eq!(
                    action(crop, &world),
                    PlantAction::Harvest,
                    "{crop:?} does not harvest {block}, which its table lists"
                );
            }
        }
    }

    #[test]
    fn a_block_outside_the_table_is_cleared_and_not_harvested() {
        let stone = BlockId::of("minecraft:stone");
        for crop in Crop::ALL {
            // La famille bonemealée n'a pas d'action `CLEAR` du tout : elle récolte,
            // bonemeale, ou ne fait rien (`BoneMealedPlantModule.java:78-92`).
            if matches!(crop.growth(), Growth::Bonemeal { .. }) {
                assert!(crop.chance().is_some(), "{crop:?}");
                continue;
            }
            // Chaque famille regarde une case différente : au-dessus pour une colonne
            // montante et pour un champ bonemealé, en dessous pour une descendante, et la
            // position de travail elle-même pour la vigne et le cacao.
            let at = match crop.growth() {
                Growth::Up { .. } | Growth::Bonemeal { .. } => above(BASE, 1),
                Growth::Down { .. } => below(BASE, 1),
                Growth::Share { .. } | Growth::LogSide => BASE,
            };
            let world = FieldWorld::new().with(at, BlockState::of(stone));
            assert_eq!(
                action(crop, &world),
                PlantAction::Clear,
                "{crop:?} treats stone as its crop"
            );
        }
    }

    #[test]
    fn a_bonemealed_field_harvests_anything_above_and_bone_meals_air() {
        for crop in [Crop::CrimsonPlants, Crop::WarpedPlants] {
            let fruit = FieldWorld::new().with(above(BASE, 1), BlockState::of(BlockId::CACTUS));
            assert_eq!(action(crop, &fruit), PlantAction::Harvest, "{crop:?}");
            assert_eq!(
                action(crop, &FieldWorld::new()),
                PlantAction::Bonemeal,
                "{crop:?} does not bone-meal bare soil"
            );
        }
    }

    #[test]
    fn a_seagrass_is_harvested_only_in_water() {
        // Hors de l'eau l'herbe marine n'est ni récoltable ni bonemealable : la famille
        // bonemealée n'a pas de `CLEAR`, donc elle ne fait rien et le dit.
        let dry = FieldWorld::new().with(above(BASE, 1), BlockState::of(BlockId::SEAGRASS));
        let answer = Crop::Seagrass.module().decide_field_work(&dry, BASE);
        assert_eq!(answer.action(), PlantAction::None);
        assert_eq!(
            answer.why,
            Some(
                crate::ai_work_09::plantation_specific::Refusal::NothingToBonemeal {
                    at: above(BASE, 1)
                }
            )
        );
        let wet = FieldWorld::new().with(above(BASE, 1), BlockState::water(BlockId::SEAGRASS));
        assert_eq!(action(Crop::Seagrass, &wet), PlantAction::Harvest);
        // Un bloc d'eau au-dessus du sol : c'est là que le bonemeal s'applique
        // (`SeagrassPlantModule.java:56-60` remonte d'un bloc dans `applyBonemeal`).
        let water = FieldWorld::new().with(above(BASE, 1), BlockState::of(BlockId::WATER));
        assert_eq!(action(Crop::Seagrass, &water), PlantAction::Bonemeal);
    }

    #[test]
    fn a_sea_pickle_is_ripe_at_four_and_bone_mealed_below() {
        for pickles in 1..MAX_PICKLES {
            let world = FieldWorld::new().with(
                above(BASE, 1),
                BlockState::of(BlockId::SEA_PICKLE).with_pickles(pickles),
            );
            assert_eq!(
                action(Crop::SeaPickle, &world),
                PlantAction::Bonemeal,
                "{pickles} pickles should be grown, not harvested"
            );
        }
        let ripe = FieldWorld::new().with(
            above(BASE, 1),
            BlockState::of(BlockId::SEA_PICKLE).with_pickles(MAX_PICKLES),
        );
        assert_eq!(action(Crop::SeaPickle, &ripe), PlantAction::Harvest);
        // The `else` branch of `SeapicklePlantModule.java:80-88` is the family default:
        // any non-air block is "harvestable", a stone included.
        let stone = FieldWorld::new().with(
            above(BASE, 1),
            BlockState::of(BlockId::of("minecraft:stone")),
        );
        assert_eq!(action(Crop::SeaPickle, &stone), PlantAction::Harvest);
    }

    #[test]
    fn cocoa_is_harvested_only_at_its_last_age() {
        let young = FieldWorld::new().with(BASE, BlockState::of(BlockId::COCOA).with_age(1));
        assert_eq!(action(Crop::Cocoa, &young), PlantAction::None);
        let ripe = FieldWorld::new().with(BASE, BlockState::of(BlockId::COCOA).with_age(2));
        assert_eq!(action(Crop::Cocoa, &ripe), PlantAction::Harvest);
        let air = FieldWorld::new().with(BASE, BlockState::of(BlockId::AIR));
        assert_eq!(action(Crop::Cocoa, &air), PlantAction::Plant);
    }

    #[test]
    fn the_vine_is_harvested_where_it_stands_and_planted_on_air() {
        let vine = FieldWorld::new().with(BASE, BlockState::of(BlockId::VINE));
        assert_eq!(action(Crop::Vine, &vine), PlantAction::Harvest);
        let air = FieldWorld::new();
        assert_eq!(action(Crop::Vine, &air), PlantAction::Plant);
        assert_eq!(Crop::Vine.minimum_percent(), Some(20));
    }

    #[test]
    fn the_bonemeal_chance_is_fifty_except_for_the_two_nether_plants() {
        for crop in Crop::ALL {
            let expected = match crop {
                Crop::CrimsonPlants | Crop::WarpedPlants => Some(35),
                Crop::Seagrass | Crop::SeaPickle => Some(50),
                _ => None,
            };
            assert_eq!(crop.chance(), expected, "{crop:?}");
        }
    }

    #[test]
    fn the_five_paired_crops_keep_both_halves_of_their_block() {
        // The specific files cite both halves of each pair, and the table keeps both:
        // a head and its plant half are the same crop to the module.
        for crop in [
            Crop::Bamboo,
            Crop::Kelp,
            Crop::GlowBerries,
            Crop::WeepingVines,
            Crop::TwistingVines,
        ] {
            let Harvest::Blocks(blocks) = crop.harvest() else {
                panic!("{crop:?} is not a listed-block crop");
            };
            assert_eq!(blocks.len(), 2, "{crop:?}");
            assert_ne!(blocks[0], blocks[1], "{crop:?}");
        }
    }

    #[test]
    fn every_measured_constant_names_the_java_line_that_reads_it() {
        // Les six valeurs que le port mesure lui-même (quatre viennent de vanilla) ont
        // chacune un champ `source`, et il cite un fichier et une ligne.
        for source in [
            DEFAULT_MIN_LENGTH_SOURCE,
            DEFAULT_CHANCE_SOURCE,
            BAMBOO_MAX_HEIGHT_SOURCE,
            HEAD_MAX_AGE_SOURCE,
            MAX_PICKLES_SOURCE,
            COCOA_RIPE_AGE_SOURCE,
        ] {
            assert!(
                source.contains(".java:"),
                "{source} cites no file and no line"
            );
        }
        assert_eq!(DEFAULT_MIN_LENGTH, 3);
        assert_eq!(DEFAULT_CHANCE, 50);
        assert_eq!(BAMBOO_MAX_HEIGHT, 16);
        assert_eq!(HEAD_MAX_AGE, 25);
        assert_eq!(MAX_PICKLES, 4);
        assert_eq!(COCOA_RIPE_AGE, 2);
    }

    /// Le premier bloc récoltable d'une culture à colonne, pour les tests de seuil.
    fn first_harvest_block(crop: Crop) -> Option<BlockId> {
        match crop.harvest() {
            Harvest::Blocks(blocks) => blocks.first().copied(),
            _ => None,
        }
    }

    /// Une colonne du bon sens (montante ou descendante) pour cette culture.
    fn column_of(crop: Crop, block: BlockId, height: u32) -> FieldWorld {
        match crop.growth() {
            Growth::Up { .. } => column(block, height),
            Growth::Down { .. } => hanging_column(block, height),
            _ => FieldWorld::new(),
        }
    }
}
