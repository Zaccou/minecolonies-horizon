//! Which cells the border is looked at in, in which order, and what stops the
//! look: the square around the player, the empty chunks, the unowned ones.
//!
//! Java reference: `ColonyBorderMapping.updateChunksAroundPlayer`
//! (`v6/ColonyBorderMapping.java:114-135`) and `updateChunk` (`:144-182`).
//!
//! # The square, and the two numbers that make it
//!
//! `range = max(max(renderDistance - 2, 2), maxColonySize)` (`:124`). The `- 2`
//! keeps the outermost chunks out — a chunk at the rim is the one vanilla has
//! not finished loading — the floor of `2` stops a tiny render distance from
//! making the scan empty, and `maxColonySize` lets a colony that is wider than
//! the render distance still be outlined, since its land is known from the claim
//! packet and not from the terrain. The three are measured in chunks and the
//! square is `ChunkSquare::around(player, range)` — `(2r+1)²` cells, corners
//! included.
//!
//! **The default `maxColonySize` is 20**, so a player on a normal render
//! distance scans 41 × 41 chunks around himself, and a player at render
//! distance 8 *still* scans 41 × 41 — the config, not the view, is the floor.
//!
//! # What stops the scan, in the order Java tests it
//!
//! 1. no world, or the world is not this dimension → nothing (`:118`, `:149`);
//! 2. the player has not left the chunk he was in → nothing (`:121-122`);
//! 3. this dimension was never `load`ed → nothing (`:151-152`);
//! 4. the chunk is empty → the cell is skipped and **never asked who owns it**
//!    (`:130`).
//!
//! (4) is the one that matters for the shape of the rule: `mc.level.getChunk(x,
//! z)` *loads* the chunk it is asked for, and a chunk that generation has just
//! made is empty, so the scan sees a band of freshly created chunks at its rim
//! and drops them. Asking them who owns them would answer "nobody" and erase the
//! colony's own outline at the rim of the view — which is exactly the bug (4)
//! exists to prevent.
//!
//! # The three answers, once a cell is asked
//!
//! | `getOwningColony(chunk)` | `ticketedChunks` | cell | the outline does |
//! | --- | --- | --- | --- |
//! | `NO_COLONY_ID` (0) | — | [`Cell::Unowned`] | erases the chunk from **every** colony and **every** dimension (`:156-166`) |
//! | an id | yes | [`Cell::Owned`] with `loaded: true` | fills the claim *and* the loaded band |
//! | an id | no | [`Cell::Owned`] with `loaded: false` | fills the claim, empties the loaded band |
//!
//! The second and third rows are the same chunk in two states: **claimed** is the
//! outline, **loaded** is the band inside it. A claim is never dropped because
//! the chunk unloads — [`Cell`] carries the claim as a fact and the load as a
//! separate fact, and the two bands are two separate sets.

use crate::base::constants::NO_COLONY_ID;
use crate::base::coords::{ChunkPos, ChunkSquare};
use crate::compatibility::Documented;

/// How many chunks the render distance is shortened by before it becomes the
/// scan radius: `renderDistance().get() - 2` (`ColonyBorderMapping.java:124`).
///
/// The vanilla rim of the client's view is where chunks exist but are not
/// finished; two chunks in is the first ring Java trusts.
pub const RENDER_MARGIN: Documented<i32> =
    Documented::new(2, "ColonyBorderMapping.java:124");

/// The floor under the render-distance term: `Math.max(…, 2)` (`:124`), so a
/// render distance of 1 still scans a 5 × 5 square around the player.
pub const SCAN_FLOOR: Documented<i32> = Documented::new(2, "ColonyBorderMapping.java:124");

/// The chunk `lastPlayerChunk` starts at, before the player has ever moved:
/// `private static ChunkPos lastPlayerChunk = ChunkPos.ZERO`
/// (`ColonyBorderMapping.java:42`).
///
/// **A quirk, kept.** Because the field starts at `(0, 0)` and not at "nothing
/// yet", a player who logs in already standing in chunk `(0, 0)` gets no scan at
/// all until he steps out of it: the very first call answers "same chunk" and
/// returns (`:121-122`). The port keeps the value and not the bug — see
/// [`should_rescan`], whose `last` is an `Option` — and the divergence is named in
/// `RAPPORT.md`, « Une quirk gardée, une corrigée ».
pub const LAST_PLAYER_CHUNK_INITIAL: Documented<ChunkPos> =
    Documented::new(ChunkPos::new(0, 0), "ColonyBorderMapping.java:42");

