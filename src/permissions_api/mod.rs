//! Les permissions d'une colonie : **le geste, le rang, et le refus qui le dit**.
//!
//! Java : `api/colony/permissions/` — **7 fichiers, 673 lignes** — et les deux classes
//! de `core/colony/permissions/` qui les font vivre, `Permissions.java` (1 091) et
//! `ColonyPermissionEventHandler.java` (632).
//!
//! # Ce que le port avait déjà, mesuré
//!
//! La table des rangs n'est **pas** ici : elle est dans [`crate::colony::permissions`]
//! (583 lignes), avec le `switch` à fall-through de `Permissions.java:173-219`, les 27
//! bits d'`Action` (`Action.java:9-43`), `Members::may` / `may_invite` / `may_expel` et
//! la lecture NBT. Ce module ne la réécrit pas ; [`actions`] (fichier de tests
//! seulement) la **vérifie**, une fonction par action, et [`policy`] ne lit le masque que
//! par `Rank::allows`.
//!
//! `IPermissions` (191 lignes) est portée par [`interface`] : le trait des 24 membres,
//! adossé à `colony::permissions`, délègue là où la règle existe et nomme un refus là
//! où elle n'existe pas. `Explosions` (9 lignes) vit dans [`explosions`]. Et surtout
//! `ColonyPermissionEventHandler` (632 lignes) — la classe qui annule les gestes d'un
//! joueur dans une colonie — est le cœur de [`policy`].
//!
//! # Les trois clauses que `Members::may` ne peut pas dire
//!
//! `colony::permissions.rs:96-103` l'écrit lui-même : `Rank::allows` est le masque et
//! rien d'autre. `hasPermission` a trois étages de plus, et ils sont ici :
//!
//! | Clause | Java | Ici |
//! | --- | --- | --- |
//! | `Neutral` n'a jamais `EDIT_PERMISSIONS` ni `TELEPORT_TO_COLONY` | `Permissions.java:641-644` | [`policy::Rules::may`] |
//! | colonie abandonnée : tout sauf cinq actions | `:60-82`, `:646-648` | [`policy::abandoned_allows`] |
//! | créatif + permission ≥ 2 → table `OP_RANK` (21 des 27 actions) | `:124-147`, `:700-704` | [`policy::op_allows`] |
//!
//! # Ce que ce module ne fait pas
//!
//! - **Il n'invente aucun fait du monde.** « la position est dans la colonie » est
//!   [`crate::colony_world::Claim::owner_at`] comparé à l'id de la colonie
//!   (`Colony.java:1306-1307`) ; le module le reçoit en [`policy::Attempt::inside`].
//! - **Il ne juge pas la guerre.** `Colony.isValidAttackingPlayer` (`Colony.java:1699-1713`)
//!   est `crate::combat_threat::registry::AttackingBook::is_valid_attacking_player`, et
//!   `AttackingPlayer.isValidAttack` est `crate::game_events::attacking_player`. Le
//!   module reçoit leur verdict en [`policy::Attempt::war`] et l'utilise là où Java
//!   l'utilise (`ColonyPermissionEventHandler.java:471`).
//! - **Il n'appelle aucune API du SDK pour décider** : `policy` ne lit que des faits
//!   reçus. Les points qui touchent le monde sont [`gestures`], le corps des hooks
//!   `break_block` et `entity_place` (le joueur qui agit, le claim du chunk, le mode de
//!   jeu), [`clicks`], celui de `right_click_block` et `fill_bucket` (le joueur du clic,
//!   le bloc cliqué lu au niveau, la main tenue), [`items`], celui de `item_toss` et
//!   `item_picked_up` (le joueur en UUID, sa position, la pile et le lanceur de
//!   l'entité-objet), [`entities`], celui de `entity_interact`,
//!   `entity_interact_specific` et `attack_entity` (le joueur qui agit, la
//!   position et la sorte de la cible), et [`explosions::detonate`], le corps
//!   du hook `explosion_detonate` : il lit
//!   l'index du niveau ([`crate::wiring::colony_claims`]) et le manager que garde chaque
//!   mairie, puis appelle [`spares`](explosions::spares) sur chaque position, et
//!   [`damage`], les corps de `arrow_loose` et `explosion_start` — même lecture des
//!   colonies, joueur qui agit et centre de l'explosion en plus — et de
//!   `living_damage_pre`, dont l'hôte de niveau ne livre que deux des faits de la
//!   règle. Les manques mesurés sont dans `MANQUANT.md`, les prémisses corrigées
//!   dans `RAPPORT.md`.
//!
//! # Les fichiers
//!
//! | Fichier | La question à laquelle il répond | Java |
//! | --- | --- | --- |
//! | [`policy`] | ce geste est-il annulé, et sinon par quelle branche est-il permis ? | `ColonyPermissionEventHandler` 632 |
//! | [`gestures`] | qui casse, qui pose, dans quelle colonie, et avec quel droit ? | `:95-149`, `:222-268` |
//! | [`clicks`] | un clic droit sur un bloc, un seau rempli : quel bloc, quelle main, quel droit ? | `:338-428`, `:541-552` |
//! | [`items`] | un objet jeté, un objet ramassé : quel joueur, quelle position, est-ce le sien ? | `:509-530` |
//! | [`entities`] | un clic sur une entité, un coup porté : quelle cible, quelle sorte, quel droit ? | `:429-447`, `:491-507`, `:595-641` |
//! | [`explosions`] | ce que le réglage de la colonie épargne, et quand une explosion ne démarre pas | `Explosions` 9, `:276-329` |
//! | [`interface`] | le trait `IPermissions` et sa délégation à `colony::permissions`, refus nommés à l'appui | `IPermissions` 191 |
//! | [`damage`] | une flèche tirée, un citoyen qui blesse, une explosion amorcée : les trois refus qui restent, et ce que leurs hôtes ne savent pas lire | `:321-329`, `:562-586` |
//! | [`actions`] | les 27 actions × les 5 rangs, valeur par valeur | `Permissions.java:173-219` |
//! | `MANQUANT.md` | ce que le SDK ne peut pas exprimer, et ce que ça coûte | — |
//! | `RAPPORT.md` | ce que la source contient vraiment, et les prémisses fausses | — |

