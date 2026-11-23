//! Ce qu'une entité hostile observe pour décider : le sujet, ses deux
//! difficultés, et les quelques constantes que les six `aitasks` déclarent
//! elles-mêmes.
//!
//! Java reference, relative à `minecolonies-src/src/main/java/com/minecolonies/` :
//! `core/entity/mobs/aitasks/` (6 fichiers, 672 lignes), `core/entity/mobs/registry/
//! MobAIRegistry.java` (173), `core/entity/mobs/EntityMercenary.java` (577),
//! `core/entity/mobs/EntityMercenaryAI.java` (273), `core/entity/mobs/
//! AnimalColonyHandler.java` (167), et les 18 `core/entity/mobs/{raider,camp}/*`
//! dont les seules lignes de comportement sont les `initStatsFor` (déjà portés par
//! [`crate::entity_mobs::stats`]).
//!
//! # Deux « difficultés » qui n'ont rien à voir
//!
//! C'est le piège de tout ce module, et il se voit sur une seule ligne de code :
//!
//! | Question | Réponse | Où |
//! | --- | --- | --- |
//! | `getDifficulty()` — ce que les **buts** lisent | `1.0` pour **toute** entité de camp, le champ de raid pour un raider | `api/entity/mobs/AbstractEntityMinecoloniesMonster.java:407-410`, `AbstractEntityMinecoloniesRaider.java:540-543` |
//! | la difficulté passée à `initStatsFor` — ce que les **stats** lisent | `world.getDifficulty().getId() + 0.1` pour un camp, le niveau de raid pour un raider | `api/entity/mobs/barbarians/AbstractEntityBarbarian.java:31`, `core/stats` |
//!
//! Les deux ne coïncident jamais. Un barbare de camp en Hard a `armour = 3.1` et
//! `damage = 6`, mais un `getDifficulty()` de **1** : il n'a donc ni la portée
//! étendue (`EXTENDED_REACH_DIFFICULTY = 1.9`) ni la vitesse de combat majorée
//! (`ADD_SPEED_DIFFICULTY = 2.3`), et un archer de camp tire à
//! `20 * max(1, 2) = 40` blocs comme en Easy. [`Subject::effective_difficulty`]
//! répond à la première question ; la seconde est
//! [`crate::entity_mobs::stats::camp_stats`] et
//! [`crate::entity_mobs::stats::base_health_for_raid_level`], qui existent déjà et
//! ne sont pas redupliquées ici.
//!
//! # Aucun `mod_api`
//!
//! Comme [`crate::entity_ai`], ce module est **décision et non exécution** : il ne
//! tick pas, ne pathfind pas, ne frappe pas. Chaque règle rend ce qu'elle veut
//! faire (`walk::Walk::Waypoint`, `fight::Hooks`, `door::BreakRoll`) et laisse
//! l'appelant l'exécuter. Les primitives qui manquent pour agir sont nommées dans
//! `MANQUANT.md`, jamais simulées.
//!
//! **Le hasard est un fait.** `getRandom()` apparaît dans le camp walk, les
//! campfires, le choix du bâtiment, la porte, le mercenaire. Chaque tirage est un
//! champ des faits (`*_roll`), pour qu'une règle reste rejouable.

use crate::ai::facts::Pos;
use crate::entity_ai::{Tuned, TunedF};
use crate::entity_mobs::types::{Kind, Role};

// ---------------------------------------------------------------------------
// 1. Le sujet : qui décide
// ---------------------------------------------------------------------------

/// Une entité hostile, telle que les six buts la lisent.
///
/// **Les 36 types sont une table, pas 36 classes.** `core/entity/mobs/` écrit 18
/// classes de raid et 18 de camp, dont la plus longue fait 44 lignes et dont 36
/// n'ont que leur constructeur : tout ce qu'elles portent est déjà dans
/// [`Kind`](crate::entity_mobs::types::Kind) (`stats::Variant`, `archer`,
/// `movement_handler`, `delay`). Ce module ajoute **le seul fait que la table ne
/// peut pas porter** : la difficulté de raid, qui n'est connue qu'à l'exécution
/// (`AbstractEntityMinecoloniesRaider.java:536-537`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Subject {
    /// La ligne des 36 types.
    pub kind: &'static Kind,
    /// Le champ `difficulty` du raider, posé par `initStatsFor`
    /// (`AbstractEntityMinecoloniesRaider.java:536-537`). **Ignoré pour un camp**,
    /// voir [`Subject::effective_difficulty`].
    pub raid_difficulty: f64,
    /// `blockPosition()`.
    pub at: Pos,
    /// `getSpawnPos()` — le point de naissance, qui n'est pas la position courante
    /// et qui n'est jamais `null` pour un raider (`AbstractEntityMinecoloniesMonster.
    /// java:333-346`).
    pub spawn_pos: Option<Pos>,
    /// `getColony() != null` : un raider a une colonie, une entité de camp non.
    pub has_colony: bool,
}

