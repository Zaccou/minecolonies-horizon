//! Les scénarios de la carrière : chaque règle mesurée sur `EntityAIQuarrier.java` a
//! son test, sans monde et sans API de mod.

use crate::ai::Pos;
use crate::ai::Stage;
use crate::ai::state::WorkerState;
use crate::blueprint_iterators::{RequestLadder, RequestStage};
use crate::jobs::job::Job;

use super::*;

/// La carrière des scénarios : une hutte posée en `(10, 64, 10)`, pas finie.
fn quarry() -> QuarryFacts {
    QuarryFacts {
        position: Pos::new(10, 64, 10),
        finished: false,
        building_level: 1,
        schematic_name: "mine".to_string(),
        blueprint_path: "infrastructure/mineshafts/mine.blueprint".to_string(),
        has_tile_entity: true,
        first_zero_tag: None,
        structure_pack: "minecolonies".to_string(),
        rotation: 0,
    }
}

/// Une scène prête à travailler : carrière trouvée, work order posé juste sous elle.
fn facts() -> QuarrierFacts {
    let quarry = quarry();
    QuarrierFacts {
        quarry: Some(quarry.clone()),
        at_quarry: true,
        miner_hut: Pos::new(8, 64, 8),
        work_order: Some(WorkOrderFacts {
            requested: false,
            location: quarry.below(2),
        }),
        blueprint_height: 5,
        ..QuarrierFacts::default()
    }
}

/// Une IA forcée dans `state`, sur `facts`.
fn at(state: QuarrierState, facts: QuarrierFacts) -> (QuarrierAi, Scene) {
    let mut ai = QuarrierAi::new();
    ai.machine.set_state(state);
    let scene = ai.scene_with(facts);
    (ai, scene)
}

/// Une scène prête à construire une couche : la couche `layer` est en cours.
fn on_layer(state: QuarrierState, layer: i32) -> (QuarrierAi, Scene) {
    let mut facts = facts();
    facts.step_finished = true;
    let (ai, mut scene) = at(state, facts);
    scene.memory.layer = Some(layer);
    (ai, scene)
}

#[test]
fn the_key_is_the_quarrier_job() {
    assert_eq!(Trade::JOB, Job::Quarrier);
    assert_eq!(Trade::NAME, "quarrier");
    assert_eq!(Trade::CLASS, "EntityAIQuarrier");
    assert_eq!(
        Trade::entry(),
        QuarrierState::Base(WorkerState::StartWorking)
    );
}

#[test]
fn every_state_of_the_career_has_a_rule_and_a_base() {
    let machine = ai();
    for state in QuarrierState::ALL {
        assert!(
            machine.can_leave(state),
            "{state} has no transition, so it is a trap"
        );
        assert!(!state.java_name().is_empty());
        assert!(!state.java_declaration().is_empty());
        assert!(state.base().is_some(), "{state} has no parent state");
    }
}

#[test]
fn the_three_layer_states_are_building_step() {
    // `EntityAIQuarrier.java:230` : le handler de la carrière n'a que ces trois étapes.
    for state in [
        QuarrierState::BuildSolid,
        QuarrierState::Decorate,
        QuarrierState::Clear,
    ] {
        assert_eq!(state.java_name(), "BUILDING_STEP");
        assert_eq!(state.base(), Some(WorkerState::BuildingStep));
        assert_eq!(stage_state(state.stage().expect("a stage")), state);
    }
    assert_eq!(stage_state(Stage::Clear), QuarrierState::Clear);
    assert_eq!(stage_state(Stage::BuildFrame), QuarrierState::BuildSolid);
}

#[test]
fn reset_returns_to_the_entry_state() {
    let (mut ai, _) = on_layer(QuarrierState::Clear, 3);
    ai.reset();
    assert_eq!(ai.state(), QuarrierState::Base(WorkerState::StartWorking));
}

