//! The guard's own goals: sleeping on duty, fleeing at low health, and the four
//! ways of walking a post.
//!
//! Java reference: `core/entity/ai/workers/guard/AbstractEntityAIGuard.java`, with
//! `AbstractEntityAIFight.java` for the three states it inherits and
//! `EntityAICavalry.java` for the mounted variant.
//!
//! **A guard's machine is the worker's machine**, so [`GuardGoal`] borrows
//! [`WorkerState`] rather than redeclaring `PREPARING`, `START_WORKING`,
//! `INVENTORY_FULL` and `NEEDS_ITEM`. The two states a guard may be pulled out of to
//! fight — `NEEDS_ITEM` and `INVENTORY_FULL` — get the two group rules of
//! `BehaviourStateGroup.GUARD_ABORT_AND_FIGHT` (`:16`), inserted **in front** of
//! both lists by `addTransitionGroup` (`BasicStateMachine.java:76-95`). That is why
//! [`machine`] registers them with `add_group` and not with `add`.
//!
//! **Sleeping on duty is the strangest rule here.** `shouldSleep` (`:268-290`) needs
//! four conditions *and* two draws: `nextInt(20 + Adaptability / 2) == 1` and
//! `nextDouble() < 1 / (1 + SLEEP_LESS)`. A level-1 guard naps once in twenty-one
//! checks, twice a minute at worst, for 2500 to 3000 ticks — over two minutes of a
//! guard asleep at its post, which is exactly what enemies exploit.
//!
//! **The execution distance is not one number.** `getPersecutionDistance`
//! (`:757-773`) answers 80 on patrol, 30 when following or patrolling a mine, 30 at
//! a rally point, and 10 at a post — **plus 20 for a knight**, so a knight chases
//! twice as far from its post as a ranger. `isWithinPersecutionDistance` then
//! squares the sum (`:728-731`).
//!
//! **`regen` overrides its own condition.** The transition fires when health drops
//! under 75% (`:375`), but the *action* re-applies Regeneration every forty ticks
//! while that holds, so the guard can stand at its hut for a long time with the
//! effect on and never leave `GUARD_REGEN`.

use crate::ai::facts::{Pos, WorldFacts};
use crate::ai::state::{Action, Fired, Machine, Transition, WorkerState, ENTITY_AI_TICKRATE};
use crate::entity::data::Skills;
use crate::jobs::Skill;
use super::facts::{manhattan, GuardFacts, GuardTask, Tuned};
use super::goals::{
    CombatState, GuardGoal, Rule, GUARD_ABORT_GROUP, GUARD_ABORT_TABLE, GUARD_TABLE,
};
use super::Trade;

/// `ACTIONS_UNTIL_DUMPING` (`:63`): five kills per building level before a dump.
pub const ACTIONS_UNTIL_DUMPING: Tuned = Tuned::new(5, "workers/guard/AbstractEntityAIGuard.java:63");
/// `MAX_PATROL_DERIVATION` (`:68`).
pub const MAX_PATROL_DERIVATION: Tuned =
    Tuned::new(80, "workers/guard/AbstractEntityAIGuard.java:68");
/// `PATROL_DEVIATION_RAID_POINT` (`:73`): `40 * 40`, a squared distance.
pub const PATROL_DEVIATION_RAID_POINT: Tuned =
    Tuned::new(1600, "workers/guard/AbstractEntityAIGuard.java:73");
/// `MAX_FOLLOW_DERIVATION` (`:78`).
pub const MAX_FOLLOW_DERIVATION: Tuned =
    Tuned::new(30, "workers/guard/AbstractEntityAIGuard.java:78");
/// `MAX_GUARD_DERIVATION` (`:83`).
pub const MAX_GUARD_DERIVATION: Tuned =
    Tuned::new(10, "workers/guard/AbstractEntityAIGuard.java:83");
/// The extra reach a knight gets at its post (`:771`).
pub const KNIGHT_DERIVATION_BONUS: Tuned =
    Tuned::new(20, "workers/guard/AbstractEntityAIGuard.java:771");
/// `COMBAT_TIME` (`:88`): `30 * 20` ticks of combat memory.
pub const COMBAT_TIME: Tuned = Tuned::new(600, "workers/guard/AbstractEntityAIGuard.java:88");
/// `PARTICLE_INTERVAL` (`:108`).
pub const PARTICLE_INTERVAL: Tuned =
    Tuned::new(30, "workers/guard/AbstractEntityAIGuard.java:108");
/// `SHOULD_SLEEP_INTERVAL` (`:113`).
pub const SHOULD_SLEEP_INTERVAL: Tuned =
    Tuned::new(200, "workers/guard/AbstractEntityAIGuard.java:113");
/// `GUARD_TASK_INTERVAL` (`:118`).
pub const GUARD_TASK_INTERVAL: Tuned =
    Tuned::new(100, "workers/guard/AbstractEntityAIGuard.java:118");
/// `GUARD_REGEN_INTERVAL` (`:123`).
pub const GUARD_REGEN_INTERVAL: Tuned =
    Tuned::new(40, "workers/guard/AbstractEntityAIGuard.java:123");
/// `ACTION_INCREASE_INTERVAL` (`:128`).
pub const ACTION_INCREASE_INTERVAL: Tuned =
    Tuned::new(10, "workers/guard/AbstractEntityAIGuard.java:128");
/// The nap length base (`:282`): `nextInt(500) + 2500`.
pub const NAP_TICKS: Tuned = Tuned::new(2500, "workers/guard/AbstractEntityAIGuard.java:282");
/// The nap spread (`:282`).
pub const NAP_SPREAD: Tuned = Tuned::new(500, "workers/guard/AbstractEntityAIGuard.java:282");
/// The wake-up timer ceiling (`:240`): thirty ticks and the guard gives up.
pub const WAKE_TIMER_LIMIT: Tuned =
    Tuned::new(30, "workers/guard/AbstractEntityAIGuard.java:240");
/// The reach of the wake-up blow (`:248`): `getDistanceSquared(...) > 2.25` — a
/// **squared** distance of one and a half blocks.
pub const WAKE_REACH_SQUARED: super::facts::TunedF =
    super::facts::TunedF::new(2.25, "workers/guard/AbstractEntityAIGuard.java:248");
/// The low-health flee threshold (`:355`): `0.2`.
pub const FLEE_HEALTH_FRACTION: f64 = 0.2;
/// The regen threshold (`:375`): `0.75`.
pub const REGEN_HEALTH_FRACTION: f64 = 0.75;
/// How far from the hut a guard must be to bother fleeing home (`:355`).
pub const FLEE_DISTANCE_SQUARED: Tuned =
    Tuned::new(20, "workers/guard/AbstractEntityAIGuard.java:355");
/// `GLOW_EFFECT_DURATION` (`Constants.java:168`, `20 * 30`) — the glow a rallying
/// or following guard wears (`AbstractEntityAIGuard.java:700`).
pub const GLOW_DURATION: Tuned = Tuned::new(600, "api/util/constant/Constants.java:168");
/// The regeneration duration (`:379`): `200` ticks.
pub const REGEN_DURATION: Tuned =
    Tuned::new(200, "workers/guard/AbstractEntityAIGuard.java:379");
/// The fleeing-speed duration (`:399`): `200` ticks.
pub const FLEE_SPEED_DURATION: Tuned =
    Tuned::new(200, "workers/guard/AbstractEntityAIGuard.java:399");
/// The rallying-speed duration (`:475-476`): `5 * TICKS_SECOND`, with
/// `TICKS_SECOND = 20` (`Constants.java:21`) — `100` ticks, not the flee's 200.
pub const RALLY_SPEED_DURATION: Tuned =
    Tuned::new(100, "workers/guard/AbstractEntityAIGuard.java:475-476");
/// The shuffle of a guarding soldier (`:427`): one in ten.
pub const GUARD_SHUFFLE_CHANCE: Tuned =
    Tuned::new(10, "workers/guard/AbstractEntityAIGuard.java:427");
/// The patrol walk that gives up after twenty blocks (`:517`).
pub const MANUAL_PATROL_WANDER: Tuned =
    Tuned::new(20, "workers/guard/AbstractEntityAIGuard.java:517");
/// The patrol point change chance (`:522`): `nextInt(5) <= 1`.
pub const PATROL_POINT_CHANCE: Tuned =
    Tuned::new(5, "workers/guard/AbstractEntityAIGuard.java:522");
/// `GUARD_FOLLOW_TIGHT_RANGE` (`GuardConstants.java:23`).
pub const GUARD_FOLLOW_TIGHT_RANGE: Tuned =
    Tuned::new(6, "api/util/constant/GuardConstants.java:23");
/// `GUARD_FOLLOW_LOSE_RANGE` (`:28`).
pub const GUARD_FOLLOW_LOSE_RANGE: Tuned =
    Tuned::new(15, "api/util/constant/GuardConstants.java:28");

/// The guard's own fields, beyond the combat AI's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Memory {
    /// `sleepTimer` (`:133`).
    pub sleep_timer: i32,
    /// `wakeTimer` (`:138`).
    pub wake_timer: i32,
    /// `fighttimer` (`:143`).
    pub fight_timer: i32,
    /// `regularActionTimer` (`:158`).
    pub regular_action_timer: i32,
    /// `currentPatrolPoint` (`:98`).
    pub current_patrol_point: Option<Pos>,
    /// `lastGuardActionPos` (`:163`).
    pub last_action_pos: Pos,
    /// `sleepingGuard` (`:148`) — the comrade to wake.
    pub sleeping_guard: Option<Pos>,
    /// `target` (`:93`).
    pub target: Option<Pos>,
}

