//! Ce qui répond, dans le port, à chaque membre — et le refus nommé sinon.
//!
//! Une ligne par membre **répondu ou refusé** : l'interface, la ligne Java du
//! membre, et où vit la réponse. Les 44 membres qui n'ont ni l'un ni l'autre ne
//! sont pas listés : leur absence *est* la réponse, et [`Refusal::NoAnswer`] la
//! nomme quand on la demande.
//!
//! **Aucune ligne de cette table n'est une intention.** Chaque symbole a été lu
//! dans le fichier du port qu'il cite (`grep 'pub fn'`), et un test vérifie que
//! le couple `(interface, ligne)` désigne bien un membre déclaré par
//! [`super::methods`]. Une entrée qui nommerait un membre inexistant fait échouer
//! la suite : c'est la seule façon d'empêcher cette table de dériver en
//! littérature.
//!
//! **Trois maisons, et la troisième est un aveu.**
//!
//! - [`Home::Elsewhere`] — un module du port porte la règle. C'est le cas de 147
//!   des 155 réponses ;
//! - [`Home::Here`] — ce module-ci la porte, parce qu'aucun autre ne pouvait :
//!   la formule de `getOffsetTicks` et les sept `default` qui ne font que
//!   déléguer ;
//! - [`Home::Refused`] — le port ne peut pas répondre et le dit : trois
//!   `send…Packets`, deux `serialize`/`deserialize` de statistiques, un
//!   `deserialize` d'animal, deux `EntityDataAccessor`, un `getEntity`.
//!
//! **Deux interfaces ont deux porteurs, et c'est Java qui le veut.**
//! `IEntityManager` est implémentée deux fois — `CitizenManager` et
//! `VisitorManager` — et `VisitorManager.getCivilian` rend un visiteur là où
//! `CitizenManager.getCivilian` rend un citoyen (`VisitorManager.java:220` contre
//! `CitizenManager.java:471`). Le port garde les deux modules et la fiche porte
//! les deux noms ; une seule réponse, `crate::manager_04::citizens`, est citée
//! ici, l'autre est en commentaire sur la ligne.
//!
//! **Aucun site d'appel runtime, mesuré le 10/12/2026** : hors ce dossier, rien
//! n'appelle `ask`, `summon` ni `offset_ticks` (seules occurrences hors dossier :
//! les chaînes de `src/_audit/CABLAGE2.md:38,117` ; audit CABLAGE2 entrée 14,
//! `hors-perimetre`). Deux sites candidats examinés et écartés : (1) `ask` dans
//! `summary` (`src/wiring.rs:338`, via `commands::reply::render`,
//! `src/commands/reply.rs:219`) — Java y affiche
//! `getCurrentCitizenCount()/getMaxCitizens()` (`CommandColonyInfo.java:52`,
//! `CitizenManager.java:503-506`), mais recherche et config sont absentes du
//! record (`src/commands/MANQUANT.md` §2) et `ask` rend un nom de symbole, pas
//! la valeur : l'appeler ne changerait aucune sortie, appel creux refusé ;
//! (2) `offset_ticks` (`IManagedAnimal.java:66-69`) — ses appelants Java sont
//! client (`CavalryHorseEntity.java:252`, `VisitorCitizen.java:515`), branches
//! absentes du port (`src/cavalry/transitions.rs:308` : « Côté client, rien »).
//! Déblocage : un tick client cavalry/visitor quand il existera, ou un
//! périmètre autorisant `src/commands/reply.rs` quand le max deviendra
//! calculable. Cette table reste donc un contrat consultable par les tests,
//! pas encore un chemin du jeu.

use super::api::{Iface, Owner};
use super::api::Iface::*;
use super::methods;

/// La réponse d'un membre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: portée ailleurs, portée ici, ou refusée avec sa raison
pub enum Home {
    /// Un autre module du port porte la règle ; le symbole est cité.
    Elsewhere(&'static str),
    /// Ce module-ci porte la règle.
    Here(&'static str),
    /// Le port ne peut pas, et la raison est citée.
    Refused(&'static str),
}

impl Home {
    /// Le symbole ou la raison.
    pub fn symbol(self) -> &'static str {
        match self {
            Home::Elsewhere(symbol) | Home::Here(symbol) => symbol,
            Home::Refused(why) => why,
        }
    }

    /// `true` quand une règle du port répond.
    pub fn answers(self) -> bool {
        !matches!(self, Home::Refused(_))
    }
}

/// Un membre, et ce qui lui répond.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: ce port's own value, not a `mod_api` type
pub struct Answer {
    pub of: Iface,
    /// La ligne Java du membre, celle de [`super::methods`].
    pub line: u32,
    pub home: Home,
}

impl Answer {
    /// Le membre désigné, qui existe par construction (un test le vérifie).
    pub fn method(&self) -> Option<&'static methods::Method> {
        methods::at(self.of, self.line)
    }

    /// Le nom Java du membre, quand la table le connaît.
    pub fn name(&self) -> &'static str {
        match self.method() {
            Some(method) => method.name,
            None => "?",
        }
    }
}

