//! Les deux buts de marche : l'entité de camp tourne dans sa boîte, le raider
//! descend vers un bâtiment de la colonie en longeant les waypoints du raid.
//!
//! Java reference : `core/entity/mobs/aitasks/CampWalkAI.java` (57 lignes) et
//! `core/entity/mobs/aitasks/RaiderWalkAI.java` (147), plus
//! `core/colony/events/raid/pirateEvent/ShipBasedRaiderUtils.java:438-463`
//! (`chooseWaypointFor`, la seule fonction que le second appelle et qui décide
//! quelque chose).
//!
//! **Ce qui départage les deux buts.** `MobAIRegistry.java:56-57` : un
//! `AbstractEntityMinecoloniesRaider` reçoit `RaiderWalkAI`, tout le reste
//! `CampWalkAI`. Les deux ajoutent **une** transition à `NO_TARGET` et rendent
//! `false` : elles ne changent jamais d'état, elles demandent un déplacement. Ce ne
//! sont donc pas des machines (voir la doctrine de [`crate::entity_ai`]), et
//! [`camp_walk`] / [`raider_walk`] rendent la décision [`Walk`] telle quelle.
//!
//! **L'immunité environnementale se lève ici, et seulement ici.** Le champ
//! `tempEnvDamageImmunity` vaut `true` à la naissance
//! (`AbstractEntityMinecoloniesRaider.java:124`) et `hurt` refuse alors tout dégât
//! d'environnement (`:430`, porté par [`crate::entity_mobs::damage`]). Le seul
//! endroit du dépôt qui l'éteint est `RaiderWalkAI.java:74` — **après** le retour
//! anticipé du cas `PREPARING` (`:69-73`). Conséquence mesurable : pendant toute la
//! phase de campfire (3 ou 6 tiques lentes, voir
//! [`super::invocation::campfire_nights`]) un raider ne craint ni le feu ni la
//! chute, et un raider sans colonie ou sans événement ne l'éteint **jamais**
//! (`:61-68` sort avant). La décision [`Walk::KeepEnvImmunity`] nomme ce cas au
//! lieu de le laisser implicite.
//!
//! **Le timer est unique et sert à deux choses.** `walkTimer` (`:41`) borne à la
//! fois le choix du bâtiment (`:79`, 4 800 tiques) et le séjour près du campfire
//! (`:143`, 0 à 999 tiques), et `walkToCampFire` teste
//! `gameTime - walkTimer < 0` (`:131`) — donc un `walkTimer` posé par la branche
//! bâtiment **bloque** aussi les campfires. C'est un défaut du fichier, pas du
//! port : il est gardé tel quel et [`WalkMemory`] n'a qu'un champ.

use crate::ai::facts::Pos;
use crate::events::raid::Status;

use super::facts::{
    ARRIVED_PAUSE_TICKS, BUILDING_ARRIVAL_SQR, BUILDING_VISIT_RADIUS, BUILDING_VISIT_SPEED,
    CAMP_BOX_HORIZONTAL, CAMP_BOX_VERTICAL, CAMP_WALK_RADIUS, CAMP_WALK_SPEED,
    CAMPFIRE_REROLL_BOUND, CAMPFIRE_WALK_RADIUS, CAMPFIRE_WALK_SPEED, Decision,
    FAR_WAYPOINT_THRESHOLD, LEAVE_BUILDING_CHANCE, RETARGET_TICKS, WAYPOINT_REACH,
    WAYPOINT_REACH_RESUMED, WAYPOINT_SPEED, WAYPOINT_SPEED_FAR, Walk, manhattan,
};

// ---------------------------------------------------------------------------
// 1. L'entité de camp : tourner dans une boîte
// ---------------------------------------------------------------------------

/// La mémoire de `CampWalkAI` : la boîte, calculée **une fois**
/// (`CampWalkAI.java:48-52`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CampMemory {
    /// `spawnCenterBoxCache` (`:35`).
    pub box_cache: Option<[Pos; 2]>,
}

/// Les faits de `CampWalkAI`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CampFacts {
    /// `entity.getSpawnPos()` — `null` pour une entité qui n'a jamais été
    /// enregistrée (`CampWalkAI.java:50`).
    pub spawn_pos: Option<Pos>,
    /// `entity.blockPosition()`, le repli de `:50`.
    pub at: Pos,
}

