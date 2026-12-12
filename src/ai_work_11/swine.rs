//! L'éleveur de porcs : la table d'élevage et les trois choses que ses 47 lignes
//! ajoutent.
//!
//! Java référence : `core/entity/ai/workers/production/herders/EntityAIWorkSwineHerder
//! .java` (47 lignes) et sa classe mère
//! `core/entity/ai/workers/production/herders/AbstractEntityAIHerder.java` (874),
//! plus `core/colony/buildings/workerbuildings/BuildingSwineHerder.java` (66) et
//! `EntityAIWorkRabbitHerder.java:25` (`RENDER_META_CARROT`, que l'éleveur de porcs
//! emprunte).
//!
//! ## Ce que la classe fait, mesuré
//!
//! Elle n'enregistre **aucune cible** : son constructeur est `super(job)` et rien
//! d'autre (`:20-23`). Elle surcharge exactement trois méthodes :
//!
//! | Ligne | Méthode | Ce que ça change |
//! | ---: | --- | --- |
//! | `:25-34` | `updateRenderMetaData` | l'état et une carotte en poche décident de l'icône |
//! | `:36-40` | `getExpectedBuildingClass` | sa hutte, donc aucun état |
//! | `:42-46` | `getButcheringAttackDamage` | `max(1.0, compétence primaire / 10.0)` — **pas** 5 |
//!
//! Sa machine à états **est** donc celle d'`AbstractEntityAIHerder` : les huit cibles
//! des lignes `139-148`, les quatre états `HERDER_BREED` / `HERDER_BUTCHER` /
//! `HERDER_PICKUP` / `HERDER_FEED` et le `DECIDE` de `:199-249`. Cette table est déjà
//! portée, avec ses 33 refus nommés et ses tests, dans `crate::ai_work_09::herder` : la
//! réécrire serait la cinquième copie d'une table qui n'a qu'un propriétaire. Ce fichier
//! **l'enregistre** — huit cibles, quatre retours — et chaque action appelle la fonction
//! de décision du module voisin. Un test (`tests::the_swine_table_answers_like_the_herder
//! _table`) vérifie que les deux machines produisent la même suite d'états sur les mêmes
//! faits.
//!
//! ## Le fait intéressant : le porc frappe plus fort que la poule, et sans tirage
//!
//! `EntityAIWorkChickenHerder` surcharge `butcherAnimal` avec un `nextInt(1 + (100 -
//! compétence) / 5) <= 1` (`EntityAIWorkChickenHerder.java:67`) : un coup qui ne porte
//! pas. `EntityAIWorkSwineHerder` ne le surcharge pas, donc elle hérite de
//! `AbstractEntityAIHerder.butcherAnimal` (`:805-838`), qui touche **toujours** — le seul
//! tirage du porc est donc l'effet `LOOTING` de la recherche (`:808`), qui ne change pas
//! les dégâts. Et ces dégâts valent `max(1.0, compétence / 10.0)` au lieu du
//! `BUTCHERING_ATTACK_DAMAGE = 5` de la classe mère (`:71`) : à compétence 0-9 le porc
//! frappe **un point**, cinq fois moins qu'une poule. C'est le Java, et c'est mesuré.

use crate::ai::facts::WorldFacts;
use crate::ai::state::{Machine, WorkerState};
use crate::ai_work_09::facts::{HerdFacts, WorkAct, WorkMemory};
use crate::ai_work_09::herder;
use crate::ai_work_09::state::WorkState as HerdState;
use crate::ai_work_09::{Decision, WorkTrade};

use super::facts::{Scene, SwineFacts, TradeJob};
use super::state::{Refusal, TradeState};
use super::{add_target, TICKS_SECOND};

/// `AbstractEntityAIHerder.BUTCHERING_ATTACK_DAMAGE` (`:71`) : les dégâts de la classe
/// mère, que **l'éleveur de porcs ne garde pas** — voir [`butchering_attack_damage`].
pub const BUTCHERING_ATTACK_DAMAGE: f64 = 5.0;

