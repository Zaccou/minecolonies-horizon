//! The heart of the buildings: what every hut carries besides its kind, its level
//! and its place, and the three states of a hut that is being worked.
//!
//! Java reference: `core/colony/buildings/` — **8 files, 4 472 lines**:
//! `AbstractBuilding` (2 150), `AbstractBuildingContainer` (229),
//! `AbstractBuildingGuards` (815), `AbstractBuildingStructureBuilder` (572),
//! `AbstractSchematicProvider` (585), `BuildingMysticalSite` (68),
//! `DefaultBuildingInstance` (48) and `package-info` (5).
//!
//! # What was already there
//!
//! Four of the eight files — and the whole of the brief's checklist — are ported,
//! and this module adds **no second truth** to them:
//!
//! | The brief asks for | Where it is |
//! | --- | --- |
//! | the registration, the 54 kinds | `crate::building::Kind`, `crate::colony_buildings` |
//! | the levels and what they cost | `crate::building::Building`, `crate::building::CostTable` |
//! | the place: box, parent, town hall | `crate::building::{Site, Footprint, Standing}` |
//! | the assigned worker | `crate::building::Building::{hire, fire}` |
//! | going up, and what refuses it | `crate::building::behaviour::{amelioration, pose}` |
//! | taking down, and what comes back | `crate::building::behaviour::casse` |
//! | the max level of a kind | `crate::building::behaviour::max_level` (`DefaultBuildingInstance`, `BuildingMysticalSite`) |
//!
//! That is `AbstractBuilding`, `AbstractSchematicProvider`,
//! `DefaultBuildingInstance` and `BuildingMysticalSite` — the four files the mission
//! calls covered, and they are.
//!
//! # What is here, because nothing else had it
//!
//! | File | Java | Question |
//! | --- | --- | --- |
//! | [`container`] | `AbstractBuildingContainer` (229) | which racks belong to a hut, where it stands in the pickup queue, what its worker keeps |
//! | [`guards`] | `AbstractBuildingGuards` (815) | the post, the patrol ring and its timer, the mine, the rally leash, the three bonuses |
//! | [`builder_state`] | `AbstractBuildingStructureBuilder` (572) | where the builder stopped, the fluids still to drain, which work order it holds |
//!
//! The three are **state a hut owns and rules over numbers** — no world, no clock,
//! no file, like every other model module here. Each is a record a caller keeps
//! beside a [`crate::building::Building`] and saves by merging compounds, so a hut is
//! still one building and not four.
//!
//! **A delivery, not a second model.** `interact`-time code already reads some of
//! these numbers from elsewhere: `crate::ai::facts::BuildingFacts.pickup_priority`
//! is fed by a world read (`src/ai/facts.rs:361-363`), and
//! `crate::entity_ai::guard` takes `patrol_point` as a fact. [`container::PickUpPriority`]
//! and [`guards::Guard`] are the model those facts should be read *from*; the wiring
//! that swaps one for the other is the orchestrator's, not this module's, and
//! `RAPPORT.md` names the two call sites.
//!
//! # What is not here
//!
//! No GUI, no packet, no tile entity, no capability, no requests. `MANQUANT.md`
//! lists each gap with what it costs and what a caller still has to do.

pub mod builder_state;
pub mod container;
pub mod guards;
mod nbt;

pub use builder_state::{
    Builder, COUNT_TO_STORE_POS, Fluids, Progress, ProgressStage, Step, WorkOrderRef,
};
pub use container::{
    Container, Containers, Kept, PICK_UP_PRIORITY_DEFAULT, PICK_UP_PRIORITY_MAX, PickUpPriority,
};
pub use guards::{
    BONUS_HEALTH_PER_LEVEL, BASE_VISION_RANGE, Guard, PATROL_BASE_DIST, PATROL_DISTANCE,
    RALLY_LEASH, Rally, VISION_RANGE_PER_LEVEL, bonus_health, bonus_vision, patrol_distance,
};

