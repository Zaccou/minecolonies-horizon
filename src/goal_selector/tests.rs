//! Les scénarios de bout en bout du sélecteur, chacun contre sa ligne Java.
//!
//! Les tests de `flags.rs` et `table.rs` vérifient les pièces ; ceux-ci vérifient
//! la règle : qui démarre, dans quel ordre, qui s'arrête, et quel refus sort. Tous
//! citent la ligne de `CustomGoalSelector.java` qu'ils tranchent, et les quatre
//! tables réelles servent de cas de référence — un désaccord entre le port et la
//! table doit casser ici, pas dans une revue.

use super::flags::{Flag, Flags};
use super::selector::{
    can_be_replaced_by, Entry, EntryId, Event, GoalId, Refusal, Report, Row, Selector, StopReason,
    Use,
};
use super::table::{CAVALRY_HORSE, CITIZEN, HOSTILE_TARGETS, VISITOR};

/// Un sélecteur dont les buts sont `(priorité, drapeaux)`, dans cet ordre.
fn selector_of(goals: &[(i32, Flags)]) -> Selector {
    let mut selector = Selector::new();
    for (priority, flags) in goals {
        selector.add_goal(*priority, *flags);
    }
    selector
}

fn ready(goal: u16) -> Row {
    Row::ready(GoalId(goal))
}

// ---------------------------------------------------------------------------
// 1. L'échantillonnage du démarrage
// ---------------------------------------------------------------------------

// `:217` : `counter == 1` et rien d'autre. `counter` est incrémenté en `:205`,
// donc la première tique voit `1` et démarre.
#[test]
fn the_first_tick_starts_every_ready_and_compatible_goal() {
    let mut selector = selector_of(&[
        (1, Flags::of(&[Flag::Move])),
        (2, Flags::of(&[Flag::Look])),
    ]);
    let rows = [ready(0), ready(1)];
    let trace = selector.tick(&Report::new(&rows));

    assert_eq!(trace.counter, 1);
    assert_eq!(trace.started(), vec![GoalId(0), GoalId(1)]);
    assert!(selector.is_running(GoalId(0)));
    assert!(selector.is_running(GoalId(1)));
}

// `:235-238` : `counter` monte jusqu'à 4 puis retombe à 0, et `:217` ne démarre
// qu'à `1` — donc une tique sur quatre. Une tique 2, 3 ou 4 ne démarre rien, même
// si le but est prêt.
#[test]
fn a_goal_can_only_start_on_one_tick_out_of_four() {
    let mut selector = selector_of(&[(1, Flags::of(&[Flag::Move]))]);
    let rows = [Row::not_ready(GoalId(0))];

    // Tique 1 : prêt à démarrer, mais `canUse()` dit non.
    let first = selector.tick(&Report::new(&rows));
    assert_eq!(first.counter, 1);
    assert_eq!(first.refusal(GoalId(0)), Some(Refusal::NotReady));

    // Tiques 2 à 4 : prêtes, mais ce n'est pas une tique de démarrage.
    let rows = [ready(0)];
    for expected in [2u8, 3, 4] {
        let trace = selector.tick(&Report::new(&rows));
        assert_eq!(trace.counter, expected);
        assert!(trace.started().is_empty(), "tique {expected}");
        assert!(!selector.is_running(GoalId(0)));
    }

    // Tique 5 : le compteur est retombé à 1 (`:235-238`), le but démarre.
    let trace = selector.tick(&Report::new(&rows));
    assert_eq!(trace.counter, 1);
    assert_eq!(trace.started(), vec![GoalId(0)]);
}

// `:205` incrémente, `:235-238` remet à zéro seulement quand il dépasse 3 : entre
// deux tiques, la valeur publique est `0..=3`.
#[test]
fn the_counter_between_ticks_is_three_at_most() {
    let mut selector = selector_of(&[(1, Flags::of(&[Flag::Move]))]);
    let rows = [Row::not_ready(GoalId(0))];
    let mut seen = Vec::new();
    for _ in 0..8 {
        let trace = selector.tick(&Report::new(&rows));
        seen.push(trace.counter);
        assert!(selector.counter() <= 3, "entre deux tiques");
    }
    assert_eq!(seen, vec![1, 2, 3, 4, 1, 2, 3, 4]);
}

