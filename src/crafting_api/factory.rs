//! `ItemStorageFactory` and `ImmutableItemStorageFactory`: how an
//! [`ItemStorage`] is built, and the compound it is read back from.
//!
//! Java reference: `core/colony/crafting/ItemStorageFactory.java` (111 lines),
//! the interface it implements (`api/crafting/IItemStorageFactory.java:14-51`)
//! and `ImmutableItemStorageFactory.java` (its `serialize` copies the mutable
//! factory's bytes, `:44-69`). The rule the whole pair exists for is one line
//! of the deserialize (`:79-80`): the stack's count is **forced to 1** and the
//! amount lives in its own key.
//!
//! | Java | Here |
//! | --- | --- |
//! | `getNewInstance(stack, size, ignoreDamage, ignoreNBT)` (`:56-59`) | [`build`] |
//! | default `getNewInstance(controller, token, context...)` (`IItemStorageFactory.java:20-48`) | [`build_from_context`] |
//! | `serialize` (`:63-73`) | [`to_compound`] |
//! | `deserialize` (`:77-85`) | [`from_compound`] |
//! | immutable `serialize`/`deserialize` (`output.copy()`, then mutable) | [`to_compound_immutable`], [`from_compound_immutable`] |
//! | immutable `getNewInstance(stack, size)` (`:72-77`) | [`build_immutable`] |
//! | buffer half, `writeItem`/`writeVarInt`/booleans (`:88-104`) | **not ported** (below) |
//!
//! **The four keys, and no fifth.** `stack` is the compound
//! [`crate::network::common::stack`] writes (item, count, components),
//! `size` is the amount, `ignoreDamage` and `ignoreNBT` are the two flags
//! (`:23-38`). Because the count inside `stack` is not the amount, an amount
//! past `i32::MAX` — a Java `int` cannot hold one either — is written as a
//! `Long`; every ordinary amount is the `Int` Java's `putInt` writes.
//!
//! **What a count of 64 becomes.** [`build`] takes a stack of any count and
//! an explicit `size`: the count is discarded and `size` is the amount
//! ([`ItemStorage::with_flags`]). [`to_compound`] then writes the stack with
//! count 1, and [`from_compound`] ignores the stored count and takes `size`
//! — the two halves of `:79-81`. A negative `size` is refused
//! ([`Refusal::NegativeSize`]) where Java stores the `int` as-is until
//! something compares it (the same door [`super::Refusal::AmountOutOfRange`]
//! guards on the JSON path).
//!
//! **The context door.** Java's default overload reads an untyped
//! `Object...`: fewer than two entries is refused (`:20-23`), entry 0 must be
//! an `ItemStack` and entry 1 an `Integer`, entries 2 and 3 are optional
//! `Boolean`s defaulting to `false` (`:47-48`). [`Arg`] is that array with
//! the types named, [`build_from_context`] its checks in Java's order, and a
//! wrong entry is [`Refusal::WrongParameter`] with Java's own expected class.
//! Entries past the fourth are ignored, as Java ignores them.
//!
//! **Two boundaries stated, not hidden.** An absent `stack` is
//! [`Refusal::MissingStack`] where Java reads an empty compound and stores a
//! line of air (`:79`, the expedition log's `loot_of_record` refuses the
//! same way). And the identity conversion is the name only: [`ItemStorage`]'s
//! item is an `ItemId` (a name plus an SNBT suffix kept as text,
//! `src/crafting/ingredient.rs`), while a network stack carries its
//! components as a `Compound` — the pure layer has no SNBT writer to turn
//! one into the other, so a suffix or a component patch does not cross this
//! factory. Turning either into a real stack is the host's job
//! (`Host::item_from_snbt`), as `storage.rs` already records.
//!
//! **The buffer half has no destination.** `ItemStorageFactory.java:88-104`
//! writes the stack, a varint and two booleans into a `FriendlyByteBuf`.
//! This port's wire is a compound only ([`crate::network::common::Message`]
//! has no buffer), so that half is named here and not coded; registering
//! these factories in `crate::rs_factory` is a later ticket.

