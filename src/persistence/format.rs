//! The colony's save layout, key by key, with Java's sentence for each.
//!
//! Java reference: `core/colony/Colony.java:911-1005` (`write`) and `:760-795`
//! (`read`), the five managers that write *into* the colony's own compound —
//! `core/colony/managers/CitizenManager.java:200-205` and `:173-189`,
//! `core/colony/managers/RegisteredStructureManager.java:249-273` and `:129-176`,
//! `core/colony/workorders/WorkManager.java:226-238` and `:246-276`,
//! `core/colony/permissions/Permissions.java:560-622` and `:330-376`,
//! `core/research/LocalResearchTree.java:344-357` and `:359-368` — and the tag
//! names of `api/util/constant/NbtTagConstants.java`.
//!
//! **Why a table and not a comment.** [`KEYS`] *is* the format: one row per path
//! a written colony contains, and for each row what Java does when the key is
//! missing. A save is not judged against prose but against this table: `mod.rs`
//! walks a full save and asserts both directions — every path it contains is a
//! row here, and every row is a path a save contains. A key added to the writer
//! without a row, or a row left behind by a key that moved, fails a test instead
//! of drifting.
//!
//! **Two `presence` values, and no row is written for a reader that does not
//! exist.** The audit of 23/11/2026 closed the third column this table used to
//! have. `ranks[].name`, `is_initial`, `is_colony_manager` and `is_hostile` were
//! written and read by no code here; Java reads all four back into the rank it
//! builds (`Permissions.java:344-352`), so `access.rs` now reads them too and
//! reports a record that says something else than the compiled ladder.
//! `research.researchTree[].NType` was the other one: `Progress::to_compound`
//! writes the factory id, nothing read it, and a record of another factory was
//! read as a local research — `mod.rs::read_research` checks it before handing
//! the list on.
//!
//! - [`Presence::Required`] — the port refuses the save when the key is absent.
//!   Reserved for the keys whose Java default silently produces a colony that
//!   cannot be told apart from a real one: an id of `0`, an empty dimension, a
//!   missing building list.
//! - [`Presence::Defaulted`] — Java's own default is taken, and the sentence is
//!   in the row. This is the *compatibility* column: a save written by Java with
//!   an old version of the mod must read here exactly as it read there.
//!
//! **`*` in a path** matches the rest of the path, so a record whose keys are
//! mechanical (`center.x`, `center.y`, `center.z`) or whose key is data
//! (`building_modules.<module key>.level`) is one row and not three or fifty.
//! A `*` row is also a claim: "everything below here is read by the module that
//! owns the record". `work.workOrders[].*` and `buildingManager.buildings[].*`
//! are the two that say it about a whole record, and they name that module.
//!
//! **A key that is neither here nor in [`JAVA_UNREAD`] is refused**, by its full
//! path — see `mod.rs::check_keys`. The two tables are the whole list of keys a
//! colony compound may hold: this one for what the port reads, that one for what
//! Java writes and the port does not carry.

