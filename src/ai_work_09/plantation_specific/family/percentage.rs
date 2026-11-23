//! `PercentageHarvestPlantModule.java` (204 lignes) : les plantes qui doivent rester en
//! nombre sur le champ pour continuer à s'étendre — la vigne, et derrière elle les
//! champignons si quelqu'un les ajoute.
//!
//! ## La règle de décision (`:77-96`)
//!
//! ```text
//! bloc à la position de travail
//!   air              -> PLANT   (on pose dessus)                 (:80-83)
//!   pas la culture   -> CLEAR   (on dégage)                       (:85-88)
//!   la culture       -> HARVEST                                   (:90-93)
//! ```
//!
//! **La troisième branche est inatteignable, et c'est mesuré** : `isValidClearingBlock`
//! est `!isValidHarvestBlock` (`:116-119`), donc si le deuxième test est faux, le
//! troisième est vrai. Java garde quand même la branche : le port la garde aussi, à
//! l'identique, et `PLANTATION_SPECIFIC.md` §2 la compte comme constat.
//!
//! ## La règle de choix de position (`:130-174`) — le vrai contenu de cette famille
//!
//! Elle existe pour **garder un pourcentage de plantes vivantes** sur le champ, et pour
//! éviter de coller deux positions récoltables l'une à côté de l'autre :
//!
//! ```text
//! ordre = champ mélangé                                       (:132)
//! minimum = ceil(clamp(pourcentage, 0, 100) / 100 * taille)    (:135-136)
//! pour chaque position :
//!   CLEAR     -> la rendre tout de suite                      (:141-144)
//!   HARVEST   -> la mettre de côté                            (:145-148)
//! minimum > récoltables : prendre la première position qui n'est ni une récoltable, ni
//!                         une voisine d'une récoltable        (:151-161)
//! minimum < récoltables : prendre une récoltable déjà entourée d'une autre récoltable
//!                         (donc la densité est trop forte)     (:162-171)
//! minimum == récoltables : rien                                 (:173)
//! ```
//!
//! Le « voisinage » de `:155` est la position et ses six voisins directs — c'est ce qui
//! fait qu'une vigne ne pousse pas collée à une autre.

use std::collections::HashSet;

use crate::ai::facts::Pos;
use crate::ai_work_09::facts::PlantAction;

use super::super::world::{above, below, horizontal_neighbours, BlockState, Draw, FieldWorld};
use super::super::Answer;
use super::beside;

/// `PercentageHarvestPlantModule.getActionLimit` (`:177-180`) : cinq actions par champ.
pub const ACTION_LIMIT: u32 = 5;

/// Les trois réponses atteignables de `decideWorkAction` (`:77-96`).
///
/// `NONE` (`:95`) n'y est pas : `isValidClearingBlock` est `!isValidHarvestBlock`
/// (`:116-119`), donc arriver au troisième test prouve que le bloc **est** la culture.
/// La branche morte de Java n'est pas recopiée, et `PLANTATION_SPECIFIC.md` §2 le mesure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// `PLANT` : la position est de l'air.
    Plant,
    /// `CLEAR` : la position est occupée par autre chose.
    Clear,
    /// `HARVEST` : la position porte la culture.
    Harvest,
}

/// Une famille à pourcentage, décrite par ce que la culture surcharge.
#[derive(Clone, Copy, Debug)]
pub struct Percentage {
    /// `isValidHarvestBlock(blockState)` (`:127`).
    pub harvest: fn(BlockState) -> bool,
    /// `getMinimumPlantPercentage()` (`:194`) : la part du champ à laisser vivre.
    pub minimum_percentage: u32,
}

impl Percentage {
    /// `decideFieldWork` (`:51-67`).
    ///
    /// Toutes les actions visent **la position de travail elle-même** : c'est la plante,
    /// pas son support (`:57`, `:60`, `:63`).
    pub fn decide(&self, world: &FieldWorld, working_position: Pos) -> Answer {
        match self.work_action(world, working_position) {
            Step::Plant => Answer::done(working_position, PlantAction::Plant, working_position),
            Step::Clear => Answer::clear(working_position, working_position),
            Step::Harvest => {
                Answer::done(working_position, PlantAction::Harvest, working_position)
            }
        }
    }

