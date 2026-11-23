//! Les tests du PvP de colonie : le crochet de table, le livre des attaquants, et
//! les trois portes.
//!
//! Chaque attente cite la ligne Java qui la tranche. Les tests qui décrivent un
//! **défaut** du Java (l'entrée qui reste après une défense, le garde jeté en
//! silence) le disent dans leur nom, pour qu'on ne les lise pas comme une envie du
//! port.

use std::collections::BTreeMap;

use super::*;
use crate::ai::facts::Pos;
use crate::colony::{Action, Colony, Rank};
use crate::colony_world::Claim;
use crate::entity_ai::threat::{EntityId, Moment, Target, ThreatTable};
use crate::game_events::attacking_player::{
    GuardState, Refusal as PvpRefusal, Settlement,
};

const PLAYER: u128 = 0x0102_0304_0506_0708_090a_0b0c_0d0e_0f10;
const OTHER_PLAYER: u128 = 0x1112_1314_1516_1718_191a_1b1c_1d1e_1f20;
const GUARD: EntityId = EntityId(41);
const SECOND_GUARD: EntityId = EntityId(42);
const READER: EntityId = EntityId(7);

/// Une colonie dont `founder` est le propriétaire, au centre du monde.
fn colony(id: i32, founder: u128) -> Colony {
    Colony::new(id, "colony", "minecraft:overworld", [0, 64, 0], founder)
}

/// La colonie attaquée : propriétaire `OTHER_PLAYER`, qui marque `PLAYER` hostile.
///
/// C'est la première clause de `AttackingPlayer.java:63-66` — la seule qui répond
/// `true` sans comparer de niveau de raid.
fn attacked(id: i32) -> Colony {
    let mut colony = colony(id, OTHER_PLAYER);
    colony.members.set(PLAYER, Rank::Hostile);
    colony
}

/// La colonie du garde : propriétaire `PLAYER`.
fn guards_home(id: i32) -> Colony {
    colony(id, PLAYER)
}

/// Le livre de chunks qu'un test donne à `refresh_list` : `isCoordInColony` réduit à
/// ce que le port en demande, `owner_at(dimension, pos) == Some(colony.id)`.
struct Claims(BTreeMap<[i32; 3], i32>);

impl Claims {
    fn new(entries: &[([i32; 3], i32)]) -> Claims {
        Claims(entries.iter().copied().collect())
    }

    fn empty() -> Claims {
        Claims(BTreeMap::new())
    }
}

impl Claim for Claims {
    fn owner_at(&self, _dimension: &str, at: [i32; 3]) -> Option<i32> {
        self.0.get(&at).copied()
    }
}

// ---------------------------------------------------------------------------
// IThreatTableEntity — le crochet et son refus nommé
// ---------------------------------------------------------------------------

/// `EntityCitizen.java:136` — un citoyen implémente l'interface.
#[test]
fn a_citizen_holds_a_table() {
    assert!(Subject::Citizen.holds_a_table());
    assert!(Holder::new(Subject::Citizen, READER).is_ok());
}

/// `AbstractEntityMinecoloniesMonster.java:46` — un monstre du mod aussi, raiders
/// compris (ils en descendent).
#[test]
fn a_monster_holds_a_table() {
    assert!(Subject::Monster.holds_a_table());
    assert!(Holder::new(Subject::Monster, READER).is_ok());
}

/// `ThreatTable.java:194` — `instanceof` répond non pour un joueur, donc il n'y a pas
/// de table à lire.
#[test]
fn a_player_has_no_table() {
    assert!(!Subject::Player.holds_a_table());
    assert_eq!(
        Holder::new(Subject::Player, READER),
        Err(NoTable::NotACarrier {
            id: READER,
            subject: Subject::Player
        })
    );
}

/// Ni pour une vache : la liste des porteurs est fermée aux deux classes qui font
/// `new ThreatTable<>(this)`.
#[test]
fn anything_else_has_no_table() {
    assert!(!Subject::Other.holds_a_table());
    assert_eq!(
        Holder::new(Subject::Other, READER),
        Err(NoTable::NotACarrier {
            id: READER,
            subject: Subject::Other
        })
    );
}

/// Une cible qui n'est pas porteuse de table — ici un joueur — est refusée, et le
/// refus nomme la sorte : `instanceof IThreatTableEntity` a répondu non (`:194`).
#[test]
fn the_registration_refuses_a_target_without_a_table() {
    let moment = Moment::new(Pos::new(1, 64, 1), 100);
    let target = Target {
        id: EntityId(9),
        pos: Pos::new(2, 64, 2),
        threat: 11,
        last_seen: 100,
        alive: true,
        registers_owner: true,
        purged: 0,
    };
    assert_eq!(
        register_owner(Subject::Player, None, READER, &moment, &target),
        Err(NoTable::NotACarrier {
            id: EntityId(9),
            subject: Subject::Player
        })
    );
}

