//! The object factory of the request system: which factory builds which type,
//! what it writes, and what it refuses by name.
//!
//! Java reference: `api/colony/requestsystem/factory/` — **4 files, 381 lines** —
//! `api/colony/requestsystem/factory/standard/` — **2 files, 177 lines** — and
//! `core/colony/requestsystem/init/` — **2 files, 132 lines** — and, for the
//! three token factories this module also installs, the four files of
//! `api/colony/requestsystem/token/` it ports — **189 lines** — and, for the
//! two storage factories, `core/colony/crafting/ItemStorageFactory.java`
//! (**111 lines**) and `ImmutableItemStorageFactory.java` (**79 lines**),
//! whose compound reading already lives in `crate::crafting_api::factory`.
//! Measured on the tree this slice was cut from, not counted from the brief:
//!
//! | Java file | Lines | Here |
//! | --- | --- | --- |
//! | `factory/IFactory.java` | 91 | [`Factory`], `factory.rs` |
//! | `factory/IFactoryController.java` | 254 | [`Controller`], `controller.rs` |
//! | `factory/ITypeOverrideHandler.java` | 21 | [`Override`], `factory.rs` |
//! | `factory/FactoryVoidInput.java` | 15 | [`FactoryVoidInput`], `factory.rs` |
//! | `factory/standard/IntegerFactory.java` | 73 | [`IntegerFactory`] |
//! | `factory/standard/TypeTokenFactory.java` | 104 | [`TypeNameFactory`], [`TypeTokenSubTypeOverrideHandler`] |
//! | `init/StandardFactoryControllerInitializer.java` | 100 | [`DECLARED`], [`install_in_scope`] |
//! | `init/RequestSystemInitializer.java` | 32 | [`Requestables`], [`STANDARD`] |
//! | `token/StandardTokenFactory.java` | 41 | [`StandardTokenFactory`] |
//! | `token/InitializedTokenFactory.java` | 33 | [`InitializedTokenFactory`] |
//! | `token/RandomSeededTokenFactory.java` | 33 | [`RandomSeededTokenFactory`] |
//! | `token/AbstractTokenFactory.java` | 82 | the `{Id_MSB, Id_LSB}` serialization the three share |
//! | `crafting/ItemStorageFactory.java` | 111 | [`ItemStorageFactory`] |
//! | `crafting/ImmutableItemStorageFactory.java` | 79 | [`ImmutableItemStorageFactory`] |
//! | **14 files** | **1069** | **14 entries** |
//!
//! **The brief said three files in `factory/`; there are four.** The 381 lines
//! are right — 91 + 254 + 21 + 15 — but they are spread over `IFactory`,
//! `IFactoryController`, `ITypeOverrideHandler` and `FactoryVoidInput`, and only
//! the first two are named in the brief. Both extra files are ported, because
//! neither is optional: `FactoryVoidInput` is the input type `IntegerFactory`
//! declares (`IntegerFactory.java:25-28`) and `ITypeOverrideHandler` is what
//! `TypeTokenFactory` installs at startup (`TypeTokenFactory.java:64-78`). Every
//! one of the fourteen files has an entry above, so `RAPPORT.md` has no "why this
//! one has none" row to write.
//!
//! **The hard part is the type key.** Java keys every factory by a Guava
//! `TypeToken`, which wraps a `Class<?>` and can be turned back into one with
//! `Class.forName`. A WebAssembly guest has no class loader and no reflection, so
//! [`key::TypeName`] is **the name `Class.getName()` would have returned** — the
//! same string Java already writes to disk (`TypeTokenFactory.java:45`) — and the
//! parent walk `ReflectionUtils.getSuperClasses` gave Java for free becomes
//! [`key::Hierarchy`], a table the caller declares.
//!
//! **Three rules the port keeps, because they are the point.**
//!
//! 1. **A factory registered twice is refused by name.** Java refuses a repeated
//!    serialization id (`StandardFactoryController.java:225-229`) and the same
//!    instance twice (`:234-237`); [`Controller::register`] refuses both *and*
//!    two different factories claiming one input+output pair, which Java accepts
//!    and then resolves by `HashSet` order (`:168`). Each refusal carries the
//!    factory's own name and, where there is one, the name of what it collided
//!    with.
//! 2. **A missing factory is a named refusal, never a panic and never a null.**
//!    Java's `getFactoryForSerializationId` returns `null` (`:217`) though its
//!    interface promises an exception (`IFactoryController.java:133-137`), and
//!    both `deserialize` overloads swallow every error and return `null`
//!    (`:310`, `:344`). The port returns [`Refusal::NoFactoryForSerializationId`]
//!    and passes the factory's own refusal up.
//! 3. **An empty type name names nothing.** `Class.forName("")` threw in Java
//!    (`TypeTokenFactory.java:56-61`); [`TypeName::new`] refuses it with
//!    [`Refusal::EmptyTypeName`].
//!
//! **What is not here, and is not faked.** The two network members of `IFactory`
//! (`IFactory.java:79`, `:90`) have no counterpart: `mod_api` has no
//! `FriendlyByteBuf` and this port has no byte cursor — `MANQUANT.md` §1. The
//! `FriendlyByteBuf` half of the controller is the same gap (`:315-346`). And a
//! deserialized type name is **not** checked against a class that exists, which
//! is the one thing `Class.forName` did that a string cannot — `MANQUANT.md` §2
//! says what would close it.
//!
//! **Raccorded, not duplicated.** `colony_requests/factories/mod.rs` already
//! ports *resolver* factories — the table of which resolver answers which request
//! type — and cites `StandardFactoryController` in passing. That module decides
//! **which** factory is worth building; this one is the register those factories
//! are registered *in*, and holds the seven factories that are not resolvers at
//! all. `building_settings_api` already decodes this module's envelope by hand
//! (`NType`/`Data`, `module.rs:319`): [`Controller::write`] is the canonical
//! writer that module can be rewired to.