/// The version this crate writes: `ColonyConstants.DATA_VERSION`
/// (`api/util/constant/ColonyConstants.java:19`), under `DATA_VERSION_TAG`
/// (`:20`).
pub const KEY_DATA_VERSION: &str = "data_version";
/// `TAG_ID` (`NbtTagConstants.java:8`).
pub const KEY_ID: &str = "id";
/// `TAG_NAME` (`:9`).
pub const KEY_NAME: &str = "name";
/// `TAG_DIMENSION` (`:11`).
pub const KEY_DIMENSION: &str = "dimension";
/// `TAG_CENTER` (`:12`).
pub const KEY_CENTER: &str = "center";
/// **A port key.** Java has no colony level on the root: a colony's level *is*
/// its town hall's `buildingLevel` (`CitizenManager.java:596` reads it that way).
/// The port writes it so a colony whose town hall record was dropped still knows
/// its level, and derives it from the town hall when it is absent.
pub const KEY_LEVEL: &str = "level";
/// `TAG_CITIZEN_MANAGER` (`:57`).
pub const KEY_CITIZEN_MANAGER: &str = "citizenManager";
/// `TAG_BUILDING_MANAGER` (`:56`).
pub const KEY_BUILDING_MANAGER: &str = "buildingManager";
/// `TAG_CITIZENS` (`:19`), the list inside `citizenManager`.
pub const KEY_CITIZENS: &str = "citizens";
/// `TAG_BUILDINGS` (`:13`), the list inside `buildingManager`.
pub const KEY_BUILDINGS: &str = "buildings";
/// `TAG_WORK` (`:21`).
pub const KEY_WORK: &str = "work";
/// `TAG_WORK_ORDERS` (`core/colony/workorders/WorkManager.java:47`).
pub const KEY_WORK_ORDERS: &str = "workOrders";
/// `TAG_NEW_SYSTEM` (`WorkManager.java:48`): `true` once a save is in the
/// request-based order system.
pub const KEY_NEW_SYSTEM: &str = "newsystem";
/// `TAG_RESEARCH` (`NbtTagConstants.java:536`).
pub const KEY_RESEARCH: &str = "research";
/// `TAG_RANKS` (`Permissions.java:47`).
pub const KEY_RANKS: &str = "ranks";
/// `TAG_OWNERS` (`:39`).
pub const KEY_OWNERS: &str = "owners";
/// `TAG_PERMISSIONS` (`:42`).
pub const KEY_PERMISSION_MAP: &str = "permissionMap";
/// `TAG_VERSION` (`:55`), the permissions' own version, not the colony's.
pub const KEY_PERMISSION_VERSION: &str = "permissionVersion";
/// `TAG_OWNER_ID` (`:45`).
pub const KEY_OWNER_ID: &str = "ownerid";
/// `TAG_FLAGS` (`:43`), the action names a rank holds.
pub const KEY_FLAGS: &str = "flags";
/// `TAG_RANK` (`:41`).
pub const KEY_RANK: &str = "rank";
/// `TAG_INITIAL` (`:48`).
pub const KEY_IS_INITIAL: &str = "is_initial";
/// `TAG_COLONY_MANAGER` (`:49`).
pub const KEY_IS_COLONY_MANAGER: &str = "is_colony_manager";
/// `TAG_HOSTILE` (`:50`).
pub const KEY_IS_HOSTILE: &str = "is_hostile";
/// `TAG_BUILDING_TYPE` (`NbtTagConstants.java:140`), inside a building record.
pub const KEY_TYPE: &str = "type";
/// `TAG_LOCATION` (`:145`).
pub const KEY_LOCATION: &str = "location";
/// `TAG_SCHEMATIC_LEVEL` (`:150`), the building's level — *not* the colony's.
pub const KEY_BUILDING_LEVEL: &str = "level";
/// `TAG_IS_BUILT` (`:75`).
pub const KEY_IS_BUILT: &str = "isBuilt";
/// `TAG_DECONSTRUCTED` (`:713`).
pub const KEY_DECONSTRUCTED: &str = "deconstructed";
/// `TAG_PARENT_SCHEM` (`:155`).
pub const KEY_PARENT: &str = "parent";
/// `TAG_BUILDING_MODULES` (`:15`).
pub const KEY_BUILDING_MODULES: &str = "building_modules";
/// `TAG_WORKER` (`:343`).
pub const KEY_WORKER: &str = "worker";
/// `TAG_SATURATION` (`:495`).
pub const KEY_SATURATION: &str = "saturation";
/// `TAG_ASLEEP` (`:496`).
pub const KEY_ASLEEP: &str = "asleep";
/// `TAG_JUST_ATE` (`:84`).
pub const KEY_JUST_ATE: &str = "justAte";

/// How a value is stored. `Position` is the three-int compound
/// `BlockPosUtil.write` builds (`api/util/BlockPosUtil.java:190-197`), which is
/// why a coordinate is a row of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the NBT kinds this format uses, closed on purpose
pub enum TagKind {
    Byte,
    Short,
    Int,
    String,
    Double,
    Position,
    List,
    Compound,
}

/// What the port does when the key is not there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two answers this format allows
pub enum Presence {
    /// The save is refused, with the refusal named in `mod.rs`.
    Required,
    /// Java's default is taken, exactly as `java` describes it.
    Defaulted,
}

/// One row of the format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: a static row of the table
pub struct Key {
    /// The path, relative to the colony compound. `[]` marks a list item, `*`
    /// matches the rest of the path.
    pub path: &'static str,
    pub tag: TagKind,
    pub presence: Presence,
    /// What Java does when this key is absent, with the line that says so.
    pub java: &'static str,
    /// What this port does, when it is not simply Java's answer.
    pub port: &'static str,
}

