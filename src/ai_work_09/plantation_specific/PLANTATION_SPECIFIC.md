# PLANTATION_SPECIFIC — les treize modules de plantation spécifiques

Portage de `core/colony/buildings/workerbuildings/plantation/modules/specific/` (MineColonies
1.20.1) vers Horizon 26.3 : bambou, cactus, cacao, canne à sucre, varech, herbe marine,
pickle de mer, baie lumineuse, vigne, vigne torsadée, vigne pleureuse, plantes écarlates,
plantes biscornues. Plus l'étage qui les fait tenir : les cinq familles de
`modules/generic/` et la règle de sélection.

Tout est dans `src/ai_work_09/plantation_specific/`, **aucun autre fichier n'a été touché**.
La ligne `pub mod plantation_specific;` de `src/ai_work_09/mod.rs` était déjà posée par
l'orchestrateur avant mon premier caractère.

---

## 0. État de vérification — à lire avant le reste

**Ce qui est vérifié.** La dernière passe de `port-check plantation_specific` (après
correction de quatre erreurs : `above` non importé dans les tests du bambou, `ItemId` sans
`Display`, trait `Draw` non importé dans `tests.rs`, commentaire de doc suspendu à la fin de
`mod.rs`) ne cite **aucune erreur dans `src/ai_work_09/plantation_specific/`**. Elle a
échoué sur trois erreurs **d'un autre dossier**, qui empêchent de lier le binaire de test :

```text
error[E0432]: unresolved import `mod_api::TextContent`     src/commands/citizen_admin/reply.rs:666
error[E0282]: type annotations needed                      src/entity/visitor/seats.rs:194
error[E0308]: mismatched types                             src/entity/visitor/mod.rs:416
```

**La correction d'import, dans sa forme définitive.** `above` est désormais importé **en tête**
de `crops/bamboo.rs:34` — `use super::super::world::{above, BlockId, ...}` — et non plus dans
le bloc `mod tests`, qui hérite de l'en-tête par `use super::*` (c'est ce qui fait déjà
résoudre `BlockState`, `BlockId`, `FieldWorld`, `Pos` dans les mêmes tests). L'appel
`crate::ai_work_09::plantation_specific::{above, ...}` du bloc de test a été retiré : deux
chemins pour le même nom auraient été une redondance. **Conséquence cosmétique assumée** :
en compilation **sans** `cfg(test)`, `above` n'est plus utilisé par le module parent et peut
produire un `warning: unused import` ; le dossier du dépôt en compte déjà plusieurs
(`src/generation/tags.rs:267`, `src/generation/workers.rs:315`), et ça ne change pas le code
de sortie.

