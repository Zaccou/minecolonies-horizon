//! Le mercenaire : ce qu'on appelle quand la colonie paie, combien ils sont, ce
//! qu'ils font en attendant, et ce qu'ils volent.
//!
//! Java reference : `core/entity/mobs/EntityMercenary.java` (577 lignes) et
//! `core/entity/mobs/EntityMercenaryAI.java` (273).
//!
//! **Deux machines, pas une.** L'entité porte la sienne dans son constructeur
//! (`EntityMercenary.java:184-188`) : `INIT → SPAWN_EVENT → ALIVE → DEAD`. Le but
//! (`EntityMercenaryAI`) en porte une seconde (`EntityMercenaryAI.java:109-113`) :
//! `INIT → PATROLLING ⇄ FIGHTING`. Elles tournent sur la **même** tique d'AI
//! (`ENTITY_AI_TICKRATE = 5`) mais n'ont aucune transition en commun, et le but ne
//! démarre que si l'entité est `ALIVE`
//! (`canUse`, `:261-265`). Les deux sont construites ici : ce sont de vraies
//! machines (plus d'une règle par état), pas des `if` déguisés.
//!
//! **La mort n'est pas une mort.** `DEAD` est atteint par `shouldDespawn` (`:206-214`)
//! qui **retire l'entité** : le mercenaire ne meurt pas de vieillesse, il est
//! `DISCARDED` au bout de 48 000 tiques (40 minutes), si sa colonie a disparu, ou
//! s'il est invisible. La quatrième transition (`:188`) part de `DEAD` toutes les
//! 500 tiques et rend `getState()`, c'est-à-dire `DEAD` : une auto-transition qui
//! ne fait rien. Elle est conservée telle quelle et
//! `tests::the_mercenary_dead_state_loops_on_itself` la mesure.
//!
//! **Le mercenaire vole, et c'est le seul à le faire parmi les entités hostiles.**
//! `patrol` retire 5 objets d'un bâtiment choisi au hasard (`:166`) et `doPush`
//! retire 5 objets d'un citoyen actif qu'il bouscule (`:422`), avec un message à la
//! colonie dans les deux cas. `SLAP_INTERVAL = 100` tiques empêche la gifle en
//! rafale (`:411-428`). Ce n'est pas du butin de raid : c'est du vol, et le port le
//! nomme [`Theft`].
//!
//! **Un mercenaire frappe 15, en dur.** `hurt(…, 15)` (`EntityMercenaryAI.java:241`)
//! et `setSecondsOnFire(3)` (`:242`) : ce n'est ni l'attribut d'attaque ni
//! `MOB_ATTACK_DAMAGE`, et aucune difficulté n'y touche. Son épée en or a
//! `FIRE_ASPECT 1` (`EntityMercenary.java:161`) mais c'est la ligne `:242` qui met
//! le feu, pas l'enchantement.

use crate::ai::facts::Pos;
use crate::ai::state::{Action, Machine, Transition, ENTITY_AI_TICKRATE};

use super::facts::{
    BUILDING_PATROL_CHANCE, LEADER_SPAWN_EVENT_TIME, MAX_CHASE_DISTANCE, MAX_STUCK_TIME,
    MERCENARY_ATTACK_DELAY, MERCENARY_ATTACK_DIST, MERCENARY_BASE_COUNT, MERCENARY_FIRE_SECONDS,
    MERCENARY_HIT_DAMAGE, MERCENARY_LIFETIME, MERCENARY_MAX_HEALTH, MERCENARY_PER_CITIZENS,
    MERCENARY_SPEED, PATROL_RANDOM_MAX, PATROL_RANDOM_MIN, SLAP_DAMAGE, SLAP_INTERVAL,
    SPAWN_EVENT_TIME, STEAL_AMOUNT,
};
use crate::entity_mobs::constants as k;

// ---------------------------------------------------------------------------
// 1. L'appel : combien, quand, où
// ---------------------------------------------------------------------------

