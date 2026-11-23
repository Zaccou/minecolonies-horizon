//! What experience does to a skill, and how high a citizen may climb.
//!
//! Java reference: `api/entity/citizen/citizenhandlers/ICitizenSkillHandler.java`
//! (114 lines, 11 methods) and `core/entity/citizen/citizenhandlers/
//! CitizenSkillHandler.java` (309 lines: the birth roll at `:48-66`, the parent
//! mix at `:68-113`, the cap at `:184-193`, the two loops at `:196-240`,
//! intelligence at `:150-164`).
//!
//! **Two modules already own half of this, and neither is copied here.** The
//! eleven skills with their levels and carried experience are
//! [`crate::entity::data::Skills`] (Java's `skillMap`, plus the codec); the
//! curve, the per-grant cap and the two loops are
//! [`crate::jobs::experience`] (`gain`, `lose`, `skill_cap`). What was missing is
//! the **control** around them: who may gain, what a birth looks like, what an
//! Intelligence roll does — which is this file.
//!
//! | Question | Rule | Java |
//! | --- | --- | --- |
//! | where does a citizen start? | all eleven at 1, or a draw per skill | `:48-66` |
//! | what does a parent add? | `bonus` points split by the two parents' share | `:95-112` |
//! | may this skill gain? | its level must be **below** `(home+1)·10` | `:189-193` |
//! | what does a loss do? | it can drop a level, never below 1 | `:220-240` |
//! | what is `incrementLevel`? | `+n`, clamped to `1..=99` | `:173-177` |
//! | what does Intelligence do? | a roll, then 10 XP if below `cap · 9` | `:151-164` |
//! | what is `getTotalXP`? | the **carried** experience, not the levels | `:262-270` |
//!
//! **The cap is a house, not a ceiling.** `skill_cap` (`jobs::experience`)
//! answers `(home_level + 1) * 10`, so a homeless citizen stops at 10 and a
//! level-4 residence at 50; only a level-5 residence with the standard maximum of
//! five lets a skill reach 99. And it is checked **once per grant**: a big enough
//! grant overshoots it, exactly as Java's loop does, and the *next* grant is the
//! one refused — [`grant`] therefore answers [`Refusal::Capped`] rather than
//! silently doing nothing.
//!
//! **`total_xp` is not `total_xp_for_level`.** Java sums `SkillData.experience`
//! (`:265-269`) — the experience carried *inside* the current level — so a
//! citizen at level 50 with nothing banked has a total of `0` and drops no orbs.
//! `jobs::experience::total_xp_for_level` is the other question (what reaching a
//! level costs) and is not used here.
//!
//! **The Intelligence roll has two quirks worth keeping.** A `customChance` of
//! zero skips the roll entirely (`:153` tests `> 0`), and the cap compared against
//! is `(int) happiness · 9` (`:158-159`) — happiness truncated to an integer, so
//! `9.98` and `9.0` are the same ceiling.

use crate::building::MAX_BUILDING_LEVEL;
use crate::entity::data::Skills;
use crate::jobs::Skill;
use crate::jobs::experience::{
    MAX_CITIZEN_LEVEL, Progress, gain as advance, lose as drain, skill_cap,
};

/// The XP one Intelligence roll grants (`:161`).
pub const INTELLIGENCE_XP: f64 = 10.0;

/// The `9` of `level < levelCap * 9` (`:159`).
pub const INTELLIGENCE_PER_HAPPINESS: i32 = 9;

/// A residence, for the skill cap: `getBuildingLevelEquivalent` and
/// `getMaxBuildingLevel`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Home {
    pub level: i32,
    /// The residence's own maximum, [`MAX_BUILDING_LEVEL`] for a residence.
    pub max: i32,
}

impl Home {
    /// A citizen with no bed: level `0`, which stops its skills at 10.
    pub const HOMELESS: Home = Home {
        level: 0,
        max: MAX_BUILDING_LEVEL,
    };

