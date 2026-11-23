//! Ce que chaque gestionnaire de colonie expose : les **dix-sept interfaces** de
//! `api/colony/managers/interfaces/`, membre par membre, et qui y répond.
//!
//! Java de référence :
//! `minecolonies-src/src/main/java/com/minecolonies/api/colony/managers/interfaces/`
//! — **17 fichiers, 1 909 lignes, 209 membres** (191 abstraits, 17 `default`, 1
//! `static`), relevés le 23/11/2026. Les implémentations sont les quatorze
//! `*Manager` de `core/colony/managers/` (5 520 lignes) plus `RaidManager`
//! (`core/colony/events/raid/`, 1 253).
//!
//! # Le contrat, en une phrase
//!
//! Une interface Java est un **contrat que les appelants lisent** : « ce que le
//! gestionnaire des citoyens expose ». Le port ne rend pas d'objet gestionnaire —
//! il n'en a pas, et il n'en veut pas : il a des modules de règles. Ce module est
//! donc la **table de correspondance** entre les 209 membres et ces modules :
//! [`ask`] rend le symbole qui porte un membre, ou un refus nommé.
//!
//! ```ignore
//! // Java : colony.getCitizenManager().getMaxCitizens()
//! let answer = manager_views::ask(Iface::CitizenManager, "getMaxCitizens")?;
//! assert_eq!(answer.home.symbol(), "manager_04::citizens::Manager::max");
//! // Java : colony.getTravellingManager().isTravelling(citizenData)
//! let answer = manager_views::ask(Iface::Travelling, "isTravelling")?;
//! assert_eq!(answer.home.symbol(), "manager_views::delegation"); // :20 délègue à :42
//! ```
//!
//! # La mesure, et la prémisse du brief qui est fausse
//!
//! Le brief dit que « 7 noms seulement apparaissent dans le port ». Mesuré le
//! 23/11/2026 sur `src/` **hors ce module**, ils sont **huit**
//! ([`NAMES_MENTIONED`]). Mais le comptage est de toute façon un mauvais
//! instrument, et c'est le vrai résultat de ce module :
//!
//! - `IEventStructureManager`, `ITravellingManager` et `IReproductionManager`
//!   n'apparaissent **nulle part** et sont portées à **100 %** ;
//! - `ICommonRegisteredStructureManager` est citée par **neuf fichiers** et sept
//!   de ses quinze membres seulement ont une réponse.
//!
//! # Où en est le port, membre par membre
//!
//! | Verdict | Interfaces | Membres |
//! | --- | ---: | ---: |
//! | couvert | **6** | 39 |
//! | couvert sauf le fil | **3** | 21 |
//! | partiel | **8** | 149 |
//!
//! Les trois lignes font 17 et 209, et le test
//! `the_three_verdicts_partition_the_209_members` le recalcule à chaque passage :
//! c'est la seule façon d'empêcher ce tableau de dériver de la table qu'il résume.
//!
//! **155 membres sur 209 ont une réponse portée** (74 %), **10 sont refusés**
//! nommément, **44 n'ont ni l'un ni l'autre**. Le refus n'est pas un trou : c'est
//! le port qui dit « ceci demande le fil » (`WIRE`), « ceci est une poignée
//! d'entité » (`ENTITY`), « ceci est un champ synchronisé vanilla » (`HANDLE`).
//!
//! | Interface | Java | Membres | Implémentée par | Portée par | Verdict |
//! | --- | ---: | ---: | --- | --- | --- |
//! | `IAnimalDataView` | 40 | 4 | `AnimalDataView:13` (**vue**) | **châssis** | partiel |
//! | `IAnimalManager` | 105 | 13 | `AnimalManager:32` | `manager_03::animal` | partiel |
//! | `ICitizenManager` | 185 | 25 | `CitizenManager:59` | `manager_04::citizens` | partiel |
//! | `IColonyPackageManager` | 98 | 14 | `ColonyPackageManager:29` | `manager_04::subscribers` | fil |
//! | `ICommonRegisteredStructureManager` | 248 | 15 | `RegisteredStructureManager:56` | `manager_05::registry` | partiel |
//! | `IEntityManager` | 116 | 13 | `CitizenManager:59` **et** `VisitorManager:38` | `manager_04::citizens` + `manager_07::visitors` | partiel |
//! | `IEventDescriptionManager` | 33 | 3 | `EventDescriptionManager:30` | `manager_04::events` | fil |
//! | `IEventManager` | 112 | 13 | `EventManager:32` | `manager_05::events` + `events::raid` | **couvert** |
//! | `IEventStructureManager` | 43 | 4 | `EventStructureManager:43` | `manager_05::structure` | **couvert** |
//! | `IGraveManager` | 94 | 10 | `GraveManager:41` | `manager_05::graves` | **couvert** |
//! | `IManagedAnimal` | 69 | 11 | `CavalryHorseEntity:83` (**entité**) | **châssis** | partiel |
//! | `IRaiderManager` | 208 | 25 | `RaidManager:76` | `manager_03::raid` | partiel |
//! | `IRegisteredStructureManager` | 286 | 35 | `RegisteredStructureManager:56` | `manager_05::registry` | partiel |
//! | `IReproductionManager` | 16 | 1 | `ReproductionManager:33` | `manager_06::reproduction` | **couvert** |
//! | `IStatisticsManager` | 121 | 12 | `StatisticsManager:22` | `advancements::stats` | partiel |
//! | `ITravellingManager` | 117 | 10 | `TravellingManager:30` | `manager_06::travelling` | **couvert** |
//! | `IVisitorManager` | 18 | 1 | `VisitorManager:38` | `manager_07::visitors` | **couvert** |
//!
//! # La trouvaille : les deux châssis sont exactement les deux non-gestionnaires
//!
//! **Quinze des dix-sept interfaces sont implémentées par un `*Manager`**, et
//! chacune a déjà un module qui en porte les règles : aucune ne demande un
//! châssis, même quand la moitié de ses membres reste ouverte (c'est du travail
//! dans un module qui existe, pas un module neuf).
//!
//! Les **deux autres** ne sont pas implémentées par un gestionnaire du tout —
//! et ce n'est pas une question de dossier : `RaidManager` vit lui aussi hors de
//! `core/colony/managers/` (`core/colony/events/raid/`) et reste un gestionnaire ;
//! ces deux-là n'en sont pas :
//!
//! - `IAnimalDataView` par `core/colony/AnimalDataView.java:13`, la **vue
//!   client** d'un animal — exactement ce qu'un mod wasm ne peut pas tenir (le
//!   `deserialize(FriendlyByteBuf)` de `:16` est [`WIRE`]) ;
//! - `IManagedAnimal` par `core/entity/other/cavalry/CavalryHorseEntity.java:83`,
//!   l'**entité** elle-même — elle porte ses deux `EntityDataAccessor`
//!   ([`HANDLE`]) et rend sa propre poignée ([`ENTITY`]).
//!
//! Ce sont **[`Iface::AnimalData`] et [`Iface::ManagedAnimal`]**, et ce sont
//! exactement les deux que [`wiring::summon`] refuse. La règle « pas de
//! gestionnaire Java ⇒ pas de module » n'est donc pas une intuition : elle tient
//! sur les dix-sept, et un test la vérifie
//! (`the_two_sheets_without_an_owner_are_the_two_java_does_not_implement_with_a_manager`).
//!
//! # Ce que ce module porte lui-même, et rien d'autre
//!
//! Deux règles qu'aucun autre module ne pouvait prendre, parce qu'elles
//! appartiennent au **contrat** et non à un gestionnaire :
//!
//! 1. [`offset_ticks`] — `IManagedAnimal:66-69` :
//!    `tickCount + OFFSET_TICK_MULTIPLIER * managedAnimalId`, avec
//!    `OFFSET_TICK_MULTIPLIER = 7` (`CitizenConstants.java:109`). C'est la seule
//!    formule de tout le dossier qui ne demande ni monde ni entité.
//! 2. [`delegation`] — les **sept** `default` qui ne font que déléguer :
//!    cinq dans `ITravellingManager` (`:20`, `:31`, `:50`, `:73`, `:98`) vers la
//!    surcharge `int`, et deux dans `ICitizenManager` (`:31`, `:44`) vers
//!    **`IEntityManager:84`** — une autre interface, ce qui n'est pas un détail :
//!    appeler `spawnOrCreateCitizen(donnée, monde)` traverse deux contrats.
//!
//! Les **dix** autres `default` portent une vraie règle et ne sont pas ici : les
//! quatre `getBestBuilding`, le `getBuilding` typé, `getRandomBuilding`,
//! `getFirstBuildingMatching` et `hasBuilding` sont l'affaire de
//! `manager_05::registry` (qui les rend en [`crate::manager_05::registry::Registry`]), et
//! `getOffsetTicks` est la règle 1.
//!
//! # Ce que ce module n'est pas
//!
//! - **Pas un `trait` par interface.** 209 signatures que rien n'appelle ne
//!   seraient pas un portage, seulement une copie qui ne peut pas se contredire.
//!   La table, elle, se compte : `api` et `methods` confrontent les 209 lignes à
//!   ce que chaque fichier déclare, et refusent de croire un total rond.
//! - **Pas une seconde réponse.** Chaque membre répondu cite un module qui
//!   existait avant ce fichier ; aucun symbole de ce module n'est une règle d'un
//!   gestionnaire. La liste des 44 membres ouverts est dans `MANQUANT.md`.
//! - **Pas de paquet, pas de poignée.** Les 10 refus sont nommés, avec leur
//!   raison, et ne sont pas contournés par un faux objet.
//!
//! **Données pures, règles pures** : aucun appel à l'hôte, aucune horloge, aucun
//! fil, aucun fichier — le même choix que `crate::colony`, `crate::citizens` et
//! `crate::manager_05`, et ce qui permet de compter 209 membres sans lancer le jeu.

