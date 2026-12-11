//! The type key: what a `TypeToken` is once there is no JVM.
//!
//! Java keys every factory by `com.google.common.reflect.TypeToken`, a wrapper
//! around `java.lang.Class<?>` (`TypeConstants.java:26-34`). That wrapper buys
//! three things: `Class.forName` to turn a saved name back into a class,
//! `getRawType().getName()` to turn a class into a saved name, and
//! `ReflectionUtils.getSuperClasses` (`ReflectionUtils.java:36-55`) to walk a
//! class's parents and interfaces.
//!
//! **A WebAssembly guest has none of the three.** There is no class loader, no
//! `Class`, no reflection: a mod is a Rust crate whose types are erased at
//! compile time. So the key here is [`TypeName`] — **the string `Class.getName()`
//! would have returned** — and the parent walk is [`Hierarchy`], a table the
//! caller fills in. That is not a simplification of the port: it is the shape
//! Java's own save format already uses, because `TypeTokenFactory` writes
//! `typeToken.getRawType().getName()` and nothing else (`TypeTokenFactory.java:45`,
//! `:83`). The name *is* the persisted key in Java too.
//!
//! **What a name cannot do, and is therefore refused rather than faked.** A name
//! is only a string: `TypeName::get` accepts any of them, where `Class.forName`
//! would have thrown `ClassNotFoundException`. A caller that wants that check
//! back hands its [`Hierarchy`] to [`crate::rs_factory::TypeNameFactory`], which
//! refuses an unknown name (`Refusal::UnknownTypeName`). Java's exception is a
//! crash in a save loader; the port's refusal is a named value.

use mod_api::{Compound, Tag};

use super::Refusal;

/// The NBT key an `IntegerFactory` compound holds its number under —
/// `NbtTagConstants.TAG_VALUE` (`api/util/constant/NbtTagConstants.java:330`).
pub const VALUE: &str = "Value";

/// The legacy output-type key of the controller envelope —
/// `StandardFactoryController.NBT_TYPE` (`StandardFactoryController.java:29`),
/// also `NbtTagConstants.TAG_TYPE` (`:90`). **Written by old saves only**; the
/// current controller writes [`NEW_TYPE`] and reads this one as a fallback
/// (`StandardFactoryController.java:289-301`).
pub const TYPE: &str = "Type";

/// The payload key of the controller envelope (`StandardFactoryController.java:30`).
pub const DATA: &str = "Data";

/// The current output-type key of the controller envelope, a **short**
/// serialization id (`StandardFactoryController.java:31`).
pub const NEW_TYPE: &str = "NType";

/// A port-side name for "the collection itself", used when a list holds
/// something that is not an envelope. Java's `ListTag` has no key — it is the
/// value, not a field — so there is no `NbtTagConstants` name to borrow.
pub const LIST: &str = "List";

/// `SerializationIdentifierConstants.INTEGER_FACTORY_ID`
/// (`SerializationIdentifierConstants.java:38`).
pub const INTEGER_FACTORY_ID: i16 = 30;

/// `SerializationIdentifierConstants.TYPE_TOKEN_ID`
/// (`SerializationIdentifierConstants.java:39`).
pub const TYPE_TOKEN_ID: i16 = 31;

/// `SerializationIdentifierConstants.STANDARD_TOKEN_ID`
/// (`SerializationIdentifierConstants.java:8`).
pub const STANDARD_TOKEN_ID: i16 = 0;

/// `SerializationIdentifierConstants.INITIALIZED_TOKEN_ID`
/// (`SerializationIdentifierConstants.java:9`).
pub const INITIALIZED_TOKEN_ID: i16 = 1;

/// `SerializationIdentifierConstants.RANDOM_SEED_TOKEN_ID`
/// (`SerializationIdentifierConstants.java:10`).
pub const RANDOM_SEED_TOKEN_ID: i16 = 2;

/// `SerializationIdentifierConstants.ITEM_STORAGE_ID`
/// (`SerializationIdentifierConstants.java:35`) — the id `VERIFIED_IDS`
/// measures for `ItemStorageFactory`.
pub const ITEM_STORAGE_ID: i16 = 27;

/// `SerializationIdentifierConstants.IMMUTABLE_ITEM_STORAGE_ID`
/// (`SerializationIdentifierConstants.java:53`) — the id `VERIFIED_IDS`
/// measures for `ImmutableItemStorageFactory`.
pub const IMMUTABLE_ITEM_STORAGE_ID: i16 = 45;

/// `AbstractTokenFactory.NBT_MSB` (`token/AbstractTokenFactory.java:18`): the
/// most significant half of a token's `UUID`, as a `long`.
pub const TOKEN_MSB: &str = "Id_MSB";

