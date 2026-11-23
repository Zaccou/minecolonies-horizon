//! `SugarCanePlantModule.java` (46 lignes) : la canne à sucre, la plus mince des treize.
//!
//! Elle n'écrit que **deux** choses — ce qu'est la canne (`:35-39`) et l'outil (`:41-45`)
//! — et prend tout le reste de `UpwardsGrowingPlantModule` : longueur minimale 3
//! (`:32`), pas de maximum (`:190-193`), donc aucun tirage dans `getNextWorkingPosition`.
//!
//! **Elle ne demande aucune recherche** : elle ne surcharge pas
//! `getRequiredResearchEffect`, donc elle rend le `null` d'`AbstractPlantationModule`
//! (`:87-91`). C'est vrai de trois des treize : la canne, le cactus et la pickle de mer.
//!
//! La règle complète, telle qu'elle s'applique ici :
//!
//! ```text
//! bloc au-dessus du sol
//!   air            -> PLANT   sur above()                (:66-68)
//!   pas de la canne -> CLEAR  sur above()                (:69-71)
//!   canne, above(3) est de la canne -> HARVEST à above(2) (:63-65)
//!   canne trop courte -> NONE                            (:72)
//! ```

use crate::ai::facts::Pos;

use super::super::family::upwards::{self, Upwards};
use super::super::world::{BlockId, BlockState, Draw, FieldWorld, ItemId};
use super::super::{Answer, SpecificModule, Tool};

/// `BuildingExtensionRegistries.PLANTATION_SUGAR_CANE_FIELD_ID` (`:25`).
pub const EXTENSION: &str = "plantation_sugar_cane";
/// `SchematicTagConstants.SUGAR_FIELD` (`:55`).
pub const FIELD_TAG: &str = "sugar_field";
/// `SchematicTagConstants.SUGAR_CROP` (`:56`).
pub const WORK_TAG: &str = "sugar";

/// `BambooPlantModule`-style surcharge absente ici : la longueur minimale est celle de
/// la famille, `UpwardsGrowingPlantModule.DEFAULT_MINIMUM_PLANT_LENGTH` (`:32`).
pub const MINIMUM_LENGTH: u32 = upwards::DEFAULT_MINIMUM_LENGTH;

const UPWARDS: Upwards = Upwards {
    planting: upwards::air,
    harvest: is_sugar_cane,
    minimum_length: MINIMUM_LENGTH,
    maximum_length: None,
};

/// `SugarCanePlantModule.isValidHarvestBlock` (`:35-39`).
fn is_sugar_cane(state: BlockState) -> bool {
    state.id == BlockId::SUGAR_CANE
}

/// La culture de canne à sucre.
pub struct SugarCane;

