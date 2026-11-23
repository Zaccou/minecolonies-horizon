//! What one experience grant does to a citizen, what a death drops, and what an
//! orb within reach is worth.
//!
//! Java reference: `api/entity/citizen/citizenhandlers/ICitizenExperienceHandler.java`
//! (26 lines, 4 methods) and `core/entity/citizen/citizenhandlers/
//! CitizenExperienceHandler.java` (219 lines: the split at `:72-125`, the drop at
//! `:127-161`, the pickup at `:163-218`).
//!
//! **The split is already ported and is not repeated.** `jobs::kinds::xp_grant`
//! carries the building term, the Intelligence term, the saturation gate and the
//! six-way distribution with its two constants
//! (`PRIMARY_DEPENDENCY_SHARE = 10`, `SECONDARY_DEPENDENCY_SHARE = 5`); this file
//! **applies** that answer to a [`Skills`] sheet, which is the part Java puts in
//! `CitizenSkillHandler.addXpToSkill`/`removeXpFromSkill`. Splitting the two means
//! a test can compare the arithmetic against `xp_grant` directly.
//!
//! | Java | Rule worth knowing | Here |
//! | --- | --- | --- |
//! | `addExperience` | a tenth of the primary's XP **leaves** the adverse skill | [`apply`] |
//! | `dropExperience` | `(int) getTotalXP()`, then vanilla's orb ladder | [`orb_sizes`] |
//! | `gatherXp` | an orb younger than 5 ticks is ignored; 6 failed pulls force the grab | [`pickup`] |
//! | `updateLevel` | a level-up calls `job.onLevelUp()` | not ported — `MANQUANT.md` §1 |
//!
//! **The drop is orbs, not experience.** `ExperienceOrb.getExperienceValue` walks
//! down a ladder of eleven sizes (`:140-144`), so 2 500 XP becomes two orbs of
//! 2 477 and 23 rather than 2 500 single points. The ladder is [`XP_ORB_SIZES`],
//! largest first, and [`orb_sizes`] reproduces the loop that subtracts from the
//! total until nothing is left. A total of `0` — a citizen that never banked XP,
//! whatever its levels — drops no orb at all.
//!
//! **The pickup has three gates, and the second one is the interesting.** An orb
//! is skipped below 5 ticks because it was just spawned (`:183-186`); it is
//! absorbed when its squared distance is under `1.0` (`:191-198`); and a citizen
//! that has failed to pull for **six** consecutive orbs grabs it anyway
//! (`:199-207`, `counterMovedXp > MAX_XP_PICKUP_ATTEMPTS`, so the constant is 5
//! and the answer flips at 6). Everything else is pulled towards the citizen, and
//! the pull radius grows from 2 to 4 after the first pull (`:171`).
//!
//! **What is not here.** The particles (`:148-160`), the mending call
//! (`CitizenItemUtils.applyMending`, `:194`), the `recentlyHit`/`doMobLoot` gate
//! (`:132-134`) and `job.onLevelUp()`. Each needs the game or the job registry;
//! none of them changes a rule above, and `MANQUANT.md` names them.

use crate::building::MAX_BUILDING_LEVEL;
use crate::entity::data::Skills;
use crate::jobs::Skill;
use crate::jobs::kinds::{RuleRefusal, XpContext, xp_grant};

use super::skill::{Home, grant, lose_xp};

/// `MAX_XP_PICKUP_ATTEMPTS` (`:41`): five attempts, so the sixth orb is grabbed.
pub const MAX_XP_PICKUP_ATTEMPTS: i32 = 5;

/// An orb younger than this many ticks is left alone (`:183-186`).
pub const ORB_MIN_TICKS: i32 = 5;

/// The absorbed distance, squared: `d1 < 1.0D` (`:191`).
pub const CLOSE_ENOUGH_SQ: f64 = 1.0;

/// The pull box after a pull already happened (`:171`).
pub const GROW_NEAR: f64 = 4.0;

/// The pull box on a fresh approach (`:171`).
pub const GROW_FAR: f64 = 2.0;

/// `nextInt(100) < 20` (`:171'`): one look in five uses the wide box.
pub const PULL_LUCK: i32 = 20;

/// `ExperienceOrb.getExperienceValue`'s ladder (`:140`), largest first.
pub const XP_ORB_SIZES: [i32; 11] = [2477, 1237, 617, 307, 149, 73, 37, 17, 7, 3, 1];

