//! Les rejeux : N ticks sur des faits fixes, et la suite d'états qu'on attend.
//!
//! Chaque test de ce fichier est du même genre : une colonie montée à la main,
//! `tick_colony` appelée N fois, et la **séquence** comparée à ce que Java fait —
//! avec la ligne de Java dans le `assert`. C'est le test qui vaut pour tout le
//! module : les quatre fichiers de règles sont justes séparément, celui-ci vérifie
//! qu'ils s'enchaînent comme `Colony.java:386-411` l'écrit.

use super::*;
use crate::colony_world::State;

/// Une colonie que quelqu'un regarde : `close = 1`, donc `updateState` rend
/// `ACTIVE` (`Colony.java:427-431`) et les neuf pas de `ACTIVE` tournent.
fn watched(away: &mut Attendance) -> ColonyTick<'_> {
    let mut colony = ColonyTick::new(away);
    colony.watch = Watch {
        close: 1,
        ..Watch::none()
    };
    colony
}

/// **Le rejeu central.** 500 ticks d'une colonie active : la décision d'état tire
/// cinq fois (500 / 100, `ColonyConstants.java:56`), aucun pas de `UNLOADED` ne
/// sort, et jamais deux pas dans le même tick.
#[test]
fn cinq_cents_ticks_d_une_colonie_active_donnent_la_suite_de_java() {
    let mut away = Attendance::new();
    let mut colony = watched(&mut away);
    let mut last_tick = 0u64;
    let mut fired = Vec::new();
    for _ in 0..500 {
        let plan = tick_colony(&mut colony, 1);
        for firing in &plan.fired {
            assert!(
                firing.tick > last_tick,
                "deux tirs au tick {} : TickRateStateMachine.java:74-106 s'arrête au premier",
                firing.tick
            );
            last_tick = firing.tick;
            assert_ne!(firing.step, Step::Unloaded, "UNLOADED n'est pas la liste de ACTIVE");
            fired.push(firing.step);
        }
    }
    assert_eq!(
        fired.iter().filter(|step| **step == Step::State).count(),
        5,
        "Colony.java:393-395, UPDATE_STATE_INTERVAL = 100"
    );
    assert!(
        fired.contains(&Step::Slow),
        "le tick lent de :409 tourne au moins une fois en 500 ticks"
    );
    assert!(
        fired.contains(&Step::Work),
        "le gestionnaire de travail de :410 tourne"
    );
    assert_eq!(colony.state, State::Active, "close > 0 garde la colonie active");
}

/// L'état ne change **qu'au tick où la décision d'état tire** : c'est la seule
/// transition qui l'écrit (`Colony.java:393-395`), et elle est à 100 ticks.
#[test]
fn l_etat_ne_change_qu_au_tick_de_la_decision_d_etat() {
    let mut away = Attendance::new();
    let mut colony = ColonyTick::new(&mut away);
    colony.watch = Watch {
        close: 1,
        ..Watch::none()
    };
    // La décision d'état part du tick 49 au lieu du premier : le décalage de
    // `TickingTransition.java:53-58`, posé à la main (49 compteurs à descendre).
    let mut phase = [0u32; STEPS];
    phase[Step::State.index()] = 49;
    colony.cadence = Cadence::with_phase(phase);

    let mut changes = Vec::new();
    for _ in 0..200 {
        let plan = tick_colony(&mut colony, 1);
        for firing in &plan.fired {
            if firing.step == Step::State {
                changes.push(firing.tick);
            } else {
                assert!(
                    firing.tick > 49,
                    "aucun pas de ACTIVE avant que la colonie ne soit active (tick {})",
                    firing.tick
                );
            }
        }
    }
    assert_eq!(changes, vec![49, 149], "100 ticks d'écart, UPDATE_STATE_INTERVAL");
    assert_eq!(colony.state, State::Active);
}