#[test]
fn start_working_hands_over_to_load_structure() {
    // `EntityAIQuarrier.java:121-123` : le parent rend `IDLE`, la carrière enchaîne.
    let (mut ai, mut scene) = at(QuarrierState::Base(WorkerState::StartWorking), facts());
    let outcome = ai.tick(&mut scene);
    assert_eq!(
        outcome.goal(),
        QuarrierState::Base(WorkerState::LoadStructure)
    );
    assert_eq!(
        outcome.fired.expect("a rule").rule,
        "startWorkingAtOwnBuilding"
    );
}

#[test]
fn start_working_resumes_building_when_the_structure_is_loaded() {
    // `EntityAIQuarrier.java:120-126` : le parent rend `START_BUILDING`, la carrière le
    // renvoie tel quel au lieu de forcer `LOAD_STRUCTURE`.
    let mut facts = facts();
    facts.has_structure_to_build = true;
    let (mut ai, mut scene) = at(QuarrierState::Base(WorkerState::StartWorking), facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(
        outcome.goal(),
        QuarrierState::Base(WorkerState::StartBuilding)
    );
    assert_eq!(
        outcome.fired.expect("a rule").rule,
        "startWorkingAtOwnBuilding"
    );
}

#[test]
fn start_building_resumes_the_saved_layer_and_stage() {
    // `AbstractEntityAIStructure.java:292-299` : le blueprint est chargé, la reprise
    // rend `BUILDING_STEP` ; `EntityAIQuarrier.java:258-273` garde la progression.
    let mut facts = facts();
    facts.has_structure_to_build = true;
    facts.progress_pos = Some(Pos::new(0, 2, 0));
    facts.progress_stage = Some(Stage::Clear);
    facts.step_finished = false;
    let (mut ai, mut scene) = at(QuarrierState::Base(WorkerState::StartBuilding), facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), QuarrierState::Clear);
    assert!(!outcome.acted().contains(&Act::ResetNeededResources));
    assert_eq!(scene.memory.layer, None);
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), QuarrierState::Clear);
    assert_eq!(scene.memory.layer, Some(2));
}

#[test]
fn start_working_waits_at_the_quarry() {
    // `:115-119` : `walkToBuilding(quarry)` a échoué.
    let mut facts = facts();
    facts.at_quarry = false;
    let (mut ai, mut scene) = at(QuarrierState::Base(WorkerState::StartWorking), facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(
        outcome.goal(),
        QuarrierState::Base(WorkerState::StartWorking)
    );
    assert_eq!(outcome.why_not(), Some(Refusal::NotAtQuarry));
}

#[test]
fn no_quarry_cancels_to_idle_with_its_refusal() {
    // `:461-469` et `:488` : plus de carrière, la progression est effacée.
    let mut facts = facts();
    facts.quarry = None;
    let (mut ai, mut scene) = at(QuarrierState::BuildSolid, facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), QuarrierState::Base(WorkerState::Idle));
    assert_eq!(outcome.why_not(), Some(Refusal::NoQuarry));
    assert!(outcome.acted().contains(&Act::ClearProgressPos));
    assert_eq!(scene.memory.layer, None);
}

#[test]
fn a_finished_quarry_is_cancelled() {
    // `:470-474`.
    let mut facts = facts();
    if let Some(quarry) = facts.quarry.as_mut() {
        quarry.finished = true;
    }
    let (mut ai, mut scene) = at(QuarrierState::BuildSolid, facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), QuarrierState::Base(WorkerState::Idle));
    assert_eq!(outcome.why_not(), Some(Refusal::QuarryFinished));
    assert!(!outcome.acted().contains(&Act::MarkQuarryFinished));
}

#[test]
fn a_moved_shaft_work_order_is_removed() {
    // `:475-486` : le work order ne porte plus sur `position.below(2)`.
    let mut facts = facts();
    if let Some(order) = facts.work_order.as_mut() {
        order.location = Pos::new(0, 0, 0);
    }
    let (mut ai, mut scene) = at(QuarrierState::BuildSolid, facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), QuarrierState::Base(WorkerState::Idle));
    assert_eq!(outcome.why_not(), Some(Refusal::ShaftMoved));
    assert!(outcome.acted().contains(&Act::RemoveWorkOrder));
}