/// `AbstractEntityAIInteract.RENDER_META_WORKING` (`AbstractEntityAIInteract.java:44`) :
/// la moitié « au travail » du métadonnée de rendu (`EntityAIWorkSwineHerder.java:28`).
pub const RENDER_META_WORKING: &str = "working";

/// `EntityAIWorkRabbitHerder.RENDER_META_CARROT` (`EntityAIWorkRabbitHerder.java:25`),
/// que l'éleveur de porcs emprunte nommément (`EntityAIWorkSwineHerder.java:31`).
pub const RENDER_META_CARROT: &str = "carrot";

/// `getPrimarySkillLevel()` est un `int` et `10.0` un `double` : la division est réelle
/// (`EntityAIWorkSwineHerder.java:45`), donc 15 de compétence valent 1,5 et non 1.
pub const SKILL_PER_DAMAGE_POINT: f64 = 10.0;

/// `Math.max(1.0, getPrimarySkillLevel() / 10.0)` (`EntityAIWorkSwineHerder.java:42-46`).
///
/// **Ce n'est pas [`BUTCHERING_ATTACK_DAMAGE`].** La classe mère rend 5 constant
/// (`AbstractEntityAIHerder.java:848-851`) ; le porc rend une valeur qui part de 1 et
/// n'atteint 5 qu'à 50 de compétence primaire. Le port garde les deux nombres, parce
/// qu'un futur éleveur (le mouton, la vache) retombe sur celui de la mère.
pub fn butchering_attack_damage(primary_skill_level: u32) -> f64 {
    let scaled = f64::from(primary_skill_level) / SKILL_PER_DAMAGE_POINT;
    if scaled < 1.0 {
        1.0
    } else {
        scaled
    }
}

/// Le coup de l'éleveur de porcs porte-t-il toujours ?
///
/// `EntityAIWorkSwineHerder` ne surcharge pas `butcherAnimal`
/// (`AbstractEntityAIHerder.java:805-838`) : la seule condition est
/// `animal != null && !walkingToAnimal(animal) && !mainHandItem.isEmpty()` (`:807`).
/// Contrairement à l'éleveur de poulets (`EntityAIWorkChickenHerder.java:67`), aucun
/// tirage ne décide du coup — donc oui, quand on l'appelle.
pub const HIT_IS_CERTAIN: bool = true;

/// `!ItemStackUtils.isEmpty(worker.getMainHandItem())`
/// (`AbstractEntityAIHerder.java:807`) : sans rien en main, `butcherAnimal` sort
/// immédiatement.
pub fn can_swing(facts: &SwineFacts) -> bool {
    facts.main_hand_full
}

/// `updateRenderMetaData` (`EntityAIWorkSwineHerder.java:25-34`).
///
/// `getState() == IDLE ? "" : RENDER_META_WORKING` (`:28`), puis la carotte ajoutée
/// sans séparateur (`:31`, une concaténation de chaînes : `"working"` + `"carrot"`).
pub fn render_meta(idle: bool, carrot_in_inventory: bool) -> String {
    let mut meta = String::new();
    if !idle {
        meta.push_str(RENDER_META_WORKING);
    }
    if carrot_in_inventory {
        meta.push_str(RENDER_META_CARROT);
    }
    meta
}

/// `BuildingSwineHerder.canEat` (`BuildingSwineHerder.java:54-62`) : la carotte n'est pas
/// de la nourriture pour un éleveur de porcs — c'est son item d'accouplement, et le
/// laisser la manger viderait l'enclos. Tout le reste passe par `super.canEat`.
pub fn can_eat(item_is_carrot: bool) -> bool {
    !item_is_carrot
}

/// `getActionsDoneUntilDumping` (`AbstractEntityAIHerder.java:152-156`) : dix actions
/// avant de vider le sac. La classe du porc ne la surcharge pas.
pub fn actions_until_dumping() -> u32 {
    herder::ACTIONS_FOR_DUMP
}

/// La fonction de décision d'`AbstractEntityAIHerder`, telle que le module voisin
/// l'expose : `(&mut WorldFacts, &HerdFacts, &mut WorkMemory, WorkState) -> Decision`.
type HerdDecision = fn(&mut WorldFacts, &HerdFacts, &mut WorkMemory, HerdState) -> Decision;

