//! Following a path: which node the body is walking to, when it has reached it,
//! and how high to aim.
//!
//! `followThePath` (`MinecoloniesAdvancedPathNavigate.java:1013-1107`) is fifty
//! lines of vanilla-shaped arithmetic with three rules that actually matter:
//!
//! | Rule | Java |
//! | --- | --- |
//! | a node counts as reached within 0.5, less 0.1 per tenth of a block of height | `:1051`, `:1063-1065` |
//! | four nodes are looked at per tick, "in case we're too fast" | `:1055` |
//! | a body that fell two blocks behind walks back to the nearest node it is within one of | `:1093-1106` |
//!
//! **The height slack is the subtlety.** The horizontal window is
//! `maxDistanceToWaypoint - |y - nodeY| * 0.1`, so a step that also climbs is
//! reached earlier horizontally — and past five blocks of height difference the
//! window goes negative and no node matches at all, which is Java's arithmetic
//! and stays here unchanged.
//!
//! **What this file does not do.** The ladder hold and the vehicle discard that
//! `followThePath` interleaves (`:1030-1049`) are ladder rules and live in
//! [`super::ladder`], which a caller runs first: Java's own order is
//! "stop on a ladder, else follow". The `Path.isDone()` → `onPathFinish`
//! branch (`:1073-1077`) is [`Step::Arrived`].

use crate::pathfinding::{Node, Path, Pos};

/// How close counts as standing on a node: `maxDistanceToWaypoint = 0.5F`
/// (`:1051`).
pub const MAX_WAYPOINT_DISTANCE: f64 = 0.5;

/// How much a climb tightens that window, per block of height: the `* 0.1` of
/// `:1063-1064`.
pub const WAYPOINT_Y_PENALTY: f64 = 0.1;

/// The tallest step that still counts as reaching a node: `|y - nextY| <= 1.0`
/// (`:1065`).
pub const WAYPOINT_MAX_Y: f64 = 1.0;

/// How many nodes one tick looks at: `getNextNodeIndex() + 4` (`:1055`).
pub const LOOK_AHEAD: usize = 4;

/// How far behind a body must be, on both the node behind and the node ahead,
/// before Java looks for a node to walk back to: `>= 2.0` (`:1093`).
pub const FALL_BEHIND: f64 = 2.0;

/// How close a node must be to be that one: `<= 1.0` (`:1099`).
pub const REGAIN_DISTANCE: f64 = 1.0;

/// The height difference under which a body has arrived at a ladder's bottom
/// step: `MIN_Y_DISTANCE = 0.001` (`:56`, read at `:1036`).
pub const MIN_Y_DISTANCE: f64 = 0.001;

/// The body, as the follow rules read it: its exact position and its width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    /// `mob.getX()`, `getY()`, `getZ()` — the *exact* position, not the block.
    pub at: [f64; 3],
    /// `mob.getBbWidth()` (`:1059`): it moves the aimed point to the block's
    /// centre, so a wide body aims further from the corner.
    pub width: f32,
}

impl Body {
    /// A body standing in the middle of a block.
    pub fn standing(pos: Pos, width: f32) -> Body {
        Body {
            at: [
                f64::from(pos[0]) + 0.5,
                f64::from(pos[1]),
                f64::from(pos[2]) + 0.5,
            ],
            width,
        }
    }
}

/// Where a body aims when it walks towards a node: the node's corner moved
/// towards its centre by half of `getBbWidth() + 1`, floored — Java's
/// `(int)(getBbWidth() + 1.0F) * 0.5` (`:1059-1061`).
///
/// A 0.6-wide citizen aims at `corner + 0.5` and so at the block's middle; a
/// two-block-wide body aims a whole block further, at the corner past it.
pub fn centre(node: &Node, width: f32) -> [f64; 3] {
    let shift = f64::from((width + 1.0) as i32) * 0.5;
    [
        f64::from(node.at[0]) + shift,
        f64::from(node.at[1]),
        f64::from(node.at[2]) + shift,
    ]
}

