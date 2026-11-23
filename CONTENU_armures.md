# CONTENU — lot `armures` : 13 armures + 4 maillages de tamis

Port de **contenu pur** de MineColonies 1.20.1 vers Horizon 26.3. **Aucune compilation, aucun
`cargo`, aucun test lancé** (le brief l'interdit : c'est l'orchestrateur qui compile et qui renvoie
l'erreur). Tout ce qui suit est du JSON et des PNG, relu par script (§9).

- **17 / 17 items traités.** Les 17 ids du brief existent dans `ModItemsInitializer.java` : 0 introuvable.
- **80 fichiers écrits** : `4 × 17 = 68` pour les items (16 JSON + 1 PNG chacun), 4 JSON de texte
  d'équipement, 7 PNG de couche, 1 fichier de langue. Soit **56 JSON et 24 PNG**, ces derniers copiés
  de la source au bit près (SHA-256 vérifié, §4).
- Rien de suivi par git n'a été modifié de mon côté : ce sont **80 ajouts** (`git status` ne montre que
  des `??` pour ces chemins). `en_us.json`, `data/minecolonies/recipe/`, `src/`, `Cargo.toml` : non touchés.
- Une **découverte qui change le livrable** : deux familles de fichiers que le brief ne nomme pas sont
  obligatoires pour que ces items s'affichent (§7). Elles sont écrites, et signalées.

## 1. Les 17 ids, vérifiés dans la source avant d'écrire

| id | registre | construit ligne | classe | matériau / propriétés |
| --- | --- | --- | --- | --- |
| `pirate_hat` | `ModItemsInitializer.java:282` | `:116` | `ItemPirateGear` | `PIRATE_ARMOR_1` — `ItemPirateGear.java:16-21` |
| `pirate_top` | `:283` | `:117` | `ItemPirateGear` | `PIRATE_ARMOR_1` |
| `pirate_leggins` | `:284` | `:118` | `ItemPirateGear` | `PIRATE_ARMOR_1` |
| `pirate_boots` | `:285` | `:119` | `ItemPirateGear` | `PIRATE_ARMOR_1` |
| `pirate_cap` | `:287` | `:121` | `ItemPirateGear` | `PIRATE_ARMOR_2` — `ItemPirateGear.java:23-28` |
| `pirate_chest` | `:288` | `:122` | `ItemPirateGear` | `PIRATE_ARMOR_2` |
| `pirate_legs` | `:289` | `:123` | `ItemPirateGear` | `PIRATE_ARMOR_2` |
| `pirate_shoes` | `:290` | `:124` | `ItemPirateGear` | `PIRATE_ARMOR_2` |
| `plate_armor_helmet` | `:292` | `:126` | `ItemPlateArmor` | `PLATE_ARMOR` — `ItemPlateArmor.java:18-23` |
| `plate_armor_chest` | `:293` | `:127` | `ItemPlateArmor` | `PLATE_ARMOR` |
| `plate_armor_legs` | `:294` | `:128` | `ItemPlateArmor` | `PLATE_ARMOR` |
| `plate_armor_boots` | `:295` | `:129` | `ItemPlateArmor` | `PLATE_ARMOR` |
| `santa_hat` | `:298` | `:111` | `ItemSantaHead` | `SANTA_HAT` — `ItemSantaHead.java:18-23` |
| `sifter_mesh_string` | `:304` | `:131` | `ItemSifterMesh` | `.durability(500).setNoRepair()` |
| `sifter_mesh_flint` | `:305` | `:132` | `ItemSifterMesh` | `.durability(1000).setNoRepair()` |
| `sifter_mesh_iron` | `:306` | `:133` | `ItemSifterMesh` | `.durability(1500).setNoRepair()` |
| `sifter_mesh_diamond` | `:307` | `:134` | `ItemSifterMesh` | `.durability(2000).setNoRepair()` |

Les quatre classes sont des sous-classes **nues** : `ItemPirateGear extends ArmorItem`
(`ItemPirateGear.java:14`), `ItemPlateArmor extends ArmorItem` (`:16`), `ItemSantaHead extends
ArmorItem` (`:16`), `ItemSifterMesh extends AbstractItemMinecolonies` (`ItemSifterMesh.java:8`) et
`AbstractItemMinecolonies extends Item` avec **0 `@Override`** (`AbstractItemMinecolonies.java:8-25`).
Tout le contenu est donc dans le `ArmorMaterial` ou dans `Item.Properties` — rien de comportemental.