const fn a(of: Iface, line: u32, home: Home) -> Answer {
    Answer { of, line, home }
}

const fn elsewhere(symbol: &'static str) -> Home {
    Home::Elsewhere(symbol)
}

const fn here(symbol: &'static str) -> Home {
    Home::Here(symbol)
}

use Home::Refused;

/// Un paquet client n'a pas d'émetteur dans un mod wasm : pas de `ServerPlayer`,
/// pas de `FriendlyByteBuf` dans le SDK (`MANQUANT.md` §1).
pub const WIRE: &str = "aucun paquet client dans un mod wasm";

/// `EntityDataAccessor<Integer>` est un champ synchronisé vanilla : le SDK n'en a
/// pas, et un mod wasm ne peut pas en déclarer un (`MANQUANT.md` §2).
pub const HANDLE: &str = "EntityDataAccessor absent du SDK";

/// `getEntity()` rend l'entité elle-même ; le port ne tient que son identifiant et
/// son `alive` (`manager_03/animal.rs:130`), jamais la poignée.
pub const ENTITY: &str = "une poignée d'entité n'est pas une valeur";

/// Le symbole des membres portés par ce module-ci.
pub const DELEGATION: &str = "manager_views::delegation";

/// Combien de membres sont répondus ou refusés : 155 + 10.
pub const ANSWER_COUNT: usize = 165;

