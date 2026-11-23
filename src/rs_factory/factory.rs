//! `IFactory` and the two factories the controller ships with.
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

use mod_api::{Compound, Tag};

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
    /// only the two standard factories can honestly promise.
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
    fn every_factory_and_handler_names_itself_after_its_java_class() {
        assert_eq!(IntegerFactory::new().name(), "IntegerFactory");
        assert_eq!(TypeNameFactory::new().name(), "TypeTokenFactory");
        assert_eq!(
            TypeTokenSubTypeOverrideHandler::new().name(),
            "TypeTokenFactory.TypeTokenSubTypeOverrideHandler"
        );
    }
}
