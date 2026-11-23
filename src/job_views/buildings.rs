//! The town hall's three readers, the log they read, and the two building
//! interfaces that go with them.
//!
//! Java reference: `api/colony/buildings/workerbuildings/ITownHallView.java` (31
//! lines), `ITownHall.java` (22) and `IBuildingDeliveryman.java` (10); the view
//! that implements the first is `core/colony/buildings/workerbuildings/BuildingTownHall.java:208-312`,
//! and the log it reads is written by `BuildingTownHall.java:114-135`.
//!
//! | Accessor | Answers | Java |
//! | --- | --- | --- |
//! | [`TownHallView::permission_events`] | a **copy** of the permission log, oldest first | `getPermissionEvents` `ITownHallView.java:16`, `:290-293` |
//! | [`TownHallView::colony_events`] | the colony's events, **newest first** | `getColonyEvents` `:23`, `:294-300` |
//! | [`TownHallView::can_player_use_tp`] | whether the player may use the ally teleport | `canPlayerUseTP` `:30`, `:304-307` |
//! | [`TownHallView::add_permission_event`] | **nothing**: a named refusal | `ITownHall.addPermissionEvent` `ITownHall.java:15` |
//! | [`TownHallView::remove_permission_events`] | **nothing**: a named refusal | `ITownHall.removePermissionEvents` `:21` |
//!
//! # Four things the source says that a reader would not guess
//!
//! 1. **The colony events are reversed on the client.** The server writes the
//!    manager's ring oldest first (`EventDescriptionManager.serialize`,
//!    `manager_04/events.rs:437-448`), and `BuildingTownHall.View.deserialize`
//!    calls `Collections.reverse(tempEvents)` before it stores them (`:270`). So
//!    the window lists newest first, and [`TownHallView::colony_events`] returns
//!    them that way instead of handing back the ring.
//! 2. **The permission log is a copy and the colony events are not.** The first
//!    accessor builds a new `LinkedList` every call (`:292`), so a caller that
//!    edits it changes nothing; the second returns an `ImmutableList` field
//!    (`:300`). The port copies both, which is stricter than Java on the second —
//!    and a caller cannot tell, because the list is immutable there.
//! 3. **`canPlayerUseTP` is a server-wide config, copied into every town hall.**
//!    `serializeToView` writes
//!    `MineColonies.getConfig().getServer().canPlayerUseAllyTHTeleport` as one
//!    boolean per building (`:157`), so two town halls of two colonies on one
//!    server always agree — and a client that keeps two views keeps two copies of
//!    the same fact. The port keeps the boolean the view was handed and says so.
//! 4. **`IBuildingDeliveryman` is a marker with no method** (`:8-10`), and only
//!    the courier's hut implements it (`BuildingDeliveryman.java:22`). The
//!    **warehouse hires couriers and is not one** (`BuildingModules.java:390-392`),
//!    which is why [`is_deliveryman_building`] answers `Kind::Deliveryman` alone:
//!    the marker is about a hut's class, not about who works in it.
//!
//! # The log's own rules, which belong to the server interface
//!
//! `addPermissionEvent` refuses a duplicate, caps the list at a hundred and drops
//! the oldest, and marks the colony dirty **only when it wrote**
//! (`BuildingTownHall.java:114-126`); `removePermissionEvents` removes every event
//! of one player and marks dirty only when one went (`:129-135`). Those two rules
//! are [`PermissionLog`], ported with Java's `writes` tally — the same device
//! `manager_05/registry.rs` uses for `markDirty`. The **view** refuses them, which
//! is the whole difference between `ITownHall` and `ITownHallView`.

use crate::building::{Building, Kind};
use crate::colony::permissions::Action;
use crate::manager_04::events::{Description, Events};

/// `ColonyConstants.MAX_COLONY_EVENTS` (`api/util/constant/ColonyConstants.java:69`),
/// the cap `addPermissionEvent` applies (`BuildingTownHall.java:119-122`) — the
/// same hundred as the description ring (`manager_04/events.rs:63`).
pub const MAX_PERMISSION_EVENTS: usize = 100;

/// Why the view will not answer.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// The building handed to [`TownHallView::new`] is not a town hall — Java's
    /// `View` class is only ever built for one (`BuildingTownHall.java:208`).
    NotATownHall { found: Kind },
    /// A write the **server** interface allows and the view does not
    /// (`ITownHall.java:15`, `:21` against `ITownHallView.java:9-31`).
    ViewDoesNotWrite { method: &'static str },
}

