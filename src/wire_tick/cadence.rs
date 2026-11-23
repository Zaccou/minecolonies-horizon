//! La cadence : ce que la machine à états de la colonie fait tirer, et à quel tick.
//!
//! Référence Java : `core/colony/Colony.java:386-411`, la construction de
//! `colonyStateMachine`, transition par transition, plus les quatre constantes
//! d'intervalle de `api/util/constant/ColonyConstants.java` et `MAX_TICKRATE`
//! (`api/entity/ai/statemachine/tickratestatemachine/TickRateConstants.java:11`).
//!
//! **La règle que ce fichier porte, et qu'un `tick % N == 0` ne dirait pas.**
//! `TickRateStateMachine.tick()` (`TickRateStateMachine.java:74-106`) s'arrête au
//! **premier** pas qui tire : `checkTransition` rend `true` dès que la transition
//! produit un état (`BasicStateMachine.java:213-246`), et les onze transitions de
//! la colonie en produisent toutes un (`:393-411`, chacune finit sur `ACTIVE`,
//! `UNLOADED` ou `updateState`). Une colonie fait donc **au plus un pas par tick**,
//! jamais deux, et l'ordre d'inscription décide lequel.
//!
//! **Le décompte, et pas l'horloge.** `TickingTransition.countdownTicksToUpdate`
//! (`TickingTransition.java:115-118`) décrémente un compteur ; il tire quand il
//! tombe à zéro ou moins, puis se remet à `tickRate` (`TickRateStateMachine.java:118-123`).
//! Seules les transitions **visitées** descendantes le font : celles qui suivent
//! un tir dans la liste ne bougent pas ce tick-là. C'est pourquoi ce fichier
//! reproduit la boucle, et pas une division.
//!
//! **Ce qui n'est pas reproduit, et qui ne peut pas l'être.** Le compteur part de
//! `tickOffsetVariant % tickRate` (`TickingTransition.java:16`, `:53-58`), où
//! `tickOffsetVariant` est un statique global incrémenté à **chaque** transition
//! créée dans le processus, machines d'IA comprises. Sa position au moment où la
//! colonie se construit dépend de tout ce qui a été construit avant : elle n'est
//! pas reproductible. Ce qui *est* une règle, c'est que les onze transitions,
//! créées d'affilée, sont décalées de un à chaque fois (modulo leur propre
//! période). [`Cadence::first_of_each`] pose le décalage à zéro — le premier pas
//! tire au premier tick — et [`Cadence::with_phase`] prend le décalage en
//! paramètre pour qui veut rejouer une autre position.

use crate::colony_world::State;

/// Le nombre de transitions que le constructeur de `Colony` inscrit
/// (`Colony.java:393-411`), comme constante de tableau : [`Step::ALL`] en a
/// exactement autant, et un test le prouve.
pub const STEPS: usize = 11;

/// `ColonyConstants.UPDATE_SUBSCRIBERS_INTERVAL` (`ColonyConstants.java:46`) :
/// les abonnés sont recalculés toutes les secondes.
pub const UPDATE_SUBSCRIBERS_INTERVAL: u32 = 20;

/// `ColonyConstants.UPDATE_RS_INTERVAL` (`:60`) : le gestionnaire de requêtes à
/// chaque 11 ticks. Ce n'est pas un diviseur rond, et c'est voulu : les requêtes
/// ne tombent jamais toutes sur le même tick qu'un autre travail.
pub const UPDATE_RS_INTERVAL: u32 = 11;

/// `ColonyConstants.UPDATE_DAYTIME_INTERVAL` (`:64`) : le passage jour/nuit est
/// vérifié une fois par seconde.
pub const UPDATE_DAYTIME_INTERVAL: u32 = 20;

/// `ColonyConstants.CHECK_WAYPOINT_EVERY` (`:41`) : un point de passage est
/// revérifié toutes les cinq secondes, un seul par passage (`Colony.java:1231-1256`).
pub const CHECK_WAYPOINT_EVERY: u32 = 100;

/// L'intervalle du gestionnaire de travail : le littéral `20` de
/// `Colony.java:410`, la seule cadence du fichier qui ne vienne pas d'une
/// constante nommée.
pub const WORK_INTERVAL: u32 = 20;

