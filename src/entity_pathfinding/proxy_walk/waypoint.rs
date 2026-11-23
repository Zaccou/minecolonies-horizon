//! The walk-to proxy: for a target further than twenty blocks, Java walks a
//! chain of intermediate positions instead of aiming straight at it.
//!
//! **This is what the two files the brief names actually do.**
//! `proxy/AbstractWalkToProxy.java` (320 lines) and
//! `proxy/EntityCitizenWalkToProxy.java` (303) contain no door, no ladder and no
//! fence: they choose *waypoints*. A citizen's are its colony's
//! (`EntityCitizenWalkToProxy.java:48-56`), a miner's are its shaft nodes
//! (`:99-231`, not ported — see `MANQUANT.md` §3), and the rule that picks them
//! is a weighted score over the colony's point set (`AbstractWalkToProxy.java:268-307`).
//!
//! **Why a chain at all.** Java's reason is the one in its constants: a search
//! is good near the body and bad over long distances (`MIN_RANGE_FOR_DIRECT_PATH`,
//! `:22`), so past twenty blocks it hands the navigation a sequence of short
//! hops, each of which a short search can solve.
//!
//! **What a port gets out of it.** The choice is pure arithmetic over positions
//! — no world read, no entity — so it is here and testable. What Java does with
//! it is *move the entity* each tick (`EntityUtils.tryMoveLivingToXYZ`,
//! `:177`), which is the navigator's job and not a mod's (`entity_pathfinding`'s
//! `MANQUANT.md` §1). So [`Waypoints::walk_to`] answers
//! [`Next::Direct`] or [`Next::Proxy`] and leaves the moving to the caller.
//!
//! **One deliberate difference: the point order.** Java iterates a `Set`
//! (`getWayPoints().keySet()`, `:55`), so two runs can pick different proxies
//! when two weights tie, and the recursion's shape depends on hash order. The
//! port takes the points in the order it is given and breaks a tie on the first
//! — pass them sorted and the chain is reproducible, which is what
//! `entity_pathfinding`'s `MANQUANT.md` §6 asks of every draw.

use crate::entity_pathfinding::sq;
use crate::pathfinding::Pos;

/// The squared distance under which a body aims straight at its target:
/// `MIN_RANGE_FOR_DIRECT_PATH = 400` (`AbstractWalkToProxy.java:22`), compared
/// against `getDistanceSquared`, so twenty blocks — not four hundred.
pub const MIN_RANGE_FOR_DIRECT_PATH: f64 = 400.0;

/// The squared distance under which a body counts as being somewhere:
/// `MIN_DISTANCE = 25` (`:27`), so five blocks.
pub const MIN_DISTANCE: f64 = 25.0;

/// How close to a proxy a body must be to have reached it:
/// `PROXY_RANGE = 3` (`:32`), used by `isLivingAtSiteWithMove` (`:134`).
pub const PROXY_RANGE: i32 = 3;

/// The squared distance between two positions, optionally ignoring height —
/// `BlockPosUtil.getDistanceSquared` (`BlockPosUtil.java:401-414`) against
/// `getDistanceSquared2D` (`:469-481`), chosen by `careAboutY()`
/// (`AbstractWalkToProxy.java:93-94`).
fn sq2d(a: Pos, b: Pos) -> f64 {
    let dx = i64::from(a[0] - b[0]);
    let dz = i64::from(a[2] - b[2]);
    (dx * dx + dz * dz) as f64
}

/// Where the body should walk next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: a direct aim or one hop of the chain
pub enum Next {
    /// Straight at the target, with no proxy in between
    /// (`takeTheDirectPath`, `:201-222`).
    Direct {
        /// The position aimed at: always the target.
        at: Pos,
        /// Whether the body is there. **Java's sense, quirks included**: on the
        /// move it is "the body is within range"; off the move it is
        /// `!isLivingAtSite` (`:214`), so "arrived" there means "away from it".
        arrived: bool,
    },
    /// At this proxy first (`:134-141`).
    Proxy {
        /// The proxy to walk to.
        at: Pos,
        /// `!onMove`, which is all Java's boolean says on this path (`:137`,
        /// `:140`).
        arrived: bool,
    },
}

impl Next {
    /// The position the body should walk to.
    pub const fn at(self) -> Pos {
        match self {
            Next::Direct { at, .. } | Next::Proxy { at, .. } => at,
        }
    }

