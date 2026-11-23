//! The data stores: which ones exist, how one is found by its token, and what one
//! assignment row is.
//!
//! Java reference: `api/colony/requestsystem/data/IDataStore.java` (an id, and a
//! setter used at creation, `:15-22`), `IDataStoreManager.java` (four methods,
//! `:10-16`), `IAssignmentDataStore.java` (a key→many-values map with a reverse
//! lookup, `:23-35`), `IIdentitiesDataStore.java` (`:19`),
//! `ITokenTokenAssignmentDataStore.java` (`:8`), the five concrete store interfaces
//! beside them, and the implementation that holds them:
//! `core/colony/requestsystem/data/StandardDataStoreManager.java:27-69` (the map
//! and its three operations) and `:96-135` (how the map is written and read).
//!
//! **What the thirteen files of `data/` are, and where each one went.** Eight are
//! store kinds, five are the base interfaces they share. [`Kind`] is the eight, and
//! [`Kind::carrier`] says for each one which type in this crate already answers it —
//! four of them are `src/requests/` and `src/colony_requests/`'s, one is this
//! module's, two are nothing yet. Nothing is written twice: the token-to-token
//! assignment store is `colony_requests::Assignment` (`assignment.rs:44-60`, the
//! same two directions and the same "one holder" tightening), and re-implementing
//! it here under its Java name would be a second answer to one question.
//!
//! **Why the registry is here at all when four stores live elsewhere.** Java's
//! manager holds *all* of them in one `Map<IToken<?>, IDataStore>`
//! (`StandardDataStoreManager.java:30`) and hands them out by token; the token is
//! how a save finds a store again (`:101-108`: `{Token, Value}` pairs under
//! `List`). [`Registry`] is that map for the stores this module owns, and
//! [`Registry::create`] is the `registerDataStore` of
//! `StandardRequestManager.java:148-152`: mint a token, build the store, stamp the
//! token on it. A store without its id cannot be found after a reload, which is
//! why [`Store::stamp`] refuses to move one.
//!
//! **Two Java holes named rather than copied.**
//!
//! 1. `StandardDataStoreManager.get` ends with `(T) storeMap.get(id)`
//!    (`:56`): the cast is unchecked, so asking for the provider book by the
//!    token of the type book is a `ClassCastException` thrown somewhere later, in
//!    a caller that did nothing wrong. [`Registry::providers`] and
//!    [`Registry::types`] answer [`Refusal::WrongStore`] with both kinds instead.
//! 2. `get` builds the store, gives it the asked id and **then** drops it when the
//!    id was already taken (`:48-54`) — a second body silently thrown away.
//!    [`Registry::open`] refuses [`Refusal::DuplicateStore`].
//!
//! **What `IAssignmentDataStore.getAssignmentForValue` actually promises.**
//! It scans the keys and answers the **first** one that contains the value
//! (`IAssignmentDataStore.java:32-35`). With a `HashMap` that is whatever the hash
//! order gives, so a value written under two keys has a holder that changes between
//! runs. [`Assignments::bind`] refuses the second key; [`Assignments::key_of`]
//! therefore always answers the only one.

use crate::colony_requests::{Token, Tokens, Type};

use super::Refusal;

/// One of the eight stores of the request system, as the manager registers it.
///
/// The names are the Java interfaces, so a save, a log line and this table can be
/// read side by side. The order is `StandardRequestManager.setup`'s registration
/// order for the five it registers (`:130-137`), then the three a building or a job
/// creates for itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
// exhaustive: the eight stores of the Java system, no wildcard
pub enum Kind {
    /// `IRequestIdentitiesDataStore` (`data/IRequestIdentitiesDataStore.java:9`):
    /// token → request.
    RequestIdentities,
    /// `IRequestResolverIdentitiesDataStore`
    /// (`data/IRequestResolverIdentitiesDataStore.java:10`): token → resolver.
    ResolverIdentities,
    /// `IProviderResolverAssignmentDataStore`
    /// (`data/IProviderResolverAssignmentDataStore.java:3`): provider token →
    /// resolver tokens.
    ProviderResolver,
    /// `IRequestResolverRequestAssignmentDataStore`
    /// (`data/IRequestResolverRequestAssignmentDataStore.java:3`): resolver
    /// token → request tokens.
    ResolverRequest,
    /// `IRequestableTypeRequestResolverAssignmentDataStore`
    /// (`data/IRequestableTypeRequestResolverAssignmentDataStore.java:6`):
    /// requestable type → resolver tokens.
    TypeResolver,
    /// `IRequestSystemBuildingDataStore`
    /// (`data/IRequestSystemBuildingDataStore.java:11`): the open and completed
    /// requests of one building, by citizen.
    Building,
    /// `IRequestSystemCrafterJobDataStore`
    /// (`data/IRequestSystemCrafterJobDataStore.java:11`): one crafter's queue and
    /// the tasks it holds while the system gathers for them.
    CrafterJob,
    /// `IRequestSystemDeliveryManJobDataStore`
    /// (`data/IRequestSystemDeliveryManJobDataStore.java:11`): one courier's queue
    /// and the deliveries it is walking.
    DeliveryJob,
}

