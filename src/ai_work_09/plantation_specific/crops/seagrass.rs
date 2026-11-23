//! `SeagrassPlantModule.java` (87 lignes) : l'herbe marine, une culture **bonemealée**
//! dans l'eau.
//!
//! ## Ce qu'elle surcharge
//!
//! | Surcharge | Ligne | Valeur |
//! | --- | --- | --- |
//! | `getRequiredResearchEffect` | `:49-53` | `effects/plantationsea` |
//! | `applyBonemeal` | `:55-60` | sur `workPosition.above()` |
//! | `getRequiredTool` | `:62-66` | `none` |
//! | `isValidHarvestBlock` | `:68-72` | de l'eau **et** `SEAGRASS`/`TALL_SEAGRASS` |
//! | `isValidBonemealLocation` | `:74-78` | `Blocks.WATER` |
//! | `getValidBonemeal` | `:80-86` | `BONE_MEAL` seulement |
//!
//! Et une **héritée en Java**, qu'elle ne surcharge pas : `getMaxWorkingPositions`
//! (`BoneMealedPlantModule.java:181-184`) rend **121** (`:37`), pas le défaut de 20
//! (`AbstractPlantationModule.java:115-118`). Seule la pickle de mer quitte ce chiffre.
//! Le port la déclare quand même dans son `impl` (une ligne, qui rend la constante de la
//! famille) pour que le chiffre soit visible depuis la culture et non seulement depuis la
//! famille.
//!
//! ## Le bonemeal, qui ne vise pas le même bloc selon la méthode
//!
//! `decideFieldWork` rend `.bonemeal(workingPosition)` (`BoneMealedPlantModule.java:66`)
//! — le **sol** —, et `applyBonemeal` applique `BoneMealItem.growWaterPlant(...,
//! workPosition.above(), Direction.UP)` (`:58`) — l'**eau au-dessus**. Le port garde
//! l'action à la position de travail, comme Java, et documente ici que c'est le module
//! qui remonte d'un bloc au moment d'agir.
//!
//! ## Pourquoi seulement du bonemeal vanilla
//!
//! `getValidBonemeal` rend `List.of(Items.BONE_MEAL)` (`:81-86`) et le commentaire de
//! `:83-84` dit pourquoi : **seul** `BoneMealItem` a `growWaterPlant`, le compost du mod
//! ne l'a pas. La famille [`super::super::family::bonemealed`] accepte
//! `BONE_MEAL` + `minecolonies:compost` (`BoneMealedPlantModule.java:187-190`) ; cette
//! culture retire le compost.

use crate::ai::facts::Pos;

use super::super::family::bonemealed::{self, Bonemealed};
use super::super::world::{BlockId, BlockState, Draw, FieldWorld, ItemId};
use super::super::{Answer, SpecificModule, Tool};

/// `BuildingExtensionRegistries.PLANTATION_SEAGRASS_FIELD_ID` (`:31`).
pub const EXTENSION: &str = "plantation_seagrass";
/// `SchematicTagConstants.SEA_GRASS_FIELD` (`:67`).
pub const FIELD_TAG: &str = "seagrass_field";
/// `SchematicTagConstants.SEA_GRASS_CROP` (`:68`).
pub const WORK_TAG: &str = "seagrass";

const BONEMEALED: Bonemealed = Bonemealed {
    harvest: is_harvestable,
    bonemeal: is_water,
    chance: bonemealed::DEFAULT_CHANCE,
};

/// `SeagrassPlantModule.isValidHarvestBlock` (`:68-72`) : le fluide est de l'eau **et**
/// le bloc est de l'herbe marine.
fn is_harvestable(state: BlockState) -> bool {
    state.is_water() && (state.id == BlockId::SEAGRASS || state.id == BlockId::TALL_SEAGRASS)
}

/// `SeagrassPlantModule.isValidBonemealLocation` (`:74-78`) : `blockState.is(Blocks.WATER)`.
fn is_water(state: BlockState) -> bool {
    state.id == BlockId::WATER
}

/// La culture d'herbe marine.
pub struct Seagrass;