/// Why an operation on a hut's own state was refused, named.
///
/// Every variant is a rule Java states or a place Java throws, and each says which
/// on its variant. A variant is **not** a `lang` key: those live in `assets/`,
/// which this module does not own.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// A mine was assigned to a guard hut and no **miner's** hut stands there.
    /// Java tests `instanceof BuildingMiner` and silently keeps the old mine
    /// (`AbstractBuildingGuards.java:506-521`); the port names the position.
    NotAMine { at: [i32; 3] },
    /// A patrol point was asked for on a hut nobody works. Java calls `.next()` on
    /// an empty list and throws `NoSuchElementException`
    /// (`AbstractBuildingGuards.java:416`).
    NoGuardAssigned,
    /// A saved progress stage is not one of the ten values. Java reads
    /// `BuildingProgressStage.values()[ordinal]` and throws
    /// `ArrayIndexOutOfBoundsException` out of `deserializeNBT`
    /// (`AbstractBuildingStructureBuilder.java:217`), which
    /// `Colony.loadColony` answers by dropping the colony.
    UnknownProgressStage { ordinal: i32 },
    /// A progress position was given no stage. Java's `setProgressPos` accepts a
    /// `null` stage and its `serializeNBT` then throws on `progressStage.ordinal()`
    /// (`AbstractBuildingStructureBuilder.java:249`).
    ProgressWithoutStage { at: [i32; 3] },
    /// No work order answers the id the hut holds — cancelled, finished, or never
    /// there. Java's `getWorkOrder` returns `null` and resets the id
    /// (`AbstractBuildingStructureBuilder.java:523-527`).
    NoWorkOrder { id: i32 },
    /// The order exists and is claimed by another hut, so this one may not work or
    /// finish it (`AbstractBuildingStructureBuilder.java:528-533`).
    OrderNotMine {
        id: i32,
        claimed_by: Option<[i32; 3]>,
    },
}

impl Refusal {
    /// A stable name for logs and tests, namespaced like a registry entry so it can
    /// never be mistaken for a player-facing sentence.
    pub fn name(&self) -> &'static str {
        match self {
            Self::NotAMine { .. } => "buildings_core.refusal.not_a_mine",
            Self::NoGuardAssigned => "buildings_core.refusal.no_guard_assigned",
            Self::UnknownProgressStage { .. } => "buildings_core.refusal.unknown_progress_stage",
            Self::ProgressWithoutStage { .. } => "buildings_core.refusal.progress_without_stage",
            Self::NoWorkOrder { .. } => "buildings_core.refusal.no_work_order",
            Self::OrderNotMine { .. } => "buildings_core.refusal.order_not_mine",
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
    fn every_refusal_has_its_own_name() {
        let at = [1, 2, 3];
        let all = [
            Refusal::NotAMine { at },
            Refusal::NoGuardAssigned,
            Refusal::UnknownProgressStage { ordinal: 11 },
            Refusal::ProgressWithoutStage { at },
            Refusal::NoWorkOrder { id: 4 },
            Refusal::OrderNotMine {
                id: 5,
                claimed_by: Some(at),
            },
        ];
        for (index, refusal) in all.iter().enumerate() {
            assert!(refusal.name().starts_with("buildings_core.refusal."));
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

    #[test]
    fn the_three_bonuses_and_the_leash_are_the_numbers_the_doc_quotes() {
        // The four constants of AbstractBuildingGuards.java:97-112, and the one
        // from IGuardBuilding.java:15, as one reading.
        assert_eq!(PATROL_BASE_DIST, 50);
        assert_eq!(PATROL_DISTANCE, 30);
        assert_eq!(BONUS_HEALTH_PER_LEVEL, 2);
        assert_eq!(VISION_RANGE_PER_LEVEL, 3);
        assert_eq!(BASE_VISION_RANGE, 15);
        assert_eq!(patrol_distance(5), 200);
        assert_eq!(bonus_health(5), 10);
        assert_eq!(bonus_vision(5), 30);
        assert_eq!(RALLY_LEASH, 500);
        // The dirty-write threshold of AbstractBuildingStructureBuilder.java:51.
        assert_eq!(COUNT_TO_STORE_POS, 50);
        // The pickup scale's default and ceiling
        // (AbstractBuildingContainer.java:61, AbstractDeliverymanRequestable.java:15).
        assert_eq!(PICK_UP_PRIORITY_DEFAULT, 5);
        assert_eq!(PICK_UP_PRIORITY_MAX, 10);
    }
}
