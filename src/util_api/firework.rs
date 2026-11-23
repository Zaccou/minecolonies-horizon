//! `FireworkUtils`: the explosions a finished building fires, and a colour 16th of
//! the palette never gets.
//!
//! Java reference: `api/util/FireworkUtils.java` (103 lines). A colony celebrates a
//! finished build request by firing four rockets, one at each corner of the
//! building's box (`:41-47`), each carrying a random stack of explosions (`:71-102`).
//!
//! # What is a decision, what is the world, and what is vanilla's data
//!
//! | Part | Java | Here |
//! | --- | --- | --- |
//! | the four corners, **all at the top of the box** | `:43-46` | [`corner_positions`] |
//! | one rocket only if the sky is visible | `:58` | a caller's predicate, see below |
//! | what one explosion is made of | `:80-97` | [`explosion`] |
//! | which colours a firework can be | `DyeColor.getFireworkColor()` | **not ported**: vanilla data |
//!
//! The sky check (`world.canSeeSky(position)`, `:58`) and the rocket itself
//! (`FireworkRocketEntity`, `:60-61`) need a level and an entity spawn; they are the
//! caller's. What this file answers is *where* the four corners are and *what* goes
//! in the rocket.
//!
//! # The bug worth keeping: `nextInt(15)` over a sixteen-colour list
//!
//! ```java
//! final List<Integer> dyeColors = Arrays.stream(DyeColor.values())
//!     .map(DyeColor::getFireworkColor).collect(Collectors.toList());   // 16 colours
//! …
//! colors[ia] = dyeColors.get(rand.nextInt(15));                        // :93 — 15, not 16
//! ```
//!
//! `DyeColor` has sixteen values and `nextInt(15)` answers `0..14`, so the **last**
//! colour — black, by `DyeColor`'s declaration order — is never picked for a
//! firework. `minecolonies` fireworks are therefore never black in any explosion.
//! The port keeps the bound at 15 and says so, because a mod that "fixed" it to 16
//! would produce a different firework from the same seed.
//!
//! The colour table itself is **vanilla's** (`DyeColor.getFireworkColor()`), so it is
//! not copied here: [`Explosion::colours`] holds **indices** into that table, and the
//! names are already listed once, in declaration order, by
//! [`crate::ui_window_01::banner::DYES`].
//!
//! # The random numbers are the caller's
//!
//! Java allocates a **fresh** `new Random()` per rocket (`:73`), so two rockets fired
//! in the same tick are independent and the sequence is not reproducible. A rule that
//! hid a generator would be neither; [`explosion`] takes `next_int(bound) -> i32` —
//! Java's `rand.nextInt(bound)` — and refuses a number outside `0..bound`, which is
//! a caller's bug rather than a seed's.

/// A firework can be one of five shapes,
/// `explosionTag.putInt(TAG_TYPE, rand.nextInt(5))` (`FireworkUtils.java:86`).
pub const TYPE_BOUND: i32 = 5;

/// A flicker is one of two answers, `rand.nextInt(2) == 0`
/// (`FireworkUtils.java:84`). The same bound serves the trail (`:85`), which is why
/// there is one constant and not two.
pub const FLICKER_BOUND: i32 = 2;

/// An explosion has between one and three colours,
/// `rand.nextInt(3) + 1` (`FireworkUtils.java:88`).
pub const COLOUR_COUNT_BOUND: i32 = 3;

/// Which colour is drawn, `dyeColors.get(rand.nextInt(15))`
/// (`FireworkUtils.java:93`). **Fifteen**, see
/// the module docs: the sixteenth dye is unreachable.
pub const COLOUR_INDEX_BOUND: i32 = 15;

/// How many colours the vanilla table has — `DyeColor.values().length`
/// (`FireworkUtils.java:78`), and
/// the length of [`crate::ui_window_01::banner::DYES`].
pub const DYE_COLOURS: usize = 16;

