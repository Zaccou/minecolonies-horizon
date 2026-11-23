//! "Which way is it from the town hall": Java's degree table, ported whole.
//!
//! Java reference: `api/util/BlockPosUtil.java:872-937` (`calcDirection`) and
//! `:942-1000` (`DirectionResult`, the eleven values, their long and short
//! texts), with the ten keys in `api/util/constant/TranslationConstants.java:11-31`.
//!
//! **Why it is here and not in [`super::message`].** The completion sentence has
//! three arguments — the building's name, a direction and a hovered distance
//! (`EntityAIStructureBuilder.java:314-325`) — and the direction is not a word but
//! a *computation*: an angle from the colony's centre, truncated to a whole
//! number of degrees, then folded into eleven buckets with boundaries that are
//! not evenly spaced and not closed the same way twice (`:903-934`).
//!
//! **The two asymmetries of that table, kept.** `22` belongs to `NORTH` and `23`
//! to `NORTH_WEST`, so a boundary degree can fall either side depending on where
//! it is; `112` belongs to `WEST` but `113` to `SOUTH_WEST`, and `292` to `EAST`
//! while `293` is `NORTH_EAST`. Wide buckets (`WEST`, `SOUTH`, `EAST`) are
//! closed on both ends, narrow ones (`NORTH_WEST`, `SOUTH_WEST`, `SOUTH_EAST`)
//! are open on both. A port that "simplified" this into eight 45° sectors would
//! move eleven of the boundaries.
//!
//! **The one divergence, and it cannot be reached from a colony.** Java computes
//! the degree with `Math.atan2` on **`int`** differences and squares the
//! differences in `int` too (`BlockPosUtil.java:895-897`, `:554-557`), which
//! overflows past 46 340 blocks; the port uses `i64` and `f64`, so an absurd
//! distance answers a direction instead of garbage. Coordinates a world can
//! hold are far below that, and a test pins the ordinary cases.
//!
//! **The XZ-identical column is asked first** (`:879-893`): at the same `x` and
//! `z` the answer is `UP`, `DOWN` or `SAME` by `y` alone, and `atan2(0, 0)`
//! would otherwise answer `NORTH` for a hut directly above the town hall.

/// The eleven values of `BlockPosUtil.DirectionResult` (`:942-954`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: mirrors a Java enum, not a `mod_api` type
pub enum Direction {
    North,
    South,
    West,
    East,
    NorthWest,
    NorthEast,
    SouthWest,
    SouthEast,
    Up,
    Down,
    Same,
}

impl Direction {
    /// The eleven, in Java's declaration order.
    pub const ALL: [Direction; 11] = [
        Direction::North,
        Direction::South,
        Direction::West,
        Direction::East,
        Direction::NorthWest,
        Direction::NorthEast,
        Direction::SouthWest,
        Direction::SouthEast,
        Direction::Up,
        Direction::Down,
        Direction::Same,
    ];

    /// The **long** text of `getLongText()` (`:984-992`), as the one or two keys
    /// Java joins: a diagonal is two components, not one new word (`:948-951`).
    ///
    /// A single-key answer is a slice of one, so a caller translating can always
    /// iterate and never special-case.
    pub fn long_keys(self) -> &'static [&'static str] {
        const NORTH: &[&str] = &[KEY_NORTH];
        const SOUTH: &[&str] = &[KEY_SOUTH];
        const WEST: &[&str] = &[KEY_WEST];
        const EAST: &[&str] = &[KEY_EAST];
        const NORTH_WEST: &[&str] = &[KEY_NORTH, KEY_WEST];
        const NORTH_EAST: &[&str] = &[KEY_NORTH, KEY_EAST];
        const SOUTH_WEST: &[&str] = &[KEY_SOUTH, KEY_WEST];
        const SOUTH_EAST: &[&str] = &[KEY_SOUTH, KEY_EAST];
        const UP: &[&str] = &[KEY_UP];
        const DOWN: &[&str] = &[KEY_DOWN];
        const SAME: &[&str] = &[KEY_EXACT];
        match self {
            Direction::North => NORTH,
            Direction::South => SOUTH,
            Direction::West => WEST,
            Direction::East => EAST,
            Direction::NorthWest => NORTH_WEST,
            Direction::NorthEast => NORTH_EAST,
            Direction::SouthWest => SOUTH_WEST,
            Direction::SouthEast => SOUTH_EAST,
            Direction::Up => UP,
            Direction::Down => DOWN,
            Direction::Same => SAME,
        }
    }

    /// What `ComponentUtils.formatList(..., literal("/"))` builds (`:980-981`):
    /// the keys joined by `/`, in that order. Untranslated, which is what the
    /// port can say — see [`MANQUANT.md`](../MANQUANT) §4.
    pub fn long_joined(self) -> String {
        self.long_keys().join(LONG_SEPARATOR)
    }
}

