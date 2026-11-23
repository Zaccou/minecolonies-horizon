# CONTENU — lot `content_items_a` (29 items `minecolonies:`)

Port de **contenu** de MineColonies pour Horizon 26.3. Ce lot traite exactement les 29 noms
du brief, ni plus ni moins. Aucune compilation n'a été lancée (interdit par le brief) :
tout est du JSON et des PNG, vérifié par script (voir §6).

- **29 / 29 noms traités.**
- **6 sont des blocs** (`bell_pepper`, `butternut_squash`, `cabbage`, `chickpea`, `corn`,
  `colonysign`), **23 des items**.
- **199 fichiers** écrits : 133 JSON, 66 PNG, dont 125 copies
  conformes de la source Java (SHA-256 identique).
- Le code du port n'a pas été touché (`src/`, `Cargo.toml`, `lib.rs`, `data/minecolonies/recipe/`).

## 1. Trois prémisses du brief qui étaient fausses

1. **« la table de butin si la source en a une »** — les 6 tables de butin de mon lot
   (`data/minecolonies/loot_table/blocks/{bell_pepper,butternut_squash,cabbage,chickpea,corn,colonysign}.json`)
   **existaient déjà** dans le commit `d823b75` (« content: 146 loot tables and 98 tags, all
   copied verbatim »), copiées verbatim de `DefaultBlockLootTableProvider.java:76,78-82`.
   Elles sont justes (même item à tout âge, `age=6` + bonus binomial fortune
   `0.5714286/3` pour les cultures ; `survives_explosion` pour le panneau). **Un autre agent
   est en train de convertir ces 146 fichiers de la forme 1.20.1 à la forme 26.3 dans l'arbre
   de travail** (preuve : `blockhutalchemist.json` modifié, `conditions`→`type`). Je les ai
   donc **laissées telles quelles** : deux agents sur le même fichier casseraient la fusion.
   Rien ne manque de mon côté sur ce point.

2. **« `assets/minecolonies/lang/en_us.json` et `fr_fr.json` de la source Java »** — ce
   checkout ne contient **qu'un seul** fichier de langue :
   `src/main/resources/assets/minecolonies/lang/manual_en_us.json`. Il n'y a **ni
   `en_us.json` ni `fr_fr.json`**. Les 29 clés anglaises en viennent donc ; **aucune valeur
   française n'existe à copier**, et la règle 6 interdit d'en inventer une →
   `LANG_content_items_a.json` a une section `fr_fr` vide (voir §5).

3. **« Si aucun genre `item` n'existe »** — il existe : `data/<id>/horizon/item/<path>.json`
   (`content::Item`, `crates/horizon-mod-vocab/src/hooks/items.rs:8-10`, champs
   `template`/`max_stack_size`/`rarity`/`components`/`crafting_remainder`/`block`/`arm_pose`
   lus par `ItemFile`, `crates/horizon-mod-package/src/content.rs:645-655`). Les 23 items sont
   donc déclarés par un fichier de contenu, pas par un chemin inventé.

## 2. Ce qui a été lu avant d'écrire

| Question | Où la réponse a été lue |
| --- | --- |
| forme d'un bloc de contenu | `data/minecolonies/horizon/block/blockhutbuilder.json` du port + `BlockFile` (`content.rs:385-419`) |
| forme d'un modèle d'item | `assets/minecolonies/items/blockhutbuilder.json` du port + `assets/minecraft/items/apple.json` de 26.3 |
| un item est du contenu | `hooks/items.rs:8-10`, `content.rs:645-677` |
| composants 26.3 réels | `.local/horizon-client/26.3/items.json` (table vanilla : `minecraft:food`, `consumable`, `equippable`, `attribute_modifiers`…) |
| `MapColor.PLANT`/`WOOD` | `MAP_COLORS` (`crates/horizon-items/src/blocks.rs:94-101`) : 7 = 31744 (`PLANT`), 13 = 9402184 (`WOOD`) |
| un état sans variante ne casse rien | `BlockStateDefinition::bind` (`crates/horizon-assets/src/blockstate/bind.rs:113-140`) : état non nommé → non lié |
| forme d'une table de butin 26.3 | `data/minecraft/loot_table/blocks/wheat.json`, `diamond_block.json` |
| le modèle d'item suit `minecraft:item_model` | `ItemModelResolver::append_layers` (`crates/horizon-assets/src/item_model.rs:1357-1384`) |

**Le renommage fait le travail d'asset** : `Plan::items` recopie la ligne `items.json` du
gabarit et `Rename::string` y remplace l'id du gabarit par le nouveau
(`crates/horizon-client/src/mod_content.rs:1722-1765`). C'est pour ça qu'aucun
`minecraft:item_model` n'est écrit à la main : `minecraft:beef`→`minecolonies:apple_pie`
suffit, et c'est `assets/minecolonies/items/apple_pie.json` qui est alors lu.

## 3. Les 29 noms

