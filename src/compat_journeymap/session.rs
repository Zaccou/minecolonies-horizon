//! The six events the integration listens to, and the state they mutate: what a
//! dimension remembers, what a logout drops and what a login brings back.
//!
//! Java reference: `v6/EventListener.java` (102 lines) and
//! `v6/JourneymapPlugin.java:60-83`, which between them subscribe six things:
//!
//! | event | Java | what it does here |
//! | --- | --- | --- |
//! | `MappingEvent` `MAPPING_STARTED` | `JourneymapPlugin.java:64-66` | [`Session::mapping_started`] — load `border.json` |
//! | `MappingEvent` `MAPPING_STOPPED` | `:68-71` | [`Session::mapping_stopped`] — unload, save `border.json` |
//! | `ClientPlayerNetworkEvent.LoggingOut` | `EventListener.java:54-59` | [`Session::logged_out`] |
//! | `ChunkEvent.Load` | `:61-72` | [`Session::chunk_loaded`] — retry the deathpoints |
//! | `ClientChunkUpdatedEvent` | `:74-80` | [`Session::scan`] |
//! | `ColonyViewUpdatedModEvent` | `:82-89` | [`Session::colony_updated`] |
//! | `TickEvent.ClientTickEvent` `END` | `:91-101` | [`Session::pending`] then [`Session::built`] |
//!
//! # What survives what
//!
//! **A border survives a logout and a mapping stop.** That is what `border.json`
//! is for: `unload` writes it (`ColonyBorderMapping.java:102-104`) and `load`
//! reads it back (`:76-84`), so a colony's land is on the map before the first
//! claim packet arrives. **Deathpoints do not.** They are not persistent
//! (`ColonyDeathpoints.java:179`, the `false`) and the cache is wiped on logout
//! (`EventListener.java:57`), because the next server may be another world whose
//! colony ids mean something else.
//!
//! # The one place Java would throw
//!
//! `updateChunk` asks the colony manager for the view of the colony that owns a
//! chunk and then dereferences it (`ColonyBorderMapping.java:170-171`). When the
//! answer is `null` — a chunk still tagged with a colony the client has not been
//! told about — Java throws an NPE inside a chunk event. [`Session::scan`]
//! refuses the cell, counts it in [`Sweep::unresolved`] and carries on
//! (`RAPPORT.md`, « Deux bugs trouvés dans le Java »).

use std::collections::BTreeMap;

use crate::base::coords::{ChunkPos, ChunkSquare};
use crate::compatibility::markers::{
    BorderOverlay, ChunkSet, Deathpoint, Deathpoints, GraveChange, MarkerOptions,
};

use super::overlay::{Decision, Tracker};
use super::scan::{Cell, Sweep, range, should_rescan, walk};

/// What one dimension remembers: a record and a redraw flag per colony, and the
/// graves of each colony.
///
/// Java keeps the record and the flag in **one** object
/// (`ColonyBorderOverlay`, `:200-474`) and the graves in a third map
/// (`ColonyDeathpoints.overlays`, `:34`). The port splits the first two because
/// only one of them is saved: `border.json` holds the record, never the flag.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Dimension {
    /// The colonies, by id — `Map<Integer, ColonyBorderOverlay>` (`:41`).
    pub colonies: BTreeMap<i32, ColonyState>,
    /// The graves, by colony id (`ColonyDeathpoints.java:34`'s inner map).
    pub graves: BTreeMap<i32, Deathpoints>,
}

impl Dimension {
    /// A dimension with nothing known about it yet.
    pub fn new() -> Dimension {
        Dimension::default()
    }

    /// The records `border.json` writes, in id order — a `BTreeMap` and not a
    /// `HashMap`, so the same land writes the same file twice (`:103`).
    pub fn records(&self) -> Vec<BorderOverlay> {
        self.colonies.values().map(|state| state.record.clone()).collect()
    }
}

/// One colony's record and its redraw flag.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct ColonyState {
    /// What `border.json` stores (`:225-234`).
    pub record: BorderOverlay,
    /// Whether the map is out of date with that record (`:215`).
    pub tracker: Tracker,
}

