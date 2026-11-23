# Audit de `src/ai_work_02` contre le Java — deuxième relecture

Périmètre : `mod.rs`, `state.rs`, `facts.rs`, `smelter.rs`, `crusher.rs`, `tests.rs`.
Références ouvertes ligne à ligne : `EntityAIWorkChef.java` (50 l.), `EntityAIWorkDyer.java` (27),
`EntityAIWorkCrusher.java` (251), `AbstractEntityAICrafting.java` (785),
`AbstractEntityAIRequestSmelter.java` (760), `AbstractEntityAIBasic.java` (`:200-260`, `:400-430`,
`:745-854`, `:1157-1235`), `AbstractEntityAIInteract.java` (survol), `AIWorkerState.java`
(`:13-35`, `:300-335`, `:505-540`), `BuildingCrusher.java` (entier), `BuildingModules.java`
(`:276-300`, `:448-460`), `CraftingWorkerBuildingModule.java` (entier), `Constants.java`
(`:21-23`, `:118-128`), `ItemStackUtils.java:743-747`, `InventoryUtils.java:740-806`.

**Aucune compilation n'a été lancée** (règle de la mission : deux builds simultanés ont déjà gelé
l'hôte). Les corrections ci-dessous sont relues, pas compilées.

---

## Verdict

**76 règles examinées : 68 fidèles (dont 2 « absente mais déclarée et exacte »), 1 fausse (n° 69,
corrigée), 4 non vérifiables depuis ce dossier (n° 24 à 27 — deux vivent dans `src/ai/worker.rs`,
deux sont des coutures que ce module ne conduit pas) et 3 absences que rien ne déclarait (n° 74-76,
ajoutées à `MANQUANT.md`).** Aucun test n'affirmait quelque chose que le Java contredit ; en revanche
une **doc** citait un test inexistant et trois citations de lignes étaient fausses (4 corrections,
ci-dessous). Un test ajouté pour verrouiller la règle corrigée.

