//! The last slivers of three Java packages: where a location comes from, in which
//! order an interaction answers, and the map integration that is not here.
//!
//! Java reference, measured with `wc -l` on 23/11/2026, not estimated:
//!
//! | Package | Files | Lines |
//! | --- | --- | --- |
//! | `api/colony/requestsystem/location/` | 3 | 101 (`ILocation` 37, `ILocationFactory` 46, `ILocatable` 18) |
//! | `core/colony/interactionhandling/registry/` | 3 | 66 (`InteractionResponseHandlerManager` 49, `IInteractionResponseHandlerRegistry` 13, `package-info` 4) |
//! | `core/compatibility/journeymap/` | 13 | 2 552: `package-info` 12, `v5/` + `v6/` 2 540 |
//!
//! # The brief's first two premises were false, and this is where the answer is
//!
//! **Two of the three packages were already ported, twice for one of them.** Saying
//! so is cheaper than writing a fourth copy that would drift:
//!
//! * `ILocation` — the position, the dimension and `isReachableFromLocation` — is
//!   the request system's own address, `requestsystem_location::Location`
//!   (`address.rs:136`), re-exported by `rs_management::requester`, with
//!   `StaticLocation`'s "the dimension and nothing else" rule
//!   (`StaticLocation.java:67-70`) pinned by `is_reachable_from` (`address.rs:191-215`).
//! * `InteractionResponseHandlerManager` — the seven kinds, the bare-path
//!   `handlertype`, the missing-key fallback to `standard` and the unknown kind — is
//!   `manager_03::interaction` (`interaction.rs:1-519`, 7 tests) **and**
//!   `colony_modules::interaction` (`interaction.rs:1-381`, 7 tests). Two ports of
//!   one 49-line class already exist; a third is not a port, it is a fork.
//! * the `journeymap/` package's 2 540 real lines — border overlays, deathpoint
//!   waypoints, the radar override, the info slot, the 13 options — are
//!   `compatibility::markers` (`markers.rs:1-1248`, 31 tests) with the missing Horizon
//!   primitives named one by one in `compatibility/MANQUANT.md` §2-§5. The brief's
//!   "1 classe, 12 lignes" is `journeymap/package-info.java`, which is a comment.
//!
//! So what is left is what neither of them answers, and it is what this module
//! holds:
//!
//! | File | Question | Java |
//! | --- | --- | --- |
//! | [`location`] | how a location is *built* (`ILocationFactory`'s two context arities, the two serialization ids), what `ILocatable` is, and how an entity-backed location compares once its entity is gone | `location/ILocationFactory.java:27-45`, `location/ILocatable.java:8-17`, `locations/EntityLocation.java:40-118`, `locations/StaticLocation.java:179-205` |
//! | [`book`] | who answers an interaction, in which order, and when a snoozed option comes back | `CitizenDataView.java:378-379`, `:464-520`, `ServerCitizenInteraction.java:98-161`, `CitizenData.java:1713-1723`, `AbstractInteractionResponseHandler.java:135` |
//! | [`journeymap`] | the four map surfaces the integration publishes, and the section of `compatibility/MANQUANT.md` that measures each one's absence | `journeymap/v5/` + `v6/`, 2 540 lines |
//!
//! **The JourneyMap refusal is one the crate already measured, and this module
//! only gives it a name to return.** The four surfaces are `compatibility::markers`;
//! their absence is `compatibility/MANQUANT.md` §2 (no map polygon), §3 (no waypoint
//! that is not a living entity's locator bar), §4 (no radar override) and §5 (no
//! info slot), each with the search that established it. [`Refusal::MapSurface`]
//! carries the section number and [`journeymap::bridge`] is what hands it back, so a
//! caller is sent to the measurement instead of to a second one.
//!
//! **Data and rules, no host, no clock.** A location is three ints and a name, a
//! book is a list, a tick is an integer a caller reads. Nothing here calls the game,
//! which is why every rule below is tested on the host target.

pub mod book;
pub mod journeymap;
pub mod location;

pub use book::{
    ACK_DELAY, Book, Chat, IGNORE_DELAY, KEY_IGNORE, KEY_OKAY, KEY_REMIND, KEY_SKIP, REMIND_DELAY,
    TICKS_SECOND, priority_at,
};
pub use journeymap::{Published, bridge};
pub use location::{
    ENTITY_LOCATION_ID, KEY_ID_LSB, KEY_ID_MSB, Locatable, STATIC_CONTEXTS, STATIC_LOCATION_ID,
    TrackedEntity, check_context, static_location, uuid_of,
};

use crate::rs_management::Refusal as ModelRefusal;

