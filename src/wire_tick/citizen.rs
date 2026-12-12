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
//! citoyen du port est un `minecolonies:citizen` dont le modèle est un
//! `minecraft:wandering_trader` (`src/lib.rs:26-28`), une famille vanilla.
//!
//! **Le montage, et il ne coûte rien aux autres entités.** Le câblage dans
//! `src/lib.rs` appartient au ticket suivant ; quand il sera fait, il souscrira
//! aux deux hooks : `entity_tick_listened` (`entity_tick_listened.rs:5-16`, un
//! booléen par famille — le hook n'a pas de granularité par type) puis
//! `entity_tick_pre`, dont [`entity_tick`] **compare le type d'abord** et ne
//! touche à l'hôte que pour un citoyen. C'est le filtre que la déclaration du hook
//! réclame (« this runs for every ticking entity each tick, so keep it cheap »,
//! `entity_tick_pre.rs:19-23`).
//!
//! **Où vit l'état, et pourquoi sur l'entité.** Java ne sauvegarde pas cette
//! machine : elle est un champ de l'IA (`CitizenAI.java:54`), reconstruit depuis
//! `CitizenData` au chargement. Le citoyen du port étant l'entité elle-même, son
//! état vit sur elle, en [`CITIZEN`] — un `AttachmentType` à codec, le seul
//! porteur d'état qui survit à une sauvegarde
//! (`crates/horizon-mod-runtime/src/attachments.rs:355-372`), le même choix que
//! `entity_mobs::state::RAIDER` et `cavalry::persistence::CAVALRY_HORSE`. La
//! porte écartée est un champ de `colony::Citizen` : `entity_tick_pre` ne donne
//! qu'un identifiant d'entité, donc il faudrait relire le record de colonie dans
//! le fichier du monde (ou son ancre) à chaque tick et par citoyen pour retrouver
//! l'entité dans une liste, et l'écriture du lien appartient à `src/hire.rs`,
//! hors du périmètre de ce ticket.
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

use mod_api::{
    AttachmentCodec, AttachmentError, AttachmentType, Compound, EntityTickPreEvent, Holder,
    ServerHost, Tag,
};

use crate::ai::state::ENTITY_AI_TICKRATE;
use crate::ai::{
    Barrel, ComposterFacts, JobAi, JobFacts, Memory, Outcome, Unported, WorkerState, WorldFacts,
};
use crate::citizens::{
    Advance, Branch, CitizenState, Decision, HEAL_CITIZENS_AFTER, IllegalTransition, MAX_HEALTH,
    Situation,
};
use crate::entity::data::Skills;
use crate::jobs::kinds::XpContext;
use crate::jobs::nbt::key_of;
use crate::jobs::{Job, Skill};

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

/// Ce qu'une passe de l'IA du métier a fait, quand la cadence de `WORKING` a
/// tiré ([`CitizenStep::JobAi`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : les quatre réponses de `job_ai`, fermées sur ce que le port sait faire
pub enum JobAiStep {
    /// Aucun métier : rien à construire.
    NoTrade,
    /// La table du métier a tiqué ; [`Saved::worker`] porte l'état atteint. La
    /// règle tirée et le refus éventuel ne sont pas dans cette variante :
    /// `Saved::advance_reporting` les rend à qui mesure une passe.
    Ticked(WorkerState),
    /// `JobAi::for_job` n'a pas de table (`JobAi.java:585`) : le métier est
    /// marqué ici, une fois.
    Unported(Job),
    /// Déjà marqué à un passage antérieur : rien n'a été reconstruit.
    AlreadyUnported(Job),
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

// ---------------------------------------------------------------------------
// Où l'état vit : sur l'entité citoyenne.
// ---------------------------------------------------------------------------

/// Le namespace de tous les identifiants du mod (`Constants.MOD_ID`).
pub const NAMESPACE: &str = "minecolonies";

/// Le nom de l'attachement : `minecolonies:citizen_tick`.
///
/// Il ne reprend aucun nom de Java : la machine de `CitizenAI` n'est **pas**
/// sauvegardée là-bas (elle vit dans l'IA, `CitizenAI.java:54`), donc la forme du
/// compound est celle de ce port et rien d'autre.
pub const ATTACHMENT_NAME: &str = "citizen_tick";

/// L'état de `CitizenAI` tel qu'il tient sur l'entité.
pub const KEY_STATE: &str = "state";
pub const KEY_LAST_STATE: &str = "lastState";
pub const KEY_DECIDE: &str = "decide";
pub const KEY_START_WORKING: &str = "startWorking";
pub const KEY_JOB: &str = "job";
/// L'état de l'IA du métier ([`Saved::worker`]), par son nom de Java
/// (`START_WORKING`, …). Ce n'est pas une clé de `CitizenAI` : Java garde cette
/// machine dans l'IA (`CitizenAI.java:54`) et ne la sauvegarde pas ; le port la
/// doit au compound pour qu'un rechargement de chunk ne rejoue pas `INIT`.
pub const KEY_WORKER: &str = "worker";
/// La mémoire de la scène du métier ([`Saved::memory`]) : le sous-compound de
/// `Scene::memory` (`ai/worker.rs:701`) — `delay`, `walkTo`, `needsCurrently`,
/// … — sous une clé propre à ce compound, comme [`KEY_WORKER`]. Java la garde
/// sur l'instance d'IA (`AbstractEntityAIBasic.java:116-181`) et ne la sauvegarde
/// pas ; le port la doit au compound pour qu'un rechargement de chunk ne reparte
/// pas d'une mémoire vide. `refusal` n'y est jamais écrit (voir [`Saved::memory`]).
/// Absente sur un compound d'avant ce ticket : [`Memory::default()`] se relit.
pub const KEY_MEMORY: &str = "memory";
/// Le compteur d'actions du métier ([`Saved::actions_done`]) : `actionsDone`
/// de Java (`AbstractJob.java:198`, `TAG_ACTIONS_DONE` dans `jobs/nbt.rs:53`,
/// déjà écrit par `SavedJob.actions_done`) — même nom, pas un second, sous une
/// clé propre à ce compound plat comme [`KEY_MEMORY`]. Absente (citoyen
/// d'avant ce ticket) ou illisible, `0` se relit.
pub const KEY_ACTIONS_DONE: &str = "actionsDone";
/// Le métier, sous une clé neuve : `job` est déjà le **compteur** de cadence de
/// l'IA du métier ([`KEY_JOB`]), donc le métier prend le nom du tag de Java —
/// `type` dans `AbstractJob` (`jobs/nbt.rs:50`), `jobType` ici parce que ce
/// compound est plat. La valeur est `minecolonies:builder`, la clé de registre
/// que `AbstractJob.serializeNBT` écrit (`jobs/nbt.rs:158`).
pub const KEY_JOB_TYPE: &str = "jobType";
/// La hutte qui a embauché le citoyen, par sa position : le sous-compound
/// `{x, y, z}` que `hut::position` écrit (`BlockPosUtil`, comme `hut::KEY_MAIN`),
/// sous une clé plate de ce compound. Java ne la garde pas sur le citoyen : il
/// résout `CitizenData.getWorkBuilding()` par la colonie ; le port n'a pas ce
/// record sur l'entité, donc la position vit dans l'attachement, relue à chaque
/// tick sans traverser la colonie.
/// Absente quand le citoyen n'a pas de hutte (ou sur un compound d'avant ce ticket).
pub const KEY_HUT: &str = "hut";
/// Le niveau de cette hutte au moment de l'embauche, lu dans son compound par
/// `hut::state_of` (`level`, clampé 1..=5 par `hut::level_of`) et écrit sur le
/// citoyen : Java lit `building.getBuildingLevel()`.
pub const KEY_HUT_LEVEL: &str = "hutLevel";
/// Le compteur de la passe de soin ([`Saved::until_heal_check`]) : les ticks qui
/// restent avant le prochain `checkHeal`. Comme [`KEY_WORKER`], c'est une clé du
/// compound **de ce port** (`citizen_tick`), pas de `CitizenData` : Java garde le
/// sien dans l'IA (`EntityCitizen.java:279`, un `TickingTransition`) et ne le
/// sauvegarde pas — mais sans elle un rechargement de chunk redonnerait 100 ticks
/// pleins au citoyen, donc un soin retardé, et la persistance du compteur évite
/// de rejouer cent ticks de soin d'un coup (le soin ne dépend que de ce compteur
/// et de la santé relue sur l'entité).
pub const KEY_UNTIL_HEAL_CHECK: &str = "untilHealCheck";
/// Les compétences du citoyen ([`Saved::skills`]) : le sous-compound de
/// [`Skills::to_compound`] (`levelMap`) sous une clé propre à ce fichier,
/// comme [`KEY_WORKER`] et [`KEY_HUT_LEVEL`] — pas celle de `CitizenData`
/// (`newSkills`, `entity/data.rs`), parce que ce compound est plat. Absente
/// (citoyen d'avant ce ticket) ou illisible, [`Skills::new()`] se relit :
/// jamais un refus.
pub const KEY_SKILLS: &str = "skills";
/// Les compteurs de transition de la table de base ([`Saved::delays`]) : un
/// `IntArray` par transition (`ticksToUpdate`, indexé dans l'ordre
/// d'enregistrement), sous une clé propre à ce compound, comme [`KEY_MEMORY`].
/// Java garde ces compteurs sur l'instance d'IA
/// (`TickingTransition.java:118-121`) et ne les sauvegarde pas ; le port les
/// doit au compound pour qu'une table reconstruite ne rejoue pas une cible
/// cadencée à chaque passage. Absente (citoyen d'avant ce ticket), [`TransitionDelays`]
/// repart vide — donc à zéro une fois la table reconstruite.
pub const KEY_TRANSITION_DELAYS: &str = "transitionDelays";
/// La pause du citoyen ([`Saved::paused`]) : `paused` de `CitizenData`
/// (`TAG_PAUSED`, `NbtTagConstants.java:81`, écrit `CitizenData.java:1326`,
/// relu `:1429`), sous une clé propre à ce compound comme [`KEY_WORKER`] —
/// même nom, parce que le nom est celui de Java et qu'aucune autre clé de ce
/// compound plat ne le prend. Absente (citoyen d'avant ce ticket), `false` se
/// relit : le citoyen repart non en pause, comme `getBoolean` sur une clé
/// absente.
pub const KEY_PAUSED: &str = "paused";
/// Le redémarrage propre demandé ([`Saved::should_restart`]) : le champ
/// `restartScheduled` de `CitizenData.java:148`, posé par `scheduleRestart`
/// (`:1265-1269`) et lu par `shouldRestart` (`:1273-1275`), sous le nom de la
/// règle de la table de base (`shouldRestart`, `ai/worker.rs:2561`) — Java ne
/// le persiste pas dans `serializeNBT`, mais ce compound est celui du port et
/// un redémarrage demandé ne doit pas se perdre à un rechargement de chunk.
/// Absente (citoyen d'avant ce ticket), `false` se relit.
pub const KEY_SHOULD_RESTART: &str = "shouldRestart";

/// Le plus long tableau de base sauvegardable : la table du constructeur en
/// compte 23 (`register_base`, 14 cibles, `ai/worker.rs`, + les 9 de
/// `ai/builder.rs`), celle du composteur 20 (14 + 6, `ai/composter.rs`), les
/// autres métiers 14 — leur machine de module n'est pas celle-ci. Trente-deux
/// laisse une marge ; une table plus longue ne se sauvegarde pas (vide, donc
/// ignorée à la relecture) plutôt que tronquée de travers.
pub const MAX_TRANSITION_DELAYS: usize = 32;

/// Les compteurs de transition de la table de base au dernier passage
/// (`ticksToUpdate` par transition, dans l'ordre d'enregistrement) : un
/// tableau borné et sa longueur, donc un `Copy` comme le reste de [`Saved`] —
/// la longueur est celle de la table qui les a produits, et une longueur qui
/// ne colle pas à la table reconstruite les fait ignorer entiers
/// ([`JobAi::at_with_counters`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransitionDelays {
    values: [i32; MAX_TRANSITION_DELAYS],
    count: usize,
}

impl Default for TransitionDelays {
    fn default() -> TransitionDelays {
        TransitionDelays {
            values: [0; MAX_TRANSITION_DELAYS],
            count: 0,
        }
    }
}

impl TransitionDelays {
    /// Les compteurs, dans l'ordre des transitions de la table qui les a
    /// produits. Vide pour un citoyen neuf ou d'avant ce ticket.
    pub fn as_slice(&self) -> &[i32] {
        &self.values[..self.count]
    }

    /// Combien de compteurs sont portés : la longueur de la table d'origine.
    pub fn len(&self) -> usize {
        self.count
    }

    /// Aucun compteur porté : la table reconstruite repartira de zéro.
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Les compteurs d'un tableau déjà lu, s'il tient dans la borne — `None`
    /// au-delà, jamais un préfixe tronqué.
    pub fn from_slice(values: &[i32]) -> Option<TransitionDelays> {
        if values.len() > MAX_TRANSITION_DELAYS {
            return None;
        }
        Some(values.iter().copied().collect())
    }

    /// Les compteurs lus sur une table ([`JobAi::counters`]) : vide si la
    /// table dépasse la borne, pour être ignoré à la relecture plutôt
    /// qu'appliqué en partie.
    fn from_counters(counters: impl Iterator<Item = i32>) -> TransitionDelays {
        counters.collect()
    }
}

impl FromIterator<i32> for TransitionDelays {
    fn from_iter<T: IntoIterator<Item = i32>>(iter: T) -> TransitionDelays {
        let mut delays = TransitionDelays::default();
        for value in iter {
            if delays.count == MAX_TRANSITION_DELAYS {
                return TransitionDelays::default();
            }
            delays.values[delays.count] = value;
            delays.count += 1;
        }
        delays
    }
}

/// Les deux champs de [`Citizen`], les trois compteurs de [`CitizenCadence`], le
/// métier, la hutte qui l'a embauché, l'état de son IA, la mémoire de sa scène
/// et les compteurs de transition de sa table de base, tels qu'ils sont relus
/// et réécrits à chaque tick.
///
/// C'est la valeur de [`CITIZEN`] : un `Copy` de données pures, donc rien qu'un
/// test ne puisse relire sans monde.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Saved {
    /// `state` (`CitizenAI.java:54`).
    pub state: CitizenState,
    /// `lastState` (`:54`).
    pub last: CitizenState,
    /// Les trois compteurs de la machine.
    pub cadence: CitizenCadence,
    /// Le métier que la hutte a embauché, persisté sous [`KEY_JOB_TYPE`] : Java
    /// le tient dans le `Job` du citoyen (`CitizenAI.java:92-104` lit
    /// `citizen.getJob()`), le port n'a pas ce record sur l'entité.
    pub job: Option<Job>,
    /// La position de la hutte qui a embauché ce citoyen, persistée sous
    /// [`KEY_HUT`] : c'est `building.getPosition()` que l'IA du métier lit
    /// (`BuildingFacts.position`, `ai/facts.rs:411`), écrite par `hire` qui la
    /// tient de la commande. `None` pour un citoyen sans hutte — ou d'avant ce
    /// ticket, dont le compound ne porte pas la clé.
    pub hut_pos: Option<[i32; 3]>,
    /// Le niveau de cette hutte à l'embauche, persisté sous [`KEY_HUT_LEVEL`] :
    /// `building.getBuildingLevel()`, lu par `hire` dans le compound de la hutte
    /// (`hut::state_of`, déjà clampé 1..=5). `None` dans les mêmes cas que
    /// [`Saved::hut_pos`].
    pub hut_level: Option<i32>,
    /// L'état auquel le dernier [`JobAi::tick`] a laissé la table du métier,
    /// persisté sous [`KEY_WORKER`] : un rechargement de chunk le relit au lieu de
    /// repartir de `INIT`. `INIT` est l'état d'entrée de toute table
    /// (`ai/worker.rs:572`).
    pub worker: WorkerState,
    /// La mémoire de la scène du dernier passage (`Scene::memory`), persistée
    /// sous [`KEY_MEMORY`] : recopiée dans la scène avant le tick
    /// ([`Saved::job_ai_reporting`]) et relue après, pour que `delay`, `walk_to`
    /// et `need` survivent d'un passage au suivant au lieu de repartir à
    /// [`Memory::default()`]. `refusal` n'est jamais persisté et est remis à
    /// `None` à chaque recopie : il est propre au tick en cours, déjà rendu par
    /// [`Outcome::refusal`] — le rejouer ferait remonter un refus qui n'existe plus.
    pub memory: Memory,
    /// La dernière cible que le tick a poussée au moteur par
    /// [`Saved::memory`]`::walk_to`, pour ne pas réémettre un `move_to` à
    /// chaque tick — il écraserait le chemin en cours. **Runtime seulement,
    /// jamais dans le compound** (comme [`Saved::health`]) : après un
    /// rechargement, la cible encore portée par la mémoire est poussée une
    /// fois de plus. Vidé quand `walk_to` devient `None`, pour qu'un retour
    /// à la même cible réémette.
    pub last_walk_to: Option<crate::ai::Pos>,
    /// Les compteurs de transition de la table de base au dernier passage
    /// (`ticksToUpdate` par transition), persistés sous
    /// [`KEY_TRANSITION_DELAYS`] : rendus à [`JobAi::at_with_counters`] avant
    /// le tick et relus de la machine après ([`Saved::job_ai_reporting`]), pour
    /// qu'une cible cadencée descende d'un passage à l'autre au lieu de tirer
    /// à chaque reconstruction. Vide pour un citoyen neuf ou d'avant ce
    /// ticket ; une longueur qui ne colle pas à la table reconstruite (métier
    /// changé) est ignorée entière.
    pub delays: TransitionDelays,
    /// Le métier dont [`JobAi::for_job`] a refusé la table : marqué au premier
    /// passage, jamais reconstruit ensuite.
    pub unported: Option<Job>,
    /// Les ticks qui restent avant le prochain `checkHeal`
    /// (`Needs::until_heal_check`, `1..=HEAL_CITIZENS_AFTER`), persisté sous
    /// [`KEY_UNTIL_HEAL_CHECK`] : un rechargement de chunk reprend le compte où
    /// il était au lieu de redonner cent ticks entiers.
    pub until_heal_check: u32,
    /// La santé après la dernière passe de soin — **runtime seulement, jamais
    /// dans le compound** : Java garde la santé sur l'attribut de l'entité
    /// (`AbstractEntityCitizen.java:159`, `src/entity/data.rs:10-14`), pas dans
    /// `CitizenData`. Le tick la relit sur l'entité vivante à chaque passe
    /// (`host_facts`) et y réécrit le gain (`LivingRef::heal`) ; ce champ
    /// n'est que la copie du tick, pour que le gain soit mesurable sans monde.
    pub health: f32,
    /// Les compétences du citoyen et l'expérience qu'elles portent, persistées
    /// sous [`KEY_SKILLS`] : c'est la feuille que le tick crédite de
    /// l'expérience de la scène du métier ([`Saved::credit_scene_experience`],
    /// `citizen_handlers::experience::credit`), et qu'un rechargement relit au
    /// lieu de repartir à zéro — sans elle, tout niveau gagné entre deux
    /// sauvegardes serait perdu.
    pub skills: Skills,
    /// La pause du citoyen, persistée sous [`KEY_PAUSED`] :
    /// `citizenData.isPaused()` (`AbstractEntityAIBasic.java:1833`), basculée
    /// par `PauseCitizenMessage` (`citizen.setPaused(!citizen.isPaused())`) et
    /// levée à l'embauche (`HireFireMessage.java:88`). Recopiée dans les faits
    /// du tick ([`Saved::hut_facts`]) : tant qu'elle est fausse, aucune donnée
    /// ne pouvait rendre la règle `bePaused` vraie.
    pub paused: bool,
    /// Le redémarrage propre demandé, persisté sous [`KEY_SHOULD_RESTART`] :
    /// `citizenData.shouldRestart()` rend le champ `restartScheduled`
    /// (`CitizenData.java:1273-1275`), posé par `scheduleRestart` (`:1265`).
    /// Recopiée dans les faits du tick avec [`Saved::paused`] : la table de
    /// base ne redémarre proprement que si les deux sont vrais
    /// (`should_restart && paused`, `ai/worker.rs:2637`).
    pub should_restart: bool,
    /// Le compteur d'actions du métier depuis le dernier vidage
    /// (`job.getActionsDone()`, `AbstractEntityAIBasic.java:413` ;
    /// `actionsDone` d'`AbstractJob.java:198`), persisté sous
    /// [`KEY_ACTIONS_DONE`] : recopié dans les faits du tick
    /// ([`Saved::hut_facts`]) et relu de la scène après
    /// ([`Saved::job_ai_reporting`]), pour que le seuil de vidage
    /// (`inventory_needs_dump`, `ai/worker.rs:2607`) compte d'un passage à
    /// l'autre au lieu de repartir à zéro à chaque reconstruction de scène.
    /// Absent du compound (citoyen d'avant ce ticket), `0` se relit.
    pub actions_done: u32,
}