/// The facts the guard machine reads.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    /// The guard, its hut and its task.
    pub facts: GuardFacts,
    /// What it remembers.
    pub memory: Memory,
    /// The look the guard is doing (`setLookAt`).
    pub looking_at: Option<Pos>,
    /// `SittingEntity.sitDown(worker.blockPosition(), worker, sleepTimer)` (`:284`).
    pub sat_down: bool,
    /// `stopRiding()` + `setPos(y + 1)` on waking (`:341-343`).
    pub stood_up: bool,
    /// The experience the guard earned this tick (`:343`, `:436`).
    pub experience: f64,
    /// The reach the guard asked for (`walkToUnSafePos(pos, range)`).
    pub walked_to: Option<(Pos, i32)>,
    /// `worker.addEffect(MobEffects.REGENERATION, 200)` (`:379`): the duration
    /// in ticks the caller must apply, `None` when no regeneration is asked for.
    pub regenerating: Option<i32>,
    /// The speed effect's `(amplifier, duration in ticks)`: while fleeing
    /// (`:399`, 200 ticks) or rallying (`:475-479`, `5 * TICKS_SECOND`).
    pub speed_effect: Option<(i32, i32)>,
    /// `worker.addEffect(GLOW_EFFECT, GLOW_EFFECT_DURATION, ...)` (`:700`):
    /// the duration in ticks, `None` when the guard is not glowing.
    pub glowing: Option<i32>,
    /// A player asked for help and the guard accepted (`canHelp`, `:643-657`).
    pub helping: bool,
    /// `((EntityCitizen) worker).getThreatTable().removeCurrentTarget()` (`:319`):
    /// the caller must drop the current entry of the carrier's table.
    pub cleared_threat_target: bool,
    /// The patrol point the guard registered as reached (`:538`).
    pub patrol_reached: bool,
    /// `worker.setCanBeStuck(...)` / the rails flag of `onCombatEnter` (`:211-221`).
    pub can_use_rails: bool,
    /// `buildingGuards.setTempNextPatrolPoint(buildingGuards.getPosition())`
    /// (`:491`): the guard sends its next patrol to its own hut on the way in.
    pub temp_patrol_point: Option<Pos>,
    /// The guard's trade, when the caller knows it — what [`machine_for`] was built
    /// for. `None` in [`machine`]'s scene, which names no trade.
    pub trade: Option<Trade>,
    /// The druid's own scene, carried so [`decide`] can call its
    /// `guardMovement` override when the trade is [`Trade::Druid`]. `None` for
    /// every other trade; the druid's facts `WorldFacts` does not carry
    /// (potion count, draws) live here, not in [`GuardFacts`].
    pub druid: Option<super::druid::Scene>,
    /// The cavalryman's own scene, carried so `decide` and the mount targets
    /// of [`super::cavalry::cavalry_machine`] can call [`super::cavalry`]'s rules
    /// when the trade is [`Trade::Cavalry`]. `None` for every other trade.
    pub cavalry: Option<super::cavalry::Scene>,
}

impl Scene {
    /// A guard at its post, with its memory seeded from the hut's own position
    /// (`:184`).
    pub fn with_hut(at: Pos) -> Scene {
        Scene {
            memory: Memory {
                last_action_pos: at,
                ..Memory::default()
            },
            facts: GuardFacts {
                at,
                building_at: at,
                guard_pos: at,
                ..GuardFacts::default()
            },
            ..Scene::default()
        }
    }

    /// The guard's scene for `trade` built from `world` — the facts
    /// [`WorldFacts`] already carries, and [`GuardFacts`]' defaults for the rest.
    ///
    /// `worker.at` is `worker.blockPosition()`; `building.position` is the hut, which
    /// is also Java's default guard post (`guardPos = this.getID()`,
    /// `AbstractBuildingGuards.java:117`) and the seed of `lastGuardActionPos`
    /// (`AbstractEntityAIGuard.java:184`); `building.citizen_has_tool` is `hasTool()`;
    /// `building.level` is `getBuildingLevelEquivalent()` — only a reported hut
    /// (1..=5) sets it, 0 (« no hut reported ») stays 0 rather than the `1` of
    /// [`GuardFacts`]' `Default`, like `training.rs`'s `scene_from`;
    /// `worker.skill_levels[Adaptability]` is `getLevel(Skill.Adaptability)`
    /// (`AbstractEntityAIGuard.java:278`, `:477`), clamped to `>= 0`.
    /// `arrived_at_building` is `walkToBuilding()` (`:403`): the guard within
    /// [`crate::ai::worker::BUILDING_REACH_DIST`] of the hut, inclusive.
    /// Everything else in [`GuardFacts`] is not in `WorldFacts` — see the report's
    /// list of missing facts.
    pub fn from_world(world: &WorldFacts, trade: Trade) -> Scene {
        // `building.getBuildingLevelEquivalent()` : only a reported hut
        // (1..=5) sets the level — 0 keeps « no hut reported » at 0 instead
        // of the `1` of `GuardFacts::default()`, as in `training.rs`.
        let building_level = if (1..=5).contains(&world.building.level) {
            i32::from(world.building.level)
        } else {
            0
        };
        Scene {
            memory: Memory {
                last_action_pos: world.building.position,
                ..Memory::default()
            },
            facts: GuardFacts {
                at: world.worker.at,
                building_at: world.building.position,
                guard_pos: world.building.position,
                arrived_at_building: world
                    .worker
                    .at
                    .is_within_reach(world.building.position, crate::ai::worker::BUILDING_REACH_DIST),
                has_tool: world.building.citizen_has_tool,
                building_level,
                adaptability: world.worker.skill_levels[Skills::index(Skill::Adaptability)].max(0),
                ..GuardFacts::default()
            },
            trade: Some(trade),
            ..Scene::default()
        }
    }

    /// This scene with `trade` recorded — the scene [`machine_for`] is built for.
    ///
    /// The trade is not a fact of the hut nor a draw of the world: it is fixed by the
    /// job for the guard's whole life, which is why it lives here rather than in
    /// [`GuardFacts`].
    pub fn for_trade(mut self, trade: Trade) -> Scene {
        self.trade = Some(trade);
        self
    }

    /// The `knight` flag of this scene's trade (`AbstractEntityAIGuard.java:771`),
    /// `false` when the caller named none — [`machine`]'s own table.
    pub fn knight(&self) -> bool {
        self.trade.is_some_and(Trade::knight)
    }
}

/// `inCombat` (`:190-204`).
pub fn in_combat(scene: &mut Scene) -> Option<GuardGoal> {
    if scene.memory.fight_timer <= 0 {
        // `onCombatEnter` (`:209-213`): no stuck state, no rails while fighting.
        scene.can_use_rails = false;
    }
    if !scene.facts.has_tool {
        return Some(GuardGoal::preparing());
    }
    scene.memory.fight_timer = COMBAT_TIME.v() as i32;
    None
}

/// `shouldSleep` (`:268-290`).
pub fn should_sleep(scene: &mut Scene) -> bool {
    if scene.facts.last_hurt_by_mob
        || scene.facts.target.is_some()
        || scene.memory.fight_timer > 0
        || scene.facts.sick
    {
        return false;
    }
    let chance = 1.0 / (1.0 + scene.facts.research.sleep_less);
    // `nextInt((int) (Adaptability * 0.5) + 20) == 1`
    let denominator = (scene.facts.adaptability as f64 * 0.5) as i32 + 20;
    let draw = scene.facts.sleep_roll.rem_euclid(denominator.max(1));
    if draw == 1 && scene.facts.sleep_chance < chance {
        scene.memory.sleep_timer =
            NAP_TICKS.v() as i32 + scene.facts.nap_roll.rem_euclid(NAP_SPREAD.v() as i32);
        scene.sat_down = true;
        return true;
    }
    false
}

/// `sleep` (`:314-332`).
///
/// `if (worker.getLastHurtByMob() != null || (sleepTimer -= getTickRate()) < 0)`
/// (`:316`): Java's `||` **short-circuits**, so a guard that was just hit leaves
/// without the timer being decremented at all. Decrementing first (as the port did)
/// burns a tick of the nap on the way out.
pub fn sleep_on_duty(scene: &mut Scene) -> Option<GuardGoal> {
    if scene.facts.last_hurt_by_mob {
        stop_sleeping(scene);
        scene.cleared_threat_target = true;
        scene.memory.target = None;
        return Some(GuardGoal::NoTarget);
    }
    scene.memory.sleep_timer -= ENTITY_AI_TICKRATE as i32;
    if scene.memory.sleep_timer < 0 {
        stop_sleeping(scene);
        scene.cleared_threat_target = true;
        scene.memory.target = None;
        return Some(GuardGoal::NoTarget);
    }
    scene.looking_at = Some(scene.facts.at);
    None
}

/// `sleepParticles` (`:297-307`): the particle, and half a point of health.
pub fn sleep_particles(scene: &mut Scene) -> Option<GuardGoal> {
    if scene.facts.health < scene.facts.max_health {
        scene.facts.health += 0.5;
    }
    None
}

/// `stopSleeping` (`:337-346`).
pub fn stop_sleeping(scene: &mut Scene) {
    scene.sat_down = false;
    scene.stood_up = true;
    scene.experience += 1.0;
}

/// `shouldFlee` (`:353-361`).
///
/// Four conditions in one `if`: the hut retrieves, the health is under 20%, the
/// guard is more than `sqrt(20)` blocks from its hut, **and** `RETREAT` is
/// researched. A guard without the research dies at its post.
pub fn should_flee(scene: &Scene) -> bool {
    if !scene.facts.retrieves_on_low_health {
        return false;
    }
    let threshold = (scene.facts.max_health as i32) as f64 * FLEE_HEALTH_FRACTION;
    if scene.facts.health >= threshold {
        return false;
    }
    if scene.facts.at.dist_sqr(scene.facts.building_at) <= FLEE_DISTANCE_SQUARED.v() {
        return false;
    }
    scene.facts.research.retreat > 0.0
}

