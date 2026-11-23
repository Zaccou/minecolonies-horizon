# Audit de fidélité — `src/ai_work_11`

Trois buts d'IA audités contre le Java de MineColonies 1.20.1 : l'éleveur de porcs
(`EntityAIWorkSwineHerder.java`, 47 lignes), le cuisinier (`EntityAIWorkCook.java`, 438)
et le livreur (`EntityAIWorkDeliveryman.java`, 662). Méthode des quatre audits
précédents : chaque affirmation du port est confrontée au fichier et à la ligne qu'elle
cite ; le Java décide, le test suit.

Six écarts trouvés, tous corrigés. Aucun n'était une coquille : trois sont des **règles**
(une durée, une cible, un compteur), deux des **messages que Java n'envoie pas**, un le
défaut de liste (b) du brief.

---

## 1. Tableau des règles vérifiées

### 1.1 Le cuisinier — constantes et formules

| # | Ce que le port dit | Ligne Java | Verdict |
| ---: | --- | --- | --- |
| 1 | `SATURATION_TO_SERVE = 16` | `EntityAIWorkCook.java:59` | OK |
| 2 | `SERVE_DELAY = 30` pour les deux cibles de service | `:64`, `:96`, `:97` | OK |
| 3 | `LEVEL_TO_FEED_PLAYER = 10`, `getFoodLevel() < 10` | `:69`, `:343` | OK |
| 4 | `FEEDING_ATTEMPTS = 10` | `:192` | OK |
| 5 | `PORTION_FACTOR = 1,5`, `ceil(qty × 1,5)` | `:239` | OK |
| 6 | `AVERAGE_SATURATION = 10`, `FULL_SATURATION = 60` | `CitizenConstants.java:43`, `:53` ; `ICitizenData.java:30` | OK |
| 7 | `SLOT_PER_LINE = 9`, limite `max(1, niveau²) × 9` | `Constants.java:163`, `EntityAIWorkCook.java:143` | OK |
| 8 | `isSmeltable` = `ISCOOKABLE && menu.contains(résultat)` | `:130-134` | OK |
| 9 | `reachedMaxToKeep` = parent `\|\|` nourriture gardée > limite (et `>` strict) | `:136-147`, parent `:117-121` | OK |
| 10 | portion = `ceil(trunc(max(1, (60 − sat) / valeur)) × 1,5)` | `:236-239` | OK |
| 11 | items sur place = `min(10, ceil((60 − sat) / valeur))`, plancher 1 | `:192-211` | OK |
| 12 | `transferFoodUpToSaturation` : `round(ceil((16×n − trouvé) / nutrition))`, pile entière ou complément | `InventoryUtils.java:3219-3278` | OK |
| 13 | `getActionsDoneUntilDumping() = 1` | `:427-431` | OK |
| 14 | `getSmeltAbleClass` = `new Food(STACKSIZE, niveau)` | `:433-437` | OK |
| 15 | `shouldBeFed` : pas au travail, `<= 10`, pas `justAte` | `:419-425` | OK |
| 16 | logement trop beau = `niveau maison > niveau hutte + 1`, et on sert quand même | `:231-234` | OK |

### 1.2 Le cuisinier — séquence, compteurs, messages