// ---------------------------------------------------------------------------
// 2. Priorité et préemption
// ---------------------------------------------------------------------------

// `:186` : `canBeReplacedBy` n'est vrai que si la priorité du candidat est
// **strictement** plus petite. Priorité 1 tient le drapeau, priorité 2 attend.
#[test]
fn the_lower_priority_number_keeps_the_flag() {
    let mut selector = selector_of(&[
        (1, Flags::of(&[Flag::Move])),
        (2, Flags::of(&[Flag::Move])),
    ]);
    let rows = [ready(0), ready(1)];
    let trace = selector.tick(&Report::new(&rows));

    assert_eq!(trace.started(), vec![GoalId(0)]);
    assert_eq!(
        trace.refusal(GoalId(1)),
        Some(Refusal::Blocked {
            goal: GoalId(0),
            priority: 1,
        })
    );
    assert_eq!(selector.holder(Flag::Move).map(|entry| entry.goal), Some(GoalId(0)));
}

// `:186`, cas égal : deux buts de même priorité ne se remplacent jamais, donc le
// second attend indéfiniment tant que le premier est en cours.
#[test]
fn equal_priorities_never_replace_each_other() {
    let mut selector = selector_of(&[
        (5, Flags::of(&[Flag::Move])),
        (5, Flags::of(&[Flag::Move])),
    ]);
    let rows = [ready(0), ready(1)];
    let trace = selector.tick(&Report::new(&rows));

    assert_eq!(trace.started(), vec![GoalId(0)]);
    assert_eq!(
        trace.refusal(GoalId(1)),
        Some(Refusal::Blocked {
            goal: GoalId(0),
            priority: 5,
        })
    );
    // La fonction, séparément : strictement plus petit, sinon non.
    let first = selector.entries()[0];
    let second = selector.entries()[1];
    assert!(!can_be_replaced_by(&first, &second));
    assert!(!can_be_replaced_by(&second, &first));
}

// `:223` et `:226` : un but plus fort arrête le détenteur de son drapeau, prend le
// drapeau, puis démarre — dans cet ordre. `:229` le tique dans la même tique.
#[test]
fn a_stronger_goal_stops_the_holder_and_starts_in_the_same_tick() {
    let mut selector = selector_of(&[(0, Flags::of(&[Flag::Move]))]);
    let rows = [ready(0)];
    selector.tick(&Report::new(&rows));
    assert!(selector.is_running(GoalId(0)));

    // Un but plus fort arrive après coup, comme un but enregistré plus tard.
    selector.add_goal(-1, Flags::of(&[Flag::Move]));
    let rows = [ready(0), ready(1)];
    // Tiques 2 à 4 : rien ne peut démarrer, mais le détenteur est déjà en place.
    for _ in 0..3 {
        let quiet = selector.tick(&Report::new(&rows));
        assert!(quiet.started().is_empty());
    }
    let trace = selector.tick(&Report::new(&rows));

    assert_eq!(
        trace.stopped(),
        vec![(GoalId(0), StopReason::Replaced)],
        "le détenteur du drapeau est arrêté par :223"
    );
    assert_eq!(trace.started(), vec![GoalId(1)]);
    assert_eq!(trace.ticked(), vec![GoalId(0), GoalId(1)]);
    assert!(!selector.is_running(GoalId(0)));
    assert!(selector.is_running(GoalId(1)));

    // Ordre : l'arrêt précède le démarrage, lui-même précède la tique.
    let tail: Vec<Event> = trace.events.iter().rev().take(3).rev().copied().collect();
    assert_eq!(
        tail,
        vec![
            Event::Stopped {
                entry: EntryId(0),
                goal: GoalId(0),
                reason: StopReason::Replaced
            },
            Event::Started {
                entry: EntryId(1),
                goal: GoalId(1)
            },
            Event::Ticked {
                entry: EntryId(1),
                goal: GoalId(1)
            },
        ]
    );
}

