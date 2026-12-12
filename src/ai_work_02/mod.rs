//! Les buts d'IA du cuisinier, du teinturier et du concasseur : la machine à états de
//! chacun, ce qu'elle demande au monde, et pourquoi elle s'arrête.
//!
//! Java référence trois classes de `core/entity/ai/workers/crafting/` :
//!
//! | Métier | Classe Java | Lignes | Ce qu'elle ajoute |
//! | --- | --- | ---: | --- |
//! | cuisinier | `EntityAIWorkChef.java` | 50 | rien : deux noms de statistique (`:36-49`) |
//! | teinturier | `EntityAIWorkDyer.java` | 27 | rien : le bâtiment attendu (`:22-26`) |
//! | concasseur | `EntityAIWorkCrusher.java` | 251 | l'état `CRUSH`, un quota quotidien, deux méthodes surchargées |
//!
//! **Le cuisinier et le teinturier ne sont pas des cas particuliers.** Les deux
//! étendent `AbstractEntityAIRequestSmelter` (760 lignes) sans en surcharger une seule
//! méthode : leur but d'IA **est** la table du four, et leurs cinquante et vingt-sept
//! lignes ne changent que le bâtiment attendu et le nom de la statistique. C'est
//! pourquoi ce module porte [`smelter`] une fois et le donne aux deux, au lieu
//! d'écrire deux fichiers qui n'auraient rien à dire. Ce qui les distingue
//! réellement, ce sont leurs **compétences** — `Creativity`/`Knowledge` pour le
//! cuisinier, `Creativity`/`Dexterity` pour le teinturier
//! (`BuildingModules.java:451-457`, `:290-295`) — donc leurs durées de travail, et
//! c'est un test qui le montre.
//!
//! Le concasseur, lui, étend `AbstractEntityAICrafting` (785 lignes) et ajoute son
//! quota et son état de broyage. Il partage avec les deux autres **toute** la table
//! de l'atelier : `IDLE`, `START_WORKING`, `QUERY_ITEMS`, `GET_RECIPE`, `CRAFT`.
//!
//! ## La machine, et ce qu'elle est
//!
//! Une seule table par métier, sur le moteur [`crate::ai::state::Machine`] : trois
//! passes globales, puis la liste de l'état courant, et le premier qui tire arrête le
//! tick. `S` vaut [`WorkState`], `F` vaut [`Scene`].
//!
//! ```ignore
//! let mut ai = WorkAi::new(Trade::Chef);
//! let mut scene = Scene::chef(smelter_facts);
//! scene.memory.recipe = Some(recipe);
//! scene.craft.task_queue = 1;
//! scene.craft.current_task = true;
//! let outcome = ai.tick(&mut scene);
//! match (outcome.goal(), outcome.why_not()) {
//!     (WorkState::FillUpFurnaces, _) => /* remplir le four à memory.furnace_pos */,
//!     (_, Some(TradeRefusal::NoFurnaces)) => /* le joueur n'a posé aucun four */,
//!     _ => {}
//! }
//! ```
//!
//! ## Ce qui n'est pas ici, et pourquoi
//!
//! - **Aucun appel au monde.** Pas de `walkToBuilding`, pas de
//!   `FurnaceBlockEntity.getItem`, pas de `transferXInItemHandler...`. Chaque lecture
//!   est un fait ([`facts`]), chaque écriture une sortie de la mémoire
//!   ([`state::Transfer`], `daily_increment`, `fuel_request_made`,
//!   `dropped_from_module`, `delivered`). C'est ce qui rend les scénarios de
//!   [`tests`] rejouables.
//! - **Aucune API de mod.** Ce module n'importe pas `mod_api` : il ne dépend que de
//!   `crate::ai` (le moteur et les faits généraux), `crate::ai_build` (la table de
//!   l'atelier et ses formules de durée) et de ses propres fichiers.
//! - **Les autres métiers de fonte** — `EntityAIWorkBaker`, `EntityAIWorkBlacksmith`,
//!   `EntityAIWorkAlchemist`, `EntityAIWorkSifter`, `EntityAIWorkSmelter` — partagent
//!   la table du four mais ne sont pas dans cette tranche. Le four du cuisinier et du
//!   teinturier est écrit **une fois** dans [`smelter`] ; le jour où ces métiers
//!   arrivent, ils s'y raccordent au lieu d'en écrire une quatrième copie.
//!
//! ## Ce que la tranche ne prétend pas finir
//!
//! `src/ai_work_02/MANQUANT.md` liste cinq choses que l'API de mod ne permet pas
//! d'écrire — la requête de carburant, l'accélération d'un `FurnaceBlockEntity`, le
//! retrait d'un four du module, la remise à zéro du quota au réveil, et le délai de
//! `idle` — avec, pour chacune, ce que le port fait à la place. Il porte aussi quatre
//! constats mesurés : deux citations d'`AIWorkerState.java` fausses dans
//! `crate::ai_build::crafter`, une branche de `EntityAIWorkCrusher.java:158-161` que
//! `:121` rend inatteignable, le filet de `afterDump` sur une requête restée
//! `IN_PROGRESS` (`AbstractEntityAICrafting.java:681-695`) qui demande un fait que
//! `CraftFacts` ne porte pas, et le fait que le boulanger d'`ai_work_01` porte déjà un
//! second port de `AbstractEntityAIRequestSmelter` — deux fichiers que seul
//! l'orchestrateur peut arbitrer, puisqu'il les voit tous les deux compilés.

