//! Les tests du module : un scénario de faits, la suite d'états que Java en tire.
//!
//! **Ce que ces tests mesurent.** Pas « le code compile » mais « la décision suit
//! `EntityAIWorkFlorist.java` » : chaque assertion nomme la ligne qu'elle vérifie, et les
//! scénarios de machine comparent une **suite** d'états, pas un tick isolé — c'est la
//! seule façon de voir qu'un `return getState()` a bien retenu le citoyen au lieu de le
//! renvoyer chercher (`EntityAIWorkFarmer.java:529-533`).
//!
//! Le fermier et le pêcheur n'ont pas de test de décision ici : leur table est dans
//! `crate::ai_gather` (`farmer::tests`, `fisherman::tests`) et ce module ne fait que la
//! tiquer. Ce qui est testé pour eux, c'est la **composition** — que [`AgriAi::new`]
//! construise la bonne machine, et que [`phase_of`] lise ses états.

use super::facts::{measured_answers, walk_target};
use super::*;
use crate::ai::facts::{Pos, WorldFacts};
use crate::ai::state::WorkerState;
use crate::ai_gather::{
    FieldFacts, FieldStage, GatherJob, GatherMemory, GatherRefusal, GatherState,
};
use crate::entity::data::Skills;
use crate::jobs::Skill;

// ---------------------------------------------------------------- outils de scénario

/// Le monde nu, avec une hutte et un citoyen à l'origine.
fn bare_world() -> WorldFacts {
    WorldFacts::new()
}

/// Le monde nu, avec un niveau de compétence du citoyen (`worker.skill_levels`).
fn world_with_skill(skill: Skill, level: i32) -> WorldFacts {
    let mut world = WorldFacts::new();
    world.worker.skill_levels[Skills::index(skill)] = level;
    world
}

/// Le monde nu, avec une hutte construite au niveau `level` (0 : aucune hutte
/// rapportée, `building.level` seul fait foi).
fn world_with_hut_level(level: u8) -> WorldFacts {
    let mut world = WorldFacts::new();
    world.building.level = level;
    world.building.exists = level > 0;
    world
}

/// Une scène de fleuriste sur le monde nu.
fn florist(facts: FloristFacts) -> AgriScene {
    AgriScene::florist_with(bare_world(), facts)
}

/// La scène du fleuriste, en écriture. Panique avec un message clair si la scène n'est
/// pas celle du fleuriste — c'est une erreur de test, pas une donnée de fichier.
fn florist_scene(scene: &mut AgriScene) -> &mut FloristScene {
    scene
        .florist_scene_mut()
        .expect("the scenario must hand a florist scene to the florist")
}

/// Un état de base, pour les assertions.
fn base(state: WorkerState) -> AgriState {
    AgriState::Gather(GatherState::Base(state))
}

/// L'état du fermier `state`, pour les assertions.
fn farmer_state(state: GatherState) -> AgriState {
    AgriState::Gather(state)
}

// ------------------------------------------------------------------------ les phases

#[test]
fn a_walking_citizen_is_travelling_and_a_standing_one_is_acting() {
    // `EntityAIWorkFarmer.java:529-533` : Java ne change pas d'état pour marcher, il
    // reste dans `FARMER_HOE`. La phase, elle, change.
    let hoe = farmer_state(GatherState::FarmerHoe);
    assert_eq!(phase_of(hoe, GoalAnswers::walking()), Phase::Travel);
    assert_eq!(phase_of(hoe, GoalAnswers::arrived()), Phase::Act);
    // Et la même lecture vaut pour le fleuriste (`:223`, `:265`).
    assert_eq!(phase_of(AgriState::FloristCompost, GoalAnswers::default()), Phase::Travel);
    assert_eq!(phase_of(AgriState::FloristHarvest, GoalAnswers::arrived()), Phase::Act);
}

#[test]
fn the_fisherman_walks_in_a_state_of_its_own() {
    // `EntityAIWorkFisherman.java:174` : `FISHERMAN_WALKING_TO_WATER` est un état, et
    // `walkToWater` (`:312-317`) ne fait que le retenir — la phase est donc `Travel`
    // quelle que soit la réponse du tick.
    let walking = farmer_state(GatherState::FishermanWalkingToWater);
    assert_eq!(phase_of(walking, GoalAnswers::default()), Phase::Travel);
    assert_eq!(phase_of(walking, GoalAnswers::arrived()), Phase::Travel);
    // `FISHERMAN_SEARCHING_WATER` (`:173`) cherche un point d'eau : Search.
    assert_eq!(
        phase_of(
            farmer_state(GatherState::FishermanSearchingWater),
            GoalAnswers::default()
        ),
        Phase::Search
    );
}

#[test]
fn the_two_chest_transfers_are_the_deliver_phase() {
    // `AbstractEntityAIBasic.java:225` (vider) et `:242` (prendre la pile demandée) : deux
    // sens du même transfert avec les coffres de la hutte.
    assert_eq!(
        phase_of(base(WorkerState::InventoryFull), GoalAnswers::default()),
        Phase::Deliver
    );
    assert_eq!(
        phase_of(
            base(WorkerState::GatheringRequiredMaterials),
            GoalAnswers::default()
        ),
        Phase::Deliver
    );
}

#[test]
fn pause_and_a_pending_request_are_the_fifth_phase() {
    // Ni chercher, ni aller, ni agir, ni rendre : `PAUSED` (`AbstractEntityAIBasic.java:251`)
    // et `NEEDS_ITEM` (`:238`) sont un citoyen qui attend. Le brief en nomme quatre, Java
    // en a cinq.
    assert_eq!(phase_of(base(WorkerState::Paused), GoalAnswers::default()), Phase::Wait);
    assert_eq!(
        phase_of(base(WorkerState::NeedsItem), GoalAnswers::default()),
        Phase::Wait
    );
    assert_eq!(Phase::ALL.len(), 5);
}

#[test]
fn every_state_of_the_three_trades_has_a_phase_and_no_state_is_left_to_guess() {
    // Trente et un états, dont douze appartenant à deux métiers que ce module ne porte
    // pas : `phase_of` répond pour eux aussi (voir sa note), et aucune réponse n'est un
    // `unreachable!`.
    for state in AgriState::ALL {
        let phase = phase_of(state, GoalAnswers::arrived());
        assert!(Phase::ALL.contains(&phase), "{state} fell through to {phase}");
    }
    // Les quatre phases sont atteignables par les trois métiers de ce module.
    let reached: Vec<Phase> = [
        base(WorkerState::StartWorking),
        farmer_state(GatherState::FarmerHoe),
        base(WorkerState::InventoryFull),
        base(WorkerState::Paused),
    ]
    .iter()
    .map(|state| phase_of(*state, GoalAnswers::default()))
    .collect();
    assert_eq!(
        reached,
        vec![Phase::Search, Phase::Travel, Phase::Deliver, Phase::Wait]
    );
}

// --------------------------------------------------------------- les terres du fleuriste

#[test]
fn a_flower_above_a_ground_is_found_at_the_grounds_own_height_plus_one() {
    // `EntityAIWorkFlorist.java:352-355` — Java rend `pos.above()`, pas `pos`.
    let facts = FloristFacts::ready(1)
        .with_ground(PlantGround::growing(Pos::new(3, 64, 3)))
        .with_ground(PlantGround::with_flower(Pos::new(9, 70, 9)));
    assert_eq!(florist::flowers_to_gather(&facts), Some(Pos::new(9, 71, 9)));
}

#[test]
fn a_ground_that_is_not_a_composted_dirt_leaves_the_hut_list() {
    // `EntityAIWorkFlorist.java:379-382` : `building.removePlantableGround(pos)`.
    let facts = FloristFacts::ready(1).with_ground(PlantGround::bare(Pos::new(1, 64, 1)));
    let scan = florist::first_not_composted_land(&facts);
    assert_eq!(scan.position, None);
    assert_eq!(scan.removed, vec![Pos::new(1, 64, 1)]);
}

#[test]
fn an_unloaded_ground_is_skipped_without_being_removed() {
    // `EntityAIWorkFlorist.java:369` : `if (WorldUtil.isEntityBlockLoaded(world, pos))`
    // avant tout le reste — une terre dans un chunk déchargé n'est ni lue ni retirée.
    let facts = FloristFacts::ready(1)
        .with_ground(PlantGround::unloaded(Pos::new(1, 64, 1)))
        .with_ground(PlantGround::composted_dirt(Pos::new(2, 64, 2)));
    let scan = florist::first_not_composted_land(&facts);
    assert_eq!(scan.position, Some(Pos::new(2, 64, 2)));
    assert!(scan.removed.is_empty());
}

