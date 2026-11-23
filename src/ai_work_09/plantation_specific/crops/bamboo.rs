//! `BambooPlantModule.java` (79 lignes) : le bambou, la seule culture montante **avec un
//! maximum**, et donc la seule de sa famille qui jette un dé.
//!
//! ## Ce qu'elle surcharge
//!
//! | Surcharge | Ligne | Valeur |
//! | --- | --- | --- |
//! | `isValidHarvestBlock` | `:50-54` | `BAMBOO` **ou** `BAMBOO_SAPLING` |
//! | `getMinimumPlantLength` | `:56-60` | **6** |
//! | `getMaximumPlantLength` | `:62-66` | **`BambooStalkBlock.MAX_HEIGHT`** (16) |
//! | `getRequiredResearchEffect` | `:68-72` | `effects/plantationjungle` |
//! | `getRequiredTool` | `:74-78` | `axe` |
//!
//! ## Ce que le maximum change, et c'est tout le fichier
//!
//! Sans maximum, `canHarvest` ne teste qu'un bloc (`UpwardsGrowingPlantModule.java:
//! 158-162`). Avec un maximum, `getNextWorkingPosition` mesure la colonne entière et
//! tire : `random.nextFloat() < hauteur / maximum` (`:142-157`). Un bambou de 12 blocs
//! sur 16 est donc choisi trois fois sur quatre, un bambou de 6 trois fois sur huit — le
//! planteur préfère les champs mûrs sans jamais ignorer les jeunes.
//!
//! **Le bambou est planté par colonne, pas par case** : la position de travail est le
//! bloc de sol, la pousse se pose à `above()` (`:67`), et la récolte tombe à `above(2)`
//! (`:64`) — le troisième bloc de la colonne, pas le premier. Casser là fait tomber tout
//! ce qui est au-dessus, ce que la famille exige explicitement
//! (`UpwardsGrowingPlantModule.java:20-25`).
//!
//! `BAMBOO_SAPLING` compte comme du bambou : un bambou fraîchement planté a cet état-là
//! une fraction de seconde, et Java refuse de le traiter comme un obstacle.

use crate::ai::facts::Pos;

use super::super::family::upwards::{self, Upwards};
use super::super::world::{above, BlockId, BlockState, Draw, FieldWorld, ItemId};
use super::super::{Answer, SpecificModule, Tool};

/// `BuildingExtensionRegistries.PLANTATION_BAMBOO_FIELD_ID` (`:27`).
pub const EXTENSION: &str = "plantation_bamboo";
/// `SchematicTagConstants.BAMBOO_FIELD` (`:59`).
pub const FIELD_TAG: &str = "bamboo_field";
/// `SchematicTagConstants.BAMBOO_CROP` (`:60`).
pub const WORK_TAG: &str = "bamboo";

/// `BambooPlantModule.MIN_HEIGHT` (`:30`).
pub const MIN_HEIGHT: u32 = 6;

/// `BambooStalkBlock.MAX_HEIGHT`, tel que `BambooPlantModule.getMaximumPlantLength` le
/// rend (`:35`, `:62-66`).
///
/// **Valeur vanilla, hors sources** : `16` en 1.20.1. Le Java la lit dans la classe du
/// bloc, pas dans une constante du mod ; `MANQUANT.md` §3 dit ce qu'il faudrait pour la
/// citer ligne et fichier.
pub const MAX_HEIGHT: u32 = 16;

const UPWARDS: Upwards = Upwards {
    planting: upwards::air,
    harvest: is_bamboo,
    minimum_length: MIN_HEIGHT,
    maximum_length: Some(MAX_HEIGHT),
};

/// `BambooPlantModule.isValidHarvestBlock` (`:50-54`).
fn is_bamboo(state: BlockState) -> bool {
    state.id == BlockId::BAMBOO || state.id == BlockId::BAMBOO_SAPLING
}

/// La culture de bambou.
pub struct Bamboo;

