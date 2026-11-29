# PAQUET_HMOD — T-0070 : ce que le paquet porte, et ce que les outils en disent

Mesures du 29/11/2026 dans le worktree T-0070 (base `8a57d368f734`). Outil :
`/home/zaccou/.cargo/bin/cargo-horizon-mod`, binaire daté du 23/11 13:17. Rien n'a été installé
dans le jeu de Simon.

## 1. `cargo horizon-mod build` — réussit, 42 051 048 octets

```text
$ cargo horizon-mod build
SDK f1bb66f (build f1bb66f353cf67f2aa4665293fc75c8d91186fc7) in ./.horizon/sdk
note: no uses table packed (./.horizon is a symbolic link; the mod's source cannot be judged); the package counts as made for build f1bb66f only.
Built ./target/horizon-mod/ported_minecolonies.hmod
Nightly compatibility: exact-build-only ([[native.loop]]). Pinned to Nightly build f1bb66f353cf67f2aa4665293fc75c8d91186fc7. Rebuild for each Nightly.
```

`ls -l target/horizon-mod/ported_minecolonies.hmod` → **42 051 048** octets, 29/11 23:16.

```text
$ sha256sum target/horizon-mod/ported_minecolonies.hmod
960cb23f12212a67d848bd2ddf52a75c2e0f4bb9a14e70bdb10f39911a726d0c
```

## 2. `cargo horizon-mod check` — ÉCHEC, la conformité n'est pas atteinte

Code de sortie **1**. Les deux passes `cargo check` tournent (lignes 38 et 374 de la sortie) ; la
passe hôte ne laisse aucune erreur, la passe wasm s'arrête sur :

```text
error[E0599]: no method named `entity_part` found for mutable reference `&mut dyn Registrar` in the current scope
   --> src/lib.rs:398:19
    |
398 |         registrar.entity_part(goal_selector::CITIZEN_ENTITY, goal_selector::CitizenPart);
...
error: could not compile `ported-minecolonies` (lib) due to 1 previous error; 32 warnings emitted
error: cargo check for wasm32-unknown-unknown failed
```

Le `rustc` propose `block_entity_part` comme nom voisin. **Aucun verdict de conformité à
`surface.json` n'est imprimé** : le check meurt avant. Le paquet a donc été construit alors que le
même arbre ne passe pas le check wasm — `build` n'est pas une porte de conformité.

## 3. `cargo horizon-mod check <paquet>` — se relit, ne juge pas

```text
ported_minecolonies 0.1.0 (native-mod, format native-1/f1bb66f353cf67f2aa4665293fc75c8d91186fc7/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)
  42051048 bytes, SHA-256 960cb23f12212a67d848bd2ddf52a75c2e0f4bb9a14e70bdb10f39911a726d0c, unsigned
  native source: unsandboxed; not executed by the registry check. Compile and test against the exact pinned Horizon and Mixins revisions before review.
Nightly compatibility: exact-build-only ([[native.loop]]). Pinned to Nightly build f1bb66f353cf67f2aa4665293fc75c8d91186fc7. Rebuild for each Nightly.
```

Le paquet se relit et son sha est recalculé, mais aucun jugement d'API : il n'y a **pas de table
`uses`** dans l'archive (`unzip -l … | grep -ci uses` → 3, tous des chemins de blueprints
« gatehouse… »). La cause est écrite par `build` : `./.horizon` est un **lien symbolique** dans ce
worktree, la source ne peut pas être jugée et le paquet vaut « pour build f1bb66f only ».

## 4. `cargo horizon-mod fits <paquet>` — ne s'applique pas

```text
MineColonies (port, contenu + code) is made for exactly one build (it has a [native.loop] table), so `fits` doesn't apply.
```

**`fits` ne dit rien du plafond de 511 fichiers source** : il refuse de répondre pour un mod natif à
loop. La question du plafond reste donc sans réponse de l'outil (voir §7).

