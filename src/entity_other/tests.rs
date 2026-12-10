//! Les tests des trois entités d'effet : la flèche, la flèche enflammée, la potion.
//!
//! Chaque attente cite la ligne Java qui la tranche. Les tests qui décrivent un
//! **défaut** du Java (la portée de seize qui vaut quatre, `MIN_DURATION` morte, les
//! dégâts perce-armure qui dépendent de la vitesse, la flèche qui naît un bloc
//! au-dessus du point de visée) le disent dans leur nom, pour qu'on ne les lise pas
//! comme une envie du port.

use super::*;
use crate::entity_ai::threat::EntityId;
use crate::entity_ai::JobKind;

/// La flèche elle-même, quand une source de dégât la nomme.
const ARROW: EntityId = EntityId(9);
/// Le lanceur.
const SHOOTER: EntityId = EntityId(3);
/// Une cible qui n'est pas un joueur.
const ZOMBIE: EntityId = EntityId(21);
/// Une seconde cible vivante.
const CITIZEN: EntityId = EntityId(22);
/// La seule classe que la branche perce-armure accepte (`:100`).
const PLAYER: EntityId = EntityId(23);

/// Une cible vivante et affectable, à cette position.
fn candidate(id: EntityId, at: [f64; 3]) -> Candidate {
    Candidate {
        id,
        pos: at,
        affected_by_potions: true,
    }
}

/// La même, morte : `isAffectedByPotions()` faux (`:85`).
fn dead_candidate(id: EntityId, at: [f64; 3]) -> Candidate {
    Candidate {
        id,
        pos: at,
        affected_by_potions: false,
    }
}

/// La réponse d'un druide, ou l'échec du test avec le nom du refus.
fn applied(answer: Answer) -> Splash {
    match answer {
        Answer::Applied(splash) => splash,
        Answer::Refused(refusal) => panic!("refused: {}", refusal.name()),
    }
}

// ---------------------------------------------------------------------------
// 1. La flèche personnalisée
// ---------------------------------------------------------------------------

#[test]
fn the_two_lifetimes_are_ten_and_two_seconds_with_their_lines() {
    // `MAX_LIVE_TIME = 10 * 20` (`:29`), `GROUND_LIVE_TIME = 2 * 20` (`:34`).
    assert_eq!(arrow::MAX_LIVE_TIME.v(), 200);
    assert_eq!(
        arrow::MAX_LIVE_TIME.source,
        "core/entity/other/CustomArrowEntity.java:29"
    );
    assert_eq!(arrow::GROUND_LIVE_TIME.v(), 40);
    assert_eq!(
        arrow::GROUND_LIVE_TIME.source,
        "core/entity/other/CustomArrowEntity.java:34"
    );
    // `waterInertia = 0.6f` (`:44`), `inflate(0.06D)` (`:150`).
    assert!((arrow::DEFAULT_WATER_INERTIA.v() - 0.6).abs() < 1e-12);
    assert!((arrow::FALL_INFLATE.v() - 0.06).abs() < 1e-12);
}

#[test]
fn an_arrow_in_flight_dies_on_its_two_hundred_and_second_tick() {
    // `if (this.tickCount > MAX_LIVE_TIME)` (`:177`), strict, lu **avant**
    // `super.tick()` : au n-ième appel le compteur vaut n-1, donc 201 ticks de vol
    // complets et la disparition au 202e appel.
    let mut arrow = Arrow::new(Some(SHOOTER), 10.0);
    let mut calls = 0;
    while calls < 201 {
        assert_eq!(arrow.tick(false), Tick::Ticked);
        calls += 1;
    }
    assert_eq!(arrow.counters(), (201, 0));
    assert_eq!(
        arrow.tick(false),
        Tick::Removed(Expiry::TooOld { tick_count: 201 })
    );
}

#[test]
fn an_arrow_in_the_ground_dies_after_forty_ticks_of_ground_time() {
    // `if (this.inGroundTime > GROUND_LIVE_TIME)` (`:183`).
    let mut arrow = Arrow::new(None, 10.0);
    let mut calls = 0;
    while calls < 41 {
        assert_eq!(arrow.tick(true), Tick::Ticked);
        calls += 1;
    }
    assert_eq!(arrow.counters(), (41, 41));
    assert_eq!(
        arrow.tick(true),
        Tick::Removed(Expiry::Stuck { in_ground_time: 41 })
    );
}

#[test]
fn the_flight_lifetime_is_checked_before_the_ground_one() {
    // `:177` sort avant `:183` : une flèche qui a dépassé les deux est « trop
    // vieille », pas « plantée ».
    assert_eq!(
        arrow::expiry(201, 41),
        Some(Expiry::TooOld { tick_count: 201 })
    );
    assert_eq!(
        arrow::expiry(201, 0),
        Some(Expiry::TooOld { tick_count: 201 })
    );
    assert_eq!(
        arrow::expiry(0, 41),
        Some(Expiry::Stuck { in_ground_time: 41 })
    );
    // Les deux comparaisons sont strictes : à la borne, elle vit encore.
    assert_eq!(arrow::expiry(200, 40), None);
}

#[test]
fn the_ground_counter_restarts_at_zero_when_the_arrow_leaves_the_ground() {
    // Règle vanilla (`AbstractArrow.tick` : `inGroundTime = 0` dans la branche
    // `else`), que ce fichier cite par classe et non par ligne.
    let mut arrow = Arrow::new(None, 1.0);
    for _ in 0..10 {
        arrow.tick(true);
    }
    assert_eq!(arrow.counters().1, 10);
    assert_eq!(arrow.tick(false), Tick::Ticked);
    assert_eq!(arrow.counters(), (11, 0));
}

