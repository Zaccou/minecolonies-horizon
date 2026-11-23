//! The threat table: who hit the carrier, how hard, how long ago, and who to hit back.
//!
//! Java reference: `api/entity/ai/combat/threat/ThreatTable.java` (280 lines) and
//! `ThreatTableEntry.java` (96). This is the table every Minecraft-style mob keeps
//! and MineColonies relies on for one thing: **a guard that has no table hits what
//! is closest, which is not the same as hitting what is killing the citizen.** The
//! raider that walked away is still the one to chase; the cow standing on the
//! guard's boots is not a target at all.
//!
//! | Question | Here |
//! | --- | --- |
//! | who is in the table, with what score | [`ThreatTable::add_threat`], [`Entry`] |
//! | how the score is computed | [`distance_threat`], [`health_threat`], [`BASE_THREAT`] |
//! | how the order is kept | `ThreatTable.adaptTableToThreat`, [`ThreatTable::adapt`] |
//! | who is chosen, and why not the others | [`ThreatTable::target`], [`Refusal`] |
//! | what leaves the table | `getTarget`'s lazy purge (`:183-187`), [`ThreatTable::purge`] |
//!
//! **The table is the carrier's, not the guard's.** `EntityCitizen` owns one
//! (`EntityCitizen.java:224`) and fills it in `hurt` with the damage it just took
//! (`:1415`); every raider owns one too (`AbstractEntityMinecoloniesMonster.java:76`,
//! filled at `:304`); a guard adds 20 by hand when a citizen calls for help
//! (`AbstractEntityAIGuard.java:632`) and a melee guard gives its target 5
//! (`MeleeCombatAI.java:239`). So "the guard picks the last hitter" is not a rule
//! of the guard: it is the consequence of the citizen's table.
//!
//! ## Three premises of the brief are false, and the code says so
//!
//! 1. **"An entry that is more recent passes ahead at equal damage" is not in the
//!    Java.** `adaptTableToThreat` swaps only on a **strict** `>` (`:129`); at
//!    equal threat the older entry keeps the top spot, and a test below pins that.
//!    Recency is kept (`Entry::last_seen`) but it is only ever read for staleness
//!    (`:183`) — it is **not** part of the score. The last hitter wins because a
//!    **new** attacker enters with [`BASE_THREAT`]` = 10` as a gift (`ThreatTableEntry.java:15`),
//!    on top of the damage it just dealt: that gift is the whole mechanism.
//! 2. **"Out of reach" is not a refusal of the table.** `MELEE_RANGE` never rejects
//!    anybody: it only picks between the two switch margins, 10 % in melee and 30 %
//!    out of it (`:163-180`). Reach is refused one layer up, by
//!    [`super::combat::is_entity_valid_target`] (`TargetAI.java:91-104`) and by
//!    `AttackMoveAI`'s failed paths (`:89-94`) — this module does not repeat them.
//!    A raider 200 blocks away is still this table's answer; see the test.
//! 3. **Java has no full purge.** Only the *current* entry is ever dropped, lazily,
//!    when it is read (`:183-187`). A dead raider second in the table stays there
//!    forever. [`ThreatTable::purge`] is the port's own sweep and is marked as
//!    such: the brief asks for it, Java does not have it.
//!
//! Plus one the brief does not mention: **`addThreat(x, 0)` still creates the
//! entry** (`:82-88` runs before `:90`, and `ThreatTableEntry.addThreat` returns
//! early on zero at `:38-41`, so `last_seen` is **not** refreshed). That is why
//! `TargetAI.java:164` can put a raider in the table by merely seeing it, and why
//! such an entry goes stale 120 s later.
//!
//! **No `mod_api`.** Every read the table needs exists in the pinned SDK —
//! `living_health`, `living_max_health`, `living_alive`, `entity_spectator`,
//! `entity_permanently_invulnerable`, `entity_distance_to_sqr`, `fake_player` — and
//! none of them is called here: the caller observes, this module decides. What is
//! genuinely missing (the per-entity tick that would call any of it) is in
//! `src/entity_ai/threat/MANQUANT.md`.

use crate::ai::facts::Pos;

use super::facts::{Threat, Tuned, TunedF};

/// `MELEE_RANGE` (`ThreatTable.java:19`) — **eight blocks squared**, because it is
/// compared against `distanceToSqr` (`:163`). Eight blocks away is 64.
pub const MELEE_RANGE: Tuned = Tuned::new(8, "api/entity/ai/combat/threat/ThreatTable.java:19");

/// `MAX_TRACKING_TICKS` (`:24`): `TICKS_SECOND * 120` = 2400 ticks, i.e. two
/// minutes of not being hit (`Constants.java:21` for the 20).
pub const MAX_TRACKING_TICKS: Tuned =
    Tuned::new(2400, "api/entity/ai/combat/threat/ThreatTable.java:24");

/// `MAX_DIST_THREAT` (`:29`): the most threat proximity can give.
pub const MAX_DIST_THREAT: Tuned =
    Tuned::new(7, "api/entity/ai/combat/threat/ThreatTable.java:29");

/// `MAX_HEALTH_THREAT` (`:34`): the most threat a wounded attacker can give.
pub const MAX_HEALTH_THREAT: Tuned =
    Tuned::new(2, "api/entity/ai/combat/threat/ThreatTable.java:34");

/// The divisor applied to the Manhattan distance (`:86`, `... / 4`).
pub const DIST_DIVISOR: Tuned = Tuned::new(4, "api/entity/ai/combat/threat/ThreatTable.java:86");

/// The factor on the attacker's health fraction (`:87`, `3 *`).
pub const HEALTH_FACTOR: Tuned =
    Tuned::new(3, "api/entity/ai/combat/threat/ThreatTable.java:87");

/// `private int threat = 10` (`ThreatTableEntry.java:15`): what a brand-new entry
/// starts at, before damage. This is the gift that makes the latest attacker win.
pub const BASE_THREAT: Tuned =
    Tuned::new(10, "api/entity/ai/combat/threat/ThreatTableEntry.java:15");

/// The parked value `markInvalidTarget` writes (`:249-251`) and `getTarget` reads
/// as "no target" (`:189-192`).
pub const INVALID_THREAT: i32 = -1;

/// A target within melee range must beat the current one by 10 % (`:175`).
pub const IN_MELEE_SWITCH: TunedF =
    TunedF::new(1.1, "api/entity/ai/combat/threat/ThreatTable.java:175");

/// A target out of melee range must beat it by 30 % (`:166`).
pub const OUT_OF_MELEE_SWITCH: TunedF =
    TunedF::new(1.3, "api/entity/ai/combat/threat/ThreatTable.java:166");

/// The identity of a `LivingEntity`, which Java compares with `==` (`:74`, `:108`).
///
/// A position cannot stand in for it: two raiders can hold the same block, and a
/// corpse keeps the position it died at. On the host this is the mod's `EntityRef`;
/// here it is a number the caller keeps alongside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntityId(pub u32);

/// The carrier's position and the level clock, read fresh at every call because
/// the carrier walks: `owner.blockPosition()` (`:86`) and
/// `owner.level().getGameTime()` (`:183`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moment {
    /// `owner.blockPosition()`.
    pub owner_pos: Pos,
    /// `owner.level().getGameTime()`.
    pub now: i64,
}

