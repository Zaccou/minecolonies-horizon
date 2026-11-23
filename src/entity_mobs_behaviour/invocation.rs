//! L'invocation : qui apparaît, où, combien, et à quelle cadence.
//!
//! Java reference : `core/colony/events/raid/HordeRaidEvent.java` (563 lignes),
//! `barbarianEvent/Horde.java` (116), `barbarianEvent/BarbarianRaidEvent.java` (147)
//! et ses quatre frères de horde, `AbstractShipRaidEvent.java` (587) et ses trois
//! frères de bateau, `pirateEvent/ShipBasedRaiderUtils.java` (464, pour le rayon
//! d'un spawner), `api/util/constant/ColonyConstants.java:74-86` (les parts de la
//! horde) et `api/configuration/ServerConfiguration.java:174-179` (les plafonds).
//!
//! # Une prémisse du brief est fausse : `RaiderMobSpawner` n'existe pas
//!
//! Le brief demande « les valeurs de `RaiderMobSpawner` et des `*Spawner` ». Mesuré
//! sur les 4 377 fichiers Java du dépôt :
//!
//! ```text
//! $ grep -rn "RaiderMobSpawner" .     → aucun résultat
//! $ find . -name "*Spawner*.java"     → aucun résultat
//! $ find . -name "*.java" | xargs grep -ln "class .*Spawner"  → aucun résultat
//! ```
//!
//! Il n'y a **aucune classe de spawner** dans MineColonies. Ce que le brief
//! cherchait est réparti en quatre endroits, et les quatre sont ici :
//!
//! | Ce qui est appelé « spawner » | Où c'est vraiment | Ce qui le porte |
//! | --- | --- | --- |
//! | la horde d'un raid | [`Horde`] | `barbarianEvent/Horde.java:50-58` |
//! | le point d'apparition | [`arrival`] | `HordeRaidEvent.java:335-355` |
//! | un bloc d'or de soute | `gold-block` (`ShipBasedRaiderUtils.setupSpawner`) | déjà porté par [`crate::util::raider`] |
//! | un bloc `SpawnerBlockEntity` vanilla | `setupSpawner` | même fichier, rayon [`SPAWNER_DISTANCE`] |
//!
//! Le plafond de population et la cadence, eux, sont **déjà portés** :
//! [`crate::manager_03::raid::raider_amount`] applique `maxRaiders` (80) et
//! [`crate::manager_03::raid::Manager`] porte les nuits entre deux raids. Ce module
//! n'en refait rien : il porte ce qui manquait, c'est-à-dire la **composition** et
//! l'**arrivée**.
//!
//! # La composition, et un piège de Java qui change un nombre
//!
//! ```java
//! public Horde(final int hordeSize)
//! {
//!     numberOfBosses  = Math.max(1, (int) (hordeSize * CHIEF_BARBARIANS_MULTIPLIER));
//!     numberOfArchers = Math.max(1, (int) (hordeSize * ARCHER_BARBARIANS_MULTIPLIER));
//!     numberOfRaiders = Math.max(hordeSize - numberOfBosses - numberOfArchers, 0);
//!     this.hordeSize  = numberOfArchers + numberOfRaiders + numberOfBosses;
//!     this.initialSize = hordeSize;      // ← le PARAMÈTRE, pas le champ
//! }
//! ```
//!
//! `this.initialSize = hordeSize` **n'assigne pas le champ** : le paramètre porte
//! le même nom et le masque (`Horde.java:43` déclare `initialSize`, `:38` déclare
//! `hordeSize`). `initialSize` vaut donc la taille **demandée**, tandis que
//! `hordeSize` vaut la taille **réellement composée** — et les deux diffèrent dès
//! qu'une part est plancherée : une horde de 3 veut 1 chef et 1 archer, donc
//! `hordeSize = 3`, mais une horde de **2** veut 1 chef + 1 archer + 0 raider =
//! `hordeSize = 2`… et une horde de **1** veut 1 + 1 + 0 = 2, alors qu'elle en a
//! demandé 1. [`Horde`] garde les deux champs, avec le leurre documenté et un test.

use crate::entity_mobs::constants as k;

use super::facts::{
    ARCHER_HORDE_SHARE, BIG_HORDE_SIZE, CAMPFIRE_TIME_CLOSE, CAMPFIRE_TIME_FAR, CAMPFIRE_TRIES,
    CHIEF_HORDE_SHARE, DROWNED_SHIP_DEPTH, HORDE_WAYPOINT_SPACING, MAX_LANDING_DISTANCE,
    MAX_RESPAWN_DEVIATION, MAX_SPAWN_DEVIATION, MEDIUM_HORDE_SIZE, MIN_CENTER_DISTANCE,
    RAID_MAX_NIGHTS, SHIP_MIN_CENTER_DISTANCE, SHIP_WAYPOINT_SPACING, SMALL_HORDE_SIZE,
    SPAWNER_DISTANCE, ADD_MAX_PIRATES,
};