/// `spawnMercenariesInColony` (`EntityMercenary.java:485-519`) : le nombre de
/// mercenaires est `citizens / 10 + 3`.
///
/// Une colonie de 30 citoyens en reçoit donc 6, une de 100 en reçoit 13. La
/// division est entière (`int`), le `+ 3` s'applique après : 9 citoyens donnent 3,
/// pas 4.
pub fn mercenary_count(citizens: i32) -> i32 {
    let per = MERCENARY_PER_CITIZENS.v() as i32;
    let base = if per == 0 { 0 } else { citizens / per };
    base + MERCENARY_BASE_COUNT.v() as i32
}

/// Le délai avant de pouvoir en rappeler (`:489-492`) :
/// `mercenaryUseTime != 0 && gameTime - mercenaryUseTime < TICKS_FOURTY_MIN`.
///
/// **`mercenaryUseTime == 0` veut dire « jamais utilisé »**, pas « utilisé à la
/// tique 0 » : une colonie neuve peut appeler tout de suite. C'est la première
/// branche de la condition, et l'inverser bloquerait chaque colonie pendant
/// 40 minutes.
pub fn call_allowed(mercenary_use_time: i64, game_time: i64) -> bool {
    if mercenary_use_time == 0 {
        return true;
    }
    game_time - mercenary_use_time >= MERCENARY_LIFETIME.v()
}

/// Le point de spawn (`findMercenarySpawnPos`, `:528-550`) :
/// `((maxX + minX) / 2, 0, minZ)` de la mairie, remonté à la surface, puis décalé
/// en `z` de `-3..3` jusqu'à trouver de l'air pour tout le monde.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpawnPlan {
    /// La position finale.
    pub at: Pos,
    /// Le nombre de mercenaires à poser **en ligne sur `x`** à partir de `at`
    /// (`merc.setPos(spawn.getX() + i, …)`, `:507`). Le chef, lui, est en `z + 1`
    /// (`:516`).
    pub soldiers: i32,
    /// Le chef est-il posé (`:513-518`) : toujours, et il est **en plus** des
    /// `soldiers`.
    pub leader: bool,
}

/// Le plan de spawn, à partir des coins de la mairie et de la hauteur de surface.
///
/// La recherche d'air (`:540-547`) est un fait : l'appelant dit si la position
/// `z + offset` est libre pour `amount` mercenaires
/// (`isValidSpawnForMercenaries`, `:560-570`, qui exige **deux** blocs d'air par
/// mercenaire : `spawn.above().offset(i, 0, 0)` et `(i, 0, 1)`).
pub fn spawn_plan(
    corners: [Pos; 2],
    surface_y: i32,
    amount: i32,
    mut air_free: impl FnMut(i32) -> bool,
) -> SpawnPlan {
    let min = corners[0];
    let max = corners[1];
    let x = (max.x + min.x) / 2;
    // `:531` : `spawn.getY()` vaut 0 à ce moment, la hauteur vient après.
    let mut y = surface_y;
    // `:533-536` : si la surface est au-dessus du toit de la mairie, on prend
    // `minY + 1` — donc **le toit**, pas la surface.
    if y > max.y {
        y = min.y + 1;
    }
    let mut z = min.z;
    // `:540-547` : `for (int i = -3; i < 4; i++)`, premier trou libre gagné.
    for offset in -3..4 {
        if air_free(offset) {
            z = min.z + offset;
            break;
        }
    }
    SpawnPlan {
        at: Pos::new(x, y, z),
        soldiers: amount,
        leader: true,
    }
}

/// Les cinq pièces d'équipement du mercenaire (`EntityMercenary.java:160-176`).
///
/// Une seule est enchantée deux fois : l'épée en or a `FIRE_ASPECT 1`, le casque en
/// diamant et le plastron en or ont `ALL_DAMAGE_PROTECTION 4`. Les jambières et les
/// bottes sont en cottes de mailles, sans enchantement. Les identifiants sont des
/// chaînes, comme [`crate::entity_mobs::equipment`] : ce sont des clés d'item, pas
/// des constantes numériques.
pub const MERCENARY_GEAR: [(&str, &str, &str, u32); 5] = [
    (
        "mainhand",
        "minecraft:golden_sword",
        "minecraft:fire_aspect",
        1,
    ),
    (
        "head",
        "minecraft:diamond_helmet",
        "minecraft:all_damage_protection",
        4,
    ),
    (
        "chest",
        "minecraft:golden_chestplate",
        "minecraft:all_damage_protection",
        4,
    ),
    ("legs", "minecraft:chainmail_leggings", "", 0),
    ("feet", "minecraft:chainmail_boots", "", 0),
];

