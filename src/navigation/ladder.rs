//! Ladders: lining up in front of one, climbing it, and getting off at the
//! bottom.
//!
//! `handleLadders` (`MinecoloniesAdvancedPathNavigate.java:744-817`) and
//! `doLadderMovement` (`:824-883`) are the one part of following a path that
//! vanilla cannot do: a ground navigator walks *into* a ladder and stops.
//! MineColonies centres the body on the ladder's cell, aims it at the rung, and
//! drives `yya` to hold it against the ladder while it climbs.
//!
//! **Two ways to be on a ladder node, and they differ.** If the body was not on
//! a ladder on the previous node, or the previous node is at the same height, it
//! is *entering*: it must first be centred to within 0.2 of the cell, then
//! pushed 0.1 past the cell in the ladder's own facing so it walks in from the
//! front instead of catching the edge (`:773-788`). Otherwise it is *scaling*:
//! it is let onto the rung from within 0.5 once it is at the rung's height, and
//! the climb itself aims one block up and 0.8 along the ladder's facing
//! (`:790-869`). The entry window is the tight one — 0.2 against 0.5 — because
//! a body that is not centred catches the ladder's side.
//!
//! **What a caller must supply and cannot read here.** The ladder's own facing
//! (`getLadderFacing`, `:782`, `:830`) is a block property, not something the
//! port's nodes carry: [`Facing`] is the caller's block read. Three more facts
//! go the same way — whether the block *under* the body is a ladder, used to
//! stop the drop at the bottom (`:873`), whether the body's own cell is a
//! ladder block, used to decide the extra 0.1 upward shove (`:863`), and
//! whether the body rides a job mount (`:755`).
//!
//! **Two quirks, kept.** After advancing the index the Java code reads
//! `currentNode()` again (`:808`), so the climb test that follows sees the *new*
//! node — [`step`] re-reads it the same way. And the descend branch sets the
//! wanted position *at 0.2* (`:856`) before it asks whether it can hold on
//! (`:871-882`); when the answer is no it still **returns false**, so the tick
//! goes on to follow the path with that wish already written
//! ([`LadderAction::Descend`] with `hold: false`).

use crate::pathfinding::{Node, NodeKind, Path};

use super::follow::{Body, Follower, MIN_Y_DISTANCE, centre};

/// The distance a body must be centred to, from the ladder's cell, before it is
/// let in: `diffX < 0.2 && diffZ < 0.2` (`:775`).
pub const ENTER_WINDOW: f64 = 0.2;

/// The distance that counts as being on the rung while scaling:
/// `diffX < 0.5 && diffZ < 0.5` (`:794`).
pub const CLIMB_WINDOW: f64 = 0.5;

/// How far past the cell the body is walked in, along the ladder's facing, so it
/// arrives from the front: `* 0.1` (`:782-783`).
pub const ENTER_OFFSET: f64 = 0.1;

/// The speed a body is centred in at (`:787`).
pub const ENTER_SPEED: f64 = 0.4;

/// The speed a body climbs at (`:829`).
pub const CLIMB_SPEED: f64 = 0.5;

/// The speed a body descends at (`:856`).
pub const DESCEND_SPEED: f64 = 0.2;

/// The upward shove onto a ladder the body's cell does not hold:
/// `setDeltaMovement(0, 0.1D, 0)` (`:865`).
pub const LADDER_SHOVE: f64 = 0.1;

/// The downward pull that keeps a body on a ladder:
/// `setYya(-0.5f)` (`:875`).
pub const LADDER_HOLD: f64 = -0.5;

/// The ladder's facing, as its block state answers it — `getLadderFacing`
/// (`:782`, `:830`), which is a `Direction` and therefore includes the two
/// vertical ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    /// `Direction.NORTH`: the aim is pushed `+0.8` on z (`:833-835`).
    North,
    /// `Direction.SOUTH`: `-0.8` on z (`:836-838`).
    South,
    /// `Direction.WEST`: `+0.8` on x (`:839-841`).
    West,
    /// `Direction.EAST`: `-0.8` on x (`:842-844`).
    East,
    /// `Direction.UP`: straight up (`:845-847`).
    Up,
    /// `Direction.DOWN`, and Java's `default:`: no climb vector at all, the body
    /// is made to crouch and eased down at 0.2 (`:848-858`).
    Down,
}

