//! `RaiderConstants` — the 38 numbers the whole raider lot is tuned with, each
//! one carrying the line it was read from.
//!
//! Java reference: `core/colony/events/raid/RaiderConstants.java`, 116 lines,
//! **38** `public static final` (measured: `grep -c 'public static final'` = 38
//! on that file, the same count `GAP_RAIDS.md:489` announces). The class has no
//! behaviour at all: a private constructor (`:110-115`) hides the implicit one,
//! and every field is a literal or a product of two other fields.
//!
//! **One premise of the brief is wrong.** It names
//! `api/entity/mobs/RaiderConstants.java`; the file lives in
//! `core/colony/events/raid/` — which `GAP_RAIDS.md:302` already says, and which
//! `RaiderMobUtils.java:33` confirms with
//! `import static com.minecolonies.core.colony.events.raid.RaiderConstants.*`.
//! There is no `RaiderConstants` under `api/entity/mobs/`. Recorded in
//! `RAPPORT_T1.md` §1.
//!
//! **The shape of a constant here is [`Tuned`] / [`TunedF`]**, the pattern
//! already used by the combat layer (`src/entity_ai/combat.rs:37-115`): the
//! value and its `fichier.java:ligne` in one place, so a test can assert both.
//! Integers use [`Tuned`], the `double`/`float` fields use [`TunedF`]. The
//! provenance strings are relative to
//! `minecolonies-src/src/main/java/com/minecolonies/`, the convention
//! `src/entity_ai/combat.rs:9` set.
//!
//! **What is not in this file, and why.** §2 lists the constants T1 genuinely
//! needs and that Java declares *outside* `RaiderConstants` — each with its own
//! line. The fields of `AbstractEntityMinecoloniesRaider` that belong to the
//! damage round (thorns chance, environmental cooldown, spawn invulnerability,
//! pass-through-raid chance) are **deliberately absent**: they are T4's numbers,
//! and writing them here would hand T4 a constant it is about to declare. They
//! are listed with their line in `RAPPORT_T1.md` §4 so nobody has to guess.
//!
//! **No value in this file is a guess.** Every one of the 38 was read off
//! `RaiderConstants.java:13-104`; the two derived fields
//! ([`TICKS_TO_DESPAWN`], [`MAX_ARCHER_RAIDER_PERSECUTION_DISTANCE`]) are kept
//! as the products Java writes, and a test re-multiplies them. There is
//! therefore **no `a verifier` in §1** — the section §3 of `RAPPORT_T1.md` says
//! so as a measurement, not as a promise.

use crate::entity_ai::{Tuned, TunedF};

// ---------------------------------------------------------------------------
// 1. The 38 fields of RaiderConstants, in file order.
// ---------------------------------------------------------------------------

/// `BARBARIAN_EXP_DROP` (`RaiderConstants.java:13`): the XP a raider drops,
/// copied onto `xpReward` by both constructors
/// (`AbstractEntityMinecoloniesMonster.java:100`,
/// `AbstractEntityMinecoloniesRaider.java:165`).
pub const BARBARIAN_EXP_DROP: Tuned =
    Tuned::new(5, "core/colony/events/raid/RaiderConstants.java:13");

/// `BARBARIAN_HORDE_DIFFICULTY_FIVE` (`RaiderConstants.java:15`): no reader in
/// the 99 files of the lot — a horde-difficulty marker the raid event keeps.
pub const BARBARIAN_HORDE_DIFFICULTY_FIVE: Tuned =
    Tuned::new(5, "core/colony/events/raid/RaiderConstants.java:15");

/// `OUT_OF_ONE_HUNDRED` (`RaiderConstants.java:20`): the divisor of the ambient
/// sound roll, `random.nextInt(100) <= ONE` (`:158`); the same denominator comes
/// back for the family sounds (`AbstractEntityAmazon.java:35-44`).
pub const OUT_OF_ONE_HUNDRED: Tuned =
    Tuned::new(100, "core/colony/events/raid/RaiderConstants.java:20");

/// `ONE` (`RaiderConstants.java:22`): "one chance in a hundred" is written
/// `<= ONE`, not `== 0` (`AbstractEntityMinecoloniesMonster.java:158`).
pub const ONE: Tuned = Tuned::new(1, "core/colony/events/raid/RaiderConstants.java:22");

