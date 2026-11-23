//! The one arithmetic layer of the raider lot: what a raider's health, armour,
//! damage, follow range and walk speed are worth, and nothing else.
//!
//! Java reference: `api/entity/mobs/RaiderMobUtils.java:68-96` (the attribute
//! pass), `api/entity/mobs/AbstractEntityMinecoloniesMonster.java:243-252` (`initStatsFor`,
//! the three values every raider gets), `api/entity/mobs/AbstractEntityMinecoloniesRaider.java:443-473`
//! (the environmental floor and the scaled blow), and the nine `initStatsFor`
//! overrides the concrete raiders add (§2.5 of `GAP_RAIDS.md`).
//!
//! **This is a library, not an entity.** Nothing here reads a level, spawns a
//! mob, calls a hook, or imports `mod_api`: it takes the numbers Java takes —
//! a raid level (`int`), a difficulty (`double`), a variant — and returns the
//! attribute values. [`spawn_stats`] is called by `super::spawn::spawn_raiders`'
//! attribute pass, which is Java's `registerWithColony` → `setMobAttributes`
//! (`AbstractEntityMinecoloniesRaider.java:410`, `RaiderMobUtils.java:68-85`) —
//! **not** by `finalizeSpawn`, which only equips (`:376`) and which the raid
//! spawn path never even runs (`RAPPORT_T3.md` §7.1 measured that); T4 calls
//! [`env_damage_refused`] and [`scaled_damage`] from `hurt`; T5 reads the
//! combat walk through [`movement_speed`]. Every one of them gets the same
//! answer as Java because the arithmetic is Java's, including its two integer
//! divisions.
//!
//! **The three call sites, in order.** A raider's numbers are written down in
//! three places, and confusing them is the port's most likely bug:
//!
//! 1. `getDefaultAttributes` (`AbstractEntityMinecoloniesMonster.java:319-328`)
//!    sets `MOVEMENT_SPEED` and `FOLLOW_RANGE * 2` **once**, for all 36 types,
//!    with no difficulty at all. → [`follow_range`], and the base
//!    [`MOVEMENT_SPEED`] only.
//! 2. `setMobAttributes` (`RaiderMobUtils.java:68-85`) **overwrites** both from
//!    the colony's raider manager, and computes the health and damage inputs.
//!    → [`movement_speed`], [`base_health_for_raid_level`], [`attack_damage`].
//! 3. `initStatsFor` (`AbstractEntityMinecoloniesMonster.java:243-252`), then the
//!    subclass's override, writes `MAX_HEALTH`, `ARMOR` and the mod's own
//!    `mc_mob_damage`. → [`apply_variant`], and [`spawn_stats`] which runs 2 and
//!    3 in that order.
//!
//! **Why `f64` everywhere even where Java writes `float`.** Java's `float` is
//! used in the scaled blow (`:470-473`) and in the environmental floor
//! (`:486-490`). The port computes in `f64` and never stores a raider number as
//! `f32`: the wider type loses no `float` value, and the alternative is an
//! `as f32` in the middle of an expression whose result is a health, which is a
//! `double` in the attribute anyway. The 3 % scaling therefore needs no
//! tolerance of its own. The **one** place the port keeps the `f32` is the
//! enchantment factor: it is read from [`crate::items::enchant`], which already
//! computes it in `f32` because that is what Java's `(1 + level / 5)` is — and
//! 1.2 is 1.2000000476837158 there. Every test that crosses that factor uses a
//! `1e-6` tolerance for it; `RAPPORT_T1.md` §5 says so.
//!
//! **Two integer divisions, quoted because they are easy to get wrong.**
//! `raidLevel / DAMAGE_PER_X_RAID_LEVEL` (`RaiderMobUtils.java:79`) has two
//! `int` operands, so 399 raid levels give a bonus of **zero**, not 0.9975 —
//! [`raid_damage_step`] keeps that. And `raidLevel` itself is an `int`
//! (`IRaiderManager.java:136`), while the difficulty is a `double` (`:150`).

use super::constants::{
    ARMOR, ATTACK_DAMAGE, BARBARIAN_BASE_HEALTH, BARBARIAN_HEALTH_MULTIPLIER, BASE_NORSE_ARMOR,
    CHIEF_BONUS_ARMOR, DAMAGE_PER_X_RAID_LEVEL, ENV_DAMAGE_DIFFICULTY_DIVISOR,
    ENV_DAMAGE_MIN_HEALTH_BASE, ENV_DAMAGE_MIN_HEALTH_CAP, FOLLOW_RANGE, FOLLOW_RANGE_MULTIPLIER,
    HP_PERCENT_PER_DMG, MAX_RAID_LEVEL_DAMAGE, MAX_SCALED_DAMAGE, MOB_ATTACK_DAMAGE_MAX,
    MOB_ATTACK_DAMAGE_MIN, MOVEMENT_SPEED, NORSE_HEALTH_REDUCTION_FACTOR,
    SPEED_DIFFICULTY_THRESHOLD, SPEED_MULTIPLIER_OVER_2_4,
};