/// `:194` — la seconde moitié de la condition : `threatList.isEmpty()`. Une cible qui
/// n'a pas demandé l'inscription n'est pas inscrite.
#[test]
fn the_registration_is_refused_when_the_read_did_not_ask() {
    let moment = Moment::new(Pos::new(1, 64, 1), 100);
    let mut holder = Holder::new(Subject::Monster, EntityId(9)).expect("a monster holds a table");
    let mut target = Target {
        id: EntityId(9),
        pos: Pos::new(2, 64, 2),
        threat: 11,
        last_seen: 100,
        alive: true,
        registers_owner: false,
        purged: 0,
    };
    assert_eq!(
        register_owner(Subject::Monster, Some(&mut holder), READER, &moment, &target),
        Err(NoTable::NotRequested { id: EntityId(9) })
    );
    assert!(holder.threat_table().is_empty(), "nothing was written");

    // Et le contraire : demandé, la même inscription passe.
    target.registers_owner = true;
    assert_eq!(
        register_owner(Subject::Monster, Some(&mut holder), READER, &moment, &target),
        Ok(())
    );
}

/// La troisième porte : la table de la cible doit être vide **au moment de l'écriture**,
/// c'est la précondition de `:194` constatée de l'autre côté.
#[test]
fn the_registration_requires_an_empty_target_table() {
    let moment = Moment::new(Pos::new(1, 64, 1), 100);
    let mut holder = Holder::new(Subject::Citizen, EntityId(9)).expect("a citizen holds a table");
    // Quelqu'un d'autre occupe déjà la table.
    holder
        .threat_table_mut()
        .add_threat(
            &crate::entity_ai::threat::Hit::new(EntityId(5), Pos::new(0, 64, 0), 4),
            &moment,
        )
        .expect("a plain hit is never refused");
    let target = Target {
        id: EntityId(9),
        pos: Pos::new(2, 64, 2),
        threat: 11,
        last_seen: 100,
        alive: true,
        registers_owner: true,
        purged: 0,
    };
    assert_eq!(
        register_owner(Subject::Citizen, Some(&mut holder), READER, &moment, &target),
        Err(NoTable::NotEmpty { id: EntityId(9) })
    );
}

/// `:196` en entier : `addThreat(owner, 0)` **crée** l'entrée, et elle n'est pas à
/// zéro pour autant — `ThreatTableEntry.addThreat` sort tôt sur zéro (`:38-41`), donc
/// seuls les deux cadeaux de `:86-87` comptent : 10 de base, 7 de distance (même
/// position), 0 de blessure (pleine vie). Dix-sept, pas zéro.
#[test]
fn the_registration_enrols_the_reader_with_the_gifts_not_with_zero() {
    let moment = Moment::new(Pos::new(1, 64, 1), 100);
    let mut holder = Holder::new(Subject::Citizen, EntityId(9)).expect("a citizen holds a table");
    let target = Target {
        id: EntityId(9),
        pos: Pos::new(2, 64, 2),
        threat: 11,
        last_seen: 100,
        alive: true,
        registers_owner: true,
        purged: 0,
    };
    assert_eq!(
        register_owner(Subject::Citizen, Some(&mut holder), READER, &moment, &target),
        Ok(())
    );
    assert_eq!(
        holder.threat_table().threat_of(READER),
        Some(10 + 7),
        "10 de base (ThreatTableEntry.java:15) et 7 de distance (:86), 0 de blessure (:87)"
    );
}

// ---------------------------------------------------------------------------
// Le livre des attaquants — Colony.java:1737-1768
// ---------------------------------------------------------------------------

/// `:1739-1742` — `if (player == null) return;`.
#[test]
fn a_guard_cannot_be_attributed_without_a_player() {
    let mut book = AttackingPlayers::new();
    assert_eq!(
        book.add_guard_to_attackers(GUARD, None, &[PLAYER]),
        Err(Refusal::NoPlayer)
    );
    assert!(book.is_empty());
}

/// `:1758` — hors de `visitingPlayers`, Java **jette le garde en silence**. Le port
/// nomme le silence.
#[test]
fn a_guard_of_a_player_who_is_not_visiting_is_dropped_silently() {
    let mut book = AttackingPlayers::new();
    assert_eq!(
        book.add_guard_to_attackers(GUARD, Some(PLAYER), &[OTHER_PLAYER]),
        Err(Refusal::NotVisiting { player: PLAYER })
    );
    assert!(book.is_empty(), "aucune entree, aucun message");
}