    pub fn residence(level: i32) -> Home {
        Home {
            level,
            max: MAX_BUILDING_LEVEL,
        }
    }
}

/// Why a skill move was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// The level is at or past the house's allowance. Java returns in silence
    /// (`:189-193`); the port names it so a caller can log "capped", not "gained
    /// nothing".
    Capped { level: i32, cap: i32 },
    /// A birth was asked for with no role model. Java substitutes a **random
    /// citizen of the colony** (`:74-90`), which needs the colony; refusing is
    /// this port's answer rather than inventing the draw.
    NoRoleModel { which: &'static str },
    /// `Skills::set` answered a corrupt value (a negative carried experience).
    /// Unreachable through `grant` and `lose_xp`, which both floor it at zero;
    /// present so that "impossible" has a name instead of a panic.
    Sheet,
}

impl Refusal {
    pub fn name(self) -> &'static str {
        match self {
            Refusal::Capped { .. } => "citizen_handlers.refusal.capped",
            Refusal::NoRoleModel { .. } => "citizen_handlers.refusal.no_role_model",
            Refusal::Sheet => "citizen_handlers.refusal.sheet",
        }
    }
}

/// `init(levelCap)` (`:48-66`), with the draw handed in: a cap of one or less
/// gives everybody level 1, otherwise `nextInt(cap - 1) + 1`.
pub fn roll_level(cap: i32, draw: i32) -> i32 {
    if cap <= 1 {
        1
    } else {
        draw.clamp(0, cap - 2) + 1
    }
}

/// `(int) colony.getOverallHappiness()` (`:92`): truncation, and `0` for a `NaN`
/// happiness — which is a colony whose ten factors are all inapplicable.
pub fn level_cap(happiness: f64) -> i32 {
    happiness as i32
}

/// `addXpToSkill` (`:179-217`), stopping at the house's cap.
pub fn grant(
    skills: &mut Skills,
    skill: Skill,
    xp: f64,
    home: Home,
) -> Result<Progress, Refusal> {
    let cap = skill_cap(home.level, home.max);
    let level = skills.level(skill);
    if level >= cap {
        return Err(Refusal::Capped { level, cap });
    }
    let progress = advance(level, skills.experience(skill), xp, cap);
    skills
        .set(skill, progress.level, progress.into_level)
        .map_err(|_| Refusal::Sheet)?;
    Ok(progress)
}

/// `removeXpFromSkill` (`:219-240`): **no cap and no house** — Java checks
/// neither, so a loss can take a skill below what its residence would allow, and
/// it stops at level 1, never 0.
pub fn lose_xp(skills: &mut Skills, skill: Skill, xp: f64) -> Progress {
    let progress = drain(skills.level(skill), skills.experience(skill), xp);
    let _ = skills.set(skill, progress.level, progress.into_level);
    progress
}

/// `incrementLevel` (`:172-177`): `min(99, max(current + n, 1))`.
pub fn increment(skills: &mut Skills, skill: Skill, by: i32) -> i32 {
    let level = (skills.level(skill) + by).clamp(1, MAX_CITIZEN_LEVEL);
    let _ = skills.set(skill, level, skills.experience(skill));
    level
}

/// `getTotalXP` (`:261-270`): the experience carried inside the current levels.
pub fn total_xp(skills: &Skills) -> f64 {
    Skill::ALL
        .iter()
        .map(|skill| skills.experience(*skill))
        .sum()
}

/// `tryLevelUpIntelligence` (`:150-164`): the roll first, then a 10-XP grant if
/// Intelligence is still below `level_cap(happiness) · 9`.
///
/// Returns whether the attempt went through — Java's `true` even when the grant
/// is then refused by the house, which is why the grant's own answer is dropped.
pub fn intelligence_level_up(
    skills: &mut Skills,
    home: Home,
    chance: f64,
    draw: f64,
    happiness: f64,
) -> Result<bool, Refusal> {
    if chance > 0.0 && draw * chance < 1.0 {
        return Ok(false);
    }
    let ceiling = level_cap(happiness) * INTELLIGENCE_PER_HAPPINESS;
    if skills.level(Skill::Intelligence) < ceiling {
        let _ = grant(skills, Skill::Intelligence, INTELLIGENCE_XP, home);
    }
    Ok(true)
}