    /// `getNextWorkingPosition(world)` (`:130-174`).
    pub fn next_position(
        &self,
        world: &FieldWorld,
        positions: &[Pos],
        draw: &mut dyn Draw,
    ) -> Option<Pos> {
        // :132
        let mut order = positions.to_vec();
        draw.shuffle(&mut order);
        // :135-136 — `Mth.clamp` puis `Math.ceil`.
        let fraction = self.minimum_percentage.min(100) as f64 / 100.0;
        let minimum_count = (fraction * order.len() as f64).ceil() as usize;
        // :138-149
        let mut harvestable: Vec<Pos> = Vec::new();
        for position in &order {
            match self.work_action(world, *position) {
                Step::Clear => return Some(*position),
                Step::Harvest => harvestable.push(*position),
                Step::Plant => {}
            }
        }
        if minimum_count > harvestable.len() {
            // :151-161 — ni récoltable, ni voisine d'une récoltable.
            let excluded: HashSet<Pos> = harvestable
                .iter()
                .flat_map(|position| neighbourhood(*position))
                .collect();
            return order
                .into_iter()
                .find(|position| !excluded.contains(position));
        }
        if minimum_count < harvestable.len() {
            // :162-171 — une récoltable déjà entourée d'une autre récoltable.
            let harvestable_set: HashSet<Pos> = harvestable.iter().copied().collect();
            let mut seen: HashSet<Pos> = HashSet::new();
            let found = harvestable
                .iter()
                .flat_map(|position| neighbourhood(*position))
                .find(|position| harvestable_set.contains(position) && seen.insert(*position));
            // `:170` — `orElse(harvestablePositions.get(0))`, sans le `get(0)` qui
            // lèverait : la liste est non vide dans cette branche.
            return found.or_else(|| harvestable.first().copied());
        }
        // :173
        None
    }

    /// `getPositionToWalkTo(world, workingPosition)` (`:197-203`).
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
        // :85-88 — `isValidClearingBlock` = `!isValidHarvestBlock` (`:116-119`)
        if !(self.harvest)(state) {
            return Step::Clear;
        }
        // :90-93 — seule issue possible après les deux tests ci-dessus.
        Step::Harvest
    }
}

/// Le voisinage de `:155` et `:167` : la position, ses quatre voisins horizontaux et ses
/// deux verticaux.
pub fn neighbourhood(position: Pos) -> [Pos; 7] {
    let neighbours = horizontal_neighbours(position);
    [
        position,
        above(position, 1),
        below(position, 1),
        neighbours[0],
        neighbours[1],
        neighbours[2],
        neighbours[3],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_work_09::plantation_specific::{BlockId, Scripted};

    /// `Blocks.VINE`, la seule culture que cette famille d'essai reconnaît.
    fn vine_block(state: BlockState) -> bool {
        state.id == BlockId::VINE
    }

    /// Une famille à 20 % d'essai, sur de la vigne.
    const FIELD: Percentage = Percentage {
        harvest: vine_block,
        minimum_percentage: 20,
    };

    #[test]
    fn a_field_exactly_at_its_minimum_offers_nothing() {
        // `:151` puis `:162` puis `:173` : ni au-dessus, ni en dessous, donc `null`.
        // Cinq positions, une vigne : `ceil(0.2 * 5) = 1` et une récoltable.
        let positions: Vec<Pos> = (0..5).map(|x| Pos::new(x, 64, 0)).collect();
        let world = FieldWorld::new().with(positions[0], BlockState::of(BlockId::VINE));
        let mut draw = Scripted::new(&[]);
        assert_eq!(
            FIELD.next_position(&world, &positions, &mut draw),
            None,
            "le champ est à son minimum, on n'y touche pas"
        );
    }

    #[test]
    fn a_clear_position_comes_before_any_counting() {
        // `:140-144` : `CLEAR` sort de la boucle avant `minimumPlantCount`.
        let positions: Vec<Pos> = (0..5).map(|x| Pos::new(x, 64, 0)).collect();
        let world = FieldWorld::new()
            .with(positions[0], BlockState::of(BlockId::VINE))
            .with(positions[3], BlockState::of(BlockId::of("minecraft:dirt")));
        let mut draw = Scripted::new(&[]);
        assert_eq!(
            FIELD.next_position(&world, &positions, &mut draw),
            Some(positions[3])
        );
    }

    #[test]
    fn the_minimum_is_clamped_to_a_hundred() {
        // `:135` — `Mth.clamp(getMinimumPlantPercentage(), 0, 100)` : 150 % vaut 100 %.
        let wild = Percentage {
            harvest: vine_block,
            minimum_percentage: 150,
        };
        let positions: Vec<Pos> = (0..4).map(|x| Pos::new(x, 64, 0)).collect();
        let world = FieldWorld::new().with(positions[0], BlockState::of(BlockId::VINE));
        let mut draw = Scripted::new(&[]);
        // `ceil(1.0 * 4) = 4 > 1` récoltable : la branche `:151-161` écarte la vigne et
        // son voisinage, donc la première case libre est la troisième position
        // (la deuxième est le voisin est de la vigne).
        assert_eq!(wild.next_position(&world, &positions, &mut draw), Some(positions[2]));
    }
}
