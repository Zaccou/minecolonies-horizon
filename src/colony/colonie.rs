//! The colony record: identity, citizens, buildings, work orders, members.
//!
//! Java reference: `core/colony/Colony.java` (1 995 lines) and the managers a
//! colony record is made of — `managers/CitizenManager` (733),
//! `managers/RegisteredStructureManager` (919), `workorders/WorkManager` (542).
//!
//! It is the part of a colony that survives a restart: an id, a name, a level, a
//! dimension, a centre, who lives there, what is built, what is asked for, and
//! who may touch it — not the live half (no citizen AI, no request system, no
//! research, no raid), which is a manager of its own in Java and a slice of its
//! own here.
//!
//! **The load order, and where the port differs.** `Colony.read`
//! (`Colony.java:760-894`) takes the dimension (`:762`), then the permissions (`:768`), the citizens (`:770`), the
//! buildings (`:773`), calls `citizenManager.afterBuildingLoad()` (`:776`) and
//! only then reads the work orders (`:795`) — because the work manager's read
//! asks the building manager which claims are orphaned (`WorkManager.java:269-272`).
//! The port reads the orders first and asks that question **last**
//! ([`Colony::release_orphan_claims`]), which reaches the same colony: the
//! question needs every building, and by then every building is in.
//!
//! **Four rules the record enforces, all from the work manager.**
//!
//! - The order id counter is not saved: it is the highest id among the saved
//!   orders, and the next order takes that plus one (`WorkManager.java:274`,
//!   `:308-312`). A stale counter would hand out an id twice.
//! - An order saved with id 0 is handed a fresh id while it is read
//!   (`:308-312`), and two orders carrying the same id are one order, because
//!   Java keeps them in a `Map<Integer, …>` (`:333`).
//! - A claim on a building that no longer exists is released on read
//!   (`:269-272`): the hut was broken, the order must not stay locked to a hole
//!   in the ground.
//! - An order is deleted when it is no longer valid (`:397-402`), which for a
//!   building order means "the building it is for is gone"
//!   (`WorkOrderBuilding.java:202-205`). [`Colony::drop_orders_without_building`]
//!   is that rule, for the caller that ticks the colony.
//!
//! **This module does not write the file.** Java's colony compound nests the
//! citizens, the buildings and the orders under `citizenManager`,
//! `buildingManager` and `work` (`NbtTagConstants.java:57`, `:56`, `:21`) and
//! carries `data_version`, the ranks, the permission map and the `newsystem`
//! marker of the work manager (`WorkManager.java:237`, `:248-254`). That whole
//! shape is `crate::persistence`'s (`persistence/format.rs`), which honours the
//! marker (`persistence/mod.rs:465-471`) and stamps the version
//! (`:334-338`). Repeating either here would be a second answer to one question —
//! and the marker, read here, would drop the orders of the flat record
//! `persistence/mod.rs:395-416` builds.
//!
//! The flat record this module *does* write is the one the world file and the
//! block-entity anchor carry (`manager/persist.rs:171`), with Java's leaf names.

use mod_api::{Compound, Tag};

use super::nbt;
use super::ordre::{TransitionRefusal, WorkOrder, WorkType};
use super::permissions::{Action, Members, Rank, Refusal};

/// The colony's saved keys, with Java's names: `id`, `name`, `dimension` and
/// `center` from `NbtTagConstants.java:8-12`, `citizens` from `:19`,
/// `buildings` from `:13`, `workOrders` from `WorkManager.java:47`.
///
/// This is the **flat** record: a colony as one compound, without Java's three
/// manager compounds (`citizenManager`, `buildingManager`, `work`). The file
/// that MineColonies would recognise is `crate::persistence`'s, which writes the
/// nesting and every key Java reads (`persistence/format.rs`). The flat record is
/// what the world file and the block-entity anchor carry
/// (`manager/persist.rs:171`), and it is the one this module reads and writes.
///
/// **Not here, on purpose**: `newsystem` and `data_version` belong to the file,
/// not to the record — `crate::persistence` writes and reads both
/// (`persistence/format.rs:40`, `:68`, `persistence/mod.rs:294`, `:465-471`), and
/// duplicating the marker here would make this reader drop the orders of the flat
/// record that module builds.
pub const KEY_ID: &str = "id";
pub const KEY_NAME: &str = "name";
pub const KEY_LEVEL: &str = "level";
pub const KEY_DIMENSION: &str = "dimension";
pub const KEY_CENTER: &str = "center";
pub const KEY_CITIZENS: &str = "citizens";
pub const KEY_BUILDINGS: &str = "buildings";
pub const KEY_ORDERS: &str = "workOrders";
/// `TAG_CHILD_TIME` (`NbtTagConstants.java:83`), written at `Colony.java:925`
/// and read at `Colony.java:765`: the child's time banked while the colony is
/// unloaded, spent by `useAdditionalChildTime` (`Colony.java:1832-1843`).
pub const KEY_CHILD_TIME: &str = "childTime";

/// One citizen's keys (`NbtTagConstants.java:8`, `:9`).
pub const KEY_CITIZEN_ID: &str = "id";
pub const KEY_CITIZEN_NAME: &str = "name";
/// `TAG_FEMALE` (`NbtTagConstants.java:488`), written at `CitizenData.java:1325`
/// (`putBoolean(TAG_FEMALE, female)`) and read at `:1428`: whether this citizen
/// is female. Java's `getBoolean` answers `false` for an absent key, so a
/// record saved before the flag existed reads as male.
pub const KEY_CITIZEN_FEMALE: &str = "female";
/// `TAG_CHILD` (`NbtTagConstants.java:82`), written at `CitizenData.java:1327`
/// (`putBoolean(TAG_CHILD, isChild)`) and read at `:1430`: whether this citizen
/// is a child. Java's `getBoolean` answers `false` for an absent key, so a
/// record saved before the flag existed reads as an adult.
pub const KEY_CITIZEN_CHILD: &str = "child";
/// The entity this record names, when it names one. Java has no such key: a
/// citizen is re-spawned from its data when a colony loads, so `ICitizenData`
/// never points at an entity. The port needs the pointer to read back what the
/// hire wrote on the entity (`src/hire.rs`), so it is saved here — absent for a
/// record read from a save that predates it, never `0` standing for "none".
pub const KEY_CITIZEN_ENTITY: &str = "entity";