impl SpecificModule for Bamboo {
    fn extension(&self) -> &'static str {
        EXTENSION
    }

    fn field_tag(&self) -> &'static str {
        FIELD_TAG
    }

    fn work_tag(&self) -> &'static str {
        WORK_TAG
    }

    /// `getItem()` : `Items.BAMBOO` (`ModBuildingExtensionsInitializer.java:33`).
    fn item(&self) -> ItemId {
        ItemId::BAMBOO
    }

    fn planted_block(&self) -> BlockId {
        BlockId::BAMBOO
    }

    /// `BambooPlantModule.getRequiredResearchEffect` (`:68-72`) :
    /// `ResearchConstants.PLANTATION_JUNGLE` (`:153`).
    fn required_research(&self) -> Option<&'static str> {
        Some("minecolonies:effects/plantationjungle")
    }

    /// `BambooPlantModule.getRequiredTool` (`:74-78`).
    fn required_tool(&self) -> Tool {
        Tool::Axe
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
    use crate::ai_work_09::plantation_specific::{Refusal, Scripted};

    /// Une colonne de bambou de `height` blocs au-dessus de la position de travail.
    fn column(at: Pos, height: u32) -> FieldWorld {
        let mut world = FieldWorld::new().with(at, BlockState::of(BlockId::SAND));
        for step in 1..=height {
            world.set(above(at, step as i32), BlockState::of(BlockId::BAMBOO));
        }
        world
    }

    #[test]
    fn the_bamboo_is_planted_one_block_above_the_working_position() {
        // `:67` — `.plant(workingPosition.above())`.
        let at = Pos::new(0, 64, 0);
        let world = FieldWorld::new().with(at, BlockState::of(BlockId::SAND));
        let answer = Bamboo.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::Plant);
        assert_eq!(answer.work.action_position, Some(Pos::new(0, 65, 0)));
    }

    #[test]
    fn six_bamboos_are_harvested_at_the_third_block() {
        // Minimum 6 (`:30`, `:56-60`) et coupe à `above(2)` (`:64`).
        let at = Pos::new(3, 64, 3);
        let answer = Bamboo.decide_field_work(&column(at, MIN_HEIGHT), at);
        assert_eq!(answer.action(), PlantAction::Harvest);
        assert_eq!(answer.work.action_position, Some(Pos::new(3, 66, 3)));
    }

    #[test]
    fn five_bamboos_wait_and_say_why() {
        // `:158-162` : `above(6)` est de l'air, donc `canHarvest` est faux, donc `NONE`.
        let at = Pos::new(3, 64, 3);
        let answer = Bamboo.decide_field_work(&column(at, MIN_HEIGHT - 1), at);
        assert_eq!(answer.action(), PlantAction::None);
        assert_eq!(
            answer.why,
            Some(Refusal::MinimumLengthNotReached { minimum: 6 })
        );
    }

    #[test]
    fn a_bamboo_sapling_counts_as_bamboo() {
        // `:53` : `BAMBOO || BAMBOO_SAPLING`.
        let at = Pos::new(0, 64, 0);
        let mut world = FieldWorld::new().with(at, BlockState::of(BlockId::SAND));
        for step in 1..=MIN_HEIGHT {
            world.set(
                above(at, step as i32),
                BlockState::of(BlockId::BAMBOO_SAPLING),
            );
        }
        assert_eq!(
            Bamboo.decide_field_work(&world, at).action(),
            PlantAction::Harvest
        );
    }

    #[test]
    fn the_column_is_measured_up_to_sixteen() {
        // `:142-157` : la boucle s'arrête au maximum, même si le bambou continue.
        let at = Pos::new(0, 64, 0);
        let tall = column(at, MAX_HEIGHT + 4);
        // 16 blocs mesurés sur 16 : `currentHeight / max = 1.0`, tout tirage passe.
        let mut always = Scripted::new(&[0.999]);
        assert_eq!(
            Bamboo.next_working_position(&tall, &[at], &mut always),
            Some(at)
        );
        // La même colonne, un tirage à 0.9999999 est encore sous 1.0 ; mais une colonne
        // de 8 blocs ne donne que 8/16 : un tirage de 0.6 la refuse.
        let half = column(at, 8);
        let mut refuses = Scripted::new(&[0.6]);
        assert_eq!(
            Bamboo.next_working_position(&half, &[at], &mut refuses),
            None
        );
        assert_eq!(refuses.taken(), 1, "un tirage par position examinée");
    }

    #[test]
    fn a_short_column_is_never_offered_even_if_the_die_says_yes() {
        // `:144-153` : la boucle part de `minimumPlantLength`, donc `currentHeight` reste
        // à 0 sous six blocs et la chance est nulle.
        let at = Pos::new(0, 64, 0);
        let mut draw = Scripted::new(&[0.0, 0.0]);
        assert_eq!(
            Bamboo.next_working_position(&column(at, 4), &[at], &mut draw),
            None
        );
        assert_eq!(
            draw.taken(),
            1,
            "chaque position examinée tire une fois"
        );
    }

    #[test]
    fn an_obstacle_in_the_column_is_cleared() {
        // `:93-96`, l'obstacle est à `above()` et c'est là qu'on dégage (`:70`).
        let at = Pos::new(1, 64, 1);
        let world = FieldWorld::new()
            .with(at, BlockState::of(BlockId::SAND))
            .with(Pos::new(1, 65, 1), BlockState::of(BlockId::of("minecraft:stone")));
        let answer = Bamboo.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::Clear);
        assert_eq!(answer.work.action_position, Some(Pos::new(1, 65, 1)));
        assert_eq!(
            answer.why,
            Some(Refusal::SpotTaken {
                at: Pos::new(1, 65, 1)
            })
        );
    }

    #[test]
    fn the_module_declares_its_identity() {
        assert_eq!(Bamboo.field_tag(), "bamboo_field");
        assert_eq!(Bamboo.work_tag(), "bamboo");
        assert_eq!(Bamboo.item(), ItemId::BAMBOO);
        assert_eq!(
            Bamboo.required_research(),
            Some("minecolonies:effects/plantationjungle")
        );
        assert_eq!(Bamboo.required_tool(), Tool::Axe);
        assert_eq!(Bamboo.action_limit(), 10);
        assert_eq!(MIN_HEIGHT, 6);
        assert_eq!(MAX_HEIGHT, 16);
    }
}
