//! Whether a body has arrived, is on its way, or should be sent — the three
//! answers a worker's AI asks for every tick.
//!
//! `EntityNavigationUtils` (322 lines) is thin on purpose: each method asks the
//! navigator three things and answers a `boolean`. The useful part is *which*
//! three, and the fact that the same shape carries five different questions:
//!
//! | Method | The job it is already running | Arrived when | Java |
//! | --- | --- | --- | --- |
//! | `walkToPos` | `PathJobMoveToLocation` for this cell | within the caller's range | `:154-184` |
//! | `walkCloseToXNearY` | `PathJobMoveCloseToXNearY` for this pair | within the caller's range | `:54-88` |
//! | `walkAwayFrom` | `PathJobMoveAwayFromLocation` from this cell | **at least** the distance | `:191-212` |
//! | `walkToRandomPos` | any `PathJobRandomPos` | as soon as it is done | `:219-236` |
//! | `walkToRandomPosAround` | a `PathJobRandomPos` around this centre | as soon as it is done | `:277-320` |
//!
//! **Two thresholds, and the one nobody expects.** [`REACHED_DIST`] is 1.5
//! blocks *as a straight-line distance between two block positions*, so it is
//! satisfied by the cell itself and by the four diagonal neighbours (1.414) —
//! not by a cell two blocks away on one axis. And [`WORK_IN_BUILDING_DIST`] = 7
//! is declared but nothing in these files reads it: the port keeps it, named,
//! because a caller porting `AbstractEntityAIBasic` will look for it.
//!
//! **Java's asymmetry, kept.** `walkToPos` and `walkCloseToXNearY` stop a body
//! that is merely *close* when no job of theirs is running (`dist <=
//! REACHED_DIST`, the `else if`), but `walkAwayFrom` has no such branch (`:196-209`)
//! — a body that is already far away still gets a job to walk further, and the
//! AI notices one tick later.

use crate::entity_pathfinding::distance;
use crate::pathfinding::Pos;

/// How near a building block counts as reaching it: `BUILDING_REACH_DIST = 4`
/// (`:20`).
pub const BUILDING_REACH_DIST: i32 = 4;

/// How near a block *inside* a building counts as reaching it:
/// `WOKR_IN_BUILDING_DIST = 7` (`:25`) — Java's own spelling of `WORK`, kept.
pub const WORK_IN_BUILDING_DIST: i32 = 7;

/// The distance that counts as reached when no job of the right kind is
/// running: `REACHED_DIST = 1.5` (`:30`), a straight-line distance between two
/// block positions (`BlockPosUtil.dist`, `BlockPosUtil.java:563-571`).
pub const REACHED_DIST: f64 = 1.5;

/// The proximity `walkCloseToXNearY` starts its job with: `walkCloseToXNearY(...,
/// 1, ...)` (`:84`) — the caller's own `distToDesired` is used for the *arrival*
/// test only.
pub const CLOSE_DISTANCE: i32 = 1;

/// How many ranges away a tree hunt may start before the body is moved to the
/// hut instead: `> range * 4` (`:1200`).
pub const TREE_RANGE_FACTOR: i32 = 4;

/// The job the navigator is already running, as the `isJobFor` tests read it
/// (`PathJobMoveToLocation.java`, `PathJobMoveCloseToXNearY.java`,
/// `PathJobMoveAwayFromLocation.java`, `PathJobRandomPos.java`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Running {
    /// Nothing is running: `nav.getPathResult() == null`.
    Nothing,
    /// `PathJobMoveToLocation` towards this cell.
    To(Pos),
    /// `PathJobMoveCloseToXNearY` for this pair.
    Close { desired: Pos, nearby: Pos },
    /// `PathJobMoveAwayFromLocation` from this cell.
    Away { avoid: Pos, distance: i32 },
    /// Any `PathJobRandomPos`; `around` is set for the "around a centre" kind,
    /// which is the half `isJobFor(job, centre, range)` compares (`:306`).
    Random { around: Option<(Pos, i32)> },
    /// One of the other thirteen jobs.
    Other,
}

/// The navigator, as these methods read it: where the body is, whether the
/// navigation is done, and which job it holds (`:160-161`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Where {
    /// `entity.blockPosition()` (`:168`).
    pub at: Pos,
    /// `nav.isDone()` (`:163`).
    pub done: bool,
    /// `nav.getPathResult()`, when there is one.
    pub running: Running,
}

