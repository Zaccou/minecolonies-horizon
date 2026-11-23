# AUDIT DE `ai_work_03` CONTRE LE JAVA

Mission : reprendre l'audit fait sur `ai_work_02` (« une fausse règle parmi 76 ») sur
`src/ai_work_03/`. **Aucune compilation lancée par moi** (ni `cargo`, ni `git add`, ni
commit) ; l'orchestrateur a compilé et rendu un verdict que je traite au § 7.

Java de référence : `/workspace/minecolonies-src` (HEAD `3438c06f`). Abréviations du
rapport et des commentaires du code :

| Sigle | Fichier |
| --- | --- |
| `AIRS` | `core/entity/ai/workers/crafting/AbstractEntityAIRequestSmelter.java` (760 l.) |
| `AIC` | `core/entity/ai/workers/crafting/AbstractEntityAICrafting.java` (785 l.) |
| `AIB` | `core/entity/ai/workers/AbstractEntityAIBasic.java` (1925 l.) |

---

## 1. Inventaire de `src/ai_work_03/`

| Fichier | Lignes | Fonctions | Tests | Ce qu'il porte | Classes Java citées en tête |
| --- | ---: | ---: | ---: | --- | --- |
| `facts.rs` | 702 | 43 | 8 | les faits : 4 constantes de slot, `FurnaceStack`, `Furnace`, `SmelterFacts`, `Trade`, `Skills`, `Memory`, `Scene` | `EntityAIWork{Fletcher,Glassblower,Mechanic}.java`, `AIRS`, `Constants.java`, `ItemStackUtils.java`, `AIRS` pour `ITEMLIST_FUEL` |
| `furnace.rs` | 685 | 35 | 17 | les six scans de fours, l'arithmétique du transfert et de la requête | `AIRS:508-738` (`:648-667`, `:673-688`, `:631-641`, `:145-172`, `:551-575`, `:581-602`, `:531-542`, `:508-525`, `:391-409`, `:111`, `:735-738`, `:710-733`) |
| `smelter.rs` | 705 | 20 | 0 | les huit décisions du souffleur de verre et les sept cibles | `AIRS:68-500` + `AIC:636-646` |
| `state.rs` | 591 | 22 | 5 | 11 états, 13 refus, 10 actions, `Decision` | `AIWorkerState.java` (`:15`, `:23`, `:31`, `:305`, `:310`, `:315`, `:320`, `:330`, `:518`, `:523`, `:528`) |
| `mod.rs` | 574 | 35 | 0 | la machine (`TradeAi`), les cibles communes, l'arithmétique de la table | `AIC:160-170`, `AIB:191-198`, `:1213-1222`, `:1921-1924`, `:724-744` |
| `tests.rs` | 1085 | 46 | 43 | la couture et les quatre états du four, de bout en bout | `AIC:160-170`, `:724-744`, `AIB:191-198`, `:1921-1924`, `AIRS:73-81`, `:178-500` |
| **total** | **4342** | **201** | **73** | | |

Les trois fichiers du brief (`EntityAIWorkFletcher.java` 27 l., `…Glassblower.java` 28 l.,
`…Mechanic.java` 28 l.) ne contiennent **que** `getExpectedBuildingClass()` — je l'ai
vérifié (`grep -n "public class\|@Override\|getExpectedBuildingClass"` : lignes 10/22/23,
11/23/24, 11/23/24). La prémisse du brief (« ces trois fichiers portent les buts ») est donc
fausse, comme `mod.rs:9-19` le dit déjà : tout est dans `AIC` (bûcheron, mécanicien) et
`AIRS` (souffleur de verre).

---

## 2. Méthode

Pour chaque règle de comportement (condition, seuil, ordre, valeur de retour, valeur de
constante), j'ai ouvert la ligne Java citée et je l'ai comparée au code. Fichiers ouverts
intégralement ou par blocs :

- `AIRS` **intégralement** (760 l.) ;
- `AIC` : `:100-200` (constructeur, six cibles), `:300-340` (`getNextCraftingState`,
  `getRecipe`), `:420-520` (`getStateAfterPickUp`, `queryItems`, `checkForItems`, `craft`),
  `:520-760` (`executeCraftingAction`, `finalizeCraftingTask`, `resetValues`, `afterDump`,
  `getActionsDoneUntilDumping`, `getRequiredProgressForMakingRawMaterial`,
  `isAfterDumpPickupAllowed`) ;
- `AIB` : `:95-130` (constantes, `delay`/`hasDelayed`), `:185-260` (contrôle de hutte,
  `INVENTORY_FULL`, `GATHERING_REQUIRED_MATERIALS`), `:255-330` (`getNeededItem`,
  `getStateAfterPickUp`), `:390-405` (`setDelay`), `:486-520` (`waitingForSomething`),
  `:1145-1230` (`dumpInventory`, `afterDump`), `:1435-1470` (`hasNotDelayed`), `:1910-1925`
  (`canGoIdle`) ;
