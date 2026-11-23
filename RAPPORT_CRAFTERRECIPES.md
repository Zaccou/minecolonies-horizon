# RAPPORT — vérification des crafterrecipes (`data/minecolonies/crafterrecipes/`)

Date : 18/11/2026. Auteur : agent `crafter_recipes` (OpenCode).
Périmètre écrit : `RAPPORT_CRAFTERRECIPES.md` (ce fichier) uniquement. **Aucun fichier JSON n'a été
modifié** — rien ne l'exigeait, voir §5.

---

## 0. Deux prémisses du brief sont fausses (mesurées), deux sont vraies

| Prémisse du brief | Mesure | Conséquence |
| --- | --- | --- |
| « Compare le compte et les noms avec `minecolonies-src/.../resources/data/minecolonies/crafterrecipes/` » | Ce dossier contient **2 fichiers**, pas ~163 : `lumberjack/strip_logs.json` et `lumberjack/strip_stems.json` (`find` sur `src/main/resources/data/minecolonies/crafterrecipes`, 2 résultats). | Une comparaison contre ce seul dossier aurait conclu « 161 manquants, 3 surnuméraires » : **tout faux**. La vraie référence est le **datagen Java** : `src/main/java/com/minecolonies/core/generation/defaults/workers/*.java` (21 fichiers), qui écrit dans ce même dossier (`CustomRecipeProvider.java:48`). |
| « 16 dossiers de métier » | **15** dossiers : `alchemist, baker, blacksmith, chef, concretemixer, crusher, dyer, enchanter, farmer, fletcher, lumberjack, mechanic, netherworker, sifter, stonemason`. Le 16ᵉ métier de MineColonies (glassblower, sawmill, smeltery, planter) **n'a aucune recette crafter** dans cette version : `DefaultGlassblowerCraftingProvider.java`, `DefaultSawmillCraftingProvider.java`, `DefaultStoneSmelteryCraftingProvider.java`, `DefaultPlanterCraftingProvider.java` font 34 lignes chacun et n'appellent **jamais** `CustomRecipeBuilder` (0 occurrence de `.build(consumer)`). | Aucun fichier à tort. Le « 16ᵉ dossier » n'existe pas ; `sifter/` a 4 sous-dossiers (`string, flint, iron, diamond`), d'où 19 dossiers feuilles. |
| « 163 fichiers écrits le 14/11 et jamais commités » | **vrai** : `git ls-files port-minecolonies/data/minecolonies/crafterrecipes` → 0 fichier suivi ; le dossier entier est `??` dans `git status`. | Le périmètre est bien celui-là. |
| « Tous sont du JSON valide » | **vrai** : `json.load` sur les 163 → 0 échec. | — |

Le brief ne nomme que 7 champs à comparer ; le format en porte 3 de plus qui décident du comportement
d'un artisan : `additional-output` (sorties secondaires), `alternate-output` (gabarits), `matchType`
(comparaison NBT). Ils sont couverts aussi.

---

## 1. Comptes et noms — 163 / 163, zéro manquant, zéro surnuméraire

La référence n'est pas un dossier de JSON : c'est le code qui les écrit. Colonne « datagen » = nombre de
recettes réellement produites (pas le nombre d'appels à `.build()`, qui est trompeur : `crusher` a **1**
appel `.build()` pour **14** recettes, `concretemixer` **2** appels pour **32** recettes, parce que les
deux passent par une boucle / une méthode utilitaire — `DefaultCrusherCraftingProvider.java:74-78`,
`DefaultConcreteMixerCraftingProvider.java:46-70`).

