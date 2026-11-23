//! The whole call: `walkToBlock(target, range, onMove)` (`AbstractWalkToProxy.java:84-141`),
//! its state, and what its answer means to the AI that asked.
//!
//! **Three things happen in order.** A new target throws the chain away
//! (`:86-90`). The chain then answers a position — the target itself within
//! twenty blocks, a hop of the colony's way points beyond (`waypoint`). And that
//! position is *reached*: it is there, it is walked, it is teleported, or nothing
//! moves (`arrival`). Only the third step is this module's; it holds the state
//! between ticks, which is what Java keeps in the proxy object a citizen's AI
//! makes once (`AbstractEntityAIBasic.java:900-903`).
//!
//! **What the answer means.** `walkWithProxy` (`:896-911`) turns `true` into
//! "stop the navigator, work on the block" and `false` into "delay
//! `DELAY_RECHECK` ticks and ask again"; [`after`] is that mapping and
//! [`DEFAULT_RANGE_FOR_DELAY`] is the range it asks for. A caller that does not
//! follow it walks the body to the right cell and then keeps asking.
//!
//! **The one refusal in these three files.** A target at the origin is Java's
//! "there is no target" (`EntityUtils.java:265-268`); Java answers `false` from
//! deep inside the arrival test, after the chain has been built and its first hop
//! chosen, and is asked again on the next tick, forever. The port refuses at the
//! entrance and keeps the answer ([`Refused::Origin`]), because a demand with no
//! target is a caller defect and re-deriving a chain for it every tick hides it.
//!
//! **A teleport is never "arrived" here, and that is not a simplification.** The
//! direct path is only taken within `MIN_RANGE_FOR_DIRECT_PATH = 400`
//! (`AbstractWalkToProxy.java:22`, i.e. twenty blocks), so
//! `isLivingAtSiteWithMove` can only reach its teleport branch on a *hop*
//! (`:134`), where Java returns `!onMove` whatever happened. The teleport's
//! "true" answer is [`super::arrival::Arrival::arrived`], and it matters to the
//! callers of `EntityUtils.isLivingAtSiteWithMove` that are not this proxy.

use crate::entity_pathfinding::proxy_walk::waypoint::{Next, PROXY_RANGE, Waypoints};
use crate::pathfinding::Pos;

use super::arrival::{Arrival, Body, move_to, within};
use super::choose::{ColonyFacts, Hut, Kind, Specialisation};
use super::spawn::SpawnWorld;
use super::ORIGIN;

/// `DEFAULT_RANGE_FOR_DELAY = 4` (`CitizenConstants.java:161`): how close
/// `walkWithProxy(stand)` (`AbstractEntityAIBasic.java:887-891`) wants the body
/// before it works.
pub const DEFAULT_RANGE_FOR_DELAY: i32 = 4;

/// `DELAY_RECHECK = 10` (`CitizenConstants.java:156`): the delay an AI takes when
/// the proxy answered "not there yet" (`AbstractEntityAIBasic.java:904-907`).
pub const DELAY_RECHECK: i32 = 10;

/// One call's three arguments: what to walk to, how close is close enough, and
/// whether the body may be moved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Demand {
    /// The block to reach — `BlockPos stand` at the call sites.
    pub target: Pos,
    /// The tolerance `isLivingAtSite` is asked with (`EntityUtils.java:288`).
    pub range: i32,
    /// `onMove`: when false Java only *asks* whether the body is there and moves
    /// nothing (`:212-215`).
    pub on_move: bool,
}

impl Demand {
    /// `walkToBlock(target, range)` (`:71-74`): the short form is `onMove = true`.
    pub const fn moving(target: Pos, range: i32) -> Demand {
        Demand {
            target,
            range,
            on_move: true,
        }
    }

    /// `walkToBlock(target, range, false)`: a question, not a walk (`:212-215`).
    pub const fn standing(target: Pos, range: i32) -> Demand {
        Demand {
            target,
            range,
            on_move: false,
        }
    }