| # | Ce que le port dit | Ligne Java | Verdict |
| ---: | --- | --- | --- |
| 17 | `startWorking` : marche → carburant vide → aucun four → `checkForImportantJobs` → carburant usé → produit → quatre comptes → `checkIfAbleToSmelt` | `AbstractEntityAIUsesFurnace.java:182-261` | OK |
| 18 | les six cibles héritées et leurs cadences 5/60/5/20/5/5 | `:77-82` | OK |
| 19 | `checkForImportantJobs` : joueurs mis en file, menu à partir du niveau 3, citoyens dans l'ordre du monde, citoyens **avant** joueurs | `EntityAIWorkCook.java:338-412` | OK |
| 20 | la file n'est jamais vidée avant d'être remplie (doublons possibles) | `:347`, `:379` | OK |
| 21 | `serveFoodToCitizen` : huit branches dans l'ordre du Java, `poll()` à `:184` avant le test de plat de `:220` | `:163-249` | OK |
| 22 | `serveFoodToPlayer` : sept branches, `count <= 0` vide la file | `:255-304` | OK |
| 23 | « une sortie de four compte **une** action » | `EntityAIWorkCook.java:120` **+** `AbstractEntityAIUsesFurnace.java:411` | **CORRIGÉ** (C1) — elle en compte **deux** |
| 24 | « `requestSmeltable` = `Start::ask_food`, c'est-à-dire `FURNACE_USER_NO_FOOD` parce que le menu est vide » | `AbstractEntityAIUsesFurnace.java:237-240` + `EntityAIWorkCook.java:153-156` | **CORRIGÉ** (C2) — deux règles dans un seul booléen |
| 25 | `Refusal::NoFoodInMenu` nomme la branche du menu vide | `:153-156` | **CORRIGÉ** (C2) — la branche ne s'arrête pas : le refus était mort |
| 26 | retour de `INVENTORY_FULL` vers `IDLE` à `STANDARD_DELAY` (5) | `AbstractEntityAIBasic.java:226` (cible `dumpInventory`, cadence **20**), `:1213-1222` | **CORRIGÉ** (C4) |
| 27 | retour de `GATHERING_REQUIRED_MATERIALS` vers **`IDLE`** à 5 | `:242` (cible `getNeededItem`, `TICKS_SECOND`), `:323-326` (`getStateAfterPickUp` → `START_WORKING`) | **CORRIGÉ** (C4) |

### 1.3 L'éleveur de porcs

| # | Ce que le port dit | Ligne Java | Verdict |
| ---: | --- | --- | --- |
| 28 | la classe n'enregistre aucune cible, constructeur `super(job)` | `EntityAIWorkSwineHerder.java:20-23` | OK |
| 29 | `getButcheringAttackDamage = max(1, compétence / 10)` (division réelle) | `:42-46` | OK |
| 30 | `getExpectedBuildingClass` seul, aucun état | `:36-40` | OK |
| 31 | `RENDER_META_WORKING` sauf en `IDLE`, carotte concaténée sans séparateur | `:25-34` | OK |
| 32 | `canEat` refuse la carotte | `BuildingSwineHerder.java:54-62` (le port citait `:59-66`) | **CORRIGÉ** (C5) |
| 33 | les huit cibles d'élevage, cadences 1/20/20/80/40/20/20/20 | `AbstractEntityAIHerder.java:139-148`, `:81-83` | OK |
| 34 | `getActionsDoneUntilDumping() = 10` | `:152-156` | OK |
| 35 | le porc frappe toujours (pas de tirage), la poule non | `:805-838`, `EntityAIWorkChickenHerder.java:67` | OK |
| 36 | `NEEDS_ITEM` → `IDLE` à `STANDARD_DELAY` (5) | `:238` (`waitForRequests`, **40**), `:736-739` | **CORRIGÉ** (C4) |
| 37 | `PAUSED` → `IDLE` par « `bePaused` » | `:251` (`!isPaused()` → `IDLE`, 20) ; `bePaused` est `:255`, rend `null` | **CORRIGÉ** (C4) |
| 38 | `GATHERING_REQUIRED_MATERIALS` → **`IDLE`** à 5 | `:242`, `:323-326` → `START_WORKING`, 20 | **CORRIGÉ** (C4) |
| 39 | retour de `INVENTORY_FULL` à 5 | `:226` → 20 | **CORRIGÉ** (C4) |

### 1.4 Le livreur