/// Appliquer une décision d'élevage à une scène de ce module.
///
/// **La mémoire est prêtée, pas copiée.** `crate::ai_work_09` tient `breedTimeOut`,
/// `animalsToBreed` et `fedRecently` dans son `HerdMemory`, et ce module en détient
/// exactement une instance ([`super::facts::TradeMemory::herd`]). Le `swap` la prête le
/// temps d'un appel, sans cloner les deux `Vec` à chaque tick. Même transport pour la
/// frappe d'abattage : `WorkMemory::act` est échangé avec
/// [`super::facts::TradeMemory::strike`] à l'aller comme au retour, sinon le `WorkMemory`
/// jetable l'emporterait — le transport ne décide rien, il porte.
fn herd_decision(
    scene: &mut Scene,
    state: TradeState,
    inner: HerdState,
    decide: HerdDecision,
) -> Option<TradeState> {
    let Scene {
        facts,
        job,
        memory,
        refusal,
        ..
    } = scene;
    let TradeJob::Swine(swine) = job else {
        // Des faits d'un autre métier : on tient la machine et on le dit, plutôt que de
        // lire un `HerdFacts` vide et de répondre « rien à faire ».
        *refusal = Some(Refusal::NoFactsForTrade);
        return Some(state);
    };
    let mut work = WorkMemory::default();
    core::mem::swap(&mut work.herd, &mut memory.herd);
    core::mem::swap(&mut work.act, &mut memory.strike);
    let decision = decide(facts, &swine.herd, &mut work, inner);
    core::mem::swap(&mut work.herd, &mut memory.herd);
    core::mem::swap(&mut work.act, &mut memory.strike);
    *refusal = decision.refusal.map(Refusal::Herd);
    decision.next.map(TradeState::Herd)
}

/// `IDLE → START_WORKING` (`AbstractEntityAIHerder.java:140`) : une constante, aucune
/// décision.
fn idle_to_work(_scene: &mut Scene, _state: TradeState) -> Option<TradeState> {
    Some(TradeState::Herd(HerdState::Base(WorkerState::StartWorking)))
}

/// `startWorkingAtOwnBuilding` (`AbstractEntityAIHerder.java:141`, corps `:288-295`).
fn start_working(scene: &mut Scene, state: TradeState) -> Option<TradeState> {
    herd_decision(
        scene,
        state,
        HerdState::Base(WorkerState::StartWorking),
        herder::start_working_at_own_building,
    )
}

/// `prepareForHerding` (`:142`, corps `:302-328`).
fn prepare_for_herding(scene: &mut Scene, state: TradeState) -> Option<TradeState> {
    herd_decision(
        scene,
        state,
        HerdState::Base(WorkerState::Preparing),
        herder::prepare_for_herding,
    )
}

/// `decideWhatToDo` (`:143`, corps `:199-249`). Le porc ne surcharge pas cette méthode :
/// c'est celle du parent, contrairement au cow-boy (`EntityAIWorkCowboy.java:96-120`).
fn decide_what_to_do(scene: &mut Scene, state: TradeState) -> Option<TradeState> {
    herd_decision(
        scene,
        state,
        HerdState::Base(WorkerState::Decide),
        herder::decide_what_to_do,
    )
}

/// `breedAnimals` (`:144`, corps `:419-484`).
fn breed_animals(scene: &mut Scene, state: TradeState) -> Option<TradeState> {
    herd_decision(scene, state, HerdState::HerderBreed, herder::breed_animals)
}

