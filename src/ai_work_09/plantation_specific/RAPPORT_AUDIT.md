# Audit de fidélité — `plantation_specific`

Relecture ligne à ligne du dossier contre les sources Java de MineColonies 1.20.1.
**Aucun portage neuf** : ce document rend compte de ce qui a été vérifié, de ce qui était
faux, et de ce qui reste hors de portée.

Date : 17/11/2026. Périmètre d'écriture : `src/ai_work_09/plantation_specific/` seulement.

---

## 1. Méthode

### 1.1 Chemins réels (les chemins du brief sont ceux de l'hôte)

Le brief donne `/home/zaccou/opencode-server/workspace/…` ; dans ce conteneur les mêmes
arbres sont montés sous `/workspace/…`. Toutes les mesures ci-dessous portent sur :

| Ce que le brief annonce | Chemin réellement lu |
| --- | --- |
| `…/workspace/port-minecolonies` | `/workspace/port-minecolonies` |
| `…/workspace/minecolonies-src` | `/workspace/minecolonies-src` |

Les deux chemins de modules Java du brief **n'existent pas** tels quels :
`modules/AbstractPlantationModule.java` et `modules/BoneMealedPlantModule.java` ne sont pas
dans `modules/`, ils sont dans `plantation/AbstractPlantationModule.java` et
`modules/generic/BoneMealedPlantModule.java`. `PlantationModule.java` n'existe nulle part
sous ce nom ; la classe qui porte la règle de résultat est
`IPlantationModule.PlantationModuleResult` (`IPlantationModule.java:209-439`).

### 1.2 Ce que j'ai fait, dans cet ordre, pour chaque règle

1. ouvrir le `fichier.java:ligne` posé au-dessus du code Rust ;
2. lire le Java à cette ligne **avant** de relire le Rust ;
3. re-dériver la règle depuis le Java (borne, ordre de parcours, refus nommé, constante,
   cas vide, valeur de retour, maximum de positions) ;
4. comparer au Rust, puis corriger la divergence ou la référence.

Un test vert ne tranche rien ici : **c'est la lecture du Java qui tranche**. Aucun test
n'a été modifié pour faire passer une implémentation ; aucun test n'a eu besoin de l'être
(voir §5).

### 1.3 Mesure mécanique des références

Les citations ont été extraites par script, pas à l'œil :

- **253** citations au format `fichier.java:ligne` dans les `.rs` et les `.md` du dossier ;
  toutes pointent bien dans un fichier existant du dépôt (aucune ligne inventée, aucun
  fichier fantôme) ;
- puis, pour chacune, le **contenu de la ligne Java visée** a été affiché à côté du symbole
  Rust qui la cite. C'est ce tableau qui a rendu les erreurs : beaucoup de citations
  pointaient une ligne **valide mais d'un autre symbole** — le pire cas, parce qu'un
  relecteur pressé y voit un numéro plausible.

Résultat : **50 références fausses corrigées** (§4.1) et **15 valeurs fausses** sur 10 faits
distincts (§4.2). Les citations qui ne portaient pas de nom de fichier (les 13 `EXTENSION`
des cultures) ont été vérifiées séparément : elles étaient **toutes** fausses, décalées des
lignes de `ModBuildingExtensionsInitializer.java` au lieu de celles de
`BuildingExtensionRegistries.java`.

### 1.4 Compilation

**Aucune compilation n'a été lancée** (règle 2 du brief). Je ne peux donc pas écrire
« vert » : le dossier n'a pas été compilé de mon fait, et les tests n'ont pas été exécutés
pendant cet audit. Les corrections sont des commentaires de documentation et des chaînes
de test ; aucune signature, aucun type, aucun corps de fonction de décision n'a changé.

---

## 2. Prémisses du brief qui ne tiennent pas

1. **« les douze modules de culture »** — le dossier en contient **treize** (mesure :
   `ls modules/specific/*.java | wc -l` → 13 ; `wc -l` → 977). `WeepingVinesPlantModule.java`
   manque à la liste du brief et est bien porté. Le commentaire de `mod.rs` qui disait
   « **quatorze** » était faux dans l'autre sens : corrigé (§4.2).
