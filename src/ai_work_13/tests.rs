//! Les scénarios du bétonnier : chaque règle mesurée sur
//! `EntityAIConcreteMixer.java` a son test, sans monde et sans API de mod.

use crate::ai::Pos;
use crate::ai::facts::{Block, DumpSlot, WorldFacts};
use crate::ai_build::crafter::CraftState;

use super::*;

/// La poudre que les scénarios manipulent, et le béton durci qu'elle devient.
const POWDER_BLOCK: BlockKind = BlockKind::new("minecraft:white_concrete_powder");
const CONCRETE_BLOCK: BlockKind = BlockKind::new("minecraft:white_concrete");

/// Une position de travail quelconque.
fn at(x: i32) -> Pos {
    Pos::new(x, 64, 0)
}

/// Une scène à l'état `state`, avec `facts` déjà en place.
fn scene_at(state: ConcreteState, facts: ConcreteFacts) -> (ConcreteAi, Scene) {
    let mut ai = ConcreteAi::new();
    ai.machine.set_state(state);
    let scene = ai.scene_with(facts);
    (ai, scene)
}

#[test]
fn a_powder_in_the_inventory_places_a_block() {
    // `EntityAIConcreteMixer.java:89-93` : la pile est lue, une unité retirée, le bloc
    // posé seulement quand le retrait est accepté.
    let mut facts = ConcreteFacts::default();
    facts.block_to_place = Some(at(1));
    facts.first_powder_slot = Some(3);
    facts.slot_block = POWDER_BLOCK;
    facts.powder_reduced = true;
    let (mut ai, mut scene) = scene_at(ConcreteState::Placing, facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), ConcreteState::Placing); // `:96`
    assert_eq!(
        outcome.acted(),
        [ConcreteAct::PlacedPowder {
            pos: at(1),
            slot: 3,
            block: POWDER_BLOCK,
        }]
    );
}

#[test]
fn the_slot_of_the_recipe_wins_over_any_powder() {
    // `:145-152` : avec une requête et une recette, `getSlotWithPowder` cherche la
    // poudre de la recette ; `:156` n'est le repli que sans recette.
    let mut facts = ConcreteFacts::default();
    facts.craft.has_request = true;
    facts.craft.has_recipe = true;
    facts.recipe_input = Some(HeldItem::powder());
    facts.recipe_powder_slot = Some(7);
    facts.first_powder_slot = Some(2);
    assert_eq!(get_slot_with_powder(&facts), Some(7));
}

#[test]
fn a_recipe_whose_input_is_not_powder_yields_no_slot() {
    // `:148-152` : l'entrée n'est pas `CONCRETE`, Java rend `-1` sans regarder
    // l'inventaire — même si une poudre y traîne.
    let mut facts = ConcreteFacts::default();
    facts.craft.has_request = true;
    facts.craft.has_recipe = true;
    facts.recipe_input = Some(HeldItem::block());
    facts.recipe_powder_slot = Some(7);
    facts.first_powder_slot = Some(2);
    assert_eq!(get_slot_with_powder(&facts), None);
}