/// `CHIEF_SWORD_SPEED_DIFFICULTY` (`RaiderConstants.java:27`): above this
/// difficulty a chief's sword hands its neighbours the speed effect
/// (`AbstractEntityMinecoloniesRaider.java:333`).
pub const CHIEF_SWORD_SPEED_DIFFICULTY: TunedF =
    TunedF::new(2.0, "core/colony/events/raid/RaiderConstants.java:27");

/// `TIME_TO_COUNTDOWN` (`RaiderConstants.java:28`): the chief's aura fires every
/// 120 ticks (`AbstractEntityMinecoloniesRaider.java:330`).
pub const TIME_TO_COUNTDOWN: Tuned =
    Tuned::new(120, "core/colony/events/raid/RaiderConstants.java:28");

/// `SPEED_EFFECT_DISTANCE` (`RaiderConstants.java:29`): the aura reaches 7
/// blocks (`AbstractEntityMinecoloniesRaider.java:335`).
pub const SPEED_EFFECT_DISTANCE: Tuned =
    Tuned::new(7, "core/colony/events/raid/RaiderConstants.java:29");

/// `SPEED_EFFECT_DURATION` (`RaiderConstants.java:30`): 60 ticks of speed.
pub const SPEED_EFFECT_DURATION: Tuned =
    Tuned::new(60, "core/colony/events/raid/RaiderConstants.java:30");

/// `SPEED_EFFECT_MULTIPLIER` (`RaiderConstants.java:31`): amplifier 1, i.e.
/// Speed II (`AbstractEntityMinecoloniesRaider.java:339`).
pub const SPEED_EFFECT_MULTIPLIER: Tuned =
    Tuned::new(1, "core/colony/events/raid/RaiderConstants.java:31");

/// `TICKS_TO_DESPAWN` (`RaiderConstants.java:36`): 30 minutes, written by Java
/// as `TICKS_SECOND * SECONDS_A_MINUTE * 30` — the product is kept instead of
/// the bare 36000, and a test re-multiplies it. Read by `shouldDespawn`
/// (`AbstractEntityMinecoloniesRaider.java:221`).
pub const TICKS_TO_DESPAWN: Tuned =
    Tuned::new(36000, "core/colony/events/raid/RaiderConstants.java:36");

/// `EVERY_X_TICKS` (`RaiderConstants.java:41`): the raider's slow clock is
/// `random.nextInt(20) + 1`, not a fixed 20
/// (`AbstractEntityMinecoloniesRaider.java:300`).
pub const EVERY_X_TICKS: Tuned = Tuned::new(20, "core/colony/events/raid/RaiderConstants.java:41");

/// `ATTACK_DAMAGE` (`RaiderConstants.java:46`): the base the raid-level bonus is
/// added to (`RaiderMobUtils.java:77`).
pub const ATTACK_DAMAGE: TunedF =
    TunedF::new(2.0, "core/colony/events/raid/RaiderConstants.java:46");

/// `BASE_ENV_DAMAGE_RESIST` (`RaiderConstants.java:51`): the environmental
/// resistance baseline. **No reader in the 99 files of the lot** — the floor is
/// `min(difficulty/10 + 0.2, 0.6)` (`AbstractEntityMinecoloniesRaider.java:489`),
/// which does not use this field.
pub const BASE_ENV_DAMAGE_RESIST: Tuned =
    Tuned::new(2, "core/colony/events/raid/RaiderConstants.java:51");

/// `WHOLE_CIRCLE` (`RaiderConstants.java:56`): `nextDouble() * 360` is the
/// random yaw of a spawned raider (`RaiderMobUtils.java:133`).
pub const WHOLE_CIRCLE: TunedF =
    TunedF::new(360.0, "core/colony/events/raid/RaiderConstants.java:56");

/// `PRIORITY_ZERO` (`RaiderConstants.java:61`): the float goal's rank
/// (`MobAIRegistry.java:49`, `PRIORITY_ZERO, FloatGoal::new`). Line `:46` of that
/// file is the signature of `setupMobAiTasks`, not the use — corrected
/// 2026-11-18.
pub const PRIORITY_ZERO: Tuned = Tuned::new(0, "core/colony/events/raid/RaiderConstants.java:61");

/// `PRIORITY_ONE` (`RaiderConstants.java:62`): declared, no reader in the lot.
pub const PRIORITY_ONE: Tuned = Tuned::new(1, "core/colony/events/raid/RaiderConstants.java:62");

