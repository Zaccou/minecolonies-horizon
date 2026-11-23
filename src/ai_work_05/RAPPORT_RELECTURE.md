# RAPPORT DE RELECTURE — `ai_work_05` contre le Java

Relecture de fidélité, pas un portage neuf : je n'ai ajouté aucun métier, j'ai vérifié
les règles déjà écrites et corrigé celles qu'une ligne Java contredit.

`RAPPORT.md` (à côté) est le rapport de **construction** du module et garde la trace du
premier vert ; ce fichier-ci est la **relecture** et ne le remplace pas.

## 0. À lire avant le diff

**0.1 Je n'ai ajouté aucun variant à une énumération partagée.** `PupilState`,
`PupilRefusal`, `PupilAsk`, `Errand`, `GateRefusal`, `FuelRefusal` gardent leur nombre
de variants. Aucun `match` exhaustif d'un autre module ne cassera.

**0.2 En revanche quatre choses publiques changent de forme, et il faut le savoir.**

| Avant | Après | Pourquoi |
| --- | --- | --- |
| `FurnaceRecipe { output_in_job_tag: bool, input_in_job_tag: bool }` | `FurnaceRecipe { output_tag: TagVerdict, input_tag: TagVerdict }` (+ `TagVerdict`: `Allowed` / `Refused` / `Undecided`) | §3.2 — Java a **trois** verdicts, et le booléen en perdait un |
| `RecipeGate::tag() -> &'static str` | `RecipeGate::tags() -> GateTags` (quatre champs) | §3.2 — le métier filtre sur **quatre** tags, pas un |
| `STONEMASON_TAG = "#minecolonies:stonemason"` (idem smeltery) | `STONEMASON_KEY`/`STONE_SMELTERY_KEY` (la clé de métier) + `STONEMASON_TAGS`/`STONE_SMELTERY_TAGS` (les quatre ids) | §3.2 — `#minecolonies:stonemason` **n'existe pas** |
| `PreGuard { rule, message, java }` | `PreGuard { rule, message, target, java }` | §3.4 — les trois gardes ne rendent pas le même état |

`grep` sur tout `src/` (hors `ai_work_05`) : aucun module ne nomme `FurnaceRecipe`,
`RecipeGate`, `check_gate`, `STONEMASON_TAG`, `STONE_SMELTERY_TAG` ni `PreGuard`. Le
seul `GateRefusal` d'un autre dossier (`ui_window_06/refusal.rs`) est un autre type,
local. La rupture est donc contenue — mais `mod.rs` a été mis à jour avec, et son
`pub use` expose désormais `GateTags`, `TagVerdict`, `STONEMASON_KEY`,
`STONEMASON_TAGS`, `STONE_SMELTERY_KEY`, `STONE_SMELTERY_TAGS`.

**0.3 Une attente de test a été corrigée, et c'est le test qui avait tort.** Voir §3.1 :
`the_machine_registers_the_five_targets_and_three_base_exits` attendait les rythmes
`5, 5, 20` et les règles `afterDump`, `bePaused`. Java dit 20, 40, 20 et
`dumpInventory`, `unpause` (`AbstractEntityAIBasic.java:226`, `:238`, `:251`).

**0.4 Je n'ai lancé aucune compilation.** La consigne de la mission est explicite et
prime sur `AGENTS.md` (qui demande `port-check`) : **le travail est prêt à compiler**,
l'orchestrateur tranche.

## 1. Méthode

Pour chaque règle, dans cet ordre :

