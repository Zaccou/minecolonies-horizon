# Audit de fidélité de `src/client_model/` contre le Java de MineColonies

Périmètre : les 5 588 lignes que comptait `src/client_model/` au départ (5 824 après cet
audit : les ajouts sont les commentaires de source et les 6 tests nouveaux) — `blockstate.rs`,
`variants.rs`, `transforms.rs`, `textures.rs`, `mod.rs`, la table générée `table.rs` et son
script `generer_table.py`. Java de référence : `src/main/java/com/minecolonies/**` et les JSON de
`src/main/resources/assets/minecolonies/` de `/home/zaccou/opencode-server/workspace/minecolonies-src`.

Aucune compilation lancée (règle de la mission) : voir §6 pour la commande exacte que
l'orchestrateur doit passer.

---

## 0. D'où vient la liste de travail

**Il n'y avait ni `RAPPORT.md` ni `RAPPORT_AUDIT.md`** dans `src/client_model/`. La liste de
travail vient donc, comme le prévoit la méthode :

1. de `MANQUANT.md` (144 lignes au départ, 153 après cet audit : 7 sections, chaque
   affirmation portant un `fichier.java:ligne`) ;
2. des doc-comments `//!` des cinq fichiers, qui sont eux-mêmes une liste d'affirmations
   mesurées (« 95 fichiers », « 22 files », « 2 105 elements », « 457 textures »…) ;
3. de la table générée `table.rs` (95 lignes, un `source: "fichier.java:ligne"` par ligne).

### Deux prémisses de la commande sont fausses, et il faut le dire

La commande demande de chercher « les chemins de texture, les couleurs par calque, les délais
déplacement/rotation des animations, les positions d'ancrage des overlays ». **Aucun de ces
quatre objets n'est dans ce module**, et ce n'est pas un manque du port :

| Ce que la commande cherche | Où il est réellement | Pourquoi pas ici |
| --- | --- | --- |
| chemins de texture | les JSON de contenu (`data/`, `assets/`) et `textures.rs` **ne construit aucun chemin** : il résout des clés `#nom` et compare des suffixes de noms vanilla | un nom de fichier faux ne peut pas naître ici : le module lit des valeurs déjà écrites dans le JSON, il ne les fabrique pas |
| couleurs par calque | il n'y en a pas dans MineColonies : la variation de couleur est un **échange de textures** (un modèle enfant qui re-pointe 2 clés), cf. `textures.rs` et `MANQUANT.md` | la seule notion de couleur ici est `textures::shade`, qui **classe** 35 sprites vanilla, il ne les teinte pas |
| délais d'animation | `src/render/models.rs` + le moteur (`EntityRenderState`) | `core/client/model/` (95 fichiers, 9 168 lignes) est fait de modèles d'entités, pas de blocs ; ce module ne porte que le **bloc et l'objet** |
| ancrages d'overlay | `src/client_gui/`, `src/ui_window_*/` | rien d'écran ici |

Le vrai risque de « rectangle magenta » de ce module est ailleurs, et il est nommé : un
`#nom` qui ne résout pas (`Refusal::MissingTexture`), un id de modèle invalide
(`Refusal::BadModelId`), et un **domaine de propriétés faux** — qui ne casse rien, ne se voit
pas, et fait compter juste un nombre faux. C'est le défaut n° 1 trouvé ci-dessous.

---

## 1. Méthode de vérification

Pour chaque affirmation, trois moyens, dans cet ordre :

