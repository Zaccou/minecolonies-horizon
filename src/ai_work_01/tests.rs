//! Les scénarios de bout en bout : une suite de faits, un tick à la fois, et la suite
//! d'états que Java produirait sur la même scène.
//!
//! Les décisions sont testées une par une dans [`super::brewing`], [`super::furnace`]
//! et [`super::harvest`]. Ce fichier vérifie ce que ces tests ne peuvent pas voir : que
//! la machine **enchaîne** ces décisions dans l'ordre de Java, sans tomber dans le
//! piège de `BasicStateMachine.java:220-228` (un état que personne ne sait quitter) et
//! sans qu'une cible prenne le dessus sur une autre.

use crate::ai_build::crafter::{CraftFacts, CraftState, Input};
use crate::ai_work_01::facts::{
    Above, AlchemistFacts, BakerFacts, Furnace, NeedKey, Soil, Stack, Stand, TradeFacts,
};
use crate::ai_work_01::state::{Scene, craft_state};
use crate::ai_work_01::{
    FUEL_SLOT, Trade, WorkAi, WorkState, brewing_acceleration_ticks, furnace_acceleration_ticks,
    max_usable_furnaces, max_usable_stands,
};
use crate::jobs::Skill;

/// Les buts successifs d'une scène, doublons consécutifs retirés : la suite qu'un
/// journal d'états de Java montrerait.
fn trace(ai: &mut WorkAi, scene: &mut Scene, ticks: usize) -> Vec<WorkState> {
    let mut states: Vec<WorkState> = Vec::new();
    for _ in 0..ticks {
        let outcome = ai.tick(scene);
        if states.last() != Some(&outcome.goal()) {
            states.push(outcome.goal());
        }
        assert!(
            ai.machine().missing().is_none(),
            "un état sans sortie a été atteint : {:?}",
            ai.machine().missing()
        );
    }
    states
}

fn busy() -> CraftFacts {
    CraftFacts {
        task_queue: 1,
        current_task: true,
        ..CraftFacts::default()
    }
}

/// Une feuille de compétences à zéro, dans l'ordre de `Skill::ALL`, avec les
/// niveaux donnés posés à l'index de `Skills::index`.
fn sheet(skills: &[(Skill, i32)]) -> [i32; 11] {
    let mut levels = [0; 11];
    for &(skill, level) in skills {
        levels[crate::entity::data::Skills::index(skill)] = level;
    }
    levels
}

/// `EntityAIWorkAlchemist.java:310-322` : sans tâche, l'alchimiste quitte `IDLE` (son
/// `hasWorkToDo` rend toujours vrai, `:1117-1121`), passe par `START_WORKING`, et le
/// tirage de `:314` l'envoie à la verrue.
#[test]
fn the_alchemist_walks_idle_to_the_wart_field() {
    let mut ai = WorkAi::new(Trade::Alchemist);
    let facts = AlchemistFacts {
        nether_wart_roll: 0, // `:314` : `<= 1`, donc la verrue
        mistletoe_roll: 5,
        soil: vec![Soil {
            at: crate::ai::Pos::new(4, 60, 4),
            loaded: true,
            soul_sand: true,
            above: Above::NetherWart { age: 3 },
        }],
        ..AlchemistFacts::default()
    };
    let mut scene = Scene::new(CraftFacts::default(), TradeFacts::Alchemist(facts));
    let mut states: Vec<WorkState> = vec![ai.state()];
    let mut ticks = 0;
    while ai.state() != WorkState::HarvestNetherWart && ticks < 40 {
        let outcome = ai.tick(&mut scene);
        assert!(ai.machine().missing().is_none());
        if states.last() != Some(&outcome.goal()) {
            states.push(outcome.goal());
        }
        ticks += 1;
    }
    assert_eq!(ai.state(), WorkState::HarvestNetherWart);
    assert_eq!(
        states,
        vec![
            craft_state(CraftState::Idle),
            craft_state(CraftState::StartWorking),
            WorkState::HarvestNetherWart,
        ]
    );
    // Le tick suivant choisit la terre et en fait la cible de marche (`:150`).
    ai.tick(&mut scene);
    assert_eq!(scene.memory.walk_to, Some(crate::ai::Pos::new(4, 60, 4)));
}