/// One building's keys: its registry name and its position come from
/// `BuildingDataManager.java:30-31` (`type`, `location`); its level is saved
/// under `level`, which is `TAG_SCHEMATIC_LEVEL` (`NbtTagConstants.java:150`),
/// written at `AbstractSchematicProvider.java:171` and read at `:191` — **not**
/// under `buildingLevel`, which is the building *event*'s key
/// (`AbstractBuildingEvent.java:64`). The two sibling records already use
/// `level` (`building/instance.rs:52`, `persistence/format.rs:96`); only this
/// flat one said otherwise.
pub const KEY_BUILDING_TYPE: &str = "type";
pub const KEY_BUILDING_LEVEL: &str = "level";
pub const KEY_BUILDING_AT: &str = "location";

/// The bounds of a building level: `MAX_BUILDING_LEVEL = 5`
/// (`api/util/constant/Constants.java:20`). Only the upper bound is Java's —
/// `setBuildingLevel` refuses a level above it and nothing else
/// (`AbstractSchematicProvider.java:480-490`), which is why a freshly placed hut
/// reads level 0 (`:52`). A colony has **no level of its own** in Java (nothing
/// in `api/colony/IColony.java` returns one); the level this record keeps is the
/// town hall's, so 1 is the port's floor for a colony that exists, and a stored
/// value below it is clamped rather than trusted.
pub const LEVEL_MIN: i32 = 1;
pub const LEVEL_MAX: i32 = 5;

/// A citizen of the colony. Java's `ICitizenData` carries a job, a family, a
/// happiness; none of that belongs to the colony record.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Citizen {
    pub id: i32,
    pub name: String,
    /// Whether this citizen is female (`CitizenData.isFemale`,
    /// `CitizenData.java:133`; saved under [`KEY_CITIZEN_FEMALE`]).
    pub female: bool,
    /// Whether this citizen is a child (`CitizenData.isChild`,
    /// `CitizenData.java:1298`; saved under [`KEY_CITIZEN_CHILD`]).
    pub child: bool,
    /// The entity this citizen is, when the record knows: the id `spawn_mob`
    /// answered at the hire ([`KEY_CITIZEN_ENTITY`]). `None` for a citizen read
    /// from a save that predates the key — the record then names no entity, and
    /// the reader says so instead of guessing one.
    pub entity: Option<u32>,
}

impl Citizen {
    pub fn new(id: i32, name: &str) -> Citizen {
        Citizen {
            id,
            name: name.to_owned(),
            female: false,
            child: false,
            entity: None,
        }
    }

    /// The same citizen, female or not (`CitizenData.setGender`,
    /// `CitizenData.java:824`). Only the flag moves: Java's
    /// `setGenderAndGenerateName` (`:816-821`) also regenerates the name, which
    /// is not this builder's job — `new` already carries the caller's name.
    pub fn with_female(mut self, female: bool) -> Citizen {
        self.female = female;
        self
    }

    /// The same citizen, a child or not (`CitizenData.setIsChild`,
    /// `CitizenData.java:1286`).
    pub fn with_child(mut self, child: bool) -> Citizen {
        self.child = child;
        self
    }

    /// The same citizen, naming the entity it was spawned as. A hire writes the
    /// id `spawn_mob` returned here, so the record and the attachment on that
    /// entity can be read together.
    pub fn with_entity(mut self, entity: u32) -> Citizen {
        self.entity = Some(entity);
        self
    }

    fn to_compound(&self) -> Compound {
        let mut data = Compound::from([
            (KEY_CITIZEN_ID.into(), Tag::Int(self.id)),
            (KEY_CITIZEN_NAME.into(), Tag::String(self.name.as_str().into())),
            // Java writes the flag either way (`CitizenData.java:1325`,
            // `putBoolean`); a boolean NBT stores as a byte.
            (
                KEY_CITIZEN_FEMALE.into(),
                Tag::Byte(i8::from(self.female)),
            ),
            // Java writes the flag either way (`CitizenData.java:1327`,
            // `putBoolean`); a boolean NBT stores as a byte.
            (
                KEY_CITIZEN_CHILD.into(),
                Tag::Byte(i8::from(self.child)),
            ),
        ]);
        if let Some(entity) = self.entity {
            // A `Long` holds every `u32` handle whole; `Int` would lose the top
            // bit of an id past 2^31.
            data.insert(KEY_CITIZEN_ENTITY.into(), Tag::Long(i64::from(entity)));
        }
        data
    }

    fn from_compound(data: &Compound) -> Option<Citizen> {
        Some(Citizen {
            id: nbt::int(data, KEY_CITIZEN_ID)?,
            name: nbt::text(data, KEY_CITIZEN_NAME).unwrap_or_default(),
            // `getBoolean(TAG_FEMALE)` (`CitizenData.java:1428`): absent — or
            // not a byte — reads `false`, like a male.
            female: match data.get(&KEY_CITIZEN_FEMALE.into()) {
                Some(Tag::Byte(value)) => *value != 0,
                _ => false,
            },
            // `getBoolean(TAG_CHILD)` (`CitizenData.java:1430`): absent — or
            // not a byte — reads `false`, like an adult.
            child: match data.get(&KEY_CITIZEN_CHILD.into()) {
                Some(Tag::Byte(value)) => *value != 0,
                _ => false,
            },
            entity: nbt::entity(data, KEY_CITIZEN_ENTITY),
        })
    }
}

/// A building. It has no id of its own, as in Java: **a building is its
/// position**, which is what the manager keys on (`RegisteredStructureManager.java:165-175`
/// builds the map from each compound's `location`) and what a claim points at
/// (`WorkManager.java:454-461` matches `getClaimedBy()` against
/// `getBuilding().getPosition()`).
///
/// Three fields, which is the slice of a building the colony record needs: Java's
/// building NBT also carries a structure pack and path, a rotation, a mirror, two
/// corners, a height and a parent (`AbstractSchematicProvider.java:163-186`).
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Building {
    pub kind: String,
    pub at: [i32; 3],
    pub level: i32,
}