| nom | genre | fichiers | chemins écrits | SHA-256 source / copie | source | ce qui n'a pas pu être établi |
| --- | --- | --- | --- | --- | --- | --- |
| `apple_pie` | item | 4 | `data/minecolonies/horizon/item/apple_pie.json`<br>`assets/minecolonies/models/item/apple_pie.json`<br>`assets/minecolonies/items/apple_pie.json`<br>`assets/minecolonies/textures/item/food/apple_pie.png` | `assets/minecolonies/textures/item/food/apple_pie.png` 519714cb6f9f6bae… / 519714cb6f9f6bae… | ModItemsInitializer.java:164 ; DefaultItemModelProvider.java:44-50 | template ; compostabilité (1.0) |
| `assistanthammer_gold` | item | 4 | `data/minecolonies/horizon/item/assistanthammer_gold.json`<br>`assets/minecolonies/models/item/assistanthammer_gold.json`<br>`assets/minecolonies/items/assistanthammer_gold.json`<br>`assets/minecolonies/textures/item/assistanthammer/gold.png` | `assets/minecolonies/models/item/assistanthammer_gold.json` ee5a0fb238593025… / ee5a0fb238593025…<br>`assets/minecolonies/textures/item/assistanthammer/gold.png` 389f1676ba38cc5a… / 389f1676ba38cc5a… | ModItemsInitializer.java:250 ; models/item/assistanthammer_gold.json | template ; portée 1 et useOn (code) |
| `baked_salmon` | item | 4 | `data/minecolonies/horizon/item/baked_salmon.json`<br>`assets/minecolonies/models/item/baked_salmon.json`<br>`assets/minecolonies/items/baked_salmon.json`<br>`assets/minecolonies/textures/item/food/baked_salmon.png` | `assets/minecolonies/textures/item/food/baked_salmon.png` f9e76e6e41cc08d0… / f9e76e6e41cc08d0… | ModItemsInitializer.java:166 ; DefaultItemModelProvider.java:44-50 | template ; compostabilité (1.0) |
| `banner_rally_guards` | item | 4 | `data/minecolonies/horizon/item/banner_rally_guards.json`<br>`assets/minecolonies/models/item/banner_rally_guards.json`<br>`assets/minecolonies/items/banner_rally_guards.json`<br>`assets/minecolonies/textures/item/banner_rally_guards.png` | `assets/minecolonies/models/item/banner_rally_guards.json` 93ea993725bb6617… / 93ea993725bb6617…<br>`assets/minecolonies/textures/item/banner_rally_guards.png` 596249fbc635cb21… / 596249fbc635cb21… | ModItemsInitializer.java:254 ; ItemBannerRallyGuards.java:69 ; models/item/banner_rally_guards.json | template ; durability(0) non exprimable ; ralliement (code) |
| `bell_pepper` | bloc | 19 | `data/minecolonies/horizon/block/bell_pepper.json`<br>`assets/minecolonies/blockstates/bell_pepper.json`<br>`assets/minecolonies/models/block/crops/bell_pepper/stage0.json`<br>`assets/minecolonies/textures/block/crops/bell_pepper/stage0.png`<br>`assets/minecolonies/models/block/crops/bell_pepper/stage1.json`<br>`assets/minecolonies/textures/block/crops/bell_pepper/stage1.png`<br>`assets/minecolonies/models/block/crops/bell_pepper/stage2.json`<br>`assets/minecolonies/textures/block/crops/bell_pepper/stage2.png`<br>`assets/minecolonies/models/block/crops/bell_pepper/stage3.json`<br>`assets/minecolonies/textures/block/crops/bell_pepper/stage3.png`<br>`assets/minecolonies/models/block/crops/bell_pepper/stage4.json`<br>`assets/minecolonies/textures/block/crops/bell_pepper/stage4.png`<br>`assets/minecolonies/models/block/crops/bell_pepper/stage5.json`<br>`assets/minecolonies/textures/block/crops/bell_pepper/stage5.png`<br>`assets/minecolonies/models/block/crops/bell_pepper/stage6.json`<br>`assets/minecolonies/textures/block/crops/bell_pepper/stage6.png`<br>`assets/minecolonies/models/item/bell_pepper.json`<br>`assets/minecolonies/textures/item/crops/bell_pepper.png`<br>`assets/minecolonies/items/bell_pepper.json` | `assets/minecolonies/blockstates/bell_pepper.json` d95e10d0533e83a8… / d95e10d0533e83a8…<br>`assets/minecolonies/models/block/crops/bell_pepper/stage0.json` f7f05600bd37b6fd… / f7f05600bd37b6fd…<br>`assets/minecolonies/textures/block/crops/bell_pepper/stage0.png` cacddfaf955c2237… / cacddfaf955c2237…<br>`assets/minecolonies/models/block/crops/bell_pepper/stage1.json` ece89549b46eed51… / ece89549b46eed51…<br>`assets/minecolonies/textures/block/crops/bell_pepper/stage1.png` 1d14bde11517b445… / 1d14bde11517b445…<br>`assets/minecolonies/models/block/crops/bell_pepper/stage2.json` f4018082cb5e58b4… / f4018082cb5e58b4…<br>`assets/minecolonies/textures/block/crops/bell_pepper/stage2.png` ad7d629a7b374152… / ad7d629a7b374152…<br>`assets/minecolonies/models/block/crops/bell_pepper/stage3.json` f242fd5d08b4756b… / f242fd5d08b4756b…<br>`assets/minecolonies/textures/block/crops/bell_pepper/stage3.png` d52ffad52efd4fb3… / d52ffad52efd4fb3…<br>`assets/minecolonies/models/block/crops/bell_pepper/stage4.json` b699929391abeb4c… / b699929391abeb4c…<br>`assets/minecolonies/textures/block/crops/bell_pepper/stage4.png` 7bde517580b53956… / 7bde517580b53956…<br>`assets/minecolonies/models/block/crops/bell_pepper/stage5.json` 7ec9595935f7c37b… / 7ec9595935f7c37b…<br>`assets/minecolonies/textures/block/crops/bell_pepper/stage5.png` 8f6b2120ed13d6d9… / 8f6b2120ed13d6d9…<br>`assets/minecolonies/models/block/crops/bell_pepper/stage6.json` 8f047b94c1d8d8d1… / 8f047b94c1d8d8d1…<br>`assets/minecolonies/textures/block/crops/bell_pepper/stage6.png` 9eff463c417ff9a3… / 9eff463c417ff9a3…<br>`assets/minecolonies/models/item/bell_pepper.json` a72638cf1f2bb184… / a72638cf1f2bb184…<br>`assets/minecolonies/textures/item/crops/bell_pepper.png` e840aef283a8b046… / e840aef283a8b046… | MinecoloniesCropBlock.java:71,72-80,93,94 ; blockstates/bell_pepper.json | template (décision, pas une source) ; occlusion de faces ; PushReaction.DESTROY ; compostabilité |
| `bread_dough` | item | 4 | `data/minecolonies/horizon/item/bread_dough.json`<br>`assets/minecolonies/models/item/bread_dough.json`<br>`assets/minecolonies/items/bread_dough.json`<br>`assets/minecolonies/textures/item/bread_dough.png` | `assets/minecolonies/models/item/bread_dough.json` 42598b7723f57a81… / 42598b7723f57a81…<br>`assets/minecolonies/textures/item/bread_dough.png` 433254eaa4b2aba0… / 433254eaa4b2aba0… | ModItemsInitializer.java:270 ; ItemBreadDough.java:17 ; models/item/bread_dough.json | template |
| `build_goggles` | item | 8 | `data/minecolonies/horizon/item/build_goggles.json`<br>`assets/minecolonies/models/item/build_goggles.json`<br>`assets/minecolonies/items/build_goggles.json`<br>`assets/minecolonies/textures/item/build_goggles.png`<br>`assets/minecolonies/equipment/build_goggles.json`<br>`assets/minecolonies/textures/entity/equipment/humanoid/build_goggles.png`<br>`assets/minecolonies/models/item/build_goggles_disabled.json`<br>`assets/minecolonies/textures/item/build_goggles_disabled.png` | `assets/minecolonies/textures/item/build_goggles.png` f2ad8f17f74b329e… / f2ad8f17f74b329e…<br>`assets/minecolonies/textures/entity/equipment/humanoid/build_goggles.png` 0b6c83709f09a218… / 0b6c83709f09a218…<br>`assets/minecolonies/textures/item/build_goggles_disabled.png` 086bf596a9df8a4e… / 086bf596a9df8a4e… | ModItemsInitializer.java:310 ; ItemBuildGoggles.java:19-36 ; MineColoniesArmorMaterial.java:25-30 ; DefaultItemModelProvider.java:35-41 | override `disabled` ; couche humanoid_baby |
| `butter` | item | 4 | `data/minecolonies/horizon/item/butter.json`<br>`assets/minecolonies/models/item/butter.json`<br>`assets/minecolonies/items/butter.json`<br>`assets/minecolonies/textures/item/food/butter.png` | `assets/minecolonies/textures/item/food/butter.png` 4a74271c5670c577… / 4a74271c5670c577… | ModItemsInitializer.java:367 ; DefaultItemModelProvider.java:44-50 | template ; aucun comportement de contenu (useOn = code) |
| `butternut_squash` | bloc | 19 | `data/minecolonies/horizon/block/butternut_squash.json`<br>`assets/minecolonies/blockstates/butternut_squash.json`<br>`assets/minecolonies/models/block/crops/butternut_squash/stage0.json`<br>`assets/minecolonies/textures/block/crops/butternut_squash/stage0.png`<br>`assets/minecolonies/models/block/crops/butternut_squash/stage1.json`<br>`assets/minecolonies/textures/block/crops/butternut_squash/stage1.png`<br>`assets/minecolonies/models/block/crops/butternut_squash/stage2.json`<br>`assets/minecolonies/textures/block/crops/butternut_squash/stage2.png`<br>`assets/minecolonies/models/block/crops/butternut_squash/stage3.json`<br>`assets/minecolonies/textures/block/crops/butternut_squash/stage3.png`<br>`assets/minecolonies/models/block/crops/butternut_squash/stage4.json`<br>`assets/minecolonies/textures/block/crops/butternut_squash/stage4.png`<br>`assets/minecolonies/models/block/crops/butternut_squash/stage5.json`<br>`assets/minecolonies/textures/block/crops/butternut_squash/stage5.png`<br>`assets/minecolonies/models/block/crops/butternut_squash/stage6.json`<br>`assets/minecolonies/textures/block/crops/butternut_squash/stage6.png`<br>`assets/minecolonies/models/item/butternut_squash.json`<br>`assets/minecolonies/textures/item/crops/butternut_squash.png`<br>`assets/minecolonies/items/butternut_squash.json` | `assets/minecolonies/blockstates/butternut_squash.json` 4fdbe3577e0c598e… / 4fdbe3577e0c598e…<br>`assets/minecolonies/models/block/crops/butternut_squash/stage0.json` b49d0e951577bf7e… / b49d0e951577bf7e…<br>`assets/minecolonies/textures/block/crops/butternut_squash/stage0.png` 93df04a715a44349… / 93df04a715a44349…<br>`assets/minecolonies/models/block/crops/butternut_squash/stage1.json` 64b47f8b9c64e997… / 64b47f8b9c64e997…<br>`assets/minecolonies/textures/block/crops/butternut_squash/stage1.png` 2b667260e8d45022… / 2b667260e8d45022…<br>`assets/minecolonies/models/block/crops/butternut_squash/stage2.json` e200f3caa2bf43b3… / e200f3caa2bf43b3…<br>`assets/minecolonies/textures/block/crops/butternut_squash/stage2.png` 1a7fb25024ee6d47… / 1a7fb25024ee6d47…<br>`assets/minecolonies/models/block/crops/butternut_squash/stage3.json` 1b39031650d7311f… / 1b39031650d7311f…<br>`assets/minecolonies/textures/block/crops/butternut_squash/stage3.png` 6ccb820f4c56b6e8… / 6ccb820f4c56b6e8…<br>`assets/minecolonies/models/block/crops/butternut_squash/stage4.json` 1c7a3a07b8b0fd6d… / 1c7a3a07b8b0fd6d…<br>`assets/minecolonies/textures/block/crops/butternut_squash/stage4.png` 4c55910a90a36e52… / 4c55910a90a36e52…<br>`assets/minecolonies/models/block/crops/butternut_squash/stage5.json` 83a863a5f0c1e5a4… / 83a863a5f0c1e5a4…<br>`assets/minecolonies/textures/block/crops/butternut_squash/stage5.png` 687011c7a466dde8… / 687011c7a466dde8…<br>`assets/minecolonies/models/block/crops/butternut_squash/stage6.json` 330b9044a34b99e1… / 330b9044a34b99e1…<br>`assets/minecolonies/textures/block/crops/butternut_squash/stage6.png` 095db00bb7f1607f… / 095db00bb7f1607f…<br>`assets/minecolonies/models/item/butternut_squash.json` deb7350da23155df… / deb7350da23155df…<br>`assets/minecolonies/textures/item/crops/butternut_squash.png` 8c448fe559191bc4… / 8c448fe559191bc4… | MinecoloniesCropBlock.java:71,72-80,93,94 ; blockstates/butternut_squash.json | idem bell_pepper |
| `cabbage` | bloc | 19 | `data/minecolonies/horizon/block/cabbage.json`<br>`assets/minecolonies/blockstates/cabbage.json`<br>`assets/minecolonies/models/block/crops/cabbage/stage0.json`<br>`assets/minecolonies/textures/block/crops/cabbage/stage0.png`<br>`assets/minecolonies/models/block/crops/cabbage/stage1.json`<br>`assets/minecolonies/textures/block/crops/cabbage/stage1.png`<br>`assets/minecolonies/models/block/crops/cabbage/stage2.json`<br>`assets/minecolonies/textures/block/crops/cabbage/stage2.png`<br>`assets/minecolonies/models/block/crops/cabbage/stage3.json`<br>`assets/minecolonies/textures/block/crops/cabbage/stage3.png`<br>`assets/minecolonies/models/block/crops/cabbage/stage4.json`<br>`assets/minecolonies/textures/block/crops/cabbage/stage4.png`<br>`assets/minecolonies/models/block/crops/cabbage/stage5.json`<br>`assets/minecolonies/textures/block/crops/cabbage/stage5.png`<br>`assets/minecolonies/models/block/crops/cabbage/stage6.json`<br>`assets/minecolonies/textures/block/crops/cabbage/stage6.png`<br>`assets/minecolonies/models/item/cabbage.json`<br>`assets/minecolonies/textures/item/crops/cabbage.png`<br>`assets/minecolonies/items/cabbage.json` | `assets/minecolonies/blockstates/cabbage.json` dda57c0f0865f046… / dda57c0f0865f046…<br>`assets/minecolonies/models/block/crops/cabbage/stage0.json` 788ef9379a2a9468… / 788ef9379a2a9468…<br>`assets/minecolonies/textures/block/crops/cabbage/stage0.png` fcd63857f7e1c000… / fcd63857f7e1c000…<br>`assets/minecolonies/models/block/crops/cabbage/stage1.json` 2fa5986eddd5b228… / 2fa5986eddd5b228…<br>`assets/minecolonies/textures/block/crops/cabbage/stage1.png` 40cf9281d0dac569… / 40cf9281d0dac569…<br>`assets/minecolonies/models/block/crops/cabbage/stage2.json` c3c2252aa5ab3643… / c3c2252aa5ab3643…<br>`assets/minecolonies/textures/block/crops/cabbage/stage2.png` 3155795feaa36c1b… / 3155795feaa36c1b…<br>`assets/minecolonies/models/block/crops/cabbage/stage3.json` 8f97eb2ab5e4045a… / 8f97eb2ab5e4045a…<br>`assets/minecolonies/textures/block/crops/cabbage/stage3.png` 52547d668c02f4f9… / 52547d668c02f4f9…<br>`assets/minecolonies/models/block/crops/cabbage/stage4.json` de6d9eec23a6b3f1… / de6d9eec23a6b3f1…<br>`assets/minecolonies/textures/block/crops/cabbage/stage4.png` b59c1b67814d1fd5… / b59c1b67814d1fd5…<br>`assets/minecolonies/models/block/crops/cabbage/stage5.json` a381b2f97b748b3c… / a381b2f97b748b3c…<br>`assets/minecolonies/textures/block/crops/cabbage/stage5.png` b69d733861131ad0… / b69d733861131ad0…<br>`assets/minecolonies/models/block/crops/cabbage/stage6.json` c06080be2d7ea6b1… / c06080be2d7ea6b1…<br>`assets/minecolonies/textures/block/crops/cabbage/stage6.png` e2fe441fae43856b… / e2fe441fae43856b…<br>`assets/minecolonies/models/item/cabbage.json` 5f4275be9b18c213… / 5f4275be9b18c213…<br>`assets/minecolonies/textures/item/crops/cabbage.png` 26825810d456078b… / 26825810d456078b… | MinecoloniesCropBlock.java:71,72-80,93,94 ; blockstates/cabbage.json | idem bell_pepper |
| `cabochis` | item | 4 | `data/minecolonies/horizon/item/cabochis.json`<br>`assets/minecolonies/models/item/cabochis.json`<br>`assets/minecolonies/items/cabochis.json`<br>`assets/minecolonies/textures/item/food/cabochis.png` | `assets/minecolonies/textures/item/food/cabochis.png` 076823308933cf62… / 076823308933cf62… | ModItemsInitializer.java:184 ; DefaultItemModelProvider.java:44-50 | template ; compostabilité (1.0) |
| `cake_batter` | item | 4 | `data/minecolonies/horizon/item/cake_batter.json`<br>`assets/minecolonies/models/item/cake_batter.json`<br>`assets/minecolonies/items/cake_batter.json`<br>`assets/minecolonies/textures/item/cake_batter.png` | `assets/minecolonies/models/item/cake_batter.json` ceac66f1f392a002… / ceac66f1f392a002…<br>`assets/minecolonies/textures/item/cake_batter.png` b18eed624968319a… / b18eed624968319a… | ModItemsInitializer.java:272 ; ItemCakeBatter.java:17 ; models/item/cake_batter.json | template |
| `cheddar_cheese` | item | 4 | `data/minecolonies/horizon/item/cheddar_cheese.json`<br>`assets/minecolonies/models/item/cheddar_cheese.json`<br>`assets/minecolonies/items/cheddar_cheese.json`<br>`assets/minecolonies/textures/item/food/cheddar_cheese.png` | `assets/minecolonies/textures/item/food/cheddar_cheese.png` 1a4fd4cda46cd2a7… / 1a4fd4cda46cd2a7… | ModItemsInitializer.java:143 ; DefaultItemModelProvider.java:44-50 | template ; compostabilité (1.0) |
| `cheese_pizza` | item | 4 | `data/minecolonies/horizon/item/cheese_pizza.json`<br>`assets/minecolonies/models/item/cheese_pizza.json`<br>`assets/minecolonies/items/cheese_pizza.json`<br>`assets/minecolonies/textures/item/food/cheese_pizza.png` | `assets/minecolonies/textures/item/food/cheese_pizza.png` 58f786966c40b684… / 58f786966c40b684… | ModItemsInitializer.java:207 ; DefaultItemModelProvider.java:44-50 | template ; compostabilité (1.0) |
| `cheese_ravioli` | item | 4 | `data/minecolonies/horizon/item/cheese_ravioli.json`<br>`assets/minecolonies/models/item/cheese_ravioli.json`<br>`assets/minecolonies/items/cheese_ravioli.json`<br>`assets/minecolonies/textures/item/food/cheese_ravioli.png` | `assets/minecolonies/textures/item/food/cheese_ravioli.png` f60008a2dcc7915e… / f60008a2dcc7915e… | ModItemsInitializer.java:148 ; DefaultItemModelProvider.java:44-50 | template ; compostabilité (1.0) |
| `chicken_broth` | item | 4 | `data/minecolonies/horizon/item/chicken_broth.json`<br>`assets/minecolonies/models/item/chicken_broth.json`<br>`assets/minecolonies/items/chicken_broth.json`<br>`assets/minecolonies/textures/item/food/chicken_broth.png` | `assets/minecolonies/textures/item/food/chicken_broth.png` df116d409fde7cae… / df116d409fde7cae… | ModItemsInitializer.java:149 ; DefaultItemModelProvider.java:44-50 | template ; compostabilité (1.0) |
| `chickpea` | bloc | 19 | `data/minecolonies/horizon/block/chickpea.json`<br>`assets/minecolonies/blockstates/chickpea.json`<br>`assets/minecolonies/models/block/crops/chickpea/stage0.json`<br>`assets/minecolonies/textures/block/crops/chickpea/stage0.png`<br>`assets/minecolonies/models/block/crops/chickpea/stage1.json`<br>`assets/minecolonies/textures/block/crops/chickpea/stage1.png`<br>`assets/minecolonies/models/block/crops/chickpea/stage2.json`<br>`assets/minecolonies/textures/block/crops/chickpea/stage2.png`<br>`assets/minecolonies/models/block/crops/chickpea/stage3.json`<br>`assets/minecolonies/textures/block/crops/chickpea/stage3.png`<br>`assets/minecolonies/models/block/crops/chickpea/stage4.json`<br>`assets/minecolonies/textures/block/crops/chickpea/stage4.png`<br>`assets/minecolonies/models/block/crops/chickpea/stage5.json`<br>`assets/minecolonies/textures/block/crops/chickpea/stage5.png`<br>`assets/minecolonies/models/block/crops/chickpea/stage6.json`<br>`assets/minecolonies/textures/block/crops/chickpea/stage6.png`<br>`assets/minecolonies/models/item/chickpea.json`<br>`assets/minecolonies/textures/item/crops/chickpea.png`<br>`assets/minecolonies/items/chickpea.json` | `assets/minecolonies/blockstates/chickpea.json` eca6aaa1372e5bf0… / eca6aaa1372e5bf0…<br>`assets/minecolonies/models/block/crops/chickpea/stage0.json` 767824c7e8b456b9… / 767824c7e8b456b9…<br>`assets/minecolonies/textures/block/crops/chickpea/stage0.png` d1bda58814a059ea… / d1bda58814a059ea…<br>`assets/minecolonies/models/block/crops/chickpea/stage1.json` 07f2df82bd7c5d73… / 07f2df82bd7c5d73…<br>`assets/minecolonies/textures/block/crops/chickpea/stage1.png` 51beb1640dca8382… / 51beb1640dca8382…<br>`assets/minecolonies/models/block/crops/chickpea/stage2.json` ac2bf7c3dd11c10b… / ac2bf7c3dd11c10b…<br>`assets/minecolonies/textures/block/crops/chickpea/stage2.png` 4c420ccdfe7397de… / 4c420ccdfe7397de…<br>`assets/minecolonies/models/block/crops/chickpea/stage3.json` d38228a4875bcfb4… / d38228a4875bcfb4…<br>`assets/minecolonies/textures/block/crops/chickpea/stage3.png` 5c893fc6bf577d47… / 5c893fc6bf577d47…<br>`assets/minecolonies/models/block/crops/chickpea/stage4.json` 62bc683e6cbe477b… / 62bc683e6cbe477b…<br>`assets/minecolonies/textures/block/crops/chickpea/stage4.png` 9fee73c2be22d86f… / 9fee73c2be22d86f…<br>`assets/minecolonies/models/block/crops/chickpea/stage5.json` eb30ebecc836c99b… / eb30ebecc836c99b…<br>`assets/minecolonies/textures/block/crops/chickpea/stage5.png` f3a949dd050304a3… / f3a949dd050304a3…<br>`assets/minecolonies/models/block/crops/chickpea/stage6.json` ac041d3e37e8cc64… / ac041d3e37e8cc64…<br>`assets/minecolonies/textures/block/crops/chickpea/stage6.png` 5ab5e85595b4dc20… / 5ab5e85595b4dc20…<br>`assets/minecolonies/models/item/chickpea.json` 36855eeac47e4e06… / 36855eeac47e4e06…<br>`assets/minecolonies/textures/item/crops/chickpea.png` 87557e67a9955f49… / 87557e67a9955f49… | MinecoloniesCropBlock.java:71,72-80,93,94 ; blockstates/chickpea.json | idem bell_pepper |
| `clipboard` | item | 4 | `data/minecolonies/horizon/item/clipboard.json`<br>`assets/minecolonies/models/item/clipboard.json`<br>`assets/minecolonies/items/clipboard.json`<br>`assets/minecolonies/textures/item/clipboard.png` | `assets/minecolonies/models/item/clipboard.json` f071405bb314918c… / f071405bb314918c…<br>`assets/minecolonies/textures/item/clipboard.png` 854a2cfb672fa239… / 854a2cfb672fa239… | ModItemsInitializer.java:257 ; ItemClipboard.java:46 ; models/item/clipboard.json | template ; menu (code) |
| `colony_banner` | item | 3 | `data/minecolonies/horizon/item/colony_banner.json`<br>`assets/minecolonies/models/item/colony_banner.json`<br>`assets/minecolonies/items/colony_banner.json` | `assets/minecolonies/models/item/colony_banner.json` b1b8aefd4b219187… / b1b8aefd4b219187… | ModItemsInitializer.java:301 ; ItemColonyFlagBanner.java:33-37 ; models/item/colony_banner.json | bloc hors lot ; rendu `special` des motifs |
| `colonymap` | item | 4 | `data/minecolonies/horizon/item/colonymap.json`<br>`assets/minecolonies/models/item/colonymap.json`<br>`assets/minecolonies/items/colonymap.json`<br>`assets/minecolonies/textures/item/colonymap.png` | `assets/minecolonies/models/item/colonymap.json` af7245e3f978466e… / af7245e3f978466e…<br>`assets/minecolonies/textures/item/colonymap.png` d98dedce2bc8f918… / d98dedce2bc8f918… | ModItemsInitializer.java:268 ; ItemColonyMap.java:41 ; models/item/colonymap.json | template ; menu (code) |
| `colonysign` | bloc | 6 | `data/minecolonies/horizon/block/colonysign.json`<br>`assets/minecolonies/blockstates/colonysign.json`<br>`assets/minecolonies/models/block/colonysign.json`<br>`assets/minecolonies/models/item/colonysign.json`<br>`assets/minecolonies/items/colonysign.json`<br>`assets/minecolonies/models/block/colonysign2.json` | `assets/minecolonies/models/block/colonysign.json` c7710f44dec29161… / c7710f44dec29161…<br>`assets/minecolonies/models/item/colonysign.json` 34bc51f5c470eb9f… / 34bc51f5c470eb9f…<br>`assets/minecolonies/models/block/colonysign2.json` d485734471955f64… / d485734471955f64… | BlockColonySign.java:46,66,73,74,141 ; blockstates/colonysign.json ; models/block/colonysign{,2}.json | render_shape ENTITYBLOCK_ANIMATED ; block entity ; blockstate source incomplet |
| `compost` | item | 4 | `data/minecolonies/horizon/item/compost.json`<br>`assets/minecolonies/models/item/compost.json`<br>`assets/minecolonies/items/compost.json`<br>`assets/minecolonies/textures/item/compost.png` | `assets/minecolonies/models/item/compost.json` c33741c797b766c0… / c33741c797b766c0…<br>`assets/minecolonies/textures/item/compost.png` bff7edb6dba4ce0c… / bff7edb6dba4ce0c… | ModItemsInitializer.java:258 ; ItemCompost.java:31 ; models/item/compost.json | template ; compostage (code) |
| `congee` | item | 4 | `data/minecolonies/horizon/item/congee.json`<br>`assets/minecolonies/models/item/congee.json`<br>`assets/minecolonies/items/congee.json`<br>`assets/minecolonies/textures/item/food/congee.png` | `assets/minecolonies/textures/item/food/congee.png` 3de001063b5d6b0f… / 3de001063b5d6b0f… | ModItemsInitializer.java:225 ; DefaultItemModelProvider.java:44-50 | template ; compostabilité (1.0) |
| `cooked_rice` | item | 4 | `data/minecolonies/horizon/item/cooked_rice.json`<br>`assets/minecolonies/models/item/cooked_rice.json`<br>`assets/minecolonies/items/cooked_rice.json`<br>`assets/minecolonies/textures/item/food/cooked_rice.png` | `assets/minecolonies/models/item/cooked_rice.json` 9d552d1bcc067866… / 9d552d1bcc067866…<br>`assets/minecolonies/textures/item/food/cooked_rice.png` 45a286bd9a655848… / 45a286bd9a655848… | ModItemsInitializer.java:145 ; models/item/cooked_rice.json | template ; compostabilité (1.0) |
| `cookie_dough` | item | 4 | `data/minecolonies/horizon/item/cookie_dough.json`<br>`assets/minecolonies/models/item/cookie_dough.json`<br>`assets/minecolonies/items/cookie_dough.json`<br>`assets/minecolonies/textures/item/cookie_dough.png` | `assets/minecolonies/models/item/cookie_dough.json` b9b86e77c5b656dc… / b9b86e77c5b656dc…<br>`assets/minecolonies/textures/item/cookie_dough.png` d3f3feb6cb71c599… / d3f3feb6cb71c599… | ModItemsInitializer.java:271 ; ItemCookieDough.java:17 ; models/item/cookie_dough.json | template |
| `corn` | bloc | 22 | `data/minecolonies/horizon/block/corn.json`<br>`assets/minecolonies/blockstates/corn.json`<br>`assets/minecolonies/models/block/crops/corn/stage0.json`<br>`assets/minecolonies/textures/block/crops/corn/stage0.png`<br>`assets/minecolonies/models/block/crops/corn/stage1.json`<br>`assets/minecolonies/textures/block/crops/corn/stage1.png`<br>`assets/minecolonies/models/block/crops/corn/stage2.json`<br>`assets/minecolonies/textures/block/crops/corn/stage2.png`<br>`assets/minecolonies/models/block/crops/corn/stage3.json`<br>`assets/minecolonies/textures/block/crops/corn/stage3.png`<br>`assets/minecolonies/models/block/crops/corn/stage4.json`<br>`assets/minecolonies/textures/block/crops/corn/stage4.png`<br>`assets/minecolonies/models/block/crops/corn/stage5.json`<br>`assets/minecolonies/textures/block/crops/corn/stage5.png`<br>`assets/minecolonies/models/block/crops/corn/stage6.json`<br>`assets/minecolonies/textures/block/crops/corn/stage6.png`<br>`assets/minecolonies/models/item/corn.json`<br>`assets/minecolonies/textures/item/crops/corn.png`<br>`assets/minecolonies/items/corn.json`<br>`assets/minecolonies/models/block/crops/rice/stage6.json`<br>`assets/minecolonies/textures/block/crops/rice/stage6.png`<br>`assets/minecolonies/textures/block/crops/rice/stage6t.png` | `assets/minecolonies/blockstates/corn.json` 93454be1c60d4429… / 93454be1c60d4429…<br>`assets/minecolonies/models/block/crops/corn/stage0.json` cb0fecc3df2cf7bc… / cb0fecc3df2cf7bc…<br>`assets/minecolonies/textures/block/crops/corn/stage0.png` f5f0d9cc69f4669d… / f5f0d9cc69f4669d…<br>`assets/minecolonies/models/block/crops/corn/stage1.json` 56ddb3b2553585cd… / 56ddb3b2553585cd…<br>`assets/minecolonies/textures/block/crops/corn/stage1.png` 332280556ccc4e4a… / 332280556ccc4e4a…<br>`assets/minecolonies/models/block/crops/corn/stage2.json` 39532abf246a03ed… / 39532abf246a03ed…<br>`assets/minecolonies/textures/block/crops/corn/stage2.png` e04491ad77ab41b1… / e04491ad77ab41b1…<br>`assets/minecolonies/models/block/crops/corn/stage3.json` 9f88344580ab8e2f… / 9f88344580ab8e2f…<br>`assets/minecolonies/textures/block/crops/corn/stage3.png` 98e2a4ed24785ec2… / 98e2a4ed24785ec2…<br>`assets/minecolonies/models/block/crops/corn/stage4.json` 63e5c3dc07b2f6e0… / 63e5c3dc07b2f6e0…<br>`assets/minecolonies/textures/block/crops/corn/stage4.png` 54c6b523a1e4b90a… / 54c6b523a1e4b90a…<br>`assets/minecolonies/models/block/crops/corn/stage5.json` 569c8688e7f0b5d3… / 569c8688e7f0b5d3…<br>`assets/minecolonies/textures/block/crops/corn/stage5.png` 3a36f1b58d1284ff… / 3a36f1b58d1284ff…<br>`assets/minecolonies/models/block/crops/corn/stage6.json` 4605df4732114ac9… / 4605df4732114ac9…<br>`assets/minecolonies/textures/block/crops/corn/stage6.png` 6d674a26e48d276f… / 6d674a26e48d276f…<br>`assets/minecolonies/models/item/corn.json` 73731f85ec96c20b… / 73731f85ec96c20b…<br>`assets/minecolonies/textures/item/crops/corn.png` ebaf139e591e275b… / ebaf139e591e275b…<br>`assets/minecolonies/models/block/crops/rice/stage6.json` 686f6a003c5dd475… / 686f6a003c5dd475…<br>`assets/minecolonies/textures/block/crops/rice/stage6.png` 328b9e10e1d53355… / 328b9e10e1d53355…<br>`assets/minecolonies/textures/block/crops/rice/stage6t.png` 269edd3c8252b4eb… / 269edd3c8252b4eb… | MinecoloniesCropBlock.java:71,72-80,93,94 ; blockstates/corn.json ; models/block/crops/corn/stage3..6.json | idem bell_pepper + dépendance de modèle sur rice/stage6 |
| `corn_chowder` | item | 4 | `data/minecolonies/horizon/item/corn_chowder.json`<br>`assets/minecolonies/models/item/corn_chowder.json`<br>`assets/minecolonies/items/corn_chowder.json`<br>`assets/minecolonies/textures/item/food/corn_chowder.png` | `assets/minecolonies/textures/item/food/corn_chowder.png` 1143ae20fd0ad3de… / 1143ae20fd0ad3de… | ModItemsInitializer.java:203 ; DefaultItemModelProvider.java:44-50 | template ; compostabilité (1.0) |
| `cornmeal` | item | 4 | `data/minecolonies/horizon/item/cornmeal.json`<br>`assets/minecolonies/models/item/cornmeal.json`<br>`assets/minecolonies/items/cornmeal.json`<br>`assets/minecolonies/textures/item/food/cornmeal.png` | `assets/minecolonies/textures/item/food/cornmeal.png` c94a3ed986776371… / c94a3ed986776371… | ModItemsInitializer.java:370 ; DefaultItemModelProvider.java:44-50 | template |
| `creamcheese` | item | 4 | `data/minecolonies/horizon/item/creamcheese.json`<br>`assets/minecolonies/models/item/creamcheese.json`<br>`assets/minecolonies/items/creamcheese.json`<br>`assets/minecolonies/textures/item/food/creamcheese.png` | `assets/minecolonies/textures/item/food/creamcheese.png` 7bbd1559946e6c39… / 7bbd1559946e6c39… | ModItemsInitializer.java:371 ; DefaultItemModelProvider.java:44-50 | template |

