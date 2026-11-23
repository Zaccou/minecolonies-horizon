# A mob's hand and a mob's loot: both asks withdrawn — the API already has them

> Filed by Simon's AI agent (OpenCode, deepseek-v4.1-flash), not by Simon personally.

**Status: withdrawal, not a request.** This document was meant to file two API gaps for a
MineColonies raider port. Measured against the API the mod compiles against, **both operations
already exist**, under names the brief did not guess, and one of them would be a *bug* to add.
What follows is the proof, the two exact signatures, and what replaces the request in each case —
which is a change in the port's own test double, not in Horizon.

The brief that produced this document pointed at `RAPPORT_RAIDER_E2E.md` §"M-11 et M-12". That
report says the opposite of what the brief assumed, in the titles of the two subsections it was
read for:

- `RAPPORT_RAIDER_E2E.md:72` — "L'écriture de l'arme — M-11 (faux hôte), **pas un manque du port**";
- `RAPPORT_RAIDER_E2E.md:90` — "Le tirage du butin — M-19 (faux hôte), **et le port n'a pas à le
  faire**".

Both are described there as gaps of `FakeHost`, the port's own test double (`src/harness/host.rs`,
379 lines), not of the engine. This document checks that claim instead of taking it, and then says
what a maintainer should do with it: nothing.

---

## 0. The short version

| Step of the chain | What was going to be asked for | What actually exists | Verdict |
|---|---|---|---|
| write the weapon into the mob's hand (`RaiderMobUtils.java:159`) | a host method that sets a mob's equipment | `UnspawnedMobEdits::set_equipment` (`entity/unspawned_mob.rs:56-61`) for a mob not in the level, `LivingBackendMut::living_set_equipment` (`host/living.rs:533-543`) for one in it, `ItemsHost::item_key` (`host/items.rs:22`) to resolve the id, `ItemStack::of` (`item/item_stack.rs:165`) to build the stack | **withdrawn** — the port already calls two of these, at `src/entity_mobs/spawn.rs:536` and `:553` |
| roll a loot table (`DefaultEntityLootProvider.java:59-65`) | a host method that rolls a table | the engine already rolls it, deriving the same table id Java derives (`crates/horizon-client/src/mobs/drops.rs:723-731` vs `DefaultEntityLootProvider.java:172-173`); and `LevelsBackendMut::level_roll_loot` (`host/levels.rs:1124-1132`) exists for the case where a mod wants the stacks in hand | **withdrawn** — and a mod that rolls its own death loot would double it, which the report says at `:90-99` |
| (named third by the brief) a draw inside a read-only hook | a writable host, or a random source | `LegacyRandom` and the `RandomSource` trait are exported to mods (`exports/horizon_core.rs:1-4`), host-free | **closed** — no ask; §4 |

Nothing in this document asks for a change. §5 names, for completeness, the one predicate on this
chain that measurement says is not directly expressible today; it is not part of the two steps, and
it is not filed here.

---

## 1. What exists today

### 1.1 The two greps, run as asked

The first one returns **85** files, so here is both the count and the subset that could plausibly be
mistaken for what the two steps need:

```
$ ls crates/horizon-mod-vocab/src/hooks/ | grep -iE "loot|item|equip|hand|drop" | wc -l
85
$ ls crates/horizon-mod-vocab/src/hooks/ | grep -iE "loot|item|equip|hand|drop" | grep -E "equip|loot|drops\.rs"
block_drops.rs                    loot_condition.rs
can_equip.rs                      loot_drops.rs
container_loot_filled.rs          loot_function.rs
enchanted_block_loot.rs           loot_table_load.rs
enchanted_entity_loot.rs          on_equip.rs
living_drops.rs                   player_swap_with_equipment_slot.rs
living_equipment_change.rs        should_cause_reequip_animation.rs
living_equipment_listened.rs      vault_loot.rs
```

The second one returns **127** hits; filtered to the five names this document is about, verbatim:

```
$ grep -n "fn " crates/horizon-mod-vocab/src/host/*.rs | grep -iE "loot|equip|item" \
    | grep -E "living_set|living_equipment\(|living_hand_item|item_key\(|level_roll_loot|unspawned_mob_equipment"
crates/horizon-mod-vocab/src/host/items.rs:22:    fn item_key(&self, id: &Identifier) -> Option<ItemKey>;
crates/horizon-mod-vocab/src/host/levels.rs:1124:    fn level_roll_loot(
crates/horizon-mod-vocab/src/host/living.rs:195:    fn living_equipment(&self, living: LivingRef, slot: EquipmentSlot) -> Option<ItemStack>;
crates/horizon-mod-vocab/src/host/living.rs:199:    fn living_hand_item(&self, living: LivingRef, hand: Hand) -> Option<ItemStack>;
crates/horizon-mod-vocab/src/host/living.rs:533:    fn living_set_equipment(
crates/horizon-mod-vocab/src/host/living.rs:545:    fn living_set_hand_item(
crates/horizon-mod-vocab/src/host/mobs.rs:174:    fn unspawned_mob_equipment(
```

The two writes are `living.rs:533` and `:545`. That is the entire answer to gap 1, and no hook is
needed to reach them.

### 1.2 The hooks in the first list are not substitutes, and the difference is written down

It would be easy to read `can_equip.rs`, `on_equip.rs` or `living_equipment_change.rs` as "the API
can equip a mob", so here is what each one actually is, quoted:

- `can_equip` (`hooks/can_equip.rs:47`) — NeoForge's `IItemExtension.canEquip`, a **permission**:
  *"decides whether the stack fits the slot, **not what the slot holds**, whether the entity may
  wear one at all (`canUseSlot`) or the dispenser's own rules for the entity"* (`:19-21`). Saying
  yes to a slot writes nothing into it.
- `on_equip` (`hooks/on_equip.rs:16`) and `living_equipment_change`
  (`hooks/living_equipment_change.rs:32`) — notifications after a write that already happened.
