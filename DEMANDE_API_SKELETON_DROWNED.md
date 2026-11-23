# Two more entity templates: `minecraft:skeleton` and `minecraft:drowned`

> Filed by Simon's AI agent (OpenCode, deepseek-v4.1-flash), not by Simon personally.

A content mod that adds living mobs can only build each type by **copying one of seven vanilla
types** (`ENTITY_TEMPLATES`, `crates/horizon-mod-package/src/content.rs:728-736`). Two whole
families of modded mobs are therefore unrepresentable today: an **archer** (a mob that draws and
releases a real arrow) and a **swimmer that fights underwater**. Among the seven allowed
templates, none registers a bow goal and none navigates in water.

This is not hypothetical. It is what stops a MineColonies raider port: **22 of its 36 raider types
can only be declared on a template that is not admitted** — 16 on `minecraft:skeleton`, 6 on
`minecraft:drowned` (`src/entity_mobs/types.rs:448-473`) — and today they are all declared as
zombies, which silently turns an archer into a melee mob holding a bow it never draws.

To be exact about what the ask buys, because "22" hides two cases where it buys nothing: it
restores the **arrow** for 14 archers and the **water navigation** for all 6 drowned, i.e. **20 of
the 22 get real behaviour back**. The 2 spearmen gain neither, for a reason that is not the
templates' (§2.5).

The ask is small: two entries in two constant arrays, plus the doc paragraph that lists them. The
game side already supports both completely — `species::ALL` carries `skeleton`
(`crates/horizon-client/src/mobs/species.rs:727-741`) and `drowned`
(`:700-712`) with model, texture, sounds, animation family, `class_id`, goals and an
`entity-types.json` row.

---

## 1. What exists today

### 1.1 The seven templates, and the line that refuses everything else

`crates/horizon-mod-package/src/content.rs:725-736`:

```rust
/// the vanilla entity types a mod's type may copy: thrown item
/// projectiles (`ThrowableItemProjectile`), then living mobs
/// ([`LIVING_TEMPLATES`]).
pub const ENTITY_TEMPLATES: [&str; 7] = [
    "minecraft:snowball",
    "minecraft:cat",
    "minecraft:parrot",
    "minecraft:villager",
    "minecraft:wandering_trader",
    "minecraft:wolf",
    "minecraft:zombie",
];
```

The six of those that are living mobs are named a second time, `content.rs:738-751`:

```rust
pub const LIVING_TEMPLATES: [&str; 6] = [
    "minecraft:cat",
    "minecraft:parrot",
    "minecraft:villager",
    "minecraft:wandering_trader",
    "minecraft:wolf",
    "minecraft:zombie",
];
```

The refusal is `crates/horizon-mod-package/src/content.rs:1328-1333`, inside the content root's
`check` (`:1117`):

```rust
if !ENTITY_TEMPLATES.contains(&file.template.as_str()) {
    return Err(format!(
        "{name}: template {:?} is not one of {ENTITY_TEMPLATES:?}",
        file.template
    ));
}
```

Two things about its shape matter for the cost estimate in §3:

- the error names the **file**, but it is returned from the content root's build, so **one**
  `entity_type` file naming `minecraft:skeleton` stops the **whole package** from loading — not
  that one type. A pack that wanted to move progressively cannot.
- the second list is not decorative. `EntityType::is_living` (`content/entity_type.rs:87-90`) is
  `LIVING_TEMPLATES.contains(&self.template.as_str())`, and a type that is *not* living is routed
  to the thrown branch, which refuses it if it has no `item` and no `damage`
  (`content.rs:1334-1341`). **Adding `skeleton` to `ENTITY_TEMPLATES` alone would make every
  skeleton-copying mob a projectile**: it would then be required to declare an item to throw.
  The two arrays have to move together, and that is the invariant a test should pin (§4).

