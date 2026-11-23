# RAPPORT — `src/worldgen_workers` : les tables d'atelier des 13 métiers qui en ont une

Agent : port MineColonies → Horizon, module `worldgen_workers`.
Source : `core/generation/defaults/workers/` — 21 fichiers, 2 601 lignes.

---

## 1. La prémisse de la mission est fausse (et c'est mesuré, pas supposé)

La mission parle de « chaque métier a un ouvrier par défaut : son nom, son niveau,
son équipement, son bâtiment ». **Aucun des 21 fichiers ne contient ça.** Ce sont
des `DataProvider` de datagen : ils écrivent du JSON sous
`data/minecolonies/crafterrecipes/` et `data/minecolonies/loot_table/`. Mesures :

| Recherche sur le dossier | Résultat |
| --- | --- |
| un prénom, un colon, une compétence | 0 occurrence |
| un équipement porté par un ouvrier | 0 — `requiredTool(...)` nomme l'outil d'une **recette** |
| `getDefaultWorker`, `CITIZEN_COUNT`, `initialCitizens` sur tout le Java | 0 résultat |
| les seuls entiers de niveau | `min-building-level` / `max-building-level` = niveaux **de bâtiment** |

Les faits réellement « par métier » d'un colon sont déjà portés ailleurs et je ne
les ai pas dupliqués : l'outil déclaré (`crate::jobs::Job::tools`) et les deux
compétences de la hutte (`crate::jobs::employment`). Ce que le dossier contient par
métier, c'est **la table des recettes de son atelier** — c'est ça que je porte.

Détail complet : `MANQUANT.md` §0.

---

## 2. Ce qui est livré

| Fichier | Lignes | Contenu |
| --- | --- | --- |
| `mod.rs` | 842 | doc du module, `Table`, `JOBS` (13), `files()`, 42 tests |
| `tables.rs` | 1 280 | les 13 tables, 135 recettes, chaque table avec son `source` `fichier.java:lignes` |
| `recipe.rs` | 542 | `Recipe`/`Input`, constructeurs `const fn`, `emit()` → `File`, la macro `frozen!` (§6), 12 tests |
| `MANQUANT.md` | 212 | les 8 manques mesurés |
| **module** | **2 852** | dont **57 tests** (42 + 12 + 3) |

**Le budget de lignes annoncé (700–1 000) supposait une table de noms/niveaux, qui
n'existe pas.** La table réelle fait 135 recettes ; `tables.rs` est à 9,5
lignes/recette, ce qui est le plancher lisible (une entrée = inputs + sortie + garde
+ source). Je n'ai pas compressé en DSL de chaînes : le fichier reste du Rust typé.

### Les 135 recettes, par métier

| Métier | Recettes ici | Déjà ailleurs | Total livré |
| --- | --- | --- | --- |
| alchimiste | 1 | — | 1 |
| boulanger | 25 (dont 6 au four) | — | 25 |
| forgeron | 15 | 1 (tamis de fer) | 16 |
| cuisinier | 15 | — | 15 |
| mélangeur à béton | 32 (16 couleurs × 2) | — | 32 |
| concasseur | 14 | — | 14 |
| teinturier | 3 | — | 3 |
| enchanteur | 9 (5 tomes + 4 parchemins) | — | 9 |
| fermier | 2 | — | 2 |
| fléchier | 2 | 1 (tamis de ficelle) | 3 |
| bûcheron | 1 (bambou) | 2 écrits à la main | 3 |
| mécanicien | 11 | 1 (tamis de diamant) | 12 |
| tailleur de pierre | 5 | 1 (tamis de silex) | 6 |
| sifter / mineur du Nether | — | 16 + 6 | 22 |
| **total** | **135** | **26** | **161** |

Les quatre métiers **sans aucune recette** — charpentier, planteur, souffleur de
verre, briquetier — ont un `registerRecipes` **vide** (`:31-33` dans les quatre
fichiers de 34 lignes) et n'ont même pas de dossier dans `data/`. Une table pour eux
aurait été du contenu inventé : il n'y en a pas, et un test le dit.

