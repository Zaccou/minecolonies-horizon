# Les 8 blocs manquants, découpés en tranches portables

Mesure faite le **2026-11-17**, sur ce dépôt, sur `/workspace/minecolonies-src` (Java 1.20.1) et sur le
clone de l'API de mods `arismoko/horizon`.

> **Où est le clone de l'API.** La mission désigne `/home/zaccou/horizon`. Vérifié : ce clone-là est
> **l'amont du jeu** (`horizon-rust/horizon`) et il n'a **aucun** crate `horizon-mod-vocab` ni
> `horizon-mod-package` — `ls -d /home/zaccou/horizon/crates/horizon-mod-*` ne rend que
> `horizon-mod-api-gen`, `horizon-mod-deps`, `horizon-mod-registry`. Les crates de l'API sont dans
> `/home/zaccou/horizon-modapi`, monté ici en `/workspace/horizon` (`AGENTS.md` du workspace). Toutes
> les références `crates/…` ci-dessous sont donc relatives à `/workspace/horizon`, et tous les fichiers
> de `data/`, `assets/` et `src/` à `/workspace/port-minecolonies`.

## 0. Les comptes, rejoués (pas recopiés)

```sh
ls data/minecolonies/horizon/block/*.json | wc -l   # 78
ls data/minecolonies/horizon/item/*.json  | wc -l   # 69
ls assets/minecolonies/blockstates/*.json | wc -l   # 78
ls assets/minecolonies/models/block      | wc -l   # 83   (80 .json + 3 dossiers : rack 8, barrel_block 7, crops 15)
ls assets/minecolonies/models/item/*.json| wc -l   # 156
ls assets/minecolonies/items/*.json      | wc -l   # 184
grep "\.registerBlock(registry)" src/main/java/com/minecolonies/apiimp/initializer/ModBlocksInitializer.java \
  | grep -vc "^[[:space:]]*//"                      # 86
```

Le dossier n'a pas bougé depuis `INVENTAIRE_MANQUES.md` : **78 blocs déclarés sur 86 enregistrés, donc
8 manquants**, et les 8 sont bien ceux du §1 de cet inventaire. Vérifié bloc par bloc :
`ModBlocksInitializer.java:115,116,120,123,124,125,126,128`, aucun n'a de fichier dans
`data/minecolonies/horizon/block/`.

**Ce que l'inventaire ne pouvait pas dire, et qui change la lecture.** « Non portable en contenu pur »
reste vrai pour les 8 — mais « contenu pur » n'est pas « Horizon ». L'API de ce fork expose
**716 hooks** (`ls crates/horizon-mod-vocab/src/hooks | wc -l` → 716), dont exactement ceux que ces 8
blocs réclament : `random_tick`, `tick_block`, `block_entity_tick`, `can_survive`, `farmland_trample`,
`moisture_change`, `can_be_hydrated`, `state_for_placement`, `neighbor_changed`,
`block_use_without_item`, `player_destroyed_block`, `block_drops`, `block_clone_item`,
`block_entity_submit` — et `block_entity_submit` sait dessiner du **texte** (`native_draw_text`,
`crates/horizon-mod-vocab/src/hooks/notes.rs:1758-1766`), ce qui règle le cas de la tombe nommée.

Sur les 8 : **5 ont déjà leur table de butin** (`ls data/minecolonies/loot_table/blocks/ | wc -l` →
83, et `colony_banner`, `colony_wall_banner`, `gate_iron`, `gate_wood`, `floodedfarmland` y sont),
**la seule texture dont ils aient besoin est déjà là** (`assets/minecolonies/textures/block/farmland_moist.png`,
même SHA que la source, §A.1), et **0 a sa déclaration de bloc**. Le travail restant est donc
asymétrique : du contenu pour les huit, et de la colle Rust derrière — un bloc entity à brancher pour
cinq d'entre eux, une règle de random tick pour un, une règle de mur pour deux.

## 1. Les 8, en une table

| id de registre | enregistrement Java | classe(s) Java | contenu pur ? | tranche de contenu possible maintenant ? |
| --- | --- | --- | --- | --- |
| `blockminecoloniesgrave` | `ModBlocksInitializer.java:115` | `BlockMinecoloniesGrave` | non | **oui**, 6 fichiers |
| `blockminecoloniesnamedgrave` | `:116` | `BlockMinecoloniesNamedGrave` | non | **oui**, 5 fichiers |
| `decorationcontroller` | `:120` | `BlockDecorationController` | non | **oui**, 6 fichiers |
| `colony_banner` | `:123` | `BlockColonyFlagBanner` | non | **oui**, 2 fichiers + 1 ligne à ajouter |
| `colony_wall_banner` | `:124` | `BlockColonyFlagWallBanner` | non | **oui**, 2 fichiers |
| `gate_iron` | `:125` | `BlockGate` | non | **oui**, 5 fichiers |
| `gate_wood` | `:126` | `BlockGate` | non | **oui**, 4 fichiers |
| `floodedfarmland` | `:128` | `MinecoloniesFarmland` | non | **oui**, 4 fichiers |

**8 sur 8 ont une tranche de contenu pure qui peut entrer aujourd'hui, sans une ligne d'API neuve.**
Ce qui reste suspendu n'est jamais le *bloc* : c'est son comportement (§3 de chaque fiche), et ce
comportement a un hook nommé dans 7 cas sur 8 ; les manques réels sont listés au §10.

---

## 2. `blockminecoloniesgrave`

### 2.1 Identité

- Id : `blockminecoloniesgrave` — `BLOCK_NAME` (`core/blocks/BlockMinecoloniesGrave.java:54`), rendu par
  `getRegistryName()` (`:73-76`).
- Classe : `BlockMinecoloniesGrave extends AbstractBlockMinecoloniesGrave<BlockMinecoloniesGrave>`
  (`:44`), elle-même `extends AbstractBlockMinecolonies<B> implements EntityBlock`
  (`api/blocks/AbstractBlockMinecoloniesGrave.java:9`).
- États : `FACING` (4 valeurs, `AbstractBlockMinecoloniesGrave.java:16`) et `VARIANT`
  (`EnumProperty<GraveType>`, `:11`), enregistrés à `BlockMinecoloniesGrave.java:69` et `:193`.
- Matériau : `MapColor.STONE`, `SoundType.STONE`, `strength(1.5F, 5F)` (`:68`), `noOcclusion()`
  (`AbstractBlockMinecoloniesGrave.java:20`).

### 2.2 Ce qui l'empêche d'être du contenu pur

1. **Une block entity** : `newBlockEntity` → `TileEntityGrave` (`BlockMinecoloniesGrave.java:198`),
   qui étend `AbstractTileEntityGrave extends TileEntityRack implements MenuProvider`
   (`api/tileentities/AbstractTileEntityGrave.java`). Quatre champs sauvés :
   `decaytimer` (int), `decayed` (bool), `gravedata` (compound), plus l'inventaire de coque
   (`TileEntityGrave.java:141-168`). Inventaire : `DEFAULT_SIZE * 2` = **54 slots**
   (`AbstractTileEntityGrave.java:42`).
2. **Un tick de colonie** : `onColonyTick(delay)` (`TileEntityGrave.java:228-250`) décrémente un
   compteur de `12000` ticks (`AbstractTileEntityGrave.java:22`), décompose la tombe une première fois
   (`:235-240`), puis la vide et la remplace par de l'air (`:243-245`).
3. **Un menu** : `getDisplayName()` rend le littéral `"Grave"` (`:218`) et `createMenu` ouvre
   `ContainerGrave` (`:206-212`).
4. **Une casse qui vide l'inventaire** : `onRemove` largue le contenu (`BlockMinecoloniesGrave.java:204-220`).

### 2.3 Ce que le moteur a déjà

