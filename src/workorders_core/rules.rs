//! Which hut may take an order of each class, and when an order is dropped.
//!
//! Java reference: `WorkOrderBuilding.canBuild` (`:154-165`),
//! `canBuildIgnoringDistance` (`:175-182`), `isValid` (`:201-205`),
//! `tooFarFromAnyBuilder` (`:184-193`); `WorkOrderDecoration.canBuild`
//! (`:80-83`) and `isValid` (`:99-102`); `WorkOrderPlantationField.canBuild`
//! (`:65-69`) and `isValid` (`:86-89`); `WorkOrderMiner.canBuild` (`:89-93`)
//! and `isValid` (`:110-114`); the base `isValid`, `canBeResolved` and
//! `tooFarFromAnyBuilder` (`AbstractWorkOrder.java:640-645`, `:882-890`,
//! `:899-903`).
//!
//! **Four classes, four different questions.** A hut order checks a level gate, a
//! distance and whether the builder is a builder. A decoration checks only that the
//! hut is built. A plantation field checks nothing but the class. A mine checks that
//! it is *that* miner — no `instanceof BuildingBuilder` in sight, because a mine is
//! dug by the miner that asked for it, not by whichever builder is nearest.
//!
//! **None of the three non-hut classes looks at the distance**, which is why
//! placing a decoration on the far side of the colony does not make it unbuildable
//! — it makes it a walk.
//!
//! **`isValid` is the tick's eraser.** The colony tick drops every order whose
//! `isValid` answers false, before assignment (`WorkManager.java:397-400`). The
//! base answers `true` for everything (`AbstractWorkOrder.java:642-645`) and each
//! class narrows it: a hut order needs its hut, a mine needs its miner, and a
//! decoration or a field needs a structure path — an empty one is dropped.
//!
//! **`crate::colony::Building` here is the flat record** (`kind` as a registry
//! string, position, level), not `crate::building::Building`, which is the richer
//! one with modules and a worker. The four rules read the three flat fields and
//! nothing else; [`Standing::of`] is the one place the string is turned into a
//! [`Kind`], and an unknown kind is `None` — a hut this port cannot name cannot
//! build.

use crate::building::{Kind, MAX_BUILDING_LEVEL};
use crate::colony::Building;
use crate::manager_08::work::MAX_DISTANCE;
use crate::requests::distance;

use super::class::OrderClass;
use super::order::{Order, Payload};

/// The five fields Java's `IBuilding` carries into these rules, in three.
///
/// `builder` is not here on purpose: "is a builder" is `kind == Kind::Builder`
/// for a decoration and a field, while the hut order's own rule reads the level
/// gate — two different readings of one Java `instanceof`, kept apart where Java
/// keeps them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Standing {
    /// `building.getBuildingType()`, as the registry names it.
    pub kind: Kind,
    /// `building.getPosition()` — and `getID()`, which is the same position.
    pub at: [i32; 3],
    /// `building.getBuildingLevel()`.
    pub level: i32,
}

impl Standing {
    /// A hut the port can name, or `None` for a kind outside `Kind::ALL`
    /// (`building/kind.rs:134-143`).
    pub fn of(record: &Building) -> Option<Standing> {
        Kind::from_path(&record.kind).map(|kind| Standing {
            kind,
            at: record.at,
            level: record.level,
        })
    }
}

/// `building.canBuild(order)` for the order's class.
pub fn can_build(order: &Order, hut: Standing) -> bool {
    match order.class() {
        // `building instanceof BuildingBuilder && canBuildIgnoringDistance(...)
        // && building.getPosition().distSqr(getLocation()) <= MAX_DISTANCE_SQ`
        // (`WorkOrderBuilding.java:162-164`).
        OrderClass::Building => {
            hut.kind == Kind::Builder
                && ignores_distance(order, hut)
                && distance(hut.at, order.base.at) <= MAX_DISTANCE
        }
        // `building instanceof BuildingBuilder && building.getBuildingLevel() > 0`
        // (`:82`) — a builder's hut that has not been built yet cannot place a
        // decoration, and a miner's hut is not a `BuildingBuilder`.
        OrderClass::Decoration => hut.kind == Kind::Builder && hut.level > 0,
        // `building instanceof BuildingBuilder` (`:67`), level and distance
        // unasked: a field is laid out by any builder's hut that exists.
        OrderClass::PlantationField => hut.kind == Kind::Builder,
        // `building instanceof BuildingMiner && this.minerBuilding.equals(building.getID())`
        // (`:92`): the miner that asked, and no other.
        OrderClass::Miner => match &order.payload {
            Payload::Miner { hut: mine } => hut.kind == Kind::Miner && hut.at == *mine,
            _ => false,
        },
    }
}

