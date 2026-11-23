# Fusion des lots de langue dans `en_us.json` + audit de couverture

Session unique autorisée à écrire `assets/minecolonies/lang/en_us.json`. Sept lots pris :
`armures`, `barrackstower`, `items_a`, `items_b`, `items_c`, `blocs_a`, `blocs_b`. Aucune compilation,
aucun commit, aucun autre fichier touché (les `LANG_content_*.json` sont lus, pas modifiés : SHA-256
identiques avant/après, §1.5).

## 1. Fusion

### 1.1 Comptes avant / après

`assets/minecolonies/lang/en_us.json` : **200 clés avant → 217 clés après** (`+17`).

| Lot | clés dans le lot | ajoutées | déjà présentes, même valeur | conflits |
|---|---:|---:|---:|---:|
| `LANG_content_armures.json` | 17 | **17** | 0 | 0 |
| `LANG_content_barrackstower.json` | 2 | 0 | 2 | 0 |
| `LANG_content_items_a.json` | 29 | 0 | 29 | 0 |
| `LANG_content_items_b.json` | 39 | 0 | 39 | 0 |
| `LANG_content_items_c.json` | 28 | 0 | 28 | 0 |
| `LANG_content_blocs_a.json` | 58 | 0 | 58 | 0 |
| `LANG_content_blocs_b.json` | 28 | 0 | 28 | 0 |
| **total** | **201** | **17** | **184** | **0** |

Fait notable, vérifié clé par clé : **184 des 201 clés étaient déjà dans le fichier avec exactement la
même valeur**. Six des sept lots n'apportent donc rien de neuf ; seule `LANG_content_armures.json` en
ajoute 17. Aucun doublon de clé entre les sept lots (201 clés distinctes sur 201 entrées).

### 1.2 Les 17 clés ajoutées (toutes issues de `LANG_content_armures.json`)

| clé | valeur | ligne dans le fichier fusionné |
|---|---|---|
| `item.minecolonies.pirate_boots` | `Pirate Boots` | `en_us.json:170` |
| `item.minecolonies.pirate_cap` | `Pirate Cap` | `en_us.json:171` |
| `item.minecolonies.pirate_chest` | `Pirate Shirt` | `en_us.json:172` |
| `item.minecolonies.pirate_hat` | `Pirate Hat` | `en_us.json:173` |
| `item.minecolonies.pirate_leggins` | `Pirate Leggings` | `en_us.json:174` |
| `item.minecolonies.pirate_legs` | `Pirate Pants` | `en_us.json:175` |
| `item.minecolonies.pirate_shoes` | `Pirate Shoes` | `en_us.json:176` |
| `item.minecolonies.pirate_top` | `Pirate Top` | `en_us.json:177` |
| `item.minecolonies.plate_armor_boots` | `Plate Armor Boots` | `en_us.json:179` |
| `item.minecolonies.plate_armor_chest` | `Plate Armor Chestplate` | `en_us.json:180` |
| `item.minecolonies.plate_armor_helmet` | `Plate Armor Helmet` | `en_us.json:181` |
| `item.minecolonies.plate_armor_legs` | `Plate Armor Pants` | `en_us.json:182` |
| `item.minecolonies.santa_hat` | `Santa Hat` | `en_us.json:191` |
| `item.minecolonies.sifter_mesh_diamond` | `Diamond Mesh` | `en_us.json:192` |
| `item.minecolonies.sifter_mesh_flint` | `Flint Mesh` | `en_us.json:193` |
| `item.minecolonies.sifter_mesh_iron` | `Iron Mesh` | `en_us.json:194` |
| `item.minecolonies.sifter_mesh_string` | `String Mesh` | `en_us.json:195` |

### 1.3 Conflits

**Aucun** : les 201 clés sont soit absentes (17), soit présentes avec la même valeur (184). Aucune clé
n'a donc été écrasée, et aucune n'a été laissée de côté faute d'arbitrage.

### 1.4 Style, ordre et intégrité du fichier

- Ordre des clés : **strictement trié par clé** avant et après (vérifié : `keys == sorted(keys)`), les 17
  clés ajoutées se placent à leur rang alphabétique (bloc `item.minecolonies.pirate_*` entre `pierogi` et
  `plain_cheesecake`, `plate_armor_*` entre `plain_cheesecake` et `polenta`, `santa_hat`/`sifter_mesh_*`
  entre `rice_ball` et `soysauce`).
