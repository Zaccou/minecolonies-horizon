//! `ShapeUtil`: the top and the bottom of a voxel shape, and whether a block
//! collides.
//!
//! Java reference: `api/util/ShapeUtil.java` (158 lines). Seven methods, and all
//! seven are here. Two of them are the reason the file exists at all:
//!
//! | Question | Java | Here |
//! | --- | --- | --- |
//! | where does this shape start on y, or the default when it is empty | `:89-92` | [`start_y`] |
//! | where does it end on y, or the default | `:101-104` | [`end_y`] |
//! | is it empty | `:67-80` | [`is_empty`] |
//! | its lowest and highest coordinate on an axis | `:22-59` | [`min`], [`max`] |
//! | does this block collide at all | `:114-157` | [`has_collision`] |
//!
//! # A shape is a list of boxes, and that is the SDK's shape
//!
//! Java compares `VoxelShape` objects by **identity** against two interned
//! singletons, `Shapes.block()` and `Shapes.empty()` (`:24`, `:30`, `:47`, `:53`,
//! `:69`, `:74`), and falls through to `shape.min(axis)` otherwise. It can, because
//! `VoxelShape` lives in the engine and every block's shape is interned once.
//!
//! A mod never sees that object. It declares its shape as **boxes** —
//! `BlockShapes { properties, values: BTreeMap<String, Vec<[f64; 6]>>, default }`
//! (`.horizon/sdk/api/crates/horizon-mod-vocab/src/content/content_declarations.rs:94-101`),
//! with each box `[min x, min y, min z, max x, max y, max z]` in block units — and
//! that list is exactly what the two identitities answer for:
//!
//! - `Shapes.block()` is one box covering the whole block, `[0,0,0,1,1,1]`;
//! - `Shapes.empty()` is no box at all.
//!
//! So [`is_full_block`] and `boxes.is_empty()` replace the two identity tests, and
//! the union case (`shape.min(axis)` over several boxes) is the same fold. Nothing
//! here needs a `Host`, and `MANQUANT.md` §3 records that `VoxelShape` itself is not
//! exported by `mod_api`.
//!
//! # Two answers that are not vanilla's, and are kept anyway
//!
//! `ShapeUtil.max` answers **`0`** for the empty shape where vanilla's
//! `VoxelShape.max` answers `-infinity` (`:29-33`, and `min` answers `0` where
//! vanilla answers `+infinity`, `:52-56`). The comment in Java says so in as many
//! words ("Note: in vanilla this is -infinity"). The port keeps `0`, because a
//! caller that gets `-infinity` where it expected "the shape has no top" builds an
//! `AABB` that swallows the world — and because [`start_y`] and [`end_y`] exist
//! precisely to turn that `0` into a caller's default.

/// One axis of a box — vanilla's `Direction.Axis`, absent from `mod_api`'s exports
/// (`.horizon/sdk/api/crates/horizon-mod-vocab/generated/mod_api_exports_root.rs`
/// names no `Axis`). Three values, because a box has three.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: an axis is one of three, by definition
pub enum Axis {
    /// The east–west axis, index 0 of a box.
    X,
    /// The vertical axis, index 1.
    Y,
    /// The north–south axis, index 2.
    Z,
}

impl Axis {
    /// Where this axis starts inside a `[min x, min y, min z, max x, max y, max z]`
    /// box: the minimum is at the axis's own index.
    pub const fn min_index(self) -> usize {
        match self {
            Axis::X => 0,
            Axis::Y => 1,
            Axis::Z => 2,
        }
    }

    /// Where this axis ends: three slots after its minimum.
    pub const fn max_index(self) -> usize {
        self.min_index() + 3
    }
}

/// A box covering a whole block, `Shapes.block()` (`ShapeUtil.java:24`), in the
/// SDK's own six-double form (`content_declarations.rs:98`).
pub const FULL_BLOCK: [f64; 6] = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];

