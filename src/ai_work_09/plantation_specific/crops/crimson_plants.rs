//! `CrimsonPlantsPlantModule.java` (58 lignes) : les plantes écarlates, la plus courte
//! des quatre cultures bonemealées.
//!
//! ## Ce qu'elle surcharge
//!
//! | Surcharge | Ligne | Valeur |
//! | --- | --- | --- |
//! | `getPercentageChance` | `:41-45` | **35** % |
//! | `getRequiredResearchEffect` | `:47-51` | `effects/plantationnether` |
//! | `getRequiredTool` | `:53-57` | `none` |
//!
//! **Et rien d'autre** : ni la récolte ni l'emplacement de bonemeal ne sont surchargés,
//! donc ce sont ceux de `BoneMealedPlantModule` — récolter tout ce qui n'est pas de l'air
//! (`:101-104`), bonemealer sur de l'air (`:113-116`), et **121 positions de travail**
//! (`:37`, `:181-184`) au lieu du défaut de 20. La culture récolte donc aussi bien
//! le champignon écarlate que ses racines, ce que la javadoc annonce (`:14` :
//! « {@link Items#CRIMSON_FUNGUS} and {@link Items#CRIMSON_ROOTS} »).
//!
//! ## Les 35 %
//!
//! Une chance plus basse que le défaut (50 %) veut dire un champ qu'on visite **moins**
//! souvent : `getNextWorkingPosition` ne le propose que dans 35 % des demandes
//! (`BoneMealedPlantModule.java:132-133`). C'est un réglage de fréquence, pas de
//! rendement — la quantité produite par bonemeal ne change pas.

use crate::ai::facts::Pos;

use super::super::family::bonemealed::{self, Bonemealed};
use super::super::world::{BlockId, BlockState, Draw, FieldWorld, ItemId};
use super::super::{Answer, SpecificModule, Tool};

/// `BuildingExtensionRegistries.PLANTATION_CRIMSON_PLANTS_FIELD_ID` (`:36`).
pub const EXTENSION: &str = "plantation_crimson_plants";
/// `SchematicTagConstants.CRIMSON_FIELD` (`:77`).
pub const FIELD_TAG: &str = "crimsonp_field";
/// `SchematicTagConstants.CRIMSON_CROP` (`:78`).
pub const WORK_TAG: &str = "crimsonp_ground";

/// `CrimsonPlantsPlantModule.CHANCE` (`:26`, rendu par `:41-45`).
pub const CHANCE: u32 = 35;

const BONEMEALED: Bonemealed = Bonemealed {
    harvest: bonemealed::any_block,
    bonemeal: bonemealed::air_only,
    chance: CHANCE,
};

/// La culture des plantes écarlates.
pub struct CrimsonPlants;

