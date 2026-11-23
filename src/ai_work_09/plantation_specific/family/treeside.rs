//! `TreeSidePlantModule.java` (180 lignes) : les plantes qui poussent accrochées à une
//! face de tronc, horizontalement — le cacao.
//!
//! ## Ce que la famille dit, et ce que le cacao y ajoute
//!
//! ```text
//! decideWorkAction(world, position)                     (:77-96)
//!   air                     -> PLANT                    (:80-83)
//!   isValidClearingBlock    -> CLEAR                    (:85-88)
//!   isValidHarvestBlock     -> HARVEST                  (:90-93)
//!   sinon                   -> NONE                     (:95)
//! ```
//!
//! Contrairement à [`super::percentage`], les trois tests sont indépendants : le cacao
//! surcharge `isValidClearingBlock` en « ce n'est pas du cacao »
//! (`CocoaPlantModule.java:71-75`) et `isValidHarvestBlock` en « du cacao mûr »
//! (`:77-86`), donc **une cabosse pas mûre tombe dans `NONE`** — ni à dégager (c'est du
//! cacao), ni à récolter (pas mûre). C'est le seul `NONE` atteignable des deux familles
//! « à la position », et il porte [`super::super::refusal::Refusal::NotRipe`].
//!
//! ## Les positions de travail ne sont pas celles du blueprint (`:155-170`)
//!
//! C'est la surcharge la plus surprenante de la famille, et le port la copie :
//!
//! ```text
//! pour chaque position marquée dans le blueprint
//!   pour chacun de ses quatre voisins horizontaux
//!     s'il est de l'air, le garder
//! mélanger, puis garder les vingt premiers (AbstractPlantationModule.java:93-107)
//! ```
//!
//! Autrement dit les positions marquées du blueprint sont les **troncs** (ou les blocs
//! autour), et les positions de travail réelles sont les **cases d'air** où la cabosse
//! se pend. `getPlantingBlockState` (`CocoaPlantModule.java:52-63`) cherche ensuite le
//! tronc dans le voisinage de cette case-là, ce qui est cohérent.

use crate::ai::facts::Pos;
use crate::ai_work_09::facts::PlantAction;

use super::super::refusal::Refusal;
use super::super::world::{horizontal_neighbours, BlockState, Draw, FieldWorld};
use super::super::Answer;
use super::beside;

/// `TreeSidePlantModule.getActionLimit` (`:143-147`).
pub const ACTION_LIMIT: u32 = 5;

/// Les quatre réponses de `decideWorkAction` (`:77-96`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// `PLANT` : la position est de l'air.
    Plant,
    /// `CLEAR` : la position est occupée par autre chose que la culture.
    Clear,
    /// `HARVEST` : la position porte une culture récoltable.
    Harvest,
    /// `NONE` : la position porte la culture, mais pas récoltable.
    Nothing,
}

/// Une famille arborescente, décrite par ce que la culture surcharge.
#[derive(Clone, Copy, Debug)]
pub struct TreeSide {
    /// `isValidHarvestBlock(blockState)` (`:127`).
    pub harvest: fn(BlockState) -> bool,
    /// `isValidClearingBlock(blockState)` (`:116-119`) : par défaut
    /// `!isValidHarvestBlock`, et le cacao la surcharge.
    pub clearing: fn(BlockState) -> bool,
}

impl TreeSide {
    /// `decideFieldWork` (`:50-68`) : les trois actions visent la position de travail
    /// elle-même, qui **est** la plante.
    pub fn decide(&self, world: &FieldWorld, working_position: Pos) -> Answer {
        match self.work_action(world, working_position) {
            Step::Plant => Answer::done(working_position, PlantAction::Plant, working_position),
            Step::Clear => Answer::clear(working_position, working_position),
            Step::Harvest => {
                Answer::done(working_position, PlantAction::Harvest, working_position)
            }
            Step::Nothing => Answer::none(working_position, Refusal::NotRipe { at: working_position }),
        }
    }

    /// `getNextWorkingPosition(world)` (`:129-141`) : la première position qui n'est pas
    /// `NONE`, **sans mélanger**.
    pub fn next_position(&self, world: &FieldWorld, positions: &[Pos]) -> Option<Pos> {
        positions
            .iter()
            .copied()
            .find(|position| self.work_action(world, *position) != Step::Nothing)
    }

