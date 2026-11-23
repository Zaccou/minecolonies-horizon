# PLAN DE DÉCOUPAGE — 684 entrées pour 511 places, en trois paquets

Dossier de plan. **Aucun fichier de code n'est déplacé, aucun `cargo`, aucun commit.** Ce document
mesure, décide une frontière, et donne l'ordre des étapes avec ce que chacune casse.

Mesures faites le **18/11/2026** sur `.` (`/home/zaccou/opencode-server/workspace/port-minecolonies`).
Le dossier bouge sous la mesure : d'autres agents écrivent en même temps (`entity_mobs` a gagné un
fichier entre le relevé de `PLAFOND_511.md` et le mien, `ai_work_03` a gagné 352 lignes). Tous les
totaux ci-dessous sont donc **recomptés**, jamais repris, et datés.

---

## 0. Ce que ce plan corrige dans `PLAFOND_511.md`

Trois prémisses du document ne tiennent pas à la mesure. Je les corrige ici, et la frontière du §2 en
découle.

### 0.1 La frontière du §3 n'est pas acyclique — trois cycles réels

Le document présente 158 / 123 / 393 comme une frontière. Mesuré sur les références `crate::<module>`
**hors commentaires**, cette frontière produit trois dépendances croisées, dont deux de code pur :

| Cycle | Sites (hors commentaires) | Ce qui le crée |
| --- | ---: | --- |
| bibliothèque → interface | **16** | `ui_window_14` (promu dans la bibliothèque) importe `ui_window_13::quest_log` et `ui_window_13::refusal` — `src/ui_window_14/mod.rs:97-98,273,279-283,299,303,373,384,392`, `quest.rs:51-53,446` |
| bibliothèque → moteur | **12** lignes de `lib.rs` (dont 2 de test) | `:253-256` et `:286-287` (`register` : l'attribut `mc_mob_damage` et les 36 lignes d'attribut lisent `entity_mobs::spawn` / `entity_mobs::constants`), `:356` (`finalize_spawn` → `entity_mobs::spawn::finalize`), `:371,377` (test) |
| bibliothèque → moteur | **46** | `ai_gather` (promu) est écrit **sur** `ai` : `facts.rs:34-35`, `state.rs:25`, `mod.rs:77-81`, et un `use` par métier (`farmer.rs:49-50`, `fisherman.rs:37`, `lumberjack.rs:43`, `miner.rs:51`) |
| moteur → interface | **2** | `src/manager_04/connections.rs:75-76` (`use crate::ui_window_14::alliance::{EventKind, Status}` et `Refusal as Ui14`) |

Aucun cycle n'est fatal en soi — mais `[dependencies]` **refuse les cycles par leur nom**
(`docs/modding/src/concepts/dependencies.md`, section *Dependencies between mods*), donc une frontière
cyclique n'est pas un découpage : c'est trois paquets qui ne peuvent pas se charger.

**La correction qui rend la frontière acyclique coûte trois déplacements de classification** (aucun
fichier ne change de contenu) :

1. `ai_gather` (8 fichiers) passe du paquet bibliothèque au paquet moteur — c'est `ai` qui le tire, et
   seul le moteur appelle `ai_gather` (`ai_work_03`, `05`, `07`, `08`, `09`, `10`, `11`).
2. `ui_window_13` (6 fichiers) passe de l'interface à la bibliothèque — `ui_window_14` en a besoin, et
   `ui_window_16`/`client_gui` aussi (`ui_window_16/stats.rs:52-59`, `:672`).
3. `harness` (6 fichiers) passe du moteur à la bibliothèque — c'est le faux hôte des tests, et
   `hire.rs:194`, `menu.rs`, `hut.rs:345`, `wiring.rs:446,704,737` s'en servent depuis la racine ;
   le laisser dans le moteur créerait un cycle bibliothèque → moteur de plus.

Après quoi il ne reste que `interface → bibliothèque` et `moteur → bibliothèque`, plus les **sites
résiduels** nommés au §6 : trois `crate::` (tous dans des tests) et les onze lignes de `lib.rs` qui
nomment `entity_mobs` sans préfixe — à la racine de crate, `crate::` est facultatif, et c'est ce qui
rend le `register` inséparable du moteur tant qu'il déclare l'attribut.

### 0.2 Deux paquets ne peuvent pas revendiquer `minecolonies`

`horizon-mod.toml:14` déclare `namespaces = ["minecolonies"]`, pour que les blocs restent
`minecolonies:<nom>` et que les 326 blueprints livrés continuent de résoudre. Or deux mods qui
revendiquent le même namespace **ne peuvent pas être installés ensemble** :

- `crates/horizon-mod-package/src/content.rs:920-928` — `clash(a, b)` rend « mods {a} and {b} both use
  the namespace {shared}; turn one of them off » ;
- `crates/horizon-client/src/mod_content.rs:929` — `accept_mod` l'appelle sur chaque mod déjà accepté,
  et `content.namespaces` inclut le namespace du `id` plus ceux du manifeste
  (`content.rs:991`, `manifest.rs:667-668`).

Donc **un seul paquet peut lister `minecolonies`**. Conséquence directe, à trancher au §3.2 :
`registrar.declare_attribute("minecolonies:mc_mob_damage", …)` (`src/lib.rs:253`, depuis
`api/entity/mobs/RaiderMobUtils.java:45`) et le type de block entity `minecolonies:hut`
(`src/hut.rs:29`) ne peuvent pas vivre dans deux paquets différents.

### 0.3 Les 371 couples ne sont pas un travail de visibilité

Le document dit « 371 couples (module, item) à rendre `pub` ». Mesuré :

- **`pub(crate)` : 65 occurrences dans tout `src/`, et zéro item `pub(crate)` atteint par un autre
  paquet** — les 65 sont des aides internes à un module (ex. `crafting/mod.rs:217-330`,
  `commands/rules.rs:173`, `ai_work_*/mod.rs::add_target`) ;
- **74 sous-modules privés** (`mod x;` non `pub`) dans 27 modules, et **zéro traversé par un autre
  paquet** : chacun est réexporté par `pub use` à la racine de son module (`building/mod.rs:50`
  `pub use kind::Kind;`, `citizens/mod.rs:66-73`, `persistence/mod.rs`…). Les seules mentions d'un
  chemin privé (`crate::citizens::state`, `crate::structures::place`) sont dans des commentaires.

Autrement dit : **rien à rendre `pub`**. Les 371 couples sont un compte de **réécritures de chemins**
(`crate::X` → `<crate>::X`) dans les paquets dépendants, ce qui est mécanique — et beaucoup moins cher
que ce que le document annonce. Le §4 donne la liste et le chiffre refait.

---

## 1. Mesures refaites

