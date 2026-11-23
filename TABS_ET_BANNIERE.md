# Bannière posable et six entrées d'onglet — les trois finitions du lot des huit blocs

Session du **2026-11-17**. Trois gestes, tous dictés par des lignes Java ou par le chargeur du port :
rendre posable la bannière de colonie, rendre les huit blocs visibles en créatif, et contrôler (sans la
déplacer) la texture hors `textures/block/` de `decorationcontroller`.

**Trois fichiers touchés, huit lignes ajoutées, une ligne remplacée.** Aucune compilation, aucun `cargo`,
aucun `git add` ; aucune écriture hors de `data/minecolonies/horizon/`, sinon ce rapport et le script de
vérification `outils/verif_tabs_banniere.py`.

```
 port-minecolonies/data/minecolonies/horizon/creative_tab/food.json   | 1 +
 .../data/minecolonies/horizon/creative_tab/general.json              | 5 +++++
 port-minecolonies/data/minecolonies/horizon/item/colony_banner.json  | 3 ++-
 3 files changed, 8 insertions(+), 1 deletion(-)
```

---

## 1. La bannière de colonie se pose

`data/minecolonies/horizon/item/colony_banner.json` est passé de **67 à 108 octets** : une seule clé
ajoutée, après `max_stack_size` (l'ordre de déclaration du schéma), et aucune autre ligne retouchée.

```diff
 {
   "template": "minecraft:white_banner",
-  "max_stack_size": 16
+  "max_stack_size": 16,
+  "block": "minecolonies:colony_banner"
 }
```

### 1.1 Pourquoi cette clé, et pourquoi cette valeur

| point vérifié | preuve |
| --- | --- |
| le champ s'appelle `block` et prend une chaîne | `content.rs:654` (`block: Option<String>`, dans `ItemFile` en `deny_unknown_fields`), exposé en `Item.block`, `content.rs:673-674` |
| le namespace doit être celui de l'item (ou vanille) | `content.rs:1507-1514` (`check_item`) : `block is a vanilla block or a block in this item's namespace` — `minecolonies` = namespace de l'item, ✅ |
| la cible doit être un bloc **déclaré** | `mod_content.rs:1470-1475` : `block {block:?} is not a block` si l'id ne correspond à aucun bloc déclaré ni à un défaut vanille |
| le bloc `minecolonies:colony_banner` existe | l'id d'un bloc est le chemin du fichier `data/<ns>/horizon/block/<path>.json` (`content.rs:1136-1152`, `parse("block")` → `format!("{namespace}:{path}")`) ; le fichier est `data/minecolonies/horizon/block/colony_banner.json` |
| le nom est écrit noir sur blanc dans la déclaration du bloc | ce même fichier porte `"block_item": "minecolonies:colony_banner"` — c'est l'item que le bloc rend, donc exactement l'id réciproque attendu |
| le blocstate est bien celui de ce bloc | `assets/minecolonies/blockstates/colony_banner.json` existe et sa SHA-256 est identique à la source (`192032e7…accd`) ; un blockstate nu (`"": { "model": "block/banner" }`) ne nomme aucun id — c'est **son nom de fichier** qui le rattache au bloc `minecolonies:colony_banner` |
| pas de double déclaration d'item | le bloc écrit `"item": false` ; `content.rs:1068-1072` refuse « item déclaré deux fois, ou item d'un bloc », et `content.rs:1699-1704` refuse `block_item` quand `item` vaut `true` — les deux règles sont satisfaites |

Effet attendu, et c'est tout l'objet du geste : `template` n'est plus lu pour nommer l'item dès que `block`
est posé (`mod_content.rs:1485` : `template: i.block.is_none().then(...)`), le clic droit place donc
`minecolonies:colony_banner` et non plus la bannière blanche vanille du gabarit.

---

## 2. Les six entrées d'onglet créatif

`data/minecolonies/horizon/creative_tab/` ne listait aucun des huit blocs. Le Java, lui, les `accept(...)`
dans l'ordre du fichier ; c'est cet ordre qui a été suivi, pas l'alphabet.

| # | id inséré | onglet | position dans le fichier | ligne Java | appel Java |
| --- | --- | --- | --- | --- | --- |
| 1 | `minecolonies:blockminecoloniesgrave` | `general.json` | **3** (après `blockminecoloniesrack`, avant `blockwaypoint`) | `ModCreativeTabs.java:45` | `output.accept(ModBlocks.blockGrave);` |
| 2 | `minecolonies:blockminecoloniesnamedgrave` | `general.json` | **4** (juste après la tombe simple) | `ModCreativeTabs.java:46` | `output.accept(ModBlocks.blockNamedGrave);` |
| 3 | `minecolonies:decorationcontroller` | `general.json` | **7** (après `barrel_block`, avant `composted_dirt`) | `ModCreativeTabs.java:49` | `output.accept(ModBlocks.blockDecorationPlaceholder);` |
| 4 | `minecolonies:gate_iron` | `general.json` | **21** (avant `colony_banner`) | `ModCreativeTabs.java:85` | `output.accept(ModItems.irongate);` |
| 5 | `minecolonies:gate_wood` | `general.json` | **22** (juste après la porte de fer) | `ModCreativeTabs.java:86` | `output.accept(ModItems.woodgate);` |
| 6 | `minecolonies:floodedfarmland` | `food.json` | **1** (juste après `farmland`) | `ModCreativeTabs.java:166` | `output.accept(ModBlocks.floodedFarmland);` |

Positions = index 0-based dans `items` du fichier **après** insertion. Fichier lu :
`/workspace/minecolonies-src/src/main/java/com/minecolonies/api/creativetab/ModCreativeTabs.java`.

### 2.1 De la constante Java à l'id du port

Un `accept(ModBlocks.xxx)` ne donne pas l'id : il faut la ligne d'enregistrement. Les six sont justifiées
deux fois — par la déclaration du bloc/item, et par le fichier du port qui porte l'id.

| entrée | constante Java → id | preuve de l'id côté Java | preuve de l'id côté port |
| --- | --- | --- | --- |
| tombe simple | `ModBlocks.blockGrave` → `blockminecoloniesgrave` | `BlockMinecoloniesGrave.java:54` `BLOCK_NAME = "blockminecoloniesgrave"`, enregistré `ModBlocksInitializer.java:115` | `data/minecolonies/horizon/block/blockminecoloniesgrave.json` |
| tombe nommée | `ModBlocks.blockNamedGrave` → `blockminecoloniesnamedgrave` | `BlockMinecoloniesNamedGrave.java:42` `BLOCK_NAME = "blockminecoloniesnamedgrave"`, enregistré `ModBlocksInitializer.java:116` | `data/minecolonies/horizon/block/blockminecoloniesnamedgrave.json` |
| contrôleur de décoration | `ModBlocks.blockDecorationPlaceholder` → `decorationcontroller` | `BlockDecorationController.java:61` `BLOCK_NAME = "decorationcontroller"`, enregistré `ModBlocksInitializer.java:120` | `data/minecolonies/horizon/block/decorationcontroller.json` |
| porte de fer | `ModItems.irongate` → `gate_iron` | `AbstractBlockGate.java:45` `IRON_GATE = "gate_iron"`, enregistré `ModItemsInitializer.java:299` | `data/minecolonies/horizon/block/gate_iron.json` |
| porte de bois | `ModItems.woodgate` → `gate_wood` | `AbstractBlockGate.java:46` `WOODEN_GATE = "gate_wood"`, enregistré `ModItemsInitializer.java:300` | `data/minecolonies/horizon/block/gate_wood.json` |
| terre inondée | `ModBlocks.floodedFarmland` → `floodedfarmland` | `MinecoloniesFarmland.java:52` `FLOODED_FARMLAND = "floodedfarmland"`, enregistré `ModBlocksInitializer.java:128` | `data/minecolonies/horizon/block/floodedfarmland.json` |

Les cinq entrées de bloc n'ont **pas** de fichier dans `data/minecolonies/horizon/item/` : c'est normal et
voulu, ces cinq blocs ne déclarent jamais `item: false` (donc `item: true` par défaut), et le chargeur crée
leur item depuis le bloc (`content.rs:1053-1055` : `if block.item { item_ids.insert(id) }`). L'id de l'item
est donc l'id du bloc, et il se résout dans `block/`.

### 2.2 Conformité à l'ordre du Java

Le Java, `general.json`, lignes 44 à 50 (`Block` d'abord) :

```
44 blockRack  45 blockGrave  46 blockNamedGrave  47 blockWayPoint
48 blockBarrel  49 blockDecorationPlaceholder  50 blockCompostedDirt
```

Le port, après insertion : `… rack(2) grave(3) namedgrave(4) waypoint(5) barrel(6) decorationcontroller(7)
composted_dirt(8) …` — l'ordre Java est respecté sans trou. Les deux portes tombent bien entre les parchemins
et la bannière, comme aux lignes `85`, `86` puis la bannière `88` :

```
20 colonymap  21 gate_iron  22 gate_wood  23 colony_banner  24 iron_scimitar  25 spear
```

`food.json` : `farmland(0)` puis `floodedfarmland(1)` — lignes `165` puis `166`, dans cet ordre.

### 2.3 Rien à ajouter pour les deux autres blocs, et c'est mesuré

- `minecolonies:colony_banner` : `ModCreativeTabs.java:88` (`ModItems.flagBanner`) ; **déjà présent** dans
  `general.json` (position 23 du fichier final) — pas de doublon créé.
- `minecolonies:colony_wall_banner` : aucun `accept(...)` dans tout `ModCreativeTabs.java` (vérifié par
  `grep -c "accept"` → 80 occurrences, `grep -i wall_banner` → 0), et le bloc n'a pas d'item
  (`item: false`) — elle ne peut pas figurer dans un onglet, c'est fidèle.

---

## 3. `decorationcontroller` : la texture reste où la source la livre

**Rien n'a été déplacé.** Contrôle des deux niveaux de citation :

| ce qui cite | référence écrite | fichier attendu par cette référence | existe |
| --- | --- | --- | --- |
| `assets/minecolonies/blockstates/decorationcontroller.json` (12 variantes) | `minecolonies:block/decorationcontroller` | `assets/minecolonies/models/block/decorationcontroller.json` | ✅ |
| `assets/minecolonies/models/block/decorationcontroller.json`, texture `#2` | `minecolonies:gui/builderhut/builder_paper_sketch_block` | `assets/minecolonies/textures/gui/builderhut/builder_paper_sketch_block.png` | ✅ |
| idem, textures `#0 #1 #3 #4 #6 #7 #8 particle` | `block/stripped_oak_log`, `block/stripped_oak_log_top`, `block/coal_block`, `block/yellow_concrete`, `block/stripped_birch_log`, `block/stripped_birch_log_top` | vanille, hors du port | — |

Sortie du contrôle (script Python, résolution `minecolonies:<path>` → `assets/minecolonies/textures/<path>.png`) :

```
blockstate decorationcontroller -> modeles cites : ['minecolonies:block/decorationcontroller']
  minecolonies:block/decorationcontroller       existe=True
  texture #2 = minecolonies:gui/builderhut/builder_paper_sketch_block
    -> assets/minecolonies/textures/gui/builderhut/builder_paper_sketch_block.png  existe=True
```

**Ligne à retenir pour la review** : la texture de `decorationcontroller` vit sous
`assets/minecolonies/textures/gui/builderhut/`, **pas** sous `textures/block/`, parce que c'est le chemin
que la source livre et que le modèle copié verbatim réclame. Ce n'est pas une erreur à corriger : la
déplacer casserait le modèle. Empreinte inchangée depuis la livraison :
`867fb79a5c455d3fd6055d7b3e1ee59931fa65daadd47df25b762ec18f0a6127`, identique à
`/workspace/minecolonies-src/src/main/resources/assets/minecolonies/textures/gui/builderhut/builder_paper_sketch_block.png`.

---

## 4. Vérifications exécutées

### 4.1 `python3 -m json.tool` — les trois fichiers écrits passent

```
json.tool OK  data/minecolonies/horizon/item/colony_banner.json
json.tool OK  data/minecolonies/horizon/creative_tab/general.json
json.tool OK  data/minecolonies/horizon/creative_tab/food.json
```

### 4.2 Le script de résolution des ids

`outils/verif_tabs_banniere.py` (rejouable : `python3 outils/verif_tabs_banniere.py`, code de sortie 0).
Il reconstruit l'ensemble des ids connus (`stem` des `block/*.json` et `item/*.json`, préfixé
`minecolonies:`), puis vérifie pour chaque entrée ajoutée : présence dans l'onglet, existence de l'id,
position, et ordre croissant dans `general.json`. Sortie intégrale :

