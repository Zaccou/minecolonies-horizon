//! La règle de sélection elle-même : qui démarre, qui s'arrête, et pourquoi.
//!
//! Java référence : `api/entity/CustomGoalSelector.java:200-240` (`tick`), `:181-192`
//! (`isPreemptedByAll`), `:160-173` (`goalContainsDisabledFlag`), `:132-152`
//! (`addGoal`/`removeGoal`), `:99-127` (`importFrom`), `:253-292` (les drapeaux).
//!
//! Une tique de `tick()` fait **trois** choses, dans cet ordre, et l'ordre compte :
//!
//! 1. **arrêter** les buts en cours qui ne peuvent plus continuer (`:211-214`) —
//!    un drapeau désactivé, ou `canContinueToUse()` faux ;
//! 2. **démarrer** les buts qui le veulent (`:217-227`) — mais seulement quand
//!    `counter == 1` (`:217`), c'est-à-dire une tique sur quatre ;
//! 3. **tiquer** les buts en cours (`:229-232`) — y compris celui qui vient de
//!    démarrer à l'étape 2, puisque `:229` relit `isRunning()`.
//!
//! Les trois sont reproduites ici dans cet ordre, et [`Trace`] rend l'ordre
//! observable : une liste d'[`Event`] apparaît dans le même ordre que les appels
//! Java.
//!
//! ## Ce qui décide
//!
//! **La priorité est un entier, plus petit = plus fort** — `canBeReplacedBy`
//! (`:186`) n'est vrai que si `other.priority < this.priority`, donc strictement.
//! Deux buts de même priorité ne se remplacent jamais : le premier en cours garde
//! la place, et si aucun ne tourne, le premier **visité** démarre (l'ordre
//! d'itération de `:207`, c'est-à-dire l'ordre d'enregistrement).
//!
//! **Un but par drapeau** (`:40`) : `isPreemptedByAll` ne regarde que les drapeaux
//! que le candidat réclame (`:186`), et refuse dès qu'un détenteur en cours d'un
//! de ces drapeaux ne se laisse pas remplacer. Un but qui ne réclame rien ne peut
//! donc jamais être bloqué — et, symétriquement, n'empêche jamais personne.
//!
//! **Un but sans drapeau est hors du mécanisme** : `:218` le fait démarrer sur son
//! seul `canUse()`, sans consulter le tableau, et `:211` ne peut l'arrêter que par
//! `canContinueToUse()`. C'est le cas réel d'`EntityAIInteractToggleAble`
//! (`table::GoalKind::InteractToggleAble`) et d'`EntityMercenaryAI`.
//!
//! ## Les refus nommés
//!
//! Java ne dit jamais pourquoi un but n'a pas démarré : `:218` est une expression
//! booléenne. Cette portage attache un [`Refusal`] à chaque candidat écarté. Un
//! refus **ne change aucune décision** — les mêmes buts démarrent et s'arrêtent
//! qu'en Java — il change seulement ce qu'on peut en dire.
//!
//! ## Ce que le port ne fait pas comme Java, et pourquoi
//!
//! - `importFrom` (`:118`) **partage** le set de l'ancien sélecteur : deux champs,
//!   une seule instance. Un [`Selector`] Rust n'a pas d'alias sans `Rc` : la copie
//!   est explicite, et la conséquence est mesurée par un test (ajouter un but après
//!   l'import ne l'ajoute pas à la source, alors qu'en Java si).
//! - `removeGoal` (`:142-152`) laisse `flagGoalsArray` désigner le but retiré. Le
//!   port **efface** la case : le but est arrêté, donc `isRunning()` est faux et
//!   `isPreemptedByAll` l'ignorait déjà (`:186`) — la seule différence serait une
//!   référence morte, et aucun test ne peut l'observer autrement qu'en lisant le
//!   tableau.

use super::flags::{Flag, Flags, FLAG_COUNT};
use super::table::{GoalKind, Registration};
/// L'identité d'un `Goal` Java : l'objet, pas la ligne de table.
///
/// Deux entrées peuvent désigner le même `Goal` — `addGoal` (`:135`) crée un
/// `WrappedGoal` neuf à chaque appel, mais le `Goal` reste le même, et son état
/// `isRunning` est dans le `Goal`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GoalId(pub u16);