impl Building {
    pub fn new(kind: &str, at: [i32; 3], level: i32) -> Building {
        Building {
            kind: kind.to_owned(),
            at,
            level,
        }
    }

    fn to_compound(&self) -> Compound {
        Compound::from([
            (KEY_BUILDING_TYPE.into(), Tag::String(self.kind.as_str().into())),
            (KEY_BUILDING_LEVEL.into(), Tag::Int(self.level)),
            (KEY_BUILDING_AT.into(), nbt::position(self.at)),
        ])
    }

    fn from_compound(data: &Compound) -> Option<Building> {
        // `BuildingDataManager.java:30`: Java needs a registry name to make the
        // building at all, and a compound without one throws out of the read.
        // The port drops the one building instead of the colony — it has no
        // registry to resolve the name against, so it cannot tell an unknown
        // type (`:35-38`, skipped by Java too) from a known one.
        Some(Building {
            kind: nbt::text(data, KEY_BUILDING_TYPE)?,
            at: nbt::position_in(data, KEY_BUILDING_AT)?,
            // A building Java could not read a level for is level 0
            // (`AbstractSchematicProvider.java:191`, whose `getInt` is 0 when the
            // key is absent), not level 1.
            level: nbt::int(data, KEY_BUILDING_LEVEL).unwrap_or(0),
        })
    }
}

/// Why an order operation on a colony was refused: the right to touch the
/// order, or the state of the order itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum OrderRefusal {
    /// No live order has that id. Java silently does nothing on a missing id
    /// (`WorkManager.java:80-95`); the port says which one it did not find.
    Unknown { id: i32 },
    /// The player may not manage the colony's huts
    /// (`AbstractColonyServerMessage.java:61-64`).
    Denied(Refusal),
    /// The order does not accept the change.
    Transition(TransitionRefusal),
}

/// A colony.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Colony {
    pub id: i32,
    pub name: String,
    /// The town hall's level, kept in 1..=5 by [`Colony::set_level`].
    level: i32,
    /// `dimensionId.location().toString()` (`Colony.java:917`).
    pub dimension: String,
    /// Where the town hall stands (`Colony.java:921`).
    pub center: [i32; 3],
    pub citizens: Vec<Citizen>,
    pub buildings: Vec<Building>,
    /// The live orders. A finished one leaves this list (`WorkManager.java:80-95`).
    pub orders: Vec<WorkOrder>,
    /// The last id handed out: Java's `topWorkOrderId` (`WorkManager.java:58`,
    /// `:308-312`). Never saved; a read recomputes it (`:274`).
    last_order_id: i32,
    pub members: Members,
    /// `additionalChildTime` (`Colony.java:309`): the ticks banked for child
    /// growth while the colony is unloaded, persisted under
    /// [`KEY_CHILD_TIME`] (`:765`, `:925`). The slow step that advances and
    /// spends it is `crate::wire_tick::child_time`, not this record.
    pub additional_child_time: i32,
    /// The players visiting the colony (`visitingPlayers`, `Colony.java:272`):
    /// entered and left through [`Colony::add_visiting_player`] and
    /// [`Colony::remove_visiting_player`]. **Never saved**: Java writes no NBT
    /// for this list, so a colony read back starts with nobody visiting.
    pub visiting_players: Vec<u128>,
}

impl Colony {
    /// A colony founded by `founder`, who becomes its owner
    /// (`Permissions.java:506`), at level 1, empty.
    pub fn new(id: i32, name: &str, dimension: &str, center: [i32; 3], founder: u128) -> Colony {
        Colony {
            id,
            name: name.to_owned(),
            level: LEVEL_MIN,
            dimension: dimension.to_owned(),
            center,
            citizens: Vec::new(),
            buildings: Vec::new(),
            orders: Vec::new(),
            last_order_id: 0,
            members: Members::with_owner(founder),
            additional_child_time: 0,
            visiting_players: Vec::new(),
        }
    }

    /// The colony's level, a town hall level.
    pub fn level(&self) -> i32 {
        self.level
    }

    /// Sets the level, clamped: a `/data merge` or a bad save cannot put a
    /// colony outside the range every other rule assumes.
    pub fn set_level(&mut self, level: i32) {
        self.level = level.clamp(LEVEL_MIN, LEVEL_MAX);
    }

    /// The last order id handed out. Read-only: the counter is the colony's to
    /// hand out, never a caller's to set.
    pub fn last_order_id(&self) -> i32 {
        self.last_order_id
    }

    /// Whether any citizen of the record is a child — the first one suffices:
    /// **`updateHasChilds`** (`Colony.java:1846-1857`) scans the citizens and
    /// stops at the first `isChild()`. Recalculated, never saved, exactly as
    /// Java recalculates its `hasChilds`.
    pub fn has_children(&self) -> bool {
        self.citizens.iter().any(|citizen| citizen.child)
    }

    /// **The resolution.** May `player` do `action` in **this** colony? `Ok(())`
    /// is yes; the error is the named refusal, and there is no bare `false`
    /// anywhere in the port.
    pub fn may(&self, player: u128, action: Action) -> Result<(), Refusal> {
        self.members.may(player, action)
    }

    /// May `actor` give `target` a rank? See [`Members::may_invite`].
    pub fn may_invite(&self, actor: u128, target: Rank) -> Result<(), Refusal> {
        self.members.may_invite(actor, target)
    }

    /// May `actor` take `target` out? See [`Members::may_expel`].
    pub fn may_expel(&self, actor: u128, target: u128) -> Result<(), Refusal> {
        self.members.may_expel(actor, target)
    }

    /// A player entering the colony becomes a visitor (`addVisitingPlayer`,
    /// `Colony.java:1630-1634`): only a non-manager, only once, and only when
    /// the `ENTER_LEAVE_MESSAGES` setting is on — the caller carries that
    /// setting in as `enter_leave_messages`, as nothing here stores it.
    pub fn add_visiting_player(&mut self, player: u128, enter_leave_messages: bool) {
        if enter_leave_messages
            && !self.members.rank_of(player).is_manager()
            && !self.visiting_players.contains(&player)
        {
            self.visiting_players.push(player);
        }
    }