    /// Whether Java would call this "arrived".
    pub const fn arrived(self) -> bool {
        match self {
            Next::Direct { arrived, .. } | Next::Proxy { arrived, .. } => arrived,
        }
    }

    /// Whether the body is heading for an intermediate point.
    pub const fn through_a_proxy(self) -> bool {
        matches!(self, Next::Proxy { .. })
    }
}

/// One entity's chain of proxies, and the target it is walking towards.
///
/// **The state is Java's, field for field**: `proxyList` (`:42`), `currentProxy`
/// (`:47`) and `target` (`:52`). Keeping the same three makes the port checkable
/// against the Java rather than against a rewrite of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Waypoints {
    /// The points a proxy may be chosen from — `getWayPoints`
    /// (`EntityCitizenWalkToProxy.java:48-56`), the colony's for a citizen.
    points: Vec<Pos>,
    /// `careAboutY()` (`:58-62`): a citizen says `true`.
    care_about_y: bool,
    /// `proxyList`: the rest of the chain, first next.
    list: Vec<Pos>,
    /// `currentProxy`: the one being walked to.
    current: Option<Pos>,
    /// `target`: the goal the chain was built for.
    target: Option<Pos>,
}

impl Waypoints {
    /// A chain over `points`, with the height rule of `care_about_y`.
    pub fn new(points: Vec<Pos>, care_about_y: bool) -> Waypoints {
        Waypoints {
            points,
            care_about_y,
            list: Vec::new(),
            current: None,
            target: None,
        }
    }

    /// A citizen's chain: the colony's points, height first
    /// (`EntityCitizenWalkToProxy.java:58-62`).
    pub fn for_a_citizen(points: Vec<Pos>) -> Waypoints {
        Waypoints::new(points, true)
    }

    /// The goal the chain was built for, if any.
    pub fn target(&self) -> Option<Pos> {
        self.target
    }

    /// The proxy being walked to, if any.
    pub fn current(&self) -> Option<Pos> {
        self.current
    }

    /// The rest of the chain — `getProxyList`, which Java copies (`:148-151`).
    pub fn list(&self) -> &[Pos] {
        &self.list
    }

    /// `IWalkToProxy.reset` (`IWalkToProxy.java:102`): forget the target, keep
    /// nothing.
    ///
    /// Java drops `target` only (`AbstractWalkToProxy.java:316-320`); the next
    /// `walkToBlock` notices the change and calls `resetProxyList`
    /// (`:86-90`), which clears the other two. Here the three go together,
    /// because a chain without its target is not a state anything can ask
    /// about.
    pub fn reset(&mut self) {
        self.target = None;
        self.current = None;
        self.list.clear();
    }

    /// Whether a body at `at` has reached `pos` within `range` blocks —
    /// `EntityUtils.isLivingAtSite` (`EntityUtils.java:301-305`):
    /// `distSqr < range²`, strictly.
    ///
    /// **`range` is the caller's, not a constant.** `takeTheDirectPath` passes
    /// the `range` argument of `walkToBlock` straight through
    /// (`AbstractWalkToProxy.java:209`, `:214`), so a caller asking for "within
    /// one block" gets one block; the proxy hop is the one place Java uses its
    /// own `PROXY_RANGE = 3` (`:134`).
    pub fn reached(&self, at: Pos, pos: Pos, range: i32) -> bool {
        let range = f64::from(range);
        self.sq(at, pos) < range * range
    }

    /// The squared distance the chain works in, height included or not
    /// (`:93-94`).
    fn sq(&self, a: Pos, b: Pos) -> f64 {
        if self.care_about_y {
            sq(a, b) as f64
        } else {
            sq2d(a, b)
        }
    }