impl Where {
    /// A body standing still with nothing to do.
    pub const fn idle(at: Pos) -> Where {
        Where {
            at,
            done: true,
            running: Running::Nothing,
        }
    }
}

/// The job to start, with the arguments Java passes to the navigator.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Walk {
    /// `nav.walkTo(desired, speed, safe)` (`:180`).
    To {
        /// Where to walk.
        to: Pos,
        /// `speedFactor`.
        speed: f64,
        /// `safeDestination`: whether the cell is also the stuck handler's goal
        /// (`setSafeDestinationPos`).
        safe: bool,
    },
    /// `nav.walkCloseToXNearY(desired, nearby, 1, speed, safe)` (`:84`).
    Close {
        /// The block to approach.
        desired: Pos,
        /// The block to stay around.
        nearby: Pos,
        /// `speedFactor`.
        speed: f64,
        /// `safeDestination`.
        safe: bool,
    },
    /// `nav.walkAwayFrom(avoid, distance, speed, false)` (`:208`) — the `false`
    /// is Java's, and it is why walking away never sets a safe destination.
    Away {
        /// What to get away from.
        avoid: Pos,
        /// How far is enough.
        distance: i32,
        /// `speedFactor`.
        speed: f64,
    },
    /// `nav.walkToRandomPos(range, speed)` (`:232`).
    Random {
        /// The range the wander is drawn from.
        range: i32,
        /// `speedFactor`.
        speed: f64,
    },
    /// `nav.walkToRandomPosAround(range, speed, centre)` (`:316`).
    RandomAround {
        /// The block to circle.
        around: Pos,
        /// The range the wander is drawn from.
        range: i32,
        /// `speedFactor`.
        speed: f64,
    },
}

/// Java's `boolean`, unpacked: three outcomes, because "already there", "start
/// this" and "wait" are three different instructions to an AI.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict {
    /// Stop the navigator and work: Java's `true`.
    Arrived,
    /// Start this job: Java's `false` after asking the navigator to walk.
    Start(Walk),
    /// The right job is running and is not finished: Java's `false` without
    /// starting anything.
    Wait,
}

/// `walkToPos` (`:154-184`): walk to `desired` and say whether the body is
/// there.
///
/// `dist` is the caller's tolerance (`distToDesired`), used once a job of the
/// right kind has finished — and then Java gives the body the walk it just
/// finished again, at `:180`, when it is not close enough.
pub fn walk_to_pos(where_: &Where, desired: Pos, dist: i32, speed: f64, safe: bool) -> Verdict {
    let right = matches!(where_.running, Running::To(cell) if cell == desired);
    let close = distance(where_.at, desired) <= f64::from(dist);

    if where_.done || !right {
        if right {
            // `:167-173`: finished the right job, and close enough for the
            // caller.
            if close {
                return Verdict::Arrived;
            }
        } else if distance(where_.at, desired) <= REACHED_DIST {
            // `:174-178`: no job of ours, but already there.
            return Verdict::Arrived;
        }
        return Verdict::Start(Walk::To {
            to: desired,
            speed,
            safe,
        });
    }
    Verdict::Wait
}

/// `walkCloseToXNearY` (`:54-88`): approach `desired` without leaving
/// `nearby`'s side.
///
/// The `1` of `:84` is not the caller's `distToDesired` — it is the proximity
/// the job is built with, always one, which is why [`Walk::Close`] carries no
/// distance of its own.
pub fn walk_close_to_x_near_y(
    where_: &Where,
    desired: Pos,
    nearby: Pos,
    dist: i32,
    speed: f64,
    safe: bool,
) -> Verdict {
    let right = matches!(
        where_.running,
        Running::Close {
            desired: cell,
            nearby: hub
        } if cell == desired && hub == nearby
    );

    if where_.done || !right {
        if right {
            if distance(where_.at, desired) <= f64::from(dist) {
                return Verdict::Arrived;
            }
        } else if distance(where_.at, desired) <= REACHED_DIST {
            return Verdict::Arrived;
        }
        return Verdict::Start(Walk::Close {
            desired,
            nearby,
            speed,
            safe,
        });
    }
    Verdict::Wait
}