#[test]
fn the_first_tick_at_load_structure_asks_for_the_shaft_work_order() {
    // `:140-145` : chemin du puits, lieu `below(2)`, réclamé par la hutte de mineur.
    let mut facts = facts();
    facts.work_order = None;
    let (mut ai, mut scene) = at(QuarrierState::Base(WorkerState::LoadStructure), facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(
        outcome.goal(),
        QuarrierState::Base(WorkerState::LoadStructure)
    );
    assert_eq!(
        outcome.acted().to_vec(),
        vec![Act::AddShaftWorkOrder {
            structure_pack: "minecolonies".to_string(),
            path: "infrastructure/mineshafts/mineshaft.blueprint".to_string(),
            name: "mineshaft".to_string(),
            rotation: 0,
            location: Pos::new(10, 62, 10),
            claimed_by: Pos::new(8, 64, 8),
        }]
    );
}

#[test]
fn the_default_shaft_path_uses_the_schematic_name() {
    // `:162` : sans tuile, ni blueprint ni tag ne sont lus.
    let mut quarry = quarry();
    quarry.has_tile_entity = false;
    quarry.blueprint_path = "somewhere/else.blueprint".to_string();
    quarry.first_zero_tag = Some("shaft=ignored".to_string());
    let shaft = shaft_path(&quarry);
    assert_eq!(shaft.path, "infrastructure/mineshafts/mineshaft1.blueprint");
    assert_eq!(shaft.name, "mineshaft1");
}

#[test]
fn a_tile_blueprint_path_becomes_its_shaft() {
    // `:170-179` : `1.blueprint` -> `shaft1.blueprint`, sinon `.blueprint` ->
    // `shaft.blueprint`.
    let mut quarry = quarry();
    quarry.blueprint_path = "colony/mine1.blueprint".to_string();
    assert_eq!(
        shaft_path(&quarry).path,
        "colony/mineshaft1.blueprint".to_string()
    );
    quarry.blueprint_path = "colony/mine.blueprint".to_string();
    assert_eq!(
        shaft_path(&quarry).path,
        "colony/mineshaft.blueprint".to_string()
    );
}

#[test]
fn a_shaft_tag_with_a_slash_is_a_full_path() {
    // `:184-190` : `shaft=x/y` prend le chemin tel quel, suffixe compris.
    let mut quarry = quarry();
    quarry.first_zero_tag = Some("shaft=custom/deep".to_string());
    let shaft = shaft_path(&quarry);
    assert_eq!(shaft.path, "custom/deep.blueprint");
    assert_eq!(shaft.name, "deep");
}

#[test]
fn a_shaft_tag_without_a_slash_keeps_the_directory() {
    // `:192` : `shaft=x` remplace le nom, garde le dossier du blueprint.
    let mut quarry = quarry();
    quarry.blueprint_path = "colony/mine.blueprint".to_string();
    quarry.first_zero_tag = Some("shaft=pump".to_string());
    let shaft = shaft_path(&quarry);
    assert_eq!(shaft.path, "colony/pump.blueprint");
    assert_eq!(shaft.name, "pump");
}

#[test]
fn only_the_first_positioned_tag_is_read() {
    // `:184-192` : Java `break` après le premier tag, `shaft=` ou non.
    let mut quarry = quarry();
    quarry.first_zero_tag = Some("ladder=north".to_string());
    assert_eq!(
        shaft_path(&quarry).path,
        "infrastructure/mineshafts/mineshaft.blueprint"
    );
}

#[test]
fn an_empty_blueprint_is_refused() {
    // `:373` : `sizeY - 1` vaudrait `-1`, `setLayer(-1)` lèverait.
    let mut facts = facts();
    facts.blueprint_height = 0;
    let (mut ai, mut scene) = at(QuarrierState::Base(WorkerState::LoadStructure), facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.why_not(), Some(Refusal::EmptyBlueprint));
    assert!(outcome.acted().is_empty());
}

#[test]
fn a_missing_blueprint_is_refused_and_removes_the_work_order() {
    // `:217-225`, `:233-238` : blueprint introuvable, Java annule le chargement et
    // `handleSpecificCancelActions` retire le work order.
    let mut facts = facts();
    facts.blueprint_missing = true;
    let (mut ai, mut scene) = at(QuarrierState::Base(WorkerState::LoadStructure), facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(
        outcome.goal(),
        QuarrierState::Base(WorkerState::LoadStructure)
    );
    assert_eq!(outcome.why_not(), Some(Refusal::NoBlueprint));
    assert!(outcome.acted().contains(&Act::RemoveWorkOrder));
}

#[test]
fn the_material_request_starts_on_the_top_layer() {
    // `:371-375` puis `:390-446` : échelle initialisée au sommet, passe `SOLID`.
    let (mut ai, mut scene) = at(QuarrierState::Base(WorkerState::LoadStructure), facts());
    let outcome = ai.tick(&mut scene);
    assert_eq!(
        outcome.acted().to_vec(),
        vec![
            Act::ResetNeededResources,
            Act::SetIteratorType,
            Act::RequestMaterials {
                layer: 4,
                stage: RequestStage::Solid,
            },
        ]
    );
    assert_eq!(scene.memory.request.expect("a ladder").layer(), 4);
}

#[test]
fn a_finished_pass_moves_the_request_ladder() {
    // `:407-455` : la passe finie fait avancer l'échelle, sans redemander la même.
    // `new(5)` part de la couche 4 ; sa première passe n'a pas de décoration au-dessus
    // (`:409-413`), la suivante monte d'un cran (`:418-420`).
    let (mut ai, mut scene) = at(QuarrierState::Base(WorkerState::LoadStructure), facts());
    scene.memory.request = Some(RequestLadder::new(5));
    scene.facts.request_pass = RequestPass::Finished;
    ai.tick(&mut scene);
    scene.facts.request_pass = RequestPass::Finished;
    let outcome = ai.tick(&mut scene);
    assert_eq!(
        outcome.goal(),
        QuarrierState::Base(WorkerState::LoadStructure)
    );
    assert!(!matches!(
        outcome.acted().first(),
        Some(Act::RequestMaterials { .. })
    ));
    let ladder = scene.memory.request.expect("a ladder");
    assert_eq!(ladder.layer(), 4);
    assert_eq!(ladder.stage(), RequestStage::Decorate);
}

#[test]
fn the_request_ladder_ends_by_marking_the_order_requested() {
    // `:382-387` : `requestLayer < 0` est testé avant de toucher à l'itérateur.
    let (mut ai, mut scene) = at(QuarrierState::Base(WorkerState::LoadStructure), facts());
    scene.memory.request = Some(RequestLadder::new(1));
    scene.facts.request_pass = RequestPass::Finished;
    // Une passe sur une hauteur de 1 fait passer la couche à -1 (`:409-413`).
    for _ in 0..2 {
        ai.tick(&mut scene);
        if scene
            .memory
            .request
            .as_ref()
            .is_some_and(RequestLadder::done)
        {
            break;
        }
        scene.facts.request_pass = RequestPass::Finished;
    }
    let outcome = ai.tick(&mut scene);
    assert!(outcome.acted().contains(&Act::MarkRequested));
    assert_eq!(
        outcome.goal(),
        QuarrierState::Base(WorkerState::LoadStructure)
    );
}

#[test]
fn a_requested_order_starts_the_top_layer() {
    // `:500` et `:614-619` : `setStructurePlacer` pose la couche `sizeY - 1`.
    let mut facts = facts();
    if let Some(order) = facts.work_order.as_mut() {
        order.requested = true;
    }
    facts.blueprint_height = 4;
    let (mut ai, mut scene) = at(QuarrierState::Base(WorkerState::LoadStructure), facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), QuarrierState::BuildSolid);
    assert_eq!(scene.memory.layer, Some(3));
}

#[test]
fn structure_step_waits_for_the_parents_step() {
    // Le corps de `structureStep` est `crate::ai_build`'s ; la machine attend.
    let (mut facts_ai, mut scene) = on_layer(QuarrierState::BuildSolid, 3);
    scene.facts.step_finished = false;
    let outcome = facts_ai.tick(&mut scene);
    assert_eq!(outcome.goal(), QuarrierState::BuildSolid);
    assert!(outcome.acted().is_empty());
}

#[test]
fn structure_step_resyncs_the_layer_from_the_saved_progress() {
    // `:264-268` : l'itérateur est remis au `y` de `getProgressPos()`.
    let (mut ai, mut scene) = on_layer(QuarrierState::BuildSolid, 1);
    scene.facts.step_finished = false;
    scene.facts.progress_pos = Some(Pos::new(0, 7, 0));
    ai.tick(&mut scene);
    assert_eq!(scene.memory.layer, Some(7));
}

#[test]
fn the_solid_layer_hands_to_decoration_on_the_layer_above() {
    // `:313-315` : `DECORATE` se fait sur `current + 1`.
    let (mut ai, mut scene) = on_layer(QuarrierState::BuildSolid, 2);
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), QuarrierState::Decorate);
    assert_eq!(scene.memory.layer, Some(3));
}