2. **`PlantationModule.java`** n'existe pas ; les deux méthodes qui portent réellement la
   décision sont `AbstractPlantationModule` (les 7 défauts) et les cinq familles de
   `modules/generic/`.
3. **« le cactus refuse un sol qui n'est pas du sable »** — confirmé faux côté module :
   `CactusPlantModule.java` ne surcharge que `isValidHarvestBlock` (`:35-39`) et
   `getRequiredTool` (`:41-45`). La règle du sable est dans `CactusBlock.canSurvive`
   (vanilla, hors sources) et le port la porte **hors** de la décision, dans
   `precondition`. Vérifié, pas contourné.
4. **« le cacao exige un tronc de jungle dans la bonne direction »** — à moitié faux : le
   module cherche bien le tronc (`CocoaPlantModule.java:55-62`), mais son `orElse(blockState)`
   (`:62`) rend un état **sans face** quand il n'y en a pas, et `handlePlantingAction`
   (`EntityAIWorkPlanter.java:301-327`) le pose sans test de survie. La précondition du port
   est donc un ajout, pas une fidélité.
5. **« un refus quand la place est prise »** — faux : Java répond `CLEAR` et dégage
   (`UpwardsGrowingPlantModule.java:93-96`). Le port fait la même chose et ajoute le nom.
6. **`PLANTATION_SPECIFIC.md` §0 annonçait un blocage** (`pub mod plantation_specific;`
   commenté). Ce blocage **n'existe plus** : `src/ai_work_09/mod.rs:573` porte la
   déclaration non commentée. Le paragraphe est gardé comme trace datée, avec une
   correction datée.

---

## 3. Tableau de relecture — 66 règles

`Rust` = symbole du port ; `Java` = source qui porte la règle (fichier:ligne réelle,
revérifiée) ; verdict = **fidèle**, **divergent** (corrigé), **absent** (non porté).

### AbstractPlantationModule (le socle)

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 1 | `DEFAULT_MAX_PLANTS = 20` | `AbstractPlantationModule.java:29`, `:115-118` | fidèle |
| 2 | `plants_to_request` = `(pile+3)/4` | `:82-85` (`ceil(getMaxStackSize()/4d)`) | fidèle (16 pour 64, vérifié entier pour 63 et 1) |
| 3 | `required_research()` défaut `None` | `:88-90` (`return null`) | fidèle |
| 4 | `valid_working_positions` = troncature | `:94-107` | fidèle (le `break` sur `size == i` est `take(limit)`) |
| 5 | `valid_bonemeal()` défaut vide | `:120-124` | fidèle |
| 6 | `position_to_walk_to` défaut = position reçue | `:126-130` | fidèle — **et Java lui passe `getActionPosition()`** (`EntityAIWorkPlanter.java:209`), documenté depuis cet audit |
| 7 | `planting_state` défaut = état reçu | `:132-136` | fidèle |
| 8 | `applyBonemeal` | `:137-143` | absent — écriture au monde, `MANQUANT.md` §4 |
| 9 | `hashCode`/`equals` | `:159-180` | absent — sans objet sans collection d'extensions |

### Famille montante (`family/upwards`)

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 10 | ordre `PLANT` → `CLEAR` → `HARVEST` → `NONE` | `UpwardsGrowingPlantModule.java:85-104` | fidèle |
| 11 | `PLANT` à `above()` | `:66-68` | fidèle |
| 12 | `HARVEST` à `above(2)` | `:63-65` | fidèle |
| 13 | `CLEAR` à `above()` | `:69-71` | fidèle |
| 14 | `isValidClearingBlock` = `!isValidHarvestBlock` | `:124-127` | fidèle |
| 15 | branche simple de `canHarvest` | `:158-162` | fidèle |
| 16 | branche au tirage : boucle `min..=max` | `:142-157` | fidèle |
| 17 | la mesure s'arrête au premier trou | `:144-153` | fidèle |
| 18 | `next_working_position` : boucle avec tirage | `:197-208` | fidèle |
| 19 | `action_limit` = 10 | `:211-214` | fidèle |
| 20 | `position_to_walk_to` : N, S, O, E puis soi-même | `:223-229` | fidèle |

