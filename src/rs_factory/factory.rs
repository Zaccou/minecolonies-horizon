//! `IFactory` and the factories the controller ships with.
//!
//! Java's `IFactory<Input, Output>` (`IFactory.java:14-91`) is one interface with
//! six members: the output type (`:22`), the input type (`:30`), a short
//! serialization id (`:36`), `getNewInstance` (`:48`), and two serialization
//! pairs — NBT (`:58`, `:69`) and network buffer (`:79`, `:90`).
//!
//! | Java | Here | Why |
//! | --- | --- | --- |
//! | `getFactoryOutputType` | [`Factory::output`] | same question, a [`TypeName`] |
//! | `getFactoryInputType` | [`Factory::input`] | idem |
//! | `getSerializationId` | [`Factory::serialization_id`] | `short` → `i16`, same width |
//! | `getNewInstance` | [`Factory::new_instance`] | `Object... context` → `&[Tag]`; the controller is still passed (`IFactory.java:48`) because a factory asks it for a token |
//! | `serialize(CompoundTag)` | [`Factory::write`] | a `Compound` out |
//! | `deserialize(CompoundTag)` | [`Factory::read`] | a `Compound` in |
//! | `serialize(FriendlyByteBuf)` | **not ported** | `MANQUANT.md` §1 |
//!
//! **`FactoryVoidInput` becomes `None`.** Java needs a sentinel to call a
//! zero-argument factory through a one-argument signature
//! (`FactoryVoidInput.java:9`, `StandardFactoryController.java:359-363`): a
//! singleton whose only purpose is to be passed and ignored. A Rust `Option`
//! says the same thing without a class, so [`Factory::new_instance`] takes
//! `Option<&Tag>` and [`FactoryVoidInput`] exists only to be *named* — it still
//! has a type name in the controller's tables, because `IntegerFactory` declares
//! `FACTORYVOIDINPUT` as its input type (`IntegerFactory.java:25-28`).
//!
//! **`ITypeOverrideHandler` is [`Override`]** (`ITypeOverrideHandler.java:5-21`):
//! `matches` (`:13`) and `getOutputType` (`:20`). Its one implementation in the
//! standard tree is [`TypeTokenSubTypeOverrideHandler`]
//! (`TypeTokenFactory.java:64-78`), which exists so that a `TypeToken` of a
//! *subclass* of `TypeToken` is stored as a plain `TypeToken`.

use std::cell::Cell;

use mod_api::{Compound, Tag};

use crate::colony_requests::Token;
use crate::crafting_api::factory::{self as storage_factory, Arg};
use crate::network::common::{self, ItemStack};

use super::key::{self, Hierarchy, TypeName};
use super::{Controller, Refusal};

/// The input type of a factory that needs no input: `FactoryVoidInput`
/// (`FactoryVoidInput.java:6-15`). Carries nothing; [`Factory::new_instance`]
/// takes `None` for it. Its *name* still appears in the controller's tables.
pub struct FactoryVoidInput;

/// A factory, as the controller sees one.
pub trait Factory {
    /// The Java class name, for a refusal or a ledger. Not a `lang` key: the
    /// player never reads this.
    fn name(&self) -> &'static str;

    /// `getFactoryInputType` (`IFactory.java:30`).
    fn input(&self) -> &TypeName;

    /// `getFactoryOutputType` (`IFactory.java:22`).
    fn output(&self) -> &TypeName;

    /// `getSerializationId` (`IFactory.java:36`) — the short written into the
    /// envelope's `NType` (`StandardFactoryController.java:267`).
    fn serialization_id(&self) -> i16;

    /// `getNewInstance` (`IFactory.java:48`). `input` is `None` for the
    /// `FactoryVoidInput` path; `context` is Java's `Object...`.
    ///
    /// Java throws `IllegalArgumentException` when the input cannot produce the
    /// output; the port returns a [`Refusal`] and never a panic.
    fn new_instance(
        &self,
        controller: &Controller,
        input: Option<&Tag>,
        context: &[Tag],
    ) -> Result<Tag, Refusal>;

    /// `serialize(controller, output)` (`IFactory.java:58`) — the payload of the
    /// envelope, written under `Data` by the caller
    /// (`StandardFactoryController.java:268`).
    fn write(&self, controller: &Controller, value: &Tag) -> Result<Compound, Refusal>;

    /// `deserialize(controller, nbt)` (`IFactory.java:69`).
    fn read(&self, controller: &Controller, data: &Compound) -> Result<Tag, Refusal>;
}

/// A type-override handler: the rule that decides which *other* type a value
/// must be stored as (`ITypeOverrideHandler.java:5-21`).
pub trait Override {
    /// The Java class name, for a ledger.
    fn name(&self) -> &'static str;

    /// `matches(inputType)` (`ITypeOverrideHandler.java:13`). Java reads the
    /// global reflection here; the port reads the controller's [`Hierarchy`],
    /// which is the same table by another route.
    fn matches(&self, name: &TypeName, universe: &Hierarchy) -> bool;

    /// `getOutputType` (`ITypeOverrideHandler.java:20`) — the type the value is
    /// stored as, by value because the controller hands it on.
    fn output(&self) -> TypeName;
}

/// `IntegerFactory` (`IntegerFactory.java:14-73`): the factory for a bare `int`.
///
/// It exists because a serialization id is a `short` and a *value* sometimes has
/// to be one too — the data stores write `int` values through the same envelope
/// as everything else, and this is the factory that does it.
pub struct IntegerFactory {
    input: TypeName,
    output: TypeName,
}

impl IntegerFactory {
    /// Built with the two names `TypeConstants` gives it
    /// (`IntegerFactory.java:18-28`).
    pub fn new() -> Self {
        Self {
            input: TypeName::new(key::FACTORY_VOID_INPUT).expect("a constant type name"),
            output: TypeName::new(key::INTEGER).expect("a constant type name"),
        }
    }
}

impl Default for IntegerFactory {
    fn default() -> Self {
        Self::new()
    }
}