| Ce qui est compté | `PLAFOND_511.md` | **Ce plan** | Comment |
| --- | ---: | ---: | --- |
| fichiers `.rs` sous `src/` | 681 | **682** | `find src -name '*.rs' \| wc -l` |
| entrées comptées par le chargeur | 684 | **684** | règle `source_file()` : `crates/horizon-mod-package/src/manifest.rs:676-689` — 682 + `Cargo.toml` + `Cargo.lock` + `README.md` |
| lignes | 357 649 | **358 722** | `find src -name '*.rs' -exec cat {} + \| wc -l` |
| octets | 14 794 345 | **14 840 059** (14,15 Mio) | `find src -name '*.rs' -exec cat {} + \| wc -c` ; limite **64 Mio** (`manifest.rs:981`) → 22 % |
| modules de premier niveau | 97 dossiers | **97 dossiers + 7 `.rs` racine** | `ls -d src/*/` |
| sous-dossiers | 13 | **13** | `find src -mindepth 2 -type d` |
| plafond | 511 | **511** | `crates/horizon-mod-package/src/manifest.rs:981` |
| contenu (`data/` + `assets/`) | non mesuré | **11 794 fichiers, 65,4 Mio** | limites distinctes : `content.rs:22` 65 536 fichiers, `:24` 512 Mio |

**Le cœur du §3 se vérifie exactement.** Les 12 modules de la composante fortement connexe citée
(`blocks building citizens colony colony_buildings crafting founding items jobs network persistence
research`) font **100 fichiers**, et la fermeture que le document chiffre à « 124 fichiers en 16
modules » se reproduit avec **`inventory` (5), `requests` (5), `blueprint` (7), `base` (7)** :
100 + 24 = **124**. Le compte est bon, les quatre modules ne sont simplement pas nommés dans le
document.

Deux chiffres du document sont périmés, pas faux : `entity_mobs` est passé de 10 à 11 fichiers
(8 655 → 9 380 lignes) et `ai_work_03` de 3 990 à 4 342 lignes — d'autres agents écrivent.

---

## 2. La frontière corrigée : listes exactes

Chaque module nommé ci-dessous est le dossier `src/<module>/` du paquet actuel ; les compteurs sont
`find src/<module> -name '*.rs' | wc -l`, module par module, et les totaux sont refaits au §2.4.

### 2.1 Paquet **bibliothèque** — 23 modules + 6 `.rs` racine + `lib.rs` = **169 fichiers**

C'est le cœur du §3 plus `harness`, `ui_window_13`, `ui_window_14` (les trois corrections du §0.1),
et les fichiers racine `hut.rs` / `hire.rs` / `menu.rs` / `wiring.rs` / `citizen.rs` / `tests.rs`
(voir §3.4 pour la justification).

| module | fichiers | lignes |
| --- | ---: | ---: |
| `advancements` | 6 | 1 880 |
| `base` | 7 | 1 965 |
| `blocks` | 5 | 3 720 |
| `blueprint` | 7 | 4 395 |
| `building` | 11 | 6 105 |
| `channel` | 4 | 1 994 |
| `citizens` | 11 | 6 750 |
| `colony` | 5 | 1 926 |
| `colony_buildings` | 7 | 6 110 |
| `commands` | 8 | 6 525 |
| `crafting` | 8 | 4 084 |
| `founding` | 6 | 1 615 |
| `harness` | 6 | 991 |
| `inventory` | 5 | 1 346 |
| `items` | 5 | 4 233 |
| `jobs` | 13 | 7 834 |
| `network` | 16 | 8 822 |
| `persistence` | 5 | 3 168 |
| `requests` | 5 | 1 381 |
| `research` | 8 | 4 595 |
| `ui` | 5 | 2 454 |
| `ui_window_13` | 6 | 2 106 |
| `ui_window_14` | 3 | 2 234 |
| **total modules** | **162** | **86 233** |
| `src/citizen.rs` | 1 | 59 |
| `src/hire.rs` | 1 | 293 |
| `src/hut.rs` | 1 | 387 |
| `src/menu.rs` | 1 | 150 |
| `src/wiring.rs` | 1 | 771 |
| `src/tests.rs` | 1 | 216 |
| `src/lib.rs` (racine de crate) | 1 | 385 |
| **total paquet** | **169** | **88 494** |

Vérification :

```sh
find src/advancements src/base src/blocks src/blueprint src/building src/channel \
     src/citizens src/colony src/colony_buildings src/commands src/crafting src/founding \
     src/harness src/inventory src/items src/jobs src/network src/persistence \
     src/requests src/research src/ui src/ui_window_13 src/ui_window_14 -name '*.rs' | wc -l
# 162
ls src/citizen.rs src/hire.rs src/hut.rs src/menu.rs src/wiring.rs src/tests.rs src/lib.rs | wc -l
# 7   →  169, et le chargeur compte 169 + Cargo.toml + Cargo.lock + README.md = 172
```

### 2.2 Paquet **interface** — 19 modules = **117 fichiers**

| module | fichiers | lignes |
| --- | ---: | ---: |
| `client_gui` | 5 | 3 611 |
| `client_model` | 6 | 5 588 |
| `render` | 7 | 3 784 |
| `ui_window_01` | 5 | 2 219 |
| `ui_window_02` | 6 | 2 049 |
| `ui_window_03` | 6 | 2 375 |
| `ui_window_04` | 6 | 1 898 |
| `ui_window_05` | 7 | 2 258 |
| `ui_window_06` | 6 | 2 491 |
| `ui_window_07` | 6 | 2 474 |
| `ui_window_08` | 6 | 2 108 |
| `ui_window_09` | 7 | 2 983 |
| `ui_window_10` | 6 | 2 018 |
| `ui_window_11` | 6 | 2 657 |
| `ui_window_12` | 6 | 3 292 |
| `ui_window_15` | 8 | 2 795 |
| `ui_window_16` | 6 | 3 074 |
| `ui_window_17` | 7 | 2 449 |
| `widgets` | 5 | 2 807 |
| **total** | **117** | **52 930** |

```sh
find src/ui_window_0[1-9] src/ui_window_1[0-2] src/ui_window_1[5-7] \
     src/client_gui src/client_model src/render src/widgets -name '*.rs' | wc -l
# 117   → 117 + 3 = 120 comptées par le chargeur
```

`ui_window_13` et `ui_window_14` **ne sont pas** dans cette liste, contrairement au tableau du §3 : ils
sont dans la bibliothèque (§0.1). C'est ce qui fait 123 → 117.

### 2.3 Paquet **moteur** — 55 modules = **396 fichiers**

Tout le reste : IA, métiers, managers, événements, entités, et le fichier de boucle natif.

