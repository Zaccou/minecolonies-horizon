//! Crossing what a walker cannot walk through: doors, gates, hatches, ladders,
//! fences, one-block ledges — and the waypoint chain of a far target.
//!
//! **What this answers in one sentence.** Given the cell in the way, the two
//! cells of the move and the job's [`Options`], [`traverse`] says where the body
//! ends up and what must be written to the world — or refuses *by name*.
//!
//! **The brief named two files, and they are not about doors.**
//! `proxy/AbstractWalkToProxy.java` (320 lines) and
//! `proxy/EntityCitizenWalkToProxy.java` (303) are the *waypoint* proxy: for a
//! target further than twenty blocks, a citizen walks a chain of colony
//! waypoints — or a miner's shaft nodes — instead of aiming straight at the
//! target. There is no `DoorBlock`, no `LadderBlock`, no fence in either file.
//! They are ported, faithfully and separately, in [`waypoint`].
//!
//! The rules that let a citizen pass a door, climb a ladder or be stopped by a
//! fence live in four other files, and this module is their cascade:
//!
//! | Order | Sort | Java |
//! | --- | --- | --- |
//! | 1 | [`Sort::Fence`] | `SurfaceType.java:70-77` — refused before anything is looked at |
//! | 2 | [`Sort::Trapdoor`] | `AbstractPathJob.java:1396-1443` — inside the `blocksMotion` branch, before doors |
//! | 3 | [`Sort::Door`] | `AbstractPathJob.java:1445` — `canEnterDoors` |
//! | 4 | [`Sort::IronDoor`] | same line; nothing in Java opens it — see below |
//! | 5 | [`Sort::Gate`] | `AbstractPathJob.java:1446-1447` — `canEnterGates` |
//! | 6 | [`Sort::Ladder`] | `PathfindingUtils.java:367-376`, `:379-445` |
//! | 7 | [`Sort::Step`] | `AbstractPathJob.java:1560-1574` — `MAX_JUMP_HEIGHT`, `:1558` |
//!
//! **The order is Java's, not the brief's.** The brief lists doors first; Java
//! refuses a fence before it ever asks whether a block is a door
//! (`SurfaceType.java:70` against `:79`), and decides a trapdoor inside the
//! `blocksMotion` branch that no door can reach (`AbstractPathJob.java:1396`
//! against `:1443`). A caller assembling its own `if` chain gets a different
//! answer for a cell that is two of these at once — a ladder inside a doorway,
//! a hatch inside a fence — which is why the order is data ([`ORDER`]) and a
//! test pins it.
//!
//! **What a proxy returns.** [`Verdict::Pass`] carries a [`Crossing`]: where the
//! body ends up (not always the cell it aimed at — a ledge is stepped *onto*),
//! how the move is priced ([`NodeKind`]) and, for a door or a gate that is shut,
//! the [`Opening`] the caller must write first. [`Verdict::Deny`] carries a
//! [`Deny`], which is a name and a Java line, never a silent `None`.
//!
//! **Why an `Opening` and not a world write.** The verbs exist —
//! `level_set_block(level, pos, state, flags)`
//! (`crates/horizon-mod-vocab/src/host/levels.rs:902-909`) and
//! `block_state_id("minecraft:oak_door[facing=north,half=lower,open=true]")`
//! (`host/block_states.rs:25-31`). This module calls neither: like the rest of
//! `entity_pathfinding` it holds rules and values and lets the caller write, so
//! every rule below is checked with no game and no wasm. The caller may equally
//! hand the job to the engine — `mob_set_can_open_doors` (`host/mobs.rs:342`)
//! makes the engine's own follower open doors — but then nothing tells it
//! *which* door the search crossed. `proxy_walk/MANQUANT.md` §1 has the account.
//!
//! **What is not here**, each with its cost:
//!
//! - **The head cell.** Java evaluates a move twice, feet and head, and passes
//!   `head` into the hatch rules so `parentY` becomes `parent.y + 1`
//!   (`AbstractPathJob.java:1394-1404`, `:1493-1504`). The port models the feet
//!   cell only: a hatch a body could pass with its head but not its feet is
//!   refused. `MANQUANT.md` §2.
//! - **Domum's `PanelBlock`,** which follows the hatch rule in the same Java
//!   branch (`:1396`) and has no facts of its own here.
//! - **The miner's shaft proxy** (`EntityCitizenWalkToProxy.getMinerProxy`,
//!   `:99-231`): it needs `BuildingMiner`, `MinerLevel` and `MineNode`, which
//!   belong to the `building` and `jobs` ports. `MANQUANT.md` §3.

pub mod waypoint;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use crate::pathfinding::{
    MAX_JUMP_HEIGHT, NodeKind, Path, Pos, Refusal as SearchRefusal, Request, Surface, WorldView,
    down, plan_with, up,
};

use super::{ClimbFacts, Options, is_ladder, sq};

/// The highest step a body can take, in blocks, as the port compares it: Java's
/// `targetMaxY - parentMaxY < MAX_JUMP_HEIGHT` (`AbstractPathJob.java:1558`),
/// with the top of the feet cell standing on a full floor, is the shape's own
/// height.
pub const STEP_CEILING: f64 = MAX_JUMP_HEIGHT;

/// `HALF_A_BLOCK = 0.5` (`api/util/constant/PathingConstants.java:49`), the
/// slack the stair clause of the jump allows on the floor under the body
/// (`AbstractPathJob.java:1562`).
pub const HALF_A_BLOCK: f64 = 0.5;

/// A horizontal direction, as `BlockPosUtil.getXZFacing` names it
/// (`BlockPosUtil.java:797-816`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the four horizontal directions of a block face
pub enum Dir {
    /// Toward `-z`.
    North,
    /// Toward `+x`.
    East,
    /// Toward `+z`.
    South,
    /// Toward `-x`.
    West,
}

impl Dir {
    /// The direction from `from` to `into`, or `None` when the move has no
    /// horizontal part — Java answers `Direction.UP` there
    /// (`BlockPosUtil.java:815`), which is not a direction of a block face and
    /// is kept as the absence of one.
    ///
    /// The axis order is Java's: x first, so a move that changes both answers
    /// its x part (`:799-806`).
    pub fn of_move(from: Pos, into: Pos) -> Option<Dir> {
        if into[0] > from[0] {
            Some(Dir::East)
        } else if into[0] < from[0] {
            Some(Dir::West)
        } else if into[2] < from[2] {
            Some(Dir::North)
        } else if into[2] > from[2] {
            Some(Dir::South)
        } else {
            None
        }
    }

    /// `Direction.getOpposite`, used by the hatch rules
    /// (`AbstractPathJob.java:1429`, `:1717`).
    pub const fn opposite(self) -> Dir {
        match self {
            Dir::North => Dir::South,
            Dir::East => Dir::West,
            Dir::South => Dir::North,
            Dir::West => Dir::East,
        }
    }