/// Les 165 membres répondus ou refusés, interface par interface.
pub static ANSWERS: &[Answer] = &[
    // IAnimalDataView.java — 3 réponses, 1 refus.
    a(AnimalData, 16, Refused(WIRE)),
    a(AnimalData, 23, elsewhere("manager_03::animal::Entry::id")),
    a(AnimalData, 31, elsewhere("manager_03::animal::Entry::home")),
    a(AnimalData, 38, elsewhere("manager_03::animal::Entry::combat_cooldown")),
    // IAnimalManager.java — 10 réponses, 3 ouverts.
    a(AnimalManager, 26, elsewhere("manager_03::animal::Registry::len")),
    a(AnimalManager, 33, elsewhere("manager_03::animal::Registry::register")),
    a(AnimalManager, 41, elsewhere("manager_03::animal::Registry::get")),
    a(AnimalManager, 52, elsewhere("manager_03::animal::Registry::animals_of")),
    a(AnimalManager, 59, elsewhere("manager_03::animal::Registry::create")),
    a(AnimalManager, 66, elsewhere("manager_03::animal::Registry::read")),
    a(AnimalManager, 73, elsewhere("manager_03::animal::Registry::write")),
    a(AnimalManager, 92, elsewhere("manager_03::animal::Registry::mark_dirty")),
    a(AnimalManager, 97, elsewhere("manager_03::animal::Registry::clear_dirty")),
    a(AnimalManager, 105, elsewhere("manager_03::animal::Registry::send_plan")),
    // ICitizenManager.java — 16 réponses, 9 ouverts.
    // `:31` et `:44` ne portent rien : ils renvoient à `IEntityManager:84`.
    a(CitizenManager, 31, here(DELEGATION)),
    a(CitizenManager, 44, here(DELEGATION)),
    a(CitizenManager, 55, elsewhere("manager_04::citizens::Manager::jobless")),
    a(CitizenManager, 60, elsewhere("manager_04::citizens::Manager::recalculate")),
    a(CitizenManager, 63, elsewhere("manager_04::citizens::Manager::create")),
    a(CitizenManager, 81, elsewhere("manager_04::citizens::Manager::heads")),
    a(CitizenManager, 88, elsewhere("manager_04::citizens::Manager::max")),
    a(CitizenManager, 95, elsewhere("manager_04::citizens::Manager::potential")),
    a(CitizenManager, 102, elsewhere("manager_04::citizens::Manager::research")),
    a(CitizenManager, 109, elsewhere("manager_04::citizens::Manager::count")),
    a(CitizenManager, 116, elsewhere("manager_04::citizens::Manager::set_caps")),
    a(CitizenManager, 123, elsewhere("manager_04::citizens::Manager::set_caps")),
    a(CitizenManager, 133, elsewhere("manager_04::citizens::Manager::on_tick")),
    a(CitizenManager, 140, elsewhere("manager_04::citizens::Manager::mourn")),
    a(CitizenManager, 147, elsewhere("manager_04::citizens::Manager::all_asleep")),
    a(CitizenManager, 169, elsewhere("manager_04::citizens::Manager::head")),
    // IColonyPackageManager.java — 11 réponses, 3 refus.
    a(ColonyPackage, 18, elsewhere("manager::lifecycle::Attendance::hours")),
    a(ColonyPackage, 25, elsewhere("manager::lifecycle::Attendance::from_hours")),
    a(ColonyPackage, 32, elsewhere("manager_04::subscribers::Subscribers::close")),
    a(ColonyPackage, 37, elsewhere("manager_04::subscribers::Subscribers::plan")),
    a(ColonyPackage, 42, elsewhere("manager::lifecycle::Attendance::advance")),
    a(ColonyPackage, 47, Refused(WIRE)),
    a(ColonyPackage, 52, Refused(WIRE)),
    a(ColonyPackage, 57, Refused(WIRE)),
    a(ColonyPackage, 62, elsewhere("manager_04::subscribers::Subscribers::set_dirty")),
    a(ColonyPackage, 69, elsewhere("manager_04::subscribers::Subscribers::add_close")),
    a(ColonyPackage, 76, elsewhere("manager_04::subscribers::Subscribers::add_important")),
    a(ColonyPackage, 83, elsewhere("manager_04::subscribers::Subscribers::remove_important")),
    a(ColonyPackage, 90, elsewhere("manager_04::subscribers::Subscribers::remove_close")),
    a(ColonyPackage, 97, elsewhere("manager_04::subscribers::Subscribers::important")),
    // ICommonRegisteredStructureManager.java — 7 réponses, 8 ouverts.
    a(CommonStructures, 33, elsewhere("manager_05::registry::Registry::town_hall")),
    a(CommonStructures, 40, elsewhere("manager_05::registry::Registry::warehouses")),
    a(CommonStructures, 48, elsewhere("manager_05::registry::Registry::get")),
    a(CommonStructures, 59, elsewhere("manager_05::registry::Registry::positions")),
    a(CommonStructures, 66, elsewhere("manager_05::registry::Registry::town_hall")),
    a(CommonStructures, 75, elsewhere("manager_05::registry::Registry::get")),
    a(CommonStructures, 241, elsewhere("manager_05::registry::Registry::extensions")),
    // IEntityManager.java — 10 réponses, 3 ouverts. Deux porteurs : les visiteurs
    // répondent `:26`, `:33` et `:65` par `manager_07::visitors::Visitors`.
    a(EntityManager, 26, elsewhere("manager_04::citizens::Manager::register")),
    a(EntityManager, 33, elsewhere("manager_04::citizens::Manager::unregister")),
    a(EntityManager, 55, elsewhere("manager_04::subscribers::Subscribers::plan")),
    a(EntityManager, 65, elsewhere("manager_04::citizens::Manager::heads")),
    a(EntityManager, 73, elsewhere("manager_04::citizens::Manager::head")),
    a(EntityManager, 91, elsewhere("manager_04::citizens::Manager::create")),
    a(EntityManager, 98, elsewhere("manager_04::citizens::Manager::remove")),
    a(EntityManager, 103, elsewhere("manager_04::citizens::Manager::mark_dirty")),
    a(EntityManager, 108, elsewhere("manager_04::citizens::Manager::clear_dirty")),
    a(EntityManager, 115, elsewhere("manager_04::citizens::Manager::on_tick")),
    // IEventDescriptionManager.java — 2 réponses, 1 refus.
    a(EventDescription, 21, elsewhere("manager_04::events::Events::push")),
    a(EventDescription, 26, elsewhere("manager_04::events::Events::news")),
    a(EventDescription, 32, Refused(WIRE)),
    // IEventManager.java — 13 réponses, l'interface entièrement couverte.
    a(EventManager, 23, elsewhere("manager_05::events::EventBook::add_event")),
    a(EventManager, 30, elsewhere("manager_05::events::EventBook::take_id")),
    a(EventManager, 38, elsewhere("manager_05::events::EventBook::register_entity")),
    a(EventManager, 46, elsewhere("manager_05::events::EventBook::unregister_entity")),
    a(EventManager, 54, elsewhere("manager_05::events::EventBook::entity_died")),
    a(EventManager, 59, elsewhere("manager_05::events::EventBook::night_fall")),
    a(EventManager, 67, elsewhere("manager_05::events::EventBook::tile_entity_broken")),
    a(EventManager, 75, elsewhere("events::raid::Lifecycle::tick")),
    a(EventManager, 83, elsewhere("manager_05::events::EventBook::get")),
    a(EventManager, 90, elsewhere("manager_05::events::EventBook::ids")),
    a(EventManager, 97, elsewhere("manager_05::events::EventBook::read")),
    a(EventManager, 104, elsewhere("manager_05::events::EventBook::to_compound")),
    a(EventManager, 111, elsewhere("manager_05::structure::Backups")),
    // IEventStructureManager.java — 4 réponses.
    a(EventStructure, 21, elsewhere("manager_05::structure::Backups::plan")),
    a(EventStructure, 28, elsewhere("manager_05::structure::Backups::restore")),
    a(EventStructure, 35, elsewhere("manager_05::structure::Backups::read_from_colony")),
    a(EventStructure, 42, elsewhere("manager_05::structure::Backups::write_into")),
    // IGraveManager.java — 10 réponses.
    a(GraveManager, 22, elsewhere("manager_05::graves::Graves::read")),
    a(GraveManager, 29, elsewhere("manager_05::graves::Graves::write")),
    a(GraveManager, 36, elsewhere("manager_05::graves::Graves::tick")),
    a(GraveManager, 44, elsewhere("manager_05::graves::Graves::reserve")),
    a(GraveManager, 51, elsewhere("manager_05::graves::Graves::unreserve")),
    a(GraveManager, 58, elsewhere("manager_05::graves::Graves::reserve_next_free")),
    a(GraveManager, 70, elsewhere("manager_05::graves::Graves::fill")),
    a(GraveManager, 78, elsewhere("manager_05::graves::Graves::positions")),
    a(GraveManager, 86, elsewhere("manager_05::graves::Graves::add")),
    a(GraveManager, 93, elsewhere("manager_05::graves::Graves::remove")),
    // IManagedAnimal.java — 2 réponses, 3 refus, 6 ouverts.
    a(ManagedAnimal, 16, Refused(ENTITY)),
    a(ManagedAnimal, 21, Refused(HANDLE)),
    a(ManagedAnimal, 26, Refused(HANDLE)),
    a(ManagedAnimal, 31, elsewhere("manager_03::animal::Managed::id")),
    a(ManagedAnimal, 66, here("manager_views::offset_ticks")),
    // IRaiderManager.java — 21 réponses, 4 ouverts.
    a(RaiderManager, 32, elsewhere("manager_03::raid::Manager::can_have_raider_events")),
    a(RaiderManager, 39, elsewhere("manager_03::raid::Manager::will_raid_tonight")),
    a(RaiderManager, 46, elsewhere("manager_03::raid::Manager::set_can_have_raider_events")),
    a(RaiderManager, 53, elsewhere("manager_03::raid::Manager::set_raid_next_night")),
    a(RaiderManager, 60, elsewhere("manager_03::raid::Manager::spies")),
    a(RaiderManager, 67, elsewhere("manager_03::raid::Manager::set_spies")),
    a(RaiderManager, 74, elsewhere("manager_03::raid::Manager::raider_event")),
    a(RaiderManager, 96, elsewhere("manager_03::raid::raider_amount")),
    a(RaiderManager, 103, elsewhere("manager_03::raid::Manager::is_raided")),
    a(RaiderManager, 108, elsewhere("manager_03::raid::Manager::night_fall")),
    a(RaiderManager, 115, elsewhere("manager_03::raid::Manager::nights_since_last_raid")),
    a(RaiderManager, 122, elsewhere("manager_03::raid::Manager::set_nights_since_last_raid")),
    a(RaiderManager, 136, elsewhere("manager_03::raid::colony_raid_level")),
    a(RaiderManager, 150, elsewhere("manager_03::raid::Manager::difficulty_modifier")),
    a(RaiderManager, 156, elsewhere("manager_03::raid::Manager::lost_citizen")),
    a(RaiderManager, 162, elsewhere("manager_03::raid::Manager::write")),
    a(RaiderManager, 168, elsewhere("manager_03::raid::Manager::read")),
    a(RaiderManager, 175, elsewhere("manager_03::raid::Manager::lost_citizens")),
    a(RaiderManager, 182, elsewhere("manager_03::raid::Manager::raider_died")),
    a(RaiderManager, 184, elsewhere("manager_03::raid::Manager::raid_finished")),
    a(RaiderManager, 189, elsewhere("manager_03::raid::Manager::set_pass_through")),
    // IRegisteredStructureManager.java — 25 réponses, 10 ouverts.
    a(RegisteredStructures, 38, elsewhere("manager_05::registry::Registry::read")),
    a(RegisteredStructures, 45, elsewhere("manager_05::registry::Registry::write")),
    a(RegisteredStructures, 79, elsewhere("manager_05::registry::Registry::leisure_sites")),
    a(RegisteredStructures, 86, elsewhere("manager_05::registry::Registry::add_leisure_site")),
    a(RegisteredStructures, 93, elsewhere("manager_05::registry::Registry::remove_leisure_site")),
    a(RegisteredStructures, 102, elsewhere("manager_05::registry::Registry::closest_warehouse")),
    a(RegisteredStructures, 116, elsewhere("manager_05::registry::Registry::mystical_sites")),
    a(RegisteredStructures, 124, elsewhere("manager_05::registry::Registry::remove")),
    a(RegisteredStructures, 129, elsewhere("manager_05::registry::Registry::writes")),
    a(RegisteredStructures, 134, elsewhere("manager_05::registry::Registry::writes")),
    a(RegisteredStructures, 144, elsewhere("manager_05::registry::Registry::add")),
    a(RegisteredStructures, 152, elsewhere("manager_05::registry::Registry::guard_cover")),
    a(RegisteredStructures, 160, elsewhere("manager_05::registry::Registry::covered_by_guard")),
    a(RegisteredStructures, 167, elsewhere("manager_05::registry::Registry::add")),
    a(RegisteredStructures, 174, elsewhere("manager_05::registry::Registry::remove")),
    a(RegisteredStructures, 181, elsewhere("manager_05::registry::Registry::warehouses")),
    a(RegisteredStructures, 188, elsewhere("manager_05::registry::Registry::remove")),
    a(RegisteredStructures, 195, elsewhere("manager_05::registry::Registry::mystical_sites")),
    a(RegisteredStructures, 220, elsewhere("manager_05::registry::Registry::house_with_spare_bed")),
    a(RegisteredStructures, 243, elsewhere("manager_05::registry::Registry::extensions")),
    a(RegisteredStructures, 252, elsewhere("manager_05::registry::Registry::add_extension")),
    a(RegisteredStructures, 259, elsewhere("manager_05::registry::Registry::remove_extensions")),
    a(RegisteredStructures, 266, elsewhere("manager_05::registry::Registry::extension")),
    a(RegisteredStructures, 279, elsewhere("manager_05::registry::Registry::prestige_done")),
    a(RegisteredStructures, 285, elsewhere("manager_05::registry::Registry::prestige")),
    // IReproductionManager.java — 1 réponse : la porte du tick est le cadran.
    a(Reproduction, 15, elsewhere("manager_06::reproduction::Clock::on_tick")),
    // IStatisticsManager.java — 9 réponses, 2 refus, 1 ouvert (`getStatEntries`).
    a(Statistics, 24, elsewhere("advancements::stats::Stats::increment")),
    a(Statistics, 33, elsewhere("advancements::stats::Stats::increment_by")),
    a(Statistics, 40, elsewhere("advancements::stats::Stats::total")),
    a(Statistics, 49, elsewhere("advancements::stats::Stats::in_period")),
    a(Statistics, 57, Refused(WIRE)),
    a(Statistics, 63, Refused(WIRE)),
    a(Statistics, 70, elsewhere("advancements::stats::Stats::from_compound")),
    a(Statistics, 77, elsewhere("advancements::stats::Stats::to_compound")),
    a(Statistics, 84, elsewhere("advancements::stats::Stats::ids")),
    a(Statistics, 97, elsewhere("advancements::stats::Stats::clear")),
    a(Statistics, 105, elsewhere("advancements::stats::Stats::absorb")),
    // ITravellingManager.java — 10 réponses : cinq portes, une règle.
    a(Travelling, 20, here(DELEGATION)),
    a(Travelling, 31, here(DELEGATION)),
    a(Travelling, 42, elsewhere("manager_06::travelling::Book::is_travelling")),
    a(Travelling, 50, here(DELEGATION)),
    a(Travelling, 61, elsewhere("manager_06::travelling::Book::target_for")),
    a(Travelling, 73, here(DELEGATION)),
    a(Travelling, 88, elsewhere("manager_06::travelling::Book::start_to")),
    a(Travelling, 98, here(DELEGATION)),
    a(Travelling, 111, elsewhere("manager_06::travelling::Book::finish")),
    a(Travelling, 116, elsewhere("manager_06::travelling::Book::recall")),
    // IVisitorManager.java — 1 réponse.
    a(Visitor, 17, elsewhere("manager_07::visitors::Visitors::get")),
];

