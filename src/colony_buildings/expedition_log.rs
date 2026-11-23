//! One expedition: the worker the nether sent away, what it fought, what it
//! carried, and what came back.
//!
//! Java reference: `core/colony/buildings/modules/expedition/ExpeditionLog.java`
//! (402 lines), the module that owns it —
//! `core/colony/buildings/modules/ExpeditionLogModule.java` (58 lines, key
//! `expedition` at `:17`, the research gate at `:46-52`) — and the only writer,
//! `core/entity/ai/workers/production/EntityAIWorkNether.java` (`:331-334`,
//! `:350`, `:476-499`, `:572`, `:593`, `:787-806`).
//!
//! **What was missing and what this file adds.** [`super::key`] already carries
//! [`ModuleKey::NetherWorkerExpedition`] and [`super::gate`] already answers
//! `Gate::Research("netherexpeditionlog")` for it, but no type carried the
//! *content* of that module: Java's `ExpeditionLog` is the one object the log
//! window draws (`ExpeditionLogModuleWindow.java:62-85`) and the one object the
//! worker updates live. That is this file, and nothing else: no second module
//! table, no second gate — [`MODULE`] names the key and a test holds the two
//! together.
//!
//! | What | Java | Here |
//! | --- | --- | --- |
//! | the six states | `:41-49` | [`Status`] |
//! | the two stats, and **only** two | `:54-58` | [`StatType`] |
//! | the seven fields | `:60-66` | [`ExpeditionLog`] |
//! | reset / status / citizen / killed | `:73-159` | [`ExpeditionLog::reset`], [`ExpeditionLog::set_status`], [`ExpeditionLog::set_citizen`], [`ExpeditionLog::set_killed`] |
//! | equipment, mobs, loot | `:165-231` | [`ExpeditionLog::set_equipment`], [`ExpeditionLog::add_mob`], [`ExpeditionLog::add_loot`] |
//! | the file | `:237-324` | [`ExpeditionLog::to_tag`], [`ExpeditionLog::from_tag`] |
//! | the view's payload | `:330-401` | [`ExpeditionLog::to_compound`], [`ExpeditionLog::from_compound`] |
//!
//! **Two formats, because Java has two.** The file is written in Java's own keys
//! — the nine tags of `:31-39`, vanilla's `ItemStack.save` for one equipment slot
//! and the `ItemStorageFactory` record for one loot line — so a save this port
//! writes is one a Java server reads. The view's payload is a [`Compound`] like
//! every other message in this port (`network/common.rs:15-19`: "`Compound` is
//! the wire here, not the save file"), so the port's own reader can be strict
//! where a buffer would underflow, and Java's ordinal (`:332`, `:367`) becomes a
//! name — `RequestState`'s own warning about renumbered ordinals
//! (`api/colony/requestsystem/request/RequestState.java:84-90`) is why.
//!
//! **Tolerance, stated once and held everywhere.** On the file path, an
//! **absent** key is Java's default — `getInt` is 0, `getString` is `""`,
//! `getCompound` is empty, `getList` is empty (`:281-323`) — and a test pins each
//! one. A **present** key holding the wrong tag kind is [`Refusal::WrongKind`],
//! which is the port's own answer: Java's getters would answer their zero and the
//! value would be lost without a trace. **That tolerance stops at the seven keys
//! of the log itself**: a record *inside* `equip`, `mobs` or `loot` has its own
//! reader (`ItemStack.save`/`ItemStack.of`, `ItemStorageFactory`), and where that
//! reader's own default is an empty item the port refuses instead — the two cases
//! are named on [`stack_of`] and on [`loot_of_record`].
//!
//! On the wire path every field is required, as `readVarInt`/`readUtf`/`readDouble`
//! are in Java (`:367-399`), and the refusal is
//! [`crate::network::common::Refusal`]'s own, passed through as
//! [`Refusal::Wire`].
//!
//! **Three premises of the brief are false, and are corrected rather than
//! worked around:**
//!
//! 1. **There are nine tags, not ten.** `:31-39` declares `status`, `id`, `name`,
//!    `stats`, `equip`, `mobs`, `type`, `count`, `loot` — and `type` and `count`
//!    (`:37-38`) are the fields *inside* a mob record, so the log's own compound
//!    has seven keys, not nine. [`TAGS`] is the nine names, in Java's order.
//! 2. **`id` is an *entity* id, not a citizen id** (`:145`): `AbstractEntityCitizen`
//!    does not override `Entity.getId()`, so `citizen.getId()` is the network id
//!    of the entity, and it is 0 as soon as the entity is gone — which is exactly
//!    why [`ExpeditionLog::set_killed`] zeroes it (`:157`) and why the name is
//!    *not* zeroed (`:113`, "does not reset when killed"). A
//!    [`crate::colony::Citizen`] is therefore **not** constructible from this
//!    pair, and this file does not pretend otherwise; `MANQUANT.md` §10.2 says
//!    what Java would have to write instead (`getCitizenData().getId()`) for the
//!    pair to be a citizen identity.
//! 3. **`StatType` has exactly two members and the comment says why** (`:51-58`):
//!    the other interesting values live half in `Data`, half in attributes, and
//!    not all of them persist the same value that was captured. The port does not
//!    add a third, and a test counts them.
//!
//! **What is not here** (each line in `MANQUANT.md`): the live entity
//! [`ExpeditionLog::set_citizen`] reads from, the registry `EntityType<?>` of a
//! mob, `ItemStorage`, and `FriendlyByteBuf`. The port keeps the *values* — a
//! registry name, an item with its components, an amount — and names what it
//! cannot keep.
//!
//! **Pure data, pure rules.** No host call, no clock, no thread, no file: the
//! same choice `crate::colony`, `crate::inventory` and `crate::building` made, and
//! what lets every rule below be tested with no game and no prepared resources.

use std::collections::BTreeMap;

use mod_api::{Compound, Identifier, Tag};

use crate::inventory::ItemName;
use crate::network::common::ItemStack;

use super::key::ModuleKey;

/// The module key whose content this log is (`BuildingModules.java:630-631`,
/// `new BuildingEntry.ModuleProducer<>("netherworker_expedition", …)`). The gate
/// itself is [`super::gate`]'s (`ExpeditionLogModule.java:46-52`, already ported);
/// this constant exists so a caller that has a log need not spell the key twice,
/// and a test holds the two together.
pub const MODULE: ModuleKey = ModuleKey::NetherWorkerExpedition;

/// The nine names `:31-39` declares, in Java's order. Seven are keys of the log's
/// own compound, two (`type`, `count`) are keys inside each mob record.
pub const TAGS: [&str; 9] = [
    TAG_STATUS, TAG_ID, TAG_NAME, TAG_STATS, TAG_EQUIPMENT, TAG_MOBS, TAG_TYPE, TAG_COUNT, TAG_LOOT,
];

/// `TAG_STATUS` (`:31`).
pub const TAG_STATUS: &str = "status";
/// `TAG_ID` (`:32`). The **entity** id, see the module doc.
pub const TAG_ID: &str = "id";
/// `TAG_NAME` (`:33`).
pub const TAG_NAME: &str = "name";
/// `TAG_STATS` (`:34`).
pub const TAG_STATS: &str = "stats";
/// `TAG_EQUIPMENT` (`:35`) — `equip`, not `equipment`.
pub const TAG_EQUIPMENT: &str = "equip";
/// `TAG_MOBS` (`:36`).
pub const TAG_MOBS: &str = "mobs";
/// `TAG_TYPE` (`:37`) — a mob record's registry name (`:261`).
pub const TAG_TYPE: &str = "type";
/// `TAG_COUNT` (`:38`) — a mob record's count (`:262`).
pub const TAG_COUNT: &str = "count";
/// `TAG_LOOT` (`:39`).
pub const TAG_LOOT: &str = "loot";

/// `ItemStack.save` writes the registry name under this key. **Not** the same
/// field as [`TAG_ID`] even though Java spells both `id`: this one is inside an
/// equipment or loot record, `:240` is at the top of the log.
const ITEM_ID: &str = "id";
/// `ItemStack.save`'s count, a **byte**.
const ITEM_COUNT: &str = "Count";
/// `ItemStack.save`'s component patch, absent when the stack has none. 1.20.1
/// calls it `tag`; 26.3 writes components, which is what the port's
/// [`ItemStack::data`] carries (`network/common.rs:600-603`).
const ITEM_TAG: &str = "tag";

/// `ItemStorageFactory.TAG_STACK` (`core/colony/crafting/ItemStorageFactory.java:28`).
const LOOT_STACK: &str = "stack";
/// `ItemStorageFactory.TAG_SIZE` (`:23`) — the amount, and the number Java's own
/// reader trusts (`:81`).
const LOOT_SIZE: &str = "size";
/// `ItemStorageFactory.TAG_SHOULDIGNOREDAMAGE` (`:38`).
const LOOT_IGNORE_DAMAGE: &str = "ignoreDamage";
/// `ItemStorageFactory.TAG_SHOULDIGNORENBT` (`:33`).
const LOOT_IGNORE_NBT: &str = "ignoreNBT";

/// `StandardFactoryController.NEW_NBT_TYPE` (`:31`) — the factory id of a
/// `StandardFactoryController.serialize` record (`:266-267`).
const FACTORY_TYPE: &str = "NType";
/// `StandardFactoryController.NBT_DATA` (`:30`).
const FACTORY_DATA: &str = "Data";
/// `SerializationIdentifierConstants.ITEM_STORAGE_ID` (`:35`), the id
/// `ItemStorageFactory.getSerializationId` answers (`:106-110`) and the only
/// factory this log ever stores (`:270`).
pub const ITEM_STORAGE_FACTORY: i16 = 27;

/// The largest count one equipment slot can carry: `ItemStack.save` writes
/// `Count` as a **signed byte** (`putByte("Count", (byte) this.count)`), so 127 is
/// the widest number that survives. Vanilla's own ceiling is 64, so a bigger
/// stack is already outside the game's model — the port refuses it instead of
/// letting the cast wrap it into a negative count.
///
/// **The vanilla line is not in this repository** — `item/ItemStack.java` is not
/// part of `minecolonies-src`, and this container has no decompiled copy, so the
/// byte width is the premise this constant rests on. `RAPPORT_AUDIT_EXPEDITION.md`
/// §5 says so; the game cannot reach 128 either way, so the refusal is safe if the
/// premise were wrong.
pub const MAX_EQUIPMENT_COUNT: i32 = i8::MAX as i32;