impl Refusal {
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::NotATownHall { .. } => "views.townhall.not_a_town_hall",
            Refusal::ViewDoesNotWrite { .. } => "views.townhall.view_does_not_write",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())?;
        match self {
            Refusal::NotATownHall { found } => write!(f, " ({found})"),
            Refusal::ViewDoesNotWrite { method } => write!(f, " ({method})"),
        }
    }
}

impl std::error::Error for Refusal {}

/// One `PermissionEvent` (`api/colony/permissions/PermissionEvent.java:14-51`):
/// who, what, and where.
///
/// The player is an `Option<u128>` and not a `u128` because Java's field is
/// `@Nullable UUID` (`:19-20`): the wire has no null, so a "no player" event
/// travels as the sentinel `UUID.fromString("1-2-3-4-5")` and is turned back into
/// `null` on read (`:60-68`). The port keeps the null as `None` and leaves the
/// sentinel to the codec, which is not ported (`MANQUANT.md` §3).
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the four fields Java compares in `equals` (`:135-151`)
pub struct PermissionEvent {
    /// The player, `None` for an event no player caused.
    pub player: Option<u128>,
    /// The name as it was at the time, not a lookup (`:25`).
    pub name: String,
    /// The action that was allowed or refused (`:30`).
    pub action: Action,
    /// Where it happened (`:35`).
    pub at: [i32; 3],
}

impl PermissionEvent {
    /// `new PermissionEvent(id, name, action, position)` (`:45-51`).
    pub fn new(player: Option<u128>, name: &str, action: Action, at: [i32; 3]) -> PermissionEvent {
        PermissionEvent {
            player,
            name: name.to_owned(),
            action,
            at,
        }
    }
}

/// The permission log of one town hall, with the two rules `ITownHall` states.
///
/// `writes` is Java's `markDirty`: a caller that saves on it saves exactly when the
/// server would have.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustive: the list and the tally
pub struct PermissionLog {
    events: Vec<PermissionEvent>,
    writes: u32,
}

impl PermissionLog {
    pub fn new() -> PermissionLog {
        PermissionLog::default()
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// Oldest first, the order the list is written in (`:157-160`).
    pub fn events(&self) -> &[PermissionEvent] {
        &self.events
    }

    /// How many times Java would have marked the colony dirty.
    pub fn writes(&self) -> u32 {
        self.writes
    }

    /// `addPermissionEvent` (`:114-126`): a duplicate writes nothing, a full log
    /// drops its oldest entry first, and the write is counted once.
    ///
    /// Returns whether it wrote. Java's duplicate test is `contains`, which is
    /// `PermissionEvent.equals` over all four fields (`:135-151`) — the same event
    /// from the same player at the same block is the same event, and the same
    /// player doing the same thing elsewhere is not.
    pub fn add(&mut self, event: PermissionEvent) -> bool {
        if self.events.contains(&event) {
            return false;
        }
        if self.events.len() >= MAX_PERMISSION_EVENTS {
            self.events.remove(0);
        }
        self.events.push(event);
        self.writes += 1;
        true
    }

    /// `removePermissionEvents(id)` (`:129-135`): every event of one player, and a
    /// write only when one went.
    ///
    /// `removeIf(e -> id.equals(e.getId()))` keeps an event whose player is null,
    /// because `id` is never null and `equals(null)` is false — so a player who is
    /// given permissions does not clear the events that have no player.
    pub fn remove_for(&mut self, player: u128) -> usize {
        let before = self.events.len();
        self.events.retain(|event| event.player != Some(player));
        let removed = before - self.events.len();
        if removed > 0 {
            self.writes += 1;
        }
        removed
    }
}

/// `BuildingTownHall.View` (`:208-312`), read through `ITownHallView`.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the building, the two lists it shows, the one flag
pub struct TownHallView<'a> {
    building: &'a Building,
    permission_events: &'a [PermissionEvent],
    colony_events: &'a Events,
    can_use_tp: bool,
}

