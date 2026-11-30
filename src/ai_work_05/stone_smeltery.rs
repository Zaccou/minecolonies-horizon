//! La pierre taillée : la table de l'atelier soudée aux sept cibles de four.
//!
//! Référence Java : `crafting/EntityAIWorkStoneSmeltery.java` (27 lignes, un
//! constructeur qui relaie et `getExpectedBuildingClass()`, `:22-26`),
//! `crafting/AbstractEntityAIRequestSmelter.java:71-82` (les sept cibles de four) et
//! `crafting/AbstractEntityAICrafting.java:160-170` (les six cibles d'atelier,
//! héritées par la chaîne de constructeurs).
//!
//! ## Ce que ce fichier ajoute, et ce qu'il ne réécrit pas
//!
//! `EntityAIWorkStoneSmeltery` ne déclare **aucune** cible : son corps ne contient
//! que le constructeur qui appelle `super(jobStoneSmeltery)` et
//! `getExpectedBuildingClass()`. Sa table est donc exactement celle du
//! `AbstractEntityAIRequestSmelter`, et celle-ci est la réunion de deux moitiés déjà
//! portées :
//!
//! | Moitié | Java | Port | Cibles |
//! | --- | --- | --- | ---: |
//! | atelier | `AbstractEntityAICrafting.java:160-170` | [`state::register_base`] | 6 |
//! | four | `AbstractEntityAIRequestSmelter.java:73-81` | [`smelter::register_events`] + [`smelter::register`] | 7 |
//!
//! Ce fichier ne recopie aucune de ces cibles : il enregistre les fonctions de
//! `crate::ai_work_02` sur une machine neuve, dans l'ordre où Java les ajoute (la
//! table d'atelier par `super()`, puis les trois événements `:73-75`, puis les
//! quatre cibles d'état `:78-81`).
//!
//! ## Le type de la machine
//!
//! `Machine<S, F>` est monomorphique en `S` et en `F`. La table de base de
//! `crate::ai::worker::register_base` vit sur `crate::ai::state::WorkerState` et
//! `crate::ai::worker::Scene` ; [`smelter::register`] attend, lui,
//! `crate::ai_work_02::WorkState` et `crate::ai_work_02::Scene`, où
//! `WorkState::Base(CraftState)` porte les sept états de l'atelier. C'est ce couple
//! que [`smeltery_machine`] rend : le nom « WorkerState » du ticket désigne l'énuméré
//! de `src/ai_work_02/state.rs:55`, pas celui de `src/ai/state.rs:129`, et
//! `smelter::register` (`src/ai_work_02/smelter.rs:73`) ne compile que sur le
//! premier.
//!
//! ## Les deux sorties d'atelier déjà portées
//!
//! [`state::register_handover`] ajoute les deux chemins de `INVENTORY_FULL` et
//! `GATHERING_REQUIRED_MATERIALS` (`AbstractEntityAIBasic.java:1213-1222`,
//! `AbstractEntityAICrafting.java:436-439`, `:679-721`) : ce sont aussi des cibles
//! existantes de `src/ai_work_02/state.rs`, pas une troisième copie.

use crate::ai::{ENTITY_AI_TICKRATE, Machine};
use crate::ai_build::crafter::CraftState;
use crate::ai_work_02::{Scene, WorkState, smelter, state};