/// Whether one box is the whole block — the identity test `shape == Shapes.block()`
/// (`:24`, `:47`, `:69`), written on the box the SDK can carry.
pub fn is_full_block(bx: &[f64; 6]) -> bool {
    *bx == FULL_BLOCK
}

/// Whether a shape has no cell at all — `ShapeUtil.isEmpty` (`:67-80`).
///
/// The Java body is the two identity tests plus `shape.isEmpty()`; with boxes those
/// three answers collapse into "the list is empty", which is what the engine means
/// by `Shapes.empty()`.
pub fn is_empty(boxes: &[[f64; 6]]) -> bool {
    boxes.is_empty()
}

/// The highest coordinate of the shape on `axis` — `ShapeUtil.max` (`:22-36`).
///
/// Three cases, in Java's order: the whole block is `1.0` on every axis, the empty
/// shape is **`0.0`** and not `-infinity` (`:29-33`), and anything else is the
/// largest maximum of its boxes.
pub fn max(boxes: &[[f64; 6]], axis: Axis) -> f64 {
    if boxes.is_empty() {
        return 0.0;
    }
    if boxes.len() == 1 && is_full_block(&boxes[0]) {
        return 1.0;
    }
    let mut highest = f64::NEG_INFINITY;
    for bx in boxes {
        let value = bx[axis.max_index()];
        if value > highest {
            highest = value;
        }
    }
    highest
}

/// The lowest coordinate of the shape on `axis` — `ShapeUtil.min` (`:45-59`).
///
/// The mirror of [`max`], including the answer for the empty shape: **`0.0`** where
/// vanilla says `+infinity` (`:52-56`).
pub fn min(boxes: &[[f64; 6]], axis: Axis) -> f64 {
    if boxes.is_empty() {
        return 0.0;
    }
    if boxes.len() == 1 && is_full_block(&boxes[0]) {
        return 0.0;
    }
    let mut lowest = f64::INFINITY;
    for bx in boxes {
        let value = bx[axis.min_index()];
        if value < lowest {
            lowest = value;
        }
    }
    lowest
}

/// Where the shape starts on y, or `def` when it is empty — `getStartY`
/// (`:89-92`).
///
/// ```java
/// return isEmpty(bb) ? def : min(bb, Direction.Axis.Y);
/// ```
///
/// `def` is the caller's answer for "there is no shape here": Java passes `0` in
/// the placement code and a block's own floor elsewhere, which is why it is a
/// parameter and not a constant.
pub fn start_y(boxes: &[[f64; 6]], def: f64) -> f64 {
    if is_empty(boxes) {
        def
    } else {
        min(boxes, Axis::Y)
    }
}

/// Where the shape ends on y, or `def` when it is empty — `getEndY` (`:101-104`).
pub fn end_y(boxes: &[[f64; 6]], def: f64) -> f64 {
    if is_empty(boxes) {
        def
    } else {
        max(boxes, Axis::Y)
    }
}

