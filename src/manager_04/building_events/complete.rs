//! What happens when a builder's order ends: the sentence, the record, the
//! order, the level, the list, the bus — in Java's order, with named refusals.
//!
//! Java reference: `core/entity/ai/workers/AbstractEntityAIStructureWithWorkOrder.java:373-461`
//! (`executeSpecificCompleteActions`, the whole of it), `core/colony/buildings/AbstractBuildingStructureBuilder.java:521-561`
//! (`getWorkOrder`, `complete`), `core/colony/workorders/AbstractWorkOrder.java:852-870`
//! (`onCompleted`) and `WorkManager.java:94-118` (`removeWorkOrder`),
//! `core/colony/buildings/AbstractBuilding.java:939-975` (`onUpgradeComplete`),
//! `core/colony/buildings/AbstractSchematicProvider.java:136-145` (`setDeconstructed`)
//! and `api/colony/buildings/IBuilding.java:460-467` (what a finished level unlocks).
//!
//! **The sequence, and why the order of it is the rule.** Java's method is ten
//! lines of writes that only make sense in place:
//!
//! | # | Java | What it means |
//! | --- | --- | --- |
//! | 1 | `:398` | the player's message is built **first** |
//! | 2 | `:404`/`:409`/`:414`/`:419` | one description, level from the type |
//! | 3 | `:424` → `AbstractWorkOrder.java:857` | the order leaves the manager |
//! | 4 | `:428-436` | **then** the building is looked up; missing is a log line |
//! | 5 | `:439-455` | the level write, or the teardown |
//! | 6 | `:456` | the bus event, only for a `WorkOrderBuilding` |
//!
//! Steps 2 and 4 are the interesting pair: a colony whose building record was
//! lost still **remembers** that a build finished there (step 2) and writes no
//! level (step 4 refused). [`complete`] keeps that, so [`Refusal::UnknownBuilding`]
//! is a refusal that arrives *after* a write — Java's own asymmetry, named here
//! rather than tidied away.
//!
//! **Step 3 is where a replay dies, and that is Java's own guarantee.** The order
//! is removed from the manager (`WorkManager.java:110`), so a second completion
//! asks for an id the colony no longer holds — [`Refusal::UnknownOrder`]. Java
//! would dereference `null` two lines later (`:375` compares against
//! `building.getWorkOrder()`, `AbstractBuildingStructureBuilder.java:559` calls
//! `onCompleted` on it); the port says which id instead of crashing.
//!
//! **What a finished level unlocks, exactly** — `onUpgradeComplete`
//! (`AbstractBuilding.java:939-975`) is seven writes and only three are port-able:
//!
//! * `isBuilt = true` (`:951`) — with the level, this is
//!   `canAssignCitizens()` = `level > 0 && isBuilt` (`IBuilding.java:464-467`), the
//!   hut's worker slot: **false before a `BUILD`, true after**;
//! * `setBuildingLevel(newLevel)` (`:449`, and the same call inside
//!   `AbstractSchematicProvider.java:562` when the schematic carried it);
//! * `getClaimRadius(newLevel)` (`:945`) — ported already, in
//!   [`crate::colony_buildings::claim_radius`], and reported by [`Unlock::claim_radius`]
//!   because Java re-claims chunks with it. **Not ported**: the claim itself, the
//!   construction tape, the stuck tool requests, the `IBuildingEventsModule`
//!   callbacks, `checkAutoStartResearch` and
//!   `serverBuildingManager.onBuildingUpgradeComplete` (`:943-970`) — [`MANQUANT.md`](MANQUANT) §2.
//!
//! **The level write is conditional in Java, and the port writes it always.**
//! `:441-450` calls `onUpgradeComplete` and `setBuildingLevel` only when the hut's tile
//! entity exists **and** `((IBlueprintDataProviderBE) te).getSchematicName().isEmpty()` —
//! "normally levels are done through the schematic data, but in case it is missing we do it
//! manually here". The port has no tile entity and no schematic name, so
//! `site.complete(order.target_level)` runs unconditionally: where a blueprint carried a
//! level of its own, Java keeps it and the port overwrites it with `getTargetLevel()`.
//! Named in [`MANQUANT.md`](MANQUANT) §9 instead of guessed.
//!
//! **Java returns before any of this when the order carries no blueprint** (`:375-383`),
//! after completing the hut once as a "fix for bad structures"; `crate::colony::WorkOrder`
//! has no blueprint field, so that early-out has no input here — [`MANQUANT.md`](MANQUANT) §10.
//! The last line, `building.resetNeededResources()` (`:460`), is the request module's and is
//! not called: [`MANQUANT.md`](MANQUANT) §11.
//!
//! **The teardown is one flag, not a removal.** `REMOVE` calls
//! `setDeconstructed()` (`:453` → `AbstractSchematicProvider.java:142-145`), which
//! sets a boolean and changes no level; the hut leaves the colony when the player
//! picks it up, which is [`crate::building::behaviour::casse::demolish`] and not
//! this module. So [`Unlock::claim_radius`] is `None` for a teardown: Java claims
//! no chunks there (`:452-454` has no `claimBuildingChunks`; the unclaim lives in
//! `onDestroyed`, `AbstractBuilding.java:429`, which `setDeconstructed` never calls).
//!
//! **The colony's light list is written here for a reason that is measurable.**
//! `crate::persistence::workshop::check_identity` refuses a colony whose light
//! list disagrees with the records, so a completion that raised the record and
//! left `Colony::buildings` behind would cost the whole save on the next write.