### Famille descendante (`family/downwards`)

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 21 | miroir exact de la montante | `DownwardsGrowingPlantModule.java:58-104` | fidèle |
| 22 | `HARVEST` à `below(2)` | `:63-65` | fidèle |
| 23 | `PLANT`/`CLEAR` à `below()` | `:66-71` | fidèle |
| 24 | mesure descendante, même boucle | `:142-157` | fidèle |
| 25 | `next_working_position` + `action_limit` 10 | `:197-214` | fidèle |

### Famille bonemealée (`family/bonemealed`)

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 26 | décision sur `above()` uniquement | `BoneMealedPlantModule.java:78-92` | fidèle |
| 27 | `BONEMEAL` vise **le sol**, pas le bloc regardé | `:66` + `:80` | fidèle (les deux positions restent distinctes) |
| 28 | `HARVEST` à `above()` | `:65` | fidèle |
| 29 | chance ramenée à `[1, 100]` | `:132` | fidèle |
| 30 | le dé est jeté **avant** le test de liste vide | `:133-134` | fidèle (un champ vide consomme quand même un tirage) |
| 31 | quelque chose à récolter ⇒ pas de dé | `:121-126` | fidèle |
| 32 | index `nextInt(0, size)` | `:136-139` | fidèle |
| 33 | chance par défaut 50 | `:32`, `:163-166` | fidèle |
| 34 | `MAX_PLANTS` = 121 | `:37`, `:181-184` | fidèle |
| 35 | `action_limit` = 1 | `:169-172` | fidèle |
| 36 | bonemeal valide = `BONE_MEAL` + `compost` | `:186-190` | fidèle **dans les deux cultures du Nether** ; le défaut de la famille n'est pas écrit dans la famille (écart de structure, aucun effet mesuré) |