#[test]
fn the_top_layer_skips_its_decoration() {
    // `:317-324` : pas de couche au-dessus, l'étape de décoration est sautée.
    let (mut ai, mut scene) = on_layer(QuarrierState::BuildSolid, 4);
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), QuarrierState::Clear);
    assert_eq!(scene.memory.layer, Some(4));
}

#[test]
fn the_decoration_hands_to_the_clear_below() {
    // `:315-316` : `CLEAR` se fait sur `current - 1`.
    let (mut ai, mut scene) = on_layer(QuarrierState::Decorate, 3);
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), QuarrierState::Clear);
    assert_eq!(scene.memory.layer, Some(2));
}

#[test]
fn the_clear_hands_back_to_solid_one_layer_down() {
    // `:294-302` : plus d'étape après `CLEAR`, on descend et on repart en `BUILD_SOLID`.
    let (mut ai, mut scene) = on_layer(QuarrierState::Clear, 2);
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), QuarrierState::BuildSolid);
    assert_eq!(scene.memory.layer, Some(1));
}

#[test]
fn the_last_layer_ends_the_career() {
    // `:294-299` : couche 0 terminée, `goToNextStage` rend faux.
    let (mut ai, mut scene) = on_layer(QuarrierState::Clear, 0);
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), QuarrierState::Complete);
}

