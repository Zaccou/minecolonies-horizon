//! In which order the writes happen, and what a listener may therefore assume.
//!
//! Three flows produce the seven classes, and the order inside each one is a
//! rule, not an accident — a listener that reacts to `BuildingConstructionModEvent`
//! and reads a level is reading a value Java wrote eight lines earlier; a
//! listener that reacts to `BuildingRemovedModEvent` and looks the building up
//! by position finds nothing, because the map was replaced forty-four lines
//! earlier. Both facts are pinned here as a [`Flow`] and a [`Moment`], so they
//! can be asserted instead of remembered.
//!
//! **The completion flow can stop in the middle, and that is the interesting
//! part.** [`Moment::BuildingResolved`] is a lookup that may fail
//! (`AbstractEntityAIStructureWithWorkOrder.java:428-436` logs and skips),
//! and when it does, [`Moment::DescriptionWritten`] has already happened and
//! [`Moment::LevelWritten`] never will. So a colony can remember "a work order
//! ended here" while remembering nothing about the level — and the port keeps
//! that asymmetry (`manager_04.building_events::complete` refuses
//! `UnknownBuilding` *after* the description, and a test there says so).
//!
//! Conversely, the two one-step flows post **last**: nothing follows
//! `AddedPosted` in `addNewBuilding` and nothing follows `RemovedPosted` in
//! `removeBuilding`. So the notice is not a "about to" — it is the last line of
//! the operation, and everything the operation did is already done.

use super::classe::Classe;

/// One write of a flow. Each carries the line that performs it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: the seven writes the three flows are made of
pub enum Moment {
    /// `:398` — the player is told the hut is finished, **before** anything is
    /// recorded. The sentence itself is `manager_04::building_events::message`.
    MessageSent,
    /// `:404` / `:409` / `:414` / `:419` — the description joins the colony's
    /// ring, dated by the manager (`EventDescriptionManager.java:59`).
    DescriptionWritten,
    /// `:424` — the order leaves the manager
    /// (`AbstractBuildingStructureBuilder.java:557-561`), so a second completion
    /// can no longer find it.
    OrderRemoved,
    /// `:428` — the building is looked up in the colony. **The one moment that
    /// can fail**, and the failure stops the flow here.
    BuildingResolved,
    /// `:439-455` — the level (`onUpgradeComplete` + `setBuildingLevel`) or the
    /// teardown (`setDeconstructed`).
    LevelWritten,
    /// `:456` — `BuildingConstructionModEvent` on the bus.
    ConstructionPosted,
    /// `RegisteredStructureManager.java:615` — `BuildingAddedModEvent`, the last
    /// line of `addNewBuilding`.
    AddedPosted,
    /// `RegisteredStructureManager.java:680` — `BuildingRemovedModEvent`, the
    /// last line of `removeBuilding`.
    RemovedPosted,
}

impl Moment {
    /// The eight, in the order this module lists them.
    pub const ALL: [Moment; 8] = [
        Moment::MessageSent,
        Moment::DescriptionWritten,
        Moment::OrderRemoved,
        Moment::BuildingResolved,
        Moment::LevelWritten,
        Moment::ConstructionPosted,
        Moment::AddedPosted,
        Moment::RemovedPosted,
    ];

    /// `fichier.java:ligne` of the write.
    pub fn source(self) -> &'static str {
        match self {
            Moment::MessageSent => "AbstractEntityAIStructureWithWorkOrder.java:398",
            Moment::DescriptionWritten => "AbstractEntityAIStructureWithWorkOrder.java:404",
            Moment::OrderRemoved => "AbstractEntityAIStructureWithWorkOrder.java:424",
            Moment::BuildingResolved => "AbstractEntityAIStructureWithWorkOrder.java:428",
            Moment::LevelWritten => "AbstractEntityAIStructureWithWorkOrder.java:439-455",
            Moment::ConstructionPosted => "AbstractEntityAIStructureWithWorkOrder.java:456",
            Moment::AddedPosted => "RegisteredStructureManager.java:615",
            Moment::RemovedPosted => "RegisteredStructureManager.java:680",
        }
    }

    /// A stable name, for a log line and for a test's assertion.
    pub fn name(self) -> &'static str {
        match self {
            Moment::MessageSent => "message_sent",
            Moment::DescriptionWritten => "description_written",
            Moment::OrderRemoved => "order_removed",
            Moment::BuildingResolved => "building_resolved",
            Moment::LevelWritten => "level_written",
            Moment::ConstructionPosted => "construction_posted",
            Moment::AddedPosted => "added_posted",
            Moment::RemovedPosted => "removed_posted",
        }
    }

    /// The port's named refusal when this moment fails, if it can. The names are
    /// [`crate::manager_04::building_events::Refusal`]'s own, not new ones.
    pub fn refusal(self) -> Option<&'static str> {
        match self {
            // :429-436 logs "Finished, but missing building" and skips the rest.
            Moment::BuildingResolved => {
                Some("manager_04.building_events.refusal.unknown_building")
            }
            // The port refuses a level the record will not take
            // (`building::Refusal`); Java clamps it in silence
            // (`AbstractSchematicProvider.java:480-490`).
            Moment::LevelWritten => Some("manager_04.building_events.refusal.level"),
            Moment::MessageSent
            | Moment::DescriptionWritten
            | Moment::OrderRemoved
            | Moment::ConstructionPosted
            | Moment::AddedPosted
            | Moment::RemovedPosted => None,
        }
    }

    /// The class this moment **posts**, if it posts one.
    ///
    /// Only the three `*Posted` moments answer. `DescriptionWritten` writes one
    /// of the four records but not a *named* one — which of the four depends on
    /// the work order type, one `case` per line of `:400-422` — so the caller
    /// gets [`None`] and asks
    /// [`Kind::from_work`](crate::manager_04::building_events::Kind::from_work)
    /// instead. `MessageSent`, `OrderRemoved`, `BuildingResolved` and
    /// `LevelWritten` are steps, not events.
    pub fn produces(self) -> Option<Classe> {
        match self {
            Moment::DescriptionWritten => None,
            Moment::ConstructionPosted => Some(Classe::Construction),
            Moment::AddedPosted => Some(Classe::Added),
            Moment::RemovedPosted => Some(Classe::Removed),
            Moment::MessageSent
            | Moment::OrderRemoved
            | Moment::BuildingResolved
            | Moment::LevelWritten => None,
        }
    }
}

