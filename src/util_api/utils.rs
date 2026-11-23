//! `Utils`: the four pieces of arithmetic a screen, a flag field and a file name
//! have in common.
//!
//! Java reference: `api/util/Utils.java` (220 lines). It holds five things; this
//! file takes four and names the fifth's home:
//!
//! | Rule | Java | Here |
//! | --- | --- | --- |
//! | a count as `1.2k`, `13k`, `1M` | `:178-192` | [`format`] |
//! | four bit operations on a `long` flag field | `:107-158` | [`mask`], [`test_flag`], [`set_flag`], [`unset_flag`], [`toggle_flag`] |
//! | the level a blueprint's file name ends with | `:199-219` | [`blueprint_level`] |
//! | a path split on whichever separator it uses | `:75-82`, `:90-98` | [`split_path`], [`resolve_path`] |
//! | a world scan for one block | `:52-68` | [`block_in_range`], with the cell read as a closure |
//!
//! # Three details that are the whole point
//!
//! **`format` is a logarithm done with integer division.** `divideBy / 10` is one
//! digit finer than the suffix's factor, so `1 200` floors to `1200 / 100 = 12`
//! (`Utils.java:189`) and the decimal test `12 / 10d = 1.2 != 12 / 10 = 1` (`:190`)
//! answers `1.2k`. `1 250` floors to the **same** `12` — integer division, not
//! rounding — so it prints `1.2k` as well, and that is the trap: a printed number
//! part is always **below ten** when it carries a decimal, because the branch only
//! runs for `truncated < 100`. The other half of that test is what keeps
//! `12 500 000` from printing `125 / 10d = 12.5`: above three digits the decimal is
//! dropped, so it answers `12M`, and `999 999` answers `999k`, never `1000k`.
//!
//! **`blueprint_level` reads one character.** `Pattern.compile("[0-9]$")` matches
//! a single trailing digit, so a file called `house12.blueprint` is a **level 2**
//! and not a level 12. That is not a port bug; it is what the mod does, and a
//! building called `barracks12` would be read as level 2 by Java too.
//!
//! **Java's `String.split` drops trailing empty strings but an empty input is one
//! empty string.** `/a/b/` splits into three parts, not four; `/` splits into
//! **none**; `""` splits into one empty part. [`split_path`] reproduces that table
//! because `HutPlacementHandler.java:81-83` takes `elements[elements.length - 1]`
//! and an off-by-one there renames every blueprint path.

// ---------------------------------------------------------------- format ----

/// The suffix table of `Utils.format` (`Utils.java:24-32`), ascending by factor:
/// `k`, `M`, `G`, `T`, `P`, `E` — a thousand, then powers of a thousand.
///
/// `P` for peta and `E` for exa: the table goes eight powers past a thousand
/// because a colony's `blocks_placed` counter is a `long` and a server can run for
/// years.
pub const SUFFIXES: [(i64, &str); 6] = [
    (1_000, "k"),
    (1_000_000, "M"),
    (1_000_000_000, "G"),
    (1_000_000_000_000, "T"),
    (1_000_000_000_000_000, "P"),
    (1_000_000_000_000_000_000, "E"),
];