    /// **The entry point**: `walkToBlock(target, range, onMove)` (`:84-141`).
    ///
    /// `at` is the body's own block, which Java reads from the entity
    /// (`BlockPos.containing(entity.getX(), …)`, `:92`); `range` is the arrival
    /// tolerance the caller asks for, used only on the direct path.
    pub fn walk_to(&mut self, at: Pos, target: Pos, range: i32, on_move: bool) -> Next {
        // `:86-90`: a new target throws the chain away.
        if self.target != Some(target) {
            self.reset();
            self.target = Some(target);
        }

        let distance_to_path = self.sq(at, target);

        // `:96-109`: near enough to aim at the target itself.
        if distance_to_path <= MIN_RANGE_FOR_DIRECT_PATH {
            self.current = if distance_to_path <= MIN_DISTANCE {
                None
            } else {
                Some(target)
            };
            self.list.clear();
            return self.direct(at, target, range, on_move);
        }

        // `:111-114`: the chain is built once per target.
        if self.current.is_none() {
            let point = self.fill_proxy_list(at, target, distance_to_path);
            self.current = Some(point);
        }

        let Some(current) = self.current else {
            return self.direct(at, target, range, on_move);
        };

        // `:116-120`: three distances decide whether a hop is skipped, and all
        // three are `getDistanceSquared` — three-dimensional whatever
        // `careAboutY()` says. Only `distanceToPath` (`:93-94`) and the weight of
        // `getProxy` (`:276-277`) are height-optional.
        let distance_to_proxy = sq(at, current) as f64;
        let (distance_to_next, distance_proxy_next) = match self.list.first().copied() {
            Some(next) => (sq(at, next) as f64, sq(current, next) as f64),
            None => (sq(at, target) as f64, sq(current, target) as f64),
        };

        // `:122-132`: close enough to this proxy, or the proxy behind it is
        // closer than this one is to it — either way, take the next one.
        if distance_to_proxy < MIN_DISTANCE || distance_to_next < distance_proxy_next {
            match self.list.first().copied() {
                Some(next) => {
                    self.list.remove(0);
                    self.current = Some(next);
                }
                None => {
                    self.current = Some(target);
                    return self.direct(at, target, range, on_move);
                }
            }
        }

        let Some(current) = self.current else {
            return self.direct(at, target, range, on_move);
        };

        // `:134-140`: the point of the call is a side effect — Java moves the
        // entity here (`isLivingAtSiteWithMove`, `:173-181`) and throws its
        // answer away, since both arms return `!onMove`. The arrival test for a
        // *proxy* is `PROXY_RANGE = 3` (`:134`), and the caller is the one that
        // moves the body, so all that is left to report is that boolean.
        Next::Proxy {
            at: current,
            arrived: !on_move,
        }
    }

    /// `takeTheDirectPath` (`:201-222`), boolean and all.
    fn direct(&mut self, at: Pos, target: Pos, range: i32, on_move: bool) -> Next {
        let arrived = if on_move {
            // `:208-210` asks twice, the second time with the entity's own
            // height when `!careAboutY()`, which makes the second test 2D — the
            // same answer [`Self::sq`] already gives.
            self.reached(at, target, range)
        } else {
            // `:214`: off the move, "arrived" means "not standing there".
            !self.reached(at, target, range)
        };
        if arrived {
            self.target = None;
        }
        Next::Direct { at: target, arrived }
    }

    /// `fillProxyList` (`:232-248`): build the chain, then take its head off.
    ///
    /// Java asks `getSpecializedProxy` first — the miner — and falls back to
    /// `getProxy`; the miner is not ported (`MANQUANT.md` §3), so this is the
    /// fallback alone. The removal is not a bug: `getProxy` already pushed that
    /// point as the chain's first element, and `walkToBlock` uses the returned
    /// point as `currentProxy` with the rest left in the list (`:130-131`).
    fn fill_proxy_list(&mut self, from: Pos, target: Pos, distance_to_path: f64) -> Pos {
        let point = self.chain(from, target, distance_to_path);
        if !self.list.is_empty() {
            self.list.remove(0);
        }
        point
    }

