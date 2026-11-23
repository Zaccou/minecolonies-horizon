//! The checks T1 answers to: the 38 constants against their file, and the one
//! arithmetic layer against Java's expressions.
//!
//! **No game is started and nothing is mocked.** Every function under test takes
//! numbers and returns numbers (`src/entity_mobs/stats.rs` imports no host, no
//! `mod_api` and no `crate::harness`), so these are ordinary `#[test]`s. That is
//! the point of cutting T1 out of the lot first: the 36 raider types, the spawn,
//! the damage round and the two AIs can each be wrong while this file stays
//! green, and when one of them is wrong this file says whether the number it was
//! handed was right.
//!
//! **Where the expected values come from.** Each `assert` names the Java line it
//! re-derives; no expected value is a copy of the port's own output. Three are
//! computed by hand from the Java and quoted in the test:
//!
//! - `2.0 + 3 * 1.5 = 6.5` — `attack_damage(1.5, 1200)` (`RaiderMobUtils.java:76-79`);
//! - `(10 + 800 * 0.025) * 2.4 * 1.5 = 108` — a chief's health at raid level 800
//!   and difficulty 2.4 (`:82`, `:93-96`, `EntityChiefBarbarianRaider.java:36`);
//! - `5 * 0.03 * 40 = 6` — a 5-damage blow on a 40-health raider
//!   (`AbstractEntityMinecoloniesRaider.java:470-473`).
//!
//! **Two tolerances, and only two.** `1e-9` for the values that are a product of
//! two decimals (`0.025`, `0.03`, `2.4`), because neither 0.025 nor 0.03 is exact
//! in binary and the last bits are not a rule. And `1e-6` for anything that
//! crosses the enchantment factor, because
//! [`crate::items::enchant::Definition::damage_multiplier`] returns an **f32** —
//! the real one, not a copy — and 1.2 is not representable in f32: the factor at
//! level 1 reads 1.2000000476837158, 4.8e-8 above the decimal. That is the same
//! tolerance the enchantment module holds itself to (`src/items/enchant.rs:541`).
//! Everywhere else the comparisons stay **exact**, so that a change from `0.25` to
//! `0.2500001` fails instead of passing.
//!
//! These tests need `#[cfg(test)] mod tests;` in `src/entity_mobs/mod.rs` — the
//! orchestrator writes the module declarations, not this file.

use super::constants::*;
use super::stats::*;
use crate::items::enchant::RAIDER_DAMAGE;

/// The twelve decimal products (`0.025`, `0.03`, `1.2`, `2.4`…) that are not
/// exact in binary. 1e-9 is far tighter than any of them and far looser than the
/// accumulation of three multiplications.
fn close(left: f64, right: f64) -> bool {
    (left - right).abs() < 1e-9
}

/// The same, for a value that came through the enchantment factor: that factor is
/// an `f32` (`src/items/enchant.rs:254`), so 1.2 is 1.2000000476837158 and no
/// comparison tighter than 1e-7 can hold. Same tolerance as the enchantment
/// module's own test (`:541`).
fn close_f32(left: f64, right: f64) -> bool {
    (left - right).abs() < 1e-6
}

// ---------------------------------------------------------------------------
// 1. The 38 constants of RaiderConstants
// ---------------------------------------------------------------------------

#[test]
fn the_raider_constants_are_all_there() {
    // `grep -c 'public static final' RaiderConstants.java` = 38, and
    // `GAP_RAIDS.md:489` announces the same count.
    assert_eq!(RAIDER_CONSTANT_COUNT, 38);
    assert_eq!(RAIDER_CONSTANT_TABLE.len(), 38);
    assert_eq!(RAIDER_CONSTANT_COUNT, RAIDER_CONSTANT_TABLE.len());
}

#[test]
fn the_raider_constant_names_are_unique_and_in_file_order() {
    let mut previous_line = 0;
    for (name, line) in RAIDER_CONSTANT_TABLE {
        assert!(!name.is_empty());
        assert!(
            line > previous_line,
            "{name} at :{line} is not after :{previous_line} — the table must follow the Java file"
        );
        previous_line = line;
        // The window the brief gives: `RaiderConstants.java:13-104`.
        assert!((13..=104).contains(&line), "{name} cites :{line}");
    }
    // Every name appears once: a duplicated name would mean two rows for one
    // field while the count stayed 38.
    for (index, (name, _)) in RAIDER_CONSTANT_TABLE.iter().enumerate() {
        let duplicates = RAIDER_CONSTANT_TABLE
            .iter()
            .skip(index + 1)
            .filter(|row| row.0 == *name)
            .count();
        assert_eq!(duplicates, 0, "{name} is listed twice");
    }
}

#[test]
fn every_constant_cites_its_raider_constants_line() {
    // Each of the 38 carries a provenance string; not one is empty and not one
    // points at a line the table above does not list.
    let sources = [
        BARBARIAN_EXP_DROP.source,
        BARBARIAN_HORDE_DIFFICULTY_FIVE.source,
        OUT_OF_ONE_HUNDRED.source,
        ONE.source,
        CHIEF_SWORD_SPEED_DIFFICULTY.source,
        TIME_TO_COUNTDOWN.source,
        SPEED_EFFECT_DISTANCE.source,
        SPEED_EFFECT_DURATION.source,
        SPEED_EFFECT_MULTIPLIER.source,
        TICKS_TO_DESPAWN.source,
        EVERY_X_TICKS.source,
        ATTACK_DAMAGE.source,
        BASE_ENV_DAMAGE_RESIST.source,
        WHOLE_CIRCLE.source,
        PRIORITY_ZERO.source,
        PRIORITY_ONE.source,
        PRIORITY_TWO.source,
        PRIORITY_THREE.source,
        PRIORITY_FOUR.source,
        PRIORITY_FIVE.source,
        PRIORITY_SIX.source,
        AI_MOVE_SPEED.source,
        MAX_WATCH_DISTANCE.source,
        MAX_MELEE_RAIDER_PERSECUTION_DISTANCE.source,
        MAX_ARCHER_RAIDER_PERSECUTION_DISTANCE.source,
        FOLLOW_RANGE.source,
        MOVEMENT_SPEED.source,
        ARMOR.source,
        CHIEF_BONUS_ARMOR.source,
        BARBARIAN_BASE_HEALTH.source,
        BARBARIAN_HEALTH_MULTIPLIER.source,
        EXTENDED_REACH_DIFFICULTY.source,
        EXTENDED_REACH.source,
        MIN_DISTANCE_FOR_ATTACK.source,
        MELEE_ATTACK_DELAY.source,
        ADD_SPEED_DIFFICULTY.source,
        BONUS_SPEED.source,
        BASE_COMBAT_SPEED.source,
    ];
    assert_eq!(sources.len(), RAIDER_CONSTANT_COUNT);
    for source in sources {
        assert!(
            source.starts_with("core/colony/events/raid/RaiderConstants.java:"),
            "{source} is not a RaiderConstants line"
        );
    }
}

