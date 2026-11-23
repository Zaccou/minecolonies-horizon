//! What an entity *type* declares: its category, its box, its attribute row, its
//! three sound slots and its loot table — the half of the answer that
//! `api/entity/mobs` does **not** hold.
//!
//! **The package in `declarations.rs` declares classes; the numbers are elsewhere.**
//! Measured file by file: no file of `api/entity/mobs` calls `EntityType.Builder`,
//! carries a `sized(...)`, registers a `SoundEvent` or names a loot table. The six
//! things a server reads off a type live in five other files:
//!
//! ```text
//!   category, width/height, tracking   apiimp/initializer/EntityInitializer.java:99-361
//!   the attribute row                  api/entity/mobs/AbstractEntityMinecoloniesMonster.java:319-328
//!                                      and core/MineColonies.java:222-258 (the 36 puts)
//!   the three sound events             api/sounds/ModSoundEvents.java:104-117
//!   the sample banks                   datagen/generated/…/assets/minecolonies/sounds.json
//!   experience                         AbstractEntityMinecoloniesMonster.java:100 / …Raider.java:165
//!   loot                               core/generation/defaults/DefaultEntityLootProvider.java:44-176
//! ```
//!
//! **All 36 types are the same box, and it is not vanilla's.** Every raider
//! `build(...)` call ends in `.sized((float) CITIZEN_WIDTH, (float) CITIZEN_HEIGHT)`
//! — `EntityInitializer.java:103` and the 35 that follow — i.e. **0.6 × 1.8**
//! (`api/util/constant/CitizenConstants.java:92`, `:96`), the citizen's box. A raider
//! is a raider-shaped citizen, shorter than the `minecraft:zombie` an `entity_type`
//! file copies; the vanilla height is not written here (no decompiled sources in
//! this container) and `MANQUANT.md` M-1 records what the copy costs.
//!
//! **The loot half is 18, not 36.** `DefaultEntityLootProvider` writes one table per
//! **raid** type and none for the 18 camp types — `ls …/entities/*.json` answers 18
//! files, every one of them a raid path. A camp raider that dies drops its
//! equipment (vanilla's own drop chances, not the mod's) and nothing else; it still
//! gives 5 experience, because `xpReward` is set in the constructor both halves
//! share.

use crate::entity_ai::{Tuned, TunedF};
use crate::entity_mobs::constants::{BARBARIAN_EXP_DROP, FOLLOW_RANGE};

pub use crate::entity_mobs::types::{TEMPLATE_DROWNED, TEMPLATE_MELEE, TEMPLATE_RANGED};

/// Where the datagen output of the 18 entity loot tables sits, relative to
/// `minecolonies-src/`.
pub const LOOT_TABLE_DIR: &str =
    "src/datagen/generated/minecolonies/data/minecolonies/loot_tables/entities";

/// The path prefix `DefaultEntityLootProvider` builds each table id from,
/// `"entities/" + type.getPath()` (`DefaultEntityLootProvider.java:170`).
pub const LOOT_PATH_PREFIX: &str = "entities/";

/// How many `build(registry, "<path>", …MobCategory.MONSTER…)` calls
/// `EntityInitializer` makes — the 36 raiders, measured with
/// `grep -c 'MobCategory.MONSTER' apiimp/initializer/EntityInitializer.java`.
pub const MONSTER_REGISTRATIONS: Tuned = Tuned::new(
    36,
    "apiimp/initializer/EntityInitializer.java:100",
);

/// How many entity loot tables the provider writes: one per raid type.
pub const LOOT_TABLES: usize = 18;

/// How many camp types have a loot table of their own: none.
pub const CAMP_LOOT_TABLES: usize = 0;

/// The three vanilla types the port copies (`entity_mobs::types::template_for`).
/// Each is a `Monster` in vanilla, so the category survives the copy.
pub const TEMPLATES: [&str; 3] = [TEMPLATE_MELEE, TEMPLATE_RANGED, TEMPLATE_DROWNED];