impl Default for Saved {
    fn default() -> Saved {
        Saved::new()
    }
}

impl Saved {
    /// Un citoyen neuf : `IDLE`, les trois compteurs au décalage zéro
    /// (`CitizenAI.java:54`), pas de métier.
    pub fn new() -> Saved {
        Saved {
            state: CitizenState::Idle,
            last: CitizenState::Idle,
            cadence: CitizenCadence::first_of_each(),
            job: None,
            hut_pos: None,
            hut_level: None,
            worker: WorkerState::Init,
            memory: Memory::default(),
            last_walk_to: None,
            delays: TransitionDelays::default(),
            unported: None,
            until_heal_check: HEAL_CITIZENS_AFTER,
            health: MAX_HEALTH,
            skills: Skills::new(),
            paused: false,
            should_restart: false,
            actions_done: 0,
        }
    }

    /// Le citoyen qu'une hutte vient d'embaucher : sa machine neuve et son
    /// métier.
    pub fn with_job(job: Job) -> Saved {
        Saved {
            job: Some(job),
            ..Saved::new()
        }
    }

    /// Le citoyen qu'une hutte vient d'embaucher : sa machine neuve, son métier,
    /// et cette hutte — position `pos` et niveau `level` lus dans son compound
    /// par `hire` (`hut::state_of`, `src/hire.rs:161`, niveau déjà utilisé pour
    /// la capacité au `:178`). Le niveau est reclampé 1..=5 (`hut::clamp_level`) :
    /// l'état écrit est celui que le compound de la hutte porte, jamais un
    /// niveau inventé par l'appelant.
    pub fn with_hut(job: Job, pos: [i32; 3], level: i32) -> Saved {
        Saved {
            job: Some(job),
            hut_pos: Some(pos),
            hut_level: Some(crate::hut::clamp_level(level)),
            ..Saved::new()
        }
    }

    /// Met le citoyen en pause — ou l'en sort : `CitizenData.setPaused`
    /// (`CitizenData.java:830-834`), l'écrivain que `PauseCitizenMessage.java:69`
    /// appelle (`setPaused(!isPaused())`). C'est le site que le futur routeur du
    /// message appellera ; il ne touche que [`Saved::paused`], comme Java ne
    /// touche que son champ — lever la pause ne désarme pas un redémarrage
    /// déjà demandé, et l'embauche (`HireFireMessage.java:88`) passe par ce
    /// même `set_paused(false)`.
    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    /// Demande un redémarrage propre au prochain passage en pause :
    /// `CitizenData.scheduleRestart` (`CitizenData.java:1265-1270`) pose son
    /// champ `restartScheduled`, que `shouldRestart` (`:1273-1275`) rend et que
    /// la table de base lit sous [`Saved::should_restart`]. Sans pause, la
    /// règle ne tire pas (`should_restart && paused`, `ai/worker.rs:2637`) —
    /// la demande attend, elle ne démarre pas un citoyen qui travaille.
    pub fn schedule_restart(&mut self) {
        self.should_restart = true;
    }

    /// Une passe de [`tick`], lue et réécrite dans l'état persisté.
    ///
    /// Une transition illégale rend l'erreur avant d'écrire `state` et `last` :
    /// ces deux champs restent ceux d'avant le tick. Les compteurs, eux, ont déjà
    /// été décrémentés par [`tick`] — Java les décrémente avant d'examiner la
    /// transition (`TickRateStateMachine.java:116-125`), donc on ne les rétablit
    /// pas.
    ///
    /// Quand le pas est [`CitizenStep::JobAi`], la table du métier tique dans le
    /// même appel ([`Saved::job_ai`]) : c'est ce que fait `CitizenAI` à
    /// `:92-104`, où la transition rend `WORKING` après avoir appelé l'IA.
    pub fn advance(
        &mut self,
        situation: &Situation,
        job: Option<Job>,
    ) -> Result<Option<CitizenStep>, IllegalTransition> {
        self.advance_reporting(situation, job)
            .map(|(step, _)| step)
    }

    /// [`Saved::advance`], plus l'[`Outcome`] de l'IA du métier quand cette visite
    /// était son tour ([`CitizenStep::JobAi`]) — le même appel unique, pour un
    /// appelant qui a besoin de la règle tirée et pas seulement de l'état laissé.
    fn advance_reporting(
        &mut self,
        situation: &Situation,
        job: Option<Job>,
    ) -> Result<(Option<CitizenStep>, Option<Outcome>), IllegalTransition> {
        self.advance_with_facts(situation, job, facts_of(situation))
    }

    /// [`Saved::advance_reporting`] on an explicit scene: the hook's path, where
    /// the facts came from the host (`host_facts`) and a position it could not
    /// read keeps the scene's own defaults instead of the situation's origin.
    fn advance_with_facts(
        &mut self,
        situation: &Situation,
        job: Option<Job>,
        facts: WorldFacts,
    ) -> Result<(Option<CitizenStep>, Option<Outcome>), IllegalTransition> {
        let mut citizen = Citizen {
            state: self.state,
            last: self.last,
        };
        let step = tick(&mut self.cadence, &mut citizen, situation, job)?;
        self.state = citizen.state;
        self.last = citizen.last;
        let ai = if step == Some(CitizenStep::JobAi) {
            self.job_ai_reporting(job, facts, situation).1
        } else {
            None
        };
        // **Le soin** (`EntityCitizen.checkHeal`, toutes les 100 ticks —
        // `HEAL_CITIZENS_AFTER`). Le compteur descend d'un tick par tick de citoyen :
        // le compteur persisté ([`Saved::until_heal_check`]) descend, et au
        // passage la santé — relue sur l'entité dans `situation.needs.health`
        // (`host_facts`), jamais celle du tick précédent — reçoit
        // `heal_amount`, plafonnée comme Java plafonne (`MAX_HEALTH`, ou son
        // tiers si malade, dans `Needs::heal_amount`). La saturation n'est
        // pas tiquée ici : sans chaîne de repas elle resterait au défaut
        // plein, et un citoyen affamé bloquerait sur `Rung::Eat`.
        let mut needs = situation.needs;
        needs.until_heal_check = self.until_heal_check;
        needs.advance_heal(1, &Advance::default());
        self.until_heal_check = needs.until_heal_check;
        self.health = needs.health;
        Ok((step, ai))
    }

    /// Une passe de l'IA du métier (`CitizenAI.java:92-104`) : `JobAi::at` puis
    /// `JobAi::tick` sur la scène des défauts — l'appel direct, hors hook ; le
    /// chemin du hook passe les faits du monde ([`Saved::advance_with_facts`]).
    ///
    /// **L'état survit, la mémoire aussi.** Une table est reconstruite à chaque
    /// passage, mais [`JobAi::at`] la reprend à `state` = [`Saved::worker`], l'état
    /// où le passage précédent l'avait laissée : elle continue au lieu de rejouer
    /// ses règles d'entrée. `Scene::memory` (`delay`, `walk_to`, `need`, …) est
    /// recopiée depuis [`Saved::memory`] dans la scène avant le tick et recopiée
    /// vers [`Saved::memory`] après ([`Saved::job_ai_reporting`]) : un `delay`
    /// posé au passage N est donc décompté au passage N+1, pas jeté. Il en va
    /// de même des compteurs de transition ([`Saved::delays`]) : rendus à la
    /// table neuve avant le tick, relus après, une cible cadencée descend d'un
    /// passage à l'autre et ne tire qu'à échéance, au lieu de repartir de son
    /// compte plein à chaque reconstruction. Seuls les compteurs de la table
    /// de base survivent ainsi — ceux des machines de module repartent de
    /// zéro, comme l'état de ces machines (ci-dessous).
    ///
    /// **Vingt-trois métiers repartent encore de zéro.** Le fermier, le pêcheur, le
    /// fleuriste, l'éleveur de porcs, le cuisinier et le livreur portent leur état
    /// dans la machine de `crate::ai_work_08` / `crate::ai_work_11`, le planteur,
    /// l'éleveur de poulets et le cow-boy dans celle de `crate::ai_work_09`,
    /// l'alchimiste, le boulanger et le forgeron dans celle de `crate::ai_work_01`,
    /// le cuisinier, le teinturier et le concasseur dans celle de
    /// `crate::ai_work_02`, le chercheur et le professeur dans celle de
    /// `crate::ai_work_06`, et le fabricant de flèches, le souffleur de verre et le
    /// mécanicien dans celle de `crate::ai_work_03`, et l'enchanteur, le guérisseur et
    /// le croque-mort dans celle de `crate::ai_work_12` ; `Saved` ne retient pas ces
    /// états-là, donc [`JobAi::at`] les laisse repartir à leur `IDLE` de module
    /// (limite nommée dans la doc de `at`).
    ///
    /// **La scène de cet appel est celle des défauts** (`WorldFacts::default()`
    /// — un ouvrier embauché, du bon métier, `ai/facts.rs:260-277`, avec la pause
    /// et le redémarrage de ce `Saved` recopiés par [`Saved::hut_facts`] — faux
    /// pour un citoyen neuf) :
    /// c'est la forme hors hook. Le hook, lui, lit le monde sur l'hôte
    /// (`host_facts`, plus bas) et passe ces faits à
    /// [`Saved::advance_with_facts`] : la position y est celle du citoyen.
    /// L'heure et la pluie n'ont pas de champ dans `WorldFacts`
    /// (`ai/facts.rs:994-1005`) : elles restent dans [`Situation::world`], que
    /// seule la décision lit. Pour le fermier, le pêcheur et le fleuriste,
    /// `JobAi::tick` construit lui-même la scène du module sur ces mêmes faits
    /// (`ai/worker.rs`, `JobAi::tick_agri`) ; leurs états de métier
    /// (`FARMER_HOE`, `FLORIST_HARVEST`) n'ont pas de `WorkerState`, donc
    /// [`Saved::worker`] retient le dernier état de base traversé. L'alchimiste, le
    /// boulanger et le forgeron suivent leur propre scène (`JobAi::tick_work`) : sans
    /// tâche dans la file, leur `hasWorkToDo` est faux et le premier tick les laisse
    /// en `IDLE`, comme Java. Le cuisinier, le teinturier et le concasseur suivent
    /// celle de `crate::ai_work_02` (`JobAi::tick`), qui part aussi de `IDLE`.
    ///
    /// **Un métier sans table coûte un marquage, pas un tick.** `at` rend
    /// `Err(Unported)` : le métier va dans
    /// [`Saved::unported`], et le passage suivant rend
    /// [`JobAiStep::AlreadyUnported`] sans reconstruire la table.
    pub fn job_ai(&mut self, job: Option<Job>) -> JobAiStep {
        // Hors hook, la situation est celle des défauts aussi (saturation
        // pleine, `Situation::default`) : même convention que la scène.
        self.job_ai_reporting(job, WorldFacts::default(), &Situation::default())
            .0
    }

    /// La scène telle que le tick la rend au métier, hutte comprise : la
    /// position que ce citoyen porte ([`Saved::hut_pos`]) va dans
    /// `BuildingFacts.position` (`building.getPosition()`, là où `walkToBuilding`
    /// marche), et le niveau ([`Saved::hut_level`]) dans `building.level`
    /// (`building.getBuildingLevel()`, `AbstractBuilding.java:679`) comme dans
    /// le champ qui en dérive, `building.max_equipment_level` —
    /// `building.getMaxEquipmentLevel()` (`IBuilding.java:447-458`), calculé par
    /// `jobs::tool::max_equipment_level` contre le plafond des huttes
    /// (`MAX_BUILDING_LEVEL`). Ce plafond est un `u8` dans la scène : au niveau
    /// maximal il vaut `i32::MAX` chez Java (« tout outil accepté »), saturé ici
    /// à `u8::MAX`.
    ///
    /// Sans hutte, rien ne change : les défauts de la scène restent (position à
    /// l'origine, plafond 1, niveau 0), comme avant ce ticket. C'est l'absence
    /// rendue, pas une hutte devinée.
    ///
    /// Les onze niveaux de la feuille ([`Saved::skills`]) voyagent avec ces
    /// faits, **inconditionnellement** — hutte ou non : c'est un fait du
    /// citoyen, pas de sa hutte (`worker.getCitizenData()
    /// .getCitizenSkillHandler().getLevel(skill)`,
    /// `AbstractEntityAICrafting.java:736`). Ils écrasent le tableau de la
    /// scène dans l'ordre `Skill::ALL`, aux indices de la feuille
    /// (`Skills::index`) ; un `Saved::new()` rend donc 1 partout, jamais le
    /// zéro « aucune feuille rapportée » du défaut de `WorkerFacts`.
    ///
    /// La pause ([`Saved::paused`]) et le redémarrage demandé
    /// ([`Saved::should_restart`]) voyagent de même, **inconditionnellement** et
    /// avant les niveaux : ce sont des faits du citoyen, pas de sa hutte
    /// (`worker.getCitizenData().isPaused()`, `AbstractEntityAIBasic.java:1833` ;
    /// `shouldRestart()`, `:1879`). Sans hutte, un citoyen en pause rend donc
    /// quand même `paused == true` — les six lecteurs de la table de base
    /// (`ai/worker.rs:2573` et suivants) ne dépendent plus d'un défaut `false`
    /// que rien ne pouvait rendre vrai.
    ///
    /// L'embauche, la hutte, le livreur et le compteur d'actions voyagent de
    /// même, **inconditionnellement** : `hired` et `building.exists` valent
    /// `hut_pos.is_some()` (`citizen.getJob() != null` et
    /// `citizenData.getWorkBuilding() != null`, les deux refus d'
    /// `initSafetyChecks`, `AbstractEntityAIBasic.java:448-451` — sans hutte,
    /// les défauts `true` de la scène ne doivent plus faire croire à un
    /// embauché), `deliveryman` vaut `job == Some(Job::Deliveryman)`
    /// (`job instanceof JobDeliveryman`, `:415`, la garde qui exempte le
    /// livreur du vidage) et `inventory.actions_done` est le compteur porté
    /// par [`Saved::actions_done`], relu de la scène après le tick
    /// ([`Saved::job_ai_reporting`]). `job_is_this_ai` reste au défaut de la
    /// scène, vrai par construction (le tick passe déjà `saved.job`), et
    /// `job_matches_building` aussi : il demande le *kind* de la hutte, que
    /// `Saved` ne porte pas (position et niveau seulement).
    ///
    /// Le composteur trouve son baril : quand le métier est
    /// `Job::Composter` et que la hutte est posée, ses faits portent
    /// `JobFacts::Composter` avec un seul baril, à la position de la hutte —
    /// le baril du composteur est le bloc de sa hutte
    /// (`jobs/kinds/ferme.rs:196` : `place(Spot::Hut, None,
    /// "BuildingComposter.java:120")`, « one per barrel of its own
    /// schematic »). Sans hutte, aucun baril n'est inventé et les faits
    /// restent `Unported` ; tout autre métier laisse aussi `Unported`.
    /// `primary_skill` est le niveau Stamina des onze niveaux déjà posés
    /// ci-dessus (`employment.rs:351` : la compétence primaire du
    /// composteur), saturé en `u8` comme le plafond de la hutte.
    ///
    /// **Limite** : `done` et `working` sont posés à `false`. Ils disent si
    /// le baril est mûr et s'il fermente déjà (`TileEntityBarrel.isDone()` /
    /// `checkIfWorking()`) : c'est l'état d'une block entity, et le port n'a
    /// pas de primitive pour le lire depuis le tick du citoyen. Un baril mûr
    /// ne sera donc pas récolté par ce chemin tant qu'un ticket ne lit pas
    /// la block entity.
    fn hut_facts(&self, mut facts: WorldFacts) -> WorldFacts {
        facts.worker.hired = self.hut_pos.is_some();
        facts.building.exists = self.hut_pos.is_some();
        facts.worker.deliveryman = self.job == Some(Job::Deliveryman);
        facts.inventory.actions_done = self.actions_done;
        facts.worker.paused = self.paused;
        facts.worker.should_restart = self.should_restart;
        for skill in Skill::ALL {
            facts.worker.skill_levels[Skills::index(skill)] = self.skills.level(skill);
        }
        if let Some(pos) = self.hut_pos {
            facts.building.position = crate::ai::Pos::new(pos[0], pos[1], pos[2]);
            if self.job == Some(Job::Composter) {
                facts.job = JobFacts::Composter(ComposterFacts {
                    barrels: vec![Barrel {
                        at: facts.building.position,
                        done: false,
                        working: false,
                    }],
                    compostable_list_empty: false,
                    has_worker_open_requests: false,
                    primary_skill: u8::try_from(
                        facts.worker.skill_levels[Skills::index(Skill::Stamina)],
                    )
                    .unwrap_or(u8::MAX),
                });
            }
        }
        if let Some(level) = self.hut_level {
            let ceiling =
                crate::jobs::tool::max_equipment_level(level, crate::building::MAX_BUILDING_LEVEL);
            facts.building.max_equipment_level = u8::try_from(ceiling).unwrap_or(u8::MAX);
            facts.building.level = u8::try_from(level).unwrap_or(u8::MAX);
        }
        facts
    }

