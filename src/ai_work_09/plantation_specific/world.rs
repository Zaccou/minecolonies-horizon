//! Le monde tel que les treize modules de plantation **spécifiques** le lisent : un
//! identifiant de bloc par position, les propriétés d'état que Java interroge dessus,
//! et un tirage injectable pour les deux modules qui en jettent un.
//!
//! ## Pourquoi un modèle à soi, et pas `crate::ai::facts::Blocks`
//!
//! [`crate::ai::facts::Blocks`] répond cinq genres de bloc — air, fluide, solide,
//! baril, indestructible — ce qui suffit au mineur, au composteur et au bâtisseur.
//! Un module de plantation demande **beaucoup plus précis** : il compare des blocs
//! nommés (`Blocks.BAMBOO`, `Blocks.JUNGLE_LOG`, `Blocks.SEA_PICKLE`), et il lit des
//! propriétés d'état (`CocoaBlock.AGE`, `SeaPickleBlock.PICKLES`,
//! `HorizontalDirectionalBlock.FACING`, les cinq faces de `VineBlock`). Réduire un
//! bambou à « solide » rendrait les treize règles impossibles à écrire.
//!
//! **Il n'y a pas de classe de bloc dans ce port** : Java compare des `Block`, le port
//! compare des identifiants d'enregistrement. [`BlockId`] et [`ItemId`] sont ces
//! identifiants, avec les constantes des blocs vanilla que les treize modules
//! nomment, et **la ligne Java qui les nomme** au-dessus de chacune.
//!
//! ## Ce que le modèle ne dit pas, et qui est dit ailleurs
//!
//! - **la forme d'un bloc** : `MultifaceBlock.canAttachTo` demande `isFaceSturdy`, une
//!   donnée de forme que ce dépôt ne porte pas. [`super::family::percentage`] la réduit
//!   à « plein et non fluide », et `MANQUANT.md` §3 le dit.
//! - **les valeurs vanilla des constantes de bloc** (`BambooStalkBlock.MAX_HEIGHT`,
//!   `GrowingPlantHeadBlock.MAX_AGE`, `SeaPickleBlock.MAX_PICKLES`) : le Java les
//!   appelle, les sources fournies ne les contiennent pas. Chaque constante du port
//!   porte donc la ligne qui **l'appelle** et `MANQUANT.md` §3 dit d'où vient le nombre.

use std::fmt;

use crate::ai::facts::Pos;

// ---------------------------------------------------------------------------------
// Identifiants
// ---------------------------------------------------------------------------------

/// Un bloc, réduit à son identifiant d'enregistrement.
///
/// Java référence : `net.minecraft.world.level.block.Blocks` — les treize modules
/// comparent des `Block` par identité (`blockState.getBlock() == Blocks.BAMBOO`,
/// `BambooPlantModule.java:53`). Le port compare l'identifiant, qui est la même
/// identité sans la classe.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockId(&'static str);

impl BlockId {
    /// L'identifiant tel qu'il s'écrit dans un registre (`minecraft:bamboo`).
    pub const fn of(path: &'static str) -> BlockId {
        BlockId(path)
    }

