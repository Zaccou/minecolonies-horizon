//! What a raider takes, and what it lashes back: the environmental floor, the player
//! blow that is converted to a share of health, the thorns reply, and the two rules
//! the base class adds — a monster cannot hurt a monster, and the first blow teaches
//! the whole neighbourhood who to hate.
//!
//! Java reference, relative to `minecolonies-src/src/main/java/com/minecolonies/`:
//! `api/entity/mobs/AbstractEntityMinecoloniesRaider.java:425-490` (`hurt`, the
//! environmental floor and the scaled blow) and
//! `api/entity/mobs/AbstractEntityMinecoloniesMonster.java:287-313` (`hurt`, the
//! monster refusal and the threat broadcast).
//!
//! **The two `hurt` methods nest, and the order is the whole rule.** A raid raider's
//! `hurt` (`Raider:425`) runs **first**; whichever branch it takes, it ends in
//! `super.hurt(...)` (`:473` or `:477`), which is `Monster.hurt` (`:287`) — so the
//! monster refusal and the threat bookkeeping run **after** the scaling, and the
//! threat Java records is `(int)` of the **scaled** amount, not of the blow the
//! player threw. That is why [`hurt`] computes an `amount` first and hands it to the
//! bookkeeping step.
//!
//! **What this file is not.** No arithmetic of its own: the floor is
//! [`super::stats::env_damage_refused`] (`:486-490`, `:443-447`) and the scaling is
//! [`super::stats::scaled_damage`] (`:469-473`), both ported by T1 with their own
//! tests. No `ThreatTable`: `crate::entity_ai::threat` carries it, 30 tests included,
//! and this file only decides *when* to write to it and *what* to write.
//!
//! **The one dead branch of Java, kept as a comment.** `Monster.hurt` ends with
//! `if (damageSource.typeHolder().is(DamageTypes.FELL_OUT_OF_WORLD)) return
//! super.hurt(damageSource, damage);` (`:307-310`) and then
//! `return super.hurt(damageSource, damage);` (`:312`) — the same call twice. The
//! void check has no consequence; the port has one terminal step and says so here
//! instead of writing a branch that cannot be observed.

use crate::ai::facts::Pos;
use crate::entity_ai::threat::{EntityId, Hit, INVALID_THREAT, Moment, ThreatTable};
use crate::entity_ai::{Tuned, TunedF};

use super::stats;

// ---------------------------------------------------------------------------
// 1. The numbers of the damage round (AbstractEntityMinecoloniesRaider.java)
// ---------------------------------------------------------------------------

/// `MIN_THORNS_DAMAGE` (`:59`): a blow of 30 or less does not trigger thorns. The
/// comparison in Java is `damage > MIN_THORNS_DAMAGE` (`:462`), strictly above.
pub const MIN_THORNS_DAMAGE: Tuned = Tuned::new(
    30,
    "api/entity/mobs/AbstractEntityMinecoloniesRaider.java:59",
);

/// `THORNS_CHANCE` (`:64`): one blow in five answers, `random.nextInt(5) == 0`
/// (`:462`).
pub const THORNS_CHANCE: Tuned = Tuned::new(
    5,
    "api/entity/mobs/AbstractEntityMinecoloniesRaider.java:64",
);

/// `ENV_DAMAGE_COOLDOWN` (`:74`): 30 ticks between two environmental blows that were
/// allowed (`:449`).
pub const ENV_DAMAGE_COOLDOWN: Tuned = Tuned::new(
    30,
    "api/entity/mobs/AbstractEntityMinecoloniesRaider.java:74",
);

/// The `0.5f` the thorns reply is worth (`:464`: `damage * 0.5f`) — a **literal** on
/// that line, not a constant of `RaiderConstants`.
pub const THORNS_REPLY_FACTOR: TunedF = TunedF::new(
    0.5,
    "api/entity/mobs/AbstractEntityMinecoloniesRaider.java:464",
);

/// `COLL_THRESHOLD`'s sibling: the box `AABB.ofSize(position(), 20, 5, 20)`
/// (`Monster:299`) — 20 blocks across x and z, **5** across y, which is why a raider
/// above a roof does not teach the ones below it.
pub const THREAT_BROADCAST_SIZE: [Tuned; 3] = [
    Tuned::new(
        20,
        "api/entity/mobs/AbstractEntityMinecoloniesMonster.java:299",
    ),
    Tuned::new(5, "api/entity/mobs/AbstractEntityMinecoloniesMonster.java:299"),
    Tuned::new(
        20,
        "api/entity/mobs/AbstractEntityMinecoloniesMonster.java:299",
    ),
];

/// `monster.threatTable.addThreat(attacker, 0)` (`:301`): the gift a neighbour gets is
/// **zero** — a sighting, not a hit. The hit itself is added by the mob that took it
/// (`:304`).
pub const BROADCAST_THREAT: i32 = 0;

// ---------------------------------------------------------------------------
// 2. Who caused the blow (Raider:428, Monster:290, :295)
// ---------------------------------------------------------------------------