impl Facing {
    /// `getStepX`, for the entry offset (`:782`).
    pub const fn step_x(self) -> i32 {
        match self {
            Facing::West => 1,
            Facing::East => -1,
            Facing::North | Facing::South | Facing::Up | Facing::Down => 0,
        }
    }

    /// `getStepZ`, for the entry offset (`:783`).
    pub const fn step_z(self) -> i32 {
        match self {
            Facing::North => 1,
            Facing::South => -1,
            Facing::West | Facing::East | Facing::Up | Facing::Down => 0,
        }
    }

    /// The `vec3.add(...)` of the climb branch, as `(dx, dz)` — the y is one up
    /// in every branch (`:830-858`).
    const fn climb_offset(self) -> (f64, f64) {
        match self {
            Facing::North => (0.0, 0.8),
            Facing::South => (0.0, -0.8),
            Facing::West => (0.8, 0.0),
            Facing::East => (-0.8, 0.0),
            Facing::Up | Facing::Down => (0.0, 0.0),
        }
    }
}

/// A vehicle the body sits on (`ourEntity.vehicle`, `:751-759`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mount {
    /// `vehicle instanceof ICitizenJobMount` (`:755`): a job mount is *kept* —
    /// Java dismounts the body and discards every other vehicle it finds on a
    /// ladder node.
    pub job_mount: bool,
}

/// Everything one call reads except the follower's index (`:744-812`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scene<'a> {
    /// The body.
    pub body: &'a Body,
    /// The path it follows.
    pub path: &'a Path,
    /// The ladder's facing, from the block state (`getLadderFacing`).
    pub facing: Facing,
    /// The vehicle, when the body rides one (`:751`).
    pub mount: Option<Mount>,
    /// `level.getBlockState(ourEntity.blockPosition()).getBlock() instanceof
    /// LadderBlock` (`:863`): the negated form decides the extra shove.
    pub standing_on_ladder: bool,
    /// `PathfindingUtils.isLadder(level.getBlockState(entityPos.below()),
    /// getPathingOptions())` (`:873`).
    pub below_is_ladder: bool,
}

/// What the ladder rules decided.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LadderAction {
    /// The node the body walks towards is not a ladder: `followThePath` runs
    /// (`handleLadders` answers false, `:746-749`).
    NotOnLadder,
    /// The body reached the ladder node; the index moved on (`:775-778`,
    /// `:794-800`).
    Advance,
    /// Centre the body in front of the ladder, at [`ENTER_SPEED`]
    /// (`:786-787`).
    Enter {
        /// `(nextX + stepX * 0.1, nextY, nextZ + stepZ * 0.1)` (`:782-786`).
        at: [f64; 3],
        /// [`ENTER_SPEED`].
        speed: f64,
    },
    /// Climb: aim at `at` at [`CLIMB_SPEED`] (`:824-869`).
    Climb {
        /// The node's centre pushed one up and 0.8 along the ladder's facing
        /// (`:830-847`).
        at: [f64; 3],
        /// [`CLIMB_SPEED`].
        speed: f64,
        /// `setDeltaMovement(0, 0.1, 0)`: the body is not in a ladder block and
        /// is at or below the aim, so it needs the shove to catch the rung
        /// (`:863-866`). The value is [`LADDER_SHOVE`].
        shove: bool,
    },
    /// Ease down: aim at the node's centre at [`DESCEND_SPEED`], crouching
    /// (`:848-858`).
    Descend {
        /// The node's centre, unmodified (`:856`).
        at: [f64; 3],
        /// [`DESCEND_SPEED`].
        speed: f64,
        /// `setShiftKeyDown(true)` (`:852-855`). Java latches it in its own
        /// `isSneaking` field so it writes once; the port reports it on every
        /// descending tick, because that latch lives with the caller — and the
        /// SDK has no setter at all, `MANQUANT.md` §2.
        crouch: bool,
        /// `setYya(-0.5)`, asked as "is there a ladder below, or is the body
        /// above the rung" (`:873-876`). **False is Java's `return false`**: the
        /// wish is already written, and the tick goes on to follow the path.
        hold: bool,
    },
    /// On a ladder node past the last node, nothing to move (`:816`).
    Hold,
    /// The path finished inside the ladder branch (`:802-805`).
    Finished,
    /// Java answers false from the scaling branch: nothing is aimed, and the
    /// caller follows the path normally (`:812`).
    FallThrough,
}