    /// The name this direction is written under in a report.
    pub const fn name(self) -> &'static str {
        match self {
            Dir::North => "north",
            Dir::East => "east",
            Dir::South => "south",
            Dir::West => "west",
        }
    }
}

/// `net.minecraft.world.level.block.state.properties.Half`, the property a door
/// and a hatch carry (`DoorBlock.HALF`, `TrapDoorBlock.HALF`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: vanilla's two halves
pub enum Half {
    /// The lower cell of a two-cell block.
    Lower,
    /// The cell above it.
    Upper,
}

/// The four block-side facts `PathfindingUtils.isLadder` asks, without the two
/// that come from the job's [`Options`].
///
/// Splitting them is deliberate: a block does not know whether the walker may
/// climb a vine. [`Climbable::facts`] joins the halves, so the rule itself is
/// [`is_ladder`] and not a second copy of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Climbable {
    /// A `LadderBlock` (`PathfindingUtils.java:374`).
    pub ladder: bool,
    /// In `ModTags.freeClimbBlocks` (`:375`).
    pub free_climb: bool,
    /// In `BlockTags.CLIMBABLE` — a vine, a scaffolding, a twisting vine
    /// (`:373`).
    pub climbable_tag: bool,
    /// `isLiquid(state)` (`:369`).
    pub liquid: bool,
}

impl Climbable {
    /// The six facts `isLadder` reads: these four, plus `canClimbAdvanced` and
    /// `walkUnderWater` from the job (`PathingOptions.java:110`, `:120`).
    pub fn facts(&self, options: &Options) -> ClimbFacts {
        ClimbFacts {
            ladder: self.ladder,
            free_climb: self.free_climb,
            climbable_tag: self.climbable_tag,
            liquid: self.liquid,
            advanced: options.climb_advanced,
            under_water: options.under_water,
        }
    }
}

/// What the cell in the way is, as the seven Java branches see it.
///
/// One variant per branch, and the caller fills exactly one: whatever it reads
/// from `level_block_state` (`host/levels.rs:304-331`) — the block's key and its
/// properties — is the whole input.
#[derive(Clone, Copy, Debug, PartialEq)]
// exhaustive: one variant per Java branch the chain tests
pub enum Blocked {
    /// A fence, a wall, a colony hut block, bamboo: `SurfaceType.java:70-77`.
    Fence,
    /// A `FenceGateBlock`: `SurfaceType.java:79`, `AbstractPathJob.java:1446`.
    Gate {
        /// `FenceGateBlock.OPEN`.
        open: bool,
    },
    /// A `DoorBlock` — wooden or iron, they are one class in vanilla; `iron`
    /// is the property Java names nowhere.
    Door {
        /// `DoorBlock.OPEN`.
        open: bool,
        /// An `IronDoorBlock`, which no hand opens.
        iron: bool,
        /// `DoorBlock.HALF`: the opening is written on the lower cell.
        half: Half,
    },
    /// A `TrapdoorBlock`: `SurfaceType.java:96-99` for the closed one,
    /// `AbstractPathJob.java:1396-1443` for the open one.
    Trapdoor {
        /// `TrapDoorBlock.OPEN`.
        open: bool,
        /// `TrapDoorBlock.FACING` — the face the hatch is hinged on.
        facing: Dir,
        /// The cell above the hatch is free: `AbstractPathJob.java:1536`.
        headroom: bool,
    },
    /// A climbable: `PathfindingUtils.java:367-376`.
    Ladder {
        /// The block-side facts of `isLadder`.
        climb: Climbable,
        /// `LadderBlock.FACING` — the block the rungs hang on, so the body
        /// stands on its `opposite` side (`PathfindingUtils.java:255`).
        facing: Option<Dir>,
    },
    /// Anything else with a collision shape — stone, dirt, a colony decoration.
    Solid {
        /// `ShapeUtil.max(shape, Axis.Y)`, in blocks over the cell's own floor.
        top: f32,
        /// Nothing at head height in this cell: `AbstractPathJob.java:1536`.
        headroom: bool,
        /// `StairBlock.FACING` for a bottom stair, else `None`
        /// (`AbstractPathJob.java:1562-1574`).
        stair: Option<Dir>,
    },
}

/// What a proxy that let the move through says about it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crossing {
    /// Where the body's feet end up. Not always the cell it aimed at: a ledge
    /// is stepped onto (`AbstractPathJob.java:1560` returns `y + 1`).
    pub to: Pos,
    /// How the step is priced, which is also what a `WorldView` reports.
    pub kind: NodeKind,
    /// What the caller must write before the body walks, when the cell was
    /// shut.
    pub open: Option<Opening>,
    /// For a climb: the face the rungs hang on, so a caller can aim the body at
    /// the other side (`PathfindingUtils.java:236-241`).
    pub facing: Option<Dir>,
}

impl Crossing {
    /// A plain step: the body ends up in `to`.
    fn walk(to: Pos) -> Crossing {
        Crossing {
            to,
            kind: NodeKind::Walk,
            open: None,
            facing: None,
        }
    }

    /// A step through a toggleable, priced as a door: Java charges
    /// `traverseToggleAbleCost` for any state that carries `OPEN`
    /// (`AbstractPathJob.java:1080-1083`), and a gate is one.
    fn through(to: Pos, open: Option<Opening>) -> Crossing {
        Crossing {
            to,
            kind: NodeKind::Door,
            open,
            facing: None,
        }
    }

    /// A climb, carrying the face of the rungs.
    fn climb(to: Pos, facing: Option<Dir>) -> Crossing {
        Crossing {
            to,
            kind: NodeKind::Climb,
            open: None,
            facing,
        }
    }
}

/// The kind of toggleable an [`Opening`] writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two toggleables the chain opens
pub enum Toggle {
    /// A `DoorBlock`.
    Door,
    /// A `FenceGateBlock`.
    Gate,
}

impl Toggle {
    /// The name this toggle is written under in a report.
    pub const fn name(self) -> &'static str {
        match self {
            Toggle::Door => "door",
            Toggle::Gate => "gate",
        }
    }

    /// The one property the write needs: `BlockStateProperties.OPEN`
    /// (`AbstractPathJob.java:1080`), in the form `/setblock` and
    /// `block_state_id` take it (`host/block_states.rs:25-31`). A door and a
    /// gate spell it the same way; the caller adds the block key and the other
    /// properties it read.
    pub const fn property(self) -> &'static str {
        match self {
            Toggle::Door | Toggle::Gate => "open=true",
        }
    }
}

/// A block state the caller has to write before the body walks.
///
/// **Not a block key.** The module does not know whether the door is oak or
/// spruce, so it names the cell and the property; the caller adds the key it
/// read from the same block state (`host/block_states.rs:25-31`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Opening {
    /// The cell whose state toggles: the lower half of a door, the gate itself.
    pub at: Pos,
    /// What kind of toggleable it is.
    pub what: Toggle,
}

impl Opening {
    /// The one property the write needs, from the toggleable it names.
    pub const fn property(self) -> &'static str {
        self.what.property()
    }
}