### Famille à pourcentage (`family/percentage`)

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 37 | décision sur la position elle-même | `PercentageHarvestPlantModule.java:77-96` | fidèle |
| 38 | la 3ᵉ branche (`:90-93`) est inatteignable | `:95`, `:116-119` | fidèle (constat, la branche morte n'est pas recopiée) |
| 39 | mélange de la liste | `:132` | fidèle (`CollectorUtils.toShuffledList` = `ArrayList` + `Collections.shuffle`, vérifié) |
| 40 | `minimum` = `ceil(clamp(%,0,100)/100 × n)` | `:135-136` | fidèle |
| 41 | `CLEAR` rend la position tout de suite | `:140-144` | fidèle |
| 42 | `min > récoltables` : exclure le voisinage 7 | `:151-161` | fidèle (même ordre : position, dessus, dessous, N, S, O, E) |
| 43 | `min < récoltables` : un récoltable déjà voisin | `:162-171` | fidèle (`orElse(get(0))` compris) |
| 44 | `min == récoltables` : rien | `:173` | fidèle |
| 45 | `action_limit` = 5 | `:177-180` | fidèle |

### Famille arborescente (`family/treeside`)

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 46 | ordre `PLANT` → `CLEAR` → `HARVEST` → `NONE` | `TreeSidePlantModule.java:77-96` | fidèle |
| 47 | `NONE` réellement atteignable (cacao pas mûr) | `:95` + `CocoaPlantModule.java:74` | fidèle |
| 48 | positions de travail = cases d'air voisines, mélangées, tronquées | `:156-170` puis `:93-107` | fidèle (`HashSet` ⇒ dédoublonnage ; l'ordre d'un `HashSet` n'est pas spécifié, le mélange l'efface) |
| 49 | `action_limit` = 5 | `:144-147` | fidèle |
| 50 | `position_to_walk_to` | `:173-179` | fidèle |

### Cultures et vocabulaire

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 51 | bambou : min 6, max 16, `BAMBOO`/`BAMBOO_SAPLING`, hache | `BambooPlantModule.java:30`, `:35`, `:53`, `:57-66`, `:74-78` | fidèle |
| 52 | cactus : `CACTUS`, outil `none`, **aucun test de sol** | `CactusPlantModule.java:38`, `:44` | fidèle (la précondition est un ajout déclaré) |
| 53 | canne à sucre : `SUGAR_CANE`, min 3, pas de max | `SugarCanePlantModule.java:38` + `Upwards:32` | fidèle |
| 54 | cacao : `FACING` vers le premier tronc N, S, O, E ; `orElse` inchangé | `CocoaPlantModule.java:55-62` | fidèle |
| 55 | cacao : mûr = `!isRandomlyTicking` ; dégagement = « pas du cacao » | `:83`, `:74` | fidèle (âge 2 = valeur vanilla, non citée) |
| 56 | vigne : cinq faces dans l'ordre UP, N, S, O, E ; 20 % ; cisailles | `VinePlantModule.java:55-59`, `:77`, `:63-66` | fidèle (prédicat de face simplifié, `MANQUANT.md` §2) |
| 57 | varech : plantation dans `WATER`, min 2, max 25, marche par la colonne | `KelpPlantModule.java:59`, `:36`, `:41`, `:85-93` | fidèle (boucle `i < max+1` = 0..25) |
| 58 | herbe marine : fluide eau **et** `SEAGRASS`/`TALL_SEAGRASS` ; bonemeal sur `WATER` ; `BONE_MEAL` seul ; 121 positions | `SeagrassPlantModule.java:71`, `:77`, `:85` | fidèle |
| 59 | pickle : `WATER` au-dessus ⇒ `PLANT` ; `PICKLES >= 4` ; sinon tout bloc non vide ; 10 positions ; `BONE_MEAL` seul | `SeapicklePlantModule.java:64-68`, `:78-82`, `:89-94`, `:98-101`, `:108` | fidèle |
| 60 | baie lumineuse : `CAVE_VINES`/`CAVE_VINES_PLANT`, min 3, pas de max | `GlowBerriesPlantModule.java:41` | fidèle |
| 61 | pleureuse / torsadée : min 2, max 25, deux blocs reconnus | `WeepingVinesPlantModule.java:30`, `:35`, `:53` | fidèle |
| 62 | écarlate / biscornue : 35 %, crochets de la famille, 121 positions | `CrimsonPlantsPlantModule.java:26`, `:42` | fidèle |
| 63 | ordre des treize modules | `ModBuildingExtensionsInitializer.java:25-71` | fidèle |
| 64 | 26 tags, 13 champs + 13 travaux, dans l'ordre | `SchematicTagConstants.java:82-99` | fidèle |
| 65 | 4 effets de recherche, 3 cultures sans | `ResearchConstants.java:153-156` | fidèle (mesuré : `Cactus`, `Seapickle`, `SugarCane` ne surchargent pas) |
| 66 | identifiants d'extension | `BuildingExtensionRegistries.java:24-37` | **divergent** — valeurs justes, 13 citations fausses (§4.1) |

> Les lignes 1-66 comptent **66 règles** relues ; le brief en demandait au moins 40.

---

## 4. Divergences corrigées

### 4.1 Références fausses — 50 corrections

Format : `fichier:ligne` **après** correction ; « avant » est le texte remplacé ;
« Java » est la ligne réelle, vérifiée.

#### 4.1.1 Les treize identifiants d'extension (13)

Toutes les cultures citaient `BuildingExtensionRegistries.PLANTATION_*_FIELD_ID` avec la
ligne de `ModBuildingExtensionsInitializer.java` (l'endroit où l'entrée est **créée**), pas
celle de la constante. Les deux fichiers sont décalés, et le numéro restait plausible.

| Rust (après) | Avant | Java réel |
| --- | ---: | ---: |
| `crops/sugar_cane.rs:27` | `:27` | `BuildingExtensionRegistries.java:25` |
| `crops/cactus.rs:32` | `:29` | `:26` |
| `crops/bamboo.rs:37` | `:32` | `:27` |
| `crops/cocoa.rs:45` | `:35` | `:28` |
| `crops/vine.rs:45` | `:39` | `:29` |
| `crops/kelp.rs:39` | `:42` | `:30` |
| `crops/seagrass.rs:44` | `:45` | `:31` |
| `crops/sea_pickle.rs:47` | `:49` | `:32` |
| `crops/glow_berries.rs:40` | `:53` | `:33` |
| `crops/weeping_vines.rs:32` | `:57` | `:34` |
| `crops/twisting_vines.rs:28` | `:61` | `:35` |
| `crops/crimson_plants.rs:32` | `:65` | `:36` |
| `crops/warped_plants.rs:31` | `:69` | `:37` |

#### 4.1.2 `mod.rs` (21)

| Rust (après) | Avant | Java réel | Ce que la citation désigne |
| --- | ---: | ---: | --- |
| `mod.rs:40` | `:164-179` | `TileEntityPlantationField.java:167-180` | `getPlantationFieldEntryFromFieldTag` |
| `mod.rs:158` | `:209-323` | `IPlantationModule.java:209-439` | la classe `PlantationModuleResult` entière |
| `mod.rs:232` | `:141-160` | `AbstractPlantationModule.java:159-180` | `hashCode`/`equals` |
| `mod.rs:236` | `:129-134` | `AbstractPlantationModule.java:137-143` | `applyBonemeal` |
| `mod.rs:240` | `:27-44` | `BuildingExtensionRegistries.java:24-37` | les identifiants d'entrée |
| `mod.rs:244` | `:63-68` | `AbstractPlantationModule.java:63-67` | `getFieldTag` |
| `mod.rs:248` | `:70-74` | `AbstractPlantationModule.java:69-73` | `getWorkTag` |
| `mod.rs:251` | `:76-81` | `AbstractPlantationModule.java:75-79` | `getItem` |
| `mod.rs:258` | `:322` | `EntityAIWorkPlanter.java:316` | `BlockUtils.getBlockStateFromStack(...)` |
| `mod.rs:278` | `:104-108` | `AbstractPlantationModule.java:120-124` | `getValidBonemeal` |
| `mod.rs:297` | `:93-107` (nu) | `AbstractPlantationModule.java:93-107` | citation désambiguïsée |
| `mod.rs:315` | `:57-62` | `IPlantationModule.java:69-75` | `getNextWorkingPosition` |
| `mod.rs:328` | `:47-54` | `IPlantationModule.java:60-67` | `decideFieldWork` |
| `mod.rs:331` | `:88-91` | `IPlantationModule.java:100-107` | `getPositionToWalkTo` |
| `mod.rs:332` | `:135-139` | `AbstractPlantationModule.java:127-130` | défaut de `getPositionToWalkTo` |
| `mod.rs:346` | `:97-103` | `IPlantationModule.java:109-116` | `getPlantingBlockState` |
| `mod.rs:348` | `:123-127` | `AbstractPlantationModule.java:132-136` | défaut de `getPlantingBlockState` |
| `mod.rs:437` | `:164-179` | `TileEntityPlantationField.java:167-180` | recherche par tag |
| `mod.rs:451` | `:193-196` | `BlockPlantationField.java:192-197` | l'avertissement « aucune position » |
| `mod.rs:471` | `:27-44` | `BuildingExtensionRegistries.java:24-37` | identifiants d'entrée |
| `mod.rs:473` | `:164-179` | `TileEntityPlantationField.java:167-180` | recherche par tag |

#### 4.1.3 Les autres fichiers (16)

| Rust (après) | Avant | Java réel |
| --- | ---: | ---: |
| `world.rs:123` | `AbstractPlantationModule.item` (`:36`) et `getItem()` (`:76-81`) | le champ est `:44`, la méthode `:75-79` |
| `world.rs:240` | `:863` | `BlockPosUtil.java:862` (`return Direction.NORTH;`) |
| `world.rs:265` | `// :863` | `:862` |
| `world.rs:706` | `// :863` | `:862` |
| `refusal.rs:36` | `:164-179` | `TileEntityPlantationField.java:167-180` |
| `refusal.rs:44` | `BlockPlantationField.java:193-196` | `:192-197` |
| `refusal.rs:122` | `"TileEntityPlantationField.java:164-179"` | `:167-180` |
| `family/downwards.rs:20` | « (`:143-156` contre `:142-157`) » | les deux `canHarvest` occupent `:137-163` |
| `family/treeside.rs:203` | `BlockPlantationField.java:205-213` | `:207-213` (la branche `else`) |
| `crops/sugar_cane.rs:189` | `` `Abstract:104-108` `` | `AbstractPlantationModule.java:120-124` |
| `tests.rs:158` | `EntityAIWorkPlanter.java:322` | `:316` |
| `tests.rs:180` | `ResearchConstants.java:152-156` | `:153-156` (`:152` est `PLANTATION_LARGE`, jamais utilisé) |
| `PLANTATION_SPECIFIC.md:111` | `(:164-179)` | `(:167-180)` |
| `PLANTATION_SPECIFIC.md:127` | `:164-179` | `:167-180` |
| `PLANTATION_SPECIFIC.md:284` | `:164-179` | `:167-180` |
| `MANQUANT.md:47` | `BoneMealedPlantModule.java:174-178` | `:175-178` |

### 4.2 Faits mesurés faux — corrigés

| Où | Avant | Après | Preuve |
| --- | --- | --- | --- |
| `mod.rs:9` | « le dossier en contient **quatorze** » | « **treize** » | `ls modules/specific/*.java` → 13 |
| `mod.rs:25` | `modules/generic/` = **1052** lignes | **1035** | `wc -l` : 230+230+191+204+180 |
| `family/mod.rs:5`, `family/upwards.rs:1`, `PLANTATION_SPECIFIC.md:92` | `UpwardsGrowingPlantModule` = **231** lignes | **230** | `wc -l` |
| `family/downwards.rs:19-20` | « `:143-156` contre `:142-157` » | « les deux `canHarvest` occupent les mêmes lignes, `:137-163` » | les deux fichiers, `grep -n canHarvest` |
| `crops/bamboo.rs:19` | « un bambou de 6 **une fois sur trois** » | « **trois fois sur huit** » | `6/16 = 0,375` (`UpwardsGrowingPlantModule.java:155`) |
| `world.rs:143`, `tests.rs:274`, `MANQUANT.md:47` | « les **quatorze** items » de la tranche | « les **treize** items de culture » | seuls les 13 items de culture passent par `getPlantsToRequest` |
| `PLANTATION_SPECIFIC.md:89,92,94,98,99` | 470 / 269 / 230 / 3 158 / 424 lignes | 473 / 273 / 242 / 3 216 / 451 | `wc -l` sur les fichiers du port |

*(Les 146 tests annoncés dans `PLANTATION_SPECIFIC.md` §7 sont exacts : comptés, 21 + 13 + 3
+ 8 + 7 + 11 + 7 + 6 + 8 + 8 + 8 + 7 + 5 + 8 + 5 + 5 + 3 + 4 + 4 + 3 + 2 = 146, et la
répartition par fichier du tableau est juste.)*

### 4.3 Deux ajouts de documentation (pas des corrections de code)

1. **`mod.rs:331-339`** — `getPositionToWalkTo` : le port nommait la position de travail,
   alors que Java reçoit `getActionPosition()` (`EntityAIWorkPlanter.java:209`). Une
   récolte de bambou se récolte à `above(2)` : la marche vise le voisin **de ce bloc-là**.
   Sans cette note, un appelant passe la mauvaise case et le comportement change (le varech
   et toutes les montantes sont concernés). Aucune ligne de code n'a bougé.
2. **`MANQUANT.md` §3** — nouvelle entrée : `BlockState.isAir()` est vrai pour `AIR`,
   `CAVE_AIR` et `VOID_AIR`, alors que `BlockId::is_air` ne reconnaît que `minecraft:air`.
   Toutes les règles « de l'air » en dépendent (`Upwards:113-116`, `BoneMealed:101-104`,
   `:113-116`, `:225-226`). En jeu une position de champ est de l'air normal ; un pont qui
   lit un blueprint en grotte doit ramener `CAVE_AIR` sur `AIR`.