#[test]
fn no_powder_but_the_building_has_some_asks_for_materials() {
    // `:73-78` : `slot == -1`, la hutte en a, `needsCurrently` et
    // `GATHERING_REQUIRED_MATERIALS`.
    let mut facts = ConcreteFacts::default();
    facts.block_to_place = Some(at(1));
    facts.powder_in_building = 5;
    let (mut ai, mut scene) = scene_at(ConcreteState::Placing, facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(
        outcome.goal(),
        ConcreteState::Base(CraftState::GatheringRequiredMaterials)
    );
    assert_eq!(outcome.acted(), [ConcreteAct::NeedsPowder { count: 64 }]);
    assert_eq!(scene.memory.need, Some(64));
}

#[test]
fn no_powder_anywhere_goes_back_to_start_working() {
    // `:73`, `:81` : ni dans les poches ni dans la hutte, la table générale reprend.
    let mut facts = ConcreteFacts::default();
    facts.block_to_place = Some(at(1));
    let (mut ai, mut scene) = scene_at(ConcreteState::Placing, facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(
        outcome.goal(),
        ConcreteState::Base(CraftState::StartWorking)
    );
    assert_eq!(outcome.why_not(), Some(Refusal::NoPowder));
}

#[test]
fn no_block_to_place_goes_back_to_start_working() {
    // `:66-70` : `building.getBlockToPlace() == null`.
    let mut facts = ConcreteFacts::default();
    facts.block_to_place = None;
    let (mut ai, mut scene) = scene_at(ConcreteState::Placing, facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(
        outcome.goal(),
        ConcreteState::Base(CraftState::StartWorking)
    );
    assert_eq!(outcome.why_not(), Some(Refusal::NoBlockToPlace));
}

#[test]
fn walking_keeps_the_placing_state() {
    // `:84-87` : `!walkToWorkPos(pos)` rend `getState()` et n'écrit rien.
    let mut facts = ConcreteFacts::default();
    facts.block_to_place = Some(at(1));
    facts.first_powder_slot = Some(0);
    facts.at_work_pos = false;
    let (mut ai, mut scene) = scene_at(ConcreteState::Placing, facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), ConcreteState::Placing);
    assert_eq!(outcome.why_not(), Some(Refusal::Walking));
    assert!(outcome.acted().is_empty());
    assert_eq!(scene.memory.walk_to, Some(at(1)));
}

#[test]
fn a_block_to_mine_harvests_and_increments_the_counter() {
    // `:118-126` : le bloc miné est compté, livré quand il est la sortie de la
    // recette, et le compteur avance d'une unité.
    let mut facts = ConcreteFacts::default();
    facts.block_to_mine = Some(at(2));
    facts.block_to_mine_after = None;
    facts.mine_succeeded = true;
    facts.mined_block = Some(CONCRETE_BLOCK);
    facts.craft.has_request = true;
    facts.craft.has_recipe = true;
    facts.craft.craft_counter = 2;
    facts.craft.max_crafting_count = 5;
    facts.primary_output = Some(CONCRETE_BLOCK);
    let (mut ai, mut scene) = scene_at(ConcreteState::Harvesting, facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), ConcreteState::Harvesting); // `:134`
    assert_eq!(
        outcome.acted(),
        [
            ConcreteAct::MinedBlock { pos: at(2) },
            ConcreteAct::CountedCrafted {
                block: CONCRETE_BLOCK
            },
            ConcreteAct::Delivered {
                block: CONCRETE_BLOCK
            },
            ConcreteAct::CraftCounterIncremented { to: 3 },
        ]
    );
}

#[test]
fn the_counter_at_max_and_no_block_left_finalizes() {
    // `:127-130` : compteur au maximum **et** la seconde lecture de
    // `building.getBlockToMine()` est `null` → `finalizeCraftingTask()`.
    let mut facts = ConcreteFacts::default();
    facts.block_to_mine = Some(at(2));
    facts.block_to_mine_after = None;
    facts.mine_succeeded = true;
    facts.mined_block = Some(CONCRETE_BLOCK);
    facts.craft.has_request = true;
    facts.craft.has_recipe = true;
    facts.craft.craft_counter = 4;
    facts.craft.max_crafting_count = 5;
    facts.primary_output = Some(CONCRETE_BLOCK);
    let (mut ai, mut scene) = scene_at(ConcreteState::Harvesting, facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(
        outcome.goal(),
        ConcreteState::Base(CraftState::InventoryFull)
    );
    assert!(
        outcome
            .acted()
            .contains(&ConcreteAct::CraftCounterIncremented { to: 5 })
    );
    assert!(outcome.acted().contains(&ConcreteAct::Finalized));
}

#[test]
fn the_counter_at_max_but_a_block_left_does_not_finalize() {
    // `:127` : le second `building.getBlockToMine()` n'est pas `null`, la tâche
    // continue — c'est la lecture d'après le minage qui décide.
    let mut facts = ConcreteFacts::default();
    facts.block_to_mine = Some(at(2));
    facts.block_to_mine_after = Some(at(3));
    facts.mine_succeeded = true;
    facts.mined_block = Some(CONCRETE_BLOCK);
    facts.craft.has_request = true;
    facts.craft.has_recipe = true;
    facts.craft.craft_counter = 4;
    facts.craft.max_crafting_count = 5;
    facts.primary_output = Some(CONCRETE_BLOCK);
    let (mut ai, mut scene) = scene_at(ConcreteState::Harvesting, facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), ConcreteState::Harvesting);
    assert!(!outcome.acted().contains(&ConcreteAct::Finalized));
}

#[test]
fn no_block_to_mine_resets_actions_and_goes_to_start_working() {
    // `:106-111` : `resetActionsDone()` puis `START_WORKING`.
    let mut facts = ConcreteFacts::default();
    facts.block_to_mine = None;
    let (mut ai, mut scene) = scene_at(ConcreteState::Harvesting, facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(
        outcome.goal(),
        ConcreteState::Base(CraftState::StartWorking)
    );
    assert_eq!(outcome.acted(), [ConcreteAct::ResetActionsDone]);
    assert_eq!(outcome.why_not(), Some(Refusal::NoBlockToMine));
}

#[test]
fn a_harvest_that_misses_does_not_count() {
    // `:119` : `mineBlock` a rendu faux, aucune statistique ni livraison.
    let mut facts = ConcreteFacts::default();
    facts.block_to_mine = Some(at(2));
    facts.mine_succeeded = false;
    facts.mined_block = Some(CONCRETE_BLOCK);
    let (mut ai, mut scene) = scene_at(ConcreteState::Harvesting, facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), ConcreteState::Harvesting);
    assert!(outcome.acted().is_empty());
    assert_eq!(outcome.why_not(), Some(Refusal::NotMined));
}

#[test]
fn a_recipe_output_that_is_not_a_powder_goes_to_the_mixing() {
    // `:173-179` : la sortie n'est pas une poudre, `performMixingWork()` ; sans bloc
    // à miner, `:201` rend `CONCRETE_MIXER_PLACING`.
    let mut facts = ConcreteFacts::default();
    facts.craft.has_recipe = true;
    facts.recipe_output = HeldItem::block();
    facts.block_to_mine = None;
    let (mut ai, mut scene) = scene_at(ConcreteState::Base(CraftState::Craft), facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), ConcreteState::Placing);
}