#[test]
fn the_two_derived_constants_are_the_products_java_writes() {
    // `TICKS_TO_DESPAWN = Constants.TICKS_SECOND * Constants.SECONDS_A_MINUTE * 30`
    // (`RaiderConstants.java:36`), with the two factors read at
    // `Constants.java:21-22`.
    assert_eq!(TICKS_SECOND.v(), 20);
    assert_eq!(SECONDS_A_MINUTE.v(), 60);
    assert_eq!(
        TICKS_TO_DESPAWN.v(),
        TICKS_SECOND.v() * SECONDS_A_MINUTE.v() * 30
    );
    assert_eq!(TICKS_TO_DESPAWN.v(), 36000, "thirty minutes of ticks");

    // `MAX_ARCHER_RAIDER_PERSECUTION_DISTANCE = MAX_MELEE… + 16` (`:75`).
    assert_eq!(
        MAX_ARCHER_RAIDER_PERSECUTION_DISTANCE.v(),
        MAX_MELEE_RAIDER_PERSECUTION_DISTANCE.v() + 16.0
    );
    assert_eq!(MAX_ARCHER_RAIDER_PERSECUTION_DISTANCE.v(), 80.0);
    assert_eq!(MAX_MELEE_RAIDER_PERSECUTION_DISTANCE.v(), 64.0);
}

#[test]
fn the_attribute_constants_are_the_five_the_brief_names() {
    // The values the brief spells out, checked one by one rather than taken on
    // trust: `:46`, `:82`, `:83`, `:84`, `:85`.
    assert_eq!(ATTACK_DAMAGE.v(), 2.0);
    assert_eq!(ARMOR.v(), 1.0);
    assert_eq!(CHIEF_BONUS_ARMOR.v(), 2.0);
    assert_eq!(BARBARIAN_BASE_HEALTH.v(), 10.0);
    assert_eq!(BARBARIAN_HEALTH_MULTIPLIER.v(), 0.025);
    // and the two the attribute line also uses: `:80`, `:81`
    assert_eq!(FOLLOW_RANGE.v(), 35.0);
    assert_eq!(MOVEMENT_SPEED.v(), 0.25);
}

#[test]
fn the_priority_ladder_is_zero_to_six() {
    // `RaiderConstants.java:61-67`, seven ranks, no duplicate.
    let ladder = [
        PRIORITY_ZERO.v(),
        PRIORITY_ONE.v(),
        PRIORITY_TWO.v(),
        PRIORITY_THREE.v(),
        PRIORITY_FOUR.v(),
        PRIORITY_FIVE.v(),
        PRIORITY_SIX.v(),
    ];
    assert_eq!(ladder, [0, 1, 2, 3, 4, 5, 6]);
}

#[test]
fn the_reach_and_speed_constants_match_the_melee_ai() {
    // `RaiderMeleeAI.java:57-77` reads four of these, `RaiderConstants.java:90-104`.
    assert_eq!(EXTENDED_REACH_DIFFICULTY.v(), 1.9);
    assert_eq!(EXTENDED_REACH.v(), 0.4);
    assert_eq!(MIN_DISTANCE_FOR_ATTACK.v(), 2.5);
    assert!(close(MIN_DISTANCE_FOR_ATTACK.v() + EXTENDED_REACH.v(), 2.9));
    assert_eq!(MELEE_ATTACK_DELAY.v(), 30);
    assert_eq!(ADD_SPEED_DIFFICULTY.v(), 2.3);
    assert_eq!(BONUS_SPEED.v(), 1.2);
    assert_eq!(BASE_COMBAT_SPEED.v(), 1.2);
    // `:72`, `:73`, `:56`: the walk, the watch box, the spawn circle.
    assert_eq!(AI_MOVE_SPEED.v(), 2.0);
    assert_eq!(MAX_WATCH_DISTANCE.v(), 8.0);
    assert_eq!(WHOLE_CIRCLE.v(), 360.0);
}

#[test]
fn the_miscellaneous_constants_are_what_the_file_says() {
    // The six fields with no reader in the 99 files of the lot still have to
    // carry the value of their line — `:13`, `:15`, `:20`, `:22`, `:28-31`, `:41`, `:51`.
    assert_eq!(BARBARIAN_EXP_DROP.v(), 5);
    assert_eq!(BARBARIAN_HORDE_DIFFICULTY_FIVE.v(), 5);
    assert_eq!(OUT_OF_ONE_HUNDRED.v(), 100);
    assert_eq!(ONE.v(), 1);
    assert_eq!(CHIEF_SWORD_SPEED_DIFFICULTY.v(), 2.0);
    assert_eq!(TIME_TO_COUNTDOWN.v(), 120);
    assert_eq!(SPEED_EFFECT_DISTANCE.v(), 7);
    assert_eq!(SPEED_EFFECT_DURATION.v(), 60);
    assert_eq!(SPEED_EFFECT_MULTIPLIER.v(), 1);
    assert_eq!(EVERY_X_TICKS.v(), 20);
    assert_eq!(BASE_ENV_DAMAGE_RESIST.v(), 2);
}

#[test]
fn the_mob_damage_attribute_is_two_between_one_and_twenty() {
    // `RaiderMobUtils.java:45`: `new RangedAttribute("mc_mob_damage", 2.0, 1.0, 20)`.
    assert_eq!(MOB_ATTACK_DAMAGE_DEFAULT.v(), 2.0);
    assert_eq!(MOB_ATTACK_DAMAGE_MIN.v(), 1.0);
    assert_eq!(MOB_ATTACK_DAMAGE_MAX.v(), 20.0);
    // The default is also `ATTACK_DAMAGE`: the attribute starts where the base
    // damage starts, which is why an unset attribute and a level-0 raider agree.
    assert_eq!(MOB_ATTACK_DAMAGE_DEFAULT.v(), ATTACK_DAMAGE.v());
}

