//! A raider's life: the tick, the spawn invulnerability, the push Java never lets
//! through, the 30-minute despawn, the death, and the two lines a colony writes
//! about it.
//!
//! Java reference, relative to `minecolonies-src/src/main/java/com/minecolonies/`:
//! `api/entity/mobs/AbstractEntityMinecoloniesMonster.java` (422 L) for the base —
//! the push refusal (`:122-151`), `aiStep` (`:254-285`), the collision counter
//! (`:66-71`, `:268-271`), the two constructors' `setPersistenceRequired` (`:97`),
//! `spawnPos` (`:86`, `:262-265`, `:333-346`) and the peaceful rule (`:418-421`); and
//! `api/entity/mobs/AbstractEntityMinecoloniesRaider.java` (551 L) for the raid half —
//! `aiStep` (`:266-350`), the slow cadence (`:300`), the chunk change (`:307-314`),
//! `onEnterChunk` (`:356-365`), the despawn (`:316-321`, `:219-222`), the registration
//! (`:323-326`, `:403-413`), the chief's aura (`:328-343`), `remove` (`:380-388`),
//! `die` (`:415-423`), the save (`:224-263`) and `removeWhenFarAway` (`:202-205`).
//!
//! **Two fields of Java are shadowed, and the shadowing decides behaviour.** A
//! subclass field hides a superclass field of the same name, statically: inside
//! `Monster.push`, the name resolves to the **base's** field. Measured:
//!
//! - `AbstractEntityMinecoloniesRaider` declares its own `invulTime` (`Raider:114`)
//!   over the base's (`Monster:56`), and its own `collisionCounter` (`Raider:129`)
//!   over the base's (`Monster:66`).
//! - `Monster.push` refuses while `Monster.invulTime > 0` (`:135`), and **no line of
//!   that file decrements it**: `grep -n invulTime` returns four lines in the two
//!   files — the two declarations, `:135`, and `Raider:275-277`, which writes the
//!   *raider's* field. So a MineColonies mob never pushes an entity, and the
//!   counter logic below `:140` is unreachable in game.
//! - The raider's own `collisionCounter` is decremented by `Raider:284-287` and
//!   incremented by nobody, because `push` touched the base's field.
//!
//! The port keeps **one** push immunity and **one** counter — the base's pair, the
//! one that decides — in [`Pushing`], and keeps Java's arithmetic in
//! [`Pushing::push`] so a maintainer who fixes the shadowing finds the rule intact.
//! [`Pushing::refuses_push`] records what the game does today.
//!
//! **What this module does not hold.** No `ThreatTable` (`src/entity_ai/threat.rs`
//! carries it), no damage arithmetic (`super::damage`, `super::stats`), no spawn
//! (`super::spawn`), and no saved value of its own: [`Life`] owns one
//! `super::state::Raider`, the attachment Java's three tags became.
//!
//! **Why the 30-minute despawn is not answered by the `mob_despawn` hook.**
//! `Despawn::Allow` discards without `die`, so the colony would never be told
//! (`Raider:415-423` calls `onEntityDeath`), and the hook's host is read-only and
//! carries no `LevelRef`, so the clock it needs (`:221`) is unreadable there.
//! `MANQUANT.md` M-13 has the measurement.

use mod_api::{
    ActiveEffect, EntityRef, EntityTravelToDimensionEvent, Flow, Host, Identifier, ServerHost,
};

use crate::entity_ai::Tuned;
use crate::manager_05::{EventBook, Route};

use super::constants::{
    CHIEF_SWORD_SPEED_DIFFICULTY, SPEED_EFFECT_DURATION, SPEED_EFFECT_MULTIPLIER,
    TICKS_TO_DESPAWN, TIME_TO_COUNTDOWN,
};
use super::damage;
use super::state::{self, Raider};

// ---------------------------------------------------------------------------
// 1. The numbers this file is tuned with, each with its line
// ---------------------------------------------------------------------------

/// `AbstractEntityCitizen.ENTITY_AI_TICKRATE` (`api/entity/citizen/
/// AbstractEntityCitizen.java:64`): 5, the period of a mob's AI machine
/// (`Monster:279`). Read where Java imports it (`Monster:38`).
pub const ENTITY_AI_TICKRATE: Tuned =
    Tuned::new(5, "api/entity/citizen/AbstractEntityCitizen.java:64");

/// The spawn invulnerability, `2 * 20`, declared **twice** in Java (`Monster:56`,
/// `Raider:114`) because the raider shadows it. The port keeps the value once.
pub const SPAWN_INVULNERABLE_TICKS: Tuned = Tuned::new(
    40,
    "api/entity/mobs/AbstractEntityMinecoloniesMonster.java:56 (idem Raider:114)",
);

/// `COLL_THRESHOLD` (`Monster:71`): past this many collision points the mob stops
/// pushing entities, which is how Java keeps a raid from turning into a pile.
pub const COLL_THRESHOLD: Tuned =
    Tuned::new(50, "api/entity/mobs/AbstractEntityMinecoloniesMonster.java:71");

/// The step one `push` adds (`Monster:140`: `collisionCounter += 3`).
pub const PUSH_COLLISION_STEP: Tuned =
    Tuned::new(3, "api/entity/mobs/AbstractEntityMinecoloniesMonster.java:140");

/// The reset threshold (`Monster:142-145`: `COLL_THRESHOLD * 3`, then `0`).
pub const PUSH_COLLISION_RESET: Tuned =
    Tuned::new(150, "api/entity/mobs/AbstractEntityMinecoloniesMonster.java:142");

/// `NO_COLONY_ID` (`api/util/constant/ColonyManagerConstants.java:56`): what
/// `ColonyUtils.getOwningColony` answers for an unclaimed chunk
/// (`api/util/ColonyUtils.java:160`), tested by the pass-through rule (`:360`).
pub const NO_COLONY_ID: i32 = 0;

/// The radius of `level().isAreaLoaded(blockPosition(), 3)` (`Raider:204`).
pub const AREA_LOADED_RANGE: Tuned =
    Tuned::new(3, "api/entity/mobs/AbstractEntityMinecoloniesRaider.java:204");

/// The aura's reach on each axis, as `expandTowards` takes it:
/// `(SPEED_EFFECT_DISTANCE, 3.0, SPEED_EFFECT_DISTANCE)`
/// (`api/entity/mobs/RaiderMobUtils.java:214-217`). The `3.0` is a literal there,
/// not a constant.
pub const AURA_EXPAND: [Tuned; 3] = [
    Tuned::new(7, "api/entity/mobs/RaiderMobUtils.java:214-217"),
    Tuned::new(3, "api/entity/mobs/RaiderMobUtils.java:214-217"),
    Tuned::new(7, "api/entity/mobs/RaiderMobUtils.java:214-217"),
];

/// `COLONY_SET_RAIDED_CHANCE` (`Raider:69`): the pass-through roll is
/// `random.nextInt(20) <= 0`, i.e. one chunk change in twenty (`:310`). The caller
/// draws the number and passes it as [`TickInput::pass_through_roll`].
pub const COLONY_SET_RAIDED_CHANCE: Tuned =
    Tuned::new(20, "api/entity/mobs/AbstractEntityMinecoloniesRaider.java:69");

/// `shouldDespawnInPeaceful` (`Monster:418-421`): `true`, so vanilla's `checkDespawn`
/// discards a raider in peaceful.
///
/// **No listener is needed for it, and that is a decision, not an omission.** The
/// rule is the engine's: vanilla asks it before any persistence test and discards the
/// mob itself, and the port's raiders are copies of vanilla hostile mobs
/// (`types::TEMPLATE_MELEE`), which the same rule covers. A `mob_despawn` listener
/// answering `Deny` here would *break* it; answering `Allow` would discard a mob
/// vanilla already discards. The constant is here because the rule belongs to this
/// class, and the report says the listener has nothing to add.
pub const SHOULD_DESPAWN_IN_PEACEFUL: bool = true;

