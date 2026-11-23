# Inventaire des ids Java absents du port

Mesure refaite le **2026-11-17 à 16:09 UTC**, uniquement sur ce dépôt et sur
`/workspace/minecolonies-src` (Java 1.20.1). Aucun autre rapport du dépôt n'a été recopié.

> **Le dossier a bougé pendant la mesure.** Le premier `ls` (16:05) donnait **77** blocs :
> `data/minecolonies/horizon/block/blockhutbarrackstower.json` n'existait pas encore. Il a été créé
> à **16:06** (`ls -l`) pendant que je comptais, par une autre session. Tous les chiffres ci-dessous
> sont figés sur l'état de **16:09** : 78 blocs, 69 items. Sur l'état de 16:05, il y avait 9 blocs
> manquants au lieu de 8 (le neuvième était `blockhutbarrackstower`, exactement celui qui était déjà
> connu comme manquant).

## Résultat en trois lignes

| | enregistrés côté Java | déclarés dans le port | **manquants** |
| --- | --- | --- | --- |
| Blocs | **86** | 78 | **8** |
| Items non-blocs | **145** | 68 | **77** |

Sur les 85 manquants, **38 sont portables en contenu pur** (13 armures, 4 maillages de tamis,
19 plats, 2 items nus) — **les 8 blocs manquants ne le sont aucunement** (block entity, `DoorBlock`
ou `randomTick`). Détail et preuves ci-dessous.

---

## 0. Méthode exacte (reproductible)

Répertoires : sources = `/workspace/minecolonies-src`, port = `/workspace/port-minecolonies`.

```sh
# 1) Noms enregistrés côté Java, côté blocs (listes autoritatives des clés de langue)
grep -o '"block\.minecolonies\.[a-z0-9_]*"' \
  src/main/resources/assets/minecolonies/lang/manual_en_us.json | sed 's/.*minecolonies\.//;s/"//' | sort -u
#   -> 86

# 2) Initialiseurs : une ligne = une entrée de registre
grep "\.registerBlock(registry)" src/main/java/com/minecolonies/apiimp/initializer/ModBlocksInitializer.java \
  | grep -vc "^[[:space:]]*//"          # -> 86 blocs effectivement enregistrés
grep "\.registerBlockItem(registry" src/main/java/com/minecolonies/apiimp/initializer/ModBlocksInitializer.java \
  | grep -vc "^[[:space:]]*//"          # -> 82 BlockItems
grep -c "registry\.register(new ResourceLocation(Constants\.MOD_ID" \
  src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java   # -> 148 items

# 3) Contenu du port (nom de fichier = id, aucun champ "id" dans les JSON)
ls data/minecolonies/horizon/block/*.json | wc -l   # -> 78
ls data/minecolonies/horizon/item/*.json  | wc -l   # -> 69
```

Le nom de registre n'est pas le nom du champ Java : il vient de `getHutName()` (littéral ou constante),
d'une constante `REGISTRY_NAME`/`BLOCK_NAME`, ou du constructeur (cultures, portes, terre arable). Les 86
noms ont été résolus un par un par classe ; **0 non résolu**. Recoupement : la liste résolue et les 86 clés
`block.minecolonies.*` ne diffèrent que par **deux** entrées (voir §4, points 2 et 3).

**La mise en garde de la mission sur le recouvrement des préfixes ne s'applique pas à cette source** :
`grep -c '"item\.minecolonies\.blockhut' …` → **0**. Dans ce snapshot 1.20.1, les BlockItems n'ont aucune
clé `item.*` (ils héritent de la clé du bloc). Les deux comptes sont donc disjoints : 86 blocs + 146 clés
`item.*`, sans double comptage à corriger.

---

## 1. Blocs

| catégorie | Java | port | **manquants** |
| --- | --- | --- | --- |
| Blocs enregistrés (total) | **86** | 78 | **8** |
| dont `getHuts()` (`ModBlocks.java:127-186`) | 54 | 54 | **0** |
| dont `getCrops()` (`ModBlocks.java:189-208`) | 15 | 15 | **0** |
| dont ids préfixés `blockhut*` | 52 | 52 | **0** |
| dont le reste (utilitaire/décoratif) | 17 | 9 | **8** |

