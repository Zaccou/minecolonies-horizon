# RAPPORT — les buts d'IA de `production/agriculture/` (fermier, pêcheur, fleuriste)

Agent `ai_work_08`. Sources Java : `EntityAIWorkFarmer.java` (921 lignes),
`EntityAIWorkFisherman.java` (733) et `EntityAIWorkFlorist.java` (416), dans
`core/entity/ai/workers/production/agriculture/`.

**État : relu contre le Java le 18/11/2026 — 59 tests écrits, aucun fichier touché
hors de ce dossier. La dernière exécution de `port-check` connue date d'avant cette relecture (53
tests verts) : **c'est à l'orchestrateur de recompiler** et de rendre le vert du nouvel
état. Les six tests ajoutés et les corrections sont listés dans `RAPPORT_RELECTURE.md`.

---

## 1. Ce qui est écrit, fichier par fichier

| Fichier | Lignes | dont code | Ce qu'il porte |
| --- | ---: | ---: | --- |
| `mod.rs` | 371 | 214 | `AgriTrade` (les trois métiers), `AgriAi` (la façade sur deux moteurs), `AgriOutcome`, le doc du cycle |
| `state.rs` | 593 | 359 | `AgriState` (31 états), `Phase` (les 4 + `Wait`), `AgriWork`, `AgriDecision`, `AgriRefusal` (18 refus nommés) |
| `facts.rs` | 457 | 255 | `PlantGround`, `FloristFacts`, `GoalAnswers`, `AgriMemory`, `FloristScene`, `AgriScene` |
| `cycle.rs` | 480 | 312 | `phase_of`, `TradeThreshold`/`threshold`, `dump_due`/`inventory_needs_dump`, `Duration`/`durations`, `AgriTrace` |
| `florist.rs` | 795 | 445 | **la table du fleuriste** : les dix constantes, `decide`/`compost`/`harvest`, les deux parcours de terres, `register` (12 cibles), `FloristAi` |
| `tests.rs` | 1 074 | 825 | 52 tests de scénario et de règle (+ 7 dans `state.rs`) |
| `MANQUANT.md` | 145 | — | les huit choses que ce module ne peut pas faire, avec la déclaration lue |
| `RAPPORT.md` | — | — | ce fichier |
| `RAPPORT_RELECTURE.md` | — | — | la relecture de fidélité du 18/11/2026, ligne par ligne |
| **total (hors Markdown)** | **3 770** | **2 410** | « code » = lignes hors commentaires et hors lignes vides |