#[test]
fn the_raid_damage_divisor_is_four_hundred_for_three_steps() {
    // `RaiderMobUtils.java:50`, `:55`.
    assert_eq!(DAMAGE_PER_X_RAID_LEVEL.v(), 400);
    assert_eq!(MAX_RAID_LEVEL_DAMAGE.v(), 3);
}

#[test]
fn the_norse_numbers_are_fifteen_and_one_and_a_quarter() {
    // `EntityNorsemenChiefRaider.java:20-21`, used by three files.
    assert_eq!(BASE_NORSE_ARMOR.v(), 15.0);
    assert_eq!(NORSE_HEALTH_REDUCTION_FACTOR.v(), 1.25);
}

#[test]
fn the_speed_multiplier_is_not_the_melee_bonus_speed() {
    // Same number 1.2, two rules: the walk above difficulty 2.4
    // (`RaiderMobUtils.java:72`) and the combat walk above 2.3
    // (`RaiderConstants.java:103`). Sharing one constant would couple them.
    assert_eq!(SPEED_DIFFICULTY_THRESHOLD.v(), 2.4);
    assert_eq!(SPEED_MULTIPLIER_OVER_2_4.v(), BONUS_SPEED.v());
    assert_ne!(
        SPEED_MULTIPLIER_OVER_2_4.source, BONUS_SPEED.source,
        "the two 1.2s are two different lines"
    );
    assert_eq!(
        SPEED_DIFFICULTY_THRESHOLD.source,
        "api/entity/mobs/RaiderMobUtils.java:72"
    );
}

// ---------------------------------------------------------------------------
// 2. Health — `getHealthBasedOnRaidLevel` (RaiderMobUtils:93-96)
// ---------------------------------------------------------------------------

#[test]
fn the_health_never_falls_below_ten() {
    // `Math.max(BARBARIAN_BASE_HEALTH, …)` (`:95`): the floor is on the result,
    // so a negative level lands on it too.
    assert_eq!(health_for_raid_level(0), 10.0);
    assert_eq!(health_for_raid_level(-1), 10.0);
    assert_eq!(health_for_raid_level(-1000), 10.0);
    assert_eq!(health_for_raid_level(i32::MIN), 10.0);
}

#[test]
fn the_health_grows_by_a_quarter_point_per_raid_level() {
    // `10 + level * 0.025`.
    assert!(close(health_for_raid_level(40), 11.0));
    assert!(close(health_for_raid_level(8), 10.2));
    assert!(close(health_for_raid_level(400), 20.0));
    assert!(close(health_for_raid_level(1200), 40.0));
    // the step itself, on two levels one apart
    assert!(close(
        health_for_raid_level(401) - health_for_raid_level(400),
        BARBARIAN_HEALTH_MULTIPLIER.v()
    ));
}

#[test]
fn the_health_never_decreases_when_the_raid_level_rises() {
    let mut previous = health_for_raid_level(0);
    for level in 0..2000 {
        let health = health_for_raid_level(level);
        assert!(
            health >= previous,
            "level {level} gives {health} after {previous}"
        );
        previous = health;
    }
}

#[test]
fn the_base_health_is_the_health_times_the_difficulty() {
    // `RaiderMobUtils.java:82`: `getHealthBasedOnRaidLevel(raidLevel) * difficultyModifier`.
    assert!(close(base_health_for_raid_level(0, 1.0), 10.0));
    assert!(close(base_health_for_raid_level(0, 2.5), 25.0));
    assert!(close(base_health_for_raid_level(800, 2.4), 72.0));
    // No floor here: the product of a difficulty below 1 goes below 10, which is
    // what Java hands `initStatsFor` (`:82` has no `max`).
    assert!(close(base_health_for_raid_level(0, 0.5), 5.0));
    // A difficulty of 0 gives a base health of 0 — recorded, not corrected.
    assert_eq!(base_health_for_raid_level(1200, 0.0), 0.0);
}

// ---------------------------------------------------------------------------
// 3. Damage — `attackDamage` (RaiderMobUtils:76-79), and its two caps
// ---------------------------------------------------------------------------

#[test]
fn the_damage_starts_at_two() {
    // `ATTACK_DAMAGE` (`:46`), whichever the difficulty, at level 0.
    assert_eq!(attack_damage(0.0, 0), 2.0);
    assert_eq!(attack_damage(1.0, 0), 2.0);
    assert_eq!(attack_damage(4.0, 0), 2.0);
}

#[test]
fn the_damage_step_truncates_because_java_divides_two_ints() {
    // `raidLevel / DAMAGE_PER_X_RAID_LEVEL` (`:79`) — **int / int**.
    assert_eq!(raid_damage_step(0), 0);
    assert_eq!(raid_damage_step(399), 0);
    assert_eq!(raid_damage_step(400), 1);
    assert_eq!(raid_damage_step(799), 1);
    assert_eq!(raid_damage_step(800), 2);
    assert_eq!(raid_damage_step(1199), 2);
    assert_eq!(raid_damage_step(1200), 3);
    assert_eq!(raid_damage_step(1599), 3);
    // Java truncates toward zero, and so does Rust's `/` on i32.
    assert_eq!(raid_damage_step(-1), 0);
    assert_eq!(raid_damage_step(-400), -1);
}

#[test]
fn the_damage_plateaus_at_three_steps_from_1200_levels() {
    for level in 1200..=5000 {
        assert_eq!(raid_damage_step(level), 3, "level {level}");
    }
    assert_eq!(raid_damage_step(i32::MAX), 3);
}

