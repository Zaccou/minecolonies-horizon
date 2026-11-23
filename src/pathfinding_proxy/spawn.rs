//! Where a teleported body is put: `BlockPosUtil.findAround`
//! (`BlockPosUtil.java:1035-1120`) as `EntityUtils.getSpawnPoint` uses it
//! (`EntityUtils.java:175-192`).
//!
//! **Why this is here and not in `pathfinding`.** It is the *destination* of the
//! one branch of the proxy that does not walk — a body past `TELEPORT_RANGE` is
//! moved to the first standable spot the scan finds (`EntityUtils.java:272-277`)
//! — so the order of the scan is part of what the proxy decides, not part of how
//! a route is found.
//!
//! **The order is Java's, quirks included.** The start, then its four horizontal
//! neighbours in `Direction.Plane.HORIZONTAL` order, then a ring per height
//! starting at the body's own height and alternating up, down, up, down
//! (`:1060-1113`). Each ring starts at the *north-west* corner offset by `steps`
//! and walks `steps + 1` cells per side — one cell past the corner, so
//! consecutive rings overlap and the +x/+z edge is revisited (`:1069-1110`).
//! That overlap is Java's and is kept: a scan that skipped it would answer a
//! different cell for the same world.
//!
//! **What the world answers.** One question: may a body stand at this cell. In
//! Java that is `checkValidSpawn(w, p, 2)` (`EntityUtils.java:203-216`) —
//! **two** cells of free space above, and a floor that is `WALKABLE` either
//! directly below or two below — plus, for `getSpawnPoint` only, at least one
//! horizontal neighbour that also qualifies (`:178-191`). None of that is
//! re-implemented here: the caller answers
//! [`SpawnWorld::is_valid_spawn`] with the block reads it has
//! (`level_block_state`, `host/levels.rs:330`) and the surface rules of
//! `entity_pathfinding::classify`.

use crate::pathfinding::{HORIZONTAL, Pos, offset};

/// `SCAN_RADIUS = 5` (`EntityUtils.java:48`): both the vertical and the
/// horizontal radius of `getSpawnPoint`, so seven rings at five cells each.
pub const SCAN_RADIUS: i32 = 5;

/// The world, as the spawn scan reads it.
pub trait SpawnWorld {
    /// `checkValidSpawn(world, pos, 2)` (`EntityUtils.java:203-216`): two cells
    /// of headroom that are neither liquid nor solid (unless the block is tagged
    /// `minecolonies:valid_spawn`), and a walkable floor at `pos` or `pos`
    /// two down.
    fn is_valid_spawn(&self, pos: Pos) -> bool;

    /// `WorldUtil.isInWorldHeight(y, world)` (`WorldUtil.java:368-372`), asked
    /// with the ring's own height: **strictly** inside the bounds, `minY < y <
    /// maxY`. When a ring falls outside, the scan stops and Java answers null
    /// rather than looking further (`BlockPosUtil.java:1118-1121`).
    fn in_height(&self, y: i32) -> bool;
}

/// `EntityUtils.getSpawnPoint(world, nearPoint)` (`:175-192`): the first cell
/// around `start` that a body could stand in **and** could step out of, in
/// [`find_around`]'s order.
///
/// **`None` is an ordinary answer**, not a defect: `isLivingAtSiteWithMove` then
/// puts the body on the target itself (`EntityUtils.java:274-277`).
pub fn spawn_near<S: SpawnWorld + ?Sized>(start: Pos, world: &S) -> Option<Pos> {
    find_around(start, SCAN_RADIUS, SCAN_RADIUS, world)
}