/// The shape every one of the 36 registered types has. Identical for all of them:
/// there is no per-type size, category, tracking or update interval in the mod.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeShape {
    /// `MobCategory.MONSTER` — the argument of every `build(...)` call.
    pub category: &'static str,
    /// `.sized(width, height)`'s width, in blocks: `CITIZEN_WIDTH`.
    pub width: TunedF,
    /// `.sized(width, height)`'s height, in blocks: `CITIZEN_HEIGHT`.
    pub height: TunedF,
    /// `.setTrackingRange(...)`, in blocks.
    pub tracking_range: Tuned,
    /// `.setUpdateInterval(...)`, in ticks.
    pub update_frequency: Tuned,
    /// The first `build(...)` call, whose line the category comes from.
    pub category_source: &'static str,
    /// The first `.sized(...)` line.
    pub size_source: &'static str,
}

/// The one shape of the 36 raiders.
pub const RAIDER_SHAPE: TypeShape = TypeShape {
    category: "MONSTER",
    width: TunedF::new(0.6, "api/util/constant/CitizenConstants.java:96"),
    height: TunedF::new(1.8, "api/util/constant/CitizenConstants.java:92"),
    tracking_range: Tuned::new(256, "api/util/constant/Constants.java:29"),
    update_frequency: Tuned::new(2, "api/util/constant/Constants.java:30"),
    category_source: "apiimp/initializer/EntityInitializer.java:100",
    size_source: "apiimp/initializer/EntityInitializer.java:103",
};

/// One attribute of the row `getDefaultAttributes` builds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttributeRow {
    /// The attribute id, namespaced.
    pub id: &'static str,
    /// The base value, or `None` when the call adds the attribute without a value
    /// and vanilla's own default of `LivingEntity.createLivingAttributes()` stands.
    pub base: Option<TunedF>,
    /// The attribute's declared minimum, for the one attribute the mod creates.
    pub min: Option<TunedF>,
    /// The attribute's declared maximum, ditto.
    pub max: Option<TunedF>,
    /// `fichier.java:ligne`.
    pub source: &'static str,
}

/// `AbstractEntityMinecoloniesMonster.getDefaultAttributes()`
/// (`AbstractEntityMinecoloniesMonster.java:319-328`), the row every one of the 36
/// types gets from `MineColonies.java:222-258`.
///
/// **Six attributes, and three of them are the mod's decisions.** `movement_speed`
/// is written (0.25) and `follow_range` is doubled (`35 * 2` = 70); `max_health`
/// and `armor` are added *without* a value, so they keep
/// `createLivingAttributes()`'s defaults until `initStatsFor` writes them at spawn.
/// `attack_damage` is re-added with its own default, which is a no-op Java wrote
/// out. The seventh, `mc_mob_damage`, is the mod's own attribute.
pub const BASE_ATTRIBUTES: &[AttributeRow] = &[
    AttributeRow {
        id: "minecraft:max_health",
        base: None,
        min: None,
        max: None,
        source: "api/entity/mobs/AbstractEntityMinecoloniesMonster.java:323",
    },
    AttributeRow {
        id: "minecraft:armor",
        base: None,
        min: None,
        max: None,
        source: "api/entity/mobs/AbstractEntityMinecoloniesMonster.java:324",
    },
    AttributeRow {
        id: "minecraft:movement_speed",
        base: Some(TunedF::new(
            0.25,
            "core/colony/events/raid/RaiderConstants.java:81",
        )),
        min: None,
        max: None,
        source: "api/entity/mobs/AbstractEntityMinecoloniesMonster.java:325",
    },
    AttributeRow {
        id: "minecraft:follow_range",
        base: Some(TunedF::new(
            FOLLOW_RANGE.v() * 2.0,
            "api/entity/mobs/AbstractEntityMinecoloniesMonster.java:326",
        )),
        min: None,
        max: None,
        source: "api/entity/mobs/AbstractEntityMinecoloniesMonster.java:326",
    },
    AttributeRow {
        id: "minecraft:attack_damage",
        base: Some(TunedF::new(
            2.0,
            "api/entity/mobs/AbstractEntityMinecoloniesMonster.java:327",
        )),
        min: None,
        max: None,
        source: "api/entity/mobs/AbstractEntityMinecoloniesMonster.java:327",
    },
    AttributeRow {
        id: "minecolonies:mc_mob_damage",
        base: Some(TunedF::new(
            2.0,
            "api/entity/mobs/RaiderMobUtils.java:45",
        )),
        min: Some(TunedF::new(1.0, "api/entity/mobs/RaiderMobUtils.java:45")),
        max: Some(TunedF::new(20.0, "api/entity/mobs/RaiderMobUtils.java:45")),
        source: "api/entity/mobs/RaiderMobUtils.java:45",
    },
];