// La première moitié de `canBeReplacedBy` que `:186` appelle sans la nommer :
// `Goal.isInterruptable()` faux, et **aucune** priorité ne remplace le détenteur.
// Le jeu vise la même règle (`horizon-client/src/mobs/goals.rs:182`).
#[test]
fn a_non_interruptable_holder_is_never_replaced() {
    let mut selector = selector_of(&[(0, Flags::of(&[Flag::Move]))]);
    let first = EntryId(0);
    selector.set_interruptable(first, false);

    let rows = [ready(0)];
    selector.tick(&Report::new(&rows));
    assert!(selector.is_running(GoalId(0)));

    // Un but bien plus fort, enregistré plus tard.
    selector.add_goal(-10, Flags::of(&[Flag::Move]));
    let rows = [ready(0), ready(1)];
    for _ in 0..3 {
        selector.tick(&Report::new(&rows));
    }
    let trace = selector.tick(&Report::new(&rows));

    assert!(trace.started().is_empty());
    assert_eq!(
        trace.refusal(GoalId(1)),
        Some(Refusal::Blocked {
            goal: GoalId(0),
            priority: 0,
        })
    );
    assert!(selector.is_running(GoalId(0)));
    assert!(!selector.is_running(GoalId(1)));
}

// MineColonies ne redéfinit jamais `isInterruptable` (`grep` sur `src/main/java` :
// zéro occurrence) : toutes les lignes des quatre tables sont interruptibles, donc
// la règle ci-dessus ne change aucune des tables mesurées.
#[test]
fn every_measured_row_is_interruptable() {
    for table in [CITIZEN, VISITOR, CAVALRY_HORSE, HOSTILE_TARGETS] {
        let selector = Selector::from_table(table.rows);
        for entry in selector.entries() {
            assert!(entry.interruptable, "{} : {}", table.entity, entry.java);
        }
    }
}

// `:217` exige `!isRunning()` : un but en cours n'est jamais démarré une seconde
// fois. Le refus est un diagnostic — Java n'évalue même pas `canUse()` pour lui.
#[test]
fn a_goal_already_running_is_never_started_again() {
    let mut selector = selector_of(&[(1, Flags::of(&[Flag::Move]))]);
    let rows = [ready(0)];
    selector.tick(&Report::new(&rows));

    // Tiques 2 à 4 : `AlreadyRunning` n'est signalé qu'aux tiques de démarrage.
    for _ in 0..3 {
        let trace = selector.tick(&Report::new(&rows));
        assert_eq!(trace.refusal(GoalId(0)), None);
    }
    let trace = selector.tick(&Report::new(&rows));
    assert_eq!(trace.refusal(GoalId(0)), Some(Refusal::AlreadyRunning));
    assert!(trace.started().is_empty());
    assert_eq!(trace.ticked(), vec![GoalId(0)]);
}

// `:211` : un drapeau désactivé arrête le but qui le tient, à la tique suivante,
// sans attendre une tique de démarrage.
#[test]
fn disabling_a_flag_stops_its_holder_on_the_next_tick() {
    let mut selector = selector_of(&[(0, Flags::of(&[Flag::Move, Flag::Look]))]);
    let rows = [ready(0)];
    selector.tick(&Report::new(&rows));
    assert!(selector.is_running(GoalId(0)));

    selector.disable_control_flag(Flag::Look);
    // Tique 2 : `:211` arrête, `:217` ne redémarre pas (counter != 1).
    let trace = selector.tick(&Report::new(&rows));
    assert_eq!(
        trace.stopped(),
        vec![(GoalId(0), StopReason::FlagDisabled(Flag::Look))]
    );
    assert!(!selector.is_running(GoalId(0)));
    assert!(trace.started().is_empty());
}

