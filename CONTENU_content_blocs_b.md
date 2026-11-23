# Lot `content_blocs_b` — 28 blocs de contenu MineColonies

Agent de contenu, 17/11/2026. Aucune compilation, aucun `cargo`, aucune écriture hors de
`data/minecolonies/horizon/`, `data/minecolonies/loot_table/blocks/` et `assets/minecolonies/`.
`data/minecolonies/horizon/creative_tab/` et `assets/minecolonies/lang/` n'ont pas été touchés.

## 1. Résultat en une ligne

**28 noms traités sur 28. 28 complets** au sens « déclaration de bloc + table de butin + blockstate +
modèle + texture(s) + définition d'item, tous résolus ». Ce qui reste ouvert n'est pas un fichier
manquant, c'est du comportement non exprimable en contenu (voir §6) : résistance aux explosions
infinie, transformations d'item réglées à la main, matériaux Domum de l'étagère, et rotation à la
pose des blocs orientés.

## 2. Socle commun des 28 blocs (les valeurs partagées, avec leur source)

Les 22 huttes (`blockhut*` sauf `blockhutplantationfield`) et `mediumquarry` descendent de
`AbstractBlockHut` → `AbstractColonyBlock`. Toutes leurs propriétés viennent de là, pas de la classe
de chaque hutte :

| valeur écrite | source Java |
|---|---|
| `hardness: 10.0` | `api/blocks/AbstractColonyBlock.java:70` (`HARDNESS = 10F`) |
| résistance aux explosions | `api/blocks/AbstractColonyBlock.java:75` (`RESISTANCE = Float.POSITIVE_INFINITY`) — **non écrite**, voir §6.1 |
| `sounds: "minecraft:oak_planks"` (= `SoundType.WOOD`) | `api/blocks/AbstractColonyBlock.java:99` |
| `map_color: 13` (= `MapColor.WOOD`, id 13) | `api/blocks/AbstractColonyBlock.java:99` |
| `occludes: false` (`noOcclusion()`) | `api/blocks/AbstractColonyBlock.java:99` et `:126` (le constructeur à `Properties` ajoute aussi `.noOcclusion()`) |
| `requires_tool: false` | `Properties.strength()` sans `requiresCorrectToolForDrops`, `AbstractColonyBlock.java:99` |
| `state_properties.facing` = nord/sud/est/ouest | `api/blocks/AbstractColonyBlock.java:65` (`FACING = HorizontalDirectionalBlock.FACING`) et `:281` |
| `default_state.facing = "north"` | `api/blocks/AbstractColonyBlock.java:100` (`registerDefaultState(… FACING, Direction.NORTH)`) |
| `shapes.default = [[0.1,0.1,0.1, 0.9,0.9,0.9]]` | `api/blocks/AbstractColonyBlock.java:80` (`SHAPE = Shapes.box(0.1,0.1,0.1,0.9,0.9,0.9)`) et `:167-170` (`getShape`) |

`template` vaut `minecraft:crafting_table` pour tous : c'est le choix déjà fait par le port pour
`blockhutbuilder` (`data/minecolonies/horizon/block/blockhutbuilder.json`), il apporte un bloc plein
sans propriété d'état, ce qui laisse `facing` entièrement déclarée par nous (les 4 variantes du
blockstate source, ni plus ni moins).

Légende des fichiers : `decl` = `data/minecolonies/horizon/block/<nom>.json`,
`bs` = `assets/minecolonies/blockstates/<nom>.json`,
`mb` = `assets/minecolonies/models/block/<nom>.json`,
`it` = `assets/minecolonies/items/<nom>.json`,
`loot` = `data/minecolonies/loot_table/blocks/<nom>.json` (**déjà présent**, converti de la forme
datagen 1.20.1 à la forme 26.3, voir §6.6).

## 3. Tableau principal

