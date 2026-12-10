//! Making a raider appear: the spawn spiral, the attributes, the equipment, the
//! registration with a colony's event, and the state it keeps.
//!
//! Java reference: `api/entity/mobs/RaiderMobUtils.java:108-148` (`spawn`, the
//! spiral) and `:68-85` (`setMobAttributes`), `api/entity/mobs/
//! AbstractEntityMinecoloniesRaider.java:367-378` (`finalizeSpawn`),
//! `:403-413` (`registerWithColony`), `:380-388` (`remove`), and `api/entity/mobs/
//! AbstractEntityMinecoloniesMonster.java:94-103` (the constructor, which is where
//! a raider's equipment is set).
//!
//! # Where a raider's numbers come from, in Java's order
//!
//! A raid raider is built by `entityToSpawn.create(world)` (`:123`), and that
//! call runs the **constructor** — which sets equipment (`Raider:167`) and
//! attributes from `getDefaultAttributes` (`Monster:319-328`). Then:
//!
//! 1. `absMoveTo(...)` and `addEntity` (`:133-134`): it is in the world;
//! 2. `setColony` (`:135`), `setEventID` (`:136`): two fields;
//! 3. `registerWithColony` (`:137` → `:403-413`): `setMobAttributes` (the
//!    difficulty-driven pass, `RaiderMobUtils.java:68-85`) and
//!    `colony.getEventManager().registerEntity(this, eventID)`.
//!
//! **The attributes are *not* set in `finalizeSpawn`.** That is the one thing the
//! brief for this slice states backwards: `Raider:367-378` overrides
//! `finalizeSpawn` to call `RaiderMobUtils.setEquipment(this)` and nothing else —
//! the stats arrive later, in `registerWithColony` (`:410`), on a mob that is
//! already in the level. The port therefore keeps both moments and puts the same
//! content in each: [`finalize`] equips (Java's `:376`), and the attributes are
//! written on the live entity in [`spawn_raiders`] (Java's `:410`). The one
//! exception is a **camp** mob, which never registers with a colony: its
//! constructor stats (the family constructor, `AbstractEntityBarbarian.java:31`)
//! are written by [`finalize`] itself — see [`camp_attributes`].
//!
//! # The three things this slice cannot do exactly, and says so
//!
//! - **The 5×5 air search** (`BlockPosUtil.findAround(world, pos.offset(dx, 0, dz),
//!   5, 5, SOLID_AIR_POS_SELECTOR)`, `:127`) chooses the position Java actually
//!   spawns at: a solid-or-liquid block with two blocks of air above it. The SDK
//!   exposes a block **state handle** whose only reads are `block`, `property`,
//!   `ordinal` and `with` (`BlockState` in `surface.json`) — there is no
//!   `isSolid`, `isAir` or `liquid`, so `SOLID_AIR_POS_SELECTOR` is not
//!   expressible. `MANQUANT.md` M-10 gives the signature that would close it. The
//!   port spawns at `at + (deviation_x, 0, deviation_z)` — which is what the
//!   search answers whenever that block is ordinary ground, i.e. in the case a
//!   raid is built for — and does **not** invent the `spawnLocation.above()`
//!   fallback (`:130`), because picking it without the search would put every
//!   raider one block up.
//! - **The random yaw** (`:133`): `entity.absMoveTo(..., (float)
//!   Mth.wrapDegrees(world.random.nextDouble() * WHOLE_CIRCLE), 0)`. `LevelRef::
//!   spawn_mob` already draws a random yaw for the mob it makes (its own doc,
//!   `host/levels.rs:795-810`), so the raider does arrive facing somewhere at
//!   random; re-drawing here would consume a second number and still not be
//!   Java's, since the engine's draw already moved the stream.
//! - **A refused creation** (`:125-126`): Java *skips that raider and goes on*,
//!   with the deviation counters untouched (`:138` is inside the `if`). The port
//!   does the same, and only answers [`Refusal::SpawnRefused`] when the whole
//!   call placed nothing — a group of zero is indistinguishable from `count == 0`
//!   and a caller starting a raid has to know.

use mod_api::{
    EntityRef, EquipmentSlot, FinalizeSpawnEvent, Flow, Holder, Host, Identifier, ItemStack,
    LevelRef, LivingRef, RandomSource, ServerHost, SpawnReason, UnspawnedMobEdits, UnspawnedMobRef,
};

use super::equipment;
use super::state::{self, Raider, RAIDER};
use super::stats::{self, SpawnStats};
use super::types::{self, Kind};

// ---------------------------------------------------------------------------
// 1. The attribute ids `setMobAttributes` and `initStatsFor` write
// ---------------------------------------------------------------------------

/// `Attributes.FOLLOW_RANGE` (`RaiderMobUtils.java:71`), resolved to the id the
/// game registers it under (`parts/attributes.rs:41` names `minecraft:max_health`
/// as the shape).
pub const ATTR_FOLLOW_RANGE: &str = "minecraft:follow_range";
/// `Attributes.MOVEMENT_SPEED` (`RaiderMobUtils.java:72`).
pub const ATTR_MOVEMENT_SPEED: &str = "minecraft:movement_speed";
/// `RaiderMobUtils.MOB_ATTACK_DAMAGE`, the attribute this mod **declares**
/// (`RaiderMobUtils.java:45`, `new RangedAttribute("mc_mob_damage", 2.0, 1.0, 20)`
/// in `Constants.MOD_ID`'s namespace). `MANQUANT.md` M-9 records that nothing in
/// the port declares it yet, so writing it is refused by the engine until the
/// orchestrator adds the registration.
pub const ATTR_MOB_ATTACK_DAMAGE: &str = "minecolonies:mc_mob_damage";
/// `Attributes.ARMOR` (`AbstractEntityMinecoloniesMonster.java:248`).
pub const ATTR_ARMOR: &str = "minecraft:armor";
/// `Attributes.MAX_HEALTH` (`AbstractEntityMinecoloniesMonster.java:250`).
pub const ATTR_MAX_HEALTH: &str = "minecraft:max_health";

// ---------------------------------------------------------------------------
// 2. The spiral (RaiderMobUtils.java:118-144)
// ---------------------------------------------------------------------------

