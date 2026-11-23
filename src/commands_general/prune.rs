//! Which region files `/minecolonies prune-world-now` keeps, and which it deletes.
//!
//! Java reference: `CommandPruneWorld.java:67-159`. The command walks the level's
//! `region` folder, reads each file recovery-name back into region coordinates
//! (`:101-109`), and deletes the file when **no** colony building of that level is
//! within the requested radius of it (`:140-159`). Both halves are pure arithmetic
//! on data the caller reads off the disk, so both are here and neither is in the
//! command: a caller that lists the folder calls [`plan`] and deletes what comes
//! back.
//!
//! **The two numbers that are easy to get wrong.** A region covers **512 blocks**
//! — the shift is `>> 9`, not `>> 4` (`:147-150`), because a region file holds 32×32
//! chunks. And the radius is *additional* protection around each building: Java
//! computes the region box of `pos ± radius` and keeps the file if the building's
//! box touches it, which is why a radius of 5000 keeps essentially everything
//! while `100` (the minimum Brigadier accepts, `:173`) keeps only the colonies
//! themselves.
//!
//! **The listing is the caller's.** This crate has no filesystem hook (no
//! `host.fs()`), so the names come in as strings and the deletion is an
//! [`super::Effect`]: what Java does inline at `:113-121` is what the host does
//! after the answer, and [`super::reply::prune_deleted`],
//! [`super::reply::prune_failed`] and [`super::reply::prune_total`] build the three
//! lines Java prints there.

use crate::manager::Manager;

/// One `region` file, as Java names and reads it.
///
/// `name` is the file's **name**, not its path: Java prints `getPath()` in its two
/// per-file lines (`:115`, `:120`), so the caller completes the sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, built only by `plan`
pub struct Region {
    pub name: String,
    /// `Integer.parseInt(split[1])` (`:108`).
    pub x: i32,
    /// `Integer.parseInt(split[2])` (`:109`).
    pub z: i32,
}

/// Why a listing produced no plan.
///
/// Both variants are Java **crashes**, not messages: `:97` dereferences
/// `listFiles()` without a null check, and `:108` parses a name it never validated
/// (`split.length != 4` is checked, "these two parts are numbers" is not). Each
/// throws out of `tryPrune`, is caught by `IMCCommand.checkPreConditionAndExecute`
/// (`:73-78`), logged and answered `0` — the loop stops halfway and the player
/// reads nothing. The port names the two cases instead of half-deleting a folder
/// and answering silence.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// `saveDir.listFiles()` answered `null`: there is no `region` folder for this
    /// level (`CommandPruneWorld.java:97`).
    NoRegionFolder { dimension: String },
    /// A file whose name passes the `split.length == 4` filter but whose second or
    /// third part is not an integer (`:108-109`).
    BadCoordinate {
        file: String,
        part: &'static str,
        word: String,
    },
}

impl Refusal {
    /// A stable name, namespaced like every other refusal of this port.
    pub fn name(&self) -> &'static str {
        match self {
            Self::NoRegionFolder { .. } => "general.command.prune.no_region_folder",
            Self::BadCoordinate { .. } => "general.command.prune.bad_coordinate",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.name())
    }
}

/// The path Java prints in its two per-file lines (`:115`, `:120`): the folder's
/// name and the file's, since the listing only carries the file's.
pub fn path_of(region: &Region) -> String {
    format!("region/{}", region.name)
}

/// **The plan**: every file of the listing that Java would delete, in the listing's
/// order.
///
/// The three filters are Java's, in Java's order, and the third one aborts instead
/// of skipping:
///
/// 1. `getName().contains(".mca")` (`:99`) — `contains`, not `endsWith`, so
///    `r.0.0.mca.bak` reaches the next filter and is dropped there;
/// 2. `name.split("\\.").length != 4` → `continue` (`:102-105`). Java's `split`
///    drops **trailing** empty strings, so `r.0.0.mca.` has four parts and is
///    accepted, which [`parts`] reproduces;
/// 3. `Integer.parseInt` on parts 1 and 2 (`:108-109`) — nothing checks that they
///    are numbers, so this is the [`Refusal::BadCoordinate`] arm.
pub fn plan(
    manager: &Manager,
    dimension: &str,
    radius: i32,
    files: &[String],
) -> Result<Vec<Region>, Refusal> {
    let mut planned = Vec::new();
    for file in files {
        let Some((x, z)) = coordinates(file)? else {
            continue;
        };
        if keeps(manager, dimension, x, z, radius) {
            continue;
        }
        planned.push(Region {
            name: file.clone(),
            x,
            z,
        });
    }
    Ok(planned)
}

