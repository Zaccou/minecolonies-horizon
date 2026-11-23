//! Le tick d'un citoyen : trois cadences dans une seule machine, et l'ordre qui
//! les départage.
//!
//! Référence Java : `CitizenAI` (`core/entity/ai/workers/CitizenAI.java`), la
//! machine d'état du citoyen, et son appelant `EntityCitizen.java:284-287`.
//!
//! **Le citoyen n'a pas de tick à lui.** Le hook qui le tickerait par entité
//! n'existe pas (`hook.rs`) : `entity_tick_pre` est global (toutes les entités,
//! chaque tick, `entity_tick_pre.rs:19`) et `general_entity_tick` ne voit que les
//! lignes d'entité **propres au mod** (`general_entity_tick.rs:19-21`) ; or le
//! citoyen du port est un `minecraft:wandering_trader` (`src/lib.rs:31-33`). C'est
//! pourquoi ce fichier prend la place du tick : une fonction que l'hôte appelle
//! quand il veut, avec le nombre de ticks écoulés.
//!
//! **Trois cadences, une machine, et deux champs.**
//!
//! | Ligne | Transition | Cadence | Produit un état ? |
//! | --- | --- | --- | --- |
//! | `:65` | `decideAiTask`, liste `EVENT` | **10** | oui, ou `null` |
//! | `:81-90` | `WORK → WORKING` | **10** | oui, `WORKING` |
//! | `:92-104` | `WORKING → WORKING`, qui tique l'IA du métier | **5** (`ENTITY_AI_TICKRATE`) | oui, `WORKING` |
//!
//! Le premier pas qui produit un état arrête le tick
//! (`TickRateStateMachine.java:74-106`), **sauf** s'il ne produit rien :
//! `decideAiTask` rend `null` quand rien ne change, `transitionToNext` rend `false`
//! pour un état nul (`BasicStateMachine.java:213-245`), et la machine continue
//! jusqu'à la liste de l'état courant.
//!
//! **Pourquoi le port garde `lastState` lui-même, et ne passe pas par
//! `crate::citizens::Machine`.** Java a **deux écrivains** : `decideAiTask` écrit
//! `state` **et** `lastState` (`:114-126`), `WORK → WORKING` n'écrit que `state`
//! (c'est un `AITarget` de plus, `:81-90`). La conséquence est mesurable et c'est
//! elle qui compte : une fois le citoyen en `WORKING`, `calculateNextState` rend
//! encore `WORK`, mais `next == lastState` (`:115`), donc `decideAiTask` rend
//! `null` et le citoyen **reste** en `WORKING` — l'IA du métier tique indéfiniment.
//! `crate::citizens::state::Machine::decide` écrit `last` à chaque changement, y
//! compris celui de `WORK → WORKING` : l'utiliser pour cette transition ferait
//! rebondir le citoyen `WORK ↔ WORKING` toutes les dix ticks, ce que Java ne fait
//! pas (mesuré : neuf tics d'IA au lieu de vingt sur cent ticks). Le port n'a pas
//! de second écrivain, donc [`Citizen`] tient les deux champs de `CitizenAI` et
//! **la règle de légalité reste** dans `CitizenState::may_become`
//! (`src/citizens/state.rs:289-302`) — rien n'est dupliqué d'autre que le
//! compteur de `lastState`. `MANQUANT.md` §10 dit ce qu'il faudrait côté
//! `citizens`.
//!
//! **Ce qui n'est pas ici.** Les six sous-IA de `minimalAI`
//! (`CitizenAI.java:68-73` : éviter un monstre, manger, errer, maladie, dormir,
//! deuil) : Java les met dans une liste que `CitizenAI` ne tique nulle part dans
//! ce fichier, et leurs 34 états internes sont le sujet de `crate::citizens`.

use crate::ai::state::ENTITY_AI_TICKRATE;
use crate::citizens::{Branch, CitizenState, Decision, IllegalTransition, Situation};
use crate::jobs::Job;

/// `CitizenAI.java:65` : la décision est prise un tick sur dix.
pub const DECIDE_TICKRATE: u32 = 10;

/// `CitizenAI.java:81-90` : `WORK` devient `WORKING` un tick sur dix.
pub const START_WORKING_TICKRATE: u32 = 10;

/// `CitizenAI.java:92-104` : l'IA du métier tique un tick sur cinq
/// (`ENTITY_AI_TICKRATE`, `src/ai/state.rs:50`).
pub const JOB_TICKRATE: u32 = ENTITY_AI_TICKRATE;