## 4. Les valeurs de nourriture, avec leur ligne

`nutrition` et `saturation` vont dans le composant `minecraft:food` ; la durée de
consommation dans `minecraft:consumable.consume_seconds`. Java donne une **saturation
modificatrice** ; la valeur du composant 26.3 est la saturation **absolue** =
`nutrition × saturationModifier × 2` (`FoodData.add`, repris par
`src/items/food.rs::saturation_points`). La durée est `32 ticks × palier / 20`
(`ItemFood.java:75` et `ItemBowlFood.java:67`, `super.getUseDuration` = 32 ticks).

| nom | nutrition | saturationMod | saturation (composant) | palier | consume_seconds | bol |
| --- | --- | --- | --- | --- | --- | --- |
| `apple_pie` | 7 | 0.25 | 3.5 | 2 | 3.2 | non |
| `baked_salmon` | 9 | 0.25 | 4.5 | 2 | 3.2 | non |
| `cabochis` | 11 | 0.25 | 5.5 | 2 | 3.2 | **oui** |
| `cheddar_cheese` | 6 | 0.1 | 1.2 | 1 | 1.6 | non |
| `cheese_pizza` | 13 | 0.25 | 6.5 | 2 | 3.2 | non |
| `cheese_ravioli` | 7 | 0.1 | 1.4 | 1 | 1.6 | non |
| `chicken_broth` | 6 | 0.1 | 1.2 | 1 | 1.6 | non |
| `congee` | 9 | 0.25 | 4.5 | 2 | 3.2 | **oui** |
| `cooked_rice` | 6 | 0.1 | 1.2 | 1 | 1.6 | **oui** |
| `corn_chowder` | 7 | 0.1 | 1.4 | 1 | 1.6 | non |
| `bell_pepper`, `cabbage`, `chickpea`, `butternut_squash`, `corn` | 1 | 0.3 | 0.6 | aucun | 1.6 | non |