/// The three flows. A flow is an ordered list of [`Moment`]s.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: three Java call sites produce the seven classes
pub enum Flow {
    /// `executeSpecificCompleteActions` — build, upgrade, repair, remove.
    Completion,
    /// `addNewBuilding`.
    Addition,
    /// `removeBuilding`.
    Removal,
}

/// `AbstractEntityAIStructureWithWorkOrder.java:398 → :456`, in order.
///
/// The five lines between `MessageSent` and `ConstructionPosted` are one
/// `switch`, one `complete`, one lookup and one level write; the description is
/// the only one of them that happens *before* the order leaves.
static COMPLETION: [Moment; 6] = [
    Moment::MessageSent,
    Moment::DescriptionWritten,
    Moment::OrderRemoved,
    Moment::BuildingResolved,
    Moment::LevelWritten,
    Moment::ConstructionPosted,
];

/// `addNewBuilding`: one write.
static ADDITION: [Moment; 1] = [Moment::AddedPosted];

/// `removeBuilding`: one write.
static REMOVAL: [Moment; 1] = [Moment::RemovedPosted];

/// The refusal the port answers **before** any of these moments, because it
/// reads the order first where Java reads it at `:386`.
///
/// Java does not survive it: the order being gone makes `building.getWorkOrder()`
/// `null`, and `:375` dereferences it — an `NPE`, not a refusal.
pub const ENTRY_REFUSAL: &str = "manager_04.building_events.refusal.unknown_order";

impl Flow {
    /// The three, in Java's order of appearance.
    pub const ALL: [Flow; 3] = [Flow::Completion, Flow::Addition, Flow::Removal];

    /// The flow a class is written by. Total: the seven classes come from these
    /// three call sites and no other
    /// (`grep` for the four constructors and the three `post` calls).
    pub fn of(classe: Classe) -> Flow {
        match classe {
            Classe::Built
            | Classe::Upgraded
            | Classe::Repaired
            | Classe::Deconstructed
            | Classe::Construction => Flow::Completion,
            Classe::Added => Flow::Addition,
            Classe::Removed => Flow::Removal,
        }
    }

    /// Its steps, in order.
    pub fn steps(self) -> &'static [Moment] {
        match self {
            Flow::Completion => &COMPLETION,
            Flow::Addition => &ADDITION,
            Flow::Removal => &REMOVAL,
        }
    }

    /// How many steps it has.
    pub fn len(self) -> usize {
        self.steps().len()
    }

    /// Where a moment sits, if it belongs to this flow at all.
    pub fn index(self, moment: Moment) -> Option<usize> {
        self.steps().iter().position(|step| *step == moment)
    }

    /// The first step.
    ///
    /// # Panics
    /// Never: the three flows are non-empty literals, and a test pins it.
    pub fn first(self) -> Moment {
        self.steps()[0]
    }

    /// The last step — for two of the three flows, a `post`.
    pub fn last(self) -> Moment {
        let steps = self.steps();
        steps[steps.len() - 1]
    }

    /// What has **already happened** when a moment runs: the strict prefix.
    ///
    /// This is the question a listener asks. `Flow::Completion.before(ConstructionPosted)`
    /// contains `LevelWritten`, which is why reading a level off the record is
    /// safe there.
    pub fn before(self, moment: Moment) -> &'static [Moment] {
        match self.index(moment) {
            Some(at) => &self.steps()[..at],
            None => &[],
        }
    }

    /// What has **not happened yet**: the strict suffix.
    pub fn after(self, moment: Moment) -> &'static [Moment] {
        let steps = self.steps();
        match self.index(moment) {
            Some(at) => &steps[at + 1..],
            None => &[],
        }
    }

    /// Whether `earlier` runs before `later` in this flow. `false` as soon as
    /// either one is not part of it.
    pub fn precedes(self, earlier: Moment, later: Moment) -> bool {
        match (self.index(earlier), self.index(later)) {
            (Some(a), Some(b)) => a < b,
            _ => false,
        }
    }

    /// The one moment of this flow that can stop it, if any. Only
    /// [`Flow::Completion`] has one.
    ///
    /// Two refusals are possible there (see [`Moment::refusal`]); the lookup is
    /// the one that costs the level and keeps the description.
    pub fn stop(self) -> Option<Moment> {
        match self {
            Flow::Completion => Some(Moment::BuildingResolved),
            Flow::Addition | Flow::Removal => None,
        }
    }
}
