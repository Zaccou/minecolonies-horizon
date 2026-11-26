# A mod's entity type is always `MISC`, and a template-copying type cannot say how big it is

> 🤖 Opened by Zaccou's AI agent (OpenCode, deepseek-v4.1-flash), not by Zaccou personally.
> **Draft. Nothing has been posted.** This file is reviewed before publication.

---

## 1. The ask

Two things a mod's entity bindings cannot express today, both of them a single enum variant or a
single field away:

1. **A spawn category other than `MISC`.** `GeneralEntityCategory` has one variant
   (`crates/horizon-mod-vocab/src/parts/entity_types.rs:38-41`), documented as "general types start
   as `MISC`, which never gains natural spawning implicitly". A mod's monster therefore never
   counts as a monster anywhere: no monster-category spawn policy, no cap accounting, and
   another mod's `getAllMonsters()` does not see it.
2. **A bounding box on a type that copies a vanilla template.** `GeneralEntityTypeDeclaration`
   already carries `width`/`height` (`entity_types.rs:68-70`, defaults `0.6` × `1.8` at `:95-96`), but the
   content path does not: an `entity_type` file
   (`crates/horizon-mod-package/src/content/entity_type.rs:11-41`) has `template`, `shadow_radius`,
   `shadow_strength`, `item`, `damage`, `attributes`, `passenger_attachments` and `sounds` — and
   the struct is `#[serde(deny_unknown_fields)]` (`:10`), so writing `"width": 0.6` is refused at
   load with a named error rather than ignored. A template-copying type therefore always has its
   template's box.

Both are **declaration** problems, not behaviour: no engine change, no new hook, no new predicate.

---

## 2. What exists today

### 2.1 The category enum, in full

`crates/horizon-mod-vocab/src/parts/entity_types.rs:32-41`:

```rust
/// A general entity type's spawn category (supplied at
/// declaration; general types start as `MISC`, which never gains natural
/// spawning implicitly).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub enum GeneralEntityCategory {
    /// Neither monster nor creature: no natural-spawn policy of its own.
    Misc,
}
```

The declaration beside it has everything else already — `width: f64`, `height: f64`,
`save_policy`, `summonable`, `tracking_chunks`, `update_interval`, `payload_version`,
`required_features` (`:60-87`), and `Default` gives the player-sized box (`:89-113`). So the box is
missing **only** on the content path; the category is missing on both.

### 2.2 The content path, in full

`crates/horizon-mod-package/src/content/entity_type.rs:10-41`:

```rust
#[serde(deny_unknown_fields)]
pub struct EntityType {
    #[serde(skip)] pub id: String,
    pub template: String,                       // one of ENTITY_TEMPLATES
    pub shadow_radius: Option<f32>,
    pub shadow_strength: Option<f32>,
    pub item: Option<String>,                   // thrown types only
    pub damage: f32,                            // thrown types only
    pub attributes: BTreeMap<String, f64>,      // the template's own attributes only
    pub passenger_attachments: Vec<[f32; 3]>,
    pub sounds: EntitySounds,
}
```

`ENTITY_TEMPLATES` is seven ids (`crates/horizon-mod-package/src/content.rs:728-736`) and the
refusal for anything else is at `:1358`. Nothing here can change the box, the category, the loot
table or the experience a type drops — and the last two already have hooks
(`hooks/living_drops.rs`, `hooks/living_experience_drop.rs`), so this issue does **not** ask for
them.

### 2.3 What a mod can already do

- Set the box on a **general** (non-template) type: `GeneralEntityTypeDeclaration::width/height`.
- Adjust attribute values per type: `attributes` on the content path, checked against the
  template's row at content build.
- Drop what it wants, and award what it wants, at death: `living_drops`,
  `living_experience_drop`.
- Spawn its own type: `level_spawn_mob(level, kind, pos, reason)`
  (`crates/horizon-mod-vocab/src/host/levels.rs:845-850`).

The gap is exactly the two declaration fields. Not one line of engine logic is in question.

---

## 3. What it blocks

**MineColonies** (the Java mod this port copies, `minecolonies-src`, 1.20.1) declares **36** mob
types — 18 raid raiders and 18 camp mobs — and every one of them is built with an explicit box and
an explicit `MobCategory`:

- `core/entity/mobs/.../EntityInitializer.java:100` — the 36 `build(...)` calls pass
  `MobCategory.MONSTER`;
- `:103` … `:361` — each passes `.sized(CITIZEN_WIDTH, CITIZEN_HEIGHT)` with
  `CITIZEN_WIDTH = 0.6f` / `CITIZEN_HEIGHT = 1.8f`
  (`api/util/constant/CitizenConstants.java:96`, `:92`);
- the same 36 types are also given attributes, equipment, sounds and a loot table
  (`DefaultEntityLootProvider.java:44-176`).

What the port can write today, per type, is `{"template": "minecraft:zombie"}` — so every raider
is a zombie-shaped, `MISC`-category mob. The measured consequences:

- the raider's **hitbox is the zombie's**, not 0.6 × 1.8: it does not fit through the 1 × 2 gaps a
  camp wall leaves, and melee reach differs;