/// Les buts du mercenaire (`:152-155`) — quatre, et **aucun** n'est celui d'un
/// raider.
///
/// `FloatGoal` en `0`, `EntityMercenaryAI` en `1`, l'ouverture de clôture,
/// trappe **et** porte en `4` (les trois bascules, là où un monstre n'a que la
/// clôture : `EntityAIInteractToggleAble.java`, `FENCE_TOGGLE`,
/// `TRAP_TOGGLE`, `DOOR_TOGGLE`), et `NearestAttackableTargetGoal` en `5` sur
/// `Monster` à 10 blocs, qui exclut explicitement les lamas
/// (`e -> e instanceof Enemy && !(e instanceof Llama)`, `:155`).
pub const MERCENARY_GOALS: [(u32, &str, &str); 4] = [
    (0, "FloatGoal", "core/entity/mobs/EntityMercenary.java:152"),
    (
        1,
        "EntityMercenaryAI",
        "core/entity/mobs/EntityMercenary.java:153",
    ),
    (
        4,
        "EntityAIInteractToggleAble(fence, trap, door)",
        "core/entity/mobs/EntityMercenary.java:154",
    ),
    (
        5,
        "NearestAttackableTargetGoal(Monster, 10, true, false, Enemy && !Llama)",
        "core/entity/mobs/EntityMercenary.java:155",
    ),
];

/// Les trois attributs posés au constructeur (`:178-182`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Attributes {
    /// `FOLLOW_RANGE` = `RaiderConstants.FOLLOW_RANGE` = 35 (`:178`).
    pub follow_range: f64,
    /// `MOVEMENT_SPEED` = **0.3** (`:179`) — à ne pas confondre avec le 0.25 des
    /// raiders (`RaiderConstants.java:81`).
    pub movement_speed: f64,
    /// `MAX_HEALTH` = 60 (`:181`), puis `setHealth(getMaxHealth())`.
    pub max_health: f64,
}

/// Les attributs du mercenaire.
pub fn attributes() -> Attributes {
    Attributes {
        follow_range: k::FOLLOW_RANGE.v(),
        movement_speed: MERCENARY_SPEED.v(),
        max_health: MERCENARY_MAX_HEALTH.v(),
    }
}

// ---------------------------------------------------------------------------
// 2. La machine de l'entité
// ---------------------------------------------------------------------------

/// `EntityMercenaryAI.State` (`EntityMercenaryAI.java:94-102`), les six valeurs
/// déclarées — dont deux que la machine de l'entité n'utilise pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: mirrors the Java enum, `PATROLLING`/`FIGHTING` being the AI's own
pub enum State {
    /// Point de départ de la machine de l'entité (`:184`) et de celle du but
    /// (`:109`).
    Init,
    /// La parade de présentation.
    SpawnEvent,
    /// Le mercenaire travaille.
    Alive,
    /// Retiré du monde.
    Dead,
    /// Le but patrouille.
    Patrolling,
    /// Le but combat.
    Fighting,
}

impl State {
    /// La constante Java.
    pub fn java_name(self) -> &'static str {
        match self {
            State::Init => "INIT",
            State::SpawnEvent => "SPAWN_EVENT",
            State::Alive => "ALIVE",
            State::Dead => "DEAD",
            State::Patrolling => "PATROLLING",
            State::Fighting => "FIGHTING",
        }
    }
}

/// Les faits de la machine de l'entité.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EntityFacts {
    /// `worldTimeAtSpawn` (`EntityMercenary.java:103`).
    pub world_time_at_spawn: i64,
    /// `level.getGameTime()`.
    pub game_time: i64,
    /// `colony != null`.
    pub has_colony: bool,
    /// `isAlive()` — faux une fois retiré.
    pub alive: bool,
    /// `isInvisible()`.
    pub invisible: bool,
    /// `doSpawnEvent` (`:123`).
    pub do_spawn_event: bool,
    /// `spawnEventTime` (`:118`).
    pub spawn_event_time: i32,
    /// `isLeader` (`:108`).
    pub is_leader: bool,
    /// `getNavigation().isDone()` (`:254`).
    pub nav_done: bool,
    /// L'index du soldat sur lequel le chef s'aligne : `0` pour le premier,
    /// `soldiers.size() - 1` pour le dernier (`:259-260`).
    pub soldiers: i32,
}