### 4.4 Ce qui n'a **pas** été changé, et pourquoi

- **Aucune règle de décision.** Sur les 66 règles du tableau, les 63 qui portent une
  décision sont fidèles, et les 2 « absentes » sont des écritures au monde ou une égalité
  de collection, déclarées dans `mod.rs` et `MANQUANT.md`. Je n'ai pas « amélioré » le Java
  là où il paraît bizarre : `BONEMEAL` qui vise le sol, la pickle qui récolte n'importe quoi, la branche morte du
  pourcentage, la troisième chance d'un bambou de 6 — tout ça est reproduit tel quel.
- **Les deux préconditions** (`SoilNotSand`, `NoJungleLog`) restent : ce sont des ajouts
  déclarés (`PLANTATION_SPECIFIC.md` §4), ils changent le comportement et c'est assumé.
- **Le défaut de `valid_bonemeal` pour la famille bonemealée** n'est pas déplacé dans
  `family/bonemealed.rs` : il est écrit deux fois (écarlate, biscornue) au lieu d'être
  hérité. Comportement identique aujourd'hui ; une cinquième culture bonemealée qui
  oublierait la surcharge dirait « pas de bonemeal » là où Java dirait
  `BONE_MEAL` + `compost`. Signalé ici, pas modifié : ce serait un refactor sans écart
  mesuré, et la règle du dossier est de ne pas dupliquer une règle **sans** raison de
  fidélité.

