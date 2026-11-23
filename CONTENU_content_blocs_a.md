# CONTENU — lot `content_blocs_a` (29 noms de `MANQUANTS.md`)

**Résultat en une ligne** : les **29 noms** de la liste sont livrés ; **29/29 ont leur contenu complet**
(définition de bloc, blockstate, modèle(s), texture(s), définition d'item, table de butin).
**117 fichiers copiés verbatim de la source Java, 117/117 au même SHA-256** ; 29 définitions de blocs et
29 définitions d'items écrites ; 29 tables de butin ramenées à la forme que le moteur lit.
Rien n'a été compilé (aucun `cargo`, comme demandé) : les contrôles sont ceux du §5.

## 1. Méthode

- **Le format vient du schéma du moteur**, pas d'une convention inventée :
  `crates/horizon-mod-package/src/content.rs` (`struct BlockFile`, `deny_unknown_fields`) et
  `docs/modding/src/how-to/content-mods.md` §« A block copies its template's states ». Les trois
  fichiers déjà acceptés du port (`blockhutbuilder`, `blockwaypoint`, `farmland`) ont servi de
  gabarit d'écriture, pas de source de valeurs.
- **Template `minecraft:oak_planks` pour les 29.** Les classes Java de ces blocs dérivent de `Block`
  (`AbstractBlockMinecolonies`, `AbstractBlockMinecoloniesHorizontal`, `AbstractBlockMinecoloniesFalling`)
  ou de `Block` via `AbstractColonyBlock` : la seule classe vanilla de la chaîne est `Block`, un cube
  plein en bois qui ne porte **aucune propriété d'état**. `state_properties` peut donc déclarer
  exactement les états du Java sans collision avec le template (`content-mods.md` : « a declared name
  may not be one the template already has »). `minecraft:crafting_table`, utilisé par le placeholder
  `blockhutbuilder`, aurait ajouté `CraftingTableBlock` (`level/classes.rs:128`) : un clic droit
  aurait ouvert un établi, ce que la hut Java ne fait pas.
- **Une seule clé de contenu par propriété Java** : `hardness`, `explosion_resistance`,
  `requires_tool`, `sounds`, `map_color`, `occludes`, `render_shape`, `state_properties`,
  `default_state`, `state_light`, `shapes`, `collision_shapes`. Tout le reste (tick, block entity,
  ouverture de GUI, survie) n'a pas de clé : c'est dit bloc par bloc au §3.
- **Les modèles, blockstates, modèles d'item et textures sont copiés à l'octet** (`shutil.copyfile`),
  pas réécrits : 117 fichiers (29 blockstates, 42 modèles de bloc, 29 modèles d'item, 13 textures
  et 4 `.mcmeta`), SHA-256 source == SHA-256 copie pour les 117 (annexe §4).

## 2. Ce que le brief supposait et qui ne tient pas

1. **`assets/minecolonies/lang/en_us.json` et `fr_fr.json` n'existent pas en amont.** Le dépôt Java
   ne contient que `manual_en_us.json` (266 Ko) ; `crowdin.yml` à la racine montre que les autres
   langues sont tirées de Crowdin **à la compilation**, pas versionnées. L'anglais du livrable
   (`LANG_content_blocs_a.json`) vient donc de `manual_en_us.json` ; le français est **ma traduction**,
   signalée comme telle, alignée sur le style déjà en place dans le port (« Cabane du bâtisseur »).
2. **Aucun des 29 n'a de `textures/block/<nom>.png` en amont.** Les huttes MineColonies ne sont pas
   des cubes texturés : ce sont des modèles Blockbench multi-éléments (jusqu'à 34 éléments) qui
   empruntent les textures **vanilla** (`block/spruce_planks`, `block/stone_bricks`…) plus **13
   textures du mod** (`books/*`, `liquid/liq*`, `plate`, `sack-small`, `item/scarecrow`). Copier un
   PNG par bloc était donc impossible sans rien dessiner, ce que la règle 4 interdit : j'ai copié
   les 13 textures réellement citées, `.mcmeta` d'animation compris.
   Corollaire : le `assets/minecolonies/textures/block/blockhutbuilder.png` **déjà présent dans le
   port** (`787256b8…`) ne correspond à **aucun** fichier amont — c'est une texture fabriquée pour le
   placeholder. `blockhutbuilder` n'étant pas dans mon lot, je ne l'ai pas touché (§6).
3. **Les 29 tables de butin existaient déjà**, commitées en `d823b75` (« 146 loot tables and 98 tags,
   all copied verbatim »), mais dans la forme du datagen 1.20.1 : `"condition"` et `"function"`.
   Le moteur lit `"type"` (`verifier.py`, qui suit `crates/horizon-items/src/items.rs`) : la condition
   valait faux et le pool était sauté **en silence**, donc aucun de ces blocs ne lâchait rien.
   J'ai renommé ces clés **pour les 29 du lot** (55 clés : une par `condition`, une par `function`) ;
   `verifier.py` ne signale plus aucune erreur sur mes 29 fichiers, seulement l'avertissement
   `copy_name` (§6). Les 117 autres tables restent à faire : `verifier.py` compte **674 erreurs
   hors lot** au dernier passage (ma part était de 55).
4. **`RESISTANCE = Float.POSITIVE_INFINITY`** (`AbstractColonyBlock.java:75`) n'a pas d'écriture JSON
   (`explosion_resistance` doit être un flottant **fini**, `content.rs` : « hardness,
   explosion_resistance and friction are numbers »). J'écris `3.4e38`, le plus grand `f32` qui reste
   fini : aucune explosion vanilla ne l'atteint, donc le comportement voulu (« la hutte ne saute pas »)
   est conservé. C'est une **valeur de substitution déclarée**, pas une valeur de la source.
5. **`blockconstructiontape` est un `FallingBlock`** (`AbstractBlockMinecoloniesConstructionTape` →
   `AbstractBlockMinecoloniesFalling` → `FallingBlock`) **et** déclare `noLootTable()`
   (`BlockConstructionTape.java:54`). Aucune clé de contenu ne donne la chute, et la table de butin
   existante le fait lâcher lui-même, alors que le Java ne lâche rien. Je n'ai pas supprimé la table
   (le brief la demande quand la source en a une, et `verifier.py` refuse un bloc déclaré sans table) :
   **écart signalé, pas contourné**.
6. **`blockhutfield` n'est pas une hutte.** C'est l'**épouvantail** : `BlockScarecrow`
   (`core/blocks/BlockScarecrow.java`) enregistré sous ce nom par
   `AbstractBlockMinecoloniesDefault.REGISTRY_NAME` (`api/blocks/huts/AbstractBlockMinecoloniesDefault.java:44`).
   Il a trois états (`facing`, `half`, `lantern`), s'éclaire à 15 avec une lanterne
   (`getLightEmission`, l.74-77) et se dessine par un renderer d'entité de bloc, d'où
   `render_shape: INVISIBLE`.

## 3. Les 29 noms

Colonne « fichiers » : tout est sous `assets/minecolonies/` sauf les deux derniers de chaque ligne.
« SHA » : fichiers copiés / identiques à la source (détail complet en annexe).

| nom | fichiers écrits | SHA-256 | source | ce qui n'a pas pu être établi |
| --- | --- | --- | --- | --- |
| `barrel_block` | blockstate, 7 modèles `m/barrel_block/*.json`, item model, **aucune texture du mod** (modèles 100 % vanilla), items/, data/horizon/block + data/loot_table (réécrit) | 9/9 | `core/blocks/BlockBarrel.java:50` (propriétés), `:38` (dureté 5), `:46` (résistance 1), `:51` (défaut), `:63` (états), `:98` (forme 0→1.5) ; `api/blocks/AbstractBlockBarrel.java:14,19` (variant, facing) ; `api/blocks/types/BarrelType.java:9-16` (8 valeurs) | `canSurvive` (l.111 : il faut un bloc dessous, jamais un autre baril) et le block entity (`TileEntityBarrel`) n'ont pas de clé de contenu ; `MapColor.WOOD`=13 et `SoundType.WOOD`→`minecraft:oak_planks` sont des correspondances, pas des valeurs du JSON amont |
| `blockconstructiontape` | blockstate, m/blockconstructiontape.json (+3 modèles `m/blockconstructiontape_*.json`), item model, **aucune texture du mod** (modèles 100 % vanilla), items/, data/horizon/block + data/loot_table (réécrit) | 6/6 | `core/blocks/decorative/BlockConstructionTape.java:47-54` (propriétés), `:58-64` (défaut), `:249` (7 états) ; `api/blocks/decorative/AbstractBlockMinecoloniesConstructionTape.java:24-40` (noms d'états), `:91-135` (les 16 formes `makeShapes(2,2,16,0,16)`) | classe Java = `FallingBlock` (aucune clé de chute), `PushReaction.DESTROY` n'existe pas dans l'énumération du moteur (`PUSH_PULL/PUSH/POPPED/IMMOVEABLE/IGNORE_ENTITY`), `noLootTable()` non exprimable, `replaceable()` non exprimable ; `waterlogged` déclaré mais sans fluide (le template `oak_planks` n'est pas `SimpleWaterloggedBlock`) |
| `blockhutalchemist` | blockstate, m/blockhutalchemist.json, item model, **aucune texture du mod** (modèles 100 % vanilla), items/, data/horizon/block + data/loot_table (réécrit) | 3/3 | `BlockHutAlchemist.java:17` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutarchery` | blockstate, m/blockhutarchery.json, item model, **aucune texture du mod** (modèles 100 % vanilla), items/, data/horizon/block + data/loot_table (réécrit) | 3/3 | `BlockHutArchery.java:17` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutbaker` | blockstate, m/blockhutbaker.json, item model, t/block/sack-small.png, items/, data/horizon/block + data/loot_table (réécrit) | 4/4 | `BlockHutBaker.java:23` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutbarracks` | blockstate, m/blockhutbarracks.json, item model, t/block/books/barrackstextures.png, items/, data/horizon/block + data/loot_table (réécrit) | 4/4 | `BlockHutBarracks.java:26` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutbeekeeper` | blockstate, m/blockhutbeekeeper.json, item model, **aucune texture du mod** (modèles 100 % vanilla), items/, data/horizon/block + data/loot_table (réécrit) | 3/3 | `BlockHutBeekeeper.java:20` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutblacksmith` | blockstate, m/blockhutblacksmith.json, item model, t/block/books/paper_anvil.png, items/, data/horizon/block + data/loot_table (réécrit) | 4/4 | `BlockHutBlacksmith.java:23` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutchickenherder` | blockstate, m/blockhutchickenherder.json, item model, t/block/liquid/liq1.png, t/block/liquid/liq1.png.mcmeta, items/, data/horizon/block + data/loot_table (réécrit) | 5/5 | `BlockHutChickenHerder.java:23` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutcitizen` | blockstate, m/blockhutcitizen.json (+4 modèles `m/blockhutcitizen_*.json`), item model, t/block/books/sketchbook_1.png, t/block/liquid/liq1.png, t/block/liquid/liq1.png.mcmeta, items/, data/horizon/block + data/loot_table (réécrit) | 10/10 | `BlockHutCitizen.java:23` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutcombatacademy` | blockstate, m/blockhutcombatacademy.json, item model, **aucune texture du mod** (modèles 100 % vanilla), items/, data/horizon/block + data/loot_table (réécrit) | 3/3 | `BlockHutCombatAcademy.java:17` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutcomposter` | blockstate, m/blockhutcomposter.json, item model, **aucune texture du mod** (modèles 100 % vanilla), items/, data/horizon/block + data/loot_table (réécrit) | 3/3 | `BlockHutComposter.java:16` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutconcretemixer` | blockstate, m/blockhutconcretemixer.json, item model, t/block/liquid/liq1.png, t/block/liquid/liq1.png.mcmeta, t/block/liquid/liq2.png, t/block/liquid/liq2.png.mcmeta, t/block/liquid/liq3.png, t/block/liquid/liq3.png.mcmeta, t/block/liquid/liq4.png, t/block/liquid/liq4.png.mcmeta, items/, data/horizon/block + data/loot_table (réécrit) | 11/11 | `BlockHutConcreteMixer.java:18` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutcook` | blockstate, m/blockhutcook.json, item model, **aucune texture du mod** (modèles 100 % vanilla), items/, data/horizon/block + data/loot_table (réécrit) | 3/3 | `BlockHutCook.java:23` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutcowboy` | blockstate, m/blockhutcowboy.json, item model, **aucune texture du mod** (modèles 100 % vanilla), items/, data/horizon/block + data/loot_table (réécrit) | 3/3 | `BlockHutCowboy.java:23` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutcrusher` | blockstate, m/blockhutcrusher.json, item model, **aucune texture du mod** (modèles 100 % vanilla), items/, data/horizon/block + data/loot_table (réécrit) | 3/3 | `BlockHutCrusher.java:17` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutdeliveryman` | blockstate, m/blockhutdeliveryman.json, item model, t/block/plate.png, items/, data/horizon/block + data/loot_table (réécrit) | 4/4 | `BlockHutDeliveryman.java:24` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutdyer` | blockstate, m/blockhutdyer.json, item model, **aucune texture du mod** (modèles 100 % vanilla), items/, data/horizon/block + data/loot_table (réécrit) | 3/3 | `BlockHutDyer.java:17` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutenchanter` | blockstate, m/blockhutenchanter.json, item model, **aucune texture du mod** (modèles 100 % vanilla), items/, data/horizon/block + data/loot_table (réécrit) | 3/3 | `BlockHutEnchanter.java:19` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutfarmer` | blockstate, m/blockhutfarmer.json, item model, **aucune texture du mod** (modèles 100 % vanilla), items/, data/horizon/block + data/loot_table (réécrit) | 3/3 | `BlockHutFarmer.java:24` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutfield` | blockstate, m/blockhutfield.json, item model, t/item/scarecrow.png, items/, data/horizon/block + data/loot_table (réécrit) | 4/4 | `core/blocks/BlockScarecrow.java:63` (propriétés), `:64` (défaut), `:74-77` (lumière 15), `:130` (rendu invisible), `:151-163` (forme par moitié), `:254` (états) ; `api/blocks/huts/AbstractBlockMinecoloniesDefault.java:30,35,44` (dureté 10, résistance 10, id) | `RenderShape.INVISIBLE` (l.130 : le Java dessine par `TileEntityScarecrowRenderer`, non porté) → invisible en jeu, comme en amont sans son renderer ; `getDrops` (l.171 : lanterne rendue) et le double bloc (`canSurvive`, `neighborChanged`) ne sont pas exprimables |
| `blockhutfisherman` | blockstate, m/blockhutfisherman.json, item model, **aucune texture du mod** (modèles 100 % vanilla), items/, data/horizon/block + data/loot_table (réécrit) | 3/3 | `BlockHutFisherman.java:23` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutfletcher` | blockstate, m/blockhutfletcher.json, item model, **aucune texture du mod** (modèles 100 % vanilla), items/, data/horizon/block + data/loot_table (réécrit) | 3/3 | `BlockHutFletcher.java:17` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutflorist` | blockstate, m/blockhutflorist.json, item model, **aucune texture du mod** (modèles 100 % vanilla), items/, data/horizon/block + data/loot_table (réécrit) | 3/3 | `BlockHutFlorist.java:14` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutgatehouse` | blockstate, m/blockhutgatehouse.json, item model, t/block/books/booktexture_red.png, items/, data/horizon/block + data/loot_table (réécrit) | 4/4 | `BlockHutGateHouse.java:39` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutglassblower` | blockstate, m/blockhutglassblower.json, item model, **aucune texture du mod** (modèles 100 % vanilla), items/, data/horizon/block + data/loot_table (réécrit) | 3/3 | `BlockHutGlassblower.java:17` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhutgraveyard` | blockstate, m/blockhutgraveyard.json, item model, t/block/books/paper_graveyard.png, items/, data/horizon/block + data/loot_table (réécrit) | 4/4 | `BlockHutGraveyard.java:40` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) ; `BlockHutGraveyard.java:23` (forme 0.1→1.9) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables ; forme haute (1.9) déclarée aux deux canaux |
| `blockhutguardtower` | blockstate, m/blockhutguardtower.json, item model, t/block/books/guardpaper.png, items/, data/horizon/block + data/loot_table (réécrit) | 4/4 | `BlockHutGuardTower.java:26` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |
| `blockhuthospital` | blockstate, m/blockhuthospital.json, item model, **aucune texture du mod** (modèles 100 % vanilla), items/, data/horizon/block + data/loot_table (réécrit) | 3/3 | `BlockHutHospital.java:23` (nom) ; `api/blocks/AbstractColonyBlock.java:99` (propriétés), `:65` (facing), `:70` (dureté 10), `:75` (résistance ∞), `:80` (forme 0.1→0.9), `:281` (états), `:100` (défaut north) | `RESISTANCE = +∞` rendu par `3.4e38` ; `getDestroyProgress` (l.114 : 1/10/30 par tick, indépendant de l'outil) et le block entity de colonie ne sont pas exprimables |

## 4. Annexe — les 117 fichiers copiés, SHA-256 source et copie

| fichier (sous `assets/minecolonies/`) | SHA-256 source | SHA-256 copie | blocs |
| --- | --- | --- | --- |
| `blockstates/barrel_block.json` | `7e30eb67f056ded681fee7c7806f9e774cff155594935cc8830ac25c88860e0e` | `7e30eb67f056ded681fee7c7806f9e774cff155594935cc8830ac25c88860e0e` | barrel_block |
| `blockstates/blockconstructiontape.json` | `68a9737fe3faf12699d1ebe1165a900881d6c8ecd8e12966a255c671495b0c3c` | `68a9737fe3faf12699d1ebe1165a900881d6c8ecd8e12966a255c671495b0c3c` | blockconstructiontape |
| `blockstates/blockhutalchemist.json` | `8657340893f2ee39f6d8c5647cc83abfe81c9fdd3c433d421eac8bae964ebfc7` | `8657340893f2ee39f6d8c5647cc83abfe81c9fdd3c433d421eac8bae964ebfc7` | blockhutalchemist |
| `blockstates/blockhutarchery.json` | `68d1d4fffcf0c49a9338635da84889fa4cb4637af2e51303381fc40b2a1d0d20` | `68d1d4fffcf0c49a9338635da84889fa4cb4637af2e51303381fc40b2a1d0d20` | blockhutarchery |
| `blockstates/blockhutbaker.json` | `20ed587112c7fc3ffee8ce0eb8baa16d4a505f2765aa00d35fa1ed05ed727d53` | `20ed587112c7fc3ffee8ce0eb8baa16d4a505f2765aa00d35fa1ed05ed727d53` | blockhutbaker |
| `blockstates/blockhutbarracks.json` | `122ff3ef842c13fe9cec66f36e5835eb5d5b9a44ebc4bc35e0a0fc4e7a8379b5` | `122ff3ef842c13fe9cec66f36e5835eb5d5b9a44ebc4bc35e0a0fc4e7a8379b5` | blockhutbarracks |
| `blockstates/blockhutbeekeeper.json` | `71d4611121177b41c37f835675dd3c6f7e1a4a2bfe62ba03774739e70e6829b3` | `71d4611121177b41c37f835675dd3c6f7e1a4a2bfe62ba03774739e70e6829b3` | blockhutbeekeeper |
| `blockstates/blockhutblacksmith.json` | `636bfbcd638a8b3f440bcd591279e83f0423e2201745228c764bda1e6486fe24` | `636bfbcd638a8b3f440bcd591279e83f0423e2201745228c764bda1e6486fe24` | blockhutblacksmith |
| `blockstates/blockhutchickenherder.json` | `145435eacce5afb736a3f114d4f4779983ba5300a6d228be2ec47ad809a7582a` | `145435eacce5afb736a3f114d4f4779983ba5300a6d228be2ec47ad809a7582a` | blockhutchickenherder |
| `blockstates/blockhutcitizen.json` | `0402bf39d92e545f1ecc1788baf4a7d779174dd7ccb2ded8dfac1a98ffe4ea61` | `0402bf39d92e545f1ecc1788baf4a7d779174dd7ccb2ded8dfac1a98ffe4ea61` | blockhutcitizen |
| `blockstates/blockhutcombatacademy.json` | `768a541805ee4bf676a74b766d0202db7e0765efc35bf72b82cb07c25631cbfe` | `768a541805ee4bf676a74b766d0202db7e0765efc35bf72b82cb07c25631cbfe` | blockhutcombatacademy |
| `blockstates/blockhutcomposter.json` | `338a119478aa58ecd3fb0ad415c5bd789a25b7bb660f009a8dc3517fb7786a7e` | `338a119478aa58ecd3fb0ad415c5bd789a25b7bb660f009a8dc3517fb7786a7e` | blockhutcomposter |
| `blockstates/blockhutconcretemixer.json` | `90118c31edae66de53491f186e2395d2595c2da140a6782685ee365a587ff341` | `90118c31edae66de53491f186e2395d2595c2da140a6782685ee365a587ff341` | blockhutconcretemixer |
| `blockstates/blockhutcook.json` | `a6b5da241aba22ad1a24d5d00502eb73beeba667c9bc114817cb35e64c686acb` | `a6b5da241aba22ad1a24d5d00502eb73beeba667c9bc114817cb35e64c686acb` | blockhutcook |
| `blockstates/blockhutcowboy.json` | `303f82e0d3ac81f3519dbb8ca3b3d5ce62f9cc2a6d03e38e5ee81508fb3bb7bf` | `303f82e0d3ac81f3519dbb8ca3b3d5ce62f9cc2a6d03e38e5ee81508fb3bb7bf` | blockhutcowboy |
| `blockstates/blockhutcrusher.json` | `b00e4c237204fb77edf142d62ae8e6462cb0df631c3eb4bd9f058a5efb5f93b3` | `b00e4c237204fb77edf142d62ae8e6462cb0df631c3eb4bd9f058a5efb5f93b3` | blockhutcrusher |
| `blockstates/blockhutdeliveryman.json` | `b8a172cedb8e8f72f8712dd462c18eb01f5f6cc3a977b50371bf16797cb4c2d0` | `b8a172cedb8e8f72f8712dd462c18eb01f5f6cc3a977b50371bf16797cb4c2d0` | blockhutdeliveryman |
| `blockstates/blockhutdyer.json` | `34461a2fe1f5bfab42f9a1c8dae72789b9efd9db6e864e1c2ff21b96d66571af` | `34461a2fe1f5bfab42f9a1c8dae72789b9efd9db6e864e1c2ff21b96d66571af` | blockhutdyer |
| `blockstates/blockhutenchanter.json` | `ea30976f77ad129ef4053525a11d8180e5429cc970dca4d12412142ea9965f97` | `ea30976f77ad129ef4053525a11d8180e5429cc970dca4d12412142ea9965f97` | blockhutenchanter |
| `blockstates/blockhutfarmer.json` | `acfa55cb1fce1f18588f754169402ee2b2ec88d2855f98607d0d2e3275b699ce` | `acfa55cb1fce1f18588f754169402ee2b2ec88d2855f98607d0d2e3275b699ce` | blockhutfarmer |
| `blockstates/blockhutfield.json` | `61568d60370474b971aa211aa3f8929d0fe30e2b93f3796d436c9144a321b2e1` | `61568d60370474b971aa211aa3f8929d0fe30e2b93f3796d436c9144a321b2e1` | blockhutfield |
| `blockstates/blockhutfisherman.json` | `d29de6ef52cc1d4c3bd03644d59aea9e1e1265a263536493ec4a6777285a55fb` | `d29de6ef52cc1d4c3bd03644d59aea9e1e1265a263536493ec4a6777285a55fb` | blockhutfisherman |
| `blockstates/blockhutfletcher.json` | `b1339aa78ab05b66b4f6c76e2a58d05125288ab2b161b1eccfd24149a089e054` | `b1339aa78ab05b66b4f6c76e2a58d05125288ab2b161b1eccfd24149a089e054` | blockhutfletcher |
| `blockstates/blockhutflorist.json` | `28e37d2595e5e105e397f784c9f37a0d5960cc3404c6c2639b6ce92bdfb9de83` | `28e37d2595e5e105e397f784c9f37a0d5960cc3404c6c2639b6ce92bdfb9de83` | blockhutflorist |
| `blockstates/blockhutgatehouse.json` | `7d51b26738ae70df65eef5b9971bad89d5ad7e33b56b8a12741cf3fa960d67bd` | `7d51b26738ae70df65eef5b9971bad89d5ad7e33b56b8a12741cf3fa960d67bd` | blockhutgatehouse |
| `blockstates/blockhutglassblower.json` | `682fee10098ba48e4079b5fa5e04e751d8bb401e20921210b62be9ea0843b1df` | `682fee10098ba48e4079b5fa5e04e751d8bb401e20921210b62be9ea0843b1df` | blockhutglassblower |
| `blockstates/blockhutgraveyard.json` | `5458fffa308f29d60a23134e28992c70ee137317133ddfb8329db5cc269e0599` | `5458fffa308f29d60a23134e28992c70ee137317133ddfb8329db5cc269e0599` | blockhutgraveyard |
| `blockstates/blockhutguardtower.json` | `d4bf07c269f4bfc26af0ea421a83a3463169b151e65315470530486abeca109e` | `d4bf07c269f4bfc26af0ea421a83a3463169b151e65315470530486abeca109e` | blockhutguardtower |
| `blockstates/blockhuthospital.json` | `a4e40d2f055a2e903db1e1b9d3bde8c5a80a2a5cbb7b573449c1773bec2d97aa` | `a4e40d2f055a2e903db1e1b9d3bde8c5a80a2a5cbb7b573449c1773bec2d97aa` | blockhuthospital |
| `models/block/barrel_block/0perc_crate.json` | `9581b3e2f6b5185226664073dbc509bfe14ec20a1a1e08533ea1b653fc351a42` | `9581b3e2f6b5185226664073dbc509bfe14ec20a1a1e08533ea1b653fc351a42` | barrel_block |
| `models/block/barrel_block/100perc_crate.json` | `b3ca7122d13ceff5ed74ec1a422b7f34bf9defb1931109e3371fd841b25eb376` | `b3ca7122d13ceff5ed74ec1a422b7f34bf9defb1931109e3371fd841b25eb376` | barrel_block |
| `models/block/barrel_block/20perc_crate.json` | `a46317c87b8e9f06b955a3b63dff2ff8190b8760de0475771fdfa21e7c43b428` | `a46317c87b8e9f06b955a3b63dff2ff8190b8760de0475771fdfa21e7c43b428` | barrel_block |
| `models/block/barrel_block/40perc_crate.json` | `67d34b246e41aeaf9417f917180926e49adfcbdf329a65268397e80386cbdfb9` | `67d34b246e41aeaf9417f917180926e49adfcbdf329a65268397e80386cbdfb9` | barrel_block |
| `models/block/barrel_block/60perc_crate.json` | `bf2474b0903eb8fb644d19320e7c58ace50976e0b1fcd52f918a8894228f77b1` | `bf2474b0903eb8fb644d19320e7c58ace50976e0b1fcd52f918a8894228f77b1` | barrel_block |
| `models/block/barrel_block/80perc_crate.json` | `69c9144b8b8d35588e7925086c265db14f77e576595503099b29f7fea30f5ffb` | `69c9144b8b8d35588e7925086c265db14f77e576595503099b29f7fea30f5ffb` | barrel_block |
| `models/block/barrel_block/working_crate.json` | `7dbce7dfc3286f8c269ec4252bd725e7b70ab9a2883537fa6e451d56d80fe4ea` | `7dbce7dfc3286f8c269ec4252bd725e7b70ab9a2883537fa6e451d56d80fe4ea` | barrel_block |
| `models/block/blockconstructiontape.json` | `5b67c6ab4382293c5c67d85624a2a857edd93e9027b831278a47f2b700cd7500` | `5b67c6ab4382293c5c67d85624a2a857edd93e9027b831278a47f2b700cd7500` | blockconstructiontape |
| `models/block/blockconstructiontape_center.json` | `d12c3c8ec46137299ae2739b622e873b6a6c73f192c8d69034504d7110f8b8c3` | `d12c3c8ec46137299ae2739b622e873b6a6c73f192c8d69034504d7110f8b8c3` | blockconstructiontape |
| `models/block/blockconstructiontape_corner.json` | `eb83b0d84243d993150cbd2007ff68eed302cc1f2ef8fc16ac43777ec90821eb` | `eb83b0d84243d993150cbd2007ff68eed302cc1f2ef8fc16ac43777ec90821eb` | blockconstructiontape |
| `models/block/blockconstructiontape_inventory.json` | `2094c519a7d76cb5d6e752555f7cd0d04fc08315796eaa2a600abed6e2e24306` | `2094c519a7d76cb5d6e752555f7cd0d04fc08315796eaa2a600abed6e2e24306` | blockconstructiontape |
| `models/block/blockhutalchemist.json` | `a33eba0c7c1906b5bbac79bdaa8c3764fcf6d6221e12778e6ad4bd87e77b3df8` | `a33eba0c7c1906b5bbac79bdaa8c3764fcf6d6221e12778e6ad4bd87e77b3df8` | blockhutalchemist |
| `models/block/blockhutarchery.json` | `abd63daa1bda331d7cce28932d02aad8b271a32f408cb8690b990473f31b7bdb` | `abd63daa1bda331d7cce28932d02aad8b271a32f408cb8690b990473f31b7bdb` | blockhutarchery |
| `models/block/blockhutbaker.json` | `ac1e9c079f64ec52c9b1ba977e61df2b6c3c093b1ef015b9a21a45f3e41724f5` | `ac1e9c079f64ec52c9b1ba977e61df2b6c3c093b1ef015b9a21a45f3e41724f5` | blockhutbaker |
| `models/block/blockhutbarracks.json` | `337e539a5afd6a19f19b3c27df1d03715338eee748c8350b178f3c48328f680f` | `337e539a5afd6a19f19b3c27df1d03715338eee748c8350b178f3c48328f680f` | blockhutbarracks |
| `models/block/blockhutbeekeeper.json` | `fbe8c0b889fbfe55b5bee68191970b0f696e8a3cc47550886c3a06a3d884ab40` | `fbe8c0b889fbfe55b5bee68191970b0f696e8a3cc47550886c3a06a3d884ab40` | blockhutbeekeeper |
| `models/block/blockhutblacksmith.json` | `8af57ca44c7ce1fafecdda1919e616938698f525d6aaf0d102f3232c58e85549` | `8af57ca44c7ce1fafecdda1919e616938698f525d6aaf0d102f3232c58e85549` | blockhutblacksmith |
| `models/block/blockhutchickenherder.json` | `5a56bac44d77609c9496d9a4a53b12c76c9a5be2fa159bc64a024d00b16760f9` | `5a56bac44d77609c9496d9a4a53b12c76c9a5be2fa159bc64a024d00b16760f9` | blockhutchickenherder |
| `models/block/blockhutcitizen.json` | `fc10dc3207d6519d2ec4fcbf9e2edf87a0317a8e3934e54e6fe297076e01015e` | `fc10dc3207d6519d2ec4fcbf9e2edf87a0317a8e3934e54e6fe297076e01015e` | blockhutcitizen |
| `models/block/blockhutcitizen_1.json` | `5be5baeeaf6bfec71b7a73cf2d51fe377ed13043ec087800206131c6c1961660` | `5be5baeeaf6bfec71b7a73cf2d51fe377ed13043ec087800206131c6c1961660` | blockhutcitizen |
| `models/block/blockhutcitizen_2.json` | `e5ca831057f125d061aa6c8ca4786beb2946bf7ec8f7c2425148610763b76a16` | `e5ca831057f125d061aa6c8ca4786beb2946bf7ec8f7c2425148610763b76a16` | blockhutcitizen |
| `models/block/blockhutcitizen_3.json` | `713c5b0672ec58f7699f659f80efbdc16e459816c754edf2ca7dba12b0fc82ac` | `713c5b0672ec58f7699f659f80efbdc16e459816c754edf2ca7dba12b0fc82ac` | blockhutcitizen |
| `models/block/blockhutcitizen_4.json` | `d07d4168a2597f0730b038c532bc8adcbe9cf6ef239f19b1957d96283ee01353` | `d07d4168a2597f0730b038c532bc8adcbe9cf6ef239f19b1957d96283ee01353` | blockhutcitizen |
| `models/block/blockhutcombatacademy.json` | `2482926d409ae9002fd4d417e9e086239f456ed5d0ee629d14da3a37300dd3ae` | `2482926d409ae9002fd4d417e9e086239f456ed5d0ee629d14da3a37300dd3ae` | blockhutcombatacademy |
| `models/block/blockhutcomposter.json` | `ceaf61b35f6d9b8e27081c28eb9f94c49ef494e4432ec7df8f117b811326a65d` | `ceaf61b35f6d9b8e27081c28eb9f94c49ef494e4432ec7df8f117b811326a65d` | blockhutcomposter |
| `models/block/blockhutconcretemixer.json` | `ff3d35d63b42b34114ef0edc6d8a42874c7242b63673e5755af08b7ac29fd468` | `ff3d35d63b42b34114ef0edc6d8a42874c7242b63673e5755af08b7ac29fd468` | blockhutconcretemixer |
| `models/block/blockhutcook.json` | `7e975fd5d1381ede891f08042238e473e92bb4a61cf9d5a0278cbefb0ef1fdf7` | `7e975fd5d1381ede891f08042238e473e92bb4a61cf9d5a0278cbefb0ef1fdf7` | blockhutcook |
| `models/block/blockhutcowboy.json` | `b9e31e7f52a2625e57fa0faaaa86fdffa64878ea535f7d0e0fd1ab01dbc50afc` | `b9e31e7f52a2625e57fa0faaaa86fdffa64878ea535f7d0e0fd1ab01dbc50afc` | blockhutcowboy |
| `models/block/blockhutcrusher.json` | `7e9bda5b62c47bbd94f9505fb0d778db710fb9d9b50b641b517465fb30db858f` | `7e9bda5b62c47bbd94f9505fb0d778db710fb9d9b50b641b517465fb30db858f` | blockhutcrusher |
| `models/block/blockhutdeliveryman.json` | `64207cdbaba0983588c45c4ba9e546fedea619bf282717598d2d18e3e3edfcdd` | `64207cdbaba0983588c45c4ba9e546fedea619bf282717598d2d18e3e3edfcdd` | blockhutdeliveryman |
| `models/block/blockhutdyer.json` | `b0e8b560d8c3fff59f7a0d25cc9407286232609bf3f688a6324f13e98191cb3e` | `b0e8b560d8c3fff59f7a0d25cc9407286232609bf3f688a6324f13e98191cb3e` | blockhutdyer |
| `models/block/blockhutenchanter.json` | `88051b6a06847812d223d3592f0f9e233bc5bcba8436d37f46e45a2e5b79878e` | `88051b6a06847812d223d3592f0f9e233bc5bcba8436d37f46e45a2e5b79878e` | blockhutenchanter |
| `models/block/blockhutfarmer.json` | `2cd323be4810aed9f8e3b7d9b530e04d58fd1f1cf25f217650240778148ad235` | `2cd323be4810aed9f8e3b7d9b530e04d58fd1f1cf25f217650240778148ad235` | blockhutfarmer |
| `models/block/blockhutfield.json` | `58135f069fc56bf3e4af6bad0a4e58d466fda23dce3c87c0c624861ac1858825` | `58135f069fc56bf3e4af6bad0a4e58d466fda23dce3c87c0c624861ac1858825` | blockhutfield |
| `models/block/blockhutfisherman.json` | `a8122bc937c2b133577ddfe60646dbf2d57821a1814bd330cb84add7f8fa120c` | `a8122bc937c2b133577ddfe60646dbf2d57821a1814bd330cb84add7f8fa120c` | blockhutfisherman |
| `models/block/blockhutfletcher.json` | `fe4da6a7b4d088010d70a18d97beabeb0434f4a583baa24a84b90c9539fded13` | `fe4da6a7b4d088010d70a18d97beabeb0434f4a583baa24a84b90c9539fded13` | blockhutfletcher |
| `models/block/blockhutflorist.json` | `eb68f18c2be90d3aaf20986e6ca8b5cacbe8487cbb14663d0b85e41bbe99ac14` | `eb68f18c2be90d3aaf20986e6ca8b5cacbe8487cbb14663d0b85e41bbe99ac14` | blockhutflorist |
| `models/block/blockhutgatehouse.json` | `201a53ebf627a186a1080f823aa22386e59d84e16b2ce277df076137e5672b3e` | `201a53ebf627a186a1080f823aa22386e59d84e16b2ce277df076137e5672b3e` | blockhutgatehouse |
| `models/block/blockhutglassblower.json` | `c5d84f556d291e410f57f5c7cb9dc8c3ed8374fff74fa0f766d1c4c90398e074` | `c5d84f556d291e410f57f5c7cb9dc8c3ed8374fff74fa0f766d1c4c90398e074` | blockhutglassblower |
| `models/block/blockhutgraveyard.json` | `ce6576b09e99dbf1fb0c38e26070b974cd65721437043d7b05c09e385bf72736` | `ce6576b09e99dbf1fb0c38e26070b974cd65721437043d7b05c09e385bf72736` | blockhutgraveyard |
| `models/block/blockhutguardtower.json` | `45172ae472889f0c60a5980e97f7c0254a215c5469be30ee66d40cd167510b15` | `45172ae472889f0c60a5980e97f7c0254a215c5469be30ee66d40cd167510b15` | blockhutguardtower |
| `models/block/blockhuthospital.json` | `365b3945ac550c74882d81a3ff3600d76a01c4eb010d8ce2758170ac10a2ed25` | `365b3945ac550c74882d81a3ff3600d76a01c4eb010d8ce2758170ac10a2ed25` | blockhuthospital |
| `models/item/barrel_block.json` | `84f33f029d8bbce6a76eda657a9d9dfc9597674e3958158f66df751f38ea1079` | `84f33f029d8bbce6a76eda657a9d9dfc9597674e3958158f66df751f38ea1079` | barrel_block |
| `models/item/blockconstructiontape.json` | `570a401a8452fc1e755b5963c91441844c463a96b5b29148e7dcbe8cd849fd60` | `570a401a8452fc1e755b5963c91441844c463a96b5b29148e7dcbe8cd849fd60` | blockconstructiontape |
| `models/item/blockhutalchemist.json` | `18c8b811587463867a5485185e6536e04ef365f0a2c1253621394b0c6053a0d6` | `18c8b811587463867a5485185e6536e04ef365f0a2c1253621394b0c6053a0d6` | blockhutalchemist |
| `models/item/blockhutarchery.json` | `768495365b1459f8b06e4b3b57b4fb6c83bae0204e74b0bde082de239840dacf` | `768495365b1459f8b06e4b3b57b4fb6c83bae0204e74b0bde082de239840dacf` | blockhutarchery |
| `models/item/blockhutbaker.json` | `58ad6b89702a41304fead6c756527c8cde88a47a8acdfcc0641b64bb81dbf754` | `58ad6b89702a41304fead6c756527c8cde88a47a8acdfcc0641b64bb81dbf754` | blockhutbaker |
| `models/item/blockhutbarracks.json` | `7d664b21a548679f8345540e4e4c53ac49710968add5151b98f7132c730fe1c1` | `7d664b21a548679f8345540e4e4c53ac49710968add5151b98f7132c730fe1c1` | blockhutbarracks |
| `models/item/blockhutbeekeeper.json` | `0dc6aee1b40dd950b7cc1b26b2dc4157f94a2b9522372e48f15ca9fbdbf2fbef` | `0dc6aee1b40dd950b7cc1b26b2dc4157f94a2b9522372e48f15ca9fbdbf2fbef` | blockhutbeekeeper |
| `models/item/blockhutblacksmith.json` | `272bf986f78c57785cc11d346e8ab57567281421a4c3db8dd5c3ac468186ca0d` | `272bf986f78c57785cc11d346e8ab57567281421a4c3db8dd5c3ac468186ca0d` | blockhutblacksmith |
| `models/item/blockhutchickenherder.json` | `0560acd1d5a745854b036d75360520704e7d39dd075e2acae50d4510078c521c` | `0560acd1d5a745854b036d75360520704e7d39dd075e2acae50d4510078c521c` | blockhutchickenherder |
| `models/item/blockhutcitizen.json` | `7b56e31105e319dfaeea001b6cb6d8b528bc4f038838b622b816fa4842a0854c` | `7b56e31105e319dfaeea001b6cb6d8b528bc4f038838b622b816fa4842a0854c` | blockhutcitizen |
| `models/item/blockhutcombatacademy.json` | `7955b8ba21417ac200e8248bd39bb32ee3de5ea7bfde3056bb69e3541e1420fe` | `7955b8ba21417ac200e8248bd39bb32ee3de5ea7bfde3056bb69e3541e1420fe` | blockhutcombatacademy |
| `models/item/blockhutcomposter.json` | `a1371bda4e55da238813e063d45fb4567be96445d623bc2134479c567ac71d96` | `a1371bda4e55da238813e063d45fb4567be96445d623bc2134479c567ac71d96` | blockhutcomposter |
| `models/item/blockhutconcretemixer.json` | `7b463cf5adffd1411c78209727a7f7db6c38b6dd2532df8daace197097b3a1ff` | `7b463cf5adffd1411c78209727a7f7db6c38b6dd2532df8daace197097b3a1ff` | blockhutconcretemixer |
| `models/item/blockhutcook.json` | `9fc9ab6332b07d261f2b464e422720d81ad3df1298bccdc4c7d02eb3ee492dac` | `9fc9ab6332b07d261f2b464e422720d81ad3df1298bccdc4c7d02eb3ee492dac` | blockhutcook |
| `models/item/blockhutcowboy.json` | `20e286a8d7ffe0f5c3192ec63034c1a84c7a66ff6b623bee3af31ff86b679212` | `20e286a8d7ffe0f5c3192ec63034c1a84c7a66ff6b623bee3af31ff86b679212` | blockhutcowboy |
| `models/item/blockhutcrusher.json` | `6ac23eee0f9edee09d73f7ab01a2c08107577191d8b12aaa1e4c79150e0a2f4c` | `6ac23eee0f9edee09d73f7ab01a2c08107577191d8b12aaa1e4c79150e0a2f4c` | blockhutcrusher |
| `models/item/blockhutdeliveryman.json` | `b92693a7d764644d2c049838af3aa44a6365886c2bdad2e40f4ef6489433a91e` | `b92693a7d764644d2c049838af3aa44a6365886c2bdad2e40f4ef6489433a91e` | blockhutdeliveryman |
| `models/item/blockhutdyer.json` | `cd38a5e50c27860d18633787f5d2e1302ddd530943ef597210f868495da7baa9` | `cd38a5e50c27860d18633787f5d2e1302ddd530943ef597210f868495da7baa9` | blockhutdyer |
| `models/item/blockhutenchanter.json` | `d48efc01ecb7c3c5761875c15d84299ced08047251341ccf64698f2ffc0076ef` | `d48efc01ecb7c3c5761875c15d84299ced08047251341ccf64698f2ffc0076ef` | blockhutenchanter |
| `models/item/blockhutfarmer.json` | `a54c6d150ce820473ec93a66a58e00eb3c0cd553990ca097b220e311362e4593` | `a54c6d150ce820473ec93a66a58e00eb3c0cd553990ca097b220e311362e4593` | blockhutfarmer |
| `models/item/blockhutfield.json` | `40caca3411fec4758c7d03e06d4cf67e24a2c05c87f5e1b208510d548ba33ca9` | `40caca3411fec4758c7d03e06d4cf67e24a2c05c87f5e1b208510d548ba33ca9` | blockhutfield |
| `models/item/blockhutfisherman.json` | `6ad2e0644925e81cc01137793b3e8d33ec07c7a993b005f169ef9401b4e6db0f` | `6ad2e0644925e81cc01137793b3e8d33ec07c7a993b005f169ef9401b4e6db0f` | blockhutfisherman |
| `models/item/blockhutfletcher.json` | `8a7e43252dd926dccd1a17e1922b9ecba3da218d4167e329474ebb64a9b6e759` | `8a7e43252dd926dccd1a17e1922b9ecba3da218d4167e329474ebb64a9b6e759` | blockhutfletcher |
| `models/item/blockhutflorist.json` | `f5d8fb7b0a47b42c302b0511fbd2072dcae70960f62464277c5d2207b4c2d1e5` | `f5d8fb7b0a47b42c302b0511fbd2072dcae70960f62464277c5d2207b4c2d1e5` | blockhutflorist |
| `models/item/blockhutgatehouse.json` | `c3e1ae023a5b140dc1d49eb1296af1197e7f70afab81ea4f8ee9733bae830ed6` | `c3e1ae023a5b140dc1d49eb1296af1197e7f70afab81ea4f8ee9733bae830ed6` | blockhutgatehouse |
| `models/item/blockhutglassblower.json` | `defa5640c3a89cc6229d9418190bb32cc3eae3906aa3fa972ad39066fb5f50da` | `defa5640c3a89cc6229d9418190bb32cc3eae3906aa3fa972ad39066fb5f50da` | blockhutglassblower |
| `models/item/blockhutgraveyard.json` | `836415d67ac65ebeeeb64bae2f2691b44137102e25c3a19d58277afa992f0fb6` | `836415d67ac65ebeeeb64bae2f2691b44137102e25c3a19d58277afa992f0fb6` | blockhutgraveyard |
| `models/item/blockhutguardtower.json` | `954cfc6fdef2f30942f089e4abfdff84cb736c6ab6c6f283de92029a3be30cea` | `954cfc6fdef2f30942f089e4abfdff84cb736c6ab6c6f283de92029a3be30cea` | blockhutguardtower |
| `models/item/blockhuthospital.json` | `ba053cdea294340822a8e465e98f377bba5860d3c6fea870844d0ef1a1c7c7a9` | `ba053cdea294340822a8e465e98f377bba5860d3c6fea870844d0ef1a1c7c7a9` | blockhuthospital |
| `textures/block/books/barrackstextures.png` | `1d5e98519aad8a2249c4b9386774248410c8da64ae6974c40153252b1df90a47` | `1d5e98519aad8a2249c4b9386774248410c8da64ae6974c40153252b1df90a47` | blockhutbarracks |
| `textures/block/books/booktexture_red.png` | `0f5743711606e51f32c5f09443a4e15401ee37a9ad7bb709cfa7cdf48e0caaab` | `0f5743711606e51f32c5f09443a4e15401ee37a9ad7bb709cfa7cdf48e0caaab` | blockhutgatehouse |
| `textures/block/books/guardpaper.png` | `e9c43ecafabf8c0c73b907506f5959ca321bce9a711161641cb32d7e304f12ff` | `e9c43ecafabf8c0c73b907506f5959ca321bce9a711161641cb32d7e304f12ff` | blockhutguardtower |
| `textures/block/books/paper_anvil.png` | `29dd4c03563858cb97b61ce2cd08831a5be27ae99a22191f6adb77de5ef1a1d2` | `29dd4c03563858cb97b61ce2cd08831a5be27ae99a22191f6adb77de5ef1a1d2` | blockhutblacksmith |
| `textures/block/books/paper_graveyard.png` | `fefa910b3c4ea7ccbcd4d06a157fbbba762536aac0fbbfe4a3f4ee59c316b873` | `fefa910b3c4ea7ccbcd4d06a157fbbba762536aac0fbbfe4a3f4ee59c316b873` | blockhutgraveyard |
| `textures/block/books/sketchbook_1.png` | `86a06a5166068f14b9c0e23385d7e7d97ab44d1c42b73dd70e9bcfdbbb9e0b59` | `86a06a5166068f14b9c0e23385d7e7d97ab44d1c42b73dd70e9bcfdbbb9e0b59` | blockhutcitizen |
| `textures/block/liquid/liq1.png` | `4843fc32f344491de9243e867320452063b756ee51b3f13894707684a870c2fb` | `4843fc32f344491de9243e867320452063b756ee51b3f13894707684a870c2fb` | blockhutchickenherder, blockhutcitizen, blockhutconcretemixer |
| `textures/block/liquid/liq1.png.mcmeta` | `802acdb8f55f30146d5ed18414b21ba35650d4e550f81825ea104131c12dc4fc` | `802acdb8f55f30146d5ed18414b21ba35650d4e550f81825ea104131c12dc4fc` | blockhutchickenherder, blockhutcitizen, blockhutconcretemixer |
| `textures/block/liquid/liq2.png` | `6d4381d66e8b1a14959cc4858d0db35a258872cf2412dbd00cd0177fcd9fc710` | `6d4381d66e8b1a14959cc4858d0db35a258872cf2412dbd00cd0177fcd9fc710` | blockhutconcretemixer |
| `textures/block/liquid/liq2.png.mcmeta` | `802acdb8f55f30146d5ed18414b21ba35650d4e550f81825ea104131c12dc4fc` | `802acdb8f55f30146d5ed18414b21ba35650d4e550f81825ea104131c12dc4fc` | blockhutconcretemixer |
| `textures/block/liquid/liq3.png` | `f1f1613d2f7f709d2cd26b9c63454629ae3b28055c2e126a7fb6bfc9af20bf3c` | `f1f1613d2f7f709d2cd26b9c63454629ae3b28055c2e126a7fb6bfc9af20bf3c` | blockhutconcretemixer |
| `textures/block/liquid/liq3.png.mcmeta` | `802acdb8f55f30146d5ed18414b21ba35650d4e550f81825ea104131c12dc4fc` | `802acdb8f55f30146d5ed18414b21ba35650d4e550f81825ea104131c12dc4fc` | blockhutconcretemixer |
| `textures/block/liquid/liq4.png` | `a511108cf008018013d2ae9881c0fd4ddc71e33e871972d48e981ca6674f1295` | `a511108cf008018013d2ae9881c0fd4ddc71e33e871972d48e981ca6674f1295` | blockhutconcretemixer |
| `textures/block/liquid/liq4.png.mcmeta` | `802acdb8f55f30146d5ed18414b21ba35650d4e550f81825ea104131c12dc4fc` | `802acdb8f55f30146d5ed18414b21ba35650d4e550f81825ea104131c12dc4fc` | blockhutconcretemixer |
| `textures/block/plate.png` | `3c41e48cc7021c1462079cd923db08bf36f9fa4e1ec2678d233981757bfc96aa` | `3c41e48cc7021c1462079cd923db08bf36f9fa4e1ec2678d233981757bfc96aa` | blockhutdeliveryman |
| `textures/block/sack-small.png` | `462ceac911467e7e460d8a0dd285b845b221f51e76e029163657b827d8bb472d` | `462ceac911467e7e460d8a0dd285b845b221f51e76e029163657b827d8bb472d` | blockhutbaker |
| `textures/item/scarecrow.png` | `121e4d8f07173d65fb66bc51a44d5287f4caa1876df13b5312b20ee4fd550fad` | `121e4d8f07173d65fb66bc51a44d5287f4caa1876df13b5312b20ee4fd550fad` | blockhutfield |

## 5. Ce qui a été vérifié, et comment

Sans moteur ni compilation (interdits par le brief), sept contrôles automatiques :

1. **117/117 copies identiques** : `sha256sum` source vs port, fichier par fichier (annexe).
2. **Clés conformes au schéma** : chaque `horizon/block/*.json` ne porte que des clés de
   `struct BlockFile` et que des noms de `struct BlockProperties` (le moteur refuse l'inconnu :
   `deny_unknown_fields`).
3. **États cohérents dans les deux sens** : toute propriété citée par un blockstate est déclarée
   (`facing` 4 valeurs, `variant` 8, `north/east/south/west/corner/waterlogged` booléens, `half` 2,
   `lantern` booléen) et toute valeur du blockstate tombe dans le domaine déclaré — y compris les
   alternatives `facing=east|west` du blockstate multipart de la bande.
4. **`default_state` complet** : une valeur par propriété déclarée, dans son domaine (les 7 de la bande).
5. **Tables de formes valides** : 6 nombres par boîte, min ≤ max, 16 tuples + `default` pour la bande
   (index du Java = masque SUD=1, OUEST=2, NORD=4, EST=8), table à deux entrées (`lower`/`upper`)
   pour l'épouvantail, dont la moitié haute est en y −1..1.2 comme `BlockScarecrow.java:158`.
6. **Textures** : signature PNG sur les 13 fichiers, `dimensions != 0`, `.mcmeta` relus en JSON
   (`liquid/liq1..4` sont animées et arrivent avec leur `.mcmeta`).
7. **Chaîne de rendu** : pour les 29, `items/<id>.json` → `models/item/<id>.json` → parent →
   textures ; les 198 références `minecolonies:` des blockstates et modèles d'item du lot résolvent
   (modèle, parent, texture) dans le port, et les parents
   vanilla (`block/block`, `block/cube_all`, `item/generated`) existent bien dans le `client.jar`
   de 26.3 (vérifié dans l'archive, pas deviné).

Et le vérificateur du port : `python3 verifier.py` ne signale plus **aucune erreur** sur les 29
tables de butin du lot (il en signalait 55 : une par clé `condition` ou `function`).

**Non vérifié** : le chargement réel par le moteur (aucun `.hmod` construit), le rendu des modèles
(aucun GPU), le comportement (tick, ouverture de GUI, block entity). Aucun de ces points n'est
affirmé ici.

## 6. Hors lot, pour l'orchestrateur

- **`creative_tab/`** : les 29 ne figurent dans aucun onglet (consigne : ne pas y toucher). En
  amont, les 26 huttes vont dans l'onglet `mchuts` (`api/creativetab/ModCreativeTabs.java:30-35`,
  `ModBlocks.getHuts()`), et `blockhutfield`, `barrel_block`, `blockconstructiontape` dans
  `mcgeneral` (`:39` puis `:42`, `:48`, `:51` : `blockScarecrow`, `blockBarrel`,
  `blockConstructionTape`).
- **`assets/minecolonies/lang/`** : livré à part dans `LANG_content_blocs_a.json`.
- **`blockhutbuilder` (hors lot)** garde son placeholder : `models/block/blockhutbuilder.json` =
  `cube_all` sur une texture fabriquée, alors que la source a un modèle à 34 éléments qui cite
  `books/sketchbook_1`, `books/booktexture_brown`, `miniature` et 4 textures vanilla. Copier
  `models/block/blockhutbuilder.json`, `models/item/blockhutbuilder.json` et ces 3 PNG suffirait à
  l'aligner ; je ne l'ai pas fait, il n'est pas dans les 29.
- **`blockhutbarrackstower`** : table de butin présente, bloc non déclaré (hors lot) — `verifier.py`
  le signale.
- **`minecraft:copy_name` n'est pas dans `FUNCTION_TYPES`** : une hutte cassée ne transmet pas son
  nom à l'item, même avec la table corrigée. C'est une limite du moteur, pas du contenu.
- **674 erreurs `verifier.py`** restent hors lot (tables de butin en forme 1.20.1, dossiers de tags
  au pluriel `blocks/`/`items/`). Pour les tables, la transformation est un renommage mécanique de
  deux clés — `"condition": X` → `"type": X` et `"function": X` → `"type": X` — à appliquer aux
  117 tables restantes ; aucun autre champ ne bouge.

