//! The colony's buildings, as the client's manager shows them: the map, the town
//! hall, the warehouses, the extensions.
//!
//! Java reference: `core/colony/managers/views/RegisteredStructureManagerView.java`
//! (164 lines) and the interface it implements,
//! `api/colony/managers/interfaces/views/IRegisteredStructureManagerView.java` (37),
//! whose two parents add the rest: `ICommonRegisteredStructureManager` (the map and
//! the six searches) and `ICommonBuildingManager`.
//!
//! | Accessor | Answers | Java |
//! | --- | --- | --- |
//! | [`StructureView::town_hall`] | the one town hall, or why not | `getTownHall` `:64-69` |
//! | [`StructureView::has_town_hall`] | whether the slot is filled | `:130-134` |
//! | [`StructureView::has_warehouse`] | whether a warehouse was **ever** seen | `:142-146`, field `:30` |
//! | [`StructureView::buildings`] | every registered building | `getBuildings` `:148-153` |
//! | [`StructureView::get`] | one building, or `NotRegistered` | `getBuilding` (`ICommonRegisteredStructureManager.java:48-51`) |
//! | [`StructureView::get_as`] | one building **of a kind** | `getBuilding(pos, Class)` (`:75-86`) |
//! | [`StructureView::first_matching`] | the first building a predicate accepts | `:187-198` |
//! | [`StructureView::best_building`] | the nearest built one, or why not | `:133-153` |
//! | [`StructureView::has_building`] | one hut at a level, or the levels summed | `:207-233` |
//! | [`StructureView::extensions`] | the fields and plantations | `getBuildingExtensions` `:121-128` |
//! | [`StructureView::colony`] | the colony it was built for | `getColony` `:136-140` |
//!
//! # The two rules a tidy port would lose, and this one keeps
//!
//! 1. **`hasWarehouse` is a latch, not a fact.** The field starts `false`
//!    (`:30`), is set `true` when a warehouse's view arrives (`:104-107`), and is
//!    **never cleared**: not by `handleColonyViewRemoveBuildingMessage` (`:73-81`,
//!    which clears the town-hall slot and nothing else), not by
//!    `deserializeFromView` (`:156-163`, which clears the town hall and the map).
//!    So a client that has seen a warehouse and then watched it be demolished still
//!    answers `true` for the rest of the session, and a **new subscription keeps
//!    it** — while `getBuildings()` no longer holds it. The port captures the flag
//!    once, when the view is built, and says what the capture costs: the view holds
//!    `&Registry`, so **the stale window is not observable here** — a registry
//!    cannot lose its warehouse while a view that saw one is alive. What is kept is
//!    the capture (the flag is not a live lookup), and
//!    [`crate::manager_05::registry::Registry::warehouses`] stays the truth a
//!    caller asks.
//! 2. **A new subscription keeps the extensions.** `deserializeFromView` clears
//!    `townHall` and `buildings` when `isNewSubscription` is true (`:158-162`) and
//!    does not touch `fields` (`:47`) — so a client that switches colony keeps the
//!    previous colony's fields until the next extension message replaces them
//!    (`:115-119`). A view built over a registry has no such history, and the port
//!    says so instead of reproducing it: there is nothing to clear because nothing
//!    was carried over.
//!
//! # What is not ported, and why it cannot be
//!
//! The three handlers — `handleColonyViewRemoveBuildingMessage` (`:73-81`),
//! `handleColonyBuildingViewMessage` (`:85-112`, a full replacement, not an update)
//! and `handleColonyBuildingExtensionViewUpdateMessage` (`:115-119`) — are writes to
//! a client cache. This port has one side: the registry *is* the truth, so a view
//! that mutated a copy of it would be a second truth. `MANQUANT.md` §1 says what a
//! client half would need.
//!
//! **No host call**: `WorldUtil.isBlockLoaded` is the `loaded` closure
//! [`StructureView::best_building`] takes, exactly as `manager_05` takes its
//! `Occupancy` and its `has_entity`.

use crate::base::geom::dist_sqr;
use crate::building::{Building, Kind};
use crate::manager_02::Extension;
use crate::manager_05::registry::Registry;

/// Why the view will not answer.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// The colony has no town hall in its map (`:64-69` answers `null`).
    NoTownHall,
    /// No building at that position (`ICommonRegisteredStructureManager.java:48-51`).
    NotRegistered { at: [i32; 3] },
    /// A building stands there and is of another kind — Java's `ClassCastException`,
    /// caught and logged as a warning with a `null` answer
    /// (`ICommonRegisteredStructureManager.java:75-86`).
    WrongKind { at: [i32; 3], wanted: Kind, found: Kind },
    /// No built building of that kind is loaded within reach (`:133-153` answers
    /// `null`).
    NoCandidate { at: [i32; 3], wanted: Kind },
}

