# CONTENU — lot `plats` : 19 plats + 2 items nus

Port de **contenu pur** de MineColonies (Java 1.20.1) vers Horizon 26.3. Sources : `/workspace/minecolonies-src`, port : `/workspace/port-minecolonies`.

- **21 items ecrits** : 19 plats (`ItemFood`/`ItemBowlFood`) + `mistletoe` + `magicpotion`.
- **84 fichiers** : 21 declarations de contenu, 21 definitions de modele d'item (26.3), 21 modeles, 21 textures — les 21 textures sont **octet pour octet** identiques a la source (`sha256sum` des deux cotes, tableau §3).
- 1 `LANG_plats.json` : 21 cles anglaises extraites par script de `manual_en_us.json`, `fr_fr` vide (la source n'a aucune traduction francaise).
- **Aucune compilation lancee** (consigne du brief : c'est l'orchestrateur qui compile).
- Pas touche a `data/minecolonies/recipe/`, ni a `assets/minecolonies/lang/en_us.json`, ni a `src/`.

## 1. La liste de 23 noms du brief : 4 ne sont pas de mon lot

Le brief annonce « les 19 plats » puis en cite **23**. Les 23 se separent ainsi : **19 plats portables** + **4 pains qui ne le sont pas**. Je n'ai pas tranche a l'oeil : chacun des quatre est une sous-classe qui surcharge `finishUsingItem`, et l'effet n'est decrit ni par `FoodProperties` ni par un composant 26.3 — il n'y a donc **aucune forme de contenu** qui le reproduise. `INVENTAIRE_MANQUES.md` §2.4, lignes 217-220, les classe deja « non ».

| id ecarte | classe et ligne | ce qui n'est pas exprimable | nutrition/saturation connues (non ecrites) |
| --- | --- | --- | --- |
| `milky_bread` | `ItemMilkyBread.java:48-56` | `entityLiving.curePotionEffects(...)` (`:52`) : retire tous les effets de potion | 5 / 0.6 (`ItemMilkyBread.java:29-32`) |
| `sugary_bread` | `ItemSugaryBread.java:50-58` | `removeEffect(MobEffects.POISON)` (`:54`). Son unique effet *declaratif* (`MOVEMENT_SPEED` 600 t, `:33`) serait exprimable, mais pas celui-ci | 6 / 0.7 (`:30-34`) |
| `golden_bread` | `ItemGoldenBread.java:49-57` | `entityLiving.heal(4)` (`:53`) : soin direct, pas un effet | 5 / 0.6 (`:30-33`) |
| `chorus_bread` | `ItemChorusBread.java:51-59` | `TeleportHelper.surfaceTeleport(...)` (`:55`) vers la surface ; plus `alwaysEat()` (`:34`) | 5 / 2.0 (`:31-35`) |

Les ecrire en `minecraft:food` seul aurait donne un objet qui **mange** sans faire ce que la source fait, sans erreur et sans trace : c'est exactement ce que la regle 4 interdit. Ils restent **non portes**, avec leur raison, plutot que devines.

Les deux **items nus** sont ceux que `INVENTAIRE_MANQUES.md:262` designe : « Les 38 items portables : 13 armures + 4 maillages de tamis + 19 plats + `mistletoe` + `magicpotion` » — soit `mistletoe` (`:233`) et `magicpotion` (`:234`), les deux seules sous-classes **nues** de `Item` du lot (`AbstractItemMinecolonies` n'a aucun `@Override`, `AbstractItemMinecolonies.java:8-25`).

## 2. Forme retenue

Legende des quatre fichiers par item (chemins complets, `<id>` = nom de l'item) :

- **C** = `data/minecolonies/horizon/item/<id>.json`
- **D** = `assets/minecolonies/items/<id>.json`
- **M** = `assets/minecolonies/models/item/<id>.json`
- **T** = `assets/minecolonies/textures/item/food/<id>.png` (items nus : `textures/item/<id>.png`)

| question | reponse et source |
| --- | --- |
| forme du fichier de contenu | celle de `data/minecolonies/horizon/item/apple_pie.json` (l'exemple du brief) : `template` + `minecraft:food` + `minecraft:consumable` |
| `template` des 19 plats | `minecraft:beef` — meme gabarit que `apple_pie.json` et `cheese_pizza.json` : item de nourriture vanille, pile 64 ; les nombres de MineColonies ecrasent `minecraft:food` |
| `template` des 2 items nus | `minecraft:paper` — `Item.Properties()` nu (`ItemMistletoe.java:17`, `ItemMagicPotion.java:15`) ; aucun composant |
| `saturation` | `nutrition × saturationMod × 2` (forme 26.3), regle deja suivie par les 41 plats du port |
| `consume_seconds` | `1,6 s × max(1, tier)` : `ItemFood.java:73-76`, `ItemBowlFood.java:68-71` (`super.getUseDuration` = 32 ticks) |
| bol rendu | `minecraft:use_remainder` = `minecraft:bowl` pour `lamb_stew` seul : `ItemBowlFood.java:43-51` |
| modele | `minecraft:item/generated` + `layer0 = minecolonies:item/food/<id>` : `DefaultItemModelProvider.java:45-50` (`getAllFoods()`, `ModItems.java:186-254`), avec les 19 ids presents aux lignes 194, 211, 236-252 |
| definition de modele 26.3 (`D`) | `{"model": {"type": "minecraft:model", "model": "minecolonies:item/<id>"}}`, comme les 41 plats deja portes |
| modeles des items nus | copies **verbatim** de `models/item/{mistletoe,magicpotion}.json` ; `diff` = **une seule ligne** : `"item/generated"` → `"minecraft:item/generated"` (namespace explicite exige en 26.3) |
| cle de langue | `item.minecolonies.<id>`, valeur exacte de `manual_en_us.json` (extraction par `json.load`, pas de recopie a la main) |

Le port a deux formes d'aliment en circulation (`minecraft:beef` sans `can_always_eat` pour `apple_pie`/`cheese_pizza`, `minecraft:bread` avec `can_always_eat: false` et parfois `animation: eat` pour les plats du lot `content_items_c`). J'ai suivi **la premiere**, celle que le brief cite comme exemple, et je l'ai appliquee aux 21 lignes sans exception. Les valeurs numeriques, elles, concordent avec les deux : `fried_rice.json` (tier 3, deja porte) donne 13 / 6.5 / 4.8, exactement ce que produit ma regle.

## 3. Les 21 items

| id | fichiers | nutrition / saturation (source) | tier → `consume_seconds` | SHA-256 texture (port = source) | recette (generateur) |
| --- | --- | --- | --- | --- | --- |
| `flatbread` | C D M T | **6 / 1.2** — `ModItemsInitializer.java:147` (`ItemFood`) | 1 → 1.6 s | `b149d456596654618bcac01e95ba0071f82c9422963e2d9a09052f019dcc58a4` | oui — `DefaultBakerCraftingProvider.java:208` |
| `lembas_scone` | C D M T | **8 / 4** — `ModItemsInitializer.java:160` (`ItemFood`) | 2 → 3.2 s | `ed426cde5f85e94f5f41200826d829a514b93c7af0fce1773a077cf3765c5b32` | oui — `DefaultBakerCraftingProvider.java:178` |
| `borscht` | C D M T | **9 / 4.5** — `ModItemsInitializer.java:172` (`ItemFood`) | 2 → 3.2 s | `cfe11438f5b47fa77cc583274961afc79c02e5acb172e9d3f0732d4b52ff7ac6` | oui — `DefaultChefCraftingProvider.java:144` |
| `hand_pie` | C D M T | **13 / 6.5** — `ModItemsInitializer.java:175` (`ItemFood`) | 3 → 4.8 s | `9377d48d70bfe26b43f14c2ef937ae7d1a3848873d36a1e97bb3245c4ef191b4` | oui — `DefaultChefCraftingProvider.java:116` |
| `mintchoco_cheesecake` | C D M T | **13 / 6.5** — `ModItemsInitializer.java:176` (`ItemFood`) | 3 → 4.8 s | `4cf35386613002df26b50956e8634a3ad2e79915dc5192953a653b46418bb9ef` | oui — `DefaultBakerCraftingProvider.java:237` |
| `schnitzel` | C D M T | **13 / 6.5** — `ModItemsInitializer.java:177` (`ItemFood`) | 3 → 4.8 s | `1e037d085f49997cf44a44e75ce495520b0d2f08fe4865a3fecec5aeebe44ca0` | oui — `DefaultChefCraftingProvider.java:184` |
| `steak_dinner` | C D M T | **12 / 6** — `ModItemsInitializer.java:178` (`ItemFood`) | 3 → 4.8 s | `c496920a9ea931022d6d42ad25c8c3f5a0323e9c26612d7a42d8effa35e8ce4c` | oui — `DefaultChefCraftingProvider.java:198` |
| `lamb_stew` | C D M T | **13 / 6.5** — `ModItemsInitializer.java:187` (`ItemBowlFood`) | 3 → 4.8 s + `use_remainder: bowl` | `ff3923c1b59d1dcea66be9bffb839aaf94b844cbe7430d27c554c2e3823c73d1` | oui — `DefaultChefCraftingProvider.java:128` |
| `fish_dinner` | C D M T | **12 / 6** — `ModItemsInitializer.java:188` (`ItemFood`) | 3 → 4.8 s | `c91ba26e989ef94c6dbc1c4c607c78f9e122aed039fc1520591dec9ca9284db9` | oui — `DefaultChefCraftingProvider.java:158` |
| `sushi_roll` | C D M T | **13 / 6.5** — `ModItemsInitializer.java:197` (`ItemFood`) | 3 → 4.8 s | `84e9089868642e4997bbcd50d3dc4dea76d2107106d828618c109c5f48bf2733` | oui — `DefaultChefCraftingProvider.java:104` |
| `ramen` | C D M T | **13 / 6.5** — `ModItemsInitializer.java:198` (`ItemFood`) | 3 → 4.8 s | `e919fbc22a3421d52532f024eea367c03985bfe6f0944d54983f5bdedda89782` | oui — `DefaultChefCraftingProvider.java:171` |
| `eggplant_dolma` | C D M T | **12 / 6** — `ModItemsInitializer.java:209` (`ItemFood`) | 3 → 4.8 s | `b0a006a95b7093af6e7eac640665ca10039889e7ac836e90c3c7a0903ecbe627` | oui — `DefaultChefCraftingProvider.java:79` |
| `stuffed_pita` | C D M T | **13 / 6.5** — `ModItemsInitializer.java:210` (`ItemFood`) | 3 → 4.8 s | `ba3b53217db9f5afcccff4b6a5700fe7b186f236fc50d3598f7ebaf78bc7ae92` | oui — `DefaultChefCraftingProvider.java:92` |
| `mushroom_pizza` | C D M T | **12 / 6** — `ModItemsInitializer.java:211` (`ItemFood`) | 3 → 4.8 s | `253053a87a43587fe205c693e2a11ece196216e0a149ed97d76320723e1731ca` | oui — `DefaultBakerCraftingProvider.java:248` |
| `pita_hummus` | C D M T | **12 / 6** — `ModItemsInitializer.java:220` (`ItemFood`) | 3 → 4.8 s | `8f35cf5d134fe31a020ee9ae4241577483e14a924ba875606912036d9ac6546b` | oui — `DefaultChefCraftingProvider.java:66` |
| `spicy_eggplant` | C D M T | **12 / 6** — `ModItemsInitializer.java:221` (`ItemFood`) | 3 → 4.8 s | `7735273ad5ce61c00e900dac25522c4437ac76d693b82757d0a3f6045d9665d2` | oui — `DefaultChefCraftingProvider.java:226` |
| `stew_trencher` | C D M T | **13 / 6.5** — `ModItemsInitializer.java:228` (`ItemFood`) | 3 → 4.8 s | `3780c53b981c52158d059e3b3125550e51ea61194a4d3ddd4f6a92b981026353` | oui — `DefaultChefCraftingProvider.java:42` |
| `stuffed_pepper` | C D M T | **13 / 6.5** — `ModItemsInitializer.java:229` (`ItemFood`) | 3 → 4.8 s | `23738477a4d087cfed97ccc0955fd13e6f487ceeb12369332369ddb6c66ed2ff` | oui — `DefaultChefCraftingProvider.java:53` |
| `tacos` | C D M T | **13 / 6.5** — `ModItemsInitializer.java:230` (`ItemFood`) | 3 → 4.8 s | `f85fb893105faa7db012d7111ae2e0d128951eb6ee779f7a9ec89888bfc640a0` | oui — `DefaultChefCraftingProvider.java:213` |
| `mistletoe` | C D M T | aucun aliment — `ItemMistletoe.java:17` (stacksTo(STACKSIZE)), `Constants.java:23` (STACKSIZE = 64) | — | `595bc825bb53b410a3d1ae69a668dfa4d1ec68265e506423a934c4199620e5b3` | aucune — aucun generateur ne cite `mistletoe` (`grep -rn` sur `core/generation/` : 0 hit) |
| `magicpotion` | C D M T | aucun aliment — `ItemMagicPotion.java:15` (stacksTo(16)) | — | `5120006ecfb28ae9a5519ef1a99a6ef69cb3196a16cce3ff97df16a9133edfcb` | `DefaultAlchemistCraftingProvider.java:40` |

Aucune texture n'a ete renommee : les 21 fichiers sont des copies du meme chemin de la source, et l'empreinte du port egale celle de la source dans les 21 cas (verifie deux fois : dans le script de copie par `assert`, puis par `sha256sum` en ligne de commande).

## 4. Langue

`LANG_plats.json` (racine du port, l'orchestrateur fusionnera) : 21 cles, section `en_us` triee alphabetiquement, section `fr_fr` **vide**. La source ne contient qu'un fichier de langue, `manual_en_us.json` : il n'existe aucune valeur francaise a copier, et en inventer une serait une valeur sans source.

## 5. Ce qui n'a pas pu etre etabli, et ce qui reste a faire

1. **Compilation non lancee** : le brief l'interdit a ce lot. Les JSON ont ete verifies syntactiquement (21 + 21 + 21 fichiers relus par `json.load`, 0 erreur), pas par le moteur.
2. **Atlas absent** : `assets/minecraft/atlases/` n'existe pas dans le port. Sans lui, aucune texture de ce lot (ni des 41 plats precedents) ne sera trouvee. Ce n'est pas un fichier de mon lot ; signale par le lot `content_items_c` deja, et toujours ouvert.
3. **Comportement non porte, par construction** : `ItemFood` ajoute une infobulle de tier (`ItemFood.java:44-51`) et une image d'infobulle construite depuis les recettes (`ItemFood.java:53-70`), `getUseDuration` est du code (`:72-76`). Le contenu ne reproduit que nutrition, saturation, duree de consommation et bol residuel. Rien de tout cela n'est un champ JSON, donc ce n'est pas une omission mais une limite de la route contenu.
4. **`mistletoe` sans recette** : `grep -rn mistletoe src/main` (hors `ModItems.java` et `ModItemsInitializer.java`) rend **0 hit** ; il n'y a ni generateur de recette ni fichier de recette a convertir. Il n'apparait que comme **ingredient** de `magicpotion` (`DefaultAlchemistCraftingProvider.java:41`).
5. **Les recettes des 19 plats ne sont pas de mon lot** : `data/minecolonies/recipe/` appartient a un autre agent. Les generateurs existent et sont cites au §3 ; je n'en ai ecrit aucun.

## 6. Emplacements ecrits

Les 84 fichiers, en clair :

- `flatbread` : `data/minecolonies/horizon/item/flatbread.json`, `assets/minecolonies/items/flatbread.json`, `assets/minecolonies/models/item/flatbread.json`, `assets/minecolonies/textures/item/food/flatbread.png`
- `lembas_scone` : `data/minecolonies/horizon/item/lembas_scone.json`, `assets/minecolonies/items/lembas_scone.json`, `assets/minecolonies/models/item/lembas_scone.json`, `assets/minecolonies/textures/item/food/lembas_scone.png`
- `borscht` : `data/minecolonies/horizon/item/borscht.json`, `assets/minecolonies/items/borscht.json`, `assets/minecolonies/models/item/borscht.json`, `assets/minecolonies/textures/item/food/borscht.png`
- `hand_pie` : `data/minecolonies/horizon/item/hand_pie.json`, `assets/minecolonies/items/hand_pie.json`, `assets/minecolonies/models/item/hand_pie.json`, `assets/minecolonies/textures/item/food/hand_pie.png`
- `mintchoco_cheesecake` : `data/minecolonies/horizon/item/mintchoco_cheesecake.json`, `assets/minecolonies/items/mintchoco_cheesecake.json`, `assets/minecolonies/models/item/mintchoco_cheesecake.json`, `assets/minecolonies/textures/item/food/mintchoco_cheesecake.png`
- `schnitzel` : `data/minecolonies/horizon/item/schnitzel.json`, `assets/minecolonies/items/schnitzel.json`, `assets/minecolonies/models/item/schnitzel.json`, `assets/minecolonies/textures/item/food/schnitzel.png`
- `steak_dinner` : `data/minecolonies/horizon/item/steak_dinner.json`, `assets/minecolonies/items/steak_dinner.json`, `assets/minecolonies/models/item/steak_dinner.json`, `assets/minecolonies/textures/item/food/steak_dinner.png`
- `lamb_stew` : `data/minecolonies/horizon/item/lamb_stew.json`, `assets/minecolonies/items/lamb_stew.json`, `assets/minecolonies/models/item/lamb_stew.json`, `assets/minecolonies/textures/item/food/lamb_stew.png`
- `fish_dinner` : `data/minecolonies/horizon/item/fish_dinner.json`, `assets/minecolonies/items/fish_dinner.json`, `assets/minecolonies/models/item/fish_dinner.json`, `assets/minecolonies/textures/item/food/fish_dinner.png`
- `sushi_roll` : `data/minecolonies/horizon/item/sushi_roll.json`, `assets/minecolonies/items/sushi_roll.json`, `assets/minecolonies/models/item/sushi_roll.json`, `assets/minecolonies/textures/item/food/sushi_roll.png`
- `ramen` : `data/minecolonies/horizon/item/ramen.json`, `assets/minecolonies/items/ramen.json`, `assets/minecolonies/models/item/ramen.json`, `assets/minecolonies/textures/item/food/ramen.png`
- `eggplant_dolma` : `data/minecolonies/horizon/item/eggplant_dolma.json`, `assets/minecolonies/items/eggplant_dolma.json`, `assets/minecolonies/models/item/eggplant_dolma.json`, `assets/minecolonies/textures/item/food/eggplant_dolma.png`
- `stuffed_pita` : `data/minecolonies/horizon/item/stuffed_pita.json`, `assets/minecolonies/items/stuffed_pita.json`, `assets/minecolonies/models/item/stuffed_pita.json`, `assets/minecolonies/textures/item/food/stuffed_pita.png`
- `mushroom_pizza` : `data/minecolonies/horizon/item/mushroom_pizza.json`, `assets/minecolonies/items/mushroom_pizza.json`, `assets/minecolonies/models/item/mushroom_pizza.json`, `assets/minecolonies/textures/item/food/mushroom_pizza.png`
- `pita_hummus` : `data/minecolonies/horizon/item/pita_hummus.json`, `assets/minecolonies/items/pita_hummus.json`, `assets/minecolonies/models/item/pita_hummus.json`, `assets/minecolonies/textures/item/food/pita_hummus.png`
- `spicy_eggplant` : `data/minecolonies/horizon/item/spicy_eggplant.json`, `assets/minecolonies/items/spicy_eggplant.json`, `assets/minecolonies/models/item/spicy_eggplant.json`, `assets/minecolonies/textures/item/food/spicy_eggplant.png`
- `stew_trencher` : `data/minecolonies/horizon/item/stew_trencher.json`, `assets/minecolonies/items/stew_trencher.json`, `assets/minecolonies/models/item/stew_trencher.json`, `assets/minecolonies/textures/item/food/stew_trencher.png`
- `stuffed_pepper` : `data/minecolonies/horizon/item/stuffed_pepper.json`, `assets/minecolonies/items/stuffed_pepper.json`, `assets/minecolonies/models/item/stuffed_pepper.json`, `assets/minecolonies/textures/item/food/stuffed_pepper.png`
- `tacos` : `data/minecolonies/horizon/item/tacos.json`, `assets/minecolonies/items/tacos.json`, `assets/minecolonies/models/item/tacos.json`, `assets/minecolonies/textures/item/food/tacos.png`
- `mistletoe` : `data/minecolonies/horizon/item/mistletoe.json`, `assets/minecolonies/items/mistletoe.json`, `assets/minecolonies/models/item/mistletoe.json`, `assets/minecolonies/textures/item/mistletoe.png`
- `magicpotion` : `data/minecolonies/horizon/item/magicpotion.json`, `assets/minecolonies/items/magicpotion.json`, `assets/minecolonies/models/item/magicpotion.json`, `assets/minecolonies/textures/item/magicpotion.png`
- `LANG_plats.json`, `CONTENU_plats.md`
