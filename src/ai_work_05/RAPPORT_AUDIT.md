# AUDIT DE FIDÉLITÉ — `ai_work_05` contre le Java de MineColonies

Audit, pas portage neuf : je n'ai ajouté aucun métier et aucune cible. J'ai ouvert le
`fichier.java:ligne` que chaque affirmation du module cite (`sed -n "N,Mp"`, jamais de
recopie), re-dérivé la règle depuis le Java seul, puis comparé.

**Rien n'a été compilé** (consigne de la mission : l'hôte est partagé, deux
compilations le gèlent). Les corrections sont relues, pas prouvées par le compilateur ;
c'est l'orchestrateur qui compile et qui tranche.

## 0. Résumé

- **Cinq écarts trouvés, tous corrigés**, plus une prémisse qui n'était pas dite et
  deux citations fausses.
- Un seul touche un **chiffre de durée** : l'échelle des coups d'une recette disait
  « zéro dès le niveau 18 » ; Java donne **3 coups au niveau 18** et zéro seulement au
  niveau 20 (`10 / min(niveau/2 + 1, 50) * 3`, division entière d'abord).
- Un touche un **compte mesuré sur l'arbre** : `mod.rs` annonçait « quatre sorties de
  `getRecipe`, sept de `craft` » pour `crate::ai_build::crafter`, qui en porte **huit et
  huit**.
- Les deux défauts signalés comme valables ailleurs (`ai_work_03`) : `ai_work_05`
  **ne répète pas** le premier (il ne scanne aucun four) et **ne répète pas** le second
  (il a les deux listes de carburants) — mais il ne disait pas laquelle des deux va où,
  ce qui est la même faute en attente. Corrigé et testé.
- Aucune règle de **décision** de l'écolier n'a dû changer : les cinq décisions, les
  deux unités de temps, l'ordre des demandes et les refus sont fidèles ligne à ligne.
  Ce qui a bougé chez lui est de la description (§3.5, §3.7).

## 1. Ce que j'ai lu, en entier ou par bloc

| Fichier Java | Bloc ouvert | Pourquoi |
| --- | --- | --- |
| `EntityAIWorkPupil.java` | les 224 lignes | le seul vrai but du module |
| `BuildingSchool.java` | `:30-95`, `:118-155` | `getRandomPlaceToSit` et le registre des tapis |
| `EntityAIWorkStonemason.java`, `EntityAIWorkStoneSmeltery.java` | les deux en entier (28 / 27 l.) | vérifier qu'il n'y a rien à porter |
| `AbstractEntityAICrafting.java` | `:60-95`, `:155-175`, `:300-360`, `:440-460`, `:495-510`, `:570-590`, `:650-672`, `:715-745` | les cibles, `getRecipe`, `craft`, la formule de durée |
| `AbstractEntityAIRequestSmelter.java` | `:52-140`, `:420-505`, `:508-700`, `:706-760` | les sept cibles, `executeCraftingAction`, les scans de four, les deux listes de carburant |
| `AbstractEntityAIBasic.java` | `:95-105`, `:200-262`, `:263-310`, `:470-480`, `:500-640`, `:700-760`, `:780-830`, `:1205-1230`, `:1845-1880`, `:1915-1930` | la table de base, `lookForRequests`, `afterDump`, `bePaused`, la garde d'inactivité |
| `AbstractEntityAIInteract.java`, `AbstractAISkeleton.java`, `BasicStateMachine.java` | `:100-120`, `:118-145`, `:212-235` | 0 cible, `resetAI`, le piège d'état |
| `api/items/ModTags.java`, `api/util/CraftingUtils.java`, `api/util/OptionalPredicate.java`, `api/crafting/IGenericRecipe.java` | `:88-170`, `:85-175`, `:88-135`, `:85-110` | les quatre tags et le `orElse` à trois valeurs |
| `BuildingStonemason.java`, `BuildingStoneSmeltery.java` | `:45-90`, `:45-85` | `isRecipeCompatible` |
| `JobStonemason.java`, `JobStoneSmeltery.java` | `:25-55`, `:25-60` | les sons et leurs quatre paramètres |
| `EntityCitizen.java` | `:1850-1890` | les deux `queueSound` |
| `EntityNavigationUtils.java` | `:1-140` | l'arrivée vs la marche en cours |
| `SittingEntity.java` | `:235-260` | où le citoyen est assis |
| constantes | `Constants`, `TagConstants`, `TranslationConstants`, `SchematicTagConstants`, `ResearchConstants`, `ModJobs`, `AIWorkerState` | valeurs et lignes |

Contrôle croisé : `src/ai_work_01` … `_04` portent **quatre** copies indépendantes de
la couche four (`ai_work_01/furnace.rs`, `ai_work_02/smelter.rs`,
`ai_work_03/smelter.rs`, `ai_work_04/smelter.rs`). `ai_work_05` n'en ajoute pas une
cinquième : il ne porte que l'**ordre** (`ERRAND_ORDER`) et les **gardes**
(`PRE_GUARDS`), ce que personne d'autre ne donne sous cette forme. C'est la bonne
décision, et elle est maintenant plus explicite (voir §3.3 et §3.4).

## 2. Tableau de fidélité

Une ligne par règle vérifiée. `PUP` = `EntityAIWorkPupil.java`, `BS` = `BuildingSchool.java`,
`AIB` = `AbstractEntityAIBasic.java`, `AIC` = `AbstractEntityAICrafting.java`,
`AIRS` = `AbstractEntityAIRequestSmelter.java`.

### 2.1 L'écolier — `pupil.rs`, `facts.rs`, `state.rs`

| # | Ce que le port dit | Java | Verdict |
| ---: | --- | --- | --- |
| 1 | `IDLE → START_WORKING`, rythme 1 | `PUP:73` | OK |
| 2 | `START_WORKING`, `DECIDE`, `STUDY`, `RECESS` à `TICKS_SECOND` = 20 | `PUP:74-77`, `Constants.java:21` | OK |
| 3 | `decide` : récréation testée **avant** le siège (`roll % 10 < 1`) | `PUP:89-92`, `:42` | OK |
| 4 | `getRandomPlaceToSit` nul → interaction bloquante `PUPIL_NO_CARPET`, retour `DECIDE` | `PUP:95-100`, `TranslationConstants.java:344` | OK |
| 5 | siège trouvé → `studyPos = pos` puis `STUDY` | `PUP:102-103` | OK |
| 6 | `decide` n'efface pas `studyPos` quand la recherche échoue | `PUP:96-100` (aucune écriture) | OK |
| 7 | `recess` : `navigation_done` **et** tirage, sinon promenade rayon 10 | `PUP:113-119` | OK |
| 8 | `recess` finie → `START_WORKING` | `PUP:115-116` | OK |
| 9 | `studyPos == null` → `DECIDE` | `PUP:129-132` | OK |
| 10 | pas arrivé au siège → reste en `STUDY` + marche | `PUP:134-137` | OK |
| 11 | citoyen sur le siège → `studyPos = None`, `DECIDE` | `PUP:139-144` | OK |
| 12 | sens exact de la boîte testée (coin du bloc, pas centre) | `PUP:139-141`, `SittingEntity.java:246` | OK |
| 13 | `sittingTicks == 0 \|\| !riding` → rasseoir + nouvelle durée | `PUP:146-151` | OK |
| 14 | durée = `sit_draw % 60 + 60`, soit 60..119 s | `PUP:149` | OK |
| 15 | durée passée à `sitDown` = secondes × 20 | `PUP:150` | OK |
| 16 | papier → ENCHANT, sinon main vide + HAPPY_VILLAGER, compte = `sittingTicks` **avant** l'incrément | `PUP:153-164` | OK |
| 17 | `sittingTicks += 1` puis `< max` → reste | `PUP:166-170` | OK |
| 18 | fin : main vide, se lever, consommer, XP, satiété, compteurs à zéro, `return null` | `PUP:172-202` | OK |
| 19 | ordre des demandes du dernier tick | `PUP:172`, `:175-176`, `:183`, `:188`, `:198` | OK |
| 20 | XP = `50 × (1 + TEACHING)`, **zéro sans papier** | `PUP:179-196`, `ResearchConstants.java:138` | OK |
| 21 | `START_WORKING → STUDY` directement, pas `DECIDE` | `PUP:216-223` | OK |
| 22 | `walkToBuilding` vrai = arrivé (la doc `AIB:798` est périmée) | `EntityNavigationUtils.java:115-124`, `AIB:800-808` | OK |
| 23 | tag `sit` d'abord, tapis ensuite, tapis périmé retiré puis `null` | `BS:125-144` | OK |
| 24 | deux listes séparées : le tapis périmé ne décale pas l'indice du tag | `BS:127-141` | OK |
| 25 | tapis enregistré à `registerBlockPosition`, jamais purgé ailleurs | `BS:48`, `:75-82` | OK |
| 26 | `SCHOOL_MAX_LEVEL = 5` | `BS:37`, rendu `:71` | OK |
| 27 | `PUPIL_NO_CARPET = …school.nocarpet`, seule interaction du métier | `TranslationConstants.java:344`, `PUP:98` | OK |
| 28 | pont des 3 états de base : rythmes 20 / 40 / 20 | `AIB:226`, `:238`, `:251` | OK |
| 29 | `dumpInventory` → `afterDump` : `PAUSED` si en pause, sinon `IDLE` | `AIB:226`, `:1213-1222` | OK |
| 30 | `PAUSED` sort par `!isPaused()` ; `bePaused` ne sort jamais | `AIB:251`, `:1855`, `:1869` | OK |
| 31 | `NEEDS_ITEM → IDLE` : `lookForRequests` → `afterRequestPickUp` (défaut `IDLE`) | `AIB:534-551`, `:736-739` | OK, prémisse manquante (§3.7) |
| 32 | nul part `GATHERING_REQUIRED_MATERIALS` : aucun métier de ce module ne le rend | `AIB:242`, 24 `return` ailleurs dans l'arbre | OK, mal dit (§3.5) |
| 33 | 8 états en force : 6 de base + 2 du métier | `AIWorkerState.java:15,23,31,35,59,63,439,624` | CORRIGÉ (§3.5) |
| 34 | `STUDY(true)` / `RECESS(true)` interrompables | `AIWorkerState.java:439`, `:624`, `AbstractAISkeleton.java:126-131` | OK |
| 35 | 7 refus, dont un seul avec message (`NoSeat`) | `PUP:96-100` et suivants | OK |

### 2.2 Les deux métiers de la pierre — `crafting_shop.rs`

| # | Ce que le port dit | Java | Verdict |
| ---: | --- | --- | --- |
| 36 | les deux classes sont des alias : 0 cible, 0 constante, 1 override | les deux fichiers, 27 / 28 l. | OK |
| 37 | chaînes 14 / 14+6 / 14+6+7 = 19 / 20 / 27 | `AIB:204-259`, `AbstractEntityAIInteract:110-113`, `AIC:160-170`, `AIRS:71-82` | OK |
| 38 | `AbstractEntityAISkill` n'ajoute aucune cible (0 `registerTargets`) | `AbstractEntityAISkill.java:12` | OK |
| 39 | `crafting_shop` ne recopie pas la table du crafter : il la rend | `AIC:160-170` | OK |
| 40 | six cibles d'atelier dans l'ordre `hasWorkToDo, idle, decide, queryItems, getRecipe, craft` | `AIC:160-170` | OK |
| 41 | quatre tags par métier, pas un | `ModTags.java:93-96`, `:103-118`, `:151-160` | OK |
| 42 | clés de métier `stonemason` / `stonesmeltery` | `TagConstants.java:71-72`, `ModJobs.java:39-40` | OK |
| 43 | verdict de sortie d'abord, entrées si silence, refus par défaut | `CraftingUtils.java:168-171`, `OptionalPredicate.java:109-112`, `BuildingStonemason.java:77` | OK |
| 44 | une entrée exclue suffit à refuser | `IGenericRecipe.java:96-105` | OK |
| 45 | module avant tags, four en dernier | `AIC:333-346`, `AIRS:434-437` | OK |
| 46 | recette à intermédiaire four → fours, sinon atelier | `AIRS:434-437` | OK |
| 47 | ordre des six courses : sortie, entrée étrangère, carburant, attente, remplissage, défaut | `AIRS:465-499` | OK |
| 48 | l'attente ne change pas d'état, elle pose `setDelay(20)` | `AIRS:489-490` | OK |
| 49 | trois gardes de four dans l'ordre, et **pas le même retour** | `AIRS:439-447`, `:450-453`, `:455-463` | OK |
| 50 | garde 3 = liste **brute** (`getAllowedFuel`) | `AIRS:455` | MANQUÉ puis CORRIGÉ (§3.3) |
| 51 | attente = `burning > 0 && burning >= getMaxUsableFurnaces()` | `AIRS:486-491`, `:673-690` | MANQUÉ puis CORRIGÉ (§3.4) |
| 52 | liste active = brute moins sortie et 1re entrée | `AIRS:710-733` | OK |
| 53 | liste active vide → `NO_FUEL` en `IMPORTANT` | `AIRS:713-720` | OK |
| 54 | 5 durées de fond et de visite : 200 / 20 / 200 / 20 / 20 | `AIRS:73-75`, `:78-81`, `:489` | OK |
| 55 | `STACKSIZE = 64`, `BASE_XP_GAIN = 5`, accélération `(niveau/10)*2` | `Constants.java:23`, `AIRS:56`, `:622`, `:122` | OK |
| 56 | `NO_FURNACE_DELAY = STANDARD_DELAY = 5` | `AIRS:446`, `AIB:100` | OK |
| 57 | sons : longueur, répétitions, volume, hauteur, et tirage 1/10 | `JobStonemason.java:40`, `JobStoneSmeltery.java:40-48`, `EntityCitizen.java:1860-1882` | OK |
| 58 | une frappe sur dix grille une torche, sinon lave qui crépitait + ambiante | `JobStoneSmeltery.java:40-48` | OK |
| 59 | échelle des coups d'une recette | `AIC:736-737` | **FAUX**, CORRIGÉ (§3.1) |
| 60 | crafter = 8 sorties de `getRecipe`, 8 de `craft` | `AIC:328-421`, `:511-572` + `ai_build/crafter.rs` | CORRIGÉ (§3.2) |

### 2.3 Citations

Deux citations étaient fausses, corrigées sans effet sur le code (§3.6).

## 3. Corrections

### 3.1 L'échelle des coups disait « zéro dès le niveau 18 » — c'est 20

**Symptôme.** L'en-tête de `crafting_shop.rs` décrivait la durée d'une recette comme
« 30 coups au niveau 0, 15 au niveau 2, 9 au niveau 4, 6 aux niveaux 6 et 8, 3 des
niveaux 10 à 16, et **zéro dès le niveau 18** (`10 / 10 = 0`) ».

**Java** (`AIC:736-737`) :

```java
736: final int jobModifier = …getLevel(((CraftingWorkerBuildingModule) getModuleForJob()).getCraftSpeedSkill()) / 2;
737: return PROGRESS_MULTIPLIER / Math.min(jobModifier + 1, MAX_LEVEL) * HITTING_TIME;
```

Le diviseur est `niveau / 2 + 1`, plafonné à 50. Au niveau 18 : `18/2 + 1 = 10` et
`10 / 10 = 1`, donc **3 coups** — pas 0. Le zéro n'arrive qu'au niveau 20
(`10 / 11 = 0`). L'arithmétique de la parenthèse était donc fausse, et les deux bornes
de l'échelle aussi (3 coups vont du niveau 10 au niveau 19, 6 du 6 au 9).

**Ce qui a changé.** Le paragraphe est remplacé par un tableau des six paliers avec
leurs diviseurs, et la phrase qui dit où est la vraie borne (`crafting_shop.rs:61-82`).
Le calcul n'est **pas** réécrit ici : il reste `crate::ai_build::work_time::craft_hits`.

**Test ajouté** (`crafting_shop.rs:1065`, `the_craft_hit_ladder_is_the_one_work_time_computes`) :
les deux bornes de chaque palier (0/1, 2/3, 4/5, 6/9, 10/19, 20), puis le palier
recalculé niveau par niveau sur `0..=24` et comparé à
`[(0,30), (2,15), (4,9), (6,6), (10,3), (20,0)]`, plus un `assert_ne!(craft_hits(18), Ok(0))`
qui nomme le cas qui avait été recopié de travers.

⚠️ **À signaler, hors de mon dossier** : `src/ai_build/work_time.rs` porte le **même**
raisonnement faux dans sa doc de module (`:28-32` : « From skill level 18 on,
`10 / (18 / 2 + 1) = 10 / 19 = 0` »). Son **implémentation** est juste et son test
l'assied (`craft_hits(18) == Ok(3)`, `craft_hits(20) == Ok(0)`). Je n'ai pas touché au
fichier — il n'est pas dans mon dossier. C'est une ligne de doc à corriger par
l'orchestrateur.

### 3.2 `mod.rs` annonçait quatre et sept sorties là où le crafter en a huit et huit

**Symptôme.** « `crate::ai_build::crafter` porte `AbstractEntityAICrafting` en entier
(ses six cibles, les quatre sorties de `getRecipe`, les sept de `craft`, …) ».

**Mesure.** `src/ai_build/crafter.rs` : `Recipe` (`:496`) a 8 variantes (`NoTask`,
`NoModule`, `NoRecipe`, `Dump`, `ToolMissing`, `ShortOfIngredient`, `DegenerateOutput`,
`Ready`) et `Craft` (`:663`) en a 8 (`NoWork`, `NeedRecipe`, `Walking`, `Cancelled`,
`Hitting`, `Execute`, `OutOfItems`, `BadSkill`). Ce sont les sorties de `getRecipe`
(`AIC:328-421`) et de `craft` (`:511-572`).

**Ce qui a changé.** `mod.rs:22-31` dit huit et huit, et nomme la mesure.

**Test ajouté** (`tests.rs:477`, `the_crafter_carries_eight_recipe_outputs_and_eight_craft_outputs`) :
deux `match` **exhaustifs sans joker** sur `Recipe` et sur `Craft`, un tableau de huit
valeurs chacun, et huit noms distincts. Ajouter une sortie au crafter casse la
compilation de ce test : le chiffre du commentaire ne peut plus redevenir faux en
silence.

### 3.3 Les deux listes de carburants : le port les avait, il ne disait pas où

**Symptôme.** `active_fuels` modélisait bien `getActivePossibleFuels`, et la 3e garde
citait bien `getAllowedFuel` — mais **rien** dans le module ne disait laquelle des deux
Java lit à quel endroit. Un câblage peut donc les échanger sans qu'aucun test ne s'en
aperçoive, et c'est exactement le défaut (b) relevé sur `ai_work_03`.

**Java** — deux listes, deux appelants :

```java
455: final List<ItemStack> possibleFuels = getAllowedFuel();          // brute, executeCraftingAction
710: private List<ItemStack> getActivePossibleFuels()                 // active
724:     possibleFuels.removeIf(stack -> …getPrimaryOutput());
726:     possibleFuels.removeIf(stack -> …getCleanedInput().get(0).getItemStack());
105: final List<ItemStack> possibleFuels = getActivePossibleFuels();  // seule lectrice de l'active
```

**Ce qui a changé.** La doc d'`active_fuels` (`crafting_shop.rs:509-537`) porte un
tableau « liste brute / liste active » avec les deux appelants, et la doc de
`PRE_GUARDS` (`:668-674`) dit que la 3e garde lit la brute. L'enjeu est nommé : une
hutte dont le seul carburant autorisé est la sortie de la recette courante a une liste
active vide et une liste brute pleine ; avec l'active, la garde brandirait
`FURNACE_USER_NO_FUEL` pour une hutte correctement configurée.

**Test ajouté** (`crafting_shop.rs:1109`, `the_two_fuel_lists_do_not_coincide_on_the_same_hut`) :
sur `HUT = ["minecraft:coal"]` avec `output = coal`, `active_fuels` rend une liste
**vide** alors que la brute ne l'est pas ; la même hutte sans recette rend
`["minecraft:coal"]` (`:722`) ; et `PRE_GUARDS[2].rule` doit nommer `getAllowedFuel`.

### 3.4 La course d'attente avait perdu le plafond des fours utilisables

**Symptôme.** La donnée disait `rule: "countOfBurningFurnaces"` pour la course
`WaitForFurnaces`.

**Java** (`AIRS:486-491`) :

```java
486: final int burning = countOfBurningFurnaces();
487: if (burning > 0 && burning >= getMaxUsableFurnaces())
489:     setDelay(TICKS_SECOND);
490:     return getState();
```

`getMaxUsableFurnaces` (`:673-690`) = `min(niveau / 10 + 1, fours dont la case
carburant n'est pas vide)`. Lire le seul compte de fours en feu fait attendre un
ouvrier qui a quatre fours utilisables dont un seul brûle.

**Ce qui a changé.** La règle devient
`"burning > 0 && burning >= getMaxUsableFurnaces"` (`crafting_shop.rs:624-636`), avec
le commentaire qui donne le corps du plafond et rappelle qu'il lit la compétence
**primaire** quand `accelerateFurnaces` (`:122`) lit la secondaire.

**Test ajouté** (`crafting_shop.rs:1141`, `the_waiting_errand_needs_both_terms_of_the_guard`) :
la chaîne de la course doit contenir les deux termes.

### 3.5 « Les sept états de base » — il y en a six

**Symptôme.** Le commentaire du `match` de `java_line` disait « les sept états de base
que cette table touche », et `Base(WorkerState)` citait `GATHERING_REQUIRED_MATERIALS`
parmi les états touchés. `PupilState::ALL` en liste **six** (`IDLE`, `START_WORKING`,
`INVENTORY_FULL`, `NEEDS_ITEM`, `DECIDE`, `PAUSED`) plus `STUDY` et `RECESS`.

**Java.** `GATHERING_REQUIRED_MATERIALS` est enregistré pour tout travailleur
(`AIB:242`), mais l'état n'est rendu que par les métiers qui l'écrivent : 24
`return GATHERING_REQUIRED_MATERIALS` dans l'arbre, **aucun** dans
`EntityAIWorkPupil` ni dans ses mères (`lookForRequests` ne rend que `NEEDS_ITEM` aux
`:585`, `:590`, `:620`, ou `afterRequestPickUp()` aux `:551`, `:736-739`). L'état est
donc inatteignable pour l'écolier, et son absence d'`ALL` est juste — c'est la
description qui était fausse.

**Ce qui a changé.** `state.rs:34` et `:51-70` disent six, et la ligne de
`GATHERING_REQUIRED_MATERIALS` est nommée pour ce qu'elle est : un bras mort dont la
citation (`AIWorkerState.java:310`) est exacte.

**Test ajouté** (`state.rs:310`, `the_table_names_six_base_states_and_two_of_its_own`) :
`ALL` = 6 `Base` + 2 états propres, et l'état mort n'est pas dans `ALL` alors que sa
ligne Java est juste.

### 3.6 Deux citations fausses
| Où | Avant | Après | Preuve |
| --- | --- | --- | --- |
| `tests.rs:7` | `EntityAIWorkPupil.java:72-79` | `:72-78` | `:79` = `worker.setCanPickUpLoot(true);`, pas une cible |
| `tests.rs:464` | `jobs/job.rs:127` pour « Brickmaker » | `:128` | `:127` est `StoneMason`, `:128` est `StoneSmeltery` |

Aucune ne change le comportement ; toutes deux induisent en erreur celui qui rouvre le
fichier.

### 3.7 La sortie de `NEEDS_ITEM` était juste, sa prémisse n'était pas dite

**Symptôme.** Le pont dit « `waitForRequests` → `lookForRequests` → `afterRequestPickUp`,
qui répond `IDLE` ». C'est vrai **sous condition**, et la condition n'était pas écrite :
`lookForRequests` rend aussi `NEEDS_ITEM` quand une livraison demandée n'est pas encore
atteignable (`AIB:585`, `:590`, `:620`), et ne tombe sur `afterRequestPickUp` que si la
hutte n'a ni requête ouverte ni requête terminée à ramasser pour ce citoyen
(`:548-552`).

**Pourquoi c'est vrai pour l'écolier.** Il ne crée aucune requête
(`EntityAIWorkPupil` ne touche pas `needsCurrently`) et une école n'en adresse pas à son
élève : les deux tests de `:548-549` sont faux, `afterRequestPickUp` (`:736-739`) rend
`IDLE`. Un autre métier ne pourrait pas recopier ce pont.

**Ce qui a changé.** La prémisse est écrite dans `register` (`pupil.rs:575-596`). Aucun
changement de comportement : le pont garde le rythme 40 et la sortie `IDLE`, déjà
couverts par `the_machine_registers_the_five_targets_and_three_base_exits` — c'est une
clarification, pas une correction de règle, donc pas de test neuf.

## 4. Ce que je n'ai pas établi

1. **Rien n'a été compilé ni exécuté.** Les cinq tests ajoutés et les modifications de
   `&'static str` ne sont pas passés par `rustc`. Deux risques assumés : le `match`
   exhaustif de `tests.rs` dépend des noms de variantes de `ai_build::crafter` (relus,
   pas compilés), et le tableau de la doc d'`active_fuels` est du markdown dans un doc
   comment (aucun effet sur le code).
2. **Le contenu réel des quatre tags.** J'ai vérifié leur construction
   (`ModTags.java:151-160`) et le fait que le cinquième tag (`_do_ingredient`, `:155`
   et `:161`) n'est **pas** lu par ce chemin : `isRecipeCompatibleBasedOnTags` appelle
   la surcharge `includeDoRules = false` (`CraftingUtils.java:117`). Je n'ai pas
   ouvert les fichiers de datagen pour compter les items qu'ils contiennent — le port
   ne lit jamais un tag, il reçoit un verdict.
3. **`super.isRecipeCompatible(recipe)`** (`BuildingStonemason.java:76`), le filtre
   interne du module de hutte, n'est pas porté : le port modélise
   `getCraftingModuleForRecipe != null` mais pas la vérification de type du module.
   C'est un fait non transmis, pas une règle fausse — il appartient au câblage.
4. **Les corps des scans de four** (`getFurnaceToRetrieveOutputFrom`,
   `getFurnaceWithoutFuel`, `getEmptyFurnaceWithFuel`, `getFurnaceToRetrieveUnrelatedInputFrom`,
   `areFurnacesLoaded`, `countOfBurningFurnaces`, `getMaxUsableFurnaces`, `:508-690`)
   ne sont pas portés ici : ils le sont déjà dans `ai_work_01`…`_04`. J'ai lu
   `getMaxUsableFurnaces` et `countOfBurningFurnaces` pour pouvoir écrire la règle de
   l'attente, et vérifié qu'aucun des quatre scans n'appelle `WorldUtil.isBlockLoaded`
   — c'est `areFurnacesLoaded` (`:631-641`) qui porte ce filtre, et `ai_work_05` le
   nomme comme garde 2. Je n'ai pas audité les quatre copies voisines.
5. **L'effet réel des demandes** (`Sit`, `WalkToSeat`, `HoldItem`, `Particle`…) sur une
   entité : le module rend des demandes, il ne les applique pas. `SittingEntity.sitDown`
   et `EntityCitizen.queueSound` ont été lus pour la signature et les paramètres, pas
   simulés.
6. **Le décalage de départ des compteurs** (`TickingTransition.java:52-59`) : c'est le
   port (`crate::ai::state`) qui le gère, et les attentes de ticks de `tests.rs`
   décrivent le port, pas Java. Déjà dit par la relecture précédente, toujours vrai.
7. **La garde de hutte** (`AIB:188-198`, un citoyen dont la hutte n'est pas de la
   classe attendue voit `building = null` et son métier effacé) n'a pas de refus nommé
   ici : c'est du câblage.

## 5. Fichiers touchés

Tous dans `/workspace/port-minecolonies/src/ai_work_05/` :

- `crafting_shop.rs` — §3.1 (tableau des paliers), §3.3 (deux listes de carburants),
  §3.4 (règle de l'attente) et les trois tests ajoutés.
- `mod.rs` — §3.2 (huit et huit sorties du crafter).
- `state.rs` — §3.5 (six états de base, bras mort nommé) et son test.
- `pupil.rs` — §3.7 (prémisse de la sortie de `NEEDS_ITEM`), commentaire seul.
- `tests.rs` — §3.2 (test des huit/huit) et §3.6 (deux citations).
- `RAPPORT_AUDIT.md` — ce fichier.

Aucun fichier hors de ce dossier n'a été modifié. `src/ai_build/work_time.rs` porte la
même erreur de doc que §3.1 (`:28-32`) : **signalée, pas corrigée**, elle n'est pas
dans mon dossier.
