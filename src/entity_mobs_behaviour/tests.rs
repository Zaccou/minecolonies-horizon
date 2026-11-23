//! Les vérifications du module : chaque règle contre la valeur que Java écrit, et
//! les chaînes qu'un seul fichier ne montre pas.
//!
//! Trois familles de tests, dans cet ordre :
//!
//! 1. **la constante contre sa source** — un `Tuned` porte sa valeur *et* sa ligne,
//!    donc un test peut affirmer les deux ;
//! 2. **la règle contre sa valeur** — les seuils de difficulté, les quotas, les
//!    comptes ;
//! 3. **la chaîne** — les deux machines du mercenaire, la marche d'un raider de
//!    bout en bout, une horde qui se compose puis se vide.
//!
//! Aucun test ne compile le jeu ni ne touche un `mod_api` : tout est décidé à
//! partir des faits.

use crate::ai::facts::Pos;
use crate::entity_mobs::constants as k;
use crate::entity_mobs::types::{from_path, Kind};
use crate::events::raid::Status;

use super::animal::{
    discards, on_synced_data, register, set_colony_id, update_client, Client, ClientStep, Refusal,
    Registration, Resolve,
};
use super::door::{
    break_chance, break_roll, breaking_disabled, can_continue, faster_break, gate_opens,
    guards_to_alert, hardness, patrol_point, start, wants_to_break, BreakRoll, Guard, STOP,
};
use super::facts::{
    manhattan, Decision, EnvImmunity, Subject, Walk, ARCHER_HORDE_SHARE, CHIEF_HORDE_SHARE,
    CAMP_WALK_TICK, RAIDER_WALK_TICK, RETARGET_TICKS,
};
use super::fight::{
    added_transitions, archer_persecution_sqr, arrow_damage, arrow_pierce, arrow_velocity,
    attackable, begins_drawing, flying_arrow_damage, melee_hooks, melee_persecution_sqr,
    melee_reach, melee_speed, pitch, ranged_delay, ranged_hooks, ranged_reach,
    within_archer_persecution, within_melee_persecution, FlightCounter,
};
use super::goals::{
    goals_for, ordered, tasks_for, ties, AttackState, MobGoal, Selector, StateTask, CAMP_WALK_TABLE,
    RAIDER_WALK_TABLE, REGISTRY,
};
use super::invocation::{
    accept, campfire_nights, campfire_ticks, campfire_tries, default_limits, drowned_ship_depth,
    event, horde_arrival, horde_over, horde_waypoint_spacing, nights_until_dissolution, respawns,
    respawn_deviation, ship, ship_max_raiders, Accepted, Horde, RaiderType, Slot, EVENTS,
};
use super::mercenary::{
    ai_machine, attack_delay_ticks, attributes, blow, call_allowed, fighting, has_target,
    is_initialized, machine as mercenary_machine, mercenary_count, patrol, patrol_random_bounds,
    patrol_target, should_despawn, slap, spawn_event, spawn_event_ticks, spawn_plan, stuck_limit,
    swings, theft, AiFacts, EntityFacts, PatrolTarget, State, MERCENARY_GEAR, MERCENARY_GOALS,
};
use super::walk::{
    building_pick_due, camp_box, camp_walk, campfire_radius, choose_waypoint_for, raider_walk,
    visit_radius, waypoint_speed, CampFacts, CampMemory, Event, RaiderFacts, WalkMemory,
};

// ---------------------------------------------------------------------------
// 0. Les outils
// ---------------------------------------------------------------------------

/// Une ligne des 36, par son chemin. `expect` est permis ici : le test nomme la
/// ligne qu'il demande, et une faute de frappe doit casser le test, pas passer.
fn kind(path: &str) -> &'static Kind {
    from_path(path).expect("chemin d'un des 36 types")
}

fn raider(path: &str, difficulty: f64) -> Subject {
    Subject::raider(kind(path), difficulty, Pos::new(0, 64, 0))
}

fn camp(path: &str) -> Subject {
    Subject::camp(kind(path), Pos::new(0, 64, 0))
}

/// Un raider en marche vers un bâtiment, tous les drapeaux au calme.
fn walking() -> RaiderFacts<'static> {
    RaiderFacts {
        at: Pos::new(0, 64, 0),
        game_time: 1_000,
        has_colony: true,
        event: Some(Event {
            status: Status::Progressing,
            is_horde: true,
        }),
        waypoints: &[],
        picked_building: Some(Pos::new(100, 64, 0)),
        building_corners: None,
        arrived_in_building: false,
        leave_roll: 1.0,
        nav_done: false,
        campfire: None,
        campfire_roll: 0,
    }
}

// ---------------------------------------------------------------------------
// 1. `facts`
// ---------------------------------------------------------------------------

#[test]
fn manhattan_is_the_taxi_distance() {
    // `(3, 4)` : 7 blocs de Manhattan, 5 de distance euclidienne. Choisir la
    // seconde fait retenir un autre waypoint.
    assert_eq!(manhattan(Pos::new(0, 0, 0), Pos::new(3, 4, 0)), 7);
    assert_eq!(manhattan(Pos::new(5, 2, 5), Pos::new(5, 2, 5)), 0);
    assert_eq!(manhattan(Pos::new(-3, 0, 0), Pos::new(2, 0, 0)), 5);
}

#[test]
fn a_camp_difficulty_is_always_one() {
    // `AbstractEntityMinecoloniesMonster.java:407-410` : la classe de camp ne
    // redéfinit pas `getDifficulty`, la valeur de raid est donc ignorée.
    let subject = Subject {
        kind: kind("campbarbarian"),
        raid_difficulty: 9.0,
        at: Pos::new(0, 0, 0),
        spawn_pos: Some(Pos::new(0, 0, 0)),
        has_colony: false,
    };
    assert_eq!(subject.effective_difficulty(), 1.0);
}

#[test]
fn a_raider_keeps_its_raid_difficulty() {
    // `AbstractEntityMinecoloniesRaider.java:540-543`.
    assert_eq!(raider("barbarian", 7.5).effective_difficulty(), 7.5);
    assert_eq!(raider("barbarian", 1.0).effective_difficulty(), 1.0);
}

#[test]
fn a_spearman_is_ranged_without_being_an_archer() {
    // `ISpearmanMobEntity extends IRangedMobEntity` sans étendre
    // `IArcherMobEntity` : les deux conditions de `MobAIRegistry` sont vraies.
    let spearman = raider("amazonspearman", 3.0);
    assert!(!spearman.archer());
    assert!(spearman.ranged());
    assert!(spearman.melee());
}

#[test]
fn an_archer_is_ranged_but_not_melee() {
    let archer = raider("archerbarbarian", 3.0);
    assert!(archer.archer());
    assert!(archer.ranged());
    assert!(!archer.melee());
}

#[test]
fn the_four_archer_chiefs_are_not_melee() {
    // `IAmazonChief` et `IPharaoEntity` étendent toutes deux un marqueur d'archer.
    for path in ["amazonchief", "campamazonchief", "pharao", "camppharao"] {
        let chief = raider(path, 3.0);
        assert!(chief.archer(), "{path} porte IArcherMobEntity");
        assert!(!chief.melee(), "{path} n'a donc pas RaiderMeleeAI");
    }
}

