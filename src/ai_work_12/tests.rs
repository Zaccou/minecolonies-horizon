//! Les scénarios : des faits poussés dans la machine, et la suite d'états que Java
//! produirait. C'est le test qui compte — un état isolé peut être juste et la suite
//! fausse.
//!
//! Chaque test nomme la ligne Java qui décide de la transition, et les cadences sont
//! celles des constructeurs (`EntityAIWorkHealer.java:86-93`,
//! `EntityAIWorkUndertaker.java:90-96`, `AbstractEntityAICrafting.java:164`) : la
//! première passe de chaque transition tourne toujours, parce que son compte-à-rebours
//! part de zéro (`TickingTransition.java:118-121`).

use crate::ai::facts::{Pos, WorldFacts};
use crate::ai::state::{Machine, WorkerState, ENTITY_AI_TICKRATE};
use crate::ai_work_12::enchanter::{gather_and_drain, MAX_PROGRESS_TICKS, XP_PER_DRAIN};
use crate::ai_work_12::facts::{
    CureStock, DrainWorker, HealerFacts, InjuredPlayer, Patient, PatientState, RemotePatient,
    ServiceJob, ServiceMemory, ServiceScene, UndertakerFacts,
};
use crate::ai_work_12::healer::{cure, cure_player, BASE_XP_GAIN, XP_PER_PLAYER_HEAL};
use crate::ai_work_12::undertaker::{dig_grave, XP_PER_DIG};
use crate::ai_work_12::{
    at_hut, Effect, EnchanterFacts, ServiceAi, ServiceOutcome, ServiceRefusal, ServiceState,
    ServiceTrade,
};
use crate::citizens::happiness::disease::Disease;
use crate::entity::data::Skills;
use crate::jobs::Skill;

/// Fait tourner `ai` `count` fois et rend les issues, dans l'ordre.
fn walk(ai: &mut ServiceAi, scene: &mut ServiceScene, count: usize) -> Vec<ServiceOutcome> {
    (0..count).map(|_| ai.tick(scene)).collect()
}

/// Les états visités, l'état de départ inclus.
fn states(start: ServiceState, outcomes: &[ServiceOutcome]) -> Vec<ServiceState> {
    let mut visited = vec![start];
    for outcome in outcomes {
        visited.push(outcome.state);
    }
    visited
}

#[test]
fn la_hutte_est_atteinte_a_quatre_blocs_inclusif() {
    // `walkToBuilding()` (`AbstractEntityAIBasic.java:757-766`) :
    // `BUILDING_REACH_DIST` = 4 (`EntityNavigationUtils.java:20`, `:123`), arrivée
    // inclusive (`dist <= reach`, `:72`).
    let mut facts = WorldFacts::new();
    facts.building.position = Pos::new(0, 64, 0);
    facts.worker.at = Pos::new(4, 64, 0);
    assert!(at_hut(&facts), "quatre blocs pile, c'est arrivé");
    facts.worker.at = Pos::new(5, 64, 0);
    assert!(!at_hut(&facts), "cinq blocs, encore en marche");
    facts.worker.at = Pos::new(7, 64, 0);
    assert!(!at_hut(&facts), "sept, c'est walkToWorkPos, pas walkToBuilding");
}

#[test]
fn a_healer_near_his_hut_is_no_longer_refused_for_not_being_at_the_hospital() {
    // `walkToBuilding()` (`EntityAIWorkHealer.java:106-109`) : la porte de `decide`
    // se lit sur la scene — hutte a (20, 64, 20), citoyen a (23, 64, 20), donc
    // `at_hut` (cf. `la_hutte_est_atteinte_a_quatre_blocs_inclusif`).
    // Arbitrage du 12/12/2026 : le ticket citait a tort les 7 blocs de
    // `walkToWorkPos` (`AbstractEntityAIBasic.java:791`, `:807`) ; `walkToBuilding`
    // (`:757-766` -> `EntityNavigationUtils.java:123`) passe `BUILDING_REACH_DIST`
    // = 4, et c'est ce que mesure deja `at_hut` dans ce module.
    let mut world = WorldFacts::new();
    world.building.position = Pos::new(20, 64, 20);
    world.worker.at = Pos::new(23, 64, 20);
    let mut ai = ServiceAi::new(ServiceTrade::Healer);
    let mut scene = ai.scene(world);
    assert!(
        scene.healer().expect("une scene de guerisseur").at_hospital,
        "a trois blocs de la hutte, le guerisseur est arrive"
    );
    let outcomes = walk(&mut ai, &mut scene, 3);
    // La troisieme passe est celle de `DECIDE` : aucun patient (`:233`), mais plus
    // le refus d'arrivee.
    assert_eq!(outcomes[2].why_not(), Some(ServiceRefusal::NoPatient));
}

