# Re-audit ciblé — les quatre classes de défauts

Trois modules relus **avant** que les quatre classes soient connues (`ai_work_01`,
`ai_work_09`, `ai_work_12`). Ce fichier ne juge que ces quatre classes ; les autres
défauts sont signalés en une ligne, sans correction.

Méthode : pour chaque module, `grep` de tous les points de lecture d'un conteneur ou
d'une entité, puis relecture du `new AITarget(...)`/`new AIEventTarget(...)` de la classe
Java un par un, puis vérification de **quelle** méthode Java chaque liste de carburant ou
de demande porte. **Aucune compilation, aucun `cargo`, aucun `git`.** Les numéros de
ligne Java sont ceux de cet arbre (`/workspace/minecolonies-src`), mesurés au `grep -n`.

## Sommaire — défauts par classe

| Module | 1. conteneur déchargé | 2. deux listes | 3. durée de cible | 4. règle jamais lue |
| --- | ---: | ---: | ---: | ---: |
| `ai_work_01` | **3** (corrigés) | **1** + 1 confusion (corrigé) | **2** (corrigés) | **2** (constatés, déclarés) |
| `ai_work_09` | 0 (N/A) | 0 (N/A) | 0 | **6 faits + 3 fonctions + 6 refus** (constatés) |
| `ai_work_12` | 0 (N/A) | 0 (N/A) | **3** (corrigés) | **3 helpers** (constatés) |

---

## Bloc 1 — `src/ai_work_01` (alchimiste, boulanger, forgeron)

### 1.1 Verdict par classe

| Classe | Verdict | Preuve |
| --- | --- | --- |
| 1. conteneur déchargé | **CORRIGÉ** | `furnace.rs:237`, `:300`, `:406` (les trois lectures de position qui ne filtraient pas `loaded`) ; Java `AbstractEntityAIRequestSmelter.java:234-239`, `:292-302`, `:380-382` relisent `world.getBlockEntity(...)`, qui rend `null` hors chunk chargé |
| 2. deux listes | **CORRIGÉ** | `furnace.rs:491` lisait le compte **actif** là où Java lit `getAllowedFuel()` (`:455-456`) ; `furnace.rs:117` faisait de même pour le compte actif |
| 3. durée de cible | **CORRIGÉ** | `state.rs:788` (`afterDump`, 5 → **20**, `AbstractEntityAIBasic.java:226`) et `state.rs:800` (`getStateAfterPickUp`, 5 → **20**, `:242`) |
| 4. règle jamais lue | **CONSTATÉ, non corrigeable ici** | `brewing.rs:1067` et `furnace.rs:642` : `accelerate_action(_scene, state)` ignore la scène, donc `secondary_skill` (`facts.rs:336`, `:463`) n'est lu par aucune décision et `acceleration_ticks` (`brewing.rs:45`, `furnace.rs:28`) n'est appelé que par ses propres tests ; Java applique les ticks dans la même passe (`EntityAIWorkAlchemist.java:473-492`, `AbstractEntityAIRequestSmelter.java:122-141`) |

