//! `VinePlantModule.java` (79 lignes) : la vigne, seule culture de la famille
//! [`super::super::family::percentage`].
//!
//! ## Ce qu'elle surcharge
//!
//! | Surcharge | Ligne | Valeur |
//! | --- | --- | --- |
//! | `getRequiredResearchEffect` | `:46-50` | `effects/plantationjungle` |
//! | `getPlantingBlockState` | `:52-60` | les cinq faces de `VineBlock` |
//! | `getRequiredTool` | `:62-66` | `shears` |
//! | `isValidHarvestBlock` | `:68-72` | `Blocks.VINE` |
//! | `getMinimumPlantPercentage` | `:74-78` | **20** % |
//!
//! ## Les cinq faces, et la question qu'elles posent
//!
//! `getPlantingBlockState` (`:53-59`) pose `UP`, `NORTH`, `SOUTH`, `WEST` et `EAST` à
//! `VineBlock.isAcceptableNeighbour(world, workPosition.<face>(), Direction.<FACE>)` :
//! une vigne ne tient que là où quelque chose peut la retenir. C'est **le seul module des
//! treize dont l'état de plantation dépend de cinq voisins à la fois**, et c'est pour ça
//! que [`super::super::world::VineSides`] existe.
//!
//! Java demande `MultifaceBlock.canAttachTo`, qui lit la forme du bloc
//! (`isFaceSturdy`). Ce dépôt n'a pas de forme de bloc : le port réduit la question à
//! « plein et non fluide » ([`super::super::world::BlockState::is_sturdy_support`]) et
//! `MANQUANT.md` §3 dit ce que ça perd — une dalle, une clôture ou une liane voisine sont
//! « pleines » pour le port et ne le sont pas pour Java.
//!
//! ## Les 20 %
//!
//! `getMinimumPlantPercentage` (`:75-78`) est la part du champ qui doit **rester**
//! plantée : la famille refuse de récolter quand le champ tomberait sous ce seuil
//! (`PercentageHarvestPlantModule.java:151-161`). Une vigne qui couvre 40 % d'un champ de
//! vingt positions en garde donc au moins quatre.

use crate::ai::facts::Pos;

use super::super::family::percentage::{self, Percentage};
use super::super::refusal::Refusal;
use super::super::world::{
    above, horizontal_neighbours, BlockId, BlockState, Direction, Draw, FieldWorld, ItemId,
    VineSides,
};
use super::super::{Answer, SpecificModule, Tool};

/// `BuildingExtensionRegistries.PLANTATION_VINES_FIELD_ID` (`:29`).
pub const EXTENSION: &str = "plantation_vines";
/// `SchematicTagConstants.VINE_FIELD` (`:63`).
pub const FIELD_TAG: &str = "vine_field";
/// `SchematicTagConstants.VINE_CROP` (`:64`).
pub const WORK_TAG: &str = "vine";

/// `VinePlantModule.getMinimumPlantPercentage` (`:74-78`).
pub const MINIMUM_PERCENTAGE: u32 = 20;

const PERCENTAGE: Percentage = Percentage {
    harvest: is_vine,
    minimum_percentage: MINIMUM_PERCENTAGE,
};

/// `VinePlantModule.isValidHarvestBlock` (`:68-72`).
fn is_vine(state: BlockState) -> bool {
    state.id == BlockId::VINE
}

/// `VineBlock.isAcceptableNeighbour` (`:55-59`), réduit à « le voisin est plein ».
fn acceptable_neighbour(world: &FieldWorld, position: Pos) -> bool {
    world.at(position).is_sturdy_support()
}

/// La culture de vigne.
pub struct Vine;

