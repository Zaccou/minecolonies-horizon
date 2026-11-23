# Audit du contenu livré contre le dump datagen — les 5 sous-dossiers comparés nom à nom

Session : 18/11/2026. **Lecture seule** : aucun fichier de `data/` ni de `src/` n'a été modifié, aucune
compilation lancée, aucun `git`. Le seul fichier écrit est celui-ci.

| | |
| --- | --- |
| Contenu du port | `/workspace/port-minecolonies/data/minecolonies/` — 10 832 fichiers |
| Référence Java | `/workspace/minecolonies-src/src/datagen/generated/minecolonies/data/minecolonies/` — 1 244 fichiers |
| Moteur (pour juger qui a raison) | `/workspace/horizon` (`HEAD` = `3540b64b6e`, d'après `RAPPORT_DAMAGE_SCALING.md:6`) |

## 0. Réponse en une phrase, et deux prémisses à corriger

**L'écart du même genre que les `damage_type` existe une seule fois, et il ne porte pas sur une valeur
écrite mais sur une *condition* : `loot_table/blocks/composted_dirt.json` garde la forme 1.20.1 de son
prédicat, et le moteur n'y voit plus « silk touch » mais « n'importe quel objet en main ».** Les 252
autres fichiers différents (98 tables de butin + 154 recettes) ne diffèrent que par les renommages
1.20.5 → 26.3 que le moteur **exige** : le dump n'est pas la référence pour ces clés-là, le code du
moteur l'est (§4).

1. **Prémisse 1, périmée.** « Les 33 `damage_type` disaient `scaling: never` alors que le dump dit
   `always` » : **c'est déjà corrigé**. Les 33 fichiers communs ont le **même SHA-256** des deux côtés
   (vérifié sur `damage_type/*.json`, 33/33). Le rapport `RAPPORT_DAMAGE_SCALING.md:9-11` le dit :
   « Les 33 fichiers … sont maintenant octet pour octet identiques au dump datagen versionné ». **Il
   n'y a rien à refaire là.** Ce qui reste ouvert sur ce sous-dossier n'est pas une valeur, c'est un
   **manque** : 14 fichiers du dump absents du port (§2.2).
2. **Prémisse 2, à nuancer.** « Le dump datagen est la référence, c'est lui qui est empaqueté » — vrai
   pour les **valeurs** (nombres, ids, poids, enchantements) ; **faux pour la forme des clés** de deux
   sous-dossiers. Le code du moteur, cité au §4.1, lit `modifier` et non `functions`, `value` et non
   `name`, `condition` et non `conditions` : recopier le dump à l'octet **casserait** les tables de
   butin et rendrait les recettes illisibles. Les deux sous-dossiers concernés sont donc légitimement
   différents du dump, et l'audit doit chercher la différence **après** le renommage — c'est ce que
   fait le §4.

## 1. Comptes par sous-dossier

Correspondance des noms (1.20.5 a renommé les dossiers ; le moteur lit les noms du port : `recipe`
singulier, `loot_table` singulier — `crates/horizon-world/src/loot.rs:869`,
`crates/horizon-mod-package/src/content.rs:3524`) :

| Sous-dossier du port | Dossier datagen correspondant | Fichiers port | datagen | Communs | SHA identiques | SHA différents | Port seul | datagen seul |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `crafterrecipes/` | `crafterrecipes/` | 163 | 161 | 161 | **161** | 0 | 2 | 0 |
| `damage_type/` | `damage_type/` | 33 | 47 | 33 | **33** | 0 | 0 | **14** |
| `tags/` | `tags/` | 98 | 98 | 98 | **98** | 0 | 0 | 0 |
| `loot_table/` | `loot_tables/` | 146 | 146 | 146 | 48 | **98** | 0 | 0 |
| `recipe/` | `recipes/` | 154 | 158 | 154 | 0 | **154** | 0 | 4 |
| **total comparé** | | **594** | **610** | **592** | **340** | **252** | **2** | **18** |
| `blueprints/` (9996), `horizon/` (242) | *rien* | 10 238 | — | — | — | — | 10 238 | — |
| `structure/` (vide, 0 fichier) | *rien* | 0 | — | — | — | — | 0 | — |
| — | `advancements/` | — | 217 | 0 | — | — | — | **217** |
| — | `colony/` | — | 89 | 0 | — | — | — | **89** |
| — | `researches/` | — | 327 | 0 | — | — | — | **327** |
| — | `compatibility/` | — | 1 | 0 | — | — | — | **1** |

Empreintes agrégées (SHA-256 de la liste triée `chemin sha256`, 16 premiers caractères) :

| Sous-dossier | port | datagen | lecture |
| --- | --- | --- | --- |
| `tags` | `4b8b440fce950bbb` | `4b8b440fce950bbb` | **identiques** |
| `damage_type` | `0850501128dff640` | `671443fcc5a86324` | écart = les 14 fichiers absents, pas un fichier différent |
| `crafterrecipes` | `7d829924d310332d` | `df0946ea1cec8f48` | écart = les 2 fichiers en plus, pas un fichier différent |
| `loot_table` | `f8baca97647a1d9f` | `a461bab6a07823c7` | 98 fichiers différents (§4) |
| `recipe` | `237c609e198b25b4` | `ec1640157e83e8c9` | 154 fichiers différents (§4) |

Aucun sous-dossier ne contient autre chose que du `.json` (vérifié : extensions uniques par dossier).

## 2. Comparaison nom à nom

### 2.1 `crafterrecipes/` — 161 identiques, 2 en plus, et ils sont légitimes

Les 161 fichiers communs ont le **même SHA-256**. Les 2 surnuméraires sont
`lumberjack/strip_logs.json` et `lumberjack/strip_stems.json` : ils **ne viennent pas du datagen** mais
de `src/main/resources/data/minecolonies/crafterrecipes/lumberjack/` (écrits à la main côté Java), et
ce sont des `recipe-template` — un type que le datagen ne produit jamais
(`src/crafting/kinds.rs:36` et `:76`, `src/crafting/MANQUANT.md:140`). Le port sait les lire
(`src/crafting/crafter.rs:400`). **Rien à corriger** : la comparaison au seul datagen les fait
apparaître comme un écart, ce sont eux qui sont justes.

### 2.2 `damage_type/` — 33/33 identiques, 14 absents

Présents des deux côtés, **SHA-256 identiques** : les 33 types de dégâts de créature
(`amazon` … `pharao`). Plus aucun `scaling` divergent : le cas signalé est clos.

Absents du port (14), avec la valeur du dump :

| Fichier | `scaling` | `message_id` |
| --- | --- | --- |
| `console` | always | `console` |
| `default` | always | `default` |
| `despawn` | always | `despawn` |
| `guard` | always | `entity.minecolonies.guard` |
| `guardpvp` | always | `entity.minecolonies.guardpvp` |
| `mercenary` | always | `entity.minecolonies.mercenary` |
| `nether` | always | `nether` |
| `pierce` | **never** | `entity.minecolonies.pierce` |
| `slap` | always | `entity.minecolonies.slap` |
| `spear` | always | `entity.minecolonies.spear` |
| `stuckdamage` | always | `entity.minecolonies.stuckdamage` |
| `training` | always | `entity.minecolonies.training` |
| `visitor` | always | `entity.minecolonies.visitor` |
| `wakeywakey` | always | `entity.minecolonies.wakeywakey` |

Ce sont de vrais types du mod : `src/main/java/com/minecolonies/api/util/DamageSourceKeys.java:11-22`
déclare `DESPAWN`, `STUCK_DAMAGE`, `SPEAR`, `NETHER`, `CONSOLE`, `SLAP`, `DEFAULT`, `VISITOR`,
`WAKEY`, `TRAINING`, `GUARD`, `GUARD_PVP`.

**Quatre d'entre eux sont déjà nommés par du contenu livré dans le port** — les tags vanille de type de
dégâts, identiques au dump mais qui pointent dans le vide :

- `data/minecraft/tags/damage_type/bypasses_armor.json:3-5` → `wakeywakey`, `guardpvp`, `pierce`
- `data/minecraft/tags/damage_type/bypasses_shield.json:3` → `pierce`
- `data/minecraft/tags/damage_type/is_projectile.json:3-4` → `spear`, `pierce`

C'est la preuve que ces 4 fichiers manquent, et pas seulement « ne sont pas encore utilisés ». Le port
n'émet aucune de ces clés aujourd'hui (aucun `damage_type` dans `src/` : la recherche des 14 ids dans
`src/` ne rend que des homonymes — items `minecolonies:spear`, job `mercenary`,
`#minecolonies:guard_armour`) : le trou est donc **latent côté code, réel côté données**.

### 2.3 `tags/` — 98/98 identiques

Les 98 fichiers (`blocks`, `entity_types`, `items`, `worldgen/biome/has_structure`) ont le même
SHA-256. **Sous-dossier parfait, rien à faire.**

### 2.4 `loot_table/` — 146 des deux côtés, 48 identiques, 98 différents

Aucun nom manquant ni surnuméraire : les deux arbres ont exactement les 146 mêmes chemins relatifs
(`blocks/` 83, `recipes/` 29, `entities/` 18, `fisherman*` 9, `miner/` 5, `chests/` 2).
48 fichiers identiques à l'octet ; 98 différents, tous par renommage de clé **sauf un** →
`blocks/composted_dirt.json`, le seul vrai défaut (§4.11).

### 2.5 `recipe/` — 154 des deux côtés, 0 identiques, 154 différents

Aucun nom manquant : les 154 recettes chargeables ont le même nom. Les 4 fichiers du datagen absents
sont `compostables.json`, `compostables_poor.json`, `compostables_rich.json`, `soy_milk.json` : leurs
types `minecolonies:composting` et `minecolonies:zero_waste` n'ont aucun sérialiseur dans le moteur, et
un type inconnu fait **refuser toute la table** ; ils sont donc parqués intacts dans
`recettes-custom/` (vérifié : les 4 y sont, `convertir_recettes.py:36-45`, `RECETTES_CONVERSION.md`).
Décision documentée, **pas un oubli**.

Les 154 différents le sont par exactement trois renommages, vérifiés en rejouant le convertisseur du
port (`convertir_recettes.py`) sur la source datagen puis en comparant le JSON canonique : **154/154
égales, 0 résidu**. La forme du port est celle que le moteur lit (`id` et non `item` :
`crates/horizon-world/src/loot.rs:442-453`, qui dit explicitement « None … such as the `item` key of
older versions »).

## 3. Les 252 fichiers différents, par champ

### 3.1 Les 98 tables de butin — 4 familles de clés, aucune valeur touchée

Mesure des feuilles qui diffèrent, sur les 98 fichiers :

| Clés en présence | Fichiers |
| --- | ---: |
| `conditions` (datagen) / `condition` (port) | 84 |
| `functions` (datagen) / `modifier` (port) | 81 |
| `name` (datagen) / `value` (port), entrées `minecraft:loot_table` | 4 |
| `condition` (datagen) / `type` (port), sorte de condition ou de fonction | 84 + 81 (incluses ci-dessus) |

Aucun nombre, aucun id d'item, aucun enchantement, aucun poids ne change : la vérification est
mécanique — j'ai appliqué au dump les 6 règles de `LOOT_FORMAT.md:203-236` (le convertisseur que ce
dépôt a déjà écrit pour ça), puis comparé le JSON canonique au fichier du port. **145/146 égaux ;
1 résidu, `composted_dirt`.**