/// Why a grant could not be applied.
#[derive(Clone, Copy, Debug, PartialEq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// `jobs::kinds::xp_grant`'s answer: an unemployed job, a zero saturation, a
    /// negative grant. Kept whole so the log line still says which one.
    Grant(RuleRefusal),
    /// A `NaN` or an infinity. Java would carry it into the skill and leave a
    /// value no comparison can answer; the port refuses it instead.
    NotFinite { xp: f64 },
}

impl Refusal {
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::Grant(_) => "citizen_handlers.refusal.xp_grant",
            Refusal::NotFinite { .. } => "citizen_handlers.refusal.not_finite",
        }
    }
}

/// One skill's share of one grant.
#[derive(Clone, Copy, Debug, PartialEq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Applied {
    pub skill: Skill,
    pub xp: f64,
    /// `true` for the two adverse skills, which **lose** this share.
    pub lost: bool,
    /// Levels this share bought, or took away — `0` is the common case.
    pub gained: i32,
}

/// `addExperience` (`:72-125`), applied to a sheet.
///
/// A share the house refuses is dropped, exactly as Java drops it (its
/// `addXpToSkill` returns in silence): the adverse half still lands, because a
/// capped skill does not stop its neighbour from losing XP.
pub fn apply(
    skills: &mut Skills,
    job: crate::jobs::Job,
    raw: f64,
    context: &XpContext,
) -> Result<Vec<Applied>, Refusal> {
    if !raw.is_finite() {
        return Err(Refusal::NotFinite { xp: raw });
    }
    let split = xp_grant(job, raw, context).map_err(Refusal::Grant)?;
    let home = Home {
        level: context.home_level,
        max: MAX_BUILDING_LEVEL,
    };

    let mut applied = Vec::with_capacity(6);
    gain(&mut applied, skills, split.primary, home);
    if let Some(pair) = split.primary_complimentary {
        gain(&mut applied, skills, pair, home);
    }
    if let Some(pair) = split.primary_adverse {
        lose(&mut applied, skills, pair);
    }
    gain(&mut applied, skills, split.secondary, home);
    if let Some(pair) = split.secondary_complimentary {
        gain(&mut applied, skills, pair, home);
    }
    if let Some(pair) = split.secondary_adverse {
        lose(&mut applied, skills, pair);
    }
    Ok(applied)
}

/// One gaining share, skipped when the house caps it.
fn gain(applied: &mut Vec<Applied>, skills: &mut Skills, pair: (Skill, f64), home: Home) {
    let (skill, xp) = pair;
    if let Ok(progress) = grant(skills, skill, xp, home) {
        applied.push(Applied {
            skill,
            xp,
            lost: false,
            gained: progress.gained,
        });
    }
}

/// One adverse share: never refused, because a loss has no cap (`:219-240`).
fn lose(applied: &mut Vec<Applied>, skills: &mut Skills, pair: (Skill, f64)) {
    let (skill, xp) = pair;
    let progress = lose_xp(skills, skill, xp);
    applied.push(Applied {
        skill,
        xp,
        lost: true,
        gained: progress.gained,
    });
}

/// `dropExperience`'s orb ladder (`:136-144`): the biggest size that fits, then
/// the rest, until nothing is left.
///
/// `0` or a negative total answers no orb — Java's `while (experience > 0)` never
/// runs, and a `(int)` cast of a negative double is negative.
pub fn orb_sizes(total: i32) -> Vec<i32> {
    let mut left = total;
    let mut sizes = Vec::new();
    while left > 0 {
        let size = XP_ORB_SIZES
            .iter()
            .copied()
            .find(|size| *size <= left)
            .unwrap_or(1);
        left -= size;
        sizes.push(size);
    }
    sizes
}

/// What an orb within reach does this tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: three outcomes in `gatherXp`
pub enum Pickup {
    /// Younger than [`ORB_MIN_TICKS`].
    Skip,
    /// Absorbed: close enough, or the citizen has pulled too long.
    Absorb,
    /// Pulled one step closer; the counter advances.
    Pull,
}

/// `gatherXp`'s per-orb decision (`:181-213`).
pub fn pickup(orb_ticks: i32, distance_sq: f64, counter: i32) -> Pickup {
    if orb_ticks < ORB_MIN_TICKS {
        return Pickup::Skip;
    }
    if distance_sq < CLOSE_ENOUGH_SQ {
        return Pickup::Absorb;
    }
    if counter > MAX_XP_PICKUP_ATTEMPTS {
        return Pickup::Absorb;
    }
    Pickup::Pull
}

