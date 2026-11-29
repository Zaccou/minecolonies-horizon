//! Les tests du cheval de cavalerie : soixante-sept tests tirés du Java, chacun
//! citant la ligne qu'il garde.
//!
//! Aucun ne demande de monde : tout passe par [`CavalryHorse`], par
//! `crate::manager_03::animal::Entry` (le registre de la colonie, déjà porté) et par
//! les fonctions pures de [`super::spec`]. C'est la raison d'être de la division
//! entre `spec` et `transitions` — une règle qui a besoin d'un niveau pour être
//! vérifiée n'est pas vérifiée.

use crate::ai::facts::Pos;
use crate::manager_03::animal::Entry;
use crate::util::attributes::Modifier;

use super::persistence::{self, Reload, Restored, Saved};
use super::spec::{self, Blow, PathingProfile};
use super::state::{CavalryHorse, Job, Phase, Reservation, Rider, Uuid};
use super::transitions::{
    self, Discard, Enrolment, LadderNode, MateCandidate, MountRefusal, Registration, ReturnRefusal,
    SpawnRefusal, TrainingRefusal, VanillaHorse,
};

// ---------------------------------------------------------------------------
// La scène
// ---------------------------------------------------------------------------

/// Une bête gérée : colonie 4, identifiant 9, 30 PV, compte à rebours à zéro.
///
/// Le compte à rebours à zéro est `AnimalData`'s field initialiser
/// (`AnimalData.java:50`) : une bête dont les données viennent d'être créées est
/// **prête**, et c'est le cas de tout ce qui n'est pas `createFromVanilla`.
fn managed() -> CavalryHorse {
    let mut horse = CavalryHorse::scene(Pos::new(100, 70, -30), 30.0);
    horse.set_colony_id(4);
    horse.set_animal_id(9);
    horse.set_animal_data(true);
    horse
}

/// La même, avec une écurie à `home`, à `blocks` blocs de distance.
fn with_stable(blocks: f64) -> CavalryHorse {
    let mut horse = managed();
    let home = Pos::new(120, 70, -30);
    horse.set_home(Some(home));
    horse.home_is_stable = true;
    horse.distance_to_home_sqr = spec::distance_to_centre_sqr(horse.at, home);
    // `distance_to_centre_sqr` donne la vraie distance ; on force celle du test
    // quand elle tombe du mauvais côté du seuil.
    if (blocks - 20.0).abs() > f64::EPSILON {
        horse.distance_to_home_sqr = blocks * blocks;
    }
    horse
}

fn uid(n: i32) -> Uuid {
    [n, 0, 0, n]
}

fn cavalry(n: i32) -> Rider {
    Rider::cavalry(uid(n))
}

fn other_rider(n: i32) -> Rider {
    Rider::other(uid(n))
}

// ---------------------------------------------------------------------------
// spec.rs — les nombres et les formules
// ---------------------------------------------------------------------------

/// Les deux valeurs déjà portées ailleurs sont **réutilisées**.
///
/// `COMBAT_READINESS_THRESHOLD` est `.66f` (`CavalryHorseEntity.java:107`) et
/// `MOUNT_DAMAGE_SPLIT` est `0.20` (`JobCavalry.java:36`) ; les deux existaient
/// avant ce module (`crate::ai_work_10::stablemaster`,
/// `crate::jobs::kinds::militaire`). Un second exemplaire ici aurait été la
/// duplication que la règle 6 interdit, et c'est pourquoi ce test les lit par la
/// réexportation de `spec`.
#[test]
fn the_two_values_ported_before_this_module_are_reused_not_recopied() {
    assert_eq!(spec::COMBAT_READINESS_THRESHOLD, 0.66);
    assert_eq!(spec::MOUNT_DAMAGE_SPLIT, 0.20);
    assert_eq!(
        spec::COMBAT_READINESS_THRESHOLD,
        crate::ai_work_10::stablemaster::COMBAT_READINESS_THRESHOLD
    );
    assert_eq!(
        spec::MOUNT_DAMAGE_SPLIT,
        crate::jobs::kinds::militaire::MOUNT_DAMAGE_SPLIT
    );
}

/// La boîte enregistrée est bien `0,70 × 1,6` (`EntityInitializer.java:151`), et
/// c'est la **seule** boîte : `hasTrainer` (`:362-372`), dont le commentaire
/// annonce un choix entre deux boîtes, n'a aucun appelant.
#[test]
fn the_box_is_the_registered_one_and_no_other() {
    assert_eq!(spec::SLIM_W, 0.70);
    assert_eq!(spec::BASE_H, 1.6);
    assert_eq!(spec::ENTITY_NAME, "cavalry_horse");
    assert_eq!(spec::MAX_UP_STEP, 1.1);
}

/// `getPassengersRidingOffset` (`:444-451`) : le siège descend de 0,40.
#[test]
fn the_seat_sits_forty_centimetres_lower() {
    assert!((spec::riding_offset(2.0) - 1.6).abs() < 1e-9);
    assert!((spec::riding_offset(0.0) + 0.40).abs() < 1e-9);
}

/// Le seuil est `maxHealth * .66` (`:974`) : 30 PV donnent 19,8.
#[test]
fn the_readiness_threshold_is_two_thirds_of_health() {
    assert!((spec::readiness_threshold(30.0) - 19.8).abs() < 1e-4);
    assert!((spec::readiness_threshold(53.0) - 34.98).abs() < 1e-4);
}

/// Une bête fraîche n'est jamais prête : `:752` pose le compte à rebours **à la
/// santé maximale**, et `:974` demande `.66 ×` cette même santé.
#[test]
fn a_freshly_converted_horse_is_never_ready_for_combat() {
    for max_health in [20.0_f32, 30.0, 53.0] {
        let cooldown = spec::fresh_cooldown(max_health);
        assert_eq!(cooldown, max_health);
        assert!(!spec::ready_for_combat(true, cooldown, max_health));
    }
}

/// `AnimalData.setCombatCooldown` (`AnimalData.java:404-408`) borne des deux côtés.
#[test]
fn the_cooldown_is_clamped_at_both_ends() {
    assert_eq!(spec::clamp_cooldown(99.0, 30.0), 30.0);
    assert_eq!(spec::clamp_cooldown(-5.0, 30.0), 0.0);
    assert_eq!(spec::clamp_cooldown(12.5, 30.0), 12.5);
}

/// `prepareForCombat` (`:957-962`) retire **la valeur absolue**, donc une
/// récupération négative prépare au lieu de défaire.
#[test]
fn preparing_subtracts_the_absolute_value() {
    assert_eq!(spec::prepared_cooldown(20.0, 4.0, 30.0), 16.0);
    assert_eq!(spec::prepared_cooldown(20.0, -4.0, 30.0), 16.0);
    assert_eq!(spec::prepared_cooldown(2.0, 4.0, 30.0), 0.0);
}

/// `CavalryOverlayLayer.java:48-53` : cinq segments, et la jauge est vide quand
/// rien n'est fait et pleine quand la bête est au seuil bas.
#[test]
fn the_overlay_shows_five_segments_of_readiness() {
    // Compte à rebours à la santé maximale : `1 - 30/19.8` borné à 0.
    assert_eq!(spec::readiness_segments(30.0, 30.0), 0);
    // Au seuil exact : `1 - 19.8/19.8 = 0`.
    assert_eq!(spec::readiness_segments(19.8, 30.0), 0);
    // À zéro : pleine.
    assert_eq!(spec::readiness_segments(0.0, 30.0), 5);
    // Un cinquième du seuil par segment.
    assert_eq!(spec::readiness_segments(19.8 / 2.0, 30.0), 2);
}

