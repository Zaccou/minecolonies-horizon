//! The tag reads and writes this module needs, and the one trap they hide.
//!
//! **Why a third copy.** `crate::colony::nbt` and `crate::building::nbt` are both
//! `mod nbt;` — private to their module (`src/colony/mod.rs:33`,
//! `src/building/mod.rs:45`) — and opening one is a one-line change to a file this
//! agent may not touch. The second copy says the same thing in its own header
//! (`src/building/nbt.rs:8-12`). This is the third, and it is deliberately smaller
//! than the other two: only what `container`, `guards` and `builder_state` read.
//!
//! **Two writers, two spellings, one save.** MineColonies writes a position two
//! ways, and both land in the same building compound:
//!
//! | Writer | Keys | Where it is used |
//! | --- | --- | --- |
//! | `NbtUtils.writeBlockPos` | `X`, `Y`, `Z` | the container list (`AbstractBuildingContainer.java:107`), the guard post (`AbstractBuildingGuards.java:259`) and the guarded mine (`:262`) |
//! | `BlockPosUtil.write` | `x`, `y`, `z` | the patrol target (`AbstractBuildingGuards.java:254`), the builder's progress (`AbstractBuildingStructureBuilder.java:248`), the parent (`AbstractSchematicProvider.java`) |
//!
//! `NbtUtils.readBlockPos` reads capitals and `BlockPosUtil.read` reads lower case,
//! so a save written by one and read by the other finds three zeros — the hut
//! reports its container at `0,0,0` and no error is raised anywhere. Writing is
//! therefore **strict** ([`position_upper`] against [`position`]) and reading is
//! **tolerant** ([`position_either`]), because a hand-written `/data merge` may
//! carry either spelling and a reader that refused the wrong one would drop a save
//! for a reason no player could see.

use mod_api::{Compound, Tag};

/// A position as `BlockPosUtil.write` lays one out: three ints under `x`, `y`, `z`
/// (`api/util/BlockPosUtil.java:88-94`, read at `:190-197`).
pub fn position(at: [i32; 3]) -> Tag {
    Tag::compound([
        ("x", Tag::Int(at[0])),
        ("y", Tag::Int(at[1])),
        ("z", Tag::Int(at[2])),
    ])
}

/// A position as `NbtUtils.writeBlockPos` lays one out: three ints under `X`, `Y`,
/// `Z`. `net.minecraft.nbt.NbtUtils` in 1.20.1, which is what
/// `AbstractBuildingContainer.java:107` and `AbstractBuildingGuards.java:259` call.
pub fn position_upper(at: [i32; 3]) -> Tag {
    Tag::compound([
        ("X", Tag::Int(at[0])),
        ("Y", Tag::Int(at[1])),
        ("Z", Tag::Int(at[2])),
    ])
}

/// The position a lower-case tag holds. A missing coordinate is `None`, not zero:
/// `BlockPosUtil.read` reads a missing key as 0 (`:194-196`), which is how a mixed
/// save silently becomes `0,0,0`; the port prefers to find nothing.
pub fn position_of(tag: &Tag) -> Option<[i32; 3]> {
    Some([
        number(tag.get("x")?)?,
        number(tag.get("y")?)?,
        number(tag.get("z")?)?,
    ])
}

/// The position a capitalised tag holds (`NbtUtils`).
pub fn position_upper_of(tag: &Tag) -> Option<[i32; 3]> {
    Some([
        number(tag.get("X")?)?,
        number(tag.get("Y")?)?,
        number(tag.get("Z")?)?,
    ])
}

/// The position stored under `key`, in either spelling — see the module header.
pub fn position_either(data: &Compound, key: &str) -> Option<[i32; 3]> {
    let tag = data.get(&key.into())?;
    position_upper_of(tag).or_else(|| position_of(tag))
}

/// An integer under `key`, in whichever width it was saved.
pub fn int(data: &Compound, key: &str) -> Option<i32> {
    number(data.get(&key.into())?)
}

/// A string under `key`. A tag of another kind is `None`, not its debug form.
pub fn text(data: &Compound, key: &str) -> Option<String> {
    match data.get(&key.into())? {
        Tag::String(value) => Some(value.to_string_lossy()),
        _ => None,
    }
}

/// A list of positions, as `BlockPosUtil.writeToListNBT` builds one: a `List` of
/// compounds, lower-case keys (`api/util/BlockPosUtil.java:214-222`).
pub fn position_list(positions: &[[i32; 3]]) -> Tag {
    Tag::List(positions.iter().map(|at| position(*at)).collect())
}