// ---------------------------------------------------------------------------
// 1. `setMobAttributes` — what the colony's difficulty decides (RaiderMobUtils:68-85)
// ---------------------------------------------------------------------------

/// `getHealthBasedOnRaidLevel` (`RaiderMobUtils.java:93-96`):
/// `max(BARBARIAN_BASE_HEALTH, BARBARIAN_BASE_HEALTH + raidLevel * 0.025)`.
///
/// Ten health at level 0, ten and a quarter of a point per level above it, and
/// **never below ten** — a negative level floors there too, because the floor is
/// a `Math.max` and not a clamp of the level.
pub fn health_for_raid_level(raid_level: i32) -> f64 {
    let base = BARBARIAN_BASE_HEALTH.v();
    base.max(base + raid_level as f64 * BARBARIAN_HEALTH_MULTIPLIER.v())
}

/// The `baseHealth` `setMobAttributes` passes to `initStatsFor`
/// (`RaiderMobUtils.java:82`): `getHealthBasedOnRaidLevel(raidLevel) * difficulty`.
///
/// This is a **product, not a floor**: at difficulty 0.5 a level-0 raider is
/// handed 5 health, and no rule puts it back to 10. The floor is on the raid
/// level, upstream.
pub fn base_health_for_raid_level(raid_level: i32, difficulty: f64) -> f64 {
    health_for_raid_level(raid_level) * difficulty
}

/// `min(raidLevel / 400, 3)` — the **integer** step of the damage bonus
/// (`RaiderMobUtils.java:79`).
///
/// Both operands are `int` in Java, so this is a truncating division: raid level
/// 399 answers 0, 400 answers 1, 1199 answers 2, 1200 answers 3, and everything
/// above answers 3. Java truncates toward zero and so does Rust's `/` on `i32`,
/// negative levels included.
pub fn raid_damage_step(raid_level: i32) -> i32 {
    let per_step = DAMAGE_PER_X_RAID_LEVEL.v() as i32;
    (raid_level / per_step).min(MAX_RAID_LEVEL_DAMAGE.v() as i32)
}

/// `ATTACK_DAMAGE + difficulty * min(raidLevel / 400, 3)`
/// (`RaiderMobUtils.java:76-79`).
///
/// The **base value** of the `mc_mob_damage` attribute. It is not clamped here:
/// see [`clamp_to_mob_damage_bounds`] for what the attribute answers once read.
pub fn attack_damage(difficulty: f64, raid_level: i32) -> f64 {
    ATTACK_DAMAGE.v() + difficulty * raid_damage_step(raid_level) as f64
}

/// What the `mc_mob_damage` attribute actually answers when read
/// (`RaiderMobUtils.java:45`: `new RangedAttribute("mc_mob_damage", 2.0, 1.0, 20)`).
///
/// A `RangedAttribute` stores the base value as written and sanitises it when it
/// computes its value, so a difficulty of 7 asks for `2.0 + 3 * 7 = 23` and the
/// mob hits for **20**. Both numbers are kept separate on purpose:
/// [`attack_damage`] is the base value Java writes, this is what the blow is
/// worth.
pub fn clamp_to_mob_damage_bounds(value: f64) -> f64 {
    value.clamp(MOB_ATTACK_DAMAGE_MIN.v(), MOB_ATTACK_DAMAGE_MAX.v())
}

/// `difficulty < 2.4 ? 0.25 : 0.25 * 1.2` (`RaiderMobUtils.java:72`).
///
/// The threshold is **strict**: 2.4 is already in the fast case, 2.399 is not.
/// Both 2.4 and 1.2 are literals on that line and not `RaiderConstants` fields,
/// which is why [`SPEED_DIFFICULTY_THRESHOLD`] and [`SPEED_MULTIPLIER_OVER_2_4`]
/// exist instead of reusing `BONUS_SPEED` (same number, different rule).
pub fn movement_speed(difficulty: f64) -> f64 {
    if difficulty < SPEED_DIFFICULTY_THRESHOLD.v() {
        MOVEMENT_SPEED.v()
    } else {
        MOVEMENT_SPEED.v() * SPEED_MULTIPLIER_OVER_2_4.v()
    }
}

/// `FOLLOW_RANGE * 2` (`RaiderMobUtils.java:71`, and the same product at
/// `AbstractEntityMinecoloniesMonster.java:326`): **70** blocks, for every
/// raider and at every difficulty.
///
/// The two call sites are not redundant: the attribute line sets 70 for all 36
/// types, and `setMobAttributes` sets it again. Neither reads the difficulty, so
/// this function takes no argument — adding one would invent a rule.
pub fn follow_range() -> f64 {
    FOLLOW_RANGE.v() * FOLLOW_RANGE_MULTIPLIER.v()
}