impl<'a> TownHallView<'a> {
    /// The view of one town hall.
    ///
    /// Java's constructor takes the colony view and the position and builds the
    /// building view from them (`:232-235`); the port takes the building it is the
    /// view of, and refuses a hut that is not a town hall.
    pub fn new(
        building: &'a Building,
        log: &'a PermissionLog,
        colony_events: &'a Events,
        can_use_tp: bool,
    ) -> Result<TownHallView<'a>, Refusal> {
        if !building.kind().is_town_hall() {
            return Err(Refusal::NotATownHall {
                found: building.kind(),
            });
        }
        Ok(TownHallView {
            building,
            permission_events: log.events(),
            colony_events,
            can_use_tp,
        })
    }

    /// The building this is the view of — `IBuildingView.getID` and its siblings
    /// are `crate::building::Building`'s, and are not restated.
    pub fn building(&self) -> &'a Building {
        self.building
    }

    /// `getPermissionEvents` (`ITownHallView.java:16`, `:290-293`): a copy, oldest
    /// first. Java builds a new `LinkedList` on every call, so a caller that keeps
    /// one keeps a snapshot.
    pub fn permission_events(&self) -> Vec<PermissionEvent> {
        self.permission_events.to_vec()
    }

    /// `getColonyEvents` (`:23`, `:294-300`): **newest first**, because the client
    /// reverses the manager's ring (`:270`).
    pub fn colony_events(&self) -> Vec<&'a Description> {
        let mut newest_first: Vec<&'a Description> = self.colony_events.descriptions().collect();
        newest_first.reverse();
        newest_first
    }

    /// `canPlayerUseTP` (`:30`, `:304-307`): the boolean the server sent, which is
    /// one server-wide config value (`:157`).
    pub fn can_player_use_tp(&self) -> bool {
        self.can_use_tp
    }

    /// `ITownHall.addPermissionEvent` (`ITownHall.java:15`) — **refused**: a view
    /// has no right to change the log, and [`PermissionLog::add`] is the server's
    /// door.
    pub fn add_permission_event(&self, _event: PermissionEvent) -> Result<(), Refusal> {
        Err(Refusal::ViewDoesNotWrite {
            method: "addPermissionEvent",
        })
    }

    /// `ITownHall.removePermissionEvents` (`:21`) — **refused**, for the same
    /// reason.
    pub fn remove_permission_events(&self, _player: u128) -> Result<usize, Refusal> {
        Err(Refusal::ViewDoesNotWrite {
            method: "removePermissionEvents",
        })
    }
}

/// `IColonyEventDescription.toDisplayString` (`api/colony/colonyEvents/descriptions/IColonyEventDescription.java:33-36`):
/// `String.format("%s at %d %d %d.%n", getName(), x, y, z)`.
///
/// `%n` is the platform separator, not `\n`; the port writes `\n` and says so. The
/// name is the event's translated name, which is the caller's string here — the
/// type's registry path and its lang line are `crate::manager_04::events`'.
pub fn display_string(name: &str, at: [i32; 3]) -> String {
    format!("{name} at {} {} {}.{}", at[0], at[1], at[2], '\n')
}