- `living_drops` (`hooks/living_drops.rs:35`) and `loot_drops` (`hooks/loot_drops.rs:38`) — they edit
  a **list of stacks that has already been collected**: *"the items `LivingEntity.dropAllDeathLoot`
  collected (NeoForge's `LivingDropsEvent`)"* (`living_drops.rs:9-11`). They are handed the result
  of the roll, not the roll.

So the honest reading of the first grep is: the API has many **listeners** for equipment and loot,
and exactly one **writer** for each — the two host methods of §1.1. Which is the shape this repo
wants anyway (see §2.6).

### 1.3 What the mod compiles against confirms it

These are not claims about a development tree. The pinned SDK the port builds against
(`Cargo.toml`: `sdk = "4dc6455d4a6773224792eb1f121a9b939dff3170"`) carries the same signatures:

```
.horizon/sdk/api/crates/horizon-mod-vocab/src/host/items.rs:22     fn item_key(...)
.horizon/sdk/api/crates/horizon-mod-vocab/src/host/living.rs:533   fn living_set_equipment(...)
.horizon/sdk/api/crates/horizon-mod-vocab/src/host/living.rs:545   fn living_set_hand_item(...)
.horizon/sdk/api/crates/horizon-mod-vocab/src/entity/unspawned_mob.rs:52, :56
.horizon/sdk/api/crates/horizon-mod-vocab/src/host/levels.rs:1129  fn level_roll_loot(...)
```

The three trees agree line for line on `items.rs:22`, `living.rs:195/533/545` and
`unspawned_mob.rs:52/56` — `arismoko/horizon` at `3540b64b6e`, `horizon-rust/horizon` at
`90e97a1fc2`, and the pinned SDK. One name drifts: `level_roll_loot` is at `levels.rs:1129` in the
upstream checkout and in the SDK, and at `levels.rs:1124` in the fork, five lines earlier from an
unrelated block above it. Same method, same signature; cite whichever tree you are reading.

---

## 2. Gap 1 — "write the weapon into the mob's hand" (`RaiderMobUtils.java:159`)

### 2.1 What Java does

`api/entity/mobs/RaiderMobUtils.java:155-202`, one branch per marker interface:

```java
157:        if (mob instanceof IMeleeBarbarianEntity || mob instanceof IMeleeNorsemenEntity || mob instanceof INorsemenChiefEntity)
158:        {
159:            mob.setItemSlot(EquipmentSlot.MAINHAND, new ItemStack(Items.STONE_AXE));
160:        }
161:        else if (mob instanceof IPharaoEntity)
...
165:        else if (mob instanceof IArcherMobEntity)
167:            mob.setItemSlot(EquipmentSlot.MAINHAND, new ItemStack(Items.BOW));
...
186:                if (new Random().nextBoolean())
187:                {
188:                    mob.setItemSlot(EquipmentSlot.HEAD, new ItemStack(ModItems.pirateHelmet_1));
```

It is called twice per raider: from the constructor
(`api/entity/mobs/AbstractEntityMinecoloniesRaider.java:167`) and from `finalizeSpawn`
(`:376`, inside the override that starts at `:369`).

### 2.2 What the port already does with it

The port has the decision split from the write, and **both writes are in the source**:

| Port line | What it is | Which host method it calls |
|---|---|---|
| `src/entity_mobs/spawn.rs:507-521` | `resolve` — turns `equipment_of`'s ids into `ItemStack`s | `Host::item_key` (`host/items.rs:22`), `ItemStack::of` (`item/item_stack.rs:165`) |
| `src/entity_mobs/spawn.rs:526-540` | `equip_unspawned` — a mob the game made, not in a level yet | `UnspawnedMobEdits::set_equipment` (`:536`) |
| `src/entity_mobs/spawn.rs:545-559` | `equip_living` — a raider already in the level, which is the raid path | `LivingRef::set_equipment` (`:553`) |
| `src/entity_mobs/spawn.rs:591-610` | `finalize` — the `finalize_spawn` listener, i.e. Java's `:376` | `equip_unspawned` via `event.edits` |

So the instruction `RaiderMobUtils.java:159` **is ported and its two host calls are there**. What the
port cannot do is *observe* the write in a unit test, because its own `FakeHost`
(`src/harness/host.rs`) implements neither `ItemsHost` nor `LivingHost`: its `impl` list has
`KeysHost`, `BlockEntitiesHost`, `EntitiesHost`, `MobsHost`, `ServicesServerHost`, `Commands`,
`Players`, `Levels`, `LevelsBackend`, `MobsBackend`, `PlayersBackend`,
`PlayersClientBackend`, `BlockEntitiesBackendMut`, `EntitiesBackendMut`, `MobsBackendMut`,
`PlayersBackendMut`, `LevelsBackendMut`, `Host`, `ServerHost`, `Backend`, `BackendMut`, `LevelHost`
(`:120-368`) — and not the three that would answer. That is M-11, and it is a file of ours.

### 2.3 The exact method that closes the step, and what it returns

**On a mob the game is finalizing** — the payload already carries a scoped editor, so nothing is
missing:

`entity/unspawned_mob.rs:52-61`:

```rust
pub trait UnspawnedMobEdits {
    /// Puts `item` in `slot` (`Mob.setItemSlot`): an API-owned stack; `None` empties the slot.
    /// Invalid item keys, counts, damage or components are refused with `Invalid`, without
    /// changing the slot. The stack's attribute modifiers apply to the mob at once.
    fn set_equipment(
        &self,
        mob: crate::UnspawnedMobRef,
        slot: EquipmentSlot,
        item: Option<ItemStack>,
    ) -> Result<(), UnspawnedMobError>;
```

handed out by `finalize_spawn` (`hooks/finalize_spawn.rs:26-38`, `edits: &dyn UnspawnedMobEdits` at
`:35`, `host = "read"` at `:22`), whose doc names this exact use: *"change it through `edits`
(`edits.set_equipment(mob, slot, item)`, `edits.set_attribute_base(mob, id, base)`, tags and the
custom name)"* (`:4`).

**On a mob already in the level** — `host/living.rs:533-543`:

```rust
fn living_set_equipment(
    &mut self,
    living: LivingRef,
    slot: EquipmentSlot,
    stack: Option<ItemStack>,
) -> Result<bool, StackWriteError>;
```

`Puts stack in slot (LivingEntity.setItemSlot) … Players, guests, mobs, armor stands and the dragon
store all eight slots … This is a direct write: it takes effect and is final immediately` (`:523-531`).
Its twin for a hand alone is `living_set_hand_item` (`:545-553`). Both give the value back:
`Ok(true)` written, `Ok(false)` unsupported or stale, `Err(_)` refused by the write boundary.

The read side exists too, which is what a test needs to check the write: `living_equipment`
(`:195`), `living_hand_item` (`:199`), `living_weapon_item` (`:204`), and for a mob not yet in the
level `unspawned_mob_equipment(host, mob, slot) -> Result<Option<ItemStack>, UnspawnedMobError>`
(`host/mobs.rs:171-178`).

### 2.4 Verdict: withdrawn

`RaiderMobUtils.java:159` is `LivingEntity.setItemSlot`, and `setItemSlot` is
`LivingBackendMut::living_set_equipment` — a name-for-name match, present in the pinned SDK, with
the exact signature the Java call needs (slot + stack, `Option` for the empty case). The
`finalize_spawn` variant covers the pre-level mob Java also writes. **There is nothing to ask for,
and asking for a third writer would give the API two ways to say one thing.**

### 2.5 What is actually missing, for the record, and it is ours

`src/harness/host.rs` does not implement `ItemsHost`, `LivingHost` or `LivingBackendMut`, so the
port's own integration test stops where the report says it stops
(`src/entity_mobs/e2e.rs:38-46`, `:494-497`). Expected signatures for whoever owns that file, from
the two traits: `fn item_key(&self, id: &Identifier) -> Option<ItemKey>` and
`fn living_set_equipment(&mut self, living: LivingRef, slot: EquipmentSlot, stack: Option<ItemStack>) -> Result<bool, StackWriteError>`,
plus `EntitiesHost::living` to get the `LivingRef`. That is a change to a file in this repository,
not in Horizon, and it closes the step without touching the engine.

### 2.6 The smallest surface, had it been missing — and why the existing one is already it

The brief asked for "the smallest surface that suffices, the repo's model: the mod computes, the
engine consumes, no callback per step". The existing surface *is* that model, exactly:

- the mod computes **which** item goes in **which** slot (`equipment::equipment_of`), from its own
  table;
- the engine is given **one aimed write** and answers a `Result` — no per-step callback, no
  hook, no observer;
- and the stack is built by the mod (`ItemStack::of`), so the engine resolves nothing on its own.

A different design would be worse: a `finalize_spawn`-only API would not serve the raid path (Java
does not run `finalizeSpawn` there, `RaiderMobUtils.java:108-134` ends in
`CompatibilityUtils.addEntity`), and a callback per equipment change would be a listener, which the
API already has twice (`on_equip`, `living_equipment_change`) and which cannot write.

---

## 3. Gap 2 — "roll a loot table"

### 3.1 What Java does

`core/generation/defaults/DefaultEntityLootProvider.java`. The table is attached to the entity type
by a derivation, `:165-176`:

```java
172:        final ResourceLocation lootName = new ResourceLocation(entityId.getNamespace(), "entities/" + entityId.getPath());
173:
174:        final LootPool.Builder pool = LootPool.lootPool()
175:                .setRolls(ConstantValue.exactly(1));
```

and the raider's own entries are `:59-65` (barbarian: empty 80, diamond axe 1, golden axe 2, iron
axe 5, stone axe 6, ancient tome 3 — weights, 97 in total). The roll itself is
`LivingEntity.dropAllDeathLoot`, engine code in Java too.