#[test]
fn the_scan_removes_what_it_passed_before_it_returned() {
    // `WorkerUtil.java:326` puis `:321` : le parcours retire en chemin, et le retrait
    // s'arrête à la terre qui répond à la question.
    let facts = FloristFacts::ready(1)
        .with_ground(PlantGround::bare(Pos::new(1, 64, 1)))
        .with_ground(PlantGround::growing(Pos::new(2, 64, 2)))
        .with_ground(PlantGround::bare(Pos::new(3, 64, 3)));
    let scan = florist::composted_land(&facts);
    assert_eq!(scan.position, Some(Pos::new(2, 64, 2)));
    assert_eq!(scan.removed, vec![Pos::new(1, 64, 1)]);
}

#[test]
fn a_ground_that_already_has_its_compost_is_not_offered_again() {
    // `EntityAIWorkFlorist.java:374` : `if (!isComposted())`, la condition inverse de
    // `WorkerUtil.java:319`.
    let facts = FloristFacts::ready(1)
        .with_ground(PlantGround::growing(Pos::new(1, 64, 1)))
        .with_ground(PlantGround::composted_dirt(Pos::new(2, 64, 2)));
    assert_eq!(
        florist::first_not_composted_land(&facts).position,
        Some(Pos::new(2, 64, 2))
    );
    assert_eq!(florist::composted_land(&facts).position, Some(Pos::new(1, 64, 1)));
}

// ------------------------------------------------------------ les seuils et les durées

#[test]
fn the_florist_threshold_grows_with_the_hut_level() {
    // `EntityAIWorkFlorist.java:326` — `HARVEST_ACTIONS_TO_DUMP * getBuildingLevel()`.
    assert_eq!(florist::actions_until_dumping(0), 0);
    assert_eq!(florist::actions_until_dumping(1), 10);
    assert_eq!(florist::actions_until_dumping(5), 50);
    assert_eq!(AgriTrade::Florist.threshold().actions(5), 50);
    assert_eq!(
        AgriTrade::Florist.threshold().java(),
        "EntityAIWorkFlorist.java:324-327"
    );
}

#[test]
fn the_farmer_and_fisherman_thresholds_are_the_ones_ai_gather_already_has() {
    // Les nombres vivent dans `crate::ai_gather` ; ce module les cite, il ne les réécrit
    // pas. `EntityAIWorkFarmer.java:198-201`, `EntityAIWorkFisherman.java:225-229`.
    assert_eq!(
        AgriTrade::Farmer.threshold().actions(1),
        crate::ai_gather::farmer::MAX_BLOCKS_MINED
    );
    assert_eq!(
        AgriTrade::Fisherman.threshold().actions(1),
        crate::ai_gather::fisherman::MAX_FISHES_IN_INV
    );
    // Le seuil du fermier ne dépend pas du niveau, celui du fleuriste si.
    assert_eq!(AgriTrade::Farmer.threshold().actions(5), 64);
    assert_ne!(AgriTrade::Florist.threshold().actions(5), 10);
}

#[test]
fn the_florist_table_is_five_targets_and_the_seven_base_ones_it_crosses() {
    // `EntityAIWorkFlorist.java:129-133` plus les sept cibles de la classe de base que ce
    // métier franchit : `AbstractEntityAIBasic.java:225` (domper), `:226` (vider),
    // `:232` (requête en attente), `:238` (l'attendre), `:242` (prendre la pile),
    // `:251` et `:255` (la pause).
    let durations = AgriTrade::Florist.durations();
    let table: Vec<(&str, &str, u32)> = durations
        .iter()
        .map(|duration| (duration.rule, duration.java, duration.ticks))
        .collect();
    assert_eq!(
        table,
        vec![
            ("idleToStartWorking", "EntityAIWorkFlorist.java:129", 1),
            ("startWorkingToDecide", "EntityAIWorkFlorist.java:130", 20),
            ("decide", "EntityAIWorkFlorist.java:131", 200),
            ("harvest", "EntityAIWorkFlorist.java:132", 20),
            ("compost", "EntityAIWorkFlorist.java:133", 20),
            ("inventoryNeedsDump", "AbstractEntityAIBasic.java:225", 100),
            ("dumpInventory", "AbstractEntityAIBasic.java:226", 20),
            ("checkIfNeedsItem", "AbstractEntityAIBasic.java:232", 20),
            ("waitForRequests", "AbstractEntityAIBasic.java:238", 40),
            ("getNeededItem", "AbstractEntityAIBasic.java:242", 20),
            ("pausedToIdle", "AbstractEntityAIBasic.java:251", 20),
            ("bePaused", "AbstractEntityAIBasic.java:255", 10),
        ]
    );
    // Les deux cibles sans état sont les deux événements globaux.
    let events: Vec<&str> = durations
        .iter()
        .filter(|duration| duration.state.is_none())
        .map(|duration| duration.rule)
        .collect();
    assert_eq!(events, vec!["inventoryNeedsDump", "checkIfNeedsItem"]);
    // `getNeededItem` est la seule des sept cibles de base que Java ne règle pas à dix ou
    // vingt : elle passe `TICKS_SECOND` (`:242`), pas `STANDARD_DELAY` (5, `:100`).
    let needed = durations
        .iter()
        .find(|duration| duration.rule == "getNeededItem")
        .expect("the base table has getNeededItem");
    assert_eq!(needed.ticks, crate::ai_gather::TICKS_SECOND);
    assert_ne!(needed.ticks, crate::ai::worker::STANDARD_DELAY);
}

#[test]
fn the_farmer_and_the_fisherman_also_leave_idle_on_their_own_rate() {
    // Fermier : `AbstractEntityAICrafting.java:164` (`IDLE → START_WORKING`,
    // `TICKS_SECOND`, `hasWorkToDo()` répondant `true`, `EntityAIWorkFarmer.java:191-195`),
    // puis `:166` — `START_WORKING → decide` à `STANDARD_DELAY`, la cible par laquelle il
    // quitte `START_WORKING` depuis que `decide()` est surchargée
    // (`EntityAIWorkFarmer.java:180-189`). Cette seconde ligne manquait à la liste : sa
    // machine la franchit, la liste ne la nommait pas.
    // Pêcheur : `EntityAIWorkFisherman.java:169`, un tick.
    let farmer: Vec<(&str, &str, u32)> = AgriTrade::Farmer
        .durations()
        .iter()
        .map(|duration| (duration.rule, duration.java, duration.ticks))
        .collect();
    assert_eq!(
        farmer,
        vec![
            ("idleToStartWorking", "AbstractEntityAICrafting.java:164", 20),
            ("decide", "AbstractEntityAICrafting.java:166", 5),
            ("prepareForFarming", "EntityAIWorkFarmer.java:137", 20),
            ("workAtField", "EntityAIWorkFarmer.java:138", 5),
            ("workAtField", "EntityAIWorkFarmer.java:139", 5),
            ("workAtField", "EntityAIWorkFarmer.java:140", 5),
        ]
    );
    // `STANDARD_DELAY` est la constante que Java passe à `:166`, pas un nombre recopié.
    assert_eq!(
        farmer[1].2,
        crate::ai::worker::STANDARD_DELAY,
        "the farmer leaves START_WORKING at STANDARD_DELAY (`AbstractEntityAICrafting.java:166`)"
    );
    let fisherman = AgriTrade::Fisherman.durations();
    assert_eq!(fisherman[0].java, "EntityAIWorkFisherman.java:169");
    assert_eq!(fisherman[0].ticks, 1);
    assert_eq!(fisherman.len(), 7);
}

#[test]
fn every_duration_names_its_rule_and_its_java_line() {
    for trade in AgriTrade::ALL {
        let durations = trade.durations();
        assert!(!durations.is_empty(), "{trade} has no target at all");
        for duration in durations {
            assert!(!duration.rule.is_empty());
            assert!(
                duration.java.contains(".java:"),
                "{} cites no line: {}",
                duration.rule,
                duration.java
            );
            assert!(duration.ticks >= 1, "{} has a zero tick rate", duration.rule);
        }
    }
}

#[test]
fn every_florist_target_is_reachable_and_leavable() {
    // Une table dont un état n'a aucune sortie est le piège que `BasicStateMachine`
    // signale (`:220-228`) : le port le teste au lieu de l'espérer.
    let ai = FloristAi::new();
    for state in [
        base(WorkerState::Idle),
        base(WorkerState::StartWorking),
        base(WorkerState::Decide),
        base(WorkerState::InventoryFull),
        base(WorkerState::NeedsItem),
        base(WorkerState::GatheringRequiredMaterials),
        base(WorkerState::Paused),
        AgriState::FloristHarvest,
        AgriState::FloristCompost,
    ] {
        assert!(ai.machine().can_leave(state), "{state} is a trap state");
    }
    // `PREPARING` n'est enregistré nulle part et `decide` ne le rend jamais : le
    // fleuriste n'y entre pas, contrairement au fermier (`EntityAIWorkFarmer.java:184-187`).
    assert!(!ai.machine().can_leave(base(WorkerState::Preparing)));
}