/// `regen` (`:368-385`).
pub fn regen(scene: &mut Scene) -> Option<GuardGoal> {
    if scene.facts.threat_within_10 {
        return Some(GuardGoal::Attacking);
    }
    let threshold = (scene.facts.max_health as i32) as f64 * REGEN_HEALTH_FRACTION;
    if scene.facts.health < threshold && scene.facts.retrieves_on_low_health {
        if !scene.facts.has_regeneration {
            scene.regenerating = Some(REGEN_DURATION.v() as i32);
        }
        return Some(GuardGoal::GuardRegen);
    }
    Some(GuardGoal::start_working())
}

/// `flee` (`:392-409`).
pub fn flee_home(scene: &mut Scene) -> Option<GuardGoal> {
    if !scene.facts.has_speed {
        let effect = scene.facts.research.fleeing_speed;
        if effect > 0.0 {
            scene.speed_effect = Some((effect as i32, FLEE_SPEED_DURATION.v() as i32));
        }
    }
    if !scene.facts.arrived_at_building {
        return Some(GuardGoal::GuardFlee);
    }
    Some(GuardGoal::GuardRegen)
}

/// `wakeUpGuard` (`:229-261`).
///
/// Three ways out: no comrade any more, thirty ticks spent, or the blow landed —
/// and the blow is `hurt(..., 1)`, one point of damage, with the waker set as the
/// attacker so the sleeper fights back (`:255-257`).
pub fn wake_up_guard(scene: &mut Scene) -> Option<GuardGoal> {
    if scene.memory.sleeping_guard.is_none() {
        return Some(GuardGoal::NoTarget);
    }
    scene.memory.wake_timer += 1;
    if scene.memory.wake_timer > WAKE_TIMER_LIMIT.v() as i32 {
        return Some(GuardGoal::NoTarget);
    }
    let sleeper = match scene.memory.sleeping_guard {
        Some(pos) => pos,
        None => return Some(GuardGoal::NoTarget),
    };
    if (sleeper.dist_sqr(scene.facts.at) as f64) > WAKE_REACH_SQUARED.v() {
        // `walkToUnSafePos(sleepingCitizen.blockPosition())` (`:250`) is the
        // one-argument overload: `AbstractEntityAIBasic.java:840-843` defaults the
        // stop distance to **4**, not 1.
        scene.walked_to = Some((sleeper, 4));
        return None;
    }
    scene.memory.sleeping_guard = None;
    Some(GuardGoal::NoTarget)
}

/// `guardMovement` (`:425-431`): one shuffle in ten towards the post.
pub fn guard_movement(scene: &mut Scene) -> Option<GuardGoal> {
    if scene.facts.shuffle_roll.rem_euclid(GUARD_SHUFFLE_CHANCE.v() as i32) == 0 {
        scene.walked_to = Some((scene.facts.guard_pos, 5));
    }
    None
}

/// The druid's `guardMovement` override (`EntityAIDruid.java:67-83`), called in
/// its place when the trade is [`Trade::Druid`] — the druid walks to its post
/// one time in three, and to a random edge within 20 otherwise. The rule itself
/// is [`super::druid::guard_movement`]'s, not copied here: this only feeds it
/// the scene [`Scene::druid`] carries (position, post and research synced from
/// the guard facts) and writes its walk back as this scene's `walked_to`
/// (`walkToSafePos`'s default stop is 4, as in [`patrol`]).
fn druid_guard_movement(scene: &mut Scene) -> Option<GuardGoal> {
    let mut druid = scene.druid.clone().unwrap_or_default();
    druid.at = scene.facts.at;
    druid.guard_pos = scene.facts.guard_pos;
    druid.research = scene.facts.research;
    super::druid::guard_movement(&mut druid);
    if druid.walked_to_safe_pos {
        scene.walked_to = Some((scene.facts.guard_pos, 4));
    }
    if let Some((pos, radius)) = druid.random_edge {
        scene.walked_to = Some((pos, radius));
    }
    scene.druid = Some(druid);
    None
}

/// The cavalryman's `decide` override (`EntityAICavalry.java:102-112`): while
/// unmounted — and allowed to ride — it goes to find a mount instead of the
/// guard's own `decide`. The answer is [`super::cavalry::decide`]'s, mapped
/// from its combat state to the guard goal of the same name; `None` is
/// "the parent's `decide` runs", exactly as in Java.
fn cavalry_decide(scene: &mut Scene) -> Option<GuardGoal> {
    let mut cavalry = scene.cavalry.clone().unwrap_or_default();
    cavalry.facts.at = scene.facts.at;
    let goal = super::cavalry::decide(&mut cavalry).map(super::cavalry::guard_goal);
    scene.cavalry = Some(cavalry);
    goal
}

/// `follow` (`:438-448`).
pub fn follow(scene: &mut Scene) -> Option<GuardGoal> {
    let position = match scene.facts.follow_pos {
        Some(pos) => pos,
        None => return Some(GuardGoal::preparing()),
    };
    // `BlockPosUtil.getDistance2D` is Manhattan (`BlockPosUtil.java:423-429`).
    if manhattan(scene.facts.at, position) > MAX_FOLLOW_DERIVATION.v() {
        // `TeleportHelper.teleportCitizen(worker, ..., positionToFollow)`.
        scene.memory.last_action_pos = position;
        return None;
    }
    let range = if scene.facts.tight_grouping {
        GUARD_FOLLOW_TIGHT_RANGE.v() as i32
    } else {
        GUARD_FOLLOW_LOSE_RANGE.v() as i32
    };
    scene.walked_to = Some((position, range));
    None
}

/// `rally` (`:461-484`): a random offset of up to [`GUARD_FOLLOW_TIGHT_RANGE`] and a
/// speed effect that grows with adaptability, `Adaptability / 30` clamped to 3.
pub fn rally(scene: &mut Scene) -> Option<GuardGoal> {
    let position = match scene.facts.rally {
        Some(pos) => pos,
        None => return None,
    };
    if !scene.facts.arrived_at_rally && !scene.facts.has_speed {
        let amplifier = (scene.facts.adaptability / 30).clamp(0, 3);
        scene.speed_effect = Some((amplifier, RALLY_SPEED_DURATION.v() as i32));
    }
    scene.walked_to = Some((position, GUARD_FOLLOW_TIGHT_RANGE.v() as i32));
    None
}

/// `patrol` (`:510-542`).
pub fn patrol(scene: &mut Scene) -> Option<GuardGoal> {
    if scene.facts.manual_target {
        if scene.memory.current_patrol_point.is_none()
            || scene.facts.arrived_at_patrol
            || !scene.facts.patrol_loaded
        {
            scene.memory.current_patrol_point = None;
            if scene.facts.shuffle_roll.rem_euclid(PATROL_POINT_CHANCE.v() as i32) <= 1 {
                scene.memory.current_patrol_point = scene.facts.patrol_point;
            }
        }
        return None;
    }
    // `:535-539` — `currentPatrolPoint != null && (!isEntityBlockLoaded || walkToSafePos(...))` :
    // l'arrivee compte autant que le chunk decharge, et les deux appellent
    // `setCurrentDelay(10)` puis `arrivedAtPatrolPoint(worker)`. Le `||` est
    // court-circuitant : chunk decharge, `walkToSafePos` n'est meme pas appele.
    if let Some(point) = scene.facts.patrol_point {
        if !scene.facts.patrol_loaded || scene.facts.arrived_at_patrol {
            scene.patrol_reached = true;
        } else {
            // `walkToSafePos(pos)` = `walkToPos(worker, pos, 4, true)`
            // (`AbstractEntityAIBasic.java:830-833`).
            scene.walked_to = Some((point, 4));
        }
    }
    scene.memory.current_patrol_point = scene.facts.patrol_point;
    None
}

/// `patrolMine` (`:549-584`).
///
/// **A guard patrolling a mine whose level is gone is switched back to `PATROL`**
/// (`:575`, `:580`) — the hut's setting is rewritten from the AI, one of the few
/// places a decision changes the player's configuration.
pub fn patrol_mine(scene: &mut Scene) -> Option<GuardGoal> {
    if scene.facts.mine_pos.is_none() {
        return Some(GuardGoal::preparing());
    }
    if scene.memory.current_patrol_point.is_none() || scene.facts.arrived_at_patrol {
        scene.memory.current_patrol_point = scene.facts.patrol_point.or(scene.facts.mine_pos);
    }
    None
}