```
block/ : 86 ids    item/ : 112 ids

minecolonies:blockminecoloniesgrave        general.json  pos= 3  block/    OK   ModCreativeTabs.java:45  output.accept(ModBlocks.blockGrave)
minecolonies:blockminecoloniesnamedgrave   general.json  pos= 4  block/    OK   ModCreativeTabs.java:46  output.accept(ModBlocks.blockNamedGrave)
minecolonies:decorationcontroller          general.json  pos= 7  block/    OK   ModCreativeTabs.java:49  output.accept(ModBlocks.blockDecorationPlaceholder)
minecolonies:gate_iron                     general.json  pos=21  block/    OK   ModCreativeTabs.java:85  output.accept(ModItems.irongate)
minecolonies:gate_wood                     general.json  pos=22  block/    OK   ModCreativeTabs.java:86  output.accept(ModItems.woodgate)
minecolonies:floodedfarmland               food.json     pos= 1  block/    OK   ModCreativeTabs.java:166  output.accept(ModBlocks.floodedFarmland)

6 entrees, 6 ids resolus, 0 orphelin(s)
ordre du Java dans general.json : [3, 4, 7, 21, 22] -> CROISSANT (conforme)
food.json : farmland pos=0 floodedfarmland pos=1 (Java :165 puis :166)

item/colony_banner.json -> block='minecolonies:colony_banner' : bloc declare dans block/
```

