# RAPPORT_AUDIT — `src/blueprint` contre le Java de MineColonies et de Structurize

Date : 18/11/2026. Périmètre : `src/blueprint/` (4 483 lignes, 72 tests). Java de référence lu
ligne à ligne : `strukturize-src` (`blueprints/v1/Blueprint.java`, `blueprints/v1/BlueprintUtil.java`,
`blueprints/FacingFixer.java`, `util/RotationMirror.java`, `api/util/BlockPosUtil.java`,
`storage/StructurePacks.java`) et `minecolonies-src` (`core/tileentities/TileEntityColonyBuilding.java`,
`core/util/ColonyUtils.java`, `core/util/WorkerUtil.java`, `core/placementhandlers/main/SurvivalHandler.java`,
`api/compatibility/newstruct/BlueprintMapping.java`, `core/entity/ai/workers/util/LayerBlueprintIterator.java`).

**Aucune compilation lancée** (règle 2/5). Toutes les mesures du corpus ci-dessous viennent d'un
relecteur NBT en Python écrit pour cet audit et pointé sur `data/minecolonies/blueprints/minecolonies/`
(9 515 fichiers, 24,06 Mio gzip, 337,9 Mio décompressés), pas d'un `cargo test`.

---

## 0. D'où vient la liste de travail

Il n'y avait **ni `RAPPORT_AUDIT.md` ni audit antérieur** : la liste vient de `RAPPORT.md`,
`MANQUANT.md` et des doc-comments `//!` des sept fichiers. Chaque affirmation citant `fichier.java:ligne`
a été ouverte à la ligne citée. 35 citations explicites (`Nom.java:NNN`) plus une trentaine de
citations relatives (`:540` héritant du fichier en cours de prose) : les deux jeux ont été vérifiés.

## 1. Deux prémisses fausses dans la consigne (règle 7)

1. **« Java de référence : `core/blueprints/` dans `minecolonies-src` » — ce dossier n'existe pas.**
   MineColonies ne porte pas le format : il appelle `com.ldtteam.structurize.blueprints.v1.Blueprint`
   (`core/tileentities/TileEntityColonyBuilding.java:3`, `:385-424`, `:715`, `:752`). Tout le code de
   lecture est dans `strukturize-src`, et le peu que MineColonies y ajoute est
   `api/compatibility/newstruct/BlueprintMapping.java` (table style → dossiers de huts, `:29-56`,
   `:94-120`) et `core/util/SchemFixerUtil.java` (réparation des vieux schémas, `:104-138`).
   L'audit a donc été fait contre Structurize, ce qui est la bonne source.
2. **`BlueprintPlacement` et `StructureProxy` n'existent pas** dans les deux dépôts. Ce qui existe :
   `storage/BlueprintPlacementHandling.java` (comptabilité des packs, pas du placement) et
   `placement/structure/*` (`SurvivalHandler`, `CreativeRaiderStructureHandler`, `AbstractBlueprintIterator`).
   `StructureProxy` n'a **aucune** occurrence dans `strukturize-src` ni dans `minecolonies-src`.

## 2. Écarts trouvés, et correction appliquée

### 2.1 Faux compteur : « 25 styles »

* **Ce que le module disait** : `mod.rs:7` « 25 styles × the building kinds × up to 5 levels »,
  `corpus.rs:72` « the pack is 25 styles × ~40 building kinds », `RAPPORT.md:75` « 22 des 25 styles ».
* **Ce que la mesure dit** : **23 dossiers de style contiennent des blueprints**
  (`acacia`, `ancientathens`, `birch`, `caledonia`, `cavern`, `colonial`, `darkoak`, `fortress`,
  `incan`, `jungle`, `lostcity`, `medievalbirch`, `medievaldarkoak`, `medievaloak`, `medievalspruce`,
  `nordic`, `original`, `pagoda`, `sandstone`, `shire`, `spacewars`, `truedwarven`, `warped`). Il y a
  bien **24 répertoires** de premier niveau, mais le 24e, `template/`, ne contient **que des icônes**
  (18 PNG, 0 `.blueprint`). « up to 5 levels » est exact (aucun fichier de niveau 6+).
