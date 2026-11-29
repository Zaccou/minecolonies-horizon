# BUILD — les commandes exactes, et ce qu'elles exigent

Ce paquet est un **mod de code wasm** : il grandit le paquet de contenu existant (`id =
ported_minecolonies`, `namespaces = ["minecolonies"]`), donc les 326 blueprints gardent le
namespace `minecolonies`. Rien ici ne se compile dans le conteneur d'écriture (ni réseau, ni cible
wasm, ni `surface.json` du SDK épinglé) : **ces commandes se lancent sur l'hôte.**

Tout part du dossier du paquet :

```sh
cd ~/opencode-server/workspace/port-minecolonies
```

## 1. Construire le wasm et le paquet

```sh
cargo horizon-mod build
```

**Pas `--wasm`** : le manifeste porte une section `[native]`, donc le paquet est un mod **natif** et
`--wasm` est refuse (`error: ... native mod in wasm group`). Le 18/11/2026 la commande de ce fichier
etait fausse ; elle est corrigee ici.

**Ce que le chargeur exige** (`crates/horizon-mod-package/src/manifest.rs`), daté puce par puce :
- **chemins** : chaque segment en `[a-z0-9_.-]` — pas d'espace, pas d'apostrophe, **pas de majuscule**
  (`content.rs::check_path`) ; 18 fichiers de blueprints et de structures ont ete renommes pour ca
  (mesure du 18/11/2026) ;
- **contenu** : 65 536 fichiers, 512 Mio au total, 16 Mio par fichier (`content.rs:22-24`, identique
  sur `f1bb66f3`) ;
- **source native** : le build épinglé `f1bb66f3` (22/11 14:54) borne à **511 fichiers** en dur
  (`manifest.rs:1068`, lecture d'un `.hmod`, et `:1179`, lecture d'un dossier), pour 64 Mio. Il mord à
  l'**empaquetage** (`pack_directory_with` → `directory_files`) **et** à la **lecture** (`read_zip`,
  appelé par `Package::read`) : le `.hmod` du 25/11 (1 006 fichiers source, 1 001 `.rs`) n'a donc pu
  être écrit que par un outil ≥ `10e755a8e3` (23/11), qui relève la borne à 65 536
  (`MAX_SOURCE_FILES = crate::content::MAX_FILES`, `manifest.rs:46` ; `content.rs:23`), et il n'est pas
  lisible par l'épinglage. Le port en a aujourd'hui **1 003** `.rs` / **1 008** fichiers source
  (20,5 Mio) : voir `PLAFOND_511.md` §0 ;
- `data/minecolonies/structure/` (19 488 fichiers, **1,9 Gio**, genere localement) est ignore par git et
  **doit rester hors du paquet** : il a ete deplace en `~/wsgp/structure-hors-paquet/`.

- Construit la crate avec la toolchain épinglée (installée par rustup au premier lancement, avec
  `rust-src`), **écrit `mod.wasm`** à côté de `horizon-mod.toml`, **écrit la section `[wasm]`**
  (`sha512`, `toolchain`) et produit `target/horizon-mod/ported_minecolonies.hmod`.
  Ne jamais écrire `[wasm]` à la main.
- Échoue si la crate déclare son propre `#[global_allocator]` : celui de `mod_api` prend la main.
- Références : `docs/modding/src/how-to/wasm-mods.md:50-58` (build), `:68` (pas de table
  `[native]`), `crates/cargo-horizon-mod/src/main.rs:95-102`.

## 2. Vérifier la surface d'API (la porte qui compte ici)

```sh
cargo horizon-mod check
cargo horizon-mod check --uses      # la même chose, plus chaque item d'API utilisé et la ligne qui l'amène
```

- Sans argument, `check` travaille sur le **dossier** : `cargo check` pour l'hôte **et** pour
  `wasm32-unknown-unknown`, les règles du paquet, puis la table des uses contre la surface du build
  épinglé (`crates/cargo-horizon-mod/src/sdk_cmds.rs:512-542`).
- Il lit `surface.json` du build épinglé dans `.horizon/sdk/`, **ou le télécharge**
  (`crates/cargo-horizon-mod/src/sdk_fetch.rs:23-33`, `:204-206`). Sur une machine sans réseau, il
  faut donc un `.horizon/sdk/` déjà en cache.