/// The scan radius around the player, in chunks: `max(max(renderDistance - 2,
/// 2), maxColonySize)` (`ColonyBorderMapping.java:124`).
///
/// `max_colony_size` is `u32` here because that is what
/// `crate::base::constants::MAX_COLONY_SIZE` is; the cast to `i32` is safe for
/// every value the config accepts (`1..=250`, `ServerConfiguration.java:164`).
pub fn range(render_distance: i32, max_colony_size: u32) -> i32 {
    let rendered = (render_distance - RENDER_MARGIN.value).max(SCAN_FLOOR.value);
    rendered.max(max_colony_size as i32)
}

/// The cells the scan walks, as `ChunkSquare::around` (`:125-128`): `chunkX`
/// from `-range` to `range`, `chunkZ` inside it, both inclusive.
///
/// `walk` yields them in **Java's order** and not in the square's natural one.
/// The order is unobservable in the result (six independent `|=` on a set) but a
/// test can pin it, and a pinned order is one less thing to wonder about when a
/// count disagrees.
pub fn walk(square: ChunkSquare) -> impl Iterator<Item = ChunkPos> {
    (square.min.x..=square.max.x)
        .flat_map(move |x| (square.min.z..=square.max.z).map(move |z| ChunkPos::new(x, z)))
}

/// One cell's answer, after the empty test.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum Cell {
    /// `chunk.isEmpty()` (`:130`): never asked who owns it.
    Empty,
    /// `getOwningColony(chunk) == NO_COLONY_ID` (`:156`). The chunk must be
    /// erased from every outline that still believes it (see
    /// [`crate::compat_journeymap::session::Session::disown`]).
    Unowned,
    /// An owned chunk, with the one per-chunk fact Java asks next:
    /// `colony.getTicketedChunks().contains(chunk.getPos().toLong())` (`:171`).
    Owned { colony: i32, loaded: bool },
}

impl Cell {
    /// The colony that must be erased from every outline, when this cell says so.
    pub fn erasure(self) -> Option<()> {
        match self {
            Cell::Unowned => Some(()),
            Cell::Empty | Cell::Owned { .. } => None,
        }
    }

    /// Which band this cell puts the chunk in: both, the claim alone, or none.
    pub fn bands(self) -> (bool, bool) {
        match self {
            Cell::Empty | Cell::Unowned => (false, false),
            Cell::Owned { loaded, .. } => (true, loaded),
        }
    }
}

/// `chunk.isEmpty()` first, then the owner, then the load — Java's order
/// (`:130`, `:155`, `:171`).
///
/// The order is not cosmetic: an empty chunk that is nonetheless owned (a claim
/// whose terrain has not been generated yet, which happens in a dimension the
/// player only visits) is [`Cell::Empty`], because Java `continue`s before
/// asking. A port that asked the owner first would add chunks to an outline the
/// player cannot see, and would then erase them a tick later when generation
/// writes terrain into them.
pub fn classify(empty: bool, owner: i32, loaded: bool) -> Cell {
    if empty {
        Cell::Empty
    } else if owner == NO_COLONY_ID {
        Cell::Unowned
    } else {
        Cell::Owned {
            colony: owner,
            loaded,
        }
    }
}

/// The `lastPlayerChunk` rule: a scan happens only when the player's chunk
/// differs from the one recorded (`ColonyBorderMapping.java:121-122`).
///
/// `last` is an `Option` and not [`LAST_PLAYER_CHUNK_INITIAL`]: Java's `(0, 0)`
/// seed makes the first scan of a player standing in chunk `(0, 0)` never
/// happen. The port does the first scan unconditionally and then Java's
/// comparison, which is the same behaviour for every player except that one, and
/// the right one for him too.
pub fn should_rescan(last: Option<ChunkPos>, now: ChunkPos) -> bool {
    last != Some(now)
}

/// What one sweep visited and what it changed, so a caller can log it and a test
/// can count it. Java returns nothing at all (`updateChunksAroundPlayer` is
/// `void`); every number here is a count of one of its branches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Sweep {
    /// Cells in the square, `(2r + 1)²`.
    pub cells: u32,
    /// Cells Java `continue`s over because the chunk is empty (`:130`).
    pub empty: u32,
    /// Cells that answered `NO_COLONY_ID` and erased their chunk everywhere
    /// (`:156-166`).
    pub unowned: u32,
    /// Cells whose colony the caller could not resolve. Java dereferences the
    /// view at `:171` whether it exists or not; the port refuses the cell and
    /// counts it (`RAPPORT.md`, « Deux bugs trouvés dans le Java »).
    pub unresolved: u32,
    /// Cells whose overlay set actually changed — `updateChunks`,
    /// `updateLoadedChunks` or `updateInfo` answered true (`:175-180`).
    pub changed: u32,
}