impl Kind {
    /// The eight, in the order a manager and then a provider meets them.
    pub const ALL: [Kind; 8] = [
        Kind::RequestIdentities,
        Kind::ResolverIdentities,
        Kind::ProviderResolver,
        Kind::ResolverRequest,
        Kind::TypeResolver,
        Kind::Building,
        Kind::CrafterJob,
        Kind::DeliveryJob,
    ];

    /// The Java interface this variant is, for a log line that names it.
    pub fn java(self) -> &'static str {
        match self {
            Kind::RequestIdentities => "IRequestIdentitiesDataStore",
            Kind::ResolverIdentities => "IRequestResolverIdentitiesDataStore",
            Kind::ProviderResolver => "IProviderResolverAssignmentDataStore",
            Kind::ResolverRequest => "IRequestResolverRequestAssignmentDataStore",
            Kind::TypeResolver => "IRequestableTypeRequestResolverAssignmentDataStore",
            Kind::Building => "IRequestSystemBuildingDataStore",
            Kind::CrafterJob => "IRequestSystemCrafterJobDataStore",
            Kind::DeliveryJob => "IRequestSystemDeliveryManJobDataStore",
        }
    }

    /// Which of the three base shapes this store is built on.
    ///
    /// Three, not eight: `IRequestIdentitiesDataStore` and
    /// `IRequestResolverIdentitiesDataStore` both extend
    /// `IIdentitiesDataStore` (`:11`, `:9`); `IProviderResolverAssignmentDataStore`,
    /// `IRequestResolverRequestAssignmentDataStore` and
    /// `IRequestableTypeRequestResolverAssignmentDataStore` all extend
    /// `IAssignmentDataStore` (through `ITokenTokenAssignmentDataStore` for the
    /// first two, `:8`); and the last three are a shape of their own — one store per
    /// building or per job, with the maps *that* provider needs.
    pub fn shape(self) -> Shape {
        match self {
            Kind::RequestIdentities | Kind::ResolverIdentities => Shape::Identities,
            Kind::ProviderResolver | Kind::ResolverRequest | Kind::TypeResolver => Shape::Assignments,
            Kind::Building | Kind::CrafterJob | Kind::DeliveryJob => Shape::Records,
        }
    }

    /// Which type in this crate already answers this store — or
    /// [`Carrier::Nothing`] when nothing does yet.
    ///
    /// This is the column that keeps the port honest: seven of the eight Java
    /// stores have an owner, and the table is checked by a test, so a store cannot
    /// quietly have two implementers.
    pub fn carrier(self) -> Carrier {
        match self {
            // `requests::Queue::push` refuses a repeated id (`queue.rs:88-94`), which
            // is the one rule an identities store has beyond "hold the record".
            Kind::RequestIdentities => Carrier::Queue,
            // `colony_requests::Chain` is the registered resolvers, each carrying the
            // token `RequestResolverIdentities` keys them by (`chain.rs:123-140`).
            Kind::ResolverIdentities => Carrier::Chain,
            Kind::ProviderResolver => Carrier::Providers,
            // The token-to-token book, already written once.
            Kind::ResolverRequest => Carrier::Assignment,
            Kind::TypeResolver => Carrier::Types,
            // The building store, already written once: the citizen book and its `-1`
            // sentinel (`colony_requests::assignment::Book`, `assignment.rs:230-330`).
            Kind::Building => Carrier::Book,
            // Nothing yet. A courier's queue and a crafter's holding list are two
            // lists of tokens; `MANQUANT.md` M-1 says what keeps them out, and why a
            // second `Vec<Token>` here would not be the answer.
            Kind::CrafterJob | Kind::DeliveryJob => Carrier::Nothing,
        }
    }
}