    /// A player leaving the colony stops visiting (`removeVisitingPlayer`,
    /// `Colony.java:1651-1655`): the same setting gates the exit, so with it
    /// off a visitor stays listed.
    pub fn remove_visiting_player(&mut self, player: u128, enter_leave_messages: bool) {
        if enter_leave_messages {
            self.visiting_players.retain(|visitor| *visitor != player);
        }
    }

    /// A building by position, which is how Java identifies one.
    pub fn building_at(&self, at: [i32; 3]) -> Option<&Building> {
        self.buildings.iter().find(|building| building.at == at)
    }

    /// A live order by id.
    pub fn order(&self, id: i32) -> Option<&WorkOrder> {
        self.orders.iter().find(|order| order.id == id)
    }

    /// Queues an order and returns its id. Three rules from `addWorkOrder`
    /// (`WorkManager.java:286-330`):
    ///
    /// - an order whose location **and** structure path **and** structure pack
    ///   match a live one replaces it (`:294`); the port compares the location and
    ///   the building kind, because it carries no structure path or pack — so an
    ///   upgrade asked for over a build order at the same hut replaces it where
    ///   Java would keep both (`MANQUANT.md` §6);
    /// - an id-less order takes the next id of the counter (`:308-312`);
    /// - the map is keyed by id (`:333`), so an id that is already live replaces
    ///   the order that held it.
    pub fn place_order(
        &mut self,
        building: &str,
        at: [i32; 3],
        work: WorkType,
        target_level: i32,
    ) -> i32 {
        self.orders
            .retain(|order| order.at != at || order.building != building);
        self.last_order_id += 1;
        self.insert_order(WorkOrder::new(
            self.last_order_id,
            building,
            at,
            work,
            target_level,
        ));
        self.last_order_id
    }

    /// Puts an order where Java's `Map<Integer, …>` would: at the id's place, or
    /// over the order that already holds that id (`WorkManager.java:333`).
    fn insert_order(&mut self, order: WorkOrder) {
        match self.orders.iter().position(|live| live.id == order.id) {
            Some(index) => self.orders[index] = order,
            None => self.orders.push(order),
        }
    }

    /// Marks a claimed order done and takes it out of the list
    /// (`WorkManager.java:80-95`).
    pub fn finish_order(&mut self, id: i32) -> Result<(), OrderRefusal> {
        let Some(index) = self.orders.iter().position(|order| order.id == id) else {
            return Err(OrderRefusal::Unknown { id });
        };
        self.orders[index]
            .complete()
            .map_err(OrderRefusal::Transition)?;
        self.orders.remove(index);
        Ok(())
    }

    /// Calls an order off on a player's behalf: the `ManageHuts` bit first, then
    /// the state machine. Java puts the bit on the message
    /// (`AbstractColonyServerMessage.java:61-64`) and the rest on the order; the
    /// port does both here so a caller cannot forget one.
    pub fn cancel_order(&mut self, actor: u128, id: i32) -> Result<(), OrderRefusal> {
        let Some(index) = self.orders.iter().position(|order| order.id == id) else {
            return Err(OrderRefusal::Unknown { id });
        };
        self.members
            .may(actor, Action::ManageHuts)
            .map_err(OrderRefusal::Denied)?;
        self.orders[index]
            .cancel()
            .map_err(OrderRefusal::Transition)?;
        self.orders.remove(index);
        Ok(())
    }

    /// Releases claims whose building is gone, as Java does on read
    /// (`WorkManager.java:269-272`). The positions are copied out first:
    /// `building_at` takes the whole colony, which cannot be borrowed while
    /// `orders` is borrowed mutably.
    ///
    /// This is the **read-time** cleanup only. The tick does the same thing again
    /// (`:410-414`) and, before it, deletes the orders that are no longer valid
    /// ([`Colony::drop_orders_without_building`]) — deleting first is what Java
    /// does, and it is why an order for a broken hut never reaches this loop.
    pub fn release_orphan_claims(&mut self) {
        let standing: Vec<[i32; 3]> = self.buildings.iter().map(|building| building.at).collect();
        for order in &mut self.orders {
            let Some(by) = order.claimed_by() else {
                continue;
            };
            if !standing.contains(&by) {
                // A claimed order is the only state this meets, and `release`
                // cannot fail on one.
                let _ = order.release();
            }
        }
    }

    /// Deletes the orders whose building is gone, which is what the colony tick
    /// does before anything else (`WorkManager.java:397-402`) for an order whose
    /// `isValid` answers false. For a building order that is exactly "the
    /// building at the order's location is still there"
    /// (`WorkOrderBuilding.java:202-205`).
    ///
    /// **Scoped to building orders, which is every order this model has**: Java
    /// asks the order's own class, and a decoration or miner order is always
    /// valid (`AbstractWorkOrder.java:640-645`). The model carries no order class
    /// (`MANQUANT.md` §6), so a caller must not use this for one.
    ///
    /// Returns the ids it removed, in list order, so a caller can say what it
    /// dropped instead of guessing.
    pub fn drop_orders_without_building(&mut self) -> Vec<i32> {
        let standing: Vec<[i32; 3]> = self.buildings.iter().map(|building| building.at).collect();
        let mut dropped = Vec::new();
        self.orders.retain(|order| {
            let keep = standing.contains(&order.at);
            if !keep {
                dropped.push(order.id);
            }
            keep
        });
        dropped
    }