impl Subject {
    /// Un raider de raid, à sa difficulté.
    pub fn raider(kind: &'static Kind, raid_difficulty: f64, at: Pos) -> Subject {
        Subject {
            kind,
            raid_difficulty,
            at,
            spawn_pos: Some(at),
            has_colony: true,
        }
    }

    /// Une entité de camp : pas de colonie, difficulté de but figée à 1.
    pub fn camp(kind: &'static Kind, at: Pos) -> Subject {
        Subject {
            kind,
            raid_difficulty: 1.0,
            at,
            spawn_pos: Some(at),
            has_colony: false,
        }
    }

    /// `getDifficulty()` — **la** difficulté que les buts lisent.
    ///
    /// Un camp répond `1` quoi qu'il arrive : la classe abstraite de famille ne
    /// redéfinit pas `getDifficulty`, donc c'est
    /// `AbstractEntityMinecoloniesMonster.java:407-410` qui répond, et c'est une
    /// constante. C'est ce qui fait qu'un archer de camp, même en Hard, tire à 40
    /// blocs et ne perce jamais ses flèches.
    pub fn effective_difficulty(&self) -> f64 {
        if self.kind.camp {
            1.0
        } else {
            self.raid_difficulty
        }
    }

    /// `mob instanceof IArcherMobEntity` — le marqueur que testent
    /// `MobAIRegistry.java:54` **et** `RaiderMobUtils.java:165`.
    ///
    /// Ce n'est pas `role == Archer` : quatre chefs le portent aussi
    /// (`amazonchief`, `campamazonchief`, `pharao`, `camppharao`), et c'est pour
    /// ça qu'ils tirent à l'arc.
    pub fn archer(&self) -> bool {
        self.kind.archer
    }

    /// `mob instanceof IRangedMobEntity`, qui **n'est pas** `IArcherMobEntity`.
    ///
    /// Mesuré : `IArcherMobEntity.java:6` *et* `ISpearmanMobEntity.java:6`
    /// étendent `IRangedMobEntity`. Un **lancier amazon est donc ranged sans être
    /// archer** : il reçoit `RaiderMeleeAI` (car `!(… instanceof IArcherMobEntity)`)
    /// *et* `RaiderRangedAI`. Voir [`super::goals::tasks_for`].
    pub fn ranged(&self) -> bool {
        self.kind.archer || self.kind.role == Role::Spearman
    }

    /// `!(mob instanceof IArcherMobEntity)` — la condition de `RaiderMeleeAI`
    /// (`MobAIRegistry.java:54`).
    pub fn melee(&self) -> bool {
        !self.kind.archer
    }

    /// `mob instanceof AbstractEntityMinecoloniesRaider` : le but de marche est
    /// `RaiderWalkAI`, sinon `CampWalkAI` (`MobAIRegistry.java:56-57`).
    ///
    /// **Ce n'est pas `!kind.camp`.** Les deux moitiés coïncident sur les 36 lignes
    /// (mesuré : `types::KINDS` donne 18 `camp == true`, et ce sont exactement les
    /// classes qui descendent de `AbstractEntityMinecoloniesMonster`), mais la
    /// question que Java pose est celle de la classe, pas du nom — et c'est elle
    /// que [`Subject::is_raider`] répond.
    pub fn is_raider(&self) -> bool {
        !self.kind.camp
    }
}

// ---------------------------------------------------------------------------
// 2. Un utilitaire que `Pos` n'a pas, et qui n'existe qu'une fois
// ---------------------------------------------------------------------------

/// `BlockPos.distManhattan` — « distance de taxi », celle que
/// `ShipBasedRaiderUtils.chooseWaypointFor` compare (`:444`, `:445`, `:452`,
/// `:457`).
///
/// `Pos::dist_sqr` est euclidien et `Pos::dist_2d` horizontal : aucune des deux
/// n'est celle-ci, et confondre les deux fait choisir un autre waypoint.
/// [`crate::manager_03::raid::manhattan`] fait le même calcul sur des `[i32; 3]` ;
/// c'est la même règle sur un autre type, pas une seconde règle.
pub fn manhattan(a: Pos, b: Pos) -> i32 {
    (a.x - b.x).abs() + (a.y - b.y).abs() + (a.z - b.z).abs()
}

// ---------------------------------------------------------------------------
// 3. Les constantes que les six `aitasks` déclarent elles-mêmes
// ---------------------------------------------------------------------------