/// `decide` (`:664-720`), with the cavalryman's override in front of it
/// (`EntityAICavalry.java:102-112`): [`Trade::Cavalry`] unmounted goes to
/// `FIND_MOUNT` before any of the guard's own deciding runs.
pub fn decide(scene: &mut Scene) -> Option<GuardGoal> {
    if scene.trade == Some(Trade::Cavalry) {
        if let Some(goal) = cavalry_decide(scene) {
            return Some(goal);
        }
    }
    // `:668` — `if (regularActionTimer++ > ACTION_INCREASE_INTERVAL)`: c'est la
    // valeur **avant** increment qui est comparee, donc on remet a zero au
    // douzieme passage, pas au onzieme.
    let previous_action_timer = scene.memory.regular_action_timer;
    scene.memory.regular_action_timer += 1;
    if previous_action_timer > ACTION_INCREASE_INTERVAL.v() as i32 {
        scene.memory.regular_action_timer = 0;
    }
    if scene.facts.armour_roll < 0.05 {
        // `equipInventoryArmor()` (`:676`).
        scene.looking_at = None;
    }
    if !scene.facts.has_tool {
        return Some(GuardGoal::preparing());
    }
    if scene.memory.fight_timer > 0 {
        scene.memory.fight_timer -= GUARD_TASK_INTERVAL.v() as i32;
        if scene.memory.fight_timer <= 0 {
            // `onCombatLeave` (`:218-222`).
            scene.can_use_rails = true;
        }
    } else {
        scene.memory.last_action_pos = scene.facts.at;
    }

    scene.glowing = if scene.facts.rally.is_some() || scene.facts.task == GuardTask::Follow {
        Some(GLOW_DURATION.v() as i32)
    } else {
        None
    };

    if scene.facts.rally.is_some() && scene.facts.rally_reachable {
        return rally(scene);
    }
    match scene.facts.task {
        // `EntityAIDruid.java:67-83` overrides this one branch.
        GuardTask::Guard if scene.trade == Some(Trade::Druid) => druid_guard_movement(scene),
        GuardTask::Guard => guard_movement(scene),
        GuardTask::Patrol => patrol(scene),
        GuardTask::Follow => follow(scene),
        GuardTask::PatrolMine => patrol_mine(scene),
    }
}

/// `getTaskReferencePoint` (`:738-750`): what the execution distance is measured
/// from.
pub fn task_reference_point(scene: &Scene) -> Pos {
    match scene.facts.task {
        GuardTask::Patrol | GuardTask::PatrolMine => scene.memory.last_action_pos,
        GuardTask::Follow => scene.facts.follow_pos.unwrap_or(scene.facts.building_at),
        GuardTask::Guard => scene.facts.guard_pos,
    }
}

/// `getPersecutionDistance` (`:757-773`).
pub fn persecution_distance(scene: &Scene, knight: bool) -> i32 {
    if scene.facts.rally.is_some() {
        return MAX_FOLLOW_DERIVATION.v() as i32;
    }
    match scene.facts.task {
        GuardTask::Patrol => MAX_PATROL_DERIVATION.v() as i32,
        GuardTask::PatrolMine | GuardTask::Follow => MAX_FOLLOW_DERIVATION.v() as i32,
        GuardTask::Guard => {
            MAX_GUARD_DERIVATION.v() as i32
                + if knight {
                    KNIGHT_DERIVATION_BONUS.v() as i32
                } else {
                    0
                }
        }
    }
}

/// `isWithinPersecutionDistance` (`:728-731`): the sum of the two ranges, squared.
pub fn within_persecution_distance(scene: &Scene, entity: Pos, attack_range: f64, knight: bool) -> bool {
    let reach = persecution_distance(scene, knight) as f64 + attack_range;
    (task_reference_point(scene).dist_sqr(entity) as f64) <= reach * reach
}

/// `canBeInterrupted` (`:776-784`).
pub fn can_be_interrupted(scene: &Scene) -> bool {
    if scene.memory.fight_timer > 0
        || scene.facts.last_attacker
        || scene.facts.rally.is_some()
        || scene.facts.task == GuardTask::Follow
    {
        return false;
    }
    true
}

/// `canHelp` (`:643-657`).
pub fn can_help(scene: &Scene, pos: Pos, attack_range: f64, knight: bool) -> bool {
    if !can_be_interrupted(scene) {
        return false;
    }
    if scene.facts.task == GuardTask::Guard
        && !within_persecution_distance(scene, pos, attack_range, knight)
    {
        return false;
    }
    true
}

/// `startHelpCitizen` (`:628-635`): the threat a comrade's attacker gets.
pub fn help_scene(scene: &mut Scene, pos: Pos, attack_range: f64, knight: bool) -> bool {
    if !can_help(scene, pos, attack_range, knight) {
        return false;
    }
    scene.helping = true;
    stop_sleeping(scene);
    true
}

/// `getActionsDoneUntilDumping` (`:450-454`): five per building level.
pub fn actions_until_dumping(building_level: i32) -> i32 {
    ACTIONS_UNTIL_DUMPING.v() as i32 * building_level
}

/// The guard's AI for `trade`: [`machine`]'s table and the trade that keys it.
///
/// **The table itself does not change from one trade to the next**, and that is
/// measured, not assumed. `AbstractEntityAIGuard` registers the same targets for
/// every guard it runs; the only job test of the class — `:771` — sits in
/// `getPersecutionDistance`, read by `canHelp` (`:647`) and
/// `isWithinPersecutionDistance` (`:728`), which the *combat* layer calls, never a
/// transition. So this is not a second copy of the table.
///
/// What the trade changes is the scene: [`GuardAi::tick`] stamps [`Scene::trade`]
/// before the machine runs, so the flag of `:771` reaches
/// [`persecution_distance`] and [`can_help`] even when the caller built its own
/// scene. The flag is not a transition of its own, which is why it travels on the
/// scene rather than in the table.
pub struct GuardAi {
    trade: Trade,
    machine: Machine<GuardGoal, Scene>,
}

impl GuardAi {
    /// The trade this AI is.
    pub fn trade(&self) -> Trade {
        self.trade
    }

    /// The table itself, for a caller that reads it without ticking.
    pub fn machine(&self) -> &Machine<GuardGoal, Scene> {
        &self.machine
    }

    /// A scene naming this AI's trade, with the facts left to the caller.
    pub fn scene(&self) -> Scene {
        Scene::default().for_trade(self.trade)
    }

    /// A scene naming this AI's trade, built from `world` — the three facts
    /// [`WorldFacts`] carries, [`Scene::from_world`].
    pub fn scene_from(&self, world: &WorldFacts) -> Scene {
        Scene::from_world(world, self.trade)
    }

    /// The goal the machine is in (`AbstractAISkeleton.getState`, `:120-126`).
    pub fn state(&self) -> GuardGoal {
        self.machine.state()
    }

    /// `AbstractAISkeleton.resetAI` (`:145-152`): back to the entry goal, `IDLE`.
    pub fn reset(&mut self) {
        self.machine.reset();
    }

    /// One tick, with the trade stamped on the scene first (`:771`).
    ///
    /// A druid ([`Trade::Druid`]) also runs its two non-transition overrides
    /// here, on the scene [`Scene::druid`] carries: `atBuildingActions`
    /// (`EntityAIDruid.java:47-64`, only once arrived at the building, as
    /// Java calls it) and `updateRenderMetaData` (`:36-44`). Both are
    /// [`super::druid`]'s rules, not copied here; the combat goals have no
    /// `WorkerState`, so they count as `DECIDE` — anything but `IDLE` — for
    /// the render mark.
    pub fn tick(&mut self, scene: &mut Scene) -> Option<Fired<GuardGoal>> {
        scene.trade = Some(self.trade);
        let fired = self.machine.tick(scene);
        if self.trade == Trade::Druid {
            let mut druid = scene.druid.clone().unwrap_or_default();
            druid.at = scene.facts.at;
            druid.guard_pos = scene.facts.guard_pos;
            druid.research = scene.facts.research;
            druid.state = match self.machine.state() {
                GuardGoal::Worker(state) => state,
                _ => WorkerState::Decide,
            };
            if scene.facts.arrived_at_building {
                super::druid::at_building_actions(&mut druid);
            }
            super::druid::update_render_meta_data(&mut druid);
            scene.druid = Some(druid);
        }
        fired
    }
}

/// The guard's AI for `trade`: [`machine`]'s table plus the trade that reaches it.
///
/// The table is [`machine`]'s, not a copy. The trade is carried by [`GuardAi`] and
/// written to the scene on each [`GuardAi::tick`], so a caller that builds its own
/// scene cannot lose the reach flag of `getPersecutionDistance` (`:771`).
///
/// The two training trades are **not** answered here: their machines are the
/// academies' ([`super::training::machine_for`]), over a different goal and
/// scene type, and a guard table ticked for a trainee would be a table nobody
/// wrote. Callers pass this factory the guard trades only.
///
/// [`Trade::Cavalry`] is the one trade whose table is not plain [`machine`]:
/// `EntityAICavalry.java:77` registers its two mount targets on top of the
/// guard's, which is [`super::cavalry::cavalry_machine`]'s — this factory
/// calls it without copying it. [`Trade::Druid`] keeps the plain table: its
/// overrides are not transitions, they are called from [`decide`] and
/// [`GuardAi::tick`].
pub fn machine_for(trade: Trade) -> GuardAi {
    let machine = match trade {
        Trade::Cavalry => super::cavalry::cavalry_machine(),
        Trade::Knight
        | Trade::Ranger
        | Trade::Marksman
        | Trade::Huscarl
        | Trade::Druid
        | Trade::ArcherTraining
        | Trade::CombatTraining => machine(),
    };
    GuardAi { trade, machine }
}

