//! `CocoaPlantModule.java` (87 lignes) : le cacao, la seule culture qui se pose **sur
//! une face de tronc** et la seule qui oriente son état.
//!
//! ## Ce qu'elle surcharge
//!
//! | Surcharge | Ligne | Valeur |
//! | --- | --- | --- |
//! | `getRequiredResearchEffect` | `:46-50` | `effects/plantationjungle` |
//! | `getPlantingBlockState` | `:52-63` | `FACING` vers le premier `JUNGLE_LOG` voisin |
//! | `getRequiredTool` | `:65-69` | `axe` |
//! | `isValidClearingBlock` | `:71-75` | **tout ce qui n'est pas du cacao** |
//! | `isValidHarvestBlock` | `:77-86` | du cacao **mûr** (`!isRandomlyTicking`) |
//!
//! ## L'orientation, et ce qu'elle ne vérifie pas
//!
//! `getPlantingBlockState` (`:52-63`) parcourt `north, south, west, east` **dans cet
//! ordre**, garde le premier dont le bloc est `Blocks.JUNGLE_LOG`, en tire une direction
//! par `BlockPosUtil.directionFromDelta` (`:57-59`) et la pose dans
//! `HorizontalDirectionalBlock.FACING` (`:60`). Si aucun tronc n'est là, `orElse` rend
//! l'état **inchangé** (`:62`) — sans face, donc invalide — et Java le pose quand même :
//! `handlePlantingAction` ne teste pas la survie (`:317-324`).
//!
//! Le port garde `planting_state` identique à Java (le `orElse` compris) et nomme la
//! pose impossible dans [`SpecificModule::precondition`] : c'est ce que le brief appelle
//! « le cacao exige un tronc de jungle dans la bonne direction », et c'est la moitié que
//! le module Java ne fait pas.
//!
//! ## La maturité
//!
//! `CocoaBlock.isRandomlyTicking(state)` est vrai sous l'âge maximal ; le module en prend
//! la négation (`:83`), donc **mûr = âge 2**. Une cabosse d'âge 0 ou 1 n'est ni récoltable
//! (`:78-86`) ni dégageable (`:74` : c'est du cacao), ce qui donne le seul `NONE`
//! atteignable de la famille [`super::super::family::treeside`], refusé en
//! [`super::super::Refusal::NotRipe`].

use crate::ai::facts::Pos;

use super::super::family::treeside::{self, TreeSide};
use super::super::refusal::Refusal;
use super::super::world::{
    direction_from_delta, horizontal_neighbours, BlockId, BlockState, Draw, FieldWorld, ItemId,
};
use super::super::{Answer, SpecificModule, Tool};

/// `BuildingExtensionRegistries.PLANTATION_COCOA_BEANS_FIELD_ID` (`:28`).
pub const EXTENSION: &str = "plantation_cocoa_beans";
/// `SchematicTagConstants.COCOA_FIELD` (`:61`).
pub const FIELD_TAG: &str = "cocoa_field";
/// `SchematicTagConstants.COCOA_CROP` (`:62`).
pub const WORK_TAG: &str = "cocoa";

/// L'âge d'une cabosse mûre : `CocoaBlock.AGE` va de 0 à 2, et
/// `isRandomlyTicking(state)` est `age < 2`.
///
/// **Valeur vanilla, hors sources** : le Java n'écrit que la négation de
/// `isRandomlyTicking` (`:83`) ; `MANQUANT.md` §3 dit où est la borne.
pub const RIPE_AGE: u8 = 2;

const TREE_SIDE: TreeSide = TreeSide {
    harvest: is_ripe_cocoa,
    clearing: is_not_cocoa,
};

/// `CocoaPlantModule.isValidHarvestBlock` (`:77-86`) : du cacao, et pas en train de
/// pousser.
fn is_ripe_cocoa(state: BlockState) -> bool {
    state.id == BlockId::COCOA && state.age >= RIPE_AGE
}

/// `CocoaPlantModule.isValidClearingBlock` (`:71-75`) : tout sauf du cacao.
fn is_not_cocoa(state: BlockState) -> bool {
    state.id != BlockId::COCOA
}

/// La culture de cacao.
pub struct Cocoa;

