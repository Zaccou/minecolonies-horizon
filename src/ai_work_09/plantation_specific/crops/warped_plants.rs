//! `WarpedPlantsPlantModule.java` (58 lignes) : les plantes biscornues, copie conforme de
//! [`super::crimson_plants`] dans l'autre bois.
//!
//! ## Ce qu'elle surcharge
//!
//! | Surcharge | Ligne | Valeur |
//! | --- | --- | --- |
//! | `getPercentageChance` | `:41-45` | **35** % |
//! | `getRequiredResearchEffect` | `:47-51` | `effects/plantationnether` |
//! | `getRequiredTool` | `:53-57` | `none` |
//!
//! **Les deux fichiers sont identiques corps pour corps** — mêmes lignes, mêmes valeurs,
//! seuls le nom de classe et les identifiants changent. Mesuré : sur 58 lignes, les deux
//! ne diffèrent que par les lignes 21, 26-36, 42 (retour de `CHANCE`) et 50 (retour de la
//! recherche), c'est-à-dire par des noms. Le port garde deux modules distincts (deux
//! tags, deux items, deux blocs) mais **une seule paire de crochets** : ceux de la
//! famille, [`super::super::family::bonemealed::any_block`] et
//! [`super::super::family::bonemealed::air_only`]. Recopier les deux fonctions aurait été
//! la deuxième copie d'une règle que `BoneMealedPlantModule.java:101-104` et `:113-116`
//! portent déjà.
//!
//! La javadoc annonce `WARPED_FUNGUS` et `WARPED_ROOTS` (`:14`) : comme pour l'écarlate,
//! la récolte par défaut attrape les deux.

use crate::ai::facts::Pos;

use super::super::family::bonemealed::{self, Bonemealed};
use super::super::world::{BlockId, BlockState, Draw, FieldWorld, ItemId};
use super::super::{Answer, SpecificModule, Tool};

/// `BuildingExtensionRegistries.PLANTATION_WARPED_PLANTS_FIELD_ID` (`:37`).
pub const EXTENSION: &str = "plantation_warped_plants";
/// `SchematicTagConstants.WARPED_FIELD` (`:79`).
pub const FIELD_TAG: &str = "warpedp_field";
/// `SchematicTagConstants.WARPED_CROP` (`:80`).
pub const WORK_TAG: &str = "warpedp_ground";

/// `WarpedPlantsPlantModule.CHANCE` (`:26`, rendu par `:41-45`).
pub const CHANCE: u32 = 35;

const BONEMEALED: Bonemealed = Bonemealed {
    harvest: bonemealed::any_block,
    bonemeal: bonemealed::air_only,
    chance: CHANCE,
};

/// La culture des plantes biscornues.
pub struct WarpedPlants;

impl SpecificModule for WarpedPlants {
    fn extension(&self) -> &'static str {
        EXTENSION
    }

    fn field_tag(&self) -> &'static str {
        FIELD_TAG
    }

    fn work_tag(&self) -> &'static str {
        WORK_TAG
    }

    /// `getItem()` : `Items.WARPED_FUNGUS` (`ModBuildingExtensionsInitializer.java:71`).
    fn item(&self) -> ItemId {
        ItemId::WARPED_FUNGUS
    }

    fn planted_block(&self) -> BlockId {
        BlockId::of("minecraft:warped_fungus")
    }

    /// `WarpedPlantsPlantModule.getRequiredResearchEffect` (`:47-51`).
    fn required_research(&self) -> Option<&'static str> {
        Some("minecolonies:effects/plantationnether")
    }

    /// `WarpedPlantsPlantModule.getRequiredTool` (`:53-57`).
    fn required_tool(&self) -> Tool {
        Tool::None
    }

    /// `BoneMealedPlantModule.getValidBonemeal` (`:186-190`).
    fn valid_bonemeal(&self) -> &'static [ItemId] {
        &[ItemId::BONE_MEAL, ItemId::COMPOST]
    }

    /// `BoneMealedPlantModule.getMaxWorkingPositions` (`:181-184`) : `MAX_PLANTS` = 121
    /// (`:37`), et non le défaut de 20 d'`AbstractPlantationModule.java:115-118`.
    /// Les plantes biscornues n'y changent rien, elles héritent de la famille.
    fn max_working_positions(&self) -> u32 {
        bonemealed::max_working_positions()
    }

    fn action_limit(&self) -> u32 {
        bonemealed::ACTION_LIMIT
    }

    fn decide_field_work(&self, world: &FieldWorld, working_position: Pos) -> Answer {
        BONEMEALED.decide(world, working_position)
    }

    fn next_working_position(
        &self,
        world: &FieldWorld,
        positions: &[Pos],
        draw: &mut dyn Draw,
    ) -> Option<Pos> {
        BONEMEALED.next_position(world, positions, draw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_work_09::facts::PlantAction;
    use crate::ai_work_09::plantation_specific::{above, Scripted};

    fn ground(at: Pos) -> FieldWorld {
        FieldWorld::new().with(at, BlockState::of(BlockId::of("minecraft:warped_nylium")))
    }

    #[test]
    fn a_warped_fungus_is_harvested_one_block_above() {
        let at = Pos::new(0, 64, 0);
        let world = ground(at).with(
            above(at, 1),
            BlockState::of(BlockId::of("minecraft:warped_fungus")),
        );
        let answer = WarpedPlants.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::Harvest);
        assert_eq!(answer.work.action_position, Some(above(at, 1)));
    }

    #[test]
    fn warped_roots_are_harvested_too() {
        let at = Pos::new(0, 64, 0);
        let world = ground(at).with(
            above(at, 1),
            BlockState::of(BlockId::of("minecraft:warped_roots")),
        );
        assert_eq!(
            WarpedPlants.decide_field_work(&world, at).action(),
            PlantAction::Harvest
        );
    }

    #[test]
    fn bare_ground_is_bone_mealed_on_the_ground() {
        let at = Pos::new(0, 64, 0);
        let answer = WarpedPlants.decide_field_work(&ground(at), at);
        assert_eq!(answer.action(), PlantAction::Bonemeal);
        assert_eq!(answer.work.action_position, Some(at));
    }

    #[test]
    fn the_chance_is_thirty_five() {
        let at = Pos::new(0, 64, 0);
        let mut passes = Scripted::new(&[0.34]).with_indices(&[0]);
        assert_eq!(
            WarpedPlants.next_working_position(&ground(at), &[at], &mut passes),
            Some(at)
        );
        let mut fails = Scripted::new(&[0.35]);
        assert_eq!(
            WarpedPlants.next_working_position(&ground(at), &[at], &mut fails),
            None
        );
    }

    #[test]
    fn the_module_declares_its_identity() {
        assert_eq!(WarpedPlants.field_tag(), "warpedp_field");
        assert_eq!(WarpedPlants.work_tag(), "warpedp_ground");
        assert_eq!(WarpedPlants.item(), ItemId::WARPED_FUNGUS);
        assert_eq!(
            WarpedPlants.required_research(),
            Some("minecolonies:effects/plantationnether")
        );
        assert_eq!(WarpedPlants.required_tool(), Tool::None);
        assert_eq!(
            WarpedPlants.valid_bonemeal(),
            &[ItemId::BONE_MEAL, ItemId::COMPOST]
        );
        assert_eq!(WarpedPlants.action_limit(), 1);
        assert_eq!(
            WarpedPlants.max_working_positions(),
            121,
            "`BoneMealedPlantModule.java:181-184`, `:37`"
        );
        assert_eq!(CHANCE, 35);
    }
}
