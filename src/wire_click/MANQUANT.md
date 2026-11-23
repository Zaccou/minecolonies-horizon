# `src/wire_click` — what a click on a hut needs and the pinned SDK, or this
# slice, does not give it.

Every section says **what was wanted**, **what is written instead**, and **what
the gap costs**. Nothing here is a made-up value: a pane with no source answers
a `fields::Gap`, and a button whose gate cannot be read answers the screen's own
`ui::Refusal`.

## 1. The hook is written, not plugged in

`open` is the server half of `right_click_block`
(`crates/horizon-mod-vocab/src/hooks/right_click_block.rs:5-20`). The hook
itself is claimed in `src/lib.rs` by `menu::right_click_block`, which writes the
action-bar line, and `src/lib.rs` is outside this module's folder.

**Wanted:** `menu::right_click_block` calling `wire_click::open` before it
writes its line, so the screen data and the line come from one read.

**Cost:** none for correctness — the two reads are the same three host calls — but
the screen payload is only reachable through a test until that one line lands.

## 2. Four facts of Java's `use` have no store in this port

`crates::blocks::Facts` asks eleven questions before it decides
(`core/blocks/AbstractColonyBlock.java:174-231`). Seven are answered from the
click and the record. The other four are set to the value that keeps the rule
honest, and each is a real gap:

| Fact | Java | Here | Cost |
| --- | --- | --- | --- |
| `sneaking` | `player.isShiftKeyDown()` | `false` | `Answer::Open { shift }` is always `false`: the click event carries no sneak state (`BlockClick`, `crates/horizon-mod-vocab/src/built.rs:194-224`), so a window cannot open on its second page |
| `chunk_owned` | `ColonyUtils.getOwningColony(chunk) != 0` | the record lists the building | there is no claim map in the port (`src/wiring.rs`, *No index*); a hut outside every claim reads as owned |
| `claiming_building_here` | `getAllClaimingBuildings` | `false` | the reactivation screen is unreachable, which is correct: nothing in this slice can deactivate a building |
| `deactivated` | `DEACTIVATED` in the positioned tags | `false` | same |
| `lantern` | the scarecrow's own state | `false` | the scarecrow is not a colony block; `blocks::click` reads it for that block only |

## 3. Three panes have a value, nine kinds do not

`fields::render` fills a building's name, its level and a home's head count, and
answers `fields::Gap` for everything else. The missing sources, in the order the
table uses them:

- `Source::Module(key)` — a module view (job, skills, head count, reserves, mine
  levels). The port has no building view; `building::Building` holds module
  *keys and levels*, not their data.
- `Source::Colony` — the live half: the barracks' raid and spawn points
  (`WindowBarracksBuilding.java:112-145`), and the citizen lists of the hire and
  assign windows.
- `Source::Citizen` — who works where. A `colony::Citizen` is an id and a name
  (`src/colony/colonie.rs`); the assignment lives on the citizen's job in Java
  (`ICitizenData.getJob`) and nothing in this port stores it.
- `Source::Request` — the colony's request manager (`src/requests/`), not
  reachable from a click.
- `Source::WorkOrder` — the order being built, as the reserves tab reads it. The
  colony *does* hold live orders (`colony::WorkOrder`), and `actions` uses them
  for the build button; `Source::WorkOrder` wants the one a hut points at, and no
  hut does.
- `Source::Advancement` — the builder's guide. An advancement's progress is a
  client fact; a server click cannot read it.
- `Source::PlayerInventory` — the client player's stacks, which colour the
  reserves rows. A server hook can read an inventory, but that tab is not on any
  main screen, so nothing is read.
- `Value::Priority` — the delivery priority. Neither the hut's compound
  (`src/hut.rs`) nor the colony record saves it; Java's pane would print `n/10`
  (`AbstractWindowWorkerModuleBuilding.java:97-111`).
- `Value::Input` — the custom name. `WindowHutNameEntry` edits one the record
  does not hold, so the rename field starts empty.
- `Value::Icon` — an item icon. This module reads no item stack, and the item
  registry is not reachable from a click (`host.block_key` is the only key read
  made here).

**The name pane's key.** Java translates
`BuildingEntry.getTranslationKey()` = `com.minecolonies.building.<path>`
(`api/colony/buildings/registry/BuildingEntry.java:124-127`). The port's
`assets/minecolonies/lang/en_us.json` ships only `block.minecolonies.*` keys, so
that string resolves to nothing yet. Adding the `com.minecolonies.building.*`
rows is a content job, in `assets/`, which this module does not own.

**The occupancy pane.** A home shows `hut::State.hired` against
`hut::capacity(level)`, because the record does not say who lives where. Java
counts `getResidents().size()` (`WindowHutLiving.java:105`); the port has one
counter for workers and residents alike. A home and a workshop therefore read the
same field, which is a limitation, not a rule.

## 4. What a click still cannot open

`Click::NoScreen` carries Java's answer whole when it is a window this table does
not describe: the town hall's `WindowMainPage` (`BuildingTownHall.java:248`), the
gate house's connection module (`BlockHutGateHouse.java:62-68`), the stash's
inventory (`BlockStash.java:95`). `crate::ui::Refusal::NotAHutScreen` already
names the first and the post box; the two others are the buildings' own.

## 5. The block→name walk

A mod cannot turn a `BlockKey` back into a name — the field is `pub(crate)` and
no accessor is public (`crates/horizon-mod-vocab/src/block/types.rs:6-8`) — so
the clicked block is found by asking the host for each of the 86 paths, up to 86
registry lookups per click, stopping at the first match. A `block_key_id` read
exists on the backend (`host/keys.rs:80-90`) but is not reachable from a `Host`.

## 6. The link hut → colony is written by nobody

`wiring::colony_of` needs `hut::with_colony` written into the hut's compound.
`src/founding/` and `src/building/behaviour/pose.rs` write the colony's own
building list and nothing in the hut. So on a fresh world every hut answers
`Click::NoColony`, which is why `wire_click` gives that case a name and a screen
instead of a refusal. `src/hire.rs` says the same for the hire.
