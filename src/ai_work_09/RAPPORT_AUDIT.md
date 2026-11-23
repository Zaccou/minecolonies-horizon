# RAPPORT D'AUDIT — `src/ai_work_09` contre le Java

Relecture de fidélité de la tranche « planteur / éleveur de poulets / cow-boy ».
Rien n'est porté de neuf ici : les buts de métier existaient, et ce document dit ce qui
a été vérifié règle par règle, ce qui divergeait, et ce qui a été corrigé.

`src/ai_work_09/plantation_specific/` **n'a pas été réaudité** (il l'a déjà été, voir son
`RAPPORT_AUDIT.md`) et **aucune de mes corrections ne le traverse** : le type qu'il
construit (`facts::FieldWork`) n'a pas changé de forme, donc son code et ses tests sont
intacts.

---

## 1. Méthode

Pour chaque règle, dans cet ordre :

1. ouverture du commentaire `fichier.java:ligne` du Rust, puis du Java à cette ligne ;
2. **re-dérivation de la règle depuis le Java avant de relire le Rust** — borne, ordre
   des branches, constante, cas vide, ce qui est gardé entre deux ticks ;
3. comparaison, et correction dans le Rust **seulement** là où une ligne Java contredit
   le code ;
4. quand une attente de test était fausse au regard du Java, correction du **test** en
   citant la ligne qui tranche (un seul cas : le ramassage, §3.1).

Deux vérifications mécaniques en plus de la lecture :

- **toutes les références `fichier.java:ligne` du module** (48 fichiers Java cités, 610
  références) ont été résolues sur le dépôt : aucune ne pointe un fichier absent ni une
  ligne au-delà de la fin du fichier. C'est un contrôle de forme, pas de fond — une ligne
  existante peut citer la mauvaise règle, et c'est la lecture qui l'a montré (§3.5).
- les quatre classes du lot (`EntityAIWorkPlanter` 490 l., `AbstractEntityAIHerder` 874,
  `EntityAIWorkChickenHerder` 74, `EntityAIWorkCowboy` 270) et les neuf classes de
  support (`AbstractEntityAICrafting` 785, `AbstractEntityAIBasic` 469,
  `AbstractEntityAIInteract`, `IPlantationModule`, `BuildingExtensionsModule`,
  `EntityNavigationUtils`, `AbstractWalkToProxy`, `AbstractAISkeleton`,
  `BasicStateMachine`) ont été lues en entier.

**Ce que j'ai mesuré et qui a changé une conclusion.** Deux retours booléens de Java se
lisent à l'envers : `walkToPos(...)` rend « arrivé » (`EntityNavigationUtils.java:140-168`,
`:168` pour la comparaison `dist <= distToDesired`) alors que `walkWithProxy(...)` rend
« **en train de marcher** » (`AbstractEntityAIBasic.java:898`, `:910`). Le port avait
aligné les deux sur le même sens. C'est la divergence n° 1 ci-dessous.

**Compilation.** Aucune : la consigne de la tranche interdit à l'agent de compiler, c'est
l'orchestrateur qui compile et renvoie les erreurs. Les 85 tests du module sont un
**compte de `#[test]`**, pas un résultat de `cargo test` — le vert reste à confirmer par
`port-check ai_work_09`.

---

## 2. Tableau de vérification

Verdicts : **conforme** = la règle Rust redonne la décision Java ; **corrigé** = elle ne
la donnait pas (§3) ; **approché** = la règle Java est rejouée par un fait ou un test
géométrique, la perte est dite (§4) ; **non porté** = la règle n'existe pas dans le
port, et le `MANQUANT.md` dit pourquoi.

### 2.1 Planteur — `EntityAIWorkPlanter.java`