/// The row of `minecraft:attack_damage` in [`BASE_ATTRIBUTES`] — a no-op Java wrote,
/// kept because the port must not "clean it up" into a different row.
pub const ATTACK_DAMAGE_DEFAULT: TunedF = TunedF::new(
    2.0,
    "api/entity/mobs/AbstractEntityMinecoloniesMonster.java:327",
);

/// One sound slot of one family: `mob.<family>.<slot>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoundSlot {
    /// The `RaiderType` value the slot is keyed on, `"BARBARIAN"`.
    pub family: &'static str,
    /// Which moment, `"say"`, `"hurt"` or `"death"` — the three
    /// `RaiderSounds.RaiderSoundTypes` (`api/sounds/RaiderSounds.java:17-22`).
    pub slot: &'static str,
    /// The registered event id, `"minecolonies:mob.barbarian.say"`.
    pub event: &'static str,
    /// `fichier.java:ligne` of the loop that registers the three slots.
    pub source: &'static str,
}

/// The five families, in `RaiderType` order.
pub const SOUND_FAMILIES: [&str; 5] = ["AMAZON", "BARBARIAN", "EGYPTIAN", "NORSEMAN", "PIRATE"];

/// The three slots, in the order `RaiderSoundTypes` declares them.
pub const SOUND_SLOTS: [&str; 3] = ["say", "hurt", "death"];

/// The sample banks behind **all fifteen** events — six files, all of them the
/// barbarian's.
///
/// `assets/minecolonies/sounds.json` (datagen) points `mob.amazon.say`,
/// `mob.egyptian.say`, `mob.norseman.say` and `mob.pirate.say` at
/// `minecolonies:mob/barbarian/say`, and the same for `hurt1-4` and `death`.
/// The five names exist, the five banks do not: a port that ships a pirate voice
/// invents content.
pub const SOUND_BANK: [&str; 6] = [
    "minecolonies:mob/barbarian/say",
    "minecolonies:mob/barbarian/hurt1",
    "minecolonies:mob/barbarian/hurt2",
    "minecolonies:mob/barbarian/hurt3",
    "minecolonies:mob/barbarian/hurt4",
    "minecolonies:mob/barbarian/death",
];

/// The `say` bank: one sample.
pub const SOUND_SAY: &[&str] = &["minecolonies:mob/barbarian/say"];
/// The `hurt` bank: four samples.
pub const SOUND_HURT: &[&str] = &[
    "minecolonies:mob/barbarian/hurt1",
    "minecolonies:mob/barbarian/hurt2",
    "minecolonies:mob/barbarian/hurt3",
    "minecolonies:mob/barbarian/hurt4",
];
/// The `death` bank: one sample.
pub const SOUND_DEATH: &[&str] = &["minecolonies:mob/barbarian/death"];

/// The fifteen sound slots: five families × three moments.
pub const SOUNDS: &[SoundSlot] = &[
    SoundSlot { family: "AMAZON", slot: "say", event: "minecolonies:mob.amazon.say", source: "api/sounds/ModSoundEvents.java:106" },
    SoundSlot { family: "AMAZON", slot: "hurt", event: "minecolonies:mob.amazon.hurt", source: "api/sounds/ModSoundEvents.java:104" },
    SoundSlot { family: "AMAZON", slot: "death", event: "minecolonies:mob.amazon.death", source: "api/sounds/ModSoundEvents.java:105" },
    SoundSlot { family: "BARBARIAN", slot: "say", event: "minecolonies:mob.barbarian.say", source: "api/sounds/ModSoundEvents.java:106" },
    SoundSlot { family: "BARBARIAN", slot: "hurt", event: "minecolonies:mob.barbarian.hurt", source: "api/sounds/ModSoundEvents.java:104" },
    SoundSlot { family: "BARBARIAN", slot: "death", event: "minecolonies:mob.barbarian.death", source: "api/sounds/ModSoundEvents.java:105" },
    SoundSlot { family: "EGYPTIAN", slot: "say", event: "minecolonies:mob.egyptian.say", source: "api/sounds/ModSoundEvents.java:106" },
    SoundSlot { family: "EGYPTIAN", slot: "hurt", event: "minecolonies:mob.egyptian.hurt", source: "api/sounds/ModSoundEvents.java:104" },
    SoundSlot { family: "EGYPTIAN", slot: "death", event: "minecolonies:mob.egyptian.death", source: "api/sounds/ModSoundEvents.java:105" },
    SoundSlot { family: "NORSEMAN", slot: "say", event: "minecolonies:mob.norseman.say", source: "api/sounds/ModSoundEvents.java:106" },
    SoundSlot { family: "NORSEMAN", slot: "hurt", event: "minecolonies:mob.norseman.hurt", source: "api/sounds/ModSoundEvents.java:104" },
    SoundSlot { family: "NORSEMAN", slot: "death", event: "minecolonies:mob.norseman.death", source: "api/sounds/ModSoundEvents.java:105" },
    SoundSlot { family: "PIRATE", slot: "say", event: "minecolonies:mob.pirate.say", source: "api/sounds/ModSoundEvents.java:106" },
    SoundSlot { family: "PIRATE", slot: "hurt", event: "minecolonies:mob.pirate.hurt", source: "api/sounds/ModSoundEvents.java:104" },
    SoundSlot { family: "PIRATE", slot: "death", event: "minecolonies:mob.pirate.death", source: "api/sounds/ModSoundEvents.java:105" },
];

