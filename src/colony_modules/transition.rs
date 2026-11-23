//! Les trois interfaces de transition d'une machine à états : ce qu'une transition
//! répond, ce qu'un **événement** ajoute, ce qu'un événement **à usage unique** retire.
//!
//! Java : `api/entity/ai/statemachine/transitions/` — `IStateMachineTransition` (40
//! lignes), `IStateMachineEvent` (17), `IStateMachineOneTimeEvent` (16).
//!
//! **Ce sont trois `instanceof`, pas trois contrats de données.** `addTransition`
//! (`BasicStateMachine.java:99-110`) range une transition avec état dans `transitionMap`
//! et **toute** transition qui est un `IStateMachineEvent` dans `eventTransitionMap` ;
//! `transitionToNext` (`:207-216`) en retire une sur `shouldRemove()`. Le port ne
//! redéclare donc pas de hiérarchie : il lit `crate::ai::state::Transition` (état, passe,
//! condition, action, nom) et ajoute les quatre règles que la machine ne dit pas encore.
//!
//! **`withName` n'a pas d'équivalent.** `BasicTransition.java:149-155` écrit `this.name`
//! et rend `this` **en perdant `<S>`** (la signature de l'interface, `:39`, est le type
//! brut). Le port nomme à la construction (`rule`), ce qui est plus strict, et
//! `getName()` (`:37`) rend un `Component` coloré construit par réflexion (`:160-176`) —
//! de l'affichage, absent de cette tranche.
//!
//! **Une prémisse de `crate::ai::state` est fausse.** Sa documentation de `Blocking` dit
//! que le port retire l'auto-consommation « which no worker AI in
//! `core/entity/ai/workers/` registers ». Deux en enregistrent
//! (`AbstractEntityAIGuard.java:633`, `:795`) — [`ONE_TIME_CALLERS`] porte les six sites
//! mesurés et un test le vérifie.

use crate::ai::{Blocking, Transition};

/// Les trois valeurs de `AIBlockingEventType.java:6-23` : exactement les trois passes du
/// port. `STATE_BLOCKING` est déclaré **avant** `EVENT` (`:17` vs `:22`) et joue
/// **après** (`TickRateStateMachine.java:83-97`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EventType {
    AiBlocking,
    StateBlocking,
    Event,
}

impl EventType {
    /// Les trois, dans l'ordre de déclaration du `enum` Java.
    pub const ALL: [EventType; 3] = [EventType::AiBlocking, EventType::StateBlocking, EventType::Event];

    pub fn blocking(self) -> Blocking {
        match self {
            EventType::AiBlocking => Blocking::AiBlocking,
            EventType::StateBlocking => Blocking::StateBlocking,
            EventType::Event => Blocking::Event,
        }
    }

    pub fn of(blocking: Blocking) -> EventType {
        match blocking {
            Blocking::AiBlocking => EventType::AiBlocking,
            Blocking::StateBlocking => EventType::StateBlocking,
            Blocking::Event => EventType::Event,
        }
    }

    pub fn java_name(self) -> &'static str {
        match self {
            EventType::AiBlocking => "AI_BLOCKING",
            EventType::StateBlocking => "STATE_BLOCKING",
            EventType::Event => "EVENT",
        }
    }
}

/// `getState()` (`IStateMachineTransition.java:16`) : `None` pour un événement, dont
/// `BasicEvent.getState()` rend `null` (`:42-45`).
pub fn state_of<S: Copy, F>(transition: &Transition<S, F>) -> Option<S> {
    transition.state
}

/// `IStateMachineEvent.getEventType()` (`:16`).
pub fn event_type<S, F>(transition: &Transition<S, F>) -> Option<EventType> {
    transition.blocking.map(EventType::of)
}

/// `getNextState()` (`:23`). **Java appelle la fabrique** (`nextState.get()`,
/// `:103-106`) : `transitionToNext` ne l'appelle qu'une fois (`:196`), et un appelant qui
/// la lit deux fois rejoue l'action. D'où les faits en argument, que `Action::Run` lit.
pub fn next_state<S: Copy, F>(transition: &Transition<S, F>, facts: &mut F, from: S) -> Option<S> {
    transition.action.next(facts, from)
}

/// `checkCondition()` (`:30`).
pub fn check_condition<S: Copy, F>(transition: &Transition<S, F>, facts: &F, state: S) -> bool {
    transition.condition.holds(facts, state)
}

/// `getName()` (`:37`), sous la forme du port : la règle, pas le `Component`.
pub fn name_of<S, F>(transition: &Transition<S, F>) -> &'static str {
    transition.rule
}