/// The format, in the order the colony's own compound nests it: identity first,
/// then permissions, then the three managers, then research.
pub const KEYS: &'static [Key] = &[
    Key {
        path: "data_version",
        tag: TagKind::Int,
        presence: Presence::Defaulted,
        java: "Colony.java:913 writes ColonyConstants.DATA_VERSION; no code in the tree reads it back, so an absent version is never noticed",
        port: "read as 0 and accepted; anything above 1 is refused, because a later format read by this one is a guess",
    },
    Key {
        path: "id",
        tag: TagKind::Int,
        presence: Presence::Required,
        java: "Colony.java:916 putInt / :729 getInt — absent reads 0, and a colony of id 0 answers for every unclaimed position",
        port: "refused when absent or not positive",
    },
    Key {
        path: "name",
        tag: TagKind::String,
        presence: Presence::Defaulted,
        java: "Colony.java:920 / :731 getString — absent is the empty name, which a colony may have",
        port: "same",
    },
    Key {
        path: "dimension",
        tag: TagKind::String,
        presence: Presence::Required,
        java: "Colony.java:917 writes dimensionId.location(); :733 reads it with new ResourceLocation(\"\") which throws, and loadColony catches and drops the colony (:740-744)",
        port: "refused when absent or blank; Java's outcome is the same, its reason is an exception",
    },
    Key {
        path: "center",
        tag: TagKind::Position,
        presence: Presence::Defaulted,
        java: "Colony.java:921 BlockPosUtil.write / :732 read — getCompound on a missing key is an empty compound, so the centre reads as the origin",
        port: "the origin, and a repair says so: a colony whose centre moved is a colony the map points at the wrong place",
    },
    Key {
        path: "center.*",
        tag: TagKind::Int,
        presence: Presence::Defaulted,
        java: "BlockPosUtil.java:190-197, three getInt on the coordinates — each absent one is 0",
        port: "same",
    },
    Key {
        path: "level",
        tag: TagKind::Int,
        presence: Presence::Defaulted,
        java: "no such key: Java has no colony level; the town hall's buildingLevel stands in for it (CitizenManager.java:596)",
        port: "port key, written from Colony::level(); on read the town hall decides, and a stored level that disagrees is refused",
    },
    Key {
        path: "ranks",
        tag: TagKind::List,
        presence: Presence::Defaulted,
        java: "Permissions.java:334 — without it, loadRanks() (:164-219) builds the five stock ranks from the fall-through switch",
        port: "same table (Rank::mask in src/colony/permissions.rs:83-98); a rank record outside the five is dropped and named (Repair::RankDropped), because the ladder is an enum",
    },
    Key {
        path: "ranks[].id",
        tag: TagKind::Int,
        presence: Presence::Defaulted,
        java: "Permissions.java:342 getInt — absent is 0, which is the Owner rank",
        port: "same",
    },
    Key {
        path: "ranks[].name",
        tag: TagKind::String,
        presence: Presence::Defaulted,
        java: "Permissions.java:343 writes it, :568 too; :344 reads it back into the Rank it builds, so a save can rename a rank",
        port: "read and compared with the compiled name (src/colony/permissions.rs:57-65); a record that names the rank differently is reported, because a name is not data the port can apply",
    },
    Key {
        path: "ranks[].is_initial",
        tag: TagKind::Byte,
        presence: Presence::Defaulted,
        java: "Permissions.java:344 writes it, :569 too, true for the five stock ranks (:168); :348 reads it as the rank's deletability",
        port: "read and compared; all five compiled ranks are initial, so a record that says false is reported",
    },
    Key {
        path: "ranks[].is_colony_manager",
        tag: TagKind::Byte,
        presence: Presence::Defaulted,
        java: "Permissions.java:345 writes it, :570 too, set on OWNER and OFFICER by the fall-through (:191); :349 reads it",
        port: "read and compared with Rank::is_manager",
    },
    Key {
        path: "ranks[].is_hostile",
        tag: TagKind::Byte,
        presence: Presence::Defaulted,
        java: "Permissions.java:346 writes it, :571 too, set on HOSTILE (:214); :350 reads it",
        port: "read and compared with Rank::is_hostile",
    },
    Key {
        path: "owners",
        tag: TagKind::List,
        presence: Presence::Defaulted,
        java: "Permissions.java:387 getList — empty, and restoreOwnerIfNull (:453-469) then rebuilds the owner from ownerid",
        port: "same, and a colony left with no owner reports it",
    },
    Key {
        path: "owners[].id",
        tag: TagKind::String,
        presence: Presence::Required,
        java: "Permissions.java:391 UUID.fromString(getString) — an empty string throws, and loadColony drops the colony (:740-744)",
        port: "refused when absent or not a UUID; the index of the record is named",
    },
    Key {
        path: "owners[].rank",
        tag: TagKind::Int,
        presence: Presence::Required,
        java: "Permissions.java:400 getInt when permissionVersion >= 3, else :404 OldRank.valueOf(getString); absent reads 0, which is the Owner rank",
        port: "refused when absent: a member handed ownership by omission is not a save this port reads",
    },
    Key {
        path: "permissionMap",
        tag: TagKind::List,
        presence: Presence::Defaulted,
        java: "Permissions.java:353 — without it a rank keeps only the bits upgradePermissions (:228-262) adds, which are the stock table's",
        port: "same, and a map that disagrees with Rank::mask is reported",
    },
    Key {
        path: "permissionMap[].rank",
        tag: TagKind::Int,
        presence: Presence::Defaulted,
        java: "Permissions.java:358 getInt, then ranks.get — a rank the table does not hold is skipped (:359-362)",
        port: "same",
    },
    Key {
        path: "permissionMap[].flags",
        tag: TagKind::List,
        presence: Presence::Defaulted,
        java: "Permissions.java:364 getList — no flags at all",
        port: "same",
    },
    Key {
        path: "permissionMap[].flags[]",
        tag: TagKind::String,
        presence: Presence::Defaulted,
        java: "Permissions.java:366-375 Action.valueOf(name), an unknown name is caught and ignored",
        port: "same, so a flag this port has no enum for cannot grant anything",
    },
    Key {
        path: "permissionVersion",
        tag: TagKind::Int,
        presence: Presence::Defaulted,
        java: "Permissions.java:332 getInt — absent is 0, which is the pre-rank-table format where a rank is an OldRank name (:404)",
        port: "same threshold (< 3 reads a name, >= 3 reads an int); above 5 is refused",
    },
    Key {
        path: "ownerid",
        tag: TagKind::String,
        presence: Presence::Defaulted,
        java: "Permissions.java:424 getString, used by restoreOwnerIfNull (:453-469) when owners no longer holds an owner",
        port: "same, and the restore is reported",
    },
    Key {
        path: "citizenManager",
        tag: TagKind::Compound,
        presence: Presence::Required,
        java: "Colony.java:770 getCompound(TAG_CITIZEN_MANAGER) — an absent key is an empty compound, so the colony reads with no citizens and every job unassigned",
        port: "refused: the port has no backup file to fall back on, and a colony that lost its whole population is not one to load quietly",
    },
    Key {
        path: "citizenManager.citizens",
        tag: TagKind::List,
        presence: Presence::Required,
        java: "CitizenManager.java:178 getList(TAG_CITIZENS) — absent is an empty list, citizens.clear() at :176 having already run",
        port: "refused; an empty list is read as a colony whose population died, which is a legitimate state",
    },
    Key {
        path: "citizenManager.citizens[].id",
        tag: TagKind::Int,
        presence: Presence::Required,
        java: "CitizenData.java:1320 putInt / CitizenDataManager.java:16 getInt — absent is 0, a citizen no factory ever hands out",
        port: "refused, with the index of the record",
    },
    Key {
        path: "citizenManager.citizens[].name",
        tag: TagKind::String,
        presence: Presence::Defaulted,
        java: "CitizenData.java:1321 putString / :1427 getString — absent is the empty name",
        port: "same, and the citizen is reported unnamed",
    },
    Key {
        path: "citizenManager.citizens[].saturation",
        tag: TagKind::Double,
        presence: Presence::Defaulted,
        java: "CitizenData.java:1337 putDouble / :1460 getDouble — absent reads 0.0, which is a starving citizen, not the maximum :526 creates",
        port: "same 0.0, because reading it as full would refill a colony Java starved; the repair says so",
    },
    Key {
        path: "citizenManager.citizens[].asleep",
        tag: TagKind::Byte,
        presence: Presence::Defaulted,
        java: "CitizenData.java:1355 putBoolean / :1479-1482 only when present — absent is false",
        port: "same",
    },
    Key {
        path: "citizenManager.citizens[].justAte",
        tag: TagKind::Byte,
        presence: Presence::Defaulted,
        java: "CitizenData.java:1356 putBoolean / :1485-1487 only when present — absent is false",
        port: "same",
    },
    Key {
        path: "buildingManager",
        tag: TagKind::Compound,
        presence: Presence::Required,
        java: "Colony.java:773 getCompound(TAG_BUILDING_MANAGER) — absent is a colony with no buildings, so no town hall, and none can be founded again",
        port: "refused",
    },
    Key {
        path: "buildingManager.buildings",
        tag: TagKind::List,
        presence: Presence::Required,
        java: "RegisteredStructureManager.java:160-176 getList(TAG_BUILDINGS), an entry whose factory answers null is skipped (:172-176)",
        port: "refused when the list itself is missing; an unreadable entry is dropped and reported, as Java does",
    },
    Key {
        path: "buildingManager.buildings[].*",
        tag: TagKind::Compound,
        presence: Presence::Defaulted,
        java: "one building record: AbstractBuilding.java:376-394 (`serializeNBT`) over AbstractSchematicProvider.java:171-192 — the port writes nine of its keys, and the scan does not descend into this record, so its other keys are ignored exactly as Java ignores them",
        port: "src/building/instance.rs:350-421 owns the record and documents it; an entry with no known type is dropped, per BuildingDataManager.java:35-49",
    },
    Key {
        path: "buildingManager.buildings[].type",
        tag: TagKind::String,
        presence: Presence::Defaulted,
        java: "NbtTagConstants.java:140, looked up by BuildingDataManager.java:38-44 — unknown or absent means no building, and the entry is skipped",
        port: "same, reported",
    },
    Key {
        path: "buildingManager.buildings[].location",
        tag: TagKind::Position,
        presence: Presence::Defaulted,
        java: "NbtTagConstants.java:145, read by BlockPosUtil.read — absent is the origin, and two buildings at the origin collide",
        port: "same; two records at one position are refused before they can collide",
    },
    Key {
        path: "buildingManager.buildings[].location.*",
        tag: TagKind::Int,
        presence: Presence::Defaulted,
        java: "BlockPosUtil.java:190-197, each coordinate 0 when absent",
        port: "same",
    },
    Key {
        path: "buildingManager.buildings[].level",
        tag: TagKind::Int,
        presence: Presence::Defaulted,
        java: "NbtTagConstants.java:150, copied without a guard by AbstractSchematicProvider.java:191",
        port: "clamped to 0..=5 by crate::building::clamp_level",
    },
    Key {
        path: "buildingManager.buildings[].isBuilt",
        tag: TagKind::Byte,
        presence: Presence::Defaulted,
        java: "AbstractBuilding.java:332-339 — absent reads as built when the level is above 0, which is the legacy save path",
        port: "same",
    },
    Key {
        path: "buildingManager.buildings[].deconstructed",
        tag: TagKind::Byte,
        presence: Presence::Defaulted,
        java: "AbstractSchematicProvider.java:182 putBoolean, and :212-215 read only when present",
        port: "absent is false",
    },
    Key {
        path: "buildingManager.buildings[].parent",
        tag: TagKind::Position,
        presence: Presence::Defaulted,
        java: "TAG_PARENT_SCHEM, BlockPos.ZERO meaning none (AbstractSchematicProvider.java:297-306); the port writes no key instead",
        port: "absent is no parent",
    },
    Key {
        path: "buildingManager.buildings[].worker",
        tag: TagKind::Int,
        presence: Presence::Defaulted,
        java: "TAG_WORKER holds a list of {workerId} compounds (WorkerBuildingModule.java:121-135) and a worker whose citizen is gone is skipped (:129-133)",
        port: "a port key as an int: a worker who is not in the citizen list is unassigned and reported",
    },
    Key {
        path: "buildingManager.buildings[].building_modules",
        tag: TagKind::Compound,
        presence: Presence::Defaulted,
        java: "AbstractBuilding.java:349-366 one compound keyed by module key; without it each module reads the building's own compound (:365)",
        port: "absent is no module",
    },
    Key {
        path: "buildingManager.buildings[].building_modules.*",
        tag: TagKind::Compound,
        presence: Presence::Defaulted,
        java: "the module's own compound, keyed by its serialisation key (BuildingEntry.java:206-230, the key is never the runtime id)",
        port: "the key is kept, the level is the only thing a port module holds",
    },
    Key {
        path: "buildingManager.buildings[].building_modules.*.level",
        tag: TagKind::Int,
        presence: Presence::Defaulted,
        java: "no such key: a module reads its building's level instead (AbstractSchematicProvider.java:485-490)",
        port: "port key; a module above its building is dropped on read (src/building/instance.rs:626-637)",
    },
    Key {
        path: "buildingManager.buildings[].customName",
        tag: TagKind::String,
        presence: Presence::Defaulted,
        java: "NbtTagConstants.java:76, written unconditionally at AbstractBuilding.java:382, read at :340-343 — absent keeps the name the building type gave it",
        port: "written unconditionally, as Java writes it (src/building/instance.rs:408-422); absent is the empty name",
    },
    Key {
        path: "buildingManager.buildings[].prestige",
        tag: TagKind::Int,
        presence: Presence::Defaulted,
        java: "NbtTagConstants.java:105, written at AbstractBuilding.java:383, read at :344-347 — absent is 0",
        port: "written unconditionally (src/building/instance.rs:408-422); absent is 0",
    },
    Key {
        path: "work",
        tag: TagKind::Compound,
        presence: Presence::Defaulted,
        java: "Colony.java:795 getCompound(TAG_WORK) — absent is an empty compound, and WorkManager.read (:250-254) then drops every order because newsystem is gone",
        port: "same, and a save that carried orders loses them with a repair naming the count",
    },
    Key {
        path: "work.workOrders",
        tag: TagKind::List,
        presence: Presence::Defaulted,
        java: "WorkManager.java:257 getList(TAG_WORK_ORDERS) — absent is no order",
        port: "same",
    },
    Key {
        path: "work.newsystem",
        tag: TagKind::Byte,
        presence: Presence::Defaulted,
        java: "WorkManager.java:250 — without it read() returns at :254, so every order of a pre-request save is dropped on purpose",
        port: "same, reported",
    },
    Key {
        path: "work.workOrders[].*",
        tag: TagKind::Compound,
        presence: Presence::Defaulted,
        java: "AbstractWorkOrder.java:709-730 writes Java's own order record — `type`, a structure path, a rotation, a stage; the port writes the layout of src/colony/ordre.rs:213-251 instead, and MANQUANT.md §6 says why a file of the port must never be handed to Java",
        port: "read by crate::colony::ordre::WorkOrder::from_compound; a record that does not read is dropped and reported",
    },
    Key {
        path: "research",
        tag: TagKind::Compound,
        presence: Presence::Defaulted,
        java: "Colony.java:786 guards the read with contains(TAG_RESEARCH) — absent is a colony that has researched nothing",
        port: "same",
    },
    Key {
        path: "research.researchTree",
        tag: TagKind::List,
        presence: Presence::Defaulted,
        java: "LocalResearchTree.java:365 getList(TAG_RESEARCH_TREE) — absent is no record",
        port: "same",
    },
    Key {
        path: "research.researchTree[].NType",
        tag: TagKind::Short,
        presence: Presence::Defaulted,
        java: "StandardFactoryController.java:267 putShort(NEW_NBT_TYPE, factory.getSerializationId()), key at :31; :277-283 reads it back with getShort and :305 only then reads Data",
        port: "read before the record: a value other than LOCAL_RESEARCH_ID = 29 (SerializationIdentifierConstants.java:37) is counted and dropped, because LocalResearchFactory.deserialize would read another factory's record as a local research. An element with **no** `NType` is kept whatever its `Type` says — the pre-1.0 class-name spelling, `StandardFactoryController.java:289-301` — because `Progress` then reads it as its own `Data`",
    },
    Key {
        path: "research.researchTree[].Data",
        tag: TagKind::Compound,
        presence: Presence::Defaulted,
        java: "StandardFactoryController.java:268 put(NBT_DATA, factory.serialize(this, object)), key at :30 — the record itself, filled by LocalResearchFactory.serialize (:46-56)",
        port: "read; a record with no envelope is read as its own Data, which is the tolerant side this module keeps for a hand-written `/data merge`",
    },
    Key {
        path: "research.researchTree[].Data.state",
        tag: TagKind::Int,
        presence: Presence::Defaulted,
        java: "LocalResearchFactory.java:49 putInt(TAG_STATE, state.ordinal()); :62 getInt and :69 ResearchState.values()[state], which throws on a number no state holds",
        port: "a state outside the three, or NOT_STARTED, is dropped and counted — one bad record does not cost the colony the others",
    },
    Key {
        path: "research.researchTree[].Data.id",
        tag: TagKind::String,
        presence: Presence::Defaulted,
        java: "LocalResearchFactory.java:50 putString(TAG_ID, id.toString()) — a ResourceLocation, `minecolonies:civilian/keen`; :63 reads it back",
        port: "the `minecolonies:` namespace is dropped, as Progress keys its rows by the path; a `minecraft` branch is re-keyed (LocalResearchTree.java:368-388)",
    },
    Key {
        path: "research.researchTree[].Data.branch",
        tag: TagKind::String,
        presence: Presence::Defaulted,
        java: "LocalResearchFactory.java:51 putString(TAG_BRANCH, branch.toString()), a ResourceLocation; :64 reads it",
        port: "same normalisation as `id`; an unknown namespace is kept, so a record from a removed data pack stays visible",
    },
    Key {
        path: "research.researchTree[].Data.progress",
        tag: TagKind::Int,
        presence: Presence::Defaulted,
        java: "LocalResearchFactory.java:52 putInt(TAG_PROGRESS); :66 getInt — study actions, not ticks",
        port: "absent is 0 (`getInt`), and a negative value is read as 0",
    },
    Key {
        path: "research.researchTree[].Data.depth",
        tag: TagKind::Int,
        presence: Presence::Defaulted,
        java: "LocalResearchFactory.java:53 putInt(TAG_RESEARCH_LVL, depth) — `TAG_RESEARCH_LVL` is `\"depth\"` (ResearchConstants.java:48); :65 getInt",
        port: "absent is 1, the depth a research starts at, clamped to the tree's maximum",
    },
];