- UTF-8 sans BOM, fins de ligne LF, indentation 2 espaces, `": "` après chaque clé, `,` final sur les
  lignes non terminales, newline final : identiques à l'original. Aucune valeur des sept lots ne
  contient de caractère non-ASCII, de `%` ni de `§` (0 sur 201), donc `ensure_ascii` n'entre pas en jeu :
  aucune séquence d'échappement à introduire ou à imiter.
- **Preuve de non-régression du style** : en retirant du fichier écrit les 17 lignes ajoutées, on retrouve
  l'octet-identique du fichier d'origine (comparaison binaire, `True`).
- `git diff --numstat` sur le fichier : `17 0` — 17 lignes ajoutées, **0 supprimée**, aucune ligne
  existante réécrite.

### 1.5 Empreintes SHA-256

| fichier | avant | après |
|---|---|---|
| `assets/minecolonies/lang/en_us.json` | `5c234795956540c461034b4f0a4dd3aefd9ae22cf9913dd765eb22997abf0156` | `c59ada6a2a0cfa51feee5932bf0dc3c9995c8d60e448ccaa0a9da91a4bd800ca` |
| `LANG_content_armures.json` | `f0774ee27af09233f7527cadfbd23911614f24169ff4b547ac828e282c01b511` | inchangé |
| `LANG_content_barrackstower.json` | `c49c711e0f307201fde84b73d4288e3b8bf41eb875d8b9bad8ac077edb61db81` | inchangé |
| `LANG_content_blocs_a.json` | `0eb08d72eb93881d2c37f255c232e46a89102889ca7ca4725563c248f0b963f0` | inchangé |
| `LANG_content_blocs_b.json` | `fe775135ed070ed5372090bc89981375db172324f7cfa92cd32941a6b5ac79b5` | inchangé |
| `LANG_content_items_a.json` | `9fe864c1d12d88e7b02bace3738cdba3734a4fb9abcbacffa3f4a711bf6f47fe` | inchangé |
| `LANG_content_items_b.json` | `4611ca835ba4ef603bb18bc6a647aef39aafeb59750e5d999ec30c27702e693f` | inchangé |
| `LANG_content_items_c.json` | `93d2b5eb97df8d664f41647f150ecc5d3c60700690a47685f3721f2e25bdb0a2` | inchangé |

## 2. Audit de fidélité contre la source Java

### 2.1 Quel fichier de langue le Java utilise réellement

- `minecolonies-src/src/main/resources/assets/minecolonies/lang/` ne contient **qu'un seul fichier** :
  `manual_en_us.json` (3 072 lignes, 2 769 clés). Vérifié aussi par `git ls-files` sur ce dossier :
  une seule entrée, `manual_en_us.json`. Il n'y a **ni `en_us.json` généré, ni `fr_fr.json`** dans
  l'arbre, ni dans l'historique (clone superficiel, un seul commit `3438c06f`).
- Le datagen **n'enregistre aucun provider de langue** : `GatherDataHandler.java:27-70` contient 40
  `generator.addProvider(...)` (sons, modèles, loot, tags, recettes, advancements, 21 pour les workers…)
  et il n'y a ni `LanguageProvider` ni équivalent. Un `en_us.json` ne peut donc pas sortir de `runData`.
- `crowdin.yml:2` déclare bien `source: /src/main/resources/assets/minecolonies/lang/en_us.json` : en
  amont ce fichier existe (c'est l'export de traduction), mais il **n'est pas dans le dépôt qu'on a**.
- Conclusion : la seule source vérifiable pour chaque valeur est `manual_en_us.json`, qui est la source
  manuelle dont les clés finissent dans `en_us.json`. L'audit ci-dessous est fait contre lui.

### 2.2 Résultat : 0 écart sur 201 clés