// ---------------------------------------------------------------------------
// 2. The push (Monster:122-151), and the shadowing that hides it
// ---------------------------------------------------------------------------

/// The base class's collision bookkeeping: the two fields `Monster:56` and
/// `Monster:66` declare, and the two rules that read them.
///
/// **The immunity is never decremented in Java** (see the module note), so
/// [`Pushing::refuses_push`] is `true` for the mob's whole life. Both the
/// measurement and the rule are kept: one is what the game does, the other is what
/// the line says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pushing {
    /// `Monster.invulTime` (`:56`) — the base's field, the one `push` reads (`:135`).
    immunity: i32,
    /// `Monster.collisionCounter` (`:66`).
    collisions: i32,
}

impl Pushing {
    /// A freshly constructed mob: forty ticks of immunity, no collision (`:56`,
    /// `:66`).
    pub const fn new() -> Pushing {
        Pushing {
            immunity: SPAWN_INVULNERABLE_TICKS.value as i32,
            collisions: 0,
        }
    }

    /// The base's immunity as `push` reads it.
    pub const fn immunity(&self) -> i32 {
        self.immunity
    }

    /// The collision counter as `push` leaves it.
    pub const fn collisions(&self) -> i32 {
        self.collisions
    }

    /// Whether `push` returns before doing anything (`:135-138`).
    ///
    /// `true` on every tick of every MineColonies mob in Java, because nothing
    /// decrements this field. Named so a reader need not rediscover it.
    pub const fn refuses_push(&self) -> bool {
        self.immunity > 0
    }

    /// `pushEntities`' gate (`:122-130`): over the threshold, the mob pushes nothing.
    pub const fn pushes_entities(&self) -> bool {
        self.collisions <= COLL_THRESHOLD.value as i32
    }

    /// The base's own `aiStep` decrement (`:268-271`), once per tick.
    pub fn tick(&mut self) {
        if self.collisions > 0 {
            self.collisions -= 1;
        }
    }

    /// `push(Entity)` (`:132-151`): whether this push moves the other entity.
    ///
    /// Java's three steps in order: the spawn immunity refuses (`:135-138`), the
    /// counter gains [`PUSH_COLLISION_STEP`] and refuses past [`COLL_THRESHOLD`]
    /// (`:140-148`), and a counter past [`PUSH_COLLISION_RESET`] goes back to zero
    /// *before* refusing — so the mob pushes again a moment later instead of staying
    /// stuck above the threshold forever.
    pub fn push(&mut self) -> bool {
        if self.immunity > 0 {
            return false;
        }
        self.collisions += PUSH_COLLISION_STEP.value as i32;
        if self.collisions > COLL_THRESHOLD.value as i32 {
            if self.collisions > PUSH_COLLISION_RESET.value as i32 {
                self.collisions = 0;
            }
            return false;
        }
        true
    }
}

impl Default for Pushing {
    fn default() -> Self {
        Pushing::new()
    }
}

// ---------------------------------------------------------------------------
// 3. One tick's output, in Java's order
// ---------------------------------------------------------------------------

/// What one tick of `Raider.aiStep` (`:266-350`) decided, in the order Java decides
/// it.
///
/// A struct rather than a list because every field is one line of Java and the order
/// is fixed: `stamped` (`:302-305`), `chunk_changed` (`:307-309`), `pass_through`
/// (`:310-313`), `despawned` (`:316-321`, which returns), `registered`/`discarded`
/// (`:323-326`), `aura` (`:328-343`), `ai_stepped` (`:346-349`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tick {
    /// `:275-282` — the raider's immunity is spent and the entity's invulnerable flag
    /// is cleared. `true` on **every** tick from the fortieth on, because Java's
    /// `else` branch runs every time, not once.
    pub invulnerable_cleared: bool,
    /// `:302-305` — `worldTimeAtSpawn` was zero and has just been written.
    pub stamped: bool,
    /// `:307-309` — the entity is in a new chunk and `lastChunkPos` moved.
    pub chunk_changed: bool,
    /// `:310-313` — the 1-in-20 roll passed and `onEnterChunk` ran. What it does with
    /// the owning colony is [`Life::pass_through_target`]'s answer.
    pub pass_through: bool,
    /// `:316-321` — `die(despawn)` then `remove(DISCARDED)`, and Java returns: no
    /// registration, no aura and no `super.aiStep()` this tick.
    pub despawned: bool,
    /// `:411` accepted the raider. The caller owes Java's `:410`
    /// (`setMobAttributes`) — see [`Life::register`].
    pub registered: bool,
    /// `:404-409` — `registerWithColony` removed the raider instead of registering
    /// it. The caller discards the entity.
    pub discarded: bool,
    /// `:335-341` — the chief's aura fires this tick: the caller enumerates the
    /// raiders in [`aura_box`] and gives each one [`speed_effect`].
    pub aura: bool,
    /// `:346-349` — `super.aiStep()` ran, so the base class's tick and the engine's
    /// own did.
    pub ai_stepped: bool,
}

/// Everything one tick reads that the port cannot read for itself.
///
/// The draws and the engine's facts are inputs because a rule that reads the world
/// cannot be tested without one: `period` is Java's `random.nextInt(EVERY_X_TICKS) +
/// 1` (`:300`), `pass_through_roll` its `random.nextInt(COLONY_SET_RAIDED_CHANCE)`
/// (`:310`), `now` the game time (`:221`, `:304`), `tick_count` the engine's own
/// counter (`Monster:279`), and `alive` the guard of `:268`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TickInput {
    /// `this.isAlive()` (`:268`). A dead raider's tick does nothing at all.
    pub alive: bool,
    /// `level().getGameTime()` (`:221`, `:304`).
    pub now: i64,
    /// `this.tickCount`, the engine's counter (`Monster:279`).
    pub tick_count: i32,
    /// `this.blockPosition()` (`Monster:262`), `None` when the handle does not
    /// resolve. Read only while `spawnPos` is still null.
    pub block_position: Option<[i32; 3]>,
    /// `this.chunkPosition()` (`:307`).
    pub chunk: [i32; 2],
    /// `random.nextInt(EVERY_X_TICKS) + 1` (`:300`): 1 to 20, drawn every tick.
    pub period: i32,
    /// `random.nextInt(COLONY_SET_RAIDED_CHANCE)` (`:310`): 0 to 19, drawn only when
    /// the chunk changed.
    pub pass_through_roll: i32,
    /// `!getMainHandItem().isEmpty() && getMainHandItem().getItem() instanceof
    /// IChiefSwordItem` (`:332`) — the two halves of one question.
    pub chief_sword: bool,
}

// ---------------------------------------------------------------------------
// 4. The book's answers, named
// ---------------------------------------------------------------------------

/// Why `registerWithColony` refuses a raider (`:404-409`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this module's own refusal set, closed on purpose
pub enum Unregistered {
    /// `colony == null` (`:405`) — in the port, a saved colony id of 0.
    NoColony,
    /// `eventID == 0` (`:405`).
    NoEvent,
    /// `dead` (`:405`).
    Dead,
}

impl Unregistered {
    /// The refusal's name, for a log line or a test.
    pub const fn name(self) -> &'static str {
        match self {
            Unregistered::NoColony => "no_colony",
            Unregistered::NoEvent => "no_event",
            Unregistered::Dead => "dead",
        }
    }
}

/// What [`Life::register`] did, i.e. what `registerWithColony` (`:403-413`) did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three exits of Java's registerWithColony, plus the guard Java keeps
pub enum Registration {
    /// `:411-412` — `registerEntity` took it and `isRegistered` is now true.
    Registered,
    /// `:405-409` — Java removed the raider instead of registering it.
    Discarded(Unregistered),
    /// `:411` → `EventManager.java:109` — the event refused and Java removed it.
    Refused,
    /// Java cannot reach this: `:323` calls the method only when `!isRegistered`.
    /// Named so a double registration is an answer, not a second book write.
    AlreadyRegistered,
}