/// L'identité d'un `WrappedGoal` : une ligne de table, une entrée.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntryId(pub u16);

/// Un `WrappedGoal` : priorité, but, drapeaux, source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Cette entrée.
    pub id: EntryId,
    /// Le but qu'elle enveloppe.
    pub goal: GoalId,
    /// La clé `addGoal` (`:135`).
    pub priority: i32,
    /// Ce que le but réclame (`Goal.getFlags()`).
    pub flags: Flags,
    /// `Goal.isInterruptable()` : faux, et aucun but ne peut le remplacer, même
    /// plus fort — c'est la première moitié de `canBeReplacedBy` que `:186`
    /// appelle sans la nommer.
    ///
    /// MineColonies ne la redéfinit nulle part (`grep isInterruptable` sur
    /// `src/main/java` : zéro occurrence), donc toutes les lignes des tables
    /// mesurées sont interruptibles ; une déclaration de mod, elle, peut dire non
    /// ([`mod_api::Goal::is_interruptable`]).
    pub interruptable: bool,
    /// Le genre de but, quand l'entrée vient d'une [`super::table`].
    pub kind: Option<GoalKind>,
    /// `fichier.java:ligne`.
    pub java: &'static str,
}

/// Ce qu'un but répond à `canUse()` (`:218`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: Java answers true/false; a vanished target is a false worth naming
pub enum Use {
    /// `true` — il veut démarrer.
    Ready,
    /// `false` — pas maintenant.
    NotReady,
    /// `false`, et la raison est que sa cible n'existe plus : `TargetGoal.canUse()`
    /// exige une cible vivante, un `NearestAttackableTargetGoal` dont la cible est
    /// morte répond `false`. Même décision que [`Use::NotReady`], refus différent.
    TargetGone,
}

impl Use {
    /// La réponse booléenne que Java lit.
    pub const fn as_bool(self) -> bool {
        matches!(self, Use::Ready)
    }
}

/// Ce que le monde répond d'un but pour une tique.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    /// De quel but il s'agit.
    pub goal: GoalId,
    /// `canUse()`.
    pub can_use: Use,
    /// `canContinueToUse()` (`:211`).
    pub can_continue: bool,
}

impl Row {
    /// Le but veut démarrer et peut continuer.
    pub const fn ready(goal: GoalId) -> Row {
        Row {
            goal,
            can_use: Use::Ready,
            can_continue: true,
        }
    }

    /// Le but ne veut pas démarrer, et ne peut pas continuer.
    pub const fn not_ready(goal: GoalId) -> Row {
        Row {
            goal,
            can_use: Use::NotReady,
            can_continue: false,
        }
    }

    /// Le but ne veut pas démarrer parce que sa cible a disparu.
    pub const fn target_gone(goal: GoalId) -> Row {
        Row {
            goal,
            can_use: Use::TargetGone,
            can_continue: false,
        }
    }

    /// Le but veut démarrer et accepte de continuer, mais on veut le voir
    /// s'arrêter pour une autre raison (un drapeau désactivé).
    pub const fn ready_but(goal: GoalId, can_continue: bool) -> Row {
        Row {
            goal,
            can_use: Use::Ready,
            can_continue,
        }
    }
}

/// Les réponses d'une tique, une ligne par but observé.
///
/// Un but **sans ligne** est un but dont on ne sait rien : il ne démarre pas et,
/// s'il tournait, il s'arrête — c'est la seule lecture sûre, et elle produit
/// [`Refusal::NoObservation`] plutôt qu'un silence. Java n'a pas ce cas : tout
/// `Goal` répond toujours à `canUse()`.
#[derive(Clone, Copy, Debug)]
pub struct Report<'a> {
    rows: &'a [Row],
}

impl<'a> Report<'a> {
    /// Les réponses de cette tique.
    pub const fn new(rows: &'a [Row]) -> Report<'a> {
        Report { rows }
    }

    /// Aucun but n'est observé : tout ce qui tourne s'arrête, rien ne démarre.
    pub const fn empty() -> Report<'a> {
        Report { rows: &[] }
    }