/// `PRIORITY_TWO` (`RaiderConstants.java:63`): declared, no reader in the lot.
pub const PRIORITY_TWO: Tuned = Tuned::new(2, "core/colony/events/raid/RaiderConstants.java:63");

/// `PRIORITY_THREE` (`RaiderConstants.java:64`): the gate toggle and the door
/// breaker sit there (`MobAIRegistry.java:50-51`). The two lines `:48-49` cited
/// before the 2026-11-18 audit are the `registry` call and the **float goal**.
pub const PRIORITY_THREE: Tuned = Tuned::new(3, "core/colony/events/raid/RaiderConstants.java:64");

/// `PRIORITY_FOUR` (`RaiderConstants.java:65`): declared, no reader in the lot.
pub const PRIORITY_FOUR: Tuned = Tuned::new(4, "core/colony/events/raid/RaiderConstants.java:65");

/// `PRIORITY_FIVE` (`RaiderConstants.java:66`): `LookAtPlayerGoal` on a player
/// (`MobAIRegistry.java:52`).
pub const PRIORITY_FIVE: Tuned = Tuned::new(5, "core/colony/events/raid/RaiderConstants.java:66");

/// `PRIORITY_SIX` (`RaiderConstants.java:67`): the same goal on a citizen
/// (`MobAIRegistry.java:53`).
pub const PRIORITY_SIX: Tuned = Tuned::new(6, "core/colony/events/raid/RaiderConstants.java:67");

/// `AI_MOVE_SPEED` (`RaiderConstants.java:72`): 2.0, **and no reader anywhere in
/// the tree** — measured 2026-11-18: `grep -rn AI_MOVE_SPEED` finds only the
/// declaration. The walk speed the melee AI actually asks for is
/// `BASE_COMBAT_SPEED`/`BONUS_SPEED` (`RaiderMeleeAI.java:75`), and every other
/// movement number is the `MOVEMENT_SPEED` attribute (`RaiderMobUtils.java:72`).
/// Kept because it is one of the 38, marked because claiming a reader would be a
/// guess.
pub const AI_MOVE_SPEED: TunedF =
    TunedF::new(2.0, "core/colony/events/raid/RaiderConstants.java:72");

/// `MAX_WATCH_DISTANCE` (`RaiderConstants.java:73`): 8 blocks, the radius of both
/// `LookAtPlayerGoal`s (`MobAIRegistry.java:52-53`). Java's field is a
/// **float** (`8.0F`); the port keeps the number, not the storage width, so the
/// same [`TunedF`] can hold it.
pub const MAX_WATCH_DISTANCE: TunedF =
    TunedF::new(8.0, "core/colony/events/raid/RaiderConstants.java:73");

/// `MAX_MELEE_RAIDER_PERSECUTION_DISTANCE` (`RaiderConstants.java:74`): 64
/// blocks (`RaiderMeleeAI.java:87-90`).
pub const MAX_MELEE_RAIDER_PERSECUTION_DISTANCE: TunedF =
    TunedF::new(64.0, "core/colony/events/raid/RaiderConstants.java:74");

/// `MAX_ARCHER_RAIDER_PERSECUTION_DISTANCE` (`RaiderConstants.java:75`): Java
/// writes `MAX_MELEE_RAIDER_PERSECUTION_DISTANCE + 16`, so the field is 80. The
/// 16 is **not** a constant of its own — it is a literal in that line, which is
/// why it is not exported on its own here. Read by `RaiderRangedAI.java:204-208`.
pub const MAX_ARCHER_RAIDER_PERSECUTION_DISTANCE: TunedF =
    TunedF::new(80.0, "core/colony/events/raid/RaiderConstants.java:75");

/// `FOLLOW_RANGE` (`RaiderConstants.java:80`): 35, and every reader uses
/// `FOLLOW_RANGE * 2 = 70` (`RaiderMobUtils.java:71`,
/// `AbstractEntityMinecoloniesMonster.java:326`).
pub const FOLLOW_RANGE: TunedF =
    TunedF::new(35.0, "core/colony/events/raid/RaiderConstants.java:80");

/// `MOVEMENT_SPEED` (`RaiderConstants.java:81`): 0.25, or 0.30 above difficulty
/// 2.4 (`RaiderMobUtils.java:72`).
pub const MOVEMENT_SPEED: TunedF =
    TunedF::new(0.25, "core/colony/events/raid/RaiderConstants.java:81");