// Un drapeau désactivé refuse aussi le démarrage (`goalContainsDisabledFlag`,
// `:218`), et le refus nomme le drapeau.
#[test]
fn a_disabled_flag_refuses_the_start_and_names_itself() {
    let mut selector = selector_of(&[(0, Flags::of(&[Flag::Jump]))]);
    selector.disable_control_flag(Flag::Jump);
    let rows = [ready(0)];
    let trace = selector.tick(&Report::new(&rows));
    assert_eq!(
        trace.refusal(GoalId(0)),
        Some(Refusal::FlagDisabled(Flag::Jump))
    );
    assert!(trace.started().is_empty());
}

// `setControlFlag` (`:281-292`) est la seule porte qui active ou coupe, et
// réactiver rend le but démarrable à la tique de démarrage suivante.
#[test]
fn re_enabling_a_flag_lets_the_goal_start_again_on_the_next_sampling_tick() {
    let mut selector = selector_of(&[(0, Flags::of(&[Flag::Jump]))]);
    let rows = [ready(0)];
    selector.tick(&Report::new(&rows));
    selector.set_control_flag(Flag::Jump, false);
    let stopped = selector.tick(&Report::new(&rows));
    assert_eq!(
        stopped.stopped(),
        vec![(GoalId(0), StopReason::FlagDisabled(Flag::Jump))]
    );

    selector.set_control_flag(Flag::Jump, true);
    // Tiques 3 et 4 : ce ne sont pas des tiques de démarrage.
    for _ in 0..2 {
        let quiet = selector.tick(&Report::new(&rows));
        assert!(quiet.started().is_empty());
    }
    // Tique 5 : oui.
    let trace = selector.tick(&Report::new(&rows));
    assert_eq!(trace.started(), vec![GoalId(0)]);
}

// ---------------------------------------------------------------------------
// 3. Les buts sans drapeau — la règle 4
// ---------------------------------------------------------------------------

// `:209` et `:218` : `!hasFlags` démarre sur le seul `canUse()`, sans consulter le
// tableau ; `:211` ne peut l'arrêter que par `canContinueToUse()`. C'est le cas
// réel d'`EntityAIInteractToggleAble` (`table::GoalKind::InteractToggleAble`).
#[test]
fn a_flagless_goal_starts_alongside_everything() {
    let mut selector = selector_of(&[
        (0, Flags::of(&[Flag::Jump])),
        (9, Flags::NONE),
    ]);
    let rows = [ready(0), ready(1)];
    let trace = selector.tick(&Report::new(&rows));
    assert_eq!(trace.started(), vec![GoalId(0), GoalId(1)]);
    assert!(selector.is_running(GoalId(1)));
}

// Le corollaire, et le vrai danger du `!hasFlags` : aucun but ne peut le remplacer,
// même un but de priorité plus forte réclamant les quatre drapeaux — il n'en tient
// aucun (`:186` ne teste que les drapeaux du candidat contre le tableau).
#[test]
fn a_flagless_goal_cannot_be_preempted_by_anything() {
    let mut selector = selector_of(&[
        (0, Flags::of(&[Flag::Jump])),
        (5, Flags::NONE),
    ]);
    let rows = [ready(0), ready(1)];
    selector.tick(&Report::new(&rows));

    selector.add_goal(-10, Flags::ALL);
    let rows = [ready(0), ready(1), ready(2)];
    for _ in 0..3 {
        selector.tick(&Report::new(&rows));
    }
    let trace = selector.tick(&Report::new(&rows));

    // Le but fort prend JUMP : le but de priorité 0 tombe, le flagless reste.
    assert_eq!(
        trace.stopped(),
        vec![(GoalId(0), StopReason::Replaced)],
        "seul le détenteur d'un drapeau peut être remplacé"
    );
    assert!(selector.is_running(GoalId(1)));
    assert!(trace.started().contains(&GoalId(2)));
}

