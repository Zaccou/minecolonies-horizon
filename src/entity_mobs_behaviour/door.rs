//! Casser une porte : les quatre conditions, le compte de dureté, et les gardes
//! qu'on prévient.
//!
//! Java reference : `core/entity/mobs/aitasks/EntityAIBreakDoor.java` (159 lignes),
//! qui étend le `BreakDoorGoal` vanilla. C'est un `Goal`, pas un `IStateAI` : il
//! n'a pas d'état, il a un `canUse`/`tick`/`stop`. La table de buts le range au
//! sélecteur **cible** (`MobAIRegistry.java:51`, `registerNewAiTargetTaskForMobs`)
//! alors qu'il pose `Flag.MOVE` (`:50`) — un but de déplacement rangé parmi les
//! buts de ciblage, ce que le port garde et signale plutôt que de corriger.
//!
//! # Les quatre conditions, dans l'ordre
//!
//! 1. **difficulté vanilla | Easy** : `difficulty.getId() < 2` remet `breakTime` à
//!    zéro (`:90`). Easy = 1, Peaceful = 0 : une porte ne tombe donc jamais sur ces
//!    deux réglages, même si le raider la frappe pendant une heure ;
//! 2. **la configuration** : `raidersbreakdoors` vaut `true` par défaut
//!    (`api/configuration/ServerConfiguration.java:179`) ; sur `false` la même
//!    remise à zéro (`:90`) ;
//! 3. **le tirage** : `random.nextInt(breakChance) != 0` fait **reculer** le
//!    compteur d'une tique (`:97-100`) ;
//! 4. **la porte doit être là** : `canContinueToUse` ajoute
//!    `!level.isEmptyBlock(doorPos)` (`:54-57`), donc une porte cassée par un
//!    autre arrête le but.
//!
//! # Le compte de vitesse de casse
//!
//! ```text
//! faster = 5 (+ force de la recherche MECHANIC_ENHANCED_GATES, portes seulement)
//! faster = faster / 2
//! breakChance = max(1, hardness / (1 + voisins / faster))
//! ```
//!
//! et `breakChance` **n'est recalculé que dans la branche du tirage réussi** : un
//! raider seul avec une porte de dureté 5 met donc plusieurs tiques à retomber sur
//! un diviseur favorable. C'est un défaut d'écriture de Java (le calcul devrait
//! être inconditionnel), il est conservé et
//! `tests::break_chance_is_only_recomputed_on_a_successful_roll` le mesure.
//!
//! # Deux choses que ce module ne peut pas faire, et qui ne sont pas contournées
//!
//! - **`getDoorBreakTime()`** : la durée de casse vanilla (240 tiques) vit dans
//!   `BreakDoorGoal`, hors de l'arbre MineColonies. Le port la reçoit en paramètre
//!   (`door_break_time`) au lieu de l'inventer ; voir `MANQUANT.md` M-A.
//! - **`destroyBlockProgress`** (`:80`) et `removeGate` (`:153`) sont des écritures
//!   de monde : [`STOP`] et [`gate_opens`] les nomment, l'appelant les applique.
//!   `setTempNextPatrolPoint` (`:143`) est de même une décision rendue par
//!   [`guards_to_alert`] et [`patrol_point`].

use crate::ai::facts::Pos;

use super::facts::{
    BREAK_DOOR_MIN_DIFFICULTY, FASTER_BREAK_PER_X_NEARBY, GUARDS_TO_ALERT, GUARD_ALERT_RADIUS,
    HARDNESS_BONUS, NEARBY_RAIDER_INFLATE, PATROL_OFFSET,
};

// ---------------------------------------------------------------------------
// 1. Les conditions
// ---------------------------------------------------------------------------

/// `difficulty.getId() > 0` (`:49`) — la condition de `canUse` passée au
/// constructeur vanilla.
pub fn wants_to_break(vanilla_difficulty_id: i32) -> bool {
    vanilla_difficulty_id > 0
}

/// `difficulty.getId() < 2 || !raidersbreakdoors` (`:90`) : la porte ne progresse
/// pas du tout.
pub fn breaking_disabled(vanilla_difficulty_id: i32, config_break_doors: bool) -> bool {
    vanilla_difficulty_id < BREAK_DOOR_MIN_DIFFICULTY.v() as i32 || !config_break_doors
}

/// `canContinueToUse` (`:54-57`) : le but continue si la condition vanilla tient
/// **et** que le bloc de la porte n'est pas devenu de l'air.
///
/// L'argument `vanilla_can_continue` est ce que répond `BreakDoorGoal`, qui n'est
/// pas dans cet arbre (voir `MANQUANT.md` M-A) : le port ne le simule pas, il
/// l'exige.
pub fn can_continue(vanilla_can_continue: bool, door_is_air: bool) -> bool {
    vanilla_can_continue && !door_is_air
}