mod controller;
mod factory;
mod init;
mod key;

pub use controller::Controller;
pub use factory::{
    Factory, FactoryVoidInput, ImmutableItemStorageFactory, InitializedTokenFactory,
    IntegerFactory, ItemStorageFactory, Override, RandomSeededTokenFactory, StandardTokenFactory,
    TypeNameFactory, TypeTokenSubTypeOverrideHandler,
};
pub use init::{
    DECLARED, OVERRIDE, OWNED, Report, Requestables, STANDARD, VERIFIED_IDS, install_in_scope,
    requestable_named, verified_id,
};
pub use key::{
    CLASS, DATA, FACTORY_VOID_INPUT, Hierarchy, IMMUTABLE_ITEM_STORAGE, IMMUTABLE_ITEM_STORAGE_ID,
    INITIALIZED_TOKEN_ID, INTEGER, INTEGER_FACTORY_ID, ITEM_STORAGE, ITEM_STORAGE_ID, LEGACY, LIST,
    MODERN, NEW_TYPE, RANDOM_SEED_TOKEN_ID, STANDARD_TOKEN, STANDARD_TOKEN_ID, TOKEN_LSB,
    TOKEN_MSB, TYPE, TYPE_TOKEN, TYPE_TOKEN_ID, TypeName, UUID, VALUE,
};