/// The guard's machine: [`GUARD_TABLE`], then the two abort rules inserted in front
/// of `NEEDS_ITEM` and `INVENTORY_FULL`.
pub fn machine() -> Machine<GuardGoal, Scene> {
    let mut machine = Machine::new(GuardGoal::Worker(WorkerState::Idle), ENTITY_AI_TICKRATE);
    machine.add(Transition::target(
        GuardGoal::Worker(WorkerState::Idle),
        "idle",
        "AbstractEntityAIFight.java:74",
        1,
        Action::Fixed(Some(GuardGoal::start_working())),
    ));
    machine.add(Transition::target(
        GuardGoal::start_working(),
        "start_working",
        "AbstractEntityAIGuard.java:491",
        100,
        Action::Run(|scene: &mut Scene, _: GuardGoal| {
            // L'override du garde : `setTempNextPatrolPoint(position)` puis `DECIDE`,
            // sans `walkToBuilding` et sans passer par `PREPARING`.
            scene.temp_patrol_point = Some(scene.facts.building_at);
            Some(GuardGoal::decide())
        }),
    ));
    machine.add(Transition::target(
        GuardGoal::preparing(),
        "prepare",
        "AbstractEntityAIFight.java:76",
        20,
        Action::Run(|scene: &mut Scene, _: GuardGoal| {
            if scene.facts.has_tool {
                Some(GuardGoal::decide())
            } else {
                None
            }
        }),
    ));
    machine.add(Transition::goto(
        GuardGoal::decide(),
        GuardGoal::NoTarget,
        "decide_to_no_target",
        "AbstractEntityAIGuard.java:169",
        1,
    ));
    machine.add(Transition::target(
        GuardGoal::NoTarget,
        "should_sleep",
        "AbstractEntityAIGuard.java:170",
        SHOULD_SLEEP_INTERVAL.v() as u32,
        Action::Run(|scene: &mut Scene, _: GuardGoal| {
            if should_sleep(scene) {
                Some(GuardGoal::GuardSleep)
            } else {
                None
            }
        }),
    ));
    machine.add(Transition::target(
        GuardGoal::GuardSleep,
        "sleep",
        "AbstractEntityAIGuard.java:171",
        1,
        Action::Run(|scene: &mut Scene, _: GuardGoal| sleep_on_duty(scene)),
    ));
    machine.add(Transition::target(
        GuardGoal::GuardSleep,
        "sleep_particles",
        "AbstractEntityAIGuard.java:172",
        PARTICLE_INTERVAL.v() as u32,
        Action::Run(|scene: &mut Scene, _: GuardGoal| sleep_particles(scene)),
    ));
    machine.add(Transition::target(
        GuardGoal::GuardRegen,
        "regen",
        "AbstractEntityAIGuard.java:173",
        GUARD_REGEN_INTERVAL.v() as u32,
        Action::Run(|scene: &mut Scene, _: GuardGoal| regen(scene)),
    ));
    machine.add(Transition::target(
        GuardGoal::GuardFlee,
        "flee",
        "AbstractEntityAIGuard.java:174",
        20,
        Action::Run(|scene: &mut Scene, _: GuardGoal| flee_home(scene)),
    ));
    machine.add(Transition::target_when(
        GuardGoal::Attacking,
        "should_flee_in_combat",
        "AbstractEntityAIGuard.java:175",
        GUARD_REGEN_INTERVAL.v() as u32,
        |scene: &Scene, _: GuardGoal| should_flee(scene),
        Action::Fixed(Some(GuardGoal::GuardFlee)),
    ));
    machine.add(Transition::target_when(
        GuardGoal::NoTarget,
        "should_flee_idle",
        "AbstractEntityAIGuard.java:176",
        GUARD_REGEN_INTERVAL.v() as u32,
        |scene: &Scene, _: GuardGoal| should_flee(scene),
        Action::Fixed(Some(GuardGoal::GuardFlee)),
    ));
    machine.add(Transition::target(
        GuardGoal::NoTarget,
        "guard_decide",
        "AbstractEntityAIGuard.java:177",
        GUARD_TASK_INTERVAL.v() as u32,
        Action::Run(|scene: &mut Scene, _: GuardGoal| decide(scene)),
    ));
    machine.add(Transition::target(
        GuardGoal::GuardWake,
        "wake_up_guard",
        "AbstractEntityAIGuard.java:178",
        20,
        Action::Run(|scene: &mut Scene, _: GuardGoal| wake_up_guard(scene)),
    ));
    machine.add(Transition::target(
        GuardGoal::Attacking,
        "in_combat",
        "AbstractEntityAIGuard.java:180",
        8,
        Action::Run(|scene: &mut Scene, _: GuardGoal| in_combat(scene)),
    ));

    // `addTransitionGroup(GUARD_ABORT_AND_FIGHT, ...)` — in front of both lists
    // (`MeleeCombatAI.java:109-110`).
    machine.add_group(
        &GUARD_ABORT_GROUP,
        Transition::target(
            GuardGoal::NoTarget,
            "busy_check_target",
            "MeleeCombatAI.java:109",
            5,
            Action::Fixed(Some(GuardGoal::Attacking)),
        )
        .without_state(),
    );
    machine.add_group(
        &GUARD_ABORT_GROUP,
        Transition::target(
            GuardGoal::NoTarget,
            "busy_search_target",
            "MeleeCombatAI.java:110",
            80,
            Action::Fixed(Some(GuardGoal::Attacking)),
        )
        .without_state(),
    );
    machine
}

/// The combat helper the abort group and the combat machine share: `checkForTarget`
/// on a guard's scene, expressed on the combat facts (`:109`).
pub fn busy_check_target(targeted: bool) -> Option<CombatState> {
    if targeted {
        Some(CombatState::Attacking)
    } else {
        None
    }
}

/// `CombatState` is re-exported so a caller of [`busy_check_target`] does not have
/// to import two modules.
pub use super::goals::CombatState as GuardCombatState;

/// The table this module implements, first part.
pub fn table() -> &'static [Rule<GuardGoal>] {
    GUARD_TABLE
}