/// `:862-865` : un creeper qui explose fait `.30f` fois moins de dégâts.
#[test]
fn a_creeper_explosion_is_divided_by_three() {
    let creeper = Blow {
        explosion: true,
        creeper: true,
        ..Blow::melee()
    };
    assert!((creeper.after_tags(10.0) - 3.0).abs() < 1e-6);
    // Une explosion qui n'est pas un creeper ne l'est pas.
    let tnt = Blow {
        explosion: true,
        creeper: false,
        ..Blow::melee()
    };
    assert_eq!(tnt.after_tags(10.0), 10.0);
    // Un creeper sans le tag explosion non plus.
    let odd = Blow {
        explosion: false,
        creeper: true,
        ..Blow::melee()
    };
    assert_eq!(odd.after_tags(10.0), 10.0);
}

/// `:867-870` : l'enlisement est annulé **après** les autres facteurs, donc il
/// annule tout — c'est l'ordre que le test épingle.
#[test]
fn a_stuck_blow_is_cancelled_whatever_else_it_is() {
    let stuck_alone = Blow {
        stuck: true,
        ..Blow::melee()
    };
    assert_eq!(stuck_alone.after_tags(10.0), 0.0);
    let stuck_projectile = Blow {
        stuck: true,
        projectile: true,
        ..Blow::melee()
    };
    assert_eq!(stuck_projectile.after_tags(10.0), 0.0);
    let stuck_creeper = Blow {
        explosion: true,
        creeper: true,
        stuck: true,
        ..Blow::melee()
    };
    assert_eq!(stuck_creeper.after_tags(10.0), 0.0);
}

/// `:872-876` : un projectile multiplie par 1,2 (`GuardConstants.java:143`).
#[test]
fn a_projectile_hurts_twenty_percent_more() {
    let arrow = Blow {
        projectile: true,
        ..Blow::melee()
    };
    assert!((arrow.after_tags(10.0) - 12.0).abs() < 1e-6);
    assert!((spec::CAVALRY_RANGED_DAMAGE_VULNERABILITY - 1.20).abs() < 1e-9);
}

/// `:878-885` : le bonus d'armure ne s'applique que s'il est **positif**.
#[test]
fn a_negative_armour_research_is_not_applied() {
    assert!((Blow::after_mount_armour(10.0, 0.25) - 7.5).abs() < 1e-6);
    assert_eq!(Blow::after_mount_armour(10.0, 0.0), 10.0);
    // Un bonus négatif est laissé passer sans être testé : Java ne le teste pas.
    assert_eq!(Blow::after_mount_armour(10.0, -0.5), 10.0);
    // Un bonus de 1 annule tout.
    assert_eq!(Blow::after_mount_armour(10.0, 1.0), 0.0);
}

/// `:686` : `jumpAttr != null ? 0.7D : 0.7D` — deux branches identiques, donc la
/// force de saut vaut **toujours** 0,7 et l'attribut lu est jeté.
#[test]
fn the_jump_strength_is_always_point_seven_because_java_says_so() {
    assert_eq!(spec::CONVERTED_JUMP_STRENGTH, 0.7);
    // Ce que la fonction de conversion ferait d'un attribut lu : rien.
    assert_eq!(spec::CONVERTED_JUMP_STRENGTH, 0.7);
}

/// `:681-685` : les deux replis quand l'attribut manque, et le ×1,25 sinon.
#[test]
fn converted_health_and_speed_fall_back_when_the_attribute_is_absent() {
    assert_eq!(spec::converted_max_health(None), 30.0);
    assert_eq!(spec::converted_max_health(Some(20.0)), 25.0);
    assert_eq!(spec::converted_movement_speed(None), 0.25);
    assert!((spec::converted_movement_speed(Some(0.2)) - 0.25).abs() < 1e-9);
}

/// `approachYaw` (`:581-585`) : douze degrés par tick au plus, et le cap sort de
/// `[0, 360)` comme en Java (le test fige la valeur, pas une normalisation que
/// Java ne fait pas).
#[test]
fn the_rider_turns_at_most_twelve_degrees_a_tick() {
    // Petit écart : tout l'écart.
    assert_eq!(spec::approach_yaw(10.0, 14.0, 12.0), 14.0);
    // Grand écart : douze degrés seulement.
    assert_eq!(spec::approach_yaw(0.0, 90.0, 12.0), 12.0);
    // Par le plus court chemin, à travers ±180.
    assert_eq!(spec::approach_yaw(170.0, -170.0, 12.0), 182.0);
    assert_eq!(spec::wrap_degrees(-340.0), 20.0);
    assert_eq!(spec::wrap_degrees(190.0), -170.0);
}

/// Les deux profils de chemin, et le fait qu'ils se contredisent sur `enterGates` :
/// le navigateur de la bête refuse les portes (`:474`), la copie montée les accepte
/// (`:168`).
#[test]
fn the_mounted_path_opens_gates_where_the_horse_s_own_navigation_does_not() {
    let navigation = PathingProfile::navigation();
    assert!(!navigation.enter_gates);
    assert!(!navigation.enter_doors);
    assert!(!navigation.can_open_doors);
    assert_eq!(navigation.drop_cost, 1.0);
    assert_eq!(navigation.jump_cost, 1.0);
    assert!(!navigation.pass_danger);
    assert!(navigation.can_swim);
    assert!(!navigation.can_climb_advanced);
    assert!(navigation.can_float);
    assert_eq!(navigation.turn_penalty, None);

    let mounted = navigation.mounted();
    assert!(mounted.enter_gates);
    assert!(!mounted.enter_doors);
    assert_eq!(mounted.turn_penalty, Some(spec::CAVALRY_CORNER_PENALTY));
    assert!((spec::CAVALRY_CORNER_PENALTY - 0.3).abs() < 1e-9);
    // Les autres champs sont **gardés**, comme `importFrom` les garde.
    assert_eq!(mounted.drop_cost, navigation.drop_cost);
    assert_eq!(mounted.can_swim, navigation.can_swim);
}

/// `ReturnToStableGoal.java:149` mesure au **centre** du bloc, demi-bloc compris.
#[test]
fn the_distance_to_the_stable_is_measured_to_the_block_centre() {
    let horse = Pos::new(0, 0, 0);
    let building = Pos::new(20, 0, 0);
    let exact = spec::distance_to_centre_sqr(horse, building);
    // Le centre du bâtiment est décalé d'un demi-bloc sur les **trois** axes
    // (`ReturnToStableGoal.java:149`) : 20,5² pour x, plus 0,5² sur y et z.
    assert!(
        (exact - 420.75).abs() < 1e-9,
        "20,5² + 0,5² + 0,5² = 420,75"
    );
    // Ce n'est pas la distance entre blocs : 400.
    assert_ne!(exact, 400.0);
}

// ---------------------------------------------------------------------------
// state.rs — l'état
// ---------------------------------------------------------------------------

/// `:972` : sans données d'animal, la bête n'est **jamais** prête, même à zéro.
#[test]
fn a_horse_without_animal_data_is_never_ready() {
    let horse = CavalryHorse::scene(Pos::new(0, 0, 0), 30.0);
    assert!(!horse.has_animal_data());
    assert!(!horse.is_ready_for_combat());
    // `getCombatCooldown()` répond 0 sans données (`:985`), mais le zéro ne rend pas
    // la bête prête : c'est `:972` qui décide, pas la valeur.
    assert_eq!(horse.cooldown(), 0.0);
    // Et elle ne peut pas être réservée non plus (`:1023`).
    let mut horse = horse;
    assert_eq!(
        horse.reserve(uid(1)).unwrap_err(),
        transitions::ReserveRefusal::NoAnimalData
    );
}

/// Une bête non gérée ne fait rien : les deux buts sortent sur la même garde
/// (`ReturnToStableGoal.java:260`, `CavalryStrollGoal.java:66`).
#[test]
fn an_unmanaged_horse_does_nothing() {
    let horse = CavalryHorse::scene(Pos::new(0, 0, 0), 30.0);
    assert_eq!(horse.phase(100), Phase::Unmanaged);
    assert!(!horse.is_free_to_roam());
    assert!(!horse.can_still_run());
}