/// Les deux champs de `CitizenAI` : `state` et `lastState` (`:54`).
///
/// Deux champs et non un, parce que Java en a deux et que la différence est une
/// règle (voir le bas du module). `last` ne bouge que sur une décision
/// (`:124-126`) ; `WORK → WORKING` ne le touche pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : les deux champs de CitizenAI qui décident
pub struct Citizen {
    state: CitizenState,
    last: CitizenState,
}

impl Default for Citizen {
    fn default() -> Citizen {
        Citizen::new()
    }
}

impl Citizen {
    /// Un citoyen neuf : `IDLE`, et `lastState` `IDLE` aussi (`:54`).
    pub fn new() -> Citizen {
        Citizen {
            state: CitizenState::Idle,
            last: CitizenState::Idle,
        }
    }

    pub fn state(&self) -> CitizenState {
        self.state
    }

    /// `lastState` (`:54`), la dernière décision **retenue**, pas le dernier état.
    pub fn last(&self) -> CitizenState {
        self.last
    }

    /// **`decideAiTask`** (`:112-127`), une passe.
    ///
    /// Les trois branches, dans l'ordre de Java : une décision répétée ne change
    /// rien, sauf depuis `IDLE` où elle est réémise (`:117-120`) ; une décision
    /// neuve écrit `lastState` **avant** l'état (`:124-126`). La légalité est
    /// vérifiée par `CitizenState::may_become`, comme `Machine::decide` le fait.
    fn decide<F>(
        &mut self,
        branch: Branch,
        pick: F,
    ) -> Result<Option<Decision>, IllegalTransition>
    where
        F: FnOnce(CitizenState) -> Decision,
    {
        let decision = pick(self.last);
        let next = decision.state;
        if next == self.last {
            // `:115-121` — la décision répète `lastState`.
            if self.state == CitizenState::Idle && next != CitizenState::Idle {
                self.state.may_become(next, branch)?;
                self.state = next;
                return Ok(Some(decision));
            }
            return Ok(None);
        }
        // `:124-126` — `lastState` d'abord, l'état ensuite.
        self.state.may_become(next, branch)?;
        self.last = next;
        self.state = next;
        Ok(Some(decision))
    }

    /// `WORK → WORKING` (`:81-90`) : l'état change, `lastState` **non**.
    fn start_working(&mut self, branch: Branch) -> Result<(), IllegalTransition> {
        self.state.may_become(CitizenState::Working, branch)?;
        self.state = CitizenState::Working;
        Ok(())
    }
}

/// Ce qu'un tick de citoyen a fait, quand il a fait quelque chose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : les trois sorties de la machine du citoyen
pub enum CitizenStep {
    /// La décision a changé d'état (`:65`) : l'état et l'icône.
    Decide(Decision),
    /// `WORK` est devenu `WORKING` (`:81-90`) : l'IA du métier est remise à zéro.
    StartWorking,
    /// L'IA du métier tique (`:92-104`) : c'est `crate::ai::worker::JobAi::tick`
    /// que l'appelant doit appeler, avec la scène du métier.
    JobAi,
}

impl CitizenStep {
    /// Le module du port que ce pas appelle.
    pub fn module(self) -> &'static str {
        match self {
            CitizenStep::Decide(_) => "citizens::priority::Situation::decide",
            CitizenStep::StartWorking => "citizens::state::CitizenState::may_become",
            CitizenStep::JobAi => "ai::worker::JobAi::tick",
        }
    }

    /// La ligne Java, recopiée.
    pub fn source(self) -> &'static str {
        match self {
            CitizenStep::Decide(_) => "CitizenAI.java:65",
            CitizenStep::StartWorking => "CitizenAI.java:81-90",
            CitizenStep::JobAi => "CitizenAI.java:92-104",
        }
    }
}

/// Les trois compteurs de la machine du citoyen, dans l'état où Java les garde :
/// ils descendent à chaque **visite**, pas à chaque tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : les trois transitions à cadence de CitizenAI
pub struct CitizenCadence {
    decide: i32,
    start_working: i32,
    job: i32,
}

impl Default for CitizenCadence {
    fn default() -> CitizenCadence {
        CitizenCadence::first_of_each()
    }
}

impl CitizenCadence {
    /// Les trois au décalage zéro : chacun tire à la première visite. Java décale
    /// par le même statique que la colonie (`TickingTransition.java:53-58`), qui
    /// n'est pas reproductible ; la période, elle, l'est.
    pub fn first_of_each() -> CitizenCadence {
        CitizenCadence {
            decide: 0,
            start_working: 0,
            job: 0,
        }
    }