- Attendu pour cette tranche : **aucun item d'API nouvelle**. `cargo horizon-mod sdk diff <a> <b>`
  entre le build épinglé et celui d'avant doit rendre une liste vide
  (`docs/modding/src/reference/sdk/02-surface.md:60-62`). Si une note
  `crates/horizon-mod-vocab/changes/*.toml` devenait nécessaire, c'est que la tranche a touché
  l'API : elle ne doit pas.

## 3. Ce que le SDK doit être, et d'où il vient

| | |
|---|---|
| Build épinglé | `1151e8d700ed05f5168f9b398406cbd332c62f40` — le commit que `TRANCHE.md` a mesuré (`horizon-f` @ 15/11/2026). Il est écrit dans `Cargo.toml`, sous `[package.metadata.horizon] sdk` |
| Où il atterrit | `.horizon/sdk/api/crates/horizon-mod-api` — c'est **exactement** le chemin que `Cargo.toml` donne à `horizon-mod-api`, et c'est la commande `cargo horizon-mod` qui le remplit (`crates/cargo-horizon-mod/src/sdk_fetch.rs:1-6`, `crates/cargo-horizon-mod/src/main.rs:317-320`) |
| Sans réseau, ou miroir | `HORIZON_SDK_BASE=<url ou dossier>` remplace la base des releases (`sdk_fetch.rs:204-206`) |
| Clés de confiance | `HORIZON_SDK_TRUSTED_KEY` n'est lu que par un binaire en `debug-assertions` (`sdk_fetch.rs:190-201`) ; une release vérifie avec ses clés, point |
| Version de manifeste | `api = "0.2"` (déjà dans `horizon-mod.toml`) |

`surface.json` n'est **pas** à fournir : il vient avec le SDK. Si `check` échoue faute de
`.horizon/sdk/`, ce n'est pas un problème de code, c'est le SDK qui n'a pas été récupéré.

## 4. `cargo horizon-mod run` ne servira pas

Il **refuse** un mod de code (`crates/cargo-horizon-mod/src/main.rs:482-486`) : un mod de code
passe par le launcher (`horizon-launcher`, ou le jeu avec `--dev-mod <dossier>` pour un paquet wasm).
Pour cette tranche, le chemin de test réel est un monde de test du jeu, pas `run`.

## 5. Les tests unitaires, sans SDK et sans réseau

Les tests de `src/tests.rs` tournent sur la **cible hôte** et ne demandent ni wasm ni SDK : la même
source compile sur l'hôte, c'est le contrat des mods (`docs/modding/src/how-to/wasm-mods.md:3-6`).
Ils n'utilisent pas `mod_api::testing` (voir l'en-tête de `src/tests.rs` pour pourquoi), donc
aucune feature à activer.

Il faut seulement que la dépendance pointe sur une arborescence d'API réelle. Le temps d'un
`cargo test`, sur l'hôte où `horizon-f` est présent :

```sh
cd ~/opencode-server/workspace/port-minecolonies
cp Cargo.toml /tmp/Cargo.toml.sdk                                        # pour revenir
sed -i 's|\.horizon/sdk/api/crates/horizon-mod-api|../horizon-f/crates/horizon-mod-api|' Cargo.toml
cargo test --lib
cp /tmp/Cargo.toml.sdk Cargo.toml                                        # remettre le chemin du SDK
```

`../horizon-f/crates/horizon-mod-api` est un paquet d'un **autre** workspace : c'est permis, cargo
résout `edition.workspace` / `[lints] workspace` depuis le `Cargo.toml` de `horizon-f` lui-même.
Si l'arbre d'API est ailleurs chez toi (`~/horizon`), mets ce chemin-là.

## 6. Ce qui ne peut pas être vérifié sans lancer le jeu

Écrit dans `BUILD.md` plutôt que promis ailleurs :

1. **Le menu s'ouvre** quand on clique sur la hut. Le chemin est celui du moteur, pas du mod
   (voir `src/menu.rs`) ; il faut un vrai client pour voir l'écran 3x3 et cliquer dedans.
2. **Le citoyen obéit** : le type de contenu hérite du `wandering_trader`, donc ses goals sont
   ceux du template ; c'est `entity_join_level` qui les retire, et seul un vrai `GoalSelector` +
   `PathNavigation` dit si la marche tient.
3. **Le compound survit** à `/save-all`, fermeture, réouverture (`/data get block`).
4. **Le coût par tick est nul** : vrai par construction (aucun hook de tick), mais c'est une
   mesure à prendre, pas une affirmation.