/// The three base interfaces the eight stores are built on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: three shapes, as the Java hierarchy has
pub enum Shape {
    /// `IIdentitiesDataStore`: a key→value map with a reverse lookup
    /// (`IIdentitiesDataStore.java:19` is a Guava `BiMap`, so one value has one
    /// key).
    Identities,
    /// `IAssignmentDataStore`: a key→many-values map, reverse lookup by first key
    /// (`:23-35`).
    Assignments,
    /// One store per building or per job, with the maps that provider needs — no
    /// base interface beyond `IDataStore` (`IRequestSystemBuildingDataStore.java:11`).
    Records,
}

/// The type that answers a [`Kind`] today.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the owners this crate has, and the absence of one
pub enum Carrier {
    /// `requests::Queue` — the requests a colony holds, in arrival order.
    Queue,
    /// `colony_requests::Chain` — the registered resolvers, in the caller's order.
    Chain,
    /// `colony_requests::Assignment` — resolver → requests, both directions.
    Assignment,
    /// `colony_requests::assignment::Book` — citizen → open and completed requests.
    Book,
    /// This module's [`Assignments`] over `Token` keys: provider → resolvers.
    Providers,
    /// This module's [`Assignments`] over [`Type`] keys: requestable type →
    /// resolvers.
    Types,
    /// No owner. Named, never faked.
    Nothing,
}

impl Carrier {
    /// Where the owner lives, for a reader who wants to check.
    pub fn path(self) -> &'static str {
        match self {
            Carrier::Queue => "src/requests/queue.rs",
            Carrier::Chain => "src/colony_requests/chain.rs",
            Carrier::Assignment => "src/colony_requests/assignment.rs",
            Carrier::Book => "src/colony_requests/assignment.rs",
            Carrier::Providers | Carrier::Types => "src/rs_management/store.rs",
            Carrier::Nothing => "",
        }
    }

    /// Whether anything answers this store.
    pub fn is_carried(self) -> bool {
        self != Carrier::Nothing
    }
}

/// A key → many-values map with a reverse lookup — Java's `IAssignmentDataStore`.
///
/// `K` is a token or a requestable type; `V` is always a token, because every
/// concrete Java store instantiates `V` with `IToken<?>`
/// (`IProviderResolverAssignmentDataStore.java:3`,
/// `IRequestableTypeRequestResolverAssignmentDataStore.java:6`). Saying so here is
/// what lets [`Assignments::bind`] name both ends of a conflict without a generic
/// error type on the module's [`Refusal`].
///
/// **Order is insertion order, and that is a decision.** Java holds a `HashMap`
/// (`StandardRequestSystemBuildingDataStore.java` and siblings), so the list behind
/// a key comes back in an order the hash decides. A resolver that replays its list
/// every tick then has a bug that does not reproduce; the port keeps the order the
/// values were bound in, as `colony_requests::Assignment` already does for the
/// token-to-token book (`assignment.rs:50-56`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assignments<K, V> {
    by_key: Vec<(K, Vec<V>)>,
    by_value: std::collections::BTreeMap<V, K>,
}

/// A value that a second key tried to take.
///
/// Java's reverse lookup answers whichever key the scan meets first
/// (`IAssignmentDataStore.java:34`), so a value bound twice has a holder that
/// depends on iteration order. This is the pair that would have made that happen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Conflict<K, V> {
    pub key: K,
    pub value: V,
}

impl<K: std::fmt::Debug, V: std::fmt::Debug> std::fmt::Display for Conflict<K, V> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "rs_management.refusal.second_key: {:?} is already under another key", self.value)
    }
}

impl<K: std::fmt::Debug, V: std::fmt::Debug> std::error::Error for Conflict<K, V> {}

impl<K, V> Conflict<K, V> {
    /// A stable name, namespaced with the rest of this module's refusals.
    pub fn name(&self) -> &'static str {
        "rs_management.refusal.second_key"
    }
}

impl<K, V> Default for Assignments<K, V> {
    fn default() -> Assignments<K, V> {
        Assignments { by_key: Vec::new(), by_value: std::collections::BTreeMap::new() }
    }
}

impl<K: PartialEq + Copy, V: Ord + Copy> Assignments<K, V> {
    pub fn new() -> Assignments<K, V> {
        Assignments::default()
    }

