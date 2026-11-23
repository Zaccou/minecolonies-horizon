# RAPPORT — audit de fidélité de `src/ai_gather` contre le Java

**Ce que c'est.** Une relecture de fidélité, pas un portage : chaque règle du module a été
re-dérivée depuis le Java, puis comparée à ce que le Rust fait. Quatorze corrections de
comportement (§4.1 à §4.14), cinq citations re-pointées ou supprimées (§4.15), deux
bornes de restriction fausses (dont une dans un test), quatre-vingt-dix tests dont un
neuf.

**État de compilation : non compilé par moi.** La consigne de cette session interdit de
lancer une compilation (l'hôte a gelé deux fois sur deux builds Rust simultanés) ;
`port-check` est à la charge de l'orchestrateur. Le module est donc **à recompiler** :
ce rapport ne prétend pas qu'il est vert, seulement que ce qui y est écrit suit le Java.

---

## 1. Méthode

Pour chaque règle, dans cet ordre :

1. ouvrir le commentaire `fichier.java:ligne` du Rust, puis le Java **à cette ligne** ;
2. re-dériver la règle depuis le Java avant de relire le Rust : borne, ordre de parcours,
   refus nommé, constante, cas vide, valeur de retour ;
3. comparer sur les six points de la consigne : ordre des étapes d'un cycle, ce qui est
   replanté ou non, les outils acceptés et la durabilité, le rayon et le domaine du
   bâtiment, ce qu'un bloc laisse tomber, l'ordre de ramassage, et ce qui arrête le cycle
   (inventaire plein, outil cassé, bloc protégé) ;
4. corriger **seulement** là où une ligne Java contredit le Rust ; le reste est listé en
   §5 avec la raison.

Les sources lues en entier : `EntityAIWorkLumberjack.java` (1 025 l.),
`EntityAIStructureMiner.java` (1 062 l.), `EntityAIWorkFarmer.java` (921 l.),
`EntityAIWorkFisherman.java` (733 l.), `AbstractEntityAIBasic.java` (la quarantaine de
lignes citées), `AbstractEntityAICrafting.decide`/`getNextCraftingState`,
`AbstractEntityAIStructure` (table, `startBuilding`, `afterStructureLoading`,
`completeBuild`), `AbstractAISkeleton.canBeInterrupted`, `AIWorkerState`,
`Tree.java`, `MineNode.java`, `FarmField.java`, `Pond.java`, `BuildingMiner.java`,
`BlockPosUtil.isInArea`, `WorkerUtil.getLastLadder`.

**Un test vert ne tranche rien ici.** Trois tests portaient une attente fausse au regard du
Java (les deux bornes de `isInArea`, le compost du fermier) : c'est le test qui a été
corrigé, avec la ligne Java en commentaire. Un quatrième a suivi la signature de
`dump_due`.

---

## 2. Comptes

### 2.1 Citations, extraites par script

`verifier_citations.py` (dans ce dossier, hors build : `python3
src/ai_gather/verifier_citations.py`) extrait toutes les citations par expression
régulière, résout un fichier nommé par son *basename* dans `minecolonies-src/`, une
citation nue `:NNN` contre les fichiers que le module cite, puis vérifie que l'identifiant
écrit juste avant la citation (`hasLogs` dans « `hasLogs` (`Tree.java:887`) ») apparaît
bien dans les lignes visées.

| Mesure | Valeur |
| --- | ---: |
| Citations dans `src/ai_gather/*.rs` | **1 288** |
| dont nommées (`Fichier.java:ligne`) | 233 |
| dont nues (`:ligne`) | 1 055 |
| Fichiers Java distincts cités | 21 |
| Citations dont le fichier et la ligne existent | **1 288 / 1 288** |
| Citations pointant hors fichier / fichier inconnu | **0** |
| Ancres vérifiées automatiquement | 277 |
| Désaccords d'ancre restants | 7 (les 7 vérifiés à la main, voir ci-dessous) |

Les 7 désaccords sont **des artefacts de résolution**, pas des citations fausses :
`facts.rs:626` et `:632` citent `:592` et `:429`, qui sont des lignes du **pêcheur** et non
du bûcheron (le script essaie le bûcheron en premier) ; `farmer.rs:975`,
`miner.rs:48`, `miner.rs:844` et `miner.rs:1034` citent des **plages de corps** dont le nom
de méthode est déclaré 20 à 55 lignes plus haut (`workAtField` à `:517`,
`getNextBlockInShaftToMine` à `:550`, `searchANodeToMine` à `:680`).

**Ce que le script a réellement attrapé, lui** : une citation qui affirmait le contraire de
son code. `lumberjack.rs:366` disait « Java stays in `CHOP_TREE` (`:874`) » ;
`EntityAIWorkLumberjack.java:874` est `return false;` dans `plantSapling`, et le §4.1
ci-dessous montre que la règle elle-même était fausse. C'est la seule citation au contenu
faux sur 1 288, plus trois numéros de ligne décalés d'un cran et deux plages re-pointées
(§4.15) — que le script n'aurait pas vus sans l'ancre, parce que la ligne existait.

### 2.2 Tests

| Fichier | Tests |
| --- | ---: |
| `facts.rs` | 7 |
| `state.rs` | 4 |
| `lumberjack.rs` | 15 |
| `miner.rs` | 19 |
| `farmer.rs` | 18 |
| `fisherman.rs` | 15 |
| `tests.rs` (câblage) | 12 |
| **Total** | **90** |

Quatre tests existants ont été corrigés — deux sur les bornes de `isInArea` (§4.14), un
sur la signature de `dump_due` (§4.10), un sur le compost (§4.6, renommé) — et un
cinquième ajouté (`a_worker_mid_gesture_does_not_go_and_dump`, §4.10). Aucun n'a été
réécrit pour faire passer une implémentation : dans les quatre cas, l'attente était
contredite par une ligne Java citée en commentaire.

---

## 3. Tableau des règles vérifiées

`Rust` = la fonction ou l'élément ; `Java` = la ligne qui décide. Verdicts :
**fidèle**, **divergent-corrigé**, **absent** (rien dans le module), **partiel**
(comportement de Java amputé, nommé et laissé à l'appelant).

### 3.1 La couture avec la table de base (`mod.rs`)

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 1 | `GatherTrade::entry` — les quatre métiers vont en `START_WORKING` | `AbstractEntityAICrafting.java:164`, `AbstractEntityAIStructure.java:186`, `EntityAIWorkFisherman.java:169` | fidèle |
| 2 | `GatherTrade::entry_rate` — 20 / 10 / 1 / 20 | mêmes lignes | **divergent-corrigé** (§4.13) |
| 3 | `register_handover` : `INVENTORY_FULL` → `afterDump` | `AbstractEntityAIBasic.java:1213-1222`, cible `:226` | **divergent-corrigé** (§4.11) |
| 4 | `register_handover` : `NEEDS_ITEM` → `IDLE` | `AbstractEntityAIBasic.java:238` | **divergent-corrigé** (§4.13) |
| 5 | `register_handover` : `PAUSED` → `IDLE` si non pausé | `AbstractEntityAIBasic.java:251` | **divergent-corrigé** (§4.12) |
| 6 | `register_handover` : `GATHERING_REQUIRED_MATERIALS` → `IDLE` | `AbstractEntityAIBasic.java:242` | **divergent-corrigé** (§4.13) |
| 7 | `register_handover` : mineur `LOAD_STRUCTURE` → `BUILDING_STEP` | `EntityAIStructureMiner.java:828-832` | **divergent-corrigé** (§4.5) |
| 8 | `register_handover` : mineur `BUILDING_STEP` → `MINER_CHECK_MINESHAFT` | pas de ligne Java (`crate::ai::builder` possède l'étape) | partiel, nommé « port: » |
| 9 | `miner::register` : `START_BUILDING` → `IDLE` | `AbstractEntityAIStructure.java:178`, `:275-282` | partiel, citation corrigée (§4.5) |
| 10 | `dump_due` — quatre conditions dans l'ordre | `AbstractEntityAIBasic.java:409-416`, `AbstractAISkeleton.java:126-131` | **divergent-corrigé** (§4.10) |
| 11 | `at_hut` — `WOKR_IN_BUILDING_DIST` = 7, strict | `AbstractEntityAIBasic.java:757-766` | fidèle |
| 12 | `has_not_delayed` / `set_delay` | `AbstractEntityAIBasic.java:1441-1451`, `:397-400` | fidèle |
| 13 | `GatherState` = l'énum unique d'`AIWorkerState` (29 valeurs) | `AIWorkerState.java:15-160` | fidèle |
| 14 | `GatherState::okay_to_eat` — deux `false` sur dix-neuf | `AIWorkerState.java:92`, `:76` | fidèle |

### 3.2 Bûcheron (`lumberjack.rs`)

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 15 | table : 7 cibles du constructeur + `decide` sur `START_WORKING` | `EntityAIWorkLumberjack.java:193-201`, `:224` | fidèle |
| 16 | `start_working` — cible : la hutte puis `PREPARING` | `:279-286` | fidèle |
| 17 | `prepare_for_woodcutting` — hache, puis cisaille **ou** houe selon le réglage | `:293-301` | fidèle |
| 18 | `decide` — ordre : stuck, hutte, seuil de vidage, liste de pousses, craft | `:224-261` | fidèle (le craft est nommé `CraftingNotPorted`) |
| 19 | `find_trees` / `findTree` — computing / null / done / autre | `:373-435` | fidèle |
| 20 | `set_new_tree` — rayon `+5` si `!restrict` et `≤ SEARCH_LIMIT` | `:437-469` | fidèle |
| 21 | `chop_wood` — hache → `IDLE`, pas d'arbre → recherche | `:476-488` | fidèle |
| 22 | `chop_tree` — arbre hors zone → `START_WORKING` | `:500-505` + `BlockPosUtil.isInArea` | **divergent-corrigé** (§4.14) |
| 23 | `chop_tree` — marche vers la souche (`hasLogs ‖ feuilles ‖ checkedInHut`) | `:507-517` | fidèle |
| 24 | `chop_tree` — `hasNotDelayed(WAIT_BEFORE_SAPLING)` | `:521-524` | fidèle |
| 25 | `sapling_step` — trois sorties de `plantSapling` | `:817-875` | fidèle |
| 26 | `chop_tree` — après `plantSapling` : stats, XP, `setDelay(60)`, `GATHERING` | `:537-542` | **divergent-corrigé** (§4.1) |
| 27 | `chop_tree` — feuille (`:554-562`) avant bûche (`:563-596`) | `:554-597` | fidèle |
| 28 | arbre dynamique : `setDelay(100)` et six actions | `:579-585` | partiel (six `incrementActionsDone` = appelant) |
| 29 | `gathering` — objets au sol, sinon `SEARCHING_TREE` | `:981-996` | fidèle |
| 30 | `wait_before_checking_again` — 400 ticks puis `GATHERING_2` | `:308-320` | fidèle |
| 31 | `gathering2` — balayage restreint, puis tirage `≤ 10` | `:326-354` | fidèle |
| 32 | `MAX_BLOCKS_MINED` = 32 | `:128`, `:999-1002` | fidèle |
| 33 | `in_area` — boîte **gonflée d'un bloc** | `api/util/BlockPosUtil.java:1189-1236` | **divergent-corrigé** (§4.14) |

### 3.3 Mineur (`miner.rs`)

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 34 | table : 7 cibles + `MINE_BLOCK` + `START_WORKING`, taux 1/20/5/20/5/5/5 | `EntityAIStructureMiner.java:151-163`, `AbstractEntityAIStructure.java:182`, `:190` | fidèle |
| 35 | `start_working` — ordre : hutte, ancres, bon de travail, structure, `PREPARING` | `:174-207` | fidèle |
| 36 | `actions_until_dumping` = `niveau × 64` | `:222-225` | fidèle |
| 37 | `depth_limit` + rognage par `min_build_height + 5` et `MAX_DEPTH` | `BuildingMiner.java:173-195`, `:203-213` | fidèle |
| 38 | `check_mine_shaft` — limite de profondeur, `levels == 0` → `IDLE` | `:411-434` | fidèle |
| 39 | `do_shaft_mining` — `minerWorkingLocation` affecté, **null compris** | `:449-467` | **divergent-corrigé** (§4.2) |
| 40 | `next_block_in_shaft` — bloc courant, balayage d'eau, plus proche, position | `:550-645` | fidèle |
| 41 | `next_block_in_shaft` — `currentStandingPosition` = bloc courant d'abord | `:569` | **divergent-corrigé** (§4.3) |
| 42 | `advance_ladder` — matériaux, échelle abîmée, sol 11×11, niveau de départ, deux blocs | `:469-537` | **divergent-corrigé** (§4.4) |
| 43 | `repair_ladder` — l'arrière de l'échelle avant le barreau | `:343-384` | fidèle |
| 44 | `go_to_ladder` | `:317-324` | fidèle |
| 45 | `do_shaft_building` — hutte puis `LOAD_STRUCTURE` | `:648-664` | fidèle |
| 46 | `execute_node_mining` — pas de niveau : en choisir un | `:667-678` | partiel (un tick au lieu de la récursion) |
| 47 | `execute_node_mining` — nœud absent/fini, parent non fini, hors grille, marche | `:680-758` | partiel (mutation du module = appelant) |
| 48 | `do_mining` — chaîne de minerai, air → `BUILDING_STEP`, échec → état | `:258-290` | fidèle (réaffectation = appelant) |
| 49 | `needs_securing` (mouvement bloqué sauf torche, fluide, minerai) | `:760-782` | fidèle (délai, §5.6) |
| 50 | `surrounding_ore_or` — six voisins, bas d'abord | `:298-309` | fidèle |
| 51 | `rotation_for` — 0 / 2 / 3 / 1 | `:706-724` | fidèle |
| 52 | `node_mining_position` — de l'autre côté du puits si le parent est `SHAFT` | `:956-980` | partiel (hypothèse d'ancres adjacentes, §5.7) |
| 53 | `last_ladder` | `WorkerUtil.java:340-350` | fidèle (boucle au lieu de la récursion) |
| 54 | `ladder_damaged` | `EntityAIStructureMiner.java:1055-1061` | fidèle |

### 3.4 Fermier (`farmer.rs`)

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 55 | table : 4 cibles + `decide` | `EntityAIWorkFarmer.java:136-142`, `:180-189` | fidèle |
| 56 | `decide` — hutte, seuil 64, `IDLE` → `PREPARING` | `AbstractEntityAICrafting.java:271-291` puis `EntityAIWorkFarmer.java:184-187` | fidèle |
| 57 | `prepare_for_farming` — compost absent : **la demande et on continue** | `:227-236` | **divergent-corrigé** (§4.6) |
| 58 | `prepare_for_farming` — compost à la hutte, rien en main → `GATHERING_REQUIRED_MATERIALS` | `:237-241` | fidèle |
| 59 | `prepare_for_farming` — aucune extension → `IDLE` | `:243-251` | fidèle |
| 60 | houe vérifiée avant le champ | `:256-260` | fidèle |
| 61 | `PLANTED` → récolte, `HOED` → `canGoPlanting`, `EMPTY` → houe | `:263-274` | fidèle |
| 62 | `skippedState ≥ 4` → `resetCurrentExtension` | `:275-282` | fidèle |
| 63 | `can_go_planting` — pas de graine / graine en main / demande | `:337-362` | fidèle |
| 64 | `first_executable_cell` = `checkIfShouldExecute` (spirale + prédicat) | `:313-329` | fidèle |
| 65 | `next_valid_cell` — anneaux, ordre S/O/N/E, quatre rayons | `:465-505` | fidèle (`>=` saturant, §5.1) |
| 66 | `getLargestCell` = `41²` | `:507-510`, `FarmField.java:40` | fidèle |
| 67 | `surface_pos` — ±5 blocs, `isSolid` sauf pumpkin/melon/web, fluide = sol | `:422-458` | fidèle |
| 68 | `find_hoeable_surface` — cinq refus, dont scarecrow **au-dessus** | `:371-414` | fidèle de forme, plus étroit (§5.9) |
| 69 | `find_plantable_surface` — scarecrow **sur la case de sol** | `:723-738` | **divergent-corrigé** (§4.8) |
| 70 | `find_harvestable_surface` — pumpkin/melon sans âge, `isMaxAge`, compost | `:782-859` | partiel (§5.3) |
| 71 | `work_at_field` — marche, `switch`, délai, cellule suivante, vidage | `:517-589` | **divergent-corrigé** (§4.7) |
| 72 | `hoe_if_able` — houe manquante = « rien à faire » | `:598-618` | fidèle |
| 73 | `harvest_if_able` | `:661-678` | partiel (compost, §5.3) |
| 74 | `plant_crop` — graine absente, tige melon/citrouille déjà là | `:747-774` | fidèle |
| 75 | `level_delay` = `max(1, 40 − primaire/2)` | `:690-693` | fidèle |
| 76 | `can_go_idle` — faux quand `hasWorkToDo` est vrai | `:911-920`, `:191-195` | fidèle |
| 77 | `MAX_BLOCKS_MINED` = 64 | `:80`, `:197-201` | fidèle |
| 78 | `dump_due` — drapeau `shouldDumpInventory` du fermier | `:156-165` | fidèle |

### 3.5 Pêcheur (`fisherman.rs`)

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 79 | table : 6 cibles, `CHECK_WATER` à 1, les autres à 20 | `EntityAIWorkFisherman.java:168-176` | fidèle |
| 80 | `start_working` — hutte puis `PREPARING` | `:191-198` | fidèle |
| 81 | `prepare_for_fishing` — canne absente → `PREPARING`, sinon eau | `:205-215` | fidèle |
| 82 | `get_to_water` — pas d'eau / pas arrivé / étang sous-optimal | `:278-308` | fidèle |
| 83 | `try_different_angles` — 6 rotations, liquide + deux incréments, sol absent | `:326-359` | fidèle |
| 84 | `find_water` — 20 étangs, dernier résultat vide | `:366-379` | fidèle |
| 85 | `set_random_water` — trop loin, relance de la recherche, choix | `:409-431` | **divergent-corrigé** (§4.9) |
| 86 | `find_new_water` — démarrer / échouer / atteindre / annulé | `:439-467` | fidèle |
| 87 | `do_fishing` — trois exigences, prise, 5 % de nouvel étang | `:476-498` | fidèle |
| 88 | `throw_or_retrieve_hook` — tirage, hameçon coincé après 4 | `:513-544` | fidèle (`stuckCounter` à 0, §5.10) |
| 89 | `is_ready_to_fish` — canne, eau à 3 blocs, canne en main | `:601-627` | fidèle |
| 90 | `test_random_chance` — `nextInt(10 + secondaire/5) ≤ 2`, délai 5 | `:588-594` | fidèle (tirage = fait) |
| 91 | `caught_fish` | `:654-673` | fidèle |
| 92 | `is_fish_hook_stuck` | `:575-579` | fidèle |
| 93 | `MAX_FISHES_IN_INV` = 10 | `:105`, `:225-229` | fidèle |

---

## 4. Divergences corrigées

### 4.1 Bûcheron — une pousse manquante n'arrête pas le cycle

`EntityAIWorkLumberjack.java:517-543` :

```java
if (building.shouldReplant()) { plantSapling(); }        // :526-529, void
else { job.setTree(null); pathResult = null; checkedInHut = false; }
...
setDelay(TICKS_SECOND * GATHERING_DELAY);                // :541
return LUMBERJACK_GATHERING;                             // :542
```

`plantSapling()` (`:789-797`) est **`void`** : elle appelle `plantSapling(location)` et ne
regarde pas sa valeur de retour. Quand le plant échoue (`return false` à `:874`, on attend
encore une pousse), `chopTree` continue donc vers les statistiques, l'XP, le délai de trois
secondes et `LUMBERJACK_GATHERING` — le cycle réessaiera après un tour de récolte.

**Avant** (le port restait sur place et retardait la récolte de dix ticks par tick de jeu) :

```rust
if !step.done {
    // Still waiting for a sapling: Java stays in `CHOP_TREE` (`:874`).
    return Decision::refuse(GatherRefusal::NoSapling);
}
```

**Après** :

```rust
no_sapling = !step.done;                    // `:874` — la raison, pas la sortie
...
memory.base.delay = (TICKS_SECOND * GATHERING_DELAY) as i32;   // `:541`
let decision = Decision::go(GatherState::LumberjackGathering);
return if no_sapling { decision.because(GatherRefusal::NoSapling) } else { decision };
```

La citation `:874` qui justifiait le comportement d'avant est supprimée : c'est le
`return false` de `plantSapling`, pas une sortie de `chopTree`.

### 4.2 Mineur — `minerWorkingLocation` reçoit aussi `null`

`EntityAIStructureMiner.java:452-456` :

```java
minerWorkingLocation = getNextBlockInShaftToMine();
if (minerWorkingLocation == null) { return advanceLadder(MINER_MINING_SHAFT); }
```

L'affectation précède le test : quand l'anneau est vide, le champ devient `null` et le
prochain appel le ré-initialise à la colonne de l'échelle (`:554-557`).

**Avant** : `memory.miner.working_location = target.to_mine.or(memory.miner.working_location);`
(gardait le bloc précédent). **Après** : `memory.miner.working_location = target.to_mine;`
puis le test `is_none()`.

### 4.3 Mineur — `currentStandingPosition` part du bloc en cours

`:569` : `currentStandingPosition = minerWorkingLocation;`, **avant** le balayage de
l'anneau et sans condition. Une passe qui ne trouve rien laisse le mineur là où il
travaillait, pas sur la position debout du tick précédent.

**Avant** : la branche « rien à miner » rendait `memory.miner.standing_position` (une
valeur périmée), et la recherche de position debout repartait de cette valeur.
**Après** : `let mut standing = Some(working);` puis les deux sorties rendent `standing`,
que le balayage remplace s'il trouve une case d'air.

### 4.4 Mineur — le niveau de départ du puits est celui du module

`:509-518` :

```java
if (module.getStartingLevelShaft() == 0) { module.setStartingLevelShaft(nextCobble.getY() - 4); }
if (nextCobble.getY() < module.getStartingLevelShaft()) { return MINER_BUILDING_SHAFT; }
```

Java **lit** `module.getStartingLevelShaft()`, qui survit à un rechargement.

**Avant** : le port lisait et écrivait seulement `MinerMemory::starting_level_shaft` (donc
0 à chaque scène neuve) et ignorait `MinerFacts::starting_level_shaft`, pourtant déclaré
pour ce champ. Un puits rouvert repartait de `next_cobble.y - 4` au lieu du niveau
enregistré. **Après** : la valeur lue est la **donnée** (le module), la mémoire ne garde
que l'écriture `setStartingLevelShaft` que l'appelant applique.

### 4.5 Mineur — `LOAD_STRUCTURE` va vers `BUILDING_STEP`

`EntityAIStructureMiner.java:828-832` :

```java
@Override
public IAIState afterStructureLoading() { return BUILDING_STEP; }
```

La classe mère répond `START_BUILDING` (`AbstractEntityAIStructure.java:318-321`) ; le
mineur, lui, répond `BUILDING_STEP`. Le port enregistrait **les deux** états
(`LOAD_STRUCTURE` et `BUILDING_STEP`) vers `MINER_CHECK_MINESHAFT` avec cette même ligne
`:828-832` — elle ne dit cela d'aucun des deux.

**Après** : `LOAD_STRUCTURE → BUILDING_STEP` (`:828-832`), puis `BUILDING_STEP →
MINER_CHECK_MINESHAFT` étiqueté `port: crate::ai::builder owns the step
(AbstractEntityAIStructure.java:194)` — une couture assumée, comme
`GatherRefusal::NoFactsForTrade`. La sortie de `START_BUILDING` est re-citée sur
`:275-282` (`completeBuild` répond `IDLE`) au lieu de `:207-214`, qui est
`startWorkingAtOwnBuilding`.

### 4.6 Fermier — sans compost, on continue quand même

`EntityAIWorkFarmer.java:227-241` :

```java
if (amountOfCompostInBuilding + amountOfCompostInInv <= 0) {
    if (building.requestFertilizer() && !building.hasWorkerOpenRequestsOfType(...)) {
        worker.getCitizenData().createRequestAsync(new StackList(...));   // pas de return
    }
}
else if (amountOfCompostInInv <= 0 && amountOfCompostInBuilding > 0) {
    needsCurrently = new Tuple<>(this::isCompost, STACKSIZE);
    return GATHERING_REQUIRED_MATERIALS;                                   // seul return
}
```

**Avant**, le port renvoyait `NoCompost` (donc restait en `PREPARING`) dès que le total
était nul : un fermier sans compost ne fauchait ni ne récoltait plus jamais rien — alors
que bêcher ne demande pas de compost et qu'une culture mûre se coupe sans lui.

**Après** : la branche « à la hutte mais pas en main » garde son `return` ; la branche
« nulle part » enregistre `NoCompost` comme **raison** de la décision et laisse la suite se
faire (`Decision::because`). Le test `a_field_with_no_compost_asks_for_it_and_goes_on_hoeing`
dit les deux moitiés.

### 4.7 Fermier — les trois branches du `switch` ne répondent pas pareil

`EntityAIWorkFarmer.java:536-563` et `tryToPlant` (`:702-706`) :

```java
case FARMER_HOE   -> { if (!hoeIfAble(position, farmField))     return getState();    }   // :540-543
case FARMER_PLANT -> { if (!tryToPlant(farmField, position))    return PREPARING;     }   // :547-550
case FARMER_HARVEST -> { if (!harvestIfAble(position))          return getState();    }   // :554-557
default -> { return PREPARING; }                                                        // :559-562

private boolean tryToPlant(...) { position = findPlantableSurface(...); return position == null || plantCrop(...); }
```

Deux erreurs dans le port :

1. `find_plantable_surface` rendant `None`, le port retournait `PREPARING` — alors que
   `tryToPlant` répond **`true`** (`position == null || …`) et que le fermier passe donc à
   la cellule suivante après le délai de niveau. Un champ de terre non labourée pouvait
   ainsi bloquer le fermier en `PREPARING` à chaque tick.
2. `plant_crop` rendant `false` (graine plus en main), le port restait sur place
   (`stay`) alors que Java retourne `PREPARING`.

**Après** : un `enum Step { Advance, Stay, Preparing }` reproduit les trois réponses, et
chaque branche rend celle de sa ligne.

### 4.8 Fermier — le scarecrow de `findPlantableSurface` est sur la case de sol

`:723-738` : `world.getBlockState(position).getBlock() instanceof BlockScarecrow` — c'est
la **case du sol**, alors que `findHoeableSurface` teste `position.above()` (`:381`). Le
port testait `above` dans les deux. Corrigé : `find_plantable_surface` regarde
`ground_block`, `find_hoeable_surface` garde `above_block`, et le commentaire dit la
différence d'un bloc.

### 4.9 Pêcheur — une recherche annulée est relancée

`EntityAIWorkFisherman.java:422-425` : `if (pathResult == null || !pathResult.isInProgress())`
→ `pathResult = searchWater(...)`. Un résultat **annulé** n'est pas « in progress » : Java
relance la recherche.

**Avant** : `matches!(trade.path, PathState::None | PathState::Done)` → une recherche
annulée ne repartait pas (le pêcheur restait en `SEARCHING_WATER` sans recherche en cours).
**Après** : `!matches!(trade.path, PathState::Computing)`.

### 4.10 Vidage — `inventoryNeedsDump` a cinq conditions, pas trois

`AbstractEntityAIBasic.java:409-416` :

```java
return getState() != INVENTORY_FULL && canBeInterrupted() &&
         (worker.getCitizenInventoryHandler().isInventoryFull()
            || job.getActionsDone() >= getActionsDoneUntilDumping()
            || wantInventoryDumped())
         && !(job instanceof JobDeliveryman);
```

`canBeInterrupted()` est `getState().isOkayToEat()` (`AbstractAISkeleton.java:126-131`).

**Avant** : `dump_due(trade, scene)` ne testait que `full`, `actions_done` et le drapeau du
fermier. Un bûcheron au milieu d'un arbre (`LUMBERJACK_CHOP_TREE`, `AIWorkerState.java:92`)
ou un pêcheur ligne tendue (`:76`) était donc interruptible — et `INVENTORY_FULL` aussi,
ce qui boucle.

**Après** : `dump_due(trade, scene, state)` teste les deux conditions d'état d'abord. Le
cinquième test (`JobDeliveryman`) n'est pas repris : aucun des quatre métiers n'est
coursier, et c'est écrit dans la doc de la fonction. Un test neuf
(`a_worker_mid_gesture_does_not_go_and_dump`) le vérifie.

### 4.11 Couture — `afterDump` répond `PAUSED` ou `IDLE`, et le taux est 20

`AbstractEntityAIBasic.java:1213-1222` :

```java
public IAIState afterDump() {
    if (isPaused()) { this.building.onCleanUp(...); return PAUSED; }
    return IDLE;
}
```

Le port envoyait toujours `IDLE` : un travailleur pausé repartait travailler après son
vidage. Corrigé par `after_dump`, et le taux passe de `STANDARD_DELAY` (5) à 20, celui de
`new AITarget(INVENTORY_FULL, this::dumpInventory, 20)` (`:226`).

### 4.12 Couture — `PAUSED` ne sort que si le joueur a repris

`:251` : `new AITarget(PAUSED, () -> !this.isPaused(), () -> IDLE, TICKS_SECOND)`. Le port
avait un `goto` inconditionnel : un pausé sortait de `PAUSED` après 20 ticks. Corrigé avec
`Transition::target_when` et la même condition que `crate::ai::worker`.

### 4.13 Couture — trois taux et l'entrée de `IDLE`

| Transition | Java | Avant | Après |
| --- | --- | ---: | ---: |
| `NEEDS_ITEM` → `IDLE` | `:238` (`waitForRequests, 40`) | 5 | **40** |
| `GATHERING_REQUIRED_MATERIALS` → `IDLE` | `:242` (`TICKS_SECOND`) | 5 | **20** |
| `INVENTORY_FULL` → `afterDump` | `:226` (`dumpInventory, 20`) | 5 | **20** |
| `IDLE` → entrée du métier | `:164` (20) / `:186` (10) / `:169` (1) | 1 partout | **20 / 10 / 1** |

`GatherTrade::entry_rate` porte les trois valeurs avec leurs lignes ; le taux de
`waitForRequests` a sa constante nommée (`WAIT_FOR_REQUESTS_DELAY`).

### 4.14 Bûcheron — `isInArea` gonfle la boîte d'un bloc

`api/util/BlockPosUtil.java:1189-1236` :

```java
return location.getX() >= x1 - 1 && location.getX() <= x2 + 1
    && location.getY() >= y1 - 1 && location.getY() <= y2 + 1
    && location.getZ() >= z1 - 1 && location.getZ() <= z2 + 1;
```

La zone de restriction du bûcheron est donc **élargie d'un bloc sur chaque axe**, et
`chopTree` (`:500-505`) ne jette que ce qui est franchement dehors.

**Avant** : `(x0..=x1).contains(&pos.x)` — bornes incluses, sans marge. Un arbre à un bloc
de la boîte du joueur était abandonné. **Après** : la comparaison Java, marge comprise.
Le test `a_tree_location_inside_the_box_counts_and_one_outside_does_not` attendait
`!in_area(…, 11, …)` pour une boîte 0..10 : c'était **le test** qui était faux, il est
corrigé et cite `:1232-1234` ; `a_tree_outside_the_restriction_is_dropped` a dû rétrécir
sa boîte d'un bloc pour que l'arbre soit réellement dehors.

### 4.15 Citations corrigées (numéros de ligne)

| Rust | Avant | Après | Pourquoi |
| --- | --- | --- | --- |
| `facts.rs` `NodeStatus` | `:377`, `:379`, `:381` | `:378`, `:380`, `:382` | les trois lignes d'avant sont les **commentaires** au-dessus des valeurs |
| `miner.rs` `depth_limit` | `:208` | `:209` | `:208` est l'accolade, le `return` est en 209 |
| `lumberjack.rs` `chop_tree` | `:874` | supprimée | `:874` est `return false` de `plantSapling`, pas une sortie d'état |
| `miner.rs` `register` | `:207-214` | `:275-282` | `:207-214` est `startWorkingAtOwnBuilding` |
| `mod.rs` `register_handover` | `:828-832` pour deux états | `:828-832` pour `LOAD_STRUCTURE` seul | la ligne ne dit qu'une chose |

---

## 5. Divergences gardées, et pourquoi

### 5.1 La spirale ne recule pas
`nextValidCell` (`EntityAIWorkFarmer.java:477-480`) compare `setCell(...) == getLargestCell()` :
un appel de plus déborde un `int` en silence, et panique en Rust debug. Le port compare
`>=` et sature (`farmer.rs`, doc de `next_valid_cell`). Un champ déjà parcouru répond
`None`. **Gardé** : c'est la seule façon de ne pas paniquer sur une donnée d'appelant,
et le cas ne se présente pas dans un cycle Java (le champ est réinitialisé par
`setWorkingOffset(null)`).

### 5.2 Le vocabulaire de blocs ne sait pas exprimer un tag
`GatherBlock`/`GatherBlocks` remplacent les tags (`BlockTags.DIRT`, `LEAVES`, `LOGS`,
`SAPLINGS`, `CompatibilityManager.isOre`) par seize valeurs. Conséquence déjà écrite dans
`MANQUANT.md` §2 : `isRightFarmLandForCrop` (`:643-653`) ne distingue pas la farmland d'un
`ItemCrop` de `Blocks.FARMLAND`. **Gardé**, la fusion demande `src/ai/facts.rs`.

### 5.3 Le compost d'une culture non mûre : un tick d'écart
`findHarvestableSurface` (`:804-856`) consomme un compost, fait pousser la culture
(`growCrops`), relit le bloc et le récolte **dans le même appel** si elle est mûre. Le port
ne peut pas faire pousser un bloc depuis une décision : il rend
`HarvestSurface::NeedsCompost` et l'appelant s'en charge ; la cellule est traitée au tour
suivant. **Gardé**, documenté dans l'en-tête du module.

### 5.4 Les trois recherches et les tirages sont des faits
`walkToTree` (`:409-424`), `PathJobFindWater` (`:389-402`), `getWorkingPosition`
(`:931-1014`), et les quatre tirages (`:346`, `:429`, `:490`, `:592`) ne sont pas portés :
le module porte les décisions prises **à partir** de leurs réponses. C'est `MANQUANT.md`
§4 et §5, et c'est ce qui rend les 90 tests possibles.

### 5.5 La moitié « structure » du mineur, et la moitié « craft »
Elles appartiennent à `crate::ai::builder` et à `crate::ai` (crafting) : le port les nomme
(`GatherRefusal::StructureTableOwned`, `CraftingNotPorted`) plutôt que de les rejouer.
Voir `MANQUANT.md` §7.

### 5.6 `secureBlock` : le délai de 1 tick
`:766-771` ne met `setDelay(1)` que si `mineBlock` échoue ; le port le met dès qu'un bloc
doit être sécurisé, parce qu'une décision ne peut pas demander si le minage a réussi. La
**branche** (on rend l'état, on réessaie) est la même ; seul le délai est plus court.
Commenté sur place.

### 5.7 `getNodeMiningPosition` : `signum` suppose des ancres adjacentes
`:967-977` fait `ladder + vector * 6` avec `vector = ladder − cobble` ; le port fait
`ladder + signum(3 * vector) * 6`. Égal tant que l'échelle et le cobble sont adjacents
(c'est ce que `BuildingMiner` pose). Si les faits n'ont pas de nœud ou pas d'ancres, Java
rend `blockToMine` et le port rend `None` : la fonction n'a pas ce paramètre.

### 5.8 `executeNodeMining` : la récursion devient un tick
`:671-677` : sans niveau courant, Java en choisit un et **se rappelle**. Le port note
`level_picked` et répond `stay`, parce que la profondeur du niveau est une donnée que
l'appelant doit rafraîchir. Un tick d'écart, une fois par niveau.

### 5.9 `findHoeableSurface` : plus étroit que Java, à cause du vocabulaire
`:382` accepte le tag `DIRT`, une `MinecoloniesFarmland` et un `FarmBlock`, puis `:383`
exclut la farmland « correcte pour la graine ». Les lignes `:396-411` (test `HOE_TILL`)
sont **inatteignables** : après `:383`, `!isRightFarmLandForCrop` est toujours vrai, donc
`:398` rend la position. Le port, lui, n'accepte que `Dirt`. Conséquence : une
`MinecoloniesFarmland` que Java bêcherait n'est pas bêchée ici (elle est indistinguable de
`Blocks.FARMLAND` dans `GatherBlock`). **Gardé**, c'est le §2 de `MANQUANT`.

### 5.10 Le compteur d'hameçon coincé démarre à 0
`EntityAIWorkFisherman.java:158` : `private int stuckCounter = 3;`. `GatherMemory::default`
le met à 0 : un `GatherScene` neuf demande trois réponses « coincé » de plus avant de
rentrer la ligne. Déjà écrit dans l'en-tête de `fisherman.rs` ; `GatherAi` ne possède pas
la mémoire initiale du métier.

### 5.11 Les mutations du module et des faits restent à l'appelant
`minerWorkingLocation`, `currentStandingPosition`, `blockToMine` (`:282`), les six
`incrementActionsDone` de l'arbre dynamique (`:580-583`), `setActiveNode`/`setStatus`
(`:736-739`), `job.setWater`/`removeFromPonds`, `plantSapling`'s `setBlockFromInventory`,
`building.setCell`/`setWorkingOffset`, `setSpawnPoint` (`isOnSapling`, `:545-552`, la
donnée existe mais aucune décision ne la lit). Ce sont des écritures ; le module rend la
décision et la mémoire qui les décrit.

### 5.12 `getToWater` ne teste pas `lastPathResult != null`
`:295` : `lastPathResult != null && lastPathResult.pondState == SUBOPTIMAL`. Le port lit
`trade.pond_state`, dont la valeur par défaut est `Invalid` : pour un pêcheur sans résultat
précédent, Java ne déclenche rien et le port non plus.

### 5.13 Une extension qui n'est pas un `FarmField`
`:284-288` (avertissement + `IDLE`) n'est pas exprimable : `FarmerFacts::field` est un
`Option<FieldFacts>`, sans variante « extension inconnue ». Non porté, non inventé.

---

## 6. Prémisses de la consigne

**a. « `EntityAIWorkMiner.java` » n'existe pas.** Le mineur est `EntityAIStructureMiner`
(`:64`), une IA de structure. Conséquence : trois de ses états appartiennent à la table de
structure, et son `MINE_BLOCK` est une **surcharge** de `doMining` (`:258`), ce qui justifie
de le garder ici.

**b. Les chemins `core/entity/ai/basic/` et `core/entity/ai/goals/` n'existent pas.**
Les classes sont dans `core/entity/ai/workers/` (`AbstractEntityAIBasic.java`,
`AbstractAISkeleton.java`, `AbstractEntityAIStructure*.java`) et `workers/production/`.
Les citations du module utilisent les vrais chemins (vérifié : les 20 fichiers cités
existent).

**c. « L'ordre de ramassage » n'est pas dans `AbstractEntityAIInteract`.** Le ramassage
est `getItemsForPickUp` (`AbstractEntityAIInteract.java:465`), `gatherItems` (`:396`) et
`resetGatheringItems` (`:454`), hérités de `AbstractEntityAIInteract` mais **pilotés** par
`gathering` (`EntityAIWorkLumberjack.java:981-996`) et `gathering2` (`:326-354`) ; l'ordre
observé est : objets au sol d'abord, puis recherche. Le module le reproduit tel quel, et
`fillItemsList` (le rayon de recherche 5×2, `:877-892`) est un fait (le nombre d'objets au
sol).

**d. `src/ai_work_08` réutilise déjà cette table** : ce n'est pas un dossier neuf, et mes
corrections de couture changent ses taux, pas son API. Voir §8.

---

## 7. Ce que je n'ai pas pu vérifier

1. **Que ça compile et que les 90 tests passent.** Interdiction de compiler dans cette
   session ; `port-check ai_gather` est à lancer par l'orchestrateur. Rien ici ne prétend
   le contraire.
2. **La sémantique vanilla de `BlockState.isSolid()`** (`EntityAIStructureMiner.java:352`,
   `:366`, `:1060`) : le port la remplace par `blocks_motion()`. Aucune source Minecraft
   n'est dans l'arbre, donc je ne peux pas dire si les deux diffèrent sur un bloc donné
   (un fluide, une plante). C'est une approximation nommée, pas vérifiée.
3. **`CompatibilityManager.isOre` et `isLuckyBlock`** : listes de compatibilité du mod
   (config + autres mods). `GatherBlock::Ore` est une classification fournie par
   l'appelant ; je n'ai pas vérifié ce que la vraie liste contient.
4. **`Tree.java` et `MineNode.java` au-delà des accesseurs cités.** Je n'ai pas relu
   `findLogs`/`addAndSearch` (les files elles-mêmes ne sont pas portées, `MANQUANT.md` §6).
5. **La table de structure** (`crate::ai::builder`) : hors dossier, non auditée. Je me suis
   contenté de vérifier les deux lignes du mineur qui la concernent (`:828-832`,
   `:178`/`:275-282`).
6. **Le comportement en jeu** : rien n'a été exécuté, ni ici ni sur l'hôte.

---

## 8. Hors de mon dossier (à traiter par qui les possède)

1. **`src/ai_work_08`** réutilise `GatherAi`, `GatherState`, `GatherTrade`,
   `GatherRefusal`, `farmer::MAX_BLOCKS_MINED`, `fisherman::MAX_FISHES_IN_INV` et les deux
   `register`. Aucune signature publique n'a changé **sauf** `mod::dump_due`, qui prend
   maintenant l'état courant — `ai_work_08/cycle.rs` a sa propre copie, il n'appelle pas la
   mienne. Ses tests `the_farmer_keeps_the_machine_it_already_had` et
   `the_fisherman_walks_to_its_hut_then_prepares_just_like_java` tickent cette machine :
   le premier tick de chaque transition reste immédiat (le compte à rebours ne s'arme
   qu'après un tir), donc les taux corrigés ne les changent pas — mais c'est à confirmer
   par la compilation.
2. **`src/ai_work_09/plantation_specific`** a déjà eu son audit : je ne l'ai pas rouvert.
   Les divergences que j'ai corrigées et qui pourraient le concerner sont celles du
   **fermier** (compost §4.6, `tryToPlant` §4.7, scarecrow §4.8) si ce module réutilise
   `farmer::*` ; il ne le fait pas d'après le grep (`ai_work_09` a son propre `WorkState`
   et ses propres fonctions), mais un test qui y rejouerait un cycle de fermier serait à
   revoir.
3. **`src/ai_work_07/mod.rs:536-549`** réécrit `at_hut`/`has_not_delayed` « plutôt que de
   réutiliser `crate::ai_gather` » : duplication assumée par son auteur, hors dossier.
4. **`src/util/worker.rs:12`** cite `ai_gather/miner.rs:138` pour `last_ladder` : la ligne
   est toujours la bonne (138).
5. **`src/ui_window_09/plot.rs:606`** compare `MAX_RANGE` à `farmer::MAX_RANGE` (20) :
   inchangé.
6. **`src/ai_work_08/state.rs:12-13`** présente `FARMER_*` et `FISHERMAN_*` comme
   appartenant à `crate::ai_gather::GatherState` : c'est vrai, et mes corrections ne
   touchent pas l'énum.