| module | fichiers | lignes |
| --- | ---: | ---: |
| `ai` | 7 | 6 608 |
| `ai_build` | 6 | 4 981 |
| `ai_gather` | 8 | 6 423 |
| `ai_work_01` | 8 | 5 488 |
| `ai_work_02` | 6 | 4 890 |
| `ai_work_03` | 6 | 4 342 |
| `ai_work_04` | 7 | 3 819 |
| `ai_work_05` | 6 | 3 615 |
| `ai_work_06` | 6 | 3 561 |
| `ai_work_07` | 7 | 5 094 |
| `ai_work_08` | 6 | 3 791 |
| `ai_work_09` | 31 | 11 582 |
| `ai_work_10` | 7 | 4 450 |
| `ai_work_11` | 7 | 4 894 |
| `ai_work_12` | 7 | 5 578 |
| `colony_requests` | 7 | 4 699 |
| `colony_world` | 7 | 1 902 |
| `compat` | 3 | 1 285 |
| `compatibility` | 4 | 3 040 |
| `crafter_recipes` | 4 | 2 385 |
| `data_listeners` | 10 | 2 932 |
| `entity` | 9 | 4 219 |
| `entity_ai` | 16 | 13 426 |
| `entity_mobs` | 11 | 9 380 |
| `entity_pathfinding` | 11 | 7 575 |
| `events` | 7 | 2 491 |
| `game_events` | 14 | 6 563 |
| `generation` | 8 | 4 307 |
| `hook_placed` | 3 | 1 238 |
| `loops` | 1 | 61 |
| `manager` | 6 | 2 673 |
| `manager_01` | 4 | 1 379 |
| `manager_02` | 6 | 2 668 |
| `manager_03` | 5 | 3 572 |
| `manager_04` | 11 | 6 331 |
| `manager_05` | 6 | 3 447 |
| `manager_06` | 5 | 2 892 |
| `manager_07` | 9 | 4 317 |
| `manager_08` | 5 | 2 353 |
| `manager_09` | 5 | 1 996 |
| `network_messages` | 6 | 3 278 |
| `pathfinding` | 6 | 2 229 |
| `placement` | 5 | 2 912 |
| `quests` | 7 | 5 778 |
| `recipes_content` | 4 | 2 051 |
| `recipes_custom` | 3 | 687 |
| `structures` | 5 | 2 830 |
| `tile_entities` | 17 | 5 756 |
| `util` | 15 | 4 877 |
| `wire_click` | 3 | 1 324 |
| `wire_commands` | 3 | 1 109 |
| `wire_founding` | 5 | 2 039 |
| `wire_persistence` | 3 | 1 575 |
| `wire_tick` | 7 | 1 884 |
| `worldgen` | 5 | 2 722 |
| **total** | **396** | **217 298** |

`src/loops/hut_tick.rs` est dans ce compte (1 fichier) et **n'est pas un module Rust** : aucun
`mod loops;` n'existe dans `src/lib.rs` — le fichier n'est compilé nulle part dans la crate du mod, il
est injecté dans celle du jeu par `[[native.loop]] helper` (`horizon-mod.toml:22-27`). C'est ce qui
rend le §3.3 décisif.

### 2.4 Contrôle arithmétique

```
169 (bibliothèque) + 117 (interface) + 396 (moteur) = 682 .rs
682 + Cargo.toml + Cargo.lock + README.md                     = 684 entrées
```

Les trois paquets sont sous 511 avec de la marge : **172 / 120 / 400** entrées comptées. Le moteur est
le plus serré (400/511, 111 de marge) mais c'est lui qui grossira — 55 modules et 217 298 lignes, dont
`ai_work_09` à lui seul 31 fichiers.

---

## 3. Ce que chaque paquet doit embarquer

### 3.1 `Cargo.toml` — trois fichiers, même squelette

Contenu actuel (`Cargo.toml`, 19 lignes) recopié tel quel, avec un `name` distinct :

```toml
[package]
name = "ported-minecolonies"          # → "ported-minecolonies-ui" / "ported-minecolonies-moteur"
version = "0.1.0"                     # les trois bougent ENSEMBLE (voir plus bas)
edition = "2024"
publish = false
license = "GPL-3.0-or-later"

[dependencies]
horizon-mod-api = { path = ".horizon/sdk/api/crates/horizon-mod-api" }

[package.metadata.horizon]
sdk = "4dc6455d4a6773224792eb1f121a9b939dff3170"
```

Trois points qui ne se devinent pas :

- **le `sdk` doit être identique dans les trois** (même commit SDK), sinon chaque paquet est compilé
  contre une autre API ;
- **chaque paquet refait son `.horizon/sdk/`** : `cargo horizon-mod` récupère l'API par projet
  (`crates/cargo-horizon-mod/src/sdk_fetch.rs:1-6`). Trois copies du SDK sur disque, pas une ;
- **la dépendance vers la bibliothèque n'est pas encore écrite** — c'est le seul point mécanique que
  je n'ai pas pu trancher sans compiler, voir §7.1.

La version doit être **la même dans les trois `horizon-mod.toml`** : la contrainte `[dependencies]` est
comparée à la `version` du manifeste, pas à celle du paquet Cargo
(`docs/modding/src/concepts/dependencies.md`).

### 3.2 `horizon-mod.toml` — un par paquet

| Champ | bibliothèque | interface | moteur |
| --- | --- | --- | --- |
| `id` | `ported_minecolonies` | `ported_minecolonies_ui` | `ported_minecolonies_moteur` |
| `version` | `0.1.0` | `0.1.0` | `0.1.0` |
| `api` | `"0.2"` | `"0.2"` | `"0.2"` |
| `side` | `both` | `both` (voir §7.2) | `both` |
| `capabilities` | `["registries"]` | `[]` ou `["registries"]` | `["registries"]` |
| **`namespaces`** | **`["minecolonies"]`** | **absent** | **absent** |
| `[native] game/horizon/mixins` | identiques dans les trois | identiques | identiques |
| `[[native.loop]]` | **absent** | **absent** | **`hut-tick` (voir §3.3)** |
| `data/` + `assets/` | **tout (11 794 fichiers)** | rien | rien |

Le `namespaces` est le point dur du §0.2. Deux issues, à trancher avant l'étape 1 :

- **(A) recommandée — la bibliothèque garde tout.** Elle possède `minecolonies`, elle déclare l'attribut
  `minecolonies:mc_mob_damage` et les 36 lignes d'attribut dans son `register`, et elle porte le type
  de block entity `minecolonies:hut`. Le moteur et l'interface ne déclarent **rien** dans ce namespace.
  Coût : les trois nombres de l'attribut (`2.0`, `1.0`, `20`, `api/entity/mobs/RaiderMobUtils.java:45`)
  sortent de `entity_mobs::constants` et deviennent une table de la bibliothèque que le moteur réutilise
  (`entity_mobs::spawn` la lit déjà) ; sinon la bibliothèque dépend du moteur et le cycle revient.
- **(B) — l'attribut change de namespace.** Le moteur le déclare dans le sien
  (`ported_minecolonies_moteur:mc_mob_damage`). Il faut alors que `entity_mobs::spawn::ATTR_MOB_ATTACK_DAMAGE`
  et les 36 `declare_entity_attributes` nomment le même identifiant : c'est une divergence assumée du
  Java, à écrire au-dessus de la ligne. Rien dans le contenu ne le nomme (les 36 fichiers
  `data/minecolonies/horizon/entity_type/*.json` ne portent aucun attribut, `src/lib.rs:277`),
  donc la (B) est techniquement possible ; mais elle renomme un identifiant que Java écrit
  `minecolonies:mc_mob_damage`.

Rappel du code : `owned_declaration_id` refuse un identifiant dont le namespace n'est pas possédé
(`crates/horizon-mod-vocab/src/parts/owned_namespaces.rs:23-40`), et `owns_namespace` n'accepte que le
namespace du `id` ou ceux du manifeste (`:4-9`).

### 3.3 `impl Hooks` — un par paquet, et la boucle dans un seul