/// Why a proxy refused a cell.
///
/// **Every refusal is a name and a Java line.** A silent `None` would tell a
/// caller that nothing is in the way, which is the one thing that is not true.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own closed set of refusals
pub enum Deny {
    /// A fence or a wall with no gate in it: `SurfaceType.java:70-77`.
    Fence,
    /// A shut door and `canEnterDoors` is false (`PathingOptions.java:96`,
    /// read at `AbstractPathJob.java:1445`).
    DoorNotAllowed,
    /// A shut door the body may enter but not open: `canOpenDoors` is false
    /// (`PathingOptions.java:106`).
    DoorStaysClosed,
    /// A shut iron door. Java treats it as any other `DoorBlock`
    /// (`AbstractPathJob.java:1445`) while nothing opens it — `canOpenDoors` is
    /// written at `MinecoloniesAdvancedPathNavigate.java:154` and read nowhere
    /// in the pathing package. The port refuses instead of walking into it.
    IronDoorNeedsPower,
    /// A shut gate and `canEnterGates` is false (`PathingOptions.java:101`,
    /// read at `AbstractPathJob.java:1446`).
    GateNotAllowed,
    /// An open hatch entered from the wrong side: `AbstractPathJob.java:1436`
    /// allows it only from above (`dY < 0`).
    TrapdoorFacing,
    /// Leaving an open hatch through its hinge: `AbstractPathJob.java:1713-1722`.
    TrapdoorHinge,
    /// A climbable the job may not climb: `PathfindingUtils.java:373`.
    NotClimbable,
    /// A block higher than a step: `AbstractPathJob.java:1558`.
    TooTall,
    /// A block that would be a step, with no room for the head
    /// (`AbstractPathJob.java:1536-1540`), or a shut hatch with no room above
    /// it.
    NoHeadroom,
    /// Not a wall to pass through but a block to stand on
    /// (`AbstractPathJob.java:1560` returns `y + 1`): the search tried the cell
    /// above and could not stand there either.
    StepUp,
    /// A cell no proxy claims — impossible for every [`Blocked`] variant, and the
    /// test `every_blocked_kind_is_claimed_by_exactly_one_proxy` is what keeps
    /// it so.
    UnknownWall,
}

impl Deny {
    /// The name this refusal is written under in a log or a report.
    pub const fn name(self) -> &'static str {
        match self {
            Deny::Fence => "fence",
            Deny::DoorNotAllowed => "door not allowed",
            Deny::DoorStaysClosed => "door stays closed",
            Deny::IronDoorNeedsPower => "iron door needs power",
            Deny::GateNotAllowed => "gate not allowed",
            Deny::TrapdoorFacing => "trapdoor facing",
            Deny::TrapdoorHinge => "trapdoor hinge",
            Deny::NotClimbable => "not climbable",
            Deny::TooTall => "too tall",
            Deny::NoHeadroom => "no headroom",
            Deny::StepUp => "step up",
            Deny::UnknownWall => "unknown wall",
        }
    }
}

impl std::fmt::Display for Deny {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// What the chain says about one cell.
#[derive(Clone, Copy, Debug, PartialEq)]
// exhaustive: pass or refuse, there is no third answer
pub enum Verdict {
    /// The move is possible; the [`Crossing`] says how.
    Pass(Crossing),
    /// It is not, and why.
    Deny(Deny),
}

/// One move, as the chain sees it.
///
/// **Both cells, because Java reads both.** `isPassable` looks at the cell being
/// entered (`AbstractPathJob.java:1378-1455`) and calls `canLeaveBlock`, which
/// reads the cell being *left* (`:1691-1727`). A hatch that lets a body in and
/// not out is a real case, so a move carries both.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Move<'a> {
    /// Where the body is.
    pub from: Pos,
    /// The cell it is trying to enter.
    pub into: Pos,
    /// What the cell being entered is.
    pub enter: &'a Blocked,
    /// What the cell being left is, when the caller can say.
    pub leave: Option<&'a Blocked>,
}

impl<'a> Move<'a> {
    /// A move into `enter`, with nothing to say about the cell left behind.
    ///
    /// This is what a per-cell question looks like — "may a body be in this
    /// cell?" — and it is what [`plan_through`] asks the chain for every cell it
    /// opens.
    pub fn step(from: Pos, into: Pos, enter: &'a Blocked) -> Move<'a> {
        Move {
            from,
            into,
            enter,
            leave: None,
        }
    }
}

/// The order in which the chain is tried, which is Java's cascade.
///
/// A cell is claimed by exactly one [`Sort`] — the trapdoor branch of
/// `isPassable` is taken before the doorway one (`AbstractPathJob.java:1396`
/// against `:1443`), the fence is refused before either
/// (`SurfaceType.java:70`), and the step-up is only ever asked about a plain
/// block (`AbstractPathJob.java:1516-1570`).
pub const ORDER: [Sort; 7] = [
    Sort::Fence,
    Sort::Trapdoor,
    Sort::Door,
    Sort::IronDoor,
    Sort::Gate,
    Sort::Ladder,
    Sort::Step,
];

/// One rung of the chain: which Java branch it is, and what it decides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: one variant per rung of [`ORDER`]
pub enum Sort {
    /// A fence or a wall: always a refusal, `SurfaceType.java:70-77`.
    Fence,
    /// A hatch or a panel: `AbstractPathJob.java:1396-1443`.
    Trapdoor,
    /// A wooden door: `AbstractPathJob.java:1445`.
    Door,
    /// An iron door, which Java also accepts and nothing opens.
    IronDoor,
    /// A fence gate: `AbstractPathJob.java:1446-1447`.
    Gate,
    /// A ladder or another climbable: `PathfindingUtils.java:367-376`.
    Ladder,
    /// A one-block ledge: `AbstractPathJob.java:1556-1574`.
    Step,
}

impl Sort {
    /// The name this rung is written under in a report.
    pub const fn name(self) -> &'static str {
        match self {
            Sort::Fence => "fence",
            Sort::Trapdoor => "trapdoor",
            Sort::Door => "door",
            Sort::IronDoor => "iron door",
            Sort::Gate => "gate",
            Sort::Ladder => "ladder",
            Sort::Step => "step",
        }
    }