/// Pourquoi une question sur la surface des gestionnaires est refusée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: quatre refus, et le nom du membre reste chez l'appelant
pub enum Refusal {
    /// Aucune des dix-sept n'a de membre de ce nom.
    NotDeclared { of: Iface },
    /// Le membre existe et rien ne répond : ni règle, ni refus.
    NoAnswer { of: Iface },
    /// Le membre existe et le port ne peut pas y répondre ; la raison est là.
    Refused { of: Iface, why: &'static str },
    /// L'interface demande un châssis que le port n'a pas.
    NoOwner { of: Iface },
}

impl Refusal {
    /// Un nom stable, pour une ligne de journal et pour un test.
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::NotDeclared { .. } => "manager_views.refusal.not_declared",
            Refusal::NoAnswer { .. } => "manager_views.refusal.no_answer",
            Refusal::Refused { .. } => "manager_views.refusal.refused",
            Refusal::NoOwner { .. } => "manager_views.refusal.no_owner",
        }
    }

    /// L'interface concernée.
    pub fn iface(&self) -> Iface {
        match self {
            Refusal::NotDeclared { of }
            | Refusal::NoAnswer { of }
            | Refusal::Refused { of, .. }
            | Refusal::NoOwner { of } => *of,
        }
    }
}

/// La réponse à un membre nommé — **le point d'entrée du module**.
///
/// C'est le remplacement honnête de `colony.getCitizenManager().getMaxCitizens()` :
/// on demande le membre par son nom, on reçoit le symbole du port qui le porte, ou
/// un refus nommé. Une surcharge n'est pas distinguée par le nom
/// (`methods::find` rend la première) : pour viser une ligne précise, c'est
/// [`answer_at`] qu'il faut.
pub fn ask(of: Iface, name: &str) -> Result<&'static Answer, Refusal> {
    let method = methods::find(of, name).ok_or(Refusal::NotDeclared { of })?;
    match answer_at(of, method.line) {
        Some(answer) => match answer.home {
            Home::Elsewhere(_) | Home::Here(_) => Ok(answer),
            Home::Refused(why) => Err(Refusal::Refused { of, why }),
        },
        None => Err(Refusal::NoAnswer { of }),
    }
}

