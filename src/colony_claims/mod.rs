//! **The claim map the port was missing**: which colony stands where, for every
//! colony of a level — not just the one under the command source.
//!
//! Java reference: `core/colony/ColonyManager.java` and its per-level capability
//! `IColonyManagerCapability`, which loads the colonies keyed by the position of their
//! main building (`:184-193`) and answers the whole list from there (`getColonies`,
//! `:58`, `:104`). `crate::wiring` names the
//! gap it does not fill: `getIColony(level, pos)` and an enumeration of the colonies
//! of a world are *the* missing module, and `/colony list` therefore shows one line
//! (`src/wiring.rs:22-40`). This is that module, and nothing else:
//!
//! | Question | Answer |
//! | --- | --- |
//! | which colony stands at `pos`? | [`Claims::colony_at`] |
//! | every colony of the level, in Java's order? | [`Claims::ids`] |
//! | where does the index live? | the level's own attachment, [`CLAIMS`] |
//!
//! # Where the index lives, and why
//!
//! **A level attachment**, `holder = Holder::Level`, saved by its codec: `to_compound`
//! writes one entry per main building, `from_compound` reads them back. That is the
//! SDK's own answer for world-level data — "a wasm mod keeps world data in level
//! attachments" (`crates/horizon-mod-vocab/src/host/config.rs:173-181`, on
//! `world_dir`, which a wasm mod has none of) — and it is the one holder that
//! survives a reload with the level, like `Holder::Chunk` does for a chunk.
//!
//! **The holder is the level in place**, so the value carries no dimension: one
//! index per level, and `Holder::Level` names the level the host is acting in.
//!
//! # What this module is not
//!
//! - **Not the record.** The colony itself stays where `crate::wiring` anchors it
//!   (the main building's block entity); the index holds a position and an id, and
//!   the caller reads the record at that position. A colony with no index entry is
//!   still readable through the old path, which is why this is an addition and not
//!   a migration.
//! - **Not a rule.** No distance, no permission, no duplicate check: those belong
//!   to `crate::founding` and `crate::commands`. This file answers where, and only
//!   where.
//! - **Not a refusal.** A position with no colony answers `None`, and the command
//!   layer turns that into its named refusal (`colony.command.argument.colony.unknown`);
//!   an index that cannot be decoded reads as empty rather than refusing `/colony`.
//!   The record remains the authority, so a lost index costs the enumeration, never
//!   a colony.
//!
//! # The order
//!
//! [`Claims::ids`] is ascending, which is the order `crate::manager` writes
//! (`src/manager/index.rs:129-135`) and `ColonyList` iterates — an array indexed by
//! id (`ColonyList.java:259-273`); `/colony list` pages through `Fleet::iter`, so the
//! ids are the page order.

use std::collections::BTreeMap;

use mod_api::{AttachmentCodec, AttachmentError, AttachmentStore, AttachmentType, Compound, Holder, Tag};

/// The index's own key on the level: `minecolonies:colony_claims`.
pub const NAMESPACE: &str = "minecolonies";
/// See [`NAMESPACE`].
pub const NAME: &str = "colony_claims";

/// The list of entries inside the saved compound.
const KEY_COLONIES: &str = "colonies";
/// One entry's main-building position (`BlockPosUtil`'s `x`/`y`/`z`) and colony id.
const KEY_MAIN: &str = "main";
const KEY_ID: &str = "id";

/// Every colony of a level, by the position of its main building.
///
/// A `BTreeMap` because the saved form must be stable: the same world writes the
/// same bytes, and a read walks the positions in one order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Claims {
    mains: BTreeMap<[i32; 3], i32>,
}

impl Claims {
    /// An index that names no colony.
    pub fn new() -> Claims {
        Claims::default()
    }

    /// How many colonies the index names.
    pub fn len(&self) -> usize {
        self.mains.len()
    }

    /// Whether it names none.
    pub fn is_empty(&self) -> bool {
        self.mains.is_empty()
    }

    /// Writes `id` down at `main`, replacing whatever stood there. An id of `0` or
    /// less removes the entry: that is the tombstone `crate::wiring` writes for a
    /// deleted colony, and it is also Java's `NO_COLONY_ID`.
    pub fn insert(&mut self, main: [i32; 3], id: i32) -> Option<i32> {
        if id <= 0 {
            return self.mains.remove(&main);
        }
        self.mains.insert(main, id)
    }