#[test]
fn a_recipe_output_that_is_not_a_powder_with_a_block_to_mine_harvests() {
    // `:193-198` : un bloc à miner passe avant la pose.
    let mut facts = ConcreteFacts::default();
    facts.craft.has_recipe = true;
    facts.recipe_output = HeldItem::block();
    facts.block_to_mine = Some(at(2));
    let (mut ai, mut scene) = scene_at(ConcreteState::Base(CraftState::Craft), facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), ConcreteState::Harvesting);
}

#[test]
fn a_powder_recipe_output_goes_back_to_the_parent_craft() {
    // `:174-176` : une sortie de poudre suit `super.executeCraftingAction`, donc la
    // règle déjà portée par `crate::ai_build::crafter::execute` — ici `Again`
    // (`AbstractEntityAICrafting.java:634`), qui rend l'état au parent.
    let mut facts = ConcreteFacts::default();
    facts.craft.has_recipe = true;
    facts.craft.craft_counter = 0;
    facts.craft.max_crafting_count = 3;
    facts.recipe_output = HeldItem::powder();
    let (mut ai, mut scene) = scene_at(ConcreteState::Base(CraftState::Craft), facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), ConcreteState::Base(CraftState::GetRecipe));
}

#[test]
fn a_missing_recipe_goes_back_to_start_working() {
    // `:169-172` : `currentRecipeStorage == null`.
    let facts = ConcreteFacts::default();
    let (mut ai, mut scene) = scene_at(ConcreteState::Base(CraftState::Craft), facts);
    let outcome = ai.tick(&mut scene);
    assert_eq!(
        outcome.goal(),
        ConcreteState::Base(CraftState::StartWorking)
    );
    assert_eq!(outcome.why_not(), Some(Refusal::NoRecipe));
}