impl Factory for IntegerFactory {
    fn name(&self) -> &'static str {
        "IntegerFactory"
    }

    fn input(&self) -> &TypeName {
        &self.input
    }

    fn output(&self) -> &TypeName {
        &self.output
    }

    fn serialization_id(&self) -> i16 {
        key::INTEGER_FACTORY_ID
    }

    /// `Integer.valueOf(0)` — the input and the context are both ignored
    /// (`IntegerFactory.java:32-36`). The zero is Java's, not a default this
    /// port picked.
    fn new_instance(
        &self,
        _controller: &Controller,
        _input: Option<&Tag>,
        _context: &[Tag],
    ) -> Result<Tag, Refusal> {
        Ok(Tag::Int(0))
    }

    /// `compound.putInt(TAG_VALUE, integer)` (`IntegerFactory.java:44`).
    fn write(&self, _controller: &Controller, value: &Tag) -> Result<Compound, Refusal> {
        let number = key::integer_of(value).ok_or_else(|| Refusal::NotAnInteger {
            factory: "IntegerFactory",
        })?;
        let mut compound = Compound::new();
        compound.insert(key::VALUE.into(), Tag::Int(number));
        Ok(compound)
    }

    /// `nbt.getInt(TAG_VALUE)` (`IntegerFactory.java:53`).
    ///
    /// **Divergence, deliberate.** `CompoundTag.getInt` answers `0` when the key
    /// is absent or of another kind, so a truncated save reads as zero and
    /// nothing is logged. The port refuses: a factory compound without its
    /// `Value` is corrupt, and `0` is a value a colony can act on.
    fn read(&self, _controller: &Controller, data: &Compound) -> Result<Tag, Refusal> {
        let tag = data
            .get(&key::VALUE.into())
            .ok_or_else(|| Refusal::MissingValue {
                factory: "IntegerFactory",
            })?;
        let number = key::integer_of(tag).ok_or_else(|| Refusal::NotAnInteger {
            factory: "IntegerFactory",
        })?;
        Ok(Tag::Int(number))
    }
}

/// `TypeTokenFactory` (`TypeTokenFactory.java:15-104`): a type key, built from a
/// class name and saved as one.
///
/// Its value crosses as `Tag::String(name)` — exactly what Java writes
/// (`typeToken.getRawType().getName()`, `:45`) and reads back with
/// `Class.forName` (`:56`). What the port cannot do is the `Class.forName` half:
/// see the module doc, and [`Self::checked`] for the best available answer.
pub struct TypeNameFactory {
    input: TypeName,
    output: TypeName,
    /// The universe a read name must belong to, when the caller has one.
    /// `None` means "any non-empty name", which is what a controller holding
    /// no class universe at all can honestly promise.
    known: Option<Hierarchy>,
}

impl TypeNameFactory {
    /// Built with the two names `TypeConstants` gives it
    /// (`TypeTokenFactory.java:19-29`), and no class universe.
    pub fn new() -> Self {
        Self {
            input: TypeName::new(key::CLASS).expect("a constant type name"),
            output: TypeName::new(key::TYPE_TOKEN).expect("a constant type name"),
            known: None,
        }
    }

    /// The same factory, refusing a read name its universe does not hold.
    /// This is the closest the port gets to Java's `ClassNotFoundException`
    /// (`TypeTokenFactory.java:58-61`).
    pub fn checked(universe: Hierarchy) -> Self {
        Self {
            known: Some(universe),
            ..Self::new()
        }
    }

    /// The universe, when this factory was built with one.
    pub fn universe(&self) -> Option<&Hierarchy> {
        self.known.as_ref()
    }
}

impl Default for TypeNameFactory {
    fn default() -> Self {
        Self::new()
    }
}

impl Factory for TypeNameFactory {
    fn name(&self) -> &'static str {
        "TypeTokenFactory"
    }

    fn input(&self) -> &TypeName {
        &self.input
    }

    fn output(&self) -> &TypeName {
        &self.output
    }

    fn serialization_id(&self) -> i16 {
        key::TYPE_TOKEN_ID
    }

    /// `TypeToken.of(aClass)` (`TypeTokenFactory.java:33-37`): the name, as given.
    /// No legacy rewrite here — Java rewrites on the *read* side only (`:56`,
    /// `:91`), which is what makes an old save load and a new one stay put.
    fn new_instance(
        &self,
        _controller: &Controller,
        input: Option<&Tag>,
        _context: &[Tag],
    ) -> Result<Tag, Refusal> {
        let tag = input.ok_or_else(|| Refusal::NoInput {
            factory: "TypeTokenFactory",
        })?;
        let name = TypeName::of_value(tag).ok_or_else(|| Refusal::NotATypeName {
            factory: "TypeTokenFactory",
        })?;
        Ok(Tag::String(name.as_str().into()))
    }

    /// `compound.putString(TAG_VALUE, typeToken.getRawType().getName())`
    /// (`TypeTokenFactory.java:45`).
    fn write(&self, _controller: &Controller, value: &Tag) -> Result<Compound, Refusal> {
        let name = TypeName::of_value(value).ok_or_else(|| Refusal::NotATypeName {
            factory: "TypeTokenFactory",
        })?;
        let mut compound = Compound::new();
        compound.insert(key::VALUE.into(), Tag::String(name.as_str().into()));
        Ok(compound)
    }

    /// `TypeToken.of(Class.forName(name.replace("coremod", "core")))`
    /// (`TypeTokenFactory.java:52-62`).
    fn read(&self, _controller: &Controller, data: &Compound) -> Result<Tag, Refusal> {
        let raw = key::type_name_in(data, key::VALUE).ok_or_else(|| Refusal::MissingValue {
            factory: "TypeTokenFactory",
        })?;
        let name = raw.migrated();
        if let Some(universe) = &self.known {
            if !universe.knows(&name) && universe.supertypes(&name).len() == 1 {
                return Err(Refusal::UnknownTypeName {
                    name: name.as_str().to_owned(),
                });
            }
        }
        Ok(Tag::String(name.as_str().into()))
    }
}

/// A token as it crosses the [`Factory`] trait: the `{Id_MSB, Id_LSB}` pair
/// `AbstractTokenFactory.serialize` writes (`token/AbstractTokenFactory.java:42-43`,
/// `putLong` LSB first, then MSB), which is also the shape this port already
/// reads and writes tokens as everywhere else through
/// [`Token::from_halves`]/[`Token::msb`]/[`Token::lsb`].
fn token_compound(token: Token) -> Compound {
    let mut compound = Compound::new();
    compound.insert(key::TOKEN_LSB.into(), Tag::Long(token.lsb()));
    compound.insert(key::TOKEN_MSB.into(), Tag::Long(token.msb()));
    compound
}

fn token_tag(token: Token) -> Tag {
    Tag::Compound(token_compound(token))
}

/// One half of a token compound, as a `long`. An `int` half is widened, as
/// [`key::integer_of`] widens the widths a save can hold; anything else is
/// refused by the caller, never read as `0` the way `CompoundTag.getLong`
/// reads a mistyped key (`token/AbstractTokenFactory.java:59-60`).
fn token_half(data: &Compound, key_name: &str) -> Option<i64> {
    match data.get(&key_name.into()) {
        Some(Tag::Long(value)) => Some(*value),
        Some(Tag::Int(value)) => Some(i64::from(*value)),
        _ => None,
    }
}