/// **`delta` est un rattrapage, pas un multiplicateur.** Un appel de 20 ticks rend
/// exactement ce que vingt appels d'un tick rendent : même horloge, mêmes tirs,
/// même ordre.
#[test]
fn delta_de_vingt_egale_vingt_fois_delta_de_un() {
    let mut away_a = Attendance::new();
    let mut away_b = Attendance::new();
    let mut by_one = watched(&mut away_a);
    let mut by_twenty = watched(&mut away_b);

    let mut step_by_step = Vec::new();
    for _ in 0..20 {
        step_by_step.extend(tick_colony(&mut by_one, 1).fired);
    }
    let in_one_go = tick_colony(&mut by_twenty, 20).fired;

    assert_eq!(step_by_step, in_one_go, "même suite, même horloge");
    assert_eq!(by_one.clock, by_twenty.clock);
    assert_eq!(by_one.clock, 20, "l'horloge avance d'un par tick");
    assert_eq!(by_one.state, by_twenty.state);
}

/// Une colonie que personne ne regarde ne fait rien d'autre que constater son
/// état : `INACTIVE` n'a que `Colony.java:393` dans sa liste.
#[test]
fn une_colonie_inactive_ne_fait_que_decider_de_son_etat() {
    let mut away = Attendance::new();
    let mut colony = ColonyTick::new(&mut away); // watch vide, monde présent
    let mut plan = Plan::default();
    for _ in 0..1_000 {
        plan.fired.extend(tick_colony(&mut colony, 1).fired);
    }
    assert_eq!(plan.count(Step::State), 10, "1 000 / 100");
    assert_eq!(plan.fired.len(), 10, "et rien d'autre ne tirait");
    for firing in &plan.fired {
        assert_eq!(firing.step, Step::State);
        assert_eq!(firing.module, Step::State.module());
    }
    assert_eq!(colony.state, State::Inactive, "Colony.java:439");
}

/// Le tick lent est **un** pas, et ses treize appels ont un ordre : les citoyens
/// avant les événements, les bâtiments avant les tombes (`Colony.java:488-514`).
#[test]
fn le_tick_lent_appelle_ses_treize_modules_dans_l_ordre_de_java() {
    assert_eq!(SlowStep::ALL.len(), 13);
    assert_eq!(SlowStep::ALL[0], SlowStep::CleanUpBuildings, "Colony.java:488");
    assert_eq!(SlowStep::ALL[1], SlowStep::Citizens, "Colony.java:489");
    assert_eq!(SlowStep::ALL[6], SlowStep::Buildings, "Colony.java:494");
    assert_eq!(SlowStep::ALL[7], SlowStep::Graves, "Colony.java:495");
    assert_eq!(SlowStep::ALL[12], SlowStep::ChunkLoadTimer, "Colony.java:514");
    for step in SlowStep::ALL {
        assert!(step.source().starts_with("Colony.java:"), "{step:?}");
        assert!(!step.module().is_empty(), "{step:?}");
    }
    // Les citoyens se comptent après le ramassage des bâtiments et avant les
    // événements : c'est l'ordre qui compte, pas la présence.
    let position = |target: SlowStep| {
        SlowStep::ALL
            .iter()
            .position(|step| *step == target)
            .unwrap_or(usize::MAX)
    };
    assert!(position(SlowStep::Citizens) < position(SlowStep::Events));
    assert!(position(SlowStep::Buildings) < position(SlowStep::Graves));
}

/// Un monde absent arrête tout : `INACTIVE` dès le premier tick de décision, et le
/// compteur d'absence n'avance pas (`Colony.java:421-425`).
#[test]
fn sans_monde_la_colonie_ne_ticks_que_sa_decision_d_etat() {
    let mut away = Attendance::new();
    let mut colony = watched(&mut away);
    colony.level_present = false;
    let mut plan = Plan::default();
    for _ in 0..300 {
        plan.fired.extend(tick_colony(&mut colony, 1).fired);
    }
    assert_eq!(colony.state, State::Inactive);
    assert_eq!(plan.fired.len(), 3, "300 / 100, la seule transition de INACTIVE");
    assert_eq!(away.ticks(), 0, ":425 n'est pas atteint sans monde");
}