/// La boîte de `CampWalkAI.java:51`, `startPos.offset(±10, ±5, ±10)`.
///
/// **La boîte est centrée sur le point de spawn, pas sur la position courante** —
/// sauf la première fois, où une entité sans `spawnPos` la centre sur elle-même.
/// Une entité qui a donc marché garde sa boîte d'origine : c'est ce qui fait qu'un
/// mob de camp reste près de son camp.
pub fn camp_box(spawn_pos: Option<Pos>, at: Pos) -> [Pos; 2] {
    let start = spawn_pos.unwrap_or(at);
    let dx = CAMP_BOX_HORIZONTAL.v() as i32;
    let dy = CAMP_BOX_VERTICAL.v() as i32;
    [
        Pos::new(start.x - dx, start.y - dy, start.z - dx),
        Pos::new(start.x + dx, start.y + dy, start.z + dx),
    ]
}

/// Une tique de `CampWalkAI` : remplit la boîte si besoin, puis demande une marche
/// aléatoire dedans. Java rend toujours `false` (`:55`) — l'état ne bouge pas.
pub fn camp_walk(facts: &CampFacts, memory: &mut CampMemory) -> Walk {
    let corners = match memory.box_cache {
        Some(corners) => corners,
        None => {
            let corners = camp_box(facts.spawn_pos, facts.at);
            memory.box_cache = Some(corners);
            corners
        }
    };
    Walk::CampBox {
        corners,
        radius: CAMP_WALK_RADIUS.v() as i32,
        speed: CAMP_WALK_SPEED.v(),
    }
}

// ---------------------------------------------------------------------------
// 2. Le raider : waypoints, bâtiment, campfire
// ---------------------------------------------------------------------------

/// La mémoire de `RaiderWalkAI` — les quatre champs de Java, pas un de plus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WalkMemory {
    /// `targetBlock` (`RaiderWalkAI.java:36`).
    pub target_block: Option<Pos>,
    /// `walkTimer` (`:41`). Voir l'en-tête : il sert aux deux branches.
    pub walk_timer: i64,
    /// `walkInBuilding` (`:46`) — les deux coins du bâtiment visité.
    pub walk_in_building: Option<[Pos; 2]>,
}

/// Les faits de `RaiderWalkAI`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RaiderFacts<'a> {
    /// `raider.blockPosition()`.
    pub at: Pos,
    /// `raider.level.getGameTime()`.
    pub game_time: i64,
    /// `raider.getColony() != null` (`RaiderWalkAI.java:61`).
    pub has_colony: bool,
    /// `colony.getEventManager().getEventByID(raider.getEventID())` — `None` quand
    /// l'événement a disparu (`:64-68`).
    pub event: Option<Event>,
    /// `((IColonyRaidEvent) event).getWayPoints()` (`:81`, `:107`).
    pub waypoints: &'a [Pos],
    /// Le bâtiment que `getRandomBuilding` vient de rendre, pour la tique qui en
    /// demande un. `None` = l'appelant n'en a pas fourni alors qu'il le fallait,
    /// ce que [`raider_walk`] refuse au lieu de marcher vers l'origine.
    pub picked_building: Option<Pos>,
    /// `colony.getServerBuildingManager().getBuilding(targetBlock)` — les coins du
    /// bâtiment sous `targetBlock`, `None` s'il n'y a pas de bâtiment là.
    pub building_corners: Option<[Pos; 2]>,
    /// `EntityNavigationUtils.walkToRandomPosWithin(...)` de la visite (`:88`) :
    /// vrai quand le chemin de visite est terminé.
    pub arrived_in_building: bool,
    /// `raider.getRandom().nextDouble()` (`:89`).
    pub leave_roll: f64,
    /// `raider.getNavigation().isDone()` (`:105`).
    pub nav_done: bool,
    /// `((HordeRaidEvent) event).getRandomCampfire()` (`:136`).
    pub campfire: Option<Pos>,
    /// `raider.level.random.nextInt(1000)` (`:143`).
    pub campfire_roll: u32,
}

/// Ce que `RaiderWalkAI` sait de l'événement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    /// `event.getStatus()`.
    pub status: Status,
    /// `event instanceof HordeRaidEvent` (`:69`) — un raid par bateau n'a pas de
    /// campfires et passe donc directement en marche vers un bâtiment.
    pub is_horde: bool,
}