fn token_in(data: &Compound) -> Option<Token> {
    Some(Token::from_halves(
        token_half(data, key::TOKEN_MSB)?,
        token_half(data, key::TOKEN_LSB)?,
    ))
}

fn token_of(value: &Tag) -> Option<Token> {
    match value {
        Tag::Compound(data) => token_in(data),
        _ => None,
    }
}

/// `AbstractTokenFactory.serialize` (`token/AbstractTokenFactory.java:38-46`),
/// shared by the three token factories.
fn token_write(factory: &'static str, value: &Tag) -> Result<Compound, Refusal> {
    let token = token_of(value).ok_or(Refusal::NotAToken { factory })?;
    Ok(token_compound(token))
}

/// `AbstractTokenFactory.deserialize` (`token/AbstractTokenFactory.java:57-65`),
/// shared by the three token factories.
fn token_read(factory: &'static str, data: &Compound) -> Result<Tag, Refusal> {
    let token = token_in(data).ok_or(Refusal::NotAToken { factory })?;
    Ok(token_tag(token))
}

/// `java.util.Random`, the 48-bit generator `RandomSeededTokenFactory` draws
/// from (`token/RandomSeededTokenFactory.java:16-17`). Only the two steps the
/// factory takes are ported: seeding, and `nextLong` through `next(32)`.
struct JavaRandom {
    /// The 48-bit state; bits above 48 are always zero.
    seed: u64,
}

impl JavaRandom {
    fn new(seed: i32) -> Self {
        Self {
            seed: (i64::from(seed) as u64 ^ 0x5DEE_CE66D) & ((1 << 48) - 1),
        }
    }

    fn next(&mut self, bits: u32) -> i32 {
        self.seed = (self.seed.wrapping_mul(0x5DEE_CE66D).wrapping_add(0xB)) & ((1 << 48) - 1);
        (self.seed >> (48 - bits)) as i32
    }

    /// `((long) next(32) << 32) + next(32)`, kept with Java's sign extension
    /// of each `int` half: the addition carries into the top half exactly as
    /// the Java expression does, which a plain concatenation of the two
    /// unsigned halves would not.
    fn next_long(&mut self) -> i64 {
        i64::from(self.next(32))
            .wrapping_shl(32)
            .wrapping_add(i64::from(self.next(32)))
    }
}

/// `StandardTokenFactory` (`token/StandardTokenFactory.java:13-41`): a token
/// built from a `UUID` input, saved by `AbstractTokenFactory`.
///
/// `getNewInstance` is `new StandardToken(input)` (`:31-34`).
pub struct StandardTokenFactory {
    input: TypeName,
    output: TypeName,
}

impl StandardTokenFactory {
    /// Built with the two names `TypeConstants` gives it: input `UUID`
    /// (`token/StandardTokenFactory.java:18-21`, `TypeConstants.java:33`),
    /// output `STANDARDTOKEN` (`token/AbstractTokenFactory.java:24-27`,
    /// `TypeConstants.java:70`).
    pub fn new() -> Self {
        Self {
            input: TypeName::new(key::UUID).expect("a constant type name"),
            output: TypeName::new(key::STANDARD_TOKEN).expect("a constant type name"),
        }
    }
}

impl Default for StandardTokenFactory {
    fn default() -> Self {
        Self::new()
    }
}

impl Factory for StandardTokenFactory {
    fn name(&self) -> &'static str {
        "StandardTokenFactory"
    }

    fn input(&self) -> &TypeName {
        &self.input
    }

    fn output(&self) -> &TypeName {
        &self.output
    }

    fn serialization_id(&self) -> i16 {
        key::STANDARD_TOKEN_ID
    }

    /// `new StandardToken(input)` (`token/StandardTokenFactory.java:33`): the
    /// `UUID` input, carried as its two halves, becomes the token unchanged.
    fn new_instance(
        &self,
        _controller: &Controller,
        input: Option<&Tag>,
        _context: &[Tag],
    ) -> Result<Tag, Refusal> {
        let tag = input.ok_or_else(|| Refusal::NoInput {
            factory: "StandardTokenFactory",
        })?;
        let token = token_of(tag).ok_or(Refusal::NotAToken {
            factory: "StandardTokenFactory",
        })?;
        Ok(token_tag(token))
    }

    fn write(&self, _controller: &Controller, value: &Tag) -> Result<Compound, Refusal> {
        token_write("StandardTokenFactory", value)
    }

    fn read(&self, _controller: &Controller, data: &Compound) -> Result<Tag, Refusal> {
        token_read("StandardTokenFactory", data)
    }
}

/// `InitializedTokenFactory` (`token/InitializedTokenFactory.java:12-33`): a
/// fresh token from no input, saved by `AbstractTokenFactory`.
///
/// `getNewInstance` is `new StandardToken()` (`:16-19`), the `UUID.randomUUID()`
/// constructor (`token/StandardToken.java:19-22`). The port draws no randomness
/// — fresh tokens are a counter in this port (`Tokens::take`,
/// `colony_requests/token.rs`), starting at 1 so the all-zero token is never
/// handed out as a fresh one.
pub struct InitializedTokenFactory {
    input: TypeName,
    output: TypeName,
    /// The next fresh token's bits; `1` to begin, saturating like `Tokens`.
    next: Cell<u128>,
}

impl InitializedTokenFactory {
    /// Built with the two names `TypeConstants` gives it: input
    /// `FACTORYVOIDINPUT` (`token/InitializedTokenFactory.java:23-26`,
    /// `TypeConstants.java:34`), output `STANDARDTOKEN`
    /// (`token/AbstractTokenFactory.java:24-27`).
    pub fn new() -> Self {
        Self {
            input: TypeName::new(key::FACTORY_VOID_INPUT).expect("a constant type name"),
            output: TypeName::new(key::STANDARD_TOKEN).expect("a constant type name"),
            next: Cell::new(1),
        }
    }
}

impl Default for InitializedTokenFactory {
    fn default() -> Self {
        Self::new()
    }
}

impl Factory for InitializedTokenFactory {
    fn name(&self) -> &'static str {
        "InitializedTokenFactory"
    }

    fn input(&self) -> &TypeName {
        &self.input
    }

    fn output(&self) -> &TypeName {
        &self.output
    }

    fn serialization_id(&self) -> i16 {
        key::INITIALIZED_TOKEN_ID
    }

    /// `new StandardToken()` (`token/InitializedTokenFactory.java:18`): input
    /// and context are both ignored, as `IntegerFactory` ignores them. Fresh
    /// every call, and never the zero token.
    fn new_instance(
        &self,
        _controller: &Controller,
        _input: Option<&Tag>,
        _context: &[Tag],
    ) -> Result<Tag, Refusal> {
        let value = self.next.get();
        self.next.set(value.saturating_add(1));
        Ok(token_tag(Token::new(value)))
    }

    fn write(&self, _controller: &Controller, value: &Tag) -> Result<Compound, Refusal> {
        token_write("InitializedTokenFactory", value)
    }

    fn read(&self, _controller: &Controller, data: &Compound) -> Result<Tag, Refusal> {
        token_read("InitializedTokenFactory", data)
    }
}