// ---------------------------------------------------------------------------
// 4. Les refus nommés qui ne changent aucune décision
// ---------------------------------------------------------------------------

// Une cible disparue est un `false` de plus pour Java (`TargetGoal.canUse()`), donc
// le même état que `NotReady` — seul le refus diffère. C'est la seule différence, et
// le test l'exige : mêmes buts en cours, refus différents.
#[test]
fn a_vanished_target_changes_the_refusal_not_the_state() {
    let mut vanished = selector_of(&[(1, Flags::of(&[Flag::Target]))]);
    let rows = [Row::target_gone(GoalId(0))];
    let gone = vanished.tick(&Report::new(&rows));

    let mut absent = selector_of(&[(1, Flags::of(&[Flag::Target]))]);
    let rows = [Row::not_ready(GoalId(0))];
    let not_yet = absent.tick(&Report::new(&rows));

    assert_eq!(gone.refusal(GoalId(0)), Some(Refusal::TargetGone));
    assert_eq!(not_yet.refusal(GoalId(0)), Some(Refusal::NotReady));
    assert_eq!(gone.started(), not_yet.started());
    assert_eq!(
        vanished.running_entries().count(),
        absent.running_entries().count()
    );
}

// Un but sans observation : le port ne suppose pas qu'il est prêt. Il refuse, et
// il arrête ce but s'il tournait (on ne sait pas qu'il peut continuer).
#[test]
fn a_goal_without_an_observation_is_refused_by_name() {
    let mut selector = selector_of(&[(1, Flags::of(&[Flag::Move]))]);
    let trace = selector.tick(&Report::empty());
    assert_eq!(trace.refusal(GoalId(0)), Some(Refusal::NoObservation));
    assert!(trace.started().is_empty());

    // En cours, puis plus observé : il s'arrête, faute de savoir.
    let mut running = selector_of(&[(1, Flags::of(&[Flag::Move]))]);
    let rows = [ready(0)];
    running.tick(&Report::new(&rows));
    assert!(running.is_running(GoalId(0)));
    let trace = running.tick(&Report::empty());
    assert_eq!(
        trace.stopped(),
        vec![(GoalId(0), StopReason::CannotContinue)]
    );
}

// `Refusal::Blocked` porte la priorité du bloqueur : c'est ce qui rend le refus
// vérifiable contre la table, pas seulement vrai.
#[test]
fn a_blocked_refusal_carries_the_blocking_priority() {
    let mut selector = selector_of(&[
        (3, Flags::of(&[Flag::Look, Flag::Move])),
        (7, Flags::of(&[Flag::Look])),
    ]);
    let rows = [ready(0), ready(1)];
    let trace = selector.tick(&Report::new(&rows));
    assert_eq!(
        trace.refusal(GoalId(1)),
        Some(Refusal::Blocked {
            goal: GoalId(0),
            priority: 3,
        })
    );
}

// ---------------------------------------------------------------------------
// 5. Les quatre tables réelles
// ---------------------------------------------------------------------------

// `EntityCitizen.java:350-355` : `0` flotte (JUMP), `0` bascule (aucun drapeau),
// `1` regarde-et-s-approche (MOVE|LOOK), `2` le même pour un citoyen, `3` regarde
// (LOOK). Les deux buts de regard ont **les mêmes drapeaux** à deux priorités
// voisines : `1` gagne, `2` et `3` sont bloqués par lui.
#[test]
fn the_citizen_selector_starts_float_the_toggle_and_the_first_look_goal() {
    let mut selector = Selector::from_table(CITIZEN.rows);
    let rows: Vec<Row> = (0..CITIZEN.rows.len() as u16).map(ready).collect();
    let trace = selector.tick(&Report::new(&rows));

    assert_eq!(trace.started(), vec![GoalId(0), GoalId(1), GoalId(2)]);
    assert_eq!(
        trace.refusal(GoalId(3)),
        Some(Refusal::Blocked {
            goal: GoalId(2),
            priority: 1,
        })
    );
    assert_eq!(
        trace.refusal(GoalId(4)),
        Some(Refusal::Blocked {
            goal: GoalId(2),
            priority: 1,
        })
    );
    assert_eq!(selector.holder(Flag::Move).map(|entry| entry.goal), Some(GoalId(2)));
    assert_eq!(selector.holder(Flag::Look).map(|entry| entry.goal), Some(GoalId(2)));
    assert_eq!(selector.holder(Flag::Jump).map(|entry| entry.goal), Some(GoalId(0)));
    assert_eq!(selector.holder(Flag::Target), None);
}

