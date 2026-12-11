//! Le temps des enfants : le compteur qui attend que la colonie se recharge.
//!
//! Référence Java : `Colony.updateChildTime` (`core/colony/Colony.java:616-626`),
//! appelée par le pas lent (`worldTickSlow`, `:513`) et par le tick déchargé
//! (`worldTickUnloaded`, `:608`) — le [`super::SlowStep::ChildTime`] de ce module.
//!
//! **Le compteur est un champ de la colonie, pas une horloge de session.**
//! `additionalChildTime` (`:309`) est persisté sous `childTime`
//! (`TAG_CHILD_TIME`, `NbtTagConstants.java:83` ; lu `:765`, écrit `:925`) :
//! c'est [`crate::colony::Colony::additional_child_time`], porté par
//! `colonie.rs`. Ce fichier ne porte que la règle qui le fait bouger.
//!
//! **D'où vient `has_children`.** Java le recalcule en scannant les citoyens
//! (`updateHasChilds`, `:1846-1857` : le premier `data.isChild()` suffit).
//! Le `Citizen` du record de colonie porte ce drapeau (`colonie.rs`, sous
//! `child`, `TAG_CHILD` de `NbtTagConstants.java:82`), et
//! [`Colony::has_children`] rend ce scan : l'appelant — le tick lent de
//! `tile_entities::slow`, qui tient le compound de la mairie — le passe ici,
//! comme `gate::Watch` passe les faits de `updateState`. Aucun champ
//! `hasChilds` n'est fabriqué là non plus : il se recalcule par record.
//!
//! **L'appelant du tick lent.** `advance_town_hall` (`tile_entities::slow`)
//! applique cette règle une fois par tranche de 500 due, au record décodé du
//! `colonyStore` de la mairie, et réécrit `childTime` dans le compound rendu.
//! Le tick déchargé (`worldTickUnloaded`, `:608`) n'a toujours pas d'appelant
//! dans le port : seule la moitié lente de Java est branchée.

use crate::colony::Colony;

/// Le pas de `updateChildTime` : `MAX_TICKRATE`
/// (`TickRateConstants.java:11`), importé par `Colony.java:75` et ajouté
/// tel quel à `:620` — le commentaire de Java dit « Adds 500 additional
/// ticks to the child growth » (`:614`).
pub const CHILD_TIME_STEP: i32 = 500;

/// Le plafond du compteur : `private static final int
/// maxAdditionalChildTime = 70000` (`Colony.java:314`). Un champ constant
/// de la classe, ni une configuration ni un champ de la colonie.
pub const MAX_ADDITIONAL_CHILD_TIME: i32 = 70000;

/// **`updateChildTime`** (`Colony.java:616-626`), une ligne pour une ligne.
///
/// Enfants et sous le plafond : `+= MAX_TICKRATE`. Au plafond — ou sans
/// enfant : remis à zéro. Le dépassement du plafond est celui de Java :
/// 69 800 + 500 rend 70 300 au pas suivant, pas 70 000.
pub fn update_child_time(colony: &mut Colony, has_children: bool) {
    if has_children && colony.additional_child_time < MAX_ADDITIONAL_CHILD_TIME {
        colony.additional_child_time += CHILD_TIME_STEP;
    } else {
        colony.additional_child_time = 0;
    }
}

/// **`useAdditionalChildTime`** (`Colony.java:1832-1843`).
///
/// Le compteur est-il plus petit que le montant ? Refus, sans rien retirer.
/// Sinon le montant est retiré et la dépense acceptée — un montant égal au
/// compteur passe donc, et laisse zéro.
pub fn use_additional_child_time(colony: &mut Colony, amount: i32) -> bool {
    if colony.additional_child_time < amount {
        false
    } else {
        colony.additional_child_time -= amount;
        true
    }
}