/// La réponse au membre déclaré à cette ligne.
pub fn answer_at(of: Iface, line: u32) -> Option<&'static Answer> {
    ANSWERS
        .iter()
        .find(|answer| answer.of == of && answer.line == line)
}

/// Le module qui répond de cette interface, ou le refus qui dit qu'il n'y en a pas.
pub fn summon(of: Iface) -> Result<&'static str, Refusal> {
    match of.owner() {
        Owner::Module(module) => Ok(module),
        Owner::Chassis => Err(Refusal::NoOwner { of }),
    }
}

/// Combien de membres ont une réponse portée.
pub fn answered(of: Iface) -> usize {
    ANSWERS
        .iter()
        .filter(|answer| answer.of == of && answer.home.answers())
        .count()
}

/// Combien de membres sont refusés nommément.
pub fn refused(of: Iface) -> usize {
    ANSWERS
        .iter()
        .filter(|answer| answer.of == of && !answer.home.answers())
        .count()
}

/// Combien de membres n'ont ni réponse ni refus.
pub fn open(of: Iface) -> usize {
    of.declared()
        .saturating_sub(answered(of))
        .saturating_sub(refused(of))
}

/// Le total des réponses portées, sur les dix-sept : 155.
pub fn total_answered() -> usize {
    ANSWERS.iter().filter(|answer| answer.home.answers()).count()
}

/// Le total des refus nommés : 10.
pub fn total_refused() -> usize {
    ANSWERS.iter().filter(|answer| !answer.home.answers()).count()
}

/// Le total des membres sans réponse : 44.
pub fn total_open() -> usize {
    Iface::ALL
        .iter()
        .map(|iface| open(*iface))
        .sum()
}