**La première mesure rouge, et ce qu'elle a appris.** `crops::seagrass::tests::the_module_declares_its_identity`
a échoué : `max_working_positions` rendait **20** (le défaut d'`AbstractPlantationModule.java:115-118`)
là où le test attendait **121**. Le Java tranche pour le test :
`BoneMealedPlantModule.java:181-184` surcharge `getMaxWorkingPositions` et rend `MAX_PLANTS`
(`:37`, **121**), donc **toute** culture bonemealée vaut 121 sauf la pickle de mer, qui
surcharge à son tour (`SeapicklePlantModule.java:97-101`, **10**). Mesuré dans tout l'arbre :
ce sont les **deux seules** surcharges de cette méthode (`rg getMaxWorkingPositions modules/`).
Le port les porte maintenant au bon étage : constante `family::bonemealed::MAX_PLANTS` +
`max_working_positions()`, héritée par l'herbe marine, les plantes écarlates et les
biscornues, et surchargée par la pickle. C'était un **oubli de ma part**, pas un test faux :
la famille ne portait pas son override.

**Ce qui n'est pas vérifié.** Ces trois erreurs étant hors de mon périmètre (règle 1), le
binaire de test n'a **jamais été exécuté** de mon côté : le seul résultat de test que j'aie
est celui du rouge ci-dessus, mesuré par l'orchestrateur. En outre, les 16 tests de
`family/` ont été ajoutés **après** la dernière compilation de mon dossier : ils ne sont pas
encore compilés du tout, et c'est le premier endroit où une erreur peut rester. Je ne peux
donc pas écrire « vert », et je ne l'écris pas.

**Un blocage à traiter avant toute compilation.** La ligne de déclaration
`pub mod plantation_specific;` a été **commentée** dans `src/ai_work_09/mod.rs:573` à
19:34 UTC, par le même outil qui a commenté `pub mod citizen_admin;`
(`src/commands/mod.rs:652`) et laissé deux déclarations vides `// TF: pub mod ;`
(`src/game_events/mod.rs:172`, `src/colony_buildings/mod.rs:369`) :

```rust
// TF: pub mod plantation_specific;
```

> **Correction du 17/11/2026 (audit de fidélité).** Ce blocage n'existe plus :
> `src/ai_work_09/mod.rs:573` porte aujourd'hui `pub mod plantation_specific;` **non
> commenté** (mesuré : `grep -n "plantation_specific" src/ai_work_09/mod.rs`). Le
> paragraphe ci-dessus est gardé comme trace de l'état du 16/11, pas comme consigne.

Tant qu'elle était commentée, **rien de ce dossier n'entrait dans le crate** : un
`port-check plantation_specific` rendait `0 passed`, ce qui n'est pas un succès (c'est un
filtre qui ne matche rien). La ligne est hors de mon périmètre (règle 1) : c'est à
l'orchestrateur de la rétablir, et de vérifier au passage les deux `pub mod ;` vides.

À la première compilation complète, l'ordre de lecture utile est :
`ssh deb '/home/zaccou/bin/port-check plantation_specific'` puis, si un test est rouge,
trancher contre le Java et non contre le test.

---

## 1. Ce qui est livré

| Fichier | Lignes | Question qu'il répond | Java |
| --- | ---: | --- | --- |
| `mod.rs` | 473 | le trait commun, `Answer`, les treize modules, la sélection par tag et par bloc | `IPlantationModule`, `AbstractPlantationModule`, `TileEntityPlantationField`, `ModBuildingExtensionsInitializer` |
| `world.rs` | 810 | identifiants de bloc/item, état de bloc, monde-fait, tirage injectable | `Blocks`, `BlockState`, `BlockPos`, `java.util.Random` |
| `refusal.rs` | 255 | les neuf refus nommés, leur clé et leur ligne | (aucun : c'est l'ajout du port) |
| `family/upwards.rs` | 273 | les plantes qui montent | `UpwardsGrowingPlantModule.java` (230 L) |
| `family/downwards.rs` | 219 | les plantes qui descendent | `DownwardsGrowingPlantModule.java` (230 L) |
| `family/bonemealed.rs` | 242 | les plantes qui poussent au bonemeal | `BoneMealedPlantModule.java` (191 L) |
| `family/percentage.rs` | 234 | les plantes qui doivent rester en nombre | `PercentageHarvestPlantModule.java` (204 L) |
| `family/treeside.rs` | 213 | les plantes accrochées à un tronc | `TreeSidePlantModule.java` (180 L) |
| `family/mod.rs` | 61 | la marche commune aux quatre familles | `getPositionToWalkTo`, écrit quatre fois |
| `crops/*.rs` | 3 216 | les treize cultures, une par fichier | `modules/specific/` (977 L) |
| `tests.rs` | 451 | la sélection, les refus, les invariants des treize | — |
| `MANQUANT.md` | — | ce que le port ne peut pas citer ni vérifier | — |

**13 fichiers de cultures** (`crops/`), pas douze : voir §3.

---

## 2. La règle de sélection

Java choisit un module par **tag de champ**, et par rien d'autre :

```text
TileEntityPlantationField.getPlantationFieldEntryFromFieldTag (:167-180)
  parcourir le registre d'extensions, produire les modules de chaque entrée,
  garder la première dont getFieldTag().equals(fieldTag)
  sinon null                                                    (:179)
```

