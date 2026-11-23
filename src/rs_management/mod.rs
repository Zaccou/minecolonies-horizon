//! The contracts of the request system: what holds which store, who answers for
//! a resolver, who asks, and at which version a save stands.
//!
//! Java reference: `api/colony/requestsystem/management/` (5 files, 405 lines:
//! `IRequestHandler`, `IProviderHandler`, `IResolverHandler`, `ITokenHandler`,
//! `IUpdateHandler`), `api/colony/requestsystem/management/update/UpdateType.java`
//! (10 lines), `api/colony/requestsystem/data/` (13 files, 224 lines),
//! `api/colony/requestsystem/resolver/` (4 files, 202 lines plus
//! `retrying/IRetryingRequestResolver.java`, 57, and `player/IPlayerRequestResolver.java`,
//! 9), `core/colony/requestsystem/requesters/` (`BuildingBasedRequester.java`, 125,
//! `IBuildingBasedRequester.java`, 20, and `factories/BuildingBasedRequesterFactory.java`,
//! 79), `core/colony/requestsystem/management/IStandardRequestManager.java` (43),
//! `core/.../management/handlers/UpdateHandler.java` (58) and
//! `core/.../management/handlers/update/` (`IUpdateStep.java`, 20, and its four
//! implementations, 28 + 27 + 27 + 27).
//!
//! **This module is the contract layer, and it holds no second implementation.**
//! `src/requests/` owns the request, its five states and its queue;
//! `src/colony_requests/` owns the assignment book, the transition table, the
//! chain that picks a supplier and the retry clock; `src/requests_factory/` owns
//! the twelve concrete resolvers. What none of them carries is the *shape* of the
//! Java interfaces — the data store manager, the resolver/provider contracts, the
//! building-backed requester and the version ladder of a save — which is this
//! module, one file per question:
//!
//! | File | Question | Java |
//! | --- | --- | --- |
//! | [`store`] | which stores exist, how one is found by its token, and what one assignment row is | `data/IDataStore.java`, `IDataStoreManager.java`, `IAssignmentDataStore.java` |
//! | [`resolver`] | what a resolver must answer, and what the retrying and player ones add | `resolver/*.java`, `retrying/`, `player/` |
//! | [`requester`] | who asks, from where, and which building answers once the ask is over | `requesters/*.java`, `location/ILocation.java` |
//! | [`manager`] | the five stores a manager registers, the ladder a save climbs, and the version it stands at | `IStandardRequestManager.java`, `IUpdateHandler.java`, `update/` |
//!
//! **What is connected rather than copied**, since the crate already answers
//! these questions once:
//!
//! * `IDataStore.getId()` and `setId()` are [`store::Store::id`] and
//!   [`store::Store::stamp`]; the map that finds a store by its token is
//!   [`store::Registry`] — Java's `StandardDataStoreManager.storeMap`
//!   (`:30`, `:48-56`).
//! * `IAssignmentDataStore`'s two concrete users that are *not* a token-to-token
//!   map (the provider book and the requestable-type book) are
//!   [`store::Assignments`]. The token-to-token one is already
//!   `colony_requests::Assignment` (`assignment.rs:44-60`: the same two
//!   directions, the same "one holder" tightening), and is **not** re-written;
//!   [`store::Kind::carrier`] names it, so the table is complete.
//! * `IRequestResolver`'s choice among candidates is `colony_requests::chain`
//!   (`Chain::pick`) and `requests::resolver` (`choose`); the retry budget is
//!   `colony_requests::bounds` (`Attempt`, `Retries`, `MAX_TRIES`,
//!   `RETRY_DELAY_TICKS`). [`resolver::RetryingResolver`] states the interface and
//!   points every number at those, stating once and for all that Java's
//!   `canResolveRequest` there can only answer `true`.
//! * the transition table of `IRequestHandler` is `colony_requests::transition`,
//!   and `IResolverHandler`'s book is `colony_requests::Assignment`; the
//!   per-accessor table is in `RAPPORT.md` §2.
//!
//! **Data and rules, no host, no clock, no thread.** Nothing here reads a level or
//! a block entity: a building is a [`crate::colony::Building`] the caller holds, a
//! location is a position and a dimension string, and a version is an integer. A
//! trait is a contract, not a call — the caller supplies the implementation, which
//! is why every rule below is testable on the host target with no wasm.
//!
//! **Two premises of the Java that this module does not copy**, both named where
//! they bite: `ProviderHandler.registerProvider` overwrites a provider's resolver
//! list with `put` and leaves the first list's resolvers registered
//! (`ProviderHandler.java:58`) — [`Refusal::DuplicateProvider`] instead; and
//! `StandardDataStoreManager.get` casts the stored store without checking its type
//! (`:56`), so one wrong `TypeToken` is a `ClassCastException` in the middle of a
//! colony tick — [`Refusal::WrongStore`] instead.