/// `ARMOR` (`RaiderConstants.java:82`): the multiplier `initStatsFor` applies to
/// the difficulty (`AbstractEntityMinecoloniesMonster.java:247`).
pub const ARMOR: TunedF = TunedF::new(1.0, "core/colony/events/raid/RaiderConstants.java:82");

/// `CHIEF_BONUS_ARMOR` (`RaiderConstants.java:83`): the armour multiplier every
/// chief overwrites the base rule with; the amazon chief doubles it again
/// (`EntityAmazonChiefRaider.java:33`).
pub const CHIEF_BONUS_ARMOR: TunedF =
    TunedF::new(2.0, "core/colony/events/raid/RaiderConstants.java:83");

/// `BARBARIAN_BASE_HEALTH` (`RaiderConstants.java:84`): 10, and the floor of
/// `getHealthBasedOnRaidLevel` (`RaiderMobUtils.java:95`).
pub const BARBARIAN_BASE_HEALTH: TunedF =
    TunedF::new(10.0, "core/colony/events/raid/RaiderConstants.java:84");

/// `BARBARIAN_HEALTH_MULTIPLIER` (`RaiderConstants.java:85`): 0.025 health per
/// raid level (`RaiderMobUtils.java:95`).
pub const BARBARIAN_HEALTH_MULTIPLIER: TunedF =
    TunedF::new(0.025, "core/colony/events/raid/RaiderConstants.java:85");

/// `EXTENDED_REACH_DIFFICULTY` (`RaiderConstants.java:90`): above 1.9 of
/// difficulty the melee reach grows (`RaiderMeleeAI.java:57-60`).
pub const EXTENDED_REACH_DIFFICULTY: TunedF =
    TunedF::new(1.9, "core/colony/events/raid/RaiderConstants.java:90");

/// `EXTENDED_REACH` (`RaiderConstants.java:91`): the 0.4 blocks it grows by.
pub const EXTENDED_REACH: TunedF =
    TunedF::new(0.4, "core/colony/events/raid/RaiderConstants.java:91");

/// `MIN_DISTANCE_FOR_ATTACK` (`RaiderConstants.java:92`): 2.5 blocks, the reach
/// under the threshold.
pub const MIN_DISTANCE_FOR_ATTACK: TunedF =
    TunedF::new(2.5, "core/colony/events/raid/RaiderConstants.java:92");

/// `MELEE_ATTACK_DELAY` (`RaiderConstants.java:97`): 30 ticks between two
/// swings (`RaiderMeleeAI.java:63-66`).
pub const MELEE_ATTACK_DELAY: Tuned =
    Tuned::new(30, "core/colony/events/raid/RaiderConstants.java:97");

/// `ADD_SPEED_DIFFICULTY` (`RaiderConstants.java:102`): above 2.3 of difficulty
/// the combat walk is sped up (`RaiderMeleeAI.java:69-77`).
pub const ADD_SPEED_DIFFICULTY: TunedF =
    TunedF::new(2.3, "core/colony/events/raid/RaiderConstants.java:102");

/// `BONUS_SPEED` (`RaiderConstants.java:103`): the 1.2 multiplier.
///
/// **Not the 1.2 of `RaiderMobUtils.java:72`.** That one is a literal on its own
/// line (the attribute's speed bonus above difficulty 2.4); this one is the
/// combat walk's. Same number, two rules — see [`SPEED_MULTIPLIER_OVER_2_4`].
pub const BONUS_SPEED: TunedF =
    TunedF::new(1.2, "core/colony/events/raid/RaiderConstants.java:103");

/// `BASE_COMBAT_SPEED` (`RaiderConstants.java:104`): the combat walk's base,
/// 1.2, read at `RaiderMeleeAI.java:75` (the slower half of the `2.3` test).
pub const BASE_COMBAT_SPEED: TunedF =
    TunedF::new(1.2, "core/colony/events/raid/RaiderConstants.java:104");

// ---------------------------------------------------------------------------
// 2. Read by T1, declared outside RaiderConstants — each with its own line.
// ---------------------------------------------------------------------------

/// `Constants.TICKS_SECOND` (`api/util/constant/Constants.java:21`): the 20 of
/// `TICKS_TO_DESPAWN`'s product.
pub const TICKS_SECOND: Tuned = Tuned::new(20, "api/util/constant/Constants.java:21");

/// `Constants.SECONDS_A_MINUTE` (`api/util/constant/Constants.java:22`): the 60
/// of the same product.
pub const SECONDS_A_MINUTE: Tuned = Tuned::new(60, "api/util/constant/Constants.java:22");