    /// L'identifiant lisible, pour un journal ou un refus.
    pub const fn path(self) -> &'static str {
        self.0
    }

    /// `blockState.isAir()`.
    pub fn is_air(self) -> bool {
        self == BlockId::AIR
    }

    /// `blockState.is(BlockTags.SAND)` : les deux sables du tag
    /// (`CactusBlock.canSurvive`, voir [`super::crops::cactus::SOIL_TAG`]).
    pub fn is_sand(self) -> bool {
        self == BlockId::SAND || self == BlockId::RED_SAND
    }

    /// `Blocks.AIR`.
    pub const AIR: BlockId = BlockId::of("minecraft:air");
    /// `Blocks.WATER` — `KelpPlantModule.java:59`, `SeagrassPlantModule.java:77`.
    pub const WATER: BlockId = BlockId::of("minecraft:water");
    /// `Blocks.BAMBOO` — `BambooPlantModule.java:53`.
    pub const BAMBOO: BlockId = BlockId::of("minecraft:bamboo");
    /// `Blocks.BAMBOO_SAPLING` — `BambooPlantModule.java:53`.
    pub const BAMBOO_SAPLING: BlockId = BlockId::of("minecraft:bamboo_sapling");
    /// `Blocks.CACTUS` — `CactusPlantModule.java:38`.
    pub const CACTUS: BlockId = BlockId::of("minecraft:cactus");
    /// `Blocks.COCOA` — `CocoaPlantModule.java:74`, `:81`.
    pub const COCOA: BlockId = BlockId::of("minecraft:cocoa");
    /// `Blocks.JUNGLE_LOG` — `CocoaPlantModule.java:56`.
    pub const JUNGLE_LOG: BlockId = BlockId::of("minecraft:jungle_log");
    /// `Blocks.SUGAR_CANE` — `SugarCanePlantModule.java:38`.
    pub const SUGAR_CANE: BlockId = BlockId::of("minecraft:sugar_cane");
    /// `Blocks.KELP` — `KelpPlantModule.java:65`.
    pub const KELP: BlockId = BlockId::of("minecraft:kelp");
    /// `Blocks.KELP_PLANT` — `KelpPlantModule.java:65`.
    pub const KELP_PLANT: BlockId = BlockId::of("minecraft:kelp_plant");
    /// `Blocks.SEAGRASS` — `SeagrassPlantModule.java:71`.
    pub const SEAGRASS: BlockId = BlockId::of("minecraft:seagrass");
    /// `Blocks.TALL_SEAGRASS` — `SeagrassPlantModule.java:71`.
    pub const TALL_SEAGRASS: BlockId = BlockId::of("minecraft:tall_seagrass");
    /// `Blocks.SEA_PICKLE` — `SeapicklePlantModule.java:78`.
    pub const SEA_PICKLE: BlockId = BlockId::of("minecraft:sea_pickle");
    /// `Blocks.CAVE_VINES` — `GlowBerriesPlantModule.java:41`.
    pub const CAVE_VINES: BlockId = BlockId::of("minecraft:cave_vines");
    /// `Blocks.CAVE_VINES_PLANT` — `GlowBerriesPlantModule.java:41`.
    pub const CAVE_VINES_PLANT: BlockId = BlockId::of("minecraft:cave_vines_plant");
    /// `Blocks.VINE` — `VinePlantModule.java:71`.
    pub const VINE: BlockId = BlockId::of("minecraft:vine");
    /// `Blocks.TWISTING_VINES` — `TwistingVinesPlantModule.java:53`.
    pub const TWISTING_VINES: BlockId = BlockId::of("minecraft:twisting_vines");
    /// `Blocks.TWISTING_VINES_PLANT` — `TwistingVinesPlantModule.java:53`.
    pub const TWISTING_VINES_PLANT: BlockId = BlockId::of("minecraft:twisting_vines_plant");
    /// `Blocks.WEEPING_VINES` — `WeepingVinesPlantModule.java:53`.
    pub const WEEPING_VINES: BlockId = BlockId::of("minecraft:weeping_vines");
    /// `Blocks.WEEPING_VINES_PLANT` — `WeepingVinesPlantModule.java:53`.
    pub const WEEPING_VINES_PLANT: BlockId = BlockId::of("minecraft:weeping_vines_plant");
    /// `Blocks.SAND`, l'un des deux blocs du tag `minecraft:sand`.
    pub const SAND: BlockId = BlockId::of("minecraft:sand");
    /// `Blocks.RED_SAND`, l'autre.
    pub const RED_SAND: BlockId = BlockId::of("minecraft:red_sand");
}

impl fmt::Display for BlockId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// Un item, réduit à son identifiant d'enregistrement.
///
/// Java référence : `AbstractPlantationModule.item` (`:44`) et `getItem()` (`:75-79`) —
/// ce que le module plante, récolte et demande. `net.minecraft.world.item.Items` pour
/// les treize, `ModItems.compost` pour le compost des champs bonemealés
/// (`BoneMealedPlantModule.java:189`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemId(&'static str);

impl ItemId {
    /// L'identifiant tel qu'il s'écrit dans un registre.
    pub const fn of(path: &'static str) -> ItemId {
        ItemId(path)
    }

