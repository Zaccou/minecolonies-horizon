//! `SeapicklePlantModule.java` (117 lignes) : la pickle de mer, la culture la plus
//! tordue des treize — elle **plante** dans l'eau avant de bonemealer, et elle récolte
//! n'importe quoi.
//!
//! ## Ce qu'elle surcharge
//!
//! | Surcharge | Ligne | Valeur |
//! | --- | --- | --- |
//! | `getRequiredTool` | `:52-56` | `none` |
//! | **`decideFieldWork`** | `:58-73` | de l'eau au-dessus → `PLANT` dessus |
//! | `isValidHarvestBlock` | `:75-84` | pickle pleine (`PICKLES >= 4`), sinon **tout bloc non vide** |
//! | `isValidBonemealLocation` | `:86-95` | pickle pas pleine, sinon de l'air |
//! | `getMaxWorkingPositions` | `:97-101` | **10** |
//! | `getValidBonemeal` | `:103-109` | `BONE_MEAL` seulement |
//! | `applyBonemeal` | `:111-116` | sur `workPosition.above()` |
//!
//! ## La surcharge de `decideFieldWork`, et ce qu'elle ajoute
//!
//! C'est la **seule** des treize qui surcharge la décision elle-même (`:58-73`) :
//!
//! ```text
//! le bloc au-dessus est de l'eau -> PLANT sur above()            (:64-68)
//! sinon                          -> la famille bonemealée       (:70-72)
//! ```
//!
//! Sans elle, une pickle ne serait jamais semée : `isValidBonemealLocation` demande de
//! l'air (`:94` → `BoneMealedPlantModule.java:113-116`), et un champ de pickles est sous
//! l'eau. C'est ce qui explique la doctrine du commentaire de `:61-63` : les pickles se
//! plantent à la main **puis** se font pousser au bonemeal.
//!
//! ## La récolte qui attrape tout
//!
//! `isValidHarvestBlock` (`:76-84`) rend `PICKLES >= 4` pour une pickle, et
//! **`super.isValidHarvestBlock(blockState)`** sinon — c'est-à-dire le `!isAir()` de
//! `BoneMealedPlantModule.java:101-104`. Donc **toute** obstruction au-dessus d'une
//! position de travail est « récoltable », pas seulement une pickle : c'est voulu, c'est
//! ainsi que le champ se nettoie, et le port le garde tel quel plutôt que de le corriger
//! (voir `PLANTATION_SPECIFIC.md` §2).

use crate::ai::facts::Pos;

use super::super::family::bonemealed::{self, Bonemealed};
use super::super::world::{above, BlockId, BlockState, Draw, FieldWorld, ItemId};
use super::super::{Answer, SpecificModule, Tool};
use crate::ai_work_09::facts::PlantAction;

/// `BuildingExtensionRegistries.PLANTATION_SEA_PICKLES_FIELD_ID` (`:32`).
pub const EXTENSION: &str = "plantation_sea_pickles";
/// `SchematicTagConstants.SEA_PICKLE_FIELD` (`:69`).
pub const FIELD_TAG: &str = "seapickle_field";
/// `SchematicTagConstants.SEA_PICKLE_CROP` (`:70`).
pub const WORK_TAG: &str = "seapickle";

/// `SeapicklePlantModule.MAX_PLANTS` (`:37`) : dix positions seulement.
///
/// La famille en demande 121 (`BoneMealedPlantModule.java:181-184`) et la pickle de mer
/// surcharge à son tour (`:97-101`) : c'est la seule des quatre cultures bonemealées à
/// quitter le chiffre de la famille.
pub const MAX_PLANTS: u32 = 10;

/// `SeaPickleBlock.MAX_PICKLES`, la borne de `PICKLES` que `:81` et `:92` comparent.
///
/// **Valeur vanilla, hors sources** : `4` en 1.20.1 (la propriété va de 1 à 4).
/// `MANQUANT.md` §3.
pub const MAX_PICKLES: u8 = 4;