| besoin | dans le moteur ? | où |
| --- | --- | --- |
| block entity avec compound sauvé | **oui** | `Registrar::block_container` (`crates/horizon-mod-vocab/src/parts/default_capabilities.rs:36`) + hook `block_entity` ; le port l'utilise déjà : `src/hut.rs:85` et `src/hut.rs:101-108` |
| tick par block entity | **oui, non câblé** | `crates/horizon-mod-vocab/src/hooks/block_entity_tick.rs:1-35` (server, `listen`, `scope = "block_entity"`, corpus `nbt`/`items`/`data`) — **`src/lib.rs:6-7` dit « no tick hook at all »**, et le slot `src/loops/hut_tick.rs:15-24` ne transmet qu'un compteur, pas l'entité |
| menu à 54 slots | **oui** | `data/<ns>/horizon/menu/<nom>.json` (`{"slots": 54}`, schéma `MenuType` `crates/horizon-mod-package/src/content.rs:772-793`) ou `Registrar::block_container` en code |
| clic qui ouvre l'écran | **oui** | `right_click_block` (`hooks/right_click_block.rs`), déjà souscrit : `src/lib.rs:163` |
| larguer le contenu à la casse | **oui** | `block_drops` (`hooks/block_drops.rs:1-24`) |
| forme 0,1–0,9 et collision vide | **oui** | `shapes` / `collision_shapes` (`content.rs:390-391`) |
| `propagatesSkylightDown() == false` (`BlockMinecoloniesGrave.java:78-82`) | **non** | aucune clé : `BlockProperties` n'a ni `propagates_skylight` ni équivalent (`content.rs:103-132`) |

Côté port, **la règle est déjà écrite** : `src/tile_entities/grave.rs` (264 lignes) porte
`DECAY_TIMER` (`:41`), les deux décompositions, la troncature du délai et l'inventaire par
`super::rack::Content` (`:152-160`). La table d'états est `src/blocks/decoration.rs:204-213`
(`FACING` `:36-42`, `GRAVE_VARIANT` `:47-53`).

**Piège de valeur, à ne pas recopier de la table Rust.** `GraveType.getSerializedName()` rend le champ
`name` (`api/blocks/types/GraveType.java:9-10`, `:66-69`), soit **`blockgravedefault`** et
**`blockgravedecayed`** — ce que le blockstate source écrit (`blockstates/blockminecoloniesgrave.json`).
`default` et `decayed` sont les `unlocalizedName`, des clés de traduction. La table du port
(`src/blocks/decoration.rs:47-53`) **et son test** (`:423-427`,
`the_two_variants_hold_java_s_own_names_in_java_s_own_order`) disent `["default","decayed"]` : c'est
faux, et recopié tel quel il fait que le blockstate ne se lie à aucun état (`docs/modpacks.md:290-293`
— un blockstate qui ne se lie pas est journalisé et ignoré, le bloc prend le modèle manquant).
Le JSON doit écrire `blockgravedefault` / `blockgravedecayed`.

### 2.4 La tranche minimale

Entre maintenant, sans API neuve :

- déclaration `data/minecolonies/horizon/block/blockminecoloniesgrave.json` — gabarit
  `minecraft:oak_planks` (bloc plein, **aucun** état au gabarit). **Pas `minecraft:crafting_table`** :
  ce gabarit apporte `CraftingTableBlock`, dont le clic droit ouvre un établi (le piège est déjà
  documenté par le lot A, `CONTENU_content_blocs_a.md` §1) ;
- `facing` (4 valeurs) et `variant` (2 valeurs, noms Java) en `state_properties`, `default_state`
  `north` / `blockgravedefault` ;
- `properties` : `hardness 1.5`, `explosion_resistance 5.0`, `requires_tool false`,
  `sounds "minecraft:stone"` (= `SoundType.STONE`), `map_color 11` (= `MapColor.STONE`,
  `src/blocks/mod.rs:322`), `occludes false` (`noOcclusion()`) ;
- `shapes` `{"default": [[0.1,0.1,0.1, 0.9,0.9, 0.9]]}` (`BlockMinecoloniesGrave.java:64`),
  `collision_shapes` `{"default": []}` (`:184-188`) ;
- blockstate, deux modèles de bloc et le modèle d'item **copiés à l'octet** ; **aucune texture** : les
  trois modèles n'empruntent que `block/polished_andesite` (vanille) ;
- **pas de table de butin** : la source n'en génère aucune pour cette tombe
  (`DefaultBlockLootTableProvider.java:55-90`, aucun `saveBlock` pour elle), donc rien à écrire ;
- clé de langue `block.minecolonies.blockminecoloniesgrave` = `"Grave"` (`manual_en_us.json:816`).

Suspendu : le tick de décomposition (§2.3, hook présent, câblage absent), le menu, le largage.

### 2.5 Le chiffre

- **6 fichiers** : 1 déclaration, 1 blockstate, 2 modèles de bloc, 1 modèle d'item, 1 définition d'item.
- **570 lignes Java** à reproduire pour le comportement : 222 (`BlockMinecoloniesGrave`) + 23
  (abstraite) + 252 (`TileEntityGrave`) + 73 (`AbstractTileEntityGrave`) ; **0 déjà en Rust côté
  bloc**, **264 lignes déjà en Rust côté block entity** (`src/tile_entities/grave.rs`), plus les 54
  slots réutilisés de `src/tile_entities/rack.rs`.

---

## 3. `blockminecoloniesnamedgrave`

### 3.1 Identité

- Id : `blockminecoloniesnamedgrave` (`core/blocks/BlockMinecoloniesNamedGrave.java:42`, rendu `:57-60`).
- Classe : `BlockMinecoloniesNamedGrave extends AbstractBlockMinecoloniesNamedGrave<…>` (`:32`),
  qui `implements EntityBlock` (`api/blocks/AbstractBlockMinecoloniesNamedGrave.java:9`).
- État : `FACING` seul (`:75-78`).
- Matériau : `MapColor.STONE`, `SoundType.STONE`, `strength(5F, 1F)`, **`noLootTable()`** (`:37-51`),
  `noOcclusion()` (`AbstractBlockMinecoloniesNamedGrave.java:20`).

### 3.2 Ce qui l'empêche d'être du contenu pur

1. **Une block entity** : `newBlockEntity` → `TileEntityNamedGrave` (`:82`), dont tout est dans
   `AbstractTileEntityNamedGrave` : un seul champ sauvé, `content` (`:20`), une **liste de chaînes**
   (`ArrayList<String> textLines`, `:31`), défaut `"Unknown Citizen"` (`:37`).
2. **Un rendu custom** : `TileEntityNamedGraveRenderer` (129 lignes,
   `core/client/render/TileEntityNamedGraveRenderer.java:22`) dessine la plaque avec la police du jeu
   (`:51`).
3. **Une survie** : `canSurvive` exige un bloc plein dessous et pas une autre tombe nommée
   (`:148-153`).
4. **`noLootTable()`** (`:51`) : rien ne tombe, et rien à déclarer.

### 3.3 Ce que le moteur a déjà

| besoin | dans le moteur ? | où |
| --- | --- | --- |
| block entity + compound | **oui** | `hooks/block_entity.rs`, `parts/default_capabilities.rs:36` |
| dessiner du texte sur le bloc | **oui** | `native_draw_text` (`BlockEntityDrawContext::text(text, at, rgb, glowing, outline)` + `text_width`), `hooks/notes.rs:1758-1766` |
| bornes de rendu (le modèle monte à 1,1) | **oui** | `block_entity_render_bounding_box` (`hooks/block_entity_render_bounding_box.rs`) |
| synchronisation client | **oui** | `block_entity_update_tag`, `block_entity_data_received` |
| survie du bloc | **oui** | `can_survive` (`hooks/can_survive.rs`, server, `replace`, `scope = "block"`) |
| tick | **non requis** | Java n'a aucun tick ici |

Côté port : `src/tile_entities/named_grave.rs` (134 lignes) porte la clé `content`, le défaut
`"Unknown Citizen"` et le piège de `load` qui **vide** la liste avant de lire (`:56-64`), reproduit et
testé.

Ce bloc ne demande **aucun câblage neuf** : il n'a ni tick ni inventaire.

### 3.4 La tranche minimale

- déclaration sur gabarit `minecraft:oak_planks` (voir §2.4 pour le refus de `crafting_table`) ;
- `facing` déclaré (4 valeurs, `north` par défaut) ;
- `properties` : `hardness 5.0`, `explosion_resistance 1.0`, `sounds "minecraft:stone"`,
  `map_color 11`, `occludes false` ;