/// The six states of `ExpeditionLog.Status` (`:41-49`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: the six constants of :41-49, in Java's order
pub enum Status {
    /// `NONE`, the state of a log that has never run: the field's initialiser
    /// (`:60`) and what `reset` puts back (`:75`).
    #[default]
    None,
    /// `STARTING`: the worker has reset the log and is walking to the portal
    /// (`EntityAIWorkNether.java:332-334`).
    Starting,
    /// `IN_PROGRESS`: the worker is through the portal and the equipment has been
    /// logged (`:350-351`).
    InProgress,
    /// `RETURNING_HOME`: the processed results are being put back in the worker's
    /// inventory (`:572`).
    ReturningHome,
    /// `COMPLETED`: the trip is over and the results are empty (`:593`).
    Completed,
    /// `KILLED`: the worker died during the fight (`:481-483`: the check at `:481`,
    /// `setKilled` at `:483`).
    Killed,
}

impl Status {
    /// The six, in Java's declaration order — which is also the **ordinal** of
    /// `buf.writeVarInt(this.status.ordinal())` (`:332`). The port writes names,
    /// but this order is what a Java buffer holds and what a test can check.
    pub const ALL: [Status; 6] = [
        Status::None,
        Status::Starting,
        Status::InProgress,
        Status::ReturningHome,
        Status::Completed,
        Status::Killed,
    ];

    /// The constant's name, which is what `:239` writes into the file.
    pub fn name(self) -> &'static str {
        match self {
            Status::None => "NONE",
            Status::Starting => "STARTING",
            Status::InProgress => "IN_PROGRESS",
            Status::ReturningHome => "RETURNING_HOME",
            Status::Completed => "COMPLETED",
            Status::Killed => "KILLED",
        }
    }

    /// The constant named `name`, or `None`. This is Guava's
    /// `Enums.getIfPresent(Status.class, …)` (`:281`), which matches on the
    /// constant's own name and nothing else.
    pub fn parse(name: &str) -> Option<Status> {
        Status::ALL.into_iter().find(|status| status.name() == name)
    }
}

impl std::fmt::Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// The two stats a log captures (`:54-58`), and the reason there are only two is
/// the comment at `:51-53`: the other candidates are split between `Data` and
/// attributes, and not all of them persist the value that was captured. **Do not
/// add a third**: it would be a stat Java never writes and never reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: the two constants of :54-58
pub enum StatType {
    /// `HEALTH` — `citizen.getHealth()`, a **float**, widened at `:147`.
    Health,
    /// `SATURATION` — `citizen.getCitizenData().getSaturation()`, a double
    /// (`:148`).
    Saturation,
}

impl StatType {
    /// The two, in Java's declaration order — the order the wire writes them in
    /// (`:336-339`, `:373-376`), where the file writes them by name.
    pub const ALL: [StatType; 2] = [StatType::Health, StatType::Saturation];

    /// The constant's name (`:246` derives the key from it, and so does this).
    pub fn name(self) -> &'static str {
        match self {
            StatType::Health => "HEALTH",
            StatType::Saturation => "SATURATION",
        }
    }

    /// The file's key: `entry.getKey().name().toLowerCase(Locale.US)` (`:246`),
    /// i.e. the constant's name lowercased **in ASCII** — `Locale.US` is what
    /// keeps the Turkish dotless `i` out of a Turkish server's save. Both names
    /// are ASCII, so a literal is the same string without the locale.
    pub fn key(self) -> &'static str {
        match self {
            StatType::Health => "health",
            StatType::Saturation => "saturation",
        }
    }
}

/// The registry name of a mob, `minecraft:zombie` — what `EntityType<?>` is
/// keyed by (`:261`, `ForgeRegistries.ENTITY_TYPES.getKey(entry.getKey())`).
///
/// **Why this is not [`ItemName`].** That type is a *registry name* too, and its
/// doc says so, but its name is about items; a mob stored in an `ItemName` would
/// read as an item at every call site. The charset check is the same one —
/// [`Identifier::parse`], the engine's own (`horizon-core/src/identifier.rs:65-76`)
/// — and `MANQUANT.md` §10.5 asks for one shared `RegistryName` so this type can
/// disappear.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MobKind(String);

