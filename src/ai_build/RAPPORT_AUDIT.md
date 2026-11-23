# RAPPORT_AUDIT — `src/ai_build` contre le Java de MineColonies

Audit de fidélité du 18/11/2026. Périmètre : les six fichiers du module (5 5xx lignes avec ce rapport
exclu), Java de référence lu en entier pour les méthodes citées :
`AbstractEntityAIInteract` (469 l.), `AbstractEntityAIStructure` (1 168), `AbstractEntityAIStructureWithWorkOrder`
(545), `EntityAIStructureBuilder` (340), `AbstractEntityAICrafting` (785), `EntityAIWorkDeliveryman` (662),
plus `AbstractEntityAIBasic` (1 925), `BuildingStructureHandler`, `BuildingResourcesModule`, `WorkerUtil`,
`AIWorkerState` (712), et côté Structurize `StructurePlacer` (689), `AbstractBlueprintIterator`,
`BlockUtils`.

**Aucune compilation n'a été lancée** (consigne du brief) : la commande que j'aurais lancée est en §10.

---

## 0. D'où vient la liste de travail

Il n'y avait **ni `RAPPORT.md` ni `RAPPORT_AUDIT.md`** dans `src/ai_build/` avant cet audit. La liste de
travail vient donc, comme le prévoit la méthode :

1. de `MANQUANT.md`, qui est court et **exact sur tout ce que j'ai pu vérifier** (les dix sections
   mesurées une par une, aucune contradiction trouvée ; j'y ai ajouté les §11 et §12 que cet audit a
   ouverts) ;
2. des en-têtes `//!` et des doc-comments des six fichiers — chaque affirmation citant
   `fichier.java:ligne` a été ouverte à la ligne citée.

Ce qui suit est classé par fichier. Chaque écart donne la citation **fausse** avec ce que la ligne citée
dit réellement, la correction appliquée, et le test qui la tient.

---

## 1. `work_time.rs` — la table des durées

### 1.1 La durée de minage a **trois** branches, pas deux — et la troisième manquait

Le fichier annonçait « the mining delay and its **two** branches » (`work_time.rs:4`). Le code de
`getBlockMiningTime` en a trois (`AbstractEntityAIInteract.java:315-325`) :

```java
317:        if (worker.getMainHandItem() == null)
319:            return (int) state.getDestroySpeed(world, pos);      // ← branche 1
322:        return MineColonies.getConfig().getServer().pvp_mode.get()
323:                 ? BLOCK_MINING_DELAY / 2                          // ← branche 2
324:                 : calculateWorkerMiningDelay(state, pos);         // ← branche 3
```

La branche 1 **n'était pas portée** : `MiningTime` n'avait aucun moyen de dire « main vide ». Ajout de
`MiningTime::empty_hand` (défaut `false`) et de la branche, en **premier**, comme Java. Correction des
deux affirmations qui en dépendaient (`work_time.rs:4` et `:24-27`).

Note honnête : sur 1.20.1 `getMainHandItem()` répond `ItemStack.EMPTY` et jamais `null` — la branche de
Java est une garde que le jeu n'atteint pas. Elle reste portée parce qu'elle est dans la méthode copiée,
et c'est écrit tel quel dans la doc du champ.

Test : `an_empty_hand_answers_the_blocks_destroy_speed`.

### 1.2 Le buff du builder s'applique aussi aux deux sorties anticipées

`EntityAIStructureBuilder.java:278-282` :

```java
279:    public int getBlockMiningTime(...)
281:        return (int) (super.getBlockMiningTime(state, pos) * SPEED_BUFF_0);
```

`super` est **toute** la méthode parente : le `0.5` s'applique donc au `250` du mode PvP comme à la
durée renvoyée par la formule. Le port sortait **avant** le buff dans les deux branches anticipées, et le
test `pvp_mode_is_a_flat_250_ticks_whatever_the_block` figeait ce comportement avec `builder_buff: true`
— il attendait `250` là où Java calcule `125`.