| # | Correction | Ligne Java qui tranche | Fichier |
| ---: | --- | --- | --- |
| C1 | **Règle fausse.** `crush` pouvait rendre `GATHERING_REQUIRED_MATERIALS` **sans écrire** `needed` : sa réponse `:169` (`return check`) partait donc vers un état « va chercher » qui ne disait pas quoi. Fixé par `state::need_for`, appelé là où `checkForItems` est appelé — et `queryItems` s'en sert aussi, donc l'écriture a **un seul** domicile | `EntityAIWorkCrusher.java:126`, `:169` ; `AbstractEntityAICrafting.java:494` — `needsCurrently = new Tuple<>(predicate, remaining)` est écrit **dans** `checkForItems`, pas dans l'état qui l'appelle | `state.rs:793-828`, `crusher.rs:194-201` |
| C2 | une doc citait le test `the_shared_table_answers_like_the_crafter`, qui **n'existe pas** | fait de dépôt : les 92 `#[test]` du dossier, `grep -c "#\[test\]"` | `state.rs:22-24` |
| C3 | trois citations fausses : `:648-654` (cette plage tombe dans `hitBlockWithToolInHand`, `:648-663` — la remise à zéro est `resetValues`, `:668-676`, appelée `:639`), `:635`/`:636` (ce sont `:631`/`:632`), et « les quatre sorties qui précèdent `:528` » (elles sont **trois**, en `:513-526` ; `:553-559` vient après l'incrément) | `AbstractEntityAICrafting.java:631-632`, `:639`, `:668-676` | `state.rs:665`, `:830-835`, `:907-908` |
| C4 | test ajouté : `a_crush_that_needs_items_says_which_ones` — la règle C1 n'était couverte par aucun test | `EntityAIWorkCrusher.java:169`, `AbstractEntityAICrafting.java:486`, `:494` | `crusher.rs` |
| C5 | trois appels d'hôte absents et non déclarés ajoutés à `MANQUANT.md` (#11) : statistiques de bâtiment, statut visible, `setCanPickUpLoot` | `AbstractEntityAICrafting.java:141-149`, `:171`, `:277`, `EntityAIWorkChef.java:36-49` | `MANQUANT.md` |

---

## 1. La machine à états

### 1.1 Les états

| # | État `WorkState` | Java | Verdict |
| ---: | --- | --- | --- |
| 1 | `Base(Idle)` | `IDLE` `AIWorkerState.java:15` | fidèle |
| 2 | `Base(StartWorking)` | `START_WORKING` `:31` | fidèle |
| 3 | `Base(QueryItems)` | `QUERY_ITEMS` `:523` | fidèle |
| 4 | `Base(GetRecipe)` | `GET_RECIPE` `:518` | fidèle |
| 5 | `Base(Craft)` | `CRAFT` `:528` | fidèle |
| 6 | `Base(InventoryFull)` | `INVENTORY_FULL` `:23` | fidèle (entrée : voir 1.3) |
| 7 | `Base(GatheringRequiredMaterials)` | `GATHERING_REQUIRED_MATERIALS` `:310` | fidèle |
| 8 | `FillUpFurnaces` | `:305` | fidèle |
| 9 | `RetrievingEndProduct` | `:315` | fidèle |
| 10 | `RetrievingUnrelatedProduct` | `:320` | fidèle |
| 11 | `AddFuelToFurnace` | `:330` | fidèle |
| 12 | `Crush` | `:537` | fidèle |

`states_of` : le cuisinier et le teinturier en atteignent **11** (les 7 de l'atelier + 4 du four ;
`EntityAIWorkChef.java` et `EntityAIWorkDyer.java` n'enregistrent aucune cible), le concasseur **8**
(7 + `CRUSH`, `EntityAIWorkCrusher.java:49-52`). Les deux comptes sont justes, et
`EntityAIWorkCrusher` n'a aucun état de four (`EntityAIWorkCrusher.java` n'appelle jamais
`registerTargets` avec un état de `AbstractEntityAIRequestSmelter`).

`okay_to_eat` : relu, les cinq états du module sont `true` (`:305`, `:315`, `:320`, `:330`, `:537`),
et des sept états d'atelier seul `INVENTORY_FULL` est `false` (`:23`). Fidèle.

### 1.2 Les cibles, l'ordre et les rythmes

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 13 | `IDLE → hasWorkToDo → START_WORKING`, 20 | `AbstractEntityAICrafting.java:164` | fidèle |
| 14 | `IDLE → idle`, 20 | `:165` | fidèle |
| 15 | `START_WORKING → decide`, `STANDARD_DELAY` | `:166` | fidèle |
| 16 | `QUERY_ITEMS → queryItems`, `STANDARD_DELAY` | `:167` | fidèle |
| 17 | `GET_RECIPE → getRecipe`, `STANDARD_DELAY` | `:168` | fidèle |
| 18 | `CRAFT → craft`, `HIT_DELAY` | `:169` | fidèle |
| 19 | `IDLE → START_WORKING` sans condition, 1, **enregistrée après** `hasWorkToDo` et `idle` | `EntityAIWorkCrusher.java:50` | fidèle (`Machine::add` conserve l'ordre ; le test `the_unconditional_idle_target_is_registered_after_the_base_one` l'affirme) |
| 20 | `CRUSH → crush`, 40 | `EntityAIWorkCrusher.java:51`, `:33` | fidèle |
| 21 | 4 cibles de four, 20 chacune | `AbstractEntityAIRequestSmelter.java:78-81` | fidèle |
| 22 | 3 passes globales, 200 / 20 / 200 | `:73-75` | fidèle (`Blocking::Event` = passe 2, comme `TickRateStateMachine`) |
| 23 | aucune passe globale chez le concasseur | `EntityAIWorkCrusher.java:49-52` n'en registre aucune | fidèle |

### 1.3 Les entrées et sorties d'état que le module ne conduit pas

Quatre chemins de Java traversent la table de `AbstractEntityAIBasic`, qui n'est **pas** dans ce
dossier. Mesuré, pas supposé :

| # | Chemin Java | Où il est dans le port | Verdict |
| ---: | --- | --- | --- |
| 24 | entrée en `INVENTORY_FULL` par l'événement `STATE_BLOCKING` `inventoryNeedsDump` (`AbstractEntityAIBasic.java:225`, toutes les 100 ticks, **depuis n'importe quel état**) | `src/ai/worker.rs:864-871`, sur l'énuméré `WorkerState` — autre machine, autre type d'état | **hors dossier** (voir § 5.1) |
| 25 | sortie de `INVENTORY_FULL` par `dumpInventory` (`:226`, 20 ticks, plusieurs passages) | idem `src/ai/worker.rs:873-878` | hors dossier |
| 26 | `afterDump` (`AbstractEntityAICrafting.java:679-721` → `AbstractEntityAIBasic.java:1213-1222`) : `PAUSED` si en pause, sinon `IDLE` | `state::after_dump` (`state.rs:1005-1013`) rend `IDLE` (`:720` → `:1221`) et ne porte pas `PAUSED` | partiel, **assumé** : le port n'a pas d'état `PAUSED` dans cette machine |
| 27 | `getStateAfterPickUp` → `START_WORKING` (`:436-439`), un **rappel** appelé quand le ramassage est fini | `register_handover` en fait une cible temporisée (`STANDARD_DELAY`) | partiel, **assumé** : le ramassage n'est pas conduit ici |