/// What caused a blow, as the two `hurt` methods ask it.
///
/// The caller classifies before calling: Java asks
/// `damageSource.getEntity() instanceof X`, and the port has no
/// `DamageSource.getEntity()` — its `HurtSource` carries the **ids**
/// (`entity/health.rs:174-184`: `causing`, `direct`). Resolving one of those ids to a
/// handle and then to a kind is `EntityRef::kind` (`handle:EntityRef::kind`) plus the
/// 36 rows of [`super::types`], which is a host read and stays with the caller; the
/// classification itself is the enum below, so the rule is testable without a world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the five answers the two Java methods test for
pub enum Attacker {
    /// `damageSource.getEntity() == null`: falling, fire, lava, the void, a cactus.
    Nobody,
    /// `instanceof FakePlayer` (`Raider:428`). A fake player is a `Player` **and** a
    /// `LivingEntity`, so Java names it first: it takes the environmental branch.
    FakePlayer,
    /// One of this mod's own monsters (`instanceof AbstractEntityMinecoloniesMonster`,
    /// `Monster:290`).
    Monster,
    /// `instanceof Player` (`:460`) — the only attacker the scaling and the thorns
    /// apply to.
    Player,
    /// Any other `LivingEntity`: a guard, a citizen, a vanilla mob, an arrow's shooter
    /// that is not a player.
    Living,
}

impl Attacker {
    /// Whether the blow takes Java's **environmental** branch (`Raider:428`):
    /// `!(getEntity() instanceof LivingEntity) || getEntity() instanceof FakePlayer`.
    pub const fn is_environment(self) -> bool {
        matches!(self, Attacker::Nobody | Attacker::FakePlayer)
    }

    /// Whether `damageSource.getEntity() instanceof LivingEntity` (`Monster:295`) —
    /// the question the threat bookkeeping is guarded by. A fake player passes it,
    /// and Java then hands it to `ThreatTable.addThreat`, which refuses it there
    /// (`ThreatTable.java:64-67`).
    pub const fn is_living(self) -> bool {
        !matches!(self, Attacker::Nobody)
    }
}

// ---------------------------------------------------------------------------
// 3. The environmental state (Raider:119, :124, :430-450)
// ---------------------------------------------------------------------------

/// The two fields `Raider.hurt` reads and writes across ticks: the spawn immunity and
/// the cooldown. [`super::life::Life`] owns one and counts it down (`:289-292`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Environment {
    /// `tempEnvDamageImmunity` (`:124`), true at spawn and cleared by
    /// `RaiderWalkAI` when the raid reaches `PROGRESSING` (`:74` of that file).
    temp_immunity: bool,
    /// `envDmgCooldown` (`:119`).
    cooldown: i32,
}

impl Environment {
    /// At spawn: immune (`:124`), no cooldown (`:119`).
    pub const fn new() -> Environment {
        Environment {
            temp_immunity: true,
            cooldown: 0,
        }
    }

    /// `tempEnvDamageImmunity`.
    pub const fn temp_immunity(&self) -> bool {
        self.temp_immunity
    }

    /// `setTempEnvDamageImmunity` (`:520-523`).
    pub fn set_temp_immunity(&mut self, immunity: bool) {
        self.temp_immunity = immunity;
    }

    /// The ticks left on `envDmgCooldown` (`:119`).
    pub const fn cooldown(&self) -> i32 {
        self.cooldown
    }

    /// `if (envDmgCooldown > 0) envDmgCooldown--;` (`:289-292`), once per tick.
    pub fn tick(&mut self) {
        if self.cooldown > 0 {
            self.cooldown -= 1;
        }
    }

    /// Whether an environmental blow is refused, and why (`:430-447`).
    ///
    /// Java's order: the spawn immunity (`:430-433`), the cooldown (`:435-438`), then
    /// the health floor (`:440-447`). The floor is [`stats::env_damage_refused`] —
    /// `min(difficulty / 10 + 0.2, 0.6)` against `(health - damage) / max_health`,
    /// armour and every reduction deliberately ignored (`:442`'s comment says so) —
    /// and that function compares in `f32` because Java compares two `float`s there
    /// (`:440`, `:443`, `:444`, `:489`). The width matters: see its doc.
    pub fn refuse(&self, incoming: &Incoming) -> Option<Refusal> {
        if self.temp_immunity {
            return Some(Refusal::TempImmunity);
        }
        if self.cooldown > 0 {
            return Some(Refusal::EnvCooldown);
        }
        if stats::env_damage_refused(
            incoming.difficulty,
            incoming.health,
            incoming.damage,
            incoming.max_health,
        ) {
            return Some(Refusal::EnvFloor);
        }
        None
    }

    /// `envDmgCooldown = ENV_DAMAGE_COOLDOWN;` (`:449`), the write Java makes when it
    /// lets an environmental blow through.
    pub fn accept(&mut self) {
        self.cooldown = ENV_DAMAGE_COOLDOWN.value as i32;
    }
}

impl Default for Environment {
    fn default() -> Self {
        Environment::new()
    }
}

// ---------------------------------------------------------------------------
// 4. One incombing blow, as the two `hurt` methods read it
// ---------------------------------------------------------------------------

