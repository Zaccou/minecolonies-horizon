//! `api/util`: the constants, the conversions and the comparisons the whole mod
//! calls, taken out of `core/util`'s shadow.
//!
//! Java reference: `minecolonies-src/src/main/java/com/minecolonies/api/util/` —
//! **35 files, 11 114 lines** at the top level plus **22 files, 4 936 lines** in
//! `constant/` (measured: `ls *.java | wc -l`, `cat *.java | wc -l`). This module
//! takes the ones the port does not already answer somewhere else; §What is *not*
//! here is the list of the others, with where they live instead.
//!
//! | File | Question it answers | Java |
//! | --- | --- | --- |
//! | [`time`] | how many ticks an hour is, and when a colony has been away one | `Constants` :21-35, `ColonyConstants` :41-96, `Colony.java` :501-506 |
//! | [`utils`] | what `1 234` prints as, what a flag field says, the level in a file name, a path split, a cube scan | `Utils` (220) |
//! | [`vector`] | a mutable position that knows when it holds nothing | `Vec3Mutable` (93) |
//! | [`pond`] | is this water a pond a fisher can use | `Pond` (111) |
//! | [`shapes`] | the top and the bottom of a voxel shape, and whether it collides | `ShapeUtil` (158) |
//! | [`states`] | are two block states equal, in this property, or in every one but it | `BlockStateUtils` (187), `BlockStateStorage` (160) |
//! | [`predicate`] | yes, no, or "I cannot tell", and what `and`/`or` do with that | `OptionalPredicate` (175) |
//! | [`look`] | where a head turns, and how long a citizen remembers a target | `LookHandler` (97) |
//! | [`firework`] | the four corners of a finished building, and what one explosion holds | `FireworkUtils` (103) |
//! | [`stats`] | the 62 statistic ids, and the `id;name` key a building files them under | `StatisticsConstants` (138), `StatsUtil` (148) |
//! | [`tags`] | the marker vocabulary a blueprint is read with | `SchematicTagConstants` (100) |
//!
//! # Three rules that shape the rest
//!
//! 1. **A constant keeps the type Java gave it, and cites its line.** `TICKS_SECOND`
//!    is an `i32` because Java's is; a conversion widens to `i64` and says so, so
//!    that a span of two billion ticks is expressible instead of wrapping.
//! 2. **A refusal is named, never a panic.** Nothing here calls `unwrap()`: an
//!    overflow is [`time::TimeRefusal::Overflow`], a property a stored state does
//!    not carry is [`states::StateRefusal::PropertyAbsent`], and an empty position
//!    is [`vector::Vec3Mut::block`] answering `None` instead of Java's
//!    `BlockPos(Integer.MIN_VALUE, …)`.
//! 3. **The Java answer wins, even when it is odd.** `ShapeUtil.max` answers `0`
//!    for the empty shape where vanilla answers `-infinity` (`ShapeUtil.java:29-33`);
//!    `StateFilter::matches` compares the listed properties and *not* the block id,
//!    which makes two filters on different blocks equal; `Utils.format` looks at the
//!    last digit only, so `house12` is a level 2. Each of those is pinned by a test
//!    rather than quietly corrected.
//!
//! # What is *not* here, and where it already is
//!
//! Nothing in this module is a second copy of an answer the port already gives:
//!
//! | Java | Already answered by |
//! | --- | --- |
//! | `MathUtils.java` (66) in full — `square`, `twoDimDistance`, `clamp` | [`crate::base::geom`] (`dist_2d` is the `hypot`, `clamp` keeps Java's nesting) |
//! | `Constants.BLOCKS_PER_CHUNK`, `HALF_BLOCK`, `SLIGHTLY_UP` (:48, :49, :55) | [`crate::base::constants`] |
//! | `ColonyManagerConstants.NO_COLONY_ID` (:56) | [`crate::base::constants::NO_COLONY_ID`] |
//! | `Vec2i.java` (66) — a 2D key and its squared distance | `(i32, i32)` keys, as `ai_gather` already writes them, and [`crate::base::geom::dist_sqr_2d`] |
//! | `BlockPosUtil.java` (1 243) — every distance | [`crate::base::geom`] and [`crate::base::coords`] |
//! | `StatisticsManager.java` (233) — the day-by-day counter | [`crate::advancements::stats`] |
//! | `SchematicTagConstants.getPlantationTags()` (:82-99) | [`crate::ai_work_09::plantation_specific::TAGS`], referenced by [`tags`] |
//! | `DamageSourceKeys.java` (60) — 47 keys | the 47 files of `data/minecolonies/damage_type/` |
//! | `TagConstants.java` (84) — 45 block/item tags, of which 38 are files | `data/minecolonies/tags/`; the seven `tierNblocks` are Forge's `IForgeTier` data, absent from the reference tree |
//! | `HappinessConstants.java` (88) | [`crate::citizens::happiness::modifier`] and [`crate::citizen_handlers::happiness`] |
//!
//! Everything else — the inventories, the items, the messages, the sounds — is in
//! `MANQUANT.md` with the reason it cannot be written as a rule here.
//!
//! **Two premises of the brief are false, and this is where that is said.**
//! `DamageSourceKeys` and `TagConstants` read like constant tables a port must
//! carry. The first is already **delivered as content** — the 47 files of
//! `data/minecolonies/damage_type/` — and **38 of the second's 45 tags** are files of
//! `data/minecolonies/tags/`, so a Rust copy would be a second answer to a question
//! the data pack already answers. The **seven** that really are missing,
//! `tier0blocks` … `tier6blocks`, are Forge's `IForgeTier` data and exist in no file
//! of the reference tree — a gap rather than a port, which `MANQUANT.md` §8 counts.

pub mod firework;
pub mod look;
pub mod pond;
pub mod predicate;
pub mod shapes;
pub mod states;
pub mod stats;
pub mod tags;
pub mod time;
pub mod utils;
pub mod vector;

pub use time::{TICKS_HOUR, TICKS_SECOND};