/// `AbstractEntityAIRequestSmelter.java:427-503` : une recette de four, tout en main,
/// et le boulanger finit sur `FILL_UP_FURNACES` — sans jamais passer par `CRAFT` pour
/// la frapper.
#[test]
fn the_baker_walks_idle_to_the_furnaces() {
    let mut ai = WorkAi::new(Trade::Baker);
    let mut facts = BakerFacts {
        furnace_recipe: true,
        allowed_fuels: 1,
        furnaces: vec![Furnace::new(crate::ai::Pos::new(2, 64, 2))],
        ..BakerFacts::default()
    };
    facts.furnaces[0].slots[FUEL_SLOT] = Some(Stack::new(NeedKey::plain("minecraft:coal"), 8));
    let base = CraftFacts {
        has_recipe: true,
        has_request: true,
        progress: 30, // `work_time::craft_hits(0)`, donc le premier `CRAFT` exécute
        max_crafting_count: 8,
        request_count: 8,
        inputs: vec![Input::item(1, 0, 8)],
        ..busy()
    };
    let mut scene = Scene::new(base, TradeFacts::Baker(facts));
    let states = trace(&mut ai, &mut scene, 60);
    let head: Vec<WorkState> = states
        .iter()
        .copied()
        .take_while(|state| *state != WorkState::FillUpFurnaces)
        .collect();
    // `AbstractEntityAICrafting.java:311-314` : la recette **et** la requête sont
    // déjà en main, donc `getNextCraftingState` rend `QUERY_ITEMS` sans repasser par
    // `GET_RECIPE` — la recette ne se relit que quand `currentRequest` manque.
    assert_eq!(
        head,
        vec![
            craft_state(CraftState::Idle),
            craft_state(CraftState::StartWorking),
            craft_state(CraftState::QueryItems),
            craft_state(CraftState::Craft),
        ]
    );
    assert!(states.contains(&WorkState::FillUpFurnaces));
    assert_eq!(
        scene.memory.furnace_pos,
        Some(crate::ai::Pos::new(2, 64, 2))
    );
}

/// `EntityAIWorkAlchemist.java:395-435` puis `:733-794` : un alambic fini se vide, la
/// demande se termine, et le vidage de l'inventaire prend la main.
#[test]
fn the_alchemist_empties_a_finished_stand_then_dumps() {
    let mut ai = WorkAi::new(Trade::Alchemist);
    let mut facts = AlchemistFacts {
        brewing_recipe: true,
        ..AlchemistFacts::default()
    };
    let mut stand = crate::ai_work_01::facts::Stand::new(crate::ai::Pos::new(1, 64, 1));
    stand.slots[0] = Some(Stack::new(facts.output.clone(), 1));
    facts.stands.push(stand);
    let base = CraftFacts {
        task_queue: 1,
        current_task: true,
        request_count: 1,
        output_count: 1,
        max_crafting_count: 1,
        ..CraftFacts::default()
    };
    let mut scene = Scene::new(base, TradeFacts::Alchemist(facts));
    let states = trace(&mut ai, &mut scene, 60);
    let head: Vec<WorkState> = states.iter().copied().take(4).collect();
    assert_eq!(
        head,
        vec![
            craft_state(CraftState::Idle),
            craft_state(CraftState::StartWorking),
            craft_state(CraftState::GetRecipe),
            WorkState::RetrieveBrewed,
        ]
    );
    assert!(states.contains(&craft_state(CraftState::InventoryFull)));
    // `:776-777` comptent les pas servis, puis `:785` appelle `resetValues()` avant de
    // rendre `INVENTORY_FULL` : `:670-676` remet `craftCounter` à zéro. Le compteur ne
    // survit donc **pas** à la fin de la demande, et cette scène le prouve — l'ancienne
    // attente (`craft_counter >= 1`) était fausse au regard de `:785`.
    assert_eq!(
        scene.base.craft_counter, 0,
        "`resetValues()` en `:785` : la mesure qui compte est la trace, pas le compteur"
    );
}

