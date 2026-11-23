//! What a colony draws on JourneyMap, as rules: which cells are looked at, what
//! is drawn in each of them, when a grave becomes a waypoint, and which value
//! each of the thirteen options may hold.
//!
//! Java reference: `core/compatibility/journeymap/` — **13 files, 2 552 lines**,
//! two near-identical copies (`v5/` 923, `v6/` 1 003, plus two `package-info`).
//! Measured with `diff` first: 4 of the 6 classes are identical apart from their
//! import lines, so there is **one** behaviour to port and twelve named
//! divergences ([`versions`]).
//!
//! # What this module adds to the port, and what it does not repeat
//!
//! `crate::compatibility::markers` already answers **what is published**: the
//! claimed chunk set, the loaded chunk set, the grave record, the radar decision,
//! the 13 options and their sort order. It is a measured model — a value per
//! thing, each with its `fichier.java:ligne`.
//!
//! This module answers **what the integration does with them**, which is a
//! different question and the one a port can get wrong invisibly:
//!
//! | File | Question | Java |
//! | --- | --- | --- |
//! | [`scan`] | which cells are looked at, in what order, and what stops the look | `ColonyBorderMapping.java:114-182` |
//! | [`overlay`] | what is drawn per polygon, on which surface, in which colour, and when it is thrown away | `:200-474` |
//! | [`deathpoints`] | when a grave has a waypoint, who may see it, and the six ways it ends | `ColonyDeathpoints.java` |
//! | [`options`] | the 13 keys, their defaults, and the refusal of a word outside them | `JourneymapOptions.java` |
//! | [`versions`] | the twelve places `v5` and `v6` disagree, and which one the port follows | both |
//! | [`session`] | the six events, and what a dimension remembers across them | `EventListener.java` |
//!
//! The types are **not** re-declared: [`overlay::Overlay`] carries
//! [`crate::compatibility::markers::BorderStyle`], [`options::Key`] reads
//! [`crate::compatibility::markers::SORT_ORDER`], and every default the two
//! tables share is the same `Documented` constant. Two tests pin the tables to
//! each other so a key added on one side cannot be missed on the other.
//!
//! # The three answers the whole module turns on
//!
//! **A claim is not a chunk the client has loaded.** The claim record arrives in
//! a packet, so a colony's outline is complete before its terrain is; the loaded
//! band is the client's own view and changes with the view. Java keeps the two in
//! two sets with two updates (`:289-308`), and [`scan::Cell::Owned`] carries the
//! load as a second fact for that reason.
//!
//! **Nothing is drawn for a chunk nobody owns, and the erasure is global.** A
//! chunk whose `getOwningColony` answers `NO_COLONY_ID` is removed from every
//! colony's outline in every dimension (`:156-166`), not only from the one the
//! player stands in — that is what makes a claim lost while the player was in the
//! Nether leave the overworld's map too.
//!
//! **A deathpoint has no timer.** It ends when its grave leaves the colony's
//! grave list, when the bit or the option is withdrawn, when the colony ceases to
//! exist, on logout, or when the mapping stops — six cases, one of which keeps
//! the cache ([`deathpoints::Expiry`]). A port that invented a timeout would
//! erase waypoints the server still knows about.
//!
//! # What is not here
//!
//! No JourneyMap class is called: the SDK has no map primitive at all
//! (`MANQUANT.md`, with the search). Everything this module computes is the part
//! that is *calculable* — geometry, states, colours, durations, refusals — and
//! `MANQUANT.md` lists the nine calls that would need the third-party API, with
//! the signature of each.

pub mod deathpoints;
pub mod options;
pub mod overlay;
pub mod scan;
pub mod session;
pub mod versions;

pub use deathpoints::{
    BlockAt, CacheEffect, Expiry, GRAVE_COLOUR, GRAVE_ICON_SIZE, GraveRefusal, SeenRefusal,
    may_place, waypoint,
};
pub use options::{
    BORDER_CHOICES, CATEGORY_KEY, Key, OptionRefusal, RAIDER_CHOICES, SETTING_KEY_MAX, Value, apply,
    border_style, border_style_key, border_style_name, is_valid_setting_key, raider_colour,
    raider_colour_key, raider_colour_name, read,
};
pub use overlay::{
    Band, CLAIM_GROUP, CLAIM_STROKE_WIDTH, Decision, LOADED_GROUP, LOADED_STROKE_WIDTH, Overlay,
    Shape, Styles, Surface, TEXT_BACKGROUND, TEXT_BACKGROUND_ON_BLACK, TEXT_MAX_ZOOM, TEXT_SCALE,
    Tracker, label_background, plan, shape,
};
pub use scan::{
    Cell, LAST_PLAYER_CHUNK_INITIAL, RENDER_MARGIN, SCAN_FLOOR, Sweep, classify, range,
    should_rescan, walk,
};
pub use session::{
    BorderRefusal, ColonyFacts, ColonyState, Dimension, Pending, RawBorder, Scanned, Session,
    Stopped, decode,
};
pub use versions::{Difference, Kind};