/// What [`Life::remove`] told the colony (`:380-388`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two guards of Java's remove, its one write, plus the once-only guard
pub enum Removal {
    /// `colony == null` (`:383`): nothing is unregistered.
    NoColony,
    /// `eventID > 0` is false (`:383`): nothing is unregistered.
    NoEvent,
    /// `unregisterEntity(this, eventID)` ran; `reached` is `EventBook`'s answer to
    /// whether an event of that id takes entities (Java ignores it — `:385`).
    Unregistered {
        /// The event id Java passed.
        event_id: i32,
        /// Whether the book found it.
        reached: bool,
    },
    /// A second `remove` on the same raider. The engine calls it once in Java; the
    /// port answers instead of writing the book twice.
    AlreadyRemoved,
}

/// What [`Life::die`] told the colony (`:415-423`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: Java's one guard, its one write, plus the once-only guard
pub enum Death {
    /// `getColony() == null` (`:419`): `onEntityDeath` is not called.
    NoColony,
    /// `onEntityDeath(this, eventID)` ran; `reached` is `EventBook`'s answer.
    Notified {
        /// The event id Java passed.
        event_id: i32,
        /// Whether the book found it.
        reached: bool,
    },
    /// A second `die` on the same raider. Java's `isDeadOrDying` is what prevents it
    /// there; the port names it, because a raid's raider count depends on it.
    AlreadyNotified,
}

// ---------------------------------------------------------------------------
// 5. One raider's life
// ---------------------------------------------------------------------------

/// One raider's volatile state: the attachment it carries, plus the seven fields Java
/// keeps beside it without saving them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Life {
    /// The saved facts (`super::state::Raider`) — Java's `colony`, `eventID`,
    /// `worldTimeAtSpawn` and `difficulty`, plus the port's colony anchor in place
    /// of `IColonyManager.getColonyByWorld`. **Not `spawnPos`**: Java saves it
    /// (`Monster:333-337`) and the port does not — it is [`Life::spawn_pos`] below,
    /// volatile, because its only Java reader is the camp's walk box
    /// (`camp/aitasks/CampWalkAI.java:50`).
    saved: Raider,
    /// `Raider.invulTime` (`:114`), the raider's own field: the one `aiStep`
    /// decrements (`:275-278`). Distinct from [`Pushing`]'s, as in Java.
    invul_time: i32,
    /// `envDmgCooldown` and `tempEnvDamageImmunity` (`:119`, `:124`), which
    /// `super::damage` reads and the tick counts down.
    environment: damage::Environment,
    /// The base class's `Monster.invulTime` and `Monster.collisionCounter`
    /// (`:56`, `:66`).
    push: Pushing,
    /// `currentTick` (`:99`): the raider's slow clock, `0` until the first tick.
    current_tick: i32,
    /// `chiefSpeedCooldown` (`:89`), initialised to **0** — which is why the aura
    /// fires on the first cadence tick and not on the 120th (see
    /// [`Life::chief_countdown`]).
    chief_speed_cooldown: i32,
    /// `lastChunkPos` (`:139`), null until the first cadence tick.
    last_chunk: Option<[i32; 2]>,
    /// `isRegistered` (`:109`), never saved (`:224-231` does not write it).
    registered: bool,
    /// `spawnPos` (`Monster:86`), captured by the base's `aiStep` (`:262-265`).
    ///
    /// **Java also saves it** (`Monster:333-337` writes `TAG_SPAWN_POS`,
    /// `NbtTagConstants.java:124`, read `:343-346`) and the port does not: this
    /// field is volatile, so a reloaded
    /// raider captures its position again on the next tick instead of resuming the
    /// saved one. Invisible for the 18 raid types — nothing reads their
    /// `spawnPos` — and a real difference for a camp raider, whose only reader is
    /// `camp/aitasks/CampWalkAI.java:50`. That is a T8 rule; `RAPPORT_AUDIT.md` §5
    /// records it rather than adding a key here.
    spawn_pos: Option<[i32; 3]>,
    /// Not a Java field: Java relies on `isDeadOrDying` so `die` runs once. The port
    /// keeps the answer so [`Death::AlreadyNotified`] is observable.
    died: bool,
    /// Not a Java field either: the engine calls `remove` once there, and the port
    /// answers a second call instead of writing the book twice.
    removed: bool,
}

impl Life {
    /// A raider as [`super::spawn::spawn_raiders`] leaves it: forty ticks of
    /// invulnerability (`:114`, `:166`), temporary environmental immunity (`:124`),
    /// no cooldown (`:119`), a chief countdown at zero (`:89`), not registered
    /// (`:109`) and never stamped (`state.rs`).
    pub const fn new(saved: Raider) -> Life {
        Life {
            saved,
            invul_time: SPAWN_INVULNERABLE_TICKS.value as i32,
            environment: damage::Environment::new(),
            push: Pushing::new(),
            current_tick: 0,
            chief_speed_cooldown: 0,
            last_chunk: None,
            registered: false,
            spawn_pos: None,
            died: false,
            removed: false,
        }
    }

    /// The five saved facts as the attachment holds them now. The caller writes them
    /// back with `state::RAIDER.set(...)` whenever they moved — the stamp
    /// (`:302-305`) is the one that does.
    pub const fn saved(&self) -> Raider {
        self.saved
    }

    /// `isRegistered` (`:109`).
    pub const fn is_registered(&self) -> bool {
        self.registered
    }

    /// `spawnPos` (`Monster:86`, `:397-400`).
    pub const fn spawn_pos(&self) -> Option<[i32; 3]> {
        self.spawn_pos
    }

    /// The raider's own invulnerability countdown (`:114`).
    pub const fn invul_time(&self) -> i32 {
        self.invul_time
    }

    /// The push bookkeeping, for a caller that wants [`Pushing::refuses_push`].
    pub const fn push(&self) -> &Pushing {
        &self.push
    }

    /// The environmental damage state `super::damage::hurt` reads and writes.
    pub const fn environment(&self) -> &damage::Environment {
        &self.environment
    }

    /// The same, mutably, for the damage round.
    pub fn environment_mut(&mut self) -> &mut damage::Environment {
        &mut self.environment
    }

    /// `setTempEnvDamageImmunity` (`:520-523`). `RaiderWalkAI` clears it when the raid
    /// reaches `PROGRESSING` (`core/entity/mobs/aitasks/RaiderWalkAI.java:74`), which
    /// is T6's call and not this file's.
    pub fn set_temp_env_immunity(&mut self, immunity: bool) {
        self.environment.set_temp_immunity(immunity);
    }

    // -- the two rules that outlive the tick ---------------------------------

    /// `shouldDespawn` (`:219-222`):
    /// `worldTimeAtSpawn != 0 && now - worldTimeAtSpawn >= TICKS_TO_DESPAWN`.
    ///
    /// The first half is what makes an unstamped raider immortal: `0` means "the
    /// clock has not started", not "spawned at time zero".
    pub fn should_despawn(&self, now: i64) -> bool {
        self.saved.is_stamped() && now - self.saved.spawn_time() >= TICKS_TO_DESPAWN.value
    }

    /// `removeWhenFarAway` (`:202-205`): `shouldDespawn() || (level() != null &&
    /// level().isAreaLoaded(blockPosition(), 3) && getColony() == null)`.
    ///
    /// `area_loaded` is the caller's answer for `isAreaLoaded(blockPosition(), 3)`:
    /// `LevelRef::is_loaded` takes one position, so the caller tests the four corners
    /// of [`loaded_corners`]. `getColony() == null` is the port's saved colony id of
    /// 0, exactly as `state::Discard` reads it.
    ///
    /// **In game this is unreachable, and Java says so by omission**: both
    /// constructors call `setPersistenceRequired()` (`:97`, `:162`), and vanilla's
    /// `Mob.checkDespawn` asks `removeWhenFarAway` only for a mob whose persistence is
    /// **not** required — `a verifier`, the vanilla source is not in this container.
    /// What the port uses is the [`Life::should_despawn`] half, which the tick calls
    /// (`:316`).
    pub fn remove_when_far_away(&self, now: i64, area_loaded: bool) -> bool {
        self.should_despawn(now) || (area_loaded && self.saved.colony_id() == 0)
    }