impl ColonyState {
    /// A colony seen for the first time: an empty record, permitted, and nothing
    /// drawn (`:216-220`, `:253-260`).
    pub fn new(dimension: &str, id: i32) -> ColonyState {
        ColonyState {
            record: BorderOverlay::new(dimension, id),
            tracker: Tracker::new(),
        }
    }
}

/// The colony facts `updateInfo` needs and only the caller can supply — the name,
/// the team colour and the permission answer
/// (`ColonyBorderMapping.java:311-322`).
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct ColonyFacts {
    pub name: String,
    /// `getTeamColonyColor().getColor()` (`:319`).
    pub colour: i32,
    /// `hasPermission(player, MAP_BORDER)` (`:316`).
    pub permitted: bool,
}

/// What a colony's redraw owes the map, as the tick asks it
/// (`ColonyBorderMapping.updatePending`, `:370-392`).
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Pending {
    /// The colony id, `overlays`' key.
    pub colony: i32,
    /// The name to label the polygons with.
    pub name: String,
    /// `enabled` and `rebuild` from [`Tracker::refresh`].
    pub decision: Decision,
}

/// What one event answered.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum Scanned {
    /// `overlays.get(dimension)` was empty: this dimension was never mapped
    /// (`:151-152`).
    NotTracked,
    /// The player did not leave the chunk he was in (`:121-122`).
    SameChunk,
    /// The square was walked.
    Swept(Sweep),
}

impl Scanned {
    /// The counts, when there are any.
    pub fn sweep(&self) -> Option<&Sweep> {
        match self {
            Scanned::Swept(sweep) => Some(sweep),
            Scanned::NotTracked | Scanned::SameChunk => None,
        }
    }
}

/// What stopping the mapping of a dimension hands back: the records to write and
/// the waypoints to remove (`ColonyBorderMapping.java:90-106`,
/// `ColonyDeathpoints.java:56-70`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Stopped {
    /// `border.json`'s content, id order.
    pub records: Vec<BorderOverlay>,
    /// The grave waypoints the map must drop; the graves stay remembered.
    pub waypoints: Vec<[i32; 3]>,
}

/// One field of `border.json`, before its defaults are filled in — the codec of
/// `ColonyBorderMapping.java:225-234`, with every `optionalFieldOf` left as an
/// `Option` so the defaults are the decoder's business and not a caller's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct RawBorder {
    pub dimension: Option<String>,
    pub id: Option<i32>,
    pub colony_name: Option<String>,
    pub colour: Option<i32>,
    pub licet: Option<bool>,
    pub chunks: Option<Vec<i64>>,
    pub loaded: Option<Vec<i64>>,
}

/// Why a `border.json` record could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum BorderRefusal {
    /// The record has no `dimension` field, and Java's codec would refuse it at
    /// load time (`:227` is a `fieldOf`, not an `optionalFieldOf`).
    MissingDimension,
    /// The record has no `id` (`:228`, same).
    MissingId,
}

/// Reads one `border.json` record, filling in the five optional fields with the
/// codec's own defaults (`:229-233`).
///
/// The defaults are the interesting part: a record written before the colour was
/// known carries `-1` (`:230`), not the `0x00ff00` a live overlay starts at — so
/// the first `updateInfo` after a load *always* sees a change and repaints, which
/// is what makes a stale `border.json` self-correcting.
pub fn decode(raw: RawBorder) -> Result<BorderOverlay, BorderRefusal> {
    let dimension = raw.dimension.ok_or(BorderRefusal::MissingDimension)?;
    let id = raw.id.ok_or(BorderRefusal::MissingId)?;
    let mut record = BorderOverlay::new(&dimension, id);
    // `optionalFieldOf("colony_name", null)` (`:229`) — absent means "no name
    // yet", which the port spells `""`.
    record.colony_name = raw.colony_name.unwrap_or_default();
    record.colour = raw.colour.unwrap_or(-1);
    record.permitted = raw.licet.unwrap_or(true);
    record.chunks = ChunkSet::from_packed(raw.chunks.unwrap_or_default());
    record.loaded = ChunkSet::from_packed(raw.loaded.unwrap_or_default());
    Ok(record)
}