| # | Règle (Rust) | Java | Verdict |
| ---: | --- | --- | --- |
| P1 | `register` : six cibles, cadences `STANDARD_DELAY` / `TICKS_20` | `:78-84` | conforme |
| P2 | `prepare` : `activeModuleResult != null` → `WORK_FIELD`, sinon `PICK_FIELD` | `:88-95` | conforme |
| P3 | `pickField` : `building == null \|\| level < 1` → `IDLE` ; `hasNoExtensions` → `IDLE` ; champ nul → `IDLE` | `:105-120`, `:141` | conforme (le port n'a pas de `building` nul : `level < 1` en tient lieu, et c'est documenté au-dessus) |
| P4 | `pickField` : compteur du champ remis à zéro quand le champ a changé | `:123-134` | conforme (via `previous_field`) |
| P5 | `moveToField` : champ nul → `PICK_FIELD` ; marche → `getState()` ; sinon `DECIDE_FIELD_WORK` | `:159-173` | conforme |
| P6 | `decideFieldWork` : champ nul → `PICK_FIELD` ; pas de position → `resetActiveField` + `IDLE` ; sinon construction du résultat | `:180-199` | conforme (+ refus nommé là où Java lèverait un NPE) |
| P7 | `workField` : marche vers la position de l'action, l'état ne change pas | `:209-212` | conforme |
| P8 | `workField` : `switch` des cinq actions, `NONE` → `FINISHED` | `:214-221` | conforme |
| P9 | `workField` : seules `PLANT`, `BONEMEAL`, `HARVEST` comptent une action | `:227-232`, `IPlantationModule.java:176-180` | conforme |
| P10 | `workField` : reset de position puis de champ, **limite lue sur le module du résultat** | `:234-244`, `:208`, `:239` | **corrigé** (§3.2) |
| P11 | `workField` : `NEEDS_ITEM` jette le résultat et rentre à la hutte | `:249-253` | conforme |
| P12 | `returnToBuilding` : marche → `getState()` ; `needsCurrently` → `GATHERING_REQUIRED_MATERIALS` ; sinon `IDLE` | `:263-276` | conforme |
| P13 | `handlePlantingAction` : `Stack(graine, getPlantsToRequest(), 1)`, `minCount` = 1 | `:301-327` | conforme (`Stack.java:101` pour l'ordre des arguments) |
| P14 | `handleBonemealAction` : `StackList(bonemeal, FERTILIZER, 16, 1)`, `minCount` = 1 | `:334-355` | conforme (`StackList.java:123`) |
| P15 | `handleMiningAction` : pas d'outil → `NEEDS_ITEM` ; `mineBlock` faux → `BUSY` | `:362-385` | conforme |
| P16 | `checkIfItemsUnavailable` : compare au **`getMinimumCount()`**, pas au `getCount()` | `:393-405` | conforme |
| P17 | `decide` : `hasWorkToDo` mort, marche vers la hutte, seuil de vidage, `getNextCraftingState()` → `IDLE` → `PREPARING` | `:416-425` + `AbstractEntityAICrafting.java:271-291`, `:300-302` | conforme (citations corrigées, §3.4) |
| P18 | `getActionsDoneUntilDumping` : 32 hors des deux états de champ, limite du module dessus | `:445-459` | conforme |
| P19 | `hasWorkToDo` = `true` sans condition, donc `canGoIdle` = `false` | `:468-482` | conforme |
| P20 | `XP_PER_HARVEST`, `BONEMEAL_TO_KEEP`, `ACTIONS_UNTIL_DUMP` | `:56`, `:51`, `CitizenConstants.java:166` | conforme |

### 2.2 Éleveur — `AbstractEntityAIHerder.java`

| # | Règle (Rust) | Java | Verdict |
| ---: | --- | --- | --- |
| H1 | `register` : huit cibles, cadences `1` / `TICKS_SECOND` / `DECIDING_DELAY` 80 / `BREEDING_DELAY` 40 / `BUTCHER_DELAY` 20 | `:139-148` | conforme |
| H2 | `getActionsDoneUntilDumping` = `ACTIONS_FOR_DUMP` 10 | `:152-156` | conforme |
| H3 | `decideWhatToDo` : ordre ramassage → abattage → accouplement → nourrissage, **un tirage par branche sauf l'accouplement** | `:230-245` | conforme |
| H4 | `decideWhatToDo` : `hasBreedingItem` = compte `> 1` (pas `>= 1`) | `:227-228` | conforme |
| H5 | `decideWhatToDo` : `breedTimeOut -= DECIDING_DELAY` avant la boucle, `== 0` exigé pour accoupler | `:203-206`, `:238` | conforme |
| H6 | `isBreedAble` : `age == 0 && (isInLove \|\| canFallInLove)` | `:257-260` | conforme |
| H7 | `isFeedAble` : portée, jamais appelée | `:268-271` | conforme (constat mort, dit) |
| H8 | `canBreedChildren` = réglage `BREEDING` | `:278-281` | conforme |
| H9 | `startWorkingAtOwnBuilding` : marche → `getState()` ; sinon `PREPARING` | `:288-295` | conforme |
| H10 | `prepareForHerding` : `current_module == null` → `DECIDE` ; hache manquante → `getState()` ; sinon `DECIDE` | `:302-328` | conforme |
| H11 | `butcherAnimals` : module → hache → liste vide → cible, puis tuer/refrapper | `:335-390` | conforme |
| H12 | `butcherAnimals` : cible = le plus loin du centre, remplacée par un animal à ciel caché | `:354-375` | conforme |
| H13 | `getCenterOfHerd` : moyenne des positions puis `BlockPos.containing` (plancher) | `:398-412` | approché (§4.1) |
| H14 | `breedAnimals` : ordre module → file en cours → moins de deux → pas de partenaire → item → file → `IDLE` ; délais 1200 / 400 / 1200 | `:419-484` | conforme |
| H15 | `canMate` : les deux accouplables puis `first.canMate(second)` | `:493-510` | approché (§4.2) |
| H16 | `feedAnimal` : item → premier animal non nourri depuis 5 min → marche → nourrir + noter l'heure | `:517-568` | conforme |
| H17 | `pickupItems` : **`walkWithProxy` vrai tant qu'il marche** → `getState()` ; sinon compter + `DECIDE` | `:575-588` | **corrigé** (§3.1) |
| H18 | `walkingToAnimal` : `!walkToPos(worker, pos, 2, true)` | `:622-632` | approché (§4.2) |
| H19 | `breedTwoAnimals` : `isInLove`/mort → retirer ; marche → `break` ; rejoint → accoupler + retirer | `:639-665` | conforme |
| H20 | `chanceToButcher` : 0 si `!BREEDING && taille <= max`, 0 si `grownUp <= 3`, sinon `0,5 × (grownUp/max)⁴` | `:673-696` | conforme (dont `Infinity` à 0) |
| H21 | `equipTool` / `equipItem` : réponse lue en fait (`has_axe`, `breeding_item_equipped`) | `:705-752` | approché (§4.2) |
| H22 | `getButcheringAttackDamage` de la classe mère = 5 | `:848-851` | conforme |
| H23 | `getExtraItemsNeeded` du cow-boy : *quelles* piles demander | `EntityAIWorkCowboy.java:122-137` | non porté (requêtes) |

### 2.3 Éleveur de poulets — `EntityAIWorkChickenHerder.java`

| # | Règle (Rust) | Java | Verdict |
| ---: | --- | --- | --- |
| C1 | La classe n'enregistre **aucune** cible : sa table est celle du parent | `:35-38` | conforme |
| C2 | `breedAnimals` / `butcherAnimals` ne changent qu'un statut visible | `:46-58` | conforme (non décisionnel) |
| C3 | `butcherAnimal` : `nextInt(1 + (100 - skill) / 5) <= 1`, division entière | `:60-73` | conforme (`ONE_HUNDRED_PERCENT`, `Constants.java:50`) |
| C4 | Préconditions du coup : animal non nul, rejoint, **main non vide** | `:63` | approché (§4.3) |

### 2.4 Cow-boy — `EntityAIWorkCowboy.java`

| # | Règle (Rust) | Java | Verdict |
| ---: | --- | --- | --- |
| B1 | `register` : `COWBOY_MILK` et `COWBOY_STEW`, cadence **1** | `:69-72` | conforme |
| B2 | `decideWhatToDo` : `super` d'abord, puis les deux refroidissements **indépendants**, chacun décrémenté d'un cran, chacun exigeant `result == START_WORKING` | `:96-120` | conforme |
| B3 | `milkCows` : seau en poche ou dans la hutte (et arrivé), sinon refroidissement 10 + `DECIDE` | `:148-160` | conforme |
| B4 | `milkCows` : première vache/chèvre adulte hors vache-champignon, sinon refroidissement | `:162-169` | conforme |
| B5 | `milkCows` : item en main **et** arrivé → compteur + `INVENTORY_FULL` ; sinon `getState()` | `:171-190` | conforme |
| B6 | `milkMooshrooms` : bol, vache-champignon non bébé, `CONSUME`, compteur + `INVENTORY_FULL` dans tous les cas | `:198-249` | conforme |
| B7 | `getButcheringAttackDamage` = `max(1, primarySkill / 10)` | `:251-255` | conforme |
| B8 | `breedAnimals` / `butcherAnimals` ne changent qu'un statut visible | `:257-269` | conforme |
| B9 | `canTryToMilk` / `canTryToStew` : `current < MILKING_AMOUNT` / `STEWING_AMOUNT` | `BuildingCowboy.java:255-266` | conforme (faits) |
| B10 | `onMilked` / `onStewed` : deux compteurs montés d'un cran | `BuildingCowboy.java:271-281` | non porté (dit) |
| B11 | `onWakeUp` : remise à zéro des compteurs au bout de `MILKING_DAYS` | `BuildingCowboy.java:240-250` | conforme (constantes) |

### 2.5 Moteur et états

| # | Règle (Rust) | Java | Verdict |
| ---: | --- | --- | --- |
| M1 | 11 états de métier + 8 de base rendus à `crate::ai` | `AIWorkerState.java:357-405`, `:629-633` | conforme |
| M2 | `isOkayToEat` : `PLANTATION_WORK_FIELD` et `HERDER_PICKUP` seuls à `true` | `:632`, `:367` | conforme |
| M3 | Quatre cibles de retour des états de base, avec **leurs** cadences | `AbstractEntityAIBasic.java:226`, `:238`, `:242`, `:251` | **corrigé** (§3.3) |
| M4 | `dump_due` : état ≠ `INVENTORY_FULL`, interruptible, plein **ou** seuil, pas livreur | `:409-416` + `AbstractAISkeleton.java:126-130` | conforme (`wantInventoryDumped` de base rend `false`, `:435-438`) |
| M5 | Règle de piège de la machine | `BasicStateMachine.java:224-228` | conforme (citation resserrée, §3.5) |

---

## 3. Divergences corrigées

### 3.1 Le ramassage de l'éleveur était à l'envers — `herder::pickup_items`

**Java.** `AbstractEntityAIHerder.java:579-587` :

```java
final List<? extends ItemEntity> items = searchForItemsInArea();
if (!items.isEmpty() && walkWithProxy(items.get(0).blockPosition(), 1))
{
    return getState();
}
this.incrementActionsDone();
this.worker.decreaseSaturationForContinuousAction();
return DECIDE;
```

et `walkWithProxy` (`AbstractEntityAIBasic.java:898-910`) : « `@return` true while walking
to the block », `return true` quand `proxy.walkToBlock(...)` a rendu faux, `return false`
après `worker.getNavigation().stop()`. `walkToBlock` rend « true if arrived »
(`AbstractWalkToProxy.java:82-84`).

Donc : **tant qu'il marche, il ne compte rien et reste sur `HERDER_PICKUP`** ; arrivé, il
compte une action et rend `DECIDE`.

**Avant** (le port comptait exactement à l'inverse) :

```rust
    if trade.items_on_ground > 0 {
        if let Some(item) = trade.first_item {
            if at_item(facts, item) {      // arrivé
                return Decision::stay();   // → ne compte rien
            }
        }
    }
    facts.inventory.actions_done += 1;      // ← comptait pendant la marche
```

**Après** :

```rust
    if trade.items_on_ground > 0 {
        if let Some(item) = trade.first_item {
            if !at_item(facts, item) {              // encore en marche
                return Decision::refuse(WorkRefusal::NotAtItem);
            }
        }
    }
    facts.inventory.actions_done += 1;              // arrivé (ou plus d'item)
    if trade.items_on_ground == 0 { /* NothingToPickUp */ }
    Decision::go(WorkState::Base(WorkerState::Decide))
```

**Ce que ça change en jeu** : l'ancienne version consommait un cran du quota de dix
actions **par tick de marche** (`HERDER_PICKUP` a une cadence de 20 ticks) et n'en
consommait aucun à l'arrivée — le seuil de vidage se remplissait donc pendant le trajet,
et pas en ramassant. La nouvelle compte une action **à l'arrivée**, comme Java.

**Le test qui tenait l'erreur a été corrigé, pas l'implémentation** :
`picking_up_counts_an_action_even_while_walking_to_the_item` devient
`walking_to_an_item_counts_nothing_and_the_arrival_counts_one_action` et affirme
`actions_done == 0` pendant la marche, `== 1` à l'arrivée.

Le commentaire de module (point 6) et `MANQUANT.md` §1.1 et §2.7 disaient la même chose à
l'envers : réécrits. `WorkRefusal::NotAtItem` documentait « a répondu faux » : corrigé en
« a répondu vrai, c'est-à-dire qu'il marche encore ».

### 3.2 La limite d'action du planteur venait du champ, pas du module du résultat — `planter::work_field`

**Java.** `EntityAIWorkPlanter.java:208` puis `:239` :

```java
IPlantationModule planterModule = activeModuleResult.getModule();   // :208
...
if (activeModuleResult.shouldResetCurrentField() || currentFieldActionCount >= planterModule.getActionLimit())  // :239
```

`activeModuleResult` **porte** son module (`PlantationModuleResult.module`,
`IPlantationModule.java:56-59`), posé par `result.build(planterModule, position)`
(`EntityAIWorkPlanter.java:196-197`). La limite ne vient donc pas du champ **courant**.

**Avant** :

```rust
let limit = trade.field.as_ref().map(|field| field.action_limit).unwrap_or(0);
```

Deux défauts : quand le champ est encore là, la valeur est la bonne par coïncidence (le
module du résultat est celui du champ) ; quand le champ est dé-affecté **au milieu d'une
action** — le cas que `:127-130` décrit explicitement — le repli `0` rendait vrai
`currentFieldActionCount >= 0` et le planteur **rendait le champ à chaque tick** au lieu
de finir son action.

**Après.** La limite est mémorisée avec la réponse, au moment où le module la donne :

```rust
// decide_field_work, :197
memory.planter.set_active_result(decided, field.action_limit);
// work_field, :239
let limit = memory.planter.active_action_limit;
```

`PlanterMemory::active_action_limit` est documenté comme « `activeModuleResult.getModule()`
réduit à `getActionLimit()` », et `set_active_result` / `clear_active_result` font tomber
la réponse et sa limite ensemble (`:246`, `:251`), comme le seul champ Java.

La limite n'a pas été ajoutée à `FieldWork` : il aurait fallu la faire remonter aux
**treize** modules de `plantation_specific/` (chacun répond déjà `getActionLimit()`), donc
retoucher un dossier déjà audité pour la même valeur ; la mémoire du planteur est le seul
endroit où Java la lit.

Deux tests ajoutés : `deciding_on_a_position_keeps_the_limit_of_the_module_that_answered`
(5 pour un champ simple, 10 pour le bambou) et
`the_limit_survives_a_field_unassigned_mid_action` (compte 2, limite 5, champ disparu →
`DECIDE_FIELD_WORK`, pas `PICK_FIELD`).

### 3.3 Trois cadences de retour étaient fausses — `mod::register_handover`

Les quatre transitions de retour vers `IDLE` utilisaient `STANDARD_DELAY` (5) sauf une.
Java donne une cadence par cible, et ce ne sont pas les mêmes
(`AbstractEntityAIBasic.java`) :

| Cible | Java | Avant | Après |
| --- | --- | --- | --- |
| `INVENTORY_FULL` → `IDLE` (`afterDump`, `:1213-1222`) | `new AITarget(INVENTORY_FULL, this::dumpInventory, 20)` `:226` | 5 | **20** |
| `NEEDS_ITEM` → `IDLE` (`waitForRequests`) | `new AITarget(NEEDS_ITEM, this::waitForRequests, 40)` `:238` | 5 | **40** |
| `GATHERING_REQUIRED_MATERIALS` → `IDLE` (`getNeededItem`) | `new AITarget(GATHERING_REQUIRED_MATERIALS, this::getNeededItem, TICKS_SECOND)` `:242` | 5 | **20** |
| `PAUSED` → `IDLE` | `new AITarget(PAUSED, () -> !this.isPaused(), () -> IDLE, TICKS_SECOND)` `:251` | 20 | 20 (inchangé) |

Une constante nommée `WAIT_FOR_REQUESTS_DELAY = 40` a été posée pour le cas qui n'est pas
`TICKS_SECOND`, avec sa ligne. Les valeurs 20 / 40 / 20 sont celles que
`crate::ai::worker` enregistre déjà pour les mêmes cibles : le port ne se contredit plus
lui-même.

### 3.4 `decide` du planteur : quatre lignes Java décalées de quatre

Le commentaire citait `AbstractEntityAICrafting.java:269-271` (`!hasWorkToDo()`),
`:281-284` (`!walkToBuilding()`) et `:286-290` (seuil de vidage). Les lignes réelles sont
`:273-275`, `:279-281` et `:284-287` — `:271` est la signature de la méthode, et `:281`
est le `return START_WORKING`, pas le `if`. Corrigé dans `planter::decide` et dans son
test. `:300-302` (`getNextCraftingState` → `IDLE`) était juste.

### 3.5 Autres citations fausses

| Où | Citait | Règle réelle | Corrigé en |
| --- | --- | --- | --- |
| `mod::register_handover` | `EntityAIWorkPlanter.java:187` | `:187` est vide ; le `return IDLE` de `decideFieldWork` est `:193` | `:190-194` |
| `cowboy.rs` (constantes) | `BuildingCowboy.java:238-249` | `onWakeUp` est `:240-250` | `:240-250` |
| `facts::FieldWork::plant` | « `new Builder().plant(position)` avec un reset de position (`:361-366`) » | `plant()` seul laisse `resetState` à `NONE` ; c'est `pickNewPosition()` (`:371-375`) qui pose `POSITION` | citation des deux, plus les quatre modules qui les chaînent |
| `mod.rs`, `tests.rs` | `BasicStateMachine.java:220-228` | le bloc du piège est `:224-228` | `:224-228` |

### 3.6 Deux phrases de documentation qui disaient le contraire du Java

- `herder.rs` point 5 : « il n'est jamais remis à zéro explicitement : il **traverse**
  zéro ». Les trois délais posés (`:438` 1200, `:462` 400, `:481` 1200) sont des
  multiples de `DECIDING_DELAY` 80 : `breedTimeOut` **tombe exactement sur 0**, et la
  garde `> 0` (`:203`) l'y laisse. La phrase est maintenant celle-là, avec la conséquence
  (un délai non multiple de 80 sauterait le zéro).
- `MANQUANT.md` §1.1 réduisait `walkWithProxy` à `herder::at_item` sans dire qu'il est
  **retourné** ; c'est précisé, avec le renvoi au §2.7 réécrit.

---

## 4. Divergences gardées, et pourquoi

### 4.1 `getCenterOfHerd` sur des positions de bloc (`:398-412`)

Java moyenne `animal.position()` — des doubles, la position exacte de l'entité — puis
`BlockPos.containing(...)`, qui plancher. Le port moyenne `HerdAnimal::at`, qui est
`animal.blockPosition()` (déjà plancher). Deux bêtes à 0,5 et 3,5 ont un centre Java à 2
et un centre porté à 1.

**Conservé** parce que la seule conséquence est l'**ordre** de tri des cibles
(`:357` pour l'abattage, `:445` pour l'accouplement) et qu'un décalage d'un bloc ne
change le choix que si deux bêtes sont à quasi-égalité de distance. Corriger demanderait
un second champ de position exacte dans `HerdAnimal`, donc de retoucher tous les faits et
tous les scénarios pour un cas de bord. C'est dit ici et dans `facts.rs` plutôt que
corrigé en silence.

### 4.2 Résultats de chemin et manipulations d'entités

- `walkingToAnimal` (`:622-632`) est `!walkToPos(...)`, qui répond sur un **chemin**
  (`EntityNavigationUtils.java:129` « True when arrived »). Le port garde le test
  géométrique (`herder::walking_to_pos`, portée 2). Perte : une entité à deux blocs dont
  le chemin est encore en calcul répond « vrai » en Java et « arrivé » ici.
- `canMate` (`:493-510`) pose `setInLoveTime(5)` sur deux bêtes, demande `canMate`, puis
  restaure : non rejouable hors du monde. Le port lit la réponse (`HerdAnimal::can_mate`).
- `equipTool` / `equipItem` (`:705-752`) sont des écritures d'inventaire ; le port lit
  `has_axe` / `breeding_item_equipped`.

Les trois sont déjà écrites dans `MANQUANT.md` §1.1, §1.2 et §1.8 ; la relecture les a
confirmées et n'a rien trouvé de plus.

### 4.3 Les préconditions du coup de l'éleveur de poulets (`EntityAIWorkChickenHerder.java:63`)

Java exige `animal != null && !walkingToAnimal(animal) && !isEmpty(mainHandItem)` **avant**
de tirer. Le port expose la règle du tirage seule (`herder::chicken_hit_lands(skill, draw)`)
et laisse les préconditions à l'appelant, qui remplit `killed` ; `walking_to_animal` est
en revanche bien vérifié dans `butcher_animals` (`:399-401`).

Conséquence assumée : deux faits du lot ne sont lus par aucune décision —
`HerdFacts::main_hand_empty` (`:63`) et `HerdFacts::chicken_draw` (`:67`), le second
doublonnant le paramètre de `chicken_hit_lands`. Ils restent comme observations pour
l'appelant ; un lecteur qui cherche « qui lit ça » doit trouver cette ligne.

### 4.4 Refus nommés que rien n'émet

`FieldNotHeld`, `PlantBlocked`, `MiningIncomplete`, `BreedingCoolingDown`,
`MilkCoolingDown`, `StewCoolingDown` sont déclarés, documentés, testés comme porteurs
d'une ligne Java — et **jamais produits par une décision**. Java n'a pas de type
équivalent : chacun de ces cas y est un `return getState()` muet, ou une branche que le
port a rangée autrement (`PlantBlocked` : `setBlockAndUpdate` faux est `BUSY`, pas un
refus distinct — `handle_planting` rend `Busy`). Conservés parce qu'un appelant peut les
vouloir pour son journal, et signalés ici pour qu'ils ne passent pas pour vivants.

### 4.5 Deux ajouts du port, qui ne changent aucune décision

- `WorkRefusal::NoActiveResult` et `ModuleAnsweredNothing` remplacent deux
  `NullPointerException` (`EntityAIWorkPlanter.java:208` et `:196-197`) par un état et un
  nom. Java n'a pas de branche ici : il plante.
- `WorkRefusal::NoFactsForTrade` : faits d'un autre métier. Ce n'est pas une branche
  Java, et c'est écrit dans `WorkRefusal::java()`.

---

## 5. Ce que je n'ai pas pu vérifier

1. **Que ça compile et que les tests passent.** Aucune compilation lancée (consigne) :
   les 85 `#[test]` sont comptés, pas exécutés. Deux tests sont nouveaux, un est renommé
   et réécrit, et six sites de test construisent maintenant la réponse avec sa limite.
2. **`wantInventoryDumped()`** est absent de `dump_due`. Mesuré : la méthode de base rend
   `false` (`AbstractEntityAIBasic.java:435-438`) et aucun des trois métiers ne la
   surcharge (`grep` sur `core/entity/ai/workers/` : seuls `EntityAIWorkFarmer`,
   `EntityAIWorkUndertaker` et l'enchanteresse le font). Non porté, donc, mais pas
   vérifiable par test ici.
3. **Le rayon de recherche des entités.** `searchForAnimals` / `searchForItemsInArea`
   (`:596-614`) passent par `WorldUtil.getEntitiesWithinBuilding`, dont la boîte dépend de
   la hutte et de ses extensions. Le port reçoit une liste déjà filtrée : il ne peut pas
   dire si l'appelant a pris la bonne boîte. C'est le contrat de `HerdFacts::animals`.
4. **`getNextWorkingPosition` / `decideFieldWork` / `getActionLimit`** des cinq familles
   de modules génériques (et des treize modules de `plantation_specific/`) : réponses
   lues, jamais rejouées. `plantation_specific/` les porte ; hors périmètre ici.
5. **Un point de sémantique de chemin non mesuré** : `is_living_at_site` compare
   `dist_sqr < range²` (strict) alors que `walkToPos` compare `dist <= distToDesired`
   (`EntityNavigationUtils.java:168`), donc la borne exacte diffère d'un bloc au bord du
   rayon. L'helper est dans `crate::ai::facts`, hors de ma zone d'écriture : signalé, pas
   corrigé.
6. **`BasicStateMachine` : l'ordre d'évaluation des trois passes** n'a pas été revérifié ;
   il appartient à `crate::ai::state`, déjà porté et testé là-bas.

---

## 6. Ce qui a changé, fichier par fichier

| Fichier | Changement |
| --- | --- |
| `herder.rs` | `pickup_items` remis dans le sens de `walkWithProxy` (§3.1) ; doc `at_item` ; point 5 et point 6 du module réécrits ; test renommé et réécrit |
| `planter.rs` | limite d'action lue sur la mémoire du résultat (§3.2) ; quatre citations corrigées (§3.4) ; 2 tests ajoutés ; 6 sites de test passent par `set_active_result` |
| `facts.rs` | `PlanterMemory::active_action_limit` + `set_active_result` / `clear_active_result` ; doc de `FieldWork::plant` corrigée (§3.5) |
| `mod.rs` | trois cadences de retour corrigées + `WAIT_FOR_REQUESTS_DELAY` (§3.3) ; deux citations corrigées (`:187`, `BasicStateMachine`) |
| `state.rs` | doc de `NotAtItem` / `NothingToPickUp` remise dans le bon sens |
| `cowboy.rs` | citation `BuildingCowboy.java:240-250` |
| `MANQUANT.md` | §1.1, §1.5 (`getExtraItemsNeeded`), §1.4 (six écritures au lieu de quatre), §2.6 et §2.7 réécrits |
| `RAPPORT.md` | compte de lignes et de tests mis à jour (5 427 l. / 85 tests) |

Aucun fichier hors de `src/ai_work_09` n'a été touché, et
`src/ai_work_09/plantation_specific/` est inchangé.