pub mod api;
pub mod methods;
pub mod wiring;

#[cfg(test)]
mod tests;

pub use api::{
    COUNT, Iface, Implemented, NAMES_MENTIONED, Owner, SHEETS, Sheet, State, total_declared,
    total_java_lines,
};
pub use methods::{Kind, METHOD_COUNT, METHODS, Method, Returns};
pub use wiring::{
    ANSWER_COUNT, ANSWERS, Answer, DELEGATION, ENTITY, HANDLE, Home, Refusal, WIRE, answer_at, ask,
    summon,
};

use api::Iface::*;

/// `CitizenConstants.OFFSET_TICK_MULTIPLIER` (`api/util/constant/CitizenConstants.java:109`) :
/// le décalage entre deux animaux dont les ticks doivent tomber à des moments
/// différents — `7` tiques, pas `1`.
pub const OFFSET_TICK_MULTIPLIER: i32 = 7;
/// D'où vient [`OFFSET_TICK_MULTIPLIER`].
pub const OFFSET_TICK_MULTIPLIER_SOURCE: &str =
    "api/util/constant/CitizenConstants.java:109";

/// `IManagedAnimal.getOffsetTicks` (`:66-69`), mot pour mot :
/// `this.getEntity().tickCount + CitizenConstants.OFFSET_TICK_MULTIPLIER * this.getManagedAnimalId()`.
///
/// **Le dépassement est enveloppant, comme celui de Java.** `tickCount` est un
/// `int` qui ne redescend jamais (`Entity.tickCount`), et un serveur qui tourne
/// assez longtemps finit par le déborder ; Java ajoute alors en silence, et un
/// port qui paniquerait là changerait le comportement d'une colonie au bout de
/// 3,4 ans de jeu. `wrapping_*` est la traduction, pas une négligence.
pub fn offset_ticks(tick_count: i32, managed_animal_id: i32) -> i32 {
    tick_count.wrapping_add(OFFSET_TICK_MULTIPLIER.wrapping_mul(managed_animal_id))
}

