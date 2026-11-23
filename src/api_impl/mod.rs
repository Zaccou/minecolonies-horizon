//! The root object a third-party mod receives: what `MinecoloniesAPI.getInstance()`
//! hands out, in which order it is built, and what refuses a read before it exists.
//!
//! Java reference: `apiimp/CommonMinecoloniesAPIImpl.java` (**400 lines**),
//! `apiimp/ClientMinecoloniesAPIImpl.java` (**22 lines**), the interface they implement
//! `api/IMinecoloniesAPI.java` (107), and the proxy `api/MinecoloniesAPIProxy.java` (245).
//! **422 lines** of implementation is the size this module is measured against.
//!
//! | File | Question |
//! | --- | --- |
//! | `slot` | what the root object exposes: **33 slots**, each with its `fichier.java:ligne` and where its port lives |
//! | `registries` | the **19 registries** `onRegistryNewRegistry` creates, in creation order, with the default key each one really gets |
//! | `api` | the object, the proxy, the construction order, and every refusal, named |
//! | `tests` | 32 tests, one per rule that could silently rot |
//! | `RAPPORT.md` | counts, the four divergences, and the 24 initializer classes, one row each |
//! | `MANQUANT.md` | the five things the SDK or the tree does not give, with the use that was wanted |
//!
//! **The deliverable is the table, not a re-implementation.** The 33 slots split as
//! **3 held** (colony manager, event bus, research tree) + **19 registries** + **6
//! ported elsewhere** + **3 not ported at all** + **1 null on the server** + **1
//! method**. `api::modules_the_table_names_exist` is the compile-time half of that
//! claim: it names the Rust type behind every "ported" row, so a rename breaks the
//! build instead of leaving a stale string.
//!
//! **Three orders, and they are not the same list.**
//!
//! 1. **Exposure** — the interface's, `IMinecoloniesAPI.java:42-106`: the order
//!    [`slot::ENTRIES`] is written in.
//! 2. **Construction** — the fields' declaration order, `:54-83`, with the one
//!    `static` (`:70`) moved to the front because a static is set at class
//!    initialisation, before any instance: [`slot::FIELDS`] and
//!    [`slot::EXECUTION_ORDER`].
//! 3. **Registry creation** — the `event.create` calls, `:209-325`:
//!    [`registries::REGISTRIES`]. It starts with `equipmenttypes` (`:209`) while the
//!    interface exposes the equipment registry *last* (`:104`); a port that copied one
//!    list three times would get two of the three wrong.
//!
//! **What refuses a read before initialisation.** In Java there is no refusal:
//! `MinecoloniesAPIProxy.apiInstance` is a plain field (`:38`), every getter
//! dereferences it (`:55-244`), and a read before `setApiInstance` (`:49-52`) is a
//! `NullPointerException` that names nothing. The port keeps the order and names the
//! failure — [`api::Refusal`] has one variant per way this can go wrong, and `RAPPORT.md`
//! §4 lists the four places it deliberately differs from the Java.
//!
//! **One premise of the brief that does not hold.** `api/colony/requestsystem/management/`
//! is named "for the interfaces it implements": `CommonMinecoloniesAPIImpl` implements
//! **one** interface, `IMinecoloniesAPI`. `IRequestHandler`, `IProviderHandler`,
//! `IResolverHandler`, `ITokenHandler` and `IUpdateHandler` are implemented by the
//! per-colony `RequestHandler` (`core/colony/requestsystem/manager/`) and reached through
//! `IRequestManager`, which itself hangs off the colony — `IColony.getRequestManager()`
//! (`api/colony/IColony.java:138`, `IColonyView.java:263`). `getRequestHandler` does exist
//! in the tree, but only on `IStandardRequestManager` and its wrappers
//! (`management/manager/StandardRequestManager.java:187`), **never in `api/` or `apiimp/`**:
//! `grep -rn getRequestHandler api apiimp` is empty. So the request system is not a slot
//! here: `RAPPORT.md` §2 says where it does hang, and its four committed halves are named
//! at the bottom of `api.rs` — `crate::requests` (the request and its queue),
//! `crate::requests_factory` (the twelve resolvers), `crate::rs_factory` (the factory
//! controller and its 59 registrations) and `crate::rs_management` (the five management
//! interfaces and the data stores). Each is wired to its Java lines, none is re-ported.

pub mod api;
pub mod registries;
pub mod slot;

#[cfg(test)]
mod tests;

pub use api::{Api, Flavor, Handle, Proxy, Refusal};
pub use registries::{by_path, Default, Registry, ID_RANGE, REGISTRIES, SAVING};
pub use slot::{entry, Raccord, Role, Slot, ENTRIES, EXECUTION_ORDER, FIELDS, MOD_ID};