---

## 5. Les tests, et le Java

Aucun test n'a été modifié. Les assertions qui portent un seuil ont été revérifiées une par
une contre le Java, parce que c'est là qu'un test peut « prouver » le contraire du modèle :

| Test | Attente | Java |
| --- | --- | --- |
| `family/upwards::the_percentage_is_the_height_over_the_maximum` | 3/6 = 0,5 exactement, `<` strict | `:155-156` (`random.nextFloat() < chance`) |
| `family/upwards::the_measurement_stops_at_the_first_gap` | hauteur 4 quand le trou est à 5 | `:144-153` (`break`) |
| `family/downwards::a_hole_stops_the_measurement` | idem, vers le bas | `:144-153` (mêmes lignes que la montante) |
| `family/bonemealed::a_zero_chance_is_clamped_to_one_percent` | 0 → 1 % | `:132` (`Math.max(Math.min(...,100),1)`) |
| `family/percentage::a_field_exactly_at_its_minimum_offers_nothing` | `ceil(0,2×5)=1` = 1 récoltable ⇒ rien | `:135-136`, `:151`, `:162`, `:173` |
| `crops/crimson_plants::the_chance_is_thirty_five` | 0,34 passe, 0,35 non | `:26`, `:41-45`, `:133` |
| `crops/seagrass::the_module_declares_its_identity` | 121 positions | `BoneMealed:181-184` + `:37` |
| `crops/sea_pickle::ten_positions_at_most` | 10, sans mélange, ordre conservé | `:98-101` + `Abstract:94-107` |
| `tests::the_bonemealed_family_keeps_a_hundred_and_twenty_one_positions` | 20/121/10 par culture | deux seules surcharges, vérifié par `grep` |
| `tests::four_research_effects_and_three_crops_that_need_none` | 4 effets, 3 sans | `ResearchConstants:153-156`, `grep` sur `modules/specific/` |