/// Chaque pas du plan nomme un module, et le plan ne rend que des pas de la liste
/// de l'état courant : la porte de `gate.rs` et la cadence de `cadence.rs`
/// s'accordent.
#[test]
fn aucun_pas_hors_de_la_liste_de_l_etat_courant() {
    let mut away = Attendance::new();
    // Ayant droit sans abonné proche : la colonie est `UNLOADED` (:433), pas active.
    let mut colony = ColonyTick::new(&mut away);
    colony.watch = Watch {
        important: 1,
        ..Watch::none()
    };
    let mut plan = Plan::default();
    for _ in 0..2_000 {
        plan.fired.extend(tick_colony(&mut colony, 1).fired);
    }
    assert_eq!(colony.state, State::Unloaded);
    for firing in &plan.fired {
        assert!(
            matches!(firing.step, Step::State | Step::Unloaded),
            "{:?} n'est pas dans la liste de UNLOADED ({})",
            firing.step,
            firing.step.source()
        );
        assert!(!firing.module.is_empty());
    }
    assert_eq!(plan.count(Step::Unloaded), 4, "2 000 / 500");
}

/// Une mairie : le compound d'une hutte liée à la colonie 7, avec le magasin
/// (`colonyStore`) que `wire_founding` y écrit — c'est lui qui la distingue.
fn town_hall() -> Compound {
    let mut data = crate::hut::initial_data();
    data.extend(crate::hut::with_colony(7, [10, 64, -10]));
    data.insert(
        crate::wire_founding::KEY_STORE.into(),
        Tag::Compound(Compound::from([])),
    );
    data
}

/// Une hutte ordinaire de la même colonie : liée, mais sans magasin, donc pas
/// la mairie.
fn hut_linked() -> Compound {
    let mut data = crate::hut::initial_data();
    data.extend(crate::hut::with_colony(7, [10, 64, -10]));
    data
}

#[test]
fn cinq_ticks_de_mairie_avancent_l_horloge_de_cinq() {
    let mut data = town_hall();
    assert_eq!(
        clock_in(&data),
        0,
        "avant le premier tick, l'horloge n'existe pas"
    );
    for game_time in 1..=5 {
        let (next, _plan) = tick_town_hall(&data, game_time);
        data = next;
        assert_eq!(
            clock_in(&data),
            game_time,
            "un tick de jeu = un tick de colonie"
        );
    }
    assert_eq!(clock_in(&data), 5);
}

#[test]
fn trois_huttes_au_meme_game_time_ne_tickent_la_colonie_qu_une_fois() {
    let mut hall = town_hall();
    let mut hut_a = hut_linked();
    let mut hut_b = hut_linked();
    // Les trois huttes vues au même game_time, la mairie au milieu.
    let (next, plan_a) = tick_town_hall(&hut_a, 42);
    hut_a = next;
    let (next, plan_hall) = tick_town_hall(&hall, 42);
    hall = next;
    let (next, plan_b) = tick_town_hall(&hut_b, 42);
    hut_b = next;
    assert!(
        plan_a.fired.is_empty(),
        "une hutte n'est pas la mairie : rien ne tire"
    );
    assert!(
        plan_b.fired.is_empty(),
        "une hutte n'est pas la mairie : rien ne tire"
    );
    assert_eq!(
        plan_hall.count(Step::State),
        1,
        "la mairie fait tirer le pas dû"
    );
    assert_eq!(clock_in(&hall), 1, "+1 tick, pas +3");
    assert_eq!(clock_in(&hut_a), 0);
    assert_eq!(clock_in(&hut_b), 0);
    // Et un second appel au même game_time, mairie comprise, ne reticke pas.
    let (again, plan_again) = tick_town_hall(&hall, 42);
    assert!(plan_again.fired.is_empty(), "même game_time : un seul tick");
    assert_eq!(plan_again.state, None);
    assert_eq!(clock_in(&again), 1);
}

#[test]
fn l_etat_rendu_par_update_state_est_relu_dans_le_compound() {
    let expected = update_state(true, &Watch::none(), &mut Attendance::new());
    assert_eq!(
        expected,
        State::Inactive,
        "personne ne regarde : Colony.java:439"
    );
    let (data, plan) = tick_town_hall(&town_hall(), 1);
    assert_eq!(
        plan.state,
        Some(expected),
        "la décision d'état a tiré au premier tick"
    );
    assert_eq!(
        state_in(&data),
        Some(expected),
        "l'état rendu est rangé dans le compound qui sera sauvegardé"
    );
    assert_eq!(
        state_in(&town_hall()),
        None,
        "avant le premier tick, rien de rangé"
    );
}