/// Whether a block collides — `ShapeUtil.hasCollision` (`:114-157`).
///
/// Two tests, in this order: the block must declare that it collides at all
/// (`state.getBlock().hasCollision`, `:116`), and its shape must not be empty
/// (`:156`). A block with `hasCollision = false` answers `false` whatever shape it
/// was given, which is why the flag is the first parameter and not something this
/// function can infer from the boxes.
pub fn has_collision(block_has_collision: bool, boxes: &[[f64; 6]]) -> bool {
    block_has_collision && !is_empty(boxes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The empty shape answers `0` on both ends, which is the whole point of the
    /// Java comment (`:29-33`, `:52-56`).
    #[test]
    fn the_empty_shape_is_zero_and_not_an_infinity() {
        let nothing: [[f64; 6]; 0] = [];
        assert!(is_empty(&nothing));
        assert_eq!(min(&nothing, Axis::X), 0.0);
        assert_eq!(max(&nothing, Axis::X), 0.0);
        assert_eq!(min(&nothing, Axis::Y), 0.0);
        assert_eq!(max(&nothing, Axis::Y), 0.0);
    }

    /// The whole block is `0..1` on each axis, and the axis argument does not
    /// change it (`:24`, `:48`).
    #[test]
    fn the_full_block_is_one_on_every_axis() {
        let block = [FULL_BLOCK];
        assert!(!is_empty(&block));
        for axis in [Axis::X, Axis::Y, Axis::Z] {
            assert_eq!(max(&block, axis), 1.0);
            assert_eq!(min(&block, axis), 0.0);
        }
    }

    /// A slab: half a block high, the whole block wide.
    #[test]
    fn a_slab_reports_its_own_top_and_bottom() {
        let slab = [[0.0, 0.0, 0.0, 1.0, 0.5, 1.0]];
        assert_eq!(max(&slab, Axis::Y), 0.5);
        assert_eq!(min(&slab, Axis::Y), 0.0);
        assert_eq!(max(&slab, Axis::X), 1.0);
        assert_eq!(max(&slab, Axis::Z), 1.0);
        assert_eq!(start_y(&slab, 0.0), 0.0);
        assert_eq!(end_y(&slab, 0.0), 0.5);
    }

    /// Several boxes: the answer is the union's extremes, not the first box's.
    #[test]
    fn a_union_takes_the_extreme_of_every_box() {
        let stairs = [
            [0.0, 0.0, 0.0, 1.0, 0.5, 1.0],
            [0.0, 0.5, 0.0, 0.5, 1.0, 1.0],
        ];
        assert_eq!(max(&stairs, Axis::Y), 1.0);
        assert_eq!(min(&stairs, Axis::Y), 0.0);
        assert_eq!(max(&stairs, Axis::X), 1.0);
        assert_eq!(min(&stairs, Axis::X), 0.0);
        assert_eq!(end_y(&stairs, 0.0), 1.0);
    }

    /// The default is only used when the shape is empty (`:91`, `:103`).
    #[test]
    fn the_defaults_answer_only_for_an_empty_shape() {
        let nothing: [[f64; 6]; 0] = [];
        assert_eq!(start_y(&nothing, 0.25), 0.25);
        assert_eq!(end_y(&nothing, 0.75), 0.75);
        // A shape that exists but sits above zero does not get the default.
        let floating = [[0.0, 0.25, 0.0, 1.0, 0.75, 1.0]];
        assert_eq!(start_y(&floating, 9.0), 0.25);
        assert_eq!(end_y(&floating, 9.0), 0.75);
    }

    /// Collision needs both a block that collides and a non-empty shape (`:149-156`).
    #[test]
    fn collision_needs_the_block_flag_and_a_shape() {
        let block = [FULL_BLOCK];
        let nothing: [[f64; 6]; 0] = [];
        assert!(has_collision(true, &block));
        assert!(!has_collision(false, &block));
        assert!(!has_collision(true, &nothing));
        assert!(!has_collision(false, &nothing));
    }

    /// The two index pairs a box is read with, checked explicitly so a swap cannot
    /// pass unnoticed.
    #[test]
    fn the_axes_index_the_six_doubles_left_to_right() {
        assert_eq!((Axis::X.min_index(), Axis::X.max_index()), (0, 3));
        assert_eq!((Axis::Y.min_index(), Axis::Y.max_index()), (1, 4));
        assert_eq!((Axis::Z.min_index(), Axis::Z.max_index()), (2, 5));

        let lopsided = [[0.0, 0.0, 0.0, 0.25, 0.5, 0.75]];
        assert_eq!(max(&lopsided, Axis::X), 0.25);
        assert_eq!(max(&lopsided, Axis::Y), 0.5);
        assert_eq!(max(&lopsided, Axis::Z), 0.75);
    }
}
