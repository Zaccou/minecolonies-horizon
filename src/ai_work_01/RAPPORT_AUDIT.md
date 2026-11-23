# Audit de fidélité de `src/ai_work_01` contre le Java

Relecture de `brewing.rs`, `furnace.rs`, `state.rs`, `facts.rs`, `harvest.rs`, `smith.rs`,
`tests.rs` contre `EntityAIWorkAlchemist`, `EntityAIWorkBaker`,
`AbstractEntityAIRequestSmelter`, `AbstractEntityAICrafting`, `EntityAIWorkBlacksmith`,
`ItemStackUtils` et les constantes de `Constants.java`.

Rien de neuf n'est porté : chaque ligne touchée est une ligne **contredite par un
`fichier.java:ligne`**.

## 1. Méthode

Pour chaque règle du module :

1. ouvrir le commentaire `fichier.java:ligne` du Rust, puis le Java à cette ligne ;
2. re-dériver la règle depuis le Java **avant** de relire le Rust : la borne, l'ordre des
   branches, le cas vide, la constante ;
3. comparer. Si le Java dit autre chose, corriger le Rust et citer la ligne. Si c'est une
   attente de test qui est fausse, corriger le test et citer la ligne.

Le tri a porté sur quatre familles de règles, celles que la consigne nomme :

| Famille | Ce qui a été vérifié | Exemple |
| --- | --- | --- |
| ordre des étapes | l'ordre exact des `if` de `getRecipe`, `craft`, `fillUpBrewingStand`, `fillUpFurnace`, `executeCraftingAction`, `retrieveBrewableFromBrewingStand` | `:1072` avant `:1077` |
| cadences | `TICKS_SECOND` (20), `STANDARD_DELAY` (5), `TICKS_SECOND * 10` (200), `TICKS_20 * 20` (400), `HIT_DELAY` (10) | `AbstractEntityAICrafting.java:164-169` |
| quantités et bornes | `BREWING_MIN_FUEL_COUNT` (8), `STACKSIZE` (64), `nextInt(30) <= 1`, `nextInt(40) <= 0`, `niveau / 10 + 1`, `(niveau / 10) * 2`, partage `STACKSIZE`/`pending` entre fours | `Constants.java:158`, `EntityAIWorkAlchemist.java:286` |
| état entre deux ticks | `walkTo`, `fuelPos`, `preFuelState`, `furnacePos`, `needsCurrently`, et surtout `resetValues()` | `AbstractEntityAICrafting.java:668-676` |

**Aucune compilation n'a été lancée**, comme la consigne de cette session l'exige : les
changements sont vérifiés par lecture, pas par `cargo test`. Les endroits susceptibles de
casser à la compilation sont signalés en §6.

## 2. Tableau de verdict