    /// `getProxy` (`:268-307`), recursion written as a loop.
    ///
    /// Java recurses — push the best point, call itself from there with the
    /// point's own distance as the new bound, and return the list's head
    /// (`:296-303`). Each call pushes exactly one point and never revisits one
    /// (`:283`), so the iteration appends the same points in the same order.
    ///
    /// **The weight** is `simpleDistance² + 2 × targetDistance` on squared
    /// distances (`:278`), and the three filters are Java's: the point must be
    /// appreciably nearer the target than the bound (`targetDistance * 1.5 <
    /// distanceToPath`), further than [`MIN_DISTANCE`] from the body, and nearer
    /// than the bound itself.
    ///
    /// **Java's `:291-294` is dead** — `if (proxyList.contains(proxyPoint))
    /// return target;` after a loop whose guard already excludes a point in the
    /// list (`:283`), and `contains(null)` is false anyway. Not ported.
    fn chain(&mut self, from: Pos, target: Pos, distance_to_path: f64) -> Pos {
        let mut position = from;
        let mut bound = distance_to_path;
        let mut added = false;

        loop {
            let mut best: Option<(Pos, f64)> = None;
            // Each level starts its search from scratch: Java's recursion calls
            // `getProxy` again and re-initialises `weight = Double.MAX_VALUE`
            // (`:270`). Carrying the previous level's weight would refuse a next
            // hop whose score is worse in absolute terms but better for the
            // shorter bound it is measured against.
            let mut weight = f64::MAX;
            for way in &self.points {
                let simple = self.sq(position, *way);
                let target_distance = self.sq(*way, target);
                let current_weight = simple * simple + target_distance + target_distance;
                if current_weight < weight
                    && target_distance * 1.5 < bound
                    && simple > MIN_DISTANCE
                    && simple < bound
                    && !self.list.contains(way)
                {
                    weight = current_weight;
                    best = Some((*way, target_distance));
                }
            }
            let Some((chosen, distance)) = best else {
                break;
            };
            self.list.push(chosen);
            added = true;
            position = chosen;
            bound = distance;
        }

        // `:296-303` returns `proxyList.get(0)`, which may be a point a
        // specialised proxy pushed before this call; `:306` returns the target
        // when nothing was added at all.
        if added {
            self.list.first().copied().unwrap_or(target)
        } else {
            target
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pathfinding::at;

    #[test]
    fn a_target_within_four_hundred_blocks_squared_is_walked_directly() {
        let mut w = Waypoints::for_a_citizen(vec![at(10, 0, 10)]);
        let next = w.walk_to(at(0, 0, 0), at(20, 0, 0), 1, true);
        assert_eq!(
            next,
            Next::Direct {
                at: at(20, 0, 0),
                arrived: false
            },
            "400 blocks squared is twenty blocks (:22)"
        );
        assert!(!next.through_a_proxy());
        assert_eq!(w.current(), Some(at(20, 0, 0)), "and the target is the proxy");
        assert!(w.list().is_empty());
    }

    #[test]
    fn a_target_under_five_blocks_leaves_no_proxy_at_all() {
        let mut w = Waypoints::for_a_citizen(vec![]);
        let next = w.walk_to(at(0, 0, 0), at(4, 0, 0), 1, true);
        assert_eq!(
            next,
            Next::Direct {
                at: at(4, 0, 0),
                arrived: false
            }
        );
        assert_eq!(w.current(), None, "inside MIN_DISTANCE = 25 (:98-101)");
        assert_eq!(w.target(), Some(at(4, 0, 0)));
    }

    #[test]
    fn arriving_is_the_callers_range_not_a_constant() {
        // `takeTheDirectPath` hands the caller's `range` to `isLivingAtSite`
        // (`AbstractWalkToProxy.java:209`, `:214`): two blocks away is arrived
        // for a caller who asked for three, and not for one who asked for one.
        let mut wide = Waypoints::for_a_citizen(vec![]);
        let next = wide.walk_to(at(0, 0, 0), at(2, 0, 0), 3, true);
        assert!(next.arrived(), "2² < 3² (:209)");
        assert_eq!(wide.target(), None, "takeTheDirectPath clears it (:217-220)");

        let mut narrow = Waypoints::for_a_citizen(vec![]);
        let next = narrow.walk_to(at(0, 0, 0), at(2, 0, 0), 1, true);
        assert!(
            !next.arrived(),
            "2² is not under 1²: the tolerance is the argument, not PROXY_RANGE"
        );
        assert_eq!(narrow.target(), Some(at(2, 0, 0)), "so the target stands");

        let mut exact = Waypoints::for_a_citizen(vec![]);
        assert!(
            exact.walk_to(at(2, 0, 0), at(2, 0, 0), 1, true).arrived(),
            "distSqr 0 < 1: standing on it is arriving at any range"
        );
    }

    #[test]
    fn a_far_target_with_a_waypoint_on_the_way_is_reached_through_it() {
        let mut w = Waypoints::for_a_citizen(vec![at(10, 0, 10)]);
        let next = w.walk_to(at(0, 0, 0), at(30, 0, 0), 1, true);
        assert_eq!(
            next,
            Next::Proxy {
                at: at(10, 0, 10),
                arrived: false
            },
            "the weight is simple² + 2 × targetDistance (:278)"
        );
        assert!(next.through_a_proxy());
        assert_eq!(next.at(), at(10, 0, 10));
    }

    #[test]
    fn a_waypoint_behind_the_body_is_not_a_proxy() {
        let mut w = Waypoints::for_a_citizen(vec![at(-30, 0, 0)]);
        let next = w.walk_to(at(0, 0, 0), at(30, 0, 0), 1, true);
        assert_eq!(
            next,
            Next::Proxy {
                at: at(30, 0, 0),
                arrived: false
            },
            "a point as far from the body as the target is does not pass \
             `simpleDistance < distanceToPath` (:282), so getProxy answers the \
             target itself (:306) — and Java still calls it a proxy"
        );
    }

    #[test]
    fn the_chain_advances_when_the_body_reaches_its_proxy() {
        let mut w = Waypoints::for_a_citizen(vec![at(10, 0, 0), at(25, 0, 0)]);
        assert_eq!(
            w.walk_to(at(0, 0, 0), at(40, 0, 0), 1, true),
            Next::Proxy {
                at: at(10, 0, 0),
                arrived: false
            }
        );
        assert_eq!(
            w.list().to_vec(),
            vec![at(25, 0, 0)],
            "the rest of the chain waits behind the current proxy"
        );
        assert_eq!(
            w.walk_to(at(10, 0, 0), at(40, 0, 0), 1, true),
            Next::Proxy {
                at: at(25, 0, 0),
                arrived: false
            },
            "distanceToProxy < MIN_DISTANCE takes the next one (:122-131)"
        );
        assert!(w.list().is_empty());
    }

    #[test]
    fn each_level_of_the_chain_weighs_its_points_from_scratch() {
        // Java's recursion restarts `weight` at `Double.MAX_VALUE` on every
        // call (`AbstractWalkToProxy.java:270`), so the second hop may score
        // worse than the first in absolute terms and still be chosen: measured
        // against its own shorter bound, it is the best one left.
        let mut w = Waypoints::for_a_citizen(vec![at(10, 0, 0), at(40, 0, 0)]);
        assert_eq!(
            w.walk_to(at(0, 0, 0), at(50, 0, 0), 1, true),
            Next::Proxy {
                at: at(10, 0, 0),
                arrived: false
            }
        );
        assert_eq!(
            w.list().to_vec(),
            vec![at(40, 0, 0)],
            "the chain is [10, 40]: the second hop scores 810 200 against the \
             first's 13 200, and Java takes it anyway"
        );
    }

    #[test]
    fn a_new_target_throws_the_chain_away() {
        let mut w = Waypoints::for_a_citizen(vec![at(10, 0, 0), at(25, 0, 0)]);
        w.walk_to(at(0, 0, 0), at(40, 0, 0), 1, true);
        assert_eq!(w.current(), Some(at(10, 0, 0)));

        let next = w.walk_to(at(0, 0, 0), at(10, 0, 0), 1, true);
        assert_eq!(
            next,
            Next::Direct {
                at: at(10, 0, 0),
                arrived: false
            },
            "the new target is inside the direct range"
        );
        assert!(w.list().is_empty(), "resetProxyList (:86-90, :253-257)");
        assert_eq!(w.target(), Some(at(10, 0, 0)));
    }

    #[test]
    fn a_proxy_a_hundred_blocks_up_is_weighed_in_2d_and_dropped_in_3d() {
        // A point a hundred blocks up and ten across: near in 2D, far in 3D.
        let points = vec![at(10, 100, 0)];

        // `getProxy` weighs with `getDistanceSquared2D` when `careAboutY()` is
        // false (`AbstractWalkToProxy.java:276-277`), so this point *is* chosen
        // as a hop — and then the three distances of `:116-120`, which are
        // `getDistanceSquared` whatever the entity says, discard it on the spot:
        // the body is closer to its target (900) than the proxy is to it
        // (10 400), so `currentProxy` becomes the target. The 2D choice never
        // survives one call.
        let mut flat = Waypoints::new(points.clone(), false);
        assert_eq!(
            flat.walk_to(at(0, 0, 0), at(30, 0, 0), 1, true),
            Next::Direct {
                at: at(30, 0, 0),
                arrived: false
            },
            "the 3D hop test of :116-120 discards a proxy a hundred blocks up"
        );
        assert_eq!(flat.current(), Some(at(30, 0, 0)), "the target, not the hop");

        // With `careAboutY()` true the same point is never chosen at all
        // (`getDistanceSquared`, `:276`), so the chain is the target from the
        // start — and Java still calls that a proxy (`:134-140`).
        let mut tall = Waypoints::new(points, true);
        assert_eq!(
            tall.walk_to(at(0, 0, 0), at(30, 0, 0), 1, true),
            Next::Proxy {
                at: at(30, 0, 0),
                arrived: false
            },
            "a citizen's careAboutY (:58-62) refuses it in the weight"
        );
    }
}