    /// L'identifiant lisible.
    pub const fn path(self) -> &'static str {
        self.0
    }

    /// `new ItemStack(item).getMaxStackSize()` (`AbstractPlantationModule.java:82-84`).
    ///
    /// Les treize items de culture de cette tranche sont tous empilables par 64 dans vanilla :
    /// c'est une constante, et `MANQUANT.md` §3 dit pourquoi elle n'est pas lue.
    pub const fn max_stack_size(self) -> u32 {
        STACK_SIZE
    }

    /// `Items.BONE_MEAL` — `BoneMealedPlantModule.java:189`,
    /// `SeagrassPlantModule.java:85`.
    pub const BONE_MEAL: ItemId = ItemId::of("minecraft:bone_meal");
    /// `ModItems.compost` (`ModItemsInitializer.java:258`) —
    /// `BoneMealedPlantModule.java:189`.
    pub const COMPOST: ItemId = ItemId::of("minecolonies:compost");
    /// `Items.BAMBOO` — `ModBuildingExtensionsInitializer.java:33`.
    pub const BAMBOO: ItemId = ItemId::of("minecraft:bamboo");
    /// `Items.CACTUS` — `ModBuildingExtensionsInitializer.java:30`.
    pub const CACTUS: ItemId = ItemId::of("minecraft:cactus");
    /// `Items.COCOA_BEANS` — `ModBuildingExtensionsInitializer.java:37`.
    pub const COCOA_BEANS: ItemId = ItemId::of("minecraft:cocoa_beans");
    /// `Items.SUGAR_CANE` — `ModBuildingExtensionsInitializer.java:27`.
    pub const SUGAR_CANE: ItemId = ItemId::of("minecraft:sugar_cane");
    /// `Items.KELP` — `ModBuildingExtensionsInitializer.java:43`.
    pub const KELP: ItemId = ItemId::of("minecraft:kelp");
    /// `Items.SEAGRASS` — `ModBuildingExtensionsInitializer.java:47`.
    pub const SEAGRASS: ItemId = ItemId::of("minecraft:seagrass");
    /// `Items.SEA_PICKLE` — `ModBuildingExtensionsInitializer.java:51`.
    pub const SEA_PICKLE: ItemId = ItemId::of("minecraft:sea_pickle");
    /// `Items.GLOW_BERRIES` — `ModBuildingExtensionsInitializer.java:55`.
    pub const GLOW_BERRIES: ItemId = ItemId::of("minecraft:glow_berries");
    /// `Items.VINE` — `ModBuildingExtensionsInitializer.java:40`.
    pub const VINE: ItemId = ItemId::of("minecraft:vine");
    /// `Items.TWISTING_VINES` — `ModBuildingExtensionsInitializer.java:63`.
    pub const TWISTING_VINES: ItemId = ItemId::of("minecraft:twisting_vines");
    /// `Items.WEEPING_VINES` — `ModBuildingExtensionsInitializer.java:59`.
    pub const WEEPING_VINES: ItemId = ItemId::of("minecraft:weeping_vines");
    /// `Items.CRIMSON_FUNGUS` — `ModBuildingExtensionsInitializer.java:67`.
    pub const CRIMSON_FUNGUS: ItemId = ItemId::of("minecraft:crimson_fungus");
    /// `Items.WARPED_FUNGUS` — `ModBuildingExtensionsInitializer.java:71`.
    pub const WARPED_FUNGUS: ItemId = ItemId::of("minecraft:warped_fungus");
}

/// La taille de pile par défaut de vanilla (`Item.Properties.stacksTo(64)`).
///
/// `AbstractPlantationModule.getPlantsToRequest` (`:82-84`) la divise par quatre :
/// `ceil(64 / 4) = 16`, ce que les treize modules demandent.
pub const STACK_SIZE: u32 = 64;

// ---------------------------------------------------------------------------------
// Directions
// ---------------------------------------------------------------------------------

/// `net.minecraft.core.Direction` : les six sens que les modules nomment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Direction {
    /// `Direction.DOWN`.
    Down,
    /// `Direction.UP`.
    Up,
    /// `Direction.NORTH` — aussi le défaut de `HorizontalDirectionalBlock.FACING`.
    #[default]
    North,
    /// `Direction.SOUTH`.
    South,
    /// `Direction.WEST`.
    West,
    /// `Direction.EAST`.
    East,
}

impl Direction {
    /// Le nom Java, pour un journal.
    pub const fn java(self) -> &'static str {
        match self {
            Direction::Down => "DOWN",
            Direction::Up => "UP",
            Direction::North => "NORTH",
            Direction::South => "SOUTH",
            Direction::West => "WEST",
            Direction::East => "EAST",
        }
    }

    /// `BlockPos.relative(direction)`.
    pub fn relative(self, pos: Pos) -> Pos {
        match self {
            Direction::Down => below(pos, 1),
            Direction::Up => above(pos, 1),
            Direction::North => north(pos),
            Direction::South => south(pos),
            Direction::West => west(pos),
            Direction::East => east(pos),
        }
    }
}