    /// Drops the buildings whose block is gone, keeping the others in
    /// order, and returns the dropped ones in list order.
    ///
    /// This is the record half of `cleanUpBuildings`
    /// (`RegisteredStructureManager.java:338-353`, called first by
    /// `Colony.worldTickSlow`, `Colony.java:488`): Java removes a
    /// building whose position is loaded and whose block no longer
    /// matches (`:348`). Whether a block is still there is the
    /// caller's probe — `present(at)` answers true for a block
    /// still standing **and** for one it cannot judge (an unloaded
    /// chunk), because Java only cleans up what it can read.
    ///
    /// A building at the origin is never dropped and never probed:
    /// `[0, 0, 0]` is the default of a hut nobody reported, not a
    /// block that vanished.
    pub fn retain_present_buildings(
        &mut self,
        present: &dyn Fn([i32; 3]) -> bool,
    ) -> Vec<Building> {
        let mut removed = Vec::new();
        let mut kept = Vec::with_capacity(self.buildings.len());
        for building in std::mem::take(&mut self.buildings) {
            if building.at == [0, 0, 0] || present(building.at) {
                kept.push(building);
            } else {
                removed.push(building);
            }
        }
        self.buildings = kept;
        removed
    }

    /// The `buildings` key alone, as [`Colony::to_compound`] writes it:
    /// for a caller rewriting that one key of a record compound it
    /// holds, without regenerating (and losing the keys of) the
    /// whole record.
    pub fn buildings_merge(&self) -> Compound {
        Compound::from([(
            KEY_BUILDINGS.into(),
            nbt::compound_list(
                self.buildings.iter().map(Building::to_compound).collect(),
            ),
        )])
    }

    /// The colony as a compound — the **flat** record, not the file.
    ///
    /// Java's own colony compound is nested (`citizenManager`, `buildingManager`,
    /// `work`) and carries `data_version`, `ranks`, `owners`, `permissionMap`
    /// and more; that is `crate::persistence`'s job (`persistence/format.rs`), and
    /// this module does not double it. What is here is the record the world file
    /// carries (`manager/persist.rs:171`): the identity with Java's keys
    /// (`Colony.java:916-921`), the level (this record's own, `IColony` has
    /// none), the citizens, the buildings, the orders and the members.
    pub fn to_compound(&self) -> Compound {
        let mut data = Compound::from([
            (KEY_ID.into(), Tag::Int(self.id)),
            (KEY_NAME.into(), Tag::String(self.name.as_str().into())),
            (KEY_LEVEL.into(), Tag::Int(self.level)),
            (
                KEY_DIMENSION.into(),
                Tag::String(self.dimension.as_str().into()),
            ),
            (KEY_CENTER.into(), nbt::position(self.center)),
            (
                KEY_CITIZENS.into(),
                nbt::compound_list(self.citizens.iter().map(Citizen::to_compound).collect()),
            ),
            (
                KEY_BUILDINGS.into(),
                nbt::compound_list(self.buildings.iter().map(Building::to_compound).collect()),
            ),
            (
                KEY_ORDERS.into(),
                nbt::compound_list(
                    self.orders
                        .iter()
                        .filter_map(WorkOrder::to_compound)
                        .collect(),
                ),
            ),
            (KEY_CHILD_TIME.into(), Tag::Int(self.additional_child_time)),
        ]);
        for (key, tag) in self.members.to_compound() {
            data.insert(key, tag);
        }
        data
    }

    /// Reads a colony. Every field has a defensible default, so a truncated
    /// compound gives a smaller colony rather than nothing — which is Java's
    /// answer too, minus the exception: `loadColony` reads the id, the name, the
    /// centre and the dimension (`Colony.java:725-739`), then lets `read` fill the
    /// rest, and only a thrown exception stops it and returns null (`:740-744`).
    ///
    /// The orders land in the list the way `addWorkOrder` lands them
    /// (`WorkManager.java:286-334`): a fresh id for an order saved with 0
    /// (`:308-312`), one order per id because Java keeps a map keyed by it
    /// (`:333`), and no second order for the same place and building (`:294`).
    /// The `newsystem` marker that gates the whole list is **not** read here: it
    /// belongs to the file, and `crate::persistence` is where it is honoured
    /// (`persistence/mod.rs:465-471`).
    pub fn from_compound(data: &Compound) -> Colony {
        let mut orders: Vec<WorkOrder> = Vec::new();
        let mut counter = 0;
        for mut order in nbt::compounds(data, KEY_ORDERS)
            .into_iter()
            .filter_map(WorkOrder::from_compound)
        {
            if order.id == 0 {
                counter += 1;
                order.id = counter;
            }
            counter = counter.max(order.id);
            orders.retain(|live| live.at != order.at || live.building != order.building);
            match orders.iter().position(|live| live.id == order.id) {
                Some(index) => orders[index] = order,
                None => orders.push(order),
            }
        }
        let mut colony = Colony {
            id: nbt::int(data, KEY_ID).unwrap_or(0),
            name: nbt::text(data, KEY_NAME).unwrap_or_default(),
            level: LEVEL_MIN,
            dimension: nbt::text(data, KEY_DIMENSION).unwrap_or_default(),
            center: nbt::position_in(data, KEY_CENTER).unwrap_or([0, 0, 0]),
            citizens: nbt::compounds(data, KEY_CITIZENS)
                .into_iter()
                .filter_map(Citizen::from_compound)
                .collect(),
            buildings: nbt::compounds(data, KEY_BUILDINGS)
                .into_iter()
                .filter_map(Building::from_compound)
                .collect(),
            // Recomputed from the orders, never read back (`WorkManager.java:274`).
            last_order_id: orders.iter().map(|order| order.id).max().unwrap_or(0),
            orders,
            members: Members::from_compound(data),
            // Java's `getInt` is 0 for an absent key (`:765`): a record saved
            // before the counter existed reads back at zero, like a new colony.
            additional_child_time: nbt::int(data, KEY_CHILD_TIME).unwrap_or(0),
            // Never read back: Java saves no visitors (`Colony.java` writes no
            // NBT for `visitingPlayers`), so a read colony starts visit-less.
            visiting_players: Vec::new(),
        };
        colony.set_level(nbt::int(data, KEY_LEVEL).unwrap_or(LEVEL_MIN));
        colony.release_orphan_claims();
        colony
    }
}

#[cfg(test)]
mod tests {
    use super::super::ordre::OrderState;
    use super::*;