/// The region coordinates a file name carries, or `None` when Java's two filters
/// drop it (`:99`, `:102-105`).
///
/// The `Result` is only for the third filter: a name that survives both has two
/// parts which must parse, and a name that does not is a crash in Java (see
/// [`Refusal`]).
pub fn coordinates(file: &str) -> Result<Option<(i32, i32)>, Refusal> {
    if !file.contains(".mca") {
        return Ok(None);
    }
    let split = parts(file, '.');
    if split.len() != 4 {
        return Ok(None);
    }
    let x = number(&split[1]).ok_or_else(|| Refusal::BadCoordinate {
        file: file.to_owned(),
        part: "x",
        word: split[1].to_owned(),
    })?;
    let z = number(&split[2]).ok_or_else(|| Refusal::BadCoordinate {
        file: file.to_owned(),
        part: "z",
        word: split[2].to_owned(),
    })?;
    Ok(Some((x, z)))
}

/// Whether the file of that region must be **kept**, which is the negation of
/// Java's `isFarEnoughFromColonies` (`:140-159`).
///
/// One clause per building of one colony: the region box of `pos ± radius`, and the
/// file is kept when it touches it (`:152-155`). **Only the colonies of this
/// level** are asked — Java reads the level's own capability (`:86`), so a colony
/// in the nether protects nothing in the overworld.
///
/// **The box is `pos ± radius`, so a radius that crosses a region line protects the
/// region on the other side of it** — and a building standing exactly on a line
/// (`x = 0`, `x = 512`, `x = -512` …) protects *both* its own region and the one
/// before it as soon as the radius is not zero, while the one after it stays free
/// until the radius reaches 512. That is Java's arithmetic, not a quirk of this
/// port: `>>` floors, so `(0 - 100) >> 9` is `-1` and `(0 + 100) >> 9` is `0`.
pub fn keeps(manager: &Manager, dimension: &str, region_x: i32, region_z: i32, radius: i32) -> bool {
    for colony in manager.colonies() {
        if colony.dimension != dimension {
            continue;
        }
        for building in &colony.buildings {
            // `(x + radius) >> 9` (`:147-150`). Java adds two `int`s, which wraps
            // at the edge of the world; the port adds in `i64` so a save with a
            // building at `i32::MAX` refuses instead of panicking in a debug build.
            // The shift of the widened value is Java's arithmetic shift: `>> 9` on
            // a negative `i64` floors, exactly as `>> 9` on a negative `int` does.
            let max_x = ((i64::from(building.at[0]) + i64::from(radius)) >> 9) as i32;
            let min_x = ((i64::from(building.at[0]) - i64::from(radius)) >> 9) as i32;
            let max_z = ((i64::from(building.at[2]) + i64::from(radius)) >> 9) as i32;
            let min_z = ((i64::from(building.at[2]) - i64::from(radius)) >> 9) as i32;
            if region_x <= max_x && region_x >= min_x && region_z <= max_z && region_z >= min_z {
                return true;
            }
        }
    }
    false
}

/// `String.split(separator)` as Java implements it: the parts, with **trailing**
/// empty parts removed and intermediate ones kept.
///
/// This is not `str::split`'s answer, and the difference is load-bearing here:
/// `CommandPruneWorld.java:102` counts the parts, and `r.0.0.mca.` is four parts in
/// Java (accepted) and five in Rust (skipped) without this.
fn parts(value: &str, separator: char) -> Vec<&str> {
    let mut parts: Vec<&str> = value.split(separator).collect();
    while parts.len() > 1 && parts.last() == Some(&"") {
        parts.pop();
    }
    parts
}