/// Everything the two `hurt` methods read off a blow, written down once.
///
/// The four facts Java reads from the entities (`getHealth`, `getMaxHealth`,
/// `difficulty`, the attacker's own health for the threat gift) are inputs for the
/// same reason the draws are: a rule that reads a level cannot be tested without one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Incoming {
    /// Who caused it — see [`Attacker`].
    pub attacker: Attacker,
    /// The causing entity's id, which is the key `ThreatTable` files a target under
    /// (`EntityId`, `entity_ai/threat.rs:110`). Zero for [`Attacker::Nobody`], where
    /// Java has no entity to file.
    pub attacker_id: EntityId,
    /// `damage`, the argument of `hurt` (`:426`, `:288`).
    pub damage: f64,
    /// `getHealth()` of the raider taking it (`:443`).
    pub health: f64,
    /// `getMaxHealth()` of the same (`:443`).
    pub max_health: f64,
    /// The raider's raid difficulty (`:134`), the number the floor is computed from
    /// (`:440`).
    pub difficulty: f64,
    /// `EnchantmentHelper.getItemEnchantmentLevel(ModEnchants.raiderDamage.get(),
    /// ((Player) source).getMainHandItem())` (`:467`): `0` for an unenchanted weapon.
    pub enchant_level: u32,
    /// `random.nextInt(THORNS_CHANCE)` (`:462`), drawn by the caller — Java draws it
    /// only when the damage is above 30.
    pub thorns_roll: i32,
    /// `attacker.blockPosition()`, the third argument of `ThreatTable.addThreat`
    /// (`ThreatTable.java:86`).
    pub attacker_pos: Pos,
    /// `attacker.getHealth()`, its fifth (`:87`).
    pub attacker_health: f32,
    /// `attacker.getMaxHealth()`, its sixth (`:87`).
    pub attacker_max_health: f32,
}

/// Why a blow did not land, named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this module's own refusal set, closed on purpose
pub enum Refusal {
    /// `Monster:290-293` — `damageSource.getEntity() instanceof
    /// AbstractEntityMinecoloniesMonster`: a raider does not wound a raider.
    MonsterAttacker,
    /// `:430-433` — the temporary immunity after the spawn.
    TempImmunity,
    /// `:435-438` — the 30-tick cooldown on environmental damage.
    EnvCooldown,
    /// `:444-447` — the blow would take the raider under its health floor for
    /// environmental damage.
    EnvFloor,
}

impl Refusal {
    /// The refusal's name, for a log line or a test.
    pub const fn name(self) -> &'static str {
        match self {
            Refusal::MonsterAttacker => "monster_attacker",
            Refusal::TempImmunity => "temp_immunity",
            Refusal::EnvCooldown => "env_cooldown",
            Refusal::EnvFloor => "env_floor",
        }
    }
}

/// What a blow did.
#[derive(Clone, Copy, Debug, PartialEq)]
// exhaustive: the two answers Java's boolean `hurt` gives, plus what it writes on the way
pub enum Outcome {
    /// `return false` (`:432`, `:437`, `:446`, `:292`).
    Refused(Refusal),
    /// `super.hurt(source, amount)` — this much really lands.
    Lands {
        /// What the engine is asked for (`:473`, `:477`).
        amount: f64,
        /// The blow the attacker takes back (`:464`), `damage * 0.5` of the **original**
        /// blow, as `minecraft:thorns`.
        thorns: Option<f64>,
        /// The value passed to `ThreatTable.addThreat` (`:304`): `(int)` of
        /// [`Outcome::Lands::amount`], truncated toward zero exactly as Java's cast
        /// does. `0` when there was no living attacker to teach.
        threat: i32,
        /// Whether Java also taught the neighbourhood (`:299-303`):
        /// [`broadcast_needed`]. The caller is the one that can enumerate them — see
        /// [`threat_box`] for the box, and `MANQUANT.md` M-17 for why this file stops
        /// at the decision.
        broadcast: bool,
        /// Whether the raider's colony has a campfire raid to put out
        /// (`:453-457`: `((IColonyCampFireRaidEvent) event).setCampFireTime(0)`).
        /// Presence, not ported: `MANQUANT.md` M-16.
        campfire: bool,
    },
}

impl Outcome {
    /// The amount that lands, or `None` for a refused blow.
    pub const fn amount(&self) -> Option<f64> {
        match self {
            Outcome::Refused(_) => None,
            Outcome::Lands { amount, .. } => Some(*amount),
        }
    }

    /// The refusal, if it was one.
    pub const fn refusal(&self) -> Option<Refusal> {
        match self {
            Outcome::Refused(refusal) => Some(*refusal),
            Outcome::Lands { .. } => None,
        }
    }
}

// ---------------------------------------------------------------------------
// 5. `Raider.hurt` then `Monster.hurt` (Raider:425-478, Monster:287-313)
// ---------------------------------------------------------------------------

/// One blow on a **raid** raider: `Raider.hurt` (`:425-478`), which ends in
/// `super.hurt` — `Monster.hurt` (`:287-313`) — so both are here and in Java's order.
///
/// The branch Java takes is decided by the attacker alone:
///
/// | attacker | Java | what happens |
/// |---|---|---|
/// | none, fake player | `:428-450` | the environmental floor, the cooldown, and `super.hurt(source, damage)` |
/// | any living | `:451-475` | the campfire is put out (`:453-457`); a **player** adds thorns (`:462-465`) and the scaled amount (`:469-473`); everything else goes through unchanged |
/// | a monster | `:290-293`, reached through `super.hurt` | refused |
///
/// `table` is the raider's own `ThreatTable`, which `crate::entity_ai::threat` owns;
/// `moment` is the reading of the carrier and the level clock that table wants
/// (`threat.rs`'s `Moment`).
pub fn hurt(
    environment: &mut Environment,
    incoming: &Incoming,
    table: &mut ThreatTable,
    moment: &Moment,
) -> Outcome {
    let (amount, thorns, campfire) = if incoming.attacker.is_environment() {
        // `:428-450` — the environmental branch, then `:477`'s
        // `return super.hurt(damageSource, damage);`
        if let Some(refusal) = environment.refuse(incoming) {
            return Outcome::Refused(refusal);
        }
        environment.accept();
        (incoming.damage, None, false)
    } else if incoming.attacker == Attacker::Player {
        // `:460-474` — thorns, the enchantment read, then the scaled amount.
        (player_scaling(incoming), thorns_reply(incoming), true)
    } else {
        // `:451-457` then `:477` — the campfire, and the blow as it came.
        (incoming.damage, None, true)
    };
    bookkeeping(incoming, amount, thorns, campfire, table, moment)
}