impl MobKind {
    /// `None` for a name the engine cannot parse, and for the empty path
    /// `Identifier::parse` accepts.
    pub fn new(name: &str) -> Option<MobKind> {
        let name = name.trim();
        if name.is_empty() {
            return None;
        }
        let id = Identifier::parse(name).ok()?;
        if id.path().is_empty() {
            return None;
        }
        Some(MobKind(id.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for MobKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// One loot line: what was picked up and how much of it.
///
/// Java stores `Map<ItemStorage, ItemStorage>` and uses it as a **set with an
/// amount** (`:220-231`): the key is the same object as the value, `merge` sums
/// the two amounts, and `ItemStorage.equals` compares the item, its damage and
/// its components but **not** the amount (`api/crafting/ItemStorage.java:255-273`,
/// `hashCode` on the item alone at `:247-253`). So two stacks of the same item
/// with the same components are one line, and that is what this struct is.
///
/// `stack` carries the item and its components with the count **normalised to
/// 1**: the count is `amount`, and `ItemStorageFactory.deserialize` forces the
/// stack's own count to 1 for exactly that reason (`ItemStorageFactory.java:79-81`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loot {
    pub stack: ItemStack,
    pub amount: i32,
}

/// The seven fields of one expedition (`:60-66`), with the rules of `:73-231`.
///
/// **`PartialEq` without `Eq`**: a stat is a `double` (`:63`), so the record can
/// be compared but not totally ordered — the same reason
/// [`super::refusal::Refusal`] says it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExpeditionLog {
    /// `:60`, `NONE`.
    status: Status,
    /// `:61`. The **entity** id (`:145`), 0 when there is nobody (`:139`,
    /// `:157`).
    id: i32,
    /// `:62`, `null` when there is no name (`:140`) or the file wrote `""`
    /// (`:284`).
    name: Option<String>,
    /// `:63`. Sparse on purpose: a log that never captured a citizen has **no**
    /// stats, and `getStat` answers 0.0 for both (`:126-129`).
    stats: BTreeMap<StatType, f64>,
    /// `:64`. A **slot list**: a stack may be empty (`:163-174`), and the
    /// position is part of the meaning — slot 0 is the sword
    /// (`EntityAIWorkNether.java:790-797`).
    equipment: Vec<ItemStack>,
    /// `:65`. A count per mob type.
    mobs: BTreeMap<MobKind, i32>,
    /// `:66`, as a set with an amount — [`Loot`].
    loot: Vec<Loot>,
}

/// The four values `setCitizen` reads off a live `AbstractEntityCitizen`
/// (`:135-150`), handed over as data because a wasm mod has no entity to point
/// at.
#[derive(Clone, Debug, PartialEq)]
pub struct OnExpedition {
    /// `citizen.getId()` (`:145`) — the **entity** id, not the citizen id. The
    /// module doc explains why this is not a [`crate::colony::Citizen`] id.
    pub entity_id: i32,
    /// `citizen.getCitizenData().getName()` (`:146`).
    pub name: String,
    /// `citizen.getHealth()` (`:147`) — a `float` in Java, widened by the
    /// `(double)` cast of that line, and kept as a `f32` here so the widening is
    /// the caller's one step and not a precision the log invented.
    pub health: f32,
    /// `citizen.getCitizenData().getSaturation()` (`:148`) — a `double`.
    pub saturation: f64,
}

impl ExpeditionLog {
    /// A log that has never run: the field initialisers of `:60-66`.
    pub fn new() -> ExpeditionLog {
        ExpeditionLog::default()
    }

    /// `:73-82` — "only call this when the next expedition is actually about to
    /// begin, so that the player can see the results of the last expedition for as
    /// long as possible".
    ///
    /// Seven fields, seven resets, and no more: the status goes back to `NONE`,
    /// the id to 0, the name to `null`, and the four collections are emptied
    /// (`:78-81`). Java writes `this.equipment = Collections.emptyList()`
    /// (`:79`) where this empties the `Vec`; the two are indistinguishable
    /// because nothing holds a reference to the list across the call.
    pub fn reset(&mut self) {
        self.status = Status::None;
        self.id = 0;
        self.name = None;
        self.stats.clear();
        self.equipment.clear();
        self.mobs.clear();
        self.loot.clear();
    }

    /// `:88-91`.
    pub fn status(&self) -> Status {
        self.status
    }

    /// `:97-100`. **No transition table**: Java assigns whatever it is given, and
    /// the worker does go `KILLED` → `STARTING` on the next trip
    /// (`EntityAIWorkNether.java:332-334` after `:481`). A guard here would be a
    /// rule Java does not have.
    pub fn set_status(&mut self, status: Status) {
        self.status = status;
    }

    /// `:106-109` — the entity id, or 0.
    pub fn id(&self) -> i32 {
        self.id
    }

    /// `:116-119` — the name, or `None`. "does not reset when killed" (`:113`).
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// `:126-129` — the value captured for that stat, or `0.0` when this
    /// expedition never captured it. `getOrDefault(stat, 0.0)`.
    pub fn stat(&self, stat: StatType) -> f64 {
        self.stats.get(&stat).copied().unwrap_or(0.0)
    }

    /// `:135-150`, in both branches.
    ///
    /// `None` clears **three** fields — the id, the name and the stats
    /// (`:139-141`) — and leaves the status, the equipment, the mobs and the loot
    /// alone. `Some` writes the id, the name and both stats (`:145-148`), and
    /// replaces them wholesale: a stat that is already there is overwritten, never
    /// merged.
    pub fn set_citizen(&mut self, citizen: Option<OnExpedition>) {
        match citizen {
            None => {
                self.id = 0;
                self.name = None;
                self.stats.clear();
            }
            Some(citizen) => {
                self.id = citizen.entity_id;
                self.name = Some(citizen.name);
                self.stats.insert(StatType::Health, f64::from(citizen.health));
                self.stats
                    .insert(StatType::Saturation, citizen.saturation);
            }
        }
    }

    /// `:155-159` — the citizen died, which ends the expedition.
    ///
    /// Two fields and no more: the id is zeroed **so nothing points at a dead
    /// entity**, the status becomes `KILLED`, and the name and the stats stay
    /// exactly as they were — the log window still shows who died
    /// (`ExpeditionLogModuleWindow.java:68` draws a skull on `KILLED`, and
    /// `:84-85` still reads both stats).
    pub fn set_killed(&mut self) {
        self.id = 0;
        self.status = Status::Killed;
    }

    /// `:165-168` — the slots, some of them empty.
    pub fn equipment(&self) -> &[ItemStack] {
        &self.equipment
    }

    /// `:176-181` — the equipment is **copied** (`ItemStack::copy` per stack,
    /// `:178-180`), so a caller that mutates its own list does not edit the log.
    ///
    /// The one refusal is this port's: a count past [`MAX_EQUIPMENT_COUNT`] has
    /// nowhere to go in vanilla's byte (`ItemStack.save`), and the log must not
    /// hold a value it cannot write back. Java cannot reach the case — a stack's
    /// count is at most 64.
    pub fn set_equipment(&mut self, equipment: &[ItemStack]) -> Result<(), Refusal> {
        for stack in equipment {
            if stack.count > MAX_EQUIPMENT_COUNT {
                return Err(Refusal::CountTooLarge {
                    count: stack.count,
                    max: MAX_EQUIPMENT_COUNT,
                });
            }
        }
        self.equipment = equipment.to_vec();
        Ok(())
    }

    /// `:188-194` — the mobs, **highest count first**.
    ///
    /// Java's sort is `comparingInt(Tuple::getB).reversed()` over a `HashMap`'s
    /// entry set (`:190-193`), so its order between two equal counts is the hash
    /// map's and nobody can predict it. Here the iteration starts ordered by name
    /// (a `BTreeMap`) and the sort is **stable**, so equal counts keep that order:
    /// deterministic, and the only difference a player could ever see is which of
    /// two mobs with the same count is drawn first.
    pub fn mobs(&self) -> Vec<(&MobKind, i32)> {
        let mut out: Vec<(&MobKind, i32)> = self
            .mobs
            .iter()
            .map(|(kind, count)| (kind, *count))
            .collect();
        out.sort_by(|a, b| b.1.cmp(&a.1));
        out
    }

    /// `:200-203` — `merge(mobType, 1, Integer::sum)`: one more of that type.
    ///
    /// `saturating_add` where Java's `+` wraps: a count past `i32::MAX` is a
    /// corrupt counter either way, and a negative one would sort to the bottom as
    /// if the mob had never been met.
    pub fn add_mob(&mut self, mob: MobKind) {
        let count = self.mobs.get(&mob).copied().unwrap_or(0);
        self.mobs.insert(mob, count.saturating_add(1));
    }

    /// `:209-214` — the loot lines, **highest amount first**.
    ///
    /// Same stable-sort note as [`ExpeditionLog::mobs`], with the insertion order
    /// as the tie-break: the first time a stack of that item was picked up.
    pub fn loot(&self) -> Vec<&Loot> {
        let mut out: Vec<&Loot> = self.loot.iter().collect();
        out.sort_by(|a, b| b.amount.cmp(&a.amount));
        out
    }

    /// `:220-231` — add what was gathered this round, **accumulating per item**.
    ///
    /// Java builds one `ItemStorage` per stack (`:224`) and merges it into the
    /// map (`:225-229`), so a second stack of the same item with the same
    /// components adds to the amount and a different component patch is a
    /// different line. That `ItemStorage.equals` is what [`same_loot`]
    /// reproduces.
    ///
    /// **One divergence, stated.** An *empty* stack would make Java store an
    /// `ItemStorage` of air with amount 0 (`ItemStorage(EMPTY)` is `isEmpty()`),
    /// and it would then be drawn as a loot line. The port skips it: an empty
    /// stack is not a pickup, and `minecraft:air × 0` is a line with no meaning.
    pub fn add_loot(&mut self, stacks: &[ItemStack]) {
        for stack in stacks {
            if stack.is_empty() {
                continue;
            }
            match self.loot.iter_mut().find(|line| same_loot(&line.stack, stack)) {
                Some(line) => line.amount = line.amount.saturating_add(stack.count),
                None => self.loot.push(Loot {
                    stack: with_count(stack, 1),
                    amount: stack.count,
                }),
            }
        }
    }

    // -----------------------------------------------------------------------
    // The file, `:237-324`.
    // -----------------------------------------------------------------------

    /// `serializeNBT` (`:237-273`), in Java's keys.
    ///
    /// | Key | Written as | Java |
    /// | --- | --- | --- |
    /// | `status` | the constant's name | `:239` |
    /// | `id` | an int | `:240` |
    /// | `name` | `""` when there is none | `:241` |
    /// | `stats` | only the stats that were captured, keyed `health`/`saturation` | `:243-248` |
    /// | `equip` | one vanilla `ItemStack.save` record per slot | `:250-255` |
    /// | `mobs` | one `{type, count}` record per type | `:257-265` |
    /// | `loot` | one `ItemStorageFactory` record per line | `:267-272` |
    ///
    /// Infallible, because every value the model can hold is one this writer can
    /// express: the count refused by [`ExpeditionLog::set_equipment`] is the only
    /// value vanilla's byte could not take.
    pub fn to_tag(&self) -> Compound {
        self.write(false)
    }

    /// `deserializeNBT` (`:279-324`).
    ///
    /// An absent key is Java's default; a present key of the wrong kind is
    /// [`Refusal::WrongKind`], a status outside the six is
    /// [`Refusal::UnknownStatus`] — Java answers `NONE` there (`:281`) and the
    /// port would rather say why the file is not one it wrote.
    pub fn from_tag(data: &Compound) -> Result<ExpeditionLog, Refusal> {
        let mut log = ExpeditionLog::new();

        // :281 — `Enums.getIfPresent(...).or(Status.NONE)`
        match text_or(data, TAG_STATUS, TAG_STATUS)? {
            None => log.status = Status::None,
            Some(name) => {
                log.status = Status::parse(&name)
                    .ok_or(Refusal::UnknownStatus { value: name })?;
            }
        }

        // :282
        log.id = int_or(data, TAG_ID, TAG_ID)?.unwrap_or(0);

        // :283-284 — `getString` then `""` means no name
        log.name = text_or(data, TAG_NAME, TAG_NAME)?.filter(|name| !name.is_empty());

        // :286-295 — clear, then every stat that is there
        log.stats.clear();
        if let Some(stats) = compound_or(data, TAG_STATS, TAG_STATS)? {
            for stat in StatType::ALL {
                if let Some(value) = double_or(stats, stat.key(), TAG_STATS)? {
                    log.stats.insert(stat, value);
                }
            }
        }

        // :297-302
        log.equipment.clear();
        for slot in records(data, TAG_EQUIPMENT) {
            log.equipment.push(stack_of(slot, TAG_EQUIPMENT)?);
        }

        // :304-315 — `put`, not `merge`: a type written twice keeps the last count
        log.mobs.clear();
        for record in records(data, TAG_MOBS) {
            let name = text_or(record, TAG_TYPE, TAG_MOBS)?.unwrap_or_default();
            let mob = MobKind::new(&name)
                .ok_or(Refusal::UnparsableName { key: TAG_MOBS, name })?;
            let count = int_or(record, TAG_COUNT, TAG_MOBS)?.unwrap_or(0);
            log.mobs.insert(mob, count);
        }

        // :317-323 — also `put`: a line written twice keeps the last amount
        log.loot.clear();
        for record in records(data, TAG_LOOT) {
            log.put_loot(loot_of_record(record)?);
        }

        Ok(log)
    }

    // -----------------------------------------------------------------------
    // The view's payload, `:330-401`.
    // -----------------------------------------------------------------------

    /// `serialize` (`:330-359`), as the compound this port's wire is
    /// (`network/common.rs:15-19`).
    ///
    /// **One shape differs from the file, and it is Java's**: the wire writes
    /// **both** stats, in `StatType.values()` order, with `getOrDefault(stat, 0.0)`
    /// (`:336-339`), where the file writes only the ones that are present
    /// (`:243-248`). A log that never captured a citizen therefore crosses the
    /// wire as two zeros and comes back holding two stats — that asymmetry is
    /// Java's, and a test pins it.
    ///
    /// **One thing differs and it is the port's**: `status` is written by
    /// **name**, not by `ordinal()` (`:332`, read back at `:367`), for the reason
    /// `RequestState.java:84-90` gives — an ordinal silently renumbers the wire
    /// the day a variant is inserted.
    pub fn to_compound(&self) -> Compound {
        self.write(true)
    }

    /// `deserialize` (`:365-401`).
    ///
    /// Every field is required, as every `readVarInt`/`readUtf`/`readDouble` of
    /// that method is: a missing one is
    /// [`crate::network::common::Refusal::Missing`], passed through as
    /// [`Refusal::Wire`]. The nested records (one equipment slot, one loot line)
    /// share the file's readers, because Java's factory is the same on both media
    /// (`ItemStorageFactory.java:56-104`).
    pub fn from_compound(data: &Compound) -> Result<ExpeditionLog, Refusal> {
        use crate::network::common as wire;

        let mut log = ExpeditionLog::new();

        // :367 — `Status.values()[buf.readVarInt()]`, which throws out of range
        let name = wire::text_of(data, TAG_STATUS).map_err(Refusal::Wire)?;
        log.status = Status::parse(&name).ok_or(Refusal::UnknownStatus { value: name })?;

        // :368
        log.id = wire::int_of(data, TAG_ID).map_err(Refusal::Wire)?;

        // :369-370 — `readUtf` then `""` means no name
        let name = wire::text_of(data, TAG_NAME).map_err(Refusal::Wire)?;
        log.name = if name.is_empty() { None } else { Some(name) };

        // :372-376 — both, and both required
        log.stats.clear();
        let stats = wire::nested_of(data, TAG_STATS).map_err(Refusal::Wire)?;
        for stat in StatType::ALL {
            let value = wire::double_of(&stats, stat.key()).map_err(Refusal::Wire)?;
            log.stats.insert(stat, value);
        }

        // :378-382
        log.equipment.clear();
        for slot in wire::list_of(data, TAG_EQUIPMENT).map_err(Refusal::Wire)? {
            log.equipment.push(stack_of_tag(slot, TAG_EQUIPMENT)?);
        }

        // :384-393
        log.mobs.clear();
        for record in wire::records_of(data, TAG_MOBS).map_err(Refusal::Wire)? {
            let name = match record.get(&TAG_TYPE.into()) {
                Some(Tag::String(value)) => value.to_string_lossy(),
                Some(_) => {
                    return Err(Refusal::Wire(crate::network::common::Refusal::Kind {
                        key: TAG_TYPE,
                    }));
                }
                None => {
                    return Err(Refusal::Wire(
                        crate::network::common::Refusal::Missing { key: TAG_TYPE },
                    ));
                }
            };
            let mob = MobKind::new(&name)
                .ok_or(Refusal::UnparsableName { key: TAG_MOBS, name })?;
            let count = wire::int_of(record, TAG_COUNT).map_err(Refusal::Wire)?;
            log.mobs.insert(mob, count);
        }

        // :395-400 — the same `put` as the file's (`:322`)
        log.loot.clear();
        for record in wire::records_of(data, TAG_LOOT).map_err(Refusal::Wire)? {
            log.put_loot(loot_of_record(record)?);
        }

        Ok(log)
    }

    /// `this.loot.put(storage, storage)` (`:322`, and the same shape on the wire
    /// at `:399`): **a line replaces, it does not add.**
    ///
    /// The key is an `ItemStorage`, whose `equals` compares the item stacks
    /// *ignoring the stack size* (`api/crafting/ItemStorage.java:255-267`) and
    /// whose `hashCode` hashes the item alone (`:250-254`), so a second line for
    /// the same item with the same components is **the same map entry**. Only
    /// [`ExpeditionLog::add_loot`] accumulates, and it does so through `merge`
    /// (`:225-229`), never through this path.
    ///
    /// **One nuance, because it is reachable and it is Java's own.** `HashMap.put`
    /// keeps the **old key object** and replaces only the value; since
    /// `getLoot()` sorts the **keySet** (`:211-213`), a Java server reading a file
    /// that wrote the same line twice would show the *first* line's amount while
    /// its map value holds the second's. Here a [`Loot`] is one object and not a
    /// key/value pair, so the later line wins whole — amount included. The case
    /// cannot come from Java's own writer: `serializeNBT` iterates the map
    /// (`:267-272`), so it writes one line per entry and never two for one item.
    fn put_loot(&mut self, line: Loot) {
        match self
            .loot
            .iter_mut()
            .find(|existing| same_loot(&existing.stack, &line.stack))
        {
            // In place, so the line keeps the rank the first one had.
            Some(existing) => *existing = line,
            None => self.loot.push(line),
        }
    }

    /// The one writer both formats share. `both_stats` is the only difference
    /// Java has between them (`:243-248` against `:336-339`).
    fn write(&self, both_stats: bool) -> Compound {
        let mut out = Compound::new();

        out.insert(TAG_STATUS.into(), Tag::String(self.status.name().into()));
        out.insert(TAG_ID.into(), Tag::Int(self.id));
        out.insert(
            TAG_NAME.into(),
            Tag::String(self.name.as_deref().unwrap_or("").into()),
        );

        let mut stats: Compound = Compound::new();
        for stat in StatType::ALL {
            match self.stats.get(&stat) {
                Some(value) => {
                    stats.insert(stat.key().into(), Tag::Double(value.to_bits()));
                }
                None if both_stats => {
                    // :338 — `getOrDefault(stat, 0.0)`
                    stats.insert(stat.key().into(), Tag::Double(0.0f64.to_bits()));
                }
                None => {}
            }
        }
        out.insert(TAG_STATS.into(), Tag::Compound(stats));

        out.insert(
            TAG_EQUIPMENT.into(),
            Tag::List(self.equipment.iter().map(stack_tag).collect()),
        );

        out.insert(
            TAG_MOBS.into(),
            Tag::List(
                self.mobs
                    .iter()
                    .map(|(kind, count)| {
                        Tag::Compound(Compound::from([
                            (TAG_TYPE.into(), Tag::String(kind.as_str().into())),
                            (TAG_COUNT.into(), Tag::Int(*count)),
                        ]))
                    })
                    .collect(),
            ),
        );

        out.insert(
            TAG_LOOT.into(),
            Tag::List(self.loot.iter().map(loot_record).collect()),
        );

        out
    }
}

// ---------------------------------------------------------------------------
// One equipment slot: vanilla's `ItemStack.save`.
// ---------------------------------------------------------------------------

/// `ItemStack.save`: `{}` for an empty stack (vanilla returns the compound
/// untouched before writing anything), else `id`, `Count` as a byte and `tag` when
/// the stack carries components.
///
/// **Why vanilla's keys and not the port's own.** This compound is read by
/// `ItemStack.of` at `:301`, so a save this port writes has to be one a Java
/// server can load. `network::common::ItemStack::to_tag` writes `{item, count,
/// data}` — that shape is the port's *wire* convention
/// (`network/common.rs:623-629`) and would not be readable by Java.
fn stack_tag(stack: &ItemStack) -> Tag {
    if stack.is_empty() {
        return Tag::Compound(Compound::new());
    }
    let mut record = Compound::from([
        (ITEM_ID.into(), Tag::String(stack.item.as_str().into())),
        // `(byte) this.count`: exact, because `set_equipment` and both readers
        // refuse a count past `MAX_EQUIPMENT_COUNT`.
        (ITEM_COUNT.into(), Tag::Byte(stack.count as i8)),
    ]);
    if let Some(data) = &stack.data {
        record.insert(ITEM_TAG.into(), Tag::Compound((*data).clone()));
    }
    Tag::Compound(record)
}

/// `ItemStack.of` (`:301`): no `id` is `ItemStack.EMPTY`, a count that is missing
/// is 1, a count of 0 or less is empty, and `tag` is the component patch.
///
/// **Three answers differ from Java and are this port's own**, and they all come
/// from the same thing: Java resolves the id against a registry the port has not
/// got. An `id` the engine cannot parse is [`Refusal::UnparsableName`] where
/// `ItemStack.of` catches the exception and answers `EMPTY` (silently losing the
/// slot); an id that parses but names no registered item is kept here and becomes
/// `EMPTY` in Java, the same compromise [`MobKind`] makes for mobs
/// (`MANQUANT.md` §10.3); and a `tag` that is not a compound is
/// [`Refusal::WrongKind`] where `contains("tag", 10)` simply ignores it. A count
/// past [`MAX_EQUIPMENT_COUNT`] is refused too, where `ItemStack.of` would read the
/// byte already truncated.
fn stack_of_tag(tag: &Tag, field: &'static str) -> Result<ItemStack, Refusal> {
    match tag {
        Tag::Compound(record) => stack_of(record, field),
        _ => Err(Refusal::WrongKind { key: field }),
    }
}

/// The record half of [`stack_of_tag`], for a slot the reader already holds as a
/// compound — `CompoundTag.getList` and `getCompound` only ever hand out
/// compounds, so the file path does not go through the tag check.
fn stack_of(record: &Compound, field: &'static str) -> Result<ItemStack, Refusal> {
    let Some(id) = record.get(&ITEM_ID.into()) else {
        // `ItemStack.of` answers EMPTY when there is no id — an empty slot.
        return Ok(ItemStack::new("minecraft:air", 0).expect("a literal registry name parses"));
    };
    let Tag::String(name) = id else {
        return Err(Refusal::WrongKind { key: field });
    };
    let name = name.to_string_lossy();
    let item = ItemName::new(&name).ok_or(Refusal::UnparsableName { key: field, name })?;

    let count = int_or(record, ITEM_COUNT, field)?.unwrap_or(1);
    if count > MAX_EQUIPMENT_COUNT {
        return Err(Refusal::CountTooLarge {
            count,
            max: MAX_EQUIPMENT_COUNT,
        });
    }
    let count = count.max(0);

    let data = compound_or(record, ITEM_TAG, field)?.cloned();

    Ok(ItemStack { item, count, data })
}

// ---------------------------------------------------------------------------
// One loot line: `StandardFactoryController`'s record around `ItemStorageFactory`.
// ---------------------------------------------------------------------------

/// `:270` — `StandardFactoryController.serialize(storage)` writes
/// `{NType: <factory id>, Data: <the factory's compound>}` (`:266-267`), and
/// `ItemStorageFactory.serialize` fills `Data` with the stack, the amount and the
/// two match flags (`ItemStorageFactory.java:55-66`).
fn loot_record(loot: &Loot) -> Tag {
    let data = Compound::from([
        (LOOT_STACK.into(), stack_tag(&loot.stack)),
        (LOOT_SIZE.into(), Tag::Int(loot.amount)),
        // This log only ever builds `new ItemStorage(stack)` (`:224`), whose two
        // flags are false (`api/crafting/ItemStorage.java:117-123`).
        (LOOT_IGNORE_DAMAGE.into(), Tag::Byte(0)),
        (LOOT_IGNORE_NBT.into(), Tag::Byte(0)),
    ]);
    Tag::Compound(Compound::from([
        (FACTORY_TYPE.into(), Tag::Short(ITEM_STORAGE_FACTORY)),
        (FACTORY_DATA.into(), Tag::Compound(data)),
    ]))
}

/// The reader of [`loot_record`], and the reason the flags are checked.
///
/// `ItemStorageFactory.deserialize` copies the stack, **forces its count to 1**
/// and takes the amount from `size` (`ItemStorageFactory.java:78-81`), so the
/// count inside `stack` is not the amount and the port writes 1 there.
///
/// `ignoreDamage`/`ignoreNBT` are the one thing this log can hold and the port
/// cannot: an entry with either set compares a stack by fewer fields than the
/// item it names (`ItemStorage.equals`, `:255-273`), and the port's [`Loot`] has
/// no field for that. Java never writes `true` here — `addLoot` builds
/// `new ItemStorage(stack)` with both false — so a file holding `true` is one
/// this port did not write, and it says so instead of merging two lines Java
/// would have kept apart.
///
/// **An absent `stack` is refused, where Java answers an empty one.** The tolerance
/// of the file path does not reach inside a factory record: `ItemStorageFactory`
/// reads its stack with `nbt.getCompound(TAG_STACK)` (`:79`), so a missing key is
/// an empty compound, `ItemStack.of` answers `EMPTY` and Java stores a loot line of
/// **air** with the record's amount — a line a player would see drawn as nothing.
/// The port refuses with the same [`Refusal::WrongKind`] it uses for a `stack` of
/// the wrong kind, because an air line is exactly what `add_loot` refuses to
/// create on the other path and inventing one here would be the only way to get
/// one. Stated, not hidden.
fn loot_of_record(record: &Compound) -> Result<Loot, Refusal> {
    let id = match record.get(&FACTORY_TYPE.into()) {
        Some(Tag::Short(id)) => Some(*id),
        Some(Tag::Int(id)) => i16::try_from(*id).ok(),
        _ => None,
    };
    if id != Some(ITEM_STORAGE_FACTORY) {
        // `:277-289`: an id this log does not store, or the legacy `Type`
        // class-name branch this port does not read (nothing writes it any more —
        // `serialize` always writes `NType`, `:266-267`).
        return Err(Refusal::UnknownLootType { id });
    }

    let data = compound_or(record, FACTORY_DATA, TAG_LOOT)?
        .ok_or(Refusal::WrongKind { key: TAG_LOOT })?;

    let stack = match data.get(&LOOT_STACK.into()) {
        Some(tag) => stack_of_tag(tag, TAG_LOOT)?,
        None => return Err(Refusal::WrongKind { key: TAG_LOOT }),
    };
    let amount = int_or(data, LOOT_SIZE, TAG_LOOT)?.unwrap_or(0);

    let ignore_damage = bool_or(data, LOOT_IGNORE_DAMAGE, TAG_LOOT)?.unwrap_or(false);
    let ignore_nbt = bool_or(data, LOOT_IGNORE_NBT, TAG_LOOT)?.unwrap_or(false);
    if ignore_damage || ignore_nbt {
        return Err(Refusal::LootMatchNotExact {
            ignore_damage,
            ignore_nbt,
        });
    }

    Ok(Loot {
        stack: with_count(&stack, 1),
        amount,
    })
}

/// Whether two stacks are one loot line: `ItemStorage.equals` compares the item,
/// its damage and its components, and **not** the count (`ItemStorage.java:255-273`),
/// which is why the count is normalised to 1 in [`Loot`].
///
/// **Two divergences, both from `ItemStackUtils`, and neither is fixable here.**
///
/// 1. `compareItemStacksIgnoreStackSize` does **not** always compare the whole
///    tag: when the item is registered in `CHECKED_NBT_KEYS`
///    (`api/util/ItemStackUtils.java:141`, filled from a data pack by
///    `core/datalistener/ItemNbtListener.java:53-73`, synced in
///    `CompatibilityManager.java:210-263`), only the keys of that item's set are
///    compared (`:574-604`) — a stack whose *other* components differ is still
///    equal in Java. The port has no item registry and no data pack, so it cannot
///    know which item is registered, let alone its key set, and it compares the
///    patch whole: for a registered item the port may keep **two** lines where
///    Java merges them. The reverse never happens.
/// 2. `if (isEmpty(a) && isEmpty(b)) return true` (`:551-554`): two empty stacks
///    are equal whatever their item id. The port compares the id, so `air × 0`
///    and `stone × 0` are one line in Java and two here. [`ExpeditionLog::add_loot`]
///    never stores an empty stack, so only a hand-edited file reaches it.
///
/// Everything else matches: same item, same `Damage`, same tag, size ignored
/// (`ItemStackUtils.java:561` compares the two ids and the two damage values, then
/// falls through to the tag at `:574-604`).
fn same_loot(left: &ItemStack, right: &ItemStack) -> bool {
    left.item == right.item && left.data == right.data
}

/// The same stack with another count, which is the only field [`Loot`] fixes.
fn with_count(stack: &ItemStack, count: i32) -> ItemStack {
    ItemStack {
        item: stack.item.clone(),
        count,
        data: stack.data.clone(),
    }
}

// ---------------------------------------------------------------------------
// The tolerant reads of the file path.
// ---------------------------------------------------------------------------

// **Why this is a third copy of the same five reads.** `requests::nbt`,
// `persistence::nbt` and `manager_07::nbt` are private modules, so a sibling
// cannot name them, and `network::common`'s readers answer a refusal instead of a
// default — which is right for a wire and wrong for a file, where an absent key
// is a default Java writes by omission. `manager_07/nbt.rs:9-13` states the same
// regret; `MANQUANT.md` §10.5 asks for one home.

/// `CompoundTag.getInt`: an integer in whichever width it was saved, `None` when
/// the key is absent — the caller decides which default Java would answer.
fn int_or(data: &Compound, key: &str, field: &'static str) -> Result<Option<i32>, Refusal> {
    match data.get(&key.into()) {
        None => Ok(None),
        Some(Tag::Int(value)) => Ok(Some(*value)),
        Some(Tag::Byte(value)) => Ok(Some(i32::from(*value))),
        Some(Tag::Short(value)) => Ok(Some(i32::from(*value))),
        Some(_) => Err(Refusal::WrongKind { key: field }),
    }
}

/// `CompoundTag.getString`.
fn text_or(data: &Compound, key: &str, field: &'static str) -> Result<Option<String>, Refusal> {
    match data.get(&key.into()) {
        None => Ok(None),
        Some(Tag::String(value)) => Ok(Some(value.to_string_lossy())),
        Some(_) => Err(Refusal::WrongKind { key: field }),
    }
}

/// `CompoundTag.getDouble`, from its bit pattern. A `Byte`/`Short`/`Int` is
/// refused rather than widened: a 1 that means `1.0` and a 1 that means one are
/// not the same field (`network/common.rs:378-381`).
fn double_or(data: &Compound, key: &str, field: &'static str) -> Result<Option<f64>, Refusal> {
    match data.get(&key.into()) {
        None => Ok(None),
        Some(Tag::Double(bits)) => Ok(Some(f64::from_bits(*bits))),
        Some(_) => Err(Refusal::WrongKind { key: field }),
    }
}

/// `CompoundTag.getBoolean`: any nonzero byte is `true`.
fn bool_or(data: &Compound, key: &str, field: &'static str) -> Result<Option<bool>, Refusal> {
    match data.get(&key.into()) {
        None => Ok(None),
        Some(Tag::Byte(value)) => Ok(Some(*value != 0)),
        Some(_) => Err(Refusal::WrongKind { key: field }),
    }
}

/// `CompoundTag.getCompound`, when the key holds one.
fn compound_or<'a>(
    data: &'a Compound,
    key: &str,
    field: &'static str,
) -> Result<Option<&'a Compound>, Refusal> {
    match data.get(&key.into()) {
        None => Ok(None),
        Some(Tag::Compound(inner)) => Ok(Some(inner)),
        Some(_) => Err(Refusal::WrongKind { key: field }),
    }
}