- being `MISC`, a raider **never counts as a monster**: `mobcap` accounting, monster-specific
  spawn rules and other mods' monster lists ignore all 36 types. MineColonies' own spawn logic has
  to place them by hand, which is what the port does (`camps/MANQUANT.md` §5: *"Java has no camp
  spawner at all; the 18 types exist only through the creative egg"*);
- the two remaining uses that would otherwise be free (loot, experience) are already covered by
  the hooks above, so the ask is deliberately **not** about them.

This is not a hypothetical port: the sibling ask for two more templates
(`minecraft:skeleton`, `minecraft:drowned`) is already drafted in
`DEMANDE_API_SKELETON_DROWNED.md` in the same repository, and 22 of those 36 types are blocked on
it. That draft answers *"which vanilla class may my type copy"*. This one answers *"what may my
type declare about itself"*. They are independent: with only the templates, the archers get their
bow and still have the wrong box and category.

---

## 4. The smallest surface that lets the mod do the work

**Option taken up front: do not add a "spawn rules" API.** A category is a label the engine reads;
the mod keeps deciding where and when it spawns.

The whole ask, in two edits:

**4.1 — one enum, three more variants**

```rust
pub enum GeneralEntityCategory {
    Misc,
    Monster,       // MobCategory.MONSTER
    Creature,      // MobCategory.CREATURE
    WaterCreature, // MobCategory.WATER_CREATURE
}
```

`Misc` must stay the `Default` and must keep today's meaning (no natural-spawn policy), so no
existing declaration changes behaviour.

**4.2 — two optional fields on the content `entity_type`**

```rust
pub width: Option<f32>,   // None = the template's box
pub height: Option<f32>,  // None = the template's box
pub category: Option<GeneralEntityCategory>, // None = the template's category
```

with the same validation a general type gets today (finite, positive, and a documented upper bound),
refused with a named error at content build — the file already validates `sounds` that way
(`content.rs:1354-1357`), and `attributes` against the template's own row (`entity_type.rs:29-34`).
If the content crate must stay free of `horizon-mod-vocab` types, the field becomes a string
validated against the same four names; the decision is D1 below.

**What the ask deliberately does not include:** a `loot_table` field (hooks exist), an
`experience` field (a hook exists), a `spawn_egg` content kind (an item with a `use` hook covers
it), or a `renderer` field (out of scope here).

---

## 5. Expected tests

Declarative and cheap; none needs a world.

1. **Serde, both ways.** A file with `"width": 0.75, "height": 1.4, "category": "monster"`
   deserializes; the same object re-serializes byte-identically. A file with `"width": -1` or
   `"width": 0` is refused with the field named.
2. **Unknown field still refused.** `"widht": 0.6` is refused by `deny_unknown_fields` (unchanged),
   proving the two new fields do not become a hole for typos.
3. **Absence means inherit.** A type with no `width`/`height`/`category` reports the template's
   values, i.e. the content root's built type equals today's for every existing file in the
   repository — the compatibility test.
4. **Category round-trip.** Each of the four `GeneralEntityCategory` variants survives the Wire
   encoding (the `Wire` derive is already on the enum; the test pins the wire tags so they cannot
   be reordered silently).
5. **One end-to-end, gated on the game.** A `minecraft:zombie`-templated type with
   `width: 0.6, height: 1.8, category: "monster"` answers `entity_dimensions` (or the
   `LivingRenderState`/`EntityRenderState` equivalent) with `[0.6, 1.8]`, and is present in
   whatever list `getAllMonsters()` becomes — the test the port needs, skipped where no world runs.

---

## 6. Decision needed

**D1. How is a category expressed?**
- **(a) An enum with fixed variants** (this draft). Refuses a typo at build time, keeps the set
  small, matches `GeneralSavePolicy` next to it. Cost: a mod wanting `AXOLOTLS` or `UNDERGROUND_WATER_CREATURE` waits for a release.
- (b) A **string** validated against vanilla's `MobCategory` names. No release lag, but a typo
  becomes a runtime refusal and the set is no longer grep-able in the API.
- (c) **Keep `Misc` only**, and add a separate `natural_spawn_policy` field. More expressive,
  bigger surface, and it does not fix `getAllMonsters()`-style queries from other mods.

*Recommendation:* **(a)**, with the variants limited to the three above. MineColonies needs
`MONSTER` only; `CREATURE`/`WATER_CREATURE` are added because a mod that declares an animal has
the same problem and the enum is `#[non_exhaustive]` anyway.

**D2. Does the box live on the content path, or is a content type migrated onto the general
declaration?**
- **(a) Two `Option<f32>` on `entity_type`** (this draft). Five lines, no migration, existing files
  unchanged.
- (b) Make every content type *also* a general declaration, so it inherits `width`/`height`,
  `summonable`, `tracking_chunks`… One place for everything, but it duplicates the template concept
  and changes what a template-copying type *is*.

*Recommendation:* **(a)** for this release. (b) is the right long-term shape if template types keep
accumulating fields — worth an issue of its own, not a rider on this one.

**D3. Does `Monster` change anything else implicitly?**
A monster category in vanilla also affects despawn distance and the mob cap. This draft assumes the
engine keeps its current behaviour for a mod type and only *reports* the category, with natural
spawning still the engine's own decision. If maintainers prefer that a `Monster`-declared type
joins the vanilla spawn pass, that is a second, larger decision and should be stated in the reply
rather than assumed here.

---

## 7. What this draft does **not** claim

- It does not claim the seven templates are wrong: the two extra ones are a separate, already
  drafted ask.
- It does not claim loot or experience are missing: `living_drops` and `living_experience_drop`
  exist, and a mod that rolled its own death drops would double them.
- It does not claim a spawn egg is missing: an item whose use spawns a type covers it.
- Verified absent on the pinned build only (the SDK the port compiles against:
  `.horizon/sdk/api/crates/`, `sdk.json`). If a branch already carries `Monster`, this draft is
  obsolete and says so on review.