/// Whether a body standing at `at` has reached the node it walks towards
/// (`:1063-1065`), with Java's height-tightened window.
pub fn reached(body: &Body, node: &Node) -> bool {
    let aim = centre(node, body.width);
    let dy = (body.at[1] - aim[1]).abs();
    let slack = MAX_WAYPOINT_DISTANCE - dy * WAYPOINT_Y_PENALTY;
    (body.at[0] - aim[0]).abs() < slack
        && (body.at[2] - aim[2]).abs() < slack
        && dy <= WAYPOINT_MAX_Y
}

/// What one tick of following decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The body went ahead; `to` is the node it now walks towards
    /// (`:1067-1070`).
    Advanced { to: usize },
    /// The next-node index reached the node count: the path is finished
    /// (`:1073-1077`, `onPathFinish`).
    Arrived,
    /// The body fell behind and walks back to this node (`:1093-1106`).
    Regain { index: usize },
    /// Keep walking towards the current node.
    Steady,
}

/// The next-node index, and where the body is relative to it — Java's `path`
/// index plus its three node references (`:136-138`, `:1322-1354`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Follower {
    index: usize,
}

impl Default for Follower {
    /// A follower at the start of a path (`nextNodeIndex = 0`).
    fn default() -> Follower {
        Follower { index: 0 }
    }
}

impl Follower {
    /// A follower at the first node.
    pub const fn new() -> Follower {
        Follower { index: 0 }
    }

    /// A follower already at `index` — what a paused-then-resumed walk needs.
    pub const fn at(index: usize) -> Follower {
        Follower { index }
    }

    /// The node the body walks towards (`getNextNodeIndex`).
    pub const fn index(&self) -> usize {
        self.index
    }

    /// `advancePath` (`:1302-1319`): move on one node, and answer whether that
    /// was the last one.
    ///
    /// Java also syncs a debug watcher here (`:1311-1314`); a caller that wants
    /// it reads [`Follower::previous`] before the call, which is the same cell.
    pub fn advance(&mut self, path: &Path) -> bool {
        if self.index < path.len() {
            self.index += 1;
            self.index == path.len()
        } else {
            true
        }
    }

    /// `path.setNextNodeIndex(index); updateNodeReferences()` — the unstuck
    /// handler's skip (`PathingStuckHandler.java:342-343`) and the fall-behind
    /// walk back (`:1101`).
    pub fn jump_to(&mut self, path: &Path, index: usize) {
        self.index = index.min(path.len());
    }

    /// The node behind, `previousNode()` (`:1372-1375`).
    ///
    /// **Java's condition is `currentIndex > 1`, not `> 0`** (`:1332-1339`): at
    /// index 1 the reference stays null even though node 0 exists. Kept, because
    /// `handleLadders` reads it to decide whether a climb *starts* (`:773`).
    pub fn previous(&self, path: &Path) -> Option<Node> {
        if self.index > 1 {
            path.nodes().get(self.index - 1).copied()
        } else {
            None
        }
    }

    /// The node the body walks towards, `currentNode()` (`:1361-1364`).
    pub fn current(&self, path: &Path) -> Option<Node> {
        path.nodes().get(self.index).copied()
    }

    /// The node after it, `nextNode()` (`:1383-1386`).
    pub fn next(&self, path: &Path) -> Option<Node> {
        path.nodes().get(self.index + 1).copied()
    }