/// `:1760-1766` — un visiteur ouvre son dossier et `COLONY_ATTACK_START_MESSAGE` part.
#[test]
fn a_visiting_player_opens_a_file_and_announces_the_attack() {
    let mut book = AttackingPlayers::new();
    assert_eq!(
        book.add_guard_to_attackers(GUARD, Some(PLAYER), &[PLAYER]),
        Ok(Some(Notice::AttackStart { player: PLAYER }))
    );
    assert_eq!(book.len(), 1);
    assert_eq!(
        book.find(PLAYER).map(|entry| entry.guards()),
        Some([GUARD].as_slice())
    );
    assert_eq!(
        Notice::AttackStart { player: PLAYER }.key(),
        ATTACK_START_MESSAGE
    );
}

/// `:1746-1752` — un second garde du même joueur allonge le groupe, et le message
/// porte la **nouvelle** taille.
#[test]
fn a_second_guard_announces_the_group_size() {
    let mut book = AttackingPlayers::new();
    book.add_guard_to_attackers(GUARD, Some(PLAYER), &[PLAYER])
        .expect("the first guard opens the file");
    assert_eq!(
        book.add_guard_to_attackers(SECOND_GUARD, Some(PLAYER), &[PLAYER]),
        Ok(Some(Notice::GuardGroupSize {
            player: PLAYER,
            guards: 2
        }))
    );
    assert_eq!(
        Notice::GuardGroupSize {
            player: PLAYER,
            guards: 2
        }
        .key(),
        GUARD_GROUP_SIZE_MESSAGE
    );
}

/// `:1749` — `addGuard` a répondu `false` : rien n'est ajouté et **rien n'est dit**,
/// donc `Ok(None)` et pas un message de taille.
#[test]
fn the_same_guard_twice_adds_nothing_and_says_nothing() {
    let mut book = AttackingPlayers::new();
    book.add_guard_to_attackers(GUARD, Some(PLAYER), &[PLAYER])
        .expect("the first guard opens the file");
    assert_eq!(
        book.add_guard_to_attackers(GUARD, Some(PLAYER), &[PLAYER]),
        Ok(None)
    );
    assert_eq!(
        book.find(PLAYER).map(|entry| entry.guards().len()),
        Some(1),
        "AttackingPlayer.java:90 refuse le doublon"
    );
}

/// `:135-153` — deux dossiers du même joueur sont égaux quels que soient leurs gardes,
/// et c'est ce qui permet à `:670` de trouver l'entrée par le joueur.
#[test]
fn a_file_is_found_by_its_player_only() {
    let mut book = AttackingPlayers::new();
    book.add_guard_to_attackers(GUARD, Some(PLAYER), &[PLAYER])
        .expect("the guard opens the file");
    assert!(book.find(PLAYER).is_some());
    assert!(book.find(OTHER_PLAYER).is_none());
}

/// `:1775-1778` — `isColonyUnderAttack()` est `!attackingPlayers.isEmpty()`.
#[test]
fn a_colony_with_no_file_is_not_under_attack() {
    assert!(!AttackingPlayers::new().is_colony_under_attack());
}

// ---------------------------------------------------------------------------
// isValidAttackingPlayer / isValidAttackingGuard — Colony.java:1699-1726
// ---------------------------------------------------------------------------

/// `:1701-1704` — plus d'une heure sans contact, la colonie ne peut pas être attaquée,
/// et la réponse ne dépend même pas du livre.
#[test]
fn an_away_colony_cannot_be_attacked() {
    let book = AttackingPlayers::new();
    let target = attacked(1);
    let settlement = Settlement::new(&target, 10);
    assert_eq!(
        book.is_valid_attacking_player(PLAYER, 2, &[], &settlement),
        Err(Refusal::Away)
    );
    assert_eq!(
        is_valid_attacking_guard(2, None, &settlement),
        Err(Refusal::Away)
    );
}

/// La borne exacte : `> 1`, donc une heure pile n'est pas « absent ».
#[test]
fn the_away_threshold_is_strictly_above_one_hour() {
    assert!(!is_away(0));
    assert!(!is_away(1));
    assert!(is_away(2));
    assert_eq!(AWAY_LIMIT.v(), 1);
}

/// `:1713` — sans dossier, `false`. Le port dit *pourquoi*.
#[test]
fn a_player_who_never_engaged_a_guard_is_not_attacking() {
    let book = AttackingPlayers::new();
    let target = attacked(1);
    let settlement = Settlement::new(&target, 10);
    assert_eq!(
        book.is_valid_attacking_player(PLAYER, 0, &[], &settlement),
        Err(Refusal::NotAttacking { player: PLAYER })
    );
}