/// `WorkOrderBuilding.canBuildIgnoringDistance` (`:175-182`): a hut may take an
/// order above its own level only if it is already at the top level, or if the
/// order is for **its own hut** — which is what lets a builder raise itself from
/// one level to the next.
///
/// This is the same predicate as `manager_08::work::can_build_ignoring_distance`,
/// reached from a three-field [`Standing`] instead of that module's six-field
/// `Hut`; a test makes the two agree over a grid of levels and positions rather
/// than a comment claiming they do.
pub fn ignores_distance(order: &Order, hut: Standing) -> bool {
    hut.level >= order.base.target_level
        || hut.level == MAX_BUILDING_LEVEL
        || hut.at == order.base.at
}

/// `order.isValid(colony)`: whether the colony tick still keeps it
/// (`WorkManager.java:397-400`).
///
/// `huts` is the colony's building list, and the answer is always "is there a
/// building at that position" — Java never checks the *kind* here, so a stray
/// building where a hut order expects its hut keeps the order alive.
pub fn is_valid(order: &Order, huts: &[Building]) -> bool {
    let stands = |at: [i32; 3]| huts.iter().any(|hut| hut.at == at);
    match order.class() {
        // `super.isValid(colony) && getBuilding(getLocation()) != null` (`:204`).
        OrderClass::Building => stands(order.base.at),
        // `super.isValid(colony) && getStructurePath() != null && !isEmpty()`
        // (`WorkOrderDecoration.java:101`, `WorkOrderPlantationField.java:88`).
        OrderClass::Decoration | OrderClass::PlantationField => !order.path.is_empty(),
        // `super.isValid(colony) && getBuilding(minerBuilding) != null` (`:113`).
        OrderClass::Miner => match &order.payload {
            Payload::Miner { hut } => stands(*hut),
            _ => false,
        },
    }
}

/// A hut that could serve an order: a builder's hut, staffed, at a level.
///
/// Java reads these off `AbstractBuildingStructureBuilder` and its worker module
/// (`WorkManager.java:443-447`); the colony record has no worker field
/// (`colony/colonie.rs:153-157`), so the caller says whether the hut is staffed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Builder {
    /// `building.getPosition()`.
    pub at: [i32; 3],
    /// `building.getBuildingLevel()`.
    pub level: i32,
    /// `!building.getAllAssignedCitizen().isEmpty()`.
    pub staffed: bool,
}

/// `canBeResolved(colony, level)` (`AbstractWorkOrder.java:882-890`): is there a
/// **staffed** builder's hut that already reaches `level`?
///
/// The same rule for all four classes — no class overrides it — which is why it
/// takes no order.
pub fn can_be_resolved(level: i32, builders: &[Builder]) -> bool {
    builders
        .iter()
        .any(|builder| builder.staffed && builder.level >= level)
}