#[test]
fn a_healer_far_from_his_hut_is_still_refused_for_not_being_at_the_hospital() {
    // Hutte a (20, 64, 20), citoyen a (40, 64, 40) : l'arrivee n'est pas declaree.
    let mut world = WorldFacts::new();
    world.building.position = Pos::new(20, 64, 20);
    world.worker.at = Pos::new(40, 64, 40);
    let mut ai = ServiceAi::new(ServiceTrade::Healer);
    let mut scene = ai.scene(world);
    assert!(
        !scene.healer().expect("une scene de guerisseur").at_hospital,
        "a vingt blocs de la hutte, le guerisseur marche encore"
    );
    let outcomes = walk(&mut ai, &mut scene, 3);
    assert_eq!(
        outcomes[2].why_not(),
        Some(ServiceRefusal::NotAtHospital),
        "`decide` (`EntityAIWorkHealer.java:106-109`) refuse toujours"
    );
}

#[test]
fn unreported_hut_and_citizen_do_not_count_as_arrival() {
    // `WorldFacts::new()` : hutte et citoyen au defaut (0, 64, 0) — absent n'est
    // pas arrive, meme si la distance est nulle.
    let ai = ServiceAi::new(ServiceTrade::Healer);
    let scene = ai.scene(WorldFacts::new());
    assert!(
        !scene.healer().expect("une scene de guerisseur").at_hospital,
        "aucune position rapportee, aucune arrivee declaree"
    );
}

#[test]
fn tick_recopies_hut_arrival_into_the_healer_facts() {
    // `walkToBuilding()` (`EntityAIWorkHealer.java:106-109`) : la porte se lit sur
    // les faits du métier, et `ServiceAi::tick` les recopie depuis le monde avant
    // la passe. Scene faite par `scene_with` : `at_hospital` part a faux, donc seul
    // ce recopiage peut ouvrir la porte — pas celui de `scene()` a la creation.
    // Hutte a (20, 64, 20) : 2 blocs = 2^2 = 4 <= 16 (arrive, `BUILDING_REACH_DIST`
    // = 4), 8 blocs = 64 > 16 (encore en marche).
    for (worker_x, arrived, refusal) in [
        (22, true, ServiceRefusal::NoPatient),
        (28, false, ServiceRefusal::NotAtHospital),
    ] {
        let mut world = WorldFacts::new();
        world.building.exists = true;
        world.building.position = Pos::new(20, 64, 20);
        world.worker.at = Pos::new(worker_x, 64, 20);
        let mut ai = ServiceAi::new(ServiceTrade::Healer);
        let mut scene = ai.scene_with(world, ServiceJob::Healer(HealerFacts::default()));
        assert!(
            !scene.healer().expect("une scene de guerisseur").at_hospital,
            "avant le tick, aucun fait d'arrivee n'est pose"
        );
        let outcomes = walk(&mut ai, &mut scene, 3);
        // La troisieme passe est celle de `DECIDE` : a 2 blocs elle ne refuse plus
        // l'arrivee (plus de patient, `:233`) ; a 8 blocs elle refuse toujours.
        assert_eq!(outcomes[2].why_not(), Some(refusal), "citoyen en x={worker_x}");
        assert_eq!(
            scene.healer().expect("une scene de guerisseur").at_hospital,
            arrived,
            "le tick a recopie l'arrivee dans les faits du metier"
        );
    }
}