/// `CompoundTag.getList(key, Tag.TAG_COMPOUND)`: an absent key, a key that is not
/// a list, and a list whose elements are not all compounds each answer an **empty**
/// list — an NBT list declares its element type, so Java sees either every element
/// or none. Dropping the odd element instead would silently keep half a record.
fn records<'a>(data: &'a Compound, key: &str) -> Vec<&'a Compound> {
    let Some(Tag::List(items)) = data.get(&key.into()) else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        match item {
            Tag::Compound(record) => out.push(record),
            _ => return Vec::new(),
        }
    }
    out
}

/// Why a log could not be read, or a value given to it.
///
/// Each variant names the branch Java takes at the line on it. Where Java's answer
/// is a **default** — a zero, `NONE`, `EMPTY`, a skipped record — the refusal is
/// **the port's own** and is marked as such so a later reader does not mistake it
/// for a Java rule. Where Java itself fails the load, the refusal is only the port
/// saying the same thing with a reason instead of an exception.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// The status string is not one of the six names. Java's
    /// `Enums.getIfPresent(...).or(Status.NONE)` (`:281`) swallows it and the log
    /// silently claims the expedition never ran. **The port's own.**
    UnknownStatus { value: String },
    /// A registry name the engine cannot parse: a mob (`:309` builds a
    /// `ResourceLocation`, which throws out of `deserializeNBT` — so this one
    /// really does fail Java's load), or an item (`ItemStack.of` catches it and
    /// answers `EMPTY`, **the port's own** refusal).
    UnparsableName { key: &'static str, name: String },
    /// A key that is there, holding the wrong tag kind. Java's getters answer
    /// their zero value and the field is lost without a trace. **The port's own.**
    WrongKind { key: &'static str },
    /// A loot record whose factory is not `ItemStorageFactory`. `id` is `None`
    /// when `NType` is absent or is not a number — Java falls back to the legacy
    /// `Type` class name there (`:291-294`), a branch this port does not read,
    /// because nothing has written it since the id scheme (`:267`).
    UnknownLootType { id: Option<i16> },
    /// A loot line whose match is looser than the item it names: Java would merge
    /// it with a line this port keeps apart (`ItemStorage.equals`,
    /// `api/crafting/ItemStorage.java:260-266`). **The port's own**; `:224` never
    /// writes either flag as true.
    LootMatchNotExact {
        ignore_damage: bool,
        ignore_nbt: bool,
    },
    /// A stack count past what vanilla's byte holds: `ItemStack.save` writes
    /// `Count` as a signed byte, so 127 is the ceiling. **The port's own**, and
    /// unreachable from the game, whose stacks stop at 64.
    CountTooLarge { count: i32, max: i32 },
    /// A field of the wire form that [`crate::network::common`] already names —
    /// `missing`, `kind`, `name`, `size`, `number` — passed through so one wire
    /// refusal never gets two spellings.
    Wire(crate::network::common::Refusal),
}

impl Refusal {
    /// A stable name, namespaced like a registry entry so it can never be
    /// mistaken for a player-facing sentence.
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::UnknownStatus { .. } => "building.expedition.refusal.unknown_status",
            Refusal::UnparsableName { .. } => "building.expedition.refusal.unparsable_name",
            Refusal::WrongKind { .. } => "building.expedition.refusal.wrong_kind",
            Refusal::UnknownLootType { .. } => "building.expedition.refusal.unknown_loot_type",
            Refusal::LootMatchNotExact { .. } => "building.expedition.refusal.loot_match_not_exact",
            Refusal::CountTooLarge { .. } => "building.expedition.refusal.count_too_large",
            Refusal::Wire(inner) => inner.name(),
        }
    }

    /// Whether this is one of the refusals the port adds where Java answers a
    /// default. A test walks the six and holds the claim.
    ///
    /// **`UnknownLootType` is payload-dependent, and the payload is the best the
    /// port can do.** With no `NType`, Java reads the record through the legacy
    /// class name (`StandardFactoryController.java:291-294`) and the port refuses a
    /// save Java would have loaded: the port's own. With an `NType` the controller
    /// resolves it by id (`:282`) and **throws** for an id it does not know
    /// (`:284-287`, again on the buffer at `:328-335`), which is Java failing the
    /// same load. One case the port cannot see: an id that names another *registered*
    /// factory — `IMMUTABLE_ITEM_STORAGE_ID` is `45`
    /// (`SerializationIdentifierConstants.java:53`) — would deserialize in Java and
    /// not here. No registry of factories exists in the port, so `Some(_)` is
    /// reported as Java's failure, which is the common case; this paragraph is the
    /// whole of the caveat.
    pub fn is_the_ports_own(&self) -> bool {
        match self {
            Refusal::UnparsableName { key, .. } => *key != TAG_MOBS,
            Refusal::UnknownLootType { id } => id.is_none(),
            _ => true,
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::UnknownStatus { value } => write!(f, "{}: {value}", self.name()),
            Refusal::UnparsableName { key, name } => write!(f, "{}: {key}={name}", self.name()),
            Refusal::WrongKind { key } => write!(f, "{}: {key}", self.name()),
            Refusal::UnknownLootType { id } => write!(f, "{}: {id:?}", self.name()),
            Refusal::LootMatchNotExact {
                ignore_damage,
                ignore_nbt,
            } => write!(
                f,
                "{}: ignoreDamage={ignore_damage}, ignoreNBT={ignore_nbt}",
                self.name()
            ),
            Refusal::CountTooLarge { count, max } => {
                write!(f, "{}: {count} > {max}", self.name())
            }
            Refusal::Wire(inner) => write!(f, "{}", inner.name()),
        }
    }
}