    /// What a citizen's AI asks for: `walkWithProxy(stand)`, range
    /// [`DEFAULT_RANGE_FOR_DELAY`], moving (`:887-891`).
    pub const fn for_a_citizen(target: Pos) -> Demand {
        Demand::moving(target, DEFAULT_RANGE_FOR_DELAY)
    }
}

/// Everything one call needs, gathered by the caller: the body, the demand, the
/// world the teleport scans, and the colony the points come from.
pub struct Scene<'a, W: SpawnWorld + ?Sized> {
    /// Where the body is and what it may do (`AbstractWalkToProxy.java:92`).
    pub body: Body,
    /// The target and the tolerance.
    pub demand: Demand,
    /// The world `getSpawnPoint` scans (`EntityUtils.java:175-192`).
    pub world: &'a W,
    /// The colony `getWayPoints` reads (`EntityCitizenWalkToProxy.java:48-56`).
    pub colony: ColonyFacts<'a>,
}

impl<'a, W: SpawnWorld + ?Sized> Scene<'a, W> {
    /// A scene with no colony to read: the body walks straight, which is Java's
    /// answer with an empty way point set (`AbstractWalkToProxy.java:306`).
    pub fn bare(body: Body, demand: Demand, world: &'a W) -> Scene<'a, W> {
        Scene {
            body,
            demand,
            world,
            colony: ColonyFacts {
                colony: None,
                inside: false,
                loaded: true,
            },
        }
    }
}

/// Why the body did not move this tick, when it did not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waiting {
    /// Within `PROXY_RANGE = 3` of the proxy: Java moves nothing and the next
    /// call takes the next hop (`AbstractWalkToProxy.java:122`,
    /// `25 > 9`).
    AtTheProxy,
    /// `onMove == false`: Java only answered the question (`:214`).
    OffTheMove,
    /// The body is not one the port moves (`EntityUtils.java:246-250`).
    NotOurs,
    /// `EntityUtils.isLivingAtSiteWithMove` answered `false` without moving
    /// anything (`:288`). **The two proxy overrides rewrite that answer into a
    /// walk** (`:175-180`), so a step only says this if a caller reached the bare
    /// rule on its own — which is exactly what a future gate that refuses every
    /// move would look like.
    Unwalked,
}

impl Waiting {
    /// The name this answer is written under.
    pub const fn name(self) -> &'static str {
        match self {
            Waiting::AtTheProxy => "at the proxy",
            Waiting::OffTheMove => "off the move",
            Waiting::NotOurs => "not ours to move",
            Waiting::Unwalked => "not walked",
        }
    }

    /// The Java line it comes from.
    pub const fn source(self) -> &'static str {
        match self {
            Waiting::AtTheProxy => "AbstractWalkToProxy.java:122-131",
            Waiting::OffTheMove => "AbstractWalkToProxy.java:212-215",
            Waiting::NotOurs => "EntityUtils.java:246-250",
            Waiting::Unwalked => "EntityUtils.java:288",
        }
    }
}

/// What the proxy refused, by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The target is `(0, 0, 0)`: Java's "no target" (`EntityUtils.java:265-268`),
    /// refused here at the entrance instead of after the chain.
    Origin,
}

impl Refused {
    /// The name this refusal is written under.
    pub const fn name(self) -> &'static str {
        match self {
            Refused::Origin => "origin",
        }
    }

    /// The Java line it comes from.
    pub const fn source(self) -> &'static str {
        match self {
            Refused::Origin => "EntityUtils.java:265-268",
        }
    }
}

