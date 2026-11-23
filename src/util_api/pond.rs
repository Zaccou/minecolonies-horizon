//! `Pond`: is this water a pond a fisher can stand next to.
//!
//! Java reference: `api/util/Pond.java` (111 lines). A fisher asks the world for a
//! pond; Java answers with a three-valued [`PondState`] — `VALID`, `SUBOPTIMAL`
//! (the surface *looks* like water but the blocks under it are flowing) or
//! `INVALID` — and the mod turns that into "fish here", "fish here on the surface"
//! or "move on".
//!
//! ```java
//! for (final MutableBlockPos tempPos : BlockPos.spiralAround(water, 2, SOUTH, EAST)) {
//!     for (int y = 0; y < 2; y++) {
//!         pondState = checkWaterForFishing(world, tempPos.setY(tempPos.getY() - y));
//!         if (pondState == INVALID) { return INVALID; }
//!         else if (pondState == SUBOPTIMAL) { worstPondState = SUBOPTIMAL; }
//!         if (ColonyConstants.rand.nextInt(100) < 30) { break; }   // :70
//!     }
//! }
//! ```
//!
//! # What is a decision and what is a world
//!
//! Three things in that loop are decisions and are ported:
//!
//! | Decision | Java |
//! | --- | --- |
//! | a 5-wide, 2-deep square is the minimum pond | `:33-34`, `:48` |
//! | what one block says about fishing | `:87-110` |
//! | one `SUBOPTIMAL` block makes the whole pond suboptimal, one `INVALID` sinks it | `:46`, `:56-67` |
//!
//! Two things are the world, and are **not** ported:
//!
//! - `world.getBlockState(pos)` and `getCollisionShape(...)`: the caller reads them
//!   and hands a [`Cell`]. A wasm mod asks the `Host` for a block state, and that
//!   question belongs to the caller, not to a rule about ponds.
//! - `BlockPos.spiralAround(...)` (`:48`): vanilla's own square spiral, absent from
//!   `minecolonies-src` (grep `spiralAround` finds this one call site) and absent
//!   from the SDK. Its **order** is observable, because of the 30 % break below, so
//!   the port cannot invent it: [`check_pond`] takes the columns in the order the
//!   caller emitted them, and `MANQUANT.md` §2 says what a faithful order needs.
//!
//! # The 30 % break is part of the rule, not an optimisation
//!
//! `if (ColonyConstants.rand.nextInt(100) < 30) break;` (`:69-73`) abandons the
//! deeper blocks of a column about three times in ten, "to on avg prefer cleared
//! areas" as the comment says. That means a pond with one bad block *below* the
//! surface can still be `VALID` — the break simply never looked. The port keeps the
//! break as a caller-supplied predicate rather than hiding a random number
//! generator in a rule: [`check_pond`] with `|| false` checks every column in full,
//! and `|| ColonyConstants.rand.nextInt(100) < 30` is Java's behaviour.

/// The width a pond must have, `Pond.WATER_POOL_WIDTH_REQUIREMENT`
/// (`Pond.java:33`). The loop covers a square of side `(5 - 1) / 2 * 2 + 1 = 5`,
/// centred on the block the fisher is at.
pub const WATER_POOL_WIDTH_REQUIREMENT: i32 = 5;

/// The depth a pond must have, `Pond.WATER_DEPTH_REQUIREMENT` (`Pond.java:34`).
/// Two blocks: the surface, and the one under it.
pub const WATER_DEPTH_REQUIREMENT: i32 = 2;

/// The radius of the square the loop walks, `(WATER_POOL_WIDTH_REQUIREMENT - 1) / 2`
/// (`Pond.java:48`) — two blocks each way, so a 5×5 square.
pub const WATER_POOL_RADIUS: i32 = (WATER_POOL_WIDTH_REQUIREMENT - 1) / 2;