const BONEMEALED: Bonemealed = Bonemealed {
    harvest: is_harvestable,
    bonemeal: accepts_bonemeal,
    chance: bonemealed::DEFAULT_CHANCE,
};

/// `SeapicklePlantModule.isValidHarvestBlock` (`:75-84`).
fn is_harvestable(state: BlockState) -> bool {
    if state.id == BlockId::SEA_PICKLE {
        return state.pickles >= MAX_PICKLES;
    }
    // `:83` — `super.isValidHarvestBlock(blockState)` = `!isAir()`
    // (`BoneMealedPlantModule.java:101-104`).
    !state.is_air()
}

/// `SeapicklePlantModule.isValidBonemealLocation` (`:86-95`).
fn accepts_bonemeal(state: BlockState) -> bool {
    if state.id == BlockId::SEA_PICKLE {
        return state.pickles < MAX_PICKLES;
    }
    // `:94` — `super.isValidBonemealLocation` = `isAir()`
    // (`BoneMealedPlantModule.java:113-116`).
    state.is_air()
}

/// La culture de pickle de mer.
pub struct SeaPickle;

impl SpecificModule for SeaPickle {
    fn extension(&self) -> &'static str {
        EXTENSION
    }

    fn field_tag(&self) -> &'static str {
        FIELD_TAG
    }

    fn work_tag(&self) -> &'static str {
        WORK_TAG
    }

    /// `getItem()` : `Items.SEA_PICKLE` (`ModBuildingExtensionsInitializer.java:51`).
    fn item(&self) -> ItemId {
        ItemId::SEA_PICKLE
    }

    fn planted_block(&self) -> BlockId {
        BlockId::SEA_PICKLE
    }

    /// **Aucune recherche** : `SeapicklePlantModule` ne surcharge pas
    /// `getRequiredResearchEffect`, donc `null` (`AbstractPlantationModule.java:87-91`).
    /// `SeapicklePlantModule.getRequiredTool` (`:52-56`).
    fn required_tool(&self) -> Tool {
        Tool::None
    }

    /// `SeapicklePlantModule.getValidBonemeal` (`:103-109`).
    fn valid_bonemeal(&self) -> &'static [ItemId] {
        &[ItemId::BONE_MEAL]
    }

    /// `SeapicklePlantModule.getMaxWorkingPositions` (`:97-101`).
    fn max_working_positions(&self) -> u32 {
        MAX_PLANTS
    }

    fn action_limit(&self) -> u32 {
        bonemealed::ACTION_LIMIT
    }

    /// `SeapicklePlantModule.decideFieldWork` (`:58-73`) : l'eau d'abord, la famille
    /// ensuite.
    fn decide_field_work(&self, world: &FieldWorld, working_position: Pos) -> Answer {
        let above_position = above(working_position, 1);
        if world.at(above_position).id == BlockId::WATER {
            // `:64-68` — `.plant(workPosition.above()).pickNewPosition()`
            return Answer::done(working_position, PlantAction::Plant, above_position);
        }
        // `:70-72` — `super.decideFieldWork(world, workPosition)`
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
    use crate::ai_work_09::plantation_specific::{Refusal, Scripted};

    fn seabed(at: Pos) -> FieldWorld {
        FieldWorld::new().with(at, BlockState::of(BlockId::SAND))
    }

    #[test]
    fn water_above_is_planted_before_anything_else() {
        // `:64-68` : la seule surcharge de `decideFieldWork` des treize modules.
        let at = Pos::new(1, 50, 1);
        let world = seabed(at).with(above(at, 1), BlockState::of(BlockId::WATER));
        let answer = SeaPickle.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::Plant);
        assert_eq!(answer.work.action_position, Some(above(at, 1)));
    }

    #[test]
    fn a_full_pickle_is_harvested() {
        // `:78-82` : `PICKLES >= MAX_PICKLES`.
        let at = Pos::new(1, 50, 1);
        let world = seabed(at).with(
            above(at, 1),
            BlockState::water(BlockId::SEA_PICKLE).with_pickles(MAX_PICKLES),
        );
        let answer = SeaPickle.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::Harvest);
        assert_eq!(answer.work.action_position, Some(above(at, 1)));
    }

    #[test]
    fn a_growing_pickle_is_bone_mealed() {
        // `:89-93` : `PICKLES < MAX_PICKLES`.
        let at = Pos::new(1, 50, 1);
        let world = seabed(at)
            .with(
                above(at, 1),
                BlockState::water(BlockId::SEA_PICKLE).with_pickles(1),
            );
        let answer = SeaPickle.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::Bonemeal);
        assert_eq!(answer.work.action_position, Some(at), "le sol, comme `:66`");
    }

    #[test]
    fn anything_else_above_a_position_is_harvested() {
        // `:83` : n'importe quel bloc non vide est « récoltable ». C'est le filet de
        // nettoyage du champ, et le port le garde.
        let at = Pos::new(1, 50, 1);
        for intruder in [BlockId::KELP, BlockId::of("minecraft:dirt"), BlockId::SEAGRASS] {
            let world = seabed(at).with(above(at, 1), BlockState::of(intruder));
            let answer = SeaPickle.decide_field_work(&world, at);
            assert_eq!(answer.action(), PlantAction::Harvest, "{intruder}");
        }
    }

    #[test]
    fn empty_waterless_cell_is_bone_mealed_as_air() {
        // La famille demande de l'air (`:94`), et la pickle n'a pas de bonemeal à
        // appliquer sans eau : c'est Java qui le tente quand même.
        let at = Pos::new(1, 50, 1);
        let answer = SeaPickle.decide_field_work(&seabed(at), at);
        assert_eq!(answer.action(), PlantAction::Bonemeal);
        assert_eq!(answer.work.action_position, Some(at));
    }

    #[test]
    fn a_stone_above_is_neither_a_pickle_nor_air_and_waits() {
        // Il faut un bloc qui ne soit ni récoltable… impossible ici : tout non-air est
        // récoltable. Le `NONE` de cette culture est donc inatteignable, et le port le
        // vérifie au lieu de le supposer.
        let at = Pos::new(1, 50, 1);
        let world = seabed(at).with(
            above(at, 1),
            BlockState::of(BlockId::of("minecraft:stone")),
        );
        assert_eq!(
            SeaPickle.decide_field_work(&world, at).action(),
            PlantAction::Harvest
        );
        assert_eq!(
            Refusal::NothingToBonemeal { at: above(at, 1) }.key(),
            "plantation_specific.refusal.nothing_to_bonemeal",
            "le refus existe, il n'est simplement jamais atteint ici"
        );
    }

    #[test]
    fn ten_positions_at_most() {
        // `:97-101` et `AbstractPlantationModule.java:93-107`.
        assert_eq!(SeaPickle.max_working_positions(), 10);
        let positions: Vec<Pos> = (0..15).map(|x| Pos::new(x, 50, 0)).collect();
        let mut draw = Scripted::new(&[]);
        let kept = SeaPickle.valid_working_positions(&FieldWorld::new(), &positions, &mut draw);
        assert_eq!(kept.len(), 10);
        assert_eq!(kept[0], positions[0], "le défaut ne mélange pas (`:98-106`)");
    }

    #[test]
    fn the_module_declares_its_identity() {
        assert_eq!(SeaPickle.field_tag(), "seapickle_field");
        assert_eq!(SeaPickle.work_tag(), "seapickle");
        assert_eq!(SeaPickle.item(), ItemId::SEA_PICKLE);
        assert_eq!(SeaPickle.required_research(), None, "aucune surcharge");
        assert_eq!(SeaPickle.required_tool(), Tool::None);
        assert_eq!(SeaPickle.valid_bonemeal(), &[ItemId::BONE_MEAL]);
        assert_eq!(SeaPickle.action_limit(), 1);
        assert_eq!(MAX_PICKLES, 4);
    }
}
