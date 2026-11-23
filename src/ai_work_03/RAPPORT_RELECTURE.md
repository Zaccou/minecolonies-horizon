# RAPPORT DE RELECTURE — `ai_work_03` contre le Java

Relecture de fidélité, pas un portage neuf : je n'ai ajouté aucune règle, j'ai vérifié
celles qui existent et corrigé celles qu'une ligne Java contredit.

`RAPPORT.md` (à côté) est le rapport de **construction** du module et garde la trace du
premier vert ; ce fichier-ci est la **relecture** et ne le remplace pas.

## 0. À lire avant le diff : deux prémisses du brief

**0.1 « les métiers de `ai_work_03` : `furnace.rs`, `smelter.rs` » — non.** Ce ne sont pas
deux métiers, ce sont deux couches :

| Fichier | Ce qu'il est | Java |
| --- | --- | --- |
| `facts.rs`, `state.rs`, `mod.rs` | la table de **trois** métiers : bûcheron, souffleur de verre, mécanicien | `EntityAIWorkFletcher`, `EntityAIWorkGlassblower`, `EntityAIWorkMechanic` |
| `furnace.rs` | la couche four de `AbstractEntityAIRequestSmelter` (scans + arithmétique), partagée par cinq métiers | `AbstractEntityAIRequestSmelter.java` |
| `smelter.rs` | les décisions de la même classe (les quatre états, `executeCraftingAction`) | `AbstractEntityAIRequestSmelter.java` |

Et les trois fichiers Java que le nom du dossier annonce (`core/entity/ai/workers/crafting/EntityAIWork{Fletcher,Glassblower,Mechanic}.java`)
font **27, 28 et 28 lignes** dont le seul code est `getExpectedBuildingClass()` — vérifié,
pas supposé. Tout ce qui décide est dans `AbstractEntityAICrafting` (785 lignes) et
`AbstractEntityAIRequestSmelter` (760 lignes). J'ai donc relu contre ces deux classes.

**0.2 Une énumération a changé de forme, et il faut le savoir.**
`TradeAction::Accelerate { at, ticks }` devient `TradeAction::AccelerateFurnaces { furnaces: Vec<Pos>, ticks }`
(raison : §3.6). `TradeAction` vit dans `state.rs`, **dans ce dossier**, et `grep` sur tout
`src/` confirme qu'aucun autre module ne le nomme (`ai_work_05/crafting_shop.rs:42` le cite
dans un commentaire seulement). Aucun `match` exhaustif d'un autre agent ne cassera — mais
si un module s'y raccorde plus tard, c'est ce variant qu'il faut lire.

Je n'ai ajouté **aucun** variant à une énumération partagée (`TradeState`, `TradeRefusal`,
`TradeAction` restent à 11 / 13 / 10 variants, à un renommage près).

## 1. Méthode

Pour chaque règle, dans cet ordre :