/// La frappe du porc (`butcherAnimal` hérité du parent,
/// `AbstractEntityAIHerder.java:805-838`) : l'acte porté, ou `None` si le coup ne
/// porte pas. Aucun tirage — le porc ne surcharge pas `butcherAnimal`.
///
/// La règle du coup certain est celle de T-0280 (`herder::butcher_strike`, branche
/// cow-boy : main vide ⇒ `None`), mais les dégâts portés sont ceux du porc :
/// la valeur de l'acte est remplacée par [`butchering_attack_damage`] sur la
/// compétence primaire (`EntityAIWorkSwineHerder.java:42-46`), pas les 5.0 du
/// parent. Le strike n'est calculé que passé les conditions du wrapper de
/// T-0280 (`herder.rs` `butcher_animals_action` : module courant, hache, cible,
/// arrivée) — avant l'arrivée, Java ne frappe pas (`:807`, `:377`).
fn swine_butcher_strike(scene: &Scene) -> Option<WorkAct> {
    let TradeJob::Swine(swine) = &scene.job else {
        return None;
    };
    if !can_swing(swine)
        || !scene.memory.herd.has_current_module
        || !swine.herd.has_axe
    {
        return None;
    }
    let target = herder::butcher_target(&swine.herd.animals)?;
    if herder::walking_to_animal(&scene.facts, target) {
        return None;
    }
    herder::butcher_strike(WorkTrade::Cowboy, &swine.herd, target).map(|act| match act {
        WorkAct::Butchered { id, .. } => WorkAct::Butchered {
            id,
            damage: butchering_attack_damage(swine.herd.primary_skill),
        },
    })
}

/// `butcherAnimals` (`:145`, corps `:335-390`).
///
/// Wrapper dédié de la cible `HERDER_BUTCHER`, comme celui de T-0280 : il pose
/// la frappe du porc dans `TradeMemory::strike` (transportée par
/// [`herd_decision`]), puis rend la décision de `herder::butcher_animals`
/// inchangée — l'état rendu ne dépend que de `trade.killed`, jamais du strike.
/// L'appelant applique le coup porté.
fn butcher_animals(scene: &mut Scene, state: TradeState) -> Option<TradeState> {
    let strike = swine_butcher_strike(scene);
    scene.memory.strike = strike;
    herd_decision(
        scene,
        state,
        HerdState::HerderButcher,
        herder::butcher_animals,
    )
}

/// `pickupItems` (`:146`, corps `:575-588`).
fn pickup_items(scene: &mut Scene, state: TradeState) -> Option<TradeState> {
    herd_decision(scene, state, HerdState::HerderPickup, herder::pickup_items)
}

/// `feedAnimal` (`:147`, corps `:517-568`).
fn feed_animal(scene: &mut Scene, state: TradeState) -> Option<TradeState> {
    herd_decision(scene, state, HerdState::HerderFeed, herder::feed_animal)
}