/// What the caller should do this tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// It is there: `walkToBlock` answers `true` (`:201-222`) and the AI works.
    Arrived,
    /// Walk to `to` — Java's `tryMoveLivingToXYZ` (`EntityUtils.java:229-251`),
    /// which is the engine's `mob_move_to` at `speed` with the reach the
    /// navigator is given.
    Walk {
        /// The cell to walk to.
        to: Pos,
        /// The reach of the call: [`super::arrival::MOVE_RANGE`].
        range: i32,
        /// Its speed factor: [`super::arrival::MOVE_SPEED`].
        speed: f64,
    },
    /// Java would move the body, but its navigator has not finished
    /// (`EntityCitizenWalkToProxy.java:295`): nothing starts, and it is not
    /// arrived.
    Busy {
        /// The cell the move was withheld for.
        at: Pos,
    },
    /// Further than `TELEPORT_RANGE`: Java puts the body at `at`
    /// (`EntityUtils.java:270-286`) — and still answers "not arrived", because
    /// this only happens on a hop (`:134-140`).
    Teleport {
        /// Where the body is put.
        at: Pos,
    },
    /// Not arrived, and this tick moved nothing: the caller delays and asks
    /// again.
    NotYet(Waiting),
    /// Refused before anything was built.
    Refused(Refused),
}

impl Step {
    /// Java's boolean, which `AbstractEntityAIBasic.walkWithProxy` reads.
    pub const fn arrived(self) -> bool {
        matches!(self, Step::Arrived)
    }

    /// The cell this step is about, when it is about one.
    pub const fn at(self) -> Option<Pos> {
        match self {
            Step::Walk { to, .. } => Some(to),
            Step::Busy { at } | Step::Teleport { at } => Some(at),
            Step::Arrived | Step::NotYet(_) | Step::Refused(_) => None,
        }
    }
}

/// What a citizen's AI does with the answer (`AbstractEntityAIBasic.java:896-911`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum After {
    /// `walkWithProxy` returns false: the navigator is stopped and the AI works
    /// on its block (`:909-910`).
    Work,
    /// It returns true: the AI delays [`DELAY_RECHECK`] ticks and asks again
    /// (`:904-907`).
    Delay {
        /// The delay it takes, in ticks: [`DELAY_RECHECK`].
        ticks: i32,
    },
}

/// `walkWithProxy`'s answer, from the proxy's.
pub const fn after(step: Step) -> After {
    if step.arrived() {
        After::Work
    } else {
        After::Delay {
            ticks: DELAY_RECHECK,
        }
    }
}

/// One body's proxy: the kind it was built for, and the chain between ticks.
///
/// **The state is Java's.** Java keeps `proxyList`, `currentProxy` and `target`
/// (`AbstractWalkToProxy.java:42`, `:47`, `:52`) in the object, and
/// `AbstractEntityAIBasic` builds one per worker and keeps it (`:900-903`);
/// [`Waypoints`] holds the first two, and [`Proxy`] adds the kind and the target
/// it was built for.
#[derive(Clone, Debug, PartialEq)]
pub struct Proxy {
    kind: Kind,
    chain: Waypoints,
    target: Option<Pos>,
}

impl Proxy {
    /// A proxy for a body of this kind, with no target yet.
    pub fn new(kind: Kind) -> Proxy {
        Proxy {
            kind,
            chain: Waypoints::new(Vec::new(), kind.care_about_y()),
            target: None,
        }
    }

    /// The kind of body this proxy walks.
    pub const fn kind(&self) -> Kind {
        self.kind
    }

    /// The goal the chain was built for, if any.
    pub fn target(&self) -> Option<Pos> {
        self.target
    }

    /// The hop being walked to, if any.
    pub fn current(&self) -> Option<Pos> {
        self.chain.current()
    }

    /// The rest of the chain. Java hands out a copy (`:148-151`); a slice is the
    /// same answer and one allocation fewer.
    pub fn list(&self) -> &[Pos] {
        self.chain.list()
    }