/// Everything the six events touch, for one client session.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Session {
    options: MarkerOptions,
    last_player_chunk: Option<ChunkPos>,
    dimensions: BTreeMap<String, Dimension>,
}

impl Session {
    /// A session with no dimension mapped yet and no recorded chunk — where
    /// Java starts, except that the port starts with `None` where Java seeds
    /// `ChunkPos.ZERO` (`ColonyBorderMapping.java:42`).
    pub fn new(options: MarkerOptions) -> Session {
        Session {
            options,
            last_player_chunk: None,
            dimensions: BTreeMap::new(),
        }
    }

    /// The live options. Read on every refresh, never cached by a tracker
    /// (`:372-374`).
    pub fn options(&self) -> &MarkerOptions {
        &self.options
    }

    /// `jmap.setOptions(new JourneymapOptions())` (`JourneymapPlugin.java:77`):
    /// the values are replaced and **nothing is marked dirty** — the style
    /// comparison in [`Tracker::refresh`] is what notices, on the next tick.
    pub fn set_options(&mut self, options: MarkerOptions) {
        self.options = options;
    }

    /// The dimensions being mapped, by key.
    pub fn dimensions(&self) -> impl Iterator<Item = (&str, &Dimension)> + '_ {
        self.dimensions.iter().map(|(name, dimension)| (name.as_str(), dimension))
    }

    /// A dimension, if it is being mapped.
    pub fn dimension(&self, dimension: &str) -> Option<&Dimension> {
        self.dimensions.get(dimension)
    }

    /// The chunk the last scan ran from, if any.
    pub fn last_player_chunk(&self) -> Option<ChunkPos> {
        self.last_player_chunk
    }

    /// `MAPPING_STARTED` (`JourneymapPlugin.java:64-66` → `load`, `:68-85`):
    /// start tracking a dimension and take back the records a previous session
    /// saved.
    ///
    /// Answers `false` when the dimension is already tracked — Java returns
    /// immediately and does **not** re-read the file (`:71`), so a mapping
    /// restart cannot resurrect a colony the session has since erased.
    pub fn mapping_started(&mut self, dimension: &str, saved: Vec<BorderOverlay>) -> bool {
        if self.dimensions.contains_key(dimension) {
            return false;
        }
        let mut state = Dimension::new();
        for record in saved {
            // `dimensionOverlays.put(overlay.id, overlay)` (`:80-83`): a record
            // whose id repeats the last one wins, as in a `HashMap`.
            let colony = record.id;
            state.colonies.insert(
                colony,
                ColonyState {
                    record,
                    tracker: Tracker::new(),
                },
            );
        }
        self.dimensions.insert(dimension.to_owned(), state);
        true
    }

    /// `MAPPING_STOPPED` (`JourneymapPlugin.java:68-71`): unload the borders,
    /// hand back what `border.json` must be written with, and drop the
    /// dimension's waypoints while keeping its graves
    /// (`ColonyDeathpoints.unload`, `:56-70`).
    pub fn mapping_stopped(&mut self, dimension: &str) -> Option<Stopped> {
        let mut state = self.dimensions.remove(dimension)?;
        let mut stopped = Stopped {
            records: state.records(),
            waypoints: Vec::new(),
        };
        for graves in state.graves.values_mut() {
            stopped.waypoints.extend(graves.unload());
        }
        Some(stopped)
    }

    /// `ClientPlayerNetworkEvent.LoggingOut` (`EventListener.java:54-59`):
    /// `ColonyDeathpoints.clear()` (`:57`) and `removeAll(MOD_ID)` (`:58`).
    ///
    /// Returns how many cached waypoints were forgotten, which is the count the
    /// caller is about to drop from the map. **The borders are not touched**: a
    /// logout is not a mapping stop, and a colony's land has no reason to leave
    /// the map because the player did.
    pub fn logged_out(&mut self) -> usize {
        let mut forgotten = 0;
        for dimension in self.dimensions.values_mut() {
            for graves in dimension.graves.values_mut() {
                forgotten += graves.len();
                graves.clear();
            }
        }
        forgotten
    }

    /// `ColonyViewUpdatedModEvent` (`EventListener.java:82-89`): the colony's
    /// grave list arrives and the deathpoints are synchronised against it.
    ///
    /// Answers what [`Deathpoints::sync`] answers: which waypoints to remove,
    /// which graves still owe one, and whether the player is refused.
    pub fn colony_updated(
        &mut self,
        dimension: &str,
        colony: i32,
        graves: &std::collections::BTreeSet<[i32; 3]>,
        permitted: bool,
    ) -> GraveChange {
        let state = self
            .dimensions
            .entry(dimension.to_owned())
            .or_insert_with(Dimension::new);
        state
            .graves
            .entry(colony)
            .or_insert_with(Deathpoints::new)
            .sync(graves, permitted)
    }

    /// `ChunkEvent.Load` (`EventListener.java:61-72` →
    /// `ColonyDeathpoints.updateChunk`, `:120-151`): the pending graves of one
    /// chunk whose terrain just arrived.
    pub fn chunk_loaded(&mut self, dimension: &str, chunk: ChunkPos) -> Vec<[i32; 3]> {
        let Some(state) = self.dimensions.get_mut(dimension) else {
            return Vec::new();
        };
        let mut owed = Vec::new();
        for graves in state.graves.values() {
            owed.extend(graves.pending_in(chunk));
        }
        owed
    }

    /// Builds the waypoint of a pending grave, once its chunk has been read.
    pub fn grave_found(&mut self, dimension: &str, colony: i32, point: Deathpoint) -> bool {
        self.dimensions
            .get_mut(dimension)
            .and_then(|state| state.graves.get_mut(&colony))
            .is_some_and(|graves| graves.built(point))
    }

    /// Erases one chunk from **every** colony of **every** dimension — what Java
    /// does when `getOwningColony` answers `NO_COLONY_ID`
    /// (`ColonyBorderMapping.java:156-166`: the loop is over `overlays.values()`,
    /// the outer map, and not over this dimension's).
    ///
    /// Returns how many colonies changed. A chunk that changes hands therefore
    /// takes one scan to leave the old colony's outline, and that erasure is not
    /// limited to the dimension the player stands in.
    pub fn disown(&mut self, chunk: ChunkPos) -> usize {
        let mut gone = ChunkSet::new();
        gone.add_all([chunk]);
        let none = ChunkSet::new();

        let mut changed = 0;
        for dimension in self.dimensions.values_mut() {
            for state in dimension.colonies.values_mut() {
                let mut moved = state.record.update_chunks(&none, &gone);
                moved |= state.record.update_loaded_chunks(&none, &gone);
                if moved {
                    state.tracker.note();
                    changed += 1;
                }
            }
        }
        changed
    }

    /// `updateChunksAroundPlayer` + `updateChunk` (`:114-182`): walk the square
    /// around the player and apply what each cell says.
    ///
    /// `look` is the world — is the chunk empty, who owns it, does the colony
    /// keep it loaded — and `facts` is the colony manager. Both are closures
    /// because both are the caller's to answer; keeping them out of this type is
    /// what lets the whole rule be tested without a world.
    ///
    /// `dimension` must be the one the client world is in: Java returns before
    /// doing anything else when it is not (`:149`, `:118`), and a `Session` has no
    /// world to ask, so that test is the caller's.
    pub fn scan<L, F>(
        &mut self,
        dimension: &str,
        player: ChunkPos,
        render_distance: i32,
        max_colony_size: u32,
        look: L,
        facts: F,
    ) -> Scanned
    where
        L: Fn(ChunkPos) -> Cell,
        F: Fn(i32) -> Option<ColonyFacts>,
    {
        // `if (playerChunkPos.equals(lastPlayerChunk)) return;` (`:121-122`), and
        // the field is written before the loop, so a dimension that is not mapped
        // still consumes the movement — as in Java.
        if !should_rescan(self.last_player_chunk, player) {
            return Scanned::SameChunk;
        }
        self.last_player_chunk = Some(player);

        if !self.dimensions.contains_key(dimension) {
            return Scanned::NotTracked;
        }

        let square = ChunkSquare::around(player, range(render_distance, max_colony_size));
        let mut report = Sweep {
            cells: square.count() as u32,
            ..Sweep::default()
        };

        for chunk in walk(square) {
            match look(chunk) {
                Cell::Empty => report.empty += 1,
                Cell::Unowned => {
                    report.unowned += 1;
                    if self.disown(chunk) > 0 {
                        report.changed += 1;
                    }
                }
                Cell::Owned { colony, loaded } => {
                    let Some(facts) = facts(colony) else {
                        // Java would dereference a null view here (`:171`).
                        report.unresolved += 1;
                        continue;
                    };
                    if self.apply_cell(dimension, colony, chunk, loaded, &facts) {
                        report.changed += 1;
                    }
                }
            }
        }
        Scanned::Swept(report)
    }

    /// One owned cell: the claim set gains the chunk, the loaded band gains or
    /// loses it, and the colony's facts are written down (`:173-180`).
    fn apply_cell(
        &mut self,
        dimension: &str,
        colony: i32,
        chunk: ChunkPos,
        loaded: bool,
        facts: &ColonyFacts,
    ) -> bool {
        let Some(state) = self.dimensions.get_mut(dimension) else {
            return false;
        };
        let entry = state
            .colonies
            .entry(colony)
            .or_insert_with(|| ColonyState::new(dimension, colony));

        let mut added = ChunkSet::new();
        added.add_all([chunk]);
        let none = ChunkSet::new();

        let mut changed = entry.record.update_chunks(&added, &none);
        changed |= if loaded {
            entry.record.update_loaded_chunks(&added, &none)
        } else {
            entry.record.update_loaded_chunks(&none, &added)
        };
        // `updateInfo(colony, showColonyName, mainBorderIsHidden)` (`:179-180`):
        // the two flag arguments only relabel the live polygons, which
        // `overlay::plan` does from the options; the record keeps the name, the
        // colour and the permission.
        changed |= entry
            .record
            .update_info(&facts.name, facts.colour, facts.permitted);

        if changed {
            entry.tracker.note();
        }
        changed
    }

    /// `TickEvent.ClientTickEvent` END (`EventListener.java:91-101` →
    /// `updatePending`, `:370-392`): which colonies owe a redraw, and whether it
    /// is a build or a teardown.
    pub fn pending(&mut self, dimension: &str) -> Vec<Pending> {
        let options = self.options;
        let Some(state) = self.dimensions.get_mut(dimension) else {
            return Vec::new();
        };
        let mut owed = Vec::new();
        for (id, colony) in state.colonies.iter_mut() {
            let has_claimed = !colony.record.chunks.is_empty();
            let decision = colony
                .tracker
                .refresh(&options, colony.record.permitted, has_claimed);
            if decision.rebuild {
                owed.push(Pending {
                    colony: *id,
                    name: colony.record.colony_name.clone(),
                    decision,
                });
            }
        }
        owed
    }

    /// The plan was drawn (or the map was told to drop it): record how many
    /// overlays are live and clear the flag, which is what Java does **only**
    /// inside the `playerAccepts` blocks (`:396`, `:436`).
    ///
    /// A caller that could not draw — no polygons yet, the player has the display
    /// off — must not call this, and the next tick will ask again.
    pub fn built(&mut self, dimension: &str, colony: i32, live: usize) {
        if let Some(state) = self.dimensions.get_mut(dimension)
            && let Some(entry) = state.colonies.get_mut(&colony)
        {
            entry.tracker.built(live);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compatibility::markers::BorderStyle;
    use std::collections::BTreeSet;

    const OVERWORLD: &str = "minecraft:overworld";
    const NETHER: &str = "minecraft:the_nether";

    fn facts(name: &str, permitted: bool) -> ColonyFacts {
        ColonyFacts {
            name: name.to_owned(),
            colour: 0x00_FF_00u32 as i32,
            permitted,
        }
    }

    /// A session with the overworld mapped and one colony in it.
    fn session() -> Session {
        let mut session = Session::new(MarkerOptions::default());
        session.mapping_started(OVERWORLD, vec![BorderOverlay::new(OVERWORLD, 7)]);
        session
    }

    fn cell(colony: i32, loaded: bool) -> Cell {
        Cell::Owned { colony, loaded }
    }

    #[test]
    fn a_dimension_is_loaded_once_and_a_second_start_changes_nothing() {
        // `if (overlays.containsKey(dimension)) return;` (`:71`).
        let mut session = session();
        assert!(
            !session.mapping_started(OVERWORLD, vec![BorderOverlay::new(OVERWORLD, 99)]),
            "already tracked"
        );
        let records = session.dimension(OVERWORLD).map(Dimension::records).unwrap_or_default();
        assert_eq!(records.len(), 1, "the second call's records were ignored");
        assert_eq!(records[0].id, 7);
    }

    #[test]
    fn stopping_the_mapping_hands_back_the_records_in_id_order() {
        // `unload` saves `new ArrayList<>(dimensionOverlays.values())` (`:103-104`).
        let mut session = Session::new(MarkerOptions::default());
        let records = vec![
            BorderOverlay::new(OVERWORLD, 9),
            BorderOverlay::new(OVERWORLD, 2),
            BorderOverlay::new(OVERWORLD, 5),
        ];
        session.mapping_started(OVERWORLD, records);
        let stopped = session.mapping_stopped(OVERWORLD).expect("it was mapped");
        let ids: Vec<i32> = stopped.records.iter().map(|record| record.id).collect();
        assert_eq!(ids, vec![2, 5, 9]);
        assert!(session.dimension(OVERWORLD).is_none(), "and the dimension is forgotten");
        assert!(session.mapping_stopped(OVERWORLD).is_none());
    }

    #[test]
    fn a_scan_of_an_unmapped_dimension_does_nothing_but_still_consumes_the_move() {
        // `updateChunk` bails on a null overlay map (`:151-152`), after
        // `lastPlayerChunk` was already written (`:122`).
        let mut session = Session::new(MarkerOptions::default());
        let here = ChunkPos::new(3, 3);
        assert_eq!(
            session.scan(NETHER, here, 10, 20, |_| Cell::Empty, |_| None),
            Scanned::NotTracked
        );
        assert_eq!(session.last_player_chunk(), Some(here));
        assert_eq!(
            session.scan(NETHER, here, 10, 20, |_| Cell::Empty, |_| None),
            Scanned::SameChunk
        );
    }

    #[test]
    fn a_claimed_and_loaded_cell_fills_both_bands_and_a_cold_one_only_the_claim() {
        // `:175-178`.
        let mut session = session();
        let warm = ChunkPos::new(1, 1);
        let cold = ChunkPos::new(2, 2);
        let report = session
            .scan(
                OVERWORLD,
                ChunkPos::new(0, 0),
                0,
                1,
                |chunk| {
                    if chunk == warm {
                        cell(7, true)
                    } else if chunk == cold {
                        cell(7, false)
                    } else {
                        Cell::Unowned
                    }
                },
                |_| Some(facts("Aurore", true)),
            )
            .sweep()
            .copied()
            .expect("the overworld is mapped");
        assert_eq!(report.cells, 25, "the floor is 2, so (2 × 2 + 1)² even at render distance 0");
        let colony = session
            .dimension(OVERWORLD)
            .and_then(|dimension| dimension.colonies.get(&7))
            .expect("colony 7");
        assert!(colony.record.chunks.contains(warm) && colony.record.chunks.contains(cold));
        assert!(colony.record.loaded.contains(warm));
        assert!(!colony.record.loaded.contains(cold), "a cold chunk is not in the band");
        assert!(colony.tracker.is_dirty(), "the record moved, so a redraw is owed");
    }

    #[test]
    fn an_unowned_cell_erases_the_chunk_from_every_colony_of_every_dimension() {
        // `for (final Map<Integer, ColonyBorderOverlay> overlayMap : overlays.values())`
        // — the outer map, `:158-165`.
        let mut session = Session::new(MarkerOptions::default());
        session.mapping_started(OVERWORLD, vec![BorderOverlay::new(OVERWORLD, 7)]);
        session.mapping_started(NETHER, vec![BorderOverlay::new(NETHER, 3)]);
        let shared = ChunkPos::new(4, 4);
        // Two different player chunks, both with `shared` in their square, because
        // the second scan of one chunk answers `SameChunk` (`:121-122`).
        for (dimension, player) in [(OVERWORLD, ChunkPos::new(4, 4)), (NETHER, ChunkPos::new(5, 4))] {
            session.scan(
                dimension,
                player,
                0,
                1,
                |chunk| if chunk == shared { cell(7, true) } else { Cell::Empty },
                |_| Some(facts("Aurore", true)),
            );
        }
        // Now the chunk changes hands and nobody owns it.
        let erased = session.disown(shared);
        assert_eq!(erased, 2, "both dimensions held it");
        for dimension in [OVERWORLD, NETHER] {
            for colony in session.dimension(dimension).unwrap().colonies.values() {
                assert!(!colony.record.chunks.contains(shared));
                assert!(!colony.record.loaded.contains(shared));
            }
        }
    }

    #[test]
    fn a_colony_nothing_knows_is_counted_and_changes_nothing() {
        // Java would throw at `:171`; the port refuses the cell.
        let mut session = session();
        let report = session
            .scan(
                OVERWORLD,
                ChunkPos::new(0, 0),
                0,
                1,
                |_| cell(42, true),
                |_| None,
            )
            .sweep()
            .copied()
            .expect("mapped");
        assert_eq!(report.unresolved, 25, "every cell of the 5 × 5 square");
        assert_eq!(report.changed, 0);
        assert!(
            session
                .dimension(OVERWORLD)
                .is_some_and(|dimension| !dimension.colonies.contains_key(&42)),
            "a phantom colony gets no record"
        );
    }

    #[test]
    fn a_logout_forgets_the_graves_and_keeps_the_land() {
        // `EventListener.java:57-58` against `border.json`'s whole purpose.
        let mut session = session();
        let graves: BTreeSet<[i32; 3]> = [[0, 64, 0]].into_iter().collect();
        session.colony_updated(OVERWORLD, 7, &graves, true);
        assert_eq!(session.logged_out(), 1, "one grave was remembered");
        let dimension = session.dimension(OVERWORLD).expect("the dimension stays");
        assert!(dimension.colonies.contains_key(&7), "the border survives");
        assert!(
            dimension.graves.get(&7).is_some_and(Deathpoints::is_empty),
            "the graves do not"
        );
    }

    #[test]
    fn an_update_with_a_grave_owes_a_waypoint_and_one_without_the_permission_takes_it_away() {
        // `updateGraves` (`:80-111`).
        let mut session = session();
        let graves: BTreeSet<[i32; 3]> = [[0, 64, 0]].into_iter().collect();
        let first: GraveChange = session.colony_updated(OVERWORLD, 7, &graves, true);
        assert_eq!(first.pending, vec![[0, 64, 0]]);
        assert!(!first.refused);
        let refused = session.colony_updated(OVERWORLD, 7, &graves, false);
        assert!(refused.refused);
        let nothing = BTreeSet::new();
        assert_eq!(
            session.colony_updated(OVERWORLD, 7, &nothing, true),
            GraveChange::default()
        );
    }

    #[test]
    fn a_chunk_that_loads_reports_its_pending_graves() {
        // `updateChunk` (`:143-149`).
        let mut session = session();
        let graves: BTreeSet<[i32; 3]> = [[0, 64, 0], [40, 64, 0]].into_iter().collect();
        session.colony_updated(OVERWORLD, 7, &graves, true);
        assert_eq!(session.chunk_loaded(OVERWORLD, ChunkPos::new(0, 0)), vec![[0, 64, 0]]);
        // `[40, 64, 0]` is in chunk `(2, 0)` — `x >> 4` and `z >> 4`, and the y is
        // not a chunk coordinate at all.
        assert_eq!(session.chunk_loaded(OVERWORLD, ChunkPos::new(2, 0)), vec![[40, 64, 0]]);
        assert!(session.chunk_loaded(OVERWORLD, ChunkPos::new(2, 2)).is_empty());
        assert!(session.chunk_loaded(NETHER, ChunkPos::new(0, 0)).is_empty());
    }

    #[test]
    fn a_tick_owes_a_redraw_once_and_then_stops() {
        // `updatePending` (`:370-392`) then `dirty = false` inside the draw
        // (`:396`).
        let mut session = session();
        session
            .scan(OVERWORLD, ChunkPos::new(0, 0), 0, 1, |_| cell(7, true), |_| {
                Some(facts("Aurore", true))
            });
        let owed = session.pending(OVERWORLD);
        assert_eq!(owed.len(), 1);
        assert_eq!(owed[0].colony, 7);
        assert_eq!(owed[0].name, "Aurore");
        assert!(owed[0].decision.rebuild && owed[0].decision.enabled);

        session.built(OVERWORLD, 7, 2);
        assert!(session.pending(OVERWORLD).is_empty(), "drawn, so nothing is owed");
    }

    #[test]
    fn an_unbuilt_tick_keeps_asking_and_a_new_option_starts_it_again() {
        // `built` is the caller's word; without it the flag stays (`:396`).
        let mut session = session();
        session
            .scan(OVERWORLD, ChunkPos::new(0, 0), 0, 1, |_| cell(7, true), |_| {
                Some(facts("Aurore", true))
            });
        assert_eq!(session.pending(OVERWORLD).len(), 1);
        assert_eq!(session.pending(OVERWORLD).len(), 1, "still owed");
        session.built(OVERWORLD, 7, 2);
        let mut options = MarkerOptions::default();
        options.border_minimap = BorderStyle::Hidden;
        session.set_options(options);
        assert_eq!(session.pending(OVERWORLD).len(), 1, "the style moved");
    }

    #[test]
    fn a_permission_taken_away_is_a_teardown_the_tick_asks_for() {
        // `:380`: `!enabled && !overlays.isEmpty()`.
        let mut session = session();
        session
            .scan(OVERWORLD, ChunkPos::new(0, 0), 0, 1, |_| cell(7, true), |_| {
                Some(facts("Aurore", true))
            });
        session.built(OVERWORLD, 7, 2);
        session
            .scan(OVERWORLD, ChunkPos::new(1, 0), 0, 1, |_| cell(7, true), |_| {
                Some(facts("Aurore", false))
            });
        let owed = session.pending(OVERWORLD);
        assert_eq!(owed.len(), 1);
        assert!(!owed[0].decision.enabled);
        assert!(owed[0].decision.rebuild);
    }

    #[test]
    fn a_border_record_fills_the_codecs_defaults_and_refuses_what_is_missing() {
        // `optionalFieldOf` for five fields (`:229-233`), `fieldOf` for two (`:227-228`).
        let decoded = decode(RawBorder {
            dimension: Some(OVERWORLD.to_owned()),
            id: Some(12),
            ..RawBorder::default()
        })
        .expect("dimension and id are enough");
        assert_eq!(decoded.id, 12);
        assert_eq!(decoded.colony_name, "");
        assert_eq!(decoded.colour, -1, "a loaded record with no colour starts below 0x00ff00");
        assert!(decoded.permitted, "`licet` defaults to true");
        assert!(decoded.chunks.is_empty() && decoded.loaded.is_empty());

        assert_eq!(
            decode(RawBorder {
                dimension: None,
                id: Some(1),
                ..RawBorder::default()
            }),
            Err(BorderRefusal::MissingDimension)
        );
        assert_eq!(
            decode(RawBorder {
                dimension: Some(OVERWORLD.to_owned()),
                id: None,
                ..RawBorder::default()
            }),
            Err(BorderRefusal::MissingId)
        );
    }

    #[test]
    fn a_loaded_record_repaints_on_its_first_update_because_minus_one_is_not_green() {
        // The `-1` default against `INITIAL_COLOUR` (`0x00ff00`): `updateInfo`
        // compares the two and answers "changed".
        let record = decode(RawBorder {
            dimension: Some(OVERWORLD.to_owned()),
            id: Some(1),
            colour: Some(-1),
            ..RawBorder::default()
        })
        .expect("readable");
        let mut record = record;
        assert!(record.update_info("Aurore", 0x00FF_00, true), "the colour moved from -1");
        assert!(!record.update_info("Aurore", 0x00FF_00, true), "and then it is stable");
    }
}