use crate::crafting::ItemId;
use crate::network::common::{self, ItemStack};
use mod_api::{Compound, Tag};

use super::{Immutable, ItemStorage};

/// `TAG_STACK` (`ItemStorageFactory.java:28`): the stack, count forced to 1.
pub const STACK: &str = "stack";
/// `TAG_SIZE` (`:23`): the amount Java's `getAmount` answers.
pub const SIZE: &str = "size";
/// `TAG_SHOULDIGNOREDAMAGE` (`:38`).
pub const IGNORE_DAMAGE: &str = "ignoreDamage";
/// `TAG_SHOULDIGNORENBT` (`:33`).
pub const IGNORE_NBT: &str = "ignoreNBT";

/// Why the factory refused, named — never a panic.
///
/// Java throws `IllegalArgumentException` with a sentence per clause
/// (`IItemStorageFactory.java:20-37`); the port's refusals keep the clause
/// and, where the compound reader underneath already names its field, keep
/// that name too ([`Refusal::Compound`]).
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this factory's own refusal set, closed on purpose
pub enum Refusal {
    /// `context.length < 2` (`IItemStorageFactory.java:20-23`): the stack
    /// and the size are the two parameters there is no default for.
    TooFewParameters { got: usize },
    /// An entry of the wrong class (`:25-37`), named after the class Java
    /// expected and the class it found.
    WrongParameter {
        position: usize,
        expected: &'static str,
        found: &'static str,
    },
    /// A negative `size`. Java stores it (`ItemStorage.java:39`); the port
    /// refuses it at the door, as the JSON reader refuses `count` the same
    /// way (`storage.rs`, [`super::Refusal::AmountOutOfRange`]).
    NegativeSize { found: i64 },
    /// A compound with no `stack` key. Java reads an empty compound there
    /// and stores a line of air (`:79`); the port refuses instead.
    MissingStack,
    /// The compound underneath names a field it could not read as written:
    /// a missing or mistyped `size`, a flag that is not a byte, or a stack
    /// whose item name [`crate::inventory::ItemName::new`] cannot parse.
    Compound(common::Refusal),
}

impl Refusal {
    /// A stable name for logs and tests, namespaced like a registry entry.
    /// The wrapped compound refusal keeps its own `network.refusal.…` name,
    /// as a wrapped refusal does elsewhere in this port.
    pub fn name(&self) -> &'static str {
        match self {
            Self::TooFewParameters { .. } => "crafting.api.factory.refusal.too_few_parameters",
            Self::WrongParameter { .. } => "crafting.api.factory.refusal.wrong_parameter",
            Self::NegativeSize { .. } => "crafting.api.factory.refusal.negative_size",
            Self::MissingStack => "crafting.api.factory.refusal.missing_stack",
            Self::Compound(found) => found.name(),
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())?;
        match self {
            Self::TooFewParameters { got } => write!(f, " ({got} given)"),
            Self::WrongParameter {
                position,
                expected,
                found,
            } => write!(f, " (parameter {position} wants {expected}, got {found})"),
            Self::NegativeSize { found } => write!(f, " (size = {found})"),
            Self::Compound(_) | Self::MissingStack => Ok(()),
        }
    }
}

impl std::error::Error for Refusal {}

/// So a compound reader's refusal travels through `?` without losing its name.
impl From<common::Refusal> for Refusal {
    fn from(found: common::Refusal) -> Self {
        Self::Compound(found)
    }
}

