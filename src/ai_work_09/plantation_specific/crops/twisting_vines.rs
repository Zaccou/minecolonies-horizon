//! `TwistingVinesPlantModule.java` (79 lignes) : la vigne torsadée, jumelle montante de
//! [`super::weeping_vines`].
//!
//! ## Ce qu'elle surcharge
//!
//! | Surcharge | Ligne | Valeur |
//! | --- | --- | --- |
//! | `isValidHarvestBlock` | `:50-54` | `TWISTING_VINES` ou `TWISTING_VINES_PLANT` |
//! | `getMinimumPlantLength` | `:56-60` | **2** |
//! | `getMaximumPlantLength` | `:62-66` | `GrowingPlantHeadBlock.MAX_AGE` (25) |
//! | `getRequiredResearchEffect` | `:68-72` | `effects/plantationnether` |
//! | `getRequiredTool` | `:74-78` | `none` |
//!
//! Mêmes longueurs que la pleureuse (`:30`, `:35`), même recherche, même absence
//! d'outil : les deux ne diffèrent que par le sens et par le bloc reconnu.
//!
//! La longueur minimale **2** fait que cette culture est récoltable dès deux blocs, alors
//! que la canne à sucre et le cactus en demandent trois : c'est une différence de
//! constante, pas de mécanique, et c'est pour ça que chaque culture porte les siennes au
//! lieu d'une table commune.

use crate::ai::facts::Pos;

use super::super::family::upwards::{self, Upwards};
use super::super::world::{BlockId, BlockState, Draw, FieldWorld, ItemId};
use super::super::{Answer, SpecificModule, Tool};

/// `BuildingExtensionRegistries.PLANTATION_TWISTING_VINES_FIELD_ID` (`:35`).
pub const EXTENSION: &str = "plantation_twisting_vines";
/// `SchematicTagConstants.TWISTY_VINE_FIELD` (`:75`).
pub const FIELD_TAG: &str = "twistv_field";
/// `SchematicTagConstants.TWISTY_VINE_CROP` (`:76`).
pub const WORK_TAG: &str = "twistv_vine";

/// `TwistingVinesPlantModule.MIN_HEIGHT` (`:30`).
pub const MIN_HEIGHT: u32 = 2;

/// `GrowingPlantHeadBlock.MAX_AGE`, tel que `:35` et `:62-66` le rendent.
///
/// **Valeur vanilla, hors sources** : `25` en 1.20.1. `MANQUANT.md` §3.
pub const MAX_HEIGHT: u32 = 25;

const UPWARDS: Upwards = Upwards {
    planting: upwards::air,
    harvest: is_twisting_vines,
    minimum_length: MIN_HEIGHT,
    maximum_length: Some(MAX_HEIGHT),
};

/// `TwistingVinesPlantModule.isValidHarvestBlock` (`:50-54`).
fn is_twisting_vines(state: BlockState) -> bool {
    state.id == BlockId::TWISTING_VINES || state.id == BlockId::TWISTING_VINES_PLANT
}

/// La culture de vigne torsadée.
pub struct TwistingVines;

impl SpecificModule for TwistingVines {
    fn extension(&self) -> &'static str {
        EXTENSION
    }

    fn field_tag(&self) -> &'static str {
        FIELD_TAG
    }

    fn work_tag(&self) -> &'static str {
        WORK_TAG
    }

    /// `getItem()` : `Items.TWISTING_VINES` (`ModBuildingExtensionsInitializer.java:63`).
    fn item(&self) -> ItemId {
        ItemId::TWISTING_VINES
    }

    fn planted_block(&self) -> BlockId {
        BlockId::TWISTING_VINES
    }

    /// `TwistingVinesPlantModule.getRequiredResearchEffect` (`:68-72`).
    fn required_research(&self) -> Option<&'static str> {
        Some("minecolonies:effects/plantationnether")
    }

    /// `TwistingVinesPlantModule.getRequiredTool` (`:74-78`).
    fn required_tool(&self) -> Tool {
        Tool::None
    }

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
    use crate::ai_work_09::plantation_specific::{above, Refusal, Scripted};

    fn netherrack(at: Pos) -> FieldWorld {
        FieldWorld::new().with(at, BlockState::of(BlockId::of("minecraft:netherrack")))
    }

    #[test]
    fn two_vines_are_harvested_at_the_third_block() {
        // `:64` : la coupe est à `above(2)`, comme toutes les montantes, mais la maturité
        // se lit à `above(2)` aussi puisque le minimum vaut 2.
        let at = Pos::new(0, 70, 0);
        let world = netherrack(at)
            .with(above(at, 1), BlockState::of(BlockId::TWISTING_VINES))
            .with(above(at, 2), BlockState::of(BlockId::TWISTING_VINES_PLANT));
        let answer = TwistingVines.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::Harvest);
        assert_eq!(answer.work.action_position, Some(above(at, 2)));
    }

    #[test]
    fn a_single_vine_waits() {
        let at = Pos::new(0, 70, 0);
        let world = netherrack(at).with(above(at, 1), BlockState::of(BlockId::TWISTING_VINES));
        let answer = TwistingVines.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::None);
        assert_eq!(
            answer.why,
            Some(Refusal::MinimumLengthNotReached { minimum: 2 })
        );
    }

    #[test]
    fn the_vine_is_planted_one_block_up() {
        let at = Pos::new(0, 70, 0);
        let answer = TwistingVines.decide_field_work(&netherrack(at), at);
        assert_eq!(answer.action(), PlantAction::Plant);
        assert_eq!(answer.work.action_position, Some(above(at, 1)));
    }

    #[test]
    fn the_die_is_thrown_against_twenty_five() {
        // `:142-157` : 5 blocs sur 25 valent 0.2.
        let at = Pos::new(0, 70, 0);
        let mut world = netherrack(at);
        for step in 1..=5 {
            world.set(
                above(at, step),
                BlockState::of(BlockId::TWISTING_VINES_PLANT),
            );
        }
        let mut passes = Scripted::new(&[0.19]);
        assert_eq!(
            TwistingVines.next_working_position(&world, &[at], &mut passes),
            Some(at)
        );
        let mut fails = Scripted::new(&[0.2]);
        assert_eq!(
            TwistingVines.next_working_position(&world, &[at], &mut fails),
            None
        );
    }

    #[test]
    fn the_module_declares_its_identity() {
        assert_eq!(TwistingVines.field_tag(), "twistv_field");
        assert_eq!(TwistingVines.work_tag(), "twistv_vine");
        assert_eq!(TwistingVines.item(), ItemId::TWISTING_VINES);
        assert_eq!(
            TwistingVines.required_research(),
            Some("minecolonies:effects/plantationnether")
        );
        assert_eq!(TwistingVines.required_tool(), Tool::None);
        assert_eq!(TwistingVines.action_limit(), 10);
        assert_eq!((MIN_HEIGHT, MAX_HEIGHT), (2, 25));
    }
}