    /// [`Saved::job_ai`], plus l'[`Outcome`] quand la table a tiqué : c'est ce que
    /// `Saved::advance_reporting` rend pour nommer la règle tirée. La variante
    /// publique [`JobAiStep::Ticked`] ne garde que l'état.
    fn job_ai_reporting(
        &mut self,
        job: Option<Job>,
        facts: WorldFacts,
        situation: &Situation,
    ) -> (JobAiStep, Option<Outcome>) {
        let Some(job) = job else {
            return (JobAiStep::NoTrade, None);
        };
        if self.unported == Some(job) {
            return (JobAiStep::AlreadyUnported(job), None);
        }
        match JobAi::at_with_counters(job, self.worker, self.delays.as_slice()) {
            Err(Unported { job }) => {
                self.unported = Some(job);
                (JobAiStep::Unported(job), None)
            }
            Ok(mut ai) => {
                let mut scene = ai.scene(self.hut_facts(facts));
                scene.memory = self.memory;
                let outcome = ai.tick(&mut scene);
                self.credit_scene_experience(Some(job), scene.experience, situation);
                self.memory = scene.memory;
                self.actions_done = scene.facts.inventory.actions_done;
                self.memory.refusal = None;
                self.delays = TransitionDelays::from_counters(ai.counters());
                self.worker = outcome.state;
                (JobAiStep::Ticked(outcome.state), Some(outcome))
            }
        }
    }

    /// Crédite à [`Saved::skills`] l'expérience que la scène du métier a
    /// accumulée pendant ce tick (`scene.experience`, `ai/worker.rs:697`) :
    /// bien qu'elle ne soit pas produite aujourd'hui (`JobAi::tick` ne la
    /// remplit pas encore), ce tick la lui rend au lieu de la jeter — c'est
    /// `CitizenExperienceHandler.addExperience` (`:72-125`), dont le partage
    /// et la porte de saturation vivent dans `jobs::kinds::xp_grant` et
    /// l'application à la feuille dans `citizen_handlers::experience::credit`.
    ///
    /// Le contexte se lit sur ce que le tick tient : le niveau de la hutte
    /// ([`Saved::hut_level`], `0` sans hutte), l'Intelligence de la feuille, et
    /// la saturation de la situation — la seule signature que ce crédit a
    /// fait descendre (`advance_with_facts` la tenait déjà). `home_level`
    /// vaut `0` : `Saved` ne persiste aucune maison, et `0` est la valeur que
    /// Java donne à un citoyen sans maison
    /// (`CitizenExperienceHandler.java:74-75`). `leveling` vaut `0.0` : l'effet
    /// de recherche `LEVELING` n'existe pas dans ce tick.
    ///
    /// **Le résultat est explicitement ignoré.** `Credited.levels` et
    /// `Credited.modifier` portent le crochet `levelUp` → `job.onLevelUp()`
    /// de Java (le modificateur de santé des gardes) : ce tick n'a aucun
    /// consommateur pour lui — aucune écriture d'attribut à porter — et la
    /// feuille est déjà mutée par `credit`. Les refus le sont aussi
    /// (saturation nulle, la porte de `xp_grant` ; métier sans module ;
    /// montant non fini) : Java les avale en silence (`addXpToSkill`
    /// retourne sans rien écrire), rien ne remonte au joueur. Sans métier ou
    /// à `0`, rien n'est écrit et rien ne panique.
    fn credit_scene_experience(
        &mut self,
        job: Option<Job>,
        experience: f64,
        situation: &Situation,
    ) {
        let Some(job) = job else {
            return;
        };
        if !(experience > 0.0) {
            return;
        }
        let context = XpContext {
            work_level: self.hut_level.unwrap_or(0),
            home_level: 0,
            intelligence: self.skills.level(Skill::Intelligence),
            saturation: situation.needs.saturation,
            leveling: 0.0,
        };
        let _ = crate::citizen_handlers::experience::credit(
            &mut self.skills,
            job,
            experience,
            &context,
        );
    }
}

/// **L'attachement** : `minecolonies:citizen_tick`, sauvegardé avec l'entité.
///
/// `copy_on_death` est faux : le citoyen *est* l'entité, donc sa mort ne se
/// recopie sur personne.
///
/// `sync` est faux : aucun client ne lit cet état. Ce que Java synchronise, c'est
/// l'icône de statut (`VisibleCitizenStatus`), qui n'est pas cette machine.
pub static CITIZEN: AttachmentType<Saved> = AttachmentType {
    namespace: NAMESPACE,
    name: ATTACHMENT_NAME,
    default: Saved::new,
    codec: Some(AttachmentCodec {
        encode,
        decode,
    }),
    copy_on_death: false,
    sync: false,
};

/// La forme sauvegardée : les deux états par leur nom de Java, les trois
/// compteurs entiers, l'état de l'IA du métier sous [`KEY_WORKER`], sa mémoire
/// de scène sous [`KEY_MEMORY`], les compteurs de transition de sa table de
/// base sous [`KEY_TRANSITION_DELAYS`], le métier sous [`KEY_JOB_TYPE`] quand
/// il y en a
/// un, la hutte qui l'a embauché sous [`KEY_HUT`] / [`KEY_HUT_LEVEL`] quand elle
/// est là, le compteur de soin sous [`KEY_UNTIL_HEAL_CHECK`], les compétences
/// sous [`KEY_SKILLS`], la pause sous [`KEY_PAUSED`] et le redémarrage demandé
/// sous [`KEY_SHOULD_RESTART`] (des octets, comme les booléens de la mémoire),
/// le compteur d'actions sous [`KEY_ACTIONS_DONE`],
/// le `refusal` de la mémoire jamais écrit
/// ([`Saved::memory`]). La santé n'y est jamais écrite ([`Saved::health`]).
///
/// Un citoyen sans métier n'écrit pas la clé du métier, un citoyen sans hutte
/// n'écrit pas celles de la hutte : un compound sans elles se relit sans métier
/// et sans hutte ([`from_compound`]), ce qui est le citoyen d'avant ce ticket.
pub fn to_compound(saved: &Saved) -> Compound {
    let mut data = Compound::from([
        (
            KEY_STATE.into(),
            Tag::String(saved.state.java_name().into()),
        ),
        (
            KEY_LAST_STATE.into(),
            Tag::String(saved.last.java_name().into()),
        ),
        (KEY_DECIDE.into(), Tag::Int(saved.cadence.decide)),
        (
            KEY_START_WORKING.into(),
            Tag::Int(saved.cadence.start_working),
        ),
        (KEY_JOB.into(), Tag::Int(saved.cadence.job)),
        (
            KEY_WORKER.into(),
            Tag::String(saved.worker.java_name().into()),
        ),
        (
            KEY_UNTIL_HEAL_CHECK.into(),
            Tag::Int(saved.until_heal_check as i32),
        ),
    ]);
    if let Some(job) = saved.job {
        data.insert(
            KEY_JOB_TYPE.into(),
            Tag::String(key_of(job).as_str().into()),
        );
    }
    if let Some(pos) = saved.hut_pos {
        data.insert(KEY_HUT.into(), crate::hut::position(pos));
    }
    if let Some(level) = saved.hut_level {
        data.insert(KEY_HUT_LEVEL.into(), Tag::Int(level));
    }
    data.insert(
        KEY_SKILLS.into(),
        Tag::Compound(saved.skills.to_compound()),
    );
    data.insert(
        KEY_MEMORY.into(),
        Tag::Compound(memory_compound(&saved.memory)),
    );
    data.insert(
        KEY_TRANSITION_DELAYS.into(),
        Tag::IntArray(saved.delays.as_slice().to_vec()),
    );
    data.insert(
        KEY_PAUSED.into(),
        Tag::Byte(if saved.paused { 1 } else { 0 }),
    );
    data.insert(
        KEY_SHOULD_RESTART.into(),
        Tag::Byte(if saved.should_restart { 1 } else { 0 }),
    );
    data.insert(
        KEY_ACTIONS_DONE.into(),
        Tag::Int(saved.actions_done as i32),
    );
    data
}

/// Le [`Saved`] d'un compound. Un état illisible ou absent est `IDLE`, un
/// compteur absent est zéro, un métier absent est `None` : une machine neuve,
/// jamais un refus — le refus retirerait l'état d'une entité que seule une main
/// a abîmée.
///
/// Le métier est relu par sa clé de registre (`Job::from_saved_key`,
/// `jobs/job.rs:169`) : une clé d'un autre namespace, ou que ce port ne connaît
/// pas, rend `None` — un citoyen sans métier, pas une panique.
///
/// `unported` n'est pas dans le compound : l'IA du métier est reconstruite à
/// chaque `CitizenStep::JobAi` ([`Saved::job_ai`]), donc son refus est re-marqué
/// une fois après un chargement. `worker`, lui, s'y relit : sans [`KEY_WORKER`]
/// (ou avec un nom inconnu) la machine repart à `INIT`.
///
/// La hutte se relit de même : sans [`KEY_HUT`] ou sans [`KEY_HUT_LEVEL`] (ou
/// illisibles), le champ est `None` — un citoyen d'avant ce ticket se relit
/// comme avant, sans hutte devinée.
///
/// Les compétences se relisent sous [`KEY_SKILLS`] ([`skills_of`]) : absentes
/// ou illisibles, [`Skills::new()`] — un citoyen d'avant ce ticket repart au
/// plancher, jamais un refus.
///
/// La mémoire se relit sous [`KEY_MEMORY`] ([`memory_of`]) : absente ou
/// illisible, [`Memory::default()`] — un citoyen d'avant ce ticket, sans
/// panique. `refusal` n'y est jamais écrit et repart à `None` ([`Saved::memory`]).
///
/// La pause et le redémarrage demandé se relisent sous [`KEY_PAUSED`] et
/// [`KEY_SHOULD_RESTART`] ([`bool_of`]) : absents ou illisibles, `false` — un
/// citoyen d'avant ce ticket repart non en pause, sans redémarrage demandé,
/// comme `getBoolean` sur une clé absente.
///
/// Les compteurs de transition se relisent sous [`KEY_TRANSITION_DELAYS`]
/// ([`delays_of`]) : absents ou illisibles, vide — la table reconstruite repart
/// de zéro, comme un citoyen d'avant ce ticket ; jamais un refus, jamais un
/// préfixe appliqué à une table d'une autre longueur ([`Saved::delays`]).
///
/// Le compteur d'actions se relit sous [`KEY_ACTIONS_DONE`] ([`count_of`]) :
/// absent, illisible ou négatif, `0` — un citoyen d'avant ce ticket repart au
/// compteur à zéro, jamais un refus.
///
/// Le compteur de soin se relit sous [`KEY_UNTIL_HEAL_CHECK`] : absent ou hors
/// `1..=HEAL_CITIZENS_AFTER`, il repart à `HEAL_CITIZENS_AFTER` (cent ticks
/// pleins — un citoyen d'avant ce ticket, pas un soin rejoué d'un coup).
/// [`Saved::health`] n'est **pas** dans le compound (voir le champ) : elle repart
/// à `MAX_HEALTH` et le premier tick la relit sur l'entité.
/// [`Saved::last_walk_to`] non plus : il repart à `None`, et la cible encore
/// portée par la mémoire est poussée une fois de plus au premier tick.
pub fn from_compound(data: &Compound) -> Saved {
    let job = match data.get(&KEY_JOB_TYPE.into()) {
        Some(Tag::String(key)) => Job::from_saved_key(&key.to_string_lossy()),
        _ => None,
    };
    Saved {
        state: state_of(data, KEY_STATE).unwrap_or(CitizenState::Idle),
        last: state_of(data, KEY_LAST_STATE).unwrap_or(CitizenState::Idle),
        cadence: CitizenCadence {
            decide: int(data, KEY_DECIDE).unwrap_or(0),
            start_working: int(data, KEY_START_WORKING).unwrap_or(0),
            job: int(data, KEY_JOB).unwrap_or(0),
        },
        job,
        hut_pos: crate::hut::position_in(data, KEY_HUT),
        hut_level: int(data, KEY_HUT_LEVEL),
        worker: worker_of(data, KEY_WORKER).unwrap_or(WorkerState::Init),
        memory: memory_of(data),
        last_walk_to: None,
        delays: delays_of(data),
        unported: None,
        until_heal_check: heal_counter_of(data),
        health: MAX_HEALTH,
        skills: skills_of(data),
        paused: bool_of(data, KEY_PAUSED).unwrap_or(false),
        should_restart: bool_of(data, KEY_SHOULD_RESTART).unwrap_or(false),
        actions_done: count_of(data, KEY_ACTIONS_DONE)
            .and_then(|value| u32::try_from(value).ok())
            .unwrap_or(0),
    }
}

/// Les compétences relues du compound ([`KEY_SKILLS`]) : un sous-compound illisible
/// (un ordinal que `Skill` n'a pas, une expérience négative — tout ce que
/// [`Skills::from_compound`] refuse) ou d'une autre forme repart à
/// [`Skills::new()`], comme une clé absente : la machine neuve, jamais un refus.
/// Les compteurs de transition relus du compound ([`KEY_TRANSITION_DELAYS`]) :
/// un `IntArray` tenu dans la borne ([`MAX_TRANSITION_DELAYS`]).
/// Absente, d'une autre forme ou trop longue pour la borne :
/// [`TransitionDelays::default()`] (vide) — un citoyen d'avant ce ticket,
/// sans panique ; la table reconstruite repartira de zéro.
fn delays_of(data: &Compound) -> TransitionDelays {
    match data.get(&KEY_TRANSITION_DELAYS.into()) {
        Some(Tag::IntArray(values)) => {
            TransitionDelays::from_slice(values).unwrap_or_default()
        }
        _ => TransitionDelays::default(),
    }
}

fn skills_of(data: &Compound) -> Skills {
    match data.get(&KEY_SKILLS.into()) {
        Some(Tag::Compound(inner)) => {
            Skills::from_compound(inner).unwrap_or_else(|_| Skills::new())
        }
        _ => Skills::new(),
    }
}

/// La mémoire écrite sous [`KEY_MEMORY`] : un champ par nom de Java
/// (`delay`, `hasDelayed`, `exceptionTimer`, …, `ai/worker.rs:271-314`), les
/// positions en sous-compound `{x, y, z}` ([`crate::hut::position`]) écrites
/// seulement quand elles sont `Some`, `need` seulement quand il est `Some`.
/// `refusal` n'est jamais écrit : il est propre au tick en cours
/// ([`Saved::memory`]).
fn memory_compound(memory: &Memory) -> Compound {
    let mut inner = Compound::from([
        ("delay".into(), Tag::Int(memory.delay)),
        (
            "hasDelayed".into(),
            Tag::Byte(if memory.has_delayed { 1 } else { 0 }),
        ),
        (
            "exceptionTimer".into(),
            Tag::Int(i32::try_from(memory.exception_timer).unwrap_or(i32::MAX)),
        ),
        (
            "slotAt".into(),
            Tag::Int(i32::try_from(memory.slot_at).unwrap_or(i32::MAX)),
        ),
        ("dumpedItems".into(), Tag::Int(memory.dumped_items)),
        (
            "alreadyKept".into(),
            Tag::Int(i32::try_from(memory.kept).unwrap_or(i32::MAX)),
        ),
        (
            "pickUpCounter".into(),
            Tag::Int(i32::try_from(memory.pickup_counter).unwrap_or(i32::MAX)),
        ),
        ("workPosIndex".into(), Tag::Int(memory.work_pos_index)),
        (
            "pickUpCount".into(),
            Tag::Int(i32::try_from(memory.picked).unwrap_or(i32::MAX)),
        ),
        (
            "limitReached".into(),
            Tag::Byte(if memory.limit_reached { 1 } else { 0 }),
        ),
        ("ticksToComplain".into(), Tag::Int(memory.ticks_to_complain)),
    ]);
    if let Some(pos) = memory.walk_to {
        inner.insert(
            "walkTo".into(),
            crate::hut::position([pos.x, pos.y, pos.z]),
        );
    }
    if let Some(need) = memory.need {
        inner.insert(
            "needsCurrently".into(),
            Tag::Int(i32::try_from(need).unwrap_or(i32::MAX)),
        );
    }
    if let Some(pos) = memory.work_from {
        inner.insert(
            "workFrom".into(),
            crate::hut::position([pos.x, pos.y, pos.z]),
        );
    }
    if let Some(pos) = memory.target {
        inner.insert(
            "currentTarget".into(),
            crate::hut::position([pos.x, pos.y, pos.z]),
        );
    }
    if let Some(pos) = memory.block_to_mine {
        inner.insert(
            "blockToMine".into(),
            crate::hut::position([pos.x, pos.y, pos.z]),
        );
    }
    inner
}

/// La mémoire relue du compound ([`KEY_MEMORY`]) : absente ou d'une autre
/// forme, [`Memory::default()`] — un citoyen d'avant ce ticket. Champ par
/// champ, un entier illisible ou négatif (là où Java compte dans le positif)
/// repart à la valeur par défaut de ce champ, jamais un refus ; `refusal`
/// repart à `None`, il n'est jamais persisté ([`Saved::memory`]).
fn memory_of(data: &Compound) -> Memory {
    let Some(Tag::Compound(inner)) = data.get(&KEY_MEMORY.into()) else {
        return Memory::default();
    };
    let defaults = Memory::default();
    Memory {
        delay: int(inner, "delay").unwrap_or(defaults.delay),
        has_delayed: bool_of(inner, "hasDelayed").unwrap_or(defaults.has_delayed),
        exception_timer: count_of(inner, "exceptionTimer")
            .and_then(|value| u32::try_from(value).ok())
            .unwrap_or(defaults.exception_timer),
        slot_at: count_of(inner, "slotAt")
            .and_then(|value| usize::try_from(value).ok())
            .unwrap_or(defaults.slot_at),
        dumped_items: int(inner, "dumpedItems").unwrap_or(defaults.dumped_items),
        walk_to: pos_of(inner, "walkTo"),
        need: count_of(inner, "needsCurrently").and_then(|value| u32::try_from(value).ok()),
        kept: count_of(inner, "alreadyKept")
            .and_then(|value| u32::try_from(value).ok())
            .unwrap_or(defaults.kept),
        pickup_counter: count_of(inner, "pickUpCounter")
            .and_then(|value| u32::try_from(value).ok())
            .unwrap_or(defaults.pickup_counter),
        work_pos_index: int(inner, "workPosIndex").unwrap_or(defaults.work_pos_index),
        refusal: None,
        picked: count_of(inner, "pickUpCount")
            .and_then(|value| usize::try_from(value).ok())
            .unwrap_or(defaults.picked),
        limit_reached: bool_of(inner, "limitReached").unwrap_or(defaults.limit_reached),
        work_from: pos_of(inner, "workFrom"),
        ticks_to_complain: int(inner, "ticksToComplain").unwrap_or(defaults.ticks_to_complain),
        target: pos_of(inner, "currentTarget"),
        block_to_mine: pos_of(inner, "blockToMine"),
    }
}

