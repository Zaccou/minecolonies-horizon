//! `KelpPlantModule.java` (107 lignes) : le varech, la seule culture qui **se plante dans
//! l'eau** et la seule qui cherche un endroit où marcher dans une colonne.
//!
//! ## Ce qu'elle surcharge
//!
//! | Surcharge | Ligne | Valeur |
//! | --- | --- | --- |
//! | `isValidPlantingBlock` | `:56-60` | **`Blocks.WATER`** |
//! | `isValidHarvestBlock` | `:62-66` | `KELP` ou `KELP_PLANT` |
//! | `getMinimumPlantLength` | `:68-72` | **2** |
//! | `getMaximumPlantLength` | `:74-78` | `GrowingPlantHeadBlock.MAX_AGE` (25) |
//! | `getPositionToWalkTo` | `:80-94` | le premier air dans la colonne |
//! | `getRequiredResearchEffect` | `:96-100` | `effects/plantationsea` |
//! | `getRequiredTool` | `:102-106` | `none` |
//!
//! ## La plantation dans l'eau, et ce que ça change
//!
//! `isValidPlantingBlock` est la **seule** surcharge de cette méthode dans les treize
//! modules (`:56-60`), et c'est pour ça que la famille
//! [`super::super::family::upwards`] la porte comme un champ plutôt que comme « de
//! l'air » en dur. La position de travail est le **fond** (le sable du rivage), le varech
//! monte dans l'eau à `above()`, et la récolte tombe à `above(2)` comme toutes les
//! montantes.
//!
//! ## La marche, `:80-94`
//!
//! Un planteur ne nage pas : la case où il doit se tenir est **au-dessus de l'eau**, pas
//! dans la colonne. Java parcourt donc `above(0)..above(max + 1)` et rend la première
//! case d'air — c'est-à-dire la surface. Si la colonne entière est pleine (pas d'air
//! jusqu'à 26 blocs), il rend la position de travail et `walkToSafePos` échouera, ce que
//! le planteur nomme `WorkRefusal::NotAtField`.

use crate::ai::facts::Pos;

use super::super::family::upwards::{self, Upwards};
use super::super::world::{above, BlockId, BlockState, Draw, FieldWorld, ItemId};
use super::super::{Answer, SpecificModule, Tool};

/// `BuildingExtensionRegistries.PLANTATION_KELP_FIELD_ID` (`:30`).
pub const EXTENSION: &str = "plantation_kelp";
/// `SchematicTagConstants.KELP_FIELD` (`:65`).
pub const FIELD_TAG: &str = "kelp_field";
/// `SchematicTagConstants.KELP_CROP` (`:66`).
pub const WORK_TAG: &str = "kelp";

/// `KelpPlantModule.MIN_HEIGHT` (`:36`).
pub const MIN_HEIGHT: u32 = 2;

/// `GrowingPlantHeadBlock.MAX_AGE`, tel que `KelpPlantModule.getMaximumPlantLength` le
/// rend (`:41`, `:74-78`).
///
/// **Valeur vanilla, hors sources** : `25` en 1.20.1. `MANQUANT.md` §3.
pub const MAX_HEIGHT: u32 = 25;

const UPWARDS: Upwards = Upwards {
    planting: is_water,
    harvest: is_kelp,
    minimum_length: MIN_HEIGHT,
    maximum_length: Some(MAX_HEIGHT),
};

/// `KelpPlantModule.isValidPlantingBlock` (`:56-60`).
fn is_water(state: BlockState) -> bool {
    state.id == BlockId::WATER
}

/// `KelpPlantModule.isValidHarvestBlock` (`:62-66`).
fn is_kelp(state: BlockState) -> bool {
    state.id == BlockId::KELP || state.id == BlockId::KELP_PLANT
}

/// La culture de varech.
pub struct Kelp;

