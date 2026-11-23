//! `DownwardsGrowingPlantModule.java` (230 lignes) : les plantes qui descendent tout
//! droit, sans ramification, et qui cassent tout ce qu'elles ont en dessous quand on
//! coupe en haut.
//!
//! Baie lumineuse et vigne pleureuse en héritent ; aucune n'écrit la mécanique.
//!
//! ## La règle, dans l'ordre où Java la teste
//!
//! ```text
//! decideWorkAction(world, position, roll)                        (:85-104)
//!   bloc sous la position
//!   air            -> PLANT     (on pose en dessous)               (:88-91)
//!   pas la culture -> CLEAR     (on dégage)                        (:93-96)
//!   sinon, assez long ? -> HARVEST (on coupe à below(2))            (:98-101)
//!   sinon          -> NONE      (elle pousse encore)               (:103)
//! ```
//!
//! C'est la famille montante retournée, **à une exception près** : Java écrit les deux
//! classes séparément et ne partage rien (les deux `canHarvest` occupent les mêmes lignes,
//! `:137-163`), donc le port les
//! écrit aussi séparément. Les partager aurait été une factorisation que le Java n'a pas,
//! et un changement futur de l'une des deux (il y en a eu : la baie lumineuse est
//! arrivée plus tard) se serait perdu dans la mauvaise classe.

use crate::ai::facts::Pos;
use crate::ai_work_09::facts::PlantAction;

use super::super::refusal::Refusal;
use super::super::world::{below, BlockState, Draw, FieldWorld};
use super::super::Answer;
use super::beside;

/// `DownwardsGrowingPlantModule.DEFAULT_MINIMUM_PLANT_LENGTH` (`:32`).
pub const DEFAULT_MINIMUM_LENGTH: u32 = 3;

/// `DownwardsGrowingPlantModule.getActionLimit` (`:211-214`).
pub const ACTION_LIMIT: u32 = 10;

/// Les quatre réponses de `decideWorkAction` (`:85-104`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// `PLANT` : le bloc en dessous est de l'air.
    Plant,
    /// `CLEAR` : le bloc en dessous n'est pas la culture.
    Clear,
    /// `HARVEST` : la culture est là et assez longue.
    Harvest,
    /// `NONE` : elle est là, pas encore assez longue.
    Nothing,
}

/// Une famille descendante, décrite par ce que la culture surcharge.
#[derive(Clone, Copy, Debug)]
pub struct Downwards {
    /// `isValidHarvestBlock(blockState)` (`:171`).
    pub harvest: fn(BlockState) -> bool,
    /// `getMinimumPlantLength()` (`:179-182`).
    pub minimum_length: u32,
    /// `getMaximumPlantLength()` (`:190-193`).
    pub maximum_length: Option<u32>,
}

impl Downwards {
    /// `decideFieldWork` (`:58-74`).
    pub fn decide(&self, world: &FieldWorld, working_position: Pos) -> Answer {
        let plant_cell = below(working_position, 1);
        match self.work_action(world, working_position, None) {
            // :66-68 — `.plant(workingPosition.below()).pickNewPosition()`
            Step::Plant => Answer::done(working_position, PlantAction::Plant, plant_cell),
            // :63-65 — `.harvest(workingPosition.below(2)).pickNewPosition()`
            Step::Harvest => Answer::done(
                working_position,
                PlantAction::Harvest,
                below(working_position, 2),
            ),
            // :69-71 — `.clear(workingPosition.below()).pickNewPosition()`
            Step::Clear => Answer::clear(working_position, plant_cell),
            // :72
            Step::Nothing => Answer::none(
                working_position,
                Refusal::MinimumLengthNotReached {
                    minimum: self.minimum_length,
                },
            ),
        }
    }

    /// `getNextWorkingPosition(world)` (`:197-208`).
    pub fn next_position(
        &self,
        world: &FieldWorld,
        positions: &[Pos],
        draw: &mut dyn Draw,
    ) -> Option<Pos> {
        for position in positions {
            if self.work_action(world, *position, Some(draw)) != Step::Nothing {
                return Some(*position);
            }
        }
        None
    }