/// Every [`Documented`] constant of this module, with its Java line: the manifest
/// a test walks. Built from the constants themselves, so a deleted constant is a
/// compile error here rather than a stale row.
///
/// [`Documented`]: crate::compatibility::Documented
///
/// The constants this module *reuses* from
/// [`crate::compatibility::markers`] are not listed twice: they already are in
/// that module's own `PROVENANCE`, and `options::Key::default_value` copies their
/// source string rather than writing it again.
pub const PROVENANCE: &[(&str, &str)] = &[
    ("RENDER_MARGIN", scan::RENDER_MARGIN.source),
    ("SCAN_FLOOR", scan::SCAN_FLOOR.source),
    ("LAST_PLAYER_CHUNK_INITIAL", scan::LAST_PLAYER_CHUNK_INITIAL.source),
    ("CLAIM_GROUP", overlay::CLAIM_GROUP.source),
    ("LOADED_GROUP", overlay::LOADED_GROUP.source),
    ("CLAIM_STROKE_WIDTH", overlay::CLAIM_STROKE_WIDTH.source),
    ("LOADED_STROKE_WIDTH", overlay::LOADED_STROKE_WIDTH.source),
    ("TEXT_MAX_ZOOM", overlay::TEXT_MAX_ZOOM.source),
    ("TEXT_SCALE", overlay::TEXT_SCALE.source),
    ("TEXT_BACKGROUND", overlay::TEXT_BACKGROUND.source),
    ("TEXT_BACKGROUND_ON_BLACK", overlay::TEXT_BACKGROUND_ON_BLACK.source),
    ("BLACK", overlay::BLACK.source),
    ("GRAVE_COLOUR", deathpoints::GRAVE_COLOUR.source),
    ("GRAVE_ICON_SIZE", deathpoints::GRAVE_ICON_SIZE.source),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compatibility::markers::{BorderStyle, MarkerOptions};

    #[test]
    fn every_constant_of_this_module_names_its_java_line() {
        assert_eq!(PROVENANCE.len(), 14, "a constant was added without its row");
        for (name, source) in PROVENANCE {
            assert!(source.contains(".java:"), "{name} has no line: {source}");
        }
    }

    #[test]
    fn the_module_drives_the_marker_model_and_does_not_re_declare_it() {
        // The 13 keys of `options` are the 13 rows the marker model measured, and
        // the three styles are its `BorderStyle`: one enumeration, two readers.
        let ids: Vec<&str> = Key::ALL.iter().map(|key| key.id()).collect();
        assert_eq!(ids.len(), 13);
        assert_eq!(
            ids.iter().filter(|id| **id == "borderFullscreenStyle").count(),
            1,
            "a key declared twice would sort twice"
        );
        let plane = plan(
            Band::Claimed,
            Styles::of(&MarkerOptions::default()),
            "Aurore",
            true,
            1,
        );
        assert!(plane.iter().all(|overlay| matches!(
            overlay.shape,
            Shape::Fill | Shape::Stroke
        )));
        assert_eq!(shape(BorderStyle::Hidden), None);
    }

    #[test]
    fn the_end_to_end_shape_a_colony_reaches_the_map_by() {
        // scan finds the cells, the session records them, the tick asks for a
        // redraw, the plan says what to draw — one colony, one chunk, no world.
        let chunk = crate::base::coords::ChunkPos::new(0, 0);
        let mut session = Session::new(MarkerOptions::default());
        assert!(session.mapping_started("minecraft:overworld", Vec::new()));
        let swept = session
            .scan(
                "minecraft:overworld",
                chunk,
                2,
                20,
                |cell| {
                    if cell == chunk {
                        Cell::Owned {
                            colony: 1,
                            loaded: true,
                        }
                    } else {
                        Cell::Empty
                    }
                },
                |_colony| {
                    Some(ColonyFacts {
                        name: "Aurore".to_owned(),
                        colour: 0x00_00_FFu32 as i32,
                        permitted: true,
                    })
                },
            );
        assert!(swept.sweep().is_some_and(|sweep| sweep.changed == 1));
        let owed = session.pending("minecraft:overworld");
        assert_eq!(owed.len(), 1);
        let overlays = plan(
            Band::Claimed,
            Styles::of(session.options()),
            &owed[0].name,
            true,
            1,
        );
        assert_eq!(overlays.len(), 2, "fullscreen and minimap");
        session.built("minecraft:overworld", 1, overlays.len());
        assert!(session.pending("minecraft:overworld").is_empty());
    }
}