#[test]
fn tick_recopies_hut_arrival_into_the_enchanter_facts() {
    // `gatherAndDrain()` (`EntityAIWorkEnchanter.java:314-317`) : meme recopiage,
    // lu sur `at_drain_building`. Le `drain_target` est pose dans la memoire avant
    // les ticks, sinon la passe suivante rendrait `NoDrainTarget` (`:308-311`) et
    // le test ne prouverait rien sur la porte d'arrivee.
    for (worker_x, arrived, refusal) in [
        (22, true, ServiceRefusal::NoWorkerToDrain),
        (28, false, ServiceRefusal::NotAtHut),
    ] {
        let target = Pos::new(24, 64, 20);
        let mut world = WorldFacts::new();
        world.building.exists = true;
        world.building.position = Pos::new(20, 64, 20);
        world.worker.at = Pos::new(worker_x, 64, 20);
        let mut ai = ServiceAi::new(ServiceTrade::Enchanter);
        let mut scene = ai.scene_with(
            world,
            ServiceJob::Enchanter(EnchanterFacts {
                past_six_thousand: true,
                primary_skill: 0,
                building_level: 1,
                drain_stations: vec![target],
                drainable: vec![target],
                books_in_inventory: 1,
                drain_building_exists: true,
                ..EnchanterFacts::default()
            }),
        );
        scene.memory.enchanter.drain_target = Some(target);
        assert!(
            !scene
                .enchanter()
                .expect("une scene d'enchanteur")
                .at_drain_building,
            "avant le tick, aucun fait d'arrivee n'est pose"
        );
        let outcomes = walk(&mut ai, &mut scene, 3);
        // A 2 blocs, `decide` (`:173`) envoie en `ENCHANTER_DRAIN` et la troisieme
        // passe depasse la porte d'arrivee : plus de citoyen a drainer (`:341-345`).
        // A 8 blocs, `decide` refuse toujours `NotAtHut` (`:124-127`).
        assert_eq!(outcomes[2].why_not(), Some(refusal), "citoyen en x={worker_x}");
        assert_eq!(
            scene
                .enchanter()
                .expect("une scene d'enchanteur")
                .at_drain_building,
            arrived,
            "le tick a recopie l'arrivee dans les faits du metier"
        );
    }
}

#[test]
fn the_healer_walks_idle_start_working_decide_request_cure_and_back() {
    // `EntityAIWorkHealer.java:86-88` puis `:129-133` (`currentPatient = patient;
    // return REQUEST_CURE;`), puis `:301-303` (`return DECIDE`).
    let mut ai = ServiceAi::new(ServiceTrade::Healer);
    let mut scene = ai.scene(WorldFacts::new());
    scene.job = ServiceJob::Healer(HealerFacts {
        at_hospital: true,
        // `walkToSafePos(...)` a rendu vrai (`:256`) : le guérisseur est au chevet.
        at_target: true,
        patients: vec![Patient::sick_of(11, PatientState::New, Disease::INFLUENZA)],
        ..HealerFacts::default()
    });
    let start = ai.state();
    let outcomes = walk(&mut ai, &mut scene, 4);
    assert_eq!(
        states(start, &outcomes),
        vec![
            ServiceState::Base(WorkerState::Idle),
            ServiceState::Base(WorkerState::StartWorking),
            ServiceState::Base(WorkerState::Decide),
            ServiceState::RequestCure,
            ServiceState::Base(WorkerState::Decide),
        ],
        "IDLE → START_WORKING → DECIDE → REQUEST_CURE → DECIDE"
    );
    // La troisième issue est la passe de `DECIDE` : elle choisit le patient et rend
    // `REQUEST_CURE` sans rien demander encore (`:129-133`).
    let deciding = &outcomes[2];
    assert_eq!(deciding.goal(), ServiceState::RequestCure);
    assert!(deciding.effects.is_empty());
    // La quatrième est `requestCure` : seize de chaque remède, puis le dossier passe à
    // `REQUESTED` (`:296`, `:301`).
    let asked = &outcomes[3];
    assert_eq!(
        asked.effects,
        vec![
            Effect::RequestCure {
                item: "minecraft:carrot",
                count: 16
            },
            Effect::RequestCure {
                item: "minecraft:potato",
                count: 16
            },
            Effect::SetPatientState {
                patient: 11,
                state: PatientState::Requested
            },
        ]
    );
    assert_eq!(asked.goal(), ServiceState::Base(WorkerState::Decide));
    assert_eq!(asked.why(), Some("EntityAIWorkHealer.java:92"));
}