/// Les onze transitions de la machine d'état d'une colonie, **dans l'ordre
/// d'inscription** de `Colony.java:393-411` — l'ordre qui décide, puisqu'un seul
/// pas tire par tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustif : les onze transitions ajoutées au constructeur de Colony
pub enum Step {
    /// `updateState`, la transition de l'état courant (`:393`, `:394`, `:395`) :
    /// Java en inscrit **une par état**, la seule différence étant leur décalage.
    State,
    /// `citizenManager.tickCitizenData(TICKS_SECOND * 3)` (`:396-399`).
    Citizens,
    /// `animalManager.tickAnimalData(TICKS_SECOND * 3)` (`:400-403`).
    Animals,
    /// `updateSubscribers` (`:404`).
    Subscribers,
    /// `tickRequests` (`:405`).
    Requests,
    /// `tickTravellers` (`:406`).
    Travellers,
    /// `checkDayTime` (`:407`).
    Daytime,
    /// `updateWayPoints` (`:408`).
    Waypoints,
    /// `worldTickSlow` (`:409`).
    Slow,
    /// `tickWorkManager` (`:410`).
    Work,
    /// `worldTickUnloaded` (`:411`) : le seul pas qui tourne dans `UNLOADED`.
    Unloaded,
}

impl Step {
    /// Les onze, dans l'ordre de `Colony.java:393-411`.
    pub const ALL: [Step; 11] = [
        Step::State,
        Step::Citizens,
        Step::Animals,
        Step::Subscribers,
        Step::Requests,
        Step::Travellers,
        Step::Daytime,
        Step::Waypoints,
        Step::Slow,
        Step::Work,
        Step::Unloaded,
    ];

    /// La période, en ticks, avec la ligne qui la fixe.
    pub fn period(self) -> u32 {
        match self {
            // `:393-395`, `UPDATE_STATE_INTERVAL` (`ColonyConstants.java:56`).
            Step::State => crate::manager::lifecycle::UPDATE_STATE_INTERVAL as u32,
            // `:397`, `TICKS_SECOND * 3` (`Constants.java:21`).
            Step::Citizens | Step::Animals => 3 * crate::manager_04::citizens::TICKS_SECOND as u32,
            Step::Subscribers => UPDATE_SUBSCRIBERS_INTERVAL,
            Step::Requests => UPDATE_RS_INTERVAL,
            // `:406`, `UPDATE_TRAVELING_INTERVAL` (`ColonyConstants.java:51`), déjà
            // porté comme constante nommée par `crate::manager_06`.
            Step::Travellers => crate::manager_06::UPDATE_TRAVELING_INTERVAL as u32,
            Step::Daytime => UPDATE_DAYTIME_INTERVAL,
            Step::Waypoints => CHECK_WAYPOINT_EVERY,
            // `:409` et `:411`, `MAX_TICKRATE` (`TickRateConstants.java:11`).
            Step::Slow | Step::Unloaded => crate::manager_06::COLONY_TICK as u32,
            // `:410`, le littéral nu.
            Step::Work => WORK_INTERVAL,
        }
    }

    /// La ligne Java qui inscrit ce pas, recopiée telle quelle.
    pub fn source(self) -> &'static str {
        match self {
            Step::State => "Colony.java:393-395",
            Step::Citizens => "Colony.java:396-399",
            Step::Animals => "Colony.java:400-403",
            Step::Subscribers => "Colony.java:404",
            Step::Requests => "Colony.java:405",
            Step::Travellers => "Colony.java:406",
            Step::Daytime => "Colony.java:407",
            Step::Waypoints => "Colony.java:408",
            Step::Slow => "Colony.java:409",
            Step::Work => "Colony.java:410",
            Step::Unloaded => "Colony.java:411",
        }
    }

    /// Dans quel état ce pas est dans la liste courante.
    ///
    /// `State` répond `true` partout : Java l'inscrit trois fois, une par état
    /// (`:393`, `:394`, `:395`). `Unloaded` est le seul pas de `UNLOADED`
    /// (`:411`) ; les neuf autres sont inscrits pour `ACTIVE` seulement.
    pub fn runs_in(self, state: State) -> bool {
        match self {
            Step::State => true,
            Step::Unloaded => state == State::Unloaded,
            _ => state == State::Active,
        }
    }

    /// Le nom du module que ce pas appelle, pour un journal de tick lisible.
    pub fn module(self) -> &'static str {
        match self {
            Step::State => "manager::lifecycle (updateState) + colony_world::guard",
            Step::Citizens => "manager_04::citizens + citizens::needs",
            Step::Animals => "manager_03::animal",
            Step::Subscribers => "manager_04::subscribers",
            Step::Requests => "manager_07::requestmanager",
            Step::Travellers => "manager_06::travelling",
            Step::Daytime => "colony_world::guard (jour/nuit) + citizens",
            Step::Waypoints => "colony_world (points de passage)",
            Step::Slow => "les treize de SlowStep::ALL, dans l'ordre (mod.rs)",
            Step::Work => "manager_08::work::tick",
            Step::Unloaded => "colony_world::guard (rien à écrire)",
        }
    }

    /// L'index dans [`Step::ALL`], pour les tableaux de la cadence.
    pub fn index(self) -> usize {
        Step::ALL.iter().position(|step| *step == self).unwrap_or(0)
    }
}