Comparaison valeur par valeur, après décodage JSON (donc indépendante de l'échappement) :

| lot | clés comparées | écarts | clés absentes du Java |
|---|---:|---:|---:|
| `LANG_content_armures.json` | 17 | 0 | 0 |
| `LANG_content_barrackstower.json` | 2 | 0 | 0 |
| `LANG_content_items_a.json` | 29 | 0 | 0 |
| `LANG_content_items_b.json` | 39 | 0 | 0 |
| `LANG_content_items_c.json` | 28 | 0 | 0 |
| `LANG_content_blocs_a.json` | 58 | 0 | 0 |
| `LANG_content_blocs_b.json` | 28 | 0 | 0 |
| **total** | **201** | **0** | **0** |

**Nombre d'écarts : 0.** Comme demandé, trois exemples exacts — ils montrent ce que « identique » veut
dire ici (casse, apostrophe, ordre des mots, tout est recopié verbatim) :

1. `item.minecolonies.pirate_hat` = `"Pirate Hat"` — port `LANG_content_armures.json`, valeur écrite en
   `assets/minecolonies/lang/en_us.json:173` · Java `manual_en_us.json:1134`
   (`"item.minecolonies.pirate_hat": "Pirate Hat"`).
2. `block.minecolonies.blockhutkitchen` = `"Chef's Kitchen"` — apostrophe droite à l'intérieur de la
   chaîne, non échappée des deux côtés — port `en_us.json:64` · Java `manual_en_us.json:2151`.
3. `item.minecolonies.pita_hummus` = `"Hummus Pita"` — la valeur ne suit pas l'ordre des mots de la clé
   (`pita_hummus` → « Hummus Pita ») et a bien été recopiée telle quelle — port
   `LANG_content_items_b.json` · Java `manual_en_us.json:2812`. (Cette clé n'est pas encore dans
   `en_us.json`, voir §3 : elle vient d'un lot hors de mon périmètre.)

Contrôles complémentaires, tous négatifs : **aucune clé en double** dans les sept lots, dans
`manual_en_us.json` ni dans le fichier fusionné (2 769 / 201 / 217 clés feuilles uniques) ; **aucune clé
des sept lots sans bloc ou item correspondant** dans `data/minecolonies/horizon/{block,item}/` (0 sur
201), donc pas de clé portée « dans le vide ».

Sur les 217 clés du fichier fusionné, 206 existent dans `manual_en_us.json` et **0 diverge** ; les 11
autres sont des clés propres à Horizon, ajoutées par un travail antérieur et **hors Java** :
`block.minecolonies.blockhutbuilder.status`, `entity.minecolonies.citizen`, les 9 `mcproto.*`
(`mcproto.error.{full,no_hut_data,no_player,no_room,not_a_hut,not_a_mob,usage,write}`, `mcproto.hired`).

## 3. Couverture des blocs et des items

Périmètre mesuré : `data/minecolonies/horizon/block/*.json` = **78 blocs**,
`data/minecolonies/horizon/item/*.json` = **107 items** (aucun identifiant commun aux deux dossiers).

Résolution du nom côté Horizon (le fait qui tranche pour les items de blocs) :
`crates/horizon-client/src/item_tooltip.rs:426-429` construit `item.<ns>.<path>` puis retombe sur
`block.<ns>.<path>` ; `crates/horizon-client/src/creative.rs:168-175` fait exactement le même ordre.

### 3.1 Blocs → `block.minecolonies.<id>`

**Manquants : 0 sur 78.** Les 78 blocs ont leur clé. Le fichier porte 110 clés `block.minecolonies.*` :
79 clés de base + 30 sous-clés `.name` + 1 `.status`. Les 79 clés de base couvrent les 78 blocs ; la
79ᵉ est `block.minecolonies.colony_banner` (`en_us.json:94`), relique du Java où cet identifiant était un
bloc — dans le port c'est devenu un item (§3.3). Aucune clé `block.minecolonies.*` ne pointe donc vers un
identifiant totalement inconnu de `data/` : 0 orpheline au sens strict, 1 clé dont le préfixe a changé de
nature.

### 3.2 Items de blocs → `item.minecolonies.<id>`

Les 78 blocs sont des items de blocs : les 78 apparaissent dans les onglets créatifs
(`data/minecolonies/horizon/creative_tab/{general,huts,food}.json`, 147 entrées, toutes résolues vers un
bloc ou un item existant).

Au sens strict de la consigne (« un item de bloc a les deux clés »), **78 manquants** :

```
barrel_block, bell_pepper, blockconstructiontape, blockhutalchemist, blockhutarchery, blockhutbaker,
blockhutbarracks, blockhutbarrackstower, blockhutbeekeeper, blockhutblacksmith, blockhutbuilder,
blockhutchickenherder, blockhutcitizen, blockhutcombatacademy, blockhutcomposter, blockhutconcretemixer,
blockhutcook, blockhutcowboy, blockhutcrusher, blockhutdeliveryman, blockhutdyer, blockhutenchanter,
blockhutfarmer, blockhutfield, blockhutfisherman, blockhutfletcher, blockhutflorist, blockhutgatehouse,
blockhutglassblower, blockhutgraveyard, blockhutguardtower, blockhuthospital, blockhutkitchen,
blockhutlibrary, blockhutlumberjack, blockhutmechanic, blockhutminer, blockhutmysticalsite,
blockhutnetherworker, blockhutplantation, blockhutplantationfield, blockhutrabbithutch, blockhutsawmill,
blockhutschool, blockhutshepherd, blockhutsifter, blockhutsmeltery, blockhutstable, blockhutstonemason,
blockhutstonesmeltery, blockhutswineherder, blockhuttavern, blockhuttownhall, blockhutuniversity,
blockhutwarehouse, blockminecoloniesrack, blockpostbox, blockstash, blockwaypoint, butternut_squash,
cabbage, chickpea, colonysign, composted_dirt, corn, durum, eggplant, farmland, garlic, mediumquarry,
mint, nether_pepper, onion, peas, rice, simplequarry, soybean, tomato
```

Mais **ce n'est pas un trou visible en jeu**, et ce n'est pas une infidélité au Java : Minecraft lui-même
nomme un item de bloc par `block.<ns>.<path>` (`Item.getDescriptionId`, cité par le commentaire de
`item_tooltip.rs:424-425`), et `manual_en_us.json` ne contient **aucune** clé `item.minecolonies.*` pour
ces identifiants — vérifié sur `item.minecolonies.blockhutbuilder`, `item.minecolonies.farmland`, plus
`item.minecolonies.blockhutbarrackstower` : `<ABSENT>`. Je n'ai donc **rien ajouté** ici : ajouter 78 clés
`item.*` inventerait une surface que ni le Java ni Horizon n'utilisent.

### 3.3 Items → `item.minecolonies.<id>`

**Manquants après fusion : 22 sur 107** (39 avant la fusion ; les 17 clés d'`armures` en couvrent 17).

| item | clé manquante | où est la valeur |
|---|---|---|
| `borscht` | `item.minecolonies.borscht` | `LANG_plats.json` (lot hors périmètre) |
| `eggplant_dolma` | `item.minecolonies.eggplant_dolma` | `LANG_plats.json` |
| `fish_dinner` | `item.minecolonies.fish_dinner` | `LANG_plats.json` |
| `flatbread` | `item.minecolonies.flatbread` | `LANG_plats.json` |
| `hand_pie` | `item.minecolonies.hand_pie` | `LANG_plats.json` |
| `lamb_stew` | `item.minecolonies.lamb_stew` | `LANG_plats.json` |
| `lembas_scone` | `item.minecolonies.lembas_scone` | `LANG_plats.json` |
| `magicpotion` | `item.minecolonies.magicpotion` | `LANG_plats.json` |
| `mintchoco_cheesecake` | `item.minecolonies.mintchoco_cheesecake` | `LANG_plats.json` |
| `mistletoe` | `item.minecolonies.mistletoe` | `LANG_plats.json` |
| `mushroom_pizza` | `item.minecolonies.mushroom_pizza` | `LANG_plats.json` |
| `pita_hummus` | `item.minecolonies.pita_hummus` | `LANG_plats.json` |
| `ramen` | `item.minecolonies.ramen` | `LANG_plats.json` |
| `schnitzel` | `item.minecolonies.schnitzel` | `LANG_plats.json` |
| `spicy_eggplant` | `item.minecolonies.spicy_eggplant` | `LANG_plats.json` |
| `steak_dinner` | `item.minecolonies.steak_dinner` | `LANG_plats.json` |
| `stew_trencher` | `item.minecolonies.stew_trencher` | `LANG_plats.json` |
| `stuffed_pepper` | `item.minecolonies.stuffed_pepper` | `LANG_plats.json` |
| `stuffed_pita` | `item.minecolonies.stuffed_pita` | `LANG_plats.json` |
| `sushi_roll` | `item.minecolonies.sushi_roll` | `LANG_plats.json` |
| `tacos` | `item.minecolonies.tacos` | `LANG_plats.json` |
| `colony_banner` | `item.minecolonies.colony_banner` | **aucune clé `item.*` nulle part** — voir ci-dessous |

- 21 de ces 22 sont déjà servis par `LANG_plats.json` (21 clés `item.minecolonies.*`, 21/21 des recettes
  ci-dessus) : c'est un lot en attente **hors de mes sept**, à fusionner au tour suivant. Valeurs Java
  disponibles et conformes (`item.minecolonies.borscht` = `Borscht`, `manual_en_us.json`).
- **`colony_banner` est le seul vrai manque de contenu** : dans le port c'est un item
  (`data/minecolonies/horizon/item/colony_banner.json`, `template: minecraft:white_banner`) alors que
  dans le Java c'est un bloc, donc la valeur n'existe que sous
  `block.minecolonies.colony_banner` = `Colony Flag Banner` (`manual_en_us.json:1999`). Elle est déjà
  dans `en_us.json` sous cette forme, et la résolution `item.* → block.*` d'Horizon la fait fonctionner
  (`item_tooltip.rs:429`), mais la clé `item.minecolonies.colony_banner` n'existe nulle part. À créer au
  tour suivant, avec la valeur Java — ce n'est pas dans mes sept lots, je ne l'ai donc pas touchée.

### 3.4 Couverture nette

| mesure | résultat |
|---|---:|
| blocs avec `block.minecolonies.<id>` | 78 / 78 |
| blocs avec `item.minecolonies.<id>` (règle stricte) | 0 / 78 (sans objet : repli `block.*`, voir §3.2) |
| items avec `item.minecolonies.<id>` avant fusion | 68 / 107 |
| items avec `item.minecolonies.<id>` après fusion | **85 / 107** |
| manquants restants dûs à un autre lot | 21 (`LANG_plats.json`) |
| manquants restants sans source | 1 (`colony_banner`) |

## 4. Ce que je n'ai pas pu vérifier

- **Le `en_us.json` final d'amont** (celui que `crowdin.yml` cite comme source) n'existe ni dans l'arbre
  ni dans l'historique du clone (`3438c06f`, clone superficiel). Si cet export divergeait de
  `manual_en_us.json` pour une des 201 clés, je ne pouvais pas le voir. L'audit porte donc sur la source
  manuelle versionnée, pas sur un export de traduction.
- **Le mécanisme exact de chargement de `manual_en_us.json`** (Forge 1.20.1) : aucune source Forge sur le
  disque, et aucun code Java ne le référence par son nom. Le fait établi est « c'est le seul fichier de
  langue versionné et le datagen n'en produit pas d'autre » ; l'affirmation « Forge fusionne tous les
  `lang/*.json` » reste **à vérifier**.
- **Le rendu en jeu** : aucune compilation, aucun lancement — donc rien n'a été vu à l'écran. La
  résolution des clés est établie par lecture du code (`item_tooltip.rs:426-429`,
  `creative.rs:168-175`), pas par observation.
- **Qui a écrit les 184 clés déjà présentes** et quand : je constate leur présence et l'identité de
  valeur, je ne peux pas attribuer leur fusion à une session précise.
- **La note `_source` de `LANG_content_blocs_b.json`** affirme que `en_us.json` et `fr_fr.json` « sont
  produits par datagen et ne sont pas versionnés ». Pour le datagen, c'est faux sur cette copie
  (`GatherDataHandler.java:27-70`, aucun provider de langue) ; pour la non-version, c'est vrai ici mais
  `crowdin.yml:2` montre qu'un `en_us.json` est bien attendu dans ce dossier. Je signale l'approximation
  sans modifier le fichier (hors de mon périmètre).
- **Les sections `fr_fr`** des lots (`items_b`, `blocs_a` en portent, vides ailleurs) : hors périmètre,
  la cible étant `en_us.json`. Rien n'a été lu ni fusionné de ce côté.
- **`assets/minecolonies/items/blockhutbarrackstower.json` est absent** alors que le bloc existe et
  figure dans un onglet créatif (184 fichiers d'items pour 77 blocs + 107 items). Observation hors
  périmètre (`assets/` interdit d'écriture) : c'est peut-être un item de bloc non déclaré, à vérifier
  par une session qui a le droit d'écrire dans `assets/minecolonies/items/`.