Le tag vient du bloc d'ancrage du champ posé par un blueprint ; le **tag de travail** est la
seconde clé, celle qui sélectionne les positions marquées du blueprint
(`BlockPlantationField.java:191`, `BuildingPlantation.java:102`). Les deux vocabulaires sont
clos, écrits une fois, vingt-six chaînes :
`SchematicTagConstants.getPlantationTags()` (`:82-99`).

Le port expose trois recherches, toutes rendant un refus nommé :

| Fonction | Clé | Java |
| --- | --- | --- |
| `for_field_tag` | tag de champ | `TileEntityPlantationField.java:167-180` (le `null` devient `NoModuleForFieldTag`) |
| `for_work_tag` | tag de travail | pas de recherche en Java : le tag lit les positions (`BlockPlantationField.java:191`) ; ajout du port |
| `for_block` | bloc à planter | pas de recherche en Java : **ajout du port**, c'est la question du brief |

`for_block` s'appuie sur `SpecificModule::planted_block`, qui n'est pas `item()` : le cacao
plante `minecraft:cocoa` avec l'item `minecraft:cocoa_beans`, la baie lumineuse plante
`minecraft:cave_vines` avec l'item `minecraft:glow_berries`. Confondre les deux clés aurait
fait répondre « aucun module » à la question la plus utile.

**Test du brief** : un bloc inconnu rend un refus nommé, jamais un `None` muet —
`tests::an_unknown_block_is_refused_and_never_answers_none` essaie
`minecraft:diamond_block`, `minecraft:wheat`, `minecolonies:blockhutplantation` et l'air, et
exige `Refusal::NoModuleForBlock { block }` à chaque fois, avec l'identifiant dans le refus
et dans son message.

### Les treize cultures

| # | Module | `field_tag` / `work_tag` | Item → bloc | Famille | Limite |
| ---: | --- | --- | --- | --- | ---: |
| 1 | `sugar_cane` | `sugar_field` / `sugar` | `sugar_cane` → `sugar_cane` | montante, min 3, pas de max | 10 |
| 2 | `cactus` | `cactus_field` / `cactus` | `cactus` → `cactus` | montante, min 3, pas de max | 10 |
| 3 | `bamboo` | `bamboo_field` / `bamboo` | `bamboo` → `bamboo` | montante, **min 6, max 16** | 10 |
| 4 | `cocoa` | `cocoa_field` / `cocoa` | fève → `cocoa` | arborescente | 5 |
| 5 | `vine` | `vine_field` / `vine` | `vine` → `vine` | pourcentage **20 %** | 5 |
| 6 | `kelp` | `kelp_field` / `kelp` | `kelp` → `kelp` | montante, min 2, max 25, **dans l'eau** | 10 |
| 7 | `seagrass` | `seagrass_field` / `seagrass` | `seagrass` → `seagrass` | bonemealée 50 % | 1 |
| 8 | `sea_pickle` | `seapickle_field` / `seapickle` | `sea_pickle` → `sea_pickle` | bonemealée 50 % + décision | 1 |
| 9 | `glow_berries` | `glowb_field` / `glowb_vine` | baie → `cave_vines` | descendante, min 3 | 10 |
| 10 | `weeping_vines` | `weepv_field` / `weepv_vine` | `weeping_vines` | descendante, min 2, max 25 | 10 |
| 11 | `twisting_vines` | `twistv_field` / `twistv_vine` | `twisting_vines` | montante, min 2, max 25 | 10 |
| 12 | `crimson_plants` | `crimsonp_field` / `crimsonp_ground` | `crimson_fungus` | bonemealée **35 %** | 1 |
| 13 | `warped_plants` | `warpedp_field` / `warpedp_ground` | `warped_fungus` | bonemealée 35 % | 1 |