Aucune invention nécessaire : le trait généré donne un corps par défaut à **tous** les hooks
(`.horizon/sdk/api/crates/horizon-mod-vocab/generated/mod_api_generated.rs:1671` pour `register`,
`:1809` pour `register_commands`), et `#[horizon_mod]` construit la liste d'abonnement **à partir des
méthodes réellement écrites** (`horizon-mod-api-macros/src/lib.rs:212-227`). Un `impl Hooks` vide
n'abonne donc rien : c'est légal et c'est l'état de l'interface aujourd'hui.

| Hook | Aujourd'hui (`src/lib.rs`) | bibliothèque | moteur | interface |
| --- | --- | --- | --- | --- |
| `register` | `:229-301` | type de block entity + `block_entity_part(hut::Hut)` + `block_key` + `block_container` (`:291-300`) et, en (A), l'attribut + les 36 lignes (`:253-289`) | rien aujourd'hui ; accueillera `registrar.item_part(&town_hall, wire_founding::hook::Placed)` quand la pose d'hôtel de ville sera branchée (`src/wire_founding/hook.rs:48-52`) | — |
| `right_click_block` | `:305` → `menu::right_click_block` | ✅ | — | — |
| `register_commands` | `:313-316` → `hire::` + `wiring::` | ✅ | — | — |
| `run_mod_command` | `:319-329` → `hire::run` puis `wiring::run` | ✅ | — | — |
| `entity_join_level` | `:335-342` → `citizen::join` | ✅ | — | — |
| `finalize_spawn` | `:356` → `entity_mobs::spawn::finalize` | — | ✅ | — |
| `block_entity_ticks` | **pas un hook Hooks** : méthode du `BlockEntityPart` (`src/hut.rs:102-106`) | ✅ **obligatoirement** | — | — |

Le tableau se lit comme une contrainte, pas comme un choix : `register` **ne peut pas** être d'un seul
bloc. Le type de block entity appartient à qui possède `minecolonies` (la bibliothèque) ; `finalize_spawn`
appartient à `entity_mobs` (le moteur) ; et `block_entity_ticks` doit rester dans le paquet qui déclare
le type, sinon le jeu ne met jamais le block entity dans la liste que la boucle parcourt
(`crates/horizon-client/src/game/blocks/block_entity_ticks.rs:560-607`, `native_ticks` à `:602`).

**La boucle `block_entities.tick` :**

```toml
# horizon-mod.toml DU MOTEUR uniquement
[[native.loop]]
id = "hut-tick"
loop = "block_entities.tick"
helper = "src/loops/hut_tick.rs"
with = "HutTick"
priority = 20
```

Elle va au moteur parce que son `helper` appelle `tile_entities::rule_for` et `tile_entities::tick`
(`src/loops/hut_tick.rs`, corps de `before`), qui sont des modules du moteur ; la bibliothèque ne peut
pas la porter sans dépendre du moteur, et le cycle revient. Le helper appelle donc **deux** crates :
`<moteur>::tile_entities::{rule_for, tick, DEFAULT_DRAW, Outcome}` et
`<bibliothèque>::hut::{note_mod_tick, MOD_TICKS}`. Les deux autres manifestes ne déclarent **aucune**
ligne de boucle : une deuxième déclaration du même `id` est un doublon, et `block_entities.tick` dans
deux paquets ferait router chaque tick deux fois.

`hut::MOD_TICKS` / `hut::note_mod_tick` (`src/hut.rs:375-387`) n'ont qu'un seul lecteur : le helper.
Les laisser dans la bibliothèque coûte un appel `<biblio>::hut::note_mod_tick` depuis le moteur ; les
déplacer dans `tile_entities` les met avec la boucle. Aucun test ne lit `hut::mod_ticks()` (mesuré).
Je recommande de les déplacer au moment de l'étape 2 — 8 lignes, zéro dépendance.

### 3.4 `wiring.rs` / `hut.rs` / `hire.rs` / `menu.rs` — la part de chacun, fonction par fonction

En une ligne par paquet :

| paquet | part des quatre fichiers racine dont il a besoin |
| --- | --- |
| bibliothèque | **tout** : `hut` en entier (Part + `block_entity_ticks` + `container` + `State`), `wiring` en entier (les deux portes de hook + `KEY_RECORD`/`colony_of`/`write_colony` + `impl World`), `hire` en entier (les deux portes seulement sont publiques), `menu::right_click_block` |
| moteur | `wiring::{KEY_RECORD, colony_of, write_colony}` — et `hut::{BLOCK_ID, TYPE_ID, State, state_of, colony_of, position, position_in, facing_offset, with_colony, with_hired, initial_data, KEY_COLONY, KEY_LEVEL, KEY_MAIN}` pour `tile_entities`/`wire_*` |
| interface | **rien** de ces quatre fichiers : aucune référence de code, seulement des commentaires (`ui/field.rs:116`, `ui_window_03/decoration.rs:74`) |

Ces quatre fichiers plus `citizen.rs` vont **tous dans la bibliothèque**, et c'est mesuré, pas supposé :
leurs dépendances de code (hors tests) sont toutes déjà dans la bibliothèque.

| fichier | dépendances de code réelles | conclusion |
| --- | --- | --- |
| `wiring.rs` (771 l.) | `crate::colony::Colony` `:47`, `crate::colony::permissions` `:46`, `crate::commands::reply` `:445` | bibliothèque ; `harness::{Call, FakeHost}` `:446,704,737` sont **dans `mod tests`** (`:442`) |
| `hut.rs` (387 l.) | aucune hors `mod_api` ; `crate::harness::FakeHost` `:345` et `crate::tile_entities::barrel::TYPE_ID` `:357` sont **dans `mod tests`** (`:282`) | bibliothèque ; un seul test à déplacer (§6, étape 3) |
| `hire.rs` (293 l.) | `crate::colony::Citizen` `:20`, `crate::wiring::KEY_RECORD` `:194` | bibliothèque |
| `menu.rs` (150 l.) | `crate::colony::Colony` `:82`, `crate::commands::reply` `:83`, `crate::wiring::KEY_RECORD` `:85` | bibliothèque |
| `citizen.rs` (59 l.) | aucune | bibliothèque |

Qui demande quoi, par paquet (références hors commentaires) :

**`wiring`** — demandé par deux paquets, jamais par l'interface : la bibliothèque (`KEY_RECORD` ← `hire`, `menu`) et le moteur
(`KEY_RECORD` ← `wire_click`, `wire_commands`, `wire_persistence` ; `colony_of` ← `wire_commands` ;
`write_colony` ← `wire_commands`, `wire_founding`). L'interface ne le demande pas.
Fonctions à exposer : `KEY_RECORD` `:61`, `colony_of` `:118`, `write_colony` `:143`, plus les portes de
hook `register_commands` `:77` et `run` `:90`, et — pour le moteur — `next_citizen_id` `:131`,
`summary` `:166`, `is_colony` `:179`, `words` `:194`, `actor` `:204`, `ROOT` `:58`, `SEPARATOR` `:64`,
`WriteRefusal` `:69`, `impl World` `:338`.