// ---------------------------------------------------------------------------
// 2. `initStatsFor` — the base rule (Monster:243-252) and the nine overrides
// ---------------------------------------------------------------------------

/// What `initStatsFor` writes onto a raider
/// (`AbstractEntityMinecoloniesMonster.java:243-252`), plus what the override
/// in the concrete class overwrites.
///
/// Three attributes, and that is all: `mc_mob_damage`, `ARMOR`, `MAX_HEALTH`.
/// Java then calls `setHealth(getMaxHealth())`, so the *current* health of a
/// fresh raider is `max_health` — [`SpawnStats`] therefore has no separate health
/// field; a raider that has taken a blow is T4's business.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InitStats {
    /// `Attributes.MAX_HEALTH`.
    pub max_health: f64,
    /// `Attributes.ARMOR`.
    pub armor: f64,
    /// `RaiderMobUtils.MOB_ATTACK_DAMAGE`, the mod's own attribute.
    pub attack_damage: f64,
}

/// `difficulty * ARMOR` (`AbstractEntityMinecoloniesMonster.java:247`): the
/// armour of every raider that does not override it.
///
/// It is the base rule's value, and a variant **replaces** it rather than
/// multiplying it — a caped chief at difficulty 3 has 6, not 9
/// ([`Armor::apply`], and `tests::the_factors_compose_on_the_base_rule_not_on_each_other`).
pub fn armor(difficulty: f64) -> f64 {
    difficulty * ARMOR.v()
}

/// The base rule, with no variant: `armor = difficulty * ARMOR`,
/// `max_health = baseHealth`, `attack_damage = baseDamage`
/// (`AbstractEntityMinecoloniesMonster.java:245-251`).
///
/// This is [`apply_variant`] with [`Variant::None`], kept as its own function
/// because the *order* of the three writes is the only thing a test can observe
/// and it should not have to go through the table to check the base case.
pub fn init_stats(base_health: f64, difficulty: f64, base_damage: f64) -> InitStats {
    // `:245` the mod's damage attribute
    let attack_damage = base_damage;
    // `:247-248` `difficulty * ARMOR`
    let armor = armor(difficulty);
    // `:250-251` `MAX_HEALTH` then `setHealth(getMaxHealth())`
    let max_health = base_health;
    InitStats {
        max_health,
        armor,
        attack_damage,
    }
}

/// How an `initStatsFor` override rewrites the **armour** value the base rule
/// computed (`AbstractEntityMinecoloniesMonster.java:247`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Armor {
    /// `difficulty * k` — the base rule, every chief, and the pharaoh.
    DifficultyTimes(f64),
    /// `difficulty * k + c` — the norsemen chief's `+ BASE_NORSE_ARMOR`
    /// (`EntityNorsemenChiefRaider.java:38`).
    DifficultyTimesPlus(f64, f64),
    /// A literal, whatever the difficulty: `-1`, `0.25`, `15`
    /// (`EntityCaptainPirateRaider.java:32`, `EntityDrownedPirateRaider.java:32`,
    /// `EntityShieldmaidenRaider.java:32`).
    Flat(f64),
}

impl Armor {
    /// The base value the override writes.
    pub fn apply(self, difficulty: f64) -> f64 {
        match self {
            Armor::DifficultyTimes(k) => difficulty * k,
            Armor::DifficultyTimesPlus(k, c) => difficulty * k + c,
            Armor::Flat(value) => value,
        }
    }

    /// The armour multiplier, when there is one. `None` for a flat value, which
    /// does not scale with the difficulty at all.
    pub fn multiplier(self) -> Option<f64> {
        match self {
            Armor::DifficultyTimes(k) => Some(k),
            Armor::DifficultyTimesPlus(k, _) => Some(k),
            Armor::Flat(_) => None,
        }
    }
}

/// How an override rewrites the **max health** the base rule was handed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Health {
    /// `MAX_HEALTH` stays `baseHealth` (`EntityNorsemenChiefRaider.java:41`).
    Unchanged,
    /// `baseHealth * k`: 1.5 for a chief, 4.5 for the pharaoh, 1.3 for the pirate
    /// captain, 2.0 for the drowned captain, 1.5 for the drowned.
    Times(f64),
    /// The **argument** of `super.initStatsFor` is divided before the base rule
    /// runs: `baseHealth / 1.25` (`EntityShieldmaidenRaider.java:31`,
    /// `EntityNorsemenArcherRaider.java:30`). A division, not a `* 0.8`: the two
    /// differ in the last bits, and Java writes the division.
    DividedBy(f64),
}

impl Health {
    /// The max health the override leaves.
    pub fn apply(self, base_health: f64) -> f64 {
        match self {
            Health::Unchanged => base_health,
            Health::Times(k) => base_health * k,
            Health::DividedBy(k) => base_health / k,
        }
    }
}