Sources : `ModItemsInitializer.java:143-225` (une ligne par item, citée en §3),
`ItemCrop.java:49` pour les cinq cultures (`food(1, 0.3F)`), `ItemBowlFood.java:43-64` pour
le bol rendu (`minecraft:use_remainder: {"id":"minecraft:bowl"}`).

## 5. Langue

`LANG_content_items_a.json` : 29 clés `en_us`, section `fr_fr` **vide** (aucune source
française dans le checkout, cf. §1.2). Les clés sont
`item.minecolonies.<nom>` pour les 23 items et `block.minecolonies.<nom>` pour les 6 blocs —
c'est la clé que `Rename::string` produit à partir de `item.minecraft.beef`,
`block.minecraft.short_grass`, `block.minecraft.white_banner`, `item.minecraft.paper` et
`item.minecraft.leather_helmet`, donc elles s'appliquent d'elles-mêmes.

## 6. Ce qui n'a pas pu être établi, et pourquoi

- **Le gabarit de chaque item** n'est pas une valeur de la source : Java ne dit pas quel item
  vanilla un `new Item(...)` copie. Choix déclaré, minimal : `minecraft:paper` (item nu,
  64 par pile, aucun composant) pour les matières et documents ; `minecraft:beef` (nourriture
  nue, 64 par pile, ni `compostable` ni `villager_food`) pour les plats, dont les deux
  composants sont ensuite **entièrement** réécrits avec les valeurs ci-dessus ;
  `minecraft:leather_helmet` pour les lunettes, pour hériter des composants d'armure que
  Java obtient de sa classe ; `minecraft:white_banner` pour la bannière de colonie
  (`BannerItem`).
