# PLAN — l'ordre des fichiers, leurs tailles, et les règles du dépôt

**Écrire dans cet ordre.** Chaque étape se vérifie sans la suivante : quand une étape casse, on sait
laquelle. Aucune étape ne touche `crates/horizon-mod-*` : c'est le point de la tranche.

| # | Fichier | Rôle en une ligne | Attendu |
|---|---|---|---:|
| 1 | `horizon-mod.toml` | faire du paquet de contenu un mod **de code** : ajouter `[wasm]` (écrit par `build --wasm`) ou `[native]`, garder `id` et `namespaces` | **+8** (19 → 27) |
| 2 | `data/minecolonies/horizon/block/hut.json` | le bloc : template cube plein, `facing`, item, butin, son, onglet | ~22 |
| 3 | `assets/minecolonies/{blockstates,models,textures,items}/…`, `lang/{en_us,fr_fr}.json` | l'habillage du bloc, dans le namespace existant | ~40 de JSON + 1 PNG |
| 4 | `data/minecolonies/horizon/menu/hut.json` | le type de menu : `{"slots": 9}` — c'est lui que `ModContainer.menu` nomme | ~3 |
| 5 | `data/minecolonies/horizon/entity_type/citizen.json` | le citoyen : `template: minecraft:wandering_trader` + deux attributs | ~8 |
| 6 | `src/lib.rs` | l'entrée : `impl Hooks` (`register` + les 5 hooks), les ids de bloc, de menu et de commande en constantes | ~45 |
| 7 | `src/hut.rs` | la `BlockEntityPart` : `block_entity()` rend le `Compound` initial, et les clés de données en un seul endroit | ~70 |
| 8 | `src/menu.rs` | `right_click_block` : main vide sur le hut → `player_open_menu`, `Success` | ~40 |
| 9 | `src/hire.rs` | `register_commands` + `run_mod_command` : `/mcproto hire <pos>` → spawn + `merge_data` | ~80 |
| 10 | `src/citizen.rs` | `entity_join_level` : goals retirés, persistance, nom, `mob_move_to` | ~80 |
| 11 | `src/tests.rs` | tests unitaires : fabrique, clic, hire, join, et le refus des mauvais genres | ~140 |
| 12 | `README.md` | une section « la tranche verticale » qui renvoie à `TRANCHE.md` | +25 |
| 13 | `TRI.md` | retourner le verdict du bloc de hut choisi : « à code » → « à code, fait dans la tranche » | +4 |

**Total ≈ 520 lignes de Rust et de JSON**, dont ~140 de tests. Pour comparaison : la crate de blueprints
fait ~2 000 lignes et le `.hmod` de Domum porte 363 fichiers sans une ligne de Rust.

### Pourquoi cet ordre

- **1 → 2** : le bloc existe et se pose **avant** qu'un type de block entity le réclame. Le builder
  accepte un bloc déclaré plus tard (`crates/horizon-mod-vocab/src/block/block_entity_type.rs:134-135`), mais l'inverse — un type qui
  nomme un bloc inexistant — est refusé au chargement.
- **2 → 4** : `ModContainer.menu` nomme un type de menu ; un nom qui ne résout rien rend un bloc qui
  s'ouvre sur rien (`crates/horizon-client/src/game/native_hooks/shared.rs:3433-3439`).
- **6 → 7** : la fabrique se prouve seule : poser le bloc, `/data get block` montre le compound.
- **8** avant **9** : le clic est la moitié « visible » ; la commande est le levier de test.
- **10** en dernier des comportements : c'est la seule étape qui dépend d'un détail non écrit (voir
  `TRANCHE.md` §3 **M3** et les risques de `RAPPORT_TRANCHE.md`).

---

## Règles du dépôt, vérifiées

### Le plafond de 3000 lignes — la règle est **deux** règles, et une seule est un plafond

| Ce que dit le dépôt | `fichier:ligne` |
|---|---|
| « There's no line limit; split by concern, never by size, and don't bundle unrelated changes. » | `CONTRIBUTING.md:196` |
| Un changement de plus de **~3000 lignes de code** reçoit l'étiquette `needs-proof` et attend qu'un humain l'ait joué | `docs/operations.md:32` |
| Même seuil côté publication : au-delà de ~3000 lignes, ou `parity` rouge, la nightly n'embarque pas | `docs/release-flow.md:155` |

**Conséquence pour cette tranche.** Le chiffre 3000 est un seuil de **taille de PR**, pas une limite par
fichier ; le dépôt interdit explicitement de découper « par taille ». La règle de travail de l'orchestrateur
(« un fichier déjà au-dessus du plafond de 3000 lignes ne grossit pas ») reste la bonne discipline : elle
protège les fichiers déjà monstrueux (`game.rs`, `shared.rs`) de continuer à grossir. Les fichiers de cette
tranche font 40 à 140 lignes ; aucun n'approche le seuil, et `src/` est neuf.

*Divergence assumée et signalée :* le brief parle d'un « plafond de 3000 lignes par fichier » ; le dépôt,
lui, écrit « no line limit » (`CONTRIBUTING.md:196`). Les deux se concilient si on lit le chiffre comme un
seuil de revue. Rien dans la tranche ne dépend de la lecture choisie.