/// One blow on a **camp** raider: `Monster.hurt` alone (`:287-313`), because no camp
/// class overrides `hurt` — measured, `grep -rn 'boolean hurt' api/entity/mobs/` finds
/// the two abstract classes and no camp one.
pub fn monster_hurt(
    incoming: &Incoming,
    table: &mut ThreatTable,
    moment: &Moment,
) -> Outcome {
    bookkeeping(incoming, incoming.damage, None, false, table, moment)
}

/// `Monster.hurt` (`:287-313`) after the amount is known: the monster refusal, the
/// neighbourhood, and the threat.
///
/// Java's order: a monster attacker is refused **before** anything is written
/// (`:290-293`); a living attacker this raider does not know yet teaches every monster
/// in [`threat_box`] a threat of zero (`:297-303`); then this raider records
/// `(int) damage` (`:304`).
fn bookkeeping(
    incoming: &Incoming,
    amount: f64,
    thorns: Option<f64>,
    campfire: bool,
    table: &mut ThreatTable,
    moment: &Moment,
) -> Outcome {
    // `:290-293` — `if (damageSource.getEntity() instanceof
    // AbstractEntityMinecoloniesMonster) return false;`
    if incoming.attacker == Attacker::Monster {
        return Outcome::Refused(Refusal::MonsterAttacker);
    }
    let mut threat = 0;
    let mut broadcast = false;
    if incoming.attacker.is_living() {
        // `:297` — `if (threatTable.getThreatFor(attacker) == -1)`.
        broadcast = broadcast_needed(table, incoming.attacker_id);
        // `:304` — `threatTable.addThreat(attacker, (int) damage)`.
        threat = threat_gain(amount);
        let hit = Hit {
            id: incoming.attacker_id,
            pos: incoming.attacker_pos,
            health: incoming.attacker_health,
            max_health: incoming.attacker_max_health,
            fake_player: incoming.attacker == Attacker::FakePlayer,
            threat,
        };
        // Java ignores the table's answer; a fake player is refused inside
        // (`ThreatTable.java:64-67`) and the hit is otherwise always taken.
        let _ = table.add_threat(&hit, moment);
    }
    Outcome::Lands {
        amount,
        thorns,
        threat,
        broadcast,
        campfire,
    }
}

/// `(int) damage`: Java's cast, which truncates toward zero and saturates where Rust
/// does (`NaN` to `0`). A blow of 7.9 teaches 7.
pub fn threat_gain(amount: f64) -> i32 {
    amount as i32
}

/// `if (threatTable.getThreatFor(attacker) == -1)` (`:297`): the neighbourhood is told
/// when this raider does **not** know the attacker yet.
///
/// `-1` is two states in Java: no entry at all, and an entry parked at
/// `INVALID_THREAT` by `markInvalidTarget` (`ThreatTable.java:249-251`) — Java cannot
/// tell them apart and teaches the neighbourhood in both cases. The port's
/// [`ThreatTable::threat_of`] answers `Option`, so both are read here on purpose.
pub fn broadcast_needed(table: &ThreatTable, attacker: EntityId) -> bool {
    match table.threat_of(attacker) {
        None => true,
        Some(threat) => threat == INVALID_THREAT,
    }
}

/// `AABB.ofSize(position(), 20, 5, 20)` (`:299`): the box the neighbourhood is
/// searched in, as `(min, max)`.
///
/// `AABB.ofSize` centres the box on the position — unlike the aura's
/// `expandTowards` (`super::life::aura_box`), which only grows the maximum corner.
pub fn threat_box(center: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let half = [
        THREAT_BROADCAST_SIZE[0].value as f64 / 2.0,
        THREAT_BROADCAST_SIZE[1].value as f64 / 2.0,
        THREAT_BROADCAST_SIZE[2].value as f64 / 2.0,
    ];
    (
        [center[0] - half[0], center[1] - half[1], center[2] - half[2]],
        [center[0] + half[0], center[1] + half[1], center[2] + half[2]],
    )
}

// ---------------------------------------------------------------------------
// 6. The two numbers the player's blow reads
// ---------------------------------------------------------------------------

/// `Math.max(damage, (damage - min(damage, 7)) + min(damage, 7) * 0.03 *
/// getMaxHealth() * (1 + level / 5))` (`:469-473`), which is
/// [`stats::scaled_damage`] — T1 owns the arithmetic and its two properties: the port
/// never **lowers** a blow, and the scaling is capped at seven points *scaled*, not
/// seven points dealt.
pub fn player_scaling(incoming: &Incoming) -> f64 {
    stats::scaled_damage(incoming.damage, incoming.max_health, incoming.enchant_level)
}