1. **Relire le Java à la ligne citée** (`sed -n`/`grep -n`), pas la phrase qui la résume.
2. **Recompter sur les données** : un vérificateur Python indépendant, écrit pour cet audit
   (il ne réutilise pas `generer_table.py`), qui reparcourt les 95 blockstates, énumère les
   états depuis les propriétés déclarées dans la table et résout chaque état avec la
   sémantique réelle (première clé `variants` qui matche, sinon les cas `multipart`).
   **Résultat : 0 divergence** sur `kind`, `selectors`, `named`, `models`, `turns`,
   `uvlock`, `weights`, `covered` pour les 95 lignes, et `covered == state_count` vérifié
   état par état. La table **n'a pas dérivé** des JSON : c'est le seul point du module que
   l'audit n'a pas eu à corriger.
   Limite de ce vérificateur, et c'est exactement par là que le défaut du §2 est passé : il
   valide la table **contre les JSON avec les domaines de propriétés que la table déclare**.
   Un domaine faux est invisible pour lui (il énumère 4 états là où le bloc en a 16, et
   trouve 4 nommés — 0 divergence, conclusion fausse). D'où la vérification séparée, faite à
   la main, des **13 corps `createBlockStateDefinition`** du Java
   (`grep -rn createBlockStateDefinition`) et de la chaîne d'héritage de chaque bloc, plus
   `generer_table.py --audit`, qui énumère depuis les propriétés **de la table** et imprime
   `etats=`/`couverts=` — c'est lui qui a montré `etats=16 couverts=16` après correction.
3. **Recompter sur les modèles** : `python3 src/client_model/generer_table.py --audit-modeles`
   (2 105 éléments, 1 540 rotations, 701 références de texture) — le script du module,
   donc la même source que la doc, plus une vérification indépendante en Python pour les
   angles et les `rescale`.

---

## 2. Le défaut principal : `blockhutfield` est le scarecrow, et sa ligne comptait 4 états au lieu de 16

C'est le seul écart qui change une **donnée** et pas seulement une phrase.

**Ce que le Java dit.**

- `core/blocks/BlockScarecrow.java:68-70` : `getRegistryName()` renvoie
  `new ResourceLocation(Constants.MOD_ID, REGISTRY_NAME)` — or `BlockScarecrow` **ne déclare
  pas** `REGISTRY_NAME` : il hérite de
  `api/blocks/huts/AbstractBlockMinecoloniesDefault.java:44`
  (`public static final String REGISTRY_NAME = "blockhutfield";`). Le bloc enregistré par
  `apiimp/initializer/ModBlocksInitializer.java:66`
  (`ModBlocks.blockScarecrow = new BlockScarecrow()...`) s'appelle donc **`blockhutfield`**.
- `core/blocks/BlockScarecrow.java:254-257` :
  `builder.add(HALF, FACING, LANTERN)` avec
  `HALF = BlockStateProperties.DOUBLE_BLOCK_HALF` (`:54`, 2 valeurs),
  `FACING = HorizontalDirectionalBlock.FACING`
  (`AbstractBlockMinecoloniesDefault.java:16`, 4 valeurs) et
  `LANTERN = BooleanProperty.create("lantern")` (`:56`, 2 valeurs) → **16 états**.
- `assets/minecolonies/blockstates/blockhutfield.json` n'écrit que quatre clés
  `facing=east|south|west|north`. Une clé qui omet une propriété matche **toutes** ses
  valeurs : ces quatre clés couvrent donc les **16** états.

**Ce que la table disait.** `props: &[p("facing", FACING4)]`, `covered: 4`,
`source: "AbstractBlockMinecoloniesDefault.java:44"`. Les deux nombres étaient faux **dans
le même sens** : `state_count()` valait 4 parce que le domaine était faux, et le
`covered: 4` du JSON tombait juste sur ce faux domaine. Le test
`no_state_of_any_block_is_left_without_a_model` **prouvait une tautologie** (4 == 4), et la
doc en tirait « `uncovered` is 0 for all 95 » — vrai pour les 88 fichiers de blocs, faux pour
les 7 modèles d'objet (1 état, 0 sélecteur).

**Ce que ça cache vraiment.** Le fichier est complet, mais il ne nomme que `facing` : `half`
et `lantern` sont des **jokers** (`Family::wildcards`). Conséquence de données, pas de rendu
manquant : le haut du scarecrow dessine le modèle du bas, et une lanterne allumée ne change
rien au modèle. C'est un vrai défaut du mod amont, et il est maintenant visible dans la table
(`wildcards == ["half", "lantern"]`) au lieu d'être invisible.