pub mod crusher;
pub mod facts;
pub mod smelter;
pub mod state;

#[cfg(test)]
mod tests;

use crate::ai::Machine;
use crate::jobs::Skill;

pub use facts::{CrusherFacts, Furnace, Recipe, Skills, Slot, SmelterFacts, TradeJob};
pub use state::{
    abandon, finalize_crafting_task, reset_values, Decision, Need, NeedItem, Outcome, Scene,
    TradeMemory, TradeRefusal, Transfer, WorkAi, WorkState, FURNACE_RATE, SLOW_FURNACE_RATE,
};

/// `Constants.TICKS_SECOND` (`Constants.java:21`).
pub const TICKS_SECOND: u32 = facts::TICKS_SECOND;

/// Les trois métiers de cette tranche.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: les trois métiers de la tranche
pub enum Trade {
    /// `EntityAIWorkChef` — un four, un `BuildingKitchen`.
    Chef,
    /// `EntityAIWorkDyer` — un four, un `BuildingDyer`.
    Dyer,
    /// `EntityAIWorkCrusher` — un quota, un `BuildingCrusher`.
    Crusher,
}

impl Trade {
    /// Les trois métiers.
    pub const ALL: [Trade; 3] = [Trade::Chef, Trade::Dyer, Trade::Crusher];