    /// `IWalkToProxy.reset` (`:315-320`): forget the target. Java drops it and
    /// lets the next call notice the change (`:86-90`), which clears the rest;
    /// here the three go together because a chain without its target is not a
    /// state anything can ask about (`waypoint::Waypoints::reset`).
    pub fn reset(&mut self) {
        self.target = None;
        self.chain.reset();
    }

    /// Which specialised chain Java would have taken (`getSpecializedProxy`,
    /// `EntityCitizenWalkToProxy.java:65-88`), **asked rather than walked**:
    /// the miner's chain itself is not ported (`MANQUANT.md` §1).
    ///
    /// This is separate from [`Proxy::walk_to`] on purpose. Java's answer `null`
    /// falls through to the way point chain (`AbstractWalkToProxy.java:237-240`),
    /// so a miner's and a baker's walk are the same call here; what differs is
    /// that the miner's is *wrong* — it walks the colony's points where Java
    /// walks a shaft — and a caller that logs this value can say so instead of
    /// discovering it as a citizen stuck at the top of a mine.
    pub fn specialised(&self, hut: Option<&Hut>) -> Specialisation {
        super::choose::specialised(self.kind, hut)
    }

    /// `walkToBlock(target, range, onMove)` (`:84-141`), as a step.
    pub fn walk_to<W: SpawnWorld + ?Sized>(&mut self, scene: &Scene<'_, W>) -> Step {
        let demand = scene.demand;

        // `EntityUtils.java:265-268`: a target at the origin does not exist.
        if demand.target == ORIGIN {
            self.reset();
            return Step::Refused(Refused::Origin);
        }

        // `:86-90`: a new target throws the chain away — and Java re-reads the
        // points when it builds a new one (`fillProxyList`, `:232-248`), so the
        // port rebuilds from the facts of this call.
        if self.target != Some(demand.target) {
            let points = self.kind.points(scene.colony).or_empty();
            self.chain = Waypoints::new(points.to_vec(), self.kind.care_about_y());
            self.target = Some(demand.target);
        }

        let next = self
            .chain
            .walk_to(scene.body.at, demand.target, demand.range, demand.on_move);

        match next {
            // `:96-109` then `takeTheDirectPath` (`:201-222`).
            //
            // `next.arrived()` is **Java's boolean, not "within range"**: on the
            // move it is the second disjunct of `:209` (the body is at the site),
            // off the move it is `!isLivingAtSite` (`:214`, "it is away from it").
            Next::Direct { .. } => self.direct(scene, next.arrived()),
            // `:134-140`: the hop is reached like any position, but with
            // `PROXY_RANGE` as the tolerance.
            Next::Proxy { at: proxy, .. } => self.hop(scene, proxy),
        }
    }