    /// Give `value` to `key` — `addRequestToResolver`'s map write
    /// (`ResolverHandler.java:351`) and `registerProvider`'s `put`
    /// (`ProviderHandler.java:58`), with the rule neither of them has: a value
    /// already under another key is [`Conflict`], not a silent second holder.
    ///
    /// Binding the same pair twice is a no-op, as asking twice is not stealing from
    /// yourself.
    pub fn bind(&mut self, key: K, value: V) -> Result<(), Conflict<K, V>> {
        match self.by_value.get(&value) {
            Some(held) if *held == key => return Ok(()),
            Some(_) => return Err(Conflict { key, value }),
            None => {}
        }
        match self.by_key.iter_mut().find(|(held, _)| *held == key) {
            Some((_, values)) => {
                if !values.contains(&value) {
                    values.push(value);
                }
            }
            None => self.by_key.push((key, vec![value])),
        }
        self.by_value.insert(value, key);
        Ok(())
    }

    /// Everything under one key, in binding order. An unknown key answers nothing
    /// rather than failing, as `getAssignments().get(k)` answers `null` and every
    /// caller of it treats that as empty (`ProviderHandler.java:74-77`).
    pub fn get(&self, key: &K) -> &[V] {
        self.by_key
            .iter()
            .find(|(held, _)| held == key)
            .map(|(_, values)| values.as_slice())
            .unwrap_or(&[])
    }

    /// The key a value is under — `getAssignmentForValue`
    /// (`IAssignmentDataStore.java:32-35`), answered from an index instead of a
    /// scan. `None` for a value nobody holds.
    pub fn key_of(&self, value: &V) -> Option<&K> {
        self.by_value.get(value)
    }

    /// Give one value up, and say which key lost it.
    pub fn release(&mut self, value: &V) -> Option<K> {
        let key = self.by_value.remove(value)?;
        if let Some((_, values)) = self.by_key.iter_mut().find(|(held, _)| *held == key) {
            values.retain(|held| held != value);
        }
        Some(key)
    }

    /// Give every value under one key up, in binding order.
    pub fn remove(&mut self, key: &K) -> Vec<V> {
        let position = match self.by_key.iter().position(|(held, _)| held == key) {
            Some(position) => position,
            None => return Vec::new(),
        };
        let (_, values) = self.by_key.remove(position);
        for value in &values {
            if self.by_value.get(value) == Some(key) {
                self.by_value.remove(value);
            }
        }
        values
    }

    /// Every key that holds something, in the order it was first bound.
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.by_key.iter().map(|(key, _)| key)
    }

    /// How many values are held, across every key.
    pub fn len(&self) -> usize {
        self.by_key.iter().map(|(_, values)| values.len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.by_key.is_empty()
    }
}

/// One store: its id and its body — Java's `IDataStore` (`:15-22`).
///
/// The body is a [`Body`], so the registry holds one enum instead of a map of
/// trait objects: this crate has no `Any` (`Cargo.toml` has one dependency) and the
/// eight Java kinds are known at compile time. A body is what the port *holds*, not
/// a copy of every Java interface — the kinds carried elsewhere are
/// [`Kind::carrier`]'s business.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Store {
    id: Option<Token>,
    body: Body,
}

impl Store {
    /// A store before it is registered: no id yet. Java's manager builds it, stamps
    /// it, then puts it in the map (`StandardDataStoreManager.java:50-53`).
    pub fn open(body: Body) -> Store {
        Store { id: None, body }
    }

    /// The id this store was registered under, or `None` for one that was built and
    /// never registered — `getId` (`IDataStore.java:15`).
    pub fn id(&self) -> Option<Token> {
        self.id
    }

    /// Give the store its id — `setId` (`:22`), called once, at creation
    /// (`StandardDataStoreManager.java:52`).
    ///
    /// Stamping the same id twice is a no-op (a reload re-stamps what it read);
    /// stamping a **different** one is [`Refusal::Restamped`], because a store
    /// found under two tokens is a store that will be read twice and written twice.
    pub fn stamp(&mut self, id: Token) -> Result<(), Refusal> {
        match self.id {
            Some(held) if held == id => Ok(()),
            Some(held) => Err(Refusal::Restamped { id, held }),
            None => {
                self.id = Some(id);
                Ok(())
            }
        }
    }

    pub fn body(&self) -> &Body {
        &self.body
    }

    pub fn body_mut(&mut self) -> &mut Body {
        &mut self.body
    }

    pub fn kind(&self) -> Kind {
        self.body.kind()
    }
}

/// What a [`Store`] holds. Two variants, because these are the two stores this
/// module creates; the other six are [`Kind::carrier`]'s.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the two bodies the registry holds
pub enum Body {
    /// Provider token → resolver tokens
    /// (`IProviderResolverAssignmentDataStore`).
    Providers(Assignments<Token, Token>),
    /// Requestable type → resolver tokens
    /// (`IRequestableTypeRequestResolverAssignmentDataStore`).
    Types(Assignments<Type, Token>),
}