    /// Takes the entry at `main` out, answering the id it held.
    pub fn remove(&mut self, main: [i32; 3]) -> Option<i32> {
        self.mains.remove(&main)
    }

    /// **The resolution**: the colony whose main building stands at `at`, or the one
    /// directly below it.
    ///
    /// Two positions for the same reason `crate::wiring::anchor_at` reads two: a
    /// player's feet are *inside* the block they stand on, so a command run while
    /// standing on the main building names the block above it. A position that is
    /// neither is `None` — no guess, and no nearest colony.
    pub fn colony_at(&self, at: [i32; 3]) -> Option<([i32; 3], i32)> {
        let under = [at[0], at[1] - 1, at[2]];
        [at, under]
            .into_iter()
            .find_map(|pos| self.mains.get(&pos).map(|id| (pos, *id)))
    }

    /// Every entry, by position.
    pub fn mains(&self) -> impl Iterator<Item = ([i32; 3], i32)> + '_ {
        self.mains.iter().map(|(at, id)| (*at, *id))
    }

    /// Every colony id, ascending: the order `/colony list` pages through.
    pub fn ids(&self) -> impl Iterator<Item = i32> {
        let mut ids: Vec<i32> = self.mains.values().copied().collect();
        ids.sort_unstable();
        ids.into_iter()
    }
}

/// **The index, as a level attachment**, saved and read by [`to_compound`] and
/// [`from_compound`]. Not copied on death (a level does not die), not synced (the
/// client never renders it).
pub static CLAIMS: AttachmentType<Claims> = AttachmentType {
    namespace: NAMESPACE,
    name: NAME,
    default: Claims::new,
    codec: Some(AttachmentCodec {
        encode,
        decode,
    }),
    copy_on_death: false,
    sync: false,
};

/// The index of the level in place, or an empty one when the level has none or the
/// saved value does not decode.
///
/// **A read, not an insertion**: `AttachmentType::get` would store the default on a
/// level that had none, which would make `/colony list` write before answering.
pub fn read<S: AttachmentStore + ?Sized>(store: &mut S) -> Claims {
    CLAIMS
        .get_existing(store, Holder::Level)
        .ok()
        .flatten()
        .unwrap_or_default()
}

/// Writes `id` at `main` in the index. `id <= 0` forgets the position instead.
///
/// Answering `false` says the attachment write was refused; it is **not** a reason to
/// fail the record write, because a colony without an entry is still readable through
/// the old path. An entry that does not change costs no write: the hire path calls
/// this on every citizen and the index is not what is being written then.
pub fn remember<S: AttachmentStore + ?Sized>(store: &mut S, main: [i32; 3], id: i32) -> bool {
    if id <= 0 {
        return forget(store, main);
    }
    let mut claims = read(store);
    if claims.mains.get(&main) == Some(&id) {
        return true;
    }
    claims.insert(main, id);
    CLAIMS.set(store, Holder::Level, claims).is_ok()
}

/// Drops the entry at `main`, answering whether the index afterwards holds no entry
/// there (including when it held none to begin with).
pub fn forget<S: AttachmentStore + ?Sized>(store: &mut S, main: [i32; 3]) -> bool {
    let mut claims = read(store);
    if claims.remove(main).is_none() {
        return true;
    }
    CLAIMS.set(store, Holder::Level, claims).is_ok()
}

/// The index as a compound: one entry per colony, positions ascending.
pub fn to_compound(claims: &Claims) -> Compound {
    let colonies: Vec<Compound> = claims
        .mains
        .iter()
        .map(|(at, id)| {
            Compound::from([
                (KEY_MAIN.into(), position(*at)),
                (KEY_ID.into(), Tag::Int(*id)),
            ])
        })
        .collect();
    Compound::from([(KEY_COLONIES.into(), compound_list(colonies))])
}