Conséquence à ne pas perdre de vue : `decide` rend `WaitingForDump` (`AbstractEntityAICrafting.java:
284-288`) et la machine reste alors en `START_WORKING`. En Java ce n'est pas un blocage, parce que
l'événement `:225` la sort de n'importe quel état ; dans ce dossier seul, si l'hôte ne fait pas
tourner la table de base, le citoyen reste sur place. Ce n'est pas une règle fausse, c'est la
couture entre les deux machines — écrite ici pour que l'hôte la voie.

### 1.4 La dispatch des méthodes virtuelles

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 28 | `decide_action` choisit `crusher::decide` sur le métier | `EntityAIWorkCrusher.java:62-88` surcharge `decide` | fidèle |
| 29 | `craft_action` choisit `crusher::craft` | `:188-249` surcharge `craft` | fidèle |
| 30 | `execute_crafting_action` choisit `smelter::execute_crafting_action` | `AbstractEntityAIRequestSmelter.java:426-500` surcharge `executeCraftingAction`, et retombe sur le parent pour une recette d'établi (`:434-437`) | fidèle |
| 31 | le concasseur n'atteint jamais `executeCraftingAction` | sa `craft` (`:223`) appelle `crush` directement | fidèle |

---

## 2. Le quota quotidien du concasseur

`DAILY_QUOTA` et `getDailyQuota` **n'existent pas** dans cette version des sources : la prémisse de la
mission est à corriger. Le quota est un réglage de bâtiment, `BuildingCrusher.DAILY_LIMIT`
(`BuildingCrusher.java:28`), dont la valeur courante est le champ `currentDailyQuantity` (`:48`).