/// `tooFarFromAnyBuilder(colony, level)`: no staffed builder's hut is within
/// [`MAX_DISTANCE`] of the order's place.
///
/// The base class answers `false` for every order
/// (`AbstractWorkOrder.java:899-903`) and **only `WorkOrderBuilding` overrides
/// it** (`:184-193`), so a decoration, a field and a mine are never too far.
///
/// **`level` is passed and never read** — in both Java signatures (`:185`, `:900`)
/// and here. It is kept so a caller written against Java keeps its shape, and
/// because a reader who finds it gone would go looking for the rule that used it.
pub fn too_far_from_any_builder(order: &Order, _level: i32, builders: &[Builder]) -> bool {
    if order.class() != OrderClass::Building {
        return false;
    }
    // `.noneMatch(building -> building instanceof BuildingBuilder
    //   && !getAllAssignedCitizen().isEmpty()
    //   && building.getPosition().distSqr(getLocation()) <= MAX_DISTANCE_SQ)`.
    !builders
        .iter()
        .any(|builder| builder.staffed && distance(builder.at, order.base.at) <= MAX_DISTANCE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::ordre::WorkType;
    use crate::manager_08::work::{can_build_ignoring_distance, Hut};
    use crate::workorders_core::request::{Draft, HutRequest};
    use crate::workorders_core::Order;

    const HUT: [i32; 3] = [10, 64, 10];

    fn draft(path: &'static str, at: [i32; 3]) -> Draft<'static> {
        Draft {
            pack: "minecolonies".into(),
            path,
            at,
            rotation: 0,
            mirrored: false,
            current_level: 1,
        }
    }

    fn hut_order(target_is_own_hut: bool) -> Order {
        let at = if target_is_own_hut { HUT } else { [60, 64, 60] };
        Order::hut(
            WorkType::Upgrade,
            HutRequest {
                kind: Kind::Builder,
                draft: draft("minecolonies:builder1.blueprint", at),
                custom_name: "",
                parent: None,
            },
        )
        .expect("a well-formed request")
    }

    /// An upgrade of a hut standing at the top level: the order asks for
    /// [`MAX_BUILDING_LEVEL`], which is the only target for which the level gate
    /// can be seen *biting*. With a lower target the first disjunct
    /// (`builderLevel >= getTargetLevel`, `WorkOrderBuilding.java:181`) already
    /// answers yes and the gate proves nothing.
    fn top_level_order() -> Order {
        Order::hut(
            WorkType::Upgrade,
            HutRequest {
                kind: Kind::Builder,
                draft: Draft {
                    current_level: MAX_BUILDING_LEVEL - 1,
                    ..draft("minecolonies:builder1.blueprint", [60, 64, 60])
                },
                custom_name: "",
                parent: None,
            },
        )
        .expect("a well-formed request")
    }

    fn record(kind: Kind, at: [i32; 3], level: i32) -> Building {
        Building {
            kind: kind.path(),
            at,
            level,
        }
    }

    #[test]
    fn a_decoration_needs_a_builders_hut_that_has_been_built() {
        let order = Order::decoration(
            WorkType::Build,
            draft("minecolonies:decorations/well.blueprint", HUT),
            "com.minecolonies.deco.well",
        );
        assert!(can_build(&order, Standing { kind: Kind::Builder, at: [80, 64, 80], level: 1 }));
        assert!(
            !can_build(&order, Standing { kind: Kind::Builder, at: [80, 64, 80], level: 0 }),
            "a hut at level 0 has not been built (:366)"
        );
        assert!(
            !can_build(&order, Standing { kind: Kind::Miner, at: [80, 64, 80], level: 3 }),
            "a miner's hut is not a BuildingBuilder"
        );
        assert!(
            can_build(&order, Standing { kind: Kind::Builder, at: [500, 64, 500], level: 1 }),
            "a decoration has no distance rule"
        );
    }

    #[test]
    fn a_field_needs_only_a_builders_hut() {
        let order = Order::field(
            WorkType::Build,
            draft("minecolonies:fields/wheat1.blueprint", HUT),
            "com.minecolonies.field.wheat",
        );
        assert!(
            can_build(&order, Standing { kind: Kind::Builder, at: [1, 1, 1], level: 0 }),
            "a field asks no level: `building instanceof BuildingBuilder` and nothing else (:217)"
        );
        assert!(!can_build(&order, Standing { kind: Kind::Miner, at: [1, 1, 1], level: 3 }));
        assert!(
            can_build(&order, Standing { kind: Kind::Builder, at: [900, 64, 900], level: 1 }),
            "and no distance"
        );
    }

    #[test]
    fn a_mine_is_taken_only_by_its_own_miner() {
        let order = Order::mine(
            draft("minecolonies:mines/mine.blueprint", HUT),
            "com.minecolonies.mine",
            [20, 64, 20],
        );
        assert!(can_build(&order, Standing { kind: Kind::Miner, at: [20, 64, 20], level: 1 }));
        assert!(
            !can_build(&order, Standing { kind: Kind::Miner, at: [21, 64, 20], level: 5 }),
            "another miner is another miner"
        );
        assert!(
            !can_build(&order, Standing { kind: Kind::Builder, at: [20, 64, 20], level: 5 }),
            "a builder does not dig a shaft"
        );
    }

    #[test]
    fn a_hut_order_needs_a_builder_within_a_hundred_blocks() {
        let order = hut_order(false); // asks for level 2 at [60,64,60]
        assert!(can_build(&order, Standing { kind: Kind::Builder, at: HUT, level: 2 }));
        assert!(
            !can_build(&order, Standing { kind: Kind::Builder, at: HUT, level: 1 }),
            "a level-1 hut cannot raise another hut to level 2"
        );
        assert!(
            !can_build(&order, Standing { kind: Kind::Builder, at: [60, 64, 200], level: 5 }),
            "200 blocks away is past the 100-block reach"
        );
        assert!(can_build(&order, Standing { kind: Kind::Builder, at: [60, 64, 159], level: 5 }));
    }

    #[test]
    fn the_level_gate_agrees_with_the_assignments_copy_of_it() {
        let order = hut_order(false);
        for level in 0..=6 {
            for at in [HUT, [60, 64, 60], [300, 64, 300]] {
                let hut = Hut {
                    at,
                    level,
                    builder: true,
                    staffed: true,
                    busy: false,
                    manual: false,
                };
                assert_eq!(
                    ignores_distance(&order, Standing { kind: Kind::Builder, at, level }),
                    can_build_ignoring_distance(&order.base, &hut),
                    "level {level} at {at:?}"
                );
            }
        }
    }

    #[test]
    fn a_builder_raising_its_own_hut_ignores_the_level_gate() {
        let order = hut_order(true); // the order stands on the hut itself
        assert!(ignores_distance(&order, Standing { kind: Kind::Builder, at: HUT, level: 1 }));
        assert!(
            can_build(&order, Standing { kind: Kind::Builder, at: HUT, level: 1 }),
            "`builderLocation.equals(getLocation())` (:181)"
        );
        // ... and so does a hut already at the top level, wherever the order is.
        // The order aims at the top level on purpose: for a level-2 order a hut at
        // level 4 passes `builderLevel >= getTargetLevel` (`:181`) and says nothing
        // about the gate.
        let elsewhere = top_level_order();
        assert_eq!(elsewhere.base.target_level, MAX_BUILDING_LEVEL);
        assert!(ignores_distance(&elsewhere, Standing {
            kind: Kind::Builder,
            at: HUT,
            level: MAX_BUILDING_LEVEL
        }));
        assert!(
            !ignores_distance(&elsewhere, Standing {
                kind: Kind::Builder,
                at: HUT,
                level: MAX_BUILDING_LEVEL - 1
            }),
            "a level-4 hut cannot raise a level-5 one from across the colony (:181)"
        );
    }

    #[test]
    fn a_hut_order_is_dropped_when_its_hut_is_gone() {
        let order = hut_order(true);
        assert!(is_valid(&order, &[record(Kind::Builder, HUT, 1)]));
        assert!(!is_valid(&order, &[]));
        assert!(
            is_valid(&order, &[record(Kind::Miner, HUT, 1)]),
            "Java asks `getBuilding(location) != null`, not its kind (:204)"
        );
    }

    #[test]
    fn a_decoration_or_a_field_without_a_path_is_dropped() {
        let no_path = draft("", HUT);        let decoration = Order::decoration(WorkType::Build, no_path, "com.minecolonies.deco");
        assert!(!is_valid(&decoration, &[]));
        let field = Order::field(WorkType::Build, no_path, "com.minecolonies.field");
        assert!(!is_valid(&field, &[]));
        assert!(is_valid(
            &Order::decoration(
                WorkType::Build,
                draft("minecolonies:decorations/well.blueprint", HUT),
                "com.minecolonies.deco"
            ),
            &[]
        ));
    }

    #[test]
    fn a_mine_order_is_dropped_when_its_miner_hut_is_gone() {
        let order = Order::mine(
            draft("minecolonies:mines/mine.blueprint", HUT),
            "com.minecolonies.mine",
            [20, 64, 20],
        );
        assert!(!is_valid(&order, &[record(Kind::Miner, HUT, 1)]));
        assert!(is_valid(&order, &[record(Kind::Miner, [20, 64, 20], 1)]));
    }

    #[test]
    fn a_staffed_builder_that_reaches_the_level_can_resolve_an_order() {
        let staffed = Builder { at: HUT, level: 3, staffed: true };
        let empty = Builder { at: [20, 64, 20], level: 5, staffed: false };
        assert!(can_be_resolved(3, &[staffed]));
        assert!(!can_be_resolved(4, &[staffed]));
        assert!(
            !can_be_resolved(1, &[empty]),
            "an unstaffed hut resolves nothing (`!getAllAssignedCitizen().isEmpty()`, :889)"
        );
        assert!(!can_be_resolved(1, &[]));
    }

    #[test]
    fn too_far_from_any_builder_is_only_a_hut_orders_question() {
        let order = hut_order(false); // at [60,64,60]
        let near = Builder { at: HUT, level: 1, staffed: true };
        let far = Builder { at: [60, 64, 400], level: 1, staffed: true };
        let silent = Builder { at: HUT, level: 1, staffed: false };
        assert!(!too_far_from_any_builder(&order, 2, &[near]));
        assert!(too_far_from_any_builder(&order, 2, &[far]));
        assert!(too_far_from_any_builder(&order, 2, &[silent]));
        assert!(too_far_from_any_builder(&order, 2, &[]));

        let decoration = Order::decoration(
            WorkType::Build,
            draft("minecolonies:decorations/well.blueprint", HUT),
            "com.minecolonies.deco.well",
        );
        assert!(
            !too_far_from_any_builder(&decoration, 2, &[]),
            "the base class answers false for the three others (:899-903)"
        );
    }

    #[test]
    fn a_hut_the_port_cannot_name_stands_for_no_rule() {
        let unknown = Building {
            kind: "minecolonies:hut_of_the_future".into(),
            at: HUT,
            level: 1,
        };
        assert_eq!(Standing::of(&unknown), None);
        assert_eq!(
            Standing::of(&record(Kind::Builder, HUT, 2)),
            Some(Standing { kind: Kind::Builder, at: HUT, level: 2 })
        );
        let bare = Building {
            kind: "builder".into(),
            at: HUT,
            level: 2,
        };
        assert!(Standing::of(&bare).is_some(), "a namespace-less path reads too");
    }
}