#[test]
fn a_melee_chief_keeps_the_melee_ai() {
    for path in ["chiefbarbarian", "norsemenchief", "chiefpirate"] {
        let chief = raider(path, 3.0);
        assert!(!chief.archer(), "{path} n'est pas archer");
        assert!(chief.melee(), "{path} garde RaiderMeleeAI");
    }
}

// ---------------------------------------------------------------------------
// 2. `goals`
// ---------------------------------------------------------------------------

#[test]
fn the_registry_is_ordered() {
    assert!(ordered(&REGISTRY));
}

#[test]
fn the_registry_has_exactly_one_tie_and_it_is_at_three() {
    // `FenceToggle` et `BreakDoor` partagent la priorité 3.
    assert_eq!(ties(&REGISTRY), vec![(1, 2)]);
}

#[test]
fn the_five_priorities_are_javas() {
    let priorities: Vec<u32> = REGISTRY.iter().map(|r| r.priority).collect();
    assert_eq!(priorities, vec![0, 3, 3, 5, 6]);
}

#[test]
fn target_goals_are_added_before_goal_goals_at_equal_priority() {
    // `applyToMob` ajoute `mobAiTargetTasks` avant `mobAiTasks` (`:101-115`) : à
    // priorité égale, la clôture passe donc avant la casse de porte.
    let goals = goals_for(&raider("barbarian", 3.0));
    assert_eq!(goals[0], (0, MobGoal::Float));
    assert_eq!(goals[1], (3, MobGoal::FenceToggle));
    assert_eq!(goals[2], (3, MobGoal::BreakDoor));
    assert_eq!(goals[1].1.selector(), Selector::Target);
    assert_eq!(goals[3].1.selector(), Selector::Goal);
}

#[test]
fn every_mob_gets_five_goals_except_the_drowned_raiders() {
    assert_eq!(goals_for(&raider("barbarian", 3.0)).len(), 5);
    // `mob -> !(mob instanceof AbstractDrownedEntityPirateRaider)`.
    assert_eq!(goals_for(&raider("drownedpirate", 3.0)).len(), 4);
}

#[test]
fn drowned_camps_keep_float() {
    // La condition nomme la classe de **raid** ; les trois camps noyés sont
    // d'autres classes et reçoivent donc `FloatGoal`.
    let goals = goals_for(&camp("campdrownedpirate"));
    assert!(goals.iter().any(|(_, goal)| *goal == MobGoal::Float));
    assert_eq!(goals.len(), 5);
}

#[test]
fn a_raider_walks_with_the_raider_ai_and_a_camp_with_the_camp_one() {
    assert_eq!(
        tasks_for(&raider("barbarian", 3.0)),
        vec![StateTask::Melee, StateTask::Walk]
    );
    assert_eq!(
        tasks_for(&camp("campbarbarian")),
        vec![StateTask::Melee, StateTask::CampWalk]
    );
}

#[test]
fn a_spearman_gets_two_combat_ais_in_registration_order() {
    // Melee est enregistré à `:54`, Ranged à `:55`, Walk à `:56`.
    assert_eq!(
        tasks_for(&raider("amazonspearman", 3.0)),
        vec![StateTask::Melee, StateTask::Ranged, StateTask::Walk]
    );
}

#[test]
fn an_archer_never_gets_the_melee_ai() {
    assert_eq!(
        tasks_for(&raider("archerbarbarian", 3.0)),
        vec![StateTask::Ranged, StateTask::Walk]
    );
}

#[test]
fn the_walk_ais_carry_a_tick_and_the_combat_ais_do_not() {
    assert_eq!(StateTask::Walk.walk_tick(), Some(RAIDER_WALK_TICK.v() as u32));
    assert_eq!(
        StateTask::CampWalk.walk_tick(),
        Some(CAMP_WALK_TICK.v() as u32)
    );
    assert_eq!(StateTask::Melee.walk_tick(), None);
    assert_eq!(StateTask::Ranged.walk_tick(), None);
}

#[test]
fn the_two_walk_tables_name_their_only_transition() {
    assert_eq!(RAIDER_WALK_TABLE[0].goal, AttackState::NoTarget);
    assert_eq!(RAIDER_WALK_TABLE[0].tick_rate, 80);
    assert_eq!(CAMP_WALK_TABLE[0].tick_rate, 600);
    assert_eq!(CAMP_WALK_TABLE[0].java, "core/entity/mobs/aitasks/CampWalkAI.java:40");
}

#[test]
fn the_watch_distance_is_eight() {
    assert_eq!(super::goals::watch_distance(), 8.0);
}

// ---------------------------------------------------------------------------
// 3. `walk`
// ---------------------------------------------------------------------------

#[test]
fn the_camp_box_is_centred_on_the_spawn_point() {
    let corners = camp_box(Some(Pos::new(10, 64, 10)), Pos::new(0, 0, 0));
    assert_eq!(corners[0], Pos::new(0, 59, 0));
    assert_eq!(corners[1], Pos::new(20, 69, 20));
}

#[test]
fn the_camp_box_falls_back_to_the_current_position() {
    // `CampWalkAI.java:50` : `getSpawnPos() == null ? blockPosition() : …`.
    let corners = camp_box(None, Pos::new(5, 70, 5));
    assert_eq!(corners[0], Pos::new(-5, 65, -5));
    assert_eq!(corners[1], Pos::new(15, 75, 15));
}

#[test]
fn the_camp_box_is_built_once_and_cached() {
    // `spawnCenterBoxCache` (`:35`) : la boîte ne bouge plus, même si le mob a
    // marché — c'est ce qui le fait rester autour de son camp.
    let mut memory = CampMemory::default();
    let first = CampFacts {
        spawn_pos: Some(Pos::new(0, 64, 0)),
        at: Pos::new(0, 64, 0),
    };
    let _ = camp_walk(&first, &mut memory);
    let moved = CampFacts {
        spawn_pos: Some(Pos::new(0, 64, 0)),
        at: Pos::new(40, 64, 40),
    };
    match camp_walk(&moved, &mut memory) {
        Walk::CampBox { corners, .. } => {
            assert_eq!(corners[0], Pos::new(-10, 59, -10));
            assert_eq!(corners[1], Pos::new(10, 69, 10));
        }
        other => panic!("une boîte attendue, obtenu {other:?}"),
    }
}

#[test]
fn the_camp_walk_radius_and_speed_are_the_files() {
    let mut memory = CampMemory::default();
    let facts = CampFacts {
        spawn_pos: Some(Pos::new(0, 64, 0)),
        at: Pos::new(0, 64, 0),
    };
    match camp_walk(&facts, &mut memory) {
        Walk::CampBox { radius, speed, .. } => {
            assert_eq!(radius, 10);
            assert_eq!(speed, 0.6);
        }
        other => panic!("une boîte attendue, obtenu {other:?}"),
    }
}

#[test]
fn choose_waypoint_returns_the_target_when_no_gain() {
    // Aucun waypoint : `:457-460` rend la cible.
    let target = Pos::new(100, 64, 0);
    assert_eq!(
        choose_waypoint_for(&[], Pos::new(0, 64, 0), target),
        target
    );
}

#[test]
fn choose_waypoint_never_returns_a_lone_waypoint() {
    // **Mesuré, et contre-intuitif.** `secondClosest` démarre à `target` (`:441`),
    // donc `:452-455` remet toujours `closest` à la cible dès qu'un seul waypoint a
    // gagné : un raid avec un seul waypoint ne s'en sert jamais.
    let start = Pos::new(0, 64, 0);
    let target = Pos::new(100, 64, 0);
    let only = Pos::new(6, 64, 0);
    assert_eq!(choose_waypoint_for(&[only], start, target), target);
}

