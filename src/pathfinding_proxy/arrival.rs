//! Reaching a position: it is there, it walks, it is **teleported**, or nothing
//! moves at all.
//!
//! **One predicate and three methods.** `isLivingAtSite` is the predicate —
//! `distSqr < square(range)` (`EntityUtils.java:299-303`). The three methods are
//! `EntityUtils.isLivingAtSiteWithMove` (`:263-289`), which is also the
//! fallback of both proxy overrides (`AbstractWalkToProxy.java:173-181`,
//! `EntityCitizenWalkToProxy.java:269-278`).
//!
//! **The branch that is not a walk.** Before it asks the caller's range,
//! `EntityUtils.isLivingAtSiteWithMove` asks whether the body is within
//! `TELEPORT_RANGE = 512` (`:46`, `:270`). If it is not, Java does not plan a
//! path and does not ask the navigator: it puts the body at the nearest valid
//! standing spot around the target (`EntityUtils.getSpawnPoint`, `:175-192`) and
//! **answers `true`** (`:270-286`). A target five hundred and thirteen blocks
//! away is therefore not a long walk, it is a teleport — and on the direct path
//! it counts as arrived, because the caller asks this method as the first half
//! of an `||` (`AbstractWalkToProxy.java:209`).
//!
//! **The gate.** The citizen override only starts a move when the navigator has
//! finished (`EntityCitizenWalkToProxy.java:295`); the parent override starts it
//! unconditionally (`:177`). [`Gate`] is that difference, and it is a variant
//! rather than a `bool` because "busy" is an answer the caller must not confuse
//! with "refused".
//!
//! **Java's answer is thrown away on the hop** (`AbstractWalkToProxy.java:134`:
//! both arms return `!onMove`), which is why [`move_to`] returns what happened
//! rather than a boolean: the caller needs to know whether the body was moved,
//! teleported or merely left alone, and Java's boolean cannot say.

use crate::entity_pathfinding::sq;
use crate::pathfinding::Pos;

use super::spawn::{SpawnWorld, spawn_near};
use super::ORIGIN;

/// The distance past which Java stops walking a body and moves it outright:
/// `TELEPORT_RANGE = 512` (`EntityUtils.java:46`).
///
/// It is a *range*, compared by [`within`] as `range²`, so it means 512 blocks
/// and not 512² (`:299-303`).
pub const TELEPORT_RANGE: i32 = 512;

/// `MIDDLE_BLOCK_OFFSET = 0.5D` (`EntityUtils.java:47`): the teleport puts the
/// body in the middle of the block, and the walk does the same
/// (`MinecoloniesAdvancedPathNavigate` centres its target node).
pub const MIDDLE_BLOCK_OFFSET: f64 = 0.5;

/// What `tryMoveLivingToXYZ` asks the navigator for: `walkToPos(entity, pos, 4,
/// true, speedFactor)` (`EntityUtils.java:248`).
pub const MOVE_RANGE: i32 = 4;

/// The speed factor of the one-argument `tryMoveLivingToXYZ`
/// (`EntityUtils.java:231`).
pub const MOVE_SPEED: f64 = 1.0;

/// The body, as the proxy reads it (`AbstractWalkToProxy.java:92`), plus the two
/// facts the arrival rules need.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Body {
    /// `BlockPos.containing(entity.getX(), entity.getY(), entity.getZ())`
    /// (`:92`): the block the body stands in, not its exact position. Java's
    /// teleport and its arrival tests both start from there.
    pub at: Pos,
    /// `worker.getNavigation().isDone()` (`EntityCitizenWalkToProxy.java:295`):
    /// whether the navigator has finished what it was doing.
    pub navigation_done: bool,
    /// Whether the body is one the port may move at all:
    /// `tryMoveLivingToXYZ` walks an `AbstractFastMinecoloniesEntity` and
    /// **returns `true` without moving anything** for any other mob
    /// (`EntityUtils.java:246-250`).
    pub ours: bool,
}

impl Body {
    /// A citizen standing at `at`, navigator idle, and movable: the ordinary
    /// case.
    pub const fn here(at: Pos) -> Body {
        Body {
            at,
            navigation_done: true,
            ours: true,
        }
    }
}