| # | Règle | Rust | Java | Verdict |
| ---: | --- | --- | --- | --- |
| 32 | le quota est un réglage, pas une constante | `CrusherFacts::daily_limit` | `BuildingCrusher.java:28`, `:110-113` | fidèle |
| 33 | défaut = **0** | `facts.rs:651` | `BuildingModules.java:287` (`new IntSetting(0)`) | fidèle |
| 34 | la quantité courante est un fait | `CrusherFacts::daily_quantity` | `BuildingCrusher.java:48`, `:110-113` | fidèle |
| 35 | borne haute du réglage/du GUI = `niveau² × 16`, `Integer.MAX_VALUE` au niveau 5 | `max_daily_quantity` (`facts.rs:622-628`) | `BuildingCrusher.java:88-96`, `:33`, `:43` | fidèle, et **non lue par l'IA** — c'est dit |
| 36 | remise à zéro = `onWakeUp` du bâtiment (le réveil de colonie), **pas** un changement de jour lu par l'IA | non portée | `BuildingCrusher.java:98-103` | **absent, déclaré** (`MANQUANT.md` #4) |
| 37 | `decide` : sous le quota → `CRUSH` | `crusher.rs:115-117` | `EntityAIWorkCrusher.java:68-71` | fidèle |
| 38 | `decide` : quota atteint → `IDLE` | `crusher.rs:118-119` | `:73` | fidèle |
| 39 | `crush` : hors `CRAFT` et quota atteint → `START_WORKING` | `crusher.rs:185-192` | `:121-124` | fidèle (et `from != CRAFT` est bien la lecture de `getState()`) |
| 40 | incrément **puis** comparaison, action comptée au dernier item | `crusher.rs:211-216` | `:135-139` | fidèle |
| 41 | `requestQty = min((quota − fait) × 2, 64)`, `<= 0` → `START_WORKING` | `request_quantity` (`facts.rs:636-642`) | `:157-161` | fidèle pour tout quota atteignable par le GUI ; **divergence d'overflow** notée en 5.2 |
| 42 | seuil de progression `MAX_LEVEL − min(niv_secondaire/2 + 1, MAX_LEVEL)`, comparaison stricte `>` | `progress_threshold` (`crusher.rs:141-144`), comparaison `:205` | `:127` (`MAX_LEVEL` = `AbstractEntityAICrafting.java:83`) | fidèle, y compris pour un niveau négatif (division entière vers zéro des deux côtés) |
| 43 | `TICK_DELAY = 40` par tick de `CRUSH` | `crusher.rs:46` | `:33`, `:109` | fidèle |
| 44 | un tick de `CRAFT` ajoute 1 **puis** 40 (41 par tick) | `crusher.rs:281`, `:169` | `:206` puis `:223` → `:109` | fidèle |
| 45 | quota atteint et `getState() == CRAFT` : pas d'incrément de quota | `crusher.rs:211` | `:133` | fidèle |
| 46 | le compteur de coups avance d'un par item broyé | `crusher.rs:226` | `:147` | fidèle |
| 47 | `0.1` d'expérience par item | `crusher.rs:227` | `:151` | fidèle |

---

## 3. Les conditions d'arrêt

Chaque arrêt doit sortir par le chemin de Java, pas par un état générique. Vérifié sortie par sortie :