Les cinq limites (5, 5, 10, 10, 1) sont celles que `crate::ai_work_09::planter::ACTION_LIMITS`
citait déjà sans les implémenter ; elles sont maintenant tenues par les familles et testées
(`tests::the_action_limit_is_the_one_of_the_family`).

---

## 3. Trois prémisses du brief qui ne tiennent pas

### 3.1 « douze fichiers, 977 lignes » — il y en a treize

Mesure : `ls modules/specific/*.java | wc -l` donne **13**, `wc -l` donne **977**. La liste
du brief nomme douze classes et oublie `WeepingVinesPlantModule.java` (79 lignes) ; c'est
donc le *total* qui est juste et la *liste* qui perd une entrée. Le module manquant est
enregistré (`ModBuildingExtensionsInitializer.java:57-59`), il a son tag de champ
(`weepv_field`, `SchematicTagConstants.java:73`) et son blueprint : il est porté
(`crops/weeping_vines.rs`). Sans lui, une plantation de vigne pleureuse aurait rendu
`NoModuleForFieldTag`.

### 3.2 « le cactus refuse un sol qui n'est pas du sable » — pas dans le module

`CactusPlantModule.java` fait 46 lignes et surcharge **deux** méthodes : `isValidHarvestBlock`
(`:35-39`) et `getRequiredTool` (`:41-45`). Il ne regarde **jamais** le sol :
`isValidPlantingBlock` reste celui de la famille, « de l'air au-dessus »
(`UpwardsGrowingPlantModule.java:113-116`). Et l'appelant ne le regarde pas non plus :
`EntityAIWorkPlanter.handlePlantingAction` (`:301-327`) fait `setBlockAndUpdate` sans test de
survie.

La règle du sable est donc **de vanilla** (`CactusBlock.canSurvive`), et le port la range
là où elle est : hors de la décision, dans `SpecificModule::precondition`, avec
`Refusal::SoilNotSand` (`crops/cactus.rs`, test
`a_soil_that_is_not_sand_is_refused_by_name`). Le test qui compte, lui, vérifie les deux
étages : `the_module_itself_does_not_look_at_the_soil` montre que la décision répond
`PLANT` sur de la terre, exactement comme Java.

### 3.3 « le cacao exige un tronc de jungle » — Java rend un état sans face

`CocoaPlantModule.getPlantingBlockState` (`:52-63`) cherche bien un `JUNGLE_LOG` au nord, au
sud, à l'ouest puis à l'est, et pose sa direction dans `FACING`. Mais son `orElse(blockState)`
(`:62`) rend l'état **inchangé** quand il n'en trouve aucun : pas de face, donc un bloc que
vanilla casse. Java le pose quand même. Le port garde `planting_state` identique (test
`without_a_trunk_the_state_is_returned_unchanged`) et nomme la pose impossible dans
`precondition` (`Refusal::NoJungleLog`, test `a_cocoa_without_a_trunk_is_refused_at_placement`).

### 3.4 (bonus) « un refus quand la place est prise » — Java dégage, il ne refuse pas

`isValidClearingBlock` = `!isValidHarvestBlock` (`UpwardsGrowingPlantModule.java:124-127`) :
une position occupée par autre chose rend `CLEAR`, et le planteur la nettoie. Le port répond
la **même** action et ajoute `Refusal::SpotTaken { at }` pour dire quoi. L'action ne change
pas ; seul le nom est nouveau (`Answer::clear`).

---

## 4. Ce que le port ajoute au Java — quatre choses, comptées

| Ajout | Où | Change quoi ? |
| --- | --- | --- |
| `Answer { work, why }` : chaque `NONE` porte son refus | `mod.rs` | **rien** : `work` est exactement `PlantationModuleResult`, le planteur déjà porté le lit tel quel |
| `Refusal::SpotTaken` sur les `CLEAR` | `Answer::clear` | rien non plus : l'action reste `CLEAR` |
| `SpecificModule::precondition` (`SoilNotSand`, `NoJungleLog`) | `crops/cactus.rs`, `crops/cocoa.rs` | **change** : Java pose un bloc que vanilla casse et perd l'item ; le port ne le pose pas |
| `SpecificModule::planted_block` | les treize | rien : c'est une clé de recherche, pas une décision |