/// `RandomSeededTokenFactory` (`token/RandomSeededTokenFactory.java:10-33`): a
/// token drawn from an `Integer` seed, saved by `AbstractTokenFactory`.
///
/// `getNewInstance` is `new StandardToken(new UUID(new Random(input).nextLong(),
/// random.nextLong()))` (`:14-19`): the same seed renders the same token.
pub struct RandomSeededTokenFactory {
    input: TypeName,
    output: TypeName,
}

impl RandomSeededTokenFactory {
    /// Built with the two names it declares: input `TypeToken.of(Integer.class)`
    /// (`token/RandomSeededTokenFactory.java:23-26`), output `STANDARDTOKEN`
    /// (`token/AbstractTokenFactory.java:24-27`).
    pub fn new() -> Self {
        Self {
            input: TypeName::new(key::INTEGER).expect("a constant type name"),
            output: TypeName::new(key::STANDARD_TOKEN).expect("a constant type name"),
        }
    }
}

impl Default for RandomSeededTokenFactory {
    fn default() -> Self {
        Self::new()
    }
}

impl Factory for RandomSeededTokenFactory {
    fn name(&self) -> &'static str {
        "RandomSeededTokenFactory"
    }

    fn input(&self) -> &TypeName {
        &self.input
    }

    fn output(&self) -> &TypeName {
        &self.output
    }

    fn serialization_id(&self) -> i16 {
        key::RANDOM_SEED_TOKEN_ID
    }

    /// `new Random(input)`, two `nextLong` draws (`:16-17`). The seed is read
    /// through [`key::integer_of`], so the widths a save can hold are accepted
    /// the way `IntegerFactory` accepts them.
    fn new_instance(
        &self,
        _controller: &Controller,
        input: Option<&Tag>,
        _context: &[Tag],
    ) -> Result<Tag, Refusal> {
        let tag = input.ok_or_else(|| Refusal::NoInput {
            factory: "RandomSeededTokenFactory",
        })?;
        let seed = key::integer_of(tag).ok_or(Refusal::NotAnInteger {
            factory: "RandomSeededTokenFactory",
        })?;
        let mut random = JavaRandom::new(seed);
        let token = Token::from_halves(random.next_long(), random.next_long());
        Ok(token_tag(token))
    }

    fn write(&self, _controller: &Controller, value: &Tag) -> Result<Compound, Refusal> {
        token_write("RandomSeededTokenFactory", value)
    }

    fn read(&self, _controller: &Controller, data: &Compound) -> Result<Tag, Refusal> {
        token_read("RandomSeededTokenFactory", data)
    }
}

/// `TypeTokenFactory.TypeTokenSubTypeOverrideHandler`
/// (`TypeTokenFactory.java:64-78`).
///
/// Java's `matches` asks whether `TYPETOKEN` is among the input type's
/// superclasses (`:70`) — that is, whether the value is a `TypeToken` or a
/// subclass of one. The point is that a subclass is stored as the plain
/// `TypeToken` type, so a save that mentions a specialised token still reads
/// back as something the port has a factory for.
pub struct TypeTokenSubTypeOverrideHandler {
    output: TypeName,
}

impl TypeTokenSubTypeOverrideHandler {
    pub fn new() -> Self {
        Self {
            output: TypeName::new(key::TYPE_TOKEN).expect("a constant type name"),
        }
    }
}

impl Default for TypeTokenSubTypeOverrideHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl Override for TypeTokenSubTypeOverrideHandler {
    fn name(&self) -> &'static str {
        "TypeTokenFactory.TypeTokenSubTypeOverrideHandler"
    }

    fn matches(&self, name: &TypeName, universe: &Hierarchy) -> bool {
        universe
            .supertypes(name)
            .iter()
            .any(|supertype| supertype.as_str() == key::TYPE_TOKEN)
    }

    fn output(&self) -> TypeName {
        self.output.clone()
    }
}

/// One entry of a storage factory's `Object... context`, owned until the
/// typed [`Arg`]s can borrow from the whole vec at once.
enum OwnedArg {
    Stack(ItemStack),
    Size(i32),
    Flag(bool),
    Other(&'static str),
}

/// The class a context entry stands for in this encoding: a compound tag is
/// the stack, an `Int` tag the `Integer`, a `Byte` tag (what
/// `common::boolean` writes) a Boolean candidate.
fn context_kind(tag: &Tag) -> &'static str {
    match tag {
        Tag::End => "End",
        Tag::Byte(_) => "Byte",
        Tag::Short(_) => "Short",
        Tag::Int(_) => "Integer",
        Tag::Long(_) => "Long",
        Tag::Float(_) => "Float",
        Tag::Double(_) => "Double",
        Tag::ByteArray(_) => "ByteArray",
        Tag::String(_) => "String",
        Tag::List(_) => "List",
        Tag::Compound(_) => "ItemStack",
        Tag::IntArray(_) => "IntArray",
        Tag::LongArray(_) => "LongArray",
    }
}

fn storage_refusal(factory: &'static str, cause: storage_factory::Refusal) -> Refusal {
    Refusal::NotAStorage { factory, cause }
}

/// `context` as owned entries, in Java's order
/// (`IItemStorageFactory.java:20-48`, `IImmutableItemStorageFactory.java:20-37`):
/// entry 0 the stack compound, entry 1 the size ([`key::integer_of`] — the
/// widths a save can hold included), entries 2 and 3 the flags as `Byte`s.
/// A stack compound the network reader cannot parse is refused here,
/// wrapped as `crafting_api` wraps it, because it cannot become an
/// [`Arg::Stack`] at all; every other wrong class is handed to
/// `build_from_context` as [`Arg::Other`] so its refusal stays Java's.
fn owned_context(context: &[Tag], factory: &'static str) -> Result<Vec<OwnedArg>, Refusal> {
    let mut owned = Vec::with_capacity(context.len());
    for (position, tag) in context.iter().enumerate() {
        owned.push(match position {
            0 => match tag {
                Tag::Compound(_) => OwnedArg::Stack(
                    common::stack_in(tag)
                        .map_err(|found| storage_refusal(factory, found.into()))?,
                ),
                other => OwnedArg::Other(context_kind(other)),
            },
            1 => match key::integer_of(tag) {
                Some(size) => OwnedArg::Size(size),
                None => OwnedArg::Other(context_kind(tag)),
            },
            2 | 3 => match tag {
                Tag::Byte(flag) => OwnedArg::Flag(*flag != 0),
                other => OwnedArg::Other(context_kind(other)),
            },
            _ => OwnedArg::Other(context_kind(tag)),
        });
    }
    Ok(owned)
}