## 2. Le tableau, une ligne par item

Légende de la colonne « fichiers » : les quatre chemins sont, pour l'id `X`,
`D` = `data/minecolonies/horizon/item/X.json`, `I` = `assets/minecolonies/items/X.json`,
`M` = `assets/minecolonies/models/item/X.json`, `T` = `assets/minecolonies/textures/item/X.png`.

| id | fichiers | SHA-256 source = copie | composants : où ils sont lus | recette |
| --- | --- | --- | --- | --- |
| `pirate_hat` | D I M T | `22910727…d58eb` (§4) | `ItemPirateGear.java:16-21` + `MineColoniesArmorMaterial.java:21-26,57-98` | **non** (§6) |
| `pirate_top` | D I M T | `e425d7c1…1cf0` | idem, pièce `CHESTPLATE` | **non** (§6) |
| `pirate_leggins` | D I M T | `70dc5dbe…b0db4` | idem, pièce `LEGGINGS` | **non** (§6) |
| `pirate_boots` | D I M T | `8d23470e…15e2` | idem, pièce `BOOTS` | **non** (§6) |
| `pirate_cap` | D I M T | `31d8c374…b380c` | `ItemPirateGear.java:23-28` (`PIRATE_ARMOR_2`), `HELMET` | **non** (§6) |
| `pirate_chest` | D I M T | `3271a2fd…0fbdb` | idem, `CHESTPLATE` | **non** (§6) |
| `pirate_legs` | D I M T | `4f2534f6…af595` | idem, `LEGGINGS` | **non** (§6) |
| `pirate_shoes` | D I M T | `b119b037…5e122` | idem, `BOOTS` | **non** (§6) |
| `plate_armor_helmet` | D I M T | `f3cdd8f3…5e08c` | `ItemPlateArmor.java:18-23`, `HELMET` | **non** (§6) |
| `plate_armor_chest` | D I M T | `44319eff…48ad9` | idem, `CHESTPLATE` | **non** (§6) |
| `plate_armor_legs` | D I M T | `214ea3ea…a9838` | idem, `LEGGINGS` | **non** (§6) |
| `plate_armor_boots` | D I M T | `6057ea41…92641` | idem, `BOOTS` | **non** (§6) |
| `santa_hat` | D I M T | `2a329c9d…a0ea7` | `ItemSantaHead.java:18-23` (réparation `Ingredient.EMPTY`) | **non** (§6) |
| `sifter_mesh_string` | D I M T | `0f5d0152…6fa4e5` | `ModItemsInitializer.java:131` + `ItemSifterMesh.java:15-20` | **non** (§6) |
| `sifter_mesh_flint` | D I M T | `5e1a0d75…245945` | `:132` + idem | **non** (§6) |
| `sifter_mesh_iron` | D I M T | `1a649506…662a11` | `:133` + idem | **non** (§6) |
| `sifter_mesh_diamond` | D I M T | `a271e5b3…f1aa6` | `:134` + idem | **non** (§6) |