pub mod manager;
pub mod requester;
pub mod resolver;
pub mod store;

pub use manager::{
    Applied, Handler, Manager, Providers, Step, Update, UpdateType, MANAGER_STORES, STEPS,
    TOP_VERSION, VERSION_NONE,
};
pub use requester::{
    BuildingRequester, Location, Reach, KEY_DIM, KEY_ID, KEY_LOCATION, KEY_POS, SERIAL, UNKNOWN,
};
pub use resolver::{PlayerResolver, Provider, Queued, Resolver, RetryingResolver};
pub use store::{Assignments, Body, Carrier, Conflict, Kind, Registry, Shape, Store};

use crate::colony_requests::Token;

/// Why the management layer refused an operation, named.
///
/// **A variant is not a `lang` key.** The player-facing sentences live in
/// `assets/minecolonies/lang/`, which this module does not own; these names are
/// for logs and for tests, namespaced so they can never be mistaken for one.
///
/// **Ten variants for ten different bugs.** Java answers an unchecked cast
/// (`StandardDataStoreManager.java:56`), a silent `put` (`ProviderHandler.java:58`),
/// an `Optional.empty` (`BuildingBasedRequester.java:105-108`) or a bare `return`
/// (`UpdateHandler.java:38-41`) for all of them; a caller that cannot tell "no such
/// store" from "the wrong kind of store" retries the wrong thing, which is the
/// whole reason this set exists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// Nothing is registered under this token. Java's `storeMap.get(id)` answers
    /// `null` and the unchecked cast turns it into a `NullPointerException` at
    /// the caller (`StandardDataStoreManager.java:48-57`).
    UnknownStore { id: Token },
    /// The token names a store, but not the one asked for: Java's `(T)` cast
    /// (`:56`) is a `ClassCastException` the compiler cannot see.
    WrongStore { id: Token, wanted: Kind, found: Kind },
    /// A second body for one store token. Java hides it: `if (!storeMap.containsKey(id))`
    /// (`:48`) means the second store is built, given the id, and then dropped.
    DuplicateStore { id: Token },
    /// `IDataStore.setId` called again with another id (`data/IDataStore.java:22`):
    /// one store found under two tokens is a store read twice.
    Restamped { id: Token, held: Token },
    /// A provider registered a second time. Java's `put`
    /// (`ProviderHandler.java:58`) replaces the list and leaves the first list's
    /// resolvers in the resolver map, where nothing will ever remove them.
    DuplicateProvider { token: Token },
    /// Two providers claim the same resolver. Java's `put` (`:58`) would let the
    /// second row own it and leave the first one pointing at it as well, so one
    /// resolver would be removed twice on a colony unload.
    AlreadyProvided { resolver: Token },
    /// The token belongs to no provider. `IProviderHandler`'s javadoc promises an
    /// `IllegalArgumentException` (`IProviderHandler.java:18-19`); the code
    /// answers an empty list (`ProviderHandler.java:120-130`), so the two
    /// disagree and this port picks the javadoc.
    UnknownProvider { token: Token },
    /// A location with no dimension. Java holds a `ResourceKey<Level>`
    /// (`location/ILocation.java:27-28`) and cannot build one without it; the port
    /// holds a name, and an empty one names nothing.
    NoDimension,
    /// The requester's position holds no building in the colony it asked about —
    /// Java's `Optional.empty` (`BuildingBasedRequester.java:108`), which then
    /// displays `<UNKNOWN>` (`:101`).
    NoBuilding { at: [i32; 3] },
    /// A migration was asked for on a client. Java returns without a word
    /// (`UpdateHandler.java:38-41`); a client that believes it migrated a save is
    /// the bug that silence hides.
    ClientSide,
    /// The save stands above the top of this ladder — a save written by a newer
    /// mod. Java filters on `> currentVersion` (`:44`), runs nothing, and keeps the
    /// higher number, so the data is read by code that predates it.
    FromTheFuture { saved: i32, top: i32 },
}