/// `DIRECTION_NORTH` (`TranslationConstants.java:11`).
pub const KEY_NORTH: &str = "com.minecolonies.coremod.gui.direction.north";
/// `DIRECTION_SOUTH` (`:15`).
pub const KEY_SOUTH: &str = "com.minecolonies.coremod.gui.direction.south";
/// `DIRECTION_EAST` (`:19`).
pub const KEY_EAST: &str = "com.minecolonies.coremod.gui.direction.east";
/// `DIRECTION_WEST` (`:23`).
pub const KEY_WEST: &str = "com.minecolonies.coremod.gui.direction.west";
/// `DIRECTION_UP` (`:27`).
pub const KEY_UP: &str = "com.minecolonies.coremod.gui.direction.up";
/// `DIRECTION_DOWN` (`:29`).
pub const KEY_DOWN: &str = "com.minecolonies.coremod.gui.direction.down";
/// `DIRECTION_EXACT` (`:31`) — Java's name for "here", which the port spells
/// [`Direction::Same`].
pub const KEY_EXACT: &str = "com.minecolonies.coremod.gui.direction.exact";
/// `Component.literal("/")` between the two components of a diagonal
/// (`BlockPosUtil.java:980-981`).
pub const LONG_SEPARATOR: &str = "/";

/// `calcDirection(building, pos)` (`:872-937`), where `building` is the colony's
/// centre (`EntityAIStructureBuilder.java:317`: `building.getColony().getCenter()`).
pub fn calc_direction(centre: [i32; 3], at: [i32; 3]) -> Direction {
    if let Some(column) = column_of(centre, at) {
        return column;
    }
    from_degrees(degrees(centre, at))
}

/// The same `x` and `z`: `UP`, `DOWN` or `SAME` by `y` alone (`:879-893`).
/// `None` when the two positions differ in the horizontal plane.
fn column_of(centre: [i32; 3], at: [i32; 3]) -> Option<Direction> {
    if at[2] != centre[2] || at[0] != centre[0] {
        return None;
    }
    Some(if at[1] > centre[1] {
        Direction::Up
    } else if at[1] < centre[1] {
        Direction::Down
    } else {
        Direction::Same
    })
}

/// `degree` (`:895-901`): `(int) (atan2(xDiff, zDiff) * 180 / PI)`, plus `360`
/// when negative.
///
/// `xDiff = building.x - pos.x` and `zDiff = building.z - pos.z` — the *sign*
/// matters and Java names the arguments in that order, so `atan2(xDiff, zDiff)`
/// is `atan2(y = xDiff, x = zDiff)`, which is `(x_diff as f64).atan2(z_diff as f64)`
/// in Rust. The `as i32` truncates toward zero exactly like Java's `(int)`.
fn degrees(centre: [i32; 3], at: [i32; 3]) -> i32 {
    let x_diff = (centre[0] as i64) - (at[0] as i64);
    let z_diff = (centre[2] as i64) - (at[2] as i64);
    let mut degree = ((x_diff as f64).atan2(z_diff as f64) * 180.0 / std::f64::consts::PI) as i32;
    if degree < 0 {
        degree += 360;
    }
    degree
}