/// The index of a compound, as tolerantly as a save is read elsewhere: an entry that
/// is not a compound, has no readable position, or carries an id that names no
/// colony is passed over, and the others stand. The record stays the authority, so a
/// skipped entry costs the enumeration of one colony, not the level.
pub fn from_compound(data: &Compound) -> Claims {
    let mut claims = Claims::new();
    let Some(Tag::List(items)) = data.get(&KEY_COLONIES.into()) else {
        return claims;
    };
    for item in items {
        let Tag::Compound(entry) = item else {
            continue;
        };
        let (Some(main), Some(id)) = (position_in(entry, KEY_MAIN), int(entry, KEY_ID)) else {
            continue;
        };
        claims.insert(main, id);
    }
    claims
}

/// The encoder of the codec: [`to_compound`], which cannot fail.
fn encode(claims: &Claims) -> Result<Compound, AttachmentError> {
    Ok(to_compound(claims))
}

/// The decoder of the codec: [`from_compound`], which cannot fail.
fn decode(data: &Compound) -> Result<Claims, AttachmentError> {
    Ok(from_compound(data))
}

/// A position as `BlockPosUtil` lays one out: `x`/`y`/`z` under a name
/// (`api/util/BlockPosUtil.java:88-96`).
fn position(at: [i32; 3]) -> Tag {
    Tag::compound([
        ("x", Tag::Int(at[0])),
        ("y", Tag::Int(at[1])),
        ("z", Tag::Int(at[2])),
    ])
}

fn position_in(data: &Compound, key: &str) -> Option<[i32; 3]> {
    let tag = data.get(&key.into())?;
    Some([
        number(tag.get("x")?)?,
        number(tag.get("y")?)?,
        number(tag.get("z")?)?,
    ])
}

/// An integer under `key`, in whichever width it was saved.
fn int(data: &Compound, key: &str) -> Option<i32> {
    number(data.get(&key.into())?)
}

fn number(tag: &Tag) -> Option<i32> {
    match tag {
        Tag::Int(value) => Some(*value),
        Tag::Byte(value) => Some(i32::from(*value)),
        Tag::Short(value) => Some(i32::from(*value)),
        _ => None,
    }
}