// ---------------------------------------------------------------------------
// 1. La horde
// ---------------------------------------------------------------------------

/// `Horde` (`barbarianEvent/Horde.java:10-58`) : la composition exacte d'une
/// attaque terrestre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Horde {
    /// `initialSize` — la taille **demandée**, celle que
    /// [`crate::manager_03::raid::raider_amount`] a calculée.
    pub requested: i32,
    /// `numberOfBosses` : `max(1, (int)(requested * 0.1))`.
    pub bosses: i32,
    /// `numberOfArchers` : `max(1, (int)(requested * 0.3))`.
    pub archers: i32,
    /// `numberOfRaiders` : `max(requested - bosses - archers, 0)`.
    pub raiders: i32,
    /// `hordeSize` — la somme réelle, qui **diffère** de `requested` quand les deux
    /// planchers mordent.
    pub size: i32,
}

impl Horde {
    /// La composition d'une horde de `requested` raiders.
    ///
    /// Les deux parts sont des `(int)` de produit en `double`, donc tronquées vers
    /// zéro : 9 * 0.3 = 2.7 → **2** archers, et non 3.
    pub fn new(requested: i32) -> Horde {
        let bosses = 1.max((f64::from(requested) * CHIEF_HORDE_SHARE.v()) as i32);
        let archers = 1.max((f64::from(requested) * ARCHER_HORDE_SHARE.v()) as i32);
        let raiders = 0.max(requested - bosses - archers);
        Horde {
            requested,
            bosses,
            archers,
            raiders,
            size: bosses + archers + raiders,
        }
    }

    /// `getMessageID()` (`:65-81`) : 1 pour une petite horde, 4 pour une énorme.
    ///
    /// Les seuils sont **stricts** et se lisent sur `hordeSize`, pas sur
    /// `initialSize` : une horde composée de 5 est « moyenne » (le test `< 5` est
    /// faux), une de 4 « petite ».
    pub fn message_id(&self) -> i32 {
        if self.size < SMALL_HORDE_SIZE.v() as i32 {
            1
        } else if self.size < MEDIUM_HORDE_SIZE.v() as i32 {
            2
        } else if self.size < BIG_HORDE_SIZE.v() as i32 {
            3
        } else {
            4
        }
    }

    /// Le nombre de campfires (`HordeRaidEvent.java:260`) : `max(1, size / 5)`.
    pub fn campfires(&self) -> i32 {
        1.max(self.size / 5)
    }
}

// ---------------------------------------------------------------------------
// 2. L'arrivée : où, à quelle distance, et l'attente autour du feu
// ---------------------------------------------------------------------------

/// Le point d'arrivée d'une horde et son attente.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arrival {
    /// La horde apparaît à `MAX_SPAWN_DEVIATION` (300) blocs au plus du point
    /// prévu vers le centre, et à `MIN_CENTER_DISTANCE` (100) au moins du centre.
    pub max_deviation: i32,
    /// La distance minimale au centre.
    pub min_center: i32,
    /// Le nombre de campfires à poser.
    pub campfires: i32,
    /// Les nuits passées autour du feu avant l'assaut.
    pub campfire_nights: i32,
}

/// `campFireTime` (`HordeRaidEvent.java:343-352`) : **6** si la horde a spawné à
/// moins de 100 blocs du centre, **3** sinon.
///
/// Le calcul est l'inverse de l'intuition : une horde **proche** attend **plus**
/// longtemps. C'est voulu — elle est déjà à portée, l'attente donne au joueur le
/// temps de la voir venir.
pub fn campfire_nights(distance_sqr_to_center: f64) -> i32 {
    let min = MIN_CENTER_DISTANCE.v() as f64;
    if distance_sqr_to_center < min * min {
        CAMPFIRE_TIME_CLOSE.v() as i32
    } else {
        CAMPFIRE_TIME_FAR.v() as i32
    }
}