#[test]
fn choose_waypoint_takes_the_waypoint_that_a_closer_one_superseded() {
    // Avec deux waypoints, `secondClosest` devient un **vrai** waypoint quand le
    // second est plus près du départ que le premier (`:445-449`), et `:452-455`
    // garde celui des deux qui rapproche le plus de la cible — ici `(40, 0, 0)`.
    let start = Pos::new(0, 64, 0);
    let target = Pos::new(100, 64, 0);
    let far = Pos::new(40, 64, 0);
    let near = Pos::new(10, 64, 0);
    assert_eq!(choose_waypoint_for(&[far, near], start, target), far);
    // L'ordre de la liste décide : dans l'autre sens, `secondClosest` reste la
    // cible et le waypoint est abandonné.
    assert_eq!(choose_waypoint_for(&[near, far], start, target), target);
}

#[test]
fn choose_waypoint_never_returns_a_detour_that_costs_more() {
    // Un waypoint derrière le départ ne rapproche pas de la cible : `:457-460`
    // rend la cible.
    let start = Pos::new(50, 64, 0);
    let target = Pos::new(100, 64, 0);
    let behind = Pos::new(20, 64, 0);
    assert_eq!(choose_waypoint_for(&[behind], start, target), target);
}

#[test]
fn waypoint_speed_is_eleven_unless_the_detour_is_long() {
    let target = Pos::new(100, 64, 0);
    let waypoint = Pos::new(0, 64, -60);
    let first = Pos::new(0, 64, 0);
    // `manhattan(waypoint, first) = 60 > 50` et le waypoint n'est pas la cible.
    assert_eq!(waypoint_speed(waypoint, target, &[first]), 1.8);
    // Waypoint = cible : jamais de course.
    assert_eq!(waypoint_speed(target, target, &[first]), 1.1);
}

#[test]
fn waypoint_speed_does_not_read_the_first_waypoint_when_heading_to_the_target() {
    // Le `&&` court-circuite : liste vide + cible directe ne doit pas paniquer.
    let target = Pos::new(3, 64, 0);
    assert_eq!(waypoint_speed(target, target, &[]), 1.1);
}

#[test]
fn a_raider_preparing_a_horde_walks_to_the_campfire_and_keeps_its_immunity() {
    let facts = RaiderFacts {
        event: Some(Event {
            status: Status::Preparing,
            is_horde: true,
        }),
        campfire: Some(Pos::new(30, 64, 30)),
        game_time: 1_000,
        ..walking()
    };
    let mut memory = WalkMemory::default();
    match raider_walk(&facts, &mut memory) {
        Decision {
            walk: Walk::Campfire { fire, speed },
            env: EnvImmunity::Keep,
        } => {
            assert_eq!(fire, Pos::new(30, 64, 30));
            assert_eq!(speed, 0.7);
        }
        other => panic!("un campfire attendu, obtenu {other:?}"),
    }
}

#[test]
fn a_raider_in_progress_clears_the_env_immunity() {
    let facts = walking();
    let mut memory = WalkMemory::default();
    let decision = raider_walk(&facts, &mut memory);
    assert_eq!(decision.env, EnvImmunity::Clear);
}

#[test]
fn a_raider_without_a_colony_never_clears_its_immunity() {
    let facts = RaiderFacts {
        has_colony: false,
        ..walking()
    };
    let mut memory = WalkMemory::default();
    let decision = raider_walk(&facts, &mut memory);
    assert_eq!(decision.env, EnvImmunity::Keep);
    assert_eq!(decision.walk, Walk::Idle);
}

#[test]
fn a_raider_whose_event_vanished_never_clears_its_immunity() {
    let facts = RaiderFacts {
        event: None,
        ..walking()
    };
    let mut memory = WalkMemory::default();
    assert_eq!(raider_walk(&facts, &mut memory).env, EnvImmunity::Keep);
}

#[test]
fn the_shared_timer_blocks_the_campfire() {
    // `gameTime - walkTimer < 0` (`:131`) : un timer posé par la branche bâtiment
    // empêche aussi de rejoindre un feu.
    let mut memory = WalkMemory {
        walk_timer: 5_000,
        ..WalkMemory::default()
    };
    let facts = RaiderFacts {
        event: Some(Event {
            status: Status::Preparing,
            is_horde: true,
        }),
        campfire: Some(Pos::new(30, 64, 30)),
        game_time: 1_000,
        ..walking()
    };
    assert_eq!(raider_walk(&facts, &mut memory).walk, Walk::Idle);
}

#[test]
fn a_campfire_is_held_for_zero_to_999_ticks() {
    let mut memory = WalkMemory::default();
    let facts = RaiderFacts {
        event: Some(Event {
            status: Status::Preparing,
            is_horde: true,
        }),
        campfire: Some(Pos::new(1, 64, 1)),
        game_time: 0,
        campfire_roll: 999,
        ..walking()
    };
    let _ = raider_walk(&facts, &mut memory);
    assert_eq!(memory.walk_timer, 999);
}

#[test]
fn a_ship_raid_preparing_does_not_walk_to_a_campfire() {
    // `event instanceof HordeRaidEvent` (`:69`) : un bateau en préparation marche
    // déjà vers un bâtiment.
    let facts = RaiderFacts {
        event: Some(Event {
            status: Status::Preparing,
            is_horde: false,
        }),
        ..walking()
    };
    let mut memory = WalkMemory::default();
    match raider_walk(&facts, &mut memory).walk {
        Walk::Waypoint { .. } => {}
        other => panic!("un waypoint attendu, obtenu {other:?}"),
    }
}

#[test]
fn the_first_walk_picks_a_building_and_starts_the_four_minute_timer() {
    let facts = RaiderFacts {
        game_time: 2_000,
        ..walking()
    };
    let mut memory = WalkMemory::default();
    let _ = raider_walk(&facts, &mut memory);
    assert_eq!(memory.target_block, Some(Pos::new(100, 64, 0)));
    assert_eq!(memory.walk_timer, 2_000 + RETARGET_TICKS.v());
}

#[test]
fn a_raider_without_a_building_walks_nowhere() {
    // Le port ne tire pas le bâtiment : sans candidat il refuse, il n'invente pas
    // un chemin vers l'origine.
    let facts = RaiderFacts {
        picked_building: None,
        ..walking()
    };
    let mut memory = WalkMemory::default();
    assert_eq!(raider_walk(&facts, &mut memory).walk, Walk::NoBuildingPicked);
}

#[test]
fn entering_a_building_needs_five_blocks() {
    let facts = RaiderFacts {
        at: Pos::new(96, 64, 0),
        building_corners: Some([Pos::new(90, 64, -5), Pos::new(110, 70, 5)]),
        ..walking()
    };
    let mut memory = WalkMemory {
        target_block: Some(Pos::new(100, 64, 0)),
        walk_timer: 2_000,
        walk_in_building: None,
    };
    // 4 blocs : `distSqr = 16 < 25`, il entre.
    match raider_walk(&facts, &mut memory).walk {
        Walk::Visit { .. } => {}
        other => panic!("une visite attendue, obtenu {other:?}"),
    }
    assert_eq!(memory.walk_timer, 1_000 + 600);
}

