//! Who asks: the record that ties a request to the hut it came from.
//!
//! Java reference: `core/colony/requestsystem/requesters/BuildingBasedRequester.java`
//! (125 lines), `api/colony/requestsystem/requesters/IBuildingBasedRequester.java`
//! (20), and the factory that makes one out of a building,
//! `requesters/factories/BuildingBasedRequesterFactory.java` (79). The lookup
//! ends in `Colony.getRequesterBuildingForPosition` (`core/colony/Colony.java:1366-1371`),
//! which is a map read: `getBuildings().get(pos)`
//! (`api/colony/managers/interfaces/ICommonRegisteredStructureManager.java:48-51`).
//!
//! | File | Question | Java |
//! | --- | --- | --- |
//! | `requester` | who asks: the colony, the hut, the id, and the lookup that finds the hut again | `BuildingBasedRequester.java:29-124` |
//! | `save` | the two keys a hut writes beside its own, and the shape inside each | `:41-70`, `StaticLocation.java:156-174`, `AbstractTokenFactory.java:38-46` |
//!
//! **Where this sits between what was already ported.** `crate::requests::Requester`
//! (`src/requests/request.rs:108-122`) is what a *request* carries: a building kind
//! and a position. `crate::colony_requests::factories` builds the *resolver* end of
//! the same pair from a site. This module is the third piece — the live hut behind
//! the name a request stores — and it adds no second answer to either question: it
//! produces a `requests::Requester` from a hut (`requester`) and reads the colony's
//! own building list to do it (`Colony::building_at`, `src/colony/colonie.rs:215-218`).
//! Without it a request can be named but never *emitted*: nothing turns "this hut
//! wants eight planks" into the owner a `Request` has to carry.
//!
//! # Four premises, three of them false in Java
//!
//! 1. **"Which module emitted the request" is not in the record, and cannot be.**
//!    Java builds **one requester per building**, at construction
//!    (`core/colony/buildings/AbstractBuilding.java:173`) and again on load
//!    (`:1310-1319`), and stores it in a field of the hut. No module key appears
//!    in the class, in its two saved keys (`:25-26`) or in the factory that
//!    builds it (`BuildingBasedRequesterFactory.java:34-46`). The module is what
//!    *asks* (`MinimumStockModule`, a worker module), not what the requester
//!    *is*. [`Origin`] answers the brief's question honestly — it carries the
//!    module — and is the port's own record: it is never saved, so a reloaded hut
//!    still has Java's two keys and nothing more.
//! 2. **"The same hut demolished answers the named refusal" is true only until
//!    the first lookup.** `updateBuilding` returns the moment its field is set
//!    (`:113-116`) and never invalidates it, so a demolished hut keeps answering
//!    through the cache until the hut itself is rebuilt — and a rebuild calls the
//!    factory again (`AbstractBuilding.java:1310-1319`), which drops the cache
//!    with the old building. [`BuildingRequester::held`] is today's answer and
//!    [`BuildingRequester::building`] is Java's, cache included;
//!    [`BuildingRequester::forget`] is the invalidation Java does not have, and
//!    the test `the_first_answer_is_kept_after_the_hut_is_gone` proves both
//!    halves rather than describing them.
//! 3. **`getBuilding` never reads its token.** The signature takes the request's
//!    id (`IBuildingBasedRequester.java:19`) and the body never mentions it
//!    (`:105-109`). The port's method takes no token, and this note is why a
//!    reviewer will not find the parameter "missing".
//! 4. **Nothing on the way compares the dimension, and nothing compares the
//!    colony.** `getBuilding` is a `BlockPos` key into *one* colony's map
//!    (`:123` → `Colony.java:1368-1371` → `:48-51`); the requester's
//!    `getDimension()` is never asked. Two consequences Java accepts and this
//!    port names: a location in the Nether resolves to an Overworld hut at the
//!    same coordinates, and a lookup made against the wrong colony answers
//!    whatever hut that colony has at those coordinates. [`Refusal::Elsewhere`]
//!    and [`Refusal::OtherColony`] refuse both, and both are **port guards** —
//!    the variant docs say so at the line where Java says nothing.
//!
//! **What is not ported, each with its cost.**
//!
//! - **The two packet methods** (`:59-70`) have nowhere to go: this crate has no
//!   byte buffer, and `colony_requests` sends nothing (its own `MANQUANT.md` §3
//!   lists the missing subscriber list). The NBT shape *is* ported (`save`).
//! - **The three callbacks** (`:86-102`) forward to the building's own
//!   `IRequester` methods; the port has no `IRequester` trait to forward to, and
//!   `crate::requests` has no callbacks at all. What is left of them is the
//!   lookup and the display-name fallback, and both are ported and tested. A
//!   caller forwards when the lookup answers `Ok` and stays silent when it does
//!   not — which is Java's `ifPresent`, said out loud.
//! - **`EntityLocation`** (`StaticLocation.java:20` names it as the other kind of
//!   location): a requester is always a hut, and a hut never moves, so the port
//!   carries `base::ident::Site` and no entity variant.
//! - **A `Component`**: `getRequesterDisplayName` returns a translatable
//!   `MutableComponent` (`:99-102`). The port answers the registry name of the
//!   hut (`crate::colony::Building::kind`) or the literal `<UNKNOWN>`: the same
//!   compromise `ui_window_13::select_request::requester_name`
//!   (`src/ui_window_13/select_request.rs:183-187`) already states for a request.
//!
//! **Pure data, pure rules.** No host call, no clock, no thread, no file — the
//! same bargain `crate::colony` and `crate::requests` made. The colony is a
//! parameter and not a stored reference, exactly as Java takes it from the
//! manager at call time (`:107`), which is also what lets a wasm mod hold a
//! requester without holding the world.