// --- CampWalkAI.java -------------------------------------------------------

/// `TICKS_SECOND * 30` (`CampWalkAI.java:40`) : la transition est vue toutes les
/// `600` **tiques de jeu**.
///
/// **Pourquoi 600 et pas 120 de tiques machine.** `TickRateStateMachine` décrémente
/// `ticksToUpdate` de son propre `tickRate` à chaque appel
/// (`TickRateStateMachine.java:117-121`), et la machine d'un monstre tourne à
/// `ENTITY_AI_TICKRATE = 5` (`AbstractEntityMinecoloniesMonster.java:81`). Une
/// transition à `600` est donc vue 120 fois, soit **600 tiques de jeu = 30 s** :
/// l'auteur a écrit des tiques de jeu, et c'est bien ce que le jeu fait.
pub const CAMP_WALK_TICK: Tuned = Tuned::new(600, "core/entity/mobs/aitasks/CampWalkAI.java:40");

/// La boîte de marche du camp : `startPos.offset(-10, -5, -10)` à
/// `startPos.offset(10, 5, 10)` (`CampWalkAI.java:51`).
pub const CAMP_BOX_HORIZONTAL: Tuned =
    Tuned::new(10, "core/entity/mobs/aitasks/CampWalkAI.java:51");
/// La demi-hauteur de la même boîte (`:51`).
pub const CAMP_BOX_VERTICAL: Tuned = Tuned::new(5, "core/entity/mobs/aitasks/CampWalkAI.java:51");
/// `walkToRandomPosWithin(entity, 10, 0.6, box)` (`:54`) : le rayon.
pub const CAMP_WALK_RADIUS: Tuned =
    Tuned::new(10, "core/entity/mobs/aitasks/CampWalkAI.java:54");
/// La vitesse du même appel (`:54`).
pub const CAMP_WALK_SPEED: TunedF =
    TunedF::new(0.6, "core/entity/mobs/aitasks/CampWalkAI.java:54");

// --- RaiderWalkAI.java -----------------------------------------------------

/// Le `80` du `TickingTransition` (`RaiderWalkAI.java:51`) : **80 tiques de jeu,
/// soit 4 s** — le raider repense sa marche seize fois plus souvent que l'entité de
/// camp.
pub const RAIDER_WALK_TICK: Tuned =
    Tuned::new(80, "core/entity/mobs/aitasks/RaiderWalkAI.java:51");

/// `TICKS_SECOND * 240` (`:79`) : un bâtiment cible reste choisi 4 800 tiques
/// (4 minutes) avant qu'on en reprenne un au hasard.
pub const RETARGET_TICKS: Tuned =
    Tuned::new(4800, "core/entity/mobs/aitasks/RaiderWalkAI.java:79");

/// `TICKS_SECOND * 30` (`:102`) : après être arrivé à moins de 5 blocs du
/// bâtiment, le raider se donne 600 tiques avant de le visiter.
pub const ARRIVED_PAUSE_TICKS: Tuned =
    Tuned::new(600, "core/entity/mobs/aitasks/RaiderWalkAI.java:102");

/// Le rayon d'arrivée au bâtiment : `blockPosition().distSqr(targetBlock) < 25`
/// (`:100`), c'est-à-dire **5 blocs**.
pub const BUILDING_ARRIVAL_SQR: Tuned =
    Tuned::new(25, "core/entity/mobs/aitasks/RaiderWalkAI.java:100");

/// `walkToPos(raider, moveToPos, 4, false, …)` (`:83`) : la distance d'arrivée du
/// premier trajet vers le waypoint.
pub const WAYPOINT_REACH: Tuned =
    Tuned::new(4, "core/entity/mobs/aitasks/RaiderWalkAI.java:83");
/// `walkToPos(raider, moveToPos, 7, true, …)` (`:119`) : la distance d'arrivée du
/// second trajet, celui qui reprend après un chemin terminé.
pub const WAYPOINT_REACH_RESUMED: Tuned =
    Tuned::new(7, "core/entity/mobs/aitasks/RaiderWalkAI.java:119");
/// La vitesse normale d'un trajet de raider (`:83`, `:119`).
pub const WAYPOINT_SPEED: TunedF =
    TunedF::new(1.1, "core/entity/mobs/aitasks/RaiderWalkAI.java:83");
/// La vitesse quand `moveToPos.distManhattan(wayPoints.get(0)) > 50` (`:83`) : un
/// raider qui longe la colonie presse le pas.
pub const WAYPOINT_SPEED_FAR: TunedF =
    TunedF::new(1.8, "core/entity/mobs/aitasks/RaiderWalkAI.java:83");