- `api/util/constant/Constants.java:15-30`, `:110-132` ;
- `api/util/ItemStackUtils.java:240-252`, `:738-752` ;
- `api/util/InventoryUtils.java:775-810` ;
- `core/colony/buildings/modules/CraftingWorkerBuildingModule.java:1-62` ;
- `core/colony/buildings/modules/BuildingModules.java:298-340` ;
- `api/entity/ai/statemachine/states/AIWorkerState.java` (grep des 11 états) ;
- `core/util/citizenutils/CitizenItemUtils.java:125-150`.

Règle que je me suis imposée : **aucun « fidèle » dans le tableau du § 3 sans la ligne
sous les yeux**. Ce que je n'ai pas pu ouvrir est au § 8.

---

## 3. Tableau règle / Java cité / port / verdict

Verdicts : **fidèle** (rien à changer) · **FAUX** (le port fait autre chose que le Java,
corrigé, voir § 4) · **ABSENT** (le port ne fait rien là où le Java fait quelque chose, § 5)
· **N.V.** (non vérifiable sans monde ou sans compilation, § 6).

### 3.1 `facts.rs`

| # | Règle | Java cité (vérifié) | Port | Verdict |
| ---: | --- | --- | --- | --- |
| 1 | slots du four `0/1/2` et `STACKSIZE` | `Constants.java:123`, `:128`, `:118`, `:23` | `facts.rs:32-39` | fidèle |
| 2 | un slot plein à `count >= maxStackSize` | `AIRS:562` | `FurnaceStack::is_full`, `:72-74` | fidèle |
| 3 | `count <= 0` est un slot vide | `ItemStackUtils.java:245-248` | `Furnace::slot`, `:123-131` | fidèle |
| 4 | « en train de cuire » = allumé **et** entrée non vide | `AIRS:659` | `is_burning`, `:147-149` | fidèle |
| 5 | carburant sans entrée (la cible de `fillUpFurnace`) | `ItemStackUtils.java:743-747` | `has_fuel_and_no_smeltable`, `:154-156` | fidèle |
| 6 | vitesse de fabrication : `Creativity` / `Focus` / `Knowledge` | `BuildingModules.java:308`, `:322`, `:333` | `Trade::craft_speed_skill`, `:303-312` | fidèle (3 valeurs) |
| 7 | amélioration de recette : `Dexterity` / `Creativity` / `Agility` | `BuildingModules.java:309`, `:323`, `:333` + `CraftingWorkerBuildingModule.java:41-42` | `recipe_improvement_skill`, `:327-335` | fidèle |
| 8 | primaire et secondaire du module de travail | `BuildingModules.java:304-305`, `:318-319`, `:333` | `primary_skill`/`secondary_skill` via `crate::jobs::employ`, `:360-376` | fidèle (relu, pas recopié) |
| 9 | `getExpectedBuildingClass` des trois classes | `EntityAIWorkFletcher.java:22-26`, `…Glassblower:23-27`, `…Mechanic:23-27` | `expected_building_java`, `:272-278` | fidèle |
| 10 | carburant en main / dans la hutte, **liste active** | `AIRS:107-108`, `:181`, `:183` (via `:105`, `:180`) | `fuel_in_inventory`, `fuel_in_building`, `:195-208` | fidèle (liste précisée) |
| 11 | carburant en main / dans la hutte, **liste brute** | `AIRS:455`, `:477` (via `getAllowedFuel`) | `raw_fuel_in_*`, `:217-220` | **FAUX → corrigé (C9)** |
| 12 | `at_furnace` = `walkToWorkPos(furnacePos)` | `AIRS:198`, `:241`, `:302`, `:367` | `:211` | fidèle |
| 13 | onze niveaux de compétence | `Skill.java:8-163` (via `crate::jobs::Skill::ALL`) | `Skills`, `:414-447` | fidèle |
| 14 | `delay` = ticks avant la prochaine action | `AIB:121`, `:397-400`, consommé par `:497-517` | `Memory::delay`, écrit `:450`, **jamais lu** | **ABSENT (b1)** |
| 15 | `hasDelayed` | `AIB:126`, écrit seulement par `:1441-1451` (`hasNotDelayed`, jamais appelé par `AIRS`) | `Memory::has_delayed`, ni lu ni écrit | **N.V. (c1)** |
| 16 | `getSecondaryOutputs()` de la tâche | `AIRS:271`, `:314`, livré par `AIC:697-718` | `Memory::secondary_outputs`, écrit, jamais livré | **ABSENT (b2)** |

### 3.2 `furnace.rs`