    /// `onEnterChunk`'s decision (`:356-365`): the colony an entering raider must
    /// mark as "passed through", or `None`.
    ///
    /// Java reads the chunk's owning colony (`ColonyUtils.getOwningColony`, `:359`)
    /// and marks **another** colony's raider manager
    /// (`tempColony.getRaiderManager().setPassThroughRaid()`, `:363`). The port has
    /// no claim map (`src/wiring.rs:32-37`), so the owning id is the caller's input,
    /// and `setPassThroughRaid` is `crate::manager_03::raid::Manager::set_pass_through`
    /// (`:863-867`), which the caller owns. `MANQUANT.md` M-15.
    pub fn pass_through_target(&self, owning_colony: Option<i32>) -> Option<i32> {
        match owning_colony {
            Some(id) if id != NO_COLONY_ID && id != self.saved.colony_id() => Some(id),
            _ => None,
        }
    }

    // -- the tick -----------------------------------------------------------

    /// One tick of `AbstractEntityMinecoloniesRaider.aiStep` (`:266-350`).
    ///
    /// Java's order and every branch of it: the `isAlive` guard returns (`:268-271`);
    /// the raider's own immunity spends itself and clears the entity flag
    /// (`:275-282`); the environmental cooldown counts down (`:289-292`); the slow
    /// clock reaches its `nextInt(20)+1` period (`:300`) and then, in this order,
    /// stamps the spawn (`:302-305`), notices a chunk change and rolls the
    /// pass-through (`:307-314`), despawns or not (`:316-321`), registers or not
    /// (`:323-326`) and counts the chief's aura down (`:328-343`); finally
    /// `super.aiStep()` runs **only** when the raider is registered (`:346-349`).
    ///
    /// The client branch (`:294-298`) is not modelled: this mod's tick is server-side
    /// and that branch reads nothing and decides nothing.
    pub fn tick(&mut self, book: &EventBook, input: &TickInput) -> Tick {
        let mut tick = Tick::default();
        // `:268-271` — `if (!this.isAlive()) return;`
        if !input.alive {
            return tick;
        }
        // `:275-282` — the raider's own counter, then the entity's flag.
        if self.invul_time > 0 {
            self.invul_time -= 1;
        } else {
            tick.invulnerable_cleared = true;
        }
        // `:289-292` — `if (envDmgCooldown > 0) envDmgCooldown--;`
        self.environment.tick();
        // `:300` — `if (++currentTick % (random.nextInt(EVERY_X_TICKS) + 1) == 0)`.
        // `max(1)` because Java's draw is 1..=20 and a zero period would divide by
        // zero; the value is the caller's draw (see [`TickInput::period`]).
        self.current_tick += 1;
        let period = input.period.max(1);
        if self.current_tick % period == 0 {
            // `:302-305` — the stamp, once.
            tick.stamped = self.saved.stamp(input.now);
            // `:307-314` — a new chunk, then the 1-in-20 roll.
            if self.last_chunk != Some(input.chunk) {
                self.last_chunk = Some(input.chunk);
                tick.chunk_changed = true;
                // `:310` — `random.nextInt(COLONY_SET_RAIDED_CHANCE) <= 0`.
                tick.pass_through = input.pass_through_roll <= 0;
            }
            // `:316-321` — `die(despawn)` then `remove(DISCARDED)`, then `return`.
            if self.should_despawn(input.now) {
                tick.despawned = true;
                self.die(book);
                self.remove(book);
                return tick;
            }
            // `:323-326` — register once.
            if !self.registered {
                match self.register(book) {
                    Registration::Registered => tick.registered = true,
                    Registration::Refused => {
                        // `:412` runs in both branches, so `isRegistered` is true even
                        // though `registerEntity` removed the entity: the caller still
                        // owes `:410`, and it must discard the entity.
                        tick.registered = true;
                        tick.discarded = true;
                        self.remove(book);
                    }
                    Registration::Discarded(_) => {
                        tick.discarded = true;
                        // `:407`: Java removes the entity, and the removal unregisters
                        // it (`:383`).
                        self.remove(book);
                    }
                    // Unreachable: the guard above is `!self.registered`.
                    Registration::AlreadyRegistered => {}
                }
            }
            // `:328-343` — the chief's aura, every TIME_TO_COUNTDOWN cadence ticks
            // and on the first one.
            if self.chief_countdown() && input.chief_sword && self.aura_threshold() {
                tick.aura = true;
            }
        }
        // `:346-349` — `if (isRegistered) super.aiStep();`
        if self.registered {
            self.monster_tick(input);
            tick.ai_stepped = true;
        }
        tick
    }

    /// One tick of `AbstractEntityMinecoloniesMonster.aiStep` (`:254-285`), which is
    /// the **whole** tick of a camp raider: nothing overrides `aiStep` there.
    ///
    /// Java's order: nothing on a dead mob (`:257-260`); `spawnPos` captured once
    /// (`:262-265`); the collision counter down (`:268-271`); the AI machine ticked
    /// every [`ENTITY_AI_TICKRATE`] (`:279-282`, whose test is [`ai_tick_due`]); the
    /// engine's own `super.aiStep()` (`:284`). `updateSwingTime` (`:267`) is
    /// presentation and is not ported.
    ///
    /// The caller of a **raid** raider reaches this through [`Life::tick`], and Java
    /// then calls it only when the raider is registered — so a raider that no event
    /// took never captures its `spawnPos`, which is the camp walk box
    /// (`CampWalkAI.java:40`).
    pub fn monster_tick(&mut self, input: &TickInput) {
        if !input.alive {
            return;
        }
        // `:262-265` — `if (spawnPos == null && blockPosition() != BlockPos.ZERO)`.
        if self.spawn_pos.is_none() {
            if let Some(pos) = input.block_position {
                if pos != [0, 0, 0] {
                    self.spawn_pos = Some(pos);
                }
            }
        }
        // `:268-271`
        self.push.tick();
    }

    /// Whether the base class's AI machine ticks this tick (`:279-282`):
    /// `tickCount % ENTITY_AI_TICKRATE == 0`.
    pub const fn ai_tick_due(&self, tick_count: i32) -> bool {
        ai_tick_due(tick_count)
    }

    /// The chief's countdown (`:328-330`): `--chiefSpeedCooldown <= 0`, then
    /// `chiefSpeedCooldown = TIME_TO_COUNTDOWN`.
    ///
    /// `true` on the tick that fires. **The field starts at 0** (`:89`), so the first
    /// cadence tick fires: "one aura every 120 ticks", not "the first at 120". The
    /// countdown only moves on cadence ticks, which is why three ticks in a row never
    /// reach it.
    fn chief_countdown(&mut self) -> bool {
        if self.chief_speed_cooldown > 0 {
            self.chief_speed_cooldown -= 1;
        }
        if self.chief_speed_cooldown <= 0 {
            self.chief_speed_cooldown = TIME_TO_COUNTDOWN.value as i32;
            return true;
        }
        false
    }

    /// `difficulty > CHIEF_SWORD_SPEED_DIFFICULTY` (`:333`), the second half of the
    /// aura's condition. Strictly greater: at 2.0 the aura does not fire.
    fn aura_threshold(&self) -> bool {
        self.saved.difficulty() > CHIEF_SWORD_SPEED_DIFFICULTY.value
    }

    // -- the three lines the colony keeps ----------------------------------

