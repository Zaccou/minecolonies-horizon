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
    AttachmentCodec, AttachmentError, AttachmentType, Compound, EntityRef, EntityTickPreEvent,
    Hand, Holder, RandomSource, ServerHost, Tag,
};

use crate::ai::state::ENTITY_AI_TICKRATE;
use crate::ai::{
    Barrel, ComposterFacts, JobAi, JobFacts, Memory, Outcome, Unported, WorkerState, WorldFacts,
};
use crate::ai_study::StudyMemory;
use crate::ai_work_05::PupilMemory;
use crate::ai_work_12::ServiceMemory;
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
/// La mémoire des métiers de service ([`Saved::service_memory`]) : le
/// sous-compound de [`ServiceMemory::to_compound`] (enchanteur, guérisseur,
/// croque-mort — `currentPatient`, `posToDrainFrom`, `burialPos`, …) sous une
/// clé propre à ce compound, comme [`KEY_MEMORY`]. Java la garde sur l'instance
/// d'IA (`EntityAIWorkHealer.java:53-73`, `EntityAIWorkEnchanter.java:93-98`,
/// `EntityAIWorkUndertaker.java:64-79`) et ne la sauvegarde pas ; le port la doit
/// au compound parce que la table du métier est reconstruite à chaque passage
/// ([`Saved::job_ai_reporting`]) et repartirait sinon d'une mémoire de service
/// vide — un patient neuf à chaque tick. `base` n'y est jamais écrite : c'est
/// [`Saved::memory`], déjà persistée sous [`KEY_MEMORY`], qui la rend à la
/// relecture. Absente sur un compound d'avant ce ticket (ou rangée pour un
/// métier qui n'est pas de service, voir [`to_compound`]) :
/// [`ServiceMemory::default()`] se relit, jamais un refus.
pub const KEY_SERVICE_MEMORY: &str = "serviceMemory";
/// La mémoire de l'étudiant ([`Saved::study_memory`]) : le sous-compound du
/// codec de [`StudyMemory`] (`studyPos`, `walkDelay` —
/// `EntityAIStudy.java:59`, `:64`) sous une clé propre à ce compound, comme
/// [`KEY_SERVICE_MEMORY`]. Java la garde sur l'instance d'IA et ne la
/// sauvegarde pas ; le port la doit au compound parce que la table du métier
/// est reconstruite à chaque passage ([`Saved::job_ai_reporting`]) et
/// repartirait sinon du budget de marche au défaut — `walkDelay` ne monte
/// jamais jusqu'à son budget, donc l'étudiant ne finit jamais sa marche vers
/// l'étagère. `base` n'y est jamais écrite : c'est [`Saved::memory`], déjà
/// persistée sous [`KEY_MEMORY`], qui la rend à la relecture. Absente sur un
/// compound d'avant ce ticket (ou rangée pour un métier qui n'est pas
/// l'étudiant, voir [`to_compound`]) : [`StudyMemory::default()`] se relit,
/// jamais un refus.
pub const KEY_STUDY_MEMORY: &str = "studyMemory";
/// La mémoire de l'écolier ([`Saved::pupil_memory`]) : le sous-compound du
/// codec de [`PupilMemory`] (`studyPos`, `sittingTicks`, `maxSittingTicks`,
/// `riding` — `EntityAIWorkPupil.java:52`, `:57`, `:62`) sous une clé propre
/// à ce compound, comme [`KEY_SERVICE_MEMORY`]. Java la garde sur l'instance
/// d'IA et ne la sauvegarde pas ; le port la doit au compound parce que la
/// table du métier est reconstruite à chaque passage
/// ([`Saved::job_ai_reporting`]) et repartirait sinon du siège et des secondes
/// assis au défaut — `sittingTicks` à zéro renvoie `study` à demander un
/// siège (`NeedsSeat`) à chaque tick, et aucune leçon ne se termine jamais.
/// Absente sur un compound d'avant ce ticket (ou rangée pour un métier qui
/// n'est pas l'écolier, voir [`to_compound`]) :
/// [`PupilMemory::default()`] se relit, jamais un refus.
pub const KEY_PUPIL_MEMORY: &str = "pupilMemory";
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
    /// La mémoire des métiers de service (`ai_work_12` : enchanteur, guérisseur,
    /// croque-mort), persistée sous [`KEY_SERVICE_MEMORY`] par le codec de
    /// [`ServiceMemory`] : recopiée dans la table avant le tick
    /// ([`Saved::job_ai_reporting`] → [`JobAi::set_service_memory`]) et relue
    /// après ([`JobAi::service_memory`]), pour que le patient du guérisseur, la
    /// cible de drain de l'enchanteur et la tombe du croque-mort survivent à la
    /// reconstruction de la table à chaque passage au lieu de repartir à
    /// [`ServiceMemory::default()`]. `base` y est toujours la recopie de
    /// [`Saved::memory`] — jamais celle du compound de service, qui ne la porte
    /// pas ([`ServiceMemory::to_compound`]) : à la relecture comme au tick, elle
    /// se rend depuis la mémoire déjà persistée sous [`KEY_MEMORY`]. Un métier
    /// qui n'est pas de service ne la fait jamais bouger (ses trois mémoires de
    /// métier restent au défaut) et n'écrit rien d'utile sous
    /// [`KEY_SERVICE_MEMORY`] ([`to_compound`]).
    pub service_memory: ServiceMemory,
    /// La mémoire de l'étudiant (`ai_study`), persistée sous
    /// [`KEY_STUDY_MEMORY`] par le codec de [`StudyMemory`] : recopiée dans la
    /// table avant le tick ([`Saved::job_ai_reporting`] →
    /// [`JobAi::set_study_memory`]) et relue après ([`JobAi::study_memory`]),
    /// pour que le budget de marche vers l'étagère (`walkDelay`) et l'étagère
    /// choisie survivent à la reconstruction de la table à chaque passage au
    /// lieu de repartir à [`StudyMemory::default()`]. `base` y est toujours la
    /// recopie de [`Saved::memory`] — jamais celle du compound d'étude, qui ne
    /// la porte pas ([`StudyMemory::to_compound`]) : à la relecture comme au
    /// tick, elle se rend depuis la mémoire déjà persistée sous
    /// [`KEY_MEMORY`]. Un métier qui n'est pas l'étudiant ne la fait jamais
    /// bouger (elle reste au défaut) et n'écrit rien d'utile sous
    /// [`KEY_STUDY_MEMORY`] ([`to_compound`]).
    pub study_memory: StudyMemory,
    /// La mémoire de l'écolier (`ai_work_05`), persistée sous
    /// [`KEY_PUPIL_MEMORY`] par le codec de [`PupilMemory`] : recopiée dans la
    /// table avant le tick ([`Saved::job_ai_reporting`] →
    /// [`JobAi::set_pupil_memory`]) et relue après ([`JobAi::pupil_memory`]),
    /// pour que le siège choisi (`studyPos`) et les secondes déjà assis
    /// (`sittingTicks`) survivent à la reconstruction de la table à chaque
    /// passage au lieu de repartir à [`PupilMemory::default()`] — sans quoi
    /// `sittingTicks` repart de zéro à chaque tick, `study` redemande un siège
    /// et aucune leçon ne se termine. Un métier qui n'est pas l'écolier ne la
    /// fait jamais bouger (elle reste au défaut) et n'écrit rien d'utile sous
    /// [`KEY_PUPIL_MEMORY`] ([`to_compound`]).
    pub pupil_memory: PupilMemory,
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
            service_memory: ServiceMemory::default(),
            study_memory: StudyMemory::default(),
            pupil_memory: PupilMemory::default(),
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
        // Hors hook, pas d'hôte : le baril du composteur garde `done`/`working`
        // à faux (voir [`Saved::hut_facts`]).
        self.advance_with_facts(situation, job, facts_of(situation), None, "")
    }

    /// [`Saved::advance_with_facts_with_entity`] sans entité : signature
    /// historique (les tests de `citizen_tests.rs` l'appellent ainsi).
    /// Hors hook, aucun geste sur l'entité n'est joué.
    fn advance_with_facts(
        &mut self,
        situation: &Situation,
        job: Option<Job>,
        facts: WorldFacts,
        host: Option<&mut dyn ServerHost>,
        dimension: &str,
    ) -> Result<(Option<CitizenStep>, Option<Outcome>), IllegalTransition> {
        self.advance_with_facts_with_entity(situation, job, facts, host, dimension, None)
    }

    /// [`Saved::advance_reporting`] on an explicit scene: the hook's path, where
    /// the facts came from the host (`host_facts`) and a position it could not
    /// read keeps the scene's own defaults instead of the situation's origin.
    /// `host` et `dimension` voyagent jusqu'à [`Saved::hut_facts`] pour le
    /// baril du composteur : `None` hors hook (voir [`Saved::advance_reporting`]).
    /// `entity` ne voyage que par le hook ([`entity_tick`]) jusqu'aux gestes
    /// sur le travailleur ([`execute_worker_effects`]).
    fn advance_with_facts_with_entity(
        &mut self,
        situation: &Situation,
        job: Option<Job>,
        facts: WorldFacts,
        host: Option<&mut dyn ServerHost>,
        dimension: &str,
        entity: Option<u32>,
    ) -> Result<(Option<CitizenStep>, Option<Outcome>), IllegalTransition> {
        let mut citizen = Citizen {
            state: self.state,
            last: self.last,
        };
        let step = tick(&mut self.cadence, &mut citizen, situation, job)?;
        self.state = citizen.state;
        self.last = citizen.last;
        let ai = if step == Some(CitizenStep::JobAi) {
            self.job_ai_reporting_with_entity(job, facts, situation, host, dimension, entity).1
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
        self.job_ai_reporting(job, WorldFacts::default(), &Situation::default(), None, "")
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
    /// `job_matches_building` se calcule quand la hutte se lit (paragraphe
    /// plus bas).
    ///
    /// Le composteur trouve son baril : quand le métier est
    /// `Job::Composter` et que la hutte est posée, ses faits portent
    /// `JobFacts::Composter` avec un seul baril, à la position de la hutte —
    /// le baril du composteur est le bloc de sa hutte
    /// (`jobs/kinds/ferme.rs:196` : `place(Spot::Hut, None,
    /// "BuildingComposter.java:120")`, « one per barrel of its own
    /// schematic »). Sans hutte, aucun baril n'est inventé et les faits
    /// restent `Unported`.
    /// `primary_skill` est le niveau Stamina des onze niveaux déjà posés
    /// ci-dessus (`employment.rs:351` : la compétence primaire du
    /// composteur), saturé en `u8` comme le plafond de la hutte.
    ///
    /// Le scieur, le crible et le fondeur trouvent aussi leurs faits quand
    /// la hutte est posée : `JobFacts::Sawmill`, `JobFacts::Sifter` ou
    /// `JobFacts::Smelter`. Pour le scieur et le crible, le calcul est
    /// celui de référence de `Trade::job_facts_with_levels`
    /// (`ai_work_04/mod.rs:226`, lu sur les onze niveaux ci-dessus : la
    /// secondaire du crible, `EntityAIWorkSifter.java:188`) ; pour le
    /// fondeur, les faits partent de `SmelterFacts::default()` (aucun four
    /// inventé, jamais `new()`) et seul `primary_skill_level` est posé,
    /// par le même chemin (`skills_of`, la primaire,
    /// `AbstractEntityAIRequestSmelter.java:122`). Tout autre métier
    /// hors les trois éleveurs (paragraphe suivant) laisse `Unported`.
    /// L'arrivée à la hutte est mesurée, pas supposée :
    /// `at_building` vaut `worker.at` à `BUILDING_REACH_DIST` (4) de
    /// `building.position` ou moins, arrivée inclusive — la règle des
    /// modules frères (`ai_work_12/mod.rs:769`). Hors de portée, le tick
    /// pose la marche vers la hutte après la recopie de la mémoire
    /// (`job_ai_reporting`, plus bas) ; la seule position utilisée est
    /// celle de la hutte.
    ///
    /// **Les trois éleveurs trouvent leur enclos.** Quand le métier est
    /// `Job::Shepherd`, `Job::RabbitHerder` ou `Job::Stablemaster` et que
    /// la hutte est posée, leurs faits portent `JobFacts::Pen` : les
    /// animaux de la boîte centrée sur la position de la hutte, lue dans
    /// le monde par [`pen_facts`] quand `host` est là — le chemin du hook
    /// (`AbstractEntityAIHerder.searchForAnimals`, `WorldUtil.java:321-337`).
    /// Sans hôte, sans niveau ou sans liste d'entités lisible, l'enclos
    /// reste vide : on n'invente pas un troupeau. Sans hutte, aucun
    /// enclos n'est posé et les faits restent `Unported`.
    ///
    /// **Le baril mûr se lit dans sa block entity.** `done` (`isDone()`) et
    /// `working` (`checkIfWorking()`, soit `items == MAX_ITEMS`) viennent du
    /// compound du baril à la position de la hutte, lu par
    /// [`barrel_done_working`] quand `host` est là — le chemin du hook.
    /// Sans hôte, sans niveau pour `dimension`, sans block entity à la hutte
    /// ou sans compound lisible, les deux restent `false` : on n'invente pas
    /// un baril mûr. Le pont est champ par champ entre les deux `Barrel`
    /// homonymes (`ai::facts::Barrel` ici, `tile_entities::barrel::Barrel`
    /// là-bas).
    ///
    /// **La concordance métier/hutte se lit dans le blueprint.** Quand la
    /// hutte est posée et l'hôte là, [`hut_job_matches`] lit le compound de
    /// la block entity (`crate::hut::KEY_BLUEPRINT`, le nom du `Kind`), et
    /// le fait vaut vrai ssi le métier porté est celui d'un module du kind
    /// (`modules_of`/`module`/`Module::job`, le corps de
    /// `crate::hut::jobs_of_block` sans passer par le nom de bloc). Sans
    /// hôte, sans niveau, sans block entity, sans compound lisible, sans
    /// blueprint lisible ou résolu en aucun kind, le fait reste au défaut
    /// vrai : on n'invente pas un refus, et le tick continue comme avant.
    fn hut_facts(
        &self,
        mut facts: WorldFacts,
        host: Option<&dyn ServerHost>,
        dimension: &str,
    ) -> WorldFacts {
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
            let at_building = facts.worker.at.is_within_reach(
                facts.building.position,
                crate::ai::worker::BUILDING_REACH_DIST,
            );
            if let Some(matches) = hut_job_matches(host, dimension, pos, self.job) {
                facts.worker.job_matches_building = matches;
            }
            if self.job == Some(Job::Composter) {
                let (done, working) = barrel_done_working(host, dimension, pos);
                facts.job = JobFacts::Composter(ComposterFacts {
                    barrels: vec![Barrel {
                        at: facts.building.position,
                        done,
                        working,
                    }],
                    compostable_list_empty: false,
                    has_worker_open_requests: false,
                    primary_skill: u8::try_from(
                        facts.worker.skill_levels[Skills::index(Skill::Stamina)],
                    )
                    .unwrap_or(u8::MAX),
                });
            } else if self.job == Some(Job::Sawmill) || self.job == Some(Job::Sifter) {
                let trade = if self.job == Some(Job::Sawmill) {
                    crate::ai_work_04::Trade::Sawmill
                } else {
                    crate::ai_work_04::Trade::Sifter
                };
                facts.job = trade.job_facts_with_levels(&facts.worker.skill_levels);
                match &mut facts.job {
                    JobFacts::Sawmill(craft) => craft.at_building = at_building,
                    JobFacts::Sifter(sift) => {
                        sift.craft.at_building = at_building;
                        // Le plafond journalier suit le niveau de la hutte
                        // (`BuildingSifter.java:80-90` : niveau² × 64,
                        // illimité dès le niveau 5), pas le défaut 64 des faits.
                        sift.max_daily_quantity =
                            crate::ai_work_04::sifter_max_daily_quantity(self.hut_level);
                    }
                    _ => {}
                }
            } else if self.job == Some(Job::Smelter) {
                let mut smelter = crate::ai_work_04::SmelterFacts::default();
                let level = crate::jobs::kinds::skills_of(Job::Smelter)
                    .map(|(primary, _)| {
                        facts.worker.skill_levels[Skills::index(primary)]
                            .clamp(0, crate::jobs::MAX_CITIZEN_LEVEL)
                    })
                    .unwrap_or(0);
                // Déjà borné à 0..=99 ci-dessus : la conversion ne peut pas échouer.
                smelter.primary_skill_level = u8::try_from(level).unwrap_or(u8::MAX);
                smelter.at_building = at_building;
                facts.job = JobFacts::Smelter(smelter);
            } else if matches!(
                self.job,
                Some(Job::Shepherd | Job::RabbitHerder | Job::Stablemaster)
            ) {
                // `searchForAnimals` (`AbstractEntityAIHerder.java:596-599`) : les
                // animaux de la boîte de la hutte, dans l'ordre du monde.
                facts.job = JobFacts::Pen(pen_facts(host, dimension, pos));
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
    ///
    /// [`Saved::job_ai_reporting_with_entity`] sans entité : signature
    /// historique (les tests de `citizen_tests.rs` l'appellent ainsi).
    /// Hors hook, aucun geste sur l'entité n'est joué.
    fn job_ai_reporting(
        &mut self,
        job: Option<Job>,
        facts: WorldFacts,
        situation: &Situation,
        host: Option<&mut dyn ServerHost>,
        dimension: &str,
    ) -> (JobAiStep, Option<Outcome>) {
        self.job_ai_reporting_with_entity(job, facts, situation, host, dimension, None)
    }

    fn job_ai_reporting_with_entity(
        &mut self,
        job: Option<Job>,
        facts: WorldFacts,
        situation: &Situation,
        mut host: Option<&mut dyn ServerHost>,
        dimension: &str,
        entity: Option<u32>,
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
                let mut scene = ai.scene(self.hut_facts(facts, host.as_deref(), dimension));
                // `AbstractEntityAIBasic.java:191-197` : un métier étranger à
                // sa hutte vide le métier (`:194`, `setJob(null)`) ; les
                // autres refus gardent leur chemin.
                if crate::ai::worker::constructor_check(&scene.facts)
                    == Some(crate::ai::worker::Refusal::WrongBuilding)
                {
                    self.job = None;
                }
                scene.memory = self.memory;
                // La mémoire de service du passage précédent, rendue à la table
                // neuve — sa `base` recopiée depuis la mémoire de la scène
                // commune (déjà persistée), jamais depuis le compound de
                // service relu, qui ne la porte pas.
                let mut service_memory = self.service_memory;
                service_memory.base = scene.memory;
                ai.set_service_memory(service_memory);
                // Les joueurs blessés près de la hutte, relevés sur l'hôte
                // (`EntityAIWorkHealer.java:217-220`) : sans hutte ni hôte,
                // rien n'est relevé et la table garde ses faits vides —
                // `NoPlayerToHeal`, comme avant.
                if job == Job::Healer && self.hut_pos.is_some() {
                    if let Some(host) = host.as_deref_mut() {
                        let players = injured_players_near(
                            host,
                            dimension,
                            scene.facts.building.position,
                        );
                        ai.set_service_players(players);
                    }
                }
                // Les deux mémoires d'école du passage précédent, rendues à la
                // table neuve de la même façon : celle de l'étudiant avec sa
                // `base` recopiée depuis la mémoire de la scène commune (déjà
                // persistée, jamais depuis le compound d'étude relu, qui ne la
                // porte pas), celle de l'écolier telle quelle.
                let mut study_memory = self.study_memory;
                study_memory.base = scene.memory;
                ai.set_study_memory(study_memory);
                ai.set_pupil_memory(self.pupil_memory);
                let outcome = ai.tick(&mut scene);
                self.credit_scene_experience(Some(job), scene.experience, situation);
                // L'XP de compétence du `Dug` du même tick (`Effect::Dug`,
                // `addXpToSkill(getPrimarySkill(), XP_PER_DIG, ...)`,
                // `EntityAIWorkUndertaker.java:270`) : hors de
                // `scene.experience` (`Effect::xp()` rend 0 pour `Dug`),
                // drainée de la table et créditée à la feuille — voir
                // [`Saved::credit_skill_experience`].
                let skill_xp = ai.take_service_skill_xp();
                self.credit_skill_experience(&skill_xp);
                self.memory = scene.memory;
                // Hors de portée de sa hutte, ces trois métiers marchent
                // vers elle : la marche se pose après la recopie, qu'elle
                // aurait écrasée, et vise la seule position de la hutte.
                // Arrivé, la cible de hutte posée au passage précédent
                // s'efface ; une autre cible du tick n'est pas touchée.
                if matches!(job, Job::Sawmill | Job::Sifter | Job::Smelter)
                    && scene.facts.building.exists
                {
                    let hut = scene.facts.building.position;
                    let at_building = scene.facts.worker.at.is_within_reach(
                        hut,
                        crate::ai::worker::BUILDING_REACH_DIST,
                    );
                    if !at_building {
                        self.memory.walk_to = Some(hut);
                    } else if self.memory.walk_to == Some(hut) {
                        self.memory.walk_to = None;
                    }
                }
                self.actions_done = scene.facts.inventory.actions_done;
                self.memory.refusal = None;
                // Et relue de la table après le tick, sa `base` rendue depuis
                // la mémoire commune fraîchement recopiée — le patient posé
                // par ce passage est celui que le passage suivant retrouvera.
                let mut service_memory = ai.service_memory();
                service_memory.base = self.memory;
                self.service_memory = service_memory;
                // Et relues de la table après le tick, leurs `base` rendues
                // depuis la mémoire commune fraîchement recopiée — le budget
                // de marche et les secondes assis posés par ce passage sont
                // ceux que le passage suivant retrouvera.
                let mut study_memory = ai.study_memory();
                study_memory.base = self.memory;
                self.study_memory = study_memory;
                self.pupil_memory = ai.pupil_memory();
                self.delays = TransitionDelays::from_counters(ai.counters());
                self.worker = outcome.state;
                // Le soin du joueur blessé (`player.heal(amount)`,
                // `EntityAIWorkHealer.java:463`) : la table l'a décidé pendant
                // le tick pur, qui n'a pas d'hôte ; ses `HealedPlayer` sont
                // drainés d'elle et joués ici, une fois, sur le joueur
                // désigné. Sans hôte (hors hook), rien n'est joué.
                let heals = ai.take_service_heals();
                // Les ordres agricoles du tick (`AgriWork`, le `Harvest` du
                // fleuriste) : tamponnés par la table pendant le tick pur
                // (`JobAi::take_agri_works`, même patron que les soins) et
                // drainés ici, une fois. Sans hôte (hors hook), rien n'est
                // joué.
                let agri_works = ai.take_agri_works();
                // Les demandes de l'écolier du tick (`PupilAsk`, dont le
                // `WalkToBuilding` d'un écolier mesuré loin de son école) :
                // tamponnées par la table pendant le tick pur
                // (`JobAi::take_pupil_asks`, même patron que les ordres
                // agricoles) et drainées ici, une fois. Sans hôte (hors
                // hook), rien n'est joué.
                let pupil_asks = ai.take_pupil_asks();
                if let Some(host) = host.as_deref_mut() {
                    heal_players(host, &heals);
                    // La tombe creusée (`Effect::Dug`, `digGrave` →
                    // `digIfAble`/`mineBlock`,
                    // `EntityAIWorkUndertaker.java:269-273`, `:286-301`) :
                    // la table l'a décidée pendant le tick pur ; son bloc
                    // est cassé ici, une fois, sur le niveau de la
                    // dimension. Sans hôte (hors hook), rien n'est joué —
                    // et l'`Outcome` rendu garde sa liste intacte.
                    destroy_dug_graves(host, dimension, &outcome.effects);
                    // La fleur cueillie (`AgriWork::Harvest`, `mineBlock`
                    // du fleuriste, `EntityAIWorkFlorist.java:272`) :
                    // la table l'a décidée pendant le tick pur ; son bloc
                    // est cassé ici, une fois, sur le niveau de la
                    // dimension. Sans hôte (hors hook), rien n'est joué.
                    destroy_harvested_flowers(host, dimension, &agri_works);
                    // Les gestes sur l'entité du travailleur (`WalkToHut`,
                    // `Wander`, `EmptyMainHand`) : décidés pendant le tick
                    // pur, joués ici, une fois, sur l'entité tickée.
                    // `entity` ne voyage que par le hook (`entity_tick`) ;
                    // sans lui, rien n'est joué — et l'`Outcome` rendu garde
                    // sa liste intacte, comme pour le `Dug`.
                    execute_worker_effects(
                        host,
                        dimension,
                        entity,
                        self.hut_pos,
                        scene.facts.worker.at,
                        &outcome.effects,
                    );
                    // La marche de l'écolier vers son école
                    // (`PupilAsk::WalkToBuilding`) : décidée pendant le
                    // tick pur, jouée ici, une fois, sur l'entité tickée —
                    // `move_to` vers `building.position` de la scène.
                    // Sans école portée (`building.exists` faux), rien.
                    walk_pupil_to_school(
                        host,
                        entity,
                        scene
                            .facts
                            .building
                            .exists
                            .then_some(scene.facts.building.position),
                        &pupil_asks,
                    );
                }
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

    /// Crédite à [`Saved::skills`] l'XP de compétence drainée de la table
    /// du métier ([`JobAi::take_service_skill_xp`]) : les `(competence, xp)`
    /// des `Effect::Dug` du tick (`addXpToSkill(getPrimarySkill(),
    /// XP_PER_DIG, ...)`, `EntityAIWorkUndertaker.java:270`).
    ///
    /// Crédit **direct**, sans le partage de
    /// [`Saved::credit_scene_experience`] : Java verse l'XP de `Dug` à la
    /// seule compétence primaire, en entier — pas le `xp_grant` en six
    /// parts de `addExperience`. Et `Effect::xp()` rendant 0 pour `Dug`,
    /// rien de ce montant n'a atteint `scene.experience` sur le même tick :
    /// pas de double paie métier + compétence.
    ///
    /// Le résultat est **ignoré**, comme celui de `credit` : au cap de la
    /// maison, Java retourne en silence (`addXpToSkill` `:189-193`), et
    /// `Home::HOMELESS` est le même `home_level = 0` que ci-dessus
    /// (`Saved` ne persiste aucune maison). À `0` ou non fini, rien
    /// n'est écrit (`gain` rend inchangé) et rien ne panique.
    fn credit_skill_experience(&mut self, skill_xp: &[(Skill, f64)]) {
        for &(skill, xp) in skill_xp {
            if xp > 0.0 {
                let _ = crate::citizen_handlers::skill::grant(
                    &mut self.skills,
                    skill,
                    xp,
                    crate::citizen_handlers::skill::Home::HOMELESS,
                );
            }
        }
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

/// **L'état du baril du composteur, lu dans sa block entity.** `done`
/// (`TileEntityBarrel.isDone()`) et `working` (`checkIfWorking()`, soit
/// `items == MAX_ITEMS`) du compound à `pos`, dans le niveau de `dimension`.
///
/// Sans hôte, sans niveau pour `dimension`, sans block entity à `pos` ou
/// sans compound lisible, le repli est `(false, false)` : on n'invente pas
/// un baril mûr, et rien ne panique. Le pont est champ par champ entre les
/// deux `Barrel` homonymes : ici le fait de l'IA, là le tonneau sauvé
/// ([`crate::tile_entities::barrel::Barrel::from_compound`]).
fn barrel_done_working(
    host: Option<&dyn ServerHost>,
    dimension: &str,
    pos: [i32; 3],
) -> (bool, bool) {
    let Some(host) = host else {
        return (false, false);
    };
    let Some(level) = host.level(dimension) else {
        return (false, false);
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return (false, false);
    };
    let Some(data) = entity.data(host) else {
        return (false, false);
    };
    let tile = crate::tile_entities::barrel::Barrel::from_compound(&data);
    (tile.is_done(), tile.is_working())
}

/// **L'enclos d'un éleveur, lu dans le monde.** Les animaux de la boîte
/// centrée sur la position de la hutte (`pos`, rayon `BUILDING_REACH_DIST`),
/// énumérés par `LevelRef::entities_in` dans le niveau de `dimension` et
/// convertis par [`pen_animal`] — `searchForAnimals`
/// (`AbstractEntityAIHerder.java:596-599`), dont Java prend la boîte des
/// coins du bâtiment (`WorldUtil.getEntitiesWithinBuilding`, `:321-337`) :
/// le slot ne tient que la position de la hutte, pas les coins du schéma,
/// donc la portée déjà mesurée au slot pour l'arrivée
/// (`BUILDING_REACH_DIST`, 4). L'ordre rendu par le monde est gardé tel
/// quel — [`crate::ai_work_10::PenFacts::animals`] documente que
/// `gatherMounts` prend le premier (`:263-266` du module d'enclos).
///
/// Deux autres listes voyagent dans le même [`crate::ai_work_10::PenFacts`],
/// chacune sa requête Java distincte :
///
/// - `nearby_horses`, `findNearbyUnstabledHorses`
///   (`EntityAIWorkStablemaster.java:733-755`) : une **seconde** lecture
///   `LevelRef::entities_in`, la boîte de `ROUNDUP_RADIUS` (30, `:737` —
///   [`crate::ai_work_10::stablemaster::ROUNDUP_RADIUS`] porte la source)
///   centrée sur la hutte. Le slot filtre la classe
///   (`AnimalKind::is_horse`, le `getEntitiesOfClass(AbstractHorse.class`,
///   `:746`) et la distance sphérique (`distanceToSqr <= r2`, `:754`, mesurée
///   sur le bloc de la bête comme le fait l'aval : l'écart d'un demi-bloc
///   par axe ne déplace la réponse qu'à la borne exacte). Vivant, retiré,
///   cavalier et écurie (`:749-753`) se relisent en aval sur les champs de
///   `PenAnimal` (`stablemaster::find_nearby_unstabled_horses`). Sans liste
///   large lisible, `nearby_horses` reste vide, les deux autres listes
///   gardent leur valeur.
/// - `ground_items`, `searchForItemsInArea` (`:611-614`) : les positions des
///   entités `ItemEntity` de la **même boîte** que `animals` — Java prend pour
///   les deux la boîte du bâtiment (`:598`, `:613`), le slot tient la boîte
///   de [`pen_facts`] ci-dessus pour les deux. Une entité item n'est pas un
///   bloc : sa position se lit, son type se compare à `item`.
///
/// Sans hôte, sans niveau pour `dimension` ou sans liste d'entités
/// lisible, le repli est l'enclos vide : on n'invente pas un troupeau.
fn pen_facts(
    host: Option<&dyn ServerHost>,
    dimension: &str,
    pos: [i32; 3],
) -> crate::ai_work_10::PenFacts {
    let Some(host) = host else {
        return crate::ai_work_10::PenFacts::default();
    };
    let Some(level) = host.level(dimension) else {
        return crate::ai_work_10::PenFacts::default();
    };
    let reach = f64::from(crate::ai::worker::BUILDING_REACH_DIST);
    let min = [
        f64::from(pos[0]) - reach,
        f64::from(pos[1]) - reach,
        f64::from(pos[2]) - reach,
    ];
    let max = [
        f64::from(pos[0]) + reach,
        f64::from(pos[1]) + reach,
        f64::from(pos[2]) + reach,
    ];
    let Some(entities) = level.entities_in(host, min, max) else {
        return crate::ai_work_10::PenFacts::default();
    };
    // `findNearbyUnstabledHorses` (`EntityAIWorkStablemaster.java:737-754`) :
    // la boîte cube de trente blocs, puis le prédicat de classe et de
    // distance sphérique — l'appelant filtre, `entities_in` ne filtre pas.
    let radius = crate::ai_work_10::stablemaster::ROUNDUP_RADIUS;
    let wide_min = [
        f64::from(pos[0]) - radius,
        f64::from(pos[1]) - radius,
        f64::from(pos[2]) - radius,
    ];
    let wide_max = [
        f64::from(pos[0]) + radius,
        f64::from(pos[1]) + radius,
        f64::from(pos[2]) + radius,
    ];
    let nearby_horses = level
        .entities_in(host, wide_min, wide_max)
        .map(|wide| {
            wide.iter()
                .filter_map(|entity| pen_animal(host, *entity))
                .filter(|animal| animal.kind.is_horse())
                .filter(|animal| {
                    let dx = f64::from(animal.at.x - pos[0]);
                    let dy = f64::from(animal.at.y - pos[1]);
                    let dz = f64::from(animal.at.z - pos[2]);
                    dx * dx + dy * dy + dz * dz <= radius * radius
                })
                .collect()
        })
        .unwrap_or_default();
    crate::ai_work_10::PenFacts {
        animals: entities
            .iter()
            .filter_map(|entity| pen_animal(host, *entity))
            .collect(),
        nearby_horses,
        ground_items: entities
            .iter()
            .filter_map(|entity| ground_item_position(host, *entity))
            .collect(),
        ..crate::ai_work_10::PenFacts::default()
    }
}

/// **L'espèce d'une entité du monde**, le nom canonique du type
/// (`EntityRef::kind` puis `EntityTypeKey::id`, namespace écarté) — la
/// lecture que [`pen_animal`] et [`ground_item_position`] partagent.
fn entity_species(host: &dyn ServerHost, entity: EntityRef) -> Option<String> {
    let type_id = entity.kind(host)?.id(host);
    Some(
        type_id
            .rsplit(':')
            .next()
            .unwrap_or(&type_id)
            .to_owned(),
    )
}

/// **La position d'un item au sol.** `minecraft:item` est le type de
/// `ItemEntity` (`searchForItemsInArea`, `AbstractEntityAIHerder.java:613`) :
/// seule cette espèce rend sa position (`block_position`), toute autre
/// entité — et un item dont la position ne se lit pas — rend `None`.
fn ground_item_position(
    host: &dyn ServerHost,
    entity: EntityRef,
) -> Option<crate::ai::Pos> {
    if entity_species(host, entity)? != "item" {
        return None;
    }
    let at = entity.block_position(host)?;
    Some(crate::ai::Pos::new(at[0], at[1], at[2]))
}

/// **Une entité du monde devient un animal d'enclos.** `id`
/// (`EntityRef::id`, l'identifiant d'événement), `at`
/// (`block_position`), l'espèce par le nom canonique du type
/// (`EntityRef::kind` puis `EntityTypeKey::id`, le patron de
/// `src/permissions_api/explosions.rs:268-274`, namespace écarté) et,
/// quand l'entité se lit vivante (`host.living`), `baby`, `alive`,
/// `health` et `max_health` (`LivingRef`).
///
/// Seules les espèces que [`crate::ai_work_10::AnimalKind`] nomme
/// entrent dans l'enclos : `sheep`, les chevaux vanilla (`horse`,
/// `donkey`, `mule`, `skeleton_horse`, `zombie_horse`),
/// `cavalry_horse` et `rabbit` — Java filtre par `module::isCompatible`
/// (`AbstractEntityAIHerder.java:210`), le port par cette table. Toute
/// autre espèce, et toute entité dont le type ou la position ne se lit
/// pas, rend `None` : elle n'entre pas dans le troupeau. Les autres
/// champs gardent les défauts des constructeurs `PenAnimal` (`age`,
/// `removed`, `in_love`, `sheared`, `dye`, tempérament… : aucune API
/// hôte ne les lit encore) — voir `.bureau/report.md`.
fn pen_animal(
    host: &dyn ServerHost,
    entity: EntityRef,
) -> Option<crate::ai_work_10::PenAnimal> {
    let species = entity_species(host, entity)?;
    let at = entity.block_position(host)?;
    let at = crate::ai::Pos::new(at[0], at[1], at[2]);
    let id = entity.id();
    let mut animal = match species.as_str() {
        "sheep" => crate::ai_work_10::PenAnimal::sheep(id, at),
        "horse" | "donkey" | "mule" | "skeleton_horse" | "zombie_horse" => {
            crate::ai_work_10::PenAnimal::horse(id, at)
        }
        "cavalry_horse" => crate::ai_work_10::PenAnimal::cavalry(id, at),
        "rabbit" => crate::ai_work_10::PenAnimal::other(id, at),
        _ => return None,
    };
    if let Some(living) = host.living(entity) {
        if let Some(baby) = living.baby(host) {
            animal.baby = baby;
        }
        if let Some(alive) = living.alive(host) {
            animal.alive = alive;
        }
        if let Some(health) = living.health(host) {
            animal.health = health;
        }
        if let Some(max_health) = living.max_health(host) {
            animal.max_health = max_health;
        }
    }
    Some(animal)
}

/// **Les joueurs blessés près de la hutte, relevés sur l'hôte** — le pendant
/// joueur de [`pen_animal`] pour le guérisseur :
/// `WorldUtil.getEntitiesWithinBuilding(world, Player.class, building, …)`
/// (`EntityAIWorkHealer.java:217-220`), borné au rayon
/// [`crate::ai_work_12::healer::PLAYER_RANGE_SQR`] autour de la hutte.
///
/// Chaque joueur en ligne du niveau de `dimension` dont la position se lit
/// et qui n'est pas plus loin que la borne entre dans la liste, avec sa
/// santé et sa santé maximale lues sur le vivant (`host.living`) ; un joueur
/// illisible (position, vivant, santé) est passé sous silence, il n'entre pas
/// dans la liste. Le prédicat de blessure
/// (`health < max - 10 - 2 * niveau`, `:220`) ne filtre pas ici : il est
/// porté par [`crate::ai_work_12::InjuredPlayer::wounded`] et appliqué par
/// la table du guérisseur. Niveau absent ou liste absente : liste vide.
fn injured_players_near(
    host: &dyn ServerHost,
    dimension: &str,
    hut: crate::ai::Pos,
) -> Vec<crate::ai_work_12::InjuredPlayer> {
    let Some(level) = host.level(dimension) else {
        return Vec::new();
    };
    let Some(online) = level.online_players(host) else {
        return Vec::new();
    };
    let mut players = Vec::new();
    for player in online {
        let entity = player.entity();
        let Some(at) = entity.block_position(host) else {
            continue;
        };
        let at = crate::ai::Pos::new(at[0], at[1], at[2]);
        if at.dist_sqr(hut) > crate::ai_work_12::healer::PLAYER_RANGE_SQR {
            continue;
        }
        let Some(living) = host.living(entity) else {
            continue;
        };
        let (Some(health), Some(max_health)) =
            (living.health(host), living.max_health(host))
        else {
            continue;
        };
        players.push(crate::ai_work_12::InjuredPlayer {
            id: entity.id(),
            at,
            health: f64::from(health),
            max_health: f64::from(max_health),
        });
    }
    players
}

/// **Les points de vie du joueur blessé, rendus sur l'hôte** — l'exécuteur de
/// [`crate::ai_work_12::Effect::HealedPlayer`] (`playerToHeal.heal(max - health
/// - 5 - niveau)`, `EntityAIWorkHealer.java:463`), drainé de la table après
/// son tick par [`Saved::job_ai_reporting`] : le tick pur n'a pas d'hôte, le
/// soin ne peut donc se jouer qu'ici.
///
/// Chaque payload résout son joueur par la poignée de son entité — l'id est le
/// `player.getId()` u32 porté par les faits (`src/ai_work_12/facts.rs:312`) —
/// puis le vivant par `host.living`, et lui rend `amount` (f64 de l'effet,
/// f32 de [`LivingRef::heal`], même cast que le soin du citoyen au hook).
/// `heal` plafonne au maximum de santé et refuse une entité morte : la borne
/// reste celle du SDK, rien n'est réécrit ici. Un id que `host.entity` ne rend
/// pas (joueur parti entre la décision et le soin) ne fait ni panique ni
/// soin : le payload est passé sous silence, comme les autres replis du tick.
fn heal_players(host: &mut dyn ServerHost, heals: &[(u32, f64)]) {
    for &(player, amount) in heals {
        if let Some(living) = host
            .entity(player)
            .and_then(|entity| host.living(entity))
        {
            let _ = living.heal(host, amount as f32);
        }
    }
}

/// **La tombe creusée, cassée sur l'hôte** — l'exécuteur de
/// [`crate::ai_work_12::Effect::Dug`] (`digIfAble` → `mineBlock` sur la
/// tombe, `EntityAIWorkUndertaker.java:286-301`, décidé à `:269-273`),
/// drainé de l'`Outcome` du tick de service par
/// [`Saved::job_ai_reporting`] : le tick pur n'a pas d'hôte, le bloc ne
/// peut donc se casser qu'ici.
///
/// Chaque `Dug` détruit le bloc de sa tombe sur le niveau de `dimension`
/// (`LevelRef::destroy_block`, items lâchés au sol, pas de collecte — les
/// mêmes drapeaux que le bloc à casser de `play_memory_orders`). Le niveau
/// n'est résolu que s'il y a au moins un `Dug` : une liste sans `Dug` —
/// tick non-service, ou service sans creusage — ne touche pas l'hôte, pas
/// même pour la résolution. Sans niveau pour `dimension`, le payload est
/// passé sous silence, comme les autres replis du tick. L'xp du `Dug`
/// n'est **pas** payée ici : [`crate::ai_work_12::Effect::xp`] la rend à
/// `0.0` (compétence Force, pas expérience de métier), rien n'est repayé.
/// Aucun autre variant n'est exécuté par ce ticket.
fn destroy_dug_graves(
    host: &mut dyn ServerHost,
    dimension: &str,
    effects: &[crate::ai_work_12::Effect],
) {
    let graves: Vec<_> = effects
        .iter()
        .filter_map(|effect| match effect {
            crate::ai_work_12::Effect::Dug { at, .. } => Some(*at),
            _ => None,
        })
        .collect();
    if graves.is_empty() {
        return;
    }
    if let Some(level) = host.level(dimension) {
        for at in graves {
            let _ = level.destroy_block(
                &mut *host,
                [at.x, at.y, at.z],
                true,
                None,
                false,
            );
        }
    }
}

/// **La fleur cueillie, cassée sur l'hôte** — l'exécuteur de
/// [`crate::ai_work_08::AgriWork::Harvest`] (`mineBlock(harvestPosition)`,
/// `EntityAIWorkFlorist.java:272`), drainé du tampon agri après le tick par
/// [`Saved::job_ai_reporting`] (`take_agri_works`) : le tick pur n'a pas
/// d'hôte, le bloc ne peut donc se casser qu'ici.
///
/// Chaque `Harvest` détruit le bloc de sa fleur sur le niveau de
/// `dimension` (`LevelRef::destroy_block`, items lâchés au sol, pas de
/// collecte — les mêmes drapeaux que `destroy_dug_graves` et le bloc à
/// casser de `play_memory_orders` ; `drop: true` suit `getDrops: true` du
/// `mineBlock(pos)` mono-argument, `AbstractEntityAIInteract.java:122-137`,
/// dont le versement des drops dans l'inventaire du citoyen n'est pas joué
/// ici). Le niveau n'est résolu que s'il y a au moins un `Harvest` : une
/// liste sans `Harvest` — tick non-agri, ou agri sans cueillette — ne
/// touche pas l'hôte, pas même pour la résolution. Sans niveau pour
/// `dimension`, le payload est passé sous silence, comme les autres replis
/// du tick. L'xp du `Harvest` n'est **pas** repayée ici : elle l'est déjà
/// pendant le tick par `credit_agri_experience`
/// (`src/ai/worker.rs`, branche agri de `JobAi::tick`), et le champ
/// `experience` est ignoré. Aucun autre variant n'est exécuté par ce
/// ticket.
fn destroy_harvested_flowers(
    host: &mut dyn ServerHost,
    dimension: &str,
    works: &[crate::ai_work_08::AgriWork],
) {
    let flowers: Vec<_> = works
        .iter()
        .filter_map(|work| match work {
            crate::ai_work_08::AgriWork::Harvest { position, .. } => Some(*position),
            _ => None,
        })
        .collect();
    if flowers.is_empty() {
        return;
    }
    if let Some(level) = host.level(dimension) {
        for at in flowers {
            let _ = level.destroy_block(
                &mut *host,
                [at.x, at.y, at.z],
                true,
                None,
                false,
            );
        }
    }
}

/// **Les gestes sur l'entité du travailleur, joués sur l'hôte** —
/// l'exécuteur de [`crate::ai_work_12::Effect::WalkToHut`],
/// [`crate::ai_work_12::Effect::Wander`] et
/// [`crate::ai_work_12::Effect::EmptyMainHand`], drainé de l'`Outcome` du
/// tick de service par [`Saved::job_ai_reporting`] : le tick pur n'a pas
/// d'hôte, ces gestes ne peuvent donc se jouer qu'ici, une fois après le
/// tick, sur l'entité tickée ([`entity_tick`] la fait voyager jusqu'ici).
///
/// - `WalkToHut` : `MobRef::move_to` vers [`Saved::hut_pos`] (les
///   coordonnées du bloc, telles que nommées par le ticket), à la vitesse
///   du citoyen ([`crate::citizen::SPEED`]). Sans hutte portée, rien.
/// - `Wander { range }` : `MobRef::move_to` vers une position tirée dans
///   le rayon autour de la position du citoyen dans la scène du tick
///   (`at`), offsets en `-range..=range` sur x et z, y inchangé — le tirage
///   se fait sur le flot du niveau (`LevelRef::with_random`, le seul tirage
///   qu'un mod ait, `EntityAIWorkUndertaker.java:159` côté Java :
///   `walkToRandomPosWithin(worker, 10, ...)` part de la position de
///   l'entité). Aucun tirage n'est inventé : si le niveau ne rend pas son
///   flot, le geste est passé sous silence.
/// - `EmptyMainHand` : `LivingRef::set_hand_item(Hand::Main, None)`
///   (`worker.setItemInHand(MAIN_HAND, ItemStack.EMPTY)`,
///   `EntityAIWorkEnchanter.java:123`).
///
/// Aucun autre variant n'est exécuté ici. Sans entité (`None` : appel hors
/// hook) ou sans effet des trois, l'hôte n'est pas touché, pas même résolu
/// — les tests de cadence comptent les appels du faux hôte. Une entité que
/// `host.entity` ne rend pas ne fait ni panique ni geste : le payload est
/// passé sous silence, comme les autres replis du tick.
fn execute_worker_effects(
    host: &mut dyn ServerHost,
    dimension: &str,
    entity_id: Option<u32>,
    hut_pos: Option<[i32; 3]>,
    at: crate::ai::Pos,
    effects: &[crate::ai_work_12::Effect],
) {
    use crate::ai_work_12::Effect;
    if !effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::WalkToHut | Effect::Wander { .. } | Effect::EmptyMainHand
        )
    }) {
        return;
    }
    let Some(entity_id) = entity_id else {
        return;
    };
    for effect in effects {
        match effect {
            Effect::WalkToHut => {
                if let Some(hut) = hut_pos {
                    if let Some(mob) = host.entity(entity_id).and_then(|e| host.mob(e)) {
                        let _ = mob.move_to(
                            &mut *host,
                            [f64::from(hut[0]), f64::from(hut[1]), f64::from(hut[2])],
                            crate::citizen::SPEED,
                        );
                    }
                }
            }
            Effect::Wander { range } => {
                // `range` est un `u32` du payload (10 chez le seul
                // producteur, le croque-mort) : saturé à `i32::MAX` plutôt
                // que tronqué, jamais de débordement.
                let range = i32::try_from(*range).unwrap_or(i32::MAX);
                if let Some(mob) = host.entity(entity_id).and_then(|e| host.mob(e)) {
                    if let Some(level) = host.level(dimension) {
                        let drawn = level.with_random(&mut *host, |random| {
                            (
                                random.next_int_between_inclusive(-range, range).unwrap_or(0),
                                random.next_int_between_inclusive(-range, range).unwrap_or(0),
                            )
                        });
                        if let Some((dx, dz)) = drawn {
                            let _ = mob.move_to(
                                &mut *host,
                                [
                                    f64::from(at.x.saturating_add(dx)),
                                    f64::from(at.y),
                                    f64::from(at.z.saturating_add(dz)),
                                ],
                                crate::citizen::SPEED,
                            );
                        }
                    }
                }
            }
            Effect::EmptyMainHand => {
                if let Some(living) = host.entity(entity_id).and_then(|e| host.living(e)) {
                    let _ = living.set_hand_item(&mut *host, Hand::Main, None);
                }
            }
            _ => {}
        }
    }
}

/// **La marche de l'écolier vers son école, jouée sur l'hôte** — l'exécuteur
/// de [`crate::ai_work_05::PupilAsk::WalkToBuilding`], drainé de la table
/// après son tick par [`Saved::job_ai_reporting`] : le tick pur n'a pas
/// d'hôte, la marche ne peut donc se jouer qu'ici, une fois après le
/// tick, sur l'entité tickée ([`entity_tick`] la fait voyager jusqu'ici).
///
/// `WalkToBuilding` : `MobRef::move_to` vers la position de l'école
/// (`building.position` de la scène du tick, passée portée), aux
/// coordonnées du bloc, à la vitesse du citoyen
/// ([`crate::citizen::SPEED`]) — le même patron que
/// [`crate::ai_work_12::Effect::WalkToHut`] dans
/// [`execute_worker_effects`]. Sans école portée, sans entité (`None` :
/// appel hors hook) ou sans `WalkToBuilding`, l'hôte n'est pas touché,
/// pas même résolu. Une entité que `host.entity` ne rend pas ne fait ni
/// panique ni geste : le payload est passé sous silence, comme les
/// autres replis du tick.
///
/// `WalkToSeat` (la marche vers le tapis de l'écolier) reste une demande
/// enregistrée (`PupilFacts::carpets` n'a pas d'écrivain en production) :
/// cet exécuteur ne la joue volontairement pas.
fn walk_pupil_to_school(
    host: &mut dyn ServerHost,
    entity_id: Option<u32>,
    building: Option<crate::ai::Pos>,
    asks: &[crate::ai_work_05::PupilAsk],
) {
    use crate::ai_work_05::PupilAsk;
    if !asks.contains(&PupilAsk::WalkToBuilding) {
        return;
    }
    let Some(entity_id) = entity_id else {
        return;
    };
    let Some(school) = building else {
        return;
    };
    if let Some(mob) = host.entity(entity_id).and_then(|e| host.mob(e)) {
        let _ = mob.move_to(
            &mut *host,
            [
                f64::from(school.x),
                f64::from(school.y),
                f64::from(school.z),
            ],
            crate::citizen::SPEED,
        );
    }
}

/// **La concordance métier/hutte, lue dans le blueprint.** Vrai ssi le métier
/// porté est celui d'un module worker du `Kind` que nomme
/// `crate::hut::KEY_BLUEPRINT` dans le compound de la block entity à `pos`,
/// dans le niveau de `dimension` (le corps de `crate::hut::jobs_of_block`,
/// sans passer par le nom de bloc).
///
/// Sans métier porté, sans hôte, sans niveau pour `dimension`, sans block
/// entity à `pos`, sans compound lisible, sans `KEY_BLUEPRINT` texte, ou si
/// le blueprint ne se résout en aucun `Kind`, le repli est `None` : l'appelant
/// laisse `job_matches_building` au défaut vrai — on n'invente pas un refus,
/// et le tick continue comme avant.
fn hut_job_matches(
    host: Option<&dyn ServerHost>,
    dimension: &str,
    pos: [i32; 3],
    job: Option<Job>,
) -> Option<bool> {
    let job = job?;
    let host = host?;
    let level = host.level(dimension)?;
    let entity = host.block_entity(level, pos)?;
    let data = entity.data(host)?;
    let Some(Tag::String(blueprint)) = data.get(&crate::hut::KEY_BLUEPRINT.into()) else {
        return None;
    };
    let kind = crate::building::Kind::from_name(&blueprint.to_string_lossy())?;
    Some(
        crate::building::behaviour::modules::modules_of(kind)
            .iter()
            .filter_map(|key| crate::building::behaviour::modules::module(key))
            .filter_map(|module| module.job())
            .any(|candidate| candidate == job),
    )
}

/// La forme sauvegardée : les deux états par leur nom de Java, les trois
/// compteurs entiers, l'état de l'IA du métier sous [`KEY_WORKER`], sa mémoire
/// de scène sous [`KEY_MEMORY`], sa mémoire de service sous
/// [`KEY_SERVICE_MEMORY`] quand le métier est de service (ou qu'une mémoire de
/// métier non défaut est portée — un autre métier n'écrit rien d'utile),
/// les compteurs de transition de sa table de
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
    // La mémoire de service : écrite pour les métiers de `ai_work_12`, ou quand
    // une de leurs trois mémoires est portée — jamais pour un autre métier au
    // défaut, qui n'écrit rien d'utile. `base` n'entre pas dans la comparaison
    // ni dans le compound : c'est [`Saved::memory`], déjà écrite ci-dessus.
    let mut trade_memories = saved.service_memory;
    trade_memories.base = Memory::default();
    if matches!(
        saved.job,
        Some(Job::Enchanter | Job::Healer | Job::Undertaker)
    ) || trade_memories != ServiceMemory::default()
    {
        data.insert(
            KEY_SERVICE_MEMORY.into(),
            Tag::Compound(saved.service_memory.to_compound()),
        );
    }
    // La mémoire d'étude : écrite pour l'étudiant, ou quand son budget de
    // marche ou son étagère est porté — jamais pour un autre métier au défaut,
    // qui n'écrit rien d'utile. `base` n'entre pas dans la comparaison ni dans
    // le compound : c'est [`Saved::memory`], déjà écrite ci-dessus.
    let mut study_memories = saved.study_memory;
    study_memories.base = Memory::default();
    if matches!(saved.job, Some(Job::Student)) || study_memories != StudyMemory::default() {
        data.insert(
            KEY_STUDY_MEMORY.into(),
            Tag::Compound(saved.study_memory.to_compound()),
        );
    }
    // La mémoire d'écolier : écrite pour l'écolier, ou quand son siège ou ses
    // secondes assis sont portés — jamais pour un autre métier au défaut, qui
    // n'écrit rien d'utile.
    if matches!(saved.job, Some(Job::Pupil)) || saved.pupil_memory != PupilMemory::default() {
        data.insert(
            KEY_PUPIL_MEMORY.into(),
            Tag::Compound(saved.pupil_memory.to_compound()),
        );
    }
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
/// La mémoire de service se relit sous [`KEY_SERVICE_MEMORY`]
/// ([`service_memory_of`], le codec de [`ServiceMemory`]) : absente,
/// illisible ou d'une version inconnue, les trois mémoires de métier au
/// défaut — un citoyen d'avant ce ticket, sans panique. Sa `base` ne vient
/// jamais de ce compound (le codec ne l'écrit pas) : elle se recopie depuis
/// la mémoire relue sous [`KEY_MEMORY`], déjà persistée.
///
/// La mémoire d'étude se relit sous [`KEY_STUDY_MEMORY`]
/// ([`study_memory_of`], le codec de [`StudyMemory`]) et celle de l'écolier
/// sous [`KEY_PUPIL_MEMORY`] ([`pupil_memory_of`], le codec de
/// [`PupilMemory`]) : absentes, illisibles ou d'une version inconnue, au
/// défaut — un citoyen d'avant ce ticket, sans panique. La `base` de la
/// première ne vient jamais de ce compound (le codec ne l'écrit pas) : elle
/// se recopie depuis la mémoire relue sous [`KEY_MEMORY`], déjà persistée.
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
        service_memory: service_memory_of(data),
        study_memory: study_memory_of(data),
        pupil_memory: pupil_memory_of(data),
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

/// La mémoire de service relue du compound ([`KEY_SERVICE_MEMORY`]) : les
/// trois mémoires de métier par le codec de [`ServiceMemory`] — absente ou
/// d'une autre forme, le défaut, jamais un refus ; un `version` inconnue
/// ([`ServiceMemory::from_compound`] rend `None`) repart aussi au défaut, le
/// compound entier n'étant pas exploitable. La `base` ne vient jamais de ce
/// compound, qui ne la porte pas : elle se recopie depuis la mémoire déjà
/// relue sous [`KEY_MEMORY`] ([`memory_of`]), comme au tick.
fn service_memory_of(data: &Compound) -> ServiceMemory {
    let mut memory = match data.get(&KEY_SERVICE_MEMORY.into()) {
        Some(Tag::Compound(inner)) => {
            ServiceMemory::from_compound(inner).unwrap_or_default()
        }
        _ => ServiceMemory::default(),
    };
    memory.base = memory_of(data);
    memory
}

/// La mémoire d'étude relue du compound ([`KEY_STUDY_MEMORY`]) : le budget de
/// marche et l'étagère par le codec de [`StudyMemory`] — absente ou d'une
/// autre forme, le défaut, jamais un refus ; un `version` inconnue
/// ([`StudyMemory::from_compound`] rend `None`) repart aussi au défaut, le
/// compound entier n'étant pas exploitable. La `base` ne vient jamais de ce
/// compound, qui ne la porte pas : elle se recopie depuis la mémoire déjà
/// relue sous [`KEY_MEMORY`] ([`memory_of`]), comme au tick.
fn study_memory_of(data: &Compound) -> StudyMemory {
    let mut memory = match data.get(&KEY_STUDY_MEMORY.into()) {
        Some(Tag::Compound(inner)) => StudyMemory::from_compound(inner).unwrap_or_default(),
        _ => StudyMemory::default(),
    };
    memory.base = memory_of(data);
    memory
}

/// La mémoire de l'écolier relue du compound ([`KEY_PUPIL_MEMORY`]) : le siège
/// et les secondes assis par le codec de [`PupilMemory`] — absente ou d'une
/// autre forme, le défaut, jamais un refus ; un `version` inconnue
/// ([`PupilMemory::from_compound`] rend `None`) repart aussi au défaut, le
/// compound entier n'étant pas exploitable.
fn pupil_memory_of(data: &Compound) -> PupilMemory {
    match data.get(&KEY_PUPIL_MEMORY.into()) {
        Some(Tag::Compound(inner)) => PupilMemory::from_compound(inner).unwrap_or_default(),
        _ => PupilMemory::default(),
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
    if saved
        .advance_with_facts_with_entity(
            &situation,
            job,
            facts,
            Some(host),
            event.dimension,
            Some(event.entity),
        )
        .is_err()
    {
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
/// sa santé, l'état de sa marche en cours, l'heure de son niveau et la
/// pluie à cette position.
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
/// [`Situation::worker`] ; une marche illisible (`host.mob(entity)` puis
/// `MobRef::is_done`, `PathNavigation.isDone` — `None` pour une poignée
/// périmée, un joueur ou un client) laisse `navigation_done` au défaut vrai
/// (`ai/facts.rs:296`) ; un niveau absent laisse l'heure et la pluie aux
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
    let mut facts = match at {
        Some(_) => facts_of(&situation),
        None => WorldFacts::default(),
    };
    if let Some(done) = entity
        .and_then(|entity| host.mob(entity))
        .and_then(|mob| mob.is_done(host))
    {
        facts.worker.navigation_done = done;
    }
    (situation, facts)
}

#[cfg(test)]
#[path = "citizen_tests.rs"]
mod tests;

#[cfg(test)]
mod service_memory_tests {
    use super::*;

    /// **Le patient survit à la reconstruction de la table.** Un `Saved` de
    /// guérisseur dont la mémoire de service porte `current_patient = Some(42)`
    /// (posée par la table du passage précédent) rend `Some(42)` au passage
    /// suivant — chaque passage reconstruisant sa table via
    /// [`JobAi::at_with_counters`] ([`Saved::job_ai_reporting`]), jamais la même
    /// instance : sans la recopie dans la table neuve
    /// ([`JobAi::set_service_memory`]) et la relecture après le tick
    /// ([`JobAi::service_memory`]), le guérisseur repartait d'un patient neuf.
    #[test]
    fn le_patient_survit_a_la_reconstruction_de_la_table() {
        let mut saved = Saved::with_job(Job::Healer);
        saved.service_memory.healer.current_patient = Some(42);

        assert_eq!(
            saved.job_ai(saved.job),
            JobAiStep::Ticked(saved.worker),
            "le premier passage tique la table du guérisseur"
        );
        assert_eq!(
            saved.service_memory.healer.current_patient,
            Some(42),
            "le patient du passage N est relu de la table après son tick"
        );

        saved.job_ai(saved.job);
        assert_eq!(
            saved.service_memory.healer.current_patient,
            Some(42),
            "le passage N+1, sur une table reconstruite, retrouve le même patient"
        );
    }

    /// **L'API de la table, sans `Saved`.** [`JobAi::set_service_memory`] remet
    /// la mémoire du passage précédent à une table neuve et le tick la sème
    /// dans sa scène de service ; [`JobAi::service_memory`] rend ce que le
    /// tick a laissé — c'est le couple que `wire_tick` enchaîne à chaque passage.
    #[test]
    fn la_table_reconstruite_recoit_la_memoire_du_passage_precedent() {
        let mut memory = ServiceMemory::default();
        memory.healer.current_patient = Some(42);

        let mut ai = JobAi::for_job(Job::Healer).expect("le guérisseur a une table");
        ai.set_service_memory(memory);
        assert_eq!(ai.service_memory().healer.current_patient, Some(42));

        let mut scene = ai.scene(WorldFacts::default());
        ai.tick(&mut scene);
        assert_eq!(
            ai.service_memory().healer.current_patient,
            Some(42),
            "le tick garde le patient semé et le rend dans la mémoire relue"
        );

        let mut rebuilt = JobAi::for_job(Job::Healer).expect("le guérisseur a une table");
        rebuilt.set_service_memory(ai.service_memory());
        let mut scene = rebuilt.scene(WorldFacts::default());
        rebuilt.tick(&mut scene);
        assert_eq!(
            rebuilt.service_memory().healer.current_patient,
            Some(42),
            "une instance neuve, nourrie de la mémoire relue, garde le patient"
        );
    }

    /// **Le patient traverse le compound.** [`to_compound`] écrit la mémoire de
    /// service sous [`KEY_SERVICE_MEMORY`] via le codec de [`ServiceMemory`] et
    /// [`from_compound`] la rend à l'identique — sa `base` recopiée depuis la
    /// mémoire déjà persistée sous [`KEY_MEMORY`], jamais depuis le compound
    /// de service qui ne la porte pas.
    #[test]
    fn le_patient_survit_a_un_aller_retour_dans_le_compound() {
        let mut saved = Saved::with_job(Job::Healer);
        saved.service_memory.healer.current_patient = Some(42);
        saved.memory.delay = 7;

        let data = to_compound(&saved);
        assert!(
            matches!(data.get(&KEY_SERVICE_MEMORY.into()), Some(Tag::Compound(_))),
            "la mémoire de service tient dans le sous-compound de {KEY_SERVICE_MEMORY}"
        );

        let back = from_compound(&data);
        assert_eq!(back.service_memory.healer.current_patient, Some(42));
        assert_eq!(
            back.service_memory.base, back.memory,
            "la base se recopie depuis la mémoire persistée sous {KEY_MEMORY}"
        );
        assert_eq!(back.service_memory.base.delay, 7);
    }

    /// **Un compound d'avant ce ticket.** Sans [`KEY_SERVICE_MEMORY`] — ou avec
    /// une valeur illisible ou d'une version inconnue — les trois mémoires de
    /// métier repartent au défaut, sans panique : c'est le citoyen d'avant ce
    /// ticket, jamais un refus.
    #[test]
    fn un_compound_sans_la_cle_service_rend_la_memoire_de_service_par_defaut() {
        let old = Compound::from([(KEY_STATE.into(), Tag::String("IDLE".into()))]);
        let back = from_compound(&old);
        assert_eq!(back.service_memory.healer.current_patient, None);
        assert_eq!(
            back.service_memory.enchanter,
            crate::ai_work_12::EnchanterMemory::default()
        );
        assert_eq!(
            back.service_memory.undertaker,
            crate::ai_work_12::UndertakerMemory::default()
        );
        assert_eq!(back.service_memory.base, back.memory);

        let broken = Compound::from([(KEY_SERVICE_MEMORY.into(), Tag::Int(3))]);
        assert_eq!(
            from_compound(&broken).service_memory.healer.current_patient,
            None,
            "illisible, la mémoire de service repart au défaut"
        );

        let future = Compound::from([(
            KEY_SERVICE_MEMORY.into(),
            Tag::Compound(Compound::from([("version".into(), Tag::Int(99))])),
        )]);
        assert_eq!(
            from_compound(&future).service_memory.healer.current_patient,
            None,
            "une version inconnue du codec repart au défaut, sans refus"
        );
    }

    /// **Pas de fuite vers les autres métiers.** Un `Saved` de constructeur —
    /// aucun métier de service — garde ses trois mémoires de métier au défaut
    /// après un passage, et n'écrit rien d'utile sous [`KEY_SERVICE_MEMORY`] :
    /// la clé n'y est même pas, et la relecture rend le défaut.
    #[test]
    fn un_metier_sans_service_garde_sa_memoire_de_service_au_defaut() {
        let mut saved = Saved::with_job(Job::Builder);
        saved.job_ai(saved.job);

        assert_eq!(
            saved.service_memory.healer,
            crate::ai_work_12::HealerMemory::default(),
            "le tick du constructeur ne pose aucun patient"
        );
        assert_eq!(
            saved.service_memory.enchanter,
            crate::ai_work_12::EnchanterMemory::default()
        );
        assert_eq!(
            saved.service_memory.undertaker,
            crate::ai_work_12::UndertakerMemory::default()
        );

        let data = to_compound(&saved);
        assert!(
            data.get(&KEY_SERVICE_MEMORY.into()).is_none(),
            "un métier sans service n'écrit rien sous {KEY_SERVICE_MEMORY}"
        );
        assert_eq!(
            from_compound(&data).service_memory.healer.current_patient,
            None,
            "et la relecture rend le défaut"
        );
    }
}

#[cfg(test)]
mod school_memory_tests {
    use super::*;

    /// Le siège de l'écolier posé par le passage précédent.
    fn seat() -> crate::ai::Pos {
        crate::ai::Pos::new(3, 64, 3)
    }

    /// Une leçon d'écolier en cours : siège choisi, assis depuis 5 secondes
    /// d'une leçon de 90 — ni `NeedsSeat` ni finie.
    fn pupil_lesson() -> PupilMemory {
        PupilMemory {
            study_pos: Some(seat()),
            sitting_ticks: 5,
            max_sitting_ticks: 90,
            riding: true,
        }
    }

    /// **Les deux mémoires d'école traversent le compound.** [`to_compound`]
    /// écrit la mémoire d'étude sous [`KEY_STUDY_MEMORY`] et celle de
    /// l'écolier sous [`KEY_PUPIL_MEMORY`] via leurs codecs, et
    /// [`from_compound`] les rend à l'identique — la `base` d'étude recopiée
    /// depuis la mémoire déjà persistée sous [`KEY_MEMORY`], jamais depuis le
    /// compound d'étude qui ne la porte pas.
    #[test]
    fn les_memoires_d_ecole_survivent_a_un_aller_retour_dans_le_compound() {
        let mut pupil = Saved::with_job(Job::Pupil);
        pupil.pupil_memory = pupil_lesson();

        let data = to_compound(&pupil);
        assert!(
            matches!(data.get(&KEY_PUPIL_MEMORY.into()), Some(Tag::Compound(_))),
            "la mémoire de l'écolier tient dans le sous-compound de {KEY_PUPIL_MEMORY}"
        );
        assert_eq!(
            from_compound(&data).pupil_memory,
            pupil_lesson(),
            "le siège et les secondes assis se relisent à l'identique"
        );

        let mut student = Saved::with_job(Job::Student);
        student.memory.delay = 7;
        student.study_memory = StudyMemory {
            base: student.memory,
            study_pos: Some(seat()),
            walk_delay: 40,
        };

        let data = to_compound(&student);
        assert!(
            matches!(
                data.get(&KEY_STUDY_MEMORY.into()),
                Some(Tag::Compound(_))
            ),
            "la mémoire d'étude tient dans le sous-compound de {KEY_STUDY_MEMORY}"
        );

        let back = from_compound(&data);
        assert_eq!(back.study_memory.walk_delay, 40);
        assert_eq!(back.study_memory.study_pos, Some(seat()));
        assert_eq!(
            back.study_memory.base, back.memory,
            "la base se recopie depuis la mémoire persistée sous {KEY_MEMORY}"
        );
        assert_eq!(back.study_memory.base.delay, 7);
    }

    /// **Un compound d'avant ce ticket.** Sans [`KEY_STUDY_MEMORY`] ni
    /// [`KEY_PUPIL_MEMORY`] — ou avec des valeurs illisibles ou d'une version
    /// inconnue — les deux mémoires d'école repartent au défaut, sans
    /// panique : c'est le citoyen d'avant ce ticket, jamais un refus.
    #[test]
    fn un_compound_sans_les_cles_d_ecole_rend_les_memoires_par_defaut() {
        let old = Compound::from([(KEY_STATE.into(), Tag::String("IDLE".into()))]);
        let back = from_compound(&old);
        assert_eq!(back.pupil_memory, PupilMemory::default());
        assert_eq!(back.study_memory, StudyMemory::default());
        assert_eq!(back.study_memory.base, back.memory);

        let broken = Compound::from([
            (KEY_PUPIL_MEMORY.into(), Tag::Int(3)),
            (KEY_STUDY_MEMORY.into(), Tag::Int(3)),
        ]);
        let back = from_compound(&broken);
        assert_eq!(
            back.pupil_memory,
            PupilMemory::default(),
            "illisible, la mémoire de l'écolier repart au défaut"
        );
        assert_eq!(
            back.study_memory,
            StudyMemory::default(),
            "illisible, la mémoire d'étude repart au défaut"
        );

        let future = Compound::from([
            (
                KEY_PUPIL_MEMORY.into(),
                Tag::Compound(Compound::from([("version".into(), Tag::Int(99))])),
            ),
            (
                KEY_STUDY_MEMORY.into(),
                Tag::Compound(Compound::from([("version".into(), Tag::Int(99))])),
            ),
        ]);
        let back = from_compound(&future);
        assert_eq!(
            back.pupil_memory,
            PupilMemory::default(),
            "une version inconnue du codec repart au défaut, sans refus"
        );
        assert_eq!(back.study_memory, StudyMemory::default());
    }

    /// **Pas de fuite vers les autres métiers.** Un `Saved` de constructeur —
    /// ni étudiant ni écolier — garde ses deux mémoires d'école au défaut
    /// après un passage, et n'écrit rien sous [`KEY_STUDY_MEMORY`] ni
    /// [`KEY_PUPIL_MEMORY`] : les clés n'y sont même pas, et la relecture rend
    /// le défaut.
    #[test]
    fn un_metier_sans_ecole_garde_ses_memoires_d_ecole_au_defaut() {
        let mut saved = Saved::with_job(Job::Builder);
        saved.job_ai(saved.job);

        assert_eq!(saved.pupil_memory, PupilMemory::default());
        assert_eq!(saved.study_memory, StudyMemory::default());

        let data = to_compound(&saved);
        assert!(
            data.get(&KEY_PUPIL_MEMORY.into()).is_none(),
            "un métier sans école n'écrit rien sous {KEY_PUPIL_MEMORY}"
        );
        assert!(
            data.get(&KEY_STUDY_MEMORY.into()).is_none(),
            "un métier sans école n'écrit rien sous {KEY_STUDY_MEMORY}"
        );
        let back = from_compound(&data);
        assert_eq!(back.pupil_memory, PupilMemory::default());
        assert_eq!(back.study_memory, StudyMemory::default());
    }

    /// **Le siège et le budget survivent aux passages.** Un `Saved` d'écolier
    /// dont la mémoire porte un siège et 5 secondes assises, et un `Saved`
    /// d'étudiant dont le budget de marche est à 40, rendent les mêmes
    /// valeurs après deux passages — chaque passage reconstruisant sa table
    /// via [`JobAi::at_with_counters`] ([`Saved::job_ai_reporting`]) : sans la
    /// recopie dans la table neuve ([`JobAi::set_pupil_memory`] /
    /// [`JobAi::set_study_memory`]) et la relecture après le tick, la scène
    /// repartirait au défaut et écraserait la mémoire portée par `Saved`.
    #[test]
    fn le_siege_et_le_budget_survivent_aux_passages() {
        let mut pupil = Saved::with_job(Job::Pupil);
        pupil.pupil_memory = pupil_lesson();

        pupil.job_ai(pupil.job);
        assert_eq!(
            pupil.pupil_memory,
            pupil_lesson(),
            "le siège et les secondes assis du passage N sont relus de la table"
        );
        pupil.job_ai(pupil.job);
        assert_eq!(
            pupil.pupil_memory,
            pupil_lesson(),
            "le passage N+1, sur une table reconstruite, retrouve le même siège"
        );

        let mut student = Saved::with_job(Job::Student);
        student.study_memory.walk_delay = 40;
        student.study_memory.study_pos = Some(seat());

        student.job_ai(student.job);
        assert_eq!(
            student.study_memory.walk_delay, 40,
            "le budget de marche du passage N est relu de la table"
        );
        assert_eq!(student.study_memory.study_pos, Some(seat()));
        student.job_ai(student.job);
        assert_eq!(
            student.study_memory.walk_delay, 40,
            "le passage N+1, sur une table reconstruite, retrouve le même budget"
        );
        assert_eq!(student.study_memory.study_pos, Some(seat()));
    }

    /// **La leçon progresse d'une table à l'autre.** [`JobAi::set_pupil_memory`]
    /// remet la mémoire du passage précédent à une table neuve, le tick la
    /// sème dans sa scène d'écolier et fait avancer les secondes assis ;
    /// [`JobAi::pupil_memory`] rend la progression, qu'une seconde table
    /// reconstruite — nourrie de la relecture — fait avancer encore. Sans le
    /// semage, `study` repartirait sans siège (`NeedsSeat`) et les secondes
    /// resteraient à zéro à chaque table.
    #[test]
    fn la_lecon_de_l_ecolier_progresse_d_une_table_a_l_autre() {
        // Les faits par défaut de la branche écolier disent l'élève arrivé à
        // son siège : tické assez longtemps, `study` incrémente les secondes.
        fn tick_until_pupil_sits_longer(ai: &mut JobAi, than: u32) {
            for _ in 0..80 {
                if ai.pupil_memory().sitting_ticks > than {
                    return;
                }
                let mut scene = ai.scene(WorldFacts::default());
                ai.tick(&mut scene);
            }
        }

        let mut ai = JobAi::for_job(Job::Pupil).expect("l'écolier a une table");
        ai.set_pupil_memory(pupil_lesson());
        tick_until_pupil_sits_longer(&mut ai, 5);
        assert_eq!(
            ai.pupil_memory().study_pos,
            Some(seat()),
            "le siège semé tient pendant la leçon"
        );
        let sat = ai.pupil_memory().sitting_ticks;
        assert!(sat > 5, "les secondes assis ont avancé : {sat} > 5");

        let mut rebuilt = JobAi::for_job(Job::Pupil).expect("l'écolier a une table");
        rebuilt.set_pupil_memory(ai.pupil_memory());
        tick_until_pupil_sits_longer(&mut rebuilt, sat);
        assert_eq!(rebuilt.pupil_memory().study_pos, Some(seat()));
        assert!(
            rebuilt.pupil_memory().sitting_ticks > sat,
            "la table reconstruite reprend la leçon où l'autre l'a laissée"
        );
    }

    /// **Le budget de marche progresse d'une table à l'autre.**
    /// [`JobAi::set_study_memory`] remet la mémoire du passage précédent à une
    /// table neuve, le tick la sème dans sa scène d'étudiant et fait monter le
    /// budget ; [`JobAi::study_memory`] rend la progression, qu'une seconde
    /// table reconstruite — nourrie de la relecture — fait monter encore.
    /// Sans le semage, le budget repartirait de zéro à chaque table et
    /// n'expirerait jamais.
    #[test]
    fn le_budget_de_marche_de_l_etudiant_progresse_d_une_table_a_l_autre() {
        // Les faits par défaut disent l'étudiant à sa hutte mais pas à son
        // étagère : chaque passage de marche monte le budget de 20.
        fn tick_until_walk_delay_grows(ai: &mut JobAi, than: i32) {
            for _ in 0..80 {
                if ai.study_memory().walk_delay > than {
                    return;
                }
                let mut scene = ai.scene(WorldFacts::default());
                ai.tick(&mut scene);
            }
        }

        let mut ai = JobAi::for_job(Job::Student).expect("l'étudiant a une table");
        ai.set_study_memory(StudyMemory::default());
        tick_until_walk_delay_grows(&mut ai, 0);
        let walked = ai.study_memory().walk_delay;
        assert!(walked > 0, "le budget de marche a monté : {walked} > 0");
        let shelf = ai.study_memory().study_pos;
        assert!(shelf.is_some(), "l'étagère choisie est retenue");

        let mut rebuilt = JobAi::for_job(Job::Student).expect("l'étudiant a une table");
        rebuilt.set_study_memory(ai.study_memory());
        tick_until_walk_delay_grows(&mut rebuilt, walked);
        assert_eq!(
            rebuilt.study_memory().study_pos, shelf,
            "la table reconstruite retrouve l'étagère du passage précédent"
        );
        assert!(
            rebuilt.study_memory().walk_delay > walked,
            "la table reconstruite reprend le budget où l'autre l'a laissé"
        );
    }
}

#[cfg(test)]
mod dug_effect_tests {
    use super::*;

    use mod_api::__private::game::{BackendMutRefOf, BackendRefOf};
    use mod_api::{
        Backend, BackendMut, BackendMutRef, BackendRef, BlockKey, EntityRef, Host, ItemStack,
        LevelRef, PlayerRef, StackWriteError,
    };

    /// Un hôte de test minimal pour l'exécuteur du `Dug` : `FakeHost` suit
    /// le défaut paniquant du SDK pour `level_destroy_block` et aucun
    /// `Call` ne nomme cet appel (`src/harness/calls.rs` est fermé, et
    /// `src/harness/` est hors du périmètre de ce ticket) — le double
    /// délègue donc tout au `FakeHost` intérieur (résolution du niveau et
    /// journal compris, sur le squelette de `SanteHost`,
    /// `citizen_tests.rs`) et ne note que les blocs détruits
    /// (`destroyed`, position et les deux drapeaux `drop`/`collect`).
    struct DugHost {
        inner: crate::harness::FakeHost,
        destroyed: Vec<([i32; 3], bool, bool)>,
    }

    impl DugHost {
        fn new() -> DugHost {
            DugHost {
                inner: crate::harness::FakeHost::new(),
                destroyed: Vec::new(),
            }
        }
    }

    impl mod_api::prelude::EntitiesHost for DugHost {
        fn entity(&self, id: u32) -> Option<EntityRef> {
            <crate::harness::FakeHost as mod_api::prelude::EntitiesHost>::entity(
                &self.inner, id,
            )
        }

        fn level(&self, dimension: &str) -> Option<LevelRef> {
            <crate::harness::FakeHost as mod_api::prelude::EntitiesHost>::level(
                &self.inner, dimension,
            )
        }
    }

    /// Les lectures de niveau que le faux monde sait rendre, déléguées telles
    /// quelles (journal compris) : le trait composé `Backend` exige
    /// `LevelsBackend` même quand `impl_backend_areas!` saute l'aire `levels`
    /// (`except(levels)` ci-dessous) — sans cette implémentation, la porte
    /// échoue sur `DugHost: LevelsBackend is not satisfied` (le geste de
    /// `SanteHost`, `citizen_tests.rs:224-288`). Les lectures que le faux
    /// monde ne rend pas gardent le défaut paniquant du SDK, comme lui-même
    /// (`src/harness/host.rs:4-12`) : rien ici ne les exerce.
    impl mod_api::prelude::LevelsBackend for DugHost {
        fn level_block(&self, level: LevelRef, pos: [i32; 3]) -> Option<BlockKey> {
            <crate::harness::FakeHost as mod_api::prelude::LevelsBackend>::level_block(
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

        fn level_all_entities(&self, level: LevelRef) -> Option<Vec<EntityRef>> {
            <crate::harness::FakeHost as mod_api::prelude::LevelsBackend>::level_all_entities(
                &self.inner, level,
            )
        }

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

        fn level_online_players(&self, level: LevelRef) -> Option<Vec<PlayerRef>> {
            <crate::harness::FakeHost as mod_api::prelude::LevelsBackend>::level_online_players(
                &self.inner, level,
            )
        }
    }

    /// Le bloc cassé par l'exécuteur : noté dans [`DugHost::destroyed`],
    /// rendu « cassé, rien lâché » — ce que le faux monde rendrait pour un
    /// bloc sans butin.
    impl mod_api::prelude::LevelsBackendMut for DugHost {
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

    impl mod_api::LevelHost for DugHost {}

    impl Host for DugHost {
        fn backend(&self) -> Option<BackendRef<'_>> {
            Some(<BackendRef<'_> as BackendRefOf<'_>>::of(self))
        }
    }

    impl ServerHost for DugHost {
        fn backend_mut(&mut self) -> Option<BackendMutRef<'_>> {
            Some(<BackendMutRef<'_> as BackendMutRefOf<'_>>::of(self))
        }
    }

    impl Backend for DugHost {}
    impl BackendMut for DugHost {}

    mod_api::impl_host_areas!(DugHost, except(entities));
    mod_api::impl_server_host_areas!(DugHost);
    mod_api::impl_backend_areas!(DugHost, except(levels));
    mod_api::impl_backend_mut_areas!(DugHost, except(levels));

    /// **`Effect::Dug` casse le bloc de sa tombe sur l'hôte, une fois.** La
    /// vraie table du croque-mort est tiquée (`JobAi::tick`, le chemin de
    /// production) jusqu'à ce que son `Outcome.effects` porte le `Dug` ;
    /// drainé comme le fait le site (`job_ai_reporting`, sur
    /// `&outcome.effects`), il est passé à `destroy_dug_graves` — et le
    /// double enregistre un seul `destroy_block` à la tombe, items lâchés,
    /// pas de collecte. Les faits de tombe sont armés sur la scène gardée
    /// (`service_scene_mut`, le geste du guérisseur) : fait de fixture,
    /// dit comme tel — aucun producteur ne mesure encore `UndertakerFacts`
    /// en production (suivi au rapport du ticket). Le tirage de
    /// résurrection est posé à `1.0`, au-dessus du plafond de chance
    /// (`MAX_RESURRECTION_CHANCE` = 0,025) : l'échec est certain et le
    /// chemin va à `DigGrave`.
    #[test]
    fn un_dug_casse_le_bloc_de_la_tombe_sur_l_hote() {
        let hut = crate::ai::Pos::new(10, 64, -10);
        let grave = crate::ai::Pos::new(12, 64, -8);
        let mut world = WorldFacts::new();
        world.worker.at = hut;
        world.worker.hired = true;
        world.building.position = hut;
        world.building.exists = true;
        world.building.level = 1;
        let mut ai = JobAi::for_job(Job::Undertaker).expect("le croque-mort est porté");
        let mut scene = ai.scene(world);
        let mut effects = Vec::new();
        for _ in 0..1000 {
            let outcome = ai.tick(&mut scene);
            if let Some(kept) = ai.service_scene_mut() {
                if let crate::ai_work_12::ServiceJob::Undertaker(facts) = &mut kept.job {
                    facts.grave_to_work_on = Some(grave);
                    facts.grave_is_grave = true;
                    facts.grave_empty = true;
                    facts.at_grave = true;
                    facts.dig_done = true;
                    facts.shovel_missing = false;
                    facts.mana_level = crate::ai_work_12::undertaker::EFFORT_RESURRECT;
                    facts.resurrect_roll = 1.0;
                }
            }
            if outcome
                .effects
                .iter()
                .any(|effect| matches!(effect, crate::ai_work_12::Effect::Dug { .. }))
            {
                effects = outcome.effects;
                break;
            }
        }
        assert!(
            effects.contains(&crate::ai_work_12::Effect::Dug {
                at: grave,
                xp: crate::ai_work_12::undertaker::XP_PER_DIG,
            }),
            "la table du croque-mort a tiré le `Dug` à la tombe, lu {effects:?}"
        );

        let mut host = DugHost::new();
        destroy_dug_graves(&mut host, "minecraft:overworld", &effects);
        assert_eq!(
            host.destroyed,
            vec![([grave.x, grave.y, grave.z], true, false)],
            "un seul bloc détruit, à la tombe, items lâchés et non collectés"
        );
    }

    /// **Un tick non-service ne touche pas l'hôte.** La branche éducation
    /// (enseignant) rend une liste d'effets vide sur l'`Outcome` ; passée à
    /// l'exécuteur comme le fait le site, elle ne détruit rien — et le
    /// niveau n'est même pas résolu : le journal du faux monde reste vide.
    #[test]
    fn un_tick_non_service_ne_touche_pas_l_hote() {
        let mut ai = JobAi::for_job(Job::Teacher).expect("l'enseignant est porté");
        let mut scene = ai.scene(WorldFacts::new());
        let outcome = ai.tick(&mut scene);
        assert!(
            outcome.effects.is_empty(),
            "branche non-service : liste vide, lu {:?}",
            outcome.effects
        );

        let mut host = DugHost::new();
        destroy_dug_graves(&mut host, "minecraft:overworld", &outcome.effects);
        assert!(
            host.destroyed.is_empty(),
            "aucun bloc détruit sur une liste vide, lu {:?}",
            host.destroyed
        );
        assert!(
            host.inner.calls().is_empty(),
            "l'hôte n'est pas touché, pas même résolu : {:?}",
            host.inner.calls()
        );
    }
}

#[cfg(test)]
mod worker_effect_tests {
    use super::*;

    use mod_api::__private::game::{BackendMutRefOf, BackendRefOf};
    use mod_api::{
        Backend, BackendMut, BackendMutRef, BackendRef, BlockKey, EntityRef, Hand, Host,
        ItemStack, LegacyRandom, LevelRef, LivingRef, MobRef, PlayerRef, StackWriteError,
    };

    /// Un hôte de test pour [`execute_worker_effects`] : `FakeHost` n'a ni
    /// `living`/`living_set_hand_item` ni le flot aléatoire du niveau
    /// (`level_random`/`level_set_random`) — le double délègue tout le reste
    /// au `FakeHost` intérieur (résolution d'entité et de niveau, marche
    /// journalisée comprise, sur le squelette de `DugHost`) et ne note que
    /// les mains vidées (`hand_clears` : entité, main, pile « vide » ou non —
    /// aucun `Call` ne nomme cet appel, `src/harness/calls.rs` est fermé).
    /// Le flot du niveau est un `LegacyRandom` de graine fixe, gardé en
    /// réserve comme le jeu garde le sien : `level_random` le rend en copie,
    /// `level_set_random` le range — le geste de `LevelRef::with_random`.
    struct EffectHost {
        inner: crate::harness::FakeHost,
        hand_clears: Vec<(u32, Hand, bool)>,
        random: Option<LegacyRandom>,
    }

    impl EffectHost {
        fn new() -> EffectHost {
            EffectHost {
                inner: crate::harness::FakeHost::new(),
                hand_clears: Vec::new(),
                random: Some(LegacyRandom::new(42)),
            }
        }

        fn spawn(&mut self, id: u32) {
            self.inner.level.spawn(id, crate::citizen::KIND, Vec::new());
        }

        fn path(&self, id: u32) -> Option<([f64; 3], f64)> {
            self.inner.level.mob(id).and_then(|mob| mob.path)
        }
    }

    impl mod_api::prelude::EntitiesHost for EffectHost {
        fn entity(&self, id: u32) -> Option<EntityRef> {
            <crate::harness::FakeHost as mod_api::prelude::EntitiesHost>::entity(
                &self.inner, id,
            )
        }

        fn level(&self, dimension: &str) -> Option<LevelRef> {
            <crate::harness::FakeHost as mod_api::prelude::EntitiesHost>::level(
                &self.inner, dimension,
            )
        }
    }

    /// Le vivant du faux monde, comme `SanteHost` : un mob présent a un
    /// vivant de même entité, absent rien — sans journaliser (aucun `Call`
    /// ne nomme cette résolution).
    impl mod_api::prelude::LivingHost for EffectHost {
        fn living(&self, entity: EntityRef) -> Option<LivingRef> {
            self.inner
                .level
                .mob(entity.id())
                .map(|_| LivingRef::new(entity))
        }
    }

    impl mod_api::prelude::MobsHost for EffectHost {
        fn mob(&self, entity: EntityRef) -> Option<MobRef> {
            <crate::harness::FakeHost as mod_api::prelude::MobsHost>::mob(&self.inner, entity)
        }
    }

    /// Les lectures de niveau que le faux monde sait rendre, déléguées telles
    /// quelles (journal compris) — le geste de `DugHost` — plus le flot
    /// aléatoire gardé en réserve : `level_random` le rend en copie, le
    /// tirage de `Wander` y pioche via `with_random`.
    impl mod_api::prelude::LevelsBackend for EffectHost {
        fn level_block(&self, level: LevelRef, pos: [i32; 3]) -> Option<BlockKey> {
            <crate::harness::FakeHost as mod_api::prelude::LevelsBackend>::level_block(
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

        fn level_all_entities(&self, level: LevelRef) -> Option<Vec<EntityRef>> {
            <crate::harness::FakeHost as mod_api::prelude::LevelsBackend>::level_all_entities(
                &self.inner, level,
            )
        }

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

        fn level_online_players(&self, level: LevelRef) -> Option<Vec<PlayerRef>> {
            <crate::harness::FakeHost as mod_api::prelude::LevelsBackend>::level_online_players(
                &self.inner, level,
            )
        }

        fn level_random(&self, _level: LevelRef) -> Option<LegacyRandom> {
            self.random.clone()
        }
    }

    impl mod_api::prelude::LevelsBackendMut for EffectHost {
        fn level_set_random(&mut self, _level: LevelRef, random: LegacyRandom) -> bool {
            self.random = Some(random);
            true
        }
    }

    /// La main vidée par l'exécuteur : notée dans [`EffectHost::hand_clears`]
    /// (entité, main, pile absente ou non), rendue « posée ».
    impl mod_api::prelude::LivingBackendMut for EffectHost {
        fn living_set_hand_item(
            &mut self,
            living: LivingRef,
            hand: Hand,
            stack: Option<ItemStack>,
        ) -> Result<bool, StackWriteError> {
            self.hand_clears
                .push((living.entity().id(), hand, stack.is_none()));
            Ok(true)
        }
    }

    /// La marche délègue au faux monde : elle y est journalisée
    /// (`Call::MoveTo`) et posée sur le mob (`FakeMob::path`), comme chez
    /// `SanteHost`.
    impl mod_api::prelude::MobsBackendMut for EffectHost {
        fn mob_move_to(&mut self, mob: MobRef, at: [f64; 3], speed: f64) -> bool {
            <crate::harness::FakeHost as mod_api::prelude::MobsBackendMut>::mob_move_to(
                &mut self.inner, mob, at, speed,
            )
        }
    }

    impl mod_api::LevelHost for EffectHost {}

    impl Host for EffectHost {
        fn backend(&self) -> Option<BackendRef<'_>> {
            Some(<BackendRef<'_> as BackendRefOf<'_>>::of(self))
        }
    }

    impl ServerHost for EffectHost {
        fn backend_mut(&mut self) -> Option<BackendMutRef<'_>> {
            Some(<BackendMutRef<'_> as BackendMutRefOf<'_>>::of(self))
        }
    }

    impl Backend for EffectHost {}
    impl BackendMut for EffectHost {}

    mod_api::impl_host_areas!(EffectHost, except(entities, living, mobs));
    mod_api::impl_server_host_areas!(EffectHost);
    mod_api::impl_backend_areas!(EffectHost, except(levels));
    mod_api::impl_backend_mut_areas!(EffectHost, except(levels, living, mobs));

    /// **`WalkToHut` marche vers la position de la hutte portée.** L'entité
    /// tickée reçoit un seul `move_to`, à la position de `Saved::hut_pos`
    /// et à la vitesse du citoyen.
    #[test]
    fn walk_to_hut_marche_vers_la_position_de_la_hutte() {
        let mut host = EffectHost::new();
        host.spawn(7);
        execute_worker_effects(
            &mut host,
            "minecraft:overworld",
            Some(7),
            Some([10, 64, -10]),
            crate::ai::Pos::new(0, 64, 0),
            &[crate::ai_work_12::Effect::WalkToHut],
        );
        assert_eq!(
            host.path(7),
            Some(([10.0, 64.0, -10.0], crate::citizen::SPEED)),
            "une seule marche, vers la hutte portée, à la vitesse du citoyen"
        );
    }

    /// **`EmptyMainHand` vide la main principale.** Le vivant de l'entité
    /// tickée reçoit un seul `set_hand_item(Hand::Main, None)`.
    #[test]
    fn empty_main_hand_vide_la_main_principale() {
        let mut host = EffectHost::new();
        host.spawn(7);
        execute_worker_effects(
            &mut host,
            "minecraft:overworld",
            Some(7),
            None,
            crate::ai::Pos::new(0, 64, 0),
            &[crate::ai_work_12::Effect::EmptyMainHand],
        );
        assert_eq!(
            host.hand_clears,
            vec![(7, Hand::Main, true)],
            "la main principale de l'entité tickée, vidée une fois"
        );
        assert_eq!(host.path(7), None, "aucune marche n'est poussée");
    }

    /// **`Wander` marche dans le rayon tiré autour du citoyen.** La
    /// destination est tirée sur le flot du niveau : à ±10 blocs en x/z de
    /// la position de la scène, dans le rayon du payload ; y inchangé.
    #[test]
    fn wander_marche_dans_le_rayon_tire_autour_du_citoyen() {
        let origin = crate::ai::Pos::new(3, 64, -2);
        let mut host = EffectHost::new();
        host.spawn(7);
        execute_worker_effects(
            &mut host,
            "minecraft:overworld",
            Some(7),
            None,
            origin,
            &[crate::ai_work_12::Effect::Wander { range: 10 }],
        );
        let (at, speed) = host
            .path(7)
            .expect("la flânerie pousse une marche sur l'entité tickée");
        assert_eq!(speed, crate::citizen::SPEED, "vitesse du citoyen");
        assert!(
            (at[0] - f64::from(origin.x)).abs() <= 10.0,
            "x tiré dans le rayon, lu {at:?}"
        );
        assert_eq!(at[1], f64::from(origin.y), "y inchangé, lu {at:?}");
        assert!(
            (at[2] - f64::from(origin.z)).abs() <= 10.0,
            "z tiré dans le rayon, lu {at:?}"
        );
    }

    /// **Aucun autre variant n'est exécuté.** Un `Say` passé à l'exécuteur
    /// comme le fait le site ne touche pas l'hôte : pas même une résolution
    /// d'entité dans le journal du faux monde.
    #[test]
    fn un_autre_variant_ne_touche_pas_l_hote() {
        let mut host = EffectHost::new();
        host.spawn(7);
        execute_worker_effects(
            &mut host,
            "minecraft:overworld",
            Some(7),
            Some([10, 64, -10]),
            crate::ai::Pos::new(0, 64, 0),
            &[crate::ai_work_12::Effect::Say { key: "say" }],
        );
        assert_eq!(host.path(7), None, "aucune marche");
        assert!(host.hand_clears.is_empty(), "aucune main vidée");
        assert!(
            host.inner.calls().is_empty(),
            "l'hôte n'est pas touché, pas même résolu : {:?}",
            host.inner.calls()
        );
    }

    /// **Sans entité, rien ne se joue — et rien ne panique.** `None` (l'appel
    /// hors hook) laisse le journal vide, pas même une résolution ; un id
    /// absent du monde est passé sous silence, sans marche ni main vidée.
    #[test]
    fn sans_entite_rien_ne_se_joue() {
        let effects = [
            crate::ai_work_12::Effect::WalkToHut,
            crate::ai_work_12::Effect::Wander { range: 10 },
            crate::ai_work_12::Effect::EmptyMainHand,
        ];
        let mut host = EffectHost::new();
        host.spawn(7);
        execute_worker_effects(
            &mut host,
            "minecraft:overworld",
            None,
            Some([10, 64, -10]),
            crate::ai::Pos::new(0, 64, 0),
            &effects,
        );
        assert!(
            host.inner.calls().is_empty(),
            "sans entité, l'hôte n'est pas touché : {:?}",
            host.inner.calls()
        );
        assert_eq!(host.path(7), None, "aucune marche sans entité");
        assert!(host.hand_clears.is_empty(), "aucune main vidée sans entité");

        execute_worker_effects(
            &mut host,
            "minecraft:overworld",
            Some(99),
            Some([10, 64, -10]),
            crate::ai::Pos::new(0, 64, 0),
            &effects,
        );
        assert_eq!(host.path(7), None, "aucune marche pour un id absent");
        assert!(host.hand_clears.is_empty(), "aucune main vidée pour un id absent");
    }

    /// **Sans hôte, le tick de l'enchanteur passe et ne panique pas.** Le
    /// chemin hors hook (`Saved::job_ai`, entité `None`) garde sa liste
    /// d'effets sans rien jouer : `job_ai_reporting` ne rend l'exécuteur
    /// que sous `if let Some(host)`.
    #[test]
    fn sans_hote_le_tick_passe_sans_rien_jouer() {
        let mut saved = Saved::new();
        let step = saved.job_ai(Some(Job::Enchanter));
        assert!(
            matches!(step, JobAiStep::Ticked(_)),
            "le tick hors hook aboutit, lu {step:?}"
        );
    }
}

#[cfg(test)]
mod harvest_effect_tests {
    use super::*;

    use crate::ai_work_08::{
        AgriAi, AgriScene, AgriTrade, AgriWork, FloristFacts, GoalAnswers, PlantGround,
    };
    use mod_api::__private::game::{BackendMutRefOf, BackendRefOf};
    use mod_api::{
        Backend, BackendMut, BackendMutRef, BackendRef, BlockKey, EntityRef, Host, ItemStack,
        LevelRef, PlayerRef, StackWriteError,
    };

    /// Un hôte de test minimal pour l'exécuteur du `Harvest`, sur le
    /// squelette de `DugHost` : `FakeHost` suit le défaut paniquant du SDK
    /// pour `level_destroy_block` — le double délègue tout au `FakeHost`
    /// intérieur (résolution du niveau et journal compris) et ne note que
    /// les blocs détruits (`destroyed`, position, les drapeaux
    /// `drop`/`collect` et l'absence d'outil).
    struct HarvestHost {
        inner: crate::harness::FakeHost,
        destroyed: Vec<([i32; 3], bool, bool, bool)>,
    }

    impl HarvestHost {
        fn new() -> HarvestHost {
            HarvestHost {
                inner: crate::harness::FakeHost::new(),
                destroyed: Vec::new(),
            }
        }
    }

    impl mod_api::prelude::EntitiesHost for HarvestHost {
        fn entity(&self, id: u32) -> Option<EntityRef> {
            <crate::harness::FakeHost as mod_api::prelude::EntitiesHost>::entity(
                &self.inner, id,
            )
        }

        fn level(&self, dimension: &str) -> Option<LevelRef> {
            <crate::harness::FakeHost as mod_api::prelude::EntitiesHost>::level(
                &self.inner, dimension,
            )
        }
    }

    /// Les lectures de niveau déléguées au faux monde intérieur, comme
    /// `DugHost` : le trait composé `Backend` exige `LevelsBackend` même
    /// quand `impl_backend_areas!` saute l'aire `levels`.
    impl mod_api::prelude::LevelsBackend for HarvestHost {
        fn level_block(&self, level: LevelRef, pos: [i32; 3]) -> Option<BlockKey> {
            <crate::harness::FakeHost as mod_api::prelude::LevelsBackend>::level_block(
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

        fn level_all_entities(&self, level: LevelRef) -> Option<Vec<EntityRef>> {
            <crate::harness::FakeHost as mod_api::prelude::LevelsBackend>::level_all_entities(
                &self.inner, level,
            )
        }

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

        fn level_online_players(&self, level: LevelRef) -> Option<Vec<PlayerRef>> {
            <crate::harness::FakeHost as mod_api::prelude::LevelsBackend>::level_online_players(
                &self.inner, level,
            )
        }
    }

    /// Le bloc cassé par l'exécuteur : noté dans [`HarvestHost::destroyed`],
    /// rendu « cassé, rien lâché ».
    impl mod_api::prelude::LevelsBackendMut for HarvestHost {
        fn level_destroy_block(
            &mut self,
            _level: LevelRef,
            pos: [i32; 3],
            drop: bool,
            tool: Option<&ItemStack>,
            collect: bool,
        ) -> Result<Option<Vec<ItemStack>>, StackWriteError> {
            self.destroyed.push((pos, drop, tool.is_none(), collect));
            Ok(Some(Vec::new()))
        }
    }

    impl mod_api::LevelHost for HarvestHost {}

    impl Host for HarvestHost {
        fn backend(&self) -> Option<BackendRef<'_>> {
            Some(<BackendRef<'_> as BackendRefOf<'_>>::of(self))
        }
    }

    impl ServerHost for HarvestHost {
        fn backend_mut(&mut self) -> Option<BackendMutRef<'_>> {
            Some(<BackendMutRef<'_> as BackendMutRefOf<'_>>::of(self))
        }
    }

    impl Backend for HarvestHost {}
    impl BackendMut for HarvestHost {}

    mod_api::impl_host_areas!(HarvestHost, except(entities));
    mod_api::impl_server_host_areas!(HarvestHost);
    mod_api::impl_backend_areas!(HarvestHost, except(levels));
    mod_api::impl_backend_mut_areas!(HarvestHost, except(levels));

    /// **`AgriWork::Harvest` casse le bloc de la fleur sur l'hôte, une
    /// fois.** Le `Harvest` ne peut pas naître sous `JobAi::tick`, qui
    /// mesure l'arrivée mais laisse `mined: false`
    /// (`measured_answers`, `src/ai_work_08/facts.rs:554`) — même limite
    /// que le test du tampon dans `src/ai/worker.rs`. Le scénario tique
    /// donc la vraie machine publique du fleuriste (`AgriAi::new`) avec
    /// des réponses `broken()` jusqu'à ce que son `AgriOutcome` porte le
    /// `Harvest` ; drainés comme le fait le site (`job_ai_reporting`, sur
    /// `take_agri_works()`), ses ordres sont passés à l'exécuteur — et le
    /// double enregistre un seul `destroy_block` à la fleur, items
    /// lâchés, main vide, pas de collecte.
    #[test]
    fn un_harvest_casse_le_bloc_de_la_fleur_sur_l_hote() {
        let ground = crate::ai::Pos::new(1, 64, 1);
        let mut machine = AgriAi::new(AgriTrade::Florist);
        let mut scene = AgriScene::florist_with(
            WorldFacts::new(),
            FloristFacts::ready(1)
                .with_ground(PlantGround::with_flower(ground))
                .with_compost(2),
        );
        let mut works = Vec::new();
        for index in 0..30 {
            let answers = if index >= 7 {
                GoalAnswers::broken()
            } else if index >= 3 {
                GoalAnswers::arrived()
            } else {
                GoalAnswers::default()
            };
            let outcome = machine.tick(&mut scene, answers);
            if outcome
                .works
                .iter()
                .any(|work| matches!(work, AgriWork::Harvest { .. }))
            {
                works = outcome.works;
                break;
            }
        }
        assert!(
            works.contains(&AgriWork::Harvest {
                position: crate::ai::Pos::new(1, 65, 1),
                experience: crate::ai_work_08::florist::harvest_experience(),
            }),
            "la machine du fleuriste a tiré le `Harvest` au-dessus de la terre, lu {works:?}"
        );

        let mut host = HarvestHost::new();
        destroy_harvested_flowers(&mut host, "minecraft:overworld", &works);
        assert_eq!(
            host.destroyed,
            vec![([1, 65, 1], true, true, false)],
            "un seul bloc détruit, à la fleur, items lâchés, main vide et non collectés"
        );
    }

    /// **Un tick non-agri ne touche pas l'hôte.** Le mineur tourne sur la
    /// branche `gather`, qui ne remplit pas le tampon agri : drainé comme
    /// le fait le site, l'ordre est vide, et l'exécuteur ne détruit rien —
    /// le niveau n'est même pas résolu, le journal du faux monde reste
    /// vide.
    #[test]
    fn un_tick_non_agri_ne_touche_pas_l_hote() {
        let mut ai = JobAi::for_job(Job::Miner).expect("le mineur est porté");
        let mut scene = ai.scene(WorldFacts::new());
        ai.tick(&mut scene);
        let works = ai.take_agri_works();
        assert!(
            works.is_empty(),
            "un tick non-agri ne décide aucun ordre agricole, lu {works:?}"
        );

        let mut host = HarvestHost::new();
        destroy_harvested_flowers(&mut host, "minecraft:overworld", &works);
        assert!(
            host.destroyed.is_empty(),
            "aucun bloc détruit sur un tampon vide, lu {:?}",
            host.destroyed
        );
        assert!(
            host.inner.calls().is_empty(),
            "l'hôte n'est pas touché, pas même résolu : {:?}",
            host.inner.calls()
        );
    }

    /// **Aucun autre variant n'est exécuté.** `RequestCompost`, `Compost`
    /// et `RemovePlantableGround` passés à l'exécuteur ne cassent rien et
    /// ne touchent pas l'hôte : seul `Harvest` est joué par ce ticket.
    #[test]
    fn les_autres_variants_agri_ne_cassent_rien() {
        let at = crate::ai::Pos::new(3, 64, -2);
        let works = vec![
            AgriWork::RequestCompost { quantity: 16 },
            AgriWork::Compost {
                position: at,
                flower: "minecraft:poppy".to_owned(),
                chance: 0.5,
            },
            AgriWork::RemovePlantableGround { position: at },
        ];

        let mut host = HarvestHost::new();
        destroy_harvested_flowers(&mut host, "minecraft:overworld", &works);
        assert!(
            host.destroyed.is_empty(),
            "aucun bloc détruit hors `Harvest`, lu {:?}",
            host.destroyed
        );
        assert!(
            host.inner.calls().is_empty(),
            "l'hôte n'est pas touché, pas même résolu : {:?}",
            host.inner.calls()
        );
    }
}

/// Les cas du crédit de compétence de T-0387 vivent ici plutôt que dans
/// `citizen_tests.rs` : même précédent que les modules inline ci-dessus
/// (le ticket ne possède que `src/wire_tick/citizen.rs`).
#[cfg(test)]
mod dug_skill_credit_tests {
    use super::*;

    /// **Un `Effect::Dug { xp }` fait monter la compétence primaire du
    /// colon de `xp`, et pas l'XP de métier.** Le croque-mort creuse
    /// (`addXpToSkill(getPrimarySkill(), XP_PER_DIG, ...)`,
    /// `EntityAIWorkUndertaker.java:270`) : la branche `service` laisse
    /// `Effect::xp()` à 0,0 pour `Dug`, donc `scene.experience` — la somme
    /// que `credit_scene_experience` verse au métier sur le même tick —
    /// ne bouge pas ; le `(competence, xp)` drainé de la table
    /// (`JobAi::take_service_skill_xp`, la primaire des `skills_of`) est
    /// crédité en entier à la feuille par `skill::grant`, sans partage.
    #[test]
    fn un_dug_credite_la_force_sans_toucher_l_experience_de_metier() {
        let dug = crate::ai_work_12::Effect::Dug {
            at: crate::ai::Pos::new(3, 64, 3),
            xp: crate::jobs::kinds::service::XP_PER_DIG,
        };
        assert_eq!(
            dug.xp(),
            0.0,
            "`Effect::Dug` est exclu de l'XP de métier : `scene.experience` ne bouge pas sur le même tick"
        );
        let (primary, xp) = match &dug {
            crate::ai_work_12::Effect::Dug { xp, .. } => (
                crate::jobs::kinds::skills_of(Job::Undertaker)
                    .expect("le croque-mort a une table d'emploi")
                    .0,
                *xp,
            ),
            other => panic!("le scénario doit produire un `Dug`, pas {:?}", other),
        };
        assert_eq!(primary, Skill::Strength, "la primaire du croque-mort");

        let mut saved = Saved::new();
        // `experience()` est l'XP portée dans le niveau courant : depuis le
        // niveau 1, 7,5 franchit le niveau 2 et le reste (1,495) est porté.
        // Le delta qui compte est donc le total (paliers + porté).
        let total = |skills: &crate::entity::data::Skills| {
            crate::jobs::experience::total_xp_for_level(skills.level(Skill::Strength))
                + skills.experience(Skill::Strength)
        };
        let before = total(&saved.skills);
        saved.credit_skill_experience(&[(primary, xp)]);
        let gained = total(&saved.skills) - before;
        assert!(
            (gained - xp).abs() < 1e-9,
            "la Force gagne l'XP_PER_DIG du `Dug`, en entier : delta {gained}, attendu {xp}"
        );
        assert_eq!(
            saved.skills.level(Skill::Strength),
            2,
            "7,5 XP depuis le niveau 1 franchit le palier du niveau 2 (6,005)"
        );
        assert_eq!(
            saved.skills.experience(Skill::Mana),
            0.0,
            "la secondaire ne reçoit rien : pas de partage `xp_grant` pour un `Dug`"
        );
    }
}