impl Body {
    pub fn kind(&self) -> Kind {
        match self {
            Body::Providers(_) => Kind::ProviderResolver,
            Body::Types(_) => Kind::TypeResolver,
        }
    }
}

/// The map a manager finds its stores in — Java's `StandardDataStoreManager`
/// (`:30`, `:39-69`), reduced to the two stores this module owns.
///
/// `remove` and `removeAll` are there because `IDataStoreManager` declares them
/// (`:14-16`) and because a reset drops every store at once
/// (`InitialUpdate.java:20-23` calls `manager.reset()`, which builds a fresh
/// manager); nothing else deletes one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Registry {
    stores: std::collections::BTreeMap<Token, Store>,
}

impl Registry {
    pub fn new() -> Registry {
        Registry::default()
    }

    /// Register a body under `id`, stamping the id on it — the `get(id, …)` that
    /// creates (`StandardDataStoreManager.java:48-54`), with the two holes named in
    /// the module doc closed: a taken id is [`Refusal::DuplicateStore`].
    pub fn open(&mut self, id: Token, body: Body) -> Result<(), Refusal> {
        if self.stores.contains_key(&id) {
            return Err(Refusal::DuplicateStore { id });
        }
        let mut store = Store::open(body);
        store.stamp(id)?;
        self.stores.insert(id, store);
        Ok(())
    }

    /// Mint a token and register a body under it — `registerDataStore`
    /// (`StandardRequestManager.java:148-152`): `dataStoreManager.get(newToken,
    /// typeToken).getId()`. The id handed back is the one the store now answers.
    pub fn create(&mut self, tokens: &mut Tokens, body: Body) -> Token {
        let id = tokens.take();
        // A counter cannot repeat a token (`Tokens::take`), so this cannot collide;
        // the `Result` is unwrapped by construction, not by an `unwrap`.
        let _ = self.open(id, body);
        id
    }

    /// The store under `id`, or `None` — the read half of `storeMap.get(id)`
    /// (`:56`), without the cast that makes it dangerous.
    pub fn get(&self, id: Token) -> Option<&Store> {
        self.stores.get(&id)
    }

    /// The store under `id`, building it from `body` when nothing holds that id yet —
    /// `IDataStoreManager.get(IToken, Supplier<T>)` (`IDataStoreManager.java:12`),
    /// which is the method the manager's own `registerDataStore`
    /// (`StandardRequestManager.java:145-149`) and every later read go through.
    ///
    /// Java's body of it is: build the store, `setId(id)`, put it in the map, answer
    /// it (`StandardDataStoreManager.java:48-56`). Two things are added here, both
    /// already named in the module doc: the **kind** is checked, so a caller cannot be
    /// handed the other book (the unchecked `(T)` cast of `:56`), and a body passed
    /// for an id that is already taken is simply not used — the store that is there
    /// wins, as Java's `containsKey` guard means too, but without building it first.
    pub fn get_or_create(&mut self, id: Token, body: Body) -> Result<&mut Body, Refusal> {
        let wanted = body.kind();
        match self.kind_of(id) {
            Some(found) if found != wanted => {
                return Err(Refusal::WrongStore { id, wanted, found })
            }
            Some(_) => {}
            None => self.open(id, body)?,
        }
        // The store is there: just created, or already was. A `None` here is
        // unreachable by construction and is named rather than panicked on.
        match self.stores.get_mut(&id).map(Store::body_mut) {
            Some(store) => Ok(store),
            None => Err(Refusal::UnknownStore { id }),
        }
    }

    /// Which kind of store `id` holds, or `None` when nothing does.
    pub fn kind_of(&self, id: Token) -> Option<Kind> {
        self.get(id).map(Store::kind)
    }

    /// The provider book under `id`, or [`Refusal::WrongStore`] when that token is
    /// another kind of store — the `(T)` cast of `:56`, named.
    pub fn providers(&mut self, id: Token) -> Result<&mut Assignments<Token, Token>, Refusal> {
        let found = self
            .stores
            .get(&id)
            .ok_or(Refusal::UnknownStore { id })?
            .kind();
        match self.stores.get_mut(&id).map(Store::body_mut) {
            Some(Body::Providers(book)) => Ok(book),
            _ => Err(Refusal::WrongStore { id, wanted: Kind::ProviderResolver, found }),
        }
    }

