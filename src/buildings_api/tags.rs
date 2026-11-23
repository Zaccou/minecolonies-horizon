//! The positions a blueprint tags, and the answer `getLocationsFromTag` gives.
//!
//! Java reference: `api/colony/buildings/IBuilding.java:516`
//! (`List<BlockPos> getLocationsFromTag(String)`), its body in
//! `core/colony/buildings/AbstractBuildingContainer.java:196-204`, the `@Nullable`
//! sibling `getFirstLocationFromTag` at `:184-191`, and the tag names in
//! `api/util/constant/SchematicTagConstants.java` (100 lines, 46 constants).
//!
//! **A tag is a free string a blueprint carries, not an enum.** Java reads it out
//! of the block entity's cached map
//! (`getTileEntity().getCachedWorldTagNamePosMap()`), so a pack may invent its own
//! and a hut that has never seen it answers an empty list rather than refusing.
//! That is why [`Locations::all`] answers a slice and not a `Result`: **"no such
//! position" and "no such tag" are different facts**, and only the second has a
//! caller that must not proceed — that one uses [`Locations::first`].
//!
//! **The 18 tag names below are the ones that carry a rule** — 17 of the 46
//! `SchematicTagConstants` declares, plus `beds` from `NbtTagConstants.java:408` —
//! and each is used, not just named: the
//! crafting worker sleeps on `sit` / `sit_in` / `sit_out`
//! (`core/entity/ai/workers/crafting/AbstractEntityAICrafting.java:197-222`), stands
//! on `stand_in` / `stand_out` (`:233-244`), works at `work`
//! (`core/entity/ai/workers/AbstractEntityAIBasic.java:780`), and the gatehouse
//! refuses to be operated below two knights and two archers on its own tags
//! (`workerbuildings/BuildingGateHouse.java:118`). The 26 plantation strings —
//! **thirteen pairs**, a field and the crop that grows in it
//! (`SchematicTagConstants.java:82-99`) — are listed separately, because the
//! plantation's fields module matches one against the other rather than reading a
//! position.
//!
//! **What is *not* here.** The extraction: which block of a `.blueprint` declares
//! which tag lives in the Structurize tag compound, and the port's blueprint reader
//! (`crate::blueprint`) does not parse it yet. [`Locations`] is the map a caller
//! fills once it has them, and `MANQUANT.md` M-6 measures the gap.

use crate::building::Kind;

use super::Refusal;

/// The schematic tag names Java declares, each with the constant it comes from.
///
/// A newtype with associated constants rather than a module of `const` items: a
/// tag is a name a blueprint carries, so a caller writes
/// `Locations::all(SchematicTag::WORK)` and the type says where the string came
/// from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: a namespace for constants, never instantiated
pub struct SchematicTag;

impl SchematicTag {
    /// `TAG_SITTING` (`SchematicTagConstants.java:11`): where a worker sits to eat.
    pub const SITTING: &'static str = "sit";
    /// `TAG_WORK` (`:12`): the block a worker stands at to work.
    pub const WORK: &'static str = "work";
    /// `TAG_SIT_IN` (`:13`): seated, inside the hut.
    pub const SIT_IN: &'static str = "sit_in";
    /// `TAG_SIT_OUT` (`:14`): seated, outside.
    pub const SIT_OUT: &'static str = "sit_out";
    /// `TAG_STAND_IN` (`:15`): standing, inside.
    pub const STAND_IN: &'static str = "stand_in";
    /// `TAG_STAND_OUT` (`:16`): standing, outside.
    pub const STAND_OUT: &'static str = "stand_out";
    /// `BUILDING_SIGN` (`:17`): where a hut's name sign hangs.
    pub const SIGN: &'static str = "building_sign";
    /// `TAG_GROUNDLEVEL` (`:18`): the y a hut's ground floor is at, which the
    /// corner pass reads.
    pub const GROUND_LEVEL: &'static str = "groundlevel";
    /// `TAG_H_FRAME` (`:19`): a horizontal frame position.
    pub const H_FRAME: &'static str = "hframe";
    /// `TAG_V_FRAME` (`:20`): a vertical frame position.
    pub const V_FRAME: &'static str = "vframe";
    /// `TAG_KNIGHT` (`:25`): a gatehouse's knight post.
    pub const KNIGHT: &'static str = "knight";
    /// `TAG_ARCHER` (`:26`): a gatehouse's archer post.
    pub const ARCHER: &'static str = "archer";
    /// `TAG_GATE` (`:27`): the block the gate itself occupies.
    pub const GATE: &'static str = "gate";
    /// `TAG_PATROL_POINT` (`:32`): one of a guard hut's patrol targets.
    pub const PATROL_POINT: &'static str = "patrol_point";
    /// `TAG_COBBLE` (`:44`): where a miner's cobble comes out.
    pub const COBBLE: &'static str = "cobble";
    /// `TAG_LADDER` (`:45`): a miner's ladder shaft.
    pub const LADDER: &'static str = "ladder";
    /// `TAG_LEISURE` (`:50`): where a citizen goes to be idle.
    pub const LEISURE: &'static str = "leisure";
    /// `TAG_BEDS` (`api/util/constant/NbtTagConstants.java:408`): a residence's
    /// beds, read by the bed module.
    pub const BEDS: &'static str = "beds";
}

