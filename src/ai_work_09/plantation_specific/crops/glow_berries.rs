//! `GlowBerriesPlantModule.java` (55 lignes) : la baie lumineuse, qui pend **vers le
//! bas**.
//!
//! ## Ce qu'elle surcharge
//!
//! | Surcharge | Ligne | Valeur |
//! | --- | --- | --- |
//! | `isValidHarvestBlock` | `:38-42` | `CAVE_VINES` ou `CAVE_VINES_PLANT` |
//! | `getRequiredResearchEffect` | `:44-48` | `effects/plantationexotic` |
//! | `getRequiredTool` | `:50-54` | `none` |
//!
//! **Rien d'autre.** La longueur minimale reste celle de la famille, 3
//! (`DownwardsGrowingPlantModule.java:32`), et il n'y a **pas de maximum** : donc aucun
//! tirage dans `getNextWorkingPosition`. C'est la culture la plus mince des treize avec
//! la canne à sucre.
//!
//! ## La règle, telle qu'elle s'applique ici
//!
//! ```text
//! bloc sous la position de travail
//!   air            -> PLANT   sur below()                 (:66-68)
//!   pas de la vigne -> CLEAR  sur below()                 (:69-71)
//!   trois blocs de vigne sous la position -> HARVEST à below(2)  (:63-65)
//!   plus court     -> NONE                                (:72)
//! ```
//!
//! La position de travail est donc le **plafond** : la baie lumineuse pousse sous un
//! bloc, et la récolte tombe deux blocs plus bas — casser là fait tomber le reste, ce que
//! la famille exige (`DownwardsGrowingPlantModule.java:20-25`).
//!
//! `PLANTATION_EXOTIC` est la seule recherche de ce nom : c'est la culture qui
//! distingue la baie lumineuse du reste de la famille.

use crate::ai::facts::Pos;

use super::super::family::downwards::{self, Downwards};
use super::super::world::{BlockId, BlockState, Draw, FieldWorld, ItemId};
use super::super::{Answer, SpecificModule, Tool};

/// `BuildingExtensionRegistries.PLANTATION_GLOWBERRIES_FIELD_ID` (`:33`).
pub const EXTENSION: &str = "plantation_glowberries";
/// `SchematicTagConstants.GLOW_BERRY_FIELD` (`:71`).
pub const FIELD_TAG: &str = "glowb_field";
/// `SchematicTagConstants.GLOW_BERRY_CROP` (`:72`).
pub const WORK_TAG: &str = "glowb_vine";

/// `DownwardsGrowingPlantModule.DEFAULT_MINIMUM_PLANT_LENGTH` (`:32`) : la culture ne la
/// surcharge pas.
pub const MINIMUM_LENGTH: u32 = downwards::DEFAULT_MINIMUM_LENGTH;

const DOWNWARDS: Downwards = Downwards {
    harvest: is_cave_vines,
    minimum_length: MINIMUM_LENGTH,
    maximum_length: None,
};

/// `GlowBerriesPlantModule.isValidHarvestBlock` (`:38-42`).
fn is_cave_vines(state: BlockState) -> bool {
    state.id == BlockId::CAVE_VINES || state.id == BlockId::CAVE_VINES_PLANT
}

/// La culture de baie lumineuse.
pub struct GlowBerries;