    /// `registerWithColony` (`:403-413`), without its `setMobAttributes` call.
    ///
    /// Java's order is `setMobAttributes` (`:410`) **then** `registerEntity`
    /// (`:411`). The port splits the two because the attributes need the colony's
    /// raid level and difficulty, which the port cannot read from an id (M-1): the
    /// caller writes them when [`Tick::registered`] is `true`, and this function
    /// writes the book. **Divergence, measured**: a reloaded raider keeps the
    /// attribute values the engine restored from its own save instead of having them
    /// recomputed — equal to Java's unless the colony's raid level changed while the
    /// raider was unloaded (`MANQUANT.md` M-14).
    pub fn register(&mut self, book: &EventBook) -> Registration {
        if self.registered {
            return Registration::AlreadyRegistered;
        }
        // `:405` — `if (colony == null || eventID == 0 || dead)`.
        if self.saved.colony_id() == 0 {
            return Registration::Discarded(Unregistered::NoColony);
        }
        if self.saved.event_id() == 0 {
            return Registration::Discarded(Unregistered::NoEvent);
        }
        // Java's third term is `dead` (`:405`). The port folds its own "already gone"
        // into it: a raider that `die` or `remove` answered is not alive in the sense
        // vanilla's `isAlive()` gives (`!isRemoved()`), and registering it would put a
        // corpse back in a raid's count.
        if self.is_gone() {
            return Registration::Discarded(Unregistered::Dead);
        }
        // `:411` — `colony.getEventManager().registerEntity(this, eventID)`.
        match book.register_entity(self.saved.event_id()) {
            Route::Registered => {
                // `:412` — `isRegistered = true;`
                self.registered = true;
                Registration::Registered
            }
            Route::Discarded => {
                // **Java's own quirk, kept**: `isRegistered = true` (`:412`) runs
                // whatever `registerEntity` answered, and that method removed the
                // entity itself (`EventManager.java:107-110`). So a refused raider is
                // marked registered *and* gone, and the tick still runs `super.aiStep()`
                // on it once (`:346-349`).
                self.registered = true;
                Registration::Refused
            }
        }
    }

    /// The book half of `die` (`:415-423`): `super.die(cause)` is the engine's, this
    /// is the notification after it.
    ///
    /// `if (!level().isClientSide && getColony() != null) onEntityDeath(this,
    /// eventID)`. Java guards on the **colony**, not on `eventID > 0` as `remove`
    /// does (`:383`), so a raider with a colony and no event does reach this call.
    /// `EventBook::entity_died` (`manager_05/events.rs:377`) is `onEntityDeath`.
    pub fn die(&mut self, book: &EventBook) -> Death {
        if self.died {
            return Death::AlreadyNotified;
        }
        self.died = true;
        if self.saved.colony_id() == 0 {
            return Death::NoColony;
        }
        let event_id = self.saved.event_id();
        Death::Notified {
            event_id,
            reached: book.entity_died(event_id),
        }
    }

    /// The book half of `remove` (`:380-388`): `unregisterEntity`, guarded by the
    /// colony **and** by a positive event id.
    pub fn remove(&mut self, book: &EventBook) -> Removal {
        if self.removed {
            return Removal::AlreadyRemoved;
        }
        self.removed = true;
        if self.saved.colony_id() == 0 {
            return Removal::NoColony;
        }
        let event_id = self.saved.event_id();
        if event_id <= 0 {
            return Removal::NoEvent;
        }
        Removal::Unregistered {
            event_id,
            reached: book.unregister_entity(event_id),
        }
    }

    /// Whether this raider is gone: `die` or `remove` already answered.
    pub const fn is_gone(&self) -> bool {
        self.died || self.removed
    }

    /// The verdict of reading this raider back from a save — `state::Raider::reload`,
    /// re-exposed because Java reads it in `readAdditionalSaveData` (`:257-260`).
    pub const fn reload(&self) -> state::Reload {
        self.saved.reload()
    }
}

/// `tickCount % ENTITY_AI_TICKRATE == 0` (`Monster:279`), the AI machine's period.
/// Tick 0 counts, because Java's `%` answers 0 there.
pub const fn ai_tick_due(tick_count: i32) -> bool {
    tick_count % (ENTITY_AI_TICKRATE.value as i32) == 0
}

/// The four block positions whose chunks `Level.isAreaLoaded(pos, 3)` covers: the two
/// extremes on each horizontal axis.
///
/// Java asks one question and the port's read takes a position
/// (`LevelRef::is_loaded`, `host/levels.rs:347`), so the caller asks at the corners
/// and combines with `&&`. A range of 3 spans at most two chunks per axis, which is
/// why four corners are enough and nine would be wasted reads.
pub fn loaded_corners(pos: [i32; 3]) -> [[i32; 3]; 4] {
    let r = AREA_LOADED_RANGE.value as i32;
    [
        [pos[0] - r, pos[1], pos[2] - r],
        [pos[0] - r, pos[1], pos[2] + r],
        [pos[0] + r, pos[1], pos[2] - r],
        [pos[0] + r, pos[1], pos[2] + r],
    ]
}

/// `entity.getBoundingBox().expandTowards(7, 3, 7)`
/// (`api/entity/mobs/RaiderMobUtils.java:214-217`): the box the chief's aura looks in.
///
/// `expandTowards` grows the **maximum** corner only, which is vanilla's
/// `AABB.expandTowards`; a caller that centred the box would reach seven blocks
/// behind the chief that Java does not.
pub fn aura_box(bounds: [[f64; 3]; 2]) -> [[f64; 3]; 2] {
    let [min, max] = bounds;
    [
        min,
        [
            max[0] + AURA_EXPAND[0].value as f64,
            max[1] + AURA_EXPAND[1].value as f64,
            max[2] + AURA_EXPAND[2].value as f64,
        ],
    ]
}

/// The effect the chief's aura gives (`:339`): `new MobEffectInstance(
/// MobEffects.MOVEMENT_SPEED, SPEED_EFFECT_DURATION, SPEED_EFFECT_MULTIPLIER)` — 60
/// ticks of Speed II, ambient off and both visual flags on, which is vanilla's
/// three-argument constructor.
///
/// The caller still filters its recipients: Java skips a raider that already
/// `hasEffect(MobEffects.MOVEMENT_SPEED)` (`:337`), which is `LivingRef::
/// potion_affected` (`host/living.rs:44`) and a host read, so it stays out of a pure
/// function.
///
/// `None` when the host does not resolve `minecraft:speed`
/// (`KeysHost::effect_key`, `host/keys.rs:28`): a registry missing a vanilla effect
/// is not a raid's problem, and the chief simply gives nothing.
pub fn speed_effect(host: &dyn Host) -> Option<ActiveEffect> {
    let id = host.effect_key("minecraft:speed")?;
    Some(ActiveEffect::new(
        id,
        SPEED_EFFECT_DURATION.value as i32,
        SPEED_EFFECT_MULTIPLIER.value as i32,
        false,
        true,
        true,
    ))
}

/// `changeDimension` (`Monster:229-234`, overridden again at `Raider:236-241`):
/// **`null`**, for both classes, which vanilla reads as "this entity does not travel".
///
/// The port's counterpart is the `entity_travel_to_dimension` hook, `cancel`
/// (`crates/horizon-mod-vocab/src/hooks/entity_travel_to_dimension.rs:4-12`:
/// "Set `cancel` to keep it where it is"). The listener is a pure predicate over the
/// travelling entity's type: an entity whose kind is one of the 36 rows of
/// [`super::types`] stays where it is, everything else continues.
///
/// **Two reads, both host-facing and both named.** `EntityRef::kind`
/// (`host/entities.rs:156-160`) gives the type key and `EntityTypeKey::id`
/// (`host/keys.rs:107-109`) its name; the second one `expect`s a game host, so this
/// listener panics on a host-less backend — the fake host of the tests cannot call it,
/// which is recorded in `MANQUANT.md` M-18.
pub fn travel(host: &mut dyn ServerHost, event: &mut EntityTravelToDimensionEvent<'_>) -> Flow {
    if !is_raider(&*host, event.entity) {
        return Flow::Continue;
    }
    Flow::Cancel
}