Liste complète avec la règle appliquée (taille en octets du fichier du port) :

| fichier | renommage appliqué | octets |
| --- | --- | ---: |
| `loot_table/blocks/barrel_block.json` | `conditions`→`condition` | 370 |
| `loot_table/blocks/bell_pepper.json` | `conditions`→`condition`, `functions`→`modifier` | 1146 |
| `loot_table/blocks/blockconstructiontape.json` | `conditions`→`condition` | 388 |
| `loot_table/blocks/blockhutalchemist.json` | `conditions`→`condition`, `functions`→`modifier` | 529 |
| `loot_table/blocks/blockhutarchery.json` | `conditions`→`condition`, `functions`→`modifier` | 525 |
| `loot_table/blocks/blockhutbaker.json` | `conditions`→`condition`, `functions`→`modifier` | 521 |
| `loot_table/blocks/blockhutbarracks.json` | `conditions`→`condition`, `functions`→`modifier` | 527 |
| `loot_table/blocks/blockhutbarrackstower.json` | `conditions`→`condition`, `functions`→`modifier` | 537 |
| `loot_table/blocks/blockhutbeekeeper.json` | `conditions`→`condition`, `functions`→`modifier` | 529 |
| `loot_table/blocks/blockhutblacksmith.json` | `conditions`→`condition`, `functions`→`modifier` | 531 |
| `loot_table/blocks/blockhutbuilder.json` | `conditions`→`condition`, `functions`→`modifier` | 525 |
| `loot_table/blocks/blockhutchickenherder.json` | `conditions`→`condition`, `functions`→`modifier` | 537 |
| `loot_table/blocks/blockhutcitizen.json` | `conditions`→`condition`, `functions`→`modifier` | 525 |
| `loot_table/blocks/blockhutcombatacademy.json` | `conditions`→`condition`, `functions`→`modifier` | 537 |
| `loot_table/blocks/blockhutcomposter.json` | `conditions`→`condition`, `functions`→`modifier` | 529 |
| `loot_table/blocks/blockhutconcretemixer.json` | `conditions`→`condition`, `functions`→`modifier` | 537 |
| `loot_table/blocks/blockhutcook.json` | `conditions`→`condition`, `functions`→`modifier` | 519 |
| `loot_table/blocks/blockhutcowboy.json` | `conditions`→`condition`, `functions`→`modifier` | 523 |
| `loot_table/blocks/blockhutcrusher.json` | `conditions`→`condition`, `functions`→`modifier` | 525 |
| `loot_table/blocks/blockhutdeliveryman.json` | `conditions`→`condition`, `functions`→`modifier` | 533 |
| `loot_table/blocks/blockhutdyer.json` | `conditions`→`condition`, `functions`→`modifier` | 519 |
| `loot_table/blocks/blockhutenchanter.json` | `conditions`→`condition`, `functions`→`modifier` | 529 |
| `loot_table/blocks/blockhutfarmer.json` | `conditions`→`condition`, `functions`→`modifier` | 523 |
| `loot_table/blocks/blockhutfield.json` | `conditions`→`condition` | 372 |
| `loot_table/blocks/blockhutfisherman.json` | `conditions`→`condition`, `functions`→`modifier` | 529 |
| `loot_table/blocks/blockhutfletcher.json` | `conditions`→`condition`, `functions`→`modifier` | 527 |
| `loot_table/blocks/blockhutflorist.json` | `conditions`→`condition`, `functions`→`modifier` | 525 |
| `loot_table/blocks/blockhutgatehouse.json` | `conditions`→`condition`, `functions`→`modifier` | 529 |
| `loot_table/blocks/blockhutglassblower.json` | `conditions`→`condition`, `functions`→`modifier` | 533 |
| `loot_table/blocks/blockhutgraveyard.json` | `conditions`→`condition`, `functions`→`modifier` | 529 |
| `loot_table/blocks/blockhutguardtower.json` | `conditions`→`condition`, `functions`→`modifier` | 531 |
| `loot_table/blocks/blockhuthospital.json` | `conditions`→`condition`, `functions`→`modifier` | 527 |
| `loot_table/blocks/blockhutkitchen.json` | `conditions`→`condition`, `functions`→`modifier` | 525 |
| `loot_table/blocks/blockhutlibrary.json` | `conditions`→`condition`, `functions`→`modifier` | 525 |
| `loot_table/blocks/blockhutlumberjack.json` | `conditions`→`condition`, `functions`→`modifier` | 531 |
| `loot_table/blocks/blockhutmechanic.json` | `conditions`→`condition`, `functions`→`modifier` | 527 |
| `loot_table/blocks/blockhutminer.json` | `conditions`→`condition`, `functions`→`modifier` | 521 |
| `loot_table/blocks/blockhutmysticalsite.json` | `conditions`→`condition`, `functions`→`modifier` | 535 |
| `loot_table/blocks/blockhutnetherworker.json` | `conditions`→`condition`, `functions`→`modifier` | 535 |
| `loot_table/blocks/blockhutplantation.json` | `conditions`→`condition`, `functions`→`modifier` | 531 |
| `loot_table/blocks/blockhutplantationfield.json` | `conditions`→`condition` | 392 |
| `loot_table/blocks/blockhutrabbithutch.json` | `conditions`→`condition`, `functions`→`modifier` | 533 |
| `loot_table/blocks/blockhutsawmill.json` | `conditions`→`condition`, `functions`→`modifier` | 525 |
| `loot_table/blocks/blockhutschool.json` | `conditions`→`condition`, `functions`→`modifier` | 523 |
| `loot_table/blocks/blockhutshepherd.json` | `conditions`→`condition`, `functions`→`modifier` | 527 |
| `loot_table/blocks/blockhutsifter.json` | `conditions`→`condition`, `functions`→`modifier` | 523 |
| `loot_table/blocks/blockhutsmeltery.json` | `conditions`→`condition`, `functions`→`modifier` | 527 |
| `loot_table/blocks/blockhutstable.json` | `conditions`→`condition`, `functions`→`modifier` | 523 |
| `loot_table/blocks/blockhutstonemason.json` | `conditions`→`condition`, `functions`→`modifier` | 531 |
| `loot_table/blocks/blockhutstonesmeltery.json` | `conditions`→`condition`, `functions`→`modifier` | 537 |
| `loot_table/blocks/blockhutswineherder.json` | `conditions`→`condition`, `functions`→`modifier` | 533 |
| `loot_table/blocks/blockhuttavern.json` | `conditions`→`condition`, `functions`→`modifier` | 523 |
| `loot_table/blocks/blockhuttownhall.json` | `conditions`→`condition`, `functions`→`modifier` | 527 |
| `loot_table/blocks/blockhutuniversity.json` | `conditions`→`condition`, `functions`→`modifier` | 531 |
| `loot_table/blocks/blockhutwarehouse.json` | `conditions`→`condition`, `functions`→`modifier` | 529 |
| `loot_table/blocks/blockminecoloniesrack.json` | `conditions`→`condition`, `functions`→`modifier` | 537 |
| `loot_table/blocks/blockpostbox.json` | `conditions`→`condition` | 370 |
| `loot_table/blocks/blockstash.json` | `conditions`→`condition` | 366 |
| `loot_table/blocks/blockwaypoint.json` | `conditions`→`condition` | 372 |
| `loot_table/blocks/butternut_squash.json` | `conditions`→`condition`, `functions`→`modifier` | 1166 |
| `loot_table/blocks/cabbage.json` | `conditions`→`condition`, `functions`→`modifier` | 1130 |
| `loot_table/blocks/chickpea.json` | `conditions`→`condition`, `functions`→`modifier` | 1134 |
| `loot_table/blocks/colony_banner.json` | `conditions`→`condition` | 372 |
| `loot_table/blocks/colony_wall_banner.json` | `conditions`→`condition` | 377 |
| `loot_table/blocks/colonysign.json` | `conditions`→`condition` | 366 |
| `loot_table/blocks/composted_dirt.json` | `conditions`→`condition` — **+ prédicat 1.20.1 resté mort, le seul défaut : §4.11** | 1017 |
| `loot_table/blocks/corn.json` | `conditions`→`condition`, `functions`→`modifier` | 1118 |
| `loot_table/blocks/durum.json` | `conditions`→`condition`, `functions`→`modifier` | 1122 |
| `loot_table/blocks/eggplant.json` | `conditions`→`condition`, `functions`→`modifier` | 1134 |
| `loot_table/blocks/garlic.json` | `conditions`→`condition`, `functions`→`modifier` | 1126 |
| `loot_table/blocks/gate_iron.json` | `conditions`→`condition` | 364 |
| `loot_table/blocks/gate_wood.json` | `conditions`→`condition` | 364 |
| `loot_table/blocks/mediumquarry.json` | `conditions`→`condition`, `functions`→`modifier` | 519 |
| `loot_table/blocks/mint.json` | `conditions`→`condition`, `functions`→`modifier` | 1118 |
| `loot_table/blocks/nether_pepper.json` | `conditions`→`condition`, `functions`→`modifier` | 1154 |
| `loot_table/blocks/onion.json` | `conditions`→`condition`, `functions`→`modifier` | 1122 |
| `loot_table/blocks/peas.json` | `conditions`→`condition`, `functions`→`modifier` | 1118 |
| `loot_table/blocks/rice.json` | `conditions`→`condition`, `functions`→`modifier` | 1118 |
| `loot_table/blocks/simplequarry.json` | `conditions`→`condition`, `functions`→`modifier` | 519 |
| `loot_table/blocks/soybean.json` | `conditions`→`condition`, `functions`→`modifier` | 1130 |
| `loot_table/blocks/tomato.json` | `conditions`→`condition`, `functions`→`modifier` | 1126 |
| `loot_table/chests/supplycamp.json` | `conditions`→`condition`, `functions`→`modifier` | 1273 |
| `loot_table/chests/supplyship.json` | `conditions`→`condition`, `functions`→`modifier` | 1275 |
| `loot_table/entities/pharao.json` | `functions`→`modifier` | 1760 |
| `loot_table/fisherman.json` | `conditions`→`condition`, `name`→`value` | 1070 |
| `loot_table/fisherman/fish.json` | `name`→`value` | 303 |
| `loot_table/fisherman/junk.json` | `name`→`value` | 303 |
| `loot_table/fisherman/treasure.json` | `name`→`value` | 311 |
| `loot_table/recipes/enchanter1.json` | `functions`→`modifier` | 7154 |
| `loot_table/recipes/enchanter2.json` | `functions`→`modifier` | 14148 |
| `loot_table/recipes/enchanter3.json` | `functions`→`modifier` | 21763 |
| `loot_table/recipes/enchanter4.json` | `functions`→`modifier` | 22029 |
| `loot_table/recipes/enchanter5.json` | `functions`→`modifier` | 23264 |
| `loot_table/recipes/netherworker/trip1.json` | `functions`→`modifier` | 4700 |
| `loot_table/recipes/netherworker/trip2.json` | `functions`→`modifier` | 7519 |
| `loot_table/recipes/netherworker/trip3.json` | `functions`→`modifier` | 9463 |
| `loot_table/recipes/netherworker/trip4.json` | `functions`→`modifier` | 10268 |
| `loot_table/recipes/netherworker/trip5.json` | `functions`→`modifier` | 10649 |