    /// Le nom du métier, tel que le mod l'écrit.
    pub fn name(self) -> &'static str {
        match self {
            Trade::Chef => "chef",
            Trade::Dyer => "dyer",
            Trade::Crusher => "crusher",
        }
    }

    /// La classe d'IA de Java.
    pub fn class(self) -> &'static str {
        match self {
            Trade::Chef => "EntityAIWorkChef",
            Trade::Dyer => "EntityAIWorkDyer",
            Trade::Crusher => "EntityAIWorkCrusher",
        }
    }

    /// La classe mère dont la table vient, et sa longueur.
    pub fn parent(self) -> &'static str {
        match self {
            Trade::Chef | Trade::Dyer => "AbstractEntityAIRequestSmelter (760 lignes)",
            Trade::Crusher => "AbstractEntityAICrafting (785 lignes)",
        }
    }

    /// Le bâtiment attendu (`getExpectedBuildingClass`).
    pub fn building(self) -> &'static str {
        match self {
            // `EntityAIWorkChef.java:27-30`
            Trade::Chef => "BuildingKitchen",
            // `EntityAIWorkDyer.java:22-26`
            Trade::Dyer => "BuildingDyer",
            // `EntityAIWorkCrusher.java:56-60`
            Trade::Crusher => "BuildingCrusher",
        }
    }

    /// La compétence qui donne la vitesse de la recette
    /// (`CraftingWorkerBuildingModule.getCraftSpeedSkill()`), et sa ligne.
    pub fn craft_speed_skill(self) -> (&'static str, &'static str) {
        match self {
            // `BuildingModules.java:456` — sixième argument du constructeur à sept
            // arguments (`CraftingWorkerBuildingModule.java:26`), `:457` est la
            // compétence d'amélioration de recette.
            Trade::Chef => ("Knowledge", "BuildingModules.java:456"),
            // `:295`
            Trade::Dyer => ("Dexterity", "BuildingModules.java:295"),
            // `:280-281` — le constructeur à cinq arguments prend la primaire
            Trade::Crusher => ("Stamina", "BuildingModules.java:280"),
        }
    }

    /// Les faits du métier, vides.
    pub fn job_facts(self) -> TradeJob {
        match self {
            Trade::Chef => TradeJob::chef(SmelterFacts::default()),
            Trade::Dyer => TradeJob::dyer(SmelterFacts::default()),
            Trade::Crusher => TradeJob::crusher(CrusherFacts::default()),
        }
    }

    /// La hutte, dans l'énumération que `crate::building` connaît déjà.
    pub fn hut(self) -> crate::building::Kind {
        match self {
            Trade::Chef => crate::building::Kind::Kitchen,
            Trade::Dyer => crate::building::Kind::Dyer,
            Trade::Crusher => crate::building::Kind::Crusher,
        }
    }

    /// Le métier, dans l'énumération que `crate::jobs` connaît déjà.
    pub fn job(self) -> crate::jobs::Job {
        match self {
            Trade::Chef => crate::jobs::Job::Chef,
            Trade::Dyer => crate::jobs::Job::Dyer,
            Trade::Crusher => crate::jobs::Job::Crusher,
        }
    }

    /// La compétence primaire du module de travail — **relue**, pas recopiée, dans
    /// `crate::jobs::employment` : `Creativity` pour le cuisinier
    /// (`BuildingModules.java:451-457`) et le teinturier (`:289-297`), `Stamina`
    /// pour le concasseur (`:280`). C'est elle qui plafonne les fours utilisables
    /// (`AbstractEntityAIRequestSmelter.java:675`).
    ///
    /// `None` si la hutte n'emploie pas ce métier dans cette table, ce qui serait
    /// une incohérence des deux modules et non un cas de jeu.
    pub fn primary_skill(self) -> Option<Skill> {
        crate::jobs::employ(self.hut(), self.job())
            .ok()
            .and_then(|employment| employment.skills())
            .map(|(primary, _)| primary)
    }

    /// La compétence secondaire, même source : `Knowledge` pour le cuisinier
    /// (`BuildingModules.java:451-457`), `Dexterity` pour le teinturier
    /// (`:289-297`), `Strength` pour le concasseur (`:280`). C'est elle qui accélère
    /// les fours (`AbstractEntityAIRequestSmelter.java:122`) et qui abaisse le seuil
    /// du concasseur (`EntityAIWorkCrusher.java:127`).
    pub fn secondary_skill(self) -> Option<Skill> {
        crate::jobs::employ(self.hut(), self.job())
            .ok()
            .and_then(|employment| employment.skills())
            .map(|(_, secondary)| secondary)
    }

    /// La compétence de la vitesse de recette, en [`Skill`] :
    /// `CraftingWorkerBuildingModule.getCraftSpeedSkill()`
    /// (`CraftingWorkerBuildingModule.java:49-52`), lue par
    /// `AbstractEntityAICrafting.java:735`. [`Trade::craft_speed_skill`] donne le
    /// même choix en nom et en ligne Java.
    ///
    /// **Ce n'est pas toujours la primaire.** Au cuisinier elle vaut `Knowledge`
    /// (`BuildingModules.java:456`, sixième argument du constructeur à sept
    /// arguments), au teinturier `Dexterity` (`:295`). Le concasseur, lui, prend
    /// le constructeur à cinq arguments (`:280-281`), qui pose
    /// `craftingSpeedSkill = primary` (`CraftingWorkerBuildingModule.java:34-43`) :
    /// `Stamina`.
    pub fn craft_speed(self) -> Skill {
        match self {
            Trade::Chef => Skill::Knowledge,
            Trade::Dyer => Skill::Dexterity,
            Trade::Crusher => Skill::Stamina,
        }
    }

    /// Les faits du métier, avec les trois compétences lues dans les onze niveaux
    /// du citoyen (`worker.skill_levels`, dans l'ordre de `Skill::ALL`).
    ///
    /// C'est la scène d'un colon qui a une feuille : `job_facts` reste celle d'un
    /// colon sans feuille, tous niveaux à zéro. Un niveau négatif ou absent de la
    /// table vaut zéro — le plancher est posé ici (`max(0)`), jamais en `u32` sec,
    /// comme le demande le cas négatif commenté dans [`facts`]
    /// (`max_usable_furnaces`, `acceleration_ticks`).
    pub fn job_facts_with_levels(self, levels: &[i32; 11]) -> TradeJob {
        let at = |skill: Skill| levels[crate::entity::data::Skills::index(skill)].max(0);
        let skills = Skills::new(
            self.primary_skill().map(at).unwrap_or(0),
            self.secondary_skill().map(at).unwrap_or(0),
            at(self.craft_speed()),
        );
        match self {
            Trade::Chef => {
                let mut facts = SmelterFacts::default();
                facts.skills = skills;
                TradeJob::chef(facts)
            }
            Trade::Dyer => {
                let mut facts = SmelterFacts::default();
                facts.skills = skills;
                TradeJob::dyer(facts)
            }
            Trade::Crusher => {
                let mut facts = CrusherFacts::default();
                facts.skills = skills;
                TradeJob::crusher(facts)
            }
        }
    }

    /// Ce métier lit-il des fours ?
    pub fn smelts(self) -> bool {
        !matches!(self, Trade::Crusher)
    }

    /// Les états que ce métier peut atteindre.
    pub fn states(self) -> Vec<WorkState> {
        state::states_of(self)
    }

    /// La table du métier : les six cibles de l'atelier, puis les siennes, puis la
    /// couture du retour.
    ///
    /// **L'ordre est celui de Java** : le constructeur du parent enregistre les
    /// six cibles de `AbstractEntityAICrafting.java:164-169`, celui de la
    /// sous-classe ajoute les siennes derrière (`AbstractEntityAIRequestSmelter.java:
    /// 71-82`, `EntityAIWorkCrusher.java:49-52`). La liste d'un état étant parcourue
    /// dans l'ordre d'enregistrement, c'est cet ordre qui donne `hasWorkToDo` avant
    /// `idle` avant `startWorking` — un test le vérifie.
    pub fn register(self, machine: &mut Machine<WorkState, Scene>) {
        state::register_base(machine);
        match self {
            Trade::Chef | Trade::Dyer => {
                smelter::register_events(machine);
                smelter::register(machine);
            }
            Trade::Crusher => crusher::register(machine),
        }
        state::register_handover(machine);
    }
}

impl core::fmt::Display for Trade {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.name())
    }
}