/// `EntityAIWorkBlacksmith.java:1-33` : le forgeron n'a que la table commune. Sans
/// tâche il tourne entre `IDLE` et `START_WORKING` — et son `idle` de `:165` le tient.
#[test]
fn the_blacksmith_stays_on_the_shared_path() {
    let mut ai = WorkAi::new(Trade::Blacksmith);
    assert_eq!(ai.trade().own_states().len(), 0);
    let mut scene = Scene::new(CraftFacts::default(), TradeFacts::Blacksmith);
    let states = trace(&mut ai, &mut scene, 20);
    for state in &states {
        assert!(
            state.craft().is_some(),
            "un forgeron n'entre jamais dans un état de métier : {:?}",
            state
        );
    }
    assert_eq!(ai.state(), craft_state(CraftState::Idle));
}

/// `AbstractEntityAIBasic.java:226` et `:242` : les deux retours de la classe de base
/// se relisent toutes les **20** ticks, pas toutes les 5.
///
/// La cadence d'une transition est celle de la **cible** qui exécute l'action, pas celle
/// de la valeur qu'elle rend : `dumpInventory` et `getNeededItem` sont des
/// `new AITarget(..., 20)` et `new AITarget(..., TICKS_SECOND)`, alors que
/// `afterDump()` (`:1213-1222`) et `getStateAfterPickUp()` (`AIC:436-439`) ne portent
/// aucun nombre. Le port lisait `STANDARD_DELAY` (5) aux deux endroits.
#[test]
fn the_two_base_handovers_tick_every_twenty_ticks() {
    for trade in Trade::ALL {
        let ai = WorkAi::new(trade);
        let rates: Vec<(&str, u32)> = ai
            .machine()
            .transitions()
            .iter()
            .filter(|transition| matches!(transition.rule, "afterDump" | "getStateAfterPickUp"))
            .map(|transition| (transition.rule, transition.tick_rate))
            .collect();
        assert_eq!(
            rates,
            vec![("afterDump", 20), ("getStateAfterPickUp", 20)],
            "{}",
            trade
        );
    }
}

/// Les trois métiers répondent à la même question « qui es-tu » avec leur hutte, et
/// chacun a sa propre table : aucun ne partage les états d'un autre.
#[test]
fn the_three_trades_have_distinct_tables_and_huts() {
    let mut seen: Vec<&'static str> = Vec::new();
    for trade in Trade::ALL {
        assert!(!seen.contains(&trade.building()));
        seen.push(trade.building());
        let ai = WorkAi::new(trade);
        for state in trade.own_states() {
            assert!(ai.machine().can_leave(*state), "{}", state.java());
        }
        // Les sept états communs sont dans les trois tables.
        for shared in [
            CraftState::Idle,
            CraftState::StartWorking,
            CraftState::QueryItems,
            CraftState::GetRecipe,
            CraftState::Craft,
        ] {
            assert!(ai.machine().can_leave(craft_state(shared)), "{}", trade);
        }
    }
    assert_eq!(Trade::Blacksmith.own_states().len(), 0);
}

/// Garde `EntityAIWorkAlchemist.java:473` : `(secondaire / 10) * 2`.
/// Avec Mana 99, `brewing_acceleration_ticks` rend 18, contre 0 à zéro.
#[test]
fn the_alchemist_secondary_skill_drives_brewing_acceleration() {
    let ai = WorkAi::new(Trade::Alchemist);
    assert_eq!(brewing_acceleration_ticks(0), 0);
    let scene = ai.scene_with_levels(&sheet(&[(Skill::Mana, 99)]));
    let facts = scene.alchemist().expect("un alchimiste");
    assert_eq!(facts.primary_skill, 0);
    assert_eq!(facts.secondary_skill, 99);
    assert_eq!(brewing_acceleration_ticks(facts.secondary_skill), 18);
}

/// Garde `EntityAIWorkAlchemist.java:644` : `primaire / 10 + 1`, borné par
/// `stands.len()`. Dexterité 50 donne un plafond de 6, ramené à 2 quand la
/// hutte n'a que deux alambics.
#[test]
fn the_alchemist_primary_skill_caps_usable_stands() {
    let ai = WorkAi::new(Trade::Alchemist);
    let mut scene = ai.scene_with_levels(&sheet(&[(Skill::Dexterity, 50)]));
    let TradeFacts::Alchemist(facts) = &mut scene.job else {
        panic!("un alchimiste");
    };
    assert_eq!(facts.primary_skill, 50);
    for index in 0..8 {
        facts
            .stands
            .push(Stand::new(crate::ai::Pos::new(index, 64, 0)));
    }
    assert_eq!(max_usable_stands(facts), 6);
    facts.stands.truncate(2);
    assert_eq!(max_usable_stands(facts), 2);
}