Ce qui était déjà bon et que j'ai revérifié sans rien changer : `count_of_bubbling`
(`brewing.rs:54`), `stand_to_retrieve_from` (`:80`), `fuel_needed` (`:99`),
`check_fuel` (`:143`), `add_fuel` (`brewing.rs:198`, `furnace.rs:183`),
`retrieve_brewed` (`:263`), `retrieve_used_fuel` (`:397`), `stoke` (`:463`),
`able_to_brew` (`:562`), `max_usable_stands` (`:58` : Java compte **tous** les alambics
déclarés, `:642-646`, donc pas de filtre `loaded` — c'est bien `.len()`),
`count_of_burning` (`furnace.rs:34`), `furnace_to_retrieve_output_from` (`:68`),
`furnace_with_unrelated_input` (`:96`), `left_overs` (`:121`), `max_usable_furnaces`
(`:43` : Java ne filtre pas `isBlockLoaded` mais lit `getBlockEntity`, donc un four
déchargé n'est pas compté — le `.loaded()` du port est l'équivalent), `Wart`/`Mistletoe`
(`harvest.rs:104`, `:120`, `:162`, `:173`, conformes à `:134`, `:160`, `:251`, `:265`).

### 1.2 Corrections

**C1 — trois lectures de position ne filtraient pas `loaded`** (`furnace.rs:237`,
`:300`, `:406`). Java relit `world.getBlockEntity(furnacePos)` dans les trois méthodes :
sur un chunk déchargé le block entity est nul, donc `!(entity instanceof
FurnaceBlockEntity)` est vrai et Java rend `START_WORKING` avec `furnacePos = null`
(`retrieveProductFromFurnace :234-239`, `retrieveUnrelatedProductFromFurnace :292-302`)
ou `CRAFT` (`fillUpFurnace :380-382` → `:423`). Le port lisait les slots **périmés** du
four et pouvait livrer une sortie fantôme, sortir un reste fantôme, ou jeter un stack
dans un four qu'il ne voit pas. Les trois sites rendent maintenant `Product::FurnaceGone`
/ `Unrelated::NoLeftOver` / `Fill::NoTransfer`, qui sont exactement les variantes que ces
lignes produisent. Test : `an_unloaded_furnace_is_gone_for_the_three_position_reads`
(`furnace.rs`), qui pose des slots périmés prometteurs, coupe `loaded`, et vérifie les
trois refus **et** le retour à `Delivered`/`Full`/`Fed` une fois le chunk chargé.

**La ligne qui tranche, et l'erreur de mon premier test.** `fillUpFurnace` ne lit le
block entity qu'en `:380` (`final BlockEntity entity = world.getBlockEntity(furnacePos);`,
puis `:382 if (entity instanceof FurnaceBlockEntity furnace)`). **Avant**, `:353-358`
sortent de la méthode dès qu'il n'y a pas de matière en inventaire :

```java
if (smeltableInInventory == 0)
{
    needsCurrently = new Tuple<>(smeltablePredicate, targetCount);
    furnacePos = null;
    return GATHERING_REQUIRED_MATERIALS;
}
```

Le test rendait donc `Fill::Gather { need: … }` — la bonne réponse, puisque le
déchargement n'avait jamais été regardé. Ce n'est pas la garde qui était fausse, c'est
l'attente : la scène doit remplir `Input::item(amount, in_building, in_inventory)` par sa
**troisième** position (`Input::item(1, 0, 9)`) pour que l'appel atteigne `:380`. Ordre
cité dans le test, qui passe (voir §1.5). `retrieve_product` et `retrieve_unrelated`
lisent le block entity **en tête** (`:241`, `:260`), donc leurs scènes n'ont pas besoin
de cette matière et leurs assertions n'ont pas bougé.

### 1.5 État mesuré

`cargo test --lib` sur la Debian (`/home/zaccou/opencode-server/workspace/port-minecolonies`) :
**6497 passés, 0 échec, 1 ignoré.** La commande ciblée
`cargo test --lib ai_work_01::` rend 59 passés.

**C2 — le compte actif lu à la place de la liste brute** (`furnace.rs:491`). Le Java a
**deux** listes : `getAllowedFuel()` (`:690-707`, la liste déclarée par le joueur) et
`getActivePossibleFuels()` (`:710-731`, la même moins la sortie `:717` et l'entrée
`:719` de la recette courante). `checkFurnaceFuel` (`:103`) et `addFuelToFurnace`
(`:180`) lisent l'**active** ; `executeCraftingAction` lit la **brute** (`:455`
`final List<ItemStack> possibleFuels = getAllowedFuel();`) et c'est elle que testent
`:456` et `:471`. Le port n'avait qu'un fait, documenté comme actif, et le lisait aux
deux endroits : un joueur qui déclare comme carburant l'ingrédient de sa recette gardait
donc un boulanger qui refusait de cuire (`NoFuel`, message `no_allowed_fuel`) alors que
Java continue sa chaîne.

Découpe des faits, sur le modèle d'`ai_work_03` (`facts.rs` de ce module) :

| Fait | Méthode Java | Site |
| --- | --- | --- |
| `allowed_fuels: usize` | `getAllowedFuel().size()` | `execute` `:456` (brut) |
| `active_fuels: usize` (neuf) | `getActivePossibleFuels().size()` | `check_furnace_fuel` `:103` |
| `fuel_in_inventory`, `fuel_in_hut` | liste **active** | `:107-108`, `:181-183` |
| `raw_fuel_in_inventory`, `raw_fuel_in_hut` (neufs) | liste **brute** | `:471` |