/// `BlockPosUtil.directionFromDelta` (`api/util/BlockPosUtil.java:826-864`).
///
/// Le port copie l'ordre **et le défaut** : un delta qui n'est sur aucun axe rend
/// `Direction.NORTH` (`:862`), parce que Java l'écrit ainsi. Le cacao ne lui passe que
/// des deltas horizontaux d'un bloc (`CocoaPlantModule.java:57-59`), donc le défaut ne
/// tire jamais ; une autre culture qui l'appellerait autrement hériterait du même
/// défaut, et c'est le comportement Java.
pub fn direction_from_delta(x: i32, y: i32, z: i32) -> Direction {
    if x == 0 {
        if y == 0 {
            if z > 0 {
                return Direction::South; // :832-835
            }
            if z < 0 {
                return Direction::North; // :837-840
            }
        } else if z == 0 {
            if y > 0 {
                return Direction::Up; // :844-847
            }
            return Direction::Down; // :849
        }
    } else if y == 0 && z == 0 {
        if x > 0 {
            return Direction::East; // :854-857
        }
        return Direction::West; // :859
    }
    Direction::North // :862
}

/// `BlockPos.above(int)`.
pub fn above(pos: Pos, n: i32) -> Pos {
    Pos::new(pos.x, pos.y + n, pos.z)
}

/// `BlockPos.below(int)`.
pub fn below(pos: Pos, n: i32) -> Pos {
    Pos::new(pos.x, pos.y - n, pos.z)
}

/// `BlockPos.north()`.
pub fn north(pos: Pos) -> Pos {
    Pos::new(pos.x, pos.y, pos.z - 1)
}

/// `BlockPos.south()`.
pub fn south(pos: Pos) -> Pos {
    Pos::new(pos.x, pos.y, pos.z + 1)
}

/// `BlockPos.west()`.
pub fn west(pos: Pos) -> Pos {
    Pos::new(pos.x - 1, pos.y, pos.z)
}

/// `BlockPos.east()`.
pub fn east(pos: Pos) -> Pos {
    Pos::new(pos.x + 1, pos.y, pos.z)
}

/// Les quatre voisins horizontaux, dans l'ordre où Java les énumère.
///
/// Java référence : `List.of(position.north(), position.south(), position.west(),
/// position.east())` — `TreeSidePlantModule.java:161`, `CocoaPlantModule.java:55`,
/// `PercentageHarvestPlantModule.java:155`, `UpwardsGrowingPlantModule.java:225`.
/// L'ordre compte : `findFirst` rend le premier qui convient.
pub fn horizontal_neighbours(pos: Pos) -> [Pos; 4] {
    [north(pos), south(pos), west(pos), east(pos)]
}

// ---------------------------------------------------------------------------------
// États de bloc
// ---------------------------------------------------------------------------------

/// `net.minecraft.world.level.material.Fluid` : ce que la question
/// `blockState.getFluidState().is(Fluids.WATER)` (`SeagrassPlantModule.java:71`)
/// demande.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Fluid {
    /// `Fluids.EMPTY`.
    #[default]
    Empty,
    /// `Fluids.WATER` — le seul que les treize modules nomment.
    Water,
}

/// `VineBlock.UP` / `NORTH` / `SOUTH` / `WEST` / `EAST`
/// (`VinePlantModule.java:55-59`) : les cinq faces qu'une vigne peut tenir.
///
/// Java les calcule une fois, à la plantation, par
/// `VineBlock.isAcceptableNeighbour(world, workPosition.<face>(), Direction.<FACE>)`.
/// Le port porte le résultat de ces cinq appels, pas la forme des voisins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VineSides {
    /// `VineBlock.UP`.
    pub up: bool,
    /// `VineBlock.NORTH`.
    pub north: bool,
    /// `VineBlock.SOUTH`.
    pub south: bool,
    /// `VineBlock.WEST`.
    pub west: bool,
    /// `VineBlock.EAST`.
    pub east: bool,
}

impl VineSides {
    /// Aucune face : l'état d'une vigne qui ne tient à rien.
    pub const NONE: VineSides = VineSides {
        up: false,
        north: false,
        south: false,
        west: false,
        east: false,
    };