---

## 3. La preuve que la table est exacte

**Les trois sources concordent** : le Java (les 13 fichiers de provider), la datagen
1.20.1 (`src/datagen/generated/…/crafterrecipes/`, 161 fichiers) et le pack livré
(`data/minecolonies/crafterrecipes/`, 161 + 2 fichiers écrits à la main). `diff -rq`
entre les deux arbres de JSON ne signale **aucune différence de contenu** — les deux
fichiers en plus sont `lumberjack/strip_logs.json` et `strip_stems.json`, que
`DefaultLumberjackCraftingProvider` n'écrit pas.

Deux vérifications ont été faites :

1. **un test Rust** — `the_135_files_are_the_shipped_ones` (`mod.rs`) compare, valeur
   par valeur, les 135 fichiers générés avec les 135 fichiers de `data/` ;
2. **une vérification indépendante hors du Rust** (le build est interdit ici, §5) —
   j'ai re-analysé `tables.rs` et ré-implémenté l'émission en Python, puis comparé
   les 135 paires champ par champ avec `data/` : **135/135 identiques, 0 écart**
   (le seul « écart » signalé était mon parseur qui ne gérait pas les guillemets
   échappés de `potion{Potion:"minecraft:water"}`, pas la donnée).

Les surprises vérifiées, qui sont dans le code avec leur ligne :

- `matchType` a un **T majuscule** (`NbtTagConstants.java:727`) — le builder voisin
  écrit `matchtype`, bug latent signalé au §4 ;
- deux entrées `durum` séparées pour le pain plat, pas une pile de 2
  (`DefaultBakerCraftingProvider.java:209-212`) ;
- `coal: 1` sur le casque et les bottes de plaque → le champ `count` **n'est pas
  écrit** (`storageAsJson`, `:279-284`) ;
- les deux recettes de deepslate portent **deux** recherches, dans l'ordre
  `[depths, crushing11]` ;
- six recettes du concasseur sont **retirées** par une recherche
  (`not-research-id`) au lieu d'être débloquées ;
- le mélangeur à béton suit l'ordre de l'enum `DyeColor`, pas l'ordre alphabétique
  des fichiers.

---

## 4. Trois choses pour toi (orchestrateur), dans cet ordre

1. **Raccorder** (une ligne, `src/generation/mod.rs`, à côté de `:160-162`) :
   `pack.files.extend(crate::worldgen_workers::files());`
2. **Le test qui casse alors**, pour ne pas le découvrir en rouge :
   `src/generation/workers.rs:352-367` (`the_intermediate_is_written_even_when_it_is_air`)
   assied `air == 26` et `furnace == 0` sur tout le préfixe `crafterrecipes/` →
   devient `air == 155`, `furnace == 6` (155 + 6 = 161, ce que la datagen confirme).
3. **Le bug du voisin** : `src/generation/workers.rs:113` écrit `"matchtype"`,
   Java écrit `"matchType"` (`NbtTagConstants.java:727`) et le lecteur du port lit
   `matchType` (`src/crafting/crafter.rs:106`). Aucun fichier généré ne porte
   aujourd'hui cette clé, donc aucun test ne peut l'attraper ; le jour où un tamis
   demandera `ignore_nbt`, le port produira une recette au matching faux. Correctif :
   une chaîne dans `workers.rs`, et mes `recipe.rs` / le sien peuvent alors fusionner.

---

## 5. Ce que je n'ai pas fait, et pourquoi

- **Aucune compilation lancée** : la mission l'interdit (règle absolue 2, famine E/S,
  deux gels de la machine). Le module n'a donc **jamais été compilé par moi** : le
  juge reste le build de l'orchestrateur (§6).
  Le contrat de bord est réduit au strict nécessaire : `crate::generation::{File, json}`,
  `crate::generation::workers::{MODULE_CRAFTING, MODULE_CUSTOM}`,
  `crate::jobs::{Job, ToolKind}` — tous déjà utilisés ailleurs dans le crate.