impl Refusal {
    /// A stable name for logs and tests, namespaced like a registry entry.
    pub fn name(self) -> &'static str {
        match self {
            Self::UnknownStore { .. } => "rs_management.refusal.unknown_store",
            Self::WrongStore { .. } => "rs_management.refusal.wrong_store",
            Self::DuplicateStore { .. } => "rs_management.refusal.duplicate_store",
            Self::Restamped { .. } => "rs_management.refusal.restamped",
            Self::DuplicateProvider { .. } => "rs_management.refusal.duplicate_provider",
            Self::AlreadyProvided { .. } => "rs_management.refusal.already_provided",
            Self::UnknownProvider { .. } => "rs_management.refusal.unknown_provider",
            Self::NoDimension => "rs_management.refusal.no_dimension",
            Self::NoBuilding { .. } => "rs_management.refusal.no_building",
            Self::ClientSide => "rs_management.refusal.client_side",
            Self::FromTheFuture { .. } => "rs_management.refusal.future",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every variant, so a new one cannot be added without a name.
    fn every_refusal() -> Vec<Refusal> {
        vec![
            Refusal::UnknownStore { id: Token::new(1) },
            Refusal::WrongStore { id: Token::new(2), wanted: Kind::ProviderResolver, found: Kind::TypeResolver },
            Refusal::DuplicateStore { id: Token::new(3) },
            Refusal::Restamped { id: Token::new(4), held: Token::new(5) },
            Refusal::DuplicateProvider { token: Token::new(6) },
            Refusal::AlreadyProvided { resolver: Token::new(8) },
            Refusal::UnknownProvider { token: Token::new(7) },
            Refusal::NoDimension,
            Refusal::NoBuilding { at: [0, 64, 0] },
            Refusal::ClientSide,
            Refusal::FromTheFuture { saved: 16, top: 15 },
        ]
    }

    #[test]
    fn every_refusal_has_its_own_name_and_its_own_namespace() {
        let all = every_refusal();
        for (index, refusal) in all.iter().enumerate() {
            for other in &all[index + 1..] {
                assert_ne!(refusal.name(), other.name(), "two refusals share a name");
            }
            assert!(refusal.name().starts_with("rs_management.refusal."));
            assert_eq!(refusal.to_string(), refusal.name(), "one name, two spellings");
        }
        assert_eq!(Refusal::ClientSide.to_string(), "rs_management.refusal.client_side");
    }

    #[test]
    fn the_names_do_not_collide_with_the_three_other_refusal_sets() {
        // Four sets in the crate now: `requests::Refusal`, `colony_requests::Refusal`,
        // `requests_factory::Refusal` and this one. One namespace each, so a log line
        // says which layer refused.
        for refusal in every_refusal() {
            assert!(!refusal.name().starts_with("requests.refusal."));
            assert!(!refusal.name().starts_with("requestsystem.refusal."));
            assert!(!refusal.name().starts_with("resolver.refusal."));
        }
        assert!(crate::requests::Refusal::WrongItem.name().starts_with("requests.refusal."));
        assert!(crate::colony_requests::Refusal::QueueFull { limit: 1 }
            .name()
            .starts_with("requestsystem.refusal."));
    }

    #[test]
    fn a_mismatch_names_both_ends_so_a_log_line_says_which_store_was_wanted() {
        let refusal = Refusal::WrongStore {
            id: Token::new(9),
            wanted: Kind::TypeResolver,
            found: Kind::ProviderResolver,
        };
        assert_eq!(refusal.name(), "rs_management.refusal.wrong_store");
        assert_ne!(Kind::TypeResolver, Kind::ProviderResolver);
        // The two values survive the enum, which is the point: Java's cast keeps
        // neither of them.
        match refusal {
            Refusal::WrongStore { wanted, found, .. } => {
                assert_eq!(wanted.java(), "IRequestableTypeRequestResolverAssignmentDataStore");
                assert_eq!(found.java(), "IProviderResolverAssignmentDataStore");
            }
            other => panic!("{other:?} is not the variant just built"),
        }
    }
}