#[test]
fn the_flower_mining_time_truncates_inside_the_multiplication() {
    // `EntityAIWorkFlorist.java:339` — `BASE_BLOCK_MINING_DELAY * (int)(1 + max(0,
    // MAX_BONUS - PER_LEVEL_BONUS * (secondary / 2.0)))`. Agilité zéro : 10 × 6 ;
    // agilité dix : 10 × 5 (5,5 tronqué) ; au plafond : 10 × 1.
    assert_eq!(florist::mining_time(0), 60);
    assert_eq!(florist::mining_time(10), 50);
    assert_eq!(florist::mining_time(20), 50);
    assert_eq!(florist::mining_time(50), 30);
    assert_eq!(florist::mining_time(100), 10);
    assert_eq!(florist::mining_time(400), 10);
}

#[test]
fn the_farmer_reads_his_stamina_from_the_citizen_sheet() {
    // `BuildingModules.java:123` (primaire Stamina) ;
    // `EntityAIWorkFarmer.java:692-693` — `level_delay(40) == 20`, `level_delay(0) == 40`.
    let scene = AgriTrade::Farmer.scene(world_with_skill(Skill::Stamina, 40));
    let GatherJob::Farmer(facts) = &scene.gather().expect("farmer scene").job else {
        panic!("farmer scene must carry farmer facts");
    };
    assert_eq!(facts.primary_skill, 40);
    assert_eq!(
        crate::ai_gather::farmer::level_delay(facts.primary_skill),
        20
    );

    let scene = AgriTrade::Farmer.scene(world_with_skill(Skill::Stamina, 0));
    let GatherJob::Farmer(facts) = &scene.gather().expect("farmer scene").job else {
        panic!("farmer scene must carry farmer facts");
    };
    assert_eq!(facts.primary_skill, 0);
    assert_eq!(
        crate::ai_gather::farmer::level_delay(facts.primary_skill),
        40
    );
}

#[test]
fn the_florist_reads_her_agility_from_the_citizen_sheet() {
    // `BuildingModules.java:147` (Dexterity, Agility) ;
    // `EntityAIWorkFlorist.java:339` lit la secondaire — `mining_time(20) == 50`.
    let mut skilled = world_with_skill(Skill::Agility, 20);
    skilled.worker.skill_levels[Skills::index(Skill::Dexterity)] = 13;
    let scene = AgriTrade::Florist.scene(skilled);
    let facts = &scene.florist_scene().expect("florist scene").facts;
    assert_eq!(facts.primary_skill, 13);
    assert_eq!(facts.secondary_skill, 20);
    assert_eq!(florist::mining_time(facts.secondary_skill), 50);

    let scene = AgriTrade::Florist.scene(world_with_skill(Skill::Agility, 0));
    let facts = &scene.florist_scene().expect("florist scene").facts;
    assert_eq!(facts.secondary_skill, 0);
    assert_eq!(florist::mining_time(facts.secondary_skill), 60);
}

#[test]
fn the_fisherman_reads_his_agility_from_the_citizen_sheet() {
    // `BuildingModules.java:213` (Focus, Agility) ;
    // `EntityAIWorkFisherman.java:592` — `random_chance_bound(20) == 14`, `(0) == 10`.
    let mut skilled = world_with_skill(Skill::Agility, 20);
    skilled.worker.skill_levels[Skills::index(Skill::Focus)] = 11;
    let scene = AgriTrade::Fisherman.scene(skilled);
    let GatherJob::Fisherman(facts) = &scene.gather().expect("fisherman scene").job else {
        panic!("fisherman scene must carry fisherman facts");
    };
    assert_eq!(facts.primary_skill, 11);
    assert_eq!(facts.secondary_skill, 20);
    assert_eq!(
        crate::ai_gather::fisherman::random_chance_bound(facts.secondary_skill),
        14
    );

    let scene = AgriTrade::Fisherman.scene(world_with_skill(Skill::Agility, 0));
    let GatherJob::Fisherman(facts) = &scene.gather().expect("fisherman scene").job else {
        panic!("fisherman scene must carry fisherman facts");
    };
    assert_eq!(facts.secondary_skill, 0);
    assert_eq!(
        crate::ai_gather::fisherman::random_chance_bound(facts.secondary_skill),
        10
    );
}

#[test]
fn the_farmer_scene_carries_the_hut_level_from_the_world() {
    // `building.getBuildingLevel()` (`EntityAIWorkFarmer.java:212`) : la porte de
    // `prepare_for_farming` refuse `NoField` sous le niveau 1 — sans le niveau du
    // monde, le fermier refusait tous ses champs.
    let scene = AgriScene::farmer(world_with_hut_level(5));
    let GatherJob::Farmer(facts) = &scene.gather().expect("farmer scene").job else {
        panic!("farmer scene must carry farmer facts");
    };
    assert_eq!(facts.building_level, 5);
    // Un champ hoé prêt à planter : sans champ, `prepare_field` (`:253`) rendrait
    // aussi `NoField` et masquerait la porte du niveau de hutte.
    let mut ready = facts.clone();
    ready.field = Some(FieldFacts {
        position: Pos::new(0, 65, 0),
        stage: FieldStage::Hoed,
        radius: [3, 3, 3, 3],
        has_seed: true,
        seed_slot: Some(4),
        seed_is_crop: false,
        part_of_field: true,
    });
    ready.has_extensions = true;
    ready.has_hoe = true;
    let decision = crate::ai_gather::farmer::prepare_for_farming(
        scene.world(),
        &ready,
        &mut GatherMemory::default(),
    );
    assert_ne!(decision.refusal, Some(GatherRefusal::NoField));
}

#[test]
fn the_florist_scene_carries_the_hut_level_from_the_world() {
    // `building.getBuildingLevel()` (`EntityAIWorkFlorist.java:236`, `:326`) : le
    // seuil de vidage et la chance de croissance suivent le niveau de la hutte.
    let scene = AgriScene::florist(world_with_hut_level(5));
    let facts = &scene.florist_scene().expect("florist scene").facts;
    assert_eq!(facts.building_level, 5);
    assert_eq!(
        florist::actions_until_dumping(facts.building_level),
        5 * florist::HARVEST_ACTIONS_TO_DUMP
    );
    assert!((florist::growth_chance(facts.building_level) - 0.15).abs() < 1e-12);
}

#[test]
fn a_world_without_a_hut_keeps_the_farmer_refusal_and_the_florist_default() {
    // Aucune hutte rapportée (`building.level == 0`) : le fermier garde son refus
    // de hutte non bâtie (`EntityAIWorkFarmer.java:212-216`), le fleuriste garde
    // le défaut documenté de `FloristFacts` (1, jamais un vidage à chaque tick).
    let scene = AgriScene::farmer(world_with_hut_level(0));
    let gather = scene.gather().expect("farmer scene");
    let GatherJob::Farmer(facts) = &gather.job else {
        panic!("farmer scene must carry farmer facts");
    };
    assert_eq!(facts.building_level, 0);
    let decision = crate::ai_gather::farmer::prepare_for_farming(
        &gather.facts,
        facts,
        &mut GatherMemory::default(),
    );
    assert_eq!(decision.refusal, Some(GatherRefusal::NoField));

    let scene = AgriScene::florist(world_with_hut_level(0));
    let facts = &scene.florist_scene().expect("florist scene").facts;
    assert_eq!(facts.building_level, 1);
    assert_eq!(
        florist::actions_until_dumping(facts.building_level),
        florist::HARVEST_ACTIONS_TO_DUMP
    );
}

#[test]
fn the_growth_chance_loses_one_percent_per_hut_level() {
    // `EntityAIWorkFlorist.java:236` — `PERCENT_CHANGE_FOR_GROWTH - level * 0.01`, sur
    // `PERCENT_CHANGE_FOR_GROWTH` (`:60`).
    assert!((florist::growth_chance(0) - 0.2).abs() < 1e-12);
    assert!((florist::growth_chance(5) - 0.15).abs() < 1e-12);
    assert!((florist::growth_chance(20) - 0.0).abs() < 1e-12);
}

// ------------------------------------------------------------------- les refus de decide

#[test]
fn a_hut_without_plant_ground_sends_the_florist_idle() {
    // `EntityAIWorkFlorist.java:154-158`.
    let mut scene = florist(FloristFacts::ready(1));
    let decision = florist::decide(florist_scene(&mut scene));
    assert_eq!(decision.next, Some(base(WorkerState::Idle)));
    assert_eq!(decision.refusal, Some(AgriRefusal::NoPlantGround));
    assert_eq!(
        AgriRefusal::NoPlantGround.java(),
        "EntityAIWorkFlorist.java:154"
    );
}