/// Whether the move waits for the navigator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    /// `AbstractWalkToProxy.isLivingAtSiteWithMove` (`:173-181`): move now.
    /// A general entity keeps this one (`GeneralEntityWalkToProxy` overrides
    /// nothing).
    Always,
    /// `EntityCitizenWalkToProxy.isWorkerAtSiteWithMove` (`:290-302`): move only
    /// when `worker.getNavigation().isDone()` (`:295`).
    WhenIdle,
}

/// What the arrival rules decided for one target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arrival {
    /// Within the caller's range (`EntityUtils.java:288`).
    There,
    /// Within `TELEPORT_RANGE` but outside the caller's range, and this method
    /// does not move anything (`:288`). Only [`arrive`] answers this: the two
    /// overrides turn it into [`Arrival::Walk`].
    NotThere,
    /// Java walks the body: `tryMoveLivingToXYZ` (`:229-251`).
    Walk {
        /// The cell to walk to.
        to: Pos,
        /// The reach the navigator is given: [`MOVE_RANGE`].
        range: i32,
        /// The speed factor it is given: [`MOVE_SPEED`].
        speed: f64,
    },
    /// The gate is closed: the navigator has not finished, so Java starts
    /// nothing this tick and answers `false`
    /// (`EntityCitizenWalkToProxy.java:295`, `:299`).
    Busy {
        /// The cell the move was withheld for.
        at: Pos,
    },
    /// Beyond `TELEPORT_RANGE`: the body is put at `at` and Java reports
    /// arrival (`EntityUtils.java:270-286`).
    Teleport {
        /// Where the body is put: a valid standing spot near the target, or the
        /// target itself when none was found (`:274-277`).
        at: Pos,
    },
    /// Not a body the port moves: `tryMoveLivingToXYZ` answers `true` and does
    /// nothing (`:246-250`).
    LeftAlone {
        /// The cell it was asked to walk to.
        at: Pos,
    },
    /// The target is the origin: Java's "no target" (`:265-268`).
    Nowhere,
}

impl Arrival {
    /// Java's boolean, as the proxy hands it on.
    ///
    /// `There` and `Teleport` are `true`; `Busy`, `NotThere`, `Nowhere` and
    /// `LeftAlone` are `false` — **including `LeftAlone`**, because
    /// `AbstractWalkToProxy.isLivingAtSiteWithMove` ignores what
    /// `tryMoveLivingToXYZ` returned and answers `false` itself (`:175-180`).
    pub const fn arrived(self) -> bool {
        matches!(self, Arrival::There | Arrival::Teleport { .. })
    }

    /// The cell this answer is about, when it is about one.
    pub const fn at(self) -> Option<Pos> {
        match self {
            Arrival::Walk { to, .. } => Some(to),
            Arrival::Busy { at }
            | Arrival::LeftAlone { at }
            | Arrival::Teleport { at } => Some(at),
            Arrival::There | Arrival::NotThere | Arrival::Nowhere => None,
        }
    }
}

/// `EntityUtils.isLivingAtSite` (`:299-303`): `distSqr < range²`, three axes,
/// strictly.
///
/// **Not the chain's `reached`**, which is the same comparison with height made
/// optional by `careAboutY()` (`waypoint::Waypoints::reached`). Java has two
/// tests and so does the port: this one is the arrival rule and always counts
/// height.
///
/// **The comparison is strict**, and it is the one place where the port widens
/// Java's arithmetic: `:301` compares `BlockPosUtil.distSqr` — an **`int`**, which
/// overflows past 46 340 blocks — against `MathUtils.square(range)`, a
/// **`double`**. The port compares `i64` against `i64` (`entity_pathfinding::sq`),
/// so no distance wraps; under 46 340 blocks the two agree exactly, and
/// `512.0 * 512.0` is `262 144.0` either way.
pub fn within(body: Pos, target: Pos, range: i32) -> bool {
    let range = i64::from(range);
    sq(body, target) < range * range
}