    /// What this rung says about the move, or `None` when the cell is not its
    /// business.
    ///
    /// The guards are the whole dispatch: `None` means "another rung", and
    /// [`traverse`] walks [`ORDER`] until one answers. A cell two rungs could
    /// claim — there is none today, and the test says so — is decided by the
    /// order, which is Java's.
    fn cross(self, m: &Move, options: &Options) -> Option<Verdict> {
        let verdict = match (self, m.enter) {
            // `SurfaceType.java:70-77`: a fence is refused before its shape is
            // read, which is why nothing else can claim it.
            (Sort::Fence, Blocked::Fence) => Verdict::Deny(Deny::Fence),

            // `AbstractPathJob.java:1396-1443`. Java does not test `OPEN` here:
            // a closed hatch is `WALKABLE` (`SurfaceType.java:96-99`), so the
            // search never asks to be *inside* one, and the move it does make is
            // onto its top.
            (Sort::Trapdoor, Blocked::Trapdoor { open, facing, headroom }) => {
                if !*open {
                    if *headroom {
                        Verdict::Pass(Crossing::walk(up(m.into)))
                    } else {
                        Verdict::Deny(Deny::NoHeadroom)
                    }
                } else {
                    let dy = m.into[1] - m.from[1];
                    match Dir::of_move(m.from, m.into) {
                        // `AbstractPathJob.java:1429-1432`: the hatch faces the way
                        // the body comes.
                        Some(direction) if direction == facing.opposite() => {
                            Verdict::Pass(Crossing::walk(m.into))
                        }
                        // `AbstractPathJob.java:1435-1440`: the hatch faces away —
                        // only from above.
                        Some(direction) if direction == *facing => {
                            if dy < 0 {
                                Verdict::Pass(Crossing::walk(m.into))
                            } else {
                                Verdict::Deny(Deny::TrapdoorFacing)
                            }
                        }
                        // `AbstractPathJob.java:1441`: any other approach.
                        _ => Verdict::Pass(Crossing::walk(m.into)),
                    }
                }
            }

            // `AbstractPathJob.java:1445`, with the permission and the hand to
            // act on it.
            (Sort::Door, Blocked::Door { open, half, iron }) if !*iron => {
                if *open {
                    Verdict::Pass(Crossing::through(m.into, None))
                } else if options.doors && options.open_doors {
                    let at = match *half {
                        Half::Lower => m.into,
                        Half::Upper => down(m.into),
                    };
                    Verdict::Pass(Crossing::through(
                        m.into,
                        Some(Opening {
                            at,
                            what: Toggle::Door,
                        }),
                    ))
                } else if options.doors {
                    Verdict::Deny(Deny::DoorStaysClosed)
                } else {
                    Verdict::Deny(Deny::DoorNotAllowed)
                }
            }

            // `AbstractPathJob.java:1445` catches an iron door too, and
            // `canOpenDoors` — the only switch that would open one — is read
            // nowhere. An iron door that is already open is just an open door.
            (Sort::IronDoor, Blocked::Door { open, iron, .. }) if *iron => {
                if *open {
                    Verdict::Pass(Crossing::through(m.into, None))
                } else {
                    Verdict::Deny(Deny::IronDoorNeedsPower)
                }
            }

            // `AbstractPathJob.java:1446-1447`.
            (Sort::Gate, Blocked::Gate { open }) => {
                if *open {
                    Verdict::Pass(Crossing::through(m.into, None))
                } else if options.gates && options.open_doors {
                    Verdict::Pass(Crossing::through(
                        m.into,
                        Some(Opening {
                            at: m.into,
                            what: Toggle::Gate,
                        }),
                    ))
                } else {
                    Verdict::Deny(Deny::GateNotAllowed)
                }
            }

            // `PathfindingUtils.java:367-376`: the rule itself, asked through
            // the facts the block has and the two the job has.
            (Sort::Ladder, Blocked::Ladder { climb, facing }) => {
                if is_ladder(&climb.facts(options)) {
                    Verdict::Pass(Crossing::climb(m.into, *facing))
                } else {
                    Verdict::Deny(Deny::NotClimbable)
                }
            }

            // `AbstractPathJob.java:1556-1574`, in Java's order: headroom
            // first (`:1536`), then the height (`:1558`), then the bottom stair
            // (`:1562`).
            (Sort::Step, Blocked::Solid {
                top,
                headroom,
                stair,
            }) => {
                if !*headroom {
                    Verdict::Deny(Deny::NoHeadroom)
                } else if f64::from(*top) < STEP_CEILING {
                    Verdict::Pass(Crossing::walk(up(m.into)))
                } else if let (Some(hinge), Some(direction)) =
                    (*stair, Dir::of_move(m.from, m.into))
                {
                    // `:1562`: a stair is stepped onto when it faces the body,
                    // and only when the floor under the feet is low enough —
                    // `parentY - HALF_A_BLOCK < MAX_JUMP_HEIGHT`, true of any
                    // floor at or under a full block.
                    if hinge == direction {
                        Verdict::Pass(Crossing::walk(up(m.into)))
                    } else {
                        Verdict::Deny(Deny::TooTall)
                    }
                } else {
                    Verdict::Deny(Deny::TooTall)
                }
            }

            _ => return None,
        };
        Some(verdict)
    }
}

/// `canLeaveBlock` (`AbstractPathJob.java:1691-1727`): the one case where the
/// cell the body is *in* refuses the move.
///
/// Java tests it before it looks at the cell being entered (`:1382`), so it runs
/// before the chain. A closed hatch always lets a body out (`:1700-1712`); an
/// open one refuses the hinge side (`:1713-1722`). The carpet and lily-pad half
/// of the same method (`:1723-1731`) is not modelled: neither is a [`Blocked`].
fn leaving(m: &Move) -> Option<Deny> {
    match m.leave {
        Some(Blocked::Trapdoor { open, facing, .. }) if *open => {
            let direction = Dir::of_move(m.from, m.into)?;
            if direction == facing.opposite() {
                Some(Deny::TrapdoorHinge)
            } else {
                None
            }
        }
        _ => None,
    }
}

/// **The single entry point.** What the chain says about one move.
///
/// The caller that has the cell, the two positions and the job's [`Options`] has
/// everything there is to know: the answer is where the body ends up, what to
/// write, and — when there is no way through — a [`Deny`] with a name.
///
/// A search asks this once per cell it is stopped by; a navigator asks it for
/// the move it is about to make; [`plan_through`] asks it for every cell a
/// `WorldView` calls solid.
pub fn traverse(m: &Move, options: &Options) -> Verdict {
    if let Some(why) = leaving(m) {
        return Verdict::Deny(why);
    }
    for sort in ORDER {
        if let Some(verdict) = sort.cross(m, options) {
            return verdict;
        }
    }
    Verdict::Deny(Deny::UnknownWall)
}

/// Why [`plan_through`] returned no route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the search's answer, or the wall the chain names
pub enum Refusal {
    /// The search itself refused, and the chain had nothing to say about any
    /// cell it met: `unreachable`, a node ceiling, a blocked start.
    Search(SearchRefusal),
    /// The search found no way, and the chain names the wall nearest the goal
    /// that it could not cross.
    ///
    /// Java's search keeps the same node — `bestNode`, the one with the best end
    /// score (`AbstractPathJob.java:383-386`) — and hands it to
    /// `finalizePath` (`:506`). The port keeps that choice and replaces the
    /// partial path with its reason.
    Barred {
        /// The cell the chain refused.
        at: Pos,
        /// Why, which is a proxy and a Java line.
        why: Deny,
    },
}