/// Whether this module reads the key at `path`.
///
/// Four ways to match, and the reader and the test now share them: the row names
/// the path, the row ends in `.*` and names a prefix of it (a record another
/// module owns), or the path is a *container* some documented path lives in
/// (`ranks[]` is documented by `ranks[].id`, because a compound with no leaf of
/// its own is only ever as interesting as its leaves).
///
/// `mod.rs::check_keys` calls it on every key of a save. A key it answers `true`
/// for is a key the reader knows; a key it answers `false` for goes to
/// [`java_writes`], and a key both reject is refused by name.
pub fn modelled(path: &str) -> bool {
    KEYS.iter().any(|key| {
        key.path == path
            || key
                .path
                .strip_suffix(".*")
                .is_some_and(|prefix| path.starts_with(prefix))
            || key
                .path
                .strip_prefix(path)
                .is_some_and(|rest| rest.starts_with('.') || rest.starts_with('['))
    })
}

/// The keys Java's own `Colony.write` puts in a colony compound that this module
/// does not read, with the line that writes each.
///
/// **Why a table and not a silence.** `Colony.write` (`:911-1009`) plus the seven
/// keys of `Permissions.savePermissions` (`Permissions.java:560-622`) and the two
/// of `RegisteredStructureManager.write` (`:249-273`) are the *whole* list of keys
/// a colony file may hold: thirty-three at the root and three inside a record.
/// The port models fourteen of the root; the rest are not errors — the colony is
/// real, the port just does not carry that part — so `mod.rs` counts them in
/// [`crate::persistence::Repair::UnmodelledKeys`] instead of refusing. A rewrite
/// drops them, which is what `MANQUANT.md` §1 and §8 say.
///
/// Every entry here is **reachable**: it is a key of a compound `mod.rs::scan`
/// reads whole (the colony root, `buildingManager`, or a permission record). A
/// record owned by another module — a citizen, a building, a work order, a
/// research — is not scanned, so its extra keys are ignored as Java ignores them,
/// and its unread keys are documented in the line that describes the record
/// instead (the `Type` of the pre-1.0 research factory, for instance, is in the
/// `research.researchTree[].NType` row).
///
/// A key that is **neither here nor in [`KEYS`]** is a file no version of
/// MineColonies wrote, and is refused by its full path.
pub const JAVA_UNREAD: &[(&str, &str)] = &[
    // `Colony.write`, root.
    ("mercenaryUseTime", "Colony.java:923, the last use of a mercenary"),
    ("childTime", "Colony.java:925, the bonus time a child brings"),
    ("visitManager", "VisitorManager.java:167, the visitor roster and its next id"),
    ("animalManager", "Colony.java:942"),
    ("graveManager", "Colony.java:946"),
    ("event_manager", "EventManager.java:262, the colony events and their current id"),
    ("stat_manager", "StatisticsManager.java:204, the daily statistics"),
    ("quest_manager", "Colony.java:956"),
    ("event_desc_manager", "Colony.java:957"),
    ("eventstructure_manager", "EventStructureManager.java:210, the schematics an event placed"),
    ("raidable", "RaidManager.java:978"),
    ("nightsRaid", "RaidManager.java:979"),
    ("difficulty", "RaidManager.java:980"),
    ("delay", "RaidManager.java:981"),
    ("raidhistory", "RaidManager.java:988"),
    ("waypoints", "Colony.java:973"),
    ("freeBlocks", "Colony.java:981"),
    ("freePositions", "Colony.java:991"),
    ("abandoned", "Colony.java:993, the hours since the owner last came online"),
    ("requestManager", "Colony.java:994"),
    ("pack", "Colony.java:995"),
    ("autoDelete", "Colony.java:996"),
    ("teamcolor", "Colony.java:997"),
    ("colonyflag", "Colony.java:998"),
    ("lastOnlineTime", "Colony.java:999"),
    ("textstyle", "Colony.java:1000"),
    ("namestyle", "Colony.java:1001"),
    ("colonyday", "Colony.java:1002"),
    ("townhall_settings", "Colony.java:1006, `BuildingModules.TOWNHALL_SETTINGS.key`"),
    ("travellingData", "Colony.java:1008"),
    ("connectionmanager", "Colony.java:1009"),
    // `Permissions.savePermissions`, root. `owner` and `fully_abandoned` are
    // named in `src/colony/MANQUANT.md` §2; the port has neither a name table nor
    // an abandoned state.
    ("owner", "Permissions.java:612, the owner's *name* — absent when the name is unknown"),
    ("fully_abandoned", "Permissions.java:620"),
    // Inside a record the port does read.
    ("owners[].name", "Permissions.java:583 putString(TAG_NAME) — read at :394-398 when the profile cache does not know the uuid"),
    (
        "buildingManager.building_extensions",
        "NbtTagConstants.java:14, written at RegisteredStructureManager.java:261",
    ),
    (
        "buildingManager.leisureSites",
        "NbtTagConstants.java:46, written at RegisteredStructureManager.java:271",
    ),
];