#[test]
fn without_shears_the_florist_asks_and_idles() {
    // `EntityAIWorkFlorist.java:160-163` puis `:307-321`.
    let facts = FloristFacts {
        shears_slot: None,
        ..FloristFacts::ready(1)
    }
    .with_ground(PlantGround::growing(Pos::new(1, 64, 1)));
    let mut scene = florist(facts);
    let decision = florist::decide(florist_scene(&mut scene));
    assert_eq!(decision.next, Some(base(WorkerState::Idle)));
    assert_eq!(decision.refusal, Some(AgriRefusal::ShearsMissing));
    // Et une requête déjà partie donne le même refus, sans slot à chercher.
    let facts = FloristFacts {
        tool_requested: true,
        ..FloristFacts::ready(1)
    }
    .with_ground(PlantGround::growing(Pos::new(1, 64, 1)));
    assert_eq!(florist::shears_ready(&facts), Err(AgriRefusal::ShearsMissing));
}

#[test]
fn too_far_from_the_hut_the_florist_walks_back_before_gardening() {
    // `EntityAIWorkFlorist.java:166-170` — `distance > MAX_DISTANCE && !walkToBuilding()`.
    let mut world = bare_world();
    world.worker.at = Pos::new(80, 64, 0);
    let facts = FloristFacts::ready(1)
        .with_ground(PlantGround::with_flower(Pos::new(80, 64, 3)))
        .with_compost(4);
    let mut scene = AgriScene::florist_with(world, facts);
    let decision = florist::decide(florist_scene(&mut scene));
    assert_eq!(decision.next, Some(base(WorkerState::Decide)));
    assert_eq!(decision.refusal, Some(AgriRefusal::NotAtHut));
    // `walkToBuilding()` a répondu faux : il n'est pas arrivé, il continue de rentrer.
    // Le jour où il arrive, la distance n'est plus la question.
    let mut world = bare_world();
    world.worker.at = Pos::new(0, 64, 0);
    let mut scene = AgriScene::florist_with(
        world,
        FloristFacts::ready(1)
            .with_ground(PlantGround::with_flower(Pos::new(1, 64, 1)))
            .with_compost(4),
    );
    let decision = florist::decide(florist_scene(&mut scene));
    assert_eq!(decision.next, Some(AgriState::FloristHarvest));
}

#[test]
fn compost_in_the_hut_is_fetched_before_a_flower_is_picked() {
    // `EntityAIWorkFlorist.java:172-180` : le transfert passe avant la cueillette, et
    // avant même de regarder s'il y a une fleur.
    let facts = FloristFacts {
        compost_in_building: 32,
        ..FloristFacts::ready(1)
    }
    .with_ground(PlantGround::with_flower(Pos::new(1, 64, 1)));
    let mut scene = florist(facts);
    let decision = florist::decide(florist_scene(&mut scene));
    assert_eq!(
        decision.next,
        Some(base(WorkerState::GatheringRequiredMaterials))
    );
    assert_eq!(decision.refusal, Some(AgriRefusal::CompostInHut));
    assert!(decision.works.is_empty());
}

#[test]
fn no_compost_anywhere_creates_the_request_and_harvests_anyway() {
    // `EntityAIWorkFlorist.java:181-184` puis `:187-191` : la requête de seize part, et
    // le fleuriste cueille quand même ce qui a poussé.
    let facts = FloristFacts::ready(2).with_ground(PlantGround::with_flower(Pos::new(1, 64, 1)));
    let mut scene = florist(facts);
    let decision = florist::decide(florist_scene(&mut scene));
    assert_eq!(decision.next, Some(AgriState::FloristHarvest));
    assert_eq!(decision.refusal, Some(AgriRefusal::CompostRequested));
    assert_eq!(
        decision.works,
        vec![AgriWork::RequestCompost {
            quantity: florist::COMPOST_REQUEST_QTY
        }]
    );
}

#[test]
fn the_compost_request_leaves_on_every_branch_of_the_empty_inventory() {
    // `EntityAIWorkFlorist.java:183` émet la requête **avant** le test de la fleur
    // (`:187`) et donc avant toute la branche `:193-201` : elle doit sortir du tick même
    // quand il n'y a rien à cueillir. Le port ne l'attachait qu'au chemin de la
    // cueillette — une hutte sans compost dans ses coffres et sans fleur mûre ne
    // redemandait alors plus jamais de compost, c'est-à-dire exactement quand elle en a
    // besoin.
    //
    // Branche `:195-198` : aucune terre compostée → `NO_COMPOST` + `START_WORKING`, et la
    // demande de seize part quand même.
    let facts =
        FloristFacts::ready(1).with_ground(PlantGround::composted_dirt(Pos::new(1, 64, 1)));
    let mut scene = florist(facts);
    let decision = florist::decide(florist_scene(&mut scene));
    assert_eq!(decision.next, Some(base(WorkerState::StartWorking)));
    assert_eq!(decision.refusal, Some(AgriRefusal::NoCompost));
    assert_eq!(
        decision.works,
        vec![AgriWork::RequestCompost {
            quantity: florist::COMPOST_REQUEST_QTY
        }]
    );

    // Branche `:200` : une terre pousse déjà → `DECIDE`, la requête part aussi, et elle
    // **précède** les retraits de liste : Java écrit la requête (`:183`) avant les deux
    // parcours qui retirent (`:381`, `WorkerUtil.java:326`).
    let facts = FloristFacts::ready(1)
        .with_ground(PlantGround::bare(Pos::new(1, 64, 1)))
        .with_ground(PlantGround::growing(Pos::new(2, 64, 2)));
    let mut scene = florist(facts);
    let decision = florist::decide(florist_scene(&mut scene));
    assert_eq!(decision.next, Some(base(WorkerState::Decide)));
    assert_eq!(decision.refusal, Some(AgriRefusal::CompostRequested));
    assert_eq!(
        decision.works,
        vec![
            AgriWork::RequestCompost {
                quantity: florist::COMPOST_REQUEST_QTY
            },
            AgriWork::RemovePlantableGround {
                position: Pos::new(1, 64, 1)
            },
        ]
    );
}

#[test]
fn no_compost_and_nothing_growing_sends_the_florist_back_to_the_start() {
    // `EntityAIWorkFlorist.java:195-198` — `NO_COMPOST`, et `START_WORKING`.
    let facts = FloristFacts::ready(1).with_ground(PlantGround::composted_dirt(Pos::new(1, 64, 1)));
    let mut scene = florist(facts);
    let decision = florist::decide(florist_scene(&mut scene));
    assert_eq!(decision.next, Some(base(WorkerState::StartWorking)));
    assert_eq!(decision.refusal, Some(AgriRefusal::NoCompost));
}

#[test]
fn with_compost_the_first_bare_ground_is_the_one_to_compost() {
    // `EntityAIWorkFlorist.java:202-206` — `compostPosition = getFirstNotCompostedLand()`.
    let facts = FloristFacts::ready(1)
        .with_ground(PlantGround::growing(Pos::new(1, 64, 1)))
        .with_ground(PlantGround::composted_dirt(Pos::new(2, 64, 2)))
        .with_compost(3);
    let mut scene = florist(facts);
    let decision = florist::decide(florist_scene(&mut scene));
    assert_eq!(decision.next, Some(AgriState::FloristCompost));
    assert_eq!(decision.refusal, None);
    assert_eq!(
        florist_scene(&mut scene).memory.compost_position,
        Some(Pos::new(2, 64, 2))
    );
}

#[test]
fn the_distance_to_the_hut_is_a_manhattan_one_not_a_euclidean_one() {
    // `BlockPosUtil.getDistance2D` (`api/util/BlockPosUtil.java:423-429`) rend
    // `|dx| + |dz|`. À trente blocs en x **et** en z, Java lit 60 quand un `sqrt` lirait
    // 42,4 : la divergence n'est pas cosmétique, elle décide si le fleuriste rentre.
    let mut world = bare_world();
    world.worker.at = Pos::new(30, 64, 30);
    let mut scene = AgriScene::florist_with(
        world,
        FloristFacts::ready(1)
            .with_ground(PlantGround::with_flower(Pos::new(30, 64, 31)))
            .with_compost(4),
    );
    let decision = florist::decide(florist_scene(&mut scene));
    assert_eq!(decision.next, Some(base(WorkerState::Decide)));
    assert_eq!(decision.refusal, Some(AgriRefusal::NotAtHut));

    // Exactement cinquante : `>` est strict, il jardine. (50, 0) vaut 50 des deux façons,
    // c'est la borne que Java nomme (`MAX_DISTANCE`, `:50`).
    let mut world = bare_world();
    world.worker.at = Pos::new(50, 64, 0);
    let mut scene = AgriScene::florist_with(
        world,
        FloristFacts::ready(1)
            .with_ground(PlantGround::with_flower(Pos::new(50, 64, 1)))
            .with_compost(4),
    );
    let decision = florist::decide(florist_scene(&mut scene));
    assert_eq!(decision.next, Some(AgriState::FloristHarvest));
    assert_eq!(decision.refusal, None);
}