#[test]
fn the_compensation_gives_back_the_damage_the_ai_set() {
    // Vanilla multiplie par la vitesse : 10 à la vitesse 4 vaut 40.
    assert_eq!(arrow::arrow_damage(4.0, 10.0), 40);
    // `:91-95` divise avant, donc le produit retombe sur 10.
    assert_eq!(arrow::compensated_base(4.0, 10.0), 2.5);
    assert_eq!(arrow::compensated_damage(4.0, 10.0), 10);
    // Trois vitesses, un seul résultat : c'est toute la classe.
    assert_eq!(arrow::compensated_damage(2.0, 7.0), 7);
    assert_eq!(arrow::compensated_damage(0.5, 7.0), 7);
    assert_eq!(arrow::compensated_damage(4.0, 7.0), 7);
}

#[test]
fn a_motionless_arrow_deals_nothing_at_all() {
    // `if (f != 0)` (`:92`) saute la division, donc la base reste 10 et vanilla
    // calcule `ceil(0 * 10) = 0`. Une flèche plantée qui touche ne frappe pas.
    assert_eq!(arrow::compensated_base(0.0, 10.0), 10.0);
    assert_eq!(arrow::compensated_damage(0.0, 10.0), 0);
    assert_eq!(arrow::arrow_damage(0.0, 10.0), 0);
}

#[test]
fn a_speed_under_the_float_floor_is_no_speed() {
    // `(float) this.getDeltaMovement().length()` (`:91`) : 1e-50 sous-déborde en
    // `0.0f`, donc la branche « pas de division » est prise et le coup vaut zéro.
    assert_eq!(arrow::speed(1e-50), 0.0);
    assert_eq!(arrow::compensated_base(1e-50, 10.0), 10.0);
    assert_eq!(arrow::compensated_damage(1e-50, 10.0), 0);
}

#[test]
fn an_armour_piercing_arrow_hurts_a_player_before_the_vanilla_blow() {
    // `:97-115` : un `hurt` direct, puis `setBaseDamage(0)` — donc `super` frappe 0.
    let mut arrow = Arrow::new(Some(SHOOTER), 20.0);
    arrow.set_player_armor_pierce();
    let blow = arrow.on_hit_entity(Target::Player(PLAYER), 4.0);
    let pierce = blow.pierce.expect("a player hit");
    assert_eq!(pierce.target, PLAYER);
    assert!((pierce.amount - 5.0).abs() < 1e-6, "20 / 4, la base réduite");
    assert_eq!(pierce.source, ArrowSource::Shooter(SHOOTER));
    assert_eq!(blow.damage, 0, "la base est vidée avant `super`");
    assert_eq!(blow.restored, 20.0);
    assert_eq!(arrow.base_damage(), 20.0, "et remise en place (`:120`)");
}

#[test]
fn an_armour_piercing_arrow_leaves_other_targets_to_vanilla() {
    // `:100` — `player instanceof Player` : un zombie prend le coup vanilla, une
    // seule fois, à la valeur de l'IA.
    let mut arrow = Arrow::new(Some(SHOOTER), 20.0);
    arrow.set_player_armor_pierce();
    let blow = arrow.on_hit_entity(Target::Other(ZOMBIE), 4.0);
    assert!(blow.pierce.is_none());
    assert_eq!(blow.damage, 20);
    assert!(blow.lands());
}

#[test]
fn the_pierce_damage_is_the_speed_scaled_value_and_that_is_java_s_defect() {
    // `:112` lit `getBaseDamage()` **après** la division de `:94` et `:120` ne
    // restaure qu'ensuite : un joueur encaisse `base / vitesse`, exactement
    // l'échelle que la classe existe pour supprimer, alors qu'un zombie encaisse
    // `base`. Le défaut est conservé, pas corrigé.
    let mut fast = Arrow::new(None, 20.0);
    fast.set_player_armor_pierce();
    let on_player = fast.on_hit_entity(Target::Player(PLAYER), 4.0);
    assert!((on_player.pierce.expect("pierce").amount - 5.0).abs() < 1e-6);

    let mut other = Arrow::new(None, 20.0);
    other.set_player_armor_pierce();
    let on_zombie = other.on_hit_entity(Target::Other(ZOMBIE), 4.0);
    assert_eq!(on_zombie.damage, 20);

    let mut slow = Arrow::new(None, 20.0);
    slow.set_player_armor_pierce();
    let slow_hit = slow.on_hit_entity(Target::Player(PLAYER), 1.0);
    assert!(
        (slow_hit.pierce.expect("pierce").amount - 20.0).abs() < 1e-6,
        "une flèche lente donne la base entière : le joueur voit la vitesse"
    );
}

#[test]
fn the_pierce_source_names_the_shooter_or_the_arrow_itself() {
    // `:104-111` — deux branches, une par valeur de `getOwner()`.
    let mut with = Arrow::new(Some(SHOOTER), 4.0);
    with.set_player_armor_pierce();
    let hit = with.on_hit_entity(Target::Player(PLAYER), 2.0);
    let pierce = hit.pierce.expect("pierce");
    assert_eq!(
        pierce.source.hurt_arguments(ARROW),
        (arrow::ARROW_DAMAGE_TYPE, ARROW, SHOOTER),
        "la flèche est l'entité directe, le lanceur la cause"
    );

    let mut without = Arrow::new(None, 4.0);
    without.set_player_armor_pierce();
    let hit = without.on_hit_entity(Target::Player(PLAYER), 2.0);
    let pierce = hit.pierce.expect("pierce");
    assert_eq!(pierce.source, ArrowSource::TheArrowItself);
    assert_eq!(pierce.source.hurt_arguments(ARROW).2, ARROW);
    assert_eq!(pierce.source.source(), "CustomArrowEntity.java:106");
}