    /// `takeTheDirectPath` (`:201-222`).
    ///
    /// `arrived` is what `waypoint` already answered, and **its sense changes
    /// with `onMove`** — that is Java's own code, not the port's naming:
    ///
    /// - `onMove`: the chain's answer is the *second* disjunct of `:209-210`
    ///   (`isLivingAtSite(targetY)`), so `true` means "it is there";
    /// - `!onMove`: it is the whole rule of `:214`, `!isLivingAtSite`, so `true`
    ///   means "it is **away** from there" and the body is neither walked nor
    ///   teleported.
    fn direct<W: SpawnWorld + ?Sized>(&mut self, scene: &Scene<'_, W>, arrived: bool) -> Step {
        let demand = scene.demand;

        // `:212-215`: off the move Java answers and moves nothing at all. The
        // boolean was already inverted by `waypoint` (`!isLivingAtSite`), so it
        // is reported as it stands: `Arrived` here means "away from the site".
        if !demand.on_move {
            return if arrived {
                self.forget();
                Step::Arrived
            } else {
                Step::NotYet(Waiting::OffTheMove)
            };
        }

        // `:209-210`: `isLivingAtSiteWithMove(…, range) || isLivingAtSite(…,
        // targetY, …, range)`. The first disjunct is the one that can move the
        // body; the second is the chain's answer.
        match move_to(
            &scene.body,
            demand.target,
            demand.range,
            self.kind.gate(),
            scene.world,
        ) {
            Arrival::There => {
                self.forget();
                Step::Arrived
            }
            // Unreachable through the proxy — the direct path is taken within
            // twenty blocks (`:22`) and `TELEPORT_RANGE` is 512 — but the bare
            // rule says "arrived", so say it rather than pretend otherwise.
            Arrival::Teleport { at } => {
                self.forget();
                Step::Teleport { at }
            }
            Arrival::Walk { to, range, speed } => {
                if arrived {
                    // A general entity's chain measures in 2D and this rule in
                    // 3D, so it can decide to walk a body the chain already
                    // called there. Java does move it and then answers arrived,
                    // and the caller stops the navigator on the same tick
                    // (`AbstractEntityAIBasic.java:909`); the port keeps the
                    // answer and drops the move that would be stopped.
                    self.forget();
                    Step::Arrived
                } else {
                    Step::Walk { to, range, speed }
                }
            }
            Arrival::Busy { at } => Step::Busy { at },
            Arrival::LeftAlone { .. } => Step::NotYet(Waiting::NotOurs),
            Arrival::NotThere => Step::NotYet(Waiting::Unwalked),
            Arrival::Nowhere => Step::Refused(Refused::Origin),
        }
    }

    /// `:134-140`, the hop: `isLivingAtSiteWithMove(entity, proxy, PROXY_RANGE)`.
    fn hop<W: SpawnWorld + ?Sized>(&mut self, scene: &Scene<'_, W>, proxy: Pos) -> Step {
        // Standing at the hop: Java's test answers true and it moves nothing;
        // the next call takes the next hop (`:122-131`).
        if within(scene.body.at, proxy, PROXY_RANGE) {
            return Step::NotYet(Waiting::AtTheProxy);
        }

        match move_to(
            &scene.body,
            proxy,
            PROXY_RANGE,
            self.kind.gate(),
            scene.world,
        ) {
            Arrival::Walk { to, range, speed } => Step::Walk { to, range, speed },
            Arrival::Busy { at } => Step::Busy { at },
            Arrival::Teleport { at } => Step::Teleport { at },
            Arrival::LeftAlone { .. } => Step::NotYet(Waiting::NotOurs),
            // Both are impossible through the guard above, and neither is worth
            // a panic: they mean "the body was already there", which is exactly
            // this answer.
            Arrival::There | Arrival::NotThere => Step::NotYet(Waiting::AtTheProxy),
            Arrival::Nowhere => Step::Refused(Refused::Origin),
        }
    }

