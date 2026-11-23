//! The views: a job, a colony's buildings and its town hall as a window, a
//! command or a log reads them.
//!
//! Java reference, measured: `core/colony/jobs/views/` is **3 files, 211 lines**
//! (`DefaultJobView` 93, `CrafterJobView` 59, `DmanJobView` 59);
//! `core/colony/managers/views/RegisteredStructureManagerView` is 164 lines, its
//! interface `api/colony/managers/interfaces/views/IRegisteredStructureManagerView`
//! 37; `api/colony/jobs/IJobView` is 42; and the three interfaces of
//! `api/colony/buildings/workerbuildings/` are `ITownHallView` 31, `ITownHall` 22
//! and `IBuildingDeliveryman` 10 — **63 lines, not the 105 the brief states**.
//! Total: **4 classes, 375 lines; 5 interfaces, 142 lines; 517 lines of Java.**
//!
//! | File | Question | Java |
//! | --- | --- | --- |
//! | `job` | what a client keeps of a job: its entry, its name, its async requests | `DefaultJobView.java:17-93`, `IJobView.java:9-42` |
//! | `kind` | which of the three view classes each of the 50 jobs gets | `ModJobsInitializer.java:23-333` |
//! | `datastore` | the crafter's and the courier's data-store token, and the store it names | `CrafterJobView.java:14-59`, `DmanJobView.java:14-59` |
//! | `structure` | the buildings a colony has registered, the town hall, the extensions | `RegisteredStructureManagerView.java:25-164`, `IRegisteredStructureManagerView.java:15-37` |
//! | `buildings` | the town hall's three readers, the permission log, the courier marker | `ITownHallView.java:9-31`, `ITownHall.java:8-22`, `IBuildingDeliveryman.java:8-10` |
//!
//! # The premise the brief states, and the one it does not
//!
//! **`AbstractJobView` does not exist.** The brief names it and counts it; the
//! package holds three files and `DefaultJobView` is the base class, implementing
//! `IJobView` directly (`DefaultJobView.java:17`). A search of the whole Java tree
//! for `AbstractJobView` returns nothing, so there is no entry to give it — this
//! paragraph is that line of `RAPPORT.md`.
//!
//! **"Read-only" is false for two of the six classes, and true for a reason the
//! brief does not give.** `IJobView` declares a writer, `setEntry`
//! (`IJobView.java:37-41`, `DefaultJobView.java:88-92`), and `deserialize`
//! overwrites every field. `RegisteredStructureManagerView` mutates itself in four
//! methods (`:73-81`, `:85-112`, `:115-119`, `:156-163`). What makes them *views*
//! is not that they have no writers: it is that the object they write to is the
//! client's copy, and **nothing in either class reaches the colony**. So this port
//! keeps the writers that patch a copy ([`job::JobView::set_entry`]) and refuses
//! the ones that would need a colony to change ([`buildings::TownHallView`]).
//!
//! # What each view refuses to show, named
//!
//! | View | It cannot answer | Why, in Java |
//! | --- | --- | --- |
//! | [`job::JobView`] | **whose job this is** | the constructor takes an `ICitizenDataView` and drops it (`DefaultJobView.java:39-42`); `getColonyView` is the only field kept, and it is `protected` (`:72-75`) |
//! | [`job::JobView`] | a name before its entry arrives | `entry` is `null` until `deserialize` (`:32`), so `getName` throws `NullPointerException` (`:57-60`) |
//! | [`datastore::DataStoreView`] | a store before its token arrives | `rsDataStoreToken` is `null` until `deserialize` (`CrafterJobView.java:19`, `:35`), so `getDataStore` throws |
//! | [`datastore::DataStoreView`] | **which store type** a token names | the port's store book keys an opaque body, not a `TypeToken` (`manager_07/datastores.rs:96-101`) |
//! | [`structure::StructureView`] | a building that is not registered | it reads the manager's map and nothing else (`:41`, `:150-153`) |
//! | [`structure::StructureView`] | whether a warehouse *still* stands | `hasColonyWarehouse` is set `true` and never cleared (`:104-107`), not even on a new subscription (`:156-163`) |
//! | [`buildings::TownHallView`] | the map data of a town hall | `getMapDataList` is on the concrete `View` only, not on `ITownHallView` (`BuildingTownHall.java:308-312`) |
//! | [`buildings::TownHallView`] | a right to modify | `ITownHall`'s two writers are the server's (`ITownHall.java:15`, `:21`); the view answers a named refusal |
//!
//! # Where this connects, and what it does not re-read
//!
//! - **A job is `crate::jobs::Job`** — the registry path, the translation key and
//!   the display name are already there; [`job::JobView`] adds only what the
//!   *client* keeps.
//! - **The buildings are `crate::manager_05::registry::Registry`**, the server's
//!   collection: [`structure::StructureView`] is a projection over it, so the
//!   town-hall slot, the warehouse list and the extensions are read once, in one
//!   place. `Registry` has no `iter()`, so the view assembles the map from
//!   `positions()` + `get()` — the same set, one pass more.
//! - **The request tokens are `crate::colony_requests::Token`** (128 bits, Java's
//!   `UUID`); the store book is `crate::manager_07::datastores::Book` (keyed by
//!   `i32`). The two meet in [`datastore::DataStoreView::data_store`], which
//!   refuses by name a token that does not fit — rather than truncating it into a
//!   different token.
//! - **The colony events are `crate::manager_04::events::Events`**, the ring of a
//!   hundred descriptions; [`buildings::TownHallView`] reverses them and does not
//!   restate the cap.
//! - **The claim radius is `crate::building::behaviour::claim_radius`** — the town
//!   hall's 0/1/1/2/3/5 switch is already ported there, and one test below holds
//!   the two together instead of copying it.
//!
//! # What is *not* here
//!
//! No `FriendlyByteBuf`: not one of the six classes has its codec ported, so a
//! view is built from values a caller already holds. The three message handlers of
//! the structure manager (`:73-81`, `:85-112`, `:115-119`) are rules about a client
//! cache this port does not have. `MANQUANT.md` says each one, with what it would
//! take.

