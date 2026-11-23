//! `Vec3Mutable`: a position that can be moved, and the one value it uses to say
//! "I hold nothing".
//!
//! Java reference: `api/util/Vec3Mutable.java` (93 lines, all of it — a mutable
//! `Vec3` whose three doubles are reassigned in place, which vanilla's immutable
//! `Vec3` cannot do). It is used where a per-tick cursor would otherwise allocate a
//! vector every tick.
//!
//! # The empty sentinel, and why it is three infinities
//!
//! `setEmpty` writes `Double.NEGATIVE_INFINITY` into all three coordinates
//! (`:52-57`), and `empty()` is a conjunction (`:47-50`):
//!
//! ```java
//! return x == Double.NEGATIVE_INFINITY && y == Double.NEGATIVE_INFINITY
//!     && z == Double.NEGATIVE_INFINITY;
//! ```
//!
//! **All three**, not any: a caller that sets `x = -inf` alone has not emptied the
//! vector, and [`Vec3Mut::empty`] must not claim it has. `-infinity` and not `NaN`
//! because a comparison against `NaN` is false, so a `NaN` sentinel would make
//! `empty()` answer false about the very state it was written for.
//!
//! # What this file does not have an answer for
//!
//! `asBlockPos()` (`:37-40`) floors an **empty** vector to
//! `BlockPos(Integer.MIN_VALUE, Integer.MIN_VALUE, Integer.MIN_VALUE)`, a position
//! no world has. Java gets away with it because every caller checks `empty()`
//! first; the port refuses instead — [`Vec3Mut::block`] answers `None` — because a
//! position of `-2 147 483 648` reaching a chunk conversion is a panic waiting for
//! a caller who forgot.
//!
//! # `Vec2i` is not here
//!
//! `Vec2i.java` (66) is a `(x, z)` key with `hashCode() = (x << 16) + z` and a
//! `long` squared distance. The port already keys on `(i32, i32)` — see
//! `ai_gather/facts.rs:364-366`, where a field's grid nodes are exactly that — and
//! [`crate::base::geom::dist_sqr_2d`] already computes the `long` distance. A
//! `Vec2i` struct here would be a **second** 2D key type in one crate, and its
//! `hashCode` has no reader: Rust's `Hash` derives over four bytes that no save
//! file and no packet ever sees.

/// The coordinate of an empty vector: `Double.NEGATIVE_INFINITY`
/// (`Vec3Mutable.java:49`, `:54-56`).
pub const EMPTY: f64 = f64::NEG_INFINITY;

/// Java's `Mth.floor`: `(int) Math.floor(value)` (`Vec3Mutable.java:39`).
///
/// Three edge cases have to agree with Java, and a cast alone does not give them in
/// every language — it does in Rust, which is why this is one line:
/// `floor(NaN)` is `NaN` and `(int) NaN` is `0`; a value past `i32` saturates to
/// `i32::MAX` in Java's narrowing cast and in Rust's `as`; and `-infinity` becomes
/// `i32::MIN`, which is the empty position this module refuses to hand out.
pub fn floor_to_i32(value: f64) -> i32 {
    value.floor() as i32
}

/// A mutable three-dimensional position — `Vec3Mutable` (`Vec3Mutable.java:10-93`).
///
/// `Copy` and without a lifetime: it holds three numbers and no handle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Vec3Mut {
    x: f64,
    y: f64,
    z: f64,
}

impl Vec3Mut {
    /// A position at `(x, y, z)` — `Vec3Mutable(double, double, double)` (`:16-21`).
    pub const fn new(x: f64, y: f64, z: f64) -> Vec3Mut {
        Vec3Mut { x, y, z }
    }

    /// An empty position — `createEmpty()` (`:30-35`), which builds `(0, 0, 0)` and
    /// then calls `setEmpty`.
    pub const fn empty() -> Vec3Mut {
        Vec3Mut {
            x: EMPTY,
            y: EMPTY,
            z: EMPTY,
        }
    }

    /// Moves the position — `set(double, double, double)` (`:23-28`).
    pub fn set(&mut self, x: f64, y: f64, z: f64) {
        self.x = x;
        self.y = y;
        self.z = z;
    }

    /// Empties it — `setEmpty()` (`:52-57`). All three coordinates, so that
    /// [`Vec3Mut::empty`] answers `true` about what this wrote.
    pub fn set_empty(&mut self) {
        self.x = EMPTY;
        self.y = EMPTY;
        self.z = EMPTY;
    }

    /// Whether all three coordinates are `-infinity` — `empty()` (`:47-50`).
    pub fn is_empty(&self) -> bool {
        self.x == EMPTY && self.y == EMPTY && self.z == EMPTY
    }

    /// The x coordinate, unfloored — `getX()` (`:59-62`).
    pub const fn x(&self) -> f64 {
        self.x
    }

    /// The y coordinate, unfloored — `getY()` (`:64-67`).
    pub const fn y(&self) -> f64 {
        self.y
    }

    /// The z coordinate, unfloored — `getZ()` (`:69-72`).
    pub const fn z(&self) -> f64 {
        self.z
    }