impl Refusal {
    /// The name this refusal is written under in a log or a report.
    pub const fn name(self) -> &'static str {
        match self {
            Refusal::Search(search) => search.name(),
            Refusal::Barred { .. } => "barred",
        }
    }

    /// The cell the chain refused, when it refused one.
    pub const fn at(self) -> Option<Pos> {
        match self {
            Refusal::Search(_) => None,
            Refusal::Barred { at, .. } => Some(at),
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::Search(search) => write!(f, "{search}"),
            Refusal::Barred { at, why } => write!(
                f,
                "barred by a {why} at [{}, {}, {}]",
                at[0], at[1], at[2]
            ),
        }
    }
}

impl std::error::Error for Refusal {}

/// A path, and the cells that must be opened before it can be walked.
#[derive(Clone, Debug, PartialEq)]
pub struct Route {
    path: Path,
    openings: Vec<Opening>,
}

impl Route {
    /// The path to hand to the engine.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The toggleables the path goes through, in path order and each once: the
    /// lower half of a door, never its upper half.
    pub fn openings(&self) -> &[Opening] {
        &self.openings
    }
}

/// A world with the chain in front of it: solid cells the chain opens, and the
/// refusals it met.
///
/// The search never sees the raw world here. Every cell it asks about is
/// answered by [`traverse`] first, and the answer is remembered — a search
/// touches the same cell dozens of times and the chain is not free.
struct Proxy<'a, W: WorldView + ?Sized, F> {
    view: &'a W,
    blocked: F,
    options: Options,
    crossings: RefCell<BTreeMap<Pos, Crossing>>,
    denials: RefCell<BTreeMap<Pos, Deny>>,
}

impl<'a, W: WorldView + ?Sized, F> Proxy<'a, W, F>
where
    F: Fn(Pos) -> Option<Blocked>,
{
    /// The chain's answer for a cell the search wants to occupy, if it lets the
    /// body in.
    ///
    /// **A crossing only counts when the body ends up in the cell asked about.**
    /// A ledge is crossed *onto*, and a closed hatch likewise; the search finds
    /// that cell itself (its own `jump`, `search.rs:413-426`), so the only thing
    /// worth recording there is why the cell itself is not enterable.
    fn cell(&self, pos: Pos) -> Option<Crossing> {
        let cached = self.crossings.borrow().get(&pos).copied();
        if let Some(crossing) = cached {
            return if crossing.to == pos { Some(crossing) } else { None };
        }
        if self.denials.borrow().contains_key(&pos) {
            return None;
        }

        let cell = (self.blocked)(pos)?;
        let m = Move::step(pos, pos, &cell);
        match traverse(&m, &self.options) {
            Verdict::Pass(crossing) => {
                if crossing.to == pos {
                    self.crossings.borrow_mut().insert(pos, crossing);
                    Some(crossing)
                } else {
                    self.denials.borrow_mut().insert(pos, Deny::StepUp);
                    None
                }
            }
            Verdict::Deny(why) => {
                self.denials.borrow_mut().insert(pos, why);
                None
            }
        }
    }

    /// The openings of a path, in path order, each once.
    fn openings_on(&self, path: &Path) -> Vec<Opening> {
        let crossings = self.crossings.borrow();
        let mut seen: BTreeSet<Pos> = BTreeSet::new();
        let mut openings = Vec::new();
        for node in path.nodes() {
            let Some(crossing) = crossings.get(&node.at) else {
                continue;
            };
            let Some(opening) = crossing.open else {
                continue;
            };
            if seen.insert(opening.at) {
                openings.push(opening);
            }
        }
        openings
    }

    /// The refusal nearest the goal, the way Java keeps its `bestNode`
    /// (`AbstractPathJob.java:383`). Ties go to the lower position, so two runs
    /// on one world name the same wall.
    fn nearest_denial(&self, goal: Pos) -> Option<(Pos, Deny)> {
        let denials = self.denials.borrow();
        denials
            .iter()
            .min_by_key(|(pos, _)| (sq(**pos, goal), **pos))
            .map(|(pos, why)| (*pos, *why))
    }
}

impl<W: WorldView + ?Sized, F: Fn(Pos) -> Option<Blocked>> WorldView for Proxy<'_, W, F> {
    fn is_solid(&self, pos: Pos) -> bool {
        if !self.view.is_solid(pos) {
            return false;
        }
        // The base view says the body cannot be inside; the chain may open it.
        self.cell(pos).is_none()
    }

    fn is_water(&self, pos: Pos) -> bool {
        self.view.is_water(pos)
    }

    fn is_climbable(&self, pos: Pos) -> bool {
        // A cell the chain refused is not climbable, whatever the block is: a
        // vine without `canClimbAdvanced` is refused on Java's own line
        // (`PathfindingUtils.java:373`) and must not come back in through the
        // block's tag.
        match self.cell(pos) {
            Some(crossing) => crossing.kind == NodeKind::Climb,
            None if self.denials.borrow().contains_key(&pos) => false,
            None => self.view.is_climbable(pos),
        }
    }

    fn is_door(&self, pos: Pos) -> bool {
        // Same rule for a door, and it matters more: the search's `enterable`
        // accepts any door the options allow (`world.rs:112-114`), so a base
        // view that answers "a door" would walk the body through a door the
        // chain refused.
        match self.cell(pos) {
            Some(crossing) => crossing.kind == NodeKind::Door,
            None if self.denials.borrow().contains_key(&pos) => false,
            None => self.view.is_door(pos),
        }
    }

    fn surface(&self, pos: Pos) -> Surface {
        // `SurfaceType.java:79-82`: a door leaf is something a body falls
        // through, not something it stands on. **Only a door the chain crossed**
        // gets that answer here: a door it refused keeps the base view's, which
        // for a shut gate is a surface a body may climb on rather than a hole it
        // falls into — the legal move, and not the one Java's surface type
        // describes (`:79-82` never consults the options).
        match self.cell(pos) {
            Some(crossing) if crossing.kind == NodeKind::Door => Surface::Dropable,
            _ => self.view.surface(pos),
        }
    }
}