    /// La ligne d'un but, s'il y en a une.
    pub fn row(&self, goal: GoalId) -> Option<&Row> {
        self.rows.iter().find(|row| row.goal == goal)
    }

    /// `canUse()`, avec le défaut « pas d'observation = non ».
    pub fn can_use(&self, goal: GoalId) -> Use {
        self.row(goal).map(|row| row.can_use).unwrap_or(Use::NotReady)
    }

    /// `canContinueToUse()`, avec le défaut « pas d'observation = non ».
    pub fn can_continue(&self, goal: GoalId) -> bool {
        self.row(goal).map(|row| row.can_continue).unwrap_or(false)
    }

    /// Vrai si ce but a une ligne.
    pub fn observes(&self, goal: GoalId) -> bool {
        self.row(goal).is_some()
    }
}

/// Pourquoi un but en cours s'est arrêté.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three stop sites of `tick` (`:211-214`, `:223`)
pub enum StopReason {
    /// Un de ses drapeaux est désactivé (`:211`).
    FlagDisabled(Flag),
    /// `canContinueToUse()` est faux (`:211`).
    CannotContinue,
    /// Un but qui démarre réclame son drapeau (`:223`).
    Replaced,
}

/// Pourquoi un but n'a pas démarré.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the four ways `:218` can be false, plus the missing answer
pub enum Refusal {
    /// Il tourne déjà : `:217` exige `!isRunning()`. Diagnostic seulement, Java
    /// saute le but sans rien évaluer.
    AlreadyRunning,
    /// Un de ses drapeaux est désactivé (`goalContainsDisabledFlag`, `:218`).
    FlagDisabled(Flag),
    /// Un but en cours de priorité inférieure ou égale tient un de ses drapeaux
    /// (`isPreemptedByAll`, `:181-192`).
    Blocked {
        /// Le but qui bloque.
        goal: GoalId,
        /// Sa priorité — plus petite que celle du candidat, ou égale.
        priority: i32,
    },
    /// `canUse()` a répondu faux.
    NotReady,
    /// `canUse()` a répondu faux parce que la cible a disparu.
    TargetGone,
    /// Aucune observation pour ce but : le port ne suppose pas, il refuse.
    NoObservation,
}

/// Un événement d'une tique, dans l'ordre où Java l'aurait produit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: start, stop, tick, and the port's refusal
pub enum Event {
    /// `stop()`, puis la raison.
    Stopped {
        /// L'entrée arrêtée.
        entry: EntryId,
        /// Son but.
        goal: GoalId,
        /// Pourquoi.
        reason: StopReason,
    },
    /// `start()` (`:226`).
    Started {
        /// L'entrée démarrée.
        entry: EntryId,
        /// Son but.
        goal: GoalId,
    },
    /// `tick()` (`:231`).
    Ticked {
        /// L'entrée tiquée.
        entry: EntryId,
        /// Son but.
        goal: GoalId,
    },
    /// Le port n'a pas démarré cette entrée, et dit pourquoi.
    Refused {
        /// L'entrée écartée.
        entry: EntryId,
        /// Son but.
        goal: GoalId,
        /// Pourquoi.
        reason: Refusal,
    },
}

/// Ce qu'une tique a produit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Trace {
    /// Le numéro de la tique, à partir de 1.
    pub tick: u64,
    /// La valeur de `counter` **après** incrément (`:205`), avant remise à zéro.
    pub counter: u8,
    /// Les événements, dans l'ordre.
    pub events: Vec<Event>,
}

impl Trace {
    /// Les buts démarrés, dans l'ordre de démarrage.
    pub fn started(&self) -> Vec<GoalId> {
        self.events
            .iter()
            .filter_map(|event| match event {
                Event::Started { goal, .. } => Some(*goal),
                _ => None,
            })
            .collect()
    }

    /// Les buts arrêtés, avec leur raison.
    pub fn stopped(&self) -> Vec<(GoalId, StopReason)> {
        self.events
            .iter()
            .filter_map(|event| match event {
                Event::Stopped { goal, reason, .. } => Some((*goal, *reason)),
                _ => None,
            })
            .collect()
    }