/// `IStateMachineOneTimeEvent.shouldRemove()` (`:15`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Removal {
    /// Une transition ordinaire n'implémente pas l'interface.
    Keep,
    /// `TickingOneTimeEvent.shouldRemove()` rend `true` sans condition (`:33-37`).
    Always,
    /// La forme surchargée : `CommandCitizenTriggerWalkTo.java:95-101` ne se retire que
    /// quand la cible a quitté la table des marches.
    When(fn() -> bool),
}

impl Removal {
    pub fn should_remove(self) -> bool {
        match self {
            Removal::Keep => false,
            Removal::Always => true,
            Removal::When(predicate) => predicate(),
        }
    }

    /// L'ordre de `transitionToNext` (`:207-216`) : le test de `shouldRemove` est **dans**
    /// le `if (newState != null)` — une transition sans état suivant ne se retire jamais.
    pub fn after(self, produced_next_state: bool) -> bool {
        produced_next_state && self.should_remove()
    }
}

/// De quelle liste `removeTransition` (`:133-146`) retire la transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unregister {
    /// `eventTransitionMap.get(eventType).removeIf(...)` (`:135-138`).
    EventList,
    /// `transitionMap.get(state).removeIf(...)` (`:142`).
    StateList,
    /// **Le cas que Java rate** : `instanceof IStateMachineEvent` est testé d'abord et ne
    /// touche alors que la liste d'événements. Une `TickingEvent` a un état
    /// (`TickingEvent.java:11`) *et* un type, donc elle survit dans `transitionMap`.
    EventListOnly,
    /// Ni état ni type : `transitionMap.get(null)` rend `null`, `.removeIf` lève une
    /// `NullPointerException`. Aucune classe de cet arbre n'a cette forme.
    NullKey,
}

pub fn unregister(has_state: bool, is_event: bool) -> Unregister {
    match (has_state, is_event) {
        (true, true) => Unregister::EventListOnly,
        (_, true) => Unregister::EventList,
        (true, false) => Unregister::StateList,
        (false, false) => Unregister::NullKey,
    }
}

/// Un site qui enregistre un événement à usage unique, et s'il est dans une IA de métier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caller {
    /// `fichier.java:ligne`.
    pub java: &'static str,
    pub worker_ai: bool,
}