    const OWNER: u128 = 1;
    const FRIEND: u128 = 2;
    const OFFICER: u128 = 3;
    const HUT: [i32; 3] = [10, 64, 10];
    const HUT_KIND: &str = "minecolonies:blockhutbuilder";

    fn colony() -> Colony {
        let mut colony = Colony::new(7, "Bridgewater", "minecraft:overworld", [0, 70, 0], OWNER);
        colony.buildings.push(Building::new(HUT_KIND, HUT, 1));
        colony.members.set(FRIEND, Rank::Friend);
        colony
    }

    fn claimed(colony: &mut Colony, id: i32) {
        let index = colony.orders.iter().position(|order| order.id == id).unwrap();
        colony.orders[index].claim(HUT).expect("the builder takes it");
    }

    #[test]
    fn a_new_colony_is_level_one_with_its_founder_as_owner() {
        let mut colony = colony();
        assert_eq!(colony.level(), 1);
        assert_eq!(colony.members.rank_of(OWNER), Rank::Owner);
        assert_eq!(colony.may(OWNER, Action::PlaceHuts), Ok(()));
        assert_eq!(
            colony.may(FRIEND, Action::PlaceHuts),
            Err(Refusal::LacksAction {
                rank: Rank::Friend,
                action: Action::PlaceHuts
            })
        );
    }

    #[test]
    fn the_level_is_kept_between_one_and_five() {
        let mut colony = colony();
        colony.set_level(9);
        assert_eq!(colony.level(), LEVEL_MAX);
        colony.set_level(-4);
        assert_eq!(colony.level(), LEVEL_MIN);
    }

    #[test]
    fn placing_an_order_hands_out_an_id_and_a_second_one_here_replaces_it() {
        let mut colony = colony();
        let first = colony.place_order(HUT_KIND, HUT, WorkType::Build, 1);
        let second = colony.place_order(HUT_KIND, HUT, WorkType::Upgrade, 2);
        assert_eq!((first, second), (1, 2), "the counter moved anyway, as in Java");
        assert_eq!(colony.orders.len(), 1, "one order where one hut stands");
        assert_eq!(colony.order(first).map(|order| order.work), None);
        assert_eq!(colony.place_order(HUT_KIND, [40, 64, 40], WorkType::Build, 1), 3);
    }

    #[test]
    fn the_counter_is_recomputed_on_read_and_never_reused() {
        let mut colony = colony();
        colony.place_order(HUT_KIND, HUT, WorkType::Build, 1);
        colony.place_order(HUT_KIND, [40, 64, 40], WorkType::Build, 1);
        let mut read = Colony::from_compound(&colony.to_compound());
        assert_eq!(read.last_order_id(), 2, "the highest saved id");
        assert_eq!(
            read.place_order(HUT_KIND, [70, 64, 70], WorkType::Build, 1),
            3,
            "no id is handed out twice"
        );
    }

    #[test]
    fn a_claim_on_a_building_that_is_gone_is_released_on_read() {
        let mut colony = colony();
        let id = colony.place_order(HUT_KIND, HUT, WorkType::Build, 1);
        claimed(&mut colony, id);
        assert_eq!(
            Colony::from_compound(&colony.to_compound())
                .order(id)
                .map(|order| order.state),
            Some(OrderState::Claimed { by: HUT }),
            "the hut exists, so the claim stands"
        );
        colony.buildings.clear();
        assert_eq!(
            Colony::from_compound(&colony.to_compound())
                .order(id)
                .map(|order| order.state),
            Some(OrderState::Open),
            "the hut is gone, so nobody holds the order"
        );
    }

    #[test]
    fn cancelling_needs_the_manage_bit_and_finishing_needs_a_claim() {
        let mut colony = colony();
        let id = colony.place_order(HUT_KIND, HUT, WorkType::Build, 1);
        assert_eq!(
            colony.cancel_order(FRIEND, id),
            Err(OrderRefusal::Denied(Refusal::LacksAction {
                rank: Rank::Friend,
                action: Action::ManageHuts
            }))
        );
        assert!(colony.order(id).is_some(), "a refused cancel changes nothing");
        assert_eq!(
            colony.finish_order(id),
            Err(OrderRefusal::Transition(TransitionRefusal::NotClaimed))
        );
        claimed(&mut colony, id);
        assert_eq!(colony.finish_order(id), Ok(()));
        assert_eq!(colony.order(id), None);

        let other = colony.place_order(HUT_KIND, HUT, WorkType::Build, 1);
        assert_eq!(colony.cancel_order(OWNER, other), Ok(()));
        assert_eq!(colony.order(other), None);
        assert_eq!(
            colony.cancel_order(OWNER, other),
            Err(OrderRefusal::Unknown { id: other })
        );
    }

    #[test]
    fn a_hut_that_is_gone_takes_its_order_with_it() {
        let mut colony = colony();
        let id = colony.place_order(HUT_KIND, HUT, WorkType::Build, 1);
        assert_eq!(
            colony.drop_orders_without_building(),
            Vec::<i32>::new(),
            "the hut stands, so the order stands"
        );
        colony.buildings.clear();
        assert_eq!(colony.drop_orders_without_building(), vec![id]);
        assert_eq!(colony.order(id), None, "Java removes it, it does not park it");
        assert_eq!(colony.last_order_id(), id, "the counter never goes back (:274)");
    }

    #[test]
    fn a_second_hut_of_another_kind_at_the_same_place_keeps_its_order() {
        let mut colony = colony();
        let builder = colony.place_order(HUT_KIND, HUT, WorkType::Build, 1);
        let farmer = colony.place_order("minecolonies:blockhutfarmer", HUT, WorkType::Build, 1);
        assert_eq!(
            colony.orders.len(),
            2,
            "Java compares the structure path and pack as well as the place (:294)"
        );
        assert!(colony.order(builder).is_some());
        assert!(colony.order(farmer).is_some());
    }