/// `AbstractTokenFactory.NBT_LSB` (`token/AbstractTokenFactory.java:19`): the
/// least significant half of a token's `UUID`, as a `long`.
pub const TOKEN_LSB: &str = "Id_LSB";

/// `TypeConstants.INTEGER` — `TypeToken.of(Integer.class)`
/// (`TypeConstants.java:26`).
pub const INTEGER: &str = "java.lang.Integer";

/// `TypeConstants.TYPETOKEN` (`TypeConstants.java:27`). Guava's class has no
/// parent in the port's universe; the override handler that matches it is
/// [`super::TypeTokenSubTypeOverrideHandler`].
pub const TYPE_TOKEN: &str = "com.google.common.reflect.TypeToken";

/// `TypeConstants.CLASS` (`TypeConstants.java:28`), the **input** type of
/// `TypeTokenFactory` (`TypeTokenFactory.java:26-29`).
pub const CLASS: &str = "java.lang.Class";

/// `TypeConstants.FACTORYVOIDINPUT` (`TypeConstants.java:34`), the input type of
/// every factory that needs no input at all (`IntegerFactory.java:25-28`).
pub const FACTORY_VOID_INPUT: &str =
    "com.minecolonies.api.colony.requestsystem.factory.FactoryVoidInput";

/// `TypeConstants.UUID` — `TypeToken.of(UUID.class)` (`TypeConstants.java:33`),
/// the **input** type of `StandardTokenFactory`
/// (`token/StandardTokenFactory.java:18-21`).
pub const UUID: &str = "java.util.UUID";

/// `TypeConstants.STANDARDTOKEN` — `TypeToken.of(StandardToken.class)`
/// (`TypeConstants.java:70`), the **output** type of the three token factories
/// (`token/AbstractTokenFactory.java:24-27`).
pub const STANDARD_TOKEN: &str = "com.minecolonies.api.colony.requestsystem.token.StandardToken";

/// `TypeConstants.ITEMSTORAGE` — `TypeToken.of(ItemStorage.class)`
/// (`TypeConstants.java:41`), the **output** type of `ItemStorageFactory`
/// (`core/colony/crafting/ItemStorageFactory.java:42-45`).
pub const ITEM_STORAGE: &str = "com.minecolonies.api.crafting.ItemStorage";

/// `TypeConstants.IMMUTABLEITEMSTORAGE` —
/// `TypeToken.of(ImmutableItemStorage.class)` (`TypeConstants.java:43`), the
/// **output** type of `ImmutableItemStorageFactory`
/// (`core/colony/crafting/ImmutableItemStorageFactory.java:25-28`).
pub const IMMUTABLE_ITEM_STORAGE: &str =
    "com.minecolonies.api.crafting.ImmutableItemStorage";

/// The package fragment Java rewrites when reading a saved type name:
/// `...coremod.X` became `...core.X` when the mod package was renamed. Both
/// readers do it, and both do it to the **whole string**
/// (`TypeTokenFactory.java:56`, `:91`; `StandardFactoryController.java:291`).
pub const LEGACY: &str = "coremod";

/// What [`LEGACY`] is rewritten to (`TypeTokenFactory.java:56`).
pub const MODERN: &str = "core";

/// A type key: the name `Class.getName()` would have given, and nothing else.
///
/// Ordered and hashable so a `BTreeMap`/`HashSet` of them is deterministic —
/// which the Java controller is not (it iterates `HashSet<IFactory<?, ?>>`,
/// `StandardFactoryController.java:168`, `:208`, `:211`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TypeName(String);

impl TypeName {
    /// A name taken as it is. Refuses only what cannot name a type at all: an
    /// empty or blank string. Java reaches the same verdict one layer later, in
    /// `Class.forName("")`, which throws (`TypeTokenFactory.java:56-61`).
    pub fn new(raw: &str) -> Result<Self, Refusal> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(Refusal::EmptyTypeName);
        }
        Ok(Self(raw.to_owned()))
    }

    /// The same name with the legacy package fragment rewritten, exactly as both
    /// Java readers do it — `String.replace`, so **every** occurrence, not just a
    /// package prefix (`TypeTokenFactory.java:56`).
    pub fn migrated(&self) -> Self {
        Self(self.0.replace(LEGACY, MODERN))
    }

    /// The name, as it was given (or as [`Self::migrated`] rewrote it).
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The Java class name of a value that should *be* a type key.
    pub fn of_value(tag: &Tag) -> Option<Self> {
        match tag {
            Tag::String(name) => Some(Self(name.to_string_lossy())),
            _ => None,
        }
    }
}

