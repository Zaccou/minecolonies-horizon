//! A world for the tests: the cells a body may stand in, and the world's height.
//!
//! It answers [`SpawnWorld`] and nothing else, which is all the proxy asks. A
//! test names the standable cells one by one, so "which cell the scan picks" is
//! a property of the scan and not of a block palette.

use std::collections::BTreeSet;

use crate::pathfinding::Pos;

use super::spawn::SpawnWorld;

/// The scan's world: the standable cells, and the height range it may look in.
pub struct Floor {
    /// The cells a body could stand in — `checkValidSpawn`'s answer, without the
    /// block reads behind it.
    pub stands: BTreeSet<Pos>,
    /// `WorldUtil.isInWorldHeight`'s bounds, as Java's own pair: `minY` and
    /// `maxY`, the lower included and the upper not — `minY < y < maxY`
    /// (`WorldUtil.java:368-372`).
    pub heights: (i32, i32),
    /// When true, every cell within `heights` stands: the world where the scan
    /// finds something on its first try.
    pub all: bool,
}

impl Floor {
    /// An empty world, with a Minecraft-shaped height range.
    pub fn new() -> Floor {
        Floor {
            stands: BTreeSet::new(),
            heights: (-64, 320),
            all: false,
        }
    }

    /// A world whose only standable cells are these.
    pub fn only(cells: &[Pos]) -> Floor {
        Floor {
            stands: cells.iter().copied().collect(),
            ..Floor::new()
        }
    }

    /// A world where a body stands anywhere inside the height range.
    pub fn everywhere() -> Floor {
        Floor {
            all: true,
            ..Floor::new()
        }
    }
}

impl SpawnWorld for Floor {
    fn is_valid_spawn(&self, pos: Pos) -> bool {
        if self.all {
            self.in_height(pos[1])
        } else {
            self.stands.contains(&pos)
        }
    }

    fn in_height(&self, y: i32) -> bool {
        y > self.heights.0 && y < self.heights.1
    }
}