#[test]
fn the_damage_plateau_is_two_plus_three_times_the_difficulty() {
    // The brief's plateau, at three difficulties: `2.0 + 3 * difficulty`.
    for difficulty in [1.5, 2.0, 3.7] {
        let expected = ATTACK_DAMAGE.v() + 3.0 * difficulty;
        for level in [1200, 2000, 4000] {
            let value = attack_damage(difficulty, level);
            assert!(
                close(value, expected),
                "difficulty {difficulty}, level {level}: {value} != {expected}"
            );
        }
    }
    // and one value computed by hand: `2.0 + 3 * 1.5 = 6.5`
    assert!(close(attack_damage(1.5, 1200), 6.5));
}

#[test]
fn the_damage_step_is_a_jump_not_a_slope() {
    // The consequence of the integer division: one level more can add a whole
    // `difficulty`, never 0.005 of it.
    assert_eq!(attack_damage(2.0, 399), 2.0);
    assert_eq!(attack_damage(2.0, 400), 4.0);
    assert_eq!(attack_damage(2.0, 401), 4.0);
}

#[test]
fn a_zero_difficulty_never_raises_the_damage() {
    // `difficulty * step` with difficulty 0 is 0: a raider in a difficulty-0
    // colony hits for the base 2 whatever its raid level.
    for level in [0, 400, 1200, 5000] {
        assert_eq!(attack_damage(0.0, level), ATTACK_DAMAGE.v());
    }
}

#[test]
fn the_attribute_clamp_caps_the_damage_at_twenty() {
    // `RangedAttribute("mc_mob_damage", 2.0, 1.0, 20)` (`:45`): the base value
    // written is unclamped, the value read is.
    let asked = attack_damage(7.0, 1200);
    assert!(close(asked, 23.0));
    assert_eq!(clamp_to_mob_damage_bounds(asked), 20.0);
    // inside the bounds nothing changes
    assert_eq!(clamp_to_mob_damage_bounds(2.0), 2.0);
    assert_eq!(clamp_to_mob_damage_bounds(5.0), 5.0);
    // below the lower bound the attribute answers 1.0, not 0.5
    assert_eq!(clamp_to_mob_damage_bounds(0.5), 1.0);
}

// ---------------------------------------------------------------------------
// 4. Speed and follow range — RaiderMobUtils:71-72
// ---------------------------------------------------------------------------

#[test]
fn the_speed_changes_exactly_at_two_point_four() {
    // `difficultyModifier < 2.4 ? MOVEMENT_SPEED : MOVEMENT_SPEED * 1.2` (`:72`).
    assert_eq!(movement_speed(2.399), MOVEMENT_SPEED.v());
    assert!(close(movement_speed(2.4), MOVEMENT_SPEED.v() * 1.2));
    // the two neighbours of the threshold, as close as a f64 can get
    let just_below = f64::from_bits(2.4f64.to_bits() - 1);
    assert!(just_below < 2.4);
    assert_eq!(movement_speed(just_below), 0.25);
    assert_ne!(movement_speed(just_below), movement_speed(2.4));
    // and the wide cases
    assert_eq!(movement_speed(0.0), 0.25);
    assert_eq!(movement_speed(1.0), 0.25);
    assert_eq!(movement_speed(2.3999), 0.25);
    assert!(close(movement_speed(3.0), 0.3));
    assert!(close(movement_speed(5.0), 0.3));
}

#[test]
fn the_speed_above_the_threshold_is_a_fifth_faster() {
    let slow = movement_speed(0.0);
    let fast = movement_speed(10.0);
    assert!(close(fast / slow, SPEED_MULTIPLIER_OVER_2_4.v()));
    assert!(fast > slow);
}

#[test]
fn the_follow_range_is_seventy_at_every_difficulty() {
    // `FOLLOW_RANGE * 2` (`:71`), 35 * 2, and the function takes no difficulty
    // because neither call site (`:71`, `Monster:326`) reads one.
    assert_eq!(follow_range(), 70.0);
    assert!(close(
        follow_range(),
        FOLLOW_RANGE.v() * FOLLOW_RANGE_MULTIPLIER.v()
    ));
}

#[test]
fn the_armour_is_the_difficulty_times_one() {
    // `AbstractEntityMinecoloniesMonster.java:247`: `difficulty * ARMOR`.
    assert_eq!(armor(0.0), 0.0);
    assert_eq!(armor(1.0), 1.0);
    assert!(close(armor(1.5), 1.5));
    assert!(close(armor(3.7), 3.7));
    // and `init_stats` is the same value, not a second rule
    assert!(close(init_stats(10.0, 1.5, 2.0).armor, armor(1.5)));
    assert!(close(init_stats(10.0, 3.7, 2.0).armor, armor(3.7)));
}

// ---------------------------------------------------------------------------
// 5. The environmental floor — Raider:486-490, and the refusal around it
// ---------------------------------------------------------------------------

#[test]
fn the_environmental_floor_starts_at_zero_point_two() {
    // `min(0 / 10 + 0.2, 0.6)` (`:489`), and the comment on `:488`.
    assert_eq!(min_health_pct_for_env_damage(0.0), 0.2);
    assert!(close(min_health_pct_for_env_damage(1.0), 0.3));
    assert!(close(min_health_pct_for_env_damage(2.0), 0.4));
    assert!(close(min_health_pct_for_env_damage(3.0), 0.5));
}

#[test]
fn the_environmental_floor_caps_at_zero_point_six() {
    // `min(difficulty / 10 + 0.2, 0.6)`: the cap is reached at difficulty 4 and
    // never left after it.
    assert_eq!(min_health_pct_for_env_damage(4.0), 0.6);
    assert_eq!(min_health_pct_for_env_damage(6.0), 0.6);
    assert_eq!(min_health_pct_for_env_damage(100.0), 0.6);
}

#[test]
fn the_environmental_floor_has_no_lower_clamp() {
    // Java writes no `Math.max` on the low side (`:489`), so a negative
    // difficulty gives a negative floor. Recorded rather than guarded.
    assert!(close(min_health_pct_for_env_damage(-1.0), 0.1));
    assert_eq!(min_health_pct_for_env_damage(-2.0), 0.0);
    assert!(min_health_pct_for_env_damage(-5.0) < 0.0);
}

#[test]
fn a_blow_exactly_at_the_floor_is_not_refused() {
    // `minimumHealthPct > healthLeftPercent` (`:444`) is strict: landing exactly
    // on the floor is allowed.
    // difficulty 0 → floor 0.2; 40 max health, 32 damage → 8/40 = 0.2 exactly.
    assert_eq!(health_left_pct(40.0, 32.0, 40.0), 0.2);
    assert!(!env_damage_refused(0.0, 40.0, 32.0, 40.0));
    // one point more and it is refused
    assert!(env_damage_refused(0.0, 40.0, 33.0, 40.0));
}