| nom | fichiers écrits | source (fichier.java:ligne ou chemin JSON) | ce qui n'a pas pu être établi |
|---|---|---|---|
| `blockhutkitchen` | decl, bs, mb, it, loot | `core/blocks/huts/BlockHutKitchen.java:23` (id) ; socle §2 ; `assets/minecolonies/blockstates/blockhutkitchen.json`, `models/block/blockhutkitchen.json`, `models/item/blockhutkitchen.json` | résistance ∞ (§6.1) ; transforms d'item (§6.5) |
| `blockhutlibrary` | decl, bs, mb, it, loot | `core/blocks/huts/BlockHutLibrary.java:17` ; socle §2 ; blockstate + modèle + modèle d'item source | idem |
| `blockhutlumberjack` | decl, bs, mb, it, loot | `core/blocks/huts/BlockHutLumberjack.java:23` ; socle §2 ; modèle source en `forge:composite` → `neoforge:composite` (§6.2) | idem |
| `blockhutmechanic` | decl, bs, mb, it, loot | `core/blocks/huts/BlockHutMechanic.java:17` ; socle §2 ; modèle source (480 éléments, parent `minecraft:block/cross`) | idem |
| `blockhutminer` | decl, bs, mb, it, loot | `core/blocks/huts/BlockHutMiner.java:24` ; socle §2 ; `forge:composite` → `neoforge:composite` | idem |
| `blockhutmysticalsite` | decl, bs, mb, it, loot | `core/blocks/huts/BlockHutMysticalSite.java:20` ; socle §2 ; modèle source (22 éléments) | idem |
| `blockhutnetherworker` | decl, bs, mb, it, loot | `core/blocks/huts/BlockHutNetherWorker.java:18` ; socle §2 ; `forge:composite` → `neoforge:composite` | idem |
| `blockhutplantation` | decl, bs, mb, it, loot | `core/blocks/huts/BlockHutPlantation.java:18` ; socle §2 ; modèle source (parent `minecraft:block/cross`) | idem |
| `blockhutplantationfield` | decl, bs, mb, it, loot | `core/blocks/BlockPlantationField.java:56` (5F), `:63` (résistance 1F), `:51` (`MIRROR`), `:78` (défaut `facing=north`, `mirror=false`), `:141-157` (forme en L, 0.625 de haut, une demi-emprise selon l'orientation), `:59` (id) ; `api/blocks/AbstractBlockMinecoloniesHorizontal.java:12-15` (aucun `noOcclusion()` : ce bloc **occulte**, contrairement aux huttes) | transforms d'item |
| `blockhutrabbithutch` | decl, bs, mb, it, loot | `core/blocks/huts/BlockHutRabbitHutch.java:17` ; socle §2 ; `forge:composite` → `neoforge:composite` | résistance ∞ ; transforms |
| `blockhutsawmill` | decl, bs, mb, it, loot | `core/blocks/huts/BlockHutSawmill.java:17` ; socle §2 ; modèle source (41 éléments) | idem |
| `blockhutschool` | decl, bs, mb, it, loot | `core/blocks/huts/BlockHutSchool.java:23` ; socle §2 ; `forge:composite` → `neoforge:composite` | idem |
| `blockhutshepherd` | decl, bs, mb, it, loot | `core/blocks/huts/BlockHutShepherd.java:23` ; socle §2 ; `forge:composite` → `neoforge:composite` | idem |
| `blockhutsifter` | decl, bs, mb, it, loot | `core/blocks/huts/BlockHutSifter.java:17` ; socle §2 ; modèle source (48 éléments) | idem |
| `blockhutsmeltery` | decl, bs, mb, it, loot | `core/blocks/huts/BlockHutSmeltery.java:23` ; socle §2 ; modèle source (48 éléments) | idem |
| `blockhutstable` | decl, bs, mb, it, loot | `core/blocks/huts/BlockHutStable.java:26` (`BLOCK_HUT_STABLE`) ; socle §2 ; modèle source (16 éléments) | idem |
| `blockhutstonemason` | decl, bs, mb, it, loot | `core/blocks/huts/BlockHutStonemason.java:17` ; socle §2 ; modèle source (18 éléments) | idem |
| `blockhutstonesmeltery` | decl, bs, mb, it, loot | `core/blocks/huts/BlockHutStoneSmeltery.java:17` ; socle §2 ; `forge:composite` → `neoforge:composite` | idem |
| `blockhutswineherder` | decl, bs, mb, it, loot | `core/blocks/huts/BlockHutSwineHerder.java:23` ; socle §2 ; `forge:composite` → `neoforge:composite` | idem |
| `blockhuttavern` | decl, bs, mb, it, loot | `core/blocks/huts/BlockHutTavern.java:33` (`BLOCKHUT_TAVERN`) ; socle §2 ; modèle source (41 éléments) | idem |
| `blockhuttownhall` | decl, bs, mb, it, loot | `core/blocks/huts/BlockHutTownHall.java:159` ; socle §2 ; modèle source (11 éléments) | idem |
| `blockhutuniversity` | decl, bs, mb, it, loot | `core/blocks/huts/BlockHutUniversity.java:23` ; socle §2 ; `forge:composite` → `neoforge:composite` | idem |
| `blockhutwarehouse` | decl, bs, mb, it, loot | `core/blocks/huts/BlockHutWareHouse.java:30` ; socle §2 ; modèle source (18 éléments) | idem |
| `blockminecoloniesrack` | decl, bs, it, loot, **+ 9 modèles** `blockrackempty`, `blockrackemptydouble`, `blockrackfull`, `blockrackfull_1`, `blockrackfull_2`, `blockrackfulldouble`, `blockrackfulldouble_1`, `blockrackfulldouble_2`, `blockairrack` et **+ 9 géométries** `models/block/rack/*.json` | `core/blocks/BlockMinecoloniesRack.java:71` (id), `:66` (10F), `:76` (résistance ∞), `:85` (`MapColor.WOOD`, `SoundType.WOOD`), `:81` (contour 0.1–0.9), `:112` (collision = cube plein), `:86` (défaut `FACING NORTH` + `VARIANT EMPTY`), `:248-251` (les deux propriétés) ; `api/blocks/AbstractBlockMinecoloniesRack.java:13` (`VARIANT`) ; `api/blocks/types/RackType.java:12-16` (les 5 valeurs `blockrackemptysingle`, `blockrackfullsingle`, `blockrackempty`, `blockrackfull`, `blockrackair`) ; `assets/minecolonies/models/item/blockminecoloniesrack.json` (parent `blockrackempty` pour l'item) | 6 des 9 modèles portaient le chargeur `domum_ornamentum:materially_textured`, absent de Horizon : ils sont réécrits en simple `parent` vers la géométrie (§6.3) ; la substitution de matériaux de Domum est donc perdue ; résistance ∞ |
| `blockpostbox` | decl, bs, mb, it, loot | `core/blocks/huts/BlockPostBox.java:31` (id), `:22-25` (les 4 demi-blocs), `:48-61` (`getShape` selon `FACING`) ; socle §2 pour le reste | résistance ∞ ; transforms |
| `blockstash` | decl, bs, mb, it, loot | `core/blocks/huts/BlockStash.java:45` (id), `:36-39` (les 4 demi-blocs), `:68-83` (`getShape` selon `FACING`) ; socle §2 | idem |
| `composted_dirt` | decl, bs, mb (`composteddirt.json`), it, loot | `core/blocks/BlockCompostedDirt.java:28` (id), `:29` (5F), `:30` (résistance 1F), `:38` (`MapColor.DIRT`, `SoundType.GRAVEL` — `.sound(ROOTED_DIRT)` puis `.sound(GRAVEL)`, le dernier gagne), `:31` et `:56-59` (forme pleine), `:62-70` (`canSustainPlant` → vrai, d'où le template `minecraft:dirt`) | rien de spécifique ; transforms |
| `mediumquarry` | decl, bs, mb (`mediumquarry.json` + `digsite.json` dont il hérite), it, loot | `core/blocks/huts/MediumQuarry.java:23` (id = `ModBuildings.MEDIUM_QUARRY_ID`), `api/colony/buildings/ModBuildings.java:59` (`= "mediumquarry"`) ; socle §2 ; `assets/minecolonies/models/block/mediumquarry.json` (parent `minecolonies:block/digsite`) | résistance ∞ ; transforms |

## 4. Empreintes SHA-256 (source ↔ copie)

Une texture renommée casse un modèle sans aucune erreur : c'est le seul contrôle qui vaille.
Toutes les lignes ci-dessous ont été calculées sur les deux fichiers, pas recopiées d'une liste.
149 fichiers comparés : **109 identiques**, **40 différents par construction et documentés** —
9 modèles dont seul le nom du chargeur composite change (§6.2), 3 modèles d'étagère réécrits pour
retirer le chargeur Domum (§6.3), 28 tables de butin converties de la forme datagen 1.20.1 à la forme
26.3 (§6.6). Les fichiers sans colonne source sont les déclarations et définitions écrites à la main
(aucune source JSON).

| nom | fichier du port | SHA-256 source | SHA-256 copie | |
|---|---|---|---|---|
| `blockhutkitchen` | `assets/minecolonies/blockstates/blockhutkitchen.json` | `b9e73e3c898603f7679c1ada6fb8a64e0ac9a0ecbfbba4b946bbac40172f181e` | `b9e73e3c898603f7679c1ada6fb8a64e0ac9a0ecbfbba4b946bbac40172f181e` | identique |
| `blockhutkitchen` | `assets/minecolonies/models/block/blockhutkitchen.json` | `e92e68fa135cc043d993005691959916406cba5018afa470bdd244ec80060fbf` | `e92e68fa135cc043d993005691959916406cba5018afa470bdd244ec80060fbf` | identique |
| `blockhutkitchen` | `assets/minecolonies/items/blockhutkitchen.json` | `-` | `a1bd6dbca6c7383a095f59f040a84e1dc0e46671886646b39a55f7f76cd735ac` | ecrit a la main (aucune source) |
| `blockhutkitchen` | `data/minecolonies/horizon/block/blockhutkitchen.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `blockhutkitchen` | `data/minecolonies/loot_table/blocks/blockhutkitchen.json` | `af4ed29b83c8ff9bc4e1d6a2b86ad85bfd599c5a42d221413202608a96f13703` | `05861f549ea7569ac2f0c129462297ea6717ad1abaf000e6f4c2580d64ba6727` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockhutlibrary` | `assets/minecolonies/blockstates/blockhutlibrary.json` | `d49a66012a27560f6514c9f8d1553d7a41212d4cb816bb3462ce2f0ac84953a6` | `d49a66012a27560f6514c9f8d1553d7a41212d4cb816bb3462ce2f0ac84953a6` | identique |
| `blockhutlibrary` | `assets/minecolonies/models/block/blockhutlibrary.json` | `7db39063cd1913fd0b1799a53dc1a4010d80844e5eeb340b9a011409a05fb63e` | `7db39063cd1913fd0b1799a53dc1a4010d80844e5eeb340b9a011409a05fb63e` | identique |
| `blockhutlibrary` | `assets/minecolonies/items/blockhutlibrary.json` | `-` | `d2d41abb882e679fb2ced3d25cc312ab7a323ef34193a7997472cef9b258b427` | ecrit a la main (aucune source) |
| `blockhutlibrary` | `data/minecolonies/horizon/block/blockhutlibrary.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `blockhutlibrary` | `data/minecolonies/loot_table/blocks/blockhutlibrary.json` | `e5905147f794791f1112c8e861207d1877a62e377eff9e69e61143864a57ddd7` | `3bd288d0b070972c366df8b7b86e45bd2dca4a22c9b00638309cba0d70301982` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockhutlumberjack` | `assets/minecolonies/blockstates/blockhutlumberjack.json` | `9a4a854458553883616a6b41f3dd7ebea7366e7270ba6e4f7b3110b86038b535` | `9a4a854458553883616a6b41f3dd7ebea7366e7270ba6e4f7b3110b86038b535` | identique |
| `blockhutlumberjack` | `assets/minecolonies/models/block/blockhutlumberjack.json` | `9f555538589c842b19c8c3dc5a3c6be5e454f5c8ce6abe6fec69bb805269ac6a` | `ca2191c61a55053b8b4bba0742229feb802b92ae2319501a5c5993e74788bb0e` | **different** (voir §6.2 / §6.3) |
| `blockhutlumberjack` | `assets/minecolonies/items/blockhutlumberjack.json` | `-` | `a03d9bfcdf393b3f9f4af2db40776c24a5816a7bf686d200fb6869f44780bb9c` | ecrit a la main (aucune source) |
| `blockhutlumberjack` | `data/minecolonies/horizon/block/blockhutlumberjack.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `blockhutlumberjack` | `data/minecolonies/loot_table/blocks/blockhutlumberjack.json` | `c7fc1b8332e3cdd53e5026a806fd3cb523c4508d06f5cb006ef81ea6d7ff01a3` | `8dec9699bf142cb2caa515fd1cc12476f7ff777fdb1dffdcc48528c58235dbed` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockhutmechanic` | `assets/minecolonies/blockstates/blockhutmechanic.json` | `eb788c4924360fc7640a893b04d88cb95065da4351922ecad317fa88e5d7f169` | `eb788c4924360fc7640a893b04d88cb95065da4351922ecad317fa88e5d7f169` | identique |
| `blockhutmechanic` | `assets/minecolonies/models/block/blockhutmechanic.json` | `c83a0e6c024aace4c524faa2a298ba2c0eb9925bbc09c18a9997cac3920d312a` | `c83a0e6c024aace4c524faa2a298ba2c0eb9925bbc09c18a9997cac3920d312a` | identique |
| `blockhutmechanic` | `assets/minecolonies/items/blockhutmechanic.json` | `-` | `e8b95780c3ca0dd09370644b5bf06c3aa54ae11c614463f65ad75b36e7037d11` | ecrit a la main (aucune source) |
| `blockhutmechanic` | `data/minecolonies/horizon/block/blockhutmechanic.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `blockhutmechanic` | `data/minecolonies/loot_table/blocks/blockhutmechanic.json` | `cf358bde943f04ee3a792d638b3fb3cf2d22f491214e7b91f623fae712535a54` | `f671ec156bcb595824803386f9856d87e26e325b9bd5d801fb1d6725eac9ed3b` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockhutminer` | `assets/minecolonies/blockstates/blockhutminer.json` | `27c3ecb598ad27eb8f37c8bade028926890418b9447f4d6ab3030f73d294ddd2` | `27c3ecb598ad27eb8f37c8bade028926890418b9447f4d6ab3030f73d294ddd2` | identique |
| `blockhutminer` | `assets/minecolonies/models/block/blockhutminer.json` | `aaeaa9d1562cc10b999116cbf0fd2e480ef0eeb640fb1266b1e4db75db4113ee` | `3702235fb64dc14f06247366c1b0e46c89d83ab2389c78841150588710de882c` | **different** (voir §6.2 / §6.3) |
| `blockhutminer` | `assets/minecolonies/items/blockhutminer.json` | `-` | `bf40b0c8cbf5d8db67f375ed4dc32debd90fdbe752642e1b8d5089cf4ae9df20` | ecrit a la main (aucune source) |
| `blockhutminer` | `data/minecolonies/horizon/block/blockhutminer.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `blockhutminer` | `data/minecolonies/loot_table/blocks/blockhutminer.json` | `ba56042bb5c8d0f86cdab3c642330b86215b89f494c41ff4c357c4100b866eb4` | `34d3510fd9a4b1f8da838b1fe49d44f5eb483bf071199bb8f800209a890b96a0` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockhutmysticalsite` | `assets/minecolonies/blockstates/blockhutmysticalsite.json` | `855fb68540fa8f30b918216da29a2734778b4d180e16657073b2f2c31150f7ec` | `855fb68540fa8f30b918216da29a2734778b4d180e16657073b2f2c31150f7ec` | identique |
| `blockhutmysticalsite` | `assets/minecolonies/models/block/blockhutmysticalsite.json` | `fabd42a056b4062ef32759d3cec4ae61807d2ed797fbb459edbee835e251ee26` | `fabd42a056b4062ef32759d3cec4ae61807d2ed797fbb459edbee835e251ee26` | identique |
| `blockhutmysticalsite` | `assets/minecolonies/items/blockhutmysticalsite.json` | `-` | `049c0d0f7567b9670b8f1b917401a986a8acf7aa85f328656abb65d1715bddf5` | ecrit a la main (aucune source) |
| `blockhutmysticalsite` | `data/minecolonies/horizon/block/blockhutmysticalsite.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `blockhutmysticalsite` | `data/minecolonies/loot_table/blocks/blockhutmysticalsite.json` | `b0acc68c83ca1c925f8928bef89d1414ff4685fdb0f592413c3fa56571cb9272` | `f55ab36e677c8017f7bba09e140dff3ff1ecdabb38653535c9fb7a3440ffa11a` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockhutnetherworker` | `assets/minecolonies/blockstates/blockhutnetherworker.json` | `b51dfabe37f12ab059264f7fcf2bad7a4e1ae1a463f60877b58afdc3862afcd8` | `b51dfabe37f12ab059264f7fcf2bad7a4e1ae1a463f60877b58afdc3862afcd8` | identique |
| `blockhutnetherworker` | `assets/minecolonies/models/block/blockhutnetherworker.json` | `9c3baf929876785152ec6bfadbbe9fd418f2ddcab9d258f75b20dec7a2be7ee1` | `04f8415db42dc99f4aee16d94407dad9674bd97c42aa7fb5280bef3016001a69` | **different** (voir §6.2 / §6.3) |
| `blockhutnetherworker` | `assets/minecolonies/items/blockhutnetherworker.json` | `-` | `65cff2b7db0d729a632153fba4673b02657ea05d901edb04d991db09e25af1c0` | ecrit a la main (aucune source) |
| `blockhutnetherworker` | `data/minecolonies/horizon/block/blockhutnetherworker.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `blockhutnetherworker` | `data/minecolonies/loot_table/blocks/blockhutnetherworker.json` | `b808a4f8e801d92661ba47cf8495ebd3d69b5f5c190bde63853a24b0ec1d1b5c` | `6f24d8effd265e6500db812ad177a9652d139cfd4391a6009a3ae918baf31c53` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockhutplantation` | `assets/minecolonies/blockstates/blockhutplantation.json` | `1ee5afeab3054bc1093133408c3030eecb86ba872c145fb23772401f62d293f5` | `1ee5afeab3054bc1093133408c3030eecb86ba872c145fb23772401f62d293f5` | identique |
| `blockhutplantation` | `assets/minecolonies/models/block/blockhutplantation.json` | `46fa7d4bebd30bf1990f5035a12ffe605ded88010810cc071ad02a11402bcc69` | `46fa7d4bebd30bf1990f5035a12ffe605ded88010810cc071ad02a11402bcc69` | identique |
| `blockhutplantation` | `assets/minecolonies/items/blockhutplantation.json` | `-` | `5c7bffbfcd10b309ea8268e5293ebd632d8c8abb9993f67ce30013f84197a63a` | ecrit a la main (aucune source) |
| `blockhutplantation` | `data/minecolonies/horizon/block/blockhutplantation.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `blockhutplantation` | `data/minecolonies/loot_table/blocks/blockhutplantation.json` | `5a2e7856aa84249c0fa492442b731985a1dd75d42293f0bb68b829df2dc22000` | `3b43bb9a68bcf0040fc5eb78aa7512a5c34a06fda3cf322fabbf456028b3feee` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockhutplantationfield` | `assets/minecolonies/blockstates/blockhutplantationfield.json` | `fd7b46e61642214dfcdac70458c5d93b027fc727023c1c93aa91ab075a60e244` | `fd7b46e61642214dfcdac70458c5d93b027fc727023c1c93aa91ab075a60e244` | identique |
| `blockhutplantationfield` | `assets/minecolonies/models/block/blockhutplantationfield.json` | `59c4dda82ae93d93fb75760208f21be018779979d09eb0202b7ad3d0e490f615` | `59c4dda82ae93d93fb75760208f21be018779979d09eb0202b7ad3d0e490f615` | identique |
| `blockhutplantationfield` | `assets/minecolonies/items/blockhutplantationfield.json` | `-` | `7fab9b7b0dac4d075a0dbfa0bb387d1803dfa27fe89aef09f72a783c6cd22852` | ecrit a la main (aucune source) |
| `blockhutplantationfield` | `data/minecolonies/horizon/block/blockhutplantationfield.json` | `-` | `04079a17eca2230e77fb494625c452a2ff8b4f9a1c0e07f40ae5e7f0acdf04ca` | ecrit a la main (aucune source) |
| `blockhutplantationfield` | `data/minecolonies/loot_table/blocks/blockhutplantationfield.json` | `eef07c7c7128f4267d41a84faa48e3cda26e50cb48e6c80282f77e381efff478` | `ed02d1a65d224a711ab35e409aca651553b90a0fd2f6586a3dae1211f64c7b0f` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockhutrabbithutch` | `assets/minecolonies/blockstates/blockhutrabbithutch.json` | `7d461abcc36b7112d4f410136c712fab2e7e366bec31197e63a561cd5bbcb179` | `7d461abcc36b7112d4f410136c712fab2e7e366bec31197e63a561cd5bbcb179` | identique |
| `blockhutrabbithutch` | `assets/minecolonies/models/block/blockhutrabbithutch.json` | `850234282bfe2788588df79aaa83f384b5addd45a77be6aa445fcf920d8a8f03` | `a9bb7779a9f358fbd416ca026c17d84dd83c883fc513f3bc4881ea2caf290714` | **different** (voir §6.2 / §6.3) |
| `blockhutrabbithutch` | `assets/minecolonies/items/blockhutrabbithutch.json` | `-` | `7293f5f220f2cc1fba824c2c15c1286f239447bf411584e03de83032ab68e1e6` | ecrit a la main (aucune source) |
| `blockhutrabbithutch` | `data/minecolonies/horizon/block/blockhutrabbithutch.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `blockhutrabbithutch` | `data/minecolonies/loot_table/blocks/blockhutrabbithutch.json` | `10f6e8d13f87b9a01c380b1a22b4adab4c1825d5de31dd2d072be933809297cc` | `19e7758f21521aa0f513f13b5a66c3f855f11e9d523517f9dbb51f4a891f7226` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockhutsawmill` | `assets/minecolonies/blockstates/blockhutsawmill.json` | `325b9c930338f4946b5de4e277d612026249c73f5820080ab578aa64f091567e` | `325b9c930338f4946b5de4e277d612026249c73f5820080ab578aa64f091567e` | identique |
| `blockhutsawmill` | `assets/minecolonies/models/block/blockhutsawmill.json` | `bbb9457296e7a6eac145dafc0f990c6fc1b97faf20f5e05da8214d525e09e385` | `bbb9457296e7a6eac145dafc0f990c6fc1b97faf20f5e05da8214d525e09e385` | identique |
| `blockhutsawmill` | `assets/minecolonies/items/blockhutsawmill.json` | `-` | `368c29d921b32ce52620080d3845c76e0b79822bac2f699d98fe7903587c4cf3` | ecrit a la main (aucune source) |
| `blockhutsawmill` | `data/minecolonies/horizon/block/blockhutsawmill.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `blockhutsawmill` | `data/minecolonies/loot_table/blocks/blockhutsawmill.json` | `b4be3d7e087fd355b85308393d44e955880d13fcf8218d848e9e093ce34a6155` | `24ae4140a75e13250f19bd564a775945ceb96d9e9f85692885d611fbc149d356` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockhutschool` | `assets/minecolonies/blockstates/blockhutschool.json` | `84c015b4d6929776ce0d4d3d7081dccd55ea4b1c45166cfcf79639efa97817c0` | `84c015b4d6929776ce0d4d3d7081dccd55ea4b1c45166cfcf79639efa97817c0` | identique |
| `blockhutschool` | `assets/minecolonies/models/block/blockhutschool.json` | `40bda948cd26fae4d1e47a8e27a7fa59bf19ea64f9d55e9a2846c3145a5780bb` | `52c33fdd4fc119b6abc0e560225906c801b306fc5204367cafe50b43c8e47df3` | **different** (voir §6.2 / §6.3) |
| `blockhutschool` | `assets/minecolonies/items/blockhutschool.json` | `-` | `808bedca8cc2f8448688072036df07ff1ef755455b43160f6e344767b9c224d4` | ecrit a la main (aucune source) |
| `blockhutschool` | `data/minecolonies/horizon/block/blockhutschool.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `blockhutschool` | `data/minecolonies/loot_table/blocks/blockhutschool.json` | `85733c24664339e72ff56d995a7a50e958ec58747a226b91505b912e831c0152` | `b04ca5ec1fdc448084ab05d11e0af647566441b7c402b7e118216ffe025dab3a` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockhutshepherd` | `assets/minecolonies/blockstates/blockhutshepherd.json` | `567ee30e9d7dfb0e7ad5536f19845851e0c46284370fbbe74c0a2a9fe18f7146` | `567ee30e9d7dfb0e7ad5536f19845851e0c46284370fbbe74c0a2a9fe18f7146` | identique |
| `blockhutshepherd` | `assets/minecolonies/models/block/blockhutshepherd.json` | `95a8dc6b0c19eeebe41de0b06fe066ee2ab032677056e651bd0243bb1b9e4d2c` | `89c80475f16d7d15a3e46f319875783a7b01ed534a5ad9fc489aaffdc875c182` | **different** (voir §6.2 / §6.3) |
| `blockhutshepherd` | `assets/minecolonies/items/blockhutshepherd.json` | `-` | `89ce9a62aa319452af738817ea81c92f5bd5213912ae0835dd372bda3acefff6` | ecrit a la main (aucune source) |
| `blockhutshepherd` | `data/minecolonies/horizon/block/blockhutshepherd.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `blockhutshepherd` | `data/minecolonies/loot_table/blocks/blockhutshepherd.json` | `be289a5bb13014201c552bee477541ead9d852d05407f970c7bc36042e51b96f` | `1221ec517f1f6ab5e8d837ae4e419e05ed5387c4a4fa046c0cecf2236c5876e8` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockhutsifter` | `assets/minecolonies/blockstates/blockhutsifter.json` | `58432b01fbe26d43183e27f09b91877635b18753b71e16de1c529c9897536f98` | `58432b01fbe26d43183e27f09b91877635b18753b71e16de1c529c9897536f98` | identique |
| `blockhutsifter` | `assets/minecolonies/models/block/blockhutsifter.json` | `87c62b838ca742ec11bac8673c70eec7140f7bbb3d0a75a785dc957b9aa537a0` | `87c62b838ca742ec11bac8673c70eec7140f7bbb3d0a75a785dc957b9aa537a0` | identique |
| `blockhutsifter` | `assets/minecolonies/items/blockhutsifter.json` | `-` | `2ca74d5f8b578665494478a17b89b111591694c4ece18d39ebad1bb35fb06341` | ecrit a la main (aucune source) |
| `blockhutsifter` | `data/minecolonies/horizon/block/blockhutsifter.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `blockhutsifter` | `data/minecolonies/loot_table/blocks/blockhutsifter.json` | `d1d04ba172edd386b1cca41a6058c9a8ba6c70b17b2ebbc802a33159487db709` | `766e0d5cfa98d68b1347b70d7b3d42ff22f889986760e30ebc09a7bec9234e43` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockhutsmeltery` | `assets/minecolonies/blockstates/blockhutsmeltery.json` | `2969889064420465632e850d83e80bb4b7d09dc6edef076a1194403a1c88383a` | `2969889064420465632e850d83e80bb4b7d09dc6edef076a1194403a1c88383a` | identique |
| `blockhutsmeltery` | `assets/minecolonies/models/block/blockhutsmeltery.json` | `1704399f9ea3dbe69fefd8168b773a673df939a52d738bafc33c4d66b11f55fa` | `1704399f9ea3dbe69fefd8168b773a673df939a52d738bafc33c4d66b11f55fa` | identique |
| `blockhutsmeltery` | `assets/minecolonies/items/blockhutsmeltery.json` | `-` | `97ff0412033bea1bc2918fdbe34304b4c5a7d0ce89fdeab439097dff32744bed` | ecrit a la main (aucune source) |
| `blockhutsmeltery` | `data/minecolonies/horizon/block/blockhutsmeltery.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `blockhutsmeltery` | `data/minecolonies/loot_table/blocks/blockhutsmeltery.json` | `b150cd21b9f75c42776fd2bffca018457bb13c9815dc9e56a73cdfc9b5ad8785` | `76b00b2c4260f25b7a7bf738d5cc0caa9b3bd56863dc5dfcc898c949a3cf0c29` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockhutstable` | `assets/minecolonies/blockstates/blockhutstable.json` | `361f7dbe6074c7cd34b8048fdf2ce97fcc1c198cda286a848c480353b3c1a979` | `361f7dbe6074c7cd34b8048fdf2ce97fcc1c198cda286a848c480353b3c1a979` | identique |
| `blockhutstable` | `assets/minecolonies/models/block/blockhutstable.json` | `36408cd7b1fd851714d73a8b1c24353b305ef69046b43791befa37e70b8c9773` | `36408cd7b1fd851714d73a8b1c24353b305ef69046b43791befa37e70b8c9773` | identique |
| `blockhutstable` | `assets/minecolonies/items/blockhutstable.json` | `-` | `0683ef5bd2e3d542a42db13fe4e60c29f06d897fca0a9066fc0c223465858c76` | ecrit a la main (aucune source) |
| `blockhutstable` | `data/minecolonies/horizon/block/blockhutstable.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `blockhutstable` | `data/minecolonies/loot_table/blocks/blockhutstable.json` | `cb4fb20ec8416def91b35e61256ff8a751e70b7e3ff2750bd515a7c49c070323` | `32607e87fd589425e65b2ab04333190b5c41937f8238989d37fba6dc1c7fa6cf` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockhutstonemason` | `assets/minecolonies/blockstates/blockhutstonemason.json` | `831fbeecce5827a03a3732dc0636e61e530c37c2456e78e6fb9d79494fddb2c9` | `831fbeecce5827a03a3732dc0636e61e530c37c2456e78e6fb9d79494fddb2c9` | identique |
| `blockhutstonemason` | `assets/minecolonies/models/block/blockhutstonemason.json` | `feb4b2c8bac46b6f0af48f6ac675fde14e0697b77dd3003ec950585d97f7d07b` | `feb4b2c8bac46b6f0af48f6ac675fde14e0697b77dd3003ec950585d97f7d07b` | identique |
| `blockhutstonemason` | `assets/minecolonies/items/blockhutstonemason.json` | `-` | `9ccd76870889053563d360271d03554d6ed52bd4a1cfbfd68d39e6e0ca7fe4ba` | ecrit a la main (aucune source) |
| `blockhutstonemason` | `data/minecolonies/horizon/block/blockhutstonemason.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `blockhutstonemason` | `data/minecolonies/loot_table/blocks/blockhutstonemason.json` | `c381b2e5ee3b335d0f8f984ae46e2f8d8a41182c18985df918c799b763cc122a` | `35355af169b62e1f34194528df59782e415633b97d5120e3b6b3ffef9b0c784b` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockhutstonesmeltery` | `assets/minecolonies/blockstates/blockhutstonesmeltery.json` | `da3f2753e533fa241160a04247b176f2b40654dd84ca4cdcafd47ef01291fe98` | `da3f2753e533fa241160a04247b176f2b40654dd84ca4cdcafd47ef01291fe98` | identique |
| `blockhutstonesmeltery` | `assets/minecolonies/models/block/blockhutstonesmeltery.json` | `2f2146b9e43487708fa4df3b06716fac22d353ad5c39f38acf396902f9f1b0dd` | `b7fc51a38471071088cf8a7f099460bd0d29f309db8e20cb789c76a9465fb711` | **different** (voir §6.2 / §6.3) |
| `blockhutstonesmeltery` | `assets/minecolonies/items/blockhutstonesmeltery.json` | `-` | `8d5e159211528f94dece53e90fb78b04b68903e87f5953a1c21ec5dabbef0252` | ecrit a la main (aucune source) |
| `blockhutstonesmeltery` | `data/minecolonies/horizon/block/blockhutstonesmeltery.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `blockhutstonesmeltery` | `data/minecolonies/loot_table/blocks/blockhutstonesmeltery.json` | `11ca8dcc5bc24a29e81847935cd5bff80dd735f29c7f607a511fbdf2a791a08b` | `727e5115f6af4f925fbe4ffe7bcd417ba994883d1526ad4d34e074de803424f8` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockhutswineherder` | `assets/minecolonies/blockstates/blockhutswineherder.json` | `da4ef5333e9db7d82674b678d908b876e6b71cada503d6512a9a775035b82f5b` | `da4ef5333e9db7d82674b678d908b876e6b71cada503d6512a9a775035b82f5b` | identique |
| `blockhutswineherder` | `assets/minecolonies/models/block/blockhutswineherder.json` | `f77d148d071667e5162366e57e914598026d7f888c21806b3defc4af2142362c` | `e0d8221596d2d5a252ce17c42a2539c66cb19ff6476a6498ffdcba80fb3e0761` | **different** (voir §6.2 / §6.3) |
| `blockhutswineherder` | `assets/minecolonies/items/blockhutswineherder.json` | `-` | `c205b29a7144350dcd668cdc8dc8db1e0012fdbaec1b31d15128181915261d1e` | ecrit a la main (aucune source) |
| `blockhutswineherder` | `data/minecolonies/horizon/block/blockhutswineherder.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `blockhutswineherder` | `data/minecolonies/loot_table/blocks/blockhutswineherder.json` | `06bfe7a3fa61473df72a37e8ed08d4ec0cedf0fe53decd0dc45a73f91de6b76a` | `572e79632d7aaf5039dc3fa584e20a039a24d74d65e0559923c6d8ae2ac6bb03` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockhuttavern` | `assets/minecolonies/blockstates/blockhuttavern.json` | `d368645fd5c9321ca74dfbb6413cce7a2682fade59fbf24ac5175cf9538d9031` | `d368645fd5c9321ca74dfbb6413cce7a2682fade59fbf24ac5175cf9538d9031` | identique |
| `blockhuttavern` | `assets/minecolonies/models/block/blockhuttavern.json` | `18a0f31b6cbcb40ad85775e47cdb9cdc1d5244ca8683a07593dd30c3a714c37e` | `18a0f31b6cbcb40ad85775e47cdb9cdc1d5244ca8683a07593dd30c3a714c37e` | identique |
| `blockhuttavern` | `assets/minecolonies/items/blockhuttavern.json` | `-` | `d79c6d40824b3e7f208fe36f49a4c7e7cddf9fa0e6f975aac274644bd7b7a2d1` | ecrit a la main (aucune source) |
| `blockhuttavern` | `data/minecolonies/horizon/block/blockhuttavern.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `blockhuttavern` | `data/minecolonies/loot_table/blocks/blockhuttavern.json` | `c693c9f6a4450d5aaa3a3efc32c92802d1616bae1302cc872c76c8fa32728b09` | `208536eafdff082dbd3b502f72ff9357212f5ab54805c14ac4d0017f3fa0587d` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockhuttownhall` | `assets/minecolonies/blockstates/blockhuttownhall.json` | `21236d4ec02a353a78a75fda27c52875f1cc444fe8e0312061598bcedc06907f` | `21236d4ec02a353a78a75fda27c52875f1cc444fe8e0312061598bcedc06907f` | identique |
| `blockhuttownhall` | `assets/minecolonies/models/block/blockhuttownhall.json` | `cc4ab84d5303492c0909a309a8d0f975803542e3e328bd65f9f8ae03cae85315` | `cc4ab84d5303492c0909a309a8d0f975803542e3e328bd65f9f8ae03cae85315` | identique |
| `blockhuttownhall` | `assets/minecolonies/items/blockhuttownhall.json` | `-` | `796a36c016ea9a4b50a93da71413d838860eb8c425fe43650a0be4e04477cb3d` | ecrit a la main (aucune source) |
| `blockhuttownhall` | `data/minecolonies/horizon/block/blockhuttownhall.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `blockhuttownhall` | `data/minecolonies/loot_table/blocks/blockhuttownhall.json` | `94654c4b50cf0fbe5c87663c89ebd1e33d7f27000134604d0bf50af5681c8e1e` | `82e5b90552c042bf899cb669159afce4aeaa9d18ae4917a9193dae4578bbc181` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockhutuniversity` | `assets/minecolonies/blockstates/blockhutuniversity.json` | `2a2a9638b07c1a7510b1f566a2475bd617b811d68a187fbae900a27280b91999` | `2a2a9638b07c1a7510b1f566a2475bd617b811d68a187fbae900a27280b91999` | identique |
| `blockhutuniversity` | `assets/minecolonies/models/block/blockhutuniversity.json` | `3bef4fc0079ad9d10786709d6a1f91fb6f64eba0722cae9d0a4aea3bbd03359c` | `29ebb7271d18dd98814934bd230a780d6256cd7f426b3d1ff1f8c990314921d0` | **different** (voir §6.2 / §6.3) |
| `blockhutuniversity` | `assets/minecolonies/items/blockhutuniversity.json` | `-` | `67cb69afbe695da04f2263f35865bb008223b21c6766a132fec58632535d65b4` | ecrit a la main (aucune source) |
| `blockhutuniversity` | `data/minecolonies/horizon/block/blockhutuniversity.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `blockhutuniversity` | `data/minecolonies/loot_table/blocks/blockhutuniversity.json` | `2296618144bf19b7d0ffdc5d8129ba029aa522ae771614a741a56aa35cb68cca` | `c8269124a4986bd0c5763cc526806e4de4c64dbb8706f9cb6cdf6715f1e96bfe` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockhutwarehouse` | `assets/minecolonies/blockstates/blockhutwarehouse.json` | `f52df66db8bb400ad2b4060ca819989581e1d0daddadaf2985c9d8d91562f9ad` | `f52df66db8bb400ad2b4060ca819989581e1d0daddadaf2985c9d8d91562f9ad` | identique |
| `blockhutwarehouse` | `assets/minecolonies/models/block/blockhutwarehouse.json` | `fe99b345adc5088f7c2d86c04952abd490bdbebb7fec2d72ae0ec31781bb2a23` | `fe99b345adc5088f7c2d86c04952abd490bdbebb7fec2d72ae0ec31781bb2a23` | identique |
| `blockhutwarehouse` | `assets/minecolonies/items/blockhutwarehouse.json` | `-` | `e60c04010f5fe2452f6a60bc9b5416ae3e94804643b1e147a103792ded2ec0dc` | ecrit a la main (aucune source) |
| `blockhutwarehouse` | `data/minecolonies/horizon/block/blockhutwarehouse.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `blockhutwarehouse` | `data/minecolonies/loot_table/blocks/blockhutwarehouse.json` | `19af1574f655908337381cb11ae9c4d6a25c9458f2482d6266bfb8bf8261ba59` | `41c9369744d7d44bdbd01f70a82dbe05ec4ec0adeb6439dec3977f08a5a982d0` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockminecoloniesrack` | `assets/minecolonies/blockstates/blockminecoloniesrack.json` | `ad4e07a5a5bb8b060b23aff4cf9b1f8704d7b35a3e46eecee7eb0c43d1a5d234` | `ad4e07a5a5bb8b060b23aff4cf9b1f8704d7b35a3e46eecee7eb0c43d1a5d234` | identique |
| `blockminecoloniesrack` | `assets/minecolonies/models/block/blockrackempty.json` | `5ef5c310fce2cebae019ff7228717ea93ef46ca577e544354232343118d8e7f6` | `5ef5c310fce2cebae019ff7228717ea93ef46ca577e544354232343118d8e7f6` | identique |
| `blockminecoloniesrack` | `assets/minecolonies/models/block/blockrackemptydouble.json` | `cf4a62578edc2491a046ea6d8df849c9c609cc54140d2cc4a67ba25cd92582f3` | `a427cd412ecc5a5d8cbe98c2a99e0cfe8f5be89683cb66f817867e2ab5e02d52` | **different** (voir §6.2 / §6.3) |
| `blockminecoloniesrack` | `assets/minecolonies/models/block/blockrackfull.json` | `2df38560f5081f28035f1d4cac25fe197238dc04f3b061276378d251b478dbd1` | `6311ee20a41b669c12949bab47dcc126e38692992a20f5ab70837071258ac359` | **different** (voir §6.2 / §6.3) |
| `blockminecoloniesrack` | `assets/minecolonies/models/block/blockrackfull_1.json` | `a58f83969e00a65ae01aba0d466cb3b328ef2eb114f29ddbecd693454f96611d` | `a58f83969e00a65ae01aba0d466cb3b328ef2eb114f29ddbecd693454f96611d` | identique |
| `blockminecoloniesrack` | `assets/minecolonies/models/block/blockrackfull_2.json` | `5dc9277dcd8349f43744cf2d6a2e834a6f3f1b9b5b0b8c7798ff7312cbfa4059` | `5dc9277dcd8349f43744cf2d6a2e834a6f3f1b9b5b0b8c7798ff7312cbfa4059` | identique |
| `blockminecoloniesrack` | `assets/minecolonies/models/block/blockrackfulldouble.json` | `0884cb4701d8708c769922983d557f88bb77fd43d1a1a49d09d3bcf78cafb12a` | `15b26c6c56bcfcf9f3a6e915d41496dde5feaede3868acd37d5aaa8cc05447f0` | **different** (voir §6.2 / §6.3) |
| `blockminecoloniesrack` | `assets/minecolonies/models/block/blockrackfulldouble_1.json` | `1954f750f7817a667732858701467a51de2936fa83d305c522e60f1ca34e4df4` | `1954f750f7817a667732858701467a51de2936fa83d305c522e60f1ca34e4df4` | identique |
| `blockminecoloniesrack` | `assets/minecolonies/models/block/blockrackfulldouble_2.json` | `2ca4bcd5147c69092ff650a68a163704ac9cdcc8c31f6ec37d15df615f72cf03` | `2ca4bcd5147c69092ff650a68a163704ac9cdcc8c31f6ec37d15df615f72cf03` | identique |
| `blockminecoloniesrack` | `assets/minecolonies/models/block/blockairrack.json` | `3b2e0856b792330547b498aefd25ce368b746830f1361df78123154483f1513c` | `3b2e0856b792330547b498aefd25ce368b746830f1361df78123154483f1513c` | identique |
| `blockminecoloniesrack` | `assets/minecolonies/items/blockminecoloniesrack.json` | `-` | `97ef03627e748b0856a4d0982555bb0e825c39e124351d9457a2ed6a47387a6e` | ecrit a la main (aucune source) |
| `blockminecoloniesrack` | `data/minecolonies/horizon/block/blockminecoloniesrack.json` | `-` | `dc58dac7b1bbd2ffd98a8c33ae2ec44f7b6ab066f70107951b5b4fa8b6d24f99` | ecrit a la main (aucune source) |
| `blockminecoloniesrack` | `data/minecolonies/loot_table/blocks/blockminecoloniesrack.json` | `3b75993671752828163803c9b2cd77c5d6f92dd7c3bebe9f935d2644f7d0b74b` | `68d9226089fd4c2e06f7c1ad4ca621c97d6a1ccbd5557f320e4c8b8ec5c695cf` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockpostbox` | `assets/minecolonies/blockstates/blockpostbox.json` | `eac6cc56a721a31d4f377983b6e16443dd982630b003185c01f8104db16e202a` | `eac6cc56a721a31d4f377983b6e16443dd982630b003185c01f8104db16e202a` | identique |
| `blockpostbox` | `assets/minecolonies/models/block/blockpostbox.json` | `9ccd74fd729f1565724131d7e8193c1967e689fda8d05462bda27cecf4465326` | `9ccd74fd729f1565724131d7e8193c1967e689fda8d05462bda27cecf4465326` | identique |
| `blockpostbox` | `assets/minecolonies/items/blockpostbox.json` | `-` | `a20e3828183a4998cbff2670fccb322f4f185dc3143298ddbcc400ce8d38c934` | ecrit a la main (aucune source) |
| `blockpostbox` | `data/minecolonies/horizon/block/blockpostbox.json` | `-` | `dc2fd8716bc406c0f8afafd5099ba8917037f737dd432d30a273942fa49d3838` | ecrit a la main (aucune source) |
| `blockpostbox` | `data/minecolonies/loot_table/blocks/blockpostbox.json` | `a2b4414dc09617c91e06464c2d64c4680e214112a137688ec552029d9675bc7f` | `e1ee512a7f388f5267cd3d11c37ddcd47a3c7ec6c1e683f6d4d0c611b5cf3cb9` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `blockstash` | `assets/minecolonies/blockstates/blockstash.json` | `355b668d9076290a47456297481cbad067938f7bac5ae31eecfdcf58db5249ad` | `355b668d9076290a47456297481cbad067938f7bac5ae31eecfdcf58db5249ad` | identique |
| `blockstash` | `assets/minecolonies/models/block/blockstash.json` | `65e1983cc5732f61d4e3ab74f7f1acd135b6cf49a055d5c648f071df584f594e` | `65e1983cc5732f61d4e3ab74f7f1acd135b6cf49a055d5c648f071df584f594e` | identique |
| `blockstash` | `assets/minecolonies/items/blockstash.json` | `-` | `208e973bd34ee72dd26cf9770b6f6c7bb2f91c3d46a1158333c2d6a4a977443c` | ecrit a la main (aucune source) |
| `blockstash` | `data/minecolonies/horizon/block/blockstash.json` | `-` | `dc2fd8716bc406c0f8afafd5099ba8917037f737dd432d30a273942fa49d3838` | ecrit a la main (aucune source) |
| `blockstash` | `data/minecolonies/loot_table/blocks/blockstash.json` | `ae9c97a80b54b6f9437b072b554aee0302c7bac3367df6794558bb7698733d51` | `6296b0a9416df80ad57547bba09c5b5848e050780e4c3b03f2d49a6b5d5a2c7d` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `composted_dirt` | `assets/minecolonies/blockstates/composted_dirt.json` | `7cbee31b0eb98d5255290cb74a28e1103d463e89871a14d839de3f25d80f6c50` | `7cbee31b0eb98d5255290cb74a28e1103d463e89871a14d839de3f25d80f6c50` | identique |
| `composted_dirt` | `assets/minecolonies/models/block/composteddirt.json` | `ae1cbaea3699ecd43fc218c852505e6903bbee3816165c9bfeb9f307d6d78112` | `ae1cbaea3699ecd43fc218c852505e6903bbee3816165c9bfeb9f307d6d78112` | identique |
| `composted_dirt` | `assets/minecolonies/items/composted_dirt.json` | `-` | `82c3116ab9044badbddb86e161864ca516999f28c7fcf2d43594cfe1bd1c4d88` | ecrit a la main (aucune source) |
| `composted_dirt` | `data/minecolonies/horizon/block/composted_dirt.json` | `-` | `01ec65da3d591a78141160679fbc636bfcec6031947d9a989d69138562f9d7e2` | ecrit a la main (aucune source) |
| `composted_dirt` | `data/minecolonies/loot_table/blocks/composted_dirt.json` | `9a48c3f634a0ae8084379bc956efe3269dcf86ad128531bef6b5255ca150ae22` | `fece38c5092178a35edb803c959528a50ca3df7fb49cfea085982745d3da9347` | **different** (renommage `condition`/`function` → `type`, §6.6) |
| `mediumquarry` | `assets/minecolonies/blockstates/mediumquarry.json` | `a8fce22154bba48951a947c229dd8d63dcf1777f2f5dbd9a728e65389c46de2f` | `a8fce22154bba48951a947c229dd8d63dcf1777f2f5dbd9a728e65389c46de2f` | identique |
| `mediumquarry` | `assets/minecolonies/models/block/mediumquarry.json` | `111483fb5e38eff23cd7134691c184d071af80cc11c61844a0516e5489a08602` | `111483fb5e38eff23cd7134691c184d071af80cc11c61844a0516e5489a08602` | identique |
| `mediumquarry` | `assets/minecolonies/models/block/digsite.json` | `04eb0e47203ea3fdbc62fe7d8eefcab8a051796441f0c66be261d9a7e35b4396` | `04eb0e47203ea3fdbc62fe7d8eefcab8a051796441f0c66be261d9a7e35b4396` | identique |
| `mediumquarry` | `assets/minecolonies/items/mediumquarry.json` | `-` | `cebc862d6cdf01fa76598cb121d6953ab16e0e69728311a8f9afe0c020fb6e60` | ecrit a la main (aucune source) |
| `mediumquarry` | `data/minecolonies/horizon/block/mediumquarry.json` | `-` | `82b220503c2ec1341b5a217514240c469063a2d1f255bd98f0a7767a19b678bc` | ecrit a la main (aucune source) |
| `mediumquarry` | `data/minecolonies/loot_table/blocks/mediumquarry.json` | `dca4e77e9117b543c9ac955dfa626b445c755c004b09e7fc1d74991066a5b90e` | `205c8f3a22e78259240a456a3b453e88c5e23b0c28e5421eeae5fdf7aae656e3` | **different** (renommage `condition`/`function` → `type`, §6.6) |

## 5. Textures copiées (SHA-256 source ↔ copie)

Les 19 textures `minecolonies:` que **mes** modèles nomment sont dans ce tableau, ainsi que les
autres textures `minecolonies:` nommées par des modèles déjà présents dans l'arbre (l'étape de copie
les a rafraîchies au passage ; même contenu, mêmes octets). Aucune n'est dessinée, aucune n'est
renommée : chaque nom de texture d'un modèle correspond à un fichier qui existe.

| texture | SHA-256 source | SHA-256 copie | |
|---|---|---|---|
| `textures/item/iron_scimitar.png` | `f8b411370c70b69dc2d561355ce766f316868c8f720eea69a39961b7206a4a85` | `f8b411370c70b69dc2d561355ce766f316868c8f720eea69a39961b7206a4a85` | identique |
| `textures/item/scarecrow.png` | `121e4d8f07173d65fb66bc51a44d5287f4caa1876df13b5312b20ee4fd550fad` | `121e4d8f07173d65fb66bc51a44d5287f4caa1876df13b5312b20ee4fd550fad` | identique |
| `textures/item/food/eggdrop_soup.png` | `4360ae21ad381e925ea9d110227d9a3a31eb662434616f509149d9c386a4325a` | `4360ae21ad381e925ea9d110227d9a3a31eb662434616f509149d9c386a4325a` | identique |
| `textures/item/food/feta_cheese.png` | `309581b5f2cdf5d86bb73c78f8d7a36fc743381d531f15e3ddd6868b5ab190da` | `309581b5f2cdf5d86bb73c78f8d7a36fc743381d531f15e3ddd6868b5ab190da` | identique |
| `textures/item/food/fish_n_chips.png` | `26b9e7aa60ab096bd6f9a63d7fe8b5d627365c8faffdc7568162dbc687ec2dcd` | `26b9e7aa60ab096bd6f9a63d7fe8b5d627365c8faffdc7568162dbc687ec2dcd` | identique |
| `textures/item/food/fried_rice.png` | `028584584d712b739b5b21f3a5cb1918a498958dbef935ff7e80abfe5f799113` | `028584584d712b739b5b21f3a5cb1918a498958dbef935ff7e80abfe5f799113` | identique |
| `textures/item/food/kebab.png` | `a6e2b4b7b4d2e298b88cffd883aeccd5f879a44246aa00311202889196e8b3d1` | `a6e2b4b7b4d2e298b88cffd883aeccd5f879a44246aa00311202889196e8b3d1` | identique |
| `textures/item/food/kimchi.png` | `531eda197dd662c629fd1f5d07602afa46106095059d0ad2c316c75852bca110` | `531eda197dd662c629fd1f5d07602afa46106095059d0ad2c316c75852bca110` | identique |
| `textures/item/food/large_empty_bottle.png` | `283c0b10d625a4d831d8e4dc19701ba30ff830e8c8d229b93e55d183c5d896c6` | `283c0b10d625a4d831d8e4dc19701ba30ff830e8c8d229b93e55d183c5d896c6` | identique |
| `textures/item/food/large_milk_bottle.png` | `36d5d1214bf4c1694eab7effc7a7574f002d80668dd8b6129e8c490c9de20cc7` | `36d5d1214bf4c1694eab7effc7a7574f002d80668dd8b6129e8c490c9de20cc7` | identique |
| `textures/item/food/large_soy_milk_bottle.png` | `2ddd3a39731a6e3a626c38e683ec6a3689f339d03863fa0388bb63c0340dedfc` | `2ddd3a39731a6e3a626c38e683ec6a3689f339d03863fa0388bb63c0340dedfc` | identique |
| `textures/item/food/large_water_bottle.png` | `7cf82167be295b8c88d6a1c6b23ef1806e6c980e9e8deaf86d2c2404277541ec` | `7cf82167be295b8c88d6a1c6b23ef1806e6c980e9e8deaf86d2c2404277541ec` | identique |
| `textures/item/food/manchet_bread.png` | `2a229575fbc951026711c81b6f3164ca8cc580438b6f9253a8387ea7cc867723` | `2a229575fbc951026711c81b6f3164ca8cc580438b6f9253a8387ea7cc867723` | identique |
| `textures/item/food/manchet_dough.png` | `8590535ade75af3a2335958ec9cde41692c3d9e8e3c347b31324fbe49808717a` | `8590535ade75af3a2335958ec9cde41692c3d9e8e3c347b31324fbe49808717a` | identique |
| `textures/item/food/meat_ravioli.png` | `3b980ff4dad7ebb728be69b75d4e348b89ac8a86601122380a3a3ac1e8fb1054` | `3b980ff4dad7ebb728be69b75d4e348b89ac8a86601122380a3a3ac1e8fb1054` | identique |
| `textures/item/food/mint_jelly.png` | `ad8dfaacfe6c0ba12be5523e647fc7c579dfb123a68d5a15c9d9c88f6d8fef3b` | `ad8dfaacfe6c0ba12be5523e647fc7c579dfb123a68d5a15c9d9c88f6d8fef3b` | identique |
| `textures/item/food/mint_tea.png` | `8c59280f92efb22874a1cb9080e8ca4ac99d9af6f737513ff7c9bbb52291b971` | `8c59280f92efb22874a1cb9080e8ca4ac99d9af6f737513ff7c9bbb52291b971` | identique |
| `textures/item/food/muffin.png` | `12c564ed5cd8bc3e8f432676d2cea9cc2b5953e2e2fd8d68879441b09ac533f7` | `12c564ed5cd8bc3e8f432676d2cea9cc2b5953e2e2fd8d68879441b09ac533f7` | identique |
| `textures/item/food/muffin_dough.png` | `f9b86eb3e8fe71955140a197ab15570d540af30a09febe81ea25dd9ed61b536b` | `f9b86eb3e8fe71955140a197ab15570d540af30a09febe81ea25dd9ed61b536b` | identique |
| `textures/item/food/mutton_dinner.png` | `74063d302367ac1b8acf9dfd3ceed0738bc5fb6bc9ecd54c7e8b93c6f2f6b62e` | `74063d302367ac1b8acf9dfd3ceed0738bc5fb6bc9ecd54c7e8b93c6f2f6b62e` | identique |
| `textures/item/food/pasta_plain.png` | `fe75651ebd181de8595783852c94240111870edf8d44e6c58c51fea3a56e196e` | `fe75651ebd181de8595783852c94240111870edf8d44e6c58c51fea3a56e196e` | identique |
| `textures/item/food/pasta_tomato.png` | `54d40a5c228e0ebb24680380773fc38325ba1bd3e2e6e05e15a0d9085726c6e0` | `54d40a5c228e0ebb24680380773fc38325ba1bd3e2e6e05e15a0d9085726c6e0` | identique |
| `textures/item/food/pea_soup.png` | `7760d9e5c7a2fb2c38cae9ee69e9bd40abf39bcb05ab5cb505273f39aac6eb9b` | `7760d9e5c7a2fb2c38cae9ee69e9bd40abf39bcb05ab5cb505273f39aac6eb9b` | identique |
| `textures/item/crops/durum.png` | `a67a72b3a9f0c30f313ec4914ba9e5da70a23292efaa10842f34115c52b77ba7` | `a67a72b3a9f0c30f313ec4914ba9e5da70a23292efaa10842f34115c52b77ba7` | identique |
| `textures/item/crops/eggplant.png` | `e42ec907641230e8799587cfedf686b6c16dc15ebc2ede802bc307ddffd55d88` | `e42ec907641230e8799587cfedf686b6c16dc15ebc2ede802bc307ddffd55d88` | identique |
| `textures/item/crops/garlic.png` | `5116d538649e385bf8cb7c0d11201f3219a1d775bde5eb234f613c87bf8c932e` | `5116d538649e385bf8cb7c0d11201f3219a1d775bde5eb234f613c87bf8c932e` | identique |
| `textures/item/crops/mint.png` | `1a7347be862392b4ede156db8f8b19aa1f758e13927b7e14d3c832a75d01c632` | `1a7347be862392b4ede156db8f8b19aa1f758e13927b7e14d3c832a75d01c632` | identique |
| `textures/item/crops/nether_pepper.png` | `4e546415e92d7a237c9bee30640e8fefc3e24d689089db5ab38729d8b058c5fc` | `4e546415e92d7a237c9bee30640e8fefc3e24d689089db5ab38729d8b058c5fc` | identique |
| `textures/item/crops/onion.png` | `d4514f4f249de83349f648bb64048766464262396a08bb6014d2ad8b7fffe23a` | `d4514f4f249de83349f648bb64048766464262396a08bb6014d2ad8b7fffe23a` | identique |
| `textures/item/crops/peas.png` | `794c03b8bd5ecc33fd770e150b1937d431ebe9aa2417a7af03b91aa81bd24298` | `794c03b8bd5ecc33fd770e150b1937d431ebe9aa2417a7af03b91aa81bd24298` | identique |
| `textures/block/blockalchemist.png` | `85ecb8950a46afd55acfe9c63e2b8108587c83b9cc9bf03a88041a76dc3ade9e` | `85ecb8950a46afd55acfe9c63e2b8108587c83b9cc9bf03a88041a76dc3ade9e` | identique |
| `textures/block/blockhutbuilder.png` | `-` | `787256b815f3ee6c9f41310f4e61917e99b2a0e73df28a4387ebc3b497abd730` | **absente de la source** |
| `textures/block/cloth-diamond.png` | `becebd65302e1a8c558130f0a766a5d36b6d426be6f8ac69161b147dcdcf8d36` | `becebd65302e1a8c558130f0a766a5d36b6d426be6f8ac69161b147dcdcf8d36` | identique |
| `textures/block/cloth.png` | `6e43e3c18debdd4f63ede04e256ecb52240ad875898ace48216e8772b12a8bb5` | `6e43e3c18debdd4f63ede04e256ecb52240ad875898ace48216e8772b12a8bb5` | identique |
| `textures/block/farmland.png` | `a034cc99ce29801b43d8da93467b20aec9f0011fae97873c0b033da585aedce4` | `a034cc99ce29801b43d8da93467b20aec9f0011fae97873c0b033da585aedce4` | identique |
| `textures/block/farmland_moist.png` | `b6d7aee6ba497c36dfacbe1488d53256f032483045c90d968e059cbc7c8c1799` | `b6d7aee6ba497c36dfacbe1488d53256f032483045c90d968e059cbc7c8c1799` | identique |
| `textures/block/fisher_net.png` | `145e4aec9846c19ef0a0c9c55e3d51a421fc7fd6d98e54a2acd94dd0ac0d3662` | `145e4aec9846c19ef0a0c9c55e3d51a421fc7fd6d98e54a2acd94dd0ac0d3662` | identique |
| `textures/block/miniature.png` | `62fc4d6d33e6672b2587543f3be348ac3a4b017db62bfffde50570d30891dffe` | `62fc4d6d33e6672b2587543f3be348ac3a4b017db62bfffde50570d30891dffe` | identique |
| `textures/block/plate.png` | `3c41e48cc7021c1462079cd923db08bf36f9fa4e1ec2678d233981757bfc96aa` | `3c41e48cc7021c1462079cd923db08bf36f9fa4e1ec2678d233981757bfc96aa` | identique |
| `textures/block/postbox.png` | `8d43543b010dbd1c312e74eb1bb09a99d25d48d2fa6b64ac1b32eb392867e7dc` | `8d43543b010dbd1c312e74eb1bb09a99d25d48d2fa6b64ac1b32eb392867e7dc` | identique |
| `textures/block/sack-small.png` | `462ceac911467e7e460d8a0dd285b845b221f51e76e029163657b827d8bb472d` | `462ceac911467e7e460d8a0dd285b845b221f51e76e029163657b827d8bb472d` | identique |
| `textures/block/stash.png` | `aa8891b0e46ebb552c97cd5a3fc00b9d7a9b598efaeacba1544ffae4d3d42cb6` | `aa8891b0e46ebb552c97cd5a3fc00b9d7a9b598efaeacba1544ffae4d3d42cb6` | identique |
| `textures/block/tables_herders.png` | `a168bf3f882f8588cee852ffe0eb5833087d71c86b4b0b638b6d93251e395dd2` | `a168bf3f882f8588cee852ffe0eb5833087d71c86b4b0b638b6d93251e395dd2` | identique |
| `textures/block/books/barrackstextures.png` | `1d5e98519aad8a2249c4b9386774248410c8da64ae6974c40153252b1df90a47` | `1d5e98519aad8a2249c4b9386774248410c8da64ae6974c40153252b1df90a47` | identique |
| `textures/block/books/blueprint.png` | `7c6fbca36850fb26b0985a8c265b52f00dc46630cc339c6cb8e0edf36779e8eb` | `7c6fbca36850fb26b0985a8c265b52f00dc46630cc339c6cb8e0edf36779e8eb` | identique |
| `textures/block/books/booktexture_blue.png` | `862764f1d39617519bc76253aef498767547f090b74bfeadcfcd3f8266e6c3a8` | `862764f1d39617519bc76253aef498767547f090b74bfeadcfcd3f8266e6c3a8` | identique |
| `textures/block/books/booktexture_brown.png` | `c2852f7507f0827196920ac7629217a65909841fbfe369698cff0fd46cd89b2f` | `c2852f7507f0827196920ac7629217a65909841fbfe369698cff0fd46cd89b2f` | identique |
| `textures/block/books/booktexture_cyan.png` | `023f92ca9fa6fde34540a953a34df9f76882edffa992cbee0882b1fd159fc7cd` | `023f92ca9fa6fde34540a953a34df9f76882edffa992cbee0882b1fd159fc7cd` | identique |
| `textures/block/books/booktexture_green.png` | `5e4ba98bc253efa4b3752e0fe7d392a88426d004ac066413b72f744943d12932` | `5e4ba98bc253efa4b3752e0fe7d392a88426d004ac066413b72f744943d12932` | identique |
| `textures/block/books/booktexture_lime.png` | `fdf5b9aec1cc5035e17609fb7c2f700cd5de3080ff41c67bb2ba4720c7230f6d` | `fdf5b9aec1cc5035e17609fb7c2f700cd5de3080ff41c67bb2ba4720c7230f6d` | identique |
| `textures/block/books/booktexture_purple.png` | `7e040e3f060fd22f1f94bb04d414a3441586a7c7feb686cbe4c56b53e4e0d2d3` | `7e040e3f060fd22f1f94bb04d414a3441586a7c7feb686cbe4c56b53e4e0d2d3` | identique |
| `textures/block/books/booktexture_red.png` | `0f5743711606e51f32c5f09443a4e15401ee37a9ad7bb709cfa7cdf48e0caaab` | `0f5743711606e51f32c5f09443a4e15401ee37a9ad7bb709cfa7cdf48e0caaab` | identique |
| `textures/block/books/booktexture_yellow.png` | `7fdfc28346c94e47c47bceec2bc18a04e88837a1e287036be1346b1cced07852` | `7fdfc28346c94e47c47bceec2bc18a04e88837a1e287036be1346b1cced07852` | identique |
| `textures/block/books/guardpaper.png` | `e9c43ecafabf8c0c73b907506f5959ca321bce9a711161641cb32d7e304f12ff` | `e9c43ecafabf8c0c73b907506f5959ca321bce9a711161641cb32d7e304f12ff` | identique |
| `textures/block/books/map1.png` | `99e3cea9eccb59be5e29b2f6c90c528149899845ed7beb8320f6411f5a7fe644` | `99e3cea9eccb59be5e29b2f6c90c528149899845ed7beb8320f6411f5a7fe644` | identique |
| `textures/block/books/miners_hut_map.png` | `e9ee48dc49cdc8a4a77de0bca7a7695b0704578bc5fd04af63ef597e0c1f3073` | `e9ee48dc49cdc8a4a77de0bca7a7695b0704578bc5fd04af63ef597e0c1f3073` | identique |
| `textures/block/books/paper_1.png` | `e97083c53d10f0387c968aa4ed55f265223bf600a3337a448b7c2f798f3dff6a` | `e97083c53d10f0387c968aa4ed55f265223bf600a3337a448b7c2f798f3dff6a` | identique |
| `textures/block/books/paper_2.png` | `62df6cb25ef1f062c65a3f4ab4b985f2b5ce3193b9d714c764ab709aa26d6c65` | `62df6cb25ef1f062c65a3f4ab4b985f2b5ce3193b9d714c764ab709aa26d6c65` | identique |
| `textures/block/books/paper_3.png` | `8eb01b60c981ea375f3f20e8d834a72cfe0a552fd1391b9c0d54cb86d90fa3ac` | `8eb01b60c981ea375f3f20e8d834a72cfe0a552fd1391b9c0d54cb86d90fa3ac` | identique |
| `textures/block/books/paper_anvil.png` | `29dd4c03563858cb97b61ce2cd08831a5be27ae99a22191f6adb77de5ef1a1d2` | `29dd4c03563858cb97b61ce2cd08831a5be27ae99a22191f6adb77de5ef1a1d2` | identique |
| `textures/block/books/paper_graveyard.png` | `fefa910b3c4ea7ccbcd4d06a157fbbba762536aac0fbbfe4a3f4ee59c316b873` | `fefa910b3c4ea7ccbcd4d06a157fbbba762536aac0fbbfe4a3f4ee59c316b873` | identique |
| `textures/block/books/sketchbook_1.png` | `86a06a5166068f14b9c0e23385d7e7d97ab44d1c42b73dd70e9bcfdbbb9e0b59` | `86a06a5166068f14b9c0e23385d7e7d97ab44d1c42b73dd70e9bcfdbbb9e0b59` | identique |
| `textures/block/books/sketchbook_3.png` | `97ca5cde75cea04844d88109b96571d17bea214d80361e612074fed09c85efd6` | `97ca5cde75cea04844d88109b96571d17bea214d80361e612074fed09c85efd6` | identique |
| `textures/block/waypoints/waypoints.png` | `8e0a8a7989f4ca7b6ba4d714d5ac2c1bd2abe6865d8a9bb61a3852cafc25c66c` | `8e0a8a7989f4ca7b6ba4d714d5ac2c1bd2abe6865d8a9bb61a3852cafc25c66c` | identique |
| `textures/block/liquid/liq1.png` | `4843fc32f344491de9243e867320452063b756ee51b3f13894707684a870c2fb` | `4843fc32f344491de9243e867320452063b756ee51b3f13894707684a870c2fb` | identique |
| `textures/block/liquid/liq2.png` | `6d4381d66e8b1a14959cc4858d0db35a258872cf2412dbd00cd0177fcd9fc710` | `6d4381d66e8b1a14959cc4858d0db35a258872cf2412dbd00cd0177fcd9fc710` | identique |
| `textures/block/liquid/liq3.png` | `f1f1613d2f7f709d2cd26b9c63454629ae3b28055c2e126a7fb6bfc9af20bf3c` | `f1f1613d2f7f709d2cd26b9c63454629ae3b28055c2e126a7fb6bfc9af20bf3c` | identique |
| `textures/block/liquid/liq4.png` | `a511108cf008018013d2ae9881c0fd4ddc71e33e871972d48e981ca6674f1295` | `a511108cf008018013d2ae9881c0fd4ddc71e33e871972d48e981ca6674f1295` | identique |
| `textures/block/liquid/potionwater_still.png` | `7dc3736bed98e40569a73985e14720feac1633a732018a199bb96a73c8cb5523` | `7dc3736bed98e40569a73985e14720feac1633a732018a199bb96a73c8cb5523` | identique |
| `textures/block/crops/nether_pepper/stage0.png` | `a347529a7a400d0229c2ea97c4df7e8dfaab57441ce2a2e3389285d811a967e0` | `a347529a7a400d0229c2ea97c4df7e8dfaab57441ce2a2e3389285d811a967e0` | identique |
| `textures/block/crops/nether_pepper/stage1.png` | `5f2b1caa73492338a3fc8e7e52119970d82b88b8fd95ae99595358efab4e2e52` | `5f2b1caa73492338a3fc8e7e52119970d82b88b8fd95ae99595358efab4e2e52` | identique |
| `textures/block/crops/nether_pepper/stage2.png` | `de1f86b50d8b38dc6b7326749b374ab8d4e2ef965d0a6919292d5a36db265636` | `de1f86b50d8b38dc6b7326749b374ab8d4e2ef965d0a6919292d5a36db265636` | identique |
| `textures/block/crops/nether_pepper/stage3.png` | `972031f21e7b136e4cb17bd07f7694cb9990628aec24b834ebb160999e353990` | `972031f21e7b136e4cb17bd07f7694cb9990628aec24b834ebb160999e353990` | identique |
| `textures/block/crops/nether_pepper/stage4.png` | `bcf4874f4d1f48a9361788c25d6cf12a25425e63a70005197be601363ae3337f` | `bcf4874f4d1f48a9361788c25d6cf12a25425e63a70005197be601363ae3337f` | identique |
| `textures/block/crops/nether_pepper/stage5.png` | `cd26161d0114f118f7c170dd2b721046498fcb1303a9cf4efed1e1ace43b8f47` | `cd26161d0114f118f7c170dd2b721046498fcb1303a9cf4efed1e1ace43b8f47` | identique |
| `textures/block/crops/nether_pepper/stage6.png` | `c326af089e213df918bfe9a4230e40365eb3a77151149f1d830ed3fde49d5ac3` | `c326af089e213df918bfe9a4230e40365eb3a77151149f1d830ed3fde49d5ac3` | identique |
| `textures/block/crops/eggplant/stage0.png` | `77c0ff55ef18ed34d3da1f9caffd5506633bfa943c3c7acd02616472715cae53` | `77c0ff55ef18ed34d3da1f9caffd5506633bfa943c3c7acd02616472715cae53` | identique |
| `textures/block/crops/eggplant/stage1.png` | `afb703c898898dcbef801af24646290ed644e582316359cbe90a113815651d35` | `afb703c898898dcbef801af24646290ed644e582316359cbe90a113815651d35` | identique |
| `textures/block/crops/eggplant/stage2.png` | `daf501c41940f0fada4c3256257037201d1a26bff3bd7dc287db1c7b78c3d534` | `daf501c41940f0fada4c3256257037201d1a26bff3bd7dc287db1c7b78c3d534` | identique |
| `textures/block/crops/eggplant/stage3.png` | `7270cf651650d58b686334482cd62e1013488d93446b2113e53ef2676eee1909` | `7270cf651650d58b686334482cd62e1013488d93446b2113e53ef2676eee1909` | identique |
| `textures/block/crops/eggplant/stage4.png` | `ced320964a3b36270ed68e0972f8f232627fae67530cf2b7b1b122e0bd2252bc` | `ced320964a3b36270ed68e0972f8f232627fae67530cf2b7b1b122e0bd2252bc` | identique |
| `textures/block/crops/eggplant/stage5.png` | `16fed7c200a21cb469969e4f36a048a67f154de9617f6fdf2976ec5db6e11b9f` | `16fed7c200a21cb469969e4f36a048a67f154de9617f6fdf2976ec5db6e11b9f` | identique |
| `textures/block/crops/eggplant/stage6.png` | `1d67ce01a2e24bf15f9f127b6ef5df4bd736dd2b8d563056d31d004b1bbc9c11` | `1d67ce01a2e24bf15f9f127b6ef5df4bd736dd2b8d563056d31d004b1bbc9c11` | identique |
| `textures/block/crops/peas/stage0.png` | `20ada40f569e26aad9b29b4be9d0f8edde691325940ff8e38459ad5ce1471a4a` | `20ada40f569e26aad9b29b4be9d0f8edde691325940ff8e38459ad5ce1471a4a` | identique |
| `textures/block/crops/peas/stage1.png` | `9a82d1e1b9d5f17c332cfafc76f5a2b2a7b33d2f45031a0d866270c276a8edf0` | `9a82d1e1b9d5f17c332cfafc76f5a2b2a7b33d2f45031a0d866270c276a8edf0` | identique |
| `textures/block/crops/peas/stage2.png` | `ac237e21f21f7dc6d34427be04e610b849a96b69ecabdee38253f944058e7faa` | `ac237e21f21f7dc6d34427be04e610b849a96b69ecabdee38253f944058e7faa` | identique |
| `textures/block/crops/peas/stage3.png` | `8dada7b762ec46ada79edfbb3c79842681297abfd68d557952d29a23fff72bb6` | `8dada7b762ec46ada79edfbb3c79842681297abfd68d557952d29a23fff72bb6` | identique |
| `textures/block/crops/peas/stage4.png` | `213891b4b2fed0ed93b3bbe39c327bf8ce4472644dc11a25ccf7e0e87a4cc875` | `213891b4b2fed0ed93b3bbe39c327bf8ce4472644dc11a25ccf7e0e87a4cc875` | identique |
| `textures/block/crops/peas/stage5.png` | `b9b430ebb70f0b0e1ac64fce0328bdf1f6771f091a4482bf4d4dab0c07ceb4d2` | `b9b430ebb70f0b0e1ac64fce0328bdf1f6771f091a4482bf4d4dab0c07ceb4d2` | identique |
| `textures/block/crops/peas/stage6.png` | `263bcd1142733ce4427d60ed26a6bab7f5a768943894f8783ae5f204b42d9b39` | `263bcd1142733ce4427d60ed26a6bab7f5a768943894f8783ae5f204b42d9b39` | identique |
| `textures/block/crops/onion/stage0.png` | `153f3a1e1b0d60925f55e5537e7bf071b4433c8c9c8f60fa408707b99620b083` | `153f3a1e1b0d60925f55e5537e7bf071b4433c8c9c8f60fa408707b99620b083` | identique |
| `textures/block/crops/onion/stage1.png` | `63037637cd4a57e6ab8c5168909a729190937c91d13eb17340ee798d5f627246` | `63037637cd4a57e6ab8c5168909a729190937c91d13eb17340ee798d5f627246` | identique |
| `textures/block/crops/onion/stage2.png` | `5d35f540b75438bb7f06a17b357edabdbbd41987a14441260874e3b0ff5956eb` | `5d35f540b75438bb7f06a17b357edabdbbd41987a14441260874e3b0ff5956eb` | identique |
| `textures/block/crops/onion/stage3.png` | `c45c87a0b2fecc8d26160a8268818c70849e2704a23e3d7928c5a5d78e3cc38b` | `c45c87a0b2fecc8d26160a8268818c70849e2704a23e3d7928c5a5d78e3cc38b` | identique |
| `textures/block/crops/onion/stage4.png` | `e30c815c7debc12e9efac60bfc11e649c4ef18c71aec6af0b2da01f58fe2d576` | `e30c815c7debc12e9efac60bfc11e649c4ef18c71aec6af0b2da01f58fe2d576` | identique |
| `textures/block/crops/onion/stage5.png` | `c3fb3073a1d36cb17fa3fe7f3031a0460d1aafb8f0be375781ad005aa5f5638b` | `c3fb3073a1d36cb17fa3fe7f3031a0460d1aafb8f0be375781ad005aa5f5638b` | identique |
| `textures/block/crops/onion/stage6.png` | `abd3f1312a87de584386bca63351b997513fa137c804566662e8a7637a3da375` | `abd3f1312a87de584386bca63351b997513fa137c804566662e8a7637a3da375` | identique |
| `textures/block/crops/mint/stage0.png` | `05b856e3c9ae12169ab4c5377356f7368c887d0c9aaff09e6e420eb61516096f` | `05b856e3c9ae12169ab4c5377356f7368c887d0c9aaff09e6e420eb61516096f` | identique |
| `textures/block/crops/mint/stage1.png` | `dd00a13e541586a6f4bad8d4e7ff075471f08d042c21869daae431ddd000da9e` | `dd00a13e541586a6f4bad8d4e7ff075471f08d042c21869daae431ddd000da9e` | identique |
| `textures/block/crops/mint/stage2.png` | `04598f26dd53583970978b7415641a797df3a917c696a4ee6d638636d3846f37` | `04598f26dd53583970978b7415641a797df3a917c696a4ee6d638636d3846f37` | identique |
| `textures/block/crops/mint/stage3.png` | `9c5aed6fe88e147e515e0d5644d945d2714960b6db4c9e18756ce262f8ec75e9` | `9c5aed6fe88e147e515e0d5644d945d2714960b6db4c9e18756ce262f8ec75e9` | identique |
| `textures/block/crops/mint/stage4.png` | `613f969a603137ff3058bf788cca2b7680e69bfff9804ea7c5d2fb948a2e1d62` | `613f969a603137ff3058bf788cca2b7680e69bfff9804ea7c5d2fb948a2e1d62` | identique |
| `textures/block/crops/mint/stage5.png` | `d9f2db184c3cab13d6448e1438aff8f14849c65b610cb63880e7d3cc8c5bbdf9` | `d9f2db184c3cab13d6448e1438aff8f14849c65b610cb63880e7d3cc8c5bbdf9` | identique |
| `textures/block/crops/mint/stage6.png` | `26c92511b2c9f570a928fdca1a922330c3ee7e036527c8087722bcb318fc3f3e` | `26c92511b2c9f570a928fdca1a922330c3ee7e036527c8087722bcb318fc3f3e` | identique |
| `textures/block/crops/durum/stage0.png` | `f28a61fbc157bc6f9a32aca6706c49a16047f1083e46468e7d8d0f296e29e8d5` | `f28a61fbc157bc6f9a32aca6706c49a16047f1083e46468e7d8d0f296e29e8d5` | identique |
| `textures/block/crops/durum/stage1.png` | `580888a75f15f678bcd6188406d01c03b53b8ea75afe97472d9bd81a55f414a8` | `580888a75f15f678bcd6188406d01c03b53b8ea75afe97472d9bd81a55f414a8` | identique |
| `textures/block/crops/durum/stage2.png` | `ba5aa9f23f77f5d153f090791f7154ad6f7af3efa6236108be0007a04c0f3bfd` | `ba5aa9f23f77f5d153f090791f7154ad6f7af3efa6236108be0007a04c0f3bfd` | identique |
| `textures/block/crops/durum/stage3.png` | `6f4137efe4348b72267272700561aaa646248953b619c46510d067fc1e2892fb` | `6f4137efe4348b72267272700561aaa646248953b619c46510d067fc1e2892fb` | identique |
| `textures/block/crops/durum/stage4.png` | `14b95051dd94440b9cfd48281953d5a28d910506a5f78384619a8ee60b32ce4a` | `14b95051dd94440b9cfd48281953d5a28d910506a5f78384619a8ee60b32ce4a` | identique |
| `textures/block/crops/durum/stage5.png` | `870badadc8d21ed47feb7a1fd9831b6039b75ad98948bb9be7ac8747e7f490a9` | `870badadc8d21ed47feb7a1fd9831b6039b75ad98948bb9be7ac8747e7f490a9` | identique |
| `textures/block/crops/durum/stage6.png` | `7027861883a5db8b8e956c740a34dfb256a2fd4b8dc9735ce3f607be98457fd2` | `7027861883a5db8b8e956c740a34dfb256a2fd4b8dc9735ce3f607be98457fd2` | identique |
| `textures/block/crops/garlic/stage0.png` | `22d9143adb841a616504439347c1ce2dcefde59f7d0a74a615bd3c7145a0f328` | `22d9143adb841a616504439347c1ce2dcefde59f7d0a74a615bd3c7145a0f328` | identique |
| `textures/block/crops/garlic/stage1.png` | `5b86a58855d01f92f50c8625130562b5bc787e05d89eb7cac80510afc06b5284` | `5b86a58855d01f92f50c8625130562b5bc787e05d89eb7cac80510afc06b5284` | identique |
| `textures/block/crops/garlic/stage2.png` | `082e2b2cb4ee06562fe0e01b02a05b1d77d34da37522e397489d51e0737cd079` | `082e2b2cb4ee06562fe0e01b02a05b1d77d34da37522e397489d51e0737cd079` | identique |
| `textures/block/crops/garlic/stage3.png` | `135f9f226abdfb38225602bd68711253f67390b2727f901a66226bcd690e875c` | `135f9f226abdfb38225602bd68711253f67390b2727f901a66226bcd690e875c` | identique |
| `textures/block/crops/garlic/stage4.png` | `00e6992158c7040da4e6969393c33e224806613abdf0e0845fdb08dcc7dc5731` | `00e6992158c7040da4e6969393c33e224806613abdf0e0845fdb08dcc7dc5731` | identique |
| `textures/block/crops/garlic/stage5.png` | `03a51e69ba3ae8cc4e41914bb73c6578ed7879c7dec1ac69e90534abd85d79b7` | `03a51e69ba3ae8cc4e41914bb73c6578ed7879c7dec1ac69e90534abd85d79b7` | identique |
| `textures/block/crops/garlic/stage6.png` | `e8fcde7fb624d71d129cbd13cbbf8c4bb96d3efd8ef1aac010f2ef7097dabaf4` | `e8fcde7fb624d71d129cbd13cbbf8c4bb96d3efd8ef1aac010f2ef7097dabaf4` | identique |

## 6. Ce qui n'a pas pu être établi, et les prémisses du brief qui sont fausses

### 6.1 Résistance aux explosions infinie — champ omis
`AbstractColonyBlock.java:75` et `BlockMinecoloniesRack.java:76` donnent
`RESISTANCE = Float.POSITIVE_INFINITY`. Le champ `explosion_resistance` est un `f32` en JSON, qui
n'a pas d'infini. J'ai **omis** le champ plutôt que d'écrire `3.4e38` ou `1e38` : c'est une valeur
inventée. Conséquence assumée : les 26 blocs concernés (22 huttes + `mediumquarry` + l'étagère +
`blockpostbox` + `blockstash`) prennent la résistance du template `minecraft:crafting_table` (6.0) au
lieu de l'infini, donc une explosion peut les casser là où le Java ne le permet pas. À trancher au
niveau du chargeur (valeur sentinelle) ou du template ; je n'ai pas choisi à la place du port.

### 6.2 `forge:composite` renommé en `neoforge:composite` (9 modèles)
`blockhutlumberjack`, `blockhutminer`, `blockhutnetherworker`, `blockhutrabbithutch`,
`blockhutschool`, `blockhutshepherd`, `blockhutstonesmeltery`, `blockhutswineherder`,
`blockhutuniversity` portent `"loader": "forge:composite"` (nom Forge 1.20.1). Horizon connaît ce
chargeur sous le nom 26.3 `neoforge:composite` (`crates/horizon-assets/src/bake.rs:560`, et le test
`own_loader_wins_and_unknown_loader_adds_nothing` : un chargeur inconnu n'ajoute rien, le modèle ne
rend rien). Le renommage est le **seul** octet changé — c'est aussi la seule raison pour laquelle
neuf empreintes source ≠ copie, et la différence est ce mot-là :

```
$ diff minecolonies-src/.../models/block/blockhutlumberjack.json \
       port-minecolonies/assets/minecolonies/models/block/blockhutlumberjack.json
-	"loader": "forge:composite",
+	"loader": "neoforge:composite",
```

Les huit autres modèles composites donnent exactement le même diff d'une ligne (vérifié un par un,
`cmp` : première différence au caractère 104, ligne 5).

### 6.3 Étagère : chargeur `domum_ornamentum:materially_textured` retiré (3 modèles réécrits)
Six des neuf modèles de `blockminecoloniesrack` sont des enveloppes vides :
`{"parent":"minecolonies:block/rack/<x>","loader":"domum_ornamentum:materially_textured"}`.
Ce chargeur vient du mod Domum Ornamentum ; il n'existe nulle part dans Horizon (recherche
`materially_textured` dans `crates/` : aucun résultat). Les trois racines
(`blockrackemptydouble`, `blockrackfull`, `blockrackfulldouble`) sont donc réécrites en
`{"parent": "minecolonies:block/rack/<x>"}`, la géométrie `models/block/rack/*.json` étant copiée
verbatim ; `blockrackfull_1/_2` et `blockrackfulldouble_1/_2` héritent de ce parent sans changement.
**Perdu** : la substitution de matériaux de Domum (l'étagère garde les textures bois/pierre écrites
dans la géométrie au lieu de prendre celles choisies par le joueur). Sans ce retrait, l'étagère
aurait été invisible.