/// The last deviation before the column changes: `if (spawnDeviationZ > 5)`
/// (`RaiderMobUtils.java:140`). Six slots per column, so the group is 6×n blocks
/// around the aim point.
pub const LAST_DEVIATION: i32 = 5;

/// Why the engine is told a raider spawns. Java's raid spawn goes through
/// `CompatibilityUtils.addEntity` (`:134`) → `Level.addFreshEntity`, which
/// carries **no** `EntitySpawnReason` at all; `SpawnReason::Event` is the one the
/// enum documents as "a world event, such as a village siege"
/// (`world/types.rs:819-...`), which is what a raid is.
pub const SPAWN_REASON: SpawnReason = SpawnReason::Event;

/// The fallback for the pirate captain's coin when the level has no random
/// stream: the **second** set (`RaiderMobUtils.java:193-199`), which is the
/// `false` branch of `pirate_armour`.
pub const FALLBACK_PIRATE_ARMOUR: bool = false;

/// The next deviation, exactly as `:138-144` advances it: **Z first**, and the
/// column increments after the sixth (`:140-144`).
///
/// `(0, 0) → (0, 1) → … → (0, 5) → (1, 0)`, so a group of six is one column of
/// six blocks along Z and the seventh raider opens the next column along X.
pub const fn next_deviation(x: i32, z: i32) -> (i32, i32) {
    // `:138` `spawnDeviationZ += 1;`
    let z = z + 1;
    // `:140-144` `if (spawnDeviationZ > 5) { spawnDeviationZ = 0; spawnDeviationX += 1; }`
    if z > LAST_DEVIATION {
        (x + 1, 0)
    } else {
        (x, z)
    }
}

/// The `count` deviations a run with **no refused spawn** walks through, in
/// Java's order.
///
/// A run with a refused spawn is shorter than this: Java only advances the
/// counters inside `if (entity != null)` (`:125-138`), so a refused slot is
/// retried by the next raider. [`next_deviation`] is the one step both walks use,
/// which is what keeps them from drifting apart.
pub fn deviations(count: usize) -> Vec<(i32, i32)> {
    let mut out = Vec::with_capacity(count);
    let (mut x, mut z) = (0, 0);
    for _ in 0..count {
        out.push((x, z));
        (x, z) = next_deviation(x, z);
    }
    out
}

/// The block a deviation aims at: `spawnLocation.offset(spawnDeviationX, 0,
/// spawnDeviationZ)` (`:127`), **without** the 5×5 air search around it (see the
/// module note and `MANQUANT.md` M-10).
pub const fn spawn_position(at: [i32; 3], deviation: (i32, i32)) -> [i32; 3] {
    [at[0] + deviation.0, at[1], at[2] + deviation.1]
}

/// The `count` positions [`spawn_raiders`] aims at when nothing is refused.
pub fn spawn_positions(at: [i32; 3], count: usize) -> Vec<[i32; 3]> {
    deviations(count)
        .into_iter()
        .map(|deviation| spawn_position(at, deviation))
        .collect()
}

/// The position as the host takes it. Java's `absMoveTo(spawnpos.getX(),
/// spawnpos.getY(), spawnpos.getZ(), …)` (`:133`) passes the **block corner**, not
/// `+0.5`: the raider stands at the corner and the engine's own collision pushes
/// it out, exactly as in Java.
fn corner(at: [i32; 3]) -> [f64; 3] {
    [f64::from(at[0]), f64::from(at[1]), f64::from(at[2])]
}

// ---------------------------------------------------------------------------
// 3. What the colony gives, and what it does not
// ---------------------------------------------------------------------------

/// The five things `RaiderMobUtils.spawn` reads off its `IColony`, in one value.
///
/// Java passes the `IColony` itself and reads it four times:
/// `colony.getID()` (`:228`), `getRaiderManager().getRaidDifficultyModifier()`
/// (`:70`), `getRaiderManager().getColonyRaidLevel()` (`:73`) and
/// `getEventManager()` (`Raider:411`). **The port has no such object to pass.**
/// Its colony record is `crate::colony::Colony` (`src/colony/colonie.rs:211-228`),
/// which carries an id, a name, a level, a centre, citizens, buildings, orders and
/// members — and **no raider manager**: the difficulty and the colony's raid level
/// live in `crate::manager_03::raid` (`difficulty_modifier`, `colony_raid_level`,
/// computed from residents and buildings), and they are computed by whoever starts
/// the raid, not stored on the record.
///
/// So the caller composes these five facts and hands them over; this slice reads
/// them and never guesses one. That is the second false premise of the brief
/// (« `colony` »), and it is a fact of the port, not a shortcut here.
#[derive(Clone, Copy)]
pub struct RaidTarget<'a> {
    /// `colony.getID()`. `0` is Java's `colony == null`, and is refused.
    pub colony: i32,
    /// The block position of the block entity that holds the colony's record —
    /// the anchor `wiring::colony_of` answers with, which is what the attachment
    /// saves in place of `IColonyManager.getColonyByWorld` (M-1).
    pub main_pos: [i32; 3],
    /// `getRaiderManager().getRaidDifficultyModifier()` (`RaiderMobUtils.java:70`).
    pub difficulty: f64,
    /// `getRaiderManager().getColonyRaidLevel()` (`:73`), an `int`.
    pub raid_level: i32,
    /// `colony.getEventManager()` (`Raider:411`): the book that answers
    /// `registerEntity` (`manager_05/events.rs:363`).
    pub events: &'a crate::manager_05::EventBook,
}