/// Un `default` qui ne fait que renvoyer à une autre méthode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: ce port's own value, not a `mod_api` type
pub struct Delegation {
    /// L'interface qui déclare le `default`.
    pub of: Iface,
    /// La ligne du `default`.
    pub line: u32,
    /// L'interface qui porte la cible — pas toujours la même.
    pub to: Iface,
    /// Le nom de la cible.
    pub name: &'static str,
}

impl Delegation {
    /// Le membre visé — **la surcharge qui porte le corps**, jamais un autre
    /// `default`.
    ///
    /// La cible ne peut pas être trouvée par le seul nom : `isTravelling` a trois
    /// déclarations dont deux délèguent, et `methods::find` rend la première, qui
    /// est celle d'où l'on part. Un test vérifie qu'il n'y a **qu'une** surcharge
    /// sans corps par nom visé, sinon la cible serait ambiguë.
    pub fn target(&self) -> Option<&'static Method> {
        methods::declares(self.to)
            .find(|method| method.name == self.name && method.kind != Kind::Default)
    }
}

const fn delegation_row(of: Iface, line: u32, to: Iface, name: &'static str) -> Delegation {
    Delegation {
        of,
        line,
        to,
        name,
    }
}

/// Les sept `default` dont le corps est un simple renvoi, dans l'ordre des
/// fichiers. Aucun autre `default` des dix-sept n'est de cette espèce.
pub static DELEGATIONS: &[Delegation] = &[
    // `spawnOrCreateCitizen(data, world)` → `IEntityManager.spawnOrCreateCivilian(data, world, null, false)`
    delegation_row(CitizenManager, 31, EntityManager, "spawnOrCreateCivilian"),
    // `spawnOrCreateCitizen(data, world, pos)` → `IEntityManager.spawnOrCreateCivilian(data, world, List.of(pos), false)`
    delegation_row(CitizenManager, 44, EntityManager, "spawnOrCreateCivilian"),
    delegation_row(Travelling, 20, Travelling, "isTravelling"),
    delegation_row(Travelling, 31, Travelling, "isTravelling"),
    delegation_row(Travelling, 50, Travelling, "getTravellingTargetFor"),
    delegation_row(Travelling, 73, Travelling, "startTravellingTo"),
    delegation_row(Travelling, 98, Travelling, "finishTravellingFor"),
];

/// Le renvoi d'un `default`, quand c'en est un.
pub fn delegation(of: Iface, line: u32) -> Option<&'static Delegation> {
    DELEGATIONS
        .iter()
        .find(|delegation| delegation.of == of && delegation.line == line)
}