/// `:1707-1711` — le dossier existe, et le jugement est celui du **premier** garde :
/// ici la colonie attaquée marque le propriétaire du garde hostile, donc la première
/// clause de `AttackingPlayer.java:63-66` répond oui sans lire de niveau de raid.
#[test]
fn a_player_whose_first_guard_belongs_to_a_hostile_owner_is_attacking() {
    let mut book = AttackingPlayers::new();
    book.add_guard_to_attackers(GUARD, Some(PLAYER), &[PLAYER])
        .expect("the guard opens the file");

    let target = attacked(1);
    let guard_home = guards_home(2);
    let target_settlement = Settlement::new(&target, 10);
    let guard_settlement = Settlement::new(&guard_home, 999);
    let observed = [(GUARD, Some(guard_settlement))];

    assert_eq!(
        book.is_valid_attacking_player(PLAYER, 0, &observed, &target_settlement),
        Ok(()),
        "999 contre 10 : la premiere clause de :63-66 ne compare aucun niveau de raid"
    );
}

/// `:1722-1726` et `:1729` — un garde d'une autre colonie, jugé sans le livre.
#[test]
fn a_foreign_guard_is_validated_without_the_book() {
    let target = attacked(1);
    let guard_home = guards_home(2);
    let target_settlement = Settlement::new(&target, 10);
    let guard_settlement = Settlement::new(&guard_home, 3);
    assert_eq!(
        is_valid_attacking_guard(0, Some(&guard_settlement), &target_settlement),
        Ok(())
    );
}

/// `:1722-1726` avec `getColonyOrRegister()` nul : le refus vient de
/// `AttackingPlayer.java:57-61`, et il est imbriqué, pas aplati.
#[test]
fn a_guard_without_a_colony_cannot_attack() {
    let target = attacked(1);
    let settlement = Settlement::new(&target, 10);
    assert_eq!(
        is_valid_attacking_guard(0, None, &settlement),
        Err(Refusal::Attack(PvpRefusal::GuardWithoutColony))
    );
    assert_eq!(
        Refusal::Attack(PvpRefusal::GuardWithoutColony).name(),
        "pvp.refusal.no_colony",
        "le nom est celui du module qui porte la regle"
    );
}

// ---------------------------------------------------------------------------
// updateAttackingPlayers — Colony.java:660-685
// ---------------------------------------------------------------------------

/// `:662-672` — un visiteur qui n'est plus abonné quitte la liste **et** son dossier
/// est retiré. Le port ne touche pas à la liste des visiteurs : il rend l'identifiant.
#[test]
fn a_departing_visitor_loses_his_file() {
    let mut book = AttackingPlayers::new();
    book.add_guard_to_attackers(GUARD, Some(PLAYER), &[PLAYER])
        .expect("the guard opens the file");

    let colony = guards_home(1);
    let sweep = book
        .update_attacking_players(&[PLAYER], &[], &[], &colony, &Claims::empty())
        .expect("no guard is observed, and none is refreshed");

    assert_eq!(sweep.visitors_to_remove, vec![PLAYER]);
    assert!(book.is_empty(), ":670 retire le dossier");
    assert!(!book.is_colony_under_attack());
    assert!(sweep.defended.is_empty(), "un partant ne recoit pas de message");
}

/// `:674-684` — un garde mort vide la liste, la colonie envoie
/// `COLONY_DEFENDED_SUCCESS_MESSAGE`, **et l'entrée reste**. C'est le défaut du Java :
/// `isColonyUnderAttack` continue de répondre vrai jusqu'au départ du visiteur.
#[test]
fn a_defended_colony_stays_under_attack_until_the_player_leaves() {
    let mut book = AttackingPlayers::new();
    book.add_guard_to_attackers(GUARD, Some(PLAYER), &[PLAYER])
        .expect("the guard opens the file");

    let colony = guards_home(1);
    let observed = [GuardState::dead(GUARD, [1, 64, 1])];
    let sweep = book
        .update_attacking_players(&[PLAYER], &[PLAYER], &observed, &colony, &Claims::empty())
        .expect("the guard is described");

    assert_eq!(sweep.defended, vec![PLAYER]);
    assert_eq!(sweep.removed_guards, vec![(PLAYER, vec![GUARD])]);
    assert_eq!(
        sweep.notices(),
        vec![Notice::Defended { player: PLAYER }]
    );
    assert_eq!(
        book.find(PLAYER).map(|entry| entry.guards().len()),
        Some(0)
    );
    assert!(
        book.is_colony_under_attack(),
        ":674-684 ne retire pas l'entree vide ; seul :670 le fait"
    );

    // Le départ du visiteur, lui, la retire.
    let after = book
        .update_attacking_players(&[PLAYER], &[], &observed, &colony, &Claims::empty())
        .expect("the guard is described");
    assert_eq!(after.visitors_to_remove, vec![PLAYER]);
    assert!(!book.is_colony_under_attack());
}