    #[test]
    fn the_flat_record_reads_its_orders_without_the_files_marker() {
        // The marker is the *file*'s rule, and `crate::persistence` honours it
        // (`persistence/mod.rs:465-471`). The flat record `persistence::read`
        // builds has no marker of its own (`:395-416`), so reading one here must
        // not drop the orders.
        let record = WorkOrder::new(4, HUT_KIND, HUT, WorkType::Build, 1)
            .to_compound()
            .expect("an open order is saved");
        let flat = Compound::from([
            (KEY_ID.into(), Tag::Int(7)),
            (KEY_ORDERS.into(), nbt::compound_list(vec![record])),
        ]);
        let read = Colony::from_compound(&flat);
        assert_eq!(read.orders.len(), 1, "the flat record is not the file");
        assert_eq!(read.last_order_id(), 4);
    }

    #[test]
    fn an_order_saved_with_id_zero_is_handed_a_fresh_id() {
        let first = WorkOrder::new(0, HUT_KIND, HUT, WorkType::Build, 1)
            .to_compound()
            .expect("open");
        let second = WorkOrder::new(0, HUT_KIND, [40, 64, 40], WorkType::Build, 1)
            .to_compound()
            .expect("open");
        let data = Compound::from([(
            KEY_ORDERS.into(),
            nbt::compound_list(vec![first, second]),
        )]);
        let colony = Colony::from_compound(&data);
        let mut ids: Vec<i32> = colony.orders.iter().map(|order| order.id).collect();
        ids.sort_unstable();
        assert_eq!(ids, vec![1, 2], "an id-less order takes the next id (:308-312)");
        assert_eq!(colony.last_order_id(), 2);
    }

    #[test]
    fn two_orders_saved_with_one_id_are_one_order_and_the_last_wins() {
        let earlier = WorkOrder::new(3, HUT_KIND, HUT, WorkType::Build, 1)
            .to_compound()
            .expect("open");
        let later = WorkOrder::new(3, HUT_KIND, [40, 64, 40], WorkType::Upgrade, 2)
            .to_compound()
            .expect("open");
        let data = Compound::from([(
            KEY_ORDERS.into(),
            nbt::compound_list(vec![earlier, later]),
        )]);
        let colony = Colony::from_compound(&data);
        assert_eq!(colony.orders.len(), 1, "the map is keyed by id (:333)");
        assert_eq!(
            colony.order(3).map(|order| order.work),
            Some(WorkType::Upgrade)
        );
    }

    #[test]
    fn a_building_is_saved_under_javas_keys() {
        let record = Building::new(HUT_KIND, HUT, 3).to_compound();
        assert_eq!(
            nbt::int(&record, "level"),
            Some(3),
            "a building's level is TAG_SCHEMATIC_LEVEL `level` (NbtTagConstants.java:150)"
        );
        assert_eq!(
            nbt::int(&record, "buildingLevel"),
            None,
            "`buildingLevel` is the building event's key, not a building's"
        );
        assert_eq!(nbt::position_in(&record, "location"), Some(HUT));
        assert_eq!(nbt::text(&record, "type").as_deref(), Some(HUT_KIND));
        assert_eq!(
            Building::from_compound(&record),
            Some(Building::new(HUT_KIND, HUT, 3))
        );
    }

    #[test]
    fn a_colony_round_trips_and_nothing_finished_is_saved() {
        let mut colony = colony();
        colony.set_level(4);
        colony.citizens.push(Citizen::new(1, "Ada"));
        colony.citizens.push(Citizen::new(2, "Bram"));
        let id = colony.place_order(HUT_KIND, HUT, WorkType::Build, 1);
        claimed(&mut colony, id);
        colony.orders[0].priority = 3;

        let read = Colony::from_compound(&colony.to_compound());
        assert_eq!(read, colony);
        assert_eq!(read.name, "Bridgewater");
        assert_eq!(read.dimension, "minecraft:overworld");
        assert_eq!(read.center, [0, 70, 0]);

        assert_eq!(colony.finish_order(id), Ok(()));
        assert_eq!(nbt::compounds(&colony.to_compound(), KEY_ORDERS).len(), 0);
    }

    #[test]
    fn a_citizen_keeps_the_entity_it_names_and_a_nameless_one_stays_nameless() {
        let mut colony = colony();
        colony.citizens.push(Citizen::new(1, "Ada").with_entity(42));
        colony.citizens.push(Citizen::new(2, "Bram"));

        let read = Colony::from_compound(&colony.to_compound());
        assert_eq!(read.citizens[0].entity, Some(42), "the hire's entity comes back");
        assert_eq!(read.citizens[1].entity, None, "never a guessed entity");
        let record = read.to_compound();
        let citizens = nbt::compounds(&record, KEY_CITIZENS);
        assert_eq!(nbt::entity(citizens[0], KEY_CITIZEN_ENTITY), Some(42));
        assert!(
            citizens[1].get(&KEY_CITIZEN_ENTITY.into()).is_none(),
            "a nameless citizen writes no entity key, not a zero"
        );
    }

    #[test]
    fn a_citizen_keeps_whether_it_is_a_child() {
        let mut with_child = colony();
        with_child
            .citizens
            .push(Citizen::new(1, "Ada").with_child(true));
        with_child.citizens.push(Citizen::new(2, "Bram"));

        let read = Colony::from_compound(&with_child.to_compound());
        assert_eq!(read, with_child, "the child flag round-trips (`CitizenData.java:1327`, `:1430`)");
        assert!(read.citizens[0].child);
        assert!(!read.citizens[1].child);
        assert!(read.has_children(), "one child citizen suffices (`Colony.java:1846-1857`)");
        let record = read.to_compound();
        let citizens = nbt::compounds(&record, KEY_CITIZENS);
        assert_eq!(
            citizens[0].get(&KEY_CITIZEN_CHILD.into()),
            Some(&Tag::Byte(1)),
            "TAG_CHILD, NbtTagConstants.java:82"
        );
        assert_eq!(
            citizens[1].get(&KEY_CITIZEN_CHILD.into()),
            Some(&Tag::Byte(0)),
            "Java writes the flag either way (`putBoolean`, CitizenData.java:1327)"
        );
        // A record saved before the key existed reads as an adult, like
        // Java's `getBoolean` on an absent key (`:1430`).
        let bare = Citizen::from_compound(&Compound::from([
            (KEY_CITIZEN_ID.into(), Tag::Int(3)),
            (KEY_CITIZEN_NAME.into(), Tag::String("Cato".into())),
        ]))
        .expect("id and name suffice");
        assert!(!bare.child);
        let mut adults = colony();
        adults.citizens.push(Citizen::new(4, "Dee"));
        assert!(!adults.has_children());
        assert!(!colony().has_children(), "an empty record has no child");
    }