/// Every position of a list tag, in order. A compound without its three keys is
/// **skipped**, not read as the origin: an entry that says nothing must not claim
/// to stand at `0,0,0`.
pub fn positions_of(tag: &Tag) -> Vec<[i32; 3]> {
    match tag {
        Tag::List(items) => items
            .iter()
            .filter_map(|item| position_either_of(item))
            .collect(),
        _ => Vec::new(),
    }
}

/// One position out of a bare tag, in either spelling.
fn position_either_of(tag: &Tag) -> Option<[i32; 3]> {
    position_upper_of(tag).or_else(|| position_of(tag))
}

/// A player's UUID as NBT carries one: a four-int array
/// (`CompoundTag#putUUID` → `IntArray`), which is what
/// `AbstractBuildingGuards.java:267` writes and `:240` reads.
pub fn uuid(parts: [i32; 4]) -> Tag {
    Tag::IntArray(parts.to_vec())
}

/// The four ints of a UUID, or `None` for anything else — including Java's
/// "absent or empty means 0" (`CompoundTag#getUUID` reads zeros), which the port
/// keeps as [`None`] so "no player" and "player 0-0-0-0" stay apart.
pub fn uuid_of(tag: &Tag) -> Option<[i32; 4]> {
    match tag {
        Tag::IntArray(parts) if parts.len() == 4 => Some([parts[0], parts[1], parts[2], parts[3]]),
        _ => None,
    }
}

fn number(tag: &Tag) -> Option<i32> {
    match tag {
        Tag::Int(value) => Some(*value),
        Tag::Byte(value) => Some(i32::from(*value)),
        Tag::Short(value) => Some(i32::from(*value)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_spellings_are_not_the_same_tag() {
        let lower = position([1, 2, 3]);
        let upper = position_upper([1, 2, 3]);
        assert_eq!(position_of(&lower), Some([1, 2, 3]));
        assert_eq!(position_upper_of(&upper), Some([1, 2, 3]));
        // The trap, as a test: each reader finds nothing in the other's tag, which
        // is exactly how a container list written by NbtUtils reads as 0,0,0.
        assert_eq!(position_of(&upper), None, "x is not X");
        assert_eq!(position_upper_of(&lower), None, "X is not x");
        // ... and the reader a save goes through accepts both, on purpose.
        let data = Compound::from([
            ("a".into(), lower),
            ("b".into(), upper),
        ]);
        assert_eq!(position_either(&data, "a"), Some([1, 2, 3]));
        assert_eq!(position_either(&data, "b"), Some([1, 2, 3]));
        assert_eq!(position_either(&data, "absent"), None);
    }

    #[test]
    fn a_position_missing_one_coordinate_is_none_not_the_origin() {
        let halved = Tag::compound([("x", Tag::Int(4)), ("z", Tag::Int(9))]);
        assert_eq!(position_of(&halved), None);
        assert_eq!(position_upper_of(&halved), None);
        // BlockPosUtil would answer 0 for the missing y (`:194-196`); the port
        // refuses to invent a coordinate.
        assert_eq!(positions_of(&Tag::List(vec![halved])), Vec::<[i32; 3]>::new());
    }

    #[test]
    fn a_list_of_positions_keeps_its_order_and_skips_a_broken_entry() {
        let list = Tag::List(vec![
            position([8, 70, 8]),
            Tag::String("nope".into()),
            position([9, 70, 8]),
        ]);
        assert_eq!(positions_of(&list), vec![[8, 70, 8], [9, 70, 8]]);
        assert_eq!(positions_of(&Tag::Int(1)), Vec::<[i32; 3]>::new());
        assert_eq!(
            positions_of(&position_list(&[[0, 0, 0], [-1, 5, 2]])),
            vec![[0, 0, 0], [-1, 5, 2]]
        );
    }

    #[test]
    fn a_uuid_is_a_four_int_array_and_nothing_else() {
        assert_eq!(uuid_of(&uuid([1, 2, 3, 4])), Some([1, 2, 3, 4]));
        assert_eq!(uuid_of(&Tag::IntArray(vec![1, 2, 3])), None, "three ints is not a UUID");
        assert_eq!(uuid_of(&Tag::String("a".into())), None);
    }

    #[test]
    fn a_number_is_read_in_the_width_it_was_saved() {
        let data = Compound::from([
            ("int".into(), Tag::Int(7)),
            ("byte".into(), Tag::Byte(3)),
            ("short".into(), Tag::Short(9)),
            ("text".into(), Tag::String("7".into())),
        ]);
        assert_eq!(int(&data, "int"), Some(7));
        assert_eq!(int(&data, "byte"), Some(3));
        assert_eq!(int(&data, "short"), Some(9));
        assert_eq!(int(&data, "text"), None);
        assert_eq!(text(&data, "text").as_deref(), Some("7"));
        assert_eq!(text(&data, "int"), None);
    }
}