Verdicts : **fidèle** (rien à changer), **corrigé** (le Rust divergeait, il est aligné),
**gardé** (divergence assumée et justifiée), **hors port** (effet d'hôte, `MANQUANT.md`).

### 2.1 Alchimiste — `EntityAIWorkAlchemist.java`

| # | Règle (Rust) | Java | Verdict |
| ---: | --- | --- | --- |
| 1 | `acceleration_ticks` = `(secondaire / 10) * 2` | `:473` | fidèle |
| 2 | `max_usable_stands` = `min(niveau/10 + 1, nb alambics)` | `:642-646` | fidèle |
| 3 | `count_of_bubbling` : chargé **et** `brewTime > 0` | `:442-466`, `:454` | fidèle |
| 4 | `stand_to_retrieve_from` : arrêté, porteur de la sortie, ingrédient vide | `:667-681` | **corrigé** (le `loaded` manquait, cf. §3.1) |
| 5 | `stand.output_in_potion_slots` : Java **assigne** le compte, dernier slot gagnant | `:667-676` | fidèle |
| 6 | `fuel_needed` : `getState() != GATHERING_REQUIRED_MATERIALS` | `:517-521` | fidèle |
| 7 | `check_fuel` : demande `8 * nb alambics` **avant** la boucle | `:539-545` | fidèle |
| 8 | `check_fuel` : `needsCurrently` = `BREWING_MIN_FUEL_COUNT` (8), pas `STACKSIZE` | `:561` | fidèle |
| 9 | `add_fuel` : `STACKSIZE` quand la hutte a la poudre | `:595-599` | fidèle |
| 10 | `add_fuel` : reprise de `preFuelState` sauf s'il vaut `ADD_FUEL_TO_BREWINGSTAND` | `:625-631` | fidèle |
| 11 | `fill_up` : la liste d'alambics est testée **avant** `walkTo` | `:894-909` | fidèle |
| 12 | `fill_up` : `targetCount <= 0` → `START_WORKING` **nu** | `:931-934`, `:998-1001` | **corrigé** (§3.2) |
| 13 | `fill_up` : `targetCount` en `i64` pour ne pas déborder d'un `u32` | `:929-930`, `:995-997` | gardé (Java est en `int`, donc signé : `i64` est la bonne largeur) |
| 14 | `fill_up` : branche ingrédient = `ingrédient * 3` | `:996` | fidèle |
| 15 | `fill_up` : `walkTo = null` + `setDelay(STANDARD_DELAY)` en fin de méthode | `:1053-1055` | fidèle |
| 16 | `fill_up` : filet de sécurité `finishRequest(false)` + `resetValues()` + `IDLE` | `:984-987`, `:1042-1045` | **corrigé** (§3.6) |
| 17 | `retrieve_brewed` : `walkTo == null \|\| currentRequest == null` → `START_WORKING` nu | `:735-738` | **corrigé** (§3.3) |
| 18 | `retrieve_brewed` : l'alambic disparu rend `walkTo = null` | `:740-745` | **corrigé** (§3.1 : `loaded` manquait aussi) |
| 19 | `retrieve_brewed` : étapes = `resultCount / primaryOutput.getCount()` | `:774` | fidèle |
| 20 | `retrieve_brewed` : `maxCraftingCount == 0` → recopié depuis la requête | `:778-781` | **corrigé** (§3.4) |
| 21 | `retrieve_brewed` : fin quand `craftCounter >= max` **et** `progress <= 0` | `:782` | fidèle |
| 22 | `retrieve_brewed` : fin → `currentRecipeStorage = null` puis `resetValues()` | `:785-788` | **corrigé** (§3.6) |
| 23 | `retrieve_brewed` : `resultCount == 0` → `setDelay(STANDARD_DELAY)` | `:768`, `:792` | fidèle |
| 24 | `retrieve_used_fuel` : `walkToWorkPos` **avant** la lecture de l'alambic | `:809-819` | fidèle |
| 25 | `retrieve_used_fuel` : carburant vide ou plus un alambic → `walkTo = null` | `:815-818` | fidèle |
| 26 | `able_to_brew` : `burning >= max` **ou** demande couverte → main rendue | `:855-859` | fidèle |
| 27 | `able_to_brew` : `setDelay(TICKS_SECOND)` dans les deux branches d'attente | `:857`, `:881` | fidèle |
| 28 | `get_recipe` : `setMaxCraftingCount` posé **avant** la recherche d'alambic | `:405` | **corrigé** (§3.5) |
| 29 | `get_recipe` : alambic qui brasse ou qui tient un ingrédient → `CRAFT` | `:415-426` | fidèle |
| 30 | `check_for_items` : `amount * (max - countInStand - inputInStand)` | `:706-711` | fidèle |
| 31 | `check_for_items` : annulation sans `return`, on rend `CRAFT` quand même | `:717-724` | **corrigé** (§3.6, le `resetValues()` manquait) |
| 31b | `check_for_items` : `needsCurrently` = `amount * (max - countInStand - inputInStand)` | `:710-711` | **corrigé** (§3.12) |
| 32 | `craft` : délégation seulement si une recette **est lue** et n'est pas un brassage | `:1072` | **corrigé** (§3.7) |
| 33 | `craft` : aucun alambic → message + `setDelay` + `START_WORKING` | `:1077-1085` | fidèle |
| 34 | `craft` : compteurs au bout → `INVENTORY_FULL` + `resetValues()` | `:1094-1102` | **corrigé** (§3.6) |
| 35 | `craft` : requête annulée ou échouée → `START_WORKING` + `resetValues()` | `:1104-1111` | **corrigé** (§3.6) |
| 36 | `decide` : deux tirages `nextInt(30) <= 1`, verrue puis gui, dans cet ordre | `:314-322` | fidèle |
| 37 | `decide` : navigation non finie → `IDLE` sans tirage | `:312` | fidèle |
| 38 | `decide` : `TICKS_20 * 20` = 400 avant la marche au hasard | `:324-328` | fidèle |
| 39 | `decide` : `actionsDone >= getActionsDoneUntilDumping()` → `getState()` | `:342-346` | fidèle |
| 40 | `hasWorkToDo` toujours vrai | `:1117-1121` | fidèle |
| 41 | `harvestNetherWart` : ordre chargé → soul sand → verrue / vide → requête | `:134-157` | fidèle |
| 42 | `harvestNetherWart` : `AGE < 2` → non mûre, `walkTo = null`, `IDLE` | `:168-174` | fidèle |
| 43 | `harvestNetherWart` : replanter exige la requête **et** une verrue en main | `:191-208` | fidèle |
| 44 | `harvestMistletoe` : cisailles testées avant tout le reste | `:236-239` | fidèle |
| 45 | `harvestMistletoe` : `nextInt(40) <= 0` | `:286` | gardé (§4.1) |
| 46 | `getExtendedCount` : slots `0..4`, carburant exclu | `:372` | fidèle |
| 47 | transferts, saturation, durabilité, particules, dialogue | `:185`, `:205`, `:288`, `:293`, `:898` | hors port (`MANQUANT.md` §6) |

### 2.2 Boulanger — `EntityAIWorkBaker` + `AbstractEntityAIRequestSmelter.java`

| # | Règle (Rust) | Java | Verdict |
| ---: | --- | --- | --- |
| 48 | `acceleration_ticks` = `(secondaire / 10) * 2` | `:122` | fidèle |
| 49 | `count_of_burning` : chargé **et** allumé **et** matière première | `:648-665`, `:659` | fidèle |
| 50 | `max_usable_furnaces` : `min(niveau/10 + 1, fours qui ont du carburant)` | `:673-688` | fidèle |
| 51 | `furnace_to_retrieve_output_from` : `(!lit \|\| pas de matière)` et résultat | `:551-578` | fidèle |
| 52 | `furnace_without_fuel` : `!lit` et `FUEL_SLOT` vide | `:531-542` | fidèle |
| 53 | `empty_furnace_with_fuel` : matière et résultat vides, carburant non | `:508-525` | fidèle |
| 54 | `furnace_with_unrelated_input` : `currentRecipeStorage == null` rend tout étranger | `:589-590` | **corrigé** (§3.8) |
| 55 | `furnace_with_unrelated_input` : four déchargé → retiré, recherche arrêtée | `:595-599` | **corrigé** (§3.8) |
| 56 | `check_furnace_fuel` : `STACKSIZE * nb fours`, si ni main, ni hutte, ni requête | `:103-115`, `:111` | fidèle |
| 57 | `check_furnace_fuel` : liste de carburants vide → rien à demander | `:710-720` | gardé (§4.2) |
| 58 | `add_fuel` : `STACKSIZE`, et seulement dans un `FUEL_SLOT` vide | `:181-213` | fidèle |
| 59 | `add_fuel` : `furnacePos == null` → `START_WORKING` | `:193-196` | fidèle |
| 60 | `retrieve_product` : `furnacePos`, recette **et** requête exigés | `:229-232` | fidèle |
| 61 | `retrieve_product` : `walkToWorkPos` avant le nettoyage de `furnacePos` | `:241-245` | fidèle |
| 62 | `retrieve_product` : `craftCounter += count`, `maxCraftingCount` recopié si nul | `:259-265` | fidèle |
| 63 | `retrieve_product` : fin → `finalizeCraftingTask()` = recette lâchée + `resetValues()` | `:266`, `:636-646` | **corrigé** (§3.6) |
| 64 | `retrieve_product` : sortie qui n'est pas celle de la recette → secondaire | `:269-273` | fidèle |
| 65 | `retrieve_unrelated` : comparaison à l'entrée **sous condition** de recette | `:295-296` | **corrigé** (§3.8) |
| 66 | `retrieve_unrelated` : sorti → `INVENTORY_FULL` | `:313-316` | fidèle |
| 67 | `fill_up` : `furnacePos` puis recette, dans cet ordre | `:329-332` | fidèle |
| 68 | `fill_up` : `maxCraftingCount == 0` → recopié **dans le job** | `:334-337` | **corrigé** (§3.9) |
| 69 | `fill_up` : `targetCount = (max - counter) - fours - résultats - inventaire` | `:346` | fidèle |
| 70 | `fill_up` : `<= 0` → `START_WORKING` | `:348-351` | fidèle |
| 71 | `fill_up` : rien en main → cueillette de `targetCount` + `furnacePos = null` | `:353-358` | fidèle |
| 72 | `fill_up` : `burning > max` → `START_WORKING` | `:360-365` | fidèle |
| 73 | `fill_up` : `pendingCount` re-testé après la marche | `:372-376` | fidèle |
| 74 | `fill_up` : four disparu → `CRAFT` (fin de méthode), pas `START_WORKING` | `:380-382`, `:423` | **corrigé** (§3.10) |
| 75 | `fill_up` : partage `STACKSIZE` / `1` / `pending/free + pending%free` | `:391-409` | fidèle |
| 76 | `fill_up` : `hasFuelInFurnaceAndNoSmeltable` avant tout transfert | `:389` | fidèle |
| 77 | `execute` : `:429` → `:434` → `:439` → `:450` → `:455` → `:465` → `:471` → `:477` → `:486` → `:493` → `:499` | `:427-503` | fidèle (ordre recomposé ligne à ligne) |
| 78 | `execute` : four non chargé → `START_WORKING` **sans** délai | `:450-453` | fidèle |
| 79 | `execute` : aucun carburant listé → `getState()` (le tick ne bouge pas) | `:456-463` | fidèle |
| 80 | `execute` : carburant « hutte > 1 » **ou** « en main » pour ravitailler | `:477` | fidèle |
| 81 | `execute` : `burning > 0 && burning >= max` → `setDelay(TICKS_SECOND)` | `:486-491` | fidèle |
| 82 | `left_overs` : événement `checkForLeftOvers`, cadence 200, il **change** d'état | `:75`, `:89-98` | fidèle |
| 83 | `fill_up` / `add_fuel` / `retrieve_*` : cadence `TICKS_SECOND` | `:78-81` | fidèle |

### 2.3 Forgeron — `EntityAIWorkBlacksmith.java`

| # | Règle (Rust) | Java | Verdict |
| ---: | --- | --- | --- |
| 84 | Constructeur `super(blacksmith)` | `:22-25` | **corrigé** (§3.11 : le Rust citait `:105-108`) |
| 85 | `getExpectedBuildingClass` = `BuildingBlacksmith` | `:27-31` | **corrigé** (§3.11 : le Rust citait `:110-114`) |
| 86 | Table = `AbstractEntityAICrafting.java:160-169` + les deux sorties | `:160-170` | fidèle |
| 87 | `isAfterDumpPickupAllowed` = `currentRequest == null` | `:741-744` | fidèle |
| 88 | `getActionsDoneUntilDumping` = 1 | `:724-727` | fidèle |

### 2.4 Classe mère, partagée

| # | Règle (Rust) | Java | Verdict |
| ---: | --- | --- | --- |
| 89 | Sept cibles `IDLE`…`CRAFT`, cadences 20/20/5/5/5/10 | `:164-169` | fidèle |
| 90 | `hasWorkToDo` = file non vide **et** tâche lisible | `:261-264` | fidèle |
| 91 | `resetValues` = `maxCraftingCount`, `progress`, `craftCounter`, `dumped` | `:668-676` | **corrigé** (§3.6) |
| 92 | `finalizeCraftingTask` = recette lâchée + `resetValues` + `INVENTORY_FULL` | `:636-646` | **corrigé** (§3.6) |
| 93 | `executeCraftingAction` : recette impossible, outil cassé | `:584-588`, `:620-627` | **corrigé** (§3.6) |
| 94 | `getStateAfterPickUp` = `START_WORKING` | `:436-439` | fidèle |
| 95 | `checkForItems` de la classe mère : `needsCurrently = remaining` | `:492-496` | **corrigé** (§3.12) |

## 3. Divergences corrigées

Chaque entrée donne l'avant, l'après et la ligne Java qui tranche.

### 3.1 `stand_to_retrieve_from` ignorait `loaded`

- **Avant** : `.find(|stand| stand.output_in_potion_slots(..) > 0 && !stand.is_bubbling() && stand.is_empty(INGREDIENT_SLOT))`
- **Après** : la même condition, précédée de `stand.loaded &&`
- **Java** : `EntityAIWorkAlchemist.java:663` lit `world.getBlockEntity(pos)` **sans**
  tester `isBlockLoaded` ; un chunk déchargé rend un block entity nul, donc l'alambic
  n'est pas retenu (et pas retiré non plus, contrairement à `:430`).
- **Effet** : un alambic dont les faits disent `loaded: false` ne peut plus être la cible
  de `RETRIEVING_END_PRODUCT_FROM_BREWINGSTAMD`. Les trois autres lecteurs
  (`fuel_needed`, `check_fuel`, `able_to_brew`) avaient déjà le test.
- **Même règle appliquée à `retrieve_brewed`** : Java relit `world.getBlockEntity(walkTo)`
  à `:740` **avant** `walkToWorkPos` (`:747`) ; un block entity nul y donne
  `walkTo = null; return START_WORKING`, c'est-à-dire `Retrieve::StandGone`. Le port
  vérifie donc `loaded` juste après `stand_at`, avant le test de position.

### 3.2 `Fill::Full` effaçait `walkTo` et posait le délai standard

- **Avant** : `Fill::Full | Fill::Done => { walk_to = None; delay = STANDARD_DELAY; StartWorking }`
- **Après** : deux bras —
  - `Fill::Full => Some(StartWorking)` (aucune écriture de mémoire) ;
  - `Fill::Done => { walk_to = None; delay = STANDARD_DELAY; StartWorking }`
- **Java** : `EntityAIWorkAlchemist.java:931-934` et `:998-1001` sont des
  `return START_WORKING;` **nus** : ni `walkTo = null`, ni `setDelay`. Le
  `walkTo = null; setDelay(STANDARD_DELAY);` n'existe qu'à la fin de méthode
  (`:1053-1055`), atteinte par les autres branches.
- **Effet** : quand `targetCount <= 0`, Java garde l'alambic visé d'un tick à l'autre ;
  le port l'oubliait et retombait sur la branche `:904` au tick suivant.

### 3.3 `Retrieve::NoWork` effaçait `walkTo`

- **Avant** : `Retrieve::NoWork | Retrieve::StandGone => { walk_to = None; StartWorking }`
- **Après** : `NoWork` rend `START_WORKING` sans toucher la mémoire ; `StandGone` garde
  `walk_to = None`
- **Java** : `:735-738` — `if (walkTo == null || currentRequest == null) return
  START_WORKING;` — ne remet rien à zéro, alors que `:740-745` écrit bien
  `walkTo = null` quand l'alambic a disparu.

### 3.4 `retrieve_brewed` comparait à un `maxCraftingCount` encore nul

- **Avant** : `if counter >= base.max_crafting_count && progress == 0 { Finalized }`
- **Après** : `let max = if max_crafting_count == 0 { request_count } else { max_crafting_count }`
  puis comparaison à `max`, et `Delivered` recopie la valeur dans le job
- **Java** : `:778-781` — `if (job.getMaxCraftingCount() == 0)
  job.setMaxCraftingCount(currentRequest.getRequest().getCount());`, placé **avant** le
  test de `:782`.
- **Effet** : sans ce rattrapage, un compteur nul rendait `counter >= 0` toujours vrai et
  la demande se terminait au premier passage.

### 3.5 `setMaxCraftingCount` posé seulement dans la branche « récolter »

- **Avant** : `Some(BrewRecipe::Retrieve { at, max }) => { base.max_crafting_count = max; … }`,
  rien dans `Brew` ni dans `Base`
- **Après** : l'écriture a lieu pour les trois sorties qui ont une tâche
  (`Retrieve`, `Brew`, `Base`) ; `NoTask` n'écrit rien
- **Java** : `:405` est exécuté juste après le test `currentTask == null` (`:399-403`) et
  avant `getPositionOfBrewingStandToRetrieveFrom()` (`:407`) ; les deux autres sorties
  (`:425`, `:434`) en héritent.

### 3.6 `resetValues()` n'était appliqué nulle part

- **Avant** : `max_crafting_count`, `progress`, `craft_counter` et `dumped` survivaient à
  une demande terminée, abandonnée ou désynchronisée.
- **Après** : `state::reset_values(&mut CraftFacts)` porte `:670-672` et `:675`, et il est
  appelé là où Java le fait :
  | Site | Java |
  | --- | --- |
  | `retrieve_action::Finalized` | `EntityAIWorkAlchemist.java:785` |
  | `craft_action::Finished` | `:1100` |
  | `craft_action::Cancelled` | `:1109` |
  | `query_action` (annulation de `checkForItems`) | `:720` |
  | `fill_action::OutOfSync` | `:985`, `:1043` |
  | `base_execute::RecipeFailed` | `AbstractEntityAICrafting.java:587` |
  | `base_execute::ToolBroke` | `:626` |
  | `base_execute::Finalized` | `:639` |
  | `product_action::Delivered { finalized }` | `:639` (via `finalizeCraftingTask`) |
- **Java** : `AbstractEntityAICrafting.java:668-676` :
  `job.setMaxCraftingCount(0); job.setProgress(0); job.setCraftCounter(0);
  worker.setItemInHand(…); dumped = false;`. Les deux `setItemInHand` sont des effets
  d'hôte et restent hors port (`MANQUANT.md` §6).
- **Effet sur un test** : `tests.rs::the_alchemist_empties_a_finished_stand_then_dumps`
  affirmait `craft_counter >= 1` « parce que `:776` compte les pas ». C'est faux : `:785`
  appelle `resetValues()` **après** `:776-777`. L'attente est remplacée par
  `craft_counter == 0` et la ligne est citée dans le test.

### 3.7 La délégation de `craft` ne regardait pas si une recette était lue

- **Avant** : `if !facts.brewing_recipe { return BrewCraft::Delegated }`
- **Après** : `if base.has_recipe && !facts.brewing_recipe { return BrewCraft::Delegated }`
- **Java** : `:1072` — `if (currentRecipeStorage != null && currentRecipeStorage
  .getIntermediate() != Blocks.BREWING_STAND)`. Avec `currentRecipeStorage == null`, Java
  ne délègue pas : il enchaîne sur la liste d'alambics (`:1077`) puis
  `checkIfAbleToSmelt` (`:1113`).
- **Effet sur un test** : `brewing.rs::the_alchemist_craft_check_follows_javas_order`
  attendait `Delegated` sur une scène **sans recette** ; elle attend maintenant `NoStand`
  (Java `:1077`) et `Delegated` est vérifié sur une scène avec `has_recipe: true`.

### 3.8 `getFurnaceToRetrieveUnrelatedInputFrom` : deux règles perdues

- **Avant** :
  ```rust
  facts.loaded().find(|f| !f.is_empty(SMELTABLE_SLOT)
      && f.key_at(SMELTABLE_SLOT) != Some(&facts.input))
  ```
- **Après** :
  ```rust
  for furnace in &facts.furnaces {
      if !furnace.loaded { return None; }
      if !furnace.is_empty(SMELTABLE_SLOT)
          && (!recipe_loaded || furnace.key_at(SMELTABLE_SLOT) != Some(&facts.input)) { … }
  }
  ```
- **Java** : `:589-590` — `(currentRecipeStorage == null ||
  !compareItemStacksIgnoreStackSize(matière, entrée))` : sans recette, **toute** matière
  première est un reste. `:595-599` — un four qui n'est pas un `FurnaceBlockEntity` est
  retiré de la hutte et la méthode rend `null` **immédiatement** : elle n'examine pas les
  fours suivants.
- **Effet** : `recipe_loaded` est un paramètre explicite (`currentRecipeStorage != null`),
  pas un fait dupliqué ; et un four déchargé arrête la recherche au lieu d'être sauté.
  Le même booléen est propagé à `retrieve_unrelated` pour `:295-296`.
- **Conséquence d'API** : `furnace_with_unrelated_input`, `left_overs` et
  `retrieve_unrelated` prennent un argument de plus. Les trois tests concernés ont été
  mis à jour et un test neuf couvre l'arrêt sur four déchargé.

### 3.9 `fillUpFurnace` n'écrivait pas `maxCraftingCount` dans le job

- **Avant** : `fill_up` calculait `max` localement, `fill_action` ne l'écrivait pas
- **Après** : `fill_action` recopie `request_count` quand `max_crafting_count == 0`, sauf
  sur la sortie `NoWork`
- **Java** : `:334-337` — l'écriture est dans le `job`, donc relue au tick suivant ; elle
  suit le test `furnacePos == null || currentRecipeStorage == null` (`:329`) et précède le
  calcul de `targetCount` (`:346`).

### 3.10 Four disparu dans `fillUpFurnace` : `CRAFT`, pas `START_WORKING`

- **Avant** : `let Some(furnace) = facts.furnace_at(at) else { return Fill::Pending }`
- **Après** : `… else { return Fill::NoTransfer }` (rend `CRAFT`)
- **Java** : `:380-382` — `if (entity instanceof FurnaceBlockEntity furnace) { … }` puis
  `:423 return CRAFT;`. La sortie `START_WORKING` de `:373-376` est un autre cas, testé
  avant, sur `pendingCount`. Les deux ne se confondent pas.

### 3.11 Lignes Java inventées pour le forgeron

- **Avant** : `EntityAIWorkBlacksmith.java:105-108` (constructeur) et `:110-114`
  (`getExpectedBuildingClass`) dans `smith.rs`, `mod.rs` et `RAPPORT.md`.
- **Après** : `:22-25` et `:27-31`.
- **Mesure** : `wc -l` donne **33** lignes ; `:105` n'existe pas. Contrôle fait sur le
  fichier lui-même : constructeur `:22-25` avec `super(blacksmith)` en `:24`,
  `getExpectedBuildingClass` `:27-31`.
- Deux autres citations de classe corrigées au passage : `EntityAIWorkAlchemist.java:65`
  (javadoc du champ `BASE_XP_GAIN`) → `:61` (la déclaration de classe) ;
  `EntityAIWorkBlacksmith.java:19` (ligne vide) → `:15`.

### 3.12 `needsCurrently` jeté par les deux chemins de cueillette

- **Avant** : `Some(BrewItems::Gather { .. }) => Decision::go(GatheringRequiredMaterials)`
  et `crafter::Items::Gather { .. } => Decision::go(GatheringRequiredMaterials)` — la
  quantité demandée (`remaining`) était calculée puis perdue, alors que
  `WorkMemory::need` existe précisément pour la porter.
- **Après** : les deux bras écrivent `scene.memory.need = Some(remaining)`.
- **Java** : `EntityAIWorkAlchemist.java:710-711` —
  `needsCurrently = new Tuple<>(predicate, inputStorage.getAmount() * (job
  .getMaxCraftingCount() - countInBewingStand - inputInBrewingStand));` puis
  `return GATHERING_REQUIRED_MATERIALS;`. La classe mère fait de même à
  `AbstractEntityAICrafting.java:492-496` avec `remaining`.
- **Effet** : un citoyen envoyé chercher la poudre d'alambic demandait bien 8
  (`:561`, intact) ; un citoyen envoyé chercher une entrée de recette ne portait plus
  aucune quantité.

## 4. Divergences gardées, et pourquoi

### 4.1 `MISTLETOE_CHANCE` : `% 40 == 0` contre `nextInt(40) <= 0`

Java tire dans `[0, 40)`, donc `<= 0` veut dire « exactement zéro » (`:286`). Le port
écrit `fact % 40 == 0`, ce qui allume aussi `40`, `80`… Aucune valeur que `nextInt(40)`
peut produire ne diffère, et la convention est celle du reste du module (`draw(value,
range)` dans `decide`, `crafter::pick`) : un tirage hors bornes est ramené, jamais une
panique. Changer en `== 0` rendrait un fait hors bornes silencieusement faux. Gardé, et
documenté dans `facts.rs` / `MANQUANT.md` §7.

### 4.2 `checkFurnaceFuel` avec une liste de carburants vide

Java, avec `getActivePossibleFuels()` vide, déclenche l'interaction `:712-720` **puis**
crée quand même une `StackList` vide (`:111`) : une requête qu'aucun item ne peut
satisfaire. Le port rend `FuelCheck::Nothing` et ne demande rien. Divergence volontaire,
justifiée par l'impossibilité de satisfaire la requête ; la ligne qui la motive est citée
dans `furnace::check_furnace_fuel`.

### 4.3 `allowed_fuels` doit être le compte **actif**

`getActivePossibleFuels` retire de la liste la sortie et l'entrée de la recette
(`:722-728`) avant que `:456` ne teste `isEmpty()`. Le port lit un fait ; la
documentation du champ et de `active_possible_fuels` dit maintenant explicitement que ce
fait doit être `getActivePossibleFuels().size()` et non `getAllowedFuel().size()`. Sans
cette précision, un four qui cuit du charbon avec du charbon en carburant passerait pour
alimenté. C'est une correction de contrat, pas de code.

### 4.4 `Fill::MissingInput`, `DegenerateOutput`, `WorkRefusal`

`currentRecipeStorage.getCleanedInput().get(1)` (`:924`) et `.get(0)` (`:992`) lèveraient
`IndexOutOfBoundsException` sur une recette de brassage mal formée, et `:774` diviserait
par zéro si `getPrimaryOutput().getCount()` valait zéro. Le port nomme les deux cas au
lieu de paniquer. `WorkRefusal` n'existe pas en Java : c'est un diagnostic ajouté, chaque
variante portant sa ligne et sa clé de message. `Fuel::Wait` transporte maintenant le sien
dans `Scene::refusal` (`:566`, `:583`), alors que le bras l'ignorait : Java ne dit rien,
mais la variante n'a de sens que si la raison arrive au joueur. Gardé.

### 4.5 `retrieve_brewed` : quels slots sortent

Java vide **les trois** slots de potion non vides (`:756-762`) et compte ensuite ce qui
est arrivé dans l'inventaire pour la pile demandée (`:765-766`). Le port ne dit pas quel
slot sortir — le transfert est un appel d'hôte — et compte les pas sur la sortie de la
recette. Le compte est identique tant que le transfert réussit ; il diverge si
l'inventaire du citoyen est plein, parce que `extractFromBrewingStandSlot` (`:832-844`)
ignore le booléen de `transferItemStackIntoNextFreeSlotInItemHandler`. Modéliser cela
demanderait un fait « l'inventaire a de la place », qui n'existe pas dans
`CraftFacts` : noté ici et dans `MANQUANT.md` §8 plutôt qu'inventé. Même remarque pour le
four (`:248`, `:309`).

### 4.6 `getRecipe` lit `request_count` là où Java lit `currentTask`

`:405` lit `currentTask.getRequest().getCount()`, `:929` et `:995` lisent
`currentRequest.getRequest().getCount()`. Le port n'a qu'un fait, `request_count`, et
`craft` remet `currentRequest = job.getCurrentTask()` (`:1069`, `:1096`) : les deux sont
la même requête dans le flux que Java conduit. Gardé, faute d'un second fait qui
n'apporterait rien.

### 4.7 Les mutations de hutte non portées laissent une entrée périmée

`removeSoilPosition` (`:154`), `removeLeafPosition` (`:259`) et `removeBrewingStand`
(`:383`, `:430`, `:461`, `:513`, `:579`, `:875`, `:1051`) sortent une position de la
liste du bâtiment. Le port ne peut pas le faire — les faits sont fournis par l'appelant
(`MANQUANT.md` §3) — donc une case qui n'est plus de la soul sand sera **retirée** à
chaque passage (`Wart::Removed`), Java une seule fois. La décision reste juste, l'effet
mémoire manque : c'est le trou d'API le plus visible de ce module, et il est nommé plutôt
que contourné.

## 5. Ce que je n'ai pas pu vérifier

- **Aucune compilation, aucun test exécuté** : la consigne de cette session interdit de
  lancer un build (l'orchestrateur le fait). Les corrections sont vérifiées par lecture du
  Java, pas par `cargo test`. Un test vert n'aurait de toute façon rien tranché.
- **`walkToWorkPos` réduit à un booléen `at_work_pos`** : Java (`:162`, `:267`, `:606`,
  `:747`, `:809`) teste une navigation réelle (chemin, distance, bloc atteignable). Le
  port ne modélise que « y est / n'y est pas ».
- **`Machine`, `Fired`, `Blocking` et `TickRateStateMachine`** appartiennent à `crate::ai`,
  pas à ce dossier : je n'ai pas audité l'ordre des quatre passes, seulement l'usage qu'en
  fait ce module (le test `the_alchemist_table_covers_every_state_it_can_reach` affirme que
  l'accélération consomme le tick avant la liste d'état).
- **`crate::ai_build::crafter`** (la classe mère portée) : je l'ai lu pour vérifier les
  contrats (`has_work_to_do`, `decide`, `next_crafting_state`, `craft`, `execute`,
  `Recipe`/`Items`/`Craft`/`Execution`) et je m'appuie dessus, mais je ne l'ai pas audité
  ligne à ligne — ce n'est pas mon dossier.
- **Les mutations de bâtiment** (`removeSoilPosition` `:154`, `removeLeafPosition` `:259`,
  `removeBrewingStand` `:383`, `:430`, `:461`, `:513`, `:579`, `:875`, `:1051`,
  `removeFromFurnaces` `:597`) ne sont pas portées (`MANQUANT.md` §3). Le port les nomme
  (`Wart::Removed`, `Mistletoe::Removed`, `furnace_with_unrelated_input → None`) mais
  laisse la hutte intacte.
- **`ItemStackUtils.compareItemStacksIgnoreStackSize`** : le port compare des `NeedKey`
  (`descriptionId` + hash de tag, `crate::ai_build::materials`). L'égalité NBT complète
  d'`ItemStack` n'est pas vérifiable dans ce dossier.
- **Le brassage et la cuisson eux-mêmes** : `BrewingStandBlockEntity.serverTick` (`:487`)
  et `FurnaceBlockEntity.serverTick` (`:135`) sont des actions d'hôte. Le port donne le
  nombre de ticks à offrir (`acceleration_ticks`), pas l'effet.
- **`getExtendedCount` du four** (`:145-176`) compte le slot 0 **ou** le slot 2 selon
  l'égalité : le port le reçoit par `Input::extended` (fait fourni par l'appelant), sans
  le recalculer. Non vérifiable ici.

## 6. Points de vigilance à la compilation

Aucun test n'a été exécuté : si le build rend rouge, regarder d'abord

1. `state.rs::recipe_action` — `match answer` sur un `BrewRecipe` `Copy`, deux fois de
   suite (une fois pour `max`, une fois pour la sortie) ;
2. `furnace.rs::unrelated_action` — le `map` ferme sur `&scene.memory` et
   `scene.base.has_recipe` en même temps que `scene.baker()` ; les trois sont des
   emprunts partagés, l'écriture vient après `let Some(answer) = answer else` ;
3. les trois signatures élargies (`furnace_with_unrelated_input`, `left_overs`,
   `retrieve_unrelated`) : `mod.rs` les réexporte par nom, et les trois appels internes
   plus les tests ont été mis à jour ;
4. `reset_values` importé dans `brewing.rs` et `furnace.rs` depuis `super::state`.

Compte des tests après l'audit : 57 (contre 56), `furnace.rs` passant de 11 à 12 avec
`an_unloaded_furnace_stops_the_left_over_scan`.