    #[test]
    fn a_citizen_keeps_whether_it_is_female() {
        assert_eq!(
            KEY_CITIZEN_FEMALE, "female",
            "TAG_FEMALE (NbtTagConstants.java:488)"
        );
        let mut colony = colony();
        colony.citizens.push(
            Citizen::new(1, "Ada")
                .with_female(true)
                .with_child(true),
        );
        colony.citizens.push(Citizen::new(2, "Bram"));

        let read = Colony::from_compound(&colony.to_compound());
        assert_eq!(read, colony, "the female flag round-trips (`CitizenData.java:1325`, `:1428`)");
        assert!(read.citizens[0].female && read.citizens[0].child);
        assert!(!read.citizens[1].female && !read.citizens[1].child);
        let record = read.to_compound();
        let citizens = nbt::compounds(&record, KEY_CITIZENS);
        assert_eq!(
            citizens[0].get(&KEY_CITIZEN_FEMALE.into()),
            Some(&Tag::Byte(1)),
            "TAG_FEMALE written as a byte, like TAG_CHILD"
        );
        assert_eq!(
            citizens[1].get(&KEY_CITIZEN_FEMALE.into()),
            Some(&Tag::Byte(0)),
            "Java writes the flag either way (`putBoolean`, CitizenData.java:1325)"
        );
        assert!(!Citizen::new(3, "Cato").female, "`new` invents no sex");

        // A record saved before the key existed reads as male, like Java's
        // `getBoolean` on an absent key (`CitizenData.java:1428`), and the two
        // flags stay independent when only one of them is present.
        let bare = Citizen::from_compound(&Compound::from([
            (KEY_CITIZEN_ID.into(), Tag::Int(3)),
            (KEY_CITIZEN_NAME.into(), Tag::String("Cato".into())),
        ]))
        .expect("id and name suffice");
        assert!(!bare.female && !bare.child);
        let only_child = Citizen::from_compound(&Compound::from([
            (KEY_CITIZEN_ID.into(), Tag::Int(4)),
            (KEY_CITIZEN_NAME.into(), Tag::String("Dee".into())),
            (KEY_CITIZEN_CHILD.into(), Tag::Byte(1)),
        ]))
        .expect("id and name suffice");
        assert!(!only_child.female && only_child.child);
        let only_female = Citizen::from_compound(&Compound::from([
            (KEY_CITIZEN_ID.into(), Tag::Int(5)),
            (KEY_CITIZEN_NAME.into(), Tag::String("Edda".into())),
            (KEY_CITIZEN_FEMALE.into(), Tag::Byte(1)),
        ]))
        .expect("id and name suffice");
        assert!(only_female.female && !only_female.child);
    }

    #[test]
    fn a_friend_entering_with_the_messages_on_becomes_a_visitor_once() {
        let mut colony = colony();
        colony.add_visiting_player(FRIEND, true);
        assert_eq!(
            colony.visiting_players,
            vec![FRIEND],
            "a non-manager entering is a visitor (`Colony.java:1632-1634`)"
        );
        colony.add_visiting_player(FRIEND, true);
        assert_eq!(
            colony.visiting_players,
            vec![FRIEND],
            "entering twice is still one visit (`!visitingPlayers.contains(player)`)"
        );
    }

    #[test]
    fn a_manager_never_becomes_a_visitor() {
        let mut colony = colony();
        colony.members.set(OFFICER, Rank::Officer);
        colony.add_visiting_player(OFFICER, true);
        colony.add_visiting_player(OWNER, true);
        assert!(
            colony.visiting_players.is_empty(),
            "managers are excluded even with the messages on (`!rank.isColonyManager()`)"
        );
    }

    #[test]
    fn with_the_messages_off_nobody_enters_and_nobody_leaves() {
        let mut colony = colony();
        colony.add_visiting_player(FRIEND, false);
        assert!(
            colony.visiting_players.is_empty(),
            "the setting off, an entry adds nobody (`Colony.java:1632`)"
        );
        colony.add_visiting_player(FRIEND, true);
        colony.remove_visiting_player(FRIEND, false);
        assert_eq!(
            colony.visiting_players,
            vec![FRIEND],
            "the setting off, an exit removes nobody (`Colony.java:1653`)"
        );
        colony.remove_visiting_player(FRIEND, true);
        assert!(
            colony.visiting_players.is_empty(),
            "with the setting on, leaving takes the player out (`:1655`)"
        );
        colony.remove_visiting_player(FRIEND, true);
        assert!(
            colony.visiting_players.is_empty(),
            "leaving when not visiting changes nothing"
        );
    }

    #[test]
    fn the_visitors_are_never_saved() {
        let mut colony = colony();
        colony.add_visiting_player(FRIEND, true);
        assert_eq!(colony.visiting_players, vec![FRIEND]);
        let record = colony.to_compound();
        assert!(
            record.get(&"visitingPlayers".into()).is_none(),
            "Java writes no NBT for `visitingPlayers` (`Colony.java:272`)"
        );
        assert!(
            record.get(&"visitors".into()).is_none(),
            "nor under `TAG_VISITORS`, which is the tavern's (`NbtTagConstants.java:20`)"
        );
        let read = Colony::from_compound(&record);
        assert!(
            read.visiting_players.is_empty(),
            "a colony read from a compound has nobody visiting"
        );
    }

    #[test]
    fn an_empty_compound_reads_as_an_empty_level_one_colony() {
        let colony = Colony::from_compound(&Compound::new());
        assert_eq!((colony.id, colony.level()), (0, LEVEL_MIN));
        assert!(colony.orders.is_empty());
        assert!(colony.members.iter().next().is_none(), "no member, no owner");
    }
}