**Le format demandé (900–1 400 lignes) est dépassé, et je préfère le dire.** Le module
fait 2 410 lignes de code pour 59 tests, contre 900–1 400 visés ; les modules frères sont
du même ordre (`ai_work_02` ≈ 4 900 lignes hors Markdown, `ai_work_01` ≈ 5 200). Ce qui
gonfle le volume, dans l'ordre : le style de documentation du dépôt (chaque règle porte sa
ligne Java, comme dans `ai_gather` et `ai`), les sept cibles de base du fleuriste qui doivent
être enregistrées une par une (`Machine` ne sait pas hériter d'une table), et les scénarios de
machine, qui ont besoin de dix ticks chacun pour traverser un cycle complet.

---

## 2. Une prémisse du brief était fausse, et je ne l'ai pas contournée

Le brief demande de porter « une machine à états testable » pour les trois métiers. **Deux
des trois existaient déjà** :

- `crate::ai_gather::farmer` — la table de `EntityAIWorkFarmer.java:136-142`, ses faits,
  ses refus, `next_valid_cell`, `work_at_field`, `level_delay` ;
- `crate::ai_gather::fisherman` — la table de `EntityAIWorkFisherman.java:168-176`,
  `find_water`, `get_to_water`, `do_fishing`, `throw_or_retrieve_hook`.

Écrire ici `FARMER_HOE`, `FarmerFacts` et `workAtField` une seconde fois aurait été
exactement la duplication que la règle 6 interdit. Ce module **compose** donc :

- [`AgriAi::new`] répond `AgriAi::Gather(GatherAi)` pour le fermier et le pêcheur, et tique
  la machine existante sans la modifier ; `AgriOutcome` enveloppe son `GatherOutcome` et
  ne réécrit que les deux types d'état et de refus ;
- `AgriAi::Florist` est la seule machine neuve, parce que le fleuriste n'existait nulle
  part : `grep -rn Florist src/` ne rendait que des données de métier — le `Job`
  (`src/jobs/job.rs:105`), la hutte (`src/blocks/huts.rs:170`), l'emploi
  (`src/jobs/employment.rs:311`) et les besoins (`src/jobs/kinds/bois.rs`) —, aucune
  décision d'IA.

**Ce qui manquait réellement aux trois, et qui est ici :**

1. **La phase.** Java ne nomme pas chercher/aller/agir/rendre : il replie le déplacement
   dans l'état d'action (`if (!walkToSafePos(...)) { return getState(); }`,
   `EntityAIWorkFarmer.java:529-533`). Résultat : une trace d'exécution ne dit pas si le
   citoyen travaille ou s'il marche. `cycle::phase_of` lit les quatre phases sur
   `(état, réponses du tick)` — c'est une **lecture**, pas un second automate.
2. **La table du fleuriste**, complète (voir §3).
3. **Le cycle de vidage pour le fleuriste** : `inventoryNeedsDump` vit dans
   `crate::ai::worker` sur `WorkerState`, et `Machine<S, F>` est monomorphique — la machine
   du fleuriste ne peut pas hériter de cette table. `cycle::inventory_needs_dump` en
   restitue les cinq conditions avec le seuil du métier, citées à `:411-415`.
4. **La trace.** `AgriTrace` garde la suite `(état, phase)` et supprime les répétitions :
   sans elle, un test ne peut pas distinguer « le citoyen a agi » de « le citoyen a
   attendu vingt ticks ».

**Conséquence assumée** : pour le fermier et le pêcheur, ce module n'ajoute pas de
décision — il ajoute une lecture et une composition. Le détail de leurs règles reste dans
`crate::ai_gather`, testé là-bas.

---

## 3. La table du fleuriste (`florist.rs`), ligne par ligne

| # | État | Règle | Ticks | Java |
| ---: | --- | --- | ---: | --- |
| 1 | `IDLE` | vers `START_WORKING` | 1 | `:129` |
| 2 | `START_WORKING` | vers `DECIDE` | 20 | `:130` |
| 3 | `DECIDE` | `decide` | 200 | `:131` |
| 4 | `FLORIST_HARVEST` | `harvest` | 20 | `:132` |
| 5 | `FLORIST_COMPOST` | `compost` | 20 | `:133` |
| 6 | *(événement `STATE_BLOCKING`)* | `inventoryNeedsDump` → `INVENTORY_FULL` | 100 | `AbstractEntityAIBasic.java:225` |
| 7 | `INVENTORY_FULL` | `dumpInventory` | 20 | `AbstractEntityAIBasic.java:226` |
| 8 | *(événement `AI_BLOCKING`)* | `checkIfNeedsItem` → `NEEDS_ITEM` | 20 | `AbstractEntityAIBasic.java:232` |
| 9 | `NEEDS_ITEM` | `waitForRequests` → `IDLE` | 40 | `AbstractEntityAIBasic.java:238` |
| 10 | `GATHERING_REQUIRED_MATERIALS` | `getNeededItem` → `START_WORKING` | 20 | `AbstractEntityAIBasic.java:242` |
| 11 | `PAUSED` | `PAUSED → IDLE` si `!isPaused()` | 20 | `AbstractEntityAIBasic.java:251` |
| 12 | `PAUSED` | `bePaused` (reste en pause) | 10 | `AbstractEntityAIBasic.java:255` |

`decide` (`:151-207`) suit l'ordre de Java, et l'ordre compte : terres vides → ciseaux
(`:160-163`, `:307-321`) → distance à la hutte (`:166-170`) → compost dans la hutte
(`:172-180`) → requête de seize (`:181-184`) → fleur à cueillir (`:187-191`) → aucune terre
compostée (`:193-198`) → première terre nue (`:202-206`).

Les dix constantes de Java portent leur ligne : `MAX_DISTANCE` `:50`, `HARVEST_ACTIONS_TO_DUMP`
`:55`, `PERCENT_CHANGE_FOR_GROWTH` `:60`, `BASE_XP_GAIN` `:65` (**déclarée et jamais lue
par Java** — le port la garde citée et ne s'en sert pas), `COMPOST_REQUEST_QTY` `:70`,
`BASE_BLOCK_MINING_DELAY` `:75`, `PER_LEVEL_BONUS` `:80`, `MAX_BONUS` `:85`,
`XP_PER_FLOWER` `:96`, plus `XP_PER_BLOCK` (`AbstractEntityAIInteract.java:49`, que
`mineBlock` ajoute à toute casse) et les taux des cibles.

**Trois nombres sont calculés, pas recopiés** : `actions_until_dumping` (`10 × niveau`,
`:324-327`), `growth_chance` (`0,2 − niveau × 0,01`, `:236`) et `mining_time`
(`:336-340`, avec la troncature **à l'intérieur** de la multiplication comme en Java :
60 ticks à dextérité 0, 50 à 10, 10 au plafond).

---

## 4. Ce que les buts demandent au monde, en faits

Deux entrées, deux sorties, jamais un appel au monde.

**Entrée — `GoalAnswers`** (ce que le tick précédent a répondu) :

| Champ | Java | Ligne |
| --- | --- | --- |
| `at_target` | `walkToWorkPos` / `walkToSafePos` | `EntityAIWorkFlorist.java:223`, `:265` ; `EntityAIWorkFarmer.java:530` |
| `at_building` | `walkToBuilding()` | `EntityAIWorkFlorist.java:167` |
| `mined` | `mineBlock(...)` | `EntityAIWorkFlorist.java:272` ; `AbstractEntityAIInteract.java:116-121`, `:172-175` |
| `transferred` | fin de `dumpInventory` / `getNeededItem` | `AbstractEntityAIBasic.java:1189-1206`, `:282-316` |
| `tool_broken` | **rien** — Java ne distingue pas « cassé » de « jamais eu » | `AbstractEntityAIInteract.java:230-233` (casse) vs `EntityAIWorkFlorist.java:309` (requête) |

**Entrée — `FloristFacts`** : `building_level` (`:236`), `plant_ground` (`:154`),
`tool_requested` (`:309`), `shears_slot` (`:314`), `compost_in_inventory` (`:172`),
`compost_in_building` (`:175`), `flower_to_grow` (`:231`), `primary_skill` (`:234`),
`secondary_skill` (`:339`), `max_equipment_level` (`:314`, l'entrée de la recherche de
slot, pas un fait relu).

**Sortie — `AgriWork`** : `RequestCompost { quantity }` (`:183`), `Compost { position,
flower, chance }` (`:236`), `Harvest { position, experience }` (`:272-282`),
`RemovePlantableGround { position }` (`:381`). Une décision peut en porter plusieurs : Java
crée la requête **et** part cueillir dans le même tick (`:183` puis `:187-191`).

**Sortie — `AgriRefusal`**, 18 refus nommés avec leur ligne : `NoPlantGround` (`:154`),
`ShearsMissing` (`:160`), `NotAtHut` (`:167`), `CompostInHut` (`:176`), `CompostRequested`
(`:183`), `NoCompost` (`:195`), `NoGroundToCompost` (`:216`), `GroundGone` (`:228`),
`NotCompostedDirt` (`:229`), `NoFlowersInConfig` (`:231`), `CompostGoneWhileComposting`
(`:234`), `NoFlowerToHarvest` (`:258`), `NotAtTarget` (`:223`), `MiningIncomplete`
(`:272`), `TransferIncomplete` (`AbstractEntityAIBasic.java:1232`), `ToolBroken`
(`AbstractEntityAIInteract.java:230`), `SceneForAnotherTrade` (**garde du port**, aucune
ligne Java), plus `Gather(...)` qui réutilise les 30 refus déjà nommés par
`crate::ai_gather` pour le fermier et le pêcheur.

**« Inventaire plein » n'est pas un refus de `decide`, et c'est Java qui le dit.** Le
brief le range parmi les refus nommés ; dans `AbstractEntityAIBasic.java:225`, c'est un
événement `STATE_BLOCKING` qui **interrompt** l'état courant avant que `decide` ne tourne :
le fleuriste ne peut donc jamais « refuser pour inventaire plein ». Ce qui est nommé ici,
c'est l'autre moitié : `TransferIncomplete` (`:1230`, le vidage n'est pas fini) pour le
fleuriste, et `AgriRefusal::Gather(GatherRefusal::InventoryDumpDue)`
(`AbstractEntityAIBasic.java:409-416`) pour le fermier, où `ai_gather` le produit
réellement (`farmer::decide`). Rien n'est inventé pour cocher la case.

Aucun `unwrap()` : les scans de terres rendent un `Result`-like nommé
(`shears_ready -> Result<(), AgriRefusal>`), les `let … else` portent tous un refus nommé,
et le seul `expect` du module est dans un utilitaire de test.

---

## 5. Les 59 tests

Ce qu'ils mesurent, et pas seulement qu'ils passent :

- **7 sur le vocabulaire** (`state.rs`) : les 31 états, le drapeau `isOkayToEat` contre
  `AIWorkerState.java:15`, `:23`, `:76`, `:585`, `:590`, les 6 états qui agissent, les
  ordres multiples, la ligne de chaque refus.
- **5 sur les phases** : marcher/agir sur le même état, `FISHERMAN_WALKING_TO_WATER`,
  les deux transferts, `PAUSED`/`NEEDS_ITEM`, et les 31 états qui ont tous une phase.
- **5 sur les terres** : `pos.above()` (`:352-355`), le retrait des blocs qui ne sont pas
  des terres aménagées (`:381`, `WorkerUtil.java:326`), les chunks déchargés (`:369`), le
  premier non composté (`:374`), l'arrêt du scan au premier trouvé.
- **8 sur les seuils et les durées** : `10 × niveau` (`:326`), les deux constantes du
  fermier et du pêcheur reprises de `ai_gather`, les **douze** cibles du fleuriste avec
  leurs ticks et leur ligne, l'entrée en un tick du pêcheur, la troncature de
  `mining_time` (6 valeurs), la perte de 1 % de chance par niveau, et les neuf états de la
  table qui ont tous une sortie (`can_leave`).
- **11 sur `decide`** : les branches, chacune avec son refus et son état de retour, la
  distance de Manhattan (`BlockPosUtil.java:423-429`), et l'effacement de la fleur retenue
  quand plus rien ne pousse (`:187`).
- **7 sur `compost`** : marcher d'abord, la chance de niveau 4 (0,16), pas de fleur
  configurée, plus de compost, bloc non compostable, terre disparue, aucune terre retenue,
  et le compteur d'actions (`:245`).
- **5 sur `harvest`** : les deux passages de `mineBlock`, la marche, la position oubliée,
  les ciseaux cassés, l'expérience `XP_PER_BLOCK + XP_PER_FLOWER`.
- **11 sur les scénarios et la composition** : la séquence `START_WORKING → DECIDE →
  FLORIST_HARVEST`, le cycle complet chercher → aller → agir → rendre, l'interruption par
  le vidage et le retour à `IDLE`, la pause et la sortie de pause conditionnelle
  (`:251`), la prise de compost qui rend `START_WORKING` (`:323-326`), les deux erreurs de
  scène croisée, un ordre qui ne vit qu'un tick, la recomposition du fermier et du pêcheur.

### Un test a échoué, et c'est le Java qui l'a tranché

`a_harvest_scenario_searches_walks_acts_then_searches_again` attendait la suite
`START_WORKING, DECIDE, FLORIST_HARVEST, START_WORKING`. La machine en a produit cinq pas,
avec `FLORIST_HARVEST` **deux fois** : la phase passait de `Travel` à `Act` sans que
l'état change. C'est exactement ce que fait Java (`:265-268` : `walkToWorkPos` faux →
`return getState()`), donc **c'est mon attente qui était fausse**, pas le code. Le test a
été corrigé en citant la ligne, et il vérifie maintenant que l'état se répète pendant que
la phase change — c'est-à-dire la raison d'être de `Phase`.

### `fetching_compost_returns_to_start_working_not_to_idle` a échoué aussi, et c'est encore l'attente qui était fausse

Mesuré par l'orchestrateur à `src/ai_work_08/tests.rs:738` (l'`assert_eq!` sur la trace) :
**la règle était bonne, le compte de ticks était faux.** Les deux moitiés, tranchées
contre le Java :

- **Ce que le test affirmait de trop** : un cinquième pas `DECIDE` au bout de cinq ticks.
  Faux. La cible `START_WORKING → DECIDE` est réglée à `TICKS_SECOND`
  (`EntityAIWorkFlorist.java:130`) et son compte à rebours est armé dès la **première**
  entrée dans `START_WORKING` (`TickingTransition.countdownTicksToUpdate`, appelé avant la
  condition) : au retour en `START_WORKING` après la prise de compost, il reste 20 − 5 =
  15 ticks au compteur, donc `DECIDE` revient un cycle de cible plus tard, pas au tick
  suivant.
- **Ce que le Java affirme et que le code fait bien** : `getNeededItem` rend
  `getStateAfterPickUp()` (`AbstractEntityAIBasic.java:315`), qui vaut `START_WORKING`
  (`:323-326`), et `EntityAIWorkFlorist` ne la surcharge pas (`grep getStateAfterPickUp`
  sur le fichier : aucune occurrence). Le fleuriste ne repasse **pas** par `IDLE`.

Le test ne compte plus les ticks : il trouve `GATHERING_REQUIRED_MATERIALS` dans la trace
et vérifie l'état **suivant** (plus l'absence de tout `IDLE` dans le cycle), ce qui teste
la règle de Java au lieu de mon arithmétique. Il échoue encore si quelqu'un remet `IDLE`
en réponse à la prise de compost.

---

## 6. Ce que ce module ne couvre pas

- **Les décisions du fermier et du pêcheur** : elles restent dans `crate::ai_gather`, avec
  leurs propres tests. Ici elles sont composées, pas réécrites.
- **Le contenu** : `blockCompostedDirt` et `TileEntityCompostedDirt` (le bloc, la part, la
  croissance) ne sont pas dans le port — voir `MANQUANT.md` §2. Rien ne fait pousser de
  fleur aujourd'hui.
- **La liste de terres de la hutte** : `BuildingFlorist.getPlantGround()` n'existe pas
  encore dans `src/building/` (`MANQUANT.md` §3) ; elle arrive par les faits.
- **Les interactions joueur** (`NO_PLANT_GROUND_FLORIST`, `NO_COMPOST`,
  `NO_FLOWERS_IN_CONFIG`) : nommées par une clé, affichées par personne (`MANQUANT.md` §4).
- **Le câblage** : aucun hook n'appelle `AgriAi` — `src/lib.rs` n'est pas à cet agent. La
  façade est prête : un appelant fournit `WorldFacts` + les faits du métier, appelle
  `tick(scene, answers)` et exécute les `AgriWork` rendus.

---

## 7. Vérification

```
$ ssh deb '/home/zaccou/bin/port-check ai_work_08'     # passe de portage initiale
test result: ok. 53 passed; 0 failed; 0 ignored; 0 measured; 2498 filtered out
port-check: VERT — tu peux terminer.
```

**Cette sortie ne vaut plus pour l'état actuel.** La relecture de fidélité du 18/11/2026
(dans `RAPPORT_RELECTURE.md`) a modifié six fichiers de ce dossier et ajouté six tests :
l'arbre doit être recompilé par l'orchestrateur, et c'est son vert qui fait foi. Les
corrections de la passe initiale, elles, étaient bien toutes dans ce dossier : un helper
de test nommé `world()` masqué par une variable locale (`E0618`), et trois fonctions de
`florist` appelées sans leur module dans les tests. Les erreurs `ai_work_09` apparues
entre-temps venaient d'un autre agent et n'ont pas été touchées.