    /// The block this position is inside, floored — `asBlockPos()` (`:37-40`), or
    /// `None` when the position is empty.
    pub fn block(&self) -> Option<[i32; 3]> {
        if self.is_empty() {
            return None;
        }
        Some([
            floor_to_i32(self.x),
            floor_to_i32(self.y),
            floor_to_i32(self.z),
        ])
    }

    /// The floored x — `getXi()` (`:74-77`).
    pub fn xi(&self) -> i32 {
        floor_to_i32(self.x)
    }

    /// The floored y — `getYi()` (`:79-82`).
    pub fn yi(&self) -> i32 {
        floor_to_i32(self.y)
    }

    /// The floored z — `getZi()` (`:84-87`).
    pub fn zi(&self) -> i32 {
        floor_to_i32(self.z)
    }

    /// The diagnostic form Java prints — `toString()` (`:89-92`),
    /// `"{x:1.0 y:2.0 z:3.0}"`.
    ///
    /// The `{:?}` format is load-bearing: Rust's `Display` writes `1` for `1.0`
    /// where Java's `Double.toString` writes `1.0`, so `{}` would produce
    /// `{x:1 y:2 z:3}` and a log line a reader could not diff against Java's.
    /// Nothing reads this text back.
    pub fn describe(&self) -> String {
        std::format!("{{x:{:?} y:{:?} z:{:?}}}", self.x, self.y, self.z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Flooring is a floor, not a truncation: `-0.5` is `-1`, and `2.0` is `2`.
    #[test]
    fn the_block_coordinate_is_floored_not_truncated() {
        assert_eq!(floor_to_i32(2.0), 2);
        assert_eq!(floor_to_i32(2.9), 2);
        assert_eq!(floor_to_i32(0.0), 0);
        assert_eq!(floor_to_i32(-0.1), -1);
        assert_eq!(floor_to_i32(-2.0), -2);
        assert_eq!(floor_to_i32(-2.1), -3);
    }

    /// The two edge cases Java's cast defines: `NaN` is `0`, and a value past the
    /// range saturates instead of wrapping.
    #[test]
    fn the_cast_matches_javas_narrowing() {
        assert_eq!(floor_to_i32(f64::NAN), 0);
        assert_eq!(floor_to_i32(1e30), i32::MAX);
        assert_eq!(floor_to_i32(-1e30), i32::MIN);
    }

    /// A fresh vector holds a real position, and `block()` floors it.
    #[test]
    fn a_position_maps_to_the_block_it_is_in() {
        let vec = Vec3Mut::new(10.5, 64.0, -3.2);
        assert!(!vec.is_empty());
        assert_eq!(vec.block(), Some([10, 64, -4]));
        assert_eq!((vec.xi(), vec.yi(), vec.zi()), (10, 64, -4));
    }

    /// `set` moves it without allocating, which is the whole reason the class exists.
    #[test]
    fn set_replaces_all_three_coordinates() {
        let mut vec = Vec3Mut::new(1.0, 2.0, 3.0);
        vec.set(-7.5, 70.25, 0.0);
        assert_eq!((vec.x(), vec.y(), vec.z()), (-7.5, 70.25, 0.0));
        assert_eq!(vec.block(), Some([-8, 70, 0]));
    }

    /// Empty is **all three** infinities (`:47-50`): one of them is not enough.
    #[test]
    fn empty_is_a_conjunction_of_three_infinities() {
        assert!(Vec3Mut::empty().is_empty());
        let mut vec = Vec3Mut::new(0.0, 0.0, 0.0);
        vec.set_empty();
        assert!(vec.is_empty());
        assert_eq!(vec, Vec3Mut::empty());

        let mut partial = Vec3Mut::new(1.0, 2.0, 3.0);
        partial.set(EMPTY, 2.0, 3.0);
        assert!(!partial.is_empty());
        let mut two = Vec3Mut::new(EMPTY, EMPTY, 3.0);
        assert!(!two.is_empty());
        two.set(EMPTY, EMPTY, EMPTY);
        assert!(two.is_empty());
    }

    /// An empty position has no block, instead of Java's `Integer.MIN_VALUE`
    /// triplet (`:37-40`).
    #[test]
    fn an_empty_position_refuses_to_name_a_block() {
        assert_eq!(Vec3Mut::empty().block(), None);
        let mut vec = Vec3Mut::empty();
        vec.set(4.0, 4.0, 4.0);
        assert_eq!(vec.block(), Some([4, 4, 4]));
        vec.set_empty();
        assert_eq!(vec.block(), None);
        // The floored accessors still answer, and answer `i32::MIN` — which is why
        // `block()` is the accessor to use.
        assert_eq!(Vec3Mut::empty().xi(), i32::MIN);
    }

    /// The text form is Java's, including the `.0` that Rust's `Display` drops.
    #[test]
    fn the_diagnostic_text_keeps_the_decimal_point() {
        assert_eq!(Vec3Mut::new(1.0, 2.0, 3.0).describe(), "{x:1.0 y:2.0 z:3.0}");
        assert_eq!(Vec3Mut::new(1.5, -2.0, 0.25).describe(), "{x:1.5 y:-2.0 z:0.25}");
    }
}