| # | Arrêt | Rust | Java | Verdict |
| ---: | --- | --- | --- | --- |
| 48 | plus de tâche (cuisinier/teinturier) → `IDLE` | `state.rs:714-717` | `AbstractEntityAICrafting.java:273-276` | fidèle |
| 49 | plus de tâche (concasseur) → `CRUSH` ou `IDLE` selon le quota | `crusher.rs:113-119` | `EntityAIWorkCrusher.java:66-74` | fidèle |
| 50 | plus de recette au mode du concasseur → `START_WORKING` | `crusher.rs:186-191` | `:121-124` | fidèle |
| 51 | aucune tâche à la lecture de la recette → `START_WORKING` **sans** compter d'action | `state.rs:766` | `:328-331` | fidèle |
| 52 | module de craft absent → `START_WORKING` + une action | `state.rs:770-781` | `:333-339` | fidèle |
| 53 | aucune recette faisable → `START_WORKING` + une action | `:770-781` | `:341-346` | fidèle |
| 54 | inventaire trop chargé → `INVENTORY_FULL` (et `dumped = true`) | `state.rs:741-745` | `:348-353` | fidèle |
| 55 | outil manquant à la lecture → abandon + une action + `ToolMissing` | `state.rs:770-781` | `:355-364` | fidèle |
| 56 | ingrédient insuffisant → abandon + une action + `ShortOfIngredient` | `state.rs:746-762` | `:403-409` | fidèle |
| 57 | plus d'outil pendant le coup → `START_WORKING` + `ToolBroken` | `state.rs:898-905` | `:621-631` | fidèle |
| 58 | requête annulée/échouée → `START_WORKING` + une action | `state.rs:856-863` | `:553-559` | fidèle |
| 59 | recette impossible à exécuter → `START_WORKING` + une action | `state.rs:885-891` | `:581-589` | fidèle |
| 60 | fin de tâche → `INVENTORY_FULL` | `state.rs:892-897` | `:609-619` → `:636-646` | fidèle |
| 61 | inventaire plein au moment de sortir du four → `INVENTORY_FULL` | `state.rs:1005-1013` | `:697-718` | fidèle |
| 62 | module `FURNACE` vide → interaction bloquante + `STANDARD_DELAY` | `smelter.rs:253-256` | `AbstractEntityAIRequestSmelter.java:439-448` | fidèle |
| 63 | un chunk de four déchargé → `START_WORKING` | `smelter.rs:258-260` | `:450-453`, `:631-641` | fidèle |
| 64 | aucun carburant autorisé → `return getState()` | `smelter.rs:263-265` | `:455-463` | fidèle |
| 65 | tous les fours utilisables tournent → `getState()` + 20 ticks | `smelter.rs:292-296` | `:486-491` | fidèle |
| 66 | plus de rien à fondre/remplir → `START_WORKING` | `smelter.rs:302` | `:499` | fidèle |
| 67 | plus de quota, plus de tâche → `IDLE`, refus nommé | `crusher.rs:118-119` | `:73` | fidèle |
| 68 | bâtiment sans niveau : **aucun test Java** sur le niveau dans l'IA de ces trois métiers | — | `grep "getBuildingLevel" EntityAIWorkCrusher.java` → rien ; le niveau n'entre que dans `getMaxDailyQuantity()` (`BuildingCrusher.java:88-96`), que le concasseur ne lit pas | **rien à porter** (voir 5.4) |
| 69 | **fausse avant C1.** manque d'items pendant `crush` → `GATHERING_REQUIRED_MATERIALS` **avec** la demande (`needed`) écrite ; Java l'écrit dans `checkForItems` lui-même, donc aussi pour cet appelant | `crusher.rs:194-201` et `:253` (`state_of`) ; `state.rs:793-806` | `EntityAIWorkCrusher.java:126` puis `:169` (`return check`) ; `AbstractEntityAICrafting.java:489-495` | **corrigée** : le port écrivait `needed` seulement dans `queryItems`, l'état rendu par `:169` n'avait donc rien à ramasser |

---

## 4. Les appels au monde

| # | Constat | Preuve |
| ---: | --- | --- |
| 70 | **Aucune** lecture ni écriture du monde dans le dossier : le module n'importe ni `mod_api` ni aucun type du SDK | `grep -rn "mod_api\|horizon_mod" src/ai_work_02/*.rs` → une seule occurrence, dans un commentaire de `mod.rs:55` |
| 71 | Chaque lecture Java a un fait nommé : `furnace.getItem(slot)`, `isLit()`, `isBlockLoaded`, `getFurnaces()`, `getAllowedFuel()`, `hasBuildingEnoughElseCount`, `walkToWorkPos`, `getCurrentDailyQuantity`, `getSetting(...)` | `facts.rs` (champs `SmelterFacts`/`CrusherFacts`), chacun cité au-dessus de sa déclaration |
| 72 | Chaque écriture Java sort en mémoire : `needsCurrently` → `needed`, `transferX…` → `Transfer`, `setCurrentDailyQuantity(+1)` → `daily_increment`, `finishRequest` → `finished`, `addDelivery` → `delivered`, `getSecondaryOutputs` → `secondary_outputs` + `deliveries`, `addExperience` → `experience`, `serverTick` → `accelerated`, `removeFromFurnaces` → `dropped_from_module`, `createRequestAsync(StackList)` → `fuel_request_made` + `needed` | `state.rs:433-490`, `MANQUANT.md` #1-#3 |
| 73 | **Aucun de ces champs n'est lu hors de ce dossier** : l'hôte qui les applique n'existe pas encore dans le dépôt | `grep -rn "daily_increment\|dropped_from_module\|fuel_request_made" src/` → uniquement `ai_work_02/` |