#[test]
fn the_two_target_constants_carry_their_source() {
    // `:44-51` : le constructeur enregistre exactement ces deux `AITarget`.
    assert_eq!(PLACING_TARGET.state, ConcreteState::Placing);
    assert_eq!(PLACING_TARGET.rule, "placePowder");
    assert_eq!(PLACING_TARGET.java, "EntityAIConcreteMixer.java:48");
    assert_eq!(PLACING_TARGET.tick_rate, TICKS_SECOND);
    assert_eq!(HARVESTING_TARGET.state, ConcreteState::Harvesting);
    assert_eq!(HARVESTING_TARGET.rule, "harvestConcrete");
    assert_eq!(HARVESTING_TARGET.java, "EntityAIConcreteMixer.java:49");
    assert_eq!(HARVESTING_TARGET.tick_rate, TICKS_SECOND);
    assert_eq!(TICKS_SECOND, 20);
}

#[test]
fn the_machine_starts_at_craft_and_registers_three_own_rules_plus_six_handovers() {
    // `ai()` : entrée `CRAFT`, puis `:48`, `:49` et les six états traversés.
    let ai = ConcreteAi::new();
    assert_eq!(ai.state(), ConcreteState::Base(CraftState::Craft));
    assert_eq!(ai.machine().transitions().len(), 3 + TRAVERSED.len());
    assert_eq!(TRAVERSED.len(), 6);
    for state in TRAVERSED {
        assert!(
            ai.machine().can_leave(ConcreteState::Base(state)),
            "{state:?}"
        );
    }
    for state in ConcreteState::OWN {
        assert!(ai.machine().can_leave(state), "{state}");
    }
    assert!(
        ai.machine()
            .can_leave(ConcreteState::Base(CraftState::Craft))
    );
}

#[test]
fn the_parent_answer_hands_the_machine_back() {
    // La reprise : un état traversé attend `Scene::parent_answer`, puis y va.
    let (mut ai, mut scene) = scene_at(
        ConcreteState::Base(CraftState::StartWorking),
        ConcreteFacts::default(),
    );
    assert_eq!(
        ai.tick(&mut scene).goal(),
        ConcreteState::Base(CraftState::StartWorking)
    );
    scene.parent_said(CraftState::Craft);
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), ConcreteState::Base(CraftState::Craft));
    assert_eq!(scene.parent_answer, None);
}

#[test]
fn actions_done_until_dumping_is_the_max_in_harvesting() {
    // `:183-186` : en récolte, `building.getMaxConcretePlaced()` ; ailleurs, la valeur
    // du parent (`AbstractEntityAICrafting.java:724-727`).
    let mut facts = ConcreteFacts::default();
    facts.max_concrete_placed = 7;
    assert_eq!(
        actions_done_until_dumping(ConcreteState::Harvesting, &facts),
        7
    );
    assert_eq!(
        actions_done_until_dumping(ConcreteState::Base(CraftState::Craft), &facts),
        PARENT_ACTIONS_DONE_UNTIL_DUMPING
    );
    assert_eq!(PARENT_ACTIONS_DONE_UNTIL_DUMPING, 1);
}

#[test]
fn the_powder_predicate_needs_a_block_item_of_concrete_powder() {
    // `:34-37` : vide, non-bloc, bloc non-poudre — trois refus.
    assert!(!is_concrete(&HeldItem::empty()));
    assert!(!is_concrete(&HeldItem::item()));
    assert!(!is_concrete(&HeldItem::block()));
    assert!(is_concrete(&HeldItem::powder()));
}

#[test]
fn scene_from_world_reads_the_world_facts_it_carries() {
    // `walkToBuilding` inclusif (`BUILDING_REACH_DIST` = 4) : à 4 blocs de la
    // hutte, le citoyen est arrivé ; `getCraftSpeedSkill()` vaut la primaire
    // (`Stamina`, `employment.rs:353`), pas la secondaire (`Dexterity`).
    let stamina = crate::entity::data::Skills::index(crate::jobs::Skill::Stamina);
    let dexterity = crate::entity::data::Skills::index(crate::jobs::Skill::Dexterity);
    let mut world = WorldFacts::new();
    world.building.exists = false;
    world.building.position = at(10);
    world.worker.at = Pos::new(14, 64, 0);
    world.worker.navigation_done = false;
    world.inventory.actions_done = 3;
    world.worker.skill_levels[stamina] = 42;
    world.worker.skill_levels[dexterity] = 7;
    let scene = ConcreteAi::new().scene_from_world(&world);
    assert!(!scene.facts.craft.building_exists);
    assert!(scene.facts.craft.at_building);
    assert!(!scene.facts.craft.navigation_done);
    assert_eq!(scene.facts.craft.actions_done, 3);
    assert_eq!(scene.facts.craft.craft_speed_level, 42);
}