**98 fichiers.** Aucun `rolls`, `bonus_rolls`, `name` d'item, `count`, enchantement ni `random_sequence` ne differe sur les 98.

### 3.2 Les 154 recettes — un seul renommage, trois formes

| Champs qui diffèrent | Fichiers | Ce que c'est |
| --- | ---: | --- |
| `key` + `result` | 88 | `crafting_shaped` : `{"item": …}` → `"…"` et `result.item` → `result.id` |
| `ingredients` + `result` | 46 | `crafting_shapeless` : idem |
| `ingredient` | 20 | `smelting` / `smoking` / `blasting` / `campfire_cooking` : seul l'ingrédient change |

Aucun `count`, `experience`, `cookingtime`, `pattern`, `category`, `group` ne diffère : ces clés sont
recopiées telles quelles par le convertisseur (`convertir_recettes.py:117-122`) et ma comparaison
canonique le confirme sur les 154.

Liste complète (champs touchés, taille) :

| fichier | champs qui diffèrent | octets |
| --- | --- | ---: |
| `recipe/apple_pie.json` | `ingredients`, `result` | 291 |
| `recipe/assistanthammer_gold.json` | `key`, `result` | 320 |
| `recipe/baked_bread.json` | `ingredient` | 176 |
| `recipe/baked_bread_campfire_cooking.json` | `ingredient` | 184 |
| `recipe/baked_bread_smoking.json` | `ingredient` | 175 |
| `recipe/baked_cake.json` | `ingredient` | 177 |
| `recipe/baked_cake_campfire_cooking.json` | `ingredient` | 183 |
| `recipe/baked_cake_smoking.json` | `ingredient` | 174 |
| `recipe/baked_cookies.json` | `ingredient` | 179 |
| `recipe/baked_cookies_campfire_cooking.json` | `ingredient` | 187 |
| `recipe/baked_cookies_smoking.json` | `ingredient` | 178 |
| `recipe/baked_manchet_bread.json` | `ingredient` | 189 |
| `recipe/baked_manchet_bread_campfire_cooking.json` | `ingredient` | 197 |
| `recipe/baked_manchet_bread_smoking.json` | `ingredient` | 188 |
| `recipe/baked_muffin.json` | `ingredient` | 181 |
| `recipe/baked_muffin_campfire_cooking.json` | `ingredient` | 189 |
| `recipe/baked_muffin_smoking.json` | `ingredient` | 180 |
| `recipe/baked_pumpkin_pie.json` | `ingredient` | 186 |
| `recipe/baked_pumpkin_pie_campfire_cooking.json` | `ingredient` | 194 |
| `recipe/baked_pumpkin_pie_smoking.json` | `ingredient` | 185 |
| `recipe/baked_salmon.json` | `ingredients`, `result` | 344 |
| `recipe/banner_rally_guards.json` | `key`, `result` | 363 |
| `recipe/barrel_block.json` | `key`, `result` | 343 |
| `recipe/blockconstructiontape.json` | `key`, `result` | 282 |
| `recipe/blockhutalchemist.json` | `key`, `result` | 324 |
| `recipe/blockhutarchery.json` | `key`, `result` | 312 |
| `recipe/blockhutbaker.json` | `key`, `result` | 312 |
| `recipe/blockhutbarracks.json` | `key`, `result` | 320 |
| `recipe/blockhutbeekeeper.json` | `key`, `result` | 318 |
| `recipe/blockhutblacksmith.json` | `key`, `result` | 322 |
| `recipe/blockhutbuilder.json` | `key`, `result` | 322 |
| `recipe/blockhutchickenherder.json` | `key`, `result` | 318 |
| `recipe/blockhutcitizen.json` | `key`, `result` | 314 |
| `recipe/blockhutcombatacademy.json` | `key`, `result` | 325 |
| `recipe/blockhutcomposter.json` | `key`, `result` | 326 |
| `recipe/blockhutconcretemixer.json` | `key`, `result` | 336 |
| `recipe/blockhutcook.json` | `key`, `result` | 311 |
| `recipe/blockhutcowboy.json` | `key`, `result` | 312 |
| `recipe/blockhutcrusher.json` | `key`, `result` | 353 |
| `recipe/blockhutdeliveryman.json` | `key`, `result` | 326 |
| `recipe/blockhutdeliverymaniron.json` | `key`, `result` | 339 |
| `recipe/blockhutdyer.json` | `key`, `result` | 313 |
| `recipe/blockhutenchanter.json` | `key`, `result` | 327 |
| `recipe/blockhutfarmer.json` | `key`, `result` | 318 |
| `recipe/blockhutfarmerstone.json` | `key`, `result` | 333 |
| `recipe/blockhutfield.json` | `key`, `result` | 349 |
| `recipe/blockhutfisherman.json` | `key`, `result` | 322 |
| `recipe/blockhutfletcher.json` | `key`, `result` | 316 |
| `recipe/blockhutflorist.json` | `key`, `result` | 314 |
| `recipe/blockhutgatehouse.json` | `key`, `result` | 347 |
| `recipe/blockhutglassblower.json` | `key`, `result` | 318 |
| `recipe/blockhutgraveyard.json` | `key`, `result` | 313 |
| `recipe/blockhutguardtower.json` | `key`, `result` | 331 |
| `recipe/blockhuthospital.json` | `key`, `result` | 316 |
| `recipe/blockhutkitchen.json` | `key`, `result` | 315 |
| `recipe/blockhutlibrary.json` | `key`, `result` | 313 |
| `recipe/blockhutlumberjack.json` | `key`, `result` | 322 |
| `recipe/blockhutlumberjackstone.json` | `key`, `result` | 337 |
| `recipe/blockhutmechanic.json` | `key`, `result` | 324 |
| `recipe/blockhutminer.json` | `key`, `result` | 321 |
| `recipe/blockhutminerstone.json` | `key`, `result` | 336 |
| `recipe/blockhutmysticalsite.json` | `key`, `result` | 321 |
| `recipe/blockhutnetherworker.json` | `key`, `result` | 322 |
| `recipe/blockhutplantation.json` | `key`, `result` | 318 |
| `recipe/blockhutplantationfield.json` | `key`, `result` | 355 |
| `recipe/blockhutrabbithutch.json` | `key`, `result` | 319 |
| `recipe/blockhutsawmill.json` | `key`, `result` | 319 |
| `recipe/blockhutschool.json` | `key`, `result` | 315 |
| `recipe/blockhutshepherd.json` | `key`, `result` | 316 |
| `recipe/blockhutsifter.json` | `key`, `result` | 314 |
| `recipe/blockhutsmeltery.json` | `key`, `result` | 320 |
| `recipe/blockhutstable.json` | `key`, `result` | 320 |
| `recipe/blockhutstonemason.json` | `key`, `result` | 324 |
| `recipe/blockhutstonesmeltery.json` | `key`, `result` | 357 |
| `recipe/blockhutswineherder.json` | `key`, `result` | 321 |
| `recipe/blockhuttavern.json` | `key`, `result` | 314 |
| `recipe/blockhuttownhall.json` | `key`, `result` | 323 |
| `recipe/blockhutuniversity.json` | `key`, `result` | 316 |
| `recipe/blockhutwarehouse.json` | `key`, `result` | 314 |
| `recipe/blockminecoloniesrack.json` | `key`, `result` | 326 |
| `recipe/blockpostbox.json` | `key`, `result` | 309 |
| `recipe/blockstash.json` | `key`, `result` | 307 |
| `recipe/blockwaypoint.json` | `key`, `result` | 301 |
| `recipe/build_goggles.json` | `key`, `result` | 384 |
| `recipe/butter.json` | `key`, `result` | 259 |
| `recipe/cabochis.json` | `ingredients`, `result` | 253 |
| `recipe/chainmailboots.json` | `key`, `result` | 273 |
| `recipe/chainmailchestplate.json` | `key`, `result` | 289 |
| `recipe/chainmailhelmet.json` | `key`, `result` | 274 |
| `recipe/chainmailleggings.json` | `key`, `result` | 287 |
| `recipe/cheddar_cheese.json` | `key`, `result` | 265 |
| `recipe/cheese_pizza.json` | `ingredients`, `result` | 357 |
| `recipe/cheese_ravioli.json` | `ingredients`, `result` | 252 |
| `recipe/chicken_broth.json` | `ingredients`, `result` | 325 |
| `recipe/clipboard.json` | `key`, `result` | 308 |
| `recipe/colony_banner.json` | `key`, `result` | 282 |
| `recipe/colonymap.json` | `key`, `result` | 276 |
| `recipe/colonysign.json` | `key`, `result` | 297 |
| `recipe/composted_dirt.json` | `key`, `result` | 279 |
| `recipe/congee.json` | `ingredients`, `result` | 250 |
| `recipe/cooked_rice.json` | `ingredients`, `result` | 193 |
| `recipe/corn_chowder.json` | `ingredients`, `result` | 297 |
| `recipe/cornmeal.json` | `ingredients`, `result` | 259 |
| `recipe/cream_cheese.json` | `key`, `result` | 264 |
| `recipe/doublefern.json` | `ingredients`, `result` | 186 |
| `recipe/doublegrass.json` | `ingredients`, `result` | 188 |
| `recipe/eggdrop_soup.json` | `ingredients`, `result` | 315 |
| `recipe/feta_cheese.json` | `key`, `result` | 236 |
| `recipe/fish_n_chips.json` | `ingredients`, `result` | 275 |
| `recipe/fried_rice.json` | `ingredients`, `result` | 333 |
| `recipe/iron_nugget_from_iron_scimitar_blasting.json` | `ingredient` | 183 |
| `recipe/iron_nugget_from_iron_scimitar_smelting.json` | `ingredient` | 183 |
| `recipe/kimchi.json` | `ingredients`, `result` | 281 |
| `recipe/large_empty_bottle.json` | `key`, `result` | 336 |
| `recipe/large_water_bottle.json` | `ingredients`, `result` | 222 |
| `recipe/meat_ravioli.json` | `ingredients`, `result` | 195 |
| `recipe/mediumquarry.json` | `key`, `result` | 350 |
| `recipe/mint_jelly.json` | `ingredients`, `result` | 298 |
| `recipe/mint_tea.json` | `ingredients`, `result` | 278 |
| `recipe/mutton_dinner.json` | `ingredients`, `result` | 248 |
| `recipe/mutton_kebab.json` | `ingredients`, `result` | 247 |
| `recipe/pasta_plain.json` | `ingredients`, `result` | 253 |
| `recipe/pasta_tomato.json` | `ingredients`, `result` | 280 |
| `recipe/pea_soup.json` | `ingredients`, `result` | 292 |
| `recipe/pepper_hummus.json` | `ingredients`, `result` | 339 |
| `recipe/pierogi.json` | `ingredients`, `result` | 280 |
| `recipe/plain_cheesecake.json` | `ingredients`, `result` | 333 |
| `recipe/polenta.json` | `ingredients`, `result` | 299 |
| `recipe/potato_soup.json` | `ingredients`, `result` | 283 |
| `recipe/pottage.json` | `ingredients`, `result` | 291 |
| `recipe/questlog.json` | `key`, `result` | 335 |
| `recipe/raw_noodle.json` | `ingredients`, `result` | 171 |
| `recipe/resourcescroll.json` | `key`, `result` | 313 |
| `recipe/rice_ball.json` | `ingredients`, `result` | 261 |
| `recipe/shapetool.json` | `key`, `result` | 271 |
| `recipe/simplequarry.json` | `key`, `result` | 347 |
| `recipe/soy_butter.json` | `key`, `result` | 263 |
| `recipe/soy_corn_chowder.json` | `ingredients`, `result` | 327 |
| `recipe/soy_cream_cheese.json` | `key`, `result` | 268 |
| `recipe/soy_pea_soup.json` | `ingredients`, `result` | 323 |
| `recipe/soy_yogurt.json` | `ingredients`, `result` | 183 |
| `recipe/soysauce.json` | `ingredients`, `result` | 171 |
| `recipe/spear.json` | `key`, `result` | 312 |
| `recipe/spicy_grilled_chicken.json` | `ingredients`, `result` | 283 |
| `recipe/squash_soup.json` | `ingredients`, `result` | 269 |
| `recipe/supplycampdeployer.json` | `key`, `result` | 249 |
| `recipe/supplychestdeployer.json` | `key`, `result` | 253 |
| `recipe/tofu.json` | `ingredients`, `result` | 211 |
| `recipe/tortillas.json` | `ingredients`, `result` | 218 |
| `recipe/veggie_quiche.json` | `ingredients`, `result` | 356 |
| `recipe/veggie_ravioli.json` | `ingredients`, `result` | 243 |
| `recipe/veggie_soup.json` | `ingredients`, `result` | 301 |
| `recipe/yogurt.json` | `ingredients`, `result` | 217 |
| `recipe/yogurt_with_berries.json` | `ingredients`, `result` | 365 |