/// Which `initStatsFor` a concrete raider runs.
///
/// **Ten values: `None` plus nine rules — not the seven `GAP_RAIDS.md:262`
/// counts.** That count and this table differ on two pairs, both measured:
///
/// - `V1 "chef"` folds the **amazon chief** in, but its armour is
///   `difficulty * 2 * 2` (`EntityAmazonChiefRaider.java:33`) where every other
///   chief writes `difficulty * 2` (`EntityChiefBarbarianRaider.java:33`).
///   Folding them would put a wrong number in one row or the other, so
///   [`Variant::AmazonChief`] is a row of its own.
/// - `V7 "shieldmaiden / archer norse"` folds two files that do **not** do the
///   same thing: the shieldmaiden also sets armour to 15
///   (`EntityShieldmaidenRaider.java:32`), the archer only halves the health
///   (`EntityNorsemenArcherRaider.java:30`). Two rows.
///
/// **The camp side is not these rows.** `camp/norsemen/EntityShieldmaiden.java`
/// and `camp/norsemen/EntityNorsemenArcher.java` have **no** `initStatsFor` at
/// all — measured: `grep -rl initStatsFor` finds ten files under `raider/` and
/// eight under `camp/`, and those two are in neither list. **Those two** camp
/// raiders therefore run [`Variant::None`] while their raid counterpart does
/// not; the other eight camp overrides are the same rules as the raid ones
/// (`camp/EntityChiefBarbarian.java:32-36` and its siblings). That asymmetry is
/// T2's table, and it is not smoothed over here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    /// No override: the base rule alone
    /// (`AbstractEntityMinecoloniesMonster.java:243-252`). This is what the 18
    /// constructor-only raiders get, and what the two camp files with no
    /// `initStatsFor` get (`camp/norsemen/EntityShieldmaiden.java`,
    /// `camp/norsemen/EntityNorsemenArcher.java`).
    None,
    /// A plain chief: armour `difficulty * 2`, damage `+1`, health `* 1.5`
    /// (`EntityChiefBarbarianRaider.java:33-37`,
    /// `camp/EntityChiefBarbarian.java:32-36`, `camp/EntityNorsemenChief.java:32-36`).
    Chief,
    /// The amazon chief: armour `difficulty * 2 * 2`, damage `+1`, health `* 1.5`
    /// (`EntityAmazonChiefRaider.java:33-37`, `camp/EntityAmazonChief.java:33-36`).
    AmazonChief,
    /// The pharaoh: armour `difficulty * 2`, damage `+1`, health `* 4.5`
    /// (`EntityPharaoRaider.java:33-37`, `camp/EntityPharao.java:33-37`).
    Pharao,
    /// The norsemen chief: armour `difficulty * 2 + 15`, damage `+1`, health
    /// **unchanged** (`EntityNorsemenChiefRaider.java:38-42`).
    NorsemenChief,
    /// The pirate captain: armour **-1**, damage `+2`, health `* 1.3`
    /// (`EntityCaptainPirateRaider.java:32-35`, `camp/EntityCaptainPirate.java:32-35`).
    PirateCaptain,
    /// The drowned captain: armour **-1**, damage **unchanged**, health `* 2.0`
    /// (`EntityDrownedCaptainPirateRaider.java:33-36`). The 2 % "Davy Jones" name
    /// on `:37-40` is a name, not a stat.
    DrownedCaptain,
    /// The drowned pirate and the drowned archer pirate, identical:
    /// armour **0.25 flat**, health `* 1.5`, damage unchanged
    /// (`EntityDrownedPirateRaider.java:32-34`,
    /// `EntityDrownedArcherPirateRaider.java:35-37`).
    Drowned,
    /// The shieldmaiden: health `baseHealth / 1.25`, then armour **15 flat**
    /// (`EntityShieldmaidenRaider.java:31-32`). The armour write *replaces* the
    /// `difficulty * 1` of the base rule; it does not add 15 to it.
    Shieldmaiden,
    /// The norsemen archer: health `baseHealth / 1.25` and nothing else — its
    /// armour stays `difficulty * 1` (`EntityNorsemenArcherRaider.java:30`).
    NorsemenArcher,
}

impl Variant {
    /// Every variant, in the order [`VARIANT_RULES`] lists them.
    pub const ALL: [Variant; 10] = [
        Variant::None,
        Variant::Chief,
        Variant::AmazonChief,
        Variant::Pharao,
        Variant::NorsemenChief,
        Variant::PirateCaptain,
        Variant::DrownedCaptain,
        Variant::Drowned,
        Variant::Shieldmaiden,
        Variant::NorsemenArcher,
    ];

