//! `UpwardsGrowingPlantModule.java` (230 lignes) : les plantes qui montent tout droit,
//! sans ramification, et qui cassent tout ce qu'elles ont au-dessus quand on coupe en
//! bas.
//!
//! Bambou, cactus, canne à sucre, varech et vigne torsadée en héritent ; aucune n'écrit
//! la mécanique, toutes surchargent `isValidHarvestBlock` et parfois les longueurs.
//!
//! ## La règle, dans l'ordre où Java la teste
//!
//! ```text
//! decideWorkAction(world, position, roll)                        (:85-104)
//!   bloc au-dessus de la position
//!   air            -> PLANT     (on pose au-dessus)               (:87-91)
//!   pas la culture -> CLEAR     (on dégage)                       (:93-96)
//!   sinon, assez haut ? -> HARVEST (on coupe à above(2))           (:98-101)
//!   sinon          -> NONE      (elle pousse encore)              (:103)
//! ```
//!
//! `canHarvest` a deux formes (`:137-163`) et c'est la seule subtilité de la famille :
//!
//! - quand `decideFieldWork` l'appelle, le drapeau est **faux** : il regarde le bloc à
//!   `minimumPlantLength` et rien d'autre (`:160-161`) — « la plante est-elle déjà
//!   récoltable ? » ;
//! - quand `getNextWorkingPosition` l'appelle, le drapeau est **vrai** : il mesure la
//!   hauteur réelle jusqu'à `maximumPlantLength` et rend
//!   `random.nextFloat() < hauteur / maximum` (`:142-157`) — « ce champ vaut-il la peine
//!   qu'on s'y arrête ? ». Un bambou de douze blocs sur seize a trois chances sur quatre
//!   d'être choisi.
//!
//! Une culture sans maximum (cactus, canne à sucre) n'a pas de tirage du tout : les deux
//! formes retombent sur le test à la longueur minimale.

use crate::ai::facts::Pos;
use crate::ai_work_09::facts::PlantAction;

use super::super::refusal::Refusal;
use super::super::world::{above, BlockState, Draw, FieldWorld};
use super::super::Answer;
use super::beside;

/// `UpwardsGrowingPlantModule.DEFAULT_MINIMUM_PLANT_LENGTH` (`:32`).
pub const DEFAULT_MINIMUM_LENGTH: u32 = 3;

/// `UpwardsGrowingPlantModule.getActionLimit` (`:211-214`) : dix actions par champ.
pub const ACTION_LIMIT: u32 = 10;

/// Les quatre réponses de `decideWorkAction` (`:85-104`).
///
/// `ActionToPerform` en a cinq ; `BONEMEAL` n'a aucune branche ici, et un type à quatre
/// variantes dit ça mieux qu'un `match` avec une branche morte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// `PLANT` : le bloc au-dessus est de l'air.
    Plant,
    /// `CLEAR` : le bloc au-dessus n'est pas la culture.
    Clear,
    /// `HARVEST` : la culture est là et assez haute.
    Harvest,
    /// `NONE` : elle est là, pas encore assez haute.
    Nothing,
}

/// Une famille montante, décrite par ce que la culture surcharge.
#[derive(Clone, Copy, Debug)]
pub struct Upwards {
    /// `isValidPlantingBlock(blockState)` (`:113-116`) : de l'air par défaut, de l'eau
    /// pour le varech (`KelpPlantModule.java:56-60`).
    pub planting: fn(BlockState) -> bool,
    /// `isValidHarvestBlock(blockState)` — la culture elle-même (`:171`).
    pub harvest: fn(BlockState) -> bool,
    /// `getMinimumPlantLength()` (`:179-182`).
    pub minimum_length: u32,
    /// `getMaximumPlantLength()` (`:190-193`) : `None` est le défaut de la famille.
    pub maximum_length: Option<u32>,
}

/// `isValidPlantingBlock` par défaut (`:113-116`) : de l'air.
pub fn air(state: BlockState) -> bool {
    state.is_air()
}

impl Upwards {
    /// `decideWorkAction(world, position, false)` puis la traduction de
    /// `decideFieldWork` (`:58-74`).
    pub fn decide(&self, world: &FieldWorld, working_position: Pos) -> Answer {
        let plant_cell = above(working_position, 1);
        match self.work_action(world, working_position, None) {
            // :66-68 — `.plant(workingPosition.above()).pickNewPosition()`
            Step::Plant => Answer::done(working_position, PlantAction::Plant, plant_cell),
            // :63-65 — `.harvest(workingPosition.above(2)).pickNewPosition()`
            Step::Harvest => Answer::done(
                working_position,
                PlantAction::Harvest,
                above(working_position, 2),
            ),
            // :69-71 — `.clear(workingPosition.above()).pickNewPosition()`
            Step::Clear => Answer::clear(working_position, plant_cell),
            // :72 — `PlantationModuleResult.NONE`
            Step::Nothing => Answer::none(
                working_position,
                Refusal::MinimumLengthNotReached {
                    minimum: self.minimum_length,
                },
            ),
        }
    }