/// `hasCavalryRider` (`:339-354`) : c'est le **premier** passager qui décide, et
/// son métier doit être `JobCavalry`.
#[test]
fn the_first_passenger_decides_whether_it_is_a_cavalry_mount() {
    let mut horse = managed();
    assert!(!horse.has_cavalry_rider());

    horse.passengers.push(other_rider(3));
    assert!(horse.first_passenger().is_some());
    assert_eq!(horse.first_passenger(), Some(other_rider(3)));
    assert!(!horse.has_cavalry_rider(), "un autre métier ne suffit pas");
    assert!(!horse.riderless());

    horse.passengers.clear();
    horse.passengers.push(cavalry(3));
    assert!(horse.has_cavalry_rider());
    // Un deuxième passager ne change rien : Java lit le premier (`:346`).
    horse.passengers.push(cavalry(4));
    assert_eq!(horse.first_passenger(), Some(cavalry(3)));
    assert!(horse.has_cavalry_rider());
}

/// `isFreeToRoam` (`CavalryStrollGoal.java:59-72`) lit
/// `getControllingPassenger()` et **pas** `getPassengers()` : un passager qui ne
/// conduit pas n'empêche pas la bête d'errer.
#[test]
fn a_passenger_who_does_not_steer_does_not_stop_the_stroll() {
    let mut horse = managed();
    horse.passengers.push(other_rider(5));
    assert!(horse.controlling.is_none());
    assert!(horse.is_free_to_roam(), "pas de conducteur, pas de réservation");
    // Réservée, elle ne flâne plus (`:66`).
    horse.reserve(uid(7)).expect("des données d'animal");
    assert!(!horse.is_free_to_roam());
}

/// `:1089-1092` et `:1077-1082` : une réservation est un identifiant, et
/// `clearFor` ne lève que la sienne (`:1058-1070`).
#[test]
fn only_the_reserver_can_clear_the_reservation() {
    let mut horse = managed();
    assert!(!horse.has_reservation());
    horse.reserve(uid(11)).expect("des données d'animal");
    assert!(horse.has_reservation());
    assert_eq!(horse.reserved_by(), Some(uid(11)));
    assert!(horse.reserved_by_is(uid(11)));

    assert!(!horse.clear_for(uid(12)), "un autre ne lève rien");
    assert!(horse.has_reservation());
    assert!(horse.clear_for(uid(11)));
    assert!(!horse.has_reservation());
    assert_eq!(horse.owner(), None);
}

/// La phase suit l'ordre des gardes, et chaque cran se prouve en le faisant tomber.
#[test]
fn the_phase_ladder_follows_the_order_of_the_guards() {
    let mut horse = with_stable(50.0);
    assert_eq!(horse.phase(0), Phase::Loose);

    horse.home_contains_horse = true;
    assert_eq!(horse.phase(0), Phase::Resting, "dans l'écurie");

    horse.set_last_dismount(Some(1_000));
    assert_eq!(horse.phase(2_000), Phase::Lingering, "la fenêtre passe avant");

    horse.reserve(uid(2)).expect("des données d'animal");
    assert_eq!(horse.phase(2_000), Phase::Reserved, "la réservation passe avant");

    horse.passengers.push(cavalry(2));
    assert_eq!(horse.phase(2_000), Phase::Ridden, "un passager passe avant tout");

    // Sans données d'animal, plus rien ne compte.
    let mut bare = CavalryHorse::scene(Pos::new(0, 0, 0), 30.0);
    bare.passengers.push(cavalry(2));
    assert_eq!(bare.phase(0), Phase::Unmanaged);
}

/// `ReturnToStableGoal.java:136` teste `lastDismountTime > 0` : une descente au
/// tick zéro du monde ne pose donc pas de fenêtre.
#[test]
fn the_linger_window_ignores_a_dismount_at_tick_zero() {
    let mut horse = managed();
    horse.set_last_dismount(Some(0));
    assert!(!horse.is_lingering(0));
    assert!(!horse.is_lingering(5_999));

    horse.set_last_dismount(Some(1));
    assert!(horse.is_lingering(1));
    assert!(horse.is_lingering(6_000), "1 + 6000 - 1 ticks");
    // La borne : à 6 000 ticks d'écart, la fenêtre est fermée.
    assert!(!horse.is_lingering(6_001));

    horse.set_last_dismount(None);
    assert!(!horse.is_lingering(10));
}

/// `hadHorizontalCollission` (`:1010-1013`) : **strictement** moins de dix ticks.
#[test]
fn a_collision_counts_for_nine_ticks() {
    let mut horse = managed();
    horse.collision_minor(100);
    assert!(horse.had_horizontal_collision(100));
    assert!(horse.had_horizontal_collision(109));
    assert!(!horse.had_horizontal_collision(110));
}

/// `logActiveGoals` (`:624-632`) : la porte s'ouvre au premier appel, puis une fois
/// tous les 201 — et **Java ne l'appelle jamais**.
#[test]
fn the_log_gate_opens_at_the_first_call_then_once_every_two_hundred_and_one() {
    let mut horse = managed();
    assert!(horse.log_window(), "le champ part à zéro (`:105`)");
    for _ in 0..200 {
        assert!(!horse.log_window());
    }
    assert!(horse.log_window(), "201 appels plus tard");
    assert_eq!(spec::LOG_COOLDOWN_INTERVAL, 200);
}

/// `shouldBeSaved` (`:836-840`) : toujours vrai, donc une bête sans colonie ne
/// disparaît pas.
#[test]
fn the_horse_is_always_saved() {
    assert!(CavalryHorse::scene(Pos::new(0, 0, 0), 30.0).should_be_saved());
    assert!(managed().should_be_saved());
}

/// `hasTrainer` (`:362-372`) existe et **n'a aucun appelant** : le port la porte
/// comme une lecture de la laisse, sans le choix de boîte que son commentaire
/// annonce.
#[test]
fn the_trainer_flag_is_dead_code_in_the_java() {
    let mut horse = managed();
    assert!(!horse.has_trainer());
    horse.leashed_to_citizen = true;
    assert!(horse.has_trainer());
}

// ---------------------------------------------------------------------------
// transitions.rs — monter, descendre, mourir
// ---------------------------------------------------------------------------

/// `EntityAICavalry.java:334-343` **ne teste pas le dressage**, malgré ce que son
/// commentaire (`:319`) annonce.
#[test]
fn an_untamed_horse_is_still_a_valid_mount() {
    let horse = managed();
    // Aucun champ « dressé » n'existe même dans l'état : c'est la preuve.
    assert_eq!(horse.may_be_mounted_by(&cavalry(1), true, false), Ok(()));
}

/// Les six refus, un par un, chacun avec sa ligne.
#[test]
fn each_mount_refusal_has_its_own_cause() {
    let mut horse = managed();
    assert_eq!(
        horse.may_be_mounted_by(&cavalry(1), false, false),
        Err(MountRefusal::OtherLevel)
    );
    assert_eq!(MountRefusal::OtherLevel.source(), "EntityAICavalry.java:310");

    horse.alive = false;
    assert_eq!(
        horse.may_be_mounted_by(&cavalry(1), true, false),
        Err(MountRefusal::Dead)
    );
    horse.alive = true;

    horse.passengers.push(other_rider(2));
    assert_eq!(
        horse.may_be_mounted_by(&cavalry(1), true, false),
        Err(MountRefusal::Occupied)
    );
    horse.passengers.clear();

    horse.baby = true;
    assert_eq!(
        horse.may_be_mounted_by(&cavalry(1), true, false),
        Err(MountRefusal::Baby)
    );
    horse.baby = false;

    horse.reserve(uid(99)).expect("des données d'animal");
    assert_eq!(
        horse.may_be_mounted_by(&cavalry(1), true, false),
        Err(MountRefusal::ReservedByOther(uid(99)))
    );
    // …mais celui qui a réservé passe.
    assert_eq!(horse.may_be_mounted_by(&cavalry(99), true, false), Ok(()));
    horse.clear_reservation().expect("des données d'animal");

    horse.set_cooldown(30.0);
    assert_eq!(
        horse.may_be_mounted_by(&cavalry(1), true, false),
        Err(MountRefusal::NotReadyForCombat)
    );
    horse.set_cooldown(0.0);

    assert_eq!(
        horse.may_be_mounted_by(&cavalry(1), true, true),
        Err(MountRefusal::Spectator)
    );
    assert_eq!(MountRefusal::Spectator.source(), "EntityAICavalry.java:342");
}