#[test]
fn decide_clears_the_remembered_flower_when_nothing_grows_any_more() {
    // `EntityAIWorkFlorist.java:187` — `harvestPosition = areThereFlowersToGather();` :
    // l'affectation est inconditionnelle, donc un `decide` sans fleur **efface** la
    // position précédente au lieu de la garder pour le tick suivant.
    let mut scene = florist(
        FloristFacts::ready(1)
            .with_ground(PlantGround::growing(Pos::new(1, 64, 1)))
            .with_compost(3),
    );
    florist_scene(&mut scene).memory.harvest_position = Some(Pos::new(1, 65, 1));
    let decision = florist::decide(florist_scene(&mut scene));
    assert_eq!(decision.next, Some(AgriState::FloristCompost));
    assert_eq!(florist_scene(&mut scene).memory.harvest_position, None);
}

#[test]
fn a_field_that_is_all_growing_has_nothing_to_compost() {
    // `EntityAIWorkFlorist.java:204` puis `:216-219` : Java part quand même vers
    // `FLORIST_COMPOST`, qui constate le `null` et rend `START_WORKING`.
    let facts = FloristFacts::ready(1)
        .with_ground(PlantGround::growing(Pos::new(1, 64, 1)))
        .with_compost(3);
    let mut scene = florist(facts);
    let decision = florist::decide(florist_scene(&mut scene));
    assert_eq!(decision.next, Some(AgriState::FloristCompost));
    assert_eq!(decision.refusal, Some(AgriRefusal::NoGroundToCompost));
    assert_eq!(florist_scene(&mut scene).memory.compost_position, None);
}

#[test]
fn a_ground_that_is_no_longer_a_plant_ground_leaves_the_hut_list_on_the_way() {
    // `EntityAIWorkFlorist.java:379-382` : le retrait est un ordre au monde, pas un effet
    // de bord de la décision.
    let facts = FloristFacts::ready(1)
        .with_ground(PlantGround::bare(Pos::new(1, 64, 1)))
        .with_ground(PlantGround::composted_dirt(Pos::new(2, 64, 2)))
        .with_compost(3);
    let mut scene = florist(facts);
    let decision = florist::decide(florist_scene(&mut scene));
    assert_eq!(decision.next, Some(AgriState::FloristCompost));
    assert_eq!(
        decision.works,
        vec![AgriWork::RemovePlantableGround {
            position: Pos::new(1, 64, 1)
        }]
    );
}

// ------------------------------------------------------------------- les refus de compost

#[test]
fn compost_walks_then_orders_one_unit_with_its_chance() {
    // `EntityAIWorkFlorist.java:223-226` (marcher), `:231-236` (une unité, une chance),
    // `:247-248` (position oubliée, retour au début).
    let mut scene = florist(
        FloristFacts::ready(4)
            .with_ground(PlantGround::composted_dirt(Pos::new(1, 64, 1)))
            .with_compost(2),
    );
    florist_scene(&mut scene).memory.compost_position = Some(Pos::new(1, 64, 1));
    let walking = florist::compost(florist_scene(&mut scene));
    assert_eq!(walking.next, None);
    assert_eq!(walking.refusal, Some(AgriRefusal::NotAtTarget));
    assert!(walking.works.is_empty());

    florist_scene(&mut scene).answers = GoalAnswers::arrived();
    let working = florist::compost(florist_scene(&mut scene));
    assert_eq!(working.next, Some(base(WorkerState::StartWorking)));
    assert_eq!(working.refusal, None);
    assert_eq!(working.works.len(), 1);
    match &working.works[0] {
        AgriWork::Compost {
            position,
            flower,
            chance,
        } => {
            assert_eq!(*position, Pos::new(1, 64, 1));
            assert_eq!(flower, "minecraft:poppy");
            // `:236` avec une hutte de niveau quatre : 0,2 - 0,04.
            assert!((chance - 0.16).abs() < 1e-12, "chance = {chance}");
        }
        other => panic!("expected a compost order, got {other:?}"),
    }
    assert_eq!(florist_scene(&mut scene).memory.compost_position, None);
}

#[test]
fn compost_without_a_flower_in_the_config_warns_the_player() {
    // `EntityAIWorkFlorist.java:231-232`, `:239-242` — `NO_FLOWERS_IN_CONFIG`.
    let facts = FloristFacts {
        flower_to_grow: None,
        ..FloristFacts::ready(1)
    }
    .with_ground(PlantGround::composted_dirt(Pos::new(1, 64, 1)))
    .with_compost(2);
    let mut scene = florist(facts);
    florist_scene(&mut scene).memory.compost_position = Some(Pos::new(1, 64, 1));
    florist_scene(&mut scene).answers = GoalAnswers::arrived();
    let decision = florist::compost(florist_scene(&mut scene));
    assert_eq!(decision.next, Some(base(WorkerState::StartWorking)));
    assert_eq!(decision.refusal, Some(AgriRefusal::NoFlowersInConfig));
    assert!(decision.works.is_empty());
}

#[test]
fn compost_without_a_unit_left_refuses_instead_of_growing_anything() {
    // `EntityAIWorkFlorist.java:234` : `shrinkItemCountInItemHandler` répond faux, rien
    // n'est composté — le tirage `nextInt(200 - skill)` ne peut pas être négatif.
    let mut scene = florist(
        FloristFacts::ready(1)
            .with_ground(PlantGround::composted_dirt(Pos::new(1, 64, 1)))
            .with_compost(0),
    );
    florist_scene(&mut scene).memory.compost_position = Some(Pos::new(1, 64, 1));
    florist_scene(&mut scene).answers = GoalAnswers::arrived();
    let decision = florist::compost(florist_scene(&mut scene));
    assert_eq!(decision.refusal, Some(AgriRefusal::CompostGoneWhileComposting));
    assert!(decision.works.is_empty());
}

#[test]
fn compost_counts_the_action_even_when_the_block_is_not_a_composted_dirt() {
    // `EntityAIWorkFlorist.java:229` puis `:245-248` : Java ne fait rien du bloc, compte
    // une action et repart. Le port dit pourquoi il n'a rien fait.
    let mut scene = florist(
        FloristFacts::ready(1)
            .with_ground(PlantGround::bare(Pos::new(1, 64, 1)))
            .with_compost(2),
    );
    florist_scene(&mut scene).memory.compost_position = Some(Pos::new(1, 64, 1));
    florist_scene(&mut scene).answers = GoalAnswers::arrived();
    let decision = florist::compost(florist_scene(&mut scene));
    assert_eq!(decision.next, Some(base(WorkerState::StartWorking)));
    assert_eq!(decision.refusal, Some(AgriRefusal::NotCompostedDirt));
}

#[test]
fn one_compost_is_one_action_and_one_harvest_is_two() {
    // `EntityAIWorkFlorist.java:245` compte **une** action par compost — même raté, et
    // c'est ce compteur que `inventoryNeedsDump` compare au seuil de `10 × niveau`
    // (`AbstractEntityAIBasic.java:413`, `EntityAIWorkFlorist.java:326`). Une cueillette
    // en compte **deux** : `mineBlock` a la sienne (`AbstractEntityAIInteract.java:235`)
    // avant que `harvest` ajoute la sienne (`EntityAIWorkFlorist.java:284`).
    let mut scene = florist(
        FloristFacts::ready(1)
            .with_ground(PlantGround::composted_dirt(Pos::new(1, 64, 1)))
            .with_compost(2),
    );
    florist_scene(&mut scene).memory.compost_position = Some(Pos::new(1, 64, 1));
    florist_scene(&mut scene).answers = GoalAnswers::arrived();
    florist::compost(florist_scene(&mut scene));
    assert_eq!(florist_scene(&mut scene).world.inventory.actions_done, 1);

    // La marche ne compte rien : Java sort du tick avant `incrementActionsDone`.
    florist_scene(&mut scene).memory.compost_position = Some(Pos::new(1, 64, 1));
    florist_scene(&mut scene).answers = GoalAnswers::walking();
    florist::compost(florist_scene(&mut scene));
    assert_eq!(florist_scene(&mut scene).world.inventory.actions_done, 1);

    florist_scene(&mut scene).memory.harvest_position = Some(Pos::new(1, 65, 1));
    florist_scene(&mut scene).answers = GoalAnswers::broken();
    florist::harvest(florist_scene(&mut scene));
    assert_eq!(florist_scene(&mut scene).world.inventory.actions_done, 3);
}

#[test]
fn compost_on_a_ground_the_hut_dropped_stops_instead_of_working() {
    // `EntityAIWorkFlorist.java:228` : la position retenue n'est plus dans la liste.
    let mut scene = florist(FloristFacts::ready(1).with_compost(2));
    florist_scene(&mut scene).memory.compost_position = Some(Pos::new(7, 64, 7));
    florist_scene(&mut scene).answers = GoalAnswers::arrived();
    let decision = florist::compost(florist_scene(&mut scene));
    assert_eq!(decision.refusal, Some(AgriRefusal::GroundGone));
    assert_eq!(florist_scene(&mut scene).memory.compost_position, None);
}