`active_possible_fuels()` (`furnace.rs:116`) rend maintenant `active_fuels` et n'est plus
un simple `as u32` sur le mauvais champ. Test :
`the_two_fuel_lists_are_read_by_the_two_sites_that_name_them` — un joueur qui a déclaré
l'entrée de sa recette comme carburant : `check_furnace_fuel` ne demande rien (actif vide)
mais `execute` ne s'arrête pas à `NoFuel` (brut non vide) et `:471` ravitaille le four sur
la liste brute, avec la comparaison `> 1` de Java (`raw_fuel_in_hut = 1` ne suffit pas).

**C3 — deux cadences de retour à 5 au lieu de 20** (`state.rs:788`, `:800`). La cadence
d'un retour n'est pas celle de la valeur rendue (`afterDump()` `:1213-1222` et
`getStateAfterPickUp()` `AIC:436-439` n'en portent aucune) mais celle de la **cible** qui
exécute l'action : `new AITarget(INVENTORY_FULL, this::dumpInventory, 20)` (`:226`) et
`new AITarget(GATHERING_REQUIRED_MATERIALS, this::getNeededItem, TICKS_SECOND)` (`:242`).
Le port lisait `STANDARD_DELAY` (5) : l'inventaire se vidait et la cueillette se relisait
quatre fois trop vite. Test : `the_two_base_handovers_tick_every_twenty_ticks`
(`tests.rs`), qui lit `tick_rate` sur les transitions des trois métiers.

**C4 — l'accélération est déclarée et jamais lue** (constat, `brewing.rs:1067`,
`furnace.rs:642`). Voir le verdict : la formule et le fait existent, aucune décision ne
les lit parce que Java applique le résultat au block entity et que ce module n'a **aucun
canal d'effet**. Correction faite : ce n'est plus maquillé — `MANQUANT.md` §6 nomme
l'effet manquant et ce qu'il faudrait (un canal d'effet comme `ai_work_12::Effect`), et
les deux `secondary_skill` portent dans leur doc qu'aucune décision ne les lit et qui les
lit à la place (l'appelant, via la formule exportée).

### 1.3 Ce que je n'ai pas établi

- **Une seule exécution** : `cargo test --lib` après correction (§1.5), pas de nouvelle
  mesure par scénario — les autres corrections (C2, C3) sont vérifiées par leur test et
  par la lecture du Java, pas par une exploration de cas limites.
- La découpe des faits de C2 **change la surface publique** : `BakerFacts` gagne trois
  champs (`active_fuels`, `raw_fuel_in_inventory`, `raw_fuel_in_hut`) et `allowed_fuels`
  change de sens (brut, et non plus actif). Aucun autre module du dépôt ne construit
  `BakerFacts` (vérifié : `grep BakerFacts` hors `ai_work_01` ne rend rien), mais un
  appelant hors arbre doit remplir les trois champs.
- La classe 1 ne peut être établie **que** site par site : Java n'écrit pas
  `isBlockLoaded` partout. J'ai donc traité `getBlockEntity` **sans** `isBlockLoaded`
  comme « nul hors chunk chargé » (donc filtrer `loaded` est fidèle) et `isBlockLoaded`
  explicite comme « la règle le dit » — c'est la lecture qui donne les 3 défauts de C1 et
  qui innocente `max_usable_stands` / `max_usable_furnaces`.
- `walkToWorkPos` reste réduit à un booléen `at_work_pos` (déjà dit dans
  `RAPPORT_AUDIT.md` §5) : je n'ai rien pu vérifier de plus sur ce point.
- Les mutations de module de bâtiment (`removeFromFurnaces`, `removeBrewingStand`)
  restent hors port : `furnace_with_unrelated_input` nomme l'arrêt sans le faire.

### 1.4 Autres défauts vus, non corrigés (une ligne)

- `facts.rs:455` : la doc de `Default for BakerFacts` dit « aucun carburant listé » alors
  que `allowed_fuels` vaut 1.
- `furnace.rs:117` : `active_possible_fuels` n'a plus qu'un seul appelant dans le module
  (il en avait deux) — c'est la fonction de `:710-731`, gardée nommée pour la citation.

---

## Bloc 2 — `src/ai_work_09` (planteur, éleveur de poulets, cow-boy)

### 2.1 Verdict par classe

| Classe | Verdict | Preuve |
| --- | --- | --- |
| 1. conteneur déchargé | **NON APPLICABLE** | Aucune des quatre classes Java ne lit de block entity : `grep -n "BlockEntity\|isBlockLoaded"` sur `EntityAIWorkPlanter.java`, `AbstractEntityAIHerder.java`, `EntityAIWorkCowboy.java`, `EntityAIWorkChickenHerder.java` ne rend **rien** (les seules lectures sont `getBlockState` `Planter:316`, `:366`, qui rend de l'air sur un chunk déchargé et que le port reçoit en faits). Le port ne scanne donc aucune position : `ai_work_09/*.rs` ne contient aucune occurrence de `loaded` |
| 2. deux listes | **NON APPLICABLE** | Aucune liste de carburant ni de demande « brute contre active » : les demandes du lot sont `checkIfRequestForItemExistOrCreateAsync` (un item, pas une `StackList`) et `getBreedingItems`. Pas de `getAllowedFuel`/`getActivePossibleFuels` dans ces classes |
| 3. durée de cible | **OK** | Les 21 cibles enregistrées sont conformes : `herder.rs:617-680` (1/20/20/**80**/40/20/20, `AbstractEntityAIHerder.java:140-147`), `cowboy.rs:213-230` (1/1, `EntityAIWorkCowboy.java:70-71`), `planter.rs:492-565` (20/5/5/20×5, `EntityAIWorkPlanter.java:79-84` + `AIC:164-165`), `mod.rs:250-292` (20/**40**/20/20, `AIB:226`, `:238`, `:251`, `:242`) |
| 4. règle jamais lue | **CONSTATÉ** (déjà déclaré au §4.3/§4.4 de `RAPPORT_AUDIT.md`, complété ici) | 6 faits écrits et jamais lus — `chicken_draw` (`facts.rs:396`), `main_hand_empty` (`:408`), `stew_succeeded` (`:498`), `primary_skill` (`:401`), `secondary_skill` (`:404`), `working_position` (`:107`) ; 3 fonctions exportées jamais appelées — `chicken_hit_lands` (`herder.rs:275`), `chicken_hit_bound` (`:264`), `butchering_attack_damage` (`cowboy.rs:88`) et `is_feed_able` (`facts.rs:324`) ; 6 refus jamais émis (§4.4) |

**Aucune correction de code dans ce module** : les quatre classes n'y laissent aucun
défaut de comportement, et la classe 4 est un choix assumé et déjà écrit (le coup, la
traite et le nourrissage sont des effets d'hôte ; le port reçoit `killed`,
`stew_succeeded`, `has_axe`). Ce que j'ai ajouté : la doc de `primary_skill` et de
`secondary_skill` dit maintenant qu'aucune décision de ce module ne les lit, et qui les
lit à la place (l'appelant, via les deux règles exportées).

### 2.2 Ce que je n'ai pas établi

- Que les 6 refus de §4.4 puissent être utiles : Java n'a pas de branche correspondante,
  je n'ai donc rien à quoi les comparer.
- Le lien entre `working_position` et `module.getPositionToWalkTo(...)` : le port modélise
  le déplacement par `at_action`/`at_field`, donc la position elle-même reste morte. Je
  n'ai pas cherché à la raccorder — ce serait une décision de conception, pas une
  correction de fidélité.
- Aucun test n'a été exécuté (consigne).

### 2.3 Autres défauts vus, non corrigés (une ligne)

- `planter.rs:371` : `let _ = result;` immédiatement suivi de `result.action_position`
  — ligne morte.
- `facts.rs:107` : `working_position` est rempli par les constructeurs et lu par personne.

---

## Bloc 3 — `src/ai_work_12` (enchanteur, guérisseur, croque-mort)

### 3.1 Verdict par classe

| Classe | Verdict | Preuve |
| --- | --- | --- |
| 1. conteneur déchargé | **NON APPLICABLE** | Un seul `getBlockEntity` dans les trois classes : `EntityAIWorkUndertaker.java:135`, `:197`, `:260`, `:334` — et le port n'en fait pas un scan, il reçoit la réponse en fait (`facts.rs:446-447` : `grave_is_grave` = `getBlockEntity(...) instanceof TileEntityGrave`, donc `false` hors chunk chargé, comme Java). L'enchanteur et le guérisseur ne lisent aucun bloc (`grep -n "BlockEntity\|isBlockLoaded"` : rien) |
| 2. deux listes | **NON APPLICABLE** | Aucune liste de carburant ; les demandes sont des items uniques (remède, livre, pelle). Pas de `getAllowedFuel` ni de `getActivePossibleFuels` dans ces classes |
| 3. durée de cible | **CORRIGÉ** | `mod.rs:291` (`afterDump` 5 → **20**, `AIB:226`), `:304` (`afterRequestPickUp` 5 → **40**, `AIB:238`), `:322` (`getStateAfterPickUp` 5 → **20**, `AIB:242`) |
| 4. règle jamais lue | **CONSTATÉ, sans effet sur une décision** | `facts.rs:180` `only_worker()` (Java `EntityAIWorkEnchanter.java:341-347` : un seul citoyen, pas de tirage) n'est appelé que par un test — le port fait `workers[worker_draw % len]` (`enchanter.rs:280`), qui rend 0 quand il n'y a qu'un citoyen : même réponse ; `facts.rs:511` `cannot_work()` : les deux conditions sont testées séparément aux bons endroits ; `enchanter.rs:94` `has_work_to_do()` : Java rend `true` toujours (`:207-212`), le port enregistre un `goto` constant — même comportement |

Les cibles propres aux métiers sont conformes et je n'y ai pas touché :
`enchanter.rs:373-397` (10 / 20, `EntityAIWorkEnchanter.java:109-110`),
`healer.rs:488-537` (1 / 20×6, `EntityAIWorkHealer.java:87-93`),
`undertaker.rs:346-394` (5×6, `EntityAIWorkUndertaker.java:91-96`), et les trois
entrées d'`IDLE` (`mod.rs:171-179` : 20 / 1 / 60, `AIC:164`, `Healer:86`,
`Undertaker:90`).

### 3.2 Corrections

**C1 — les trois retours de la classe de base à 5 au lieu de 20/40/20**
(`mod.rs:291`, `:304`, `:322`). Même règle qu'en C3 du bloc 1 : `afterDump()`
(`AIB:1213-1222`) et `afterRequestPickUp()` (`:736-739`) ne portent aucune cadence, ce
sont les cibles qui la portent — `INVENTORY_FULL` à 20 (`:226`), `NEEDS_ITEM` à **40**
(`:238`), `GATHERING_REQUIRED_MATERIALS` à `TICKS_SECOND` (`:242`). Conséquences
corrigées : l'inventaire du croque-mort se vidait quatre fois trop vite, l'attente de
requête (`NEEDS_ITEM`) se relisait huit fois trop vite, et la sortie de cueillette du
guérisseur revenait toutes les 5 ticks au lieu de 20. `WAIT_FOR_REQUESTS_DELAY = 40` est
ajouté (`mod.rs:107`) pour que le 40 soit nommé et non recopié. Test :
`the_three_base_handovers_tick_at_the_rate_of_the_target_that_calls_them`
(`tests.rs`), lu sur `tick_rate` pour les trois métiers.

### 3.3 Ce que je n'ai pas établi

- Aucune compilation, aucun test exécuté (consigne).
- La classe 4 de ce module n'est **pas** un défaut de fidélité : les trois helpers morts
  rendent la même réponse que le code en ligne. Je ne les ai pas supprimés, parce que
  leur suppression ne changerait aucune décision et effacerait la ligne Java qu'ils
  citent.
- Le cas « un seul citoyen » de l'enchanteur (`:341-347`) : je n'ai établi que
  l'équivalence de **réponse** (`draw % 1 == 0`), pas que le tirage est bien absent côté
  appelant — le port tire un fait `worker_draw` que Java ne tire pas dans cette branche.

### 3.4 Autres défauts vus, non corrigés (une ligne)

- `facts.rs:511` : `cannot_work()` n'a aucun appelant ; les deux conditions sont testées
  séparément (ce qui est plus fidèle que la conjonction).
- `enchanter.rs:280` : le tirage du citoyen s'applique aussi à la liste d'un seul
  élément, là où Java ne tire pas (`:341-347`).