| métier | datagen Java | JSON écrits à la main (Java) | total Java | port | manquants | surnuméraires |
| --- | --- | --- | --- | --- | --- | --- |
| alchemist | 1 (`DefaultAlchemistCraftingProvider.java:40-46`) | 0 | 1 | 1 | 0 | 0 |
| baker | 25 (`DefaultBakerCraftingProvider.java:48-261`) | 0 | 25 | 25 | 0 | 0 |
| blacksmith | 15 (`DefaultBlacksmithCraftingProvider.java:44-75`) + 1 mesh (`DefaultSifterCraftingProvider.java:306`) | 0 | 16 | 16 | 0 | 0 |
| chef | 15 (`DefaultChefCraftingProvider.java:42-239`) | 0 | 15 | 15 | 0 | 0 |
| concretemixer | 32 = 16 couleurs × 2 (`DefaultConcreteMixerCraftingProvider.java:46-74`, boucle sur `DyeColor.values()`) | 0 | 32 | 32 | 0 | 0 |
| crusher | 14 (`DefaultCrusherCraftingProvider.java:45-62`) | 0 | 14 | 14 | 0 | 0 |
| dyer | 3 (`DefaultDyerCraftingProvider.java:39-56`) | 0 | 3 | 3 | 0 | 0 |
| enchanter | 9 = 5 tomes + 4 parchemins (`DefaultEnchanterCraftingProvider.java:387-432`) | 0 | 9 | 9 | 0 | 0 |
| farmer | 2 (`DefaultFarmerCraftingProvider.java:41-52`) | 0 | 2 | 2 | 0 | 0 |
| fletcher | 2 (`DefaultFletcherCraftingProvider.java:39-47`) + 1 mesh (`DefaultSifterCraftingProvider.java:304`) | 0 | 3 | 3 | 0 | 0 |
| lumberjack | 1 (`DefaultLumberjackCraftingProvider.java:41-45`, `strip_bamboo_block`) | 2 (`strip_logs`, `strip_stems`) | 3 | 3 | 0 | 0 |
| mechanic | 11 (`DefaultMechanicCraftingProvider.java:43-83`) + 1 mesh (`DefaultSifterCraftingProvider.java:307`) | 0 | 12 | 12 | 0 | 0 |
| netherworker | 6 = 5 voyages + lave (`DefaultNetherWorkerLootProvider.java:234-256`) | 0 | 6 | 6 | 0 | 0 |
| sifter | 16 = 4 sols × 4 meshes (`DefaultSifterCraftingProvider.java:278-301`) | 0 | 16 | 16 | 0 | 0 |
| stonemason | 5 (`DefaultStonemasonCraftingProvider.java:42-52`) + 1 mesh (`DefaultSifterCraftingProvider.java:305`) | 0 | 6 | 6 | 0 | 0 |
| **total** | **161** | **2** | **163** | **163** | **0** | **0** |

Les 4 fichiers `*_sifter_mesh_*` rangés sous `blacksmith/`, `fletcher/`, `mechanic/`, `stonemason/` **ne
sont pas des intrus** : ils viennent du provider du *sifter* (`DefaultSifterCraftingProvider.java:304-307`,
méthode `mesh()` `:310-323`) qui les publie dans les dossiers d'autres métiers, avec
`minResearchId` = `effects/sifter{string,flint,iron,diamond}unlock` et `showTooltip(true)`. C'était le
piège de ce dossier : un `diff` par dossier les aurait déclarés surnuméraires.

Vérification des **noms** : les 163 chemins du port (`<métier>/<id>.json`) se déduisent un pour un des
`create(<MÉTIER>, <MODULE>, "<id>")` du Java, y compris les noms construits par boucle
(`<couleur>_concrete[_powder]` : `DefaultConcreteMixerCraftingProvider.java:61,66` ;
`trip<N>` : `DefaultNetherWorkerLootProvider.java:243` ;
`<mesh>/<sol>` : `DefaultSifterCraftingProvider.java:282`). Aucun nom hors source.

---

## 2. Champ par champ — les 10 plus gros fichiers, plus un par métier

Aucun champ ne diverge. Chaque bloc nomme le fichier Java source, puis, pour chaque propriété, la
ligne qui décide de la valeur.