- **Rien écrit hors de `src/worldgen_workers/`** : ni `lib.rs` (le module y était déjà
  déclaré), ni `Cargo.toml`, ni `data/`, ni `assets/`.
- **Aucune API inventée** : le module n'appelle pas l'hôte du tout, il ne fait que
  construire des `serde_json::Value` avec les aides de `generation::json`.
- **Aucun `unwrap()`** dans le code de production : il n'y a rien à déballer, le
  module ne lit aucun fichier. Les trois tests qui lisent `data/` refusent par
  message nommé (`shipped()` rend `None` si le fichier manque, et le test dit lequel).

---

## 6. Le contrôle est passé au rouge : les deux causes, et sur quoi je me suis appuyé

Le contrôle en isolation a rendu deux familles d'erreurs. Aucune n'était une attente
fausse du `data/` : les deux sont des défauts de **nommage Rust** et de **durée de vie**,
tous les deux dans `recipe.rs`, et **aucun test n'a vu son assertion changer**.

| Erreur | Ce qui était faux | Correction | Source |
| --- | --- | --- | --- |
| `E0599` : `no variant … named Stonemason found for enum jobs::job::Job` | j'avais écrit **le nom d'affichage au lieu de la variante**, une fois, dans le test `one_research_is_a_string_and_two_are_an_array` (`recipe.rs:458` avant correction) | `Job::StoneMason` | Java : le métier est `core/colony/jobs/JobStonemason.java:12` (`extends AbstractJobCrafter<EntityAIWorkStonemason, …>`) ; l'enum du port le nomme `StoneMason => "stonemason", "Stonemason"` (`src/jobs/job.rs:127`) — `Stonemason` est la **chaîne affichée**, pas la variante. La même paire est déjà écrite ailleurs dans le crate : `src/ai_work_05/mod.rs:152` (`Trade::Stonemason => Job::StoneMason`) |
| `E0716` : `temporary value dropped while borrowed` | 19 listes d'entrées écrites `&[one(..)]`, `&[many(..)]`, `&[any_nbt(..)]` **dans des corps de fonction** de test, alors que `Recipe::inputs` est `&'static [Input]` | chaque liste passe par la macro `frozen!` (`recipe.rs`), qui la gèle dans un `const` avant l'appel | contrainte : `Recipe::inputs: &'static [Input]` et Java `CustomRecipeProvider.java:271-292` (`storageAsJson` prend une **liste** d'`ItemStorage`, pas une pile) ; mesure du dépôt pour la promotion ratée : `src/ui_window_07/supplies.rs:399-407` — `&[Message::with(..)]` n'est pas promu en `'static` face à `const fn Message::with` (`src/ui_window_02/pane.rs:193`), exactement la forme de `&[one(..)]` face à `const fn one` |

**Pourquoi les tables n'ont jamais été en cause.** `&[craft(..)…]` est promu en
`'static` dans un **initialiseur `const`** — c'est ce que fait `tables.rs` (13 tables),
et c'est aussi la raison pour laquelle `src/ui_window_01/banner.rs:455` et
`src/jobs/kinds/service.rs:206` peuvent écrire `&[place(..)]` : chez eux l'appel est
dans un `const`. La promotion ne s'applique **pas** dans un corps de fonction dès qu'un
élément est un appel, même `const fn` : le temporaire meurt à la fin de l'instruction et
`inputs` gardait une référence dessus. En isolant `&[one(..)]` dans un `const`, la
seule chose qui change est **la durée de vie de la liste** ; les items, les comptes et
toutes les assertions sont identiques.