#[test]
fn a_layer_outside_the_blueprint_is_refused() {
    // `LayerBlueprintIterator.java:228` : Java indexe `structure[layer]` et lève.
    let (mut ai, mut scene) = on_layer(QuarrierState::Clear, 5);
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), QuarrierState::Clear);
    assert_eq!(
        outcome.why_not(),
        Some(Refusal::LayerOutOfRange {
            layer: 5,
            height: 5
        })
    );
}

#[test]
fn the_bedrock_test_compares_the_cleared_y() {
    // `:304` : `result.getBlockResult().getWorldPos().getY() <= level.getMinBuildHeight()`.
    let mut facts = facts();
    facts.min_build_height = -64;
    assert!(!facts.at_bedrock());
    facts.cleared_y = Some(-64);
    assert!(facts.at_bedrock());
}

#[test]
fn no_block_to_mine_returns_to_the_saved_stage() {
    // `:553-556` puis `:590` : `return BUILDING_STEP`, avec l'étape de la progression.
    let (mut ai, mut scene) = at(
        QuarrierState::Base(WorkerState::MineBlock),
        QuarrierFacts {
            progress_stage: Some(Stage::Decorate),
            ..facts()
        },
    );
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), QuarrierState::Decorate);
}

#[test]
fn a_missing_fill_block_is_refused_before_anything_is_filled() {
    // `:596-599` : Java lèverait au `.getValue()` d'un réglage absent, mais seulement
    // si un voisin fluide demande le remplissage (`:558-566`).
    let mut facts = facts();
    facts.fill_block = None;
    facts.fluids_around = vec![Pos::new(0, 2, 3)];
    let (mut ai, mut scene) = at(QuarrierState::Base(WorkerState::MineBlock), facts);
    scene.memory.block_to_mine = Some(Pos::new(1, 2, 3));
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), QuarrierState::Base(WorkerState::MineBlock));
    assert_eq!(outcome.why_not(), Some(Refusal::NoFillBlock));
}