/// What one ladder tick asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LadderStep {
    /// `ourEntity.stopRiding()` (`:753`): true whenever a vehicle is present.
    pub dismount: bool,
    /// `vehicle.remove(DISCARDED)` (`:757`): true for every vehicle that is not
    /// a job mount.
    pub discard_mount: bool,
    /// The movement decision.
    pub action: LadderAction,
}

impl LadderStep {
    /// `handleLadders`' own answer: false means "not handled, follow the path".
    ///
    /// The one non-obvious case is [`LadderAction::Descend`] with `hold: false`,
    /// which has already written a wish but still answers false (`:879`).
    pub fn handled(&self) -> bool {
        match self.action {
            LadderAction::NotOnLadder | LadderAction::FallThrough => false,
            LadderAction::Descend { hold: false, .. } => false,
            _ => true,
        }
    }
}

/// `handleLadders` (`:744-817`), for the tick the body is on a ladder node.
///
/// **The order matters.** A vehicle is dropped *before* the ladder is looked
/// at, and the body's own cell is read only for the shove; the entry window
/// (0.2) and the climbing one (0.5) never apply in the same tick.
pub fn step(scene: &Scene<'_>, follower: &mut Follower) -> LadderStep {
    let dismount = scene.mount.is_some();
    let discard_mount = scene.mount.is_some_and(|mount| !mount.job_mount);
    let fixed = LadderStep {
        dismount,
        discard_mount,
        action: LadderAction::NotOnLadder,
    };

    // `currentNode()` is `null` past the end of a path here, where Java would
    // read the stale reference `updateNodeReferences` leaves behind
    // (`:1341-1344` only assigns below the node count).
    let Some(current) = follower.current(scene.path) else {
        return LadderStep {
            action: LadderAction::Finished,
            ..fixed
        };
    };
    if current.kind != NodeKind::Climb {
        return fixed;
    }

    // `:762`: nothing to follow past the last node.
    if follower.index() >= scene.path.len() {
        return LadderStep {
            action: LadderAction::Hold,
            ..fixed
        };
    }

    let aim = centre(&current, scene.body.width);
    let dx = (scene.body.at[0] - aim[0]).abs();
    let dz = (scene.body.at[2] - aim[2]).abs();

    let enters = match follower.previous(scene.path) {
        None => true,
        Some(previous) => previous.kind != NodeKind::Climb || previous.at[1] == current.at[1],
    };

    if enters {
        // `:775-778`: centred, so the ladder's own cell is reached.
        if dx < ENTER_WINDOW && dz < ENTER_WINDOW {
            follower.advance(scene.path);
            return LadderStep {
                action: LadderAction::Advance,
                ..fixed
            };
        }
        // `:782-787`: walk in from the front of the ladder.
        let at = [
            aim[0] + f64::from(scene.facing.step_x()) * ENTER_OFFSET,
            aim[1],
            aim[2] + f64::from(scene.facing.step_z()) * ENTER_OFFSET,
        ];
        return LadderStep {
            action: LadderAction::Enter {
                at,
                speed: ENTER_SPEED,
            },
            ..fixed
        };
    }

    // `:791-800`: scaling, and the body is at the rung's height already.
    let up = match follower.previous(scene.path) {
        Some(previous) => f64::from(previous.at[1]) < aim[1],
        None => false,
    };
    let at_height = (up && scene.body.at[1] >= aim[1]) || (!up && scene.body.at[1] <= aim[1]);
    let reached = dx < CLIMB_WINDOW && dz < CLIMB_WINDOW && at_height;
    if reached {
        follower.advance(scene.path);
    }

    // `:802-805`: the last node was that rung.
    if follower.index() >= scene.path.len() {
        return LadderStep {
            action: LadderAction::Finished,
            ..fixed
        };
    }

    // `:808-812`, re-reading the current node after a possible advance.
    let Some(current) = follower.current(scene.path) else {
        return LadderStep {
            action: LadderAction::Finished,
            ..fixed
        };
    };
    let next_y = follower.next(scene.path).map(|node| node.at[1]);
    let climbing = current.kind == NodeKind::Climb
        && next_y.is_some_and(|next_y| {
            current.at[1] != next_y || scene.body.at[1] > f64::from(current.at[1])
        });
    if !climbing {
        return LadderStep {
            action: if reached {
                LadderAction::Advance
            } else {
                LadderAction::FallThrough
            },
            ..fixed
        };
    }

    LadderStep {
        action: climb_once(scene, &current),
        ..fixed
    }
}

