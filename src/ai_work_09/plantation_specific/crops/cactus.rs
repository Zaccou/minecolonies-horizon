//! `CactusPlantModule.java` (46 lignes) : le cactus, et **la règle du sable qui n'est pas
//! dans ce fichier**.
//!
//! ## Ce que la classe fait
//!
//! Deux surcharges de plus que la canne à sucre, et les mêmes par défaut :
//! `isValidHarvestBlock` reconnaît le cactus (`:35-39`), `getRequiredTool` répond
//! `none` (`:41-45`). Longueur minimale 3, pas de maximum, dix actions par champ.
//!
//! ## Ce qu'elle ne fait pas, et que le brief croyait qu'elle faisait
//!
//! **Elle ne regarde jamais le sol.** `isValidPlantingBlock` n'est pas surchargé : le
//! cactus se pose sur de l'air (`UpwardsGrowingPlantModule.java:113-116`), c'est-à-dire
//! sur n'importe quoi. La règle du sable est celle de vanilla — `CactusBlock.canSurvive`
//! exige le tag `minecraft:sand` sous le bloc — et `EntityAIWorkPlanter.
//! handlePlantingAction` (`:301-327`) ne la consulte pas : il fait
//! `world.setBlockAndUpdate` et le bloc est cassé à la mise à jour suivante, l'item étant
//! déjà consommé (`:318-322`).
//!
//! Le port garde les deux étages séparés : [`SpecificModule::decide_field_work`] rend
//! exactement ce que le module Java rend, et [`SpecificModule::precondition`] refuse la
//! pose que vanilla annulerait. C'est le seul endroit du dossier où le port change ce qui
//! se passe — `PLANTATION_SPECIFIC.md` §4 le compte comme divergence assumée.

use crate::ai::facts::Pos;

use super::super::family::upwards::{self, Upwards};
use super::super::refusal::Refusal;
use super::super::world::{BlockId, BlockState, Draw, FieldWorld, ItemId};
use super::super::{Answer, SpecificModule, Tool};

/// `BuildingExtensionRegistries.PLANTATION_CACTUS_FIELD_ID` (`:26`).
pub const EXTENSION: &str = "plantation_cactus";
/// `SchematicTagConstants.CACTUS_FIELD` (`:57`).
pub const FIELD_TAG: &str = "cactus_field";
/// `SchematicTagConstants.CACTUS_CROP` (`:58`).
pub const WORK_TAG: &str = "cactus";

/// Le tag que vanilla exige sous un cactus : `BlockTags.SAND`.
///
/// **Hors sources** : ni `CactusPlantModule.java` ni `EntityAIWorkPlanter.java` ne
/// nomment ce tag ; il vit dans `CactusBlock.canSurvive`, que ce dépôt ne contient pas.
/// `MANQUANT.md` §3 dit ce qu'il faudrait pour le citer.
pub const SOIL_TAG: &str = "#minecraft:sand";

/// La longueur minimale est celle de la famille (`UpwardsGrowingPlantModule.java:32`).
pub const MINIMUM_LENGTH: u32 = upwards::DEFAULT_MINIMUM_LENGTH;

const UPWARDS: Upwards = Upwards {
    planting: upwards::air,
    harvest: is_cactus,
    minimum_length: MINIMUM_LENGTH,
    maximum_length: None,
};

/// `CactusPlantModule.isValidHarvestBlock` (`:35-39`).
fn is_cactus(state: BlockState) -> bool {
    state.id == BlockId::CACTUS
}

/// La culture de cactus.
pub struct Cactus;