1. ouvrir le `fichier.java:ligne` que le Rust cite **en commentaire**, et lire le Java à
   cette ligne (jamais recopier une référence sans l'ouvrir) ;
2. re-dériver la règle depuis le Java seul — borne, ordre des branches, constante,
   cadence, cas vide — **avant** de relire le Rust ;
3. comparer, et ne corriger que ce qu'une ligne Java contredit.

Contrôle croisé quand un doute subsistait : `src/ai_work_01`, `_02`, `_03`, `_04`
portent la même famille (`AbstractEntityAIRequestSmelter` et `AbstractEntityAICrafting`)
— deux implémentations indépendantes de la même méthode tranchent une lecture ambiguë.
Ça a servi deux fois (§3.2 et §3.4). `crate::ai::worker` a servi de référence pour la
table de base, et `crate::ai_build::crafter` pour `getRecipe`.

Sources Java ouvertes, comptées :

- `core/entity/ai/workers/education/EntityAIWorkPupil.java` (224 l., en entier)
- `core/colony/buildings/workerbuildings/BuildingSchool.java` (155 l., en entier)
- `core/entity/ai/workers/crafting/EntityAIWorkStonemason.java` (28 l.),
  `EntityAIWorkStoneSmeltery.java` (27 l.) — les deux en entier
- `core/entity/ai/workers/crafting/AbstractEntityAICrafting.java` : `:150-209`,
  `:300-369`, `:700-759`
- `core/entity/ai/workers/crafting/AbstractEntityAIRequestSmelter.java` : `:40-139`,
  `:415-560`, `:600-634`, `:705-744`
- `core/entity/ai/workers/AbstractEntityAIBasic.java` : `:88-267`, `:528-587`,
  `:750-814`, `:1180-1269`, `:1845-1884`
- `core/entity/ai/workers/AbstractEntityAIInteract.java:105-120`,
  `AbstractAISkeleton.java:120-160`
- `api/entity/ai/statemachine/AITarget.java` (71 l.), `TickingTransition.java`,
  `basestatemachine/BasicStateMachine.java:150-269`,
  `basestatemachine/BasicTransition.java`,
  `tickratestatemachine/TickRateStateMachine.java:88-130`
- `api/entity/ai/statemachine/states/AIWorkerState.java` (**127 constantes**
  recomptées : `awk` sur le bloc `enum`, pas une lecture d'œil)
- `api/util/CraftingUtils.java:70-175`, `api/util/OptionalPredicate.java:93-135`,
  `api/items/ModTags.java:85-165`, `api/crafting/IGenericRecipe.java:85-105`,
  `api/crafting/GenericRecipe.java` (`matchesOutput`, `matchesInput`)
- `api/util/constant/{Constants,TagConstants,TranslationConstants,
  SchematicTagConstants}.java`, `api/colony/jobs/{ModJobs,JobPupil,JobStonemason,
  JobStoneSmeltery}.java`
- `core/entity/other/SittingEntity.java:190-270`,
  `core/entity/pathfinding/navigation/EntityNavigationUtils.java:15-140`,
  `core/entity/citizen/EntityCitizen.java:1850-1890`
- `core/colony/buildings/workerbuildings/{BuildingStonemason,BuildingStoneSmeltery}.java`

## 2. Tableau de fidélité

Ligne Rust = **après** correction. `PUP` = `EntityAIWorkPupil.java`,
`AIB` = `AbstractEntityAIBasic.java`, `AIRS` = `AbstractEntityAIRequestSmelter.java`,
`AIC` = `AbstractEntityAICrafting.java`, `BS` = `BuildingSchool.java`,
`CU` = `api/util/CraftingUtils.java`.

### 2.1 L'écolier

| # | Rust (fichier:ligne) | Java (fichier:ligne) | Verdict |
| ---: | --- | --- | --- |
| 1 | `pupil.rs:517` cinq cibles, rythmes 1/20/20/20/20 | `PUP:72-78` | fidèle |
| 2 | `pupil.rs:556-598` pont des 3 états de base, rythmes 20/40/20 | `AIB:226`, `:238`, `:251` | **divergent-corrigé** (§3.1) |
| 3 | `pupil.rs:604` `after_dump` → `PAUSED`/`IDLE` | `AIB:1213-1222` | **absent → ajouté** (§3.1) |
| 4 | `pupil.rs:318` `decide` : récréation d'abord | `PUP:89-92` | fidèle |
| 5 | `pupil.rs:318-351` siège, puis plainte + `DECIDE` | `PUP:95-103` | fidèle |
| 6 | `pupil.rs:356` `recess` : `navigation_done` **et** tirage | `PUP:113-116` | fidèle (même court-circuit `&&`) |
| 7 | `pupil.rs:362` promenade rayon 10, état inchangé | `PUP:118-119`, `EntityNavigationUtils.java:25` | fidèle |
| 8 | `pupil.rs:393-399` `studyPos == null` → `DECIDE` | `PUP:129-132` | fidèle |
| 9 | `pupil.rs:401-404` pas arrivé → `getState()` + marche | `PUP:134-137` | fidèle |
| 10 | `pupil.rs:406-413` citoyen sur le siège → `studyPos = null`, `DECIDE` | `PUP:139-144` | fidèle pour le code ; **sémantique du fait corrigée** (§3.3) |
| 11 | `pupil.rs:417-426` `sittingTicks == 0 \|\| vehicle == null` → rasseoir + nouvelle durée | `PUP:146-151` | fidèle |
| 12 | `pupil.rs:219` `nextInt(120/2) + 60` = 60..119 s | `PUP:149` | fidèle |
| 13 | `pupil.rs:225` durée en ticks = s × 20 | `PUP:150` | fidèle |
| 14 | `pupil.rs:428-441` papier → ENCHANT, sinon main vide + HAPPY_VILLAGER | `PUP:153-164` | fidèle (le compte de particules est `sittingTicks` **avant** l'incrément) |
| 15 | `pupil.rs:444-447` +1 puis `< max` → on reste | `PUP:166-170` | fidèle |
| 16 | `pupil.rs:450-469` fin : main vide, se lever, consommer, XP, satiété, zéros | `PUP:172-201` | fidèle, **ordre des demandes** identique |
| 17 | `pupil.rs:471-478` `return null` : on reste en `STUDY` | `PUP:202` | fidèle |
| 18 | `pupil.rs:231` `50.0 * (1 + TEACHING)`, 0 sans papier | `PUP:186`, `:179-196` | fidèle |
| 19 | `pupil.rs:374-378` `START_WORKING` → `STUDY`, **pas** `DECIDE` | `PUP:216-223` | fidèle |
| 20 | `pupil.rs:279` tag `sit` d'abord, tapis ensuite, tapis périmé retiré | `BS:125-144` | fidèle |
| 21 | `pupil.rs:253` `NeedsSeat` = `sittingTicks == 0 \|\| !riding` | `PUP:146` | fidèle |
| 22 | `pupil.rs:61` ratio 10, lu deux fois | `PUP:42`, `:89`, `:113` | fidèle |
| 23 | `state.rs:33-67` 8 états, aucun état sans sortie | `AIWorkerState.java:15,23,31,35,59,63,439,624` | fidèle |
| 24 | `state.rs:117` `STUDY(true)`/`RECESS(true)` interrompables | `AIWorkerState.java:439`, `:624`, `AbstractAISkeleton.java:126-131` | fidèle |
| 25 | `facts.rs:37-61` `Seat` = position + encore tapis | `BS:47-48`, `:78-81`, `:138-143` | fidèle ; **citations corrigées** (§3.5) |
| 26 | `facts.rs:66-73` `walkToBuilding` = arrivée, pas marche en cours | `EntityNavigationUtils.java:115-124`, `AIB:798` | fidèle (la doc Java `:798` est périmée) |
| 27 | `state.rs:3-9` « seul endroit qui nomme STUDY/RECESS » | `EntityAIWorkResearcher.java:52`, `EntityAIStudy.java:77` | **divergent-corrigé** (§3.5) |
| 28 | `mod.rs:116` `SCHOOL_MAX_LEVEL = 5` | `BS:37`, rendu `:71` | fidèle |
| 29 | `mod.rs:194` table de l'écolier citée `:72-78` | `PUP:72-78` (`:79` = `setCanPickUpLoot`) | corrigé (était `:72-79`) |

### 2.2 Les deux métiers de la pierre

| # | Rust (fichier:ligne) | Java (fichier:ligne) | Verdict |
| ---: | --- | --- | --- |
| 30 | `crafting_shop.rs:207-226` les deux classes sont des alias (0 cible, 0 const, 1 override) | `EntityAIWork{StoneSmeltery,Stonemason}.java` 27/28 l. | fidèle |
| 31 | `crafting_shop.rs:289-312` chaînes 14 / 14+6 / 14+6+7 | `AIB:204-259`, `AbstractEntityAIInteract:110-113`, `AIC:160-170`, `AIRS:71-82` | fidèle |
| 32 | `crafting_shop.rs:123-190` **quatre** tags par métier | `ModTags.java:103-118`, `:151-160` | **divergent-corrigé** (§3.2) |
| 33 | `crafting_shop.rs:431-461` verdict de sortie, puis verdict d'entrée, refus par défaut | `CU:168-171`, `:90-103`, `:141-154`, `BuildingStonemason.java:77` | **divergent-corrigé** (§3.2) |
| 34 | `crafting_shop.rs:431-461` module avant tags, four en dernier | `AIC:333-346`, `AIRS:434-437` | fidèle |
| 35 | `crafting_shop.rs:506-523` carburants actifs : sortie puis 1re entrée retirées | `AIRS:710-733` | fidèle |
| 36 | `crafting_shop.rs:570-607` ordre des six courses | `AIRS:465-499` | fidèle (ordre vérifié ligne à ligne) |
| 37 | `crafting_shop.rs:629-647` trois gardes de four, ordre | `AIRS:439-463` | fidèle ; **état de retour ajouté** (§3.4) |
| 38 | `crafting_shop.rs:673-709` sons des deux métiers | `JobStonemason.java:40`, `JobStoneSmeltery.java:40-48` | fidèle (longueurs, répétitions, volume, hauteur) |
| 39 | `crafting_shop.rs:80-103` constantes de temps 200/20/200/20/20 | `AIRS:73-75`, `:78-81`, `:489` | fidèle |
| 40 | `crafting_shop.rs:84` `BASE_XP_GAIN = 5` | `AIRS:56`, utilisé `:622` | fidèle |
| 41 | `crafting_shop.rs:761` `NO_FURNACE_DELAY = STANDARD_DELAY = 5` | `AIRS:446`, `AIB:100` | fidèle |
| 42 | `crafting_shop.rs:91` `STACKSIZE = 64` | `Constants.java:23`, `AIRS:111/185/211/395` | fidèle |
| 43 | `crafting_shop.rs:61-69` durée d'une recette : « 30 coups, un seul dès le niveau 20 » | `AIC:734-738`, `:78`, `:83`, `:88` | **divergent-corrigé** (§3.5) |
| 44 | `crafting_shop.rs:752-758` table du tailleur = celle du crafter, non recopiée | `AIC:160-170` | fidèle (délégation à `ai_build::crafter`) |
| 45 | `crafting_shop.rs:719-732` sons/tirage `% 10 < 1` | `JobStoneSmeltery.java:40` | fidèle |

## 3. Corrections

### 3.1 Le pont des trois états de base avait les cadences d'une autre règle

Le pont déclarait les sorties de `INVENTORY_FULL`, `NEEDS_ITEM` et `PAUSED` avec
`STANDARD_DELAY = 5` pour les deux premières, et attribuait à `bePaused` la sortie de
`PAUSED`. Java dit autre chose, aux trois endroits :

```java
226: new AITarget(INVENTORY_FULL, this::dumpInventory, 20),            // 20, pas 5
238: new AITarget(NEEDS_ITEM, this::waitForRequests, 40),              // 40, pas 5
251: new AITarget(PAUSED, () -> !this.isPaused(), () -> IDLE, TICKS_SECOND),
255: new AITarget(PAUSED, this::bePaused, 10),
```

et `bePaused` **ne sort jamais** de `PAUSED` : il rend `null` dans ses deux branches
(`AIB:1855`, `:1869`). La règle qui sort de pause est la première, et sa condition est
`!isPaused()`.

Conséquence concrète avant correction : un écolier en `INVENTORY_FULL` repartait au
bout de 5 ticks au lieu de 20 (quatre fois plus vite qu'en jeu), et un écolier en
`PAUSED` ne vérifiait son dégel que toutes les 20 ticks **sans lire la condition**.

**Avant**

```rust
    machine.add(Transition::goto(PupilState::Base(WorkerState::InventoryFull),
        PupilState::Base(WorkerState::Idle), "afterDump",
        "AbstractEntityAIBasic.java:1213-1222", crate::ai::worker::STANDARD_DELAY));
    machine.add(Transition::goto(PupilState::Base(WorkerState::NeedsItem),
        PupilState::Base(WorkerState::Idle), "waitForRequests",
        "AbstractEntityAIBasic.java:238", crate::ai::worker::STANDARD_DELAY));
    machine.add(Transition::goto(PupilState::Base(WorkerState::Paused),
        PupilState::Base(WorkerState::Idle), "bePaused",
        "AbstractEntityAIBasic.java:251", TICKS_SECOND));
```

**Après**

```rust
    machine.add(Transition::target(PupilState::Base(WorkerState::InventoryFull),
        "dumpInventory", "AbstractEntityAIBasic.java:226", 20, Action::Run(after_dump)));
    machine.add(Transition::goto(PupilState::Base(WorkerState::NeedsItem),
        PupilState::Base(WorkerState::Idle), "waitForRequests",
        "AbstractEntityAIBasic.java:238", 40));
    machine.add(Transition::target_when(PupilState::Base(WorkerState::Paused),
        "unpause", "AbstractEntityAIBasic.java:251", TICKS_SECOND,
        |scene: &PupilScene, _: PupilState| !scene.world.worker.paused,
        Action::Fixed(Some(PupilState::Base(WorkerState::Idle)))));
```

et la sortie de `dumpInventory` est maintenant conditionnelle, comme `afterDump`
(`AIB:1213-1222`) :

```rust
fn after_dump(scene: &mut PupilScene, _: PupilState) -> Option<PupilState> {
    Some(PupilState::Base(if scene.world.worker.paused {
        WorkerState::Paused
    } else {
        WorkerState::Idle
    }))
}
```

`PAUSED` avait en fait **deux** cibles en Java ; le pont ne garde que celle qui sort,
et le dit en commentaire (`bePaused` reste porté par `crate::ai::worker`, qui l'a déjà
en `:935-941` de `worker.rs` — le recopier serait la cinquième copie de la table de
base).

**Test corrigé** (`pupil.rs:1009-1042`, l'attente elle-même à `:1040`) : `vec![1, 20, 20, 20, 20, 5, 5, 20]` →
`vec![1, 20, 20, 20, 20, 20, 40, 20]`, et `["startWorking", "startWorkingAtOwnBuilding",
"decide", "study", "recess", "afterDump", "waitForRequests", "bePaused"]` →
`[…, "dumpInventory", "waitForRequests", "unpause"]`. L'attente était fausse au regard
de `AIB:226`, `:238` et `:251` ; c'est le test que la règle Java corrige, pas
l'implémentation. Un test neuf couvre les deux branches de `after_dump`
(`pupil.rs:1044-1060`).

### 3.2 La porte de recette nommait un tag inexistant et perdait un verdict

C'est la correction la plus lourde, et elle part de deux lectures.

**(a) `#minecolonies:stonemason` n'existe pas.** `TagConstants.CRAFTING_STONEMASON`
vaut `ModJobs.STONEMASON_ID.getPath()`, donc la chaîne `"stonemason"` (`TagConstants.java:71`,
`ModJobs.java:39`) — c'est une **clé de métier**, pas un id de tag. `ModTags` s'en sert
pour construire **quatre** tags (`ModTags.java:151-160`) :

```java
103: private static final String PRODUCT = "_product";
108: private static final String PRODUCT_EXCLUDED = "_product_excluded";
113: private static final String INGREDIENT = "_ingredient";
118: private static final String INGREDIENT_EXCLUDED = "_ingredient_excluded";
151: final ResourceLocation products        = new ResourceLocation(MOD_ID, crafterName.concat(PRODUCT));
```

Les fichiers de datagen le confirment : il existe `stonemason_product.json`,
`stonemason_product_excluded.json`, `stonemason_ingredient.json`,
`stonemason_ingredient_excluded.json` (et `stonemason_do_ingredient.json`, hors du
chemin IA) — **aucun `stonemason.json`**. Le port filtrait donc les recettes avec un
tag que le jeu ne résout jamais.

**(b) `bool` au lieu de trois valeurs.** `isRecipeCompatible` fait
`CraftingUtils.isRecipeCompatibleBasedOnTags(recipe, clé).orElse(false)`
(`BuildingStonemason.java:77`), et cette méthode (`CraftingUtils.java:168-171`) est :

```java
170: return OptionalPredicate.combine(recipe.matchesOutput(getProductValidatorBasedOnTags(key)),
171:         () -> recipe.matchesInput(getIngredientValidatorBasedOnTags(key)));
```

`combine(a, b)` = `a.isPresent() ? a : b.get()` (`OptionalPredicate.java:109-112`) —
un **orElse**, pas un **and**. Donc : le verdict de la sortie d'abord ; celui des
entrées seulement s'il est absent ; et le silence des deux vaut refus. Un verdict d'`OptionalPredicate` a trois valeurs (`:90-93` exclusion, `:97-100` autorisation,
`:103` vide), que deux booléens ne peuvent pas représenter.

Cas que le port refusait et que Java accepte : **sortie non taguée + une entrée dans
le tag d'ingrédients du métier** → `matchesInput` rend `true`, `orElse(false)` n'est
jamais atteint, la recette entre. C'est un vrai chemin (un atelier de pierre qui taille
un bloc absent du tag produit à partir de pierre taguée).

**Avant**

```rust
    if !recipe.output_in_job_tag {
        return Err(GateRefusal::NoCompatibleRecipe);
    }
```

**Après**

```rust
    match recipe.output_tag {
        TagVerdict::Allowed => {}
        TagVerdict::Refused => return Err(GateRefusal::NoCompatibleRecipe),
        TagVerdict::Undecided => match recipe.input_tag {
            TagVerdict::Allowed => {}
            TagVerdict::Refused | TagVerdict::Undecided => {
                return Err(GateRefusal::NoCompatibleRecipe)
            }
        },
    }
```

Les deux faits restent des faits : `output_tag` est
`recipe.matchesOutput(getProductValidatorBasedOnTags(clé))` (`:170`) et `input_tag` est
`matchesInput(...)` (`:171`), c'est-à-dire le verdict **agrégé** sur les entrées — une
entrée qui échoue suffit à un `false` (`IGenericRecipe.java:96-105`), et le module
combine au passage avec le validateur de sa mère (`BuildingStonemason.java:69-70`),
donc l'appelant reçoit déjà le verdict combiné.

Les quatre tags sont nommés (`STONEMASON_TAGS`, `STONE_SMELTERY_TAGS`) et un test
vérifie les ids exacts (`crafting_shop.rs:802-828`). Trois tests de porte couvrent la
matrice (`:831-912`).

### 3.3 « Un citoyen assis sur le siège » : le fait ne veut pas dire ça

`PUP:139-141` construit `new AABB(x, y, z, x, y, z)` — une boîte **dégénérée au coin du
bloc**, pas au centre. Or `SittingEntity.sitDown` pose le cavalier au centre :
`setPos(pos.getX() + 0.5, …, pos.getZ() + 0.5)` (`SittingEntity.java:246`), donc sa
boîte (`±0.3`) couvre `x + 0.2 … x + 0.8` et **ne contient pas `x`**.

Deux conséquences que le commentaire disait à l'envers (« en pratique celui qui est
assis là ») :

- l'écolier assis sur son propre siège **ne se détecte pas lui-même** — sinon il
  renverrait `studyPos = null` à chaque tick et la leçon ne pourrait pas exister, ce
  qui aurait dû alerter ;
- un autre citoyen assis sur le même tapis n'est pas détecté non plus ; le test ne se
  déclenche que pour une boîte qui couvre le **coin** du bloc.

Le code, lui, était juste : `other_citizen_at_seat` est un fait fourni par l'appelant,
et la décision ne fait qu'obéir. C'est la **définition du fait** qui était fausse, et
c'est elle qui aurait piégé la première implémentation du monde. Corrigé dans
`facts.rs:84-98`, avec les deux lignes citées.

### 3.4 Les trois gardes de four ne rendent pas le même état

Le port les donnait pour interchangeables (« elles renvoient l'ouvrier en
`START_WORKING` ou le font attendre »). Java distingue :

```java
447: return START_WORKING;      // pas de four (après setDelay(STANDARD_DELAY), :446)
452: return START_WORKING;      // fours non chargés
462: return getState();         // pas de carburant : on reste en CRAFT
```

La troisième ne change pas d'état : elle brandit `FURNACE_USER_NO_FUEL` en `BLOCKING`
et se re-teste au tick suivant, alors que les deux premières renvoient l'ouvrier à la
table. `PreGuard` porte maintenant `target: Option<&'static str>` (`Some("START_WORKING")`
pour les deux premières, `None` pour la troisième), et le test l'assert
(`crafting_shop.rs:998-1000`).

Même famille de correction sur la course `ADD_FUEL_TO_FURNACE` : elle n'est tentée que
si `hasBuildingEnoughElseCount(…) > 1 || hasItemInItemHandler(…)` (`AIRS:477`), une
garde que la donnée ne disait pas. La règle s'appelle désormais
`"fuelAvailable && getFurnaceWithoutFuel"`.

### 3.5 Citations fausses, corrigées une par une

Aucune ne change le comportement ; toutes induisaient en erreur celui qui rouvre le
Java.

| Où | Avant | Après | Preuve |
| --- | --- | --- | --- |
| `facts.rs:32` | `BuildingSchool.carpet` `:53-55` | `:47-48` | `:48` = `private final List<BlockPos> carpet` |
| `facts.rs:33` | rempli `:84-91` | `:78-81` | `registerBlockPosition` `:75-82` |
| `facts.rs:33` | re-testé `:143-145` | `:138-143` | `isCarpet` re-test `:138`, `return null` `:143` |
| `facts.rs:54` | tapis retiré `:145` | `:142` | `carpet.remove(returnPos)` |
| `facts.rs:69` | doc `walkToWorkPos` `:797` | `:798` | `@return true while walking` est à `:798` |
| `pupil.rs:8` | `getRandomPlaceToSit` `:126-152` | `:125-144` | `:152` est `isCarpet` |
| `pupil.rs:686` | `resetAI` `:145-152` | `:134-138` | `public void resetAI()` `:134` |
| `state.rs:6` | « seul endroit qui les nomme » | « dans ce module » + les deux autres classes | `EntityAIWorkResearcher.java:52`, `EntityAIStudy.java:77` |
| `mod.rs:194` | table de l'écolier `:72-79` | `:72-78` | `:79` = `worker.setCanPickUpLoot(true)` |
| `tests.rs:87` | `→ DECIDE` `:130` | `:131` | `:131` = `return DECIDE;` |
| `state.rs:116` | état « `MINING` (`:43`) » | `MINE_BLOCK` (`:43`) | il n'existe **aucune** constante `MINING` dans `AIWorkerState` (127 recomptées) ; `:43` est `MINE_BLOCK(false)` |
| `crafting_shop.rs:8` | `Job*` `:37-42` de chacun | `:37-41` / `:37-49` | `JobStoneSmeltery` surcharge `:37-49` |
| `crafting_shop.rs:61-69` | « un seul coup dès le niveau 20 » | l'échelle 30/15/9/6/3/0 | `AIC:737` = `10 / min(n/2+1,50) * 3`, division **avant** multiplication : `10/10 = 0` dès le niveau 18 |

Sur la durée d'une recette, le chiffre compte : `craft_hits` vaut 30 au niveau 0, puis
15 (niveau 2), 9 (niveau 4), 6 (niveaux 6 et 8), 3 (niveaux 10 à 16) et **zéro** à
partir du niveau 18. « Un seul » n'existe pas dans cette suite, et un port qui
plancherrait à 1 ralentirait tout atelier de haut niveau.

### 3.6 Deux portées déclarées trop larges

- `check_gate` s'annonçait comme « the gate de `getRecipe` (`:324-346`) ». Elle ne
  couvre que `:333-346` : `:328-331` (aucune tâche → `START_WORKING`) est
  `crate::ai_build::crafter` (`Recipe::NoTask`), et le recopier ici en serait une
  deuxième copie. Le commentaire le dit maintenant (`crafting_shop.rs:411-425`).
- `ERRAND_ORDER` s'annonçait comme l'ordre de `executeCraftingAction` sans dire qu'il
  commence à `:434` : `:429-432` (aucune recette) et `:434-437` (intermédiaire non-four
  → atelier) passent avant. Documenté (`crafting_shop.rs:558-570`).

## 4. Ce que j'ai gardé, et pourquoi

- **Les rythmes des cinq cibles de l'écolier** (1 pour `IDLE`, 20 pour les quatre
  autres) : `PUP:73-77`, exacts.
- **Le partage avec `crate::ai::worker`** : le pont ne réenregistre pas les quatorze
  cibles de base, il déclare trois états et leur sortie. C'est la contrainte
  `Machine<S, F>` monomorphique déjà rencontrée par `ai_gather`, et la raison est
  écrite dans les deux fichiers.
- **`crate::ai_build::crafter` comme seule table d'atelier** : `bench_machine()` la
  rend, `machine(Trade::Stonemason)` ne fait que la rendre, et un test compare les deux
  listes de règles (`tests.rs:476-494`). Aucune deuxième implémentation de
  `AbstractEntityAICrafting` n'a été créée.
- **L'ordre des six courses** : relu ligne à ligne contre `AIRS:465-499`, y compris le
  fait que `WaitForFurnaces` ne change pas d'état (`:490` = `getState()`) et pose
  `setDelay(TICKS_SECOND)` (`:489`).
- **Les cinq sorties de `study` et leur ordre** : `:129-132`, `:134-137`, `:139-144`,
  `:146-170`, `:172-202` — un `studyPos` conservé quand la recherche échoue (`:99` ne
  l'efface pas) est reproduit et testé.
- **Les deux unités de temps** (`maxSittingTicks` en secondes, `sittingTicks` en
  passages de `study`) : c'est le piège du métier, il est nommé dans `facts.rs:176-200`.
- **Le refus `NoPaper`** : Java ne s'arrête pas, il ne paie pas. Le port le nomme
  comme refus mais laisse la leçon finir — fidèle, et documenté sur la variante.
- **Les sons** : longueur, répétitions, volume et hauteur relus contre les deux
  `queueSound` de `EntityCitizen.java:1859-1882` (forme courte = `length`,
  `repetitions` ; forme longue ajoute `volume`, `pitch`).
- **`Bench` → `RecipePath::Bench` même quand `intermediate_is_furnace`** : un atelier
  n'a pas de four, `AIC:579` (`executeCraftingAction`) est la seule route. La
  citation du code disait `:503` (un `return CRAFT;`) — corrigée aussi, `:454`.
- **Les comptes de cibles (19 / 20 / 27)** : recomptés sur la vraie chaîne
  d'héritage, `AbstractEntityAIBasic` (14) → `AbstractEntityAISkill` (0 : le fichier
  n'a aucun `registerTargets`) → `AbstractEntityAIInteract` (0) →
  `AbstractEntityAICrafting` (6) → `AbstractEntityAIRequestSmelter` (7). Les tableaux
  de chaîne de `crafting_shop.rs` sautent le maillon à zéro cible et le disent
  maintenant (`:256-262`).

Correction volontairement **non** faite : `PupilState::java_line()` donne une ligne à
`GATHERING_REQUIRED_MATERIALS` alors que son propre commentaire (`state.rs:52-58`) dit
que l'écolier ne visite pas cet état, et que `ALL` ne le liste pas. Aucune ligne Java
ne contredit ce bras mort — il n'est simplement jamais atteint. Le laisser évite de
toucher à `AIWorkerState.java:310`, qui est exact.

## 5. Ce que je n'ai pas pu vérifier

1. **Rien n'a été compilé ni testé** (consigne de la mission). Les corrections de type
   `&PupilScene` → `&mut PupilScene` (signature d'`Action::Run`) ou l'emploi de
   `Transition::target_when` sont relues, pas prouvées par le compilateur. C'est
   l'orchestrateur qui tranche.
2. **Le contenu réel des quatre tags.** J'ai vérifié les **noms** des fichiers de
   datagen (`stonemason_product.json`, etc.) et la construction des clés dans
   `ModTags`, mais pas la liste des items qu'ils contiennent : le port ne lit jamais
   le contenu d'un tag, il reçoit le verdict en fait.
3. **`super.isRecipeCompatible(recipe)`** (`BuildingStonemason.java:76`), le filtre de
   type du module de hutte, n'est pas porté : le port modélise
   `getCraftingModuleForRecipe != null`, pas la vérification interne du module. Ce
   n'est pas une divergence du Rust, c'est un fait non transmis — à couvrir par le
   câblage de la hutte, pas par cette décision.
4. **`worker.setCanPickUpLoot(true)`** (`PUP:79`, `AIC:171`) n'est porté nulle part
   dans ce module : c'est un effet de construction sur l'entité, pas une règle de
   décision. Il appartient au câblage au même titre que le refus de hutte ci-dessous.
5. **La garde de hutte de `AbstractEntityAIBasic.java:188-198`** — un citoyen dont la
   hutte n'est pas de la classe attendue voit `building = null`, son métier effacé et
   ses cibles **jamais enregistrées**. Le module n'a pas de refus nommé pour ce cas ;
   `Trade::building()` donne la classe attendue, la comparaison reste à faire dans le
   câblage.
6. **Le décalage de départ des compteurs.** Java étale le premier examen de chaque
   cible sur `tickOffsetVariant % tickRate` (`TickingTransition.java:52-59`) ; le port
   pose **tous** les compteurs à zéro et le dit (`crate::ai::state`, « the countdown is
   not a clock »). Ce n'est pas mon dossier et ce n'est pas une règle du métier, mais
   les attentes de ticks de `tests.rs` en dépendent : elles décrivent le port, pas
   Java, et le commentaire de `until_rule` le dit.
7. **`getMaxUsableFurnaces()`** (`AIRS:487`) : je n'ai pas ouvert son corps ; la course
   `WaitForFurnaces` ne le cite que par son nom, donc rien n'est affirmé sur sa valeur.