#[test]
fn the_hit_callback_fires_once_and_only_when_it_answers_true() {
    // `:121-124` — `if (callback != null && callback.test(...)) callback = null;`
    let mut arrow = Arrow::new(None, 10.0);
    assert!(!arrow.callback_armed(), "aucun rappel au départ (`:49`)");
    arrow.set_on_hit_callback();
    let blow = arrow.on_hit_entity(Target::Other(ZOMBIE), 2.0);
    assert_eq!(
        blow.callback,
        Some(Callback {
            target: ZOMBIE,
            base_damage: 10.0
        })
    );
    arrow.answer_callback(false);
    assert!(arrow.callback_armed(), "un `false` le laisse en place");
    arrow.answer_callback(true);
    assert!(!arrow.callback_armed(), "un `true` l'efface");
    let second = arrow.on_hit_entity(Target::Other(ZOMBIE), 2.0);
    assert_eq!(second.callback, None);
}

#[test]
fn the_callback_sees_the_base_damage_the_ai_set_not_the_reduced_one() {
    // `:120` restaure **avant** `:121` : `RangeCombatAI.java:303` multiplie
    // `arrow.getBaseDamage()` dans le rappel, et c'est 20 qu'il lit, pas 5.
    let mut arrow = Arrow::new(None, 20.0);
    arrow.set_on_hit_callback();
    let blow = arrow.on_hit_entity(Target::Other(ZOMBIE), 4.0);
    assert_eq!(blow.callback.expect("offert").base_damage, 20.0);
}

#[test]
fn a_custom_arrow_is_never_written_and_is_discarded_when_read() {
    // `save` rend `false` (`:163-166`), `load` appelle `discard()` (`:168-172`).
    assert!(!arrow::saves());
    assert!(arrow::discards_on_load());
}

#[test]
fn an_arrow_falls_only_from_a_box_that_holds_no_collision() {
    // `:145-160`.
    assert!(!Arrow::should_fall(false, false), "pas au sol : rien à faire");
    assert!(!Arrow::should_fall(true, true), "une collision la garde plantée");
    assert!(Arrow::should_fall(true, false));
    let box3 = Arrow::fall_box([1.0, 64.0, -2.0]);
    assert!((box3[0][1] - 63.94).abs() < 1e-9);
    assert!((box3[1][1] - 64.06).abs() < 1e-9);
    assert!((box3[1][0] - 1.06).abs() < 1e-9);
    // La même boîte dans la forme que `level_has_collisions` attend
    // (`host/levels.rs:698`) : la question de Java est donc **lisible**.
    let aabb = Arrow::fall_aabb([1.0, 64.0, -2.0]);
    let expected = [0.94, 63.94, -2.06, 1.06, 64.06, -1.94];
    let mut axis = 0;
    while axis < 6 {
        assert!(
            (aabb[axis] - expected[axis]).abs() < 1e-9,
            "axe {axis}: {} au lieu de {}",
            aabb[axis],
            expected[axis]
        );
        axis += 1;
    }
}

#[test]
fn the_water_inertia_starts_at_vanilla_s_value_and_the_setter_is_the_only_way() {
    // `:44`, `:71-83`, `:140-143` — aucun setter ne remet le drapeau à faux.
    let mut arrow = Arrow::new(None, 1.0);
    assert!((arrow.water_inertia() - 0.6).abs() < 1e-12);
    arrow.set_water_inertia(0.99);
    assert!((arrow.water_inertia() - 0.99).abs() < 1e-12);
    assert!(!arrow.pierces_players());
    arrow.set_player_armor_pierce();
    assert!(arrow.pierces_players());
}

#[test]
fn a_blow_that_neither_pierces_nor_damages_lands_nothing() {
    let mut arrow = Arrow::new(None, 10.0);
    assert!(arrow.on_hit_entity(Target::Other(ZOMBIE), 2.0).lands());
    let still = arrow.on_hit_entity(Target::Other(ZOMBIE), 0.0);
    assert!(!still.lands(), "une flèche à l'arrêt frappe zéro");
}

// ---------------------------------------------------------------------------
// 2. La flèche enflammée
// ---------------------------------------------------------------------------

#[test]
fn a_fire_arrow_is_born_at_the_shooter_s_eyes_minus_a_tenth() {
    // `:27` — `setPos(shooter.getX(), shooter.getEyeY() - (double) 0.1F, shooter.getZ())`.
    let shooter = Shooter {
        feet: [10.0, 64.0, -3.0],
        eye_y: 65.62,
    };
    let at = fire_arrow::place(Some(shooter)).expect("un lanceur");
    assert_eq!(at[0], 10.0);
    assert_eq!(at[2], -3.0);
    assert!((at[1] - (65.62 - fire_arrow::EYE_DROP as f64)).abs() < 1e-12);
    // Le littéral Java est un `float` : `(double) 0.1F` n'est pas `0.1`.
    assert!((fire_arrow::EYE_DROP as f64 - 0.1).abs() > 1e-10);
    assert!((fire_arrow::EYE_DROP_DOUBLE.v() - 0.10000000149011612).abs() < 1e-18);
}

#[test]
fn a_fire_arrow_without_a_shooter_refuses_instead_of_throwing_null() {
    // `:24` marque le paramètre `@Nullable` et `:27` le déréférence : Java lève une
    // `NullPointerException`. Le port refuse par un nom.
    let refusal = fire_arrow::place(None).expect_err("aucun lanceur");
    assert_eq!(refusal, FireArrowRefusal::NoShooter);
    assert_eq!(refusal.name(), "entity_other.fire_arrow.no_shooter");
    assert_eq!(refusal.source(), "FireArrowEntity.java:24-27");
}