### La note dans `crates/horizon-mod-vocab/changes/` — et pourquoi il n'en faut **pas**

| Ce que dit le dépôt | `fichier:ligne` |
|---|---|
| Une note par changement, un fichier TOML `crates/horizon-mod-vocab/changes/<nom>.toml` avec `ids`, `why`, `migrate` | `docs/modding/src/reference/sdk/02-surface.md:85-97` |
| La porte `verify` **échoue** quand un changement **cassant** n'a pas de note ; « Conditional and additive changes need none » | `docs/modding/src/reference/sdk/02-surface.md:64-71` |
| Une note qui nomme un item qui n'a pas changé est refusée | `docs/modding/src/reference/sdk/02-surface.md:95` |
| Exemple de note réelle | `crates/horizon-mod-vocab/changes/block-drops-entity-context.toml` |

**La tranche n'ajoute, ne renomme et ne retire aucune surface publique.** Cinq hooks existants, des
méthodes d'hôte existantes, un paquet de contenu : `cargo horizon-mod sdk diff` doit rendre une liste
vide. Écrire une note serait donc **refusé** (elle nommerait un item qui n'a pas bougé). Si un jour cette
tranche a besoin d'une note, c'est le signal que la conception a raté son objectif : elle aura touché
l'API. Le contexte du 15/11/2026 rend ce point plus dur qu'avant — le fork `arismoko/horizon` annonce
l'arrêt de son développement et le report upstream dans `horizon-rust/horizon#16941` (`/workspace/AGENTS.md`,
§« État des dépôts ») : **une surface nouvelle sur ce fork meurt**.

### Types `Wire` : la règle exacte

| Ce que dit le dépôt | `fichier:ligne` |
|---|---|
| `#[derive(mod_api::Wire)]` **explicite** sur tout type dont une valeur traverse une frontière natif/wasm ; le build ne l'ajoute jamais ; chaque champ doit lui-même être `Wire` | `docs/modding/src/concepts/wire-types.md:3-6` |
| Les enregistrements encodent les champs dans l'ordre de déclaration ; les `enum` un index de case puis les champs ; profondeur 32 | `docs/modding/src/concepts/wire-types.md:16-28` |
| `#[non_exhaustive]` (ou une ligne `// exhaustive: <pourquoi>`) sur tout type **public de `mod_api`** ; un test de CI échoue sans l'un ni l'autre | `docs/design/mod-api/struct-kinds.md:16-19`, `tests/test_mod_api_boundary.py:143` (`test_every_public_type_is_non_exhaustive_or_says_why`) |
| Changer un champ qui traverse casse les dépendants ; pas de version de format, pas de champ par défaut | `docs/modding/src/concepts/wire-types.md:59-66` |

**Application à la tranche :** le mod ne déclare **aucun** type à lui qui traverse la frontière. Les
valeurs qui passent sont des types de `mod_api` (`Compound`, `ItemStack`, `BlockState`, `u128`, `&str`) ;
le compound du hut est du NBT, pas un type Wire du mod. C'est une raison de plus de ne pas inventer de
structure : une struct à soi obligerait à un `codec` dès que le paquet est wasm
(`docs/modding/src/concepts/parts/block-entity-types.md:95-97`), et à assumer le plafond de 32 niveaux.

### Deux règles qui s'appliquent aussi, et qu'on oublie

- **Un hook, un moment.** Pas de paire `_v1`/`_v2`, pas d'alias. La tranche **consomme**, elle ne déclare
  pas de hook : rien à fusionner (`/workspace/horizon-f/AGENTS.md`, §« Mod API on this fork »).
- **Pas de chaîne visible en dur.** Le titre du menu et le nom du citoyen passent par des clés de
  traduction ; dans le jeu, `Text::tr` / `lang::get`, jamais d'anglais littéral
  (`/workspace/horizon-f/AGENTS.md`, §« Rules that bite », « No hardcoded user-facing strings »).

---

## Ce que la tranche ne fait pas, et qui n'est pas un oubli

- **Aucun fichier touché dans `crates/`.**
- **Aucune note `changes/`**, par construction (voir plus haut).
- **Aucun renderer, aucun écran, aucun bouton** — c'est `TRANCHE.md` §3 **M1** et **M2**.
- **Aucun tick** : ni `block_entity_tick`, ni `entity_tick_pre`. Le citoyen reçoit son `mob_move_to` une
  fois, à l'arrivée (`src/citizen.rs`).
- **Aucune fidélité** à `AbstractBlockHut` : le vrai hut porte `facing` **et** passe par
  `TileEntityColonyBuilding` (767 lignes, `minecolonies-src` `core/tileentities/TileEntityColonyBuilding.java:70`)
  et `AbstractColonyBlock.use` (`api/blocks/AbstractColonyBlock.java:174-231`), qui est un GUI **client**
  construit sur des données synchronisées. La tranche prend le même contrat observable — clic droit,
  données gardées — avec des moyens différents, et le dit.