/// Une « nuit » de campfire dure-t-elle `500` tiques de jeu ?
///
/// `campFireTime` est décrémenté par `onUpdate` (`HordeRaidEvent.java:402-406`), que
/// `EventManager.onColonyTick` appelle (`EventManager.java:209`), lui-même appelé
/// par `Colony.worldTickSlow` — « Called every 500 ticks, for slower updates »
/// (`Colony.java:482-493`). Une attente de 3 vaut donc **1 500 tiques = 75 s**, et
/// de 6 vaut **150 s**. C'est cette seconde valeur que le joueur voit.
pub const SLOW_TICK: i64 = 500;

/// L'attente en tiques de jeu.
pub fn campfire_ticks(nights: i32) -> i64 {
    i64::from(nights) * SLOW_TICK
}

/// Le plan d'arrivée d'une horde.
pub fn horde_arrival(horde: &Horde, distance_sqr_to_center: f64) -> Arrival {
    Arrival {
        max_deviation: MAX_SPAWN_DEVIATION.v() as i32,
        min_center: MIN_CENTER_DISTANCE.v() as i32,
        campfires: horde.campfires(),
        campfire_nights: campfire_nights(distance_sqr_to_center),
    }
}

/// Le nombre d'essais par campfire (`HordeRaidEvent.java:261`).
pub fn campfire_tries() -> i32 {
    CAMPFIRE_TRIES.v() as i32
}

/// Les nuits avant dissolution (`:296-299`, `:123`) : `daysToGo` part à 3 et un
/// `onNightFall` le décrémente ; à `-1` l'événement passe `DONE`.
pub fn nights_until_dissolution() -> i32 {
    RAID_MAX_NIGHTS.v() as i32 + 1
}

/// La distance de réapparition d'un raider (`:417-424`, `:66`) : `10 * 16` = 160
/// blocs vers le centre, jamais à moins de 100.
pub fn respawn_deviation() -> i32 {
    MAX_RESPAWN_DEVIATION.v() as i32
}

// ---------------------------------------------------------------------------
// 3. Les bateaux
// ---------------------------------------------------------------------------

/// Les chiffres d'un raid par bateau (`AbstractShipRaidEvent.java`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ship {
    /// `MAX_LANDING_DISTANCE` : 200 blocs du point d'arrivée.
    pub landing: i32,
    /// `MIN_CENTER_DISTANCE` : 200 blocs du centre — le double d'une horde.
    pub min_center: i32,
    /// `WAYPOINT_SPACING` : 30 blocs, contre 20 pour une horde.
    pub waypoint_spacing: i32,
    /// `requiredPlayerRange` d'un spawner de soute : 30 blocs.
    pub spawner_range: i32,
}

/// Les chiffres d'un bateau.
pub fn ship() -> Ship {
    Ship {
        landing: MAX_LANDING_DISTANCE.v() as i32,
        min_center: SHIP_MIN_CENTER_DISTANCE.v() as i32,
        waypoint_spacing: SHIP_WAYPOINT_SPACING.v() as i32,
        spawner_range: SPAWNER_DISTANCE.v() as i32,
    }
}

/// `getMaxRaiderCount()` (`AbstractShipRaidEvent.java:425-428`) :
/// `spawners * 2 + 10`.
///
/// C'est le plafond propre au bateau : une soute à six spawners en fait sortir
/// 22 au plus, quelle que soit la difficulté du raid.
pub fn ship_max_raiders(spawners: i32) -> i32 {
    spawners * 2 + ADD_MAX_PIRATES.v() as i32
}

/// L'espacement des waypoints d'une horde, exposé pour la comparaison.
pub fn horde_waypoint_spacing() -> i32 {
    HORDE_WAYPOINT_SPACING.v() as i32
}

/// `DEPTH_REQ` (`DrownedPirateRaidEvent.java:47`) : le bateau noyé exige 13 blocs
/// de fond.
pub fn drowned_ship_depth() -> i32 {
    DROWNED_SHIP_DEPTH.v() as i32
}

// ---------------------------------------------------------------------------
// 4. Qui, exactement : les huit événements et leurs trois types
// ---------------------------------------------------------------------------

/// Le type qu'un événement demande pour chaque rôle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: Java answers `EntityType<?>`, and the drowned event answers null
pub enum RaiderType {
    /// Une ligne de [`crate::entity_mobs::types::KINDS`], par son chemin.
    Kind(&'static str),
    /// `DrownedPirateRaidEvent.getArcherRaiderType()` rend **`null`**
    /// (`:147-150`). Voir l'avertissement de [`EVENTS`].
    None,
}

/// Un événement de raid, tel que la table de [`crate::events::raid`] le connaît.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RaidEvent {
    /// L'identifiant d'événement, `minecolonies:<path>`.
    pub id: &'static str,
    /// `true` pour une horde (campfires, composition [`Horde`]), `false` pour un
    /// bateau (spawners de soute, plafond [`ship_max_raiders`]).
    pub horde: bool,
    /// `getNormalRaiderType()`.
    pub normal: RaiderType,
    /// `getArcherRaiderType()`.
    pub archer: RaiderType,
    /// `getBossRaiderType()`.
    pub boss: RaiderType,
    /// Le blueprint du bateau, `None` pour une horde.
    pub ship: Option<&'static str>,
    /// La ligne d'où les trois types sont lus.
    pub source: &'static str,
}