    /// Pose une face, comme `blockState.setValue(VineBlock.X, true)`.
    pub fn with(mut self, direction: Direction, attached: bool) -> VineSides {
        match direction {
            Direction::Up => self.up = attached,
            Direction::North => self.north = attached,
            Direction::South => self.south = attached,
            Direction::West => self.west = attached,
            Direction::East => self.east = attached,
            // `VineBlock` n'a pas de face vers le bas : `setValue` lèverait, Java ne
            // l'appelle jamais (`VinePlantModule.java:55-59`).
            Direction::Down => {}
        }
        self
    }

    /// Combien de faces tiennent.
    pub fn count(self) -> u32 {
        [self.up, self.north, self.south, self.west, self.east]
            .iter()
            .filter(|attached| **attached)
            .count() as u32
    }
}

/// Un état de bloc, réduit aux propriétés que ces treize modules lisent.
///
/// Java référence : `BlockState` tel que `world.getBlockState(pos)` le rend, puis
/// `getBlock()` et les propriétés nommées par chaque module. Le port ne garde que ces
/// propriétés-là, une par champ, et chaque champ dit **quelle ligne la lit** :
///
/// | Champ | Propriété Java | Lu par |
/// | --- | --- | --- |
/// | `id` | `getBlock()` | les treize |
/// | `age` | `CocoaBlock.AGE`, `GrowingPlantHeadBlock.AGE` | `CocoaPlantModule.java:83` |
/// | `pickles` | `SeaPickleBlock.PICKLES` | `SeapicklePlantModule.java:80-92` |
/// | `fluid` | `getFluidState()` | `SeagrassPlantModule.java:71` |
/// | `facing` | `HorizontalDirectionalBlock.FACING` | `CocoaPlantModule.java:60` |
/// | `vine` | `VineBlock.UP/NORTH/SOUTH/WEST/EAST` | `VinePlantModule.java:55-59` |
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BlockState {
    /// `getBlock()`.
    pub id: BlockId,
    /// `CocoaBlock.AGE` (0 à 2) et `GrowingPlantHeadBlock.AGE` (0 à 25) : le même
    /// entier, deux propriétés vanilla de même nom.
    pub age: u8,
    /// `SeaPickleBlock.PICKLES`, de 1 à `MAX_PICKLES` : le défaut vanilla est 1.
    pub pickles: u8,
    /// `getFluidState()`.
    pub fluid: Fluid,
    /// `HorizontalDirectionalBlock.FACING` : le défaut vanilla est `NORTH`.
    pub facing: Direction,
    /// Les cinq faces de `VineBlock`.
    pub vine: VineSides,
}

impl BlockState {
    /// L'état par défaut d'un bloc : âge 0, une seule pickle, pas de fluide, face au
    /// nord, aucune face de vigne. Ce sont les défauts vanilla de ces propriétés.
    pub const fn of(id: BlockId) -> BlockState {
        BlockState {
            id,
            age: 0,
            pickles: 1,
            fluid: Fluid::Empty,
            facing: Direction::North,
            vine: VineSides::NONE,
        }
    }

    /// Un bloc qui est **aussi** de l'eau : `getFluidState().is(Fluids.WATER)`. Une
    /// algue ou une herbe marine est dans cet état, un bloc de verre ne l'est pas.
    pub const fn water(id: BlockId) -> BlockState {
        let mut state = BlockState::of(id);
        state.fluid = Fluid::Water;
        state
    }

    /// `blockState.setValue(AGE, n)`.
    pub const fn with_age(mut self, age: u8) -> BlockState {
        self.age = age;
        self
    }

    /// `blockState.setValue(PICKLES, n)`.
    pub const fn with_pickles(mut self, pickles: u8) -> BlockState {
        self.pickles = pickles;
        self
    }

    /// `blockState.setValue(FACING, direction)`.
    pub const fn with_facing(mut self, facing: Direction) -> BlockState {
        self.facing = facing;
        self
    }

    /// `blockState.setValue(VineBlock.X, b)` pour les cinq faces.
    pub const fn with_vine(mut self, vine: VineSides) -> BlockState {
        self.vine = vine;
        self
    }

    /// `blockState.isAir()`.
    pub fn is_air(&self) -> bool {
        self.id.is_air()
    }

    /// `blockState.getFluidState().is(Fluids.WATER)`.
    pub fn is_water(&self) -> bool {
        self.fluid == Fluid::Water
    }

    /// La réduction du port de `MultifaceBlock.canAttachTo` : le bloc voisin est plein
    /// (ni air, ni fluide) et peut donc tenir une face. Voir `MANQUANT.md` §3.
    pub fn is_sturdy_support(&self) -> bool {
        !self.is_air() && self.fluid == Fluid::Empty
    }
}

