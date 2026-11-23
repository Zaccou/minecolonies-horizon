# `src/ai_work_04` — audit de fidélité contre le Java de MineColonies

Audit d'un module **déjà porté** : `src/ai_work_04` (scieur, cribleur, fondeur). Rien de neuf n'a été
porté. Chaque affirmation du module a été confrontée à la ligne Java qu'elle cite ; l'écart est noté
quand la ligne ne dit pas ce que le commentaire (ou le code) affirme.

**Verdict court** : aucune des règles de décision (ordre des branches, bornes, refus, durées) n'est
fausse — elles avaient été re-dérivées par la relecture précédente (`RAPPORT_FIDELITE.md`, D1-D7), et
mes contre-vérifications les tiennent. Ce qui restait faux est **dans ce que le port dit de Java** :
trois refus qui ne citent qu'un de leurs deux sites, deux faits dont la doc décrit l'inverse (ou le
complément) de ce que le champ porte, quatre compteurs faux (« trois des sept cibles », « une chance sur
cent », « quatre sorties de `getRecipe` », « soixante-neuf tests »), et un argument de requête appelé
« minimum gardé » alors que Java l'appelle `leftOver` et met un `1` à côté. Treize corrections, quatre
tests ajoutés (plus un test existant étendu), tous dans `src/ai_work_04`.

Rien n'a été compilé (consigne) : le module est relu à la main, `port-check ai_work_04` reste à lancer.

---

## 1. Méthode

Pour chaque règle, dans cet ordre :

1. ouverture du `fichier.java:ligne` cité, en lecture seule, jamais une recopie du commentaire ;
2. re-dérivation de la règle depuis le Java seul : borne, ordre des tests, constante, cas vide, ce que
   chaque `return` rend ;
3. comparaison avec le Rust. Un écart n'est retenu que si une ligne Java contredit le port ;
4. quand un test portait l'attente fausse, c'est le test qui est réécrit — **aucune attente de test
   n'a été modifiée pour faire passer du code** dans cet audit (aucun test existant ne se contredisait
   avec le Java ; les quatre tests ajoutés pinent une correction, ils n'en remplacent aucun, et le seul
   test étendu voit ses assertions s'ajouter, jamais changer).

Sources ouvertes : `crafting/EntityAIWorkSawmill.java` (45 l.), `crafting/EntityAIWorkSifter.java`
(223), `crafting/EntityAIWorkSmelter.java` (239), `crafting/AbstractEntityAICrafting.java` (785),
`workers/AbstractEntityAIUsesFurnace.java` (507), `workers/AbstractEntityAIBasic.java`,
`workers/AbstractEntityAISkill.java` (vérifié : **aucune** cible ajoutée, donc la table du fondeur est
bien `AIB` + les six + `BREAK_ORES`), `api/util/ItemStackUtils.java`, `api/util/InventoryUtils.java`,
`api/util/constant/Constants.java`, `api/entity/ai/statemachine/states/AIWorkerState.java`,
`core/colony/buildings/workerbuildings/BuildingSifter.java`, `BuildingSmeltery.java`,
`core/colony/buildings/modules/FurnaceUserModule.java`, `api/colony/requestsystem/requestable/StackList.java`,
`core/colony/requestable/SmeltableOre.java`.

---

## 2. Tableau des règles vérifiées

Verdicts : `OK` (la ligne Java dit ce que le port dit), `CORRIGE` (le port disait autre chose, corrigé
ici), `MANQUE` (Java le fait, le port ne le porte pas — avec la raison).

### 2.1 Cribleur — `sifter.rs`, `facts.rs`