/// Une bête fraîchement convertie **désarçonne** son premier cavalier : `try_mount`
/// refuse, et le tick l'éjecte si quelqu'un est monté autrement.
#[test]
fn a_freshly_converted_horse_refuses_its_first_rider() {
    let vanilla = VanillaHorse {
        alive: true,
        is_vehicle: false,
        tamed: true,
        owner: None,
        temper: 0,
        health: 20.0,
        custom_name: None,
        variant: Some([3, 1]),
        max_health: Some(20.0),
        movement_speed: Some(0.2),
        jump_strength: Some(0.9),
        leash_holder: None,
    };
    let mut horse =
        transitions::from_vanilla(4, 9, Pos::new(0, 64, 0), &vanilla).expect("une bête vivante");
    assert_eq!(horse.max_health(), 25.0, "20 × 1,25");
    assert_eq!(horse.health, 20.0, "20 < 25, donc pas de plafond");
    assert_eq!(horse.cooldown(), 25.0, "`:752` : compte à rebours = maximale");
    assert!(!horse.is_ready_for_combat());

    assert_eq!(
        horse.try_mount(cavalry(1), true, false),
        Err(MountRefusal::NotReadyForCombat)
    );

    // Monté de force, le tick l'éjecte et la fenêtre d'attente repart.
    horse.passengers.push(cavalry(1));
    horse.controlling = Some(cavalry(1));
    let outcome = horse.tick(500, true, Some(0.0), 0.0, false);
    assert!(outcome.ejected_for_readiness);
    assert!(horse.riderless());
    assert_eq!(horse.last_dismount(), Some(500));
}

/// Monter lève la réservation et efface la fenêtre d'attente : `addPassenger` pose
/// `-1` (`:398`) et `findMount` lève la réservation (`:256`).
#[test]
fn mounting_clears_the_reservation_and_the_linger() {
    let mut horse = managed();
    horse.set_last_dismount(Some(100));
    assert!(horse.is_lingering(200));

    horse.reserve(uid(1)).expect("des données d'animal");
    assert!(horse.try_mount(cavalry(1), true, false).is_ok());

    assert!(horse.has_cavalry_rider());
    assert!(!horse.has_reservation(), "`:256` lève la réservation");
    assert_eq!(horse.last_dismount(), None, "`:398` remet -1");
    assert!(!horse.is_lingering(200));
    // Le conducteur n'est pas inventé par le port : c'est le monde qui le dit.
    assert_eq!(horse.controlling, None);
}

/// `:406-411` : descendre pose `lastDismountTime`, et un passager inconnu ne pose
/// rien.
#[test]
fn dismounting_stamps_the_clock_only_when_someone_leaves() {
    let mut horse = managed();
    assert!(!horse.dismount(uid(42), 100), "personne à faire descendre");
    assert_eq!(horse.last_dismount(), None);

    horse.passengers.push(cavalry(1));
    assert!(horse.dismount(uid(1), 700));
    assert_eq!(horse.last_dismount(), Some(700));
    assert!(horse.riderless());
}

/// La mort du cavalier n'a **pas** de crochet : elle passe par `removePassenger`, et
/// la réservation survit pour expirer plus tard.
#[test]
fn the_rider_s_death_dismounts_and_leaves_the_reservation_to_expire() {
    let mut horse = managed();
    horse.reserve(uid(1)).expect("des données d'animal");
    horse.passengers.push(cavalry(1));
    horse.controlling = Some(cavalry(1));

    let death = horse.rider_died(uid(1), 900);
    assert!(death.dismounted);
    assert_eq!(death.lingering_ticks, Some(spec::LINGER_AFTER_DISMOUNT));
    assert_eq!(
        death.reservation_expires_in,
        Some(spec::RESERVATION_EXPIRATION_LIMIT),
        "le compteur part de zéro"
    );
    assert!(horse.has_reservation(), "rien ne l'efface à la mort");
    assert_eq!(horse.last_dismount(), Some(900));

    // Et elle ne retourne pas à l'état sauvage : la bête est toujours gérée.
    assert!(horse.has_animal_data());
    assert!(horse.should_be_saved());
}

/// `:517-528` : la réservation tombe au **202ᵉ** tick, pas au 200ᵉ.
#[test]
fn the_reservation_expires_at_the_two_hundred_and_second_tick() {
    let mut horse = managed();
    horse.reserve(uid(1)).expect("des données d'animal");

    for tick in 0..201 {
        let outcome = horse.tick(tick, true, None, 0.0, false);
        assert!(!outcome.reservation_expired, "tick {tick}");
        assert!(horse.has_reservation());
    }
    assert_eq!(
        horse.reservation().map(|reservation| reservation.ticks),
        Some(201)
    );

    let outcome = horse.tick(201, true, None, 0.0, false);
    assert!(outcome.reservation_expired);
    assert!(!horse.has_reservation());
    assert_eq!(
        horse.reservation().map(|reservation| reservation.ticks),
        None
    );
}

/// Le client ne calcule **rien** (`:515`) : ni réservation, ni alignement.
#[test]
fn the_client_tick_does_nothing() {
    let mut horse = managed();
    horse.reserve(uid(1)).expect("des données d'animal");
    horse.passengers.push(cavalry(1));
    horse.controlling = Some(cavalry(1));
    let outcome = horse.tick(10, false, Some(0.0), 90.0, true);
    assert!(!outcome.reservation_expired);
    assert!(outcome.rider_yaw.is_none());
    assert!(!outcome.dismounted_for_ladder);
    assert_eq!(
        horse.reservation().map(|reservation| reservation.ticks),
        Some(0)
    );
}

/// `:536-541` : seul un cavalier **de la cavalerie** fait tourner la tête, et
/// seulement s'il conduit.
#[test]
fn the_yaw_alignment_only_runs_for_a_cavalry_rider() {
    let mut horse = managed();
    horse.passengers.push(other_rider(1));
    horse.controlling = Some(other_rider(1));
    assert_eq!(horse.tick(1, true, Some(0.0), 90.0, false).rider_yaw, None);

    horse.controlling = Some(cavalry(2));
    let outcome = horse.tick(2, true, Some(0.0), 90.0, false);
    assert_eq!(
        outcome.rider_yaw,
        Some(spec::RIDER_ALIGN_MAX_STEP_DEGREES),
        "douze degrés vers 90"
    );
}

/// `:567-573` : une échelle sur le chemin monté fait descendre le cavalier et
/// **arrête** le tick.
#[test]
fn a_ladder_ahead_makes_the_cavalry_rider_dismount() {
    let mut horse = managed();
    horse.passengers.push(cavalry(1));
    horse.controlling = Some(cavalry(1));
    let outcome = horse.tick(50, true, Some(0.0), 0.0, true);
    assert!(outcome.dismounted_for_ladder);
    assert!(horse.riderless());
    assert_eq!(horse.last_dismount(), Some(50));
    // Un passager non cavalier n'est pas démonté par cette règle : Java ne descend
    // que `cavunit` (`:570`).
    let mut horse = managed();
    horse.passengers.push(other_rider(1));
    horse.controlling = Some(other_rider(1));
    assert!(!horse.tick(50, true, None, 0.0, true).dismounted_for_ladder);
}