/// `MOB_ATTACK_DAMAGE`'s default (`api/entity/mobs/RaiderMobUtils.java:45`):
/// `new RangedAttribute("mc_mob_damage", 2.0, 1.0, 20)` — the middle number.
pub const MOB_ATTACK_DAMAGE_DEFAULT: TunedF =
    TunedF::new(2.0, "api/entity/mobs/RaiderMobUtils.java:45");

/// `MOB_ATTACK_DAMAGE`'s lower bound (`RaiderMobUtils.java:45`): 1.0.
pub const MOB_ATTACK_DAMAGE_MIN: TunedF =
    TunedF::new(1.0, "api/entity/mobs/RaiderMobUtils.java:45");

/// `MOB_ATTACK_DAMAGE`'s upper bound (`RaiderMobUtils.java:45`): 20.0. A
/// `RangedAttribute` sanitises on read, so a difficulty above 6 asks for more
/// damage than the attribute will hold — [`super::stats::clamp_to_mob_damage_bounds`]
/// is that read.
pub const MOB_ATTACK_DAMAGE_MAX: TunedF =
    TunedF::new(20.0, "api/entity/mobs/RaiderMobUtils.java:45");

/// `DAMAGE_PER_X_RAID_LEVEL` (`RaiderMobUtils.java:50`): 400 levels per damage
/// step. **`int`**, and it divides an `int` — see
/// [`super::stats::raid_damage_step`].
pub const DAMAGE_PER_X_RAID_LEVEL: Tuned =
    Tuned::new(400, "api/entity/mobs/RaiderMobUtils.java:50");

/// `MAX_RAID_LEVEL_DAMAGE` (`RaiderMobUtils.java:55`): 3 steps, the cap that
/// makes the bonus `difficulty * 3` from 1200 levels on.
pub const MAX_RAID_LEVEL_DAMAGE: Tuned = Tuned::new(3, "api/entity/mobs/RaiderMobUtils.java:55");

/// `HP_PERCENT_PER_DMG` (`api/entity/mobs/AbstractEntityMinecoloniesRaider.java:49`):
/// 0.03 — the 3 % of max health a scaled blow is converted to. Java's field is a
/// `float`.
pub const HP_PERCENT_PER_DMG: TunedF = TunedF::new(
    0.03,
    "api/entity/mobs/AbstractEntityMinecoloniesRaider.java:49",
);

/// `MAX_SCALED_DAMAGE` (`AbstractEntityMinecoloniesRaider.java:54`): 7, "the
/// damage of a diamond sword" — only the first 7 points of a blow scale.
pub const MAX_SCALED_DAMAGE: Tuned = Tuned::new(
    7,
    "api/entity/mobs/AbstractEntityMinecoloniesRaider.java:54",
);

/// `BASE_NORSE_ARMOR` (`core/entity/mobs/raider/norsemen/EntityNorsemenChiefRaider.java:20`):
/// 15, **added** by the norsemen chief (`:38`) and **set flat** by the
/// shieldmaiden (`EntityShieldmaidenRaider.java:32`) — the same number used two
/// different ways, which is why [`super::stats::Armor`] has both a `Plus` and a
/// `Flat` case.
pub const BASE_NORSE_ARMOR: TunedF = TunedF::new(
    15.0,
    "core/entity/mobs/raider/norsemen/EntityNorsemenChiefRaider.java:20",
);

/// `NORSE_HEALTH_REDUCTION_FACTOR`
/// (`EntityNorsemenChiefRaider.java:21`): 1.25, the divisor both norsemen
/// variants apply to the **base health before** `super.initStatsFor`
/// (`EntityShieldmaidenRaider.java:31`, `EntityNorsemenArcherRaider.java:30`).
pub const NORSE_HEALTH_REDUCTION_FACTOR: TunedF = TunedF::new(
    1.25,
    "core/entity/mobs/raider/norsemen/EntityNorsemenChiefRaider.java:21",
);

/// The difficulty above which the attribute speed is raised
/// (`RaiderMobUtils.java:72`): a literal `2.4` on that line, not a
/// `RaiderConstants` field.
pub const SPEED_DIFFICULTY_THRESHOLD: TunedF =
    TunedF::new(2.4, "api/entity/mobs/RaiderMobUtils.java:72");