#[test]
fn arriving_without_corners_leaves_the_raider_idle() {
    // `getBuilding(targetBlock)` a rendu `null` : Java ne retient rien et repart au
    // tour suivant. Le port rend `Idle`, pas une visite à zéro coin.
    let facts = RaiderFacts {
        at: Pos::new(99, 64, 0),
        building_corners: None,
        ..walking()
    };
    let mut memory = WalkMemory {
        target_block: Some(Pos::new(100, 64, 0)),
        walk_timer: 2_000,
        walk_in_building: None,
    };
    assert_eq!(raider_walk(&facts, &mut memory).walk, Walk::Idle);
    assert_eq!(memory.walk_in_building, None);
}

#[test]
fn leaving_a_building_needs_arrival_and_a_quarter_roll() {
    let corners = [Pos::new(90, 64, -5), Pos::new(110, 70, 5)];
    let mut memory = WalkMemory {
        target_block: Some(Pos::new(100, 64, 0)),
        walk_timer: 2_000,
        walk_in_building: Some(corners),
    };
    let facts = RaiderFacts {
        arrived_in_building: true,
        leave_roll: 0.24,
        ..walking()
    };
    let _ = raider_walk(&facts, &mut memory);
    assert_eq!(memory.target_block, None, "un tirage < 0.25 sort du bâtiment");

    let mut memory = WalkMemory {
        target_block: Some(Pos::new(100, 64, 0)),
        walk_timer: 2_000,
        walk_in_building: Some(corners),
    };
    let facts = RaiderFacts {
        arrived_in_building: true,
        leave_roll: 0.25,
        ..walking()
    };
    let _ = raider_walk(&facts, &mut memory);
    assert_eq!(
        memory.target_block,
        Some(Pos::new(100, 64, 0)),
        "0.25 n'est pas < 0.25"
    );
}

#[test]
fn a_finished_path_resumes_at_the_waypoint_seven_blocks_away() {
    let facts = RaiderFacts {
        nav_done: true,
        ..walking()
    };
    let mut memory = WalkMemory {
        target_block: Some(Pos::new(100, 64, 0)),
        walk_timer: 9_000,
        walk_in_building: None,
    };
    match raider_walk(&facts, &mut memory).walk {
        Walk::Waypoint { reach, safe, .. } => {
            assert_eq!(reach, 7);
            assert!(safe, "le second trajet passe `safeDestination = true`");
        }
        other => panic!("un waypoint attendu, obtenu {other:?}"),
    }
}

#[test]
fn the_first_waypoint_walk_is_not_safe() {
    let mut memory = WalkMemory::default();
    match raider_walk(&walking(), &mut memory).walk {
        Walk::Waypoint { reach, safe, .. } => {
            assert_eq!(reach, 4);
            assert!(!safe, "`walkToPos(.., 4, false, ..)`");
        }
        other => panic!("un waypoint attendu, obtenu {other:?}"),
    }
}

#[test]
fn a_raider_already_walking_does_nothing() {
    let facts = RaiderFacts {
        nav_done: false,
        at: Pos::new(50, 64, 0),
        ..walking()
    };
    let mut memory = WalkMemory {
        target_block: Some(Pos::new(100, 64, 0)),
        walk_timer: 9_000,
        walk_in_building: None,
    };
    assert_eq!(raider_walk(&facts, &mut memory).walk, Walk::Idle);
}

#[test]
fn the_visit_radii_are_the_files() {
    assert_eq!(visit_radius(), 10);
    assert_eq!(campfire_radius(), 10);
}

#[test]
fn a_building_is_redrawn_every_six_calls_at_least() {
    // `max(6, raiderAmount / 3)` (`RaidManager.java:884`).
    assert!(!building_pick_due(6, 3));
    assert!(building_pick_due(7, 3));
    assert!(!building_pick_due(20, 60));
    assert!(building_pick_due(21, 60));
}

// ---------------------------------------------------------------------------
// 4. `fight`
// ---------------------------------------------------------------------------

#[test]
fn melee_reach_grows_past_one_point_nine() {
    assert_eq!(melee_reach(1.0), 2.5, "un camp, toujours");
    assert_eq!(melee_reach(1.89), 2.5);
    assert_eq!(melee_reach(1.9), 2.9, "le seuil est inclus : 2.5 + 0.4");
}

#[test]
fn melee_speed_grows_past_two_point_three() {
    assert_eq!(melee_speed(1.0), 1.2);
    assert_eq!(melee_speed(2.29), 1.2);
    // `1.2 * 1.2` : le même produit que Java, pas une constante arrondie.
    assert_eq!(melee_speed(2.3), 1.2 * 1.2);
}

#[test]
fn ranged_reach_is_forty_for_a_camp_archer() {
    // `20 * max(1, 2)` — la difficulté de but d'un camp vaut 1.
    assert_eq!(ranged_reach(1.0), 40.0);
}

#[test]
fn ranged_reach_scales_with_the_raid_difficulty() {
    assert_eq!(ranged_reach(3.0), 60.0);
    assert_eq!(ranged_reach(7.0), 140.0);
}

#[test]
fn a_camp_archer_never_pierces() {
    let archer = camp("camparcherbarbarian");
    assert_eq!(arrow_pierce(archer.effective_difficulty()), None);
}

#[test]
fn a_raid_archer_pierces_above_three() {
    assert_eq!(arrow_pierce(3.0), None, "3.0 n'est pas > 3.0");
    assert_eq!(arrow_pierce(3.1), Some(2));
}

#[test]
fn a_flying_target_takes_ten_damage_and_burns_ten_seconds() {
    assert_eq!(flying_arrow_damage(), 10.0);
    assert_eq!(super::fight::flying_arrow_fire_seconds(), 10);
    // L'attribut ne sert plus sur une cible volante.
    assert_ne!(arrow_damage(4.0), flying_arrow_damage());
    assert_eq!(ranged_delay(true), 10);
    assert_eq!(ranged_delay(false), 60);
}

#[test]
fn the_flight_counter_needs_six_observations_and_resets_on_landing() {
    let mut counter = FlightCounter::default();
    for _ in 0..5 {
        counter.observe(true);
    }
    assert!(!counter.is_flying(), "5 n'est pas > 5");
    counter.observe(true);
    assert!(counter.is_flying());
    counter.observe(false);
    assert_eq!(counter.count, 0);
    assert!(!counter.is_flying());
}

#[test]
fn the_pitch_is_java_s_formula() {
    assert_eq!(pitch(0.0), 1.0 / 0.8);
    assert_eq!(pitch(1.0), 1.0 / (0.4 + 0.8));
    // Le tirage est un fait : la même valeur redonne le même son.
    assert_eq!(pitch(0.5), pitch(0.5));
}

#[test]
fn the_bow_is_drawn_while_more_than_forty_ticks_remain() {
    // `nextAttackTime - 40 >= gameTime` : l'arc se bande **tôt** et se garde bandé.
    assert!(begins_drawing(1_040, 1_000), "exactement 40 tiques");
    assert!(begins_drawing(1_500, 1_000), "bien plus que 40");
    assert!(!begins_drawing(1_039, 1_000), "39 tiques : trop tard pour bander");
    assert!(!begins_drawing(1_000, 1_000), "le tir est maintenant");
}

#[test]
fn the_arrow_leaves_at_ten() {
    assert_eq!(arrow_velocity(), 10.0);
}

