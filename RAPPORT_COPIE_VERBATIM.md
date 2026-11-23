# Rapport de copie — tables de butin et tags de MineColonies

Copie **verbatim** depuis la source, sans relecture ni restructuration. Le seul changement de
forme est celui que tu as demandé : le dossier `loot_tables/` devient `loot_table/` à l'arrivée.
Tout le reste est identique octet pour octet, et le §2 le prouve par empreinte.

## 1. Ce qui a été copié

| source | contenu | arrivée |
|---|---:|---|
| `src/datagen/generated/minecolonies/data/minecolonies/loot_tables/` | **146** fichiers | `data/minecolonies/loot_table/` (dossier renommé) |
| `src/datagen/generated/minecolonies/data/minecolonies/tags/` | **98** fichiers | `data/minecolonies/tags/` |
| `src/main/resources/data/minecolonies/tags/` | **22** fichiers absents du datagen | `data/minecolonies/tags/` |
| `src/datagen/generated/minecolonies/data/minecraft/tags/` | 7 fichiers (hors périmètre demandé) | `data/minecraft/tags/` |

**Les deux arbres de tags sont presque disjoints** : le datagen produit 98 fichiers, mais 22
autres tags n'existent que dans `src/main/resources` (les six `tierNblocks`, les seize
`has_structure`), et un seul fichier est dans les deux (`entity_types/allowinteract.json`).
Le total du namespace `minecolonies` est donc **120**, pas 98. J'ai copié les 120.

Répartition des 146 tables :

| dossier | fichiers |
|---|---:|
| `./` | 1 |
| `blocks/` | 83 |
| `chests/` | 2 |
| `entities/` | 18 |
| `fisherman/` | 8 |
| `miner/` | 5 |
| `recipes/` | 8 |
| `recipes/diamond/` | 4 |
| `recipes/flint/` | 4 |
| `recipes/iron/` | 4 |
| `recipes/netherworker/` | 5 |
| `recipes/string/` | 4 |

Répartition des 120 tags :

| dossier | fichiers |
|---|---:|
| `blocks/` | 22 |
| `entity_types/` | 5 |
| `items/` | 73 |
| `worldgen/biome/` | 4 |
| `worldgen/biome/has_structure/` | 16 |

## 2. Preuve que la copie est verbatim

Empreinte SHA-256 de chaque fichier source comparée à son homologue dans le port, sur les quatre
arbres ci-dessus (une correspondance par chemin relatif) :

| | fichiers |
|---|---:|
| fichiers source distincts | **273** |
| identiques dans le port | **273** |
| **différents** | **0** |
| absents | 0 |
| présents dans le port sans source | 0 |

Le seul écart de tout le lot est un saut de ligne final : `entity_types/allowinteract.json`
existe dans les deux arbres source, la version `src/main/resources` finit par un `\n`, celle du
datagen non. Le port porte la version du datagen ; les deux sont identiques pour le contenu.

Vérifiable à la main :

```sh
diff -r /workspace/minecolonies-src/src/datagen/generated/minecolonies/data/minecolonies/loot_tables \
        /workspace/port-minecolonies/data/minecolonies/loot_table      # aucune sortie
diff -r /workspace/minecolonies-src/src/datagen/generated/minecolonies/data/minecolonies/tags \
        /workspace/port-minecolonies/data/minecolonies/tags            # aucune sortie
```

## 3. Ce qui doit changer de format pour que 26.3 les lise — et que je n'ai PAS changé

Le contenu est du 1.20 (Forge) ; le moteur lit du 26.3. Douze différences de forme, toutes
silencieuses à l'exécution : rien ne plante, ça ne lâche simplement rien. Comptes sur les
fichiers copiés :