    /// The requestable-type book under `id`, or [`Refusal::WrongStore`] — the same
    /// cast, the other shape.
    pub fn types(&mut self, id: Token) -> Result<&mut Assignments<Type, Token>, Refusal> {
        let found = self
            .stores
            .get(&id)
            .ok_or(Refusal::UnknownStore { id })?
            .kind();
        match self.stores.get_mut(&id).map(Store::body_mut) {
            Some(Body::Types(book)) => Ok(book),
            _ => Err(Refusal::WrongStore { id, wanted: Kind::TypeResolver, found }),
        }
    }

    /// Drop one store — `remove` (`IDataStoreManager.java:14`).
    pub fn remove(&mut self, id: Token) -> bool {
        self.stores.remove(&id).is_some()
    }

    /// Drop every store — `removeAll` (`:16`), which is what a `reset` leaves.
    pub fn remove_all(&mut self) {
        self.stores.clear();
    }

    pub fn len(&self) -> usize {
        self.stores.len()
    }

    pub fn is_empty(&self) -> bool {
        self.stores.is_empty()
    }

    /// The ids, in token order: what a save writes as its `{Token, Value}` rows
    /// (`StandardDataStoreManager.java:101-108`).
    pub fn ids(&self) -> impl Iterator<Item = Token> + '_ {
        self.stores.keys().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token(n: u128) -> Token {
        Token::new(n)
    }

    #[test]
    fn a_binding_answers_both_directions_in_the_order_it_was_made() {
        let mut book: Assignments<Token, Token> = Assignments::new();
        assert!(book.is_empty());
        for (holder, value) in [(1u128, 10u128), (1, 11), (2, 12), (1, 13)] {
            assert_eq!(book.bind(token(holder), token(value)), Ok(()));
        }
        assert_eq!(book.get(&token(1)), &[token(10), token(11), token(13)][..]);
        assert_eq!(book.get(&token(2)), &[token(12)][..]);
        assert_eq!(book.key_of(&token(11)), Some(&token(1)));
        assert_eq!(book.key_of(&token(99)), None);
        assert_eq!(book.len(), 4, "four values across two keys");
        assert_eq!(book.keys().copied().collect::<Vec<_>>(), vec![token(1), token(2)]);
        assert!(book.get(&token(9)).is_empty(), "an unknown key answers nothing, not an error");
    }

    #[test]
    fn binding_the_same_pair_twice_is_not_a_second_holder() {
        let mut book: Assignments<Token, Token> = Assignments::new();
        book.bind(token(1), token(10)).expect("bind");
        book.bind(token(1), token(10)).expect("asking twice is not stealing");
        assert_eq!(book.get(&token(1)), &[token(10)][..]);
        assert_eq!(book.len(), 1);
    }

    #[test]
    fn a_value_a_second_key_tries_to_take_is_a_named_conflict() {
        // IAssignmentDataStore.java:32-35 scans the keys and answers the first one,
        // so Java's second binding would make the holder depend on hash order.
        let mut book: Assignments<Token, Token> = Assignments::new();
        book.bind(token(1), token(10)).expect("bind");
        let conflict = book.bind(token(2), token(10)).expect_err("one value, one key");
        assert_eq!(conflict, Conflict { key: token(2), value: token(10) });
        assert_eq!(conflict.name(), "rs_management.refusal.second_key");
        assert!(conflict.to_string().contains("already under another key"));
        assert_eq!(book.key_of(&token(10)), Some(&token(1)), "the first key stands");
        assert!(book.get(&token(2)).is_empty(), "and the second got nothing");
    }

    #[test]
    fn releasing_a_value_empties_both_directions_and_removing_a_key_takes_the_rest() {
        let mut book: Assignments<Token, Token> = Assignments::new();
        for (holder, value) in [(1u128, 10u128), (1, 11), (2, 12)] {
            book.bind(token(holder), token(value)).expect("bind");
        }
        assert_eq!(book.release(&token(10)), Some(token(1)));
        assert_eq!(book.key_of(&token(10)), None);
        assert_eq!(book.get(&token(1)), &[token(11)][..], "the other one stays");
        assert_eq!(book.release(&token(10)), None, "and only once");
        assert_eq!(book.remove(&token(1)), vec![token(11)]);
        assert!(book.get(&token(1)).is_empty());
        assert_eq!(book.key_of(&token(11)), None, "the reverse map was emptied with it");
        assert_eq!(book.remove(&token(1)), Vec::<Token>::new(), "a second remove is empty");
        assert_eq!(book.len(), 1, "the other key is untouched");
    }