#[test]
fn a_fire_arrow_leaves_exactly_one_of_the_mods_firearrows() {
    // `:34` — `new ItemStack(ModItems.firearrow, 1)`.
    let stack = fire_arrow::pickup_item().expect("la table d'items a la ligne");
    assert_eq!(stack.item, "minecolonies:firearrow");
    assert_eq!(stack.count, 1);
    // La ligne est celle que `ModItemsInitializer.java:263` enregistre.
    assert_eq!(
        crate::items::get("firearrow").map(crate::items::full_id),
        Some(stack.item)
    );
}

#[test]
fn a_fire_arrow_obeys_the_custom_arrow_s_lifetimes() {
    // `FireArrowEntity extends CustomArrowEntity` (`:16`) : le port n'a pas
    // d'héritage, donc la flèche enflammée enveloppe un `Arrow` — et meurt pareil.
    let mut fire = FireArrow::new(None, 10.0);
    let mut calls = 0;
    while calls < 201 {
        assert_eq!(fire.arrow_mut().tick(false), Tick::Ticked);
        calls += 1;
    }
    assert_eq!(fire.arrow().counters(), (201, 0));
    assert_eq!(
        fire.arrow_mut().tick(false),
        Tick::Removed(Expiry::TooOld { tick_count: 201 })
    );
}

// ---------------------------------------------------------------------------
// 3. La potion du druide — la zone
// ---------------------------------------------------------------------------

#[test]
fn the_splash_box_is_four_by_two_by_four_and_reaches_further_up() {
    // `getBoundingBox().inflate(4, 2, 4)` (`:79`) autour d'une boîte de 0,25 posée
    // sur la position.
    let [min, max] = potion::splash_box([0.0, 64.0, 0.0]);
    assert!((min[0] - -4.125).abs() < 1e-9);
    assert!((max[0] - 4.125).abs() < 1e-9);
    assert!((min[2] - -4.125).abs() < 1e-9);
    assert!((max[2] - 4.125).abs() < 1e-9);
    assert!((min[1] - 62.0).abs() < 1e-9);
    assert!((max[1] - 66.25).abs() < 1e-9);
    // Deux en dessous, deux et quart au-dessus : l'asymétrie est la hauteur de la
    // potion elle-même, que `SPLASH_HEIGTH` ne montre pas.
    assert!(64.0 - min[1] < max[1] - 64.0);
}

#[test]
fn the_entity_box_is_centred_horizontally_and_sits_on_its_position() {
    // `.sized(0.25F, 0.25F)` (`EntityInitializer.java:207`) : boîte vanilla, centrée
    // en x/z, assise en y.
    let [min, max] = potion::potion_box([1.0, 64.0, 2.0]);
    assert!((min[0] - 0.875).abs() < 1e-9);
    assert!((max[0] - 1.125).abs() < 1e-9);
    assert!((min[1] - 64.0).abs() < 1e-9);
    assert!((max[1] - 64.25).abs() < 1e-9);
}

#[test]
fn a_target_whose_box_only_touches_the_splash_box_is_not_in_it() {
    // `AABB.intersects` est strict sur les six faces, comme `host/levels.rs:308-313`
    // le documente : « Face-only contact does not intersect ».
    let box3 = potion::splash_box([0.0, 64.0, 0.0]);
    let touching = [[4.125, 62.0, -0.3], [4.725, 63.8, 0.3]];
    assert!(!potion::overlaps(box3, touching), "contact de face seulement");
    let inside = [[4.0, 62.0, -0.3], [4.6, 63.8, 0.3]];
    assert!(potion::overlaps(box3, inside));
}

#[test]
fn the_height_of_the_splash_is_two_below_and_two_and_a_quarter_above() {
    let box3 = potion::splash_box([0.0, 64.0, 0.0]);
    // Une cible debout sur la potion.
    assert!(potion::overlaps(
        box3,
        [[-0.3, 64.0, -0.3], [0.3, 65.8, 0.3]]
    ));
    // Trois blocs au-dessus : sa boîte ne rencontre plus celle du jet.
    assert!(!potion::overlaps(
        box3,
        [[-0.3, 67.0, -0.3], [0.3, 68.8, 0.3]]
    ));
    // En dessous, la marge est de deux blocs : une tête à 62,5 est encore dedans.
    assert!(potion::overlaps(
        box3,
        [[-0.3, 61.0, -0.3], [0.3, 62.5, 0.3]]
    ));
}

// ---------------------------------------------------------------------------
// 4. La potion du druide — qui est touché, et pourquoi pas
// ---------------------------------------------------------------------------

#[test]
fn the_three_non_druid_owners_get_no_splash_at_all() {
    // `:76-78` — trois termes, un seul laisse passer. Java sort sans un mot ; le
    // port nomme les trois sorties.
    let payload = [Carried::new(EffectKind::MovementSlowdown, 200, 0)];
    let candidates = [candidate(ZOMBIE, [0.0, 64.0, 0.0])];
    let cases = [
        (
            Owner::NotACitizen,
            PotionRefusal::NotACitizen,
            "entity_other.potion.not_a_citizen",
        ),
        (
            Owner::Unwired,
            PotionRefusal::Unwired,
            "entity_other.potion.unwired",
        ),
        (
            Owner::NotADruid(JobKind::Guard),
            PotionRefusal::NotADruid {
                job: JobKind::Guard,
            },
            "entity_other.potion.not_a_druid",
        ),
    ];
    for (owner, expected, name) in cases {
        let answer = potion::resolve(
            [0.0, 64.0, 0.0],
            owner,
            None,
            &payload,
            potion::any,
            &candidates,
        );
        assert_eq!(answer, Answer::Refused(expected));
        assert_eq!(answer.name(), "entity_other.potion.refused");
        assert_eq!(expected.name(), name);
    }
}