- `shapes` **et** `collision_shapes` à `[[0,0,0, 1,1.1,1]]` (`BlockMinecoloniesNamedGrave.java:89-92`) ;
- blockstate + modèle de bloc + modèle d'item copiés ; **aucune texture** (le modèle n'emprunte que
  `block/polished_andesite`) ;
- **pas de table de butin** : `noLootTable()` (`:51`) et aucun `saveBlock`
  (`DefaultBlockLootTableProvider.java:55-90`) ;
- clé `block.minecolonies.blockminecoloniesnamedgrave` = `"Named Grave"` (`manual_en_us.json:817`).

Suspendu : les trois lignes de texte et leur rendu (données déjà portées, dessin à brancher).

### 3.5 Le chiffre

- **5 fichiers** : 1 déclaration, 1 blockstate, 1 modèle de bloc, 1 modèle d'item, 1 définition d'item.
- **449 lignes Java** : 154 + 21 + 31 + 114 (`AbstractTileEntityNamedGrave`) + 129 (rendu) ;
  **134 lignes déjà en Rust** (`src/tile_entities/named_grave.rs`), rendu non porté.

---

## 4. `decorationcontroller`

### 4.1 Identité

- Id : `decorationcontroller` (`core/blocks/BlockDecorationController.java:61`, rendu `:98-101`).
- Classe : `BlockDecorationController extends AbstractBlockMinecoloniesDirectional<…> implements
  IBuilderUndestroyable, IAnchorBlock, EntityBlock, ILeveledBlueprintAnchorBlock, SimpleWaterloggedBlock`
  (`:51`), donc `DirectionalBlock` (`api/blocks/AbstractBlockMinecoloniesDirectional.java:9`) : **six
  directions**, pas quatre.
- États : `FACING` (6), `MIRROR` (booléen, `:71`), `WATERLOGGED` (booléen, `:94`), déclarés `:204-207`.
- Matériau : `MapColor.WOOD`, `SoundType.WOOD`, `strength(5F, 1F)`, `noCollission()` (`:93`).
- Rendu : `RenderShape.INVISIBLE` (`:174-177`).

### 4.2 Ce qui l'empêche d'être du contenu pur

1. **Une block entity** `TileEntityDecorationController` (`:211-214`, 276 lignes) : le schéma
   décoratif qu'elle décrit. Champs sauvés : le nom et le chemin du blueprint, le pack, deux coins,
   la carte `position → tags` (`:47-76`), plus `cachedRotation` et `isMirrored`.
2. **Une fenêtre** : `use` ouvre `WindowDecorationController` côté client (`:162-169`, 179 lignes).
3. **Une forme qui lit le voisin** : `getShape` prend la forme du bloc *devant* et translate la boîte
   de 0,3 selon la face (`:104-132`).
4. **Un niveau de schéma** : `getLevel` extrait les chiffres du nom de schéma (`:244-260`).

### 4.3 Ce que le moteur a déjà

| besoin | dans le moteur ? | où |
| --- | --- | --- |
| block entity sans tick ni inventaire | **oui** | `hooks/block_entity.rs` |
| rendu invisible | **oui** | `properties.render_shape` (`content.rs:121`, valeurs `MODEL` / `ENTITYBLOCK_ANIMATED` / `INVISIBLE`, `content.rs:168-185`) |
| six directions déclarées | **oui** | `state_properties` accepte une énumération libre (`StateProperty::Enum`, `content.rs:358-363`) |
| forme qui lit le voisin | **oui, à la main** | `level_block_state` (`crates/horizon-mod-vocab/src/host/levels.rs:304`) pour lire le bloc devant ; la boîte par face est une donnée |
| fenêtre à l'appel | **oui** | `right_click_block` (`src/lib.rs:163`) + le port a la fenêtre : `src/ui_window_03/decoration.rs` (444 lignes) |
| NBT de schéma (nom, chemin, pack, coins, tags) | **oui** | compound libre de la block entity ; le port a la règle : `src/tile_entities/decoration.rs` (308 lignes) |

Côté port : `src/blocks/chantier.rs:111-135` porte le bloc (`SIX_WAY` `:93-99`, `MIRROR` `:102-108`,
`.undestroyable_block()`), et `INVENTAIRE`/`src/blocks/MANQUANT.md` §5 rappellent déjà que `facing` y a
**six** valeurs.

### 4.4 La tranche minimale

- déclaration sur gabarit `minecraft:oak_planks` ;
- `state_properties` : `facing` (`down`,`up`,`north`,`south`,`west`,`east`), `mirror` (booléen),
  `waterlogged` (booléen) ; `default_state` `north` / `false` / `false` (`:94`) ;
- `properties` : `hardness 5.0`, `explosion_resistance 1.0`, `sounds "minecraft:oak_planks"`,
  `map_color 13`, et **pas de `occludes`** : le Java n'appelle pas `noOcclusion()`
  (`BlockDecorationController.java:93`), sa forme suffit à ne rien occlure ; **`render_shape "INVISIBLE"`** ;
- `shapes` : les six boîtes `AABB_*` (`:76-86`) indexées par `facing` (une `properties: ["facing"]`
  suffit, `content.rs:256-263`) ; `collision_shapes` `{"default": []}` (`noCollission()`) ;
- blockstate + modèle de bloc + modèle d'item copiés ;
- **1 texture à copier** : le modèle cite `minecolonies:gui/builderhut/builder_paper_sketch_block`
  (les autres liens sont vanilla : `block/stripped_oak_log`, `block/coal_block`,
  `block/yellow_concrete`, `block/stripped_birch_log`) ;
- **pas de table de butin** : la source la met volontairement de côté, « intentionally no drops --
  creative only » (`DefaultBlockLootTableProvider.java:88-89`) — à ne pas écrire, et à ne pas
  « réparer » en en ajoutant une ;
- clé `block.minecolonies.decorationcontroller` = `"Decoration Controller"` (`manual_en_us.json:1220`).

Suspendu : la translation de la boîte selon la forme du voisin (la version content donne la boîte
« sans voisin », `:110-121`), et le `getLevel` du schéma.

### 4.5 Le chiffre

- **6 fichiers** : 1 déclaration, 1 blockstate, 1 modèle de bloc, 1 modèle d'item, 1 définition
  d'item, 1 PNG.
- **716 lignes Java** : 261 (bloc) + 276 (block entity) + 179 (fenêtre) ; **308 lignes déjà en Rust**
  (`src/tile_entities/decoration.rs`) et **444** pour la fenêtre (`src/ui_window_03/decoration.rs`).

---

## 5. `colony_banner`

### 5.1 Identité

- Id : `colony_banner` — `REGISTRY_NAME` (`api/blocks/decorative/AbstractColonyFlagBanner.java:32`),
  rendu par `BlockColonyFlagBanner.getRegistryName()` (`core/blocks/decorative/BlockColonyFlagBanner.java:84-87`).
- Classe : `BlockColonyFlagBanner extends AbstractColonyFlagBanner<…>`, qui
  `extends AbstractBannerBlock implements IBlockMinecolonies` (`AbstractColonyFlagBanner.java:30`) —
  donc `BannerBlock` de la vanille, couleur `DyeColor.WHITE` (`:38`).
- État : `ROTATION_16` (`BlockColonyFlagBanner.java:30`), **0 à 15**, défaut 0 (`:36`).
- Matériau : `MapColor.WOOD`, `SoundType.WOOD`, `noCollission()`, `strength(1F)`
  (`AbstractColonyFlagBanner.java:39-44`).

### 5.2 Ce qui l'empêche d'être du contenu pur

1. **Une block entity** : `newBlockEntity` → `TileEntityColonyFlag` (`:48-51`), partagée avec la
   variante murale (`TileEntityInitializer.java:44`). Champs sauvés : `Patterns` (liste de motifs) et
   `colony` (entier, `-1` = aucune colonie) (`TileEntityColonyFlag.java:32-35`).
2. **Un rendu custom** : `TileEntityColonyFlagRenderer` (115 lignes,
   `core/client/render/TileEntityColonyFlagRenderer.java:38`) dessine le drapeau ; le blockstate
   source le dit à sa façon — il ne déclare qu'un modèle de remplacement,
   `{"": {"model": "block/banner"}}` (`blockstates/colony_banner.json`), c'est-à-dire la bannière
   vanille blanche en attendant la block entity.