/// The half-width of the box orbs are looked for in (`:171`).
pub fn reach(counter: i32, draw: i32) -> f64 {
    if counter > 0 || draw < PULL_LUCK {
        GROW_NEAR
    } else {
        GROW_FAR
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jobs::Job;

    fn context() -> XpContext {
        XpContext {
            work_level: 3,
            home_level: 2,
            intelligence: 10,
            saturation: 30.0,
            leveling: 0.0,
        }
    }

    #[test]
    fn the_applied_split_is_exactly_the_one_jobs_kinds_answered() {
        let split = xp_grant(Job::Farmer, 10.0, &context()).expect("a hired farmer");
        let mut skills = Skills::new();
        let applied = apply(&mut skills, Job::Farmer, 10.0, &context()).expect("granted");

        assert_eq!(applied[0].skill, split.primary.0);
        assert_eq!(applied[0].xp, split.primary.1, "the whole local XP");
        assert!(!applied[0].lost);
        assert!(
            applied.iter().any(|share| share.lost),
            "a tenth leaves the adverse skill (:111)"
        );
        assert!(
            applied
                .iter()
                .filter(|share| !share.lost)
                .all(|share| share.xp > 0.0)
        );
    }

    #[test]
    fn a_starving_citizen_earns_nothing_and_the_refusal_keeps_its_jobs_name() {
        let mut skills = Skills::new();
        let starving = XpContext {
            saturation: 0.0,
            ..context()
        };
        let refused = apply(&mut skills, Job::Farmer, 10.0, &starving);
        assert_eq!(
            refused,
            Err(Refusal::Grant(RuleRefusal::NoSaturation)),
            ":90-93 returns before the split"
        );
        assert_eq!(refused.unwrap_err().name(), "citizen_handlers.refusal.xp_grant");
    }

    #[test]
    fn a_nan_or_an_infinity_is_refused_rather_than_written_into_a_skill() {
        let mut skills = Skills::new();
        assert!(
            matches!(
                apply(&mut skills, Job::Farmer, f64::NAN, &context()),
                Err(Refusal::NotFinite { xp }) if xp.is_nan()
            ),
            "NaN has no equal, so it is matched, not compared"
        );
        assert_eq!(
            apply(&mut skills, Job::Farmer, f64::INFINITY, &context()),
            Err(Refusal::NotFinite {
                xp: f64::INFINITY
            })
        );
        assert_eq!(skills.level(Skill::Intelligence), 1, "nothing was written");
    }

    #[test]
    fn the_orb_ladder_splits_a_total_and_leaves_nothing_behind() {
        assert_eq!(orb_sizes(0), Vec::<i32>::new());
        assert_eq!(orb_sizes(-4), Vec::<i32>::new(), "Java's loop never runs");
        assert_eq!(orb_sizes(1), vec![1]);
        assert_eq!(orb_sizes(10), vec![7, 3]);
        assert_eq!(
            orb_sizes(2_500),
            vec![2_477, 17, 3, 3],
            "23 is not a rung: 17 comes before 7"
        );
        for total in [1, 3, 7, 17, 149, 2_476, 2_477, 9_999] {
            let sizes = orb_sizes(total);
            assert_eq!(sizes.iter().sum::<i32>(), total, "{total} left XP behind");
        }
    }

    #[test]
    fn a_young_orb_is_skipped_a_close_one_is_absorbed_and_the_sixth_pull_forces_it() {
        assert_eq!(pickup(4, 0.1, 0), Pickup::Skip, ":183 ignores a fresh orb");
        assert_eq!(pickup(5, 0.99, 0), Pickup::Absorb, "d1 < 1.0");
        assert_eq!(pickup(5, 1.0, 0), Pickup::Pull, "exactly 1.0 is not closer");
        assert_eq!(pickup(5, 4.0, 5), Pickup::Pull, "five failures is not six");
        assert_eq!(pickup(5, 4.0, 6), Pickup::Absorb, ":199 counter > 5");
    }

    #[test]
    fn the_pull_radius_is_wide_after_a_pull_or_on_one_look_in_five() {
        assert_eq!(reach(0, 19), GROW_NEAR);
        assert_eq!(reach(0, 20), GROW_FAR);
        assert_eq!(reach(1, 20), GROW_NEAR, "a pull already happened");
        assert_eq!(GROW_FAR * 2.0, GROW_NEAR);
    }
}