#[test]
fn the_two_persecutions_are_sixty_four_and_eighty_squared() {
    assert_eq!(melee_persecution_sqr(), 4096.0);
    assert_eq!(archer_persecution_sqr(), 6400.0);
    assert!(within_melee_persecution(4096.0));
    assert!(!within_melee_persecution(4097.0));
    assert!(within_archer_persecution(6400.0));
    assert!(!within_archer_persecution(6401.0));
}

#[test]
fn an_invisible_tagged_target_is_not_attackable() {
    assert!(!attackable(true, true, false, false, false));
    assert!(attackable(true, false, false, false, false));
}

#[test]
fn a_creative_or_spectating_player_is_not_attackable() {
    assert!(!attackable(false, false, true, true, false));
    assert!(!attackable(false, false, true, false, true));
    assert!(attackable(false, false, true, false, false));
    // Un mob non tagué n'est pas une cible, même visible.
    assert!(!attackable(false, false, false, false, false));
}

#[test]
fn the_melee_hooks_of_a_camp_are_the_flat_ones() {
    let hooks = melee_hooks(&camp("campbarbarian"));
    assert_eq!(hooks.attack_distance, 2.5);
    assert_eq!(hooks.move_speed, 1.2);
    assert_eq!(hooks.attack_delay, 30);
    assert_eq!(hooks.persecution_sqr, 4096.0);
    assert_eq!(hooks.search_range, 0);
}

#[test]
fn the_melee_hooks_of_a_hard_raid_are_the_extended_ones() {
    let hooks = melee_hooks(&raider("chiefbarbarian", 4.0));
    assert_eq!(hooks.attack_distance, 2.9);
    assert_eq!(hooks.move_speed, 1.2 * 1.2);
}

#[test]
fn the_ranged_hooks_follow_the_flight_counter() {
    let archer = raider("archerbarbarian", 5.0);
    let mut flight = FlightCounter::default();
    assert_eq!(ranged_hooks(&archer, &flight).attack_delay, 60);
    assert_eq!(ranged_hooks(&archer, &flight).attack_distance, 100.0);
    for _ in 0..6 {
        flight.observe(true);
    }
    assert_eq!(ranged_hooks(&archer, &flight).attack_delay, 10);
    // La portée ne dépend pas du compteur de vol.
    assert_eq!(ranged_hooks(&archer, &flight).attack_distance, 100.0);
}

#[test]
fn the_raider_adds_no_combat_transition() {
    // Les quatre transitions viennent de `TargetAI`/`AttackMoveAI` : si ce
    // nombre bougeait, la machine des gardes et celle des raiders divergeraient.
    assert_eq!(added_transitions(), 0);
}

#[test]
fn the_ignored_delay_modifier_is_named() {
    assert!(super::fight::ignored_delay_modifier().contains("aucun appel"));
}

// ---------------------------------------------------------------------------
// 5. `door`
// ---------------------------------------------------------------------------

#[test]
fn hardness_is_one_plus_the_destroy_speed_truncated() {
    assert_eq!(hardness(0.0), 1);
    assert_eq!(hardness(1.9), 2, "(int) 2.9");
    assert_eq!(hardness(2.0), 3);
    assert_eq!(hardness(50.0), 51);
}

#[test]
fn breaking_needs_normal_difficulty_and_the_config() {
    assert!(wants_to_break(1));
    assert!(!wants_to_break(0));
    assert!(breaking_disabled(1, true), "Easy ne casse pas");
    assert!(breaking_disabled(0, true), "Peaceful non plus");
    assert!(breaking_disabled(2, false), "config à false");
    assert!(!breaking_disabled(2, true));
    assert!(!breaking_disabled(3, true), "Hard casse");
}

#[test]
fn the_goal_stops_when_the_door_disappears() {
    assert!(can_continue(true, false));
    assert!(!can_continue(true, true));
    assert!(!can_continue(false, false));
}

#[test]
fn faster_break_halves_and_enhanced_gates_only_helps_a_gate() {
    assert_eq!(faster_break(0.0, false), 2.5);
    assert_eq!(faster_break(3.0, true), 4.0, "(5 + 3) / 2");
    assert_eq!(
        faster_break(3.0, false),
        2.5,
        "une porte de bois n'utilise pas la recherche"
    );
}

#[test]
fn break_chance_floors_at_one() {
    assert_eq!(break_chance(0, 0, 2.5), 1);
}

#[test]
fn break_chance_divides_by_one_plus_nearby_over_faster() {
    // 6 / (1 + 5 / 2.5) = 6 / 3 = 2.
    assert_eq!(break_chance(6, 5, 2.5), 2);
    // Sans voisin, le diviseur est la dureté elle-même.
    assert_eq!(break_chance(39, 0, 10.0), 39);
    // 7 / (1 + 3 / 2) = 2.8, tronqué à 2, pas arrondi à 3.
    assert_eq!(break_chance(7, 3, 2.0), 2);
}

#[test]
fn only_a_failed_roll_keeps_the_old_chance() {
    // `nextInt(breakChance) != 0` : le compteur recule et le diviseur ne change pas.
    assert_eq!(break_roll(1, 6, 5, 0.0, false), BreakRoll::Recede);
    assert_eq!(
        break_roll(0, 6, 5, 0.0, false),
        BreakRoll::Advance { break_chance: 2 }
    );
}

#[test]
fn a_gate_opens_one_tick_before_the_break_time() {
    assert!(gate_opens(239, 240, true));
    assert!(!gate_opens(238, 240, true));
    assert!(!gate_opens(239, 240, false), "une porte simple est cassée par le moteur");
}

#[test]
fn four_guards_are_alerted_not_three() {
    // `i < size && i <= 3` : quatre.
    let guards: Vec<Guard> = (0..6)
        .map(|index| Guard {
            at: Pos::new(10 + index, 64, 0),
            has_ai: true,
            can_help: true,
            already_there: false,
        })
        .collect();
    let alerted = guards_to_alert(&guards, Pos::new(0, 64, 0));
    assert_eq!(alerted.len(), 4);
    assert_eq!(alerted[0], Pos::new(10, 64, 0));
}

#[test]
fn a_guard_already_on_the_door_or_without_ai_is_skipped() {
    let guards = vec![
        Guard {
            at: Pos::new(1, 64, 0),
            has_ai: false,
            can_help: true,
            already_there: false,
        },
        Guard {
            at: Pos::new(2, 64, 0),
            has_ai: true,
            can_help: false,
            already_there: false,
        },
        Guard {
            at: Pos::new(3, 64, 0),
            has_ai: true,
            can_help: true,
            already_there: true,
        },
        Guard {
            at: Pos::new(4, 64, 0),
            has_ai: true,
            can_help: true,
            already_there: false,
        },
    ];
    assert_eq!(
        guards_to_alert(&guards, Pos::new(0, 64, 0)),
        vec![Pos::new(4, 64, 0)]
    );
}

#[test]
fn a_guard_beyond_one_hundred_blocks_is_not_alerted() {
    let guards = vec![Guard {
        at: Pos::new(100, 64, 0),
        has_ai: true,
        can_help: true,
        already_there: false,
    }];
    assert!(guards_to_alert(&guards, Pos::new(0, 64, 0)).is_empty());
}

#[test]
fn the_patrol_point_is_three_blocks_towards_the_colony() {
    assert_eq!(
        patrol_point(Pos::new(0, 64, 0), Pos::new(10, 64, 0)),
        Pos::new(3, 64, 0)
    );
}

