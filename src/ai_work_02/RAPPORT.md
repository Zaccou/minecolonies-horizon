# Relecture de fidélité de `src/ai_work_02` contre le Java

Périmètre : `crusher.rs`, `smelter.rs`, `facts.rs`, `state.rs`, `tests.rs` — les trois
métiers de `core/entity/ai/workers/crafting/` de cette tranche, le cuisinier
(`EntityAIWorkChef.java`, 50 lignes), le teinturier (`EntityAIWorkDyer.java`, 27) et le
concasseur (`EntityAIWorkCrusher.java`, 251), sur leurs deux classes mères
`AbstractEntityAIRequestSmelter.java` (760) et `AbstractEntityAICrafting.java` (785).

**Je n'ai lancé aucune compilation** (consigne de la mission ; le `AGENTS.md` du dépôt
demande `port-check`, la consigne de mission l'interdit et cite les deux gels de la
Debian). Le travail est prêt à compiler : `port-check ai_work_02`.

## Ce qui change de forme, à lire avant le diff

Aucun variant n'a été ajouté à une énumération partagée. Trois changements touchent des
types `pub` de **ce seul dossier** :

| Type | Changement | Effet hors du dossier |
| --- | --- | --- |
| `state::TradeRefusal` | **+ `ToolMissing`** | aucun : seul `state.rs` matche dessus (`Display`) |
| `state::TradeRefusal` | **− `StaleFurnace`** | aucun, et le variant ne pouvait plus être produit honnêtement (voir C3) |
| `facts::Unrelated` | nouveau, + `TradeMemory::deliveries` | aucun |

`TradeRefusal` et `TradeMemory` ne sont pas partagés : `grep` sur tout `src/` ne montre
aucune autre référence. Aucun `match` exhaustif d'un autre module ne casse.

---

## Méthode

Pour chaque règle :

1. j'ai ouvert le commentaire `fichier.java:ligne` du Rust, puis le Java à cette ligne ;
2. j'ai re-dérivé la règle depuis le Java **avant** de relire le Rust : borne (`> ` ou
   `>=`), ordre des sorties, constante, cas vide ;
3. j'ai comparé, et corrigé le Rust seulement là où une ligne Java le contredit.

Les sources lues ligne à ligne : `EntityAIWorkCrusher.java` (entier),
`AbstractEntityAICrafting.java` (entier), `AbstractEntityAIRequestSmelter.java`
(entier), `EntityAIWorkChef.java`, `EntityAIWorkDyer.java`, `BuildingCrusher.java`
(`:25-110`), `BuildingModules.java` (`:276-300`, `:448-460`),
`CraftingWorkerBuildingModule.java` (entier), `AIWorkerState.java` (`:13-35`, `:300-335`,
`:505-540`), `Constants.java` (`:21-23`, `:118-128`), `ItemStackUtils.java:743-747`,
`RecipeStorage.java` (`:348-426`), `AbstractEntityAIBasic.java` (`:280-330`, `:1205-1235`,
`:645-675`), `WorkerBuildingModule.java` (`:270-281`).

Un test vert ne tranche rien : chaque affirmation ci-dessous porte la ligne Java que j'ai
ouverte, pas celle qu'un commentaire Rust citait.

---

## Tableau

Verdicts : **fidèle** · **divergent-corrigé** · **partiel** · **absent**.

### Concasseur — `EntityAIWorkCrusher.java`