    /// `:217-220`: a direct path that arrived clears the target.
    fn forget(&mut self) {
        self.target = None;
        self.chain.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pathfinding::at;
    use crate::pathfinding_proxy::fake::Floor;
    use crate::pathfinding_proxy::{Colony, Hut, Job, Work};

    fn citizen(target: Pos, range: i32) -> Demand {
        Demand::moving(target, range)
    }

    #[test]
    fn a_target_within_twenty_blocks_is_walked_straight_at() {
        let world = Floor::everywhere();
        let mut proxy = Proxy::new(Kind::Citizen);
        let scene = Scene::bare(Body::here(at(0, 0, 0)), citizen(at(0, 0, 10), 4), &world);
        assert_eq!(
            proxy.walk_to(&scene),
            Step::Walk {
                to: at(0, 0, 10),
                range: 4,
                speed: 1.0
            },
            "ten blocks is inside MIN_RANGE_FOR_DIRECT_PATH = 400 (:22), so the \
             body is walked at the target itself"
        );
    }

    #[test]
    fn a_body_within_the_range_has_arrived_and_the_target_is_forgotten() {
        let world = Floor::everywhere();
        let mut proxy = Proxy::new(Kind::Citizen);
        let scene = Scene::bare(Body::here(at(0, 0, 0)), citizen(at(0, 0, 3), 4), &world);
        assert_eq!(proxy.walk_to(&scene), Step::Arrived);
        assert_eq!(proxy.target(), None, ":217-220 sets target = null");
        assert_eq!(after(Step::Arrived), After::Work);
    }

    #[test]
    fn a_far_target_walks_the_first_hop_of_the_colony_chain() {
        let world = Floor::everywhere();
        let points = [at(15, 0, 0)];
        let colony = Colony { way_points: &points };
        let mut proxy = Proxy::new(Kind::Citizen);
        let scene = Scene {
            body: Body::here(at(0, 0, 0)),
            demand: citizen(at(40, 0, 0), 4),
            world: &world,
            colony: ColonyFacts::inside(&colony),
        };
        assert_eq!(
            proxy.walk_to(&scene),
            Step::Walk {
                to: at(15, 0, 0),
                range: 4,
                speed: 1.0
            },
            "the hop is a walk, and the reach it is given is MOVE_RANGE"
        );
        assert_eq!(proxy.current(), Some(at(15, 0, 0)));
        assert_eq!(after(proxy.walk_to(&scene)), After::Delay { ticks: 10 });
    }

    #[test]
    fn a_hundred_block_target_with_no_way_point_is_walked_at_itself() {
        // `getProxy` answers the target when nothing qualifies (`:306`), and
        // Java calls that a *proxy* (`:134`), not a direct path — which is why
        // the answer here is a walk with the proxy's tolerance.
        let world = Floor::everywhere();
        let mut proxy = Proxy::new(Kind::Citizen);
        let scene = Scene::bare(Body::here(at(0, 0, 0)), citizen(at(0, 0, 40), 4), &world);
        assert_eq!(
            proxy.walk_to(&scene),
            Step::Walk {
                to: at(0, 0, 40),
                range: 4,
                speed: 1.0
            }
        );
    }

    #[test]
    fn a_body_beyond_the_teleport_range_is_moved_not_walked() {
        let world = Floor::everywhere();
        let mut proxy = Proxy::new(Kind::Citizen);
        let scene = Scene::bare(Body::here(at(0, 0, 0)), citizen(at(0, 0, 900), 4), &world);
        assert_eq!(
            proxy.walk_to(&scene),
            Step::Teleport { at: at(0, 0, 900) },
            "810 000 is past 512², and only the hop can reach this branch"
        );
        assert!(!proxy.walk_to(&scene).arrived(), "`!onMove` whatever happened (:134)");
    }

    #[test]
    fn the_chain_advances_hop_by_hop_and_arrives_at_last() {
        let world = Floor::everywhere();
        let points = [at(15, 0, 0), at(30, 0, 0)];
        let colony = Colony { way_points: &points };
        let mut proxy = Proxy::new(Kind::Citizen);
        let mut scene = Scene {
            body: Body::here(at(0, 0, 0)),
            demand: citizen(at(40, 0, 0), 4),
            world: &world,
            colony: ColonyFacts::inside(&colony),
        };
        assert_eq!(proxy.walk_to(&scene).at(), Some(at(15, 0, 0)));
        scene.body = Body::here(at(15, 0, 0));
        assert_eq!(proxy.walk_to(&scene).at(), Some(at(30, 0, 0)));
        scene.body = Body::here(at(38, 0, 0));
        assert_eq!(proxy.walk_to(&scene), Step::Arrived, "38 is within 4 of 40");
        assert_eq!(proxy.target(), None);
        assert!(proxy.list().is_empty());
    }

    #[test]
    fn a_new_target_rebuilds_the_chain_from_the_current_points() {
        let world = Floor::everywhere();
        let mut proxy = Proxy::new(Kind::Citizen);
        // Both colonies are declared before the scene: its facts borrow them for
        // as long as it lives, so a colony made later could not be put in it.
        let first = [at(15, 0, 0)];
        let empty: [Pos; 0] = [];
        let with_a_point = Colony { way_points: &first };
        let without = Colony {
            way_points: &empty,
        };
        let mut scene = Scene {
            body: Body::here(at(0, 0, 0)),
            demand: citizen(at(40, 0, 0), 4),
            world: &world,
            colony: ColonyFacts::inside(&with_a_point),
        };
        assert_eq!(proxy.walk_to(&scene).at(), Some(at(15, 0, 0)));

        // The way point is gone and the target is new: `:86-90` resets, and the
        // port re-reads the points instead of keeping the old chain.
        scene.colony = ColonyFacts::inside(&without);
        scene.demand = citizen(at(0, 0, 42), 4);
        assert_eq!(
            proxy.walk_to(&scene).at(),
            Some(at(0, 0, 42)),
            "the chain over no points answers the target (:306)"
        );
    }

    #[test]
    fn the_same_target_keeps_the_chain_even_when_a_point_appears() {
        // `:86-90` only resets on a *new* target, and `fillProxyList` only runs
        // while `currentProxy` is null (`:111-114`), so a way point added mid-walk
        // is not picked up — that is Java's answer and the port keeps it.
        let world = Floor::everywhere();
        let mut proxy = Proxy::new(Kind::Citizen);
        let points = [at(15, 0, 0)];
        let colony = Colony { way_points: &points };
        let mut scene = Scene::bare(Body::here(at(0, 0, 0)), citizen(at(0, 0, 40), 4), &world);
        assert_eq!(proxy.walk_to(&scene).at(), Some(at(0, 0, 40)));

        scene.colony = ColonyFacts::inside(&colony);
        assert_eq!(
            proxy.walk_to(&scene).at(),
            Some(at(0, 0, 40)),
            "the target did not change, so the chain stands"
        );
    }

    #[test]
    fn off_the_move_arrived_means_the_body_is_away_from_the_site() {
        // `:214`: `arrived = !EntityUtils.isLivingAtSite(entity, x, y, z, range)`.
        // Off the move Java inverts the test — "arrived" is "it is *not* there" —
        // and moves nothing at all (`:212-215`).
        let world = Floor::everywhere();
        let mut proxy = Proxy::new(Kind::Citizen);
        let away = Scene::bare(
            Body::here(at(0, 0, 0)),
            Demand::standing(at(0, 0, 10), 4),
            &world,
        );
        assert_eq!(
            proxy.walk_to(&away),
            Step::Arrived,
            "100 is not under 16, so `isLivingAtSite` is false and Java's \
             `!isLivingAtSite` is true (:214)"
        );

        // And the branch that says "not yet" is the opposite one: a body the
        // range does cover. Both are reachable, which is why the order in
        // `Proxy::direct` puts `on_move` first and never reaches `move_to` at all.
        let there = Scene::bare(
            Body::here(at(0, 0, 0)),
            Demand::standing(at(0, 0, 10), 40),
            &world,
        );
        assert_eq!(
            proxy.walk_to(&there),
            Step::NotYet(Waiting::OffTheMove),
            "100 < 1 600, so the body IS at the site and `!isLivingAtSite` is \
             false: nothing is walked or teleported (:212-215)"
        );
        assert_eq!(Waiting::OffTheMove.source(), "AbstractWalkToProxy.java:212-215");
    }

    #[test]
    fn off_the_move_a_far_target_still_walks_its_hop() {
        // `onMove` is only read by `takeTheDirectPath` (`:212-215`); the hop
        // branch (`:134-140`) never looks at it, so asking "is the body at a
        // cell forty blocks away" still moves it to the first hop. Java's
        // asymmetry, kept.
        let world = Floor::everywhere();
        let mut proxy = Proxy::new(Kind::Citizen);
        let scene = Scene::bare(
            Body::here(at(0, 0, 0)),
            Demand::standing(at(0, 0, 40), 4),
            &world,
        );
        assert_eq!(
            proxy.walk_to(&scene),
            Step::Walk {
                to: at(0, 0, 40),
                range: 4,
                speed: 1.0
            }
        );
    }

    #[test]
    fn a_citizen_whose_navigator_is_busy_is_not_sent_anywhere() {
        let world = Floor::everywhere();
        let mut proxy = Proxy::new(Kind::Citizen);
        let busy = Body {
            navigation_done: false,
            ..Body::here(at(0, 0, 0))
        };
        let scene = Scene::bare(busy, citizen(at(0, 0, 10), 4), &world);
        assert_eq!(
            proxy.walk_to(&scene),
            Step::Busy { at: at(0, 0, 10) },
            "EntityCitizenWalkToProxy.java:295"
        );
        // The same body with a general proxy is walked: its gate is Always.
        let mut general = Proxy::new(Kind::General);
        assert_eq!(
            general.walk_to(&scene).at(),
            Some(at(0, 0, 10)),
            "GeneralEntityWalkToProxy keeps the parent's unconditional move"
        );
    }

    #[test]
    fn a_target_at_the_origin_is_refused_by_name() {
        let world = Floor::everywhere();
        let mut proxy = Proxy::new(Kind::Citizen);
        let scene = Scene::bare(Body::here(at(5, 64, 5)), citizen(ORIGIN, 4), &world);
        assert_eq!(
            proxy.walk_to(&scene),
            Step::Refused(Refused::Origin),
            "EntityUtils.java:265-268 refuses it after building the chain; the port \
             refuses it before"
        );
        assert_eq!(Refused::Origin.name(), "origin");
        assert_eq!(Refused::Origin.source(), "EntityUtils.java:265-268");
        assert_eq!(proxy.target(), None, "and nothing is remembered");
    }

    #[test]
    fn a_proxy_with_no_colony_walks_straight_and_says_nothing() {
        let world = Floor::everywhere();
        let mut proxy = Proxy::new(Kind::Citizen);
        let scene = Scene::bare(Body::here(at(0, 0, 0)), citizen(at(0, 0, 40), 4), &world);
        assert!(scene.colony.colony.is_none());
        assert_eq!(proxy.walk_to(&scene).at(), Some(at(0, 0, 40)));
    }

    #[test]
    fn the_ai_works_when_it_arrived_and_delays_when_it_did_not() {
        assert_eq!(after(Step::Arrived), After::Work);
        assert_eq!(
            after(Step::NotYet(Waiting::AtTheProxy)),
            After::Delay { ticks: DELAY_RECHECK },
            "AbstractEntityAIBasic.java:904-907"
        );
        assert_eq!(
            after(Step::Busy { at: at(0, 0, 0) }),
            After::Delay { ticks: 10 }
        );
        assert_eq!(DELAY_RECHECK, 10, "CitizenConstants.java:156");
        assert_eq!(DEFAULT_RANGE_FOR_DELAY, 4, "CitizenConstants.java:161");
        assert_eq!(Demand::for_a_citizen(at(1, 2, 3)).range, 4);
    }

    #[test]
    fn a_miners_hut_is_named_but_the_chain_stays_the_colonys() {
        let proxy = Proxy::new(Kind::Citizen);
        let hut = Hut {
            job: Job::Miner,
            work: Work::Miner,
            at: at(4, 60, 4),
            patrols_a_mine: false,
            mine: None,
        };
        assert_eq!(
            proxy.specialised(Some(&hut)),
            Specialisation::Miner {
                hut: at(4, 60, 4)
            },
            "the decision is ported, the shaft chain is not (MANQUANT.md §1)"
        );
        assert_eq!(proxy.kind(), Kind::Citizen);
        assert_eq!(proxy.specialised(None), Specialisation::None);
    }
}