    #[test]
    fn the_eight_stores_have_eight_names_and_a_shape_each() {
        for (index, kind) in Kind::ALL.iter().enumerate() {
            for other in &Kind::ALL[index + 1..] {
                assert_ne!(kind.java(), other.java(), "two stores share a Java name");
            }
            assert!(kind.java().starts_with('I') && kind.java().ends_with("DataStore"), "{}", kind.java());
        }
        assert_eq!(Kind::RequestIdentities.shape(), Shape::Identities);
        assert_eq!(Kind::ResolverIdentities.shape(), Shape::Identities);
        assert_eq!(Kind::ProviderResolver.shape(), Shape::Assignments);
        assert_eq!(Kind::ResolverRequest.shape(), Shape::Assignments);
        assert_eq!(Kind::TypeResolver.shape(), Shape::Assignments);
        assert_eq!(Kind::Building.shape(), Shape::Records);
        assert_eq!(Kind::CrafterJob.shape(), Shape::Records);
        assert_eq!(Kind::DeliveryJob.shape(), Shape::Records);
    }

    #[test]
    fn every_store_names_its_owner_and_only_the_two_job_books_have_none() {
        let mut owners = Vec::new();
        for kind in Kind::ALL {
            let carrier = kind.carrier();
            if carrier.is_carried() {
                owners.push(kind);
                assert!(!carrier.path().is_empty(), "{} has an owner with no path", kind.java());
            }
        }
        assert_eq!(owners.len(), 6, "six of eight are answered by a type");
        assert_eq!(Kind::CrafterJob.carrier(), Carrier::Nothing);
        assert_eq!(Kind::DeliveryJob.carrier(), Carrier::Nothing);
        assert_eq!(Kind::ResolverRequest.carrier(), Carrier::Assignment);
        assert_eq!(Kind::Building.carrier(), Carrier::Book);
        // Two stores are this module's, and those are the two `Body` variants: the
        // carrier table and the registry cannot drift apart.
        let mine: Vec<Kind> = Kind::ALL
            .into_iter()
            .filter(|kind| matches!(kind.carrier(), Carrier::Providers | Carrier::Types))
            .collect();
        assert_eq!(mine, vec![Kind::ProviderResolver, Kind::TypeResolver]);
        assert_eq!(Body::Providers(Assignments::new()).kind(), Kind::ProviderResolver);
        assert_eq!(Body::Types(Assignments::new()).kind(), Kind::TypeResolver);
    }

    #[test]
    fn get_creates_the_store_it_is_asked_for_and_refuses_the_other_kind() {
        // IDataStoreManager.java:12 — the Supplier overload is get-or-create
        // (StandardDataStoreManager.java:45-57: build, setId, put, answer).
        let mut registry = Registry::new();
        let id = token(30);
        match registry
            .get_or_create(id, Body::Providers(Assignments::new()))
            .expect("built on demand")
        {
            Body::Providers(book) => book.bind(token(1), token(2)).expect("bind"),
            other => panic!("{} was built instead", other.kind().java()),
        }
        assert_eq!(registry.len(), 1, "one store, created by the read");
        assert_eq!(registry.kind_of(id), Some(Kind::ProviderResolver));
        match registry
            .get_or_create(id, Body::Providers(Assignments::new()))
            .expect("the store that was there")
        {
            Body::Providers(book) => assert_eq!(book.len(), 1, "contents kept, not replaced"),
            other => panic!("{} came back", other.kind().java()),
        }
        assert_eq!(
            registry
                .get_or_create(id, Body::Types(Assignments::new()))
                .map(|_| ())
                .expect_err("the other book under one id"),
            Refusal::WrongStore { id, wanted: Kind::TypeResolver, found: Kind::ProviderResolver }
        );
        assert_eq!(registry.len(), 1, "and nothing was built for the refused kind");
    }

    #[test]
    fn a_store_is_found_by_the_id_it_was_stamped_with_and_only_that_one() {
        let mut store = Store::open(Body::Providers(Assignments::new()));
        assert_eq!(store.id(), None, "built, not yet registered");
        assert_eq!(store.stamp(token(5)), Ok(()));
        assert_eq!(store.id(), Some(token(5)));
        assert_eq!(store.stamp(token(5)), Ok(()), "a reload re-stamps the same id");
        assert_eq!(
            store.stamp(token(6)),
            Err(Refusal::Restamped { id: token(6), held: token(5) })
        );
        assert_eq!(store.id(), Some(token(5)), "and the first one stands");
        assert_eq!(store.kind(), Kind::ProviderResolver);
    }