    /// Le refus qui concerne un but, s'il y en a un.
    pub fn refusal(&self, goal: GoalId) -> Option<Refusal> {
        self.events.iter().find_map(|event| match event {
            Event::Refused {
                goal: event_goal,
                reason,
                ..
            } if *event_goal == goal => Some(*reason),
            _ => None,
        })
    }

    /// Les buts tiqués, dans l'ordre.
    pub fn ticked(&self) -> Vec<GoalId> {
        self.events
            .iter()
            .filter_map(|event| match event {
                Event::Ticked { goal, .. } => Some(*goal),
                _ => None,
            })
            .collect()
    }
}

/// Le sélecteur : ce que `new CustomGoalSelector(...)` construit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selector {
    /// `availableGoals` (`:47`), dans l'ordre d'enregistrement.
    entries: Vec<Entry>,
    /// Les buts dont `isRunning()` est vrai.
    running: Vec<GoalId>,
    /// `flagGoalsArray` (`:42`) : une entrée par drapeau. `None` est le `DUMMY`
    /// (`:23-37`), dont la seule propriété utile est `isRunning() == false` — et
    /// `DUMMY` ne peut pas démarrer (`canUse() == false`, `:28`).
    flag_goals: [Option<EntryId>; FLAG_COUNT],
    /// `disabledFlagsArray` (`:57`).
    disabled: [bool; FLAG_COUNT],
    /// `counter` (`:67`).
    counter: u8,
    next_entry: u16,
    next_goal: u16,
    ticks: u64,
}

impl Default for Selector {
    fn default() -> Selector {
        Selector::new()
    }
}

impl Selector {
    /// Un sélecteur vide — le constructeur `:87-97`, qui remplit le tableau de
    /// `DUMMY`.
    pub fn new() -> Selector {
        Selector {
            entries: Vec::new(),
            running: Vec::new(),
            flag_goals: [None; FLAG_COUNT],
            disabled: [false; FLAG_COUNT],
            counter: 0,
            next_entry: 0,
            next_goal: 0,
            ticks: 0,
        }
    }

    /// Un sélecteur qui enregistre les lignes d'une table, dans l'ordre.
    ///
    /// L'identité d'un but est **l'indice de sa ligne** : c'est ce qui rend une
    /// trace lisible contre `table::CITIZEN`.
    pub fn from_table(table: &[Registration]) -> Selector {
        let mut selector = Selector::new();
        for (index, row) in table.iter().enumerate() {
            // L'identité d'un but est l'indice de sa ligne, en `u16` : une table
            // plus longue que 65 535 lignes n'a pas de sens ici (les quatre
            // mesurées en ont 5, 6, 8 et 2).
            debug_assert!(index <= u16::MAX as usize);
            let goal = GoalId(index as u16);
            selector.push(goal, row.priority, row.kind.flags(), row.java, Some(row.kind));
        }
        selector.next_goal = table.len() as u16;
        selector
    }

    fn push(
        &mut self,
        goal: GoalId,
        priority: i32,
        flags: Flags,
        java: &'static str,
        kind: Option<GoalKind>,
    ) -> EntryId {
        let id = EntryId(self.next_entry);
        self.next_entry += 1;
        self.entries.push(Entry {
            id,
            goal,
            priority,
            flags,
            interruptable: true,
            kind,
            java,
        });
        id
    }

    /// `addGoal(int priority, Goal task)` (`:133-136`) pour un but neuf.
    ///
    /// Chaque appel crée une entrée neuve, comme `:135` crée un `WrappedGoal`.
    pub fn add_goal(&mut self, priority: i32, flags: Flags) -> EntryId {
        let goal = GoalId(self.next_goal);
        self.next_goal += 1;
        self.push(goal, priority, flags, "CustomGoalSelector.java:135", None)
    }

    /// `addGoal` sur un `Goal` déjà enregistré : deux entrées, un seul état
    /// `isRunning` — c'est ce que `:135` permet sans le dire.
    pub fn add_goal_for(&mut self, goal: GoalId, priority: i32, flags: Flags) -> EntryId {
        self.push(goal, priority, flags, "CustomGoalSelector.java:135", None)
    }

