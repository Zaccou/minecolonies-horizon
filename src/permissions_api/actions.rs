//! Les **27 actions × les 5 rangs**, valeur par valeur.
//!
//! Ce fichier ne contient **aucun code de production** : il n'est compilé qu'en test
//! (`#[cfg(test)] mod actions;` dans `mod.rs`). La table elle-même n'est pas recopiée —
//! elle est `crate::colony::permissions::own_bits` et le `switch` à fall-through de
//! `Permissions.java:173-219`. Ce qui est écrit ici, ce sont les **valeurs attendues**,
//! relevées à la main dans le Java, une fonction par action, pour que la table portée
//! ne puisse pas dériver sans qu'un test tombe.
//!
//! Chaque ligne cite la ligne du `case` correspondant. Rappel de la chute :
//!
//! - `case OWNER:` (`:175-178`) tombe dans `OFFICER:` (`:179-191`), qui tombe dans
//!   `FRIEND:` (`:192-205`), qui tombe dans `NEUTRAL:` (`:206-209`) ;
//! - `case HOSTILE:` (`:210-215`) casse et n'hérite de rien ;
//! - `MAP_BORDER` est ajouté dans **chaque** bloc (`:177`, `:189`, `:205`, `:208`,
//!   `:213`), donc les cinq rangs l'ont.
//!
//! L'ordre des colonnes est celui de `OldRank` (`OldRank.java:6-13`), qui est aussi
//! l'ordre des ids sauvegardés : `[Owner, Officer, Friend, Neutral, Hostile]`.

use crate::colony::permissions::{Action, Rank};

/// La ligne d'un rang pour une action, dans l'ordre de `OldRank`.
fn row(action: Action) -> [bool; 5] {
    [
        Rank::Owner,
        Rank::Officer,
        Rank::Friend,
        Rank::Neutral,
        Rank::Hostile,
    ]
    .map(|rank| rank.allows(action))
}

#[test]
fn access_huts_is_a_friend_bit() {
    // `:193` dans le bloc `FRIEND`.
    assert_eq!(row(Action::AccessHuts), [true, true, true, false, false]);
}

#[test]
fn place_huts_is_an_officer_bit() {
    // `:180` dans le bloc `OFFICER`.
    assert_eq!(row(Action::PlaceHuts), [true, true, false, false, false]);
}

#[test]
fn break_huts_is_an_officer_bit() {
    // `:181`.
    assert_eq!(row(Action::BreakHuts), [true, true, false, false, false]);
}

#[test]
fn edit_permissions_is_the_owners_alone() {
    // `:176` : seul le bloc `OWNER` l'ajoute, et les officiers n'y ont pas droit —
    // c'est toute la différence entre « gérer » et « changer les droits ».
    assert_eq!(row(Action::EditPermissions), [true, false, false, false, false]);
}

#[test]
fn manage_huts_is_an_officer_bit() {
    // `:182`.
    assert_eq!(row(Action::ManageHuts), [true, true, false, false, false]);
}

#[test]
fn receive_messages_is_an_officer_bit() {
    // `:183`.
    assert_eq!(row(Action::ReceiveMessages), [true, true, false, false, false]);
}

#[test]
fn use_scan_tool_is_a_friend_bit() {
    // `:194`.
    assert_eq!(row(Action::UseScanTool), [true, true, true, false, false]);
}

#[test]
fn place_blocks_is_an_officer_bit() {
    // `:184`.
    assert_eq!(row(Action::PlaceBlocks), [true, true, false, false, false]);
}

#[test]
fn break_blocks_is_an_officer_bit() {
    // `:185`.
    assert_eq!(row(Action::BreakBlocks), [true, true, false, false, false]);
}

#[test]
fn toss_item_is_a_friend_bit() {
    // `:195`.
    assert_eq!(row(Action::TossItem), [true, true, true, false, false]);
}

#[test]
fn pickup_item_is_a_friend_bit() {
    // `:196`.
    assert_eq!(row(Action::PickupItem), [true, true, true, false, false]);
}

#[test]
fn fill_bucket_is_an_officer_bit_not_a_friend_one() {
    // `:186` — le piège de la tranche : `FILL_BUCKET` est dans le bloc `OFFICER`, donc
    // un ami ne remplit pas un seau dans sa propre colonie.
    assert_eq!(row(Action::FillBucket), [true, true, false, false, false]);
}

#[test]
fn open_container_is_an_officer_bit() {
    // `:187`.
    assert_eq!(row(Action::OpenContainer), [true, true, false, false, false]);
}

#[test]
fn right_click_block_is_a_friend_bit() {
    // `:197`.
    assert_eq!(row(Action::RightClickBlock), [true, true, true, false, false]);
}