/// Une tique de `RaiderWalkAI`, dans l'ordre exact de `:59-124`.
///
/// L'ordre des branches **est** la règle : `targetBlock == null` est testé avant
/// `walkInBuilding != null`, donc sortir d'un bâtiment (`:91-92`, qui remet les
/// deux à `null`) fait immédiatement re-choisir un bâtiment à la tique suivante.
pub fn raider_walk(facts: &RaiderFacts<'_>, memory: &mut WalkMemory) -> Decision {
    if !facts.has_colony {
        // `:61` : sans colonie, la méthode ne fait rien du tout — elle ne lève
        // même pas l'immunité environnementale.
        return Decision::kept(Walk::Idle);
    }
    let event = match facts.event {
        Some(event) => event,
        // `:64-67`.
        None => return Decision::kept(Walk::Idle),
    };

    // `:69-73` : un raid de horde encore en préparation campe autour des feux.
    if event.status == Status::Preparing && event.is_horde {
        return campfire_walk(facts, memory);
    }

    // `:74` : à partir d'ici, et seulement ici, le raider redevient vulnérable.
    // La suite de la tique est donc rendue par `Decision::cleared`.

    if memory.target_block.is_none() || facts.game_time > memory.walk_timer {
        // `:76-85`. Le bâtiment est tiré par `RaiderManager.getRandomBuilding`
        // (`RaidManager.java:881-928`) : l'appelant le fournit dans
        // `picked_building`, et son absence est un refus nommé, pas un `unwrap`.
        let Some(target) = facts.picked_building else {
            return Decision::cleared(Walk::NoBuildingPicked);
        };
        memory.target_block = Some(target);
        memory.walk_timer = facts.game_time + RETARGET_TICKS.v();
        memory.walk_in_building = None;
        let to = choose_waypoint_for(facts.waypoints, facts.at, target);
        return Decision::cleared(Walk::Waypoint {
            to,
            reach: WAYPOINT_REACH.v() as i32,
            safe: false,
            speed: waypoint_speed(to, target, facts.waypoints),
        });
    }

    let target = match memory.target_block {
        Some(target) => target,
        None => return Decision::cleared(Walk::NoBuildingPicked),
    };

    if let Some(corners) = memory.walk_in_building {
        // `:86-99` : la visite. Sortir du bâtiment remet `targetBlock` à `null`,
        // ce qui re-choisit un bâtiment à la tique suivante.
        if facts.arrived_in_building && facts.leave_roll < LEAVE_BUILDING_CHANCE.v() {
            memory.walk_in_building = None;
            memory.target_block = None;
            // Java continue la tique : `walkToRandomPosWithin` a déjà été appelé et
            // rend `true`, puis `:95-98` pose les options de chemin. La marche
            // rendue reste donc la visite qui vient de se terminer.
        }
        return Decision::cleared(Walk::Visit {
            corners,
            speed: BUILDING_VISIT_SPEED.v(),
        });
    }

    // `:100-104` : arrivé à moins de 5 blocs, on retient le bâtiment et on se
    // donne 600 tiques avant d'y entrer.
    if facts.at.dist_sqr(target) < BUILDING_ARRIVAL_SQR.v() {
        memory.walk_timer = facts.game_time + ARRIVED_PAUSE_TICKS.v();
        memory.walk_in_building = facts.building_corners;
        // Sans coins, Java garde `walkInBuilding = null` et retombe sur la branche
        // suivante à la tique d'après : on rend la même chose, la marche reprend.
        return match facts.building_corners {
            Some(corners) => Decision::cleared(Walk::Visit {
                corners,
                speed: BUILDING_VISIT_SPEED.v(),
            }),
            None => Decision::cleared(Walk::Idle),
        };
    }

    if facts.nav_done {
        // `:105-120` : chemin fini mais pas arrivé, on reprend au waypoint.
        let to = choose_waypoint_for(facts.waypoints, facts.at, target);
        return Decision::cleared(Walk::Waypoint {
            to,
            reach: WAYPOINT_REACH_RESUMED.v() as i32,
            safe: true,
            speed: waypoint_speed(to, target, facts.waypoints),
        });
    }

    // `:123` : chemin en cours, rien à décider.
    Decision::cleared(Walk::Idle)
}

/// `walkToCampFire()` (`RaiderWalkAI.java:129-145`).
fn campfire_walk(facts: &RaiderFacts<'_>, memory: &mut WalkMemory) -> Decision {
    // `:131-134` : `gameTime - walkTimer < 0` — le timer partagé sert de cooldown.
    if facts.game_time - memory.walk_timer < 0 {
        return Decision::kept(Walk::Idle);
    }
    let Some(fire) = facts.campfire else {
        // `:138-141`.
        return Decision::kept(Walk::Idle);
    };
    // `:143` : le feu tient `nextInt(1000)` tiques, donc 0 à 999.
    let bound = CAMPFIRE_REROLL_BOUND.v();
    let span = if bound > 0 {
        i64::from(facts.campfire_roll) % bound
    } else {
        0
    };
    memory.walk_timer = facts.game_time + span;
    Decision::kept(Walk::Campfire {
        fire,
        speed: CAMPFIRE_WALK_SPEED.v(),
    })
}

