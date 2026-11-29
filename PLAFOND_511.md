# PLAFOND 511 — 684 fichiers source pour 511 places : le dépassement est de 173 (périmé, voir §0)

> ## §0 — Correction du 29/11/2026 : ce document est périmé
>
> Les mesures qui suivent datent du 18/11/2026 (base `e39e9bc`). Elles décrivent un blocage qui
> n'existe plus tel qu'écrit. Ce qui les contredit, mesuré le 29/11/2026 sur
> `/home/zaccou/partage-mc/ported_minecolonies.hmod` (41 966 234 octets, `2026-11-25 18:21`) :
>
> - le paquet contient **1 001** `.rs` sous `src/` et **1 006** fichiers sélectionnés par
>   `source_file()` (1 001 + `Cargo.toml` + `Cargo.lock` + `README.md` + `LICENSE` + `NOTICE`) ;
> - le build épinglé `f1bb66f353cf67f2aa4665293fc75c8d91186fc7` (22/11 14:54, celui de
>   `horizon-mod.toml`) refuse toujours à **511**, sans constante nommée :
>   `crates/horizon-mod-package/src/manifest.rs:1068` (`read_zip`, donc toute lecture d'un `.hmod`)
>   et `:1179` (`directory_files`, donc `Package::pack_directory_with`) ;
> - le relèvement est le commit **`10e755a8e3`** (23/11 12:48, postérieur à l'épinglage : `git
>   merge-base --is-ancestor 10e755a8e3 f1bb66f3` → non). Il écrit
>   `pub const MAX_SOURCE_FILES: usize = crate::content::MAX_FILES;` (`manifest.rs:46`) avec
>   `MAX_FILES = 65_536` (`content.rs:23`), et change la table de
>   `docs/modding/src/reference/manifest.md:255`. Un outil épinglé ne pouvait donc pas produire le
>   paquet du 25/11 : `pack_directory_with` passe par `:1179`, et `write_files` revalide par
>   `read_zip` (`:1288`) ;
> - comptes actuels du port : `find src -name '*.rs' | wc -l` = **1 003** ; **1 008** fichiers
>   `source_file()` (1 003 + `Cargo.toml` + `Cargo.lock` + `README.md` + `LICENSE` + `NOTICE`,
>   règle `source_file()` à `manifest.rs:710-722` au commit `10e755a8e3`) ; **20,5 Mio**. Les 684
>   du 18/11 (681 `.rs`) sont périmés.
>
> **Conséquence** : le plafond mord sur l'épinglage à l'empaquetage **et** à la lecture — réponse 2
> du ticket T-0022. Côté client, seul le chemin natif lit ce `.hmod` : `not_built`
> (`crates/horizon-client/src/game/modding/mods/mod.rs:1434` → `Bundle::read` → `read_zip:1068`)
> l'écarte ; `selection::content_packages_read` lit les candidats mais exclut les natifs
> (`selection.rs:21-22,45-46`), ce n'est pas un chemin de chargement. Le code natif lui-même est
> compilé dans le binaire par le launcher (`docs/modding/src/how-to/native-mods.md:3-6`). Le lecteur
> de paquets du launcher est bien dans l'arbre épinglé : `stage_installed` appelle `Bundle::read`
> (`launcher/src/native_mods.rs:558`, via `horizon-platform` → `mod_package` :
> `launcher/Cargo.toml:55`, `crates/horizon-platform/src/lib.rs:120`), et la borne `read_zip:1068`
> remonte en erreur à `:1069`. Ce qui n'est pas mesuré, c'est la version du launcher **installé** :
> ≥ `10e755a8e3` il lit le paquet, à l'épinglage `stage_installed` le refuse.
>
> Le §4 ci-dessous (« non configurable », lignes `:981` / `:1092`) est exact pour le commit où il a
> été écrit, mais ses numéros de ligne ne sont pas ceux de `f1bb66f3` (1068 / 1179). Le
> raisonnement des §2-§3 (fusion, découpage) n'a plus d'objet : aucun des deux n'est nécessaire avec
> `MAX_SOURCE_FILES = 65_536`.

Dossier de décision. **Aucun fichier de code du port n'est touché ici** : ce document mesure, il ne
corrige pas.

Mesures du 18/11/2026 sur ce dossier (`.`) :

| Ce qui est compté | Valeur | Comment |
| --- | ---: | --- |
| fichiers `.rs` sous `src/` | **681** | `find src -name "*.rs" \| wc -l` |
| fichiers comptés par le chargeur | **684** | règle `source_file()` : `manifest.rs:677-689` — 681 + `Cargo.toml` + `Cargo.lock` + `README.md` (0 `.toml` sous `src/`, pas de `build.rs`) |
| octets de ces fichiers | **14 794 345** (14,1 Mio) | limite **64 Mio** → **22 %** utilisés, ce n'est pas le blocage |
| lignes | 357 649 | `wc -l` |
| modules de premier niveau | 97 | `ls -d src/*/` |
| sous-dossiers dans les modules | 13 | `find src -mindepth 2 -type d` |
| plafond | **511** | `crates/horizon-mod-package/src/manifest.rs:981` |
| dépassement | **173** | 684 − 511 |

## 1. Où sont les fichiers

Classement par nombre de fichiers (les 13 plus gros ; 97 modules au total) :

| Module | fichiers | lignes | Module | fichiers | lignes |
| --- | ---: | ---: | --- | ---: | ---: |
| `ai_work_09` | 31 | 11 582 | `jobs` | 13 | 7 834 |
| `tile_entities` | 17 | 5 756 | `building` | 11 | 6 105 |
| `entity_ai` | 16 | 13 426 | `citizens` | 11 | 6 750 |
| `network` | 16 | 8 822 | `entity_pathfinding` | 11 | 7 575 |
| `util` | 15 | 4 877 | `manager_04` | 11 | 6 331 |
| `game_events` | 14 | 6 563 | `entity_mobs` | 10 | 8 655 |
| | | | `data_listeners` | 10 | 2 932 |

Répartition : **13 modules ≥ 10 fichiers = 186 fichiers (27 %)** ; 71 modules de 5 à 9 fichiers = 446 ;
12 modules de 2 à 4 = 41 ; 1 module d'un fichier. Plus 7 `.rs` à la racine de `src/` (`lib.rs` 385 lignes,
`wiring.rs` 771, `hut.rs` 387, `hire.rs` 293, `tests.rs` 216, `menu.rs` 150, `citizen.rs` 59) et
`src/loops/hut_tick.rs` (61).

## 2. Option A — fusionner : quatre chiffrages, un seul passe, sans marge

Le port est bâti sur **1 fichier = 1 classe Java** : 652 des 681 `.rs` citent un `.java`. Fusionner
veut dire abandonner cette correspondance.

| Variante | Ce qu'on touche | Total obtenu | Verdict |
| --- | --- | ---: | --- |
| A1 « sous-système = sous-dossier existant » | les 6 modules qui ont un sous-dossier (`ai_work_09`, `jobs`, `building`, `citizens`, `entity_pathfinding`, `manager_04`) | **530** | échoue : les 13 sous-dossiers ne font gagner que 154 fichiers |
| A2 « un fichier par famille documentée » (les tableaux « Fichier / Famille » de chaque `mod.rs`, ex. `src/network/mod.rs:9-24`) | les 13 modules ≥ 10 fichiers regroupés en 56 fichiers (6 + 4 + 4 + 6 + 4 + 4 + 4 + 4 + 3 + 4 + 5 + 4 + 4) | **554** | échoue encore |
| A3 « chirurgical » : les 13 modules ≥ 10 fichiers écrasés en **un** fichier chacun | 186 fichiers → 13 | **511** | passe, **marge zéro** : le prochain fichier ajouté casse le build |
| A4 « un fichier par module » | 97 modules → 97 fichiers | **107** | passe largement, mais 97 fichiers monolithiques |

A3 est le chiffre qui tranche : la fusion n'atteint le plafond qu'en écrasant **les 13 plus gros modules
en un seul fichier chacun**, et les fichiers obtenus font **2 932 à 13 426 lignes** — au-dessus du
plafond de 3 000 lignes que le dépôt s'impose déjà (`AGENTS.md` : « a file already above the 3000-line
cap does not grow »). `ai_work_09` deviendrait un fichier de 11 582 lignes.

Ce que la fusion casse, mesuré :

- **le lien 1:1 avec Java** : 652 fichiers sur 681 portent leur `fichier.java:ligne` en tête ; un
  `mod.rs` aggloméré oblige à un commentaire par bloc, et `MANQUANT.md` (98 fichiers, 180 `.md` sous
  `src/`) perd ses références par fichier ;
- **le `git blame`** : 86 commits dans ce dossier ; un écrasement réattribue 186 fichiers à un seul
  commit et efface qui a porté quoi ;
- **la relecture** : la règle du dépôt « small pull requests » devient impossible sur un fichier de
  13 000 lignes.

## 3. Option B — découper en plusieurs `.hmod`

**Deux paquets ne suffisent pas, et c'est mesuré.** Fermeture du cœur cyclique (les 12 modules de la
seule composante fortement connexe de 100 fichiers : `blocks building citizens colony colony_buildings
crafting founding items jobs network persistence research`) plus ses dépendances = **124 fichiers en 16
modules** ; il reste **550 fichiers**, au-dessus de 511. Découper « IA/entités contre le reste »
oblige à recopier **17 modules / 129 fichiers** des deux côtés → 324 + **608** : le second paquet
dépasse toujours.

**Trois paquets, sur la frontière mesurée « interface contre le reste » :**

| Paquet | Contenu | fichiers |
| --- | --- | ---: |
| bibliothèque | `base`, les 16 modules du cœur, plus 6 modules promus parce que les deux autres les appellent (`advancements`, `ai_gather`, `channel`, `commands`, `ui`, `ui_window_14`) | **158** |
| interface | `ui`, `ui_window_01..17`, `client_gui`, `client_model`, `render`, `widgets` | **123** |
| moteur | tout le reste (IA, métiers, managers, événements, entités) | **393** |

Les trois tiennent sous 511, et la somme retombe sur 674 (fichiers de modules) — les 7 `.rs` de tête et
les 3 fichiers racine étant recomptés dans les paquets.

Ce que chaque paquet doit embarquer **en plus**, donc en duplication ou en surface publique :

- son `Cargo.toml`, son `horizon-mod.toml`, et **son propre `impl Hooks`** (aujourd'hui un seul,
  `src/lib.rs`, 385 lignes) — sans compter `wiring.rs`/`hut.rs`/`hire.rs`/`menu.rs` (1 601 lignes) dont
  chaque paquet a besoin de la part qui le concerne ;
- **371 couples (module, item) distincts** à rendre `pub` et réexporter depuis la crate racine de la
  bibliothèque : 131 depuis le paquet interface, 240 depuis le paquet moteur (`crate::<module>::<item>`) ;
- le `[[native.loop]] block_entities.tick` ne peut vivre que dans un paquet : c'est celui qui porte
  `src/loops/hut_tick.rs` et les block entities ; les deux autres ne doivent pas le déclarer.

Le découpage **est** un chemin prévu : `[dependencies]` déclare une dépendance à un autre mod et le
lanceur ajoute une dépendance Cargo de chemin avec l'id du mod pour alias
(`docs/modding/src/concepts/dependencies.md:1-30`), les cycles étant refusés par leur nom.

## 4. Le plafond est-il configurable ? Non. Le wasm y échappe-t-il ? Non plus.

- **Non configurable.** `511` est écrit en dur à deux endroits, sans constante nommée, sans variable
  d'environnement et sans drapeau : `manifest.rs:981` (lecture d'un `.hmod`) et `:1092` (lecture d'un
  dossier). La liste d'usage de l'outil ne connaît que `build [--wasm]`
  (`crates/cargo-horizon-mod/src/main.rs:131`), il n'y a pas d'option « sans les sources ».
- **Il s'applique à tout paquet qui porte des sources**, pas seulement aux mods natifs :
  `manifest.rs:936` entre dans le comptage dès que `has_source()` **ou** qu'une section `[wasm]`
  existe, et `manifest.rs:1058` ne copie les sources que si `has_source()` est vrai.
- **Un mod wasm n'y échappe pas.** `cargo horizon-mod build --wasm` écrit `[wasm]` avec `sha512` et
  `toolchain`, jamais `built_with` (`crates/cargo-horizon-mod/src/wasm.rs:254-255`) ; or `has_source()`
  est faux **seulement** pour un wasm qui déclare `built_with` (`manifest.rs:712-719`). Donc un wasm
  construit par l'outil embarque ses sources et **subit les mêmes 511**. Le seul paquet qui y échappe
  est la forme convertie (`built_with` rempli, aucune source, cf. `docs/modding/src/reference/manifest.md:32`
  et `:81`) : il ne porte qu'un fichier, `mod.wasm`, plafonné à 64 Mio
  (`crates/horizon-mod-package/src/manifest/wasm.rs:5`). Rien dans l'arbre n'écrit `built_with` : c'est
  le convertisseur (Portizon), absent d'ici.
- **Le wasm est de toute façon fermé à ce port** : il déclare `[[native.loop]] block_entities.tick`
  (`horizon-mod.toml:22-27`), et une ligne de boucle est refusée dans un manifeste wasm
  (`manifest.rs:364-368`, la table `[native]` elle-même étant refusée par `:356-360` et `:483-488`).
- **Une incohérence de documentation, à signaler** : le tableau des limites dit « Selected **native**
  source files … 511 files » (`docs/modding/src/reference/manifest.md:234`), alors que le code applique
  la même borne à un wasm construit depuis ses sources (`manifest.rs:936`).

## 5. Recommandation

1. **Ne pas fusionner.** A3 est le seul scénario qui passe et il produit treize fichiers de 3 000 à
   13 000 lignes, contre le plafond du dépôt, en effaçant 652 correspondances Java et 86 commits de
   blame — pour une marge de **zéro** fichier.
2. **Demander la levée du plafond en amont**, c'est le seul chemin qui ne coûte rien : le paquet fait
   14,1 Mio de source pour 64 Mio autorisés, et la limite de 511 est un nombre d'entrées, pas un coût
   mesuré.
3. **Si la réponse est non, découper en trois** sur la frontière du §3 (158 / 123 / 393), qui garde les
   681 fichiers intacts et donc la traçabilité Java. Coût réel : un `impl Hooks` et un `horizon-mod.toml`
   par paquet et 371 couples (module, item) à réexporter.

## 6. La question exacte à poser en amont

> `crates/horizon-mod-package/src/manifest.rs:981` refuse un paquet dès 512 fichiers de source, alors que
> le tableau des limites parle de « selected **native** source files »
> (`docs/modding/src/reference/manifest.md:234`) et que le même comptage s'applique à un wasm construit
> par `cargo horizon-mod build --wasm`, puisque l'outil n'écrit jamais `built_with`
> (`crates/cargo-horizon-mod/src/wasm.rs:254-255`) et que `has_source()` ne l'exclut que dans ce cas
> (`manifest.rs:712-719`). Un mod natif de 684 fichiers source (dont 681 `.rs`) pour 14,1 Mio — très
> loin des 64 Mio — est donc refusé. **Le 511 est-il un plafond de conception (512 entrées dans un zip étant un choix de
> format) ou un substitut au coût de compilation ?** S'il est un substitut, peut-il être relevé, ou lu
> dans le manifeste (par exemple `max_source_files`), pour un mod dont le total de source reste sous
> 64 Mio ? Et un paquet wasm doit-il vraiment embarquer ses sources quand
> `docs/modding/src/reference/manifest.md:32` décrit `built_with` comme la forme « sans source » ?