use crate::building::{self, Stage};
use crate::colony::{Colony, OrderRefusal, OrderState, WorkOrder};
use crate::events::{ColonieEvent, EventBus, EventId, Refusal as BusRefusal};
use crate::manager_04::events::{Description, Events};

use super::message::{Builder, Message};
use super::Kind;

/// Why a completion did not happen, or did not finish happening — named.
///
/// Every name is namespaced like the refusals of [`crate::manager_04::events`],
/// so it can never be mistaken for a sentence a player reads.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: five ways a completion stops, closed on purpose
pub enum Refusal {
    /// No order of that id is live in the colony, so there is nothing to
    /// complete. **The replay refusal**: the order left the manager at
    /// `WorkManager.java:110`, and a second completion finds nobody home.
    UnknownOrder { id: i32 },
    /// The order exists and nobody claimed it. Java reaches this state by
    /// dereferencing a work order the hut never held
    /// (`AbstractBuildingStructureBuilder.java:521-534` answers `null` and
    /// `:559` calls it); the port refuses by name, **before any write**.
    OrderNotClaimed { id: i32 },
    /// The record handed in is not the hut the order names. Java cannot express
    /// this call — it looks the building up *by the order's position*
    /// (`AbstractEntityAIStructureWithWorkOrder.java:428`) — so this check is the
    /// port's own, and it exists so a caller cannot write a level onto the wrong
    /// hut.
    WrongSite {
        ordered: [i32; 3],
        handed: [i32; 3],
    },
    /// The colony holds no building at the order's position (`:429-436`). **Arrives
    /// after the description** and after the order left, exactly as in Java; the
    /// test named after this pins the order.
    UnknownBuilding { at: [i32; 3] },
    /// The level the completion would write is not one the record accepts
    /// (`crate::building::Building::complete`, `src/building/instance.rs:236-245`).
    /// Java **ignores** a level above the maximum — `setBuildingLevel` returns without
    /// writing (`AbstractSchematicProvider.java:480-490`, the `if (level >
    /// getMaxBuildingLevel()) return;` at `:482-485`) — where the port refuses by name.
    /// Named rather than silent: a caller that fed the order a level the hut cannot hold
    /// has a bug, and Java's answer hides it.
    Level(building::Refusal),
}

impl Refusal {
    /// A stable name, for a log line and a test's assertion.
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::UnknownOrder { .. } => "manager_04.building_events.refusal.unknown_order",
            Refusal::OrderNotClaimed { .. } => "manager_04.building_events.refusal.order_not_claimed",
            Refusal::WrongSite { .. } => "manager_04.building_events.refusal.wrong_site",
            Refusal::UnknownBuilding { .. } => "manager_04.building_events.refusal.unknown_building",
            Refusal::Level(_) => "manager_04.building_events.refusal.level",
        }
    }

    /// The position or the id this refusal is about, for a caller that wants to
    /// report it without matching again.
    pub fn subject(&self) -> RefusalSubject {
        match self {
            Refusal::UnknownOrder { id } | Refusal::OrderNotClaimed { id } => {
                RefusalSubject::Order(*id)
            }
            Refusal::WrongSite { ordered, .. } => RefusalSubject::At(*ordered),
            Refusal::UnknownBuilding { at } => RefusalSubject::At(*at),
            Refusal::Level(building::Refusal::LevelAboveMax { level })
            | Refusal::Level(building::Refusal::LevelOutOfRange { level }) => {
                RefusalSubject::Level(*level)
            }
            Refusal::Level(_) => RefusalSubject::Building,
        }
    }
}