| # | ce que la source écrit | ce que le moteur lit | fichiers |
|---|---|---|---:|
| A | condition `{"condition": "minecraft:survives_explosion"}` | `{"type": "…"}` — la clé `condition` n'est jamais lue | 84 |
| B | fonction `{"function": "minecraft:set_count"}` | `{"type": "…"}` | 81 |
| C | table imbriquée `{"type": "minecraft:loot_table", "name": "…"}` | `{"value": "…"}` (le champ `name` n'est jamais lu) | 4 |
| D | `minecraft:copy_name` (53 emplois) | remplacé en 1.20.5+ par `copy_components`, que le moteur n'a pas | 53 |
| E | `minecraft:set_nbt` (310 emplois) | remplacé par `set_components` ; le moteur ne l'a pas non plus | 12 |
| F | `minecraft:looting_enchant` (2 emplois) | renommé `enchanted_count_increase`, **implémenté** : simple renommage | 1 |
| G | condition `minecolonies:entity_in_biome_tag` | type de mod : sans écouteur, vaut faux | 1 |
| H | condition `minecolonies:research_unlocked` | idem | 1 |
| I | aucun `type` à la racine | le moteur l'ignore : sans effet, mais hors codec vanilla | 55 |
| J | tags sous `blocks/`, `items/`, `entity_types/` | `block/`, `item/`, `entity_type/` | 100 |
| K | `#forge:is_plains`, `#forge:stone`, … (63 renvois) | `#c:…` en 26.3 | 43 |
| L | `values` vide | valide, juste inutile | 12 |

Seule la ligne A, B, C, F et K est un renommage mécanique. Les classes D et E ne le sont pas :
`copy_name` et `set_nbt` portent des données que 26.3 attend sous forme de composants, et le
successeur `copy_components` n'existe pas dans le moteur. Il faut soit une décision de contenu,
soit du code — je ne les touche pas.

## 4. Fichier par fichier — 146 tables de butin

144 fichiers demandent au moins un changement, 2 sont
utilisables tels quels. « — » = aucune transformation de forme nécessaire.

| fichier | ce qui doit changer |
|---|---|
| `blocks/barrel_block.json` | `condition` → `type` ×1 |
| `blocks/bell_pepper.json` | `condition` → `type` ×1 ; `function` → `type` ×1 |
| `blocks/blockconstructiontape.json` | `condition` → `type` ×1 |
| `blocks/blockhutalchemist.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutarchery.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutbaker.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutbarracks.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutbarrackstower.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutbeekeeper.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutblacksmith.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutbuilder.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutchickenherder.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutcitizen.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutcombatacademy.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutcomposter.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutconcretemixer.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutcook.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutcowboy.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutcrusher.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutdeliveryman.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutdyer.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutenchanter.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutfarmer.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutfield.json` | `condition` → `type` ×1 |
| `blocks/blockhutfisherman.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutfletcher.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutflorist.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutgatehouse.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutglassblower.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutgraveyard.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutguardtower.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhuthospital.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutkitchen.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutlibrary.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutlumberjack.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutmechanic.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutminer.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutmysticalsite.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutnetherworker.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutplantation.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutplantationfield.json` | `condition` → `type` ×1 |
| `blocks/blockhutrabbithutch.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutsawmill.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutschool.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutshepherd.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutsifter.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutsmeltery.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutstable.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutstonemason.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutstonesmeltery.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutswineherder.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhuttavern.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhuttownhall.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutuniversity.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockhutwarehouse.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockminecoloniesrack.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/blockpostbox.json` | `condition` → `type` ×1 |
| `blocks/blockstash.json` | `condition` → `type` ×1 |
| `blocks/blockwaypoint.json` | `condition` → `type` ×1 |
| `blocks/butternut_squash.json` | `condition` → `type` ×1 ; `function` → `type` ×1 |
| `blocks/cabbage.json` | `condition` → `type` ×1 ; `function` → `type` ×1 |
| `blocks/chickpea.json` | `condition` → `type` ×1 ; `function` → `type` ×1 |
| `blocks/colony_banner.json` | `condition` → `type` ×1 |
| `blocks/colony_wall_banner.json` | `condition` → `type` ×1 |
| `blocks/colonysign.json` | `condition` → `type` ×1 |
| `blocks/composted_dirt.json` | `condition` → `type` ×2 |
| `blocks/corn.json` | `condition` → `type` ×1 ; `function` → `type` ×1 |
| `blocks/durum.json` | `condition` → `type` ×1 ; `function` → `type` ×1 |
| `blocks/eggplant.json` | `condition` → `type` ×1 ; `function` → `type` ×1 |
| `blocks/farmland.json` | — |
| `blocks/floodedfarmland.json` | — |
| `blocks/garlic.json` | `condition` → `type` ×1 ; `function` → `type` ×1 |
| `blocks/gate_iron.json` | `condition` → `type` ×1 |
| `blocks/gate_wood.json` | `condition` → `type` ×1 |
| `blocks/mediumquarry.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/mint.json` | `condition` → `type` ×1 ; `function` → `type` ×1 |
| `blocks/nether_pepper.json` | `condition` → `type` ×1 ; `function` → `type` ×1 |
| `blocks/onion.json` | `condition` → `type` ×1 ; `function` → `type` ×1 |
| `blocks/peas.json` | `condition` → `type` ×1 ; `function` → `type` ×1 |
| `blocks/rice.json` | `condition` → `type` ×1 ; `function` → `type` ×1 |
| `blocks/simplequarry.json` | `condition` → `type` ×1 ; `function` → `type` ×1 ; hors moteur `minecraft:copy_name` ×1 |
| `blocks/soybean.json` | `condition` → `type` ×1 ; `function` → `type` ×1 |
| `blocks/tomato.json` | `condition` → `type` ×1 ; `function` → `type` ×1 |
| `chests/supplycamp.json` | `condition` → `type` ×2 ; `function` → `type` ×3 ; hors moteur `minecraft:set_nbt` ×1 |
| `chests/supplyship.json` | `condition` → `type` ×2 ; `function` → `type` ×3 ; hors moteur `minecraft:set_nbt` ×1 |
| `entities/amazon.json` | `type` absent |
| `entities/amazonchief.json` | `type` absent |
| `entities/amazonspearman.json` | `type` absent |
| `entities/archerbarbarian.json` | `type` absent |
| `entities/archermummy.json` | `type` absent |
| `entities/archerpirate.json` | `type` absent |
| `entities/barbarian.json` | `type` absent |
| `entities/chiefbarbarian.json` | `type` absent |
| `entities/chiefpirate.json` | `type` absent |
| `entities/drownedarcherpirate.json` | `type` absent |
| `entities/drownedchiefpirate.json` | `type` absent |
| `entities/drownedpirate.json` | `type` absent |
| `entities/mummy.json` | `type` absent |
| `entities/norsemenarcher.json` | `type` absent |
| `entities/norsemenchief.json` | `type` absent |
| `entities/pharao.json` | `function` → `type` ×4 ; hors moteur `minecraft:looting_enchant` ×2 ; `type` absent |
| `entities/pirate.json` | `type` absent |
| `entities/shieldmaiden.json` | `type` absent |
| `fisherman/bonus1.json` | table vide |
| `fisherman/bonus2.json` | table vide |
| `fisherman/bonus3.json` | `type` absent |
| `fisherman/bonus4.json` | `type` absent |
| `fisherman/bonus5.json` | `type` absent |
| `fisherman/fish.json` | `name` → `value` ×1 |
| `fisherman/junk.json` | `name` → `value` ×1 |
| `fisherman/treasure.json` | `name` → `value` ×1 |
| `fisherman.json` | `condition` → `type` ×3 ; `name` → `value` ×3 ; condition de mod `minecolonies:entity_in_biome_tag` ×1 ; condition de mod `minecolonies:research_unlocked` ×1 |
| `miner/lucky_ore1.json` | `type` absent |
| `miner/lucky_ore2.json` | `type` absent |
| `miner/lucky_ore3.json` | `type` absent |
| `miner/lucky_ore4.json` | `type` absent |
| `miner/lucky_ore5.json` | `type` absent |
| `recipes/diamond/dirt.json` | `type` absent |
| `recipes/diamond/gravel.json` | `type` absent |
| `recipes/diamond/sand.json` | `type` absent |
| `recipes/diamond/soul_sand.json` | `type` absent |
| `recipes/enchanter1.json` | `function` → `type` ×22 ; hors moteur `minecraft:set_nbt` ×22 ; `type` absent |
| `recipes/enchanter2.json` | `function` → `type` ×44 ; hors moteur `minecraft:set_nbt` ×44 ; `type` absent |
| `recipes/enchanter3.json` | `function` → `type` ×68 ; hors moteur `minecraft:set_nbt` ×68 ; `type` absent |
| `recipes/enchanter4.json` | `function` → `type` ×69 ; hors moteur `minecraft:set_nbt` ×69 ; `type` absent |
| `recipes/enchanter5.json` | `function` → `type` ×75 ; hors moteur `minecraft:set_nbt` ×75 ; `type` absent |
| `recipes/flint/dirt.json` | `type` absent |
| `recipes/flint/gravel.json` | `type` absent |
| `recipes/flint/sand.json` | `type` absent |
| `recipes/flint/soul_sand.json` | `type` absent |
| `recipes/glass_bottle.json` | `type` absent |
| `recipes/gravel.json` | `type` absent |
| `recipes/iron/dirt.json` | `type` absent |
| `recipes/iron/gravel.json` | `type` absent |
| `recipes/iron/sand.json` | `type` absent |
| `recipes/iron/soul_sand.json` | `type` absent |
| `recipes/large_bottle.json` | `type` absent |
| `recipes/netherworker/trip1.json` | `function` → `type` ×11 ; hors moteur `minecraft:set_nbt` ×6 ; `type` absent |
| `recipes/netherworker/trip2.json` | `function` → `type` ×18 ; hors moteur `minecraft:set_nbt` ×6 ; `type` absent |
| `recipes/netherworker/trip3.json` | `function` → `type` ×22 ; hors moteur `minecraft:set_nbt` ×6 ; `type` absent |
| `recipes/netherworker/trip4.json` | `function` → `type` ×24 ; hors moteur `minecraft:set_nbt` ×6 ; `type` absent |
| `recipes/netherworker/trip5.json` | `function` → `type` ×25 ; hors moteur `minecraft:set_nbt` ×6 ; `type` absent |
| `recipes/string/dirt.json` | `type` absent |
| `recipes/string/gravel.json` | `type` absent |
| `recipes/string/sand.json` | `type` absent |
| `recipes/string/soul_sand.json` | `type` absent |

## 5. Fichier par fichier — 120 tags

116 fichiers demandent au moins un changement, 4 sont
utilisables tels quels.

| fichier | ce qui doit changer |
|---|---|
| `blocks/concrete.json` | dossier `blocks` → `block` |
| `blocks/concrete_powder.json` | dossier `blocks` → `block` |
| `blocks/dangerousblocks.json` | dossier `blocks` → `block` ; `values` vide |
| `blocks/decoblocks.json` | dossier `blocks` → `block` |
| `blocks/extra_tree.json` | dossier `blocks` → `block` ; namespace absent `productivebees` ×1 |
| `blocks/freeclimbblocks.json` | dossier `blocks` → `block` |
| `blocks/fungi.json` | dossier `blocks` → `block` |
| `blocks/indestructible.json` | dossier `blocks` → `block` |
| `blocks/mangrove_tree.json` | dossier `blocks` → `block` |
| `blocks/mushrooms.json` | dossier `blocks` → `block` |
| `blocks/mushrooms_huge.json` | dossier `blocks` → `block` |
| `blocks/orechanceblocks.json` | dossier `blocks` → `block` ; `#forge:` → `#c:` ×1 |
| `blocks/pathblocks.json` | dossier `blocks` → `block` ; namespace absent `domum_ornamentum` ×5 |
| `blocks/protectionexception.json` | dossier `blocks` → `block` ; namespace absent `waystones` ×1 |
| `blocks/tier1blocks.json` | dossier `blocks` → `block` ; namespace absent `domum_ornamentum` ×5 ; doublon ×3 |
| `blocks/tier2blocks.json` | dossier `blocks` → `block` ; namespace absent `domum_ornamentum` ×38 ; doublon ×1 |
| `blocks/tier3blocks.json` | dossier `blocks` → `block` |
| `blocks/tier4blocks.json` | dossier `blocks` → `block` |
| `blocks/tier5blocks.json` | dossier `blocks` → `block` |
| `blocks/tier6blocks.json` | dossier `blocks` → `block` |
| `blocks/tree.json` | dossier `blocks` → `block` |
| `blocks/validspawnblocks.json` | dossier `blocks` → `block` |
| `entity_types/allowinteract.json` | dossier `entity_types` → `entity_type` ; namespace absent `corpse` ×1 |
| `entity_types/hostile.json` | dossier `entity_types` → `entity_type` |
| `entity_types/mob_attack_blacklist.json` | dossier `entity_types` → `entity_type` |
| `entity_types/raider_targets.json` | dossier `entity_types` → `entity_type` |
| `entity_types/raiders.json` | dossier `entity_types` → `entity_type` |
| `items/baker_ingredient.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×1 |
| `items/baker_ingredient_excluded.json` | dossier `items` → `item` ; `values` vide |
| `items/baker_product.json` | dossier `items` → `item` |
| `items/baker_product_excluded.json` | dossier `items` → `item` |
| `items/blacksmith_ingredient.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×2 |
| `items/blacksmith_ingredient_excluded.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×1 |
| `items/blacksmith_product.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×2 |
| `items/blacksmith_product_excluded.json` | dossier `items` → `item` |
| `items/breakable_ore.json` | dossier `items` → `item` |
| `items/compostables.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×2 |
| `items/compostables_poor.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×1 |
| `items/compostables_rich.json` | dossier `items` → `item` |
| `items/concrete.json` | dossier `items` → `item` |
| `items/concrete_powder.json` | dossier `items` → `item` |
| `items/cook_ingredient.json` | dossier `items` → `item` |
| `items/cook_ingredient_excluded.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×1 |
| `items/cook_product.json` | dossier `items` → `item` ; doublon ×1 |
| `items/cook_product_excluded.json` | dossier `items` → `item` |
| `items/dyer_ingredient.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×1 |
| `items/dyer_ingredient_excluded.json` | dossier `items` → `item` ; `values` vide |
| `items/dyer_product.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×1 ; namespace absent `domum_ornamentum` ×21 |
| `items/dyer_product_excluded.json` | dossier `items` → `item` |
| `items/dyer_smelting_product.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×1 |
| `items/excluded_food.json` | dossier `items` → `item` |
| `items/farmer_ingredient.json` | dossier `items` → `item` |
| `items/farmer_ingredient_excluded.json` | dossier `items` → `item` ; `values` vide |
| `items/farmer_product.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×1 |
| `items/farmer_product_excluded.json` | dossier `items` → `item` ; `values` vide |
| `items/feed.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×1 |
| `items/fletcher_ingredient.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×1 |
| `items/fletcher_ingredient_excluded.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×1 |
| `items/fletcher_product.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×1 |
| `items/fletcher_product_excluded.json` | dossier `items` → `item` |
| `items/florist_flowers.json` | dossier `items` → `item` |
| `items/fungi.json` | dossier `items` → `item` |
| `items/glassblower_ingredient.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×2 |
| `items/glassblower_ingredient_excluded.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×1 |
| `items/glassblower_product.json` | dossier `items` → `item` ; `values` vide |
| `items/glassblower_product_excluded.json` | dossier `items` → `item` ; `values` vide |
| `items/glassblower_smelting_product.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×1 |
| `items/glazed_terracotta.json` | dossier `items` → `item` |
| `items/ignore_nbt.json` | dossier `items` → `item` |
| `items/leather.json` | dossier `items` → `item` |
| `items/mechanic_ingredient.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×3 |
| `items/mechanic_ingredient_excluded.json` | dossier `items` → `item` ; `values` vide |
| `items/mechanic_product.json` | dossier `items` → `item` |
| `items/mechanic_product_excluded.json` | dossier `items` → `item` |
| `items/meshes.json` | dossier `items` → `item` |
| `items/plantation_ingredient.json` | dossier `items` → `item` ; namespace absent `domum_ornamentum` ×2 |
| `items/plantation_ingredient_excluded.json` | dossier `items` → `item` ; `values` vide |
| `items/plantation_product.json` | dossier `items` → `item` ; namespace absent `domum_ornamentum` ×2 |
| `items/plantation_product_excluded.json` | dossier `items` → `item` ; `values` vide |
| `items/poisonousfood.json` | dossier `items` → `item` |
| `items/raw_ore.json` | dossier `items` → `item` |
| `items/rawmeat.json` | dossier `items` → `item` |
| `items/reduceable_ingredient.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×12 |
| `items/reduceable_product_excluded.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×5 |
| `items/sawmill_do_ingredient.json` | dossier `items` → `item` |
| `items/sawmill_ingredient.json` | dossier `items` → `item` |
| `items/sawmill_ingredient_excluded.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×4 |
| `items/sawmill_product.json` | dossier `items` → `item` |
| `items/sawmill_product_excluded.json` | dossier `items` → `item` |
| `items/shulker_boxes.json` | dossier `items` → `item` |
| `items/stonemason_do_ingredient.json` | dossier `items` → `item` |
| `items/stonemason_ingredient.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×4 ; namespace absent `domum_ornamentum` ×2 |
| `items/stonemason_ingredient_excluded.json` | dossier `items` → `item` |
| `items/stonemason_product.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×3 ; namespace absent `domum_ornamentum` ×2 |
| `items/stonemason_product_excluded.json` | dossier `items` → `item` ; namespace absent `domum_ornamentum` ×2 |
| `items/stonesmeltery_ingredient.json` | dossier `items` → `item` |
| `items/stonesmeltery_ingredient_excluded.json` | dossier `items` → `item` ; `values` vide |
| `items/stonesmeltery_product.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×1 |
| `items/stonesmeltery_product_excluded.json` | dossier `items` → `item` ; `values` vide |
| `items/storage_blocks.json` | dossier `items` → `item` ; `#forge:` → `#c:` ×1 |
| `worldgen/biome/coldbiomes.json` | `#forge:` → `#c:` ×2 ; doublon ×1 |
| `worldgen/biome/drybiomes.json` | `#forge:` → `#c:` ×2 |
| `worldgen/biome/has_structure/amazon_camp.json` | — |
| `worldgen/biome/has_structure/asian_colony.json` | `#forge:` → `#c:` ×2 |
| `worldgen/biome/has_structure/barbarian_camp.json` | `#forge:` → `#c:` ×1 |
| `worldgen/biome/has_structure/caledonia_colony.json` | `#forge:` → `#c:` ×2 |
| `worldgen/biome/has_structure/colonial_colony.json` | `#forge:` → `#c:` ×2 |
| `worldgen/biome/has_structure/desert_camp.json` | `#forge:` → `#c:` ×1 |
| `worldgen/biome/has_structure/desertoasis_colony.json` | `#forge:` → `#c:` ×1 |
| `worldgen/biome/has_structure/incan_colony.json` | `#forge:` → `#c:` ×1 |
| `worldgen/biome/has_structure/lostmesacity_colony.json` | — |
| `worldgen/biome/has_structure/medieval_birch_colony.json` | `#forge:` → `#c:` ×2 |
| `worldgen/biome/has_structure/medieval_dark_oak_colony.json` | `#forge:` → `#c:` ×2 |
| `worldgen/biome/has_structure/medieval_oak_colony.json` | `#forge:` → `#c:` ×2 |
| `worldgen/biome/has_structure/medieval_spruce_colony.json` | `#forge:` → `#c:` ×2 |
| `worldgen/biome/has_structure/ship.json` | — |
| `worldgen/biome/has_structure/shire_colony.json` | `#forge:` → `#c:` ×1 |
| `worldgen/biome/has_structure/warpednetherlands_colony.json` | — |
| `worldgen/biome/humidbiomes.json` | `#forge:` → `#c:` ×1 |
| `worldgen/biome/temperatebiomes.json` | `#forge:` → `#c:` ×2 |

## 6. Ce qui n'a pas été copié, et pourquoi

| fichier(s) | nombre | raison |
|---|---:|---|
| `data/minecraft/loot_tables/blocks/*_banner.json` | **32** | écrasent des tables de vanilla ; un mod de contenu n'écrit sous `data/minecraft/` que des tags et des atlas (`crates/horizon-mod-package/src/content.rs:53-75`) |
| `data/structurize/tags/blocks/good_solid_for_placeholder.json` | 1 | namespace d'un autre mod : le fence l'interdit |
| `data/minecolonies/loot_modifiers/*.json` (+ registre `data/forge/`) | 2 (+1) | ne sont pas des tables de butin ; mécanisme Forge absent du moteur (`crates/horizon-world/src/loot/query.rs:39` marque encore l'emplacement) |

## 7. Anomalies constatées dans la source

1. **Deux tables sans `pools`** : `fisherman/bonus1.json` et `bonus2.json`, tous deux
   `{"type": "minecraft:empty"}`. C'est l'idiome vanilla de la table vide, donc valide — mais ce
   sont bien les deux seuls fichiers du lot qui n'ont pas de `pools`.
2. **55 tables sans `type` à la racine** (18 `entities/`, 3 `fisherman/`, 5 `miner/`, 29
   `recipes/…`) : le codec vanilla l'exige, le datagen du mod l'omet pour les tables roulées par
   son propre code (pêche, mineur, recettes d'artisan, butin d'entités).
3. **Douze tags à `values` vide** — `blocks/dangerousblocks`, et onze tags `<métier>_*_excluded`
   ou exclusions de produit (`baker_ingredient_excluded`, `farmer_product_excluded`,
   `glassblower_product`, `stonesmeltery_product_excluded`, …). Un tag vide est valide, mais il
   ne sert à rien : c'est le signe qu'une liste d'exclusion n'a jamais été remplie.
   **Quatre fichiers ont des doublons** : `tier1blocks` (3), `tier2blocks` (1), `cook_product` (1),
   `coldbiomes` (1).
4. **`minecolonies:shovel`** : le tag `minecraft:mineable/shovel` du datagen ne contient pas
   `minecolonies:farmland`, alors que c'est un `FarmBlock` comme celui de vanilla.
5. **63 renvois `#forge:`** dans 43 fichiers de tags : namespace qui n'existe plus en 26.3.
6. **36 renvois vers `domum_ornamentum`**, 1 vers `corpse`, 1 vers `waystones`, 1 vers
   `productivebees` : membres inertes tant que ces mods ne sont pas là.
7. **Les deux vraies tombes n'ont aucune table** : `blockhutgraveyard` en a une (c'est une hutte),
   `blockminecoloniesgrave` et `blockminecoloniesnamedgrave` non. Pour la tombe simple c'est
   volontaire — `BlockMinecoloniesGrave.onRemove` vide l'inventaire au cassage, le butin est le
   contenu ; pour la tombe nommée, ni le bloc ni son parent ne surchargent `onRemove`.
8. **`minecolonies:tier0blocks` est déclaré dans `TagConstants` et n'existe nulle part** : ni dans
   les 98 tags du datagen, ni dans les 23 de `src/main/resources`.

## 8. État du vérificateur sur cet arbre

`python3 verifier.py` — **796 erreurs, 157 avertissements**. Ce n'est pas un défaut des copies :
c'est exactement la liste du §3, fichier par fichier.

| contrôle | occurrences |
|---|---:|
| fonction portant la clé `function` (au lieu de `type`) | 456 |
| objet nommé par une table et absent du port | 143 |
| dossier de tag au pluriel (`blocks/`, `items/`, `entity_types/`) | 104 |
| condition portant la clé `condition` | 87 |
| table imbriquée nommée par `name` | 6 |

Les 143 « objets absents » ne sont pas une erreur de copie : ces tables nomment des items et des
blocs du mod que le port n'a pas encore (armures, graines, cultures, huttes). C'est la dépendance
normale d'un butin vers son contenu.

Aucune de ces six séries n'empêche le chargement. Toutes ont le même effet : l'entrée ne lâche
rien, ou le tag n'est jamais lu.