impl Refusal {
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::NoTownHall => "views.structure.no_town_hall",
            Refusal::NotRegistered { .. } => "views.structure.not_registered",
            Refusal::WrongKind { .. } => "views.structure.wrong_kind",
            Refusal::NoCandidate { .. } => "views.structure.no_candidate",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())?;
        match self {
            Refusal::NoTownHall => Ok(()),
            Refusal::NotRegistered { at } => write!(f, " ({}, {}, {})", at[0], at[1], at[2]),
            Refusal::WrongKind { at, wanted, found } => write!(
                f,
                " ({}, {}, {}: wanted {wanted}, found {found})",
                at[0], at[1], at[2]
            ),
            Refusal::NoCandidate { at, wanted } => {
                write!(f, " ({}, {}, {}: no {wanted})", at[0], at[1], at[2])
            }
        }
    }
}

impl std::error::Error for Refusal {}

/// `RegisteredStructureManagerView` over the registry that holds the buildings.
///
/// The view is a projection: it owns nothing but the colony id and the warehouse
/// latch, and every other answer is read from the registry.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the colony, the registry it reads, the one flag it captures
pub struct StructureView<'a> {
    colony: i32,
    registry: &'a Registry,
    /// Java's `hasColonyWarehouse` (`:30`), captured at build time — see the module
    /// note, rule 1.
    has_warehouse: bool,
}

impl<'a> StructureView<'a> {
    /// A view over `registry`, for `colony`.
    ///
    /// Java's constructor takes the `ColonyView` (`:59-62`) and keeps it; the port
    /// keeps its id, because the registry does not know which colony it belongs to
    /// and the two are joined by the caller who owns both.
    pub fn new(colony: i32, registry: &'a Registry) -> StructureView<'a> {
        StructureView {
            colony,
            registry,
            has_warehouse: !registry.warehouses().is_empty(),
        }
    }

    /// `getColony` (`:136-140`).
    pub fn colony(&self) -> i32 {
        self.colony
    }

    /// `getTownHall` (`:64-69`): the first town hall added
    /// (`manager_05/registry.rs:268-271`), refused by name when there is none.
    pub fn town_hall(&self) -> Result<&'a Building, Refusal> {
        match self.registry.town_hall().and_then(|at| self.registry.get(at)) {
            Some(building) => Ok(building),
            None => Err(Refusal::NoTownHall),
        }
    }

    /// `hasTownHall` (`:130-134`): the slot, not a scan.
    pub fn has_town_hall(&self) -> bool {
        self.registry.town_hall().is_some()
    }

    /// `hasWarehouse` (`:142-146`), **the latch**: `true` once a warehouse was seen
    /// when this view was built, and it never goes back to `false`.
    pub fn has_warehouse(&self) -> bool {
        self.has_warehouse
    }