/// What a [`Refusal`] is about, cut to the three kinds of subject the port has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: three subjects, one per family of refusal
pub enum RefusalSubject {
    Order(i32),
    At([i32; 3]),
    Level(i32),
    /// A building-level refusal that names no number.
    Building,
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// What a completion left the hut able to do — the part of
/// `onUpgradeComplete` a port without a world can state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the four facts the next systems read
pub struct Unlock {
    /// The level the hut answers to from now on (`:449`).
    pub level: i32,
    /// How far the hut got (`crate::building::Stage`): `Built` after a build, an
    /// upgrade or a repair, `Deconstructed` after a removal (`:453`).
    pub stage: Stage,
    /// `canAssignCitizens()` (`IBuilding.java:464-467`): `level > 0 && isBuilt`.
    /// **This is the unlock a build gives** — false on a construction site, true
    /// once the builder has finished.
    pub assignable: bool,
    /// `getClaimRadius(newLevel)` (`:945`), the radius Java re-claims chunks
    /// with — `None` for a teardown, which claims nothing.
    ///
    /// Read through [`crate::colony_buildings::claim_radius`], which already
    /// carries all five per-kind overrides; the barracks answers its **floor** of
    /// 2 there and [`crate::colony_buildings::barracks_claim_radius`] answers the
    /// truth when the towers' levels are known.
    pub claim_radius: Option<i32>,
}

/// Where the `BuildingConstructionModEvent` went (`:456`).
///
/// No `Eq`: it holds a [`ColonieEvent`], whose payload carries a `Compound`
/// (`src/events/payload.rs:190`), and a compound is only `PartialEq`.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: posted, refused, or handed back
pub enum Post {
    /// The bus carried it; `called` is how many subscribers were visited.
    Delivered { event: EventId, called: usize },
    /// The bus refused it, named. Java's `post` cannot fail
    /// (`DefaultEventBus.java:40-44` recurses instead), so this is the port's own.
    Refused { refusal: BusRefusal },
    /// No bus was given: the caller posts the event itself.
    Unposted { event: ColonieEvent },
}

/// Everything one completion produced, so a caller can save, send and report
/// without repeating a rule.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: the six writes of :398-456
pub struct Finished {
    /// Which of the four descriptions this was.
    pub kind: Kind,
    /// The description as the ring keeps it — with the day the ring stamped
    /// (`EventDescriptionManager.java:59`), which is why it is the copy read back
    /// from [`Events`] and not the one handed in.
    pub description: Description,
    /// The description the cap evicted, if the ring was full
    /// (`MAX_COLONY_EVENTS`, `:55-58`).
    pub evicted: Option<Description>,
    /// The sentence for the player.
    pub message: Message,
    /// What the hut can do now.
    pub unlock: Unlock,
    /// What the bus did with `BuildingConstructionModEvent`.
    pub post: Post,
}

/// `executeSpecificCompleteActions` (`:373-461`), for one finished order.
///
/// * `colony` — the colony: its orders, its light building list, its centre.
/// * `events` — the colony's event ring ([`Events`]), which the description goes
///   into.
/// * `site` — the record of the hut being built, upgraded, repaired or taken
///   down. It must stand at the order's position ([`Refusal::WrongSite`]).
/// * `order_id` — the order the builder's hut holds (`:386`).
/// * `builder` — the builder's own hut and its worker, read by the message
///   (`EntityAIStructureBuilder.java:296-333`).
/// * `bus` — the colony's bus, or `None` to have the event handed back.
///
/// **One description per call, and no call without an order.** Nothing here
/// deduplicates: the order's absence *is* the deduplication (step 3 of the
/// sequence), which is why a replay answers [`Refusal::UnknownOrder`] and writes
/// nothing.
pub fn complete(
    colony: &mut Colony,
    events: &mut Events,
    site: &mut building::Building,
    order_id: i32,
    builder: &Builder,
    bus: Option<&EventBus>,
) -> Result<Finished, Refusal> {
    // 1. `final IWorkOrder wo = building.getWorkOrder();` (`:386`) — the order the
    //    builder's hut holds, out of the colony's manager. Absent is the replay.
    let order: WorkOrder = colony
        .order(order_id)
        .cloned()
        .ok_or(Refusal::UnknownOrder { id: order_id })?;

    // 2. A hut that never claimed the order cannot finish it
    //    (`AbstractBuildingStructureBuilder.java:521-534`: `getWorkOrder` answers
    //    null unless `wo.getClaimedBy().equals(getID())`).
    if !matches!(order.state, OrderState::Claimed { .. }) {
        return Err(Refusal::OrderNotClaimed { id: order_id });
    }

    // 3. `colony.getServerBuildingManager().getBuilding(wo.getLocation())` (`:428`)
    //    names the hut by *position*; a caller who hands another record would
    //    write a level onto the wrong hut, which Java cannot even express.
    if site.at() != order.at {
        return Err(Refusal::WrongSite {
            ordered: order.at,
            handed: site.at(),
        });
    }

    let kind = Kind::from_work(order.work);
    let level = kind.level(&order, site.level());

    // 4. `sendCompletionMessage(wo)` (`:398`), before the record and before the
    //    order leaves — the manual-suffix scan still sees the finished order.
    let message = Message::completion(colony, &order, kind, builder);

    // 5. `addEventDescription(new Building…Event(wo.getLocation(), name, …))`
    //    (`:404`, `:409`, `:414`, `:419`) — the name is `wo.getTranslationKey()`
    //    (`:397`), which the port carries as `WorkOrder::building`
    //    (`src/colony/ordre.rs:118-120`).
    let description = Description::new(kind.ring())
        .with_position(order.at)
        .with_subject(&order.building)
        .with_level(level);
    let evicted = events.push(description.clone());
    // `push` stamps the colony's day (`EventDescriptionManager.java:59`), so the
    // copy handed back is the one the ring kept, not the one built a line above.
    let description = match events.descriptions().last() {
        Some(kept) => kept.clone(),
        None => description,
    };

    // 6. `building.complete(worker.getCitizenData())` (`:424`), which is
    //    `getWorkOrder().onCompleted(colony, citizen)` then `setWorkOrder(null)`
    //    (`AbstractBuildingStructureBuilder.java:557-561`), and `onCompleted`
    //    removes the order (`AbstractWorkOrder.java:857` → `WorkManager.java:94-118`).
    colony
        .finish_order(order_id)
        .map_err(|refused| match refused {
            // Checked at step 2, so only the "somebody else took it" arm can be
            // reached by a caller that mutated the colony in between.
            OrderRefusal::Unknown { id } => Refusal::UnknownOrder { id },
            OrderRefusal::Transition(_) | OrderRefusal::Denied(_) => {
                Refusal::OrderNotClaimed { id: order_id }
            }
        })?;

    // 7. `final IBuilding building = …getBuilding(wo.getLocation()); if (building == null)`
    //    (`:428-436`): a log line, no level write, no bus post — and the
    //    description of step 5 stays, which is Java's order and not an accident.
    if colony.building_at(order.at).is_none() {
        return Err(Refusal::UnknownBuilding { at: order.at });
    }

    // 8. The two arms of `switch (wo.getWorkOrderType())` (`:439-455`). Java's first arm
    //    is guarded by `te instanceof AbstractTileEntityColonyBuilding &&
    //    getSchematicName().isEmpty()` (`:446`); the port has neither and completes
    //    unconditionally — `MANQUANT.md` §9.
    let unlock = if kind.takes_down() {
        // `building.setDeconstructed()` (`:453`): one flag, no level change
        // (`AbstractSchematicProvider.java:136-145`).
        site.deconstruct();
        Unlock {
            level: site.level(),
            stage: site.stage(),
            assignable: site.can_assign_citizens(),
            claim_radius: None,
        }
    } else {
        // `building.onUpgradeComplete(wo.getBlueprint(), wo.getTargetLevel())` and
        // `building.setBuildingLevel(wo.getTargetLevel())` (`:448-449`).
        site.complete(order.target_level).map_err(Refusal::Level)?;
        let level = site.level();
        follow_level(colony, site.at(), level);
        Unlock {
            level,
            stage: site.stage(),
            assignable: site.can_assign_citizens(),
            claim_radius: Some(crate::colony_buildings::claim_radius(site.kind(), level)),
        }
    };

    // 9. `post(new BuildingConstructionModEvent(building, workOrderBuilding))`
    //    (`:456`) — only inside the `WorkOrderBuilding` branch in Java, which the
    //    port cannot test because `crate::colony::WorkOrder` does not say whether
    //    it is a building or a decoration (`MANQUANT.md` §1).
    let mut event = ColonieEvent::BuildingConstruction {
        id: EventId::UNASSIGNED,
        colony: colony.id,
        building: order.at,
        work_order: order,
    };
    let post = match bus {
        None => Post::Unposted { event },
        Some(bus) => match bus.post(&mut event) {
            Ok(delivery) => Post::Delivered {
                event: delivery.event,
                called: delivery.called.len(),
            },
            Err(refusal) => Post::Refused { refusal },
        },
    };

    Ok(Finished {
        kind,
        description,
        evicted,
        message,
        unlock,
        post,
    })
}

/// The colony's light list follows the record: same position, same level.
///
/// Not a Java line — Java has one list — but the port has two, and
/// `crate::persistence::workshop::check_identity` refuses a colony where they
/// disagree, which turns "forget to update the mirror" into "lose the save".
fn follow_level(colony: &mut Colony, at: [i32; 3], level: i32) {
    if let Some(entry) = colony.buildings.iter_mut().find(|entry| entry.at == at) {
        entry.level = level;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::WorkType;
    use crate::events::Topic;
    use crate::manager_04::events::{Events, Kind as RingKind, MAX_COLONY_EVENTS};

    use super::super::message::{KEY_BUILD_COMPLETE, KEY_REPAIR_COMPLETE, KEY_REMOVAL_COMPLETE};
    use super::super::Worker;

    const HALL: [i32; 3] = [0, 64, 0];
    const HUT: [i32; 3] = [8, 64, 8];
    const SITE: [i32; 3] = [32, 64, 0];

    /// A colony with a town hall, a builder's hut and one site at `level`,
    /// plus the order a builder holds for it.
    fn scene(
        work: WorkType,
        standing: i32,
        target: i32,
    ) -> (Colony, building::Building, i32) {
        let mut colony = Colony::new(3, "Village", "minecraft:overworld", HALL, 1);
        colony
            .buildings
            .push(crate::colony::Building::new("townhall", HALL, 1));
        colony
            .buildings
            .push(crate::colony::Building::new("builder", HUT, 1));
        colony
            .buildings
            .push(crate::colony::Building::new("farmer", SITE, standing));
        let mut site = building::Building::new(building::Kind::Farmer, SITE);
        if standing > 0 {
            site.complete(standing).expect("a standing level");
        }
        let id = colony.place_order("minecolonies:farmer", SITE, work, target);
        colony.orders[0].claim(HUT).expect("the builder hut takes it");
        (colony, site, id)
    }

    fn builder() -> Builder {
        Builder {
            hut: HUT,
            manual: false,
            worker: Some(Worker {
                job_key: "com.minecolonies.coremod.job.builder".to_owned(),
                name: "Bob".to_owned(),
            }),
        }
    }

    fn subscribed() -> EventBus {
        let mut bus = EventBus::new();
        bus.subscribe(Topic::BuildingConstruction, "watcher", |_, _| Ok(()));
        bus
    }

    #[test]
    fn a_finished_build_records_one_event_and_the_colony_list_sees_it() {
        let (mut colony, mut site, id) = scene(WorkType::Build, 0, 1);
        let mut events = Events::at_day(4);
        let bus = subscribed();

        // Before: a construction site claims no worker (`IBuilding.java:464-467`).
        assert!(!site.can_assign_citizens());
        assert_eq!(site.stage(), Stage::Unbuilt);

        let finished = complete(&mut colony, &mut events, &mut site, id, &builder(), Some(&bus))
            .expect("a build finishes");

        // 1. One description, of the right type, at the level the constructor
        //    hardcodes (`BuildingBuiltEvent.java:36`).
        assert_eq!(finished.kind, Kind::Built);
        assert_eq!(events.len(), 1, "one completion, one event");
        let kept = events.descriptions().next().expect("one description");
        assert_eq!(kept.kind, RingKind::BuildingBuilt, "ModColonyEventDescriptionTypeInitializer.java:32");
        assert_eq!(kept.at, SITE, "wo.getLocation()");
        assert_eq!(kept.subject, "minecolonies:farmer");
        assert_eq!(kept.level, 1, "BuildingBuiltEvent.java:36 writes 1, not the order's level");
        assert_eq!(kept.day, 4, "the ring stamps the colony's day, EventDescriptionManager.java:59");
        assert!(!kept.summarised, "all four say super(false, …), :36");
        assert_eq!(finished.evicted, None);
        assert_eq!(finished.description, kept.clone());

        // 2. The hut can now hold a worker — the unlock a build gives.
        assert_eq!(site.stage(), Stage::Built);
        assert_eq!(site.level(), 1);
        assert!(finished.unlock.assignable);
        assert!(site.can_assign_citizens());
        assert_eq!(finished.unlock.claim_radius, Some(1), "AbstractBuilding.java:654-667");

        // 3. The colony's list followed, or the next save would be refused
        //    (`persistence/workshop.rs:144-167`).
        let entry = colony.building_at(SITE).expect("the site is in the list");
        assert_eq!(entry.level, 1);

        // 4. The order left the manager (`WorkManager.java:110`).
        assert!(colony.order(id).is_none());

        // 5. The bus carried the construction event, once.
        match &finished.post {
            Post::Delivered { called, .. } => assert_eq!(*called, 1),
            other => panic!("the bus should have delivered, got {other:?}"),
        }
        assert_eq!(bus.trace().len(), 1);
    }

    #[test]
    fn a_deconstruction_records_the_other_event_and_keeps_the_level() {
        let (mut colony, mut site, id) = scene(WorkType::Remove, 3, 0);
        let mut events = Events::at_day(2);
        let bus = subscribed();

        let finished = complete(&mut colony, &mut events, &mut site, id, &builder(), Some(&bus))
            .expect("a removal finishes");

        assert_eq!(finished.kind, Kind::Deconstructed);
        let kept = events.descriptions().next().expect("one description");
        assert_eq!(kept.kind, RingKind::BuildingDeconstructed);
        assert_eq!(
            kept.level, 3,
            "wo.getCurrentLevel() at :419, which the record still holds"
        );
        // `setDeconstructed()` is one flag (`AbstractSchematicProvider.java:142-145`):
        // the level does not move and the light list keeps what it had.
        assert_eq!(site.stage(), Stage::Deconstructed);
        assert_eq!(site.level(), 3);
        assert_eq!(colony.building_at(SITE).map(|entry| entry.level), Some(3));
        assert_eq!(
            finished.unlock.claim_radius, None,
            ":452-454 claims no chunks on a teardown"
        );
        // Java keeps the building registered, so `canAssignCitizens` still answers
        // true (`IBuilding.java:464-467` reads `level > 0 && isBuilt`, and
        // `setDeconstructed` clears neither). The port copies that.
        assert!(finished.unlock.assignable);
        assert!(colony.order(id).is_none());
        assert_eq!(bus.trace().len(), 1);
    }

    #[test]
    fn a_replayed_completion_writes_nothing_more() {
        let (mut colony, mut site, id) = scene(WorkType::Build, 0, 1);
        let mut events = Events::at_day(1);
        let bus = subscribed();
        let first = complete(&mut colony, &mut events, &mut site, id, &builder(), Some(&bus))
            .expect("the first completion works");
        let after_first = events.descriptions().last().cloned();
        assert_eq!(events.len(), 1);

        // The same order, again — the id is gone from the manager.
        let refused = complete(&mut colony, &mut events, &mut site, id, &builder(), Some(&bus))
            .expect_err("a replayed completion is refused");
        assert_eq!(refused, Refusal::UnknownOrder { id });
        assert_eq!(refused.name(), "manager_04.building_events.refusal.unknown_order");

        // Nothing more: same ring, same level, same stage, one bus post.
        assert_eq!(events.len(), 1);
        assert_eq!(events.descriptions().last().cloned(), after_first);
        assert_eq!(site.level(), 1);
        assert_eq!(site.stage(), Stage::Built);
        assert_eq!(bus.trace().len(), 1, "no second BuildingConstruction");
        assert!(first.evicted.is_none());
    }

    #[test]
    fn an_order_nobody_claimed_is_refused_before_anything_is_written() {
        let (mut colony, mut site, id) = scene(WorkType::Build, 0, 1);
        // Put the order back in the pool: a hut let go of it (`release`).
        colony.orders[0].release().expect("a claimed order is released");
        let mut events = Events::at_day(1);
        let bus = subscribed();

        let refused = complete(&mut colony, &mut events, &mut site, id, &builder(), Some(&bus))
            .expect_err("an open order cannot be finished");
        assert_eq!(refused, Refusal::OrderNotClaimed { id });
        assert_eq!(events.len(), 0, "nothing was written");
        assert_eq!(site.stage(), Stage::Unbuilt);
        assert_eq!(colony.order(id).map(|order| order.state), Some(OrderState::Open));
        assert_eq!(bus.trace().len(), 0);
    }

    #[test]
    fn a_building_missing_from_the_colony_is_refused_after_the_description() {
        let (mut colony, mut site, id) = scene(WorkType::Upgrade, 2, 3);
        // The record survives but its colony entry is gone — a save read from a
        // version that dropped the entry, which is what `:429-436` logs.
        colony.buildings.retain(|entry| entry.at != SITE);
        let mut events = Events::at_day(1);
        let bus = subscribed();

        let refused = complete(&mut colony, &mut events, &mut site, id, &builder(), Some(&bus))
            .expect_err("no building at that position");
        assert_eq!(refused, Refusal::UnknownBuilding { at: SITE });
        // Java's order: the description was written at :404 *before* the lookup
        // at :428, and the order left at :424.
        assert_eq!(events.len(), 1, "the colony still remembers a build finished there");
        assert_eq!(events.descriptions().next().map(|d| d.level), Some(3));
        assert!(colony.order(id).is_none(), "the order left at :424");
        assert_eq!(site.level(), 2, "no level write, :439-455 never ran");
        assert_eq!(bus.trace().len(), 0, "no bus post, :456 is inside the else");
    }

    #[test]
    fn the_record_handed_in_must_be_the_hut_the_order_names() {
        let (mut colony, other, id) = scene(WorkType::Build, 0, 1);
        let mut events = Events::at_day(1);
        // A record at the builder's hut instead of the site.
        let mut wrong = building::Building::new(building::Kind::Builder, HUT);
        let refused = complete(&mut colony, &mut events, &mut wrong, id, &builder(), None)
            .expect_err("the wrong record is refused");
        assert_eq!(
            refused,
            Refusal::WrongSite {
                ordered: SITE,
                handed: HUT
            }
        );
        assert_eq!(
            refused.subject(),
            RefusalSubject::At(SITE),
            "the subject is the order's site, which is what Java looks up"
        );
        assert_eq!(events.len(), 0);
        assert!(colony.order(id).is_some(), "nothing left the manager");
        assert_eq!(wrong.level(), 0);
        assert_eq!(other.level(), 0);
    }

    #[test]
    fn a_level_the_record_refuses_comes_back_named() {
        let (mut colony, mut site, id) = scene(WorkType::Upgrade, 2, 9);
        let mut events = Events::at_day(1);
        let refused = complete(&mut colony, &mut events, &mut site, id, &builder(), None)
            .expect_err("level 9 is above the ceiling");
        match &refused {
            Refusal::Level(building::Refusal::LevelAboveMax { level }) => assert_eq!(*level, 9),
            other => panic!("expected the record's own refusal, got {other:?}"),
        }
        assert_eq!(refused.subject(), RefusalSubject::Level(9));
        assert_eq!(site.level(), 2, "the record did not move");
        assert_eq!(events.len(), 1, "the description was written before the level, as in Java");
        assert!(colony.order(id).is_none());
    }

    #[test]
    fn an_upgrade_and_a_repair_take_their_levels_from_different_places() {
        // UPGRADE: the description's level is the order's target (:409).
        let (mut colony, mut site, id) = scene(WorkType::Upgrade, 2, 3);
        let mut events = Events::at_day(5);
        let upgraded = complete(&mut colony, &mut events, &mut site, id, &builder(), None)
            .expect("an upgrade finishes");
        assert_eq!(upgraded.kind, Kind::Upgraded);
        assert_eq!(upgraded.description.level, 3);
        assert_eq!(site.level(), 3);
        assert_eq!(colony.building_at(SITE).map(|e| e.level), Some(3));
        assert_eq!(upgraded.unlock.claim_radius, Some(1), "level 3 is still radius 1");

        // REPAIR: the description's level is the *standing* one (:414), and the
        // order's target equals it (WorkOrderBuilding.java:50-61 has no REPAIR case).
        let (mut colony, mut site, id) = scene(WorkType::Repair, 4, 4);
        let mut events = Events::at_day(5);
        let repaired = complete(&mut colony, &mut events, &mut site, id, &builder(), None)
            .expect("a repair finishes");
        assert_eq!(repaired.kind, Kind::Repaired);
        assert_eq!(repaired.description.level, 4);
        assert_eq!(site.level(), 4, "a repair changes no level");
        assert_eq!(repaired.unlock.claim_radius, Some(2), "level 4 is radius 2");
    }

    #[test]
    fn the_message_keys_are_the_work_order_types_and_nothing_else() {
        for (work, expected) in [
            (WorkType::Build, KEY_BUILD_COMPLETE),
            (WorkType::Upgrade, KEY_BUILD_COMPLETE),
            (WorkType::Repair, KEY_REPAIR_COMPLETE),
            (WorkType::Remove, KEY_REMOVAL_COMPLETE),
        ] {
            let (mut colony, mut site, id) = scene(work, if work == WorkType::Remove { 2 } else { 1 }, if work == WorkType::Remove { 0 } else { 1 });
            let mut events = Events::at_day(1);
            let finished = complete(&mut colony, &mut events, &mut site, id, &builder(), None)
                .expect("a completion");
            assert_eq!(finished.message.key, expected, "WorkOrderType.java:10-13");
            assert_eq!(finished.message.building, "minecolonies:farmer");
            // No bus: the event is handed back for the caller to post (`:456`).
            match finished.post {
                Post::Unposted { event } => {
                    assert_eq!(event.building(), Some(SITE));
                    assert_eq!(event.topic(), Topic::BuildingConstruction);
                }
                other => panic!("expected Unposted, got {other:?}"),
            }
        }
    }

    #[test]
    fn the_ring_caps_at_a_hundred_and_a_completion_evicts_the_oldest() {
        let (mut colony, mut site, id) = scene(WorkType::Build, 0, 1);
        let mut events = Events::at_day(9);
        for index in 0..MAX_COLONY_EVENTS {
            events.push(
                Description::new(RingKind::CitizenBorn)
                    .with_position([index as i32, 64, 0])
                    .with_subject("Ada"),
            );
        }
        assert_eq!(events.len(), 100);
        let finished = complete(&mut colony, &mut events, &mut site, id, &builder(), None)
            .expect("a completion at a full ring");
        assert_eq!(events.len(), 100, "one in, one out (`EventDescriptionManager.java:55-58`)");
        assert_eq!(
            finished.evicted.map(|gone| gone.at[0]),
            Some(0),
            "the oldest left, not the newest"
        );
        assert_eq!(events.descriptions().last().map(|d| d.kind), Some(RingKind::BuildingBuilt));
    }

    #[test]
    fn a_hundred_and_one_completions_leave_four_buildings_not_a_hundred() {
        // The headline of the brief, run for real: one event per completion, no
        // duplicates, and the colony's list carries each level once.
        let (mut colony, mut site, id) = scene(WorkType::Build, 0, 1);
        let mut events = Events::at_day(1);
        complete(&mut colony, &mut events, &mut site, id, &builder(), None).expect("build");
        for _ in 0..3 {
            let next = colony.place_order("minecolonies:farmer", SITE, WorkType::Upgrade, site.level() + 1);
            colony.orders.last_mut().expect("the order just placed").claim(HUT).expect("claimed");
            complete(&mut colony, &mut events, &mut site, next, &builder(), None).expect("upgrade");
        }
        assert_eq!(events.len(), 4, "four completions, four descriptions");
        assert_eq!(site.level(), 4);
        assert_eq!(colony.building_at(SITE).map(|e| e.level), Some(4));
        assert_eq!(colony.buildings.len(), 3, "the list was followed, not duplicated");
        assert!(colony.orders.is_empty(), "every order was finished");
    }

    #[test]
    fn every_refusal_has_a_namespaced_name_and_a_subject() {
        let cases = [
            Refusal::UnknownOrder { id: 7 },
            Refusal::OrderNotClaimed { id: 7 },
            Refusal::WrongSite {
                ordered: SITE,
                handed: HUT,
            },
            Refusal::UnknownBuilding { at: SITE },
            Refusal::Level(building::Refusal::LevelAboveMax { level: 9 }),
        ];
        for refusal in &cases {
            assert!(
                refusal.name().starts_with("manager_04.building_events.refusal."),
                "{}",
                refusal.name()
            );
            assert_eq!(refusal.to_string(), refusal.name());
        }
        assert_eq!(cases[0].subject(), RefusalSubject::Order(7));
        assert_eq!(cases[3].subject(), RefusalSubject::At(SITE));
    }
}
