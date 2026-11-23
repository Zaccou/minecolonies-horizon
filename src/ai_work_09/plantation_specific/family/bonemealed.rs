//! `BoneMealedPlantModule.java` (191 lignes) : les plantes qu'on ne sème pas, qu'on fait
//! pousser au bonemeal sur un sol homogène, et qu'on récolte ensuite.
//!
//! Herbe marine, pickle de mer, plantes écarlates et plantes biscornues en héritent.
//!
//! ## La règle de décision (`:60-92`)
//!
//! ```text
//! bloc AU-DESSUS de la position de travail
//!   récoltable          -> HARVEST  sur above()          (:65, :81-84)
//!   emplacement de bonemeal -> BONEMEAL sur la POSITION  (:66, :86-89)
//!   sinon               -> NONE                          (:67)
//! ```
//!
//! **L'action `BONEMEAL` ne vise pas le bloc qu'elle regarde.** `decideWorkAction`
//! interroge `workingPosition.above()` (`:80`) et `decideFieldWork` répond
//! `.bonemeal(workingPosition)` (`:66`) : l'action tombe sur le **sol**, un bloc plus
//! bas. L'herbe marine rattrape ça dans `applyBonemeal`, qui remonte d'un bloc
//! (`SeagrassPlantModule.java:58`), et la pickle de mer aussi
//! (`SeapicklePlantModule.java:114`). Le port garde les deux positions distinctes :
//! `working_position` pour le bonemeal, `above()` pour la récolte.
//!
//! ## Le tirage, et pourquoi il existe (`:119-142`)
//!
//! Un champ bonemealé n'a pas de stade de croissance : il est plein ou vide. Sans
//! tirage, le planteur reviendrait sur le même champ à chaque tick. Java jette donc un
//! dé **à chaque demande de position** :
//!
//! ```text
//! premier bloc récoltable trouvé -> le rendre                 (:122-126)
//! sinon : chance = clamp(chance, 1, 100)                      (:132)
//!         random.nextFloat() < chance / 100 ?                  (:133)
//!           oui -> une position au hasard                     (:136-139)
//!           non -> null                                       (:141)
//! ```
//!
//! `null` n'est pas une erreur : c'est « ce champ ne demande rien maintenant ». Le
//! planteur déjà porté le nomme `WorkRefusal::NoWorkPosition`.

use crate::ai::facts::Pos;
use crate::ai_work_09::facts::PlantAction;

use super::super::refusal::Refusal;
use super::super::world::{above, BlockState, Draw, FieldWorld};
use super::super::Answer;

/// `BoneMealedPlantModule.DEFAULT_PERCENTAGE_CHANCE` (`:32`).
pub const DEFAULT_CHANCE: u32 = 50;

/// `BoneMealedPlantModule.MAX_PLANTS` (`:37`) : **121**, onze par onze.
///
/// C'est la **seule** famille qui surcharge `getMaxWorkingPositions`
/// (`:181-184`) ; partout ailleurs la réponse est celle d'`AbstractPlantationModule`
/// (`:115-118`) : vingt (`:29`). Toute culture qui hérite de cette famille rend donc 121,
/// sauf la pickle de mer qui surcharge à son tour (`SeapicklePlantModule.java:97-101`,
/// dix).
pub const MAX_PLANTS: u32 = 121;

/// `BoneMealedPlantModule.getMaxWorkingPositions` (`:181-184`), pour une culture qui n'a
/// rien à y changer.
pub const fn max_working_positions() -> u32 {
    MAX_PLANTS
}

/// `BoneMealedPlantModule.getActionLimit` (`:169-172`) : une seule action — le bonemeal
/// **est** le travail, et chaque usage est une action.
pub const ACTION_LIMIT: u32 = 1;

/// Les trois réponses de `decideWorkAction` (`:78-92`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// `HARVEST` : il y a quelque chose à récolter au-dessus.
    Harvest,
    /// `BONEMEAL` : l'emplacement au-dessus accepte le bonemeal.
    Bonemeal,
    /// `NONE` : ni l'un ni l'autre.
    Nothing,
}

/// Une famille bonemealée, décrite par ce que la culture surcharge.
#[derive(Clone, Copy, Debug)]
pub struct Bonemealed {
    /// `isValidHarvestBlock(blockState)` (`:101-104` : tout sauf de l'air par défaut).
    pub harvest: fn(BlockState) -> bool,
    /// `isValidBonemealLocation(blockState)` (`:113-116` : de l'air par défaut).
    pub bonemeal: fn(BlockState) -> bool,
    /// `getPercentageChance()` (`:163-166`).
    pub chance: u32,
}

/// `isValidHarvestBlock` par défaut (`:101-104`) : tout ce qui n'est pas de l'air.
///
/// C'est le crochet des deux plantes du Nether (`CrimsonPlantsPlantModule.java` et
/// `WarpedPlantsPlantModule.java` ne le surchargent pas) : elles récoltent donc tout ce
/// qui a poussé au-dessus de leur sol.
pub fn any_block(state: BlockState) -> bool {
    !state.is_air()
}