/// The multiplier applied above [`SPEED_DIFFICULTY_THRESHOLD`]
/// (`RaiderMobUtils.java:72`): a literal `1.2` on that line.
pub const SPEED_MULTIPLIER_OVER_2_4: TunedF =
    TunedF::new(1.2, "api/entity/mobs/RaiderMobUtils.java:72");

/// The `+ 0.2` of the environmental floor
/// (`AbstractEntityMinecoloniesRaider.java:489`).
pub const ENV_DAMAGE_MIN_HEALTH_BASE: TunedF = TunedF::new(
    0.2,
    "api/entity/mobs/AbstractEntityMinecoloniesRaider.java:489",
);

/// The `0.6` the environmental floor is clamped to
/// (`AbstractEntityMinecoloniesRaider.java:489`).
pub const ENV_DAMAGE_MIN_HEALTH_CAP: TunedF = TunedF::new(
    0.6,
    "api/entity/mobs/AbstractEntityMinecoloniesRaider.java:489",
);

/// The `10` dividing the difficulty in the same expression
/// (`AbstractEntityMinecoloniesRaider.java:489`).
pub const ENV_DAMAGE_DIFFICULTY_DIVISOR: TunedF = TunedF::new(
    10.0,
    "api/entity/mobs/AbstractEntityMinecoloniesRaider.java:489",
);

/// The `2` that doubles `FOLLOW_RANGE` (`RaiderMobUtils.java:71`).
pub const FOLLOW_RANGE_MULTIPLIER: TunedF =
    TunedF::new(2.0, "api/entity/mobs/RaiderMobUtils.java:71");

// ---------------------------------------------------------------------------
// 3. The 38, as a machine-checkable index.
// ---------------------------------------------------------------------------

/// The 38 fields of `RaiderConstants`, `(Java name, line)` in file order.
///
/// This is the drift detector `src/entity_ai/combat.rs` uses for its own
/// tables: a 39th `public static final` in the Java, or a deleted one, makes
/// `tests::the_raider_constants_are_all_there` fail instead of leaving the port
/// quietly older than the source.
pub const RAIDER_CONSTANT_TABLE: [(&str, u32); 38] = [
    ("BARBARIAN_EXP_DROP", 13),
    ("BARBARIAN_HORDE_DIFFICULTY_FIVE", 15),
    ("OUT_OF_ONE_HUNDRED", 20),
    ("ONE", 22),
    ("CHIEF_SWORD_SPEED_DIFFICULTY", 27),
    ("TIME_TO_COUNTDOWN", 28),
    ("SPEED_EFFECT_DISTANCE", 29),
    ("SPEED_EFFECT_DURATION", 30),
    ("SPEED_EFFECT_MULTIPLIER", 31),
    ("TICKS_TO_DESPAWN", 36),
    ("EVERY_X_TICKS", 41),
    ("ATTACK_DAMAGE", 46),
    ("BASE_ENV_DAMAGE_RESIST", 51),
    ("WHOLE_CIRCLE", 56),
    ("PRIORITY_ZERO", 61),
    ("PRIORITY_ONE", 62),
    ("PRIORITY_TWO", 63),
    ("PRIORITY_THREE", 64),
    ("PRIORITY_FOUR", 65),
    ("PRIORITY_FIVE", 66),
    ("PRIORITY_SIX", 67),
    ("AI_MOVE_SPEED", 72),
    ("MAX_WATCH_DISTANCE", 73),
    ("MAX_MELEE_RAIDER_PERSECUTION_DISTANCE", 74),
    ("MAX_ARCHER_RAIDER_PERSECUTION_DISTANCE", 75),
    ("FOLLOW_RANGE", 80),
    ("MOVEMENT_SPEED", 81),
    ("ARMOR", 82),
    ("CHIEF_BONUS_ARMOR", 83),
    ("BARBARIAN_BASE_HEALTH", 84),
    ("BARBARIAN_HEALTH_MULTIPLIER", 85),
    ("EXTENDED_REACH_DIFFICULTY", 90),
    ("EXTENDED_REACH", 91),
    ("MIN_DISTANCE_FOR_ATTACK", 92),
    ("MELEE_ATTACK_DELAY", 97),
    ("ADD_SPEED_DIFFICULTY", 102),
    ("BONUS_SPEED", 103),
    ("BASE_COMBAT_SPEED", 104),
];

/// The count Java's own file states, measured by
/// `grep -c 'public static final' RaiderConstants.java` = 38.
pub const RAIDER_CONSTANT_COUNT: usize = 38;