/// The `sounds.json` bank behind one slot — the same six files for all fifteen.
pub fn sound_bank(slot: &str) -> &'static [&'static str] {
    match slot {
        "say" => SOUND_SAY,
        "hurt" => SOUND_HURT,
        "death" => SOUND_DEATH,
        _ => &[],
    }
}

/// One entry of a loot pool: an item, an `empty` roll, or a counted drop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LootEntry {
    /// The item id, or `"minecraft:empty"` for the "nothing" entry.
    pub item: &'static str,
    /// The entry's weight in the pool; an entry with no `weight` in the JSON is 1.
    pub weight: u32,
    /// `quality`: the loot luck bonus, `0` when the JSON omits it.
    pub quality: u8,
    /// `set_count`'s uniform range, `(min, max)`.
    pub count: Option<(u32, u32)>,
    /// `looting_enchant`'s uniform range added per looting level, `(min, max)`.
    pub looting: Option<(u32, u32)>,
}

/// A plain item entry, weight as written.
pub(super) const fn item(item: &'static str, weight: u32) -> LootEntry {
    LootEntry {
        item,
        weight,
        quality: 0,
        count: None,
        looting: None,
    }
}

/// An item entry with a `quality`.
pub(super) const fn quality(item: &'static str, weight: u32, quality: u8) -> LootEntry {
    LootEntry {
        item,
        weight,
        quality,
        count: None,
        looting: None,
    }
}

/// A counted entry, like the pharaoh's arrows.
pub(super) const fn counted(
    item: &'static str,
    weight: u32,
    count: (u32, u32),
    looting: (u32, u32),
) -> LootEntry {
    LootEntry {
        item,
        weight,
        quality: 0,
        count: Some(count),
        looting: Some(looting),
    }
}

/// One entity loot table: one pool, `rolls` draws, `entries` weighted choices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LootTable {
    /// The type's registry path, `"norsemenchief"` — the file's stem under
    /// [`LOOT_TABLE_DIR`] and the second half of the table id.
    pub path: &'static str,
    /// `rolls`: how many times the pool is drawn.
    pub rolls: u32,
    /// The `registerLoot(...)` call in `DefaultEntityLootProvider.java`.
    pub source: &'static str,
    /// The pool's entries, in file order.
    pub entries: &'static [LootEntry],
}

impl LootTable {
    /// The table id a drop resolves through, `"minecolonies:entities/<path>"`
    /// (`DefaultEntityLootProvider.java:170`, and the JSON's own
    /// `random_sequence`).
    pub fn id(&self) -> String {
        format!("minecolonies:{}{}", LOOT_PATH_PREFIX, self.path)
    }

    /// The `data/` file the provider writes for it.
    pub fn file(&self) -> String {
        format!("{LOOT_TABLE_DIR}/{}.json", self.path)
    }

    /// The sum of the weights, `empty` included: the denominator of every chance.
    pub fn total_weight(&self) -> u32 {
        self.entries.iter().map(|entry| entry.weight).sum()
    }