impl Sweep {
    /// The cells that produced a drawing decision at all: everything but the
    /// empty ones.
    pub fn seen(&self) -> u32 {
        self.cells - self.empty
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::constants::MAX_COLONY_SIZE;

    #[test]
    fn the_default_config_wins_over_a_small_render_distance() {
        // `Math.max(Math.max(rd - 2, 2), maxColonySize)` (`:124`).
        assert_eq!(range(32, MAX_COLONY_SIZE), 30, "the render distance speaks here");
        assert_eq!(range(8, MAX_COLONY_SIZE), 20, "the config, not the view, is the floor");
        assert_eq!(range(0, MAX_COLONY_SIZE), 20, "the floor of 2 is below the config");
        assert_eq!(range(1, 1), SCAN_FLOOR.value, "a tiny config cannot make the scan empty");
        // `max(max(rd - 2, 2), maxColonySize)`: the two terms are not added, so a
        // render distance of 250 with a config of 1 answers 248 and not 250.
        assert_eq!(range(250, 1), 248);
    }

    #[test]
    fn the_square_is_two_r_plus_one_a_side_with_its_corners() {
        let square = ChunkSquare::around(ChunkPos::new(0, 0), 2);
        assert_eq!(square.side(), 5);
        assert_eq!(walk(square).count() as i32, square.count());
        let corner = ChunkPos::new(-2, -2);
        assert!(walk(square).any(|chunk| chunk == corner), "corners are scanned too");
    }

    #[test]
    fn the_walk_visits_x_first_then_z_inside_it() {
        // `for (chunkX) { for (chunkZ) }`, `:125-128`.
        let square = ChunkSquare::around(ChunkPos::new(0, 0), 1);
        let visited: Vec<ChunkPos> = walk(square).collect();
        assert_eq!(visited.len(), 9);
        assert_eq!(visited[0], ChunkPos::new(-1, -1));
        assert_eq!(visited[1], ChunkPos::new(-1, 0));
        assert_eq!(visited[2], ChunkPos::new(-1, 1));
        assert_eq!(visited[3], ChunkPos::new(0, -1));
        assert_eq!(visited[8], ChunkPos::new(1, 1));
    }

    #[test]
    fn an_empty_chunk_is_never_asked_who_owns_it() {
        // `:130` before `:155`, in that order.
        assert_eq!(classify(true, 7, true), Cell::Empty);
        assert_eq!(classify(true, NO_COLONY_ID, false), Cell::Empty);
        assert_eq!(classify(false, NO_COLONY_ID, false), Cell::Unowned);
        assert_eq!(
            classify(false, 7, true),
            Cell::Owned { colony: 7, loaded: true }
        );
    }

    #[test]
    fn a_claimed_chunk_that_is_not_loaded_still_draws_its_outline() {
        // `:175-178`: the claim is added either way, only the loaded band differs.
        let cold = Cell::Owned {
            colony: 3,
            loaded: false,
        };
        assert_eq!(cold.bands(), (true, false));
        let warm = Cell::Owned {
            colony: 3,
            loaded: true,
        };
        assert_eq!(warm.bands(), (true, true));
        assert_eq!(Cell::Unowned.bands(), (false, false));
        assert_eq!(Cell::Empty.bands(), (false, false), "an empty chunk draws nothing");
    }

    #[test]
    fn only_an_unowned_cell_erases_an_outline() {
        assert_eq!(Cell::Unowned.erasure(), Some(()));
        assert_eq!(Cell::Empty.erasure(), None);
        assert_eq!(
            Cell::Owned { colony: 1, loaded: false }.erasure(),
            None,
            "a loaded or unloaded claim is never erased by a scan"
        );
    }

    #[test]
    fn the_first_scan_always_happens_even_in_chunk_zero() {
        // Java's seed is `ChunkPos.ZERO` (`:42`), so there the first scan is
        // skipped; the port's `None` is the same rule without the hole.
        assert!(should_rescan(None, LAST_PLAYER_CHUNK_INITIAL.value));
        assert!(!should_rescan(Some(ChunkPos::new(4, -4)), ChunkPos::new(4, -4)));
        assert!(should_rescan(Some(ChunkPos::new(4, -4)), ChunkPos::new(5, -4)));
        assert!(should_rescan(Some(ChunkPos::new(4, -4)), ChunkPos::new(4, -5)));
    }

    #[test]
    fn a_sweep_counts_every_branch_but_the_displayed_total() {
        let sweep = Sweep {
            cells: 9,
            empty: 4,
            unowned: 1,
            unresolved: 0,
            changed: 3,
        };
        assert_eq!(sweep.seen(), 5, "the empty cells are not seen");
    }
}