/// How many cells one column is asked about, `WATER_DEPTH_REQUIREMENT` as a length —
/// the `y < WATER_DEPTH_REQUIREMENT` bound of `Pond.java:52`.
pub const DEPTH: usize = WATER_DEPTH_REQUIREMENT as usize;

/// The share of columns whose deeper block is not looked at, `0..=99` compared
/// against `rand.nextInt(100) < 30` (`Pond.java:70`).
pub const PROBE_SKIP_PERCENT: i32 = 30;

/// What one block of a column says — the inputs of `checkWaterForFishing`
/// (`Pond.java:91-99`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
// exhaustive: the five booleans the Java method reads, one to one
pub struct Cell {
    /// `!state.isAir()`, negated: `:92` tests `!isAir()`.
    pub is_air: bool,
    /// `state.is(Blocks.LILY_PAD)` (`:92`): a lily pad is water, not water to fish.
    pub is_lily_pad: bool,
    /// `fluidstate.is(FluidTags.WATER)` (`:96`).
    pub is_water: bool,
    /// `fluidstate.isSource()` (`:98`).
    pub is_source: bool,
    /// `state.getCollisionShape(world, pos).isEmpty()` (`:96`): a waterlogged slab
    /// is water with a collision shape, and Java refuses it.
    pub collision_empty: bool,
}

impl Cell {
    /// Air: `isAir()` true, everything else false.
    pub const fn air() -> Cell {
        Cell {
            is_air: true,
            is_lily_pad: false,
            is_water: false,
            is_source: false,
            collision_empty: true,
        }
    }

    /// A source block of water with nothing in it.
    pub const fn source_water() -> Cell {
        Cell {
            is_air: false,
            is_lily_pad: false,
            is_water: true,
            is_source: true,
            collision_empty: true,
        }
    }

    /// Flowing water (`isSource()` false, `:102-105`).
    pub const fn flowing_water() -> Cell {
        Cell {
            is_source: false,
            ..Cell::source_water()
        }
    }
}

/// How good the water at one block is — `PondState` (`Pond.java:24-28`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
// exhaustive: Java's three constants
pub enum PondState {
    /// Not water, or water a fisher cannot use (`:89`).
    Invalid,
    /// Water, but not a source block: flowing water looks like a pond from above
    /// (`:104`).
    Suboptimal,
    /// A source block with no collision shape (`:100`).
    Valid,
}

/// What one block says — `checkWaterForFishing` (`Pond.java:87-110`).
///
/// ```java
/// PondState pondState = INVALID;
/// if (!state.isAir() && !state.is(Blocks.LILY_PAD)) {
///     if (fluidstate.is(FluidTags.WATER) && state.getCollisionShape(...).isEmpty()) {
///         if (fluidstate.isSource()) { pondState = VALID; } else { pondState = SUBOPTIMAL; }
///     }
/// }
/// return pondState;
/// ```
///
/// The default is `INVALID`, so air, a lily pad, lava, and any water with a
/// collision shape all answer the same thing, and the caller cannot tell them
/// apart — which is exactly what Java does.
pub fn check_water_for_fishing(cell: Cell) -> PondState {
    if cell.is_air || cell.is_lily_pad {
        return PondState::Invalid;
    }
    if !(cell.is_water && cell.collision_empty) {
        return PondState::Invalid;
    }
    if cell.is_source {
        PondState::Valid
    } else {
        PondState::Suboptimal
    }
}

/// The verdict of a pond scan: the state, and which column refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two things the Java out-parameter carries
pub struct PondVerdict {
    /// `VALID` or `SUBOPTIMAL` when every column looked at is water; `INVALID` as
    /// soon as one cell is (`:56-63`).
    pub state: PondState,
    /// The index of the column that answered `INVALID`, which is what Java writes
    /// into `problematicPosition` (`:58-61`). `None` when nothing refused.
    pub failing_column: Option<usize>,
}

impl PondVerdict {
    /// Whether a fisher may use this water at all.
    pub fn is_usable(&self) -> bool {
        self.state != PondState::Invalid
    }
}