fn compound_list(items: Vec<Compound>) -> Tag {
    Tag::List(items.into_iter().map(Tag::Compound).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::Attachments;

    const OWNER: u128 = 7;
    const MAIN: [i32; 3] = [10, 64, 10];
    const ELSEWHERE: [i32; 3] = [-400, 70, 2200];
    const A: i32 = 3;
    const B: i32 = 7;

    /// Two colonies founded apart, as the harness would leave them: their records
    /// stand at two main buildings, and the index names both.
    fn two() -> Claims {
        let mut claims = Claims::new();
        claims.insert(MAIN, A);
        claims.insert(ELSEWHERE, B);
        claims
    }

    /// A level that holds `claims`, the way the game's handler would.
    fn level(claims: &Claims) -> Attachments {
        let mut store = Attachments::default();
        CLAIMS
            .set(&mut store, Holder::Level, claims.clone())
            .expect("a level attachment with a codec");
        store
    }

    #[test]
    fn the_index_names_both_colonies_and_resolves_each_main_building() {
        let claims = two();
        assert_eq!(claims.len(), 2);
        assert_eq!(
            claims.colony_at(MAIN),
            Some((MAIN, A)),
            "the first main building answers its own colony"
        );
        assert_eq!(
            claims.colony_at(ELSEWHERE),
            Some((ELSEWHERE, B)),
            "and the second its own, not the first"
        );
        assert_eq!(
            claims.colony_at([MAIN[0], MAIN[1] + 1, MAIN[2]]),
            Some((MAIN, A)),
            "a player standing on the main building names the block above it"
        );
    }

    #[test]
    fn a_position_with_no_colony_is_none_and_not_a_neighbour() {
        let claims = two();
        assert_eq!(claims.colony_at([0, 64, 0]), None);
        assert_eq!(
            claims.colony_at([MAIN[0] + 1, MAIN[1], MAIN[2]]),
            None,
            "a block beside a main building is not that colony"
        );
        assert_eq!(
            claims.colony_at([MAIN[0], MAIN[1] - 5, MAIN[2]]),
            None,
            "and neither is the ground far below it"
        );
    }

    #[test]
    fn the_ids_are_ascending_whatever_order_the_positions_were_written_in() {
        let mut claims = Claims::new();
        claims.insert(ELSEWHERE, B);
        claims.insert(MAIN, A);
        assert_eq!(claims.ids().collect::<Vec<i32>>(), [A, B]);
    }

    #[test]
    fn an_id_of_zero_forgets_the_position_it_names() {
        let mut claims = two();
        assert_eq!(claims.insert(MAIN, 0), Some(A));
        assert_eq!(claims.colony_at(MAIN), None);
        assert_eq!(claims.len(), 1, "the other colony stands");
    }

    #[test]
    fn the_index_comes_back_from_a_world_reload_with_both_colonies() {
        // What the game writes: the level's `horizon:attachments` compound.
        let saved = level(&two()).to_nbt();
        // What the game reads when the world is loaded again.
        let mut reloaded = Attachments::from_nbt(saved);
        let claims = read(&mut reloaded);

        assert_eq!(claims, two(), "the same two entries, not a copy of one");
        assert_eq!(claims.colony_at(MAIN), Some((MAIN, A)));
        assert_eq!(claims.colony_at(ELSEWHERE), Some((ELSEWHERE, B)));
    }

    #[test]
    fn the_saved_form_is_stable_and_a_bad_entry_costs_only_itself() {
        let written = to_compound(&two());
        assert_eq!(from_compound(&written), two());
        assert_eq!(to_compound(&from_compound(&written)), written, "same bytes");

        // A hand-edited save: one good entry, one with no position, one with no id,
        // and one that is not a compound at all.
        let good = Compound::from([
            (KEY_MAIN.into(), position(MAIN)),
            (KEY_ID.into(), Tag::Int(A)),
        ]);
        let no_position = Compound::from([(KEY_ID.into(), Tag::Int(B))]);
        let no_id = Compound::from([(KEY_MAIN.into(), position(ELSEWHERE))]);
        let edited = Compound::from([(
            KEY_COLONIES.into(),
            Tag::List(vec![
                Tag::Compound(good),
                Tag::Compound(no_position),
                Tag::Compound(no_id),
                Tag::Int(B),
            ]),
        )]);
        let read = from_compound(&edited);
        assert_eq!(read.len(), 1, "the readable entry stands");
        assert_eq!(read.colony_at(MAIN), Some((MAIN, A)));

        // And a compound with no list at all is an empty index, not a panic.
        assert_eq!(from_compound(&Compound::new()), Claims::new());
    }

    #[test]
    fn remember_writes_once_and_a_second_call_costs_nothing() {
        let mut store = Attachments::default();
        assert!(remember(&mut store, MAIN, A));
        assert_eq!(read(&mut store), {
            let mut one = Claims::new();
            one.insert(MAIN, A);
            one
        });
        assert!(remember(&mut store, MAIN, A), "the same entry is already there");
        assert!(
            CLAIMS.has(&mut store, Holder::Level).expect("a store"),
            "the attachment was created by the first write"
        );
    }

    #[test]
    fn forgetting_a_missing_entry_is_not_a_refusal() {
        let mut store = Attachments::default();
        assert!(forget(&mut store, MAIN), "nothing to drop, nothing refused");
        assert!(remember(&mut store, MAIN, A));
        assert!(forget(&mut store, MAIN));
        assert_eq!(read(&mut store), Claims::new());
    }

    #[test]
    fn a_level_with_no_index_reads_as_empty_and_writes_nothing() {
        let mut store = Attachments::default();
        assert_eq!(read(&mut store), Claims::new());
        assert!(
            !CLAIMS.has(&mut store, Holder::Level).expect("a store"),
            "a read never inserts the default"
        );
    }

    #[test]
    fn the_owner_the_records_carry_is_not_part_of_the_index() {
        // The index is a position and an id, nothing else: an owner, a name or a
        // citizen count would be a second copy of the record.
        let saved = to_compound(&two());
        assert_eq!(saved.len(), 1, "one key: the entries");
        let Some(Tag::List(items)) = saved.get(&KEY_COLONIES.into()) else {
            panic!("the entries are a list");
        };
        assert_eq!(items.len(), 2);
        let Tag::Compound(first) = &items[0] else {
            panic!("one entry is a compound");
        };
        assert_eq!(first.len(), 2, "a position and an id, no owner");
        assert_eq!(OWNER, 7, "the owner is the record's, read at its main building");
    }
}