/// `doLadderMovement` (`:824-883`): one tick of the climb itself.
fn climb_once(scene: &Scene<'_>, current: &Node) -> LadderAction {
    let aim = centre(current, scene.body.width);
    if scene.facing == Facing::Down {
        // `:848-858`: crouch, aim at the node's centre, ease down, and only
        // hold on when there is a ladder under the body or it is still above
        // the rung (`:871-882`).
        let hold = scene.below_is_ladder || scene.body.at[1] > f64::from(current.at[1]);
        return LadderAction::Descend {
            at: aim,
            speed: DESCEND_SPEED,
            crouch: true,
            hold,
        };
    }

    let (dx, dz) = scene.facing.climb_offset();
    let at = [aim[0] + dx, aim[1] + 1.0, aim[2] + dz];
    let shove = !scene.standing_on_ladder && scene.body.at[1] <= at[1];
    LadderAction::Climb {
        at,
        speed: CLIMB_SPEED,
        shove,
    }
}

/// The bottom of a ladder, which `followThePath` handles rather than
/// `handleLadders` — it runs *after* the ladder step, on a tick the ladder
/// step did not consume (`:1030-1041`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bottom {
    /// Not the bottom of a downward ladder: follow the path as usual.
    NotAtBottom,
    /// The body is under the last rung and steps off it (`:1038`).
    Advance,
    /// Still above the bottom rung: stay on this node (`:1040`).
    Hold,
}