/// La machine de `EntityAIWorkStoneSmeltery`.
///
/// Elle porte la table d'atelier (`AbstractEntityAICrafting.java:160-170`) et les
/// sept cibles de `AbstractEntityAIRequestSmelter.java:71-82` : les trois
/// `AIEventTarget` de `:73-75` et les quatre `AITarget` de `:78-81`. Toutes les
/// règles sont celles de `crate::ai_work_02` ; aucune cible n'est réécrite ici.
///
/// L'état de départ est `IDLE`, comme dans `WorkAi::new` (`crate::ai_work_02`) :
/// Java part d'`INIT` et `initSafetyChecks` (`AbstractEntityAIBasic.java:446-465`)
/// l'envoie en `IDLE`, une étape qui appartient à `crate::ai`.
pub fn smeltery_machine() -> Machine<WorkState, Scene> {
    let mut machine = Machine::new(WorkState::base(CraftState::Idle), ENTITY_AI_TICKRATE);
    // `super(job)` → `AbstractEntityAICrafting.java:160-170`.
    state::register_base(&mut machine);
    // `:73-75` — `checkFurnaceFuel`, `accelerateFurnaces`, `checkForLeftOvers`.
    smelter::register_events(&mut machine);
    // `:78-81` — les quatre cibles d'état du four.
    smelter::register(&mut machine);
    // Les deux sorties d'atelier déjà portées (`INVENTORY_FULL` et
    // `GATHERING_REQUIRED_MATERIALS`).
    state::register_handover(&mut machine);
    machine
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::ai::Pos;
    use crate::ai_build::materials::NeedKey;
    use crate::ai_work_02::smelter::execute_crafting_action;
    use crate::ai_work_02::{Furnace, Recipe, Slot, SmelterFacts, TradeRefusal};

    use crate::ai_work_05::crafting_shop::{ERRAND_ORDER, Errand};

    fn key(name: &str) -> NeedKey {
        NeedKey::plain(name)
    }

    fn furnace(x: i32) -> Furnace {
        Furnace::new(Pos::new(x, 64, 1))
    }

    /// Une scène de cuisinier (`AbstractEntityAIRequestSmelter`) avec une recette de
    /// four en cours et la liste de carburant autorisée.
    fn scene(furnaces: Vec<Furnace>, fuel_in_building: u32) -> Scene {
        let mut scene = Scene::chef(SmelterFacts {
            furnaces,
            allowed_fuel: vec![key("minecraft:coal")],
            fuel_in_building,
            ..SmelterFacts::default()
        });
        scene.memory.recipe = Some(Recipe::smelted(
            key("minecraft:cobblestone"),
            key("minecraft:stone"),
        ));
        scene
    }

    #[test]
    fn the_seven_furnace_targets_are_soldered_on() {
        let machine = smeltery_machine();
        let furnace_transitions: Vec<_> = machine
            .transitions()
            .iter()
            .filter(|transition| {
                transition
                    .java
                    .starts_with("AbstractEntityAIRequestSmelter.java:")
            })
            .collect();

        // Trois `AIEventTarget` (`:73-75`) et quatre `AITarget` (`:78-81`).
        assert_eq!(furnace_transitions.len(), 7);
        for state in [
            WorkState::RetrievingEndProduct,
            WorkState::RetrievingUnrelatedProduct,
            WorkState::FillUpFurnaces,
            WorkState::AddFuelToFurnace,
        ] {
            assert!(machine.can_leave(state), "{state:?} sans cible");
        }
        for rule in [
            "checkFurnaceFuel",
            "accelerateFurnaces",
            "checkForLeftOvers",
        ] {
            assert!(
                furnace_transitions
                    .iter()
                    .any(|transition| transition.rule == rule),
                "{rule} absent"
            );
        }
    }

    #[test]
    fn the_errand_order_holds_when_conditions_collide() {
        let order: Vec<Errand> = ERRAND_ORDER.iter().map(|guard| guard.errand).collect();
        assert_eq!(
            order,
            vec![
                Errand::RetrieveOutput,
                Errand::RetrieveUnrelated,
                Errand::AddFuel,
                Errand::WaitForFurnaces,
                Errand::FillUp,
                Errand::StartWorking,
            ]
        );

        // Sortie prête (`:465`) alors que du carburant manque (`:477`) et qu'un four
        // a du carburant sans rien à fondre (`:493`).
        let mut retrieve = scene(
            vec![
                furnace(1).with_result(Slot::new(key("minecraft:stone"), 1)),
                furnace(2),
                furnace(3).with_fuel(Slot::new(key("minecraft:coal"), 1)),
            ],
            2,
        );
        assert_eq!(
            execute_crafting_action(&mut retrieve).next,
            Some(WorkState::RetrievingEndProduct)
        );

        // Intrus (`:471`) avant le carburant (`:477`).
        let mut unrelated = scene(
            vec![
                furnace(1).with_smeltable(Slot::new(key("minecraft:dirt"), 1)),
                furnace(2),
            ],
            2,
        );
        assert_eq!(
            execute_crafting_action(&mut unrelated).next,
            Some(WorkState::RetrievingUnrelatedProduct)
        );

        // Carburant (`:477`) avant le remplissage (`:493`).
        let mut fuel = scene(
            vec![
                furnace(1),
                furnace(2).with_fuel(Slot::new(key("minecraft:coal"), 1)),
            ],
            2,
        );
        assert_eq!(
            execute_crafting_action(&mut fuel).next,
            Some(WorkState::AddFuelToFurnace)
        );

        // Attente (`:486`) avant le remplissage (`:493`) : un four brûle et tous les
        // fours utilisables tournent déjà.
        let mut wait = scene(
            vec![
                furnace(1)
                    .with_smeltable(Slot::new(key("minecraft:cobblestone"), 1))
                    .with_fuel(Slot::new(key("minecraft:coal"), 1))
                    .burning(),
                furnace(2).with_fuel(Slot::new(key("minecraft:coal"), 1)),
            ],
            0,
        );
        let decision = execute_crafting_action(&mut wait);
        assert_eq!(decision.next, None);
        assert_eq!(decision.refusal, Some(TradeRefusal::FurnacesBusy));

        // Remplissage (`:493`) avant le retour par défaut (`:499`).
        let mut fill = scene(
            vec![furnace(1).with_fuel(Slot::new(key("minecraft:coal"), 1))],
            0,
        );
        assert_eq!(
            execute_crafting_action(&mut fill).next,
            Some(WorkState::FillUpFurnaces)
        );

        // Et la sortie par défaut de `:499`.
        let mut start = scene(vec![furnace(1)], 0);
        assert_eq!(
            execute_crafting_action(&mut start).next,
            Some(WorkState::base(CraftState::StartWorking))
        );
    }

    #[test]
    fn a_tick_from_idle_does_not_fall_into_a_trap() {
        let mut machine = smeltery_machine();
        assert_eq!(machine.state(), WorkState::base(CraftState::Idle));

        let mut scene = Scene::chef(SmelterFacts::default());
        let fired = machine.tick(&mut scene);

        assert!(machine.missing().is_none(), "{fired:?}");
        assert!(machine.can_leave(machine.state()), "{:?}", machine.state());
    }
}