Le point 73 n'est pas une API inventée (aucune règle n'appelle un hook qui n'existe pas) : c'est la
moitié hôte du contrat, qui reste à écrire. Ce qui serait un blocker — une valeur écrite dans une map
locale et perdue en fin de tick — n'existe pas ici : la mémoire est `Scene::memory`, que l'appelant
possède et relit après `tick`.

### 4.1 Les trois appels d'hôte que le module ignore sans le dire

| # | Appel Java | Où | Verdict |
| ---: | --- | --- | --- |
| 74 | `StatsUtil.trackStatByName(building, getCraftingStatName(), …)` et son frère `recordSmeltingBuildingStats` — plus les deux noms de statistique que seul le cuisinier change (`ITEMS_BAKED_DETAIL`, `FOOD_COOKED_DETAIL`) | `AbstractEntityAICrafting.java:141-149`, `AbstractEntityAIRequestSmelter.java:756-759`, `EntityAIWorkChef.java:36-49` | **absent, non déclaré avant cet audit** → ajouté à `MANQUANT.md` #11 |
| 75 | `worker.getCitizenData().setVisibleStatus(WORKING / CRUSHING)` | `AbstractEntityAICrafting.java:277`, `EntityAIWorkCrusher.java:65`, `:108` | absent, purement visuel → `MANQUANT.md` #11 |
| 76 | `worker.setCanPickUpLoot(true)` dans les trois constructeurs | `AbstractEntityAICrafting.java:171`, `EntityAIWorkCrusher.java:53` | absent : c'est un drapeau du citoyen, pas une décision d'IA → `MANQUANT.md` #11 |

### 4.2 La durée de vie des sorties de mémoire

`WorkAi::tick` remet à zéro `refusal` et `delay` avant chaque tick (`state.rs:627-628`) ; les autres
sorties ne le sont pas. Java tranche pour `needsCurrently` : c'est un **champ** de l'IA, jamais remis
à zéro dans les trois classes de cette tranche (`AbstractEntityAIBasic.java:156`, écrit aux quatre
endroits cités) — donc `needed` qui persiste est fidèle. Pour `transfer`,
`dropped_from_module`, `finished` et `daily_increment`, Java **n'a pas de champ** (il agit dans la
méthode) : deux contrats sont possibles et aucun ligne ne les sépare —
(a) l'hôte consomme puis remet à `None` / `0` lui-même ; (b) `tick` les efface au départ comme
`delay`. Le port applique (a) sans le dire ; je n'ai pas changé ce point, c'est une décision
d'orchestrateur, et le risque concret est un transfert appliqué deux fois.

---

## 5. Les tests, et ce qu'ils affirment

Quatre-vingt-douze tests dans les quatre fichiers (`grep -c "#\[test\]"` : 23 + 16 + 21 + 32, dont
`a_crush_that_needs_items_says_which_ones` ajouté ici). Chacun a été relu contre la ligne Java qu'il
cite ; **aucun n'affirme quelque chose que le Java contredit**. Trois familles méritent d'être
nommées :

- les trois tests de trajectoire (`a_chef_walks_the_java_state_suite`, `a_chef_fills_then_retrieves`,
  `a_crusher_goes_from_idle_to_crush`) affirment une **suite d'états**, pas un nombre de ticks ; la
  suite est celle que Java produit (`:164` → `:290` → `:316` → `:421` → `:503` → `:493-497`), le
  nombre de ticks dépend de `ENTITY_AI_TICKRATE` et n'est pas affirmé ;
