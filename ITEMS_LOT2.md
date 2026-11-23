# ITEMS_LOT2 — clôture du compte des items

Mesure et écriture du **2026-11-17**. La session a été coupée à 17:36 UTC par un redémarrage du
serveur OpenCode (panic) et reprise à l'identique ; aucune écriture n'a été perdue, tout ce qui suit
est re-mesuré après la reprise. Chaque chiffre vient d'une commande rejouable citée en clair.

## 0. Le résultat en une table

| | avant ce lot (mesuré à 17 h 20) | après |
| --- | ---: | ---: |
| ids enregistrés par `ModItemsInitializer.java` | 148 | 148 |
| fichiers `data/minecolonies/horizon/item/*.json` | 112 | **112** |
| items déclarés **fournis par un bloc** (aucun fichier `item/`) | 2 | **2** (mesurés à part) |
| **manquants portables restant à écrire** | **0** | **0** |
| manquants qui exigent du code | 36 (dont 2 mal classés « bloc manquant ») | **34** |
| items déclarés **sans clé de nom** (nom brut à l'écran) | **28** | **0** |
| clés dans `assets/minecolonies/lang/en_us.json` | 217 | **257** |

**Le trou de ce lot n'était pas un item : c'était 28 items déjà déclarés dont le nom n'avait jamais
été fusionné dans `en_us.json`.** Ils existaient, ils étaient modélisés et texturés, et le jeu aurait
affiché `item.minecolonies.borscht` au lieu de « Borscht ». Corrigé par 40 ajouts de clés (§2).

Répartition finale des 148 : **112 fichiers + 2 items de bloc + 34 qui exigent du code = 148**.

## 1. Pourquoi « 0 portable » n'est pas un abandon

### 1.1 Le compte exact, re-mesuré

```
$ python3 outils/compare_items.py | head -9
# appels registry.register : 148
# ids uniques en Java      : 148
# doublons d'enregistrement: aucun
# fichiers item dans le port: 112
# portes (Java∩port)       : 112
# ids Java sans fichier item/: 36
#   dont item fourni par un bloc (item implicite): 2
# MANQUANTS                : 34
# dans le port, absents du Java: 0
```

Le tri se fait sur une seule base, la sortie de `classify_missing.py` (classe instanciée + méthodes
surchargées avec leur ligne). Aucun item de ce lot n'a été classé à l'estime.

### 1.2 Les deux portes : l'item existe, fourni par son bloc — rien à écrire

`gate_iron` (`ModItemsInitializer.java:299`) et `gate_wood` (`:300`) sont des `ItemGate`, c'est-à-dire
un `BlockItem` (`core/items/ItemGate.java:22` : `public class ItemGate extends BlockItem`) dont la
seule surcharge est `appendHoverText` (`@Override` `:32`, signature `:33`) — une infobulle, pas un comportement.

Le rapport précédent les refusait parce que **le bloc manquait** (`ITEMS_RESTE.md` §2.5). Ce motif est
mort : la session des blocs a posé `data/minecolonies/horizon/block/gate_iron.json` et `gate_wood.json`
le **17/11 à 16:58** (horodatage des fichiers, mesuré), et un bloc déclaré **crée son item** par
défaut :

- `crates/horizon-mod-vocab/src/content/content_declarations.rs:177-178` — « Also add a block item with
  the same id; true unless set false » ;
- `crates/horizon-client/src/mod_content.rs:1451-1462` — `if b.decl.item { … items.push(NewItem {
  rename: Rename::new(item, &b.decl.id), … }) }`, donc l'id `minecolonies:gate_iron` est
  **enregistré** à partir du bloc.

Les deux JSON de bloc ne portent **pas** `"item": false` (mesuré), donc l'item existe déjà. Écrire un
`item/gate_iron.json` en plus aurait déclaré **deux fois le même id** : `items` est construit en
poussant l'item du bloc **et** l'item déclaré, puis trié et appliqué au même `map` — le modèle de
`colony_banner` (bloc avec `"item": false` + `item/colony_banner.json` avec `"block"`) montre que
c'est cette paire-là qu'il faudrait, et elle demande de toucher `block/`, qui appartient au lot des
blocs. **Je n'y ai pas touché.**

Ce que la fourniture par le bloc donne, vérifié pièce par pièce :

| pièce | état mesuré |
| --- | --- |
| `assets/minecolonies/items/gate_iron.json` / `gate_wood.json` | présents (posés par la session des blocs) |
| modèle visé | `models/block/gate/gate_iron_spike.json`, `models/block/gate/gate_wood.json` — **octet pour octet identiques** au Java (comparaison des octets des deux fichiers paires en Python, `True`) |
| textures | vanilla (`block/cauldron_side`, `block/oak_log`, `block/oak_log_top`, `block/birch_planks`) : le jeu les fournit |
| onglet créatif | `data/minecolonies/horizon/creative_tab/general.json:26-27`, à la place que leur donne le Java (`ModCreativeTabs.java:85-86`, après `santaHat` `:83`) |
| nom | `block.minecolonies.gate_iron` / `gate_wood` — clés ajoutées par ce lot (§3) ; c'est bien la clé d'un `BlockItem` (`ItemGate` ne surcharge pas `getName`, `BlockItem.getDescriptionId` rend celle du bloc) |
| ce qui reste dû au code | l'infobulle `ItemGate.appendHoverText` `:32` (taille max de la porte) — clé `com.minecolonies.coremod.item.gate.place` (`:967`) livrée par la session des blocs, non lue tant que le hook n'existe pas |

### 1.3 Les 34 refusés, méthode et ligne — aucun n'est déclarable en donnée

`classify_missing.py` sort ces lignes ; la colonne « impose du code » est la méthode surchargée qui
décide du refus, avec la ligne de son `@Override`.

| id | ligne Java | classe | méthodes surchargées (ligne) |
| --- | ---: | --- | --- |
| `scroll_tp` | 97 | `ItemScrollColonyTP` | `onUseTick` (108), `onItemUseSuccess` (49) ; hérite `use` (107), `finishUsingItem` (66), `useOn` (117) de `AbstractItemScroll` |
| `scroll_area_tp` | 100 | `ItemScrollColonyAreaTP` | `getUseDuration` (44), `onUseTick` (103), `onItemUseSuccess` (50) |
| `scroll_buff` | 103 | `ItemScrollBuff` | `onItemUseSuccess` (45) |
| `scroll_guard_help` | 106 | `ItemScrollGuardHelp` | `useOn` (158), `onUseTick` (182), `onItemUseSuccess` (61) |
| `scroll_highlight` | 109 | `ItemScrollHighlight` | `useOn` (46), `onItemUseSuccess` (96) |
| `scan_analyzer` | 247 | `ItemScanAnalyzer` | `useOn` (88), `use` (97), `onAirRightClick` (127), `canAttackBlock` (79) |
| `scepterpermission` | 248 | `ItemScepterPermission` | `useOn` (119), `use` (150), `getOverlayBoxes` (192) |
| `scepterguard` | 249 | `ItemScepterGuard` | `useOn` (47) |
| `assistanthammer_iron` | 251 | `ItemAssistantHammer` | `useOn` (194), `use` (207) |
| `assistanthammer_diamond` | 252 | `ItemAssistantHammer` | `useOn` (194), `use` (207) |
| `ancienttome` | 255 | `ItemAncientTome` | `inventoryTick` (28) |
| `chiefsword` | 256 | `ItemChiefSword` | `inventoryTick` (36), `hurtEnemy` (46) |
| `scepterlumberjack` | 261 | `ItemScepterLumberjack` | `useOn` (55), `canAttackBlock` (70) |
| `pharaoscepter` | 262 | `ItemPharaoScepter` | `use` (40), `releaseUsing` (55), `customArrow` (134) — c'est un `BowItem` |
| `firearrow` | 263 | `ItemFireArrow` | `createArrow` (36), `createEntity` (45) — la flèche **est** une entité |
| `scepterbeekeeper` | 264 | `ItemScepterBeekeeper` | `useOn` (55) |
| 18 œufs de monstre | 386-459 | `ForgeSpawnEggItem` | **classe hors source** (Forge) ; comportement hérité = invoquer l'entité, lue dans l'argument de l'enregistrement |

Les 18 œufs, avec l'entité que le Java nomme et sa ligne dans `api/entity/ModEntities.java` :

| id (ligne) | entité | ligne | id (ligne) | entité | ligne |
| --- | --- | ---: | --- | --- | ---: |
| `barbarianegg` (386) | `CAMP_BARBARIAN` | 89 | `shieldmaidenegg` (425) | `CAMP_SHIELDMAIDEN` | 115 |
| `barbarcheregg` (390) | `CAMP_ARCHERBARBARIAN` | 91 | `norsemenarcheregg` (429) | `CAMP_NORSEMEN_ARCHER` | 113 |
| `barbchiefegg` (394) | `CAMP_CHIEFBARBARIAN` | 93 | `norsemenchiefegg` (433) | `CAMP_NORSEMEN_CHIEF` | 117 |
| `pirateegg` (399) | `CAMP_PIRATE` | 95 | `amazonegg` (438) | `CAMP_AMAZON` | 101 |
| `piratearcheregg` (403) | `CAMP_ARCHERPIRATE` | 99 | `amazonspearmanegg` (442) | `CAMP_AMAZONSPEARMAN` | 103 |
| `piratecaptainegg` (407) | `CAMP_CHIEFPIRATE` | 97 | `amazonchiefegg` (446) | `CAMP_AMAZONCHIEF` | 105 |
| `mummyegg` (412) | `CAMP_MUMMY` | 107 | `drownedpirateegg` (451) | `CAMP_DROWNED_PIRATE` | 119 |
| `mummyarcheregg` (416) | `CAMP_ARCHERMUMMY` | 111 | `drownedpiratearcheregg` (455) | `CAMP_DROWNED_ARCHERPIRATE` | 123 |
| `pharaoegg` (420) | `CAMP_PHARAO` | 109 | `drownedpiratecaptainegg` (459) | `CAMP_DROWNED_CHIEFPIRATE` | 121 |

Pourquoi ces 18 ne sont pas du contenu :

1. **Les types d'entité n'existent pas dans le port** : `data/minecolonies/horizon/entity_type/` contient
   exactement **un** fichier, `citizen.json` (mesuré : `ls`).
2. **La donnée ne sait pas exprimer un œuf** : `struct Item`
   (`content_declarations.rs:244-264`) n'a que `id`, `template`, `max_stack_size`, `rarity`,
   `components`, `crafting_remainder`, `block`, `arm_pose`. Aucun champ d'entité, et **aucune**
   occurrence de `spawn_egg` dans `horizon-mod-vocab` (mesuré : `grep -r spawn_egg` sur le crate, 0
   résultat). Le seul `template` possible serait un œuf vanilla, qui invoquerait… l'entité vanilla.
3. Un œuf déclaré aujourd'hui serait donc soit un item mort, soit un item qui fait apparaître un cochon.

## 2. Ce que ce lot a écrit : les 28 noms manquants (40 clés)

### 2.1 Le défaut, mesuré

Avant écriture, sur les 114 items déclarés (112 fichiers + 2 portes) :

```
items declares: 114 | sans cle de nom: 28
 26 fichiers item/*.json  -> clé item.minecolonies.<id> absente
  2 portes (items de bloc) -> clé block.minecolonies.<id> absente
```

`colony_banner` est le seul item de bloc déjà nommé (`block.minecolonies.colony_banner`, présent).

La cause est mesurable : la session de fusion (`LANG_FUSION.md`) a fusionné **7 lots sur 10**. Les
trois lots restants — `LANG_content_items_reste.json` (11 clés, lot 1 des items),
`LANG_plats.json` (21 clés) et `LANG_content_blocs8.json` (8 clés, blocs du 17/11) — n'ont jamais été
portés dans `en_us.json`. Total : **40 clés absentes, 0 conflit** (aucune clé présente avec une valeur
différente).

### 2.2 Les 40 clés ajoutées, valeur et ligne source

Toutes vérifiées contre `minecolonies-src/src/main/resources/assets/minecolonies/lang/manual_en_us.json`
(comparaison programmée : **0 valeur différente**).

**28 clés de nom d'item** (26 `item.*` + 2 portes) :

| clé | valeur | ligne source |
| --- | --- | ---: |
| `item.minecolonies.adventure_token` | Monster Encounter token | 330 |
| `item.minecolonies.borscht` | Borscht | 2846 |
| `item.minecolonies.chorus_bread` | Chorus Fruit Bread | 328 |
| `item.minecolonies.eggplant_dolma` | Eggplant Dolma | 2799 |
| `item.minecolonies.fish_dinner` | Fish Dinner | 2847 |
| `item.minecolonies.flatbread` | Flatbread | 2801 |
| `item.minecolonies.golden_bread` | Golden Bread | 327 |
| `item.minecolonies.hand_pie` | Hand Pie | 2802 |
| `item.minecolonies.lamb_stew` | Lamb Stew | 2803 |
| `item.minecolonies.lembas_scone` | Lembas Scone | 2804 |
| `item.minecolonies.magicpotion` | Magic Potion | 2399 |
| `item.minecolonies.milky_bread` | Milk-Infused Bread | 325 |
| `item.minecolonies.mintchoco_cheesecake` | Mintchoco Cheesecake | 2859 |
| `item.minecolonies.mistletoe` | Mistletoe | 2398 |
| `item.minecolonies.mushroom_pizza` | Mushroom Pizza | 2857 |
| `item.minecolonies.pita_hummus` | Hummus Pita | 2812 |
| `item.minecolonies.ramen` | Ramen | 2849 |
| `item.minecolonies.schnitzel` | Schnitzel | 2851 |
| `item.minecolonies.spicy_eggplant` | Spicy Eggplant | 2860 |
| `item.minecolonies.steak_dinner` | Steak Dinner | 2852 |
| `item.minecolonies.stew_trencher` | Stew Trencher | 2816 |
| `item.minecolonies.stuffed_pepper` | Stuffed Pepper | 2817 |
| `item.minecolonies.stuffed_pita` | Stuffed Pita | 2818 |
| `item.minecolonies.sugary_bread` | Sweet Bread | 326 |
| `item.minecolonies.sushi_roll` | Sushi Roll | 2819 |
| `item.minecolonies.tacos` | Tacos | 2853 |
| `block.minecolonies.gate_iron` | Iron Gate | 276 |
| `block.minecolonies.gate_wood` | Wooden Gate | 278 |

**6 infobulles d'items déclarés** (écrites par le lot 1, jamais fusionnées ; rien ne les lit encore —
l'infobulle est du code, `appendHoverText`) :

| clé | valeur | ligne source |
| --- | --- | ---: |
| `com.minecolonies.coremod.item.milky.bread.gui` | Removes potion effects | 2022 |
| `com.minecolonies.coremod.item.sugary.bread.gui` | Boosts speed and removes poison effect | 2021 |
| `com.minecolonies.coremod.item.golden.bread.gui` | Instantly heals 2 hearts | 2023 |
| `com.minecolonies.coremod.item.chorus.bread.gui` | Teleports you to the surface | 2024 |
| `com.minecolonies.coremod.item.adventure.token.gui` | This token represents an encounter with a monster, and is not useful outside of a Minecolonies adventure simulation | 331 |
| `com.minecolonies.coremod.item.adventure.token.name.gui` | Encounter with: | 332 |

**6 clés du même lot non fusionné, hors items** (blocs déclarés par la session des blocs : sans elles,
ces blocs affichent leur clé brute) :

| clé | valeur | ligne source |
| --- | --- | ---: |
| `block.minecolonies.gate_iron.name` | Iron Gate | 275 |
| `block.minecolonies.gate_wood.name` | Wooden Gate | 277 |
| `block.minecolonies.blockminecoloniesgrave` | Grave | 816 |
| `block.minecolonies.blockminecoloniesnamedgrave` | Named Grave | 817 |
| `block.minecolonies.decorationcontroller` | Decoration Controller | 1220 |
| `block.minecolonies.floodedfarmland` | Flooded Soil | 2784 |

### 2.3 Intégrité du fichier

| contrôle | valeur mesurée |
| --- | --- |
| `git diff --numstat` sur `en_us.json` | **`40 0`** — 40 ajouts, **0 suppression** |
| clés | 217 → **257** |
| ordre | strictement trié avant et après (`keys == sorted(keys)` : `True`) |
| BOM | absent (`raw[:3] == b'\xef\xbb\xbf'` : `False`) |
| newline final | présent (`raw.endswith(b"\n")` : `True`) |
| sérialisation | identique à l'existant (`indent=2`, UTF-8, sans échappement) : le fichier d'origine se re-sérialisait **octet pour octet**, donc les seules lignes du diff sont les ajouts |
| `python3 -m json.tool` | OK |
| SHA-256 après écriture | `dacc67c0b3f6568ed262f480f0bf14a8e1e35604d736071e2c0b6c6be572c7fb` |

L'outil de fusion est rejouable et refuse tout conflit : `outils/merge_lang_lots.py` (simulation par
défaut, `--write` pour écrire). C'est la seule écriture hors de la liste de la mission, avec les deux
corrections du §3 — même transparence que le lot précédent pour `outils/`.