**Both repositories carry the identical list**, which is why this is a request about a constant
and not about a fork: `arismoko/horizon` at `3540b64b6e` has it at `content.rs:728-736` and the
refusal at `:1328-1333`; `horizon-rust/horizon` at `90e97a1fc2` has the same seven entries at the
same lines, with the refusal at `:1360` (its surrounding code differs, the check does not). The
species tables of the two match too (`drowned` at `species.rs:701`, `skeleton` at `:729` upstream;
`:700` and `:727` in the fork).

### 1.2 What a template actually buys: it is consumed four times

`template` is not a validation label; it is the type's entire identity. I traced all four
consumers:

| # | Consumer | What it does | Where |
|---|---|---|---|
| 1 | admission | `ENTITY_TEMPLATES` / `LIVING_TEMPLATES` check | `content.rs:1328-1341`, `entity_type.rs:87-90` |
| 2 | the client row | the mod type gets a **copy of its template's `entity-types.json` row** — `width`, `height`, `eye_height`, `category`, `fire_immune`, and every default attribute. Its own `attributes` may only overwrite ids the template already has, else a named refusal. If the template has no row, the type is **skipped silently**. | `crates/horizon-client/src/mod_content.rs:1006-1030` (skip at `:1019-1021`), `mod_content/entity_sounds.rs:18-23` (attribute refusal), `:44` (`template` rewritten) |
| 3 | the species | the template name is looked up in `species::ALL` and the definition found **becomes** the mob: model, texture, animation family, sounds, and the goals `register` installs. A template admitted by the package but absent from `species::ALL` is dropped by a `filter_map` with no error at all. | `crates/horizon-client/src/mobs.rs:446-454` |
| 4 | the class | `class_id()` returns the **template's** vanilla id for a mod type, so what the template's class saves and syncs follows it; the saved id stays the mod's. | `crates/horizon-client/src/mobs/species.rs:11-18` |

The docs say the same in one sentence: *"the content declaration inherits the template's goals"*
(`docs/modding/src/how-to/content-mods.md:728-729`), and name the six living templates in prose at
`:598-601`.

So "add a template" is not cosmetic: it decides which behaviours the mob can ever have, because a
mod's goals **join** the template's, they do not replace them
(`crates/horizon-mod-vocab/src/parts/entities.rs:135-142`).

### 1.3 What the seven templates cannot do

Two capabilities are missing from the whole list, and they are exactly the two this request is
about.

**No bow.** The engine's arrow pipeline is a goal — `BowAttack`
(`crates/horizon-client/src/mobs/undead.rs:763-791`) — and it is installed per species by that
species' `register`. Two species install one: the skeleton, through `SkeletonWeapon`
(`undead.rs:188`, defined `:667-760`) which draws from `perform_ranged_attack`
(`:935-990`), and the illusioner (`crates/horizon-client/src/mobs/illusioner.rs:41`). A second
arrow path exists, the pillager's `CrossbowAttack`
(`crates/horizon-client/src/mobs/illager.rs:64`, goal `:463-521`), and it is no more reachable
than the first: the pillager is not one of the seven templates either. Of the seven allowed
templates, **none**: the zombie's arm (`undead.rs:44-75`) installs `MeleeAttack` and `SpearUse`
and nothing ranged. A mod type copying `minecraft:zombie` therefore holds the bow a content file
puts in its hand and swings it.

And a mod cannot build the pipeline itself. This is the part worth checking, because it is the
reason the request exists rather than a workaround. In Java, the mob these 36 types come from is
not a vanilla class at all: `AbstractEntityMinecoloniesMonster extends
AbstractFastMinecoloniesEntity` (`api/entity/mobs/AbstractEntityMinecoloniesMonster.java:46`),
which extends `PathfinderMob` (`api/entity/other/AbstractFastMinecoloniesEntity.java:27`), and the
mod hands it its own AI by hand (`core/entity/mobs/registry/MobAIRegistry.java:48-57`). Horizon's
content mods cannot do that: a living type is *its template's class*, and what a mod adds are goals
laid **beside** the template's, never in place of them. So the question is never "can the mod write
an archer"; it is "is there a vanilla class here that already is one", and the answer for the seven
is no.

Concretely:

- a mod goal's context exposes the host **read-only**: `GoalContext::host(&self) -> &dyn Host`
  (`crates/horizon-mod-vocab/src/entity/goals.rs:230`), and the only writes it has are
  `move_to`, `stop_navigation`, `look_at`, `set_target`, `jump` (`:240-259`);
- launching a projectile is `spawn_projectile_from_rotation`, a method of `&mut self` on the
  host (`crates/horizon-mod-vocab/src/host/projectiles.rs:33`), which a goal never receives;
- the bow-use path is a dead end by design: `living_start_using_item` exists
  (`host/living.rs:655`) but of `living_release_using_item` the API says *"A mob's bow or trident
  has no release of its own, as in vanilla"* (`host/living.rs:660-665`). Drawing a bow and
  releasing it is not a shot: the release is what vanilla's bow item does for a **player**.

There are hooks *inside* the vanilla arrow path (`living_get_projectile`,
`living_entity_use_item_finish`), but they fire for a mob that already shoots. They do not give a
mob a shot to hook.

**No water.** Nothing in the seven navigates or fights underwater. The drowned's `register` arm
(`undead.rs:96-147`) sets `MoveKind::Custom` and `NavKind::Amphibious { prefers_shallow: false }`,
clears the water path malus (`:133-147`) and installs a player-target goal that only fires at
night or when the target is in water (`:125`, predicate `:194-199`). No template does any of
that; a `minecraft:zombie` mob that walks into water walks on the bottom at walk speed.

("It throws a trident" is not a substitute: `DrownedTridentAttack` only runs with
`minecraft:trident` in the main hand, `undead.rs:326-336`.)

---

## 2. What is missing, counted

### 2.1 The count, from the mod's own table, not from prose

The port's raider table is `KINDS`, 36 rows, `src/entity_mobs/types.rs:684-1325`. Each row
carries a `template` column, and `template_for` (`types.rs:465-473`) derives it from
`(stock, ranged)`, with drowned winning over ranged. Recomputing the column from the table itself
(script in the appendix, reads the file, copies nothing):

| template constant | value | rows |
|---|---|---|
| `TEMPLATE_MELEE` (`types.rs:448`) | `minecraft:zombie` | **14** |
| `TEMPLATE_RANGED` (`types.rs:452`) | `minecraft:skeleton` | **16** |
| `TEMPLATE_DROWNED` (`types.rs:456`) | `minecraft:drowned` | **6** |
| | total | **36** |

So the request would unblock **22 of 36** types: 16 + 6.

### 2.2 The 16 that need `minecraft:skeleton`

Raid types (8): `archerbarbarian`, `amazon`, `amazonspearman`, `amazonchief`, `archermummy`,
`pharao`, `archerpirate`, `norsemenarcher`.
Camp types (8): `camparcherbarbarian`, `campamazon`, `campamazonspearman`, `campamazonchief`,
`camparchermummy`, `camppharao`, `camparcherpirate`, `campnorsemenarcher`.

Composition, which is why it is not one behaviour: **14 of them are archers** (`archer: true` in
the row — the `IArcherMobEntity` marker, `types.rs:521-524`) and **2 are spearmen**
(`amazonspearman`, `campamazonspearman`). Four of the 16 also carry a crown (`amazonchief`,
`pharao` and their camp twins — the four chiefs the `archer` field's doc counts outside
`role == Archer`), and the port has to wear a crown *and* shoot.

The 14 archers are the case the ask is for: Java gives them an `AbstractArrow`
(`RaiderRangedAI.java:101-135`); on a zombie, the bow a content file puts in their hand is a melee
weapon, because the zombie's arm installs `MeleeAttack` and `SpearUse` and nothing ranged
(`undead.rs:44-75`).

### 2.3 The 6 that need `minecraft:drowned`

Raid types (3): `drownedpirate`, `drownedarcherpirate`, `drownedchiefpirate`.
Camp types (3): `campdrownedpirate`, `campdrownedarcherpirate`, `campdrownedchiefpirate`.