Les deux refus de `precondition` sont les seuls endroits de ce dossier où le port ne fait
pas ce que Java fait. Ils sont justifiés par la perte d'item (`EntityAIWorkPlanter.java:318-322`)
et ils sont **désactivables** : un appelant qui veut le comportement Java n'appelle pas
`precondition`.

---

## 5. Constats mesurés sur le Java

Sept choses que la lecture a rendues et que le code porte explicitement.

1. **La troisième branche de `PercentageHarvestPlantModule.decideWorkAction` est morte.**
   `isValidClearingBlock` est `!isValidHarvestBlock` (`:116-119`), donc si le test de `:85` est
   faux, celui de `:90` est vrai. `NONE` (`:95`) est inatteignable dans toute la famille. Le
   port ne recopie pas la branche morte (`family/percentage.rs::Step` a trois variantes) et le
   dit sur place. Le cacao, lui, surcharge le dégagement (`:71-75`), donc **chez lui** `NONE`
   est atteignable — c'est le seul `NONE` de cette famille, et il porte `NotRipe`.
2. **`BONEMEAL` ne vise pas le bloc qu'il regarde.** `decideWorkAction` interroge
   `workingPosition.above()` (`BoneMealedPlantModule.java:80`) et `decideFieldWork` répond
   `.bonemeal(workingPosition)` (`:66`) : l'action tombe sur le **sol**. L'herbe marine
   remonte d'un bloc dans `applyBonemeal` (`SeagrassPlantModule.java:58`), la pickle aussi
   (`SeapicklePlantModule.java:114`). Deux positions distinctes, testées
   (`crops/seagrass.rs::water_above_the_seabed_is_bone_mealed_on_the_seabed`).
3. **La pickle de mer récolte n'importe quoi.** Son `isValidHarvestBlock` (`:76-83`) rend
   `PICKLES >= 4` pour une pickle, et `super` — `!isAir()` — sinon. Toute obstruction
   au-dessus est donc « récoltable » : c'est ainsi que le champ se nettoie. Gardé tel quel
   (`crops/sea_pickle.rs::anything_else_above_a_position_is_harvested`), et le `NONE` de
   cette culture en devient inatteignable.
4. **Le varech est le seul module qui surcharge `isValidPlantingBlock`** (`:56-60`), et c'est
   pour ça que la famille porte `planting` comme un champ au lieu de « de l'air » en dur.
   C'est aussi le seul qui ne rend pas la position de travail pour la marche
   (`:80-94` : premier air de la colonne, donc la surface).