#[test]
fn the_undertaker_walks_idle_start_working_wander_and_back() {
    // `EntityAIWorkUndertaker.java:90-92` : la cadence de `IDLE` est `REQUEST_DELAY` =
    // 60, celle des états de travail 5, et `startWorking` sans tombe rend `WANDER`
    // (`:143-144`) ; `wander` rend `IDLE` (`:167`).
    let mut ai = ServiceAi::new(ServiceTrade::Undertaker);
    let mut scene = ai.scene(WorldFacts::new());
    scene.job = ServiceJob::Undertaker(UndertakerFacts::default());
    let start = ai.state();
    let outcomes = walk(&mut ai, &mut scene, 3);
    assert_eq!(
        states(start, &outcomes),
        vec![
            ServiceState::Base(WorkerState::Idle),
            ServiceState::Base(WorkerState::StartWorking),
            ServiceState::Wander,
            ServiceState::Base(WorkerState::Idle),
        ],
        "IDLE → START_WORKING → WANDER → IDLE"
    );
    // La marche demandée par la dernière passe est celle de `:163` : rentrer au
    // cimetière.
    assert_eq!(outcomes[2].effects, vec![Effect::WalkToHut]);
}

#[test]
fn the_enchanter_without_a_tome_asks_for_one_and_goes_back_to_idle() {
    // `EntityAIWorkEnchanter.java:190-200` : la branche du tome, puis `return IDLE`. Le
    // seuil de vidage est d'une action (`:214-218`) et rien n'a été fait, donc la passe
    // ne s'arrête pas avant.
    let mut ai = ServiceAi::new(ServiceTrade::Enchanter);
    let mut scene = ai.scene(WorldFacts::new());
    scene.job = ServiceJob::Enchanter(EnchanterFacts {
        // `:130` : `isPastTime(world, 6000)` vrai, donc la branche d'atelier est sautée et
        // la boucle `:141-204` s'applique. C'est l'heure où Java draine et enchante ; plus
        // tard dans la journée, l'atelier a la main (`the_enchanter_spends_the_afternoon_…`).
        past_six_thousand: true,
        ..EnchanterFacts::default()
    });
    let start = ai.state();
    let outcomes = walk(&mut ai, &mut scene, 2);
    assert_eq!(
        states(start, &outcomes),
        vec![
            ServiceState::Base(WorkerState::Idle),
            ServiceState::Base(WorkerState::StartWorking),
            ServiceState::Base(WorkerState::Idle),
        ],
        "IDLE → START_WORKING → IDLE"
    );
    let asked = &outcomes[1];
    assert_eq!(asked.why_not(), Some(ServiceRefusal::NoAncientTome));
    assert_eq!(
        asked.effects,
        vec![
            Effect::EmptyMainHand,
            Effect::RequestItem {
                item: crate::ai_work_12::enchanter::ANCIENT_TOME,
                count: 1
            },
        ],
        "`:123` puis `:199`"
    );
}

#[test]
fn the_enchanter_spends_the_afternoon_in_the_workshop() {
    // `EntityAIWorkEnchanter.java:129-133` : `getNextCraftingState()` ne rend jamais
    // `START_WORKING`, donc dès que la journée n'est pas « passée », l'atelier a la main.
    let mut ai = ServiceAi::new(ServiceTrade::Enchanter);
    let mut scene = ai.scene(WorldFacts::new());
    scene.job = ServiceJob::Enchanter(EnchanterFacts {
        craft: crate::ai_build::crafter::CraftFacts {
            current_task: true,
            ..Default::default()
        },
        past_six_thousand: false,
        ..EnchanterFacts::default()
    });
    ai.tick(&mut scene); // IDLE → START_WORKING
    let workshop = ai.tick(&mut scene); // START_WORKING → decide
    assert_eq!(workshop.goal(), ServiceState::Base(WorkerState::StartWorking));
    assert_eq!(workshop.why_not(), Some(ServiceRefusal::CraftingDue));
    assert!(workshop.effects.iter().any(|effect| matches!(
        effect,
        Effect::Crafted {
            state: crate::ai_build::crafter::CraftState::GetRecipe
        }
    )));
}

#[test]
fn a_foreign_trade_state_has_no_exit_in_another_table() {
    // La table du guérisseur ne nomme pas `ENCHANT` : un état de l'enchanteur n'a aucune
    // transition chez elle, ce qu'un appelant doit savoir avant de mélanger les tables.
    let healer = ServiceAi::new(ServiceTrade::Healer);
    assert!(!healer.machine().can_leave(ServiceState::Enchant));
    assert!(!healer.machine().can_leave(ServiceState::BuryCitizen));
    let enchanter = ServiceAi::new(ServiceTrade::Enchanter);
    assert!(!enchanter.machine().can_leave(ServiceState::Cure));
    // Et chacun peut sortir de ses propres états.
    assert!(enchanter.machine().can_leave(ServiceState::Enchant));
    assert!(healer.machine().can_leave(ServiceState::Cure));
}