### 6.4 Prémisse fausse : l'exemple « déjà accepté » `blockhutbuilder` n'est pas fidèle
Le brief demande de reproduire la forme des trois exemples acceptés. J'ai reproduit leur **forme**
(structure des fichiers, clés, `{"model":{"type":"minecraft:model",…}}`), pas leurs **valeurs**, parce
que deux d'entre elles sont fabriquées :

- `assets/minecolonies/textures/block/blockhutbuilder.png` fait **130 octets, 16×16** — une couleur
  unie. Or la source Java **n'a aucun `textures/block/blockhutbuilder.png`** : sur les 19 textures de
  bloc du mod, aucune ne porte le nom d'une hutte. Une texture de hutte n'existe pas.
- `assets/minecolonies/models/block/blockhutbuilder.json` est un `{"parent":"minecraft:block/cube_all"}`,
  alors que la source est un modèle Blockbench de **15 éléments** avec des textures vanilla.

Une hutte MineColonies se dessine avec des textures **vanilla** (`block/oak_planks`,
`block/stripped_oak_log`, `block/bookshelf`, …) plus quelques textures du mod (`block/books/*`,
`block/postbox`, `block/stash`, `block/tables_herders`, `block/blockalchemist`, `block/liquid/liq1`).
C'est ce que j'ai fait : modèles copiés verbatim, textures du mod copiées à l'identique (§5), aucune
texture dessinée. Le modèle du `blockhutbuilder` du port reste donc un cube uni : hors de mon lot,
mais c'est un défaut réel du port, pas un modèle à imiter.