/// Le seuil du pas pressé : `> 50` blocs de Manhattan jusqu'au **premier**
/// waypoint (`:83`).
pub const FAR_WAYPOINT_THRESHOLD: Tuned =
    Tuned::new(50, "core/entity/mobs/aitasks/RaiderWalkAI.java:83");

/// `walkToRandomPosWithin(raider, 10, 0.7, corners)` (`:88`) — la visite du
/// bâtiment : rayon 10, vitesse 0.7.
pub const BUILDING_VISIT_RADIUS: Tuned =
    Tuned::new(10, "core/entity/mobs/aitasks/RaiderWalkAI.java:88");
/// La vitesse de la même visite (`:88`).
pub const BUILDING_VISIT_SPEED: TunedF =
    TunedF::new(0.7, "core/entity/mobs/aitasks/RaiderWalkAI.java:88");
/// La chance de sortir du bâtiment après la visite :
/// `raider.getRandom().nextDouble() < 0.25` (`:89`).
pub const LEAVE_BUILDING_CHANCE: TunedF =
    TunedF::new(0.25, "core/entity/mobs/aitasks/RaiderWalkAI.java:89");

/// `raider.level.random.nextInt(1000)` (`:143`) : le campfire choisi tient entre 0
/// et 999 tiques avant d'être remplacé.
pub const CAMPFIRE_REROLL_BOUND: Tuned =
    Tuned::new(1000, "core/entity/mobs/aitasks/RaiderWalkAI.java:143");
/// `walkToRandomPosAround(raider, campFire, 10, 0.7)` (`:144`) : le rayon autour du
/// feu.
pub const CAMPFIRE_WALK_RADIUS: Tuned =
    Tuned::new(10, "core/entity/mobs/aitasks/RaiderWalkAI.java:144");
/// La vitesse autour du feu (`:144`).
pub const CAMPFIRE_WALK_SPEED: TunedF =
    TunedF::new(0.7, "core/entity/mobs/aitasks/RaiderWalkAI.java:144");

// --- RaiderRangedAI.java ---------------------------------------------------

/// `ATTACK_DELAY` (`RaiderRangedAI.java:38`) : 60 tiques entre deux flèches, « 3 s »
/// comme le dit le commentaire de `:37`.
pub const RANGED_ATTACK_DELAY: Tuned =
    Tuned::new(60, "core/entity/mobs/aitasks/RaiderRangedAI.java:38");
/// `BOW_HOLDING_DELAY` (`:43`) : l'arc est bandé 40 tiques avant le tir.
pub const BOW_HOLDING_DELAY: Tuned =
    Tuned::new(40, "core/entity/mobs/aitasks/RaiderRangedAI.java:43");
/// `ARROW_PIERCE_DIFFICULTY` (`:48`) : au-dessus de 3.0 de difficulté, `pierceLevel`
/// passe à 2 (`:120-123`).
pub const ARROW_PIERCE_DIFFICULTY: TunedF =
    TunedF::new(3.0, "core/entity/mobs/aitasks/RaiderRangedAI.java:48");
/// `COMBAT_MOVEMENT_SPEED` (`:53`) : 1.1, **fixe** — l'archer ne gagne aucune
/// vitesse avec la difficulté, contrairement au corps à corps.
pub const RANGED_MOVE_SPEED: TunedF =
    TunedF::new(1.1, "core/entity/mobs/aitasks/RaiderRangedAI.java:53");
/// `MAX_ATTACK_DISTANCE` (`:58`) : 20 blocs, **multipliés** par
/// `max(difficulty, 2.0)` (`:152`).
pub const RANGED_MAX_DISTANCE: TunedF =
    TunedF::new(20.0, "core/entity/mobs/aitasks/RaiderRangedAI.java:58");
/// `PITCH_MULTIPLIER` (`:63`).
pub const PITCH_MULTIPLIER: TunedF =
    TunedF::new(0.4, "core/entity/mobs/aitasks/RaiderRangedAI.java:63");
/// `BASE_PITCH` (`:64`).
pub const BASE_PITCH: TunedF = TunedF::new(0.8, "core/entity/mobs/aitasks/RaiderRangedAI.java:64");
/// `PITCH_DIVIDER` (`:65`).
pub const PITCH_DIVIDER: TunedF =
    TunedF::new(1.0, "core/entity/mobs/aitasks/RaiderRangedAI.java:65");
/// Le compteur de vol au-delà duquel la cible est « en vol » :
/// `flightCounter > 5` (`:91`, `:113`).
pub const FLIGHT_COUNTER_LIMIT: Tuned =
    Tuned::new(5, "core/entity/mobs/aitasks/RaiderRangedAI.java:91");