3. **Un item qui copie des motifs** : `ItemColonyFlagBanner extends BannerItem`
   (`core/items/ItemColonyFlagBanner.java:33`, 90 lignes) duplique les motifs de la bannière cliquée
   (`:47-58`), et `getCloneItemStack` refait l'item depuis la block entity
   (`AbstractColonyFlagBanner.java:79-96`).

### 5.3 Ce que le moteur a déjà

| besoin | dans le moteur ? | où |
| --- | --- | --- |
| block entity + compound | **oui** | `hooks/block_entity.rs` |
| `rotation` 0–15 **sans la déclarer** | **oui** | le gabarit `minecraft:white_banner` la porte (`BannerBlock` = `SimpleWaterloggedBlock`-libre, `ROTATION_16`) : c'est `StateIn::Template("minecraft:white_banner")`, `src/blocks/decoration.rs:87-93` |
| dessiner le drapeau | **oui** | `block_entity_submit` (`hooks/block_entity_submit.rs:1-20`) + `native_draw_quad` / `native_draw_cube`, `hooks/notes.rs:1750-1766` |
| item recopié au Ctrl+clic | **oui** | `block_clone_item` (`hooks/block_clone_item.rs:1-6`) |
| survie (support dessous) | **oui** | `can_survive` (`hooks/can_survive.rs`), car la bannière debout vanille n'en a pas |
| drapeau de la colonie | **non, côté port** | `MANQUANT.md` §11 : `crate::colony::Colony` n'a pas le blason ; `ColonyFlag::sync_from_colony(&[BannerLayer])` prend la liste en paramètre (`src/tile_entities/colony_flag.rs:147`) |

### 5.4 La tranche minimale

**Collision de contenu à trancher avant d'écrire quoi que ce soit.** `data/minecolonies/horizon/item/colony_banner.json`
existe déjà (`{"template": "minecraft:white_banner", "max_stack_size": 16}`) et **ne place aucun
bloc** : il n'a pas de clé `block`. Or `content.rs:1068-1071` refuse
`"item {id} is declared twice, or is also a block's item"` : une déclaration
`block/colony_banner.json` avec `"item": true` entrerait en collision avec ce fichier.
Deux formes valent ; une seule ne demande aucune suppression :