    /// One tick of `followThePath` (`:1051-1106`), minus the ladder and vehicle
    /// branches [`super::ladder`] owns.
    pub fn step(&mut self, body: &Body, path: &Path) -> Step {
        let len = path.len();
        let started_at = self.index;

        // `:1055-1071`: the four-node sweep. Java re-evaluates the bound on
        // every pass, and `advancePath` inside the body moves the index, so the
        // bound grows with it — a body somehow standing on four consecutive
        // node centres would advance four nodes in one tick.
        let mut went_ahead = false;
        let mut probe = self.index;
        loop {
            let bound = len.min(self.index + LOOK_AHEAD);
            if probe >= bound {
                break;
            }
            let Some(node) = path.nodes().get(probe) else {
                break;
            };
            if reached(body, node) {
                self.index = probe + 1;
                went_ahead = true;
            }
            probe += 1;
        }

        // `:1073-1077`: the index reached the node count.
        if self.index >= len {
            return Step::Arrived;
        }
        if went_ahead {
            return Step::Advanced { to: self.index };
        }
        // `:1084-1087`: too near the start to look behind.
        if started_at >= len || started_at <= 1 {
            return Step::Steady;
        }

        // `:1089-1106`: fell behind both the node behind and the node ahead.
        let behind = centre(&path.nodes()[started_at - 1], body.width);
        let ahead = centre(&path.nodes()[started_at], body.width);
        if gap(body.at, behind) < FALL_BEHIND || gap(body.at, ahead) < FALL_BEHIND {
            return Step::Steady;
        }

        // Java keeps scanning down to node 1 and takes the *lowest* node it is
        // within one of, because it assigns inside the loop (`:1096-1105`).
        let mut regain = None;
        let mut index = started_at - 1;
        while index > 0 {
            let node = centre(&path.nodes()[index], body.width);
            if gap(body.at, node) <= REGAIN_DISTANCE {
                regain = Some(index);
            }
            index -= 1;
        }
        match regain {
            Some(index) => {
                self.index = index;
                Step::Regain { index }
            }
            None => Step::Steady,
        }
    }
}

/// The 3-D distance between a body and a point, `Vec3.distanceTo`.
fn gap(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// What a block is to `getSmartGroundY`, whose three questions are the only
/// ones it asks (`:518-549`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cell {
    /// `state.isAir()` — true for air, and for nothing else.
    pub air: bool,
    /// `FenceGateBlock || DoorBlock || TrapDoorBlock` (`:524`): a block a body
    /// walks *through*, so its shape says nothing about where to aim.
    pub opens: bool,
    /// `ShapeUtil.max(shape, Axis.Y)` (`:532`): the collision shape's height
    /// above the block's own bottom, empty shape included (`0.0`).
    pub shape_top: f32,
}

impl Cell {
    /// Air.
    pub const AIR: Cell = Cell {
        air: true,
        opens: false,
        shape_top: 0.0,
    };
}

/// The world, as the ground rule reads it.
pub trait Ground {
    /// What stands at `pos`.
    fn cell(&self, pos: Pos) -> Cell;
}