#[test]
fn compost_without_a_remembered_ground_does_nothing() {
    // `EntityAIWorkFlorist.java:216-219`.
    let mut scene = florist(FloristFacts::ready(1).with_compost(2));
    let decision = florist::compost(florist_scene(&mut scene));
    assert_eq!(decision.next, Some(base(WorkerState::StartWorking)));
    assert_eq!(decision.refusal, Some(AgriRefusal::NoGroundToCompost));
}

// ------------------------------------------------------------------ les refus de cueillette

#[test]
fn harvest_needs_two_passes_of_mineblock() {
    // `AbstractEntityAIInteract.java:116-121` puis `:172-175` : le premier `mineBlock`
    // répond faux, Java ressort du tick et rappelle — le port retient l'état et nomme le
    // refus.
    let mut scene = florist(
        FloristFacts::ready(1).with_ground(PlantGround::with_flower(Pos::new(1, 64, 1))),
    );
    florist_scene(&mut scene).memory.harvest_position = Some(Pos::new(1, 65, 1));
    florist_scene(&mut scene).answers = GoalAnswers::arrived();
    let decision = florist::harvest(florist_scene(&mut scene));
    assert_eq!(decision.next, None);
    assert_eq!(decision.refusal, Some(AgriRefusal::MiningIncomplete));
    // Le second passage, quand le bloc est cassé, finit le travail. L'expérience est
    // celle de `mineBlock` (`AbstractEntityAIInteract.java:49`, `:234`) **plus** celle du
    // métier (`EntityAIWorkFlorist.java:96`, `:277`).
    florist_scene(&mut scene).answers = GoalAnswers::broken();
    let decision = florist::harvest(florist_scene(&mut scene));
    assert_eq!(decision.next, Some(base(WorkerState::StartWorking)));
    assert_eq!(
        decision.works,
        vec![AgriWork::Harvest {
            position: Pos::new(1, 65, 1),
            experience: florist::XP_PER_FLOWER + florist::XP_PER_BLOCK,
        }]
    );
    assert_eq!(florist_scene(&mut scene).memory.harvest_position, None);
}

#[test]
fn fetching_compost_returns_to_start_working_not_to_idle() {
    // `AbstractEntityAIBasic.java:315` — `getNeededItem` finit sur
    // `return getStateAfterPickUp();`, et `getStateAfterPickUp()` répond `START_WORKING`
    // (`:323-326`) ; `EntityAIWorkFlorist` ne la surcharge pas (aucune occurrence de
    // `getStateAfterPickUp` dans le fichier). Le fleuriste repasse donc par
    // `START_WORKING → DECIDE → FLORIST_COMPOST`, il ne repart pas de `IDLE`.
    //
    // **L'assertion ne compte pas les ticks.** Mon premier jet attendait un cinquième pas
    // `DECIDE` au bout de cinq ticks : c'était faux, et c'est le Java qui tranche — la
    // cible `START_WORKING → DECIDE` est réglée à `TICKS_SECOND`
    // (`EntityAIWorkFlorist.java:130`) et son compte à rebours est armé dès la
    // **première** entrée dans `START_WORKING`
    // (`TickingTransition.countdownTicksToUpdate`), donc le retour en `DECIDE` arrive un
    // cycle de cible plus tard, pas au tick suivant. Le test vérifie maintenant la
    // règle — l'état **suivant** la prise de compost — et plus mon arithmétique.
    let mut ai = AgriAi::new(AgriTrade::Florist);
    let mut scene = florist(
        FloristFacts::ready(1)
            .with_ground(PlantGround::composted_dirt(Pos::new(1, 64, 1)))
            .with_compost(0),
    );
    florist_scene(&mut scene).facts.compost_in_building = 32;
    let trace = ai.trace_constant(&mut scene, 12, GoalAnswers::transferred());

    let java = trace.java();
    // `EntityAIWorkFlorist.java:179` : `decide` envoie le fleuriste chercher la pile.
    let pickup = java
        .iter()
        .position(|state| *state == "GATHERING_REQUIRED_MATERIALS")
        .expect("decide must send the florist to GATHERING_REQUIRED_MATERIALS");
    // `AbstractEntityAIBasic.java:315` + `:323-326` : la prise rend `START_WORKING`.
    assert_eq!(
        java.get(pickup + 1),
        Some(&"START_WORKING"),
        "getNeededItem must answer START_WORKING, the whole trace was {java:?}"
    );
    // Et il n'y a **aucun** `IDLE` dans le cycle : un `IDLE` ici serait la version fausse
    // (elle coûterait un tick d'entrée et casserait la continuité cueillir → composter).
    assert!(
        !java.contains(&"IDLE"),
        "the florist must not fall back to IDLE after a pickup: {java:?}"
    );
    assert_eq!(trace.phases()[pickup], Phase::Deliver);
}

#[test]
fn harvest_walks_first_and_agrees_to_nothing_while_walking() {
    // `EntityAIWorkFlorist.java:265-268`.
    let mut scene = florist(
        FloristFacts::ready(1).with_ground(PlantGround::with_flower(Pos::new(1, 64, 1))),
    );
    florist_scene(&mut scene).memory.harvest_position = Some(Pos::new(1, 65, 1));
    let decision = florist::harvest(florist_scene(&mut scene));
    assert_eq!(decision.next, None);
    assert_eq!(decision.refusal, Some(AgriRefusal::NotAtTarget));
}

#[test]
fn harvest_without_a_remembered_flower_does_nothing() {
    // `EntityAIWorkFlorist.java:258-261`.
    let mut scene = florist(
        FloristFacts::ready(1).with_ground(PlantGround::with_flower(Pos::new(1, 64, 1))),
    );
    let decision = florist::harvest(florist_scene(&mut scene));
    assert_eq!(decision.next, Some(base(WorkerState::StartWorking)));
    assert_eq!(decision.refusal, Some(AgriRefusal::NoFlowerToHarvest));
}

#[test]
fn a_broken_tool_is_named_where_the_tool_was_used() {
    // **Pas Java** : `mineBlock` abîme l'outil (`AbstractEntityAIInteract.java:230-233`) sans
    // le dire à l'IA, qui le redemandera au tick suivant (`:309`). Le port demande la
    // réponse (`GoalAnswers::tool_broken`) et la nomme, au lieu de laisser croire que le
    // fleuriste n'a jamais eu d'outil.
    let mut scene = florist(
        FloristFacts::ready(1).with_ground(PlantGround::with_flower(Pos::new(1, 64, 1))),
    );
    florist_scene(&mut scene).memory.harvest_position = Some(Pos::new(1, 65, 1));
    florist_scene(&mut scene).answers = GoalAnswers {
        tool_broken: true,
        ..GoalAnswers::broken()
    };
    let decision = florist::harvest(florist_scene(&mut scene));
    assert_eq!(decision.refusal, Some(AgriRefusal::ToolBroken));
    // La cueillette a bien eu lieu : Java ne s'arrête pas sur un outil cassé.
    assert_eq!(decision.works.len(), 1);
}

// --------------------------------------------------------------------- les scénarios

#[test]
fn the_florist_walks_start_working_then_decide() {
    // `EntityAIWorkFlorist.java:129-131` : `IDLE → START_WORKING` (1 tick),
    // `START_WORKING → DECIDE` (20), puis `DECIDE` (200).
    let mut ai = AgriAi::new(AgriTrade::Florist);
    let mut scene = florist(
        FloristFacts::ready(1).with_ground(PlantGround::with_flower(Pos::new(1, 64, 1))),
    );
    let trace = ai.trace_constant(&mut scene, 3, GoalAnswers::default());
    assert_eq!(
        trace.java(),
        vec!["START_WORKING", "DECIDE", "FLORIST_HARVEST"]
    );
    assert_eq!(
        trace.phases(),
        vec![Phase::Search, Phase::Search, Phase::Travel]
    );
}