/// Un booléen relu du compound, dans la largeur où il a été écrit : tout
/// entier non nul est vrai, comme `CompoundTag.getBoolean` relit un octet.
fn bool_of(data: &Compound, key: &str) -> Option<bool> {
    int(data, key).map(|value| value != 0)
}

/// Un compteur relu du compound : négatif, il est illisible — Java compte
/// dans le positif, une sauvegarde abîmée ne doit pas le rendre.
fn count_of(data: &Compound, key: &str) -> Option<i32> {
    int(data, key).filter(|value| *value >= 0)
}

/// Une position relue du sous-compound ([`crate::hut::position_in`]) :
/// absente ou illisible, `None` — pas de position devinée.
fn pos_of(data: &Compound, key: &str) -> Option<crate::ai::Pos> {
    crate::hut::position_in(data, key)
        .map(|[x, y, z]| crate::ai::Pos::new(x, y, z))
}

/// Le compteur de soin relu du compound : `1..=HEAL_CITIZENS_AFTER` seulement —
/// un zéro ou un débordement d'une sauvegarde abîmée repart au plein compte
/// plutôt que de soigner au tick suivant ou de ne jamais soigner.
fn heal_counter_of(data: &Compound) -> u32 {
    match int(data, KEY_UNTIL_HEAL_CHECK) {
        Some(left) if (1..=HEAL_CITIZENS_AFTER as i32).contains(&left) => left as u32,
        _ => HEAL_CITIZENS_AFTER,
    }
}

/// Un état par son nom de Java (`CitizenAI`'s `CitizenAIState` names).
fn state_of(data: &Compound, key: &str) -> Option<CitizenState> {
    let Some(Tag::String(name)) = data.get(&key.into()) else {
        return None;
    };
    let name = name.to_string_lossy();
    CitizenState::ALL
        .into_iter()
        .find(|state| state.java_name() == name)
}

/// Un état de machine par son nom de Java (`AIWorkerState`'s names).
fn worker_of(data: &Compound, key: &str) -> Option<WorkerState> {
    let Some(Tag::String(name)) = data.get(&key.into()) else {
        return None;
    };
    let name = name.to_string_lossy();
    WorkerState::ALL
        .into_iter()
        .find(|state| state.java_name() == name)
}

/// Un entier dans la largeur où il a été écrit, comme `CompoundTag.getInt` les
/// accepte toutes.
fn int(data: &Compound, key: &str) -> Option<i32> {
    match data.get(&key.into())? {
        Tag::Byte(value) => Some(i32::from(*value)),
        Tag::Short(value) => Some(i32::from(*value)),
        Tag::Int(value) => Some(*value),
        Tag::Long(value) => i32::try_from(*value).ok(),
        _ => None,
    }
}

/// L'encodeur du codec : [`to_compound`], qui ne peut pas échouer.
fn encode(saved: &Saved) -> Result<Compound, AttachmentError> {
    Ok(to_compound(saved))
}

/// Le décodeur du codec : [`from_compound`], qui ne peut pas échouer.
fn decode(data: &Compound) -> Result<Saved, AttachmentError> {
    Ok(from_compound(data))
}

/// Le type d'entité que ce module tique, et lui seul.
///
/// Le hook tourne pour **chaque** entité qui tique, chaque tick
/// (`entity_tick_pre.rs:19-23`) : cette comparaison est tout ce qu'une entité
/// qui n'est pas un citoyen coûte.
pub fn is_citizen(kind: &str) -> bool {
    kind == crate::citizen::KIND
}

/// `entity_join_level` : une entité citoyenne reçoit l'état de sa machine, une
/// fois, à son entrée dans le niveau.
///
/// `get` et non `set` : il n'écrit le défaut que si l'entité n'en porte pas. Un
/// citoyen qui revient de la sauvegarde a son compound, que le même `get` décode
/// (`crates/horizon-mod-runtime/src/attachments.rs:404-455`) — un `set` ici
/// effacerait l'état à chaque chargement de chunk.
pub fn enrol(host: &mut dyn ServerHost, entity: u32, kind: &str) -> bool {
    if !is_citizen(kind) {
        return false;
    }
    CITIZEN
        .get(host.attachments(), Holder::Entity(entity))
        .is_ok()
}

/// `entity_tick_pre` : une passe de la machine, lue et réécrite sur l'entité qui
/// la porte.
///
/// Le métier passé à [`Saved::advance`] est celui que la hutte a écrit
/// ([`Saved::job`]) : c'est lui qui décide de la branche
/// (`CitizenAI.java:246-262`) **et** de la table d'IA qui tique à `:92-104`.
/// La hutte que `Saved` porte ([`Saved::hut_pos`], [`Saved::hut_level`]) est
/// rendue à la scène de cette table par [`Saved::job_ai_reporting`] (`hut_facts`) :
/// le tick ne va pas la chercher dans la colonie.
pub fn entity_tick(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) {
    if !is_citizen(event.kind) {
        return;
    }
    let Ok(Some(mut saved)) =
        CITIZEN.get_existing(host.attachments(), Holder::Entity(event.entity))
    else {
        // Pas d'état : l'entité n'a pas été embauchée par ce port (ou elle est
        // antérieure à ce ticket et `enrol` la prendra à sa prochaine entrée).
        return;
    };
    let (situation, facts) = host_facts(&*host, event);
    let job = saved.job;
    let health_before = situation.needs.health;
    if saved.advance_with_facts(&situation, job, facts).is_err() {
        // Une transition illégale n'est pas un tick : rien n'est réécrit.
        return;
    }
    let _ = CITIZEN.set(host.attachments(), Holder::Entity(event.entity), saved);
    // **Le gain du soin retourne sur l'entité** (`EntityCitizen.java:897`,
    // `:906` : `getEntity().heal(amount)`) : sans cette écriture, le tick
    // suivant relirait la même santé basse sur l'entité et le soin ne
    // s'accumulerait jamais. Best-effort comme les autres écritures du hook,
    // et seulement quand la passe a réellement soigné — un citoyen en pleine
    // santé ne coûte aucun appel.
    let gained = saved.health - health_before;
    if gained > 0.0 {
        // La poignée vivante n'est demandée qu'ici : la lire à chaque tick coûtait un
        // `entity` de plus dans la séquence d'appels du faux hôte et cassait les tests
        // de cadence (mesuré le 11/12/2026, `un_citoyen_ticke_de_nuit_sous_la_pluie…`).
        if let Some(living) = host
            .entity(event.entity)
            .and_then(|entity| host.living(entity))
        {
            let _ = living.heal(host, gained);
        }
    }
    // **Les deux ordres que la mémoire porte sont joués** après la passe de
    // la machine et son écriture (`walk_to`, `block_to_mine`) : sans cette
    // lecture, ils restaient sérialisés puis jamais émis, et le citoyen ne
    // bougeait plus après l'embauche. Ce que le jeu a changé (cible de bloc
    // effacée, dernière marche poussée) est réécrit, pour que le tick
    // suivant ne rejoue ni l'un ni l'autre ; rien n'est demandé à l'hôte
    // quand la mémoire ne porte aucun des deux ordres.
    if play_memory_orders(&mut *host, event, &mut saved) {
        let _ = CITIZEN.set(host.attachments(), Holder::Entity(event.entity), saved);
    }
}

/// **Joue les ordres que la mémoire du dernier passage a laissés**
/// (`Saved::memory`), et rend `true` quand [`Saved`] a changé — cible de
/// bloc effacée, dernière marche poussée ou vidée — pour que l'appelant le
/// réécrive.
///
/// La marche copie la forme de l'embauche (`src/hire.rs:193`) : la cible est
/// lue par [`crate::hut::walk_to`] depuis la position de la mémoire, sa
/// `facing` depuis le bloc de la hutte du citoyen ([`Saved::hut_pos`], la
/// même lecture que `hire` fait sur la hutte qu'il embauche), à défaut
/// « north » ; la vitesse est celle du citoyen ([`crate::citizen::SPEED`]).
/// Elle n'est poussée que si la cible a changé depuis la dernière poussée
/// ([`Saved::last_walk_to`]) : un `move_to` par tick écraserait le chemin du
/// moteur. Le bloc à casser est détruit sur le niveau de l'entité
/// (`LevelRef::destroy_block`) avec les items lâchés au sol (`drop: true`,
/// pas de collecte), puis la cible est effacée de la mémoire pour ne pas
/// casser deux fois. Une mémoire sans les deux ordres ne coûte aucun appel.
fn play_memory_orders(
    host: &mut dyn ServerHost,
    event: &EntityTickPreEvent<'_>,
    saved: &mut Saved,
) -> bool {
    let mut changed = false;
    match saved.memory.walk_to {
        Some(pos) => {
            if saved.last_walk_to != Some(pos) {
                let facing = match saved.hut_pos {
                    Some(hut_pos) => host
                        .level(event.dimension)
                        .and_then(|level| {
                            level.block_property(&*host, hut_pos, crate::hire::FACING)
                        })
                        .unwrap_or_else(|| crate::hire::FACING_DEFAULT.to_owned()),
                    None => crate::hire::FACING_DEFAULT.to_owned(),
                };
                if let Some(mob) = host
                    .entity(event.entity)
                    .and_then(|entity| host.mob(entity))
                {
                    let _ = mob.move_to(
                        &mut *host,
                        crate::hut::walk_to([pos.x, pos.y, pos.z], &facing),
                        crate::citizen::SPEED,
                    );
                    saved.last_walk_to = Some(pos);
                    changed = true;
                }
            }
        }
        None => {
            if saved.last_walk_to.is_some() {
                saved.last_walk_to = None;
                changed = true;
            }
        }
    }
    if let Some(pos) = saved.memory.block_to_mine {
        if let Some(level) = host.level(event.dimension) {
            let _ = level.destroy_block(&mut *host, [pos.x, pos.y, pos.z], true, None, false);
            saved.memory.block_to_mine = None;
            changed = true;
        }
    }
    changed
}

/// La scène des défauts, déplacée à la position de la situation : c'est le
/// chemin de [`Saved::advance`] hors hook, où l'appelant a déjà lu le monde
/// dans sa [`Situation`].
fn facts_of(situation: &Situation) -> WorldFacts {
    let mut facts = WorldFacts::default();
    facts.worker.at = situation.at.into();
    facts
}

/// Les faits que ce tick lit sur le monde : la position de bloc du citoyen,
/// sa santé, l'heure de son niveau et la pluie à cette position.
///
/// **Le host d'un hook donne ces faits** — l'affirmation inverse qui vivait ici
/// était fausse. Les lectures sont les méthodes de poignée que l'API remet à
/// un mod : `EntityRef::block_position` (`mod_api_generated_host.rs:534`, lue
/// en production par `src/permissions_api/entities.rs:162-164`),
/// `LevelRef::day_time` (`mod_api_generated_host.rs:1876`) et
/// `LevelRef::is_raining_at` (`mod_api_generated_host.rs:2000`), sur le niveau
/// que `host.level(event.dimension)` nomme (`EntitiesHost::level`,
/// `host/entities.rs:39` ; la dimension est sur l'événement,
/// `mod_api_generated.rs:12054`). La santé passe par `host.living(entity)`
/// (`host/living.rs:15`, le patron de `src/entity_mobs/spawn.rs:438`) puis
/// `LivingRef::health` (`mod_api_generated_host.rs:2750`, `living_health`
/// `host/living.rs:102`) — `EntityRef` n'a pas de santé. Aucune API ni
/// aucun compound nouveaux.
///
/// **Repli, fait par fait, sans panique.** Une entité que `host.entity` ne
/// rend pas (ou sans position lisible) laisse la situation à l'origine et la
/// scène à ses défauts (`WorldFacts::default()`, ouvrier à `Pos(0, 64, 0)`,
/// `ai/facts.rs:288`) ; une entité absente, que `host.living` ne rend pas
/// vivante ou dont la santé ne se lit pas laisse `needs.health` à
/// `MAX_HEALTH` (20.0, `src/citizens/needs.rs:42`), le défaut de
/// [`Situation::worker`] ; un niveau absent laisse l'heure et la pluie aux
/// défauts de [`Situation::worker`] (jour `0`, sec), la position relue
/// restant acquise. L'heure et la pluie n'ont pas de champ dans `WorldFacts`
/// (`ai/facts.rs:994-1005`) : elles vivent dans `Situation::world`, que la
/// décision lit ; la scène du métier reçoit la position
/// (`WorkerFacts::at`, `ai/facts.rs:262`).
///
/// Les autres faits restent aux défauts — effets, inventaire, repas,
/// maladie, deuil, raid : hors de ce ticket, comme dans le reste du port.
fn host_facts(host: &dyn ServerHost, event: &EntityTickPreEvent<'_>) -> (Situation, WorldFacts) {
    let entity = host.entity(event.entity);
    let at = entity.and_then(|entity| entity.block_position(host));
    let mut situation = Situation::worker(at.unwrap_or([0, 0, 0]));
    // Java `CitizenSleepHandler.shouldGoSleep` : `homePos == null` → `return false`.
    // Le port n'a aucune résidence portée : la situation du tick ne doit pas
    // inventer la position du citoyen comme maison (`Situation::worker` garde
    // cette forme pour les tests). Sans maison, pas de sommeil : le métier continue.
    situation.home = None;
    situation.needs.health = entity
        .and_then(|entity| host.living(entity))
        .and_then(|living| living.health(host))
        .unwrap_or(MAX_HEALTH);
    if let Some(level) = host.level(event.dimension) {
        if let Some(day_time) = level.day_time(host) {
            situation.world.day_time = day_time;
        }
        if let Some(raining) = level.is_raining_at(host, situation.at) {
            situation.world.raining = raining;
        }
    }
    let facts = match at {
        Some(_) => facts_of(&situation),
        None => WorldFacts::default(),
    };
    (situation, facts)
}

#[cfg(test)]
mod tests {
    use super::*;

    use mod_api::__private::game::{BackendMutRefOf, BackendRefOf};
    use mod_api::{
        Backend, BackendMut, BackendMutRef, BackendRef, EntityRef, Host, ItemStack, LevelRef,
        LivingRef, MobRef, StackWriteError,
    };

    /// Un hôte de test pour les lectures de santé : `FakeHost` n'implémente ni
    /// `LivingHost` ni `LivingBackend`/`LivingBackendMut` (le manque M-11,
    /// `src/entity_mobs/e2e.rs:43`) —
    /// `impl_host_areas!` y génère des impls vides dont les défauts sont des
    /// `unimplemented!` (`world/phase.rs:247`), pas des `None`. Le périmètre de
    /// ce ticket interdit `src/harness/` : ce double délègue donc tout au
    /// `FakeHost` intérieur (journal des appels compris) et ne répond que
    /// `living`/`living_health`, sans rien enregistrer — aucun `Call` ne nomme
    /// cet appel (`src/harness/calls.rs:10-57`), les séquences `tags()` des
    /// tests consommateurs restent celles du faux monde. Il note aussi les
    /// blocs détruits (`destroyed`, position et les deux drapeaux `drop`/
    /// `collect`) : aucun `Call` ne nomme `level_destroy_block` non plus, et
    /// le périmètre de ce ticket interdit toujours `src/harness/`.
    struct SanteHost {
        inner: crate::harness::FakeHost,
        health: Option<f32>,
        destroyed: Vec<([i32; 3], bool, bool)>,
    }

    impl SanteHost {
        fn new(health: Option<f32>) -> SanteHost {
            SanteHost {
                inner: crate::harness::FakeHost::new(),
                health,
                destroyed: Vec::new(),
            }
        }
    }

    impl std::ops::Deref for SanteHost {
        type Target = crate::harness::FakeHost;

        fn deref(&self) -> &crate::harness::FakeHost {
            &self.inner
        }
    }

    impl std::ops::DerefMut for SanteHost {
        fn deref_mut(&mut self) -> &mut crate::harness::FakeHost {
            &mut self.inner
        }
    }

    impl mod_api::prelude::EntitiesHost for SanteHost {
        fn entity(&self, id: u32) -> Option<EntityRef> {
            <crate::harness::FakeHost as mod_api::prelude::EntitiesHost>::entity(&self.inner, id)
        }

        fn level(&self, dimension: &str) -> Option<LevelRef> {
            <crate::harness::FakeHost as mod_api::prelude::EntitiesHost>::level(
                &self.inner, dimension,
            )
        }
    }

    impl mod_api::prelude::LivingHost for SanteHost {
        fn living(&self, entity: EntityRef) -> Option<LivingRef> {
            self.inner
                .level
                .mob(entity.id())
                .map(|_| LivingRef::new(entity))
        }
    }

    impl mod_api::prelude::MobsHost for SanteHost {
        fn mob(&self, entity: EntityRef) -> Option<MobRef> {
            <crate::harness::FakeHost as mod_api::prelude::MobsHost>::mob(&self.inner, entity)
        }
    }

    impl mod_api::prelude::ModStateHost for SanteHost {
        fn attachments(&mut self) -> &mut dyn mod_api::AttachmentStore {
            <crate::harness::FakeHost as mod_api::prelude::ModStateHost>::attachments(
                &mut self.inner,
            )
        }
    }

    impl mod_api::prelude::EntitiesBackend for SanteHost {
        fn entity_block_position(&self, entity: EntityRef) -> Option<[i32; 3]> {
            <crate::harness::FakeHost as mod_api::prelude::EntitiesBackend>::entity_block_position(
                &self.inner, entity,
            )
        }
    }

    impl mod_api::prelude::LevelsBackend for SanteHost {
        fn level_day_time(&self, level: LevelRef) -> Option<i64> {
            <crate::harness::FakeHost as mod_api::prelude::LevelsBackend>::level_day_time(
                &self.inner, level,
            )
        }

        fn level_is_raining_at(&self, level: LevelRef, pos: [i32; 3]) -> Option<bool> {
            <crate::harness::FakeHost as mod_api::prelude::LevelsBackend>::level_is_raining_at(
                &self.inner, level, pos,
            )
        }

        fn level_block_property(
            &self,
            level: LevelRef,
            pos: [i32; 3],
            key: &str,
        ) -> Option<String> {
            <crate::harness::FakeHost as mod_api::prelude::LevelsBackend>::level_block_property(
                &self.inner, level, pos, key,
            )
        }
    }

    impl mod_api::prelude::LivingBackend for SanteHost {
        fn living_health(&self, _living: LivingRef) -> Option<f32> {
            self.health
        }
    }

    /// Le soin n'était pas couvert par le `impl_backend_mut_areas!` global : sans
    /// `except(living)` il générait un `living_heal` au corps par défaut, qui panique
    /// `mod API living_heal is unavailable during Packages` (`world/phase.rs:258`) —
    /// mesuré le 11/12/2026 sur le test du centième tick, alors que les douze tests de
    /// `citizens::needs` passaient. Le double applique le soin à sa propre santé,
    /// plafonné comme `LivingEntity.heal`, et refuse une entité sans santé.
    impl mod_api::prelude::LivingBackendMut for SanteHost {
        fn living_heal(&mut self, _living: LivingRef, amount: f32) -> bool {
            match self.health {
                Some(health) if amount.is_finite() => {
                    self.health = Some((health + amount).min(MAX_HEALTH));
                    true
                }
                _ => false,
            }
        }
    }