    /// The Java file this variant's `initStatsFor` is read from, as
    /// `fichier.java:lignes` relative to
    /// `minecolonies-src/src/main/java/com/minecolonies/`.
    pub fn source(self) -> &'static str {
        rule(self).source
    }

    /// The name Java gives the concrete class that carries this rule, or the
    /// base class for [`Variant::None`].
    pub fn java_class(self) -> &'static str {
        match self {
            Variant::None => "AbstractEntityMinecoloniesMonster",
            Variant::Chief => "EntityChiefBarbarianRaider",
            Variant::AmazonChief => "EntityAmazonChiefRaider",
            Variant::Pharao => "EntityPharaoRaider",
            Variant::NorsemenChief => "EntityNorsemenChiefRaider",
            Variant::PirateCaptain => "EntityCaptainPirateRaider",
            Variant::DrownedCaptain => "EntityDrownedCaptainPirateRaider",
            Variant::Drowned => "EntityDrownedPirateRaider",
            Variant::Shieldmaiden => "EntityShieldmaidenRaider",
            Variant::NorsemenArcher => "EntityNorsemenArcherRaider",
        }
    }
}

/// One row of the variant table: the three factors an override applies, in the
/// order the override writes them, with the file they come from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VariantRule {
    /// Which raider runs it.
    pub variant: Variant,
    /// What `Attributes.ARMOR` is set to.
    pub armor: Armor,
    /// What is **added** to `baseDamage` before it becomes `mc_mob_damage`
    /// (`baseDamage + 1.0`, `baseDamage + 2.0`, or nothing).
    pub damage_bonus: f64,
    /// What happens to the max health.
    pub health: Health,
    /// `fichier.java:lignes` of the override.
    pub source: &'static str,
}

/// The base rule, as a row: what `Variant::None` and every constructor-only
/// raider gets (`AbstractEntityMinecoloniesMonster.java:243-252`).
const BASE_RULE: VariantRule = VariantRule {
    variant: Variant::None,
    armor: Armor::DifficultyTimes(1.0),
    damage_bonus: 0.0,
    health: Health::Unchanged,
    source: "api/entity/mobs/AbstractEntityMinecoloniesMonster.java:243-252",
};

/// The nine override rows plus the base rule, one per `Variant`, each with the
/// file its three numbers were read from.
pub const VARIANT_RULES: [VariantRule; 10] = [
    BASE_RULE,
    VariantRule {
        variant: Variant::Chief,
        armor: Armor::DifficultyTimes(CHIEF_BONUS_ARMOR.v()),
        damage_bonus: 1.0,
        health: Health::Times(1.5),
        source: "core/entity/mobs/raider/barbarians/EntityChiefBarbarianRaider.java:33-37",
    },
    VariantRule {
        variant: Variant::AmazonChief,
        // `difficulty * CHIEF_BONUS_ARMOR * 2` (`:33`) — the double chief armour
        armor: Armor::DifficultyTimes(CHIEF_BONUS_ARMOR.v() * 2.0),
        damage_bonus: 1.0,
        health: Health::Times(1.5),
        source: "core/entity/mobs/raider/amazons/EntityAmazonChiefRaider.java:33-37",
    },
    VariantRule {
        variant: Variant::Pharao,
        armor: Armor::DifficultyTimes(CHIEF_BONUS_ARMOR.v()),
        damage_bonus: 1.0,
        health: Health::Times(4.5),
        source: "core/entity/mobs/raider/egyptians/EntityPharaoRaider.java:33-37",
    },
    VariantRule {
        variant: Variant::NorsemenChief,
        // `difficulty * CHIEF_BONUS_ARMOR + BASE_NORSE_ARMOR` (`:38`): added, not set
        armor: Armor::DifficultyTimesPlus(CHIEF_BONUS_ARMOR.v(), BASE_NORSE_ARMOR.v()),
        damage_bonus: 1.0,
        health: Health::Unchanged,
        source: "core/entity/mobs/raider/norsemen/EntityNorsemenChiefRaider.java:38-42",
    },
    VariantRule {
        variant: Variant::PirateCaptain,
        armor: Armor::Flat(-1.0),
        damage_bonus: 2.0,
        health: Health::Times(1.3),
        source: "core/entity/mobs/raider/pirates/EntityCaptainPirateRaider.java:32-35",
    },
    VariantRule {
        variant: Variant::DrownedCaptain,
        armor: Armor::Flat(-1.0),
        damage_bonus: 0.0,
        health: Health::Times(2.0),
        source: "core/entity/mobs/raider/drownedpirates/EntityDrownedCaptainPirateRaider.java:33-36",
    },
    VariantRule {
        variant: Variant::Drowned,
        armor: Armor::Flat(0.25),
        damage_bonus: 0.0,
        health: Health::Times(1.5),
        source: "core/entity/mobs/raider/drownedpirates/EntityDrownedPirateRaider.java:32-34",
    },
    VariantRule {
        variant: Variant::Shieldmaiden,
        armor: Armor::Flat(BASE_NORSE_ARMOR.v()),
        damage_bonus: 0.0,
        health: Health::DividedBy(NORSE_HEALTH_REDUCTION_FACTOR.v()),
        source: "core/entity/mobs/raider/norsemen/EntityShieldmaidenRaider.java:31-32",
    },
    VariantRule {
        variant: Variant::NorsemenArcher,
        armor: Armor::DifficultyTimes(1.0),
        damage_bonus: 0.0,
        health: Health::DividedBy(NORSE_HEALTH_REDUCTION_FACTOR.v()),
        source: "core/entity/mobs/raider/norsemen/EntityNorsemenArcherRaider.java:30",
    },
];