**`hut`** — demandé par la bibliothèque (`BLOCK_ID` ← `blocks`) et par le moteur
(`BLOCK_ID` ← `wire_commands`, `wire_founding` ; `TYPE_ID`, `position`, `position_in`, `colony_of`,
`with_colony`, `KEY_COLONY`, `KEY_MAIN` ← `tile_entities` ; `State`, `state_of`, `with_hired`,
`KEY_LEVEL`, `initial_data` ← `wire_click` ; `initial_data` ← `wire_founding`). L'interface ne le
demande **pas** en code (seulement dans des commentaires, `ui/field.rs:116`, `ui_window_03/decoration.rs:74`).
Fonctions : `Hut` `:72` + `BlockPart` `:79` + `BlockEntityPart` `:82-107` (dont **`block_entity_ticks`
`:102`**), `initial_data` `:110`, `container` `:122`, `State` `:133`, `state_of` `:146`, `colony_of`
`:161`, `level_of` `:167`, `clamp_level` `:171`, `capacity` `:177`, `room` `:182`, `with_hired` `:189`,
`with_colony` `:195`, `position` `:210`, `position_in` `:220`, `facing_offset` `:232`, `spawn_at`
`:243`, `walk_to` `:252`, constantes `:26-68`, `MOD_TICKS`/`note_mod_tick`/`mod_ticks` `:375-387`.

**`hire`** — **aucun** appelant hors de son fichier (mesuré) : il n'est atteint que par les hooks de
`lib.rs` (`register_commands` `:73`, `run` `:78`). Il peut rester privé dans la bibliothèque, seuls les
deux portes ci-dessus ont besoin d'être visibles si un jour le moteur les appelle. `Refusal` `:41`,
`is_hire` `:100`, `hut_position` `:111`, `STATUS_KEY` `:97`, `ROOT` `:28`, `USAGE` `:30`.

**`menu`** — **aucun** appelant hors de son fichier sauf le hook : `right_click_block` `:36` seulement.

---

## 4. Les couples (module, item) — et le chiffre 371

### 4.1 Méthode, et ce que le chiffre devient

Mesure : on retire les commentaires (`//`, `///`, `//!`, `/* */`), puis on relève deux formes —
`crate::<module>::…::<dernier segment>` et les listes `use crate::<module>::{a, b as c, …}` — et on
compte les couples distincts `(module, item)` dont la cible est dans **un autre paquet**.

| Partition | Clé `(module, dernier segment)` | Clé `(chemin complet, item)` |
| --- | ---: | ---: |
| celle du document (158/123/393) | **371** — exactement ; 139 depuis l'interface, 264 depuis le moteur (le document dit 131 / 240) | 382 |
| **celle de ce plan** (169/117/396) | 345 | **380** — 156 depuis l'interface, 255 depuis le moteur |

Le total 371 **se reproduit exactement** avec la clé grossière et la partition du document, ce qui
confirme la méthode ; la répartition 131/240 ne se reproduit pas, et le chiffre change de 20 quand on
utilise la clé correcte (un chemin privé comme `network::building_modules::Face` ne s'écrit pas
`network::Face`). C'est la liste de droite qui est actionnable, et c'est celle que le §4.2 donne.

Ce qu'il faut en faire n'est **pas** de rendre `pub` (§0.3) : c'est de réécrire le chemin. 380 couples,
**958 occurrences de `crate::` dans 232 fichiers** (456 depuis l'interface dans 89 fichiers, 502 depuis
le moteur dans 143), plus **318 noms** cités dans des listes `use …::{…}`.

### 4.2 Depuis l'interface — 50 chemins, 156 couples

| chemin de module | couples | items |
| --- | ---: | --- |
| `ui` | 21 | Action, Effect, Field, Gate, HiringMode, OCCUPANCY_KEY, Refusal, SCREENS, SORT_STAGES, Scope, Screen, Source, Value, action, field, module_screen, next_hiring_mode, next_sort, percent, screen, screen_by_id |
| `ui::screen` | 15 | ASSIGN_ID, HIRE_ID, HUT_BARRACKS_ID, HUT_BUILDER_ID, HUT_GUIDE_ID, HUT_INVENTORY_ID, HUT_LIVING_ID, HUT_WINDOWS, HUT_WORKER_ID, SCREENS, Screen, TAB_MINER_LEVELS_ID, TAB_RESOURCES_ID, TAB_TASKS_ID, Title |
| `ui::field` | 11 | Field, PROGRESS_KEY, PriorityText, STEP_KEY, Scope, Source, Value, alter_priority, percent, priority_text, stock_text |
| `ui::Source` | 9 | Advancement, Building, Citizen, Colony, Hut, Module, PlayerInventory, Request, WorkOrder |
| `network::building_modules` | 8 | AddRemoveRecipe, ChangeRecipePriority, Face, GuardSetMinePos, MAX_FIELD_RANGE, MinerRepairLevel, MinerSetLevel, ToggleRecipe |
| `research` | 6 | BASE_RESEARCH_TIME, Flags, MAX_DEPTH, Refusal, State, Tree |
| `ui::Refusal` | 5 | NotBuilt, ResourceMissing, ResourceNotNeeded, SpiesBelowLevel, UnknownScreen |
| `ui::action` | 5 | Effect, MAX_NAME_LENGTH, NAME_FIELD_MAX_LENGTH, Refusal, rename |
| `ui::action::Effect` | 5 | Opens, OpensJava, Renames, Reopens, Sends |
| `base` | 4 | ChunkPos, Dimension, chunk_of, dist_sqr |
| `network::colony_settings` | 4 | CENSUS, HireMercenary, MAX_COLONY_NAME, TownHallRename |
| `requests` | 4 | Queue, Request, Requester, State |
| `ui_window_13::quest_log` | 4 | LIST, TRACK_HIGHLIGHT_KEY, TRACK_SECONDS, tooltip |
| `colony` | 3 | Citizen, ordre, permissions |
| `colony::ordre` | 3 | WorkOrder, WorkType, compare |
| `research::Refusal` | 3 | AutoStarts, ChildInTheWay, Immutable |
| `ui::table` | 3 | main_screen, module_screen, screen_by_id |
| `ui_window_13::stats` | 3 | Interval, PARTIAL_STATS_MODIFIER_NAME, label |
| `advancements` | 2 | Condition, Event |
| `blocks` | 2 | Window, block |
| `blocks::Window` | 2 | Field, Grave |
| `citizens` | 2 | MAX_SATURATION, Status |
| `crafting` | 2 | CrafterRecipe, Teaching |
| `jobs` | 2 | Job, ToolKind |
| `network::windows` | 2 | ClickGuiButtonTrigger, InventoryType |
| `network::windows::InventoryType` | 2 | Chest, Citizen |
| `advancements::Event` | 1 | GuiClicked |
| `advancements::stats` | 1 | Stats |
| `advancements::tree` | 1 | find |
| `ai_gather::farmer` | 1 | MAX_RANGE |
| `blocks::Click` | 1 | Rack |
| `blocks::Values` | 1 | Enum |
| `blueprint` | 1 | Size |
| `building` | 1 | Kind |
| `building::Kind` | 1 | Builder |
| `channel` | 1 | Entry |
| `citizens::happiness` | 1 | as_int |
| `inventory` | 1 | ItemName |
| `jobs::Job` | 1 | ALL |
| `network` | 1 | founding |
| `network::building_modules::Face` | 1 | North |
| `network::founding` | 1 | CENSUS |
| `network::views` | 1 | ColonyInfo |
| `research::Tree` | 1 | load |
| `ui::Effect` | 1 | OpensJava |
| `ui::action::BuildLabel` | 1 | BuildOrRepair |
| `ui::action::Refusal` | 1 | NotBuilt |
| `ui::field::Scope` | 1 | Row |
| `ui::field::Source` | 1 | Module |
| `ui::field::Value` | 1 | Input |

