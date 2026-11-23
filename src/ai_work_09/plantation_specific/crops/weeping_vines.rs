//! `WeepingVinesPlantModule.java` (79 lignes) : la vigne pleureuse, la culture que le
//! brief oublie de nommer.
//!
//! Le brief annonce **douze fichiers pour 977 lignes**. Le dossier en contient
//! **treize**, et leur total est bien **977** — la mesure est juste, c'est la liste qui
//! perd une entrée : les douze nommées (Bamboo, Cactus, Cocoa, SugarCane, Kelp, Seagrass,
//! Seapickle, GlowBerries, Vine, TwistingVines, WarpedPlants, CrimsonPlants) plus
//! celle-ci. Elle est enregistrée (`ModBuildingExtensionsInitializer.java:57-59`), elle a
//! son blueprint : elle se porte.
//!
//! ## Ce qu'elle surcharge
//!
//! | Surcharge | Ligne | Valeur |
//! | --- | --- | --- |
//! | `isValidHarvestBlock` | `:50-54` | `WEEPING_VINES` ou `WEEPING_VINES_PLANT` |
//! | `getMinimumPlantLength` | `:56-60` | **2** |
//! | `getMaximumPlantLength` | `:62-66` | `GrowingPlantHeadBlock.MAX_AGE` (25) |
//! | `getRequiredResearchEffect` | `:68-72` | `effects/plantationnether` |
//! | `getRequiredTool` | `:74-78` | `none` |
//!
//! C'est la jumelle descendante de [`super::twisting_vines`] : mêmes longueurs, même
//! famille de recherche (`PLANTATION_NETHER`), sens opposé. Java copie d'ailleurs le
//! commentaire de l'une sur l'autre (`:27-30` dit « twisting vines » dans le fichier des
//! pleureuses).

use crate::ai::facts::Pos;

use super::super::family::downwards::{self, Downwards};
use super::super::world::{BlockId, BlockState, Draw, FieldWorld, ItemId};
use super::super::{Answer, SpecificModule, Tool};

/// `BuildingExtensionRegistries.PLANTATION_WEEPING_VINES_FIELD_ID` (`:34`).
pub const EXTENSION: &str = "plantation_weeping_vines";
/// `SchematicTagConstants.WEEPY_VINE_FIELD` (`:73`).
pub const FIELD_TAG: &str = "weepv_field";
/// `SchematicTagConstants.WEEPY_VINE_CROP` (`:74`).
pub const WORK_TAG: &str = "weepv_vine";

/// `WeepingVinesPlantModule.MIN_HEIGHT` (`:30`).
pub const MIN_HEIGHT: u32 = 2;

/// `GrowingPlantHeadBlock.MAX_AGE`, tel que `:35` et `:62-66` le rendent.
///
/// **Valeur vanilla, hors sources** : `25` en 1.20.1. `MANQUANT.md` §3.
pub const MAX_HEIGHT: u32 = 25;

const DOWNWARDS: Downwards = Downwards {
    harvest: is_weeping_vines,
    minimum_length: MIN_HEIGHT,
    maximum_length: Some(MAX_HEIGHT),
};

/// `WeepingVinesPlantModule.isValidHarvestBlock` (`:50-54`).
fn is_weeping_vines(state: BlockState) -> bool {
    state.id == BlockId::WEEPING_VINES || state.id == BlockId::WEEPING_VINES_PLANT
}

/// La culture de vigne pleureuse.
pub struct WeepingVines;

impl SpecificModule for WeepingVines {
    fn extension(&self) -> &'static str {
        EXTENSION
    }

    fn field_tag(&self) -> &'static str {
        FIELD_TAG
    }

    fn work_tag(&self) -> &'static str {
        WORK_TAG
    }

    /// `getItem()` : `Items.WEEPING_VINES` (`ModBuildingExtensionsInitializer.java:59`).
    fn item(&self) -> ItemId {
        ItemId::WEEPING_VINES
    }

    fn planted_block(&self) -> BlockId {
        BlockId::WEEPING_VINES
    }

    /// `WeepingVinesPlantModule.getRequiredResearchEffect` (`:68-72`) :
    /// `ResearchConstants.PLANTATION_NETHER` (`:156`).
    fn required_research(&self) -> Option<&'static str> {
        Some("minecolonies:effects/plantationnether")
    }

    /// `WeepingVinesPlantModule.getRequiredTool` (`:74-78`).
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
        FieldWorld::new().with(at, BlockState::of(BlockId::of("minecraft:netherrack")))
    }

    #[test]
    fn two_vines_are_harvested_at_the_second_block() {
        // `:63-65` et `:160-161`, avec la longueur minimale 2 (`:30`, `:56-60`).
        let at = Pos::new(0, 80, 0);
        let world = ceiling(at)
            .with(below(at, 1), BlockState::of(BlockId::WEEPING_VINES))
            .with(below(at, 2), BlockState::of(BlockId::WEEPING_VINES_PLANT));
        let answer = WeepingVines.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::Harvest);
        assert_eq!(answer.work.action_position, Some(below(at, 2)));
    }

    #[test]
    fn a_single_vine_waits() {
        let at = Pos::new(0, 80, 0);
        let world = ceiling(at).with(below(at, 1), BlockState::of(BlockId::WEEPING_VINES));
        let answer = WeepingVines.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::None);
        assert_eq!(
            answer.why,
            Some(Refusal::MinimumLengthNotReached { minimum: 2 })
        );
    }

    #[test]
    fn the_vine_is_planted_under_the_ceiling() {
        let at = Pos::new(0, 80, 0);
        assert_eq!(
            WeepingVines.decide_field_work(&ceiling(at), at).action(),
            PlantAction::Plant
        );
    }

    #[test]
    fn a_long_vine_is_measured_against_twenty_five() {
        // 25 blocs sur 25 : certitude ; 5 sur 25 : un dixième de chance.
        let at = Pos::new(0, 80, 0);
        let mut full = ceiling(at);
        for step in 1..=MAX_HEIGHT as i32 {
            full.set(below(at, step), BlockState::of(BlockId::WEEPING_VINES_PLANT));
        }
        let mut yes = Scripted::new(&[0.999]);
        assert_eq!(
            WeepingVines.next_working_position(&full, &[at], &mut yes),
            Some(at)
        );
        let mut short = ceiling(at);
        for step in 1..=5 {
            short.set(below(at, step), BlockState::of(BlockId::WEEPING_VINES_PLANT));
        }
        let mut no = Scripted::new(&[0.5]);
        assert_eq!(
            WeepingVines.next_working_position(&short, &[at], &mut no),
            None
        );
    }

    #[test]
    fn the_module_declares_its_identity() {
        assert_eq!(WeepingVines.field_tag(), "weepv_field");
        assert_eq!(WeepingVines.work_tag(), "weepv_vine");
        assert_eq!(WeepingVines.item(), ItemId::WEEPING_VINES);
        assert_eq!(
            WeepingVines.required_research(),
            Some("minecolonies:effects/plantationnether")
        );
        assert_eq!(WeepingVines.required_tool(), Tool::None);
        assert_eq!(WeepingVines.action_limit(), 10);
        assert_eq!((MIN_HEIGHT, MAX_HEIGHT), (2, 25));
    }
}