Deux réserves honnêtes :

- `crops/seagrass::a_seagrass_without_water_is_not_harvestable` monte un `SEAGRASS` **sans
  fluide** : cet état n'existe pas en jeu (le commentaire du test le dit). Il ne contredit
  pas le Java — `:71` teste bien le fluide **avant** le bloc — mais il vérifie une branche
  qu'un pont correct ne produira jamais ;
- `family/treeside::the_expansion_is_truncated_to_the_module_maximum` déduit 2 positions de
  4 voisins avec un tirage scripté qui ne mélange pas : c'est le comportement du tirage
  scripté, pas une preuve sur `Collections.shuffle`.

---

## 6. Ce que je n'ai pas pu vérifier

1. **La compilation et les tests.** Interdits par la règle 2 : rien n'a été compilé ni
   exécuté de mon côté. Les corrections sont des commentaires et des chaînes ; je ne peux
   pas affirmer « vert », et je ne l'affirme pas.
2. **Les six valeurs vanilla** (elles restent assermentées, pas citées — `MANQUANT.md` §1) :
   `BambooStalkBlock.MAX_HEIGHT = 16`, `GrowingPlantHeadBlock.MAX_AGE = 25`,
   `SeaPickleBlock.MAX_PICKLES = 4`, `CocoaBlock.isRandomlyTicking` vrai sous l'âge 2,
   `CactusBlock.canSurvive`, `MultifaceBlock.canAttachTo`/`isFaceSturdy`. Aucune source
   Minecraft n'est dans le dépôt : je n'ai pas pu les lire, donc pas les vérifier.