**154 fichiers**, et après conversion documentée : **154/154 égales, 0 résidu**.

## 4. Onze fichiers ouverts, et lequel est le bon

### 4.1 Pourquoi, ici, le dump n'est pas la référence de forme

Trois citations du moteur tranchent, et elles valent pour les 251 fichiers du §3 :

| Question | Le moteur lit | Preuve |
| --- | --- | --- |
| où sont les fonctions d'une table de butin ? | `modifier` | `crates/horizon-items/src/items.rs:1902-1903`, `:2207`, `:2338` |
| où est la cible d'une table imbriquée ? | `value` | `items.rs:2318`, `crates/horizon-world/src/loot.rs:2154` |
| comment s'appelle le dossier des recettes ? | `recipe` (singulier) | `crates/horizon-world/src/loot.rs:869` |
| comment un `result` nomme-t-il son item ? | `id`, ou une chaîne nue ; **`item` rend `None`** | `loot.rs:442-453` |

Le dump, lui, écrit la forme 1.20.1 : `functions`, `name`, `recipes/`, `result.item`. Recopier le dump
serait donc une régression. **Le bon côté est celui du port pour ces quatre clés ; le dump reste la
référence pour toutes les valeurs.**

### 4.2 `loot_table/fisherman/fish.json` (303 o) — le plus petit des 98

