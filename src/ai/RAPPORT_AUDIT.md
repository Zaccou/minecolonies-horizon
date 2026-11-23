# RAPPORT D'AUDIT — `src/ai` contre les sources Java

Relecture de fidélité de `state.rs` (la machine), `worker.rs` (la table de base),
`builder.rs` et `composter.rs` (les deux métiers), `facts.rs` (les faits) et `tests.rs`,
contre `minecolonies-src`. **Rien de neuf n'a été porté.** Le but était de retrouver, dans le
Java, la règle que chaque commentaire du Rust prétend suivre, puis de corriger là où le Java
la contredit.

Cinq corrections de **comportement** (D1 à D5 — D1 n'est qu'un ordre de tableau) et
une trentaine de **références** corrigées (§5). Six divergences assumées sont conservées et
argumentées (§4). La compilation et les tests n'ont pas été lancés (§7).

---

## 1. Méthode

Pour chaque règle, dans cet ordre :

1. ouvrir le `fichier.java:ligne` cité par le Rust ;
2. **re-dériver la règle depuis le Java avant de relire le Rust** — la borne, l'ordre des
   conditions, la constante, le cas vide ;
3. comparer, et ne corriger le Rust que là où une ligne Java le contredit ;
4. quand un test échouait parce que son attente était fausse, corriger **le test** et citer la
   ligne qui tranche.

Périmètre : `src/ai` uniquement, à une exception près, imposée par le compilateur et autorisée :
deux lignes de motif dans `src/structures/terrain.rs` (voir D4). Aucun autre fichier n'a été
touché, et aucune autre ligne de ce fichier-là.

Deux vérifications mécaniques en plus de la lecture :

- un script relit **chaque** `fichier.java:ligne` du module, résout les continuations
  `` `:NNN` `` contre le dernier `.java` nommé, et signale ce qui sort des bornes du fichier
  (c'est ce qui a révélé les erreurs de §5) ;
- un second script extrait chaque identifiant en `camelCase` cité entre accents graves et
  cherche s'il existe **quelque part** dans l'arbre Java ou dans le SDK. Un seul nom inventé
  en est sorti : `AbstractEntityAIBasic.whenException`, qui n'existe pas (c'est `onException`).

Fichiers Java lus en entier ou par méthode : `AbstractAISkeleton` (174 l.),
`AbstractEntityAIBasic` (1 925 l.), `AbstractEntityAIInteract`, `AbstractEntityAIStructure`
(1 168 l.), `AbstractEntityAIStructureWithWorkOrder` (545 l.), `EntityAIStructureBuilder`,
`EntityAIWorkComposter` (409 l.), `AIWorkerState` (712 l.), `BasicStateMachine` (311 l.),
`TickRateStateMachine` (145 l.), `TickingTransition`, `TickRateConstants`, `AITarget`,
`AIEventTarget`, `AIBlockingEventType`, `JobStatus`, `CitizenConstants`, `Constants`,
`ItemStackUtils.verifyEquipmentLevel`, `AbstractBuilding` (`hasCitizenCompletedRequests*`),
`BuildingStructureHandler`, `EntityUtils.isLivingAtSite`.

### Une prémisse du brief qui est fausse

Le brief situe les sources dans **`core/entity/ai/basic/`**. Ce paquet **n'existe pas** :
`find src/main/java -type d -name basic` rend **0** résultat (les seuls dossiers `basic` du
dépôt sont des blueprints de murs et de routes, sous `src/main/resources`). La machine d'états
et le tick sont dans `core/entity/ai/workers/` (`AbstractAISkeleton`, `AbstractEntityAIBasic`,
`CitizenAI`) et dans `api/entity/ai/statemachine/`. Idem pour
« `api/entity/ai/` (… les priorités) » : **il n'y a pas de table de priorités** dans le Java.
La priorité *est* l'ordre d'enregistrement dans quatre passes plus la cadence de chaque cible,
ce que `state.rs` et `worker.rs` portent déjà. C'était déjà écrit dans `RAPPORT.md` §5.5 ; la
relecture le confirme, ligne par ligne.

---

## 2. Tableau de fidélité

Verdicts : **fidèle** (le Rust fait ce que le Java fait), **divergent-corrigé**,
**absent** (la règle Java n'est pas portée), **partiel** (portée, mais une branche manque ou
est approchée par un fait).

### 2.1 La machine (`state.rs`)