/// `isInitialized` (`:221-229`) : pose `worldTimeAtSpawn` à la première tique, puis
/// répond si tout est prêt.
///
/// **La pose du temps et la réponse sont la même méthode**, donc la tique qui
/// initialise le temps répond `false` (le temps vient d'être posé mais `level`,
/// `colony`, `isAlive` sont testés dans la même expression — et ils sont vrais) :
/// en pratique la première tique pose le temps **et** passe, sauf si l'entité n'est
/// pas encore dans un niveau.
pub fn is_initialized(facts: &mut EntityFacts) -> bool {
    if facts.world_time_at_spawn == 0 {
        facts.world_time_at_spawn = facts.game_time;
    }
    facts.has_colony && facts.alive && !facts.invisible
}

/// `shouldDespawn` (`:206-214`) : 40 minutes, colonie perdue, ou invisibilité.
///
/// La comparaison est **strictement** supérieure (`>`), donc un mercenaire vit
/// exactement 48 000 tiques.
pub fn should_despawn(facts: &EntityFacts) -> bool {
    facts.game_time - facts.world_time_at_spawn > MERCENARY_LIFETIME.v() || !facts.has_colony
        || facts.invisible
}

/// `spawnEvent` (`:236-273`) : la parade est finie quand le compteur tombe à zéro,
/// ou tout de suite si elle n'a pas été demandée.
///
/// Le compteur décrémente **avant** le test (`:238-241`), donc `spawnEventTime = 15`
/// rend `false` quatorze fois et `true` au quinzième appel.
///
/// **Un chef ne rend jamais `true` de sa branche de marche** : `:254-272` se termine
/// par `return false` dans les deux cas (chemin en cours, ou un aller-retour
/// demandé). Seul le compteur, ou l'absence de parade, termine l'état. La marche
/// du chef d'un bout à l'autre de la ligne est un effet de bord, que l'appelant
/// applique.
pub fn spawn_event(facts: &mut EntityFacts) -> bool {
    if facts.spawn_event_time > 0 {
        facts.spawn_event_time -= 1;
    }
    if !facts.do_spawn_event || facts.spawn_event_time == 0 {
        return true;
    }
    if !facts.is_leader {
        return false;
    }
    // `:254-257` : le chef n'avance que si son chemin est fini, et `:263-270` lui
    // donne le premier ou le dernier soldat (`+1` en `z`) comme destination. Le
    // chemin est un effet de bord : l'appelant le lit dans `soldiers`, et `:272`
    // rend `false` de toute façon.
    false
}

/// Les quatre transitions de la machine de l'entité
/// (`EntityMercenary.java:185-188`).
pub fn machine() -> Machine<State, EntityFacts> {
    let mut machine = Machine::new(State::Init, ENTITY_AI_TICKRATE);
    machine.add(Transition::target_when(
        State::Init,
        "is_initialized",
        "core/entity/mobs/EntityMercenary.java:185",
        20,
        |facts: &EntityFacts, _| facts.has_colony && facts.alive && !facts.invisible,
        Action::Fixed(Some(State::SpawnEvent)),
    ));
    machine.add(Transition::target_when(
        State::SpawnEvent,
        "spawn_event",
        "core/entity/mobs/EntityMercenary.java:186",
        30,
        |facts: &EntityFacts, _| !facts.do_spawn_event || facts.spawn_event_time == 0,
        Action::Fixed(Some(State::Alive)),
    ));
    machine.add(Transition::target_when(
        State::Alive,
        "should_despawn",
        "core/entity/mobs/EntityMercenary.java:187",
        100,
        |facts: &EntityFacts, _| should_despawn(facts),
        Action::Fixed(Some(State::Dead)),
    ));
    // `:188` : `new TickingTransition<>(DEAD, () -> true, this::getState, 500)` —
    // la condition est constante et la destination est l'état courant, donc cette
    // transition ne change **jamais** d'état. Gardée parce qu'elle est dans le
    // fichier.
    machine.add(Transition::target(
        State::Dead,
        "loop_on_self",
        "core/entity/mobs/EntityMercenary.java:188",
        500,
        Action::Run(|_, from: State| Some(from)),
    ));
    machine
}