#[test]
fn apres_rechargement_et_changement_de_dimension_le_compteur_continue() {
    let mut data = town_hall();
    for game_time in 1..=5 {
        data = tick_town_hall(&data, game_time).0;
    }
    // Rechargement : seul le compound traverse, cloné comme le chunk le serait.
    let mut reloaded = data.clone();
    for game_time in 6..=8 {
        reloaded = tick_town_hall(&reloaded, game_time).0;
    }
    assert_eq!(
        clock_in(&reloaded),
        8,
        "le compteur ne repart pas de zéro au rechargement"
    );
    // Changement de dimension : le game_time de l'autre niveau repart de
    // zéro, l'horloge de la colonie, elle, continue.
    let (next, _) = tick_town_hall(&reloaded, 1);
    assert_eq!(
        clock_in(&next),
        9,
        "ni dimension ni rechargement ne remettent à zéro"
    );
}

#[test]
fn le_tick_de_mairie_rejoue_tick_colony_a_l_identique() {
    // Le rejeu de référence : `tick_colony` en continu, jamais relu.
    let mut away = Attendance::new();
    let mut colony = ColonyTick::new(&mut away); // Watch::none, donc INACTIVE
    let mut expected = Vec::new();
    for _ in 0..150 {
        expected.extend(tick_colony(&mut colony, 1).fired);
    }
    // Le même rejeu, mais en relu/rangant le compound à chaque tick.
    let mut data = town_hall();
    let mut got = Vec::new();
    for game_time in 1..=150 {
        let (next, plan) = tick_town_hall(&data, game_time);
        got.extend(plan.fired);
        data = next;
    }
    assert_eq!(
        got, expected,
        "même suite de tirs que tick_colony en continu"
    );
    assert_eq!(clock_in(&data), colony.clock);
    assert_eq!(state_in(&data), Some(colony.state));
}

/// **Le `Watch` injecté traverse jusqu'au tick de la mairie.** `close > 0`
/// rend `ACTIVE` dès la décision d'état (`Colony.java:427-431`, via
/// `gate.rs:111-130`) ; la machine ne tirant qu'un pas par tick
/// (`cadence.rs`, `TickRateStateMachine.java:74-106`), le pas autre que
/// `State` sort au tick suivant, sur le compound rendu par le premier.
/// Sans regard, le premier tick ne tire que `State` et reste `INACTIVE`
/// (`Colony.java:439`).
#[test]
fn le_watch_injecte_dans_le_tick_de_mairie_active_la_colonie() {
    let (watched, first) =
        tick_town_hall_with(&town_hall(), 1, &Watch { close: 1, ..Watch::none() });
    assert_eq!(first.state, Some(State::Active), "Colony.java:427-431");
    let (_, second) = tick_town_hall_with(
        &watched,
        2,
        &Watch { close: 1, ..Watch::none() },
    );
    let fired: Vec<Step> = first
        .fired
        .iter()
        .chain(second.fired.iter())
        .map(|firing| firing.step)
        .collect();
    assert!(
        fired.iter().any(|step| *step != Step::State),
        "une colonie regardée tire un pas de ACTIVE, tiré : {fired:?}"
    );
    assert!(
        second.fired.iter().any(|firing| firing.step != Step::State),
        "le pas autre que State sort au tick 2, l'état ACTIVE étant relu du compound"
    );

    let (_, none) = tick_town_hall_with(&town_hall(), 1, &Watch::none());
    assert_eq!(none.state, Some(State::Inactive), "Colony.java:439");
    assert!(
        none.fired.iter().all(|firing| firing.step == Step::State),
        "sans regard, seul State tire, tiré : {:?}",
        none.fired
    );
}

/// Une colonie dont le compteur d'enfants est au montant donné.
fn colony_with_child_time(time: i32) -> crate::colony::Colony {
    let mut colony =
        crate::colony::Colony::new(7, "Bridgewater", "minecraft:overworld", [0, 70, 0], 1);
    colony.additional_child_time = time;
    colony
}