/// The second part: the two abort rules.
pub fn abort_table() -> &'static [Rule<CombatState>] {
    GUARD_ABORT_TABLE
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::state::WorkerState;

    fn guard() -> Scene {
        let mut scene = Scene::with_hut(Pos::new(0, 64, 0));
        scene.facts.has_tool = true;
        scene.facts.health = 20.0;
        scene.facts.max_health = 20.0;
        scene
    }

    #[test]
    fn a_scene_built_from_world_facts_carries_its_post_and_its_tool() {
        let mut world = WorldFacts::new();
        world.worker.at = Pos::new(10, 65, -4);
        world.building.position = Pos::new(20, 70, 8);
        world.building.citizen_has_tool = false;

        let scene = Scene::from_world(&world, Trade::Knight);

        assert_eq!(scene.trade, Some(Trade::Knight));
        assert_eq!(scene.facts.at, Pos::new(10, 65, -4));
        assert_eq!(scene.facts.building_at, Pos::new(20, 70, 8));
        assert_eq!(scene.facts.guard_pos, Pos::new(20, 70, 8));
        assert_eq!(scene.memory.last_action_pos, Pos::new(20, 70, 8));
        assert!(!scene.facts.has_tool);
    }

    #[test]
    fn a_barracks_of_level_four_gives_a_dumping_threshold_of_four_times_five() {
        // `AbstractEntityAIGuard.java:63,450-454` : cinq coups par niveau de
        // caserne ; le niveau lu est celui que `world.building.level` rapporte.
        let mut world = WorldFacts::new();
        world.building.level = 4;

        let scene = Scene::from_world(&world, Trade::Knight);

        assert_eq!(scene.facts.building_level, 4);
        assert_eq!(
            actions_until_dumping(scene.facts.building_level),
            4 * (ACTIONS_UNTIL_DUMPING.v() as i32)
        );

        // Level 0 is « no hut reported » (`BuildingFacts::level`) : it must
        // not fall back to the `1` of `GuardFacts::default()`, and neither
        // must a level outside 1..=5 — same rule as `training.rs`.
        for level in [0u8, 6] {
            world.building.level = level;
            assert_eq!(
                Scene::from_world(&world, Trade::Knight).facts.building_level,
                0,
                "level {level} ne rapporte pas de caserne 1..=5"
            );
        }
    }

    #[test]
    fn a_guard_within_reach_of_the_hut_stops_fleeing_and_regenerates() {
        // `walkToBuilding()` (`AbstractEntityAIGuard.java:403`) : à
        // `BUILDING_REACH_DIST` (4) de la hutte, inclusif, `flee` passe à
        // `GUARD_REGEN` ; à 5 blocs il continue de fuir.
        let mut world = WorldFacts::new();
        world.building.position = Pos::new(0, 64, 0);
        world.worker.at = Pos::new(4, 64, 0);

        let mut scene = Scene::from_world(&world, Trade::Knight);
        assert!(scene.facts.arrived_at_building);
        assert_eq!(flee_home(&mut scene), Some(GuardGoal::GuardRegen));

        world.worker.at = Pos::new(5, 64, 0);
        let mut scene = Scene::from_world(&world, Trade::Knight);
        assert!(!scene.facts.arrived_at_building);
        assert_eq!(flee_home(&mut scene), Some(GuardGoal::GuardFlee));
    }

    #[test]
    fn an_adaptability_sixty_guard_naps_on_fifty_and_rallies_at_amplifier_two() {
        // `AbstractEntityAIGuard.java:278` : `nextInt((int) (Adaptability * 0.5) + 20) == 1`
        // rend un dénominateur de 50 à 60 ; `:477` : `clamp(Adaptability / 30, 0, 3)`
        // rend un amplificateur de 2.
        let mut world = WorldFacts::new();
        world.worker.skill_levels[Skills::index(Skill::Adaptability)] = 60;

        let mut scene = Scene::from_world(&world, Trade::Knight);
        assert_eq!(scene.trade, Some(Trade::Knight));
        assert_eq!(scene.facts.adaptability, 60);

        scene.facts.sleep_chance = 0.5;
        scene.facts.sleep_roll = 21;
        assert!(
            !should_sleep(&mut scene),
            "21 mod 50 != 1 : pas de sieste (sur 20, 21 mod 20 vaudrait 1)"
        );
        scene.facts.sleep_roll = 51;
        assert!(should_sleep(&mut scene), "51 mod 50 == 1 : la sieste tire sur 50");

        let mut rallying = Scene::from_world(&world, Trade::Knight);
        rallying.facts.rally = Some(Pos::new(1, 64, 1));
        assert_eq!(rally(&mut rallying), None);
        // `:475-477` : durée `5 * TICKS_SECOND` = 5 * 20 = 100 (`Constants.java:21`).
        assert_eq!(
            rallying.speed_effect,
            Some((2, 100)),
            "60 / 30 = 2, 5 * TICKS_SECOND = 100"
        );
    }

    #[test]
    fn an_adaptability_zero_guard_naps_on_twenty_and_rallies_at_amplifier_zero() {
        // Les mêmes formules (`:278`, `:477`) à Adaptability 0 : dénominateur 20,
        // amplificateur 0.
        let mut world = WorldFacts::new();
        world.worker.skill_levels[Skills::index(Skill::Adaptability)] = 0;

        let mut scene = Scene::from_world(&world, Trade::Knight);
        assert_eq!(scene.facts.adaptability, 0);

        scene.facts.sleep_chance = 0.5;
        scene.facts.sleep_roll = 41;
        assert!(should_sleep(&mut scene), "41 mod 20 == 1 : la sieste tire sur 20");

        let mut rallying = Scene::from_world(&world, Trade::Knight);
        rallying.facts.rally = Some(Pos::new(1, 64, 1));
        assert_eq!(rally(&mut rallying), None);
        assert_eq!(
            rallying.speed_effect,
            Some((0, 100)),
            "0 / 30 = 0, 5 * TICKS_SECOND = 100"
        );
    }

    #[test]
    fn a_negative_adaptability_counts_as_zero() {
        let mut world = WorldFacts::new();
        world.worker.skill_levels[Skills::index(Skill::Adaptability)] = -3;

        let scene = Scene::from_world(&world, Trade::Knight);

        assert_eq!(scene.facts.adaptability, 0);
    }

    #[test]
    fn a_guard_without_a_weapon_goes_and_fetches_one_instead_of_fighting() {
        // `:190-204`.
        let mut scene = guard();
        scene.facts.has_tool = false;
        assert_eq!(in_combat(&mut scene), Some(GuardGoal::preparing()));
        assert!(!scene.can_use_rails, "combat entered even without a weapon");
        scene.facts.has_tool = true;
        assert_eq!(in_combat(&mut scene), None);
        assert_eq!(scene.memory.fight_timer, 600);
    }

    #[test]
    fn a_healthy_guard_never_naps() {
        // `:270-273`: a hurt guard, a target, a fight timer or a sickness forbid it.
        let mut scene = guard();
        scene.facts.last_hurt_by_mob = true;
        assert!(!should_sleep(&mut scene));
        let mut targeted = guard();
        targeted.facts.target = Some(Pos::new(1, 64, 0));
        assert!(!should_sleep(&mut targeted));
        let mut fighting = guard();
        fighting.memory.fight_timer = 100;
        assert!(!should_sleep(&mut fighting));
        let mut sick = guard();
        sick.facts.sick = true;
        assert!(!should_sleep(&mut sick));
    }

    #[test]
    fn a_level_one_guard_naps_once_in_twenty_one_checks() {
        // `:278-287`: `nextInt(20 + Adaptability / 2) == 1`.
        let mut hit = guard();
        hit.facts.adaptability = 2;
        hit.facts.sleep_roll = 1;
        hit.facts.sleep_chance = 0.5;
        assert!(should_sleep(&mut hit));
        assert!(hit.memory.sleep_timer >= 2500 && hit.memory.sleep_timer < 3000);
        assert!(hit.sat_down);

        let mut miss = guard();
        miss.facts.adaptability = 2;
        miss.facts.sleep_roll = 0;
        miss.facts.sleep_chance = 0.5;
        assert!(!should_sleep(&mut miss));
    }

    #[test]
    fn the_sleep_research_makes_a_nap_less_likely() {
        // `:275` — `chance = 1 / (1 + SLEEP_LESS)`.
        let mut scene = guard();
        scene.facts.adaptability = 2;
        scene.facts.sleep_roll = 1;
        scene.facts.research.sleep_less = 3.0;
        scene.facts.sleep_chance = 0.4;
        assert!(!should_sleep(&mut scene), "1/(1+3) = 0.25, and 0.4 is above it");
        scene.facts.sleep_chance = 0.2;
        assert!(should_sleep(&mut scene));
    }

    #[test]
    fn a_nap_ends_when_something_hurts_the_guard_or_the_timer_runs_out() {
        // `:316-322`.
        // `:316` — `(sleepTimer -= getTickRate()) < 0` : strictement negatif, donc
        // 2500 n'est pas encore la fin et 5 -> 0 non plus.
        let mut scene = guard();
        scene.memory.sleep_timer = 9;
        assert_eq!(sleep_on_duty(&mut scene), None);
        assert_eq!(scene.memory.sleep_timer, 4, "the machine ticks five times a tick");
        assert_eq!(sleep_on_duty(&mut scene), Some(GuardGoal::NoTarget));
        assert!(scene.stood_up);
        assert_eq!(scene.experience, 1.0);

        let mut hurt = guard();
        hurt.memory.sleep_timer = 2000;
        hurt.facts.last_hurt_by_mob = true;
        assert_eq!(sleep_on_duty(&mut hurt), Some(GuardGoal::NoTarget));
        assert_eq!(
            hurt.memory.sleep_timer, 2000,
            "`||` short-circuits: a hurt guard wakes without the timer moving (`:316`)"
        );
        assert!(hurt.cleared_threat_target, "`removeCurrentTarget()` (`:319`)");
    }

    #[test]
    fn sleeping_regenerates_half_a_point_a_tick() {
        // `:301-304`.
        let mut scene = guard();
        scene.facts.health = 10.0;
        assert_eq!(sleep_particles(&mut scene), None);
        assert_eq!(scene.facts.health, 10.5);
        let mut full = guard();
        assert_eq!(sleep_particles(&mut full), None);
        assert_eq!(full.facts.health, 20.0, "full health does not overflow");
    }

    #[test]
    fn fleeing_needs_low_health_distance_retrieval_and_the_research() {
        // `:353-361`.
        let mut scene = guard();
        scene.facts.retrieves_on_low_health = true;
        scene.facts.health = 3.0;
        scene.facts.at = Pos::new(10, 64, 0);
        scene.facts.research.retreat = 0.0;
        assert!(!should_flee(&scene), "no RETREAT, no flight");
        scene.facts.research.retreat = 1.0;
        assert!(should_flee(&scene));
        scene.facts.at = Pos::new(4, 64, 0);
        assert!(!should_flee(&scene), "too close to the hut to bother");
        scene.facts.at = Pos::new(10, 64, 0);
        scene.facts.health = 5.0;
        assert!(!should_flee(&scene), "5 of 20 is above a fifth");
    }

    #[test]
    fn a_guard_without_the_retrieve_setting_dies_at_its_post() {
        // `:355` — `shallRetrieveOnLowHealth()` guards everything.
        let mut scene = guard();
        scene.facts.health = 1.0;
        scene.facts.at = Pos::new(30, 64, 0);
        scene.facts.research.retreat = 5.0;
        assert!(!should_flee(&scene));
    }

    #[test]
    fn regenerating_stops_at_three_quarters_health_and_a_nearby_enemy_preempts_it() {
        // `:368-385`.
        let mut scene = guard();
        scene.facts.retrieves_on_low_health = true;
        scene.facts.health = 10.0;
        assert_eq!(regen(&mut scene), Some(GuardGoal::GuardRegen));
        // `:379` : `MobEffectInstance(REGENERATION, 200)` — 200 ticks.
        assert_eq!(scene.regenerating, Some(200));
        scene.facts.has_regeneration = true;
        assert_eq!(regen(&mut scene), Some(GuardGoal::GuardRegen));
        assert_eq!(scene.regenerating, Some(200), "the duration is not cleared");

        let mut healed = guard();
        healed.facts.retrieves_on_low_health = true;
        healed.facts.health = 19.0;
        assert_eq!(healed.facts.health, 19.0);
        assert_eq!(
            regen(&mut healed),
            Some(GuardGoal::start_working()),
            "above 75% the guard goes back to work"
        );

        let mut attacked = guard();
        attacked.facts.threat_within_10 = true;
        attacked.facts.health = 2.0;
        attacked.facts.retrieves_on_low_health = true;
        assert_eq!(regen(&mut attacked), Some(GuardGoal::Attacking));
    }

    #[test]
    fn fleeing_home_grants_the_speed_it_was_researched_with() {
        // `:392-409`.
        let mut scene = guard();
        scene.facts.research.fleeing_speed = 2.0;
        assert_eq!(flee_home(&mut scene), Some(GuardGoal::GuardFlee));
        // `:399` : `MobEffectInstance(MOVEMENT_SPEED, 200, (int) effect)`.
        assert_eq!(scene.speed_effect, Some((2, 200)));
        scene.facts.arrived_at_building = true;
        assert_eq!(flee_home(&mut scene), Some(GuardGoal::GuardRegen));
        let mut slow = guard();
        slow.facts.has_speed = true;
        assert_eq!(flee_home(&mut slow), Some(GuardGoal::GuardFlee));
        assert_eq!(slow.speed_effect, None);
    }

    #[test]
    fn fleeing_speed_lasts_two_hundred_ticks() {
        // `AbstractEntityAIGuard.java:399` : `MobEffectInstance(MOVEMENT_SPEED, 200, ...)`.
        let mut scene = guard();
        scene.facts.research.fleeing_speed = 2.0;
        assert_eq!(flee_home(&mut scene), Some(GuardGoal::GuardFlee));
        assert_eq!(scene.speed_effect, Some((2, 200)));
    }

    #[test]
    fn rallying_speed_lasts_five_seconds_at_the_adaptability_amplifier() {
        // `AbstractEntityAIGuard.java:475-477` : `5 * TICKS_SECOND` ticks,
        // amplifier `clamp(Adaptability / 30, 0, 3)` ; `TICKS_SECOND = 20`
        // (`Constants.java:21`), donc 5 * 20 = 100 ticks, et 60 / 30 = 2.
        let mut scene = guard();
        scene.facts.adaptability = 60;
        scene.facts.rally = Some(Pos::new(1, 64, 1));
        assert_eq!(rally(&mut scene), None);
        assert_eq!(scene.speed_effect, Some((2, 100)));
    }

    #[test]
    fn a_guard_that_already_has_the_effect_writes_no_duration() {
        // Fuite (`:394`) et ralliement (`:470`) : `if (!worker.hasEffect(MOVEMENT_SPEED))`.
        let mut fleeing = guard();
        fleeing.facts.has_speed = true;
        fleeing.facts.research.fleeing_speed = 2.0;
        assert_eq!(flee_home(&mut fleeing), Some(GuardGoal::GuardFlee));
        assert_eq!(fleeing.speed_effect, None);

        let mut rallying = guard();
        rallying.facts.has_speed = true;
        rallying.facts.rally = Some(Pos::new(1, 64, 1));
        assert_eq!(rally(&mut rallying), None);
        assert_eq!(rallying.speed_effect, None);

        // Régénération (`:377`) : `if (!worker.hasEffect(REGENERATION))`.
        let mut healing = guard();
        healing.facts.retrieves_on_low_health = true;
        healing.facts.health = 10.0;
        healing.facts.has_regeneration = true;
        assert_eq!(regen(&mut healing), Some(GuardGoal::GuardRegen));
        assert_eq!(healing.regenerating, None);
    }

    #[test]
    fn waking_a_comrade_gives_up_after_thirty_ticks_or_when_none_is_left() {
        // `:229-261`.
        let mut scene = guard();
        assert_eq!(wake_up_guard(&mut scene), Some(GuardGoal::NoTarget));
        scene.memory.sleeping_guard = Some(Pos::new(10, 64, 0));
        assert_eq!(wake_up_guard(&mut scene), None);
        assert_eq!(scene.walked_to, Some((Pos::new(10, 64, 0), 4)));
        scene.memory.wake_timer = 31;
        assert_eq!(wake_up_guard(&mut scene), Some(GuardGoal::NoTarget));
    }

    #[test]
    fn a_comrade_within_reach_is_hit_and_left_to_wake() {
        // `:252-258`.
        let mut scene = guard();
        scene.memory.sleeping_guard = Some(Pos::new(1, 64, 0));
        assert_eq!(wake_up_guard(&mut scene), Some(GuardGoal::NoTarget));
        assert_eq!(scene.memory.sleeping_guard, None);
        assert_eq!(scene.walked_to, None);
    }

    #[test]
    fn a_guarding_soldier_shuffles_once_in_ten() {
        // `:425-431`.
        let mut scene = guard();
        scene.facts.shuffle_roll = 0;
        assert_eq!(guard_movement(&mut scene), None);
        assert_eq!(scene.walked_to, Some((scene.facts.guard_pos, 5)));
        let mut still = guard();
        still.facts.shuffle_roll = 3;
        assert_eq!(guard_movement(&mut still), None);
        assert_eq!(still.walked_to, None);
    }

    #[test]
    fn a_follower_teleports_when_it_falls_thirty_blocks_behind() {
        // `:438-448`.
        let mut scene = guard();
        scene.facts.follow_pos = Some(Pos::new(40, 64, 0));
        assert_eq!(follow(&mut scene), None);
        assert_eq!(scene.walked_to, None);
        assert_eq!(scene.memory.last_action_pos, Pos::new(40, 64, 0));

        let mut close = guard();
        close.facts.follow_pos = Some(Pos::new(10, 64, 0));
        assert_eq!(follow(&mut close), None);
        assert_eq!(close.walked_to, Some((Pos::new(10, 64, 0), 6)));
        close.facts.tight_grouping = false;
        let _ = follow(&mut close);
        assert_eq!(close.walked_to, Some((Pos::new(10, 64, 0), 15)));
    }

    #[test]
    fn a_rally_point_wins_over_the_task() {
        // `:707-710` comes before the switch (`:712-719`).
        let mut scene = guard();
        scene.facts.task = GuardTask::Guard;
        scene.facts.rally = Some(Pos::new(3, 64, 3));
        scene.facts.rally_reachable = true;
        assert_eq!(decide(&mut scene), None);
        assert_eq!(scene.walked_to, Some((Pos::new(3, 64, 3), 6)));
        // `:700` : `GLOW_EFFECT_DURATION` = 20 * 30 = 600 (`Constants.java:168`).
        assert_eq!(scene.glowing, Some(600));
    }

    #[test]
    fn an_unreachable_rally_point_falls_back_to_the_task() {
        // `:707` — `isReachableFromLocation` gates the branch.
        let mut scene = guard();
        scene.facts.task = GuardTask::Guard;
        scene.facts.rally = Some(Pos::new(3, 64, 3));
        scene.facts.rally_reachable = false;
        scene.facts.shuffle_roll = 0;
        assert_eq!(decide(&mut scene), None);
        assert_eq!(scene.walked_to, Some((scene.facts.guard_pos, 5)));
    }

    #[test]
    fn deciding_without_a_tool_prepares_and_the_fight_timer_expires() {
        // `:679-696`.
        let mut scene = guard();
        scene.facts.has_tool = false;
        assert_eq!(decide(&mut scene), Some(GuardGoal::preparing()));

        let mut fighting = guard();
        fighting.memory.fight_timer = 50;
        let _ = decide(&mut fighting);
        assert!(
            fighting.memory.fight_timer <= 0,
            "one decide tick takes a whole 100-tick interval off the 600-tick timer"
        );
        assert!(fighting.can_use_rails, "combat left, rails allowed again");
    }

    #[test]
    fn the_regular_action_counter_rerolls_on_its_twelfth_tick() {
        // `:668-672` — `regularActionTimer++ > 10` compare la valeur **avant**
        // incrementation : il faut donc 11 deja la pour remettre a zero.
        let mut scene = guard();
        scene.memory.regular_action_timer = 10;
        let _ = decide(&mut scene);
        assert_eq!(scene.memory.regular_action_timer, 11, "10 n'est pas > 10");
        let _ = decide(&mut scene);
        assert_eq!(scene.memory.regular_action_timer, 0, "11 > 10 : remise a zero");
        scene.memory.regular_action_timer = 3;
        let _ = decide(&mut scene);
        assert_eq!(scene.memory.regular_action_timer, 4);
    }

    #[test]
    fn patrolling_a_mine_without_a_mine_prepares() {
        // `:551-554`.
        let mut scene = guard();
        assert_eq!(patrol_mine(&mut scene), Some(GuardGoal::preparing()));
        scene.facts.mine_pos = Some(Pos::new(2, 64, 2));
        assert_eq!(patrol_mine(&mut scene), None);
        assert_eq!(scene.memory.current_patrol_point, Some(Pos::new(2, 64, 2)));
    }

    #[test]
    fn a_manual_patrol_only_rerolls_its_point_one_time_in_five() {
        // `:512-531`.
        let mut scene = guard();
        scene.facts.manual_target = true;
        scene.facts.shuffle_roll = 1;
        scene.facts.patrol_point = Some(Pos::new(7, 64, 7));
        assert_eq!(patrol(&mut scene), None);
        assert_eq!(scene.memory.current_patrol_point, Some(Pos::new(7, 64, 7)));
        let mut seldom = guard();
        seldom.facts.manual_target = true;
        seldom.facts.shuffle_roll = 3;
        seldom.memory.current_patrol_point = Some(Pos::new(1, 64, 1));
        seldom.facts.arrived_at_patrol = true;
        assert_eq!(patrol(&mut seldom), None);
        assert_eq!(seldom.memory.current_patrol_point, None);
    }

    #[test]
    fn an_automatic_patrol_reaches_its_point_and_delays_ten_ticks() {
        // `:534-540`.
        let mut scene = guard();
        scene.facts.patrol_point = Some(Pos::new(7, 64, 7));
        scene.facts.patrol_loaded = false;
        assert_eq!(patrol(&mut scene), None);
        assert!(scene.patrol_reached);
        assert_eq!(scene.memory.current_patrol_point, Some(Pos::new(7, 64, 7)));
        assert_eq!(
            scene.walked_to, None,
            "a chunk that is not loaded short-circuits before `walkToSafePos`"
        );
    }

    #[test]
    fn a_loaded_patrol_point_is_walked_to_with_the_default_four_block_stop() {
        // `:535` calls `walkToSafePos(pos)`, i.e. `walkToPos(worker, pos, 4, true)`
        // (`AbstractEntityAIBasic.java:830-833`); arrival is `walkToSafePos`
        // answering true, not a second call.
        let mut scene = guard();
        scene.facts.patrol_point = Some(Pos::new(7, 64, 7));
        scene.facts.patrol_loaded = true;
        scene.facts.arrived_at_patrol = false;
        assert_eq!(patrol(&mut scene), None);
        assert_eq!(scene.walked_to, Some((Pos::new(7, 64, 7), 4)));
        assert!(!scene.patrol_reached);
    }

    #[test]
    fn the_execution_distance_follows_the_task_and_doubles_for_a_knight_at_its_post() {
        // `:757-773`.
        let mut scene = guard();
        assert_eq!(persecution_distance(&scene, false), 10);
        assert_eq!(persecution_distance(&scene, true), 30);
        scene.facts.task = GuardTask::Patrol;
        assert_eq!(persecution_distance(&scene, false), 80);
        scene.facts.task = GuardTask::Follow;
        assert_eq!(persecution_distance(&scene, true), 30);
        scene.facts.task = GuardTask::PatrolMine;
        assert_eq!(persecution_distance(&scene, false), 30);
        scene.facts.rally = Some(Pos::new(1, 64, 1));
        assert_eq!(persecution_distance(&scene, true), 30, "a rally point caps it");
    }

    #[test]
    fn the_reference_point_is_the_last_action_on_patrol_and_the_post_otherwise() {
        // `:738-750`.
        let mut scene = guard();
        scene.memory.last_action_pos = Pos::new(9, 64, 9);
        assert_eq!(task_reference_point(&scene), scene.facts.guard_pos);
        scene.facts.task = GuardTask::Patrol;
        assert_eq!(task_reference_point(&scene), Pos::new(9, 64, 9));
        scene.facts.task = GuardTask::Follow;
        scene.facts.follow_pos = Some(Pos::new(4, 64, 4));
        assert_eq!(task_reference_point(&scene), Pos::new(4, 64, 4));
    }

    #[test]
    fn the_persecution_test_squares_the_sum_of_the_two_ranges() {
        // `:728-731`.
        let mut scene = guard();
        scene.memory.last_action_pos = Pos::new(0, 64, 0);
        scene.facts.task = GuardTask::Guard;
        // Post at the origin, reach 10 + 2 = 12.
        assert!(within_persecution_distance(&scene, Pos::new(12, 64, 0), 2.0, false));
        assert!(!within_persecution_distance(&scene, Pos::new(13, 64, 0), 2.0, false));
        assert!(within_persecution_distance(&scene, Pos::new(32, 64, 0), 2.0, true));
    }

    #[test]
    fn a_guard_fighting_or_following_cannot_be_interrupted() {
        // `:776-784`.
        let mut scene = guard();
        assert!(can_be_interrupted(&scene));
        scene.memory.fight_timer = 1;
        assert!(!can_be_interrupted(&scene));
        let mut attacked = guard();
        attacked.facts.last_attacker = true;
        assert!(!can_be_interrupted(&attacked));
        let mut following = guard();
        following.facts.task = GuardTask::Follow;
        assert!(!can_be_interrupted(&following));
        let mut rallying = guard();
        rallying.facts.rally = Some(Pos::new(1, 64, 1));
        assert!(!can_be_interrupted(&rallying));
    }

    #[test]
    fn a_guarding_soldier_only_helps_within_its_execution_distance() {
        // `:643-657`.
        let mut scene = guard();
        assert!(can_help(&scene, Pos::new(5, 64, 0), 2.0, false));
        assert!(!can_help(&scene, Pos::new(40, 64, 0), 2.0, false));
        scene.facts.task = GuardTask::Patrol;
        assert!(can_help(&scene, Pos::new(40, 64, 0), 2.0, false), "80 blocks on patrol");
    }

    #[test]
    fn helping_a_comrade_wakes_the_guard_and_registers_the_fight() {
        // `:628-635` and `:652-653`.
        let mut scene = guard();
        scene.memory.sleep_timer = 900;
        scene.sat_down = true;
        assert!(help_scene(&mut scene, Pos::new(2, 64, 0), 2.0, false));
        assert!(scene.helping);
        assert!(scene.stood_up, "a sleeping guard is woken by the call");
        let mut far = guard();
        assert!(!help_scene(&mut far, Pos::new(99, 64, 0), 2.0, false));
        assert!(!far.helping);
    }

    #[test]
    fn the_dump_threshold_is_five_kills_per_building_level() {
        // `:450-454`.
        assert_eq!(actions_until_dumping(1), 5);
        assert_eq!(actions_until_dumping(5), 25);
    }

    #[test]
    fn the_guard_machine_matches_its_table_and_puts_the_abort_rules_first() {
        // `AbstractEntityAIFight.java:73-77`, `AbstractEntityAIGuard.java:168-181`,
        // then `MeleeCombatAI.java:109-110`.
        let machine = machine();
        let rules: Vec<&'static str> = machine
            .transitions()
            .iter()
            .map(|transition| transition.rule)
            .collect();
        assert_eq!(rules.len(), GUARD_TABLE.len() + 2);
        for (index, rule) in GUARD_TABLE.iter().enumerate() {
            assert_eq!(rules[index], rule.rule, "priority {}", rule.priority);
            assert_eq!(machine.transitions()[index].tick_rate, rule.tick_rate);
        }
        assert_eq!(rules[rules.len() - 2], "busy_check_target");
        assert_eq!(rules[rules.len() - 1], "busy_search_target");
        assert_eq!(machine.state(), GuardGoal::Worker(WorkerState::Idle));
    }

    #[test]
    fn machine_for_adds_the_mount_targets_for_the_cavalryman_only() {
        // `EntityAICavalry.java:77-80` registers FIND_MOUNT and FIND_STABLE on
        // top of the guard table; the druid's overrides are not transitions,
        // so its machine stays the plain table.
        let cavalry = machine_for(Trade::Cavalry);
        assert_eq!(cavalry.trade(), Trade::Cavalry);
        assert_eq!(
            cavalry.machine().transitions().len(),
            machine().transitions().len() + 2,
            "le cavalier ne monte pas les deux cibles de cavalry.rs"
        );
        let druid = machine_for(Trade::Druid);
        assert_eq!(druid.trade(), Trade::Druid);
        assert_eq!(
            druid.machine().transitions().len(),
            machine().transitions().len()
        );
    }

    #[test]
    fn a_druid_on_guard_duty_walks_to_its_post_instead_of_shuffling() {
        // `EntityAIDruid.java:67-83`: `nextInt(3) < 1` walks to the post.
        let mut scene = guard().for_trade(Trade::Druid);
        scene.facts.guard_pos = Pos::new(10, 64, 0);
        scene.druid = Some(crate::entity_ai::druid::Scene {
            roll: 0,
            ..Default::default()
        });
        assert_eq!(decide(&mut scene), None);
        assert_eq!(scene.walked_to, Some((Pos::new(10, 64, 0), 4)));
    }

    #[test]
    fn an_unmounted_cavalryman_who_may_ride_is_sent_to_find_a_mount() {
        // `EntityAICavalry.java:102-112`: unmounted -> FIND_MOUNT, mounted ->
        // the parent's decide.
        let mut scene = guard().for_trade(Trade::Cavalry);
        scene.cavalry = Some(crate::entity_ai::cavalry::Scene {
            facts: crate::entity_ai::facts::CavalryFacts {
                may_ride: true,
                ..Default::default()
            },
            ..Default::default()
        });
        assert_eq!(decide(&mut scene), Some(GuardGoal::FindMount));
        scene.cavalry.as_mut().expect("scène cavalier").facts.mounted = true;
        assert_eq!(decide(&mut scene), None);
    }

    #[test]
    fn a_druid_at_its_hut_records_its_potion_transfer_and_request() {
        // `EntityAIDruid.java:47-64`: 32 potions transferred, a request of
        // 16 (minimum 8) below 8 carried.
        let mut ai = machine_for(Trade::Druid);
        let mut scene = guard().for_trade(Trade::Druid);
        scene.facts.arrived_at_building = true;
        scene.facts.research.druid_use_potions = 1.0;
        scene.druid = Some(crate::entity_ai::druid::Scene {
            magic_potions: 0,
            ..Default::default()
        });
        let _ = ai.tick(&mut scene);
        let druid = scene.druid.as_ref().expect("la scène du druide");
        assert_eq!(druid.potions_to_transfer, 32);
        assert_eq!(
            druid.potion_request,
            Some(crate::entity_ai::druid::PotionRequest {
                amount: 16,
                minimum: 8
            })
        );
    }

    #[test]
    fn a_guard_without_a_weapon_lands_on_preparing_not_in_a_trap() {
        let mut machine = machine();
        let mut scene = guard();
        scene.facts.has_tool = false;
        scene.facts.arrived_at_building = true;
        assert_eq!(
            machine.state(),
            GuardGoal::Worker(WorkerState::Idle),
            "no tick has run yet: the machine waits in IDLE"
        );
        // Un tick : IDLE -> START_WORKING (`AbstractEntityAIFight.java:74`).
        let _ = machine.tick(&mut scene);
        assert_eq!(
            machine.state(),
            GuardGoal::Worker(WorkerState::StartWorking)
        );
        // Deux : le garde **ecrase** `startWorkingAtOwnBuilding` et rend DECIDE au
        // lieu de PREPARING (`AbstractEntityAIGuard.java:487-494`).
        let _ = machine.tick(&mut scene);
        assert_eq!(machine.state(), GuardGoal::decide());
        assert_eq!(scene.temp_patrol_point, Some(scene.facts.building_at));
        // Ensuite DECIDE -> NO_TARGET -> `guard_decide`, qui renvoie PREPARING
        // parce que le garde n'a pas d'outil (`:679-682`) : pas de cul-de-sac.
        for _ in 0..4 {
            let _ = machine.tick(&mut scene);
        }
        assert_eq!(machine.state(), GuardGoal::preparing());
        assert!(machine.missing().is_none(), "PREPARING must have a rule");
    }

    #[test]
    fn the_constants_of_the_guard_keep_their_lines() {
        assert_eq!(COMBAT_TIME.v(), 600);
        assert_eq!(MAX_PATROL_DERIVATION.v(), 80);
        assert_eq!(MAX_FOLLOW_DERIVATION.v(), 30);
        assert_eq!(MAX_GUARD_DERIVATION.v(), 10);
        assert_eq!(KNIGHT_DERIVATION_BONUS.v(), 20);
        assert_eq!(PATROL_DEVIATION_RAID_POINT.v(), 1600);
        assert_eq!(WAKE_TIMER_LIMIT.v(), 30);
        assert!(NAP_TICKS.source.contains("AbstractEntityAIGuard.java:282"));
    }
}
