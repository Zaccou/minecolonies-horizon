//! The box, the volume and the file name of one `/minecolonies scan`.
//!
//! Java reference: `ScanCommand.java:116-178` (the shared body `saveStructure`, which
//! the `/scan` command and the Scan Tool both run) and its two helpers from
//! Structurize: `BlockPosUtil.isInbetween` (`api/util/BlockPosUtil.java:132-135`) and
//! `BoundingBox` (`fromCorners`, `getXSpan` … `getZSpan`).
//!
//! **Three rules, and the order they run in** (`ScanCommand.java:122-136`): the
//! anchor must be **inside** the box (`:122-129`), the box's volume must fit the
//! server's `schematicBlockLimit` (`:131-136`), and only then is a file name built
//! (`:138-153`). The first two answer with a message and **return before anything is
//! saved** — but the command that called them still says "Scan successfully saved"
//! (`:305`), which is why the two refusals are *lines* in [`super::reply`] and not
//! errors here: a caller must be able to say what Java says, in Java's order.
//!
//! **The default name is Java's, defect included.** `:143` calls
//! `Component.translatable("item.sceptersteel.scanformat", "", currentMillisString)`
//! on a template that has **one** `%s` (`structurize/lang/en_us.json:106`,
//! `"item.sceptersteel.scanformat": "SCAN_%s"`): `String.format` fills it with the
//! empty string and ignores the second argument, so every command-line scan without
//! a file name is called `SCAN_.blueprint` and overwrites the previous one. The port
//! carries the same call — [`super::reply::default_scan_name`] takes both arguments —
//! so the behaviour is the one a player has today, and `RAPPORT_COMMANDES_GENERALES.md`
//! says it out loud.
//!
//! **And Java never even gets there.** `ScanCommand.execute` receives `name` as
//! `null` from the four branches that take no file name (`:313`, `:321`, `:329`), and
//! `ScanToolData.Slot` stores it as it is (`strukturize/util/ScanToolData.java:126`)
//! despite its `@NotNull`: `slot.getName().isEmpty()` at `:141` is a
//! `NullPointerException`, and unlike every other command in this tree `ScanCommand`
//! is a Structurize `AbstractCommand` with **no** `checkPreConditionAndExecute`
//! wrapper, so nothing catches it. `/minecolonies scan 1 2 3 4 5 6` answers
//! "An unexpected error occurred trying to execute that command" in Java today.
//! The port builds the name the code so obviously meant; `RAPPORT_COMMANDES_GENERALES.md`
//! D4 gives the one-line Java fix.

/// A box of blocks, as Structurize's `BoundingBox.fromCorners` normalises one: two
/// corners in any order, both ends included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Bounds {
    pub min: [i32; 3],
    pub max: [i32; 3],
}

impl Bounds {
    /// `BoundingBox.fromCorners(pos1, pos2)`: the smaller coordinate of each axis
    /// becomes the minimum, whatever order the player typed the corners in.
    pub fn from_corners(first: [i32; 3], second: [i32; 3]) -> Bounds {
        Bounds {
            min: [
                first[0].min(second[0]),
                first[1].min(second[1]),
                first[2].min(second[2]),
            ],
            max: [
                first[0].max(second[0]),
                first[1].max(second[1]),
                first[2].max(second[2]),
            ],
        }
    }

    /// `getXSpan()`/`getYSpan()`/`getZSpan()`: **inclusive**, so one block is a span
    /// of one and the two corners of a 5×5×5 selection span five.
    pub fn span(&self) -> [i32; 3] {
        [
            self.max[0] - self.min[0] + 1,
            self.max[1] - self.min[1] + 1,
            self.max[2] - self.min[2] + 1,
        ]
    }

    /// The product Java compares against `schematicBlockLimit` (`:132`).
    ///
    /// Java multiplies three `int`s and can overflow into a negative that passes
    /// every limit; the port multiplies in `i64`, where a box of two billion blocks a
    /// side is still a finite number and is refused by any real limit. A divergence
    /// only a broken save could reach.
    pub fn volume(&self) -> i64 {
        let span = self.span();
        i64::from(span[0]) * i64::from(span[1]) * i64::from(span[2])
    }

    /// `BoundingBox.isInside` — what `BlockPosUtil.isInbetween` asks, all six faces
    /// included (`BlockPosUtil.java:132-135`).
    pub fn contains(&self, at: [i32; 3]) -> bool {
        at[0] >= self.min[0]
            && at[0] <= self.max[0]
            && at[1] >= self.min[1]
            && at[1] <= self.max[1]
            && at[2] >= self.min[2]
            && at[2] <= self.max[2]
    }
}