#[test]
fn a_dead_target_is_skipped_before_the_range_is_even_read() {
    // `:85` passe avant `:88` : la cible morte **et** hors portée est « morte ».
    let payload = [Carried::new(EffectKind::Weakness, 100, 0)];
    let candidates = [dead_candidate(ZOMBIE, [100.0, 64.0, 0.0])];
    let splash = applied(potion::resolve(
        [0.0, 64.0, 0.0],
        Owner::Druid,
        None,
        &payload,
        potion::any,
        &candidates,
    ));
    assert!(splash.touches.is_empty());
    assert_eq!(splash.skips.len(), 1);
    assert_eq!(splash.skips[0].name(), "entity_other.potion.dead");
    assert_eq!(splash.skips[0].source(), "DruidPotionEntity.java:85");
}

#[test]
fn the_range_is_four_blocks_because_sixteen_is_squared() {
    // `MAX_DISTANCE = 16.0D` (`:41`) comparée à `distanceSqr` (`:88`) : la portée est
    // la racine de seize. `FALLOFF_DIVISOR` vaut quatre, et c'est un littéral de
    // `:90`, pas `SPLASH_SIZE` — mais les deux nombres se répondent.
    assert_eq!(
        potion::MAX_DISTANCE.v(),
        potion::FALLOFF_DIVISOR.v() * potion::FALLOFF_DIVISOR.v()
    );
    let payload = [Carried::new(EffectKind::Weakness, 100, 0)];
    let reach = |x: f64| {
        let candidates = [candidate(ZOMBIE, [x, 64.0, 0.0])];
        applied(potion::resolve(
            [0.0, 64.0, 0.0],
            Owner::Druid,
            None,
            &payload,
            potion::any,
            &candidates,
        ))
    };
    assert_eq!(reach(3.9).touches.len(), 1);
    assert_eq!(reach(4.0).touches.len(), 0, "16.0 >= 16.0, le test est strict");
    assert_eq!(reach(4.1).touches.len(), 0);
    assert_eq!(reach(4.0).skips[0].name(), "entity_other.potion.too_far");
    assert_eq!(reach(4.0).skips[0].source(), "DruidPotionEntity.java:88");
}

#[test]
fn the_falloff_is_one_at_the_potion_and_half_at_two_blocks() {
    // `1.0D - Math.sqrt(distanceSq) / 4.0D` (`:90`).
    assert!((potion::falloff(0.0) - 1.0).abs() < 1e-12);
    assert!((potion::falloff(4.0) - 0.5).abs() < 1e-12, "sqrt(4) = 2");
    assert!((potion::falloff(15.99) - (1.0 - 15.99_f64.sqrt() / 4.0)).abs() < 1e-12);
    assert!(potion::falloff(15.99) > 0.0, "positive jusqu'au bord de la zone");
}

#[test]
fn a_timed_effect_at_the_edge_of_the_splash_lasts_zero_ticks() {
    // `MIN_DURATION = 20` (`:46`) n'est lu nulle part : `(int)(d1 * durée)` (`:106`)
    // peut donc valoir zéro, et `living_add_effect` accepte une durée nulle.
    assert_eq!(potion::MIN_DURATION.v(), 20);
    let payload = [Carried::new(EffectKind::Weakness, 200, 0)];
    let candidates = [candidate(ZOMBIE, [3.99, 64.0, 0.0])];
    let splash = applied(potion::resolve(
        [0.0, 64.0, 0.0],
        Owner::Druid,
        None,
        &payload,
        potion::any,
        &candidates,
    ));
    match splash.touches[0] {
        Touch::Timed { ticks, .. } => {
            assert_eq!(ticks, 0, "1 - 3.99/4 = 0,0025 ; 0,0025 × 200 = 0,5, tronqué");
            assert!(potion::MIN_DURATION.v() as i32 > ticks);
        }
        Touch::Instant { .. } => panic!("weakness n'est pas instantanée"),
    }
}

#[test]
fn an_instant_effect_ignores_its_duration_and_takes_the_factor() {
    // `:100-103` — `effect.isInstantenous()` : la durée de l'instance n'est jamais lue.
    let payload = [Carried::new(EffectKind::Heal, 200, 2)];
    let candidates = [candidate(ZOMBIE, [2.0, 64.0, 0.0])];
    let splash = applied(potion::resolve(
        [0.0, 64.0, 0.0],
        Owner::Druid,
        None,
        &payload,
        potion::any,
        &candidates,
    ));
    assert_eq!(splash.touches.len(), 1);
    match splash.touches[0] {
        Touch::Instant {
            effect,
            amplifier,
            factor,
            ..
        } => {
            assert_eq!(effect, EffectKind::Heal);
            assert_eq!(amplifier, 2, "gotMaterial ? 2 : 0 (DruidCombatAI.java:161)");
            assert!((factor - 0.5).abs() < 1e-12, "1 - 2/4");
        }
        Touch::Timed { .. } => panic!("heal est instantané"),
    }
    assert_eq!(splash.touches[0].name(), "entity_other.potion.instant");
    assert_eq!(splash.touches[0].source(), "DruidPotionEntity.java:102");
}

#[test]
fn a_direct_hit_takes_the_full_strength_but_never_outside_the_range() {
    // `:91-94` — `if (livingentity == entity) d1 = 1.0D`, **à l'intérieur** du test
    // de portée de `:88` : la touche directe ne rattrape pas une cible trop loin.
    let payload = [Carried::new(EffectKind::MovementSlowdown, 100, 0)];
    let near = [candidate(ZOMBIE, [3.0, 64.0, 0.0])];
    let splash = applied(potion::resolve(
        [0.0, 64.0, 0.0],
        Owner::Druid,
        Some(ZOMBIE),
        &payload,
        potion::any,
        &near,
    ));
    match splash.touches[0] {
        Touch::Timed { ticks, .. } => assert_eq!(ticks, 100, "d1 forcé à 1,0"),
        Touch::Instant { .. } => panic!("weakness n'est pas instantanée"),
    }

    let far = [candidate(ZOMBIE, [5.0, 64.0, 0.0])];
    let outside = applied(potion::resolve(
        [0.0, 64.0, 0.0],
        Owner::Druid,
        Some(ZOMBIE),
        &payload,
        potion::any,
        &far,
    ));
    assert!(outside.touches.is_empty());
    assert_eq!(outside.skips[0].name(), "entity_other.potion.too_far");
}