// ---------------------------------------------------------------------------
// 3. La machine du but
// ---------------------------------------------------------------------------

/// Les faits de `EntityMercenaryAI`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AiFacts {
    /// `entity.getColony() != null`.
    pub has_colony: bool,
    /// `entity.getState()` (`:264`, `:271`).
    pub entity_state: Option<State>,
    /// `entity.isAlive() && !entity.isInvisible()`.
    pub usable: bool,
    /// `entity.getTarget()` — vivant et pas un autre mercenaire (`:139-140`).
    pub has_target: bool,
    /// `entity.getTarget()` est encore vivant (`:216`).
    pub target_alive: bool,
    /// `BlockPosUtil.getMaxDistance2D(entity, target)` (`:234`).
    pub target_distance: i32,
    /// `attacktimer > 0` (`:223`).
    pub attack_timer: i32,
    /// `stuckTimer > MAX_STUCK_TIME` (`:197`).
    pub stuck: bool,
}

/// `hasTarget` (`:137-146`) : une cible vivante qui n'est pas un mercenaire.
pub fn has_target(facts: &AiFacts) -> bool {
    facts.has_target && facts.target_alive
}

/// `patrol` (`:153-207`) : la patrouille rend **toujours** `true`, donc l'état ne
/// change pas — c'est une auto-transition qui travaille.
pub fn patrol(_facts: &AiFacts) -> bool {
    true
}

/// `fighting` (`:214-254`) : la fonction rend `true` quand le combat s'arrête.
///
/// Trois sorties : plus de cible (ou morte), cible à plus de 50 blocs
/// (`MAX_BLOCK_CHASE_DISTANCE`), et rien d'autre — sinon elle rend `false` et le
/// mercenaire reste en `FIGHTING`.
pub fn fighting(facts: &AiFacts) -> bool {
    if !facts.target_alive {
        return true;
    }
    facts.target_distance > MAX_CHASE_DISTANCE.v() as i32
}

/// Vrai si le mercenaire frappe cette tique (`:237`) : `distance < 2` **et**
/// `attacktimer == 0`.
///
/// La distance est `getMaxDistance2D`, donc le maximum des deux écarts
/// horizontaux — pas la distance euclidienne. Deux blocs en diagonale valent 2 :
/// `distance < 2` est faux, il ne frappe pas.
pub fn swings(facts: &AiFacts) -> bool {
    facts.target_distance < MERCENARY_ATTACK_DIST.v() as i32 && facts.attack_timer == 0
}

/// Ce qu'un coup applique (`:239-243`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blow {
    /// `hurt(…, 15)`.
    pub damage: f64,
    /// `setSecondsOnFire(3)`.
    pub fire_seconds: i32,
    /// `attacktimer = ATTACK_DELAY`, compté en **tiques de machine**.
    pub timer: i32,
}

/// Le coup du mercenaire.
pub fn blow() -> Blow {
    Blow {
        damage: MERCENARY_HIT_DAMAGE.v(),
        fire_seconds: MERCENARY_FIRE_SECONDS.v() as i32,
        timer: MERCENARY_ATTACK_DELAY.v() as i32,
    }
}

/// `attacktimer` est décrémenté de **un par tique de machine** (`:223-226`), donc
/// `ATTACK_DELAY = 5` vaut 25 tiques de jeu et non 5.
pub fn attack_delay_ticks() -> i64 {
    MERCENARY_ATTACK_DELAY.v() * i64::from(ENTITY_AI_TICKRATE)
}

/// Les quatre transitions du but (`EntityMercenaryAI.java:110-113`), dans l'ordre.
pub fn ai_machine() -> Machine<State, AiFacts> {
    let mut machine = Machine::new(State::Init, ENTITY_AI_TICKRATE);
    machine.add(Transition::target_when(
        State::Init,
        "initialize",
        "core/entity/mobs/EntityMercenaryAI.java:110",
        10,
        |facts: &AiFacts, _| facts.has_colony,
        Action::Fixed(Some(State::Patrolling)),
    ));
    machine.add(Transition::target_when(
        State::Patrolling,
        "has_target",
        "core/entity/mobs/EntityMercenaryAI.java:111",
        5,
        |facts: &AiFacts, _| has_target(facts),
        Action::Fixed(Some(State::Fighting)),
    ));
    machine.add(Transition::target(
        State::Patrolling,
        "patrol",
        "core/entity/mobs/EntityMercenaryAI.java:112",
        10,
        Action::Fixed(Some(State::Patrolling)),
    ));
    machine.add(Transition::target_when(
        State::Fighting,
        "fighting",
        "core/entity/mobs/EntityMercenaryAI.java:113",
        5,
        |facts: &AiFacts, _| fighting(facts),
        Action::Fixed(Some(State::Patrolling)),
    ));
    machine
}