fn storage_args(owned: &[OwnedArg]) -> Vec<Arg<'_>> {
    owned
        .iter()
        .map(|arg| match arg {
            OwnedArg::Stack(stack) => Arg::Stack(stack),
            OwnedArg::Size(size) => Arg::Size(*size),
            OwnedArg::Flag(flag) => Arg::Flag(*flag),
            OwnedArg::Other(found) => Arg::Other(found),
        })
        .collect()
}

/// The class Java's `instanceof` saw, for a
/// [`storage_factory::Refusal::WrongParameter`] — the same names
/// `crafting_api::factory::arg_kind` gives an [`Arg`].
fn owned_kind(arg: &OwnedArg) -> &'static str {
    match arg {
        OwnedArg::Stack(_) => "ItemStack",
        OwnedArg::Size(_) => "Integer",
        OwnedArg::Flag(_) => "Boolean",
        OwnedArg::Other(found) => found,
    }
}

/// `serialize` of `ItemStorageFactory` (`ItemStorageFactory.java:63-73`)
/// through `crafting_api`: parse the crossed compound, write it back —
/// which is also where a stored stack count becomes the forced `1`.
fn item_storage_compound(value: &Tag, factory: &'static str) -> Result<Compound, Refusal> {
    let Tag::Compound(data) = value else {
        return Err(Refusal::NotACompound { key: key::DATA });
    };
    let storage =
        storage_factory::from_compound(data).map_err(|cause| storage_refusal(factory, cause))?;
    Ok(storage_factory::to_compound(&storage))
}

/// `deserialize` (`ItemStorageFactory.java:77-84`): the amount is `size`
/// and the stack's stored count is forced to `1` (`:80`), which the
/// crossed compound says by carrying the forced count back out.
fn item_storage_tag(data: &Compound, factory: &'static str) -> Result<Tag, Refusal> {
    let storage =
        storage_factory::from_compound(data).map_err(|cause| storage_refusal(factory, cause))?;
    Ok(Tag::Compound(storage_factory::to_compound(&storage)))
}

/// The immutable `serialize` (`ImmutableItemStorageFactory.java:44-49`):
/// Java copies to a mutable and runs the mutable serialize, so the bytes
/// are the mutable's — `to_compound_immutable` says the same thing.
fn immutable_storage_compound(value: &Tag, factory: &'static str) -> Result<Compound, Refusal> {
    let Tag::Compound(data) = value else {
        return Err(Refusal::NotACompound { key: key::DATA });
    };
    let storage = storage_factory::from_compound_immutable(data)
        .map_err(|cause| storage_refusal(factory, cause))?;
    Ok(storage_factory::to_compound_immutable(&storage))
}

/// The immutable `deserialize` (`ImmutableItemStorageFactory.java:52-56`):
/// read as a mutable, then made immutable.
fn immutable_storage_tag(data: &Compound, factory: &'static str) -> Result<Tag, Refusal> {
    let storage = storage_factory::from_compound_immutable(data)
        .map_err(|cause| storage_refusal(factory, cause))?;
    Ok(Tag::Compound(
        storage_factory::to_compound_immutable(&storage),
    ))
}

/// `ItemStorageFactory` (`core/colony/crafting/ItemStorageFactory.java`):
/// a mutable storage built from a stack, a size and two flags in the
/// context (`IItemStorageFactory.java:18-50`).
///
/// The value crosses as `Tag::Compound` of the four-key compound
/// `crate::crafting_api::factory` already writes — the same shape a token
/// crosses as — and the stack count inside it is the forced `1`
/// (`ItemStorageFactory.java:80`): a stored count is never the amount,
/// `size` is.
pub struct ItemStorageFactory {
    input: TypeName,
    output: TypeName,
}

impl ItemStorageFactory {
    /// Built with the two names `TypeConstants` gives it: input
    /// `FACTORYVOIDINPUT` (`ItemStorageFactory.java:49-52`,
    /// `TypeConstants.java:34`), output `ITEMSTORAGE` (`:42-45`,
    /// `TypeConstants.java:41`).
    pub fn new() -> Self {
        Self {
            input: TypeName::new(key::FACTORY_VOID_INPUT).expect("a constant type name"),
            output: TypeName::new(key::ITEM_STORAGE).expect("a constant type name"),
        }
    }
}

impl Default for ItemStorageFactory {
    fn default() -> Self {
        Self::new()
    }
}

impl Factory for ItemStorageFactory {
    fn name(&self) -> &'static str {
        "ItemStorageFactory"
    }

    fn input(&self) -> &TypeName {
        &self.input
    }

    fn output(&self) -> &TypeName {
        &self.output
    }

    fn serialization_id(&self) -> i16 {
        key::ITEM_STORAGE_ID
    }

    /// The default `getNewInstance(controller, token, context...)`
    /// (`IItemStorageFactory.java:18-50`) through
    /// [`storage_factory::build_from_context`]: the `FactoryVoidInput`
    /// token is the sentinel and is ignored, the context carries the stack
    /// compound, the size and the two optional flags.
    fn new_instance(
        &self,
        _controller: &Controller,
        _input: Option<&Tag>,
        context: &[Tag],
    ) -> Result<Tag, Refusal> {
        let owned = owned_context(context, self.name())?;
        let storage = storage_factory::build_from_context(&storage_args(&owned))
            .map_err(|cause| storage_refusal(self.name(), cause))?;
        Ok(Tag::Compound(storage_factory::to_compound(&storage)))
    }

    fn write(&self, _controller: &Controller, value: &Tag) -> Result<Compound, Refusal> {
        item_storage_compound(value, self.name())
    }

    fn read(&self, _controller: &Controller, data: &Compound) -> Result<Tag, Refusal> {
        item_storage_tag(data, self.name())
    }
}

/// `ImmutableItemStorageFactory`
/// (`core/colony/crafting/ImmutableItemStorageFactory.java`): the immutable
/// twin, built from a stack and a size only
/// (`IImmutableItemStorageFactory.java:18-37`).
///
/// It crosses exactly as its mutable twin does — `serialize` copies to a
/// mutable (`:44-49`), `deserialize` reads a mutable and makes it immutable
/// (`:52-56`) — so the compound is the same four keys.
pub struct ImmutableItemStorageFactory {
    input: TypeName,
    output: TypeName,
}