// ---------------------------------------------------------------------------
// 3. `chooseWaypointFor` et la vitesse
// ---------------------------------------------------------------------------

/// `ShipBasedRaiderUtils.chooseWaypointFor` (`:438-463`), telle quelle.
///
/// Trois subtilités, toutes mesurables :
///
/// 1. `closest` démarre à **`target`** (`:440`) : un waypoint n'est retenu que
///    s'il est plus proche du départ que la cible elle-même ;
/// 2. `secondClosest` démarre aussi à `target` (`:441`), donc « le second plus
///    proche » peut être la cible — et l'est presque toujours ;
/// 3. à la fin, si le waypoint retenu n'est pas plus près de la cible que le
///    départ (`:457-460`), Java rend `target` — un détour ne vaut jamais la
///    peine.
///
/// **Conséquence mesurée, et contraire à l'intuition : un raid qui n'a qu'un seul
/// waypoint ne s'en sert jamais.** Après la boucle, `closest` est ce waypoint mais
/// `secondClosest` est resté `target`, et `manhattan(target, target) = 0` est
/// toujours plus petit que la distance du waypoint à la cible : `:452-455` remet
/// donc `closest` à la cible. Un waypoint ne peut gagner que si un **second**
/// waypoint, plus proche du départ, a pris sa place dans `closest` — et l'ordre de
/// la liste décide alors lequel des deux est gardé.
///
/// La distance est celle de [`manhattan`], pas de `distSqr` : sur un chemin en
/// escalier, les deux ne classent pas les waypoints de la même façon.
pub fn choose_waypoint_for(waypoints: &[Pos], start: Pos, target: Pos) -> Pos {
    let mut closest = target;
    let mut second_closest = target;
    for waypoint in waypoints {
        let dist_to_start = manhattan(*waypoint, start);
        if dist_to_start > 5 && dist_to_start < manhattan(closest, start) {
            second_closest = closest;
            closest = *waypoint;
        }
    }
    if manhattan(second_closest, target) < manhattan(closest, target) {
        closest = second_closest;
    }
    if manhattan(closest, target) >= manhattan(start, target) {
        return target;
    }
    closest
}

/// La vitesse du trajet (`RaiderWalkAI.java:83`, `:119`) :
/// `!moveToPos.equals(targetBlock) && moveToPos.distManhattan(wayPoints.get(0)) > 50
/// ? 1.8 : 1.1`.
///
/// **L'ordre des deux tests est la règle.** Le `&&` court-circuite : quand le
/// waypoint choisi *est* la cible, `wayPoints.get(0)` n'est jamais lu, donc une
/// liste vide ne lève pas d'exception — Java comme ce port. Inverser les deux
/// tests ferait planter un raid sans waypoint.
pub fn waypoint_speed(moved_to: Pos, target: Pos, waypoints: &[Pos]) -> f64 {
    let detour = moved_to != target;
    let far = match waypoints.first() {
        Some(first) => manhattan(moved_to, *first) > FAR_WAYPOINT_THRESHOLD.v() as i32,
        None => false,
    };
    if detour && far {
        WAYPOINT_SPEED_FAR.v()
    } else {
        WAYPOINT_SPEED.v()
    }
}

/// Le rayon de la visite d'un bâtiment, exposé pour le rapport.
pub fn visit_radius() -> i32 {
    BUILDING_VISIT_RADIUS.v() as i32
}

/// Le rayon du séjour autour d'un campfire.
pub fn campfire_radius() -> i32 {
    CAMPFIRE_WALK_RADIUS.v() as i32
}

/// `getRandomBuilding` ne retire un bâtiment que tous les
/// `max(6, raiderAmount / 3)` appels (`RaidManager.java:884`).
///
/// **La décision n'est pas ici, le compte l'est.** Le bâtiment lui-même est tiré
/// par le `Manager` de [`crate::manager_03::raid`], qui porte déjà l'état du raid ;
/// ce que `RaiderWalkAI` exige, c'est de savoir *quand* demander un nouveau
/// tirage. Un `raider_amount` de 12 demande donc un tirage tous les 6 appels, une
/// horde de 3 tous les 6 aussi (`max(6, 1)`), et une horde de 60 tous les 20.
pub fn building_pick_due(usage: i32, raider_amount: i32) -> bool {
    let threshold = (raider_amount / 3).max(6);
    usage > threshold
}