| # | Ce que le port dit | Ligne Java | Verdict |
| ---: | --- | --- | --- |
| 40 | six cibles, cadences 1 / 100 / 5 / 5 / 5 / 20 | `EntityAIWorkDeliveryman.java:117-122`, `:62-72` | OK |
| 41 | `checkIfExecute` est une **porte**, pas une décision | `:118`, `:638-661` | OK |
| 42 | `DUMPING` avant une livraison (`:615-621`), sac plein en collecte (`:156-161`), priorité ≥ 10 après collecte (`:188-191`) | idem | OK |
| 43 | `PRIORITY_FORCING_DUMP = 10`, `SLOT_HAND = 0` | `:74-82` | OK |
| 44 | `MIN_DISTANCE_TO_WAREHOUSE = 5` cité comme constante | `:60-62` | OK — déclarée et **jamais lue** en Java |
| 45 | limite de sac = `2^(niveau−1) + 1` piles, aucune au niveau max | `:264-276` | OK |
| 46 | livraisons parallèles = `1 + secondaire / 5`, 1 sans titulaire | `JobDeliveryman.java:511-518` | OK |
| 47 | le livreur n'a pas de seuil d'actions | `AbstractEntityAIBasic.java:415` | OK |

### 1.5 Mécanique partagée

| # | Ce que le port dit | Ligne Java | Verdict |
| ---: | --- | --- | --- |
| 48 | « les **cinq** états qui refusent l'interruption sont `DELIVERY`, `DUMPING`, `HERDER_BREED`, `HERDER_BUTCHER`, `INVENTORY_FULL` » | `AIWorkerState.java:262`, `:272`, `:357`, `:362`, **`:372`**, `:23` | **CORRIGÉ** (C3) — six : `HERDER_FEED` manquait |
| 49 | `okay_to_eat` des états de base (`IDLE`, `START_WORKING`, `INVENTORY_FULL`, `FILL_UP_FURNACES`, `GATHERING…`, les deux récupérations) | `:15`, `:31`, `:23`, `:305`, `:310`, `:315`, `:325` | OK |
| 50 | `inventoryNeedsDump` : pas `INVENTORY_FULL`, interruptible, plein ou compteur, jamais un livreur | `AbstractEntityAIBasic.java:409-416` | OK |
| 51 | le troisième terme de `:414`, `wantInventoryDumped()`, n'est surchargé par aucun des trois métiers | `:435-438` (base : `false`) ; seuls `EntityAIWorkFarmer.java:157` et `EntityAIWorkUndertaker.java:507` le touchent | OK |
| 52 | seuil de vidage 10 / 1 / aucun | `AbstractEntityAIHerder.java:152-156`, `EntityAIWorkCook.java:427-431`, `:415` | OK |
| 53 | `TICKS_SECOND = 20`, `STACKSIZE = 64`, `STANDARD_DELAY = 5` | `Constants.java:21`, `:23` ; `AbstractEntityAIBasic.java:100` | OK |
| 54 | l'observation servie est celle de la **tête** de la file | `:172`, `:179` (`peek()`), `:263`, `:270` ; `poll()` `:184`, `:275` | **CORRIGÉ** (C6) |

### 1.6 Les trois défauts déjà payés ailleurs

