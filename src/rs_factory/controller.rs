//! The controller: which factory answers for which type, and what it refuses.
//!
//! Java's `StandardFactoryController` (`StandardFactoryController.java:25-370`)
//! holds **four maps and a list**: factories by input type (`:43`), by output type
//! (`:48`), by *supertype* of the output (`:54`), by serialization id (`:71`), and
//! a Guava cache for the input+output pair (`:60`). Plus the override handlers
//! (`:66`).
//!
//! **The port holds one `Vec` and scans it.** Fifty-nine factories are registered
//! in Java (`StandardFactoryControllerInitializer.java:37-96`); a linear scan of
//! fifty-nine entries is not the cost that map lookup was buying, and it removes
//! something the Java version cannot offer: a stable answer. `HashSet` iteration
//! (`:168`, `:208`, `:211`) means Java returns *an arbitrary* factory when two
//! share a type, so the same save can resolve differently between two runs of the
//! same build. [`Controller::register`] refuses that ambiguity instead, and every
//! lookup returns the first registered match, in registration order.
//!
//! **The four questions, and their asymmetry.** Java's lookups are not
//! symmetrical and the port keeps that:
//!
//! | Call | Walks | Java |
//! | --- | --- | --- |
//! | input → factory | the **requested name's** supertypes | `:160-170` |
//! | output → factory | the **factories' outputs'** supertypes | `:200-211`, `:242-257` |
//! | input+output → factory | both, joined on the input's supertypes | `:122-145` |
//! | id → factory | nothing | `:215-218` |
//!
//! The input side matches a factory whose declared input *is* `name` or one of
//! `name`'s parents — a request for `Delivery` finds a factory declared for
//! `IRequestable`. The output side is the mirror: a request for a *parent* type
//! finds a factory declared for a child, which is how "give me any `IRequest`"
//! finds the factory that builds an `ItemStackRequest`.
//!
//! **Three Java behaviours the port does not copy**, each argued in `RAPPORT.md`:
//!
//! 1. `getFactoryForIO` reads the **output** override handler from `inputClass`
//!    (`:115`) — a copy-paste slip, so a type override silently applies twice to
//!    the input and never to the output. [`Controller::factory_for_io`] applies
//!    each handler to its own side.
//! 2. `getFactoryForSerializationId` returns **`null`** for an unknown id
//!    (`:217`) while its interface promises an exception
//!    (`IFactoryController.java:133-137`), and the caller that wraps it
//!    (`:103-117`) only catches exceptions — so an unknown id reaches
//!    `factory.deserialize` as a null dereference.
//!    [`Controller::factory_for_serialization_id`] returns
//!    [`Refusal::NoFactoryForSerializationId`].
//! 3. both `deserialize` overloads swallow every error and return **`null`**
//!    (`:310`, `:344`). The port refuses: a caller that gets a value back knows
//!    the save was read, not truncated.
//!
//! **What is not here.** The network pair (`:315-346`, `FriendlyByteBuf`) has no
//! counterpart in `mod_api` — `MANQUANT.md` §1. The stub-by-name overloads
//! (`IFactoryController.java:28-44`, `:77-93`) become
//! [`Controller::factory_for_input`] on a [`TypeName`] directly: `Class.forName`
//! is the thing that cannot exist, and naming the type is all it did.

use mod_api::{Compound, Tag};

use super::key::{self, Hierarchy, TypeName};
use super::{Factory, Override, Refusal};

/// The factory register: what Java keeps in five collections, in one list.
#[derive(Default)]
pub struct Controller {
    universe: Hierarchy,
    factories: Vec<Box<dyn Factory>>,
    overrides: Vec<Box<dyn Override>>,
}

impl Controller {
    /// A controller that knows the types in `universe` and holds no factory.
    pub fn new(universe: Hierarchy) -> Self {
        Self {
            universe,
            factories: Vec::new(),
            overrides: Vec::new(),
        }
    }

    /// The class table this controller walks. Java reads a static reflection
    /// cache instead (`ReflectionUtils.java:36-55`).
    pub fn universe(&self) -> &Hierarchy {
        &self.universe
    }

    /// How many factories are registered.
    pub fn len(&self) -> usize {
        self.factories.len()
    }

    /// Whether no factory is registered. A controller in that state refuses
    /// every lookup by name; it is the state `StandardFactoryControllerInitializer`
    /// exists to leave (`StandardFactoryControllerInitializer.java:35`).
    pub fn is_empty(&self) -> bool {
        self.factories.is_empty()
    }