    /// `Goal.isInterruptable()` posé sur une entrée déjà enregistrée —
    /// `canBeReplacedBy` (`:186`) le lit.
    pub fn set_interruptable(&mut self, id: EntryId, interruptable: bool) {
        if let Some(entry) = self.entries.iter_mut().find(|entry| entry.id == id) {
            entry.interruptable = interruptable;
        }
    }

    /// `removeGoal(Goal task)` (`:141-152`) : arrête **toutes** les entrées de ce
    /// but et les retire.
    ///
    /// Java n'efface pas `flagGoalsArray` ; le port l'efface (en-tête, « Ce que le
    /// port ne fait pas comme Java »).
    pub fn remove_goal(&mut self, goal: GoalId) -> Vec<EntryId> {
        let removed: Vec<EntryId> = self
            .entries
            .iter()
            .filter(|entry| entry.goal == goal)
            .map(|entry| entry.id)
            .collect();
        if removed.is_empty() {
            return removed;
        }
        self.stop_goal(goal);
        for flag in Flag::ALL {
            if let Some(holder) = self.flag_goals[flag.ordinal()] {
                if removed.contains(&holder) {
                    self.flag_goals[flag.ordinal()] = None;
                }
            }
        }
        self.entries.retain(|entry| entry.goal != goal);
        removed
    }

    /// `importFrom(GoalSelector selector)` (`:104-127`) : reprendre les buts, les
    /// drapeaux tenus et l'état de l'ancien sélecteur.
    ///
    /// Les drapeaux désactivés ne sont que **posés** (`:123-126`) : un drapeau déjà
    /// désactivé ici le reste.
    pub fn import_from(&mut self, old: &Selector) {
        self.entries = old.entries.clone();
        self.next_entry = old.next_entry;
        self.next_goal = old.next_goal;
        self.flag_goals = old.flag_goals;
        self.running = old.running.clone();
        for flag in Flag::ALL {
            if old.disabled[flag.ordinal()] {
                self.disabled[flag.ordinal()] = true;
            }
        }
    }