/// `walkAwayFrom` (`:191-212`): get further than `far` blocks from `avoid`.
///
/// **No `REACHED_DIST` shortcut here** — the only way to arrive is to have run
/// the right job to its end and be far enough (`:198-206`).
pub fn walk_away_from(where_: &Where, avoid: Pos, far: i32, speed: f64) -> Verdict {
    let right = matches!(
        where_.running,
        Running::Away {
            avoid: threat,
            distance: asked
        } if threat == avoid && asked == far
    );

    if where_.done || !right {
        if right && distance(where_.at, avoid) >= f64::from(far) {
            return Verdict::Arrived;
        }
        return Verdict::Start(Walk::Away {
            avoid,
            distance: far,
            speed,
        });
    }
    Verdict::Wait
}

/// `walkToRandomPos` (`:219-236`): wander a random distance away.
///
/// **Any running `PathJobRandomPos` counts as the right task**, whatever range
/// it was drawn with, and a finished one is an arrival with no distance test at
/// all (`:226-230`).
pub fn walk_to_random_pos(where_: &Where, range: i32, speed: f64) -> Verdict {
    let right = matches!(where_.running, Running::Random { .. });
    if where_.done || !right {
        if right {
            return Verdict::Arrived;
        }
        return Verdict::Start(Walk::Random { range, speed });
    }
    Verdict::Wait
}

/// `walkToRandomPosAround` (`:277-320`): wander around `centre`.
///
/// This one *does* compare: `PathJobRandomPos.isJobFor(job, centre, range)`
/// (`:306`), so a wander drawn around another block is not the right task and
/// is replaced.
pub fn walk_to_random_around(where_: &Where, centre: Pos, range: i32, speed: f64) -> Verdict {
    let right = matches!(
        where_.running,
        Running::Random {
            around: Some((at, span))
        } if at == centre && span == range
    );
    if where_.done || !right {
        if right {
            return Verdict::Arrived;
        }
        return Verdict::Start(Walk::RandomAround {
            around: centre,
            range,
            speed,
        });
    }
    Verdict::Wait
}

/// The middle of a building, at the building's own height: `walkToPosInBuilding`
/// (`:104-105`).
pub fn building_centre(corner_a: Pos, corner_b: Pos, height: i32) -> Pos {
    [
        (corner_a[0] + corner_b[0]) / 2,
        height,
        (corner_a[2] + corner_b[2]) / 2,
    ]
}

/// `walkToBuilding` (`:115-124`): a null building is an arrival, and otherwise
/// the hut's own block is approached from its middle.
pub fn walk_to_building(
    where_: &Where,
    building: Option<(Pos, Pos, Pos)>,
    reach: i32,
    speed: f64,
) -> Verdict {
    match building {
        // `:119-122`: `if (building == null) return true`.
        None => Verdict::Arrived,
        Some((position, corner_a, corner_b)) => {
            let centre = building_centre(corner_a, corner_b, position[1]);
            walk_close_to_x_near_y(where_, position, centre, reach, speed, true)
        }
    }
}

/// `walkToTree(range, ...)`'s start cell (`:1197-1203`): a hunter more than
/// `range * 4` from its hut searches **from the hut**, so a citizen that wandered
/// off does not draw trees around itself.
pub fn tree_start(building: Pos, body: Pos, range: i32) -> Pos {
    if distance_2d(building, body) > f64::from(range * TREE_RANGE_FACTOR) {
        building
    } else {
        body
    }
}