// `VisitorCitizen.java:140-146` : la porte (`MOVE`, `1`) bloque les deux buts de
// regard qui veulent `MOVE`, mais pas le troisième, qui ne veut que `LOOK`.
#[test]
fn the_visitor_selector_starts_float_the_door_the_toggle_and_the_last_look() {
    let mut selector = Selector::from_table(VISITOR.rows);
    let rows: Vec<Row> = (0..VISITOR.rows.len() as u16).map(ready).collect();
    let trace = selector.tick(&Report::new(&rows));

    assert_eq!(
        trace.started(),
        vec![GoalId(0), GoalId(1), GoalId(2), GoalId(5)]
    );
    assert_eq!(
        trace.refusal(GoalId(3)),
        Some(Refusal::Blocked {
            goal: GoalId(1),
            priority: 1,
        })
    );
}

// `CavalryHorseEntity.java:188-198` : les clés de vanilla (`0`, `3`, `4`, `6`, `7`,
// `8`, `9`, `10`) et leurs drapeaux donnent un résultat qu'on ne devine pas —
// `Breed` (`4`, MOVE|LOOK) est bloqué par `FollowParent` (`3`, MOVE), donc `LOOK`
// reste libre pour `LookAtPlayerGoal` (`8`).
#[test]
fn the_horse_selector_starts_float_follow_parent_and_look_at_player() {
    let mut selector = Selector::from_table(CAVALRY_HORSE.rows);
    let rows: Vec<Row> = (0..CAVALRY_HORSE.rows.len() as u16).map(ready).collect();
    let trace = selector.tick(&Report::new(&rows));

    assert_eq!(
        trace.started(),
        vec![GoalId(0), GoalId(1), GoalId(5)],
        "0 flotte (JUMP), 1 suit son parent (MOVE), 5 regarde le joueur (LOOK)"
    );
    // `2` Breed (MOVE|LOOK, priorité 4) est bloqué par `1` (MOVE, priorité 3).
    assert_eq!(
        trace.refusal(GoalId(2)),
        Some(Refusal::Blocked {
            goal: GoalId(1),
            priority: 3,
        })
    );
    // `7` RandomStand (JUMP, priorité 10) est bloqué par `0` (JUMP, priorité 0).
    assert_eq!(
        trace.refusal(GoalId(7)),
        Some(Refusal::Blocked {
            goal: GoalId(0),
            priority: 0,
        })
    );
}

// `EventHandler.java:143-145` : deux `NearestAttackableTargetGoal`, `6` et `7`, tous
// deux `TARGET`. Un but par drapeau (`:40`) : le second ne démarre pas tant que le
// premier tourne, même dans le sélecteur des cibles.
#[test]
fn the_two_hostile_targets_cannot_run_together() {
    let mut selector = Selector::from_table(HOSTILE_TARGETS.rows);
    let rows = [ready(0), ready(1)];
    let trace = selector.tick(&Report::new(&rows));

    assert_eq!(trace.started(), vec![GoalId(0)]);
    assert_eq!(
        trace.refusal(GoalId(1)),
        Some(Refusal::Blocked {
            goal: GoalId(0),
            priority: 6,
        })
    );
    assert_eq!(
        selector.holder(Flag::Target).map(|entry| entry.goal),
        Some(GoalId(0))
    );
}

// ---------------------------------------------------------------------------
// 6. Enregistrement, retrait, import
// ---------------------------------------------------------------------------

