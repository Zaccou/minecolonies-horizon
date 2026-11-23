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