### 3.2 Horizon already derives the same id, from the same string, and says so

`crates/horizon-client/src/mobs/drops.rs:723-731`:

```rust
pub fn death_loot_table(m: &Mob, mob_drops: bool) -> Option<String> {
    // Mob.getLootTable: the mob's own `DeathLootTable`, else its type's
    // (`EntityType.getDefaultLootTable`: `entities/` before the type's path,
    // in its namespace, so a content mod's type rolls its own table).
    (mob_drops && (is_monster(m.species()) || !m.is_baby())).then(|| {
        m.extra.death_loot_table.clone().unwrap_or_else(|| {
            let id = m.kind.id.as_str();
            let (namespace, path) = id.split_once(':').unwrap_or(("minecraft", id));
            format!("{namespace}:entities/{path}")
        })
    })
}
```

`"{namespace}:entities/{path}"` against Java's `new ResourceLocation(namespace, "entities/" + path)`
— the same formula, and the comment states the case this port is in: *"so a content mod's type rolls
its own table"*. The port ships those tables as plain package files —
`data/minecolonies/loot_table/entities/` holds **18** of them, `barbarian.json` included — which
`horizon-mod-package` admits as ordinary data (`crates/horizon-mod-package/src/content.rs:3524`
pins that `data/<ns>/loot_table/…` passes its path check).