/// `arrowEntity.setBaseDamage(10)` (`:117`) : une cible volante prend **10**, quelle
/// que soit l'arme.
pub const FLYING_ARROW_DAMAGE: TunedF =
    TunedF::new(10.0, "core/entity/mobs/aitasks/RaiderRangedAI.java:117");
/// `arrowEntity.setSecondsOnFire(10)` (`:116`).
pub const FLYING_ARROW_FIRE_SECONDS: Tuned =
    Tuned::new(10, "core/entity/mobs/aitasks/RaiderRangedAI.java:116");
/// `getAttackDelay()` d'une cible volante (`:160`) : 10 tiques au lieu de 60.
pub const FLYING_ATTACK_DELAY: Tuned =
    Tuned::new(10, "core/entity/mobs/aitasks/RaiderRangedAI.java:160");
/// `CombatUtils.shootArrow(arrowEntity, target, 10.0f)` (`:126`) : la vitesse
/// initiale de la flèche.
pub const ARROW_VELOCITY: TunedF =
    TunedF::new(10.0, "core/entity/mobs/aitasks/RaiderRangedAI.java:126");
/// `arrowEntity.setPierceLevel((byte) 2)` (`:122`).
pub const ARROW_PIERCE_LEVEL: Tuned =
    Tuned::new(2, "core/entity/mobs/aitasks/RaiderRangedAI.java:122");
/// `customArrowEntity.setWaterInertia(0.99f)` (`:109`) — les archers noyés tirent
/// sous l'eau.
pub const DROWNED_ARROW_INERTIA: TunedF =
    TunedF::new(0.99, "core/entity/mobs/aitasks/RaiderRangedAI.java:109");

// --- EntityAIBreakDoor.java ------------------------------------------------

/// `difficulty.getId() < 2` (`EntityAIBreakDoor.java:90`) : en Peaceful (0) et en
/// Easy (1) la porte ne casse **jamais**, même si le raider la frappe.
pub const BREAK_DOOR_MIN_DIFFICULTY: Tuned =
    Tuned::new(2, "core/entity/mobs/aitasks/EntityAIBreakDoor.java:90");
/// `double fasterBreakPerXNearby = 5` (`:103`) : cinq raiders par « cran » de
/// vitesse de casse.
pub const FASTER_BREAK_PER_X_NEARBY: TunedF =
    TunedF::new(5.0, "core/entity/mobs/aitasks/EntityAIBreakDoor.java:103");
/// `getBoundingBox().inflate(5)` (`:114`) : le compte de raiders voisins se fait
/// dans une boîte gonflée de 5 blocs.
pub const NEARBY_RAIDER_INFLATE: Tuned =
    Tuned::new(5, "core/entity/mobs/aitasks/EntityAIBreakDoor.java:114");
/// `BlockPosUtil.getDistanceSquared(…, doorPos) < 100 * 100` (`:127`) : les gardes
/// alertés sont à moins de 100 blocs de la porte.
pub const GUARD_ALERT_RADIUS: Tuned =
    Tuned::new(100, "core/entity/mobs/aitasks/EntityAIBreakDoor.java:127");
/// `i < possibleGuards.size() && i <= 3` (`:141`) : **quatre** gardes reçoivent le
/// point de patrouille temporaire, pas trois.
pub const GUARDS_TO_ALERT: Tuned =
    Tuned::new(4, "core/entity/mobs/aitasks/EntityAIBreakDoor.java:141");
/// `multiply(3, 0, 3)` (`:139`) : le point de patrouille est trois blocs en retrait
/// de la porte, vers le centre de la colonie.
pub const PATROL_OFFSET: Tuned = Tuned::new(3, "core/entity/mobs/aitasks/EntityAIBreakDoor.java:139");
/// `getDestroySpeed(mob.level, doorPos)` puis `1 +` (`:68`) : la dureté de la porte
/// est sa vitesse de destruction **plus un**.
pub const HARDNESS_BONUS: Tuned =
    Tuned::new(1, "core/entity/mobs/aitasks/EntityAIBreakDoor.java:68");

// --- EntityMercenary.java / EntityMercenaryAI.java --------------------------

/// `SLAP_INTERVAL` (`EntityMercenary.java:77`) : une gifle toutes les 100 tiques.
pub const SLAP_INTERVAL: Tuned = Tuned::new(100, "core/entity/mobs/EntityMercenary.java:77");
/// `TICKS_FOURTY_MIN` (`api/util/constant/Constants.java:34`) : `20 * 60 * 40` =
/// 48 000 tiques, la durée de vie d'un mercenaire **et** le délai avant d'en
/// rappeler.
pub const MERCENARY_LIFETIME: Tuned = Tuned::new(
    48000,
    "api/util/constant/Constants.java:34 (TICKS_SECOND * SECONDS_A_MINUTE * 40)",
);
/// La division du nombre de citoyens (`EntityMercenary.java:497`).
pub const MERCENARY_PER_CITIZENS: Tuned =
    Tuned::new(10, "core/entity/mobs/EntityMercenary.java:497");