/// `upcomingPathRequiresClimbing` (`:590-617`) regarde **neuf** nœuds : le prochain
/// plus huit.
#[test]
fn climbing_is_looked_for_in_nine_nodes() {
    let mut nodes = vec![LadderNode::ground(); 20];
    nodes[8] = LadderNode::ladder();
    // Depuis 0 : la fenêtre est 0..=8, donc trouvé.
    assert!(transitions::upcoming_path_requires_climbing(&nodes, 0));
    // Depuis 1 : la fenêtre est 1..=9, toujours trouvé.
    assert!(transitions::upcoming_path_requires_climbing(&nodes, 1));
    // Depuis 8 : la fenêtre est 8..=16, trouvé au premier nœud.
    assert!(transitions::upcoming_path_requires_climbing(&nodes, 8));
    // Depuis 9 : la fenêtre est 9..=17, et le nœud 8 est **derrière** le prochain.
    assert!(!transitions::upcoming_path_requires_climbing(&nodes, 9));

    // Le repli de bloc compte autant que le nœud étendu.
    let mut nodes = vec![LadderNode::ground(); 4];
    nodes[3] = LadderNode::ladder_block();
    assert!(transitions::upcoming_path_requires_climbing(&nodes, 0));
    assert!(!transitions::upcoming_path_requires_climbing(&nodes, 4), "hors bornes");
    assert!(!transitions::upcoming_path_requires_climbing(&[], 0), "chemin nul");
}

// ---------------------------------------------------------------------------
// transitions.rs — encaisser
// ---------------------------------------------------------------------------

/// Le client ne calcule pas (`:854-857`), et le serveur borne le compte à rebours.
#[test]
fn the_client_refuses_to_compute_damage_and_the_server_caps_the_cooldown() {
    let mut horse = managed();
    assert_eq!(
        horse.blown(Blow::melee(), 10.0, true).unwrap_err(),
        transitions::BlowRefusal::ClientSide
    );
    assert_eq!(horse.cooldown(), 0.0);

    let blown = horse.blown(Blow::melee(), 10.0, false).expect("serveur");
    assert_eq!(blown.to_health, 10.0);
    assert!((blown.cooldown - 4.0).abs() < 1e-6, "10 × .40");

    // Le compte à rebours ne dépasse pas la santé maximale.
    let blown = horse.blown(Blow::melee(), 1_000.0, false).expect("serveur");
    assert_eq!(blown.cooldown, horse.max_health());
}

/// `:862-885` dans l'ordre : creeper, puis armure de recherche, et le compte à
/// rebours ne reçoit que ce qui reste.
#[test]
fn the_blow_factors_reach_the_cooldown_only_through_what_survives() {
    let mut horse = managed();
    horse.mount_armour_bonus = 0.5;
    let creeper = Blow {
        explosion: true,
        creeper: true,
        ..Blow::melee()
    };
    // 10 → creeper .30 → 3 → armure 50 % → 1,5 → compte à rebours 0,6.
    let blown = horse.blown(creeper, 10.0, false).expect("serveur");
    assert!((blown.to_health - 1.5).abs() < 1e-6);
    assert!((blown.cooldown - 0.6).abs() < 1e-6);
}

/// `EntityCitizen.java:1358` puis `:1372-1375` : le coup est plafonné au cinquième
/// de la santé du cavalier, puis partagé au cinquième.
#[test]
fn a_rider_s_hit_is_capped_then_split_with_the_horse() {
    let mut horse = managed();
    // 200 de dégâts sur un cavalier à 20 PV : plafonné à 4.
    let split = horse.rider_blown(Job::Cavalry, Blow::melee(), 200.0, 20.0);
    assert!((split.for_rider - 3.2).abs() < 1e-6, "4 × 0,8");
    assert!((split.for_horse - 0.8).abs() < 1e-6, "4 × 0,2");
    let blown = split.horse.expect("une bête de cavalerie encaisse");
    assert!((blown.to_health - 0.8).abs() < 1e-6);
    assert!((blown.cooldown - 0.32).abs() < 1e-6, "0,8 × .40");
}

/// Un cavalier qui n'est pas `JobCavalry` ne partage rien (`:1367`).
#[test]
fn a_rider_who_is_not_cavalry_shares_nothing() {
    let mut horse = managed();
    let split = horse.rider_blown(Job::Other, Blow::melee(), 10.0, 100.0);
    assert_eq!(split.for_horse, 0.0);
    assert_eq!(split.horse, None);
    assert_eq!(split.for_rider, 10.0);
    assert_eq!(horse.cooldown(), 0.0);
}

/// La part du cheval encaisse **les mêmes tags** : c'est la même `DamageSource`
/// (`:1375`), donc un tir reste un tir.
#[test]
fn the_horse_takes_the_same_tags_on_its_share() {
    let mut horse = managed();
    let arrow = Blow {
        projectile: true,
        ..Blow::melee()
    };
    let split = horse.rider_blown(Job::Cavalry, arrow, 10.0, 100.0);
    assert!((split.for_horse - 2.0).abs() < 1e-6, "10 × 0,2");
    let blown = split.horse.expect("encaissé");
    assert!((blown.to_health - 2.4).abs() < 1e-6, "2 × 1,2");
}

// ---------------------------------------------------------------------------
// transitions.rs — se préparer, et la recherche
// ---------------------------------------------------------------------------

/// `prepareForCombat` (`:957-962`) : sans données, rien ; avec, la baisse est
/// bornée à zéro.
#[test]
fn feeding_prepares_the_horse_and_never_goes_below_zero() {
    let mut bare = CavalryHorse::scene(Pos::new(0, 0, 0), 30.0);
    assert_eq!(bare.prepare_for_combat(4.0), None);

    let mut horse = managed();
    horse.set_cooldown(20.0);
    assert_eq!(horse.prepare_for_combat(4.0), Some(16.0));
    assert_eq!(horse.prepare_for_combat(100.0), Some(0.0));
    assert!(horse.is_ready_for_combat());
}

/// `needsHealthTraining` (`:763-786`) : sans colonie, faux — c'est le premier
/// `return` de `:768-771`.
#[test]
fn the_health_training_is_skipped_without_a_colony() {
    let mut horse = CavalryHorse::scene(Pos::new(0, 0, 0), 30.0);
    horse.set_animal_data(true);
    assert!(!horse.needs_health_training(0.5));
    assert_eq!(
        horse.apply_health_training(0.5, 30.0).unwrap_err(),
        TrainingRefusal::NoColony
    );
}

/// `:808-814` retire **tous** les modificateurs du nom, comme
/// `AttributeModifierUtils.removeHealthModifier` (`:42-60`).
#[test]
fn the_training_removes_every_modifier_of_the_name_like_the_java() {
    let mut horse = managed();
    horse
        .modifiers_mut()
        .push(Modifier::new(spec::MOUNT_HEALTH_RESEARCH_MODIFIER, 0.2));
    horse
        .modifiers_mut()
        .push(Modifier::new(spec::MOUNT_HEALTH_RESEARCH_MODIFIER, 0.3));
    horse.modifiers_mut().push(Modifier::new("autre", 1.0));
    assert!(horse.needs_health_training(0.5));

    let training = horse.apply_health_training(0.5, 30.0).expect("colonie");
    assert!(training.applied);
    assert_eq!(training.removed, 2);
    assert!(training.added);
    assert_eq!(horse.modifiers().len(), 2, "l'autre reste, le neuf est posé");
    assert!(horse
        .modifiers()
        .iter()
        .any(|modifier| modifier.name == "autre"));
}