/// The blow a player takes back (`:462-465`):
/// `damage > 30 && random.nextInt(5) == 0` → `source.hurt(thorns(this), damage * 0.5f)`.
///
/// `thorns_roll` is the caller's `random.nextInt(5)`; Java draws it only when the
/// damage is above the threshold, which is why the draw belongs to the caller and the
/// threshold to this function.
///
/// The reply's damage type is `minecraft:thorns` (`:464`, `damageSources().thorns`),
/// a vanilla type — the caller passes it to `EntityRef::hurt`
/// (`host/entities.rs:609-619`) with the raider as both `direct` and `causing`.
pub fn thorns_reply(incoming: &Incoming) -> Option<f64> {
    if incoming.damage > MIN_THORNS_DAMAGE.value as f64 && incoming.thorns_roll == 0 {
        return Some(incoming.damage * THORNS_REPLY_FACTOR.value);
    }
    None
}

// ---------------------------------------------------------------------------
// 7. Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::constants::{
        ENV_DAMAGE_MIN_HEALTH_BASE, ENV_DAMAGE_MIN_HEALTH_CAP, HP_PERCENT_PER_DMG,
        MAX_SCALED_DAMAGE,
    };
    use crate::entity_ai::threat::Seen;

    /// A blow of `damage` from `attacker` on a raider at difficulty `difficulty` with
    /// `health` of `max_health` left. The attacker is entity 42, standing at
    /// `[10, 64, 20]`.
    fn blow(
        attacker: Attacker,
        damage: f64,
        health: f64,
        max_health: f64,
        difficulty: f64,
    ) -> Incoming {
        Incoming {
            attacker,
            attacker_id: EntityId(42),
            damage,
            health,
            max_health,
            difficulty,
            enchant_level: 0,
            // The lucky side of the draw, so a thorns assertion is about the threshold
            // and not about the roll. A test that wants `None` sets it to 1.
            thorns_roll: 0,
            attacker_pos: Pos::new(10, 64, 20),
            attacker_health: 20.0,
            attacker_max_health: 20.0,
        }
    }

    fn fresh_table() -> ThreatTable {
        ThreatTable::new(EntityId(1_000))
    }

    fn moment() -> Moment {
        Moment::new(Pos::new(0, 64, 0), 500)
    }

    /// A raider of 20 health at difficulty 1.0 — the floor is
    /// `min(1/10 + 0.2, 0.6)` = 0.3, so a blow that would leave less than 30 % is
    /// refused.
    fn healthy() -> Incoming {
        blow(Attacker::Nobody, 4.0, 20.0, 20.0, 1.0)
    }

    // -- the environmental floor (Raider:430-450) --------------------------

    #[test]
    fn an_environmental_blow_below_the_floor_is_refused_and_one_above_it_passes() {
        // `:443-447` — `healthLeftPercent = (health - damage) / maxHealth`, refused
        // when `minimumHealthPct > healthLeftPercent`.
        let mut environment = Environment::new();
        environment.set_temp_immunity(false);

        // 30 % of 20 is 6: a blow of 15 leaves 5 (25 %) and is refused; a blow of 14
        // leaves 6 (30 %) and is accepted, because Java's test is `>`, not `>=`.
        let below = blow(Attacker::Nobody, 15.0, 20.0, 20.0, 1.0);
        assert_eq!(
            environment.refuse(&below),
            Some(Refusal::EnvFloor),
            "25 % left is under the 30 % floor"
        );
        let at = blow(Attacker::Nobody, 14.0, 20.0, 20.0, 1.0);
        assert_eq!(environment.refuse(&at), None, "exactly 30 % is allowed");

        // The same two cases at difficulty 4.0, where the floor is 0.6: 8 health left
        // of 20 (40 %) is refused, 12 (60 %) passes.
        let hard_below = blow(Attacker::Nobody, 12.0, 20.0, 20.0, 4.0);
        assert_eq!(environment.refuse(&hard_below), Some(Refusal::EnvFloor));
        let hard_at = blow(Attacker::Nobody, 8.0, 20.0, 20.0, 4.0);
        assert_eq!(environment.refuse(&hard_at), None);
        assert_eq!(Refusal::EnvFloor.name(), "env_floor");
    }

    #[test]
    fn the_spawn_immunity_comes_before_the_cooldown_which_comes_before_the_floor() {
        // `:430-447` — three guards in this order, and each one answers on its own.
        let mut environment = Environment::new();
        assert!(environment.temp_immunity(), "`:124` starts immune");
        assert_eq!(
            environment.refuse(&healthy()),
            Some(Refusal::TempImmunity)
        );
        environment.set_temp_immunity(false);
        environment.accept();
        assert_eq!(environment.cooldown(), 30, "`:449`");
        assert_eq!(environment.refuse(&healthy()), Some(Refusal::EnvCooldown));
        for _ in 0..30 {
            environment.tick();
        }
        assert_eq!(environment.cooldown(), 0, "`:289-292` counts down");
        assert_eq!(environment.refuse(&healthy()), None, "and the floor now decides");
        assert_eq!(Refusal::TempImmunity.name(), "temp_immunity");
        assert_eq!(Refusal::EnvCooldown.name(), "env_cooldown");
        assert_eq!(ENV_DAMAGE_COOLDOWN.value, 30);
    }

    #[test]
    fn an_accepted_environmental_blow_sets_the_thirty_tick_cooldown() {
        // `:449` — the write happens only when the blow is allowed.
        let mut environment = Environment::new();
        environment.set_temp_immunity(false);
        let mut table = fresh_table();
        let outcome = hurt(&mut environment, &healthy(), &mut table, &moment());
        assert_eq!(
            outcome,
            Outcome::Lands {
                amount: 4.0,
                thorns: None,
                threat: 0,
                broadcast: false,
                campfire: false,
            }
        );
        assert_eq!(environment.cooldown(), 30);
        // A second blow in the same tick is refused by the cooldown, and the first one
        // did not teach anything: no attacker to record.
        assert_eq!(
            hurt(&mut environment, &healthy(), &mut table, &moment()),
            Outcome::Refused(Refusal::EnvCooldown)
        );
        assert!(table.is_empty());
    }

    #[test]
    fn a_fake_player_takes_the_environmental_branch() {
        // `Raider:428` — `getEntity() instanceof FakePlayer` joins the
        // `!(getEntity() instanceof LivingEntity)` half, even though a fake player is
        // both a player and a living entity.
        assert!(Attacker::FakePlayer.is_environment());
        assert!(Attacker::Nobody.is_environment());
        assert!(!Attacker::Player.is_environment());
        assert!(!Attacker::Living.is_environment());
        assert!(!Attacker::Monster.is_environment());
        assert!(Attacker::FakePlayer.is_living(), "`Monster:295` still sees a LivingEntity");
        assert!(!Attacker::Nobody.is_living());

        let mut environment = Environment::new();
        environment.set_temp_immunity(false);
        let mut table = fresh_table();
        let outcome = hurt(
            &mut environment,
            &blow(Attacker::FakePlayer, 4.0, 20.0, 20.0, 1.0),
            &mut table,
            &moment(),
        );
        assert_eq!(outcome.amount(), Some(4.0), "the environmental branch, not scaling");
        assert_eq!(environment.cooldown(), 30);
    }

    // -- the player's blow (Raider:459-473) -------------------------------

    #[test]
    fn a_player_blow_is_converted_to_a_share_of_health() {
        // `:469-473` — only the first seven points scale, to 3 % of max health each,
        // and never below the blow itself.
        let mut environment = Environment::new();
        environment.set_temp_immunity(false);
        let mut table = fresh_table();
        // 7 damage on a 400-health raider: 7 * 0.03 * 400 = 84.
        let outcome = hurt(
            &mut environment,
            &blow(Attacker::Player, 7.0, 400.0, 400.0, 1.0),
            &mut table,
            &moment(),
        );
        let amount = outcome.amount().expect("a player's blow always lands");
        assert!((amount - 84.0).abs() < 1e-9, "{amount} is 7 * 0.03 * 400");
        // A blow of 2 on 400 health is **raised**, not kept: `min(2, 7) = 2`, then
        // `(2 - 2) + 2 * 0.03 * 400 = 24`, and `Math.max(2, 24)` answers 24
        // (`:470-472`). The outer `Math.max` is not a floor for small blows.
        let small = hurt(
            &mut environment,
            &blow(Attacker::Player, 2.0, 400.0, 400.0, 1.0),
            &mut table,
            &moment(),
        );
        assert_eq!(small.amount(), Some(24.0), "2 * 0.03 * 400 = 24");
        // What the `Math.max` really protects: a small health pool. 7 damage on a
        // raider of 10 health scales to `7 * 0.03 * 10 = 2.1`, and the blow lands as
        // the 7 the player threw — the port never **lowers** a blow.
        let tiny = hurt(
            &mut environment,
            &blow(Attacker::Player, 7.0, 10.0, 10.0, 1.0),
            &mut table,
            &moment(),
        );
        assert_eq!(tiny.amount(), Some(7.0), "max(7, 2.1) is 7");
        // And the environmental branch does not do this at all.
        let environmental = hurt(
            &mut environment,
            &blow(Attacker::Nobody, 7.0, 400.0, 400.0, 1.0),
            &mut table,
            &moment(),
        );
        assert_eq!(
            environmental.amount(),
            Some(7.0),
            "`:477` passes the damage through untouched"
        );
        assert_eq!(MAX_SCALED_DAMAGE.value, 7);
    }

    #[test]
    fn the_enchantment_of_the_players_weapon_scales_what_it_scales() {
        // `:472` — `* (1 + level / 5)`, read through `items::enchant`, whose factor is
        // an `f32`: 1.2 is 1.2000000476837158 there, hence the tolerance.
        let incoming = Incoming {
            enchant_level: 1,
            ..blow(Attacker::Player, 7.0, 400.0, 400.0, 1.0)
        };
        let scaled = player_scaling(&incoming);
        assert!((scaled - 100.8).abs() < 1e-4, "{scaled} is 84 * 1.2");
        assert!((stats::enchant_factor(0) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn thorns_answer_one_blow_in_five_and_only_above_thirty() {
        // `:462` — `damage > MIN_THORNS_DAMAGE && random.nextInt(THORNS_CHANCE) == 0`,
        // and the reply is `damage * 0.5f` (`:464`) — exactly, not approximately.
        let at_threshold = blow(Attacker::Player, 30.0, 100.0, 100.0, 1.0);
        assert_eq!(thorns_reply(&at_threshold), None, "30 is not above 30");
        let just_over = blow(Attacker::Player, 30.0 + 0.5, 100.0, 100.0, 1.0);
        assert_eq!(thorns_reply(&just_over), Some(15.25));

        let big = blow(Attacker::Player, 40.0, 100.0, 100.0, 1.0);
        assert_eq!(thorns_reply(&big), Some(20.0), "exactly half");
        let unlucky = Incoming {
            thorns_roll: 1,
            ..big
        };
        assert_eq!(thorns_reply(&unlucky), None, "roll 1 of 5 answers nothing");
        let lucky = Incoming {
            thorns_roll: 0,
            ..big
        };
        assert_eq!(thorns_reply(&lucky), Some(20.0));
        assert_eq!(THORNS_CHANCE.value, 5);
        assert_eq!(MIN_THORNS_DAMAGE.value, 30);
        assert_eq!(THORNS_REPLY_FACTOR.value, 0.5);
        // Every fifth blow answers, over the five possible rolls.
        let answered = (0..THORNS_CHANCE.value as i32)
            .filter(|roll| {
                thorns_reply(&Incoming {
                    thorns_roll: *roll,
                    ..big
                })
                .is_some()
            })
            .count();
        assert_eq!(answered, 1);
    }

    #[test]
    fn thorns_and_scaling_happen_on_the_same_blow() {
        // `:462-473` — Java does not choose: a player's hit above 30 both answers with
        // thorns and lands as a share of health.
        let mut environment = Environment::new();
        environment.set_temp_immunity(false);
        let mut table = fresh_table();
        let incoming = Incoming {
            thorns_roll: 0,
            ..blow(Attacker::Player, 40.0, 400.0, 400.0, 1.0)
        };
        let outcome = hurt(&mut environment, &incoming, &mut table, &moment());
        match outcome {
            Outcome::Lands {
                amount,
                thorns,
                campfire,
                ..
            } => {
                // 40 - 7 = 33 passes through, 7 * 0.03 * 400 = 84 scales, so 117.
                assert!((amount - 117.0).abs() < 1e-9, "{amount}");
                assert_eq!(thorns, Some(20.0));
                assert!(campfire, "`:453-457` runs for every living attacker");
            }
            other => panic!("a player's blow lands: {other:?}"),
        }
    }

    // -- the monster's rules (Monster:287-313) ----------------------------

    #[test]
    fn a_monster_does_not_wound_a_monster() {
        // `Monster:290-293` — the refusal comes before the threat table is touched.
        let mut table = fresh_table();
        let incoming = blow(Attacker::Monster, 5.0, 20.0, 20.0, 1.0);
        assert_eq!(
            monster_hurt(&incoming, &mut table, &moment()),
            Outcome::Refused(Refusal::MonsterAttacker)
        );
        assert!(table.is_empty(), "nothing was recorded");
        // A raid raider refuses it too, from the same line, reached through
        // `super.hurt`.
        let mut environment = Environment::new();
        environment.set_temp_immunity(false);
        assert_eq!(
            hurt(&mut environment, &incoming, &mut table, &moment()),
            Outcome::Refused(Refusal::MonsterAttacker)
        );
        assert_eq!(
            environment.cooldown(),
            0,
            "a monster's blow is not environmental: no cooldown was written"
        );
        assert_eq!(Refusal::MonsterAttacker.name(), "monster_attacker");
    }

    #[test]
    fn the_first_blow_teaches_the_neighbourhood_and_the_second_does_not() {
        // `Monster:297-305` — `if (getThreatFor(attacker) == -1)` broadcast zero, then
        // `addThreat(attacker, (int) damage)` on this raider.
        let mut table = fresh_table();
        let incoming = blow(Attacker::Living, 6.0, 20.0, 20.0, 1.0);
        let first = monster_hurt(&incoming, &mut table, &moment());
        match first {
            Outcome::Lands {
                threat, broadcast, ..
            } => {
                assert_eq!(threat, 6, "`(int) 6.0`");
                assert!(broadcast, "this raider did not know the attacker");
            }
            other => panic!("a living attacker lands: {other:?}"),
        }
        // The table knows it now (the gift plus the hit), so the next blow is silent.
        let id = incoming.attacker_id;
        assert!(table.threat_of(id).is_some());
        let second = monster_hurt(&incoming, &mut table, &moment());
        assert!(matches!(
            second,
            Outcome::Lands {
                broadcast: false,
                ..
            }
        ));
        // And the table really gained the threat the outcome announced.
        let gained = table.threat_of(id).expect("the entry exists");
        assert!(gained >= 6, "the hit is at least its own damage: {gained}");
    }

    #[test]
    fn a_parked_target_is_taught_again_because_java_reads_minus_one_as_unknown() {
        // `ThreatTable.java:249-251` parks an entry at -1 and `getThreatFor` answers
        // that same -1 for a target it has never seen, so `Monster:297` fires for both.
        let mut table = fresh_table();
        let incoming = blow(Attacker::Living, 6.0, 20.0, 20.0, 1.0);
        monster_hurt(&incoming, &mut table, &moment());
        let id = incoming.attacker_id;
        assert!(!broadcast_needed(&table, id), "known: silent");
        let seen = [Seen::live(id, Pos::new(10, 64, 20), 400.0)];
        table
            .mark_invalid_target(&seen)
            .expect("the target is alive and was not parked yet");
        assert_eq!(table.threat_of(id), Some(INVALID_THREAT), "parked at -1");
        assert!(broadcast_needed(&table, id), "`== -1` again: teach again");
        assert!(broadcast_needed(&table, EntityId(77)), "never seen: teach");
    }

    #[test]
    fn a_fake_player_is_refused_by_the_table_but_still_reaches_it() {
        // `Monster:295` lets a fake player in — it is a `LivingEntity` — and
        // `ThreatTable.java:64-67` refuses it there. Java's `hurt` does not care.
        let mut table = fresh_table();
        let incoming = blow(Attacker::FakePlayer, 6.0, 20.0, 20.0, 1.0);
        let mut environment = Environment::new();
        environment.set_temp_immunity(false);
        let outcome = hurt(&mut environment, &incoming, &mut table, &moment());
        assert_eq!(outcome.amount(), Some(6.0), "the environmental branch's amount");
        assert!(table.is_empty(), "the table refused the fake player");
        assert_eq!(threat_gain(6.0), 6);
    }

    #[test]
    fn the_threat_is_the_scaled_amount_truncated_toward_zero() {
        // `:304` is `(int) damage` of what `super.hurt` received, which for a player's
        // blow is the **scaled** number (`:473`), not the blow.
        let mut environment = Environment::new();
        environment.set_temp_immunity(false);
        let mut table = fresh_table();
        let incoming = blow(Attacker::Player, 7.0, 400.0, 400.0, 1.0);
        let outcome = hurt(&mut environment, &incoming, &mut table, &moment());
        match outcome {
            Outcome::Lands { threat, amount, .. } => {
                assert!((amount - 84.0).abs() < 1e-9, "{amount}");
                // The threat is `(int)` of that amount, not of the 7 the player threw.
                // The unit test does not pin the integer: Java computes this in `float`
                // and the port in `f64` (`stats.rs` §4), so a last-bit difference would
                // be a difference between the two languages, not a port bug.
                assert_eq!(threat, threat_gain(amount));
                assert!(threat >= 83 && threat <= 84, "{threat}");
                assert_ne!(threat, 7, "the threat is the scaled blow");
            }
            other => panic!("{other:?}"),
        }
        // Java's cast truncates: 7.9 teaches 7, 0.5 teaches 0.
        assert_eq!(threat_gain(7.9), 7);
        assert_eq!(threat_gain(0.5), 0);
    }

    #[test]
    fn the_neighbourhood_box_is_five_blocks_tall_and_twenty_wide() {
        // `Monster:299` — `AABB.ofSize(position(), 20, 5, 20)`, centred.
        let (min, max) = threat_box([10.0, 64.0, -7.0]);
        assert_eq!(min, [0.0, 61.5, -17.0]);
        assert_eq!(max, [20.0, 66.5, 3.0]);
        assert_eq!(THREAT_BROADCAST_SIZE[1].value, 5, "five tall, not five wide");
        assert_eq!(BROADCAST_THREAT, 0, "`Monster:301` gifts zero");
    }

    #[test]
    fn a_camp_raider_has_no_environmental_floor_and_no_scaling() {
        // A camp class extends `AbstractEntityMinecoloniesMonster`, which has no
        // `hurt` of its own beyond `Monster:287-313`: no immunity, no cooldown, no
        // floor, no thorns — only the monster rules.
        let mut table = fresh_table();
        let incoming = blow(Attacker::Nobody, 4.0, 20.0, 20.0, 1.0);
        let outcome = monster_hurt(&incoming, &mut table, &moment());
        assert_eq!(
            outcome.amount(),
            Some(4.0),
            "nothing refuses a falling blow on a camp raider"
        );
        // And a player's 40-damage blow is not scaled there either.
        let mut table = fresh_table();
        let player = Incoming {
            thorns_roll: 0,
            ..blow(Attacker::Player, 40.0, 400.0, 400.0, 1.0)
        };
        match monster_hurt(&player, &mut table, &moment()) {
            Outcome::Lands { amount, thorns, campfire, .. } => {
                assert_eq!(amount, 40.0, "no scaling on a camp raider");
                assert_eq!(thorns, None, "no thorns either");
                assert!(!campfire, "the campfire rule is `Raider.hurt`'s only");
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_constants_are_the_ones_the_two_java_files_declare() {
        // The three numbers this file adds, each with its line, and the four T1 owns
        // which the scaled blow reads again here so a drift shows up in both places.
        assert_eq!(
            MIN_THORNS_DAMAGE.source,
            "api/entity/mobs/AbstractEntityMinecoloniesRaider.java:59"
        );
        assert_eq!(
            THORNS_CHANCE.source,
            "api/entity/mobs/AbstractEntityMinecoloniesRaider.java:64"
        );
        assert_eq!(
            ENV_DAMAGE_COOLDOWN.source,
            "api/entity/mobs/AbstractEntityMinecoloniesRaider.java:74"
        );
        assert_eq!(
            THREAT_BROADCAST_SIZE[0].source,
            "api/entity/mobs/AbstractEntityMinecoloniesMonster.java:299"
        );
        assert_eq!(HP_PERCENT_PER_DMG.value, 0.03);
        assert_eq!(MAX_SCALED_DAMAGE.value, 7);
        assert_eq!(ENV_DAMAGE_MIN_HEALTH_BASE.value, 0.2);
        assert_eq!(ENV_DAMAGE_MIN_HEALTH_CAP.value, 0.6);
    }
}