/// The row for `variant`, as a value. Total: a variant missing from the table
/// answers `BASE_RULE`, which is the base rule and not a panic — and
/// `tests::every_variant_has_exactly_one_row` closes that door anyway.
pub fn rule(variant: Variant) -> VariantRule {
    VARIANT_RULES
        .iter()
        .find(|row| row.variant == variant)
        .copied()
        .unwrap_or(BASE_RULE)
}

/// `initStatsFor(baseHealth, difficulty, baseDamage)` as the concrete class runs
/// it: the base rule of `AbstractEntityMinecoloniesMonster.java:243-252`, then
/// the three overwrites of the override.
///
/// **The order matters, and it is not the intuitive one.** Inside the base rule
/// Java writes damage (`:245`), then armour (`:247`), then health (`:250`) and
/// `setHealth(getMaxHealth())` (`:251`). The override then writes armour, then
/// damage, then `MAX_HEALTH`, then `setHealth` again
/// (`EntityChiefBarbarianRaider.java:33-37`). The visible consequence is the
/// last one: **the current health is always the final max health**, never the
/// one the base rule wrote. A variant that lowered the health
/// ([`Variant::Shieldmaiden`]) would leave a wounded mob behind if the port
/// forgot that second `setHealth` — [`spawn_stats`] never returns a separate
/// current health for exactly that reason.
///
/// The three write orders are reproduced in the body below, in the order of the
/// override, and the base rule is inlined so the armour case can be replaced
/// rather than multiplied after the fact.
pub fn apply_variant(
    variant: Variant,
    base_health: f64,
    difficulty: f64,
    base_damage: f64,
) -> InitStats {
    let row = rule(variant);
    // The base rule's three writes (`Monster:245`, `:247`, `:250`), then the
    // override's armour, damage and health. `EntityShieldmaidenRaider.java:31` is
    // the one override that changes the **argument** of the base rule instead of
    // a value after it — it passes `baseHealth / 1.25` in — and since the base
    // rule does no floor on health, dividing the argument and dividing the result
    // are the same number: `Health::DividedBy` applies to `base_health` directly.
    //
    // `:247-248` armour: `difficulty * ARMOR` in the base rule, replaced by the
    // override's own `setBaseValue` (`EntityChiefBarbarianRaider.java:34`).
    let armor = row.armor.apply(difficulty);
    // `:245` then the override's `baseDamage + bonus`
    // (`EntityChiefBarbarianRaider.java:35`) — the mod's `mc_mob_damage`.
    let attack_damage = base_damage + row.damage_bonus;
    // `:250-251`, then the override's `setBaseValue(baseHealth * k)` and second
    // `setHealth(getMaxHealth())` (`EntityChiefBarbarianRaider.java:36-37`).
    let max_health = row.health.apply(base_health);
    InitStats {
        max_health,
        armor,
        attack_damage,
    }
}

// ---------------------------------------------------------------------------
// 3. What a raider is worth at spawn — the single entry point T3 calls
// ---------------------------------------------------------------------------

/// The six attribute base values `getDefaultAttributes` and `setMobAttributes`
/// leave on a raider, before any equipment or effect.
///
/// Six is the count of `getDefaultAttributes`
/// (`AbstractEntityMinecoloniesMonster.java:319-328`): `mc_mob_damage`,
/// `MAX_HEALTH`, `ARMOR`, `MOVEMENT_SPEED`, `FOLLOW_RANGE`, and vanilla
/// `ATTACK_DAMAGE`. The sixth is **not** in this struct: neither
/// `setMobAttributes` nor `initStatsFor` touches it (`:327` sets it to the
/// engine's default), so its value belongs to the copied template and not to
/// MineColonies. Adding a field for it would invent a number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpawnStats {
    /// `Attributes.FOLLOW_RANGE`: 70, always.
    pub follow_range: f64,
    /// `Attributes.MOVEMENT_SPEED`: 0.25, or 0.30 from difficulty 2.4.
    pub movement_speed: f64,
    /// Everything [`apply_variant`] writes.
    pub init: InitStats,
}

/// **The** function of T1: `setMobAttributes` then `initStatsFor` for one raider.
///
/// `raid_level` is the colony's (`IRaiderManager.getColonyRaidLevel`, an `int`),
/// `difficulty` its raid difficulty modifier (a `double`), `variant` the raider's
/// `initStatsFor` override. The two derived inputs are computed here rather than
/// by the caller, because Java computes them in `setMobAttributes` and passing
/// them in would let a caller pass a different pair.
pub fn spawn_stats(raid_level: i32, difficulty: f64, variant: Variant) -> SpawnStats {
    // `RaiderMobUtils.java:71-72` — the two attributes that do not depend on the
    // raider's class.
    let follow_range = follow_range();
    let movement_speed = movement_speed(difficulty);
    // `RaiderMobUtils.java:76-84` — the two inputs of `initStatsFor`.
    let base_damage = attack_damage(difficulty, raid_level);
    let base_health = base_health_for_raid_level(raid_level, difficulty);
    SpawnStats {
        follow_range,
        movement_speed,
        init: apply_variant(variant, base_health, difficulty, base_damage),
    }
}