/// `BlockPosUtil.findAround(world, start, verticalRange, horizontalRange,
/// predicate)` (`:1035-1120`), with `getSpawnPoint`'s predicate (`:177-191`).
///
/// The predicate is `is_valid_spawn(p) && any neighbour of p is a valid spawn`:
/// Java's own comment says the neighbour is there "to decrease stuck chance",
/// which is why a lone standable cell in a wall is not a spawn point.
pub fn find_around<S: SpawnWorld + ?Sized>(
    start: Pos,
    vertical_range: i32,
    horizontal_range: i32,
    world: &S,
) -> Option<Pos> {
    // `:1042-1045`: no scan at all when both ranges are under one.
    if horizontal_range < 1 && vertical_range < 1 {
        return None;
    }

    let fits = |pos: Pos| {
        world.is_valid_spawn(pos)
            && HORIZONTAL
                .iter()
                .any(|step| world.is_valid_spawn(offset(pos, *step)))
    };

    // `:1047-1050`: the start itself.
    if fits(start) {
        return Some(start);
    }
    // `:1052-1058`: its four horizontal neighbours, in plane order.
    for step in HORIZONTAL {
        let pos = offset(start, step);
        if fits(pos) {
            return Some(pos);
        }
    }

    // `:1060-1113`: one ring per height, the height walking 0, +1, -1, +2, -2…
    let mut y = 0;
    let mut y_step = 1;
    for _ in 0..vertical_range + 2 {
        for steps in 1..=horizontal_range {
            // `:1069`: the north-west corner of the ring at this height.
            let mut cell = [start[0] - steps, start[1] + y, start[2] - steps];
            // `:1072-1079` +x, `:1084-1091` +z, `:1096-1103` -x, `:1108-1115` -z,
            // each `steps + 1` cells: Java's corner is one short, and the +x/+z
            // cell is therefore visited by two rings.
            for _ in 0..=steps {
                cell[0] += 1;
                if fits(cell) {
                    return Some(cell);
                }
            }
            for _ in 0..=steps {
                cell[2] += 1;
                if fits(cell) {
                    return Some(cell);
                }
            }
            for _ in 0..=steps {
                cell[0] -= 1;
                if fits(cell) {
                    return Some(cell);
                }
            }
            for _ in 0..=steps {
                cell[2] -= 1;
                if fits(cell) {
                    return Some(cell);
                }
            }
        }

        // `:1114-1117`: up, then further up twice as far, then down twice as
        // far, and so on — 0, +1, -1, +2, -2, +3, -3 over seven rings.
        y += y_step;
        y_step = if y_step > 0 { y_step + 1 } else { y_step - 1 };
        y_step *= -1;

        // `:1118-1121`: off the bottom or the top, Java gives up.
        if !world.in_height(start[1] + y) {
            return None;
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pathfinding::at;
    use crate::pathfinding_proxy::fake::Floor;

    #[test]
    fn the_start_itself_is_taken_when_a_body_fits_there() {
        let world = Floor::everywhere();
        assert_eq!(spawn_near(at(10, 70, 10), &world), Some(at(10, 70, 10)), ":1047-1050");
    }

    #[test]
    fn the_neighbour_rule_matters_not_only_the_cell() {
        // Only one cell in the world is standable, so the cell fits but none of
        // its neighbours does: `getSpawnPoint` refuses it (`:180-191`).
        let world = Floor::only(&[at(10, 70, 10)]);
        assert_eq!(
            spawn_near(at(10, 70, 10), &world),
            None,
            "a lone cell in a wall is not a spawn point"
        );
        let pair = Floor::only(&[at(10, 70, 10), at(11, 70, 10)]);
        assert_eq!(spawn_near(at(10, 70, 10), &pair), Some(at(10, 70, 10)));
    }

    #[test]
    fn the_four_neighbours_are_scanned_in_plane_order() {
        // Two standable pairs, north and south of the start: Java's plane order
        // is north, east, south, west, so the north pair answers first
        // (`:1052-1058`).
        let world = Floor::only(&[
            at(0, 70, -1),
            at(0, 70, -2),
            at(0, 70, 1),
            at(0, 70, 2),
        ]);
        assert_eq!(spawn_near(at(0, 70, 0), &world), Some(at(0, 70, -1)));
        let world = Floor::only(&[at(0, 70, 1), at(0, 70, 2)]);
        assert_eq!(spawn_near(at(0, 70, 0), &world), Some(at(0, 70, 1)));
    }

    #[test]
    fn the_heights_walk_zero_then_up_then_down() {
        // Three pairs at three heights, none of them at the body's own: the
        // ring at +1 answers before the one at -1, which answers before -3
        // (`:1114-1117`).
        let up = Floor::only(&[at(1, 71, 0), at(2, 71, 0)]);
        assert_eq!(spawn_near(at(0, 70, 0), &up), Some(at(1, 71, 0)));
        let down = Floor::only(&[at(1, 69, 0), at(2, 69, 0)]);
        assert_eq!(spawn_near(at(0, 70, 0), &down), Some(at(1, 69, 0)));
        let deeper = Floor::only(&[at(1, 67, 0), at(2, 67, 0)]);
        assert_eq!(spawn_near(at(0, 70, 0), &deeper), Some(at(1, 67, 0)));
    }

    #[test]
    fn a_ring_walks_one_cell_past_its_corner() {
        // `:1072-1110`: each side is `steps + 1` cells from the north-west
        // corner, so a ring of two reaches x = +1 and z = +1 — the overlap that
        // makes (+1, 0) and (0, +1) reachable before the corner (+2, +2). The
        // pair at (+1, +1) is scanned by steps = 1 already, not by steps = 2.
        let world = Floor::only(&[at(1, 70, 1), at(2, 70, 1)]);
        assert_eq!(
            spawn_near(at(0, 70, 0), &world),
            Some(at(1, 70, 1)),
            "steps = 1 covers a 3x3 square from (-1,-1) to (+1,+1)"
        );
    }

    #[test]
    fn a_scan_that_leaves_the_world_stops() {
        // Start at 70 in a world that spans 69..=71: the ring at +1 is inside,
        // the next height (72) is not, and Java answers null there
        // (`BlockPosUtil.java:1118-1121`) instead of scanning the ring below.
        let mut world = Floor::only(&[at(0, 68, 0), at(-1, 68, 0)]);
        world.heights = (68, 72);
        assert_eq!(
            spawn_near(at(0, 70, 0), &world),
            None,
            "y = 68 is never looked at: the scan stopped when +2 left the world"
        );
        // With room above, the same pair is found by the ring at -2.
        let mut roomy = Floor::only(&[at(0, 68, 0), at(-1, 68, 0)]);
        roomy.heights = (-64, 320);
        assert_eq!(
            spawn_near(at(0, 70, 0), &roomy),
            Some(at(-1, 68, 0)),
            "the ring reaches (-1, 68, 0) in its -z side before (0, 68, 0) is \
             looked at again, and both fit"
        );
    }

    #[test]
    fn a_zero_radius_scan_answers_nothing() {
        let world = Floor::everywhere();
        assert_eq!(find_around(at(0, 70, 0), 0, 0, &world), None, ":1042-1045");
    }
}