#[test]
fn without_a_fluid_neighbour_the_fill_block_is_not_read() {
    // `:558-566` : `FILL_BLOCK` n'est lu que dans la boucle des voisins fluides.
    let mut facts = facts();
    facts.fill_block = None;
    facts.block_to_mine_is_air = false;
    facts.at_work_site = true;
    facts.mine_done = true;
    let (mut ai, mut scene) = at(QuarrierState::Base(WorkerState::MineBlock), facts);
    scene.memory.block_to_mine = Some(Pos::new(1, 2, 3));
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.why_not(), None);
    assert_eq!(outcome.goal(), QuarrierState::BuildSolid);
}

#[test]
fn do_mining_fills_the_fluids_around_the_block_first() {
    // `:558-566` : chaque voisin fluide reçoit le bloc de remplissage.
    let mut facts = facts();
    facts.fill_block = Some(BlockKind::new("minecraft:cobblestone"));
    facts.fluids_around = vec![Pos::new(1, 2, 3), Pos::new(2, 2, 3)];
    facts.block_to_mine_is_air = false;
    facts.at_work_site = true;
    facts.mine_done = true;
    let (mut ai, mut scene) = at(QuarrierState::Base(WorkerState::MineBlock), facts);
    scene.memory.block_to_mine = Some(Pos::new(1, 2, 3));
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), QuarrierState::BuildSolid);
    assert_eq!(
        outcome.acted()[..2].to_vec(),
        vec![
            Act::FillFluid {
                pos: Pos::new(1, 2, 3),
                block: BlockKind::new("minecraft:cobblestone"),
            },
            Act::FillFluid {
                pos: Pos::new(2, 2, 3),
                block: BlockKind::new("minecraft:cobblestone"),
            },
        ]
    );
}

#[test]
fn an_air_block_returns_to_the_plan_without_mining() {
    // `:568-572` : `blockToMine = null`, retour à `BUILDING_STEP`.
    let mut facts = facts();
    facts.fill_block = Some(BlockKind::new("minecraft:cobblestone"));
    facts.block_to_mine_is_air = true;
    let (mut ai, mut scene) = at(QuarrierState::Base(WorkerState::MineBlock), facts);
    scene.memory.block_to_mine = Some(Pos::new(1, 2, 3));
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), QuarrierState::BuildSolid);
    assert_eq!(scene.memory.block_to_mine, None);
    assert!(outcome.acted().is_empty());
}

#[test]
fn mining_waits_when_the_citizen_is_not_at_the_site() {
    // `:574-577` : `walkToConstructionSite` n'a pas réussi.
    let mut facts = facts();
    facts.fill_block = Some(BlockKind::new("minecraft:cobblestone"));
    facts.at_work_site = false;
    let (mut ai, mut scene) = at(QuarrierState::Base(WorkerState::MineBlock), facts);
    scene.memory.block_to_mine = Some(Pos::new(1, 2, 3));
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), QuarrierState::Base(WorkerState::MineBlock));
    assert_eq!(outcome.why_not(), Some(Refusal::NotAtWorkSite));
}