| Défaut | Ici |
| --- | --- |
| (a) scan de bloc sans filtre « chargé » | **absent** : les six cibles de four du cuisinier passent par `crate::ai_work_04::smelter`, dont `furnaces_with_entity()` filtre `entity` (`AbstractEntityAIUsesFurnace.java:133`, `:161`, `:325`). Le module n'a aucun scan propre. |
| (b) deux listes qui ne coïncident pas | **présent** → C6 : `facts.citizen_target` / `player_target` (l'observation) et `memory.citizens_to_serve` / `players_to_serve` (la file) pouvaient désigner deux personnes différentes, et le port servait l'observation. |
| (c) durée de cible recopiée | **présent, quatre fois** → C4 : les quatre retours d'état de base étaient à `STANDARD_DELAY` (5) au lieu de 20 / 40 / 20 / 20. |

---

## 2. Les corrigés

### C1 — Une sortie de four compte deux actions, pas une

**Symptôme.** `cook::extraction()` rendait `actions: 1`, et un commentaire
(`:410` `extractFromFurnace` **puis** `:411` `incrementActionsDoneAndDecSaturation`)
présentait les deux lignes comme un seul incrément.

**Le Java.** Le cuisinier surcharge `extractFromFurnace` et y appelle
`incrementActionsDoneAndDecSaturation()` (`EntityAIWorkCook.java:120`) ; le parent
`retrieveSmeltableFromFurnace` l'appelle **encore** après l'extraction
(`AbstractEntityAIUsesFurnace.java:410-411`). Deux incréments de `job.actionsDone` et
deux `decreaseSaturationForAction()` pour un produit sorti. C'est exactement la paire
`EntityAIWorkSmelter.java:145` + `:411` que `crate::ai_work_04` compte déjà à **deux**
(son `RAPPORT_AUDIT.md`, règle 42) : le port se contredisait d'un module à l'autre.

**Changement.** `cook::extraction()` → `Extraction { xp: 2.0, actions: 2 }`, avec les
deux lignes citées séparément ; `extractFromFurnace` reste à 2,0 d'expérience (une fois).

**Tests.** `cook::tests::a_product_out_of_the_furnace_counts_two_actions` (nouveau) ;
`cook::tests::the_eight_cadences_and_the_saturation_constants_are_java_s` remplace
l'assertion fausse `extraction().actions == ACTIONS_UNTIL_DUMP` (qui confondait le
compteur d'une extraction et le seuil de vidage) par `== 2` **et** `!= ACTIONS_UNTIL_DUMP`.
Dans `tests.rs::the_cook_reaches_both_of_its_own_states_and_the_two_furnace_retrievals`,
l'attente `actions_done == 1` devient `== 2` : **c'était l'attente qui était fausse**, pas
la règle — le Java compte deux fois. Le cas carburant (`== 0`) reste juste :
`extractFuelFromFurnace` (`:97-102`) et `retrieveUsedFuel` (`:421-445`) n'incrémentent
rien.

### C2 — La requête de nourriture et le message ne sont pas la même règle

**Symptôme.** `Start::ask_food` valait « `requestSmeltable` a été appelé **et** c'est
`FURNACE_USER_NO_FOOD` », et `CookFacts::menu_empty` n'était lu par aucune règle. Le port
annonçait donc au joueur un message que Java n'envoie pas : « ton menu est vide » alors
que le menu était rempli.

**Le Java.** Deux conditions distinctes :
`if (amountOfSmeltableInBuilding + amountOfSmeltableInInv <= 0 && !reachedMaxToKeep())
requestSmeltable();` (`AbstractEntityAIUsesFurnace.java:237-240`) — la requête part
toujours ; et dans le corps du cuisinier,
`if (menuModule.getMenu().isEmpty() && worker.getCitizenData() != null)
triggerInteraction(FURNACE_USER_NO_FOOD, …)` (`EntityAIWorkCook.java:152-156`) — le message
exige **en plus** un menu vide.

**Changement.** `Start::ask_food` garde la requête ; nouveau champ
`Start::complain_no_food = ask_food && facts.menu_empty`, avec `:153` cité.
`Refusal::NoFoodInMenu` est **supprimé** : cette branche ne s'arrête pas (`requestSmeltable`
lève une interaction et rend la main), un refus y disait le contraire. C'était la deuxième
vérité de la même branche ; la plainte est un booléen, comme `POOR_MENU_INTERACTION`
(`Start::poor_menu`). Le compte de refus du module passe de « quatorze + deux erreurs
d'appelant » à « quatorze + trois » (voir C6).