| # | Règle | Java cité (vérifié) | Port | Verdict |
| ---: | --- | --- | --- | --- |
| 17 | tous les fours chargés | `AIRS:631-641` | `are_all_loaded`, `:78-82` | fidèle |
| 18 | fours qui cuisent : chargés + allumés + entrée | `AIRS:648-667` (`:654`, `:659`) | `count_of_burning`, `:84-96` | fidèle |
| 19 | `min(niveau/10 + 1, fours à carburant)` | `AIRS:673-688` (`:675`, `:678-685`) | `max_usable_furnaces`, `:100-112` | **FAUX → corrigé (C6)** |
| 20 | `(secondaire / 10) * 2` | `AIRS:122` | `acceleration_ticks`, `:116-118` | fidèle |
| 21 | `getExtendedCount` : entrée d'abord, sortie en `else if`, 0 hors recette de four | `AIRS:145-172` (`:147`, `:157-164`, `:171`) | `extended_count`, `:127-152` | **FAUX → corrigé (C6)** |
| 22 | premier four à vider : froid ou entrée vide, et sortie pleine ou non vide | `AIRS:551-575` (`:556`, `:562-565`, `:568-571`) | `output_target`, `:155-180` | **FAUX → corrigé (C6)** |
| 23 | premier four à entrée étrangère ; position disparue retirée et scan arrêté | `AIRS:581-602` (`:588-593`, `:595-599`) | `unrelated_target`, `:182-206` | fidèle |
| 24 | premier four éteint au carburant vide | `AIRS:531-542` (`:536`) | `without_fuel`, `:208-219` | **FAUX → corrigé (C6)** |
| 25 | premier four vide + vide + carburant | `AIRS:508-525` (`:516-519`) | `empty_with_fuel`, `:221-235` | **FAUX → corrigé (C6)** |
| 26 | répartition du transfert en 3 branches, reste sur le premier | `AIRS:378`, `:391-409` (`:392`, `:395-398`, `:399-402`, `:403-408`) | `fill_split`, `:241-256` | fidèle |
| 27 | taille de la requête `STACKSIZE × fours`, minimum 1 | `AIRS:111` | `fuel_request_size`, `FUEL_REQUEST_MIN`, `:258-263` | fidèle |
| 28 | `isCorrectFuel` = l'item est dans la liste | `AIRS:735-738` (`:736`) | `is_correct_fuel`, `:268-274` | fidèle |
| 29 | liste active = déclarée − sortie − entrée, dans cet ordre | `AIRS:710-733` (`:711`, `:715-719`, `:722-727`) | `active_fuels`, `:279-297` | fidèle |
| 30 | réserve de carburant : `> 1` dans la hutte **ou** en main | `AIRS:477` | `has_spare_fuel`, `:302-304` | valeur fidèle ; **liste fausse (C9)** |

### 3.3 `smelter.rs`

| # | Règle | Java cité (vérifié) | Port | Verdict |
| ---: | --- | --- | --- | --- |
| 31 | 5 xp par extraction de sortie | `AIRS:56`, `:622` | `BASE_XP_GAIN`, `:62` | fidèle |
| 32 | rythmes 200/20/200/20/20/20/20 | `AIRS:73-81` + `Constants.java:21` | `TICK_RATE`, `SLOW_TICK_RATE`, `:65-67`, `register` | fidèle |
| 33 | requête de carburant : trois conditions, taille, minimum | `AIRS:103-115` (`:105`, `:107-109`, `:111`) | `check_furnace_fuel`, `:81-102` | fidèle |
| 34 | accélération : tous les fours chargés et allumés, une passe | `AIRS:120-142` (`:122`, `:124`, `:126`, `:131-137`) | `accelerate_furnaces`, `:115-131` | fidèle |
| 35 | `checkForLeftOvers` ne transitionne que s'il trouve un four | `AIRS:89-98` (`:91-95`) | `check_for_left_overs`, `:139-147` | fidèle |
| 36 | les onze sorties de `executeCraftingAction`, dans l'ordre | `AIRS:427-500` (`:429-432`, `:434-437`, `:439-448`, `:450-453`, `:455-463`, `:465-469`, `:471-475`, `:477-484`, `:486-491`, `:493-497`, `:499`) | `execute_crafting_action`, `:215-298` | fidèle, sauf C6 (scans) et C9 (liste de `:477`) |
| 37 | four disparu / sortie vide → `furnacePos = null` et **`START_WORKING`** | `AIRS:234-239` (`:237`, `:238`), `:235` | `retrieve_product`, `:313-359` | **FAUX → corrigé (C1)** |
| 38 | four disparu / entrée vide / note entrée → `START_WORKING` | `AIRS:292-300` (`:293-297`, `:298-299`) | `retrieve_unrelated`, `:371-412` | **FAUX → corrigé (C2)** |
| 39 | tâche déjà couverte → `START_WORKING` | `AIRS:348-351` (`:350`) | `fill_up`, `:447-453` | **FAUX → corrigé (C4)** |
| 40 | `burningFurnaces > maxFurnaces` → `START_WORKING` | `AIRS:360-365` (`:364`) | `fill_up`, `:483-487` | **FAUX → corrigé (C5)** |
| 41 | `furnacePos == null` en `ADD_FUEL_TO_FURNACE` → `START_WORKING` | `AIRS:193-196` (`:195`) | `add_fuel`, `:549-553` | **FAUX → corrigé (C3)** |
| 42 | fin de tâche : recette lâchée, compteurs à zéro, `INVENTORY_FULL` | `AIC:636-646` (`:638`, `:639`, `:645`) | `finalize`, `:577-581` | fidèle |
| 43 | les sept cibles du four et leur rythme | `AIRS:71-82` | `register`, `:588-649` | fidèle |