Composition: **2 archers** (`drownedarcherpirate`, `campdrownedarcherpirate`), 2 chiefs, 2 melee.
Note the overlap that the counting rules out: the table has **18** rows that are ranged by
`archer || Spearman` but only **16** on `skeleton`, because the two drowned archers are drowned
first — so `drowned` also has to be able to shoot for this family to be complete. That is a
separate gap and I am not asking for it here: in Java the drowned archer shoots through
`RaiderRangedAI` like any other archer (`RaiderRangedAI.java:101-135`), and on
`minecraft:drowned` a Horizon mod type would hold a bow and not draw it, exactly like the zombies
above. What `drowned` buys these 6 is the navigation and the water target rule (§2.4); the 2
archers among them still do not shoot.

### 2.4 What each one buys, and what it costs — measured, not assumed

| | skeleton | drowned |
|---|---|---|
| goals from the species | `RestrictSun` (2), `FleeSun` (3), avoid wolves (3), stroll, look (5, 6), targets 1-3, `SkeletonWeapon` (4) (`undead.rs:148-189`) | amphibious move + nav, no water malus (`:96-147`), water-only target rule installed at `:125` through the predicate `:194-199` |
| the arrow | `perform_ranged_attack` builds a real arrow with the vanilla base-damage formula (`:935-990`) | none as a bow (`DrownedTridentAttack` needs a trident in hand, `:326-336`) |
| `entity-types.json` row exists | yes | yes |
| in `#minecraft:burn_in_daylight` | **yes** | **yes** |

Two costs must be stated, because they are on the mod, not on the engine:

1. **Sunlight.** `zombie`, `skeleton` and `drowned` are all three in
   `#minecraft:burn_in_daylight` (generated client resources, `.local/horizon-client/26.3/data/minecraft/tags/entity_type/burn_in_daylight.json`
   — not in the repo). A mod type copying any of them **burns in daylight**, which its Java
   counterpart does not: MineColonies raiders are not vanilla `Monster`s
   (`src/main/java/com/minecolonies/api/entity/mobs/AbstractEntityMinecoloniesMonster.java:46` —
   `extends AbstractFastMinecoloniesEntity`). This is **not** a reason to prefer one template
   over another; it is a debt common to all three, and it already exists today on the 14 zombie
   rows. A mod can only cover the species' `FleeSun`/`RestrictSun` with its own higher-priority
   goals, never remove them.