/// `IBuildingDeliveryman` (`:8-10`): a marker, carried by the courier's hut and by
/// nothing else (`BuildingDeliveryman.java:22`).
///
/// The warehouse hires couriers (`BuildingModules.java:390-392`) and is **not** a
/// deliveryman building, so a caller that asked "may a courier eat here" by job
/// would answer for the warehouse too — which is why
/// `BuildingDeliveryman.canEat` reads the marker's own class
/// (`BuildingDeliveryman.java:52-60`).
pub fn is_deliveryman_building(kind: Kind) -> bool {
    kind == Kind::Deliveryman
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manager_04::events::Kind as EventKind;

    fn town_hall() -> Building {
        Building::new(Kind::TownHall, [0, 64, 0])
    }

    fn event(player: u128, name: &str, at: [i32; 3]) -> PermissionEvent {
        PermissionEvent::new(Some(player), name, Action::BreakBlocks, at)
    }

    #[test]
    fn the_view_refuses_a_building_that_is_not_a_town_hall() {
        let house = Building::new(Kind::Residence, [1, 64, 1]);
        let log = PermissionLog::new();
        let events = Events::new();
        assert_eq!(
            TownHallView::new(&house, &log, &events, false).err(),
            Some(Refusal::NotATownHall {
                found: Kind::Residence
            })
        );
        let hall = town_hall();
        assert!(TownHallView::new(&hall, &log, &events, false).is_ok());
    }

    #[test]
    fn a_permission_event_is_a_copy_the_caller_may_edit() {
        let mut log = PermissionLog::new();
        assert!(log.add(event(1, "Simon", [0, 64, 0])));
        let hall = town_hall();
        let events = Events::new();
        let view = TownHallView::new(&hall, &log, &events, false).expect("a town hall");
        let mut copy = view.permission_events();
        copy.clear();
        assert_eq!(view.permission_events().len(), 1, "the log did not move");
        assert_eq!(log.len(), 1);
    }

    #[test]
    fn the_view_refuses_the_two_writers_the_server_interface_has() {
        let hall = town_hall();
        let log = PermissionLog::new();
        let events = Events::new();
        let view = TownHallView::new(&hall, &log, &events, false).expect("a town hall");
        assert_eq!(
            view.add_permission_event(event(2, "Ana", [1, 64, 1])),
            Err(Refusal::ViewDoesNotWrite {
                method: "addPermissionEvent"
            })
        );
        assert_eq!(
            view.remove_permission_events(2),
            Err(Refusal::ViewDoesNotWrite {
                method: "removePermissionEvents"
            })
        );
    }

    #[test]
    fn a_duplicate_permission_event_writes_nothing() {
        let mut log = PermissionLog::new();
        let first = event(1, "Simon", [0, 64, 0]);
        assert!(log.add(first.clone()));
        assert!(!log.add(first), "`contains` over the four fields (`:116`)");
        assert_eq!(log.len(), 1);
        assert_eq!(log.writes(), 1);
        // The same player doing the same thing elsewhere is another event.
        assert!(log.add(event(1, "Simon", [0, 64, 1])));
        assert_eq!(log.writes(), 2);
    }

    #[test]
    fn the_hundred_and_first_permission_event_drops_the_oldest() {
        let mut log = PermissionLog::new();
        for index in 0..MAX_PERMISSION_EVENTS {
            assert!(log.add(event(1, "Simon", [index as i32, 64, 0])));
        }
        assert_eq!(log.len(), MAX_PERMISSION_EVENTS);
        assert_eq!(log.events()[0].at, [0, 64, 0]);
        assert!(log.add(event(1, "Simon", [-1, 64, 0])));
        assert_eq!(log.len(), MAX_PERMISSION_EVENTS, "the cap holds");
        assert_eq!(log.events()[0].at, [1, 64, 0], "the first went");
        assert_eq!(log.events()[MAX_PERMISSION_EVENTS - 1].at, [-1, 64, 0]);
    }

    #[test]
    fn removing_a_players_events_only_writes_when_one_went() {
        let mut log = PermissionLog::new();
        log.add(event(1, "Simon", [0, 64, 0]));
        log.add(event(2, "Ana", [1, 64, 1]));
        log.add(PermissionEvent::new(None, "nobody", Action::Explode, [2, 64, 2]));
        let before = log.writes();
        assert_eq!(log.remove_for(3), 0, "no event of that player");
        assert_eq!(log.writes(), before, "a removal that removed nothing saves nothing");
        assert_eq!(log.remove_for(1), 1);
        assert_eq!(log.writes(), before + 1);
        assert_eq!(log.len(), 2, "the null-player event stays (`id.equals(null)`)");
    }

    #[test]
    fn colony_events_are_newest_first() {
        let mut events = Events::new();
        events.push(Description::new(EventKind::BuildingBuilt).with_position([1, 64, 1]));
        events.push(Description::new(EventKind::CitizenDied).with_position([2, 64, 2]));
        events.push(Description::new(EventKind::CitizenBorn).with_position([3, 64, 3]));
        let hall = town_hall();
        let log = PermissionLog::new();
        let view = TownHallView::new(&hall, &log, &events, false).expect("a town hall");
        let kinds: Vec<EventKind> = view.colony_events().iter().map(|event| event.kind).collect();
        assert_eq!(
            kinds,
            vec![
                EventKind::CitizenBorn,
                EventKind::CitizenDied,
                EventKind::BuildingBuilt
            ],
            "`Collections.reverse` at BuildingTownHall.java:270"
        );
        // The ring itself is still oldest first: the view reversed a copy.
        let oldest: Vec<EventKind> = events.descriptions().map(|event| event.kind).collect();
        assert_eq!(oldest[0], EventKind::BuildingBuilt);
    }

    #[test]
    fn a_colony_event_renders_like_java() {
        // `String.format("%s at %d %d %d.%n", ...)`.
        assert_eq!(
            display_string("Citizen born", [10, 70, -5]),
            "Citizen born at 10 70 -5.\n"
        );
    }

    #[test]
    fn the_town_hall_teleport_flag_is_the_one_it_was_handed() {
        let hall = town_hall();
        let log = PermissionLog::new();
        let events = Events::new();
        assert!(!TownHallView::new(&hall, &log, &events, false)
            .expect("a town hall")
            .can_player_use_tp());
        assert!(TownHallView::new(&hall, &log, &events, true)
            .expect("a town hall")
            .can_player_use_tp());
    }

    #[test]
    fn only_the_couriers_hut_carries_the_deliveryman_marker() {
        assert!(is_deliveryman_building(Kind::Deliveryman));
        assert!(!is_deliveryman_building(Kind::Warehouse));
        assert!(!is_deliveryman_building(Kind::TownHall));
    }
}