### 6.5 Transformations d'item non reprises
La source a un `models/item/<n>.json` par bloc, avec des `display` (main, GUI, sol, tête, cadres)
réglés à la main. En 26.3 ces transformations ne sont plus lues dans `models/item` mais dans la
définition d'item (`transformation`, `crates/horizon-assets/src/item_model.rs:328-353`), et la
conversion degrés → quaternion + matrice n'est pas vérifiable sans charger le jeu. Les 28
`items/<n>.json` pointent donc directement sur le modèle de bloc (comme `blockhutbuilder` et
`farmland` déjà dans le port) : l'item s'affiche, avec les transformations par défaut. Les 28
`models/item/*.json` de la source n'ont **pas** été copiés : ils seraient des fichiers morts.

### 6.6 Tables de butin : présentes, et converties de la forme 1.20.1 à la forme 26.3
Les 28 tables existaient déjà dans `data/minecolonies/loot_table/blocks/` et étaient **identiques
octet pour octet** à `src/datagen/generated/minecolonies/data/minecolonies/loot_tables/blocks/`
(SHA-256 comparés). Mais `verifier.py` signalait sur **les 146 tables du port** — y compris
`blockhutbuilder` déjà accepté — deux erreurs de forme 26.3 :

- `pools[].entries[].functions[].function` là où le moteur lit `type` ;
- `pools[].conditions[].condition` là où le moteur lit `type`.