/// Les huit événements de raid et leurs trois types, mesurés un par un.
///
/// **Les noms de chemin sont ceux de [`crate::entity_mobs::types::KINDS`]**, donc
/// ceux d'`EntityInitializer` (`apiimp/initializer/EntityInitializer.java:99-361`) :
/// `amazon` est l'**archère** et `amazonspearman` le lancier, ce qui n'est pas
/// l'ordre auquel on s'attend.
///
/// **Le bateau noyé n'a pas d'archère.** `DrownedPirateRaidEvent.java:147-150` rend
/// `null`, et le seul lecteur est `ShipBasedRaiderUtils.setupSpawner` (`:88-101`)
/// qui passe ce type à `spawner.getSpawner().setEntityId(mob, …)` : un blueprint de
/// soute tagué `archer` demande donc un type nul au moteur. L'entité
/// `minecolonies:drownedarcherpirate` existe pourtant
/// (`EntityInitializer.java:241-246`) — elle n'est simplement jamais demandée par
/// cet événement. Le port enregistre `RaiderType::None` et ne comble pas le trou.
pub const EVENTS: [RaidEvent; 8] = [
    RaidEvent {
        id: "minecolonies:barbarian_raid",
        horde: true,
        normal: RaiderType::Kind("barbarian"),
        archer: RaiderType::Kind("archerbarbarian"),
        boss: RaiderType::Kind("chiefbarbarian"),
        ship: None,
        source: "core/colony/events/raid/barbarianEvent/BarbarianRaidEvent.java:124-141",
    },
    RaidEvent {
        id: "minecolonies:amazon_raid",
        horde: true,
        normal: RaiderType::Kind("amazonspearman"),
        archer: RaiderType::Kind("amazon"),
        boss: RaiderType::Kind("amazonchief"),
        ship: None,
        source: "core/colony/events/raid/amazonevent/AmazonRaidEvent.java:156-172",
    },
    RaidEvent {
        id: "minecolonies:egyptian_raid",
        horde: true,
        normal: RaiderType::Kind("mummy"),
        archer: RaiderType::Kind("archermummy"),
        boss: RaiderType::Kind("pharao"),
        ship: None,
        source: "core/colony/events/raid/egyptianevent/EgyptianRaidEvent.java:158-175",
    },
    RaidEvent {
        id: "minecolonies:norsemen_raid",
        horde: true,
        normal: RaiderType::Kind("shieldmaiden"),
        archer: RaiderType::Kind("norsemenarcher"),
        boss: RaiderType::Kind("norsemenchief"),
        ship: None,
        source: "core/colony/events/raid/norsemenevent/NorsemenRaidEvent.java:132-149",
    },
    RaidEvent {
        id: "minecolonies:pirate_ground_raid",
        horde: true,
        normal: RaiderType::Kind("pirate"),
        archer: RaiderType::Kind("archerpirate"),
        boss: RaiderType::Kind("chiefpirate"),
        ship: None,
        source: "core/colony/events/raid/pirateEvent/PirateGroundRaidEvent.java:143-159",
    },
    RaidEvent {
        id: "minecolonies:pirate_raid",
        horde: false,
        normal: RaiderType::Kind("pirate"),
        archer: RaiderType::Kind("archerpirate"),
        boss: RaiderType::Kind("chiefpirate"),
        ship: Some("pirate_ship"),
        source: "core/colony/events/raid/pirateEvent/PirateRaidEvent.java:70-87",
    },
    RaidEvent {
        id: "minecolonies:drowned_pirate_raid",
        horde: false,
        normal: RaiderType::Kind("drownedpirate"),
        archer: RaiderType::None,
        boss: RaiderType::Kind("drownedchiefpirate"),
        ship: Some("sunk_ship"),
        source: "core/colony/events/raid/pirateEvent/DrownedPirateRaidEvent.java:140-157",
    },
    RaidEvent {
        id: "minecolonies:norsemen_ship_raid",
        horde: false,
        normal: RaiderType::Kind("shieldmaiden"),
        archer: RaiderType::Kind("norsemenarcher"),
        boss: RaiderType::Kind("norsemenchief"),
        ship: Some("norsemen_ship"),
        source: "core/colony/events/raid/norsemenevent/NorsemenShipRaidEvent.java:77-94",
    },
];

