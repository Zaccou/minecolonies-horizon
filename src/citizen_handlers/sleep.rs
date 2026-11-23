//! When a citizen walks to bed, what happens when it lies down, and what happens
//! when it gets up.
//!
//! Java reference: `api/entity/citizen/citizenhandlers/ICitizenSleepHandler.java`
//! (40 lines, 5 methods) and `core/entity/citizen/citizenhandlers/
//! CitizenSleepHandler.java` (282 lines: `trySleep` at `:263-305`, `onWakeUp` at
//! `:310-324`, `spawnCitizenFromBed` at `:344-384`, `shouldGoSleep` at `:397-447`).
//!
//! **The walk to bed is a travel-time estimate, not a clock comparison.** Java
//! multiplies a weighted distance by six ticks per block (`:205-211`, `:422-427`)
//! and asks whether that fits before the night deadline (`:429-432`), so a citizen
//! 300 blocks from home leaves hours earlier than one next door. The deadline is
//! `NIGHT` (12 600) plus `WORK_LONGER research · 1000` (`:430-431`).
//!
//! **`citizens::needs::should_go_sleep` is the same rule without the miner**, and
//! this file does not repeat it blindly: [`decide`] is the general form, and
//! `tests::the_plain_case_agrees_with_the_state_machines_own_answer` binds the two
//! so a change in one cannot silently drift from the other.
//!
//! **The miner is the one exception, and it is a detour, not a bonus.** A miner
//! more than twenty blocks below its hut (`:415`) starts its estimate from the
//! **hut** and adds the walk from its shaft to the surface — `2D distance + 3 per
//! block of depth` (`:418`), truncated to an `int` like Java's assignment. So a
//! deep miner leaves earlier than the same citizen standing in its hut, and the
//! extra is *added to* the distance to home rather than replacing it.
//!
//! **The complaint is a separate fact.** When the deadline is reached and the
//! home is more than 160 blocks from the hut (`:436-441`), Java raises an
//! `IMPORTANT` chat line; [`Call::Now`] carries it as `too_far` so the caller can
//! say it without re-deriving the distance. The threshold uses the **3D** distance
//! (`BlockPosUtil.getDistanceSquared`), unlike the travel estimate's 2D-plus-weight.
//!
//! **Lying down has two refusals and a half-block rule.** Java returns `false` for
//! a block that is not loaded and for one that is not a bed (`:266-272`), and the
//! port keeps the two apart because a caller that logs "not a bed" about an
//! unloaded chunk is debugging the wrong thing. Then a **child** in a bed lying
//! along the bed's axis gets **no** offset on that axis (`:278-279`) — the adult
//! sits half a block in, the child lies centred.
//!
//! **Waking notifies before it asks.** `onWakeUp` tells the work building, the job
//! and the home **first** (`:313`, `:326-342`), and only then tests whether the
//! citizen was asleep (`:316`). So a citizen that never slept still wakes its hut
//! up — the order is the contract, and [`wake`] keeps it.
//!
//! **What is not here.** The pose and the `setPos` (`:275-287`), the held-item
//! removal (`CitizenItemUtils.removeHeldItem`, `:290`), the sleeping chat line
//! (`:294`), the manager's `onCitizenSleep` (`:302`) and `EntityUtils.getSpawnPoint`
//! (`:356-366`, which searches for a free spot). Each needs the world; the port
//! answers **where** to look, not what is there.

use crate::citizens::{NIGHT, World};

/// `Y_DIFF_WEIGHT` (`:205`): a block of height costs one and a half blocks of walk.
pub const Y_DIFF_WEIGHT: f64 = 1.5;

/// `TIME_PER_BLOCK` (`:210`): six ticks — 0.3 s — per block of the estimate.
pub const TIME_PER_BLOCK: f64 = 6.0;

/// `MAX_NO_COMPLAIN_DISTANCE` (`:211`): past this, the hut is "too far".
pub const MAX_NO_COMPLAIN_DISTANCE: f64 = 160.0;

/// The `20` of "more than 20 blocks below the hut" (`:415`).
pub const MINER_DEPTH: i32 = 20;

/// The `3` per block of depth a miner's detour costs (`:418`).
pub const MINER_Y_WEIGHT: i32 = 3;

/// `Constants.HALF_BLOCK` (`:278-279`, `:375`): what an adult is shifted by.
pub const HALF_BLOCK: f64 = 0.5;

/// The `0.6875D` a sleeping citizen is raised by, as a fraction of a block — the
/// eye height of a lying pose (`:282`).
pub const BED_Y_OFFSET: f64 = 0.6875;