| | |
| --- | --- |
| port | `e30e44e56e97dcacdd94c7e14d0ded3cd2af47a148d57a05796bc144330fe73d` |
| datagen | `a97ae5746f5dbbb6db1b9100fd6321ff71bcbc7cb0c39a9fd33ddaca426ab7fc` |

Ce qui change : ligne 9, `"name"` (datagen) devient `"value"` (port). C'est tout le fichier.
**Le bon est le port** (`items.rs:2318`, `loot.rs:2154` lisent `value` ; avec `name` la table imbriquée
ne rend rien). Aucune valeur de jeu n'est touchée.

### 4.3 `loot_table/fisherman/junk.json` (303 o) et `fisherman/treasure.json` (311 o)

Même écart, même verdict. SHA :

| fichier | port | datagen |
| --- | --- | --- |
| `fisherman/junk.json` | `15a8a139ba73aa13e51cc99b435652aa04ae8f5d2a6dd72f28c83a2a03b3a441` | `8aa8c80593d758449191eb4ad8efb37ff99d826e55e6f9f6fca3342e0dda5076` |
| `fisherman/treasure.json` | `44a19b01b01b7d4d7ea551144c22989eaeaa183251cc8b4d60b3b755aca7ca62` | `17b31d1d6cbc5c77249c03ea3f3f96db457836ef31535bb8fb25ee6f2397e026` |