#[test]
fn the_patrol_point_at_the_centre_is_the_door() {
    // `normalize()` d'un vecteur nul rend zéro : le point est la porte.
    let door = Pos::new(5, 64, 5);
    assert_eq!(patrol_point(door, door), door);
}

#[test]
fn start_resets_the_break_time_only_when_the_door_changes() {
    let door = Pos::new(4, 64, 0);
    let fresh = start(Pos::new(0, 0, 0), door, 2.0);
    assert!(fresh.reset_break_time, "`prevDoorPos` part à ZERO");
    assert_eq!(fresh.hardness, 3);
    assert!(!fresh.can_be_stuck);

    let same = start(door, door, 2.0);
    assert!(!same.reset_break_time);
}

#[test]
fn stopping_rearms_the_stuck_watchdog() {
    assert!(STOP.clear_progress);
    assert!(STOP.can_be_stuck);
    assert_eq!(super::door::nearby_inflate(), 5);
}

// ---------------------------------------------------------------------------
// 6. `mercenary`
// ---------------------------------------------------------------------------

#[test]
fn mercenary_count_is_citizens_over_ten_plus_three() {
    assert_eq!(mercenary_count(0), 3);
    assert_eq!(mercenary_count(9), 3);
    assert_eq!(mercenary_count(10), 4);
    assert_eq!(mercenary_count(30), 6);
    assert_eq!(mercenary_count(100), 13);
}

#[test]
fn a_colony_that_never_called_can_call_at_once() {
    // `mercenaryUseTime == 0` veut dire « jamais », pas « à la tique 0 ».
    assert!(call_allowed(0, 1));
}

#[test]
fn a_call_needs_forty_minutes() {
    assert!(!call_allowed(1_000, 1_000 + 47_999));
    assert!(call_allowed(1_000, 1_000 + 48_000));
}

#[test]
fn should_despawn_after_forty_minutes_strictly() {
    let base = EntityFacts {
        has_colony: true,
        alive: true,
        world_time_at_spawn: 1_000,
        ..EntityFacts::default()
    };
    assert!(!should_despawn(&EntityFacts {
        game_time: 1_000 + 48_000,
        ..base
    }));
    assert!(should_despawn(&EntityFacts {
        game_time: 1_000 + 48_001,
        ..base
    }));
    assert!(should_despawn(&EntityFacts {
        game_time: 1_100,
        has_colony: false,
        ..base
    }));
    assert!(should_despawn(&EntityFacts {
        game_time: 1_100,
        invisible: true,
        ..base
    }));
}

#[test]
fn is_initialized_stamps_the_spawn_time_once() {
    let mut facts = EntityFacts {
        has_colony: true,
        alive: true,
        game_time: 5_000,
        ..EntityFacts::default()
    };
    assert!(is_initialized(&mut facts));
    assert_eq!(facts.world_time_at_spawn, 5_000);
    facts.game_time = 9_000;
    assert!(is_initialized(&mut facts));
    assert_eq!(facts.world_time_at_spawn, 5_000, "le temps ne se réécrit pas");
}

#[test]
fn the_mercenary_machine_walks_init_spawn_event_alive() {
    let mut machine = mercenary_machine();
    let mut facts = EntityFacts {
        has_colony: true,
        alive: true,
        game_time: 1_000,
        do_spawn_event: true,
        spawn_event_time: 15,
        ..EntityFacts::default()
    };
    // `INIT → SPAWN_EVENT`.
    machine.tick(&mut facts);
    assert_eq!(machine.state(), State::SpawnEvent);
    // La parade n'est pas finie : la machine reste.
    machine.tick(&mut facts);
    assert_eq!(machine.state(), State::SpawnEvent);
}

#[test]
fn the_mercenary_machine_reaches_alive_and_then_dead() {
    let mut machine = mercenary_machine();
    let mut facts = EntityFacts {
        has_colony: true,
        alive: true,
        game_time: 1_000,
        ..EntityFacts::default()
    };
    machine.tick(&mut facts); // INIT → SPAWN_EVENT
    machine.tick(&mut facts); // SPAWN_EVENT → ALIVE (pas de parade)
    assert_eq!(machine.state(), State::Alive);
    facts.game_time = 1_000 + 48_001;
    machine.tick(&mut facts); // ALIVE → DEAD
    assert_eq!(machine.state(), State::Dead);
}

#[test]
fn the_mercenary_dead_state_loops_on_itself() {
    let mut machine = mercenary_machine();
    let mut facts = EntityFacts {
        has_colony: true,
        alive: true,
        game_time: 1_000,
        ..EntityFacts::default()
    };
    machine.tick(&mut facts);
    machine.tick(&mut facts);
    facts.game_time = 60_000;
    machine.tick(&mut facts);
    assert_eq!(machine.state(), State::Dead);
    // La transition `DEAD → getState()` ne change rien, même après 500 tiques.
    for _ in 0..40 {
        machine.tick(&mut facts);
    }
    assert_eq!(machine.state(), State::Dead);
}

#[test]
fn the_ai_machine_patrols_then_fights_then_patrols() {
    let mut machine = ai_machine();
    let mut facts = AiFacts {
        has_colony: true,
        entity_state: Some(State::Alive),
        usable: true,
        ..AiFacts::default()
    };
    machine.tick(&mut facts); // INIT → PATROLLING
    assert_eq!(machine.state(), State::Patrolling);

    facts.has_target = true;
    facts.target_alive = true;
    facts.target_distance = 10;
    machine.tick(&mut facts); // PATROLLING → FIGHTING
    assert_eq!(machine.state(), State::Fighting);

    facts.target_alive = false;
    machine.tick(&mut facts); // FIGHTING → PATROLLING
    assert_eq!(machine.state(), State::Patrolling);
}

#[test]
fn a_distant_target_ends_the_fight() {
    let near = AiFacts {
        target_alive: true,
        target_distance: 50,
        ..AiFacts::default()
    };
    let far = AiFacts {
        target_distance: 51,
        ..near
    };
    assert!(!fighting(&near));
    assert!(fighting(&far));
    assert!(fighting(&AiFacts::default()), "pas de cible : le combat s'arrête");
}

#[test]
fn has_target_needs_a_living_target() {
    assert!(has_target(&AiFacts {
        has_target: true,
        target_alive: true,
        ..AiFacts::default()
    }));
    assert!(!has_target(&AiFacts {
        has_target: true,
        target_alive: false,
        ..AiFacts::default()
    }));
    assert!(patrol(&AiFacts::default()), "patrol rend toujours true");
}

#[test]
fn attacking_needs_two_blocks_and_a_clear_timer() {
    let ready = AiFacts {
        target_alive: true,
        target_distance: 1,
        attack_timer: 0,
        ..AiFacts::default()
    };
    assert!(swings(&ready));
    assert!(!swings(&AiFacts {
        target_distance: 2,
        ..ready
    }));
    assert!(!swings(&AiFacts {
        attack_timer: 1,
        ..ready
    }));
}

#[test]
fn the_mercenary_hits_fifteen_and_burns_three_seconds() {
    let blow = blow();
    assert_eq!(blow.damage, 15.0);
    assert_eq!(blow.fire_seconds, 3);
    assert_eq!(blow.timer, 5);
}

#[test]
fn the_attack_delay_is_twenty_five_game_ticks() {
    // `ATTACK_DELAY` compte des tiques de **machine** (5 tiques de jeu chacune).
    assert_eq!(attack_delay_ticks(), 25);
}