/// Why the factory controller refused an operation, named.
///
/// **A variant is not a `lang` key.** None of these strings is shown to a player:
/// they name a startup failure, a corrupt save or a lookup miss, and the player
/// sees the consequence, not the cause. The `rs.factory.refusal.` prefix keeps
/// them out of the `assets/minecolonies/lang/` namespace by construction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// An empty or blank string was handed over as a type name. Java reached the
    /// same verdict in `Class.forName("")` (`TypeTokenFactory.java:56-61`).
    EmptyTypeName,
    /// A name [`TypeNameFactory::checked`] was asked to accept but its
    /// [`Hierarchy`] does not hold. Java's `ClassNotFoundException`
    /// (`TypeTokenFactory.java:58-61`), which a string cannot raise on its own.
    UnknownTypeName { name: String },
    /// A factory that needs an input was called on the `FactoryVoidInput` path
    /// (`StandardFactoryController.java:359-363`).
    NoInput { factory: &'static str },
    /// A value offered as a type key is not a string — `TypeToken.of` needs a
    /// class, and the port's class is its name (`TypeTokenFactory.java:33-37`).
    NotATypeName { factory: &'static str },
    /// A factory compound without its `Value` key. Java's `getInt` would answer
    /// `0` here (`IntegerFactory.java:53`) and `getString` an empty name
    /// (`TypeTokenFactory.java:56`), so a corrupt save reads as a plausible
    /// value. The port refuses instead — a divergence, stated in `RAPPORT.md`.
    MissingValue { factory: &'static str },
    /// A `Value` that is not a number of any width NBT can hold
    /// (`IntegerFactory.java:44`, `:53`).
    NotAnInteger { factory: &'static str },
    /// A value offered as a token is not the `{Id_MSB, Id_LSB}` pair of longs
    /// `AbstractTokenFactory` writes (`token/AbstractTokenFactory.java:42-43`).
    /// Java's `getLong` answers `0` for a missing or mistyped half
    /// (`:59-60`), so a corrupt save reads as the all-zero token; the port
    /// refuses instead, as it does for [`Self::NotAnInteger`].
    NotAToken { factory: &'static str },
    /// A value, context or compound the two storage factories refused, in
    /// `crafting_api::factory`'s own terms. **Measured necessity, not a
    /// convenience variant:** that refusal set
    /// (`src/crafting_api/factory.rs:85-107`) holds `WrongParameter` for a
    /// *Boolean* entry, `NegativeSize` and a wrapped compound refusal
    /// (missing/mistyped `size`, a flag of the wrong kind, an item name the
    /// engine cannot parse), none of which an existing variant names without
    /// lying — `NotACompound` for a Boolean, `NotAnInteger` for a negative
    /// amount. The cause is kept whole so no reason is lost in translation.
    NotAStorage {
        factory: &'static str,
        cause: crate::crafting_api::factory::Refusal,
    },
    /// A key that should hold a compound holds something else —
    /// `compound.getCompound(...)` answered air in Java
    /// (`StandardFactoryController.java:305`).
    NotACompound { key: &'static str },
    /// The envelope's `NType` is not a short (`StandardFactoryController.java:279`
    /// reads it as one; a wrong kind throws there).
    TypeNotAShort { key: &'static str },
    /// An envelope with neither `NType` nor the legacy `Type`
    /// (`StandardFactoryController.java:277-301`).
    NoTypeInCompound,
    /// An envelope whose `Type`/`NType` is known but whose `Data` is absent
    /// (`StandardFactoryController.java:305`).
    NoDataInCompound,
    /// No factory declares this input type, or one of its parents
    /// (`StandardFactoryController.java:172`, an `IllegalArgumentException`).
    NoFactoryForInput { name: String },
    /// No factory produces this output type or a child of it
    /// (`StandardFactoryController.java:204`).
    NoFactoryForOutput { name: String },
    /// No factory matches the pair (`StandardFactoryController.java:144`).
    NoFactoryForIo { input: String, output: String },
    /// No factory holds this serialization id. **Java returns `null` from
    /// `getFactoryForSerializationId` here** (`:217`) while its interface says
    /// it throws (`IFactoryController.java:133-137`), and the wrapper that calls
    /// it only catches exceptions (`:103-117`) — so an unknown id from an old
    /// save becomes a null dereference. This variant is the fix.
    NoFactoryForSerializationId { id: i16 },
    /// Two factories claim one serialization id (`StandardFactoryController.java:225-229`).
    DuplicateSerializationId {
        id: i16,
        factory: &'static str,
        held: &'static str,
    },
    /// Two factories claim one input+output pair. Java accepts this (they are
    /// different instances, and the check at `:234-237` is identity) and then
    /// answers `iterator().next()` of a `HashSet` (`:168`) — an answer that can
    /// change between two runs of the same build.
    DuplicateInputOutput {
        input: String,
        output: String,
        factory: &'static str,
        held: &'static str,
    },
    /// The same override handler registered twice. Java appends without a word
    /// (`:366-369`) and the first match wins (`:181-191`), so the second is dead
    /// code that reads as live.
    DuplicateOverride {
        handler: &'static str,
        held: &'static str,
    },
    /// A requestable with no request class (`RequestMappingHandler.java:28-31`).
    UnknownRequestable { requestable: String },
    /// A request class no requestable maps to — the `BiMap` inverse misses.
    UnknownRequestType { request: String },
    /// A requestable mapped twice. Java's forward `put` **overwrites in
    /// silence** (`RequestMappingHandler.java:20`), so a second registration
    /// changes what a requestable becomes and nothing reports it.
    DuplicateRequestable {
        requestable: String,
        held: String,
    },
    /// A request class already bound to another requestable — `HashBiMap.put`
    /// throws exactly here, and that rule is kept.
    DuplicateRequestType {
        request: String,
        requestable: String,
        held: String,
    },
}

impl Refusal {
    /// A stable name, namespaced so it can never be mistaken for a player-facing
    /// sentence (those are `lang` keys, and `assets/` owns them).
    pub fn name(&self) -> &'static str {
        match self {
            Self::EmptyTypeName => "rs.factory.refusal.empty_type_name",
            Self::UnknownTypeName { .. } => "rs.factory.refusal.unknown_type_name",
            Self::NoInput { .. } => "rs.factory.refusal.no_input",
            Self::NotATypeName { .. } => "rs.factory.refusal.not_a_type_name",
            Self::MissingValue { .. } => "rs.factory.refusal.missing_value",
            Self::NotAnInteger { .. } => "rs.factory.refusal.not_an_integer",
            Self::NotAToken { .. } => "rs.factory.refusal.not_a_token",
            Self::NotAStorage { .. } => "rs.factory.refusal.not_a_storage",
            Self::NotACompound { .. } => "rs.factory.refusal.not_a_compound",
            Self::TypeNotAShort { .. } => "rs.factory.refusal.type_not_a_short",
            Self::NoTypeInCompound => "rs.factory.refusal.no_type_in_compound",
            Self::NoDataInCompound => "rs.factory.refusal.no_data_in_compound",
            Self::NoFactoryForInput { .. } => "rs.factory.refusal.no_factory_for_input",
            Self::NoFactoryForOutput { .. } => "rs.factory.refusal.no_factory_for_output",
            Self::NoFactoryForIo { .. } => "rs.factory.refusal.no_factory_for_io",
            Self::NoFactoryForSerializationId { .. } => {
                "rs.factory.refusal.no_factory_for_serialization_id"
            }
            Self::DuplicateSerializationId { .. } => {
                "rs.factory.refusal.duplicate_serialization_id"
            }
            Self::DuplicateInputOutput { .. } => "rs.factory.refusal.duplicate_input_output",
            Self::DuplicateOverride { .. } => "rs.factory.refusal.duplicate_override",
            Self::UnknownRequestable { .. } => "rs.factory.refusal.unknown_requestable",
            Self::UnknownRequestType { .. } => "rs.factory.refusal.unknown_request_type",
            Self::DuplicateRequestable { .. } => "rs.factory.refusal.duplicate_requestable",
            Self::DuplicateRequestType { .. } => "rs.factory.refusal.duplicate_request_type",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::Tag;

    fn every_refusal() -> Vec<Refusal> {
        vec![
            Refusal::EmptyTypeName,
            Refusal::UnknownTypeName {
                name: "x.Y".to_owned(),
            },
            Refusal::NoInput {
                factory: "TypeTokenFactory",
            },
            Refusal::NotATypeName {
                factory: "TypeTokenFactory",
            },
            Refusal::MissingValue {
                factory: "IntegerFactory",
            },
            Refusal::NotAnInteger {
                factory: "IntegerFactory",
            },
            Refusal::NotAToken {
                factory: "StandardTokenFactory",
            },
            Refusal::NotAStorage {
                factory: "ItemStorageFactory",
                cause: crate::crafting_api::factory::Refusal::MissingStack,
            },
            Refusal::NotACompound { key: DATA },
            Refusal::TypeNotAShort { key: NEW_TYPE },
            Refusal::NoTypeInCompound,
            Refusal::NoDataInCompound,
            Refusal::NoFactoryForInput {
                name: "x.Y".to_owned(),
            },
            Refusal::NoFactoryForOutput {
                name: "x.Y".to_owned(),
            },
            Refusal::NoFactoryForIo {
                input: "x.Y".to_owned(),
                output: "x.Z".to_owned(),
            },
            Refusal::NoFactoryForSerializationId { id: 99 },
            Refusal::DuplicateSerializationId {
                id: 30,
                factory: "A",
                held: "B",
            },
            Refusal::DuplicateInputOutput {
                input: "I".to_owned(),
                output: "O".to_owned(),
                factory: "A",
                held: "B",
            },
            Refusal::DuplicateOverride {
                handler: "A",
                held: "B",
            },
            Refusal::UnknownRequestable {
                requestable: "x.Y".to_owned(),
            },
            Refusal::UnknownRequestType {
                request: "x.Y".to_owned(),
            },
            Refusal::DuplicateRequestable {
                requestable: "x.Y".to_owned(),
                held: "x.Z".to_owned(),
            },
            Refusal::DuplicateRequestType {
                request: "x.Y".to_owned(),
                requestable: "x.Z".to_owned(),
                held: "x.W".to_owned(),
            },
        ]
    }

    #[test]
    fn every_refusal_has_its_own_namespaced_name() {
        let all = every_refusal();
        for (index, refusal) in all.iter().enumerate() {
            let name = refusal.name();
            assert!(
                name.starts_with("rs.factory.refusal."),
                "{name} is not namespaced"
            );
            assert!(
                !all[..index].iter().any(|other| other.name() == name),
                "{name} is used twice"
            );
            assert_eq!(refusal.to_string(), name);
        }
        // 23 variants, 23 distinct names: the count is asserted so a new variant
        // that forgets its arm cannot slip through.
        assert_eq!(all.len(), 23);
    }

    #[test]
    fn the_whole_register_works_end_to_end_from_outside_the_module() {
        // One test through the public surface only: install, write, read, build.
        let mut controller = Controller::new(Hierarchy::new());
        let report = install_in_scope(&mut controller).expect("installs");
        assert_eq!(report.registered.len(), 7);

        let integer = TypeName::new(INTEGER).expect("a name");
        let envelope = controller.write(&integer, &Tag::Int(7)).expect("written");
        assert_eq!(controller.read(&envelope).expect("read"), Tag::Int(7));
        assert_eq!(controller.new_instance_of(&integer).expect("zero"), Tag::Int(0));
    }

    #[test]
    fn the_table_hands_a_requestable_a_request_class_through_the_public_surface() {
        let table = Requestables::standard();
        let name = requestable_named("MinimumStack").expect("a name");
        let request = table.request_for(name.as_str()).expect("mapped");
        assert_eq!(
            request,
            "com.minecolonies.core.colony.requestsystem.requests.StandardRequests$MinStackRequest"
        );
        assert_eq!(
            table.requestable_for(request).expect("back"),
            name.as_str()
        );
    }

    #[test]
    fn the_constants_the_factories_announce_are_java_s() {
        assert_eq!(INTEGER_FACTORY_ID, 30);
        assert_eq!(TYPE_TOKEN_ID, 31);
        assert_eq!(IntegerFactory::new().serialization_id(), INTEGER_FACTORY_ID);
        assert_eq!(TypeNameFactory::new().serialization_id(), TYPE_TOKEN_ID);
        assert_eq!(STANDARD_TOKEN_ID, 0);
        assert_eq!(INITIALIZED_TOKEN_ID, 1);
        assert_eq!(RANDOM_SEED_TOKEN_ID, 2);
        assert_eq!(
            StandardTokenFactory::new().serialization_id(),
            STANDARD_TOKEN_ID
        );
        assert_eq!(
            InitializedTokenFactory::new().serialization_id(),
            INITIALIZED_TOKEN_ID
        );
        assert_eq!(
            RandomSeededTokenFactory::new().serialization_id(),
            RANDOM_SEED_TOKEN_ID
        );
        assert_eq!(ITEM_STORAGE_ID, 27);
        assert_eq!(IMMUTABLE_ITEM_STORAGE_ID, 45);
        assert_eq!(
            ItemStorageFactory::new().serialization_id(),
            ITEM_STORAGE_ID
        );
        assert_eq!(
            ImmutableItemStorageFactory::new().serialization_id(),
            IMMUTABLE_ITEM_STORAGE_ID
        );
    }
}
