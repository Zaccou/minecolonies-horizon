# Les 8 blocs manquants — tranche de contenu livrée

Session du **2026-11-17**. Périmètre : la **déclaration de contenu pure** des huit blocs listés au §1 de
`BLOCS_MANQUANTS.md`. Aucune ligne de Rust, aucun hook, aucun block entity, aucune recette, aucun fichier
dans `data/minecolonies/horizon/item/`, `data/minecolonies/recipe/`, `data/minecolonies/loot_table/`,
`src/` ni `assets/minecolonies/lang/`.

Sources de lecture :

- Java : `/workspace/minecolonies-src` (MineColonies 1.20.1) ;
- contenu source (blockstates, modèles, textures) :
  `/workspace/minecolonies-src/src/main/resources/assets/minecolonies/…` — abrégé **`SRC-ASSETS`** ci-dessous ;
- cible : `/workspace/port-minecolonies` — abrégé **`PORT`** ;
- schéma de contenu lu dans `/workspace/horizon/crates/horizon-mod-package/src/content.rs` (abrégé `content.rs`)
  et dans `/workspace/horizon/crates/horizon-client/src/mod_content.rs` (abrégé `mod_content.rs`), qui est le
  fichier qui **résout** les tables d'états au chargement.

## 0. Résultat en une page

**86 blocs déclarés sur 86 enregistrés.** Avant cette session : 78. Le compte est rejoué, pas recopié :

```sh
$ grep "\.registerBlock(registry)" src/main/java/com/minecolonies/apiimp/initializer/ModBlocksInitializer.java \
    | grep -vc "^[[:space:]]*//"                       # 86
$ ls PORT/data/minecolonies/horizon/block/*.json | wc -l          # 86  (78 + 8)
$ ls PORT/assets/minecolonies/blockstates/*.json | wc -l          # 86  (78 + 8)
```

**34 fichiers neufs** — le chiffre exact annoncé au §A.2 de `BLOCS_MANQUANTS.md`, atteint :

| nature | nombre |
| --- | --- |
| `data/minecolonies/horizon/block/<id>.json` | 8 |
| `assets/minecolonies/blockstates/<id>.json` (copiés verbatim) | 8 |
| `assets/minecolonies/models/block/…` (copiés verbatim) | 8 |
| `assets/minecolonies/models/item/…` (copiés verbatim) | 3 |
| `assets/minecolonies/items/<id>.json` (définition d'item) | 6 |
| texture PNG | 1 |
| **total** | **34** |

Plus `LANG_content_blocs8.json` (8 clés) et ce rapport.

**Deux gestes restent à l'orchestrateur, hors de mes fichiers — ils sont détaillés au §9 et au §4.4 :**

1. **une ligne** dans `PORT/data/minecolonies/horizon/item/colony_banner.json` :
   `"block": "minecolonies:colony_banner",` — sans elle, l'item bannière existe et s'affiche, mais **ne
   pose pas** le bloc (et ce fichier est dans la liste « NON » de ma mission) ;
2. **six entrées d'onglet créatif** dans `PORT/data/minecolonies/horizon/creative_tab/` (`general.json` × 5,
   `food.json` × 1) — même raison, `creative_tab/` n'était pas dans mes fichiers.

**Une déviation assumée, déclarée au §10.2** : la texture de `decorationcontroller` vit sous
`textures/gui/builderhut/`, pas sous `textures/block/` comme la liste de fichiers le supposait. Je l'ai
copiée à son chemin réel (dossier inexistant avant moi, donc aucune collision possible), et je dis
comment l'annuler.

---

## 1. `blockminecoloniesgrave`

### 1.1 Déclaration — `data/minecolonies/horizon/block/blockminecoloniesgrave.json`

| ce que le JSON dit | valeur | source Java |
| --- | --- | --- |
| `template` | `minecraft:oak_planks` | gabarit sans état ; §2.4 de `BLOCS_MANQUANTS.md` écarte `crafting_table` (clic droit = établi) |
| `hardness` | `1.5` | `core/blocks/BlockMinecoloniesGrave.java:49` (`BLOCK_HARDNESS = 1.5F`) passé à `strength(...)` `:68` |
| `explosion_resistance` | `5.0` | `:59` (`RESISTANCE = 5F`) → `:68` |
| `requires_tool` | `false` | aucun `requiresCorrectToolForDrops()` dans la classe |
| `sounds` | `minecraft:stone` | `SoundType.STONE`, `:68` |
| `map_color` | `11` | `MapColor.STONE`, `:68` ; id 11 = `MAP_COLOR_STONE`, `PORT/src/blocks/mod.rs:322` |
| `occludes` | `false` | `noOcclusion()`, `api/blocks/AbstractBlockMinecoloniesGrave.java:20` |
| `state_properties.facing` | enum `north, south, east, west` | `FACING = HorizontalDirectionalBlock.FACING`, `AbstractBlockMinecoloniesGrave.java:16` |
| `state_properties.variant` | enum `blockgravedefault, blockgravedecayed` | `VARIANT = EnumProperty.create("variant", GraveType.class)`, `:11` ; les valeurs sont `GraveType.getSerializedName()` = le champ `name` (`api/blocks/types/GraveType.java:9-10` et `:66-69`) |
| `default_state` | `facing=north`, `variant=blockgravedefault` | `BlockMinecoloniesGrave.java:69` (`setValue(FACING, NORTH).setValue(VARIANT, GraveType.DEFAULT)`) |
| `shapes` | `[[0.1,0.1,0.1, 0.9,0.9,0.9]]` (tous états) | `SHAPE = Shapes.box(...)`, `:64`, rendu par `getShape` `:86-88` |
| `collision_shapes` | `[]` (tous états) | `getCollisionShape` → `Shapes.empty()`, `:185-187` |

`item` non écrit ⇒ `true` par défaut, et c'est fidèle : `ModBlocksInitializer.java:227` enregistre un
`BlockItem` du même id (`AbstractBlockMinecolonies#registerBlockItem`, `api/blocks/AbstractBlockMinecolonies.java:17-19`).

**Piège évité** (`BLOCS_MANQUANTS.md` annexe B.1) : la table Rust du port écrit `default` / `decayed`
(`PORT/src/blocks/decoration.rs:47-53`) et son test le défend (`:423-427`). Le Java sérialise
`blockgravedefault` / `blockgravedecayed`, et le blockstate source écrit exactement ça
(`SRC-ASSETS/blockstates/blockminecoloniesgrave.json`). Le JSON suit le Java. **Le test Rust reste faux**
— c'est un fichier d'une autre session, je n'y ai pas touché (voir §12.3).

### 1.2 Assets (copiés à l'octet, SHA au §10.1)