- **recommandée** — garder le fichier d'item et lui ajouter **une ligne** :
  `"block": "minecolonies:colony_banner"` (clé `Item.block`, `content.rs:673-674` ; une valeur dans le
  namespace de l'item est acceptée, `content.rs:1504-1512`), puis déclarer le bloc avec
  `"item": false` ;
- l'autre — `"item": true` sur le bloc **et** supprimer le fichier d'item ; c'est une suppression, donc
  pas une ligne à moi.

Le reste entre maintenant :

- déclaration `block/colony_banner.json` sur gabarit **`minecraft:white_banner`** (la couleur blanche
  est celle du Java, `AbstractColonyFlagBanner.java:38`) ;
- `properties` : `hardness 1.0`, `explosion_resistance 1.0`, `sounds "minecraft:oak_planks"`,
  `map_color 13`, `requires_tool false` ; **pas de `occludes`** : le Java n'appelle pas `noOcclusion()`
  (`AbstractColonyFlagBanner.java:39-44`), et absent veut dire « comme le gabarit » (`content.rs:125-127`) ;
- `shapes` : `[[0.25,0,0.25, 0.75,1,0.75]]` (`BlockColonyFlagBanner.java:31`) ;
  `collision_shapes` `{"default": []}` (`noCollission()`) ;
- blockstate copié **tel quel** (`{"": {"model": "block/banner"}}`) ; le modèle d'item
  (`assets/minecolonies/models/item/colony_banner.json` → `item/template_banner`) et la définition
  d'item existent déjà ;
- table de butin : **déjà présente** (`data/minecolonies/loot_table/blocks/colony_banner.json`,
  `saveBlock(ModBlocks.blockColonyBanner, registrar)` à `DefaultBlockLootTableProvider.java:63`) ;
- clé `block.minecolonies.colony_banner` = `"Colony Flag Banner"` : **déjà dans
  `assets/minecolonies/lang/en_us.json:94`**.

Suspendu : le drapeau lui-même (motifs + rendu), et l'item qui copie les motifs.

### 5.5 Le chiffre

- **2 fichiers neufs + 1 ligne ajoutée** : 1 déclaration, 1 blockstate, 1 clé dans le fichier d'item
  existant. Aucun PNG, aucun modèle neuf, aucune table de butin.
- **456 lignes Java** pour la bannière debout : 88 (bloc) + 110 (abstraite, partagée avec la variante
  murale) + 143 (block entity) + 115 (rendu) ; **248 lignes déjà en Rust**
  (`src/tile_entities/colony_flag.rs`), plus `ItemColonyFlagBanner` (90 lignes) non porté. Le
  modèle d'item de la source (`models/item/colony_banner.json`) et sa définition sont déjà là.

---

## 6. `colony_wall_banner`

### 6.1 Identité

- Id : `colony_wall_banner` — `REGISTRY_NAME_WALL` (`AbstractColonyFlagBanner.java:33`), rendu par
  `BlockColonyFlagWallBanner.getRegistryName()` (`core/blocks/decorative/BlockColonyFlagWallBanner.java:106-109`).
- Classe : `BlockColonyFlagWallBanner extends AbstractColonyFlagBanner<…>` (`:32`) — **même classe
  abstraite** que la bannière debout, donc même block entity, mêmes matériaux
  (`AbstractColonyFlagBanner.java:37-44`).
- État : `HORIZONTAL_FACING` (`BlockColonyFlagWallBanner.java:34`, `:103`).
- **Aucune clé de langue** : `getDescriptionId()` renvoie celle de l'item (`:48`).

### 6.2 Ce qui l'empêche d'être du contenu pur

Même block entity que §5.2 (point 1), même rendu (point 2). Deux choses propres à la variante murale :

- **la survie et la pose murale** : `canSurvive` exige un bloc plein derrière (`:51-54`), et
  `getStateForPlacement` essaie les directions horizontales de la plus proche à la plus loin jusqu'à
  une qui survit (`:69-90`) ;
- **elle n'a pas d'item à elle** : en 1.20.1, c'est `ItemColonyFlagBanner extends BannerItem` qui pose
  l'une ou l'autre forme (`ItemColonyFlagBanner.java:33-41`).

### 6.3 Ce que le moteur a déjà

| besoin | dans le moteur ? | où |
| --- | --- | --- |
| block entity + rendu | **oui** | `hooks/block_entity.rs`, `block_entity_submit` |
| `facing` 4 valeurs **sans la déclarer** | **oui** | gabarit `minecraft:white_wall_banner` (`StateIn::Template`, `src/blocks/decoration.rs:97-103`) |
| survie murale | **oui** | `can_survive` — et le gabarit `white_wall_banner` (`WallBannerBlock.canSurvive`) la porte déjà |
| pose qui essaie les directions | **oui** | `state_for_placement` (`hooks/state_for_placement.rs`, server, `replace`, `scope = "block"`) |
| **un item qui pose deux blocs** | **non** | `Item.block` est **un** bloc (`content.rs:673-674`) ; `wall_block` n'existe que pour les panneaux et le refuse ailleurs ("wall_block needs a standing or ceiling sign template", `content.rs:1714-1716`) |

C'est **le seul manque d'API dur des 8** : un item de bannière qui choisit entre la forme debout et la
forme murale n'a pas de clé de contenu. La variante murale peut donc entrer, mais **rien ne la posera**
tant que ce n'est pas décidé (soit un hook de pose dans le mod natif, soit une clé `wall_block` élargie
aux bannières — une demande d'API, pas un bloc à forcer).

### 6.4 La tranche minimale

- déclaration `block/colony_wall_banner.json` sur gabarit **`minecraft:white_wall_banner`**,
  `"item": false` (elle n'a pas d'item, et la collision d'id serait immédiate) ;
- `properties` : mêmes valeurs que §5.4, et **pas de `occludes`** pour la même raison (`AbstractColonyFlagBanner.java:39-44`) ;
- `shapes` : les quatre boîtes de `BANNER_SHAPES` (`BlockColonyFlagWallBanner.java:35-42`) indexées
  par `facing` ; `collision_shapes` `{"default": []}` ;
- blockstate copié ; **aucun modèle neuf** (le blockstate source pointe `block/banner`, comme la
  variante debout) ; **aucune texture** ;
- table de butin : **déjà présente** (`loot_table/blocks/colony_wall_banner.json`,
  `DefaultBlockLootTableProvider.java:64`). Attention : elle donne `minecolonies:colony_wall_banner`,
  un id qui n'aura d'item que si §6.3 est tranché ;
- **aucune clé de langue** — et c'est fidèle, la source n'en a pas.

Suspendu : le rendu du drapeau, et la pose par l'item.

### 6.5 Le chiffre

- **2 fichiers** : 1 déclaration, 1 blockstate.
- **110 lignes Java** propres (`BlockColonyFlagWallBanner`), plus les 368 déjà comptées au §5.5 ;
  **248 lignes déjà en Rust**, partagées.

---

## 7. `gate_iron`

### 7.1 Identité

- Id : `gate_iron` — `AbstractBlockGate.IRON_GATE` (`api/blocks/decorative/AbstractBlockGate.java:45`),
  enregistré par `registerBlock` (`:490-494`) depuis `new BlockGate(IRON_GATE, 10f, 6, 8)`
  (`ModBlocksInitializer.java:125`).
- Classe : `BlockGate extends AbstractBlockGate` (`core/blocks/decorative/BlockGate.java:8`), et
  `AbstractBlockGate extends DoorBlock implements LiquidBlockContainer` (`:40`) — **une porte**, pas un
  bloc.
- États : les cinq d'une `DoorBlock` — `FACING`, `OPEN`, `HALF`, `HINGE`, `POWERED` (hérités, `:40`).
- Matériau : `MapColor.WOOD`, `SoundType.WOOD`, `strength(10, 50)`, `noOcclusion()`, et
  `BlockSetType.SPRUCE` (`:73`).

### 7.2 Ce qui l'empêche d'être du contenu pur

Ce n'est pas une block entity : c'est **un bloc qui est plusieurs**.

1. **Pose qui remplit** : `setPlacedBy` remplit la hauteur puis la largeur jusqu'à `maxWidth`×`maxHeight`
   (6×8), en consommant la pile (`:223-307`).
2. **Casse qui emporte le mur** : `playerWillDestroy` appelle `removeGate` et **lâche un item par
   feuille** retirée (`:100-107`, `:117-146`).
3. **Clic qui bascule tout** : `use` → `toggleGate`, qui met l'état `OPEN` sur chaque feuille et
   `HINGE` sur la feuille du haut pour les pointes (`:92-97`, `:418-453`).
4. **Redstone** : `neighborChanged` ouvre/ferme sur `hasNeighborSignal` (`:459-466`).
5. **Dureté cumulée** : `getBlockHardness` somme les feuilles du mur (`:148-186`).
6. **Survie** : refuse d'être collée à une autre porte (`:199-220`).
7. **Pas de liquide** : `canPlaceLiquid`/`placeLiquid` renvoient toujours faux (`:507-517`).
8. **Rendu qui disparaît** : `RenderShape.INVISIBLE` quand `OPEN` (`:354-364`).

### 7.3 Ce que le moteur a déjà

| besoin | dans le moteur ? | où |
| --- | --- | --- |
| états de porte | **oui** | gabarit `minecraft:spruce_door` : `facing`, `open`, `half`, `hinge`, `powered`. **Ne pas prendre `iron_door`** : son `BlockSetType.IRON` a `canOpenByHand = false`, le clic droit ne l'ouvrirait pas, alors que le Java choisit `BlockSetType.SPRUCE` (`:73`) |
| clic qui bascule | **oui** | `block_use_without_item` (`hooks/block_use_without_item.rs`, server, `replace`, `scope = "block"`, `out = "answer"`) |
| redstone | **oui** | `neighbor_changed` (`hooks/neighbor_changed.rs:1-17`) + `has_neighbor_signal` |
| casse en largeur/hauteur | **oui** | `player_destroyed_block` (`hooks/player_destroyed_block.rs`, server, `listen`) puis écriture des blocs par `world_edit::WorldEditServerHost::edit_blocks` |
| nombre d'items lâchés | **oui** | `block_drops` (`hooks/block_drops.rs`) |
| dureté cumulée | **oui** | `player_break_speed` (`hooks/player_break_speed.rs`, both, `cancel`) |
| survie « pas collée » | **oui** | `can_survive` (`hooks/can_survive.rs`) |
| pose qui remplit | **partiel** | `on_block_placed_by` est `scope = "item"` (`hooks/on_block_placed_by.rs:28`) : un `BlockPart` ne l'entend pas (`src/blocks/MANQUANT.md` §1). Reste `block_changed` (`hooks/block_changed.rs:1-10`, server, `listen`, sans `scope` — donc un hook de `Mod`, qui voit **chaque** `setBlock`) et `state_for_placement` pour l'état initial |
| **rendu invisible quand `open`** | **non** | `properties.render_shape` est **une** valeur pour le bloc (`content.rs:121`, `Option<RenderShape>`), pas un `StateValues` : aucun état ne peut changer la forme de rendu. Le bloc ouvert gardera son modèle |

Côté port : `src/blocks/decoration.rs` porte la table (`:161-169`), les cinq états
(`DOOR_STATES` `:119-155`) et `gate_size` (`:272-278`). **Les règles 1 à 6 ne sont portées nulle part** :
`grep -rn "toggle\|remove_gate\|find_lower_left" src/` ne rend que des homonymes d'autres modules.

### 7.4 La tranche minimale

- déclaration `block/gate_iron.json` sur gabarit **`minecraft:spruce_door`** ; les cinq états viennent
  du gabarit, seul `default_state` est à écrire (`facing north`, `open false`, `half lower`,
  `hinge left`, `powered false`) ;
- `properties` : `hardness 10.0`, `explosion_resistance 50.0` (`strength(hardness, hardness * 5)`,
  `:73`), `sounds "minecraft:oak_planks"` (`SoundType.WOOD`), `map_color 13`, `occludes false` ;
  **pas de `push_reaction`** : ni `AbstractBlockGate.java:73` ni la `DoorBlock` de la vanille n'en
  posent, donc le défaut (celui du gabarit) est déjà le bon ;
- `shapes` : deux boîtes selon `facing` — `[[0.3,0,0, 0.7,1,1]]` pour est/ouest,
  `[[0,0,0.3, 1,1,0.7]]` pour nord/sud (`:63-64`) ; `collision_shapes` avec
  `properties: ["open","facing"]` (l'énumération ordonnée est acceptée, `content.rs:256-263`) : huit
  clés, `[]` quand `open=true` (`:337-345`) ;
- **`item: true`** — l'item `gate_iron` est un `BlockItem` dans le Java (`:502-505`,
  `ModItemsInitializer.java:299`) et le port n'a **pas** de fichier d'item pour lui ; `src/items/materials.rs:626-629`
  affirme même que sa déclaration d'item est `Err(NoTemplate)`, donc c'est bien le bloc qui porte
  l'item ;
- blockstate + les deux modèles (`gate_iron`, `gate_iron_spike`) copiés ; **aucune texture** (le modèle
  n'emprunte que `block/cauldron_side`) ; attention, `assets/minecolonies/models/block/` n'a
  aujourd'hui que trois sous-dossiers (`rack`, `barrel_block`, `crops`, `ls` → 83 entrées dont 80
  `.json`) : le chemin `gate/` est **neuf** ; définition d'item `items/gate_iron.json` pointant
  `minecolonies:block/gate/gate_iron_spike` (c'est le modèle d'item de la source,
  `models/item/gate_iron.json`) ;
- table de butin : **déjà présente** (`loot_table/blocks/gate_iron.json`) ;
- clés : `block.minecolonies.gate_iron` = `"Iron Gate"` (`manual_en_us.json:276`), plus
  `block.minecolonies.gate_iron.name` (`:275`) et le tooltip de pose
  `com.minecolonies.coremod.item.gate.place` (`:967`, constant `TranslationConstants.java:376`).

Suspendu : tout le comportement de mur (§7.2) et, pour le rendu, le `render_shape` par état qui
n'existe pas.

### 7.5 Le chiffre

- **5 fichiers** : 1 déclaration, 1 blockstate, 2 modèles de bloc, 1 définition d'item.
- **576 lignes Java** : 518 (`AbstractBlockGate`) + 14 (`BlockGate`) + 44 (`ItemGate`) ;
  **0 déjà en Rust** pour le comportement — seuls l'état et `gate_size` le sont.

---

## 8. `gate_wood`

### 8.1 Identité

- Id : `gate_wood` — `AbstractBlockGate.WOODEN_GATE` (`:46`), `new BlockGate(WOODEN_GATE, 7f, 6, 5)`
  (`ModBlocksInitializer.java:126`).
- Même classe, mêmes états, même `BlockSetType.SPRUCE` (`:73`). **Trois nombres diffèrent** :
  dureté 7, résistance 35 (`strength(7, 35)`), et **hauteur 5** au lieu de 8 (`:71-79`).

### 8.2 à 8.4

Identiques au §7.2, §7.3 et §7.4, aux trois nombres près : `hardness 7.0`,
`explosion_resistance 35.0`, et `gate_size` → (6, 5) (`src/blocks/decoration.rs:276-277`). Le modèle
de pointe **n'existe pas** pour le bois : le blockstate source utilise `gate_wood` pour `hinge=left`
**et** `hinge=right` (`blockstates/gate_wood.json`), donc un seul modèle de bloc.

Suspendu : les mêmes que §7.4.

### 8.5 Le chiffre

- **4 fichiers** : 1 déclaration, 1 blockstate, 1 modèle de bloc, 1 définition d'item.
- **576 lignes Java** (même chaîne que §7.5), **0 déjà en Rust** pour le comportement.
- Clés : `block.minecolonies.gate_wood` = `"Wooden Gate"` (`manual_en_us.json:278`), plus `.name`
  (`:277`) et le même tooltip.

---

## 9. `floodedfarmland`

### 9.1 Identité

- Id : `floodedfarmland` — `MinecoloniesFarmland.FLOODED_FARMLAND`
  (`core/blocks/MinecoloniesFarmland.java:52`), `new MinecoloniesFarmland(FLOODED_FARMLAND, true, 13.0)`
  (`ModBlocksInitializer.java:128`).
- Classe : `MinecoloniesFarmland extends AbstractBlockMinecolonies<…> implements SimpleWaterloggedBlock`
  (`:47`) — donc `Block`, pas `FarmlandBlock`.
- États : `MOISTURE` 0–7 (`:54`), `WATERLOGGED` (`:49`), `:220-223` ; **défaut `waterlogged = true`**
  (`:69`, argument `true` à `:128`).
- Matériau : `MapColor.DIRT`, `SoundType.GRAVEL`, `strength(0.6F)`, **`randomTicks()`** (`:66`),
  `isViewBlocking((s,g,p) -> true)` et `isSuffocating((s,g,p) -> true)` (`:66`).
- Forme : `Block.box(0, 0, 0, 16, 13.0, 16)` (`:71`) — **13/16 de haut**, alors que sa sœur
  `farmland` est à 15/16 (`:71`, `15.0` à `:127`).

### 9.2 Ce qui l'empêche d'être du contenu pur

1. **`randomTicks()` + `randomTick`** (`:66`, `:123-160`) : la règle complète — sécher ou s'humidifier
   selon la pluie et l'eau à 4 blocs (`isNearWater`, `:197-217`), redevenir de la terre si plus rien
   ne pousse (`shouldMaintainFarmland`, `:190-195`), **et faire pousser la culture au-dessus** avec une
   chance de 4 % (12 % sous la pluie) plus des particules de poudre d'os (`:148-159`).
2. **`canSurvive`** : pas de bloc plein au-dessus (`:92-101`).
3. **`getStateForPlacement`** : rend de la **terre** si le bloc ne peut pas survivre (`:104-107`).
4. **`updateShape`** : programme un tick quand elle ne survit plus, et un tick d'eau
   (`:77-89`).
5. **`fallOn`** : le piétinement passe par `ForgeHooks.onFarmlandTrample` (`:173-181`).
6. **`useShapeForLightOcclusion`** (`:110-113`) et l'eau `SimpleWaterloggedBlock` (`:232-235`).

### 9.3 Ce que le moteur a déjà

| besoin | dans le moteur ? | où |
| --- | --- | --- |
| `moisture` 0–7 **sans la déclarer** | **oui** | gabarit `minecraft:farmland` (`StateIn::Template`, `src/blocks/ressource.rs:39-45`) |
| **le random tick du farmland vanille** | **oui, d'office** | `hooks/can_be_hydrated.rs:1-16` décrit exactement le balayage 9×2×9 de `FarmlandBlock.randomTick` et le passage à `moisture 7` : le gabarit `farmland` l'apporte |
| qui hydrate ce bloc | **oui** | `can_be_hydrated` (`hooks/can_be_hydrated.rs`, server, `replace`, `out = "hydrates"`, `scope = "block"`) |
| la règle du random tick du mod (sécher, redevenir terre, pousser la culture) | **oui, à écrire** | `random_tick` (`hooks/random_tick.rs:1-20`, server, `cancel`, `out = "handled"`, `scope = "block"`) + `native_set_block_property` + `level_send_particles` (`host/levels.rs:1184`) |
| annoncer quels états tickent | **oui** | `properties.random_ticks` (`content.rs:118-119`, `RandomTicks` `:187-212`) — inutile ici, le gabarit farmland tique déjà |
| piétinement | **oui** | `farmland_trample` (`hooks/farmland_trample.rs:1-14`, `cancel`, `context = "loop"`) — il porte **après** le jet de chance vanille |
| changement d'humidité | **oui** | `moisture_change` (`hooks/moisture_change.rs:1-14`) |
| changer d'état d'humidité | **oui** | `tick_block` (`hooks/tick_block.rs:1-20`) |
| survie | **oui** | `can_survive` (`hooks/can_survive.rs`) |
| redevenir de la terre | **oui** | `base_block` (`content.rs:412`, `:495-496` : « the block farmland turns into ») — et le défaut du gabarit est déjà `minecraft:dirt` |
| **`isViewBlocking` / `isSuffocating` forcés à vrai** | **non** | aucune clé : `BlockProperties` s'arrête à `occludes` (`content.rs:103-132`) |
| **`useShapeForLightOcclusion`** | **non** | aucune clé, même liste |
| la pousse de la culture (`attemptGrow`) | **partiel** | `crop_grow_pre` (`hooks/crop_grow.rs:1-20`) est le random tick **de la culture**, pas l'appel du sol ; `MinecoloniesCropBlock.attemptGrow` (`:133-158`) lit en plus l'effet de recherche `GREEN_REVOLUTION` de la colonie, qui est une donnée du port (`crate::research`) |

Côté port : `src/blocks/ressource.rs:151-158` porte l'état (`MOISTURE` `:39-45`,
`FLOODED_WATERLOGGED` `:60-66`). **La règle de random tick n'est nulle part** :
`grep -rn "moisture" src/` ne rend que cette table d'états, la phrase qui la décrit
(`src/blocks/MANQUANT.md:70`), une liste de noms d'états dans un test (`src/blocks/mod.rs:1448`) et
huit lignes de blockstate de `farmland` (`src/client_model/blockstate.rs:1224-1231`) — aucune sécheresse,
aucune hydratation, aucune pousse.

### 9.4 La tranche minimale

- déclaration `block/floodedfarmland.json` sur gabarit **`minecraft:farmland`** (il apporte `moisture`
  0–7 **et** le random tick vanille) ;
- `state_properties` : `waterlogged` (booléen) — c'est le seul état que le gabarit n'a pas, et
  `StateIn::Declared` le dit déjà (`src/blocks/ressource.rs:60-66`) ;
  `default_state` `waterlogged: true` et `moisture: "0"` (`:67`, `:69`) ;
- `properties` : `hardness 0.6`, `explosion_resistance 0.6`, `requires_tool false`,
  `sounds "minecraft:gravel"` (= `SoundType.GRAVEL`), `map_color 10` (= `MapColor.DIRT`,
  `src/blocks/mod.rs:303`), et **pas de `occludes`** : le Java n'appelle pas `noOcclusion()`
  (`MinecoloniesFarmland.java:66`) — mais voir le manque 3, qui est justement que les deux
  propriétés de blocage du Java n'ont pas de clé ;
- **`shapes` et `collision_shapes` à `[[0,0,0, 1,0.8125,1]]`** — c'est le point à ne pas oublier :
  le gabarit `farmland` est à **15/16** (c'est pourquoi `farmland.json` n'en déclare pas), et cette
  terre-là est à **13/16** (`:71`, `13.0` à `ModBlocksInitializer.java:128`). Sans ces deux clés, le
  bloc est visuellement et physiquement 2 px trop haut ;
- blockstate copié (8 variantes `moisture=0..7`, `waterlogged` s'effondre comme dans la vanille) ;
  **1 modèle de bloc** copié — il est propre à ce bloc (cube de 13 px, parent `block/block`) ;
- **1 définition d'item** `items/floodedfarmland.json` → `minecolonies:block/floodedfarmland` : la
  source enregistre bien un `BlockItem` (`ModBlocksInitializer.java:236`) et son modèle d'item n'est
  qu'un `parent` du modèle de bloc (`models/item/floodedfarmland.json`) ;
- **aucune texture à copier** : le modèle cite `minecolonies:block/farmland_moist`, **déjà présent**
  et au même SHA que la source (§A.1) ;
- table de butin : **déjà présente** — et elle donne `minecraft:dirt`, pas le bloc
  (`DefaultBlockLootTableProvider.java:75`, recopié dans `loot_table/blocks/floodedfarmland.json`) :
  c'est fidèle, ne pas la « corriger » ;
- clé `block.minecolonies.floodedfarmland` = `"Flooded Soil"` (`manual_en_us.json:2784`).

Suspendu : la règle du random tick (sécher/redevenir terre/la pousse au-dessus), le piétinement, et
les trois clés de propriétés qui n'existent pas (`is_view_blocking`, `is_suffocating`,
`use_shape_for_light_occlusion`).

### 9.5 Le chiffre

- **4 fichiers** : 1 déclaration, 1 blockstate, 1 modèle de bloc, 1 définition d'item.
- **236 lignes Java** (`MinecoloniesFarmland`), **0 déjà en Rust** pour la règle (l'état l'est) ;
  le gabarit en fournit gratuitement environ 30 (la boucle d'humidité de `FarmlandBlock.randomTick`).

---

## 10. Ce qui manque vraiment à l'API (à déclarer, pas à forcer)

Cinq besoins n'ont **aucune** clé ni hook. Ils sont nommés ici pour être remontés, pas contournés.

| # | besoin | bloc(s) | où ça s'arrête |
| --- | --- | --- | --- |
| 1 | **`render_shape` par état** (le Java rend la porte invisible quand elle est ouverte) | `gate_iron`, `gate_wood` | `content.rs:121` : `Option<RenderShape>`, une valeur pour le bloc entier ; `getRenderShape(state)` est par état (`AbstractBlockGate.java:354-364`) |
| 2 | **un item qui pose deux blocs** (bannière debout / murale) | `colony_wall_banner` | `content.rs:673-674` (`Item.block` = un bloc) et `content.rs:1714-1716` (`wall_block` réservé aux panneaux) |
| 3 | **`isViewBlocking` / `isSuffocating`** forcés | `floodedfarmland` | `BlockProperties` (`content.rs:103-132`) n'a pas la clé ; `MinecoloniesFarmland.java:66` les force |
| 4 | **`useShapeForLightOcclusion`** | `floodedfarmland` | même liste ; `:110-113` |
| 5 | **`propagatesSkylightDown`** | `blockminecoloniesgrave` | même liste ; `BlockMinecoloniesGrave.java:78-82` |

Et deux manques qui ne sont pas du moteur mais **du port**, à ne pas confondre :

- **le tick n'est pas routé par entité** : le hook existe (`hooks/block_entity_tick.rs`) mais
  `src/lib.rs:6-7` n'en souscrit aucun, et le slot `src/loops/hut_tick.rs:15-24` ne transmet qu'un
  compteur (`src/tile_entities/MANQUANT.md` §1-2). C'est un câblage, pas une API.
- **les règles de porte ne sont pas écrites** : `toggleGate`, `removeGate`, `setPlacedBy`,
  `getBlockHardness` n'ont d'équivalent nulle part dans `src/` (§7.3).

---

## 11. Tableau récapitulatif

`déjà dans le moteur ?` porte sur le **besoin bloquant** de la ligne, pas sur la tranche de contenu.

| id | besoin bloquant | déjà dans le moteur ? | fichiers à écrire | ordre recommandé |
| --- | --- | --- | --- | --- |
| `floodedfarmland` | `randomTick` du sol + `canSurvive` + piétinement ; 3 propriétés non exprimables | **oui** — `random_tick`, `can_be_hydrated`, `farmland_trample`, `moisture_change`, `can_survive` ; **non** pour `is_view_blocking`, `is_suffocating`, `use_shape_for_light_occlusion` | **4** : déclaration, blockstate, modèle de bloc, définition d'item | **1** |
| `colony_wall_banner` | block entity `TileEntityColonyFlag` + rendu du drapeau ; aucun item ne la pose | **oui** — `block_entity`, `block_entity_submit`, `state_for_placement`, `can_survive` ; **non** pour la pose par item (manque 2) | **2** : déclaration, blockstate | **2** |
| `colony_banner` | même block entity + rendu ; item qui copie les motifs | **oui** — idem + `block_clone_item` ; **non** côté port : le blason n'est pas dans `crate::colony::Colony` | **2 + 1 ligne** : déclaration, blockstate, `"block"` dans l'item existant | **3** |
| `gate_wood` | pose qui remplit, casse qui emporte le mur, clic qui bascule, redstone | **partiel** — `block_use_without_item`, `neighbor_changed`, `player_destroyed_block`, `block_drops`, `player_break_speed`, `can_survive` ; **partiel** pour la pose (`on_block_placed_by` est `scope = "item"`, seule voie `block_changed`) ; **non** pour `render_shape` par état (manque 1) | **4** : déclaration, blockstate, modèle de bloc, définition d'item | **4** |
| `gate_iron` | idem, plus un modèle de pointe | **partiel** — mêmes hooks, mêmes manques | **5** : + le modèle `gate_iron_spike` | **5** |
| `blockminecoloniesnamedgrave` | block entity `content` + plaque dessinée | **oui** — `block_entity`, `native_draw_text` (`hooks/notes.rs:1758-1766`), `block_entity_update_tag`, `can_survive` | **5** : déclaration, blockstate, modèle de bloc, modèle d'item, définition d'item | **6** |
| `blockminecoloniesgrave` | block entity + tick de décomposition + menu + largage | **partiel** — tout est là sauf le **routage du tick** (`hooks/block_entity_tick.rs` existe, `src/lib.rs` ne le souscrit pas) ; **non** pour `propagatesSkylightDown` (manque 5) | **6** : déclaration, blockstate, 2 modèles de bloc, modèle d'item, définition d'item | **7** |
| `decorationcontroller` | block entity de schéma + fenêtre + forme qui lit le voisin | **oui** — `block_entity`, `render_shape` (une valeur suffit ici : `INVISIBLE`), `level_block_state`, `right_click_block` | **6** : déclaration, blockstate, modèle de bloc, modèle d'item, définition d'item, **1 PNG** | **8** |

### Pourquoi cet ordre

Du moins cher au plus cher, en comptant **les trois coûts ensemble** — fichiers, lignes Java, et
manques d'API :

1. `floodedfarmland` — 4 fichiers, **aucune texture à copier**, butin déjà là, gabarit déjà utilisé
   par `farmland.json`, et la partie mécanique est fournie par le gabarit. Ses trois manques
   (`is_view_blocking`…) ne changent ni la forme ni l'apparence.
2. `colony_wall_banner` — 2 fichiers, zéro modèle, zéro texture. Rangé avant sa sœur parce que **son
   butin et son blockstate existent déjà** et qu'elle n'a pas de collision d'item à trancher ; son
   manque (la pose par item) est un manque d'API isolé, qui ne bloque pas le fichier.
3. `colony_banner` — 2 fichiers aussi, mais il faut **toucher un fichier existant** pour la clé
   `block`, et trancher la collision d'id.
4. `gate_wood` — 4 fichiers, 1 modèle, aucune texture, mais toutes les règles du mur (§7.2) à écrire
   par-dessus cinq hooks.
5. `gate_iron` — comme le bois, plus un modèle de pointe.
6. `blockminecoloniesnamedgrave` — 5 fichiers, et **aucun tick à router** (pas de block entity qui
   tique, pas d'inventaire) : plus cher que les portes en fichiers, moins cher en comportement.
7. `blockminecoloniesgrave` — 6 fichiers et le routage du tick à faire, qui est le vrai coût.
8. `decorationcontroller` — 6 fichiers dont **un PNG à copier et vérifier**, une fenêtre, et une forme
   qui dépend du voisin : c'est le seul des 8 dont le contenu ne peut pas être complet sans code.

---

## Annexe A. Inventaire fichier par fichier, et empreintes

### A.1 Les textures

Deux des huit blocs ont une texture qui n'appartient pas à la vanille. Vérifié par `sha256sum` des
deux côtés.

| texture | source | SHA-256 | déjà dans le port ? |
| --- | --- | --- | --- |
| `minecolonies:block/farmland_moist` (`floodedfarmland`) | `assets/minecolonies/textures/block/farmland_moist.png` | `b6d7aee6ba497c36dfacbe1488d53256f032483045c90d968e059cbc7c8c1799` | **oui**, même SHA |
| `minecolonies:gui/builderhut/builder_paper_sketch_block` (`decorationcontroller`) | `assets/minecolonies/textures/gui/builderhut/builder_paper_sketch_block.png` | `867fb79a5c455d3fd6055d7b3e1ee59931fa65daadd47df25b762ec18f0a6127` | **non** — à copier |

Les six autres blocs n'ont **aucune** texture propre : leurs modèles n'empruntent que des textures
vanille.

| modèle | textures citées |
| --- | --- |
| `models/block/blockgrave.json` | `block/polished_andesite` |
| `models/block/blockgravedecayed.json` | `block/polished_andesite` |
| `models/block/blocknamedgrave.json` | `block/polished_andesite` |
| `models/block/decorationcontroller.json` | `block/stripped_oak_log`, `block/stripped_oak_log_top`, `minecolonies:gui/builderhut/builder_paper_sketch_block`, `block/coal_block`, `block/yellow_concrete`, `block/stripped_birch_log`, `block/stripped_birch_log_top` |
| `models/block/floodedfarmland.json` | `minecraft:block/dirt`, `minecolonies:block/farmland_moist` |
| `models/block/gate/gate_iron.json` | `block/cauldron_side` |
| `models/block/gate/gate_iron_spike.json` | `block/cauldron_side` |
| `models/block/gate/gate_wood.json` | `block/oak_log`, `block/oak_log_top`, `block/birch_planks` |
| `blockstates/colony_banner.json`, `colony_wall_banner.json` | `block/banner` (vanille) |

### A.2 Les fichiers, bloc par bloc

`décl.` = `data/minecolonies/horizon/block/<id>.json` · `bs` = `assets/minecolonies/blockstates/<id>.json` ·
`mb` = `assets/minecolonies/models/block/…` · `mi` = `assets/minecolonies/models/item/<id>.json` ·
`it` = `assets/minecolonies/items/<id>.json` · `loot` = `data/minecolonies/loot_table/blocks/<id>.json`

| id | décl. | bs | mb | mi | it | loot | texture | total à écrire |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `blockminecoloniesgrave` | à écrire | à copier | `blockgrave`, `blockgravedecayed` | à copier | à écrire | **aucune dans la source** | — | **6** |
| `blockminecoloniesnamedgrave` | à écrire | à copier | `blocknamedgrave` | à copier | à écrire | **aucune** (`noLootTable`) | — | **5** |
| `decorationcontroller` | à écrire | à copier | `decorationcontroller` | à copier | à écrire | **aucune** (creative only) | 1 PNG | **6** |
| `colony_banner` | à écrire | à copier | — (le blockstate pointe `block/banner`) | **présent** | **présent** | **présent** | — | **2 + 1 ligne** |
| `colony_wall_banner` | à écrire | à copier | — (idem) | — | — | **présent** | — | **2** |
| `gate_iron` | à écrire | à copier | `gate/gate_iron`, `gate/gate_iron_spike` | — (le modèle d'item de la source est le modèle de pointe) | à écrire | **présent** | — | **5** |
| `gate_wood` | à écrire | à copier | `gate/gate_wood` | — | à écrire | **présent** | — | **4** |
| `floodedfarmland` | à écrire | à copier | `floodedfarmland` | — (le modèle d'item de la source n'est qu'un parent) | à écrire | **présent** | **présente** | **4** |

**Total : 34 fichiers neufs + 1 ligne ajoutée à un fichier existant.**

### A.3 Les clés de langue à ajouter (6 sur 8)

Source unique : `src/main/resources/assets/minecolonies/lang/manual_en_us.json`.

| clé | valeur | ligne |
| --- | --- | --- |
| `block.minecolonies.blockminecoloniesgrave` | `Grave` | 816 |
| `block.minecolonies.blockminecoloniesnamedgrave` | `Named Grave` | 817 |
| `block.minecolonies.decorationcontroller` | `Decoration Controller` | 1220 |
| `block.minecolonies.gate_iron` | `Iron Gate` | 276 |
| `block.minecolonies.gate_wood` | `Wooden Gate` | 278 |
| `block.minecolonies.floodedfarmland` | `Flooded Soil` | 2784 |

Déjà présent : `block.minecolonies.colony_banner` (`assets/minecolonies/lang/en_us.json:94`).
Sans objet : `colony_wall_banner` (aucune clé dans la source, `BlockColonyFlagWallBanner.java:48`).

Facultatives mais fidèles : `block.minecolonies.gate_iron.name` (`:275`),
`block.minecolonies.gate_wood.name` (`:277`), et le tooltip de pose
`com.minecolonies.coremod.item.gate.place` (`:967`) — les deux premières sont les `.name` des portes,
la troisième est ce que `ItemGate.appendHoverText` affiche (`ItemGate.java:33-40`).

### A.4 Les tables de butin déjà en place, et les trois qui ne doivent pas exister

| id | table de butin | source Java |
| --- | --- | --- |
| `colony_banner` | **présente**, donne `minecolonies:colony_banner` | `DefaultBlockLootTableProvider.java:63` |
| `colony_wall_banner` | **présente**, donne `minecolonies:colony_wall_banner` | `:64` |
| `gate_iron` | **présente**, donne `minecolonies:gate_iron` | `:65` |
| `gate_wood` | **présente**, donne `minecolonies:gate_wood` | `:66` |
| `floodedfarmland` | **présente**, donne **`minecraft:dirt`** | `:75` |
| `blockminecoloniesgrave` | **aucune** — le générateur ne la crée pas ; le contenu tombe par `onRemove` | `:55-90`, `BlockMinecoloniesGrave.java:204-220` |
| `blockminecoloniesnamedgrave` | **aucune** — `noLootTable()` | `BlockMinecoloniesNamedGrave.java:51` |
| `decorationcontroller` | **aucune** — « intentionally no drops -- creative only » | `:88-89` |

## Annexe B. Deux pièges de valeur, à ne pas recopier de la table Rust

1. **`variant` de la tombe.** La table `src/blocks/decoration.rs:47-53` écrit
   `["default","decayed"]`, et son test le défend (`:423-427`). Le Java rend
   `GraveType.getSerializedName()` = le champ `name` = **`blockgravedefault`** / **`blockgravedecayed`**
   (`api/blocks/types/GraveType.java:9-10`, `:66-69`), et c'est ce que le blockstate source écrit. Le
   test est donc faux, et le JSON doit écrire les noms sérialisés.
2. **Le gabarit des portes.** La table `src/blocks/decoration.rs:125-153` marque les cinq états comme
   `StateIn::Template("minecraft:iron_door")`. Un `iron_door` a `BlockSetType.IRON`, donc
   `canOpenByHand = false` : le clic droit du Java (`AbstractBlockGate.java:92-97`) ne s'y produirait
   pas. Le Java construit ses deux portes avec `BlockSetType.SPRUCE` (`:73`) : le gabarit à écrire est
   **`minecraft:spruce_door`**.