/// `:131` — un garde sorti de la colonie est retiré comme un garde mort.
#[test]
fn a_guard_that_left_the_colony_is_released() {
    let mut book = AttackingPlayers::new();
    book.add_guard_to_attackers(GUARD, Some(PLAYER), &[PLAYER])
        .expect("the guard opens the file");

    let colony = guards_home(1);
    let observed = [GuardState::living(GUARD, [500, 64, 500])];
    let sweep = book
        .update_attacking_players(
            &[PLAYER],
            &[PLAYER],
            &observed,
            &colony,
            &Claims::new(&[([1, 64, 1], 1)]),
        )
        .expect("the guard is described");

    assert_eq!(sweep.defended, vec![PLAYER]);
    assert_eq!(sweep.removed_guards, vec![(PLAYER, vec![GUARD])]);
}

/// Un garde qui reste debout dans la colonie ne bouge pas, et rien n'est annoncé.
#[test]
fn a_guard_still_standing_in_the_colony_stays() {
    let mut book = AttackingPlayers::new();
    book.add_guard_to_attackers(GUARD, Some(PLAYER), &[PLAYER])
        .expect("the guard opens the file");

    let colony = guards_home(1);
    let observed = [GuardState::living(GUARD, [1, 64, 1])];
    let sweep = book
        .update_attacking_players(
            &[PLAYER],
            &[PLAYER],
            &observed,
            &colony,
            &Claims::new(&[([1, 64, 1], 1)]),
        )
        .expect("the guard is described");

    assert!(sweep.is_empty(), "rien a annoncer, rien a retirer");
    assert_eq!(
        book.find(PLAYER).map(|entry| entry.guards()),
        Some([GUARD].as_slice())
    );
}

/// Un garde que l'appelant ne décrit pas refuse le tour **entier** : le livre est
/// laissé intact plutôt qu'à moitié rafraîchi. Java ne peut pas atteindre ce cas (une
/// entité répond toujours), le port le refuse (`pvp.refusal.unobserved`).
#[test]
fn an_unobserved_guard_leaves_the_book_untouched() {
    let mut book = AttackingPlayers::new();
    book.add_guard_to_attackers(GUARD, Some(PLAYER), &[PLAYER])
        .expect("the guard opens the file");

    let colony = guards_home(1);
    let refusal = book
        .update_attacking_players(&[PLAYER], &[PLAYER], &[], &colony, &Claims::empty())
        .expect_err("no observation for the guard");

    assert_eq!(
        refusal,
        Refusal::Attack(PvpRefusal::GuardNotObserved { guard: GUARD })
    );
    assert_eq!(
        book.find(PLAYER).map(|entry| entry.guards()),
        Some([GUARD].as_slice()),
        "tout ou rien"
    );
}

/// `:674` — un dossier déjà vide n'est pas rafraîchi, donc pas de second message de
/// défense. C'est ce qui empêche `Defended` de partir à chaque tick.
#[test]
fn an_already_empty_file_is_not_announced_again() {
    let mut book = AttackingPlayers::new();
    book.add_guard_to_attackers(GUARD, Some(PLAYER), &[PLAYER])
        .expect("the guard opens the file");
    let colony = guards_home(1);
    let observed = [GuardState::dead(GUARD, [1, 64, 1])];
    book.update_attacking_players(&[PLAYER], &[PLAYER], &observed, &colony, &Claims::empty())
        .expect("the guard is described");

    let again = book
        .update_attacking_players(&[PLAYER], &[PLAYER], &observed, &colony, &Claims::empty())
        .expect("the empty file is not refreshed");
    assert!(again.defended.is_empty());
    assert!(again.removed_guards.is_empty());
}

// ---------------------------------------------------------------------------
// La protection de colonie, et la porte PvP — ColonyPermissionEventHandler
// ---------------------------------------------------------------------------

/// `:468` — protection désactivée : l'événement n'est pas touché.
#[test]
fn a_colony_without_protection_lets_everything_through() {
    let facts = ProtectionFacts::open();
    assert_eq!(
        protection(&facts, Action::PlaceBlocks),
        Protection::ProtectionOff
    );
}

/// `:469` — hors de la colonie, la protection ne s'applique pas.
#[test]
fn outside_the_colony_the_protection_does_not_apply() {
    let facts = ProtectionFacts {
        protection_enabled: true,
        inside_colony: false,
        ..ProtectionFacts::open()
    };
    assert_eq!(
        protection(&facts, Action::PlaceBlocks),
        Protection::OutsideColony
    );
}