### 3.4 `state.rs`

| # | Règle | Java cité (vérifié) | Port | Verdict |
| ---: | --- | --- | --- | --- |
| 44 | les onze états et leur ligne de déclaration | `AIWorkerState.java:15`, `:23`, `:31`, `:305`, `:310`, `:315`, `:320`, `:330`, `:518`, `:523`, `:528` | `TradeState`, `:43-123` | fidèle (11 lignes exactes) |
| 45 | un refus par `return` du four, chacun avec sa ligne | `AIRS:439-448` … `:348-351` | `TradeRefusal`, `:139-196` | fidèle après C4/C5 (`:362-365` ajouté à `AllFurnacesBusy`) |
| 46 | dix actions, chacune avec la ligne qui l'émet | `AIRS:198`, `:248`, `:309`, `:210-212`, `:413-418`, `:111`, `:355-357`, `:124-140`, `:597`, `:412` | `TradeAction`, `:238-345` | fidèle ; deux variantes sont **mortes** (c2, c3) |
| 47 | ordre de grandeur des états | — | `ALL`, `FURNACE`, `base()` | fidèle |

### 3.5 `mod.rs`

| # | Règle | Java cité (vérifié) | Port | Verdict |
| ---: | --- | --- | --- | --- |
| 48 | `TICKS_SECOND = 20`, `STANDARD_DELAY = 5` | `Constants.java:21`, `AIB:100` | `:110-113` | fidèle |
| 49 | `getActionsDoneUntilDumping() == 1` | `AIC:723-727` (`:726`) | `actions_until_dumping`, `:120-122` | fidèle |
| 50 | reprise de matériaux permise sans requête en cours | `AIC:740-744` (`:743`) | `after_dump_pickup_allowed`, `:134-136` | fidèle |
| 51 | après cueillette → `START_WORKING` | `AIC:435-439` (`:438`), `AIB:323-326` (`:325`) | `state_after_pickup`, `:146-148` | fidèle |
| 52 | `canGoIdle()` → `false` | `AIB:1921-1924` (`:1923`) | `can_go_idle`, `:152-154` | fidèle |
| 53 | nombre de coups = `10 / min(niveau/2 + 1, 50) * 3` | `AIC:734-738` (`:735-737`) | `craft_hits_for` → `ai_build::work_time::craft_hits` (formule revérifiée) | fidèle |
| 54 | les six cibles communes et leurs rythmes 20/20/5/5/5/10 | `AIC:164-169`, `:73` | `register_crafting` | fidèle |
| 55 | le vidage repart toutes les **20** ticks | `AIB:226` (`new AITarget(INVENTORY_FULL, this::dumpInventory, 20)`) | `register_crafting` (cible `afterDump`) | **FAUX → corrigé (C7)** |
| 56 | la sortie de cueillette est regardée toutes les **20** ticks | `AIB:242` (`new AITarget(GATHERING_REQUIRED_MATERIALS, this::getNeededItem, TICKS_SECOND)`) + `:315` | `register_crafting` (cible `getStateAfterPickUp`) | **FAUX → corrigé (C8)** |
| 57 | le contrôle de hutte se fait au **constructeur**, et Java ne déclare alors aucune cible | `AIB:188-198` (`:191-197`) | cible `checkExpectedBuildingClass` à `IDLE`, rythme 1 | **N.V. (c4)** — modélisation déclarée |

---

## 4. Règles fausses corrigées (catégorie a)

### C1 — `retrieveProductFromFurnace` : deux échecs qui tenaient l'état

**Java** — `AIRS:234-239` :

```java
final BlockEntity entity = world.getBlockEntity(furnacePos);
if (!(entity instanceof FurnaceBlockEntity furnaceBlockEntity) || isEmpty(furnaceBlockEntity.getItem(RESULT_SLOT)))
{
    furnacePos = null;
    return START_WORKING;            // :238
}
```