// ---------------------------------------------------------------------------------
// Le monde
// ---------------------------------------------------------------------------------

/// Ce que les modules lisent du niveau : `world.getBlockState(pos)` et rien d'autre.
///
/// Java reçoit le `Level` et peut tout lui demander ; le port ne garde que les positions
/// que l'appelant a remplies. Une position que personne n'a renseignée rend
/// [`BlockState::of`]`(`[`BlockId::AIR`]`)`, ce que `Level.getBlockState` rend aussi
/// pour l'air — et c'est faux pour un chunk déchargé, que ce modèle ne sait pas
/// distinguer (voir `MANQUANT.md` §3).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FieldWorld {
    blocks: Vec<(Pos, BlockState)>,
}

impl FieldWorld {
    /// Un monde vide : tout est de l'air.
    pub fn new() -> FieldWorld {
        FieldWorld::default()
    }

    /// Renseigne une position. Java n'a pas d'équivalent : c'est l'appelant qui
    /// remplit le monde au lieu de le lire.
    pub fn set(&mut self, pos: Pos, state: BlockState) {
        if let Some(slot) = self.blocks.iter_mut().find(|(at, _)| *at == pos) {
            slot.1 = state;
            return;
        }
        self.blocks.push((pos, state));
    }

    /// La même chose, en chaîne, pour un test qui monte un décor.
    pub fn with(mut self, pos: Pos, state: BlockState) -> FieldWorld {
        self.set(pos, state);
        self
    }

    /// `world.getBlockState(pos)`.
    pub fn at(&self, pos: Pos) -> BlockState {
        self.blocks
            .iter()
            .find(|(at, _)| *at == pos)
            .map(|(_, state)| *state)
            .unwrap_or_else(|| BlockState::of(BlockId::AIR))
    }
}

impl From<Vec<(Pos, BlockState)>> for FieldWorld {
    fn from(blocks: Vec<(Pos, BlockState)>) -> FieldWorld {
        FieldWorld { blocks }
    }
}

// ---------------------------------------------------------------------------------
// Le tirage
// ---------------------------------------------------------------------------------

/// `java.util.Random.nextFloat()`, `nextInt(origin, bound)` et `Collections.shuffle`.
///
/// Java référence : `UpwardsGrowingPlantModule.java:155-156` et
/// `DownwardsGrowingPlantModule.java:155-156` (`random.nextFloat() < chance`),
/// `BoneMealedPlantModule.java:133`, `:138` (`random.nextFloat()`,
/// `random.nextInt(0, size)`) et `CollectorUtils.toShuffledList` (`Collections.shuffle`).
///
/// **Java ne fixe pas la graine** : `new Random()` (`:56`, `:54`, `:37`) et
/// `Collections.shuffle` sans `Random` prennent l'horloge. Un test qui vérifierait une
/// suite de tirages contre Java serait donc faux ; le port injecte le tirage et vérifie
/// les **branches** (le seuil de pourcentage, l'index choisi), pas la suite.
pub trait Draw {
    /// `random.nextFloat()`, dans `[0, 1)`.
    fn next_float(&mut self) -> f32;

    /// `random.nextInt(origin, bound)` avec `origin` = 0 : dans `[0, bound)`.
    fn next_index(&mut self, bound: usize) -> usize;

    /// `Collections.shuffle(list)` : mélange en place.
    fn shuffle(&mut self, items: &mut [Pos]);
}

/// Un tirage reproductible par une graine, pour un appelant qui veut deux exécutions
/// identiques.
///
/// Ce n'est **pas** `java.util.Random` : c'est un générateur congruentiel linéaire, qui
/// n'a ni la même suite ni la même qualité, et le port le dit au lieu de le laisser
/// croire. Il porte la **distribution** (uniforme sur `[0, 1)`, mélange équiprobable),
/// pas les bits.
#[derive(Clone, Debug)]
pub struct Seeded {
    state: u64,
}

impl Seeded {
    /// La graine de départ. Deux mêmes graines donnent la même suite.
    pub fn new(seed: u64) -> Seeded {
        Seeded {
            state: seed ^ 0x2545_F491_4F6C_DD1D,
        }
    }

    /// Un pas du générateur (SplitMix64), la source des trois méthodes.
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

impl Draw for Seeded {
    fn next_float(&mut self) -> f32 {
        // 24 bits de mantisse, comme `Random.nextFloat()` : `next(24) / 2^24`.
        let bits = (self.next_u64() >> 40) as u32; // les 24 bits de poids fort
        bits as f32 / (1u32 << 24) as f32
    }