/// `hardness = (int) (1 + getDestroySpeed(level, doorPos))` (`:68`).
///
/// Le `+ 1` est là pour qu'une porte de vitesse de destruction `0` (une clôture)
/// ne divise jamais par zéro en aval. Le `(int)` tronque : 1.9 → 1, 2.0 → 2.
pub fn hardness(destroy_speed: f64) -> i32 {
    (HARDNESS_BONUS.v() as f64 + destroy_speed) as i32
}

// ---------------------------------------------------------------------------
// 2. Le compte de `breakChance`
// ---------------------------------------------------------------------------

/// `fasterBreakPerXNearby` avant la division (`:103`, `:109`, `:112`).
///
/// `5` par défaut, **augmenté** de la force de `MECHANIC_ENHANCED_GATES` quand la
/// cible est une porte de clôture (`:105-110`), puis **divisé par deux**. La force
/// de recherche n'est lue que pour une clôture : une porte de bois ordinaire ne
/// profite pas de la recherche.
pub fn faster_break(enhanced_gates_strength: f64, is_gate: bool) -> f64 {
    let mut faster = FASTER_BREAK_PER_X_NEARBY.v();
    if is_gate {
        faster += enhanced_gates_strength;
    }
    faster / 2.0
}

/// `breakChance` (`:113-114`) :
/// `(int) max(1, hardness / (1 + nearby / faster))`.
///
/// La division est en `double` puis tronquée par le `(int)` — 3.9 donne 3, et le
/// `max(1, …)` n'arrondit pas, il plancher.
pub fn break_chance(hardness: i32, nearby: i32, faster: f64) -> i32 {
    let denominator = 1.0 + f64::from(nearby) / faster;
    let raw = f64::from(hardness) / denominator;
    1.max(raw as i32)
}

/// Ce que le tirage d'une tique fait au compteur (`:97-104`, `:113`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: Java has exactly these two branches around the roll
pub enum BreakRoll {
    /// `nextInt(breakChance) != 0` : `breakTime--` (`:99`), et **pas** de nouveau
    /// `breakChance`.
    Recede,
    /// `nextInt(breakChance) == 0` : le diviseur est recalculé et la casse avance,
    /// puis `super.tick()` l'incrémente.
    Advance {
        /// Le nouveau diviseur tiré.
        break_chance: i32,
    },
}

/// Une tique de casse : rend ce que le tirage a décidé, avec le nouveau diviseur
/// quand il y en a un.
///
/// `roll` est `mob.getRandom().nextInt(break_chance)` fourni par l'appelant.
pub fn break_roll(
    roll: i32,
    hardness: i32,
    nearby: i32,
    enhanced_gates_strength: f64,
    is_gate: bool,
) -> BreakRoll {
    if roll != 0 {
        return BreakRoll::Recede;
    }
    let faster = faster_break(enhanced_gates_strength, is_gate);
    BreakRoll::Advance {
        break_chance: break_chance(hardness, nearby, faster),
    }
}

// ---------------------------------------------------------------------------
// 3. L'ouverture de la clôture, au dernier tick
// ---------------------------------------------------------------------------

/// `breakTime == getDoorBreakTime() - 1` (`:148`) : à l'avant-dernière tique, Java
/// retire la porte de clôture **lui-même** (`:150-155`).
///
/// Ce n'est pas `destroyBlock` : `AbstractBlockGate.removeGate` remplace la porte
/// par ses deux montants. Le port nomme l'ouverture, il ne la fait pas.
pub fn gate_opens(break_time: i32, door_break_time: i32, is_gate: bool) -> bool {
    is_gate && break_time == door_break_time - 1
}

// ---------------------------------------------------------------------------
// 4. Les gardes alertés
// ---------------------------------------------------------------------------

/// Un garde candidat, tel que `:121-135` le filtre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Guard {
    /// `entry.getEntity().get().blockPosition()`.
    pub at: Pos,
    /// `getWorkerAI() != null` (`:127`).
    pub has_ai: bool,
    /// `((AbstractEntityAIGuard) ai).canHelp(doorPos)` (`:129`).
    pub can_help: bool,
    /// `doorPos.equals(ai.getCurrentPatrolPoint())` (`:129`) : un garde déjà posté
    /// là n'a pas besoin qu'on l'y envoie.
    pub already_there: bool,
}