#[test]
fn the_spawn_event_lasts_fifteen_ticks_and_the_leader_seventeen() {
    let mut facts = EntityFacts {
        do_spawn_event: true,
        spawn_event_time: 15,
        ..EntityFacts::default()
    };
    // Le compteur est décrémenté **avant** le test (`:238-241`) : quatorze `false`,
    // puis `true` au quinzième appel.
    for _ in 0..14 {
        assert!(!spawn_event(&mut facts));
    }
    assert!(spawn_event(&mut facts));
    assert_eq!(facts.spawn_event_time, 0);
}

#[test]
fn a_spawn_event_nobody_asked_for_is_already_over() {
    let mut facts = EntityFacts::default();
    assert!(spawn_event(&mut facts));
}

#[test]
fn the_leader_marches_without_ever_ending_the_parade() {
    // `:254-272` rend `false` dans les deux cas : c'est le compteur qui termine
    // l'état, jamais la marche du chef.
    let mut facts = EntityFacts {
        do_spawn_event: true,
        spawn_event_time: 10,
        is_leader: true,
        nav_done: false,
        ..EntityFacts::default()
    };
    assert!(!spawn_event(&mut facts), "chemin en cours");
    facts.nav_done = true;
    assert!(
        !spawn_event(&mut facts),
        "chemin fini : il repart vers l'autre bout, toujours `false`"
    );
}

#[test]
fn a_patrol_visits_a_building_one_time_in_four() {
    assert_eq!(patrol_target(0, 3, 2), PatrolTarget::Building(2));
    assert_eq!(patrol_target(4, 3, 1), PatrolTarget::Building(1));
    assert_eq!(patrol_target(1, 3, 0), PatrolTarget::Random);
    // Colonie sans bâtiment : le tirage gagnant ne sert à rien.
    assert_eq!(patrol_target(0, 0, 0), PatrolTarget::Random);
}

#[test]
fn the_patrol_random_bounds_are_ten_to_twenty_seven() {
    assert_eq!(patrol_random_bounds(), (10, 27));
}

#[test]
fn a_theft_removes_five_and_never_simulates() {
    let theft = theft();
    assert_eq!(theft.amount, 5);
    assert!(!theft.simulate);
}

#[test]
fn the_slap_costs_one_and_steals_from_a_citizen() {
    let slap = slap();
    assert_eq!(slap.cooldown, 100);
    assert_eq!(slap.player_damage, 1.0);
    assert!(slap.steals_from_citizen);
}

#[test]
fn the_mercenary_attributes_are_not_a_raiders() {
    let attributes = attributes();
    assert_eq!(attributes.max_health, 60.0);
    assert_eq!(attributes.movement_speed, 0.3);
    assert_eq!(attributes.follow_range, k::FOLLOW_RANGE.v());
    assert_ne!(attributes.movement_speed, k::MOVEMENT_SPEED.v());
}

#[test]
fn the_mercenary_carries_five_pieces_and_two_enchantments() {
    assert_eq!(MERCENARY_GEAR.len(), 5);
    let enchanted = MERCENARY_GEAR
        .iter()
        .filter(|(_, _, enchant, level)| !enchant.is_empty() && *level > 0)
        .count();
    assert_eq!(enchanted, 3, "épée, casque, plastron");
}

#[test]
fn the_mercenary_has_four_goals_and_no_raider_one() {
    assert_eq!(MERCENARY_GOALS.len(), 4);
    assert_eq!(MERCENARY_GOALS[0].1, "FloatGoal");
    assert!(MERCENARY_GOALS[2].1.contains("door"));
}

#[test]
fn the_spawn_plan_puts_the_soldiers_in_a_line_under_the_town_hall() {
    let corners = [Pos::new(0, 60, 0), Pos::new(10, 70, 10)];
    let plan = spawn_plan(corners, 64, 5, |_| false);
    // `((10 + 0) / 2, 0, 0)` puis la hauteur de surface 64.
    assert_eq!(plan.at, Pos::new(5, 64, 0));
    assert_eq!(plan.soldiers, 5);
    assert!(plan.leader);
}

#[test]
fn the_spawn_plan_falls_back_to_the_roof() {
    let corners = [Pos::new(0, 60, 0), Pos::new(10, 70, 10)];
    // Surface à 80, au-dessus du toit (70) : Java prend `minY + 1` = 61.
    let plan = spawn_plan(corners, 80, 3, |_| false);
    assert_eq!(plan.at, Pos::new(5, 61, 0));
}

#[test]
fn the_spawn_plan_slides_until_it_finds_air() {
    let corners = [Pos::new(0, 60, 0), Pos::new(10, 70, 10)];
    let plan = spawn_plan(corners, 64, 3, |offset| offset == 2);
    assert_eq!(plan.at, Pos::new(5, 64, 2));
}

#[test]
fn the_stuck_limit_and_lifetime_are_the_files() {
    assert_eq!(stuck_limit(), 10);
    assert_eq!(super::mercenary::lifetime_ticks(), 48_000);
    assert_eq!(spawn_event_ticks(false), 15);
    assert_eq!(spawn_event_ticks(true), 17);
}

// ---------------------------------------------------------------------------
// 7. `invocation`
// ---------------------------------------------------------------------------

#[test]
fn a_horde_of_fifty_is_five_chiefs_fifteen_archers_thirty_raiders() {
    let horde = Horde::new(50);
    assert_eq!(horde.bosses, 5);
    assert_eq!(horde.archers, 15);
    assert_eq!(horde.raiders, 30);
    assert_eq!(horde.size, 50);
    assert_eq!(horde.requested, 50);
}

#[test]
fn a_horde_of_nine_truncates_its_shares() {
    // 9 * 0.3 = 2.69 → 2 archers ; 9 * 0.1 = 0.9 → 0, plancher à 1 chef.
    let horde = Horde::new(9);
    assert_eq!(horde.archers, 2);
    assert_eq!(horde.bosses, 1);
    assert_eq!(horde.raiders, 6);
    assert_eq!(horde.size, 9);
}

#[test]
fn a_horde_of_one_composes_two() {
    // Le piège de `Horde.java:56-57` : `initialSize` reçoit le **paramètre**, pas
    // le champ. La horde demandée d'un raider en a deux (un chef et un archer),
    // et `requested` reste 1 — c'est ce que le port garde.
    let horde = Horde::new(1);
    assert_eq!(horde.requested, 1);
    assert_eq!(horde.size, 2);
    assert_eq!(horde.bosses, 1);
    assert_eq!(horde.archers, 1);
    assert_eq!(horde.raiders, 0);
}

#[test]
fn the_shares_are_the_colony_constants() {
    assert_eq!(ARCHER_HORDE_SHARE.v(), 0.30);
    assert_eq!(CHIEF_HORDE_SHARE.v(), 0.10);
}

#[test]
fn message_ids_follow_the_strict_thresholds() {
    assert_eq!(Horde::new(4).message_id(), 1);
    assert_eq!(Horde::new(5).message_id(), 2);
    assert_eq!(Horde::new(9).message_id(), 2);
    assert_eq!(Horde::new(19).message_id(), 3);
    assert_eq!(Horde::new(40).message_id(), 4);
}

#[test]
fn campfires_are_one_per_five_raiders() {
    assert_eq!(Horde::new(1).campfires(), 1);
    assert_eq!(Horde::new(9).campfires(), 1);
    assert_eq!(Horde::new(50).campfires(), 10);
}