/// An `Integer.parseInt` that answers `None` instead of throwing.
fn number(word: &str) -> Option<i32> {
    word.parse::<i32>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::{Building, Colony};
    use crate::manager::Manager;

    const OVERWORLD: &str = "minecraft:overworld";

    /// One colony at the origin with one building, claimed over one chunk.
    fn colony() -> Manager {
        let mut manager = Manager::new();
        let mut record = Colony::new(1, "Bridgewater", OVERWORLD, [0, 70, 0], 1);
        record
            .buildings
            .push(Building::new("minecolonies:blockhuttownhall", [0, 70, 0], 1));
        manager.insert(record).expect("a free id");
        manager
            .claim_ground(OVERWORLD, [0, 70, 0], 0, 1)
            .expect("a known colony");
        manager
    }

    fn names(files: &[&str]) -> Vec<String> {
        files.iter().map(|file| (*file).to_owned()).collect()
    }

    #[test]
    fn a_mca_name_is_read_as_its_region_coordinates() {
        // `:99`, `:102`, `:108-109`.
        assert_eq!(coordinates("r.0.0.mca"), Ok(Some((0, 0))));
        assert_eq!(coordinates("r.-1.7.mca"), Ok(Some((-1, 7))));
        assert_eq!(coordinates("r.123.-456.mca"), Ok(Some((123, -456))));
    }

    #[test]
    fn a_name_without_mca_or_with_four_dots_is_skipped_not_refused() {
        // `:99` keeps only names that contain `.mca`; `:102-105` skips the rest.
        for name in ["r.0.0.dat", "r.0.0.mca.bak", "r.0.mca", "..mca", "region"] {
            assert_eq!(coordinates(name), Ok(None), "{name}");
        }
    }

    /// Java's `split` drops trailing empty strings, so a file called `r.0.0.mca.`
    /// is four parts and passes the filter. The port reproduces it rather than
    /// skipping a file Java would delete.
    #[test]
    fn a_trailing_dot_is_not_a_fifth_part() {
        assert_eq!(parts("r.0.0.mca.", '.'), vec!["r", "0", "0", "mca"]);
        assert_eq!(coordinates("r.0.0.mca."), Ok(Some((0, 0))));
    }

    /// `:108` parses without checking, and `IMCCommand.java:73-78` turns the throw
    /// into a logged `0` that stops the loop. The port names it.
    #[test]
    fn a_four_part_name_that_is_not_numeric_is_a_named_refusal() {
        assert_eq!(
            coordinates("r.zero.0.mca"),
            Err(Refusal::BadCoordinate {
                file: "r.zero.0.mca".to_owned(),
                part: "x",
                word: "zero".to_owned(),
            })
        );
        assert_eq!(
            coordinates("r.0.one.mca"),
            Err(Refusal::BadCoordinate {
                file: "r.0.one.mca".to_owned(),
                part: "z",
                word: "one".to_owned(),
            })
        );
        assert_eq!(
            coordinates("r.0.one.mca").map_err(|refusal| refusal.name()),
            Err("general.command.prune.bad_coordinate")
        );
    }

    #[test]
    fn a_region_of_the_town_hall_chunk_is_kept_at_every_radius() {
        // `:147-155`: the building is at 0,0, so region 0,0 is always inside its box.
        let manager = colony();
        for radius in [0, 100, 5000] {
            assert!(keeps(&manager, OVERWORLD, 0, 0, radius), "radius {radius}");
        }
    }

    /// A region is **512** blocks (`:147-150`), and the box Java computes is
    /// `x ± radius`, so a radius that crosses a region line protects the region on the
    /// other side of it. The town hall of this fixture stands at **x = z = 0**, which
    /// is exactly a region boundary: `-100 >> 9` is `-1` while `100 >> 9` is `0`, so a
    /// radius of 100 protects regions `-1` and `0` and never `1`.
    ///
    /// This is where four of this module's tests were wrong at first, and the Java is
    /// the arbiter: `(0 - 100) >> 9` is `-1` (`>>` floors on a negative `int`, it does
    /// not truncate towards zero as `/` would), and the condition at `:152` is
    /// inclusive on both ends.
    #[test]
    fn a_radius_crossing_a_region_line_protects_the_region_beyond_it() {
        let manager = colony();
        // Radius 0: the building's own region and nothing else.
        assert!(keeps(&manager, OVERWORLD, 0, 0, 0));
        assert!(!keeps(&manager, OVERWORLD, -1, 0, 0));
        assert!(!keeps(&manager, OVERWORLD, 1, 0, 0));
        // Radius 100: the box is region -1..0 on both axes.
        assert!(keeps(&manager, OVERWORLD, 0, 0, 100));
        assert!(keeps(&manager, OVERWORLD, -1, 0, 100), "-100 >> 9 == -1");
        assert!(keeps(&manager, OVERWORLD, 0, -1, 100));
        assert!(!keeps(&manager, OVERWORLD, 1, 0, 100), "100 >> 9 == 0");
        assert!(!keeps(&manager, OVERWORLD, -2, 0, 100));
        // Radius 5000: the box is -10..9, both ends inclusive.
        assert!(keeps(&manager, OVERWORLD, 9, 0, 5000));
        assert!(keeps(&manager, OVERWORLD, -10, 0, 5000));
        assert!(!keeps(&manager, OVERWORLD, 10, 0, 5000));
        assert!(!keeps(&manager, OVERWORLD, -11, 0, 5000));
    }

    /// The same rule on a negative coordinate, where the shift and the truncating
    /// division disagree: `-600 >> 9` is `-2` (region -2), and `-500 >> 9` is `-1`.
    #[test]
    fn a_building_at_a_negative_coordinate_protects_the_region_to_its_left() {
        let mut manager = Manager::new();
        let mut record = Colony::new(2, "North", OVERWORLD, [-600, 70, -600], 1);
        record
            .buildings
            .push(Building::new("minecolonies:blockhuthouse", [-600, 70, -600], 1));
        manager.insert(record).expect("a free id");
        manager
            .claim_ground(OVERWORLD, [-600, 70, -600], 0, 2)
            .expect("a known colony");
        // Radius 0: its own region, and the two neighbours are free to go.
        assert!(keeps(&manager, OVERWORLD, -2, -2, 0));
        assert!(!keeps(&manager, OVERWORLD, -1, -1, 0));
        assert!(!keeps(&manager, OVERWORLD, -3, -3, 0));
        // Radius 100: `-600 + 100 = -500` is region -1, so -1 is now protected too.
        assert!(keeps(&manager, OVERWORLD, -2, -2, 100));
        assert!(keeps(&manager, OVERWORLD, -1, -1, 100));
        assert!(!keeps(&manager, OVERWORLD, 0, 0, 100));
        // Radius 1000: the box is -4..0.
        assert!(keeps(&manager, OVERWORLD, -4, -4, 1000));
        assert!(keeps(&manager, OVERWORLD, 0, 0, 1000));
        assert!(!keeps(&manager, OVERWORLD, -5, -5, 1000));
        assert!(!keeps(&manager, OVERWORLD, 1, 1, 1000));
    }

    #[test]
    fn a_colony_of_another_level_protects_nothing() {
        // `:86` reads the capability of the level the command runs in.
        let mut manager = colony();
        let mut nether = Colony::new(3, "Ashen", "minecraft:the_nether", [0, 70, 0], 1);
        nether
            .buildings
            .push(Building::new("minecolonies:blockhuthouse", [0, 70, 0], 1));
        manager.insert(nether).expect("a free id");
        assert!(
            !keeps(&manager, "minecraft:the_nether", 5, 5, 0),
            "colony 1 stands in the overworld"
        );
        assert!(keeps(&manager, OVERWORLD, 0, 0, 0), "colony 1 stands here");
    }

    #[test]
    fn the_plan_deletes_the_far_files_and_keeps_the_near_ones() {
        // `:111-121`. At radius 100 the protected box is region -1..0, so
        // `r.-1.-1.mca` **stays** and only the regions beyond it go: the two
        // neighbours 512 blocks away on either side.
        let manager = colony();
        let listing = names(&[
            "r.0.0.mca",
            "r.5.5.mca",
            "r.-1.-1.mca",
            "r.-5.-5.mca",
            "level.dat",
        ]);
        let planned = plan(&manager, OVERWORLD, 100, &listing).expect("a clean listing");
        assert_eq!(
            planned,
            vec![
                Region {
                    name: "r.5.5.mca".to_owned(),
                    x: 5,
                    z: 5
                },
                Region {
                    name: "r.-5.-5.mca".to_owned(),
                    x: -5,
                    z: -5
                },
            ],
            "the listing's order is kept, and the non-region file is never planned"
        );
        assert_eq!(path_of(&planned[0]), "region/r.5.5.mca");
    }

    #[test]
    fn a_bad_name_in_the_middle_stops_the_plan_where_java_stops_the_loop() {
        let manager = colony();
        let listing = names(&["r.5.5.mca", "r.zero.0.mca", "r.6.6.mca"]);
        assert!(plan(&manager, OVERWORLD, 100, &listing).is_err());
    }
}