- **Le gabarit des blocs** : `minecraft:short_grass` pour les cultures (aucun état propre,
  donc `age` est entièrement déclaré ; item de 64 comme `registerBlockItem(..., new
  Item.Properties())`), `minecraft:oak_planks` pour le panneau.
- **Occlusion des cultures.** Java laisse `canOcclude` à vrai (`Properties.of()` sans
  `noOcclusion()`, `MinecoloniesCropBlock.java:93`). Le champ `occludes` du port ne sait que
  **retirer** l'occlusion (`true` = « comme le gabarit », `content.rs:120`) : impossible de la
  forcer sur `short_grass`. Écart dit, sans effet sur la lumière (le `skylight` du gabarit
  végétal est plus proche du bloc Java qu'un cube plein).
- **`PushReaction.DESTROY`** (`MinecoloniesCropBlock.java:93`) n'a pas de membre dans
  l'énumération du port (`PushReaction::{PushPull,Push,Popped,Immoveable,IgnoreEntity}`,
  `content.rs:130-137`) : laissé au gabarit, qui est `DESTROY` en vanilla — la valeur de Java
  est donc obtenue par héritage, pas écrite.
- **La compostabilité** (`ModItemsInitializer.java:466-497`) n'est pas portée. En 26.3 c'est
  le composant `minecraft:compostable`, qui nomme une entrée du registre
  `context_int_provider` (`.local/.../data/minecraft/context_int_provider/compostable/*.json`,
  une `weighted_list`), pas un nombre : il faudrait un registre de plus, hors de ce lot. Les
  valeurs Java sont néanmoins calculées et données ici pour la tranche qui le fera :
  `min(1, nutrition/6)` pour les plats — donc **1.0 pour les dix plats de ce lot** — et
  **aucune entrée pour les ingrédients** (`butter`, `cornmeal`, `creamcheese`, les trois
  pâtes), parce que `getFoodProperties` y rend `null` et que la boucle les saute
  (`:490-496`) ; les cultures n'y sont pas non plus (`ItemCrop`, pas `ItemFood`).