**Port avant** — `Decision::refuse(FurnaceGone)` / `Decision::refuse(ResultSlotEmpty)`, qui
sont `next: None` → `apply` → `Some(état courant)` → auto-transition. Or
`RETRIEVING_END_PRODUCT_FROM_FURNACE` n'a **qu'une** transition, celle-là : le citoyen y
restait pour de bon (une trappe, exactement ce que `RAPPORT_RELECTURE.md` § 3.4 avait
corrigé pour `FILL_UP_FURNACES` sans voir les trois autres).

**Après** — `Decision::go_after(base(CraftState::StartWorking), …)`, refus conservé.
Test : `a_furnace_that_is_gone_is_refused_by_name` (étendu), et
`an_unloaded_furnace_is_gone_for_the_four_furnace_states` pour la variante déchargée.

### C2 — `retrieveUnrelatedProductFromFurnace` : trois conditions, une seule sortie

**Java** — `AIRS:292-300` : `!(entity instanceof FurnaceBlockEntity) || isEmpty(getItem(SMELTABLE_SLOT)) || (currentRecipeStorage != null && compare(cleanedInput(0), getItem(SMELTABLE_SLOT)))`
→ `furnacePos = null; return START_WORKING;` (`:298-299`).

**Port avant** — trois `Decision::refuse(…)`, donc auto-transition sur un état qui n'a
qu'une transition.

**Après** — trois `go_after(StartWorking, …)`.
Test : `a_leftover_input_is_taken_and_the_inventory_dumped` (assertion `next` ajoutée) +
`a_furnace_that_is_gone_is_refused_by_name`.

### C3 — `addFuelToFurnace` sans position choisie

**Java** — `AIRS:193-196` : `if (furnacePos == null) { return START_WORKING; }` (`:195`).
Java écrit `getState()` à `:200`, `:304`, `:369` — **pas** ici.

**Port avant** — `Decision::refuse(NoFurnaceChosen)` → auto-transition.
**Après** — `go_after(StartWorking, NoFurnaceChosen)`.
Test : `fuel_retrieval_without_a_chosen_furnace_goes_back_to_work`.

### C4 — `fillUpFurnace` : tâche déjà couverte

**Java** — `AIRS:348-351` : `if ((max - counter) - smeltableInFurnaces - resultInFurnaces <= 0) { return START_WORKING; }`.
**Avant** — refus tenu. **Après** — `go_after(StartWorking, AlreadySmelting)`.
Test : `a_task_already_covered_by_the_furnaces_is_not_filled_again` (assertion `next`).

### C5 — `fillUpFurnace` : plus de fours qui brûlent que d'utilisables

**Java** — `AIRS:360-365` : `if (burningFurnaces > maxFurnaces) { return START_WORKING; }` (`:364`).
**Avant** — refus tenu. **Après** — `go_after(StartWorking, AllFurnacesBusy)`.
Test : `a_saturated_hut_leaves_fill_up_furnaces` (2 fours qui brûlent, niveau 0 →
`getMaxUsableFurnaces` = 1).

### C6 — un four déchargé est invisible pour **tous** les scans

**La prémisse fausse du module.** `furnace.rs` affirmait en tête : « Les scans qui ne
testent pas le chargement sont ceux de Java aussi (`:511-523`, `:533-541`, `:553-573`,
`:583-593`, `:678-685`) », et un test figeait qu'un four déchargé **compte** dans
`getMaxUsableFurnaces`. C'est faux : ces scans lisent tous
`world.getBlockEntity(pos)` puis `if (entity instanceof FurnaceBlockEntity …)`
(`:152-153`, `:513-514`, `:535-536`, `:555-556`, `:585-586`, `:680-681`) ; `getBlockEntity`
rend `null` dès que le chunk n'est pas chargé, donc l'`instanceof` échoue et le four n'est
ni lu ni compté.

La preuve est **dans le dépôt Java lui-même** : `InventoryUtils.hasBuildingEnoughElseCount`
(`:782-805`) appelle `WorldUtil.isBlockLoaded(world, pos)` (`:789`) **avant** de lire
`getBlockEntity` (`:791`) — le code considère donc une entité de chunk déchargé comme
illisible. Et `areFurnacesLoaded` (`:631-641`) serait du code mort si les chunks de la hutte
étaient toujours chargés.

**Corrigé** — `max_usable_furnaces`, `extended_count`, `output_target`, `without_fuel`,
`empty_with_fuel` filtrent `Furnace::loaded` ; `chosen_furnace` (donc les quatre états) rend
`None` pour un four déchargé, ce qui est la branche « ce n'est plus un four » de
`:206`/`:234`/`:292`/`:382`. `unrelated_target` le faisait déjà (`Forget`).
**Tests** : `no_scan_reads_a_furnace_in_an_unloaded_chunk` (les cinq scans + le retournement
en deux directions), `an_unloaded_furnace_is_gone_for_the_four_furnace_states` ; deux
attentes fausses ont été **retournées** (« un four déchargé avec du carburant compte »
→ 0 ; « `without_fuel` rend une position déchargée » → `None`), en citant `:680-681` et
`:535-536`. Contrôle croisé : `ai_work_01/furnace.rs:34-78` filtre `.loaded()` sur les
**mêmes** lignes Java.