impl SpecificModule for GlowBerries {
    fn extension(&self) -> &'static str {
        EXTENSION
    }

    fn field_tag(&self) -> &'static str {
        FIELD_TAG
    }

    fn work_tag(&self) -> &'static str {
        WORK_TAG
    }

    /// `getItem()` : `Items.GLOW_BERRIES` (`ModBuildingExtensionsInitializer.java:55`).
    fn item(&self) -> ItemId {
        ItemId::GLOW_BERRIES
    }

    /// L'item est la baie, le bloc est la liane : deux identifiants pour une culture.
    fn planted_block(&self) -> BlockId {
        BlockId::CAVE_VINES
    }

    /// `GlowBerriesPlantModule.getRequiredResearchEffect` (`:44-48`) :
    /// `ResearchConstants.PLANTATION_EXOTIC` (`:155`).
    fn required_research(&self) -> Option<&'static str> {
        Some("minecolonies:effects/plantationexotic")
    }

    /// `GlowBerriesPlantModule.getRequiredTool` (`:50-54`).
    fn required_tool(&self) -> Tool {
        Tool::None
    }

    fn action_limit(&self) -> u32 {
        downwards::ACTION_LIMIT
    }

    fn decide_field_work(&self, world: &FieldWorld, working_position: Pos) -> Answer {
        DOWNWARDS.decide(world, working_position)
    }

    fn next_working_position(
        &self,
        world: &FieldWorld,
        positions: &[Pos],
        draw: &mut dyn Draw,
    ) -> Option<Pos> {
        DOWNWARDS.next_position(world, positions, draw)
    }

    fn position_to_walk_to(&self, world: &FieldWorld, working_position: Pos) -> Pos {
        DOWNWARDS.position_to_walk_to(world, working_position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_work_09::facts::PlantAction;
    use crate::ai_work_09::plantation_specific::{below, Refusal, Scripted};

    fn ceiling(at: Pos) -> FieldWorld {
        FieldWorld::new().with(at, BlockState::of(BlockId::of("minecraft:stone")))
    }

    #[test]
    fn the_vine_is_planted_under_the_ceiling() {
        // `:66-68`.
        let at = Pos::new(0, 70, 0);
        let answer = GlowBerries.decide_field_work(&ceiling(at), at);
        assert_eq!(answer.action(), PlantAction::Plant);
        assert_eq!(answer.work.action_position, Some(below(at, 1)));
    }

    #[test]
    fn three_blocks_of_vine_are_harvested_at_the_second() {
        // `:63-65` et `:160-161` avec la longueur minimale 3.
        let at = Pos::new(0, 70, 0);
        let mut world = ceiling(at);
        for step in 1..=3 {
            world.set(below(at, step), BlockState::of(BlockId::CAVE_VINES_PLANT));
        }
        let answer = GlowBerries.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::Harvest);
        assert_eq!(answer.work.action_position, Some(below(at, 2)));
    }

    #[test]
    fn a_short_vine_waits() {
        let at = Pos::new(0, 70, 0);
        let world = ceiling(at)
            .with(below(at, 1), BlockState::of(BlockId::CAVE_VINES))
            .with(below(at, 2), BlockState::of(BlockId::CAVE_VINES_PLANT));
        let answer = GlowBerries.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::None);
        assert_eq!(
            answer.why,
            Some(Refusal::MinimumLengthNotReached { minimum: 3 })
        );
    }

    #[test]
    fn no_maximum_means_no_die() {
        // `DownwardsGrowingPlantModule.java:190-193` : pas de maximum, donc
        // `canHarvest` reste sur le test simple et ne tire pas.
        let at = Pos::new(0, 70, 0);
        let mut world = ceiling(at);
        for step in 1..=12 {
            world.set(below(at, step), BlockState::of(BlockId::CAVE_VINES_PLANT));
        }
        let mut draw = Scripted::new(&[]);
        assert_eq!(
            GlowBerries.next_working_position(&world, &[at], &mut draw),
            Some(at)
        );
        assert_eq!(draw.taken(), 0);
    }

    #[test]
    fn a_block_under_the_ceiling_is_cleared() {
        // `:69-71`.
        let at = Pos::new(0, 70, 0);
        let world = ceiling(at).with(below(at, 1), BlockState::of(BlockId::of("minecraft:dirt")));
        let answer = GlowBerries.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::Clear);
        assert_eq!(answer.work.action_position, Some(below(at, 1)));
    }

    #[test]
    fn the_module_declares_its_identity() {
        assert_eq!(GlowBerries.field_tag(), "glowb_field");
        assert_eq!(GlowBerries.work_tag(), "glowb_vine");
        assert_eq!(GlowBerries.item(), ItemId::GLOW_BERRIES);
        assert_eq!(GlowBerries.planted_block(), BlockId::CAVE_VINES);
        assert_eq!(
            GlowBerries.required_research(),
            Some("minecolonies:effects/plantationexotic")
        );
        assert_eq!(GlowBerries.required_tool(), Tool::None);
        assert_eq!(GlowBerries.action_limit(), 10);
        assert_eq!(MINIMUM_LENGTH, 3);
    }
}