/// A rocket the caller should spawn, and why it might not: the sky test at `:58`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: one position, one reason it may be skipped
pub struct Rocket {
    /// Where the rocket is fired from.
    pub position: [i32; 3],
    /// Whether the caller saw the sky above it — `world.canSeeSky(position)`
    /// (`:58`). A rocket is only spawned when this is true.
    pub sees_sky: bool,
}

/// The four corners of a box, **all at its top** — `spawnFireworksAtAABBCorners`
/// (`FireworkUtils.java:43-46`).
///
/// ```java
/// fireRocket(world, new BlockPos(B.x, B.y, B.z), explosionLevel);
/// fireRocket(world, new BlockPos(B.x, B.y, A.z), explosionLevel);
/// fireRocket(world, new BlockPos(A.x, B.y, B.z), explosionLevel);
/// fireRocket(world, new BlockPos(A.x, B.y, A.z), explosionLevel);
/// ```
///
/// Four `B.y`s: every corner is at the **maximum** y of the box, not at the corner's
/// own height, so a building on a slope fires all four rockets from its highest
/// block. `a` is the minimum corner and `b` the maximum. The order is Java's,
/// which matters only for a caller that logs them.
pub fn corner_positions(a: [i32; 3], b: [i32; 3]) -> [[i32; 3]; 4] {
    [
        [b[0], b[1], b[2]],
        [b[0], b[1], a[2]],
        [a[0], b[1], b[2]],
        [a[0], b[1], a[2]],
    ]
}

/// The four corners with their sky test, in one call: what `spawnFireworksAtAABBCorners`
/// walks (`:41-47`) with `fireRocket`'s own guard (`:58`).
///
/// `sees_sky` is the caller's answer for each position, asked in the order the
/// corners are returned.
pub fn rockets<F>(a: [i32; 3], b: [i32; 3], mut sees_sky: F) -> [Rocket; 4]
where
    F: FnMut([i32; 3]) -> bool,
{
    corner_positions(a, b).map(|position| Rocket {
        position,
        sees_sky: sees_sky(position),
    })
}

/// One explosion's data — the compound `genFireworkItemStack` writes per iteration
/// (`FireworkUtils.java:80-97`): `{flicker, trail, type, colors[]}`.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the four keys one explosion compound holds
pub struct Explosion {
    /// `TAG_FLICKER`, `rand.nextInt(2) == 0` (`:84`).
    pub flicker: bool,
    /// `TAG_TRAIL`, `rand.nextInt(2) == 0` (`:85`).
    pub trail: bool,
    /// `TAG_TYPE`, `rand.nextInt(5)` (`:86`): the shape, `0..5`.
    pub kind: i32,
    /// `TAG_COLORS`, one to three indices into the dye table (`:88-95`), each
    /// `0..15` — the sixteenth dye is unreachable, see the module docs.
    pub colours: Vec<u8>,
}

/// A number the caller's generator gave that Java's `Random` could not have —
/// `nextInt(bound)` answers `0..bound` and nothing else.
// exhaustive: one rule, one reason
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FireworkRefusal {
    /// `value` was drawn against `bound` and is outside `0..bound`.
    OutOfRange {
        /// The bound the draw was made against.
        bound: i32,
        /// What the generator answered.
        value: i32,
    },
}

impl FireworkRefusal {
    /// One line a caller can log.
    pub fn reason(&self) -> String {
        match self {
            FireworkRefusal::OutOfRange { bound, value } => {
                format!("{value} is not an index below {bound}")
            }
        }
    }
}

/// One `rand.nextInt(bound)`, with the range checked.
fn draw<F>(next_int: &mut F, bound: i32) -> Result<i32, FireworkRefusal>
where
    F: FnMut(i32) -> i32,
{
    let value = next_int(bound);
    if value < 0 || value >= bound {
        return Err(FireworkRefusal::OutOfRange { bound, value });
    }
    Ok(value)
}