### C7 — le vidage repartait 4× trop tôt

**Java** — la cible : `new AITarget(INVENTORY_FULL, this::dumpInventory, 20)`
(`AIB:226`). La valeur de retour, elle, est `afterDump()` (`AIB:1213-1222`) → `IDLE`.
**Port avant** — `Transition::goto(…, STANDARD_DELAY /* 5 */)` citant `:1213-1222`, qui ne
porte pas ce nombre.
**Après** — `TICKS_SECOND`, citation `:226, :1213-1222`.
Test : `the_dump_target_waits_one_second_and_not_the_standard_delay`.

### C8 — la sortie de cueillette repartait 4× trop tôt

**Java** — `new AITarget(GATHERING_REQUIRED_MATERIALS, this::getNeededItem, TICKS_SECOND)`
(`AIB:242`) ; c'est `getNeededItem` qui rend `getStateAfterPickUp()` (`:315`).
**Port avant** — `STANDARD_DELAY` en citant `AIC:436-439` (la valeur de retour).
**Après** — `TICKS_SECOND`, citation `:242, :315 · AIC:436-439`.
Test : `the_pickup_target_waits_one_second_and_not_the_standard_delay`.

Note : `ai_build/crafter.rs:911-929` porte les mêmes deux cibles avec un rythme de **1**
(encore plus loin du Java). Hors de mon dossier, non touché ; à aligner sur 20 (§ 9).

### C9 — `:477` lit la liste **brute**, pas la liste active

**Java** — deux listes différentes dans la même méthode :

```java
:455  final List<ItemStack> possibleFuels = getAllowedFuel();      // liste brute
:477  if (hasBuildingEnoughElseCount(building, isCorrectFuel(possibleFuels), 1) > 1
        || hasItemInItemHandler(worker.getInventoryCitizen(), isCorrectFuel(possibleFuels)))
```

alors que `checkFurnaceFuel` (`:105`) et `addFuelToFurnace` (`:180`) appellent
`getActivePossibleFuels()` — qui retire l'entrée et la sortie de la recette (`:715-719`).
Les deux listes ne coïncident donc pas dès qu'un joueur a déclaré comme carburant l'entrée
ou la sortie de sa recette courante.

**Port avant** — deux faits (`fuel_in_inventory`, `fuel_in_building`) pour quatre lectures :
impossible d'être fidèle aux quatre. `RAPPORT_RELECTURE.md` § 4.6 documentait d'ailleurs
`fuel_in_inventory` comme la liste **active**, ce qui rendait `:477` faux.
**Après** — deux faits de plus, `raw_fuel_in_inventory` / `raw_fuel_in_building`
(`facts.rs:217-220`), utilisés au seul `:477` ; `smelter.rs:270-272`.
Test : `the_spare_fuel_check_reads_the_raw_fuel_list`, qui pinte les deux directions
(brute non vide + active vide → `ADD_FUEL_TO_FURNACE` ; active non vide + brute vide → pas
de `ADD_FUEL_TO_FURNACE`).

---

## 5. Absences (catégorie b) — signalées, non écrites