/// `:1032-1041`: a downward-facing ladder whose next node leaves the ladder
/// holds the body on the rung until it is under it, then lets it step off.
///
/// The threshold is [`MIN_Y_DISTANCE`] and it is *signed*: `y - node.y < 0.001`
/// is satisfied by a body at or below the rung, and by one that has overshot
/// upward — Java's test, not an absolute difference.
pub fn bottom_hold(
    body: &Body,
    path: &Path,
    follower: &mut Follower,
    facing: Facing,
) -> Bottom {
    let index = follower.index();
    if index + 1 >= path.len() {
        return Bottom::NotAtBottom;
    }
    let (Some(current), Some(next)) = (follower.current(path), follower.next(path)) else {
        return Bottom::NotAtBottom;
    };
    if current.kind != NodeKind::Climb || facing != Facing::Down || next.kind == NodeKind::Climb {
        return Bottom::NotAtBottom;
    }
    if body.at[1] - f64::from(current.at[1]) < MIN_Y_DISTANCE {
        follower.advance(path);
        return Bottom::Advance;
    }
    Bottom::Hold
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pathfinding::{Path, Pos, at};

    fn climb(pos: Pos) -> Node {
        Node::new(pos, NodeKind::Climb, 1.0)
    }

    fn walk(pos: Pos) -> Node {
        Node::new(pos, NodeKind::Walk, 1.0)
    }

    fn body(x: f64, y: f64, z: f64) -> Body {
        Body {
            at: [x, y, z],
            width: 0.6,
        }
    }

    fn scene<'a>(body: &'a Body, path: &'a Path, facing: Facing) -> Scene<'a> {
        Scene {
            body,
            path,
            facing,
            mount: None,
            standing_on_ladder: false,
            below_is_ladder: false,
        }
    }

    /// A ladder that climbs: three rungs at x = 0, y = 64, 66, 68, then a walk
    /// node leaving the ladder at the top.
    fn up() -> Path {
        Path::new(vec![
            climb(at(0, 64, 0)),
            climb(at(0, 66, 0)),
            climb(at(0, 68, 0)),
            walk(at(1, 68, 0)),
        ])
    }

    /// A ladder that goes down, same shape.
    fn down() -> Path {
        Path::new(vec![
            climb(at(0, 70, 0)),
            climb(at(0, 68, 0)),
            climb(at(0, 66, 0)),
            walk(at(1, 66, 0)),
        ])
    }

    /// Four rungs two blocks apart, with no walk node after them: the mid-rung
    /// case, where a previous rung exists (Java needs an index above 1) and the
    /// next node is still a ladder, so the climb branch is reached.
    fn tower() -> Path {
        Path::new(vec![
            climb(at(0, 64, 0)),
            climb(at(0, 66, 0)),
            climb(at(0, 68, 0)),
            climb(at(0, 70, 0)),
        ])
    }

    /// The same, going down.
    fn descending() -> Path {
        Path::new(vec![
            climb(at(0, 72, 0)),
            climb(at(0, 70, 0)),
            climb(at(0, 68, 0)),
            climb(at(0, 66, 0)),
        ])
    }

    #[test]
    fn a_walk_node_is_not_a_ladder() {
        let path = up();
        let mut follower = Follower::at(3);
        let b = body(1.5, 68.0, 0.5);
        let step = step(&scene(&b, &path, Facing::North), &mut follower);
        assert_eq!(step.action, LadderAction::NotOnLadder);
        assert!(!step.handled(), "and the caller follows the path (:746)");
        assert_eq!(follower.index(), 3, "nothing moved");
    }

    #[test]
    fn a_vehicle_is_dropped_even_on_a_ladder() {
        let path = up();
        let mut follower = Follower::at(1);
        let b = body(0.5, 64.0, 0.5);
        let mut s = scene(&b, &path, Facing::North);
        s.mount = Some(Mount { job_mount: false });
        // Named apart from the function: `let step = step(..)` twice in one
        // body shadows `step`, and the second call would be a call on a
        // `LadderStep` value.
        let plain = step(&s, &mut follower);
        assert!(plain.dismount && plain.discard_mount, ":751-759");
        s.mount = Some(Mount { job_mount: true });
        let job = step(&s, &mut follower);
        assert!(job.dismount, "a job mount is dismounted too");
        assert!(!job.discard_mount, "but kept (:755)");
    }

    #[test]
    fn a_body_centred_on_the_ladder_reaches_the_rung() {
        // Index 1 has no previous node (Java's `> 1`, :1332), so this is an
        // entry.
        let path = up();
        let mut follower = Follower::at(1);
        let b = body(0.5, 64.0, 0.5);
        let step = step(&scene(&b, &path, Facing::North), &mut follower);
        assert_eq!(step.action, LadderAction::Advance, ":775-778");
        assert_eq!(follower.index(), 2);
    }

    #[test]
    fn a_body_off_the_ladder_is_walked_in_from_the_front() {
        let path = up();
        let mut follower = Follower::at(1);
        // 0.3 off in x: outside the 0.2 entry window.
        let b = body(1.3, 64.0, 0.5);
        match step(&scene(&b, &path, Facing::North), &mut follower).action {
            LadderAction::Enter { at, speed } => {
                assert_eq!(speed, ENTER_SPEED, ":787");
                assert!((at[0] - 0.5).abs() < 1e-9, "no x offset for a north ladder");
                assert!((at[2] - 0.6).abs() < 1e-9, "0.1 past the cell on z (:783)");
                assert_eq!(at[1], 66.0, "the rung's own height (:784)");
            }
            other => panic!("expected an entry, got {other:?}"),
        }
        assert_eq!(follower.index(), 1, "not reached yet");
    }

    #[test]
    fn a_west_facing_ladder_offsets_the_other_way_on_x() {
        let path = up();
        let mut follower = Follower::at(1);
        let b = body(1.3, 64.0, 0.5);
        match step(&scene(&b, &path, Facing::West), &mut follower).action {
            LadderAction::Enter { at, .. } => {
                assert!((at[0] - 0.6).abs() < 1e-9, "+0.1 on x (:840)");
                assert!((at[2] - 0.5).abs() < 1e-9);
            }
            other => panic!("expected an entry, got {other:?}"),
        }
    }

    #[test]
    fn scaling_from_below_the_rung_starts_the_climb() {
        // Index 2 of the tower: the current rung is at y = 68, the previous one
        // at 66, so this is scaling rather than an entry. The body is still at
        // 64, one rung lower.
        let path = tower();
        let mut follower = Follower::at(2);
        let b = body(0.5, 64.0, 0.5);
        assert_eq!(
            step(&scene(&b, &path, Facing::Up), &mut follower).action,
            LadderAction::Climb {
                at: [0.5, 69.0, 0.5],
                speed: CLIMB_SPEED,
                shove: true
            },
            "one up from the rung, straight up for an UP ladder (:845-847)"
        );
        assert_eq!(follower.index(), 2, "the index has not moved");
    }

    #[test]
    fn the_north_facing_pushes_the_aim_away_from_the_wall() {
        let path = tower();
        let mut follower = Follower::at(2);
        let b = body(0.5, 64.0, 0.5);
        match step(&scene(&b, &path, Facing::North), &mut follower).action {
            LadderAction::Climb { at, .. } => {
                assert!((at[2] - 1.3).abs() < 1e-9, "0.5 + 0.8 on z (:834)");
                assert_eq!(at[1], 69.0, "one up from the rung (:834)");
            }
            other => panic!("expected a climb, got {other:?}"),
        }
    }

    #[test]
    fn the_east_facing_pushes_the_other_way_on_x() {
        let path = tower();
        let mut follower = Follower::at(2);
        let b = body(0.5, 64.0, 0.5);
        match step(&scene(&b, &path, Facing::East), &mut follower).action {
            LadderAction::Climb { at, .. } => {
                assert!((at[0] + 0.3).abs() < 1e-9, "0.5 - 0.8 on x (:843)");
            }
            other => panic!("expected a climb, got {other:?}"),
        }
    }

    #[test]
    fn the_shove_is_skipped_when_the_body_is_already_in_a_ladder_block() {
        let path = tower();
        let mut follower = Follower::at(2);
        let b = body(0.5, 64.0, 0.5);
        let mut s = scene(&b, &path, Facing::Up);
        s.standing_on_ladder = true;
        match step(&s, &mut follower).action {
            LadderAction::Climb { shove, .. } => assert!(!shove, ":863"),
            other => panic!("expected a climb, got {other:?}"),
        }
    }

    #[test]
    fn a_down_facing_ladder_eases_the_body_down_at_a_fifth_of_the_speed() {
        // Index 2 of the descending rungs: the current rung is at 68, the
        // previous at 70, so the body is going down and is still above it.
        let path = descending();
        let mut follower = Follower::at(2);
        let b = body(0.5, 70.0, 0.5);
        match step(&scene(&b, &path, Facing::Down), &mut follower).action {
            LadderAction::Descend {
                at,
                speed,
                crouch,
                hold,
            } => {
                assert_eq!(speed, DESCEND_SPEED, ":856");
                assert_eq!(at, [0.5, 68.0, 0.5], "the node's centre, unmoved (:855)");
                assert!(crouch, "setShiftKeyDown(true) (:852)");
                assert!(hold, "above the rung, so it is pulled down (:874)");
            }
            other => panic!("expected a descent, got {other:?}"),
        }
    }

    #[test]
    fn a_descent_with_nothing_to_hold_answers_false_but_still_aims() {
        // Off-centre laterally, so the rung is not reached, and level with it,
        // so there is no reason to hold: Java writes the 0.2 wish and then
        // returns false (:879).
        let path = descending();
        let mut follower = Follower::at(2);
        let b = body(6.5, 68.0, 0.5);
        let step = step(&scene(&b, &path, Facing::Down), &mut follower);
        match step.action {
            LadderAction::Descend { hold, speed, .. } => {
                assert!(!hold, "no ladder below and not above the rung (:873)");
                assert_eq!(speed, DESCEND_SPEED);
            }
            other => panic!("expected a descent, got {other:?}"),
        }
        assert!(
            !step.handled(),
            "and `handled` is Java's false, so the path is followed too"
        );
    }

    #[test]
    fn a_body_above_the_rung_is_let_onto_it() {
        let path = up();
        let mut follower = Follower::at(2);
        let b = body(0.5, 68.0, 0.5);
        let step = step(&scene(&b, &path, Facing::Up), &mut follower);
        assert_eq!(
            step.action,
            LadderAction::Advance,
            "at the rung's height within 0.5 (:794-800)"
        );
        assert_eq!(follower.index(), 3);
    }

    #[test]
    fn the_last_rung_advances_off_the_ladder_and_finishes() {
        let path = Path::new(vec![
            climb(at(0, 64, 0)),
            climb(at(0, 66, 0)),
            climb(at(0, 68, 0)),
        ]);
        let mut follower = Follower::at(2);
        let b = body(0.5, 68.0, 0.5);
        let step = step(&scene(&b, &path, Facing::Up), &mut follower);
        assert_eq!(
            step.action,
            LadderAction::Finished,
            "advancing off the end returns from the ladder branch (:802-805)"
        );
        assert!(step.handled());
        assert_eq!(follower.index(), 3);
    }

    #[test]
    fn a_follower_past_the_end_has_nothing_to_handle() {
        let path = up();
        let mut follower = Follower::at(4);
        let b = body(1.5, 68.0, 0.5);
        let step = step(&scene(&b, &path, Facing::Up), &mut follower);
        assert_eq!(
            step.action,
            LadderAction::Finished,
            "the stale current-node reference Java would read is refused (:1341)"
        );
    }

    #[test]
    fn a_rung_that_climbs_nothing_falls_through_to_the_path() {
        // The next rung is at the same height and the body is not above the
        // current one: Java's climb test fails and it answers false (:808-812).
        let path = Path::new(vec![
            climb(at(0, 64, 0)),
            climb(at(0, 66, 0)),
            climb(at(0, 68, 0)),
            climb(at(0, 68, 1)),
            walk(at(1, 68, 1)),
        ]);
        let mut follower = Follower::at(2);
        let b = body(0.5, 64.0, 0.5);
        let step = step(&scene(&b, &path, Facing::Up), &mut follower);
        assert_eq!(step.action, LadderAction::FallThrough);
        assert!(!step.handled());
    }

    #[test]
    fn the_bottom_of_a_down_ladder_holds_until_the_body_is_under_it() {
        let path = down();
        // Index 2 is the last rung; index 3 is the walk node it leaves for.
        let mut follower = Follower::at(2);
        let high = body(0.5, 69.0, 0.5);
        assert_eq!(
            bottom_hold(&high, &path, &mut follower, Facing::Down),
            Bottom::Hold,
            "above the rung, so it stays on it (:1040)"
        );
        assert_eq!(follower.index(), 2);
        let low = body(0.5, 66.0, 0.5);
        assert_eq!(
            bottom_hold(&low, &path, &mut follower, Facing::Down),
            Bottom::Advance,
            "(66 - 66) < 0.001 (:1038)"
        );
        assert_eq!(follower.index(), 3, "and then it steps off the ladder");
    }

    #[test]
    fn the_bottom_rule_only_fires_on_the_last_rung_of_a_down_ladder() {
        let path = down();
        let mut follower = Follower::at(2);
        let b = body(0.5, 66.0, 0.5);
        assert_eq!(
            bottom_hold(&b, &path, &mut follower, Facing::Up),
            Bottom::NotAtBottom,
            "only a DOWN facing ladder (:1032)"
        );
        // At the end of the path there is no next node to leave for (:1030).
        let mut last = Follower::at(3);
        assert_eq!(
            bottom_hold(&b, &path, &mut last, Facing::Down),
            Bottom::NotAtBottom
        );
        // And a next node that is still a ladder is not an exit.
        let mid = Path::new(vec![
            climb(at(0, 70, 0)),
            climb(at(0, 68, 0)),
            climb(at(0, 66, 0)),
        ]);
        let mut on = Follower::at(2);
        assert_eq!(
            bottom_hold(&b, &mid, &mut on, Facing::Down),
            Bottom::NotAtBottom
        );
    }

    #[test]
    fn a_facing_without_a_climb_vector_still_enters_straight_in() {
        let path = up();
        let mut follower = Follower::at(1);
        let b = body(1.3, 64.0, 0.5);
        match step(&scene(&b, &path, Facing::Up), &mut follower).action {
            LadderAction::Enter { at, .. } => {
                assert_eq!(at, [0.5, 66.0, 0.5], "an UP ladder has no sideways step");
            }
            other => panic!("expected an entry, got {other:?}"),
        }
    }
}
