# MineColonies for Horizon

An unofficial Rust port of [MineColonies](https://github.com/ldtteam/minecolonies) to
[Horizon](https://github.com/horizon-rust/horizon). Not made or endorsed by the MineColonies team
(LDT Team).

**Licence — and one thing this port does not ship.** MineColonies' **code** is GPL-3.0; its **art** is
*All Rights Reserved* — `src/main/resources/assets/minecolonies/LICENSE` says exactly that. This port
keeps GPL-3.0 for its code (see `NOTICE`) and regenerates everything under `assets/` before any public
release. Until that is done, this repository stays private.

## Where it stands

A **work in progress, ported but never executed**. Measured on 2026-11-23:

| | |
|---|---|
| Rust | 514 159 lines, **165 modules** |
| Tests | **9 846 passing** |
| Java coverage | **315 of 321 packages** cited, 5 partial, 1 absent (JourneyMap, 12 lines) |
| Content | 86 blocks · 112 items · 154 recipes · 146 loot tables · 372 models · 284 textures |
| Blueprints | 9 515, as the Java mod ships them |

The Java source is 314 021 lines, so the code volume is comparable — but volume is not the measure
that matters here, and this README does not pretend otherwise.

### What is ported

| Domain | Modules |
|---|---|
| Colony | `colony`, `founding`, `manager`, `requests`, `events`, `advancements`, `persistence` |
| Buildings | `building` (50 types, per-level costs, behaviour: place, upgrade, break) |
| People | `citizens`, `citizens::happiness`, `entity`, `jobs` (49 jobs), `jobs::kinds` |
| Work | `ai` (the decision), `ai_gather`, `ai_build`, `ai_work_01…12` (the 36 job goals) |
| World | `blocks` (86), `items` (112), `structures`, `blueprint`, `placement`, `worldgen`, `tile_entities` |
| Interface | `ui`, `ui_window_01…17`, `widgets`, `client_gui`, `client_model`, `render` |
| Plumbing | `network` (127 messages), `channel`, `crafting`, `recipes_content`, `compat`, `util` |

Every rule cites its Java source as `file.java:line`, in a comment or in a `source` field.

### What is *not* done — read this before the table above

**Nothing here has ever run in the game.** The port compiles and its tests pass; no one has seen a
colony appear. Three things stand between this and a playable mod:

1. **The package limit.** A native package may carry **511 source files**; this port has **682**. The
   launcher refuses it before compiling a line: `native package exceeds its entry or size limit`. The
   patch that lifts the limit to the content limit (65,536) is open as
   [horizon-rust/horizon#20399](https://github.com/horizon-rust/horizon/pull/20399).
2. **The wiring.** `src/lib.rs` implements seven hooks. Founding is connected (the town hall is in the
   block entity type and its item carries the placement `Part`), and so are the commands. The tick, the
   persistence and the colony panel are not: each says what it still needs in its own `MANQUANT.md`,
   and `src/api_impl/API_MANQUANT.md` lists the **48 distinct API gaps** the whole port asks Horizon
   for, each verified against the pinned SDK.
3. **The screens.** The port's windows are data. Opening one from a click needs a menu a mod can
   register, which the pinned SDK does not offer yet.

And one caveat on quality: **fidelity audits are a work in progress.** Thirteen have been run, each
rule opened against its `file.java:line`, and they have found real divergences — including a decay
ported twice with two different delay types (`i32` against `f64`, where Java truncates) and a name
split that loses the leading space the Java keeps, so the mourning cannot find its grave. Most of the
514 000 lines have still not been compared line by line.

## Native mod, not WebAssembly

The package carries the **crate**; the launcher compiles it against the exact game build it runs with.
That is how the other ports in the registry work — Create, Applied Energistics 2, Baritone — and it is
why no SDK download or ABI hash has to match.

```toml
[native]
game = "26.3"
horizon = "db7638b3…"
mixins = "e59da909…"
```

Horizon's **native route** (`[[native.mixin]]`, `[[native.loop]]`, `[[native.bridge]]`) is what makes a
port of this size possible: it reaches the game's own types where the sandboxed API stops.

## Building

```bash
cargo test                     # the only judge of "it compiles"
horizon-launcher install latest
horizon-launcher prepare --version <tag>
horizon-launcher rust install
horizon-launcher native-build . --server-output out --trust-native-code
```

The last command currently fails on the missing mod tools described above.

## Licence

GPL-3.0-or-later, inherited from MineColonies. See `LICENSE` and `NOTICE`.