impl std::fmt::Display for TypeName {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// The parent walk `ReflectionUtils.getSuperClasses` gives Java, as a table.
///
/// Java answers with the token's own types plus their raw types
/// (`ReflectionUtils.java:44-51`): itself, its superclass chain, its interfaces,
/// and `Object`. There is no such thing to read here, so the caller declares the
/// edges it cares about — usually only the few the factories dispatch on (a
/// `StandardRequests.ItemStackRequest` is an `IRequest`, a `HashBiMap` is a `Map`,
/// and so on). A name with no edge still has itself as its only supertype, which
/// is Java's answer for a class with no parent beyond `Object`.
///
/// **An empty hierarchy is a valid one.** It means "every name stands alone",
/// which is exactly what a controller holding only `Integer` and `TypeToken`
/// needs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hierarchy {
    /// `(child, direct parent)`, in the order the caller gave them.
    edges: Vec<(String, String)>,
}

impl Hierarchy {
    /// A universe where no two names are related.
    pub fn new() -> Self {
        Self::default()
    }

    /// A universe from `(child, parent)` pairs. A pair that names the same type
    /// twice adds nothing and is dropped, so [`Self::supertypes`] cannot loop on
    /// a self-edge.
    pub fn with(edges: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>) -> Self {
        let mut kept: Vec<(String, String)> = Vec::new();
        for (child, parent) in edges {
            let child = child.into();
            let parent = parent.into();
            if child == parent {
                continue;
            }
            let edge = (child, parent);
            if !kept.contains(&edge) {
                kept.push(edge);
            }
        }
        Self { edges: kept }
    }

    /// The types `name` is: itself first, then its parents, depth first in
    /// declaration order, each one once.
    ///
    /// **This is a walk with a guard, not a recursion.** A cycle in the table
    /// (`A → B → A`, which a caller can write by hand and Java cannot reach
    /// through `Class`) terminates because a visited name is never walked again.
    pub fn supertypes(&self, name: &TypeName) -> Vec<TypeName> {
        let mut found: Vec<TypeName> = Vec::new();
        let mut pending: Vec<String> = vec![name.as_str().to_owned()];
        while let Some(current) = pending.pop() {
            if found.iter().any(|known| known.as_str() == current) {
                continue;
            }
            found.push(TypeName(current.clone()));
            // Parents are pushed in reverse so a name declared first is walked
            // first: `push`/`pop` is a stack, and the answer should follow the
            // table as it was written, not as it was reversed.
            let parents: Vec<&String> = self
                .edges
                .iter()
                .filter(|(child, _)| *child == current)
                .map(|(_, parent)| parent)
                .collect();
            for parent in parents.into_iter().rev() {
                pending.push(parent.clone());
            }
        }
        found
    }

    /// Whether this universe has heard of `name` at all — as a child or as a
    /// parent. Java's equivalent question is "did `Class.forName` succeed".
    pub fn knows(&self, name: &TypeName) -> bool {
        self.edges
            .iter()
            .any(|(child, parent)| child == name.as_str() || parent == name.as_str())
    }

    /// The declared edges, in order. For a report, not for a rule.
    pub fn edges(&self) -> &[(String, String)] {
        &self.edges
    }
}

/// An integer a tag holds, in whichever width it was saved.
///
/// `CompoundTag.getInt` accepts `Byte`, `Short`, `Int` and `Long` and coerces,
/// and answers `0` for anything else (`CompoundTag.java`, `getInt`). The port
/// keeps the four accepted widths and **refuses** the rest instead of returning
/// zero: a value of the wrong kind is a corrupt save, not a zero. The difference
/// is stated in `RAPPORT.md`.
pub fn integer_of(tag: &Tag) -> Option<i32> {
    match tag {
        Tag::Byte(value) => Some(i32::from(*value)),
        Tag::Short(value) => Some(i32::from(*value)),
        Tag::Int(value) => Some(*value),
        Tag::Long(value) => i32::try_from(*value).ok(),
        _ => None,
    }
}