**Sur le nombre de sites.** Le contrôle en annonce onze ; j'en ai corrigé **19** dans
l'état final du fichier. Les deux mesures que j'ai retrouvées (7 dans
`src/navigation/RAPPORT.md:133`, 11 ici) sont plus petites que l'état final, ce qui est
cohérent avec un fichier encore en écriture au moment de ces builds : le compte était un
plancher, pas le total. J'ai corrigé la famille entière plutôt que les sites cités.

**Ce que je n'ai pas touché** : `src/jobs/` (le module d'un autre, déjà commité — c'est
ma ligne qui était fausse, pas son enum), `src/generation/` , les 13 tables et les 135
recettes (inchangées : la vérification indépendante du §3 tient toujours), `Cargo.toml`,
`lib.rs`, `data/`, `assets/`.
**Rien de neuf dans `MANQUANT.md`** : ces deux défauts sont internes au module, aucune
primitive du SDK ne manque pour les corriger.

**Statut** : ces corrections sont écrites mais **pas compilées par moi** (règle absolue
2). C'est le build de l'orchestrateur qui rend le vert ; si une famille d'erreurs
subsiste, elle est à me renvoyer avec ses `fichier:ligne`.

---

## 7. Deuxième passe : c'était mon assertion qui était fausse, pas la génération

Le contrôle suivant a rendu **un** test rouge :
`every_recipe_names_exactly_one_output` tombait sur
`baker/bread_dough3.json: result=true loot-table=true`.

**La génération était juste, l'attente était fausse.** J'avais encodé « une recette nomme
*exactement une* sortie, jamais les deux », ce que Java ne dit nulle part :

| Ce que dit la source | Ligne |
| --- | --- |
| une recette n'est rejetée que si elle n'a **aucune** sortie : ni `result`, ni `loot-table`, ni `alternate-output` non vide | `core/colony/crafting/CustomRecipe.java:543-544` — la condition est `!has(result) && !has(loot-table) && (pas d'alternate \|\| vide)`, donc **au moins une**, jamais « exactement une » |
| `result` et `loot-table` sont **deux setters indépendants** sur le même objet JSON : aucun n'efface l'autre | `core/generation/CustomRecipeProvider.java:98-102` (`result`) et `:111-113` (`lootTable`) |
| la lecture les relit indépendamment (résultat ou `ItemStack.EMPTY`, puis table si présente) | `core/colony/crafting/CustomRecipe.java:278-290` |
| **les deux sont dépensés dans le même craft** : le résultat fixe est ajouté, puis la table est tirée dans la même liste | `api/crafting/RecipeStorage.java:762` (appel avec la sortie primaire), `:783` (`resultStacks.add`), `:797` et `:804` (`loot.getRandomItems`) |

Ce n'est pas un cas isolé, c'est mesuré sur les 135 fichiers du module (les 6 autres
fichiers des mêmes dossiers — 4 meshes de tamis et 2 templates de bûcheron — ne sont pas
dans `files()`) :

| Forme | Nombre | Lesquels |
| --- | --- | --- |
| `result` seul | **119** | le gros des ateliers |
| `loot-table` seul | **5** | les cinq tomes de l'enchanteur (`recipes/enchanter{1..5}`) |
| **les deux** | **11** | 8 boulanger, 2 concasseur, 1 fermier — le récipient rendu (bouteille vide) ou le gravier qui tombe à côté du sable |
| aucune sortie | **0** | — |

**Ce qui a changé** : le test s'appelle maintenant
`every_recipe_names_an_output_and_the_three_shapes_are_the_shipped_ones` et vérifie
« au moins une sortie » (le refus nommé est `no output at all`), puis les trois groupes
mesurés, les 11 recettes à deux sorties étant nommées une par une pour qu'une douzième ne
passe pas inaperçue. Aucun JSON n'a bougé : `the_135_files_are_the_shipped_ones` compare
toujours les 135 fichiers valeur par valeur avec `data/`, et le §3 tient. La ligne de la
table de `recipe.rs` qui décrivait `loot-table` (« quand le résultat est ce qu'une table
tire ») est corrigée dans le même sens.