**Correction appliquée.**

- `table.rs`, ligne `blockhutfield` : `props: &[p("half", HALF2), p("facing", FACING4),
  p("lantern", BOOL2)]` (l'ordre du Java), `covered: 16`, `source: "BlockScarecrow.java:256"`,
  avec les lignes Java en commentaire dans la ligne.
- `print` de la ligne et `FINGERPRINT` **changent** (contrairement à ce que j'ai écrit dans
  une première version de ce rapport : `covered` fait partie du texte canonique). Recalculés
  avec la même FNV-1a : `print = 0x04016b450939c570`, `FINGERPRINT = 0x5d7f1623e6d595a2`.
  Vérification : mon implémentation reproduit **les 95 `print` d'origine et l'ancienne
  empreinte `0x594a0bcd8042765f`** avant de calculer les nouveaux, et
  `generer_table.py --audit` imprime la même nouvelle empreinte — deux chemins indépendants,
  même valeur. `variants::MEASURED` suit `FINGERPRINT`, donc c'est le seul autre endroit
  touché, et il l'est par une constante.
- `generer_table.py` : la même entrée `decl["blockhutfield"]`, avec la raison en commentaire,
  pour qu'une régénération ne perde pas la correction.
- `variants.rs` : doc `Family::uncovered` (0 pour les 88, 1 pour les 7 modèles d'objet),
  doc `Family::wildcards` (10 → **11** fichiers, le scarecrow avec `half` et `lantern`),
  en-tête (les corps `createBlockStateDefinition` sont **13**, pas neuf, et la liste
  omettait précisément `BlockScarecrow` — c'est ce qui a caché le domaine faux).
- Tests : `no_state_of_any_block_is_left_without_a_model` (le test existant **garde son nom** :
  la règle qu'il énonce est vraie ; il vérifie maintenant les **88** fichiers de blocs avec
  les bons domaines, scarecrow compris, et les 7 modèles d'objet à part)
  et `the_scarecrow_declares_sixteen_states_and_names_them_all` (3 propriétés, 4 sélecteurs,
  16 états, `covered` 16, `uncovered` 0, `wildcards == ["half","lantern"]`, `source`).
- Troisième site de la même correction, trouvé **par la compilation** :
  `variants::a_row_is_reached_by_its_registry_path` attendait encore
  `source == "AbstractBlockMinecoloniesDefault.java:44"`. Tranché contre le Java :
  `api/blocks/huts/AbstractBlockMinecoloniesDefault.java:44` est
  `REGISTRY_NAME = "blockhutfield"` (le **nom**, aucun état), tandis que
  `core/blocks/BlockScarecrow.java:256` est `builder.add(HALF, FACING, LANTERN)` — la
  définition d'état que `Family::source` désigne, et celle dont la ligne vient. Aucun des
  parents ne déclare de `createBlockStateDefinition` (`grep` : zéro occurrence dans
  `AbstractBlockMinecoloniesDefault`), donc `:44` ne peut pas être la définition d'état. Le
  **code** avait raison, l'attente était périmée : elle est alignée sur `:256` et le
  commentaire du test cite désormais les deux lignes, pour que la prochaine lecture ne
  re-dérive pas la ligne fausse.

### Mon erreur, corrigée dans ce rapport

Ma première version de cet audit concluait « 12 états sur 16 n'ont pas de modèle » et posait
`covered: 4`. C'était faux : j'avais oublié qu'une clé qui omet `half` et `lantern` matche
toutes leurs valeurs, donc les 4 clés couvrent 16 états. Le vérificateur du §1 ne pouvait pas
me contredire — il validait la table *avec le domaine de la table*, donc 4 états, 4 couverts.
C'est `generer_table.py --audit`, qui énumère depuis les propriétés **corrigées**, qui a
imprimé `etats=16 couverts=16` et m'a fait relire ma propre conclusion. Le défaut réel est
plus petit et plus intéressant : la ligne était **auto-cohérente et fausse**, et ce qui le
révèle est `wildcards`, pas `uncovered`.

Effet de bord assumé : le nombre de fichiers « qui laissent une propriété hors de leurs clés »
passe de 10 à 11, et le test `ten_files_leave_a_property_out_of_their_keys` devient
`eleven_files_leave_a_property_out_of_their_keys`.

---

## 3. Les quatre classes de défauts déjà payées, cherchées en premier

### 3.1 Compteurs faux

| Où | Ce qui était écrit | Ce que la mesure dit | Preuve |
| --- | --- | --- | --- |
| `variants.rs` en-tête, point 1 | « a caller that assumes "north is 0" draws **78** of the 87 variant files wrong » | **42** : 32 `B` + 1 `C` + 5 `D` + 2 folded + 1 per-variant + 1 vertical. Les 22 fichiers `A` et les 23 sans `facing` tombent juste par accident. 78 n'est ni 87−22 (65) ni le nombre de fichiers qui nomment un `facing` (64) | recompté sur les 95 JSON ; assertion ajoutée dans `four_facing_conventions_and_the_rest_are_not_rotations` |
| `transforms.rs` en-tête, `ElementRotation::is_noop` | « **912** … so **43 %** of all elements and **59 %** of the rotation records are no-ops » | les rotations d'angle 0 sont **928** (912 sur l'axe `y`, 16 sur `x`/`z`) → **44 %** des 2 105 éléments et **60 %** des 1 540 rotations. Le script du module imprime lui-même `angles: {…, 0: 928, …}` | `generer_table.py --audit-modeles` ; test renommé `an_angle_of_zero_is_a_noop` (son ancien nom affirmait « nine hundred and twelve » sans rien vérifier) |
| `textures.rs` en-tête et commentaire du test `CITIZEN` | « inherits all 33 elements and **16** textures », « its **16** keys » | **14** clés de texture — et le test, deux lignes plus bas, assertait déjà `parent.pairs.len() == 14` : la doc contredisait son propre champ | `models/block/blockhutcitizen.json` (33 éléments, 14 clés) |
| `blockstate.rs`, `VariantSet::Single` | « the common case, **87** of the 88 block files » | **86** fichiers n'ont que des sélecteurs simples ; 87 en ont au moins un (le rack mélange les deux formes) ; `blockhutcitizen` n'a que des ensembles pondérés | recompté sur les 88 fichiers de blocs |
| `MANQUANT.md` §1 | « **3 occurrences** [de `ModelData`] dans `src/main/java` » | **9 lignes** dans **3 fichiers** (`TileEntityRack`, `TileEntityColonySignRenderer`, l'aide JEI) et 0 dans `core/client/model/` | `grep -rn ModelData` |
| `mod.rs` + `MANQUANT.md` §7 | « the **91** entity models » / « Les 91 modèles d'entité » | **94** : 95 fichiers moins `package-info.java`, soit 82 citoyens + mercenaire + épouvantail + lance + 9 raiders = 94. Le chiffre contredisait sa propre énumération dans la même phrase | `find core/client/model -name '*.java'` (95), `grep -l "extends CitizenModel"` (82) |
| `table.rs` + `mod.rs` | ligne `blockhutfield` : `props: &[p("facing", FACING4)]`, `covered: 4` ; « `Family::uncovered` is 0 for all 95 » | le bloc a **16** états (`BlockScarecrow.java:256`) et les 4 clés `facing` les couvrent tous : `covered` = **16**. `uncovered` vaut 0 pour les 88 fichiers de blocs et **1** pour chacun des 7 modèles d'objet | voir §2 |

### 3.2 Un refus, deux sites dans le Java

- `MANQUANT.md` §1 citait `TileEntityRack.getModelData` à `core/tileentities/TileEntityRack.java:756`
  et `:766-774`. **`:756` est `this.requestModelDataUpdate();`**, à l'intérieur de
  `refreshTextureCache` (`:625`), pas la méthode qui renvoie le `ModelData` : celle-ci
  commence à `:766`, et son `return ModelData.builder()` occupe `:774-776`. Corrigé.
- `MANQUANT.md` §3 et `transforms.rs` attribuaient le `rescale` à « the same element repeated
  through the huts ». Mesure : les 22 rotations `rescale: true` sont **les 7 fichiers**
  `models/block/crops/rice/stage0..6.json`, toutes `axis: y, angle: 45,
  origin: [8, 7, 8]`. Corrigé aux deux endroits, et `--audit-modeles` **imprime désormais la
  liste des fichiers** pour que l'attribution ne puisse plus être inventée.
  Le littéral du test `an_element_rotation_is_read_from_the_model_json` disait
  `origin: [8, 8, 8]` : inventé, remplacé par `[8, 7, 8]` (verbatim de `stage0.json`).

### 3.3 Une doc qui dit l'inverse du champ qu'elle décrit

- **`Display::apply`** (`transforms.rs`) : la doc annonçait la matrice
  `translation(t/16) · scale(s) · rotateXYZ(r)`, c'est-à-dire un point tourné **puis**
  mis à l'échelle. Le code fait l'inverse (échelle, puis Z, Y, X, puis translation), et
  c'est le code qui a raison : `crates/horizon-assets/src/item_bake.rs:94-111`
  (`item_transform_matrix`, « `ItemTransform.apply` ») construit
  `translate().rotate(quaternion_xyz()).scale()`, donc T·R·S. Les deux ordres ne diffèrent
  que si l'échelle n'est pas uniforme : **test ajouté**
  `the_scale_comes_before_the_rotation_in_a_display_entry` (échelle `[2,1,1]` + `y: 90` →
  `(1,0,0)` devient `(0,0,-2)`, et non `(0,0,-1)`).
- **`Context::ALL`** : « The eight, in the order vanilla reads them » était faux — l'ordre
  du module était `thirdperson_righthand, thirdperson_lefthand, firstperson_righthand,
  firstperson_lefthand, ground, gui, head, fixed`, soit six positions sur huit différentes
  de `ItemDisplayContext`, gauche et droite inversées. Corrigé en **réordonnant** sur l'ordre
  du jeu (`crates/horizon-assets/src/model.rs:207-216`, `DISPLAY_CONTEXTS` ;
  `item_model.rs:183-190`), ce qui est neutre pour le code (`index()` et `slots` sont
  cohérents entre eux) et rend vrai ce que la doc promet à un appelant qui indexe
  `Displays::slots`. Test ajouté
  `the_eight_contexts_are_in_the_order_the_game_declares_them`.
- **`textures::Material::shades`** : « The plain terracotta is colour `None` » alors que le
  champ vaut `""` (et que `Shade::colour` documente `""` deux écrans plus bas). Corrigé.
- **`blockstate.rs`, différence n° 2 avec le lecteur du jeu** : la doc disait qu'un
  `{"OR": "north"}` mal typé devient « a condition that never matches ». Faux : le repli en
  test de propriété a bien lieu (`crates/horizon-assets/src/blockstate.rs:226-243`) mais
  l'étape `bind` **refuse** ensuite la propriété inconnue
  (`crates/horizon-assets/src/blockstate/bind.rs:57-59`). Les deux lecteurs refusent, pas de
  la même façon. Corrigé.

### 3.4 Un argument renommé qui masque la sémantique

- **`textures::Refusal::UnusedShade.colour`** contenait `leaf`, c'est-à-dire **le nom de
  texture complet** (`black_wool`), pas la couleur (`black`) — alors que `Shade.colour`,
  dans le même fichier, contient la couleur. Deux champs du même nom pour deux choses
  différentes, et un `Display` qui affiche `unused_shade: black_wool` (le test l'assume).
  Renommé **`texture`**, aligné sur `NotAMaterial { texture }`, et la doc dit maintenant
  pourquoi (c'est ce que l'appelant doit corriger dans le modèle). Aucun autre module
  n'utilise ce champ (vérifié : `UnusedShade` n'apparaît que dans `textures.rs`).

---

## 4. Citations Java fausses, corrigées une par une

| Fichier du module | Citation | Ce que la ligne dit vraiment | Nouvelle citation |
| --- | --- | --- | --- |
| `variants.rs` `RACK5` | `RackType.java:11-15` | les constantes sont **12-16** (`:11` est `{`) | `:12-16`, + la précision que l'état stocke la 1re colonne, pas `unlocalizedName` |
| `MANQUANT.md` §1 | `RackType.java:11-15` | idem | `:12-16` |
| `variants.rs` `BARREL8` | `BarrelType.java:11-18` | les 8 constantes sont **9-16** (`:11` = `FORTY`) | `:9-16` |
| `variants.rs` `DIR6` | `BlockDecorationController.java:71` | `:71` = `public static BooleanProperty MIRROR = …` | `:51` (la classe étend `AbstractBlockMinecoloniesDirectional`, `api/blocks/AbstractBlockMinecoloniesDirectional.java:10`, un `DirectionalBlock`) |
| `transforms.rs` en-tête | `hooks/standalone_models.rs:2307` | le fichier fait **52 lignes** ; la phrase « centered negative XYZ quarter-turns » est dans `hooks/notes.rs:2307` | `hooks/notes.rs:2307` |
| `MANQUANT.md` §1 | `TileEntityRack.java:756` | `:756` = `this.requestModelDataUpdate();` | `:766` (méthode), `:774-776` (le `return`), `:625` (`refreshTextureCache`) |
| `MANQUANT.md` §7 | « le bloc `blockScarecrow` est enregistré … **sans** `blockstates/scarecrow.json` » | vrai mais incomplet : le bloc s'enregistre sous `blockhutfield` et **a** un blockstate, qui ne nomme que 4 de ses 16 états | voir §2 |

Vérifiées **exactes**, sans correction (à ne pas re-toucher) :

- `AbstractColonyBlock.java:279-282` (corps `builder.add(FACING)`), `:65` (`FACING`),
- `BlockBarrel.java:63`, `BlockMinecoloniesGrave.java:193`, `BlockMinecoloniesNamedGrave.java:77`,
  `BlockMinecoloniesRack.java:250` et `:50` (`implements IMateriallyTexturedBlock`),
- `BlockConstructionTape.java:248-251`, `BlockDecorationController.java:204-206` (et `:51`),
- `BlockPlantationField.java:227-229`, `BlockColonySign.java:141`,
  `MinecoloniesFarmland.java:220-222` et `:54`, `MinecoloniesCropBlock.java:194-198` et `:71`,
  `BlockColonyFlagBanner.java:80`, `BlockColonyFlagWallBanner.java:103`,
  `BlockWaypoint.java:12`, `BlockCompostedDirt.java:26` (aucune propriété),
  `AbstractBlockGate.java:40` (hérite de `DoorBlock` : 5 propriétés, 64 états),
  `GraveType.java:11-12`, `AbstractBlockMinecoloniesDefault.java:44` et `:16`
  (`FACING = HorizontalDirectionalBlock.FACING`),
  `ModBlocksInitializer.java:66` (scarecrow) et `:151` (largequarry, enregistrement commenté),
- `core/event/ClientRegistryHandler.java:356-366` pour les couches de rendu : la liste de
  `MANQUANT.md` §4 est exacte (barrel, rack, decoration placeholder, dirt compostée,
  waypoint, farmland inondée, scarecrow, tous les crops, et `cutout() | solid()` sur toutes
  les huttes),
- `models/item/spear.json` (`forge:separate_transforms` + `base`/`perspectives`),
  `spear_in_hand.json` (`builtin/entity`, `"particle": "#spear"`), `supplychestdeployer.json`
  (`builtin/generated`) : `MANQUANT.md` §5 dit vrai,
- les compteurs de `MANQUANT.md` §7 « 95 fichiers, 9 168 lignes », « 82 `CitizenModel` »,
  « le mercenaire, l'épouvantail, la lance, les 9 raiders, `package-info.java` » : exacts
  (82 fichiers `extends CitizenModel`, dont `FemaleNobleModle.java` et sa faute de frappe),
- `textures.rs` : 457 valeurs vanilla / 126 noms distincts / 242 valeurs du mod / 2 références
  `#nom` / 35 sprites répartis 8+10+4+4+5+4 sur les six matériaux : **tous exacts**, et la
  liste de `shade()` est exhaustive (recomptée sur les 386 modèles),
- `transforms.rs` : 2 105 éléments, 1 540 rotations, 109/-45°, 168/-22,5°, 203/22,5°,
  132/45°, « aucun `z` dans un blockstate », « 14 modèles d'objet écrivent
  `thirdperson`/`firstperson` » : exacts.
- Le rack : `blockrackair` tourne bien `east` à 180° et `west` à 0° quand les quatre autres
  tournent `east` à 0° et `west` à 180° ; `blockhutbuilder` nord 0°, `baker` 270°,
  `citizen` 90°, et les cinq blocs « taverne » 180° : exacts.

---

## 5. Tests : ajoutés, complétés, renommés (aucun supprimé, aucun désactivé)

Total : **81 → 87** tests dans les cinq fichiers (`mod.rs` porte le compte).

| Test | Règle couverte | Ligne(s) Java / source |
| --- | --- | --- |
| `variants::the_scarecrow_declares_sixteen_states_and_names_them_all` | `blockhutfield` a 3 propriétés, 16 états, 4 sélecteurs qui les couvrent tous, et `half`/`lantern` en jokers | `BlockScarecrow.java:256`, `:54`, `:56` ; `AbstractBlockMinecoloniesDefault.java:16`, `:44` |
| `variants::no_state_of_any_block_is_left_without_a_model` (test **existant**, complété : le scarecrow y entre avec ses 16 états) | les 88 fichiers de blocs nomment tous leurs états ; les 7 modèles d'objet ont 1 état et `uncovered` 1 | idem |
| `variants::a_row_is_reached_by_its_registry_path` (test **existant**, attente corrigée contre le Java, pas réécrite pour passer) | `source` de `blockhutfield` = la définition d'état | `BlockScarecrow.java:256` (état) vs `AbstractBlockMinecoloniesDefault.java:44` (nom) |
| `variants::the_air_rack_is_the_one_that_turns_backwards` | `blockrackair` est le seul modèle du rack à tourner à l'envers | `blockstates/blockminecoloniesrack.json`, 4 clés verbatim |
| `variants::eleven_files_leave_a_property_out_of_their_keys` | 11 fichiers ignorent une propriété dans leurs clés | conséquence du §2 |
| `blockstate::an_and_condition_requires_every_branch_and_a_nested_or_only_one` | `AND` (jamais testé), et `OR` imbriqué dans `AND` | `Condition::decode`, `crates/horizon-assets/src/blockstate.rs:226-243` |
| `blockstate::a_file_with_both_halves_answers_from_the_variants_half` | règle doc-commentée et non testée : `variants` gagne sur `multipart` | `crates/horizon-assets/src/blockstate/bind.rs:119-135` |
| `transforms::the_scale_comes_before_the_rotation_in_a_display_entry` | l'ordre T·R·S de `ItemTransform.apply` | `item_bake.rs:94-111` |
| `transforms::the_eight_contexts_are_in_the_order_the_game_declares_them` | l'ordre de `Displays::slots` est celui du jeu | `model.rs:207-216`, `item_model.rs:183-190` |

Deux tests existants ont été **renommés** pour que leur nom cesse d'affirmer un compteur
qu'ils ne vérifient pas (`an_angle_of_zero_is_the_noop_nine_hundred_and_twelve_elements_are`,
`ten_files_leave_a_property_out_of_their_keys`) ; `no_state_of_any_block_is_left_without_a_model`
garde son nom (la règle est vraie) et gagne des assertions. Aucune assertion n'a été retirée.

---

## 6. Ce que je n'ai pas pu vérifier

1. **La compilation et les tests.** Aucune compilation n'a été lancée (consigne : deux
   compilations simultanées ont déjà gelé l'hôte). La commande à passer :

   ```sh
   ssh deb '/home/zaccou/bin/port-check client_model'
   # ou, à la main :
   ssh deb 'cd ~/opencode-server/workspace/port-minecolonies \
     && PATH=$HOME/.cargo/bin:$PATH cargo test -j 2 client_model'
   ```

   Points de vigilance pour la première compilation : `Context::ALL` réordonné (aucun
   index n'est codé en dur hors de `index()`), `Refusal::UnusedShade { texture }` renommé
   (aucun autre module ne le construit — vérifié), et le test `variants::the_air_rack_is_the_one_that_turns_backwards`, qui
   importe `crate::client_model::blockstate::Definition` dans `variants.rs`.

2. **L'effet visuel du scarecrow.** `blockhutfield.json` couvre ses 16 états, mais son
   modèle est `models/block/blockhutfield.json`, dont le `parent` est `item/generated` et la
   seule texture `layer0: minecolonies:item/scarecrow` : un modèle de **sprite d'objet** pour
   un bloc de deux blocs de haut, sans `half` ni `lantern` dans la géométrie. Ce que le jeu
   en dessine (un quad plat ? une croix ?) n'est pas vérifiable sans le jeu, et ce module ne
   dessine pas — je constate seulement que le modèle ne peut pas distinguer le haut du bas.

3. **`Refusal::EmptyVariants`** : la doc dit « vanilla refuses an empty map ». `{"variants":{}}`
   ne nomme aucun état, donc le chargeur échoue forcément, mais je n'ai pas la ligne du
   chargeur vanilla qui le dit explicitement (le lecteur de `horizon-assets` refuse, lui,
   `"empty weighted variants"` sur une **liste** vide, pas sur la carte vide — deux choses
   différentes).

4. **`BlockElementRotation` / `rescale`** : la formule du facteur est dans le *baker* du jeu,
   hors de ce dépôt. `MANQUANT.md` §3 le dit déjà ; l'audit confirme que le drapeau est lu et
   que rien ne prétend l'appliquer.

5. **Une citation devenue caduque hors de mon périmètre** : `src/blocks/decoration.rs:74`
   renvoie à `client_model/variants.rs:85-91` pour `RACK5`, qui est maintenant en
   `100-107` (`pub const RACK5` à `:102`) (l'en-tête du module a grandi de l'explication du scarecrow). Je n'écris pas
   hors de `src/client_model/` : à réaligner par le propriétaire de `blocks/decoration.rs`
   (`blocks/RAPPORT_AUDIT.md`). Note utile : ce module cite déjà `RackType.java:12-16`, la
   bonne plage — ma correction l'aligne sur lui.

6. **`generer_table.py` sans `rustfmt`** : mesuré. Le script formate `table.rs` avec
   `rustfmt` s'il le trouve ; sans lui, la sortie est sémantiquement identique (vérifié :
   aucune valeur ne change) mais la mise en page éclate en lignes longues. Dans ce
   conteneur `rustfmt` est absent : **ne pas régénérer `table.rs` ici**, ou le faire sur
   l'hôte où la toolchain Rust est installée. La correction de `table.rs` de cet audit a donc
   été faite à la main sur la ligne concernée, avec `generer_table.py` mis à jour en
   parallèle pour que la régénération redonne le même résultat.