impl Moment {
    /// One reading of the carrier and the clock.
    pub const fn new(owner_pos: Pos, now: i64) -> Moment {
        Moment { owner_pos, now }
    }
}

/// One hit, as `addThreat(attacker, additionalThreat)` receives it (`:62`) plus the
/// three reads it makes: is it a fake player (`:64`), where does it stand (`:86`),
/// how hurt is it (`:87`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    /// The attacker.
    pub id: EntityId,
    /// `attacker.blockPosition()`.
    pub pos: Pos,
    /// `attacker.getHealth()`.
    pub health: f32,
    /// `attacker.getMaxHealth()`.
    pub max_health: f32,
    /// `attacker instanceof FakePlayer` (`:64`).
    pub fake_player: bool,
    /// `additionalThreat`: the damage dealt (`EntityCitizen.java:1415`: `(int)
    /// damageInc`), 20 for a citizen's call for help (`AbstractEntityAIGuard.java:632`),
    /// 5 for a melee guard's target (`MeleeCombatAI.java:239`), **`-1` for each
    /// failed path** (`AttackMoveAI.java:89`: `addThreat(target, -1)`), `0` for a
    /// mere sighting (`TargetAI.java:164`).
    pub threat: i32,
}

impl Hit {
    /// A plain, unwounded, non-fake attacker: the common case.
    pub const fn new(id: EntityId, pos: Pos, threat: i32) -> Hit {
        Hit {
            id,
            pos,
            health: 20.0,
            max_health: 20.0,
            fake_player: false,
            threat,
        }
    }
}

/// What the world says about one entry **right now**, when a target is read.
///
/// Java reads these off the entity object directly (`:163`, `:183`, `:194`); a
/// wasm mod cannot, so the caller hands them in. An entry with **no** [`Seen`] is an
/// entity the caller cannot find any more: it is gone, and it leaves the table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    /// Which entry this reading is about.
    pub id: EntityId,
    /// `entity.blockPosition()`.
    pub pos: Pos,
    /// `entity.distanceToSqr(owner)` (`:163`) — a double, because `MELEE_RANGE` is a
    /// threshold on it and a block-grid distance would be up to two squares off.
    ///
    /// **Not** computed from [`Moment::owner_pos`]: that one is the *block* the
    /// carrier stands in, which is what the distance gift wants (`:86`), whereas
    /// Java measures from the carrier's entity origin. The caller takes the entity
    /// position for this field and the block position for the other one.
    pub distance_sqr: f64,
    /// `entity.canBeSeenAsEnemy()` (`:183`): alive, not a spectator, not
    /// invulnerable. The host builds it from `living_alive`, `entity_spectator` and
    /// `entity_permanently_invulnerable`; the table only asks the composed answer.
    pub seen_as_enemy: bool,
    /// `entity.isAlive()` — a part of the line above, kept apart because
    /// `markInvalidTarget` asks it alone (`:243`) and a test needs to tell a corpse
    /// from an invulnerable raider.
    pub alive: bool,
    /// `entity instanceof IThreatTableEntity && its table is empty` (`:194`).
    pub own_table_empty: bool,
}

impl Seen {
    /// A live, visible entity at a known distance.
    pub const fn live(id: EntityId, pos: Pos, distance_sqr: f64) -> Seen {
        Seen {
            id,
            pos,
            distance_sqr,
            seen_as_enemy: true,
            alive: true,
            own_table_empty: false,
        }
    }

    /// `canBeSeenAsEnemy()` answered false.
    pub const fn hidden(self) -> Seen {
        Seen {
            id: self.id,
            pos: self.pos,
            distance_sqr: self.distance_sqr,
            seen_as_enemy: false,
            alive: true,
            own_table_empty: self.own_table_empty,
        }
    }

    /// `isAlive()` answered false — which also ends `canBeSeenAsEnemy()`.
    pub const fn dead(self) -> Seen {
        Seen {
            id: self.id,
            pos: self.pos,
            distance_sqr: self.distance_sqr,
            seen_as_enemy: false,
            alive: false,
            own_table_empty: self.own_table_empty,
        }
    }
}

/// One line of the table: `ThreatTableEntry` (96 lines).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    /// `entity`.
    pub entity: EntityId,
    /// `threat`, started at [`BASE_THREAT`] and never negative (`:43`).
    pub threat: i32,
    /// `lastSeen` (`ThreatTableEntry.java:25`): the tick the entry was last given
    /// threat, **not** the tick it was last looked at.
    pub last_seen: i64,
}

/// The chosen target, plus what the caller still has to do about it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Target {
    /// Who to hit.
    pub id: EntityId,
    /// Where it stood when the table was read.
    pub pos: Pos,
    /// `getThreat()`.
    pub threat: i32,
    /// `getLastSeen()`.
    pub last_seen: i64,
    /// `entity.isAlive()`.
    pub alive: bool,
    /// `:194-197`: the target keeps a threat table too and it is empty, so the
    /// caller must `addThreat(owner, 0)` on it — otherwise two fighters chase each
    /// other without either being in the other's table.
    pub registers_owner: bool,
    /// How many entries this single read dropped (stale, dead, unseeable, gone).
    /// Java drops them silently; the port counts them so a caller can log.
    pub purged: u32,
}

impl Target {
    /// The same answer in the shape [`super::combat`] already reads
    /// ([`Threat`]), so the combat machine needs no new type.
    pub const fn as_threat(self) -> Threat {
        Threat {
            pos: self.pos,
            threat: self.threat,
            last_seen: self.last_seen,
            alive: self.alive,
        }
    }
}

/// Why the table has no target, or refused to change.
///
/// Java answers `null`, returns, or throws `IndexOutOfBoundsException`
/// (`resetCurrentTargetThreat` on an empty table, `:222`). The port names every one
/// of those so a log line says which.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// `attacker instanceof FakePlayer` (`:64-67`): a fake player is not an enemy.
    FakePlayer,
    /// The table holds nobody (`:153-156`, `:237-240`, `:263-266`).
    Empty,
    /// `|now - lastSeen| > MAX_TRACKING_TICKS` (`:183`): older than two minutes.
    Stale {
        /// `getLastSeen()`.
        last_seen: i64,
        /// The level clock at the read.
        now: i64,
    },
    /// `!canBeSeenAsEnemy()` because the entity is **invulnerable or a spectator**
    /// (`:183`) — the alive case has its own name below.
    Unseeable {
        /// The entry that was dropped.
        id: EntityId,
    },
    /// `!entity.isAlive()` (`:243`, and the alive half of `:183`).
    Dead {
        /// The entry that was dropped.
        id: EntityId,
    },
    /// The caller has no reading for the entity at all: it left the level.
    Gone {
        /// The entry that was dropped.
        id: EntityId,
    },
    /// `getThreat() < 0` (`:189-192`): `markInvalidTarget` parked it, and Java
    /// answers "no target" without dropping it.
    Invalidated {
        /// The parked value, always [`INVALID_THREAT`].
        threat: i32,
    },
    /// `markInvalidTarget` on an entry already parked at [`INVALID_THREAT`]
    /// (`:249`).
    AlreadyInvalid,
    /// `resetCurrentTargetThreat` on an entry that is not above zero (`:223`).
    NotPositive {
        /// The threat it had.
        threat: i32,
    },
}