/// `init(colony, firstParent, secondParent, rand)` (`:68-113`): the levels a
/// child starts with, as `base[skill] + (parents' share · bonus)`.
///
/// The share is `(first + second) / totalPoints · bonusPoints` (`:110`), truncated
/// towards zero by Java's `(int)` cast and added to the level the birth roll
/// already gave that skill (`:111`). `totalPoints` is the sum of **both** models
/// over all eleven skills (`:97-103`), so a pair of level-5 parents hands each
/// skill one eleventh of the bonus.
pub fn inherit(
    base: [i32; 11],
    first: Option<&Skills>,
    second: Option<&Skills>,
    bonus: i32,
) -> Result<[i32; 11], Refusal> {
    let first = first.ok_or(Refusal::NoRoleModel { which: "first" })?;
    let second = second.ok_or(Refusal::NoRoleModel { which: "second" })?;

    let mut total = 0;
    for skill in Skill::ALL {
        total += first.level(skill) + second.level(skill);
    }
    let mut levels = base;
    for (index, skill) in Skill::ALL.iter().enumerate() {
        let pair = first.level(*skill) + second.level(*skill);
        let share = (f64::from(pair) / f64::from(total) * f64::from(bonus)) as i32;
        levels[index] = base[index] + share;
    }
    Ok(levels)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh() -> Skills {
        Skills::new()
    }

    #[test]
    fn a_fresh_citizen_has_eleven_level_one_skills_and_no_experience() {
        let skills = fresh();
        for skill in Skill::ALL {
            assert_eq!(skills.level(skill), 1, "{skill:?}");
            assert_eq!(skills.experience(skill), 0.0);
        }
        assert_eq!(total_xp(&skills), 0.0, "levels are not experience");
    }

    #[test]
    fn a_grant_below_the_next_cost_stays_inside_the_level() {
        let mut skills = fresh();
        // cost(1) = 1 + 5 + 0.005 = 6.005 (ExperienceUtils.java:75-76), so 5 XP
        // buys no level at all and is carried.
        let progress = grant(&mut skills, Skill::Knowledge, 5.0, Home::residence(5))
            .expect("a level-5 residence has no cap below 99");
        assert_eq!((progress.level, progress.gained), (1, 0));
        assert_eq!(skills.level(Skill::Knowledge), 1);
        assert_eq!(skills.experience(Skill::Knowledge), 5.0);
    }

    #[test]
    fn a_grant_crosses_a_level_and_writes_the_carried_experience_back() {
        let mut skills = fresh();
        let home = Home::residence(5);
        let progress = grant(&mut skills, Skill::Athletics, 10.0, home).expect("under the cap");
        assert_eq!(progress.level, 2);
        assert_eq!(progress.gained, 1);
        assert_eq!(skills.level(Skill::Athletics), 2);
        assert!((skills.experience(Skill::Athletics) - (10.0 - 6.005)).abs() < 1e-9);
    }

    #[test]
    fn the_house_caps_the_level_and_a_homeless_citizen_stops_at_ten() {
        // Level 9, 60 XP: cost(9) = 1 + 45 + 3.645 = 49.645 buys level 10, and
        // the 10.355 left do not pay cost(10) = 56.
        let mut skills = Skills::with_levels([9; 11]);
        assert_eq!(
            grant(&mut skills, Skill::Knowledge, 60.0, Home::HOMELESS)
                .map(|progress| progress.level),
            Ok(10)
        );
        assert_eq!(
            grant(&mut skills, Skill::Knowledge, 1.0, Home::HOMELESS),
            Err(Refusal::Capped { level: 10, cap: 10 }),
            ":189-193 refuses the next grant, not this one"
        );
    }

    #[test]
    fn a_loss_takes_carried_experience_first_and_stops_at_level_one() {
        let mut skills = fresh();
        grant(&mut skills, Skill::Athletics, 10.0, Home::residence(5)).unwrap();
        let carried = skills.experience(Skill::Athletics);
        let progress = lose_xp(&mut skills, Skill::Athletics, carried / 2.0);
        assert_eq!(progress.level, 2, "the carried experience paid");
        assert_eq!(progress.gained, 0);
        let deep = lose_xp(&mut skills, Skill::Athletics, 1_000.0);
        assert_eq!(deep.level, 1, "never 0, never negative");
        assert_eq!(
            skills.experience(Skill::Athletics),
            0.0,
            "the loss floors the carried experience at zero (:229)"
        );
    }

    #[test]
    fn increment_bends_the_level_into_one_to_ninety_nine() {
        let mut skills = fresh();
        assert_eq!(increment(&mut skills, Skill::Creativity, 4), 5);
        assert_eq!(increment(&mut skills, Skill::Creativity, -20), 1);
        let mut maxed = Skills::with_levels([99; 11]);
        assert_eq!(increment(&mut maxed, Skill::Creativity, 7), 99);
    }

    #[test]
    fn a_zero_chance_skips_the_intelligence_roll_and_a_positive_one_can_refuse_it() {
        let mut skills = fresh();
        assert_eq!(
            intelligence_level_up(&mut skills, Home::residence(5), 2.0, 0.3, 10.0),
            Ok(false),
            ":153 refuses when nextDouble() * chance < 1"
        );
        assert_eq!(skills.level(Skill::Intelligence), 1, "nothing landed");

        assert_eq!(
            intelligence_level_up(&mut skills, Home::residence(5), 0.0, 0.99, 10.0),
            Ok(true),
            "chance 0 is not a roll at all"
        );
        assert_eq!(skills.level(Skill::Intelligence), 2, "10 XP crossed 6.005");
    }

    #[test]
    fn intelligence_stops_at_nine_levels_per_point_of_happiness() {
        // happiness 1.0 truncates to 1, so the ceiling is 9.
        let mut skills = Skills::with_levels([9; 11]);
        assert_eq!(
            intelligence_level_up(&mut skills, Home::residence(5), 0.0, 0.0, 1.0),
            Ok(true)
        );
        assert_eq!(
            skills.level(Skill::Intelligence),
            9,
            ":159 compares 9 < 1 * 9 and grants nothing"
        );
    }

    #[test]
    fn a_birth_roll_is_one_for_a_cap_of_one_and_inside_the_rest() {
        assert_eq!(roll_level(0, 99), 1);
        assert_eq!(roll_level(1, 99), 1);
        assert_eq!(roll_level(5, 0), 1, "nextInt(4) = 0");
        assert_eq!(roll_level(5, 3), 4);
        assert_eq!(roll_level(5, 999), 4, "nextInt(4) cannot reach 5");
        assert_eq!(level_cap(f64::NAN), 0, "(int) NaN is 0 in Java too");
        assert_eq!(level_cap(9.98), 9);
    }

    #[test]
    fn both_parents_split_the_bonus_by_their_share_and_truncation_is_javas() {
        let base = [1; 11];
        let parents = Skills::with_levels([5; 11]);
        // totalPoints = 11 * (5 + 5) = 110, each share is 10/110 of the bonus.
        let generous = inherit(base, Some(&parents), Some(&parents), 110).unwrap();
        assert_eq!(generous, [11; 11], "10/110 of 110 is 10");

        let small = inherit(base, Some(&parents), Some(&parents), 5).unwrap();
        assert_eq!(small, [1; 11], "(int)(0.4545) is 0, as in Java");

        assert_eq!(
            inherit(base, None, Some(&parents), 5),
            Err(Refusal::NoRoleModel { which: "first" })
        );
        assert_eq!(
            inherit(base, Some(&parents), None, 5),
            Err(Refusal::NoRoleModel { which: "second" })
        );
    }
}