impl SpecificModule for Vine {
    fn extension(&self) -> &'static str {
        EXTENSION
    }

    fn field_tag(&self) -> &'static str {
        FIELD_TAG
    }

    fn work_tag(&self) -> &'static str {
        WORK_TAG
    }

    /// `getItem()` : `Items.VINE` (`ModBuildingExtensionsInitializer.java:40`).
    fn item(&self) -> ItemId {
        ItemId::VINE
    }

    fn planted_block(&self) -> BlockId {
        BlockId::VINE
    }

    /// `VinePlantModule.getRequiredResearchEffect` (`:46-50`).
    fn required_research(&self) -> Option<&'static str> {
        Some("minecolonies:effects/plantationjungle")
    }

    /// `VinePlantModule.getRequiredTool` (`:62-66`) : des cisailles, le seul module qui
    /// n'emploie ni la hache ni les mains.
    fn required_tool(&self) -> Tool {
        Tool::Shears
    }

    fn action_limit(&self) -> u32 {
        percentage::ACTION_LIMIT
    }

    fn decide_field_work(&self, world: &FieldWorld, working_position: Pos) -> Answer {
        PERCENTAGE.decide(world, working_position)
    }

    fn next_working_position(
        &self,
        world: &FieldWorld,
        positions: &[Pos],
        draw: &mut dyn Draw,
    ) -> Option<Pos> {
        PERCENTAGE.next_position(world, positions, draw)
    }

    fn position_to_walk_to(&self, world: &FieldWorld, working_position: Pos) -> Pos {
        PERCENTAGE.position_to_walk_to(world, working_position)
    }

    /// `VinePlantModule.getPlantingBlockState` (`:52-60`), les cinq faces dans l'ordre
    /// `UP, NORTH, SOUTH, WEST, EAST`.
    fn planting_state(
        &self,
        world: &FieldWorld,
        working_position: Pos,
        state: BlockState,
    ) -> BlockState {
        let sides = VineSides::NONE
            .with(
                Direction::Up,
                acceptable_neighbour(world, above(working_position, 1)),
            )
            .with(
                Direction::North,
                acceptable_neighbour(world, horizontal_neighbours(working_position)[0]),
            )
            .with(
                Direction::South,
                acceptable_neighbour(world, horizontal_neighbours(working_position)[1]),
            )
            .with(
                Direction::West,
                acceptable_neighbour(world, horizontal_neighbours(working_position)[2]),
            )
            .with(
                Direction::East,
                acceptable_neighbour(world, horizontal_neighbours(working_position)[3]),
            );
        state.with_vine(sides)
    }

    /// Le refus de la famille est `NothingToBonemeal`, qui ne veut rien dire pour une
    /// vigne : cette culture ne bonemeal rien. Le port n'a pas de `NONE` atteignable ici
    /// (voir [`super::super::family::percentage::Step`]) ; la précondition ne refuse
    /// jamais.
    fn precondition(
        &self,
        world: &FieldWorld,
        _working_position: Pos,
        _action_position: Pos,
    ) -> Result<(), Refusal> {
        let _ = world;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_work_09::facts::PlantAction;
    use crate::ai_work_09::plantation_specific::Scripted;

    #[test]
    fn a_vine_planted_on_a_wall_holds_five_faces_where_blocks_are() {
        // `:55-59` : un plafond, un mur au nord et un mur à l'ouest.
        let at = Pos::new(5, 64, 5);
        let world = FieldWorld::new()
            .with(
                Pos::new(5, 65, 5),
                BlockState::of(BlockId::of("minecraft:stone")),
            )
            .with(
                Pos::new(5, 64, 4),
                BlockState::of(BlockId::of("minecraft:stone")),
            )
            .with(
                Pos::new(4, 64, 5),
                BlockState::of(BlockId::of("minecraft:stone")),
            );
        let state = Vine.planting_state(&world, at, BlockState::of(BlockId::VINE));
        assert!(state.vine.up);
        assert!(state.vine.north);
        assert!(state.vine.west);
        assert!(!state.vine.south);
        assert!(!state.vine.east);
        assert_eq!(state.vine.count(), 3);
    }

    #[test]
    fn a_vine_in_the_open_holds_nothing() {
        let at = Pos::new(5, 64, 5);
        let state = Vine.planting_state(&FieldWorld::new(), at, BlockState::of(BlockId::VINE));
        assert_eq!(state.vine, VineSides::NONE);
    }

    #[test]
    fn a_vine_is_harvested_where_it_hangs() {
        // `:68-72` et `PercentageHarvestPlantModule.java:56-58`.
        let at = Pos::new(5, 64, 5);
        let world = FieldWorld::new().with(at, BlockState::of(BlockId::VINE));
        let answer = Vine.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::Harvest);
        assert_eq!(answer.work.action_position, Some(at));
    }

    #[test]
    fn twenty_percent_of_the_field_stays_planted() {
        // `:75-78` fois `PercentageHarvestPlantModule.java:135-136` : sur cinq positions,
        // `ceil(0.2 * 5) = 1` doit rester.
        let positions: Vec<Pos> = (0..5).map(|x| Pos::new(x, 64, 0)).collect();
        let mut world = FieldWorld::new();
        for position in &positions {
            world.set(*position, BlockState::of(BlockId::VINE));
        }
        let mut draw = Scripted::new(&[]);
        // Toutes récoltables, minimum 1 : la branche `minimum < récoltables` (`:162-170`)
        // doit rendre une position entourée… et elle n'en trouve pas, donc elle rend la
        // première (`:170`).
        let chosen = Vine.next_working_position(&world, &positions, &mut draw);
        assert_eq!(chosen, Some(positions[0]));
    }

    #[test]
    fn a_field_below_the_threshold_is_left_alone() {
        // `PercentageHarvestPlantModule.java:151-159` : quand le champ est sous le
        // minimum, on ne prend **pas** une récoltable, on cherche une case libre loin
        // des récoltables.
        let positions: Vec<Pos> = (0..10).map(|x| Pos::new(x * 3, 64, 0)).collect();
        let mut world = FieldWorld::new();
        // Une seule vigne sur dix positions : 10 % < 20 %, il faut replanter.
        world.set(positions[0], BlockState::of(BlockId::VINE));
        let mut draw = Scripted::new(&[]);
        let chosen = Vine.next_working_position(&world, &positions, &mut draw);
        assert_eq!(
            chosen,
            Some(positions[1]),
            "la première case libre non voisine de la vigne"
        );
    }

    #[test]
    fn an_obstacle_is_cleared_before_anything_else() {
        // `PercentageHarvestPlantModule.java:140-144` : `CLEAR` sort de la boucle.
        let at = Pos::new(1, 64, 1);
        let world = FieldWorld::new().with(at, BlockState::of(BlockId::of("minecraft:dirt")));
        let answer = Vine.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::Clear);
        assert_eq!(answer.work.action_position, Some(at));
    }

    #[test]
    fn an_empty_position_is_planted() {
        let at = Pos::new(1, 64, 1);
        let answer = Vine.decide_field_work(&FieldWorld::new(), at);
        assert_eq!(answer.action(), PlantAction::Plant);
        assert_eq!(answer.work.action_position, Some(at));
    }

    #[test]
    fn the_module_declares_its_identity() {
        assert_eq!(Vine.field_tag(), "vine_field");
        assert_eq!(Vine.work_tag(), "vine");
        assert_eq!(Vine.item(), ItemId::VINE);
        assert_eq!(
            Vine.required_research(),
            Some("minecolonies:effects/plantationjungle")
        );
        assert_eq!(Vine.required_tool(), Tool::Shears);
        assert_eq!(Vine.action_limit(), 5);
        assert_eq!(MINIMUM_PERCENTAGE, 20);
    }
}