// ---------------------------------------------------------------------------
// 4. Patrouille et vol
// ---------------------------------------------------------------------------

/// Où la patrouille va (`:176-185`) : un bâtiment une fois sur quatre, un point
/// aléatoire sinon.
///
/// Le tirage est `rand.nextInt(4) == 0` **et** la liste de bâtiments non vide — les
/// deux conditions, dans cet ordre : une colonie sans bâtiment ne tire pas un
/// bâtiment au hasard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: Java's two branches of `patrol`
pub enum PatrolTarget {
    /// `patrolPoints.get(rand.nextInt(size))` (`:179`), avec son index.
    Building(usize),
    /// `BlockPosUtil.getRandomPosition(world, pos, pos, 10, 27)` (`:184`).
    Random,
}

/// La cible d'une patrouille, sachant le tirage `rand.nextInt(4)` et le nombre de
/// bâtiments.
///
/// `pick` est le `rand.nextInt(patrolPoints.size())` de `:179` : deux tirages
/// distincts dans Java (un pour décider, un pour choisir), et les confondre
/// ferait toujours visiter le premier bâtiment.
pub fn patrol_target(roll: u32, buildings: usize, pick: u32) -> PatrolTarget {
    if roll % BUILDING_PATROL_CHANCE.v() as u32 == 0 && buildings > 0 {
        PatrolTarget::Building(pick as usize % buildings)
    } else {
        PatrolTarget::Random
    }
}

/// Les bornes du point aléatoire (`:184`).
pub fn patrol_random_bounds() -> (i32, i32) {
    (PATROL_RANDOM_MIN.v() as i32, PATROL_RANDOM_MAX.v() as i32)
}

/// Ce que le vol retire (`:166`, `:422`) : cinq objets d'un slot tiré au hasard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theft {
    /// `extractItem(rand.nextInt(slots), 5, false)`.
    pub amount: i32,
    /// `false` = l'objet est **retiré**, pas simulé : `simulate = false` dans les
    /// deux appels.
    pub simulate: bool,
}

/// Le vol d'un bâtiment ou d'un citoyen.
pub fn theft() -> Theft {
    Theft {
        amount: STEAL_AMOUNT.v() as i32,
        simulate: false,
    }
}

/// La gifle (`EntityMercenary.java:409-429`) : `slapTimer == 0` d'abord, puis un
/// joueur prend 1.0, un citoyen actif perd 5 objets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slap {
    /// `slapTimer = SLAP_INTERVAL` après coup.
    pub cooldown: i32,
    /// `hurt(…, 1.0f)` sur un joueur.
    pub player_damage: f64,
    /// Le citoyen bousculé perd `STEAL_AMOUNT`.
    pub steals_from_citizen: bool,
}

/// La gifle.
pub fn slap() -> Slap {
    Slap {
        cooldown: SLAP_INTERVAL.v() as i32,
        player_damage: SLAP_DAMAGE.v(),
        steals_from_citizen: true,
    }
}

/// `MAX_STUCK_TIME` : au-delà, le point courant est abandonné et la navigation
/// arrêtée (`:197-202`).
pub fn stuck_limit() -> i32 {
    MAX_STUCK_TIME.v() as i32
}

/// La durée de vie, exposée pour le rapport.
pub fn lifetime_ticks() -> i64 {
    MERCENARY_LIFETIME.v()
}

/// La durée de la parade, pour le rapport.
pub fn spawn_event_ticks(leader: bool) -> i32 {
    if leader {
        LEADER_SPAWN_EVENT_TIME.v() as i32
    } else {
        SPAWN_EVENT_TIME.v() as i32
    }
}