    /// How many draws, out of 1 000, give `item` — Java rounds nothing, so neither
    /// does this: `weight * 1 000 / total`, truncated, for a caller that wants a
    /// readable share.
    pub fn per_mille(&self, item: &str) -> Option<u32> {
        let total = self.total_weight();
        if total == 0 {
            return None;
        }
        let weight: u32 = self
            .entries
            .iter()
            .filter(|entry| entry.item == item)
            .map(|entry| entry.weight)
            .sum();
        if weight == 0 {
            return None;
        }
        Some(weight.saturating_mul(1_000) / total)
    }
}

/// The eighteen loot tables, one per **raid** type, in the provider's order.
///
/// Every table is one pool with `rolls = 1` except `norsemenchief`, which asks for
/// two draws (`DefaultEntityLootProvider.java:92`). Every table can roll
/// `minecolonies:ancienttome`: the tome is the one drop all 18 share.
pub const LOOT: &[LootTable] = &[
    LootTable {
        path: "amazon",
        rolls: 1,
        source: "core/generation/defaults/DefaultEntityLootProvider.java:44",
        entries: &[
            item("minecraft:empty", 80),
            item("minecraft:bow", 15),
            item("minecolonies:ancienttome", 5),
        ],
    },
    LootTable {
        path: "amazonspearman",
        rolls: 1,
        source: "core/generation/defaults/DefaultEntityLootProvider.java:49",
        entries: &[
            item("minecraft:empty", 80),
            item("minecolonies:spear", 15),
            item("minecolonies:ancienttome", 5),
        ],
    },
    LootTable {
        path: "amazonchief",
        rolls: 1,
        source: "core/generation/defaults/DefaultEntityLootProvider.java:54",
        entries: &[
            item("minecraft:empty", 80),
            item("minecraft:bow", 80),
            item("minecolonies:ancienttome", 30),
        ],
    },
    LootTable {
        path: "barbarian",
        rolls: 1,
        source: "core/generation/defaults/DefaultEntityLootProvider.java:59",
        entries: &[
            item("minecraft:empty", 80),
            item("minecraft:diamond_axe", 1),
            item("minecraft:golden_axe", 2),
            item("minecraft:iron_axe", 5),
            item("minecraft:stone_axe", 6),
            item("minecolonies:ancienttome", 3),
        ],
    },
    LootTable {
        path: "archerbarbarian",
        rolls: 1,
        source: "core/generation/defaults/DefaultEntityLootProvider.java:67",
        entries: &[
            item("minecraft:empty", 80),
            item("minecraft:bow", 10),
            item("minecolonies:ancienttome", 5),
        ],
    },
    LootTable {
        path: "chiefbarbarian",
        rolls: 1,
        source: "core/generation/defaults/DefaultEntityLootProvider.java:72",
        entries: &[
            item("minecraft:empty", 50),
            quality("minecolonies:chiefsword", 1, 1),
            item("minecraft:diamond_sword", 5),
            item("minecraft:golden_sword", 5),
            item("minecraft:iron_sword", 10),
            item("minecraft:stone_sword", 20),
            item("minecolonies:ancienttome", 30),
        ],
    },
    LootTable {
        path: "shieldmaiden",
        rolls: 1,
        source: "core/generation/defaults/DefaultEntityLootProvider.java:81",
        entries: &[
            item("minecraft:empty", 80),
            item("minecraft:shield", 10),
            item("minecolonies:ancienttome", 5),
        ],
    },
    LootTable {
        path: "norsemenarcher",
        rolls: 1,
        source: "core/generation/defaults/DefaultEntityLootProvider.java:86",
        entries: &[
            item("minecraft:empty", 80),
            item("minecraft:bow", 10),
            item("minecolonies:ancienttome", 5),
        ],
    },
    LootTable {
        path: "norsemenchief",
        rolls: 2,
        source: "core/generation/defaults/DefaultEntityLootProvider.java:91",
        entries: &[
            item("minecraft:empty", 50),
            quality("minecraft:leather", 15, 5),
            quality("minecraft:diamond_axe", 10, 1),
            item("minecolonies:ancienttome", 50),
        ],
    },
    LootTable {
        path: "pirate",
        rolls: 1,
        source: "core/generation/defaults/DefaultEntityLootProvider.java:98",
        entries: &[
            item("minecraft:empty", 80),
            item("minecolonies:iron_scimitar", 6),
            item("minecolonies:ancienttome", 4),
        ],
    },
    LootTable {
        path: "archerpirate",
        rolls: 1,
        source: "core/generation/defaults/DefaultEntityLootProvider.java:103",
        entries: &[
            item("minecraft:empty", 80),
            item("minecraft:bow", 10),
            item("minecolonies:ancienttome", 5),
        ],
    },
    LootTable {
        path: "chiefpirate",
        rolls: 1,
        source: "core/generation/defaults/DefaultEntityLootProvider.java:108",
        entries: &[
            item("minecraft:empty", 50),
            quality("minecolonies:pirate_hat", 5, 1),
            quality("minecolonies:pirate_leggins", 5, 1),
            quality("minecolonies:pirate_boots", 5, 1),
            quality("minecolonies:pirate_top", 5, 1),
            quality("minecolonies:pirate_cap", 5, 1),
            quality("minecolonies:pirate_legs", 5, 1),
            quality("minecolonies:pirate_shoes", 5, 1),
            quality("minecolonies:pirate_chest", 5, 1),
            quality("minecolonies:iron_scimitar", 25, 1),
            item("minecolonies:ancienttome", 30),
        ],
    },
    LootTable {
        path: "mummy",
        rolls: 1,
        source: "core/generation/defaults/DefaultEntityLootProvider.java:121",
        entries: &[
            item("minecraft:empty", 80),
            item("minecolonies:ancienttome", 15),
        ],
    },
    LootTable {
        path: "archermummy",
        rolls: 1,
        source: "core/generation/defaults/DefaultEntityLootProvider.java:125",
        entries: &[
            item("minecraft:empty", 80),
            item("minecraft:bow", 10),
            item("minecolonies:ancienttome", 5),
        ],
    },
    LootTable {
        path: "pharao",
        rolls: 1,
        source: "core/generation/defaults/DefaultEntityLootProvider.java:130",
        entries: &[
            item("minecraft:empty", 50),
            quality("minecolonies:pharaoscepter", 3, 1),
            counted("minecraft:arrow", 20, (1, 16), (1, 32)),
            counted("minecolonies:firearrow", 10, (1, 16), (1, 32)),
            item("minecolonies:ancienttome", 30),
        ],
    },
    LootTable {
        path: "drownedpirate",
        rolls: 1,
        source: "core/generation/defaults/DefaultEntityLootProvider.java:141",
        entries: &[
            item("minecraft:empty", 80),
            item("minecolonies:iron_scimitar", 6),
            item("minecolonies:ancienttome", 4),
        ],
    },
    LootTable {
        path: "drownedarcherpirate",
        rolls: 1,
        source: "core/generation/defaults/DefaultEntityLootProvider.java:146",
        entries: &[
            item("minecraft:empty", 80),
            item("minecraft:bow", 10),
            item("minecolonies:ancienttome", 5),
        ],
    },
    LootTable {
        path: "drownedchiefpirate",
        rolls: 1,
        source: "core/generation/defaults/DefaultEntityLootProvider.java:151",
        entries: &[
            item("minecraft:empty", 50),
            quality("minecolonies:pirate_hat", 5, 1),
            quality("minecolonies:pirate_leggins", 5, 1),
            quality("minecolonies:pirate_boots", 5, 1),
            quality("minecolonies:pirate_top", 5, 1),
            quality("minecolonies:pirate_cap", 5, 1),
            quality("minecolonies:pirate_legs", 5, 1),
            quality("minecolonies:pirate_shoes", 5, 1),
            quality("minecolonies:pirate_chest", 5, 1),
            quality("minecolonies:iron_scimitar", 25, 1),
            item("minecolonies:ancienttome", 30),
        ],
    },
];

/// The loot table of a raid path, `None` for a camp path and for a path with no
/// table.
pub fn loot_for(path: &str) -> Option<&'static LootTable> {
    LOOT.iter().find(|table| table.path == path)
}

/// The experience a raider gives, from the constructor both halves share (5).
pub const EXPERIENCE: Tuned = BARBARIAN_EXP_DROP;

/// The experience a raider gives, restated with the two constructor lines that
/// write it — a `Tuned` cannot carry two sources, so this is the pair a report
/// needs.
pub const EXPERIENCE_SOURCES: [&str; 2] = [
    "api/entity/mobs/AbstractEntityMinecoloniesMonster.java:100",
    "api/entity/mobs/AbstractEntityMinecoloniesRaider.java:165",
];