Deux précisions sur les sous-totaux, parce qu'ils ne se déduisent pas naïvement :

- `getHuts()` fait **54** entrées mais **4 ne sont pas des huttes** : `blockpostbox`, `blockstash`,
  `simplequarry`, `mediumquarry` (`ModBlocks.java:175-176`, `182-183`).
- Les ids `blockhut*` sont **52**, soit 50 classes `BlockHut*` + `blockhutfield` (classe `BlockScarecrow`,
  `AbstractBlockMinecoloniesDefault.java:44`) + `blockhutplantationfield` (`BlockPlantationField`,
  `BLOCK_NAME`). Ces deux derniers sont enregistrés **hors** de `getHuts()` : compter les huttes par le
  préfixe `blockhut` donne 52, pas 54, et les deux ensembles ne se recouvrent pas.

### Les 8 blocs manquants

| id | classe Java (enregistrement) | portable en contenu pur ? |
| --- | --- | --- |
| `blockminecoloniesgrave` | `BlockMinecoloniesGrave` — `ModBlocksInitializer.java:115` | **non** — `newBlockEntity` (`BlockMinecoloniesGrave.java:198`) : block entity |
| `blockminecoloniesnamedgrave` | `BlockMinecoloniesNamedGrave` — `ModBlocksInitializer.java:116` | **non** — `newBlockEntity` (`BlockMinecoloniesNamedGrave.java:82`) : block entity |
| `decorationcontroller` | `BlockDecorationController` — `ModBlocksInitializer.java:120` | **non** — `implements … EntityBlock` + `newBlockEntity` (`BlockDecorationController.java:51`, `:211`) |
| `colony_banner` | `BlockColonyFlagBanner` — `ModBlocksInitializer.java:123` | **non** — `AbstractColonyFlagBanner.newBlockEntity` (`AbstractColonyFlagBanner.java:48`) |
| `colony_wall_banner` | `BlockColonyFlagWallBanner` — `ModBlocksInitializer.java:124` | **non** — idem, même classe abstraite |
| `gate_iron` | `BlockGate` — `ModBlocksInitializer.java:125` | **non** — `AbstractBlockGate extends DoorBlock implements LiquidBlockContainer` (`AbstractBlockGate.java:40`) : ouverture, destruction en largeur/hauteur, `removeGate`, `toggleGate` |
| `gate_wood` | `BlockGate` — `ModBlocksInitializer.java:126` | **non** — idem |
| `floodedfarmland` | `MinecoloniesFarmland` — `ModBlocksInitializer.java:128` | **non** — `randomTicks()` + `randomTick(…)` (`MinecoloniesFarmland.java:66`, `:123`) |

**Aucun bloc manquant n'est portable en contenu pur : 0 sur 8.**

---

## 2. Items

Comptes :

| catégorie | Java | port | **manquants** |
| --- | --- | --- | --- |
| Items non-blocs (total) | **145** | 68 | **77** |
| dont oeufs d'apparition (`ForgeSpawnEggItem`) | 18 | 0 | **18** |
| dont armures (`ItemPirateGear`, `ItemPlateArmor`, `ItemSantaHead`) | 13 | 0 | **13** |
| dont outils (`ItemAssistantHammer`, `ItemSifterMesh`) | 7 | 1 | **6** |
| dont nourritures (`ItemFood`, `ItemBowlFood`, `Item*Bread`) | 64 | 41 | **23** |
| dont matières / items nus (classe `Item`) | 7 | 7 | **0** |
| dont le reste (sceptres, parchemins, armes, etc.) | 36 | 19 | **17** |