/// `:470` — avec la permission, rien n'est annulé.
#[test]
fn a_permitted_player_is_not_stopped() {
    let facts = ProtectionFacts {
        protection_enabled: true,
        inside_colony: true,
        ..ProtectionFacts::open()
    };
    assert_eq!(
        protection(&facts, Action::PlaceBlocks),
        Protection::Permitted
    );
}

/// `:471` — le mode PvP côté serveur rouvre l'événement pour un attaquant valide, et
/// c'est la **seule** façon de ne pas annuler sans permission.
#[test]
fn the_pvp_mode_reopens_a_refused_action_for_a_valid_attacker() {
    let facts = ProtectionFacts {
        protection_enabled: true,
        inside_colony: true,
        has_permission: false,
        pvp_mode: true,
        server_side: true,
        valid_attacking_player: true,
    };
    let answer = protection(&facts, Action::PlaceBlocks);
    assert_eq!(answer, Protection::OverriddenByPvp);
    assert!(answer.allows());
}

/// La porte PvP ne s'ouvre pas à moitié : hors mode PvP, ou côté client, ou sans
/// attaque valide, l'événement est annulé et la réponse porte l'action.
#[test]
fn the_pvp_door_needs_all_three_conditions() {
    let base = ProtectionFacts {
        protection_enabled: true,
        inside_colony: true,
        has_permission: false,
        pvp_mode: true,
        server_side: true,
        valid_attacking_player: true,
    };

    let no_mode = ProtectionFacts {
        pvp_mode: false,
        ..base
    };
    assert_eq!(
        protection(&no_mode, Action::PlaceBlocks),
        Protection::Cancelled {
            action: Action::PlaceBlocks
        }
    );

    let client = ProtectionFacts {
        server_side: false,
        ..base
    };
    assert_eq!(
        protection(&client, Action::PlaceBlocks),
        Protection::Cancelled {
            action: Action::PlaceBlocks
        }
    );

    let not_attacking = ProtectionFacts {
        valid_attacking_player: false,
        ..base
    };
    assert_eq!(
        protection(&not_attacking, Action::PlaceBlocks),
        Protection::Cancelled {
            action: Action::PlaceBlocks
        }
    );
}

// ---------------------------------------------------------------------------
// isAttackableTarget — les deux booléens de PvP
// ---------------------------------------------------------------------------

/// `:813` — un monstre de la liste de la colonie est attaquable sans autre question.
#[test]
fn a_listed_monster_is_attackable() {
    let subject = AttackSubject {
        monster_on_list: true,
        ..AttackSubject::nobody()
    };
    assert!(guard_attackable(&subject));
}

/// `:818-822` — sauf si la hutte du garde l'a retiré de sa propre liste.
#[test]
fn a_monster_struck_off_the_huts_list_is_not_attackable() {
    let subject = AttackSubject {
        monster_on_list: true,
        listed_out: true,
        ..AttackSubject::nobody()
    };
    assert!(!guard_attackable(&subject), "AbstractEntityAIGuard.java:818-822");
}

/// `:834` — un joueur de rang hostile est attaquable même sans attaque valide.
#[test]
fn a_hostile_ranked_player_is_attackable() {
    let subject = AttackSubject {
        rank: Some(Rank::Hostile),
        ..AttackSubject::nobody()
    };
    assert!(subject.hostile_player());
    assert!(guard_attackable(&subject));
}

/// `:834` — et un joueur neutre ne l'est pas.
#[test]
fn a_neutral_player_is_not_attackable() {
    let subject = AttackSubject {
        rank: Some(Rank::Neutral),
        ..AttackSubject::nobody()
    };
    assert!(!subject.hostile_player());
    assert!(!guard_attackable(&subject));
}

/// `:834` — la seconde moitié : un joueur neutre qui mène une attaque valide **est**
/// attaquable. C'est le chemin normal du PvP sans rang hostile.
#[test]
fn a_neutral_player_who_attacks_is_attackable() {
    let subject = AttackSubject {
        rank: Some(Rank::Neutral),
        valid_attacking_player: true,
        ..AttackSubject::nobody()
    };
    assert!(subject.hostile_player());
    assert!(guard_attackable(&subject));
}

/// `:834` — le rang n'est lu que pour un joueur : sans `rank`, la question est fausse
/// même si `valid_attacking_player` traîne à vrai.
#[test]
fn the_rank_question_is_only_asked_of_a_player() {
    let subject = AttackSubject {
        rank: None,
        valid_attacking_player: true,
        ..AttackSubject::nobody()
    };
    assert!(!subject.hostile_player());
}