/// Le `+ 3` du même calcul (`:498`).
pub const MERCENARY_BASE_COUNT: Tuned =
    Tuned::new(3, "core/entity/mobs/EntityMercenary.java:498");
/// `spawnEventTime = 15` (`:281`) et `17` pour le chef (`:294`) : la parade dure
/// 15 tiques, 17 pour celui qui la mène.
pub const SPAWN_EVENT_TIME: Tuned = Tuned::new(15, "core/entity/mobs/EntityMercenary.java:281");
/// La parade menée par le chef (`:294`).
pub const LEADER_SPAWN_EVENT_TIME: Tuned =
    Tuned::new(17, "core/entity/mobs/EntityMercenary.java:294");
/// `MAX_HEALTH` du mercenaire (`:181`).
pub const MERCENARY_MAX_HEALTH: TunedF =
    TunedF::new(60.0, "core/entity/mobs/EntityMercenary.java:181");
/// `MOVEMENT_SPEED` du mercenaire (`:179`) — **0.3, pas `MOVEMENT_SPEED` de
/// `RaiderConstants` (0.25)**.
pub const MERCENARY_SPEED: TunedF =
    TunedF::new(0.3, "core/entity/mobs/EntityMercenary.java:179");
/// `doPush` soigne 1.0 (`:414`).
pub const SLAP_DAMAGE: TunedF = TunedF::new(1.0, "core/entity/mobs/EntityMercenary.java:414");
/// `handler.extractItem(slot, 5, false)` (`:422`, et `:166` dans l'AI).
pub const STEAL_AMOUNT: Tuned = Tuned::new(5, "core/entity/mobs/EntityMercenary.java:422");
/// `MAX_BLOCK_CHASE_DISTANCE` (`EntityMercenaryAI.java:30`).
pub const MAX_CHASE_DISTANCE: Tuned =
    Tuned::new(50, "core/entity/mobs/EntityMercenaryAI.java:30");
/// `MAX_STUCK_TIME` (`:35`).
pub const MAX_STUCK_TIME: Tuned = Tuned::new(10, "core/entity/mobs/EntityMercenaryAI.java:35");
/// `ATTACK_DELAY = 5`, compté en **tiques de machine** (`:80`) — la machine des
/// buts tourne toutes les 5 tiques de jeu, donc 25 tiques de jeu entre deux coups.
pub const MERCENARY_ATTACK_DELAY: Tuned =
    Tuned::new(5, "core/entity/mobs/EntityMercenaryAI.java:80");
/// `MELEE_ATTACK_DIST = 2` (`:85`) : `distance < 2`.
pub const MERCENARY_ATTACK_DIST: Tuned =
    Tuned::new(2, "core/entity/mobs/EntityMercenaryAI.java:85");
/// `hurt(…, 15)` (`EntityMercenaryAI.java:241`) : un mercenaire frappe 15, en dur.
pub const MERCENARY_HIT_DAMAGE: TunedF =
    TunedF::new(15.0, "core/entity/mobs/EntityMercenaryAI.java:241");
/// `setSecondsOnFire(3)` (`:242`).
pub const MERCENARY_FIRE_SECONDS: Tuned =
    Tuned::new(3, "core/entity/mobs/EntityMercenaryAI.java:242");
/// `rand.nextInt(4) == 0` (`:176`) : une patrouille sur quatre vise un bâtiment.
pub const BUILDING_PATROL_CHANCE: Tuned =
    Tuned::new(4, "core/entity/mobs/EntityMercenaryAI.java:176");
/// `getRandomPosition(…, 10, 27)` (`:184`) : les autres visent un point entre 10 et
/// 27 blocs.
pub const PATROL_RANDOM_MIN: Tuned =
    Tuned::new(10, "core/entity/mobs/EntityMercenaryAI.java:184");
/// Le plafond du même tirage (`:184`).
pub const PATROL_RANDOM_MAX: Tuned =
    Tuned::new(27, "core/entity/mobs/EntityMercenaryAI.java:184");

// ---------------------------------------------------------------------------
// 4. Ce que l'invocation ajoute (les chiffres qui ne sont dans aucune des 56
//    classes d'entité, mais qui décident qui apparaît)
// ---------------------------------------------------------------------------