impl Refusal {
    /// A stable name for logs and tests, namespaced like a registry entry so it can
    /// never be mistaken for a player-facing sentence.
    pub fn name(self) -> &'static str {
        match self {
            Self::FakePlayer => "threat.refusal.fake_player",
            Self::Empty => "threat.refusal.empty",
            Self::Stale { .. } => "threat.refusal.stale",
            Self::Unseeable { .. } => "threat.refusal.unseeable",
            Self::Dead { .. } => "threat.refusal.dead",
            Self::Gone { .. } => "threat.refusal.gone",
            Self::Invalidated { .. } => "threat.refusal.invalidated",
            Self::AlreadyInvalid => "threat.refusal.already_invalid",
            Self::NotPositive { .. } => "threat.refusal.not_positive",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

/// `ThreatTable<T>`: the list, the order, and the index of the current target.
///
/// The order is maintained at every write, never at read time: `adaptTableToThreat`
/// (`:122-144`) pushes an entry up until it meets something stronger. That is a
/// bubble, not a sort, and it is why the table stays cheap on a mob that takes five
/// hits a second.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThreatTable {
    /// `owner` (`:49`) — the entity this table belongs to.
    owner: EntityId,
    /// `threatList` (`:39`), strongest first.
    entries: Vec<Entry>,
    /// `currentTargetIndex` (`:44`).
    current: usize,
}

impl ThreatTable {
    /// `new ThreatTable<>(this)` (`:51-54`).
    pub const fn new(owner: EntityId) -> ThreatTable {
        ThreatTable {
            owner,
            entries: Vec::new(),
            current: 0,
        }
    }

    /// The entity carrying this table.
    pub const fn owner(&self) -> EntityId {
        self.owner
    }

    /// How many entities the table remembers.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Nobody to hit.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The entries, strongest first.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// `currentTargetIndex`.
    pub const fn current_index(&self) -> usize {
        self.current
    }

    /// The entry under `currentTargetIndex`, if there is one.
    pub fn current_entry(&self) -> Option<Entry> {
        self.entries.get(self.current).copied()
    }

    /// `addThreat(attacker, additionalThreat)` (`:62-92`).
    ///
    /// Three things happen in Java's order and only that order:
    ///
    /// 1. the fake player is dropped before anything is looked up (`:64-67`);
    /// 2. a new attacker opens its entry at [`BASE_THREAT`], then receives the
    ///    **distance** gift and the **wounded** gift (`:82-88`) — both through
    ///    `addThreat`, so a zero gift does not refresh `lastSeen`;
    /// 3. the damage is added (`:90`) and the entry bubbles up from where it was
    ///    (`:91`).
    pub fn add_threat(&mut self, hit: &Hit, moment: &Moment) -> Result<(), Refusal> {
        if hit.fake_player {
            return Err(Refusal::FakePlayer);
        }
        self.settle();

        let index = match self.entries.iter().position(|entry| entry.entity == hit.id) {
            Some(index) => index,
            None => {
                self.entries.push(Entry {
                    entity: hit.id,
                    threat: BASE_THREAT.v() as i32,
                    last_seen: moment.now,
                });
                let index = self.entries.len() - 1;
                let gift = distance_threat(moment.owner_pos, hit.pos);
                add_to(&mut self.entries[index], gift, moment.now);
                let gift = health_threat(hit.health, hit.max_health);
                add_to(&mut self.entries[index], gift, moment.now);
                index
            }
        };

        add_to(&mut self.entries[index], hit.threat, moment.now);
        self.adapt(index);
        Ok(())
    }

    /// `getThreatFor(attacker)` (`:100-115`). Java answers `-1` for an unknown
    /// entity; `None` says the same thing without a sentinel that could be confused
    /// with a parked entry (which really is at `-1`).
    pub fn threat_of(&self, id: EntityId) -> Option<i32> {
        self.entries
            .iter()
            .find(|entry| entry.entity == id)
            .map(|entry| entry.threat)
    }

    /// `getTarget()` (`:151-200`), with the recursion turned into a loop.
    ///
    /// The Java order is kept exactly:
    ///
    /// 1. the switch margin: a stronger entry only takes over at **+10 % in melee**
    ///    or **+30 % out of it** (`:159-181`), which is what stops a guard from
    ///    flipping between two raiders every tick;
    /// 2. staleness and visibility (`:183-187`): the current entry is dropped and
    ///    the read **starts again** — Java recurses, the port `continue`s, and it
    ///    terminates because each pass either answers or removes one entry;
    /// 3. a parked entry answers "nothing" (`:189-192`) **without** being dropped;
    /// 4. a target that keeps its own table asks to be given the owner (`:194-197`).
    pub fn target(&mut self, moment: &Moment, seen: &[Seen]) -> Result<Target, Refusal> {
        self.settle();
        let mut purged = 0u32;
        let mut reason: Option<Refusal> = None;

        loop {
            if self.entries.is_empty() {
                return Err(reason.unwrap_or(Refusal::Empty));
            }

            // `:159-181` — the switch margin.
            let top = self.entries[0];
            let mut current = self.entries[self.current];
            if top.threat > current.threat {
                let melee = match reading_of(seen, top.entity) {
                    Some(reading) => in_melee(reading.distance_sqr),
                    // No reading at all: the top cannot be in melee, so the wide
                    // margin applies. The purge below drops it if it is unseeable.
                    None => false,
                };
                if beats(top.threat, current.threat, melee) {
                    self.current = 0;
                    current = top;
                }
            }

            // `:183` — `|now - lastSeen| > MAX_TRACKING_TICKS` first.
            if (moment.now - current.last_seen).abs() > MAX_TRACKING_TICKS.v() {
                reason = Some(Refusal::Stale {
                    last_seen: current.last_seen,
                    now: moment.now,
                });
                purged += 1;
                let _ = self.remove_current_target();
                continue;
            }

            // `:183` — then `!canBeSeenAsEnemy()`, whose three causes the port
            // names apart.
            let reading = match reading_of(seen, current.entity) {
                Some(reading) => reading,
                None => {
                    reason = Some(Refusal::Gone { id: current.entity });
                    purged += 1;
                    let _ = self.remove_current_target();
                    continue;
                }
            };
            if !reading.alive {
                reason = Some(Refusal::Dead { id: current.entity });
                purged += 1;
                let _ = self.remove_current_target();
                continue;
            }
            if !reading.seen_as_enemy {
                reason = Some(Refusal::Unseeable { id: current.entity });
                purged += 1;
                let _ = self.remove_current_target();
                continue;
            }

            // `:189-192` — parked, "no target", and the entry stays.
            if current.threat < 0 {
                return Err(Refusal::Invalidated {
                    threat: current.threat,
                });
            }

            return Ok(Target {
                id: current.entity,
                pos: reading.pos,
                threat: current.threat,
                last_seen: current.last_seen,
                alive: reading.alive,
                registers_owner: reading.own_table_empty,
                purged,
            });
        }
    }