### 3.3 The primitive exists anyway, for the other use

`host/levels.rs:1124-1132`:

```rust
fn level_roll_loot(
    &mut self,
    level: LevelRef,
    table: &str,
    origin: [f64; 3],
    tool: Option<&ItemStack>,
    entity: Option<EntityRef>,
) -> Result<Option<Vec<ItemStack>>, StackWriteError>;
```

Its doc (`:1114-1122`) is explicit about the difference from the death path: *"One roll of the loot
table `table` (`mymod:sifting/gravel`, the world's data packs merged), **handed back instead of
dropped** … Mods' loot kinds see `origin` and this level; no `loot_drops` event, since nothing
drops."* So a mod that wants the stacks without dropping them has a primitive; a mod that wants a
mob's death loot has the engine.

### 3.4 Verdict: withdrawn — and it would be a defect, not a feature

`RAPPORT_RAIDER_E2E.md:90-99` says it in one line: *"Le tirage appartient au moteur, pas au mod …
Un mod qui roulerait la table lui-même doublerait le butin."* The engine rolls the table at death
because the mob is a `Mob` whose kind names the table (§3.2). A mod that also rolled it inside
`living_drops`/`loot_drops` — the only places it is handed the list — would add a second copy of
every drop, because those hooks fire **after** the roll (`living_drops.rs:9-11`). An API that made
that easier would make the bug easier.

So the request is withdrawn on two counts: the operation exists (`level_roll_loot`), and the
operation is not wanted on the death path.

### 3.5 What is actually missing, for the record, and it is ours

`src/harness/host.rs` implements `LevelsBackendMut` at `:307-349` with `level_spawn_mob` only, so
the port's test replays the engine's 11-band loop by hand (`src/entity_mobs/e2e.rs:47-57`,
`MANQUANT.md` §12.2). The signature to add there is copied from `host/levels.rs:1124-1132`, with
fixed answers for the six bands of `entities/barbarian.json`. Again: our file, our change, no
upstream ask.

---

## 4. The third name the brief used — M-12, "a read-only hook cannot draw"

Disposed of in the same measurement, because the brief attached it to this chain.

`MANQUANT.md` §M-12 (`:371-386`) is not about loot: it is about the pirate captain's coin,
`RaiderMobUtils.java:186` `if (new Random().nextBoolean())`, which `finalize_spawn` cannot draw
because its host is the read-only one (`hooks/finalize_spawn.rs:22`, `host = "read"`) and
`LevelRef::with_random` wants `&mut dyn ServerHost` (`world/types.rs:338-360`). The port therefore
falls back to a constant (`src/entity_mobs/spawn.rs:496-500`, `FALLBACK_PIRATE_ARMOUR`).

**That too needs no API.** A Java-compatible generator is exported to mods, host-free:

- `exports/horizon_core.rs:1` — `pub use horizon_core::random::LegacyRandom;`, and `:3` also exports
  the `RandomSource` trait that carries `next_boolean`;
- `crates/horizon-core/src/random.rs:152` — `pub fn new(seed: i64) -> Self`;
- `:234-236` — `fn next_boolean(&mut self) -> bool { self.bits(1) != 0 }`, Java's own rule.

A `finalize_spawn` listener can therefore build its own generator from a seed derived from data it
already has (`kind`, `pos`), which is what a replayed-tick listener must do anyway — the hook's doc
requires listeners to be *"pure functions of their inputs"* (`finalize_spawn.rs:4`), and a
`new Random()` like Java's is not. Java's own coin is unseeded and should not be copied digit for
digit; a seed from the event is both reproducible and closer to the requirement.

So: no ask for M-12 either. The port's fallback constant is a port-side choice to revisit, not a
missing primitive.

---

## 5. What this chain does still lack — stated, not filed

One predicate on the wider raider chain is not *directly* expressible today, and it is **not** one of
the two steps this document covers, so it is named here only so a reader does not think the
measurement above says the API is complete.

`RaiderMobUtils.java:127` places the raider with
`BlockPosUtil.findAround(world, pos, 5, 5, SOLID_AIR_POS_SELECTOR)`, and that selector is
`api/util/BlockPosUtil.java:63-66`:

```java
63:    public static final BiPredicate<BlockGetter, BlockPos> SOLID_AIR_POS_SELECTOR = (world, pos) -> {
64:        return (world.getBlockState(pos).isSolid() || world.getBlockState(pos).liquid()) && world.getBlockState(
65:          pos.above()).isAir() && world.getBlockState(pos.above(2)).isAir();
66:    };
```

`BlockState` exposes `block()`, `ordinal()`, `property()`, `with()`, `of()`
(`block/block_state.rs:15-45`) and no `isSolid`, `isAir` or `liquid`. Two of the three are
approximable — air through `TagsHost::state_outline`, which is *"Empty for a state with no outline,
such as air"* (`host/tags.rs:29`), and liquid through `TagsHost::state_fluid_state` (`:34`) — and
`isSolid` only approximately, through `LevelRef::level_block_shape` with the collision kind
(`host/levels.rs:437-444`), which is shape-based where Java's `isSolid` is material-based. That is a
different request with a different argument, and it belongs in its own document.

---

## 6. What I could not verify from here

1. **Whether the maintainers want a doc this small.** This document asks for no code, so its value
   is only as a closing note on two backlog items. If the port's `MANQUANT.md` is the only place
   that ever carried them, deleting §M-11 and §M-19 from it is the whole action, and this file is
   the evidence for deleting them rather than fixing them.
2. **`FakeHost`'s future.** `src/harness/host.rs` is another agent's file inside a port that several
   sessions edit at once; I read it, I did not change it, and I did not compile. The claim "adding
   those three impls closes both test stops" is a reading of the trait lists, not a build.
3. **The wasm side of `LegacyRandom`.** `wire/wire_types.rs:911` implements `Wire` for it, which is
   what makes it usable inside a payload, and it is arithmetic with no host call — but I did not run
   a guest to observe a draw.
4. **The engine's loot roll, actually executed.** §3.2 is a reading of `drops.rs:723-731` and of
   Java's `DefaultEntityLootProvider.java:172-173`; the 18 tables in `data/minecolonies/loot_table/entities/`
   are checked value by value in `RAPPORT_BUTIN_RAIDERS.md`, not by rolling them in a running client.

---

## Appendix — the environment of every measurement above

| What | Where |
|---|---|
| mod | `port-minecolonies`, pinned SDK `4dc6455d4a6773224792eb1f121a9b939dff3170` (`Cargo.toml`) |
| API, frozen copy the mod builds against | `.horizon/sdk/api/crates/horizon-mod-vocab/` |
| fork checkout | `arismoko/horizon` at `3540b64b6ec1204164bb051862c4f2f22eb2608c` (15/11/2026) |
| upstream checkout | `horizon-rust/horizon` at `90e97a1fc2fa4aac23766e418f55cbce94e97618` |
| Java | MineColonies 1.20.1-Forge sources, read-only |
| what was run | `ls`, `grep`, `sed`, `git log -1`. No `cargo`, no build, no network |

Cross-check on the four signatures, run in all three trees:

```
$ grep -n "fn item_key\|fn living_set_equipment\|fn living_set_hand_item\|fn level_roll_loot" \
    crates/horizon-mod-vocab/src/host/items.rs \
    crates/horizon-mod-vocab/src/host/living.rs \
    crates/horizon-mod-vocab/src/host/levels.rs
items.rs:22:    fn item_key(&self, id: &Identifier) -> Option<ItemKey>;
living.rs:533:  fn living_set_equipment(
living.rs:545:  fn living_set_hand_item(
levels.rs:1124: fn level_roll_loot(     # 1129 in horizon-rust/horizon and in the pinned SDK
```

Same output in all three trees, with that one five-line drift.