/// Enregistre les huit cibles d'`AbstractEntityAIHerder.java:140-147`, sur
/// [`TradeState::Herd`].
///
/// **Pourquoi les cibles sont redites et les règles non.** `Machine<S, F>` est
/// monomorphe en `S` : une machine ne peut pas contenir la machine du module voisin, qui
/// tique sur son propre `WorkState`. Ce qui est écrit ici est donc la *cible* — état,
/// nom, ligne, cadence — et rien d'autre : chaque action est un appel à la fonction de
/// décision de `crate::ai_work_09::herder`, qui reste le seul domicile de la règle. Les
/// huit cadences sont celles du Java : 1 (`:140`), 20 (`:141`, `:142`, `:146`, `:147`),
/// 80 (`:143`), 40 (`:144`), 20 (`:145`).
pub fn register(machine: &mut Machine<TradeState, Scene>) {
    // :140 — `new AITarget(IDLE, START_WORKING, 1)`.
    machine.add(crate::ai::Transition::target(
        TradeState::Herd(HerdState::Base(WorkerState::Idle)),
        "idle",
        "AbstractEntityAIHerder.java:140",
        1,
        crate::ai::Action::Run(idle_to_work),
    ));
    // :141 — `new AITarget(START_WORKING, this::startWorkingAtOwnBuilding, TICKS_SECOND)`.
    add_target(
        machine,
        TradeState::Herd(HerdState::Base(WorkerState::StartWorking)),
        "startWorkingAtOwnBuilding",
        "AbstractEntityAIHerder.java:141",
        TICKS_SECOND,
        start_working,
    );
    // :142 — `new AITarget(PREPARING, this::prepareForHerding, TICKS_SECOND)`.
    add_target(
        machine,
        TradeState::Herd(HerdState::Base(WorkerState::Preparing)),
        "prepareForHerding",
        "AbstractEntityAIHerder.java:142",
        TICKS_SECOND,
        prepare_for_herding,
    );
    // :143 — `new AITarget(DECIDE, this::decideWhatToDo, DECIDING_DELAY)`.
    add_target(
        machine,
        TradeState::Herd(HerdState::Base(WorkerState::Decide)),
        "decideWhatToDo",
        "AbstractEntityAIHerder.java:143",
        herder::DECIDING_DELAY,
        decide_what_to_do,
    );
    // :144 — `new AITarget(HERDER_BREED, this::breedAnimals, BREEDING_DELAY)`.
    add_target(
        machine,
        TradeState::Herd(HerdState::HerderBreed),
        "breedAnimals",
        "AbstractEntityAIHerder.java:144",
        herder::BREEDING_DELAY,
        breed_animals,
    );
    // :145 — `new AITarget(HERDER_BUTCHER, this::butcherAnimals, BUTCHER_DELAY)`.
    add_target(
        machine,
        TradeState::Herd(HerdState::HerderButcher),
        "butcherAnimals",
        "AbstractEntityAIHerder.java:145",
        herder::BUTCHER_DELAY,
        butcher_animals,
    );
    // :146 — `new AITarget(HERDER_PICKUP, this::pickupItems, TICKS_SECOND)`.
    add_target(
        machine,
        TradeState::Herd(HerdState::HerderPickup),
        "pickupItems",
        "AbstractEntityAIHerder.java:146",
        TICKS_SECOND,
        pickup_items,
    );
    // :147 — `new AITarget(HERDER_FEED, this::feedAnimal, TICKS_SECOND)`.
    add_target(
        machine,
        TradeState::Herd(HerdState::HerderFeed),
        "feedAnimal",
        "AbstractEntityAIHerder.java:147",
        TICKS_SECOND,
        feed_animal,
    );
    register_handover(machine);
}