#[test]
fn every_state_of_a_table_has_a_way_out_and_no_tick_traps() {
    // `BasicStateMachine.java:220-228` : un état qu'aucune transition ne nomme est un
    // piège, et la machine revient à son état initial en le signalant.
    for trade in ServiceTrade::ALL {
        let mut machine: Machine<ServiceState, ServiceScene> =
            Machine::new(ServiceState::Base(WorkerState::Idle), ENTITY_AI_TICKRATE);
        trade.register(&mut machine);
        let mut scene = ServiceScene::new(WorldFacts::new(), trade.job_facts());
        // Trente ticks : largement de quoi traverser une fois chaque état de repos.
        for _ in 0..30 {
            let _ = machine.tick(&mut scene);
            assert_eq!(machine.missing(), None, "{trade} est tombé dans un piège");
        }
        for state in crate::ai_work_12::states_of(trade) {
            assert!(machine.can_leave(state), "{trade} : {state} n'a pas de sortie");
        }
    }
}

#[test]
fn the_outcome_carries_the_rule_and_the_java_line_of_the_transition() {
    // Un `Fired` dit quelle règle a tourné et d'où elle vient : c'est ce qu'un panneau
    // « pourquoi mon citoyen fait ça » affiche.
    let mut ai = ServiceAi::new(ServiceTrade::Undertaker);
    let mut scene = ai.scene(WorldFacts::new());
    scene.job = ServiceJob::Undertaker(UndertakerFacts::default());
    let first = ai.tick(&mut scene);
    assert_eq!(first.why(), Some("EntityAIWorkUndertaker.java:90"));
    assert!(first.moved());
    let second = ai.tick(&mut scene);
    assert_eq!(second.why(), Some("EntityAIWorkUndertaker.java:91"));
    assert_eq!(second.goal(), ServiceState::Wander);
    // Un citoyen à vingt blocs de sa hutte n'y est pas : `at_hut` mesure comme
    // `walkToBuilding` (`AbstractEntityAIBasic.java:757-766`).
    let mut far = WorldFacts::new();
    far.worker.at = Pos::new(20, 64, 0);
    let mut ai = ServiceAi::new(ServiceTrade::Undertaker);
    let mut scene = ai.scene(far);
    scene.job = ServiceJob::Undertaker(UndertakerFacts {
        grave_to_work_on: Some(Pos::new(3, 64, 3)),
        ..UndertakerFacts::default()
    });
    ai.tick(&mut scene);
    let blocked = ai.tick(&mut scene);
    assert_eq!(blocked.why_not(), Some(ServiceRefusal::NotAtHut));
    assert_eq!(blocked.goal(), ServiceState::Base(WorkerState::StartWorking));
}

#[test]
fn the_three_base_handovers_tick_at_the_rate_of_the_target_that_calls_them() {
    // Les trois retours vers `IDLE` ne tiennent pas leur cadence de `afterDump()` ni de
    // `afterRequestPickUp()` — ces méthodes n'en portent aucune — mais de la **cible**
    // qui les exécute :
    //   - `new AITarget(INVENTORY_FULL, this::dumpInventory, 20)` (`:226`) ;
    //   - `new AITarget(NEEDS_ITEM, this::waitForRequests, 40)` (`:238`) ;
    //   - `new AITarget(GATHERING_REQUIRED_MATERIALS, this::getNeededItem, TICKS_SECOND)`
    //     (`:242`), dont `getStateAfterPickUp()` (`AIC:436-439`) est la valeur de retour.
    // Le port lisait `STANDARD_DELAY` (5) aux trois.
    for trade in ServiceTrade::ALL {
        let ai = ServiceAi::new(trade);
        let rates: Vec<(&str, u32)> = ai
            .machine()
            .transitions()
            .iter()
            .filter(|transition| {
                matches!(
                    transition.rule,
                    "afterDump" | "afterRequestPickUp" | "getStateAfterPickUp"
                )
            })
            .map(|transition| (transition.rule, transition.tick_rate))
            .collect();
        assert_eq!(
            rates,
            vec![
                ("afterDump", 20),
                ("afterRequestPickUp", 40),
                ("getStateAfterPickUp", 20),
            ],
            "{}",
            trade
        );
    }
}