/// `ARCHER_BARBARIANS_MULTIPLIER` (`api/util/constant/ColonyConstants.java:74`) :
/// 30 % de la horde sont des archers.
pub const ARCHER_HORDE_SHARE: TunedF =
    TunedF::new(0.30, "api/util/constant/ColonyConstants.java:74");
/// `CHIEF_BARBARIANS_MULTIPLIER` (`:75`) : 10 % sont des chefs.
pub const CHIEF_HORDE_SHARE: TunedF =
    TunedF::new(0.10, "api/util/constant/ColonyConstants.java:75");
/// `SMALL_HORDE_SIZE` (`:84`).
pub const SMALL_HORDE_SIZE: Tuned = Tuned::new(5, "api/util/constant/ColonyConstants.java:84");
/// `MEDIUM_HORDE_SIZE` (`:85`).
pub const MEDIUM_HORDE_SIZE: Tuned = Tuned::new(10, "api/util/constant/ColonyConstants.java:85");
/// `BIG_HORDE_SIZE` (`:86`).
pub const BIG_HORDE_SIZE: Tuned = Tuned::new(20, "api/util/constant/ColonyConstants.java:86");

/// `MAX_SPAWN_DEVIATION` (`HordeRaidEvent.java:61`) : la horde apparaît à 300 blocs
/// au plus de son point d'arrivée prévu.
pub const MAX_SPAWN_DEVIATION: Tuned =
    Tuned::new(300, "core/colony/events/raid/HordeRaidEvent.java:61");
/// `MAX_RESPAWN_DEVIATION` (`:66`) : `10 * 16` = 160 blocs pour un raider qui
/// réapparaît.
pub const MAX_RESPAWN_DEVIATION: Tuned =
    Tuned::new(160, "core/colony/events/raid/HordeRaidEvent.java:66");
/// `MIN_CENTER_DISTANCE` (`:71`) : jamais à moins de 100 blocs du centre.
pub const MIN_CENTER_DISTANCE: Tuned =
    Tuned::new(100, "core/colony/events/raid/HordeRaidEvent.java:71");
/// `WAYPOINT_SPACING` d'une horde (`:56`).
pub const HORDE_WAYPOINT_SPACING: Tuned =
    Tuned::new(20, "core/colony/events/raid/HordeRaidEvent.java:56");
/// `campFireTime = 6` quand la horde est à moins de 100 blocs (`:347`).
pub const CAMPFIRE_TIME_CLOSE: Tuned =
    Tuned::new(6, "core/colony/events/raid/HordeRaidEvent.java:347");
/// `campFireTime = 3` sinon (`:351`).
pub const CAMPFIRE_TIME_FAR: Tuned =
    Tuned::new(3, "core/colony/events/raid/HordeRaidEvent.java:351");
/// `daysToGo = 3` (`:123`) : une horde qui n'a pas fini au bout de trois nuits est
/// dissoute.
pub const RAID_MAX_NIGHTS: Tuned =
    Tuned::new(3, "core/colony/events/raid/HordeRaidEvent.java:123");
/// `tries < 3` (`:261`) : trois essais par campfire.
pub const CAMPFIRE_TRIES: Tuned =
    Tuned::new(3, "core/colony/events/raid/HordeRaidEvent.java:261");

/// `WAYPOINT_SPACING` d'un raid par bateau (`AbstractShipRaidEvent.java:59`).
pub const SHIP_WAYPOINT_SPACING: Tuned =
    Tuned::new(30, "core/colony/events/raid/AbstractShipRaidEvent.java:59");
/// `MAX_LANDING_DISTANCE` (`:76`).
pub const MAX_LANDING_DISTANCE: Tuned =
    Tuned::new(200, "core/colony/events/raid/AbstractShipRaidEvent.java:76");
/// `MIN_CENTER_DISTANCE` d'un bateau (`:81`) — 200, le double de celui d'une horde.
pub const SHIP_MIN_CENTER_DISTANCE: Tuned =
    Tuned::new(200, "core/colony/events/raid/AbstractShipRaidEvent.java:81");
/// `ADD_MAX_PIRATES` (`:86`) : le plafond de pirates est
/// `spawners * 2 + 10` (`:427`).
pub const ADD_MAX_PIRATES: Tuned =
    Tuned::new(10, "core/colony/events/raid/AbstractShipRaidEvent.java:86");
/// `SPAWNER_DISTANCE` (`ShipBasedRaiderUtils.java:47`) : un spawner de soute
/// n'apparaît que si un joueur est à 30 blocs.
pub const SPAWNER_DISTANCE: Tuned =
    Tuned::new(30, "core/colony/events/raid/pirateEvent/ShipBasedRaiderUtils.java:47");