impl SpecificModule for Seagrass {
    fn extension(&self) -> &'static str {
        EXTENSION
    }

    fn field_tag(&self) -> &'static str {
        FIELD_TAG
    }

    fn work_tag(&self) -> &'static str {
        WORK_TAG
    }

    /// `getItem()` : `Items.SEAGRASS` (`ModBuildingExtensionsInitializer.java:47`).
    fn item(&self) -> ItemId {
        ItemId::SEAGRASS
    }

    fn planted_block(&self) -> BlockId {
        BlockId::SEAGRASS
    }

    /// `SeagrassPlantModule.getRequiredResearchEffect` (`:49-53`).
    fn required_research(&self) -> Option<&'static str> {
        Some("minecolonies:effects/plantationsea")
    }

    /// `SeagrassPlantModule.getRequiredTool` (`:62-66`).
    fn required_tool(&self) -> Tool {
        Tool::None
    }

    /// `SeagrassPlantModule.getValidBonemeal` (`:80-86`) : le bonemeal vanilla seulement.
    fn valid_bonemeal(&self) -> &'static [ItemId] {
        &[ItemId::BONE_MEAL]
    }

    /// `BoneMealedPlantModule.getMaxWorkingPositions` (`:181-184`) : `MAX_PLANTS` = 121
    /// (`:37`), et non le défaut de 20 d'`AbstractPlantationModule.java:115-118`.
    /// L'herbe marine n'y change rien, elle hérite de la famille.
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
    use crate::ai_work_09::plantation_specific::{above, Refusal, Scripted};

    fn seabed(at: Pos) -> FieldWorld {
        FieldWorld::new().with(at, BlockState::of(BlockId::SAND))
    }

    #[test]
    fn water_above_the_seabed_is_bone_mealed_on_the_seabed() {
        // `BoneMealedPlantModule.java:66` : l'action vise la position de travail, pas
        // l'eau. `applyBonemeal` (`:58`) remontera d'un bloc.
        let at = Pos::new(3, 50, 3);
        let world = seabed(at).with(above(at, 1), BlockState::of(BlockId::WATER));
        let answer = Seagrass.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::Bonemeal);
        assert_eq!(answer.work.action_position, Some(at));
        assert_eq!(answer.why, None);
    }

    #[test]
    fn grown_seagrass_is_harvested_one_block_above() {
        // `:71` et `BoneMealedPlantModule.java:65`.
        let at = Pos::new(3, 50, 3);
        let world = seabed(at).with(above(at, 1), BlockState::water(BlockId::SEAGRASS));
        let answer = Seagrass.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::Harvest);
        assert_eq!(answer.work.action_position, Some(above(at, 1)));
    }

    #[test]
    fn tall_seagrass_counts_as_seagrass() {
        let at = Pos::new(3, 50, 3);
        let world = seabed(at).with(above(at, 1), BlockState::water(BlockId::TALL_SEAGRASS));
        assert_eq!(
            Seagrass.decide_field_work(&world, at).action(),
            PlantAction::Harvest
        );
    }

    #[test]
    fn a_seagrass_without_water_is_not_harvestable() {
        // `:71` : `getFluidState().is(WATER)` d'abord. Un bloc d'herbe marine sec (impossible
        // en jeu, mais lisible dans les faits) n'est ni récoltable ni bonemealable.
        let at = Pos::new(3, 50, 3);
        let world = seabed(at).with(above(at, 1), BlockState::of(BlockId::SEAGRASS));
        let answer = Seagrass.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::None);
        assert_eq!(
            answer.why,
            Some(Refusal::NothingToBonemeal { at: above(at, 1) })
        );
    }

    #[test]
    fn stone_above_the_seabed_is_neither() {
        let at = Pos::new(3, 50, 3);
        let world = seabed(at).with(
            above(at, 1),
            BlockState::of(BlockId::of("minecraft:stone")),
        );
        assert_eq!(
            Seagrass.decide_field_work(&world, at).action(),
            PlantAction::None
        );
    }

    #[test]
    fn only_bone_meal_is_valid_and_the_chance_is_fifty() {
        // `:81-86` retire le compost de `BoneMealedPlantModule.java:189`.
        assert_eq!(Seagrass.valid_bonemeal(), &[ItemId::BONE_MEAL]);
        let at = Pos::new(0, 50, 0);
        let world = seabed(at).with(above(at, 1), BlockState::of(BlockId::WATER));
        // `BoneMealedPlantModule.java:133` : 0.49 < 0.5 passe, 0.5 ne passe pas.
        let mut passes = Scripted::new(&[0.49]).with_indices(&[0]);
        assert_eq!(
            Seagrass.next_working_position(&world, &[at], &mut passes),
            Some(at)
        );
        let mut fails = Scripted::new(&[0.5]);
        assert_eq!(Seagrass.next_working_position(&world, &[at], &mut fails), None);
    }

    #[test]
    fn a_harvestable_position_is_offered_without_a_die() {
        // `BoneMealedPlantModule.java:122-126`.
        let at = Pos::new(0, 50, 0);
        let world = seabed(at).with(above(at, 1), BlockState::water(BlockId::SEAGRASS));
        let mut draw = Scripted::new(&[]);
        assert_eq!(
            Seagrass.next_working_position(&world, &[at], &mut draw),
            Some(at)
        );
        assert_eq!(draw.taken(), 0);
    }

    #[test]
    fn the_module_declares_its_identity() {
        assert_eq!(Seagrass.field_tag(), "seagrass_field");
        assert_eq!(Seagrass.work_tag(), "seagrass");
        assert_eq!(Seagrass.item(), ItemId::SEAGRASS);
        assert_eq!(
            Seagrass.required_research(),
            Some("minecolonies:effects/plantationsea")
        );
        assert_eq!(Seagrass.required_tool(), Tool::None);
        assert_eq!(Seagrass.action_limit(), 1, "`BoneMealedPlantModule.java:171`");
        assert_eq!(
            Seagrass.max_working_positions(),
            121,
            "`BoneMealedPlantModule.java:181-184` (121 = `:37`), pas le défaut de 20"
        );
    }
}