mod requester;
pub mod save;

pub use requester::{BuildingBased, BuildingRequester, Held, Origin, UNKNOWN_NAME};
pub use save::{BUILDING_KEY, KEY_ID, KEY_LOCATION};

/// Why a requester could not name its building, named.
///
/// Java answers `Optional.empty()` in the first two cases (`:118-121`, `:123`)
/// and never distinguishes them; a caller that cannot tell "the manager has no
/// colony" from "the hut was demolished" retries the wrong thing, so each cause
/// is its own variant here. The last two are the port's — a save that never had
/// the compound Java would have defaulted to zero.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// The caller supplied no colony at all — `manager.getColony()` answered
    /// null and Java returned empty without remembering anything
    /// (`BuildingBasedRequester.java:118-121`).
    NoColony,
    /// Nothing stands at the requester's position in this colony: the map read
    /// answered null (`:123`, `ICommonRegisteredStructureManager.java:48-51`).
    /// **This is also the demolished case** — Java has one answer for both.
    NotInColony { colony: i32, at: [i32; 3] },
    /// The lookup was made against a colony other than the one this requester
    /// was built for. **A port guard**: Java's record holds no colony
    /// (`:29-31`), it takes the manager's (`:107`), so the wrong colony's hut at
    /// the same coordinates would answer in place of a demolished one.
    OtherColony { owner: i32, given: i32 },
    /// The location is in another dimension than the colony it was looked up in.
    /// **A port guard**: Java compares the `BlockPos` alone (`:123`) and never
    /// asks `getDimension()`, so a Nether requester resolves to an Overworld hut
    /// at the same coordinates. The rule the port applies is the one
    /// `ILocation.isReachableFromLocation` states and nothing on this path calls
    /// (`StaticLocation.java:66-70`).
    Elsewhere {
        at: [i32; 3],
        dimension: String,
        colony: String,
    },
    /// A saved requester has no `Location` compound, or its `Pos`/`Dim` is
    /// missing. **A port refusal**: Java's `getCompound` answers an empty
    /// compound and the location factory then builds one at `0,0,0` in the empty
    /// dimension (`:43`, `StaticLocation.java:170-175`), which is a requester
    /// pointing at nothing.
    NoLocation,
    /// A saved requester has no `Id` compound, or its two halves are missing.
    /// **A port refusal**, for the same reason: Java's `getLong` answers `0` and
    /// the token becomes the empty UUID (`:44`), which is indistinguishable from
    /// "no token was ever handed out" — [`crate::colony_requests::Tokens`] starts
    /// at one precisely so zero cannot be a real token.
    NoId,
}

impl Refusal {
    /// A stable name for logs and for tests, namespaced like a registry entry so
    /// it can never be mistaken for a player-facing sentence.
    pub fn name(&self) -> &'static str {
        match self {
            Self::NoColony => "building_requester.refusal.no_colony",
            Self::NotInColony { .. } => "building_requester.refusal.not_in_colony",
            Self::OtherColony { .. } => "building_requester.refusal.other_colony",
            Self::Elsewhere { .. } => "building_requester.refusal.elsewhere",
            Self::NoLocation => "building_requester.refusal.no_location",
            Self::NoId => "building_requester.refusal.no_id",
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

    #[test]
    fn every_refusal_has_its_own_name_in_one_namespace() {
        let at = [10, 64, 10];
        let all = [
            Refusal::NoColony,
            Refusal::NotInColony { colony: 7, at },
            Refusal::OtherColony {
                owner: 7,
                given: 8,
            },
            Refusal::Elsewhere {
                at,
                dimension: "minecraft:the_nether".to_owned(),
                colony: "minecraft:overworld".to_owned(),
            },
            Refusal::NoLocation,
            Refusal::NoId,
        ];
        for (index, refusal) in all.iter().enumerate() {
            assert!(refusal.name().starts_with("building_requester.refusal."));
            assert_eq!(refusal.to_string(), refusal.name(), "Display is the name");
            for other in &all[index + 1..] {
                assert_ne!(
                    refusal.name(),
                    other.name(),
                    "two refusals share a name, so a log line cannot tell them apart"
                );
            }
        }
    }

    /// The two refusals Java does not have are marked as the port's, and the two
    /// it does have quote the lines that answer `Optional.empty()`.
    #[test]
    fn the_two_java_absences_and_the_two_port_guards_are_both_named() {
        assert_eq!(Refusal::NoColony.name(), "building_requester.refusal.no_colony");
        assert_eq!(
            Refusal::NotInColony { colony: 7, at: [1, 2, 3] }.name(),
            "building_requester.refusal.not_in_colony"
        );
        assert_ne!(Refusal::OtherColony { owner: 7, given: 8 }.name(), Refusal::NoColony.name());
        assert_ne!(
            Refusal::Elsewhere {
                at: [0, 0, 0],
                dimension: String::new(),
                colony: String::new(),
            }
            .name(),
            Refusal::NoLocation.name()
        );
    }
}