#[test]
fn right_click_entity_is_a_friend_bit() {
    // `:198`.
    assert_eq!(row(Action::RightClickEntity), [true, true, true, false, false]);
}

#[test]
fn throw_potion_is_a_friend_bit() {
    // `:199`.
    assert_eq!(row(Action::ThrowPotion), [true, true, true, false, false]);
}

#[test]
fn shoot_arrow_is_a_friend_bit() {
    // `:200`.
    assert_eq!(row(Action::ShootArrow), [true, true, true, false, false]);
}

#[test]
fn attack_citizen_is_a_friend_bit() {
    // `:201`.
    assert_eq!(row(Action::AttackCitizen), [true, true, true, false, false]);
}

#[test]
fn attack_entity_is_a_friend_bit() {
    // `:202`.
    assert_eq!(row(Action::AttackEntity), [true, true, true, false, false]);
}

#[test]
fn teleport_to_colony_is_a_friend_bit() {
    // `:203`.
    assert_eq!(row(Action::TeleportToColony), [true, true, true, false, false]);
}

#[test]
fn explode_is_carried_by_no_stock_rank() {
    // Aucun `addPermission(EXPLODE)` dans `:173-219` : le bit existe (`Action.java:35`)
    // et la table par défaut le laisse éteint pour les cinq rangs. Il n'est pas dans le
    // drapeau d'abandon non plus (`Permissions.java:76`).
    assert_eq!(row(Action::Explode), [false, false, false, false, false]);
}

#[test]
fn rally_guards_is_an_officer_bit() {
    // `:188`.
    assert_eq!(row(Action::RallyGuards), [true, true, false, false, false]);
}

#[test]
fn hurt_citizen_is_the_hostiles_alone() {
    // `:211`, dans le bloc `HOSTILE` qui casse (`:215`) : les quatre autres rangs ne
    // l'ont pas, même par héritage.
    assert_eq!(row(Action::HurtCitizen), [false, false, false, false, true]);
}

#[test]
fn hurt_visitor_is_the_hostiles_alone() {
    // `:212`.
    assert_eq!(row(Action::HurtVisitor), [false, false, false, false, true]);
}

#[test]
fn map_border_is_the_one_bit_every_rank_carries() {
    // `:177`, `:189`, `:205`, `:208`, `:213` : cinq ajouts, cinq rangs.
    assert_eq!(row(Action::MapBorder), [true, true, true, true, true]);
}

#[test]
fn map_deaths_is_an_officer_bit() {
    // `:178` (propriétaire) et `:189` (officier) ; pas dans `FRIEND`.
    assert_eq!(row(Action::MapDeaths), [true, true, false, false, false]);
}

#[test]
fn access_toggleables_is_a_neutral_bit_and_not_a_hostile_one() {
    // `:204` (ami), `:207` (neutre) ; le bloc `HOSTILE` ne l'a pas (`:210-215`). C'est
    // le seul geste qu'un inconnu peut faire dans une colonie.
    assert_eq!(row(Action::AccessToggleables), [true, true, true, true, false]);
}

#[test]
fn the_whole_table_has_the_five_expected_rows_and_the_ladder_is_cumulative() {
    // La vue d'ensemble : par rang, le nombre d'actions distinctes portées, relevé dans
    // `:173-219`. `MAP_BORDER` est ajouté dans les cinq blocs (`:177`, `:189`, `:205`,
    // `:208`, `:213`) et ne compte donc qu'une fois par rang.
    let count = |rank: Rank| {
        crate::permissions_api::ACTIONS
            .iter()
            .filter(|action| rank.allows(**action))
            .count()
    };
    assert_eq!(count(Rank::Hostile), 3, "HURT_CITIZEN, HURT_VISITOR, MAP_BORDER");
    assert_eq!(count(Rank::Neutral), 2, "ACCESS_TOGGLEABLES, MAP_BORDER");
    assert_eq!(count(Rank::Friend), 13, "les 13 du bloc FRIEND, MAP_BORDER compris");
    assert_eq!(count(Rank::Officer), 23, "les 11 du bloc OFFICER plus les 13 de FRIEND, moins MAP_BORDER");
    assert_eq!(count(Rank::Owner), 24, "les 3 du bloc OWNER plus les 23 d'OFFICER, moins MAP_BORDER et MAP_DEATHS");
    // La chute est cumulative : chaque rang porte tout le rang du dessous.
    for pair in [
        (Rank::Owner, Rank::Officer),
        (Rank::Officer, Rank::Friend),
        (Rank::Friend, Rank::Neutral),
    ] {
        let (above, below) = pair;
        for action in crate::permissions_api::ACTIONS {
            if below.allows(action) {
                assert!(above.allows(action), "{above:?} should inherit {action:?}");
            }
        }
    }
}