- `the_zero_request_branch_is_preempted_by_the_limit_check` affirme l'inatteignabilité de
  `EntityAIWorkCrusher.java:158-161` : c'est exact, `:121` renvoie `START_WORKING` avant ;
- `a_stale_block_hides_the_intruders_behind_it` affirme l'arrêt de boucle de `:595-599` — la lecture
  littérale de Java, y compris son effet de bord (un intrus derrière un bloc mort n'est pas vu).

### 5.1 à 5.4 — non vérifiables depuis ce dossier

1. **L'entrée en `INVENTORY_FULL` et `dumpInventory`** (`AbstractEntityAIBasic.java:225-226`) vivent
   dans `src/ai/worker.rs` (autre énuméré, autre machine). Je peux lire qu'elles y sont
   (`worker.rs:863-878`), pas vérifier qu'un hôte les fait tourner avec cette machine-ci.
2. **`requestQty` en `int`** : `(dailyLimit − currentDailyQuantity) * 2` déborde au-delà de
   `1 073 741 823`. Le GUI autorise `Integer.MAX_VALUE` au niveau 5 (`BuildingCrusher.java:90-93`) :
   Java rend alors un nombre négatif, `:158` renvoie `START_WORKING` et **le concasseur ne demande
   jamais d'items** ; le port sature et demande 64. Divergence réelle mais seulement au-delà d'un
   quota que personne ne pose, et « corriger » voudrait dire reproduire un débordement. **Non
   corrigé, dit ici.**
3. **`MathUtils.RANDOM` et `walkToBuilding`/`walkToWorkPos`** : ce sont des faits d'hôte
   (`coin_a`, `coin_b`, `pick`, `at_building`, `walked_to_furnace`). Leur polarité est vérifiée
   (`AbstractEntityAIBasic.java:757-766` : `true` à l'arrivée, `false` en route), leur valeur ne
   l'est pas.
4. **« bâtiment sans niveau »** : aucune ligne Java de ces trois IA ne teste le niveau du bâtiment.
   Le seul usage est `getMaxDailyQuantity()` (`BuildingCrusher.java:88-96`), qui sert au GUI et au
   cribleur, pas au concasseur. Il n'y a donc pas de condition d'arrêt à porter — c'est une prémisse
   de la mission qui ne correspond à aucune ligne.

---

## 6. Écarts connus, non corrigés (le Java laisse deux formes, ou c'est un autre dossier)

| # | Écart | Pourquoi je ne corrige pas |
| ---: | --- | --- |
| E1 | `state.rs` délègue à `crate::ai_build::crafter` ; deux de ses citations sont fausses (`crafter.rs:68-71` cite `AIWorkerState.java:69/73/77`, `crafter.rs:756` cite `:648-654`, `crafter.rs:850-851` cite `:635`/`:636`) | fichier d'un autre agent, non modifiable ici |
| E2 | `module.improveRecipe` (`AbstractEntityAICrafting.java:612-616`) n'est porté nulle part, pas même en mémoire | appel d'hôte qui n'a pas de champ ; nommé en `MANQUANT.md` §11 (dernier paragraphe), pas encore modélisé |
| E3 | `getInput().get(0)` contre `getCleanedInput().get(0)` pour la demande du concasseur (`EntityAIWorkCrusher.java:162`) | déjà dit en `RAPPORT.md` C13 ; `Recipe` ne porte qu'une entrée |
| E4 | `checkForItems` écrit `needsCurrently` aussi quand `craft` (`:563`) rend `START_WORKING` ; le port ne l'écrit pas là | l'état rendu n'est pas `GATHERING`, la valeur serait morte puis réécrite par `QUERY_ITEMS` ; Java la laisse traîner, le port non — sans effet observable |
| E5 | `afterDump` ne porte pas le filet `IN_PROGRESS` (`:681-695`) | déjà dit en `MANQUANT.md` #9 : le fait `currentRequest.getState()` n'existe pas |