    /// The registered factories, in registration order, as `(name, id)`.
    pub fn ledger(&self) -> Vec<(&'static str, i16)> {
        self.factories
            .iter()
            .map(|factory| (factory.name(), factory.serialization_id()))
            .collect()
    }

    /// The names of the registered override handlers, in registration order.
    pub fn override_ledger(&self) -> Vec<&'static str> {
        self.overrides
            .iter()
            .map(|handler| handler.name())
            .collect()
    }

    /// `registerNewFactory` (`StandardFactoryController.java:221-258`).
    ///
    /// **Two refusals, both by name.** Java refuses a duplicate *serialization
    /// id* (`:225-229`) and the very same *instance* twice (`:234-237`). It does
    /// **not** refuse two different instances declared for the same
    /// input+output pair: both land in the `HashSet`, and `iterator().next()`
    /// (`:168`) picks one by hash order. The port refuses that too
    /// ([`Refusal::DuplicateInputOutput`]) so a save cannot resolve differently
    /// between runs.
    ///
    /// **Nothing is half-registered.** Java puts the factory into
    /// `serializationMappings` (`:229`) *before* the duplicate check raises
    /// (`:236`), so a refused registration has already changed the controller.
    /// Here both checks run first and the push is the only mutation.
    pub fn register(&mut self, factory: Box<dyn Factory>) -> Result<(), Refusal> {
        let id = factory.serialization_id();
        if let Some(held) = self
            .factories
            .iter()
            .find(|held| held.serialization_id() == id)
        {
            return Err(Refusal::DuplicateSerializationId {
                id,
                factory: factory.name(),
                held: held.name(),
            });
        }

        if let Some(held) = self.factories.iter().find(|held| {
            held.input() == factory.input() && held.output() == factory.output()
        }) {
            return Err(Refusal::DuplicateInputOutput {
                input: factory.input().as_str().to_owned(),
                output: factory.output().as_str().to_owned(),
                factory: factory.name(),
                held: held.name(),
            });
        }

        self.factories.push(factory);
        Ok(())
    }

    /// `registerNewTypeOverrideHandler` (`StandardFactoryController.java:366-369`).
    ///
    /// Java appends without a word, and since the first match wins
    /// (`:181-191`) a second handler for the same output is dead code that looks
    /// live. The port refuses it by name.
    pub fn register_override(&mut self, handler: Box<dyn Override>) -> Result<(), Refusal> {
        if let Some(held) = self
            .overrides
            .iter()
            .find(|held| held.name() == handler.name())
        {
            return Err(Refusal::DuplicateOverride {
                handler: handler.name(),
                held: held.name(),
            });
        }
        self.overrides.push(handler);
        Ok(())
    }

    /// The type `name` is stored as: the first handler that matches, else itself
    /// (`StandardFactoryController.java:181-191`).
    pub fn canonical(&self, name: &TypeName) -> TypeName {
        for handler in &self.overrides {
            if handler.matches(name, &self.universe) {
                return handler.output();
            }
        }
        name.clone()
    }

    /// The factory for an input type (`StandardFactoryController.java:154-173`):
    /// walk the **requested name's** supertypes, and take the first factory whose
    /// declared input is one of them.
    pub fn factory_for_input(&self, name: &TypeName) -> Result<&dyn Factory, Refusal> {
        let wanted = self.canonical(name);
        for supertype in self.universe.supertypes(&wanted) {
            if let Some(factory) = self
                .factories
                .iter()
                .find(|factory| factory.input() == &supertype)
            {
                return Ok(&**factory);
            }
        }
        Err(Refusal::NoFactoryForInput {
            name: wanted.as_str().to_owned(),
        })
    }

    /// The factory for an output type (`StandardFactoryController.java:194-212`):
    /// an **exact** declaration first, then a factory whose output is a *child*
    /// of the requested type — Java's `secondaryOutputMappings` (`:242-257`).
    pub fn factory_for_output(&self, name: &TypeName) -> Result<&dyn Factory, Refusal> {
        let wanted = self.canonical(name);
        if let Some(factory) = self
            .factories
            .iter()
            .find(|factory| factory.output() == &wanted)
        {
            return Ok(&**factory);
        }
        for factory in &self.factories {
            let produced = self.universe.supertypes(factory.output());
            if produced.iter().any(|supertype| supertype == &wanted) {
                return Ok(&**factory);
            }
        }
        Err(Refusal::NoFactoryForOutput {
            name: wanted.as_str().to_owned(),
        })
    }

    /// The factory for an input+output pair
    /// (`StandardFactoryController.java:111-151`), with the override fixed to
    /// apply to the output side it belongs to (Java's `:115` reads `inputClass`).
    pub fn factory_for_io(
        &self,
        input: &TypeName,
        output: &TypeName,
    ) -> Result<&dyn Factory, Refusal> {
        let wanted_input = self.canonical(input);
        let wanted_output = self.canonical(output);
        for supertype in self.universe.supertypes(&wanted_input) {
            for factory in &self.factories {
                if factory.input() != &supertype {
                    continue;
                }
                let produced = self.universe.supertypes(factory.output());
                if produced.iter().any(|known| known == &wanted_output) {
                    return Ok(&**factory);
                }
            }
        }
        Err(Refusal::NoFactoryForIo {
            input: wanted_input.as_str().to_owned(),
            output: wanted_output.as_str().to_owned(),
        })
    }

    /// The factory for a serialization id
    /// (`StandardFactoryController.java:215-218`). Java answers `null`; see the
    /// module doc.
    pub fn factory_for_serialization_id(&self, id: i16) -> Result<&dyn Factory, Refusal> {
        self.factories
            .iter()
            .find(|factory| factory.serialization_id() == id)
            .map(|factory| &**factory)
            .ok_or(Refusal::NoFactoryForSerializationId { id })
    }

    /// One value, wrapped in the controller's envelope
    /// (`StandardFactoryController.java:262-271`): `NType` is the factory's
    /// short id, `Data` its payload.
    ///
    /// **The type is passed in, not read off the value.** Java writes
    /// `TypeToken.of(object.getClass())` (`:266`) — `getClass()` has no
    /// counterpart in Rust, so the caller that owns the value names its type.
    /// The envelope itself is unchanged, which is why `building_settings_api`
    /// can keep decoding `NType`/`Data` by hand (`module.rs:319`) until it is
    /// rewired to this call.
    pub fn write(&self, type_name: &TypeName, value: &Tag) -> Result<Compound, Refusal> {
        let factory = self.factory_for_output(type_name)?;
        let data = factory.write(self, value)?;
        let mut envelope = Compound::new();
        envelope.insert(key::NEW_TYPE.into(), Tag::Short(factory.serialization_id()));
        envelope.insert(key::DATA.into(), Tag::Compound(data));
        Ok(envelope)
    }

    /// One value out of an envelope (`StandardFactoryController.java:274-312`).
    ///
    /// Reads `NType` first and falls back to the legacy `Type` name, rewriting
    /// the old `coremod` package on the way (`:289-291`) — that is what keeps a
    /// save written before the rename readable.
    pub fn read(&self, envelope: &Compound) -> Result<Tag, Refusal> {
        let factory = match envelope.get(&key::NEW_TYPE.into()) {
            Some(Tag::Short(id)) => self.factory_for_serialization_id(*id)?,
            Some(_) => return Err(Refusal::TypeNotAShort { key: key::NEW_TYPE }),
            None => {
                let name = key::type_name_in(envelope, key::TYPE)
                    .ok_or(Refusal::NoTypeInCompound)?
                    .migrated();
                self.factory_for_output(&name)?
            }
        };

        let data = match envelope.get(&key::DATA.into()) {
            Some(Tag::Compound(data)) => data,
            Some(_) => return Err(Refusal::NotACompound { key: key::DATA }),
            None => return Err(Refusal::NoDataInCompound),
        };

        factory.read(self, data)
    }

    /// A list of values, as `serializeList` does
    /// (`IFactoryController.java:165-173`).
    ///
    /// Java's version takes a `Collection<Output>` and asks `getClass()` of each
    /// element (`:170`). The port cannot, so the caller pairs every value with
    /// its type — the same widening as [`Self::write`], in a loop.
    pub fn write_list(
        &self,
        items: &[(&TypeName, Tag)],
    ) -> Result<Tag, Refusal> {
        let mut list = Vec::with_capacity(items.len());
        for (type_name, value) in items {
            list.push(Tag::Compound(self.write(type_name, value)?));
        }
        Ok(Tag::List(list))
    }

    /// A list of values, as `deserializeList` does
    /// (`IFactoryController.java:191-199`). Each element is its own envelope, so
    /// this needs nothing the caller must not already have given.
    pub fn read_list(&self, list: &[Tag]) -> Result<Vec<Tag>, Refusal> {
        let mut values = Vec::with_capacity(list.len());
        for item in list {
            let Tag::Compound(envelope) = item else {
                return Err(Refusal::NotACompound { key: key::LIST });
            };
            values.push(self.read(envelope)?);
        }
        Ok(values)
    }

    /// A new value of `output`, built from `input` whose **type the caller
    /// names** (`StandardFactoryController.java:349-356`).
    ///
    /// Java takes the input type from `input.getClass()` (`:352`). Rust has no
    /// such call, so this is the one signature the port had to widen — the
    /// alternative, a `Tag` that remembers its type name, is a field the save
    /// format does not have.
    pub fn new_instance(
        &self,
        input_type: &TypeName,
        output: &TypeName,
        input: &Tag,
        context: &[Tag],
    ) -> Result<Tag, Refusal> {
        let factory = self.factory_for_io(input_type, output)?;
        factory.new_instance(self, Some(input), context)
    }

    /// A new value of `output` with **no input**
    /// (`StandardFactoryController.java:359-363`), which is Java's
    /// `FactoryVoidInput.INSTANCE` path.
    pub fn new_instance_of(&self, output: &TypeName) -> Result<Tag, Refusal> {
        let void = TypeName::new(key::FACTORY_VOID_INPUT)?;
        let factory = self.factory_for_io(&void, output)?;
        factory.new_instance(self, None, &[])
    }

    /// Forget every factory and every handler.
    ///
    /// Java calls this `reset` and says it is for tests (`:92-97`) — but it
    /// clears three maps and leaves `serializationMappings` (`:71`) and the
    /// handler list (`:66`) filled, so the next registration of an id it already
    /// holds throws "Cannot register two factories with the same serialization
    /// id!" from a supposedly empty controller. The port's clear empties
    /// everything, because a clear that leaves state is a trap.
    pub fn clear(&mut self) {
        self.factories.clear();
        self.overrides.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rs_factory::{
        FactoryVoidInput, IntegerFactory, TypeNameFactory, TypeTokenSubTypeOverrideHandler,
    };

    /// A small factory with nothing but the fields the register checks read —
    /// the shape `StandardFactoryControllerInitializer` needs 59 of.
    struct Stub {
        name: &'static str,
        input: TypeName,
        output: TypeName,
        id: i16,
    }

    impl Stub {
        fn new(name: &'static str, input: &str, output: &str, id: i16) -> Self {
            Self {
                name,
                input: TypeName::new(input).expect("a name"),
                output: TypeName::new(output).expect("a name"),
                id,
            }
        }
    }

    impl Factory for Stub {
        fn name(&self) -> &'static str {
            self.name
        }
        fn input(&self) -> &TypeName {
            &self.input
        }
        fn output(&self) -> &TypeName {
            &self.output
        }
        fn serialization_id(&self) -> i16 {
            self.id
        }
        fn new_instance(
            &self,
            _controller: &Controller,
            _input: Option<&Tag>,
            _context: &[Tag],
        ) -> Result<Tag, Refusal> {
            Ok(Tag::String(self.name.into()))
        }
        fn write(&self, _controller: &Controller, value: &Tag) -> Result<Compound, Refusal> {
            let mut data = Compound::new();
            data.insert(key::VALUE.into(), value.clone());
            Ok(data)
        }
        fn read(&self, _controller: &Controller, _data: &Compound) -> Result<Tag, Refusal> {
            Ok(Tag::String(self.name.into()))
        }
    }

    fn empty() -> Controller {
        Controller::new(Hierarchy::new())
    }

    #[test]
    fn a_fresh_controller_holds_nothing_and_refuses_every_lookup() {
        let controller = empty();
        assert!(controller.is_empty());
        assert_eq!(controller.len(), 0);
        let name = TypeName::new("java.lang.Integer").expect("a name");
        assert_eq!(
            controller.factory_for_output(&name).err(),
            Some(Refusal::NoFactoryForOutput {
                name: "java.lang.Integer".to_owned()
            })
        );
        assert_eq!(
            controller.factory_for_input(&name).err(),
            Some(Refusal::NoFactoryForInput {
                name: "java.lang.Integer".to_owned()
            })
        );
        assert_eq!(
            controller.factory_for_serialization_id(30).err(),
            Some(Refusal::NoFactoryForSerializationId { id: 30 })
        );
    }

    #[test]
    fn the_two_standard_factories_register_and_are_found_both_ways() {
        let mut controller = empty();
        controller
            .register(Box::new(IntegerFactory::new()))
            .expect("integer");
        controller
            .register(Box::new(TypeNameFactory::new()))
            .expect("type token");

        assert_eq!(controller.len(), 2);
        assert_eq!(
            controller.ledger(),
            vec![("IntegerFactory", 30), ("TypeTokenFactory", 31)]
        );
        let integer = TypeName::new(key::INTEGER).expect("a name");
        let class = TypeName::new(key::CLASS).expect("a name");
        assert_eq!(
            controller.factory_for_output(&integer).expect("integer").name(),
            "IntegerFactory"
        );
        // The type token factory is declared for `java.lang.Class`, its *input*.
        assert_eq!(
            controller.factory_for_input(&class).expect("class").name(),
            "TypeTokenFactory"
        );
    }

    #[test]
    fn a_second_factory_with_the_same_id_is_refused_by_name() {
        let mut controller = empty();
        controller
            .register(Box::new(IntegerFactory::new()))
            .expect("first");
        let err = controller
            .register(Box::new(Stub::new("OtherFactory", "In", "Out", 30)))
            .expect_err("a duplicate id");
        assert_eq!(
            err,
            Refusal::DuplicateSerializationId {
                id: 30,
                factory: "OtherFactory",
                held: "IntegerFactory"
            }
        );
        // ... and nothing was half-registered (`StandardFactoryController.java:229`).
        assert_eq!(controller.len(), 1);
        assert_eq!(controller.ledger(), vec![("IntegerFactory", 30)]);
    }

    #[test]
    fn the_same_factory_registered_twice_is_refused_by_name() {
        let mut controller = empty();
        let token = TypeName::new(key::TYPE_TOKEN).expect("a name");
        controller
            .register(Box::new(TypeNameFactory::new()))
            .expect("first");
        let err = controller
            .register(Box::new(TypeNameFactory::new()))
            .expect_err("a duplicate");
        // Both checks would fire; the id one runs first, so the name is still named.
        assert_eq!(
            err,
            Refusal::DuplicateSerializationId {
                id: 31,
                factory: "TypeTokenFactory",
                held: "TypeTokenFactory"
            }
        );
        assert_eq!(controller.len(), 1);
        assert_eq!(controller.factory_for_output(&token).expect("one").serialization_id(), 31);
    }

    #[test]
    fn two_factories_for_the_same_io_pair_are_refused_by_name() {
        // Java accepts both (they are different instances) and picks one by hash
        // order. The port refuses, so a save cannot resolve differently twice.
        let mut controller = empty();
        controller
            .register(Box::new(Stub::new("First", "In", "Out", 1)))
            .expect("first");
        let err = controller
            .register(Box::new(Stub::new("Second", "In", "Out", 2)))
            .expect_err("the same pair");
        assert_eq!(
            err,
            Refusal::DuplicateInputOutput {
                input: "In".to_owned(),
                output: "Out".to_owned(),
                factory: "Second",
                held: "First"
            }
        );
        assert_eq!(controller.len(), 1);
    }

    #[test]
    fn the_same_input_or_output_alone_is_allowed() {
        let mut controller = empty();
        controller
            .register(Box::new(Stub::new("A", "In", "OutA", 1)))
            .expect("a");
        controller
            .register(Box::new(Stub::new("B", "In", "OutB", 2)))
            .expect("same input");
        controller
            .register(Box::new(Stub::new("C", "InC", "OutA", 3)))
            .expect("same output");
        assert_eq!(controller.len(), 3);
    }

    #[test]
    fn an_input_lookup_climbs_the_requested_type_s_parents() {
        let universe = Hierarchy::with([("Delivery", "IRequestable")]);
        let mut controller = Controller::new(universe);
        controller
            .register(Box::new(Stub::new("DeliveryFactory", "IRequestable", "Delivery", 1)))
            .expect("registers");
        let delivery = TypeName::new("Delivery").expect("a name");
        assert_eq!(
            controller.factory_for_input(&delivery).expect("found").name(),
            "DeliveryFactory"
        );
    }

    #[test]
    fn an_output_lookup_finds_a_child_of_the_requested_type() {
        let universe = Hierarchy::with([("Delivery", "IRequestable")]);
        let mut controller = Controller::new(universe);
        controller
            .register(Box::new(Stub::new("DeliveryFactory", "In", "Delivery", 1)))
            .expect("registers");
        let parent = TypeName::new("IRequestable").expect("a name");
        assert_eq!(
            controller.factory_for_output(&parent).expect("found").name(),
            "DeliveryFactory"
        );
        // The child itself is an exact hit, and still resolves.
        let child = TypeName::new("Delivery").expect("a name");
        assert_eq!(
            controller.factory_for_output(&child).expect("found").name(),
            "DeliveryFactory"
        );
    }

    #[test]
    fn an_exact_output_declaration_wins_over_a_factory_for_a_child() {
        let universe = Hierarchy::with([("ChildOfRequest", "IRequest")]);
        let mut controller = Controller::new(universe);
        controller
            .register(Box::new(Stub::new("Broad", "In", "ChildOfRequest", 1)))
            .expect("broad");
        controller
            .register(Box::new(Stub::new("Exact", "In", "IRequest", 2)))
            .expect("exact");
        // Registration order would favour `Broad`; Java's exact map (`:200-211`)
        // does not. The port follows Java.
        let name = TypeName::new("IRequest").expect("a name");
        assert_eq!(
            controller.factory_for_output(&name).expect("found").name(),
            "Exact"
        );
    }

    #[test]
    fn the_same_output_asked_with_a_parent_and_a_child_picks_per_java() {
        let universe = Hierarchy::with([("GrandChild", "Child"), ("Child", "Root")]);
        let mut controller = Controller::new(universe);
        controller
            .register(Box::new(Stub::new("ChildFactory", "In", "Child", 1)))
            .expect("child");
        // Asking for a *parent* finds the factory that produces a child
        // (`secondaryOutputMappings`, `:242-257`).
        let root = TypeName::new("Root").expect("a name");
        assert_eq!(
            controller.factory_for_output(&root).expect("found").name(),
            "ChildFactory"
        );
        // Asking for a *child* finds nothing: nothing produces `GrandChild`, and
        // `Child` is its parent, not its child. The walk goes up, never down.
        let grand = TypeName::new("GrandChild").expect("a name");
        assert_eq!(
            controller.factory_for_output(&grand).err(),
            Some(Refusal::NoFactoryForOutput {
                name: "GrandChild".to_owned()
            })
        );
    }

    #[test]
    fn an_io_lookup_needs_both_sides_to_agree() {
        let universe = Hierarchy::with([("Delivery", "IRequestable")]);
        let mut controller = Controller::new(universe);
        controller
            .register(Box::new(Stub::new("DeliveryFactory", "IRequestable", "Delivery", 1)))
            .expect("registers");
        let input = TypeName::new("Delivery").expect("a name");
        let output = TypeName::new("Delivery").expect("a name");
        assert_eq!(
            controller.factory_for_io(&input, &output).expect("found").name(),
            "DeliveryFactory"
        );
        // Right input, output nobody produces.
        let other = TypeName::new("Food").expect("a name");
        assert_eq!(
            controller.factory_for_io(&input, &other).err(),
            Some(Refusal::NoFactoryForIo {
                input: "Delivery".to_owned(),
                output: "Food".to_owned()
            })
        );
        // Right output, input nobody declares.
        let stray = TypeName::new("NobodyDeclaresMe").expect("a name");
        assert_eq!(
            controller.factory_for_io(&stray, &output).err(),
            Some(Refusal::NoFactoryForIo {
                input: "NobodyDeclaresMe".to_owned(),
                output: "Delivery".to_owned()
            })
        );
    }

    #[test]
    fn a_value_round_trips_through_the_controller_envelope() {
        let mut controller = empty();
        controller
            .register(Box::new(IntegerFactory::new()))
            .expect("integer");
        let integer = TypeName::new(key::INTEGER).expect("a name");

        let envelope = controller.write(&integer, &Tag::Int(42)).expect("written");
        // The two keys are Java's (`StandardFactoryController.java:267-268`).
        assert_eq!(envelope.get(&key::NEW_TYPE.into()), Some(&Tag::Short(30)));
        assert!(matches!(envelope.get(&key::DATA.into()), Some(Tag::Compound(_))));
        assert_eq!(controller.read(&envelope).expect("read"), Tag::Int(42));
    }

    #[test]
    fn an_old_envelope_with_a_type_name_still_reads_and_gets_migrated() {
        let mut controller = empty();
        controller
            .register(Box::new(TypeNameFactory::new()))
            .expect("token");
        // No `NType`: the legacy `Type` name is used (`:289-301`).
        let Tag::Compound(envelope) = Tag::compound([
            (key::TYPE, Tag::String(key::TYPE_TOKEN.into())),
            (
                key::DATA,
                Tag::compound([(key::VALUE, Tag::String("com.minecolonies.coremod.Thing".into()))]),
            ),
        ]) else {
            panic!("a compound");
        };
        assert_eq!(
            controller.read(&envelope).expect("read"),
            Tag::String("com.minecolonies.core.Thing".into())
        );
    }

    #[test]
    fn an_envelope_without_a_type_is_refused() {
        let mut controller = empty();
        controller
            .register(Box::new(IntegerFactory::new()))
            .expect("integer");
        let Tag::Compound(no_type) =
            Tag::compound([(key::DATA, Tag::compound(std::iter::empty::<(&str, Tag)>()))])
        else {
            panic!("a compound");
        };
        assert_eq!(controller.read(&no_type), Err(Refusal::NoTypeInCompound));

        let Tag::Compound(bad_type) = Tag::compound([
            (key::NEW_TYPE, Tag::String("30".into())),
            (key::DATA, Tag::compound(std::iter::empty::<(&str, Tag)>())),
        ]) else {
            panic!("a compound");
        };
        assert_eq!(
            controller.read(&bad_type),
            Err(Refusal::TypeNotAShort { key: key::NEW_TYPE })
        );
    }

    #[test]
    fn an_envelope_with_an_unknown_id_is_refused_not_dereferenced() {
        let mut controller = empty();
        controller
            .register(Box::new(IntegerFactory::new()))
            .expect("integer");
        let Tag::Compound(envelope) = Tag::compound([
            (key::NEW_TYPE, Tag::Short(99)),
            (key::DATA, Tag::compound(std::iter::empty::<(&str, Tag)>())),
        ]) else {
            panic!("a compound");
        };
        assert_eq!(
            controller.read(&envelope),
            Err(Refusal::NoFactoryForSerializationId { id: 99 })
        );
    }

    #[test]
    fn an_envelope_with_no_data_or_wrong_data_is_refused() {
        let mut controller = empty();
        controller
            .register(Box::new(IntegerFactory::new()))
            .expect("integer");
        let Tag::Compound(no_data) = Tag::compound([(key::NEW_TYPE, Tag::Short(30))]) else {
            panic!("a compound");
        };
        assert_eq!(controller.read(&no_data), Err(Refusal::NoDataInCompound));

        let Tag::Compound(wrong) =
            Tag::compound([(key::NEW_TYPE, Tag::Short(30)), (key::DATA, Tag::Int(1))])
        else {
            panic!("a compound");
        };
        assert_eq!(
            controller.read(&wrong),
            Err(Refusal::NotACompound { key: key::DATA })
        );
    }

    #[test]
    fn a_corrupt_payload_reaches_the_caller_instead_of_becoming_null() {
        // Java logs and returns `null` (`:310`); the port returns the factory's
        // own refusal.
        let mut controller = empty();
        controller
            .register(Box::new(IntegerFactory::new()))
            .expect("integer");
        let Tag::Compound(envelope) = Tag::compound([
            (key::NEW_TYPE, Tag::Short(30)),
            (key::DATA, Tag::compound(std::iter::empty::<(&str, Tag)>())),
        ]) else {
            panic!("a compound");
        };
        assert_eq!(
            controller.read(&envelope),
            Err(Refusal::MissingValue {
                factory: "IntegerFactory"
            })
        );
    }

    #[test]
    fn a_new_instance_of_an_integer_needs_no_input_at_all() {
        let mut controller = empty();
        controller
            .register(Box::new(IntegerFactory::new()))
            .expect("integer");
        let integer = TypeName::new(key::INTEGER).expect("a name");
        // The `FactoryVoidInput` path (`:359-363`).
        assert_eq!(controller.new_instance_of(&integer).expect("zero"), Tag::Int(0));
        assert_eq!(
            controller.new_instance_of(&TypeName::new(key::CLASS).expect("a name")).err(),
            Some(Refusal::NoFactoryForIo {
                input: key::FACTORY_VOID_INPUT.to_owned(),
                output: key::CLASS.to_owned()
            })
        );
    }

    #[test]
    fn a_new_instance_with_an_input_the_caller_names() {
        let mut controller = empty();
        controller
            .register(Box::new(TypeNameFactory::new()))
            .expect("token");
        let class = TypeName::new(key::CLASS).expect("a name");
        let token = TypeName::new(key::TYPE_TOKEN).expect("a name");
        assert_eq!(
            controller
                .new_instance(&class, &token, &Tag::String("java.lang.String".into()), &[])
                .expect("built"),
            Tag::String("java.lang.String".into())
        );
    }

    #[test]
    fn an_override_rewrites_the_type_a_value_is_stored_as() {
        let universe = Hierarchy::with([("com.example.MyToken", key::TYPE_TOKEN)]);
        let mut controller = Controller::new(universe);
        controller
            .register_override(Box::new(TypeTokenSubTypeOverrideHandler::new()))
            .expect("handler");
        assert_eq!(
            controller.override_ledger(),
            vec!["TypeTokenFactory.TypeTokenSubTypeOverrideHandler"]
        );

        let mine = TypeName::new("com.example.MyToken").expect("a name");
        assert_eq!(controller.canonical(&mine).as_str(), key::TYPE_TOKEN);
        // A type the handler does not match is itself.
        let other = TypeName::new("java.lang.Integer").expect("a name");
        assert_eq!(controller.canonical(&other), other);
    }

    #[test]
    fn an_override_makes_a_subclass_token_find_the_plain_token_factory() {
        // Without the handler, the subclass type has no factory: the exact hit
        // fails and the universes do not join. With it, it is stored as a plain
        // `TypeToken` — the whole point of the handler.
        let universe = Hierarchy::with([("com.example.MyToken", key::TYPE_TOKEN)]);
        let mut controller = Controller::new(universe);
        controller
            .register(Box::new(TypeNameFactory::new()))
            .expect("token");
        let mine = TypeName::new("com.example.MyToken").expect("a name");
        controller
            .register_override(Box::new(TypeTokenSubTypeOverrideHandler::new()))
            .expect("handler");
        assert_eq!(
            controller.factory_for_output(&mine).expect("found").name(),
            "TypeTokenFactory"
        );
    }

    #[test]
    fn the_same_override_twice_is_refused_by_name() {
        let mut controller = empty();
        controller
            .register_override(Box::new(TypeTokenSubTypeOverrideHandler::new()))
            .expect("once");
        assert_eq!(
            controller
                .register_override(Box::new(TypeTokenSubTypeOverrideHandler::new()))
                .expect_err("twice"),
            Refusal::DuplicateOverride {
                handler: "TypeTokenFactory.TypeTokenSubTypeOverrideHandler",
                held: "TypeTokenFactory.TypeTokenSubTypeOverrideHandler"
            }
        );
        assert_eq!(controller.override_ledger().len(), 1);
    }

    #[test]
    fn clearing_forgets_the_ids_too_not_only_the_maps() {
        // Java's `reset` (`:92-97`) forgets three maps and keeps
        // `serializationMappings`, so re-registering after it throws. The port's
        // clear leaves nothing behind.
        let mut controller = empty();
        controller
            .register(Box::new(IntegerFactory::new()))
            .expect("integer");
        controller
            .register_override(Box::new(TypeTokenSubTypeOverrideHandler::new()))
            .expect("handler");
        controller.clear();
        assert!(controller.is_empty());
        assert!(controller.override_ledger().is_empty());
        controller
            .register(Box::new(IntegerFactory::new()))
            .expect("registers again");
        assert_eq!(controller.len(), 1);
    }

    #[test]
    fn a_list_of_values_round_trips_through_the_controller() {
        // `serializeList` / `deserializeList` (`IFactoryController.java:165-199`).
        let mut controller = empty();
        controller
            .register(Box::new(IntegerFactory::new()))
            .expect("integer");
        let integer = TypeName::new(key::INTEGER).expect("a name");
        let written = controller
            .write_list(&[(&integer, Tag::Int(1)), (&integer, Tag::Int(2))])
            .expect("written");
        let Tag::List(items) = written else {
            panic!("a list");
        };
        assert_eq!(items.len(), 2);
        assert_eq!(
            controller.read_list(&items).expect("read"),
            vec![Tag::Int(1), Tag::Int(2)]
        );
    }

    #[test]
    fn a_list_holding_something_that_is_not_an_envelope_is_refused() {
        let mut controller = empty();
        controller
            .register(Box::new(IntegerFactory::new()))
            .expect("integer");
        assert_eq!(
            controller.read_list(&[Tag::Int(1)]),
            Err(Refusal::NotACompound { key: key::LIST })
        );
    }

    #[test]
    fn the_void_input_type_has_a_name_the_controller_can_be_asked_about() {
        // `FactoryVoidInput` carries no data; the type it names is still real.
        let void = FactoryVoidInput;
        let _ = void;
        let name = TypeName::new(key::FACTORY_VOID_INPUT).expect("a name");
        assert_eq!(
            name.as_str(),
            "com.minecolonies.api.colony.requestsystem.factory.FactoryVoidInput"
        );
    }
}