Le total Java des items est **148** entrées de registre. **3 ne sont pas des items « non-blocs »** parce
qu'elles doublent un id de bloc déjà compté au §1 : `colony_banner` (`ItemColonyFlagBanner`,
`ModItemsInitializer.java:301`), `gate_iron` et `gate_wood` (`ItemGate`, `:299-300`). D'où
148 − 3 = **145 items non-blocs**. Le port déclare 69 fichiers dans `item/`, dont `colony_banner` qui est
un id de bloc : 69 − 1 = **68 items non-blocs déclarés**.

### 2.1 Armures (13 manquantes, 0 déclarée)

| id | classe Java | portable ? |
| --- | --- | --- |
| `pirate_hat` | `ItemPirateGear` — `ModItemsInitializer.java:282` | **oui** |
| `pirate_top` | `ItemPirateGear` — `:283` | **oui** |
| `pirate_leggins` | `ItemPirateGear` — `:284` | **oui** |
| `pirate_boots` | `ItemPirateGear` — `:285` | **oui** |
| `pirate_cap` | `ItemPirateGear` — `:287` | **oui** |
| `pirate_chest` | `ItemPirateGear` — `:288` | **oui** |
| `pirate_legs` | `ItemPirateGear` — `:289` | **oui** |
| `pirate_shoes` | `ItemPirateGear` — `:290` | **oui** |
| `plate_armor_helmet` | `ItemPlateArmor` — `:292` | **oui** |
| `plate_armor_chest` | `ItemPlateArmor` — `:293` | **oui** |
| `plate_armor_legs` | `ItemPlateArmor` — `:294` | **oui** |
| `plate_armor_boots` | `ItemPlateArmor` — `:295` | **oui** |
| `santa_hat` | `ItemSantaHead` — `:298` | **oui** |

Preuve du « oui » : `ItemPirateGear` et `ItemPlateArmor` sont des sous-classes **nues** d'`ArmorItem`
(`ItemPirateGear.java:11`, `ItemPlateArmor.java:33`, `ItemSantaHead.java:16`), **0 `@Override`**, tout le
contenu est le `ArmorMaterial` passé au constructeur (protection par pièce, durabilité, son). Le port sait
déjà écrire ça en JSON : `item/build_goggles.json` déclare un casque complet (`equippable`,
`attribute_modifiers`, `max_damage`, `repairable`). Les matériaux `minecolonies:pirate` et
`minecolonies:pirate2` (`ItemPirateGear.java:16` et `:23`) donnent les 8 valeurs de protection
(2/5/6/2 puis 3/6/8/3, durabilité 33 et 15, `ArmorItem.Type` choisie par pièce).

### 2.2 Outils (6 manquants, 1 déclaré)

| id | classe Java | portable ? |
| --- | --- | --- |
| `sifter_mesh_string` | `ItemSifterMesh` — `ModItemsInitializer.java:304` | **oui** |
| `sifter_mesh_flint` | `ItemSifterMesh` — `:305` | **oui** |
| `sifter_mesh_iron` | `ItemSifterMesh` — `:306` | **oui** |
| `sifter_mesh_diamond` | `ItemSifterMesh` — `:307` | **oui** |
| `assistanthammer_iron` | `ItemAssistantHammer` — `:251` | **non** — 3 `@Override` (`ItemAssistantHammer.java:194`, `:207`, `:423`) : réparation de bâtiment |
| `assistanthammer_diamond` | `ItemAssistantHammer` — `:252` | **non** — idem |

« oui » pour les maillages : `ItemSifterMesh` est une sous-classe nue d'`Item` (`ItemSifterMesh.java:15`),
0 `@Override` ; tout le contenu est la durabilité passée en propriétés (500/1000/1500/2000,
`ModItemsInitializer.java:131-134`) + `setNoRepair()`. Le port a déjà ce motif avec
`assistanthammer_gold` (même classe, durabilité 200) et `build_goggles` (`max_damage`).

### 2.3 Oeufs d'apparition (18 manquants)