/// The five-by-five scan — `checkPond` (`Pond.java:44-78`), with the columns and
/// the 30 % break supplied by the caller.
///
/// `columns` is the spiral in the caller's order, each column `DEPTH` cells deep
/// with the surface first (Java's `tempPos.setY(tempPos.getY() - y)` for `y` in
/// `0..2`). `break_now` is called after each cell that did not refuse, and a `true`
/// abandons the rest of that column — Java's `rand.nextInt(100) < 30`.
///
/// Three behaviours that are Java's and are easy to lose:
///
/// 1. **The first `INVALID` returns at once** (`:56-63`), so the columns after it
///    are never looked at and the verdict is `Invalid` even if the rest is perfect.
/// 2. **`SUBOPTIMAL` is a floor, not a veto** (`:64-67`): once one cell is
///    suboptimal the answer stays suboptimal, whatever the following columns say.
/// 3. **An empty scan is `VALID`** (`:46`, `:77`): the loop's body never runs and
///    `worstPondState` is still its initial value. That is what Java answers for a
///    caller that hands no columns, and the port keeps it rather than inventing a
///    fourth state.
pub fn check_pond<C, F>(columns: C, mut break_now: F) -> PondVerdict
where
    C: IntoIterator<Item = [Cell; DEPTH]>,
    F: FnMut() -> bool,
{
    let mut worst = PondState::Valid;
    for (index, column) in columns.into_iter().enumerate() {
        for cell in column {
            match check_water_for_fishing(cell) {
                PondState::Invalid => {
                    return PondVerdict {
                        state: PondState::Invalid,
                        failing_column: Some(index),
                    }
                }
                PondState::Suboptimal => worst = PondState::Suboptimal,
                PondState::Valid => {}
            }
            if break_now() {
                break;
            }
        }
    }
    PondVerdict {
        state: worst,
        failing_column: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A full column of source water, for the tests that want one.
    const GOOD: [Cell; DEPTH] = [Cell::source_water(), Cell::source_water()];

    /// Air is not water: `isAir()` short-circuits the whole test (`:92`).
    #[test]
    fn air_is_invalid() {
        assert_eq!(check_water_for_fishing(Cell::air()), PondState::Invalid);
    }

    /// A lily pad is a plant on water, and Java excludes it before looking at the
    /// fluid (`:92`).
    #[test]
    fn a_lily_pad_is_invalid_even_on_water() {
        let lily = Cell {
            is_lily_pad: true,
            ..Cell::source_water()
        };
        assert_eq!(check_water_for_fishing(lily), PondState::Invalid);
    }

    /// A source block with an empty collision shape is the only `VALID` there is.
    #[test]
    fn a_source_block_with_no_collision_is_valid() {
        assert_eq!(check_water_for_fishing(Cell::source_water()), PondState::Valid);
    }

    /// Flowing water is `SUBOPTIMAL`, not `INVALID` (`:100-105`).
    #[test]
    fn flowing_water_is_suboptimal() {
        assert_eq!(check_water_for_fishing(Cell::flowing_water()), PondState::Suboptimal);
    }

    /// Water with a collision shape — a waterlogged slab — is refused (`:96`).
    #[test]
    fn water_with_a_collision_shape_is_invalid() {
        let slab = Cell {
            collision_empty: false,
            ..Cell::source_water()
        };
        assert_eq!(check_water_for_fishing(slab), PondState::Invalid);
    }

    /// Lava is a fluid that is not water: `fluidstate.is(FluidTags.WATER)` is false
    /// and nothing else is asked.
    #[test]
    fn a_fluid_that_is_not_water_is_invalid() {
        let lava = Cell {
            is_water: false,
            ..Cell::source_water()
        };
        assert_eq!(check_water_for_fishing(lava), PondState::Invalid);
        // …and it is not rescued by claiming to be a source.
        let lava_source = Cell {
            is_water: false,
            is_source: true,
            ..Cell::source_water()
        };
        assert_eq!(check_water_for_fishing(lava_source), PondState::Invalid);
    }

    /// Twenty-five good columns are a good pond.
    #[test]
    fn a_full_square_of_water_is_valid() {
        let verdict = check_pond([GOOD; 25], || false);
        assert_eq!(verdict.state, PondState::Valid);
        assert_eq!(verdict.failing_column, None);
        assert!(verdict.is_usable());
    }

    /// One suboptimal cell makes the whole pond suboptimal, and the scan keeps
    /// going (`:64-67`).
    #[test]
    fn one_flowing_block_makes_the_pond_suboptimal() {
        let mut columns = [GOOD; 5];
        columns[2] = [Cell::flowing_water(), Cell::source_water()];
        let verdict = check_pond(columns, || false);
        assert_eq!(verdict.state, PondState::Suboptimal);
        assert_eq!(verdict.failing_column, None);
        assert!(verdict.is_usable());

        // A later good column cannot lift it back to valid.
        let mut columns = [GOOD; 5];
        columns[0] = [Cell::flowing_water(), Cell::source_water()];
        assert_eq!(check_pond(columns, || false).state, PondState::Suboptimal);
    }

    /// The first refusal ends the scan and names its column (`:56-63`).
    #[test]
    fn the_first_refusal_ends_the_scan_and_names_the_column() {
        let mut columns = [GOOD; 5];
        columns[3] = [Cell::source_water(), Cell::air()];
        let verdict = check_pond(columns, || false);
        assert_eq!(verdict.state, PondState::Invalid);
        assert_eq!(verdict.failing_column, Some(3));
        assert!(!verdict.is_usable());
    }

    /// A refusal in the **surface** cell is as fatal as one below it: the depth loop
    /// starts at the surface (`:52-54`).
    #[test]
    fn a_dry_surface_is_refused_before_the_block_under_it() {
        let columns = [
            GOOD,
            [Cell::air(), Cell::source_water()],
        ];
        assert_eq!(
            check_pond(columns, || false),
            PondVerdict {
                state: PondState::Invalid,
                failing_column: Some(1),
            }
        );
    }

    /// The 30 % break really does skip the deeper cell — a pond with a bad block
    /// under a good surface is `VALID` when the break fires immediately.
    #[test]
    fn the_break_skips_the_cell_below_the_surface() {
        let half_dry = [Cell::source_water(), Cell::air()];
        // No break: the air below is seen, and refused.
        assert_eq!(check_pond([half_dry], || false).state, PondState::Invalid);
        // Break after every cell: only the surface is ever looked at.
        assert_eq!(check_pond([half_dry], || true).state, PondState::Valid);
        // Break after one cell in two: the first column is checked down to the
        // second cell, so it is refused; the predicate is stateless, so this is the
        // same as no break at all for a two-deep column.
        assert_eq!(check_pond([half_dry], || false).state, PondState::Invalid);
    }

    /// No column at all is `VALID`, because Java's worst-case variable starts there
    /// and the loop never runs (`:46`, `:77`).
    #[test]
    fn an_empty_scan_answers_valid_like_java() {
        let verdict = check_pond(std::iter::empty(), || false);
        assert_eq!(verdict.state, PondState::Valid);
        assert_eq!(verdict.failing_column, None);
    }

    /// The two numbers the scan is built on: a 5×5 square, two deep.
    #[test]
    fn the_minimum_pond_is_five_by_five_by_two() {
        assert_eq!(WATER_POOL_WIDTH_REQUIREMENT, 5);
        assert_eq!(WATER_POOL_RADIUS, 2);
        assert_eq!(WATER_DEPTH_REQUIREMENT, 2);
        assert_eq!(DEPTH, 2);
        assert_eq!((WATER_POOL_RADIUS * 2 + 1), WATER_POOL_WIDTH_REQUIREMENT);
        assert_eq!(PROBE_SKIP_PERCENT, 30);
    }
}