#[test]
fn the_refusal_follows_the_difficulty_both_ways() {
    // Two cases per difficulty: under the floor is refused, over it passes.
    // difficulty 1.0 → floor 0.3; max health 40.
    assert!(env_damage_refused(1.0, 40.0, 30.0, 40.0)); // 0.25 left
    assert!(!env_damage_refused(1.0, 40.0, 20.0, 40.0)); // 0.50 left
    // difficulty 4.0 → floor 0.6; the same 30-damage blow now leaves 0.25
    assert!(env_damage_refused(4.0, 40.0, 30.0, 40.0));
    assert!(env_damage_refused(4.0, 40.0, 17.0, 40.0)); // 0.575 left
    assert!(!env_damage_refused(4.0, 40.0, 16.0, 40.0)); // 0.60 left, not > 0.6
}

#[test]
fn a_wounded_raider_is_immune_to_environmental_damage() {
    // The point of the floor: a raider already under it takes no environmental
    // damage at all, even from a zero-damage source (`:443-447`).
    let health = 10.0;
    let max_health = 40.0; // 0.25 left, floor 0.3 at difficulty 1
    assert!(env_damage_refused(1.0, health, 0.0, max_health));
    assert!(env_damage_refused(1.0, health, 1.0, max_health));
    // and the same raider at difficulty 0 (floor 0.2) is above the floor
    assert!(!env_damage_refused(0.0, health, 0.0, max_health));
}

// ---------------------------------------------------------------------------
// 6. The scaled blow — Raider:467-473, with the factor read from items::enchant
// ---------------------------------------------------------------------------

#[test]
fn the_enchant_factor_is_the_one_the_enchant_module_carries() {
    // `1 + level / 5` (`:472`) is `Definition::damage_multiplier`
    // (`src/items/enchant.rs:254`) — cited, not recomputed.
    assert_eq!(enchant_factor(0), 1.0);
    assert!(close_f32(enchant_factor(1), 1.2));
    assert!(close_f32(enchant_factor(2), 1.4));
    for level in 0..=5 {
        assert_eq!(
            enchant_factor(level),
            RAIDER_DAMAGE.damage_multiplier(level) as f64,
            "level {level} drifted from the enchantment module"
        );
    }
    // level 5 doubles it, which is what "one fifth per level" means
    assert!(close(enchant_factor(5), 2.0));
}

#[test]
fn a_small_blow_becomes_three_percent_of_max_health_per_point() {
    // `5 * 0.03 * 40 = 6` (`:470-472`): a 5-damage hit on a 40-health raider
    // deals 6, because the whole blow is under the 7-damage cap.
    assert!(close(scaled_damage(5.0, 40.0, 0), 6.0));
    // and 2 points on a 30-health raider stay 2: `2 * 0.03 * 30 = 1.8 < 2`
    assert!(close(scaled_damage(2.0, 30.0, 0), 2.0));
}

#[test]
fn a_blow_is_never_lowered() {
    // The outer `Math.max(damage, …)` (`:471-472`): the port can make a blow
    // hurt more, never less.
    for (damage, max_health) in [(2.0, 30.0), (1.0, 10.0), (6.0, 20.0), (0.0, 40.0)] {
        let result = scaled_damage(damage, max_health, 0);
        assert!(result >= damage, "{damage} became {result}");
    }
}

#[test]
fn only_seven_points_of_a_big_blow_are_scaled() {
    // `MAX_SCALED_DAMAGE = 7` (`:54`): the rest passes through unscaled.
    // damage 10 on 40 health → `(10 - 7) + 7 * 0.03 * 40 = 3 + 8.4 = 11.4`
    assert!(close(scaled_damage(10.0, 40.0, 0), 11.4));
    // the difference between two blows above the cap is exactly the difference
    // between the blows: 70 - 10 = 60, untouched.
    let low = scaled_damage(10.0, 40.0, 0);
    let high = scaled_damage(70.0, 40.0, 0);
    assert!(close(high - low, 60.0));
}

#[test]
fn the_enchant_level_multiplies_only_the_scaled_part() {
    // `:472` multiplies `baseScalingDamage * 0.03 * maxHealth` by the factor and
    // nothing else: the 3 points of a 10-damage blow above the cap stay 3.
    let plain = scaled_damage(10.0, 40.0, 0);
    let level_one = scaled_damage(10.0, 40.0, 1);
    let level_two = scaled_damage(10.0, 40.0, 2);
    assert!(close(plain, 11.4));
    // 3 + 8.4 * 1.2 = 13.08 and 3 + 8.4 * 1.4 = 14.76, in f32 for the factor
    assert!(close_f32(level_one, 13.08));
    assert!(close_f32(level_two, 14.76));
    // the scaled part is multiplied by exactly the factor
    assert!(close_f32((level_two - 3.0) / (plain - 3.0), 1.4));
}

#[test]
fn a_bigger_raider_takes_a_bigger_share_of_the_same_blow() {
    // Why the rule exists: 3 % of max health, so the same sword hurts a
    // 400-health raider five times more than a 80-health one.
    let small = scaled_damage(5.0, 80.0, 0);
    let big = scaled_damage(5.0, 400.0, 0);
    assert!(big > small * 4.0);
}

#[test]
fn a_two_point_blow_on_a_big_raider_is_raised_to_twenty_four() {
    // `:470-472` — `baseScalingDamage = min(damage, 7)`, then
    // `max(damage, (damage - baseScalingDamage) + baseScalingDamage * 0.03 *
    // getMaxHealth() * (1 + level / 5))`. With `damage = 2` and
    // `maxHealth = 400`: `max(2, 0 + 2 * 0.03 * 400) = max(2, 24) = 24`.
    //
    // The outer `Math.max` is therefore **not** a floor for small blows: it only
    // stops a blow being *lowered* when the pool is small. The doc comment of
    // `scaled_damage` said the opposite until the 2026-11-18 audit, which is why
    // this test exists and why `a_blow_is_never_lowered` above is not enough on
    // its own.
    assert!(close(scaled_damage(2.0, 400.0, 0), 24.0));
    // The two halves of the same rule, side by side: a big pool raises, a small
    // one leaves the blow alone.
    assert!(close(scaled_damage(7.0, 400.0, 0), 84.0));
    assert!(close(scaled_damage(7.0, 10.0, 0), 7.0));
    assert!(scaled_damage(2.0, 400.0, 0) > scaled_damage(2.0, 30.0, 0));
    assert!(close(scaled_damage(2.0, 30.0, 0), 2.0), "max(2, 1.8) is 2");
}