    fn next_index(&mut self, bound: usize) -> usize {
        if bound == 0 {
            return 0;
        }
        (self.next_u64() % bound as u64) as usize
    }

    fn shuffle(&mut self, items: &mut [Pos]) {
        // Fisher-Yates, comme `Collections.shuffle` : du dernier au second.
        for i in (1..items.len()).rev() {
            let j = self.next_index(i + 1);
            items.swap(i, j);
        }
    }
}

/// Un tirage scripté : la suite de flottants que le test donne, puis des zéros.
///
/// Sert aux tests, qui vérifient une branche (« le seuil est atteint », « l'index 0 est
/// pris ») sans dépendre d'une graine. Hors test, il permet aussi à un appelant de
/// rejouer une décision.
#[derive(Clone, Debug, Default)]
pub struct Scripted {
    rolls: Vec<f32>,
    taken: usize,
    indices: Vec<usize>,
    index_taken: usize,
}

impl Scripted {
    /// Les flottants que `next_float` rendra, dans l'ordre.
    pub fn new(rolls: &[f32]) -> Scripted {
        Scripted {
            rolls: rolls.to_vec(),
            taken: 0,
            indices: Vec::new(),
            index_taken: 0,
        }
    }

    /// Les index que `next_index` rendra, dans l'ordre ; un index hors borne est
    /// ramené dans la borne.
    pub fn with_indices(mut self, indices: &[usize]) -> Scripted {
        self.indices = indices.to_vec();
        self
    }

    /// Combien de flottants ont été consommés.
    pub fn taken(&self) -> usize {
        self.taken
    }
}

impl Draw for Scripted {
    fn next_float(&mut self) -> f32 {
        let value = self.rolls.get(self.taken).copied().unwrap_or(0.0);
        self.taken += 1;
        value
    }

    fn next_index(&mut self, bound: usize) -> usize {
        let value = self
            .indices
            .get(self.index_taken)
            .copied()
            .unwrap_or(0)
            .min(bound.saturating_sub(1));
        self.index_taken += 1;
        value
    }

    fn shuffle(&mut self, _items: &mut [Pos]) {
        // Un mélange scripté ne mélange pas : l'ordre donné est celui qu'on veut
        // vérifier. Le test qui veut un autre ordre passe les positions déjà permutées.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unset_position_is_air() {
        // `Level.getBlockState` d'une position vide rend de l'air.
        let world = FieldWorld::new();
        assert_eq!(world.at(Pos::new(4, 70, -2)), BlockState::of(BlockId::AIR));
    }

    #[test]
    fn a_position_that_was_set_reads_back() {
        let mut world = FieldWorld::new();
        world.set(
            Pos::new(0, 64, 0),
            BlockState::of(BlockId::SAND).with_age(3),
        );
        assert_eq!(world.at(Pos::new(0, 64, 0)).id, BlockId::SAND);
        assert_eq!(world.at(Pos::new(0, 64, 0)).age, 3);
        assert!(world.at(Pos::new(0, 65, 0)).is_air());
    }

    #[test]
    fn the_two_sands_of_the_tag_answer_is_sand() {
        assert!(BlockId::SAND.is_sand());
        assert!(BlockId::RED_SAND.is_sand());
        assert!(!BlockId::CACTUS.is_sand());
        assert!(!BlockId::AIR.is_sand());
    }

    #[test]
    fn direction_from_delta_follows_block_pos_util() {
        // `BlockPosUtil.java:826-864`, axe par axe.
        assert_eq!(direction_from_delta(0, 0, 1), Direction::South);
        assert_eq!(direction_from_delta(0, 0, -1), Direction::North);
        assert_eq!(direction_from_delta(0, 1, 0), Direction::Up);
        assert_eq!(direction_from_delta(0, -1, 0), Direction::Down);
        assert_eq!(direction_from_delta(1, 0, 0), Direction::East);
        assert_eq!(direction_from_delta(-1, 0, 0), Direction::West);
        // Le défaut de `:862` : aucun axe, `NORTH`.
        assert_eq!(direction_from_delta(1, 1, 1), Direction::North);
    }