#[test]
fn an_undertaker_scene_carries_the_citizens_strength_and_mana() {
    // `getPrimarySkillLevel()` (`EntityAIWorkUndertaker.java:213`, `:479`) et
    // `getSecondarySkillLevel()` (`:343`) : la paire (Strength, Mana) du module
    // cimetière (`BuildingModules.java:618`).
    let mut world = WorldFacts::new();
    world.worker.skill_levels[Skills::index(Skill::Strength)] = 25;
    world.worker.skill_levels[Skills::index(Skill::Mana)] = 8;
    let ai = ServiceAi::new(ServiceTrade::Undertaker);
    let scene = ai.scene(world);
    let facts = scene.undertaker().expect("une scène de croque-mort");
    assert_eq!(facts.primary_skill, 25);
    assert_eq!(facts.mana_level, 8);

    // Le même colon sans feuille, et un niveau négatif borné à zéro : l'effort
    // (`+= primary_skill`, `+= mana_level`) ne monte jamais.
    let ai = ServiceAi::new(ServiceTrade::Undertaker);
    let scene = ai.scene(WorldFacts::new());
    let facts = scene.undertaker().expect("une scène de croque-mort");
    assert_eq!(facts.primary_skill, 0);
    assert_eq!(facts.mana_level, 0);
    let mut world = WorldFacts::new();
    world.worker.skill_levels[Skills::index(Skill::Strength)] = -3;
    let scene = ai.scene(world);
    assert_eq!(
        scene
            .undertaker()
            .expect("une scène de croque-mort")
            .primary_skill,
        0
    );

    // `scene_with` garde les faits qu'on lui passe (`ServiceScene::new` inchangé).
    let mut world = WorldFacts::new();
    world.worker.skill_levels[Skills::index(Skill::Strength)] = 25;
    let scene = ai.scene_with(
        world,
        ServiceJob::Undertaker(UndertakerFacts {
            primary_skill: 7,
            ..UndertakerFacts::default()
        }),
    );
    assert_eq!(
        scene
            .undertaker()
            .expect("une scène de croque-mort")
            .primary_skill,
        7
    );
}

#[test]
fn a_healer_scene_carries_the_citizens_knowledge_for_the_free_cure() {
    // `nextInt(60 * 60) <= max(1, getSecondarySkillLevel() / 20)`
    // (`EntityAIWorkHealer.java:515`) ; pour le guérisseur la secondaire est
    // Knowledge (`BuildingModules.java:483`).
    let mut world = WorldFacts::new();
    world.worker.skill_levels[Skills::index(Skill::Knowledge)] = 100;
    let ai = ServiceAi::new(ServiceTrade::Healer);
    let scene = ai.scene(world);
    assert_eq!(
        scene
            .healer()
            .expect("une scène de guérisseur")
            .secondary_skill,
        100
    );
    assert!(crate::ai_work_12::healer::free_cure_roll(100, 1));
    // Plancher de Java `Math.max(1, secondaire / 20)` (`EntityAIWorkHealer.java:515`) : un
    // tirage de 1 passe meme a Knowledge 0. Arbitrage du 12/12/2026, clause du ticket fausse.
    assert!(crate::ai_work_12::healer::free_cure_roll(0, 1));
    assert!(!crate::ai_work_12::healer::free_cure_roll(0, 2));

    let ai = ServiceAi::new(ServiceTrade::Healer);
    let scene = ai.scene(WorldFacts::new());
    assert_eq!(
        scene
            .healer()
            .expect("une scène de guérisseur")
            .secondary_skill,
        0
    );
}

#[test]
fn an_enchanter_scene_carries_his_hut_level_and_mana_for_the_drain_gate() {
    // `getPrimarySkillLevel() < building.getBuildingLevel() * MANA_REQ_PER_LEVEL`
    // (`EntityAIWorkEnchanter.java:141`, `MANA_REQ_PER_LEVEL = 10` `:83`) :
    // niveau 3 et Mana 29, donc 29 < 30.
    let mut world = WorldFacts::new();
    world.building.level = 3;
    world.worker.skill_levels[Skills::index(Skill::Mana)] = 29;
    let ai = ServiceAi::new(ServiceTrade::Enchanter);
    let scene = ai.scene(world);
    let facts = scene.enchanter().expect("une scène d'enchanteur");
    assert_eq!(facts.building_level, 3);
    assert_eq!(facts.primary_skill, 29);
    assert!(facts.needs_drain(), "29 < 3 * 10");
}