/// Where the citizen is, what it can see of home, and the two exceptions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Place {
    /// `getHomePosition()`, `None` when the citizen has no residence (`:400-405`).
    pub home: Option<[i32; 3]>,
    /// `blockPosition()`.
    pub at: [i32; 3],
    /// `getWorkBuilding().getID()`, for the miner branch and the complaint.
    pub work: Option<[i32; 3]>,
    /// `getJob() instanceof JobMiner` (`:415`).
    pub miner: bool,
    /// `isInvisible()` (`:409-412`).
    pub invisible: bool,
}

/// The estimate `shouldGoSleep` builds, exposed so a caller can log it.
#[derive(Clone, Copy, Debug, PartialEq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Route {
    /// Where the walk is measured from: the citizen, or its hut for a deep miner.
    pub origin: [i32; 3],
    /// The miner's detour from its shaft, in ticks' worth of blocks. `0.0` for
    /// everybody else.
    pub extra: f64,
    /// Weighted distance · [`TIME_PER_BLOCK`], plus `extra`.
    pub needed: f64,
    /// Ticks until the deadline; negative once the night has started.
    pub left: f64,
}

/// What `shouldGoSleep` answers, and why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the branches of `:397-447`
pub enum Call {
    /// `:402-405`: no residence, so nowhere to walk to.
    NoHome,
    /// `:409-412`: an invisible citizen is never seen going to bed.
    Invisible,
    /// The estimate still fits before the deadline.
    NotYet,
    /// Go now — and `too_far` is the complaint of `:436-441`.
    Now { too_far: bool },
}

/// An axis, because Java reads `BedBlock.FACING.getAxis()` and nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: a bed lies along one of two horizontal axes
pub enum Axis {
    X,
    Z,
}

/// What the handler reads of the block it was asked about (`:266-267`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Bed {
    /// `WorldUtil.isEntityBlockLoaded` — `false` means the chunk is not there.
    pub loaded: bool,
    /// `state.getBlock().isBed(...)`.
    pub bed: bool,
    pub axis: Axis,
    /// `citizen.getCitizenData().isChild()`, which decides the offset.
    pub child: bool,
}

/// Why `trySleep` answered `false`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// The chunk is not loaded (`:266`).
    NotLoaded,
    /// Loaded, and not a bed (`:267-272`).
    NotABed,
}

impl Refusal {
    pub fn name(self) -> &'static str {
        match self {
            Refusal::NotLoaded => "citizen_handlers.refusal.not_loaded",
            Refusal::NotABed => "citizen_handlers.refusal.not_a_bed",
        }
    }
}

/// Who is told that the citizen woke (`:328-341`), in Java's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: three notifications
pub enum Woken {
    WorkBuilding,
    Job,
    Home,
}

/// What `onWakeUp` did, in the order it did it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Wake {
    pub notices: [Option<Woken>; 3],
    /// The bed the citizen came out of, `None` when it was not asleep.
    pub from_bed: Option<[i32; 3]>,
}

impl Wake {
    /// The notices that fired, in order.
    pub fn notices(&self) -> impl Iterator<Item = Woken> + '_ {
        self.notices.iter().filter_map(|woken| *woken)
    }
}

/// Where the citizen is put back after a sleep (`:344-376`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three positions Java searches from
pub enum Spawn {
    /// The foot of the bed, found from the head's opposite facing (`:352-357`).
    Foot([i32; 3]),
    /// The saved bed position (`:360-366`).
    Bed([i32; 3]),
    /// `citizen.blockPosition()` — no bed, or a saved position that is not one.
    Here([i32; 3]),
}

/// `shouldGoSleep`'s estimate, or `None` when the citizen cannot go at all.
pub fn route(place: &Place, world: &World, work_longer: i64) -> Option<Route> {
    if place.invisible {
        return None;
    }
    let home = place.home?;
    let (origin, extra) = match (place.miner, place.work) {
        (true, Some(work)) if work[1] - MINER_DEPTH > place.at[1] => {
            let x = f64::from(place.at[0] - work[0]);
            let z = f64::from(place.at[2] - work[2]);
            // `(int) getDistance2D(...) + |dy| * 3` — one int, truncated.
            let detour = (x * x + z * z).sqrt() as i32
                + (place.at[1] - work[1]).abs() * MINER_Y_WEIGHT;
            (work, f64::from(detour))
        }
        _ => (place.at, 0.0),
    };

    let x = f64::from((home[0] - origin[0]).abs());
    let z = f64::from((home[2] - origin[2]).abs());
    // `(int) (|dy| * 1.5)` — truncated, not kept fractional (`:425`).
    let y = f64::from(((f64::from((home[1] - origin[1]).abs())) * Y_DIFF_WEIGHT) as i32);
    let needed = ((x * x + z * z + y * y).sqrt() + extra) * TIME_PER_BLOCK;
    let left = (NIGHT + work_longer * 1_000 - world.time_of_day()) as f64;
    Some(Route {
        origin,
        extra,
        needed,
        left,
    })
}