impl ImmutableItemStorageFactory {
    /// Built with the two names `TypeConstants` gives it: input
    /// `FACTORYVOIDINPUT` (`ImmutableItemStorageFactory.java:32-35`,
    /// `TypeConstants.java:34`), output `IMMUTABLEITEMSTORAGE` (`:25-28`,
    /// `TypeConstants.java:43`).
    pub fn new() -> Self {
        Self {
            input: TypeName::new(key::FACTORY_VOID_INPUT).expect("a constant type name"),
            output: TypeName::new(key::IMMUTABLE_ITEM_STORAGE).expect("a constant type name"),
        }
    }
}

impl Default for ImmutableItemStorageFactory {
    fn default() -> Self {
        Self::new()
    }
}

impl Factory for ImmutableItemStorageFactory {
    fn name(&self) -> &'static str {
        "ImmutableItemStorageFactory"
    }

    fn input(&self) -> &TypeName {
        &self.input
    }

    fn output(&self) -> &TypeName {
        &self.output
    }

    fn serialization_id(&self) -> i16 {
        key::IMMUTABLE_ITEM_STORAGE_ID
    }

    /// The default `getNewInstance(controller, token, context...)`
    /// (`IImmutableItemStorageFactory.java:18-37`) narrowed to its two
    /// entries, then [`storage_factory::build_immutable`]: arity, stack
    /// class and size class are Java's checks in Java's order, with
    /// `crafting_api`'s own refusal words; anything past the size is
    /// ignored, as the Java default ignores it.
    fn new_instance(
        &self,
        _controller: &Controller,
        _input: Option<&Tag>,
        context: &[Tag],
    ) -> Result<Tag, Refusal> {
        let owned = owned_context(context, self.name())?;
        if owned.len() < 2 {
            return Err(storage_refusal(
                self.name(),
                storage_factory::Refusal::TooFewParameters { got: owned.len() },
            ));
        }
        let stack = match owned.first() {
            Some(OwnedArg::Stack(stack)) => stack,
            Some(other) => {
                return Err(storage_refusal(
                    self.name(),
                    storage_factory::Refusal::WrongParameter {
                        position: 0,
                        expected: "ItemStack",
                        found: owned_kind(other),
                    },
                ));
            }
            None => {
                return Err(storage_refusal(
                    self.name(),
                    storage_factory::Refusal::TooFewParameters { got: owned.len() },
                ));
            }
        };
        let size = match owned.get(1) {
            Some(OwnedArg::Size(size)) => *size,
            Some(other) => {
                return Err(storage_refusal(
                    self.name(),
                    storage_factory::Refusal::WrongParameter {
                        position: 1,
                        expected: "Integer",
                        found: owned_kind(other),
                    },
                ));
            }
            None => {
                return Err(storage_refusal(
                    self.name(),
                    storage_factory::Refusal::TooFewParameters { got: owned.len() },
                ));
            }
        };
        let storage = storage_factory::build_immutable(stack, size)
            .map_err(|cause| storage_refusal(self.name(), cause))?;
        Ok(Tag::Compound(
            storage_factory::to_compound_immutable(&storage),
        ))
    }

    fn write(&self, _controller: &Controller, value: &Tag) -> Result<Compound, Refusal> {
        immutable_storage_compound(value, self.name())
    }

    fn read(&self, _controller: &Controller, data: &Compound) -> Result<Tag, Refusal> {
        immutable_storage_tag(data, self.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn controller() -> Controller {
        let mut controller = Controller::new(Hierarchy::new());
        controller
            .register(Box::new(IntegerFactory::new()))
            .expect("the integer factory registers");
        controller
            .register(Box::new(TypeNameFactory::new()))
            .expect("the type name factory registers");
        controller
    }

    #[test]
    fn the_two_standard_factories_declare_java_s_io_types_and_ids() {
        let integer = IntegerFactory::new();
        assert_eq!(integer.input().as_str(), key::FACTORY_VOID_INPUT);
        assert_eq!(integer.output().as_str(), key::INTEGER);
        assert_eq!(integer.serialization_id(), 30);

        let token = TypeNameFactory::new();
        assert_eq!(token.input().as_str(), key::CLASS);
        assert_eq!(token.output().as_str(), key::TYPE_TOKEN);
        assert_eq!(token.serialization_id(), 31);
    }

    #[test]
    fn the_integer_factory_starts_at_zero_and_says_nothing_about_its_input() {
        let controller = controller();
        let factory = IntegerFactory::new();
        // Java ignores input and context (`IntegerFactory.java:32-36`).
        assert_eq!(
            factory
                .new_instance(&controller, None, &[Tag::Int(99)])
                .expect("zero"),
            Tag::Int(0)
        );
    }

    #[test]
    fn an_integer_round_trips_through_its_compound() {
        let controller = controller();
        let factory = IntegerFactory::new();
        for value in [Tag::Int(0), Tag::Int(-7), Tag::Int(i32::MAX)] {
            let compound = factory.write(&controller, &value).expect("written");
            assert_eq!(
                compound.get(&key::VALUE.into()),
                Some(&value),
                "the number lives under Value"
            );
            assert_eq!(factory.read(&controller, &compound).expect("read"), value);
        }
    }

    #[test]
    fn an_integer_written_from_another_width_reads_back_as_an_int() {
        // `getInt` coerces the widths a save can hold.
        let controller = controller();
        let factory = IntegerFactory::new();
        let compound = factory.write(&controller, &Tag::Short(12)).expect("written");
        assert_eq!(factory.read(&controller, &compound).expect("read"), Tag::Int(12));
    }

    #[test]
    fn a_broken_integer_compound_is_refused_by_name_not_read_as_zero() {
        let controller = controller();
        let factory = IntegerFactory::new();
        let Tag::Compound(empty) = Tag::compound(std::iter::empty::<(&str, Tag)>()) else {
            panic!("a compound");
        };
        assert_eq!(
            factory.read(&controller, &empty),
            Err(Refusal::MissingValue {
                factory: "IntegerFactory"
            })
        );
        let Tag::Compound(wrong) = Tag::compound([(key::VALUE, Tag::String("trois".into()))])
        else {
            panic!("a compound");
        };
        assert_eq!(
            factory.read(&controller, &wrong),
            Err(Refusal::NotAnInteger {
                factory: "IntegerFactory"
            })
        );
    }

    #[test]
    fn a_value_of_no_numeric_kind_is_not_written_as_an_integer() {
        let controller = controller();
        assert_eq!(
            IntegerFactory::new().write(&controller, &Tag::String("1".into())),
            Err(Refusal::NotAnInteger {
                factory: "IntegerFactory"
            })
        );
    }

    #[test]
    fn a_type_name_round_trips_and_is_never_rewritten_on_the_way_in() {
        let controller = controller();
        let factory = TypeNameFactory::new();
        let given = Tag::String("com.minecolonies.coremod.util.Foo".into());
        // `getNewInstance` does not migrate; only the read does (`:56`).
        let built = factory
            .new_instance(&controller, Some(&given), &[])
            .expect("a name");
        assert_eq!(built, given);

        let compound = factory.write(&controller, &built).expect("written");
        assert_eq!(
            compound.get(&key::VALUE.into()),
            Some(&Tag::String("com.minecolonies.coremod.util.Foo".into()))
        );
        // ... and the read does migrate it.
        assert_eq!(
            factory.read(&controller, &compound).expect("read"),
            Tag::String("com.minecolonies.core.util.Foo".into())
        );
    }

    #[test]
    fn a_type_name_factory_without_input_refuses_to_name_nothing() {
        let controller = controller();
        assert_eq!(
            TypeNameFactory::new().new_instance(&controller, None, &[]),
            Err(Refusal::NoInput {
                factory: "TypeTokenFactory"
            })
        );
        assert_eq!(
            TypeNameFactory::new().new_instance(&controller, Some(&Tag::Int(1)), &[]),
            Err(Refusal::NotATypeName {
                factory: "TypeTokenFactory"
            })
        );
    }

    #[test]
    fn a_checked_type_name_factory_refuses_a_name_its_universe_lacks() {
        let universe = Hierarchy::with([("Stack", "IRequestable")]);
        let mut controller = Controller::new(universe.clone());
        controller
            .register(Box::new(TypeNameFactory::checked(universe)))
            .expect("registers");
        let factory = TypeNameFactory::checked(Hierarchy::with([("Stack", "IRequestable")]));
        let Tag::Compound(known) = Tag::compound([(
            key::VALUE,
            Tag::String("com.minecolonies.api.colony.requestsystem.requestable.Stack".into()),
        )]) else {
            panic!("a compound");
        };

        // The hierarchy holds short names, so the class name is unknown: refused.
        assert_eq!(
            factory.read(&controller, &known),
            Err(Refusal::UnknownTypeName {
                name: "com.minecolonies.api.colony.requestsystem.requestable.Stack".to_owned()
            })
        );

        let Tag::Compound(named) =
            Tag::compound([(key::VALUE, Tag::String("Stack".into()))])
        else {
            panic!("a compound");
        };
        assert_eq!(
            factory.read(&controller, &named).expect("known"),
            Tag::String("Stack".into())
        );
    }

    #[test]
    fn an_unknown_name_is_still_accepted_when_no_universe_was_given() {
        // This is the honest limit: without a class universe the port cannot do
        // what `Class.forName` did, and it does not pretend otherwise.
        let controller = controller();
        let factory = TypeNameFactory::new();
        assert!(factory.universe().is_none());
        let Tag::Compound(data) =
            Tag::compound([(key::VALUE, Tag::String("not.a.Class".into()))])
        else {
            panic!("a compound");
        };
        assert_eq!(
            factory.read(&controller, &data).expect("accepted"),
            Tag::String("not.a.Class".into())
        );
    }

    #[test]
    fn the_type_token_override_matches_a_subclass_and_not_a_stranger() {
        let universe = Hierarchy::with([
            ("com.example.MyToken", key::TYPE_TOKEN),
            ("com.example.Other", "java.lang.Object"),
        ]);
        let handler = TypeTokenSubTypeOverrideHandler::new();
        assert!(handler.matches(&TypeName::new("com.example.MyToken").expect("a name"), &universe));
        // A TypeToken is its own supertype, so the handler matches it too.
        assert!(handler.matches(&TypeName::new(key::TYPE_TOKEN).expect("a name"), &universe));
        assert!(!handler.matches(&TypeName::new("com.example.Other").expect("a name"), &universe));
        assert_eq!(handler.output().as_str(), key::TYPE_TOKEN);
    }

    #[test]
    fn the_three_token_factories_declare_java_s_io_types_and_ids() {
        let standard = StandardTokenFactory::new();
        assert_eq!(standard.input().as_str(), key::UUID);
        assert_eq!(standard.output().as_str(), key::STANDARD_TOKEN);
        assert_eq!(standard.serialization_id(), 0);

        let initialized = InitializedTokenFactory::new();
        assert_eq!(initialized.input().as_str(), key::FACTORY_VOID_INPUT);
        assert_eq!(initialized.output().as_str(), key::STANDARD_TOKEN);
        assert_eq!(initialized.serialization_id(), 1);

        let seeded = RandomSeededTokenFactory::new();
        assert_eq!(seeded.input().as_str(), key::INTEGER);
        assert_eq!(seeded.output().as_str(), key::STANDARD_TOKEN);
        assert_eq!(seeded.serialization_id(), 2);
    }

    #[test]
    fn a_standard_token_from_a_uuid_writes_and_reads_back_as_its_two_halves() {
        let controller = controller();
        let factory = StandardTokenFactory::new();
        let uuid = Tag::compound([
            (key::TOKEN_MSB, Tag::Long(0x0123_4567_89ab_cdef_u64 as i64)),
            (key::TOKEN_LSB, Tag::Long(-9)),
        ]);
        let built = factory
            .new_instance(&controller, Some(&uuid), &[])
            .expect("a token");
        assert_eq!(built, uuid);

        let compound = factory.write(&controller, &built).expect("written");
        assert_eq!(
            compound.get(&key::TOKEN_MSB.into()),
            Some(&Tag::Long(0x0123_4567_89ab_cdef_u64 as i64))
        );
        assert_eq!(compound.get(&key::TOKEN_LSB.into()), Some(&Tag::Long(-9)));
        assert_eq!(factory.read(&controller, &compound).expect("read"), built);
    }

    #[test]
    fn a_token_factory_refuses_a_value_that_is_not_a_token_by_name() {
        let controller = controller();
        let factory = StandardTokenFactory::new();
        assert_eq!(
            factory.new_instance(&controller, None, &[]),
            Err(Refusal::NoInput {
                factory: "StandardTokenFactory"
            })
        );
        assert_eq!(
            factory.new_instance(&controller, Some(&Tag::Int(1)), &[]),
            Err(Refusal::NotAToken {
                factory: "StandardTokenFactory"
            })
        );
        let Tag::Compound(half) = Tag::compound([(key::TOKEN_MSB, Tag::Long(1))]) else {
            panic!("a compound");
        };
        assert_eq!(
            factory.read(&controller, &half),
            Err(Refusal::NotAToken {
                factory: "StandardTokenFactory"
            })
        );
        assert_eq!(
            RandomSeededTokenFactory::new().new_instance(
                &controller,
                Some(&Tag::String("graine".into())),
                &[]
            ),
            Err(Refusal::NotAnInteger {
                factory: "RandomSeededTokenFactory"
            })
        );
    }

    fn stack_tag(name: &str, count: i32) -> Tag {
        common::stack(&ItemStack::new(name, count).expect("a literal stack name parses"))
    }

    #[test]
    fn the_two_storage_factories_declare_java_s_io_types_and_ids() {
        let mutable = ItemStorageFactory::new();
        assert_eq!(mutable.input().as_str(), key::FACTORY_VOID_INPUT);
        assert_eq!(mutable.output().as_str(), key::ITEM_STORAGE);
        assert_eq!(mutable.serialization_id(), 27);
        assert_eq!(
            mutable.serialization_id(),
            crate::rs_factory::verified_id("ItemStorageFactory").expect("measured")
        );

        let immutable = ImmutableItemStorageFactory::new();
        assert_eq!(immutable.input().as_str(), key::FACTORY_VOID_INPUT);
        assert_eq!(immutable.output().as_str(), key::IMMUTABLE_ITEM_STORAGE);
        assert_eq!(immutable.serialization_id(), 45);
        assert_eq!(
            immutable.serialization_id(),
            crate::rs_factory::verified_id("ImmutableItemStorageFactory").expect("measured")
        );
    }

    #[test]
    fn a_mutable_storage_written_and_read_back_keeps_its_amount_and_forces_the_count_to_one() {
        let mut controller = Controller::new(Hierarchy::new());
        controller
            .register(Box::new(ItemStorageFactory::new()))
            .expect("registers");
        let factory = ItemStorageFactory::new();
        // A stack of 64 in, an amount of 12 asked: the count is not the amount.
        let built = factory
            .new_instance(
                &controller,
                None,
                &[
                    stack_tag("minecraft:stone", 64),
                    Tag::Int(12),
                    Tag::Byte(1),
                    Tag::Byte(0),
                ],
            )
            .expect("built");
        let written = factory.write(&controller, &built).expect("written");
        let stored_stack =
            common::stack_of(&written, storage_factory::STACK).expect("a written stack");
        assert_eq!(stored_stack.count, 1);
        assert_eq!(stored_stack.item.as_str(), "minecraft:stone");
        assert_eq!(
            written.get(&storage_factory::SIZE.into()),
            Some(&Tag::Int(12))
        );
        assert_eq!(
            written.get(&storage_factory::IGNORE_DAMAGE.into()),
            Some(&Tag::Byte(1))
        );
        assert_eq!(
            written.get(&storage_factory::IGNORE_NBT.into()),
            Some(&Tag::Byte(0))
        );
        assert_eq!(factory.read(&controller, &written).expect("read"), built);

        // The read side forces the count, as `deserialize` does (`:79-80`):
        // a hand-written compound whose stack still says 64 reads back at 1.
        let hand = Compound::from([
            (storage_factory::STACK.into(), stack_tag("minecraft:stone", 64)),
            (storage_factory::SIZE.into(), Tag::Int(12)),
            (storage_factory::IGNORE_DAMAGE.into(), Tag::Byte(1)),
            (storage_factory::IGNORE_NBT.into(), Tag::Byte(0)),
        ]);
        assert_eq!(factory.read(&controller, &hand).expect("read"), built);

        // And through the controller envelope, under id 27.
        let output = TypeName::new(key::ITEM_STORAGE).expect("a name");
        let envelope = controller.write(&output, &built).expect("written");
        assert_eq!(
            envelope.get(&key::NEW_TYPE.into()),
            Some(&Tag::Short(27))
        );
        assert_eq!(controller.read(&envelope).expect("read"), built);
    }

    #[test]
    fn an_immutable_storage_written_and_read_back_keeps_the_same_item() {
        let mut controller = Controller::new(Hierarchy::new());
        controller
            .register(Box::new(ImmutableItemStorageFactory::new()))
            .expect("registers");
        let factory = ImmutableItemStorageFactory::new();
        let built = factory
            .new_instance(
                &controller,
                None,
                &[stack_tag("minecraft:stone", 64), Tag::Int(12)],
            )
            .expect("built");
        let written = factory.write(&controller, &built).expect("written");
        let stored_stack =
            common::stack_of(&written, storage_factory::STACK).expect("a written stack");
        assert_eq!(stored_stack.count, 1);
        assert_eq!(stored_stack.item.as_str(), "minecraft:stone");
        assert_eq!(
            written.get(&storage_factory::SIZE.into()),
            Some(&Tag::Int(12))
        );
        assert_eq!(factory.read(&controller, &written).expect("read"), built);

        // And through the controller envelope, under id 45.
        let output = TypeName::new(key::IMMUTABLE_ITEM_STORAGE).expect("a name");
        let envelope = controller.write(&output, &built).expect("written");
        assert_eq!(
            envelope.get(&key::NEW_TYPE.into()),
            Some(&Tag::Short(45))
        );
        assert_eq!(controller.read(&envelope).expect("read"), built);
    }

    #[test]
    fn a_broken_storage_is_refused_in_crafting_api_s_own_terms() {
        let controller = controller();
        assert_eq!(
            ItemStorageFactory::new().read(&controller, &Compound::new()),
            Err(Refusal::NotAStorage {
                factory: "ItemStorageFactory",
                cause: storage_factory::Refusal::MissingStack,
            })
        );
        assert_eq!(
            ImmutableItemStorageFactory::new().new_instance(&controller, None, &[]),
            Err(Refusal::NotAStorage {
                factory: "ImmutableItemStorageFactory",
                cause: storage_factory::Refusal::TooFewParameters { got: 0 },
            })
        );
        assert_eq!(
            ItemStorageFactory::new().write(&controller, &Tag::Int(1)),
            Err(Refusal::NotACompound { key: key::DATA })
        );
    }

    #[test]
    fn every_factory_and_handler_names_itself_after_its_java_class() {
        assert_eq!(IntegerFactory::new().name(), "IntegerFactory");
        assert_eq!(TypeNameFactory::new().name(), "TypeTokenFactory");
        assert_eq!(StandardTokenFactory::new().name(), "StandardTokenFactory");
        assert_eq!(
            InitializedTokenFactory::new().name(),
            "InitializedTokenFactory"
        );
        assert_eq!(
            RandomSeededTokenFactory::new().name(),
            "RandomSeededTokenFactory"
        );
        assert_eq!(
            TypeTokenSubTypeOverrideHandler::new().name(),
            "TypeTokenFactory.TypeTokenSubTypeOverrideHandler"
        );
        assert_eq!(ItemStorageFactory::new().name(), "ItemStorageFactory");
        assert_eq!(
            ImmutableItemStorageFactory::new().name(),
            "ImmutableItemStorageFactory"
        );
    }
}