// ---------------------------------------------------------------------------
// 3.1 The **camp** side: the stat pass a raid never runs
// ---------------------------------------------------------------------------

/// The stat pass of a **camp** raider — the call `RaiderMobUtils.setMobAttributes`
/// never makes, because a camp mob is not an `AbstractEntityMinecoloniesRaider`
/// (`RaiderMobUtils.java:68` takes one, and `MobAIRegistry.java:56-57` gives a
/// camp `CampWalkAI` instead of `RaiderWalkAI`, so `registerWithColony` — the only
/// caller — never runs on it).
///
/// Each of the six camp family abstracts writes this in its **constructor**:
///
/// ```text
/// initStatsFor(BARBARIAN_BASE_HEALTH * (d + 0.1), d + 0.1, ATTACK_DAMAGE * d)
/// ```
///
/// with `d = world.getDifficulty().getId()` — **vanilla's** difficulty id (`0`
/// peaceful, `1` easy, `2` normal, `3` hard), not the colony's raid difficulty and
/// not the raid level. The six lines, measured 2026-11-18:
/// `amazons/AbstractEntityAmazon.java:33`,
/// `barbarians/AbstractEntityBarbarian.java:31`,
/// `egyptians/AbstractEntityEgyptian.java:33`,
/// `pirates/AbstractEntityPirate.java:40`,
/// `vikings/AbstractEntityNorsemen.java:40`,
/// `drownedpirates/AbstractDrownedEntityPirate.java:44`.
///
/// Three consequences worth having written down:
///
/// - a camp raider's health and damage come from the **world's** difficulty, so
///   the same camp barbarian is 21 health / 4 damage on normal (`d = 2`) and 1
///   health / 0 damage at `d = 0`;
/// - the variant still applies, and it applies to **these** numbers: the eight
///   camp overrides call `super.initStatsFor(baseHealth, difficulty, baseDamage)`
///   with the three arguments they were handed
///   (`camp/barbarians/EntityChiefBarbarian.java:31-36` and its siblings), so
///   [`apply_variant`] is the same function, only fed differently;
/// - `follow_range` and `movement_speed` are **not** part of it: no camp class
///   writes those two, so they stay at `getDefaultAttributes`
///   (`AbstractEntityMinecoloniesMonster.java:319-328`) — 70 blocks and 0.25.
///
/// The port has no caller yet: `super::spawn::spawn_raiders` refuses a camp row on
/// purpose (`Refusal::NotARaidKind`), and the 18 camp types belong to T8. This
/// function is here so that whoever writes T8 finds the rule measured instead of
/// re-deriving it, and so the Java line has a port.
pub fn camp_stats(world_difficulty_id: i32, variant: Variant) -> InitStats {
    // `d + 0.1` — an `int` plus a `double` in Java, so `f64` here.
    let difficulty = f64::from(world_difficulty_id) + 0.1;
    // `BARBARIAN_BASE_HEALTH * (d + 0.1)`
    let base_health = BARBARIAN_BASE_HEALTH.v() * difficulty;
    // `ATTACK_DAMAGE * d` — the **id**, not `d + 0.1`.
    let base_damage = ATTACK_DAMAGE.v() * f64::from(world_difficulty_id);
    apply_variant(variant, base_health, difficulty, base_damage)
}

// ---------------------------------------------------------------------------
// 4. `hurt` — the environmental floor and the scaled blow (Raider:443-473)
// ---------------------------------------------------------------------------

/// `getMinRemainingHealthForEnvironmentalDamage`
/// (`AbstractEntityMinecoloniesRaider.java:486-490`):
/// `min(difficulty / 10 + 0.2, 0.6)`.
///
/// "20 % to 60 % of health left, depending on difficulty" — the comment on
/// `:488`. **There is no lower clamp**: a negative difficulty gives a value
/// below 0.2 (and below 0 at -2), which is what Java computes. The difficulty
/// arrives as a `float` at the call site (`:440` casts it), so this `f64` result
/// carries bits Java's `float` does not — and one of them **is** observable, which
/// is why [`env_damage_refused`] narrows the comparison back to `f32`. The value
/// itself is left in `f64` so a reader sees Java's expression, not a rounded copy
/// of it.
pub fn min_health_pct_for_env_damage(difficulty: f64) -> f64 {
    (difficulty / ENV_DAMAGE_DIFFICULTY_DIVISOR.v() + ENV_DAMAGE_MIN_HEALTH_BASE.v())
        .min(ENV_DAMAGE_MIN_HEALTH_CAP.v())
}