#[test]
fn a_healer_scene_carries_his_hut_level_for_the_remote_range() {
    // `BlockPosUtil.getDistance2D(..., building.getPosition()) < niveau * 40`
    // (`EntityAIWorkHealer.java:228`, `REMOTE_RANGE_PER_LEVEL = 40`) :
    // niveau 5, rayon 200 — un critique a 150 blocs est atteignable, et un
    // niveau 0 le refuse.
    let hut = Pos::new(0, 64, 0);
    let remote = RemotePatient {
        id: 7,
        at: Pos::new(150, 64, 0),
        health: 5.0,
        max_health: 20.0,
    };
    let mut world = WorldFacts::new();
    world.building.level = 5;
    let ai = ServiceAi::new(ServiceTrade::Healer);
    let mut scene = ai.scene(world);
    if let ServiceJob::Healer(facts) = &mut scene.job {
        facts.remote = Some(remote);
    }
    let facts = scene.healer().expect("une scène de guérisseur");
    assert_eq!(facts.building_level, 5);
    assert!(facts.remote_in_reach(hut).is_some(), "150 < 5 * 40");

    let ai = ServiceAi::new(ServiceTrade::Healer);
    let mut scene = ai.scene(WorldFacts::default());
    if let ServiceJob::Healer(facts) = &mut scene.job {
        facts.remote = Some(remote);
    }
    let facts = scene.healer().expect("une scène de guérisseur");
    assert_eq!(facts.building_level, 0);
    assert!(
        facts.remote_in_reach(hut).is_none(),
        "150 n'est pas < 0 * 40"
    );
}

#[test]
fn an_undertaker_scene_carries_his_hut_level_for_the_resurrection_chance() {
    // `getResurrectChance` (`EntityAIWorkUndertaker.java:390-393`) :
    // `chance = buildingLevel * RESURRECT_BUILDING_LVL_WEIGHT + ...` — a 0,
    // aucune chance ; la scene reporte le niveau de la hutte du monde.
    let mut world = WorldFacts::new();
    world.building.level = 5;
    let ai = ServiceAi::new(ServiceTrade::Undertaker);
    let scene = ai.scene(world);
    assert_eq!(
        scene
            .undertaker()
            .expect("une scène de croque-mort")
            .building_level,
        5
    );
}

#[test]
fn scenes_without_a_reported_hut_keep_a_zero_building_level() {
    // `WorldFacts::default()` : `building.level == 0`, « aucune hutte
    // rapportee » — les trois metiers restent a zero.
    let enchanter = ServiceAi::new(ServiceTrade::Enchanter).scene(WorldFacts::default());
    assert_eq!(
        enchanter
            .enchanter()
            .expect("scene enchanteur")
            .building_level,
        0
    );
    let healer = ServiceAi::new(ServiceTrade::Healer).scene(WorldFacts::default());
    assert_eq!(healer.healer().expect("scene guerisseur").building_level, 0);
    let undertaker = ServiceAi::new(ServiceTrade::Undertaker).scene(WorldFacts::default());
    assert_eq!(
        undertaker
            .undertaker()
            .expect("scene croque-mort")
            .building_level,
        0
    );
}

/// Pose les effets d'une décision sur une scène, comme le fait
/// `service_action` pendant le tick de la machine (`mod.rs`) : c'est à cet
/// instant — avant que `ServiceAi::tick` ne les prenne dans
/// `ServiceOutcome` — que `awarded()` se lit.
fn published(effects: Vec<Effect>) -> ServiceScene {
    let mut scene = ServiceScene::default();
    scene.effects = effects;
    scene
}