- `assets/minecolonies/blockstates/blockminecoloniesgrave.json` — 8 variantes `facing × variant`.
- `assets/minecolonies/models/block/blockgrave.json`, `blockgravedecayed.json`.
- `assets/minecolonies/models/item/blockminecoloniesgrave.json` (parent `minecolonies:block/blockgrave` + `display`).
- **aucune texture** : les deux modèles n'empruntent que `block/polished_andesite` (vanille).

### 1.3 Item

- `assets/minecolonies/items/blockminecoloniesgrave.json` → `minecolonies:item/blockminecoloniesgrave`
  (convention du port pour un bloc dont la source a un modèle d'item : `PORT/assets/minecolonies/items/colonysign.json`
  pointe de même `minecolonies:item/colonysign`).

### 1.4 Onglet créatif

`mcgeneral` (`ModCreativeTabs.java:39`), `output.accept(ModBlocks.blockGrave)` **`:45`**. Entrée à ajouter
en position 3 de `general.json` (après `minecolonies:blockminecoloniesrack`) → §9.

### 1.5 Clé de langue

`block.minecolonies.blockminecoloniesgrave` = `"Grave"` — `manual_en_us.json:816`.

### 1.6 Passé sous silence (tranche suivante)

Block entity `TileEntityGrave` (`BlockMinecoloniesGrave.java:198`), menu 54 slots (`:145-168`, `openScreen` à `:162`), largage à la
casse (`:204-220`), tick de décomposition (`TileEntityGrave.java:228-250`), et `propagatesSkylightDown() == false`
(`:79-82`) qui **n'a pas de clé de contenu** (`content.rs:103-132`, manque 5 du §10 de `BLOCS_MANQUANTS.md`).

---

## 2. `blockminecoloniesnamedgrave`

### 2.1 Déclaration — `data/minecolonies/horizon/block/blockminecoloniesnamedgrave.json`

| ce que le JSON dit | valeur | source Java |
| --- | --- | --- |
| `template` | `minecraft:oak_planks` | bloc plein, aucun état au gabarit |
| `hardness` | `5.0` | `core/blocks/BlockMinecoloniesNamedGrave.java:37` (`BLOCK_HARDNESS = 5F`) → `:51` |
| `explosion_resistance` | `1.0` | `:47` (`RESISTANCE = 1F`) → `:51` |
| `requires_tool` | `false` | aucun `requiresCorrectToolForDrops()` |
| `sounds` | `minecraft:stone` | `SoundType.STONE`, `:51` |
| `map_color` | `11` | `MapColor.STONE`, `:51` |
| `occludes` | `false` | `noOcclusion()`, `api/blocks/AbstractBlockMinecoloniesNamedGrave.java:19` |
| `state_properties.facing` | enum `north, south, east, west` | `FACING`, `AbstractBlockMinecoloniesNamedGrave.java:15` ; seule propriété ajoutée (`BlockMinecoloniesNamedGrave.java:77`) |
| `default_state` | `facing=north` | `:53` |
| `shapes` | `[[0,0,0, 1,1.1,1]]` | `getShape` → `Shapes.box(0,0,0,1,1.1,1)`, `:89-91` |
| `collision_shapes` | `[[0,0,0, 1,1.1,1]]` (identique) | pas de `getCollisionShape` : la vanille délègue à `getShape` (`BlockBehaviour#getCollisionShape`), donc la même boîte |

`item` non écrit ⇒ `true`, fidèle à `ModBlocksInitializer.java:228`.

### 2.2 Assets

- `assets/minecolonies/blockstates/blockminecoloniesnamedgrave.json` — 4 variantes `facing`.
- `assets/minecolonies/models/block/blocknamedgrave.json` (il monte à 1,1 px plus haut que le bloc : c'est
  pour ça que la forme est à 1.1).
- `assets/minecolonies/models/item/blockminecoloniesnamedgrave.json`.
- **aucune texture** (uniquement `block/polished_andesite`).

### 2.3 Item

`assets/minecolonies/items/blockminecoloniesnamedgrave.json` → `minecolonies:item/blockminecoloniesnamedgrave`.

### 2.4 Onglet créatif

`mcgeneral` (`ModCreativeTabs.java:39`), `accept(ModBlocks.blockNamedGrave)` **`:46`** → §9.

### 2.5 Clé de langue

`block.minecolonies.blockminecoloniesnamedgrave` = `"Named Grave"` — `manual_en_us.json:817`.

### 2.6 Passé sous silence

`TileEntityNamedGrave` (`:82`), le rendu de la plaque (`core/client/render/TileEntityNamedGraveRenderer.java`),
`canSurvive` (`:148-153`). `noLootTable()` (`:51`) ⇒ **aucune table de butin à écrire**, et aucune n'existe.

---

## 3. `decorationcontroller`

### 3.1 Déclaration — `data/minecolonies/horizon/block/decorationcontroller.json`

| ce que le JSON dit | valeur | source Java |
| --- | --- | --- |
| `template` | `minecraft:oak_planks` | gabarit sans état |
| `hardness` | `5.0` | `core/blocks/BlockDecorationController.java:56` (`BLOCK_HARDNESS = 5F`) → `:93` |
| `explosion_resistance` | `1.0` | `:66` (`RESISTANCE = 1F`) → `:93` |
| `requires_tool` | `false` | aucun `requiresCorrectToolForDrops()` |
| `sounds` | `minecraft:oak_planks` | `SoundType.WOOD`, `:93` |
| `map_color` | `13` | `MapColor.WOOD`, `:93` ; id 13 = `MAP_COLOR_WOOD`, `PORT/src/blocks/mod.rs:316` |
| `occludes` | **absent** — le Java n'appelle pas `noOcclusion()` (`:93`) : le bloc occulte comme son gabarit | `:93` |
| `render_shape` | `"INVISIBLE"` | `getRenderShape` → `RenderShape.INVISIBLE`, `:174-177` |
| `state_properties.facing` | enum **6** : `down, up, north, south, west, east` | `AbstractBlockMinecoloniesDirectional` → `DirectionalBlock`, `api/blocks/AbstractBlockMinecoloniesDirectional.java:10` ; déclaré `:206` |
| `state_properties.mirror` | booléen | `MIRROR = BooleanProperty.create("mirror")`, `:71` ; `:206` |
| `state_properties.waterlogged` | booléen | `SimpleWaterloggedBlock`, `WATERLOGGED` importé de `AbstractBlockMinecoloniesConstructionTape` (`:45`) ; `:206` |
| `default_state` | `facing=north`, `mirror=false`, `waterlogged=false` | `:94` |
| `shapes` | 6 boîtes indexées par `facing` | `AABB_NORTH :77`, `AABB_SOUTH :76`, `AABB_EAST :80`, `AABB_WEST :81`, `AABB_UP :85`, `AABB_DOWN :86` ; sélection `:113-121` |
| `collision_shapes` | `[]` | `noCollission()`, `:93` |

Valeurs exactes des six boîtes (recopiées au chiffre près, `0.686` compris) :