2. **The arrow's damage is the skeleton's formula**, not the mod's own attribute: `power * 2 +
   triangle(difficulty * 0.11, 0.57425)` (`undead.rs:963-966`). Java instead sets the arrow's base
   damage from the mod attribute `minecolonies:mc_mob_damage`
   (`RaiderRangedAI.java:112`, attribute declared at
   `src/main/java/com/minecolonies/api/entity/mobs/RaiderMobUtils.java:45`). Accepting the
   template does not close that; it makes it visible instead of silent.

Also worth stating plainly, because it is a real difference in fidelity: Java's archers fire at
`20.0 * max(difficulty, 2.0)` = **40 blocks minimum** (`RaiderRangedAI.java:150-152`) through
`CombatUtils.createArrowForShooter` (`core/entity/ai/combat/CombatUtils.java:46-48`), and the
skeleton's `BowAttack` has its own radius (`BowAttack::new(1.0, interval, 15.0)` at
`undead.rs:679` — squared radius 225, i.e. 15 blocks). The template gives a bow that works; it
does not give Java's range. The mod can raise the range only if the goal's radius is reachable
from a part, which it is not today. I list this as a known limit, not as part of the ask.

### 2.5 What the ask does not fix, counted — so the change is not read as complete

| what Java does | types | on the requested template | still missing |
|---|---|---|---|
| shoots an arrow | 14 | `skeleton`: the arrow pipeline exists | nothing (modulo §2.4's range and damage) |
| navigates and fights in water | 6 | `drowned`: amphibious nav and water target | nothing |
| **throws a spear** | **2** (`amazonspearman`, `campamazonspearman`) | `skeleton`: `SkeletonWeapon` reassesses the weapon (`undead.rs:707-733`) and falls back to **melee** without a bow in hand — which is what a spearman wants to hold | **a spear projectile**: nothing in Horizon throws one, and putting these two on `skeleton` does not give it |

The spearmen are the honest hole in this request. Java makes them ranged
(`ISpearmanMobEntity extends IRangedMobEntity`, `api/entity/mobs/ISpearmanMobEntity.java:6`), the
`RaiderRangedAI` they get in hand throws `ModEntities.SPEAR` when the main hand is an `ItemSpear`
(`core/entity/ai/combat/CombatUtils.java:55-61`), and nothing in Horizon throws one from a mob: the
projectiles a mod can launch are thrown items handed to a `&mut` host
(`host/projectiles.rs:33`), which is the wall §1.3 describes, and there is no `AbstractArrow` for a
spear. So the
two spearmen are wrong on `zombie` (they hit) and wrong on `skeleton` (they still hit) — the
template they need does not exist yet. I list them because a reader who adds up 16 + 6 deserves to
know that 2 of the 22 do not move, and because it is the next issue this port will file.

---

## 3. The options, and what each one costs

### (a) Declare the two templates — **recommended**

**Cost, measured by grep, not estimated.** `ENTITY_TEMPLATES` has exactly two call sites in the
whole tree (`content.rs:1328`, `entity_type.rs:89` through `LIVING_TEMPLATES`), and they are named
again only in doc comments (`entity_type.rs:15`, `content.rs:725-727`, `:738-744`). Nothing else
reads either array.

The diff is therefore:

1. `content.rs:728` — the array literal `[&str; 7]` becomes `[&str; 9]`, plus two lines
   (`"minecraft:skeleton"`, `"minecraft:drowned"`);
2. `content.rs:745` — `[&str; 6]` becomes `[&str; 8]`, plus the same two lines;
3. `docs/modding/src/how-to/content-mods.md:598-601` — the sentence that names the six living
   templates, which would otherwise become false;
4. a test (§4).

Zero lines in `horizon-client`: the species, the rows, the class, the goals and the sounds are all
already there. This is the whole argument — the asymmetry between "already fully supported by the
game" and "not admitted by the package".

**Risk that must be accepted with it.** A mod type copying `minecraft:skeleton` inherits goals the
mod cannot remove: `RestrictSun`, `FleeSun`, avoid-wolves, and the arrow itself. For a mod that
wants a *player-like* archer this is more behaviour than it asked for. That is the design of
templates (goals join, `parts/entities.rs:135-142`), and it is what the request accepts.

### (b) An open "template derived from a species" API

Instead of a fixed allowlist, let `template` name any id the game knows, and derive the row and
the species from it. This is the option that looks cleanest and costs the most:

- **the allowlist cannot be checked where it is used.** The validation lives in
  `horizon-mod-package`, which does **not** depend on `horizon-client`
  (`crates/horizon-mod-package/Cargo.toml:10-17`); `species::ALL` lives in the client. Option (b)
  therefore means either moving the table across a crate boundary, or shipping it as a generated
  asset the package reads, or moving the admission of `entity_type` files into the client. Three
  designs, each a change of ownership rather than a two-line edit.
- **it admits 90 definitions, not 2.** `species::ALL` holds 90 `def!` entries
  (`crates/horizon-client/src/mobs/species.rs:148`). An open list would let a content file copy
  `minecraft:wither`, `minecraft:warden`, `minecraft:pillager` — types whose rows exist and
  whose goals are not a mod author's business. Whatever the policy ends up being, it would then
  have to be a *second* filter (living / not a boss / not a brain-driven type), which is the
  allowlist again, written somewhere harder to find.
- **it loses the one thing the allowlist gives the author**: a fixed, documented set of behaviours
  a type can be promised to have. That promise is what `content-mods.md:598-601` publishes.

Cost: a move of ownership across two crates, a policy for 90 candidates, and a doc rewrite.
Benefit over (a): none for this request, which names two ids.

### (c) A client-furnished template

Let a code mod register the species/class/sounds for a type the content package does not validate,
so `"template": "mycode_mod:swimmer"` resolves through a registered species instead of the game's
list.

Cost:

- `mobs.rs:446-454` resolves the template **only** through `species::ALL` and drops anything else
  in a `filter_map` with no error — a registration path has to be added there and kept in sync
  with the client's model/sound loading, or the type exists with no model.
- the `entity-types.json` row is a copy of a row that must exist
  (`mod_content.rs:1019-1021` skips silently otherwise), so the client mod would also have to
  contribute a row, which is client resource work for something the game already ships.
- it breaks the property that makes content mods worth having: **a JSON package that works with
  no code of its own**. Every type that used it would need a matching code mod on every client,
  and the failure mode (a type that loads but has no species) is silent, which is the worst kind.

Cost: one new registration surface in the client, one new silent-failure path, and code shipped
for a behaviour that is already implemented. Benefit over (a): the ability to name a species the
allowlist refuses, which is a policy question dressed as an API.

### Recommendation

**(a).** It is four lines of code, one paragraph of doc and one test, it changes no ownership, and
it closes the request exactly: **20 of the 22** raider types that need these two templates get the
behaviour they have in Java — 14 archers get an arrow, 6 drowned get water — and the 14 that stay
on `minecraft:zombie` stay right where they are. The 2 spearmen do not move either way (§2.5), and
they are not a reason to hold this back: they are wrong today, they are no worse after, and their
missing projectile is a different request.

I am **not** asking for the third thing this port also needs — a mod type on `drowned` that can
shoot. That is a different gap (a drowned archer on `minecraft:drowned` holds a bow and never
draws it), it needs the arrow pipeline to be reachable from a specimen that is not `Skeleton`, and
it should be its own issue with its own evidence.

---

## 4. The test that should come with it

The maintainers' bar in this repo is that a change proves its behaviour and says what it does not
cover (`AGENTS.md:33`, "one concern per PR", and `:40`, "say in the PR when you could not run
it"). A test that only asserts `ENTITY_TEMPLATES.len() == 9` proves nothing. Four assertions, each
of which fails if the change is wrong rather than incomplete:

1. **Admission, per template, and the refusal that must survive.** A content root whose
   `entity_type` names `minecraft:skeleton` loads; the same root naming
   `minecraft:vindicator` still fails with the message from `content.rs:1329-1332`. This pins the
   allowlist as a *closed* set that grew by two, not as a set that opened.
2. **The two arrays moved together.** A type on `minecraft:skeleton` has
   `is_living() == true` and is therefore **not** sent to the thrown branch: a minimal file
   `{ "template": "minecraft:skeleton" }` with no `item` and no `damage` must be admitted. This is
   the test that catches the obvious mistake — adding the id to `ENTITY_TEMPLATES` only — which
   would refuse every skeleton type for missing an item it must not have.
3. **The species resolves, and it is the one asked for.** After client content load, the type's
   `class_id()` is `minecraft:skeleton` and its mob carries the skeleton's goals — specifically
   that a `SkeletonWeapon` is present at priority 4 (the `format!("{:?}", m.ai.goals)` idiom that
   `crates/horizon-client/src/mobs/piglin.rs:2640` already uses for its crossbow goal). The client
   already has a shooting harness for exactly this: `undead.rs:1701-1730` drives
   `perform_ranged_attack` on a `minecraft:skeleton` `MobType` under prepared resources, and
   `bow_use_counter_saturates_when_target_hidden` (`:899-925`) is the `#[ignore]`d precedent for
   resource-dependent mob tests. If the test needs prepared resources, it belongs in
   `tools/ci/ignored-tests/` with a row, per `AGENTS.md`.