Défauts Java, cités une fois pour toutes (tous dans `CustomRecipe.java` sauf mention) :
`intermediate` = air (`CustomRecipe.java:345-352`) · `min-building-level` = 0 (`:207`, lu `:373-376`) ·
`max-building-level` = 5 (`:212`, lu `:377-380`) · `show-tooltip` = faux (`:385-388`) · `count` écrit
seulement si ≠ 1 (`CustomRecipeProvider.java:252-254` pour le résultat, `:277-284` pour les entrées) ·
`matchType` écrit seulement si `ignoreNBT` (`CustomRecipeProvider.java:285-288`) · `crafter` =
`<métier>_<module>` (`CustomRecipeProvider.java:80`) · chemin = `<métier>/<id>` (`:81`).

### 2.1 Les 10 plus gros fichiers (par octets)

**`netherworker/trip5.json`** (2 003 o) — source : `DefaultNetherWorkerLootProvider.java`.
`crafter` `netherworker_custom` (`:243`, module `custom` `:34`) · `inputs` cobblestone×64, torch×32,
ladder×16 (`:228-232`) · `result` **aucun** (`:243-249` n'appelle pas `.result()`) · `intermediate` air ·
`loot-table` `minecolonies:recipes/netherworker/trip5` (`:248`) · `min-building-level` 5 et
`max-building-level` 5 (`:244-245`) · `show-tooltip` absent (`:243-249`) · `additional-output` 30 items =
22 blocs (pools cumulés jusqu'au niveau 5, `:77-172`) + 8 items de mobilier (jetons d'aventure expansés,
`:184-200`). → **identique**.

**`netherworker/trip4.json`** (1 949 o) — idem, `min=max=4` (`:244-245`), `additional-output` **29** =
21 blocs (jusqu'à `blackstone`, `:156-165`) + 8. → identique.

**`netherworker/trip3.json`** (1 844 o) — `min=max=3`, **27** = 19 blocs (jusqu'aux 3 froglight, `:128-154`) + 8. → identique.

**`netherworker/trip2.json`** (1 468 o) — `min=max=2`, **20** = 12 blocs (jusqu'à `crimson_stem`, `:97-126`) + 8. → identique.

**`netherworker/trip1.json`** (1 102 o) — `min=max=1`, **13** = 5 blocs (`:77-95`) + 8. Le mobilier est le
même aux 5 niveaux : `rotten_flesh, gold_nugget, porkchop, leather, gunpowder, ghast_tear, ender_pearl,
magma_cream`. L'absence de `blaze_rod` est **cohérente** avec
`LootTableAnalyzer.conditionsSeemImpossible` (`LootTableAnalyzer.java:215-227`), qui écarte tout pool
portant `killed_by_player` — le bâton de blaze est justement conditionné au coup fatal du joueur. Le
détail de la table vanilla 1.20.1 n'est pas dans ce conteneur : voir §4. → identique.

**`sifter/diamond/dirt.json`** (1 005 o) — source : `DefaultSifterCraftingProvider.java`.
`crafter` `sifter_custom` (`:289`, module `custom` `:34`) · `inputs` dirt (sans `count`, sans `matchType`)
+ `sifter_mesh_diamond` (sans `matchType`) — c'est exact : `:291` construit `ItemStorage(stack)` (aucun
drapeau) et `:292` `ItemStorage(stack, true, false)` = (`ignoreDamage=true`, `ignoreNBT=false`) d'après
`ItemStorage.java:90-96`, donc **pas** de `matchType` · `result` aucun (`:289-299`) · `additional-output`
mesh + 12 items **dans l'ordre du Java** (`:294-296`, tri `LootTableAnalyzer.java:133`) · `loot-table`
`minecolonies:recipes/diamond/dirt` (`:297`, nom `:282`) · `min-building-level` 5 (`:298`, mesh déclaré
niveau 5 `:93`) · `intermediate` air, pas de `tool`, pas de `show-tooltip`. → **identique**, ordre compris.

**`sifter/iron/dirt.json`** (996 o) — même forme, `min` 4 (`:75`), **13** items. → identique.
**`sifter/diamond/gravel.json`** (775 o) — `min` 5 (`:145`), **9** items (pool `:145-157`). → identique.
**`sifter/iron/gravel.json`** (766 o) — `min` 4 (`:131`), **9** items (`:131-143`). → identique.
**`sifter/flint/dirt.json`** (731 o) — `min` 3 (`:63`), **8** items (`:63-73`). → identique.

### 2.2 Un fichier par métier (13 autres)

**`alchemist/magicpotion.json`** — source : `DefaultAlchemistCraftingProvider.java`.
`crafter` `alchemist_crafting` (`:40`, module `crafting` `:16`) · `inputs` mistletoe + large_water_bottle,
sans compte (`:41-42`) · `result` `minecolonies:magicpotion` (`:43`) · `research-id`
`minecolonies:effects/consumepotions` (`:44` → `ResearchConstants.java:168`) · `show-tooltip` vrai (`:45`)
· `intermediate` air · ni `count`, ni niveau, ni `loot-table`. → identique.

**`baker/cake_batter.json`** — source : `DefaultBakerCraftingProvider.java`.
`crafter` `baker_crafting` (`:149`) · `inputs` wheat×3, large_milk_bottle×3, sugar×2, egg (`:150-153`) ·
`result` `cake_batter` sans `count` (pile de 1, `:154`) · `loot-table` `minecolonies:recipes/large_bottle`
(`:155` → `DefaultRecipeLootProvider.java:24`) · `min-building-level` 4 (`:156`) · `show-tooltip` vrai
(`:157`). → identique.

**`blacksmith/netherite_sword.json`** — source : `DefaultBlacksmithCraftingProvider.java`.
`crafter` `blacksmith_crafting` (`:98`) · `inputs` diamond_sword, netherite_upgrade_smithing_template,
netherite_ingot, diamond×7, netherrack (`:100-104`) · `result` `minecraft:netherite_sword` (`:105`) ·
`additional-output` = 1 template (`:106`) · `min-building-level` 4 (`:107`) · pas de `show-tooltip`
(`:98-108`). → identique (idem pour les 8 autres netherite).

**`chef/lamb_stew.json`** — source : `DefaultChefCraftingProvider.java`.
`inputs` onion, garlic, carrot, potato, **carrot, potato** (les doublons sont dans le Java),
brown_mushroom, cabbage, mutton×2 (`:129-138`) · `result` `lamb_stew` (`:139`) · `show-tooltip` vrai
(`:140`) · `min-building-level` 4 (`:141`). → identique.

**`concretemixer/red_concrete_powder.json`** — source : `DefaultConcreteMixerCraftingProvider.java`.
`crafter` `concretemixer_custom` (`:61`, module `custom` `:22`) · `inputs` sand×4, gravel×4, red_dye
(`:43-44`, `:58-59`) · `result` `red_concrete_powder` + `count` **8** (`:63`) · `intermediate` air
(`:69-73` : le `intermediate(Blocks.WATER)` est commenté, décision documentée dans le Java). → identique.

**`crusher/sand1.json`** — source : `DefaultCrusherCraftingProvider.java`.
`crafter` `crusher_custom` (`:71`, module `custom` `:16`) · `inputs` gravel×2 (`:52`) · `result`
`minecraft:sand` (`:52`) · `loot-table` `minecolonies:recipes/gravel` (`:43` →
`DefaultRecipeLootProvider.java:25`) · `not-research-id` `minecolonies:effects/crushing11unlock` (`:40`
→ `ResearchConstants.java:146`) · pas de niveau, pas de `show-tooltip`. → identique.

**`dyer/dark_prismarine.json`** — source : `DefaultDyerCraftingProvider.java`.
`inputs` prismarine×4 + black_dye (`:52-53`) · `result` `dark_prismarine` + `count` 4 (`:54`) ·
`min-building-level` 3 (`:55`). → identique.

**`enchanter/tome5.json`** — source : `DefaultEnchanterCraftingProvider.java`.
`crafter` `enchanter_custom` (`:389`) · `inputs` `ancienttome` **avec** `matchType: "ignore"`
(`:384-385` : `ItemStorage(stack, true, true)` → `CustomRecipeProvider.java:285-288`) · `result` aucun ·
`additional-output` = 1 `enchanted_book` (`:393`) · `loot-table` `minecolonies:recipes/enchanter5` (`:394`,
nom `:443`) · `min` = `max` = 5 (`:390-391`). → identique (idem tomes 1-4).

**`farmer/mud.json`** — source : `DefaultFarmerCraftingProvider.java`.
`inputs` dirt + large_water_bottle (`:48-49`) · `result` `minecraft:mud` (`:50`) · `loot-table`
`minecolonies:recipes/large_bottle` (`:51`) · pas de niveau. → identique.
**`farmer/carved_pumpkin.json`** — `tool` `minecolonies:shears` (`:44` → `ModEquipmentTypes.java:116`,
`register()` pose le namespace `minecolonies` `:191-192`). → identique.

**`fletcher/string.json`** — source : `DefaultFletcherCraftingProvider.java`.
`inputs` white_wool (`:45`) · `result` `minecraft:string` + `count` 4 (`:46`). → identique.

**`lumberjack/strip_bamboo_block.json`** — source : `DefaultLumberjackCraftingProvider.java`.
`inputs` bamboo_block (`:42`) · `result` stripped_bamboo_block (`:43`) · `tool` `minecolonies:axe` (`:44`)
· `crafter` `lumberjack_custom` (`:41`, module `custom` `:16`). → identique.
Les **2 gabarits** (`strip_logs.json`, `strip_stems.json`) sont **identiques** à ceux de
`src/main/resources/.../crafterrecipes/lumberjack/` : `diff` des deux sorties `json.tool` → aucune
différence.

**`mechanic/rails.json`** — source : `DefaultMechanicCraftingProvider.java`.
`inputs` stick×5 + iron_ingot×2 (`:56-57`) · `result` `minecraft:rail` + `count` 16 (`:58`) ·
`min-building-level` 3 (`:59`). → identique.

**`stonemason/end_stone.json`** — source : `DefaultStonemasonCraftingProvider.java`.
`inputs` sandstone×8 + ender_pearl (`:48-49`) · `result` end_stone + `count` 8 (`:50`) · `research-id`
`minecolonies:effects/knowledgeoftheendunlock` (`:51` → `ResearchConstants.java:184`). → identique.

### 2.3 Contrôles mécaniques passés sur **les 163** (pas seulement l'échantillon)

Extraction exhaustive de toutes les clés des 163 fichiers, comparée au code Java :

- `type` = `recipe` sur 161, `recipe-template` sur les 2 gabarits (`CustomRecipe.java:52,67`) ;
- `crafter` commence par `<nom du dossier>_` sur les 161, et le couple `<métier>_<module>` correspond au
  `create(...)` de la source (16 valeurs distinctes, aucune inconnue) ;
- `intermediate` présent sur les 161 recettes, `air` partout sauf `baker_smelting` (6 fichiers :
  `bread, cookie, pumpkin_pie, cake, muffin, manchet`), où il vaut `minecraft:furnace`
  (`DefaultBakerCraftingProvider.java:72,130,146,175,222,229`) ;
- `count` : 37 fichiers en portent un au niveau résultat. C'est **exactement** le nombre de recettes dont
  la pile de sortie n'est pas de 1 ; **aucun** `count` explicite à 1 (fidèle à `CustomRecipeProvider.java`
  `:252-254` et `:279-284`) ;
- `matchType` : présent sur 5 entrées seulement, toutes `ancienttome` (`CustomRecipeProvider.java:285-288`,
  tomes 1-5) — la contre-épreuve est le mesh du sifter, qui **ne doit pas** en avoir
  (`ItemStorage.java:90-96`) ;
- `alternate-output` : **aucun** fichier `recipe` n'en porte ; les 2 gabarits le portent dans leur bloc
  `recipe` (`resources/.../strip_logs.json`, `strip_stems.json`) ;
- `additional-output` : 35 fichiers. Les **16** du sifter ont été comparés item par item **et dans
  l'ordre** aux pools Java → **16/16 identiques** ; les 5 `trip` ont la bonne composition par niveau
  (5/12/19/21/22 blocs + les mêmes 8 items de mobilier) ; les 5 tomes
  (`DefaultEnchanterCraftingProvider.java:393`) et les 9 netherite
  (`DefaultBlacksmithCraftingProvider.java:106`) ont chacun exactement l'item attendu ;
- résultat : **0 écart** sur `count`, `inputs`, `result`, `intermediate`, `loot-table`,
  `min-building-level`, `max-building-level`, `show-tooltip`, `crafter`, `tool`, `research-id`,
  `not-research-id`, `additional-output`, `alternate-output`, `matchType`.

Le fait que l'**ordre** des 16 `additional-output` du sifter et l'**ordre** des entrées des recettes
(`lamb_stew`, `pita_hummus`, `mushroom_pizza`…) soient identiques à la source, y compris pour les
doublons volontaires, indique que ces fichiers ont été produits en rejouant la logique de datagen, pas
réécrits à la main. C'est cohérent avec la mention du brief « jamais commités » : ils sont simplement
neufs.

---

## 3. Identifiants non résolus

Méthode : pour chaque `result`, chaque `inputs[].item` et chaque entrée de `additional-output` /
`alternate-output`, on coupe le suffixe SNBT (`{…}`, cf. `ItemStackUtils.idToItemStack`,
`CustomRecipe.java:278-285`) puis on résout dans le port : `data/minecolonies/horizon/item/*.json` (116
fichiers) et `data/minecolonies/horizon/block/*.json` (86 fichiers), à défaut vanilla.

- **194 identifiants `minecraft:` distincts** utilisés → tous sont des ids vanilla de 1.20.1 (aucun
  inconnu, y compris les récents : `netherite_upgrade_smithing_template`, `mud`, `bamboo_block`,
  `ochre/pearlescent/verdant_froglight`, `cut_copper`, `soul_soil`).
- **73 identifiants `minecolonies:` distincts** → **67 résolvent**, **6 ne résolvent pas** :

| identifiant | utilisé par | déclaration attendue | existe côté Java ? |
| --- | --- | --- | --- |
| `minecolonies:assistanthammer_iron` | `blacksmith/assistanthammer_iron.json` (`result`) | `data/minecolonies/horizon/item/assistanthammer_iron.json` | oui, `ModItemsInitializer.java:67` + `:251` (seul `assistanthammer_gold.json` est déclaré) |
| `minecolonies:assistanthammer_diamond` | `blacksmith/assistanthammer_diamond.json` (`result`) | idem `…_diamond.json` | oui, `ModItemsInitializer.java:68` + `:252` |
| `minecolonies:scroll_tp` | `enchanter/scroll_tp.json` (`result`), et **entrée** de `scroll_area_tp.json`, `scroll_guard_help.json`, `scroll_highlight.json` | `…/item/scroll_tp.json` | oui, `ModItemsInitializer.java:97` |
| `minecolonies:scroll_area_tp` | `enchanter/scroll_area_tp.json` (`result`) | `…/item/scroll_area_tp.json` | oui, `ModItemsInitializer.java:100` |
| `minecolonies:scroll_guard_help` | `enchanter/scroll_guard_help.json` (`result`) | `…/item/scroll_guard_help.json` | oui, `ModItemsInitializer.java:106` |
| `minecolonies:scroll_highlight` | `enchanter/scroll_highlight.json` (`result`) | `…/item/scroll_highlight.json` | oui, `ModItemsInitializer.java:109` |

Ces 6 ids figurent bien au **catalogue** `src/items/mod.rs:364-400`, mais ce fichier ne déclare rien au
registre : « **Nothing here is a registration.** The SDK has no `Registrar::item` » (`src/items/mod.rs:38`).
La déclaration de contenu est le JSON `horizon/item/`. Il manque donc 6 fichiers `item/*.json`.

Nuance importante : cette absence n'est pas un oubli. `INVENTAIRE_MANQUES.md` §2.2 classe
`assistanthammer_iron` / `assistanthammer_diamond` **non portables en contenu pur** (3 `@Override` :
réparation de bâtiment, `ItemAssistantHammer.java:194`, `:207`, `:423`) et §2.5 classe de même les 4
parchemins (`AbstractItemScroll`, 4 à 5 `@Override`). Ces 6 recettes sont donc **orphelines par
construction** : elles portent fidèlement le contenu Java, mais pointent vers des items que le port a
décidé de ne pas déclarer. À trancher par l'orchestrateur, deux issues possibles et une seule à la fois :
soit les items finissent par être déclarés (contenu nu, sans comportement — la recette marchera, les
parchemins ne feront rien), soit ces 6 fichiers de `crafterrecipes` sont retirés du paquet tant que les
items n'existent pas. En l'état, ils se chargent sans sortie.

Conséquences, d'après le parseur du port lui-même (`src/crafter_recipes/format.rs:39-49`) : un `result`
qui ne résout pas donne une pile vide (la recette se charge mais ne produit rien) ; une entrée qui ne
résout pas est retirée de la recette. Donc **6 recettes chargent sans sortie** et **3 recettes du
parchemin perdent une entrée**. Ce n'est pas un défaut des JSON de `crafterrecipes` : c'est un trou de
`data/minecolonies/horizon/item/`, hors de mon périmètre d'écriture (`data/` appartient à un autre
agent).

- **1 identifiant hors paquet** : `structurize:sceptergold` (`enchanter/scroll_tp.json`, entrée) — c'est
  bien l'id réel (`strukturize-src/.../items/ModItems.java:52`, `register("sceptergold", …)`), et Java
  l'utilise via `com.ldtteam.structurize.items.ModItems.buildTool`
  (`DefaultEnchanterCraftingProvider.java:401`). Il ne résout pas dans ce paquet parce que le namespace
  `structurize` n'est pas le sien (`horizon-mod.toml` : `namespaces = ["minecolonies"]`) : il vient du
  mod Structurize, présent en jeu comme dépendance. Rien à corriger ici, mais à savoir si le port est
  testé sans Structurize.

---

## 4. Ce que je n'ai pas pu vérifier (dit franchement)

- **Les blocs de `additional-output` des `trip` netherworker sont dérivés des tables de butin vanilla**
  1.20.1 (`data/minecraft/loot_tables/entities/*.json`, dans le jar serveur), que ce conteneur n'a pas.
  J'ai vérifié : la partie **blocs** est exacte à chaque niveau contre les pools Java, et les 8 items de
  mobilier sont identiques aux 5 niveaux, ce que la source impose (les pools de mobilier ne dépendent pas
  du niveau, `DefaultNetherWorkerLootProvider.java:177-203`). Le détail `rotten_flesh`/`gold_nugget`/
  `porkchop`/`leather`/`gunpowder`/`ghast_tear`/`ender_pearl`/`magma_cream` est **plausible et
  cohérent**, mais son exactitude par item reste `à vérifier` faute du jar vanilla.
- Le **contenu** des tables `enchanter1..5` et `netherworker/trip1..5` (les `loot_table` du port) n'est pas
  dans mon périmètre ; je n'ai vérifié que la **référence** `loot-table` des recettes.

---

## 5. Corrections faites : aucune

Aucun des 163 fichiers ne diverge de la source Java sur les 16 propriétés du format. Corriger quoi que ce
soit aurait été inventer un écart. Les seuls manques constatés (§3) sont des **fichiers de déclaration
d'items absents** dans `data/minecolonies/horizon/item/`, et `data/` n'est pas dans mon périmètre
d'écriture : ils sont donc signalés, pas fabriqués.

Rien à ajouter à `src/crafter_recipes/MANQUANT.md` : cette tâche n'a révélé **aucune** API manquante côté
SDK (c'est du contenu, pas du code).

---

## 6. Fichiers lus en entier (couverture)

**Code Java lu intégralement** (les providers, ≈2 650 lignes) :
`CustomRecipeProvider.java` (345) ·
`DefaultAlchemistCraftingProvider.java` (48) · `DefaultBakerCraftingProvider.java` (263) ·
`DefaultBlacksmithCraftingProvider.java` (110) · `DefaultChefCraftingProvider.java` (241) ·
`DefaultConcreteMixerCraftingProvider.java` (76) · `DefaultCrusherCraftingProvider.java` (87) ·
`DefaultDyerCraftingProvider.java` (58) · `DefaultEnchanterCraftingProvider.java` (447) ·
`DefaultFarmerCraftingProvider.java` (54) · `DefaultFletcherCraftingProvider.java` (49) ·
`DefaultLumberjackCraftingProvider.java` (47) · `DefaultMechanicCraftingProvider.java` (96) ·
`DefaultNetherWorkerLootProvider.java` (271) · `DefaultRecipeLootProvider.java` (57) ·
`DefaultSifterCraftingProvider.java` (338) · `DefaultStonemasonCraftingProvider.java` (66).

**Extraits lus** (et pourquoi) : `CustomRecipe.java:40-160` (toutes les constantes de propriété),
`:253-300` et `:335-392` (le parse, sauf `:301-334` — le décodage de `additional-output` /
`alternate-output`, déjà décrit par `src/crafter_recipes/format.rs:22-23` que j'ai lu) ·
`ItemStorage.java:55-175` (constructeurs + lecture JSON) · `LootTableAnalyzer.java:1-230` (tri, expansion
des jetons, conditions impossibles) · `ResearchConstants.java:146-190` (les 11 ids de recherche cités) ·
`ModItemsInitializer.java` (lignes citées : 67, 68, 97, 100, 106, 109, 251, 252) ·
`ModEquipmentTypes.java:34-200` · `AbstractBlockGate.java:45-46` ; côté Structurize,
`strukturize-src/.../items/ModItems.java:29,52`.

**Fichiers du port lus octet par octet** (contenu complet affiché et comparé) :
`alchemist/magicpotion.json` · `blacksmith/plate_armor_helmet.json` · `concretemixer/red_concrete_powder.json`
· `enchanter/tome1.json` · `lumberjack/strip_logs.json` · `lumberjack/strip_stems.json` ·
`mechanic/rails.json` · `netherworker/trip1.json` · `sifter/diamond/dirt.json` · `sifter/string/dirt.json`
· `data/minecolonies/horizon/item/resourcescroll.json` · `data/minecolonies/horizon/item/assistanthammer_gold.json`.

**Fichiers du port lus champ par champ (extraction exhaustive de toutes les clés)** : **les 163**, via un
dump complet (chemin → `crafter`, `inputs` avec comptes, `result` + `count`, `loot-table`,
`min/max-building-level`, `tool`, `research-id`, `not-research-id`, `show-tooltip`,
`additional-output`, `alternate-output`, `intermediate`) confronté ligne à ligne au Java de §2.

**Les 10 plus gros** (couverts @§2.1) : `netherworker/trip5` (2 003 o), `trip4` (1 949), `trip3` (1 844),
`trip2` (1 468), `trip1` (1 102), `sifter/diamond/dirt` (1 005), `sifter/iron/dirt` (996),
`sifter/diamond/gravel` (775), `sifter/iron/gravel` (766), `sifter/flint/dirt` (731).

**Les 15 dossiers** (un fichier au moins détaillé @§2.2) : alchemist, baker, blacksmith, chef,
concretemixer, crusher, dyer, enchanter, farmer, fletcher, lumberjack, mechanic, netherworker (via
`trip5`), sifter (via `iron/dirt`), stonemason.