| `facing` | boîte | ligne |
| --- | --- | --- |
| `north` | `[0.25, 0.314, 0.0, 0.75, 0.86, 0.3]` | `:77` |
| `south` | `[0.25, 0.314, 0.7, 0.75, 0.86, 1.0]` | `:76` |
| `east` | `[0.7, 0.314, 0.25, 1.0, 0.86, 0.75]` | `:80` |
| `west` | `[0.0, 0.314, 0.25, 0.3, 0.86, 0.75]` | `:81` |
| `up` | `[0.25, 0.7, 0.14, 0.75, 1.0, 0.686]` | `:85` |
| `down` | `[0.25, 0.0, 0.314, 0.75, 0.3, 0.86]` | `:86` |

`item` non écrit ⇒ `true`, fidèle à `ModBlocksInitializer.java:233`.

### 3.2 Assets

- `assets/minecolonies/blockstates/decorationcontroller.json` — 12 variantes (`facing × mirror` ; la vanille
  apparie partiellement, `waterlogged` ne figure dans aucune clé).
- `assets/minecolonies/models/block/decorationcontroller.json`.
- `assets/minecolonies/models/item/decorationcontroller.json`.
- **1 texture** : `gui/builderhut/builder_paper_sketch_block` → voir §10.2 (chemin réel hors `textures/block/`).

### 3.3 Item

`assets/minecolonies/items/decorationcontroller.json` → `minecolonies:item/decorationcontroller`.

### 3.4 Onglet créatif

`mcgeneral` (`ModCreativeTabs.java:39`), `accept(ModBlocks.blockDecorationPlaceholder)` **`:49`** → §9.

### 3.5 Clé de langue

`block.minecolonies.decorationcontroller` = `"Decoration Controller"` — `manual_en_us.json:1220`.

### 3.6 Passé sous silence

`TileEntityDecorationController` (`:211-214`), la fenêtre `WindowDecorationController` (`:162-169`), et la
**forme qui lit le voisin** (`getShape :104-131`) : le contenu donne la boîte « sans voisin » (`:113-121`),
celle que le Java rend quand le bloc devant est plein ou vide. Forme translatée = code, pas contenu.

---

## 4. `colony_banner`

### 4.1 Déclaration — `data/minecolonies/horizon/block/colony_banner.json`

| ce que le JSON dit | valeur | source Java |
| --- | --- | --- |
| `template` | `minecraft:white_banner` | couleur `DyeColor.WHITE`, `api/blocks/decorative/AbstractColonyFlagBanner.java:38` |
| `hardness` | `1.0` | `strength(1F)`, `:42` (un seul argument ⇒ dureté **et** résistance) |
| `explosion_resistance` | `1.0` | idem `:42` |
| `requires_tool` | `false` | aucun `requiresCorrectToolForDrops()` |
| `sounds` | `minecraft:oak_planks` | `SoundType.WOOD`, `:40-43` |
| `map_color` | `13` | `MapColor.WOOD`, `:39` |
| `occludes` | **absent** | le Java n'appelle pas `noOcclusion()` (`:39-44`) |
| `state_properties` | **aucune** | `ROTATION_16` vient du gabarit ; `BlockColonyFlagBanner.java:30` |
| `default_state` | **aucun** | `:36` pose `ROTATION = 0`, qui est déjà le défaut du gabarit |
| `shapes` | `[[0.25,0,0.25, 0.75,1,0.75]]` | `SHAPE = Block.box(4,0,4, 12,16,12)`, `:31` ; rendu `:46-48` |
| `collision_shapes` | `[]` | `noCollission()`, `AbstractColonyFlagBanner.java:41` |
| `item` | `false` | **collision obligatoire** : `PORT/data/minecolonies/horizon/item/colony_banner.json` existe déjà, et `content.rs:1068-1071` refuse « item déclaré deux fois, ou item d'un bloc » |
| `block_item` | `minecolonies:colony_banner` | c'est l'item de ce bloc : `ModItemsInitializer.java:115` + `:301` ; clé `Block.block_item`, `content.rs:464-467`, qui exige `item: false` (`content.rs:1695-1703`) |

### 4.2 Assets

- `assets/minecolonies/blockstates/colony_banner.json` — copié tel quel : **une seule variante `""`** pointant
  `block/banner` (la bannière vanilla blanche, en attendant la block entity). Aucun modèle neuf, aucune texture.
- `assets/minecolonies/models/item/colony_banner.json` et `assets/minecolonies/items/colony_banner.json`
  **existaient déjà** et sont corrects (`parent: item/template_banner`, modèle `minecolonies:item/colony_banner`).

### 4.3 Item — ce qui manque et que je n'ai pas le droit d'écrire

L'item existe (`data/minecolonies/horizon/item/colony_banner.json` = `{"template": "minecraft:white_banner",
"max_stack_size": 16}`) mais **n'a pas de clé `block`** : il ne pose donc rien. La correction est **une
ligne**, dans un fichier qui m'est interdit (`data/minecolonies/horizon/item/`) :

```json
{
  "template": "minecraft:white_banner",
  "max_stack_size": 16,
  "block": "minecolonies:colony_banner"
}
```

`Item.block`, `content.rs:673-674` ; la valeur est acceptée dans le namespace de l'item
(`content.rs:1501-1513`). Tant qu'elle n'est pas là : l'item s'affiche, se fabrique et va en créatif, mais
**le clic droit ne pose pas** la bannière de colonie (il posera la bannière blanche vanille, qui est le
gabarit de l'item). `block_item` couvre l'autre sens (bloc → item, `Block.asItem`, pick-block).

### 4.4 Onglet créatif

`mcgeneral` (`ModCreativeTabs.java:39`), `accept(ModItems.flagBanner)` **`:88`** — et `minecolonies:colony_banner`
**est déjà** dans `PORT/data/minecolonies/horizon/creative_tab/general.json`. Rien à ajouter.

### 4.5 Clé de langue

`block.minecolonies.colony_banner` = `"Colony Flag Banner"` — `manual_en_us.json:1999`, **déjà présente** dans
`PORT/assets/minecolonies/lang/en_us.json:94`. Je ne l'ai pas réécrite (fichier interdit) et elle n'est pas
dans `LANG_content_blocs8.json`.

### 4.6 Passé sous silence

`TileEntityColonyFlag` (`:48-51`), son rendu, l'item qui recopie les motifs (`ItemColonyFlagBanner`,
`core/items/ItemColonyFlagBanner.java:33`, 90 lignes), `canSurvive` (`:40-43`). Table de butin **déjà
livrée** (`data/minecolonies/loot_table/blocks/colony_banner.json`, source
`DefaultBlockLootTableProvider.java:63`).

---

## 5. `colony_wall_banner`

### 5.1 Déclaration — `data/minecolonies/horizon/block/colony_wall_banner.json`

| ce que le JSON dit | valeur | source Java |
| --- | --- | --- |
| `template` | `minecraft:white_wall_banner` | même classe abstraite, donc même `DyeColor.WHITE` (`AbstractColonyFlagBanner.java:38`) |
| `hardness` / `explosion_resistance` | `1.0` / `1.0` | `strength(1F)`, `:42` |
| `requires_tool` | `false` | aucun `requiresCorrectToolForDrops()` |
| `sounds` / `map_color` | `minecraft:oak_planks` / `13` | `SoundType.WOOD` `:40`, `MapColor.WOOD` `:39` |
| `occludes` | **absent** | pas de `noOcclusion()` |
| `state_properties` | **aucune** | `HORIZONTAL_FACING` vient du gabarit ; `core/blocks/decorative/BlockColonyFlagWallBanner.java:34` |
| `default_state` | **aucun** | `:44` pose `NORTH`, qui est le défaut du gabarit |
| `shapes` | 4 boîtes indexées par `facing` | `BANNER_SHAPES`, `:35-39`, rendues `:63-65` |
| `collision_shapes` | `[]` | `noCollission()`, `AbstractColonyFlagBanner.java:41` |
| `item` | `false` | elle n'a **aucun** item : `AbstractColonyFlagBanner#registerBlockItem` est vide (`:106-109`) et `getDescriptionId` renvoie celui de l'item de l'autre forme (`:48`) |