/// The line that writes `path` if it is one of Java's own keys this module does
/// not read, `None` otherwise.
pub fn java_writes(path: &str) -> Option<&'static str> {
    JAVA_UNREAD
        .iter()
        .find(|(known, _)| *known == path)
        .map(|(_, line)| *line)
}

/// The path a walker reports, with a module's dynamic key replaced by `*`
/// (`building_modules.work.level` → `building_modules.*.level`). Test-only, like
/// the walk in `mod.rs`.
#[cfg(test)]
pub fn normalise(path: &str) -> String {
    const MODULES: &str = "buildingManager.buildings[].building_modules.";
    let Some(rest) = path.strip_prefix(MODULES) else {
        return path.to_owned();
    };
    match rest.split_once('.') {
        Some((_key, tail)) => format!("{MODULES}*.{tail}"),
        None => format!("{MODULES}*"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_rows_describe_the_same_path() {
        for (index, key) in KEYS.iter().enumerate() {
            for other in &KEYS[index + 1..] {
                assert_ne!(key.path, other.path, "two rows, one path");
            }
        }
    }

    #[test]
    fn every_row_carries_a_java_sentence() {
        for key in KEYS {
            assert!(
                key.java.contains(".java:"),
                "{} has no Java line to cite: \"{}\"",
                key.path,
                key.java
            );
            assert!(!key.port.is_empty(), "{} says nothing about the port", key.path);
        }
    }

    #[test]
    fn every_java_key_the_port_does_not_read_carries_its_line() {
        for (path, java) in JAVA_UNREAD {
            assert!(
                java.contains(".java:"),
                "`{path}` has no Java line to cite: \"{java}\""
            );
            assert!(
                !modelled(path),
                "`{path}` is both a row of KEYS and a key Java writes unread"
            );
        }
        for (index, (path, _)) in JAVA_UNREAD.iter().enumerate() {
            for (other, _) in &JAVA_UNREAD[index + 1..] {
                assert_ne!(path, other, "two entries, one path");
            }
        }
        assert_eq!(
            JAVA_UNREAD.len(),
            36,
            "thirty-three root keys of a colony compound plus three inside a record"
        );
    }

    #[test]
    fn the_required_rows_are_the_ones_the_reader_refuses_on() {
        let required: Vec<&str> = KEYS
            .iter()
            .filter(|key| key.presence == Presence::Required)
            .map(|key| key.path)
            .collect();
        assert_eq!(
            required,
            vec![
                "id",
                "dimension",
                "owners[].id",
                "owners[].rank",
                "citizenManager",
                "citizenManager.citizens",
                "citizenManager.citizens[].id",
                "buildingManager",
                "buildingManager.buildings",
            ],
            "every required row is a refusal named in mod.rs, and nothing else is"
        );
    }

    /// The audit's first rule, as a test: `Presence` has no third answer any
    /// more, so a row cannot be written "for Java's eyes only". The behavioural
    /// half — that the reader really consumes each row — is one test per fixed
    /// key in `mod.rs`, and the rank fields of `access.rs`.
    ///
    /// This is the cross-check the runtime scan needs: `modelled` is what
    /// `check_keys` asks about every key of a save, so a row its own matcher does
    /// not recognise would make the reader refuse a key the table documents.
    #[test]
    fn every_row_names_a_key_the_matcher_recognises() {
        for key in KEYS {
            assert!(
                modelled(key.path),
                "`{}` is a row that `modelled` does not recognise",
                key.path
            );
        }
    }
}
