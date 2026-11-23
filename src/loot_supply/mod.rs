//! Le butin du ravitaillement, et les deux remises à zéro du système de requêtes.
//!
//! Deux sujets que Java garde dans deux dossiers sans rapport, réunis ici parce
//! qu'ils tiennent en 177 lignes et qu'aucun des deux ne pèse un module à lui seul :
//!
//! | Fichier | Question | Java |
//! | --- | --- | --- |
//! | [`supply`] | ce qu'une caisse de colonie ajoute à un coffre vanilla, et avec quelles chances | `core/loot/SupplyLoot.java` (84), `DefaultSupplyLootProvider.java:40-68`, les deux `loot_modifiers/*.json` |
//! | [`reset`] | ce que `requestsystem-reset` et `requestsystem-reset-all` remettent à zéro, dans quel ordre, et ce qui survit | `core/commands/colonycommands/requestsystem/` (2 fichiers, 93) |
//!
//! **Ce qui est raccordé, et non réécrit.**
//!
//! * Les deux tables de butin elles-mêmes sont déjà écrites, une seule fois, par
//!   `crate::generation::loot::chest_tables` — et livrées dans
//!   `data/minecolonies/loot_table/chests/`. Ce module n'en réécrit pas une ligne :
//!   il en **relit** les quatre nombres (deux chances, deux quantités) et un test
//!   échoue si le générateur et lui se séparent.
//! * Les deux objets cités par le butin sont `crate::items`' (une ligne du registre
//!   chacun) ; [`supply::Entry::stack`] et [`supply::Entry::item_id`] passent par
//!   `crate::inventory` et `crate::crafting::ItemId` plutôt que par une troisième
//!   façon de nommer un objet.
//! * Le système de requêtes est déjà écrit : la remise à zéro **n'efface rien
//!   elle-même**. Elle dit ce que la nouvelle carte de magasins remplace
//!   ([`reset::Reset::wiped`]), laisse [`crate::rs_management::Manager`] se
//!   reconstruire, et rend les deux résolveurs intégrés sous les identités que
//!   l'id de colonie dérive — `crate::colony_requests::Chain` et
//!   `crate::requests::Queue` restent aux appelants qui les détiennent.
//! * Le contrôle d'accès de la première commande est celui de tout l'arbre
//!   `/colony` : `crate::commands::rules::authorize_source`, et son refus
//!   `DisabledInConfig` n'est pas re-écrit, seulement transporté.
//!
//! **Deux écarts assumés, nommés là où ils mordent** : la clause de configuration
//! de `CommandRSReset` ne peut pas passer par `rules::gate`, qui ne connaît pas ce
//! commutateur (voir `MANQUANT.md` M-3) ; et une remise à zéro sur un client est
//! refusée au lieu de laisser un système vide à la version `-1` comme Java
//! (`reset::Refusal::ClientSide`), ce qui est déjà la politique de
//! `rs_management`.

pub mod reset;
pub mod supply;

pub use reset::{
    Config as ResetConfig, OP_PERM_LEVEL, RESET_ALL_NAME, RESET_ALL_SUCCESS, RESET_FLAG, RESET_NAME,
    RESET_SUCCESS, Refusal as ResetRefusal, Reset, may_reset, may_reset_all, player_token,
};
pub use supply::{
    CONFIG_FLAG, Crate, Entry, FREE_NAME, INSTANT_TAG, Odds, Refusal as SupplyRefusal, SCALE,
    Verdict, granted, inject, odds,
};