Les quatre boîtes, converties de 16ᵉ en fraction (12.5/16 = 0.78125) :

| `facing` | boîte | ligne |
| --- | --- | --- |
| `north` | `[0.0, 0.0, 0.875, 1.0, 0.78125, 1.0]` | `:36` |
| `south` | `[0.0, 0.0, 0.0, 1.0, 0.78125, 0.125]` | `:37` |
| `west` | `[0.875, 0.0, 0.0, 1.0, 0.78125, 1.0]` | `:38` |
| `east` | `[0.0, 0.0, 0.0, 0.125, 0.78125, 1.0]` | `:39` |

### 5.2 Assets

- `assets/minecolonies/blockstates/colony_wall_banner.json` — copié tel quel (une variante `""` → `block/banner`).
  Aucun modèle neuf, aucune texture, aucun modèle d'item, aucune définition d'item.

### 5.3 Ce que le contenu ne peut pas faire (manque d'API n° 2)

Rien ne posera ce bloc tant que `Item.block` vaut **un** bloc (`content.rs:673-674`) : la bannière debout et
la bannière murale sont deux blocs, un seul item (`ItemColonyFlagBanner`, `ModItemsInitializer.java:115`), et
`wall_block` est réservé aux panneaux (`content.rs:1714-1718`). C'est dit, pas contourné.

Conséquence à noter : sa table de butin **existe déjà** et donne `minecolonies:colony_wall_banner`
(`DefaultBlockLootTableProvider.java:64`), un id qui n'aura d'item que le jour où l'API tranchera.

### 5.4 Onglet créatif

**Aucun** : la variante murale n'est pas `accept(...)`ée dans `ModCreativeTabs.java` (seul
`ModItems.flagBanner` l'est, `:88`). Fidèle : rien à ajouter.

### 5.5 Clé de langue

**Aucune** : `getDescriptionId()` renvoie celle de l'item (`:48`) et `manual_en_us.json` ne contient pas
`block.minecolonies.colony_wall_banner`. C'est fidèle, donc `LANG_content_blocs8.json` ne la porte pas.

---

## 6. `gate_iron`

### 6.1 Déclaration — `data/minecolonies/horizon/block/gate_iron.json`

| ce que le JSON dit | valeur | source Java |
| --- | --- | --- |
| `template` | `minecraft:spruce_door` | `AbstractBlockGate.java:73` construit avec `BlockSetType.SPRUCE`. **Pas `iron_door`** : `BlockSetType.IRON` a `canOpenByHand = false`, le clic droit du Java (`:92-97`) ne s'y produirait pas (annexe B.2) |
| `hardness` | `10.0` | `ModBlocksInitializer.java:125` (`new BlockGate(IRON_GATE, 10f, 6, 8)`) → `strength(hardness, hardness * 5)`, `:73` |
| `explosion_resistance` | `50.0` | `10 × 5`, `:73` |
| `requires_tool` | `false` | aucun `requiresCorrectToolForDrops()` |
| `sounds` | `minecraft:oak_planks` | `SoundType.WOOD`, `:73` |
| `map_color` | `13` | `MapColor.WOOD`, `:73` |
| `occludes` | `false` | `noOcclusion()`, `:73` |
| `state_properties` | **aucune** | les cinq états (`facing`, `open`, `half`, `hinge`, `powered`) viennent de `DoorBlock` : `:40` (`AbstractBlockGate extends DoorBlock`) |
| `default_state` | `facing=north, open=false, half=lower, hinge=left, powered=false` | `registerDefaultState(defaultBlockState())`, `:74` — donc les défauts du gabarit, écrits explicitement |
| `shapes` | `facing` est/ouest → `[[0.3,0,0, 0.7,1,1]]` ; nord/sud → `[[0,0,0.3, 1,1,0.7]]` | `E_W_SHAPE` `:63`, `N_S_SHAPE` `:64`, choix `getShapeForState :322-335`, `getShape :311-313` |
| `collision_shapes` | mêmes boîtes quand `open=false`, `[]` quand `open=true` | `getCollisionShape :338-345` (`Shapes.empty()` si `OPEN`) |
| `push_reaction` | **non écrit** | ni `:73` ni `DoorBlock` n'en posent ; le défaut du gabarit est le bon |
| `item` | non écrit ⇒ `true` | l'item `gate_iron` existe côté Java : `ItemGate`, `ModItemsInitializer.java:112` et `:299` (id `IRON_GATE` = `"gate_iron"`, `:45`) |

Les huit clés de `collision_shapes` sont volontairement écrites (`false,east` … `true,south`) : le chargeur
exige que **toutes** les clés fournies soient atteintes (`mod_content.rs:609-660`).

### 6.2 Assets

- `assets/minecolonies/blockstates/gate_iron.json` — 8 variantes (`hinge × facing`) : `gate_iron` pour
  `hinge=left`, `gate_iron_spike` pour `hinge=right`.