/// `DEPTH_REQ` du bateau noyé (`DrownedPirateRaidEvent.java:47`).
pub const DROWNED_SHIP_DEPTH: Tuned =
    Tuned::new(13, "core/colony/events/raid/pirateEvent/DrownedPirateRaidEvent.java:47");

/// `maxRaiders` (`api/configuration/ServerConfiguration.java:174`) : le plafond de
/// population d'une horde, 80 par défaut. C'est **la** limite de population de
/// l'invocation ; elle est lue par
/// [`crate::manager_03::raid::raider_amount`], qui ne fait que l'appliquer.
pub const MAX_RAIDERS_DEFAULT: Tuned =
    Tuned::new(80, "api/configuration/ServerConfiguration.java:174");
/// `averageNumberOfNightsBetweenRaids` (`:176`) : 14 nuits.
pub const AVERAGE_NIGHTS_BETWEEN_RAIDS: Tuned =
    Tuned::new(14, "api/configuration/ServerConfiguration.java:176");
/// `minimumNumberOfNightsBetweenRaids` (`:177`) : 10 nuits.
pub const MIN_NIGHTS_BETWEEN_RAIDS: Tuned =
    Tuned::new(10, "api/configuration/ServerConfiguration.java:177");

// ---------------------------------------------------------------------------
// 5. Ce que les buts rendent
// ---------------------------------------------------------------------------

/// Une décision de déplacement. Aucune de ces variantes ne bouge l'entité : elles
/// nomment la destination et la vitesse, l'appelant marche.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Walk {
    /// `walkToRandomPosWithin(entity, 10, 0.6, box)` (`CampWalkAI.java:54`).
    CampBox {
        /// La boîte, deux coins opposés.
        corners: [Pos; 2],
        /// Le rayon autour du point tiré.
        radius: i32,
        /// La vitesse.
        speed: f64,
    },
    /// `walkToPos(raider, moveToPos, 4, false, speed)` (`RaiderWalkAI.java:83`).
    Waypoint {
        /// Où aller.
        to: Pos,
        /// La distance à laquelle on considère être arrivé.
        reach: i32,
        /// `safeDestination` — le quatrième argument de `walkToPos`.
        safe: bool,
        /// La vitesse.
        speed: f64,
    },
    /// `walkToRandomPosWithin(raider, 10, 0.7, building.getCorners())` (`:88`).
    Visit {
        /// Les deux coins du bâtiment.
        corners: [Pos; 2],
        /// La vitesse.
        speed: f64,
    },
    /// `walkToRandomPosAround(raider, campFire, 10, 0.7)` (`:144`).
    Campfire {
        /// Le feu visé.
        fire: Pos,
        /// La vitesse.
        speed: f64,
    },
    /// Rien à faire cette tique : chemin en cours, ou attente d'un nouveau timer.
    Idle,
    /// `targetBlock` doit être re-tiré mais l'appelant n'a fourni aucun bâtiment.
    ///
    /// Java ne peut pas tomber là : `getRandomBuilding()` répond toujours, au pire
    /// le centre de la colonie (`RaidManager.java:920-923`). Le port, lui, ne tira
    /// pas — il refuse nommément, et `tests::a_raider_without_a_building_walks_nowhere`
    /// vérifie qu'aucune marche vers l'origine n'est inventée.
    NoBuildingPicked,
}

/// Ce qu'une tique de [`super::walk::raider_walk`] dit de l'immunité
/// environnementale (`AbstractEntityMinecoloniesRaider.java:124`, `:430`,
/// `RaiderWalkAI.java:74`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: Java has one setter, `setTempEnvDamageImmunity(boolean)`
pub enum EnvImmunity {
    /// La tique n'a pas atteint la ligne `:74` : le raider reste immunisé (phase de
    /// campfire, colonie absente, événement disparu).
    Keep,
    /// La tique a passé `:74` : l'appelant doit appeler
    /// [`crate::entity_mobs::life::Life::set_temp_env_immunity`] avec `false`.
    Clear,
}

/// Une tique de marche : ce qu'il faut faire, et l'immunité à lever avant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Decision {
    /// La marche demandée (ou [`Walk::Idle`]).
    pub walk: Walk,
    /// `setTempEnvDamageImmunity(false)` a été atteint.
    pub env: EnvImmunity,
}

impl Decision {
    /// Une tique qui n'a pas atteint la ligne `:74`.
    pub const fn kept(walk: Walk) -> Decision {
        Decision {
            walk,
            env: EnvImmunity::Keep,
        }
    }

    /// Une tique qui a passé la ligne `:74`.
    pub const fn cleared(walk: Walk) -> Decision {
        Decision {
            walk,
            env: EnvImmunity::Clear,
        }
    }
}