/// Read `key` as a type name. An absent key and a key of another kind are the
/// same answer here, because both are "this compound does not name a type" —
/// the caller that needs to tell them apart reads the tag itself.
pub fn type_name_in(data: &Compound, key: &str) -> Option<TypeName> {
    match data.get(&key.into()) {
        Some(Tag::String(name)) => TypeName::new(&name.to_string_lossy()).ok(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_keeps_its_bytes_and_refuses_the_empty_one() {
        let name = TypeName::new("java.lang.Integer").expect("a class name");
        assert_eq!(name.as_str(), "java.lang.Integer");
        assert_eq!(TypeName::new("").unwrap_err(), Refusal::EmptyTypeName);
        assert_eq!(TypeName::new("   ").unwrap_err(), Refusal::EmptyTypeName);
    }

    #[test]
    fn the_legacy_fragment_is_rewritten_everywhere_not_just_at_the_package() {
        // `String.replace` is global, so a class *named* coremod is caught too.
        // Java has the same behaviour (`TypeTokenFactory.java:56`).
        let name = TypeName::new("com.minecolonies.coremod.util.Foo").expect("a class name");
        assert_eq!(name.migrated().as_str(), "com.minecolonies.core.util.Foo");
        let odd = TypeName::new("x.coremod.coremod.y").expect("a class name");
        assert_eq!(odd.migrated().as_str(), "x.core.core.y");
        // A name already modern is left alone.
        let modern = TypeName::new("com.minecolonies.core.util.Foo").expect("a class name");
        assert_eq!(modern.migrated(), modern);
    }

    #[test]
    fn a_value_is_a_type_name_only_when_it_is_a_string() {
        assert_eq!(
            TypeName::of_value(&Tag::String("java.lang.Integer".into())).map(|n| n.as_str().to_owned()),
            Some("java.lang.Integer".to_owned())
        );
        assert_eq!(TypeName::of_value(&Tag::Int(3)), None);
        assert_eq!(TypeName::of_value(&Tag::End), None);
    }

    #[test]
    fn an_empty_universe_makes_every_name_its_own_only_supertype() {
        let universe = Hierarchy::new();
        let name = TypeName::new("java.lang.Integer").expect("a class name");
        assert_eq!(universe.supertypes(&name), vec![name.clone()]);
        assert!(!universe.knows(&name));
    }

    #[test]
    fn a_supertype_walk_climbs_the_whole_chain_in_declaration_order() {
        let universe = Hierarchy::with([
            ("Stack", "IRequestable"),
            ("IRequestable", "IObject"),
            ("Delivery", "IRequestable"),
        ]);
        let walk = universe.supertypes(&TypeName::new("Stack").expect("a class name"));
        let names: Vec<&str> = walk.iter().map(|name| name.as_str()).collect();
        // Self first, then the parent declared first for that child.
        assert_eq!(names, vec!["Stack", "IRequestable", "IObject"]);
        assert!(universe.knows(&TypeName::new("IRequestable").expect("a class name")));
        assert!(!universe.knows(&TypeName::new("Food").expect("a class name")));
    }

    #[test]
    fn a_cycle_in_the_table_terminates_instead_of_overflowing() {
        // Java cannot build this through `Class`, but a hand-written table can,
        // and a stack overflow in a save loader is not an acceptable answer.
        let universe = Hierarchy::with([("A", "B"), ("B", "A")]);
        let walk = universe.supertypes(&TypeName::new("A").expect("a class name"));
        assert_eq!(walk.len(), 2);
    }

    #[test]
    fn a_self_edge_is_dropped_and_a_repeated_edge_kept_once() {
        let universe = Hierarchy::with([("A", "A"), ("A", "B"), ("A", "B")]);
        assert_eq!(universe.edges(), &[("A".to_owned(), "B".to_owned())]);
        let walk = universe.supertypes(&TypeName::new("B").expect("a class name"));
        assert_eq!(walk.len(), 1);
    }

    #[test]
    fn every_integer_width_a_save_can_hold_is_read_as_an_integer() {
        assert_eq!(integer_of(&Tag::Byte(-3)), Some(-3));
        assert_eq!(integer_of(&Tag::Short(4)), Some(4));
        assert_eq!(integer_of(&Tag::Int(5)), Some(5));
        assert_eq!(integer_of(&Tag::Long(6)), Some(6));
        // Out of `int` range is a refusal, not a truncation.
        assert_eq!(integer_of(&Tag::Long(i64::from(i32::MAX) + 1)), None);
        // Not a number at all.
        assert_eq!(integer_of(&Tag::String("12".into())), None);
        assert_eq!(integer_of(&Tag::Float(0)), None);
    }

    #[test]
    fn a_compound_names_its_type_or_says_nothing() {
        let named = Tag::compound([(VALUE, Tag::String("java.lang.Integer".into()))]);
        let Tag::Compound(named) = named else {
            panic!("a compound");
        };
        assert_eq!(
            type_name_in(&named, VALUE).map(|name| name.as_str().to_owned()),
            Some("java.lang.Integer".to_owned())
        );
        let empty = Tag::compound([(VALUE, Tag::Int(1))]);
        let Tag::Compound(empty) = empty else {
            panic!("a compound");
        };
        assert_eq!(type_name_in(&empty, VALUE), None);
        assert_eq!(type_name_in(&empty, "absent"), None);
    }
}