#[test]
fn a_harvest_scenario_searches_walks_acts_then_searches_again() {
    // Le scénario qui compte. Un tick de machine vaut cinq ticks de jeu
    // (`AbstractEntityCitizen.java:64`), donc une cible de vingt ticks repasse toutes les
    // quatre lectures : la cueillette se fait au tick 4 (arrivé, donc `Act`) et au tick 8
    // (le bloc casse, donc retour à `START_WORKING`, `EntityAIWorkFlorist.java:287`).
    let mut ai = AgriAi::new(AgriTrade::Florist);
    let mut scene = florist(
        FloristFacts::ready(1)
            .with_ground(PlantGround::with_flower(Pos::new(1, 64, 1)))
            .with_compost(2),
    );
    let trace = ai.trace(&mut scene, 10, |_, index| {
        if index >= 7 {
            GoalAnswers::broken()
        } else if index >= 3 {
            GoalAnswers::arrived()
        } else {
            GoalAnswers::default()
        }
    });
    assert_eq!(
        trace.phases(),
        vec![
            Phase::Search,
            Phase::Search,
            Phase::Travel,
            Phase::Act,
            Phase::Search,
        ]
    );
    // Et les états, dans l'ordre : `FLORIST_HARVEST` apparaît **deux fois** parce que
    // Java ne le quitte pas pour marcher — c'est la phase qui a changé (`Travel` puis
    // `Act`), pas l'état. `harvest` rend `START_WORKING` (`:287`) au tick 8.
    assert_eq!(
        trace.java(),
        vec![
            "START_WORKING",
            "DECIDE",
            "FLORIST_HARVEST",
            "FLORIST_HARVEST",
            "START_WORKING",
        ]
    );
}

#[test]
fn the_dump_interrupts_a_working_florist_and_names_the_threshold() {
    // `AbstractEntityAIBasic.java:225` : l'événement passe avant la liste de l'état, donc
    // il interrompt `IDLE` au premier tick — dix cueillettes pour une hutte de niveau un
    // (`EntityAIWorkFlorist.java:326`).
    let mut ai = AgriAi::new(AgriTrade::Florist);
    let mut scene = florist(
        FloristFacts::ready(1).with_ground(PlantGround::with_flower(Pos::new(1, 64, 1))),
    );
    florist_scene(&mut scene).world.inventory.actions_done = 10;
    let outcome = ai.tick(&mut scene, GoalAnswers::default());
    assert_eq!(outcome.state, base(WorkerState::InventoryFull));
    assert_eq!(outcome.phase, Phase::Deliver);
    assert_eq!(outcome.rule(), Some("inventoryNeedsDump"));
    // Une action de moins, et le fleuriste continue de jardiner.
    let mut ai = AgriAi::new(AgriTrade::Florist);
    let mut scene = florist(
        FloristFacts::ready(1).with_ground(PlantGround::with_flower(Pos::new(1, 64, 1))),
    );
    florist_scene(&mut scene).world.inventory.actions_done = 9;
    let outcome = ai.tick(&mut scene, GoalAnswers::default());
    assert_eq!(outcome.state, base(WorkerState::StartWorking));
}

#[test]
fn after_the_dump_the_florist_returns_to_idle_and_starts_over() {
    // `AbstractEntityAIBasic.java:1213-1222` : `afterDump` rend `IDLE`, et
    // `clearActionsDone` remet le compteur à zéro.
    let mut ai = AgriAi::new(AgriTrade::Florist);
    let mut scene = florist(
        FloristFacts::ready(1).with_ground(PlantGround::with_flower(Pos::new(1, 64, 1))),
    );
    florist_scene(&mut scene).world.inventory.actions_done = 10;
    let dump = ai.tick(&mut scene, GoalAnswers::default());
    assert_eq!(dump.state, base(WorkerState::InventoryFull));
    assert_eq!(dump.rule(), Some("inventoryNeedsDump"));
    // La première lecture du vidage ne fait que retenir l'état : rien n'est transféré.
    let waiting = ai.tick(&mut scene, GoalAnswers::default());
    assert_eq!(waiting.state, base(WorkerState::InventoryFull));
    assert_eq!(waiting.refusal, Some(AgriRefusal::TransferIncomplete));
    // `dumpInventory` est une cible de vingt ticks : elle repasse au sixième tick de
    // machine (vingt ticks de jeu, cinq par tick d'IA).
    for _ in 0..3 {
        ai.tick(&mut scene, GoalAnswers::default());
    }
    // Transfert fini et compteur remis à zéro : retour à `IDLE`.
    florist_scene(&mut scene).world.inventory.actions_done = 0;
    let done = ai.tick(&mut scene, GoalAnswers::transferred());
    assert_eq!(done.state, base(WorkerState::Idle));
    assert_eq!(done.phase, Phase::Search);
    assert_eq!(done.rule(), Some("dumpInventory"));
}

#[test]
fn a_paused_florist_goes_to_paused_after_the_dump_and_comes_back() {
    // `AbstractEntityAIBasic.java:1215-1221` : `isPaused()` → `PAUSED` ;
    // `:251` : `PAUSED → IDLE` quand le joueur le relance. La règle qui sort de pause est
    // la cible conditionnelle de `:251`, **pas** `bePaused` (`:255`, qui ne change jamais
    // d'état : `bePaused` rend `null`, `:1851-1870`).
    let mut ai = AgriAi::new(AgriTrade::Florist);
    let mut scene = florist(
        FloristFacts::ready(1).with_ground(PlantGround::with_flower(Pos::new(1, 64, 1))),
    );
    florist_scene(&mut scene).world.inventory.actions_done = 10;
    florist_scene(&mut scene).world.worker.paused = true;
    ai.tick(&mut scene, GoalAnswers::default());
    let paused = ai.tick(&mut scene, GoalAnswers::transferred());
    assert_eq!(paused.state, base(WorkerState::Paused));
    assert_eq!(paused.phase, Phase::Wait);
    // Relancé : le compteur est à zéro, il repart de `IDLE`.
    florist_scene(&mut scene).world.inventory.actions_done = 0;
    florist_scene(&mut scene).world.worker.paused = false;
    let back = ai.tick(&mut scene, GoalAnswers::default());
    assert_eq!(back.state, base(WorkerState::Idle));
    assert_eq!(back.rule(), Some("pausedToIdle"));
}

#[test]
fn a_paused_florist_stays_paused_while_the_player_keeps_it_paused() {
    // `AbstractEntityAIBasic.java:251` : la sortie de pause est conditionnelle
    // (`() -> !this.isPaused()`), et `:255` est la seule autre cible de `PAUSED` —
    // `bePaused`, qui rend `null` (`:1851-1870`). Un `PAUSED → IDLE` inconditionnel
    // ferait travailler un citoyen que le joueur a mis en pause.
    let mut ai = AgriAi::new(AgriTrade::Florist);
    let mut scene = florist(
        FloristFacts::ready(1).with_ground(PlantGround::with_flower(Pos::new(1, 64, 1))),
    );
    florist_scene(&mut scene).world.worker.paused = true;
    florist_scene(&mut scene).world.inventory.actions_done = 10;
    ai.tick(&mut scene, GoalAnswers::default()); // le vidage passe avant
    let paused = ai.tick(&mut scene, GoalAnswers::transferred());
    assert_eq!(paused.state, base(WorkerState::Paused));
    // `clearActionsDone` (`AbstractEntityAIBasic.java:1186`) est le fait de l'appelant : sans
    // cette remise à zéro, le vidage repasserait et masquerait la question testée.
    florist_scene(&mut scene).world.inventory.actions_done = 0;
    for _ in 0..4 {
        let still = ai.tick(&mut scene, GoalAnswers::default());
        assert_eq!(still.state, base(WorkerState::Paused));
        assert!(!still.moved());
    }
    // Le taux de `bePaused` est dix ticks de jeu, celui de la sortie de pause vingt : le
    // citoyen en pause est relu deux fois plus souvent que le test qui le relancerait.
    let durations = AgriTrade::Florist.durations();
    let be_paused = durations
        .iter()
        .find(|duration| duration.rule == "bePaused")
        .expect("the PAUSED table has a bePaused target");
    assert_eq!(be_paused.ticks, 10);
    assert_eq!(be_paused.java, "AbstractEntityAIBasic.java:255");
}

#[test]
fn a_scene_of_another_trade_is_named_instead_of_guessed() {
    // Une scène de fermier donnée à un fleuriste : le port le dit, il ne cherche pas un
    // champ qui n'existe pas.
    let mut ai = AgriAi::new(AgriTrade::Florist);
    let mut scene = AgriScene::farmer(bare_world());
    let outcome = ai.tick(&mut scene, GoalAnswers::default());
    assert_eq!(outcome.refusal, Some(AgriRefusal::SceneForAnotherTrade));
    assert!(!outcome.moved());
    // Et l'inverse, pour que le test vaille dans les deux sens.
    let mut ai = AgriAi::new(AgriTrade::Farmer);
    let mut scene = florist(FloristFacts::ready(1));
    assert_eq!(
        ai.tick(&mut scene, GoalAnswers::default()).refusal,
        Some(AgriRefusal::SceneForAnotherTrade)
    );
}

