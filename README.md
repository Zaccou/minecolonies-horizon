# MineColonies for Horizon

An unofficial Rust port of [MineColonies](https://github.com/ldtteam/minecolonies) to
[Horizon](https://github.com/horizon-rust/horizon). Not made or endorsed by the MineColonies team
(LDT Team): the original code, data and design are theirs, under GPL-3.0, and this port keeps that
licence. See `NOTICE`.

**This repository ships no art.** MineColonies' textures, models, blockstates, sounds and language
files are *All Rights Reserved* upstream, so they are not redistributed here. See
[Art assets](#art-assets--deliberately-absent).

## Where it stands

A **work in progress**: the code is ported, it compiles, its tests pass, and a colony has been
founded in the game once — but most of it is not wired to the game yet. Measured on **2026-12-14 at
integration commit `22fa1e0f`**:

| | |
|---|---|
| Rust | **565 722 lines, 1 043 files, 160 modules** |
| Tests | **10 753 `#[test]` functions**, full `--lib` suite green on this tree (verified 2026-12-13 23:58 UTC) |
| Java coverage | **317 of 321 packages**, 1 855 of 2 062 classes cited |
| Orphan modules | **9 of 160**, named nowhere outside their own folder |
| History | 1 211 commits |

The Java source is ~314 000 lines, so the volumes are comparable — but volume is not the measure
that matters here, and this README does not pretend otherwise.

### What has actually run

**One in-game session, on 24-25 November 2026**, built natively with `horizon-launcher 0.2.108`:
`/give minecolonies:blockhuttownhall`, placed — the colony **founded** (the on-screen title reads
`<player>'s Colony`), and `/data get block` shows the port's block entity with its keys. That
session is the only execution this mod has ever had.

Three things break on screen, and they are content and wiring work, not porting:

- the copied models use the Forge loaders `forge:composite` and `domum_ornamentum:materially_textured`,
  which Horizon does not know — they need flattening into vanilla `elements` + `textures`;
- the tag `#minecolonies:rawmeat` is missing, so the recipes that cite it report
  `recipes: invalid ingredient`;
- a right-click on a hut block does nothing: the entry point is wired, but the **global** hook is
  never called because the game build refuses the package at load, so only the hooks carried by an
  item or by a loop are subscribed.

### What is *not* done

1. **The wiring.** The rules are a library and only part of it is reachable from `src/lib.rs`:
   9 of the 160 modules are named nowhere outside their own folder, so their rules exist and are
   tested but never run in game. Connecting them is the current phase of work
   (`wire_founding`, `wire_click`, `wire_tick`, `wire_persistence`, `wire_commands`).
2. **A per-entity tick.** Horizon's entity tick hook is global, so the AI goals — the largest single
   piece of this port — can decide but are not called once per citizen per tick.
3. **The screens.** Opening a mod screen needs a widget layer the SDK does not expose yet, so the
   47 BlockUI windows of the Java mod are ported as rules without a rendering surface.
4. **Fidelity.** Every rule cites its Java source as `file.java:line`, and audits have found and
   fixed real divergences — but most of the tree has not been compared line by line with the Java.

## Art assets — deliberately absent

Upstream MineColonies carries **two** licences: `LICENSE` (GPL-3.0, the repository) and
`src/main/resources/assets/minecolonies/LICENSE`, whose whole content is `All Rights Reserved`.
Everything under `assets/minecolonies/` — textures, models, blockstates, sounds, language files — is
therefore **not redistributable**, and none of it is in this repository.

To build a playable copy you supply them yourself, from your own legally obtained MineColonies
installation, at the usual `assets/minecolonies/...` paths the code already reads. What *is* here:
the Rust code (GPL-3.0-or-later) and the data under `data/minecolonies/` — blueprints, recipes, loot
tables, advancements, tags — which sit outside the reserved folder and stay under the repository's
GPL.

## Native mod, not WebAssembly

The package carries the **crate**; the launcher compiles it against the exact game build it runs
with. That is how the other ports in the registry work — Create, Applied Energistics 2, Baritone —
and it is why no SDK download or ABI hash has to match.

```toml
[native]
game = "26.3"
horizon = "f1bb66f3…"
mixins = "e59da909…"
```

Horizon's **native route** (`[[native.mixin]]`, `[[native.loop]]`, `[[native.bridge]]`) is what makes
a port of this size possible: it reaches the game's own types where the sandboxed API stops.

## Building

```bash
cargo test --lib               # 10 753 tests
horizon-launcher install latest
horizon-launcher prepare --version <tag>
horizon-launcher rust install
horizon-launcher native-build . --server-output out --trust-native-code
```

The last step compiles the crate against the Horizon build pinned in `horizon-mod.toml`
(`f1bb66f3…`); with `launcher@0.2.108` it took 46 s on a Ryzen 5 2600. Without the art assets above
the build still succeeds — the mod then renders with missing textures.

## Licence

GPL-3.0-or-later, inherited from MineColonies. See `LICENSE` and `NOTICE`.