3. **La survie du cactus.** La précondition du port ne teste **que** le sol
   (`BlockId::is_sand`). `CactusBlock.canSurvive` fait peut-être plus (l'état du bloc
   au-dessus, selon la version), mais je n'ai pas la source vanilla : je n'ai rien ajouté
   plutôt que d'écrire une règle que je ne peux pas citer, et le port reste donc plus
   permissif que vanilla sur ce point.
4. **L'ordre d'un `HashSet`.** `TreeSidePlantModule.java:158` collecte dans un `HashSet`
   avant de mélanger : l'ordre qui entre dans `Collections.shuffle` n'est pas spécifié par
   Java. Le port garde l'ordre d'insertion ; après un vrai mélange les deux distributions
   sont uniformes, mais je ne peux pas prouver l'égalité des suites.
5. **Le tirage, bit pour bit.** `Seeded` n'est pas `java.util.Random` (SplitMix64, modulo
   pour les index) : la distribution est la même, les bits non. `world.rs` le dit déjà ; je
   n'ai pas comparé de suites.
6. **Le pont vers le monde.** `FieldWorld` est rempli par l'appelant (`planter.rs`,
   `facts.rs`), hors de mon périmètre. Tant qu'il n'existe pas, `level_fluid_state` peut
   manquer et une herbe marine ne serait jamais récoltée (`SeagrassPlantModule.java:71`).
7. **Les items à 64.** La taille de pile des 13 items de culture est une connaissance
   vanilla, pas une lecture : `Item.Properties.stacksTo(64)` n'est pas dans le dépôt.
8. **Les autres dossiers.** Plusieurs agents écrivent en même temps ; je n'ai lu et corrigé
   que `src/ai_work_09/plantation_specific/`. Le `pub mod` de `src/ai_work_09/mod.rs:573`
   était déjà posé (et non commenté) avant que je commence : mesuré, pas modifié.

---

## 7. Résumé exécutable

- 66 règles relues contre le Java : 63 fidèles, 2 absentes et déclarées, 1 divergence — la
  référence des identifiants d'extension (les valeurs, elles, étaient justes) ;
- 0 règle de décision divergente : le port fait ce que le Java fait, y compris là où le
  Java est étrange ;
- 50 références `fichier:ligne` corrigées, 0 inventée : chaque numéro du dossier a été
  confronté au contenu de la ligne qu'il désigne ;
- 15 valeurs fausses corrigées, sur 10 faits distincts (comptes de lignes, « quatorze »,
  « une fois sur trois » pour 6/16) ;
- 2 ajouts de documentation qui changent la façon d'appeler le code sans changer le code ;
- 1 prémisse du brief qui n'existe plus (`pub mod` commenté) et 5 qui n'ont jamais tenu
  (§2) ;
- rien hors de `src/ai_work_09/plantation_specific/`, aucune compilation lancée.