/// `MULTIPLY_BASE` (`:818-822`) : la maximale devient `base × (1 + bonus)`, et la
/// santé n'est que **plafonnée** (`:824-827`).
#[test]
fn the_training_multiplies_the_base_and_only_caps_the_health() {
    let mut horse = managed();
    horse.health = 30.0;
    horse.max_health = 30.0;

    let training = horse.apply_health_training(0.5, 30.0).expect("colonie");
    assert_eq!(training.max_health_after, 45.0);
    assert_eq!(horse.max_health(), 45.0);
    assert_eq!(horse.health, 30.0, "une bête pleine ne guérit pas");

    // Une bête au-dessus de la nouvelle maximale redescend.
    let mut horse = managed();
    horse.health = 30.0;
    horse.max_health = 30.0;
    horse
        .modifiers_mut()
        .push(Modifier::new(spec::MOUNT_HEALTH_RESEARCH_MODIFIER, 0.5));
    horse.max_health = 45.0;
    // La recherche est retirée : la maximale revient à la base, santé plafonnée.
    let training = horse.apply_health_training(0.0, 30.0).expect("colonie");
    assert!(training.applied);
    assert_eq!(training.removed, 1);
    assert!(!training.added);
    assert_eq!(horse.max_health(), 30.0, "base × (1 + 0)");
    assert_eq!(horse.health, 30.0, "30 n'est pas au-dessus de 30");
    assert!(horse.modifiers().is_empty());
}

/// Une bête qui porte déjà le bon bonus n'a rien à faire (`:777-783`), et sans
/// bonus ni modificateur non plus (`:785`).
#[test]
fn a_horse_already_trained_needs_nothing() {
    let mut horse = managed();
    horse
        .modifiers_mut()
        .push(Modifier::new(spec::MOUNT_HEALTH_RESEARCH_MODIFIER, 0.5));
    assert!(!horse.needs_health_training(0.5));
    let training = horse.apply_health_training(0.5, 30.0).expect("colonie");
    assert!(!training.applied);
    assert_eq!(training.removed, 0);

    assert!(!managed().needs_health_training(0.0));
    assert!(managed().needs_health_training(0.25));
}

// ---------------------------------------------------------------------------
// transitions.rs — rentrer, et ce que la bête lit
// ---------------------------------------------------------------------------

/// `ReturnToStableGoal.canUse` (`:126-159`) : les cinq refus, dans l'ordre.
#[test]
fn the_return_home_needs_a_stable_and_twenty_blocks() {
    let mut horse = with_stable(50.0);
    let home = horse.home().expect("une écurie");
    assert_eq!(horse.wants_to_return_home(0), Ok(home));

    // Trop près.
    horse.distance_to_home_sqr = 400.0;
    assert_eq!(
        horse.wants_to_return_home(0),
        Err(ReturnRefusal::TooClose)
    );
    horse.distance_to_home_sqr = 401.0;
    assert!(horse.wants_to_return_home(0).is_ok());

    // Pas une écurie.
    horse.home_is_stable = false;
    assert_eq!(
        horse.wants_to_return_home(0),
        Err(ReturnRefusal::NoStable)
    );
    horse.home_is_stable = true;

    // Pas de maison du tout.
    horse.set_home(None);
    assert_eq!(
        horse.wants_to_return_home(0),
        Err(ReturnRefusal::NoStable)
    );
    horse.set_home(Some(home));

    // La fenêtre d'attente.
    horse.set_last_dismount(Some(10));
    assert_eq!(
        horse.wants_to_return_home(20),
        Err(ReturnRefusal::Lingering)
    );
    assert!(horse.wants_to_return_home(11 + spec::LINGER_AFTER_DISMOUNT).is_ok());

    // Déjà à l'écurie.
    horse.home_contains_horse = true;
    assert_eq!(
        horse.wants_to_return_home(20_000),
        Err(ReturnRefusal::AlreadyHome)
    );
    horse.home_contains_horse = false;

    // Réservée ou conduite : `canStillRun` (`:255-261`).
    horse.reserve(uid(3)).expect("des données d'animal");
    assert_eq!(horse.wants_to_return_home(20_000), Err(ReturnRefusal::NotFree));
    horse.clear_reservation().expect("des données d'animal");
    horse.controlling = Some(cavalry(3));
    assert_eq!(horse.wants_to_return_home(20_000), Err(ReturnRefusal::NotFree));
}

/// `canMate` (`:491-505`) : l'espèce seule, et le dressage jamais.
#[test]
fn the_horse_breeds_with_horses_and_donkeys_but_not_with_itself() {
    let horse = managed();
    assert!(horse.can_mate(MateCandidate::horse()));
    assert!(horse.can_mate(MateCandidate::donkey()));
    assert!(!horse.can_mate(MateCandidate::mule()), "`:499`");
    assert!(!horse.can_mate(MateCandidate::none()), "`:495`");

    let itself = MateCandidate {
        is_self: true,
        is_horse: true,
        is_donkey: false,
        is_mule: false,
        is_baby: false,
    };
    assert!(!horse.can_mate(itself), "`:494`");

    let baby = MateCandidate {
        is_self: false,
        is_horse: true,
        is_donkey: false,
        is_mule: false,
        is_baby: true,
    };
    assert!(!horse.can_mate(baby), "`:496`");

    let mut baby_horse = managed();
    baby_horse.baby = true;
    assert!(!baby_horse.can_mate(MateCandidate::horse()), "`:496`");
}

/// `createFromVanilla` (`:660-756`) : les trois refus, et ce que la conversion copie
/// sans le demander.
#[test]
fn the_conversion_refuses_the_dead_and_the_ridden() {
    let base = VanillaHorse {
        alive: true,
        is_vehicle: false,
        tamed: false,
        owner: None,
        temper: 5,
        health: 40.0,
        custom_name: Some("Tonnerre".to_string()),
        variant: Some([7, 2]),
        max_health: Some(20.0),
        movement_speed: None,
        jump_strength: Some(0.8),
        leash_holder: Some(uid(3)),
    };
    let at = Pos::new(1, 64, 2);

    let dead = VanillaHorse {
        alive: false,
        ..base.clone()
    };
    assert_eq!(
        transitions::from_vanilla(1, 2, at, &dead).unwrap_err(),
        SpawnRefusal::NotAlive
    );

    let ridden = VanillaHorse {
        is_vehicle: true,
        ..base.clone()
    };
    assert_eq!(
        transitions::from_vanilla(1, 2, at, &ridden).unwrap_err(),
        SpawnRefusal::HasRider
    );

    let broken = VanillaHorse {
        max_health: Some(f32::NAN),
        ..base.clone()
    };
    assert_eq!(
        transitions::from_vanilla(1, 2, at, &broken).unwrap_err(),
        SpawnRefusal::ConversionFailed
    );
    assert_eq!(
        SpawnRefusal::ConversionFailed.source(),
        "CavalryHorseEntity.java:699-700"
    );

    // La conversion valide : santé **plafonnée** (`:722`), colonie posée, non prête.
    let horse = transitions::from_vanilla(1, 2, at, &base).expect("vivante");
    assert_eq!(horse.max_health(), 25.0);
    assert_eq!(horse.health, 25.0, "40 > 25, donc plafonnée");
    assert_eq!(horse.colony_id(), 1);
    assert_eq!(horse.animal_id(), 2);
    assert!(horse.has_animal_data());
    assert!(!horse.is_ready_for_combat());
    assert_eq!(horse.at, at);
}

/// Les quatre propriétés que la conversion pose sur l'entité, nommées par
/// [`transitions::SpawnedFlags`] (`:728-745`).
#[test]
fn the_conversion_flags_are_the_four_java_writes() {
    let vanilla = VanillaHorse {
        alive: true,
        is_vehicle: false,
        tamed: true,
        owner: None,
        temper: 0,
        health: 20.0,
        custom_name: Some("Nuage".to_string()),
        variant: Some([1, 4]),
        max_health: Some(20.0),
        movement_speed: Some(0.3),
        jump_strength: None,
        leash_holder: Some(uid(11)),
    };
    let flags = transitions::SpawnedFlags::of(&vanilla);
    assert!(flags.persistence_required, "`:728`");
    assert_eq!(flags.leashed_to, Some(uid(11)), "`:742-745`");
    assert_eq!(flags.custom_name.as_deref(), Some("Nuage"), "`:737-740`");
    assert_eq!(flags.variant, Some([1, 4]), "`:731-734`");
}