| # | Java | Ce que fait Java | Ce que fait le port |
| ---: | --- | --- | --- |
| b1 | `AIB:497-517` (`waitingForSomething`) | tant que `delay > 0`, **aucun** code d'IA ne tourne ; `delay -= getTickRate()` à chaque tick | `memory.delay` est écrit deux fois (`:446` = 5, `:489` = 20) et **personne ne le lit** : le citoyen réessaie immédiatement. Le fait est là, son consommateur manque ; c'est le symétrique du `needsCurrently` d'`ai_work_02` |
| b2 | `AIC:697-718` + `AIRS:271`,`:314` | à la fin du vidage, les sorties secondaires partent en `Delivery` vers le meilleur entrepôt | `memory.secondary_outputs` accumule les items et n'est jamais livré (pas d'action pour ça) |
| b3 | `AIB:1145-1206` (`dumpInventory`, `:1191`) | vide **un** slot par appel et rend `INVENTORY_FULL` pour continuer | un `goto` instantané `INVENTORY_FULL → IDLE` (rythme corrigé en C7) |
| b4 | `AIRS:444`, `:460`, `:717` | trois interactions joueur (`BAKER_HAS_NO_FURNACES`, `FURNACE_USER_NO_FUEL` ×2) | remplacées par des refus nommés — `MANQUANT.md` § 6 |
| b5 | `AIC:595`, `AIRS:257` | `addDelivery` sur la requête courante | aucune action : `craft_counter` bouge, la livraison n'est pas modélisée |
| b6 | `AIRS:248`, `:309` | n'agit que si `extractFromFurnaceSlot` rend `true` | suppose l'extraction réussie (le port ne déplace pas d'items : `MANQUANT.md` § 4) |
| b7 | `AIRS:384-387`, `:621-622`, `:758` | remplit la main, crédite xp et statistique | aucun équivalent (mêmes raisons) |

Aucune n'a été écrite : la mission demande de corriger les **fausses règles certaines**,
pas de combler les manques, et b1/b3 demandent une décision de conception (le `delay` se
consomme dans `TradeAi::tick`, avant la machine) qui dépasse une correction de règle.

---

## 6. Valeurs non vérifiables / non observables (catégorie c)

| # | Objet | Pourquoi |
| ---: | --- | --- |
| c1 | `Memory::has_delayed` | `AIB:126` le déclare, `:1441-1451` (`hasNotDelayed`) l'écrit — mais aucune des trois classes de ce lot n'appelle `hasNotDelayed` (grep sur `AIRS`/`AIC` : zéro). Champ inerte : ni lu ni écrit, il ne peut rien casser et ne prouve rien |
| c2 | `TradeRefusal::NotAtFurnace` | jamais émis : Java répond `getState()` (`:200`, `:304`, `:369`) et le port `Decision::stay()`, sans raison nommée. Variante morte (inoffensive) |
| c3 | `TradeAction::HitFurnace` | jamais émis. **Vérifié** : `AIRS:381` met `furnacePos = null`, `:412` passe cette position à `CitizenItemUtils.hitBlockWithToolInHand`, dont la première instruction est `if (blockPos == null) return;` (`CitizenItemUtils.java:135-141`). Code mort côté Java ; le port le dit au lieu de l'émettre |
| c4 | cible `checkExpectedBuildingClass` (`IDLE`, rythme 1) | Java n'enregistre **aucune** cible quand la hutte est mauvaise (`AIB:191-197` : `building = null; setJob(null); return;`) : la comparaison avec un état « qui tient `IDLE` » n'a pas d'original. Modélisation déclarée (`mod.rs:322-330`) |
| c5 | `fill_up` remet `furnace_pos` à `None` avant `:350` et `:364` | Java ne le fait pas à ces deux lignes. **Non observable** : `:465`, `:471`, `:479` et `:493` réassignent toujours `furnacePos` avant le prochain `FILL_UP_FURNACES`, donc la valeur morte est écrasée. Laissé tel quel pour ne pas ajouter de risque |
| c6 | `add_fuel` remet `furnace_pos` à `None` sur la branche `GATHERING` | Java ne le fait qu'à `:189` (branche « personne n'en a »). Même argument que c5 |
| c7 | `Skills::slot` → `unwrap_or(0)` | une compétence absente de `Skill::ALL` tomberait sur l'indice 0 sans le dire. Inatteignable aujourd'hui (les onze y sont, testé) ; c'est un défaut de forme, pas une règle |
| c8 | les 11 lignes d'`AIWorkerState` | vérifiées par grep, mais l'ordre de déclaration de l'énumération Java n'est pas répliqué (il ne l'est pas non plus par `crate::ai`) : sans effet, aucun code Java ne lit `ordinal()` ici |

---

## 7. Le build rouge : ce que je tranche, et sur quelle ligne

Verdict de l'orchestrateur : `6473 passed; 1 failed` —
`ai_work_03::tests::the_output_wins_over_the_unrelated_input_and_fuel_comes_after_both`
(`tests.rs:448`), `left: Some(Base(StartWorking))`, `right: Some(AddFuelToFurnace)`.

**La ligne qui tranche est `AIRS:477`, avec la définition de son argument à `AIRS:455` :**

```java
455: final List<ItemStack> possibleFuels = getAllowedFuel();
...
477: if (InventoryUtils.hasBuildingEnoughElseCount(building, isCorrectFuel(possibleFuels), 1) > 1
      || InventoryUtils.hasItemInItemHandler(worker.getInventoryCitizen(), isCorrectFuel(possibleFuels)))
479:     furnacePos = getFurnaceWithoutFuel();
482:     return ADD_FUEL_TO_FURNACE;
```

Dans la scène du test, la liste de carburant est `[coal]`, la recette est sable → verre et
la hutte porte 4 charbons : `getAllowedFuel()` rend `[coal]`, `getActivePossibleFuels()`
rend **aussi** `[coal]` (ni le sable ni le verre n'y figurent), donc `:477` est vrai par son
premier terme (`> 1`), `getFurnaceWithoutFuel` (`:531-542`) trouve le four froid au
carburant vide, et Java rend `ADD_FUEL_TO_FURNACE`. **L'attente du test est juste ; c'est
mon ajout de faits qui était incomplet** : le test ne remplissait que la paire « liste
active », alors que `:477` lit la paire « liste brute ». Je n'ai pas touché l'assertion :
j'ai ajouté les deux faits que l'appelant doit fournir, avec le commentaire qui dit que les
deux listes coïncident dans cette scène (`tests.rs:426-434`).

Conséquence de méthode : le dédoublement des faits (C9) impose à l'appelant de remplir
**quatre** champs au lieu de deux. C'est le prix de la fidélité à `:455`/`:477` contre
`:105`/`:180` ; il est documenté dans `facts.rs` à l'endroit des quatre champs, et
`a_fuel_request_can_be_asked_with_an_empty_list`, `a_saturated_set_of_furnaces_waits_a_second`
et `the_fuel_request_is_…` n'ont pas eu besoin d'être touchés (ils passent par la liste
active ou restent sur les valeurs par défaut).

---

## 8. Ce que je n'ai pas pu vérifier

1. **Aucune compilation de ma part** (consigne), donc : le code est prêt, pas prouvé
   compilable par moi. Le verdict de l'orchestrateur (`6473 passed`, 1 échec dont je rends
   compte au § 7) couvre tout le reste du module.
2. **Le comportement de `world.getBlockEntity` sur un chunk de colonie force-chargé** n'est
   pas mesuré sur un serveur vivant. Ce que je peux affirmer : `InventoryUtils.java:789-791`
   prend la précaution `isBlockLoaded` avant de lire une entité, et `areFurnacesLoaded`
   (`AIRS:631-641`) existe — deux faits internes au dépôt qui n'ont de sens que si un chunk
   de hutte peut être déchargé.
3. **`Skill.java`** n'a pas été rouvert dans cette passe : les onze compétences et leur
   ordre sont déjà portés par `crate::jobs::Skill::ALL`, testé là-bas, et ce module ne fait
   que les adresser par identité.
4. **`FurnaceBlockEntity`, `AITarget`, `AIEventTarget`, `TickRateStateMachine`** : lus à
   travers ce que `crate::ai` en a déjà documenté, pas rouverts dans le jar vanilla (ils ne
   sont pas dans le clone MineColonies).

---

## 9. Hors dossier, à faire par quelqu'un qui y a droit

| # | Où | Quoi | Java |
| ---: | --- | --- | --- |
| 1 | `src/ai_build/crafter.rs:911-929` | les deux mêmes cibles sont enregistrées avec un rythme de **1** au lieu de 20 | `AIB:226`, `:242` |
| 2 | `src/ai_build/crafter.rs:845-853` | les trois branches `RecipeFailed` / `ToolBroke` / `Finalized` ne font pas `resetValues` ni ne lâchent la recette — `ai_work_03` le fait (voir `mod.rs:430-458`) | `AIC:582-589`, `:620-628`, `:636-646` |
| 3 | `src/ai_work_01/` (boulanger, mêmes lignes Java) | `retrieveProduct`/`retrieveUnrelated`/`addFuel`/`fillUp` : vérifier les quatre mêmes trappes (C1-C5) | `AIRS:235-239`, `:293-300`, `:193-196`, `:348-351`, `:360-365` |
| 4 | `crate::ai::state::Machine` | rien à faire : `set_current_delay` (`TickRateStateMachine.setCurrentDelay`) existe déjà, c'est le consommateur manquant de b1 qui manque | `AIB:497-517` |

---

## 10. Fichiers touchés

| Fichier | Nature |
| --- | --- |
| `src/ai_work_03/furnace.rs` | C6 (5 scans) + `has_spare_fuel` renommé sur ses paramètres + note de tête + 1 test ajouté, 2 attentes retournées |
| `src/ai_work_03/smelter.rs` | C1, C2, C3, C4, C5, `chosen_furnace` (C6), `:477` (C9), doc de `retrieve_product` / `retrieve_unrelated` / `add_fuel` |
| `src/ai_work_03/facts.rs` | C9 : `raw_fuel_in_inventory`, `raw_fuel_in_building` + doc des deux faits actifs |
| `src/ai_work_03/mod.rs` | C7, C8 (rythmes 20 au lieu de 5, citations `AIB:226` / `:242`) |
| `src/ai_work_03/state.rs` | doc + ligne de `AllFurnacesBusy` (deux sites Java) |
| `src/ai_work_03/tests.rs` | 6 tests ajoutés, 3 tests étendus, 1 mise en place complétée (§ 7) |
| `src/ai_work_03/RAPPORT_AUDIT.md` | ce rapport |

Rien d'autre n'a été écrit : ni `lib.rs`, ni `Cargo.toml`, ni un autre module, ni `data/`,
ni `assets/`. Aucun `cargo`, aucun `git add`, aucun commit de ma part.