| id | classe Java | portable ? |
| --- | --- | --- |
| `barbarianegg` | `ForgeSpawnEggItem` — `ModItemsInitializer.java:386` | **non** |
| `barbarcheregg` | `ForgeSpawnEggItem` — `:390` | **non** |
| `barbchiefegg` | `ForgeSpawnEggItem` — `:394` | **non** |
| `pirateegg` | `ForgeSpawnEggItem` — `:399` | **non** |
| `piratearcheregg` | `ForgeSpawnEggItem` — `:403` | **non** |
| `piratecaptainegg` | `ForgeSpawnEggItem` — `:407` | **non** |
| `mummyegg` | `ForgeSpawnEggItem` — `:412` | **non** |
| `mummyarcheregg` | `ForgeSpawnEggItem` — `:416` | **non** |
| `pharaoegg` | `ForgeSpawnEggItem` — `:420` | **non** |
| `shieldmaidenegg` | `ForgeSpawnEggItem` — `:425` | **non** |
| `norsemenarcheregg` | `ForgeSpawnEggItem` — `:429` | **non** |
| `norsemenchiefegg` | `ForgeSpawnEggItem` — `:433` | **non** |
| `amazonegg` | `ForgeSpawnEggItem` — `:438` | **non** |
| `amazonspearmanegg` | `ForgeSpawnEggItem` — `:442` | **non** |
| `amazonchiefegg` | `ForgeSpawnEggItem` — `:446` | **non** |
| `drownedpirateegg` | `ForgeSpawnEggItem` — `:451` | **non** |
| `drownedpiratearcheregg` | `ForgeSpawnEggItem` — `:455` | **non** |
| `drownedpiratecaptainegg` | `ForgeSpawnEggItem` — `:459` | **non** |

Preuve du « non » : un oeuf ne fait qu'une chose — invoquer une entité (`ForgeSpawnEggItem` porte la
`Supplier<EntityType>`, `ModEntities.CAMP_*`). Le port n'a **qu'un** type d'entité,
`data/minecolonies/horizon/entity_type/citizen.json` : aucun camp de raiders n'existe, l'oeuf n'aurait
rien à invoquer. Les 13 `ModEntities.CAMP_*` sont à porter **avant** les oeufs.

### 2.4 Nourritures (23 manquantes, 41 déclarées)

Portables (classe générique, données pures) :

| id | classe Java | portable ? |
| --- | --- | --- |
| `borscht` | `ItemFood` — `ModItemsInitializer.java:362` | **oui** |
| `eggplant_dolma` | `ItemFood` — `:317` | **oui** |
| `fish_dinner` | `ItemFood` — `:363` | **oui** |
| `flatbread` | `ItemFood` — `:319` | **oui** |
| `hand_pie` | `ItemFood` — `:320` | **oui** |
| `lamb_stew` | `ItemBowlFood` — `:321` | **oui** |
| `lembas_scone` | `ItemFood` — `:322` | **oui** |
| `mintchoco_cheesecake` | `ItemFood` — `:378` | **oui** |
| `mushroom_pizza` | `ItemFood` — `:376` | **oui** |
| `pita_hummus` | `ItemFood` — `:330` | **oui** |
| `ramen` | `ItemFood` — `:365` | **oui** |
| `schnitzel` | `ItemFood` — `:367` | **oui** |
| `spicy_eggplant` | `ItemFood` — `:379` | **oui** |
| `steak_dinner` | `ItemFood` — `:368` | **oui** |
| `stew_trencher` | `ItemFood` — `:334` | **oui** |
| `stuffed_pepper` | `ItemFood` — `:335` | **oui** |
| `stuffed_pita` | `ItemFood` — `:336` | **oui** |
| `sushi_roll` | `ItemFood` — `:337` | **oui** |
| `tacos` | `ItemFood` — `:369` | **oui** |

Non portables :

| id | classe Java | portable ? |
| --- | --- | --- |
| `milky_bread` | `ItemMilkyBread` — `ModItemsInitializer.java:275` | **non** — `finishUsingItem` surchargé (`ItemMilkyBread.java:48`) |
| `sugary_bread` | `ItemSugaryBread` — `:276` | **non** — `finishUsingItem` (`ItemSugaryBread.java:50`) |
| `golden_bread` | `ItemGoldenBread` — `:277` | **non** — `finishUsingItem` (`ItemGoldenBread.java:49`) |
| `chorus_bread` | `ItemChorusBread` — `:278` | **non** — `finishUsingItem` (`ItemChorusBread.java:51`) |