* **Correction** : 23 dans `mod.rs`, `corpus.rs` (doc + message d'assertion) et `RAPPORT.md`, avec la
  raison (24 répertoires, `template/` = icônes). Les 24 fichiers échantillonnés touchent bien
  **22 des 23** styles (mesuré), donc l'assertion `styles.len() >= 20` reste vraie et n'a pas été
  touchée.

### 2.2 Faux compteur : la limite `MAX_CELLS`

* **Ce que le module disait** : `format.rs:135` « in cells (**8 MiB of palette indices**) ».
* **Ce qui est vrai** : 8 388 608 cellules ; un `Block` fait 24 octets (`Pos` 12 + `palette_index`
  `u16` 2 + `Arc<BlockState>` 8, aligné 8), donc le plafond est ~192 Mio de cellules, seize fois les
  16 Mio que prendraient les seuls index `u16`. Le commentaire annonçait donc une unité fausse et
  sous-estimait d'un facteur 24.
* **Correction** : le plafond est décrit en cellules avec son coût réel, et le plus gros blueprint
  réel (79 458 cellules, 943 kB) est cité comme marge (105×).

### 2.3 Règle de l'ancre : divergence réelle avec le Java (corrigée dans le code)

* **Ce que le module faisait** : `format.rs::read_primary_offset` rendait `None` dès que
  `primary_offset` était absent, donc l'ancre était **recalculée**.
* **Ce que fait le Java** : `readBlueprintFromNBT` ne teste que l'existence du compound
  `optional_data.structurize` (`BlueprintUtil.java:600-609`), puis lit les trois coordonnées avec
  `getInt` (`api/util/BlockPosUtil.java:58-64`) — qui répond **0** pour une clé absente. Un
  `structurize` vide **déclare donc l'ancre `(0, 0, 0)`** ; le recalcul
  (`Blueprint.findPrimaryBlockOffset`, `Blueprint.java:591-603`) n'a lieu que si `optional_data` ou
  `structurize` manquent. Deuxième site de la même règle : `Blueprint.java:577-584` rend l'offset
  mis en cache **sans jamais le vérifier contre la grille** (une ancre déclarée hors grille est
  gardée telle quelle).
* **Correction** : `read_primary_offset` distingue désormais « `structurize` présent » (déclaration)
  de « `structurize` absent » (recalcul), et lit les coordonnées **dans le sous-compound
  `primary_offset`** (`format.rs:786-789`), en traitant comme zéro un `structurize` qui n'est pas un
  compound, un `primary_offset` absent et un `primary_offset` d'un autre type — les trois cas où
  `getCompound` rend un compound vide. La règle est écrite au-dessus de la fonction avec ses deux
  sites.
* **Première version fausse, corrigée** : ma première écriture lisait `x`/`y`/`z` sur le compound
  `structurize` lui-même au lieu de `structurize.primary_offset`. Elle rendait donc `(0, 0, 0)` pour
  **tous** les fichiers et a cassé 7 tests existants, tous en `left: Some(Pos { x: 0, y: 0, z: 0 })`
  contre l'ancre réelle : `format.rs:927`, `:1019`, `:1044`, `:1070`, `:1190` et
  `structure_nbt.rs:1147`. La version ci-dessus est la bonne ; aucune attente de test n'a été
  modifiée pour la faire passer.

### 2.4 Citation fausse : le `getShort` des block entities

* **Ce que le module disait** (doc de `format.rs`, section « Tile entities ») : « Java reads
them with `getShort` (`:562`) ».
* **Ce que la ligne 562 dit vraiment** : `// Reading Pallete`. Les deux sites réels d'écriture/lecture
  de `x`/`y`/`z` sont `Blueprint.java:169` (`this.tileEntities[te.getShort("y")][…]` dans le
  constructeur) et `BlueprintUtil.java:455` (`compound.getInt("x")` dans `searchForTEposInTEs`) —
  c'est-à-dire que **le même Java lit ces tags à deux largeurs différentes**, ce qui justifie
  exactement la tolérance du lecteur Rust.
* **Correction** : les deux sites sont cités, et la conséquence (`getShort` tronque à 16 bits, sans
  effet ici puisque la valeur est une cellule de la grille) est dite.

### 2.5 Citations décalées (‑2 à ‑10 lignes) dans `structure_nbt.rs`

| Citation | Ce que la ligne disait | Corrigé en |
|---|---|---|
| `Blueprint.java:602` (ancre par défaut) | `return list.get(0).getPos();` | `:600`, la vraie ligne du défaut `(sizeX/2, 0, sizeZ/2)` |
| `Blueprint.java:596-604` (cellule à `blueprintDataProvider`) | ligne 596 = `}`, 604 = blanc | `:593-602` |
| `Blueprint.java:594-604` (même règle, doc du module) | 604 = blanc | `:591-603` (la fonction entière) |
| `BlueprintUtil.java:711-720` (lecteur y/z/x) | 711 = `}`, 712 = `return` ; les boucles sont 702-711 | `:702-711` |

### 2.6 `RAPPORT.md` : compteurs de lignes périmés

Le tableau annonçait 4 375 lignes / 71 tests ; le disque disait déjà **4 395 / 71** avant cet audit
(`format.rs` 1 257 et non 1 254, `structure_nbt.rs` 1 325 et non 1 315, `inflate.rs` 449, `corpus.rs`
137, `mod.rs` 85). Le tableau est refait aux valeurs mesurées après mes ajouts (4 483 / 72), avec la
mention explicite que les chiffres d'origine étaient faux de 20 lignes.

### 2.7 Documentation : la rotation n'était pas décrite, et « travail de table » était faux

`MANQUANT.md` §5 disait « `rotate`/`mirror` avec réécriture des propriétés `facing`, `axis`,
`north/south/east/west` » et chiffrait le travail comme « une table, pas d'API ». Les deux
affirmations induisent en erreur un futur porteur :

* la réécriture de propriétés n'est **pas** une table écrite à la main : c'est
  `BlockState.mirror` puis `BlockState.rotate` de vanilla (`Blueprint.java:676`, `:679`), plus
  `FacingFixer.fixMirroredFacing` (`blueprints/FacingFixer.java:60-71`) qui ne rattrape **que les
  terracottas émaillées**. Elle exige donc le registre de blocs — la même API manquante que le §3,
  ce qui rend le manque plus dur que « pas d'API » ;
* quatre autres règles décident de la justesse d'un port et n'étaient nulle part : le **sens** (`R90`
  = `CLOCKWISE_90`, `util/RotationMirror.java:14-21`, donc `+x` → `+z`), le **pivot** (aucun : la
  rotation se fait autour de l'origine puis le coin min est recalculé, `Blueprint.java:682-685` et
  `:701`), l'**échange des tailles** (`:651-663`, `:760-762`) et ce qui **bouge avec** la géométrie
  (`STRUCTURE_VOID` supprimés `:697-700`, payloads `x/y/z` réécrits `:707-709`, ancre transformée
  `:758`, entités ré-instanciées `:795-829`).

`MANQUANT.md` §5 porte maintenant ces cinq règles avec leurs lignes, et `mod.rs` renvoie dessus.

### 2.8 Un seul site cité là où le Java en a deux

`structure_nbt.rs:92-93` justifiait `world_origin = target - anchor` par le seul **écrivain**
(`BlueprintUtil.java:161`). Le site qui compte pour le port est celui du **placeur** :
`pos.subtract(blueprint.getPrimaryBlockOffset())` (`core/util/ColonyUtils.java:131`, répété
`core/util/WorkerUtil.java:259` et `core/placementhandlers/main/SurvivalHandler.java:299`).
Les deux sont maintenant cités.

## 3. Tests ajoutés

Un seul comportement changeait, donc un test (plus une assertion dans un test existant) :

1. `format.rs` → `a_structurize_compound_without_a_primary_offset_still_declares_the_anchor`
   (3 cas, chacun avec ses lignes Java en commentaire) :
   `optional_data.structurize` vide → `Some(Pos::new(0, 0, 0))` ;
   `primary_offset` partiel `{x:2, y:1}` hors grille → `Some(Pos::new(2, 1, 0))` (le Java ne vérifie
   pas une ancre déclarée, `Blueprint.java:577-584`) ;
   `optional_data` sans `structurize` → `None`, donc recalcul.
2. `structure_nbt.rs` → assertion ajoutée à `the_anchor_falls_back_the_way_structurize_does` :
   une ancre déclarée `(0, 0, 0)` reste `AnchorSource::Declared` et **n'est pas** recalculée en
   `(1, 0, 1)`. Aucun test existant supprimé ni modifié dans son attente.

## 4. Ce que j'ai vérifié comme exact (les suspects habituels, ici innocents)

* **Ordre des cellules** (`y` le plus externe, puis `z`, puis `x`, premier index dans les 16 bits de
  poids fort) : `Blueprint.java:266` (le javadoc le dit), écrivain `BlueprintUtil.java:649-658`,
  lecteur `:702-711`, masque `Blueprint.java:550`. Le **sol d'abord** est confirmé deux fois : la
  boucle Java part de `y = 0` (`:649`) et MineColonies empile ses couches de construction depuis
  `layer = 0` en montant (`LayerBlueprintIterator.setLayer`, `:73-86`, appelé par
  `EntityAIQuarrier.java:300-328`). *Nuance relevée hors périmètre* : le quarry, lui, **mine par le
  haut** (`EntityAIQuarrier.java:500`, `setLayer(getSize().getY() - 1)`), donc « le sol d'abord »
  n'est vrai que pour la construction ; cette logique appartient à `src/building`/`src/jobs`, pas ici.
* **Ordre des niveaux d'un bâtiment** : `builder1…5` et `fisherman1…5` relus ; `up to 5 levels` exact.
* **Ancre = cellule, coins en offsets négatifs** : `corner1 = {x:-8, y:-7, z:-17}` mesuré dans
  `fisherman2`, ce que produit `BlueprintUtil.java:180-181`.
* **Toutes les valeurs épinglées dans les tests du corpus** ont été recalculées et sont justes :
  `fisherman2` 12×15×21 = 3 780 cellules, palette 40, 1 543 cellules non-air, index 36 à `(8,7,17)`
  = `minecolonies:blockhutfisherman[facing=south]`, `(0,0,0)` = `structurize:blocksolidsubstitution`,
  entité `[4.5, 9.5, 17.96875]` avec `Tile(4,9,17)`, `required_mods = ["minecolonies"]` ;
  `builder1→5` palette 44/51/79/106/143, block entities 2/2/4/7/14, non-air 809/817/961/1004/1075,
  ancre (7,5,3) ; `fisherman` block entities 1/1/2/3/4 ; `fill.blueprint` 8×8×8, palette à une
  entrée, `name` = `dig`, ancre (4,0,4) ; `builder5` palette 143 ; `mediumquarryshaft1` 34×57×41 =
  79 458 cellules, 3 928 block entities, 942 967 octets.
* **Chiffres du §4 de `RAPPORT.md`** : 9 515 fichiers, 24,1 Mio gzip, 337,9 Mio décompressés,
  47 564 857 cellules, 1 055 050 block entities, 7 023 entités dont 0 sans `Pos`
  (`item_frame` 5 908, `armor_stand` 679, `painting` 309), `mcversion` 3465 partout, `architects`
  absent partout, `primary_offset` présent partout. Échantillon de 24 : 101 901 cellules,
  `ship.blueprint` 14 688 cellules / 212 block entities.
* **Aucune API inventée** : `Host::structure_template` (`host/world_edit.rs:84-91`),
  `Host::resource` (`host/resources.rs:20`), `MAX_RESOURCE_BYTES` = 64 Mio (`client/pack_finders.rs:8`),
  les deux ré-exports NBT (`exports/horizon_world.rs:7-8`, `exports/horizon_core.rs:13`),
  `StructureRotation`/`StructureMirror` (`world/structure_template.rs:5-27`) existent bien, et les
  conventions du SDK (`StructureMirror::FrontBack` = « mirror east and west », donc `x = -x`)
  tombent juste sur le port vanilla de `StructureTemplate.transform`
  (`crates/horizon-world/src/worldgen/structure/template.rs:479-498`).
* **Le format lui-même** : les 18 tags du tableau de `format.rs` tombent sur les lignes annoncées
  (`version` 210, tailles 212-214, `palette` 217-223, `blocks` 226-228, `tile_entities` 230-237,
  `entities` 240-243, `required_mods` 246-253, `name` 260, `architects` 264-269, `mcversion` 272,
  `optional_data` 274-280) ; `DEFAULT_FIXER_IF_NOT_FOUND` = 1343 = 1.12.2 (`:43`, utilisé `:560`) ;
  la correction croisée `fixCross1343` conditionnée à `oldDataVersion == 1343` (`:575-578`).

## 5. Ce que je n'ai pas pu vérifier

* **Rien n'a été compilé** (règle 5). La commande que j'aurais lancée :
  `ssh deb '/home/zaccou/bin/port-check blueprint'`. Risques résiduels de mon fait : le nouveau
  `let empty = Compound::new();` dans `read_primary_offset` (emprunt d'un local pour `unwrap_or`) et
  la construction de `Compound::from([...])` dans les tests ; tout le reste ne touche qu'à de la
  documentation.
* **`Block` fait-il exactement 24 octets ?** Déduit de la disposition des champs (`Pos` 12,
  `u16` 2, `Arc` 8, alignement 8), pas d'un `size_of` compilé. Si la disposition change, seul le
  commentaire de `MAX_CELLS` vieillit.
* **« 20 des 1 511 templates du moteur portent plusieurs palettes »** (`structure_nbt.rs:1269`) :
  les `.nbt` vanilla ne sont pas dans ce conteneur (`.local/` est git-ignoré et absent ici). Non
  revérifié, laissé tel quel.
* **La rotation elle-même reste non implémentée** : je n'ai donc écrit aucun test de rotation — il
  n'y a pas de code à tester. Les cinq règles sont écrites dans `MANQUANT.md` §5 pour que le porteur
  ait la spécification et pas seulement le manque.
* **Le sens « horaire »** est établi par la convention Minecraft (+x est, +z sud, carte nord en
  haut) et par le port de `StructureTemplate.transform` dans le moteur, pas par une exécution du jeu :
  aucune session de jeu n'a été lancée.
* **Écritures hors module** : aucune. `lib.rs`, `Cargo.toml`, `data/`, `assets/` et les autres
  modules n'ont pas été touchés ; `port-blueprint` (le crate privé) n'a pas été modifié.