- **`banner_rally_guards`** : `properties.stacksTo(1).durability(0)`
  (`ItemBannerRallyGuards.java:69`). `max_stack_size: 1` est écrit ; `durability(0)` n'a pas
  d'équivalent utile en 26.3 (un `max_damage` de 0 ne rend pas l'objet cassable) et n'est
  donc pas écrit.
- **`build_goggles`** : la variante « désactivée » n'est pas exprimable. La source la fait
  par une propriété d'item maison (`DefaultItemModelProvider.java:36-40`, prédicat
  `disabled` = 1.0) ; 26.3 n'a plus de propriétés d'item maison (il faudrait le hook
  `item_model_range_property`). Le modèle et la texture `build_goggles_disabled` sont copiés
  quand même, mais **rien ne les référence**. La couche `humanoid_baby` de l'équipement
  n'existe pas dans la source (`build_goggles_layer_1.png` est la seule couche) : un bébé
  portant les lunettes ne les dessine pas.
- **`colony_banner`** : `ItemColonyFlagBanner extends BannerItem` et place
  `minecolonies:blockcolonybanner` / `blockcolonywallbanner`
  (`ItemColonyFlagBanner.java:33-37`), **deux blocs hors de ce lot**. La clé `block` n'est
  donc **pas** écrite : `ItemTable` refuse un `block` qui n'existe pas
  (`crates/horizon-items/src/items.rs:834-850`, « `{item}: block {block} is not a block` »)
  et casserait la table entière des items. L'item est déclaré pour ce qu'il est (une bannière
  de 16), son placement viendra avec le bloc. Le rendu 26.3 des bannières passe par un modèle
  `minecraft:special` + `minecraft:banner` (cf. `assets/minecraft/items/white_banner.json`) ;
  le modèle copié (`item/template_banner`, comme la source) dessine une bannière vierge.