Une seule ligne de cette table traverse un paquet qui n'est pas la bibliothèque :
**`ai_gather::farmer::MAX_RANGE`**, et c'est un test (`src/ui_window_09/plot.rs:606`) — voir §6.

### 4.3 Depuis le moteur — 77 chemins, 255 couples

| chemin de module | couples | items |
| --- | ---: | --- |
| `citizens` | 15 | Branch, CitizenState, Decision, FULL_SATURATION, GUARD_JOBS, IllegalTransition, MAX_HEALTH, MAX_SATURATION, NOON, Needs, Posting, Refusal, Rung, Situation, is_guard |
| `jobs::job::Job` | 15 | Beekeeper, Builder, ChickenHerder, Composter, Cook, Cowboy, Deliveryman, Farmer, Fisherman, Florist, Lumberjack, Miner, NetherWorker, Planter, SwineHerder |
| `colony` | 14 | Action, Building, Citizen, Colony, Members, OrderRefusal, OrderState, Rank, Refusal, WorkOrder, WorkType, colonie, ordre, permissions |
| `founding` | 13 | Air, BLOCKS_PER_CHUNK, Colonies, ColonyAt, Founded, Founder, Founding, Ground, Refusal, Registry, Rules, Write, found |
| `hut` | 13 | BLOCK_ID, KEY_COLONY, KEY_LEVEL, KEY_MAIN, State, TYPE_ID, colony_of, initial_data, position, position_in, state_of, with_colony, with_hired |
| `crafting` | 12 | Composting, CrafterRecipe, ItemId, Kind, NoFacts, Origin, Recipe, Refusal, Removal, ZeroWaste, register, resolve |
| `research` | 11 | Branch, BranchKind, Buildings, Cost, Effects, Progress, Research, State, Tree, gate, progress |
| `requests` | 10 | Candidate, MAX_BUILDING_PRIORITY, Queue, Refusal, Request, Requester, Source, State, choose, distance |
| `blueprint` | 9 | Block, BlockEntity, BlockState, Blueprint, Pos, Size, StateRef, fnv1a64, nbt |
| `building` | 9 | Building, Footprint, Kind, LEVEL_MIN, MAX_BUILDING_LEVEL, Module, Stage, Standing, behaviour |
| `jobs::kinds::service` | 9 | EFFORT_BURY, EFFORT_EMPTY_GRAVE, EFFORT_RESURRECT, MAX_RESURRECTION_CHANCE, MAX_RESURRECTION_CHANCE_MYSTICAL_LVL_BONUS, ONE_IN_X_CHANCE, RESURRECT_BUILDING_LVL_WEIGHT, RESURRECT_WORKER_MANA_LVL_WEIGHT, XP_PER_DIG |
| `ui` | 8 | Action, Effect, Field, HiringMode, Screen, Source, Value, screen |
| `jobs` | 7 | Job, MAX_CITIZEN_LEVEL, Refusal, Skill, ToolKind, employ, experience |
| `building::Kind` | 6 | Fletcher, Glassblower, Mechanic, TownHall, from_name, from_path |
| `commands` | 6 | Actor, ColonyCommand, ColonyRef, Config, Fleet, Refusal |
| `harness` | 6 | Call, FakeHost, FakeLevel, PLAYER_ENTITY, Scenario, block_key |
| `blocks` | 4 | Block, Family, all, block |
| `colony::WorkType` | 4 | Build, Remove, Repair, Upgrade |
| `inventory` | 4 | Inventory, ItemLimits, ItemName, Stack |
| `requests::Refusal` | 4 | AlreadyAssigned, Duplicate, IllegalTransition, WrongItem |
| `base` | 3 | BLOCKS_PER_CHUNK, Pos, ident |
| `colony_buildings` | 3 | ModuleKey, catalog, claim_radius |
| `jobs::Job` | 3 | Fletcher, Glassblower, Mechanic |
| `network::building_modules` | 3 | CENSUS, Face, FarmFieldPlotResize |
| `wiring` | 3 | KEY_RECORD, colony_of, write_colony |
| `colony::OrderState` | 2 | Claimed, Open |
| `colony::ordre` | 2 | OrderState, WorkType |
| `network` | 2 | Refusal, common |
| `network::common` | 2 | ChunkCap, int |
| `network::debug` | 2 | CENSUS, SplitPacket |
| `requests::State` | 2 | Created, Delivered |
| `research::Branch` | 2 | Civilian, Unlockable |
| `ui::screen` | 2 | HUT_BUILDER_ID, HUT_WORKER_ID |
| `ui_window_14` | 2 | Refusal, alliance |
| `base::coords` | 1 | ChunkPos |
| `base::coords::ChunkSquare` | 1 | around |
| `base::geom` | 1 | dist_2d_sum |
| `base::ident` | 1 | Site |
| `blocks::Family` | 1 | Huts |
| `building::Footprint` | 1 | between |
| `building::Refusal` | 1 | TownHallMissing |
| `building::behaviour` | 1 | census |
| `citizens::Posting` | 1 | employed |
| `citizens::Refusal` | 1 | JobWithoutHut |
| `citizens::World` | 1 | at_day_time |
| `citizens::happiness` | 1 | Happiness |
| `citizens::happiness::disease` | 1 | Disease |
| `colony::Rank` | 1 | Neutral |
| `colony::colonie` | 1 | KEY_ID |
| `colony::permissions` | 1 | Rank |
| `commands::rules` | 1 | owner |
| `crafting::register` | 1 | CRAFTING |
| `founding::Rules` | 1 | chunk |
| `harness::Call` | 1 | Spawn |
| `items` | 1 | get |
| `items::enchant` | 1 | RAIDER_DAMAGE |
| `jobs::employment` | 1 | Skill |
| `jobs::experience` | 1 | MAX_CITIZEN_LEVEL |
| `jobs::job` | 1 | Job |
| `jobs::kinds` | 1 | service |
| `jobs::tool` | 1 | ToolKind |
| `jobs::tool::ToolKind` | 1 | Shears |
| `network::buildings` | 1 | CENSUS |
| `network::citizens` | 1 | CENSUS |
| `network::colony_settings` | 1 | CENSUS |
| `network::founding` | 1 | CENSUS |
| `network::items` | 1 | CENSUS |
| `network::particles` | 1 | CENSUS |
| `network::permissions` | 1 | CENSUS |
| `network::sounds` | 1 | CENSUS |
| `network::views` | 1 | CENSUS |
| `network::windows` | 1 | CENSUS |
| `network::work` | 1 | CENSUS |
| `persistence` | 1 | format |
| `research::gate` | 1 | can_display |
| `research::progress` | 1 | university_level |
| `research::tree::Flags` | 1 | AUTOSTART |