impl SpecificModule for Cactus {
    fn extension(&self) -> &'static str {
        EXTENSION
    }

    fn field_tag(&self) -> &'static str {
        FIELD_TAG
    }

    fn work_tag(&self) -> &'static str {
        WORK_TAG
    }

    /// `getItem()` : `Items.CACTUS` (`ModBuildingExtensionsInitializer.java:30`).
    fn item(&self) -> ItemId {
        ItemId::CACTUS
    }

    fn planted_block(&self) -> BlockId {
        BlockId::CACTUS
    }

    /// `CactusPlantModule.getRequiredTool` (`:41-45`).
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

    /// La règle de vanilla que le module suppose : du sable sous le cactus.
    ///
    /// Le bloc sous le cactus est **la position de travail** (le cactus est posé à
    /// `above()`, `UpwardsGrowingPlantModule.java:67`).
    fn precondition(
        &self,
        world: &FieldWorld,
        working_position: Pos,
        _action_position: Pos,
    ) -> Result<(), Refusal> {
        if world.at(working_position).id.is_sand() {
            return Ok(());
        }
        Err(Refusal::SoilNotSand {
            at: working_position,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_work_09::facts::PlantAction;
    use crate::ai_work_09::plantation_specific::Scripted;

    #[test]
    fn sand_carries_a_cactus() {
        let at = Pos::new(7, 63, 7);
        let world = FieldWorld::new().with(at, BlockState::of(BlockId::SAND));
        assert_eq!(Cactus.precondition(&world, at, Pos::new(7, 64, 7)), Ok(()));
        let red = FieldWorld::new().with(at, BlockState::of(BlockId::RED_SAND));
        assert_eq!(
            Cactus.precondition(&red, at, Pos::new(7, 64, 7)),
            Ok(()),
            "`#minecraft:sand` contient les deux sables"
        );
    }

    #[test]
    fn a_soil_that_is_not_sand_is_refused_by_name() {
        // La règle n'est pas dans le module (`CactusPlantModule.java:35-45`) : c'est
        // `CactusBlock.canSurvive` que le port nomme ici.
        let at = Pos::new(7, 63, 7);
        for soil in [
            BlockId::of("minecraft:dirt"),
            BlockId::of("minecraft:grass_block"),
            BlockId::AIR,
        ] {
            let world = FieldWorld::new().with(at, BlockState::of(soil));
            assert_eq!(
                Cactus.precondition(&world, at, Pos::new(7, 64, 7)),
                Err(Refusal::SoilNotSand { at }),
                "{soil}"
            );
        }
    }

    #[test]
    fn the_module_itself_does_not_look_at_the_soil() {
        // Ce que Java fait : il répond `PLANT` sur de la terre comme sur du sable, parce
        // que `isValidPlantingBlock` n'est que « de l'air au-dessus ».
        let at = Pos::new(7, 63, 7);
        let dirt = FieldWorld::new().with(at, BlockState::of(BlockId::of("minecraft:dirt")));
        let answer = Cactus.decide_field_work(&dirt, at);
        assert_eq!(answer.action(), PlantAction::Plant);
        assert_eq!(answer.work.action_position, Some(Pos::new(7, 64, 7)));
    }

    #[test]
    fn a_three_high_cactus_is_harvested_at_the_second() {
        // `:63-65` et `:160-161`.
        let at = Pos::new(0, 63, 0);
        let mut world = FieldWorld::new().with(at, BlockState::of(BlockId::SAND));
        for height in 1..=3 {
            world.set(
                Pos::new(0, 63 + height, 0),
                BlockState::of(BlockId::CACTUS),
            );
        }
        let answer = Cactus.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::Harvest);
        assert_eq!(answer.work.action_position, Some(Pos::new(0, 65, 0)));
    }

    #[test]
    fn a_two_high_cactus_waits() {
        let at = Pos::new(0, 63, 0);
        let world = FieldWorld::new()
            .with(at, BlockState::of(BlockId::SAND))
            .with(Pos::new(0, 64, 0), BlockState::of(BlockId::CACTUS))
            .with(Pos::new(0, 65, 0), BlockState::of(BlockId::CACTUS));
        let answer = Cactus.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::None);
        assert_eq!(
            answer.why,
            Some(Refusal::MinimumLengthNotReached {
                minimum: MINIMUM_LENGTH
            })
        );
    }

    #[test]
    fn a_cactus_grows_without_a_dice_roll() {
        // Sans maximum, `canHarvest` ne tire pas (`:158-162`).
        let at = Pos::new(0, 63, 0);
        let world = FieldWorld::new()
            .with(at, BlockState::of(BlockId::SAND))
            .with(Pos::new(0, 64, 0), BlockState::of(BlockId::CACTUS))
            .with(Pos::new(0, 65, 0), BlockState::of(BlockId::CACTUS))
            .with(Pos::new(0, 66, 0), BlockState::of(BlockId::CACTUS));
        let mut draw = Scripted::new(&[0.99]);
        assert_eq!(
            Cactus.next_working_position(&world, &[at], &mut draw),
            Some(at)
        );
        assert_eq!(draw.taken(), 0);
    }

    #[test]
    fn the_module_declares_its_identity() {
        assert_eq!(Cactus.field_tag(), "cactus_field");
        assert_eq!(Cactus.work_tag(), "cactus");
        assert_eq!(Cactus.item(), ItemId::CACTUS);
        assert_eq!(Cactus.required_research(), None);
        assert_eq!(Cactus.required_tool(), Tool::None);
        assert_eq!(Cactus.action_limit(), 10);
        assert_eq!(SOIL_TAG, "#minecraft:sand");
    }
}