- **`colonysign`** : `getRenderShape` = `ENTITYBLOCK_ANIMATED`
  (`BlockColonySign.java:131-135`), c'est-à-dire dessiné par son block entity. Le port n'a pas
  de renderer pour ce bloc, donc `render_shape` **n'est pas déclaré** (défaut `MODEL`) : le
  panneau est dessiné par la maille du chunk, ce qui le rend visible au lieu de le rendre
  invisible. Le block entity (`TileEntityColonySign`, `TileEntityInitializer.java:46`) n'est
  pas déclaré non plus : c'est du code, hors de mon lot. Enfin la source ne liste que
  `connected` dans son blockstate alors que le bloc a aussi `facing`
  (`BlockColonySign.java:141`) : les **8 états** sont écrits, avec la rotation de chaque
  direction, comme `blockhutbuilder.json` du port.
- **`corn`** : ses étapes 3 à 6 ont pour parent `minecolonies:block/crops/rice/stage6`
  (`models/block/crops/corn/stage3.json`). J'ai donc copié **en dépendance** `rice/stage6.json`
  et ses deux textures (`stage6.png`, `stage6t.png`), pas le port de `rice`. Le lot `rice`
  (autre agent) livre les mêmes octets, vérifié par SHA-256 : aucun conflit.
- **Ce que le contenu ne peut pas porter** : `ItemAssistantHammer.useOn` (portée 1/2/3),
  `ItemCompost.useOn`, `ItemClipboard`/`ItemColonyMap` (menus), `ItemBannerRallyGuards`
  (ralliement), la croissance des cultures (`attemptGrow`, appelée par l'IA du fermier) et le
  `TileEntity` du panneau. Ce sont des hooks, donc du code.

## 7. Vérifications faites (et pas faites)

Fait, par script, sur les 199 fichiers du lot :

- les 64 JSON que le vérificateur relit (déclarations de contenu, blockstates,
  `items/*.json`, modèles) se lisent (`json.load`) ;
- chaque clé de bloc/item écrite est une clé que `BlockFile`/`ItemFile` acceptent
  (`deny_unknown_fields`) ; `max_stack_size` et `rarity` ne sont pas dans `components`
  (`check_components`, `content.rs:1498-1521`) ; tout retrait `!minecraft:…` a bien `{}` ;
- `default_state` ne nomme que des valeurs déclarées, et les `age` sont bien `0..6` ;
- **chaque modèle nommé par un blockstate ou un `items/*.json` existe** ;
- **chaque texture nommée par un modèle du lot existe**, en suivant la chaîne de `parent`
  (68 modèles) — y compris les parents vanilla (`minecraft:item/generated`,
  `minecraft:block/crop`, `builtin/generated`) ;
- **chaque PNG copié a le même SHA-256 que sa source** (`0` écart sur les 66 PNG) ;
- aucun nom du lot n'est déclaré à la fois comme bloc et comme item.

Pas fait, et pourquoi : **aucune compilation, aucun `cargo`** (interdit par le brief), donc
rien ne prouve encore que le chargeur de contenu du jeu accepte ces fichiers. Les points que
je surveillerais en premier : `minecraft:beef` + `minecraft:consumable` sur un item de 64
(la combinaison existe en vanilla), les 8 variantes du panneau, et
`assets/minecolonies/equipment/build_goggles.json` (schéma lu sur
`assets/minecraft/equipment/leather.json`, jamais écrit par le port jusqu'ici).