#[test]
fn the_effects_fall_entity_by_entity_then_effect_by_effect() {
    // `:83` (entités) et `:95` (effets) sont imbriquées dans cet ordre : l'entité est
    // la boucle **extérieure**.
    let payload = [
        Carried::new(EffectKind::MovementSlowdown, 100, 0),
        Carried::new(EffectKind::Weakness, 100, 0),
    ];
    let candidates = [
        candidate(ZOMBIE, [1.0, 64.0, 0.0]),
        candidate(CITIZEN, [2.0, 64.0, 0.0]),
    ];
    let splash = applied(potion::resolve(
        [0.0, 64.0, 0.0],
        Owner::Druid,
        None,
        &payload,
        potion::any,
        &candidates,
    ));
    let order: Vec<(u32, EffectKind)> = splash
        .touches
        .iter()
        .map(|touch| (touch.target().0, touch.effect()))
        .collect();
    assert_eq!(
        order,
        vec![
            (ZOMBIE.0, EffectKind::MovementSlowdown),
            (ZOMBIE.0, EffectKind::Weakness),
            (CITIZEN.0, EffectKind::MovementSlowdown),
            (CITIZEN.0, EffectKind::Weakness),
        ]
    );
    assert_eq!(splash.targets(), vec![ZOMBIE, CITIZEN]);
}

#[test]
fn the_predicate_can_refuse_one_effect_and_let_the_other_through() {
    // `:98` — le prédicat reçoit **l'effet aussi**, donc le tri est par couple
    // (entité, effet) et non par entité.
    let payload = [
        Carried::new(EffectKind::DamageBoost, 100, 0),
        Carried::new(EffectKind::MovementSlowdown, 100, 0),
    ];
    let candidates = [candidate(ZOMBIE, [1.0, 64.0, 0.0])];
    let only_support = |_: EntityId, effect: EffectKind| {
        !matches!(effect, EffectKind::MovementSlowdown)
    };
    let splash = applied(potion::resolve(
        [0.0, 64.0, 0.0],
        Owner::Druid,
        None,
        &payload,
        only_support,
        &candidates,
    ));
    assert_eq!(splash.touches.len(), 1);
    assert_eq!(splash.touches[0].effect(), EffectKind::DamageBoost);
    assert_eq!(
        splash.skips[0],
        Skip::Vetoed {
            target: ZOMBIE,
            effect: EffectKind::MovementSlowdown
        }
    );
    assert_eq!(splash.skips[0].name(), "entity_other.potion.vetoed");
    assert_eq!(splash.skips[0].source(), "DruidPotionEntity.java:98");
}

#[test]
fn a_timed_effect_keeps_the_flags_of_its_instance_and_the_icon_follows_visibility() {
    // `:107-111` — le constructeur à cinq arguments de `MobEffectInstance` passe
    // `visible` deux fois : `showIcon` suit la visibilité (règle vanilla, §6).
    let mut carried = Carried::new(EffectKind::Weakness, 100, 1);
    carried.visible = false;
    let candidates = [candidate(ZOMBIE, [0.0, 64.0, 0.0])];
    let splash = applied(potion::resolve(
        [0.0, 64.0, 0.0],
        Owner::Druid,
        None,
        &[carried],
        potion::any,
        &candidates,
    ));
    match splash.touches[0] {
        Touch::Timed {
            ambient,
            visible,
            show_icon,
            amplifier,
            ticks,
            ..
        } => {
            assert!(ambient);
            assert!(!visible);
            assert!(!show_icon);
            assert_eq!(amplifier, 1);
            assert_eq!(ticks, 100);
        }
        Touch::Instant { .. } => panic!("weakness n'est pas instantanée"),
    }
}

// ---------------------------------------------------------------------------
// 5. La potion du druide — le jet
// ---------------------------------------------------------------------------

#[test]
fn the_potion_is_born_one_block_above_the_thrower_s_feet() {
    // `setPos(thrower.getX(), thrower.getY() + 1, thrower.getZ())` (`:155`).
    let shot = potion::throw_at(
        [10.0, 64.0, -3.0],
        [12.0, 64.0, -3.0],
        65.62,
        [0.0, 0.0, 0.0],
        0.5,
        9.9,
        0.5,
    );
    assert_eq!(shot.spawn, [10.0, 65.0, -3.0]);
    assert_eq!(shot.power, 0.5);
    assert_eq!(shot.inaccuracy, 9.9);
    assert_eq!(potion::POTION_VELOCITY.v(), 0.5);
    // `:157` — le son part des **pieds** du lanceur, un bloc sous la potion.
    assert_eq!(shot.sound_at, [10.0, 64.0, -3.0]);
    assert_eq!(shot.sound_volume, 1.0);
    assert_eq!(potion::WITCH_THROW_SOUND, "minecraft:entity.witch.throw");
}

#[test]
fn the_aim_starts_from_the_feet_while_the_potion_starts_one_block_higher() {
    // `:162-164` soustraient `thrower.getY()`, `:155` ajoute 1 : le vecteur de visée
    // ne part pas de l'endroit où la potion apparaît.
    let thrower = [0.0, 64.0, 0.0];
    let shot = potion::throw_at(
        thrower,
        [0.0, 64.0, 10.0],
        65.62,
        [0.0, 0.0, 0.0],
        0.5,
        1.0,
        0.0,
    );
    let expected = 65.62 - potion::AIM_DROP.v() - 64.0 + 0.2 * 10.0;
    assert!((shot.aim[1] - expected).abs() < 1e-9);
    assert_eq!(shot.spawn[1] - thrower[1], 1.0);
    assert!((shot.horizontal_distance() - 10.0).abs() < 1e-9);
}