/// `:840-841` — un citoyen d'une autre colonie qui attaque la colonie est attaquable.
#[test]
fn a_foreign_citizen_attacking_the_colony_is_attackable() {
    let subject = AttackSubject {
        foreign_citizen: true,
        valid_attacking_guard: true,
        ..AttackSubject::nobody()
    };
    assert!(subject.foreign_attacker());
    assert!(guard_attackable(&subject));
}

/// `:840` — `getColonyId() != colony.getID()` : un citoyen de la même colonie n'est
/// jamais une cible, même avec `valid_attacking_guard` à vrai.
#[test]
fn a_citizen_of_the_same_colony_is_never_a_target() {
    let subject = AttackSubject {
        foreign_citizen: false,
        valid_attacking_guard: true,
        ..AttackSubject::nobody()
    };
    assert!(!subject.foreign_attacker());
    assert!(!guard_attackable(&subject));
}

// ---------------------------------------------------------------------------
// checkIfValidDamageSource — EntityCitizen.java:1303-1344
// ---------------------------------------------------------------------------

/// Une base de coup serveur : deux points, pas de permission, pas de raid.
fn server_hit() -> PlayerHit {
    PlayerHit {
        server_player: true,
        raided: false,
        damage: 2.0,
        has_hurt_citizen: false,
        guard_job: false,
        guard_building: false,
        followed_by_guard: false,
        client_colony_known: true,
    }
}

/// `:1324` — pendant un raid, aucun coup de joueur n'est valide, **même** avec la
/// permission : le test du raid passe avant celui de la permission.
#[test]
fn a_player_cannot_hurt_a_citizen_during_a_raid() {
    let hit = PlayerHit {
        raided: true,
        has_hurt_citizen: true,
        ..server_hit()
    };
    assert_eq!(
        citizen_takes_player_damage(&hit),
        DamageAnswer::Refused(DamageRefusal::Raided)
    );
}

/// `:1329` — `damage > 1` sans `HURT_CITIZEN` : refusé.
#[test]
fn a_big_blow_without_the_permission_is_refused() {
    assert_eq!(
        citizen_takes_player_damage(&server_hit()),
        DamageAnswer::Refused(DamageRefusal::NoHurtCitizenPermission { damage: 2.0 })
    );
}

/// `:1329` — avec la permission, le même coup passe.
#[test]
fn a_big_blow_with_the_permission_is_taken() {
    let hit = PlayerHit {
        has_hurt_citizen: true,
        ..server_hit()
    };
    assert_eq!(citizen_takes_player_damage(&hit), DamageAnswer::Taken);
}

/// `:1330` — `damage > 1` : un coup d'un point ou moins passe toujours, même sans
/// permission.
#[test]
fn a_one_point_blow_never_needs_the_permission() {
    let hit = PlayerHit {
        damage: 1.0,
        ..server_hit()
    };
    assert_eq!(citizen_takes_player_damage(&hit), DamageAnswer::Taken);
}

/// `:1334` puis `IGuardBuilding.java:31-34` — un garde ne prend pas de dégât du joueur
/// qu'il suit, même avec les deux premières portes ouvertes.
#[test]
fn a_guard_does_not_take_damage_from_the_player_he_follows() {
    let hit = PlayerHit {
        has_hurt_citizen: true,
        guard_job: true,
        guard_building: true,
        followed_by_guard: true,
        ..server_hit()
    };
    assert_eq!(
        citizen_takes_player_damage(&hit),
        DamageAnswer::Refused(DamageRefusal::GuardFollowsAttacker)
    );
}

/// `IGuardBuilding.java:27-30` — hors d'une hutte de garde, la question ne se pose
/// pas : le coup passe.
#[test]
fn a_guard_in_another_hut_takes_the_blow() {
    let hit = PlayerHit {
        has_hurt_citizen: true,
        guard_job: true,
        guard_building: false,
        followed_by_guard: true,
        ..server_hit()
    };
    assert_eq!(citizen_takes_player_damage(&hit), DamageAnswer::Taken);
}

/// `:1336` — côté client, une colonie inconnue laisse passer le coup.
#[test]
fn a_client_with_an_unknown_colony_lets_the_blow_through() {
    let hit = PlayerHit {
        server_player: false,
        client_colony_known: false,
        ..server_hit()
    };
    assert_eq!(citizen_takes_player_damage(&hit), DamageAnswer::Taken);
}