/// L'événement d'un identifiant.
pub fn event(id: &str) -> Option<&'static RaidEvent> {
    EVENTS.iter().find(|event| event.id == id)
}

// ---------------------------------------------------------------------------
// 5. Les quotas : qui est accepté, qui est jeté
// ---------------------------------------------------------------------------

/// Le rôle d'un raider, du point de vue d'un quota d'événement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: `registerEntity` tests the three maps, in this order
pub enum Slot {
    /// Le premier test : un chef (`BarbarianRaidEvent.java:52`).
    Boss,
    /// Le second : un archer (`:58`).
    Archer,
    /// Le troisième : tout le reste (`:64`).
    Normal,
}

/// Ce que `registerEntity` fait d'une entité qui arrive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: Java either files it or discards it
pub enum Accepted {
    /// Une place restait : l'entité est enregistrée.
    Yes(Slot),
    /// Toutes les places du rôle sont prises : `entity.remove(DISCARDED)`
    /// (`BarbarianRaidEvent.java:70`).
    No,
}

/// La règle d'acceptation (`:44-71`), dans l'ordre des trois tests.
///
/// Deux choses que la lecture rapide rate :
///
/// 1. **un type qui n'est ni chef, ni archer, ni le type normal est jeté**, même
///    s'il reste de la place — c'est le `return` final de `:70` ;
/// 2. **le compteur d'un rôle ne descend que sur la mort d'un membre de ce rôle**
///    (`:82-98`), donc trois archers morts rouvrent trois places d'archer, et pas
///    une de plus.
pub fn accept(
    is_raider: bool,
    alive: bool,
    is_boss: bool,
    is_archer: bool,
    is_normal: bool,
    bosses: i32,
    archers: i32,
    raiders: i32,
    quota: &Horde,
) -> Accepted {
    if !is_raider || !alive {
        return Accepted::No;
    }
    if is_boss {
        return if bosses < quota.bosses {
            Accepted::Yes(Slot::Boss)
        } else {
            Accepted::No
        };
    }
    if is_archer {
        return if archers < quota.archers {
            Accepted::Yes(Slot::Archer)
        } else {
            Accepted::No
        };
    }
    if is_normal {
        return if raiders < quota.raiders {
            Accepted::Yes(Slot::Normal)
        } else {
            Accepted::No
        };
    }
    Accepted::No
}

/// La fin d'une horde (`BarbarianRaidEvent.java:100-105`) : chaque mort décrémente
/// `hordeSize`, et zéro passe l'événement `DONE`.
pub fn horde_over(size: i32) -> bool {
    size <= 0
}

/// `unregisterEntity` (`HordeRaidEvent.java:200-214`) : un raider **retiré** pendant
/// un raid actif est remis en file pour réapparaître.
///
/// Trois conditions, toutes nécessaires : l'entité était enregistrée, le raid est
/// `PROGRESSING` (pas `PREPARING`, pas `WAITING`), et la colonie est `ACTIVE`. Un
/// raider qui meurt (`onEntityDeath`) **n'est pas** réapparu : c'est
/// `unregisterEntity` seul qui remplit la file, et un cadavre passe par
/// `onEntityDeath`.
pub fn respawns(registered: bool, progressing: bool, colony_active: bool) -> bool {
    registered && progressing && colony_active
}

// ---------------------------------------------------------------------------
// 6. Les plafonds de configuration
// ---------------------------------------------------------------------------

/// Les trois réglages serveur qui bornent l'invocation, avec leur valeur par défaut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// `maxRaiders` : 80 (`ServerConfiguration.java:174`).
    pub max_raiders: i32,
    /// `enablecolonyraids` : `true` (`:172`).
    pub raids_enabled: bool,
    /// `raidersbreakdoors` : `true` (`:179`).
    pub break_doors: bool,
}

/// Les valeurs par défaut du serveur.
pub fn default_limits() -> Limits {
    Limits {
        max_raiders: super::facts::MAX_RAIDERS_DEFAULT.v() as i32,
        raids_enabled: true,
        break_doors: true,
    }
}

/// La portée d'un `LookAtPlayerGoal` des deux buts d'observation, réexportée ici
/// pour que le rapport n'ait pas à citer deux modules pour la même question.
pub fn watch_distance() -> f64 {
    k::MAX_WATCH_DISTANCE.v()
}