impl std::error::Error for Refusal {}

impl From<crate::network::common::Refusal> for Refusal {
    fn from(inner: crate::network::common::Refusal) -> Refusal {
        Refusal::Wire(inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stack(item: &str, count: i32) -> ItemStack {
        ItemStack::new(item, count).expect("a literal registry name and a positive count")
    }

    fn with_data(item: &str, count: i32, data: Compound) -> ItemStack {
        ItemStack {
            item: ItemName::new(item).expect("a literal registry name"),
            count,
            data: Some(data),
        }
    }

    fn mob(name: &str) -> MobKind {
        MobKind::new(name).expect("a literal registry name")
    }

    fn citizen() -> OnExpedition {
        OnExpedition {
            entity_id: 4242,
            name: "Bartholomew".to_owned(),
            health: 18.5,
            saturation: 7.25,
        }
    }

    /// A log with something in every one of its seven fields.
    fn busy() -> ExpeditionLog {
        let mut log = ExpeditionLog::new();
        log.set_status(Status::InProgress);
        log.set_citizen(Some(citizen()));
        log.set_equipment(&[
            stack("minecraft:iron_sword", 1),
            stack("minecraft:air", 0),
            with_data(
                "minecraft:diamond_pickaxe",
                1,
                Compound::from([("Damage".into(), Tag::Int(3))]),
            ),
        ])
        .expect("counts fit in a byte");
        log.add_mob(mob("minecraft:zombie"));
        log.add_mob(mob("minecraft:zombie"));
        log.add_mob(mob("minecraft:blaze"));
        log.add_loot(&[stack("minecraft:gold_nugget", 7)]);
        log.add_loot(&[
            stack("minecraft:gold_nugget", 5),
            stack("minecraft:blaze_rod", 2),
        ]);
        log
    }

    // -- the two enums ------------------------------------------------------

    #[test]
    fn the_six_statuses_are_javas_in_java_order() {
        // :41-49, and the order is the ordinal the wire writes (`:332`).
        assert_eq!(
            Status::ALL.map(Status::name),
            [
                "NONE",
                "STARTING",
                "IN_PROGRESS",
                "RETURNING_HOME",
                "COMPLETED",
                "KILLED",
            ]
        );
        assert_eq!(Status::default(), Status::None, ":60 initialises NONE");
    }

    #[test]
    fn a_status_round_trips_through_its_name_and_a_stranger_parses_to_nothing() {
        for status in Status::ALL {
            assert_eq!(Status::parse(status.name()), Some(status));
            assert_eq!(status.to_string(), status.name());
        }
        // `Enums.getIfPresent` matches the constant's name and nothing else: not
        // the lowercase spelling, not a near miss.
        assert_eq!(Status::parse("in_progress"), None);
        assert_eq!(Status::parse(""), None);
    }

    #[test]
    fn there_are_two_stats_and_the_comment_says_why() {
        // :51-58 — "it would be nice to have a more generic way to store these,
        // but they're all split between Data and Attributes". A third member would
        // be a stat Java never writes.
        assert_eq!(StatType::ALL.map(StatType::name), ["HEALTH", "SATURATION"]);
        assert_eq!(StatType::ALL.map(StatType::key), ["health", "saturation"]);
        for stat in StatType::ALL {
            assert_eq!(stat.key(), stat.name().to_ascii_lowercase(), ":246");
        }
    }

    // -- a log that has never run -------------------------------------------

    #[test]
    fn a_fresh_log_is_empty_in_every_field() {
        let log = ExpeditionLog::new();
        assert_eq!(log.status(), Status::None);
        assert_eq!(log.id(), 0);
        assert_eq!(log.name(), None);
        assert_eq!(log.stat(StatType::Health), 0.0, ":128, getOrDefault");
        assert_eq!(log.stat(StatType::Saturation), 0.0);
        assert!(log.equipment().is_empty());
        assert!(log.mobs().is_empty());
        assert!(log.loot().is_empty());
        assert_eq!(log, ExpeditionLog::default());
    }

    #[test]
    fn reset_forgets_the_whole_expedition_and_nothing_else() {
        // :73-82
        let mut log = busy();
        log.reset();
        assert_eq!(log, ExpeditionLog::new());
        assert_eq!(log.status(), Status::None, ":75");
        assert_eq!(log.id(), 0, ":76");
        assert_eq!(log.name(), None, ":77");
    }

    // -- status and citizen -------------------------------------------------

    #[test]
    fn set_status_assigns_without_a_transition_table() {
        // :97-100 assigns; there is no guard, and the worker relies on it: a
        // killed trip is followed by a STARTING one (`EntityAIWorkNether.java:332`
        // after `:481`).
        let mut log = ExpeditionLog::new();
        log.set_status(Status::Killed);
        log.set_status(Status::Starting);
        assert_eq!(log.status(), Status::Starting);
        for status in Status::ALL {
            log.set_status(status);
            assert_eq!(log.status(), status, "{status}");
        }
    }

    #[test]
    fn setting_no_citizen_clears_the_id_the_name_and_the_stats_only() {
        // :137-142 — three fields, and the comment proves the other four are left
        // alone: the status is what the window draws, the loot is what it lists.
        let mut log = busy();
        log.set_citizen(None);
        assert_eq!(log.id(), 0);
        assert_eq!(log.name(), None);
        assert_eq!(log.stat(StatType::Health), 0.0);
        assert_eq!(log.stat(StatType::Saturation), 0.0);
        assert_eq!(log.status(), Status::InProgress, "the status is untouched");
        assert_eq!(log.equipment().len(), 3, "the equipment is untouched");
        assert_eq!(log.mobs().len(), 2, "the mobs are untouched");
        assert_eq!(log.loot().len(), 2, "the loot is untouched");
    }

    #[test]
    fn setting_a_citizen_captures_the_id_the_name_and_the_two_stats() {
        // :145-149
        let mut log = ExpeditionLog::new();
        log.set_citizen(Some(citizen()));
        assert_eq!(log.id(), 4242);
        assert_eq!(log.name(), Some("Bartholomew"));
        assert_eq!(log.stat(StatType::Health), 18.5);
        assert_eq!(log.stat(StatType::Saturation), 7.25);
        assert_eq!(log.status(), Status::None, "setCitizen does not touch it");
    }

    #[test]
    fn the_health_is_javas_float_widened_not_a_double_of_its_own() {
        // :147 casts `(double) citizen.getHealth()`, and `getHealth()` is a
        // `float`. Widening 0.1f32 is not 0.1f64, so the two are distinguishable —
        // this is the precision the log really carries.
        let mut log = ExpeditionLog::new();
        log.set_citizen(Some(OnExpedition {
            health: 0.1,
            ..citizen()
        }));
        assert_eq!(log.stat(StatType::Health), f64::from(0.1f32));
        assert_ne!(log.stat(StatType::Health), 0.1f64);
    }

    #[test]
    fn a_killed_citizen_loses_its_id_and_keeps_its_name_and_stats() {
        // :155-159 zeroes the id and sets KILLED; :113 says the name "does not
        // reset when killed", and the window reads the stats of a dead worker
        // (`ExpeditionLogModuleWindow.java:84-85`).
        let mut log = busy();
        log.set_killed();
        assert_eq!(log.status(), Status::Killed);
        assert_eq!(log.id(), 0, ":157");
        assert_eq!(log.name(), Some("Bartholomew"), ":113");
        assert_eq!(log.stat(StatType::Health), 18.5);
        assert_eq!(log.stat(StatType::Saturation), 7.25);
    }

    // -- equipment, mobs, loot ----------------------------------------------

    #[test]
    fn equipment_is_copied_and_keeps_the_empty_slots_where_they_are() {
        // :163 "Some stacks might be empty", :178-180 copies every stack.
        let slots = vec![
            stack("minecraft:iron_sword", 1),
            stack("minecraft:air", 0),
            stack("minecraft:iron_helmet", 1),
        ];
        let mut log = ExpeditionLog::new();
        log.set_equipment(&slots).expect("counts fit in a byte");

        assert_eq!(log.equipment().len(), 3, "the slot list keeps its length");
        assert_eq!(log.equipment()[1].count, 0, "slot 1 is empty");
        assert_eq!(log.equipment()[2].item.as_str(), "minecraft:iron_helmet");

        let mut slots = slots;
        slots[0] = stack("minecraft:diamond_sword", 1);
        assert_eq!(
            log.equipment()[0].item.as_str(),
            "minecraft:iron_sword",
            ":178-180 copies, it does not alias"
        );
    }

    #[test]
    fn a_count_past_the_signed_byte_is_refused_rather_than_wrapped() {
        // `ItemStack.save` writes `(byte) this.count`; 128 would read back as
        // -128, i.e. as an empty slot. Java cannot reach it (a stack stops at 64).
        let mut log = ExpeditionLog::new();
        log.set_equipment(&[stack("minecraft:stone", MAX_EQUIPMENT_COUNT)])
            .expect("127 is the last byte");
        assert_eq!(
            log.set_equipment(&[stack("minecraft:stone", MAX_EQUIPMENT_COUNT + 1)]),
            Err(Refusal::CountTooLarge {
                count: 128,
                max: 127
            })
        );
        assert_eq!(log.equipment().len(), 1, "the refusal left the log alone");
    }

    #[test]
    fn a_mob_met_twice_is_counted_twice() {
        // :200-203, `merge(mobType, 1, Integer::sum)`
        let mut log = ExpeditionLog::new();
        log.add_mob(mob("minecraft:zombie"));
        log.add_mob(mob("minecraft:zombie"));
        log.add_mob(mob("minecraft:blaze"));
        assert_eq!(
            log.mobs()
                .iter()
                .map(|(kind, count)| (kind.as_str(), *count))
                .collect::<Vec<_>>(),
            vec![("minecraft:zombie", 2), ("minecraft:blaze", 1)]
        );
    }

    #[test]
    fn the_mobs_are_sorted_by_count_and_a_tie_keeps_the_name_order() {
        // :190-193 sorts by count, reversed; between two equal counts Java's order
        // is its HashMap's, so the port fixes it to the name order instead.
        let mut log = ExpeditionLog::new();
        for name in [
            "minecraft:creeper",
            "minecraft:zombie",
            "minecraft:blaze",
            "minecraft:skeleton",
        ] {
            log.add_mob(mob(name));
        }
        log.add_mob(mob("minecraft:zombie"));
        assert_eq!(
            log.mobs()
                .iter()
                .map(|(kind, count)| (kind.as_str(), *count))
                .collect::<Vec<_>>(),
            vec![
                ("minecraft:zombie", 2),
                ("minecraft:blaze", 1),
                ("minecraft:creeper", 1),
                ("minecraft:skeleton", 1),
            ]
        );
    }

    #[test]
    fn loot_accumulates_per_item_and_per_component_patch() {
        // :220-231 — `ItemStorage.equals` compares the item, its damage and its
        // components and not the amount (`ItemStorage.java:260-266`), so the same
        // item with a `Damage` of 3 is a second line.
        let mut log = ExpeditionLog::new();
        log.add_loot(&[stack("minecraft:gold_nugget", 7)]);
        log.add_loot(&[
            stack("minecraft:gold_nugget", 5),
            with_data(
                "minecraft:gold_nugget",
                2,
                Compound::from([("Damage".into(), Tag::Int(0))]),
            ),
        ]);
        assert_eq!(
            log.loot()
                .iter()
                .map(|line| (line.stack.item.as_str(), line.amount))
                .collect::<Vec<_>>(),
            vec![("minecraft:gold_nugget", 12), ("minecraft:gold_nugget", 2)]
        );
        assert_eq!(log.loot()[1].stack.count, 1, "a line carries the count 1");
    }

    #[test]
    fn an_empty_stack_is_not_loot() {
        // Java would store `ItemStorage(EMPTY)`: an air line of amount 0, drawn as
        // a pickup. The port skips it, and the divergence is stated in `add_loot`.
        let mut log = ExpeditionLog::new();
        log.add_loot(&[stack("minecraft:air", 0), stack("minecraft:blaze_rod", 2)]);
        assert_eq!(log.loot().len(), 1);
        assert_eq!(log.loot()[0].stack.item.as_str(), "minecraft:blaze_rod");
    }

    #[test]
    fn the_loot_is_sorted_by_amount_and_a_tie_keeps_the_pickup_order() {
        // :211-213 sorts by amount, reversed; the tie order is Java's HashMap's,
        // and the port keeps the order the loot was first picked up.
        let mut log = ExpeditionLog::new();
        log.add_loot(&[stack("minecraft:quartz", 1), stack("minecraft:blaze_rod", 4)]);
        log.add_loot(&[stack("minecraft:glowstone_dust", 9)]);
        assert_eq!(
            log.loot()
                .iter()
                .map(|line| (line.stack.item.as_str(), line.amount))
                .collect::<Vec<_>>(),
            vec![
                ("minecraft:glowstone_dust", 9),
                ("minecraft:blaze_rod", 4),
                ("minecraft:quartz", 1),
            ]
        );
    }

    // -- the file -----------------------------------------------------------

    #[test]
    fn the_file_uses_the_nine_tags_java_declares() {
        // :31-39 — seven at the top of the log, two inside each mob record.
        assert_eq!(
            TAGS,
            [
                "status", "id", "name", "stats", "equip", "mobs", "type", "count", "loot",
            ]
        );
        let tag = busy().to_tag();
        let mut keys: Vec<String> = tag.keys().map(|key| key.to_string_lossy()).collect();
        keys.sort();
        assert_eq!(keys, vec!["equip", "id", "loot", "mobs", "name", "stats", "status"]);
    }

    #[test]
    fn a_file_round_trip_restores_every_field() {
        // :237-329
        let log = busy();
        let back = ExpeditionLog::from_tag(&log.to_tag()).expect("this port wrote it");
        assert_eq!(back, log);
    }

    #[test]
    fn an_absent_key_reads_as_javas_default() {
        // :281-323 — `getInt` is 0, `getString` is `""`, `getCompound` is empty,
        // `getList` is empty. An empty compound is therefore a valid, empty log.
        let log = ExpeditionLog::from_tag(&Compound::new()).expect("nothing to read is nothing");
        assert_eq!(log, ExpeditionLog::new());
    }

    #[test]
    fn an_empty_name_in_the_file_is_no_name() {
        // :283-284 — `if (this.name.isEmpty()) this.name = null;`
        let log = ExpeditionLog::from_tag(&Compound::from([(
            TAG_NAME.into(),
            Tag::String("".into()),
        )]))
        .expect("an empty name is a legal one");
        assert_eq!(log.name(), None);

        // ... and the writer puts the empty string back, not a missing key (`:241`).
        assert_eq!(
            log.to_tag().get(&TAG_NAME.into()),
            Some(&Tag::String("".into()))
        );
    }

    #[test]
    fn only_the_stats_that_were_captured_are_written_to_the_file() {
        // :243-248 iterates `this.stats`, so a log that never met a citizen
        // writes an empty compound and reads back with no stats at all.
        let empty = ExpeditionLog::new().to_tag();
        assert_eq!(
            empty.get(&TAG_STATS.into()),
            Some(&Tag::Compound(Compound::new()))
        );

        let captured = busy().to_tag();
        let stats = match captured.get(&TAG_STATS.into()) {
            Some(Tag::Compound(stats)) => (*stats).clone(),
            other => panic!("stats is a compound, got {other:?}"),
        };
        assert_eq!(
            stats.get(&"health".into()),
            Some(&Tag::Double(18.5f64.to_bits()))
        );
        assert_eq!(
            stats.get(&"saturation".into()),
            Some(&Tag::Double(7.25f64.to_bits()))
        );
    }

    #[test]
    fn one_equipment_slot_is_a_vanilla_item_stack() {
        // :253 `stack.serializeNBT()` — `{id, Count}`, `{}` for an empty stack, and
        // `tag` when the stack carries components.
        let tag = busy().to_tag();
        let Some(Tag::List(slots)) = tag.get(&TAG_EQUIPMENT.into()) else {
            panic!("equip is a list");
        };
        assert_eq!(slots.len(), 3);

        assert_eq!(
            slots[0],
            Tag::Compound(Compound::from([
                (ITEM_ID.into(), Tag::String("minecraft:iron_sword".into())),
                (ITEM_COUNT.into(), Tag::Byte(1)),
            ]))
        );
        assert_eq!(
            slots[1],
            Tag::Compound(Compound::new()),
            "ItemStack.save returns the compound untouched for an empty stack"
        );
        let Tag::Compound(pickaxe) = &slots[2] else {
            panic!("a slot is a compound");
        };
        assert_eq!(
            pickaxe.get(&ITEM_TAG.into()),
            Some(&Tag::Compound(Compound::from([(
                "Damage".into(),
                Tag::Int(3)
            )]))),
            "the component patch rides in `tag`"
        );
    }

    #[test]
    fn one_loot_line_is_the_item_storage_factory_record() {
        // :270 `StandardFactoryController.serialize(storage)`, and
        // `ItemStorageFactory.serialize` fills `Data` (`:55-66`).
        let mut log = ExpeditionLog::new();
        log.add_loot(&[stack("minecraft:blaze_rod", 2)]);
        let tag = log.to_tag();
        let Some(Tag::List(lines)) = tag.get(&TAG_LOOT.into()) else {
            panic!("loot is a list");
        };
        let Tag::Compound(line) = &lines[0] else {
            panic!("a loot line is a compound");
        };
        assert_eq!(
            line.get(&FACTORY_TYPE.into()),
            Some(&Tag::Short(ITEM_STORAGE_FACTORY))
        );
        let Some(Tag::Compound(data)) = line.get(&FACTORY_DATA.into()) else {
            panic!("Data is a compound");
        };
        assert_eq!(data.get(&LOOT_SIZE.into()), Some(&Tag::Int(2)));
        assert_eq!(data.get(&LOOT_IGNORE_DAMAGE.into()), Some(&Tag::Byte(0)));
        assert_eq!(data.get(&LOOT_IGNORE_NBT.into()), Some(&Tag::Byte(0)));
        let Some(Tag::Compound(stored)) = data.get(&LOOT_STACK.into()) else {
            panic!("stack is a compound");
        };
        assert_eq!(
            stored.get(&ITEM_COUNT.into()),
            Some(&Tag::Byte(1)),
            "the count is 1; the amount is `size` (ItemStorageFactory.java:78-81)"
        );
    }

    #[test]
    fn a_mob_written_twice_in_the_file_keeps_the_last_count() {
        // :313 `put`, not `merge`: a save holding one type twice is not summed.
        let record = |count: i32| {
            Tag::Compound(Compound::from([
                (TAG_TYPE.into(), Tag::String("minecraft:zombie".into())),
                (TAG_COUNT.into(), Tag::Int(count)),
            ]))
        };
        let data = Compound::from([
            (TAG_MOBS.into(), Tag::List(vec![record(3), record(9)])),
            (TAG_LOOT.into(), Tag::List(Vec::new())),
            (TAG_EQUIPMENT.into(), Tag::List(Vec::new())),
            (TAG_STATS.into(), Tag::Compound(Compound::new())),
        ]);
        let log = ExpeditionLog::from_tag(&data).expect("two well-formed records");
        assert_eq!(log.mobs().len(), 1);
        assert_eq!(log.mobs()[0].1, 9);
    }

    #[test]
    fn a_loot_line_written_twice_in_the_file_keeps_the_last_amount() {
        // :322 `this.loot.put(storage, storage)` — also a `put`, not a merge.
        let line = |amount: i32| {
            loot_record(&Loot {
                stack: stack("minecraft:quartz", 1),
                amount,
            })
        };
        let data = Compound::from([
            (TAG_LOOT.into(), Tag::List(vec![line(4), line(11)])),
            (TAG_MOBS.into(), Tag::List(Vec::new())),
            (TAG_EQUIPMENT.into(), Tag::List(Vec::new())),
            (TAG_STATS.into(), Tag::Compound(Compound::new())),
        ]);
        let log = ExpeditionLog::from_tag(&data).expect("two well-formed records");
        assert_eq!(log.loot().len(), 1);
        assert_eq!(log.loot()[0].amount, 11);
    }

    #[test]
    fn a_list_of_the_wrong_element_kind_reads_as_no_list_at_all() {
        // `CompoundTag.getList(key, TAG_COMPOUND)` answers an empty list when the
        // list's declared type is not a compound, so Java sees either every
        // element or none — it never keeps half a record.
        let data = Compound::from([(
            TAG_MOBS.into(),
            Tag::List(vec![Tag::Int(3), Tag::Int(4)]),
        )]);
        let log = ExpeditionLog::from_tag(&data).expect("a list of ints is just not a list");
        assert!(log.mobs().is_empty());
    }

    // -- the view's payload -------------------------------------------------

    #[test]
    fn the_wire_writes_both_stats_where_the_file_writes_the_present_ones() {
        // :336-339 `getOrDefault(stat, 0.0)` against :243-248, which iterates the
        // map. The asymmetry is Java's, and it is visible: a log with no stats
        // comes back from the wire holding two zeros.
        let log = ExpeditionLog::new();
        let wire = log.to_compound();
        let Some(Tag::Compound(stats)) = wire.get(&TAG_STATS.into()) else {
            panic!("stats is a compound");
        };
        assert_eq!(stats.len(), 2, "both, at 0.0");

        let back = ExpeditionLog::from_compound(&wire).expect("this port wrote it");
        assert_eq!(back.stat(StatType::Health), 0.0);
        assert_eq!(back.stat(StatType::Saturation), 0.0);
        assert_ne!(back, log, "the wire added two stats Java itself adds");
    }

    #[test]
    fn the_wire_reads_every_field_where_the_file_tolerates_absence() {
        // :367-399 reads a fixed sequence, so a missing field is a truncated
        // buffer; the file's getters answer a default instead.
        let empty = Compound::new();
        assert_eq!(ExpeditionLog::from_tag(&empty), Ok(ExpeditionLog::new()));
        assert_eq!(
            ExpeditionLog::from_compound(&empty),
            Err(Refusal::Wire(
                crate::network::common::Refusal::Missing { key: TAG_STATUS }
            ))
        );
    }

    #[test]
    fn a_wire_round_trip_keeps_the_log_and_names_the_status() {
        // :330-401, with the port's one divergence: `status` is a name, not
        // `ordinal()` (see `to_compound`).
        let log = busy();
        let wire = log.to_compound();
        assert_eq!(
            wire.get(&TAG_STATUS.into()),
            Some(&Tag::String("IN_PROGRESS".into()))
        );
        assert_eq!(
            ExpeditionLog::from_compound(&wire).expect("this port wrote it"),
            log
        );
        // The ordinal `:332` would have written is not what the port sends.
        assert_ne!(
            wire.get(&TAG_STATUS.into()),
            Some(&Tag::Int(Status::InProgress as i32))
        );
    }

    #[test]
    fn the_log_is_the_content_of_the_expedition_module_and_its_gate() {
        // The key already exists in `super::key` and the gate in `super::gate`;
        // this holds the two together, so a renamed key cannot leave the log
        // attached to nothing.
        assert_eq!(MODULE.key(), "netherworker_expedition");
        assert_eq!(
            super::super::gate(crate::building::Kind::NetherWorker, MODULE),
            super::super::Gate::Research("netherexpeditionlog")
        );
    }

    // -- one test per named refusal -----------------------------------------

    #[test]
    fn an_unknown_status_in_the_file_is_refused_rather_than_read_as_none() {
        // :281 swallows it; the port says which string it did not know.
        let data = Compound::from([(TAG_STATUS.into(), Tag::String("ABANDONED".into()))]);
        assert_eq!(
            ExpeditionLog::from_tag(&data),
            Err(Refusal::UnknownStatus {
                value: "ABANDONED".to_owned()
            })
        );
    }

    #[test]
    fn a_mob_name_the_engine_cannot_parse_is_refused() {
        // :309 `new ResourceLocation(...)` throws out of `deserializeNBT`, so
        // Java's load fails too — this one is not the port's invention.
        let data = Compound::from([(
            TAG_MOBS.into(),
            Tag::List(vec![Tag::Compound(Compound::from([
                (TAG_TYPE.into(), Tag::String("not a name".into())),
                (TAG_COUNT.into(), Tag::Int(1)),
            ]))]),
        )]);
        let refusal = ExpeditionLog::from_tag(&data).expect_err("a space is not a registry name");
        assert_eq!(
            refusal,
            Refusal::UnparsableName {
                key: TAG_MOBS,
                name: "not a name".to_owned()
            }
        );
        assert!(!refusal.is_the_ports_own(), "Java fails this load too");
    }

    #[test]
    fn a_refusal_java_would_have_failed_on_is_not_the_ports_own() {
        // The two loads Java fails too: a mob name whose `ResourceLocation`
        // constructor throws out of `deserializeNBT` (`:309`), and an `NType` no
        // factory answers, where the controller throws (`StandardFactoryController.java:284-287`).
        // Those refusals add a reason, not a rule.
        assert!(
            !Refusal::UnparsableName {
                key: TAG_MOBS,
                name: "not a name".to_owned()
            }
            .is_the_ports_own()
        );
        let unknown_factory = Refusal::UnknownLootType { id: Some(99) };
        assert!(!unknown_factory.is_the_ports_own());
        // ... and the legacy `Type` record is one Java still reads (`:291-294`), so
        // refusing it is the port's own choice.
        let legacy_record = Refusal::UnknownLootType { id: None };
        assert!(legacy_record.is_the_ports_own());
    }

    #[test]
    fn a_key_of_the_wrong_kind_is_refused_rather_than_read_as_its_zero() {
        // Java's `getInt` would answer 0 and the id would vanish.
        let data = Compound::from([(TAG_ID.into(), Tag::String("forty-two".into()))]);
        let refusal = ExpeditionLog::from_tag(&data).expect_err("an id is not text");
        assert_eq!(refusal, Refusal::WrongKind { key: TAG_ID });
        assert!(refusal.is_the_ports_own());
    }

    #[test]
    fn a_field_the_wire_requires_and_does_not_find_is_refused() {
        // The wire refuses what the file tolerates, field by field.
        let refusal = ExpeditionLog::from_compound(&Compound::from([(
            TAG_STATUS.into(),
            Tag::String("NONE".into()),
        )]))
        .expect_err("id is missing");
        assert_eq!(
            refusal,
            Refusal::Wire(crate::network::common::Refusal::Missing { key: TAG_ID })
        );
        assert_eq!(refusal.name(), "network.refusal.missing");
    }

    #[test]
    fn a_loot_line_of_another_factory_is_refused() {
        // :277-289 looks the id up; this port knows exactly one, and says which id
        // it saw — `None` for the legacy `Type` class-name branch it does not read.
        let mine = loot_record(&Loot {
            stack: stack("minecraft:quartz", 1),
            amount: 1,
        });
        let Tag::Compound(mut line) = mine else {
            panic!("a loot line is a compound");
        };
        line.insert(FACTORY_TYPE.into(), Tag::Short(45));
        let data = Compound::from([(TAG_LOOT.into(), Tag::List(vec![Tag::Compound(line)]))]);
        assert_eq!(
            ExpeditionLog::from_tag(&data),
            Err(Refusal::UnknownLootType { id: Some(45) })
        );

        let legacy = Compound::from([(TAG_LOOT.into(), Tag::List(vec![Tag::Compound(
            Compound::from([(
                "Type".into(),
                Tag::String("com.minecolonies.api.crafting.ItemStorage".into()),
            )]),
        )]))]);
        assert_eq!(
            ExpeditionLog::from_tag(&legacy),
            Err(Refusal::UnknownLootType { id: None })
        );
    }

    #[test]
    fn a_loot_line_that_matches_more_loosely_than_the_item_is_refused() {
        // `ItemStorage.equals` would merge it with a line the port keeps apart, so
        // the port refuses instead of losing the distinction.
        let Tag::Compound(mut line) = loot_record(&Loot {
            stack: stack("minecraft:quartz", 1),
            amount: 1,
        }) else {
            panic!("a loot line is a compound");
        };
        let Some(Tag::Compound(data)) = line.get_mut(&FACTORY_DATA.into()) else {
            panic!("Data is a compound");
        };
        data.insert(LOOT_IGNORE_NBT.into(), Tag::Byte(1));
        let tag = Compound::from([(TAG_LOOT.into(), Tag::List(vec![Tag::Compound(line)]))]);
        let refusal = ExpeditionLog::from_tag(&tag).expect_err("ignoreNBT is not this log's");
        assert_eq!(
            refusal,
            Refusal::LootMatchNotExact {
                ignore_damage: false,
                ignore_nbt: true
            }
        );
        assert!(refusal.is_the_ports_own());
    }

    #[test]
    fn a_count_past_the_byte_is_refused_on_both_readers() {
        // The file writes a byte, so only a hand-edited file or a wire can carry
        // more; both refuse rather than hand the log a value it cannot write back.
        let slot = Tag::Compound(Compound::from([
            (ITEM_ID.into(), Tag::String("minecraft:stone".into())),
            (ITEM_COUNT.into(), Tag::Short(300)),
        ]));
        let data = Compound::from([(TAG_EQUIPMENT.into(), Tag::List(vec![slot]))]);
        assert_eq!(
            ExpeditionLog::from_tag(&data),
            Err(Refusal::CountTooLarge {
                count: 300,
                max: 127
            })
        );

        let wire = Compound::from([
            (TAG_STATUS.into(), Tag::String("NONE".into())),
            (TAG_ID.into(), Tag::Int(0)),
            (TAG_NAME.into(), Tag::String("".into())),
            (
                TAG_STATS.into(),
                Tag::Compound(Compound::from([
                    ("health".into(), Tag::Double(0.0f64.to_bits())),
                    ("saturation".into(), Tag::Double(0.0f64.to_bits())),
                ])),
            ),
            (
                TAG_EQUIPMENT.into(),
                Tag::List(vec![Tag::Compound(Compound::from([
                    (ITEM_ID.into(), Tag::String("minecraft:stone".into())),
                    (ITEM_COUNT.into(), Tag::Int(300)),
                ]))]),
            ),
            (TAG_MOBS.into(), Tag::List(Vec::new())),
            (TAG_LOOT.into(), Tag::List(Vec::new())),
        ]);
        assert_eq!(
            ExpeditionLog::from_compound(&wire),
            Err(Refusal::CountTooLarge {
                count: 300,
                max: 127
            })
        );
    }

    #[test]
    fn every_refusal_this_module_raises_is_namespaced_and_distinct() {
        let all = [
            Refusal::UnknownStatus {
                value: "X".to_owned(),
            },
            Refusal::UnparsableName {
                key: TAG_EQUIPMENT,
                name: "x".to_owned(),
            },
            Refusal::WrongKind { key: TAG_ID },
            Refusal::UnknownLootType { id: None },
            Refusal::LootMatchNotExact {
                ignore_damage: true,
                ignore_nbt: false,
            },
            Refusal::CountTooLarge { count: 200, max: 127 },
        ];
        for (index, refusal) in all.iter().enumerate() {
            assert!(
                refusal.name().starts_with("building.expedition.refusal."),
                "{refusal}"
            );
            assert!(refusal.to_string().starts_with(refusal.name()));
            for other in &all[index + 1..] {
                assert_ne!(refusal.name(), other.name(), "two refusals share a name");
            }
        }
        // The seventh is a pass-through and keeps the wire's own name.
        assert_eq!(
            Refusal::Wire(crate::network::common::Refusal::Missing { key: TAG_ID }).name(),
            "network.refusal.missing"
        );
    }
}