    /// `getNextWorkingPosition(world)` (`:197-208`) : la première position du champ où
    /// `decideWorkAction(world, position, true)` ne rend pas `NONE`.
    ///
    /// Le drapeau vrai est ce qui fait entrer le tirage (`:142-157`).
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
    ///
    /// `roll` est `Some` quand Java passe `true` — c'est-à-dire seulement depuis
    /// `getNextWorkingPosition` (`:201`).
    fn work_action(
        &self,
        world: &FieldWorld,
        working_position: Pos,
        roll: Option<&mut dyn Draw>,
    ) -> Step {
        let state = world.at(above(working_position, 1));
        // :87-91
        if (self.planting)(state) {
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

    /// La branche `enablePercentChance == false` de `canHarvest` (`:158-162`) : le bloc à
    /// `minimumPlantLength` au-dessus de la position est-il la culture ?
    fn can_harvest_at_minimum(&self, world: &FieldWorld, working_position: Pos) -> bool {
        let at = above(working_position, self.minimum_length as i32);
        (self.harvest)(world.at(at))
    }

    /// La branche `enablePercentChance == true` de `canHarvest` (`:140-157`) : mesurer la
    /// hauteur réelle, puis tirer.
    ///
    /// Sans maximum, Java retombe sur la branche simple (`:158-162`) : c'est le
    /// `maximumPlantLength != null` de `:142`.
    fn can_harvest_with_roll(
        &self,
        world: &FieldWorld,
        working_position: Pos,
        draw: &mut dyn Draw,
    ) -> bool {
        let Some(maximum) = self.maximum_length else {
            return self.can_harvest_at_minimum(world, working_position);
        };
        // :144-153 — de la longueur minimale au maximum, tant que c'est la culture.
        let mut current: u32 = 0;
        let mut height = self.minimum_length;
        while height <= maximum {
            if !(self.harvest)(world.at(above(working_position, height as i32))) {
                break;
            }
            current = height;
            height += 1;
        }
        // :155-156
        let chance = current as f32 / maximum as f32;
        draw.next_float() < chance
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::facts::Pos;
    use crate::ai_work_09::plantation_specific::{BlockId, Scripted};

    /// `Blocks.BAMBOO`, le seul bloc que cette famille d'essai reconnaît.
    fn bamboo_block(state: BlockState) -> bool {
        state.id == BlockId::BAMBOO
    }

    /// Une famille montante d'essai : minimum 3, maximum 6, du bambou.
    const SIX: Upwards = Upwards {
        planting: air,
        harvest: bamboo_block,
        minimum_length: 3,
        maximum_length: Some(6),
    };

    /// Une colonne de bambou aux décalages demandés.
    fn column(at: Pos, steps: &[i32]) -> FieldWorld {
        let mut world = FieldWorld::new();
        for step in steps {
            world.set(above(at, *step), BlockState::of(BlockId::BAMBOO));
        }
        world
    }

    #[test]
    fn the_measurement_stops_at_the_first_gap() {
        // `:144-153` : la boucle casse au premier bloc qui n'est pas la culture, donc la
        // hauteur mesurée est celle **sous** le trou.
        let at = Pos::new(0, 64, 0);
        let world = column(at, &[3, 4, 6]);
        // Hauteur mesurée : 4 (le trou est à 5). Chance = 4/6 = 0,666…
        let mut passes = Scripted::new(&[0.66]);
        assert!(SIX.can_harvest_with_roll(&world, at, &mut passes));
        let mut fails = Scripted::new(&[0.67]);
        assert!(!SIX.can_harvest_with_roll(&world, at, &mut fails));
    }

    #[test]
    fn the_percentage_is_the_height_over_the_maximum() {
        // `:155-156` : 3 blocs sur 6 valent exactement 0,5, et la comparaison est `<`.
        let at = Pos::new(0, 64, 0);
        let world = column(at, &[3]);
        let mut at_the_edge = Scripted::new(&[0.5]);
        assert!(
            !SIX.can_harvest_with_roll(&world, at, &mut at_the_edge),
            "`<` et non `<=`"
        );
        let mut just_under = Scripted::new(&[0.499]);
        assert!(SIX.can_harvest_with_roll(&world, at, &mut just_under));
    }

    #[test]
    fn the_bare_world_is_planted_before_anything_is_measured() {
        // `:87-91` : de l'air au-dessus, donc `PLANT`, sans lire la hauteur ni tirer.
        let at = Pos::new(0, 64, 0);
        let answer = SIX.decide(&FieldWorld::new(), at);
        assert_eq!(
            answer.action(),
            crate::ai_work_09::facts::PlantAction::Plant
        );
        assert_eq!(answer.work.action_position, Some(above(at, 1)));
        assert_eq!(answer.why, None, "planter est un travail, pas un refus");
    }
}