impl SpecificModule for Kelp {
    fn extension(&self) -> &'static str {
        EXTENSION
    }

    fn field_tag(&self) -> &'static str {
        FIELD_TAG
    }

    fn work_tag(&self) -> &'static str {
        WORK_TAG
    }

    /// `getItem()` : `Items.KELP` (`ModBuildingExtensionsInitializer.java:43`).
    fn item(&self) -> ItemId {
        ItemId::KELP
    }

    fn planted_block(&self) -> BlockId {
        BlockId::KELP
    }

    /// `KelpPlantModule.getRequiredResearchEffect` (`:96-100`).
    fn required_research(&self) -> Option<&'static str> {
        Some("minecolonies:effects/plantationsea")
    }

    /// `KelpPlantModule.getRequiredTool` (`:102-106`).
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

    /// `KelpPlantModule.getPositionToWalkTo` (`:80-94`) : le premier air de la colonne.
    fn position_to_walk_to(&self, world: &FieldWorld, working_position: Pos) -> Pos {
        // `:85` — `i < getMaximumPlantLength() + 1`, donc de 0 à 25.
        for offset in 0..=MAX_HEIGHT as i32 {
            let candidate = above(working_position, offset);
            if world.at(candidate).is_air() {
                return candidate; // :87-89
            }
        }
        working_position // :93
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_work_09::facts::PlantAction;
    use crate::ai_work_09::plantation_specific::{Refusal, Scripted};

    /// Une colonne d'eau de `depth` blocs au-dessus du fond.
    fn sea(at: Pos, depth: i32) -> FieldWorld {
        let mut world = FieldWorld::new().with(at, BlockState::of(BlockId::SAND));
        for step in 1..=depth {
            world.set(above(at, step), BlockState::water(BlockId::WATER));
        }
        world
    }

    #[test]
    fn kelp_is_planted_into_the_water_column() {
        // `:56-60` : le bloc au-dessus est de l'eau, et c'est là qu'on pose.
        let at = Pos::new(2, 50, 2);
        let answer = Kelp.decide_field_work(&sea(at, 3), at);
        assert_eq!(answer.action(), PlantAction::Plant);
        assert_eq!(answer.work.action_position, Some(Pos::new(2, 51, 2)));
    }

    #[test]
    fn air_above_the_seabed_is_not_water_and_is_refused_by_the_family() {
        // Un fond à sec : `isValidPlantingBlock` est faux, `isValidHarvestBlock` aussi,
        // donc c'est `CLEAR` (`UpwardsGrowingPlantModule.java:93-96`).
        let at = Pos::new(2, 50, 2);
        let answer = Kelp.decide_field_work(&FieldWorld::new(), at);
        assert_eq!(answer.action(), PlantAction::Clear);
        assert_eq!(
            answer.why,
            Some(Refusal::SpotTaken {
                at: Pos::new(2, 51, 2)
            })
        );
    }

    #[test]
    fn two_kelps_are_harvested_at_the_third_block() {
        // Minimum 2 (`:36`) et coupe à `above(2)`.
        let at = Pos::new(0, 50, 0);
        let world = sea(at, 3)
            .with(Pos::new(0, 51, 0), BlockState::water(BlockId::KELP))
            .with(Pos::new(0, 52, 0), BlockState::water(BlockId::KELP_PLANT))
            .with(Pos::new(0, 53, 0), BlockState::water(BlockId::KELP_PLANT));
        let answer = Kelp.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::Harvest);
        assert_eq!(answer.work.action_position, Some(Pos::new(0, 52, 0)));
    }

    #[test]
    fn a_single_kelp_waits() {
        let at = Pos::new(0, 50, 0);
        let world = sea(at, 1).with(Pos::new(0, 51, 0), BlockState::water(BlockId::KELP));
        let answer = Kelp.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::None);
        assert_eq!(
            answer.why,
            Some(Refusal::MinimumLengthNotReached { minimum: 2 })
        );
    }

    #[test]
    fn the_planter_walks_to_the_surface_and_not_into_the_water() {
        // `:85-89` : la première case d'air en partant du fond.
        let at = Pos::new(7, 50, 7);
        assert_eq!(
            Kelp.position_to_walk_to(&sea(at, 4), at),
            Pos::new(7, 55, 7)
        );
    }

    #[test]
    fn a_sealed_column_falls_back_to_the_working_position() {
        // `:93` : pas d'air avant 26 blocs, il rend la position de travail.
        let at = Pos::new(7, 50, 7);
        let mut world = sea(at, 1);
        for offset in 1..=30 {
            world.set(above(at, offset), BlockState::water(BlockId::KELP_PLANT));
        }
        assert_eq!(Kelp.position_to_walk_to(&world, at), at);
    }

    #[test]
    fn the_column_is_measured_up_to_twenty_five() {
        // `:142-157` : 25 blocs sur 25 valent 1.0 ; 5 blocs valent 0.2.
        let at = Pos::new(0, 50, 0);
        let full = sea(at, MAX_HEIGHT as i32);
        let mut world = full;
        for step in 1..=MAX_HEIGHT as i32 {
            world.set(above(at, step), BlockState::water(BlockId::KELP_PLANT));
        }
        let mut draw = Scripted::new(&[0.999]);
        assert_eq!(
            Kelp.next_working_position(&world, &[at], &mut draw),
            Some(at)
        );
        assert_eq!(MAX_HEIGHT, 25);
    }

    #[test]
    fn the_module_declares_its_identity() {
        assert_eq!(Kelp.field_tag(), "kelp_field");
        assert_eq!(Kelp.work_tag(), "kelp");
        assert_eq!(Kelp.item(), ItemId::KELP);
        assert_eq!(
            Kelp.required_research(),
            Some("minecolonies:effects/plantationsea")
        );
        assert_eq!(Kelp.required_tool(), Tool::None);
        assert_eq!(Kelp.action_limit(), 10);
        assert_eq!(Kelp.valid_bonemeal(), &[], "le varech ne se bonemeale pas");
    }
}