Preuve du « oui » pour `ItemFood`/`ItemBowlFood` : le port déclare déjà 41 items de ces deux classes en
JSON pur — par exemple `item/tofu.json` (`ItemFood` → `minecraft:food` nutrition/saturation) et
`item/cooked_rice.json` (`ItemBowlFood` → même chose **plus** `minecraft:use_remainder: minecraft:bowl`,
qui reproduit exactement ce que `ItemBowlFood.finishUsingItem` fait en Java, `ItemBowlFood.java:43`). Les
quatre pains sont écartés parce que leur `finishUsingItem` applique un effet (nourriture/soin selon la
classe) que le composant `minecraft:food` seul ne décrit pas.

### 2.5 Autres items à comportement (17 manquants)

| id | classe Java | portable ? |
| --- | --- | --- |
| `mistletoe` | `ItemMistletoe` — `ModItemsInitializer.java:265` | **oui** — sous-classe nue (`ItemMistletoe.java:8`), 0 `@Override`, seul contenu : `stacksTo` |
| `magicpotion` | `ItemMagicPotion` — `:309` | **oui** — sous-classe nue (`ItemMagicPotion.java:6`), 0 `@Override`, seul contenu : `stacksTo(16)` |
| `adventure_token` | `ItemAdventureToken` — `:280` | **non** — 2 `@Override` (`ItemAdventureToken.java:31`, `:43`) |
| `ancienttome` | `ItemAncientTome` — `:255` | **non** — 1 `@Override` (`ItemAncientTome.java:28`) |
| `chiefsword` | `ItemChiefSword` — `:256` | **non** — `extends SwordItem`, 2 `@Override` |
| `firearrow` | `ItemFireArrow` — `:263` | **non** — `extends ArrowItem`, 3 `@Override` |
| `pharaoscepter` | `ItemPharaoScepter` — `:262` | **non** — `extends BowItem`, 5 `@Override` |
| `scan_analyzer` | `ItemScanAnalyzer` — `:247` | **non** — `AbstractItemWithPosSelector`, 5 `@Override` |
| `scepterpermission` | `ItemScepterPermission` — `:248` | **non** — 4 `@Override` |
| `scepterguard` | `ItemScepterGuard` — `:249` | **non** — 1 `@Override` |
| `scepterlumberjack` | `ItemScepterLumberjack` — `:261` | **non** — 3 `@Override` |
| `scepterbeekeeper` | `ItemScepterBeekeeper` — `:264` | **non** — 2 `@Override` |
| `scroll_tp` | `ItemScrollColonyTP` — `:97` | **non** — `AbstractItemScroll`, 4 `@Override` |
| `scroll_area_tp` | `ItemScrollColonyAreaTP` — `:100` | **non** — 5 `@Override` |
| `scroll_buff` | `ItemScrollBuff` — `:103` | **non** — 3 `@Override` |
| `scroll_guard_help` | `ItemScrollGuardHelp` — `:106` | **non** — 5 `@Override` |
| `scroll_highlight` | `ItemScrollHighlight` — `:109` | **non** — 4 `@Override` |

Les compteurs `@Override` viennent de
`grep -c '@Override' src/main/java/com/minecolonies/core/items/<Classe>.java`.

### 2.6 Récapitulatif portable / non portable (les 85 manquants)

| | portable en contenu pur | non portable | total |
| --- | --- | --- | --- |
| Blocs | 0 | 8 | 8 |
| Items | **38** | 39 | 77 |
| **Total** | **38** | **47** | **85** |

Les 38 items portables : 13 armures + 4 maillages de tamis + 19 plats + `mistletoe` + `magicpotion`.

---

## 3. Ce que ce compte ne dit pas

### 3.1 Les ids servis par un template vanilla