#[test]
fn the_arc_grows_with_the_horizontal_distance_only() {
    // `y + distance * 0.2` (`:167`), où `distance` est horizontale (`:165`).
    let thrower = [0.0, 64.0, 0.0];
    let near = potion::throw_at(
        thrower,
        [0.0, 64.0, 2.0],
        65.62,
        [0.0, 0.0, 0.0],
        0.5,
        1.0,
        0.0,
    );
    let far = potion::throw_at(
        thrower,
        [0.0, 64.0, 20.0],
        65.62,
        [0.0, 0.0, 0.0],
        0.5,
        1.0,
        0.0,
    );
    assert!((far.aim[1] - near.aim[1] - 0.2 * 18.0).abs() < 1e-9);
    // Une cible plus haute ne change que le terme de hauteur, pas l'arc.
    let high = potion::throw_at(
        thrower,
        [0.0, 74.0, 20.0],
        75.62,
        [0.0, 0.0, 0.0],
        0.5,
        1.0,
        0.0,
    );
    assert!((high.aim[1] - far.aim[1] - 10.0).abs() < 1e-9);
}

#[test]
fn a_vertical_target_movement_is_ignored_while_a_horizontal_one_moves_the_aim() {
    // `:159-164` — le mouvement de la cible entre dans `x` et `z`, jamais dans `y`.
    let thrower = [0.0, 64.0, 0.0];
    let still = potion::throw_at(
        thrower,
        [4.0, 64.0, 0.0],
        65.62,
        [0.0, 0.0, 0.0],
        0.5,
        1.0,
        0.0,
    );
    let falling = potion::throw_at(
        thrower,
        [4.0, 64.0, 0.0],
        65.62,
        [0.0, -0.078, 0.0],
        0.5,
        1.0,
        0.0,
    );
    assert_eq!(falling.aim, still.aim, "une cible qui tombe est visée immobile");
    let walking = potion::throw_at(
        thrower,
        [4.0, 64.0, 0.0],
        65.62,
        [0.5, 0.0, 0.25],
        0.5,
        1.0,
        0.0,
    );
    assert!((walking.aim[0] - still.aim[0] - 0.5).abs() < 1e-9);
    assert!(walking.aim[1] > still.aim[1], "l'arc a grandi avec la distance");
}

#[test]
fn the_throw_pitch_runs_from_point_eight_to_one_point_two() {
    // `0.8F + thrower.getRandom().nextFloat() * 0.4F` (`:157`), et `nextFloat()` est
    // dans [0, 1).
    let pitch = |roll: f32| {
        potion::throw_at(
            [0.0, 64.0, 0.0],
            [0.0, 64.0, 10.0],
            65.62,
            [0.0, 0.0, 0.0],
            0.5,
            1.0,
            roll,
        )
        .pitch
    };
    assert!((pitch(0.0) - 0.8).abs() < 1e-6);
    assert!((pitch(0.5) - 1.0).abs() < 1e-6);
    assert!((pitch(0.99) - 1.196).abs() < 1e-5);
}

// ---------------------------------------------------------------------------
// 6. Le module : les types enregistrés et les noms
// ---------------------------------------------------------------------------

#[test]
fn the_three_entity_types_are_the_ones_java_registers() {
    // `EntityInitializer.java:189`, `:196`, `:203`.
    assert_eq!(
        ENTITY_TYPES,
        [
            "minecolonies:firearrow",
            "minecolonies:mcnormalarrow",
            "minecolonies:druidpotion"
        ]
    );
    // La table de rendu les connaît déjà : une faute de frappe ici échoue au test au
    // lieu de produire une entité que le client ne dessine pas.
    for id in ENTITY_TYPES {
        assert!(
            crate::render::entities::renderer_for(id).is_some(),
            "{id} n'a pas de ligne de rendu"
        );
    }
}

#[test]
fn every_name_the_module_can_produce_is_namespaced_and_unique() {
    let names = vec![
        Expiry::TooOld { tick_count: 201 }.name(),
        Expiry::Stuck {
            in_ground_time: 41,
        }
        .name(),
        FireArrowRefusal::NoShooter.name(),
        PotionRefusal::NotACitizen.name(),
        PotionRefusal::Unwired.name(),
        PotionRefusal::NotADruid {
            job: JobKind::Worker,
        }
        .name(),
        Skip::Dead { target: ZOMBIE }.name(),
        Skip::TooFar {
            target: ZOMBIE,
            distance_sq: 20.0,
        }
        .name(),
        Skip::Vetoed {
            target: ZOMBIE,
            effect: EffectKind::Heal,
        }
        .name(),
        Touch::Timed {
            target: ZOMBIE,
            effect: EffectKind::Heal,
            ticks: 0,
            amplifier: 0,
            ambient: true,
            visible: true,
            show_icon: true,
        }
        .name(),
        Touch::Instant {
            target: ZOMBIE,
            effect: EffectKind::Heal,
            amplifier: 0,
            factor: 1.0,
        }
        .name(),
        Answer::Refused(PotionRefusal::NotACitizen).name(),
        Answer::Applied(Splash::default()).name(),
    ];
    let mut seen = std::collections::BTreeSet::new();
    let mut axis = 0;
    while axis < names.len() {
        let name = names[axis];
        assert!(name.starts_with("entity_other."), "{name} n'est pas préfixé");
        assert!(seen.insert(name), "{name} sert deux fois");
        axis += 1;
    }
    assert_eq!(names.len(), 13, "une ligne par nom que ce module sait rendre");
}