1. ouvrir le `fichier.java:ligne` que le Rust cite **en commentaire**, et lire le Java à
   cette ligne (jamais recopier la référence sans l'ouvrir) ;
2. re-dériver la règle depuis le Java seul : la borne, l'ordre des branches, la constante,
   le cas vide ;
3. comparer avec le Rust, et ne corriger que ce qu'une ligne Java contredit.

Contrôle croisé : `src/ai_work_01` (boulanger), `src/ai_work_02` (cuisinier + teinturier)
et `src/ai_work_04` (fonte) portent **la même famille** : `AbstractEntityAIRequestSmelter`
a exactement cinq sous-classes — Baker (`EntityAIWorkBaker.java:25`), StoneSmeltery
(`:10`), Glassblower (`:11`), Chef (`EntityAIWorkChef.java:14`), Dyer
(`EntityAIWorkDyer.java:10`) — et `AbstractEntityAIUsesFurnace` deux autres (Cook, Smelter).
Deux implémentations indépendantes de la même méthode tranchent un doute. Ça a servi deux
fois — voir §3.1 et §3.2.

Sources ouvertes, comptées :

- `core/entity/ai/workers/crafting/AbstractEntityAIRequestSmelter.java` (760 l., en entier)
- `core/entity/ai/workers/crafting/AbstractEntityAICrafting.java` (785 l., `:60-100`,
  `:140-469`, `:470-785`)
- `core/entity/ai/workers/AbstractEntityAIBasic.java` : `:185-205`, `:318-330`,
  `:397-400`, `:420-432`, `:440-470`, `:1195-1235`, `:1910-1935`
- les trois `EntityAIWork{...}.java` (27/28/28 l.)
- `api/util/constant/Constants.java:19-24`, `:110-135` ; `api/util/ItemStackUtils.java:245-248`, `:743-747`
- `api/util/InventoryUtils.java:780-806`
- `api/entity/ai/statemachine/states/AIWorkerState.java` (11 lignes d'état vérifiées)
- `core/colony/buildings/modules/BuildingModules.java:300-340`, `CraftingWorkerBuildingModule.java:1-62`
- `core/util/citizenutils/CitizenItemUtils.java:128-145` ; `api/entity/citizen/Skill.java:1-160`

## 2. Tableau de fidélité

Ligne Rust = après correction. `AIRS` = `AbstractEntityAIRequestSmelter.java`,
`AIC` = `AbstractEntityAICrafting.java`, `AIB` = `AbstractEntityAIBasic.java`.

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 1 | `facts.rs:32-39` slots + `STACKSIZE` | `Constants.java:118`, `:123`, `:128`, `:23` | fidèle |
| 2 | `facts.rs:123-133` `Furnace::slot` | `ItemStackUtils.java:245-248`, `AIRS:235`,`:516-519`,`:559` | **divergent-corrigé** (§3.3) |
| 3 | `facts.rs:147-151` `is_burning` | `AIRS:659` | fidèle |
| 4 | `facts.rs:154-157` `has_fuel_and_no_smeltable` | `ItemStackUtils.java:743-747` | fidèle |
| 5 | `facts.rs:170-215` `SmelterFacts` | `AIRS:124`,`:698`,`:147`,`:339`,`:253`,`:107-109`,`:341-342`,`:109` | fidèle (doc `fuel_in_building` précisée) |
| 6 | `facts.rs:272-280` `expected_building_java` | `EntityAIWorkFletcher.java:22-26`, `…Glassblower:23-27`, `…Mechanic:23-27` | **divergent-corrigé** (lignes, §3.9) |
| 7 | `facts.rs:303-311` `craft_speed_skill` | `BuildingModules.java:304-309`, `:317-323`, `:333` | fidèle (3 valeurs exactes) |
| 8 | `facts.rs:320-326` `craft_speed_java` | `BuildingModules.java:308`, `:322`, `:333` | **divergent-corrigé** (§3.9) |
| 9 | `facts.rs:327-336` `recipe_improvement_skill` | `BuildingModules.java:309`, `:323`, `:333` + `CraftingWorkerBuildingModule.java:42` | **divergent-corrigé** (§3.9) |
| 10 | `facts.rs:445-470` `Memory` | `AIRS:61`, `AIB:121`,`:126`,`:397-400`, `AIRS:271`,`:314`, `AIC:697-718` | **divergent-corrigé** (doc `secondary_outputs`, §3.7) |
| 11 | `furnace.rs:63-67` `are_all_loaded` | `AIRS:631-641` | fidèle |
| 12 | `furnace.rs:69-77` `count_of_burning` | `AIRS:648-667` (`:654` chargé, `:659` allumé+entrée) | fidèle |
| 13 | `furnace.rs:83-92` `max_usable_furnaces` | `AIRS:673-688` (`:675` primaire, `:678-685` carburant) | fidèle |
| 14 | `furnace.rs:98-102` `acceleration_ticks` | `AIRS:122` | fidèle |
| 15 | `furnace.rs:109-131` `extended_count` | `AIRS:145-172`, surtout `:157-164` | **divergent-corrigé** (§3.1) |
| 16 | `furnace.rs:135-156` `output_target` | `AIRS:551-575` (`:556`,`:562`,`:568`) | fidèle |
| 17 | `furnace.rs:159-181` `unrelated_target` | `AIRS:581-602` (`:588-593`, `:595-599`) | partiel (§4.3) |
| 18 | `furnace.rs:181-187` `without_fuel` | `AIRS:531-542` | fidèle |
| 19 | `furnace.rs:189-197` `empty_with_fuel` | `AIRS:508-525` | fidèle |
| 20 | `furnace.rs:206-222` `fill_split` | `AIRS:378`, `:391-409` | fidèle (3 branches, reste en tête) |
| 21 | `furnace.rs:223-230` requête de carburant | `AIRS:111` | fidèle |
| 22 | `furnace.rs:233-238` `is_correct_fuel` | `AIRS:734-738` | fidèle |
| 23 | `furnace.rs:244-259` `active_fuels` | `AIRS:710-733` (`:717`, `:724`, `:726`) | fidèle pour la liste ; l'interaction `:717` est **absente** (§4.2) |
| 24 | `furnace.rs:263-270` `has_spare_fuel`, `more_burning_than_usable` | `AIRS:477`, `:362` | fidèle (`> 1` n'est pas une coquille, §4.1) |
| 25 | `smelter.rs:81-102` `check_furnace_fuel` | `AIRS:103-115` | fidèle (requête à liste vide comprise) ; interaction `:717` absente |
| 26 | `smelter.rs:115-132` `accelerate_furnaces` | `AIRS:120-142` (`:124`,`:126`,`:131-137`) | **divergent-corrigé** (§3.6) |
| 27 | `smelter.rs:139-146` `check_for_left_overs` | `AIRS:89-98` | fidèle |
| 28 | `smelter.rs:207-288` `execute_crafting_action` | `AIRS:427-500` | fidèle (les onze sorties, dans l'ordre) |
| 29 | `smelter.rs:297-341` `retrieve_product` | `AIRS:227-277` | **divergent-corrigé** (§3.3, §3.7) |
| 30 | `smelter.rs:348-380` `retrieve_unrelated` | `AIRS:285-320` | **divergent-corrigé** (§3.3, §3.7) |
| 31 | `smelter.rs:391-478` `fill_up` | `AIRS:327-424` | **divergent-corrigé ×2** (§3.2, §3.4) |
| 32 | `smelter.rs:486-546` `add_fuel` | `AIRS:178-219` | partiel (§4.4 : `needsCurrently` est un prédicat) |
| 33 | `smelter.rs:558-624` `register` (7 cibles) | `AIRS:71-82` (rythmes 200/20/200/20/20/20/20) | fidèle |
| 34 | `mod.rs:120-127` `actions_until_dumping` | `AIC:724-727` (`:726`) | fidèle |
| 35 | `mod.rs:134-136` `after_dump_pickup_allowed` | `AIC:741-744` (`:743`) | fidèle |
| 36 | `mod.rs:146-148` `state_after_pickup` | `AIC:435-439` + `AIB:323-326` | **divergent-corrigé** (commentaire faux, §3.8) |
| 37 | `mod.rs:152-154` `can_go_idle` | `AIB:1921-1924` (`:1923`) | fidèle |
| 38 | `mod.rs:172-180` coups et ticks | `AIC:734-738` → `ai_build::work_time` | fidèle (délégué, formule vérifiée) |
| 39 | `mod.rs:416-421` `reset_values` | `AIC:668-677` | **nouveau, divergent-corrigé** (§3.5) |
| 40 | `mod.rs:430-458` `execute_base` | `AIC:579-637` (`:582-589`, `:609-618`, `:620-628`, `:631-632`) | **divergent-corrigé** (§3.5) |
| 41 | `mod.rs:321-397` `register_crafting` | `AIC:160-170`, `:436-439`, `AIB:1213-1222` | fidèle |
| 42 | `state.rs:43-123` les 11 états | `AIWorkerState.java:15`,`:23`,`:31`,`:305`,`:310`,`:315`,`:320`,`:330`,`:518`,`:523`,`:528` | fidèle (11 lignes exactes) |
| 43 | `state.rs:139-215` les 13 refus | `AIRS:439-448` … `:348-351` | **divergent-corrigé** pour `NoSmeltableForTheHut` (§3.10) |
| 44 | `state.rs:232-343` les 10 actions | `AIRS:198`,`:248`,`:309`,`:210-212`,`:413-418`,`:111`,`:355-357`,`:124-140`,`:597`,`:412` | **divergent-corrigé** pour l'accélération (§3.6) |
| 45 | `smelter.rs:547-555` `finalize` | `AIC:636-646` (`:638`,`:639`,`:645`) | **divergent-corrigé** (§3.5) |
| 46 | `smelter.rs` note « `:412` est mort » | `AIRS:381`, `:412` + `CitizenItemUtils.java:135-141` | fidèle — **trouvaille confirmée** (§4.5) |

## 3. Corrections, avant / après

### 3.1 `getExtendedCount` : un `else if`, pas une somme (`AIRS:157-164`)

**Java** — `AIRS:155-164` :

```java
final ItemStack outputSlot = furnaceBlockEntity.getItem(SMELTABLE_SLOT);
final ItemStack resultSlot = furnaceBlockEntity.getItem(RESULT_SLOT);
if (ItemStackUtils.compareItemStacksIgnoreStackSize(stack, outputSlot)) { count += outputSlot.getCount(); }
else if (ItemStackUtils.compareItemStacksIgnoreStackSize(stack, resultSlot)) { count += resultSlot.getCount(); }
```

**Avant** — `furnace.rs::extended_count` additionnait les deux slots, et le commentaire
affirmait que « un four dont l'entrée et la sortie portent la même clé est compté deux
fois, ce qui est le comportement voulu ». C'est faux : le `else if` de `:161` empêche
exactement ça.

**Après** :

```rust
// `:157-160` — the input slot wins.
if let Some(stack) = furnace.slot(SMELTABLE_SLOT).filter(|stack| &stack.key == key) { return stack.count; }
// `:161-164` — the result slot is read only because the input did not match.
if let Some(stack) = furnace.slot(RESULT_SLOT).filter(|stack| &stack.key == key) { return stack.count; }
0
```

Effet réel : `fillUpFurnace` lit ce compte deux fois (`:344` entrée, `:345` sortie) pour
calculer `pending` (`:348`) et `targetCount` (`:346`). Compter deux fois poussait
`pending` vers le bas et **faisait croire la tâche couverte avant l'heure**
(`AlreadySmelting`) dès qu'un four portait la même clé en entrée et en sortie.

**Le test qui figeait l'erreur est corrigé** et cite la ligne, comme demandé :
`the_extended_count_adds_the_input_and_the_result_slots` (qui asserait 7 = 5 + 2)
devient `the_extended_count_reads_the_input_first_and_the_result_only_as_a_fallback`
(5, puis 2 quand l'entrée ne correspond pas, puis 5 sur deux fours).

### 3.2 `fillUpFurnace` ne refuse pas pour « tous les fours brûlent » quand la main est vide (`AIRS:353-358`)

**Java** — l'ordre est : `:348-351` (déjà couvert) → `:353-358` (pas d'entrée en
inventaire : `needsCurrently` + `GATHERING_REQUIRED_MATERIALS`) → **puis seulement**
`:360-365` (compte des fours qui brûlent).

**Avant** — la branche « pas d'entrée en inventaire » calculait `burning` /
`maxFurnaces` et pouvait rendre `START_WORKING` avec `AllFurnacesBusy` : un métier sans
entrée en main **cessait d'aller en chercher** dès que ses fours étaient pleins.

**Après** — la branche rend inconditionnellement `GatheringRequiredMaterials` :

```rust
scene.memory.furnace_pos = None; // `:356`
let decision = Decision::go_after(base(CraftState::GatheringRequiredMaterials), // `:357`
                                  TradeRefusal::NoSmeltableForTheHut);
```

Contrôle croisé : `ai_work_01/furnace.rs:364-373` (le boulanger, même classe Java) place
bien `Fill::Gather` **avant** `count_of_burning`. Deux implémentations, un seul ordre
correct.

### 3.3 Un stack de quantité nulle est un slot vide (`ItemStackUtils.java:245-248`)

**Java** — `isEmpty(stack)` répond sur `stack.isEmpty()`, vrai dès que `count <= 0`. Le
port modélisait l'absence par `Option::None` et traitait donc `Some(count: 0)` comme un
slot **plein** dans `isEmpty(getItem(RESULT_SLOT))` (`AIRS:235`), `getEmptyFurnaceWithFuel`
(`:516-519`), `getFurnaceToRetrieveOutputFrom` (`:559`), `hasFuelInFurnaceAndNoSmeltable`
(`ItemStackUtils.java:745-746`).

**Après** — `Furnace::slot` filtre `count > 0`, et les deux lectures qui allaient chercher
le champ en direct (`four.result.clone()`, `four.smeltable.clone()`) passent par `slot()`.
Un seul endroit décide de la vacuité, et c'est celui que `is_empty`, `count`, `is_burning`
et `has_fuel_and_no_smeltable` consultent déjà. Test ajouté :
`a_stack_of_zero_items_is_an_empty_slot`.

### 3.4 Un four disparu en `FILL_UP_FURNACES` mène à `CRAFT`, pas à une boucle (`AIRS:380-382`, `:423`)

**Java** — `:380` relit le block entity, `:381` remet `furnacePos` à `null`, et si ce n'est
plus un four, le bloc de transfert est sauté **et la méthode rend `CRAFT`** (`:423`).

**Avant** — `chosen_furnace` rendait `None` → `Decision::refuse(FurnaceGone)`, c'est-à-dire
`next = None` → auto-transition sur `FILL_UP_FURNACES`. La machine restait coincée dans cet
état à chaque tick, sans jamais revenir à `CRAFT` : une trappe.

**Après** — `Decision::go_after(base(CraftState::Craft), TradeRefusal::FurnaceGone)`, qui
garde le refus nommé (pour l'appelant) et suit l'état de Java.

### 3.5 `resetValues` sur les trois sorties qui abandonnent la tâche (`AIC:582-589`, `:620-628`, `:636-646`)

**Java** — trois chemins remettent les compteurs à zéro, et deux d'entre eux lâchent
`currentRequest` :

| Java | ce qu'il fait |
| --- | --- |
| `:584-588` (`fullfillRecipeAndCopy == null`) | `currentRequest = null` (`:584`), `finishRequest(false)`, `resetValues()` (`:587`), `START_WORKING` |
| `:623-627` (outil cassé) | `currentRequest = null` (`:623`), `resetValues()` (`:626`), `START_WORKING` |
| `:638-645` (`finalizeCraftingTask`) | `currentRecipeStorage = null` (`:638`), `resetValues()` (`:639`), `INVENTORY_FULL` (`:645`) — `currentRequest` **gardé** (`:641` le relit) |

`resetValues` (`:668-677`) : `maxCraftingCount = 0` (`:670`), `progress = 0` (`:671`),
`craftCounter = 0` (`:672`), mains vidées (`:673-674`), `dumped = false` (`:675`).

**Avant** — seul `Finalized` remettait trois compteurs, `RecipeFailed` et `ToolBroke`
repartaient en `START_WORKING` avec les compteurs en place, et aucun des trois ne lâchait la
recette. Le dernier citait `:676` pour `dumped = false`, qui est le `}` de la méthode.

**Après** — un seul `reset_values` (`mod.rs:416-421`, cité `:670`/`:671`/`:672`/`:675`) et :

```rust
Execution::RecipeFailed => { has_request = false; /* :584 */ reset_values(..); /* :587 */ StartWorking }   // :588
Execution::Finalized   => { has_recipe  = false; /* :638 */ reset_values(..); /* :639 */ InventoryFull }   // :645
Execution::ToolBroke   => { has_request = false; /* :623 */ reset_values(..); /* :626 */ StartWorking }    // :627
Execution::Again       => { progress = 0; /* :631 */ GetRecipe }                                          // :632
```

C'est une correction de **divergence avec `crate::ai_build::crafter`**, qui ne fait pas ces
remises à zéro (`ai_build/crafter.rs:845-853`) : je n'y touche pas (hors dossier), mais le
comportement des deux machines n'est plus le même sur ces trois branches, et
`the_trade_table_answers_like_the_crafter` ne couvre pas ces branches (ses faits par défaut
n'ont ni `recipe_failed` ni `tool_broke` ni de finalisation).

Effet visible : sans `has_recipe = false`, la machine gardait une recette morte et pouvait
re-entrer dans le chemin four au tick suivant.

### 3.6 `accelerateFurnaces` accélère **tous** les fours, en une passe (`AIRS:124-140`)

**Java** — une boucle sur la liste de la hutte : `isBlockLoaded` (`:126`), puis, si c'est un
`FurnaceBlockEntity`, `accelerationTicks` appels à `serverTick` **tant que** `isLit()`
(`:131-137`). Tous les fours allumés y passent.

**Avant** — `accelerate_furnaces` rendait un `Vec<TradeAction>` (juste), mais la câblure de
la machine ne poussait que `.into_iter().next()` : avec deux fours allumés, le second
n'était **jamais** accéléré par la machine (`Scene.action` est un `Option`).

**Après** — l'action porte la liste : `TradeAction::AccelerateFurnaces { furnaces: Vec<Pos>, ticks }`
(`state.rs:291-301`), `accelerate_furnaces` rend `Option<TradeAction>`, et le test vérifie
deux fours allumés → deux positions dans l'action, plus le cas « un déchargé est sauté ».

### 3.7 `getSecondaryOutputs().addTo(…, stack.getCount())` compte des **items** (`AIRS:271`, `:314`)

**Java** — `:271` `job.getSecondaryOutputs().addTo(new ItemStorage(stack), stack.getCount())` ;
`:314` la même chose. La valeur ajoutée est la **quantité**, pas le nombre d'événements.

**Avant** — `scene.memory.secondary_outputs += 1` (un par stack), et la doc disait
« combien de stacks ».

**Après** — `+= result.count` / `+= input.count`, doc et tests alignés (3 pour une brique
de 3, 2 pour un cobble de 2). Reste partiel : Java garde une **clé par item**
(`ItemStorage`) que le port n'a pas ; le scalaire est le total, ce qui suffit à un
diagnostic mais pas à la livraison de `afterDump` (`AIC:697-718`).

### 3.8 `getStateAfterPickUp` : le commentaire contredisait le Java (`AIB:323-326`)

**Avant** — « revient à `START_WORKING` — et non à `IDLE` comme la classe de base
(`AbstractEntityAIBasic.java:325`) ».

**Java** — `AIB:323-326` :

```java
public IAIState getStateAfterPickUp() { return START_WORKING; }   // :325
```

La classe de base rend **déjà** `START_WORKING` ; `AIC:435-439` ne change rien, elle fige
l'état pour ses descendants. La règle du port était bonne, sa justification était fausse —
corrigé dans `mod.rs:146-152` et dans le commentaire du test `a_pickup_hands_back_to_start_working`.

### 3.9 Références de lignes fausses (aucune règle changée)

| Ce qui est cité | Avant | Java réel |
| --- | --- | --- |
| vitesse de fabrication, bûcheron | `BuildingModules.java:306` | `:308` |
| vitesse de fabrication, souffleur | `BuildingModules.java:320` | `:322` |
| amélioration, bûcheron | `BuildingModules.java:307` | `:309` |
| amélioration, souffleur | `BuildingModules.java:321` | `:323` |
| amélioration, mécanicien | `BuildingModules.java:334` | `:333` (constructeur à 5 arguments, une seule ligne) |
| `getExpectedBuildingClass`, bûcheron | `EntityAIWorkFletcher.java:21-25` | `:22-26` |
| idem, souffleur | `EntityAIWorkGlassblower.java:24-28` | `:23-27` |
| idem, mécanicien | `EntityAIWorkMechanic.java:24-28` | `:23-27` |
| déclaration de classe, bûcheron | `EntityAIWorkFletcher.java:11` | `:10` (les deux autres sont bien à `:11`) |
| `return INVENTORY_FULL` | `AIC:646` | `:645` (`:646` est le `}`) |
| `dumped = false` | `AIC:676` | `:675` |
| `return START_WORKING`, outil cassé | `AIC:628` | `:627` |
| `setProgress(0)` / `return GET_RECIPE` | `AIC:635`, `:636` | `:631`, `:632` |

Les **valeurs** de compétences, elles, étaient justes et je les ai vérifiées ligne par
ligne : bûcheron (Dexterity, Creativity) → vitesse `Creativity`, amélioration `Dexterity` ;
souffleur (Creativity, Focus) → vitesse `Focus`, amélioration `Creativity` ; mécanicien
(Knowledge, Agility) → vitesse `Knowledge`, amélioration `Agility`. Le commentaire qui dit
« deux des trois métiers ne frappent pas avec leur primaire » est exact.

### 3.10 `NoSmeltableForTheHut` citait la mauvaise règle (`AIRS:353-358`)

Le variant citait `AbstractEntityAICrafting.java:497-499`, qui est le cas « la hutte n'a
rien » → `GET_RECIPE` (abandon de la recette), **une autre règle**, portée par
`crate::ai_build::crafter`. Le refus est émis par `fillUpFurnace` quand il part en
cueillette : `AIRS:353-358`. Corrigé dans `state.rs` (doc + `java()`), sans changer la
valeur.

## 4. Ce que j'ai gardé, et pourquoi

### 4.1 `> 1` n'est pas une coquille (`AIRS:477`)

`hasBuildingEnoughElseCount(building, pred, 1)` **s'arrête dès que le cumul atteint `1`** et
rend ce cumul (`InventoryUtils.java:782-805`), et ne lit que les **racks** de la hutte. Les
trois comparaisons de Java (`< 1` à `:108`, `>= 1` à `:183`, `> 1` à `:477`) portent donc
sur la même valeur, et `> 1` demande bien « un seul rack en porte déjà plus d'un ». Le port
a raison de garder trois fonctions distinctes ; j'ai seulement précisé dans `facts.rs` ce
que l'appelant doit fournir (`fuel_in_building` = la **valeur rendue**, pas le total).

### 4.2 Les trois interactions manquantes restent hors du code

`AIRS:444` (`BAKER_HAS_NO_FURNACES_MESSAGE`, `BLOCKING`), `:460` (`FURNACE_USER_NO_FUEL`,
`BLOCKING`) et `:717` (la même, `IMPORTANT`) n'ont aucune API dans le SDK : le port les
remplace par des refus nommés, ce qui est déjà écrit dans `MANQUANT.md` §6. J'y ai ajouté
`:717`, qui manquait — et qui n'est pas un refus : `getActivePossibleFuels` rend
`ImmutableList.of()` et **la requête part quand même** avec la liste vide. Le port le
reproduit (`a_fuel_request_can_be_asked_with_an_empty_list`), vérifié sur `:711-719` +
`:107-109`.

### 4.3 `unrelated_target` : `loaded` tient lieu de « block entity est un four »

`AIRS:583-599` teste `entity instanceof FurnaceBlockEntity` **sans** test de chargement, et
retire la position de la hutte sinon. Le port n'a qu'un booléen `loaded` pour dire ça, ce
qui est équivalent pour un chunk déchargé (le block entity est alors introuvable) et faux
pour un four remplacé par un autre bloc. Le cas reste inatteignable depuis
`executeCraftingAction` (qui sort plus tôt sur `areFurnacesLoaded`, `:450-453`) ; il n'est
atteignable que par la passe de fond `:75`. Laissé tel quel, avec le commentaire qui le dit.

### 4.4 `addFuelToFurnace` : `needsCurrently` est un prédicat, pas une clé (`AIRS:185`)

Java pose `needsCurrently = new Tuple<>(isCorrectFuel(possibleFuels), STACKSIZE)` — « n'importe
quel item de la liste ». Le port émet `RequestSmeltable { key }` avec le **premier** carburant
déclaré : c'est plus étroit que Java (un joueur qui déclare deux carburants verra l'un des
deux demandé), mais jamais faux. Le modèle de `needsCurrently` appartient à
`crate::ai_build`, hors dossier. Signalé, pas contourné.

### 4.5 `:412` est bien du code mort — trouvaille confirmée

`AIRS:381` met `furnacePos = null` et `:412` appelle
`CitizenItemUtils.hitBlockWithToolInHand(worker, furnacePos)`, dont la première instruction
est `if (blockPos == null) { return; }` (`CitizenItemUtils.java:135-141`). Le coup d'épée ne
part jamais par ce chemin. Le port ne l'émet pas et le test le fige. Rien à changer : c'est
une lecture juste du Java, pas une amélioration silencieuse.

### 4.6 Ce que j'ai gardé sans y toucher

- `check_furnace_fuel` calcule `in_inventory` comme
  `fuel_in_inventory && fuel_list.iter().any(is_correct_fuel(&fuels, ·))`. La seconde
  moitié est redondante sous le contrat documenté de `fuel_in_inventory` (qui est déjà
  `hasItemInItemHandler(inv, isCorrectFuel(activeFuels))`), mais elle rend la même réponse
  que Java dans le cas incohérent (liste entièrement filtrée) : gardée.
- `Memory::has_delayed` n'est jamais écrit. Vérifié : `setDelay` (`AIB:397-400`) ne pose
  **que** `delay` ; `hasDelayed` est écrit ailleurs (`AIB:1445-1446`), hors des règles de ce
  module. Ce n'est pas un oubli.
- `:372-376` (`pendingCount` recalculé après la marche) n'est pas reproduit : la valeur est
  identique à `:348` et rien ne change dans un tick. Documenté dans la doc de
  `AlreadySmelting` plutôt qu'écrit en code mort. `ai_work_01/furnace.rs:378-381` le
  reproduit, les deux lectures se valent.
- `states_of`, `register`, `register_crafting`, les 11 états et leurs lignes `AIWorkerState`,
  l'ordre des 7 branches de `executeCraftingAction`, les rythmes (200/20/200/20/20/20/20),
  `fill_split` (3 branches, reste en tête), `has_spare_fuel` : relus contre le Java, exacts,
  non modifiés.

## 5. Ce que je n'ai pas pu vérifier

1. **Aucune compilation, aucun test lancé** — c'est la consigne de la mission
   (« tu ne compiles JAMAIS », l'orchestrateur compile). Donc : le code est **prêt à
   compiler**, pas prouvé compilable. Ce que j'ai pu vérifier sans compiler : les six
   fichiers **passent le parseur** de `rustfmt --edition 2021 --check` (aucune erreur de
   syntaxe ; le code de sortie 1 vient des diffs de formatage, le dépôt n'étant pas
   rustfmt-clean — `ai_work_01/state.rs` en a 5 hunks lui aussi). Ce n'est **pas** un
   type-check : une méthode inexistante ou un type faux passerait quand même.
   Ce que je peux dire du diff : pas de nouveau nom d'API `mod_api`, un seul import ajouté
   (`RESULT_SLOT`/`SMELTABLE_SLOT` dans `smelter.rs`), un seul variant renommé, une seule
   signature changée (`accelerate_furnaces`).
2. **Les tests** : un ajouté (`a_stack_of_zero_items_is_an_empty_slot`), un renommé et
   réécrit (`extended_count`), cinq ajustés (`secondary_outputs` ×2, accélération,
   `craft_speed_java` ×2, commentaires). Le compte attendu passe de 65 à **66**.
3. **`crate::ai_build::crafter` n'est pas aligné** : ses trois branches équivalentes
   (`ai_build/crafter.rs:845-853`) ne font pas `resetValues` et ne lâchent pas
   `currentRecipeStorage`. Je ne peux pas y écrire. **Correction à faire hors dossier** :
   dans `craft_action`, avant `Some(CraftState::StartWorking)` pour `RecipeFailed` et
   `ToolBroke`, poser `facts.has_request = false; facts.max_crafting_count = 0;
   facts.progress = 0; facts.craft_counter = 0; facts.dumped = false;` et, pour
   `Finalized`, `facts.has_recipe = false;` avant `Some(CraftState::InventoryFull)` —
   `AIC:584-588`, `:623-627`, `:638-645`.
4. **`Skill::ALL` (côté port)** : je n'ai vérifié que le Java (11 compétences,
   `Skill.java:10-150`). L'ordre de `crate::jobs::Skill::ALL` (hors dossier) est ce dont
   `Skills::slot` dépend ; le test `the_eleven_skills_are_addressed_by_their_java_identity`
   le couvre indirectement, mais je ne l'ai pas ouvert.
5. **`AbstractEntityAIRequestSmelter` est portée trois fois** dans l'arbre
   (`ai_work_01` boulanger, `ai_work_02` cuisinier + teinturier, `ai_work_03` souffleur).
   C'est un problème de domicile, pas de fidélité : je ne l'ai pas réglé (hors dossier).
   Constat daté : `ai_work_02/facts.rs:550-571` avait exactement le bug du §3.1 **et se
   trouve déjà corrigé** dans l'arbre au moment de ma relecture (un autre agent y
   travaillait) ; `ai_work_01/furnace.rs:364-373` avait déjà le bon ordre du §3.2. La
   réconciliation reste à faire, avec un seul domicile.
6. **`afterDump` et la livraison des sorties secondaires** (`AIC:697-718`, vers le
   `BuildingWareHouse`) ne sont pas modélisés : `MAX_BUILDING_PRIORITY`, `Delivery` et le
   warehouse n'ont pas d'équivalent ici. Le port s'arrête à `secondary_outputs`.

## 6. Pour l'orchestrateur

- **Rien hors de `src/ai_work_03/` n'a été touché.** Les deux corrections qui demandent un
  autre dossier sont au §5.3 (`ai_build/crafter.rs`) et au §5.5 (réconciliation des trois
  ports de la même classe).
- **Prêt à compiler**, `cargo test` attendu à **66 tests**. Si le compilateur râle, les
  points les plus probables du diff sont : l'import élargi de `smelter.rs:52-54`, le
  `filter` sur `Option<&FurnaceStack>` (`facts.rs:130`), le `return` dans la closure de
  `extended_count` (`furnace.rs:116-126`), et les deux `slot(..).cloned()`.
- Pas de `unwrap()` ajouté. Pas de fichier lu à l'exécution. Aucune constante inventée :
  chaque nombre du diff porte sa ligne.