    /// `getPositionToWalkTo(world, workingPosition)` (`:223-229`).
    pub fn position_to_walk_to(&self, world: &FieldWorld, working_position: Pos) -> Pos {
        beside(world, working_position)
    }

    /// `decideWorkAction(world, plantingPosition, enablePercentChance)` (`:85-104`).
    fn work_action(
        &self,
        world: &FieldWorld,
        working_position: Pos,
        roll: Option<&mut dyn Draw>,
    ) -> Step {
        let state = world.at(below(working_position, 1));
        // :88-91
        if state.is_air() {
            return Step::Plant;
        }
        // :93-96 — `isValidClearingBlock` = `!isValidHarvestBlock` (`:124-127`)
        if !(self.harvest)(state) {
            return Step::Clear;
        }
        // :98-101
        match roll {
            Some(draw) => {
                if self.can_harvest_with_roll(world, working_position, draw) {
                    Step::Harvest
                } else {
                    Step::Nothing
                }
            }
            None => {
                if self.can_harvest_at_minimum(world, working_position) {
                    Step::Harvest
                } else {
                    Step::Nothing
                }
            }
        }
    }

    /// La branche simple de `canHarvest` (`:158-162`).
    fn can_harvest_at_minimum(&self, world: &FieldWorld, working_position: Pos) -> bool {
        let at = below(working_position, self.minimum_length as i32);
        (self.harvest)(world.at(at))
    }

    /// La branche au tirage de `canHarvest` (`:142-157`).
    fn can_harvest_with_roll(
        &self,
        world: &FieldWorld,
        working_position: Pos,
        draw: &mut dyn Draw,
    ) -> bool {
        let Some(maximum) = self.maximum_length else {
            return self.can_harvest_at_minimum(world, working_position);
        };
        // :144-153
        let mut current: u32 = 0;
        let mut length = self.minimum_length;
        while length <= maximum {
            if !(self.harvest)(world.at(below(working_position, length as i32))) {
                break;
            }
            current = length;
            length += 1;
        }
        // :155-156
        let chance = current as f32 / maximum as f32;
        draw.next_float() < chance
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_work_09::plantation_specific::{BlockId, Scripted};

    /// `Blocks.WEEPING_VINES`, la seule culture que cette famille d'essai reconnaît.
    fn vine_block(state: BlockState) -> bool {
        state.id == BlockId::WEEPING_VINES
    }

    /// Une famille descendante d'essai : minimum 2, maximum 4.
    const FOUR: Downwards = Downwards {
        harvest: vine_block,
        minimum_length: 2,
        maximum_length: Some(4),
    };

    #[test]
    fn the_length_is_measured_downwards() {
        // `:144-153` : de 2 au maximum, en descendant. Deux blocs sur un maximum de 4
        // donnent 2/4 = 0,5 ; trois donnent 3/4.
        let at = Pos::new(0, 80, 0);
        let mut two = FieldWorld::new();
        for step in 2..=3 {
            two.set(below(at, step), BlockState::of(BlockId::WEEPING_VINES));
        }
        let mut passes = Scripted::new(&[0.74]);
        assert!(FOUR.can_harvest_with_roll(&two, at, &mut passes));
        let mut fails = Scripted::new(&[0.76]);
        assert!(!FOUR.can_harvest_with_roll(&two, at, &mut fails));
    }

    #[test]
    fn a_hole_stops_the_measurement() {
        // `:147-152` : le premier trou arrête la hauteur mesurée.
        let at = Pos::new(0, 80, 0);
        let mut world = FieldWorld::new();
        world.set(below(at, 2), BlockState::of(BlockId::WEEPING_VINES));
        world.set(below(at, 4), BlockState::of(BlockId::WEEPING_VINES));
        // Le bloc à 3 manque : hauteur mesurée 2 malgré le bloc à 4, chance 2/4 = 0,5.
        let mut edge = Scripted::new(&[0.5]);
        assert!(!FOUR.can_harvest_with_roll(&world, at, &mut edge));
        let mut under = Scripted::new(&[0.49]);
        assert!(FOUR.can_harvest_with_roll(&world, at, &mut under));
    }
}