- `assets/minecolonies/models/block/gate/gate_iron.json`, `gate/gate_iron_spike.json` — **le dossier `gate/`
  est neuf** dans le port (il n'avait que `rack`, `barrel_block`, `crops`, `books`, `waypoints`, `liquid`).
- `assets/minecolonies/items/gate_iron.json` → `minecolonies:block/gate/gate_iron_spike` : c'est exactement ce
  que fait le modèle d'item de la source (`SRC-ASSETS/models/item/gate_iron.json` = `parent` de la pointe),
  donc pas de fichier `models/item` à copier.
- **aucune texture** : `block/cauldron_side` (vanille).

### 6.3 Item — divergence assumée

Côté Java l'item est `ItemGate extends BlockItem` (`core/items/ItemGate.java`), qui ajoute un tooltip
(`appendHoverText`, `:33-40`) et la pose en mur. Le contenu ne connaît pas de classe d'item : `item: true`
donne un `BlockItem` ordinaire. **Ce qui est perdu** : le tooltip d'autoplacement et la pose murale — c'est
du code (§3 de la fiche), pas du contenu. `PORT/src/items/materials.rs:624-632` documentait déjà que sa
déclaration d'item est `Err(NoTemplate)` : c'est bien le bloc qui porte l'item.

### 6.4 Onglet créatif

`mcgeneral` (`ModCreativeTabs.java:39`), `accept(ModItems.irongate)` **`:85`** → §9 (`minecolonies:gate_iron`).

### 6.5 Clés de langue

`block.minecolonies.gate_iron` = `"Iron Gate"` — `manual_en_us.json:276` (+ `.name` = `"Iron Gate"`, `:275`).

### 6.6 Passé sous silence

`setPlacedBy` (remplissage 6×8, `:223-307`), `playerWillDestroy`/`removeGate` (`:100-107`, `:117-146`),
`toggleGate` (`:418-453`), `neighborChanged` (`:459-466`), `getBlockHardness` cumulée (`:149-186`),
`canSurvive` (`:199-220`), `canPlaceLiquid`/`placeLiquid` faux (`:508-517`), et `getRenderShape` par état
(`:354-364`) qui **n'a pas de clé de contenu** (`content.rs:121` : une valeur pour le bloc entier, manque 1).

---

## 7. `gate_wood`

### 7.1 Déclaration — `data/minecolonies/horizon/block/gate_wood.json`

Identique au §6.1 **à trois valeurs près** :

| ce que le JSON dit | valeur | source Java |
| --- | --- | --- |
| `hardness` | `7.0` | `ModBlocksInitializer.java:126` (`new BlockGate(WOODEN_GATE, 7f, 6, 5)`) → `:73` |
| `explosion_resistance` | `35.0` | `7 × 5`, `:73` |
| (hauteur de mur) | `5` | `:126` — **pas une propriété de contenu** : c'est `maxHeight`, lu par `setPlacedBy` |

Tout le reste — `template: minecraft:spruce_door`, `sounds`, `map_color`, `occludes`, `default_state`, les
deux tables de formes, `item: true` — est justifié par les mêmes lignes que §6.1 (`AbstractBlockGate.java:63-64`,
`:73`, `:74`, `:338-345`, `:311-313` ; item `ItemGate` : `ModItemsInitializer.java:113` et `:300`, id
`WOODEN_GATE` = `"gate_wood"`, `:46`).

### 7.2 Assets

- `assets/minecolonies/blockstates/gate_wood.json` — 8 variantes, **toutes** sur le même modèle `gate_wood`
  (`hinge=left` et `hinge=right`) : il n'y a pas de modèle de pointe pour le bois.
- `assets/minecolonies/models/block/gate/gate_wood.json`.
- `assets/minecolonies/items/gate_wood.json` → `minecolonies:block/gate/gate_wood`.
- **aucune texture** : `block/oak_log`, `block/oak_log_top`, `block/birch_planks` (vanille).

### 7.3 Item, onglet, langue

- Item : `item: true` (même divergence qu'au §6.3).
- Onglet : `mcgeneral`, `accept(ModItems.woodgate)` **`:86`** → §9.
- Clés : `block.minecolonies.gate_wood` = `"Wooden Gate"` (`manual_en_us.json:278`), `.name` (`:277`).

### 7.4 Passé sous silence

Identique au §6.6.

---

## 8. `floodedfarmland`

### 8.1 Déclaration — `data/minecolonies/horizon/block/floodedfarmland.json`

| ce que le JSON dit | valeur | source Java |
| --- | --- | --- |
| `template` | `minecraft:farmland` | il apporte `moisture` 0–7 **et** le random tick vanille (`FarmlandBlock.randomTick`) |
| `hardness` | `0.6` | `strength(0.6F)`, `core/blocks/MinecoloniesFarmland.java:66` (un argument ⇒ dureté et résistance) |
| `explosion_resistance` | `0.6` | idem `:66` |
| `requires_tool` | `false` | aucun `requiresCorrectToolForDrops()` |
| `sounds` | `minecraft:gravel` | `SoundType.GRAVEL`, `:66` |
| `map_color` | `10` | `MapColor.DIRT`, `:66` ; id 10 corroboré par `PORT/data/minecolonies/horizon/block/farmland.json` |
| `occludes` | **absent** | le Java n'appelle pas `noOcclusion()` (`:66`) |
| `state_properties.waterlogged` | booléen | `WATERLOGGED = BlockStateProperties.WATERLOGGED`, `:49` ; seule propriété que le gabarit n'a pas (`:222`) |
| `default_state` | `waterlogged=true`, `moisture=0` | `:69` (`Boolean.valueOf(waterLogged)`, `true` via `ModBlocksInitializer.java:128`) et `:67` (`MOISTURE = 0`) |
| `shapes` | `[[0,0,0, 1,0.8125,1]]` | `Block.box(0,0,0, 16.0, height, 16.0)`, `:71`, avec `height = 13.0` (`ModBlocksInitializer.java:128`) ⇒ 13/16 = 0.8125 |
| `collision_shapes` | `[[0,0,0, 1,0.8125,1]]` | même `shape`, rendue par `getShape`/`getCollisionShape` de la classe |

**Le piège du gabarit** : `minecraft:farmland` est à **15/16**, cette terre à **13/16**. Sans les deux clés
de forme, le bloc serait 2 px trop haut ; c'est pour ça qu'elles sont écrites alors que `farmland.json` n'en
déclare pas.

`item` non écrit ⇒ `true`, fidèle à `ModBlocksInitializer.java:236` (`registerBlockItem` sur `floodedFarmland`).

### 8.2 Assets

- `assets/minecolonies/blockstates/floodedfarmland.json` — 8 variantes `moisture=0..7` (`waterlogged` ne
  figure dans aucune, appariement partiel comme dans la vanille).
- `assets/minecolonies/models/block/floodedfarmland.json` — cube de 13 px, parent `block/block`.
- `assets/minecolonies/items/floodedfarmland.json` → `minecolonies:block/floodedfarmland` (le modèle d'item de
  la source n'est qu'un `parent` du modèle de bloc).
- **aucune texture à copier** : le modèle cite `minecolonies:block/farmland_moist`, déjà présent et au même
  SHA que la source (`b6d7aee6…`, §10.1).

### 8.3 Onglet créatif

`mcfood` (`ModCreativeTabs.java:162`), `accept(ModBlocks.floodedFarmland)` **`:166`**, juste après
`accept(ModBlocks.farmland)` `:165` → §9 (`food.json`, `minecolonies:floodedfarmland`).

### 8.4 Clé de langue

`block.minecolonies.floodedfarmland` = `"Flooded Soil"` — `manual_en_us.json:2784`.

### 8.5 Passé sous silence

`randomTick` complet (`:123-160` : sécher, s'hydrater via `isNearWater :197-217`, redevenir terre via
`shouldMaintainFarmland :190-195`, pousser la culture à 4 % / 12 %), `canSurvive` (`:92-101`),
`getStateForPlacement` qui rend de la terre (`:104-107`), `updateShape` (`:77-89`), `fallOn`/piétinement
(`:173-181`). Et trois propriétés **sans clé de contenu** (manques 3 et 4) : `isViewBlocking`/`isSuffocating`
forcés à vrai (`:66`) et `useShapeForLightOcclusion` (`:110-113`) — `content.rs:103-132` s'arrête à `occludes`.

Table de butin **déjà livrée** et **fidèlement** `minecraft:dirt` (`DefaultBlockLootTableProvider.java:75`) :
je ne l'ai pas touchée, et il ne faut pas la « corriger ».

---

## 9. Onglet créatif — ce que le Java donne, et ce que je n'avais pas le droit d'écrire

`data/minecolonies/horizon/creative_tab/` **n'était pas dans mes fichiers** : je déclare, je n'écris pas.
Voici les six entrées, avec leur justesse Java et leur position exacte.

| onglet | entrée | source Java | où l'insérer |
| --- | --- | --- | --- |
| `general.json` | `minecolonies:blockminecoloniesgrave` | `ModCreativeTabs.java:45` | après `minecolonies:blockminecoloniesrack` (index 2) |
| `general.json` | `minecolonies:blockminecoloniesnamedgrave` | `:46` | juste après la précédente |
| `general.json` | `minecolonies:decorationcontroller` | `:49` | après `minecolonies:barrel_block` (index 4) |
| `general.json` | `minecolonies:gate_iron` | `:85` (`ModItems.irongate`) | à la place du groupe des portes (`:85-86`) |
| `general.json` | `minecolonies:gate_wood` | `:86` (`ModItems.woodgate`) | juste après |
| `food.json` | `minecolonies:floodedfarmland` | `:166` | juste après `minecolonies:farmland` (index 0) |

Déjà présents, donc **rien à ajouter** : `minecolonies:colony_banner` (`:88`, présent dans `general.json`) ;
`colony_wall_banner` n'est dans **aucun** onglet côté Java (aucun `accept` de la variante murale), et
n'ayant pas d'item elle ne peut pas y être.

---

## 10. Textures et empreintes

### 10.1 Copies verbatim — SHA-256 des deux côtés

`sha256sum` de la source (`SRC-ASSETS`) **et** du fichier posé (`PORT/assets/minecolonies/…`) : les 20
empreintes sont identiques deux à deux.

| fichier (dans `PORT/assets/minecolonies/`) | SHA-256 (source = posé) |
| --- | --- |
| `blockstates/blockminecoloniesgrave.json` | `34ac2381845c27af9bd58e4aa9d21212148b888ff4dca72a722b6399fb5e2d4e` |
| `blockstates/blockminecoloniesnamedgrave.json` | `2e716a89bf6926c5fbe6b8a16c6976730eb7a4c7d7332df33647fe63eb1f5206` |
| `blockstates/decorationcontroller.json` | `e4f73871ec6b431626a28f502d5e2b67e447b46b01d9275173a5d9381210cffa` |
| `blockstates/colony_banner.json` | `192032e7ba19825373c5f8881d8d076f50655f49d1e4ce414dc5bfc48a05accd` |
| `blockstates/colony_wall_banner.json` | `192032e7ba19825373c5f8881d8d076f50655f49d1e4ce414dc5bfc48a05accd` |
| `blockstates/gate_iron.json` | `0deedd2e9a7176440bed3a72a944041761ed937ea873198b6f5197b85fb06eed` |
| `blockstates/gate_wood.json` | `fa04e4d0bd2757357e9f82cdc4ebc3fd50bec18bbbb4e518a764512125f2a107` |
| `blockstates/floodedfarmland.json` | `efcd61831b438922ea6e67b69112fd0200b5f211f769216682f6bd66d6b424e5` |
| `models/block/blockgrave.json` | `4c19c6b911a127b85a5e3ef5bcc3a65e81434fe2a8e51739f32f4e8a625c0e0a` |
| `models/block/blockgravedecayed.json` | `1734e41b11aeabdb2ce58bbf5afccf2a04e63e5eb48c09d131e7331cedc7d165` |
| `models/block/blocknamedgrave.json` | `33ffb92f49613d009bf8203593b1c1b7174743126b687614eb0517134fc68b0d` |
| `models/block/decorationcontroller.json` | `ec94d78079691de7439c82d0f418aa29cccc1305a3c531dfc5b74c73caa20704` |
| `models/block/floodedfarmland.json` | `1fd0080f0844980bbaadbac91fbe6a5d94bcac8372f6d63ae11cdfb35e5afa26` |
| `models/block/gate/gate_iron.json` | `2849343c283cbbe8e2b1be173bd1fd8653a524349ef1426a3587196da3cdfd95` |
| `models/block/gate/gate_iron_spike.json` | `f14b84f9671b6b88d3b642886ba904b8c4361c34cba1d86d5a47a3274ad396f0` |
| `models/block/gate/gate_wood.json` | `2418e555dea31d8991705614b379009f5ee0935f36373757a2e173605db364ce` |
| `models/item/blockminecoloniesgrave.json` | `fb1a55baae6a35fb7d66c90bde9cdec534d461bef1145f80509e7a06af2626e6` |
| `models/item/blockminecoloniesnamedgrave.json` | `a39ca82b98bfa56f32f440c656321587839c26e621da5a27f9c8fdeaa150ff01` |
| `models/item/decorationcontroller.json` | `484c7441b052580e7b7ffae2a3947a42a6f30b353c2010c447db896713957229` |
| `textures/gui/builderhut/builder_paper_sketch_block.png` | `867fb79a5c455d3fd6055d7b3e1ee59931fa65daadd47df25b762ec18f0a6127` |

Contrôle refait à chaque copie :

```sh
a=$(sha256sum "$SRC-ASSETS/$f" | cut -d' ' -f1); b=$(sha256sum "PORT/assets/minecolonies/$f" | cut -d' ' -f1)
[ "$a" = "$b" ] && echo "SHA-IDENTIQUE $f"
```

### 10.2 La texture de `decorationcontroller` — déviation déclarée

`SRC-ASSETS/models/block/decorationcontroller.json` cite
`minecolonies:gui/builderhut/builder_paper_sketch_block`. Ce n'est pas une texture de `textures/block/` :
elle vit sous **`textures/gui/builderhut/`**, un dossier qui **n'existait pas** dans le port (`find
PORT/assets/minecolonies/textures -maxdepth 2 -type d` ne rendait que `item/`, `entity/`, `block/` et leurs
sous-dossiers).

Ma liste de fichiers ne mentionnait que `assets/minecolonies/textures/block/`. J'ai **quand même** posé le
fichier à son chemin réel, pour deux raisons : le modèle copié le réclame (sinon l'item de la table de
décoration s'affiche en damier noir et magenta), et le dossier étant neuf, **aucune autre session ne peut
s'y trouver** — le risque de collision que la règle protège est nul. Si l'orchestrateur préfère la règle
littérale, l'annulation est exactement :

```sh
cd /workspace/port-minecolonies
rm assets/minecolonies/textures/gui/builderhut/builder_paper_sketch_block.png
rmdir assets/minecolonies/textures/gui/builderhut assets/minecolonies/textures/gui
```

Recopie, si besoin, avec contrôle d'empreinte :

```sh
cp /workspace/minecolonies-src/src/main/resources/assets/minecolonies/textures/gui/builderhut/builder_paper_sketch_block.png \
   assets/minecolonies/textures/gui/builderhut/
sha256sum assets/minecolonies/textures/gui/builderhut/builder_paper_sketch_block.png
# attendu 867fb79a5c455d3fd6055d7b3e1ee59931fa65daadd47df25b762ec18f0a6127
```

Aucun fichier existant n'a été écrasé : les 34 cibles étaient toutes absentes avant cette session
(vérifié fichier par fichier avant écriture).

---

## 11. Validation JSON

`python3 -m json.tool` sur **les 15 fichiers JSON que j'ai écrits à la main** (les 19 copies verbatim sont
validées par leur SHA, plus bas) — tous acceptés :

```
json.tool OK  data/minecolonies/horizon/block/blockminecoloniesgrave.json
json.tool OK  data/minecolonies/horizon/block/blockminecoloniesnamedgrave.json
json.tool OK  data/minecolonies/horizon/block/decorationcontroller.json
json.tool OK  data/minecolonies/horizon/block/colony_banner.json
json.tool OK  data/minecolonies/horizon/block/colony_wall_banner.json
json.tool OK  data/minecolonies/horizon/block/gate_iron.json
json.tool OK  data/minecolonies/horizon/block/gate_wood.json
json.tool OK  data/minecolonies/horizon/block/floodedfarmland.json
json.tool OK  assets/minecolonies/items/blockminecoloniesgrave.json
json.tool OK  assets/minecolonies/items/blockminecoloniesnamedgrave.json
json.tool OK  assets/minecolonies/items/decorationcontroller.json
json.tool OK  assets/minecolonies/items/gate_iron.json
json.tool OK  assets/minecolonies/items/gate_wood.json
json.tool OK  assets/minecolonies/items/floodedfarmland.json
json.tool OK  LANG_content_blocs8.json
```

### 11.1 Passe sémantique, qui est la vraie vérification

`json.tool` prouve qu'un fichier se relit ; il ne prouve pas qu'il **se charge**. J'ai donc rejoué en Python
les règles du chargeur (`mod_content.rs:609-660`, `resolve_state_values` ; la forme des clés est
vérifiée en amont par `content.rs:278-303`, `check_selection`) sur les huit déclarations :

- **espace d'états** de chaque bloc = états du gabarit × états déclarés (gabarits utilisés : `oak_planks`
  sans état, `farmland` → `moisture` 0–7, `spruce_door` → 5 propriétés, `white_banner` → `rotation` 0–15 +
  `waterlogged`, `white_wall_banner` → `facing` + `waterlogged`) ;
- **chaque état trouve une forme** (par clé, ou par `default`), et **chaque clé fournie est atteinte** —
  c'est la règle qui refuse « unknown property value tuple » ;
- **`default_state`** ne nomme que des propriétés existantes, avec des valeurs de leur domaine ;
- **chaque état trouve une variante de blockstate** (appariement partiel, celui qui permet à
  `colony_banner` d'écrire une seule clé `""`) ;
- **chaque modèle cité** par une blockstate existe dans le port, et **chaque texture du namespace
  `minecolonies`** citée par un modèle existe.

Résultat : **VERT, aucune erreur.**

```
blockminecoloniesgrave        gabarit=oak_planks        item=True   2 propriétés, 8 états, blockstate 8 variantes
blockminecoloniesnamedgrave   gabarit=oak_planks        item=True   1 propriété,  4 états, blockstate 4 variantes
decorationcontroller          gabarit=oak_planks        item=True   3 propriétés, 24 états, formes 6 clés sur facing
colony_banner                 gabarit=white_banner      item=False  2 propriétés, 32 états, blockstate 1 variante
colony_wall_banner            gabarit=white_wall_banner item=False  2 propriétés, 8 états, formes 4 clés sur facing
gate_iron                     gabarit=spruce_door       item=True   5 propriétés, 64 états, collision 8 clés sur open,facing
gate_wood                     gabarit=spruce_door       item=True   5 propriétés, 64 états, collision 8 clés sur open,facing
floodedfarmland               gabarit=farmland          item=True   2 propriétés, 16 états, forme 13/16
```

Ce que ce script **ne peut pas** prouver, et qui reste à la compilation/au chargement par l'orchestrateur :
les types exacts attendus par le schéma Rust (`hardness: f32`, `map_color: u8 ≤ 61`, `render_shape`
`SCREAMING_SNAKE_CASE`) — vérifiés à la lecture de `content.rs:103-132` et `:168-185`, pas par un compilateur.

### 11.2 Empreintes des fichiers écrits à la main (pas des copies)

| fichier | SHA-256 |
| --- | --- |
| `data/minecolonies/horizon/block/blockminecoloniesgrave.json` | `b040093d6058aaffd12e61889c1d3e48a9a7af2165fa3191defe6c35b27b62d5` |
| `data/minecolonies/horizon/block/blockminecoloniesnamedgrave.json` | `3c7dc8a634a576360fb37b11ba11512d1d497155bd462451b1c33a06ab0fe102` |
| `data/minecolonies/horizon/block/decorationcontroller.json` | `17a1b1a65296abe99cb1b05baba5859a2d5f3b1e6e0558f57d8b0ab3c2781ee2` |
| `data/minecolonies/horizon/block/colony_banner.json` | `118edcf119301870ab738911597f0c4ad496be8762bef9eeb4255796e0e5f5c2` |
| `data/minecolonies/horizon/block/colony_wall_banner.json` | `8db0648813f1215498d5fd4598bcad8a7da8fd571b1853407e6e2406b803dabd` |
| `data/minecolonies/horizon/block/gate_iron.json` | `8b720b148537844baccafcd291b4d9acc1ee92b5cbeb1d82247c0153ab6d9376` |
| `data/minecolonies/horizon/block/gate_wood.json` | `a6e55f69f08443a3d8b56bce7a90eeab2e4de64d137ba06e2a2f6e0202b7f4dc` |
| `data/minecolonies/horizon/block/floodedfarmland.json` | `5fc69f5c4b9019e64c37726a793456ece17045a17615191644ba642e89357ff1` |
| `assets/minecolonies/items/blockminecoloniesgrave.json` | `91d1fead88d42748130dbc22d1160c60a17dfc7a156a3f7b88d26c0ec465a7d4` |
| `assets/minecolonies/items/blockminecoloniesnamedgrave.json` | `c492c42d6f2f52b95dd1f57185230bf24fed154fcc4fba49aa2483d81eb54075` |
| `assets/minecolonies/items/decorationcontroller.json` | `306f801be42e4d40868b67fcd942e26bfbb5a3c8b19e17ec6c04235cd02619c7` |
| `assets/minecolonies/items/gate_iron.json` | `e4de6bbab19b45cb46216695350643891408108926652df29a9393afd21f0f98` |
| `assets/minecolonies/items/gate_wood.json` | `31ccc3e7b3339ea454dc2163987ca948ad1cd82b362b954065a9e2c45f331420` |
| `assets/minecolonies/items/floodedfarmland.json` | `5645360d82362e4434ac6fde9185c94c5c7c40c23691f0f81d9dc21a092e2669` |
| `LANG_content_blocs8.json` | `0c42f00d2c5b32e8051492a76522d7c1b0eb5e9ff8027e982a54554950412541` |

---

## 12. Journal, écarts, et ce que je n'ai pas fait

### 12.1 Ce qui est fini

Les huit déclarations, les huit blockstates, les huit modèles de bloc, les trois modèles d'item, les six
définitions d'item, la texture, et `LANG_content_blocs8.json` — soit **34 + 1 + 1 fichiers**, tous validés
(`json.tool` + passe sémantique du §11.1).

### 12.2 Les trois écarts, tous déclarés

1. **`data/minecolonies/horizon/item/colony_banner.json` n'a pas reçu sa ligne `block`** (§4.3) : fichier
   interdit. C'est la seule chose qui empêche la bannière de colonie d'être posable.
2. **`data/minecolonies/horizon/creative_tab/` non modifié** (§9) : six entrées à ajouter, avec les lignes
   Java.
3. **La texture copiée hors `textures/block/`** (§10.2) : chemin réel `textures/gui/builderhut/`, dossier
   neuf, annulation donnée.

### 12.3 Ce que j'ai trouvé de faux ailleurs, et que je n'ai pas corrigé (pas mes fichiers)

- **`PORT/src/blocks/decoration.rs:47-53`** déclare les variantes de tombe `["default", "decayed"]`, et son
  test `:423-427` (`the_two_variants_hold_java_s_own_names_in_java_s_own_order`) **défend cette valeur**.
  Le Java dit `blockgravedefault` / `blockgravedecayed` (`GraveType.java:9-10`, `:66-69`) et le blockstate
  source aussi. Mon JSON suit le Java : **le test Rust est faux**, il doit être corrigé côté `src/`. Aucun
  test Rust ne relit `data/minecolonies/horizon/block/` (vérifié : `grep -rn "horizon/block" PORT/src` ne rend
  que des commentaires), donc mon JSON ne le fait pas échouer — mais la table Rust et le contenu se
  contrediront jusqu'à ce que quelqu'un tranche.
- **`BLOCS_MANQUANTS.md` §2.3/§3.2/§4.2** cite `DefaultBlockLootTableProvider.java:88-89` pour le commentaire
  « intentionally no drops -- creative only ». Il est en réalité à **`:84-85`** (vérifié : la ligne 84 porte le
  commentaire, la 85 est la ligne `saveBlock` mise en commentaire). Les autres renvois du document à ce
  fichier (`:63`, `:64`, `:65`, `:66`, `:75`) sont exacts, et `:55-90` couvre bien l'absence des deux tombes.
- **`PORT/data/minecolonies/horizon/block/blockhutbarrackstower.json`** n'a **aucun**
  `assets/minecolonies/items/blockhutbarrackstower.json` (77 des 78 blocs en ont un). Son item n'aura donc
  pas de modèle tant que ce fichier manque : un fichier d'une ligne, à la convenance de qui tient `items/`.

### 12.4 Ce que je n'ai pas fait, et pourquoi

- **Aucune compilation, aucun `port-check`** : cette tranche ne touche pas `src/`, et il n'y a pas de
  toolchain Rust dans ce conteneur (règle de la mission). La vérification est celle du §11.
- **Aucun commit, aucun `git add`, aucune commande réseau** : l'index est intact (`git status` n'a été lu
  qu'en lecture).
- **Aucun fichier de recette, de butin, de block entity, de menu, de hook** : les cinq tables de butin
  nécessaires existaient déjà (`colony_banner`, `colony_wall_banner`, `gate_iron`, `gate_wood`,
  `floodedfarmland`), et les trois autres blocs n'en ont **pas** dans la source — il ne faut pas leur en
  inventer une.
- **Aucune clé écrite dans `assets/minecolonies/lang/en_us.json`** : `LANG_content_blocs8.json` ne contient
  que les 8 clés des blocs qui en ont une, plus rien d'autre.

### 12.5 Les clés de langue livrées, et celles que j'ai laissées

| clé | valeur | ligne source |
| --- | --- | --- |
| `block.minecolonies.blockminecoloniesgrave` | `Grave` | `manual_en_us.json:816` |
| `block.minecolonies.blockminecoloniesnamedgrave` | `Named Grave` | `:817` |
| `block.minecolonies.decorationcontroller` | `Decoration Controller` | `:1220` |
| `block.minecolonies.gate_iron` | `Iron Gate` | `:276` |
| `block.minecolonies.gate_iron.name` | `Iron Gate` | `:275` |
| `block.minecolonies.gate_wood` | `Wooden Gate` | `:278` |
| `block.minecolonies.gate_wood.name` | `Wooden Gate` | `:277` |
| `block.minecolonies.floodedfarmland` | `Flooded Soil` | `:2784` |

Laissée de côté, avec sa raison : `com.minecolonies.coremod.item.gate.place` (`:967`, constante
`api/util/constant/TranslationConstants.java:376`). Elle est lue par `ItemGate.appendHoverText`
(`core/items/ItemGate.java:33-40`) — une classe d'item que le contenu ne sait pas déclarer. La clé serait
morte ; elle appartient à la tranche « comportement des portes », pas au contenu.

`fr_fr` est vide et c'est mesuré : `src/main/resources/assets/minecolonies/lang/` ne contient **que**
`manual_en_us.json` (`find` sur toute l'arborescence source ne rend aucun `fr_fr*`). Je n'ai donc inventé
aucune traduction.