#[test]
fn the_healer_publishes_add_experience_after_curing_a_patient() {
    // `cure()` (`EntityAIWorkHealer.java:340-382`) : les remèdes sont en poche,
    // le patient en a besoin — `recordTreatmentStats` puis
    // `addExperience(BASE_XP_GAIN)` (`:378-379`, constante `:43` = 2).
    let facts = WorldFacts::new();
    let trade = HealerFacts {
        at_hospital: true,
        at_target: true,
        patients: vec![Patient::sick_of(
            11,
            PatientState::Requested,
            Disease::INFLUENZA,
        )],
        worker_cures: vec![
            CureStock::new("minecraft:carrot", 1),
            CureStock::new("minecraft:potato", 1),
        ],
        ..HealerFacts::default()
    };
    let mut memory = ServiceMemory::default();
    memory.healer.current_patient = Some(11);
    let decision = cure(&facts, &trade, &mut memory);
    assert!(decision.effects.contains(&Effect::Treated {
        patient: 11,
        xp: BASE_XP_GAIN
    }));
    assert_eq!(BASE_XP_GAIN, 2.0, "EntityAIWorkHealer.java:43");
    assert_eq!(published(decision.effects).awarded(), BASE_XP_GAIN);

    // Le soin d'un joueur de passage paie le `addExperience(1)` de `:464`,
    // distinct des deux points de `BASE_XP_GAIN`.
    let player_trade = HealerFacts {
        players: vec![InjuredPlayer {
            id: 5,
            at: Pos::new(1, 64, 1),
            health: 4.0,
            max_health: 20.0,
        }],
        at_target: true,
        at_hospital: true,
        building_level: 2,
        ..HealerFacts::default()
    };
    let mut memory = ServiceMemory::default();
    memory.healer.player_to_heal = Some(5);
    let decision = cure_player(&facts, &player_trade, &mut memory);
    assert_eq!(XP_PER_PLAYER_HEAL, 1.0, "EntityAIWorkHealer.java:464");
    assert_eq!(published(decision.effects).awarded(), XP_PER_PLAYER_HEAL);
}

#[test]
fn the_enchanter_publishes_the_drain_xp_after_sixty_ticks_with_a_book() {
    // `gatherAndDrain` (`EntityAIWorkEnchanter.java:374-430`) : soixante ticks
    // de drain, un livre en main, puis `addExperience(XP_PER_DRAIN)` (`:427`,
    // constante `:88` = 10).
    let facts = WorldFacts::new();
    let trade = EnchanterFacts {
        at_drain_building: true,
        drain_building_exists: true,
        workers: vec![DrainWorker::present(3, Pos::new(1, 64, 1))],
        book_in_hand: true,
        ..EnchanterFacts::default()
    };
    let mut memory = ServiceMemory::default();
    memory.enchanter.drain_target = Some(Pos::new(4, 64, 4));
    memory.enchanter.drain_citizen = Some(3);
    memory.enchanter.progress_ticks = MAX_PROGRESS_TICKS - 1;
    let decision = gather_and_drain(&facts, &trade, &mut memory);
    assert!(decision.effects.contains(&Effect::Drained {
        xp: XP_PER_DRAIN,
        mana_gain: 1,
        book_spent: true
    }));
    assert_eq!(XP_PER_DRAIN, 10.0, "EntityAIWorkEnchanter.java:88");
    assert_eq!(published(decision.effects).awarded(), XP_PER_DRAIN);
}

#[test]
fn the_undertaker_publishes_the_dig_xp_once_the_grave_is_dug() {
    // `digGrave` (`EntityAIWorkUndertaker.java:269-273`) :
    // `addXpToSkill(getPrimarySkill(), XP_PER_DIG, …)` (`:270`) —
    // `UndertakerConstants.java:16` = 7,5. En Java c'est un gain de Force,
    // pas d'expérience de métier ; `awarded()` somme les `xp` des effets
    // sans distinguer (voir son commentaire dans `facts.rs`).
    let facts = WorldFacts::new();
    let trade = UndertakerFacts {
        at_grave: true,
        at_burial: true,
        grave_is_grave: true,
        grave_to_work_on: Some(Pos::new(3, 64, 3)),
        dig_done: true,
        primary_skill: 25,
        mana_level: 20,
        building_level: 1,
        ..UndertakerFacts::default()
    };
    let mut memory = ServiceMemory::default();
    let decision = dig_grave(&facts, &trade, &mut memory);
    assert!(decision.effects.contains(&Effect::Dug {
        at: Pos::new(3, 64, 3),
        xp: XP_PER_DIG
    }));
    assert_eq!(XP_PER_DIG, 7.5, "UndertakerConstants.java:16");
    assert_eq!(published(decision.effects).awarded(), XP_PER_DIG);
}
