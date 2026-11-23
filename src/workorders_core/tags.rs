//! The six tag reads and writes this module needs, and where the two that already
//! exist are.
//!
//! **Why this file exists at all.** The port has two tag helper modules —
//! `colony::nbt` (positions, ints, strings, lists) and `building::nbt` (the same
//! plus booleans and int arrays). Both are **private to their module**
//! (`colony/mod.rs:33`, `building/mod.rs:45`), and neither exports a single
//! function: `colony/mod.rs:38-41` and `building/mod.rs:48-51` re-export model
//! types only. A sibling module therefore cannot borrow them, and `workorders_core`
//! needs six of the fourteen.
//!
//! The bodies are **the siblings' bodies**, byte for byte in behaviour, because a
//! compound written here is read there and must not disagree — the tolerance for
//! `Byte`/`Short` included. If either module ever makes its `nbt` public, this file
//! should be deleted and the imports pointed at it; keeping a second copy alive
//! past that point would be the duplication this file is trying to avoid, not
//! commit.
//!
//! **Tolerant reads, strict writes**, which is `colony/nbt.rs:9-11`'s rule: NBT has
//! three integer widths for a small number and a hand-written `/data merge` may
//! leave any of them.

use mod_api::{Compound, Tag};

/// A position, laid out as `BlockPosUtil` lays one out: three ints under `x`, `y`,
/// `z` (`api/util/BlockPosUtil.java:190-197` reads it that way, `:88-94` writes
/// it).
pub fn position(at: [i32; 3]) -> Tag {
    Tag::compound([
        ("x", Tag::Int(at[0])),
        ("y", Tag::Int(at[1])),
        ("z", Tag::Int(at[2])),
    ])
}

/// The position a tag holds. A missing coordinate is `None`, not zero — a
/// truncated position is refused rather than read as the origin.
pub fn position_of(tag: &Tag) -> Option<[i32; 3]> {
    Some([
        number(tag.get("x")?)?,
        number(tag.get("y")?)?,
        number(tag.get("z")?)?,
    ])
}

/// The position stored under `key`.
pub fn position_in(data: &Compound, key: &str) -> Option<[i32; 3]> {
    position_of(data.get(&key.into())?)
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

/// A boolean under `key`. NBT has no boolean: Java's `putBoolean` writes a `Byte`
/// (`net.minecraft.nbt.CompoundTag#putBoolean`) and this reads the two integer
/// widths a hand-written `/data merge` may leave.
pub fn boolean(data: &Compound, key: &str) -> Option<bool> {
    match data.get(&key.into())? {
        Tag::Byte(value) => Some(*value != 0),
        Tag::Int(value) => Some(*value != 0),
        _ => None,
    }
}

/// The tag a boolean is written as: a `Byte`, like `putBoolean`.
pub fn boolean_tag(value: bool) -> Tag {
    Tag::Byte(if value { 1 } else { 0 })
}

/// The integer a tag holds, in whichever width it was saved.
///
/// **One declared tolerance**, copied from `colony/nbt.rs:86-96`:
/// `CompoundTag.getInt` answers 0 for anything that is not a `TAG_Int` (vanilla,
/// outside this tree), where this reads a `Byte` and a `Short` at their value. A
/// hand-edited save that wrote `level: 3b` means level 3, and refusing it would
/// lose the record.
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
    fn a_position_round_trips_and_a_truncated_one_is_refused() {
        assert_eq!(position_of(&position([-3, 71, 1208])), Some([-3, 71, 1208]));
        let data = Compound::from([("bb".into(), position([1, 2, 3]))]);
        assert_eq!(position_in(&data, "bb"), Some([1, 2, 3]));
        assert_eq!(position_in(&data, "absent"), None);

        let halved = Tag::compound([("x", Tag::Int(4)), ("z", Tag::Int(9))]);
        assert_eq!(position_of(&halved), None, "no y is not y = 0");
    }

    #[test]
    fn an_integer_reads_in_the_three_widths_and_a_string_is_not_one() {
        // `name` is a **string**: the fixture used to hold `Tag::Int(1)`, which is
        // an integer, so `int` reading `Some(1)` was right and the assertion below
        // was the thing that was wrong. A key of another kind has to *be* another
        // kind for the refusal to mean anything.
        let name = "Simon";
        let data = Compound::from([
            ("level".into(), Tag::Byte(3)),
            ("target".into(), Tag::Short(-2)),
            ("id".into(), Tag::Int(12)),
            ("name".into(), Tag::String(name.into())),
        ]);
        assert_eq!(int(&data, "level"), Some(3));
        assert_eq!(int(&data, "target"), Some(-2));
        assert_eq!(int(&data, "id"), Some(12));
        assert_eq!(int(&data, "name"), None, "a key of another kind is not 0");
        assert_eq!(int(&data, "absent"), None);
        assert_eq!(text(&data, "name"), Some(String::from(name)));
        assert_eq!(text(&data, "id"), None, "and not its debug form either");
    }

    #[test]
    fn a_boolean_is_a_byte_and_reads_back_as_one() {
        let data = Compound::from([
            ("mirrored".into(), boolean_tag(true)),
            ("cleared".into(), boolean_tag(false)),
            ("handwritten".into(), Tag::Int(1)),
            ("wrong".into(), Tag::String("true".into())),
        ]);
        assert_eq!(boolean(&data, "mirrored"), Some(true));
        assert_eq!(boolean(&data, "cleared"), Some(false));
        assert_eq!(boolean(&data, "handwritten"), Some(true), "a /data merge may write an Int");
        assert_eq!(boolean(&data, "wrong"), None);
        assert_eq!(boolean(&data, "absent"), None);
        assert_eq!(boolean_tag(true), Tag::Byte(1), "putBoolean writes a Byte");
    }
}
