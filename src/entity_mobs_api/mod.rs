//! The declarations of the mod's entities, read out of
//! `api/entity/mobs` — **43 files, 2 520 lines, 36 registered types, 5 families**
//! — and out of the five files those declarations lean on.
//!
//! **One sentence.** This module answers "what does each entity *declare*": its
//! kind, its category, its base attributes, its box, its sounds, its loot, and the
//! class of `core/entity/mobs` that carries the declaration in game.
//!
//! ```text
//!   declarations.rs  43 rows: one per .java of the package, with the facts and lines
//!   typedecl.rs      what a *type* states: category, 0.6 x 1.8 box, attribute row,
//!                    15 sound slots, 18 loot tables, 5 experience
//!   RAPPORT.md       why every class has a row, and the three premises of the brief
//!                    that the Java contradicts
//!   MANQUANT.md      what the SDK cannot express, with the measurement
//! ```
//!
//! **The package declares classes, not numbers.** That is the first thing to
//! understand, and it is not what a brief about "hitbox size, sounds, loot" would
//! lead a reader to expect. Measured, one `grep` per question:
//!
//! | what | is it in `api/entity/mobs`? | where it really is |
//! | --- | --- | --- |
//! | the type id, the category, the box | **no** | `apiimp/initializer/EntityInitializer.java:99-361` |
//! | the attribute row | **partly** — the builder is `AbstractEntityMinecoloniesMonster.java:319-328`, the 36 `put`s are `core/MineColonies.java:222-258` | same |
//! | the sounds | **the lookup only** — `AbstractEntityMinecoloniesMonster.java:208-224` reads a map | `api/sounds/ModSoundEvents.java:104-117` fills it |
//! | the loot | **no** | `core/generation/defaults/DefaultEntityLootProvider.java:44-176` |
//! | the family, the swim speed, the textures, the equipment branch | **yes** | the twelve `AbstractEntity…` files |
//!
//! So the answer is split the way the Java is split: [`declarations`] for the
//! class half, [`typedecl`] for the type half. A row of one names the rows of the
//! other by id, never by copying a number.
//!
//! **Three premises of the brief that the Java contradicts** (full argument in
//! `RAPPORT.md`):
//!
//! 1. **"the colony villagers are in there"** — they are not. `api/entity/mobs`
//!    holds raiders only; the citizen is `api/entity/citizen/AbstractEntityCitizen.java`,
//!    registered as `MobCategory.CREATURE` (`EntityInitializer.java:88-95`), with
//!    its own `AbstractEntityCitizen.getDefaultAttributes()`. The `citizen` row the
//!    port already has (`src/citizen.rs`) comes from that file, not this package.
//! 2. **"the hitbox of the entity"** — no raider file states one. All 36 share
//!    `.sized(CITIZEN_WIDTH, CITIZEN_HEIGHT)` = **0.6 × 1.8**
//!    (`EntityInitializer.java:103`, 36 times), the citizen's box, and not the box of
//!    the `minecraft:zombie` the port's `entity_type` file copies. `MANQUANT.md` M-1
//!    has the consequence.
//! 3. **"its declared loot"** — 18 of the 36 types have a loot table and **the 18
//!    camp types have none**: `ls …/loot_tables/entities/*.json` answers 18 files,
//!    every one a raid path. A camp raider drops its equipment through vanilla's own
//!    drop chance and no table of its own.
//!
//! **What this module deliberately does not hold.** No arithmetic: what
//! `initStatsFor` computes is `entity_mobs::stats`, and the 38 constants of
//! `RaiderConstants` are `entity_mobs::constants`, where each one carries its line.
//! No equipment resolution: the six ordered branches are `entity_mobs::equipment`.
//! No spawn: `entity_mobs::spawn`. A row here says *which* of those a class calls
//! and *where it is written*, and a test checks that the two tables agree — the 36
//! ids of `entity_mobs::types::KINDS` are exactly the 36 classes this table names.

pub mod declarations;
pub mod typedecl;

pub use declarations::{
    DECLARATIONS, Declaration, Fact, Group, Kind, PACKAGE, What, FILE_COUNT, TOTAL_LINES,
};
pub use typedecl::{
    BASE_ATTRIBUTES, AttributeRow, LOOT, LOOT_TABLES, LootEntry, LootTable, RAIDER_SHAPE,
    SOUNDS, SoundSlot, TypeShape, EXPERIENCE,
};

#[cfg(test)]
mod tests;