Le datagen 1.20.1 écrit `function`/`condition`, Horizon lit `type` : la condition vaudrait faux, le
pool serait sauté sans un mot, et casser un de ces blocs ne lâcherait rien. Le correctif est
mécanique (29 `condition` et 24 `function` renommés sur mes 28 tables) et `verifier.py` ne rend plus
**aucune erreur** sur mes 28 fichiers. La même conversion est en cours chez les autres agents de
contenu : au moment d'écrire, **24 des 83 tables de blocs du port** restent encore dans la forme
1.20.1 — hors de mon lot, à finir une fois pour tout le port.

Reste un **avertissement** que je ne peux pas lever depuis le contenu : les 24 tables qui portent
`minecraft:copy_name` (l'objet garde le nom du bloc, la hutte garde son nom de colonie) sont
traversées sans effet — le moteur ne traite pas encore cette fonction. La table est correcte, c'est
le moteur qui manque.

### 6.7 Classe de bloc non exprimable par `template`
`template` apporte la classe de comportement. Les huttes descendent de `HorizontalDirectionalBlock`
(`AbstractColonyBlock.java:65`), l'étagère aussi. `minecraft:crafting_table` est un `Block` simple :
les **états** sont donc déclarés à la main (`facing`, `variant`, `mirror`), mais le comportement
« orienté » (rotation à la pose par le joueur, `rotate`/`mirror` vanilla) n'est pas hérité. Le port
avait déjà ce compromis pour `blockhutbuilder` ; il n'est pas résolu ici.

### 6.8 Langue : la règle 7 repose sur des fichiers qui n'existent pas dans la source
Il n'y a **ni** `assets/minecolonies/lang/en_us.json` **ni** `fr_fr.json` dans la source Java : le
seul fichier versionné est `manual_en_us.json` (3 072 lignes), d'où viennent les 28 valeurs anglaises
de `LANG_content_blocs_b.json` ; les `en_us.json`/`fr_fr.json` du mod sont produits par datagen. Et
**aucune traduction française n'est dans le dépôt** : les traductions vivent sur Crowdin
(`crowdin.yml`). La section `fr_fr` est donc **vide**, avec la raison écrite dans le fichier. Je n'ai
inventé aucune traduction.

### 6.9 Ce qui est vérifié, et comment
Aucune compilation, aucun chargement en jeu (interdit par le brief). Ce qui est vérifié l'est par
lecture du chargeur et par recoupement de fichiers :

- forme des fichiers de contenu : `crates/horizon-mod-package/src/content.rs:270-330`
  (`check_selection`), et `docs/modpacks.md:200-245` pour `shapes`/`default_state` ;
- sélection d'une forme par une propriété **déclarée** (`shapes.properties: ["facing"]`) :
  `crates/horizon-client/src/mod_content.rs:610-663` — la valeur est cherchée d'abord dans les
  combinaisons déclarées, puis dans les propriétés du template, donc une propriété déclarée marche ;
  chaque tuple doit être couvert (aucun `default` nécessaire quand les 4 valeurs le sont) ;
- chargeur composite : `crates/horizon-assets/src/bake.rs:527-635` ;
- résolution des modèles, parents et textures : script de contrôle, **37 modèles, 0 problème**
  (chaque `parent` `minecolonies:` existe, chaque texture `minecolonies:` existe, chaque blockstate
  cite un modèle présent, chaque `items/*.json` cite un modèle présent) ;
- tables de butin : `python3 verifier.py --root .` (146 tables relues, 83 blocs couverts) ;
- empreintes : `sha256sum` sur les deux fichiers, un par un (§4 et §5).

## 7. Compte final

| | |
|---|---|
| Noms traités | **28 / 28** |
| Déclarations de bloc (`data/minecolonies/horizon/block/`) | 28 |
| Blockstates (`assets/minecolonies/blockstates/`) | 28, tous identiques à la source |
| Modèles de bloc (`assets/minecolonies/models/block/`) | 37 fichiers + 9 géométries `rack/` — dont 9 renommés de chargeur et 3 réécrits pour Domum, le reste verbatim |
| Définitions d'item (`assets/minecolonies/items/`) | 28 |
| Tables de butin | 28 déjà présentes, converties en forme 26.3 (`condition`/`function` → `type`), 0 erreur `verifier.py` |
| Textures copiées à l'identique | 19 nommées par mes modèles (118 au total dans l'arbre, voir §5) |
| Fichiers inventés sans source | **0** |
| Compilation lancée | **aucune** |
| Dossiers hors lot touchés | aucun (`creative_tab/` et `lang/` non touchés) |

## 8. Ce qu'il reste à décider par l'orchestrateur

1. **Résistance aux explosions infinie** (§6.1) : 26 blocs. Le champ est omis, faute d'infini en JSON.
2. **24 tables de blocs hors lot** (§6.6) : même conversion mécanique que mes 28, à finir pour le port.
3. **`minecraft:copy_name`** (§6.6) : fonction de butin non implémentée par le moteur.
4. **Transformations d'item à la main** (§6.5) : conversion degrés → `transformation` 26.3.
5. **Matériaux Domum de l'étagère** (§6.3) : perdu, à réimplémenter si le rendu doit suivre le joueur.
6. **Le modèle du `blockhutbuilder`** (§6.4) : cube uni et texture unie qui n'existent pas dans la
   source ; à reprendre avec le vrai modèle 15 éléments.
7. **Classe `HorizontalDirectionalBlock`** (§6.7) : rotation à la pose non héritée par `template`.