pub mod buildings;
pub mod datastore;
pub mod job;
pub mod kind;
pub mod structure;

pub use buildings::{
    MAX_PERMISSION_EVENTS, PermissionEvent, PermissionLog, TownHallView,
    display_string as colony_event_display, is_deliveryman_building,
};
pub use datastore::{CRAFTER_STORE_TYPE, DELIVERYMAN_STORE_TYPE, DataStoreKind, DataStoreView};
pub use job::JobView;
pub use kind::{JOB_VIEW_ROWS, JobViewKind, MissingView, ViewRow, view_of};
pub use structure::StructureView;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jobs::Job;

    #[test]
    fn the_five_files_carry_the_four_java_classes_and_the_five_interfaces() {
        // 3 job views + 1 structure manager = 4 classes; IJobView,
        // IRegisteredStructureManagerView, ITownHallView, ITownHall and
        // IBuildingDeliveryman = 5 interfaces. The brief counted six classes,
        // with `AbstractJobView` in it; that class does not exist.
        let classes = ["DefaultJobView", "CrafterJobView", "DmanJobView", "RegisteredStructureManagerView"];
        assert_eq!(classes.len(), 4, "the brief's 211 lines are three files, not four");
        // Every one of the 50 jobs resolves to a row: the table is the registry.
        assert_eq!(Job::ALL.len(), 50);
        for job in Job::ALL {
            assert!(
                view_of(*job).is_ok(),
                "{} has no view row, so a client would show it as nothing",
                job.path()
            );
        }
    }

    #[test]
    fn the_three_view_classes_are_the_three_the_initialiser_names() {
        let mut default = 0;
        let mut crafter = 0;
        let mut dman = 0;
        for job in Job::ALL {
            match view_of(*job).expect("a row per job, checked above").kind {
                JobViewKind::Default => default += 1,
                JobViewKind::Crafter => crafter += 1,
                JobViewKind::Deliveryman => dman += 1,
            }
        }
        // 51 registry entries produce 21 `CrafterJobView`, 1 `DmanJobView` and 29
        // `DefaultJobView` (`ModJobsInitializer.java:23-333`); `cookassistant` is
        // the 51st and produces a `JobChef`, so the 50 distinct jobs keep 20.
        assert_eq!((default, crafter, dman), (29, 20, 1));
        assert_eq!(default + crafter + dman, 50);
    }

    #[test]
    fn a_deliveryman_job_is_the_one_the_dman_view_serves() {
        assert_eq!(
            view_of(Job::Deliveryman).map(|row| row.kind),
            Ok(JobViewKind::Deliveryman)
        );
        // The courier's own hut is the one building that carries the marker, and
        // the warehouse hires couriers without carrying it.
        assert!(is_deliveryman_building(crate::building::Kind::Deliveryman));
        assert!(!is_deliveryman_building(crate::building::Kind::Warehouse));
    }

    #[test]
    fn the_town_hall_claim_radius_is_not_restated_here() {
        use crate::building::behaviour::claim_radius;
        use crate::building::Kind;
        // `BuildingTownHall.getClaimRadius` (`:183-201`): 0, 1, 1, 2, 3, 5.
        let java = [0, 1, 1, 2, 3, 5];
        for (level, expected) in java.iter().enumerate() {
            assert_eq!(
                claim_radius(Kind::TownHall, level as i32),
                *expected,
                "level {level}: the rule lives in building::behaviour, the view only reads it"
            );
        }
    }
}