    /// `markInvalidTarget()` (`:235-256`): the caller could not use this target, so
    /// park it at [`INVALID_THREAT`] until it threatens again.
    ///
    /// A dead entry is **removed** instead (`:243-247`), and an entry already parked
    /// is left alone (`:249`) — Java returns silently there, the port names it.
    pub fn mark_invalid_target(&mut self, seen: &[Seen]) -> Result<(), Refusal> {
        self.settle();
        let entry = self.current_entry().ok_or(Refusal::Empty)?;
        let reading = reading_of(seen, entry.entity).ok_or(Refusal::Gone { id: entry.entity })?;
        if !reading.alive {
            return self.remove_current_target();
        }
        if entry.threat == INVALID_THREAT {
            return Err(Refusal::AlreadyInvalid);
        }
        self.entries[self.current].threat = INVALID_THREAT;
        let parked = self.entries.remove(self.current);
        self.current = 0;
        self.entries.push(parked);
        Ok(())
    }

    /// `resetCurrentTargetThreat()` (`:220-230`): zero the current entry and send it
    /// to the back, so it has to earn its way up again.
    ///
    /// On an empty table Java throws `IndexOutOfBoundsException`; the port refuses.
    pub fn reset_current_target_threat(&mut self) -> Result<(), Refusal> {
        self.settle();
        let entry = self.current_entry().ok_or(Refusal::Empty)?;
        if entry.threat <= 0 {
            return Err(Refusal::NotPositive {
                threat: entry.threat,
            });
        }
        self.entries[self.current].threat = 0;
        let zeroed = self.entries.remove(self.current);
        self.current = 0;
        self.entries.push(zeroed);
        Ok(())
    }

    /// `removeCurrentTarget()` (`:261-270`): forget the current entry and point at
    /// the top of the table again.
    pub fn remove_current_target(&mut self) -> Result<(), Refusal> {
        self.settle();
        if self.entries.is_empty() {
            return Err(Refusal::Empty);
        }
        self.entries.remove(self.current);
        self.current = 0;
        Ok(())
    }

    /// `resetTable()` (`:275-279`).
    pub fn reset_table(&mut self) {
        self.entries.clear();
        self.current = 0;
    }

    /// **The port's own sweep, not Java's.** Java only ever drops the *current*
    /// entry, and only when it is read (`:183-187`): a corpse sitting second stays
    /// in the table for ever, and a raider that left the level keeps its threat.
    /// This removes every entry the caller can no longer see, plus every entry
    /// older than [`MAX_TRACKING_TICKS`], and answers who left — strongest first.
    ///
    /// `current` is kept pointing at the same entity where it can be, and falls
    /// back to the top of the table otherwise.
    pub fn purge(&mut self, moment: &Moment, seen: &[Seen]) -> Vec<EntityId> {
        self.settle();
        let mut removed = Vec::new();
        let mut index = 0;
        while index < self.entries.len() {
            let entry = self.entries[index];
            let keep = match reading_of(seen, entry.entity) {
                None => false,
                Some(reading) => {
                    reading.alive
                        && reading.seen_as_enemy
                        && (moment.now - entry.last_seen).abs() <= MAX_TRACKING_TICKS.v()
                }
            };
            if keep {
                index += 1;
                continue;
            }
            removed.push(entry.entity);
            self.entries.remove(index);
            if index < self.current {
                self.current -= 1;
            } else if index == self.current {
                self.current = 0;
            }
        }
        self.settle();
        removed
    }

    /// `adaptTableToThreat(index)` (`:122-144`).
    ///
    /// A **strict** `>` decides (`:129`): at equal threat the entry stays where it
    /// is, so an older attacker keeps the top spot. `currentTargetIndex` moves with
    /// its entry when that entry is the one being pushed **down** (`:131-134`);
    /// Java does not fix it when the entry moves **up**, because in that case the
    /// entry *is* `getTarget`'s own pick and index 0 wins the next comparison
    /// anyway. The port reproduces both, and a test pins the bookkeeping.
    fn adapt(&mut self, index: usize) {
        let mut i = index;
        while i > 0 {
            let current = self.entries[i];
            let above = self.entries[i - 1];
            if current.threat > above.threat {
                if self.current == i - 1 {
                    self.current = i;
                }
                self.entries[i] = above;
                self.entries[i - 1] = current;
                i -= 1;
            } else {
                break;
            }
        }
    }