/// The thirteen plantation field/crop pairs, as `SchematicTagConstants.getPlantationTags`
/// lists them (`:82-99`): field first, crop second, in the same order.
///
/// **Pairs and not two lists**: Java returns one flat `String[]` of twenty-six and
/// the caller walks it two at a time. Splitting it here makes the pairing
/// unrepresentable-wrong, which is the whole point of porting a flat array as
/// tuples.
pub const PLANTATION_TAGS: &[(&str, &str)] = &[
    ("sugar_field", "sugar"),
    ("cactus_field", "cactus"),
    ("bamboo_field", "bamboo"),
    ("cocoa_field", "cocoa"),
    ("vine_field", "vine"),
    ("kelp_field", "kelp"),
    ("seagrass_field", "seagrass"),
    ("seapickle_field", "seapickle"),
    ("glowb_field", "glowb_vine"),
    ("weepv_vine_field", "weepv_vine"),
    ("twistv_field", "twistv_vine"),
    ("crimsonp_field", "crimsonp_ground"),
    ("warpedp_field", "warpedp_ground"),
];

/// A hut's tagged positions, by tag name: the map
/// `getCachedWorldTagNamePosMap()` holds and [`Kind`] never does.
///
/// **Order is the declaration order** and Java's `HashMap` has none, so nothing may
/// depend on it; the port keeps one so a test and a log line are stable.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Locations {
    entries: Vec<(String, Vec<[i32; 3]>)>,
}

impl Locations {
    /// No tag known: every hut before its blueprint is read.
    pub fn new() -> Locations {
        Locations::default()
    }

    /// Declares `positions` for `tag`, **replacing** what a previous blueprint said
    /// — a hut that was upgraded has one set of tags, not two. Java's `put` on the
    /// cached map replaces the same way (`AbstractTileEntityColonyBuilding`).
    pub fn declare(&mut self, tag: &str, positions: Vec<[i32; 3]>) {
        match self.entries.iter_mut().find(|(known, _)| known == tag) {
            Some(row) => row.1 = positions,
            None => self.entries.push((tag.to_owned(), positions)),
        }
    }

    /// Every position tagged `tag`, in blueprint order, and an **empty slice** for
    /// a tag this hut does not carry — Java's
    /// `getOrDefault(tagName, Collections.emptyList())`
    /// (`AbstractBuildingContainer.java:196-204`).
    pub fn all(&self, tag: &str) -> &[[i32; 3]] {
        match self.entries.iter().find(|(known, _)| known == tag) {
            Some((_, positions)) => positions,
            None => &[],
        }
    }

    /// The one position a caller must have, or
    /// [`Refusal::NoLocationForTag`] — Java's `getFirstLocationFromTag`, which is
    /// `@Nullable` and answers `null` for both "no such tag" and "the tag is
    /// empty" (`AbstractBuildingContainer.java:184-191`).
    ///
    /// The port merges those two facts into one refusal on purpose: a caller that
    /// asked for *the first* has nowhere to go in either case, and the difference
    /// is available through [`Self::declares`] for the one caller that cares.
    pub fn first(&self, tag: &str) -> Result<[i32; 3], Refusal> {
        match self.all(tag).first() {
            Some(at) => Ok(*at),
            None => Err(Refusal::NoLocationForTag {
                tag: tag.to_owned(),
            }),
        }
    }

    /// Whether this hut declares `tag` at all, whichever positions it holds.
    pub fn declares(&self, tag: &str) -> bool {
        self.entries.iter().any(|(known, _)| known == tag)
    }

    /// Every tag this hut declares, in declaration order.
    pub fn tags(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|(tag, _)| tag.as_str())
    }

    /// How many tags the hut declares.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the hut declares none, which is what a hut whose blueprint has not
    /// been read answers.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The count a gatehouse tests twice before letting anyone operate it: two
    /// knights and two archers (`workerbuildings/BuildingGateHouse.java:118`).
    ///
    /// Returned as a `(knight, archer)` pair so the two counts the rule needs arrive
    /// together; the rule itself is the caller's, since the refusal it raises is a
    /// `lang` message this module does not own.
    pub fn gate_posts(&self) -> (usize, usize) {
        (
            self.all(SchematicTag::KNIGHT).len(),
            self.all(SchematicTag::ARCHER).len(),
        )
    }
}

/// The plantation pair a hut's `tag` names, if it names one: the field tag answers
/// the crop tag and the crop tag answers the field tag.
///
/// Java's fields module walks the eighteen strings
/// (`SchematicTagConstants.getPlantationTags`) and pairs them by index; this reads
/// [`PLANTATION_TAGS`] instead, so the pairing is stated once.
pub fn plantation_partner(tag: &str) -> Option<&'static str> {
    PLANTATION_TAGS
        .iter()
        .find(|(field, crop)| *field == tag || *crop == tag)
        .map(|(field, crop)| if *field == tag { *crop } else { *field })
}

/// Whether a kind reads schematic tags at all, which is the first question a caller
/// with a [`Locations`] should ask.
///
/// **A refusal-free predicate on purpose**: this is not a rule Java states — every
/// hut *may* carry tags — it is the port saying which kinds have a consumer for
/// them in this crate, so a caller does not read a map nothing will use. The
/// mystical site and the stash carry no module at all
/// (`crate::colony_buildings::catalog`), so they are the two that answer `false`.
pub fn reads_tags(kind: Kind) -> bool {
    !matches!(kind, Kind::MysticalSite | Kind::Stash)
}