**Aucun id du port n'est servi sans fichier à son nom** : dans le format Horizon, c'est le JSON qui déclare
l'id (le nom du fichier *est* l'id, il n'y a pas de champ `id`). Le template ne remplace donc pas le
fichier, il remplace le **comportement**. Ce que le compte ne dit pas, c'est que les **78** fichiers sont
tous bâtis sur un **passe-plat vanilla pur**, et que l'objet déclaré n'a alors pas les propriétés de la
classe Java correspondante :

| template | nombre | ids concernés |
| --- | --- | --- |
| `minecraft:crafting_table` | 28 | `blockhut*` (24), `blockminecoloniesrack`, `blockpostbox`, `blockstash`, `mediumquarry` |
| `minecraft:oak_planks` | 31 | `barrel_block`, `blockconstructiontape`, `colonysign` + 28 `blockhut*` |
| `minecraft:short_grass` / `minecraft:wheat` | 5 / 10 | les 15 cultures |
| `minecraft:dirt` | 1 | `composted_dirt` |
| `minecraft:farmland` | 1 | **`farmland`** |
| `minecraft:stone` | 1 | `blockwaypoint` |
| `minecraft:white_glazed_terracotta` | 1 | `simplequarry` |

Deux conséquences concrètes, à ne pas perdre de vue :

- `farmland` est déclaré sur `minecraft:farmland` : c'est de la terre arable **vanille**, pas la
  `MinecoloniesFarmland` (qui hydrate, se dégrade, gère `SimpleWaterloggedBlock`). Le fichier existe,
  l'objet Java n'est pas porté. `floodedfarmland` est la seconde instance de la même classe
  (`ModBlocksInitializer.java:127-128`) et manque complètement : comme `farmland`, elle ne peut pas
  s'écrire en pur contenu (`randomTick`).
- Les **52** `blockhut*` (24 sur `crafting_table`, 28 sur `oak_planks`) déclarent l'id et une forme, pas
  la hutte (`AbstractBlockHut` : block entity de colonie, `getBuildingEntry()`, `IBuilderUndestroyable`).
  « Déclaré » au sens de ce rapport = un fichier JSON existe, pas « le bloc se comporte comme en 1.20.1 ».

### 3.2 Les ids du Java qui n'ont aucun sens hors de 1.20.1

- **`largequarry`** — clé de langue `block.minecolonies.largequarry` (`manual_en_us.json:2385`) et
  `ModBuildings.LARGE_QUARRY_ID` (`ModBuildings.java:60`), mais l'enregistrement est **commenté** :
  `ModBlocksInitializer.java:151` et `ModBlocks.java:71`. La clé existe, le bloc n'existe pas. Il ne doit
  **pas** figurer dans les manquants (il n'y a rien à porter), et il est absent du port — c'est correct.
- **`mercegg`** — clé `item.minecolonies.mercegg` (`manual_en_us.json:1158`), **aucun**
  `registry.register` correspondant dans `ModItemsInitializer.java`. Clé orpheline d'une fonctionnalité
  retirée : ne pas la compter. C'est ce qui explique l'écart 148 enregistrés / 146 clés.
- **`colony_wall_banner`** — enregistré (`ModBlocksInitializer.java:124`,
  `REGISTRY_NAME_WALL = "colony_wall_banner"`, `AbstractColonyFlagBanner.java:33`) mais **sans clé de
  langue** : le nom affiché en jeu vient d'ailleurs. Il est donc compté ici comme manquant alors qu'il
  n'apparaît dans aucune liste de clés.
- **Les portes et la bannière** sont enregistrées **deux fois** en Java, une fois au registre des blocs et
  une fois à celui des items, sous le **même** nom (`gate_iron`, `gate_wood`, `colony_banner`). En 1.20.1
  c'est un artefact Forge : `registerBlockItem` n'est pas appelé pour elles
  (`ModBlocksInitializer.java:125-126`, `123-124`), chacune reçoit un `Item` maison (`ItemGate`,
  `ItemColonyFlagBanner`). Dans un format où l'id est unique, ce doublon disparaît — c'est pourquoi
  `colony_banner` compte comme bloc manquant **et** comme item présent à la fois.
- Les **82 `BlockItem`** sont enregistrés ailleurs, dans `ModBlocksInitializer.registerBlockItem`
  (`ModBlocksInitializer.java:170-258`, méthode `registerBlockItem`, 82 lignes actives), et **ne sont pas**
  dans les 148 lignes de `ModItemsInitializer`. Le registre des items de Java fait donc 82 + 148 = **230 entrées** pour
  **145 objets distincts non-blocs** : « 148 items » n'est pas un nombre d'objets à porter, et il ne
  double pas non plus les 86 blocs.

---

## 4. Points incertains (assumés, pas masqués)

1. **`blockhutbarrackstower`** : présent à 16:09 mais créé à 16:06 par une autre session, donc non vérifié
   par moi. S'il est incomplet, il repasse dans les manquants. **incertain** sur sa validité, pas sur son
   existence.
2. **Le couple `colony_banner` / `colony_wall_banner`** : un seul fichier existe dans le port
   (`item/colony_banner.json`), aucun dans `block/`. Le comptage « 8 blocs manquants, 1 item de bloc
   présent » est exact, mais il double un même objet. **incertain** sur l'intention (bannière portée comme
   item, ou bloc oublié).