/// One entry of Java's `Object... context`
/// (`IItemStorageFactory.java:20-48`), with only the classes that interface
/// tests for. [`Arg::Other`] is the entry Java's `instanceof` fails on; it
/// names what the caller handed over so the refusal can say more than
/// "wrong type".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the ItemStack, the Integer, the two Booleans, and anything else
pub enum Arg<'a> {
    /// `context[0] instanceof ItemStack` (`:25-28`).
    Stack(&'a ItemStack),
    /// `context[1] instanceof Integer` (`:30-33`).
    Size(i32),
    /// `context[2]`/`context[3] instanceof Boolean` (`:35-43`).
    Flag(bool),
    /// An entry of any other class, named by the caller.
    Other(&'static str),
}

/// The class Java's `instanceof` saw, for a [`Refusal::WrongParameter`].
fn arg_kind(arg: &Arg<'_>) -> &'static str {
    match arg {
        Arg::Stack(_) => "ItemStack",
        Arg::Size(_) => "Integer",
        Arg::Flag(_) => "Boolean",
        Arg::Other(name) => name,
    }
}

fn wrong_parameter(position: usize, expected: &'static str, found: &Arg<'_>) -> Refusal {
    Refusal::WrongParameter {
        position,
        expected,
        found: arg_kind(found),
    }
}

/// `getNewInstance(stack, size, ignoreDamage, ignoreNBT)` (`:56-59`):
/// the stack's item and the flags as given, `size` as the amount.
///
/// The stack's own count plays no part — it is forced to 1 when the storage
/// is written back out ([`to_compound`]), and the amount is `size` here and
/// there. A negative `size` is [`Refusal::NegativeSize`].
pub fn build(
    stack: &ItemStack,
    size: i32,
    ignore_damage: bool,
    ignore_nbt: bool,
) -> Result<ItemStorage, Refusal> {
    let amount = u32::try_from(size).map_err(|_| Refusal::NegativeSize {
        found: i64::from(size),
    })?;
    Ok(ItemStorage::with_flags(
        ItemId::of(stack.item.clone()),
        amount,
        ignore_damage,
        ignore_nbt,
    ))
}

/// The default `getNewInstance(controller, token, context...)` of
/// `IItemStorageFactory.java:20-48`, without the controller and token this
/// port's factories do not take: arity first, then the two required
/// classes, then the optional flags — `false` when an entry is absent.
pub fn build_from_context(context: &[Arg<'_>]) -> Result<ItemStorage, Refusal> {
    if context.len() < 2 {
        return Err(Refusal::TooFewParameters { got: context.len() });
    }
    let stack = match context[0] {
        Arg::Stack(stack) => stack,
        other => return Err(wrong_parameter(0, "ItemStack", &other)),
    };
    let size = match context[1] {
        Arg::Size(size) => size,
        other => return Err(wrong_parameter(1, "Integer", &other)),
    };
    let ignore_damage = match context.get(2) {
        None => false,
        Some(Arg::Flag(flag)) => *flag,
        Some(other) => return Err(wrong_parameter(2, "Boolean", other)),
    };
    let ignore_nbt = match context.get(3) {
        None => false,
        Some(Arg::Flag(flag)) => *flag,
        Some(other) => return Err(wrong_parameter(3, "Boolean", other)),
    };
    build(stack, size, ignore_damage, ignore_nbt)
}

/// `ImmutableItemStorageFactory.getNewInstance(stack, size)` (`:72-77`):
/// a storage of the stack with both flags false (`new ItemStorage(stack)`,
/// `ItemStorage.java:117-123`) whose amount is then set to `size`, made
/// immutable.
pub fn build_immutable(stack: &ItemStack, size: i32) -> Result<Immutable, Refusal> {
    Ok(build(stack, size, false, false)?.to_immutable())
}

/// `serialize` (`:63-73`): the four keys, the stack's count forced to 1
/// (`:80` read backwards — what `deserialize` forces on the way in, this
/// writes on the way out), the amount in `size`, the flags in theirs.
pub fn to_compound(storage: &ItemStorage) -> Compound {
    let stack = ItemStack {
        item: storage.item().name().clone(),
        count: 1,
        data: None,
    };
    Compound::from([
        (STACK.into(), common::stack(&stack)),
        (SIZE.into(), size_tag(storage.amount())),
        (
            IGNORE_DAMAGE.into(),
            common::boolean(storage.ignore_damage()),
        ),
        (IGNORE_NBT.into(), common::boolean(storage.ignore_nbt())),
    ])
}

/// `deserialize` (`:77-85`), in its own order: the stack first, then the
/// size, then `ignoreNBT`, then `ignoreDamage` — so when several fields
/// are wrong, the refusal names the first one Java reads.
///
/// The stack's stored count is not read: `size` is the amount, and the
/// count is forced to 1 on the next write. An absent flag is `false`
/// (`IItemStorageFactory.java:47-48`; `CompoundTag.getBoolean` answers the
/// same for a missing key). An absent stack is [`Refusal::MissingStack`],
/// an absent or mistyped `size` the compound reader's own refusal.
pub fn from_compound(data: &Compound) -> Result<ItemStorage, Refusal> {
    if data.get(&STACK.into()).is_none() {
        return Err(Refusal::MissingStack);
    }
    let stack = common::stack_of(data, STACK)?;
    let amount = size_of(data)?;
    let ignore_nbt = flag_of(data, IGNORE_NBT)?;
    let ignore_damage = flag_of(data, IGNORE_DAMAGE)?;
    Ok(ItemStorage::with_flags(
        ItemId::of(stack.item.clone()),
        amount,
        ignore_damage,
        ignore_nbt,
    ))
}

/// The immutable `serialize` (`ImmutableItemStorageFactory.java:44-56`):
/// Java copies the immutable to a mutable (`output.copy()`) and runs the
/// mutable serialize, so the bytes are the mutable's bytes — here, the same
/// function over the wrapped storage.
pub fn to_compound_immutable(storage: &Immutable) -> Compound {
    to_compound(storage.storage())
}

/// The immutable `deserialize` (`:58-62`): read as a mutable, then
/// `toImmutable()`.
pub fn from_compound_immutable(data: &Compound) -> Result<Immutable, Refusal> {
    Ok(from_compound(data)?.to_immutable())
}

/// `putInt(TAG_SIZE, …)` (`:69`), as a `Long` only past the `int` Java
/// writes into — a `u32` amount has no other form that reads back whole.
fn size_tag(amount: u32) -> Tag {
    match i32::try_from(amount) {
        Ok(size) => Tag::Int(size),
        Err(_) => Tag::Long(i64::from(amount)),
    }
}

/// The `size` key as an amount: any integer width a saved compound may
/// hold, refused by name when negative or past what an amount can be.
fn size_of(data: &Compound) -> Result<u32, Refusal> {
    let found = match data.get(&SIZE.into()) {
        Some(Tag::Int(value)) => i64::from(*value),
        Some(Tag::Byte(value)) => i64::from(*value),
        Some(Tag::Short(value)) => i64::from(*value),
        Some(Tag::Long(value)) => *value,
        Some(_) => return Err(common::Refusal::Kind { key: SIZE }.into()),
        None => return Err(common::Refusal::Missing { key: SIZE }.into()),
    };
    if found < 0 {
        return Err(Refusal::NegativeSize { found });
    }
    u32::try_from(found).map_err(|_| {
        Refusal::Compound(common::Refusal::Number {
            key: SIZE,
            min: 0,
            max: i64::from(u32::MAX),
        })
    })
}

/// A flag key: absent is `false` (`IItemStorageFactory.java:47-48`), a byte
/// is its truth, anything else is the wrong kind.
fn flag_of(data: &Compound, key: &'static str) -> Result<bool, Refusal> {
    match data.get(&key.into()) {
        None => Ok(false),
        Some(Tag::Byte(value)) => Ok(*value != 0),
        Some(_) => Err(common::Refusal::Kind { key }.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::ItemName;

    fn stack(name: &str, count: i32) -> ItemStack {
        ItemStack::new(name, count).expect("a literal stack name parses")
    }

    fn held(name: &str) -> ItemId {
        ItemId::of(ItemName::new(name).expect("a literal item name parses"))
    }

    /// A factory compound written by hand, so a test can put a count of 64
    /// or a missing key where `to_compound` never would.
    fn written(stack: &ItemStack, size: Tag) -> Compound {
        Compound::from([
            (STACK.into(), common::stack(stack)),
            (SIZE.into(), size),
            (IGNORE_DAMAGE.into(), common::boolean(true)),
            (IGNORE_NBT.into(), common::boolean(true)),
        ])
    }

    #[test]
    fn a_stack_of_64_reads_back_with_size_as_the_amount_and_a_count_of_one() {
        // `ItemStorageFactory.java:79-81`: the count is forced to 1 and the
        // amount comes from `size`, so a stored 64 vanishes.
        let stored = written(&stack("minecraft:stone", 64), Tag::Int(12));
        let read = from_compound(&stored).expect("a factory compound");
        assert_eq!(read.amount(), 12);
        assert_eq!(read.item(), &held("minecraft:stone"));

        // And written back out, the stack inside carries the forced count.
        let out = to_compound(&read);
        let reread = common::stack_of(&out, STACK).expect("a written stack");
        assert_eq!(reread.count, 1);

        // The typed door agrees: the given count is not the amount.
        let built = build(&stack("minecraft:stone", 64), 12, false, false).expect("a build");
        assert_eq!(built.amount(), 12);
    }

    #[test]
    fn both_flags_round_trip_and_are_false_by_default() {
        let storage = build(&stack("minecraft:stone", 1), 3, true, false).expect("a build");
        let read = from_compound(&to_compound(&storage)).expect("a round trip");
        assert!(read.ignore_damage());
        assert!(!read.ignore_nbt());

        // No flag keys at all: `IItemStorageFactory.java:47-48` defaults.
        let bare = Compound::from([
            (STACK.into(), common::stack(&stack("minecraft:stone", 1))),
            (SIZE.into(), Tag::Int(3)),
        ]);
        let read = from_compound(&bare).expect("a compound without flags");
        assert!(!read.ignore_damage());
        assert!(!read.ignore_nbt());

        // The context door with only the two required entries, likewise.
        let given = stack("minecraft:stone", 1);
        let read = build_from_context(&[Arg::Stack(&given), Arg::Size(3)]).expect("two entries");
        assert!(!read.ignore_damage() && !read.ignore_nbt());
        assert_eq!(read.amount(), 3);
    }

    #[test]
    fn the_stack_key_carries_the_network_stack_compound_not_a_bare_string() {
        let storage = ItemStorage::with_flags(held("minecraft:stone"), 12, true, true);
        let out = to_compound(&storage);

        // Exactly the four keys of `ItemStorageFactory.java:63-73`.
        assert_eq!(out.len(), 4);
        assert_eq!(
            out.get(&STACK.into()),
            Some(&common::stack(&stack("minecraft:stone", 1)))
        );
        assert!(matches!(out.get(&STACK.into()), Some(Tag::Compound(_))));
        assert_eq!(out.get(&IGNORE_DAMAGE.into()), Some(&common::boolean(true)));
        assert_eq!(out.get(&IGNORE_NBT.into()), Some(&common::boolean(true)));
        assert_eq!(out.get(&SIZE.into()), Some(&Tag::Int(12)));
    }

    #[test]
    fn the_immutable_variant_writes_the_same_bytes_and_reads_back_immutable() {
        // `ImmutableItemStorageFactory.java:44-56`: `output.copy()` through
        // the mutable serialize, so the compounds are equal.
        let immutable = build_immutable(&stack("minecraft:stone", 64), 12).expect("a build");
        let mutable = build(&stack("minecraft:stone", 64), 12, false, false).expect("a build");

        assert_eq!(to_compound_immutable(&immutable), to_compound(&mutable));
        assert_eq!(
            to_compound_immutable(&immutable),
            to_compound(immutable.storage())
        );

        let read = from_compound_immutable(&to_compound(&mutable)).expect("a read");
        assert_eq!(read.amount(), 12);
        assert!(!read.storage().ignore_damage() && !read.storage().ignore_nbt());
    }

    #[test]
    fn a_compound_without_a_stack_is_refused() {
        let bare = Compound::from([(SIZE.into(), Tag::Int(12))]);
        assert_eq!(from_compound(&bare).err(), Some(Refusal::MissingStack));
        assert_eq!(
            from_compound(&Compound::new()).err(),
            Some(Refusal::MissingStack)
        );
    }

    #[test]
    fn a_negative_size_is_refused_by_name() {
        assert_eq!(
            build(&stack("minecraft:stone", 1), -1, false, false).err(),
            Some(Refusal::NegativeSize { found: -1 })
        );
        let stored = written(&stack("minecraft:stone", 1), Tag::Int(-3));
        assert_eq!(
            from_compound(&stored).err(),
            Some(Refusal::NegativeSize { found: -3 })
        );
    }

    #[test]
    fn fewer_than_two_context_parameters_is_refused_before_any_type_check() {
        assert_eq!(
            build_from_context(&[]).err(),
            Some(Refusal::TooFewParameters { got: 0 })
        );
        let given = stack("minecraft:stone", 1);
        assert_eq!(
            build_from_context(&[Arg::Stack(&given)]).err(),
            Some(Refusal::TooFewParameters { got: 1 })
        );

        // Wrong class at the required slots, in Java's order and words.
        assert_eq!(
            build_from_context(&[Arg::Size(1), Arg::Size(2)]).err(),
            Some(Refusal::WrongParameter {
                position: 0,
                expected: "ItemStack",
                found: "Integer",
            })
        );
        assert_eq!(
            build_from_context(&[Arg::Stack(&given), Arg::Flag(true)]).err(),
            Some(Refusal::WrongParameter {
                position: 1,
                expected: "Integer",
                found: "Boolean",
            })
        );
        // The optional third entry is checked when present (`:35-38`).
        assert_eq!(
            build_from_context(&[Arg::Stack(&given), Arg::Size(1), Arg::Size(2)]).err(),
            Some(Refusal::WrongParameter {
                position: 2,
                expected: "Boolean",
                found: "Integer",
            })
        );
    }

    #[test]
    fn an_item_name_the_engine_cannot_parse_is_refused() {
        // A stack written by hand whose `item` text `ItemName::new` refuses:
        // the network reader's `Name` refusal, carried through unchanged.
        let bogus = Tag::Compound(Compound::from([
            ("item".into(), common::text("not a name!")),
            ("count".into(), common::int(1)),
        ]));
        let stored = Compound::from([(STACK.into(), bogus), (SIZE.into(), Tag::Int(1))]);
        assert_eq!(
            from_compound(&stored).err(),
            Some(Refusal::Compound(common::Refusal::Name { key: "item" }))
        );
    }

    #[test]
    fn a_size_past_the_int_writes_as_a_long_and_reads_back() {
        // Past Java's `int` (`:69`) there is no `Int` form; the amount must
        // still come back whole rather than wrap or clamp.
        let storage = ItemStorage::with_flags(held("minecraft:stone"), u32::MAX, false, false);
        let out = to_compound(&storage);
        assert_eq!(out.get(&SIZE.into()), Some(&Tag::Long(i64::from(u32::MAX))));
        assert_eq!(from_compound(&out).expect("a read").amount(), u32::MAX);
    }

    #[test]
    fn every_factory_refusal_has_its_own_name() {
        let local = [
            Refusal::TooFewParameters { got: 1 },
            Refusal::WrongParameter {
                position: 0,
                expected: "ItemStack",
                found: "Integer",
            },
            Refusal::NegativeSize { found: -1 },
            Refusal::MissingStack,
        ];
        for (index, refusal) in local.iter().enumerate() {
            assert!(
                refusal.name().starts_with("crafting.api.factory.refusal."),
                "{} lost the namespace",
                refusal.name()
            );
            for other in &local[index + 1..] {
                assert_ne!(
                    refusal.name(),
                    other.name(),
                    "two refusals share a name, so a log line cannot tell them apart"
                );
            }
        }
        // The wrapped compound refusal keeps the network reader's own name.
        assert_eq!(
            Refusal::Compound(common::Refusal::Missing { key: SIZE }).name(),
            "network.refusal.missing"
        );
    }
}