### 4.4 `loot_table/blocks/gate_wood.json` (364 o) — la forme la plus répandue (84 fichiers)

| | |
| --- | --- |
| port | `7da1ae174e46435dd3a3d490eac8ec7beb786c2f54a542723276b029ce271773` |
| datagen | `123646b149ec0e15cb6ca2f43a2cdf09a55fc4f3e97b85c4dc04f7a381f2ee1c` |

Datagen `:6-10` écrit une **liste** de conditions ; le port `:6-8` écrit un objet unique
`{"type": "minecraft:survives_explosion"}`. Le moteur dispatche sur `type`
(`items.rs:2054`) et ne connaît pas la liste → dans le dump la pool serait sautée. **Le port est le
bon.** Idem pour `blockstash`, `barrel_block`, `colonysign`, `blockpostbox`, `blockwaypoint`, et les 79
autres.

| fichier | port | datagen |
| --- | --- | --- |
| `blocks/blockstash.json` | `6153976597c45a2e4df5a4021e6cb2ed5d89d28c7905317873b2df49f2a0fa4d` | `ae9c97a80b54b6f9437b072b554aee0302c7bac3367df6794558bb7698733d51` |
| `blocks/barrel_block.json` | `fbad3d8252caa43aa2e6374e0c976cc60d21ee2b495c2b5254f910d7e2c1105c` | `8aad19b98267c53daf7065342922834174c7420747576da22d3183eaad6c8422` |
| `blocks/colonysign.json` | `f502511836d8dbfe737faae82d4f4f65579a5c0019b9d0cbec0fa06e35ddbc9d` | `93d40ed16aa9ed7be0035a3de4f1121635244d844be872ec89ed5074b0be11c3` |
| `blocks/blockpostbox.json` | `207c9a3f53986d6f9d562978fd1c3658b5830573892e9318ec32a88c923c8bf3` | `a2b4414dc09617c91e06464c2d64c4680e214112a137688ec552029d9675bc7f` |

### 4.5 `loot_table/blocks/barrel_block.json` (370 o) — lu en entier, rien d'autre ne bouge

Les deux fichiers sont identiques ligne pour ligne sauf `:6-10` (datagen) / `:6-8` (port). Le nom de
l'item (`minecolonies:barrel_block`), `rolls: 1.0`, `bonus_rolls: 0.0`, `random_sequence` : identiques.
**Port bon.**

### 4.6 `recipe/raw_noodle.json` (171 o) et `recipe/soysauce.json` (171 o) — les 2 plus petites recettes