/// `shouldGoSleep` (`:397-447`), in Java's order.
pub fn decide(place: &Place, world: &World, work_longer: i64) -> Call {
    if place.home.is_none() {
        return Call::NoHome;
    }
    if place.invisible {
        return Call::Invisible;
    }
    let Some(route) = route(place, world, work_longer) else {
        return Call::Invisible;
    };
    if route.left <= 0.0 || route.left - route.needed <= 0.0 {
        return Call::Now {
            too_far: too_far(place),
        };
    }
    Call::NotYet
}

/// `Math.sqrt(getDistanceSquared(home, work)) > 160` (`:436-438`).
fn too_far(place: &Place) -> bool {
    let (Some(home), Some(work)) = (place.home, place.work) else {
        return false;
    };
    let squared: f64 = (0..3)
        .map(|axis| f64::from(home[axis] - work[axis]).powi(2))
        .sum();
    squared.sqrt() > MAX_NO_COMPLAIN_DISTANCE
}

/// The two offsets of `trySleep` (`:278-283`): `(x, z)`, in blocks.
///
/// An adult is half a block into the bed on both axes; a child is centred along
/// the bed's own axis (the head/foot one) and still half a block across it.
pub fn offsets(bed: &Bed) -> Result<(f64, f64), Refusal> {
    if !bed.loaded {
        return Err(Refusal::NotLoaded);
    }
    if !bed.bed {
        return Err(Refusal::NotABed);
    }
    let z = if bed.axis == Axis::Z && bed.child {
        0.0
    } else {
        HALF_BLOCK
    };
    let x = if bed.axis == Axis::X && bed.child {
        0.0
    } else {
        HALF_BLOCK
    };
    Ok((x, z))
}

/// `onWakeUp` (`:310-324`), notifications first.
pub fn wake(
    work_building: bool,
    job: bool,
    home: bool,
    asleep: bool,
    bed: Option<[i32; 3]>,
) -> Wake {
    let notices = [
        work_building.then_some(Woken::WorkBuilding),
        job.then_some(Woken::Job),
        home.then_some(Woken::Home),
    ];
    Wake {
        notices,
        from_bed: if asleep { bed } else { None },
    }
}