#[test]
fn scene_from_world_measures_arrival_and_clamps_the_skill() {
    // Diagonal (3,3) = 4.24 > 4 : pas arrivé. Le niveau est borné à `0..=99`
    // (`MAX_CITIZEN_LEVEL`), comme chez les voisins (`ai_work_04`).
    let stamina = crate::entity::data::Skills::index(crate::jobs::Skill::Stamina);
    let mut world = WorldFacts::new();
    world.worker.at = Pos::new(3, 64, 3);
    world.worker.skill_levels[stamina] = 250;
    assert_eq!(
        ConcreteFacts::from_world(&world).craft.craft_speed_level,
        99
    );
    world.worker.skill_levels[stamina] = -2;
    let facts = ConcreteFacts::from_world(&world);
    assert!(!facts.craft.at_building);
    assert_eq!(facts.craft.craft_speed_level, 0);
}

#[test]
fn scene_from_world_invents_no_water_recipe_or_powder_fact() {
    // Rien dans `WorldFacts` ne nomme une position d'eau de la hutte, une
    // recette ni le contenu d'une pile : même un bloc d'eau déclaré et un
    // emplacement plein dans `dump` ne créent ni `block_to_place` (Java :
    // `BuildingConcreteMixer.java:193`, depuis `waterPos`) ni emplacement de
    // poudre. Le reste reste au défaut, nommé dans `.bureau/questions.md`.
    let mut world = WorldFacts::new();
    world.blocks.set(at(2), Block::Water);
    world.inventory.dump.push(DumpSlot {
        index: 0,
        count: 64,
        wanted: 64,
    });
    let facts = ConcreteFacts::from_world(&world);
    assert_eq!(facts.block_to_place, None);
    assert_eq!(facts.block_to_mine, None);
    assert_eq!(facts.block_to_mine_after, None);
    assert_eq!(facts.max_concrete_placed, 0);
    assert_eq!(facts.powder_in_building, 0);
    assert_eq!(facts.first_powder_slot, None);
    assert_eq!(facts.recipe_powder_slot, None);
    assert_eq!(facts.recipe_input, None);
    assert_eq!(facts.slot_block, BlockKind::default());
    assert!(!facts.powder_reduced);
    assert_eq!(facts.primary_output, None);
    assert_eq!(facts.mined_block, None);
    assert!(!facts.mine_succeeded);
    assert!(!facts.craft.has_recipe);
    assert!(!facts.craft.has_request);
    assert!(facts.at_work_pos);
}

#[test]
fn a_world_scene_ticks_and_carries_the_extracted_level() {
    // Le site de tick de `JobAi` passe par `scene_from_world` : sans recette
    // (fait que le monde ne porte pas), `executeCraftingAction` rend
    // `START_WORKING` (`:169-172`), et le niveau extrait survit dans la scène
    // tiquée. Une fois la recette déposée par l'appelant, la même scène prend
    // la branche mélange (`:173-179`, `:195-198`).
    let stamina = crate::entity::data::Skills::index(crate::jobs::Skill::Stamina);
    let mut world = WorldFacts::new();
    world.worker.skill_levels[stamina] = 20;
    let mut ai = ConcreteAi::new();
    let mut scene = ai.scene_from_world(&world);
    let outcome = ai.tick(&mut scene);
    assert_eq!(
        outcome.goal(),
        ConcreteState::Base(CraftState::StartWorking)
    );
    assert_eq!(outcome.why_not(), Some(Refusal::NoRecipe));
    assert_eq!(scene.facts.craft.craft_speed_level, 20);

    let mut ai = ConcreteAi::new();
    let mut scene = ai.scene_from_world(&world);
    scene.facts.craft.has_recipe = true;
    scene.facts.recipe_output = HeldItem::block();
    scene.facts.block_to_mine = Some(at(2));
    let outcome = ai.tick(&mut scene);
    assert_eq!(outcome.goal(), ConcreteState::Harvesting);
    assert_eq!(scene.facts.craft.craft_speed_level, 20);
}