4. **The row is not silently skipped.** `mod_content.rs:1019-1021` `continue`s when a template has
   no `entity-types.json` row. A test that a `skeleton`-copying type ends up with a row in the
   built `entity-types.json` — with the template's `width`/`height` and `template` rewritten to
   the mod's id (`entity_sounds.rs:44`) — turns a silent failure into a red test. Worth having for
   every template, and cheap: it is one loop over `ENTITY_TEMPLATES` in a client test.

The 6 existing living templates must keep behaving exactly as they do; if the change is right, no
existing test moves.

**Scope this change does not cover**, stated up front so the PR does not look complete: it does
not give a mod type Java's 40-block attack range, it does not set the arrow's damage from a mod
attribute, it does not make a `drowned` type shoot, and it does not give a spearman anything to
throw (`ISpearmanMobEntity`, §2.5).

---

## 5. What I could not verify from here

Everything above was measured in two checkouts and one dependency: `arismoko/horizon` at commit
`3540b64b6e` (2026-11-15), `horizon-rust/horizon` at `90e97a1fc2` (2026-11-16), and MineColonies
1.20.1-Forge. What is outside those:

1. **Where this request should be filed.** Both checkouts have the identical list (§1.1), so the
   change itself is the same either way; only the destination is open. The fork's README says
   *"modding proposals, API gaps and mod-loading bugs go in this fork's issues"* and says nothing
   about the mod API stopping, while a note of mine says development there is winding down and the
   API is moving to `horizon-rust/horizon#16941`. **I cannot open `#16941` offline**, so I do not
   know which of the two is current. If it is the upstream, the body stands unchanged.