/// Which position `spawnCitizenFromBed` searches from (`:344-376`).
///
/// `bed` is `None` for "no bed position saved **or** the saved block is not a bed
/// any more" — Java tests both (`:347-348`) and falls back to `blockPosition()`.
/// `foot` is `Some` only when the saved position was a **head** and the block it
/// faces is a **foot** (`:352-357`).
pub fn spawn_point(bed: Option<[i32; 3]>, foot: Option<[i32; 3]>, here: [i32; 3]) -> Spawn {
    match (bed, foot) {
        (Some(_), Some(foot)) => Spawn::Foot(foot),
        (Some(bed), None) => Spawn::Bed(bed),
        (None, _) => Spawn::Here(here),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::citizens::should_go_sleep;

    fn place(home: Option<[i32; 3]>, at: [i32; 3]) -> Place {
        Place {
            home,
            at,
            work: None,
            miner: false,
            invisible: false,
        }
    }

    #[test]
    fn a_citizen_with_nowhere_to_sleep_never_walks_and_one_unseen_never_either() {
        let midnight = World::at_day_time(13_000);
        assert_eq!(decide(&place(None, [0, 64, 0]), &midnight, 0), Call::NoHome);
        let unseen = Place {
            invisible: true,
            ..place(Some([0, 64, 0]), [100, 64, 0])
        };
        assert_eq!(decide(&unseen, &midnight, 0), Call::Invisible);
    }

    #[test]
    fn the_plain_case_agrees_with_the_state_machines_own_answer() {
        // Every combination below is a case both rules can answer, so the two
        // must not disagree: `needs::should_go_sleep` is the non-miner subset.
        let home = [0, 64, 0];
        for (at, day_time, work_longer) in [
            ([10, 64, 0], 5_000, 0),
            ([300, 64, 0], 11_000, 0),
            ([300, 64, 0], 11_000, 1),
            ([100, 64, 0], 12_400, 0),
            ([10, 64, 0], 12_600, 0),
            ([10, 70, 0], 11_500, 0),
        ] {
            let place = place(Some(home), at);
            let world = World::at_day_time(day_time);
            let ours = matches!(decide(&place, &world, work_longer), Call::Now { .. });
            assert_eq!(
                ours,
                should_go_sleep(Some(home), at, &world, work_longer, false),
                "at {at:?}, day {day_time}, work_longer {work_longer}"
            );
        }
    }

    #[test]
    fn a_miner_below_its_hut_leaves_earlier_than_the_same_citizen_on_the_surface() {
        let at = [0, 29, 0];
        let home = [0, 60, 0];
        let world = World::at_day_time(12_200); // 400 ticks before NIGHT
        let surface = place(Some(home), at);
        assert_eq!(
            decide(&surface, &world, 0),
            Call::NotYet,
            "from the surface the walk home is 276 ticks and 400 are left"
        );

        let shaft = Place {
            work: Some([0, 50, 0]),
            miner: true,
            ..surface
        };
        assert!(
            matches!(decide(&shaft, &world, 0), Call::Now { .. }),
            "the detour makes the same citizen leave sooner, not later"
        );
        let route = route(&shaft, &world, 0).expect("a miner with a hut and a home");
        assert_eq!(route.origin, [0, 50, 0], ":419 measures from the hut");
        assert_eq!(route.extra, 63.0, "2D 0 + 21 blocks deep * 3");
        assert_eq!(route.needed, (15.0 + 63.0) * TIME_PER_BLOCK, "|dy| 10 * 1.5");
    }

    #[test]
    fn a_hut_more_than_a_hundred_and_sixty_blocks_from_home_is_reported() {
        let far = Place {
            work: Some([200, 64, 0]),
            ..place(Some([0, 64, 0]), [200, 64, 0])
        };
        assert_eq!(
            decide(&far, &World::at_day_time(13_000), 0),
            Call::Now { too_far: true }
        );
        let near = Place {
            work: Some([100, 64, 0]),
            ..place(Some([0, 64, 0]), [100, 64, 0])
        };
        assert_eq!(
            decide(&near, &World::at_day_time(13_000), 0),
            Call::Now { too_far: false }
        );
        assert_eq!(
            decide(&place(Some([0, 64, 0]), [0, 64, 0]), &World::at_day_time(13_000), 0),
            Call::Now { too_far: false },
            "no hut, nobody to complain to"
        );
    }

    #[test]
    fn an_adult_lies_half_a_block_in_and_a_child_is_centred_along_the_bed() {
        let adult = Bed {
            loaded: true,
            bed: true,
            axis: Axis::Z,
            child: false,
        };
        assert_eq!(offsets(&adult), Ok((HALF_BLOCK, HALF_BLOCK)));
        assert_eq!(
            offsets(&Bed { child: true, ..adult }),
            Ok((HALF_BLOCK, 0.0)),
            "along Z the child is centred, and still half a block across X"
        );
        assert_eq!(
            offsets(&Bed {
                axis: Axis::X,
                ..adult
            }),
            Ok((HALF_BLOCK, HALF_BLOCK))
        );
        assert_eq!(
            offsets(&Bed {
                axis: Axis::X,
                child: true,
                ..adult
            }),
            Ok((0.0, HALF_BLOCK))
        );
    }

    #[test]
    fn an_unloaded_block_and_a_loaded_non_bed_are_two_refusals() {
        let nowhere = Bed {
            loaded: false,
            bed: false,
            axis: Axis::X,
            child: false,
        };
        assert_eq!(offsets(&nowhere), Err(Refusal::NotLoaded));
        assert_eq!(
            offsets(&Bed {
                loaded: true,
                ..nowhere
            }),
            Err(Refusal::NotABed)
        );
    }

    #[test]
    fn waking_notifies_the_hut_the_job_and_the_home_before_it_finds_a_bed() {
        let woke = wake(true, true, true, false, Some([4, 64, 4]));
        assert_eq!(
            woke.notices().collect::<Vec<_>>(),
            [Woken::WorkBuilding, Woken::Job, Woken::Home],
            ":328-341, in that order"
        );
        assert_eq!(woke.from_bed, None, "it was not asleep (:316)");

        let slept = wake(false, true, true, true, Some([4, 64, 4]));
        assert_eq!(slept.notices().collect::<Vec<_>>(), [Woken::Job, Woken::Home]);
        assert_eq!(slept.from_bed, Some([4, 64, 4]));
    }

    #[test]
    fn a_head_is_searched_from_its_foot_and_a_lost_bed_from_where_the_citizen_stands() {
        let here = [1, 64, 1];
        assert_eq!(
            spawn_point(Some([4, 64, 4]), Some([4, 64, 3]), here),
            Spawn::Foot([4, 64, 3]),
            ":352-357 searches from the foot"
        );
        assert_eq!(
            spawn_point(Some([4, 64, 4]), None, here),
            Spawn::Bed([4, 64, 4])
        );
        assert_eq!(spawn_point(None, None, here), Spawn::Here(here));
    }
}