| # | Ce que le port dit | Ligne Java | Verdict |
| ---: | --- | --- | --- |
| 1 | quota = `niveau² × 64`, `i32::MAX` dès le niveau 5 | `BuildingSifter.java:80-90` (`:22`, `:32`, `:84`, `:87`) | OK |
| 2 | `sift_hits` = `50 − eff(niveau)/2 + 1`, division entière | `EntityAIWorkSifter.java:188` + `AbstractEntityAIBasic.java:682-685` | OK |
| 3 | `sift_ticks` = coups × 10 | `:47` (`TICK_DELAY`), `:73` | OK |
| 4 | `has_work_to_do` = `super ‖ quota non épuisé` | `:97-100` + `AbstractEntityAICrafting.java:261-264` | OK |
| 5 | quota atteint → `IDLE`, **avant** la marche | `:110-113` | OK |
| 6 | `!walkToBuilding()` → reste en `SIFT` | `:115-118` | OK |
| 7 | `!hasSpace()` → `INVENTORY_FULL` | `:120-123` | OK |
| 8 | mesh dans les poches d'abord, message/délai ensuite, puis `START_WORKING` | `:133-146` (`:133`, `:135-140`, `:141-146`) | OK |
| 9 | recette incomplète → oubliée, état tenu | `:166-170` | OK |
| 10 | `progress++` puis `progress > seuil` | `:186-188` | OK |
| 11 | sortie : quota +1 **puis** lecture du quota incrémenté, `progress = 0` | `:190-192` | OK |
| 12 | vidage si `quota ≥ max` **ou** tirage `< 10` | `:192` (`CHANCE_TO_DUMP_INV = 10`, `:52`) | OK |
| 13 | `fullfillRecipeAndCopy == null` → recette oubliée, état tenu | `:199-203` | OK |
| 14 | mesh dans les poches = `incrementActionsDone()` (pas de saturation) | `:138` | OK |
| 15 | pas de mesh : `setDelay(100)` **et** `progress = 0` | `:144`, `:156` | OK |
| 16 | cibles 20 / 20 / 5 / 10 | `AbstractEntityAICrafting.java:164-166`, `:73` | OK |
| 17 | `afterDump` à 20 ticks (et non 1) | `AbstractEntityAIBasic.java:226`, `:1213-1222` | OK |
| 18 | `CHANCE_TO_DUMP_INV` : « one draw in a hundred » | `:52` dit **10**, `:192` dit `nextInt(100) < 10` | **CORRIGE** (C9) |
| 19 | « the nine exits of `sift` » | `:107-222` a **huit** `return` (et l'enum en a dix) | **CORRIGE** (C10) |
| 20 | tableaux `ALL` « in Java's declaration order » | `AIWorkerState.java:15/23/31/546` : `IDLE`, `INVENTORY_FULL`, `START_WORKING`, … | **CORRIGE** (C11) |

### 2.2 Fondeur — `smelter.rs`, `facts.rs`

| # | Ce que le port dit | Ligne Java | Verdict |
| ---: | --- | --- | --- |
| 21 | `acceleration_ticks` = `(niveau/10) × 2` | `AbstractEntityAIUsesFurnace.java:285` | OK |
| 22 | `reached_max_to_keep` = `slots vides <= 3` | `:117-121` + `:66` | OK |
| 23 | four à barres : `(!lit ∧ barres>0) ∨ barres>10 ∨ (barres>0 ∧ entrée=0)`, premier gagnant | `:129-149` (`:140-143`) | OK |
| 24 | four à carburant : `présent ∧ !autorisé` | `:156-173` (`:166`) | OK |
| 25 | `fuel_allowed` = `!isItemInList(...)` (doc du champ) | `:166` teste la négation, le champ porte l'affirmation | **CORRIGE** (C1) |
| 26 | métier important : main vidée, place, recette d'ore | `EntityAIWorkSmelter.java:155-177` | OK |
| 27 | `start_working` : 10 sorties dans l'ordre Java | `:182-261` (`:184`, `:193`, `:201`, `:210`, `:216`, `:223`, `:237`, `:242`, `:249`, `:254`, `:260`) | OK |
| 28 | demande d'ore bornée par `reachedMaxToKeep`, demande de carburant **non** bornée | `:237`, `:242` | OK |
| 29 | cueillette ore avant cueillette carburant (`else if`) | `:249`, `:254` | OK |
| 30 | `check_if_able_to_smelt` : les trois conditions, fours au contenu mixte ignorés | `:330-332` | OK |
| 31 | position dont le bloc n'est plus un `FurnaceBlock` → retirée | `:338-344` | OK (+ note C12) |
| 32 | `is_smeltable` : vide/pas-ore, cassable, dans la liste | `EntityAIWorkSmelter.java:186-197` | OK |
| 33 | `request_smeltable` : deux gardes, puis trois formes | `:202`, `:203-205`, `:208-211`, `:219-226`, `:229-235` | OK |
| 34 | fait « requête déjà couverte » = l'appel `hasBuildingEnoughElseCount(...)` | `:202` teste `… <= 0` : c'est un **complément** | **CORRIGE** (C2) |
| 35 | `ore_recipe` ne cite que `:81` | le module est interrogé **deux** fois : `:81` et `:169` | **CORRIGE** (C3) |
| 36 | `smelt_request_count` : « 64 × fours », et `MIN` appelé « minimum kept » | `:230-234` : `count = 64×fours`, `minCount = 1`, `leftOver = MIN` | **CORRIGE** (C4) |
| 37 | `break_ores` : 3 échecs → `IDLE`, réussite → état tenu | `:78-122` (`:85`, `:94`, `:103`, `:121`) | OK |
| 38 | `retrieve_product` : nulle → `START_WORKING`, pas arrivé → état, disparu/vide → oubli | `:388-413` (`:390-393`, `:395-398`, `:400-406`, `:408-412`) | OK |
| 39 | `retrieve_used_fuel` : idem, **sans** incrément d'action | `:421-445` (`:423-426`, `:428-431`, `:433-439`, `:441-444`) | OK |
| 40 | `fill_up_furnace` : 0 four, cible, bloc, arrivée, porte `:476`, deux transferts lus en séquence | `:452-499` (`:454-462`, `:464`, `:470-473`, `:476`, `:480-495`, `:497`) | OK |
| 41 | `Filled { entity: false }` ne poste pas de message | `:475-476` saute le bloc, `:497` efface `walkTo` | OK |
| 42 | deux incréments d'action pour une barre sortie | `EntityAIWorkSmelter.java:145` + `AbstractEntityAIUsesFurnace.java:411` | OK |
| 43 | `IDLE` sans condition, cadences 5/60/5/20/5/5/20 | `:76-82`, `EntityAIWorkSmelter.java:69` | OK |
| 44 | `afterDump` / `getStateAfterPickUp` à 20 / 20 | `AbstractEntityAIBasic.java:226`, `:242`, `:323-326` | OK |
| 45 | « `STANDARD_DELAY` (5) est la cadence de **trois** des sept cibles du four » | quatre : `:77`, `:79`, `:81`, `:82` | **CORRIGE** (C8) |
| 46 | `Furnace` : `entity`, `block_is_furnace`, `lit`, 3 slots, `fuel_allowed` | `:134`, `:137-138`, `:140`, `:166`, `:340`, `:464`, `:476` | OK |
| 47 | `smeltable_total` / `fuel_total` = bâtiment + inventaire | `:230-235` | OK |

### 2.3 États et refus — `states.rs`

| # | Ce que le port dit | Ligne Java | Verdict |
| ---: | --- | --- | --- |
| 48 | `SiftState` : 4 états, `SIFT` sans équivalent de base | `AIWorkerState.java:15`, `:23`, `:31`, `:546` | OK |
| 49 | `SmeltState` : 8 états, 4 présents dans la table de base | `:305`, `:310`, `:315`, `:325`, `:335` | OK |
| 50 | `InventoryFull` cite les deux métiers | `EntityAIWorkSifter.java:120-123` + `EntityAIWorkSmelter.java:162-165` | OK |
| 51 | `NothingToFill` cite `:347` **et** `:480-495` | `:347`, `:355-358`, `:480-495` | OK |
| 52 | `Walking` ne cite que le cribleur | le fondeur marche aussi : `:184-187` | **CORRIGE** (C5) |
| 53 | `NoFurnace` ne cite que `startWorking` | `fillUpFurnace` aussi : `:454-462` | **CORRIGE** (C6) |
| 54 | `FurnaceGone` ne cite que la récolte des barres | le carburant aussi : `:433-439` | **CORRIGE** (C7) |
| 55 | les 17 autres refus, un par ligne | vérifiés un à un | OK |

### 2.4 Scieur — `sawmill.rs`

| # | Ce que le port dit | Ligne Java | Verdict |
| ---: | --- | --- | --- |
| 56 | delta mesuré : zéro cible, zéro constante, zéro état | `EntityAIWorkSawmill.java:28-44` | OK |
| 57 | `CRAFTING` (icône + clé), `expected_building`, `craft_visible_status` | `:20-21`, `:33-37`, `:39-44` | OK |
| 58 | `machine()` = la table de `ai_build::crafter`, pas une copie | `AbstractEntityAICrafting.java:160-170` | OK |
| 59 | « its four `getRecipe` exits, its seven `craft` exits » | `crafter.rs` en porte **huit et huit** (le dit aussi `mod.rs`) | **CORRIGE** (C12) |
| 60 | « sixty-nine tests possible with no world » | le module en compte **70** avant cet audit | **CORRIGE** (C13) |

---

## 3. Les correctifs

### C1 — `Furnace::fuel_allowed` disait l'inverse de ce qu'il porte

**Symptôme.** `facts.rs:260-262` :

```rust
/// `!fuelListModule.isItemInList(new ItemStorage(furnace.getItem(FUEL_SLOT)))`
/// (`:166`): a fuel the hut's filter does not know, which the worker takes back.
pub fuel_allowed: bool,
```

La citation est celle du **refus** (`!isItemInList`), le nom et l'usage sont ceux de
**l'autorisation** : `oven_to_retrieve_fuel_from` rend le four quand `fuel_present && !fuel_allowed`
(`smelter.rs:135`). Un hôte qui remplit le champ d'après la doc pose donc la négation de la négation :
il récupère le carburant autorisé et laisse l'intrus dans le four — l'inverse de `:166`.

**Java** — `AbstractEntityAIUsesFurnace.java:166` :
`if (!furnace.getItem(FUEL_SLOT).isEmpty() && !module.isItemInList(new ItemStorage(furnace.getItem(FUEL_SLOT))))`.

**Changement.** La doc du champ donne la question **positive** (`isItemInList`) et dit que la négation
appartient à la règle, pas à l'observation. Aucun changement de code : le code était juste.

**Test ajouté** — `facts::tests::the_fuel_flag_is_the_huts_answer_not_its_negation` : un four dont le
carburant est autorisé n'est jamais vidé, un four dont le carburant ne l'est pas l'est, et un four sans
carburant ne l'est pas non plus (`:166` est une conjonction).

### C2 — `smeltable_request_already_covered` citait la mesure, pas la comparaison

**Symptôme.** `facts.rs:368-370` donne comme définition du champ l'appel
`hasBuildingEnoughElseCount(building, s -> new SmeltableOre(1).matches(s), 1)` — qui rend **un compte** —
alors que le champ est un `bool` et que `request_smeltable` s'en sert pour **renoncer** à la requête.

**Java** — `EntityAIWorkSmelter.java:202` : la méthode entière est sous
`hasBuildingEnoughElseCount(...) <= 0 && …` ; donc renoncer correspond à un compte **strictement
positif**, c'est-à-dire au complément de la comparaison, pas à l'appel.

**Changement.** Doc réécrite : le champ vaut `hasBuildingEnoughElseCount(...) > 0`, et c'est la
négation de la garde Java.

**Test ajouté** — `facts::tests::a_hut_that_already_holds_an_ore_asks_for_none` : couvert → `None` ;
non couvert et liste d'ores vide → `Some(Demand::SmeltableOre)` (`:208-211`).

### C3 — `ore_recipe` : Java interroge le module deux fois, le port n'en citait qu'une

**Symptôme.** `facts.rs:358` : « `module.getFirstFulfillableRecipe(...)` (`EntityAIWorkSmelter.java:81`) ».
`:81` est `breakOres`. La **même** question est posée à `:169` par `checkForImportantJobs`, et c'est
elle qui décide d'entrer dans `BREAK_ORES` ; elle a son propre `getFirstFulfillableRecipe` et peut
répondre autre chose que `:81` (un tick les sépare).

**Changement.** Doc : les deux sites, et la raison pour laquelle **un** fait suffit (il est ré-observé à
chaque tick, jamais mis en cache par le port).

**Test** — aucun test n'est possible sans world pour un fait ré-observé ; le contrat est écrit, et
`break_ores` reste couvert par `the_ore_breaking_module_has_four_answers`. Déclaré comme doc-only.

### C4 — `smelt_request_count` : `MIN` est le `leftOver`, et le `1` manquait

**Symptôme.** `smelter.rs:415-419` : « Both `SmeltableOre` and `StackList` also carry
`building.getSetting(BuildingSmeltery.MIN).getValue()` as their *minimum kept* argument (`:151`, `:234`) ».

**Java** — `EntityAIWorkSmelter.java:230-234` :
`new StackList(requests, REQUESTS_TYPE_SMELTABLE_ORE, STACKSIZE * furnaces.size(), 1, building.getSetting(BuildingSmeltery.MIN).getValue())`.
Le constructeur à cinq arguments est `StackList(stacks, description, count, minCount, leftOver)`
(`StackList.java:137`, et son javadoc nomme les paramètres un par un). Donc : `count = 64 × fours`,
`minCount = 1` (littéral), `leftOver = MIN`. Pour l'autre forme, `SmeltableOre.java:45` est
`SmeltableOre(count, leftOver)` — le second paramètre s'appelle aussi `leftOver`, et
`BuildingSmeltery.java:63` documente `MIN` comme « min remainder at warehouse ».

Appeler `MIN` « minimum kept » n'est donc pas absurde (c'est le reste gardé à l'entrepôt), mais la doc
laissait croire que c'était le `minCount`, et omettait le `1` que Java code en dur. Un hôte qui construit
la requête sur cette phrase se trompe d'argument.

**Changement.** Doc réécrite : `count` (ce que la fonction rend), puis les trois autres arguments nommés
comme Java les nomme. La doc de `Start::ask_fuel` porte maintenant la même précision (la liste est
`getAllowedFuel()`, chaque entrée à `getMaxStackSize()`, `:268-278`), pour que l'hôte qui construit la
requête ne l'invente pas.

**Test** — `one_request_carries_a_stack_per_furnace` couvre déjà le `count` (0/64/192) ; le reste est un
payload que le module ne peut pas typer. Doc-only, déclaré.

### C5 — `Refusal::Walking` ne citait qu'un des deux métiers

**Symptôme.** `states.rs:272` : `"EntityAIWorkSifter.java:115-118"`. Or c'est aussi le refus du fondeur
(`start_working` s'arrête sur `!walkToBuilding()`), et la doc du variant le savait déjà
(`states.rs:214-215` citait `AbstractEntityAIUsesFurnace.java:184-187`).

**Java** — `EntityAIWorkSifter.java:115-118` et `AbstractEntityAIUsesFurnace.java:184-187`
(`if (!walkToBuilding()) { return getState(); }`).

**Changement.** `java()` rend les deux sites, dans le style déjà employé par `InventoryFull` et
`NothingToFill`.

**Test ajouté** — `states::tests::a_refusal_names_every_site_it_stands_for` (voir C7).

### C6 — `Refusal::NoFurnace` ne citait que `startWorking`

**Symptôme.** `states.rs:274` : `"AbstractEntityAIUsesFurnace.java:201-208"`, alors que
`fill_action` s'en sert aussi pour `:454-462` (`Fill::NoFurnaces`).

**Java** — `:201-208` (message `BAKER_HAS_NO_FURNACES_MESSAGE`) et `:454-462` (le **même** message,
dans `fillUpFurnace`).

**Changement.** `java()` cite `:201-208,454-462`.

**Test** — idem C7.

### C7 — `Refusal::FurnaceGone` ne citait que la récolte des barres

**Symptôme.** `states.rs:280` : `"AbstractEntityAIUsesFurnace.java:400-406"`, alors que la doc du
variant annonce les deux sites (`:400-406`, `:434-439`) et que `retrieve_used_fuel` s'en sert.

**Java** — `:400-406` (barres) et `:433-439` (carburant). Le port citait `:434-439` dans sa doc, ligne
qui est le `if` ; la mesure complète, `getBlockEntity` compris, est `:433-439`.

**Changement.** `java()` cite `:400-406,433-439` ; la doc passe à `:433-439`.

**Test ajouté** — `states::tests::a_refusal_names_every_site_it_stands_for` :
`Walking` contient `184-187`, `NoFurnace` contient `454-462`, `FurnaceGone` contient `433-439`, et
`InventoryFull` / `NothingToFill` gardent leurs deux sites. C'est le test qui empêche la régression que
la relecture précédente avait corrigée pour `NothingToFill` seulement.

### C8 — `mod.rs` : « trois des sept cibles du four » à `STANDARD_DELAY`

**Symptôme.** `mod.rs:66-67` : « `AbstractEntityAIBasic.STANDARD_DELAY` (5) is the rate of three of the
seven furnace targets ».

**Java** — quatre cibles sur les sept sont à `STANDARD_DELAY` : `IDLE` (`:77`), `FILL_UP_FURNACES`
(`:79`), `RETRIEVING_END_PRODUCT_FROM_FURNACE` (`:81`), `RETRIEVING_USED_FUEL_FROM_FURNACE` (`:82`).
Les trois autres sont `startWorking` 60 (`:78`), `accelerateFurnaces` 20 (`:80`), `breakOres` 20
(`EntityAIWorkSmelter.java:69`).

**Changement.** « four », avec les quatre lignes.

**Test** — `the_table_has_nine_targets_with_java_rates_and_no_trap_state` gagne deux assertions (les
cibles 4 et 5, qui n'étaient pas vérifiées) et un compte : exactement quatre cibles à `STANDARD_DELAY`
parmi les sept du four.

### C9 — `CHANCE_TO_DUMP_INV` : « one draw in a hundred » pour 10 %

**Symptôme.** `sifter.rs:62-63` : « one draw in a hundred dumps the inventory after an output ».

**Java** — `EntityAIWorkSifter.java:52` : `CHANCE_TO_DUMP_INV = 10` ; `:192` :
`worker.getRandom().nextInt(ONE_HUNDRED_PERCENT) < CHANCE_TO_DUMP_INV`, donc **dix** tirages sur cent.
La valeur du code Rust (10) était bonne : seule la phrase était fausse d'un facteur dix.

**Changement.** Doc corrigée, avec la forme exacte du test et le nom du test qui tient la borne.

**Test** — déjà tenu par `an_output_dumps_when_the_quota_lands_or_when_the_draw_is_low`
(`roll = CHANCE_TO_DUMP_INV − 1` vide, `roll = CHANCE_TO_DUMP_INV` ne vide pas). Aucun ajout : il pinçait
déjà 10 et non 1.

### C10 — « the nine exits of `sift` »

**Symptôme.** `sifter.rs:118` : `// exhaustive: the nine exits of \`sift\``.

**Java** — `EntityAIWorkSifter.java:107-222` a huit `return` : `:112`, `:117`, `:122`, `:139`, `:157`,
`:169`, `:202`, `:221`. Le port en tire dix variants (il sépare les trois `getState()` et les deux
échecs de four). « neuf » n'est ni l'un ni l'autre.

**Changement.** Le commentaire dit les deux nombres justes : huit `return`, dix variants.

**Test** — aucun (commentaire de lint). `Sift::next` couvre déjà les dix variants de façon exhaustive.

### C11 — `ALL` « in Java's declaration order »

**Symptôme.** `states.rs:52` et `:125` : les deux tableaux `ALL` sont présentés comme l'ordre de
déclaration de Java.

**Java** — `AIWorkerState.java` déclare `IDLE` (`:15`), `INVENTORY_FULL` (`:23`), `START_WORKING` (`:31`),
`FILL_UP_FURNACES` (`:305`), `GATHERING_REQUIRED_MATERIALS` (`:310`), `RETRIEVING_END…` (`:315`),
`RETRIEVING_USED_FUEL…` (`:325`), `BREAK_ORES` (`:335`), `SIFT` (`:546`). Les deux `ALL` du port placent
`INVENTORY_FULL` après `BREAK_ORES` / `SIFT` : ce n'est pas cet ordre.

**Changement.** La doc dit ce que le tableau est (l'ordre d'énumération du module, non porteur) et
rappelle que l'ordre Java, lui, est différent. Aucun code : l'ordre n'est lu par aucun `match` (seuls
`len`, `iter`, `dedup` et le test de trappe l'utilisent).

**Test** — `no_two_states_share_a_name_or_a_key` ne dépend pas de l'ordre ; aucun ajout.

### C12 — `sawmill.rs` : « four `getRecipe` exits, seven `craft` exits »

**Symptôme.** `sawmill.rs:17`. `crate::ai_build::crafter` porte en réalité `Recipe` à **huit** variants
(`NoTask`, `NoModule`, `NoRecipe`, `Dump`, `ToolMissing`, `ShortOfIngredient`, `DegenerateOutput`,
`Ready`) et `Craft` à **huit** (`NoWork`, `NeedRecipe`, `Walking`, `Cancelled`, `Hitting`, `Execute`,
`OutOfItems`, `BadSkill`). `mod.rs:16-18` dit d'ailleurs « the eight `getRecipe` exits, the eight `craft`
exits » : les deux fichiers du même module se contredisaient.

**Changement.** « eight … eight ».

**Test ajouté** — `sawmill::tests::the_crafter_table_it_delegates_to_has_eight_exits_each` : les huit
variants de chaque enum sont nommés un à un et le tableau fait huit. Si un variant disparaît, le test ne
compile plus ; s'il en apparaît un, le compte casse.

### C13 — « sixty-nine tests » alors qu'il y en a 70

**Symptôme.** `facts.rs:15` : « That is what makes sixty-nine tests possible with no world ».
`grep -c '#[test]'` sur le module donne 70 avant cet audit (le soixante-dixième est arrivé avec D2 de la
relecture précédente, `a_furnace_block_without_its_block_entity_takes_nothing`).

**Changement.** La phrase ne porte plus de nombre (il redeviendrait faux avec les quatre tests ajoutés ici).
Aucun test : un compte de tests ne s'asserte pas.

### C14 (note, pas un correctif de code) — le four d'un chunk déchargé

`facts.rs:243-249` définit `Furnace::entity` comme `world.getBlockEntity(pos) instanceof
FurnaceBlockEntity` et `block_is_furnace` comme la réponse de `getBlockState`. **C'est bien ainsi que
`ai_work_03` (C6) veut que les scans se comportent** : les trois scans de ce module (`oven_to_retrieve_from`,
`oven_to_retrieve_fuel_from`, `check_if_able_to_smelt`) ne lisent un emplacement que si `entity`, donc un
four d'un chunk déchargé n'est ni lu, ni compté, ni rempli. La faute (a) du brief **n'est pas répétée**.

Une conséquence mérite d'être dite, et elle est maintenant écrite dans la doc du champ : sur un chunk
absent, la seconde question (`:340`) peut répondre « ce n'est plus un bloc four », et `:342` retire alors
la position du module. Le port reproduit cette branche telle quelle (`AbleToSmelt::removed`). C'est le
comportement de Java, copié et signalé, pas réparé — voir §4.

---

## 4. Ce que je n'ai pas établi

1. **Aucune compilation, aucun test exécuté.** Consigne du brief. Tout est relu à la main ; la preuve
   viendra de `port-check ai_work_04`.
2. **Ce que `Level.getBlockState` rend sur un chunk absent** (AIR ou autre). Je ne l'ai pas mesuré : la
   source vanilla n'est pas dans les deux arbres autorisés et je n'ai pas ouvert de jar. Le
   raisonnement de C14 ne l'utilise donc pas — il dit seulement que le port ne décide pas à la place de
   l'hôte, et que la branche `:340-343` est reproduite quand l'hôte répond « plus un bloc four ».
3. **`Math.pow` contre multiplication entière** dans `max_daily_quantity` : non revérifié au-delà du
   niveau 5, où Java coupe (`:82-85`) et où le port rend `i32::MAX` — donc jamais atteint.
4. **Le contenu de `ModTags.meshes`** et de la liste `"ores"` : des tags de données, pas des règles d'IA.
   Le module reçoit des comptes.
5. **Le payload de la requête de carburant** (`getAllowedFuel()`, chaque stack copié à
   `setCount(maxStackSize)`, `:268-278` et `:245-247`) : le port n'a que le booléen `ask_fuel`, faute de
   type d'objet dans ce module. La forme est maintenant écrite dans la doc du champ et le compte dans
   `smelt_request_count` (C4), la valeur reste à l'appelant.
6. **La liste « brute » contre la liste « active »** (faute (b) du brief). Non répétée ici : les trois
   usages du filtre dans ce module (`:166`, `:235`, `:489`) lisent tous `ITEMLIST_FUEL`, et le retrait des
   entrées/sorties de la recette courante est le fait d'`AbstractEntityAIRequestSmelter.java:715-719`,
   une **autre** classe parente, hors de ce module. Rien à corriger, rien à ajouter.
7. **`ai_work_11` (le cuisinier)** partage `SmelterFacts`, `Fill`, `Retrieve` et `SmeltState`. Je n'ai
   touché aucune signature publique : mes corrections sont des commentaires de doc, des `java()` et des
   tests. Aucun variant ajouté ou retiré, donc les `match` exhaustifs de `ai_work_11` restent valides.
8. **Les cadences de la table de base** (`:226`, `:242`) ne sont pas revérifiées ici : `ai_work_03` les a
   posées, et ce module les cite sans les contredire.
9. **Le double assumé** demandé par le brief : `sifter` ré-enregistre `hasWorkToDo` / `idle` / `decide`
   sur `SiftState` alors que `ai_build::crafter` les porte sur `CraftState`. Ce n'est pas une divergence
   mais une contrainte de `Machine<S, F>` (monomorphe en `S` et `F`), déjà écrite dans l'en-tête du
   module ; les trois actions **appellent** `crafter::{has_work_to_do, idle}` et ne les recopient pas.
   Je le signale plutôt que d'ajouter une troisième copie.

---

## 5. Fichiers touchés

Tous dans `/workspace/port-minecolonies/src/ai_work_04/` :

- `facts.rs` — doc de `Furnace::fuel_allowed` (C1), de `Furnace::block_is_furnace` (C14), de
  `SmelterFacts::smeltable_request_already_covered` (C2) et de `ore_recipe` (C3), phrase du compte de
  tests (C13) ; deux tests ajoutés : `the_fuel_flag_is_the_huts_answer_not_its_negation`,
  `a_hut_that_already_holds_an_ore_asks_for_none`.
- `smelter.rs` — doc de `smelt_request_count` (C4) et de `Start::ask_fuel` (C4) ; dans
  `the_table_has_nine_targets_with_java_rates_and_no_trap_state` : deux assertions de cadence ajoutées
  (`:81`, `:82`) et un compte (quatre cibles à `STANDARD_DELAY`) (C8). L'attente du test n'est pas
  modifiée, elle est complétée.
- `sifter.rs` — doc de `CHANCE_TO_DUMP_INV` (C9), commentaire d'exhaustivité de `Sift` (C10).
- `states.rs` — `Refusal::Walking`, `NoFurnace`, `FurnaceGone` : `java()` et doc (C5, C6, C7) ; doc des
  deux `ALL` (C11) ; un test ajouté : `a_refusal_names_every_site_it_stands_for`.
- `sawmill.rs` — en-tête (C12) ; un test ajouté : `the_crafter_table_it_delegates_to_has_eight_exits_each`.
- `mod.rs` — « three » → « four » (C8).
- `RAPPORT_AUDIT.md` — ce rapport.

Quatre `#[test]` nouveaux (le module passe de 70 à 74). Aucune signature publique changée, aucune
dépendance, aucun import hors `crate::ai_build::crafter` (déjà utilisé par le module) et
`crate::ai_work_04::smelter` dans les deux tests de `facts`. Rien hors du dossier, rien hors des deux
arbres autorisés.