/// Les onze compteurs de `TickingTransition.ticksToUpdate`, et la boucle qui les
/// fait descendre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : onze compteurs, un par transition de la colonie
pub struct Cadence {
    left: [i32; STEPS],
}

impl Default for Cadence {
    fn default() -> Cadence {
        Cadence::first_of_each()
    }
}

impl Cadence {
    /// Toutes les transitions au décalage zéro : chacune tire au premier tick, puis
    /// à sa période. C'est la position que le port choisit, et elle est nommée
    /// plutôt que devinée.
    pub fn first_of_each() -> Cadence {
        Cadence {
            left: [0; STEPS],
        }
    }

    /// Le décalage de chaque transition, dans l'ordre de [`Step::ALL`] : Java tire
    /// le sien de `tickOffsetVariant % tickRate` (`TickingTransition.java:53-58`),
    /// et le port le prend en paramètre parce que la valeur de Java dépend de tout
    /// ce que le processus a construit avant la colonie.
    pub fn with_phase(phase: [u32; STEPS]) -> Cadence {
        let mut left = [0i32; STEPS];
        for (index, step) in Step::ALL.iter().enumerate() {
            left[index] = (phase[index] % step.period()) as i32;
        }
        Cadence { left }
    }

    /// **Un passage de `TickRateStateMachine.tick()`** (`:74-106`), pour l'état
    /// courant : les pas de cet état, dans l'ordre d'inscription, chacun décrémenté
    /// puis tiré s'il est arrivé à zéro — et le premier tir arrête la boucle.
    ///
    /// Ce que la boucle ne fait pas, exactement comme Java : les pas qui suivent un
    /// tir ne sont ni décrémentés ni examinés ce tick-là.
    pub fn tick(&mut self, state: State) -> Option<Step> {
        for step in Step::ALL {
            if !step.runs_in(state) {
                continue; // hors de la liste de l'état courant
            }
            let index = step.index();
            self.left[index] -= 1;
            if self.left[index] > 0 {
                continue;
            }
            self.left[index] = step.period() as i32;
            return Some(step);
        }
        None
    }