Les entrées qui nomment un **variant** (`ui::Source::Advancement`, `jobs::job::Job::Beekeeper`,
`colony::WorkType::Build`…) ne demandent rien : un variant d'`enum` `pub` est public avec son `enum`.
Elles sont comptées parce que `use crate::x::{Enum::Variant}` importe le variant nommément.

---

## 5. Modules privés aujourd'hui

Demandé : `grep -n "^mod \|^pub mod "`.

```
$ grep -c "^pub mod " src/lib.rs                 # 101
$ grep -n "^mod "     src/lib.rs                 # 133: mod tests;  ·  362: mod register_tests {
```

**À la racine de crate : zéro module privé.** Les 96 dossiers déclarés plus les cinq fichiers racine
(`citizen`, `hire`, `hut`, `menu`, `wiring`) sont tous `pub mod` — 101 en tout ; seul `tests` est privé,
et c'est un module de test. `src/loops/` n'est pas déclaré du tout : ce n'est pas un module (§2.3),
c'est pourquoi 97 dossiers ne donnent que 96 déclarations.

Dans le reste du crate (`grep -rn "^\s*\(pub \)\?mod [a-z_0-9]*;" src`) :

| | nombre |
| --- | ---: |
| déclarations `pub mod x;` | **582** |
| déclarations `mod x;` privées | **98** |
| dont `mod tests;` | 24 |
| **sous-modules privés réels** | **74**, dans **27** modules |
| modules écrits en ligne (`mod x { … }`) | 591, dont 583 privés (presque tous des `mod tests { }`) |

Les 74 sont tous réexportés par `pub use` : `building/mod.rs:50` `pub use kind::Kind;`,
`citizens/mod.rs:66-73`, `persistence/mod.rs:48-51`, `structures/mod.rs:67-70`, `founding/mod.rs:38-42`,
`requests/mod.rs:40-43`, `entity_pathfinding/mod.rs:44-52`, `colony_requests/mod.rs:58-62`, etc.

**Et aucun n'est traversé depuis un autre paquet** : c'est la mesure du §0.3. Conséquence pour le
découpage : ces 74 lignes ne changent pas, à l'exception près que `pub use` à la racine d'un module
suffit — ce qui est déjà le cas. Il n'y a **pas** de travail de dépoussiérage de visibilité.

---

## 6. Ordre des étapes, et ce que chacune casse

Principe de l'ordre : **monter du plus indépendant vers le plus dépendant.** L'interface ne dépend que
de la bibliothèque et personne ne dépend d'elle ; le moteur dépend de la bibliothèque et porte la
boucle ; la bibliothèque ne dépend de personne. On sort donc l'interface d'abord, le moteur ensuite,
et la bibliothèque est ce qui reste.

### Étape 0 — figer la frontière, sans toucher au code (ne casse rien)

Aucun fichier de code ne bouge. Trois choses seulement :

1. écrire la classification corrigée (les trois tableaux du §2) dans un fichier de travail ;
2. la vérifier par les trois `find` du §2 — c'est la seule source de vérité des totaux ;
3. trancher les deux points ouverts : `namespaces` (A ou B, §3.2) et la forme de la dépendance Cargo
   (§7.1).

**Ce que ça casse : rien.** C'est le premier pas, et c'est celui qui doit être fait avant tout
déplacement, parce que les deux décisions du point 3 changent la forme des trois `horizon-mod.toml`.

### Étape 1 — sortir le paquet **interface** (117 fichiers)

Déplacement : les 19 modules du §2.2 dans un projet neuf, plus un `src/lib.rs` d'une trentaine de
lignes : les 19 `pub mod`, un `pub struct Mod;`, et un `#[mod_api::horizon_mod] impl Hooks for Mod {}`
**vide** — vide est légal (§3.3), et c'est l'état exact de l'interface aujourd'hui (aucun de ses
modules n'est derrière un hook).

Réécritures : **456 occurrences `crate::` dans 89 fichiers** (`ui_window_08/pane.rs` 22,
`ui_window_09/pane.rs` 22, `ui_window_09/mod.rs` 20, `ui_window_05/field.rs` 19, `ui_window_12/mod.rs`
17, `ui_window_08/mod.rs` 17, `ui_window_11/mod.rs` 16, `ui_window_10/mod.rs` 16…), plus 31 noms dans
des listes `use`. Les `use crate::hut` **en commentaire** ne bougent pas.

| Ce qui casse | Détail |
| --- | --- |
| compilation de l'interface | les 456 chemins doivent nommer la bibliothèque ; rien d'autre — aucun `pub(crate)` n'est atteint (§0.3) |
| compilation de la bibliothèque | **rien** : elle ne référence aucun module d'interface (mesuré, 0 site) |
| hooks | **rien** : aucun module d'interface n'est derrière un hook. Les six entrées de `lib.rs` restent dans la bibliothèque |
| boucle `block_entities.tick` | **rien** : ni `loops/`, ni `hut`, ni `tile_entities` ne bougent |
| un test | `src/ui_window_09/plot.rs:606` compare `MAX_RANGE` à `crate::ai_gather::farmer::MAX_RANGE`. Il doit sortir : l'assertion devient `assert_eq!(MAX_RANGE, 20);` (le `20` est déjà affirmé juste au-dessus, `:604`, source `TileEntityScarecrow.java:47`) et le moteur garde son propre test à `20` |

C'est **le pas le plus faible en risque** et le deuxième en volume (456 occurrences, contre 502 pour
le moteur) : aucun hook, aucune boucle, aucun contenu.

### Étape 2 — déplacer dans la bibliothèque ce que le moteur lui prend (aucun fichier ne change)

Trois reclassements, zéro ligne modifiée tant que tout est dans une seule crate :
`ai_gather` → moteur ; `ui_window_13` → bibliothèque (il rejoint `ui_window_14`, qui y est déjà) ;
`harness` → bibliothèque. À faire **avant** de sortir le moteur, sinon on sort une frontière qui ne se
charge pas (§0.1).

Éventuellement dans le même pas : déplacer `hut::MOD_TICKS` / `note_mod_tick` / `mod_ticks`
(`src/hut.rs:375-387`) vers `tile_entities`, puisqu'ils n'ont qu'un lecteur, la boucle.