/// The eight-way fold (`:903-934`), boundaries included.
///
/// Written as Java writes it — a chain of `if`/`else if` with the same
/// comparisons — rather than as an index into a table, because the halves of the
/// spans that Java leaves open (and the ones it closes) are the rule.
fn from_degrees(degree: i32) -> Direction {
    if degree <= 22 || degree >= 338 {
        Direction::North
    } else if degree > 22 && degree < 67 {
        Direction::NorthWest
    } else if degree >= 67 && degree <= 112 {
        Direction::West
    } else if degree > 112 && degree < 157 {
        Direction::SouthWest
    } else if degree >= 157 && degree <= 202 {
        Direction::South
    } else if degree > 202 && degree < 247 {
        Direction::SouthEast
    } else if degree >= 247 && degree <= 292 {
        Direction::East
    } else {
        Direction::NorthEast
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_eleven_values_are_java_s_and_each_answers_one_or_two_keys() {
        assert_eq!(Direction::ALL.len(), 11, "BlockPosUtil.java:942-954");
        for direction in Direction::ALL {
            let keys = direction.long_keys();
            assert!(
                keys.len() == 1 || keys.len() == 2,
                "{} keys for {direction:?}, a diagonal is two words and no other count is possible",
                keys.len()
            );
            for key in keys {
                assert!(
                    key.starts_with("com.minecolonies.coremod.gui.direction."),
                    "TranslationConstants.java:11-31"
                );
            }
        }
        assert_eq!(
            Direction::NorthWest.long_keys(),
            &[KEY_NORTH, KEY_WEST][..],
            "a diagonal is two components joined, not a third word (BlockPosUtil.java:948-951)"
        );
        assert_eq!(Direction::NorthWest.long_joined(), "com.minecolonies.coremod.gui.direction.north/com.minecolonies.coremod.gui.direction.west");
        assert_eq!(Direction::North.long_joined(), KEY_NORTH);
        assert_eq!(Direction::Same.long_keys(), &[KEY_EXACT][..]);
    }

    #[test]
    fn the_boundaries_are_the_ones_java_writes_and_not_eight_forty_five_degree_sectors() {
        // `:903-934`, one line per boundary, both sides of each.
        let cases = [
            (0, Direction::North),
            (21, Direction::North),
            (22, Direction::North),
            (23, Direction::NorthWest),
            (66, Direction::NorthWest),
            (67, Direction::West),
            (90, Direction::West),
            (112, Direction::West),
            (113, Direction::SouthWest),
            (156, Direction::SouthWest),
            (157, Direction::South),
            (180, Direction::South),
            (202, Direction::South),
            (203, Direction::SouthEast),
            (246, Direction::SouthEast),
            (247, Direction::East),
            (270, Direction::East),
            (292, Direction::East),
            (293, Direction::NorthEast),
            (337, Direction::NorthEast),
            (338, Direction::North),
            (359, Direction::North),
        ];
        for (degree, expected) in cases {
            assert_eq!(from_degrees(degree), expected, "{degree} degrees");
        }
        // The six boundaries belong to the **wide** buckets, which Java closes on
        // both ends (`:909-930`: `>= 67 && <= 112`, `>= 157 && <= 202`,
        // `>= 247 && <= 292`), while the three diagonals are open (`:907`, `:915`,
        // `:923`). So 112 is `WEST` and 113 is not, 157 is `SOUTH` and 156 is not.
        for (degree, expected) in [
            (67, Direction::West),
            (112, Direction::West),
            (157, Direction::South),
            (202, Direction::South),
            (247, Direction::East),
            (292, Direction::East),
        ] {
            assert_eq!(from_degrees(degree), expected, "{degree} belongs to the closed bucket");
            assert!(
                from_degrees(degree - 1) != expected || from_degrees(degree + 1) != expected,
                "{degree} is only a boundary if one neighbour is in another bucket"
            );
        }
        // A wide bucket is closed at *both* ends, so its **last** degree answers
        // the same as the one before it — 111/112 WEST, 201/202 SOUTH, 291/292
        // EAST (`:911-913`, `:919-921`, `:927-929`). Its **first** degree is where
        // the diagonal before it stops: 66 is NORTH_WEST and 67 is WEST, 156 is
        // SOUTH_WEST and 157 is SOUTH, 246 is SOUTH_EAST and 247 is EAST
        // (`:915` closes SOUTH_WEST at 156, `:919` opens SOUTH at 157).
        assert_eq!(from_degrees(111), from_degrees(112));
        assert_eq!(from_degrees(201), from_degrees(202));
        assert_eq!(from_degrees(291), from_degrees(292));
        assert_ne!(from_degrees(66), from_degrees(67));
        assert_ne!(
            from_degrees(156),
            from_degrees(157),
            "BlockPosUtil.java:915 — `degree > 112 && degree < 157` stops at 156"
        );
        assert_ne!(from_degrees(246), from_degrees(247));
        // ... and three boundaries are open on both sides: the diagonal starts at
        // 23, 113 and 293, one degree after the wide bucket ended.
        assert_ne!(from_degrees(22), from_degrees(23));
        assert_ne!(from_degrees(112), from_degrees(113));
        assert_ne!(from_degrees(292), from_degrees(293));
    }

    #[test]
    fn a_hut_straight_above_or_below_the_town_hall_is_not_north() {
        let hall = [10, 64, 10];
        assert_eq!(calc_direction(hall, [10, 70, 10]), Direction::Up, ":879-884");
        assert_eq!(calc_direction(hall, [10, 60, 10]), Direction::Down, ":885-888");
        assert_eq!(calc_direction(hall, [10, 64, 10]), Direction::Same, ":890-892");
        // One block of horizontal offset leaves the column and the angle decides.
        assert_ne!(calc_direction(hall, [10, 100, 11]), Direction::Same);
    }

    #[test]
    fn the_angle_is_measured_from_the_centre_with_java_s_argument_order() {
        let hall = [0, 64, 0];
        // xDiff = 0 - 10 = -10, zDiff = 0: atan2(-10, 0) = -90, +360 = 270, EAST.
        assert_eq!(degrees(hall, [10, 64, 0]), 270);
        assert_eq!(calc_direction(hall, [10, 64, 0]), Direction::East);
        // xDiff = 0, zDiff = 0 - 10 = -10: atan2(0, -10) = 180, SOUTH.
        assert_eq!(degrees(hall, [0, 64, 10]), 180);
        assert_eq!(calc_direction(hall, [0, 64, 10]), Direction::South);
        // xDiff = 10, zDiff = 0: atan2(10, 0) = 90, WEST.
        assert_eq!(calc_direction(hall, [-10, 64, 0]), Direction::West);
        // xDiff = 0, zDiff = 10: atan2(0, 10) = 0, NORTH.
        assert_eq!(calc_direction(hall, [0, 64, -10]), Direction::North);
        // A negative angle is normalised into [0, 360) before the fold (`:898-901`).
        assert!((0..360).contains(&degrees(hall, [3, 64, -7])));
    }
}