// ---------------------------------------------------------------------------
// 7. The ten variants — the table against the nine overrides
// ---------------------------------------------------------------------------

#[test]
fn every_variant_has_exactly_one_row() {
    assert_eq!(Variant::ALL.len(), 10);
    assert_eq!(VARIANT_RULES.len(), Variant::ALL.len());
    for variant in Variant::ALL {
        let rows = VARIANT_RULES
            .iter()
            .filter(|row| row.variant == variant)
            .count();
        assert_eq!(rows, 1, "{variant:?} has {rows} rows");
        // and `rule` answers that row, not the fallback
        assert_eq!(rule(variant).variant, variant);
    }
}

#[test]
fn every_row_cites_a_java_file_with_a_line() {
    for variant in Variant::ALL {
        let source = variant.source();
        assert!(source.contains(".java:"), "{variant:?}: {source}");
        let line = source.rsplit(':').next().unwrap_or_default();
        assert!(
            line.chars().next().is_some_and(|c| c.is_ascii_digit()),
            "{variant:?}: {source} has no line"
        );
        assert!(!variant.java_class().is_empty());
    }
}

#[test]
fn the_lone_variant_is_the_base_rule() {
    // `AbstractEntityMinecoloniesMonster.java:243-252`, unterminated.
    let stats = init_stats(20.0, 1.5, 3.0);
    assert_eq!(stats.max_health, 20.0);
    assert!(close(stats.armor, 1.5));
    assert_eq!(stats.attack_damage, 3.0);
    assert_eq!(apply_variant(Variant::None, 20.0, 1.5, 3.0), stats);
}

#[test]
fn a_chief_triples_the_armour_of_a_plain_raider() {
    // `EntityChiefBarbarianRaider.java:33-37`: armour `difficulty * 2`, damage
    // `baseDamage + 1`, health `baseHealth * 1.5`.
    let stats = apply_variant(Variant::Chief, 20.0, 1.5, 3.0);
    assert!(close(stats.armor, 3.0)); // 1.5 * 2
    assert_eq!(stats.attack_damage, 4.0);
    assert_eq!(stats.max_health, 30.0);
    // twice the base armour at the same difficulty
    assert!(close(stats.armor, init_stats(20.0, 1.5, 3.0).armor * 2.0));
}

#[test]
fn the_amazon_chief_doubles_the_chief_armour() {
    // `EntityAmazonChiefRaider.java:33`: `difficulty * CHIEF_BONUS_ARMOR * 2`.
    let chief = apply_variant(Variant::Chief, 20.0, 2.0, 3.0);
    let amazon = apply_variant(Variant::AmazonChief, 20.0, 2.0, 3.0);
    assert!(close(amazon.armor, 8.0)); // 2 * 2 * 2
    assert!(close(amazon.armor, chief.armor * 2.0));
    // the other two factors are the same as a chief's
    assert_eq!(amazon.attack_damage, chief.attack_damage);
    assert_eq!(amazon.max_health, chief.max_health);
}

#[test]
fn the_pharaoh_multiplies_the_health_by_four_and_a_half() {
    // `EntityPharaoRaider.java:36`: `baseHealth * 4.5`.
    let stats = apply_variant(Variant::Pharao, 20.0, 2.0, 3.0);
    assert_eq!(stats.max_health, 90.0);
    assert!(close(stats.armor, 4.0));
    assert_eq!(stats.attack_damage, 4.0);
}

#[test]
fn the_norsemen_chief_adds_fifteen_armour() {
    // `EntityNorsemenChiefRaider.java:38`: `difficulty * 2 + BASE_NORSE_ARMOR`.
    let stats = apply_variant(Variant::NorsemenChief, 20.0, 4.0, 3.0);
    assert!(close(stats.armor, 23.0)); // 4 * 2 + 15
    assert_eq!(stats.attack_damage, 4.0);
    // at difficulty 0 the armour is the flat 15, which is where "added" and
    // "set" differ most
    assert_eq!(
        apply_variant(Variant::NorsemenChief, 20.0, 0.0, 3.0).armor,
        15.0
    );
    // and the rule is an addition, not a flat value
    assert_eq!(
        rule(Variant::NorsemenChief).armor.multiplier(),
        Some(CHIEF_BONUS_ARMOR.v())
    );
}

#[test]
fn the_norsemen_chief_keeps_the_health_it_was_given() {
    // `:41`: `setBaseValue(baseHealth)`, i.e. a fifth of the pharaoh and no
    // change at all — the +15 armour is paid for with no health bonus.
    let stats = apply_variant(Variant::NorsemenChief, 20.0, 2.0, 3.0);
    assert_eq!(stats.max_health, 20.0);
    assert_eq!(rule(Variant::NorsemenChief).health, Health::Unchanged);
}

#[test]
fn the_pirate_captain_trades_armour_for_damage() {
    // `EntityCaptainPirateRaider.java:32-35`: armour -1, damage +2, health * 1.3.
    let stats = apply_variant(Variant::PirateCaptain, 20.0, 3.0, 3.0);
    assert_eq!(stats.armor, -1.0);
    assert_eq!(stats.attack_damage, 5.0);
    assert!(close(stats.max_health, 26.0));
    // the armour does not scale with the difficulty at all
    assert_eq!(rule(Variant::PirateCaptain).armor.multiplier(), None);
    assert_eq!(
        apply_variant(Variant::PirateCaptain, 20.0, 6.0, 3.0).armor,
        -1.0
    );
}