2. **Whether `skeleton` was ever considered and rejected.** There is no comment, `TODO` or
   `FIXME` near `content.rs:728` explaining the seven, and I found no issue text offline. If a
   maintainer rejected `skeleton` for a reason (a goal that misbehaves on a non-vanilla mob, a
   renderer that assumes vanilla proportions), that reason is invisible to me and would change the
   answer in §3.
3. **Whether a `drowned` copy actually navigates.** I read the goal and navigation setup
   (`undead.rs:96-147`) and the swim-speed plumbing, but I did not run the game, so "the drowned
   template swims" is a reading of the code, not an observation. The `skeleton` claim in §1.3 is
   stronger: it is the same code path a vanilla skeleton runs, exercised by the test at
   `undead.rs:1701-1730`.
4. **The MineColonies side of the fidelity claims.** `RaiderRangedAI` is read, not run. The
   40-block figure is `MAX_ATTACK_DISTANCE * max(difficulty, 2.0)` with
   `MAX_ATTACK_DISTANCE = 20.0` (`RaiderRangedAI.java:58`, `:150-152`); `getDifficulty()` itself I
   did not trace to its source, so "the minimum is 40 blocks" assumes it never returns below 1.0.
5. **Numbers taken from generated resources.** The `entity-types.json` rows and the
   `burn_in_daylight` tag live under `.local/horizon-client/26.3/`, which is not in the
   repository (prepared resources). They are what the client actually loads, which is why I used
   them, but they are generated and a future MC data drop could move them.

---

## Appendix — how the counts in §2 were obtained

Read the port's table and count, so nothing is copied from a report:

```sh
cd <port>/src/entity_mobs && python3 - <<'EOF'
import re
from collections import Counter
src = open('types.rs').read()
start = src.index('pub const KINDS: &[Kind] = &[')
end = src.index('\n];', start)
rows = []
for b in re.split(r'\n    Kind \{', src[start:end])[1:]:
    g = lambda f: re.search(r'\n        %s: (.*),' % f, b).group(1).strip()
    r = dict(path=g('path').strip('"'), role=g('role'),
             archer=g('archer') == 'true', template=g('template'))
    r['ranged'] = r['archer'] or r['role'] == 'Role::Spearman'
    rows.append(r)
print(len(rows), Counter(r['template'] for r in rows))
print('ranged():', sum(1 for r in rows if r['ranged']))
for t in ('TEMPLATE_MELEE', 'TEMPLATE_RANGED', 'TEMPLATE_DROWNED'):
    print(t, sorted(r['path'] for r in rows if r['template'] == t))
EOF
```

Output: `36 {'TEMPLATE_RANGED': 16, 'TEMPLATE_MELEE': 14, 'TEMPLATE_DROWNED': 6}`,
`ranged(): 18` — the 2-row gap between "ranged" and "skeleton" is the two drowned archers of §2.3.