| fichier | port | datagen |
| --- | --- | --- |
| `recipe/raw_noodle.json` | `053d7bcaf9d6e2f67b6cd71b9de8d986628e46d8e57774c758e1a75e9366fe01` | `8b743cf36a1c13835bb54502e55ed3bc0f947a8fbbf34aad01dbd0a2fa2d4d7d` |
| `recipe/soysauce.json` | `8939d155b7a25cbbd9e1c3551a89b8b7689b9a8d2f974e82bf2a78456f0e7a11` | `d47cb7933e5f4777f30111865e4d00b3b25d940bb6e0bffbcc1230064b32adf4` |

`recipe/soysauce.json`, en entier :

```json
port      : { "type": "minecraft:crafting_shapeless", "category": "misc",
              "ingredients": [ "minecolonies:soybean" ],
              "result": { "id": "minecolonies:soysauce" } }
datagen   : { … "ingredients": [ { "item": "minecolonies:soybean" } ],
              "result": { "item": "minecolonies:soysauce" } }
```

Deux changements, tous deux **exigés par le moteur** : l'ingrédient passe d'un objet `{"item": …}` à
une chaîne, et `result.item` devient `result.id`. **Le port est le bon** : avec `{"item": …}` le
résultat vaut `None` et la recette ne donne rien (`loot.rs:442-453`). Rien d'autre (type, catégorie)
ne change — c'est vrai des 154.

### 4.7 `recipe/baked_cake_smoking.json` (174 o) — les 20 recettes de cuisson

Seul `ingredient` change (`{"item": "minecolonies:cake"}` → `"minecolonies:cake"`). `type`,
`experience`, `cookingtime`, `result` sont identiques. **Port bon.**

### 4.8 `loot_table/blocks/blockhutbarrackstower.json` (529 o) — 81 fichiers à fonctions

Le port écrit `modifier` là où le dump écrit `functions`, et `type` là où le dump écrit `function`.
Même contenu : `{"type": "minecraft:copy_name", "source": "block_entity"}`. **Port bon**
(`items.rs:2338` lit `modifier`), mais voir §5.3 : `copy_name` n'est implémenté nulle part.

### 4.9 `loot_table/recipes/enchanter5.json` (23 264 o) — le plus gros écart

150 feuilles diffèrent, **toutes** de la même famille : `functions:[{function:"minecraft:set_nbt",…}]`
(dump) contre `modifier:[{type:"minecraft:set_nbt",…}]` (port). Les 278 `StoredEnchantments` sont
identiques, enchantement par enchantement, niveau par niveau. **Port bon sur la forme.** Le vrai
problème de ce fichier n'est pas l'écart au dump, c'est que `set_nbt` n'existe plus dans le moteur
(§5.3) — et le dump ne vaut pas mieux.

### 4.10 `loot_table/blocks/bell_pepper.json` (1 146 o) — 15 cultures

Les deux familles de renommage à la fois (`conditions` → `condition`, `functions` → `modifier`). La
structure `alternatives` (branche `age == 6` + `apply_bonus` fortune / branche nue) est identique.
**Port bon sur la forme** ; sur le fond, `LOOT_FORMAT.md:134-139` a déjà mesuré que la branche
conditionnée serait sautée par le moteur — c'est un défaut **commun aux deux**, pas un écart.

### 4.11 `loot_table/blocks/composted_dirt.json` (366 o) — **le seul vrai défaut de tout l'audit**

| | |
| --- | --- |
| port | `e073a245e8e07dd806e7a5b346a2f55d163f9a475fe48b2a351a6db19756782e` |
| datagen | `9a48c3f634a0ae8084379bc956efe3269dcf86ad128531bef6b5255ca150ae22` |

Ce qui change : **rien de plus que le renommage** (`conditions` → `condition`, `condition` → `type`)
— et c'est précisément le problème. Le port a renommé les clés mais **gardé le prédicat 1.20.1** :

```json
port   : "condition": { "type": "minecraft:match_tool",
                        "predicate": { "enchantments": [ { "enchantment": "minecraft:silk_touch",
                                                          "levels": { "min": 1 } } ] } }
attendu: "condition": { "type": "minecraft:tool/can_silk_touch" }
```

Le moteur ne lit pas `predicate.enchantments` : son `match_tool` lit `predicate.items`
(`items.rs:2091-2106`) et `predicate.predicates."minecraft:enchantments"` (`:2108-2121`), et rend
`items_ok && enchants_ok && custom_ok` (`:2123`). Avec ce fichier :

- `predicate.items` absent → `items_ok = self.held.is_some()` (`items.rs:2093-2094`) : **vrai dès que
  le joueur tient un objet** ;
- `predicate.predicates` absent → `enchants_ok` est un `.all()` sur un itérateur vide → **vrai** ;
- `predicate.custom_data` absent → `custom_ok` = `is_none_or(…)` → **vrai**.

Donc `match_tool` rend **vrai sans silk touch**, et comme `alternatives` prend le premier enfant dont
la condition passe (`items.rs:2212-2219`), le bloc lâche `minecolonies:composted_dirt` au lieu de
`minecraft:dirt` dès qu'on le casse avec n'importe quoi en main. **La correction n'est pas de recopier
la ligne du dump** (le dump écrit `"condition": "minecraft:match_tool"`, même prédicat mort) : c'est
la règle 6 de `LOOT_FORMAT.md:226-235`, `{"type": "minecraft:tool/can_silk_touch"}`
(`items.rs:2062`). Le générateur doit suivre en même temps : `src/generation/loot.rs:318-333`
(`silk_touch()`) écrit aujourd'hui la même forme 1.20.1, donc `matches_delivered`
(`src/generation/mod.rs:242-254`) resterait vert sur une donnée fausse — c'est exactement l'angle mort
que `LOOT_FORMAT.md:319-326` signale déjà pour `verifier.py`.

## 5. Classement par gravité

### 5.1 Niveau 1 — valeur de jeu changée (à corriger)

| # | Fichier | Champ | Effet mesuré | Source |
| --- | --- | --- | --- | --- |
| 1 | `data/minecolonies/loot_table/blocks/composted_dirt.json` | `condition.predicate` (forme 1.20.1) | silk touch non requise : le bloc se lâche lui-même au lieu de `minecraft:dirt` | `items.rs:2091-2123`, `:2212-2219`, `:2062` ; `src/generation/loot.rs:318-333` |

C'est **le seul** écart de ce type. Les `damage_type` cités en exemple sont corrigés (33/33).

### 5.2 Niveau 2 — données manquantes, référence pendante (à livrer)