| # | Règle | Rust | Java | Verdict |
| ---: | --- | --- | --- | --- |
| 1 | Ordre d'une passe | `Blocking::ORDER` = AI_BLOCKING, EVENT, STATE_BLOCKING | `TickRateStateMachine.java:75-97` | fidèle |
| 2 | Premier tir gagnant | `Machine::tick` retourne au premier `Some` | `:73-105` | fidèle |
| 3 | Quatre listes puis l'état courant | `tick` : 3 passes + `list(state)` | `:99-105` | fidèle |
| 4 | `null` ne gagne pas | `Action::Fixed(None)` / `Run → None` → `?` rend `None` | `BasicStateMachine.java:199-246` | fidèle |
| 5 | Auto-transition arrête le tick | `if to == from → Some(fired)` | `:220`, `:242-243` | fidèle |
| 6 | Trappe d'état → `reset()` | `can_leave` + `MissingTransition` + état = init | `:220-231` | fidèle |
| 7 | **Trappe → `onException` (pause + timer doublé)** | **absent : `JobAi::on_exception` existait mais n'était jamais appelé** | `:220-229` + `AbstractEntityAIBasic.java:353-390` | **divergent-corrigé (D2)** |
| 8 | `reset()` ne touche pas les compteurs | `reset` ne change que `state` | `:274-278` | fidèle |
| 9 | Bornage du `tickRate` | `clamp_tick_rate` 1..12 000 | `TickingTransition.java:49-50`, `:77-78` | fidèle |
| 10 | Décompte | `count_down` : décrémente, ≤ 0 ⇒ dû, recharge `tick_rate` | `TickRateStateMachine.java:118-125`, `:123` | fidèle (vérifié cas par cas : 0, positif, négatif) |
| 11 | Recharge avant la condition | `count_down` puis `condition` | `:114-125` | fidèle |
| 12 | `executedTransition` posé avant la condition | `self.executed = Some(index)` avant `holds` | `:124` | fidèle |
| 13 | `setCurrentDelay` sur la dernière transition exécutée | `set_current_delay` | `:140-144` | fidèle |
| 14 | Groupe inséré en tête | `add_group` → `insert(0, …)` | `BasicStateMachine.java:112-132` | fidèle |
| 15 | `tickOffsetVariant` | non appliqué (tous à 0) | `TickingTransition.java:29-30`, `:52-59` | **divergent, gardé (K1)** |
| 16 | `slownessFactor` | fixe 1.0 | `TickRateStateMachine.java:19`, `:123` | **divergent, gardé (K2)** |
| 17 | `setTickRate` sans borne | plancher à 1 | `:134-138` | **divergent, gardé (K3)** |
| 18 | `AIWorkerState` : 18 états + `isOkayToEat` | `WorkerState` | `AIWorkerState.java:15…433` | fidèle (18/18 vérifiés, drapeau par drapeau) |
| 19 | **`ALL` dans l'ordre de déclaration** | `PickUp` après `GatheringRequiredMaterials` | `:141` avant `:310` | **divergent-corrigé (D1)** |

### 2.2 La table de base (`worker.rs`)