#[test]
fn an_unfinished_mine_swings_and_stays() {
    // `:579-586` : `mineBlock` n'a pas fini, la main balance.
    let mut facts = facts();
    facts.fill_block = Some(BlockKind::new("minecraft:dirt"));
    facts.at_work_site = true;
    facts.mine_done = false;
    let (mut ai, mut scene) = at(QuarrierState::Base(WorkerState::MineBlock), facts);
    scene.memory.block_to_mine = Some(Pos::new(1, 2, 3));
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), QuarrierState::Base(WorkerState::MineBlock));
    assert_eq!(outcome.why_not(), Some(Refusal::MiningIncomplete));
    assert_eq!(outcome.acted().to_vec(), vec![Act::Swing]);
}

#[test]
fn an_ore_mined_counts_both_statistics() {
    // `:693-702` : `ORES_MINED` seulement pour un minerai, `BLOCKS_MINED` toujours.
    let mut facts = facts();
    facts.fill_block = Some(BlockKind::new("minecraft:dirt"));
    facts.at_work_site = true;
    facts.mine_done = true;
    facts.block_to_mine_is_ore = true;
    let (mut ai, mut scene) = at(QuarrierState::Base(WorkerState::MineBlock), facts);
    scene.memory.block_to_mine = Some(Pos::new(1, 2, 3));
    let outcome = ai.tick(&mut scene);
    assert_eq!(
        outcome.acted().to_vec(),
        vec![
            Act::Mined {
                pos: Pos::new(1, 2, 3),
                ore: true,
            },
            Act::IncrementStat {
                key: "ORES_MINED".to_string(),
                amount: 1,
            },
            Act::IncrementStat {
                key: "BLOCKS_MINED".to_string(),
                amount: 1,
            },
        ]
    );
}

#[test]
fn completing_marks_the_quarry_finished() {
    // `:643-646` puis `:282` : la carrière est finie, l'AI revient à `IDLE`.
    let (mut ai, mut scene) = at(QuarrierState::Complete, facts());
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), QuarrierState::Base(WorkerState::Idle));
    assert_eq!(outcome.acted().to_vec(), vec![Act::MarkQuarryFinished]);
}

#[test]
fn completing_without_a_quarry_only_returns_to_idle() {
    // `:643` : `if (quarry != null)`.
    let mut facts = facts();
    facts.quarry = None;
    // `checkIfCanceled` passerait avant ; l'action se teste seule.
    let mut scene = Scene::new(facts);
    let outcome = complete(&mut scene, QuarrierState::Complete);
    assert_eq!(outcome, Some(QuarrierState::Base(WorkerState::Idle)));
    assert!(scene.acts.is_empty());
}

#[test]
fn actions_until_dumping_is_the_level_times_128() {
    // `:515-519` et `MAX_BLOCKS_MINED` (`:69`).
    assert_eq!(actions_until_dumping(0), 0);
    assert_eq!(actions_until_dumping(1), 128);
    assert_eq!(actions_until_dumping(5), 640);
}

#[test]
fn total_amount_is_never_less_than_half_a_stack() {
    // `:601-612` : `Math.max(super[...].getCount(), getMaxStackSize() / 2)`.
    assert_eq!(total_amount(1, 64), 32);
    assert_eq!(total_amount(40, 64), 40);
    assert_eq!(total_amount(1, 16), 8);
}

#[test]
fn skip_building_only_takes_the_solid_blocks_of_the_plan() {
    // `:334-341` : non solide, décoration ou intouchable sont sautés.
    let solid = CellFacts {
        blueprint_any_solid: true,
        ..CellFacts::default()
    };
    assert!(!skip_building(&solid));
    assert!(skip_building(&CellFacts::default())); // `!isAnySolid`
    assert!(skip_building(&CellFacts {
        blueprint_any_solid: true,
        blueprint_deco_item: true,
        ..CellFacts::default()
    }));
    assert!(skip_building(&CellFacts {
        blueprint_any_solid: true,
        dont_touch: true,
        ..CellFacts::default()
    }));
}