## 5. Le helper natif : embarqué comme source, pas compilé ici

- entrée zip `src/loops/hut_tick.rs` : **7 581** octets, sha256
  `36a8df5bb4e778c17705b2973a381f68338709e3c181e275f72ea536d24da719`, identique à
  `src/loops/hut_tick.rs` de l'arbre (`sha256sum` des deux → même valeur) ;
- **aucun `mod.wasm`** dans le paquet (`grep -ciE 'mod\.wasm$'` → 0) ni dans `target/`
  (`find target -name '*.wasm' | wc -l` → **0**) ;
- `horizon-mod.toml` déclare `[[native.loop]] helper = "src/loops/hut_tick.rs"`.

Réponse : il est **embarqué comme source**, donc compilé par le lanceur, pas par `cargo` ici. C'est
la question laissée ouverte par T-0064 ; elle se lit dans l'archive, pas dans une intention.

## 6. Inventaire mesuré

| mesure | commande | valeur |
|---|---|---|
| fichiers dans le paquet | `python3 -c "import zipfile; … namelist()"` | **12 822** |
| dont `src/` | même | **1 008** |
| dont `data/` | même | **10 853** |
| dont `assets/` | même | **955** |
| racine (`horizon-mod.toml`, `Cargo.toml`, `Cargo.lock`, `README.md`, `LICENSE`, `NOTICE`) | même | **6** |
| fichiers `.rs` dans `src/` | `find src -name '*.rs' \| wc -l` | **1 008** |
| modules dans `src/lib.rs` | `grep -cE '^(pub )?mod '` | **166** (162 `pub mod` + 1 `mod tests;` + 3 blocs `mod …_tests {`) |
| modules fichiers (déclarations `mod x;`) | `grep -cE '^pub mod '` + `grep -cE '^mod [a-z_0-9]+;'` | **163** |

`horizon-mod.toml` embarqué : **1 036** octets, sha256
`ea951bc8f61e1b711b74b19d83069d93c03e12d7a21d1ba6c411de5153a24d95`, identique à celui de la racine.

## 7. Le plafond de 511 fichiers source

Le paquet porte **1 008** `.rs` (1 013 fichiers `source_file()` avec les 5 fichiers racine) : au-dessus
de 511. `PLAFOND_511.md` §0 documente la borne du build épinglé `f1bb66f3` à
`crates/horizon-mod-package/src/manifest.rs:1068` (lecture d'un `.hmod`) et `:1179` (lecture d'un
dossier), relevée à 65 536 par `10e755a8e3`. Conséquence : le paquet que je viens d'écrire est
lisible par l'outil installé (binaire du 23/11 13:17, postérieur à `10e755a8e3` du 23/11 12:48),
mais **pas par l'épinglage** que `horizon-mod.toml` déclare. Ni `fits` ni `check <paquet>` ne le
disent.

**Non mesuré ici** : la reproduction du refus à 511 par un outil construit à `f1bb66f3` (aucun
binaire épinglé sur l'hôte) ; le chiffre vient de `PLAFOND_511.md` §0, pas d'une commande de ce
rapport.

## 8. Ce qui n'a pas pu être mesuré

- `SCENARIO.md` est **absent de l'arbre** : `git ls-tree -r --name-only HEAD | grep -c '^SCENARIO\.md$'`
  → **0**. Le sha que le ticket lui fait réclamer ne peut donc être comparé ; celui du §1 est fourni.
- `SPEC.md` est absent pour la même raison (`… | grep -c '^SPEC\.md$'` → **0**) : le plafond de 511
  n'est pas dans l'arbre, seulement dans `PLAFOND_511.md` et `BUILD.md`.
- La conformité à `surface.json` : `check` échoue (§2) et la table `uses` manque (§3).
- Aucun `cargo horizon-mod check --uses` n'a été lancé (hors des commandes du ticket).

Aucune correction de `src/` n'a été faite : `PAQUET_HMOD.md` est le seul fichier écrit.