**Tests.** `cook::tests::the_food_claim_needs_an_empty_menu_not_just_an_empty_furnace`
(nouveau : menu rempli ⇒ requête oui, plainte non ; menu vide ⇒ les deux) ;
`cook::tests::an_empty_menu_asks_for_food_without_changing_the_state` complété par
l'assertion `complain_no_food`. `tests.rs::a_scene_always_starts_with_no_refusal_and_no_effect`
utilisait `Refusal::NoFoodInMenu` pour prouver l'effacement du champ : remplacé par
`Refusal::Walking` (le test porte sur l'effacement, pas sur la variante).

### C3 — Six états refusent l'interruption, pas cinq

**Symptôme.** Le commentaire de `TradeState::okay_to_eat` listait cinq `false` et
omettait `HERDER_FEED`.

**Le Java.** `AIWorkerState.java:372` déclare `HERDER_FEED(false)`, comme ses voisins
`HERDER_BREED` (`:357`) et `HERDER_BUTCHER` (`:362`) — seul `HERDER_PICKUP` (`:367`) est
`true`. La **règle** était bonne (`crate::ai_work_09::state::okay_to_eat` rend bien
`false`) ; c'est le commentaire, et donc le compte annoncé, qui mentait — et aucun test de
ce module ne le vérifiait.

**Changement.** Commentaire corrigé (six, avec `:372` et la note « ses trois voisins
d'élevage ne sont pas tous verts »).

**Tests.** `state::tests::the_eat_flag_follows_each_constant_by_name` gagne
`assert!(!TradeState::Herd(HerderFeed).okay_to_eat())`.

### C4 — Les quatre retours d'état de base avaient la mauvaise cadence (et deux la mauvaise cible)

**Symptôme.** Six transitions de « handover » étaient en `STANDARD_DELAY` (5) :

| Module | Transition | Port | Java |
| --- | --- | --- | --- |
| cuisinier | `INVENTORY_FULL` → `IDLE` | 5 | `AbstractEntityAIBasic.java:226` : `new AITarget(INVENTORY_FULL, this::dumpInventory, 20)` |
| cuisinier | `GATHERING_REQUIRED_MATERIALS` → **`IDLE`** | 5 | `:242` : cadence `TICKS_SECOND` (20), et la cible est **`START_WORKING`** (`:323-326`) |
| éleveur | `INVENTORY_FULL` → `IDLE` | 5 | 20 (`:226`) |
| éleveur | `NEEDS_ITEM` → `IDLE` | 5 | **40** (`:238`, `new AITarget(NEEDS_ITEM, this::waitForRequests, 40)`) |
| éleveur | `PAUSED` → `IDLE` | 20 | 20, mais la règle nommée n'était pas la bonne (voir plus bas) |
| éleveur | `GATHERING_REQUIRED_MATERIALS` → **`IDLE`** | 5 | 20, et vers **`START_WORKING`** |

Deux défauts distincts, et le second est le plus grave : `getNeededItem` finit sur
`getStateAfterPickUp()` (`:323-326`), que **ni** `AbstractEntityAIUsesFurnace` **ni**
`AbstractEntityAIHerder` ne surchargent — la réponse est donc `START_WORKING`. Le port
renvoyait en `IDLE`, c'est-à-dire faisait refaire au citoyen le trajet `IDLE` →
`START_WORKING` que Java ne fait pas. `crate::ai_work_04` avait déjà la bonne réponse
(`SmeltState::StartWorking`, cadence 20) : les deux modules se contredisaient.

Quant à `PAUSED` : `:251` est `new AITarget(PAUSED, () -> !this.isPaused(), () -> IDLE,
TICKS_SECOND)` — c'est lui qui sort de pause ; `bePaused` est `:255` (cadence 10), fait
flâner le citoyen et rend `null` (`:1851-1870`). La ligne citée et l'effet étaient bons, le
nom de la règle désignait la voisine qui ne sort d'aucun état : renommée
`resumeFromPause`.

**Changement.** `cook::register_handover` et `swine::register_handover` réécrits aux
cadences du Java (20 / 40 / 20 / 20), avec la cible `START_WORKING` pour la collecte ; le
40 vient de `crate::ai_work_09::WAIT_FOR_REQUESTS_DELAY` (pas d'une cinquième copie) ;
`swine.rs` n'importe plus `STANDARD_DELAY`.

**Tests.** `cook::tests::the_two_base_handovers_use_the_java_s_targets_and_rates` et
`swine::tests::the_four_base_handovers_use_the_java_s_targets_and_rates` (nouveaux) :
cadence de chaque règle **et**, pour la collecte, la cible `START_WORKING` lue dans
`Action::Fixed` — plus l'assertion qu'aucune règle `bePaused` n'existe dans la table, qui
documente le piège.

### C5 — Ligne citée de `BuildingSwineHerder.canEat`

**Symptôme.** Le port citait `BuildingSwineHerder.java:59-66` ; la méthode est à
`:54-62` (`:59` est le `return false` du cas carotte).

**Changement.** Commentaire et test corrigés. Aucune règle ne bouge : `canEat` rend
`false` sur la carotte et `super.canEat` sinon.

**Tests.** `swine::tests::a_pig_herder_does_not_eat_its_breeding_item` (commentaire de
ligne seule).

### C6 — L'observation servie doit être celle de la tête de la file (défaut (b))

**Symptôme.** La file du cuisinier est une file d'**identifiants**
(`CookMemory::citizens_to_serve`) et l'observation de la personne servie arrive dans les
faits (`CookFacts::citizen_target` / `player_target`). Rien ne vérifiait que les deux
désignaient la même personne : un appelant qui remplissait l'observation d'un autre
citoyen faisait servir celui-là, sans un mot.

**Le Java.** Il n'a pas ce cas : `citizenToServe.peek()` (`:172`, `:179`) et
`playerToServe.peek()` (`:263`, `:270`) rendent la tête **par construction**, et le
`poll()` de `:184` / `:275` la sort juste après.

**Changement.** Nouveau refus `Refusal::TargetIsNotTheHead`, vérifié au début de
`serve_food_to_citizen` et de `serve_food_to_player` (`memory.first_citizen()` /
`first_player()`, ce dernier ajouté) ; troisième erreur d'appelant du module, nommée comme
les deux autres (`java()` dit « pas une branche Java »).

**Tests.** `cook::tests::an_observation_of_a_citizen_who_is_not_the_head_is_refused`
(nouveau) : file `[4, 5]`, observation du 5 ⇒ refus, aucun effet, file intacte ; puis
l'observation du 4 sert normalement. `state::tests::every_refusal_names_a_file_and_a_key`
étendu aux trois erreurs d'appelant.

---

## 3. Ce que je n'ai pas établi

1. **`feed_items` suppose une seule valeur nutritive.** Java rappelle
   `FoodUtils.getBestFoodForCitizen` à chaque tour de `:192-211`, donc les dix items
   consommés peuvent venir de piles différentes et valoir des points différents. Le port
   calcule le nombre d'items avec la valeur du plat observé (`ServeCitizen::food_value`) et
   ne dit pas *lesquels*. Corriger demanderait une liste `(valeur, count)` et un `Effect`
   qui la porte ; ce n'est pas fait, et le fait est documenté dans `facts.rs`.
2. **`FoodUtils` (200 lignes de score) et `InventoryUtils.hasItemInProvider` ne sont pas
   portés.** Le port lit leurs réponses (`has_best_option`, `food_in_building`,
   `has_menu_food`, `building_has_menu_food`). Je n'ai pas vérifié que l'appelant calcule
   `food_kept` avec le même filtre que `:144-146`
   (`EDIBLE && canEatLevel(niveau − 1)`, plafonné à `maxStackSize × 6`) : c'est une
   promesse de l'interface de faits, pas une règle de ce module.
3. **`canEatLevel(building.getBuildingLevel() - 1)`** vaudrait `-1` pour une hutte de
   niveau 0 en Java. Le port n'a pas ce cas (le filtre est chez l'appelant) ; je n'ai pas
   cherché ce que fait `canEatLevel` sur `-1`.
4. **`crate::ai_work_09::register_handover` garde `GATHERING_REQUIRED_MATERIALS → IDLE`**
   (cadence 20, correcte) là où le Java rend `START_WORKING`. Ce module ne diverge donc
   plus seulement de Java, il diverge aussi de son voisin : `ai_work_09` a le même défaut
   que C4 pour la **cible**, pas pour la cadence. Hors périmètre d'écriture
   (`src/ai_work_11` seulement) — à corriger dans son propre audit.
5. **Les effets de bord du livreur** (`setWorking(true/false)` `:643`/`:653`,
   `setVisibleStatus`, `setDelay(WALK_DELAY)` `:147`, `:306`, `:600`) ne sont pas des états
   et ne sont pas portés : `crate::ai_build::delivery` ne les modélise pas non plus, et je
   ne les ai pas ajoutés ici (ce serait une septième copie d'une décision qui vit là-bas).
6. **`dumpInventory` / `getNeededItem` ne sont pas rejoués.** Les deux retours de C4 sont
   des `goto` qui tiennent lieu de la cible Java complète (comme dans `ai_work_04`) : le
   corps de `dumpInventory` (vidage, `createPickupRequest`, `clearActionsDone`) et celui de
   `getNeededItem` (chemin, `tryTransferFromPosToWorkerIfNeeded`, `pickUpCounter`) restent
   chez l'appelant. Ce que le module décide, c'est la cible et la cadence — désormais les
   bonnes.
7. **Aucune compilation n'a été lancée** (consigne : l'hôte est partagé). Les six corrigés
   sont relus ligne à ligne contre le Java, mais la preuve d'exécution manque encore.

---

## 4. Fichiers touchés

Tous dans `src/ai_work_11/` :

| Fichier | Ce qui change |
| --- | --- |
| `cook.rs` | C1 (`extraction()` à 2 actions, doc), C2 (`Start::complain_no_food`, `ask_food` redocumenté, `complain_no_food` posé dans `start_working`), C4 (`register_handover` : cibles et cadences), C6 (garde de tête dans les deux `serve_*`) ; quatre tests ajoutés, deux modifiés |
| `swine.rs` | C4 (`register_handover` réécrit : 20/40/20/20, `resumeFromPause`, collecte vers `START_WORKING`), C5 (ligne de `canEat`), import `STANDARD_DELAY` retiré ; un test ajouté, un commentaire de test corrigé |
| `state.rs` | C2 (`Refusal::NoFoodInMenu` supprimé de l'énumération, de `java()` et de `key()`), C3 (compte des `false` corrigé), C6 (`Refusal::TargetIsNotTheHead` ajouté aux deux tables) ; deux tests étendus |
| `facts.rs` | C2 (doc de `CookFacts::menu_empty`), C6 (`CookMemory::first_player`) |
| `tests.rs` | C1 (`actions_done == 2`, attente fausse signalée), C2 (`Refusal::Walking` au lieu de `NoFoodInMenu`) |
| `mod.rs` | comptage des refus du module (« trois » erreurs d'appelant) |
| `MANQUANT.md` | `FURNACE_USER_NO_FOOD` → `Start::complain_no_food` ; `extraction()` → 2 actions |
| `RAPPORT.md` | ligne `requestSmeltable` : deux champs, plus de `Refusal::NoFoodInMenu` |
| `RAPPORT_AUDIT.md` | ce fichier |

Rien hors de `src/ai_work_11/` : `ai_work_04`, `ai_work_09`, `ai_build::delivery`, `crate::ai`
n'ont pas été modifiés (leurs défauts éventuels sont signalés en §3).