// `:135` crée un `WrappedGoal` neuf : le même `Goal` deux fois donne deux entrées
// qui partagent `isRunning`, donc la seconde est refusée `AlreadyRunning`, et
// `:144-151` retire **les deux**.
#[test]
fn the_same_goal_registered_twice_shares_its_running_state() {
    let mut selector = Selector::new();
    selector.add_goal(1, Flags::of(&[Flag::Move]));
    selector.add_goal_for(GoalId(0), 2, Flags::of(&[Flag::Look]));
    assert_eq!(selector.entries().len(), 2);

    let rows = [ready(0)];
    let trace = selector.tick(&Report::new(&rows));
    assert_eq!(trace.started(), vec![GoalId(0)]);
    assert_eq!(trace.refusal(GoalId(0)), Some(Refusal::AlreadyRunning));

    let removed = selector.remove_goal(GoalId(0));
    assert_eq!(removed.len(), 2);
    assert!(selector.entries().is_empty());
    assert!(!selector.is_running(GoalId(0)));
    // Le port efface la case du drapeau (en-tête de `selector.rs`) : plus de
    // référence morte, là où `:142-152` la laisse.
    assert_eq!(selector.holder(Flag::Move), None);
    assert_eq!(selector.holder(Flag::Look), None);
}

// `:123-126` : `importFrom` ne fait que **poser** les drapeaux désactivés. Un
// drapeau coupé avant l'import reste coupé après, et un drapeau coupé dans la
// source arrive coupé.
#[test]
fn importing_accumulates_disabled_flags_and_never_clears_one() {
    let mut source = selector_of(&[(1, Flags::of(&[Flag::Move, Flag::Jump]))]);
    let rows = [ready(0)];
    source.tick(&Report::new(&rows));
    source.disable_control_flag(Flag::Jump);

    let mut target = Selector::new();
    target.disable_control_flag(Flag::Look);
    target.import_from(&source);

    assert!(target.is_disabled(Flag::Look), "déjà coupé ici, le reste");
    assert!(target.is_disabled(Flag::Jump), "coupé dans la source, arrive coupé");
    assert!(!target.is_disabled(Flag::Move));
    // Les buts et l'état en cours sont repris (`:111-120`).
    assert_eq!(target.entries().len(), 1);
    assert!(target.is_running(GoalId(0)));
}

// La conséquence mesurée de la copie : en Java `:118` alias le set, donc un but
// ajouté après l'import apparaît des deux côtés. Ici non — c'est la divergence
// assumée de l'en-tête de `selector.rs`, et elle est figée ici pour qu'elle ne
// change pas en silence.
#[test]
fn the_import_copies_the_registrations_instead_of_aliasing_them() {
    let mut source = selector_of(&[(1, Flags::of(&[Flag::Move]))]);
    let mut target = Selector::new();
    target.import_from(&source);

    target.add_goal(2, Flags::of(&[Flag::Look]));
    assert_eq!(target.entries().len(), 2);
    assert_eq!(source.entries().len(), 1, "Java les partagerait (:118)");

    source.add_goal(3, Flags::of(&[Flag::Target]));
    assert_eq!(target.entries().len(), 2);
}

// `getRunningGoals()` (`:247-251`) filtre `isRunning` : un but arrêté sort de la
// liste même s'il tient encore un drapeau dans le tableau — c'est le cas de
// `:211`, qui arrête sans libérer la case.
#[test]
fn the_running_list_is_the_goals_that_are_running_not_the_flag_holders() {
    let mut selector = selector_of(&[(1, Flags::of(&[Flag::Move]))]);
    let rows = [ready(0)];
    selector.tick(&Report::new(&rows));
    assert_eq!(selector.running_entries().count(), 1);

    selector.disable_control_flag(Flag::Move);
    let trace = selector.tick(&Report::new(&rows));
    assert_eq!(
        trace.stopped(),
        vec![(GoalId(0), StopReason::FlagDisabled(Flag::Move))]
    );
    assert_eq!(selector.running_entries().count(), 0);
    // La case n'est pas libérée par l'arrêt — seul un démarrage la remplace
    // (`:222-224`).
    assert_eq!(
        selector.holder(Flag::Move).map(|entry| entry.goal),
        Some(GoalId(0))
    );
}