**6 entrées, 6 ids résolus, 0 orphelin.** Aucune entrée du Java n'est donc restée sans id dans le port —
la liste des manquantes est vide, il n'y a rien à inventer.

### 4.3 Ampleur exacte du diff

```
$ git diff --stat -- data/minecolonies/horizon
 port-minecolonies/data/minecolonies/horizon/creative_tab/food.json   | 1 +
 .../data/minecolonies/horizon/creative_tab/general.json              | 5 +++++
 port-minecolonies/data/minecolonies/horizon/item/colony_banner.json  | 3 ++-
 3 files changed, 8 insertions(+), 1 deletion(-)
```

Trois fichiers modifiés, plus deux fichiers neufs (donc hors `git diff`, tant qu'ils ne sont pas suivis) :
ce rapport `TABS_ET_BANNIERE.md` et le script `outils/verif_tabs_banniere.py`. Aucun autre fichier du port
n'est touché : ni `recipe/`, ni `loot_table/`, ni `src/`, ni `assets/minecolonies/lang/en_us.json`, ni les
huit blocs livrés, ni leurs textures.

---

## 5. Ce que je n'ai pas pu vérifier

- **Le chargement réel.** Aucune compilation, aucun `cargo` (consigne de la mission) : je prouve que les
  trois fichiers passent `json.tool` et que chaque champ utilisé existe dans le schéma Rust lu
  (`ItemFile.block` `content.rs:654`, `CreativeTabFile.title/icon/items` `content.rs:501-505`), mais pas
  que `serde` les accepte à l'exécution. Le `deny_unknown_fields` de `ItemFile` et de `CreativeTabFile`
  interdit toute clé en trop : les trois fichiers n'en ajoutent aucune.
- **L'affichage en jeu.** Rien ici ne se voit sans lancer le jeu : la bannière s'affiche-t-elle et se
  pose-t-elle, les six entrées apparaissent-elles dans les deux onglets. Le contenu est déclaré correct, le
  rendu reste à constater.
- **Les ids d'onglet non résolus sont silencieux.** `content.rs:624-626` dit qu'un item d'onglet qu'aucun
  mod ni la vanille n'enregistre est simplement **écarté** au chargement : une faute d'id dans un onglet ne
  produit donc aucune erreur, juste une case manquante. C'est pourquoi le §4.2 vérifie chaque id fichier
  par fichier au lieu de se fier au chargeur.
- **Un point vérifié sans y toucher** : `ModCreativeTabs.java:42` accepte `ModBlocks.blockScarecrow`, et
  `general.json` place en tête `minecolonies:blockhutfield`. Ce n'est pas un écart : `BlockScarecrow` hérite
  de `AbstractBlockMinecoloniesDefault`, dont `REGISTRY_NAME = "blockhutfield"`
  (`AbstractBlockMinecoloniesDefault.java:44`). Hors de mes trois finitions, donc non modifié.
- **Rien de Rust n'a été lancé**, donc le test `src/blocks/decoration.rs:423-427` signalé faux par
  `BLOCS_LIVRES.md` §12.3 est toujours faux ; ce n'est pas mon fichier et ce n'est pas dans ce lot.