impl SpecificModule for Cocoa {
    fn extension(&self) -> &'static str {
        EXTENSION
    }

    fn field_tag(&self) -> &'static str {
        FIELD_TAG
    }

    fn work_tag(&self) -> &'static str {
        WORK_TAG
    }

    /// `getItem()` : `Items.COCOA_BEANS` (`ModBuildingExtensionsInitializer.java:37`).
    fn item(&self) -> ItemId {
        ItemId::COCOA_BEANS
    }

    /// Le bloc posé est `minecraft:cocoa` alors que l'item est la fève : c'est le cas
    /// qui interdit de confondre les deux clés.
    fn planted_block(&self) -> BlockId {
        BlockId::COCOA
    }

    /// `CocoaPlantModule.getRequiredResearchEffect` (`:46-50`).
    fn required_research(&self) -> Option<&'static str> {
        Some("minecolonies:effects/plantationjungle")
    }

    /// `CocoaPlantModule.getRequiredTool` (`:65-69`).
    fn required_tool(&self) -> Tool {
        Tool::Axe
    }

    fn action_limit(&self) -> u32 {
        treeside::ACTION_LIMIT
    }

    fn decide_field_work(&self, world: &FieldWorld, working_position: Pos) -> Answer {
        TREE_SIDE.decide(world, working_position)
    }

    /// `TreeSidePlantModule.getNextWorkingPosition` (`:129-141`) : pas de tirage.
    fn next_working_position(
        &self,
        world: &FieldWorld,
        positions: &[Pos],
        _draw: &mut dyn Draw,
    ) -> Option<Pos> {
        TREE_SIDE.next_position(world, positions)
    }

    /// `TreeSidePlantModule.getValidWorkingPositions` (`:155-170`) : les cases d'air
    /// voisines des positions marquées, mélangées, tronquées à vingt.
    fn valid_working_positions(
        &self,
        world: &FieldWorld,
        positions: &[Pos],
        draw: &mut dyn Draw,
    ) -> Vec<Pos> {
        TREE_SIDE.valid_positions(world, positions, draw, self.max_working_positions())
    }

    fn position_to_walk_to(&self, world: &FieldWorld, working_position: Pos) -> Pos {
        TREE_SIDE.position_to_walk_to(world, working_position)
    }

    /// `CocoaPlantModule.getPlantingBlockState` (`:52-63`), à l'identique : le premier
    /// tronc parmi `north, south, west, east`, sa direction dans `FACING`, et l'état
    /// inchangé quand il n'y en a pas (`:62`).
    fn planting_state(
        &self,
        world: &FieldWorld,
        working_position: Pos,
        state: BlockState,
    ) -> BlockState {
        for neighbour in horizontal_neighbours(working_position) {
            if world.at(neighbour).id != BlockId::JUNGLE_LOG {
                continue;
            }
            // `:57-59` — `directionFromDelta(neighbour - workingPosition)`.
            let facing = direction_from_delta(
                neighbour.x - working_position.x,
                neighbour.y - working_position.y,
                neighbour.z - working_position.z,
            );
            // `:60` — `blockState.setValue(HorizontalDirectionalBlock.FACING, direction)`
            return state.with_facing(facing);
        }
        // `:62` — `orElse(blockState)`.
        state
    }

    /// La règle que vanilla ajoute à la pose : `CocoaBlock.canSurvive` exige un tronc de
    /// jungle dans l'axe de `FACING`. Le port refuse la pose que Java tenterait sans
    /// orientation ; voir `PLANTATION_SPECIFIC.md` §4.
    fn precondition(
        &self,
        world: &FieldWorld,
        working_position: Pos,
        _action_position: Pos,
    ) -> Result<(), Refusal> {
        if horizontal_neighbours(working_position)
            .iter()
            .any(|neighbour| world.at(*neighbour).id == BlockId::JUNGLE_LOG)
        {
            return Ok(());
        }
        Err(Refusal::NoJungleLog {
            at: working_position,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_work_09::facts::PlantAction;
    use crate::ai_work_09::plantation_specific::{Direction, Scripted};

    /// Une case d'air avec, au nord, le tronc de jungle qui la porte.
    fn on_a_trunk(at: Pos) -> FieldWorld {
        FieldWorld::new().with(
            Pos::new(at.x, at.y, at.z - 1),
            BlockState::of(BlockId::JUNGLE_LOG),
        )
    }

    #[test]
    fn a_cocoa_hangs_towards_the_jungle_log() {
        // `:55-60` : `north` est le premier candidat, donc `FACING` regarde le nord.
        let at = Pos::new(4, 66, 4);
        let world = on_a_trunk(at);
        let state = Cocoa.planting_state(&world, at, BlockState::of(BlockId::COCOA));
        assert_eq!(state.facing, Direction::North);
        assert_eq!(state.id, BlockId::COCOA);
    }

    #[test]
    fn the_first_log_in_java_order_wins() {
        // `:55` : `north, south, west, east`. Sud et ouest ont un tronc, le nord non :
        // c'est le sud qui gagne.
        let at = Pos::new(4, 66, 4);
        let world = FieldWorld::new()
            .with(
                Pos::new(4, 66, 5),
                BlockState::of(BlockId::JUNGLE_LOG),
            )
            .with(
                Pos::new(3, 66, 4),
                BlockState::of(BlockId::JUNGLE_LOG),
            );
        let state = Cocoa.planting_state(&world, at, BlockState::of(BlockId::COCOA));
        assert_eq!(state.facing, Direction::South);
    }

    #[test]
    fn without_a_trunk_the_state_is_returned_unchanged() {
        // `:62` — `orElse(blockState)`. Le port ne cache pas ce que Java fait.
        let at = Pos::new(4, 66, 4);
        let world = FieldWorld::new();
        let state = Cocoa.planting_state(&world, at, BlockState::of(BlockId::COCOA));
        assert_eq!(state, BlockState::of(BlockId::COCOA));
    }

    #[test]
    fn a_cocoa_without_a_trunk_is_refused_at_placement() {
        let at = Pos::new(4, 66, 4);
        assert_eq!(
            Cocoa.precondition(&FieldWorld::new(), at, at),
            Err(Refusal::NoJungleLog { at })
        );
        assert_eq!(Cocoa.precondition(&on_a_trunk(at), at, at), Ok(()));
    }

    #[test]
    fn a_ripe_cocoa_is_harvested_where_it_hangs() {
        // `:77-86` et `TreeSidePlantModule.java:56-58` : l'action vise la position.
        let at = Pos::new(4, 66, 4);
        let world = on_a_trunk(at).with(
            at,
            BlockState::of(BlockId::COCOA).with_age(RIPE_AGE),
        );
        let answer = Cocoa.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::Harvest);
        assert_eq!(answer.work.action_position, Some(at));
        assert_eq!(answer.why, None);
    }

    #[test]
    fn an_unripe_cocoa_waits_and_says_why() {
        // `:83` : `isRandomlyTicking` est vrai sous l'âge 2, donc pas récoltable ; et
        // `:74` empêche de la dégager.
        let at = Pos::new(4, 66, 4);
        for age in [0u8, 1] {
            let world = on_a_trunk(at).with(at, BlockState::of(BlockId::COCOA).with_age(age));
            let answer = Cocoa.decide_field_work(&world, at);
            assert_eq!(answer.action(), PlantAction::None, "âge {age}");
            assert_eq!(answer.why, Some(Refusal::NotRipe { at }));
        }
    }

    #[test]
    fn an_empty_cell_next_to_the_trunk_is_planted() {
        let at = Pos::new(4, 66, 4);
        let answer = Cocoa.decide_field_work(&on_a_trunk(at), at);
        assert_eq!(answer.action(), PlantAction::Plant);
        assert_eq!(answer.work.action_position, Some(at));
    }

    #[test]
    fn anything_but_cocoa_in_the_cell_is_cleared() {
        // `:71-75`.
        let at = Pos::new(4, 66, 4);
        let world = on_a_trunk(at).with(at, BlockState::of(BlockId::VINE));
        let answer = Cocoa.decide_field_work(&world, at);
        assert_eq!(answer.action(), PlantAction::Clear);
        assert_eq!(answer.work.action_position, Some(at));
    }

    #[test]
    fn the_working_positions_are_the_air_around_the_tagged_ones() {
        // `TreeSidePlantModule.java:155-170` : les positions marquées sont les troncs,
        // les positions de travail sont les cases d'air voisines.
        let trunk = Pos::new(0, 66, 0);
        let mut world = FieldWorld::new();
        for neighbour in horizontal_neighbours(trunk) {
            world.set(neighbour, BlockState::of(BlockId::AIR));
        }
        world.set(Pos::new(0, 66, -1), BlockState::of(BlockId::JUNGLE_LOG));
        let mut draw = Scripted::new(&[]);
        let positions = Cocoa.valid_working_positions(&world, &[trunk], &mut draw);
        assert_eq!(positions.len(), 3, "nord est le tronc, pas une case");
        assert!(!positions.contains(&Pos::new(0, 66, -1)));
        assert!(positions.contains(&Pos::new(0, 66, 1)));
    }

    #[test]
    fn a_double_work_position_enters_once() {
        // `:158` — `Set<BlockPos> treePositions`.
        let first = Pos::new(0, 66, 0);
        let second = Pos::new(2, 66, 0);
        let mut world = FieldWorld::new();
        for position in [first, second] {
            for neighbour in horizontal_neighbours(position) {
                world.set(neighbour, BlockState::of(BlockId::AIR));
            }
        }
        let mut draw = Scripted::new(&[]);
        let positions = Cocoa.valid_working_positions(&world, &[first, second], &mut draw);
        assert_eq!(positions.len(), 7, "4 + 4 voisins, dont 1 partagé");
    }

    #[test]
    fn the_module_declares_its_identity() {
        assert_eq!(Cocoa.field_tag(), "cocoa_field");
        assert_eq!(Cocoa.work_tag(), "cocoa");
        assert_eq!(Cocoa.item(), ItemId::COCOA_BEANS);
        assert_eq!(Cocoa.planted_block(), BlockId::COCOA);
        assert_eq!(
            Cocoa.required_research(),
            Some("minecolonies:effects/plantationjungle")
        );
        assert_eq!(Cocoa.required_tool(), Tool::Axe);
        assert_eq!(Cocoa.action_limit(), 5);
        assert_eq!(Cocoa.max_working_positions(), 20);
        assert_eq!(RIPE_AGE, 2);
    }
}