/// `isValidBonemealLocation` par défaut (`:113-116`) : de l'air.
///
/// Les deux plantes du Nether ne le surchargent pas non plus : leur bonemeal s'applique
/// sur de l'air, donc sur le sol nu au-dessus duquel on veut semer.
pub fn air_only(state: BlockState) -> bool {
    state.is_air()
}

impl Bonemealed {
    /// `decideFieldWork` (`:60-69`).
    pub fn decide(&self, world: &FieldWorld, working_position: Pos) -> Answer {
        let above_position = above(working_position, 1);
        match self.work_action(world, working_position) {
            // :65 — `.harvest(workingPosition.above()).pickNewPosition()`
            Step::Harvest => {
                Answer::done(working_position, PlantAction::Harvest, above_position)
            }
            // :66 — `.bonemeal(workingPosition).pickNewPosition()` : le SOL.
            Step::Bonemeal => {
                Answer::done(working_position, PlantAction::Bonemeal, working_position)
            }
            // :67
            Step::Nothing => Answer::none(
                working_position,
                Refusal::NothingToBonemeal {
                    at: above_position,
                },
            ),
        }
    }

    /// `getNextWorkingPosition(world)` (`:119-142`).
    pub fn next_position(
        &self,
        world: &FieldWorld,
        positions: &[Pos],
        draw: &mut dyn Draw,
    ) -> Option<Pos> {
        // :122-126 — la première récoltable, sans tirage : si le champ a du fruit, on le
        // prend.
        if let Some(position) = positions
            .iter()
            .find(|position| (self.harvest)(world.at(above(**position, 1))))
        {
            return Some(*position);
        }
        // :132 — `Math.max(Math.min(chance, 100), 1)`.
        let chance = self.chance.clamp(1, 100);
        // :133
        if draw.next_float() >= chance as f32 / 100.0 {
            return None;
        }
        // :134-139 — `!getWorkingPositions().isEmpty()` puis un index au hasard.
        if positions.is_empty() {
            return None;
        }
        let index = draw.next_index(positions.len());
        positions.get(index).copied()
    }

    /// `decideWorkAction(world, workPosition)` (`:78-92`).
    fn work_action(&self, world: &FieldWorld, working_position: Pos) -> Step {
        let state = world.at(above(working_position, 1));
        // :81-84
        if (self.harvest)(state) {
            return Step::Harvest;
        }
        // :86-89
        if (self.bonemeal)(state) {
            return Step::Bonemeal;
        }
        // :91
        Step::Nothing
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_work_09::plantation_specific::{BlockId, Scripted};

    /// Une famille d'essai : récolter tout ce qui n'est pas de l'air, bonemealer de
    /// l'air, avec la chance qu'on lui donne.
    fn family(chance: u32) -> Bonemealed {
        Bonemealed {
            harvest: any_block,
            bonemeal: air_only,
            chance,
        }
    }

    #[test]
    fn a_zero_chance_is_clamped_to_one_percent() {
        // `:132` — `Math.max(Math.min(chance, 100), 1)` : 0 devient 1, donc un tirage
        // sous 0,01 passe encore.
        let at = Pos::new(0, 64, 0);
        let world = FieldWorld::new();
        let mut passes = Scripted::new(&[0.005]).with_indices(&[0]);
        assert_eq!(
            family(0).next_position(&world, &[at], &mut passes),
            Some(at)
        );
        let mut fails = Scripted::new(&[0.02]);
        assert_eq!(family(0).next_position(&world, &[at], &mut fails), None);
    }

    #[test]
    fn a_chance_above_a_hundred_is_clamped_to_certainty() {
        // `:132` encore : 200 devient 100, donc `nextFloat() < 1.0` est toujours vrai.
        let at = Pos::new(0, 64, 0);
        let mut draw = Scripted::new(&[0.999]).with_indices(&[0]);
        assert_eq!(
            family(200).next_position(&FieldWorld::new(), &[at], &mut draw),
            Some(at)
        );
    }

    #[test]
    fn something_to_harvest_is_taken_without_a_die() {
        // `:121-126` : le premier bloc récoltable rend la position, sans tirage.
        let first = Pos::new(0, 64, 0);
        let second = Pos::new(4, 64, 0);
        let world = FieldWorld::new().with(
            above(second, 1),
            BlockState::of(BlockId::of("minecraft:crimson_fungus")),
        );
        let mut draw = Scripted::new(&[]);
        assert_eq!(
            family(50).next_position(&world, &[first, second], &mut draw),
            Some(second),
            "le premier récoltable de la liste, pas de la liste des positions"
        );
        assert_eq!(draw.taken(), 0);
    }

    #[test]
    fn an_empty_field_list_never_asks_for_an_index() {
        // `:134` — `!getWorkingPositions().isEmpty()` avant `nextInt`.
        let mut draw = Scripted::new(&[0.0]);
        assert_eq!(family(50).next_position(&FieldWorld::new(), &[], &mut draw), None);
        assert_eq!(draw.taken(), 1, "le dé est jeté, l'index non");
    }
}