    /// Les entrées, dans l'ordre d'enregistrement.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// Une entrée par son identité.
    pub fn entry(&self, id: EntryId) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    /// `getRunningGoals()` (`:247-251`) : les entrées dont le but tourne.
    pub fn running_entries(&self) -> impl Iterator<Item = &Entry> + '_ {
        let running = &self.running;
        self.entries
            .iter()
            .filter(move |entry| running.contains(&entry.goal))
    }

    /// Vrai si ce but tourne — `WrappedGoal.isRunning()`.
    pub fn is_running(&self, goal: GoalId) -> bool {
        self.running.contains(&goal)
    }

    /// Le but qui tient un drapeau (`flagGoalsArray`), s'il y en a un.
    pub fn holder(&self, flag: Flag) -> Option<&Entry> {
        self.flag_goals[flag.ordinal()].and_then(|id| self.entry(id))
    }

    /// `disableControlFlag(Flag)` (`:258-262`) : le prochain `tick` arrêtera.
    pub fn disable_control_flag(&mut self, flag: Flag) {
        self.disabled[flag.ordinal()] = true;
    }

    /// `enableControlFlag(Flag)` (`:269-273`).
    pub fn enable_control_flag(&mut self, flag: Flag) {
        self.disabled[flag.ordinal()] = false;
    }

    /// `setControlFlag(Flag, boolean)` (`:281-292`).
    pub fn set_control_flag(&mut self, flag: Flag, enabled: bool) {
        if enabled {
            self.enable_control_flag(flag);
        } else {
            self.disable_control_flag(flag);
        }
    }

    /// Vrai si `flag` est désactivé.
    pub fn is_disabled(&self, flag: Flag) -> bool {
        self.disabled[flag.ordinal()]
    }

    /// `goalContainsDisabledFlag` (`:160-173`), en nommant le drapeau trouvé.
    pub fn disabled_flag_of(&self, flags: Flags) -> Option<Flag> {
        flags.iter().find(|flag| self.is_disabled(*flag))
    }

    /// La valeur du compteur de tiques (`:67`), telle qu'elle est **entre** deux
    /// tiques : `0`..=`3`.
    pub fn counter(&self) -> u8 {
        self.counter
    }

    /// Le nombre de tiques jouées.
    pub fn ticks(&self) -> u64 {
        self.ticks
    }

    /// `tick()` (`:199-240`).
    pub fn tick(&mut self, report: &Report) -> Trace {
        // `counter++` (`:205`), avant tout le reste.
        self.counter = self.counter.wrapping_add(1);
        self.ticks += 1;
        let mut trace = Trace {
            tick: self.ticks,
            counter: self.counter,
            events: Vec::new(),
        };
        // `:217` : un but ne peut démarrer qu'avec `counter == 1`.
        let starting = self.counter == 1;

        // `new ArrayList<>(availableGoals)` (`:207`) : la liste est figée pour la
        // tique. Rien ne peut l'ajouter ou la retirer ici, mais l'itération sur une
        // copie est ce que le fichier fait.
        let snapshot: Vec<EntryId> = self.entries.iter().map(|entry| entry.id).collect();

        for id in snapshot {
            // `entry()` relit l'entrée : impossible de la tenir empruntée pendant
            // qu'on modifie `running` et `flag_goals`.
            let entry = match self.entry(id) {
                Some(entry) => *entry,
                None => continue,
            };
            let has_flags = !entry.flags.is_empty();

            // 1. `:211-214` — arrêt. `(hasFlags && disabled) || !canContinue`, dans
            // cet ordre : si un drapeau est désactivé, `canContinueToUse()` n'est
            // même pas appelé.
            if self.is_running(entry.goal) {
                let reason = if has_flags {
                    self.disabled_flag_of(entry.flags).map(StopReason::FlagDisabled)
                } else {
                    None
                };
                let reason = match reason {
                    Some(reason) => Some(reason),
                    None if !report.can_continue(entry.goal) => Some(StopReason::CannotContinue),
                    None => None,
                };
                if let Some(reason) = reason {
                    self.stop_goal(entry.goal);
                    trace.events.push(Event::Stopped {
                        entry: entry.id,
                        goal: entry.goal,
                        reason,
                    });
                }
            }

            // 2. `:217-227` — démarrage.
            self.consider_start(entry, has_flags, report, starting, &mut trace);

            // 3. `:229-232` — tique des buts en cours, y compris celui qui vient
            // de démarrer.
            self.tick_if_running(entry, &mut trace);
        }

        // `:235-238`
        if self.counter > 3 {
            self.counter = 0;
        }

        trace
    }

    /// La branche `if (counter == 1 && !currentGoal.isRunning() && (...))` de
    /// `:217-227`, avec un refus nommé par cas.
    fn consider_start(
        &mut self,
        entry: Entry,
        has_flags: bool,
        report: &Report,
        starting: bool,
        trace: &mut Trace,
    ) {
        if !starting {
            return;
        }
        if self.is_running(entry.goal) {
            // `:217` exige `!isRunning()`. Diagnostique seulement : Java n'évalue
            // même pas `canUse()`.
            if report.can_use(entry.goal) == Use::Ready {
                trace.events.push(Event::Refused {
                    entry: entry.id,
                    goal: entry.goal,
                    reason: Refusal::AlreadyRunning,
                });
            }
            return;
        }

        // `:218` : `(!hasFlags && canUse()) || (!disabled && preemptedByAll && canUse())`
        let refusal = if has_flags {
            if let Some(flag) = self.disabled_flag_of(entry.flags) {
                Some(Refusal::FlagDisabled(flag))
            } else if let Some(blocker) = self.blocker_of(&entry) {
                Some(Refusal::Blocked {
                    goal: blocker.goal,
                    priority: blocker.priority,
                })
            } else {
                match report.can_use(entry.goal) {
                    Use::Ready => None,
                    Use::NotReady => Some(if report.observes(entry.goal) {
                        Refusal::NotReady
                    } else {
                        Refusal::NoObservation
                    }),
                    Use::TargetGone => Some(Refusal::TargetGone),
                }
            }
        } else {
            // Le but sans drapeau ne consulte ni les drapeaux désactivés ni le
            // tableau : c'est la première moitié de `:218`.
            match report.can_use(entry.goal) {
                Use::Ready => None,
                Use::NotReady => Some(if report.observes(entry.goal) {
                    Refusal::NotReady
                } else {
                    Refusal::NoObservation
                }),
                Use::TargetGone => Some(Refusal::TargetGone),
            }
        };

        match refusal {
            None => self.start(entry, trace),
            Some(reason) => trace.events.push(Event::Refused {
                entry: entry.id,
                goal: entry.goal,
                reason,
            }),
        }
    }

    /// `isPreemptedByAll` (`:181-192`), en rendant le bloqueur au lieu d'un
    /// booléen.
    fn blocker_of(&self, candidate: &Entry) -> Option<Entry> {
        // `for (int i = 0; i < FLAG_COUNT; i++)` et
        // `goal1.getFlags().contains(Flag.values()[i])` (`:183-186`) : on itère
        // les quatre drapeaux, et seuls ceux du candidat comptent.
        for flag in candidate.flags.iter() {
            let holder = match self.flag_goals[flag.ordinal()] {
                Some(id) => self.entry(id).copied(),
                None => None,
            };
            if let Some(holder) = holder {
                if self.is_running(holder.goal) && !can_be_replaced_by(&holder, candidate) {
                    return Some(holder);
                }
            }
        }
        None
    }

    /// `:220-226` : arrêter les détenteurs des drapeaux, les prendre, démarrer.
    fn start(&mut self, entry: Entry, trace: &mut Trace) {
        let mut already_stopped: Vec<GoalId> = Vec::new();
        for flag in entry.flags.iter() {
            let holder = match self.flag_goals[flag.ordinal()] {
                Some(id) => self.entry(id).copied(),
                None => None,
            };
            if let Some(holder) = holder {
                if self.is_running(holder.goal) && !already_stopped.contains(&holder.goal) {
                    self.stop_goal(holder.goal);
                    already_stopped.push(holder.goal);
                    trace.events.push(Event::Stopped {
                        entry: holder.id,
                        goal: holder.goal,
                        reason: StopReason::Replaced,
                    });
                }
            }
            self.flag_goals[flag.ordinal()] = Some(entry.id);
        }
        if !self.is_running(entry.goal) {
            self.running.push(entry.goal);
        }
        trace.events.push(Event::Started {
            entry: entry.id,
            goal: entry.goal,
        });
    }

    fn stop_goal(&mut self, goal: GoalId) {
        self.running.retain(|running| *running != goal);
    }

    fn tick_if_running(&mut self, entry: Entry, trace: &mut Trace) {
        if self.is_running(entry.goal) {
            trace.events.push(Event::Ticked {
                entry: entry.id,
                goal: entry.goal,
            });
        }
    }
}

/// `WrappedGoal.canBeReplacedBy(WrappedGoal)` — `CustomGoalSelector.java:186`
/// l'appelle, la méthode elle-même est vanilla.
///
/// Deux conditions, dans cet ordre : le détenteur doit être **interruptible**
/// (`Goal.isInterruptable()`, `true` par défaut), et le remplaçant doit avoir une
/// priorité **strictement** plus petite.
///
/// La source vanilla n'est pas dans ce checkout ; la définition est reprise de
/// l'implémentation du jeu que ce port vise, `horizon-client/src/mobs/goals.rs:180-184`
/// (`self.goals[j].goal.interruptable() && self.goals[i].priority < self.goals[j].priority`),
/// dont le commentaire de `horizon-mod-vocab/src/entity/goals.rs:128-131` dit la même
/// chose côté API (« `false` keeps a lower-priority goal from replacing this one »).
/// La version Java ajoute `this.isRunning()`, que `:186` vérifie déjà lui-même.
pub fn can_be_replaced_by(current: &Entry, candidate: &Entry) -> bool {
    current.interruptable && candidate.priority < current.priority
}