    /// Ce qu'il reste au compteur d'un pas avant son prochain tir. Sert au
    /// diagnostic et aux tests ; un appel ne le fait pas descendre.
    pub fn left(&self, step: Step) -> i32 {
        self.left[step.index()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_periodes_sont_celles_de_java_et_chaque_pas_nomme_sa_ligne() {
        assert_eq!(Step::ALL.len(), STEPS, "onze transitions dans Colony.java:393-411");
        assert_eq!(Step::State.period(), 100, "ColonyConstants.java:56");
        assert_eq!(Step::Citizens.period(), 60, "Colony.java:397, TICKS_SECOND * 3");
        assert_eq!(Step::Animals.period(), 60, "Colony.java:401");
        assert_eq!(Step::Subscribers.period(), 20, "ColonyConstants.java:46");
        assert_eq!(Step::Requests.period(), 11, "ColonyConstants.java:60");
        assert_eq!(Step::Travellers.period(), 20, "ColonyConstants.java:51");
        assert_eq!(Step::Daytime.period(), 20, "ColonyConstants.java:64");
        assert_eq!(Step::Waypoints.period(), 100, "ColonyConstants.java:41");
        assert_eq!(Step::Slow.period(), 500, "TickRateConstants.java:11");
        assert_eq!(Step::Work.period(), 20, "Colony.java:410");
        assert_eq!(Step::Unloaded.period(), 500, "Colony.java:411");
        for step in Step::ALL {
            assert!(step.source().starts_with("Colony.java:"), "{step:?}");
            assert!(!step.module().is_empty(), "{step:?}");
        }
    }

    #[test]
    fn un_seul_pas_tire_par_tick_meme_quand_plusieurs_sont_dus() {
        // Toutes les périodes valent 1 sauf le travail : trois pas sont dus au
        // premier tick, et un seul doit sortir.
        let mut cadence = Cadence {
            left: [0; STEPS],
        };
        let fired = cadence.tick(State::Active).expect("le premier pas tire");
        assert_eq!(fired, Step::State, "l'ordre d'inscription décide");
        assert_eq!(cadence.left(Step::Citizens), 0, "pas visité, donc intact");
        // Le tick suivant : State est reparti à 100, Citizens tire enfin.
        assert_eq!(cadence.tick(State::Active), Some(Step::Citizens));
    }

    #[test]
    fn inactive_ne_fait_tirer_que_la_decision_d_etat() {
        let mut cadence = Cadence::first_of_each();
        for _ in 0..1_000 {
            if let Some(step) = cadence.tick(State::Inactive) {
                assert_eq!(step, Step::State, "INACTIVE n'a que :393");
            }
        }
    }

    #[test]
    fn unloaded_tire_la_decision_d_etat_et_le_tick_lent_uniquement() {
        let mut seen = Vec::new();
        let mut cadence = Cadence::first_of_each();
        for _ in 0..2_000 {
            if let Some(step) = cadence.tick(State::Unloaded) {
                assert!(
                    matches!(step, Step::State | Step::Unloaded),
                    "{step:?} n'est pas dans la liste de UNLOADED"
                );
                seen.push(step);
            }
        }
        assert!(seen.contains(&Step::Unloaded), ":411 doit tourner");
        assert!(!seen.contains(&Step::Work), ":410 est réservé à ACTIVE");
    }

    /// **N ticks sur des faits fixes : la suite attendue.**
    ///
    /// Deux comptes sont exacts et le test les exige : `State` (premier de sa
    /// liste, donc jamais retardé) et `Unloaded` (deuxième d'une liste de deux, son
    /// retard est exactement d'un tick). Les pas qui se disputent les mêmes ticks
    /// sont bornés, pas chiffrés : un pas retardé repart de sa période au moment où
    /// il tire enfin, donc son compte dérive vers le bas et Java dérive pareil. Une
    /// borne juste vaut mieux qu'un chiffre inventé.
    #[test]
    fn sur_cinq_mille_ticks_chaque_pas_tire_a_sa_periode() {
        let ticks = 5_000u32;

        let mut counts = [0u32; STEPS];
        let mut cadence = Cadence::first_of_each();
        for _ in 0..ticks {
            if let Some(step) = cadence.tick(State::Active) {
                counts[step.index()] += 1;
            }
        }
        assert_eq!(counts[Step::State.index()], 50, "5 000 / 100, sans retard possible");
        // Deux bornes, toutes deux démontrables : un pas ne peut pas tirer plus
        // souvent que sa période (il repart de `tickRate` à chaque tir), et aucun
        // n'est affamé au point de ne jamais tirer en 5 000 ticks. Le chiffre exact
        // des pas qui se disputent un tick n'est pas une règle : un pas retardé
        // repart de sa période quand il tire enfin, donc son compte dérive vers le
        // bas — Java dérive pareil, et c'est l'exactitude de `State` (jamais
        // retardé, premier de sa liste) qui prouve la boucle.
        let mut offenders = Vec::new();
        // `Step::Unloaded` est hors de la liste de `ACTIVE` (`Colony.java:411`),
        // il ne peut pas tirer ici : le test ne l'attend pas.
        for step in Step::ALL.into_iter().filter(|step| step.runs_in(State::Active)) {
            let nominal = ticks / step.period();
            let got = counts[step.index()];
            if got > nominal + 1 {
                offenders.push(format!("{step:?}: {got} tirs pour {nominal} dus"));
            }
            if got == 0 {
                offenders.push(format!("{step:?}: jamais tiré en {ticks} ticks"));
            }
        }
        assert!(offenders.is_empty(), "{offenders:?}");
        let total: u32 = counts.iter().sum();
        assert!(total <= ticks, "un pas par tick au plus");

        let mut counts = [0u32; STEPS];
        let mut cadence = Cadence::first_of_each();
        for _ in 0..ticks {
            if let Some(step) = cadence.tick(State::Unloaded) {
                counts[step.index()] += 1;
            }
        }
        assert_eq!(counts[Step::State.index()], 50);
        assert_eq!(counts[Step::Unloaded.index()], 10, "5 000 / 500, un tick de retard");
        assert_eq!(
            counts.iter().sum::<u32>(),
            60,
            "aucun autre pas ne tourne dans UNLOADED"
        );
    }

    /// Le décalage de Java (`TickingTransition.java:53-58`) retarde le premier tir
    /// d'un pas sans toucher à sa période. Le chiffre exact du premier tick dépend
    /// de tous les pas qui passent avant lui, donc le test compare deux cadences au
    /// lieu d'affirmer un tick.
    #[test]
    fn le_decalage_retarde_le_premier_tir_du_pas() {
        let first_work = |phase: u32| {
            let mut phases = [0u32; STEPS];
            phases[Step::Work.index()] = phase;
            let mut cadence = Cadence::with_phase(phases);
            assert_eq!(cadence.left(Step::Work), phase as i32);
            (1..=400)
                .find(|_| cadence.tick(State::Active) == Some(Step::Work))
                .expect("Work tire dans les 400 ticks")
        };
        assert!(
            first_work(7) > first_work(0),
            "le compteur part plus haut, donc le tir arrive plus tard"
        );
    }
}