    /// La marche du tick délègue au faux monde : elle y est journalisée
    /// (`Call::MoveTo`, `src/harness/host.rs:350`), comme les lectures ci-dessus.
    impl mod_api::prelude::MobsBackendMut for SanteHost {
        fn mob_move_to(&mut self, mob: MobRef, at: [f64; 3], speed: f64) -> bool {
            <crate::harness::FakeHost as mod_api::prelude::MobsBackendMut>::mob_move_to(
                &mut self.inner, mob, at, speed,
            )
        }
    }

    /// Le bloc cassé du tick : le faux monde n'a pas de `Call` pour
    /// `level_destroy_block` (`src/harness/calls.rs` est fermé, et hors
    /// périmètre), le double note donc la position et les drapeaux dans
    /// [`SanteHost::destroyed`] et rend « cassé, rien lâché » — ce que le
    /// faux monde rendrait pour un bloc sans butin.
    impl mod_api::prelude::LevelsBackendMut for SanteHost {
        fn level_destroy_block(
            &mut self,
            _level: LevelRef,
            pos: [i32; 3],
            drop: bool,
            _tool: Option<&ItemStack>,
            collect: bool,
        ) -> Result<Option<Vec<ItemStack>>, StackWriteError> {
            self.destroyed.push((pos, drop, collect));
            Ok(Some(Vec::new()))
        }
    }

    /// Vide : le `except(living)` de `impl_backend_areas!` ci-dessous saute aussi
    /// `LivingClientBackend`, que le trait composé `Backend` exige quand même —
    /// le même geste que `PlayersClientBackend` dans `src/harness/host.rs:289-292`.
    impl mod_api::prelude::LivingClientBackend for SanteHost {}

    impl mod_api::LevelHost for SanteHost {}