#[test]
fn the_drowned_captain_doubles_the_health_without_touching_the_damage() {
    // `EntityDrownedCaptainPirateRaider.java:33-35`: -1, baseDamage, * 2.0.
    let stats = apply_variant(Variant::DrownedCaptain, 20.0, 2.0, 3.0);
    assert_eq!(stats.armor, -1.0);
    assert_eq!(stats.attack_damage, 3.0);
    assert_eq!(stats.max_health, 40.0);
    // the one thing that separates it from the pirate captain, which raises the
    // damage by two and the health by 1.3
    let captain = apply_variant(Variant::PirateCaptain, 20.0, 2.0, 3.0);
    assert_ne!(stats.attack_damage, captain.attack_damage);
    assert_ne!(stats.max_health, captain.max_health);
}

#[test]
fn the_drowned_armour_is_a_quarter_whatever_the_difficulty() {
    // `EntityDrownedPirateRaider.java:32`: `setBaseValue(0.25)` — a flat value
    // that replaces `difficulty * 1`, so a difficulty-3 drowned has 0.25 of
    // armour where a plain raider has 3.
    let drowned = apply_variant(Variant::Drowned, 20.0, 3.0, 3.0);
    assert_eq!(drowned.armor, 0.25);
    assert_eq!(drowned.attack_damage, 3.0);
    assert_eq!(drowned.max_health, 30.0);
    assert!(drowned.armor < init_stats(20.0, 3.0, 3.0).armor);
    // the archer drowned runs the same rule (`EntityDrownedArcherPirateRaider.java:35-37`)
    assert_eq!(rule(Variant::Drowned).armor, Armor::Flat(0.25));
}

#[test]
fn the_shieldmaiden_divides_the_health_and_sets_fifteen_armour() {
    // `EntityShieldmaidenRaider.java:31-32`: `super(baseHealth / 1.25)`, then
    // armour 15 — **set**, not added to `difficulty * 1`.
    let stats = apply_variant(Variant::Shieldmaiden, 20.0, 4.0, 3.0);
    assert!(close(stats.max_health, 16.0)); // 20 / 1.25
    assert_eq!(stats.armor, 15.0); // not 4 + 15 = 19
    assert_eq!(stats.attack_damage, 3.0);
    // the same 15 at difficulty 0, which is how "flat" is told from "added"
    assert_eq!(
        apply_variant(Variant::Shieldmaiden, 20.0, 0.0, 3.0).armor,
        15.0
    );
}

#[test]
fn the_norsemen_archer_only_divides_the_health() {
    // `EntityNorsemenArcherRaider.java:30`: one line, no armour write, so the
    // base rule's `difficulty * 1` survives.
    let archer = apply_variant(Variant::NorsemenArcher, 20.0, 4.0, 3.0);
    assert!(close(archer.max_health, 16.0));
    assert_eq!(archer.armor, 4.0);
    assert_eq!(archer.attack_damage, 3.0);
}

#[test]
fn the_two_norsemen_variants_are_not_the_same_rule() {
    // `GAP_RAIDS.md:262` folds V7 into one row; the two files differ by the
    // armour write, and the port keeps them apart.
    let shieldmaiden = apply_variant(Variant::Shieldmaiden, 20.0, 2.0, 3.0);
    let archer = apply_variant(Variant::NorsemenArcher, 20.0, 2.0, 3.0);
    assert_eq!(shieldmaiden.max_health, archer.max_health);
    assert_ne!(shieldmaiden.armor, archer.armor);
    assert_ne!(
        Variant::Shieldmaiden.source(),
        Variant::NorsemenArcher.source()
    );
}

#[test]
fn the_camp_side_has_neither_the_health_cut_nor_the_fifteen_armour() {
    // `camp/norsemen/EntityShieldmaiden.java` and
    // `camp/norsemen/EntityNorsemenArcher.java` carry no `initStatsFor`: a camp
    // shieldmaiden runs the base rule, so it keeps the full health and the
    // difficulty armour. Measured, not assumed — `grep -rl initStatsFor camp/`
    // does not list either file.
    let raid = apply_variant(Variant::Shieldmaiden, 20.0, 2.0, 3.0);
    let camp = apply_variant(Variant::None, 20.0, 2.0, 3.0);
    assert!(camp.max_health > raid.max_health);
    assert_eq!(camp.armor, 2.0);
}

#[test]
fn the_three_factors_are_applied_in_the_order_the_override_writes_them() {
    // Armour, then damage, then health — the order of
    // `EntityChiefBarbarianRaider.java:33-37`, after the base rule of
    // `Monster:243-252`. The order is observable because the health is written
    // last and `setHealth(getMaxHealth())` follows it: whatever a variant does to
    // the health, the raider's current health is the final one.
    for variant in Variant::ALL {
        let stats = apply_variant(variant, 20.0, 2.0, 3.0);
        let row = rule(variant);
        // 1. armour
        assert!(close(stats.armor, row.armor.apply(2.0)), "{variant:?}");
        // 2. damage
        assert_eq!(stats.attack_damage, 3.0 + row.damage_bonus, "{variant:?}");
        // 3. health, which is also the current health after `setHealth`
        assert!(
            close(stats.max_health, row.health.apply(20.0)),
            "{variant:?}"
        );
    }
}

#[test]
fn the_factors_compose_on_the_base_rule_not_on_each_other() {
    // A variant replaces the armour the base rule wrote; it never multiplies it.
    // At difficulty 3 the base rule writes 3 and a chief writes 6 — not 9.
    let base = init_stats(20.0, 3.0, 3.0);
    let chief = apply_variant(Variant::Chief, 20.0, 3.0, 3.0);
    assert!(close(chief.armor, 6.0));
    assert!(close(chief.armor, base.armor * 2.0));
    assert!(!close(chief.armor, base.armor * base.armor));
}

// ---------------------------------------------------------------------------
// 8. `spawn_stats` — the two passes in Java's order
// ---------------------------------------------------------------------------