    /// Une cadence dont chaque compteur part de `phase` modulo sa période.
    pub fn with_phase(decide: u32, start_working: u32, job: u32) -> CitizenCadence {
        CitizenCadence {
            decide: (decide % DECIDE_TICKRATE) as i32,
            start_working: (start_working % START_WORKING_TICKRATE) as i32,
            job: (job % JOB_TICKRATE) as i32,
        }
    }

    /// Ce qui reste au compteur de la décision.
    pub fn decide_left(&self) -> i32 {
        self.decide
    }

    /// Ce qui reste au compteur de `WORK → WORKING`.
    pub fn start_working_left(&self) -> i32 {
        self.start_working
    }

    /// Ce qui reste au compteur de l'IA du métier.
    pub fn job_left(&self) -> i32 {
        self.job
    }
}

/// **Un passage de `citizenAI.tick()`** — la boucle de
/// `TickRateStateMachine.tick()` (`:74-106`) appliquée aux trois transitions de
/// `CitizenAI`.
///
/// Rend `None` quand rien n'a tiré, ou quand la décision a tiré sans changer
/// d'état — les deux cas où Java ne fait rien de visible. Une transition illégale
/// est une **erreur nommée**, pas un tick sans effet.
pub fn tick(
    cadence: &mut CitizenCadence,
    citizen: &mut Citizen,
    situation: &Situation,
    job: Option<Job>,
) -> Result<Option<CitizenStep>, IllegalTransition> {
    let branch = Branch::of(job);

    // :65 — la liste `EVENT` est examinée avant la liste de l'état courant.
    cadence.decide -= 1;
    if cadence.decide <= 0 {
        cadence.decide = DECIDE_TICKRATE as i32;
        // `decideAiTask` rend `null` quand la décision répète `lastState` : la
        // machine ne s'arrête pas et le pas suivant est examiné ce tick-ci.
        if let Some(decision) = citizen.decide(branch, |last| situation.decide(last))? {
            return Ok(Some(CitizenStep::Decide(decision)));
        }
    }

    // La liste de l'état courant : une seule des deux transitions y est.
    match citizen.state() {
        CitizenState::Work => {
            cadence.start_working -= 1;
            if cadence.start_working <= 0 {
                cadence.start_working = START_WORKING_TICKRATE as i32;
                citizen.start_working(branch)?;
                return Ok(Some(CitizenStep::StartWorking));
            }
        }
        CitizenState::Working => {
            cadence.job -= 1;
            if cadence.job <= 0 {
                cadence.job = JOB_TICKRATE as i32;
                return Ok(Some(CitizenStep::JobAi));
            }
        }
        // `FLEE`, `EATING`, `SICK`, `SLEEP`, `MOURN`, `IDLE`, `INACTIVE` : aucune
        // transition à cadence dans la machine du citoyen, seulement les sous-IA.
        _ => {}
    }

    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un citoyen embauché à la maison, à midi, en pleine forme : sa décision est
    /// `WORK` (`CitizenAI.java:250-257`).
    fn worker() -> Situation {
        Situation {
            world: crate::citizens::World::at_day_time(crate::citizens::NOON),
            ..Situation::worker([0, 64, 0])
        }
    }

    /// Un citoyen mené jusqu'à `WORKING`, par le chemin de Java.
    fn working() -> (CitizenCadence, Citizen) {
        let mut cadence = CitizenCadence::first_of_each();
        let mut citizen = Citizen::new();
        let situation = worker();
        tick(&mut cadence, &mut citizen, &situation, Some(Job::Builder)).expect("légal");
        tick(&mut cadence, &mut citizen, &situation, Some(Job::Builder)).expect("légal");
        assert_eq!(citizen.state(), CitizenState::Working);
        (cadence, citizen)
    }

    #[test]
    fn la_decision_tire_un_tick_sur_dix_et_donne_le_travail() {
        let mut cadence = CitizenCadence::first_of_each();
        let mut citizen = Citizen::new();
        let situation = worker();
        let step = tick(&mut cadence, &mut citizen, &situation, Some(Job::Builder))
            .expect("Idle -> Work est une transition légale");
        match step {
            Some(CitizenStep::Decide(decision)) => assert_eq!(decision.state, CitizenState::Work),
            other => panic!("attendu Decide, obtenu {other:?}"),
        }
        assert_eq!(citizen.state(), CitizenState::Work);
        assert_eq!(citizen.last(), CitizenState::Work, ":125 écrit lastState");
        assert_eq!(cadence.decide_left(), DECIDE_TICKRATE as i32);
        let mut decides = 0;
        for _ in 0..9 {
            if let Some(CitizenStep::Decide(_)) =
                tick(&mut cadence, &mut citizen, &situation, Some(Job::Builder)).expect("légal")
            {
                decides += 1;
            }
        }
        assert_eq!(decides, 0, "le compteur repart à dix : aucune décision avant");
    }

    #[test]
    fn du_travail_a_la_tache_sans_toucher_a_last_state() {
        let (_, citizen) = working();
        assert_eq!(citizen.state(), CitizenState::Working);
        assert_eq!(
            citizen.last(),
            CitizenState::Work,
            ":81-90 écrit l'état et pas lastState : c'est ce qui empêche le rebond"
        );
    }

    /// **Le rejeu qui compte.** Une fois en `WORKING`, la décision rend encore
    /// `WORK` mais `next == lastState` (`:115`), donc rien ne change et l'IA du
    /// métier tique un tick sur cinq : **vingt fois sur cent ticks**.
    #[test]
    fn cent_ticks_en_working_donnent_vingt_tics_d_ia_et_aucun_rebond() {
        let (mut cadence, mut citizen) = working();
        let situation = worker();
        let job = Some(Job::Builder);
        let mut job_ticks = 0;
        let mut decides = 0;
        let mut starts = 0;
        for _ in 0..100 {
            match tick(&mut cadence, &mut citizen, &situation, job).expect("légal") {
                Some(CitizenStep::JobAi) => job_ticks += 1,
                Some(CitizenStep::Decide(_)) => decides += 1,
                Some(CitizenStep::StartWorking) => starts += 1,
                None => {}
            }
        }
        assert_eq!(job_ticks, 20, "100 / 5 : ENTITY_AI_TICKRATE");
        assert_eq!(decides, 0, "next == lastState (:115) : la décision ne change rien");
        assert_eq!(starts, 0, "le citoyen n'est jamais repassé par WORK");
        assert_eq!(citizen.state(), CitizenState::Working);
        assert_eq!(citizen.last(), CitizenState::Work);
    }

    #[test]
    fn une_decision_sans_changement_laisse_passer_le_pas_suivant_dans_le_meme_tick() {
        // Un citoyen sans métier ni besoin : `calculateNextState` rend `IDLE` deux
        // fois de suite, donc `decideAiTask` rend `null` — et la machine continue
        // (`BasicStateMachine.java:213-245`).
        let mut cadence = CitizenCadence::first_of_each();
        let mut citizen = Citizen::new();
        let situation = Situation::default();
        let first =
            tick(&mut cadence, &mut citizen, &situation, None).expect("Idle -> Idle est légal");
        assert_eq!(first, None, "aucun changement d'état, donc rien de visible");
        assert_eq!(citizen.state(), CitizenState::Idle);
        assert_eq!(
            cadence.job_left(),
            0,
            "la machine a bien continué jusqu'à la liste de l'état, sans y rien trouver"
        );
    }

    #[test]
    fn le_compteur_de_l_ia_du_metier_ne_bouge_pas_hors_de_working() {
        let mut cadence = CitizenCadence::first_of_each();
        let mut citizen = Citizen::new();
        let situation = Situation::default(); // IDLE
        for _ in 0..30 {
            let _ = tick(&mut cadence, &mut citizen, &situation, None);
        }
        assert_eq!(
            cadence.job_left(),
            0,
            "jamais visité, jamais décrémenté : c'est la règle de TickRateStateMachine"
        );
        assert_eq!(
            cadence.start_working_left(),
            0,
            "la transition WORK -> WORKING n'est pas dans la liste de IDLE"
        );
    }

    #[test]
    fn les_trois_pas_nomment_leur_ligne_et_leur_module() {
        for step in [
            CitizenStep::Decide(Decision::bare(CitizenState::Idle)),
            CitizenStep::StartWorking,
            CitizenStep::JobAi,
        ] {
            assert!(step.source().starts_with("CitizenAI.java:"), "{step:?}");
            assert!(!step.module().is_empty(), "{step:?}");
        }
        assert_eq!(JOB_TICKRATE, 5, "ENTITY_AI_TICKRATE, src/ai/state.rs:50");
    }
}