    #[test]
    fn a_neighbour_is_one_block_away() {
        let here = Pos::new(3, 64, 8);
        assert_eq!(above(here, 2), Pos::new(3, 66, 8));
        assert_eq!(below(here, 3), Pos::new(3, 61, 8));
        assert_eq!(north(here), Pos::new(3, 64, 7));
        assert_eq!(south(here), Pos::new(3, 64, 9));
        assert_eq!(west(here), Pos::new(2, 64, 8));
        assert_eq!(east(here), Pos::new(4, 64, 8));
        assert_eq!(horizontal_neighbours(here).len(), 4);
        assert_eq!(Direction::Up.relative(here), above(here, 1));
    }

    #[test]
    fn a_water_plant_carries_its_fluid() {
        let grass = BlockState::water(BlockId::SEAGRASS);
        assert!(grass.is_water());
        assert!(!BlockState::of(BlockId::SEAGRASS).is_water());
        assert!(!BlockState::of(BlockId::of("minecraft:stone")).is_water());
    }

    #[test]
    fn the_default_state_is_vanillas_default() {
        let state = BlockState::of(BlockId::COCOA);
        assert_eq!(state.age, 0);
        assert_eq!(state.pickles, 1); // `SeaPickleBlock.PICKLES` commence à 1
        assert_eq!(state.facing, Direction::North); // `HorizontalDirectionalBlock` défaut
        assert_eq!(state.fluid, Fluid::Empty);
        assert_eq!(state.vine.count(), 0);
    }

    #[test]
    fn a_full_block_is_a_sturdy_support_and_air_is_not() {
        assert!(BlockState::of(BlockId::JUNGLE_LOG).is_sturdy_support());
        assert!(!BlockState::of(BlockId::AIR).is_sturdy_support());
        assert!(!BlockState::water(BlockId::SEAGRASS).is_sturdy_support());
    }

    #[test]
    fn vine_sides_are_set_like_set_value() {
        let sides = VineSides::NONE
            .with(Direction::Up, true)
            .with(Direction::East, true)
            .with(Direction::Down, true);
        assert_eq!(sides.count(), 2, "VineBlock n'a pas de face DOWN");
        assert!(sides.up && sides.east && !sides.north);
    }

    #[test]
    fn the_seeded_draw_stays_in_range() {
        let mut draw = Seeded::new(7);
        for _ in 0..64 {
            let roll = draw.next_float();
            assert!((0.0..1.0).contains(&roll), "{roll}");
            assert!(draw.next_index(5) < 5);
        }
        let mut positions = [Pos::new(0, 0, 0), Pos::new(1, 0, 0), Pos::new(2, 0, 0)];
        draw.shuffle(&mut positions);
        let mut sorted = positions;
        sorted.sort();
        assert_eq!(
            sorted,
            [Pos::new(0, 0, 0), Pos::new(1, 0, 0), Pos::new(2, 0, 0)],
            "un mélange ne perd ni ne duplique une position"
        );
    }

    #[test]
    fn the_scripted_draw_gives_what_it_was_given() {
        let mut draw = Scripted::new(&[0.25, 0.75]).with_indices(&[2, 1]);
        assert_eq!(draw.next_float(), 0.25);
        assert_eq!(draw.next_float(), 0.75);
        assert_eq!(draw.next_float(), 0.0, "puis des zéros, jamais un panic");
        assert_eq!(draw.next_index(4), 2);
        assert_eq!(draw.next_index(4), 1);
        assert_eq!(draw.next_index(4), 0);
        assert_eq!(draw.next_index(4), 0);
        assert_eq!(draw.next_index(0), 0, "borne nulle : 0, pas un panic");
        assert_eq!(draw.taken(), 3);
    }

    #[test]
    fn the_module_helpers_agree_with_java_order() {
        // `CocoaPlantModule.java:55` : `north, south, west, east`, dans cet ordre.
        let here = Pos::new(0, 64, 0);
        let neighbours = horizontal_neighbours(here);
        assert_eq!(neighbours[0], north(here));
        assert_eq!(neighbours[1], south(here));
        assert_eq!(neighbours[2], west(here));
        assert_eq!(neighbours[3], east(here));
    }

    #[test]
    fn ids_print_as_their_registry_path() {
        assert_eq!(BlockId::BAMBOO.path(), "minecraft:bamboo");
        assert_eq!(format!("{}", BlockId::BAMBOO), "minecraft:bamboo");
        assert_eq!(ItemId::BAMBOO.path(), "minecraft:bamboo");
        assert_eq!(ItemId::COMPOST.path(), "minecolonies:compost");
        assert_eq!(ItemId::BAMBOO.max_stack_size(), 64);
    }
}