/// `(getHealth() - damage) / getMaxHealth()` (`:443`): the share of health the
/// raider would have left **if the blow landed**, ignoring armour and every
/// reduction — the comment on `:442` says so.
///
/// `max_health` is a raider's max health, which is at least
/// `BARBARIAN_BASE_HEALTH * difficulty` and therefore never 0 for a spawned
/// raider; no guard is invented for a value the caller cannot produce
/// ([`base_health_for_raid_level`]).
pub fn health_left_pct(health: f64, damage: f64, max_health: f64) -> f64 {
    (health - damage) / max_health
}

/// Whether `hurt` **refuses** this environmental blow (`:440-450`).
///
/// Non-living damage — falling, fire, a fake player — is refused while the
/// raider is below its floor, and a raider already under the floor is immune
/// until it heals above it. Only the arithmetic is here: the temporary spawn
/// immunity (`:430-433`) and the 30-tick cooldown (`:435-438`, `:449`) are T4's
/// state, and they are checked *before* this function in Java's order.
///
/// **The two sides are compared in `f32`, because Java compares two `float`s.**
/// `getMinRemainingHealthForEnvironmentalDamage((float) difficulty)` is
/// `Math.min(((difficulty) / 10) + 0.2f, 0.6f)` (`:489`, all `float`), and
/// `(getHealth() - damage) / getMaxHealth()` (`:443`) is a chain of `float`s —
/// `raw float` being what `:440` and `:443` declare. A blow that leaves **exactly**
/// the floor is therefore allowed (`:444` is `>`), and the width decides it at
/// difficulty 1.0: `0.1 + 0.2` is `0.30000000000000004` in `f64` and `0.3` in
/// `f32`, while `6f / 20f` is `0.3` in both. An `f64` comparison refuses that blow;
/// Java does not. Narrowing each side to `f32` is the width Java's operands have.
pub fn env_damage_refused(difficulty: f64, health: f64, damage: f64, max_health: f64) -> bool {
    let floor = min_health_pct_for_env_damage(difficulty) as f32;
    let left = health_left_pct(health, damage, max_health) as f32;
    floor > left
}

/// `1 + level / 5`, the raider damage enchantment's factor
/// (`AbstractEntityMinecoloniesRaider.java:472`).
///
/// **Read from [`crate::items::enchant`], not recomputed.** That module already
/// carries the factor (`src/items/enchant.rs:254`,
/// `Definition::damage_multiplier`) and its own test for 1.2 and 1.4; a second
/// copy of `1 + level / 5` here would be two places to keep in step. The level
/// comes from `EnchantmentHelper.getItemEnchantmentLevel` on the attacker's main
/// hand (`:467`) and is `0` for an unenchanted weapon — which is not a special
/// case, `1 + 0 / 5` is 1.
pub fn enchant_factor(level: u32) -> f64 {
    crate::items::enchant::RAIDER_DAMAGE.damage_multiplier(level) as f64
}

/// The blow a **player** really deals, after the raider's health scaling
/// (`AbstractEntityMinecoloniesRaider.java:469-473`):
///
/// ```text
/// scaled = min(damage, 7)
/// total  = max(damage, (damage - scaled) + scaled * 0.03 * maxHealth * (1 + level / 5))
/// ```
///
/// Two properties, both from the `Math.max`: the port never **lowers** a blow —
/// a 7-damage hit on a 10-health raider stays 7, because `7 * 0.03 * 10 = 2.1`
/// is under it — and the scaling is capped at 7 damage *scaled*, not at 7 damage
/// dealt, so a 20-damage hit on a 400-health raider still scales 7 of its points
/// and passes 13 through untouched.
///
/// **A small blow on a big raider is *raised*, not kept.** The `Math.max` is not
/// a floor for small hits: `damage = 2` on `maxHealth = 400` gives
/// `max(2, (2 - 2) + 2 * 0.03 * 400) = max(2, 24) = 24`. The sentence this doc
/// carried until 2026-11-18 ("a 2-damage hit on a 400-health raider stays 2")
/// said the opposite of the expression it describes; `RAPPORT_T4.md` §7.2 had
/// already flagged it, and
/// `tests::a_two_point_blow_on_a_big_raider_is_raised_to_twenty_four` now holds
/// the true half.
///
/// The `0.03` is `HP_PERCENT_PER_DMG` (`:49`), the `7` is `MAX_SCALED_DAMAGE`
/// (`:54`, "the damage of a diamond sword"). `damage` is a `float` in Java and
/// an `f64` here — see the module note.
pub fn scaled_damage(damage: f64, max_health: f64, enchant_level: u32) -> f64 {
    let scaling = damage.min(MAX_SCALED_DAMAGE.v() as f64);
    let passthrough = damage - scaling;
    let scaled =
        passthrough + scaling * HP_PERCENT_PER_DMG.v() * max_health * enchant_factor(enchant_level);
    damage.max(scaled)
}