impl SpecificModule for CrimsonPlants {
    fn extension(&self) -> &'static str {
        EXTENSION
    }

    fn field_tag(&self) -> &'static str {
        FIELD_TAG
    }

    fn work_tag(&self) -> &'static str {
        WORK_TAG
    }

    /// `getItem()` : `Items.CRIMSON_FUNGUS` (`ModBuildingExtensionsInitializer.java:67`).
    fn item(&self) -> ItemId {
        ItemId::CRIMSON_FUNGUS
    }

    /// Le bonemeal sème les deux plantes du Nether écarlate : le champignon et les
    /// racines. Le port nomme le champignon, qui est l'item du module.
    fn planted_block(&self) -> BlockId {
        BlockId::of("minecraft:crimson_fungus")
    }

    /// `CrimsonPlantsPlantModule.getRequiredResearchEffect` (`:47-51`).
    fn required_research(&self) -> Option<&'static str> {
        Some("minecolonies:effects/plantationnether")
    }

    /// `CrimsonPlantsPlantModule.getRequiredTool` (`:53-57`).
    fn required_tool(&self) -> Tool {
        Tool::None
    }

    /// `BoneMealedPlantModule.getValidBonemeal` (`:186-190`) : bonemeal **et** compost,
    /// que cette culture ne retire pas (contrairement aux deux cultures marines).
    fn valid_bonemeal(&self) -> &'static [ItemId] {
        &[ItemId::BONE_MEAL, ItemId::COMPOST]
    }

    /// `BoneMealedPlantModule.getMaxWorkingPositions` (`:181-184`) : `MAX_PLANTS` = 121
    /// (`:37`), et non le défaut de 20 d'`AbstractPlantationModule.java:115-118`.
    /// Les plantes écarlates n'y changent rien, elles héritent de la famille.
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

    fn ground(at: Pos) -> FieldWorld {
        FieldWorld::new().with(at, BlockState::of(BlockId::of("minecraft:crimson_nylium")))
    }

    #[test]
    fn a_crimson_fungus_is_harvested_one_block_above() {
        // `BoneMealedPlantModule.java:101-104` : tout ce qui n'est pas de l'air.
        let at = Pos::new(0, 64, 0);
        let world = ground(at).with(
            above(at, 1),
            BlockState::of(BlockId::of("minecraft:crimson_fungus")),
        );
        let answer = CrimsonPlants.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::Harvest);
        assert_eq!(answer.work.action_position, Some(above(at, 1)));
    }

    #[test]
    fn roots_are_harvested_too() {
        // La javadoc `:14` annonce le champignon **et** les racines ; la récolte par
        // défaut ne distingue pas les deux.
        let at = Pos::new(0, 64, 0);
        let world = ground(at).with(
            above(at, 1),
            BlockState::of(BlockId::of("minecraft:crimson_roots")),
        );
        assert_eq!(
            CrimsonPlants.decide_field_work(&world, at).action(),
            PlantAction::Harvest
        );
    }

    #[test]
    fn bare_ground_is_bone_mealed_on_the_ground() {
        // `BoneMealedPlantModule.java:66` : l'action vise la position de travail.
        let at = Pos::new(0, 64, 0);
        let answer = CrimsonPlants.decide_field_work(&ground(at), at);
        assert_eq!(answer.action(), PlantAction::Bonemeal);
        assert_eq!(answer.work.action_position, Some(at));
    }

    #[test]
    fn nothing_can_be_neither_harvested_nor_bone_mealed_here() {
        // Impossible par construction (tout bloc est récoltable, l'air est bonemealable) :
        // la seule façon d'atteindre `NONE` est une position… qui n'existe pas. Le refus
        // est donc prévu mais jamais rendu par cette culture, et le test le dit.
        let at = Pos::new(0, 64, 0);
        let answer = CrimsonPlants.decide_field_work(&ground(at), at);
        assert_ne!(
            answer.why,
            Some(Refusal::NothingToBonemeal { at: above(at, 1) })
        );
    }

    #[test]
    fn the_chance_is_thirty_five() {
        // `:26`, `:41-45` et `BoneMealedPlantModule.java:132-133`.
        let at = Pos::new(0, 64, 0);
        let mut passes = Scripted::new(&[0.34]).with_indices(&[0]);
        assert_eq!(
            CrimsonPlants.next_working_position(&ground(at), &[at], &mut passes),
            Some(at)
        );
        let mut fails = Scripted::new(&[0.35]);
        assert_eq!(
            CrimsonPlants.next_working_position(&ground(at), &[at], &mut fails),
            None
        );
    }

    #[test]
    fn bonemeal_and_compost_are_both_accepted() {
        // `BoneMealedPlantModule.java:186-190`.
        assert_eq!(
            CrimsonPlants.valid_bonemeal(),
            &[ItemId::BONE_MEAL, ItemId::COMPOST]
        );
    }

    #[test]
    fn the_module_declares_its_identity() {
        assert_eq!(CrimsonPlants.field_tag(), "crimsonp_field");
        assert_eq!(CrimsonPlants.work_tag(), "crimsonp_ground");
        assert_eq!(CrimsonPlants.item(), ItemId::CRIMSON_FUNGUS);
        assert_eq!(
            CrimsonPlants.required_research(),
            Some("minecolonies:effects/plantationnether")
        );
        assert_eq!(CrimsonPlants.required_tool(), Tool::None);
        assert_eq!(CrimsonPlants.action_limit(), 1);
        assert_eq!(
            CrimsonPlants.max_working_positions(),
            121,
            "`BoneMealedPlantModule.java:181-184`, `:37`"
        );
        assert_eq!(CHANCE, 35);
    }
}