| # | Rust (fichier:ligne) | Java (fichier:ligne) | Verdict |
| ---: | --- | --- | --- |
| 1 | `crusher.rs:46` `TICK_DELAY = 40` | `EntityAIWorkCrusher.java:33` | fidèle |
| 2 | `crusher.rs:73-90` deux cibles (IDLE 1, CRUSH 40) | `:49-52` | fidèle |
| 3 | `crusher.rs:90` `hasWorkToDo` = tâche **ou** quota | `:90-94` | fidèle |
| 4 | `crusher.rs:111` `decide`, 5 sorties dans l'ordre | `:62-88` | fidèle |
| 5 | `facts.rs:651` quota par défaut 0 | `BuildingModules.java:287` (`new IntSetting(0)`) | fidèle |
| 6 | `crusher.rs:141` `progress_threshold` = `50 − min(niv/2+1, 50)` | `:127` | fidèle |
| 7 | `crusher.rs:167-200` ordre : `progress += 40`, quota, `checkForItems`, seuil | `:103-127` | fidèle |
| 8 | `crusher.rs:206-210` quota +1 puis comparaison, action au dernier | `:133-140` | fidèle |
| 9 | `crusher.rs:212-221` livraison, compteur, `+0.1` xp | `:141-152` | fidèle |
| 10 | `crusher.rs:225-244` branche de demande hors `CRAFT` | `:154-166` | fidèle |
| 11 | `facts.rs:636` `requestQty = min(reste×2, 64)`, `None` = `<= 0` | `:157-158` | fidèle |
| 12 | `crusher.rs:233-237` l'item demandé vient de `recipe.input` | `:162` (`getInput().get(0)`) | **partiel** (C13) |
| 13 | `crusher.rs:264-272` trois sorties de `craft` avant le coup | `:191-204` | fidèle |
| 14 | `crusher.rs:275-287` `progress += 1`, `request = currentTask`, annulation | `:206-221` | **divergent-corrigé** (C7) |
| 15 | `crusher.rs:289-291` `check == getState()` | `:224` | fidèle |
| 16 | `crusher.rs:292-302` compteur atteint : action, recette oubliée, `resetValues`, `finishRequest(true)` | `:226-239` | fidèle |
| 17 | `crusher.rs:303-308` sinon : `finishRequest(false)`, `resetValues` | `:241-246` | fidèle |
| 18 | `facts.rs:622` `getMaxDailyQuantity` = `niv²×16`, `MAX_VALUE` à 5 | `BuildingCrusher.java:88-96` | fidèle (non lu par l'IA, documenté) |
| 19 | — | `BuildingCrusher.java:98-103` (`onWakeUp` remet le quota à 0) | **absent** (MANQUANT #4) |

### Four — `AbstractEntityAIRequestSmelter.java`

| # | Rust (fichier:ligne) | Java (fichier:ligne) | Verdict |
| ---: | --- | --- | --- |
| 20 | `smelter.rs:73` quatre cibles à `TICKS_SECOND` | `:78-81` | fidèle |
| 21 | `smelter.rs:116` trois passes globales 200/20/200 | `:73-75` | fidèle |
| 22 | `smelter.rs:187` `checkFurnaceFuel`, trois conditions | `:103-115` | **divergent-corrigé** (C4) |
| 23 | `smelter.rs:217` `accelerateFurnaces` = `(sec/10)×2` par four allumé | `:120-142` | fidèle (agrégé, MANQUANT #2) |
| 24 | `facts.rs:550` `getExtendedCount` | `:144-172` | **divergent-corrigé** (C1) |
| 25 | `smelter.rs:496` `addFuelToFurnace` | `:178-219` | fidèle |
| 26 | `smelter.rs:311` `retrieveProductFromFurnace` | `:227-277` | **divergent-corrigé** (C5) |
| 27 | `smelter.rs:369` `retrieveUnrelatedProductFromFurnace` | `:285-320` | fidèle |
| 28 | `smelter.rs:409` `fillUpFurnace` | `:327-424` | fidèle |
| 29 | `smelter.rs:557` partage entre fours (`/` + `%`, plafond 64) | `:392-409` | fidèle |
| 30 | `smelter.rs:235` `executeCraftingAction`, les huit tests dans l'ordre | `:426-500` | **divergent-corrigé** (C3) |
| 31 | `facts.rs:438` `getEmptyFurnaceWithFuel` | `:508-525` | fidèle |
| 32 | `facts.rs:430` `getFurnaceWithoutFuel` | `:531-542` | fidèle |
| 33 | `facts.rs:239` `getFurnaceToRetrieveOutputFrom` | `:551-575` | fidèle |
| 34 | `facts.rs:417` `getFurnaceToRetrieveUnrelatedInputFrom` | `:581-602` | **divergent-corrigé** (C2, C3) |
| 35 | `smelter.rs:340` `extractFromFurnaceSlot` (+5 xp) | `:609-625` | **divergent-corrigé** (C5) |
| 36 | `facts.rs:385` `areFurnacesLoaded` (tous) | `:631-641` | fidèle |
| 37 | `facts.rs:454` `countOfBurningFurnaces` (chargé + allumé + entrée) | `:648-667` | fidèle |
| 38 | `facts.rs:470` `getMaxUsableFurnaces` (`primaire/10+1`, plafonné) | `:673-688` | fidèle (doc corrigée, C10) |
| 39 | `facts.rs:506` `getAllowedFuel` / `getActivePossibleFuels` | `:695-729` | fidèle |
| 40 | `smelter.rs:64-66` `BASE_XP_GAIN = 5` | `:56` | fidèle |
| 41 | — | `:681-695` filet `afterDump` sur une requête `IN_PROGRESS` | **absent** (C9, MANQUANT #9) |

### Atelier — `AbstractEntityAICrafting.java`, et le partagé

| # | Rust (fichier:ligne) | Java (fichier:ligne) | Verdict |
| ---: | --- | --- | --- |
| 42 | `state.rs:924` six cibles de base, ordre et rythmes | `:164-169` | fidèle |
| 43 | `state.rs:703` `decide` | `:271-291` | **divergent-corrigé** (C8) |
| 44 | `state.rs:725` `getRecipe`, huit sorties | `:324-422` | **divergent-corrigé** (C6) + partiel (C12) |
| 45 | `ai_build/crafter.rs:618` `checkForItems` | `:462-504` | fidèle |
| 46 | `state.rs:793` `queryItems` | `:446-454` | fidèle |
| 47 | `state.rs:818` `craft` (base) : ordre des quatre sorties puis `progress += 1` | `:511-572` | fidèle |
| 48 | `state.rs:863` `executeCraftingAction` (base) | `:579-634` | fidèle |
| 49 | `state.rs:669` `finalizeCraftingTask` | `:636-646` | fidèle |
| 50 | `state.rs:647` `resetValues` | `:668-676` | fidèle |
| 51 | `state.rs:985` `afterDump` : sorties secondaires → livraisons | `:697-718` | **divergent-corrigé** (C9) |
| 52 | `ai_build/crafter.rs:383` `idle` | `:180-255` | **partiel** : `setDelay(TICKS_20 × 20)` (`:193`) absent (MANQUANT #5) |
| 53 | `crusher.rs:60` `ACTIONS_UNTIL_DUMPING = 1` | `:724-727` | fidèle |
| 54 | `ai_build/work_time.rs:281` nombre de coups | `:734-738` | fidèle |
| 55 | `state.rs:754`, `:771`, `:868`, `:881` (+1 action) | `:121-124` `getActionRewardForCraftingSuccess()` = 1 | fidèle |
| 56 | `state.rs:1015` retour du ramassage → `START_WORKING` | `:436-439` | fidèle |
| 57 | `state.rs:1006` retour du vidage → `IDLE` | `AbstractEntityAIBasic.java:1213-1222` (`:1221`) | fidèle |
| 58 | `mod.rs:151` compétence de vitesse du cuisinier | `BuildingModules.java:456` | **divergent-corrigé** (C10) |
| 59 | `facts.rs:59` primaire / secondaire / vitesse par métier | `BuildingModules.java:280`, `:290-296`, `:451-457` ; `CraftingWorkerBuildingModule.java:21-43` | fidèle |
| 60 | `facts.rs:35-39` slots 0/1/2 et `STACKSIZE = 64` | `Constants.java:118`, `:123`, `:128`, `:23` | fidèle |
| 61 | `state.rs:114-143` déclarations d'états et `okay_to_eat` | `AIWorkerState.java:305,315,320,330,537` ; `:15,:23,:31,:310,:518,:523,:528` | fidèle |
| 62 | — | `EntityAIWorkChef.java:36-49` les deux noms de statistique | **absent** (pas d'API de statistiques dans le port) |
| 63 | `mod.rs:138-147` bâtiment attendu par métier | `EntityAIWorkChef.java:27-30`, `EntityAIWorkDyer.java:22-26`, `EntityAIWorkCrusher.java:56-60` | fidèle |

---

## Corrections, avant / après

### C1 — `getExtendedCount` : `else if`, pas deux additions
`facts.rs:550` · Java `AbstractEntityAIRequestSmelter.java:157-164`

```java
if (ItemStackUtils.compareItemStacksIgnoreStackSize(stack, outputSlot)) count += outputSlot.getCount();
else if (ItemStackUtils.compareItemStacksIgnoreStackSize(stack, resultSlot)) count += resultSlot.getCount();
```

Avant — les deux slots du **même** four s'additionnaient. Après — l'entrée a la priorité :

```rust
let smeltable = furnace.smeltable.as_ref().filter(|slot| slot.is(key));
let result = furnace.result.as_ref().filter(|slot| slot.is(key));
match (smeltable, result) {
    (Some(slot), _) => slot.count,
    (None, Some(slot)) => slot.count,
    (None, None) => 0,
}
```

Le total ne change pas dans un four vanilla (une entrée et sa sortie ne sont jamais le
même item) : c'est la lecture littérale de Java, pas un correctif de comportement.

### C2 — le sélecteur d'intrus, et son `return null`
`facts.rs:417` · Java `:581-602`

Avant, `unrelated_input()` filtrait les blocs morts et **continuait** la recherche.
Java, lui, s'arrête : le `else` de `:595-599` retire le bloc du module et `return null`,
donc un intrus placé derrière un bloc mort n'est pas vu sur ce passage.

Après, un sélecteur qui rend les trois cas et s'arrête au bon endroit :

```rust
pub enum Unrelated { Found(Pos), Stale(Pos), None }
pub fn scan_unrelated_input(&self, input: Option<&NeedKey>) -> Unrelated {
    for furnace in &self.furnaces {
        if !furnace.is_furnace { return Unrelated::Stale(furnace.at); } // `:595-599`
        if furnace.holds_unrelated_input(input) { return Unrelated::Found(furnace.at); } // `:588-592`
    }
    Unrelated::None
}
```

`unrelated_input()` et `stale()` disparaissent : deux façons de poser la même question,
c'est une duplication (règle 6).

### C3 — l'ordre de `executeCraftingAction` : un bloc mort ne coupe pas la liste
`smelter.rs:235` · Java `:450` puis `:471-475` / `:595-599`

Avant, le port testait le bloc mort **entre** « aucun four » (`:439`) et « fours
chargés » (`:450`), et **renvoyait** `START_WORKING` avec `TradeRefusal::StaleFurnace`.
Java ne fait ni l'un ni l'autre : la suppression vit dans le sélecteur d'intrus, donc
après `:465`, et elle rend `null`, donc Java enchaîne sur `:477`.

Après — le test est à sa place, et il ne s'arrête pas :

```rust
match smelter.scan_unrelated_input(Some(&recipe.input)) {
    Unrelated::Found(at) => { … return Decision::go(WorkState::RetrievingUnrelatedProduct); }
    Unrelated::Stale(at) => scene.memory.dropped_from_module = Some(at), // `:597`
    Unrelated::None => {}
}
```

Conséquence : `TradeRefusal::StaleFurnace` est **supprimé**. Un refus nomme un arrêt ;
Java n'en fait pas un, et le garder aurait laissé une variante que plus aucune règle ne
produit (elle l'était déjà de fait : c'était `dropped_from_module` qui portait
l'information). Le refus documenté en MANQUANT #3 est réécrit.

`checkForLeftOvers` (`:89-98`) reçoit le même traitement : son prédicat rend vrai aussi
pour `Stale` — sinon la suppression, qui est un effet de bord de l'appel
(`getFurnaceToRetrieveUnrelatedInputFrom()` est appelé **dans** la fonction, `:91`),
n'aurait jamais lieu par la passe globale.

### C4 — la demande de carburant partait vide
`smelter.rs:187` · Java `:111`

```java
worker.getCitizenData().createRequestAsync(new StackList(possibleFuels, …, STACKSIZE * module.getFurnaces().size(), 1));
```

Avant — `Need::fuel(Vec::new(), size)` : le compte était juste, la **liste des
carburants** était perdue, donc la demande disait « n'importe quoi de cette liste vide ».
Le fichier `MANQUANT.md` (#1) décrivait déjà le bon comportement ; le code ne le faisait
pas. Après — `Need::fuel(fuels, size)`, avec la liste active calculée une fois.

### C5 — l'expérience d'un four vient du slot, pas de l'identité de l'item
`smelter.rs:311` · Java `:609-625` (`:619-623`)

```java
if (slot == RESULT_SLOT && success) { recordSmeltingBuildingStats(name, count); worker.getCitizenExperienceHandler().addExperience(BASE_XP_GAIN); }
```

Avant — `experience += BASE_XP_GAIN` était **dans** la branche « c'est la sortie de la
recette ». Une sortie inattendue (sortie secondaire, `:271`) ne donnait donc pas
d'expérience, alors que Java en donne : l'extraction du slot de sortie a réussi.
Après — l'expérience est créditée avant le test d'identité.

### C6 — trois sorties de `getRecipe` comptaient une action
`state.rs:725` · Java `:337`, `:344`, `:361`, `:406`

Avant, `NoModule`, `NoRecipe`, `ToolMissing` et `ShortOfIngredient` abandonnaient la
recette **sans** `incrementActionsDone`. Java l'appelle dans les quatre cas (une action
par défaut, `:121-124`). Avec `getActionsDoneUntilDumping() = 1` (`:724-727`), cette
action est exactement ce qui déclenche le vidage d'inventaire : sans elle, le citoyen
relisait la même recette en boucle — `GET_RECIPE` → `START_WORKING` → `decide` →
`GET_RECIPE` — sans jamais vider ses poches ni sortir du cycle. Après — une action est
comptée dans les quatre branches, et `NoTask` (`:330`), que Java traverse sans rien
toucher, n'abandonne plus.

### C7 — l'annulation exige une requête
`crusher.rs:280` · Java `:215`

```java
if (currentRequest != null && (currentRequest.getState() == RequestState.CANCELLED || … FAILED))
```

Avant — `if scene.memory.request_cancelled` seul. Or `:213` vient d'écrire
`currentRequest = job.getCurrentTask()`, qui peut être nul : une requête absente ne
s'annule pas. Après — `if scene.memory.request_open && scene.memory.request_cancelled`.

### C8 — `NothingToDo` existait sans être produit, avec la mauvaise ligne
`state.rs:232` et `703` · Java `:273-276`

Le variant était documenté `EntityAIWorkCrusher.java:91-94` (le `hasWorkToDo` du
concasseur) et n'était produit nulle part ; pour le concasseur, le refus réel est
`DailyLimitReached` (`:73`). Après — sa doc est `AbstractEntityAICrafting.java:273-276`
(`if (!hasWorkToDo()) return IDLE;`) et `decide_action` le produit sur la branche
`Decide::Idle`, donc un journal dit enfin pourquoi le cuisinier s'arrête.

### C9 — `afterDump` : les sorties secondaires s'accumulaient sans jamais partir
`state.rs:985` · Java `AbstractEntityAICrafting.java:697-721`

Avant — `INVENTORY_FULL → IDLE` était un `Transition::goto` nu, étiqueté `afterDump`.
`retrieve_product` et `retrieve_unrelated_product` poussaient dans
`memory.secondary_outputs`… et rien ne les drainait jamais : tout item inattendu restait
dans le souvenir pour toujours.

Après — la transition est une action qui fait ce que fait `:697-718` : les sorties
secondaires passent dans `TradeMemory::deliveries` (les `Delivery` à créer, une par
sortie) et la liste est vidée. Java vide **dans tous les cas**, même sans entrepôt
trouvé (`:717`) — les items sont alors perdus, et c'est ce que le port dit. Le
découpage par `maxStackSize` (`:708`) reste à l'appelant : c'est une propriété de
l'item, que ce fait ne porte pas.

Le filet de `:681-695` (une requête restée `IN_PROGRESS` qu'on clôt au vidage) reste
**absent** : il teste `currentRequest.getState()`, et ni `CraftFacts` (autre dossier) ni
`TradeMemory` ne portent cet état. Manquant #9 dit ce qu'il faudrait.

### C10 — citations et comptes faux
Aucune ligne de règle, mais le fichier est un port référencé : une citation fausse est
un défaut.

| Où | Avant | Après | Preuve |
| --- | --- | --- | --- |
| `mod.rs:151-155` | `BuildingModules.java:457` → `Knowledge` | `:456` | `:456` = `Skill.Knowledge`, 6ᵉ argument (`CraftingWorkerBuildingModule.java:26`) ; `:457` = `Skill.Creativity`, la compétence d'amélioration |
| `tests.rs:233` | `:457` | `:456` | idem |
| `mod.rs:185,189` · `state.rs:18,919` | « les **sept** cibles de `:160-170` » | « les **six** cibles de `:164-169` » | six `AITarget` dans le constructeur (`:164-169`) ; sept, c'est le nombre d'**états** |
| `facts.rs:461-467` | « le port garde le plancher de Java (`max(0)`) » | Java n'a **pas** de plancher ; le `max(0)` du port ne change rien d'observable | `-25/10+1 = -1` en Java ; les deux usages (`:487`, `:392`) donnent le même résultat |
| `facts.rs:371-375` | `empty_main_hand` sans dire qu'il est mort | « aucune règle ne le lit », Java ne s'en sert que pour l'item en main (`:384-387`) | `:384` |
| `smelter.rs:10` | « les **sept** sélecteurs de four » | « les **huit** fonctions de four » | huit méthodes citées de `:508` à `:688`, plus les deux listes de carburant |
| `facts.rs:234-239` | `max_stack` cité sans expliquer | les deux `return pos` de `:564` et `:570` rendent la même position | `:556-572` |

### C11 — `ToolMissing` séparé de `ToolBroken`
`state.rs:257` · Java `:355-364` contre `:621-631`

Les deux cas étaient nommés `ToolBroken`. Java les distingue : l'outil **manque** quand
la recette est lue (`checkForToolOrWeapon`, `:357`), il **casse** pendant le coup
(`:620-628`). Un journal qui les confond envoie le joueur au mauvais endroit. Après —
`TradeRefusal::ToolMissing` pour `:361`, `ToolBroken` reste pour `:621`.

### C12 — ce qui reste partiel dans `getRecipe`
`state.rs:725` · Java `:333-346`

Java ne remet pas `currentRecipeStorage` à zéro sur `NoModule`/`NoRecipe` (seuls `Dump`,
`ToolMissing` et `ShortOfIngredient` le font, `:351`, `:359`, `:405`) ; le port abandonne
dans les quatre cas. Je n'ai pas changé cela : garder une recette périmée pendant que
`finishRequest(false)` a retiré la tâche ne mène à rien d'utile (`getNextCraftingState`
lirait `QUERY_ITEMS` sur une recette que plus personne ne demande), et le contrat du
port est que l'hôte retire la tâche de la file. C'est un écart **assumé**, pas un oubli.

### C13 — `getInput()` contre `getCleanedInput()` pour la demande du concasseur
`crusher.rs:233-237` · Java `EntityAIWorkCrusher.java:162`

Java demande `currentRecipeStorage.getInput().get(0)` — la liste **brute**, qui contient
l'outil de construction et les doublons. Partout ailleurs (`AbstractEntityAIRequestSmelter.java:296`,
`:339`, `:590`, `AbstractEntityAICrafting.java:377`, `:468`) c'est `getCleanedInput()`.
`Recipe` (`facts.rs:272-287`) ne porte qu'une entrée, documentée comme l'entrée nettoyée.
Sur une recette d'un seul ingrédient — le cas du concasseur — les deux lectures sont le
même item, donc je laisse le modèle tel quel plutôt que d'ajouter un second champ pour
un cas que le mod ne produit pas. Écart **connu**, dit ici.

---

## Tests corrigés (l'attente était fausse au regard du Java)

| Test | Avant | Après | Ligne qui tranche |
| --- | --- | --- | --- |
| `a_stale_block_leaves_the_module` → `a_stale_block_leaves_the_module_without_stopping_the_pass` (`smelter.rs`) | exigeait `TradeRefusal::StaleFurnace` et un arrêt | exige la suppression **et** la poursuite jusqu'à `:499` | `:595-599` puis `:471-499` |
| `the_selectors_stop_at_the_first_furnace_that_answers` (`facts.rs`) | `facts.stale()` | `facts.scan_unrelated_input(None) == Unrelated::Stale(…)` | `:595-599` |
| `an_unexpected_output_becomes_a_secondary_output` (`smelter.rs`) | n'affirmait pas l'expérience | affirme `BASE_XP_GAIN` en plus | `:618-624` |

Deux tests **ajoutés**, chacun sur une ligne Java :

- `a_stale_block_hides_the_intruders_behind_it` (`smelter.rs`) — l'arrêt de boucle de
  `:595-599` ;
- `dumping_hands_the_secondary_outputs_to_the_warehouse` (`tests.rs`) — `:697-718`.

Un test existant aurait dû attraper C4 et ne l'a pas fait :
`the_fuel_request_needs_all_three_gaps` ne regardait que le drapeau
`fuel_request_made`, jamais la liste ni le compte portés par `needed`. Je lui ai
ajouté cette assertion (elle décrit `:111`, elle ne sauve aucune implémentation) :
c'est exactement la couverture qui manquait.

Aucun autre test n'a été touché, et aucun n'a été réécrit pour faire passer une
implémentation.

---

## Ce que j'ai gardé, et pourquoi

- **La délégation à `crate::ai_build::crafter`** (`decide`, `check_for_items`,
  `get_recipe`, `craft`, `execute`, `idle`) : la règle a un seul domicile, et cette
  relecture n'a trouvé aucune divergence entre ce que `state.rs` en fait et les lignes
  `AbstractEntityAICrafting.java:271-291`, `:324-422`, `:446-504`, `:511-572`,
  `:579-634` à l'exception de C6/C8, corrigées ici.
- **`accelerated` agrégé** (`facts.rs:486`) : Java appelle `serverTick` par four ; le port
  compte les ticks demandés (production × fours allumés). C'est le seul calcul possible
  sans l'API (`MANQUANT` #2), et le compte est exact pour un tick.
- **`max_daily_quantity`** (`facts.rs:622`) : aucune règle de l'IA du concasseur ne lit ce
  maximum — c'est le garde-fou du GUI (`BuildingCrusher.java:88-96`). Gardé parce qu'il
  explique le défaut à zéro du réglage, et documenté comme non lu.
- **`max_stack`** (`facts.rs:86-109`) et **`empty_main_hand`** (`facts.rs:367-375`) : deux
  faits qu'aucune règle ne lit, gardés et documentés comme tels (les deux `return pos` de
  `:564`/`:570`, et l'affichage `:384`). Les supprimer aurait été un changement de
  contrat public pour zéro gain de fidélité.
- **`Scene::furnace_at`** (`state.rs:573`) : accesseur public inutilisé par les règles,
  gardé pour un hôte qui veut relire le four en cours.
- **Deux ports de `AbstractEntityAIRequestSmelter`** (`MANQUANT` #8) : le boulanger
  d'`ai_work_01` porte les mêmes sept règles sous une autre forme. Je n'y ai pas touché —
  ce n'est pas mon dossier, et l'arbitrage revient à l'orchestrateur qui voit les deux
  compilés.

---

## Ce que je n'ai pas pu vérifier

1. **Rien n'a été compilé ni exécuté** (consigne de mission). Tout ce qui est écrit
   ci-dessus est une lecture, pas un `cargo test` vert. Si le compilateur râle, c'est sur
   du code que je viens d'écrire, pas sur une règle que j'ai affirmée fidèle.
2. **Les trajectoires de `tests.rs`** (`a_chef_walks_the_java_state_suite`,
   `a_crusher_goes_from_idle_to_crush`, `a_rule_can_ask_for_a_delay`) dépendent du
   compteur de ticks de `crate::ai::Machine` (`TickingTransition.java:118-121`) et de
   `ENTITY_AI_TICKRATE`. J'ai vérifié la **suite d'états** contre Java ; je n'ai pas
   vérifié le **nombre** de ticks qu'il faut pour l'atteindre, cela demande d'exécuter.
3. **`ItemStackUtils.compareItemStacksIgnoreStackSize`** sur deux stacks vides : j'ai
   supposé qu'un stack vide ne correspond à aucun item réel (donc `None` ≡ « ne
   correspond pas », `facts.rs:558-560`). Je n'ai pas ouvert l'implémentation de cette
   méthode pour le confirmer.
4. **`AbstractJobCrafter.finishRequest(boolean)`** : je n'ai pas lu ce que la méthode fait
   à la file de tâches (je suppose qu'elle en retire la tâche courante). C'est ce qui
   décide si `request_open = false` suffit à traduire `job.finishRequest(false)` ; sans
   cette lecture, C12 reste une décision de contrat et non une équivalence prouvée.
5. **`MathUtils.RANDOM` dans `idle`** (`:208`, `:231`, `:216`) : le port en fait des faits
   (`coin_a`, `coin_b`, `pick`) et je n'ai pas relu la branche complète, qui appartient à
   `ai_build`.
6. **Le calcul de statistiques** (`StatsUtil.trackStatByName`, `:148`, `:758`) et
   l'expérience par four (`:643`) : le port les écrit dans `memory.experience` /
   `delivered`, mais je n'ai pas vérifié qu'un hôte les consomme — c'est hors dossier.

---

## Pour l'orchestrateur

- Le travail est **prêt à compiler** : `port-check ai_work_02`.
- Le diff ne sort pas de `src/ai_work_02/` ; aucun `lib.rs`, `Cargo.toml`, `data/`,
  `assets/`, ni dossier d'un autre agent n'a été touché.
- Aucun commit n'a été fait (règle de mission).
- Deux variantes d'énumération ont bougé dans un type **local** (`TradeRefusal` :
  `+ToolMissing`, `−StaleFurnace`) : aucun autre module ne matche dessus, vérifié par
  `grep` sur tout `src/`.
- Si tu veux fermer le dernier écart de cette tranche, le seul qui demande un fichier
  hors dossier est le filet d'`afterDump` (`MANQUANT` #9) : il faut un
  `request_in_progress: bool` dans `CraftFacts` (`src/ai_build/crafter.rs`, structure
  documentée `:231-232`), et la règle s'écrit alors en cinq lignes dans
  `state::after_dump`.