/// Why this module refused an operation, named.
///
/// **A variant is not a `lang` key.** The player-facing sentences live in
/// `assets/minecolonies/lang/`, which this module does not own; these names are for
/// logs and for tests, namespaced so they can never be mistaken for one.
///
/// **Nine variants for nine different bugs.** Java answers a silently defaulted
/// dimension, a silent `containsKey`, a `List.get` that throws, or a value nobody
/// checks; a caller that cannot tell "the option is already there" from "the option
/// was refused as invalid" retries the wrong thing.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// The location model below refused, unchanged: `rs_management::Refusal`'s
    /// reason is more precise than anything this layer could restate.
    Model(ModelRefusal),
    /// A factory was given the wrong number of context arguments —
    /// `ILocationFactory.java:29-32` throws for "too many" and
    /// `StaticLocation.java:181-184` for "not the correct amount", the same rule at
    /// two arities.
    ContextCount { given: usize, wanted: usize },
    /// The entity a location stands for is not in the world: Java answers
    /// `BlockPos.ZERO` and `Level.OVERWORLD` (`EntityLocation.java:76-78`,
    /// `:97-99`), so a vanished citizen is a location at the origin of the
    /// overworld that compares as reachable from the overworld — see
    /// [`TrackedEntity`].
    VanishedEntity { msb: i64, lsb: i64 },
    /// The half of the entity's uuid the save should hold is missing or not a long
    /// (`EntityLocation.java:195` reads both halves with `getLong`, whose absent
    /// answer is `0`).
    NoUuid,
    /// `isValid` said no, so Java does not add the option (`CitizenData.java:1715`)
    /// and says nothing about it.
    NotValid,
    /// An option with this id is already in the book: `!containsKey` fails
    /// (`CitizenData.java:1715`), and a citizen that asks the same question twice
    /// is exactly the bug the silence hides.
    AlreadyAsked,
    /// `getPossibleResponses().get(index)` with no such response —
    /// `ServerCitizenInteraction.java:132`, an `IndexOutOfBoundsException` on the
    /// click path.
    NoSuchResponse { index: usize, offered: usize },
    /// The saved priority is not an index into the five-value enum —
    /// `ChatPriority.values()[i]` (`AbstractInteractionResponseHandler.java:135`),
    /// an `ArrayIndexOutOfBoundsException` while a citizen loads.
    PriorityIndex { index: i32 },
    /// A map surface Horizon has no primitive for. The section named is the one in
    /// `compatibility/MANQUANT.md` that holds the search, so the caller is sent to
    /// the measurement instead of a second one.
    MapSurface { section: u8 },
}

impl Refusal {
    /// A stable name for logs and tests, namespaced like a registry entry.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Model(_) => "misc_api.refusal.model",
            Self::ContextCount { .. } => "misc_api.refusal.context",
            Self::VanishedEntity { .. } => "misc_api.refusal.vanished",
            Self::NoUuid => "misc_api.refusal.uuid",
            Self::NotValid => "misc_api.refusal.invalid",
            Self::AlreadyAsked => "misc_api.refusal.asked",
            Self::NoSuchResponse { .. } => "misc_api.refusal.response",
            Self::PriorityIndex { .. } => "misc_api.refusal.priority",
            Self::MapSurface { .. } => "misc_api.refusal.map",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

impl From<ModelRefusal> for Refusal {
    fn from(cause: ModelRefusal) -> Refusal {
        Refusal::Model(cause)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every variant, so a new one cannot be added without a name.
    fn every_refusal() -> Vec<Refusal> {
        vec![
            Refusal::Model(ModelRefusal::NoDimension),
            Refusal::ContextCount { given: 2, wanted: 1 },
            Refusal::VanishedEntity { msb: 1, lsb: 2 },
            Refusal::NoUuid,
            Refusal::NotValid,
            Refusal::AlreadyAsked,
            Refusal::NoSuchResponse { index: 4, offered: 4 },
            Refusal::PriorityIndex { index: 5 },
            Refusal::MapSurface { section: 3 },
        ]
    }

    #[test]
    fn every_refusal_has_its_own_name_and_its_own_namespace() {
        let all = every_refusal();
        for (index, refusal) in all.iter().enumerate() {
            for other in &all[index + 1..] {
                assert_ne!(refusal.name(), other.name(), "two refusals share a name");
            }
            assert!(refusal.name().starts_with("misc_api.refusal."));
            assert_eq!(refusal.to_string(), refusal.name(), "one name, two spellings");
        }
        assert_eq!(Refusal::NotValid.to_string(), "misc_api.refusal.invalid");
    }

    #[test]
    fn the_model_reason_is_carried_whole_rather_than_restated() {
        // `Location::new` is the only place a dimension can be empty, and its own
        // reason says which rule was broken.
        let wrapped: Refusal = ModelRefusal::NoDimension.into();
        assert_eq!(wrapped, Refusal::Model(ModelRefusal::NoDimension));
        assert_eq!(wrapped.name(), "misc_api.refusal.model");
        assert!(matches!(wrapped, Refusal::Model(ModelRefusal::NoDimension)));
    }

    #[test]
    fn the_names_do_not_collide_with_the_refusal_sets_that_already_exist() {
        // Five sets answer for a location or a chat option now, and a log line has
        // to say which layer refused: the model, the manager, the two interaction
        // registries, or this last sliver.
        for refusal in every_refusal() {
            assert!(!refusal.name().starts_with("requests.refusal."));
            assert!(!refusal.name().starts_with("requestsystem.refusal."));
            assert!(!refusal.name().starts_with("rs_management.refusal."));
            assert!(!refusal.name().starts_with("interaction.refusal."));
            assert!(!refusal.name().starts_with("interactions.refusal."));
        }
        assert!(crate::rs_management::Refusal::ClientSide
            .name()
            .starts_with("rs_management.refusal."));
    }
}