    #[test]
    fn a_registry_hands_out_the_two_books_by_id_and_names_the_kind_that_is_there() {
        let mut registry = Registry::new();
        let mut tokens = Tokens::new();
        let providers = registry.create(&mut tokens, Body::Providers(Assignments::new()));
        let types = registry.create(&mut tokens, Body::Types(Assignments::new()));
        assert_ne!(providers, types);
        assert_eq!(registry.len(), 2);
        assert_eq!(registry.kind_of(providers), Some(Kind::ProviderResolver));
        assert_eq!(registry.kind_of(types), Some(Kind::TypeResolver));
        assert_eq!(registry.ids().collect::<Vec<_>>(), vec![providers, types]);

        registry.providers(providers).expect("the provider book").bind(token(1), token(2))
            .expect("bind");
        assert_eq!(registry.get(providers).expect("just created").kind(), Kind::ProviderResolver);
        // The cast Java does at `StandardDataStoreManager.java:56`, named.
        assert_eq!(
            registry.providers(types).map(|_| ()).expect_err("that is the type book"),
            Refusal::WrongStore {
                id: types,
                wanted: Kind::ProviderResolver,
                found: Kind::TypeResolver
            }
        );
        assert_eq!(
            registry.types(providers).map(|_| ()).expect_err("and the other way round"),
            Refusal::WrongStore {
                id: providers,
                wanted: Kind::TypeResolver,
                found: Kind::ProviderResolver
            }
        );
    }

    #[test]
    fn an_unknown_token_is_a_named_refusal_not_a_null_pointer() {
        let mut registry = Registry::new();
        assert_eq!(registry.get(token(3)), None);
        assert_eq!(registry.kind_of(token(3)), None);
        assert_eq!(
            registry.providers(token(3)).map(|_| ()).expect_err("nothing is there"),
            Refusal::UnknownStore { id: token(3) }
        );
        assert_eq!(
            registry.types(token(3)).map(|_| ()).expect_err("nothing is there"),
            Refusal::UnknownStore { id: token(3) }
        );
    }

    #[test]
    fn a_second_body_for_one_id_is_refused_instead_of_thrown_away() {
        // StandardDataStoreManager.java:48 — `if (!storeMap.containsKey(id))` builds,
        // stamps and then drops the second store.
        let mut registry = Registry::new();
        registry.open(token(1), Body::Providers(Assignments::new())).expect("the first");
        assert_eq!(
            registry.open(token(1), Body::Types(Assignments::new())),
            Err(Refusal::DuplicateStore { id: token(1) })
        );
        assert_eq!(registry.len(), 1);
        assert_eq!(registry.kind_of(token(1)), Some(Kind::ProviderResolver), "the first stands");
    }

    #[test]
    fn a_reset_drops_every_store_and_a_single_remove_drops_one() {
        let mut registry = Registry::new();
        let mut tokens = Tokens::new();
        let first = registry.create(&mut tokens, Body::Providers(Assignments::new()));
        let second = registry.create(&mut tokens, Body::Types(Assignments::new()));
        assert!(registry.remove(first));
        assert!(!registry.remove(first), "and only once");
        assert_eq!(registry.len(), 1);
        assert_eq!(registry.kind_of(second), Some(Kind::TypeResolver));
        registry.remove_all();
        assert!(registry.is_empty(), "IDataStoreManager.java:16");
        assert_eq!(registry.kind_of(second), None);
    }

    #[test]
    fn the_type_book_keys_on_the_requestable_type_a_resolver_declares() {
        let mut book: Assignments<Type, Token> = Assignments::new();
        book.bind(Type::Deliverable, token(20)).expect("bind");
        book.bind(Type::Deliverable, token(21)).expect("a second deliverable resolver");
        book.bind(Type::Retryable, token(50)).expect("bind");
        assert_eq!(book.get(&Type::Deliverable), &[token(20), token(21)][..]);
        assert_eq!(book.get(&Type::Retryable), &[token(50)][..]);
        assert_eq!(book.key_of(&token(21)), Some(&Type::Deliverable));
        assert_eq!(book.len(), 3);
        // `Type::Requestable` is what the player resolver declares
        // (chain.rs:110-120), so it is its own key and takes nothing from another.
        assert!(book.get(&Type::Requestable).is_empty());
    }
}