/// Plan a route through a world, with the chain opening what it may.
///
/// `blocked` answers "what is the cell in the way" for the cells the base view
/// calls solid; `None` means "not one of the seven", and the cell stays solid.
///
/// **The prices come from `options`, not from `request`.** Java has one
/// `PathingOptions` per job and it holds both the six permissions and the twelve
/// prices (`PathingOptions.java:16-131`); [`Options`] is that object and
/// [`Options::costs`] is the narrowing the search understands. Taking the prices
/// from anywhere else would let the two halves of one job disagree, which is
/// exactly the divergence `parity` measures.
pub fn plan_through<W, F>(
    view: &W,
    request: &Request,
    options: &Options,
    blocked: F,
) -> Result<Route, Refusal>
where
    W: WorldView + ?Sized,
    F: Fn(Pos) -> Option<Blocked>,
{
    let proxy = Proxy {
        view,
        blocked,
        options: *options,
        crossings: RefCell::new(BTreeMap::new()),
        denials: RefCell::new(BTreeMap::new()),
    };

    let mut request = *request;
    request.costs = options.costs();

    match plan_with(&proxy, &request) {
        Ok(path) => {
            let openings = proxy.openings_on(&path);
            Ok(Route { path, openings })
        }
        // A named wall beats "unreachable": the caller can say which block it
        // was, and a citizen that cannot reach its hut is owed a reason.
        Err(search) => match proxy.nearest_denial(request.goal) {
            Some((at, why)) => Err(Refusal::Barred { at, why }),
            None => Err(Refusal::Search(search)),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pathfinding::fake::Grid;
    use crate::pathfinding::{is_walkable_path, at};

    /// The three option sets a test needs, named for what they allow.
    fn citizen() -> Options {
        // `MinecoloniesAdvancedPathNavigate.java:152-155`: a citizen's
        // navigation opens and passes doors.
        Options {
            doors: true,
            gates: true,
            open_doors: true,
            ..Options::default()
        }
    }

    fn climber() -> Options {
        // `canClimbAdvanced` (`PathingOptions.java:110`) on top of a citizen's
        // set.
        Options {
            climb_advanced: true,
            ..citizen()
        }
    }

    /// A ten-by-ten world and the name of every wall in it.
    struct Scene {
        grid: Grid,
        walls: BTreeMap<Pos, Blocked>,
    }

    impl Scene {
        fn new() -> Scene {
            Scene {
                grid: Grid::new(),
                walls: BTreeMap::new(),
            }
        }

        /// A cell that stops the body, and what it is.
        fn wall(&mut self, pos: Pos, cell: Blocked) {
            self.grid.set_solid(pos);
            self.walls.insert(pos, cell);
        }

        /// A two-cell-high wall of the same thing along `z`, for every `x`.
        fn curtain(&mut self, z: i32, cell: Blocked) {
            for x in 0..10 {
                for y in 0..2 {
                    self.wall(at(x, y, z), cell);
                }
            }
        }

        fn plan(&self, from: Pos, to: Pos, options: &Options) -> Result<Route, Refusal> {
            plan_through(&self.grid, &Request::new(from, to), options, |pos| {
                self.walls.get(&pos).copied()
            })
        }

        /// The same world once every opening has been written: a door cell is
        /// air, its wall is not.
        fn applied(&self) -> Grid {
            let mut grid = Grid::new();
            for (pos, cell) in &self.walls {
                if !matches!(cell, Blocked::Door { .. } | Blocked::Gate { .. }) {
                    grid.set_solid(*pos);
                }
            }
            grid
        }
    }

    fn ladder() -> Blocked {
        Blocked::Ladder {
            climb: Climbable {
                ladder: true,
                ..Climbable::default()
            },
            facing: Some(Dir::North),
        }
    }

    fn stone() -> Blocked {
        Blocked::Solid {
            top: 1.0,
            headroom: true,
            stair: None,
        }
    }

    // --- the chain itself -------------------------------------------------

    #[test]
    fn the_chain_is_tried_in_java_order() {
        assert_eq!(
            ORDER,
            [
                Sort::Fence,
                Sort::Trapdoor,
                Sort::Door,
                Sort::IronDoor,
                Sort::Gate,
                Sort::Ladder,
                Sort::Step,
            ],
            "a fence is refused before a door is considered (SurfaceType.java:70 \
             against :79), and a hatch inside the blocksMotion branch no door \
             reaches (AbstractPathJob.java:1396 against :1443)"
        );
    }

    #[test]
    fn every_blocked_kind_is_claimed_by_exactly_one_proxy() {
        let cells = [
            Blocked::Fence,
            Blocked::Trapdoor {
                open: false,
                facing: Dir::North,
                headroom: true,
            },
            Blocked::Door {
                open: false,
                iron: false,
                half: Half::Lower,
            },
            Blocked::Door {
                open: false,
                iron: true,
                half: Half::Lower,
            },
            Blocked::Gate { open: false },
            ladder(),
            stone(),
        ];
        let m = Move::step(at(0, 0, 0), at(0, 0, 1), &cells[0]);
        for cell in &cells {
            let m = Move {
                enter: cell,
                ..m
            };
            let claiming: Vec<Sort> = ORDER
                .iter()
                .copied()
                .filter(|sort| sort.cross(&m, &citizen()).is_some())
                .collect();
            assert_eq!(claiming.len(), 1, "{cell:?} is claimed {claiming:?}");
            assert_ne!(
                traverse(&m, &citizen()),
                Verdict::Deny(Deny::UnknownWall),
                "{cell:?} reaches no proxy"
            );
        }
    }

    // --- the refusals -----------------------------------------------------

    #[test]
    fn a_fence_is_refused_by_name() {
        let cell = Blocked::Fence;
        let m = Move::step(at(4, 0, 4), at(5, 0, 4), &cell);
        assert_eq!(traverse(&m, &citizen()), Verdict::Deny(Deny::Fence));
    }

    fn door(open: bool, iron: bool) -> Blocked {
        Blocked::Door {
            open,
            iron,
            half: Half::Lower,
        }
    }

    #[test]
    fn a_closed_door_is_opened_by_a_body_that_may_open_it() {
        let cell = door(false, false);
        let m = Move::step(at(4, 0, 4), at(5, 0, 4), &cell);
        match traverse(&m, &citizen()) {
            Verdict::Pass(crossing) => {
                assert_eq!(crossing.to, at(5, 0, 4), "the body stands in the doorway");
                assert_eq!(crossing.kind, NodeKind::Door, "priced as a toggleable");
                assert_eq!(
                    crossing.open,
                    Some(Opening {
                        at: at(5, 0, 4),
                        what: Toggle::Door
                    })
                );
            }
            Verdict::Deny(why) => panic!("a citizen opens a wooden door, got {why}"),
        }
    }

    #[test]
    fn the_upper_half_of_a_door_names_the_lower_half() {
        let cell = Blocked::Door {
            open: false,
            iron: false,
            half: Half::Upper,
        };
        let m = Move::step(at(4, 1, 4), at(5, 1, 4), &cell);
        match traverse(&m, &citizen()) {
            Verdict::Pass(crossing) => assert_eq!(
                crossing.open.map(|opening| opening.at),
                Some(at(5, 0, 4)),
                "a door has one state, on its lower cell (DoorBlock.HALF)"
            ),
            Verdict::Deny(why) => panic!("the head cell of a door is enterable, got {why}"),
        }
    }

    #[test]
    fn a_closed_door_is_refused_when_the_body_may_not_enter_doors() {
        let cell = door(false, false);
        let m = Move::step(at(4, 0, 4), at(5, 0, 4), &cell);
        let barred = Options {
            doors: false,
            open_doors: false,
            ..Options::default()
        };
        assert_eq!(
            traverse(&m, &barred),
            Verdict::Deny(Deny::DoorNotAllowed),
            "canEnterDoors (:1445)"
        );
    }

    #[test]
    fn a_door_the_body_may_enter_but_not_open_is_refused() {
        let cell = door(false, false);
        let m = Move::step(at(4, 0, 4), at(5, 0, 4), &cell);
        let honest = Options {
            doors: true,
            open_doors: false,
            ..Options::default()
        };
        assert_eq!(
            traverse(&m, &honest),
            Verdict::Deny(Deny::DoorStaysClosed),
            "canEnterDoors without canOpenDoors (:106) is a door shut in the face"
        );
    }

    #[test]
    fn an_open_door_is_crossed_without_writing_anything() {
        let cell = door(true, false);
        let m = Move::step(at(4, 0, 4), at(5, 0, 4), &cell);
        match traverse(&m, &citizen()) {
            Verdict::Pass(crossing) => {
                assert_eq!(crossing.open, None, "nothing to open");
                assert_eq!(crossing.kind, NodeKind::Door);
            }
            Verdict::Deny(why) => panic!("an open door is open, got {why}"),
        }
    }

    #[test]
    fn a_closed_iron_door_needs_power_whatever_the_options_say() {
        let cell = door(false, true);
        let m = Move::step(at(4, 0, 4), at(5, 0, 4), &cell);
        assert_eq!(
            traverse(&m, &citizen()),
            Verdict::Deny(Deny::IronDoorNeedsPower),
            "Java accepts it as a DoorBlock (:1445) and nothing opens it"
        );
        // Held open by a lever, it is just an open door: nothing to write.
        let held = door(true, true);
        let m = Move::step(at(4, 0, 4), at(5, 0, 4), &held);
        match traverse(&m, &citizen()) {
            Verdict::Pass(crossing) => assert_eq!(crossing.open, None),
            Verdict::Deny(why) => panic!("a lever held it open, got {why}"),
        }
    }

    #[test]
    fn a_closed_gate_is_opened_when_gates_are_allowed() {
        let cell = Blocked::Gate { open: false };
        let m = Move::step(at(4, 0, 4), at(5, 0, 4), &cell);
        match traverse(&m, &citizen()) {
            Verdict::Pass(crossing) => {
                assert_eq!(crossing.kind, NodeKind::Door, "a gate is a toggleable");
                assert_eq!(
                    crossing.open,
                    Some(Opening {
                        at: at(5, 0, 4),
                        what: Toggle::Gate
                    })
                );
            }
            Verdict::Deny(why) => panic!("a citizen opens a gate, got {why}"),
        }
    }

    #[test]
    fn a_closed_gate_is_refused_when_gates_are_forbidden() {
        let cell = Blocked::Gate { open: false };
        let m = Move::step(at(4, 0, 4), at(5, 0, 4), &cell);
        let barred = Options {
            gates: false,
            open_doors: true,
            ..Options::default()
        };
        assert_eq!(
            traverse(&m, &barred),
            Verdict::Deny(Deny::GateNotAllowed),
            "canEnterGates (:1446)"
        );
    }

    // --- hatches ----------------------------------------------------------

    fn hatch(open: bool, facing: Dir) -> Blocked {
        Blocked::Trapdoor {
            open,
            facing,
            headroom: true,
        }
    }

    #[test]
    fn an_open_hatch_is_entered_from_the_side_its_hinge_opens_away_from() {
        // The hatch is hinged on its north face, so a body walking south into it
        // meets the opposite face: `AbstractPathJob.java:1429-1432` lets it in.
        let cell = hatch(true, Dir::North);
        let m = Move::step(at(5, 0, 3), at(5, 0, 4), &cell);
        assert_eq!(
            traverse(&m, &citizen()),
            Verdict::Pass(Crossing::walk(at(5, 0, 4)))
        );
    }

    #[test]
    fn an_open_hatch_refuses_the_side_it_faces_except_from_above() {
        // Same hatch approached from the south, walking north into it: the body
        // comes at the hinge face.
        let cell = hatch(true, Dir::North);
        let at_the_hinge = Move::step(at(5, 0, 5), at(5, 0, 4), &cell);
        assert_eq!(
            traverse(&at_the_hinge, &citizen()),
            Verdict::Deny(Deny::TrapdoorFacing),
            ":1436-1440 allows the hinge face only when dY < 0"
        );
        let from_above = Move::step(at(5, 1, 4), at(5, 0, 4), &cell);
        assert_eq!(
            traverse(&from_above, &citizen()),
            Verdict::Pass(Crossing::walk(at(5, 0, 4)))
        );
    }

    #[test]
    fn a_closed_hatch_is_a_floor_you_stand_on() {
        let cell = hatch(false, Dir::North);
        let m = Move::step(at(4, 0, 4), at(5, 0, 4), &cell);
        assert_eq!(
            traverse(&m, &citizen()),
            Verdict::Pass(Crossing::walk(at(5, 1, 4))),
            "SurfaceType.java:96-99 calls a closed hatch WALKABLE, so the body \
             ends up on top of it"
        );
    }

    #[test]
    fn a_ledge_with_no_room_above_it_is_refused() {
        let closed = Blocked::Trapdoor {
            open: false,
            facing: Dir::North,
            headroom: false,
        };
        let m = Move::step(at(4, 0, 4), at(5, 0, 4), &closed);
        assert_eq!(
            traverse(&m, &citizen()),
            Verdict::Deny(Deny::NoHeadroom)
        );
        let high = Blocked::Solid {
            top: 1.0,
            headroom: false,
            stair: None,
        };
        let m = Move::step(at(4, 0, 4), at(5, 0, 4), &high);
        assert_eq!(traverse(&m, &citizen()), Verdict::Deny(Deny::NoHeadroom));
    }

    #[test]
    fn leaving_an_open_hatch_through_its_hinge_is_refused() {
        let cell = hatch(true, Dir::North);
        let rock = stone();
        let m = Move {
            from: at(5, 0, 4),
            into: at(5, 0, 5),
            enter: &rock,
            leave: Some(&cell),
        };
        assert_eq!(
            traverse(&m, &citizen()),
            Verdict::Deny(Deny::TrapdoorHinge),
            "canLeaveBlock (:1713-1722)"
        );
        let away = Move {
            into: at(5, 0, 3),
            ..m
        };
        assert!(
            matches!(traverse(&away, &citizen()), Verdict::Pass(_)),
            "the other side is open"
        );
    }

    // --- ladders and ledges ----------------------------------------------

    #[test]
    fn a_ladder_is_climbed_and_carries_its_face() {
        let cell = ladder();
        let m = Move::step(at(4, 0, 4), at(5, 0, 4), &cell);
        match traverse(&m, &citizen()) {
            Verdict::Pass(crossing) => {
                assert_eq!(crossing.kind, NodeKind::Climb);
                assert_eq!(
                    crossing.facing,
                    Some(Dir::North),
                    "the rungs hang on a north face (PathfindingUtils.java:236-241)"
                );
            }
            Verdict::Deny(why) => panic!("a ladder is climbable, got {why}"),
        }
    }

    #[test]
    fn a_vine_needs_advanced_climbing() {
        let cell = Blocked::Ladder {
            climb: Climbable {
                climbable_tag: true,
                ..Climbable::default()
            },
            facing: None,
        };
        let m = Move::step(at(4, 0, 4), at(5, 0, 4), &cell);
        assert_eq!(
            traverse(&m, &citizen()),
            Verdict::Deny(Deny::NotClimbable),
            "PathfindingUtils.java:373 wants canClimbAdvanced"
        );
        assert!(matches!(
            traverse(&m, &climber()),
            Verdict::Pass(_)
        ));
    }

    #[test]
    fn a_one_block_ledge_is_stepped_onto() {
        let cell = stone();
        let m = Move::step(at(4, 0, 4), at(5, 0, 4), &cell);
        assert_eq!(
            traverse(&m, &citizen()),
            Verdict::Pass(Crossing::walk(at(5, 1, 4))),
            "handleTargetNotPassable returns y + 1 (:1560)"
        );
    }

    #[test]
    fn a_two_block_wall_is_too_tall() {
        let cell = Blocked::Solid {
            top: 1.5,
            headroom: true,
            stair: None,
        };
        let m = Move::step(at(4, 0, 4), at(5, 0, 4), &cell);
        assert_eq!(
            traverse(&m, &citizen()),
            Verdict::Deny(Deny::TooTall),
            "1.5 is over MAX_JUMP_HEIGHT = 1.3 (:1558)"
        );
    }

    #[test]
    fn a_bottom_stair_is_stepped_onto_when_it_faces_the_body() {
        let cell = Blocked::Solid {
            top: 1.5,
            headroom: true,
            stair: Some(Dir::North),
        };
        // Coming from the south, walking north: the stair faces the body.
        let facing_the_body = Move::step(at(5, 0, 5), at(5, 0, 4), &cell);
        assert_eq!(
            traverse(&facing_the_body, &citizen()),
            Verdict::Pass(Crossing::walk(at(5, 1, 4))),
            "AbstractPathJob.java:1562-1574"
        );
        let turned_away = Move::step(at(5, 0, 3), at(5, 0, 4), &cell);
        assert_eq!(
            traverse(&turned_away, &citizen()),
            Verdict::Deny(Deny::TooTall)
        );
    }

    // --- the search, through the chain ------------------------------------

    #[test]
    fn a_citizen_walks_through_a_closed_door_and_the_route_names_it() {
        let mut scene = Scene::new();
        for x in 0..10 {
            for y in 0..2 {
                let cell = if x == 5 {
                    Blocked::Door {
                        open: false,
                        iron: false,
                        half: if y == 0 { Half::Lower } else { Half::Upper },
                    }
                } else {
                    stone()
                };
                scene.wall(at(x, y, 4), cell);
            }
        }

        let route = scene
            .plan(at(5, 0, 2), at(5, 0, 7), &citizen())
            .expect("the citizen opens the door");
        assert_eq!(
            route.path().end(),
            Some(at(5, 0, 7)),
            "the goal is reached"
        );
        assert!(
            route.path().nodes().iter().any(|node| node.at == at(5, 0, 4)),
            "the path goes through the doorway, not around a wall that has no gap"
        );
        assert_eq!(
            route.openings().to_vec(),
            vec![Opening {
                at: at(5, 0, 4),
                what: Toggle::Door
            }],
            "one state to write, on the lower half"
        );
        assert_eq!(
            route.path().total_cost(),
            7.0,
            "five steps of 1 and the door's traverseToggleAbleCost of 2 \
             (PathingOptions.java:58)"
        );
        assert_eq!(
            is_walkable_path(&scene.applied(), route.path()),
            Ok(()),
            "once the opening is written, the path is followable"
        );
    }

    #[test]
    fn a_fence_without_a_gate_is_a_named_refusal_and_not_an_empty_path() {
        let mut scene = Scene::new();
        scene.curtain(4, Blocked::Fence);
        let refusal = scene
            .plan(at(5, 0, 2), at(5, 0, 7), &citizen())
            .expect_err("a fence with no gate in it stops every route");
        assert_eq!(
            refusal,
            Refusal::Barred {
                at: at(5, 0, 4),
                why: Deny::Fence
            },
            "the wall nearest the goal, named (bestNode, :383)"
        );
        assert_eq!(refusal.at(), Some(at(5, 0, 4)));
        assert_eq!(refusal.name(), "barred");
    }

    #[test]
    fn a_gate_in_a_fence_is_crossed() {
        let mut scene = Scene::new();
        for x in 0..10 {
            // The gate is one block high, as a gate is: air above it.
            scene.wall(at(x, 0, 4), Blocked::Fence);
            if x != 5 {
                scene.wall(at(x, 1, 4), Blocked::Fence);
            }
        }
        scene.wall(at(5, 0, 4), Blocked::Gate { open: false });

        let route = scene
            .plan(at(5, 0, 2), at(5, 0, 7), &citizen())
            .expect("the citizen opens the gate");
        assert!(route.path().nodes().iter().any(|node| node.at == at(5, 0, 4)));
        assert_eq!(
            route.openings().to_vec(),
            vec![Opening {
                at: at(5, 0, 4),
                what: Toggle::Gate
            }]
        );
    }

    #[test]
    fn a_plain_wall_is_reported_as_a_block_to_stand_on() {
        let mut scene = Scene::new();
        scene.curtain(4, stone());
        let refusal = scene
            .plan(at(5, 0, 2), at(5, 0, 7), &citizen())
            .expect_err("two blocks of stone are not a step");
        assert_eq!(
            refusal,
            Refusal::Barred {
                at: at(5, 0, 4),
                why: Deny::StepUp
            },
            "the chain says step up, the search could not stand there, and the \
             cell is named rather than left as 'unreachable'"
        );
    }

    #[test]
    fn a_closed_door_stops_a_body_that_may_not_enter_doors() {
        let mut scene = Scene::new();
        for x in 0..10 {
            for y in 0..2 {
                let cell = if x == 5 {
                    Blocked::Door {
                        open: false,
                        iron: false,
                        half: if y == 0 { Half::Lower } else { Half::Upper },
                    }
                } else {
                    stone()
                };
                scene.wall(at(x, y, 4), cell);
            }
        }
        let barred = Options {
            doors: false,
            open_doors: false,
            ..Options::default()
        };
        let refusal = scene
            .plan(at(5, 0, 2), at(5, 0, 7), &barred)
            .expect_err("the door stays shut");
        assert_eq!(
            refusal,
            Refusal::Barred {
                at: at(5, 0, 4),
                why: Deny::DoorNotAllowed
            }
        );
    }

    #[test]
    fn a_route_with_no_wall_to_cross_names_no_opening() {
        let scene = Scene::new();
        let route = scene
            .plan(at(1, 0, 1), at(8, 0, 1), &citizen())
            .expect("a flat, empty world");
        assert!(route.openings().is_empty(), "nothing to open");
        assert_eq!(is_walkable_path(&scene.applied(), route.path()), Ok(()));
    }
}