// ---------------------------------------------------------------------------
// transitions.rs — apparaître et s'enregistrer
// ---------------------------------------------------------------------------

/// `aiStep` (`:227-246`) : une bête sans colonie adopte la plus proche, **une seule
/// fois**, et côté serveur seulement.
#[test]
fn the_enrolment_adopts_the_closest_colony_once() {
    let mut horse = CavalryHorse::scene(Pos::new(5, 64, 5), 30.0);
    assert_eq!(horse.enter_world(false, Some(4), 77), Enrolment::Unchanged);
    assert_eq!(horse.colony_id(), 0);

    assert_eq!(
        horse.enter_world(true, None, 77),
        Enrolment::NoColony,
        "`:234-237` sort du tick sans rien faire"
    );
    assert_eq!(horse.colony_id(), 0);

    assert_eq!(
        horse.enter_world(true, Some(4), 77),
        Enrolment::Adopted {
            colony_id: 4,
            animal_id: 77
        }
    );
    assert_eq!(horse.colony_id(), 4);
    assert_eq!(horse.animal_id(), 77);
    assert!(horse.has_animal_data());

    // La deuxième fois, plus rien.
    assert_eq!(horse.enter_world(true, Some(9), 88), Enrolment::Unchanged);
    assert_eq!(horse.colony_id(), 4);
}

/// `AnimalColonyHandler.java:54-84` : deux identifiants nuls ou une colonie
/// inconnue **retirent** la bête.
#[test]
fn the_registration_discards_a_horse_without_ids() {
    let mut horse = CavalryHorse::scene(Pos::new(0, 0, 0), 30.0);
    assert_eq!(
        horse.register_with_colony(true, Some(uid(0))),
        Registration::Discarded(Discard::ZeroColonyId)
    );

    horse.set_colony_id(4);
    assert_eq!(
        horse.register_with_colony(true, Some(uid(0))),
        Registration::Discarded(Discard::ZeroAnimalId)
    );

    horse.set_animal_id(9);
    assert_eq!(
        horse.register_with_colony(false, Some(uid(0))),
        Registration::Discarded(Discard::UnknownColony)
    );
    assert_eq!(Discard::UnknownColony.name(), "unknown_colony");

    // Le registre n'a rien sous l'identifiant 9 (`AnimalManager.java:80`).
    assert_eq!(
        horse.register_with_colony(true, None),
        Registration::Discarded(Discard::UnknownRecord)
    );
    assert_eq!(Discard::UnknownRecord.name(), "unknown_record");

    // L'enregistrement existe, mais il appartient à une autre bête
    // (`AnimalManager.java:89-91`).
    assert_eq!(
        horse.register_with_colony(true, Some(uid(77))),
        Registration::Discarded(Discard::UuidMismatch)
    );
    assert_eq!(Discard::UuidMismatch.name(), "uuid_mismatch");

    // Le sien : enregistrée.
    let mine = horse.uuid;
    assert_eq!(
        horse.register_with_colony(true, Some(mine)),
        Registration::Registered
    );
    assert!(horse.is_registered());
    assert_eq!(
        horse.register_with_colony(true, Some(mine)),
        Registration::AlreadyRegistered
    );
}

/// `registered` n'est pas sauvegardé (`AnimalColonyHandler.java:21`) : après un
/// rechargement, l'enregistrement tourne de nouveau (`:56-59`) — et l'identité de la
/// bête, elle, revient avec l'entité.
#[test]
fn the_registration_runs_again_after_a_reload() {
    let mut horse = managed();
    horse.uuid = uid(9);
    assert_eq!(
        horse.register_with_colony(true, Some(uid(9))),
        Registration::Registered
    );

    // Le rechargement : les deux tags relus dans une bête fraîche, et l'UUID que le
    // moteur rend avec l'entité (il n'est pas dans cet attachement).
    let saved = Saved::of(&horse);
    let entry = Entry::new(9);
    let mut reloaded = CavalryHorse::scene(horse.at, 30.0);
    reloaded.uuid = uid(9);
    assert_eq!(saved.restore_into(&mut reloaded, Some(&entry)), Restored::Bound);
    assert!(!reloaded.is_registered());
    assert_eq!(
        reloaded.register_with_colony(true, Some(uid(9))),
        Registration::Registered
    );
}

// ---------------------------------------------------------------------------
// persistence.rs — la sauvegarde
// ---------------------------------------------------------------------------

/// Les **deux** tags de l'entité font l'aller-retour ; les cinq faits d'`AnimalData`
/// n'y sont pas, et c'est le registre de la colonie qui les porte.
#[test]
fn the_two_entity_tags_come_back_from_the_codec() {
    let horse = managed();
    let saved = Saved::of(&horse);
    assert_eq!(
        saved,
        Saved {
            colony_id: 4,
            animal_id: 9
        }
    );

    let compound = persistence::to_compound(&saved);
    let read = persistence::from_compound(&compound);
    assert_eq!(read, saved);

    // Une bête sans données d'animal ne sauvegarde **pas** d'identifiant : c'est la
    // condition de `:907-910`.
    let bare = CavalryHorse::scene(Pos::new(0, 0, 0), 30.0);
    assert_eq!(Saved::of(&bare).animal_id, 0);
}

/// L'attachement est déclaré et **synchronisé** — les deux entiers sont exactement ce
/// que Java envoie par ses deux `EntityDataAccessor` (`:85-86`).
#[test]
fn the_attachment_is_declared_and_synced_for_the_two_tags() {
    assert_eq!(persistence::CAVALRY_HORSE.namespace, "minecolonies");
    assert_eq!(persistence::CAVALRY_HORSE.name, "cavalry_horse");
    assert!(persistence::CAVALRY_HORSE.codec.is_some());
    assert!(!persistence::CAVALRY_HORSE.copy_on_death, "la bête est la valeur");
    assert!(persistence::CAVALRY_HORSE.sync, "`:85-86` les envoie");
}

/// Les clés sont celles du Java, à la lettre — et les quatre d'`AnimalData` sont
/// **celles du registre**, réutilisées plutôt que réécrites.
#[test]
fn the_keys_are_the_ones_java_writes() {
    use crate::manager_03::animal;
    assert_eq!(spec::TAG_COLONY_ID, "colony");
    assert_eq!(spec::TAG_MANAGED_ANIMALID, "animalid");
    assert_eq!(spec::TAG_OWNER, animal::KEY_OWNER);
    assert_eq!(spec::TAG_COMBAT_COOLDOWN, animal::KEY_COMBAT_COOLDOWN);
    assert_eq!(spec::TAG_MAX_HEALTH, animal::KEY_MAX_HEALTH);
    assert_eq!(spec::TAG_ANIMALHOME, animal::KEY_HOME);
    assert_eq!(animal::KEY_OWNER, "owner");
    assert_eq!(animal::KEY_COMBAT_COOLDOWN, "combatcooldown");
    assert_eq!(animal::KEY_MAX_HEALTH, "maxhealth");
    assert_eq!(animal::KEY_HOME, "animalhome");

    use mod_api::Tag;
    let compound = persistence::to_compound(&Saved::of(&managed()));
    assert!(matches!(
        compound.get(&spec::TAG_COLONY_ID.into()),
        Some(Tag::Int(_))
    ));
    assert!(matches!(
        compound.get(&spec::TAG_MANAGED_ANIMALID.into()),
        Some(Tag::Int(_))
    ));
    // Et rien d'autre : quatre clés seraient quatre copies du registre.
    assert_eq!(compound.len(), 2);
}