    impl Host for SanteHost {
        fn backend(&self) -> Option<BackendRef<'_>> {
            Some(<BackendRef<'_> as BackendRefOf<'_>>::of(self))
        }
    }

    impl ServerHost for SanteHost {
        fn backend_mut(&mut self) -> Option<BackendMutRef<'_>> {
            Some(<BackendMutRef<'_> as BackendMutRefOf<'_>>::of(self))
        }
    }

    impl Backend for SanteHost {}
    impl BackendMut for SanteHost {}

    mod_api::impl_host_areas!(SanteHost, except(entities, living, mobs, mod_state));
    mod_api::impl_server_host_areas!(SanteHost);
    mod_api::impl_backend_areas!(SanteHost, except(entities, levels, living));
    mod_api::impl_backend_mut_areas!(SanteHost, except(levels, living, mobs));

    /// Un citoyen embauché à la maison, à midi, en pleine forme : sa décision est
    /// `WORK` (`CitizenAI.java:250-257`).
    fn worker() -> Situation {
        Situation {
            world: crate::citizens::World::at_day_time(crate::citizens::NOON),
            ..Situation::worker([0, 64, 0])
        }
    }

    /// **La santé lue décide.** Un citoyen à 4 PV — sous `SEEK_DOCTOR_HEALTH`
    /// (`src/citizens/needs.rs:44`) — et 5 de saturation — sous
    /// `LOW_SATURATION` (`:36`) — mange (`CitizenAI.java:297`, `shouldEat`
    /// `needs.rs:283`) là où le même citoyen en pleine forme travaille : le
    /// `MAX_HEALTH` des défauts, que `host_facts` remplace par la vraie santé.
    #[test]
    fn blesse_et_affame_il_mange_plutot_que_travailler() {
        let mut blesse = worker();
        blesse.needs.health = 4.0;
        blesse.needs.saturation = 5.0;
        assert_eq!(
            blesse.first_rung(CitizenState::Idle),
            crate::citizens::Rung::Eat,
            "CitizenAI.java:297 — blessé et affamé, il s'arrête pour manger"
        );

        let mut frais = worker();
        frais.needs.saturation = 5.0;
        assert_eq!(
            frais.needs.health, MAX_HEALTH,
            "le point de départ du fixture : pleine santé"
        );
        assert_eq!(
            frais.first_rung(CitizenState::Idle),
            crate::citizens::Rung::Work,
            "même saturation, pleine santé : il travaille"
        );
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

    /// **Le chemin branché, pas seulement la machine.** Le citoyen embauché avance
    /// de tick en tick avec ses trois cadences : la décision (`CitizenAI.java:65`),
    /// `WORK -> WORKING` (`:81-90`), l'IA du métier (`:92-104`).
    #[test]
    fn un_citoyen_embauche_avance_a_ses_trois_cadences() {
        let situation = worker();
        let mut saved = Saved::new();

        // :65 — la première visite décide, et le compteur repart à dix.
        let first = saved.advance(&situation, None).expect("Idle -> Work est légal");
        assert_eq!(
            first.map(CitizenStep::source),
            Some("CitizenAI.java:65"),
            "la décision tombe au premier tick"
        );
        assert_eq!(saved.state, CitizenState::Work);
        assert_eq!(saved.last, CitizenState::Work);
        assert_eq!(saved.cadence.decide_left(), DECIDE_TICKRATE as i32);

        // :81-90 — le métier démarre au tick suivant, sans toucher `lastState`.
        let second = saved.advance(&situation, None).expect("Work -> Working est légal");
        assert_eq!(second.map(CitizenStep::source), Some("CitizenAI.java:81-90"));
        assert_eq!(saved.state, CitizenState::Working);
        assert_eq!(saved.last, CitizenState::Work);

        // :65 — dix ticks entre deux décisions : `WORK -> WORKING` a consommé une
        // visite du compteur, donc huit ticks plus tard il en reste un, et le
        // neuvième le ramène à dix.
        assert_eq!(saved.cadence.decide_left(), 9, "le tick de :81-90 compte aussi");
        for _ in 0..8 {
            saved.advance(&situation, None).expect("légal");
        }
        assert_eq!(saved.cadence.decide_left(), 1, "neuf ticks après la décision");
        saved.advance(&situation, None).expect("légal");
        assert_eq!(
            saved.cadence.decide_left(),
            DECIDE_TICKRATE as i32,
            "le dixième tick est la décision (CitizenAI.java:65)"
        );

        // :92-104 — l'IA du métier tique un tick sur cinq : deux fois sur dix.
        let mut job_ticks = 0;
        for _ in 0..10 {
            if let Some(CitizenStep::JobAi) = saved.advance(&situation, None).expect("légal") {
                job_ticks += 1;
            }
        }
        assert_eq!(job_ticks, 2, "10 / JOB_TICKRATE (CitizenAI.java:92-104)");
        assert_eq!(
            saved.state,
            CitizenState::Working,
            "le citoyen reste en WORKING : c'est la décision répétée qui le tient là"
        );
    }

    /// **La survie.** Écrit dans le compound, relu depuis le compound, même
    /// citoyen — état et compteurs.
    #[test]
    fn l_etat_du_citoyen_survit_a_une_relecture_du_compound() {
        let situation = worker();
        let mut saved = Saved::new();
        saved.advance(&situation, None).expect("légal"); // Work
        saved.advance(&situation, None).expect("légal"); // Working
        saved.advance(&situation, None).expect("légal"); // un tic d'IA

        let data = to_compound(&saved);
        let back = from_compound(&data);
        assert_eq!(back, saved, "même état, mêmes compteurs");
        assert_eq!(back.state, CitizenState::Working);
        assert_eq!(back.last, CitizenState::Work);
        assert_eq!(back.cadence.job_left(), JOB_TICKRATE as i32);

        // Un compound vide est une machine neuve, jamais un refus.
        assert_eq!(from_compound(&Compound::default()), Saved::new());
    }

    #[test]
    fn l_attachement_porte_un_codec_et_ni_copie_a_la_mort_ni_sync() {
        assert_eq!(CITIZEN.namespace, NAMESPACE);
        assert_eq!(CITIZEN.name, ATTACHMENT_NAME);
        assert!(
            CITIZEN.codec.is_some(),
            "sans codec, rien ne survit à une sauvegarde"
        );
        assert!(!CITIZEN.copy_on_death, "le citoyen est l'entité");
        assert!(!CITIZEN.sync, "aucun client ne lit cet état");
        assert_eq!((CITIZEN.default)(), Saved::new());
    }

    /// **Le filtre du hook.** `entity_tick_pre` est appelé pour chaque entité qui
    /// tique ; un marchand errant ordinaire ne doit rien coûter. Le faux hôte
    /// panique sur tout appel non prévu (`harness/host.rs:1-10`) : s'il était
    /// touché, ce test tomberait.
    #[test]
    fn un_marchand_errant_qui_n_est_pas_un_citoyen_n_est_pas_ticke() {
        assert!(is_citizen(crate::citizen::KIND));
        assert!(
            !is_citizen("minecraft:wandering_trader"),
            "le modèle n'est pas le type : `src/citizen.rs:14`"
        );

        let mut host = crate::harness::FakeHost::new();
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 42,
            kind: "minecraft:wandering_trader",
            cancelled: false,
        };
        entity_tick(&mut host, &event);
        assert!(host.calls().is_empty(), "aucun appel pour un marchand errant");
    }

    /// **Les faits du monde nourrissent la situation et la scène.** Un citoyen
    /// en `(12, 64, -3)`, de nuit sous la pluie : `Situation::at`, l'heure et la
    /// pluie sont ceux du faux monde, pas les défauts, et la scène du métier
    /// porte la même position (`WorkerFacts::at`). L'heure et la pluie n'ont
    /// pas de champ dans `WorldFacts` (`ai/facts.rs:994-1005`) : elles sont
    /// prouvées sur `Situation::world`, que la décision lit.
    #[test]
    fn les_faits_du_monde_nourrissent_la_situation_et_la_scene() {
        let mut host = SanteHost::new(Some(4.0));
        host.level.spawn(7, crate::citizen::KIND, Vec::new()).at = [12, 64, -3];
        let nuit = crate::citizens::NIGHT + 400;
        host.level.set_day_time(nuit);
        host.level.set_raining(true);
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        let (situation, facts) = host_facts(&host, &event);
        assert_eq!(situation.at, [12, 64, -3]);
        assert_eq!(
            situation.home, None,
            "sans résidence portée, la situation du tick ne donne pas la position \
             du citoyen comme maison"
        );
        assert!(
            !crate::citizens::should_go_sleep(
                situation.home,
                situation.at,
                &situation.world,
                situation.work_longer,
                situation.invisible
            ),
            "de nuit (`NIGHT + 400`), sans maison `should_go_sleep` est faux \
             (`CitizenSleepHandler.java` : `homePos == null` → `return false`) : \
             le citoyen reste sur son métier au lieu de coucher en plein champ"
        );
        assert_eq!(situation.world.day_time, nuit);
        assert_ne!(
            situation.world.day_time,
            crate::citizens::World::default().day_time,
            "l'heure lue n'est pas le défaut"
        );
        assert!(situation.world.raining, "la pluie lue n'est pas le défaut sec");
        assert_eq!(
            situation.needs.health, 4.0,
            "la santé lue sur l'entité vivante, pas le défaut MAX_HEALTH"
        );
        assert_eq!(
            facts.worker.at,
            crate::ai::Pos::new(12, 64, -3),
            "la scène du métier porte la position du citoyen"
        );
        assert_eq!(
            host.tags(),
            [
                "entity",
                "entity_block_position",
                "level",
                "level_day_time",
                "level_is_raining_at"
            ],
            "les trois lectures, dans l'ordre"
        );
    }

    /// **Le tick du hook lit le monde, pas les défauts.** Le même citoyen, de
    /// nuit sans résidence portée : pas de sommeil (`homePos == null` →
    /// `return false`, `CitizenSleepHandler.java`), la première décision est
    /// la pluie (`CitizenAI.java:232-241`, état `IDLE`), là où les défauts
    /// (jour 0, sec) répondaient le travail (`:250-257`).
    #[test]
    fn un_citoyen_ticke_de_nuit_sous_la_pluie_sans_residence_ne_dort_pas() {
        use mod_api::prelude::ModStateHost;

        let mut host = SanteHost::new(Some(MAX_HEALTH));
        host.level.spawn(7, crate::citizen::KIND, Vec::new()).at = [12, 64, -3];
        host.level.set_day_time(crate::citizens::NIGHT + 400);
        host.level.set_raining(true);
        assert!(enrol(&mut host, 7, crate::citizen::KIND));
        let mut saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("enrol a écrit l'état par défaut");
        saved.job = Some(Job::Builder);
        let _ = CITIZEN.set(host.attachments(), Holder::Entity(7), saved);
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        entity_tick(&mut host, &event);
        let saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("l'état reste sur l'entité après le tick");
        assert_ne!(
            saved.state,
            CitizenState::Sleep,
            "de nuit sans résidence, le citoyen ne va pas dormir en plein champ"
        );
        assert_eq!(
            saved.state,
            CitizenState::Idle,
            "sous la pluie lue par le hook, la décision est `IDLE` \
             (mauvais temps, CitizenAI.java:232-241), pas le travail que \
             répondaient les défauts (jour 0, sec)"
        );
        assert_eq!(
            host.tags(),
            [
                "entity",
                "entity_block_position",
                "level",
                "level_day_time",
                "level_is_raining_at"
            ]
        );
    }

    /// **Le soin du tick.** Un citoyen à 1 PV (`SanteHost`, saturation au
    /// défaut plein : `heal_amount` = 2) ne regagne rien pendant 99 ticks, puis
    /// la passe du 100e (`HEAL_CITIZENS_AFTER`, `EntityCitizen.java:279`)
    /// lui rend 2 PV dans l'état persisté et remet le compteur à cent. Le
    /// gain est aussi écrit sur l'hôte (`LivingRef::heal`) : sans cette écriture
    /// l'état persisté grandirait seul et le tick suivant relirait 1 PV — le
    /// second passage le prouve en montant à 5 PV, pas en repartant de 1.
    /// Le compteur survit à un aller-retour compound (un rechargement de chunk ne
    /// rejoue pas cent ticks), la santé non — elle repart à `MAX_HEALTH` et se
    /// relit sur l'entité, comme Java (attribut d'entité, pas de compound).
    #[test]
    fn un_citoyen_blesse_regagne_des_points_de_vie_au_centieme_tick() {
        use mod_api::prelude::ModStateHost;

        let mut host = SanteHost::new(Some(1.0));
        host.level.spawn(7, crate::citizen::KIND, Vec::new()).at = [12, 64, -3];
        assert!(enrol(&mut host, 7, crate::citizen::KIND));
        let mut saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("enrol a écrit l'état par défaut");
        saved.job = Some(Job::Builder);
        saved.state = CitizenState::Working;
        saved.last = CitizenState::Work;
        let _ = CITIZEN.set(host.attachments(), Holder::Entity(7), saved);
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        for _ in 0..99 {
            entity_tick(&mut host, &event);
        }
        let saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("l'état reste sur l'entité après le tick");
        assert_eq!(saved.health, 1.0, "aucun soin avant le passage des cent ticks");
        assert_eq!(host.health, Some(1.0), "rien d'écrit sur l'entité avant le passage");
        assert_eq!(saved.until_heal_check, 1, "le compteur a descendu de 99");
        let halfway = from_compound(&to_compound(&saved));
        assert_eq!(
            halfway.until_heal_check, 1,
            "le compteur survit au compound : pas de soin rejoué au rechargement"
        );
        assert_eq!(
            halfway.health, MAX_HEALTH,
            "la santé n'est pas dans le compound (Java : attribut d'entité)"
        );

        entity_tick(&mut host, &event);
        let saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("l'état reste sur l'entité après le tick");
        assert_eq!(saved.health, 3.0, "1 PV + le soin plein (saturation pleine)");
        assert_eq!(saved.until_heal_check, HEAL_CITIZENS_AFTER, "le compteur repart");
        assert_eq!(
            host.health,
            Some(3.0),
            "le gain est écrit sur l'entité (`getEntity().heal`, `EntityCitizen.java:897`), \
             pas seulement dans l'état persisté"
        );

        for _ in 0..HEAL_CITIZENS_AFTER {
            entity_tick(&mut host, &event);
        }
        let saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("l'état reste sur l'entité après le tick");
        assert_eq!(saved.health, 5.0, "3 PV + le soin plein du second passage");
        assert_eq!(
            host.health,
            Some(5.0),
            "le soin s'accumule sur l'entité : relu à 3 PV au second passage, \
             pas reparti du 1 PV initial"
        );
    }

    /// **La marche posée par la scène est jouée une fois.** Le citoyen
    /// embauché sans hutte (donc `facing` « north » par défaut) porte une
    /// cible neuve dans sa mémoire : le tick la pousse au moteur à
    /// [`crate::hut::walk_to`] à [`crate::citizen::SPEED`], et le tick
    /// suivant, sur la même cible, ne la repousse pas — un `move_to` par
    /// tick écraserait le chemin (`hire.rs:193` est la forme copiée).
    #[test]
    fn une_cible_de_marche_nouvelle_emet_un_seul_move_to() {
        use crate::harness::Call;
        use mod_api::prelude::ModStateHost;

        let mut host = SanteHost::new(Some(MAX_HEALTH));
        host.level.spawn(7, crate::citizen::KIND, Vec::new()).at = [12, 64, -3];
        assert!(enrol(&mut host, 7, crate::citizen::KIND));
        let mut saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("enrol a écrit l'état par défaut");
        saved.job = Some(Job::Builder);
        saved.memory.walk_to = Some(crate::ai::Pos::new(3, 64, -7));
        let _ = CITIZEN.set(host.attachments(), Holder::Entity(7), saved);
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        entity_tick(&mut host, &event);
        entity_tick(&mut host, &event);
        let moves: Vec<([f64; 3], f64)> = host
            .calls()
            .iter()
            .filter_map(|call| match call {
                Call::MoveTo { at, speed } => Some((*at, *speed)),
                _ => None,
            })
            .collect();
        assert_eq!(
            moves,
            vec![(
                crate::hut::walk_to([3, 64, -7], crate::hire::FACING_DEFAULT),
                crate::citizen::SPEED,
            )],
            "un seul `move_to`, à la cible de la mémoire et à la vitesse du citoyen"
        );
    }

    /// **Sans cible, la dernière poussée est vidée sans appeler l'hôte.**
    /// Quand `walk_to` devient `None`, le marqueur ne doit pas survivre :
    /// un retour ultérieur à la même cible réémettra.
    #[test]
    fn walk_to_absente_vide_la_cible_poussee_sans_appeler_l_hote() {
        let mut host = crate::harness::FakeHost::new();
        let mut saved = Saved::new();
        saved.last_walk_to = Some(crate::ai::Pos::new(1, 64, 1));
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        assert!(play_memory_orders(&mut host, &event, &mut saved));
        assert_eq!(saved.last_walk_to, None);
        assert!(host.calls().is_empty(), "aucun ordre, aucun appel");
    }

    /// **Le bloc nommé par la mémoire est cassé une fois.** Les items sont
    /// lâchés au sol (`drop: true`, pas de collecte) et la cible effacée de
    /// la mémoire réécrite : le tick suivant ne casse pas deux fois.
    #[test]
    fn une_cible_de_bloc_est_detruite_une_seule_fois() {
        use mod_api::prelude::ModStateHost;

        let mut host = SanteHost::new(Some(MAX_HEALTH));
        host.level.spawn(7, crate::citizen::KIND, Vec::new()).at = [12, 64, -3];
        assert!(enrol(&mut host, 7, crate::citizen::KIND));
        let mut saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("enrol a écrit l'état par défaut");
        saved.job = Some(Job::Builder);
        saved.memory.block_to_mine = Some(crate::ai::Pos::new(5, 64, 5));
        let _ = CITIZEN.set(host.attachments(), Holder::Entity(7), saved);
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        entity_tick(&mut host, &event);
        entity_tick(&mut host, &event);
        assert_eq!(
            host.destroyed,
            vec![([5, 64, 5], true, false)],
            "un destroy de la position de la mémoire, items lâchés, une fois pour deux ticks"
        );
        let saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("l'état reste sur l'entité après le tick");
        assert_eq!(
            saved.memory.block_to_mine, None,
            "la cible est effacée de la mémoire réécrite"
        );
    }

    /// **Mémoire vide, aucun des deux ordres.** Ni marche ni bloc à casser :
    /// le tick ne pousse rien et ne casse rien (les lectures de faits du
    /// tick restent celles d'avant — `host_facts`).
    #[test]
    fn memoire_vide_n_emet_ni_marche_ni_destroy() {
        use crate::harness::Call;
        use mod_api::prelude::ModStateHost;

        let mut host = SanteHost::new(Some(MAX_HEALTH));
        host.level.spawn(7, crate::citizen::KIND, Vec::new()).at = [12, 64, -3];
        assert!(enrol(&mut host, 7, crate::citizen::KIND));
        let mut saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("enrol a écrit l'état par défaut");
        saved.job = Some(Job::Builder);
        let _ = CITIZEN.set(host.attachments(), Holder::Entity(7), saved);
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        entity_tick(&mut host, &event);
        assert!(
            host.calls()
                .iter()
                .all(|call| !matches!(call, Call::MoveTo { .. })),
            "aucun `move_to` sur une mémoire vide"
        );
        assert!(host.destroyed.is_empty(), "aucun bloc cassé sur une mémoire vide");
    }

    /// **Le repli.** Entité introuvable et niveau absent : les défauts actuels,
    /// sans panique. Niveau absent seul : l'heure et la pluie restent aux
    /// défauts, la position relue est acquise.
    #[test]
    fn sans_entite_ni_niveau_les_defauts_restent_sans_panique() {
        let host = crate::harness::FakeHost::new();
        let event = EntityTickPreEvent {
            dimension: "minecraft:the_end",
            entity: 99,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        let (situation, facts) = host_facts(&host, &event);
        let mut expected = Situation::worker([0, 0, 0]);
        expected.home = None;
        assert_eq!(situation, expected);
        assert_eq!(facts, WorldFacts::default());
        assert_eq!(host.tags(), ["entity", "level"]);

        let mut host = SanteHost::new(None);
        host.level.spawn(7, crate::citizen::KIND, Vec::new()).at = [12, 64, -3];
        host.level.set_day_time(crate::citizens::NIGHT + 400);
        host.level.set_raining(true);
        let event = EntityTickPreEvent {
            dimension: "minecraft:the_end",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        let (situation, facts) = host_facts(&host, &event);
        assert_eq!(situation.at, [12, 64, -3]);
        assert_eq!(
            situation.world,
            crate::citizens::World::default(),
            "sans niveau, l'heure et la pluie restent aux défauts"
        );
        assert_eq!(facts.worker.at, crate::ai::Pos::new(12, 64, -3));
        assert_eq!(
            situation.needs.health, MAX_HEALTH,
            "santé illisible : le repli MAX_HEALTH, pas une panique"
        );
        assert_eq!(host.tags(), ["entity", "entity_block_position", "level"]);
    }

    /// **Le métier d'un citoyen embauché.** `Saved::with_job` l'écrit, le
    /// compound le relit sous [`KEY_JOB_TYPE`], et un compound d'avant la clé
    /// rend `None` sans panique.
    #[test]
    fn le_metier_survit_a_une_relecture_du_compound() {
        let saved = Saved::with_job(Job::Builder);
        let data = to_compound(&saved);
        assert_eq!(
            data.get(&KEY_JOB_TYPE.into()),
            Some(&Tag::String("minecolonies:builder".into())),
            "la clé de registre de `AbstractJob.serializeNBT`"
        );
        let back = from_compound(&data);
        assert_eq!(back, saved, "même métier, même machine");
        assert_eq!(back.job, Some(Job::Builder));

        // Un citoyen d'avant ce ticket : sa clé n'existe pas.
        let old = Compound::from([(KEY_STATE.into(), Tag::String("IDLE".into()))]);
        assert_eq!(from_compound(&old).job, None, "pas de clé, pas de métier");
        assert_eq!(from_compound(&Compound::default()).job, None);

        // Un métier que ce port ne connaît pas, ou d'un autre namespace.
        for name in ["minecolonies:nosuchjob", "othermod:builder"] {
            let data = Compound::from([(KEY_JOB_TYPE.into(), Tag::String(name.into()))]);
            assert_eq!(from_compound(&data).job, None, "{name}");
        }
    }

    /// **La hutte d'un citoyen embauché survit au compound, et l'ancien save
    /// garde son sens.** `Saved::with_hut` écrit la position sous [`KEY_HUT`]
    /// (le sous-compound `{x, y, z}` de `hut::position`) et le niveau sous
    /// [`KEY_HUT_LEVEL`] ; un compound sans ces clés se relit sans hutte, comme
    /// le citoyen d'avant ce ticket — jamais un refus, jamais une hutte devinée.
    #[test]
    fn la_hutte_survit_a_une_relecture_du_compound() {
        let saved = Saved::with_hut(Job::Builder, [10, 64, -10], 3);
        let data = to_compound(&saved);
        assert_eq!(
            data.get(&KEY_HUT.into()),
            Some(&crate::hut::position([10, 64, -10])),
            "la position, dans le format `BlockPosUtil` des autres liens du port"
        );
        assert_eq!(
            data.get(&KEY_HUT_LEVEL.into()),
            Some(&Tag::Int(3)),
            "le niveau lu dans le compound de la hutte à l'embauche"
        );
        assert_eq!(from_compound(&data), saved, "même hutte, même machine");

        // Un citoyen d'avant ce ticket : aucune des deux clés.
        let old = Compound::from([(KEY_STATE.into(), Tag::String("IDLE".into()))]);
        let back = from_compound(&old);
        assert_eq!(back.hut_pos, None, "pas de clé, pas de hutte");
        assert_eq!(back.hut_level, None);
        let back = from_compound(&Compound::default());
        assert_eq!((back.hut_pos, back.hut_level), (None, None));

        // Des valeurs illisibles rendent l'absence, pas une panique.
        let broken = Compound::from([
            (KEY_HUT.into(), Tag::compound([("x", Tag::Int(10))])),
            (KEY_HUT_LEVEL.into(), Tag::String("trois".into())),
        ]);
        let back = from_compound(&broken);
        assert_eq!((back.hut_pos, back.hut_level), (None, None));
    }

    /// **L'embauche retient sa hutte, et le tick la rend au métier.** Une vraie
    /// embauche (`Scenario::hire`, le chemin de `src/hire.rs`) sur une hutte à
    /// `[10, 64, -10]` de niveau 3 : le `Saved` écrit sur le citoyen porte la
    /// position et le niveau, et la scène que le tick passe à l'IA du métier
    /// (`hut_facts`, via `job_ai_reporting`) les porte — position dans
    /// `building.position`, niveau dans le plafond d'équipement qu'il dérive.
    #[test]
    fn un_citoyen_embauche_rend_sa_hutte_a_la_scene_du_metier() {
        use mod_api::Flow;
        use mod_api::prelude::ModStateHost;

        const HUT3: [i32; 3] = [10, 64, -10];
        let mut world = crate::harness::Scenario::place(HUT3, "north").with_player(7);
        assert!(
            world.host.level.merge_at(
                HUT3,
                Compound::from([(crate::hut::KEY_LEVEL.into(), Tag::Int(3))]),
            ),
            "le niveau 3 est écrit dans le compound de la hutte avant l'embauche"
        );
        assert_eq!(world.hire(), Flow::Cancel);
        let saved = CITIZEN
            .get_existing(world.host.attachments(), Holder::Entity(1))
            .expect("le store répond")
            .expect("le citoyen embauché porte sa machine");
        assert_eq!(saved.job, Some(Job::Builder));
        assert_eq!(
            saved.hut_pos,
            Some(HUT3),
            "la hutte qui l'a embauché, écrite par `hire`"
        );
        assert_eq!(saved.hut_level, Some(3), "son niveau, lu à l'embauche");

        let facts = saved.hut_facts(WorldFacts::default());
        assert_eq!(
            facts.building.position,
            crate::ai::Pos::new(10, 64, -10),
            "la scène du métier sait où est la hutte"
        );
        assert_eq!(
            facts.building.max_equipment_level, 3,
            "le niveau rendu : plafond d'équipement d'une hutte de niveau 3"
        );
    }

    /// **Sans hutte, le tick rend l'absence et ne panique pas.** Un citoyen
    /// embauché avant ce ticket (`with_job`, aucune hutte) : ni embauché ni
    /// hutte dans les faits (`hired` et `building.exists` faux, le reste de la
    /// hutte aux défauts), et un tick du hook le laisse sans hutte
    /// — l'état qu'il réécrit ne gagne pas une hutte devinée. Seuls les
    /// niveaux voyagent (`hut_facts` les pose sans condition) : la feuille
    /// neuve de `with_job` rend 1 partout, pas le zéro du défaut.
    #[test]
    fn un_citoyen_sans_hutte_rend_l_absence_sans_panique() {
        use mod_api::prelude::ModStateHost;

        let saved = Saved::with_job(Job::Builder);
        let facts = saved.hut_facts(WorldFacts::default());
        assert!(!facts.worker.hired, "sans hutte, pas embauché");
        let mut expected_building = WorldFacts::default().building;
        expected_building.exists = false;
        assert_eq!(
            facts.building, expected_building,
            "aucune hutte à rendre : seul `exists` quitte le défaut"
        );
        assert_eq!(
            facts.worker.skill_levels,
            [1; 11],
            "les niveaux de la feuille neuve voyagent même sans hutte"
        );

        let mut host = SanteHost::new(None);
        host.level.spawn(7, crate::citizen::KIND, Vec::new()).at = [12, 64, -3];
        assert!(enrol(&mut host, 7, crate::citizen::KIND));
        let mut saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("enrol a écrit l'état par défaut");
        saved.job = Some(Job::Builder);
        let _ = CITIZEN.set(host.attachments(), Holder::Entity(7), saved);
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        entity_tick(&mut host, &event);
        let saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("l'état reste sur l'entité après le tick");
        assert_eq!(
            (saved.hut_pos, saved.hut_level),
            (None, None),
            "le tick n'invente pas une hutte à un citoyen qui n'en a pas"
        );
    }

    /// **Le livreur est exempté du vidage, les autres métiers non.**
    /// `inventory_needs_dump` exige `!worker.deliveryman`
    /// (`AbstractEntityAIBasic.java:415`) : un `Saved` livreur rend le fait
    /// vrai, un autre métier le rend faux — avant, le défaut `false` rendait
    /// la garde morte pour tous.
    #[test]
    fn le_livreur_voyage_comme_exempte_du_vidage() {
        let livreur = Saved::with_hut(Job::Deliveryman, [0, 64, 0], 1);
        assert!(
            livreur.hut_facts(WorldFacts::default()).worker.deliveryman,
            "un livreur rend deliveryman == true"
        );
        let autre = Saved::with_hut(Job::Builder, [0, 64, 0], 1);
        assert!(
            !autre.hut_facts(WorldFacts::default()).worker.deliveryman,
            "un constructeur rend deliveryman == false"
        );
    }

    /// **Le composteur trouve son baril.** Un `Saved` composteur avec une
    /// hutte rend des faits de composteur : un seul baril, à la position de
    /// la hutte, ni mûr ni en fermentation (la limite de `hut_facts`), et
    /// `primary_skill` au niveau Stamina de sa feuille — posé à 20 pendant
    /// que l'Intelligence vaut 30, pour que ce soit bien Stamina qui parle.
    /// Avant, les faits restaient `Unported`, la liste de barils lue par
    /// `decide_action` était vide et le composteur refusait tous ses barils.
    #[test]
    fn le_composteur_avec_hutte_trouve_son_baril_dans_ses_faits() {
        let mut saved = Saved::with_hut(Job::Composter, [10, 64, -10], 1);
        saved
            .skills
            .set(Skill::Stamina, 20, 0.0)
            .expect("une expérience positive se pose sur la feuille");
        saved
            .skills
            .set(Skill::Intelligence, 30, 0.0)
            .expect("une expérience positive se pose sur la feuille");
        let facts = saved.hut_facts(WorldFacts::default());
        assert_eq!(
            facts.composter(),
            Some(&ComposterFacts {
                barrels: vec![Barrel {
                    at: crate::ai::Pos::new(10, 64, -10),
                    done: false,
                    working: false,
                }],
                compostable_list_empty: false,
                has_worker_open_requests: false,
                primary_skill: 20,
            }),
            "un baril à la hutte, et le niveau Stamina de la feuille"
        );
    }

    /// **Le composteur sans hutte ne trouve pas de baril inventé.** Sans
    /// position de hutte, `hut_facts` laisse les faits `Unported` : pas de
    /// baril deviné à l'origine.
    #[test]
    fn le_composteur_sans_hutte_laisse_les_faits_non_portes() {
        let saved = Saved::with_job(Job::Composter);
        assert_eq!(
            saved.hut_facts(WorldFacts::default()).job,
            JobFacts::Unported,
            "sans hutte, aucun baril n'est inventé"
        );
    }

    /// **Un autre métier laisse les faits non portés.** Un constructeur
    /// avec une hutte ne construit pas les faits du composteur : les
    /// variantes des autres métiers sont un autre ticket.
    #[test]
    fn un_constructeur_avec_hutte_laisse_les_faits_non_portes() {
        let saved = Saved::with_hut(Job::Builder, [10, 64, -10], 1);
        assert_eq!(
            saved.hut_facts(WorldFacts::default()).job,
            JobFacts::Unported,
            "un autre métier que le composteur laisse JobFacts::Unported"
        );
    }

    /// **Le compteur d'actions traverse le compound.** Écrit sous le nom du
    /// Java, `actionsDone` (`AbstractJob.java:198`), il se relit à l'identique ;
    /// absent (citoyen d'avant ce ticket) ou illisible, il repart à zéro.
    #[test]
    fn le_compteur_d_actions_survit_a_un_aller_retour_dans_le_compound() {
        assert_eq!(
            KEY_ACTIONS_DONE, crate::jobs::nbt::TAG_ACTIONS_DONE,
            "le nom du tag est celui du Java, pas un second"
        );
        let mut saved = Saved::with_job(Job::Builder);
        saved.actions_done = 7;
        let data = to_compound(&saved);
        assert_eq!(
            data.get(&KEY_ACTIONS_DONE.into()),
            Some(&Tag::Int(7)),
            "le compteur s'écrit sous actionsDone"
        );
        assert_eq!(
            from_compound(&data).actions_done, 7,
            "le compteur relu du compound vaut ce qui a été écrit"
        );

        let old = Compound::from([(KEY_STATE.into(), Tag::String("IDLE".into()))]);
        assert_eq!(
            from_compound(&old).actions_done, 0,
            "sans la clé, un citoyen d'avant ce ticket repart à zéro"
        );
        let broken = Compound::from([(KEY_ACTIONS_DONE.into(), Tag::String("oui".into()))]);
        assert_eq!(
            from_compound(&broken).actions_done, 0,
            "une valeur illisible repart à zéro, sans refus"
        );
    }

    /// **L'aller-retour du compteur, mesuré sur deux passages réels.** Un
    /// constructeur en `COMPLETE_BUILD` incrémente le compteur à chaque
    /// passage (`completeBuild`, `ai/builder.rs:610`) : le premier passage
    /// le passe de 0 à 1 et le relit dans `Saved` ; le second repart de ce
    /// 1 — il rend 2, pas 1. Sans la recopie dans les faits
    /// (`hut_facts`) ou sans la relecture après le tick
    /// (`job_ai_reporting`), le second passage repartirait à zéro et
    /// rendrait 1 : c'est l'aller-retour qui est prouvé, pas la valeur 1.
    #[test]
    fn le_compteur_d_actions_vit_d_un_passage_a_l_autre() {
        let situation = worker();
        let mut saved = Saved::with_hut(Job::Builder, [0, 64, 0], 1);
        saved.advance(&situation, saved.job).expect("Idle -> Work est légal");
        saved
            .advance(&situation, saved.job)
            .expect("Work -> Working est légal");
        assert_eq!(saved.state, CitizenState::Working);
        let job = saved.job;

        for expected in [1u32, 2] {
            // Un nouveau bâtiment à achever : même état de départ, compteur
            // porté par Saved entre les deux passages.
            saved.worker = WorkerState::CompleteBuild;
            let mut ticked = false;
            for _ in 0..JOB_TICKRATE {
                let (step, _ai) = saved
                    .advance_with_facts(&situation, job, WorldFacts::default())
                    .expect("légal");
                if step == Some(CitizenStep::JobAi) {
                    ticked = true;
                    break;
                }
            }
            assert!(ticked, "le passage de l'IA du métier a eu lieu");
            assert_eq!(
                saved.worker,
                WorkerState::Idle,
                "completeBuild rend l'IDLE : l'incrément a bien tiré"
            );
            assert_eq!(
                saved.actions_done, expected,
                "le compteur relu après le passage vaut {expected} — \
                 le second passage contient l'incrément du premier"
            );
        }
    }

    /// **Les onze niveaux du colon voyagent avec ses faits.** Un `Saved`
    /// dont l'Intelligence vaut 20 rend, après le passage unique du tick
    /// (`hut_facts`, `job_ai_reporting:785`), des faits dont le niveau
    /// d'Intelligence vaut 20 — les dix autres suivent la feuille ;
    /// et un `Saved::new()` rend 1, pas 0 : le niveau plancher de la
    /// feuille (`Skills::new`), pas le zéro « aucune feuille rapportée »
    /// du défaut de `WorkerFacts`. C'est le canal que les règles liront
    /// (`getCitizenSkillHandler().getLevel(skill)`,
    /// `AbstractEntityAICrafting.java:736`).
    #[test]
    fn les_niveaux_du_citoyen_voyagent_avec_ses_faits() {
        let mut saved = Saved::new();
        saved
            .skills
            .set(Skill::Intelligence, 20, 0.0)
            .expect("une expérience positive se pose sur la feuille");
        let facts = saved.hut_facts(WorldFacts::default());
        assert_eq!(
            facts.worker.skill_levels[Skills::index(Skill::Intelligence)],
            20,
            "l'Intelligence 20 de la feuille arrive dans les faits"
        );
        for skill in Skill::ALL {
            assert_eq!(
                facts.worker.skill_levels[Skills::index(skill)],
                saved.skills.level(skill),
                "les onze niveaux suivent la feuille, {skill:?} compris"
            );
        }
        let neuf = Saved::new().hut_facts(WorldFacts::default());
        assert_eq!(
            neuf.worker.skill_levels[Skills::index(Skill::Intelligence)],
            1,
            "un citoyen neuf rend le plancher de sa feuille, pas zéro"
        );
    }

    /// **Le niveau de la hutte voyage avec ses faits, sans toucher au plafond.**
    /// Une hutte de niveau 4 rend `building.level == 4` et garde le plafond
    /// d'équipement d'aujourd'hui — 4 pour un niveau 4 sous le plafond 5
    /// (`jobs::tool::max_equipment_level`). Au niveau maximal, le plafond
    /// sature à `u8::MAX` (« tout outil accepté ») pendant que le niveau
    /// reste 5 : la conversion n'est pas injective, le niveau ne se perd pas
    /// dans le plafond.
    #[test]
    fn le_niveau_de_la_hutte_voyage_avec_ses_faits() {
        let saved = Saved::with_hut(Job::Builder, [10, 64, -10], 4);
        let facts = saved.hut_facts(WorldFacts::default());
        assert_eq!(
            facts.building.level, 4,
            "le niveau 4 de la hutte arrive dans les faits"
        );
        assert_eq!(
            facts.building.max_equipment_level, 4,
            "le plafond d'équipement d'une hutte de niveau 4, inchangé"
        );

        let saved = Saved::with_hut(Job::Builder, [10, 64, -10], 5);
        let facts = saved.hut_facts(WorldFacts::default());
        assert_eq!(
            facts.building.level, 5,
            "au niveau maximal, le niveau reste 5, pas le plafond saturé"
        );
        assert_eq!(
            facts.building.max_equipment_level,
            u8::MAX,
            "le plafond saturé au niveau maximal, comme avant ce ticket"
        );
    }

    /// **Sans hutte rapportée, le niveau rendu est 0.** Un `Saved::new()`
    /// (aucune hutte, `hut_level == None`) ne devine pas une hutte de niveau
    /// 1 : `building.level` garde son défaut 0, et le plafond garde le sien.
    #[test]
    fn sans_hutte_le_niveau_rendu_est_zero() {
        let facts = Saved::new().hut_facts(WorldFacts::default());
        assert_eq!(
            facts.building.level, 0,
            "aucune hutte rapportée : pas un niveau deviné"
        );
        assert_eq!(
            facts.building.max_equipment_level, 1,
            "le plafond par défaut, inchangé sans hutte"
        );
    }

    /// **La pause et le redémarrage demandé survivent au compound.** Posés par
    /// les deux règles (`set_paused`, `schedule_restart` — les sites de
    /// `CitizenData.java:830` et `:1265`), ils s'écrivent sous [`KEY_PAUSED`] et
    /// [`KEY_SHOULD_RESTART`] en octets et se relisent à l'identique ; un
    /// compound d'avant ces clés rend `false`/`false`, jamais un refus.
    #[test]
    fn la_pause_et_le_redemarrage_survivent_a_une_relecture_du_compound() {
        let mut saved = Saved::new();
        assert!(!saved.paused && !saved.should_restart, "neuf : ni pause ni restart");
        saved.set_paused(true);
        saved.schedule_restart();
        assert!(saved.paused && saved.should_restart, "les règles posent les champs");

        let data = to_compound(&saved);
        assert_eq!(data.get(&KEY_PAUSED.into()), Some(&Tag::Byte(1)));
        assert_eq!(data.get(&KEY_SHOULD_RESTART.into()), Some(&Tag::Byte(1)));
        let back = from_compound(&data);
        assert_eq!(back, saved, "même pause, même redémarrage demandé");
        assert!(back.paused && back.should_restart);

        saved.set_paused(false);
        let data = to_compound(&saved);
        assert_eq!(data.get(&KEY_PAUSED.into()), Some(&Tag::Byte(0)));
        let back = from_compound(&data);
        assert!(!back.paused, "lever la pause s'écrit aussi");
        assert!(back.should_restart, "lever la pause ne désarme pas le restart posé");

        // Un citoyen d'avant ces clés, ou des valeurs illisibles : faux, sans refus.
        let old = Compound::from([(KEY_STATE.into(), Tag::String("IDLE".into()))]);
        let back = from_compound(&old);
        assert!(!back.paused && !back.should_restart, "pas de clé, pas de pause");
        let broken = Compound::from([
            (KEY_PAUSED.into(), Tag::String("oui".into())),
            (KEY_SHOULD_RESTART.into(), Tag::String("oui".into())),
        ]);
        let back = from_compound(&broken);
        assert!(!back.paused && !back.should_restart, "illisible, faux");
    }

    /// **Les faits du tick portent la pause et le redémarrage, hutte ou non.**
    /// `hut_facts` les recopie dans `facts.worker` sans condition — ce sont des
    /// faits du citoyen (`isPaused`, `AbstractEntityAIBasic.java:1833`) — et ils
    /// écrasent ce que la scène d'entrée portait : un `Saved` non en pause rend
    /// `false` même sur des faits qui disaient le contraire.
    #[test]
    fn les_faits_renvoient_la_pause_et_le_redemarrage_du_citoyen() {
        let mut saved = Saved::new();
        saved.set_paused(true);
        saved.schedule_restart();
        let mut entered = WorldFacts::default();
        entered.worker.paused = false;
        entered.worker.should_restart = false;
        let facts = saved.hut_facts(entered);
        assert!(facts.worker.paused, "la pause du Saved arrive dans les faits");
        assert!(facts.worker.should_restart, "le restart demandé aussi");

        let mut entered = WorldFacts::default();
        entered.worker.paused = true;
        entered.worker.should_restart = true;
        let facts = Saved::new().hut_facts(entered);
        assert!(!facts.worker.paused, "un Saved non en pause rend faux, hutte ou non");
        assert!(!facts.worker.should_restart);
    }

    /// **En jeu : en pause, la table de base rend `PAUSED` au lieu de travailler.**
    /// Le compound dit `paused = true` (relu par [`from_compound`], comme après
    /// un rechargement) : la scène du passage porte le fait, et les passages
    /// suivants rendent [`WorkerState::Paused`] — par `afterDump`
    /// (`ai/worker.rs:2743`, `PAUSED` avant `IDLE`). Le même citoyen compound
    /// `paused = false` ne la rend jamais sur les mêmes passages. Le métier est
    /// le composteur, dont le profil est celui de la base (`..BASE`,
    /// `after_dump: None`, `ai/worker.rs:445-448`) : celui du constructeur force
    /// `PICK_UP` après chaque vidage (`:455`) et masquerait la branche `2743`.
    #[test]
    fn un_citoyen_en_pause_rend_paused_au_lieu_de_travailler() {
        let mut paused = Saved::with_hut(Job::Composter, [0, 64, 0], 1);
        paused.set_paused(true);
        let mut paused = from_compound(&to_compound(&paused));
        assert!(paused.paused, "le compound relu dit la pause");
        paused.worker = WorkerState::Idle;
        let mut seen_paused = Vec::new();
        for _ in 0..4 {
            seen_paused.push(paused.job_ai(paused.job));
            if paused.worker == WorkerState::Paused {
                break;
            }
        }
        assert!(
            seen_paused.contains(&JobAiStep::Ticked(WorkerState::Paused)),
            "en pause, la table de base rend PAUSED : {seen_paused:?}"
        );

        let mut awake = Saved::with_hut(Job::Composter, [0, 64, 0], 1);
        awake.set_paused(false);
        let mut awake = from_compound(&to_compound(&awake));
        assert!(!awake.paused, "le compound relu dit l'absence de pause");
        awake.worker = WorkerState::Idle;
        for _ in 0..4 {
            assert_ne!(
                awake.job_ai(awake.job),
                JobAiStep::Ticked(WorkerState::Paused),
                "sans pause, la table ne rend pas PAUSED"
            );
        }
    }

    /// **Le tick du hook ne perd pas la hutte.** `entity_tick` lit le `Saved`,
    /// tique, le réécrit sur l'entité : la hutte y est toujours, position et
    /// niveau — c'est elle que le tick suivant rendra à la scène.
    #[test]
    fn le_tick_du_hook_conserve_la_hutte_du_citoyen() {
        use mod_api::prelude::ModStateHost;

        let mut host = SanteHost::new(None);
        host.level.spawn(7, crate::citizen::KIND, Vec::new()).at = [12, 64, -3];
        assert!(enrol(&mut host, 7, crate::citizen::KIND));
        let mut saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("enrol a écrit l'état par défaut");
        saved.job = Some(Job::Builder);
        saved.hut_pos = Some([10, 64, -10]);
        saved.hut_level = Some(3);
        let _ = CITIZEN.set(host.attachments(), Holder::Entity(7), saved);
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        entity_tick(&mut host, &event);
        let saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("l'état reste sur l'entité après le tick");
        assert_eq!(saved.hut_pos, Some([10, 64, -10]));
        assert_eq!(saved.hut_level, Some(3));
    }

    /// **L'état de l'IA du métier traverse un compound.** `to_compound` l'écrit
    /// sous [`KEY_WORKER`], `from_compound` le relit : sans cette clé, un
    /// rechargement de chunk rejouerait `INIT` et la reprise ne vaudrait que dans
    /// une session.
    #[test]
    fn l_etat_de_l_ia_du_metier_survit_a_une_relecture_du_compound() {
        let mut saved = Saved::with_job(Job::Builder);
        saved.worker = WorkerState::StartWorking;
        let data = to_compound(&saved);
        assert_eq!(
            data.get(&KEY_WORKER.into()),
            Some(&Tag::String("START_WORKING".into())),
            "le nom de Java, comme les deux états du citoyen"
        );
        assert_eq!(
            from_compound(&data).worker,
            WorkerState::StartWorking,
            "le rechargement reprend au lieu de rejouer INIT"
        );

        // Un citoyen d'avant la clé : la machine repart à son entrée.
        let old = Compound::from([(KEY_STATE.into(), Tag::String("IDLE".into()))]);
        assert_eq!(from_compound(&old).worker, WorkerState::Init);
    }

    /// **Le `delay` survit au passage.** Vingt ticks posés dans
    /// [`Saved::memory`] avant un passage du constructeur en `IDLE` sont
    /// décomptés par `waitingForSomething` (la cible 4 de `register_base`,
    /// `ai/worker.rs:2662`) : il reste `20 - ENTITY_AI_TICKRATE`, pas zéro —
    /// sans la recopie dans la scène, le compte repartait de zéro à chaque fois.
    #[test]
    fn le_delai_pose_avant_un_passage_est_decompte_au_passage_suivant() {
        let mut saved = Saved::with_hut(Job::Builder, [0, 64, 0], 1);
        saved.worker = WorkerState::Idle;
        saved.memory.delay = 20;

        assert_eq!(
            saved.job_ai(saved.job),
            JobAiStep::Ticked(WorkerState::Idle),
            "en attente, la table rend son état courant"
        );
        assert_eq!(
            saved.memory.delay,
            20 - ENTITY_AI_TICKRATE as i32,
            "`waitingForSomething` retire un tick d'IA (5) au délai recopié"
        );
        assert_ne!(saved.memory.delay, 0, "le délai survit, il n'est pas jeté");
    }

    /// **`walk_to` et `need` survivent à un passage qui ne conclut pas.** Posés
    /// avant le passage, ils se retrouvent identiques après : l'attente du
    /// `delay` arrête le tick avant toute règle qui les consommerait, et la
    /// mémoire est recopiée telle quelle de la scène vers [`Saved::memory`].
    #[test]
    fn walk_to_et_need_survivent_a_un_passage_qui_attend() {
        let mut saved = Saved::with_job(Job::Builder);
        saved.worker = WorkerState::Idle;
        saved.memory.delay = 20;
        saved.memory.walk_to = Some(crate::ai::Pos::new(3, 64, -7));
        saved.memory.need = Some(4);

        saved.job_ai(saved.job);

        assert_eq!(
            saved.memory.walk_to,
            Some(crate::ai::Pos::new(3, 64, -7)),
            "la destination posée avant le passage est celle d'après"
        );
        assert_eq!(
            saved.memory.need,
            Some(4),
            "le besoin en cours survit au passage"
        );
    }

    /// **La mémoire traverse un compound.** Tous les champs sauf `refusal`
    /// reviennent à l'identique : `refusal` posé avant l'écriture n'est jamais
    /// persisté et se relit à `None` ([`Saved::memory`]).
    #[test]
    fn la_memoire_survit_a_un_aller_retour_dans_le_compound() {
        let mut saved = Saved::with_job(Job::Builder);
        saved.memory = Memory {
            delay: 21,
            has_delayed: true,
            exception_timer: 2,
            slot_at: 3,
            dumped_items: 4,
            walk_to: Some(crate::ai::Pos::new(1, 2, 3)),
            need: Some(5),
            kept: 6,
            pickup_counter: 7,
            work_pos_index: 8,
            refusal: Some(crate::ai::worker::Refusal::Paused),
            picked: 9,
            limit_reached: true,
            work_from: Some(crate::ai::Pos::new(4, 5, 6)),
            ticks_to_complain: 10,
            target: Some(crate::ai::Pos::new(7, 8, 9)),
            block_to_mine: Some(crate::ai::Pos::new(10, 11, 12)),
        };
        let mut expected = saved.memory;
        expected.refusal = None;

        let data = to_compound(&saved);
        assert!(
            matches!(data.get(&KEY_MEMORY.into()), Some(Tag::Compound(_))),
            "la mémoire tient dans le sous-compound de {KEY_MEMORY}"
        );
        assert_eq!(
            from_compound(&data).memory,
            expected,
            "tout revient à l'identique, sauf le refus jamais persisté"
        );
    }

    /// **Un compound d'avant ce ticket.** Sans [`KEY_MEMORY`] — ou avec une
    /// valeur d'une autre forme — la mémoire repart à [`Memory::default()`],
    /// sans panique : c'est le citoyen d'avant le ticket.
    #[test]
    fn un_compound_sans_la_cle_memoire_rend_la_memoire_par_defaut() {
        let old = Compound::from([(KEY_STATE.into(), Tag::String("IDLE".into()))]);
        assert_eq!(from_compound(&old).memory, Memory::default());

        let broken = Compound::from([(KEY_MEMORY.into(), Tag::Int(3))]);
        assert_eq!(
            from_compound(&broken).memory,
            Memory::default(),
            "illisible, la mémoire repart au défaut, jamais un refus"
        );
    }

    /// **Le refus posé pendant un passage ne survit pas.** Un ouvrier non
    /// embauché est refusé par `initSafetyChecks` (`Refusal::NotHired`) :
    /// l'appelant le reçoit par [`Outcome::refusal`], mais [`Saved::memory`] ne
    /// le garde pas — le passage suivant ne doit pas faire remonter un refus
    /// qui n'existe plus.
    #[test]
    fn un_refus_pose_pendant_un_passage_ne_reste_pas_dans_la_memoire() {
        let mut saved = Saved::with_job(Job::Builder);
        saved.worker = WorkerState::Idle;
        let mut facts = WorldFacts::default();
        facts.worker.hired = false;

        let outcome = saved
            .job_ai_reporting(saved.job, facts, &Situation::default())
            .1
            .expect("le passage a tiqué");
        assert_eq!(
            outcome.refusal,
            Some(crate::ai::worker::Refusal::NotHired),
            "le refus est rendu à l'appelant de ce passage"
        );
        assert_eq!(
            saved.memory.refusal, None,
            "mais il n'est pas recopié dans la mémoire persistée"
        );
    }

    /// **Un métier sans table ne touche pas la mémoire.** `JobAi::at` rend
    /// `Err(Unported)` : le métier n'a pas tiqué, la mémoire n'est ni lue ni
    /// écrite.
    #[test]
    fn un_metier_sans_table_ne_touche_pas_la_memoire() {
        let mut saved = Saved::with_job(Job::Placeholder);
        saved.memory.delay = 20;
        saved.memory.walk_to = Some(crate::ai::Pos::new(1, 64, 1));
        saved.memory.need = Some(3);
        let before = saved.memory;

        assert_eq!(
            saved.job_ai(saved.job),
            JobAiStep::Unported(Job::Placeholder)
        );
        assert_eq!(saved.memory, before, "aucune recopie sans tick");
    }

    /// L'index, dans la table de `job`, de la cible cadencée de la table de
    /// base (`updateVisualState`, taux 20, `ai/worker.rs`) — celle dont ces
    /// tests suivent le compteur.
    fn index_update_visual_state(job: Job) -> usize {
        JobAi::for_job(job)
            .expect("le métier a une table")
            .machine()
            .transitions()
            .iter()
            .position(|transition| transition.rule == "updateVisualState")
            .expect("la table de base contient updateVisualState")
    }

    /// **Une cible cadencée ne se rejoue pas au passage suivant.** La table
    /// est reconstruite à chaque passage, mais son compteur
    /// (`ticksToUpdate`) est persisté ([`Saved::delays`]) : la cible de taux
    /// 20 tire au premier passage (`waitingForSomething` arrête chaque
    /// passage, `delay > 0`), descend ensuite de 5 (le `ENTITY_AI_TICKRATE`
    /// de la machine) par passage, et ne tire à nouveau qu'à échéance —
    /// 20, 15, 10, 5, 20 — au lieu de repartir de son compte plein à chaque
    /// reconstruction.
    #[test]
    fn une_cible_cadencee_ne_se_rejoue_pas_au_passage_suivant() {
        let index = index_update_visual_state(Job::Builder);
        let table = JobAi::for_job(Job::Builder).expect("le constructeur a une table");
        assert_eq!(
            table.machine().transitions()[index].tick_rate, 20,
            "la cible suivie est bien celle de AbstractEntityAIBasic.java:211"
        );
        let mut saved = Saved::with_hut(Job::Builder, [0, 64, 0], 1);
        saved.worker = WorkerState::Idle;
        saved.memory.delay = 100;

        let mut seen = Vec::new();
        for _ in 0..5 {
            assert_eq!(
                saved.job_ai(saved.job),
                JobAiStep::Ticked(WorkerState::Idle),
                "waitingForSomething arrête chaque passage"
            );
            seen.push(saved.delays.as_slice()[index]);
        }
        assert_eq!(
            seen,
            vec![20, 15, 10, 5, 20],
            "tir au 1er passage, descente sans rejouer, nouveau tir à échéance"
        );
    }

    /// **Les compteurs de transition survivent à un aller-retour dans le
    /// compound.** `to_compound` les écrit sous [`KEY_TRANSITION_DELAYS`]
    /// (un `IntArray` par transition), `from_compound` les relit à
    /// l'identique.
    #[test]
    fn les_compteurs_de_transition_survivent_a_un_aller_retour_dans_le_compound() {
        let mut saved = Saved::with_job(Job::Builder);
        let values: Vec<i32> = (0..23).map(|i| i * 3 - 5).collect();
        saved.delays =
            TransitionDelays::from_slice(&values).expect("23 compteurs tiennent dans la borne");
        assert_eq!(saved.delays.as_slice(), values.as_slice());

        let data = to_compound(&saved);
        assert_eq!(
            data.get(&KEY_TRANSITION_DELAYS.into()),
            Some(&Tag::IntArray(values.clone())),
            "un IntArray, comme les positions"
        );
        let back = from_compound(&data);
        assert_eq!(back.delays, saved.delays, "les compteurs reviennent à l'identique");
        assert_eq!(back.delays.as_slice(), values.as_slice());
    }

    /// **Un compound d'avant ce ticket.** Sans [`KEY_TRANSITION_DELAYS`] — ou
    /// avec une valeur d'une autre forme — les compteurs repartent vides
    /// (donc à zéro une fois la table reconstruite), sans panique, et le
    /// passage suivant tique normalement : la cible cadencée tire depuis
    /// zéro, comme avant ce ticket.
    #[test]
    fn un_compound_sans_les_compteurs_rend_des_compteurs_vides_et_tique() {
        let old = Compound::from([(KEY_STATE.into(), Tag::String("IDLE".into()))]);
        let mut saved = from_compound(&old);
        assert_eq!(saved.delays, TransitionDelays::default());
        assert!(saved.delays.is_empty(), "aucun compteur porté : repartir de zéro");

        let broken = Compound::from([(KEY_TRANSITION_DELAYS.into(), Tag::Int(3))]);
        assert_eq!(
            from_compound(&broken).delays,
            TransitionDelays::default(),
            "illisible, les compteurs repartent vides, jamais un refus"
        );

        let index = index_update_visual_state(Job::Builder);
        saved.job = Some(Job::Builder);
        saved.hut_pos = Some([0, 64, 0]);
        saved.hut_level = Some(1);
        saved.worker = WorkerState::Idle;
        saved.memory.delay = 100;
        assert_eq!(
            saved.job_ai(saved.job),
            JobAiStep::Ticked(WorkerState::Idle),
            "le passage tique malgré l'absence de la clé"
        );
        assert_eq!(
            saved.delays.as_slice()[index], 20,
            "depuis zéro, la cible à 20 tire au premier passage"
        );
    }

    /// **Un changement de métier ignore les compteurs d'une autre table.**
    /// Les compteurs sont indexés par transition : ceux du constructeur
    /// (23) ont une autre longueur que la table du composteur (20) — ils
    /// sont ignorés entiers, jamais appliqués en préfixe, sans panique. La
    /// cible cadencée du composteur repart donc de zéro (20 après le
    /// passage), pas de 15 décompté à 10.
    #[test]
    fn un_changement_de_metier_ignore_les_compteurs_d_une_autre_table() {
        let index_builder = index_update_visual_state(Job::Builder);
        let index_composter = index_update_visual_state(Job::Composter);
        let mut saved = Saved::with_hut(Job::Builder, [0, 64, 0], 1);
        saved.worker = WorkerState::Idle;
        saved.memory.delay = 100;
        saved.job_ai(saved.job);
        saved.job_ai(saved.job);
        assert_eq!(saved.delays.len(), 23, "la table du constructeur : 14 + 9");
        assert_eq!(
            saved.delays.as_slice()[index_builder], 15,
            "le compteur descendu par deux passages"
        );

        assert_eq!(
            saved.job_ai(Some(Job::Composter)),
            JobAiStep::Ticked(WorkerState::Idle),
            "le nouveau métier tique, sans panique sur la longueur"
        );
        assert_eq!(saved.delays.len(), 20, "la table du composteur : 14 + 6");
        assert_eq!(
            saved.delays.as_slice()[index_composter], 20,
            "ignorés entiers : la cible repart de zéro, pas du préfixe 15"
        );
    }

    /// **Le chemin branché jusqu'à l'IA du métier.** Un citoyen `WORKING` et
    /// `Builder` : aux passages de [`JOB_TICKRATE`], `JobAi::tick` fait sortir
    /// `Saved::worker` de son état d'entrée — et pas avant le premier passage.
    #[test]
    fn un_citoyen_en_working_fait_avancer_l_ia_de_son_metier() {
        let situation = worker();
        let mut saved = Saved::with_hut(Job::Builder, [0, 64, 0], 1);
        let job = saved.job;

        // `:65` puis `:81-90` : la décision, puis `WORK -> WORKING`.
        saved.advance(&situation, job).expect("Idle -> Work est légal");
        saved.advance(&situation, job).expect("Work -> Working est légal");
        assert_eq!(saved.state, CitizenState::Working);
        assert_eq!(
            saved.worker,
            WorkerState::Init,
            "le premier tick d'un citoyen ne tique pas l'IA du métier"
        );

        // Cinq visites de `WORKING` (`:92-104`), soit une passe d'IA.
        let mut job_steps = 0;
        for _ in 0..JOB_TICKRATE {
            if let Some(CitizenStep::JobAi) = saved.advance(&situation, job).expect("légal") {
                job_steps += 1;
            }
        }
        assert_eq!(job_steps, 1, "une passe d'IA par JOB_TICKRATE visites");
        assert_ne!(
            saved.worker,
            WorkerState::Init,
            "la table du métier a tiqué et son état est remis dans Saved"
        );
        assert_eq!(
            saved.worker,
            WorkerState::Idle,
            "`initSafetyChecks` sort de INIT quand l'ouvrier est embauché (ai/worker.rs:1012-1024)"
        );
    }

    /// **La reprise, mesurée sur deux passages réels.** Le premier passage de l'IA
    /// du constructeur part d'`INIT` et s'arrête en `IDLE` ; le second reprend à cet
    /// `IDLE` sauvegardé et va jusqu'à `START_WORKING`. Sans [`JobAi::at`], il
    /// rejouerait `initSafetyChecks` et resterait en `IDLE`.
    #[test]
    fn le_second_passage_de_l_ia_reprend_a_l_etat_sauve() {
        let situation = worker();
        let mut saved = Saved::with_hut(Job::Builder, [0, 64, 0], 1);
        let job = saved.job;

        saved.advance(&situation, job).expect("Idle -> Work est légal");
        saved.advance(&situation, job).expect("Work -> Working est légal");
        assert_eq!(saved.state, CitizenState::Working);

        let first = next_ai_pass(&mut saved, &situation).expect("premier passage");
        assert_eq!(
            first.fired.map(|fired| (fired.from, fired.to)),
            Some((WorkerState::Init, WorkerState::Idle)),
            "le premier passage part bien d'INIT"
        );
        assert_eq!(first.state, WorkerState::Idle);
        assert_eq!(saved.worker, WorkerState::Idle, "l'état est sauvegardé");

        let second = next_ai_pass(&mut saved, &situation).expect("second passage");
        let fired = second.fired.expect("le second passage tique une transition");
        assert_ne!(
            (fired.from, fired.to),
            (WorkerState::Init, WorkerState::StartWorking),
            "la table n'est pas repartie d'INIT"
        );
        assert_eq!(
            (fired.from, fired.to),
            (WorkerState::Idle, WorkerState::StartWorking),
            "elle reprend à l'IDLE sauvegardé (ai/builder.rs:381-387)"
        );
        assert_ne!(second.state, first.state, "le second passage avance d'un état");
        assert_eq!(second.state, WorkerState::StartWorking);
        assert_eq!(saved.worker, WorkerState::StartWorking);
    }

    /// Fait avancer `saved` jusqu'au prochain passage réel de l'IA du métier et rend
    /// son [`Outcome`] — la cadence visitée est celle de [`Saved::advance`].
    fn next_ai_pass(saved: &mut Saved, situation: &Situation) -> Option<Outcome> {
        let job = saved.job;
        for _ in 0..JOB_TICKRATE {
            let (step, ai) = saved.advance_reporting(situation, job).expect("légal");
            if step == Some(CitizenStep::JobAi) {
                return Some(ai.expect("un passage de l'IA du métier tique"));
            }
        }
        None
    }

    /// **Un métier sans table.** `Job::Placeholder` n'a pas d'IA dans ce port
    /// (le seul métier sans table depuis que Druid et Cavalry sont câblés) :
    /// `JobAi::for_job` tombe sur `other => Err(Unported)`
    /// (`src/ai/worker.rs:891`). Le refus est marqué au premier passage, et le
    /// suivant ne reconstruit plus rien.
    #[test]
    fn un_metier_sans_table_est_marque_une_fois_et_plus_reconstruit() {
        assert_eq!(
            JobAi::for_job(Job::Placeholder).err(),
            Some(Unported { job: Job::Placeholder }),
            "précondition : Placeholder n'a toujours pas de table en propre \
             (`ai/worker.rs:891`) ; s'il en gagne une, choisir un métier \
             réellement sans table au lieu de réécrire cette attente"
        );
        let mut saved = Saved::with_job(Job::Placeholder);
        let job = saved.job;

        assert_eq!(saved.job_ai(job), JobAiStep::Unported(Job::Placeholder));
        assert_eq!(saved.unported, Some(Job::Placeholder));
        assert_eq!(
            saved.worker,
            WorkerState::Init,
            "un marquage n'est pas un tick : aucun état n'a été atteint"
        );

        assert_eq!(
            saved.job_ai(job),
            JobAiStep::AlreadyUnported(Job::Placeholder),
            "le second passage ne reconstruit rien"
        );
        assert_eq!(saved.worker, WorkerState::Init);
    }

    /// **Les trois métiers agricoles tiquent au lieu d'être marqués.** Même point
    /// d'appel que Java (`CitizenAI.java:92-104`) : `Saved::job_ai` construit
    /// `JobAi::for_job`, qui rend maintenant `Ok` (`crate::ai_work_08`), tique une
    /// passe sur la scène des défauts et écrit [`Saved::worker`].
    fn un_metier_agricole_tique(job: Job) {
        let mut saved = Saved::with_job(job);
        let step = saved.job_ai(saved.job);
        assert!(
            matches!(step, JobAiStep::Ticked(_)),
            "{job:?} doit tiquer, pas être marqué : {step:?}"
        );
        assert_eq!(saved.unported, None, "{job:?} a une table");
        assert_ne!(
            saved.worker,
            WorkerState::Init,
            "la table du métier a tiqué et son état est remis dans Saved"
        );
    }

    #[test]
    fn un_fermier_tique_son_ia() {
        un_metier_agricole_tique(Job::Farmer);
    }

    #[test]
    fn un_pecheur_tique_son_ia() {
        un_metier_agricole_tique(Job::Fisherman);
    }

    #[test]
    fn un_fleuriste_tique_son_ia() {
        un_metier_agricole_tique(Job::Florist);
    }

    /// **Les trois métiers de `ai_work_11` tiquent au lieu d'être marqués.** Même
    /// point d'appel que Java (`CitizenAI.java:92-104`) : `Saved::job_ai` construit
    /// `JobAi::for_job`, qui rend maintenant `Ok` (`crate::ai_work_11`), tique une
    /// passe sur la scène des défauts et écrit [`Saved::worker`].
    fn un_metier_de_trade_tique(job: Job) {
        let mut saved = Saved::with_job(job);
        let step = saved.job_ai(saved.job);
        assert!(
            matches!(step, JobAiStep::Ticked(_)),
            "{job:?} doit tiquer, pas être marqué : {step:?}"
        );
        assert_eq!(saved.unported, None, "{job:?} a une table");
        assert_ne!(
            saved.worker,
            WorkerState::Init,
            "la table du métier a tiqué et son état est remis dans Saved"
        );
        assert_eq!(
            saved.worker,
            WorkerState::StartWorking,
            "{job:?} sort de IDLE pour START_WORKING au premier tick"
        );
    }

    #[test]
    fn un_eleveur_de_porcs_tique_son_ia() {
        un_metier_de_trade_tique(Job::SwineHerder);
    }

    #[test]
    fn un_cuisinier_tique_son_ia() {
        un_metier_de_trade_tique(Job::Cook);
    }

    #[test]
    fn un_livreur_tique_son_ia() {
        un_metier_de_trade_tique(Job::Deliveryman);
    }

    /// **Les trois métiers de `ai_work_01` tiquent au lieu d'être marqués.** Même
    /// point d'appel que Java (`CitizenAI.java:92-104`) : `Saved::job_ai` construit
    /// `JobAi::for_job`, qui rend maintenant `Ok` (`crate::ai_work_01`), tique une
    /// passe sur la scène des défauts et écrit [`Saved::worker`].
    fn un_metier_d_atelier_tique(job: Job) {
        let mut saved = Saved::with_job(job);
        let step = saved.job_ai(saved.job);
        assert!(
            matches!(step, JobAiStep::Ticked(_)),
            "{job:?} doit tiquer, pas être marqué : {step:?}"
        );
        assert_eq!(saved.unported, None, "{job:?} a une table");
        assert_ne!(
            saved.worker,
            WorkerState::Init,
            "la table du métier a tiqué et son état est remis dans Saved"
        );
    }

    #[test]
    fn un_alchimiste_tique_son_ia() {
        un_metier_d_atelier_tique(Job::Alchemist);
    }

    #[test]
    fn un_boulanger_tique_son_ia() {
        un_metier_d_atelier_tique(Job::Baker);
    }

    #[test]
    fn un_forgeron_tique_son_ia() {
        un_metier_d_atelier_tique(Job::Blacksmith);
    }

    /// **Les trois métiers de `ai_work_02` tiquent au lieu d'être marqués.** Même
    /// point d'appel que Java (`CitizenAI.java:92-104`) : `Saved::job_ai` construit
    /// `JobAi::for_job`, qui rend maintenant `Ok` (`crate::ai_work_02`), tique une
    /// passe sur la scène du module et écrit [`Saved::worker`].
    fn un_metier_de_smelter_tique(job: Job) {
        let mut saved = Saved::with_job(job);
        let step = saved.job_ai(saved.job);
        assert!(
            matches!(step, JobAiStep::Ticked(_)),
            "{job:?} doit tiquer, pas être marqué : {step:?}"
        );
        assert_eq!(saved.unported, None, "{job:?} a une table");
        assert_ne!(
            saved.worker,
            WorkerState::Init,
            "la table du métier a tiqué et son état est remis dans Saved"
        );
    }

    #[test]
    fn un_chef_tique_son_ia() {
        un_metier_de_smelter_tique(Job::Chef);
    }

    #[test]
    fn un_teinturier_tique_son_ia() {
        un_metier_de_smelter_tique(Job::Dyer);
    }

    #[test]
    fn un_concasseur_tique_son_ia() {
        un_metier_de_smelter_tique(Job::Crusher);
    }

    /// **Une scène à 5.0 crédite la primaire, et le compound la relit.** Le test
    /// pilote la valeur de la scène directement (`JobAi::tick` ne la remplit pas
    /// encore) : `credit_scene_experience` est le point où le tick la rend à la
    /// feuille. Le brut est `5.0` ; ce qui s'écrit sur la primaire est le
    /// `localXp` de `xp_grant` — sans hutte le terme de bâtiment vaut 1, et
    /// l'Intelligence au plancher de [`Skills::new()`] (niveau 1) ajoute son
    /// pourcent : `5.0 × 1.01 = 5.05`. C'est le montant que Java écrirait avec
    /// ces mêmes faits, pas un arrondi du test.
    #[test]
    fn une_scene_a_cinq_credite_la_primaire_et_survit_au_compound() {
        let primary = crate::jobs::kinds::skills_of(Job::Builder)
            .expect("un métier embauché")
            .0;
        let mut saved = Saved::with_job(Job::Builder);
        saved.credit_scene_experience(Some(Job::Builder), 5.0, &worker());
        let gained = saved.skills.experience(primary);
        assert!(
            (gained - 5.05).abs() < 1e-9,
            "la primaire reçoit le localXp du brut 5.0 (intelligence 1) : {gained}"
        );

        let back = from_compound(&to_compound(&saved));
        assert_eq!(back.skills, saved.skills, "les compétences survivent");
        assert!(
            (back.skills.experience(primary) - 5.05).abs() < 1e-9,
            "l'expérience relue est celle créditée"
        );
    }

    /// **Une scène à 0.0 n'écrit rien.** Les onze expériences restent à zéro —
    /// et les niveaux au plancher de [`Skills::new()`].
    #[test]
    fn une_scene_a_zero_ne_credite_rien() {
        let mut saved = Saved::with_job(Job::Builder);
        saved.credit_scene_experience(Some(Job::Builder), 0.0, &worker());
        assert_eq!(saved.skills, Skills::new());
        assert!(
            Skill::ALL.iter().all(|skill| saved.skills.experience(*skill) == 0.0),
            "aucune expérience portée"
        );
    }

    /// **Une saturation nulle ferme la porte de `xp_grant`.** Le refus est avalé
    /// par le tick (`credit_scene_experience` ne rend rien) : aucun niveau, aucune
    /// expérience, aucune erreur remontée.
    #[test]
    fn une_saturation_nulle_ne_credite_rien() {
        let mut situation = worker();
        situation.needs.saturation = 0.0;
        let mut saved = Saved::with_job(Job::Builder);
        saved.credit_scene_experience(Some(Job::Builder), 5.0, &situation);
        assert_eq!(saved.skills, Skills::new(), "la porte de saturation a tenu");
    }

    /// **Un citoyen sans métier ne crédite rien** — ni panique, ni écriture.
    #[test]
    fn un_citoyen_sans_metier_ne_credite_rien() {
        let mut saved = Saved::new();
        saved.credit_scene_experience(None, 5.0, &worker());
        assert_eq!(saved.skills, Skills::new());
    }

    /// **Compétences absentes ou illisibles : le plancher, jamais un refus.** La
    /// clé absente est le compound d'avant ce ticket ; une valeur qui n'est pas
    /// un sous-compound est une sauvegarde abîmée — même relecture.
    #[test]
    fn les_competences_absentes_ou_illisibles_repartent_a_neuf() {
        assert_eq!(
            from_compound(&Compound::default()).skills,
            Skills::new(),
            "pas de clé, feuille neuve"
        );
        let broken = Compound::from([(KEY_SKILLS.into(), Tag::Int(3))]);
        assert_eq!(
            from_compound(&broken).skills,
            Skills::new(),
            "une étiquette illisible ne refuse pas le citoyen"
        );
    }
}