/// `getSmartGroundY` (`:518-549`): the height to aim at when walking towards
/// `pos`, whose block coordinate is also the `orgY` the path found.
///
/// **Not vanilla's `WalkNodeProcessor.getGroundY`**, which the Java comment
/// says is broken (`:510`): a block whose shape reaches into the cell above has
/// to be aimed a little higher, and a shape in the body's own cell wins over the
/// one below it.
pub fn smart_ground_y<G: Ground + ?Sized>(pos: Pos, org_y: f64, world: &G) -> f64 {
    let here = world.cell(pos);
    if !here.air {
        if here.opens {
            return org_y;
        }
        if here.shape_top > 0.0 {
            return f64::from(pos[1]) + f64::from(here.shape_top);
        }
    }

    let below = [pos[0], pos[1] - 1, pos[2]];
    let underneath = world.cell(below);
    if !underneath.air && underneath.shape_top > 0.0 {
        return f64::from(below[1]) + f64::from(underneath.shape_top);
    }

    org_y
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pathfinding::{NodeKind, at};
    use std::collections::BTreeMap;

    fn walk(pos: Pos) -> Node {
        Node::new(pos, NodeKind::Walk, 1.0)
    }

    fn straight(len: i32) -> Path {
        Path::new((0..len).map(|x| walk(at(x, 64, 0))).collect())
    }

    fn body(x: f64, y: f64, z: f64) -> Body {
        Body {
            at: [x, y, z],
            width: 0.6,
        }
    }

    #[test]
    fn a_citizen_aims_at_the_middle_of_the_block() {
        let node = walk(at(3, 64, -2));
        assert_eq!(centre(&node, 0.6), [3.5, 64.0, -1.5], ":1059-1061");
        // A two-block-wide body is aimed a whole block further out.
        assert_eq!(centre(&node, 1.0), [4.0, 64.0, -1.0]);
    }

    #[test]
    fn a_body_on_the_node_centre_has_reached_it() {
        let node = walk(at(3, 64, 0));
        assert!(reached(&body(3.5, 64.0, 0.5), &node));
    }

    #[test]
    fn the_window_tightens_as_the_body_climbs() {
        let node = walk(at(0, 65, 0));
        // 0.4 to the side, no height difference: inside 0.5.
        assert!(reached(&body(0.9, 65.0, 0.5), &node));
        // The same 0.4 with one block of height to climb: 0.5 - 0.1 = 0.4, and
        // 0.4 is not *less* than 0.4 (`:1063`).
        assert!(!reached(&body(0.9, 64.0, 0.5), &node));
        // Half a block up: window 0.45, so 0.4 fits.
        assert!(reached(&body(0.9, 64.5, 0.5), &node));
    }

    #[test]
    fn a_step_of_more_than_one_block_is_never_reached() {
        let node = walk(at(0, 66, 0));
        assert!(
            !reached(&body(0.5, 64.0, 0.5), &node),
            "|y - nextY| <= 1.0 (:1065)"
        );
        let one = walk(at(0, 65, 0));
        assert!(reached(&body(0.5, 64.0, 0.5), &one), "exactly one is inside");
    }

    #[test]
    fn walking_onto_the_next_node_advances_the_index() {
        let path = straight(5);
        let mut follower = Follower::new();
        assert_eq!(
            follower.step(&body(0.5, 64.0, 0.5), &path),
            Step::Advanced { to: 1 }
        );
        assert_eq!(follower.index(), 1);
    }

    #[test]
    fn a_body_lands_on_the_last_node_once() {
        let path = straight(3);
        let mut follower = Follower::at(2);
        assert_eq!(
            follower.step(&body(2.5, 64.0, 0.5), &path),
            Step::Arrived,
            "advancing past the last node finishes the path (:1073)"
        );
        assert_eq!(follower.index(), 3);
        assert_eq!(
            follower.step(&body(2.5, 64.0, 0.5), &path),
            Step::Arrived,
            "and a follower past the end stays finished"
        );
    }

    #[test]
    fn four_nodes_ahead_are_looked_at_so_a_fast_body_is_not_left_behind() {
        // The body is already on node 3's cell while the index still says 0.
        let path = straight(10);
        let mut follower = Follower::new();
        let step = follower.step(&body(3.5, 64.0, 0.5), &path);
        assert_eq!(
            step,
            Step::Advanced { to: 4 },
            "the sweep leaps the three nodes it was too fast for (:1055-1070)"
        );
    }

    #[test]
    fn a_fifth_node_is_out_of_the_sweep() {
        let path = straight(10);
        let mut follower = Follower::new();
        assert_eq!(
            follower.step(&body(4.5, 64.0, 0.5), &path),
            Step::Steady,
            "node 4 is index + 4, past the bound (:1055)"
        );
    }

    #[test]
    fn a_body_that_fell_behind_walks_back_to_the_nearest_node() {
        let path = straight(8);
        let mut follower = Follower::at(4);
        // Two and a half blocks behind node 4, next to node 1.
        let step = follower.step(&body(1.5, 64.0, 0.5), &path);
        assert_eq!(
            step,
            Step::Regain { index: 1 },
            "within one of node 1 (:1099), two from node 3 and node 4 (:1093)"
        );
        assert_eq!(follower.index(), 1);
    }

    #[test]
    fn falling_behind_takes_both_distances() {
        let path = straight(8);
        let mut follower = Follower::at(4);
        // Within two blocks of the node behind: not "behind" at all (:1093).
        assert_eq!(
            follower.step(&body(2.6, 64.0, 0.5), &path),
            Step::Steady
        );
        assert_eq!(follower.index(), 4);
    }

    #[test]
    fn a_body_near_the_start_never_walks_back() {
        let path = straight(8);
        let mut follower = Follower::at(1);
        assert_eq!(
            follower.step(&body(6.0, 64.0, 0.5), &path),
            Step::Steady,
            "curNode <= 1 returns before the look-back (:1084-1087)"
        );
        assert_eq!(follower.index(), 1);
    }

    #[test]
    fn the_node_references_have_java_s_empty_previous_at_index_one() {
        let path = straight(5);
        let follower = Follower::at(2);
        assert_eq!(follower.previous(&path), Some(walk(at(1, 64, 0))));
        assert_eq!(follower.current(&path), Some(walk(at(2, 64, 0))));
        assert_eq!(follower.next(&path), Some(walk(at(3, 64, 0))));
        let one = Follower::at(1);
        assert_eq!(
            one.previous(&path),
            None,
            "currentIndex > 1 is Java's test, not > 0 (:1332)"
        );
        assert_eq!(Follower::at(4).next(&path), None, "there is no node 5");
    }

    #[test]
    fn advancing_answers_whether_the_path_is_over() {
        let path = straight(2);
        let mut follower = Follower::new();
        assert!(!follower.advance(&path), "one node left after the first");
        assert!(follower.advance(&path), "the second is the last");
        assert!(follower.advance(&path), "and past it, always true (:1318)");
        assert_eq!(follower.index(), 2, "but the index does not run away");
    }

    #[test]
    fn a_jump_lands_inside_the_path() {
        let path = straight(4);
        let mut follower = Follower::new();
        follower.jump_to(&path, 99);
        assert_eq!(follower.index(), 4, "clamped to the node count");
        follower.jump_to(&path, 2);
        assert_eq!(follower.index(), 2);
    }

    // ------------------------------------------------------------- ground Y

    struct Map(BTreeMap<Pos, Cell>);

    impl Ground for Map {
        fn cell(&self, pos: Pos) -> Cell {
            self.0.get(&pos).copied().unwrap_or(Cell::AIR)
        }
    }

    fn map(cells: &[(Pos, Cell)]) -> Map {
        Map(cells.iter().copied().collect())
    }

    #[test]
    fn over_air_the_path_s_height_stands() {
        let world = map(&[]);
        assert_eq!(smart_ground_y(at(0, 64, 0), 64.0, &world), 64.0, ":548");
    }

    #[test]
    fn a_shape_in_the_body_s_cell_raises_the_aim() {
        let world = map(&[(
            at(0, 64, 0),
            Cell {
                air: false,
                opens: false,
                shape_top: 0.5,
            },
        )]);
        assert_eq!(
            smart_ground_y(at(0, 64, 0), 64.0, &world),
            64.5,
            "pos.getY() + max(shape, Y) (:532)"
        );
    }

    #[test]
    fn a_carpet_below_the_body_raises_the_aim() {
        let world = map(&[(
            at(0, 63, 0),
            Cell {
                air: false,
                opens: false,
                shape_top: 0.0625,
            },
        )]);
        assert_eq!(
            smart_ground_y(at(0, 64, 0), 64.0, &world),
            63.0625,
            "the cell below is read with its own y (:536-546)"
        );
    }

    #[test]
    fn a_door_or_a_gate_is_walked_through_not_onto() {
        for opens in [
            Cell {
                air: false,
                opens: true,
                shape_top: 1.0,
            },
            Cell {
                air: false,
                opens: true,
                shape_top: 0.0,
            },
        ] {
            let world = map(&[(at(0, 64, 0), opens)]);
            assert_eq!(
                smart_ground_y(at(0, 64, 0), 64.0, &world),
                64.0,
                "a fence gate, a door or a trapdoor answers orgY (:524-527)"
            );
        }
    }

    #[test]
    fn the_cell_above_wins_over_the_one_below() {
        let world = map(&[
            (
                at(0, 64, 0),
                Cell {
                    air: false,
                    opens: false,
                    shape_top: 0.25,
                },
            ),
            (
                at(0, 63, 0),
                Cell {
                    air: false,
                    opens: false,
                    shape_top: 0.5,
                },
            ),
        ]);
        assert_eq!(smart_ground_y(at(0, 64, 0), 64.0, &world), 64.25);
    }

    #[test]
    fn an_empty_shape_below_does_not_lower_the_aim() {
        let world = map(&[(
            at(0, 63, 0),
            Cell {
                air: false,
                opens: false,
                shape_top: 0.0,
            },
        )]);
        assert_eq!(
            smart_ground_y(at(0, 64, 0), 64.0, &world),
            64.0,
            "a sign has a collision box but no height (:530-534 is skipped)"
        );
    }
}