pub mod clicks;
pub mod damage;
pub mod entities;
pub mod explosions;
pub mod gestures;
pub mod interface;
pub mod items;
pub mod policy;

#[cfg(test)]
mod actions;
#[cfg(test)]
mod click_hook;
#[cfg(test)]
mod damage_hook;
#[cfg(test)]
mod entity_hook;
#[cfg(test)]
mod explosion_hook;
#[cfg(test)]
mod gesture_hook;
#[cfg(test)]
mod item_hook;

pub use explosions::{stops_explosion, Explosions, Victim};
pub use interface::{IPermissions, Missing};
pub use policy::{Allowance, Attempt, Config, Decision, Denial, Grant, Held, Prey, Rules, Touch};
pub use policy::{abandoned_allows, citizen_hurts_player, fully_abandoned, op_allows};

use crate::colony::permissions::Action;

/// Les **27** actions que Java déclare, dans l'ordre de `Action.values()`
/// (`Action.java:9-43`).
///
/// `colony::permissions::Action` n'a pas de `ALL` : Java énumère son `enum`, Rust ne
/// peut pas, et ce module n'a pas le droit d'éditer le fichier qui le déclare. La liste
/// est donc ici, à un seul endroit, et [`actions`] la parcourt — un test vérifie que
/// les 27 bits sont distincts et que les quatre trous de Java (1, 20, 23, 24,
/// `Action.java:11`, `:32-33`, `:36-37`) n'en font pas partie.
///
/// Les deux actions que Java a **remplacées** et laissées en commentaire
/// (`GUARDS_ATTACK`, `ACCESS_FREE_BLOCKS`) ne sont pas dans la liste : elles n'existent
/// plus, leurs bits restent réservés pour qu'un masque sauvegardé ne change pas de sens.
pub const ACTIONS: [Action; 27] = [
    Action::AccessHuts,       // 0,  Action.java:9
    Action::PlaceHuts,        // 2,  :12
    Action::BreakHuts,        // 3,  :13
    Action::EditPermissions,  // 4,  :15
    Action::ManageHuts,       // 5,  :17
    Action::ReceiveMessages,  // 6,  :18
    Action::UseScanTool,      // 7,  :19
    Action::PlaceBlocks,      // 8,  :20
    Action::BreakBlocks,      // 9,  :21
    Action::TossItem,         // 10, :22
    Action::PickupItem,       // 11, :23
    Action::FillBucket,       // 12, :24
    Action::OpenContainer,    // 13, :25
    Action::RightClickBlock,  // 14, :26
    Action::RightClickEntity, // 15, :27
    Action::ThrowPotion,      // 16, :28
    Action::ShootArrow,       // 17, :29
    Action::AttackCitizen,    // 18, :30
    Action::AttackEntity,     // 19, :31
    Action::TeleportToColony, // 21, :34
    Action::Explode,          // 22, :35
    Action::RallyGuards,      // 25, :38
    Action::HurtCitizen,      // 26, :39
    Action::HurtVisitor,      // 27, :40
    Action::MapBorder,        // 28, :41
    Action::MapDeaths,        // 29, :42
    Action::AccessToggleables, // 30, :43
];