/// `CompoundTag.getInt` répond zéro pour un tag d'un autre genre, et
/// `readAdditionalSaveData` (`:930`) tourne ce zéro en « rien à lire ».
#[test]
fn a_wrong_kind_reads_as_zero_like_get_int() {
    use mod_api::{Compound, Tag};
    let data = Compound::from([
        (spec::TAG_COLONY_ID.into(), Tag::String("quatre".into())),
        (spec::TAG_MANAGED_ANIMALID.into(), Tag::List(Vec::new())),
    ]);
    let saved = persistence::from_compound(&data);
    assert_eq!(saved.colony_id, 0);
    assert_eq!(saved.animal_id, 0);
    assert_eq!(saved.reload(), Reload::Nothing);
}

/// `:939-947` : la colonie seule fait **recréer** les données d'animal, donc le
/// réservant et le compte à rebours sont perdus, et la bête revient prête.
#[test]
fn a_reload_without_the_animal_id_makes_fresh_animal_data() {
    let mut horse = managed();
    horse.set_cooldown(25.0);
    horse.set_owner(Some(uid(31)));
    let saved = Saved {
        colony_id: 4,
        animal_id: 0,
    };

    assert_eq!(saved.reload(), Reload::Fresh);
    let mut reloaded = CavalryHorse::scene(horse.at, 30.0);
    assert_eq!(saved.restore_into(&mut reloaded, None), Restored::Fresh);
    assert!(reloaded.has_animal_data());
    assert_eq!(reloaded.animal_id(), 0, "l'identifiant viendra du registre");
    assert_eq!(reloaded.owner(), None, "`AnimalData.java:55`");
    assert_eq!(reloaded.cooldown(), 0.0, "`AnimalData.java:50`");
    assert!(reloaded.is_ready_for_combat(), "et donc prête");
}

/// `:930` : sans tag de colonie, **rien** n'est lu.
#[test]
fn a_reload_without_a_colony_reads_nothing() {
    let horse = managed();
    let saved = Saved {
        colony_id: 0,
        animal_id: 9,
    };
    assert_eq!(saved.reload(), Reload::Nothing);

    let mut reloaded = CavalryHorse::scene(horse.at, 30.0);
    assert_eq!(saved.restore_into(&mut reloaded, None), Restored::Nothing);
    assert_eq!(reloaded.colony_id(), 0);
    assert!(!reloaded.has_animal_data());
    // Et le tick suivant adoptera la colonie la plus proche.
    assert_eq!(
        reloaded.enter_world(true, Some(8), 12),
        Enrolment::Adopted {
            colony_id: 8,
            animal_id: 12
        }
    );
}

/// Les quatre faits d'`AnimalData` que la bête ne porte pas **reviennent du
/// registre** : le réservant, le compte à rebours, l'écurie, et rien d'autre.
#[test]
fn the_registry_gives_back_the_four_facts_of_animal_data() {
    let saved = Saved {
        colony_id: 4,
        animal_id: 9,
    };
    let mut entry = Entry::new(9);
    entry.uuid = Some(uid(9));
    entry.owner = Some(uid(31));
    entry.combat_cooldown = 7.5;
    entry.home = Some([-4, 70, 1_204]);

    let mut horse = CavalryHorse::scene(Pos::new(0, 64, 0), 30.0);
    assert_eq!(saved.restore_into(&mut horse, Some(&entry)), Restored::Bound);
    assert_eq!(horse.colony_id(), 4);
    assert_eq!(horse.animal_id(), 9);
    assert_eq!(horse.owner(), Some(uid(31)));
    assert!((horse.cooldown() - 7.5).abs() < 1e-6);
    assert_eq!(horse.home(), Some(Pos::new(-4, 70, 1_204)));
    // La santé maximale **n'est pas** reprise de l'entrée : `AnimalData.java:290`
    // l'écrase avec celle de l'entité au moment où le registre lie la bête.
    assert_eq!(horse.max_health(), 30.0);
}

/// `AnimalManager.java:80` : un identifiant que le registre ne connaît pas. La bête
/// se recharge quand même, et c'est son **enregistrement** qui la retire.
#[test]
fn a_record_the_registry_does_not_have_is_named() {
    let saved = Saved {
        colony_id: 4,
        animal_id: 9,
    };
    let mut horse = CavalryHorse::scene(Pos::new(0, 64, 0), 30.0);
    horse.uuid = uid(9);
    assert_eq!(saved.restore_into(&mut horse, None), Restored::NotFound);
    assert_eq!(
        horse.register_with_colony(true, None),
        Registration::Discarded(Discard::UnknownRecord)
    );
}

/// **La preuve que la fenêtre d'attente ne survit pas** : `lastDismountTime` n'est
/// pas sauvegardé (`:143`), et `ReturnToStableGoal.java:136` teste `> 0` — donc une
/// bête rechargée rentre tout de suite.
#[test]
fn the_linger_is_lost_by_a_reload_so_the_horse_leaves_at_once() {
    let mut horse = with_stable(50.0);
    horse.set_last_dismount(Some(10_000));
    assert_eq!(
        horse.wants_to_return_home(10_500),
        Err(ReturnRefusal::Lingering)
    );

    let saved = Saved::of(&horse);
    let mut entry = Entry::new(9);
    entry.home = Some([120, 70, -30]);
    let mut reloaded = CavalryHorse::scene(horse.at, 30.0);
    reloaded.home_is_stable = true;
    reloaded.distance_to_home_sqr = horse.distance_to_home_sqr;
    assert_eq!(saved.restore_into(&mut reloaded, Some(&entry)), Restored::Bound);
    assert_eq!(reloaded.home(), horse.home(), "l'écurie revient du registre");

    assert_eq!(reloaded.last_dismount(), None, "le champ revient à -1");
    assert_eq!(
        reloaded.wants_to_return_home(10_500),
        Ok(horse.home().expect("une écurie"))
    );
}

/// La réservation, elle, **survit** : le réservant est dans le registre
/// (`AnimalData.java:157-160`) alors que son compteur n'est pas sauvegardé — donc
/// elle repart pour 200 ticks.
#[test]
fn the_reservation_survives_a_reload_but_its_counter_does_not() {
    let mut horse = managed();
    horse.reserve(uid(31)).expect("des données d'animal");
    horse.set_reservation_ticks(150);
    assert_eq!(
        horse.reservation(),
        Some(Reservation {
            by: uid(31),
            ticks: 150
        })
    );

    let saved = Saved::of(&horse);
    let mut entry = Entry::new(9);
    entry.owner = Some(uid(31));
    let mut reloaded = CavalryHorse::scene(horse.at, 30.0);
    assert_eq!(saved.restore_into(&mut reloaded, Some(&entry)), Restored::Bound);
    assert_eq!(reloaded.owner(), Some(uid(31)));
    assert_eq!(
        reloaded.reservation(),
        Some(Reservation {
            by: uid(31),
            ticks: 0
        }),
        "le compteur repart de zéro"
    );
    // Donc 202 ticks de plus avant la levée.
    for tick in 0..201 {
        assert!(!reloaded.tick(tick, true, None, 0.0, false).reservation_expired);
    }
    assert!(reloaded.tick(201, true, None, 0.0, false).reservation_expired);
}

/// Le codec de l'attachement et les deux fonctions publiques disent la même chose :
/// un codec dont les deux moitiés divergeraient sauvegarderait une bête et en
/// relirait une autre.
#[test]
fn the_codec_and_the_public_functions_agree() {
    let horse = managed();
    let saved = Saved::of(&horse);
    let compound = persistence::to_compound(&saved);
    assert_eq!(persistence::from_compound(&compound), saved);

    // Et par le rechargement complet : les deux tags reviennent, le registre rend le
    // reste.
    let entry = Entry::new(9);
    let mut reloaded = CavalryHorse::scene(horse.at, 30.0);
    assert_eq!(saved.restore_into(&mut reloaded, Some(&entry)), Restored::Bound);
    assert_eq!(Saved::of(&reloaded), saved);
}