/// Les six sites mesurés (`new AIOneTimeEventTarget`), tous
/// `IStateMachineOneTimeEvent` par construction (`AIOneTimeEventTarget.java:13`).
pub const ONE_TIME_CALLERS: &[Caller] = &[
    Caller { java: "core/entity/ai/workers/guard/AbstractEntityAIGuard.java:633", worker_ai: true },
    Caller { java: "core/entity/ai/workers/guard/AbstractEntityAIGuard.java:795", worker_ai: true },
    Caller { java: "core/colony/buildings/AbstractBuildingGuards.java:663", worker_ai: false },
    Caller { java: "core/entity/citizen/EntityCitizen.java:1462", worker_ai: false },
    Caller { java: "core/commands/citizencommands/CommandCitizenTriggerWalkTo.java:81", worker_ai: false },
    Caller { java: "core/items/ItemScrollGuardHelp.java:130", worker_ai: false },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::{Action, Machine};
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct State(u8);

    #[derive(Default)]
    struct Facts {
        runs: usize,
    }

    fn target() -> Transition<State, Facts> {
        Transition::target(
            State(0),
            "startWorking",
            "AbstractEntityAIStructure.java:186",
            10,
            Action::Fixed(Some(State(1))),
        )
    }

    fn event() -> Transition<State, Facts> {
        Transition::event(
            Blocking::Event,
            "flee",
            "EntityCitizen.java:1462",
            1,
            Action::Fixed(Some(State(9))),
        )
    }

    static ACTIONS: AtomicUsize = AtomicUsize::new(0);

    fn counting(_facts: &mut Facts, _from: State) -> Option<State> {
        ACTIONS.fetch_add(1, Ordering::SeqCst);
        Some(State(2))
    }

    #[test]
    fn an_event_carries_a_type_and_a_state_transition_carries_none() {
        assert_eq!(event_type(&event()), Some(EventType::Event));
        assert_eq!(event_type(&target()), None);
        assert_eq!(state_of(&target()), Some(State(0)));
        assert_eq!(state_of(&event()), None, "BasicEvent.getState() rend null (:42-45)");
    }

    #[test]
    fn the_three_event_types_are_the_three_passes_and_they_round_trip() {
        assert_eq!(EventType::ALL.len(), 3);
        let names: Vec<&str> = EventType::ALL.iter().map(|kind| kind.java_name()).collect();
        assert_eq!(names, vec!["AI_BLOCKING", "STATE_BLOCKING", "EVENT"]);
        for kind in EventType::ALL {
            assert_eq!(EventType::of(kind.blocking()), kind);
        }
        // L'ordre des passes est celui que `TickRateStateMachine.tick` fait (`:75-97`),
        // que la déclaration du `enum` Java ne dit pas.
        assert_eq!(
            Blocking::ORDER.map(EventType::of),
            [EventType::AiBlocking, EventType::Event, EventType::StateBlocking]
        );
    }

    #[test]
    fn the_next_state_is_the_fabrique_run_not_a_field_read() {
        let transition = Transition::target(
            State(0),
            "decideWhatToDo",
            "EntityAIWorkComposter.java:99",
            1,
            Action::Run(counting),
        );
        let mut facts = Facts::default();
        ACTIONS.store(0, Ordering::SeqCst);
        assert_eq!(next_state(&transition, &mut facts, State(0)), Some(State(2)));
        let _ = next_state(&transition, &mut facts, State(0));
        assert_eq!(
            ACTIONS.load(Ordering::SeqCst),
            2,
            "la fabrique a des effets : qui la lit deux fois les rejoue"
        );
        facts.runs += 1;
        assert_eq!(facts.runs, 1);
    }

    #[test]
    fn the_condition_is_asked_with_the_state_the_machine_is_in() {
        // `AITarget(predicateState, state, tickRate)` (`:55-65`) : le prédicat voit
        // `getState()`, passé ici pour qu'il ne lise pas une copie périmée.
        assert!(check_condition(&target(), &Facts::default(), State(0)));
        let guarded = Transition::target_when(
            State(0),
            "inventoryNeedsDump",
            "AbstractEntityAIBasic.java:411",
            1,
            |_facts, from| from != State(0),
            Action::Fixed(Some(State(4))),
        );
        assert!(!check_condition(&guarded, &Facts::default(), State(0)));
        assert!(check_condition(&guarded, &Facts::default(), State(3)));
    }

    #[test]
    fn a_one_time_event_is_removed_only_after_it_produced_a_next_state() {
        assert!(!Removal::Always.after(false), "null : rien à retirer");
        assert!(Removal::Always.after(true));
        assert!(!Removal::Keep.after(true), "une transition ordinaire reste");
        assert!(Removal::When(|| true).after(true));
        assert!(!Removal::When(|| false).after(true));
        // La forme surchargée lit la table des marches (`CommandCitizenTriggerWalkTo:95-101`).
        static THERE: AtomicUsize = AtomicUsize::new(1);
        fn still_there() -> bool {
            THERE.load(Ordering::SeqCst) == 1
        }
        let walking = Removal::When(still_there);
        assert!(walking.should_remove());
        THERE.store(0, Ordering::SeqCst);
        assert!(!walking.should_remove(), "la cible est sortie de la table");
    }

    #[test]
    fn a_transition_that_is_both_an_event_and_a_state_transition_is_removed_from_one_list() {
        assert_eq!(unregister(true, true), Unregister::EventListOnly);
        assert_eq!(unregister(false, true), Unregister::EventList);
        assert_eq!(unregister(true, false), Unregister::StateList);
        assert_eq!(unregister(false, false), Unregister::NullKey);
        // `BasicEvent` n'a pas d'état, donc Java ne tombe pas dans le cas ; `TickingEvent`
        // en est un par construction (`TickingEvent.java:11`).
        assert_eq!(state_of(&event()), None);
    }

    #[test]
    fn six_call_sites_register_a_one_time_event_and_two_are_worker_ais() {
        assert_eq!(ONE_TIME_CALLERS.len(), 6);
        let workers = ONE_TIME_CALLERS.iter().filter(|caller| caller.worker_ai).count();
        assert_eq!(workers, 2, "AbstractEntityAIGuard.java:633 et :795");
        assert!(
            workers > 0,
            "ai::Blocking affirme qu'aucune IA de métier n'en enregistre ; deux le font"
        );
        for caller in ONE_TIME_CALLERS {
            assert!(caller.java.starts_with("core/") && caller.java.contains(".java:"));
        }
    }

    #[test]
    fn a_machine_keeps_the_name_of_every_transition_it_holds() {
        let mut machine: Machine<State, Facts> = Machine::new(State(0), 20);
        machine.add(target());
        machine.add(event());
        assert_eq!(machine.transitions().len(), 2);
        for transition in machine.transitions() {
            assert!(!name_of(transition).is_empty(), "aucun nom vide : withName n'existe pas");
        }
        assert_eq!(name_of(&machine.transitions()[0]), "startWorking");
        assert_eq!(name_of(&machine.transitions()[1]), "flee");
    }
}
