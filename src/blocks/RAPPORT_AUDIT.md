# Audit de fidélité de `src/blocks/` contre le Java de MineColonies

Date : 18/11/2026. Périmètre : les 4 042 lignes de `src/blocks/` (`mod.rs`,
`huts.rs`, `chantier.rs`, `decoration.rs`, `ressource.rs`, 58 tests) contre
`minecolonies-src/src/main/java/com/minecolonies/{api,core,apiimp}/`.
**Aucune compilation lancée** (règle 2) : voir §6 pour la commande exacte que
j'aurais lancée et ce qu'elle aurait vérifié.

---

## 0. D'où vient la liste de travail

Il n'y avait **ni `RAPPORT.md` ni `RAPPORT_AUDIT.md`** dans `src/blocks/` : la
liste de travail vient donc de `MANQUANT.md` et des doc-comments, comme le prévoit
la consigne. Ça a une conséquence directe : **ces doc-comments étaient la seule
affirmation du module sur lui-même**, et ils n'avaient jamais été confrontés au
Java. Les sept sections de `MANQUANT.md` ont été rouvertes une par une ; deux
étaient fausses et une incomplète — §5 (trois fichiers de contenu), l'en-tête
(« 1 700 lignes, 43 tests » : 4 042 et 58 au moment de l'audit) et §6
(`getRequirements` n'y citait qu'une de ses deux implémentations). En revanche §7
(54 descendants contre 56 porteurs du marqueur) est **juste** : vérifié.

Deuxième conséquence, à dire tout de suite : **le dossier `data/minecolonies/horizon/block/`
porte maintenant les 86 fichiers**, pas trois. `MANQUANT.md` §5 et l'en-tête de
`mod.rs` affirmaient trois. Le module prétendait donc ignorer les fichiers de
contenu alors qu'ils existaient tous — c'était la seule source externe
indépendante disponible pour recouper la table, et elle l'a été.

---

## 1. Ce que j'ai vérifié et qui tient

Vérifié ligne à ligne dans le Java, **rien à corriger** :

| Affirmation du module | Ligne qui la prouve |
| --- | --- |
| 86 blocs, 87 appels dont un commenté (`largeQuarry`) | `ModBlocksInitializer.java:60-150`, `:151` ; `ModBlocks.java:71` |
| 54 descendants d'`AbstractColonyBlock`, 56 `IBuilderUndestroyable` | `AbstractColonyBlock.java:54` + les 3 seules classes qui implémentent le marqueur (`AbstractColonyBlock`, `BlockDecorationController:51`, `BlockPlantationField:46`) |
| ordre du clic de `AbstractColonyBlock.use` (off hand, désactivé, pas de bâtiment, pas de colonie, `ACCESS_HUTS`, `openGui`) | `AbstractColonyBlock.java:185-231` |
| `getDestroyProgress` = `(pvp ? 1/(10*4) : 1/10)/30`, town hall `/12` en pvp, stash et post box `1/30` | `AbstractColonyBlock.java:105-115`, `BlockHutTownHall.java:129-130`, `BlockStash.java:62-66`, `BlockPostBox.java:40-44` |
| l'avertissement d'enfants est un **maintien** `< 100` ticks, pas un temps de recharge | `AbstractColonyBlock.java:108-112` |
| `canPaste` : quatre refus (hors colonie, `PLACE_HUTS`, 2ᵉ town hall, 2ᵉ taverne) | `AbstractBlockHut.java:305-338` |
| la taverne est la **seule** à porter `TAVERN_VISITOR` | `ModBuildingsInitializer.java:519-529` (unique occurrence d'`addBuildingModuleProducer(TAVERN_VISITOR)`) |
| 50 `blockhut*` + 2 carrières + `blockpostbox` + `blockstash`, et les lignes `source` de chaque hutte | les 50 fichiers `core/blocks/huts/*.java`, vérifiés un par un |
| `schematic_level` recolle les chiffres (`replaceAll("[^0-9]","")`) | `AbstractBlockHut.java:189-206` |
| `isVisible` faux pour la tour de caserne, sinon le tag `invisible` | `BlockHutBarracksTower.java:24-28`, `AbstractBlockHut.java:123-128` |
| `getBlueprintName` = le nom du **bâtiment**, pas du bloc | `AbstractBlockHut.java:344-347` |
| defaults de la banderole (rotation 0, facing nord), de la porte (5 états), de la tape (7 états tous faux) | `BlockColonyFlagBanner.java:36`, `AbstractBlockGate.java:74`, `BlockConstructionTape.java:58-66` |
| nombre de valeurs de `DirectionalBlock.FACING` (6) contre celui des huttes (4) | `AbstractBlockMinecoloniesDirectional.java:10` contre `AbstractColonyBlock.java:65` |
| `blockhutfield` est bien l'id hérité de l'épouvantail, pas `blockhutscarecrow` | `AbstractBlockMinecoloniesDefault.java:44` |
| matériaux : huttes 10/+∞, baril 5/1, tombe 1.5/5, herse 0/0, portes 10/50 et 7/35, compost 5/1 son gravier, cultures 0/0 sans collision | `AbstractColonyBlock.java:99`, `BlockBarrel.java:50`, `BlockMinecoloniesGrave.java:68`, `BlockWaypoint.java:34`, `AbstractBlockGate.java:73`, `BlockCompostedDirt.java:38`, `MinecoloniesCropBlock.java:93` |

---

## 2. Écarts corrigés

### 2.1 Les noms de variante de la tombe (`decoration.rs`) — le défaut le plus lourd

**Java.** `AbstractBlockMinecoloniesGrave.java:11` déclare
`EnumProperty.create("variant", GraveType.class)`, et `EnumProperty` nomme chaque
valeur par `StringRepresentable.getSerializedName()`. Or `GraveType` répond
`getName()` (`GraveType.java:65-69`), c'est-à-dire le **premier** argument du
constructeur : `"blockgravedefault"` / `"blockgravedecayed"`
(`GraveType.java:11-12`). Le troisième argument, `"default"` / `"decayed"`, est la
clé de **traduction** (`getTranslationKey`, `:60-63`) et ne touche jamais un
blockstate.

**Le port disait** `&["default", "decayed"]`, default `"default"`.

**Correction** : `&["blockgravedefault", "blockgravedecayed"]`, et default
`"blockgravedefault"` (`BlockMinecoloniesGrave.java:69`,
`setValue(VARIANT, GraveType.DEFAULT)`).

Deux sources indépendantes le confirmaient déjà dans ce dépôt :
`client_model/variants.rs:82-83` (`GRAVE2`, commenté « serialized by `name` ») et
`data/minecolonies/horizon/block/blockminecoloniesgrave.json`
(`"values": ["blockgravedefault","blockgravedecayed"]`). La table Rust était la
seule à avoir pris la clé de traduction.

**Test** : `the_two_variants_hold_java_s_own_names_in_java_s_own_order`, dont
l'assertion sur la tombe a été **corrigée contre le Java** (`:65-69`), pas
réécrite pour passer.

### 2.2 La tombe n'a aucune boîte de collision (`decoration.rs`)

`BlockMinecoloniesGrave.java:185-188` : `getCollisionShape` renvoie
`Shapes.empty()`. Le port portait `Props::stone(1.5, 5.0)`, donc `collision: true`.
Corrigé en `Props::stone(1.5, 5.0).thin()`. Le contour reste la boîte 0.1..0.9
(`:84-89`, `Form::SmallBox` inchangé) — et
`blockminecoloniesgrave.json` écrit exactement ça : `shapes` 0.1..0.9,
`collision_shapes` `[]`.

### 2.3 `Click::TownHall` disait l'inverse du code qu'il décrit (`mod.rs`)

La doc annonçait « the colony overview, **no permission** ». Le Java vérifie
`ACCESS_HUTS` (`BlockHutTownHall.java:196-201`) et, faute de ce bit, **demande au
serveur** au lieu de refuser (`:202-206`). Ce n'est pas un détail de rédaction :
c'est la règle qui dit comment un inconnu fonde ou rejoint une colonie, et
`town_hall_click` l'implémentait déjà correctement — la doc la contredisait.

### 2.4 Trois refus qui ne citaient qu'un de leurs sites (`mod.rs`)

| Refus | Ce que la doc citait | Les sites réels |
| --- | --- | --- |
| `OffHand` | `AbstractColonyBlock.java:187-190` | + `BlockHutGateHouse.java:69-72`, `BlockPlantationField.java:120-123` |
| `NoBlockEntity` | `BlockPlantationField.java:129-132`, `BlockMinecoloniesRack.java:232-245` | plantation `:125-132`, épouvantail `:106-116`, rack `:232-244`, tombe `:154-168` — et le **contrôleur de décoration est l'exception** : `SUCCESS` sans ouvrir (`BlockDecorationController.java:164-170`), pas `FAIL` |
| `LacksAccess` | `AbstractColonyBlock.java:222-226` | + rack `:232` et tombe `:156`, où Java **n'envoie aucun message** (simple `FAIL`) |

Les trois doc-comments portent maintenant leurs sites et disent lequel
`Refusal::java()` a choisi (il ne rend qu'une ligne, c'est sa signature). Le
troisième cas est le plus piégeux : un appelant qui affiche une phrase pour un rack
invente un message que Java n'envoie pas.

### 2.5 La build tool refusait ce que Java laisse passer (`mod.rs`)

`AbstractBlockHut.setup`, `:225-229` :

```java
if (!(anchor.getBlock() instanceof AbstractBlockHut<?>) || (!fancyPlacement && player.isCreative())) {
    return true;
}
```

Un ancre qui **n'est pas une hutte** n'est pas un refus : `setup` répond `true` et
le collage se fait sans logique de colonie. `build_tool` renvoyait
`Err(Refusal::NotAColonyBlock)`, c'est-à-dire un cinquième refus alors que sa
propre doc annonçait « refuses four things ». Corrigé en
`Ok(Placed { facing, building: None, linked: false })` : quatre refus, comme la
doc et comme le Java. L'assertion de
`the_build_tool_refuses_what_the_item_lets_through` qui attendait l'`Err` a été
corrigée contre `:225-229`.

### 2.6 L'épouvantail regarde à l'opposé de son poseur (`mod.rs`)

`BlockScarecrow.java:205` : `Direction.fromYRot(context.getPlayer().getYRot() + 180)`.
`placement()` appliquait `facing_from_yaw(yaw)` à tout le monde, donc donnait à
l'épouvantail le regard d'une hutte (`AbstractColonyBlock.java:237`). Corrigé par
un `match block.click` sur `Click::Scarecrow`, et **testé** :
`a_scarecrow_faces_away_from_its_placer_where_a_hut_faces_the_way_he_looks`
(yaw 0 → nord pour l'épouvantail, sud pour la hutte, nord pour les deux sans
poseur).

### 2.7 Cinq compteurs faux

| Fichier | Ce qui était écrit | Mesure |
| --- | --- | --- |
| `huts.rs` | « **Ten** of the 54 change one of those » | **Neuf** blocs : la tour de ville était comptée deux fois (son clic *et* son refus de doublon). |
| `chantier.rs` | « **Two** of the three are `IBuilderUndestroyable` » — puis n'en nommait qu'un | **Un** seul : le contrôleur. La tape descend d'`AbstractBlockMinecoloniesFalling` (`:10`), qui n'implémente pas le marqueur ; le waypoint non plus. |
| `decoration.rs` | `removeConnectionNode` à `:112-131` | `onRemove` est `:117-130` ; `:111-115` n'est qu'un `destroy` qui appelle `super`. |
| `MANQUANT.md` §5 | « trois fichiers de contenu sur 86 » | **86**. |
| `MANQUANT.md`, en-tête | « 1 700 lignes, 43 tests » | **4 042 lignes, 58 tests** (52 avant ce lot). |

Le test `the_ten_that_differ_from_the_parent_differ_where_java_says` a été
**renommé** `the_nine_…` (même corps, aucune assertion touchée) pour que le nom ne
répète pas le compteur faux ; aucun test n'a été supprimé ni désactivé.

### 2.8 Trois docs de forme qui décrivaient l'inverse du Java (`mod.rs`, `Form`)

- `Form::Rack` — « A bookcase's **cube** (`BlockMinecoloniesRack.java:103-108`) ».
  `:103-106` est `getShape` → `SHAPE = Shapes.box(0.1,0.1,0.1,0.9,0.9,0.9)`
  (`:81`), soit la **petite** boîte ; le cube est la **collision**,
  `getCollisionShape` → `Shapes.block()` (`:110-113`). Les deux affirmations
  inversées étaient dans deux variantes : `Form::Full` listait « the cube for the
  rack » en citant la ligne du *shape*.
- `Form::Crop` — « A **two-plane cross**, grown by age ». `MinecoloniesCropBlock`
  ne construit pas de croix : `SHAPE_BY_AGE` (`:72-79`) est une boîte pleine
  largeur dont la **hauteur** monte de 2/16 à 14/16, choisie par `age` (`:103-106`),
  et `noCollission()` (`:93`) en fait un contour seul.
- `Form::Empty` — « Nothing at all ». Le waypoint a `noCollission()`
  (`BlockWaypoint.java:34`) mais **aucun `getShape`** : son contour reste le cube
  vanilla, seule la collision est vide — ce que
  `blockwaypoint.json` écrit (`collision_shapes` vide, pas de clé `shapes`).

`Form::Full` porte maintenant la hauteur réelle des deux farmlands — **15/16 et
13/16**, troisième argument du constructeur (`ModBlocksInitializer.java:127-128`,
`MinecoloniesFarmland.java:71`) — qui manquait complètement.

### 2.9 `FACING_VALUES` : la doc affirmait un ordre que la liste n'a pas (`mod.rs`)

La doc disait « in vanilla's order … hence the order being the *declaration* order
and not the index order », ce qui ne veut rien dire et masquait un fait : la liste
est `north, south, east, west`, qui n'est **ni** l'ordre de l'enum `Direction`
(`DOWN, UP, NORTH, SOUTH, WEST, EAST`) **ni** celui de `Plane.HORIZONTAL`
(`NORTH, EAST, SOUTH, WEST`), le plan dont `HorizontalDirectionalBlock.FACING`
tire ses valeurs. La doc dit maintenant lequel des trois c'est, et pourquoi la
liste n'est pas renumérotée : rien ici n'indexe l'ordre
(`Values::allows` et un fichier de contenu le lisent comme un ensemble,
`facing_from_yaw` a sa propre table `by2DData`). **Voir §5** : je n'ai pas pu
prouver l'ordre de `Plane.HORIZONTAL` depuis ce disque.

### 2.10 `BREAK_WARNING_KEY` : le nom, pas la valeur (`mod.rs`)

`TranslationConstants.java:454` est
`HUT_BREAK_WARNING_CHILD_BUILDINGS = "block.minecolonies.blockhut.breakwarn.children"`.
La constante du port porte le **nom** de la constante Java, la doc dit maintenant
que la phrase est sous la clé `block.…breakwarn.children` et vit dans
`assets/minecolonies/lang/`, qui n'est pas à ce module.

### 2.11 Corrections de lignes, une par une

Chaque `fichier.java:ligne` a été relu ; voici ceux qui pointaient à côté (le
contenu restait juste, la ligne non) :

| Où | Avant | Après |
| --- | --- | --- |
| `Window::ColonyOverview` | `BlockHutTownHall.java:206-211` | `:196-206` |
| `Question::ColonyInfo` | `:210` | `:204` |
| `Window::Field` | `BlockScarecrow.java:106` | `:110` (+ la moitié lue à `:104-107`) |
| `Answer::Consume` | `BlockScarecrow.java:94-101` | `:93-99` |
| `Answer::Insert` | `BlockBarrel.java:81-87` | `:83-89` |
| `Click::GateHouse` (doc du clic) | `:59-62` / `:63-68` | `:69-72` (off hand) / `:75-79` (module) |
| `Form::TallBox` | `BlockHutGraveyard.java:22` | `:23` |
| `Form::HalfBox` | `BlockStash.java:37-40` | `:36-39` |
| `Form::Gate` | `AbstractBlockGate.java:60-61` | `:63-64` |
| `Form::Banner` | `BlockColonyFlagBanner.java:46-50` | `:31` + `:45-49`, et les 4 boîtes de la variante murale `:35-39` |
| `Form::Field` | `BlockPlantationField.java:139-157` | `:138-156` |
| `WALL_FACING` | `BlockColonyFlagWallBanner.java:44` | `:34` (déclaration ; `:44` = default) |
| `MIRROR` | `BlockDecorationController.java:94` | `:71` (déclaration ; `:94` = default) |
| `GRAVE_VARIANT` | `GraveType.java:9-12` | `:11-12` |
| `RACK_VARIANT` | `RackType.java:13-17` | `:12-16` |
| `huts.rs` (9 blocs) | `BlockHutWareHouse.java:35-41`, `BlockHutEnchanter.java:30-35`, `BlockHutBarracksTower.java:25-27`, `BlockHutGraveyard.java:22`, `BlockHutTavern.java:50-65`, `BlockHutTownHall.java:219-234` | `:33-40`, `:28-35`, `:24-28`, `:23`, `:49-64`, `:218-234` |

---

## 3. Règles manquantes ajoutées

Le brief demandait de chercher `canSurvive`/`updateShape` en priorité : le module
n'en avait **aucun**, alors que **sept** classes Java en déclarent un
(`BlockBarrel`, `AbstractBlockGate`, `BlockScarecrow`, `MinecoloniesCropBlock`,
`MinecoloniesFarmland` et les deux banderoles). Cinq règles pures ont été
ajoutées, chacune avec ses lignes Java et son test ; les deux banderoles sont
laissées nommées en §5.4 plutôt que devinées. Toutes prennent des booléens, jamais
un monde : la règle reste testable sans jeu, comme le reste du module.

| Fonction | Java | Ce qu'elle dit |
| --- | --- | --- |
| `decoration::barrel_can_survive` | `BlockBarrel.java:132-137` | le bloc dessous doit exister et **ne pas être un baril** (le seul bloc du mod qui refuse de s'empiler sur lui-même) |
| `decoration::gate_can_survive` | `AbstractBlockGate.java:199-220` | aucune autre herse dans le 3×3×3 — **position comprise** — et une face solide dessous |
| `ressource::scarecrow_can_survive` | `BlockScarecrow.java:135-148` | moitié basse : face qui porte ; moitié haute : l'épouvantail lui-même |
| `ressource::crop_can_survive` | `MinecoloniesCropBlock.java:189-193` | lumière ≥ 8 **ou** ciel visible, le sol étant **son** farmland, plus le biome |
| `ressource::farmland_can_survive` | `MinecoloniesFarmland.java:91-101` | rien de solide au-dessus ; sinon la pose donne `minecraft:dirt` (`:103-107`) |

Deux pièges relevés en les écrivant, et écrits dans leur doc :

- le scan de la herse inclut **sa propre position** (`:202`) : l'appelant doit
  lire le monde *avant* d'écrire la porte, sinon chaque porte refuserait sa
  propre place. Java ne se pose jamais la question après coup, parce que
  `updateShape` (`:188-196`) rend l'état tel quel sans appeler `canSurvive` ;
- la tombe et le contrôleur de décoration, eux, n'ont **pas** de `canSurvive` :
  ne pas en inventer un parce qu'un voisin en a un. Le rack a autre chose — un
  `updateShape` qui recolle deux racks côte à côte et recalcule `variant`
  (`BlockMinecoloniesRack.java:150-218`) — et cette règle-là reste à écrire, elle
  n'est pas de la même famille.

---

## 4. Tests

**Six tests ajoutés**, aucune suppression, aucune désactivation :

- `decoration.rs` : `a_barrel_refuses_to_stand_on_nothing_and_on_another_barrel`,
  `a_gate_refuses_a_neighbour_gate_and_wants_a_floor` ;
- `ressource.rs` : `a_crop_wants_light_its_own_soil_and_its_biome`,
  `a_scarecrow_needs_a_face_below_on_its_lower_half_and_itself_on_the_upper`,
  `a_farmland_wants_a_clear_block_above_or_it_is_placed_as_dirt` ;
- `mod.rs` : `a_scarecrow_faces_away_from_its_placer_where_a_hut_faces_the_way_he_looks`.

**Deux assertions existantes corrigées contre le Java**, avec la ligne citée en
commentaire — c'est le seul cas où une attente a bougé :

1. `the_two_variants_hold_java_s_own_names_in_java_s_own_order` :
   `["default","decayed"]` → `["blockgravedefault","blockgravedecayed"]`
   (`GraveType.java:65-69`) ;
2. `the_build_tool_refuses_what_the_item_lets_through` :
   l'ancre non-hutte attendait `Err(NotAColonyBlock)` → attend
   `Ok(Placed{ building: None, .. })` (`AbstractBlockHut.java:225-229`).

**Un test renommé** (`the_ten_…` → `the_nine_…`), corps inchangé.

---

## 5. Divergences connues, **non corrigées**, et pourquoi

### 5.1 Les noms de variante du rack (`decoration.rs`) — à corriger hors de ce dossier

Java sérialise le **premier** argument de `RackType` :
`"blockrackemptysingle"`, `"blockrackfullsingle"`, `"blockrackempty"`,
`"blockrackfull"`, `"blockrackair"` (`RackType.java:12-16`, `:70-75`). La table du
port porte le **second**, la clé de traduction (`"emptysingle"`…). C'est la même
erreur que la tombe, et trois modules du dépôt ont déjà les bons noms
(`client_model/variants.rs:85-91`, `tile_entities/rack.rs:111-112`,
`data/…/blockminecoloniesrack.json`).

**Pourquoi je ne l'ai pas corrigée** : `ui_window_10/rack.rs:474-486` lit cette
liste *dans* `src/blocks` et affirme les noms de traduction ; `:72`
(`NO_RENDER = "dontrender"`) en dépend aussi. Corriger ici seul rendrait ce
module rouge, et je n'écris pas hors de `src/blocks/` (règle 1).

**Le correctif exact**, pour qui possède `ui_window_10` :

```rust
// src/blocks/decoration.rs, RACK_VARIANT
values: Values::Enum(&[
    "blockrackemptysingle", "blockrackfullsingle", "blockrackempty",
    "blockrackfull", "blockrackair",
]),
default: "blockrackemptysingle",   // `RackType.EMPTY`, `BlockMinecoloniesRack.java:86`

// src/ui_window_10/rack.rs
pub const NO_RENDER: &str = "blockrackair";      // `:72`
assert_eq!(values[0], "blockrackemptysingle");    // `:478`
```

et l'assertion de `blocks::decoration` `the_two_variants_hold_java_s_own_names…`
(qui épingle aujourd'hui la divergence) passerait aux noms sérialisés. Tant que
ce n'est pas fait, la doc de `RACK_VARIANT` porte l'avertissement : la table est
en tort, pas le fichier de contenu.

### 5.2 `InteractionResult.SUCCESS` rendu `Answer::Pass`

Trois chemins Java **consomment** le clic et ne font rien — le stash quand le
joueur n'a pas `ACCESS_HUTS` (`BlockStash.java:106`), le baril sans block entity
(`BlockBarrel.java:91`), le contrôleur de décoration sans block entity
(`BlockDecorationController.java:170`) — et le port répond `Pass`, c'est-à-dire
« que le moteur fasse son usage ». Conséquence concrète : un bloc en main peut
être posé là où Java refuse l'interaction. Il manque une variante « consommé,
rien à faire » ; l'ajouter casse tous les `match` exhaustifs sur `Answer` **hors**
de ce dossier (le premier est `src/wire_click/mod.rs:282`), donc ce n'est pas une
correction de module. Écrit dans la doc de `Answer::Pass`.

Les quatre chemins qui **refusent** (`FAIL`) sont, eux, exacts.

### 5.3 L'ordre des quatre `facing`

Voir §2.9 : la doc est honnête maintenant, la liste n'est pas renumérotée. Si un
fichier de contenu un jour indexe l'ordre, il faudra la mettre dans l'ordre de
`Plane.HORIZONTAL` **et** changer les deux assertions qui figent aujourd'hui
l'ordre actuel : `chantier.rs::the_controller_faces_six_ways_and_the_hut_four`
(`&["north", "south", "east", "west"]`) et
`mod.rs::the_state_inventory_names_every_property_the_86_blocks_use`
(`facings[0].names()`).

### 5.4 Ce qui manque et qui demande une API ou un autre dossier

Repris dans `MANQUANT.md` §6, avec la ligne Java :

- la récolte à la houe d'une culture mûre (`MinecoloniesCropBlock.java:160-187`) :
  il faudrait `Held::Hoe` **et** un âge dans `Facts`, or `Facts` est construit
  hors de ce dossier (`src/wire_click/mod.rs:268-281`) et ne peut pas gagner de
  champ sans le casser ;
- le délai d'une seconde entre deux demandes d'info de colonie
  (`BlockHutTownHall.java:202-206`) : même raison (une horloge dans `Facts`) ;
- la validité de pose de l'épouvantail — un bloc remplaçable au-dessus
  (`BlockScarecrow.java:203-215`) : c'est `founding::placement`, dit par l'en-tête
  du module ;
- `getRequirements` : **deux** implémentations, celle du parent
  (`AbstractBlockHut.java:130-161`) **et celle du town hall**
  (`BlockHutTownHall.java:133-144`, qui ne teste que l'inventaire). `MANQUANT.md`
  §6 ne citait que la première — corrigé ;
- la collision de la herse dépend de l'état (`AbstractBlockGate.java:337-345` :
  vide quand `open`) alors que `Props` n'a qu'un booléen : il faudrait un
  `collision_shapes` par état, ce que le contenu sait déjà faire
  (`gate_iron.json`) mais que la table ne dit pas ;
- les banderoles n'ont pas de `canSurvive` modélisé (murale : le bloc derrière doit
  être solide, `BlockColonyFlagWallBanner.java:51-54` ; debout : le bloc dessous,
  `BlockColonyFlagBanner.java:39-43`). Règles triviales, laissées de côté pour ne
  pas gonfler ce lot — elles sont nommées ici plutôt qu'oubliées.

### 5.5 Écarts des fichiers de contenu (hors de mon périmètre d'écriture)

Mesurés, listés dans `MANQUANT.md` §5 : `blockhutbuilder.json` porte 2.0/6.0 (les
valeurs d'une table de craft) là où `AbstractColonyBlock.java:99` demande
10/+∞ ; **25 des 54 blocs de colonie** n'ont aucune clé `explosion_resistance`
(22 `blockhut*`, `mediumquarry`, `blockpostbox`, `blockstash`), donc retombent sur
la résistance de leur gabarit ; 28 l'écrivent `3.4e+38` / `3.4028235e+38`, qui est
bien `f32::MAX`, et le builder `6.0`. Ce sont des corrections de `data/`, pas de
code.

---

## 6. Ce que je n'ai pas pu vérifier

1. **Rien n'a été compilé** (règle 2 : deux compilations simultanées ont déjà gelé
   l'hôte). La commande que j'aurais lancée, et que l'orchestrateur doit lancer :

   ```sh
   ssh deb '/home/zaccou/bin/port-check blocks'
   ```

   Elle aurait vérifié : la syntaxe des cinq fichiers, les 52 tests d'origine plus
   les 6 ajoutés (58), et que `Props::stone(..).thin()` reste évaluable en `const`
   (c'est le cas : `thin` est `pub const fn`, et `chantier.rs:122` fait déjà
   `Props::plant(0.0, 0.0).thin()` dans la même position).

2. **L'ordre de `Direction.Plane.HORIZONTAL`** (`NORTH, EAST, SOUTH, WEST`) vient
   de ma connaissance de vanilla 1.20.1 : **le source de Minecraft n'est pas sur
   ce disque**, je n'ai donc pas de `fichier:ligne` à citer comme pour le reste.
   C'est la seule affirmation du rapport qui n'a pas de preuve locale, et c'est
   pourquoi je n'ai pas renuméroté `FACING_VALUES` sur cette base.

3. **`GraveType.getSerializedName` / `RackType.getSerializedName`** : déduits de
   `getName()` (`:55-57`/`:65-69` et `:36-39`/`:70-75`) et de la sémantique
   d'`EnumProperty`, qui n'est pas dans le dépôt non plus. Corroborés trois fois
   localement — `client_model/variants.rs:82-91` et les deux fichiers de contenu,
   `blockminecoloniesgrave.json` et `blockminecoloniesrack.json` — ce qui rend
   l'erreur certaine *en pratique*, mais la chaîne `EnumProperty` →
   `getSerializedName` reste une lecture de vanilla, pas un `fichier:ligne` du
   dépôt.

4. **Les `getDrops` d'un bloc qui se drop lui-même** : vérifiés pour le rack
   (`BlockMinecoloniesRack.java:260-266` : `new ItemStack(this, 1)`) et
   l'épouvantail (`BlockScarecrow.java:183-192` : son drop + une lanterne).
   Le port ne modélise toujours **pas** le drop du bloc lui-même — `contents` dit
   seulement « l'inventaire tombe » — et je n'ai pas ajouté de champ : il aurait
   fallu toucher `Block` et ses 86 lignes de table pour un fait que
   `generation/loot.rs` traite déjà de son côté. À trancher, pas à deviner.

5. **`isSolid()` / `isFaceSturdy` / `canSeeSky`** : les cinq `canSurvive` ajoutés
   prennent ces réponses en booléen. Ce que le monde répond réellement (un
   demi-dalle est-elle `isFaceSturdy(UP)` ?) n'est vérifiable qu'en jeu, pas sur ce
   disque.

6. **La fenêtre de réactivation** (`AbstractColonyBlock.java:203-207`) et
   l'attribution de `Answer::Open { Window::Reactivation }` : la règle du port est
   fidèle ligne à ligne, mais je n'ai pas vérifié que `openReactivationWindow`
   existe côté client dans ce port — c'est `src/ui*`, pas mon dossier.