3. **`ItemFood` / `ItemBowlFood` classés « portables »** : c'est un choix explicite, appuyé sur les 41
   fichiers du port déjà écrits ainsi, pas une déduction de `@Override` (ces deux classes en ont 4 :
   tooltip, `getTooltipImage`, `getUseDuration`, `getTier`). Si la règle voulue est « 0 `@Override`
   strictement », ces 19 plats deviennent non portables et le total portable tombe à 19. La ligne est
   tracée ici pour que le chiffre soit discutable.
4. **Les 2 blocs portés qui ne sont ni dans `getHuts()` ni cultures** (`blockhutfield`,
   `blockhutplantationfield`) : ils sont comptés dans le sous-total `blockhut*` (52) et hors de
   `getHuts()` (54). Les deux lignes du tableau §1 sont justes, mais elles ne s'additionnent pas — c'est
   signalé sous le tableau.

---

## 5. Premier lot de 10 recommandé

Critère : contenu pur, **forme JSON déjà prouvée dans le port**, et **aucune dépendance** à un type
d'entité ou à un bloc qui manque. Les 10 sont les premiers des 19 plats `ItemFood`/`ItemBowlFood` :

| # | id | pourquoi lui |
| --- | --- | --- |
| 1 | `borscht` | `ItemFood` — `item/tofu.json` est le gabarit exact |
| 2 | `eggplant_dolma` | idem |
| 3 | `fish_dinner` | idem |
| 4 | `flatbread` | idem |
| 5 | `hand_pie` | idem |
| 6 | `lamb_stew` | `ItemBowlFood` — `item/cooked_rice.json` donne le `use_remainder` bol |
| 7 | `lembas_scone` | `ItemFood` |
| 8 | `mintchoco_cheesecake` | `ItemFood` |
| 9 | `mushroom_pizza` | `ItemFood` |
| 10 | `pita_hummus` | `ItemFood` |

Pourquoi ce lot plutôt qu'un autre : la nourriture est la seule catégorie où le port a déjà **41**
fichiers du même type, donc le risque de se tromper de forme est nul (contrôle par `diff` de structure
avec `tofu.json`), et c'est ce que la colonie produit réellement (taverne, cuisine, fermier) — pas un
objet de butin dont le générateur (camps de raiders) n'existe pas dans le port. Après ce lot il ne reste
que 9 plats sur 19.

Lot 2 envisageable, dans le même esprit : `sifter_mesh_string/flint/iron/diamond` (4, gabarit
`assistanthammer_gold` + `max_damage`) puis les 13 armures (gabarit `build_goggles.json`, une famille
`ArmorMaterial` par lot de 8 et de 4). Après ces deux lots il reste 11 portables : les 9 plats restants,
`mistletoe` et `magicpotion`.