/// Whether this entity's kind is one of the 36 rows — the predicate
/// `instanceof AbstractEntityMinecoloniesMonster/Raider` becomes once the port has no
/// classes.
///
/// An unparseable or unresolvable kind is **not** a raider: the listener's job is to
/// keep this mod's own mobs at home, and a kind nobody can name is not one of them.
fn is_raider(host: &dyn Host, entity: EntityRef) -> bool {
    let Some(key) = entity.kind(host) else {
        return false;
    };
    let Ok(id) = Identifier::parse(&key.id(host)) else {
        return false;
    };
    super::types::from_identifier(&id).is_some()
}

// ---------------------------------------------------------------------------
// 6. Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manager_05::Event;

    /// A colony of id 7 whose raid event 12 is a barbarian raid: the one event these
    /// tests' book knows.
    fn book() -> EventBook {
        let mut book = EventBook::new();
        book.add_event(Event::new(12, "barbarian_raid"))
            .expect("an id of 12 is storable");
        book
    }

    /// A still raider in one chunk, with a period of 1 so every tick is a cadence
    /// tick: the shape a test reads best.
    fn input(now: i64) -> TickInput {
        TickInput {
            alive: true,
            now,
            tick_count: 0,
            block_position: Some([10, 64, 20]),
            chunk: [0, 1],
            period: 1,
            pass_through_roll: 7,
            chief_sword: false,
        }
    }

    fn raider() -> Life {
        Life::new(Raider::spawned(7, [3, 12, -4], 12, 1.5))
    }

    /// A raider at **difficulty 2.5**, the threshold the chief's aura tests need:
    /// `:333` is `difficulty > CHIEF_SWORD_SPEED_DIFFICULTY`, and that constant is
    /// `2.0` (`core/colony/events/raid/RaiderConstants.java:27`). [`raider`]'s 1.5 is
    /// under it, so a test that wants the aura must ask for this one.
    fn chief() -> Life {
        Life::new(Raider::spawned(7, [3, 12, -4], 12, 2.5))
    }

    // -- the cadence (Raider:300, :328-330) ---------------------------------

    #[test]
    fn three_ticks_do_not_reach_the_aura() {
        // `:300` gates `:328`: `if (++currentTick % (random.nextInt(EVERY_X_TICKS) + 1)
        // == 0)`. **The cadence's clock is `currentTick`, a count of ticks** — not the
        // level clock — and `++` is evaluated on every tick, so nineteen ticks are
        // consumed before the twentieth is a cadence tick. A test that jumps `now`
        // forward without ticking advances nothing: that is what the first version of
        // this test got wrong.
        //
        // Both halves below run on a raider at difficulty 2.5: `:333` requires
        // `difficulty > CHIEF_SWORD_SPEED_DIFFICULTY`, and that constant is 2.0
        // (`RaiderConstants.java:27`), so `raider()`'s 1.5 would answer nothing even
        // with the sword in hand.
        let book = book();
        let mut life = chief();
        let mut tick = input(0);
        tick.period = 20;
        tick.chief_sword = true;
        for i in 1..=3 {
            tick.now = 100 + i;
            let rolled = life.tick(&book, &tick);
            assert!(!rolled.aura, "tick {i} is not a cadence tick");
            assert!(!rolled.stamped, "the stamp waits for the cadence too (`:302`)");
        }
        // Ticks 4 to 19: still not cadence ticks, and the clock moving is not the
        // counter moving.
        for i in 4..20 {
            tick.now = 100 + i;
            assert!(!life.tick(&book, &tick).aura, "tick {i} is not a cadence tick either");
        }
        // The twentieth tick is the first cadence tick, and the aura fires **there**:
        // `chiefSpeedCooldown` starts at 0 (`:89`) and `--0 <= 0` is true (`:328`), so
        // the 120 (`RaiderConstants.java:28`) is the *interval between* fires, not the
        // delay before the first.
        tick.now = 120;
        assert!(life.tick(&book, &tick).aura, "the first cadence tick fires");
    }

    #[test]
    fn the_aura_fires_once_every_one_hundred_and_twenty_cadence_ticks() {
        // `:328-330` — `--chiefSpeedCooldown <= 0` then
        // `chiefSpeedCooldown = TIME_TO_COUNTDOWN` (120, `RaiderConstants.java:28`).
        // Every tick is fed to the raider, cadence or not, because that is the only
        // thing that moves `currentTick` (`:300`). Over 2 420 ticks at a period of 20
        // there are 121 cadence ticks: the first at tick 20, the next 120 cadences
        // later at tick 2 420.
        let book = book();
        let mut life = chief();
        let mut tick = input(0);
        tick.period = 20;
        tick.chief_sword = true;
        let mut fired = Vec::new();
        for i in 1..=2_420 {
            tick.now = i;
            if life.tick(&book, &tick).aura {
                fired.push(i);
            }
        }
        assert_eq!(fired, vec![20, 2_420], "tick 20, then 120 cadence ticks later");
        assert_eq!(TIME_TO_COUNTDOWN.value, 120);
    }

    #[test]
    fn the_aura_needs_a_chief_sword_and_a_difficulty_above_two() {
        // `:332-333` — `!getMainHandItem().isEmpty() && getMainHandItem().getItem()
        // instanceof IChiefSwordItem && difficulty > CHIEF_SWORD_SPEED_DIFFICULTY`.
        // A period of 1 makes the first tick a cadence tick. Each case gets a fresh
        // raider, because the countdown resets whether or not the sword is there:
        // `:330` comes before the sword test of `:332`.
        let book = book();
        let with_sword = TickInput {
            chief_sword: true,
            ..input(0)
        };
        let no_sword = input(0);
        assert!(!no_sword.chief_sword);

        let mut unarmed = Life::new(Raider::spawned(7, [0, 64, 0], 12, 2.5));
        assert!(!unarmed.tick(&book, &no_sword).aura, "no sword, no aura");

        let mut armed = Life::new(Raider::spawned(7, [0, 64, 0], 12, 2.5));
        assert!(armed.tick(&book, &with_sword).aura, "2.5 is above 2.0");

        // Strictly above: at exactly 2.0 the comparison fails.
        let mut weak = Life::new(Raider::spawned(7, [0, 64, 0], 12, 2.0));
        assert!(!weak.tick(&book, &with_sword).aura, "2.0 is not above 2.0");
        assert_eq!(CHIEF_SWORD_SPEED_DIFFICULTY.value, 2.0);
    }

    #[test]
    fn the_aura_reaches_only_forward_from_the_chief() {
        // `RaiderMobUtils.java:214-217` — `expandTowards` grows the maximum corner.
        let grown = aura_box([[10.0, 64.0, 10.0], [10.6, 65.8, 10.6]]);
        assert_eq!(grown[0], [10.0, 64.0, 10.0], "the minimum corner does not move");
        assert_eq!(grown[1][0], 17.6, "seven blocks along x");
        assert_eq!(grown[1][1], 68.8, "three blocks up");
        assert_eq!(grown[1][2], 17.6, "seven blocks along z");
        assert_eq!(AURA_EXPAND[0].value, 7);
        assert_eq!(AURA_EXPAND[1].value, 3);
    }

    // -- the spawn invulnerability (Raider:114, :275-282) -------------------

    #[test]
    fn the_immunity_lasts_forty_ticks_then_clears_the_flag_every_tick() {
        // `:275-282` — `if (invulTime > 0) invulTime--; else setInvulnerable(false);`
        let book = book();
        let mut life = raider();
        let tick = input(0);
        for i in 0..40 {
            assert!(
                !life.tick(&book, &tick).invulnerable_cleared,
                "tick {i} still has immunity"
            );
        }
        assert_eq!(life.invul_time(), 0);
        for _ in 0..3 {
            assert!(
                life.tick(&book, &tick).invulnerable_cleared,
                "the else branch runs every tick, not once"
            );
        }
        assert_eq!(life.invul_time(), 0, "the countdown stops at zero");
        assert_eq!(SPAWN_INVULNERABLE_TICKS.value, 40);
    }

    #[test]
    fn a_dead_raider_ticks_nothing_at_all() {
        // `:268-271`
        let book = book();
        let mut life = raider();
        let mut tick = input(5);
        tick.alive = false;
        tick.chief_sword = true;
        assert_eq!(life.tick(&book, &tick), Tick::default());
        assert_eq!(life.invul_time(), 40, "no tick, no decrement");
        assert!(!life.saved().is_stamped(), "no tick, no stamp");
    }

    // -- the stamp, the chunk, the pass-through (Raider:302-314) -----------

    #[test]
    fn the_spawn_is_stamped_on_the_first_cadence_tick_and_never_again() {
        // `:302-305` — `if (worldTimeAtSpawn == 0) worldTimeAtSpawn = getGameTime()`
        let book = book();
        let mut life = raider();
        assert!(!life.saved().is_stamped());
        assert!(life.tick(&book, &input(500)).stamped);
        assert_eq!(life.saved().spawn_time(), 500);
        assert!(!life.tick(&book, &input(900)).stamped);
        assert_eq!(life.saved().spawn_time(), 500);
    }

    #[test]
    fn the_same_chunk_does_not_roll_the_pass_through_but_a_new_one_does() {
        // `:307-314` — the roll only happens on a chunk change, and `nextInt(20) <= 0`
        // is one chance in twenty.
        let book = book();
        let mut life = raider();
        let mut tick = input(0);
        tick.pass_through_roll = 0;
        let first = life.tick(&book, &tick);
        assert!(first.chunk_changed, "the first tick moves lastChunkPos off null");
        assert!(first.pass_through, "roll 0 passes");
        let again = life.tick(&book, &tick);
        assert!(!again.chunk_changed);
        assert!(!again.pass_through, "no chunk change, no roll, no answer");

        tick.chunk = [1, 1];
        tick.pass_through_roll = 1;
        let moved = life.tick(&book, &tick);
        assert!(moved.chunk_changed);
        assert!(!moved.pass_through, "roll 1 of 20 does not pass");
        tick.pass_through_roll = 0;
        tick.chunk = [2, 1];
        assert!(life.tick(&book, &tick).pass_through);
    }

    #[test]
    fn a_pass_through_marks_the_other_colony_and_never_its_own() {
        // `:356-365` — `if (owningColonyId != NO_COLONY_ID && colony.getID() != owning)`.
        let life = raider(); // colony 7
        assert_eq!(life.pass_through_target(Some(9)), Some(9), "another colony");
        assert_eq!(life.pass_through_target(Some(7)), None, "its own colony");
        assert_eq!(life.pass_through_target(Some(NO_COLONY_ID)), None, "unclaimed");
        assert_eq!(life.pass_through_target(None), None, "no claim map");
        assert_eq!(NO_COLONY_ID, 0, "ColonyManagerConstants.java:56");
    }

    // -- the despawn (Raider:219-222, :316-321) ----------------------------

    #[test]
    fn at_thirty_five_thousand_nine_hundred_ninety_nine_ticks_the_raider_lives() {
        // `:221` — `now - worldTimeAtSpawn >= TICKS_TO_DESPAWN` (36 000), and the
        // stamp is what makes the count start.
        let book = book();
        let mut life = raider();
        life.tick(&book, &input(1_000));
        assert!(life.saved().is_stamped());
        assert!(!life.should_despawn(1_000 + 35_999));

        let alive = life.tick(&book, &input(1_000 + 35_999));
        assert!(!alive.despawned, "35 999 ticks is under the limit");
        assert!(life.is_registered(), "and the raider is in its event by then");

        // The 36 000th tick: gone, with the despawn source, and the colony told.
        let dying = life.tick(&book, &input(1_000 + 36_000));
        assert!(dying.despawned);
        assert!(!dying.registered);
        assert!(!dying.aura);
        assert!(!dying.ai_stepped, "`:320` returns before `super.aiStep()`");
        assert!(life.is_gone());
        assert!(life.should_despawn(1_000 + 36_000));
        assert_eq!(TICKS_TO_DESPAWN.value, 36_000);
    }

    #[test]
    fn an_unstamped_raider_never_despawns_however_long_it_stands() {
        // `:221` — `worldTimeAtSpawn != 0` first: 0 means "not started", not "at zero".
        let life = raider();
        assert!(!life.should_despawn(i64::MAX));
        assert!(!life.should_despawn(0));
        // And `removeWhenFarAway` keeps the other half of the rule.
        assert!(!life.remove_when_far_away(0, true), "colony 7 is known: stay");
        let orphan = Life::new(Raider::spawned(0, [0, 0, 0], 12, 1.0));
        assert!(orphan.remove_when_far_away(0, true), "`:204` — no colony, loaded");
        assert!(!orphan.remove_when_far_away(0, false), "`:204` — not loaded");
    }

    // -- the registration (Raider:323-326, :403-413) ----------------------

    #[test]
    fn a_reload_without_an_event_id_removes_the_raider() {
        // `:257-260` through `state::Raider::reload`, and `:323-326` through the tick:
        // the two halves of "a raider that belongs to no event is discarded".
        let book = book();
        let mut life = Life::new(Raider::spawned(7, [0, 64, 0], 0, 1.0));
        assert_eq!(
            life.reload(),
            state::Reload::Discard(state::Discard::NoEvent)
        );
        let rolled = life.tick(&book, &input(10));
        assert!(rolled.discarded, "`:404-409` — registerWithColony removed it");
        assert!(!rolled.registered);
        assert!(
            !rolled.ai_stepped,
            "`:346` — an unregistered raider gets no super.aiStep"
        );
        assert_eq!(
            life.register(&book),
            Registration::Discarded(Unregistered::NoEvent),
            "the event is still 0, and Java tests the event before `dead` (`:405`)"
        );
        assert_eq!(Unregistered::NoEvent.name(), "no_event");
        assert_eq!(Unregistered::NoColony.name(), "no_colony");
        assert_eq!(Unregistered::Dead.name(), "dead");
    }

    #[test]
    fn a_registration_needs_a_colony_then_an_event_then_a_living_raider() {
        // `:405` — the three guards in Java's order: the colony before the event, so
        // a raider with neither answers `no_colony`.
        let book = book();
        assert_eq!(
            Life::new(Raider::spawned(0, [0, 0, 0], 0, 1.0)).register(&book),
            Registration::Discarded(Unregistered::NoColony)
        );
        assert_eq!(
            Life::new(Raider::spawned(7, [0, 0, 0], 0, 1.0)).register(&book),
            Registration::Discarded(Unregistered::NoEvent)
        );
        let mut dead = Life::new(Raider::spawned(7, [0, 0, 0], 12, 1.0));
        assert_eq!(
            dead.die(&book),
            Death::Notified {
                event_id: 12,
                reached: true
            }
        );
        assert_eq!(
            dead.register(&book),
            Registration::Discarded(Unregistered::Dead)
        );
    }

    #[test]
    fn an_event_nobody_stored_refuses_the_registration_and_java_marks_it_registered_anyway() {
        // `:411-412` — `registerEntity(...)` then `isRegistered = true`, **whatever**
        // the book answered, and `EventManager.java:107-110` removed the entity in the
        // other branch. A refused raider is therefore marked registered *and* gone.
        let empty = EventBook::new();
        let mut life = raider();
        assert_eq!(life.register(&empty), Registration::Refused);
        assert!(
            life.is_registered(),
            "`:412` runs after a refusal: Java's own quirk"
        );
        assert_eq!(life.register(&empty), Registration::AlreadyRegistered);
        // A second raider, with the event stored, registers the ordinary way.
        let mut stored = raider();
        assert_eq!(stored.register(&book()), Registration::Registered);
        assert!(stored.is_registered());
        assert_eq!(stored.register(&book()), Registration::AlreadyRegistered);
    }

    // -- the death (Raider:415-423) ---------------------------------------

    #[test]
    fn the_death_tells_the_colony_once_and_only_once() {
        // `:415-423` — `super.die(cause)` then `onEntityDeath(this, eventID)`.
        let book = book();
        let mut life = raider();
        assert_eq!(
            life.die(&book),
            Death::Notified {
                event_id: 12,
                reached: true
            }
        );
        assert_eq!(
            life.die(&book),
            Death::AlreadyNotified,
            "a second die would count the raider twice"
        );
        // No colony: Java's `getColony() != null` is false and nothing is told.
        assert_eq!(
            Life::new(Raider::spawned(0, [0, 0, 0], 12, 1.0)).die(&book),
            Death::NoColony
        );
        // An event nobody stored: Java calls and is not listened to.
        assert_eq!(
            Life::new(Raider::spawned(7, [0, 0, 0], 99, 1.0)).die(&book),
            Death::Notified {
                event_id: 99,
                reached: false
            }
        );
    }

    #[test]
    fn a_removal_unregisters_only_with_a_colony_and_a_positive_event() {
        // `:380-388` — `if (!clientSide && colony != null && eventID > 0)`.
        let book = book();
        let mut life = raider();
        assert_eq!(
            life.remove(&book),
            Removal::Unregistered {
                event_id: 12,
                reached: true
            }
        );
        assert_eq!(life.remove(&book), Removal::AlreadyRemoved);
        assert_eq!(
            Life::new(Raider::spawned(0, [0, 0, 0], 12, 1.0)).remove(&book),
            Removal::NoColony
        );
        // A colony with a non-positive event id: Java's `eventID > 0` is false, so the
        // book is not written — where `die`, guarded on the colony alone, would be.
        assert_eq!(
            Life::new(Raider::spawned(7, [0, 0, 0], -3, 1.0)).remove(&book),
            Removal::NoEvent
        );
    }

    #[test]
    fn the_despawn_path_writes_the_book_twice_in_java_s_order() {
        // `:316-321` — `die(despawn)` then `remove(DISCARDED)`: two book calls,
        // because `:421` runs before `:383`.
        let book = book();
        let mut life = raider();
        life.tick(&book, &input(1_000));
        let rolled = life.tick(&book, &input(1_000_000));
        assert!(rolled.despawned);
        assert_eq!(
            life.die(&book),
            Death::AlreadyNotified,
            "the tick already told the book"
        );
        assert_eq!(life.remove(&book), Removal::AlreadyRemoved);
    }

    // -- the push (Monster:122-151) and its shadowing ----------------------

    #[test]
    fn a_minecolonies_mob_never_pushes_because_nothing_spends_the_base_immunity() {
        // Measured: `Monster.invulTime` (`:56`) is read at `:135` and decremented in
        // no line of that file — the two `invulTime--` are `Raider:277`, on the
        // raider's own shadowing field.
        let mut pushing = Pushing::new();
        assert_eq!(pushing.immunity(), 40);
        assert!(pushing.refuses_push());
        assert!(!pushing.push(), "`:135-138` — refused before the counter moves");
        assert_eq!(pushing.collisions(), 0, "the counter never saw a push");
        for _ in 0..100 {
            pushing.tick();
        }
        assert_eq!(pushing.immunity(), 40, "no line moves it");
        assert!(pushing.refuses_push());
    }

    #[test]
    fn the_counter_arithmetic_is_java_s_and_would_refuse_past_fifty() {
        // The rule below `:140`, on the state Java would reach if the shadowing were
        // fixed. `collisionCounter += 3` then `> COLL_THRESHOLD` in **the same call**
        // (`:140-141`): the sixteenth push takes the counter from 45 to 48 and moves
        // the entity; the seventeenth takes it to 51, which is over the threshold, and
        // that push is **not** made — so "over 50" costs the push that crosses it.
        let mut pushing = Pushing::new();
        pushing.immunity = 0; // a value Java never reaches; see the test above
        for i in 1..=16 {
            assert!(pushing.push(), "push {i} is at or under the threshold");
        }
        assert_eq!(pushing.collisions(), 48);
        assert!(!pushing.push(), "48 + 3 = 51 > 50: this push is refused");
        assert_eq!(pushing.collisions(), 51, "and the counter kept the points");
        assert!(!pushing.pushes_entities(), "`pushEntities` now returns early");
        // From 51 points, 33 more pushes reach 150 — `>` is strict, so 150 still
        // refuses without resetting, and the next push resets to zero.
        let mut pushed = 0;
        while pushing.collisions() != 0 {
            assert!(!pushing.push(), "every push past the threshold answers false");
            pushed += 1;
            assert!(pushed < 40, "the counter never reset: {:?}", pushing);
        }
        assert_eq!(pushing.collisions(), 0, "`:142-145` — past 150, back to zero");
        assert!(pushing.pushes_entities());
        assert_eq!(PUSH_COLLISION_STEP.value, 3);
        assert_eq!(COLL_THRESHOLD.value, 50);
    }

    #[test]
    fn the_base_tick_captures_the_first_position_but_not_the_origin() {
        // `Monster:262-265` — `spawnPos == null && blockPosition() != BlockPos.ZERO`.
        let mut life = raider();
        let mut tick = input(0);
        tick.block_position = Some([0, 0, 0]);
        life.monster_tick(&tick);
        assert_eq!(life.spawn_pos(), None, "the origin is not a spawn position");
        tick.block_position = Some([10, 64, 20]);
        life.monster_tick(&tick);
        assert_eq!(life.spawn_pos(), Some([10, 64, 20]));
        tick.block_position = Some([99, 99, 99]);
        life.monster_tick(&tick);
        assert_eq!(life.spawn_pos(), Some([10, 64, 20]), "captured once");
        // A handle that does not resolve is not a position either.
        let mut unresolved = raider();
        tick.block_position = None;
        unresolved.monster_tick(&tick);
        assert_eq!(unresolved.spawn_pos(), None);
    }

    #[test]
    fn the_ai_machine_ticks_every_five_engine_ticks() {
        // `Monster:279` — `tickCount % ENTITY_AI_TICKRATE == 0`, tick 0 included.
        assert_eq!(ENTITY_AI_TICKRATE.value, 5);
        assert!(ai_tick_due(0));
        assert!(!ai_tick_due(1));
        assert!(!ai_tick_due(4));
        assert!(ai_tick_due(5));
        assert!(ai_tick_due(10));
        let life = raider();
        assert!(life.ai_tick_due(15));
    }

    // -- the inputs a caller composes -------------------------------------

    #[test]
    fn the_loaded_area_is_four_corners_not_a_radius() {
        // `Raider:204` — `isAreaLoaded(pos, 3)` covers the chunks of `pos ± 3`, and
        // `LevelRef::is_loaded` takes one position, so the caller asks four times.
        let corners = loaded_corners([100, 64, -200]);
        assert_eq!(AREA_LOADED_RANGE.value, 3);
        assert_eq!(corners[0], [97, 64, -203]);
        assert_eq!(corners[1], [97, 64, -197]);
        assert_eq!(corners[2], [103, 64, -203]);
        assert_eq!(corners[3], [103, 64, -197]);
    }

    #[test]
    fn the_chief_effect_numbers_are_the_ones_raider_constants_declares() {
        // `:339` — `RaiderConstants.java:29-31`, read back through `constants.rs`.
        // The effect itself needs a host (`effect_key`) and a fake host cannot
        // answer (M-11), so only the numbers are asserted here.
        assert_eq!(SPEED_EFFECT_DURATION.value, 60);
        assert_eq!(SPEED_EFFECT_MULTIPLIER.value, 1);
        assert_eq!(crate::entity_mobs::constants::SPEED_EFFECT_DISTANCE.value, 7);
        assert_eq!(TIME_TO_COUNTDOWN.value, 120);
    }

    #[test]
    fn peaceful_means_gone_and_the_roll_is_one_in_twenty() {
        // `Monster:418-421` — `shouldDespawnInPeaceful` is `true`, and it is the
        // engine's rule, so no listener is written for it (see the constant).
        assert!(SHOULD_DESPAWN_IN_PEACEFUL);
        // `Raider:69` and `:310` — `nextInt(20) <= 0` is one chunk change in twenty,
        // which is what `pass_through_roll <= 0` reads.
        assert_eq!(COLONY_SET_RAIDED_CHANCE.value, 20);
    }
}