    /// `getValidWorkingPositions(world, workingPositions)` (`:155-170`) : les cases d'air
    /// voisines des positions marquées, mélangées, puis tronquées par
    /// `AbstractPlantationModule.getValidWorkingPositions` (`:93-107`).
    pub fn valid_positions(
        &self,
        world: &FieldWorld,
        positions: &[Pos],
        draw: &mut dyn Draw,
        max_positions: u32,
    ) -> Vec<Pos> {
        // :158-168 — `HashSet` : un doublon n'entre qu'une fois.
        let mut found: Vec<Pos> = Vec::new();
        for position in positions {
            for adjacent in horizontal_neighbours(*position) {
                if world.at(adjacent).is_air() && !found.contains(&adjacent) {
                    found.push(adjacent);
                }
            }
        }
        // :169 — `CollectorUtils.toShuffledList()`.
        draw.shuffle(&mut found);
        // :93-107 — `for i in 0..max { if size == i { break } }`
        found.truncate(max_positions as usize);
        found
    }

    /// `getPositionToWalkTo(world, workingPosition)` (`:173-179`).
    pub fn position_to_walk_to(&self, world: &FieldWorld, working_position: Pos) -> Pos {
        beside(world, working_position)
    }

    /// `decideWorkAction(world, plantingPosition)` (`:77-96`).
    fn work_action(&self, world: &FieldWorld, planting_position: Pos) -> Step {
        let state = world.at(planting_position);
        // :80-83
        if state.is_air() {
            return Step::Plant;
        }
        // :85-88
        if (self.clearing)(state) {
            return Step::Clear;
        }
        // :90-93
        if (self.harvest)(state) {
            return Step::Harvest;
        }
        // :95
        Step::Nothing
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_work_09::plantation_specific::{BlockId, Scripted};

    /// La culture d'essai : du cacao mûr (âge 2) est récoltable, rien d'autre.
    fn ripe_cocoa(state: BlockState) -> bool {
        state.id == BlockId::COCOA && state.age >= 2
    }

    /// Le dégagement d'essai : tout ce qui n'est pas du cacao (`CocoaPlantModule.java:74`).
    fn not_cocoa(state: BlockState) -> bool {
        state.id != BlockId::COCOA
    }

    const SIDE: TreeSide = TreeSide {
        harvest: ripe_cocoa,
        clearing: not_cocoa,
    };

    #[test]
    fn an_unripe_crop_is_the_only_none_of_this_family() {
        // `:85-88` faux (c'est du cacao) puis `:90-93` faux (pas mûr) : `NONE`, et le
        // refus le nomme (`CocoaPlantModule.java:77-86`).
        let at = Pos::new(0, 66, 0);
        let world = FieldWorld::new().with(at, BlockState::of(BlockId::COCOA).with_age(1));
        let answer = SIDE.decide(&world, at);
        assert_eq!(answer.action(), PlantAction::None);
        assert_eq!(answer.why, Some(Refusal::NotRipe { at }));
        assert!(answer.work.should_reset_current_field(), "`NONE` rend le champ");
    }

    #[test]
    fn a_ripe_crop_is_harvested_and_does_not_reset_the_field() {
        // `:56-58` : `.harvest(workingPosition).pickNewPosition()`.
        let at = Pos::new(0, 66, 0);
        let world = FieldWorld::new().with(at, BlockState::of(BlockId::COCOA).with_age(2));
        let answer = SIDE.decide(&world, at);
        assert_eq!(answer.action(), PlantAction::Harvest);
        assert!(answer.work.should_reset_working_position());
        assert!(!answer.work.should_reset_current_field());
    }

    #[test]
    fn the_expansion_is_truncated_to_the_module_maximum() {
        // `TreeSidePlantModule.java:155-170` puis `AbstractPlantationModule.java:93-107`.
        let trunk = Pos::new(0, 66, 0);
        let mut world = FieldWorld::new();
        for neighbour in horizontal_neighbours(trunk) {
            world.set(neighbour, BlockState::of(BlockId::AIR));
        }
        let mut draw = Scripted::new(&[]);
        let kept = SIDE.valid_positions(&world, &[trunk], &mut draw, 2);
        assert_eq!(kept.len(), 2, "quatre voisins, deux gardés");
    }

    #[test]
    fn no_air_neighbour_means_no_working_position() {
        // `:158-168` : la liste reste vide, et `BlockPlantationField.java:207-213`
        // avertit que le blueprint n'a aucune position valide.
        let trunk = Pos::new(0, 66, 0);
        let mut world = FieldWorld::new();
        for neighbour in horizontal_neighbours(trunk) {
            world.set(neighbour, BlockState::of(BlockId::JUNGLE_LOG));
        }
        let mut draw = Scripted::new(&[]);
        assert!(SIDE.valid_positions(&world, &[trunk], &mut draw, 20).is_empty());
    }
}