| # | Ensemble | Fichiers | Preuve que ça compte |
| --- | --- | ---: | --- |
| 2 | 4 des 14 `damage_type` manquants | 4 | nommés par `data/minecraft/tags/damage_type/{bypasses_armor,bypasses_shield,is_projectile}.json`, livrés dans le port |
| 3 | les 10 autres `damage_type` manquants | 10 | `DamageSourceKeys.java:11-22` ; aucun émetteur dans `src/` aujourd'hui → latent |
| 4 | `colony/recruitment_items/*` | 52 | `src/data_listeners/recruitment.rs:1-45` décrit ces 52 lignes ; **ni dossier `data/minecolonies/colony/`, ni table en dur dans `src/`** (recherche de `baked_potato`/`ghast_tear` : aucun résultat) |
| 5 | `colony/quests/*` | 37 | `src/data_listeners/trigger.rs` (parseur), aucun fichier livré |
| 6 | `compatibility/itemnbtmatching.json` | 1 | `src/data_listeners/nbt_keys.rs` (parseur), aucun fichier livré |

Les points 4 à 6 sont hors du périmètre « datagen seul » au sens strict (le dump les contient, donc je
les ai vus) mais ils sont plus lourds que les points 2-3 : le code est écrit et n'a rien à lire.

### 5.3 Niveau 3 — identique au dump, mais mort dans le moteur (pas un écart, à savoir)

Ces trois familles sont **fidèles au dump** ; le dump n'est simplement plus valide en 26.3. Mesuré par
`LOOT_FORMAT.md:331-343` et reconfirmé ici en lisant les bras de `items.rs` :

- `minecraft:set_nbt` — 310 fonctions, 12 fichiers (`recipes/enchanter1-5.json`,
  `recipes/netherworker/trip1-5.json`, `chests/supplycamp.json`, `chests/supplyship.json`) : aucun bras
  dans le moteur. Les `StoredEnchantments` des livres d'enchantement restent perdus.
- `minecraft:copy_name` — 53 fonctions, 53 fichiers : aucun bras non plus (le nom des huttes au
  ramassage).
- `minecraft:looting_enchant` — 2 fonctions (`entities/pharao.json`) : le moteur ne connaît que
  `minecraft:enchanted_count_increase`.

Corriger ça, c'est du **contenu neuf**, pas un alignement sur le dump : ne pas le mélanger avec le
niveau 1.

### 5.4 Niveau 4 — conversions sanctionnées (ne pas « corriger » vers le dump)

| Ensemble | Fichiers | Pourquoi le port a raison |
| --- | ---: | --- |
| `loot_table/**` renommages | 97 | `items.rs:1902-1903`, `:2207`, `:2338` (modifier), `:2318`/`loot.rs:2154` (value), `:2054` (type) |
| `recipe/**` renommages | 154 | `loot.rs:869` (dossier `recipe`), `:442-453` (`result.id`) ; rejoué : 154/154 égales, 0 résidu |
| `crafterrecipes/lumberjack/strip_{logs,stems}.json` | 2 | écrits à la main dans `src/main/resources`, `recipe-template` (`src/crafting/kinds.rs:36`) |
| `recettes-custom/*.json` | 4 | types sans sérialiseur, parkés exprès (`convertir_recettes.py:36-45`) |

### 5.5 Niveau 5 — identique (rien à faire)

`tags/` 98/98, `damage_type/` 33/33 communs, `crafterrecipes/` 161/161 communs, `loot_table/` 48/146
identiques à l'octet, `data/minecraft/` 7/7 identiques.

### 5.6 Niveau 6 — données absentes, portées en code (décision documentée, pas un oubli)

| Ensemble | datagen | Où c'est porté |
| --- | ---: | --- |
| `advancements/` | 217 | `src/advancements/` — `src/advancements/mod.rs:6-20` : 155 livres de déblocage de recettes + 62 advancements de colonie en `tree::TREE` |
| `researches/` | 327 | `src/research/` — `src/research/mod.rs:7-30` : 4 branches + 106 effets + 217 recherches en `tree::TABLE` |

Ni l'un ni l'autre n'est un écart au dump : c'est un choix de portage (Horizon n'a pas de
`PlayerAdvancements`), écrit et testé. À relire seulement si l'orchestrateur veut que ces arbres
redeviennent des fichiers de données rechargeables.

## 6. Ce que la comparaison au seul datagen ne voit pas

1. **`data/minecraft/`** (hors périmètre demandé, vérifié quand même) : le port livré = 7 fichiers,
   **tous identiques** au dump ; le dump en a 39. Les 32 absents sont les tables de butin des bannières
   (`loot_tables/blocks/{white…black}_banner.json` et `_wall_banner`), générées côté Java dans le
   namespace vanille. `LOOT_FORMAT.md:349-351` les avait déjà repérées comme non livrées (dépendance à
   `copy_nbt`, non implémenté) : **manque connu et documenté**, pas une surprise.
2. **`data/minecolonies/horizon/`** (242 fichiers : 116 items, 86 blocs, 37 types d'entité,
   3 onglets créatifs) et **`blueprints/`** (9 996 fichiers) : contenu propre à Horizon, sans
   équivalent datagen. Non comparables.
3. **`data/minecolonies/structure/` existe mais est vide** — le dump n'a pas ce dossier ; côté Horizon
   les structures passent par `blueprints/`. Un dossier vide ne se versionne pas : inoffensif.
4. **Les données de `src/main/resources`** : `visitors/` (29), `citizennames/` (22), `diseases/` (3),
   et le reste de `colony/quests` ne viennent pas du datagen. Le port a des listeners pour eux
   (`src/data_listeners/{visitors,citizen_names}.rs`, `src/citizens/happiness/disease.rs`) mais je n'ai
   pas mesuré leur couverture — **hors périmètre de cet audit**, à traiter dans un second passage, et
   c'est probablement là que se cache le prochain « composted_dirt » de *manque*.

## 7. Ce que je n'ai pas établi, et comment reproduire

- **Rien n'est prouvé par exécution** : pas de `cargo`, pas de jeu lancé. Les effets du §4.11 et du §5.3
  sont une lecture des bras de `items.rs`, pas un cassage de bloc observé.
- **Le contenu du jar n'a pas été ouvert** : je n'ai pas vérifié que le dump empaqueté est exactement
  celui du dépôt, je reprends la conclusion de `RAPPORT_DAMAGE_SCALING.md:9-11` (le dump est ce qui
  est empaqueté), qui fonde la hiérarchie des sources.
- **Numéros de ligne du moteur** : ceux du clone superficiel présent (`HEAD 3540b64b6e`), qui n'est pas
  le commit épinglé par `horizon-mod.toml` (`db7638b30c…`, absent du clone) ; ils peuvent avoir glissé
  de quelques lignes. Les citations du port (`crates/horizon-client/src/crafting/mod_kinds.rs:19-22`)
  sont d'ailleurs introuvables dans ce clone — j'ai donc pris `horizon-world/src/loot.rs:869` à la place.
- **Reproduction** : SHA-256 nom à nom (`sha256sum`), puis JSON canonique
  (`json.dumps(..., sort_keys=True, separators=(',',':'))`) ; pour les recettes en rejouant
  `convertir_recettes.convertir`, pour le butin les 6 règles de `LOOT_FORMAT.md:203-236`. Les comptes
  attendus sont ceux du §1 ; toute divergence signale une erreur de méthode.
