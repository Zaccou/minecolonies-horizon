# Événements de bâtiment — ce qui est porté, et ce qui ne l'est pas

**État : VERT.** `port-check building_events` → `test result: ok. 30 passed; 0 failed; 0 ignored`.

Poste 14 de `GAP_CODE.md`. Sources Java : `core/colony/eventhooks/buildingEvents/` (5 fichiers,
433 lignes), le seul endroit qui les **émet**
(`core/entity/ai/workers/AbstractEntityAIStructureWithWorkOrder.java:373-461`), la phrase qui les
accompagne (`core/entity/ai/workers/builder/EntityAIStructureBuilder.java:296-333`), et les tables de
clés (`api/colony/workorders/WorkOrderType.java:8-33`).

## 1. Ce qui est porté

| Fichier du port | Question | Java |
| --- | --- | --- |
| `mod.rs` | les quatre types, leurs identifiants de registre, leurs noms, la constante `false` de « résumé », et **quel ordre de travail produit lequel** | `ModColonyEventDescriptionTypeInitializer.java:32-35`, les 4 constructeurs, `AbstractEntityAIStructureWithWorkOrder.java:400-422` |
| `message.rs` | la phrase du joueur : clé, nom, direction, survol, vert, suffixe manuel, préfixe « métier + nom » | `EntityAIStructureBuilder.java:296-333`, `MessageUtils.java:87-113`, `WorkOrderType.java:10-13` |
| `direction.rs` | « au nord-ouest du tribunal » : 11 valeurs, les degrés et **les six frontières asymétriques** | `BlockPosUtil.java:872-937`, `:942-1000` |
| `complete.rs` | les six écritures de `executeSpecificCompleteActions`, **dans l'ordre**, leurs refus nommés et ce qu'un niveau terminé débloque | `AbstractEntityAIStructureWithWorkOrder.java:373-461`, `AbstractBuildingStructureBuilder.java:521-561`, `AbstractBuilding.java:939-975`, `AbstractSchematicProvider.java:136-145` |

### 1.1 Les quatre types et leur charge

Ce que Java met dans un événement de bâtiment : `eventPos`, `buildingName`, `level`
(`AbstractBuildingEvent.java:19-21`), plus `day` et `includeInSummary` du parent
(`AbstractEvent.java:14-15`). **Rien d'autre.** Le `day` est estampillé par le gestionnaire au moment de
l'ajout (`EventDescriptionManager.java:59`), et le drapeau de résumé vaut `false` pour les quatre
(`super(false, …)`).

**La prémisse du poste est fausse sur un point, et c'est dit.** « qui l'a construit ou détruit » n'est
pas dans l'événement : la description ne nomme personne. L'auteur existe un cran au-dessus — l'ordre de
travail porte `claimedBy` (la hutte du constructeur, `AbstractWorkOrder.java:398-411`) et c'est cet
ordre que le `BuildingConstructionModEvent` transmet (`BuildingConstructionModEvent.java:14`, `:33`).
Le port suit : `Builder { hut, manual, worker }` (`message.rs`) est le « qui », la `Description` n'en
porte aucune trace, et un test le vérifie (`the_four_types_keep_the_registry_order_its_paths_and_its_names`
compare la description aux trois champs de Java).

### 1.2 L'ordre des écritures, qui est la règle

`complete()` fait, dans cet ordre, une ligne de Java par appel :

1. `:398` — la phrase du joueur, **avant** tout le reste (elle lit encore l'ordre terminé) ;
2. `:404` / `:409` / `:414` / `:419` — **une** description, dont le niveau dépend du type :
   `BUILD` → `1` écrit dans le constructeur (`BuildingBuiltEvent.java:36`), `UPGRADE` →
   `wo.getTargetLevel()`, `REPAIR` et `REMOVE` → `wo.getCurrentLevel()` ;
3. `:424` → `AbstractWorkOrder.java:857` → `WorkManager.java:94-118` — l'ordre quitte le gestionnaire ;
4. `:428-436` — **ensuite** le bâtiment est cherché dans la colonie ; absent = un log et rien d'autre ;
5. `:439-455` — le niveau (`onUpgradeComplete` + `setBuildingLevel`) ou la démolition
   (`setDeconstructed`) ;
6. `:456` — le `BuildingConstructionModEvent` sur le bus.

Les étapes 2 et 4 sont la paire intéressante : une colonie dont le relevé du bâtiment a été perdu
**se souvient quand même** qu'un chantier s'est terminé là (étape 2) et n'écrit aucun niveau (étape 4 a
refusé). C'est l'asymétrie de Java, et elle est testée :
`a_building_missing_from_the_colony_is_refused_after_the_description`.