/// The largest entry whose factor is at most `value`: `suffixes.floorEntry(value)`
/// (`Utils.java:185`). Only called with `value >= 1000`, so the table always has
/// an answer.
fn suffix_for(value: i64) -> (i64, &'static str) {
    let mut found: Option<(i64, &'static str)> = None;
    for &(factor, suffix) in SUFFIXES.iter() {
        if factor <= value {
            found = Some((factor, suffix));
        }
    }
    // Unreachable for value >= 1000; a factor of one is a total function.
    found.unwrap_or((1, ""))
}

/// A count as Java abbreviates it — `Utils.format` (`Utils.java:178-192`).
///
/// Java's three cases, in its order: `Long.MIN_VALUE` (whose negation is itself,
/// `:180-181`), a negative number (formatted positive and prefixed with `-`), and
/// anything under a thousand (printed whole). Above that, the suffix and the
/// decimal test described in the module docs.
///
/// A note on the decimal: Java concatenates a `double`, whose `toString` always
/// writes a fraction (`1.0`, `12.5`). The branch only runs when the fraction is
/// non-zero, so the port's `f64` `Display` — which writes `1.2` for `1.2` — prints
/// the same text.
pub fn format(value: i64) -> String {
    // `Long.MIN_VALUE == -Long.MIN_VALUE`, so Java nudges it by one (`:180-181`).
    if value == i64::MIN {
        return format(i64::MIN + 1);
    }
    if value < 0 {
        return std::format!("-{}", format(-value));
    }
    if value < 1_000 {
        return value.to_string();
    }

    let (divide_by, suffix) = suffix_for(value);
    // The number part times ten (`:189`): integer division, so it floors.
    let truncated = value / (divide_by / 10);
    let has_decimal = truncated < 100 && (truncated as f64 / 10.0) != ((truncated / 10) as f64);
    if has_decimal {
        std::format!("{}{}", truncated as f64 / 10.0, suffix)
    } else {
        std::format!("{}{}", truncated / 10, suffix)
    }
}

// ----------------------------------------------------------------- flags ----

/// The bits of `data` that `flag` also sets: `Utils.mask` (`Utils.java:119-122`).
///
/// Java's `long` is signed and so is this, so the sign bit is a flag like any
/// other; no cast is needed and none would be correct.
pub const fn mask(data: i64, flag: i64) -> i64 {
    data & flag
}

/// Whether **every** bit of `flag` is set in `data` — `Utils.testFlag`
/// (`Utils.java:107-110`).
///
/// The whole of `flag`, not any of it: `test_flag(0b100101, 0b000101)` is `true`
/// and extra bits in `data` are ignored, which is what the Java comment insists on
/// (`:101`).
pub const fn test_flag(data: i64, flag: i64) -> bool {
    mask(data, flag) == flag
}

/// Sets the bits of `flag` in `data` — `Utils.setFlag` (`Utils.java:131-134`).
pub const fn set_flag(data: i64, flag: i64) -> i64 {
    data | flag
}

/// Clears the bits of `flag` in `data` — `Utils.unsetFlag` (`Utils.java:143-146`).
pub const fn unset_flag(data: i64, flag: i64) -> i64 {
    data & !flag
}

/// Flips the bits of `flag` in `data` — `Utils.toggleFlag` (`Utils.java:155-158`).
pub const fn toggle_flag(data: i64, flag: i64) -> i64 {
    data ^ flag
}

/// The suffix a blueprint file carries — the literal `Utils.java:201` hands to
/// `String.replace` — spelled once here because [`blueprint_level`] and every caller
/// that strips it must strip the same string.
pub const BLUEPRINT_SUFFIX: &str = ".blueprint";

// ------------------------------------------------------------- world scan ----

/// Whether any cell of a cube around `centre` holds `block` —
/// `Utils.isBlockInRange` (`Utils.java:52-68`).
///
/// ```java
/// for (int x = posX - range; x < posX + range; x++)
///     for (int z = posZ - range; z < posZ + range; z++)
///         for (int y = posY - range; y < posY + range; y++)
///             if (Objects.equals(world.getBlockState(new BlockPos(x, y, z)).getBlock(), block)) return true;
/// ```
///
/// Three things are easy to misread in that triple loop and all three are kept:
///
/// 1. **The upper bound is exclusive.** A `range` of `1` visits **two** cells per
///    axis (`centre - 1` and `centre`), not three, and the cell at
///    `centre + range` is never looked at. `range` is a *width*, not a radius.
/// 2. **The loop order is x, then z, then y** — not x, y, z. It decides which match
///    is found "first", and a caller that stops at the first hit sees that order.
/// 3. **A zero or negative range finds nothing**: both bounds are `centre + 0`, so
///    the first loop is empty. There is no "check the centre alone" special case.
///
/// The cell is read by the caller's closure, which is the one thing Java gets from
/// the `Level` this port has no handle on: `Some(block_id)` for a cell that holds a
/// block, `None` for one outside the world.
///
/// The bounds wrap instead of panicking: `wrapping_add`/`wrapping_sub` are what
/// Java's `int` arithmetic does at the edge of the world, and a debug-build panic
/// there would be a difference rather than a fix.
pub fn block_in_range<'a, F>(block: &str, centre: [i32; 3], range: i32, mut lookup: F) -> bool
where
    F: FnMut([i32; 3]) -> Option<&'a str>,
{
    let from_x = centre[0].wrapping_sub(range);
    let to_x = centre[0].wrapping_add(range);
    let from_z = centre[2].wrapping_sub(range);
    let to_z = centre[2].wrapping_add(range);
    let from_y = centre[1].wrapping_sub(range);
    let to_y = centre[1].wrapping_add(range);
    for x in from_x..to_x {
        for z in from_z..to_z {
            for y in from_y..to_y {
                if lookup([x, y, z]) == Some(block) {
                    return true;
                }
            }
        }
    }
    false
}

// ------------------------------------------------------------- file names ----

/// The building level a blueprint's name ends with, or `None` when it does not
/// carry one — `Utils.getBlueprintLevel` (`Utils.java:199-219`).
///
/// ```java
/// Matcher matcher = Pattern.compile("[0-9]$").matcher(schematicName.replace(".blueprint", ""));
/// if (matcher.find()) { return Integer.parseInt(matcher.group()); }
/// return -1;
/// ```
///
/// Three behaviours worth naming, because each of them has bitten a rename:
///
/// 1. **`replace`, not `replaceAll`-once**: every occurrence of `".blueprint"` goes,
///    so `a.blueprint.blueprint` becomes `a`.
/// 2. **One digit, the last one.** `house12` is level **2**.
/// 3. **`-1` means "no level"**, and this answers `None` instead: a level is `0..=9`
///    by construction of the pattern, so `-1` was never a level.
///
/// Java's `$` also matches before a final line terminator; a file name cannot hold
/// one, so the port requires the digit to be the very last byte and says so here
/// rather than trimming silently.
pub fn blueprint_level(name: &str) -> Option<u8> {
    let stripped = name.replace(BLUEPRINT_SUFFIX, "");
    let last = stripped.as_bytes().last()?;
    if last.is_ascii_digit() {
        Some(last - b'0')
    } else {
        None
    }
}

/// A path split on the separator it actually uses — `Utils.splitPath`
/// (`Utils.java:75-82`).
///
/// ```java
/// if (path.contains("\\")) { return path.split("\\\\"); }
/// return path.split("/");
/// ```
///
/// A **single** backslash anywhere means the whole path is split on backslashes,
/// even if it also contains slashes; that is Java's test and the port keeps it.
///
/// The trailing-empty table is Java's `split(String)` with limit 0: trailing empty
/// parts are removed, an empty input is one empty part, and a lone separator is no
/// part at all. `HutPlacementHandler.java:81-83` reads the **last** element, so
/// `"a/b/house1.blueprint"` must give `house1.blueprint` and `"a/b/"` must give
/// `b`.
pub fn split_path(path: &str) -> Vec<&str> {
    if path.is_empty() {
        // `"".split("/")` is `[""]`, the one case Java does not empty.
        return vec![""];
    }
    let separator = if path.contains('\\') { '\\' } else { '/' };
    let mut parts: Vec<&str> = path.split(separator).collect();
    while parts.last().is_some_and(|last| last.is_empty()) {
        parts.pop();
    }
    parts
}

/// `base` with each part of `sub` appended — `Utils.resolvePath`
/// (`Utils.java:90-98`).
///
/// ```java
/// Path resultPath = path;
/// for (final String sub : splitPath(subPath)) { resultPath = resultPath.resolve(sub); }
/// ```
///
/// `Path.resolve` has one rule this reproduces: an **absolute** `sub` replaces the
/// base instead of extending it. What it does not reproduce is the platform's own
/// normalisation (`Path.of("a/").resolve("b")` is `a/b`, and Windows would accept
/// both separators): the port joins non-empty parts with `/` and keeps the base as
/// it was given, because the four call sites (`HutPlacementHandler.java:86`,
/// `AbstractWorkOrder.java:838`, `CreativeBuildingStructureHandler.java:109`) pass
/// a relative schematic path under a structure-pack root, and normalising there
/// would hide a pack that spelled its path oddly.
pub fn resolve_path(base: &str, sub: &str) -> String {
    let absolute = sub.starts_with('/') || sub.starts_with('\\');
    let mut out = String::new();
    if absolute {
        out.push('/');
    } else {
        out.push_str(base);
    }
    for part in split_path(sub) {
        if part.is_empty() {
            // `Path.resolve("")` is the base: nothing to append.
            continue;
        }
        if !out.is_empty() && !out.ends_with('/') {
            out.push('/');
        }
        out.push_str(part);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The five cases Java's own comment lists (`Utils.java:174`): `1000` is `1k`,
    /// `1200` is `1.2k`, `13000` is `13k`.
    #[test]
    fn the_documented_examples_print_as_the_comment_says() {
        assert_eq!(format(0), "0");
        assert_eq!(format(999), "999");
        assert_eq!(format(1000), "1k");
        assert_eq!(format(1200), "1.2k");
        assert_eq!(format(1250), "1.2k");
        assert_eq!(format(13000), "13k");
        assert_eq!(format(45000), "45k");
    }

    /// Above three significant digits the fraction is **dropped**, not rounded:
    /// `1 250 000 / 1e5 = 12` and `999 999` is `999k`, never `1000k`.
    #[test]
    fn the_fraction_is_dropped_above_a_hundred_and_never_rounded() {
        assert_eq!(format(1_250_000), "1.2M");
        assert_eq!(format(1_290_000), "1.2M");
        assert_eq!(format(999_999), "999k");
        assert_eq!(format(1_000_000), "1M");
        assert_eq!(format(12_500_000), "12M");
    }

    /// Every suffix of the table is reachable, and the last one is `E`.
    #[test]
    fn the_table_goes_to_exa() {
        assert_eq!(format(1_000_000_000), "1G");
        assert_eq!(format(1_000_000_000_000), "1T");
        assert_eq!(format(1_000_000_000_000_000), "1P");
        assert_eq!(format(1_000_000_000_000_000_000), "1E");
        assert_eq!(format(9_000_000_000_000_000_000), "9E");
    }

    /// A negative number is formatted positive and prefixed, and `i64::MIN` — whose
    /// negation is itself — is nudged first (`:180-181`).
    #[test]
    fn negatives_get_a_minus_and_the_minimum_does_not_loop() {
        assert_eq!(format(-1), "-1");
        assert_eq!(format(-1200), "-1.2k");
        assert_eq!(format(i64::MIN), format(i64::MIN + 1));
        assert!(format(i64::MIN).starts_with('-'));
    }

    /// `test_flag` wants every bit of the flag, not one of them (`:101-110`).
    #[test]
    fn a_flag_is_set_only_when_all_its_bits_are() {
        let data = 0b100101;
        assert!(test_flag(data, 0b000101));
        assert!(test_flag(data, 0b100000));
        assert!(!test_flag(data, 0b010000));
        assert!(!test_flag(data, 0b000110));
        // An empty flag is set in everything, like a vacuous truth.
        assert!(test_flag(data, 0));
    }

    /// The four operations compose: set, clear and toggle all answer the examples
    /// the Java docs walk through (`Utils.java:125`, `:137`, `:149`).
    ///
    /// **Java's Javadoc counts bits from the left of the six-character string, not
    /// from the low end.** In `000101` the "4th and 6th bit" are the *values* 4 and
    /// 1, so `unsetFlag` un-setting them is exactly `data & ~flag` on `flag = 5`
    /// (`:145`). Reading that sentence as "the 4th and 6th flag from the right" is
    /// how `0b100101` gets a wrong answer of `0b100100` (36): it clears bit 0 only
    /// and keeps bit 2. Java's answer is `0b100000`, **32** — "the 1st bit is
    /// maintained" (`:137`) names the bit worth 32.
    ///
    /// `unset` and `toggle` take the **same two operands** in the Javadoc, so both
    /// land on 32: it is the only number in the file reachable from two different
    /// operations, which is what makes a typo there visible instead of plausible.
    #[test]
    fn the_bit_operations_agree_with_the_java_examples() {
        assert_eq!(mask(0b100101, 0b000101), 0b000101);
        assert_eq!(set_flag(0b000101, 0b100001), 0b100101);
        // 0b100101 & !0b000101 = 0b100000 = 32, per `Utils.java:145` (`data & ~flag`).
        assert_eq!(unset_flag(0b100101, 0b000101), 0b100000);
        assert_eq!(unset_flag(0b100101, 0b000101), 32);
        assert_eq!(toggle_flag(0b100101, 0b000111), 0b100010);
        // The Javadoc's toggle example is the same pair as the unset one
        // (`Utils.java:149`), so `100101 ^ 000101` is `100000` — 32 again.
        assert_eq!(toggle_flag(0b100101, 0b000101), 0b100000);
        // The sign bit is a flag like any other: Java's `long` is signed here too.
        assert_eq!(set_flag(0, i64::MIN), i64::MIN);
        assert!(test_flag(set_flag(0, i64::MIN), i64::MIN));
    }

    /// The level is the **last** digit only: `house12` is a level 2.
    #[test]
    fn the_blueprint_level_is_one_trailing_digit() {
        assert_eq!(blueprint_level("house1.blueprint"), Some(1));
        assert_eq!(blueprint_level("house5.blueprint"), Some(5));
        assert_eq!(blueprint_level("house12.blueprint"), Some(2));
        assert_eq!(blueprint_level("house"), None);
        assert_eq!(blueprint_level("house.blueprint"), None);
        assert_eq!(blueprint_level(""), None);
        assert_eq!(blueprint_level(".blueprint"), None);
    }

    /// Every `".blueprint"` goes, and a name that is only the suffix has no digit
    /// left to read.
    #[test]
    fn the_suffix_is_stripped_everywhere_not_once() {
        assert_eq!(blueprint_level("a1.blueprint.blueprint"), Some(1));
        assert_eq!(blueprint_level("house1.blueprint2.blueprint"), Some(2));
        // A digit that is not last is not a level.
        assert_eq!(blueprint_level("2.blueprint"), Some(2));
        assert_eq!(blueprint_level("v2house.blueprint"), None);
    }

    /// The trailing-empty table of Java's `split`, all four rows.
    #[test]
    fn split_path_drops_trailing_empties_and_keeps_the_rest() {
        assert_eq!(split_path("a/b/c"), vec!["a", "b", "c"]);
        assert_eq!(split_path("a/b/"), vec!["a", "b"]);
        assert_eq!(split_path("a//b"), vec!["a", "", "b"]);
        assert_eq!(split_path("/a"), vec!["", "a"]);
        // `"/".split("/")` is an empty array in Java, not one empty part.
        assert!(split_path("/").is_empty());
        // …but the empty input is the one case that keeps its empty part.
        assert_eq!(split_path(""), vec![""]);
    }

    /// One backslash anywhere switches the separator for the whole path (`:77-81`).
    #[test]
    fn a_single_backslash_decides_the_separator() {
        assert_eq!(split_path("a\\b\\c"), vec!["a", "b", "c"]);
        assert_eq!(split_path("style\\house1.blueprint"), vec!["style", "house1.blueprint"]);
        assert_eq!(split_path("a\\b/c"), vec!["a", "b/c"]);
    }

    /// A relative sub-path extends the base; an empty one changes nothing.
    #[test]
    fn resolve_path_appends_relative_parts() {
        assert_eq!(resolve_path("minecolonies", "house1"), "minecolonies/house1");
        assert_eq!(resolve_path("minecolonies", "colonial/house1"), "minecolonies/colonial/house1");
        assert_eq!(resolve_path("minecolonies", ""), "minecolonies");
        assert_eq!(resolve_path("a/b", "c/d/"), "a/b/c/d");
    }

    /// An absolute sub-path replaces the base, like `Path.resolve` does — including
    /// a bare separator, which is the root.
    #[test]
    fn an_absolute_sub_path_replaces_the_base() {
        assert_eq!(resolve_path("a/b", "/c/d"), "/c/d");
        assert_eq!(resolve_path("a/b", "\\c\\d"), "/c/d");
        assert_eq!(resolve_path("a/b", "/"), "/");
    }

    /// The upper bound of the scan is **exclusive**: a range of 1 is a 2×2×2 cube,
    /// and the cell at `centre + 1` is never read.
    #[test]
    fn the_scan_range_is_a_width_and_the_upper_bound_is_exclusive() {
        let only_at = |wanted: [i32; 3]| {
            move |pos: [i32; 3]| if pos == wanted { Some("minecraft:stone") } else { None }
        };
        assert!(block_in_range("minecraft:stone", [0, 0, 0], 1, only_at([0, 0, 0])));
        assert!(block_in_range("minecraft:stone", [0, 0, 0], 1, only_at([-1, -1, -1])));
        // One past the centre on any axis is outside a range of 1…
        assert!(!block_in_range("minecraft:stone", [0, 0, 0], 1, only_at([1, 0, 0])));
        assert!(!block_in_range("minecraft:stone", [0, 0, 0], 1, only_at([0, 1, 0])));
        assert!(!block_in_range("minecraft:stone", [0, 0, 0], 1, only_at([0, 0, 1])));
        // …and inside a range of 2.
        assert!(block_in_range("minecraft:stone", [0, 0, 0], 2, only_at([1, 0, 0])));
    }

    /// A range of zero or less visits nothing at all, and never calls the reader.
    #[test]
    fn a_range_of_zero_reads_no_cell() {
        let mut calls = 0;
        let mut count = |pos: [i32; 3]| -> Option<&'static str> {
            let _ = pos;
            calls += 1;
            None
        };
        assert!(!block_in_range("minecraft:stone", [0, 0, 0], 0, &mut count));
        assert!(!block_in_range("minecraft:stone", [0, 0, 0], -3, &mut count));
        assert_eq!(calls, 0);
    }

    /// The order is x, then z, then y (`:54-59`) — not x, y, z.
    #[test]
    fn the_scan_walks_x_then_z_then_y() {
        let visited = std::cell::RefCell::new(Vec::new());
        let record = |pos: [i32; 3]| -> Option<&'static str> {
            visited.borrow_mut().push(pos);
            None
        };
        assert!(!block_in_range("minecraft:stone", [0, 0, 0], 1, record));
        let visited = visited.into_inner();
        assert_eq!(visited.len(), 8);
        assert_eq!(
            visited,
            vec![
                [-1, -1, -1],
                [-1, 0, -1],
                [-1, -1, 0],
                [-1, 0, 0],
                [0, -1, -1],
                [0, 0, -1],
                [0, -1, 0],
                [0, 0, 0],
            ]
        );
    }

    /// A cell the reader does not know is not a match, and the match stops the scan
    /// at the first hit.
    #[test]
    fn an_unknown_cell_is_not_a_match_and_the_first_hit_ends_the_scan() {
        let calls = std::cell::Cell::new(0);
        let first_cell = |pos: [i32; 3]| -> Option<&'static str> {
            calls.set(calls.get() + 1);
            if pos == [-2, -2, -2] {
                Some("minecraft:dirt")
            } else {
                None
            }
        };
        assert!(block_in_range("minecraft:dirt", [0, 0, 0], 2, first_cell));
        assert_eq!(calls.get(), 1);

        let none = |_: [i32; 3]| -> Option<&'static str> { None };
        assert!(!block_in_range("minecraft:dirt", [0, 0, 0], 2, none));
    }
}