5. **`getValidWorkingPositions` ne mélange pas — sauf pour l'arborescente.**
   `AbstractPlantationModule.java:93-107` tronque dans l'ordre ; `TreeSidePlantModule.java:
   155-170` mélange, **puis** tronque (les positions marquées deviennent les cases d'air
   voisines). Deux comportements, deux tests.
6. **Les deux plantes du Nether sont le même fichier.** `CrimsonPlantsPlantModule.java` et
   `WarpedPlantsPlantModule.java` font 58 lignes chacun et ne diffèrent que par des noms
   (`:21`, `:26-36`, `:42`, `:50`). Le port garde deux modules distincts (deux tags, deux
   items, deux blocs) et **une** paire de crochets : ceux de la famille
   (`bonemealed::any_block`, `bonemealed::air_only`). Recopier les deux fonctions aurait été
   la deuxième copie d'une règle de `BoneMealedPlantModule.java:101-104`.
7. **Trois cultures ne demandent aucune recherche.** Canne à sucre, cactus et pickle de mer
   ne surchargent pas `getRequiredResearchEffect` et rendent le `null` d'
   `AbstractPlantationModule.java:87-91` ; les dix autres se partagent quatre effets
   (`plantationjungle`, `plantationsea`, `plantationnether`, `plantationexotic`).
   `tests::four_research_effects_and_three_crops_that_need_none` le mesure.
8. **Le nombre de positions de travail n'est pas 20 partout.** `getMaxWorkingPositions` n'a
   que **deux** surcharges dans tout `modules/` : `BoneMealedPlantModule` rend
   `MAX_PLANTS` = **121** (`:37`, `:181-184`) — donc **toutes** les cultures bonemealées
   sauf une — et `SeapicklePlantModule` rend **10** (`:37`, `:97-101`). Les onze autres
   cultures gardent le défaut d'`AbstractPlantationModule.java:115-118` : 20. Ce constat
   vient d'un test rouge (`crops/seagrass.rs`) qui a pris la famille en défaut : le port
   n'avait pas porté l'override. Trois champs de blueprint à 121 positions ne sont pas
   trois champs à 20, et un `getValidWorkingPositions` qui tronque à 20 perd 101 positions
   en silence — c'est exactement le genre d'écart qu'un test par constante attrape.

---

## 6. Les refus nommés (neuf) et leurs tests

| Refus | Famille | Java | Test |
| --- | --- | --- | --- |
| `NoModuleForFieldTag` | sélection | `TileEntityPlantationField.java:167-180` | `tests.rs` |
| `NoModuleForWorkTag` | sélection | `SchematicTagConstants.java:82-99` | `tests.rs` |
| `NoModuleForBlock` | sélection | port (la question du brief) | `tests.rs` |
| `SpotTaken` | décision (`CLEAR`) | `UpwardsGrowingPlantModule.java:93-96` | `refusal.rs`, bambou, cactus, varech, cocoa |
| `MinimumLengthNotReached` | décision (`NONE`) | `UpwardsGrowingPlantModule.java:158-162` | bambou, cactus, canne, varech, torsadée, baie, pleureuse |
| `NotRipe` | décision (`NONE`) | `CocoaPlantModule.java:77-86` | `cocoa.rs`, `family/treeside.rs` |
| `NothingToBonemeal` | décision (`NONE`) | `BoneMealedPlantModule.java:86-91` | seagrass |
| `SoilNotSand` | précondition | vanilla `CactusBlock.canSurvive` | `cactus.rs` |
| `NoJungleLog` | précondition | `CocoaPlantModule.java:55-62` | `cocoa.rs` |

Chaque refus porte `key()` (clé stable `plantation_specific.refusal.*`), `java()` (sa ligne)
et un `Display` qui écrit la donnée qui l'a déclenché.

---

## 7. Les tests — 146

| Fichier | Tests | Ce qu'ils couvrent |
| --- | ---: | --- |
| `tests.rs` | 21 | sélection (3 refus), unicité des treize, vocabulaire des 26 tags, limites d'action, **maximum de positions par culture** (20 / 121 / 10), recherche, préconditions, invariants (`NONE` ⇒ refus, `CLEAR` ⇒ `SpotTaken`), tirages |
| `world.rs` | 13 | air par défaut, sable du tag, `directionFromDelta` axe par axe, voisins, fluide, défauts vanilla, voisin plein, faces de vigne, tirages bornés |
| `crops/bamboo.rs` | 8 | plantation en colonne, récolte à `above(2)`, min 6, `BAMBOO_SAPLING`, mesure sur 16, tirage, dégagement |
| `crops/cocoa.rs` | 11 | face vers le tronc, ordre nord/sud/ouest/est, `orElse`, précondition, maturité (0, 1, 2), dégagement, expansion des positions, doublon |
| `crops/kelp.rs` | 8 | plantation dans l'eau, fond sec, min 2, surface pour la marche, colonne scellée, mesure sur 25 |
| `crops/seagrass.rs` | 8 | bonemeal sur le sol, récolte au-dessus, `TALL_SEAGRASS`, fluide, pierre, bonemeal vanilla seul, chance 50 %, récolte sans dé, **121 positions** |
| `crops/sea_pickle.rs` | 8 | eau → plantation prioritaire, pickle pleine, bonemeal, intrusion, dix positions |
| `crops/vine.rs` | 8 | cinq faces, aucune face, récolte, 20 %, seuil, dégagement, plantation |
| `crops/sugar_cane.rs` | 7 | plantation, récolte à 3, jeune, dégagement, identité, marche, pas de tirage |
| `crops/cactus.rs` | 7 | sable/red_sand, refus nommé, module aveugle au sol, récolte à 3, jeune, pas de tirage |
| `crops/crimson_plants.rs` | 7 | récolte, racines, bonemeal, 35 %, compost, identité (121 positions) |
| `crops/glow_berries.rs` | 6 | plantation sous plafond, récolte à 2, court, pas de tirage, dégagement |
| `crops/weeping_vines.rs` | 5 | récolte à 2, court, plantation, mesure sur 25 |
| `crops/twisting_vines.rs` | 5 | récolte, court, plantation, tirage 5/25 |
| `crops/warped_plants.rs` | 5 | récolte, racines, bonemeal, 35 %, identité (121 positions) |
| `family/upwards.rs` | 3 | trou dans la colonne, rapport hauteur/max, plantation prioritaire |
| `family/treeside.rs` | 4 | `NONE` du pas mûr, récolte, tronc sans maximum, aucune case d'air |
| `family/bonemealed.rs` | 4 | chance ramenée à 1, ramenée à 100, récolte sans dé, liste vide |
| `family/percentage.rs` | 3 | champ à son minimum, `CLEAR` d'abord, minimum ramené à 100 |
| `family/downwards.rs` | 2 | mesure descendante, trou |
| `refusal.rs` | 3 | neuf clés uniques, source citée, `Display` |

Le test du brief — *« le bambou se plante par colonne à la hauteur du Java, le cactus refuse
un sol qui n'est pas du sable, le cacao exige un tronc de jungle dans la bonne direction, un
bloc inconnu rend un refus nommé »* — est en quatre morceaux :
`crops/bamboo.rs::the_bamboo_is_planted_one_block_above_the_working_position` +
`six_bamboos_are_harvested_at_the_third_block`,
`crops/cactus.rs::a_soil_that_is_not_sand_is_refused_by_name`,
`crops/cocoa.rs::a_cocoa_hangs_towards_the_jungle_log` +
`a_cocoa_without_a_trunk_is_refused_at_placement`,
`tests.rs::an_unknown_block_is_refused_and_never_answers_none`.

---

## 8. Ce qui n'est pas fait

- **Le raccordement au planteur.** `crate::ai_work_09::planter` lit
  `crate::ai_work_09::facts::FieldWork` ; le pont est une ligne
  (`facts.decided = Some(module.decide_field_work(&world, pos).work)`) mais il vit dans
  `planter.rs` / `facts.rs`, que je n'ai pas le droit d'écrire. Tant qu'il n'est pas posé,
  ces treize modules sont testés et inutilisés.
- **Le pont vers le monde réel** : `FieldWorld` est rempli par l'appelant. Les requêtes
  exactes sont nommées dans `MANQUANT.md` §2 (`level_block`, `level_block_property`,
  `level_fluid_state`, et `level_block_face_sturdy` pour les cinq faces de la vigne).
- **Les valeurs vanilla ne sont pas citées** : six constantes viennent de Minecraft 1.20.1,
  dont ce dépôt n'a pas les sources (`MANQUANT.md` §1). Si l'une est fausse, c'est ici qu'il
  faudra corriger, pas dans les tests.
- **`applyBonemeal` n'est pas porté** : c'est une écriture au monde
  (`BoneMealItem.applyBonemeal`, `BoneMealItem.growWaterPlant` pour l'herbe marine), et ce
  dossier ne fait aucune écriture. La position que Java lui donne est portée, elle
  (`Answer::done(..., PlantAction::Bonemeal, working_position)`).