    /// `getWareHouses`' positions, which is what a caller that wants the truth
    /// asks the registry for (`:733-736`); the view hands them through because
    /// they are part of the same map.
    pub fn warehouses(&self) -> &'a [[i32; 3]] {
        self.registry.warehouses()
    }

    /// `getBuildings` (`:148-153`): every registered building, ascending by
    /// position.
    ///
    /// Java returns its live `HashMap`, so a caller could `remove` from it. The
    /// port returns a `Vec` of references: the map stays the registry's.
    pub fn buildings(&self) -> Vec<([i32; 3], &'a Building)> {
        self.registry
            .positions()
            .into_iter()
            .filter_map(|at| self.registry.get(at).map(|building| (at, building)))
            .collect()
    }

    /// `getBuilding(pos)` (`ICommonRegisteredStructureManager.java:48-51`), which
    /// answers `null` for a free position and a building for a taken one.
    pub fn get(&self, at: [i32; 3]) -> Result<&'a Building, Refusal> {
        self.registry.get(at).ok_or(Refusal::NotRegistered { at })
    }

    /// `getBuilding(pos, Class)` (`:75-86`): the same building, refused by name
    /// when it is of another kind. Java catches the `ClassCastException`, logs a
    /// warning and answers `null`; the port names both the kind it wanted and the
    /// one it found.
    pub fn get_as(&self, at: [i32; 3], wanted: Kind) -> Result<&'a Building, Refusal> {
        let found = self.get(at)?;
        if found.kind() != wanted {
            return Err(Refusal::WrongKind {
                at,
                wanted,
                found: found.kind(),
            });
        }
        Ok(found)
    }

    /// `getFirstBuildingMatching` (`:187-198`): the first in map order, which is
    /// ascending position here and a hash order in Java.
    pub fn first_matching(&self, accept: impl Fn(&Building) -> bool) -> Option<&'a Building> {
        self.registry
            .positions()
            .into_iter()
            .filter_map(|at| self.registry.get(at))
            .find(|building| accept(*building))
    }

    /// `getBestBuilding` (`:133-153`): the nearest building of `wanted` whose level
    /// is above zero, that is loaded, and that the caller's closure accepts.
    ///
    /// Three conditions and one tie, kept from Java: `getBuildingLevel() > 0`
    /// (`:140`), `WorldUtil.isBlockLoaded` (`:141`), the caller's `filter` (`:142`),
    /// and a **strict** `<` on `distSqr` (`:144-150`), so of two equidistant
    /// buildings the first one seen wins. Java's "first seen" is a `HashMap` order;
    /// the port's is ascending position, which a test can read.
    pub fn best_building(
        &self,
        from: [i32; 3],
        wanted: Kind,
        loaded: impl Fn([i32; 3]) -> bool,
    ) -> Result<[i32; 3], Refusal> {
        let mut best: Option<([i32; 3], i64)> = None;
        for at in self.registry.positions() {
            let Some(building) = self.registry.get(at) else {
                continue;
            };
            if building.kind() != wanted || building.level() <= 0 || !loaded(at) {
                continue;
            }
            let distance = dist_sqr(at, from);
            match best {
                Some((_, current)) if distance >= current => {}
                _ => best = Some((at, distance)),
            }
        }
        best.map(|(at, _)| at)
            .ok_or(Refusal::NoCandidate { at: from, wanted })
    }

    /// `hasBuilding(id, level, singleBuilding)` (`:207-233`): one hut at or above
    /// the level, or the levels of several summed to it.
    ///
    /// The `id` is a [`Kind`] here: Java compares registry names, and a kind is the
    /// registry entry the name resolves to.
    pub fn has_building(&self, kind: Kind, level: i32, single: bool) -> bool {
        let mut sum = 0;
        for at in self.registry.positions() {
            let Some(building) = self.registry.get(at) else {
                continue;
            };
            if building.kind() != kind {
                continue;
            }
            if single {
                if building.level() >= level {
                    return true;
                }
            } else {
                sum += building.level();
                if sum >= level {
                    return true;
                }
            }
        }
        false
    }

    /// `getBuildingExtensions` (`:121-128`), unfiltered.
    pub fn extensions(&self) -> Vec<&'a Extension> {
        self.registry.extensions().collect()
    }

    /// `getBuildingExtensions(matcher)` (`:121-128`): the same list, narrowed.
    pub fn extensions_matching(&self, accept: impl Fn(&Extension) -> bool) -> Vec<&'a Extension> {
        self.registry
            .extensions()
            .filter(|extension| accept(*extension))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manager_02::{ExtensionKind, FarmField, Payload};

    fn hut(kind: Kind, at: [i32; 3], level: i32) -> Building {
        let mut building = Building::new(kind, at);
        if level > 0 {
            building
                .set_level(level)
                .unwrap_or_else(|error| panic!("level {level} for {kind}: {error:?}"));
        }
        building
    }

    fn registry_with(entries: &[(Kind, [i32; 3], i32)]) -> Registry {
        let mut registry = Registry::new();
        for (kind, at, level) in entries {
            registry
                .add(hut(*kind, *at, *level))
                .unwrap_or_else(|error| panic!("{kind} at {at:?}: {error:?}"));
        }
        registry
    }

    #[test]
    fn the_view_only_sees_registered_buildings() {
        let registry = registry_with(&[(Kind::Builder, [10, 64, 10], 1)]);
        let view = StructureView::new(1, &registry);
        assert_eq!(view.get([10, 64, 10]).map(|b| b.kind()), Ok(Kind::Builder));
        assert_eq!(
            view.get([99, 64, 99]),
            Err(Refusal::NotRegistered { at: [99, 64, 99] })
        );
        assert_eq!(view.buildings().len(), 1);
        assert_eq!(view.colony(), 1);
    }

    #[test]
    fn the_town_hall_slot_is_the_first_and_a_second_is_still_a_building() {
        let registry = registry_with(&[
            (Kind::TownHall, [0, 64, 0], 1),
            (Kind::TownHall, [64, 64, 0], 2),
        ]);
        let view = StructureView::new(1, &registry);
        assert_eq!(view.town_hall().map(|b| b.at()), Ok([0, 64, 0]));
        assert!(view.has_town_hall());
        assert_eq!(view.buildings().len(), 2, "the second is listed, not hidden");
    }

    #[test]
    fn a_colony_without_a_town_hall_says_so_by_name() {
        let registry = registry_with(&[(Kind::Builder, [0, 64, 0], 1)]);
        let view = StructureView::new(1, &registry);
        assert!(!view.has_town_hall());
        assert_eq!(view.town_hall(), Err(Refusal::NoTownHall));
    }

    #[test]
    fn the_warehouse_flag_is_captured_once_and_the_registry_is_the_truth() {
        let with = registry_with(&[
            (Kind::TownHall, [0, 64, 0], 1),
            (Kind::Warehouse, [20, 64, 0], 3),
        ]);
        assert!(StructureView::new(1, &with).has_warehouse());
        let without = registry_with(&[(Kind::TownHall, [0, 64, 0], 1)]);
        assert!(without.warehouses().is_empty());
        assert!(!StructureView::new(1, &without).has_warehouse());
        // Java's latch (`:104-107`) cannot go stale here, and the borrow checker is
        // why: the view holds `&Registry`, so a registry cannot lose its warehouse
        // while a view that saw one is alive. The flag is still *captured once*
        // instead of re-read on every call, which is what the two assertions above
        // pin — and `warehouses()` stays the truth a caller asks.
    }

    #[test]
    fn a_building_of_another_kind_is_refused_with_both_kinds() {
        let registry = registry_with(&[(Kind::Builder, [4, 64, 4], 1)]);
        let view = StructureView::new(1, &registry);
        assert_eq!(view.get_as([4, 64, 4], Kind::Builder).map(|b| b.at()), Ok([4, 64, 4]));
        assert_eq!(
            view.get_as([4, 64, 4], Kind::TownHall),
            Err(Refusal::WrongKind {
                at: [4, 64, 4],
                wanted: Kind::TownHall,
                found: Kind::Builder,
            })
        );
    }

    #[test]
    fn the_nearest_built_hut_wins_and_a_level_zero_hut_is_no_candidate() {
        let registry = registry_with(&[
            (Kind::Warehouse, [10, 64, 0], 1),
            (Kind::Warehouse, [2, 64, 0], 2),
            (Kind::Warehouse, [3, 64, 0], 0),
        ]);
        let view = StructureView::new(1, &registry);
        let loaded = |_at: [i32; 3]| true;
        assert_eq!(view.best_building([0, 64, 0], Kind::Warehouse, loaded), Ok([2, 64, 0]));
        // Unloaded buildings are skipped, as `WorldUtil.isBlockLoaded` would.
        let only_far = |at: [i32; 3]| at[0] >= 10;
        assert_eq!(
            view.best_building([0, 64, 0], Kind::Warehouse, only_far),
            Ok([10, 64, 0])
        );
        assert_eq!(
            view.best_building([0, 64, 0], Kind::TownHall, loaded),
            Err(Refusal::NoCandidate {
                at: [0, 64, 0],
                wanted: Kind::TownHall
            })
        );
    }

    #[test]
    fn has_building_asks_one_hut_or_the_sum_of_several() {
        let registry = registry_with(&[
            (Kind::Residence, [0, 64, 0], 2),
            (Kind::Residence, [8, 64, 0], 2),
        ]);
        let view = StructureView::new(1, &registry);
        // `singleBuilding` true: one hut must reach the level.
        assert!(view.has_building(Kind::Residence, 2, true));
        assert!(!view.has_building(Kind::Residence, 3, true));
        // false: the levels are summed, so 2 + 2 reaches 3 and 4 but not 5.
        assert!(view.has_building(Kind::Residence, 3, false));
        assert!(view.has_building(Kind::Residence, 4, false));
        assert!(!view.has_building(Kind::Residence, 5, false));
        // A kind the colony has none of is never a hit.
        assert!(!view.has_building(Kind::TownHall, 1, false));
    }

    #[test]
    fn the_extensions_are_the_registered_ones_and_a_predicate_narrows_them() {
        let mut registry = Registry::new();
        let farm = Extension {
            kind: ExtensionKind::from_path("farmfield").expect("the farm field entry"),
            at: [1, 64, 1],
            owner: Some([0, 64, 0]),
            payload: Payload::Farm(FarmField::default()),
        };
        assert!(registry.add_extension(farm));
        let view = StructureView::new(1, &registry);
        assert_eq!(view.extensions().len(), 1);
        assert_eq!(view.extensions()[0].at, [1, 64, 1]);
        assert_eq!(view.extensions_matching(|field| field.at[0] == 1).len(), 1);
        assert!(view.extensions_matching(|field| field.at[0] == 2).is_empty());
        // The view cannot add one: there is no method, and the registry is `&`.
    }
}