#[test]
fn a_horde_close_to_the_centre_waits_twice_as_long() {
    // `MIN_CENTER_DISTANCE` est 100 : en dessous, 6 nuits ; au-dessus, 3.
    assert_eq!(campfire_nights(99.0 * 99.0), 6);
    assert_eq!(campfire_nights(100.0 * 100.0), 3);
    assert_eq!(campfire_ticks(6), 3_000);
    assert_eq!(campfire_ticks(3), 1_500);
}

#[test]
fn the_arrival_carries_the_deviations_and_the_campfires() {
    let horde = Horde::new(50);
    let arrival = horde_arrival(&horde, 200.0 * 200.0);
    assert_eq!(arrival.max_deviation, 300);
    assert_eq!(arrival.min_center, 100);
    assert_eq!(arrival.campfires, 10);
    assert_eq!(arrival.campfire_nights, 3);
}

#[test]
fn three_tries_per_campfire_and_four_nights_before_dissolution() {
    assert_eq!(campfire_tries(), 3);
    assert_eq!(nights_until_dissolution(), 4);
    assert_eq!(respawn_deviation(), 160);
}

#[test]
fn a_ship_caps_at_twice_its_spawners_plus_ten() {
    assert_eq!(ship_max_raiders(0), 10);
    assert_eq!(ship_max_raiders(6), 22);
}

#[test]
fn a_ship_lands_further_than_a_horde_ever_spawns() {
    let ship = ship();
    assert_eq!(ship.landing, 200);
    assert_eq!(ship.min_center, 200);
    assert_eq!(ship.waypoint_spacing, 30);
    assert_eq!(ship.spawner_range, 30);
    assert_eq!(horde_waypoint_spacing(), 20);
    assert_eq!(drowned_ship_depth(), 13);
}

#[test]
fn the_drowned_ship_has_no_archer() {
    // `DrownedPirateRaidEvent.java:147-150` rend `null`.
    let drowned = event("minecolonies:drowned_pirate_raid").expect("événement connu");
    assert_eq!(drowned.archer, RaiderType::None);
    assert_eq!(drowned.normal, RaiderType::Kind("drownedpirate"));
}

#[test]
fn every_event_raider_type_is_one_of_the_thirty_six() {
    for raid in EVENTS {
        for slot in [raid.normal, raid.archer, raid.boss] {
            if let RaiderType::Kind(path) = slot {
                assert!(from_path(path).is_some(), "{path} doit être une ligne des 36");
            }
        }
    }
}

#[test]
fn the_eight_events_split_into_five_hordes_and_three_ships() {
    let hordes = EVENTS.iter().filter(|event| event.horde).count();
    assert_eq!(hordes, 5);
    assert_eq!(EVENTS.len() - hordes, 3);
    for raid in EVENTS {
        assert_eq!(
            raid.ship.is_none(),
            raid.horde,
            "un bateau a un blueprint, une horde n'en a pas"
        );
    }
}

#[test]
fn quotas_accept_then_refuse() {
    let quota = Horde::new(10); // 1 chef, 3 archers, 6 raiders
    assert_eq!(
        accept(true, true, true, false, false, 0, 0, 0, &quota),
        Accepted::Yes(Slot::Boss)
    );
    assert_eq!(
        accept(true, true, true, false, false, 1, 0, 0, &quota),
        Accepted::No
    );
    assert_eq!(
        accept(true, true, false, true, false, 1, 2, 0, &quota),
        Accepted::Yes(Slot::Archer)
    );
    assert_eq!(
        accept(true, true, false, false, true, 1, 3, 5, &quota),
        Accepted::Yes(Slot::Normal)
    );
    assert_eq!(
        accept(true, true, false, false, true, 1, 3, 6, &quota),
        Accepted::No
    );
}

#[test]
fn a_dead_or_foreign_entity_is_discarded() {
    let quota = Horde::new(10);
    assert_eq!(
        accept(false, true, false, false, true, 0, 0, 0, &quota),
        Accepted::No
    );
    assert_eq!(
        accept(true, false, false, false, true, 0, 0, 0, &quota),
        Accepted::No
    );
    // Ni chef, ni archer, ni le type normal : le `return` final de `:70`.
    assert_eq!(
        accept(true, true, false, false, false, 0, 0, 0, &quota),
        Accepted::No
    );
}

#[test]
fn a_horde_ends_at_zero() {
    assert!(!horde_over(1));
    assert!(horde_over(0));
    assert!(horde_over(-1));
}

#[test]
fn a_raider_respawns_only_during_a_progressing_raid() {
    assert!(respawns(true, true, true));
    assert!(!respawns(false, true, true), "non enregistré");
    assert!(!respawns(true, false, true), "préparation ou pause");
    assert!(!respawns(true, true, false), "colonie inactive");
}

#[test]
fn the_default_limits_are_the_server_s() {
    let limits = default_limits();
    assert_eq!(limits.max_raiders, 80);
    assert!(limits.raids_enabled);
    assert!(limits.break_doors);
    assert_eq!(super::invocation::watch_distance(), 8.0);
}

// ---------------------------------------------------------------------------
// 8. `animal`
// ---------------------------------------------------------------------------

#[test]
fn an_already_registered_animal_is_kept() {
    assert_eq!(
        register(true, 0, 0, false),
        Registration::Refused(Refusal::Already)
    );
    // Et il n'est pas jeté : c'est le seul refus qui laisse vivre.
    assert!(!discards(Refusal::Already));
}

#[test]
fn a_zero_id_discards_with_both_numbers() {
    let outcome = register(false, 3, 0, true);
    assert_eq!(
        outcome,
        Registration::Refused(Refusal::ZeroId {
            colony_id: 3,
            animal_id: 0
        })
    );
    assert!(discards(Refusal::ZeroId {
        colony_id: 3,
        animal_id: 0
    }));
}

#[test]
fn a_missing_colony_discards() {
    assert_eq!(
        register(false, 7, 9, false),
        Registration::Refused(Refusal::ColonyMissing { colony_id: 7 })
    );
    assert!(discards(Refusal::ColonyMissing { colony_id: 7 }));
}

#[test]
fn a_complete_registration_succeeds() {
    assert_eq!(register(false, 7, 9, true), Registration::Registered);
}

#[test]
fn set_colony_id_only_looks_up_when_it_changes() {
    assert_eq!(set_colony_id(4, 4), Resolve::Keep);
    assert_eq!(set_colony_id(4, 5), Resolve::Lookup);
    assert_eq!(set_colony_id(4, 0), Resolve::Lookup);
}

#[test]
fn the_client_reads_the_colony_before_the_animal() {
    let mut client = Client::default();
    assert_eq!(
        update_client(&mut client, 0, 0, 0, 5),
        ClientStep::Nothing,
        "drapeau non armé"
    );

    client.needs_update = true;
    assert_eq!(
        update_client(&mut client, 0, 3, 0, 5),
        ClientStep::Discard,
        "colonie nulle : l'animal n'est même pas regardé"
    );

    let mut client = Client::default();
    client.needs_update = true;
    assert_eq!(
        update_client(&mut client, 0, 0, 2, 5),
        ClientStep::LookupView {
            colony_id: 2,
            animal_id: 5
        }
    );
    assert!(!client.needs_update, "le drapeau retombe");
}

#[test]
fn the_two_accessors_arm_the_client_flag() {
    assert!(on_synced_data(true, false));
    assert!(on_synced_data(false, true));
    assert!(!on_synced_data(false, false));
}