**Ce que ça casse : rien** (c'est de la classification). Ce que ça change : la frontière devient
acyclique, et ce sont les totaux du §2 (169 / 117 / 396) qui s'appliquent — ceux du §3 de
`PLAFOND_511.md` (158 / 123 / 393) ne décrivent plus rien.

### Étape 3 — sortir le paquet **moteur** (396 fichiers, dont la boucle)

Déplacement : les 55 modules du §2.3, `src/loops/hut_tick.rs` avec eux, et dans son
`horizon-mod.toml` le bloc `[[native.loop]]`.

Réécritures : **502 occurrences `crate::` dans 143 fichiers** (`wire_persistence/mod.rs` 20,
`entity/data.rs` 15, `wire_click/mod.rs` 14, `wire_commands/access.rs` 14,
`network_messages/census.rs` 13, `manager_04/building_events/message.rs` 13,
`manager_07/requestmanager.rs` 11, `ai_work_03/facts.rs` 11…), plus 287 noms dans des listes `use`.

| Ce qui casse | Détail |
| --- | --- |
| compilation du moteur | les 502 chemins et les 287 noms ; rien de plus |
| compilation de la bibliothèque | **rien**, à condition de scinder `register` dans le même pas : elle perd `register_tests` et `finalize_spawn` et ne garde que le block entity. Sinon elle ne compile plus, ses seules références au moteur étant `src/lib.rs:253-256`, `:286-287`, `:356-357` |
| hooks | `finalize_spawn` **change de paquet** : il devient une méthode du `impl Hooks` du moteur. `register` se coupe en deux (type de block entity + `block_entity_part` + `block_container` côté bibliothèque ; attribut + 36 lignes côté bibliothèque en (A), côté moteur en (B)) |
| **boucle `block_entities.tick`** | deux choses, dont une seule est bruyante. **Bruyant** : le `helper` est injecté dans la crate **du jeu**, pas dans celle du mod, et nomme ses crates par leur nom Rust ; `ported_minecolonies::tile_entities::…` devient `<moteur>::tile_entities::…` et `ported_minecolonies::hut::note_mod_tick` devient `<biblio>::hut::note_mod_tick` — oublié, ça ne compile pas. **Silencieux** : le paquet qui déclare la boucle doit être celui qui est réellement chargé avec la bibliothèque. Si le moteur refuse de se charger (version de dépendance qui ne correspond pas, `[native]` différent de la bibliothèque), le block entity **déclare** toujours son tick (`hut.rs:102`) mais aucun slot ne route le tick : rien n'écho, aucun message, la hutte cesse simplement de travailler. C'est le point le plus fragile du découpage |
| deux tests de la bibliothèque | `src/hut.rs:357` (`crate::tile_entities::barrel::TYPE_ID`) doit sortir de `mod tests` : soit dans le moteur, soit remplacé par la chaîne `"minecolonies:barrel"` avec sa source. `src/lib.rs:371-377` (`register_tests`) part avec le bloc attribut |

### Étape 4 — la bibliothèque est ce qui reste (169 fichiers)

Rien à déplacer. À vérifier :

- `horizon-mod.toml` : garde `namespaces = ["minecolonies"]`, garde tout `data/` + `assets/`
  (11 794 fichiers), **perd** le `[[native.loop]]` ;
- `src/lib.rs` : `register` sans l'attribut ni les 36 lignes (en (A) il les garde), et les quatre autres
  hooks inchangés ;
- `src/loops/` disparaît de ce paquet.

**Ce que ça casse :** le contenu n'est plus dans le même `.hmod` que la boucle. Un joueur qui installe
les trois paquets ne voit aucune différence ; un joueur qui n'installe que deux voit un contenu sans
code, ou du code sans contenu. C'est à écrire dans les trois descriptions de manifeste.

### 6.1 Le premier pas qui ne casse rien

**C'est l'étape 0**, et elle suffit à elle seule : elle ne touche aucun fichier de code, ne demande ni
`cargo` ni commit, et elle produit les deux décisions dont dépendent les trois manifestes. Aucun autre
pas n'est sans risque : l'étape 1 réécrit 456 chemins, l'étape 3 en réécrit 502 et scinde un hook.

Si l'on veut un premier pas **qui produit un artefact compilable**, c'est l'étape 1 (l'interface) :
c'est le seul des trois paquets dont personne ne dépend, et dont la sortie ne peut pas casser un hook
ni la boucle. Mais elle casse la compilation du nouveau paquet jusqu'à la dernière des 456
réécritures : elle n'est « sans rien casser » que du point de vue de la bibliothèque, pas du sien.

---

## 7. Ce que je n'ai pas pu établir

### 7.1 La forme exacte de la dépendance Cargo entre deux paquets

La documentation dit « declare dependencies in `horizon-mod.toml`, not `Cargo.toml` » **et** « do not
define these dependencies or features yourself in `Cargo.toml` »
(`docs/modding/src/concepts/dependencies.md`). Le code, lui, ne fait que **réécrire une entrée déjà
présente** :

- `crates/cargo-horizon-mod/src/wasm/group.rs:142-160` — `mod_dependencies` parcourt les
  `[dependencies]` existantes et, pour un nom connu, remplace `git`/`registry` par `path` ;
- `group.rs:388-410` — les chemins viennent du graphe de résolution de `cargo metadata`, donc l'entrée
  doit **déjà résoudre** avant la mise en scène ;
- `group.rs:39-56` (`paths`) ne réécrit que des `path` déjà écrits.

Deux formes restent donc candidates, et je ne peux pas les départager sans compiler :

1. `ported_minecolonies = { path = "../port-minecolonies" }` dans le Cargo.toml du dépendant, plus
   `[dependencies] ported_minecolonies = "^0.1"` dans son `horizon-mod.toml` ;
2. `ported_minecolonies = "0.1"` dans le Cargo.toml, le lanceur substituant le chemin.

**C'est la première chose à vérifier, et c'est une expérience de dix minutes** : deux projets
`cargo horizon-mod new` côte à côte, une fonction exportée dans l'un, un appel dans l'autre, un
`build`. Tant que ce point n'est pas tranché, l'étape 1 ne peut pas commencer.

### 7.2 Le `side` de l'interface

`side = "client"` serait plus juste pour un paquet qui ne fait que des écrans, mais le filtrage par
côté s'applique **avant** la vérification de dépendance (`dependencies.md` : « Side filters the
declaration by installation before checking it: an integrated server is client, a dedicated server is
server »), donc un moteur en `both` ne peut pas dépendre d'une interface en `client` sans refuser de
se charger sur serveur dédié. La direction mesurée étant `interface → bibliothèque` et
`moteur → bibliothèque` (aucune arête interface ↔ moteur), `client` serait admissible ; je ne le
recommande pas au premier pas, parce que ça ajoute une variable au moment où on mesure autre chose.

### 7.3 La composante fortement connexe du §3, telle que le document l'a calculée

Je n'ai pas reproduit la SCC de **100 fichiers** au niveau fichier : mon analyse par fichier (résolution
`crate::module::Item` → fichier de définition) s'effondre en composantes de 2 à 6 fichiers, parce que
les réexports `pub use` cassent les arêtes que la résolution naïve attend. Ce que j'ai vérifié, c'est
ce qui compte pour la frontière : **les 12 modules cités font exactement 100 fichiers**, et les
quatre modules qui complètent 124 sont `inventory` + `requests` + `blueprint` + `base` (§1). La liste
des 16 modules est donc juste même si la méthode de calcul n'est pas reproduite.

### 7.4 Ce qui n'est pas mesurable ici

- la compilation des trois paquets (interdite par la consigne) ;
- le comportement de la boucle après découpage : le helper est compilé dans la crate du jeu, donc
  seul un `cargo horizon-mod build` le dira ;
- la taille du `.hmod` de chaque paquet : le contenu (11 794 fichiers) reste entier dans la
  bibliothèque, sous les limites `content.rs:22` / `:24`, mais je n'ai pas mesuré le zip.