/// Le pas lent des enfants nomme son appelant réel
/// (`tile_entities::slow::advance_child_time`, via `tick_slow`) avant la règle
/// (`Colony.java:513`), et les deux constantes sont celles de Java.
#[test]
fn le_pas_enfants_dit_son_appelant_et_constantes_de_java() {
    assert_eq!(
        SlowStep::ChildTime.module(),
        "tile_entities::slow::advance_child_time (tick_slow) → wire_tick::child_time::update_child_time"
    );
    assert_eq!(SlowStep::ChildTime.source(), "Colony.java:513");
    assert_eq!(CHILD_TIME_STEP, 500, "MAX_TICKRATE, TickRateConstants.java:11");
    assert_eq!(
        MAX_ADDITIONAL_CHILD_TIME, 70_000,
        "maxAdditionalChildTime, Colony.java:314"
    );
}

/// Enfants et sous le plafond : +500 (`Colony.java:618-620`).
#[test]
fn enfants_sous_le_plafond_le_compteur_avance_de_cinq_cents() {
    let mut colony = colony_with_child_time(0);
    update_child_time(&mut colony, true);
    assert_eq!(colony.additional_child_time, 500, ":619-620");
    update_child_time(&mut colony, true);
    assert_eq!(colony.additional_child_time, 1_000);
}

/// Enfants et au plafond : remis à zéro, pas borné (`Colony.java:618-624`).
#[test]
fn enfants_au_plafond_le_compteur_retombe_a_zero() {
    let mut colony = colony_with_child_time(MAX_ADDITIONAL_CHILD_TIME);
    update_child_time(&mut colony, true);
    assert_eq!(colony.additional_child_time, 0, ":624");
}

/// Pas d'enfant : remis à zéro, même sous le plafond (`Colony.java:618-624`).
#[test]
fn sans_enfant_le_compteur_retombe_a_zero() {
    let mut colony = colony_with_child_time(5_000);
    update_child_time(&mut colony, false);
    assert_eq!(colony.additional_child_time, 0, ":624");
}

/// La dépense refuse quand le compteur est court, sans rien retirer
/// (`Colony.java:1834-1836`).
#[test]
fn la_depense_refuse_quand_le_compteur_est_court() {
    let mut colony = colony_with_child_time(400);
    assert!(!use_additional_child_time(&mut colony, 500), ":1834-1835");
    assert_eq!(colony.additional_child_time, 400, "rien n'est retiré");
}

/// La dépense retire le montant et accepte quand le compteur suffit
/// (`Colony.java:1838-1841`) — montant égal compris.
#[test]
fn la_depense_retire_le_montant_quand_le_compteur_suffit() {
    let mut colony = colony_with_child_time(1_200);
    assert!(use_additional_child_time(&mut colony, 500), ":1838-1840");
    assert_eq!(colony.additional_child_time, 700);
    assert!(use_additional_child_time(&mut colony, 700), "égal : pas refusé");
    assert_eq!(colony.additional_child_time, 0);
}

/// Le compteur survit à l'aller-retour NBT sous la clé de Java (`childTime`,
/// `TAG_CHILD_TIME` lu `Colony.java:765`, écrit `:925`), et une colonie neuve
/// part à zéro (`:309`).
#[test]
fn le_compteur_d_enfants_survit_a_l_aller_retour_nbt() {
    let fresh =
        crate::colony::Colony::new(7, "Bridgewater", "minecraft:overworld", [0, 70, 0], 1);
    assert_eq!(fresh.additional_child_time, 0, "une colonie neuve part à 0");
    let colony = colony_with_child_time(1_234);
    let data = colony.to_compound();
    assert_eq!(
        data.get(&"childTime".into()),
        Some(&Tag::Int(1_234)),
        "la clé de TAG_CHILD_TIME (NbtTagConstants.java:83)"
    );
    let read = crate::colony::Colony::from_compound(&data);
    assert_eq!(read.additional_child_time, 1_234, "relu tel quel (:765)");
    assert_eq!(
        crate::colony::Colony::from_compound(&Compound::from([])).additional_child_time,
        0,
        "clé absente : le getInt de Java rend 0"
    );
}