// ---------------------------------------------------------------------------
// 7. Ce que le sélecteur ne fait pas tout seul
// ---------------------------------------------------------------------------

// Un but qui a le droit de démarrer et qui tourne déjà ne produit ni `Started` ni
// `Refused` aux tiques 2..4 : le sélecteur ne travaille le démarrage qu'à `counter
// == 1` (`:217`), et c'est là tout le gain de `:195-197`. Une implémentation qui
// vérifierait `canUse()` à chaque tique passerait tous les autres tests et
// casserait celui-ci.
#[test]
fn nothing_is_evaluated_for_a_start_between_the_sampling_ticks() {
    let mut selector = selector_of(&[(1, Flags::of(&[Flag::Move]))]);
    let rows = [ready(0)];
    selector.tick(&Report::new(&rows));
    let quiet: Vec<Event> = (0..3)
        .flat_map(|_| selector.tick(&Report::new(&rows)).events)
        .collect();
    assert!(
        quiet
            .iter()
            .all(|event| matches!(event, Event::Ticked { .. })),
        "{quiet:?}"
    );
}

// Un but qui ne peut plus continuer mais qui veut redémarrer le fait **dans la même
// tique** : `:211` arrête, puis `:217` le retrouve `!isRunning()` et `canUse()` vrai.
#[test]
fn a_goal_that_stops_can_restart_in_the_same_tick() {
    let mut selector = selector_of(&[(1, Flags::of(&[Flag::Move]))]);
    let rows = [ready(0)];
    selector.tick(&Report::new(&rows));
    for _ in 0..3 {
        selector.tick(&Report::new(&rows));
    }

    let rows = [Row::ready_but(GoalId(0), false)];
    let trace = selector.tick(&Report::new(&rows));
    assert_eq!(
        trace.stopped(),
        vec![(GoalId(0), StopReason::CannotContinue)]
    );
    assert_eq!(trace.started(), vec![GoalId(0)]);
    assert!(selector.is_running(GoalId(0)));
}

// `Use::as_bool` est la lecture que fait Java de `canUse()` (`:218`) : seule
// `Ready` est vraie, `TargetGone` est un `false` comme les autres.
#[test]
fn only_ready_is_a_true_for_can_use() {
    assert!(Use::Ready.as_bool());
    assert!(!Use::NotReady.as_bool());
    assert!(!Use::TargetGone.as_bool());
}

// Un sélecteur neuf n'a ni but, ni drapeau tenu, ni but en cours — et son premier
// `tick` ne démarre rien sans table.
#[test]
fn a_fresh_selector_is_empty_and_its_first_tick_starts_nothing() {
    let mut selector = Selector::new();
    assert!(selector.entries().is_empty());
    for flag in Flag::ALL {
        assert_eq!(selector.holder(flag), None);
        assert!(!selector.is_disabled(flag));
    }
    assert_eq!(selector.counter(), 0);
    let trace = selector.tick(&Report::empty());
    assert!(trace.events.is_empty());
    assert_eq!(selector.ticks(), 1);
}

// `Entry` garde sa source : une entrée construite depuis une table cite la ligne
// `addGoal`, pas une ligne inventée.
#[test]
fn a_table_entry_keeps_its_java_line() {
    let selector = Selector::from_table(CITIZEN.rows);
    let entry: &Entry = &selector.entries()[4];
    assert_eq!(entry.goal, GoalId(4));
    assert_eq!(entry.priority, 3);
    assert_eq!(entry.java, "core/entity/citizen/EntityCitizen.java:355");
    assert_eq!(entry.flags, Flags::of(&[Flag::Look]));
}