Correction : `mining_ticks` calcule d'abord la réponse de la branche, puis applique le buff une seule
fois. Test **corrigé contre le Java** (l'attente `250` avec `builder_buff: true` était fausse) et
l'assertion `125` ajoutée avec la ligne `:281` en commentaire.

### 1.3 Un pourcentage inventé dans la doc

`work_time.rs:17-19` affirmait : « a port that used doubles and truncated at the end would quietly make
every builder **12 % faster** at the top of the scale ». C'est faux aux deux bouts :

| niveau | `150 / (n/2 + 10)` avec `int` | avec doubles | écart |
| ---: | ---: | ---: | --- |
| 11 | `150 / 15 = 10` | `150 / 15.5 = 9` | 10 % |
| 19 | `150 / 19 = 7` | `150 / 19.5 = 7` | **0 %** |

Le désaccord est sur les niveaux **impairs**, pas « au haut de l'échelle », et il n'est pas de 12 %.
Remplacé par la paire mesurée, et le test `the_placing_delay_halves_the_level_before_it_divides`
(lignes 10 / 11 / 12) fixe les deux parités.

### 1.4 Vérifié sans changement

| Règle | Java | Mesure |
| --- | --- | --- |
| `BLOCK_MINING_DELAY = 500` | `AbstractEntityAIInteract.java:100` | ✓ |
| `LEVEL_MODIFIER = 0.85` | `:54` | ✓ |
| `BUILD_BLOCK_DELAY = 15` | `AbstractEntityAIStructure.java:86` | ✓ |
| `PROGRESS_MULTIPLIER = 10` | `CitizenConstants.java:261` | ✓ |
| `SPEED_BUFF_0 = 0.5` | `EntityAIStructureBuilder.java:45` | ✓ |
| `HIT_DELAY = 10`, `PROGRESS_MULTIPLIER = 10`, `MAX_LEVEL = 50`, `HITTING_TIME = 3` | `AbstractEntityAICrafting.java:73`, `:78`, `:83`, `:88` | ✓ |
| `craft_hits = 10 / min(L/2+1, 50) * 3` | `:734-738` | ✓ (0→30, 2→15, 4→9, 6→6, 18→3, 20→0, 300→0) |
| `place = (150 / (n/2 + 10)) * (1 - effet)` | `AbstractEntityAIStructure.java:531-532` | ✓ truncature **avant** le facteur de recherche |
| cadence `CRAFT = HIT_DELAY` | `:169` | ✓ |

---

## 2. `order.rs` — l'ordre de pose, et **ce qui arrive quand le bloc existe déjà**

C'est le point du brief qui a donné le plus gros écart.

### 2.1 La règle « le monde porte déjà le bloc » n'était pas portée du tout

`AbstractBlueprintIterator.iterateWithCondition` (`:91-119`) fait **deux** tests par position, pas un :

```java
105:            if (skipCondition.test(info, worldPos, structureHandler))     // le prédicat de l'étage
107:                continue;
109:            else if (!isRemoving() && IPlacementHandler.doesWorldStateMatchBlueprintState(...)
110:                        && info.getEntities().length == 0)
111:                structureHandler.triggerSuccess(progressPos, Collections.emptyList(), false);
112:                continue;                                                  // ← position jetée
```

Le second test n'existait nulle part dans le module. Conséquences dans le Java, toutes mesurées :

- le `false` de `triggerSuccess` est `placement` : `BuildingStructureHandler.java:240-249` n'ajoute de
  l'XP et n'appelle `reduceNeededResources` que si `placement` est vrai → **aucun matériau consommé** ;
- `StructurePlacer` n'atteint jamais `hasRequiredItems` pour cette position (`:352`), donc
  `hasListOfResInvOrRequest` n'est jamais appelé → **aucun matériau demandé** ;
- `StructurePlacer` refait le même test une fois de plus, plus tard, à `:342-345`.

Ajout : `Skip::AlreadyPlaced`, `StepFacts::world_matches_blueprint`, `StepFacts::entities_here`, et
`goes_through_the_iterator(stage)` qui dit quels étages prennent le test. Trois étages ne le prennent
pas, et pour trois raisons différentes :

- `CLEAR_WATER` n'utilise pas l'itérateur du tout (`StructurePlacer.java:416`, `clearWaterStep`) ;
- `REMOVE_WATER` et `REMOVE` appellent `setRemoving()` (`:445`, `:450`), premier terme du `!isRemoving()` ;
- **`CLEAR` le prend** : il n'appelle jamais `setRemoving()`, donc une position déjà conforme est laissée
  tranquille même pendant le déblayage. C'est contre-intuitif et c'est écrit dans la doc.

Tests : `a_block_the_world_already_holds_is_left_alone`,
`a_position_carrying_an_entity_is_never_skipped_by_the_match_rule` (le troisième terme,
`info.getEntities().length == 0`, qui n'a rien à voir avec le test global du `SPAWN`).

### 2.2 `skipRemoval` avait un quatrième terme que Java n'a pas

`order.rs:354-360` ajoutait `blueprint.decoration_placeholder` à la liste des « rien à retirer », en
citant `:1005`. La ligne citée dit bien `block.getBlock() == ModBlocks.blockDecorationPlaceholder`, mais
elle est dans **`isBlockFree`** (`:1000-1006`), un autre prédicat lu à un autre moment.
`skipRemoval` (`:658-672`) n'a que **quatre** termes côté blueprint : `isAir()` et les **trois** blocs de
substitution de Structurize (`blockSolidSubstitution`, `blockSubstitution`, `blockFluidSubstitution`,
`:662-665`). Terme inventé retiré.

Test : `the_decoration_placeholder_is_not_a_skip_removal_term` (le placeholder est retiré, les trois
substitutions sont sautées).

### 2.3 `CLEAR_NON_SOLIDS` répondait `Remove` là où Java passe `BLOCK_PLACEMENT`

`AbstractEntityAIStructure.java:420` passe `StructurePlacer.Operation.BLOCK_PLACEMENT` pour l'étage
`CLEAR_NON_SOLIDS` — et le module **se contredisait** : la doc de `Operation::Place` citait `:420`
(`order.rs:288`) alors que le code répondait `Operation::Remove`. Le Java tranche : c'est un placement,
et ce qui est placé est l'état du blueprint, ici de l'air. `StructurePlacer` le traite dans sa branche
par défaut (`:196-197`, `handleBlockPlacement`), donc **sans** le `BREAK_BLOCK` des deux étages
`BLOCK_REMOVAL` (`:170-179`) : pas de drop. Corrigé en `Operation::Place`, doc alignée, et c'est
maintenant dit explicitement que « placer de l'air » est ce que fait Java.

Tests corrigés contre le Java : `clear_non_solids_only_empties_the_positions_the_blueprint_leaves_air`,
`each_stage_names_its_operation`.

### 2.4 Vérifié sans changement

| Règle | Java | Mesure |
| --- | --- | --- |
| les dix étages du `switch` et leur opération | `:379-459` | ✓ (`:395`, `:400`, `:408`, `:416`, `:420`, `:428`, `:439`, `:446`, `:451`, `:457`) |
| sens de parcours | `increment` `:396`/`:401`/`:410`/`:428`/`:439`, `decrement` `:421`/`:447`/`:452`/`:457`, couche pour `:416` | ✓ quatre étages à rebours exactement : `CLEAR`, `CLEAR_NON_SOLIDS`, `REMOVE_WATER`, `REMOVE` |
| `skipBuilding = !canBlockFloatInAir \|\| isDecoItem \|\| DONT_TOUCH` | `:620-626` | ✓ |
| `skipDecorate = (!isDecoItem && isAnySolid) \|\| DONT_TOUCH` | `:606-610` | ✓ (y compris le fait qu'une déco non solide **est** posée) |
| `skipClearing` | `:636-648` | ✓ (substitution fluide ; puis bedrock / undestroyable / air / fluide côté monde) |
| `skipRemoval` côté monde | `:670-671` | ✓ (`air`, `undestroyable`+bedrock, `Blocks.WATER`) |
| `CLEAR_NON_SOLIDS = !air \|\| monde vide \|\| DONT_TOUCH` | `:421-424` | ✓ |
| `REMOVE_WATER` : pas de fluide dans le blueprint | `:447` | ✓ (et **pas** de `DONT_TOUCH` : Java n'en met pas) |
| `isDecoItem` | `:324-327` | ✓ |
| `DONT_TOUCH_PREDICATE` | `:121-130` | ✓ (les trois termes, dont le hut au centre) |
| les trois tableaux d'étages + `setTotalStages` | `:767-770` (2 → 2), `:775-778` (6 → **5**), `:782-786` (8 → **6**) | ✓ dans `crate::ai::Stages` ; les deux nombres qui divergent sont copiés tels quels |
| `isWater`, `canBlockFloatInAir`, `isWeakSolidBlock`, `isAnySolid` | `BlockUtils.java:325-328`, `:780-787`, `:808-822`, `:858-861` | ✓ (fichier de **Structurize**, pas de MineColonies — le module ne le précise pas) |

---

## 3. `materials.rs` — la consommation et la demande

### 3.1 `resolve` ne citait qu'un des **deux** sites de la règle « stack vide », et sa passe `force` en supprimait un troisième

Java a deux endroits où un stack vide sort de la carte, et ils ne donnent pas le même résultat :

```java
883:              .removeIf(entry -> ItemStackUtils.isEmpty(entry.getKey().getItemStack()) || ...)  // force == false
893:            if (ItemStackUtils.isEmpty(stack))   return FAIL;                                     // force == true
```

Le port n'implémentait que `:893`. Avec `force == false`, Java jette l'entrée à `:883` et répond
`SUCCESS` ; le port répondait `FAIL(EmptyStack)`. Le test `an_empty_stack_fails_without_a_request`
assertait d'ailleurs le cas non-force — donc une attente que le Java contredit.

Correction : `retain(|need| need.carried == 0 && !need.empty)` dans la branche non-force, doc de
`Because::EmptyStack` qui dit que le refus n'est atteignable qu'en `force`. Test **corrigé contre le
Java** (`force = true` → `FAIL`, `force = false` → `SUCCESS`).

**Et cette correction a fait apparaître un second écart, dans la passe `force` elle-même** (le
compilateur de l'orchestrateur l'a signalé : le nouveau test rendait `Success` au lieu de `Failed`). La
boucle `force` de Java est :

```java
864:            for (final Map.Entry<ItemStorage, Integer> local : localMap.entrySet())   // ce que le worker PORTE
866:                int req = requestedMap.getOrDefault(local.getKey(), 0);
867:                if (req != 0)                                                         // ← la garde
869:                    if (local.getValue() >= req)  requestedMap.remove(local.getKey());
875:                    else                          requestedMap.put(local.getKey(), req - local.getValue());
```

Le `if (req != 0)` est décisif : une entrée qui ne **veut rien** (montant 0, et `ItemStack.EMPTY` a un
`getCount()` de 0, donc `req == 0`) n'est jamais touchée par cette passe. Elle survit donc jusqu'à
`:890`, où `:893` répond `FAIL`. Le port, lui, mettait `count = 0` puis appliquait
`retain(|need| need.count > 0)` — l'entrée vide était jetée et la réponse était `SUCCESS`.

**Verdict : c'est le code du port qui était faux.** `resolve(&[vide], true)` doit refuser. Corrigé : la
passe `force` reconstruit son vecteur (une entrée à `count == 0` est conservée telle quelle, une entrée
couverte disparaît, une entrée partiellement couverte garde le reste) au lieu de filtrer sur
`count > 0`. Le test `an_empty_stack_fails_without_a_request` n'a **pas** été touché : sa première
assertion (`force = true` → `FAIL`) était juste, et c'est elle qui a trouvé le bug.

Ligne qui tranche : `AbstractEntityAIStructure.java:867`, lue avec `:893`.

### 3.2 Les cinq variantes de `RequestStage` citaient de mauvaises lignes

L'énumération Java est en `:55-62` ; le module citait `:47-62` puis `:49`, `:51`, `:53`, `:58`, `:60`
pour les variantes. Les lignes 49-53 sont la déclaration de la classe. Vraies lignes : `SOLID_FRAME`
`:57`, `SOLID` `:58`, `WEAK_SOLID` `:59`, `DECO` `:60`, `ENTITIES` `:61`. Corrigé (et la plage de
l'énumération est passée à `:55-62`).

### 3.3 `SUCCESS` ne citait que son `return`, pas le site qui le consomme

Le tableau du module disait « `SUCCESS` → place the block (`:922`) ». `:922` est le `return` de la
méthode ; le test qui s'en sert pour autoriser la pose est `BuildingStructureHandler.hasRequiredItems`
(`:269`, `... == ItemStackCheckResult.SUCCESS`), appelé par `StructurePlacer` juste avant de poser
(`StructurePlacer.java:362`). Les deux sites sont maintenant cités.

Ajouté au même endroit : les **deux** appels de `resolve` ont des arguments différents —
`structureStep` (`:509`) lit `RECALC` et envoie tout le reste à `NEEDS_ITEM`, tandis que
`hasRequiredItems` (`BuildingStructureHandler.java:253-270`) lit `SUCCESS`, après avoir filtré le
`flint_and_steel` (`:258-264`). Citer un seul des deux faisait croire à une seule sémantique.

### 3.4 `reduced` citait le décrément, pas la disparition

Le module disait « Java's `BuildingBuilderResource` is removed when its amount reaches zero » **sans
citer la ligne**. Elle est dans `BuildingResourcesModule.java:290-293` (appelée par
`AbstractBuildingStructureBuilder.java:342-345`) : `if (preAmount - amount <= 0) neededResources.remove`.
Ajoutée.

Et la règle qui manquait vraiment, écrite dans la doc et dans `MANQUANT.md` §12 : **Java ne consomme
pas** quand le monde porte déjà le même bloc (`sameBlockInWorld`, `StructurePlacer.java:249-254` ; la
dépense est conditionnée à `!sameBlockInWorld` en `:394-397`, et la demande en `:352`). Un état
différent (orientation, tile-entity) est posé **gratuitement**.

### 3.5 `total_amount` omettait le demi-tour

`getTotalAmount` (`:511-537`) ne se contente pas de lire la ressource : si la hutte ne la connaît pas,
il rappelle `requestMaterials()` puis relit (`:523-527`). Le port prenait `known` pour définitif.
Documenté (le paramètre est la valeur **après** ce demi-tour, donc l'effet de bord reste à l'appelant).

### 3.6 Vérifié sans changement

Fusion par identité avec **somme** des montants (`:829-836`) ; `RECALC` dès qu'un stack n'est ni dans
l'inventaire ni dans le seau (`:838-845`) ; branche `force` qui soustrait le porté, **garde `req != 0`
comprise** (`:862-879`, voir §3.1) ; branche non-force qui jette dès **un** item porté, montant ignoré
(`:880-886`) ; création de requête
(`:901-907`) contre déplacement dans la sync-list (`:908-919`), **les deux répondant `FAIL`** ; clé
`descriptionId + "-" + hashCode` (`:348-350`) ; `isBlockFree` (`:1000-1006`) ; `registerBlockAsNeeded`
(`:346-353`) ; `Math.min(STACKSIZE, …)` (`:534`), `STACKSIZE = 64` (`Constants.java:23`) ;
`amount_of_resources` (`:216-220`) ; `first_stage` : niveau > 1 ou pas de tags (`:265-278`) ; `advance`
(`:329-340`, l'`ENTITIES` qui repart à `SOLID_FRAME`) ; les trois raisons de ne rien demander (`:205`).

---

## 4. `crafter.rs` — l'atelier

### 4.1 Trois citations venaient du bloc « pêcheur » de `AIWorkerState`

`crafter.rs:68-71` donnait `CRAFT (:73)`, `QUERY_ITEMS (:69)`, `GET_RECIPE (:77)`. Ces lignes sont au
milieu de la section `###FISHERMAN###`. Vraies lignes : `GET_RECIPE :518`, `QUERY_ITEMS :523`,
`CRAFT :528`. Corrigé, avec le nom du fichier Java en clair.

### 4.2 `resetValues` était cité dix-huit lignes à côté

`completion_experience` disait « Java resets the three job counters **first** (`:648-654`) ». La plage
`:648-654` est `hitBlockWithToolInHand`. `resetValues()` est en `:668-676`, et les trois remises à zéro
qui rendent trois des cinq conditions de `:641` toujours vraies sont en `:670-672`. La conclusion du
module était juste, la preuve était fausse. Corrigé.

### 4.3 Le drapeau `dumped` n'était jamais remis à zéro

`resetValues()` finit par `dumped = false` (`:675`) et il est appelé par **les trois** fins de recette :
`:587` (recette ratée), `:626` (outil cassé), `:639` (`finalizeCraftingTask`). Le port mettait
`dumped = true` (dans `recipe_action`) et ne le remettait jamais à `false` : après la première recette,
`!dumped` restait faux pour toujours, et `:305`/`:348` ne pouvaient plus jamais déclencher un vidage.

Correction dans `craft_action` sur les trois bras, avec les trois citations. Test :
`finalizing_a_recipe_lets_the_next_one_ask_for_a_dump_again` (machine réelle, `CRAFT` → `InventoryFull`,
`dumped` retombe).

### 4.4 Trois plages resserrées

`Execution::ToolBroke` `:621-631` → `:620-628` (le `else if` du bloc) ; `Execution::Again` `:634-637` →
`:629-633` (le `else` : `setProgress(0)` en `:631`, `return GET_RECIPE` en `:632`) ;
`inventoryNeedsDump` `:406-417` → `:409-416` (la méthode, pas sa javadoc). `:724-727` pour
`getActionsDoneUntilDumping` est correct (la déclaration est en `:723`, le `return 1` en `:726`).

### 4.5 Vérifié sans changement

Les **six** cibles et leurs cadences (`:164-169`) : `IDLE` 20 (= `TICKS_SECOND`, `Constants.java:21`),
`START_WORKING` / `QUERY_ITEMS` / `GET_RECIPE` 5 (= `STANDARD_DELAY`, `AbstractEntityAIBasic.java:100`),
`CRAFT` 10 (= `HIT_DELAY`, `:73`). `decide` (`:273-290`) ; `getNextCraftingState` et ses quatre sorties
(`:300-316`) ; `getRecipe` (`:328-421`), y compris l'arithmétique `minCount - done - progress` qui peut
être négative (`:375`) et l'exception outil/contenant qui n'est comptée qu'une fois (`:381-396`) ;
`checkForItems` (`:448-503`), y compris `Math.max(getMaxCraftingCount(), 1)` (`:486`) et le
`+ getExtendedCount` (`:472`) ; `craft` (`:513-571`) ; `executeCraftingAction` (`:581-633`), comparaison
**après** incrément (`:603`, `:609`) ; `finalizeCraftingTask` → `INVENTORY_FULL` (`:645`) ;
`hasTooManyExternalItemsInInv` = « plus de **3** stacks étrangers » (`WorkerUtil.java:360-374`) ;
`isAfterDumpPickupAllowed = currentRequest == null` (`:741-744`).

---

## 5. `delivery.rs` — le livreur

### 5.1 `EnoughParallel` testait la taille de la liste au lieu du rang

`order`-like : `prepare` utilisait `facts.tasks.len() > 1`. Java teste
`parallelDeliveryCount > 1` (`:543`), et `parallelDeliveryCount` est **le rang de la requête qui a arrêté
la boucle** (`:487-490`), pas la taille de `taskList`. Divergence mesurable : liste de deux requêtes dont
la **première** est celle qui manque → `parallelDeliveryCount == 1`, Java ne passe pas `:543` et tombe
sur `:549-551` (`finishRequest(false)` puis `START_WORKING`) ; le port envoyait `DELIVERY`.

Correction : `prepare` garde l'index rendu par `next_pickup` (`found > 0`). Test ajouté dans
`preparing_a_delivery_tests_the_task_then_the_source_then_the_space`.

### 5.2 `next_pickup` additionnait des montants d'**items différents**

La boucle Java (`:488-511`) ne compte, pour chaque requête, que les stacks déjà mis de côté **dont
l'item correspond** :

```java
491:            int totalCount = ... count of THIS task's stack ...
493:            int hasCount = 0;
494:            for (final ItemStack stack : alreadyInInv)
496:                if (compareItemStacksIgnoreStackSize(stack, task.getRequest().getStack()))
498:                    hasCount += stack.getCount();
502:            if (totalCount < hasCount + task.getRequest().getStack().getCount())
```

`getTaskListWithSameDestination` (`JobDeliveryman.java:484-501`) filtre sur **même source et même
destination** (`haveTasksSameSourceAndDest`), pas sur le même item : deux requêtes d'items différents
pour la même hutte sont normales. Le port n'avait aucune identité d'item dans `Carry` et additionnait
tous les `wanted` précédents → deux requêtes différentes se « couvraient » mutuellement.

Correction : `Carry::key: NeedKey` (l'identité que `materials` utilise déjà) + `Carry::item(..)`, et
`next_pickup` ne somme que les entrées de même clé. `Carry` perd `Copy` (une `NeedKey` porte une
`String`) ; aucun module hors de `ai_build` ne construit de `Carry` (mesuré : seul `ai_work_11` consomme
`delivery`, et il n'utilise que `DeliveryFacts`, `DeliveryState` et `Task`).

Test : `two_requests_to_the_same_hut_do_not_cover_each_other_when_the_items_differ` (5 planches portées
pour une requête de 4 ne sont **pas** couvertes par une requête de pierre déjà satisfaite).

### 5.3 Vérifié sans changement

Les six cibles et cadences (`:117-122`) : `IDLE` 1, `START_WORKING` `DECISION_DELAY` = `TICKS_SECOND*5`
= 100 (`:64-67`), `PREPARE_DELIVERY`/`DELIVERY` 5 (= `STANDARD_DELAY`), `PICKUP` 5 (`:72`), `DUMPING` 20.
`pickup` (`:150-206`) et ses six sorties ; `dump` (`:298-313`) ; `deliver` (`:334-465`), y compris le
fait que `success = false` n'arrive **que** si `ItemStack.matches(insertionResultStack, stack)`
(`:413-417`) — les autres refus de transfert laissent `success` vrai ; `decide` (`:595-630`) ; la limite
de sac `2^(niveau−1) + 1` supprimée au niveau max (`:269-276`) ; `getMaxParallelDeliveries`
`1 + compétence/5` et `1` sans citoyen affecté (`JobDeliveryman.java:511-518`) ;
`PRIORITY_FORCING_DUMP = 10` (`:80-82`).

Asymétrie de `checkIfExecute` (`:638-661`), portée correctement : sans entrepôt, Java remet
`setWorking(false)` **et** lève une interaction `BLOCKING` (`:653-659`) ; avec un entrepôt sans
tile-entity, il rentre par `:644-647` **sans** ni l'un ni l'autre. Les deux refus du port le disent.

---

## 6. `mod.rs` — la carte

Une ligne du tableau des quatre occupations était fausse : `START_WORKING` → `START_BUILDING`. La chaîne
réelle passe par `LOAD_STRUCTURE` :

- `EntityAIStructureBuilder.startWorkingAtOwnBuilding` (`:144-161`) marche puis rend `LOAD_STRUCTURE` ;
- `AbstractEntityAIStructureWithWorkOrder.loadRequirements` (`:113-171`) charge, demande les matériaux,
  et une fois `workOrder.isRequested()` rend `afterStructureLoading()` ;
- `afterStructureLoading` rend `START_BUILDING` (`:306-309`), que `startBuilding` (`:292-299`) envoie sur
  `BUILDING_STEP`.

Corrigé avec les trois citations. Ajout de l'export `goes_through_the_iterator`.

Vérifié sans changement : les **neuf** cibles d'`AbstractEntityAIStructure.java:170-199` et les
**quatorze** de `AbstractEntityAIBasic.java:204-259` (les deux comptes du texte), la file
`NEEDS_ITEM` à 40 ticks (`:238`) et `waitForRequests` (`:534-643`), `afterDump` (`:1213-1222`).

---

## 7. Prémisse du brief à corriger

Le brief demande de chercher « les tables de durée par niveau (`getLevelDelay`, `getPlaceSpeed`) ».
Mesuré :

- **`getPlaceSpeed` n'existe pas** ; la méthode est `getPlaceSpeedLevel()` (déclarée abstraite en
  `AbstractEntityAIStructure.java:679`, implémentée par le builder en `EntityAIStructureBuilder.java:
  80-83`, et elle rend la compétence **primaire**). C'est bien elle qui entre dans `:532`.
- **`getLevelDelay()` existe, mais pas dans cette branche du mod** : c'est
  `EntityAIWorkFarmer.getLevelDelay` (`:690-693`), `max(1, 40 - (niveau/2.0) * 1)`. Elle règle le
  travail d'un champ de fermier, elle n'a **rien** à voir avec le chantier ni avec l'atelier, et elle ne
  doit donc pas venir dans `ai_build`.
- Les paquets que le brief cite (`core/entity/ai/builder/`, `core/entity/ai/citizen/builder/`) n'existent
  pas dans cette arborescence : tout est sous `core/entity/ai/workers/{builder,crafting,service}/`
  (déjà dit dans l'en-tête du module, re-vérifié par `find`).

Les deux vraies « tables » de ce module sont donc : `getPlaceSpeedLevel` → `:532` (posée en §1) et
`getRequiredProgressForMakingRawMaterial` (`:734-738`, posée en §1 et §4).

---

## 8. Tests

Ajoutés (6) :

| Fichier | Test | Ce qu'il fixe |
| --- | --- | --- |
| `work_time.rs` | `an_empty_hand_answers_the_blocks_destroy_speed` | `:317-320`, et que le buff du builder s'y applique aussi |
| `work_time.rs` | `the_placing_delay_halves_the_level_before_it_divides` | `:532`, les deux parités de `n/2` |
| `order.rs` | `a_block_the_world_already_holds_is_left_alone` | `AbstractBlueprintIterator.java:109` sur six étages, et les trois qui n'en dépendent pas |
| `order.rs` | `a_position_carrying_an_entity_is_never_skipped_by_the_match_rule` | le troisième terme de `:109` |
| `order.rs` | `the_decoration_placeholder_is_not_a_skip_removal_term` | `:662-665` contre `:1005` |
| `crafter.rs` | `finalizing_a_recipe_lets_the_next_one_ask_for_a_dump_again` | `:639` → `:675` |
| `delivery.rs` | `two_requests_to_the_same_hut_do_not_cover_each_other_when_the_items_differ` | `:494-500` |

Corrigés contre le Java (4, avec la ligne qui tranche) :

| Fichier | Test | Ancienne attente → nouvelle |
| --- | --- | --- |
| `work_time.rs` | `pvp_mode_is_a_flat_250_ticks_whatever_the_block` | `250` avec builder → `125` (`EntityAIStructureBuilder.java:281`) |
| `order.rs` | `clear_non_solids_only_empties_the_positions_the_blueprint_leaves_air` | `Remove` → `Place` (`:420`) |
| `order.rs` | `each_stage_names_its_operation` | idem |
| `materials.rs` | `an_empty_stack_fails_without_a_request` | non-force `FAIL` → `force` `FAIL` / non-force `SUCCESS` (`:883`) |

Étendus : `preparing_a_delivery_tests_the_task_then_the_source_then_the_space` (cas « la première
requête est la manquante »), `the_next_pickup_is_the_first_uncovered_request`,
`the_parallel_limit_stops_the_collection` (réécrits avec `Carry::item`). Aucun test supprimé ni
désactivé.

`an_empty_stack_fails_without_a_request` mérite une note : sa première assertion (`force = true` →
`FAIL`) est celle qui a fait tomber le bug de la passe `force` décrit en §3.1. Elle était juste, c'est
`resolve` qui ne l'était pas — le test n'a donc pas été réécrit pour passer, le code a été corrigé.

---

## 8 bis. Journal des corrections après retour du compilateur

Le 18/11/2026, l'orchestrateur a compilé et rendu un seul échec : `ai_build/materials.rs`, le test
`an_empty_stack_fails_without_a_request` attendait `Failed(EmptyStack)` et `resolve` rendait `Success`.
Tranché contre le Java : `AbstractEntityAIStructure.java:867` (`if (req != 0)`) laisse intacte une
entrée de montant nul dans la passe `force`, `:893` la refuse ensuite. Le code a été corrigé (§3.1) ;
le test est inchangé. Aucun autre test n'est modifié par ce correctif — vérifié à la main sur les six
autres appels de `resolve` des tests du fichier (couvert exact, partiel, fusion, seau, non-force,
`RequestCreated`).

---

## 9. Ce que je n'ai pas pu vérifier

1. **Rien n'a été compilé.** Les changements de type sont : deux champs de plus dans `StepFacts`, un
   champ de plus dans `MiningTime`, une variante de plus dans `order::Skip`, `Carry` qui perd `Copy` et
   gagne `key`. Mesuré avant de toucher : `order::*` et `materials::resolve` ne sont consommés par aucun
   module hors `ai_build` ; `MiningTime` et `DeliveryFacts` ne sont construits hors du module qu'en
   `…::default()` ; seul `ai_work_11` consomme `delivery::{prepare, deliver, pickup, dump}` et il matche
   sur les variantes existantes, que je n'ai pas touchées. C'est une mesure de `grep`, pas une
   compilation.
2. **Le temps de tick de `crate::ai::Machine`.** Le nouveau test de `crafter` enchaîne quatre `tick` de
   suite, comme le test existant `the_machine_walks_idle_to_craft` ; je n'ai pas vérifié que le
   décompte de cadence autorise deux ticks consécutifs dans tous les cas — je me suis aligné sur ce qui
   passe déjà.
3. **`doesWorldStateMatchBlueprintState` par famille de blocs.** La méthode est déléguée au handler de
   placement (`PlacementHandlers.java:275`, `:321`, `:396`, `:441`, plus les portes et la substitution
   par tag). Le port prend la réponse entière comme un fait ; je n'ai pas lu les quatre implémentations
   pour dire si un état « presque pareil » (orientation, moitié de porte) compte comme identique.
4. **Un éventuel override de `handleBlockPlacement` côté MineColonies** : je n'en ai pas trouvé, mais je
   n'ai pas cherché exhaustivement dans les sous-classes.
5. **L'ordre de `requestedMap`.** C'est une `HashMap` (`:821`) : le « premier stack » qui décide en
   `:890-921` n'est pas déterministe en Java. Le port rend le premier de son `Vec` (ordre d'entrée). Ce
   n'est pas un écart de règle, mais aucune correspondance exacte n'est possible.
6. **Le corpus de blueprints.** « Ce qui se passe quand le bloc est déjà là » est porté comme règle, pas
   mesuré sur les 9 515 blueprints du parseur privé : je ne sais pas quelle proportion de positions est
   concernée en pratique, ni si `world_matches_blueprint` y serait souvent vrai.
7. **Les deux autres copies de ces formules dans le dépôt.** `src/jobs/kinds/mod.rs:863`
   (`block_mining_ticks`) refait la formule de minage avec `has_tool` et `pvp_mode` mais **sans** le
   `SPEED_BUFF_0` du builder (`EntityAIStructureBuilder.java:281`) ; `src/ai/builder.rs` porte les
   étapes du chantier. Ces deux fichiers ne sont pas dans mon périmètre et je n'y ai pas touché — mais
   les deux formules de durée vivent maintenant à deux endroits.

Commande que j'aurais lancée (et que l'orchestrateur peut lancer) :

```sh
ssh deb '/home/zaccou/bin/port-check port-minecolonies'
```

soit, sans le wrapper :

```sh
ssh deb 'cd ~/opencode-server/workspace/port-minecolonies && PATH=$HOME/.cargo/bin:$PATH cargo test -j 2 ai_build'
```