/// One explosion, drawing in Java's order — `genFireworkItemStack`'s loop body
/// (`:80-97`).
///
/// The order is the contract: **flicker, trail, type, colour count, then one draw per
/// colour** (`:84`, `:85`, `:86`, `:88`, `:93`). A caller that feeds a recorded
/// sequence and swaps two draws produces a different firework, which is why the tests
/// check the order and not only the ranges.
pub fn explosion<F>(mut next_int: F) -> Result<Explosion, FireworkRefusal>
where
    F: FnMut(i32) -> i32,
{
    let flicker = draw(&mut next_int, FLICKER_BOUND)? == 0;
    let trail = draw(&mut next_int, FLICKER_BOUND)? == 0;
    let kind = draw(&mut next_int, TYPE_BOUND)?;
    let count = draw(&mut next_int, COLOUR_COUNT_BOUND)? + 1;
    let mut colours = Vec::with_capacity(count as usize);
    for _ in 0..count {
        colours.push(draw(&mut next_int, COLOUR_INDEX_BOUND)? as u8);
    }
    Ok(Explosion {
        flicker,
        trail,
        kind,
        colours,
    })
}

/// The whole rocket: `explosionAmount` explosions — the `for` loop of
/// `genFireworkItemStack` (`:80-97`).
///
/// A negative amount is no explosion at all, which is what Java's loop does too (it
/// never runs).
pub fn explosions<F>(amount: i32, next_int: F) -> Result<Vec<Explosion>, FireworkRefusal>
where
    F: FnMut(i32) -> i32,
{
    let mut next_int = next_int;
    let mut all = Vec::new();
    for _ in 0..amount.max(0) {
        all.push(explosion(&mut next_int)?);
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A generator that replays a fixed sequence, and panics if it is asked more
    /// times than it has answers — which is how the draw **order** is checked.
    fn scripted(values: &[i32]) -> impl FnMut(i32) -> i32 + '_ {
        let mut index = 0;
        move |_bound| {
            let value = values[index];
            index += 1;
            value
        }
    }

    /// The four corners are the top of the box, in Java's order (`:43-46`).
    #[test]
    fn the_four_corners_are_at_the_top_of_the_box() {
        let a = [10, 64, -20];
        let b = [13, 70, -17];
        assert_eq!(
            corner_positions(a, b),
            [
                [13, 70, -17],
                [13, 70, -20],
                [10, 70, -17],
                [10, 70, -20],
            ]
        );
        // Every corner carries b.y, never a.y.
        for corner in corner_positions(a, b) {
            assert_eq!(corner[1], b[1]);
            assert!(corner[0] == a[0] || corner[0] == b[0]);
            assert!(corner[2] == a[2] || corner[2] == b[2]);
        }
    }

    /// The sky test is the caller's, and it is carried, not applied: a caller that
    /// spawns only the `sees_sky` rockets gets Java's four positions.
    #[test]
    fn the_sky_test_is_carried_per_corner() {
        let rockets = rockets([0, 64, 0], [1, 65, 1], |position| position[2] == 1);
        assert_eq!(rockets.len(), 4);
        assert_eq!(rockets[0].position, [1, 65, 1]);
        assert!(rockets[0].sees_sky);
        assert_eq!(rockets[1].position, [1, 65, 0]);
        assert!(!rockets[1].sees_sky);
        assert_eq!(rockets.iter().filter(|rocket| rocket.sees_sky).count(), 2);
    }

    /// One explosion, drawn in Java's order: flicker, trail, type, count, colours.
    #[test]
    fn one_explosion_draws_in_javas_order() {
        // flicker=0 → true, trail=1 → false, type=4, count drawn 2 → three colours.
        let explosion = explosion(scripted(&[0, 1, 4, 2, 3, 7, 14])).expect("all in range");
        assert_eq!(
            explosion,
            Explosion {
                flicker: true,
                trail: false,
                kind: 4,
                colours: vec![3, 7, 14],
            }
        );
    }

    /// One colour is the minimum and three the maximum (`:88`).
    #[test]
    fn an_explosion_has_one_to_three_colours() {
        let one = explosion(scripted(&[1, 1, 0, 0, 5])).expect("all in range");
        assert_eq!(one.colours, vec![5]);
        assert!(!one.flicker);
        assert!(!one.trail);
        assert_eq!(one.kind, 0);

        let three = explosion(scripted(&[0, 0, 2, 2, 0, 1, 2])).expect("all in range");
        assert_eq!(three.colours, vec![0, 1, 2]);
        assert_eq!(three.kind, 2);
    }

    /// The colour bound is fifteen: index 15 is never asked for, so black is never
    /// drawn (`:93`).
    #[test]
    fn the_colour_bound_is_fifteen_and_never_sixteen() {
        let mut bounds: Vec<i32> = Vec::new();
        let mut values = [0, 0, 0, 0, 14].into_iter();
        let explosion = explosion(|bound| {
            bounds.push(bound);
            values.next().unwrap_or(0)
        })
        .expect("all in range");
        assert_eq!(bounds, vec![2, 2, 5, 3, 15]);
        assert_eq!(explosion.colours, vec![14]);
        assert_eq!(COLOUR_INDEX_BOUND, 15);
        assert_eq!(COLOUR_INDEX_BOUND as usize, DYE_COLOURS - 1);
        assert_eq!(crate::ui_window_01::banner::DYES.len(), DYE_COLOURS);
        // The last name of that table is the one that can never be drawn.
        assert_eq!(
            crate::ui_window_01::banner::DYES[DYE_COLOURS - 1],
            "black"
        );
    }

    /// A bound of fifteen means a value of fifteen is refused, and a negative one
    /// too — a caller's generator answered something `Random` cannot.
    #[test]
    fn a_draw_outside_the_bound_is_refused() {
        let refusal = explosion(scripted(&[0, 0, 0, 0, 15])).err();
        assert_eq!(
            refusal,
            Some(FireworkRefusal::OutOfRange {
                bound: 15,
                value: 15,
            })
        );
        assert_eq!(
            refusal.map(|r| r.reason()).as_deref(),
            Some("15 is not an index below 15")
        );

        assert_eq!(
            explosion(scripted(&[2])).err(),
            Some(FireworkRefusal::OutOfRange { bound: 2, value: 2 })
        );
        assert_eq!(
            explosion(scripted(&[-1])).err(),
            Some(FireworkRefusal::OutOfRange { bound: 2, value: -1 })
        );
        // A type of five is exact (`nextInt(5)` is 0..5).
        assert_eq!(
            explosion(scripted(&[0, 0, 5])).err(),
            Some(FireworkRefusal::OutOfRange {
                bound: TYPE_BOUND,
                value: 5,
            })
        );
    }

    /// The rocket's count comes from the caller, and a negative one is no explosion
    /// — Java's loop never runs (`:80`).
    #[test]
    fn the_number_of_explosions_is_the_callers_and_zero_is_valid() {
        assert_eq!(explosions(0, scripted(&[])), Ok(vec![]));
        assert_eq!(explosions(-3, scripted(&[])), Ok(vec![]));

        let two = explosions(2, scripted(&[0, 0, 1, 0, 4, 1, 1, 2, 0, 9])).expect("in range");
        assert_eq!(two.len(), 2);
        assert_eq!(two[0].kind, 1);
        assert_eq!(two[0].colours, vec![4]);
        assert_eq!(two[1].kind, 2);
        assert_eq!(two[1].colours, vec![9]);
    }

    /// The question a caller actually asks: which of the four rockets to spawn.
    #[test]
    fn the_rockets_to_spawn_are_the_ones_under_open_sky() {
        let a = [0, 64, 0];
        let b = [3, 66, 3];
        // Only the two corners at z = 3 see the sky.
        let four = rockets(a, b, |position| position[2] == 3);
        let spawned: Vec<[i32; 3]> = four
            .iter()
            .filter(|rocket| rocket.sees_sky)
            .map(|rocket| rocket.position)
            .collect();
        assert_eq!(spawned, vec![[3, 66, 3], [0, 66, 3]]);
        // A roof over everything spawns nothing, which is Java's `if`.
        let none = rockets(a, b, |_| false);
        assert!(none.iter().all(|rocket| !rocket.sees_sky));
    }
}