#[test]
fn every_refusal_can_name_the_java_line_that_decides_it() {
    assert_eq!(
        Expiry::TooOld { tick_count: 201 }.source(),
        "CustomArrowEntity.java:177"
    );
    assert_eq!(
        Expiry::Stuck {
            in_ground_time: 41
        }
        .source(),
        "CustomArrowEntity.java:183"
    );
    assert_eq!(
        PotionRefusal::NotADruid {
            job: JobKind::Guard
        }
        .source(),
        "DruidPotionEntity.java:77"
    );
    assert_eq!(
        PotionRefusal::Unwired.source(),
        "DruidPotionEntity.java:77"
    );
    assert_eq!(
        Skip::TooFar {
            target: ZOMBIE,
            distance_sq: 16.0
        }
        .source(),
        "DruidPotionEntity.java:88"
    );
    assert_eq!(
        Touch::Timed {
            target: ZOMBIE,
            effect: EffectKind::Heal,
            ticks: 0,
            amplifier: 0,
            ambient: true,
            visible: true,
            show_icon: true,
        }
        .source(),
        "DruidPotionEntity.java:107"
    );
    assert_eq!(ArrowSource::TheArrowItself.source(), "CustomArrowEntity.java:106");
    assert_eq!(ArrowSource::Shooter(SHOOTER).source(), "CustomArrowEntity.java:110");
}

#[test]
fn the_druid_tables_are_four_support_and_two_adverse_effects() {
    // `SUPPORT_EFFECTS` (`DruidCombatAI.java:56`), `ADVERSE_EFFECTS` (`:61`).
    assert_eq!(
        SUPPORT_EFFECTS,
        [
            EffectKind::DamageBoost,
            EffectKind::Saturation,
            EffectKind::Heal,
            EffectKind::DamageResistance
        ]
    );
    assert_eq!(
        ADVERSE_EFFECTS,
        [EffectKind::MovementSlowdown, EffectKind::Weakness]
    );
    assert_eq!(
        SUPPORT_EFFECTS.map(EffectKind::java),
        [
            "MobEffects.DAMAGE_BOOST",
            "MobEffects.SATURATION",
            "MobEffects.HEAL",
            "MobEffects.DAMAGE_RESISTANCE"
        ]
    );
    assert_eq!(
        ADVERSE_EFFECTS.map(EffectKind::java),
        ["MobEffects.MOVEMENT_SLOWDOWN", "MobEffects.WEAKNESS"]
    );
    // Un seul des six est instantané, et c'est le soin.
    assert!(EffectKind::Heal.is_instant());
    for other in [
        EffectKind::DamageBoost,
        EffectKind::Saturation,
        EffectKind::DamageResistance,
        EffectKind::MovementSlowdown,
        EffectKind::Weakness,
    ] {
        assert!(!other.is_instant(), "{} est temporisé", other.java());
    }
    assert_eq!(EffectKind::Weakness.table(), "DruidCombatAI.java:61");
    assert_eq!(EffectKind::Heal.table(), "DruidCombatAI.java:56");
}

#[test]
fn the_druid_tables_agree_with_the_job_rules_tables() {
    // Les deux tables vivent en deux endroits : ici, l'ordre est celui que
    // `nextInt(gotMaterial ? 4 : 1)` tire (`DruidCombatAI.java:157`, `:152`), et
    // dans les règles du métier de druide (`src/jobs/kinds/militaire.rs:208`,
    // `:212`, mêmes lignes Java). Aucun appelant ne relie encore les deux — voir
    // M-8 dans `super::` — donc une divergence silencieuse est exactement le
    // défaut que ce test doit rendre bruyant le jour du branchement.
    use crate::jobs::kinds::militaire::{DRUID_ADVERSE_EFFECTS, DRUID_SUPPORT_EFFECTS};
    let snake = |kind: EffectKind| -> String {
        kind.java()
            .strip_prefix("MobEffects.")
            .expect("chaque effet du druide est une constante MobEffects")
            .to_ascii_lowercase()
    };
    assert_eq!(SUPPORT_EFFECTS.len(), DRUID_SUPPORT_EFFECTS.len());
    for (kind, named) in SUPPORT_EFFECTS.iter().zip(DRUID_SUPPORT_EFFECTS.iter()) {
        assert_eq!(snake(*kind).as_str(), *named, "soutien, ordre compris");
    }
    assert_eq!(ADVERSE_EFFECTS.len(), DRUID_ADVERSE_EFFECTS.len());
    for (kind, named) in ADVERSE_EFFECTS.iter().zip(DRUID_ADVERSE_EFFECTS.iter()) {
        assert_eq!(snake(*kind).as_str(), *named, "néfaste, ordre compris");
    }
}

#[test]
fn the_splash_lists_each_target_once_even_with_three_effects() {
    // `Splash::targets` sert la question « qui a été touché », pas « combien de
    // fois » : trois effets sur une entité donnent une cible.
    let payload = [
        Carried::new(EffectKind::DamageBoost, 100, 0),
        Carried::new(EffectKind::Saturation, 100, 0),
        Carried::new(EffectKind::Heal, 100, 0),
    ];
    let candidates = [
        candidate(ZOMBIE, [1.0, 64.0, 0.0]),
        dead_candidate(CITIZEN, [1.0, 64.0, 0.0]),
    ];
    let splash = applied(potion::resolve(
        [0.0, 64.0, 0.0],
        Owner::Druid,
        None,
        &payload,
        potion::any,
        &candidates,
    ));
    assert_eq!(splash.targets(), vec![ZOMBIE], "la morte n'est pas une cible");
    assert_eq!(splash.touches.len(), 3);
    assert_eq!(splash.skips.len(), 1);
    assert!(Owner::Druid.is_druid());
    assert!(!Owner::Unwired.is_druid());
}