/// Garde `AbstractEntityAIRequestSmelter.java:122` (`(secondaire / 10) * 2`)
/// et `:673-692` (`primaire / 10 + 1` borné par les fours alimentés) :
/// Connaissance 50 et Dexterité 99 donnent un plafond de 6 fours et 18 ticks.
#[test]
fn the_baker_skills_drive_furnace_acceleration_and_ceiling() {
    let ai = WorkAi::new(Trade::Baker);
    let mut scene = ai.scene_with_levels(&sheet(&[
        (Skill::Knowledge, 50),
        (Skill::Dexterity, 99),
    ]));
    let TradeFacts::Baker(facts) = &mut scene.job else {
        panic!("un boulanger");
    };
    assert_eq!(facts.primary_skill, 50);
    assert_eq!(facts.secondary_skill, 99);
    assert_eq!(furnace_acceleration_ticks(facts.secondary_skill), 18);
    for index in 0..6 {
        let mut furnace = Furnace::new(crate::ai::Pos::new(index, 64, 0));
        furnace.slots[FUEL_SLOT] = Some(Stack::new(NeedKey::plain("minecraft:coal"), 8));
        facts.furnaces.push(furnace);
    }
    assert_eq!(max_usable_furnaces(facts), 6);
}

/// Garde la non-régression de `scene()` : une feuille entièrement à zéro
/// rend la scène d'aujourd'hui, y compris pour le boulanger, dont la
/// compétence reste alors à zéro (accélération 0, aucun four utilisable).
#[test]
fn a_zero_sheet_is_the_scene_of_today() {
    for trade in Trade::ALL {
        let ai = WorkAi::new(trade);
        assert_eq!(ai.scene_with_levels(&[0; 11]), ai.scene(), "{}", trade);
    }
    let ai = WorkAi::new(Trade::Baker);
    let scene = ai.scene_with_levels(&[0; 11]);
    let facts = scene.baker().expect("un boulanger");
    assert_eq!((facts.primary_skill, facts.secondary_skill), (0, 0));
    assert_eq!(furnace_acceleration_ticks(facts.secondary_skill), 0);
    assert_eq!(max_usable_furnaces(facts), 0);
}

/// Garde le bornage `0..=99` avant conversion en `u8` : un négatif devient 0,
/// 150 et 260 deviennent 99 (jamais 4 par troncature), et aucun `Refusal`
/// n'est posé. Les formules gardées sont celles des tests ci-dessus :
/// `(secondaire / 10) * 2` (`EntityAIWorkAlchemist.java:473`) et
/// `primaire / 10 + 1` (`EntityAIWorkAlchemist.java:644`).
#[test]
fn out_of_range_levels_are_clamped_without_refusal() {
    let ai = WorkAi::new(Trade::Alchemist);
    let scene =
        ai.scene_with_levels(&sheet(&[(Skill::Dexterity, -5), (Skill::Mana, 150)]));
    assert!(scene.refusal.is_none());
    let facts = scene.alchemist().expect("un alchimiste");
    assert_eq!(facts.primary_skill, 0);
    assert_eq!(facts.secondary_skill, 99);
    assert_eq!(brewing_acceleration_ticks(facts.secondary_skill), 18);
    assert_eq!(usize::from(facts.primary_skill) / 10 + 1, 1);

    let scene = ai.scene_with_levels(&sheet(&[(Skill::Mana, 260)]));
    assert!(scene.refusal.is_none());
    let facts = scene.alchemist().expect("un alchimiste");
    assert_eq!(facts.secondary_skill, 99);

    let ai = WorkAi::new(Trade::Baker);
    let scene =
        ai.scene_with_levels(&sheet(&[(Skill::Knowledge, 150), (Skill::Dexterity, -1)]));
    assert!(scene.refusal.is_none());
    let facts = scene.baker().expect("un boulanger");
    assert_eq!((facts.primary_skill, facts.secondary_skill), (99, 0));
    assert_eq!(furnace_acceleration_ticks(facts.secondary_skill), 0);
}