/// Le nom que Java écrit pour une action : le nom de la constante
/// (`Action.java:9-43`), qui est aussi la chaîne sauvegardée en NBT
/// (`Permissions.java:600`, relue à `:371`).
///
/// Un appelant qui écrit un `permissionMap` en a besoin ; `colony::permissions` ne le
/// fournit pas (il ne sauvegarde pas les drapeaux par nom, `MANQUANT.md` §5).
pub fn action_name(action: Action) -> &'static str {
    match action {
        Action::AccessHuts => "ACCESS_HUTS",
        Action::PlaceHuts => "PLACE_HUTS",
        Action::BreakHuts => "BREAK_HUTS",
        Action::EditPermissions => "EDIT_PERMISSIONS",
        Action::ManageHuts => "MANAGE_HUTS",
        Action::ReceiveMessages => "RECEIVE_MESSAGES",
        Action::UseScanTool => "USE_SCAN_TOOL",
        Action::PlaceBlocks => "PLACE_BLOCKS",
        Action::BreakBlocks => "BREAK_BLOCKS",
        Action::TossItem => "TOSS_ITEM",
        Action::PickupItem => "PICKUP_ITEM",
        Action::FillBucket => "FILL_BUCKET",
        Action::OpenContainer => "OPEN_CONTAINER",
        Action::RightClickBlock => "RIGHTCLICK_BLOCK",
        Action::RightClickEntity => "RIGHTCLICK_ENTITY",
        Action::ThrowPotion => "THROW_POTION",
        Action::ShootArrow => "SHOOT_ARROW",
        Action::AttackCitizen => "ATTACK_CITIZEN",
        Action::AttackEntity => "ATTACK_ENTITY",
        Action::TeleportToColony => "TELEPORT_TO_COLONY",
        Action::Explode => "EXPLODE",
        Action::RallyGuards => "RALLY_GUARDS",
        Action::HurtCitizen => "HURT_CITIZEN",
        Action::HurtVisitor => "HURT_VISITOR",
        Action::MapBorder => "MAP_BORDER",
        Action::MapDeaths => "MAP_DEATHS",
        Action::AccessToggleables => "ACCESS_TOGGLEABLES",
    }
}

/// L'action qu'un nom Java désigne, ou `None`.
///
/// Java avale un nom inconnu d'une sauvegarde
/// (`Permissions.java:369-377` : `catch (IllegalArgumentException ex)`, « noop ») ; le
/// port nomme l'inconnu au lieu de le laisser passer pour une permission absente.
pub fn action_from_name(name: &str) -> Option<Action> {
    ACTIONS.into_iter().find(|action| action_name(*action) == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_port_declares_the_twenty_seven_actions_java_declares() {
        assert_eq!(ACTIONS.len(), 27, "Action.java:9-43");
        let mut bits: Vec<u32> = ACTIONS.iter().map(|action| action.bit()).collect();
        bits.sort_unstable();
        bits.dedup();
        assert_eq!(bits.len(), 27, "two actions share a bit");
        // Les quatre trous que Java garde pour des actions supprimées : 1
        // (`GUARDS_ATTACK`, `:11`), 20 (`ACCESS_FREE_BLOCKS`, `:32-33`), 23 et 24
        // (`RECEIVE_MESSAGES_FAR_AWAY`, `CAN_KEEP_COLONY_ACTIVE_WHILE_AWAY`, `:36-37`).
        for gap in [1, 20, 23, 24] {
            assert!(
                !ACTIONS.iter().any(|action| action.bit() == gap),
                "bit {gap} is reserved, not used"
            );
        }
        assert_eq!(
            ACTIONS.iter().map(|a| a.bit()).max(),
            Some(30),
            "ACCESS_TOGGLEABLES is the last one (`:30`)"
        );
    }

    #[test]
    fn every_action_has_its_java_name_and_the_name_reads_back() {
        for action in ACTIONS {
            let name = action_name(action);
            assert_eq!(action_from_name(name), Some(action), "{name}");
            assert!(
                name.chars().all(|c| c.is_ascii_uppercase() || c == '_'),
                "{name} is not the constant Java declares"
            );
            assert_eq!(
                action_name(action),
                name,
                "the name is stable: it is what a saved mask carries"
            );
        }
        assert_eq!(action_from_name("GUARDS_ATTACK"), None, "removed in Action.java:11");
        assert_eq!(action_from_name("access_huts"), None, "Java's name is upper case");
    }
}