Rien n'est déclaré non porté : les 17 items sont écrits en entier. Ce qui **n'a pas pu être établi**
est commun aux 17 et listé au §8 (deux points, dont un que je n'ai pas pu trancher sans lancer le jeu).

## 3. Les valeurs, et la ligne qui les donne

### 3.1 Durabilité : une multiplication, pas un nombre inventé

`MineColoniesArmorMaterial.getDurabilityForType` (`MineColoniesArmorMaterial.java:57-60`) vaut
`HEALTH_FUNCTION_FOR_TYPE.get(type) * durabilityMultiplier`, avec la table
`BOOTS 13 · LEGGINGS 15 · CHESTPLATE 16 · HELMET 11` (`:21-26`). Le 26.3 fait exactement pareil :
`Item$Properties.humanoidArmor` appelle `ArmorType.getDurability(material.durability())`, et
`ArmorType.getDurability(n)` rend `unitDurability × n` avec les mêmes unités (`11/16/15/13` dans
l'ordre de l'enum, relu dans le bytecode de `net/minecraft/world/item/equipment/ArmorType.class` du
jar 26.3 ; `getDurability` y est `unitDurability * arg`). Les deux règles coïncident, donc le nombre
Java passe tel quel : `max_damage = unité_de_la_pièce × durabilité_du_matériau`.

`durability(int)` de 26.3 pose aussi `MAX_STACK_SIZE = 1` et `DAMAGE = 0` : c'est l'origine du
`"max_stack_size": 1` du fichier (`Item$Properties.durability`, bytecode du jar 26.3).

| id | pièce | gabarit (`template`) | `max_damage` | armure | robustesse | enchantabilité | son d'équipement | réparation | `asset_id` |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- | --- |
| `pirate_hat` | casque | `minecraft:leather_helmet` | 363 | 2 | 0 | 5 | `…armor.equip_leather` | `minecraft:diamond` | `minecolonies:pirate` |
| `pirate_top` | plastron | `minecraft:leather_chestplate` | 528 | 6 | 0 | 5 | `…equip_leather` | `minecraft:diamond` | `minecolonies:pirate` |
| `pirate_leggins` | jambières | `minecraft:leather_leggings` | 495 | 5 | 0 | 5 | `…equip_leather` | `minecraft:diamond` | `minecolonies:pirate` |
| `pirate_boots` | bottes | `minecraft:leather_boots` | 429 | 2 | 0 | 5 | `…equip_leather` | `minecraft:diamond` | `minecolonies:pirate` |
| `pirate_cap` | casque | `minecraft:leather_helmet` | 165 | 3 | **2** | 5 | `…equip_leather` | `minecraft:diamond` | `minecolonies:pirate2` |
| `pirate_chest` | plastron | `minecraft:leather_chestplate` | 240 | 8 | **2** | 5 | `…equip_leather` | `minecraft:diamond` | `minecolonies:pirate2` |
| `pirate_legs` | jambières | `minecraft:leather_leggings` | 225 | 6 | **2** | 5 | `…equip_leather` | `minecraft:diamond` | `minecolonies:pirate2` |
| `pirate_shoes` | bottes | `minecraft:leather_boots` | 195 | 3 | **2** | 5 | `…equip_leather` | `minecraft:diamond` | `minecolonies:pirate2` |
| `plate_armor_helmet` | casque | `minecraft:iron_helmet` | 407 | 3 | 0 | 9 | `…armor.equip_iron` | `minecraft:iron_ingot` | `minecolonies:plate_armor` |
| `plate_armor_chest` | plastron | `minecraft:iron_chestplate` | 592 | 8 | 0 | 9 | `…equip_iron` | `minecraft:iron_ingot` | `minecolonies:plate_armor` |
| `plate_armor_legs` | jambières | `minecraft:iron_leggings` | 555 | 6 | 0 | 9 | `…equip_iron` | `minecraft:iron_ingot` | `minecolonies:plate_armor` |
| `plate_armor_boots` | bottes | `minecraft:iron_boots` | 481 | 3 | 0 | 9 | `…equip_iron` | `minecraft:iron_ingot` | `minecolonies:plate_armor` |
| `santa_hat` | casque | `minecraft:leather_helmet` | 5500 | 0 | 0 | 5 | `…equip_leather` | **aucune** (`!minecraft:repairable`) | `minecolonies:santa_hat` |
| `sifter_mesh_string` | — | `minecraft:paper` | 500 | — | — | — | — | aucune | — |
| `sifter_mesh_flint` | — | `minecraft:paper` | 1000 | — | — | — | — | aucune | — |
| `sifter_mesh_iron` | — | `minecraft:paper` | 1500 | — | — | — | — | aucune | — |
| `sifter_mesh_diamond` | — | `minecraft:paper` | 2000 | — | — | — | — | aucune | — |

Sources de chaque colonne, toutes dans `MineColoniesArmorMaterial` sauf mention :

| valeur | où elle est lue |
| --- | --- |
| multiplicateur de durabilité (33 / 15 / 37 / 500) | `ItemPirateGear.java:16`, `:23` ; `ItemPlateArmor.java:18` ; `ItemSantaHead.java:18` |
| protection par pièce (2/6/5/2, 3/8/6/3, 3/8/6/3, 0) | `ItemPirateGear.java:17-20`, `:24-27` ; `ItemPlateArmor.java:19-22` ; `ItemSantaHead.java:19-22`, rendue par `getDefenseForType` (`:62-65`) |
| enchantabilité (5 / 5 / 9 / 5) | 4ᵉ argument du constructeur, rendue par `getEnchantmentValue` (`:67-70`) |
| son d'équipement | `SoundEvents.ARMOR_EQUIP_LEATHER` / `_IRON` passé au constructeur, rendu par `getEquipSound` (`:72-76`) ; ids = `item.armor.equip_leather` / `equip_iron` |
| robustesse (0 / **2** / 0 / 0) | 6ᵉ argument (`toughness`), rendue par `getToughness` (`:90-93`) |
| résistance au recul (0 partout) | 7ᵉ argument, `:95-98` → **aucune entrée écrite**, voir ci-dessous |
| ingrédient de réparation | `Ingredient.of(Items.DIAMOND)` (`ItemPirateGear.java:21,28`), `Items.IRON_INGOT` (`ItemPlateArmor.java:23`), `Ingredient.EMPTY` (`ItemSantaHead.java:23`), rendu par `getRepairIngredient` (`:78-82`) |

### 3.2 Ce que le Java 1.20.1 ne donne pas, et d'où ça vient

Trois choses du fichier ne sont **pas** dans `minecolonies-src` : elles appartiennent au format 26.3.
Elles sont lues dans le bytecode du jar `26.3` (`~/.minecraft/versions/26.3/26.3.jar`, host Debian,
`javap`) — c'est la règle « vanilla est la spécification » appliquée au format :

1. **l'id du modificateur d'attribut** : `ArmorMaterial.createAttributes` construit
   `Identifier.withDefaultNamespace("armor." + type.getName())` (recette de concaténation
   `armor.\u0001` dans le `BootstrapMethods` d'`ArmorMaterial.class`), d'où
   `minecraft:armor.helmet|chestplate|leggings|boots`. Les deux entrées (armure **et** robustesse)
   portent le **même** id, exactement comme dans le bytecode.
2. **la forme des composants** : `minecraft:attribute_modifiers` en liste de `{type, amount, id,
   operation, slot}` (`ItemAttributeModifiers.CODEC`), `minecraft:enchantable` = `{"value": n}`,
   `minecraft:repairable` = `{"items": …}`, `minecraft:equippable` = `{asset_id, slot, equip_sound}`.
   Ils sont lus par le moteur du port : `crates/horizon-items/src/items.rs:962-984,1033-1039` et
   `enchant.rs:506-507` ; `modifier_rows` (`item_data.rs:42-44`) donne `type/id/amount/operation/slot`.
3. **le `slot` du groupe** : `EquipmentSlotGroup.bySlot(slot)` → `head`, `chest`, `legs`, `feet`
   (valeurs reconnues par `crates/horizon-client/src/mobs/equip.rs:190-215`).

**Aucune entrée de résistance au recul n'est écrite** : `createAttributes` ne l'ajoute que si
`knockbackResistance > 0` (`ifle 135` dans le bytecode), et les quatre matériaux valent `0F`
(`ItemPirateGear.java:21,28`, `ItemPlateArmor.java:23`, `ItemSantaHead.java:23`). Écrire une entrée à
0 serait un ajout, pas une copie.

**`santa_hat` n'a pas de réparation** : `Ingredient.EMPTY` (`ItemSantaHead.java:23`) ⇒ le composant
`minecraft:repairable` du gabarit est **retiré** (`"!minecraft:repairable": {}`, forme lue par
`properties.rs:96-105`). Une entrée `{"items": []}` aurait dit autre chose.

### 3.3 Les maillages : ce que le Java porte vraiment

Rien qu'une durabilité. `new Item.Properties().durability(N).setNoRepair()`
(`ModItemsInitializer.java:131-134`), dans une classe à **0 `@Override`** (`ItemSifterMesh.java:15-20`,
`AbstractItemMinecolonies.java:8-25`). Donc : `max_damage` = 500/1000/1500/2000, `max_stack_size` 1
(conséquence de `durability`, cf. §3.1), **et rien d'autre** — ni `equippable`, ni attribut, ni
`repairable` (le gabarit `minecraft:paper` n'en porte pas ; c'est `setNoRepair()`). C'est le motif
déjà en place pour `assistanthammer_gold.json` (même famille d'item, durabilité 200).

### 3.4 Le gabarit (`template`), et pourquoi celui-là

Le gabarit ne donne que la **forme** de l'objet au moteur ; tous les composants d'armure sont
réécrits. J'ai pris le gabarit de la famille du matériau : `minecraft:leather_<pièce>` pour les deux
jeux de pirate et pour le bonnet du père Noël (son d'équipement `leather`, comme en Java), et
`minecraft:iron_<pièce>` pour la plate armor (son `iron`). C'est aussi le gabarit le plus pauvre en
composants : `Items.LEATHER_HELMET` de 26.3 n'est qu'un `humanoidArmor(ArmorMaterials.LEATHER,
HELMET)` (relu dans le bytecode de `Items.class`), sans composant supplémentaire à retirer. Le seul
composant laissé au gabarit est `minecraft:damage: 0`, que `durability` pose aussi.

## 4. Empreintes SHA-256 (source → copie)

Relevées à la source (`minecolonies-src/src/main/resources/assets/minecolonies/textures/`) et sur la
copie du port, avec `sha256sum`. **17 / 17 identiques, 0 écart** (le script de §9 le revérifie en
lisant les deux fichiers).

| id | source | copie | verdict |
| --- | --- | --- | --- |
| `pirate_hat` | `22910727066d4f2a4fc7086b2294bf04cc130bd0043690c524f2d09f8a2d58eb` | idem | identique |
| `pirate_top` | `e425d7c105eea80bf39ee16bb0c2c59afeb3f7ffd4f1a1b78244b57d91ab1cf0` | idem | identique |
| `pirate_leggins` | `70dc5dbe924728ec5d8dee668dbbcf028a7b9235066d0554e443c852cafb0db4` | idem | identique |
| `pirate_boots` | `8d23470ead27cd54fe7852b87e5a47948c2f8f3692b1b05aab05b72da21d15e2` | idem | identique |
| `pirate_cap` | `31d8c3743138ecf77351074004db996ccd208651dde9c52f578fdbd52f9b380c` | idem | identique |
| `pirate_chest` | `3271a2fdd49a635681d2067aa5ef1957d80bc001fe11733ef48372eec710fbdb` | idem | identique |
| `pirate_legs` | `4f2534f62e6bb2819a8949a6d675f7b1fded2015dabcab33a05901dbfd6af595` | idem | identique |
| `pirate_shoes` | `b119b037e8532338ef635d9eec5e0414525796c3c9c12fbd8b1c57381e25e122` | idem | identique |
| `plate_armor_helmet` | `f3cdd8f3f99995030ce458e67fbb62b9bc0cf70a5c38f141b5f986708595e08c` | idem | identique |
| `plate_armor_chest` | `44319eff138df20c7f1a18eeb2a2d999b4489887f8970d1f45fb875d22148ad9` | idem | identique |
| `plate_armor_legs` | `214ea3ea8d692a8055caaecf5eaedad6e4035b643b2a96fd66a1f2c36b6a9838` | idem | identique |
| `plate_armor_boots` | `6057ea41595156588f67087c4139bd921ffe6e79a507410c928515aad3ef2641` | idem | identique |
| `santa_hat` | `2a329c9d53627079d39139f6edff35352a087eaf1915ad45945fdb22815a0ea7` | idem | identique |
| `sifter_mesh_string` | `0f5d01529c36d8e36ab9fc0eeeb9c373bae39aba047d2d52bfb2de91536fa4e5` | idem | identique |
| `sifter_mesh_flint` | `5e1a0d75e9710e298b7234f1a5db6082e6dfc9f00c36bdd23a609ff583245945` | idem | identique |
| `sifter_mesh_iron` | `1a649506711cf5fc87472978ac5165949fceefc0539a10a70a8fbd4331662a11` | idem | identique |
| `sifter_mesh_diamond` | `a271e5b31b1cf21ae16862ee26a4661f59429ac8f3707c770dfdb8e4108f1aa6` | idem | identique |

Couches portées sur le corps (§7), copiées de `textures/models/armor/` :

| asset | couche 26.3 | fichier source | SHA-256 | verdict |
| --- | --- | --- | --- | --- |
| `pirate` | `humanoid` | `pirate_layer_1.png` | `40516f2b79f2ad89ee4989e1cbe2b552f68d8b84f04994f3c89aed2ab55c0420` | identique |
| `pirate` | `humanoid_leggings` | `pirate_layer_2.png` | `3a3f6115f2a882bcc60b5cf355b8af61575b7743f912481cdcb0500a6d3f3cb2` | identique |
| `pirate2` | `humanoid` | `pirate2_layer_1.png` | `910f6d4cdc5368c072f4e1d7a955f594b0e78280fb0d0c4af4fc09eaf956dbe5` | identique |
| `pirate2` | `humanoid_leggings` | `pirate2_layer_2.png` | `b1d035cfa99690de4f126a7bc2fb45e5822fcfeb05b85081d7abf09f9f224aa6` | identique |
| `plate_armor` | `humanoid` | `plate_armor_layer_1.png` | `29ee95fdc07cf37235e10a463c773bba94260645d2700d49868d05a11f40a656` | identique |
| `plate_armor` | `humanoid_leggings` | `plate_armor_layer_2.png` | `c9712c5a8a25a8b0c5ff5b932e233a3c157b14c8f6b222eceef1a93df04026da` | identique |
| `santa_hat` | `humanoid` | `santa_hat_layer_1.png` | `8949a510755fed51795d6caed39315a6dc380ef3a1e120679d527c22714e5203` | identique |

## 5. Langue

`LANG_content_armures.json` : **17 clés `en_us`**, section `fr_fr` **vide**.

Les libellés sont copiés de `src/main/resources/assets/minecolonies/lang/manual_en_us.json`, lignes
**1134, 1135, 1136, 1137, 1139, 1140, 1141, 1142** (les pirates), **1144, 1145, 1146, 1147** (la
plate armor), **1162** (`santa_hat`), **2145, 2146, 2147, 2148** (les maillages). Clé
`item.minecolonies.<id>`, la forme des autres lots.

Aucune traduction française n'existe dans le checkout (un seul fichier de langue, anglais) : **rien
n'est inventé**, `fr_fr` reste `{}` comme dans les `LANG_content_*.json` déjà présents.

## 6. Recettes : **aucune des 17 n'en a**

Ce n'est pas une omission, les 17 items n'ont pas de recette dans la source :

1. `src/datagen/generated/minecolonies/data/minecolonies/recipes/` contient **158 fichiers**, et
   **aucun** ne cite un de ces ids (recherche des 17 ids `minecolonies:…` dans les 158 : 0 fichier).
2. `DefaultRecipeProvider.java` ne nomme **aucun** de leurs champs (`ModItems.pirateHelmet_1`,
   `pirateChest_1`, `plateArmorHelmet`, `santaHat`, `sifterMeshString`…) : sur `src/main/java`, ces
   symboles n'apparaissent que dans `ModItemsInitializer`, `ModItems`, `ModCreativeTabs`,
   `RaiderMobUtils`, `DefaultResearchProvider`, `DefaultEntityLootProvider`,
   `DefaultItemTagsProvider`, `DefaultSifterCraftingProvider`, `CitizenDataView` — **jamais** dans un
   `RecipeProvider`. Le second fournisseur, `CustomRecipeProvider.java`, ne les cite pas non plus.
3. Ils s'obtiennent autrement, ce que la source dit explicitement :
   - armures de pirate : **butin de raid**, `DefaultEntityLootProvider.java:110-117` (poids 5,
     qualité 1, sur `CHIEFPIRATE`, et `:153-160` pour la variante drowned) ;
   - maillages : **consommables du tamis**, `DefaultSifterCraftingProvider.java:53` (string, palier 1),
     `:63` (flint, palier 3), et suivants pour iron/diamond ;
   - `santa_hat` : pas de recette, il est fabriqué par le code (`CitizenDataView.java:652`).

L'orchestrateur n'a donc **rien à écrire** dans `data/minecolonies/recipe/` pour ce lot. À noter pour
lui : sans recette, ces items ne sont atteignables en jeu que par le butin de raid — un simple
`give` les montre.

## 7. Deux familles de fichiers que le brief ne nommait pas, et qui sont obligatoires

Écrites quand même, avec leur preuve — sans elles les 17 items n'affichent **rien** :

1. **`assets/minecolonies/items/<id>.json`** (17 fichiers). En 26.3 le modèle d'item n'est pas
   choisi par convention : un fichier de définition le désigne. Forme, prise sur un item déjà porté
   (`assets/minecolonies/items/apple_pie.json`) :
   `{"model": {"type": "minecraft:model", "model": "minecolonies:item/<id>"}}`. Le dossier contient
   déjà 146 de ces fichiers ; sans le mien, `assets/minecolonies/models/item/<id>.json` ne serait
   jamais lu.
2. **`assets/minecolonies/equipment/*.json` + `textures/entity/equipment/...`** (4 JSON, 7 PNG).
   `minecraft:equippable.asset_id` **doit** résoudre, sinon l'armure portée n'a pas de couche : la
   règle de résolution est celle de `crates/horizon-client/examples/mod_port_probe.rs:53-62`
   (`assets/<ns>/equipment/<id>.json`, puis `assets/<ns>/textures/entity/equipment/<couche>/<texture>.png`
   pour `humanoid` et `humanoid_leggings`). Le port avait déjà ce motif pour `build_goggles`
   (`assets/minecolonies/equipment/build_goggles.json` + `textures/entity/equipment/humanoid/build_goggles.png`).
   Un seul asset par **matériau** (comme la vanilla) : `pirate`, `pirate2`, `plate_armor`,
   `santa_hat`. `santa_hat` n'a que `humanoid` : la source ne fournit qu'une couche
   (`santa_hat_layer_1.png`), pas de `_layer_2`.

Aucun de ces chemins n'existait avant moi (vérifié avant d'écrire, `assert` dans le script de
génération) : **0 écrasement**, donc 0 conflit avec les autres agents.

## 8. Ce qui n'a pas pu être établi

1. **Le rendu en jeu n'a pas été observé.** Je ne compile pas et ne lance pas le jeu (brief). Les
   couches d'armure de 1.20.1 sont des planches **64×32** (vérifié : `pirate_layer_1.png` et les six
   autres), la même disposition que les couches `humanoid`/`humanoid_leggings` de 26.3, et le port
   applique déjà ce mapping pour `build_goggles` — mais « cela doit s'afficher » n'est pas « cela
   s'affiche ». C'est le premier point à regarder si une armure sort sans texture sur le corps.
2. **Le catalogue d'assets n'est pas vérifié par moi** : je n'ai pas pu exécuter
   `cargo horizon-mod check` (pas de toolchain dans ce conteneur, et le brief réserve la compilation à
   l'orchestrateur). Les seules choses garanties sont : JSON valide, chemins conformes au motif des
   fichiers déjà présents, SHA-256 identiques à la source.
3. **Rien d'autre n'est incertain** : les 17 ids existent, les valeurs sont toutes tracées à une ligne
   Java, les 17 textures sont bit pour bit celles de la source, et l'absence de recette est mesurée
   sur les 158 fichiers générés.

## 9. Vérification (rejouable)

Le script de génération et le vérificateur étaient transitoires (hors du port, supprimés après usage :
aucun fichier en dehors des 80 du §1). Le vérificateur a rendu `PROBLEMES: 0` sur les contrôles
suivants, pour les 17 items :

- les 4 fichiers existent (`data/…/horizon/item`, `items/`, `models/item/`, `textures/item`) ;
- la définition d'item pointe un modèle **existant**, dont le `layer0` pointe une texture
  **existante**, dont le SHA-256 est celui de la source ;
- la clé `item.minecolonies.<id>` existe dans `LANG_content_armures.json` ;
- chaque `minecraft:equippable.asset_id` déclaré a bien son `assets/minecolonies/equipment/<id>.json`,
  et chaque couche de cet asset a son PNG, au SHA-256 de la source ;
- les 56 fichiers JSON se relisent (`json.load`).

Rejouable sans script, les deux contrôles qui comptent le plus (JSON valide, PNG identiques à la source) :

```sh
cd port-minecolonies
ids="pirate_hat pirate_top pirate_leggins pirate_boots pirate_cap pirate_chest pirate_legs pirate_shoes
plate_armor_helmet plate_armor_chest plate_armor_legs plate_armor_boots santa_hat
sifter_mesh_string sifter_mesh_flint sifter_mesh_iron sifter_mesh_diamond"
for i in $ids; do
  diff -q "assets/minecolonies/textures/item/$i.png" \
          "/workspace/minecolonies-src/src/main/resources/assets/minecolonies/textures/item/$i.png"
done                                                          # silence = 17 textures conformes
python3 -c "import json,glob; [json.load(open(f)) for f in glob.glob('data/minecolonies/horizon/item/*.json')
           + glob.glob('assets/minecolonies/items/*.json') + glob.glob('assets/minecolonies/models/item/*.json')
           + glob.glob('assets/minecolonies/equipment/*.json') + ['LANG_content_armures.json']]; print('JSON ok')"
```

`diff -q` rend les empreintes identiques sans passer par un hachage : c'est la même preuve que le
§4, en plus court.