/// The file name a scan is saved under (`:138-153`).
///
/// `typed` is what the player wrote after the player argument, `default` what
/// [`super::reply::default_scan_name`] built when he wrote none. The suffix is added
/// only when the name does not already **contain** `.blueprint` (`:150`) — `contains`
/// and not `ends_with`, so `my.blueprint.old` is left alone.
pub fn file_name(typed: Option<&str>, default: &str) -> String {
    let base = typed.unwrap_or(default);
    if base.contains(".blueprint") {
        base.to_owned()
    } else {
        format!("{base}.blueprint")
    }
}

/// The style a file name selects: the first `/`-separated part, when there is one
/// (`:155-156`).
///
/// `None` is Java's empty string. Two consequences of `String.split` that the port
/// keeps: `style/` is **one** part in Java (trailing empties are dropped), so it
/// selects no style at all, and `a/b/c.blueprint` selects `a` — not `a/b`.
pub fn style(file_name: &str) -> Option<&str> {
    let mut parts: Vec<&str> = file_name.split('/').collect();
    while parts.len() > 1 && parts.last() == Some(&"") {
        parts.pop();
    }
    if parts.len() <= 1 {
        return None;
    }
    let first = parts[0];
    if first.is_empty() {
        // `/x.blueprint` is two parts and its first one is empty: Java hands the
        // empty string to `building.setPackName`, which is no pack either.
        None
    } else {
        Some(first)
    }
}

/// Whether the name carries a style at all, which is what decides whether Java runs
/// its jigsaw pass (`:175-193`: `if (style.isEmpty()) return;`).
pub fn has_style(file_name: &str) -> bool {
    style(file_name).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_of_two_corners_keeps_the_order_the_player_used() {
        let bounds = Bounds::from_corners([5, 80, 5], [0, 70, 0]);
        assert_eq!(bounds.min, [0, 70, 0]);
        assert_eq!(bounds.max, [5, 80, 5]);
        assert_eq!(bounds.span(), [6, 11, 6]);
        assert_eq!(bounds.volume(), 396);
    }

    #[test]
    fn one_block_is_a_span_of_one_and_a_volume_of_one() {
        let bounds = Bounds::from_corners([7, 70, 7], [7, 70, 7]);
        assert_eq!(bounds.span(), [1, 1, 1]);
        assert_eq!(bounds.volume(), 1);
    }

    #[test]
    fn every_face_is_inside_and_one_block_past_it_is_not() {
        // `BlockPosUtil.java:132-135`.
        let bounds = Bounds::from_corners([0, 70, 0], [2, 72, 2]);
        for at in [
            [0, 70, 0],
            [2, 72, 2],
            [1, 71, 1],
            [0, 72, 2],
            [2, 70, 0],
        ] {
            assert!(bounds.contains(at), "{at:?}");
        }
        for at in [[-1, 70, 0], [3, 70, 0], [0, 69, 0], [0, 73, 0], [0, 70, 3]] {
            assert!(!bounds.contains(at), "{at:?}");
        }
    }

    #[test]
    fn a_name_without_the_suffix_gets_it_and_one_with_it_keeps_what_it_has() {
        // `:150`.
        assert_eq!(file_name(Some("house"), "SCAN_"), "house.blueprint");
        assert_eq!(
            file_name(Some("house.blueprint"), "SCAN_"),
            "house.blueprint"
        );
        assert_eq!(
            file_name(Some("my.blueprint.old"), "SCAN_"),
            "my.blueprint.old",
            "`contains`, not `endsWith`"
        );
        assert_eq!(file_name(None, "SCAN_"), "SCAN_.blueprint");
    }

    #[test]
    fn a_slashed_name_selects_its_first_part_as_the_style() {
        // `:155-156`.
        assert_eq!(style("medieval/house.blueprint"), Some("medieval"));
        assert_eq!(style("a/b/c.blueprint"), Some("a"));
        assert_eq!(style("house.blueprint"), None);
        assert_eq!(style("/house.blueprint"), None, "an empty pack is no pack");
        assert_eq!(
            style("medieval/"),
            None,
            "Java's split drops the trailing empty part, so this is one part"
        );
    }

    #[test]
    fn the_style_is_what_decides_the_jigsaw_pass() {
        // `:175` and `:193`.
        assert!(has_style("style/roads.blueprint"));
        assert!(!has_style("roads.blueprint"));
    }
}