/// Les gardes qui reçoivent un point de patrouille temporaire, dans l'ordre où
/// Java les traite.
///
/// Le filtre est `:127-129` : le garde existe, il a une AI, la porte est à moins de
/// 100 blocs **au carré** (`< 100 * 100`), il `canHelp` et son point courant n'est
/// pas déjà la porte. Puis `:137` trie par `distSqr`, et `:141`
/// `i < size && i <= 3` en retient **quatre**.
///
/// **Quatre, pas trois.** `i <= 3` avec `i` partant de `0` donne `0, 1, 2, 3`. Le
/// commentaire de `:120` dit « alerte les gardes », et la même boucle revient
/// telle quelle dans `RaidManager.java:920` : c'est une constante du dépôt, pas une
/// coquille isolée.
pub fn guards_to_alert(guards: &[Guard], door: Pos) -> Vec<Pos> {
    let radius_sqr = GUARD_ALERT_RADIUS.v() * GUARD_ALERT_RADIUS.v();
    let mut eligible: Vec<(i64, Pos)> = guards
        .iter()
        .filter(|guard| guard.has_ai && guard.can_help && !guard.already_there)
        .filter(|guard| door.dist_sqr(guard.at) < radius_sqr)
        .map(|guard| (door.dist_sqr(guard.at), guard.at))
        .collect();
    eligible.sort_by_key(|(distance, _)| *distance);
    eligible
        .into_iter()
        .take(GUARDS_TO_ALERT.v() as usize)
        .map(|(_, at)| at)
        .collect()
}

/// Le point de patrouille envoyé aux gardes (`:138-139`) :
/// `center(door) + normalize(center(colony) − center(door)) * (3, 0, 3)`.
///
/// La multiplication est `multiply(3, 0, 3)` sur un `Vec3` **normalisé**, donc
/// trois blocs de décalage horizontal vers la colonie, et **zéro vertical**. Un
/// `Vec3` nul (porte au centre exact de la colonie) donne `normalize()` = zéro :
/// le point est alors la porte elle-même, ce qui est ce que Java calcule.
pub fn patrol_point(door: Pos, colony_center: Pos) -> Pos {
    let dx = f64::from(colony_center.x) - f64::from(door.x);
    let dz = f64::from(colony_center.z) - f64::from(door.z);
    // `Vec3.atCenterOf` ajoute 0.5, qui s'annule dans la soustraction.
    let length = (dx * dx + dz * dz).sqrt();
    let offset = PATROL_OFFSET.v() as f64;
    if length == 0.0 {
        return door;
    }
    Pos::new(
        door.x + (dx / length * offset) as i32,
        door.y,
        door.z + (dz / length * offset) as i32,
    )
}

// ---------------------------------------------------------------------------
// 5. `start` et `stop`
// ---------------------------------------------------------------------------

/// Ce que `start` (`:59-75`) écrit, en plus de `super.start()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Start {
    /// `breakTime` repart à zéro quand la porte change (`:63-66`), sinon il garde
    /// sa valeur : un raider qui change de porte ne profite pas de son avancement.
    pub reset_break_time: bool,
    /// La dureté recalculée (`:68`).
    pub hardness: i32,
    /// `setCanBeStuck(false)` (`:70-74`) : pendant la casse, le chien de garde de
    /// blocage est débrayé, sinon le raider serait considéré coincé et
    /// re-pathfindé (`api/entity/other/AbstractFastMinecoloniesEntity.java:83-96`,
    /// dont la règle de blocage est portée par `src/entity_pathfinding/stuck.rs`,
    /// module privé).
    pub can_be_stuck: bool,
}

/// `start()` : ce qu'il faut écrire pour une porte, sachant la précédente.
pub fn start(previous_door: Pos, door: Pos, destroy_speed: f64) -> Start {
    Start {
        reset_break_time: previous_door != door,
        hardness: hardness(destroy_speed),
        can_be_stuck: false,
    }
}

/// `stop()` (`:77-85`) : la progression visuelle est effacée
/// (`destroyBlockProgress(-1)`) et le chien de garde réarmé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stop {
    /// `destroyBlockProgress(mob.getId(), doorPos, -1)` — l'appelant l'applique.
    pub clear_progress: bool,
    /// `setCanBeStuck(true)` (`:81-84`).
    pub can_be_stuck: bool,
}

/// `stop()`, en deux champs.
pub const STOP: Stop = Stop {
    clear_progress: true,
    can_be_stuck: true,
};

/// La marge de comptage des voisins (`:114`) : `inflate(5)`, exposée pour le
/// rapport.
pub fn nearby_inflate() -> i32 {
    NEARBY_RAIDER_INFLATE.v() as i32
}