#[test]
fn the_farmer_keeps_the_machine_it_already_had() {
    // Ce module ne réécrit pas le fermier : `AgriAi::new` rend la machine de
    // `crate::ai_gather`, et la suite d'états est la sienne
    // (`AbstractEntityAICrafting.java:164`, `EntityAIWorkFarmer.java:137`).
    let mut ai = AgriAi::new(AgriTrade::Farmer);
    assert_eq!(ai.trade(), Some(AgriTrade::Farmer));
    let mut scene = AgriScene::farmer(bare_world());
    let outcome = ai.tick(&mut scene, GoalAnswers::default());
    assert_eq!(outcome.state, base(WorkerState::StartWorking));
    assert_eq!(outcome.phase, Phase::Search);
    // La table du fermier est bien celle de `ai_gather` : la machine connaît
    // `FARMER_HOE`, que ce module n'enregistre pas.
    assert_eq!(ai.state(), base(WorkerState::StartWorking));
    ai.tick(&mut scene, GoalAnswers::default());
    assert_eq!(ai.state(), base(WorkerState::Preparing));
}

#[test]
fn the_fisherman_walks_to_its_hut_then_prepares_just_like_java() {
    // `EntityAIWorkFisherman.java:169-171` : `IDLE → START_WORKING`, puis
    // `startWorkingAtOwnBuilding` : `PREPARING` au pied de la hutte (`:197`), l'état
    // retenu tant qu'il n'y est pas (`:193-196`).
    let mut ai = AgriAi::new(AgriTrade::Fisherman);
    assert_eq!(ai.trade(), Some(AgriTrade::Fisherman));
    let mut scene = AgriScene::fisherman(bare_world());
    let first = ai.tick(&mut scene, GoalAnswers::default());
    assert_eq!(first.state, base(WorkerState::StartWorking));
    assert_eq!(first.rule(), Some("idleToEntry"));
    let second = ai.tick(&mut scene, GoalAnswers::default());
    assert_eq!(second.state, base(WorkerState::Preparing));
    assert_eq!(second.rule(), Some("startWorkingAtOwnBuilding"));
    assert!(second.moved());

    // Loin de sa hutte, il ne bouge pas.
    let mut world = bare_world();
    world.worker.at = Pos::new(40, 64, 0);
    let mut ai = AgriAi::new(AgriTrade::Fisherman);
    let mut scene = AgriScene::fisherman(world);
    ai.tick(&mut scene, GoalAnswers::default());
    let walking = ai.tick(&mut scene, GoalAnswers::default());
    assert_eq!(walking.state, base(WorkerState::StartWorking));
    assert!(!walking.moved());
}

#[test]
fn an_order_lives_for_one_tick_and_no_more() {
    // Les ordres au monde sortent du tick, pas d'un effet de bord : la scène est nettoyée
    // au début de chaque tick, donc un ordre non consommé ne survit pas au suivant.
    let mut ai = AgriAi::new(AgriTrade::Florist);
    let mut scene = florist(
        FloristFacts::ready(1).with_ground(PlantGround::with_flower(Pos::new(1, 64, 1))),
    );
    ai.tick(&mut scene, GoalAnswers::default()); // IDLE → START_WORKING
    ai.tick(&mut scene, GoalAnswers::default()); // → DECIDE
    let deciding = ai.tick(&mut scene, GoalAnswers::default()); // `decide` (`:131`)
    assert_eq!(deciding.state, AgriState::FloristHarvest);
    // Aucun compost nulle part : la requête de seize part avec la cueillette (`:183`).
    assert_eq!(
        deciding.works,
        vec![AgriWork::RequestCompost {
            quantity: florist::COMPOST_REQUEST_QTY
        }]
    );
    assert_eq!(deciding.refusal, Some(AgriRefusal::CompostRequested));
    let picking = ai.tick(&mut scene, GoalAnswers::arrived());
    assert_eq!(picking.state, AgriState::FloristHarvest);
    assert_eq!(picking.phase, Phase::Act);
    assert!(picking.works.is_empty(), "the request must not be re-issued");
}

#[test]
fn a_scene_that_never_changes_keeps_the_citizen_walking() {
    // `return getState()` : sans réponse du monde, la machine retient l'état et la trace
    // ne bouge pas. Vingt ticks de `FLORIST_HARVEST` en marche = trois pas, pas vingt.
    let mut ai = AgriAi::new(AgriTrade::Florist);
    let mut scene = florist(
        FloristFacts::ready(1).with_ground(PlantGround::with_flower(Pos::new(1, 64, 1))),
    );
    let trace = ai.trace_constant(&mut scene, 30, GoalAnswers::default());
    assert_eq!(
        trace.java(),
        vec!["START_WORKING", "DECIDE", "FLORIST_HARVEST"]
    );
    assert_eq!(trace.phases(), vec![Phase::Search, Phase::Search, Phase::Travel]);
    assert_eq!(ai.state(), AgriState::FloristHarvest);
}

// ------------------------------------------------------- réponses mesurées (T-0312)

/// Une scène de fleuriste dont le citoyen est à sa position par défaut (0, 64, 0),
/// et la cible compost à `target`.
fn florist_with_compost_target(target: Option<Pos>) -> AgriScene {
    let mut scene = florist(FloristFacts::ready(1));
    florist_scene(&mut scene).memory.compost_position = target;
    scene
}

#[test]
fn measured_answers_sees_the_florist_at_three_blocks_from_its_compost_target() {
    // `walkToWorkPos(compostPosition)` (`EntityAIWorkFlorist.java:223`), portée 7 :
    // à trois blocs, le fleuriste est arrivé.
    let target = Pos::new(3, 64, 0);
    let scene = florist_with_compost_target(Some(target));
    assert_eq!(walk_target(AgriState::FloristCompost, &scene), Some(target));
    let answers = measured_answers(AgriState::FloristCompost, &scene);
    assert!(answers.at_target);
    // Hutte et citoyen au même (0, 64, 0) par défaut : à portée de hutte (4).
    assert!(answers.at_building);
    // Ni miné, ni transféré, ni outil cassé : mesurés nulle part ici.
    assert!(!answers.mined && !answers.transferred && !answers.tool_broken);
}

#[test]
fn measured_answers_sees_the_florist_at_three_blocks_from_its_harvest_target() {
    // `walkToWorkPos(harvestPosition)` (`EntityAIWorkFlorist.java:265`).
    let mut scene = florist(FloristFacts::ready(1));
    florist_scene(&mut scene).memory.harvest_position = Some(Pos::new(3, 64, 0));
    assert_eq!(
        walk_target(AgriState::FloristHarvest, &scene),
        Some(Pos::new(3, 64, 0))
    );
    assert!(measured_answers(AgriState::FloristHarvest, &scene).at_target);
}

#[test]
fn measured_answers_is_false_at_twenty_blocks_from_the_target() {
    let scene = florist_with_compost_target(Some(Pos::new(20, 64, 0)));
    assert!(!measured_answers(AgriState::FloristCompost, &scene).at_target);
}

#[test]
fn measured_answers_is_never_true_without_a_target() {
    // Cible absente (`None`, comme le `null` de Java `:216-219`) : jamais arrivé.
    let scene = florist_with_compost_target(None);
    assert_eq!(walk_target(AgriState::FloristCompost, &scene), None);
    assert!(!measured_answers(AgriState::FloristCompost, &scene).at_target);
    assert!(!measured_answers(AgriState::FloristHarvest, &scene).at_target);
}

#[test]
fn measured_answers_measures_at_building_at_four_blocks_not_seven() {
    // `walkToBuilding()` (`:167`) mesure 4 (`BUILDING_REACH_DIST`), pas les 7 du
    // poste de travail : à cinq blocs de la hutte, pas encore à la hutte.
    let mut scene = florist_with_compost_target(Some(Pos::new(3, 64, 0)));
    florist_scene(&mut scene).world.building.position = Pos::new(5, 64, 0);
    let answers = measured_answers(AgriState::FloristCompost, &scene);
    assert!(answers.at_target);
    assert!(!answers.at_building);
}

#[test]
fn measured_answers_leaves_gather_states_without_a_target() {
    // Fermier/pêcheur : aucune position cible absolue dans leur mémoire
    // (`FarmerMemory`/`FishermanMemory`, `ai_gather/facts.rs`) — faux, pas inventé.
    let scene = AgriScene::farmer(bare_world());
    let state = farmer_state(GatherState::FarmerHarvest);
    assert_eq!(walk_target(state, &scene), None);
    assert!(!measured_answers(state, &scene).at_target);
}

#[test]
fn phase_of_reads_act_from_measured_answers_in_range_and_travel_out_of_range() {
    // `phase_of` (`cycle.rs:48`) tranche Travel/Act sur `at_target` : mesurée,
    // la réponse fait passer le fleuriste de Travel à Act.
    let near = florist_with_compost_target(Some(Pos::new(3, 64, 0)));
    assert_eq!(
        phase_of(AgriState::FloristCompost, measured_answers(AgriState::FloristCompost, &near)),
        Phase::Act
    );
    let far = florist_with_compost_target(Some(Pos::new(20, 64, 0)));
    assert_eq!(
        phase_of(AgriState::FloristCompost, measured_answers(AgriState::FloristCompost, &far)),
        Phase::Travel
    );
}