#[test]
fn skip_clearing_keeps_the_world_block_when_it_is_already_the_planned_one() {
    // `:343-355` : même bloc, état différent (clôtures et murs) -> on ne mine pas.
    let same = CellFacts {
        world_same_block: true,
        ..CellFacts::default()
    };
    assert!(skip_clearing(&same));
}

#[test]
fn skip_clearing_keeps_fluids_bedrock_and_air() {
    // `AbstractEntityAIStructure.java:636-651`, rejoint par `:343-349`.
    for cell in [
        CellFacts {
            blueprint_fluid_substitution: true,
            ..CellFacts::default()
        },
        CellFacts {
            world_undestroyable: true,
            ..CellFacts::default()
        },
        CellFacts {
            world_bedrock: true,
            ..CellFacts::default()
        },
        CellFacts {
            world_is_air: true,
            ..CellFacts::default()
        },
        CellFacts {
            world_fluid: true,
            ..CellFacts::default()
        },
    ] {
        assert!(skip_clearing(&cell), "{cell:?}");
    }
    assert!(!skip_clearing(&CellFacts::default()));
}

#[test]
fn the_work_range_is_ten_blocks_inclusive() {
    // `:668`, `:678` : `<= 5 + 5`, pas `<`.
    let here = Pos::new(0, 0, 0);
    assert!(within_work_range(here, Pos::new(10, 0, 0)));
    assert!(!within_work_range(here, Pos::new(11, 0, 0)));
}

#[test]
fn work_at_offsets_the_progress_by_the_structure_origin() {
    // `:275-284` : `getProgressPosInWorld(progressPos)`.
    assert_eq!(
        work_at(Some(Pos::new(2, 3, 4)), Pos::new(100, 64, 200)),
        Some(Pos::new(102, 67, 204))
    );
    assert_eq!(work_at(None, Pos::new(100, 64, 200)), None);
}

#[test]
fn dump_building_prefers_the_quarry() {
    // `:251-256` : la carrière quand elle existe, la hutte sinon.
    let facts = facts();
    assert_eq!(dump_building(&facts), Pos::new(10, 64, 10));
    let hut_only = QuarrierFacts {
        miner_hut: Pos::new(8, 64, 8),
        ..QuarrierFacts::default()
    };
    assert_eq!(dump_building(&hut_only), Pos::new(8, 64, 8));
}

#[test]
fn block_drop_stats_names_item_obtained() {
    // `:201-208` : `ITEM_OBTAINED;<descriptionId>` par pile reçue.
    assert_eq!(
        block_drop_stats(&[("minecraft:cobblestone", 3), ("minecraft:coal", 1)]),
        vec![
            Act::IncrementStat {
                key: "ITEM_OBTAINED;minecraft:cobblestone".to_string(),
                amount: 3,
            },
            Act::IncrementStat {
                key: "ITEM_OBTAINED;minecraft:coal".to_string(),
                amount: 1,
            },
        ]
    );
}

#[test]
fn neighbours_are_the_six_directions() {
    // `:556-558` : `for (Direction direction : Direction.values())`.
    let at = Pos::new(0, 0, 0);
    let around = neighbours(at);
    assert_eq!(around.len(), 6);
    assert!(around.contains(&Pos::new(0, -1, 0)));
    assert!(around.contains(&Pos::new(0, 1, 0)));
    assert!(around.contains(&Pos::new(0, 0, -1)));
    assert!(around.contains(&Pos::new(0, 0, 1)));
    assert!(around.contains(&Pos::new(-1, 0, 0)));
    assert!(around.contains(&Pos::new(1, 0, 0)));
}