/// The five attribute base values one raider's spawn writes, in Java's order.
///
/// **Five, not six**: vanilla's `ATTACK_DAMAGE` is the sixth attribute a raider
/// *has* (`AbstractEntityMinecoloniesMonster.java:327` adds it at
/// `getDefaultValue()`), but neither `setMobAttributes` nor `initStatsFor` ever
/// writes it — the raider hits with the mod's own `mc_mob_damage` — so adding a
/// sixth tuple here would write a number Java does not write.
///
/// The order is `setMobAttributes` then `initStatsFor`, and it is observable: the
/// health is set **last** because `:251` sets the current health from the max it
/// has just written, so a caller that reversed the two would leave a wounded mob
/// behind. From `RaiderMobUtils.java:71-72` (the two that do not depend on the
/// class) then `AbstractEntityMinecoloniesMonster.java:245` (damage), `:247-248`
/// (armour), `:250` (max health).
pub fn attributes(stats: &SpawnStats) -> [(&'static str, f64); 5] {
    [
        // `:71` `mob.getAttribute(FOLLOW_RANGE).setBaseValue(FOLLOW_RANGE * 2)`
        (ATTR_FOLLOW_RANGE, stats.follow_range),
        // `:72` the speed, ×1.2 from difficulty 2.4
        (ATTR_MOVEMENT_SPEED, stats.movement_speed),
        // `Monster:245` `this.getAttribute(MOB_ATTACK_DAMAGE.get()).setBaseValue(baseDamage)`
        (ATTR_MOB_ATTACK_DAMAGE, stats.init.attack_damage),
        // `Monster:247-248` `final double armor = difficulty * ARMOR; … setBaseValue(armor)`
        (ATTR_ARMOR, stats.init.armor),
        // `Monster:250` `this.getAttribute(MAX_HEALTH).setBaseValue(baseHealth)`
        (ATTR_MAX_HEALTH, stats.init.max_health),
    ]
}

/// `setMobAttributes` for one row of T2's table: T1's arithmetic with this
/// raider's `initStatsFor` variant (`RaiderMobUtils.java:84` → the concrete
/// class's override).
pub fn stats_for(kind: &Kind, target: &RaidTarget<'_>) -> SpawnStats {
    stats::spawn_stats(target.raid_level, target.difficulty, kind.variant)
}

// ---------------------------------------------------------------------------
// 4. Why a spawn did nothing, named
// ---------------------------------------------------------------------------

/// Why the equipment of a fresh raider is not what Java's is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this module's own refusal set, closed on purpose
pub enum EquipRefusal {
    /// `Host::item_key` answered `None`: the completed registry does not contain
    /// this id. For `minecolonies:chiefsword` and `minecolonies:pharaoscepter`
    /// that is **`MANQUANT.md` M-8b** — the two `data/minecolonies/horizon/item/`
    /// files nobody wrote — and for any other id it is MS-8b's twin: a rename.
    UnknownItem(&'static str),
    /// The engine refused the slot write: a stale handle, or a stack it would not
    /// take. Java's `setItemSlot` cannot fail.
    WriteFailed,
}

impl EquipRefusal {
    /// The refusal's name, for a log line or a test.
    pub const fn name(self) -> &'static str {
        match self {
            EquipRefusal::UnknownItem(_) => "unknown_item",
            EquipRefusal::WriteFailed => "write_failed",
        }
    }
}

/// Why [`spawn_raiders`] placed nothing, or stopped placing.
///
/// The first four are the contract's, the next two are this slice's own, and the
/// last two are the engine's answers folded into names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this module's own refusal set, closed on purpose
pub enum Refusal {
    /// `RaiderMobUtils.java:116` — `world != null`. The port cannot have a null
    /// level, so the caller says `None` for "there is no level to spawn in".
    NoLevel,
    /// `:116` — `numberOfSpawns > 0`. A raid of zero is not a raid.
    ZeroCount,
    /// `Raider:405` — `colony == null`. Java's `setColony(null)` leaves the field
    /// null (`:497-503` ignores the argument), and `registerWithColony` then
    /// removes the raider.
    NoColony,
    /// `Raider:405-409` — `eventID == 0`: a raider that belongs to no event is
    /// removed. **Divergence, measured**: Java creates and removes one entity per
    /// raider; the port refuses before the loop, so nothing is created. Same end
    /// state, and no `count` wasted spawns.
    NoEvent,
    /// This row of T2's table is a **camp** type. `RaiderMobUtils.spawn` is only
    /// called for `AbstractEntityMinecoloniesRaider` (`:44`), which is T2's
    /// `walks_toward_colony`; a camp belongs to no raid event (`MobAIRegistry:57`
    /// gives it `CampWalkAI` instead).
    NotARaidKind,
    /// The difficulty is NaN or infinite. Java would carry it into
    /// `setBaseValue`; the port refuses, because the attachment could not save it
    /// either (`state::Refusal::NotFinite`).
    NotFinite,
    /// The engine refused every creation (`:125-126`): no raider was added, so the
    /// group is empty. Java answers nothing at all here, which reads exactly like
    /// a `count` of zero.
    SpawnRefused,
    /// A fresh raider could not be given the equipment its row names — M-8b's two
    /// missing items, or a refused slot write. The raider is removed, as Java
    /// removes what it cannot register.
    Equipment(EquipRefusal),
    /// The engine refused a base value for this attribute. The case that matters
    /// is `minecolonies:mc_mob_damage`: nothing in the port declares it yet
    /// (**M-9**), so `RaiderMobUtils.java:45`'s attribute does not exist and every
    /// raider's damage is unwritable. The one raider it was refused on is removed.
    Attribute(&'static str),
}

impl Refusal {
    /// The refusal's name, for a log line or a test.
    pub const fn name(self) -> &'static str {
        match self {
            Refusal::NoLevel => "no_level",
            Refusal::ZeroCount => "zero_count",
            Refusal::NoColony => "no_colony",
            Refusal::NoEvent => "no_event",
            Refusal::NotARaidKind => "not_a_raid_kind",
            Refusal::NotFinite => "not_finite",
            Refusal::SpawnRefused => "spawn_refused",
            Refusal::Equipment(_) => "equipment",
            Refusal::Attribute(_) => "attribute",
        }
    }
}

// ---------------------------------------------------------------------------
// 5. The spawn (RaiderMobUtils.java:108-148)
// ---------------------------------------------------------------------------

/// Spawns `count` raiders of `kind` around `at`, registers each with the raid
/// event `event_id` of `target`'s colony, and hands back the ones that are still
/// there.
///
/// The returned list holds the **registered** raiders: a raider the event refused
/// is removed from the world before this returns, exactly as
/// `EventManager.registerEntity` removes it (`EventManager.java:104-113`
/// → `manager_05/events.rs:363`'s `Route::Discarded`), so a caller never gets a
/// handle to something that is gone.
pub fn spawn_raiders(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    kind: &Kind,
    count: i32,
    at: [i32; 3],
    target: &RaidTarget<'_>,
    event_id: i32,
) -> Result<Vec<EntityRef>, Refusal> {
    // `:116` — `spawnLocation != null && entityToSpawn != null && world != null &&
    // numberOfSpawns > 0`. `at` and `kind` cannot be null in Rust, so the guard
    // keeps the level and the count.
    let level = level.ok_or(Refusal::NoLevel)?;
    if count <= 0 {
        return Err(Refusal::ZeroCount);
    }
    // `Raider:405` — `if (colony == null || eventID == 0 || dead)`. `dead` cannot
    // be true here: the raider does not exist yet.
    if target.colony == 0 {
        return Err(Refusal::NoColony);
    }
    if event_id == 0 {
        return Err(Refusal::NoEvent);
    }
    if !kind.walks_toward_colony() {
        return Err(Refusal::NotARaidKind);
    }
    if !target.difficulty.is_finite() {
        return Err(Refusal::NotFinite);
    }
    let kind_id = kind.identifier().to_string();
    let raid_stats = stats_for(kind, target);
    let mut spawned: Vec<EntityRef> = Vec::with_capacity(count as usize);
    // `:118-119` — `int spawnDeviationX = 0; int spawnDeviationZ = 0;`
    let (mut deviation_x, mut deviation_z) = (0, 0);
    for _ in 0..count {
        // `:127` — the offset point the air search starts from. See the module
        // note: the search itself is M-10.
        let pos = spawn_position(at, (deviation_x, deviation_z));
        // `:123`/`:134` — `create(world)` then `CompatibilityUtils.addEntity`.
        let Some(entity) = level.spawn_mob(&mut *host, &kind_id, corner(pos), SPAWN_REASON) else {
            // `:125-126` — `if (entity != null)`: this slot is skipped and the
            // deviation is **not** advanced, because `:138` sits inside the
            // branch. The next raider aims at the same block.
            continue;
        };
        // `:138-144` — the deviation advances on a successful spawn only.
        (deviation_x, deviation_z) = next_deviation(deviation_x, deviation_z);
        match adopt(host, level, entity, kind, target, event_id, &raid_stats) {
            // `Route::Registered`: the event owns it, and it stays.
            Ok(true) => spawned.push(entity),
            // `Route::Discarded` (or a mob the engine would not give a handle
            // for): removed, and the group is one shorter.
            Ok(false) => {}
            // An attribute the engine does not have is a configuration fault, not
            // a raider that can be finished: the one raider it was refused on is
            // removed and the answer names the attribute.
            Err(refusal) => {
                entity.discard(&mut *host);
                return Err(refusal);
            }
        }
    }
    if spawned.is_empty() {
        return Err(Refusal::SpawnRefused);
    }
    Ok(spawned)
}

/// Everything Java does to one raider after the engine made it, in Java's order:
/// equipment (`Raider:167`), the colony and the event (`:135-136`), the stats
/// (`:410`), the registration (`:411`) and the removal Java answers a refusal with
/// (`:404-409`, `EventManager.java:109`).
///
/// `Ok(true)` is a raider the event registered; `Ok(false)` is one that was
/// removed; the error is the named reason this raider is not going to be usable.
fn adopt(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    kind: &Kind,
    target: &RaidTarget<'_>,
    event_id: i32,
    raid_stats: &SpawnStats,
) -> Result<bool, Refusal> {
    // (b) `Raider:167` — the constructor's `RaiderMobUtils.setEquipment(this)`.
    // Java's raid path never runs `finalizeSpawn`: `CompatibilityUtils.addEntity`
    // is `world.addFreshEntity` (`api/util/CompatibilityUtils.java:45-48`), so
    // `:376` is dead code on this path and the constructor's write is the only
    // one. The port's `spawn_mob` *does* fire `finalize_spawn`, so the hook has
    // already written a kit here; this second write is the one that counts, and
    // the coin it draws is the single effective flip Java would have made.
    if coin_matters(kind) {
        let coin = pirate_coin(level, host);
        let Some(living) = host.living(entity) else {
            return Ok(false);
        };
        equip_living(host, living, kind, coin).map_err(Refusal::Equipment)?;
    }
    // (c) `:135` `setColony(colony)` and `:136` `setEventID(eventID)`, in the two
    // fields Java keeps and the port's attachment replaces.
    let saved = Raider::spawned(target.colony, target.main_pos, event_id, target.difficulty);
    if RAIDER
        .set(host.attachments(), Holder::Entity(entity.id()), saved)
        .is_err()
    {
        // A raider whose five facts cannot be saved is one that would come back
        // stateless — the outcome `:257-260` gives on the other side of a save.
        return Ok(false);
    }
    // (d) `:410` `RaiderMobUtils.setMobAttributes(this, getColony())`, on a mob
    // that is in the level, then `:251` `setHealth(getMaxHealth())`.
    let Some(living) = host.living(entity) else {
        return Ok(false);
    };
    for (attribute, value) in attributes(raid_stats) {
        if !living.set_attribute_base(&mut *host, attribute, value) {
            return Err(Refusal::Attribute(attribute));
        }
    }
    if !living.set_health(&mut *host, raid_stats.init.max_health as f32) {
        return Err(Refusal::Attribute(ATTR_MAX_HEALTH));
    }
    // (e) `:411` `colony.getEventManager().registerEntity(this, eventID)`, which
    // removes the entity when the event does not take it (`EventManager.java:109`).
    match target.events.register_entity(event_id) {
        crate::manager_05::Route::Registered => Ok(true),
        crate::manager_05::Route::Discarded => {
            // Java's `EventManager.java:108-110`: `entity.remove(DISCARDED)`.
            entity.discard(&mut *host);
            Ok(false)
        }
    }
}

// ---------------------------------------------------------------------------
// 6. Equipment (RaiderMobUtils.java:155-202, through T2)
// ---------------------------------------------------------------------------

/// Whether the coin changes anything for this row: `true` for a pirate captain,
/// the one kind `RaiderMobUtils.java:184` draws four armour pieces for.
///
/// **Asked of T2's own function rather than restating the condition**, so the
/// draw and the equipment can never disagree about who is a captain.
fn coin_matters(kind: &Kind) -> bool {
    equipment::equipment_of(kind, true) != equipment::equipment_of(kind, false)
}

/// `new Random().nextBoolean()` (`RaiderMobUtils.java:186`).
///
/// Java seeds a **fresh** `Random` per call, so the coin is not part of the
/// level's stream at all. The port has one source — `LevelRef::with_random`, the
/// level's own stream (`world/types.rs:347-357`) — and takes it. A level that
/// answers no stream (not the authoritative one, `host/levels.rs:606`) gets
/// [`FALLBACK_PIRATE_ARMOUR`] instead of a refused raid.
fn pirate_coin(level: LevelRef, host: &mut dyn ServerHost) -> bool {
    level
        .with_random(&mut *host, |random| random.next_boolean())
        .unwrap_or(FALLBACK_PIRATE_ARMOUR)
}

/// The items one row wears, resolved to registry keys, in Java's slot order.
///
/// Nothing is invented: the slots and ids come from T2's table
/// (`equipment.rs:303`), and `Host::item_key` is the registry's own answer
/// (`host/items.rs:22`).
fn resolve(
    host: &dyn Host,
    kind: &Kind,
    pirate_first: bool,
) -> Result<Vec<(EquipmentSlot, ItemStack)>, EquipRefusal> {
    let mut out = Vec::new();
    for piece in equipment::equipment_of(kind, pirate_first) {
        let item = piece.item_id();
        let Some(key) = host.item_key(&item) else {
            return Err(EquipRefusal::UnknownItem(piece.item));
        };
        out.push((piece.slot, ItemStack::of(key)));
    }
    Ok(out)
}

/// [`resolve`]'s twin for a mob the game made but has not added yet — the editor
/// a `finalize_spawn` listener is handed (`UnspawnedMobEdits::set_equipment`,
/// `entity/unspawned_mob.rs:56-61`).
pub fn equip_unspawned(
    host: &dyn Host,
    edits: &dyn UnspawnedMobEdits,
    mob: UnspawnedMobRef,
    kind: &Kind,
    pirate_first: bool,
) -> Result<usize, EquipRefusal> {
    let pieces = resolve(host, kind, pirate_first)?;
    for (slot, stack) in &pieces {
        edits
            .set_equipment(mob, *slot, Some(stack.clone()))
            .map_err(|_| EquipRefusal::WriteFailed)?;
    }
    Ok(pieces.len())
}

/// The same writes on a raider that is already in the level:
/// `LivingEntity.setItemSlot` (`host/living.rs:533`), which is what
/// `RaiderMobUtils.setEquipment` calls (`:157-201`).
fn equip_living(
    host: &mut dyn ServerHost,
    living: LivingRef,
    kind: &Kind,
    pirate_first: bool,
) -> Result<usize, EquipRefusal> {
    let pieces = resolve(&*host, kind, pirate_first)?;
    for (slot, stack) in &pieces {
        match living.set_equipment(&mut *host, *slot, Some(stack.clone())) {
            Ok(true) => {}
            _ => return Err(EquipRefusal::WriteFailed),
        }
    }
    Ok(pieces.len())
}

// ---------------------------------------------------------------------------
// 7. `finalizeSpawn` (AbstractEntityMinecoloniesRaider.java:367-378)
// ---------------------------------------------------------------------------

/// The three attribute bases a **camp** mob receives at creation, or `None` for
/// a raid row.
///
/// Java writes them in the camp family constructor, after the monster
/// constructor's equipment (`AbstractEntityBarbarian.java:31` and its five
/// siblings, measured in [`stats::camp_stats`]):
/// `initStatsFor(BARBARIAN_BASE_HEALTH * (d + 0.1), d + 0.1, ATTACK_DAMAGE * d)`
/// with `d = world.getDifficulty().getId()` — the **world** difficulty, never a
/// colony's raid level, which a camp mob has none of. The write order is
/// `initStatsFor`'s (`Monster:245`, `:247-248`, `:250`): damage, armour, health.
/// `follow_range` and `movement_speed` are absent on purpose: no camp class
/// writes them, so they stay at `getDefaultAttributes` (70 blocks, 0.25).
///
/// A raid kind returns `None`: its numbers depend on the colony's raid level
/// and difficulty modifier and arrive in [`spawn_raiders`] (`adopt`), on a mob
/// already in the world — this hook must not touch them.
pub fn camp_attributes(kind: &Kind, world_difficulty_id: i32) -> Option<[(&'static str, f64); 3]> {
    if !kind.camp {
        return None;
    }
    // The camps jointure, not `stats::camp_stats` directly: it refuses a raid
    // row by name, and `kind.variant` is the row's own `initStatsFor` override.
    let stats = crate::camps::camp::camp_stats_du_kind(kind, world_difficulty_id).ok()?;
    Some([
        (ATTR_MOB_ATTACK_DAMAGE, stats.attack_damage),
        (ATTR_ARMOR, stats.armor),
        (ATTR_MAX_HEALTH, stats.max_health),
    ])
}

/// `finalizeSpawn`: `RaiderMobUtils.setEquipment(this)` (`:376-377`), plus —
/// for a camp kind only — the constructor stats above.
///
/// **No attributes here for a raid mob.** Java's `finalizeSpawn` does not touch
/// a single attribute: the numbers arrive in `registerWithColony` (`:410`), on a
/// mob that is already in the world, because they depend on the colony's raid
/// level and its difficulty modifier, neither of which a finalized mob carries.
/// The port keeps that split for raid kinds — equipment here, attributes in
/// [`spawn_raiders`].
///
/// A camp mob is in the other position: it never reaches `registerWithColony`
/// (no colony, no event), and in Java its stats come from its family
/// constructor (`AbstractEntityBarbarian.java:31`). A mob the game makes in the
/// port runs no Java constructor, so this hook — the one creation gate a spawn
/// egg, `/summon` or a spawner passes through — is where
/// [`camp_attributes`] is written, after the equipment, as in Java's order
/// (monster constructor, then the family constructor).
///
/// The coin is not drawn: this hook's host is read-only (`fn finalize_spawn(&self,
/// _: &dyn Host, …)` in `surface.json`), so `LevelRef::with_random` — which needs
/// `&mut dyn ServerHost` — is out of reach, and a captain made by the game
/// (a natural spawn, `/summon`) wears [`FALLBACK_PIRATE_ARMOUR`]'s four pieces.
/// `MANQUANT.md` M-12 records what would close that. On the raid path the mistake
/// does not last: [`spawn_raiders`] writes the constructor's kit again with a real
/// coin, and that second write is the one that shows — which is Java's shape too,
/// where `:376` overwrites `:167` whenever `finalizeSpawn` does run.
///
/// **A note for whoever registers this hook**: Java's raid spawn does *not* run
/// `finalizeSpawn` at all — `RaiderMobUtils.spawn` ends in
/// `CompatibilityUtils.addEntity`, i.e. `world.addFreshEntity`
/// (`api/util/CompatibilityUtils.java:45-48`), which only joins the level. The
/// port's `LevelRef::spawn_mob` fires `finalize_spawn` for every mob it makes, so
/// this listener equips a raid raider that Java would have equipped one write
/// earlier. Same items, one write more.
pub fn finalize(host: &dyn Host, event: &mut FinalizeSpawnEvent<'_>) -> Flow {
    let Ok(id) = Identifier::parse(event.kind) else {
        return Flow::Continue;
    };
    let Some(kind) = types::from_identifier(&id) else {
        return Flow::Continue;
    };
    // A refused item or slot is left to the caller that can do something with it:
    // a `finalize_spawn` listener cannot refuse a mob (`spawn_cancelled` would
    // stop the spawn altogether, which is worse than a raider holding one item
    // less). M-8b is the file to write, not a mob to cancel.
    let _ = equip_unspawned(
        &*host,
        event.edits,
        event.mob,
        kind,
        FALLBACK_PIRATE_ARMOUR,
    );
    // A camp kind's constructor stats (`camp_attributes`): the world difficulty
    // id arrives in the event (`Difficulty.base`, larger values taken as 3).
    // A raid kind gets `None` here and keeps its raid-level numbers from
    // `spawn_raiders`. A refused base write is left alone for the same reason
    // as a refused slot above: a listener cannot refuse the mob, only lose
    // that one attribute.
    if let Some(attributes) = camp_attributes(kind, i32::from(event.difficulty.base.min(3))) {
        for (attribute, value) in attributes {
            if let Ok(attribute_id) = Identifier::parse(attribute) {
                let _ = event
                    .edits
                    .set_attribute_base(event.mob, &attribute_id, value);
            }
        }
    }
    Flow::Continue
}

// ---------------------------------------------------------------------------
// 8. What the attachment is for, on the way back in
// ---------------------------------------------------------------------------

/// The verdict of reading a raider's attachment back, as a named value.
///
/// A thin alias on purpose: [`state::Raider::reload`] is the rule, and this is the
/// name `spawn_raiders`' callers (T4's load path) will match on.
pub fn reload(saved: &Raider) -> state::Reload {
    saved.reload()
}

// ---------------------------------------------------------------------------
// 9. Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::harness::{FakeHost, FakeLevel};
    use crate::manager_05::EventBook;

    fn kind(path: &str) -> &'static Kind {
        types::from_path(path).unwrap_or_else(|| panic!("{path} is one of the 36 rows"))
    }

    /// A colony of id 7 whose anchor is the main building at the origin, raided at
    /// difficulty 1.0 by a colony of raid level 0 — the numbers of `RaidTarget`'s
    /// four fields, held in one place.
    fn target(events: &EventBook) -> RaidTarget<'_> {
        RaidTarget {
            colony: 7,
            main_pos: [0, 64, 0],
            difficulty: 1.0,
            raid_level: 0,
            events,
        }
    }

    // -- the spiral (RaiderMobUtils.java:118-144) ---------------------------

    #[test]
    fn the_first_six_raiders_open_one_column_along_z() {
        // `:138-144` — `spawnDeviationZ += 1` then, past 5, `spawnDeviationZ = 0;
        // spawnDeviationX += 1`. The first raider is the aim point itself, because
        // the counter is incremented *after* it is used.
        assert_eq!(
            deviations(6),
            vec![(0, 0), (0, 1), (0, 2), (0, 3), (0, 4), (0, 5)]
        );
    }

    #[test]
    fn the_seventh_raider_opens_the_next_column_and_the_twelfth_the_third() {
        let all = deviations(19);
        assert_eq!(all[6], (1, 0), "the seventh starts the second column");
        assert_eq!(all[11], (1, 5), "the sixth of that column is still on Z");
        assert_eq!(all[12], (2, 0), "the thirteenth opens the third");
        assert_eq!(all[18], (3, 0));
        // The column is six slots deep, never seven: `:140` is `> 5`.
        assert_eq!(all.iter().filter(|(x, _)| *x == 0).count(), 6);
        assert_eq!(all.iter().filter(|(x, _)| *x == 1).count(), 6);
    }

    #[test]
    fn the_deviation_step_is_the_one_java_writes() {
        // Edge of the wrap, both sides, so an off-by-one cannot survive.
        assert_eq!(next_deviation(0, 4), (0, 5));
        assert_eq!(next_deviation(0, 5), (1, 0));
        assert_eq!(next_deviation(3, 5), (4, 0));
    }

    #[test]
    fn six_raiders_keep_the_aim_height_and_move_along_z_only() {
        // `at` is `[10, 64, -7]`; the spiral is horizontal (`:127` offsets y by 0).
        assert_eq!(
            spawn_positions([10, 64, -7], 6),
            vec![
                [10, 64, -7],
                [10, 64, -6],
                [10, 64, -5],
                [10, 64, -4],
                [10, 64, -3],
                [10, 64, -2],
            ]
        );
        assert_eq!(spawn_positions([0, 0, 0], 0), Vec::<[i32; 3]>::new());
    }

    #[test]
    fn a_position_is_the_block_corner_not_its_centre() {
        // `:133` — `absMoveTo(spawnpos.getX(), …)` passes the int as a double, so
        // 10 stays 10.0 and not 10.5. The engine's own collision moves the mob;
        // adding half a block here would be a different position from Java's.
        assert_eq!(corner([10, 64, -7]), [10.0, 64.0, -7.0]);
    }

    // -- the refusals that must not touch the host --------------------------

    #[test]
    fn no_level_a_zero_count_a_zero_colony_and_a_zero_event_spawn_nothing() {
        let events = EventBook::new();
        let target = target(&events);
        let barbarian = kind("barbarian");

        let mut host = FakeHost::new();
        let level = host.level.level();
        assert_eq!(
            spawn_raiders(&mut host, None, barbarian, 6, [0, 64, 0], &target, 12),
            Err(Refusal::NoLevel),
            "`:116` — `world != null`"
        );
        assert_eq!(
            spawn_raiders(&mut host, Some(level), barbarian, 0, [0, 64, 0], &target, 12),
            Err(Refusal::ZeroCount),
            "`:116` — `numberOfSpawns > 0`"
        );
        assert_eq!(
            spawn_raiders(&mut host, Some(level), barbarian, 6, [0, 64, 0], &target, 0),
            Err(Refusal::NoEvent),
            "`Raider:405-409` — `eventID == 0`"
        );
        let no_colony = RaidTarget {
            colony: 0,
            ..target
        };
        assert_eq!(
            spawn_raiders(&mut host, Some(level), barbarian, 6, [0, 64, 0], &no_colony, 12),
            Err(Refusal::NoColony),
            "`Raider:405` — `colony == null`"
        );
        // None of the four created an entity, asked the level for one, or read
        // anything at all: the guards run before the first host call.
        assert!(host.calls().is_empty(), "{:?}", host.tags());
        assert_eq!(Refusal::NoLevel.name(), "no_level");
        assert_eq!(Refusal::ZeroCount.name(), "zero_count");
        assert_eq!(Refusal::NoColony.name(), "no_colony");
        assert_eq!(Refusal::NoEvent.name(), "no_event");
    }

    #[test]
    fn a_camp_row_is_refused_before_anything_spawns() {
        // `RaiderMobUtils.spawn` only ever receives an
        // `AbstractEntityMinecoloniesRaider`; T8's camps extend the camp abstract
        // instead, and belong to no event (`MobAIRegistry:57`).
        let events = EventBook::new();
        let target = target(&events);
        let mut host = FakeHost::new();
        let level = host.level.level();
        assert_eq!(
            spawn_raiders(&mut host, Some(level), kind("campbarbarian"), 3, [0, 64, 0], &target, 12),
            Err(Refusal::NotARaidKind)
        );
        assert!(host.calls().is_empty(), "{:?}", host.tags());
        assert_eq!(Refusal::NotARaidKind.name(), "not_a_raid_kind");

        // And the same guard lets a raid row through, which is what makes the
        // refusal an answer about the kind and not about the colony.
        let no_colony = RaidTarget {
            colony: 0,
            ..target
        };
        assert_eq!(
            spawn_raiders(&mut host, Some(level), kind("barbarian"), 1, [0, 64, 0], &no_colony, 12),
            Err(Refusal::NoColony),
            "a raid row gets past the kind guard and stops at the colony"
        );
    }

    #[test]
    fn a_non_finite_difficulty_is_refused_before_the_first_spawn() {
        let events = EventBook::new();
        let mut host = FakeHost::new();
        let level = host.level.level();
        for difficulty in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let target = RaidTarget {
                difficulty,
                ..target(&events)
            };
            assert_eq!(
                spawn_raiders(&mut host, Some(level), kind("barbarian"), 1, [0, 64, 0], &target, 12),
                Err(Refusal::NotFinite)
            );
        }
        assert!(host.calls().is_empty(), "{:?}", host.tags());
    }

    #[test]
    fn a_level_that_refuses_every_spawn_leaves_no_entity_and_says_so() {
        // `:123-126` — a refused creation is skipped, the deviation does not move,
        // and the loop keeps going. When every slot is refused Java leaves an
        // empty world and answers nothing; the port answers the name.
        let events = EventBook::new();
        let target = target(&events);
        let mut host = FakeHost::new();
        let elsewhere = FakeLevel::new("minecraft:the_nether").level();
        let refusal =
            spawn_raiders(&mut host, Some(elsewhere), kind("barbarian"), 1, [0, 64, 0], &target, 12)
                .expect_err("nothing could be created in another level");
        assert_eq!(refusal, Refusal::SpawnRefused);
        assert_eq!(refusal.name(), "spawn_refused");
        // Exactly one attempt, at the aim point, and no mob was made.
        assert_eq!(
            host.calls(),
            vec![crate::harness::Call::Spawn {
                kind: "minecolonies:barbarian".to_owned(),
                at: [0.0, 64.0, 0.0],
            }]
        );
        assert!(host.level.mob(1).is_none(), "no entity was added");
    }

    // -- the attributes (RaiderMobUtils.java:68-85, Monster:243-252) --------

    #[test]
    fn the_five_attribute_writes_are_java_s_order_and_java_s_values() {
        let events = EventBook::new();
        let stats = stats_for(kind("barbarian"), &target(&events));
        assert_eq!(
            attributes(&stats),
            [
                // `:71`, `:72`, `Monster:245`, `:247-248`, `:250`
                (ATTR_FOLLOW_RANGE, 70.0),
                (ATTR_MOVEMENT_SPEED, 0.25),
                (ATTR_MOB_ATTACK_DAMAGE, 2.0),
                (ATTR_ARMOR, 1.0),
                (ATTR_MAX_HEALTH, 10.0),
            ]
        );
        // The mod's own attribute is the fourth id of the five, and it is the one
        // that is not vanilla (M-9).
        assert_eq!(ATTR_MOB_ATTACK_DAMAGE, "minecolonies:mc_mob_damage");
        assert!(attributes(&stats)
            .iter()
            .all(|(id, _)| *id != "minecraft:attack_damage"),
            "`Monster:327` leaves vanilla's ATTACK_DAMAGE alone: the raider hits with mc_mob_damage");
    }

    #[test]
    fn a_chief_reaches_its_variant_through_its_row() {
        // T2's `Variant::Chief` (`EntityChiefBarbarianRaider.java:33-37`): armour
        // `difficulty * 2`, damage `+ 1`, health `× 1.5` — at difficulty 1.0 and
        // raid level 0 that is 2.0, 3.0 and 15.0. T3's job is the wiring from the
        // row to T1's arithmetic, so this is checked here and not there.
        let events = EventBook::new();
        let raid = target(&events);
        let writes = attributes(&stats_for(kind("chiefbarbarian"), &raid));
        assert_eq!(writes[2], (ATTR_MOB_ATTACK_DAMAGE, 3.0));
        assert_eq!(writes[3], (ATTR_ARMOR, 2.0));
        assert_eq!(writes[4], (ATTR_MAX_HEALTH, 15.0));
    }

    #[test]
    fn the_speed_write_changes_exactly_at_the_difficulty_2_4_boundary() {
        // `RaiderMobUtils.java:72` — `< 2.4` then `MOVEMENT_SPEED * 1.2`.
        let events = EventBook::new();
        let under = RaidTarget {
            difficulty: 2.399,
            ..target(&events)
        };
        let at = RaidTarget {
            difficulty: 2.4,
            ..target(&events)
        };
        let row = kind("barbarian");
        assert_eq!(attributes(&stats_for(row, &under))[1].1, 0.25);
        let fast = attributes(&stats_for(row, &at))[1].1;
        assert!((fast - 0.3).abs() < 1e-12, "{fast} is 0.25 * 1.2");
        assert!(fast > 0.25);
    }

    #[test]
    fn the_health_never_drops_below_ten_and_the_damage_stops_climbing() {
        // `:93-96` and `:76-79`, through the row: the two ends a spawn can meet.
        let events = EventBook::new();
        let poor = RaidTarget {
            raid_level: 0,
            ..target(&events)
        };
        let rich = RaidTarget {
            raid_level: 1_200,
            difficulty: 2.0,
            ..target(&events)
        };
        let row = kind("barbarian");
        assert_eq!(attributes(&stats_for(row, &poor))[4].1, 10.0);
        // 10 + 1200 * 0.025 = 40, times difficulty 2 → 80 (to the last bit).
        let health = attributes(&stats_for(row, &rich))[4].1;
        assert!((health - 80.0).abs() < 1e-9, "{health}");
        // 2.0 + 2.0 * min(1200 / 400, 3) = 8.0, and 1600 levels would not add more.
        assert_eq!(attributes(&stats_for(row, &rich))[2].1, 8.0);
        let richest = RaidTarget {
            raid_level: 9_999,
            difficulty: 2.0,
            ..target(&events)
        };
        assert_eq!(
            attributes(&stats_for(row, &richest))[2].1,
            8.0,
            "the raid level bonus is capped at 3 by `:79`"
        );
    }

    // -- the captain's coin (RaiderMobUtils.java:184-200) -------------------

    #[test]
    fn the_coin_matters_for_the_pirate_captains_and_for_nobody_else() {
        // `:184` — `if (mob instanceof ICaptainPirateEntity)` guards the draw, so
        // the four armour pieces exist for exactly two of the 36 rows.
        for path in ["chiefpirate", "drownedchiefpirate"] {
            assert!(coin_matters(kind(path)), "{path} draws its armour set");
        }
        for path in [
            "barbarian",
            "chiefbarbarian",
            "pirate",
            "archerpirate",
            "drownedpirate",
            "amazon",
            "pharao",
            "shieldmaiden",
        ] {
            assert!(!coin_matters(kind(path)), "{path} draws nothing");
        }
    }

    #[test]
    fn a_captain_wears_five_pieces_whichever_way_the_coin_falls() {
        // The reason `coin_matters` exists: both sides of the coin must be a
        // complete kit, and only the four armour ids differ.
        let captain = kind("chiefpirate");
        let first = equipment::equipment_of(captain, true);
        let second = equipment::equipment_of(captain, false);
        assert_eq!(first.len(), 5);
        assert_eq!(second.len(), 5);
        assert_eq!(first[0].item, equipment::SCIMITAR, "`:183`");
        assert_ne!(first[1].item, second[1].item, "the sets are different files");
    }

    // -- what a reload reads back ------------------------------------------

    #[test]
    fn a_raider_out_of_this_slice_reloads_into_the_same_five_facts() {
        // The spawn writes `Raider::spawned`; a reload reads it back through the
        // codec and decides nothing else. `spawn_time` is 0 because Java stamps it
        // on the first cadence tick (`:302-305`), not at the spawn.
        let saved = Raider::spawned(7, [3, 12, -4], 12, 1.5);
        assert_eq!(reload(&saved), state::Reload::Keep([3, 12, -4]));
        assert_eq!(saved.spawn_time(), 0);
        assert!(!saved.is_stamped());
        let round_tripped =
            state::from_compound(&state::to_compound(&saved).expect("writable")).expect("readable");
        assert_eq!(round_tripped, saved);
        // And the two discards `:257-260` makes.
        assert_eq!(
            reload(&Raider::spawned(0, [0, 0, 0], 12, 1.0)),
            state::Reload::Discard(state::Discard::NoColony)
        );
        assert_eq!(
            reload(&Raider::spawned(7, [0, 0, 0], 0, 1.0)),
            state::Reload::Discard(state::Discard::NoEvent)
        );
    }

    #[test]
    fn the_equipment_refusals_say_which_item_or_which_write() {
        assert_eq!(EquipRefusal::UnknownItem("minecolonies:chiefsword").name(), "unknown_item");
        assert_eq!(EquipRefusal::WriteFailed.name(), "write_failed");
        assert_eq!(
            Refusal::Equipment(EquipRefusal::UnknownItem("minecolonies:pharaoscepter")).name(),
            "equipment"
        );
        assert_eq!(Refusal::Attribute(ATTR_MOB_ATTACK_DAMAGE).name(), "attribute");
    }
}