## 3. Trois corrections d'outil (la mesure était fausse par endroits)

1. **`compare_items.py` comptait 2 faux manquants.** Il ne regardait que les fichiers `item/`, alors
   qu'un bloc déclaré crée son item. Il rend maintenant les deux comptes séparément : 36 ids sans
   fichier → **2 fournis par un bloc** (les portes) → **34 manquants**. La liste `MISS` ne contient
   plus que des ids qui exigent du code.
2. **`classify_missing.py` confondait deux choses.** `-` signifiait « la classe ne surcharge rien » **et**
   « la classe n'est pas dans les sources ». `ForgeSpawnEggItem` est une classe *Forge* : le script
   affichait donc `-`, c'est-à-dire « contenu pur », sur 18 items qui sont tout sauf du contenu. Il
   imprime désormais `classe hors source; entite=CAMP_…`, lue dans l'argument de l'enregistrement.
   C'était le seul trou capable de cacher un item portable : il est fermé.
3. **`check_item_chain.py` était borgne.** Il ne vérifiait que les fichiers `item/` (112), résolvait
   **toute** texture contre le namespace du mod (une texture vanilla aurait été un faux KO) et sortait
   toujours en code 0, même avec des chaînes cassées. Il vérifie maintenant les **114** items déclarés
   (112 fichiers + les 2 items de bloc que l'initialiseur enregistre), suit la chaîne de `parent`,
   applique la règle de Minecraft (pas de namespace = `minecraft:`, donc fourni par le jeu) et sort en
   code 1 si une chaîne casse. Résultat : `114 / 114 / 0`, code de sortie **0**.

## 4. Textures

**0 texture copiée par ce lot** : il n'y avait aucun item portable à habiller. Aucun SHA-256 n'est donc
annoncé pour ce lot, et je ne remplis pas la case avec une empreinte vide.

Audit des 5 textures copiées par le lot précédent (source Java contre fichier du port), empreintes
non vides vérifiées par `assert` avant comparaison :

| texture | SHA-256 (source = port) | verdict |
| --- | --- | --- |
| `milky_bread.png` | `e6c7b1693d0691b4f05de0fc4c1c74c4d2f6a32fcc1ebf46b7e6a4d6105c051b` | identique |
| `sugary_bread.png` | `fc8527c671e278b60a53af3f69775efd583ed81f80bac2dcafcc7c2b8681aba5` | identique |
| `golden_bread.png` | `0e2313e32e27fefd0a82d4adc26ff733662e2539c8cb2ca5c25b0937def3a2e8` | identique |
| `chorus_bread.png` | `91e739b3dbb19e1cbc1d385a15c200c3786ee72eef024542d371649e7adbe58b` | identique |
| `moneygold.png` | `7cc0f6cfdb5e235e0c91e17e23acddaafd046f3683ab8ee2382c69836c108a9d` | identique |

Les deux modèles de porte, eux, sont **octet pour octet identiques** au Java (comparaison binaire des
deux paires, pas une comparaison de texte).

## 5. Vérifications rendues

| commande | résultat |
| --- | --- |
| `python3 outils/compare_items.py` | `MANQUANTS : 34` — les 34 du §1.3, **0 portable** ; 0 orphelin dans le port |
| `python3 outils/classify_missing.py` | 36 lignes, dont 2 portes (`ItemGate`, `appendHoverText` 32) et 18 œufs `classe hors source; entite=…` |
| `python3 outils/check_item_chain.py` | `items declares : 114 / chaine complete : 114 / chaine cassee : 0`, code 0 |
| `python3 outils/merge_lang_lots.py` | rejoué après écriture : `0 ajout, 0 conflit` (idempotent) |
| `python3 -m json.tool` sur `en_us.json` | OK |
| `python3 -m py_compile` sur les 3 outils | OK |
| `git diff --numstat` sur `en_us.json` | `40	0` |
| `ssh deb '…/port-check item'` | **non lancé** — l'orchestrateur a consigné à 17:36 « ne lance aucune compilation, l'orchestrateur s'en charge ». **À vérifier par lui.** Ce lot ne touche ni `src/`, ni `Cargo.toml`, ni `horizon-mod.toml` : trois JSON de données d'outillage et un `en_us.json`. |

## 6. Ce qui reste ouvert, à trancher ailleurs

1. **L'arbitrage `assistanthammer`** (signalé par `ITEMS_RESTE.md` §2.6, non tranché) :
   `assistanthammer_gold` est **déclaré** dans le port, alors que sa classe surcharge `use`/`useOn`
   comme les deux autres. Si la convention est « la donnée se pose même sans le hook », les 2 marteaux
   + les 5 parchemins + `ancienttome` + `chiefsword` + `firearrow` deviennent déclarables (10 items) ;
   si la convention est celle de ce brief, c'est `assistanthammer_gold` qui est en avance. Les
   durabilités sont déjà mesurées si l'arbitrage bascule (`ModItemsInitializer.java:66-68`) :
   or **200** (déjà posé), fer **400**, diamant **1000** — une ligne `max_damage` chacun.
   **Je n'ai écrit ni l'un ni l'autre.**
2. **43 items déclarés n'apparaissent dans aucun onglet** du port (mesuré : `general` 30, `food` 69,
   `huts` 54). Le Java les met dans GENERAL (`ModCreativeTabs.java:40-120` : armures pirate et plaque,
   `santaHat`, les 4 mailles de tamis, `adventureToken`…) : `general.json` en a 30 entrées et n'a ni
   les armures ni les mailles. Hors de mon lot (je n'ajoute aucun item, le brief dit de ne pas toucher
   aux onglets dans ce cas) — chantier de la session `TABS_ET_BANNIERE.md`.