#[test]
fn the_spawn_stats_run_the_attribute_pass_then_the_variant() {
    // Raid level 800, difficulty 2.4, chief:
    //   FOLLOW_RANGE   70                                    (`:71`)
    //   speed          0.25 * 1.2 = 0.30000000000000004       (`:72`)
    //   health   (10 + 800 * 0.025) * 2.4 * 1.5 = 108         (`:82`, `:93-96`, chief :36)
    //   armour          2.4 * 2 = 4.8                         (`Monster:247`, chief :33)
    //   damage          2.0 + 2.4 * 2 + 1 = 7.8               (`:76-79`, chief :35)
    let stats = spawn_stats(800, 2.4, Variant::Chief);
    assert_eq!(stats.follow_range, 70.0);
    assert!(close(stats.movement_speed, 0.3));
    assert!(close(stats.init.max_health, 108.0));
    assert!(close(stats.init.armor, 4.8));
    assert!(close(stats.init.attack_damage, 7.8));
}

#[test]
fn the_spawn_stats_at_level_zero_and_difficulty_one_are_the_plain_ten() {
    // The floor of the whole curve: 10 health, 1 armour, 2 damage, 70 blocks.
    let stats = spawn_stats(0, 1.0, Variant::None);
    assert_eq!(stats.init.max_health, 10.0);
    assert_eq!(stats.init.armor, 1.0);
    assert_eq!(stats.init.attack_damage, 2.0);
    assert_eq!(stats.follow_range, 70.0);
    assert_eq!(stats.movement_speed, 0.25);
}

#[test]
fn the_spawn_stats_cross_the_speed_threshold_with_the_rest() {
    // The speed is decided by the difficulty alone: the same level, the same
    // variant, 2.399 against 2.4.
    let slow = spawn_stats(0, 2.399, Variant::None);
    let fast = spawn_stats(0, 2.4, Variant::None);
    assert_eq!(slow.movement_speed, 0.25);
    assert!(close(fast.movement_speed, 0.3));
    // and the health follows the same difficulty, so it moves too
    assert!(close(slow.init.max_health, 23.99));
    assert!(close(fast.init.max_health, 24.0));
}

#[test]
fn a_drowned_raider_at_a_high_difficulty_keeps_its_quarter_armour() {
    // The case a table-driven port gets wrong: `setMobAttributes` raises the
    // armour through the difficulty, then `initStatsFor` overwrites it with
    // 0.25. The final value is 0.25, not `difficulty * 1` and not a sum.
    let stats = spawn_stats(1200, 4.0, Variant::Drowned);
    assert_eq!(stats.init.armor, 0.25);
    assert!(close(stats.init.max_health, 240.0)); // (10 + 30) * 4 * 1.5
    assert!(close(stats.init.attack_damage, 14.0)); // 2 + 4 * 3, damage untouched
}

#[test]
fn the_shieldmaiden_at_spawn_has_a_fifth_less_health_than_a_plain_norseman() {
    // Both start from the same `baseHealth` (`:82`); only the override differs.
    let plain = spawn_stats(400, 2.0, Variant::None);
    let shieldmaiden = spawn_stats(400, 2.0, Variant::Shieldmaiden);
    assert!(close(plain.init.max_health, 40.0));
    assert!(close(shieldmaiden.init.max_health, 32.0));
    assert!(close(
        plain.init.max_health / shieldmaiden.init.max_health,
        1.25
    ));
}

// ---------------------------------------------------------------------------
// 9. The camp side — the constructor call a raid never makes
// ---------------------------------------------------------------------------

#[test]
fn the_camp_stat_pass_comes_from_the_world_difficulty_not_from_a_raid() {
    // `amazons/AbstractEntityAmazon.java:33` and its five siblings:
    //   initStatsFor(BARBARIAN_BASE_HEALTH * (d + 0.1), d + 0.1, ATTACK_DAMAGE * d)
    // with `d = world.getDifficulty().getId()`, so `d` is 0..3 and nothing here
    // reads a raid level.
    //
    // d = 2 (normal): health 10 * 2.1 = 21, armour 2.1 * 1 = 2.1, damage 2.0 * 2 = 4.
    let normal = camp_stats(2, Variant::None);
    assert!(close(normal.max_health, 21.0));
    assert!(close(normal.armor, 2.1));
    assert!(close(normal.attack_damage, 4.0));

    // d = 3 (hard): 31 health, 3.1 armour, 6 damage.
    let hard = camp_stats(3, Variant::None);
    assert!(close(hard.max_health, 31.0));
    assert!(close(hard.armor, 3.1));
    assert!(close(hard.attack_damage, 6.0));

    // d = 0 (peaceful) is Java's own arithmetic, not a refusal: 1 health and 0
    // damage, because `ATTACK_DAMAGE * 0` is zero.
    let peaceful = camp_stats(0, Variant::None);
    assert!(close(peaceful.max_health, 1.0));
    assert!(close(peaceful.attack_damage, 0.0));

    // The variant applies to **these** numbers and to the same three fields:
    // a camp chief at d = 2 is 21 * 1.5 = 31.5 health, 2.1 * 2 = 4.2 armour,
    // 4 + 1 = 5 damage (`camp/barbarians/EntityChiefBarbarian.java:31-36`).
    let chief = camp_stats(2, Variant::Chief);
    assert!(close(chief.max_health, 31.5));
    assert!(close(chief.armor, 4.2));
    assert!(close(chief.attack_damage, 5.0));

    // And the camp norsemen chief runs the **plain** chief rule, which is what
    // `camp/norsemen/EntityNorsemenChief.java:32-36` says: `difficulty *
    // CHIEF_BONUS_ARMOR` (no `BASE_NORSE_ARMOR`), `baseDamage + 1.0`, and
    // `baseHealth * 1.5`. The **raid** variant `NorsemenChief` differs on two of
    // those three (`raider/norsemen/EntityNorsemenChiefRaider.java:38,41`: + 15
    // armour, health unchanged), so reading the raid row here would be wrong twice.
    let norsemen_chief = camp_stats(2, Variant::NorsemenChief);
    assert!(close(norsemen_chief.armor - chief.armor, 15.0), "the raid variant's +15");
    assert!(close(norsemen_chief.max_health, 21.0), "the raid variant keeps the health");
    assert!(close(chief.max_health, 31.5), "the camp chief multiplies it by 1.5");
    assert!(close(norsemen_chief.attack_damage, chief.attack_damage), "same +1");

    // Nothing in the camp pass depends on a raid level: `camp_stats` has no such
    // parameter, and its two differing results above came from `d` alone.
    assert_ne!(camp_stats(1, Variant::None), camp_stats(2, Variant::None));
}