/// `:1336` — côté client, colonie connue et pas de permission : refusé.
#[test]
fn a_client_with_a_known_colony_needs_the_permission() {
    let hit = PlayerHit {
        server_player: false,
        ..server_hit()
    };
    assert_eq!(
        citizen_takes_player_damage(&hit),
        DamageAnswer::Refused(DamageRefusal::ClientColonyUnknown)
    );
}

/// `:1310-1313` — un citoyen ne frappe pas les siens.
#[test]
fn a_citizen_of_the_same_colony_cannot_be_hurt() {
    assert_eq!(
        citizen_versus_citizen(true, true, true, Some(PLAYER)),
        CitizenOnCitizen::SameColony
    );
}

/// `:1315-1319` — en PvP, la colonie frappée inscrit le propriétaire de l'attaquant au
/// rang hostile. C'est une écriture, pas un message : le port rend l'identifiant.
#[test]
fn a_foreign_citizen_makes_his_owner_hostile() {
    assert_eq!(
        citizen_versus_citizen(false, true, true, Some(PLAYER)),
        CitizenOnCitizen::Accepted {
            enrol: Some(PLAYER)
        }
    );
}

/// `:1317` — hors mode PvP, le coup passe sans inscription.
#[test]
fn without_pvp_mode_no_owner_is_enrolled() {
    assert_eq!(
        citizen_versus_citizen(false, false, true, Some(PLAYER)),
        CitizenOnCitizen::Accepted { enrol: None }
    );
}

// ---------------------------------------------------------------------------
// AttackEntityEvent sur un citoyen — ColonyPermissionEventHandler.java:606-625
// ---------------------------------------------------------------------------

/// `:612-615` — un rang hostile frappe un garde sans avoir besoin de
/// `ATTACK_CITIZEN`, parce que Java sort avant la permission.
#[test]
fn a_hostile_player_may_strike_a_guard() {
    assert_eq!(
        attack_citizen_outcome(true, Rank::Hostile, false),
        CitizenHit::Allowed(HitReason::HostileRankedGuard)
    );
}

/// `:617-620` — la permission suffit, garde ou pas.
#[test]
fn the_attack_citizen_permission_lets_the_blow_through() {
    assert_eq!(
        attack_citizen_outcome(false, Rank::Neutral, true),
        CitizenHit::Allowed(HitReason::AttackCitizenPermission)
    );
}

/// `:623` — ni rang hostile sur un garde, ni permission : annulé.
#[test]
fn a_neutral_player_cannot_strike_a_citizen_without_the_permission() {
    assert_eq!(
        attack_citizen_outcome(false, Rank::Neutral, false),
        CitizenHit::Cancelled
    );
    assert_eq!(
        attack_citizen_outcome(true, Rank::Neutral, false),
        CitizenHit::Cancelled,
        "la cible garde ne suffit pas : il faut le rang hostile (:612)"
    );
}

/// Le troisième message : `COLONY_DEFENDED_SUCCESS_MESSAGE` porte sa clé et sa ligne.
#[test]
fn the_three_messages_carry_their_translation_key_and_line() {
    assert_eq!(
        Notice::Defended { player: PLAYER }.key(),
        DEFENDED_MESSAGE
    );
    assert_eq!(Notice::Defended { player: PLAYER }.source(), "Colony.java:681");
    assert_eq!(
        Notice::AttackStart { player: PLAYER }.source(),
        "Colony.java:1765"
    );
    assert_eq!(
        Notice::GuardGroupSize {
            player: PLAYER,
            guards: 3
        }
        .source(),
        "Colony.java:1750"
    );
}

/// Le livre est une valeur : deux livres au même contenu sont égaux, ce qui rend un
/// test différentiel possible sans monde.
#[test]
fn two_books_with_the_same_files_are_equal() {
    let mut left = AttackingPlayers::new();
    let mut right = AttackingPlayers::new();
    left.add_guard_to_attackers(GUARD, Some(PLAYER), &[PLAYER])
        .expect("opens");
    right
        .add_guard_to_attackers(GUARD, Some(PLAYER), &[PLAYER])
        .expect("opens");
    assert_eq!(left, right);

    right
        .add_guard_to_attackers(SECOND_GUARD, Some(PLAYER), &[PLAYER])
        .expect("extends");
    assert_ne!(left, right);
}

/// Une table vide n'est pas un porteur : `ThreatCarrier` n'expose que ce que Java
/// expose, et `ThreatTable::owner` garde l'identité du porteur.
#[test]
fn the_holder_keeps_the_owner_it_was_built_for() {
    let holder = Holder::new(Subject::Citizen, READER).expect("a citizen holds a table");
    assert_eq!(holder.threat_table().owner(), READER);
    assert_eq!(holder.subject(), Subject::Citizen);
    assert_eq!(holder.threat_table(), &ThreatTable::new(READER));
}
