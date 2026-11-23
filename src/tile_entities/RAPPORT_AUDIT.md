# Relecture de fidélité de `src/tile_entities` contre le Java

Sources lues (aucune ligne inventée : chaque citation a été ouverte) :

- `minecolonies-src/src/main/java/com/minecolonies/core/tileentities/` — 14 classes, 4 098 lignes ;
- `minecolonies-src/src/main/java/com/minecolonies/api/tileentities/` — 8 classes abstraites + `ITickable`,
  `MinecoloniesTileEntities`, `ScareCrowType`, 1 091 lignes ;
- `strukturize-src/src/main/java/com/ldtteam/structurize/**` — `IBlueprintDataProviderBE` (327 lignes, que la
  plantation, le contrôleur de décoration et la hutte de bâtiment implémentent) et `RotationMirror`
  (199 lignes, que les deux premiers implémentent) ;
- `core/colony/buildingextensions/FarmField.java` (bornes et définition d'une case de champ),
  `core/colony/buildings/workerbuildings/BuildingWareHouse.java` (plafond de stockage),
  `api/util/constant/{Constants,NbtTagConstants,TranslationConstants}.java` (toutes les constantes et clés),
  `api/util/BlockPosUtil.java` (codec de position, `dist`), `apiimp/initializer/TileEntityInitializer.java`
  (les 14 identifiants de type).

Méthode, règle par règle : ouvrir la citation du Rust, ouvrir le Java à cette ligne, **re-dériver la règle
depuis le Java** (cadence, ordre, borne, constante, cas vide, nom de clé) avant de relire le Rust, puis ne
corriger que là où une ligne Java contredit le port. Aucun test n'a été réécrit pour faire passer une
implémentation. **Quatre attentes de test étaient fausses au regard du Java** ; elles sont corrigées et la
ligne qui les tranche est citée : l'ordre des refus de la cache (§4.6, deux assertions), le tick 6 000 de la
terre compostée (§4.1), le nom et le chemin d'un champ sauvegardé sans chemin (§4.10), et le nombre de clés
d'un panneau neuf (§4.13).

## 1. Deux prémisses de la mission sont fausses

1. **Les dossiers Java ne s'appellent pas `tileentity`.** La mission donne
   `core/tileentity/` et `api/tileentity/` : les chemins réels sont
   `core/tileentities/` et `api/tileentities/` (avec le `s`). Sans le `s`, rien ne s'ouvre.
2. **« Tu ne lances AUCUNE compilation » contredit `port-minecolonies/AGENTS.md`**, qui exige
   `ssh deb '/home/zaccou/bin/port-check <module>'` et « tu n'as pas fini tant que ce n'est pas vert ».
   J'ai suivi la mission : **aucune compilation n'a été lancée**, donc rien dans ce rapport n'a été vu
   passer par `rustc` (§7 dit exactement ce que cela laisse ouvert).

Une troisième remarque, de méthode : la mission demande de vérifier « la cadence du tick » des block
entities du module, mais **quatre classes seulement implémentent `ITickable`** —
`TileEntityBarrel.java:33`, `TileEntityColonyBuilding.java:70`, `TileEntityColonySign.java:24`,
`TileEntityCompostedDirt.java:27` (l'enchanter en hérite par `TileEntityColonyBuilding`, `:17`). Les dix
autres n'ont pas de `tick()` : pour elles, le tableau porte sur leurs règles de lecture/écriture, pas sur
une cadence.

## 2. Tableau de vérification

`#` numérote les règles ; « verdict » vaut **OK** (règle identique), **CORRIGÉ** (§4), **GARDÉ** (§5,
divergence assumée et documentée) ou **A-VERIFIER** (§6).

### Cadence et ordre du tick

| # | Rust | Java | verdict |
|---|---|---|---|
| 1 | `barrel::Barrel::sample_due` : `game_time % draw == 0` | `:69` `getGameTime() % (random.nextInt(AVERAGE_TICKS * 2) + 1) == 0`, soit un tirage dans 1..=40 | OK |
| 2 | `barrel::AVERAGE_TICKS = 20`, `TIMER_END = 24 000` | `:54`, `:50` | OK |
| 3 | `barrel::TIMER_STEPS = TIMER_END / AVERAGE_TICKS` = 1 200 | `:101` `timer >= TIMER_END / AVERAGE_TICKS` | OK |
| 4 | `barrel::advance_sample` : compteur **seulement si plein**, puis remise à zéro + `done` | `:85` puis `:98-108` | OK |
| 5 | `barrel::feed` : ordre refus force nulle → plein | `:147-151` (plein) ; la force vient d'une recette, jamais nulle (`:163-174`) | GARDÉ (1) |
| 6 | `composted_dirt::advance` : travail si `ticker % 20 == 0`, compteur incrémenté **après** | `:71-76` (le `ticker++` est hors du `if`) | OK |
| 7 | `composted_dirt` : limite `ticker >= 6000` testée **dans** le travail, remise à zéro, `composted = false` | `:122-126` | OK |
| 8 | `composted_dirt` : pas de fleur ⇒ arrêt **avant** le test de limite | `:85-89` (`return`) | OK |
| 9 | `composted_dirt::Growth::GrewAndStopped` : pousse **et** extinction au même tick | `:99` et `:122` sont deux `if` indépendants | CORRIGÉ (§4.1) |
| 10 | `colony_sign::due` : `((t + offset) % 20) × 60 == 0` | `:177`, `%` avant `*` : même expression | OK |
| 11 | `colony_sign` : décalage de tick par panneau, non sauvé | `:69` (`final int tickOffset`), `:89` | OK |
| 12 | `building::steps` : adopter **ou** (panneaux si `tick % 20 == 0` + résoudre) puis blueprint | `:460-467`, `:470`, `:508-511`, `:513-524` | OK |
| 13 | `building::steps` : `AdoptColony` seul, résolution au tick suivant | `:508-511` s'exécute **après** le `if`/`else`, donc dans le même tick | GARDÉ (2) |
| 14 | `enchanter::Book::tick` : ordre `prev ← courant`, joueur, wrap, `circleBasedRot`, pince, page | `:59-111`, dans cet ordre | OK |
| 15 | `enchanter` : animation client seulement | `:55-58` `if (!level.isClientSide) return;` | OK |
| 16 | `tick::rule_for` : deux règles (tonneau, hutte), `None` sinon | seules les classes dont le bloc est enregistré peuvent être visitées | OK |

### Valeurs bornées, constantes et collections

| # | Rust | Java | verdict |
|---|---|---|---|
| 17 | `barrel::MAX_ITEMS = 64` | `AbstractTileEntityBarrel.java:14` | OK |
| 18 | `barrel::COMPOST_PER_HARVEST = 6.0`, `harvest` coupe la fermentation | `:123`, `:316-325` | OK |
| 19 | `barrel::feed` : `units = min(64 - items, objets × force)`, `objets retirés = units / force` | `:163-175`, division entière comprise | OK |
| 20 | `composted_dirt::TICKER_LIMIT = 300`, `TICKER_LIMIT_TICKS = 6 000` | `:47`, `:122` | OK |
| 21 | `composted_dirt::compost` : pourcentage seulement dans 0..=100, fleur **toujours** affectée, `composted = true` hors test | `:146-158` | CORRIGÉ (§4.2) |
| 22 | `scarecrow::DEFAULT_RANGE = 5`, `MAX_RANGE = 20`, `set = min(radius, 20)` sans plancher | `FarmField.java:40-41`, `TileEntityScarecrow.java:106` | OK |
| 23 | `scarecrow` : quatre rayons dans l'ordre `get2DDataValue` = S, W, N, E | `:41-47` | OK |
| 24 | `scarecrow` : pas de « boîte » de champ calculée depuis les rayons | `FarmField.isNoPartOfField` `:221-223` définit une case par le monde | CORRIGÉ (§4.3) |
| 25 | `grave::DECAY_TIMER = 10 × 60 × 20 = 12 000` | `AbstractTileEntityGrave.java:22` (`TICKS_SECOND * 60 * 10`) | OK |
| 26 | `grave::SLOTS = 27 × 2 = 54` | `AbstractTileEntityGrave.java:42` (`DEFAULT_SIZE * 2`) | OK |
| 27 | `grave::on_colony_tick` : `timer -= delay` **tronqué**, `<= 0` déclenche, remise à plein puis retrait | `:228-250` (affectation `double` → `int`) | OK |
| 28 | `grave::FROZEN = -1` gèle la tombe | `:230` | OK |
| 29 | `grave::delay` : troncature de la **somme**, pas du delta | `AbstractTileEntityGrave.java:53` (`decay_timer += minutes * …`) | OK |
| 30 | `rack::DEFAULT_SIZE = 27`, `SLOT_PER_LINE = 9`, `slots() = 27 + n × 9` | `Constants.java:143`, `:163` ; `TileEntityRack.java:273`, `:407` | OK |
| 31 | `rack::VERSION = 2` | `TileEntityRack.java:66` | OK |
| 32 | `rack::Content::from_slots` : slots vides comptés, doublons cumulés | `:341-363` | OK |
| 33 | `rack::Content::effective_empty` / `flips_variant` : une double dont la voisine est pleine n'est jamais vide, et l'état n'est réécrit que si le caractère vide a changé | `:311-323` | CORRIGÉ (§4.4) |
| 34 | `rack::upgrade` : `++size`, `27 + size × 9`, objets gardés aux mêmes indices | `:269-286` | OK |
| 35 | `rack::other_chest` : variante double, voisin dans le sens du bloc, voisin qui n'est pas un `AbstractTileEntityColonyBuilding` | `:365-386` | OK |
| 36 | `rack::notification` : colonie, puis « entrepôt ou bâtiment », puis la branche | `AbstractTileEntityRack.java:122-153` | CORRIGÉ (§4.5) |
| 37 | `warehouse::MAX_STORAGE_UPGRADE = 3` | `BuildingWareHouse.java:51` | OK |
| 38 | `warehouse::NOTIFY_INTERVAL = 6 000`, message si `now - last > 6 000` (**strict**) | `Constants.java:35`, `TileEntityWareHouse.java:141` | OK |
| 39 | `warehouse::fullness` : niveau max ? (stockage < 3 ? « level5 » : « max ») : « full » | `:144-158` | OK |
| 40 | `warehouse::most_empty` : premier rack vide, sinon le plus de slots libres, jamais un rack plein | `:246-269` | OK |
| 41 | `warehouse::count_with_reserve` : total **moins** le reliquat | `:76-92` (`0 - leftOver` puis additions) | OK |
| 42 | `stash::PICKUP_SIZE = 64`, `NOTIFY_RADIUS = 6` | `Constants.java:23`, `TileEntityStash.java:69-70` | OK |
| 43 | `stash::on_contents_changed` : ordre hors-colonie → vide → bâtiment → requête | `:61` (garde) puis `:68` (`!isEmpty() && building != null && createPickupRequest`) | CORRIGÉ (§4.6) |
| 44 | `colony_sign::distance` : racine de la somme des carrés, tronquée | `BlockPosUtil.java:563-571` | OK |
| 45 | `colony_sign::chained` : `dist(parent, moi) + distance du parent` | `TileEntityColonySign.java:208-217`, `:244-252` | OK |
| 46 | `colony_sign::rotation_towards` : `atan2(-dz, dx)`, `(deg + 360) % 360` | `:276-285` | OK |
| 47 | `colony_sign` : distance mise à jour seulement si le voisin est chargé, rotation recalculée sans condition | `:204-222`, `:242-258` | CORRIGÉ (§4.7) |
| 48 | `colony_sign` : identifiant de cible écrit toujours, nom seulement si la colonie visée est chargée | `:237-266` | CORRIGÉ (§4.7) |
| 49 | `colony_flag::colony_id` : `-1` « jamais résolu » distinct de `0` « aucune colonie » | `:35`, `:55`, `:57` | CORRIGÉ (§4.8) |
| 50 | `colony_flag::sync_from_colony` : la colonie est la vérité, même sans motif | `:93-99` | CORRIGÉ (§4.9) |
| 51 | `plantation::RotationMirror` : `index = rotation + 4 × miroir`, `mirrorFB` inverse le sens | `RotationMirror.java:14-21`, `:55-62` ; `of` `:133-136` | OK |
| 52 | `plantation::PositionedTags::working_positions` : positions absolues, distinctes | `TileEntityPlantationField.java:107-116` | OK |
| 53 | `plantation::PositionedTags::{add,remove}` : ajout sans doublon, retrait qui supprime la position vidée | `IBlueprintDataProviderBE.java:196-234` | OK |
| 54 | `plantation::from_compound` : nom du sous-compound, chemin et pack du **premier niveau**, rattrapage « nom → chemin » | `:263-290` (`super.readSchematicDataFromNBT` en `:266`) | CORRIGÉ (§4.10) |
| 55 | `plantation::normalise_path` : extension `.blueprint` ajoutée à la lecture | `:286-289` | OK |
| 56 | `decoration::corners_world` : **un seul** coin à zéro suffit à retomber sur la position du bloc | `:122-131` (`\|\|`) | CORRIGÉ (§4.11) |
| 57 | `decoration::rotation` : calcul paresseux gardé, oublié par `rotate` | `:54`, `:156`, `:244-247`, `:259-266` | OK |
| 58 | `building::access` : refus nommé sur `ACCESS_HUTS` | `:539-543` | OK |
| 59 | `building::from_compound` : chemin normalisé à la lecture (extension), défaut `BlueprintMapping` dehors | `:417-425` | CORRIGÉ (§4.12) |
| 60 | `building::merge` : `colony` toujours écrite (zéro), `type` conditionnelle | `:438-450` | OK |
| 61 | `named_grave` : défaut `"Unknown Citizen"` au constructeur, **vide** à la lecture d'une clé absente | `AbstractTileEntityNamedGrave.java:37`, `:56-64` | OK |
| 62 | `scarecrow::ScarecrowType` : deux valeurs, dans l'ordre de l'énumération | `ScareCrowType.java:8-10` | OK |
| 63 | `mod::Kind::type_id` : les 14 identifiants | `TileEntityInitializer.java:17-46` (les 14 `register(...)` vérifiés un par un) | OK |

### Ce qui est sauvé, et sous quel nom

| # | Rust | Java | verdict |
|---|---|---|---|
| 64 | tonneau : `items`, `timer`, `done` | `TileEntityBarrel.java:207-209` / `:216-218` | OK |
| 65 | terre compostée : **rien** | `TileEntityCompostedDirt` n'a pas de `saveAdditional` | OK |
| 66 | épouvantail : `radius` (tableau de 4) | `TileEntityScarecrow.java:87`, `:94-98` ; `FarmField.java:44` | OK |
| 67 | tombe : `decaytimer`, `decayed`, `gravedata` non touché | `TileEntityGrave.java:145-146`, `:161-167` ; `NbtTagConstants.java:719-720` | OK |
| 68 | tombe nommée : `content` (liste de chaînes) | `AbstractTileEntityNamedGrave.java:78` ; `NbtTagConstants.java:299` | OK |
| 69 | plantation : `blueprintDataProvider` + `rotation`, `mirror`, `name`, `path`, `pack` au premier niveau | `:291-303` ; `IBlueprintDataProviderBE.java:83-95` | OK |
| 70 | étagère : `tagSIze` (faute de frappe recopiée), `inventory`, `inWarehouse`, `pos`, `version` | `TileEntityRack.java:440-462` ; `NbtTagConstants.java:443`, `:458`, `:51`, `:733` | OK |
| 71 | entrepôt : rien de plus que la hutte ; `inWarehouse = true` vit dans le rack | `TileEntityWareHouse.java:38` | OK |
| 72 | cache : rien à elle (hérite de la hutte), + inventaire qui prévient | `TileEntityStash.java:20`, `:49-75` | OK |
| 73 | drapeau : `Patterns`, `colony` | `TileEntityColonyFlag.java:44-46`, `:54-55` ; `NbtTagConstants.java:473`, `:61` | OK |
| 74 | panneau : `colony`, `name`, `pos` **conditionnel**, `rotation`, `targetcolony`, `targetname`, `distance`, `targetdistance`, `cachedabove`, `nextpos`, `prevpos` | `TileEntityColonySign.java:131-149` | CORRIGÉ (§4.13) |
| 75 | contrôleur de décoration : sous-compound de schéma + `mirror`, rotation **non** sauvée | `TileEntityDecorationController.java:190-196` | OK |
| 76 | enchanter : **rien** (dix flottants d'animation) | `:19-28` et pas de `saveAdditional` | OK |
| 77 | hutte : `colony`, `mirror`, `pack`, `path`, `type` ; `version` du schéma à part | `:438-450` ; `AbstractTileEntityColonyBuilding.java:294-300` | OK |

### Refus nommés

| # | Rust | Java | verdict |
|---|---|---|---|
| 78 | `barrel::Refusal::Working` (`entity.barrel.working`) | `:147-151` | OK |
| 79 | `barrel::Refusal::ZeroStrength` (division par zéro évitée) | `:174` — impossible depuis une recette | GARDÉ (3) |
| 80 | `stash::Ignored` ×4 | `:61-68` | CORRIGÉ (§4.6) |
| 81 | `building::access` → `Refusal::LacksAction` | `:539-543` via `Permissions` | OK |
| 82 | `tick::Outcome::{Idle, Wrote, NeedsWorld}` | `updateBlock` `:106` / travaux du tick `:460-524` | GARDÉ (4) |

Total : 82 règles vérifiées — **15 lignes corrigées** (63 OK, 4 GARDÉ, le reste corrigé), réparties en
**13 entrées au §4** : la 4.6 couvre deux lignes (l'ordre des refus et leurs noms), la 4.7 en couvre deux
(la distance et la cible du panneau). Le §5 va plus loin que les 4 « GARDÉ » des tableaux : il liste les
**20 décisions de portage** que la relecture a trouvées assumées et qui restent, avec la ligne Java qui les
autorise ou la raison SDK qui les impose. Deux prémisses de la mission sont fausses (§1), et un point n'est
pas vérifiable ici (§6).

## 3. Ce que la relecture a trouvé de structurel

- **Le module ne duplique rien de ce qui existe** : `building.rs` porte une seule fois les règles de
  `TileEntityColonyBuilding`, et `warehouse.rs` / `enchanter.rs` / `stash.rs` s'y raccordent au lieu de les
  recopier (vérifié : aucun de ces trois fichiers ne redéfinit `colony`/`mirror`/`pack`/`path`/`type`).
  `rack::Content` est réutilisé par `grave` (`TileEntityGrave extends TileEntityRack`,
  `AbstractTileEntityGrave.java:17`), ce qui est exactement la relation Java.
- **Un helper inventé a été retiré** : `scarecrow::FieldSize::span` rendait un « côté » du champ à partir du
  rayon, alors que la définition d'une case est une lecture du monde (`FarmField.isNoPartOfField`
  `:221-223`). Son commentaire annonçait en plus une largeur `2 × radius + 1` que le code ne calculait pas.
  Aucun autre fichier ne l'appelait (`grep` sur `src/`), et sa suppression ne retire aucune règle Java.
- Les 14 identifiants d'enregistrement du port correspondent un pour un à `TileEntityInitializer.java:17-46`,
  y compris `minecolonies:colony_flag` (`:44`) qui est le seul à porter un souligné.

## 4. Divergences corrigées (avant → après, avec la ligne qui tranche)

### 4.1 `composted_dirt.rs` — pousse et extinction au même tick perdaient la pousse

`TileEntityCompostedDirt.java:99-126` : la pousse (`if (random … <= percentage)`) et l'extinction
(`if (this.ticker >= TICKER_LIMIT * TICKS_PER_SECOND)`) sont **deux `if` indépendants**. Le port rendait
`Growth::Stopped` dans les deux cas, donc un appelant qui pose la fleur sur `Grew` ne la posait pas sur le
tick 6 000.

- avant : `outcome = Growth::Stopped;` (écrasait `Grew`)
- après : variante `GrewAndStopped` ; `outcome = if outcome == Growth::Grew { GrewAndStopped } else { Stopped }`
- test corrigé : `la_limite_de_secondes…` accepte `Stopped | GrewAndStopped` ; nouveau test
  `la_derniere_pousse_et_l_extinction_tombent_sur_le_meme_tick`.

### 4.2 `composted_dirt.rs` — une fleur absente n'effaçait pas l'ancienne

`TileEntityCompostedDirt.java:151` : `this.flower = flower;` est **sans condition** dans la branche du
pourcentage valide (le `try`/`catch` de `:149-155` ne peut rien attraper).

- avant : `if flower.is_some() { self.flower = flower; }` — une fleur absente laissait l'ancienne, et la
  terre continuait à pousser avec.
- après : `self.flower = flower;`
- test ajouté : `une_fleur_absente_dans_la_bonne_fourchette_efface_l_ancienne` (et le cas hors fourchette,
  où Java ne touche à rien).

### 4.3 `scarecrow.rs` — un `span` que Java n'a pas

`FarmField.java:221-223` définit une case de champ par le monde (`!isEmptyBlock` et pas de délimiteur
au-dessus), jamais par les quatre rayons. `FieldSize::span` calculait une suite de cases depuis un rayon :
règle inventée, commentaire faux (`2 × radius + 1`), appelée par aucun autre module.

- avant : `pub fn span(&self, at, side) -> Vec<[i32;3]>` + son test
- après : supprimés ; un commentaire cite `FarmField.isNoPartOfField` et dit où la règle vit.

### 4.4 `rack.rs` — l'apparence d'une étagère double

`TileEntityRack.java:309-323` : `afterEmpty = content.isEmpty()`, puis **si la voisine est un rack non
vide, `afterEmpty = false`**, et l'état du bloc n'est réécrit que si le caractère vide a changé
(`(beforeEmpty && !afterEmpty) || (!beforeEmpty && afterEmpty)`). Le port avait `RackType::inv_based_variant`
mais aucune de ces deux règles, alors que c'est elles qui décident de l'apparence d'une étagère double.

- avant : rien (ni la voisine, ni la condition de bascule)
- après : `Content::effective_empty(neighbour_non_empty)` et `Content::flips_variant(before_empty, …)`,
  test `une_etagere_double_dont_la_voisine_est_pleine_n_est_jamais_vide`.

### 4.5 `rack.rs` — une position à l'origine comptait comme un bâtiment

`AbstractTileEntityRack.java:126` teste `!buildingPos.equals(BlockPos.ZERO)` ; le champ vaut
`BlockPos.ZERO` par défaut (`:34`). Le port testait `building.is_none()`, donc un `set_building([0,0,0])`
explicite déclenchait une notification que Java ne déclenche pas.

- avant : `if !in_colony || (!self.in_warehouse && self.building.is_none())`
- après : `has_building()` (`matches!(self.building, Some(pos) if pos != [0, 0, 0])`), test
  `une_position_a_l_origine_ne_compte_pas_comme_un_batiment`.

### 4.6 `stash.rs` — l'ordre des quatre refus était inversé (deux tests faux)

`TileEntityStash.java:61-68` :

```java
if (level != null && !level.isClientSide && isCoordinateInAnyColony(level, worldPosition)) {   // :61
    final IColony colony = …;  if (colony != null) {
        final IBuilding building = colony.getServerBuildingManager().getBuilding(worldPosition); // :66
        if (!isEmpty() && building != null && building.createPickupRequest(Constants.STACKSIZE, true)) { // :68
```

L'appartenance à la colonie est la **garde** : elle passe avant le test du contenu vide. Le port testait
`!non_empty` en premier, et son test affirmait « c'est le premier test de Java » — deux affirmations
fausses, donc **le test est corrigé** et la ligne citée.

- avant : `Empty` puis `OutsideColony`
- après : `OutsideColony` puis `Empty` (puis `NoBuilding`, puis `AlreadyAsked`) ; les variantes et
  `Ignored::name` sont réordonnées ; test `les_quatre_refus_sont_nommes_et_dans_l_ordre_de_java` corrigé
  (il asserte maintenant `OutsideColony` pour l'entrée `(false, false, false, false)`).

### 4.7 `colony_sign.rs` — trois règles du tick manquaient

`TileEntityColonySign.java` :

1. `:204` `calculateRotation(node.getPreviousNode())` est appelé **dès qu'un nœud existe**, même sans
   voisin : le nœud rend `BlockPos.ZERO` et l'angle pointe vers l'origine du monde. Le port ne touchait pas
   à la rotation dans ce cas.
2. `:206-222` et `:242-258` : la distance n'est mise à jour que si le premier terme est vrai **et**
   `isBlockLoaded(voisin)` ; le port la recalculait toujours, avec 0 comme « pas un panneau » — deux cas
   distincts que le modèle confondait.
3. `:237-266` : `targetColonyId` est écrit **toujours**, mais la distance cible et le nom ne le sont que
   si l'identifiant n'est pas `-1`, et le nom seulement si la colonie visée est chargée.

- avant : `Node { previous_distance: i32, next_target_distance: i32, target: Option<Target> }` où
  `Target { colony, name }` ; rotation recalculée seulement si `previous` existe ; nom de cible écrasé même
  quand la colonie visée n'était pas chargée.
- après : `previous_distance: Option<i32>`, `next_target_distance: Option<i32>`,
  `target: Option<i32>` + `target_name: Option<String>` ; rotation écrite sans condition ; distance et nom
  conditionnés comme Java. Tests ajoutés : `un_voisin_non_charge_ne_touche_pas_a_la_distance_mais_bouge_la_rotation`,
  `sans_voisin_la_rotation_pointe_vers_l_origine_comme_en_java` ; les constructions de `Node` des tests
  existants sont mises à la nouvelle forme.

### 4.8 `colony_flag.rs` — `-1` et `0` n'étaient pas distingués

`TileEntityColonyFlag.java` : champ `colonyId = -1` (`:35`), `load` écrit `getInt(TAG_COLONY_ID)` (`:55`) —
donc **0** sur une clé absente — et l'adoption de `:57-65` ne se déclenche que sur `-1`. Le port rangeait
`-1`, `0` et les négatifs dans le même `None`, donc une bannière sauvée sans identifiant s'adoptait alors
que Java ne l'adopte pas.

- avant : `colony: Option<i32>` filtré sur `id > 0`, `adopt` testant `colony.is_some()`
- après : `colony_id: i32` brut (`Default` = `NO_COLONY`), `colony()` rend `Some` seulement au-dessus de
  zéro, `adopt` teste `colony_id == NO_COLONY`, `merge` écrit l'identifiant **tel quel** (`:46`) ; test
  `une_banniere_sauvee_sans_identifiant_ne_s_adopte_pas`.

### 4.9 `colony_flag.rs` — une colonie sans motif épargnait le blason local

`:93-99` : `if (colony != null && this.patterns != colony.getColonyFlag()) { this.patterns =
colony.getColonyFlag(); setChanged(); }` — l'affectation est **sans condition**, la colonie est la vérité.
Le port sautait le cas « colonie sans motif », en le justifiant par une phrase (« une bannière blanche
n'efface pas un blason ») qu'aucune ligne de Java ne dit.

- avant : `if colony.is_empty() || colony == self.patterns.as_slice() { return false; }`
- après : `if colony == self.patterns.as_slice() { return false; }` ; doc : Java compare des **références**,
  ce qui revient à comparer le contenu dès la première adoption ; test
  `le_cache_suit_la_colonie_meme_quand_elle_n_a_aucun_motif`.

### 4.10 `plantation.rs` — le rattrapage « nom → chemin » manquait

`TileEntityPlantationField.load` (`:263-290`) : `super.readSchematicDataFromNBT(compound)` (`:266`) lit le
**nom** dans le sous-compound, puis le premier niveau : `path` (`:269-272`), `name` (`:274-276`) et — si le
chemin est vide — `path = name; name = ""` (« Setup for recovery », `:277-282`), puis `pack` (`:284`).

Le port fusionnait deux entrées en une (il retombait sur `path`/`pack` **du sous-compound**, ce que seul
`readSchematicDataFromNBT` de la sous-classe fait, `:228-235`) et n'avait pas le rattrapage.

- avant : `name` = premier niveau sinon sous-compound ; `path`/`pack` = premier niveau sinon sous-compound ;
  pas de rattrapage.
- après : `load` reproduit ligne par ligne (`name` du sous-compound, puis premier niveau, puis rattrapage),
  `path`/`pack` du premier niveau seulement, avec un commentaire qui dit pourquoi (l'appel `super.` de
  `:266` saute la version de la sous-classe, et `processBlueprint` n'existe pas dans le port).
- **test corrigé** (l'aller-retour n'est pas neutre, et c'est Java qui le dit) :
  `le_champ_fait_un_aller_retour_avec_son_schema` pose maintenant un chemin avant de sauver ;
  `un_champ_sauve_sans_chemin_reprend_son_nom_comme_chemin` fixe le rattrapage.

### 4.11 `decoration.rs` — un seul coin à zéro suffit

`TileEntityDecorationController.java:125` : `if (corner1 == BlockPos.ZERO || corner2 == BlockPos.ZERO)` —
c'est un **ou**. Le port exigeait que **les deux** coins soient à l'origine.

- avant : `if self.corners == [[0, 0, 0], [0, 0, 0]]`
- après : `if self.corners[0] == [0, 0, 0] || self.corners[1] == [0, 0, 0]` ; deux cas ajoutés au test
  `des_coins_absents_valent_la_position_du_bloc`.

### 4.12 `building.rs` — le chemin n'était pas normalisé à la lecture

`TileEntityColonyBuilding.load` (`:417-425`) : un chemin vide ou porteur de `null` retombe sur un défaut de
`BlueprintMapping` (`:419`), puis `if (!path.endsWith(".blueprint")) path += ".blueprint"` (`:422-425`). Le
port ne faisait ni l'un ni l'autre à la lecture : `normalise_path` existait mais n'était appelée nulle part
dans le chemin de chargement.

- avant : `path: nbt::text(data, KEY_PATH).unwrap_or_default()`
- après : `path: normalise_path(&path).unwrap_or_default()` ; le défaut `BlueprintMapping` reste dehors et
  est nommé (`MANQUANT.md` §4) : le port garde `""` plutôt que d'inventer `builder1.blueprint`.
- test corrigé : `le_chemin_d_une_hutte_n_est_normalise_qu_a_la_lecture` vérifie maintenant les deux temps
  (le poseur `:588-593` n'ajoute rien, la relecture ajoute).

### 4.13 `colony_sign.rs` — `pos` était écrite sans ancre

`TileEntityColonySign.java:136-139` n'écrit `pos` que `if (anchor != null)` ; les deux voisins, eux, sont
écrits sans condition (`:146-147`).

- avant : `pos` toujours écrite (`[0,0,0]` quand l'ancre manque) — donc onze clés pour un panneau neuf, et
  une relecture qui trouvait une ancre `[0,0,0]` au lieu de rien.
- après : dix clés, `pos` insérée seulement si `Some(anchor)` ; test `un_panneau_neuf_ne_pointe_vers_rien`
  corrigé (10 puis 11 clés), ligne Java citée.

### Corrections de citations (mêmes fichiers, aucune règle changée)

Ces citations désignaient une ligne de Java qui ne dit pas ce qu'on lui fait dire ; elles ont été
remplacées par la bonne, et les comptes de lignes des classes ont été mesurés (`wc -l`) :

| fichier | avant | après |
|---|---|---|
| `rack.rs` | `setBuildingPos` → `AbstractTileEntityRack.java:249-255` | `:232-239` |
| `rack.rs` | `RackType.java:14-18`, `getInvBasedVariant :57-75` | `:12-16`, `:51-68` |
| `rack.rs` | `getCount` drapeaux → `AbstractTileEntityRack.java:203-215` | `:190-196` |
| `rack.rs` | entrepôt/notification `:126-130`, `:132`, `:138-157` | `:128-130`, `:126`, `:138-148` |
| `rack.rs` | `TileEntityRack.java` 790 / `AbstractTileEntityRack.java` 400 lignes | 784 / 282 |
| `warehouse.rs` | « étend `TileEntityColonyBuilding` (`:234`) » | `TileEntityWareHouse.java:28` → `AbstractTileEntityWareHouse.java:15` |
| `warehouse.rs` | `getRackForStack :178-186`, `searchMostEmptyRack :246-271` | `:173-185`, `:246-269` |
| `warehouse.rs` | `inWarehouse = true` `:39` | `:38` |
| `stash.rs` | « étend (`:34`) », 96 lignes, `onContentsChanged :57-75` | « `:20` », 76 lignes, `:56-74` |
| `building.rs` | `tick()` `:449-525`, `else` `:467`, `saveAdditional :433-448` | `:452-525`, `:468`, `:438-450` |
| `building.rs` | warehouse/enchanter/stash « `:234` / `:17` / `:34` » | `AbstractTileEntityWareHouse.java:15`, `:17`, `:20` |
| `grave.rs` | 259 / 76 lignes, `SLOTS` → `AbstractTileEntityGrave.java:44` | 252 / 73, `:42` |
| `plantation.rs` | 331 / 86 lignes, coins `:240-244`, `of :145-148`, `rotate :98-107` | 353 / 82, `:208-217`, `:133-136`, `:104-113` |
| `decoration.rs` | 277 lignes, `IBlueprintDataProviderBE :32-33` | 276, `:28` |
| `enchanter.rs`, `named_grave.rs`, `scarecrow.rs`, `composted_dirt.rs` | 133 / 94 / 44 / 173 lignes | 122 / 114 / 34 / 170 |
| `mod.rs` | « sept classes abstraites » (il y en a huit) | huit, `AbstractTileEntityBarrel` incluse |

## 5. Divergences gardées, et pourquoi

1. **`barrel::feed` refuse une force nulle avant de tester « plein ».** Java ne peut pas recevoir une force
   nulle (`CompostRecipe.getStrength`, `:163`), et sa division `itemsToRemove /= factor` (`:174`) lèverait.
   Le port nomme le cas au lieu de diviser par zéro ; l'ordre ne change rien pour une force non nulle.
2. **`building::steps` rend `AdoptColony` sans `ResolveColony`.** Java résout la colonie dans le même tick
   (`:508-511` s'exécute après le `if`/`else` de `:460`). Le step du port décrit l'**écriture** du lien ;
   une fois écrite, la résolution revient au tick suivant. Effet de bord : un tick de retard, aucune donnée
   divergente. Corriger demanderait un step qui porte deux effets, plus lourd que le gain.
3. **`barrel::Refusal::ZeroStrength`** : refus qui n'existe pas en Java (voir 1) — il protège l'appelant.
4. **`tick::Outcome::NeedsWorld`** : le port décide les travaux de la hutte et les rend ; l'effet (claims,
   panneaux, schéma) demande le jeu. Nommé dans `src/loops/MANQUANT.md` et `MANQUANT.md` §2-3.
5. **Le hasard vient de l'appelant** (`DEFAULT_DRAW` = moyenne de Java, `draw`/`rng` en paramètre) : la
   boucle ne reçoit pas `level.random` (`MANQUANT.md` §1).
6. **`barrel::from_compound` borne `items` à 0..=64 et `timer` à ≥ 0.** `getInt` (`:216-218`) ne borne pas :
   un `/data merge` peut écrire 9 999, et Java ferait alors `timer >= 1200` immédiatement. Le port ramène
   dans les bornes du modèle ; test explicite (`un_compound_absent_ou_d_une_autre_largeur_se_lit_quand_meme`).
7. **`barrel::sample_due` refuse un tirage nul.** `nextInt(40) + 1` ne peut pas valoir 0 ; la garde évite une
   division par zéro pour un appelant qui passerait 0.
8. **`rack::merge` écrit `version = VERSION`.** Java réécrit son champ tel qu'il l'a lu (`:461`) et ne le
   monte qu'à `getCapability` (`:493-496`). Le port monte à l'écriture : même effet final, plus tôt.
9. **`rack::from_compound` ramène une taille négative à zéro.** Java (`:404-408`) créerait un
   `ItemStackHandler` de capacité négative, qui lève. La valeur à zéro est la seule qui laisse l'étagère
   utilisable.
10. **L'identité d'un objet est son nom** (pas de dégâts, pas de NBT) : `getCount` avec
    `ignoreDamageValue`/`ignoreNBT` (`:190-196`) répond la même chose dans les trois cas ; `hasSimilarStack`
    (onglet créatif, `:240-264`) n'a pas d'équivalent. `MANQUANT.md` §7-8.
11. **`scarecrow::FieldSize::from_compound` exige exactement 4 entrées.** Java remplace son tableau par ce
    qu'il lit quelle qu'en soit la longueur (`:94-98`), et `setFieldSize` lèverait ensuite sur l'indice 3.
    Le port garde les défauts quand la longueur n'est pas 4, et le dit dans son commentaire.
12. **`scarecrow::ScarecrowType::from_draw` prend l'indice du tirage.** Java tire dans un `Random` qu'il
    cache (`:58-67`) : le port ne garde pas d'état de rendu, il prend le tirage.
13. **`RotationMirror::from_compound` ramène l'ordinal de rotation dans le tour** (`rem_euclid(4)`). Java fait
    `Rotation.values()[compound.getInt(TAG_ROTATION)]` (`:267-268`) et lèverait sur un ordinal > 3.
14. **Un chemin vide reste vide** là où Java écrit `.blueprint` (`:286-289`, `setBlueprintPath` `:324-327`) :
    `normalise_path` rend `None` pour un chemin qui ne porte pas de nom, et l'appelant garde `""`. Choix du
    port, testé (`set_blueprint_path("")` reste vide).
15. **`normalise_path` rogne les espaces** ; Java ne rogne pas (`:424`). Seul écart de cette fonction, dit
    dans son commentaire.
16. **`building::access` s'appuie sur la présence d'une colonie** là où Java teste `building == null`
    (`:539-543`). Le port n'a pas d'objet `IBuilding` : la colonie du lien en est le substitut, et c'est
    écrit dans la doc de la fonction.
17. **`decoration::corners_world` rend la position du bloc quand un coin est à zéro**, là où
    `getInWorldCorners` de Java appliquerait l'offset à `getSchematicCorners()` — qui, dans ce cas, rend
    déjà `worldPosition`, donc `position + position`. Le port reproduit l'intention (le bloc), pas le
    double offset apparent.
18. **`warehouse::matching` rend une ligne par **nom d'objet** ; Java rend une entrée par **stack** trouvée
    dans l'inventaire (`:116-119`). Même position, même réponse à « où est cet objet » ; le compte par stack
    demanderait d'exposer les slots, que `Content` agrège exprès.
19. **`warehouse::{holds, count_with_reserve, matching}` prennent une liste de racks déjà lue.** Java
    parcourt `getBuilding().getContainers()` et saute les chunks non chargés (`:49`, `:79`, `:111`) ; le
    port ne peut pas savoir si un chunk est chargé, donc c'est l'appelant qui ne met pas un rack non lu dans
    la liste.
20. **`enchanter::Book::tick` a une garde `FLIP_ATTEMPTS`** sur la boucle `do { … } while (flip == flipT)`
    (`:73-77`) : un `Random` réel finit par changer, une fermeture de test peut ne pas le faire, et une
    boucle infinie dans un tick de block entity est pire qu'un angle figé. `tick_count` est un `u32`
    saturant là où Java a un `int` qui peut déborder.

Deux points d'honnêteté sur ce que cette liste ne couvre pas :

- **`rack::Content` est un cache recalculé à la demande**, pas un champ maintenu : `updateContent`
  (`:341-363`) est appelé à chaque changement en Java, alors que le port le recalcule à chaque lecture. Le
  résultat est le même, le coût aussi (27 slots) ; ce n'est pas une divergence de règle, c'est une
  différence de moment, et elle est dite en tête de `rack.rs`.
- **`colony_sign::from_compound` replie `0`, `-1` et l'absence sur `None`** pour les deux identifiants, donc
  `merge` réécrit `-1` là où Java réécrirait `0`. Aucune règle de Java ne dépend de cette différence
  (aucune adoption côté panneau), mais la valeur sauvée change : c'est le seul endroit du module où un
  aller-retour n'est pas neutre sur une valeur d'identifiant.

## 6. Ce que je n'ai pas pu vérifier

- **Rien n'a été compilé ni exécuté** (§1, point 2) : les corrections sont relues ligne à ligne, pas
  validées par `rustc`. Les trois risques concrets : (a) `Compound::from([...])` à dix entrées dans
  `colony_sign::merge` (onze avant, même forme) ; (b) les nouvelles signatures `Node` utilisées par les
  tests ; (c) `matches!` sur `Option<[i32; 3]>` dans `Rack::has_building`. Les trois sont des formes déjà
  employées ailleurs dans le même module.
- **`getRotationFromRotations`** (`BlockPosUtil`) n'a pas été ouvert : la correspondance entre l'entier de
  `BuildingUtils.getRotationFromBlueprint` et un `Rotation` est supposée linéaire dans
  `DecorationController::rotation` (le port ramène dans 0..3 avec `% 4`). À vérifier avant d'utiliser la
  rotation pour poser un bloc.
- **`BlueprintMapping.getStyleMapping` / `getPathMapping`** (`:373-386`, `:404-420`) : la table qui traduit
  un style en pack + chemin n'est pas dans `minecolonies-src` de façon lisible ; le comportement exact de
  `load` quand `TAG_STYLE` est présent n'est donc pas reproduit (le port ne lit pas `style`, il lit `pack`).
  C'est le cas « vieux bloc avec style » : `MANQUANT.md` §4 le nomme, mais je ne peux pas dire ce que le
  port ferait d'un tel bloc au-delà de « il garde son `pack` ».
- **`IColony.getColonyFlag()`** : je n'ai pas ouvert `Colony.java` pour savoir ce que la colonie rend quand
  aucun blason n'est posé (liste vide ou motifs par défaut). La correction 4.9 suit la ligne
  `this.patterns = colony.getColonyFlag()`, mais l'effet visible (bannière blanche vs blason par défaut)
  dépend de cette méthode.
- **`ItemStackHandler.setSize` / `CombinedItemHandler`** : hors périmètre SDK, non vérifiés.

## 7. État de vérification

Aucun test n'a été lancé, aucune compilation. L'orchestrateur compile et renverra les erreurs exactes ; les
sept corrections de ce rapport touchent `Growth` (nouvelle variante), `Node` (trois champs changés de
forme), `ColonyFlag` (champ privé), `Content` (deux méthodes ajoutées, une retirée côté `scarecrow`) et
`BuildingEntity::from_compound` (une ligne) — ce sont les endroits à relire en premier si `rustc` proteste.