### 1.3 Les refus nommés

| Refus | Quand | Java |
| --- | --- | --- |
| `UnknownOrder { id }` | l'ordre n'est plus dans la colonie — **c'est le refus de rejeu** | `WorkManager.java:110` retire l'ordre ; Java déréférence `null` deux lignes plus loin (`:375`, `AbstractBuildingStructureBuilder.java:559`) |
| `OrderNotClaimed { id }` | l'ordre existe et personne ne l'a pris | `AbstractBuildingStructureBuilder.java:521-534` rend `null`, `:559` l'appelle |
| `WrongSite { ordered, handed }` | le relevé passé n'est pas la hutte que l'ordre nomme | **règle du port** : Java cherche par position (`:428`) et ne peut pas exprimer l'erreur |
| `UnknownBuilding { at }` | la colonie ne connaît aucun bâtiment à cette position (**arrive après la description** et après le départ de l'ordre) | `:429-436` |
| `Level(building::Refusal)` | le niveau à écrire n'est pas accepté par le relevé | garde du port (`src/building/instance.rs:236-245`) ; Java borne silencieusement (`AbstractSchematicProvider.java:480-490`) |

Chacun a un nom namespacé (`manager_04.building_events.refusal.*`), un `Display`, et un `subject()`
(l'id, la position ou le niveau) pour un appelant qui veut journaliser sans rematcher.

### 1.4 Ce qu'un chantier terminé débloque

`onUpgradeComplete` (`AbstractBuilding.java:939-975`) fait sept écritures ; trois sont portables :

- `isBuilt = true` (`:951`) — avec le niveau, c'est `canAssignCitizens()` =
  `getBuildingLevel() > 0 && isBuilt()` (`IBuilding.java:464-467`) : **le poste de travail de la hutte**,
  faux sur un chantier, vrai après le constructeur. C'est le déblocage concret, et il est testé avant
  et après ;
- `setBuildingLevel(newLevel)` (`:449`) ;
- `getClaimRadius(newLevel)` (`:945`) — déjà porté par `crate::colony_buildings::claim_radius` (les cinq
  exceptions par type y sont), rendu par `Unlock::claim_radius` pour que l'appelant sache quelle
  surface réclamer. `None` sur une démolition : `:452-454` ne réclame aucun chunk.

Les quatre autres (chunks, bande de chantier, requêtes d'outil bloquées, `IBuildingEventsModule`,
`checkAutoStartResearch`, `onBuildingUpgradeComplete`) sont dans `MANQUANT.md` §2 avec leur ligne.

### 1.5 La liste de la colonie, et pourquoi elle est écrite ici

Le port a **deux** listes de bâtiments : `crate::building::Building` (le relevé : niveau, modules,
ouvrier, démolition) et `Colony::buildings` (la liste légère : type, position, niveau). Java n'en a
qu'une. `crate::persistence::workshop::check_identity` **refuse** une colonie dont les deux listes
divergent : oublier la mise à jour ne coûte donc pas une information, ça coûte la sauvegarde. `complete`
écrit les deux, et `a_finished_build_records_one_event_and_the_colony_list_sees_it` vérifie qu'elles
disent la même chose.

### 1.6 La direction, portée entière

`calcDirection` (`BlockPosUtil.java:872-937`) n'est pas un mot mais un calcul : un angle depuis le
centre de la colonie, tronqué, puis plié dans onze casiers dont **six frontières sont asymétriques**
(`22` est `NORTH` et `23` ne l'est pas ; `112` est `WEST` et `113` non ; `292` est `EAST` et `293` non ;
`67`, `157`, `202` tombent à l'intérieur). Un port qui aurait « simplifié » en huit secteurs de 45°
aurait déplacé onze frontières ; le test
`the_boundaries_are_the_ones_java_writes_and_not_eight_forty_five_degree_sectors` en vérifie 22, des
deux côtés de chacune. Le cas colonne (`x` et `z` identiques → `UP`/`DOWN`/`SAME`) est traité avant
l'angle, sinon une hutte juste au-dessus du tribunal s'annoncerait « au nord ».

## 2. Ce qui n'est pas porté, et pourquoi

Le détail est dans `MANQUANT.md` (8 entrées). Les trois qui coûtent quelque chose :

1. **`WorkOrder` ne distingue pas bâtiment et décoration** (§1) : Java n'entre dans la recherche du
   bâtiment que pour un `WorkOrderBuilding` (`:426`), et ajoute quand même la description pour une
   décoration. Le port complète toujours un bâtiment ; une décoration terminée ne laisse donc aucune
   trace.
2. **Six des sept écritures de `onUpgradeComplete` demandent le monde** (§2) : chunks, bande de
   chantier, requêtes bloquées, modules, recherche auto, notification du gestionnaire de structures. Un
   chantier terminé ne change rien autour de lui.
3. **Aucun destinataire, aucun compteur** (§3, §4) : la phrase est construite et n'est jamais
   prononcée ; `build_built` n'existe pas dans le port. Les clés de traduction ne sont pas inventées.

## 3. Les tests

**30 tests**, tous dans le dossier (aucun ailleurs). Un par règle portée, un par refus.

| Fichier | Tests | Ce qu'ils tiennent |
| --- | --- | --- |
| `tests.rs` (mod) | 8 | les 4 chemins de registre et les 4 noms ; l'ordre de registre ; la correspondance `WorkType → Kind` (totale et injective) ; le niveau `BUILD` = 1 en dur ; `UPGRADE`/`REPAIR`/`REMOVE` et leurs deux sources ; `takes_down` ; trois clés pour quatre types ; aucun des quatre ne demande de résumé |
| `direction.rs` | 4 | les 11 valeurs et leurs 1 ou 2 clés ; 22 degrés et leurs deux côtés ; la colonne verticale ; l'ordre des arguments de `atan2` sur quatre points cardinaux |
| `message.rs` | 6 | les 3 clés de fin ; la charge complète (direction, distance tronquée, survol, vert) ; la distance tronquée et non arrondie ; les six cas du suffixe manuel ; le préfixe métier/nom et le `NOOP` ; le nom du bâtiment vient de l'ordre |
| `complete.rs` | 12 | **construire** : un événement, la liste suit, l'ordre part, le bus livre, `assignable` passe de faux à vrai ; **détruire** : l'autre événement, niveau conservé, pas de chunk, `claim_radius` `None` ; **rejeu** : `UnknownOrder`, rien de plus (ring, niveau, un seul post) ; ordre non réclamé : refus **avant** toute écriture ; bâtiment absent : refus **après** la description ; mauvais relevé ; niveau refusé ; `UPGRADE` vs `REPAIR` ; les 4 clés de message et `Post::Unposted` ; le plafond de 100 avec éviction du plus ancien ; 4 complétions = 4 événements et une liste de 3 bâtiments ; les 5 refus ont un nom et un sujet |

Le test qui compte, tel que le poste le demandait, est
`a_finished_build_records_one_event_and_the_colony_list_sees_it` (construire → un seul événement, la
liste le voit), `a_deconstruction_records_the_other_event_and_keeps_the_level` (détruire → l'autre), et
`a_replayed_completion_writes_nothing_more` (un rejeu ne produit rien de plus : même ring, même niveau,
un seul `post`).

## 4. Ce que je n'ai pas fait, et qui n'est pas un manque d'API

- **Aucune compilation lancée par moi** : `port-check building_events` uniquement, comme demandé.
- **Rien écrit hors de `src/manager_04/building_events/`** : ni `lib.rs`, ni `Cargo.toml`, ni `mod.rs`
  de `manager_04` (la ligne `pub mod building_events;` y était déjà, posée par l'orchestrateur), ni un
  autre module.
- **Aucun `unwrap()` sur une donnée venue d'un fichier** : `complete` ne lit aucun fichier, et les
  lectures NBT du module passent par `manager_04::nbt` (tolérant, `Option`). Les seuls `expect` sont
  dans les tests, sur des scènes qu'ils construisent eux-mêmes.
- **Aucune API inventée** : `crate::colony`, `crate::building`, `crate::colony_buildings`,
  `crate::manager_04::events` et `crate::events` sont appelés tels quels. Le rayon de claim n'est pas
  réécrit : il était déjà dans `colony_buildings`.

## 5. Vérification : les six frontières de `from_degrees`, et un test que le Java a tranché

`BlockPosUtil.java:903-934` partitionne `0..=359` en neuf morceaux, sans trou ni recouvrement. La
fonction du port (`direction.rs`, `from_degrees`) a **exactement** la même chaîne de comparaisons ;
la table ci-dessous est l'audit des six frontières demandées :

| Degrés | Ligne Java | Java | Port |
| --- | --- | --- | --- |
| `<= 22` | `:903` | `NORTH` | `North` |
| `> 22 && < 67` | `:907` | `NORTH_WEST` | `NorthWest` |
| `>= 67 && <= 112` | `:911` | `WEST` | `West` |
| `> 112 && < 157` | `:915` | `SOUTH_WEST` | `SouthWest` |
| `>= 157 && <= 202` | `:919` | `SOUTH` | `South` |
| `> 202 && < 247` | `:923` | `SOUTH_EAST` | `SouthEast` |
| `>= 247 && <= 292` | `:927` | `EAST` | `East` |
| `else` (`293..=337`) | `:931` | `NORTH_EAST` | `NorthEast` |
| `>= 338` | `:903` | `NORTH` | `North` |

Les deux sens de chaque frontière sont pinnés par le test
`the_boundaries_are_the_ones_java_writes_and_not_eight_forty_five_degree_sectors` : `22`/`23`,
`66`/`67`, `112`/`113`, `156`/`157`, `202`/`203`, `246`/`247`, `292`/`293`, `337`/`338`.

**Le rouge de la première passe, et ce qu'il a appris — le Java a tranché le test, pas le code.**

- `direction.rs:273` — `assert_eq!(from_degrees(156), from_degrees(157))` **supprimé**. `:915` dit
  `degree > 112 && degree < 157` → `SOUTH_WEST`, donc `156` est `SOUTH_WEST` ; `:919` dit
  `>= 157` → `SOUTH`, donc `157` est `SOUTH`. Les deux degrés **diffèrent**, et l'implémentation
  répondait déjà juste : le même test affirme `(156, SouthWest)` et `(157, South)` plus haut
  (`direction.rs:235-236`) et ces assertions passaient. C'est l'attente supplémentaire qui était
  fausse, pas la borne. Remplacée par ce que Java dit vraiment : les trois extrémités **hautes**
  fermées (`111`/`112` `WEST`, `201`/`202` `SOUTH`, `291`/`292` `EAST`) et les trois degrés de
  **départ** d'un large casier (`66`≠`67`, `156`≠`157`, `246`≠`247`). **`from_degrees` n'a pas été
  touchée.**
- `complete.rs:454` — `Finished.description` rendait la copie **avant** estampillage : le ring date
  l'événement au moment de l'ajout (`EventDescriptionManager.java:59`) et le test comparait la copie
  du ring (`day: 4`) à celle du `Finished` (`day: 0`). La doc du champ promettait déjà la copie du
  ring ; c'est l'implémentation qui a été corrigée — `complete` relit maintenant la dernière
  description du ring après `push`.

**Vérification finale.** `ssh deb '/home/zaccou/bin/port-check building_events'` →
`test result: ok. 30 passed; 0 failed; 0 ignored; 6142 filtered out` puis `port-check: VERT`.
Les sept rouges précédents venaient tous d'autres dossiers (`manager_07/building_requester`,
`entity/visitor`, `game_events`, `items`, `colony_buildings`), édités en parallèle par d'autres
agents ; aucun n'a été touché par moi.