/// Les quatre chemins de retour d'un état de base vers le sien.
///
/// `crate::ai_work_09::register_handover` les porte déjà pour ses trois métiers ; ce
/// module ayant un type d'état différent, il doit les redire — quatre lignes, avec les
/// mêmes sources **et les mêmes cadences**, qui ne sont pas `STANDARD_DELAY` :
/// `20` (`:226`), `40` (`:238`), `20` (`:251`), `20` (`:242`).
fn register_handover(machine: &mut Machine<TradeState, Scene>) {
    let start_working_state = TradeState::Herd(HerdState::Base(WorkerState::StartWorking));
    // `new AITarget(INVENTORY_FULL, this::dumpInventory, 20)` (`:226`), dont la dernière
    // ligne est l'`afterDump()` qui répond `IDLE` (`:1213-1222`). Cadence **20**, pas 5.
    machine.add(crate::ai::Transition::goto(
        TradeState::Herd(HerdState::Base(WorkerState::InventoryFull)),
        TradeState::Herd(HerdState::Base(WorkerState::Idle)),
        "afterDump",
        "AbstractEntityAIBasic.java:226,:1213-1222",
        TICKS_SECOND,
    ));
    // `new AITarget(NEEDS_ITEM, this::waitForRequests, 40)` (`:238`), qui rend `IDLE`
    // par `afterRequestPickUp()` (`:736-739`). Cadence **40**, la seule du module.
    machine.add(crate::ai::Transition::goto(
        TradeState::Herd(HerdState::Base(WorkerState::NeedsItem)),
        TradeState::Herd(HerdState::Base(WorkerState::Idle)),
        "waitForRequests",
        "AbstractEntityAIBasic.java:238,:736-739",
        crate::ai_work_09::WAIT_FOR_REQUESTS_DELAY,
    ));
    // `new AITarget(PAUSED, () -> !this.isPaused(), () -> IDLE, TICKS_SECOND)` (`:251`) :
    // c'est **cette** cible qui quitte `PAUSED` quand le joueur relance. La voisine
    // `bePaused` (`:255`, cadence 10) fait flâner le citoyen et rend `null`
    // (`:1851-1870`) : elle ne change jamais d'état, elle n'est donc pas une sortie.
    machine.add(crate::ai::Transition::goto(
        TradeState::Herd(HerdState::Base(WorkerState::Paused)),
        TradeState::Herd(HerdState::Base(WorkerState::Idle)),
        "resumeFromPause",
        "AbstractEntityAIBasic.java:251",
        TICKS_SECOND,
    ));
    // `new AITarget(GATHERING_REQUIRED_MATERIALS, this::getNeededItem, TICKS_SECOND)`
    // (`:242`) finit sur `getStateAfterPickUp()` : `START_WORKING` (`:323-326`), que
    // l'éleveur ne surcharge pas. **Pas `IDLE`** — et cadence **20**, pas 5.
    machine.add(crate::ai::Transition::goto(
        TradeState::Herd(HerdState::Base(WorkerState::GatheringRequiredMaterials)),
        start_working_state,
        "getStateAfterPickUp",
        "AbstractEntityAIBasic.java:242,:323-326",
        TICKS_SECOND,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pig_hits_for_a_tenth_of_its_skill_and_never_below_one() {
        // `EntityAIWorkSwineHerder.java:45` : `Math.max(1.0, skill / 10.0)`.
        assert_eq!(butchering_attack_damage(0), 1.0);
        assert_eq!(butchering_attack_damage(9), 1.0, "0,9 est sous le plancher");
        assert_eq!(butchering_attack_damage(10), 1.0, "exactement 1,0");
        assert_eq!(
            butchering_attack_damage(15),
            1.5,
            "division réelle, pas entière"
        );
        assert_eq!(butchering_attack_damage(50), BUTCHERING_ATTACK_DAMAGE);
        assert_eq!(butchering_attack_damage(100), 10.0);
        // Et la constante de la classe mère reste 5 : les deux existent.
        assert_eq!(BUTCHERING_ATTACK_DAMAGE, 5.0);
    }

    /// Une scène de porcher à portée de sa bête : module courant posé, hache en
    /// main, le citoyen sur l'animal — toutes les conditions pour frapper.
    fn pig_scene(primary_skill: u32) -> Scene {
        use crate::ai::facts::Pos;
        use crate::ai_work_09::facts::HerdAnimal;

        let mut facts = WorldFacts::new();
        facts.worker.at = Pos::new(0, 64, 0);
        let herd = HerdFacts {
            primary_skill,
            has_axe: true,
            main_hand_empty: false,
            animals: vec![HerdAnimal {
                id: 7,
                at: Pos::new(0, 64, 0),
                age: 0,
                baby: false,
                in_love: false,
                can_fall_in_love: true,
                alive: true,
                can_see_sky: true,
                can_mate: true,
            }],
            ..HerdFacts::default()
        };
        let mut scene = Scene::new(facts, TradeJob::Swine(SwineFacts::new(herd)));
        scene.memory.herd.has_current_module = true;
        scene
    }

    #[test]
    fn the_pig_strike_carries_its_own_damage() {
        // `EntityAIWorkSwineHerder.java:42-46` : le coup porte
        // `max(1, primaire / 10)`, jamais les 5.0 du parent — quel que soit le
        // point de départ de la règle empruntée à T-0280.
        for (skill, damage) in [(0, 1.0), (9, 1.0), (20, 2.0), (100, 10.0)] {
            assert_eq!(
                swine_butcher_strike(&pig_scene(skill)),
                Some(WorkAct::Butchered { id: 7, damage }),
                "primaire {skill} : {damage} dégâts attendus"
            );
        }
    }

    #[test]
    fn an_empty_handed_pig_has_no_strike() {
        // `AbstractEntityAIHerder.java:807` : main vide, `butcherAnimal` sort —
        // que le fait soit lu par `can_swing` ou par la garde interne de
        // `butcher_strike`.
        let mut by_own_fact = pig_scene(100);
        if let TradeJob::Swine(swine) = &mut by_own_fact.job {
            swine.main_hand_full = false;
        }
        assert_eq!(swine_butcher_strike(&by_own_fact), None);
        let mut by_herd_fact = pig_scene(100);
        if let TradeJob::Swine(swine) = &mut by_herd_fact.job {
            swine.herd.main_hand_empty = true;
        }
        assert_eq!(swine_butcher_strike(&by_herd_fact), None);
    }

    #[test]
    fn the_render_meta_is_the_state_plus_an_unseparated_carrot() {
        // `EntityAIWorkSwineHerder.java:28-32`.
        assert_eq!(render_meta(true, false), "");
        assert_eq!(render_meta(true, true), RENDER_META_CARROT);
        assert_eq!(render_meta(false, false), RENDER_META_WORKING);
        assert_eq!(
            render_meta(false, true),
            "workingcarrot",
            "concaténation nue"
        );
    }

    #[test]
    fn a_pig_herder_does_not_eat_its_breeding_item() {
        // `BuildingSwineHerder.java:54-62`.
        assert!(!can_eat(true), "la carotte est exclue");
        assert!(can_eat(false), "le reste passe par super.canEat");
    }

    #[test]
    fn the_pig_swing_is_certain_and_needs_something_in_hand() {
        // `AbstractEntityAIHerder.java:807` et l'absence de surcharge de
        // `butcherAnimal` dans `EntityAIWorkSwineHerder`.
        assert!(HIT_IS_CERTAIN);
        let mut facts = SwineFacts::default();
        assert!(!can_swing(&facts), "les mains vides ne frappent pas");
        facts.main_hand_full = true;
        assert!(can_swing(&facts));
        // Le tirage de l'éleveur de poulets, lui, peut rater : c'est la différence que
        // ce test fixe (`EntityAIWorkChickenHerder.java:67`).
        assert!(!herder::chicken_hit_lands(0, 5));
    }

    #[test]
    fn the_pig_dumps_every_ten_actions_like_the_herder() {
        // `AbstractEntityAIHerder.java:152-156`, que la classe du porc ne surcharge pas.
        assert_eq!(actions_until_dumping(), 10);
        assert_eq!(actions_until_dumping(), herder::ACTIONS_FOR_DUMP);
    }

    #[test]
    fn the_four_base_handovers_use_the_java_s_targets_and_rates() {
        // `AbstractEntityAIBasic.java:226` (20), `:238` (40), `:251` (20), `:242` (20) :
        // aucune des quatre n'est `STANDARD_DELAY`, et la dernière ne rend pas `IDLE`.
        let ai = super::super::TradeAi::new(super::super::Trade::SwineHerder);
        let machine = ai.machine();
        let rate = |rule: &str| {
            machine
                .transitions()
                .iter()
                .find(|transition| transition.rule == rule)
                .unwrap_or_else(|| panic!("{rule} manque"))
                .tick_rate
        };
        assert_eq!(rate("afterDump"), 20, "`:226` `new AITarget(INVENTORY_FULL, …, 20)`");
        assert_eq!(
            rate("waitForRequests"),
            40,
            "`:238` : `new AITarget(NEEDS_ITEM, this::waitForRequests, 40)`"
        );
        assert_eq!(rate("resumeFromPause"), 20, "`:251` est en `TICKS_SECOND`");
        assert_eq!(rate("getStateAfterPickUp"), 20, "`:242` est en `TICKS_SECOND`");
        // `bePaused` (`:255`) rend `null` : elle ne sort d'aucun état, elle n'est pas ici.
        assert!(
            !machine
                .transitions()
                .iter()
                .any(|transition| transition.rule == "bePaused"),
            "`bePaused` (`:255`, cadence 10) ne change jamais d'état"
        );
        // Et `GATHERING_REQUIRED_MATERIALS` rend `START_WORKING` (`:323-326`), pas `IDLE`.
        let pickup = machine
            .transitions()
            .iter()
            .find(|transition| transition.rule == "getStateAfterPickUp")
            .expect("getStateAfterPickUp");
        match pickup.action {
            crate::ai::Action::Fixed(to) => assert_eq!(
                to,
                Some(TradeState::Herd(HerdState::Base(
                    WorkerState::StartWorking
                )))
            ),
            _ => panic!("un retour d'état de base est une constante"),
        }
    }
}