3. **Recettes des pains** : aucune recette vanilla ne les produit (fournil des colons,
   `DefaultBakerCraftingProvider.java:75-110`), inchangé depuis `ITEMS_RESTE.md` §5.1.
4. **Rien n'a été chargé par Horizon.** Pas de compilation dans cette session (consigne) : la forme des
   fichiers n'est vérifiée que par les outils ci-dessus et par la lecture du code de l'hôte
   (`content_declarations.rs`, `mod_content.rs`). **À vérifier par la compilation de l'orchestrateur.**

## 7. Annexe — fichiers touchés

| fichier | nature |
| --- | --- |
| `assets/minecolonies/lang/en_us.json` | 40 clés ajoutées, 0 suppression |
| `outils/compare_items.py` | items de bloc comptés à part |
| `outils/classify_missing.py` | « hors source » distingué de « ne surcharge rien » |
| `outils/check_item_chain.py` | 114 items, `parent`, namespaces, code de sortie |
| `outils/merge_lang_lots.py` | nouveau : fusion rejouable, refuse les conflits |
| `ITEMS_LOT2.md` | ce rapport |

Aucun `data/minecolonies/horizon/item/*.json` (0 portable), aucune texture, aucun onglet, aucun
fichier de `src/`, de recette, de butin, de bloc ou d'une autre session. Aucun `git add`, aucun commit.