impl SpecificModule for SugarCane {
    fn extension(&self) -> &'static str {
        EXTENSION
    }

    fn field_tag(&self) -> &'static str {
        FIELD_TAG
    }

    fn work_tag(&self) -> &'static str {
        WORK_TAG
    }

    /// `getItem()` : `Items.SUGAR_CANE` (`ModBuildingExtensionsInitializer.java:27`).
    fn item(&self) -> ItemId {
        ItemId::SUGAR_CANE
    }

    /// `BlockUtils.getBlockStateFromStack(new ItemStack(Items.SUGAR_CANE))` : la canne.
    fn planted_block(&self) -> BlockId {
        BlockId::SUGAR_CANE
    }

    /// `SugarCanePlantModule.getRequiredTool` (`:41-45`).
    fn required_tool(&self) -> Tool {
        Tool::None
    }

    /// `UpwardsGrowingPlantModule.getActionLimit` (`:211-214`).
    fn action_limit(&self) -> u32 {
        upwards::ACTION_LIMIT
    }

    fn decide_field_work(&self, world: &FieldWorld, working_position: Pos) -> Answer {
        UPWARDS.decide(world, working_position)
    }

    fn next_working_position(
        &self,
        world: &FieldWorld,
        positions: &[Pos],
        draw: &mut dyn Draw,
    ) -> Option<Pos> {
        UPWARDS.next_position(world, positions, draw)
    }

    fn position_to_walk_to(&self, world: &FieldWorld, working_position: Pos) -> Pos {
        UPWARDS.position_to_walk_to(world, working_position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_work_09::facts::PlantAction;
    use crate::ai_work_09::plantation_specific::Scripted;

    /// Le sol : la canne est sur du sable, un bloc sous la position de travail.
    fn soil(at: Pos) -> FieldWorld {
        FieldWorld::new().with(at, BlockState::of(BlockId::SAND))
    }

    #[test]
    fn an_empty_cell_above_the_soil_is_planted() {
        // `:68`, `:66-68`.
        let at = Pos::new(0, 64, 0);
        let answer = SugarCane.decide_field_work(&soil(at), at);
        assert_eq!(answer.action(), PlantAction::Plant);
        assert_eq!(answer.work.action_position, Some(Pos::new(0, 65, 0)));
        assert_eq!(answer.why, None);
    }

    #[test]
    fn three_canes_are_harvested_at_the_second_block() {
        // `:63-65` et le test `above(minimumLength)` de `:160-161` avec 3 par défaut.
        let at = Pos::new(2, 64, 2);
        let world = FieldWorld::new()
            .with(at, BlockState::of(BlockId::SAND))
            .with(
                Pos::new(2, 65, 2),
                BlockState::of(BlockId::SUGAR_CANE).with_age(0),
            )
            .with(
                Pos::new(2, 66, 2),
                BlockState::of(BlockId::SUGAR_CANE).with_age(0),
            )
            .with(
                Pos::new(2, 67, 2),
                BlockState::of(BlockId::SUGAR_CANE).with_age(0),
            );
        let answer = SugarCane.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::Harvest);
        assert_eq!(
            answer.work.action_position,
            Some(Pos::new(2, 66, 2)),
            "above(2) : `:64`"
        );
    }

    #[test]
    fn a_two_block_cane_is_not_harvested_yet() {
        // `:160-161` : le bloc à trois est de l'air, donc `canHarvest` est faux, donc
        // `NONE` (`:72`).
        let at = Pos::new(5, 64, 5);
        let world = soil(at)
            .with(Pos::new(5, 65, 5), BlockState::of(BlockId::SUGAR_CANE))
            .with(Pos::new(5, 66, 5), BlockState::of(BlockId::SUGAR_CANE));
        let answer = SugarCane.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::None);
        assert!(answer.why.is_some(), "un NONE muet n'existe pas ici");
    }

    #[test]
    fn an_obstacle_above_is_cleared_and_named() {
        // `:93-96` : `isValidClearingBlock` = `!isValidHarvestBlock`.
        let at = Pos::new(1, 64, 1);
        let world = soil(at).with(Pos::new(1, 65, 1), BlockState::of(BlockId::SAND));
        let answer = SugarCane.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::Clear);
        assert_eq!(
            answer.work.action_position,
            Some(Pos::new(1, 65, 1)),
            "on dégage above() (`:70`)"
        );
        assert!(answer.why.is_some());
    }

    #[test]
    fn the_module_declares_its_identity() {
        assert_eq!(SugarCane.field_tag(), "sugar_field");
        assert_eq!(SugarCane.work_tag(), "sugar");
        assert_eq!(SugarCane.item(), ItemId::SUGAR_CANE);
        assert_eq!(SugarCane.plants_to_request(), 16, "`ceil(64/4)`, :82-85");
        assert_eq!(SugarCane.required_research(), None, "aucune surcharge :87-91");
        assert_eq!(SugarCane.required_tool(), Tool::None, ":41-45");
        assert_eq!(SugarCane.action_limit(), 10, ":211-214");
        assert_eq!(SugarCane.valid_bonemeal(), &[], "`AbstractPlantationModule.java:120-124`");
        assert_eq!(
            SugarCane.max_working_positions(),
            20,
            "`AbstractPlantationModule.java:29`, `:115-118`"
        );
    }

    #[test]
    fn the_walk_target_is_the_first_air_neighbour() {
        // `:223-229`.
        let at = Pos::new(0, 64, 0);
        let world = FieldWorld::new()
            .with(Pos::new(0, 64, -1), BlockState::of(BlockId::SAND))
            .with(Pos::new(0, 64, 1), BlockState::of(BlockId::AIR));
        assert_eq!(
            SugarCane.position_to_walk_to(&world, at),
            Pos::new(0, 64, 1),
            "nord est pris, sud est libre"
        );
        let walled = FieldWorld::new()
            .with(Pos::new(0, 64, -1), BlockState::of(BlockId::SAND))
            .with(Pos::new(0, 64, 1), BlockState::of(BlockId::SAND))
            .with(Pos::new(-1, 64, 0), BlockState::of(BlockId::SAND))
            .with(Pos::new(1, 64, 0), BlockState::of(BlockId::SAND));
        assert_eq!(SugarCane.position_to_walk_to(&walled, at), at);
    }

    #[test]
    fn a_cane_needs_three_blocks_to_be_offered() {
        // `:197-208` : `getNextWorkingPosition` rend la première qui n'est pas `NONE`.
        let at = Pos::new(0, 64, 0);
        let two = FieldWorld::new()
            .with(Pos::new(0, 65, 0), BlockState::of(BlockId::SUGAR_CANE))
            .with(Pos::new(0, 66, 0), BlockState::of(BlockId::SUGAR_CANE));
        let mut draw = Scripted::new(&[]);
        // Sans maximum, aucun tirage n'est consommé (`:158-162`).
        assert_eq!(SugarCane.next_working_position(&two, &[at], &mut draw), None);
        assert_eq!(draw.taken(), 0, "pas de `nextFloat` sans maximum");
        let three = two
            .clone()
            .with(Pos::new(0, 67, 0), BlockState::of(BlockId::SUGAR_CANE));
        assert_eq!(
            SugarCane.next_working_position(&three, &[at], &mut draw),
            Some(at)
        );
    }
}