/// `EntityUtils.isLivingAtSiteWithMove(body, x, y, z, range)` (`:263-289`), the
/// bare one — the method the two overrides call first.
///
/// **It moves the body only in the teleport branch.** Within
/// `TELEPORT_RANGE` and outside `range` it answers `false` and leaves the body
/// where it is (`:288`); the overrides are what turn that `false` into a walk.
pub fn arrive<W: SpawnWorld + ?Sized>(body: Pos, target: Pos, range: i32, world: &W) -> Arrival {
    // `:265-268`: the origin is "there is no target".
    if target == ORIGIN {
        return Arrival::Nowhere;
    }

    // `:270-286`: past 512 blocks Java does not walk, it moves — and says the
    // body arrived. `getSpawnPoint` may answer null, and then the target itself
    // is used (`:274-277`).
    if !within(body, target, TELEPORT_RANGE) {
        return Arrival::Teleport {
            at: spawn_near(target, world).unwrap_or(target),
        };
    }

    // `:288`: the caller's own range.
    if within(body, target, range) {
        Arrival::There
    } else {
        Arrival::NotThere
    }
}

/// The two overrides of `isLivingAtSiteWithMove`: `AbstractWalkToProxy.java:173-181`
/// and `EntityCitizenWalkToProxy.java:269-278`, which differ by [`Gate`].
///
/// The shape is Java's: ask [`arrive`] first, and only when it said "not there"
/// try to move the body (`:175-179`). So the teleport wins over the walk — a
/// body five hundred blocks away is moved, never walked — and a busy navigator
/// wins over both.
pub fn move_to<W: SpawnWorld + ?Sized>(
    body: &Body,
    target: Pos,
    range: i32,
    gate: Gate,
    world: &W,
) -> Arrival {
    match arrive(body.at, target, range, world) {
        // `:175`: `EntityUtils.isLivingAtSiteWithMove` answered true — it is
        // within `range`, or it was teleported there, and either way the
        // override returns true without asking the navigator anything.
        Arrival::There => Arrival::There,
        Arrival::Teleport { at } => Arrival::Teleport { at },
        Arrival::Nowhere => Arrival::Nowhere,

        // `:176-178`: not there, so `tryMoveLivingToXYZ(entity, x, y, z)`.
        Arrival::NotThere => {
            // `:248-250`: a mob this port does not own is not moved, and
            // `tryMoveLivingToXYZ` says so by answering true — an answer both
            // overrides then ignore.
            if !body.ours {
                return Arrival::LeftAlone { at: target };
            }
            // `EntityCitizenWalkToProxy.java:295`: the citizen is only moved
            // when its navigator has nothing left to do.
            if gate == Gate::WhenIdle && !body.navigation_done {
                return Arrival::Busy { at: target };
            }
            // `EntityUtils.java:229-251`: one speed factor, one reach.
            Arrival::Walk {
                to: target,
                range: MOVE_RANGE,
                speed: MOVE_SPEED,
            }
        }

        // `arrive` answers none of the three above — it neither walks, nor waits
        // on a navigator, nor asks who the body is. If a later version of it
        // starts to, the answer is reported rather than overwritten.
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pathfinding::at;
    use crate::pathfinding_proxy::fake::Floor;

    #[test]
    fn the_caller_range_is_compared_strictly() {
        let world = Floor::everywhere();
        assert_eq!(
            arrive(at(0, 0, 0), at(2, 0, 0), 3, &world),
            Arrival::There,
            "4 < 9 (:301)"
        );
        assert_eq!(
            arrive(at(0, 0, 0), at(3, 0, 0), 3, &world),
            Arrival::NotThere,
            "9 < 9 is false: `distSqr < square(range)` is strict (:301)"
        );
        assert_eq!(
            arrive(at(5, 64, 5), at(5, 64, 5), 1, &world),
            Arrival::There,
            "standing on it is 0 < 1"
        );
    }

    #[test]
    fn a_target_five_hundred_and_twelve_blocks_away_is_already_a_teleport() {
        // `:270` asks `isLivingAtSite(…, TELEPORT_RANGE)`, and `:301` compares
        // `distSqr < square(range)` — **strictly**, with `square(512)` =
        // `262 144.0` (`MathUtils.java:31-34`). At exactly 512 blocks the
        // squared distance *is* 262 144, the test is false, and Java teleports.
        let world = Floor::everywhere();
        assert_eq!(
            arrive(at(0, 0, 0), at(512, 0, 0), 4, &world),
            Arrival::Teleport { at: at(512, 0, 0) },
            "262 144 < 262 144 is false, so 512 is outside the walking range"
        );
        assert_eq!(
            arrive(at(0, 0, 0), at(511, 0, 0), 4, &world),
            Arrival::NotThere,
            "261 121 < 262 144 is true: 511 still walks"
        );
        assert_eq!(
            arrive(at(0, 0, 0), at(513, 0, 0), 4, &world),
            Arrival::Teleport { at: at(513, 0, 0) },
            "263 169 is far past it too"
        );
    }

    #[test]
    fn a_teleport_is_reported_as_arriving_and_a_walk_is_not() {
        assert!(Arrival::Teleport { at: at(0, 0, 0) }.arrived(), ":270-286 returns true");
        assert!(Arrival::There.arrived());
        assert!(!Arrival::Busy { at: at(0, 0, 0) }.arrived(), ":299 returns false");
        assert!(
            !Arrival::LeftAlone { at: at(0, 0, 0) }.arrived(),
            ":175-180 ignores tryMoveLivingToXYZ's true and answers false"
        );
        assert!(!Arrival::NotThere.arrived());
        assert!(!Arrival::Nowhere.arrived(), ":267 returns false for the origin");
    }

    #[test]
    fn the_origin_is_refused_before_anything_else() {
        let world = Floor::everywhere();
        assert_eq!(
            arrive(at(900, 0, 900), ORIGIN, 4, &world),
            Arrival::Nowhere,
            "x == 0 && y == 0 && z == 0 is checked first (:265-268), so not even \
             the teleport range is asked"
        );
    }

    #[test]
    fn the_teleport_happens_at_the_nearest_valid_spot_not_on_the_target() {
        // `getSpawnPoint` (`:175-192`) scans around the target; here only one
        // cell in the scan is standable.
        let spot = at(599, 3, 0);
        let world = Floor::only(&[spot, at(598, 3, 0)]);
        assert_eq!(
            arrive(at(0, 0, 0), at(600, 0, 0), 4, &world),
            Arrival::Teleport { at: spot }
        );
    }

    #[test]
    fn with_no_standable_spot_the_target_itself_is_used() {
        // `:274-277`: `spawnPoint == null` → `new BlockPos(x, y, z)`.
        let world = Floor::only(&[]);
        assert_eq!(
            arrive(at(0, 0, 0), at(600, 0, 0), 4, &world),
            Arrival::Teleport { at: at(600, 0, 0) }
        );
    }

    #[test]
    fn the_override_walks_a_body_that_is_within_the_teleport_range() {
        let world = Floor::everywhere();
        assert_eq!(
            move_to(&Body::here(at(0, 0, 0)), at(20, 0, 0), 4, Gate::Always, &world),
            Arrival::Walk {
                to: at(20, 0, 0),
                range: MOVE_RANGE,
                speed: MOVE_SPEED
            },
            ":176-178 calls tryMoveLivingToXYZ, which asks for 4 blocks at 1.0 (:248)"
        );
    }

    #[test]
    fn the_teleport_wins_over_the_walk() {
        // `:175`: the override never reaches its `tryMoveLivingToXYZ` when the
        // bare method already answered true, and a teleport answers true.
        let world = Floor::everywhere();
        assert_eq!(
            move_to(&Body::here(at(0, 0, 0)), at(900, 0, 0), 4, Gate::Always, &world),
            Arrival::Teleport { at: at(900, 0, 0) }
        );
    }

    #[test]
    fn a_citizen_whose_navigator_is_busy_is_not_moved() {
        let world = Floor::everywhere();
        let busy = Body {
            navigation_done: false,
            ..Body::here(at(0, 0, 0))
        };
        assert_eq!(
            move_to(&busy, at(20, 0, 0), 4, Gate::WhenIdle, &world),
            Arrival::Busy { at: at(20, 0, 0) },
            "EntityCitizenWalkToProxy.java:295 gates the move on isDone()"
        );
        assert_eq!(
            move_to(&busy, at(20, 0, 0), 4, Gate::Always, &world),
            Arrival::Walk {
                to: at(20, 0, 0),
                range: MOVE_RANGE,
                speed: MOVE_SPEED
            },
            "the parent override has no gate (:177)"
        );
    }

    #[test]
    fn a_body_the_port_does_not_own_is_left_where_it_is() {
        let world = Floor::everywhere();
        let stranger = Body {
            ours: false,
            ..Body::here(at(0, 0, 0))
        };
        let arrival = move_to(&stranger, at(20, 0, 0), 4, Gate::Always, &world);
        assert_eq!(arrival, Arrival::LeftAlone { at: at(20, 0, 0) });
        assert!(!arrival.arrived(), "and Java still says it has not arrived");
    }
}