| # | Règle | Rust | Java | Verdict |
| ---: | --- | --- | --- | --- |
| 20 | Quatorze cibles, ordre Java | `register_base` | `AbstractEntityAIBasic.java:200-260` | fidèle (14 lignes vérifiées une à une) |
| 21 | Cadences 1/1/20/5/100/20/20/200/40/20/20/20/10/20 | idem | `:204…259` | fidèle |
| 22 | Répartition par passe | AI_BLOCKING 204/211/218/232/236/259 ; STATE_BLOCKING 225/247 | idem | fidèle (ordre **intra-passe** inclus) |
| 23 | `initSafetyChecks` | `init_safety_checks` | `:446-465` | fidèle (l'effet `setJob(null)` est écarté, K8) |
| 24 | `updateVisualState` rend `null` | `Action::Run(|_,_| None)` | `:472-479` | fidèle |
| 25 | `waitingForSomething` | `is_delayed` + `waiting_for_something` | `:497-517` | partiel (K6 : `getTickRate()` remplacé par la constante) |
| 26 | `inventoryNeedsDump` (4 conditions + Deliveryman) | `inventory_needs_dump` | `:409-416` | fidèle |
| 27 | `dumpInventory` (5 branches) | `dump_inventory` | `:1157-1206` | fidèle |
| 28 | `dumpOneMoreSlot` (saut de vides, 2 tirages, `slotAt++`) | `dump_one_more_slot` | `:1229-1294` | fidèle |
| 29 | `afterDump` (paused → PAUSED, sinon IDLE) | `after_dump` | `:1213-1222` | fidèle (l'`onCleanUp` est un effet, K8) |
| 30 | `checkIfNeedsItem` de base (sync seulement) | `base_check_if_needs_item` | `:267-272` | fidèle |
| 31 | `cleanAsync` → toujours `false` | `clean_async` | `:703-716` | fidèle |
| 32 | `waitForRequests`/`lookForRequests` | `wait_for_requests`, `look_for_requests` | `:534-643` | fidèle (toutes les sorties) |
| 33 | `getNeededItem` + `getStateAfterPickUp` | `get_needed_item` | `:282-326` | fidèle |
| 34 | `shouldRestart`/`restart` | `should_restart`, `restart` | `:1877-1894` | fidèle |
| 35 | `isStartingPaused` | `is_starting_paused` | `:1841-1844` | fidèle |
| 36 | `bePaused` | `be_paused` | `:1851-1870` | fidèle (rend `null` dans les deux branches) |
| 37 | `canGoIdle` de base = `false` | `IdleRule::Never` | `:1921-1924` | fidèle |
| 38 | **`checkForToolOrWeapon` : la marche précède le coffre** | `Took` dès que `container_has_tool`, sans être arrivé | `:1094` (`!walkToBuilding() \|\| !retrieveToolInHut(...)`) | **divergent-corrigé (D3)** |
| 39 | `getMostEfficientTool` (le moins surqualifié) | `best_tool_slot` | `:1405-1433` | fidèle |
| 40 | `verifyEquipmentLevel` | `effective >= required && effective <= max` | `ItemStackUtils.java:264-271` | fidèle |
| 41 | Les deux courbes de compétence | `effective_skill_level`, `inverted_…` | `:682-696` | fidèle |
| 42 | `hasNotDelayed` | `has_not_delayed` | `:1441-1451` | fidèle |
| 43 | `setDelay` | `set_delay` | `:397-400` | fidèle |
| 44 | `onException` (production vs dev) | `on_exception` garde la branche production | `:357-363` | partiel, documenté |

### 2.3 Le composteur (`composter.rs`)

| # | Règle | Rust | Java | Verdict |
| ---: | --- | --- | --- | --- |
| 45 | Six cibles, ordre et cadences 20/1/20/1/10/10 | `register` | `EntityAIWorkComposter.java:95-102` | fidèle |
| 46 | `AbstractEntityAIInteract` n'ajoute rien | (rien) | `:107-113` (« no new targets for now ») | fidèle |
| 47 | `decideWhatToDo` : récolte avant remplissage | `decide_what_to_do` | `:215-244` | fidèle |
| 48 | `setDelay(DECIDE_DELAY)` dans les trois branches | posé une fois avant le `match` | `:224`, `:237`, `:243` | fidèle |
| 49 | `getMaterials` (5 sorties) | `get_materials` | `:139-196` | fidèle, une variante morte (`Took`, jamais produite) |
| 50 | `fillBarrels` (main vide + rien à porter → GET_MATERIALS) | `fill_barrels` | `:252-294` | fidèle |
| 51 | `harvestBarrels` + `incrementActionsDone` | `harvest_barrels` | `:301-351` | fidèle |
| 52 | `getLootMultiplier` | `loot_multiplier` (tirage fourni) | `:359-378` | fidèle |
| 53 | `accelerateBarrels` = `(lvl/10)*2` | `barrel_acceleration_ticks` | `:111` | fidèle (nombre seul, `MANQUANT.md` §4) |
| 54 | `complain` (12000 ticks) | `complain` | `:390-402` | fidèle |
| 55 | `getActionsDoneUntilDumping() == 1` | `JobProfile::COMPOSTER` | `:380-384` | fidèle |
| 56 | Le baril de `currentTarget` doit être un `TileEntityBarrel` | `blocks.at(target) != Barrel && !barrels_include` | `:275`, `:309` | partiel (K5) |

### 2.4 Le builder (`builder.rs`)

| # | Règle | Rust | Java | Verdict |
| ---: | --- | --- | --- | --- |
| 57 | Neuf cibles, ordre et cadences 1/5/1/10/10/20/5/5/5 | `register` | `AbstractEntityAIStructure.java:166-200` | fidèle |
| 58 | `checkIfCanceled` (2 disjonctions + chunk) | `check_if_canceled` | `WithWorkOrder.java:479-497` | fidèle |
| 59 | `loadRequirements` (5 sorties) | `load_requirements` | `:113-171` | fidèle, sauf la branche « colonie sans bâtiment » (:136-143), partiel |
| 60 | `afterStructureLoading()` = START_BUILDING | `StartBuilding` | `:306-309` | fidèle |
| 61 | `startBuilding` | `start_building` | `:292-299` | fidèle |
| 62 | `startWorkingAtOwnBuilding` (override builder) | `start_working` | `EntityAIStructureBuilder.java:144-161` | fidèle |
| 63 | `structureStep` : 5 gardes puis 6 résultats | `step_outcome` + `structure_step` | `:334-535` | fidèle (chaque `return` apparié) |
| 64 | `doMining` : 7 sorties | `mining_decision` + `do_mining` | `:704-739` | fidèle sauf le test fluide (D4) |
| 65 | **`doMining` ne court-circuite que l'eau** | `is_fluid()` sautait aussi la lave | `:717` (`== Blocks.WATER`) | **divergent-corrigé (D4)** |
| 66 | `pickUpMaterial` (5 sorties) | `pick_up_material` | `:221-268` | fidèle |
| 67 | `completeBuild` | `complete_build` | `:275-282` | fidèle |
| 68 | `isThereAStructureToBuild` (3 conditions) | `is_there_a_structure` | `:1055-1062` | fidèle |
| 69 | Les trois tableaux d'étapes + les comptes annoncés 2/5/6 | `Stages` | `:762-786` | fidèle (2/2, 6 annoncés 5, 8 annoncés 6) |
| 70 | `nextStage` = `++stage < length` | `Stages::next` | `BuildingStructureHandler.java:144-147` | fidèle |
| 71 | `allowReplace` = stage ≠ null ≠ CLEAR | `Stages::is_work` | `:317` | fidèle |
| 72 | `checkForWorkOrder` (3 sorties) | `check_for_work_order` | `EntityAIStructureBuilder.java:96-123` | fidèle |
| 73 | `isAfterDumpPickupAllowed` = `!checkForWorkOrder()` | `AfterDumpPickup::WithoutWorkOrder` | `:137-141` | partiel (la branche « bâtiment disparu » n'est pas distinguée) |
| 74 | `afterDump` = PICK_UP, `afterRequestPickUp` = INVENTORY_FULL | `JobProfile::BUILDER` | `:202-205`, `:195-199` | fidèle |
| 75 | `canGoIdle` = `!building.hasWorkOrder()` | `IdleRule::WithoutWorkOrder` | `:336-339` | fidèle |
| 76 | `ACTIONS_UNTIL_DUMP = 4096` | idem | `:50` | fidèle |
| 77 | **`checkIfNeedsItem` (override) lit TOUTES les requêtes finies** | lisait `completed_sync` | `WithWorkOrder.java:225` + `AbstractBuilding.java:1559-1562` | **divergent-corrigé (D5)** |

### 2.5 Les faits (`facts.rs`)

| # | Règle | Rust | Java | Verdict |
| ---: | --- | --- | --- | --- |
| 78 | `isLivingAtSite` = distance² **strictement** < range² | `Pos::is_living_at_site` | `EntityUtils.java:301-305` | fidèle |
| 79 | `getDistance2D` (ignore Y) | `dist_2d` | `BlockPosUtil` | fidèle |
| 80 | Les blocs que les règles distinguent | `Block` | `Blocks.AIR/BEDROCK/WATER`, `TileEntityBarrel` | corrigé (D4) |
| 81 | « Absent » ≠ « non chargé » | `Blocks::at` / `mark_unloaded` / `is_loaded` | `WorldUtil.isBlockLoaded` | fidèle |
| 82 | L'inventaire, le bâtiment, les barils, le work order | structs de faits | `AbstractEntityAIBasic`, `TileEntityBarrel`, `IBuilderWorkOrder` | fidèle (chaque champ nomme son appel) |
| 83 | Les deux tirages au hasard | `WorkerFacts::coin`, `::roll` | `:1260`, `:1264` | fidèle (assumé, `MANQUANT.md` §1) |

### 2.6 Les refus nommés

Les 20 `Refusal` sont un ajout du port : Java n'a pas de type « pourquoi je n'avance pas », il
a des `return getState()` dispersés. Chacune a été recorrigée contre la branche qu'elle nomme.
Les 20 lignes citées par `Refusal::java()` ont été vérifiées une par une : **toutes** tombent
sur la branche annoncée. Une seule a changé de producteur : `checkForToolOrWeapon` refuse
maintenant `Navigating` (« pas encore arrivé ») au lieu de `ToolMissing` quand la distance est la
raison (D3), et la doc de la variante dit qu'elle a deux producteurs.

Un point discutable que je laisse tel quel : `builder::check_if_canceled` mappe un chunk non
chargé sur `Refusal::NotArrived` (le repli `Some(CancelReason::ChunkUnloaded) | None =>
Refusal::NotArrived`). Java distingue les deux (`:496` n'est pas `:482`) ; une variante
`ChunkUnloaded` serait plus juste, mais elle demanderait de nommer une raison qui n'a pas de
`return` propre dans le Java (c'est la valeur de retour de `checkIfCanceled`, pas une branche).

---

## 3. Divergences corrigées, avant → après

### D1 — `WorkerState::ALL` n'était pas dans l'ordre de déclaration

Le commentaire disait « in `AIWorkerState`'s declaration order » ; l'ordre était
`… PAUSED, GATHERING_REQUIRED_MATERIALS, PICK_UP …` alors que le Java déclare `PICK_UP` à
`:141` et `GATHERING_REQUIRED_MATERIALS` à `:310`.

```rust
// avant
WorkerState::Paused,
WorkerState::GatheringRequiredMaterials,
WorkerState::PickUp,
// après
WorkerState::Paused,
WorkerState::PickUp,
WorkerState::GatheringRequiredMaterials,
```

Source : `api/entity/ai/statemachine/states/AIWorkerState.java:63` (PAUSED), `:141` (PICK_UP),
`:310` (GATHERING_REQUIRED_MATERIALS). Sans effet sur les décisions (le tableau ne sert qu'à
l'énumération des tests), mais le commentaire mentait. Un test épingle désormais l'ordre.

### D2 — une trappe ne déclenchait pas la pause Java

`JobAi::on_exception` portait `AbstractEntityAIBasic.onException` — `delay =
EXCEPTION_TIMEOUT × exceptionTimer`, `setCurrentDelay(idem)`, puis `exceptionTimer *= 2` —
mais **rien ne l'appelait**. `Machine::step` se contentait de mémoriser `MissingTransition` et
de revenir à l'état initial. Conséquence mesurable : un AI dont la table n'a pas de sortie pour
l'état atteint se re-trappait **à chaque tick**, alors que Java le met en pause pour 100 ticks,
puis 200, puis 400.

```rust
// avant — JobAi::tick
let fired = self.machine.tick(scene);
Outcome { … }
// après
let fired = self.machine.tick(scene);
if matches!(fired, Some(trace) if trace.reset) {
    self.on_exception(scene);
}
```

Source : `BasicStateMachine.java:220-229` (onException **puis** reset) et
`AbstractEntityAIBasic.java:357-363` (`setDelay` + `setCurrentDelay` + `exceptionTimer *= 2`).
C'est bien `onException` **avant** le reset en Java, et c'est bien la même transition
(`executedTransition`) qui reçoit `setCurrentDelay`, donc l'ordre du port (reset dans `step`,
pause dans `tick`) reproduit le même effet : l'état revient à `INIT` et **la règle qui a mené à
la trappe** attend son timeout.

Un effet de bord voulu : `JobAi::tick` ne peut plus être « silencieux » sur une trappe. Test
ajouté : `a_trap_pauses_the_ai_and_doubles_the_timer_as_java_does`.

### D3 — le coffre à outils était consulté à distance

```java
// AbstractEntityAIBasic.java:1094
return !walkToBuilding() || !retrieveToolInHut(toolType, minimalLevel);
```

Java **ne consulte le coffre que si `walkToBuilding()` est vrai** (`||` court-circuite). Le
port sautait la marche : `container_has_tool` suffisait à répondre `Took`.

```rust
// avant
if scene.facts.building.container_has_tool {
    return ToolCheck::Took;
}
// après
let at_hut = scene.facts.worker.at
    .is_living_at_site(scene.facts.building.position, WOKR_IN_BUILDING_DIST);
if at_hut && scene.facts.building.container_has_tool {
    return ToolCheck::Took;
}
…
scene.refuse(if at_hut { Refusal::ToolMissing } else { Refusal::Navigating });
```

Source : `:1094` (`!walkToBuilding() || !retrieveToolInHut(…)`), `:757-766` (`walkToBuilding`),
`:1000` (`delay = 0`). Test étendu : un ouvrier à 200 blocs de sa hutte avec un outil au coffre
répond désormais `Asked` + `Navigating`, pas `Took`.

### D4 — `doMining` sautait la lave

```java
// AbstractEntityAIStructure.java:716-720
if (worldState.getBlock() instanceof AirBlock || worldState.getBlock() == Blocks.WATER) {
    return BUILDING_STEP;
}
```

Java ne court-circuite que l'air et **le bloc d'eau**. Le port utilisait `is_fluid()`, qui
couvrait aussi la lave : un builder aurait traité un bloc de lave comme « déjà parti » au lieu
de le miner.

```rust
// avant
if … needs_no_mining() || … .is_fluid() { AlreadyGone }
// après
if … needs_no_mining() || … .is_water() { AlreadyGone }
```

`facts::Block` gagne donc une variante : `Water` (`Blocks.WATER`) distincte de `Fluid` (toute
autre fluide, donc la lave). `is_fluid()` reste « n'importe quelle fluide » pour les appelants
qui posent cette question-là ; `is_water()` répond au test Java. Test ajouté :
`water_and_lava_are_two_answers_because_java_names_two`.

**Conséquence hors du module, et c'est la seule.** Le partage casse deux `match` **exhaustifs**
sur `Block` dans `src/structures/terrain.rs` (`:159`, `:189`) : le compilateur réclame un bras
pour `Water`. Les deux bras concernés traitaient déjà `Block::Fluid`, et `Water` était dans
`Fluid` avant le partage — donc aucune sémantique ne change, il n'y a qu'un motif à élargir :

```rust
// :161, à l'intérieur du bras « Empty, or water the `CLEAR_WATER` stage pumps out. »
- Block::Air | Block::Fluid => {}
+ Block::Air | Block::Water | Block::Fluid => {}
// :191, à l'intérieur du bras « Nothing bears: `BUILD_SOLID` fills the column first. »
- Block::Air | Block::Fluid => {
+ Block::Air | Block::Water | Block::Fluid => {
```

Deux lignes de motif, aucun autre changement dans ce fichier, aucun commentaire réécrit. C'est
l'unique fois où l'audit a écrit hors de `src/ai`, sur instruction explicite : `Block` est le
type partagé, et une variante ajoutée dans `facts.rs` oblige les `match` exhaustifs d'en face à
la nommer. Un `match` avec `_ =>` n'aurait rien cassé — c'est justement ce que ces deux-là
n'avaient pas, et c'est ce qui rend le partage visible plutôt que silencieux.

### D5 — l'override `checkIfNeedsItem` du builder lisait le mauvais compteur

```java
// AbstractEntityAIStructureWithWorkOrder.java:225
if (building.hasWorkOrder() && building.getNeededResources().isEmpty()
    && !building.hasCitizenCompletedRequests(worker.getCitizenData()) && !recalculated && (…))
```

`hasCitizenCompletedRequests` (`AbstractBuilding.java:1559-1562`) compte **toutes** les requêtes
finies, async comprises. Le port testait `completed_sync`, qui est la question de la règle de
base (`:271` → `hasCitizenCompletedRequestsToPickup`, `:1565-1579`). La différence est
observable : une requête **async** finie + une requête sync **ouverte** ⇒ Java ne rétrécit pas
la règle et le builder va en `NEEDS_ITEM` ; le port restait muet.

```rust
// avant
&& scene.facts.building.completed_sync == 0
// après
&& scene.facts.building.completed_requests == 0 // :225
```

Le test qui prétendait le contraire (`completed_sync = 1` « défait le rétrécissement ») était
**faux au regard du Java** : il est corrigé (il pose maintenant les deux compteurs) et complété
par le cas discriminant async-seul + sync ouvert.

---

## 4. Divergences gardées, et pourquoi

| # | Divergence | Pourquoi elle reste | Ce qu'elle coûte |
| ---: | --- | --- | --- |
| **K1** | `tickOffsetVariant` non appliqué : toutes les transitions démarrent à 0 (`TickingTransition.java:29-30`, `:52-59`) | C'est une statique **globale** : le premier tick d'une transition dépend du nombre de transitions construites avant elle dans le processus. Un test ne pourrait plus être reproductible, et deux exécutions du même scénario donneraient des traces différentes. Java ne s'en sert que pour étaler la charge sur 50 ticks. | Une paire à cadence égale **existe** : `checkIfNeedsItem` (`:232`) et `isStartingPaused` (`:259`), toutes deux à 20 dans la passe `AI_BLOCKING`. Quand leurs deux conditions sont vraies au même tick, le port prend la première enregistrée ; Java prend celle que `tickOffsetVariant` a rendue due en premier — c'est-à-dire, en pratique, celle qui a été construite dans le bon ordre modulo 20. Ce n'est pas une règle à retrouver : le choix de Java dépend de l'historique de construction du processus et n'est pas reproductible. Le port fixe le choix déterministe. Aucune famine : une condition fausse ne consomme pas le tick, donc la seconde cible est examinée juste après. |
| **K2** | `slownessFactor` figé à 1.0 (`TickRateStateMachine.java:19`, `:123`) | C'est un réglage de compensation de lag, modifié globalement par le serveur ; 1.0 est sa valeur par défaut. Le porter demanderait de le lire dans chaque `count_down`, sur un état global. | Un serveur qui tourne à 10 tps au lieu de 20 verrait en Java des cibles deux fois plus lentes qu'annoncé ; le port garde la cadence nominale. |
| **K3** | `Machine::set_tick_rate` plancher à 1 (`TickRateStateMachine.java:135-138` n'a **aucune** borne) | Une machine à `0` fait que `countdownTicksToUpdate(0)` ne décrémente rien : une transition dont le compteur est positif ne revient **jamais** due, l'AI se fige. Aucun appelant ne passe 0 (`AbstractAISkeleton` passe `ENTITY_AI_TICKRATE`). | Un appelant qui voudrait littéralement reproduire le gel Java ne le peut pas. Le plancher est documenté au-dessus de la méthode. |
| **K4** | `waitingForSomething` soustrait la constante `ENTITY_AI_TICKRATE`, pas `stateMachine.getTickRate()` (`:509`) | Une `Action` reçoit `(&mut F, S)` : elle n'a pas la machine. Faire passer le taux par les faits serait un fait inventé. | Ne diverge que si un appelant construit une machine à un taux ≠ 5. `JobAi` le fait toujours à 5, donc aucun écart réel aujourd'hui — mais c'est une dette. |
| **K5** | Le baril de `currentTarget` est accepté si `blocks.at(target) == Barrel` **ou** s'il figure dans `composter.barrels` (`:275`, `:309` exigent `instanceof TileEntityBarrel`) | Le fait « il y a un `TileEntityBarrel` ici » arrive par deux canaux (le bloc, ou la liste de la hutte) ; le second évite qu'une scène de test sans bloc ne devienne inutilisable. | Un baril détruit mais encore listé par la hutte serait travaillé au lieu d'être ignoré. Le repli est visible dans `barrels_include`. |
| **K6** | Les effets de monde sont écartés : `setJob(null)` (`:455`), `building.onCleanUp` (`:1218`), `triggerInteraction` (`:355`), `setVisibleStatus`, `setNameTag` (`:475`), `swing`/`hitBlockWithToolInHand`, XP, saturation, statistiques | Ce sont des écritures, pas des décisions ; le module ne lit ni n'écrit le monde (`MANQUANT.md` §2-6). | Un appelant doit jouer ces effets lui-même ; ils ne changent aucun état de la machine. |
| **K7** | `add_group` : `debug_assert!` là où Java lève une `RuntimeException` (`BasicStateMachine.java:113-118`) | C'est une erreur de programmation du module, pas une règle de jeu ; une assertion de debug suffit et ne peut pas tuer un tick en production. | En `release`, un groupe mal formé est accepté silencieusement. |

Deux divergences **partielles** que je n'ai pas corrigées faute de fait adéquat :

- `loadRequirements` (`WithWorkOrder.java:136-143`) renvoie `IDLE` quand la colonie ne connaît
  plus le bâtiment du work order. Le port, à cet endroit précis, tient l'état et compte sur
  `check_for_work_order` plus tard. Le fait `order_building_exists` existe déjà : la règle
  pourrait être ajoutée sans API neuve, mais elle doublerait un contrôle qui a lieu deux ticks
  plus loin.
- `isAfterDumpPickupAllowed` est `!checkForWorkOrder()`, et `checkForWorkOrder` est faux pour
  **trois** raisons (pas d'ordre, ordre nul, bâtiment disparu). `AfterDumpPickup::WithoutWorkOrder`
  n'en modélise qu'une (`work_order.is_none()`). Conséquence : un builder dont l'ordre pointe un
  bâtiment disparu ne fera pas de ramassage après vidage.

---

## 5. La campagne de références : ce que le script a trouvé

`RAPPORT.md` §4 annonçait « 151 références distinctes, 0 hors bornes ». C'est vrai **pour les
références pleinement qualifiées** (`X.java:NNN`), qui étaient bien toutes dans les bornes.
Mais le module écrit aussi des **continuations** (`` `:220-228` `` après avoir nommé le fichier
une fois). Celles-là n'avaient jamais été vérifiées, et trois sortaient des bornes du fichier —
`BasicStateMachine.java` fait **311** lignes, pas 500.

Références corrigées (avant → après) :

| Fichier Rust | Avant | Après | Ce qu'il y a réellement à la bonne ligne |
| --- | --- | --- | --- |
| `state.rs` | `BasicStateMachine.java:152-175` | `:149-172` | `tick()` à 152, fin 172 |
| `state.rs` | `:199-236` (transitionToNext) | `:198-246` | signature 199, fin 246 |
| `state.rs` | `:100-131` (add/addGroup) | `:99-132` | 100 et 113 |
| `state.rs` | `:55-70` (addTransition) | `:99-110` | ligne 100 |
| `state.rs` | `:76-95` (addTransitionGroup) | `:112-132` | ligne 113 |
| `state.rs` | `:373-380` (reset) | `:274-278` | ligne 274 |
| `state.rs` | `:344-356` (trappe) | `:220-228` | ligne 220 |
| `state.rs` | `:283-322` (checkTransition) | `:174-196` | ligne 180 |
| `state.rs` | `:66-70`, `:340-370` (historique) | `:66-68`, `:232-239`, `:292-310` | champs, écriture, lecture |
| `state.rs` | `TickRateStateMachine.java:95-150` | `:72-106` | `tick()` à 73 |
| `state.rs` | `:128-132` (setTickRate) | `:134-138` | ligne 135 |
| `state.rs` | `:132-136` (setCurrentDelay) | `:140-144` | ligne 141 |
| `state.rs` | `slownessFactor` (`:22`) | `:19` | ligne 19 |
| `state.rs` | `tickOffsetVariant` (`:26-37`, `:63-70`) | `:29-30`, `:52-59`, `:80-87` | les trois occurrences |
| `state.rs` | `TickingTransition.java:40-67` | `:40-60` | les deux constructeurs sont 40-60 et 69-88 |
| `state.rs` | `:118-127` | `:117-127` | 118 et 124 |
| `state.rs` | `AIBlockingEventType.java:7-24` | `:6-23` | le fichier fait 23 lignes |
| `state.rs` | `MAX_AI_TICKRATE` (`:14`) | `:16` | ligne 16 |
| `state.rs` | `MAX_TICKRATE_VARIANT` (`:19`) | `:21` | ligne 21 |
| `state.rs` | `AbstractAISkeleton.getState` (`:120-126`) | `:106-109` | ligne 106 |
| `state.rs` | `resetAI` (`:145-152`) | `:134-138` | ligne 134 |
| `state.rs` | `AbstractEntityAIBasic.whenException` | `onException` | **le nom n'existe nulle part dans le Java** |
| `worker.rs` | `JobStatus.java:3-24` | `:3-17` | le fichier fait 17 lignes |
| `worker.rs` | `limitReached` (`:100`?) | `:96` | la citation était laissée en suspens |
| `worker.rs` | `workFrom` (`:130`) | `:134` | ligne 134 |
| `builder.rs` | `loadRequirements` (`:113-136`) | `:113-171` | 113 → 171 |
| `builder.rs` | `requestMaterialsState` (`:203-224`) | `:203-221` | 203 → 221 |
| `builder.rs`/`worker.rs` | `checkIfNeedsItem` override (`:211-217`) ×4 | `:223-229` | 211 tombe dans `requestMaterialsState` |
| `worker.rs` | `getStateAfterPickUp` (`:681-684`) | `:682-685` | 681 est `@Override` |
| `facts.rs`/`RAPPORT.md` | `isStageWork` | `allowReplace` (`:317`) | le nom n'existe pas |

Deux citations restent **approximatives** et je ne les ai pas touchées : `AbstractEntityAIBasic
.java:323-438` (une plage qui couvre sept méthodes, citée une fois dans `tests.rs`) et
`AbstractEntityAIStructure.java:749-797` (`loadStructure` commence à 748). Elles tombent dans le
bon voisinage et ne trompent pas un lecteur qui ouvre le fichier.

---

## 6. Tests

Aucun test n'a été réécrit pour faire passer une implémentation. Trois tests ont été **corrigés
parce que leur attente était fausse** au regard du Java :

1. `the_builder_narrows_the_base_needs_item_rule` (`builder.rs`, D5) : il posait `completed_sync = 1`
   en citant `:213 !hasCitizenCompletedRequests`. La ligne est `:225`, et le compteur est
   `completed_requests`. Corrigé, et complété par le cas qui distingue vraiment les deux
   compteurs (async finie + sync ouverte).
2. `only_air_and_bedrock_need_no_mining` (`facts.rs`, D4) : le cas fluide est séparé en eau/lave,
   parce que Java nomme les deux différemment (`:717`).
3. `eighteen_states_and_their_eat_flag_follow_java` (`state.rs`) : épingle en plus l'ordre de
   déclaration de `ALL` (D1).

Tests **ajoutés** :

- `a_trap_pauses_the_ai_and_doubles_the_timer_as_java_does` (`worker.rs`) — D2 ;
- la fin de `a_missing_tool_is_taken_from_the_hut_or_asked_for_once` (`worker.rs`) — D3 ;
- `water_and_lava_are_two_answers_because_java_names_two` (`facts.rs`) — D4.

---

## 7. Ce que je n'ai pas pu vérifier

- **Aucune compilation, aucun test lancé.** Le brief de cette mission l'interdit explicitement
  (l'orchestrateur compile et renvoie les erreurs). Les corrections sont donc **relues, pas
  exécutées** : `AGENTS.md` du dépôt demande l'inverse (`port-check`), c'est le brief de la
  mission qui tranche ici. Ce qui reste à prouver au prochain build : que les trois tests
  modifiés et les trois ajoutés passent, et que le nouvel appel `on_exception` dans `JobAi::tick`
  ne fausse aucune séquence existante (les traces de `the_same_scene_twice_gives_the_same_decisions`
  sont déterministes, donc l'égalité devrait tenir).
- **Rien n'a tourné en jeu.** Aucune de ces décisions n'a été observée dans Horizon ; elles
  tournent sur des faits écrits à la main. « Le composteur va-t-il vraiment à son baril » n'est
  pas tranché par ce module.
- **Les 47 autres métiers.** `JobAi::for_job` les refuse ; je n'ai relu que les deux tables
  portées. Un métier peut très bien passer par une cible dont la sémantique diffère
  (`ENTITY_AI_TICKRATE` différent, `registerGroupTarget`, `AIOneTimeEventTarget`).
- **`AIOneTimeEventTarget` / la passe `EVENT`.** Aucune des 29 cibles portées n'est un
  `AIEventTarget(AIBlockingEventType.EVENT, …)`. La passe est implémentée dans `state.rs` et
  testée sur une transition synthétique, mais **aucune** cible réelle ne l'emprunte : elle n'est
  donc validée que par construction, pas par un cas Java.
- **`CitizenAI` au-delà de la couture.** J'ai vérifié `:92-104` (le tick du métier seulement
  quand `CitizenState::Working`) et `:250-260` (`canGoIdle`), pas les 14 barreaux :
  ils appartiennent à `crate::citizens::priority`, hors de `src/ai`.
- **`BuildingStructureHandler` / Structurize.** Les tableaux d'étapes et `nextStage` sont
  vérifiés ; le placeur lui-même (ce qui est réellement posé) n'est pas dans ce dépôt.
- **Les valeurs d'effets.** `setDelay` reçoit parfois une formule (`:532`, `:1859-1867`) :
  je n'ai vérifié que les constantes nommées (`STANDARD_DELAY`, `WALK_DELAY`, `DECIDE_DELAY`,
  `AFTER_TASK_DELAY`, `DELAY_RECHECK`, `EXCEPTION_TIMEOUT`, `REQUEST_DELAY`, `PICKUP_ATTEMPTS`,
  `ACTIONS_UNTIL_DUMP`, `MIN_OPEN_SLOTS`, `CHANCE_TO_DUMP*`, `DEFAULT_RANGE_FOR_DELAY`,
  `WOKR_IN_BUILDING_DIST`, `TOOL_LEVEL_WOOD_OR_GOLD`, `TICKS_SECOND`, `TICKS_UNTIL_COMPLAIN`).