/// `BlockPosUtil.getDistance2D`: the horizontal distance, ignoring height — the
/// metric `walkToTree` compares against `range * 4` (`:1200`).
fn distance_2d(a: Pos, b: Pos) -> f64 {
    let dx = f64::from(a[0] - b[0]);
    let dz = f64::from(a[2] - b[2]);
    (dx * dx + dz * dz).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pathfinding::at;

    fn idle(at_pos: Pos) -> Where {
        Where::idle(at_pos)
    }

    #[test]
    fn a_body_far_from_its_target_is_sent_there() {
        let nav = idle(at(0, 64, 0));
        assert_eq!(
            walk_to_pos(&nav, at(20, 64, 0), BUILDING_REACH_DIST, 1.0, true),
            Verdict::Start(Walk::To {
                to: at(20, 64, 0),
                speed: 1.0,
                safe: true
            })
        );
    }

    #[test]
    fn a_body_on_the_target_arrives_without_a_job() {
        let nav = idle(at(20, 64, 0));
        assert_eq!(
            walk_to_pos(&nav, at(20, 64, 0), BUILDING_REACH_DIST, 1.0, true),
            Verdict::Arrived,
            "distance 0 is inside REACHED_DIST (:174)"
        );
    }

    #[test]
    fn the_reached_distance_covers_a_diagonal_neighbour_but_not_two_blocks() {
        // 1.414 is inside 1.5, 2.0 is not (:30, `BlockPosUtil.dist`).
        let diagonal = idle(at(1, 64, 1));
        assert_eq!(
            walk_to_pos(&diagonal, at(0, 64, 0), BUILDING_REACH_DIST, 1.0, true),
            Verdict::Arrived
        );
        let two = idle(at(2, 64, 0));
        assert!(matches!(
            walk_to_pos(&two, at(0, 64, 0), BUILDING_REACH_DIST, 1.0, true),
            Verdict::Start(_)
        ));
    }

    #[test]
    fn the_caller_s_tolerance_is_the_one_that_counts_once_the_job_finished() {
        // On the right job, done, and two blocks away: inside a tolerance of 4,
        // outside REACHED_DIST.
        let nav = Where {
            at: at(2, 64, 0),
            done: true,
            running: Running::To(at(0, 64, 0)),
        };
        assert_eq!(
            walk_to_pos(&nav, at(0, 64, 0), BUILDING_REACH_DIST, 1.0, true),
            Verdict::Arrived,
            "the inner if uses distToDesired (:168-173)"
        );
        // With a tolerance of 1 it walks the same job again (:180).
        assert!(matches!(
            walk_to_pos(&nav, at(0, 64, 0), 1, 1.0, true),
            Verdict::Start(Walk::To { .. })
        ));
    }

    #[test]
    fn the_right_job_still_running_waits() {
        let nav = Where {
            at: at(9, 64, 0),
            done: false,
            running: Running::To(at(0, 64, 0)),
        };
        assert_eq!(
            walk_to_pos(&nav, at(0, 64, 0), BUILDING_REACH_DIST, 1.0, true),
            Verdict::Wait,
            "Java falls out of the outer if and answers false"
        );
    }

    #[test]
    fn a_job_for_another_cell_is_replaced() {
        let nav = Where {
            at: at(2, 64, 0),
            done: false,
            running: Running::To(at(40, 64, 0)),
        };
        assert!(
            matches!(
                walk_to_pos(&nav, at(0, 64, 0), BUILDING_REACH_DIST, 1.0, true),
                Verdict::Start(Walk::To { to, .. }) if to == at(0, 64, 0)
            ),
            "not the right task, and 2 blocks is outside REACHED_DIST"
        );
    }

    #[test]
    fn a_close_body_stops_even_with_an_unrelated_job_running() {
        let nav = Where {
            at: at(0, 64, 0),
            done: false,
            running: Running::Other,
        };
        assert_eq!(
            walk_to_pos(&nav, at(0, 64, 0), BUILDING_REACH_DIST, 1.0, true),
            Verdict::Arrived,
            "the else-if on REACHED_DIST runs whatever was running (:174)"
        );
    }

    #[test]
    fn closing_in_on_a_pair_matches_its_two_cells() {
        let nav = Where {
            at: at(4, 64, 4),
            done: true,
            running: Running::Close {
                desired: at(0, 64, 0),
                nearby: at(8, 64, 8),
            },
        };
        assert_eq!(
            walk_close_to_x_near_y(&nav, at(0, 64, 0), at(8, 64, 8), 6, 1.0, true),
            Verdict::Arrived,
            "5.66 blocks is inside a tolerance of six"
        );
        // The same job, but the caller wants another nearby block.
        assert!(matches!(
            walk_close_to_x_near_y(&nav, at(0, 64, 0), at(9, 64, 9), 6, 1.0, true),
            Verdict::Start(Walk::Close { .. })
        ));
    }

    #[test]
    fn the_close_job_is_always_built_with_one_block_of_proximity() {
        let nav = idle(at(20, 64, 20));
        match walk_close_to_x_near_y(&nav, at(0, 64, 0), at(4, 64, 4), 3, 1.0, false) {
            Verdict::Start(Walk::Close {
                desired,
                nearby,
                speed,
                safe,
            }) => {
                assert_eq!(desired, at(0, 64, 0));
                assert_eq!(nearby, at(4, 64, 4));
                assert_eq!(speed, 1.0);
                assert!(!safe, "the caller's flag is passed through");
            }
            other => panic!("expected a start, got {other:?}"),
        }
    }

    #[test]
    fn walking_away_needs_the_distance_and_nothing_else() {
        let far = Where {
            at: at(40, 64, 0),
            done: true,
            running: Running::Away {
                avoid: at(0, 64, 0),
                distance: 20,
            },
        };
        assert_eq!(
            walk_away_from(&far, at(0, 64, 0), 20, 1.0),
            Verdict::Arrived,
            "distance >= 20 (:201)"
        );
        let close = Where {
            at: at(5, 64, 0),
            done: true,
            running: Running::Away {
                avoid: at(0, 64, 0),
                distance: 20,
            },
        };
        assert!(matches!(
            walk_away_from(&close, at(0, 64, 0), 20, 1.0),
            Verdict::Start(Walk::Away { .. })
        ));
    }

    #[test]
    fn a_body_already_far_with_no_job_still_gets_one() {
        // Java has no `else if` in walkAwayFrom (:196-209): the shortcut that
        // save a walk in walkToPos does not exist here.
        let nav = idle(at(100, 64, 0));
        assert!(
            matches!(
                walk_away_from(&nav, at(0, 64, 0), 20, 1.0),
                Verdict::Start(Walk::Away { distance: 20, .. })
            ),
            "walking away always starts a job unless its own job finished"
        );
    }

    #[test]
    fn a_finished_wander_is_an_arrival_whatever_the_distance() {
        let nav = Where {
            at: at(0, 64, 0),
            done: true,
            running: Running::Random { around: None },
        };
        assert_eq!(
            walk_to_random_pos(&nav, 10, 1.0),
            Verdict::Arrived,
            "instanceof PathJobRandomPos, then stop (:226-230)"
        );
    }

    #[test]
    fn a_wander_around_another_centre_is_replaced() {
        let nav = Where {
            at: at(0, 64, 0),
            done: false,
            running: Running::Random {
                around: Some((at(30, 64, 30), 10)),
            },
        };
        assert!(
            matches!(
                walk_to_random_around(&nav, at(0, 64, 0), 10, 1.0),
                Verdict::Start(Walk::RandomAround { around, range: 10, .. }) if around == at(0, 64, 0)
            ),
            "isJobFor compares the centre (:306)"
        );
        // The same centre and range: still walking.
        assert_eq!(
            walk_to_random_around(&nav, at(30, 64, 30), 10, 1.0),
            Verdict::Wait
        );
    }

    #[test]
    fn a_building_is_approached_from_its_middle_at_its_own_height() {
        assert_eq!(
            building_centre(at(0, 64, 0), at(8, 70, 10), 64),
            at(4, 64, 5),
            "the corners' middle, the hut block's y (:104-105)"
        );
    }

    #[test]
    fn no_building_means_arrived() {
        let nav = idle(at(0, 64, 0));
        assert_eq!(
            walk_to_building(&nav, None, BUILDING_REACH_DIST, 1.0),
            Verdict::Arrived,
            ":119-122"
        );
    }

    #[test]
    fn a_building_is_walked_to_with_its_centre_as_the_anchor() {
        let nav = idle(at(40, 64, 40));
        match walk_to_building(
            &nav,
            Some((at(10, 64, 10), at(6, 64, 6), at(14, 64, 14))),
            BUILDING_REACH_DIST,
            1.0,
        ) {
            Verdict::Start(Walk::Close {
                desired,
                nearby,
                safe,
                ..
            }) => {
                assert_eq!(desired, at(10, 64, 10), "the hut block (:123)");
                assert_eq!(nearby, at(10, 64, 10), "the middle of its corners");
                assert!(safe, "walkToBuilding asks for a safe destination (:107)");
            }
            other => panic!("expected a close job, got {other:?}"),
        }
    }

    #[test]
    fn a_hunter_near_its_hut_searches_from_where_it_stands() {
        let hut = at(0, 64, 0);
        let near = at(3, 64, 4); // 5 blocks, inside 4 x a range of 4
        assert_eq!(tree_start(hut, near, 4), near);
        assert_eq!(
            tree_start(hut, near, 1),
            hut,
            "5 > 1 x 4, so the search starts from the hut (:1200)"
        );
    }

    #[test]
    fn the_tree_range_is_horizontal_only() {
        let hut = at(0, 64, 0);
        let high = at(0, 200, 0);
        assert_eq!(
            tree_start(hut, high, 4),
            high,
            "getDistance2D ignores the height (:1200)"
        );
    }
}
