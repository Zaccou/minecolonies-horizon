//! Les cinq familles de modules de plantation : ce que les treize cultures
//! **héritent**, porté une fois.
//!
//! Java référence : `core/colony/buildings/workerbuildings/plantation/modules/generic/`
//! — `UpwardsGrowingPlantModule` (230 lignes), `DownwardsGrowingPlantModule` (230),
//! `BoneMealedPlantModule` (191), `PercentageHarvestPlantModule` (204),
//! `TreeSidePlantModule` (180). Une culture de `modules/specific/` n'écrit jamais sa
//! mécanique : elle choisit une famille et surcharge deux à cinq méthodes.
//!
//! | Famille | Qui l'étend | Ce qu'elle fait planter | Récolte |
//! | --- | --- | --- | --- |
//! | [`upwards`] | bambou, cactus, canne à sucre, varech, vigne torsadée | un bloc au-dessus de la position de travail | à `above(2)`, quand la plante atteint `minimum_length` |
//! | [`downwards`] | baie lumineuse, vigne pleureuse | un bloc sous la position de travail | à `below(2)` |
//! | [`bonemealed`] | herbe marine, pickle de mer, plantes écarlates, biscornues | rien : le bonemeal fait pousser | tout ce qui a poussé au-dessus |
//! | [`percentage`] | vigne | à la position elle-même | à la position elle-même, en gardant un pourcentage |
//! | [`treeside`] | cacao | sur une face de tronc, à la position elle-même | à la position elle-même |
//!
//! ## La position de travail n'a pas le même sens dans les cinq familles
//!
//! C'est le piège de ce dossier, et il vient du Java :
//!
//! - **montantes et descendantes** : la position de travail est le **support** (le
//!   sable du cactus, le fond du varech) ; la plante est `above()` ou `below()`.
//! - **bonemealées** : la position est le **sol** ; tout se passe au-dessus, et
//!   l'action `BONEMEAL` vise pourtant le sol (`BoneMealedPlantModule.java:66`) puis
//!   l'herbe marine remonte d'un bloc dans `applyBonemeal` (`SeagrassPlantModule.java:58`).
//! - **pourcentage et arborescente** : la position de travail **est** la plante.
//!
//! ## Ce que les quatre familles non-arborescentes partagent
//!
//! `getPositionToWalkTo` est le même corps quatre fois
//! (`UpwardsGrowingPlantModule.java:223-229`, `DownwardsGrowingPlantModule.java:223-229`,
//! `PercentageHarvestPlantModule.java:197-203`, `TreeSidePlantModule.java:173-179`) :
//! le premier voisin horizontal qui est de l'air. Il est donc écrit une fois, dans
//! [`beside`].

pub mod bonemealed;
pub mod downwards;
pub mod percentage;
pub mod treeside;
pub mod upwards;

use crate::ai::facts::Pos;

use super::world::{horizontal_neighbours, FieldWorld};

/// `getPositionToWalkTo(world, workingPosition)`, écrit quatre fois à l'identique dans
/// les familles : le premier voisin horizontal qui est de l'air, sinon la position de
/// travail elle-même.
///
/// Java référence : `Stream.of(workingPosition.north(), workingPosition.south(),
/// workingPosition.west(), workingPosition.east()).filter(pos -> world.getBlockState(pos)
/// .isAir()).findFirst().orElse(workingPosition)` —
/// `UpwardsGrowingPlantModule.java:223-229`, `DownwardsGrowingPlantModule.java:223-229`,
/// `PercentageHarvestPlantModule.java:197-203`, `TreeSidePlantModule.java:173-179`.
pub fn beside(world: &FieldWorld, working_position: Pos) -> Pos {
    horizontal_neighbours(working_position)
        .into_iter()
        .find(|position| world.at(*position).is_air())
        .unwrap_or(working_position)
}