    /// Keep `currentTargetIndex` inside the list. Java would throw on a stale index;
    /// every mutation here leaves it at `0` instead, and this is the belt.
    fn settle(&mut self) {
        if self.current >= self.entries.len() {
            self.current = 0;
        }
    }
}

/// `ThreatTableEntry.addThreat(int)` (`ThreatTableEntry.java:36-45`).
///
/// A zero returns **before** touching `lastSeen` (`:38-41`) — that is why
/// `addThreat(x, 0)` opens an entry at its creation time and never refreshes it.
/// Java lets the sum wrap; the port saturates, because a wrapped threat would put a
/// raider at the bottom of the table for ever.
fn add_to(entry: &mut Entry, amount: i32, now: i64) {
    if amount == 0 {
        return;
    }
    entry.threat = entry.threat.saturating_add(amount).max(0);
    entry.last_seen = now;
}

/// The distance gift (`:86`): `max(0, 7 - distManhattan / 4)`.
///
/// Manhattan, not Euclid: a raider on the diagonal is worth the same as one straight
/// ahead at the same block count, and the bonus is **integer** division, so 0 to 3
/// blocks all give 7 and 28 blocks give 0.
pub fn distance_threat(owner: Pos, attacker: Pos) -> i32 {
    let dx = (owner.x as i64 - attacker.x as i64).abs();
    let dy = (owner.y as i64 - attacker.y as i64).abs();
    let dz = (owner.z as i64 - attacker.z as i64).abs();
    let manhattan = dx + dy + dz;
    let bonus = MAX_DIST_THREAT.v() - manhattan / DIST_DIVISOR.v();
    bonus.max(0) as i32
}

/// The wounded gift (`:87`): `(int) max(0, 2 - 3 * health / maxHealth)`.
///
/// Full health gives nothing at all (2 − 3 = −1, floored to 0): only an attacker
/// already below two-thirds of its health is worth more, and never more than 2.
/// A non-positive maximum (which a living entity never has) answers 0 rather than
/// Java's `(int) NaN`, which is 0 as well.
pub fn health_threat(health: f32, max_health: f32) -> i32 {
    if !(max_health > 0.0) {
        return 0;
    }
    let fraction = health / max_health;
    let bonus = MAX_HEALTH_THREAT.v() as f32 - HEALTH_FACTOR.v() as f32 * fraction;
    if bonus > 0.0 {
        bonus as i32
    } else {
        0
    }
}

/// `top.getEntity().distanceToSqr(owner) > MELEE_RANGE` (`:163`), inverted: is the
/// top inside melee range, i.e. does the narrow 10 % margin apply?
pub fn in_melee(distance_sqr: f64) -> bool {
    distance_sqr <= MELEE_RANGE.v() as f64
}

/// `top.getThreat() > current.getThreat() * 1.1 (1.3)` (`:166`, `:175`).
///
/// The comparison is done in floating point exactly as Java does it, so an integer
/// product is never silently truncated.
pub fn beats(top: i32, current: i32, melee: bool) -> bool {
    let margin = if melee {
        IN_MELEE_SWITCH.v()
    } else {
        OUT_OF_MELEE_SWITCH.v()
    };
    (top as f64) > (current as f64) * margin
}

/// The caller's reading of one entity, if it has one.
fn reading_of(seen: &[Seen], id: EntityId) -> Option<&Seen> {
    seen.iter().find(|reading| reading.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWNER: EntityId = EntityId(100);

    fn owner_pos() -> Pos {
        Pos::new(0, 64, 0)
    }

    fn moment(now: i64) -> Moment {
        Moment::new(owner_pos(), now)
    }

    fn empty() -> ThreatTable {
        ThreatTable::new(OWNER)
    }

    fn hit(id: u32, pos: Pos, threat: i32) -> Hit {
        Hit::new(EntityId(id), pos, threat)
    }

    /// A reading that says "alive, visible, far away": the switch margin is then the
    /// wide one, which is what a test that is not about the margin wants.
    fn far(id: u32) -> Seen {
        Seen::live(EntityId(id), Pos::new(40, 64, 0), 1600.0)
    }

    /// Two raiders on the x axis, both at full health: 1 at 2 blocks (gift 7),
    /// 2 at 11 blocks (gift 5). The two more of the brief are added per test.
    fn two_raiders() -> ThreatTable {
        let mut table = empty();
        // 2 blocks away: gift 7, damage 4 -> 21.
        table
            .add_threat(&hit(1, Pos::new(2, 64, 0), 4), &moment(0))
            .expect("first hit");
        // 11 blocks away: gift 5, damage 4 -> 19.
        table
            .add_threat(&hit(2, Pos::new(11, 64, 0), 4), &moment(20))
            .expect("second hit");
        table
    }

    #[test]
    fn every_constant_carries_its_java_line() {
        // The brief asks each tunable to name its source; a bare constant loses it.
        for (value, source) in [
            (MELEE_RANGE.value, MELEE_RANGE.source),
            (MAX_TRACKING_TICKS.value, MAX_TRACKING_TICKS.source),
            (MAX_DIST_THREAT.value, MAX_DIST_THREAT.source),
            (MAX_HEALTH_THREAT.value, MAX_HEALTH_THREAT.source),
            (DIST_DIVISOR.value, DIST_DIVISOR.source),
            (HEALTH_FACTOR.value, HEALTH_FACTOR.source),
            (BASE_THREAT.value, BASE_THREAT.source),
        ] {
            assert!(value > 0, "{source} is not a positive tunable");
            assert!(source.contains(".java:"), "{source} names no line");
        }
        assert_eq!(MAX_TRACKING_TICKS.v(), 20 * 120, "TICKS_SECOND * 120 (`:24`)");
        assert_eq!(MELEE_RANGE.v(), 8, "`MELEE_RANGE` (`:19`)");
        assert_eq!(IN_MELEE_SWITCH.v(), 1.1, "` :175`");
        assert_eq!(OUT_OF_MELEE_SWITCH.v(), 1.3, "`:166`");
        assert_eq!(INVALID_THREAT, -1, "`setThreat(-1)` (`:251`)");
    }

    #[test]
    fn a_first_hit_opens_the_entry_at_ten_plus_the_two_gifts() {
        // `ThreatTableEntry.java:15` (10), `ThreatTable.java:86` (+7), `:87` (+0 at
        // full health), `:90` (+4 of damage).
        let mut table = empty();
        table
            .add_threat(&hit(1, Pos::new(2, 64, 0), 4), &moment(0))
            .expect("a first hit");
        assert_eq!(table.len(), 1);
        let entry = table.entries()[0];
        assert_eq!(entry.entity, EntityId(1));
        assert_eq!(entry.threat, 21, "10 + 7 + 0 + 4");
        assert_eq!(entry.last_seen, 0);
        assert_eq!(table.threat_of(EntityId(1)), Some(21));
    }

    #[test]
    fn the_distance_gift_is_seven_minus_manhattan_quarters() {
        // `:86`: `max(0, 7 - distManhattan(pos) / 4)`, integer division.
        let origin = owner_pos();
        assert_eq!(distance_threat(origin, Pos::new(0, 64, 0)), 7, "same block");
        assert_eq!(distance_threat(origin, Pos::new(3, 64, 0)), 7, "3 / 4 = 0");
        assert_eq!(distance_threat(origin, Pos::new(4, 64, 0)), 6, "4 / 4 = 1");
        assert_eq!(distance_threat(origin, Pos::new(11, 64, 0)), 5, "11 / 4 = 2");
        assert_eq!(distance_threat(origin, Pos::new(27, 64, 0)), 1, "27 / 4 = 6");
        assert_eq!(distance_threat(origin, Pos::new(28, 64, 0)), 0, "28 / 4 = 7");
        assert_eq!(distance_threat(origin, Pos::new(200, 64, 0)), 0, "floored at 0");
        // Manhattan, so the three axes add up and the diagonal is not cheap.
        assert_eq!(distance_threat(origin, Pos::new(1, 65, 1)), 7, "1+1+1 = 3");
        assert_eq!(
            distance_threat(origin, Pos::new(4, 64, 0)),
            distance_threat(origin, Pos::new(0, 64, 4)),
            "the axis does not matter"
        );
        assert_eq!(distance_threat(origin, Pos::new(3, 66, 3)), 5, "3+2+3 = 8");
    }

    #[test]
    fn the_health_gift_only_helps_an_attacker_that_is_already_hurt() {
        // `:87`: `(int) max(0, 2 - 3 * health / maxHealth)`. Full health is 2 - 3,
        // i.e. nothing: a fresh raider is not worth more for being fresh.
        assert_eq!(health_threat(20.0, 20.0), 0, "2 - 3 < 0");
        assert_eq!(health_threat(14.0, 20.0), 0, "2 - 2.1 < 0");
        assert_eq!(health_threat(13.0, 20.0), 0, "2 - 1.95 = 0.05 -> 0");
        assert_eq!(health_threat(6.0, 20.0), 1, "2 - 0.9 = 1.1 -> 1");
        assert_eq!(health_threat(1.0, 20.0), 1, "2 - 0.15 = 1.85 -> 1");
        assert_eq!(health_threat(0.0, 20.0), 2, "2 - 0 = 2, the cap");
        // A living entity never has a non-positive maximum; Java would answer
        // `(int) NaN`, which is 0, and so does the port — no division by zero.
        assert_eq!(health_threat(20.0, 0.0), 0);
    }

    #[test]
    fn a_fake_player_never_enters_the_table() {
        // `:64-67`: the check comes before any lookup, so it cannot even refresh an
        // existing entry.
        let mut table = empty();
        let mut fake = hit(7, Pos::new(2, 64, 0), 12);
        fake.fake_player = true;
        assert_eq!(
            table.add_threat(&fake, &moment(0)),
            Err(Refusal::FakePlayer)
        );
        assert!(table.is_empty());
        assert_eq!(table.threat_of(EntityId(7)), None);
        assert_eq!(Refusal::FakePlayer.name(), "threat.refusal.fake_player");
    }

    #[test]
    fn a_second_hit_reuses_the_entry_and_sums_the_damage() {
        // `:71-80`: the scan finds the entry, so the gifts are paid once, at entry.
        let mut table = empty();
        table
            .add_threat(&hit(1, Pos::new(2, 64, 0), 4), &moment(0))
            .expect("first");
        table
            .add_threat(&hit(1, Pos::new(2, 64, 0), 3), &moment(9))
            .expect("second");
        assert_eq!(table.len(), 1, "one entry per attacker");
        assert_eq!(table.entries()[0].threat, 24, "21 + 3, no second gift");
        assert_eq!(table.entries()[0].last_seen, 9, "`addThreat` moves it");
    }

    #[test]
    fn a_zero_hit_opens_the_entry_but_never_refreshes_last_seen() {
        // `TargetAI.java:164` adds a raider with 0. `ThreatTableEntry.java:38-41`
        // returns before `lastSeen = ...` (`:44`), so the entry is created at the
        // construction time (`:30`) and then ages from there.
        let mut table = empty();
        table
            .add_threat(&hit(1, Pos::new(2, 64, 0), 0), &moment(5))
            .expect("a sighting");
        assert_eq!(table.entries()[0].threat, 17, "10 + 7, and nothing else");
        assert_eq!(table.entries()[0].last_seen, 5, "the constructor's clock");
        table
            .add_threat(&hit(1, Pos::new(2, 64, 0), 0), &moment(90))
            .expect("another sighting");
        assert_eq!(
            table.entries()[0].last_seen,
            5,
            "a zero does not refresh `lastSeen` (`:38-41`)"
        );
    }

    #[test]
    fn threat_never_goes_below_zero() {
        // `ThreatTableEntry.java:43`: `Math.max(0, threat + amount)`. A failed path
        // takes 1 away (`AttackMoveAI.java:89`); ten of them must not go negative.
        let mut table = empty();
        table
            .add_threat(&hit(1, Pos::new(2, 64, 0), 4), &moment(0))
            .expect("hit");
        table
            .add_threat(&hit(1, Pos::new(2, 64, 0), -30), &moment(5))
            .expect("a very lost path");
        assert_eq!(table.entries()[0].threat, 0);
        assert_eq!(table.entries()[0].last_seen, 5, "a negative still counts as an hit");
    }

    #[test]
    fn a_stronger_newcomer_bubbles_to_the_top() {
        // `:122-144`: strict `>` at `:129`, so 26 over 21 moves, and the index of
        // the entry that was pushed down moves with it (`:131-134`).
        let mut table = two_raiders();
        assert_eq!(table.entries()[0].entity, EntityId(1), "21 leads 19");
        table
            .add_threat(&hit(2, Pos::new(11, 64, 0), 9), &moment(30))
            .expect("a harder blow");
        assert_eq!(table.entries()[0].entity, EntityId(2), "26 now leads");
        assert_eq!(table.entries()[1].entity, EntityId(1));
        assert_eq!(table.current_index(), 1, "the index followed entry 1 down");
    }

    #[test]
    fn at_equal_threat_the_older_entry_keeps_the_top() {
        // **The brief's premise is wrong here**, and this pins the Java instead of
        // the premise: `:129` is a strict `>`, so two raiders at 21 keep the order
        // they entered in. Recency is not a tie-breaker anywhere in this file.
        let mut table = empty();
        table
            .add_threat(&hit(1, Pos::new(2, 64, 0), 4), &moment(0))
            .expect("first");
        table
            .add_threat(&hit(2, Pos::new(2, 64, 0), 4), &moment(20))
            .expect("second, same score");
        assert_eq!(table.entries()[0].threat, table.entries()[1].threat);
        assert_eq!(table.entries()[0].entity, EntityId(1), "the older one leads");
        assert_eq!(table.entries()[1].last_seen, 20, "and the newer one is stamped");
    }

    #[test]
    fn the_last_attacker_wins_even_though_it_is_the_farthest() {
        // The scenario the brief asks for. Three raiders hit the citizen at three
        // times; the last one stands 23 blocks away and the first one 2 blocks away.
        //
        // It wins because a **new** entry is paid 10 (`ThreatTableEntry.java:15`)
        // and its blow is added on top, while a standing entry only ever gets the
        // blow: 10 + 2 + 18 = 30 against 21. Recency itself buys nothing — see the
        // test above. And at 23 blocks it is out of melee (`:163`), so it needs the
        // 30 % margin, 27.3, which it clears.
        let mut table = two_raiders();
        table
            .add_threat(&hit(3, Pos::new(23, 64, 0), 18), &moment(40))
            .expect("the last blow");
        assert_eq!(table.entries()[0].entity, EntityId(3), "30 leads 21");
        assert_eq!(table.current_index(), 1, "the index followed the old leader down");

        let target = table
            .target(&moment(40), &[far(1), far(2), far(3)])
            .expect("a target");
        assert_eq!(target.id, EntityId(3), "the last hitter, not the closest");
        assert_eq!(target.threat, 30);
        assert_eq!(target.last_seen, 40);
        assert_eq!(target.purged, 0);
        assert_eq!(
            table.threat_of(EntityId(1)),
            Some(21),
            "the nearest one is still remembered"
        );
    }

    #[test]
    fn the_nearest_silent_neighbour_is_never_a_target() {
        // The second scenario: a raider standing one block away that has not hit
        // anybody is **not in the table** — only `addThreat` puts somebody in it.
        let mut table = two_raiders();
        assert_eq!(table.threat_of(EntityId(9)), None, "the silent one");
        assert_eq!(table.len(), 2, "two hitters, no third line");
        let seen = [
            Seen::live(EntityId(9), Pos::new(1, 64, 0), 1.0),
            far(1),
            far(2),
        ];
        let target = table.target(&moment(30), &seen).expect("a target");
        assert_ne!(target.id, EntityId(9), "closeness is not a reason");
        assert_eq!(target.id, EntityId(1));
    }

    #[test]
    fn an_entry_of_two_minutes_holds_and_one_tick_more_does_not() {
        // `:183`: `|now - lastSeen| > MAX_TRACKING_TICKS`, so 2400 is still alive
        // and 2401 is not — and the read then **returns the next entry**, because
        // Java recurses.
        let mut table = empty();
        table
            .add_threat(&hit(1, Pos::new(2, 64, 0), 9), &moment(0))
            .expect("the leader");
        table
            .add_threat(&hit(2, Pos::new(2, 64, 0), 1), &moment(2400))
            .expect("the follower");

        let seen = [far(1), far(2)];
        let fresh = table.target(&moment(2400), &seen).expect("a target");
        assert_eq!(fresh.id, EntityId(1), "2400 is not older than 2400");

        let stale = table.target(&moment(2401), &seen).expect("the next one");
        assert_eq!(stale.id, EntityId(2), "the stale leader was dropped");
        assert_eq!(stale.purged, 1);
        assert_eq!(table.len(), 1, "and it left the table");
        assert_eq!(Refusal::Stale { last_seen: 0, now: 1 }.name(), "threat.refusal.stale");
    }

    #[test]
    fn a_dead_attacker_is_dropped_on_the_read() {
        // `:183` — `!canBeSeenAsEnemy()`, whose alive half is named apart.
        let mut table = two_raiders();
        let seen = [far(1).dead(), far(2)];
        let target = table.target(&moment(30), &seen).expect("the survivor");
        assert_eq!(target.id, EntityId(2));
        assert_eq!(table.len(), 1);
        assert_eq!(Refusal::Dead { id: EntityId(1) }.name(), "threat.refusal.dead");
    }

    #[test]
    fn an_attacker_that_left_the_level_is_dropped_on_the_read() {
        // No reading at all is the port's extra answer: Java always has the object.
        // Without it the table would keep a raider that no longer exists.
        let mut table = two_raiders();
        let target = table.target(&moment(30), &[far(2)]).expect("the survivor");
        assert_eq!(target.id, EntityId(2));
        assert_eq!(Refusal::Gone { id: EntityId(1) }.name(), "threat.refusal.gone");
    }

    #[test]
    fn an_invulnerable_target_is_refused_and_dropped_from_the_table() {
        // `:183` again, but `alive` is true: a raider in its invulnerability window
        // is not a target *this tick*, and the port says which half refused.
        let mut table = empty();
        table
            .add_threat(&hit(1, Pos::new(2, 64, 0), 4), &moment(0))
            .expect("hit");
        let target = table.target(&moment(1), &[far(1).hidden()]);
        assert_eq!(target, Err(Refusal::Unseeable { id: EntityId(1) }));
        assert!(table.is_empty(), "the entry is dropped all the same");
        assert_eq!(
            Refusal::Unseeable { id: EntityId(1) }.name(),
            "threat.refusal.unseeable"
        );
    }

    #[test]
    fn the_melee_margin_is_ten_percent_and_the_wide_one_thirty() {
        // `:159-181`: the same 24 against the same 21 takes over in melee
        // (24 > 23.1) and fails out of it (24 > 27.3 is false).
        let mut melee = empty();
        melee
            .add_threat(&hit(1, Pos::new(2, 64, 0), 4), &moment(0))
            .expect("21");
        melee
            .add_threat(&hit(2, Pos::new(2, 64, 0), 7), &moment(10))
            .expect("24");
        let close = [Seen::live(EntityId(1), Pos::new(2, 64, 0), 4.0), Seen::live(EntityId(2), Pos::new(2, 64, 0), 4.0)];
        assert_eq!(melee.target(&moment(10), &close).expect("target").id, EntityId(2));

        let mut wide = empty();
        wide.add_threat(&hit(1, Pos::new(2, 64, 0), 4), &moment(0))
            .expect("21");
        wide.add_threat(&hit(2, Pos::new(2, 64, 0), 7), &moment(10))
            .expect("24");
        let distant = [
            Seen::live(EntityId(1), Pos::new(2, 64, 0), 4.0),
            Seen::live(EntityId(2), Pos::new(2, 64, 0), 100.0),
        ];
        assert_eq!(
            wide.target(&moment(10), &distant).expect("target").id,
            EntityId(1),
            "24 is not 30 % above 21"
        );
    }

    #[test]
    fn melee_range_is_eight_blocks_squared_not_eight_blocks() {
        // `:19` is compared with `distanceToSqr` (`:163`), so the boundary is 8 and
        // not 8². Eight blocks away is 64 and counts as out of melee.
        assert!(in_melee(0.0));
        assert!(in_melee(8.0), "eight squared-blocks is still melee");
        assert!(!in_melee(8.0001));
        assert!(!in_melee(64.0), "eight blocks, not eight squared-blocks");
        assert!(beats(12, 10, true), "10 % of 10 is 1");
        assert!(!beats(11, 10, true));
        assert!(beats(14, 10, false), "30 % of 10 is 3");
        assert!(!beats(13, 10, false));
    }

    #[test]
    fn reach_is_not_a_refusal_of_the_table() {
        // The brief lists "out of reach" among the refusals; it is not one (`:163`
        // only picks the margin). Reach is refused by `TargetAI`'s
        // `isEntityValidTarget` and by `AttackMoveAI`'s failed paths, already in
        // `super::combat` — the table must not answer twice.
        let mut table = empty();
        table
            .add_threat(&hit(1, Pos::new(200, 64, 0), 4), &moment(0))
            .expect("a far hit");
        let seen = [Seen::live(EntityId(1), Pos::new(200, 64, 0), 40_000.0)];
        let target = table.target(&moment(1), &seen).expect("still the answer");
        assert_eq!(target.id, EntityId(1));
        assert!(!in_melee(40_000.0), "and the combat layer will refuse it");
    }

    #[test]
    fn a_parked_entry_answers_nothing_and_stays_in_the_table() {
        // `:189-192`: `getThreat() < 0` answers null, and the entry is **not**
        // dropped — it comes back when it threatens again.
        let mut table = empty();
        table
            .add_threat(&hit(1, Pos::new(2, 64, 0), 4), &moment(0))
            .expect("hit");
        table
            .mark_invalid_target(&[far(1)])
            .expect("the caller gave up");
        assert_eq!(
            table.target(&moment(1), &[far(1)]),
            Err(Refusal::Invalidated { threat: -1 })
        );
        assert_eq!(table.len(), 1, "parked, not forgotten");
        table
            .add_threat(&hit(1, Pos::new(2, 64, 0), 3), &moment(2))
            .expect("it threatens again");
        assert_eq!(table.entries()[0].threat, 2, "from -1: `max(0, -1 + 3)` (`:43`)");
    }

    #[test]
    fn mark_invalid_target_parks_the_current_and_sends_it_last() {
        // `:235-256`: `setThreat(-1)`, remove, append, and `currentTargetIndex = 0`.
        let mut table = two_raiders();
        table.mark_invalid_target(&[far(1), far(2)]).expect("park");
        assert_eq!(table.len(), 2);
        assert_eq!(table.entries()[0].entity, EntityId(2), "the follower leads");
        assert_eq!(table.entries()[1].entity, EntityId(1));
        assert_eq!(table.entries()[1].threat, -1, "parked at -1 (`:251`)");
        assert_eq!(table.current_index(), 0);
        // A second park only refuses when the parked entry **is** the current one,
        // which is the case of a table with a single line.
        let mut solo = empty();
        solo
            .add_threat(&hit(1, Pos::new(2, 64, 0), 4), &moment(0))
            .expect("hit");
        solo.mark_invalid_target(&[far(1)]).expect("park");
        assert_eq!(
            solo.mark_invalid_target(&[far(1)]),
            Err(Refusal::AlreadyInvalid),
            "`:249` refuses a second park, Java returns silently"
        );
    }

    #[test]
    fn mark_invalid_target_removes_a_dead_current_instead_of_parking_it() {
        // `:243-247`, which is why `alive` is read on its own here.
        let mut table = two_raiders();
        table
            .mark_invalid_target(&[far(1).dead(), far(2)])
            .expect("the corpse leaves");
        assert_eq!(table.len(), 1);
        assert_eq!(table.entries()[0].entity, EntityId(2));
        assert_eq!(
            table.mark_invalid_target(&[far(2)]),
            Ok(()),
            "parking the survivor works"
        );
    }

    #[test]
    fn reset_current_target_threat_zeroes_it_and_moves_it_last() {
        // `:220-230`: only above zero (`:223`), and the entry is re-appended so it
        // has to climb back.
        let mut table = two_raiders();
        table.reset_current_target_threat().expect("the leader");
        assert_eq!(table.entries()[0].entity, EntityId(2));
        assert_eq!(table.entries()[1].entity, EntityId(1));
        assert_eq!(table.entries()[1].threat, 0);
        assert_eq!(table.current_index(), 0);
        assert_eq!(
            table.reset_current_target_threat(),
            Ok(()),
            "the new leader is above zero too"
        );
        // Java only refuses **at or below zero** (`:223`, `if (entry.getThreat() > 0)`):
        // a fresh entry is never a refusal, so the entry has to be drained first
        // (`ThreatTableEntry.java:43` floors it at 0).
        let mut zeroed = empty();
        zeroed
            .add_threat(&hit(1, Pos::new(2, 64, 0), -30), &moment(0))
            .expect("a drained entry");
        assert_eq!(zeroed.entries()[0].threat, 0, "17 - 30, floored at 0");
        assert_eq!(
            zeroed.reset_current_target_threat(),
            Err(Refusal::NotPositive { threat: 0 })
        );
    }

    #[test]
    fn remove_current_target_promotes_the_next_one() {
        // `:261-270`.
        let mut table = two_raiders();
        table.remove_current_target().expect("drop the leader");
        assert_eq!(table.len(), 1);
        assert_eq!(table.entries()[0].entity, EntityId(2));
        assert_eq!(table.current_index(), 0);
        table.remove_current_target().expect("drop the last");
        assert!(table.is_empty());
        assert_eq!(table.remove_current_target(), Err(Refusal::Empty));
    }

    #[test]
    fn an_empty_table_refuses_either_by_name_or_by_throwing_in_java() {
        // `:153-156` answers null; `:220-230` would throw `IndexOutOfBoundsException`
        // on an empty list (`:222`) — the port refuses instead of panicking.
        let mut table = empty();
        let seen: [Seen; 0] = [];
        assert_eq!(table.target(&moment(0), &seen), Err(Refusal::Empty));
        assert_eq!(table.mark_invalid_target(&seen), Err(Refusal::Empty));
        assert_eq!(table.reset_current_target_threat(), Err(Refusal::Empty));
        assert_eq!(table.remove_current_target(), Err(Refusal::Empty));
        assert!(table.purge(&moment(0), &seen).is_empty());
        assert_eq!(Refusal::Empty.name(), "threat.refusal.empty");
    }

    #[test]
    fn reset_table_forgets_everybody() {
        // `:275-279`.
        let mut table = two_raiders();
        table.reset_table();
        assert!(table.is_empty());
        assert_eq!(table.current_index(), 0);
        assert_eq!(table.threat_of(EntityId(1)), None);
    }

    #[test]
    fn a_target_that_keeps_its_own_table_asks_to_be_given_the_owner() {
        // `:194-197`: two fighters facing each other must both be in the other's
        // table, or neither ever climbs.
        let mut table = empty();
        table
            .add_threat(&hit(1, Pos::new(2, 64, 0), 4), &moment(0))
            .expect("hit");
        let mut reading = far(1);
        reading.own_table_empty = true;
        let target = table.target(&moment(1), &[reading]).expect("a target");
        assert!(target.registers_owner, "the caller must `addThreat(owner, 0)`");
        assert_eq!(
            target.as_threat(),
            Threat {
                pos: Pos::new(40, 64, 0),
                threat: 21,
                last_seen: 0,
                alive: true,
            },
            "and it plugs straight into `super::combat`"
        );
    }

    #[test]
    fn the_sweep_drops_every_reading_that_is_gone_and_keeps_the_index_sound() {
        // The port's own addition (Java purges lazily, `:183-187`). Entry 1 leads
        // with 21, entry 2 overtakes with 26, so the bubble at `:131-134` pushes the
        // current entry down to index 1. Dropping entry 1 must move it back to 0.
        let mut table = empty();
        table
            .add_threat(&hit(1, Pos::new(2, 64, 0), 4), &moment(0))
            .expect("21");
        table
            .add_threat(&hit(2, Pos::new(11, 64, 0), 9), &moment(10))
            .expect("26");
        assert_eq!(table.current_index(), 1, "the leader pushed the target down");

        let left = table.purge(&moment(20), &[far(2)]);
        assert_eq!(left, vec![EntityId(1)], "only the vanished one");
        assert_eq!(table.len(), 1);
        assert_eq!(table.current_index(), 0, "1 < current, so it shifts down");
        assert_eq!(
            table.target(&moment(20), &[far(2)]).expect("target").id,
            EntityId(2)
        );

        // And the other branch: the entry *under* the index goes too, so the index
        // falls back to the top of the table.
        let mut table = two_raiders();
        assert_eq!(table.current_index(), 0);
        let dead = Seen::live(EntityId(2), Pos::new(11, 64, 0), 121.0).dead();
        let left = table.purge(&moment(30), &[dead]);
        assert_eq!(left, vec![EntityId(1), EntityId(2)], "both unreadable");
        assert!(table.is_empty());
        assert_eq!(table.current_index(), 0);
    }

    #[test]
    fn the_sweep_also_drops_entries_older_than_two_minutes() {
        // The same threshold as the lazy purge, applied to the whole table.
        let mut table = two_raiders();
        let left = table.purge(&moment(2401), &[far(1), far(2)]);
        assert_eq!(left, vec![EntityId(1)], "only the one stamped at 0");
        assert_eq!(table.len(), 1, "entry 2 is stamped 20, so it is 2381 old");

        let mut table = empty();
        table
            .add_threat(&hit(1, Pos::new(2, 64, 0), 0), &moment(0))
            .expect("a sighting at 17");
        assert!(table.purge(&moment(2400), &[far(1)]).is_empty(), "exactly 2400");
        assert_eq!(table.purge(&moment(2401), &[far(1)]), vec![EntityId(1)]);
    }

    #[test]
    fn every_refusal_is_namespaced() {
        let all = [
            Refusal::FakePlayer,
            Refusal::Empty,
            Refusal::Stale { last_seen: 0, now: 1 },
            Refusal::Unseeable { id: OWNER },
            Refusal::Dead { id: OWNER },
            Refusal::Gone { id: OWNER },
            Refusal::Invalidated { threat: -1 },
            Refusal::AlreadyInvalid,
            Refusal::NotPositive { threat: 0 },
        ];
        let mut names = std::collections::BTreeSet::new();
        for refusal in all {
            let name = refusal.name();
            assert!(name.starts_with("threat.refusal."), "{name} is not namespaced");
            assert_eq!(format!("{refusal}"), name, "Display must agree with name()");
            assert!(names.insert(name), "{name} is used twice");
        }
        assert_eq!(names.len(), 9, "one name per variant");
    }
}
