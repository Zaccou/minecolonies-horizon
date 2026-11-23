# `src/ai_work_04` — relecture de fidélité contre le Java

Ce rapport rend compte d'une **relecture**, pas d'un portage : aucun métier n'a été ajouté. Chaque règle
du module a été re-dérivée depuis le Java **avant** d'être relue dans le Rust, puis comparée ; sept
divergences réelles en sont sorties, toutes corrigées dans `src/ai_work_04` seul, plus une série de
citations fausses. Rien n'a été compilé (interdiction de la consigne) : **le travail est prêt à
compiler**, voir §7.

## 0. Ce qui casse ailleurs — à lire en premier

Trois changements touchent des types que d'autres modules utilisent :

| Type | Nature du changement | Effet hors `ai_work_04` |
| --- | --- | --- |
| `smelter::Fill::Filled` | **un champ ajouté** (`entity: bool`), pas de variante | `src/ai_work_11/cook.rs:790` matche `Fill::Filled { .. }` : compile sans retouche. Vérifié par `grep` : aucun autre module ne **construit** ce variant. |
| `smelter::Demand`, `BreakOres`, `Retrieve`, `states::Refusal`, `states::SiftState/SmeltState` | **aucun variant ajouté**, aucun retiré | les `match` exhaustifs de `ai_work_11` restent valides. |
| `facts::SmelterFacts::ore_list_allows_any` | **renommé** en `ore_list_empty` (le sens s'inverse) | `grep -rn ore_list_allows_any src/` : zéro occurrence hors `ai_work_04`. `ai_work_11` ne mentionne que `ore_outside_list` (inchangé). |

## 1. Méthode

Pour chaque règle, dans cet ordre :

1. ouverture du `fichier.java:ligne` cité par le Rust, **read** sur le fichier Java, jamais une recopie du
   commentaire ;
2. re-dérivation de la règle depuis le Java seul (borne, ordre des tests, constante, cas vide, ce que la
   méthode rend sur chaque branche) ;
3. comparaison avec le Rust ; correction **seulement** là où une ligne Java contredit le code ;
4. quand un test portait l'attente fausse, c'est le **test** qui a été corrigé, en citant la ligne.

Les sources : `core/entity/ai/workers/crafting/EntityAIWorkSawmill.java` (45 l.),
`…/EntityAIWorkSifter.java` (223 l.), `…/EntityAIWorkSmelter.java` (239 l.),
`…/crafting/AbstractEntityAICrafting.java` (785 l.), `core/entity/ai/workers/AbstractEntityAIUsesFurnace.java`
(507 l.), `AbstractEntityAIBasic.java`, `core/colony/buildings/workerbuildings/BuildingSifter.java`,
`BuildingSmeltery.java`, `core/colony/buildings/modules/FurnaceUserModule.java`,
`api/util/ItemStackUtils.java`, `api/util/constant/Constants.java`,
`api/entity/ai/statemachine/states/AIWorkerState.java`. Ces chemins ont été **trouvés** (`ls`, `grep`), pas
devinés ; `AbstractEntityAIUsesFurnace` est bien sous `workers/` et non sous `workers/crafting/`.

## 2. Les sept divergences, avec avant / après

### D1 — `requestSmeltable` : la branche de la liste d'ores était **inversée** (le plus grave)

Java, `EntityAIWorkSmelter.java:207-235` :

```java
final List<ItemStorage> allowedItems = building.getModuleMatching(ItemListModule.class,
        m -> m.getId().equals(ORE_LIST)).getList();
if (allowedItems.isEmpty())                       // :208  liste VIDE
    worker.getCitizenData().createRequestAsync(getSmeltAbleClass());   // :210  SmeltableOre
else { … requests = smeltableOres − allowedItems …  // :214-217
       if (requests.isEmpty()) → FURNACE_USER_NO_ORE                  // :219-226
       else                    → StackList(requests, …) }             // :230-235
```

Le champ s'appelait `ore_list_allows_any`, documenté « `!allowedItems.isEmpty()` », et la fonction
rendait `SmeltableOre` quand il était **vrai** — donc dans exactement le cas où Java construit une
`StackList`. Conséquence concrète : une hutte avec un filtre d'ores non vide demandait une
`SmeltableOre` générique au lieu des ores hors filtre, et une hutte **sans** filtre partait dans la
branche `requests` puis pouvait déclencher `FURNACE_USER_NO_ORE` alors que Java demande simplement.

Avant (`facts.rs` et `smelter.rs`, avant édition) :

```rust
/// `!allowedItems.isEmpty()` (`EntityAIWorkSmelter.java:208-219`) …
pub ore_list_allows_any: bool,
…
if facts.ore_list_allows_any { return Some(Demand::SmeltableOre); } // :208-211
```

Après (`facts.rs:359-364`, `smelter.rs:396-411`) :

```rust
/// `allowedItems.isEmpty()` (`EntityAIWorkSmelter.java:207-208`) …
pub ore_list_empty: bool,
…
if facts.ore_list_empty { return Some(Demand::SmeltableOre); } // :208-211, `allowedItems.isEmpty()`
```

Le test `the_smeltable_request_has_three_shapes` a été corrigé et complété d'un cas qui n'existait pas :
liste vide **et** `ore_outside_list > 0` → `SmeltableOre` quand même, parce que `:208` rend avant
`:214-235`.

### D2 — `fillUpFurnace` : la porte `:476` (entité de bloc) n'existait pas

Java `AbstractEntityAIUsesFurnace.java:475-498` :

```java
final BlockEntity entity = world.getBlockEntity(walkTo);
if (entity instanceof FurnaceBlockEntity)     // :476  PORTE
{ … les deux transferts :480-495 … }
walkTo = null;                                 // :497  hors du if
return START_WORKING;                          // :498
```

Le Rust calculait les deux transferts sans jamais regarder `furnace.entity` : sur une position dont
l'entité de bloc n'existe pas (chunk déchargé, bloc cassé entre deux ticks), il **affirmait** un
transfert qui n'a pas eu lieu, puis nommait `NothingToFill` — un message que Java ne poste pas.

Correctif : `Fill::Filled` gagne `entity: bool` (`smelter.rs:551-561`), `fill_up_furnace` rend
`Filled { smeltable: false, fuel: false, entity: false }` avant les deux tests (`:596-603`), et
`fill_action` ne refuse `NothingToFill` que si `entity` (`:733-745`). `walk_to` est remis à `None` dans
les deux cas, comme `:497`. Nouveau test `a_furnace_block_without_its_block_entity_takes_nothing`.

### D3 — l'extraction des barres n'incrémentait `actionsDone` qu'**une** fois au lieu de deux

Java, deux incréments pour une seule barre sortie :

```java
// AbstractEntityAIUsesFurnace.java:410-411
extractFromFurnace((FurnaceBlockEntity) entity);   // → override du fondeur
incrementActionsDoneAndDecSaturation();

// EntityAIWorkSmelter.java:145, dans l'override
this.incrementActionsDoneAndDecSaturation();
```

Avant (`smelter.rs`, `Retrieve::Extracted`) : `scene.facts.actions_done += 1;`

Après (`smelter.rs:676-687`) : deux `+= 1`, chacun avec sa ligne (`EntityAIWorkSmelter.java:145` puis
`AbstractEntityAIUsesFurnace.java:411`). `getActionsDoneUntilDumping()` vaut 1 (`:376-380`), donc la
décision de vidage était la même — mais le compteur que Java laisse derrière lui est 2, et un hôte qui
attend le vidage doit voir le même nombre.

### D4 — les deux sorties « de secours » avaient une cadence **inventée de 1** au lieu des 20 de Java

`AbstractEntityAIBasic.java:226` enregistre `new AITarget(INVENTORY_FULL, this::dumpInventory, 20)` et
`:242` enregistre `new AITarget(GATHERING_REQUIRED_MATERIALS, this::getNeededItem, TICKS_SECOND)`. Le
module remplaçait ces deux cibles de la table de base par un `goto` de cadence `1`, valeur qu'aucune
ligne Java ne porte. Corrigé en `TICKS_SECOND` dans `sifter.rs:355-361` (`afterDump`) et
`smelter.rs:837-853` (`afterDump`, `getStateAfterPickUp`), avec les deux lignes citées
(`:226`/`:1213-1222` et `:242`/`:323-326`).

Effet de bord assumé : le transcript `tests.rs:183` attendait `getStateAfterPickUp` au bout d'**un**
tick machine ; avec une cadence de 20 ticks de jeu et `ENTITY_AI_TICKRATE = 5`, il en faut **quatre**.
Le budget du test passe de 1 à 4, et la ligne Java est citée dans le commentaire.

### D5 — `Furnace::block_is_furnace` : la citation `:464` était fausse

`facts.rs` présentait `:340` et `:464` comme la **même** question
(`getBlockState(...).getBlock() instanceof FurnaceBlock`). Le Java ne dit pas ça :

- `:340` (scan de `checkIfAbleToSmelt`) : `!(… instanceof FurnaceBlock)` ;
- `:464` (remplissage) : `world.getBlockState(walkTo).getBlock() != Blocks.FURNACE`.

Un seul champ répond aux deux parce que les deux tests ne peuvent pas diverger sur un four que cette
hutte peut détenir : `FurnaceUserModule.onBlockPlacedInBuilding` n'enregistre que
`blockState.getBlock() instanceof FurnaceBlock` (`FurnaceUserModule.java:136-139`), et en vanilla aucun
bloc autre que `Blocks.FURNACE` n'est un `FurnaceBlock`. La doc du champ et l'en-tête du struct disent
maintenant les deux formulations, au lieu d'en inventer une (`facts.rs:226-243`).

### D6 — citations de refus fausses ou incomplètes

| Refus | Avant | Après | Preuve |
| --- | --- | --- | --- |
| `NothingToCraft` | `AbstractEntityAICrafting.java:273-276` (le `decide` du crafter, que le cribleur **surcharge**) | `:261-264` (`hasWorkToDo`, hérité et étendu par `EntityAIWorkSifter.java:97-100`) | `:93` renvoie `SIFT` sans condition |
| `InventoryFull` | `EntityAIWorkSifter.java:120-123` seul | les deux lignes : `:120-123` **et** `EntityAIWorkSmelter.java:162-165` | le refus sert aux deux métiers |
| `NothingToFill` | `:480-495` seul | `:347` **et** `:480-495` | le refus couvre aussi « aucun four ne veut rien » (`checkForAdditionalJobs`, `:347`, `:355-358`) |
| doc `NothingToCraft` | renvoyait aussi au `EntityAIWorkSmelter.java:83-86` | retiré : ce cas a son variant (`NoOreRecipe`) | `:83-86` → `IDLE` sur recette nulle |

### D7 — `SiftFacts::recipe` : qui fait la recherche `:128` n'était pas dit

`EntityAIWorkSifter.java:125-129` cherche la recette **à l'intérieur** de `sift`, quand le champ est nul ;
si la recherche échoue, `:157` rend `START_WORKING`. Le port ne peut pas appeler le module : la doc du
fait dit maintenant que l'hôte fait la recherche avant le tick et que `None` signifie « le module a
répondu null », et qu'un `Some` persiste entre les ticks comme le champ Java (`facts.rs:141-145`).

## 3. Le tableau

Verdicts : **fidèle** (règle, ordre, borne et cas vide conformes), **divergent-corrigé**, **partiel**
(une partie de la règle seulement), **absent** (volontairement non porté, avec la raison).

### Scieur — `sawmill.rs`

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 1 | `sawmill::delta` (`sawmill.rs:79`) : zéro cible, zéro constante, zéro état | `EntityAIWorkSawmill.java:28-44` (aucun `registerTargets`, aucun `static final int`) | fidèle |
| 2 | `sawmill::CRAFTING` (`:60`) | `:20-21` (icône + clé) | fidèle |
| 3 | `sawmill::expected_building` (`:92`) | `:33-37` → `BuildingSawmill.class` | fidèle |
| 4 | `sawmill::craft_visible_status` (`:101`) | `:39-44` (statut puis `super.craft()`) | fidèle |
| 5 | `sawmill::machine` (`:112`) → table de `ai_build::crafter` | `AbstractEntityAICrafting.java:160-170` | fidèle (renvoi, pas de seconde copie) |

### Cribleur — `sifter.rs`

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 6 | `max_daily_quantity` (`sifter.rs:85`) : `niveau² × 64`, `i32::MAX` dès le niveau 5 | `BuildingSifter.java:80-90` (`:22` = 64, `:32` = 5, `:84` `Integer.MAX_VALUE`, `:87` `Math.pow`) | fidèle |
| 7 | `sift_hits` (`:99`) : `50 − eff/2 + 1`, division entière | `EntityAIWorkSifter.java:188` + `AbstractEntityAIBasic.java:682-685` | fidèle |
| 8 | `sift_ticks` (`:112`) : coups × 10 | `:47` (`TICK_DELAY = 10`), `:73` | fidèle |
| 9 | `has_work_to_do` (`:174`) : `super ‖ quota non épuisé` | `:97-100` (`‖` sur `:99`) + `:261-264` | fidèle |
| 10 | `sift` quota (`:181`) : `>=` → `IDLE` | `:110-113` | fidèle |
| 11 | `sift` marche (`:184`) → `SIFT` | `:115-118` (`getState()`) | fidèle |
| 12 | `sift` place (`:187`) → `INVENTORY_FULL` | `:120-123` | fidèle |
| 13 | `sift` mesh/recette (`:190-201`) : mesh dans les poches → 1 action + `INVENTORY_FULL` ; sinon message + délai 100 | `:131-158` (l'ordre `:133` → `:135-140` → `:141-146` → `:147-157`) | fidèle |
| 14 | `sift` recette incomplète (`:203`) : oublie, reste | `:166-170` | fidèle |
| 15 | `sift` compteur (`:206-212`) : `progress+1`, tiré quand `progress ≥ seuil+1` | `:186-188` (`progress++` puis `progress > seuil`) | fidèle |
| 16 | `sift` sortie + vidage (`:215-221`) : quota +1 **avant** le tirage, `roll < 10`, `≥ max` | `:190-212` (l'ordre `:191` → `:192`) | fidèle |
| 17 | `Sift::MeshInInventory` → `actions_done += 1` (`:266`) | `:138` `incrementActionsDone()` | fidèle |
| 18 | `NoMesh`/`NoRecipe` : `progress = 0`, délai 100 sur le seul `NoMesh` | `:144` (`setDelay`), `:156` (`progress = 0`) | fidèle |
| 19 | table (`:315`) : 4 cibles + `afterDump`, `QUERY_ITEMS`/`GET_RECIPE`/`CRAFT` non enregistrées | `:72-74` + `AbstractEntityAICrafting.java:164-166` ; `:167-169` inatteignables car `decide` = `SIFT` (`:91-94`) | fidèle |
| 20 | cadence `afterDump` (`:355`) : 20 | `AbstractEntityAIBasic.java:226` + `:1213-1222` | **divergent-corrigé** (D4) |

### Fondeur — `smelter.rs` et `facts.rs`

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 21 | table (`smelter.rs:771`) : 7 cibles dans l'ordre + 2 sorties de base | `AbstractEntityAIUsesFurnace.java:76-82`, `EntityAIWorkSmelter.java:69` | fidèle |
| 22 | cadences `afterDump` / `getStateAfterPickUp` (`:837-853`) : 20 / 20 | `AbstractEntityAIBasic.java:226`, `:242`, `:323-326` | **divergent-corrigé** (D4) |
| 23 | `acceleration_ticks` (`:101`) : `(niveau/10) × 2` | `:285` | fidèle |
| 24 | `reached_max_to_keep` (`:107`) : `slots vides <= 3` | `:117-121` + `:66` | fidèle |
| 25 | `oven_to_retrieve_from` (`:119`) : `(!allumé ∧ barres>0) ∨ barres>10 ∨ (barres>0 ∧ entrée=0)`, premier four | `:129-149` (`:140-143`), premier `return pos` | fidèle |
| 26 | `oven_to_retrieve_fuel_from` (`:132`) : carburant présent ∧ non autorisé | `:156-173` (`:166`) | fidèle |
| 27 | `check_for_important_jobs` (`:155`) : place → `InventoryFull`, sinon recette d'ore → `BreakOres`, sinon `None` | `EntityAIWorkSmelter.java:155-177` (`:157-160`, `:162-165`, `:167-176`) | fidèle |
| 28 | `start_working` (`:221`) : 10 sorties dans l'ordre Java (marche, 2 plaintes, métier important, four à carburant, four à barres, 2 demandes, 2 cueillettes, remplissage) | `:182-261` (`:184`, `:193`, `:201`, `:210`, `:216`, `:223`, `:237`, `:242`, `:249`, `:254`, `:260`) | fidèle |
| 29 | `check_if_able_to_smelt` (`:335`) : les 3 conditions et la liste des positions retirées | `:320-348` (`:330-332`, `:340-343`) | fidèle |
| 30 | `is_smeltable` (`:365`) : vide ou pas (smeltable ∧ ore) → `false`, cassable → `false`, dans la liste → `false` | `EntityAIWorkSmelter.java:186-197` (`:188`, `:192-195`, `:196`) | fidèle |
| 31 | `request_smeltable` (`:396`) : 2 gardes puis liste vide → `SmeltableOre`, 0 ore hors liste → `ComplainNoOre`, sinon `StackList` | `:200-238` (`:202`, `:203-205`, `:208-211`, `:219-226`, `:229-235`) | **divergent-corrigé** (D1) |
| 32 | `smelt_request_count` (`:420`) : `64 × nb fours` | `:151`, `:232` | partiel : l'argument `BuildingSmeltery.MIN` (`:151`, `:234`) n'est pas un champ — doc explicite, c'est une valeur de réglage que l'appelant lit |
| 33 | `break_ores` (`:445`) : 4 sorties, toutes les échecs → `IDLE` | `:78-122` (`:85`, `:94`, `:103`, `:121`) | fidèle |
| 34 | `retrieve_product` (`:493`) : cible nulle → `START_WORKING`, pas arrivé → état, entité absente **ou** barres vides → oublie + `START_WORKING`, sinon extraction | `:388-413` (`:390-393`, `:395-398`, `:400-406`, `:408-412`) | fidèle |
| 35 | `retrieve_used_fuel` (`:518`) : idem sur le slot carburant, **sans** incrément d'action | `:421-445` (`:423-426`, `:428-431`, `:433-439`, `:441-444`) | fidèle |
| 36 | `fill_up_furnace` (`:577`) : 0 four, cible nulle, bloc, arrivée, entité, puis les deux transferts lus en séquence | `:452-499` (`:454-462`, `:464`, `:470-473`, `:476`, `:480-495`) | **divergent-corrigé** (D2) |
| 37 | `retrieve_product_action` (`:655`) : 2 incréments d'action | `EntityAIWorkSmelter.java:145` + `:411` | **divergent-corrigé** (D3) |
| 38 | `fill_action` (`:718`) : refus seulement si les deux tests ont tourné | `:480-495`, `:476` | **divergent-corrigé** (D2) |
| 39 | `break_action` (`:750`) : 3 échecs → `IDLE`, réussite → état tenu | `:83-121` (`:85`, `:94`, `:103`, `:121`) | fidèle |
| 40 | `start_action` (`:622`) : ordre des effets (main vidée après la marche et le test des fours, plaintes, `walk_to`, deux demandes, refus) | `:157-160` (main), `:193-247` | fidèle |
| 41 | `Furnace` (`facts.rs:240`) : `entity`, `block_is_furnace`, `lit`, 3 slots, `fuel_allowed` | `:134`, `:137-138`, `:140`, `:166`, `:340`, `:464`, `:476` | **divergent-corrigé** (D5, doc) |
| 42 | `smeltable_total` / `fuel_total` (`facts.rs:444`, `:450`) : bâtiment + inventaire | `:230-235`, lues aux `:237`, `:242`, `:249-258`, `:260` | fidèle |
| 43 | `furnaces_with_entity` (`:456`) : seuls les fours à entité de bloc | `:134`, `:162`, `:327` | fidèle |

### États et refus — `states.rs`

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 44 | `SiftState` (`states.rs:39`) : 4 états, `SIFT` sans équivalent de base (`:78-85`) | `AIWorkerState.java:15`, `:23`, `:31`, `:546` | fidèle |
| 45 | `SmeltState` (`:103`) : 8 états, 4 présents dans la table de base (`:153-164`) | `AIWorkerState.java:305`, `:310`, `:315`, `:325`, `:335` | fidèle |
| 46 | `NothingToCraft` (`:186`) | `:261-264` + `EntityAIWorkSifter.java:97-100` | **divergent-corrigé** (D6) |
| 47 | `InventoryFull` (`:192`) | `EntityAIWorkSifter.java:120-123` **et** `EntityAIWorkSmelter.java:162-165` | **divergent-corrigé** (D6) |
| 48 | `NothingToFill` (`:254`) | `:347` **et** `:480-495` | **divergent-corrigé** (D6) |
| 49 | 19 autres refus (`:181-256`) | chacun sa ligne, vérifiée une à une | fidèle |

### Cas vides demandés par la consigne

| Cas | Cribleur | Fondeur | Scieur |
| --- | --- | --- | --- |
| pas de recette | `Sift::NoRecipe` / `NoMesh` / `MeshInInventory` (trois cas distincts, `:131-158`) | `BreakOres::NoRecipe` → `IDLE` (`:85`), `checkForImportantJobs` → `None` | hérité de `ai_build::crafter` (`getRecipe`) |
| pas de place | `Sift::InventoryFull` (`:120-123`) | `ImportantJob::InventoryFull` (`:162-165`) | hérité |
| pas d'outil | **sans objet** : l'« outil » du cribleur est un *mesh* (`ModTags.meshes`, `:133`), jamais endommagé ; le fondeur n'a pas d'outil | idem | le seul « outil cassé » est `AbstractEntityAICrafting.java:604-628`, porté par `ai_build::crafter::Execution::ToolBroke` |
| pas de four | — | `Refusal::NoFurnace` dans `start_working` (`:201-208`) **et** dans `fillUpFurnace` (`:454-462`) | — |
| pas de carburant autorisé | — | `Refusal::NoFuelList` (`:193-199`) | — |

## 4. Ce que j'ai gardé, et pourquoi

- **Le refus de re-porter la table du scieur.** Vérifié : `EntityAIWorkSawmill.java` fait 45 lignes,
  zéro `AITarget`, zéro override de `decide`/`getActionsDoneUntilDumping`. Le renvoi à
  `ai_build::crafter` est la bonne réponse, pas une esquive.
- **`Sift::BrokenSkill`.** Java calculerait un seuil absurde sur un niveau négatif ;
  `getEffectiveSkillLevel` est un polynôme sur un entier qui n'est jamais négatif
  (`AbstractEntityAIBasic.java:682-685`). Nommer le fait cassé plutôt que rendre 1 ou 0 est un ajout du
  port, documenté comme tel. Il ne change aucune décision Java valide.
- **Les refus nommés.** Java n'a aucun type de refus ; chaque variant cite sa ligne et sa clé. Aucun
  variant retiré ni ajouté dans cette relecture.
- **Le modèle `walkTo` par la liste des fours** (`retrieve_*`, `fill_*`). Java interroge le bloc à
  `walkTo` sans consulter le module (`:400`, `:433`, `:464`). Le port lit la liste, parce que ses faits
  y vivent. Les deux ne peuvent pas diverger sur ce que Java peut atteindre : une position ne quitte la
  liste que si son bloc n'est plus un `FurnaceBlock` (`:340-343`), et un tel bloc n'a pas
  d'entité `FurnaceBlockEntity`. Le raisonnement est écrit dans le code
  (`smelter.rs:501-506`, `:585-589`) plutôt que laissé implicite.
- **Les deux sorties `afterDump` / `getStateAfterPickUp` gardées**, malgré la duplication avec
  `crate::ai::worker` : `MANQUANT.md` §1 explique que la table de base et la table du métier ne peuvent
  pas encore être assemblées en une seule `JobAi`. Les garder est ce qui empêche les états d'être des
  trappes, et elles portent maintenant la cadence de Java.

## 5. Le test qui a été corrigé, et la ligne qui le prouve

`tests.rs::the_smelter_walks_the_same_states_as_java` attendait `getStateAfterPickUp` au bout d'un tick
machine. Java enregistre cette cible à `TICKS_SECOND` (`AbstractEntityAIBasic.java:242`); à
`ENTITY_AI_TICKRATE = 5` (`AbstractEntityCitizen.java:64`), un `tickRate` de 20 demande **quatre** ticks
machine (`TickingTransition.java:118-121`). Le budget du test passe de 1 à 4 ; le code n'a pas été
touché pour faire passer le test, l'inverse a été fait.

Aucun autre test n'a été modifié : les `Fill::Filled { … }` des trois tests de remplissage reçoivent le
champ `entity: true`, et `the_smeltable_request_has_three_shapes` emploie le champ renommé — ce sont des
conséquences mécaniques des corrections D1/D2, pas des attentes réécrites.

## 6. Ce que je n'ai pas pu vérifier

1. **Aucune compilation, aucun test exécuté.** Interdiction explicite. Les corrections sont relues à la
   main ; la seule preuve possible viendra de `port-check ai_work_04` (§7).
2. **`Math.pow` en Java contre `powi` en Rust** pour `max_daily_quantity` : Java calcule
   `(int)(Math.pow(level, 2) * 64)`, le port `level * level * 64` avec saturation. Égaux pour tout
   `level` d'une hutte (0 à 5, `:82` coupe à 5) ; je n'ai pas vérifié le cas d'un niveau aberrant.
3. **Le contenu de `ModTags.meshes`** (quels items comptent comme un crible) : c'est un tag de données,
   pas une règle de l'IA. Le port reçoit le compte.
4. **`getSecondarySkillLevel()` du cribleur** : la ligne de l'appel est vérifiée (`:188`), pas le métier
   que `JobSifter` déclare comme secondaire — l'IA ne fait que passer le niveau.
5. **Le tick d'entité de bloc du four** (`serverTick`, `:299`) : hors module, voir `MANQUANT.md` §3.
   `acceleration_ticks` rend le nombre, l'effet reste à l'hôte.
6. **`ai_work_11` (le cuisinier)** partage `Fill`, `Retrieve`, `SmelterFacts` et `SmeltState` : j'ai
   vérifié par `grep` qu'aucun de ses `match` ne casse (il utilise `Fill::Filled { .. }`), mais je n'ai
   pas relu son portage à lui — ce n'est pas mon dossier.
7. **Les citations de la table de base, recoupées mais pas corrigées** : `src/ai/worker.rs:876` cite
   `AbstractEntityAIBasic.java:226` pour `dumpInventory` et `:911` cite `:242` pour `getNeededItem` —
   les deux sont exacts (`grep -n` sur le Java : `:226` et `:242`). C'est précisément pour cette raison
   que les deux sorties de secours de ce module portent maintenant la même cadence que ces deux cibles :
   deux fichiers du port décrivent les mêmes lignes. Rien à modifier hors de mon dossier.
8. **`Refusal::NotArrived`** cite `AbstractEntityAIBasic.java:800-806` (le corps de `walkToWorkPos`,
   méthode déclarée à `:799`). La ligne qui *décide* le refus est celle de l'appelant
   (`:395-398`, `:428-431`, `:470-473`) ; j'ai gardé la citation du prédicat, qui est la même pour les
   trois sites. Aucun changement de comportement en jeu.

## 7. État : prêt à compiler

- Fichiers touchés, tous dans `src/ai_work_04` : `facts.rs`, `smelter.rs`, `sifter.rs`, `states.rs`,
  `mod.rs`, `tests.rs`, plus ce rapport. **Rien hors du dossier.**
- Aucune API inventée, aucun import ajouté, aucune dépendance.
- `Fill::Filled { smeltable, fuel, entity }` : seule signature publique qui bouge ; `ai_work_11` la
  consomme en `{ .. }` et compile sans retouche.
- À lancer : `ssh deb '/home/zaccou/bin/port-check ai_work_04'`. Les tests du module passent de 69 à
  **70** (le nouveau `a_furnace_block_without_its_block_entity_takes_nothing`).
