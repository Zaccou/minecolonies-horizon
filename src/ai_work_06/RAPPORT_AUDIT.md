# RAPPORT D'AUDIT — `src/ai_work_06` contre le Java

**Ce que c'est.** Une relecture de fidélité, pas un portage neuf. Je n'ai ajouté aucun métier,
aucune règle : j'ai ouvert chaque `fichier.java:ligne` cité par le Rust, re-dérivé la règle
depuis le Java seul, puis comparé. Cinq divergences de comportement (§3.1 à §3.5), une
prémisse fausse du module (§2), onze citations re-pointées (§4), quatre tests dont l'attente
était fausse ou incomplète et trois tests neufs (§5).

**État de compilation : non compilé par moi, volontairement.** La consigne de cette session
interdit de lancer une compilation (l'hôte a gelé deux fois sur deux builds Rust
simultanés) et prime sur `AGENTS.md`, qui demande `port-check`. **Le travail est prêt à
compiler** : 533 citations vérifiées mécaniquement (§1.2), aucune API inventée, aucune
dépendance touchée, délimiteurs équilibrés dans les six fichiers. C'est l'orchestrateur qui
tranche.

---

## 0. À lire avant le diff

**0.1 Aucun variant ajouté à une énumération partagée.** `EduState`, `EduRefusal`, `EduJob`,
`Effect`, `EducationTrade` gardent leur nombre de variants. Aucun `match` exhaustif d'un
autre module ne cassera. `grep -rn "ai_work_06::"` sur tout `src/` : aucun module hors
`ai_work_06` ne nomme un de ses types — la rupture est donc entièrement contenue.

**0.2 Trois choses publiques changent de forme, et il faut le savoir.**

| Avant | Après | Pourquoi |
| --- | --- | --- |
| `dump_due(trade, scene) -> bool` | `dump_due(trade, scene, state) -> bool` | §3.4 — Java teste `getState() != INVENTORY_FULL` avant tout ; sans l'état la fonction ne peut pas le faire. Même signature que les correctifs déjà faits dans `ai_gather`, `ai_work_09` et `ai_work_11` |
| `mana_after_offline(.., offline_ms: i64)` | `mana_after_offline(.., offline_seconds: i64)` | §3.2 — `Colony` divise par 1000 avant d'appeler ; le paramètre est en **secondes**. Renommage seul, je n'ai pas touché à l'arithmétique |
| — | `+ BUILDING_REACH_DIST`, `OFFLINE_PROCESSING_LEVEL_CAP`, `ONE_HOUR_IN_MILLIS`, `offline_mana_applies()` | §3.1, §3.3 — trois constantes et une porte de Java qui n'étaient écrites nulle part |

**0.3 La prémisse fausse de la mission (règle 7).** Le brief situe les sources Java sous
`core/entity/ai/workers/crafting/`. **Elles n'y sont pas.** Les deux fichiers sont
`core/entity/ai/workers/education/EntityAIWorkResearcher.java` (126 l.) et
`.../education/EntityAIWorkTeacher.java` (237 l.), trouvés par
`find minecolonies-src -path "*workers/education*" -name "*.java"`. Le dossier `crafting/`
de cette version ne contient **aucun** fichier d'éducation (17 fichiers, tous des métiers
d'artisanat) ; `education/` en contient quatre, dont `EntityAIWorkPupil.java` — déjà porté
par `src/ai_work_05`, et volontairement pas repris ici. J'ai travaillé sur les bons fichiers ;
c'est la seule chose du brief que je n'ai pas pu suivre.

**0.4 Ce qui n'est pas modifié.** Rien hors `src/ai_work_06`. Pas de `lib.rs`, pas de
`Cargo.toml`, pas de `data/`, pas d'`assets/`, pas de dossier d'un autre agent.

---

## 1. Méthode

### 1.1 Pour chaque règle, dans cet ordre

1. ouvrir le commentaire `fichier.java:ligne` du Rust, puis le Java **à cette ligne** — jamais
   recopier une référence de commentaire sans l'ouvrir ;
2. re-dériver la règle depuis le Java avant de relire le Rust : borne, ordre des branches,
   constante, cadence, cas vide, valeur de retour ;
3. comparer, et corriger **seulement** là où une ligne Java contredit le Rust.

Les six points de la consigne ont été couverts : prérequis et refus nommés de chaque métier,
ordre et cadence des états, ce que chaque métier attend de son bâtiment (niveau, slots,
stock), constantes de temps et de quantité, cas vides (pas de recette / pas de place / pas
d'outil → ici : pas de recherche, pas de mana, pas d'étagère, pas d'élève assis, pas de
papier, pas de siège).

### 1.2 Contrôle mécanique des citations

`verifier_citations.py`, dans ce dossier, hors build (adapté de
`src/ai_gather/verifier_citations.py`, qui fait le même travail pour l'autre lot) :

```sh
python3 src/ai_work_06/verifier_citations.py     # écrit citations.tsv
```

Il extrait chaque `Fichier.java:NNN` et chaque `:NNN` nu, résout le fichier par son basename
dans `minecolonies-src/`, vérifie que la ligne existe, puis vérifie que l'identifiant écrit
juste avant la citation dans la prose Rust apparaît bien dans la fenêtre citée
(±40 lignes au-dessus pour une plage) — c'est ce qui a attrapé mécaniquement une citation
pointant la mauvaise instruction.

| Mesure | Avant la relecture | Après |
| --- | ---: | ---: |
| Citations dans `src/ai_work_06/*.rs` | 427 | **533** |
| dont nommées (`Fichier.java:ligne`) | 136 | 195 |
| résolvables (fichier + ligne existent) | 426 | **533** |
| **non résolvables** | **1** (`JobResearch.java:113-116`, hors du fichier) | **0** |
| ancres vérifiées mécaniquement | 46 | 58 |
| ANCHOR-MISMATCH | 1 | **0** |

L'ancre ne couvre que 58 citations sur 533 (la prose n'écrit pas toujours un identifiant en
backticks juste avant) : le reste a été lu à la main, ce qui est le seul contrôle qui vaut
pour une borne ou un ordre de branches.

### 1.3 Sources Java ouvertes

En entier : `EntityAIWorkResearcher.java` (126 l.), `EntityAIWorkTeacher.java` (237 l.),
`BuildingUniversity.java` (195 l.), `BuildingSchool.java` (155 l.), `JobResearch.java`
(113 l.), `SittingEntity.java` (262 l.), `EntityAIWorkPupil.java` (224 l. — pour savoir ce
que le professeur ne lit *pas* chez l'élève). Par sections : `AbstractEntityAIBasic.java`
(`:85-270`, `:282-335`, `:405-530`, `:630-680`, `:730-820`, `:1150-1245`),
`AbstractAISkeleton.java` (entier), `AbstractEntityAIInteract.java` (`:39`, `:95-115`),
`BasicStateMachine.java` (`:55-80`, `:195-250`), `TickRateStateMachine.java` (`:1-130`),
`TickingTransition.java` (entier), `AITarget.java` (entier), `AIWorkerState.java` (`:15-40`,
`:430-450`, `:610-640`), `EntityNavigationUtils.java` (`:15-135`),
`BlockPosUtil.java` (`:548-580`), `InventoryUtils.java` (`:745-810`),
`WorldUtil.java` (`:311-337`), `LocalResearch.java` (entier),
`LocalResearchTree.java` (`:115-137`), `GlobalResearchBranch.java` (`:80-95`),
`Colony.java` (`:400-515`), `ColonyConstants.java` (`:90-100`),
`CitizenConstants.java` (`:160-170`), `Constants.java` (`:14-30`),
`TickRateConstants.java` (entier), `BuildingModules.java` (`:400-425`),
`ResearchConstants.java` (`:130-145`), `StatisticsConstants.java`,
`InteractionValidatorInitializer.java` (`:170-200`), `AbstractEntityCitizen.java` (`:60-70`,
`:410-425`).

Contrôles croisés : `src/ai_gather`, `src/ai_work_09`, `src/ai_work_11`, `src/ai_work_12`
portent la même famille (`dump_due`, `at_hut`, `register_handover`) — deux implémentations
indépendantes de la même méthode tranchent une lecture ambiguë. Ça a servi deux fois (§3.1
et §3.4), et une fois contre moi (§6.2).

---

## 2. La prémisse fausse du module : « à mana 0, la recherche s'arrête »

`RAPPORT.md` §4.4 (construction) affirmait : « Sur un serveur qui ne s'arrête jamais, une
université avance donc exactement `currentMana` passes puis plus rien. » `state.rs` le
répétait sur `NoMana` (« so a colony that never goes offline never researches ») et
`researcher.rs` en tête de fichier aussi.

**C'est faux, et le fichier qui le démentit est `BuildingUniversity.java`.**

```
EntityAIWorkResearcher.study()        (au plus 1 point / 60 s, conditionné à la mana)
  ** ET **
BuildingUniversity.onColonyTick()     1 point / 25 s / chercheur assigné, SANS CONDITION DE MANA
```

`BuildingUniversity.java:131-156` parcourt lui-même `getResearchInProgress()`, appelle
`research(...)` sur chacune (`:146-149`) et `onSuccess` si elle conclut (`:151`), en
s'arrêtant dès qu'il a traité autant de recherches que de chercheurs **assignés**
(`if (i > module.getAssignedCitizen().size()) return;`, `:141-144`). Il est appelé par
`buildingManager.onColonyTick` depuis `Colony.worldTickSlow`, qui est une cible à
`MAX_TICKRATE` = 500 ticks (`Colony.java:409`) — 25 s — et il ne lit `currentMana` nulle
part.

Conséquence exacte : la mana n'achète **qu'un point supplémentaire toutes les 60 s** par la
passe du chercheur. Un serveur qui ne s'arrête jamais termine ses recherches, deux fois plus
vite environ quand la mana est pleine (1/25 s + 1/60 s ≈ 1/17,6 s contre 1/25 s).

**Correction appliquée** : le constat est corrigé en place dans `RAPPORT.md` (§4.4 réécrit,
§4.6 ajouté), dans `state.rs` (`NoMana`), dans `researcher.rs` (en-tête) et dans
`MANQUANT.md` §6. Le **code** n'a pas bougé : `NoMana` reste vrai pour la passe du chercheur,
c'est sa portée qui était surinterprétée. `onColonyTick` n'est **pas** porté (c'est une
horloge de bâtiment, pas une décision d'IA — §7).

---

## 3. Les cinq divergences de comportement, corrigées

### 3.1 `at_hut` mesurait 7 blocs là où `walkToBuilding()` en exige 4 — **divergent-corrigé**

| | |
| --- | --- |
| Rust avant | `mod.rs` `at_hut` : `at.is_living_at_site(building.position, WOKR_IN_BUILDING_DIST)` (= 7, strict) |
| Java | `AbstractEntityAIBasic.walkToBuilding` (`:757-766`) → `EntityNavigationUtils.walkToBuilding` (`:115-124`) → `walkToPosInBuilding(..., BUILDING_REACH_DIST)` (`:123`), `BUILDING_REACH_DIST = 4` (`EntityNavigationUtils.java:20`) ; arrivée testée `BlockPosUtil.dist(entity.blockPosition(), desiredPosition) <= distToDesired` (`EntityNavigationUtils.java:72`, euclidienne 3D, `BlockPosUtil.java:563-569`) |

Le 7 est `WOKR_IN_BUILDING_DIST` (`EntityNavigationUtils.java:25`), et il sert à
**`walkToWorkPos`** (`AbstractEntityAIBasic.java:807`), c'est-à-dire « aller à un bloc
*à l'intérieur* de la hutte » — un autre appel, une autre constante. Les deux métiers
d'éducation n'appellent que `walkToBuilding()` pour entrer dans leur bâtiment.

Deux écarts en un : le rayon (7 au lieu de 4) et la comparaison (strict `<` au lieu de `<=`).
Un citoyen à 5, 6 ou 7 blocs passait donc pour « arrivé » et le métier démarrait sa passe
depuis trop loin ; à exactement 4 blocs, Java dit arrivé et le port disait non.

**Après** (`mod.rs:131` et `mod.rs:604`) :

```rust
pub const BUILDING_REACH_DIST: i32 = 4;

pub fn at_hut(facts: &WorldFacts) -> bool {
    let reach = i64::from(BUILDING_REACH_DIST);
    facts.worker.at.dist_sqr(facts.building.position) <= reach * reach
}
```

`dist_sqr <= 16` sur des coordonnées entières est **exactement** `sqrt(...) <= 4`, donc la
borne non stricte de Java est conservée. Le test a été réécrit contre le Java
(`the_hut_is_reached_at_four_blocks_because_that_is_walk_to_building_s_distance`) : 4 blocs
= arrivé, 5 = non, et la diagonale `(3, 3)` = 4,24 blocs = non (ce qu'un test par axe
aurait raté).

**Reste faux ailleurs, et je ne peux pas le corriger d'ici** — voir §6.2.

### 3.2 `mana_after_offline` prenait des millisecondes là où Java passe des secondes — **divergent-corrigé**

| | |
| --- | --- |
| Rust avant | `offline_ms: i64`, doc « `time` is the offline time in **milliseconds** » |
| Java | `Colony.worldTickSlow` mesure en ms (`System.currentTimeMillis()`, `:499-502`) **puis divise** : `building.processOfflineTime(pastTime / 1000)` (`Colony.java:507`). `JobResearch.processOfflineTime(final long time)` (`:75`) reçoit donc des **secondes**, et `(time / 100) * speed` (`:83`) est écrit pour ça |

Ce n'est pas une nuance de documentation : l'unité change le résultat d'un facteur 1000. Le
test d'origine l'avait déjà figé du mauvais côté —
`mana_after_offline(0, 2, 5, 3_600_000) == 11` parlait d'« une heure » en passant
3 600 000, donc 1 000 heures.

**Après** : paramètre renommé `offline_seconds`, l'arithmétique de Java copiée à
l'identique (aucune ligne de calcul changée), et le test réécrit avec les trois cas qui
distinguent les deux lectures :

```rust
assert_eq!(mana_after_offline(0, 2, 5, 3_600), 7);    // 1 h  → (3600/100)*5 = 180 → /25
assert_eq!(mana_after_offline(0, 2, 5, 36_000), 11);  // 10 h → 1800 → plafond 288 → 11
assert_eq!(mana_after_offline(3, 99, 5, 100), 3);     // 100 s → 80 → /25
```

### 3.3 Les deux portes du remplissage hors ligne n'étaient écrites nulle part — **absent**

Java ne remplit la mana que si **deux** conditions tiennent, et aucune n'était portée :

| Porte | Java |
| --- | --- |
| `pastTime > ONE_HOUR_IN_MILLIS` (`= 3_600_000`, `ColonyConstants.java:95`) | `Colony.java:503` — en dessous d'une heure, `processOfflineTime` n'est jamais appelé |
| `getBuildingLevel() >= OFFLINE_PROCESSING_LEVEL_CAP` (`= 3`, `BuildingUniversity.java:48`) | `BuildingUniversity.java:183` — une université de niveau 1 ou 2 ne transmet rien à ses chercheurs |

**Après** (`researcher.rs:90`, `:95`, `:196`) : les deux constantes avec leur ligne, et

```rust
pub fn offline_mana_applies(building_level: i32, offline_ms: i64) -> bool {
    building_level >= OFFLINE_PROCESSING_LEVEL_CAP && offline_ms > ONE_HOUR_IN_MILLIS
}
```

Un test tient les deux bornes (`level 2` → non, `level 3` + exactement une heure → non
parce que Java compare par `>`, `level 3` + une heure + 1 ms → oui). C'est le seul ajout de
code « neuf » du lot, et il ne fait que nommer deux gardes de Java : sans lui, un appelant
remplissait la mana d'une université de niveau 1 après cinq minutes d'absence.

### 3.4 `dump_due` ignorait `getState() != INVENTORY_FULL` — **partiel → fidèle**

| | |
| --- | --- |
| Rust avant | `scene.facts.inventory.full \|\| actions_done >= seuil` |
| Java | `inventoryNeedsDump` (`AbstractEntityAIBasic.java:409-416`) : `getState() != INVENTORY_FULL && canBeInterrupted() && (… \|\| … \|\| wantInventoryDumped()) && !(job instanceof JobDeliveryman)` |

Les deux conditions manquantes ont été tranchées séparément :

- `wantInventoryDumped()` : la méthode de base rend `false` (`:435-438`) et **ni le
  chercheur ni le professeur ne la surchargent** (mesuré :
  `grep -rn wantInventoryDumped` ne rend que `EntityAIWorkEnchanter`, `EntityAIWorkUndertaker`
  et `EntityAIWorkFarmer`). Omise à raison, et maintenant écrite comme telle.
- `job instanceof JobDeliveryman` (`:415`) : aucun des deux métiers n'est livreur, la
  condition est toujours vraie. Omise à raison.
- `canBeInterrupted()` = `getState().isOkayToEat()` (`AbstractAISkeleton.java:126-129`) :
  vrai pour `STUDY(true)` et `TEACH(true)`, **mais faux pour `INVENTORY_FULL(false)`**
  (`AIWorkerState.java:23`). C'est le `getState() != INVENTORY_FULL` de `:411` qui le dit.
  La fonction répondait donc `true` *depuis* l'état de vidage, c'est-à-dire exactement le
  cas que Java interdit.

**Après** (`mod.rs:630`) : `state: EduState` en troisième argument, `state !=
EduState::Base(InventoryFull) && state.okay_to_eat() && (…)`, et un test neuf
(`nothing_dumps_from_inventory_full_itself`) qui vérifie les deux côtés. Même signature que
les correctifs déjà faits dans `ai_gather` (`:554`), `ai_work_09` (`:482`) et `ai_work_11`
(`:476`).

### 3.5 `afterDump` ne rendait que `IDLE`, jamais `PAUSED` — **absent → fidèle**

| | |
| --- | --- |
| Rust avant | une seule transition `INVENTORY_FULL → IDLE` |
| Java | `afterDump` (`AbstractEntityAIBasic.java:1213-1222`) : `if (isPaused()) { …; return PAUSED; } return IDLE;` (`:1215-1221`) |

Un citoyen en pause qui vidait son inventaire était donc ramené en `IDLE` par le port et
**repartait travailler**, là où Java le laisse en `PAUSED` jusqu'à ce que le joueur le
relance (`:251`). Le refus n'était pas visible (l'état changeait), c'est une divergence
silencieuse.

**Après** (`mod.rs:264` et `mod.rs:320`) : deux transitions sur `INVENTORY_FULL`, dans
l'ordre de Java — la conditionnelle d'abord, la constante ensuite, puisque `Machine` parcourt
la liste d'un état dans l'ordre d'enregistrement :

```rust
machine.add(Transition::target_when(
    EduState::Base(InventoryFull), "afterDumpPaused",
    "AbstractEntityAIBasic.java:1215-1220", STANDARD_DELAY,
    after_dump_paused, Action::Fixed(Some(EduState::Base(Paused))),
));
machine.add(Transition::goto(
    EduState::Base(InventoryFull), EduState::Base(Idle),
    "afterDump", "AbstractEntityAIBasic.java:1213-1222", STANDARD_DELAY,
));
```

`after_dump_paused` lit `worker.paused`, qui est `citizenData.isPaused()` (`:1833`) et
existait déjà dans `crate::ai::facts::WorkerFacts`. Le raccord passe de cinq à **six**
transitions ; les deux tests de comptage ont été corrigés avec la ligne Java, et un test
neuf exerce réellement les deux branches (machine construite dans `INVENTORY_FULL`, un tick
avec `paused = true` puis `false`).

---

## 4. Citations re-pointées (onze), et une attribution supprimée

Toutes vérifiées en ouvrant le Java à la ligne. Aucune n'était une divergence de
comportement : ce sont des références qui envoyaient le lecteur ailleurs.

| # | Ce qui était cité | Réel | Où |
| --- | --- | --- | --- |
| 1 | `AbstractAISkeleton.getState` `:120-126` | `:106-109` | `mod.rs` `EduAi::state` |
| 2 | `AbstractAISkeleton.resetAI` `:145-152` | `:134-138` | `mod.rs` `EduAi::reset` |
| 3 | `AbstractAISkeleton.tick` `:63-66` | `:61-65` | `mod.rs` `EduAi::tick` |
| 4 | `canBeInterrupted` `:126-131` | `:126-129` | `state.rs` `okay_to_eat` |
| 5 | `waitingForSomething` `:496-517` | `:497-517` (le javadoc finit à 496) | `mod.rs`, `researcher.rs`, `tests.rs` |
| 6 | `TAG_CURR_MANA` « `JobResearch.java:113-116` » | `:91-97` (putInt `:95`) et `:99-104` (getInt `:103`) — 113-116 **n'existe pas**, le fichier fait 113 lignes | `facts.rs` `ResearcherMemory::mana` |
| 7 | `processOfflineTime` `:77-93` | `:74-89` | `researcher.rs`, `state.rs`, `RAPPORT.md` |
| 8 | `LocalResearch.research` `:56-75` | `:55-73` | 6 endroits |
| 9 | « le seuil de base 32 (`AbstractEntityAIBasic.java:425-428`) » | la **valeur** est `CitizenConstants.ACTIONS_UNTIL_DUMP = 32` (`CitizenConstants.java:166`) ; `:425-428` n'est que le getter qui la rend | `mod.rs`, `teacher.rs`, `state.rs` |
| 10 | `BuildingModules.java:414-416` pour le module `TEACHER_WORK` | `:414-417` (le `ModuleProducer` ferme à 417) | `facts.rs`, `teacher.rs` |
| 11 | `Progress::advance` `src/research/progress.rs:291-318` | `:291-317` | `researcher.rs`, `MANQUANT.md` |

**Attribution supprimée.** `mod.rs` et `facts.rs` listaient `BuildingSchool.java`
(`getRandomPlaceToSit`) parmi « les classes que lisent » les deux métiers. **Faux** :
`getRandomPlaceToSit` (`BuildingSchool.java:124-144`) n'est appelé que par
`EntityAIWorkPupil.java:95` et par la validation `PUPIL_NO_CARPET`
(`InteractionValidatorInitializer.java:177-179`). Le professeur déclare `BuildingSchool` comme
sa hutte (`EntityAIWorkTeacher.java:218-222`) et lit ses racks par `InventoryUtils`, mais
**n'appelle aucune méthode de la classe**. La mention est remplacée par ce que la classe
apprend vraiment au métier : un `PUPIL_NO_CARPET` (école sans tapis) est une école où
personne ne s'assoit, donc la boucle `NoPupil` de `decide` (`:104-114`) — pas un refus du
professeur, un cas vide.

**Une précision ajoutée, pas une correction.** `InventoryUtils.hasBuildingEnoughElseCount`
est appelé avec `count = 1` et **rend dès que `totalCount >= count`** (`:797-800`) : ce n'est
pas un compte de stock mais un plancher. Les deux usages de `decide` sont des tests de zéro
(`:93`, `:98`), donc le comportement du port est juste — mais la doc du champ
`paper_in_building` dit maintenant qu'un appelant qui l'afficherait comme un stock
mentirait.

---

## 5. Tests : ce qui a été corrigé, et pourquoi c'est le test qui avait tort

Aucun test n'a été réécrit « pour passer ». Quatre tests existants corrigés et trois neufs,
chacun avec sa ligne Java :

| Test | Ce qu'il affirmait | Ce que dit le Java |
| --- | --- | --- |
| `researcher.rs` `mana_comes_back_only_from_offline_time_and_caps_at_the_level` | une heure = `3_600_000` (ms) → plafond 11 | `Colony.java:507` divise par 1000 : une heure = `3_600` s → 7 (et 10 h → 11, qui garde le cas du plafond) |
| `mod.rs` `the_two_huts_are_measured…` (renommé) | rayon 7, strict, vérifié à 6 et 7 blocs | `EntityNavigationUtils.java:20` + `:123` : rayon 4, `<=` ; test réécrit à 4, 5 et en diagonale |
| `mod.rs` `the_dump_threshold_…` | `dump_due(trade, scene)` | `:411` : il faut l'état. Trois assertions de plus, aucune retirée |
| `mod.rs` `the_hand_over_…` | 5 raccords, `5 + 2` / `5 + 3` transitions | `:1215-1220` + `:1221` : **6** raccords, `6 + 2` / `6 + 3` ; le test vérifie en plus l'**ordre** des deux sorties de `INVENTORY_FULL` |
| `mod.rs` + 1 neuf | — | `nothing_dumps_from_inventory_full_itself` (`:411`), `a_paused_citizen_leaves_the_dump_for_paused_and_an_unpaused_one_for_idle` (`:1215-1221`) |
| `researcher.rs` + 1 neuf | — | `the_offline_refill_needs_a_level_three_university_and_a_full_hour` (`:183`, `Colony.java:503`) |

**Comptes mesurés** (`grep -c '#\[test\]'`) : `state.rs` 5, `facts.rs` 7, `researcher.rs` 10,
`teacher.rs` 17, `mod.rs` 9, `tests.rs` 10 — **58 au total**, contre 55 avant.
`RAPPORT.md` §5 est mis à jour avec ces chiffres.

---

## 6. Le tableau complet

Verdicts : **fidèle** (rien à faire), **divergent-corrigé** (§3), **absent** (la règle Java
n'existait pas et je l'ai écrite), **partiel** (une partie seulement était portée).

### 6.1 Les deux tables et les décisions

| # | Rust (fichier:ligne) | Java (fichier:ligne) | Verdict |
| ---: | --- | --- | --- |
| 1 | `state.rs:41` `EduState::Study` / `Teach` | `AIWorkerState.java:439` / `:622` | fidèle |
| 2 | `state.rs:96` `okay_to_eat` (`STUDY(true)`, `TEACH(true)`) | `AIWorkerState.java:439`, `:622`, `AbstractAISkeleton.java:126-129` | fidèle |
| 3 | `researcher.rs:249` `register` — `START_WORKING` 20, `STUDY` 20 | `EntityAIWorkResearcher.java:51-52` | fidèle |
| 4 | `mod.rs:258` `register_handover` — `IDLE → entrée`, taux 1 | `:50` / `EntityAIWorkTeacher.java:76` | fidèle |
| 5 | `teacher.rs:298` `register` — `START_WORKING`, `DECIDE`, `TEACH` à 20 | `EntityAIWorkTeacher.java:77-79` | fidèle |
| 6 | `mod.rs:116` `TICKS_SECOND = 20` | `Constants.java:21` | fidèle |
| 7 | cadence : cible à 20, machine à `ENTITY_AI_TICKRATE` 5 → 1 passe / 20 ticks de jeu | `AbstractEntityCitizen.java:64`, `:417`, `TickingTransition.java:118-121` | fidèle |
| 8 | `researcher.rs:103` `start_working` — hutte, puis étagère, puis `STUDY` | `EntityAIWorkResearcher.java:112-125` | fidèle |
| 9 | `researcher.rs:124` `study` — ordre marche / recherche / comptabilité | `:68-105` | fidèle |
| 10 | `researcher.rs:124` — `walkDelay += 20` sous `STUDY_DELAY`, `return getState()` | `:75-79` | fidèle |
| 11 | `researcher.rs:68` `STUDY_DELAY = 1200` | `:24` | fidèle |
| 12 | `researcher.rs:72` `XP_PER_STUDYPOS = 2.0` | `:29` | fidèle |
| 13 | branche recherche : liste vide **ou** mana 0 → rien, et la passe paie quand même | `:84`, `:99-103` | fidèle |
| 14 | `memory.researcher.mana -= 1` une fois par passe qui avance | `:96` (`reduceCurrentMana`) | fidèle |
| 15 | `ResearcherFacts::book_shelf` jamais absent (étagère = hutte si liste vide) | `BuildingUniversity.java:115-128` | fidèle |
| 16 | `researcher.rs:182` `mana_cap_seconds` | `JobResearch.java:82` | fidèle |
| 17 | `researcher.rs:227` `mana_after_offline` — unité **secondes** | `JobResearch.java:74-89`, `Colony.java:507` | **divergent-corrigé** (§3.2) |
| 18 | `researcher.rs:196` `offline_mana_applies` — niveau ≥ 3 et > 1 h | `BuildingUniversity.java:48`, `:183`, `Colony.java:503` | **absent → ajouté** (§3.3) |
| 19 | `teacher.rs:92` `start_working` — hutte, puis `DECIDE` | `EntityAIWorkTeacher.java:229-236` | fidèle |
| 20 | `teacher.rs:111` `decide` — papier demandé si total 0, **sans return** | `:91-96` | fidèle |
| 21 | `teacher.rs:111` — papier dans la hutte seulement → `GATHERING_REQUIRED_MATERIALS`, `needsCurrently = 16` | `:98-102` | fidèle |
| 22 | `teacher.rs:111` — élève assis choisi par tirage fourni | `:104-112` | fidèle |
| 23 | `teacher.rs:111` — rien → `START_WORKING` (la boucle) | `:114` | fidèle |
| 24 | `facts.rs:140`/`:173` `Pupil::teachable` = bébé **et** assis **et** `JobPupil` | `:106-107` | fidèle |
| 25 | `teacher.rs:158` `teach` — élève nul / debout → `START_WORKING` | `:119-122` | fidèle |
| 26 | `teacher.rs:158` — marche vers l'élève non finie → `getState()` | `:125-128` | fidèle |
| 27 | `teacher.rs:254` `max_sitting_ticks` = `nextInt(mod/2) + mod/2` | `:133-134` | fidèle |
| 28 | `teacher.rs:236` `sitting_job_modifier` = `(int)(100 / max(1, Mana/2.0))` | `:133` | fidèle (garde `nextInt(0)` documentée) |
| 29 | `teacher.rs:84` `SIT_TICK_FACTOR = 20` (`SittingEntity.sitDown(…, max × 20)`) | `:136` | fidèle |
| 30 | `teacher.rs:158` — `sittingTicks++` **puis** comparaison | `:139-143` | fidèle |
| 31 | `teacher.rs:158` — re-assise si le siège a disparu, sans remettre le compteur | `:130-137` | fidèle (le tirage est refait : dit dans la doc) |
| 32 | `teacher.rs:158` — remise d'une feuille si prof en a **et** élève n'en a pas | `:151-160` | fidèle |
| 33 | `teacher.rs:88` `PAPER_PER_LESSON = 1` | `:158` | fidèle |
| 34 | `teacher.rs:282` `teach_xp` — trois facteurs, l'Intelligence est celle du **prof** | `:162-166` | fidèle (doc corrigée, elle disait « un élève d'Intelligence 12 ») |
| 35 | `teacher.rs:70` `TEACHER_XP = 0.1` | `:169` | fidèle |
| 36 | `teacher.rs:158` — compteurs remis à zéro, `pupil_to_teach` conservé | `:173-175` | fidèle |
| 37 | `teacher.rs:66` `ACTIONS_UNTIL_DUMPING = 50` | `:200-204` | fidèle |
| 38 | `mod.rs:202` — chercheur = seuil de base 32 | `CitizenConstants.java:166`, getter `AbstractEntityAIBasic.java:425-428` | fidèle (citation précisée) |
| 39 | `mod.rs:630` `dump_due` — quatre conditions dans l'ordre | `:409-416`, `AbstractAISkeleton.java:126-129` | **partiel → fidèle** (§3.4) |
| 40 | `mod.rs:604` `at_hut` — rayon et borne | `EntityNavigationUtils.java:20`, `:72`, `:123` | **divergent-corrigé** (§3.1) |
| 41 | `mod.rs:264` `afterDump` — `PAUSED` ou `IDLE` | `:1213-1222` | **absent → fidèle** (§3.5) |
| 42 | `mod.rs:258` — `NEEDS_ITEM → IDLE` | `:238`, `:736-739` | fidèle |
| 43 | `mod.rs:258` — `PAUSED → IDLE` | `:251` | fidèle |
| 44 | `mod.rs:258` — `GATHERING_REQUIRED_MATERIALS → START_WORKING` | `:242`, `:323-326` | fidèle |
| 45 | `facts.rs:49`/`:72` `InProgress::next_concludes` = `progress + 1 >= total` | `LocalResearch.java:55-73` | fidèle |
| 46 | `facts.rs:180` `paper_in_building` — plancher, pas un compte | `InventoryUtils.java:782-805`, `:797-800` | partiel (doc corrigée, code juste) |
| 47 | `state.rs:146` 16 refus, chacun sa ligne | les 16 branches, vérifiées une par une | fidèle |
| 48 | `mod.rs:350` `Effect` — 6 ordres | `:88-94`, `:100`, `:136`, `:155-159`, `:184-198`, `:214` | fidèle (table des écritures sans variant ajoutée) |
| 49 | `facts.rs:320`/`:331`/`:349` mémoire = champs d'IA + mana du job | `:34`, `:39`, `:55`, `:60`, `:65`, `JobResearch.java:34` | fidèle |
| 50 | `facts.rs:367` `EduScene` enveloppe `WorldFacts` | — (décision de port, `MANQUANT.md` §2) | fidèle au choix documenté |

### 6.2 Les quatre « cas vides », et le cinquième qui n'existait pas

| Cas | Java | Verdict |
| --- | --- | --- |
| Pas de recherche en cours | `:84` premier terme → la passe paie quand même (`:99-103`) | fidèle (`NoResearchInProgress`) |
| Mana à zéro | `:84` second terme → idem | fidèle (`NoMana`) |
| Pas d'étagère | `BuildingUniversity.java:115-128` rend la hutte : pas de refus, on étudie à la porte | fidèle, et le refus « pas de bibliothèque » **n'existe pas** en Java |
| Pas d'élève assis | `:104-114` → `START_WORKING`, boucle | fidèle (`NoPupil`) |
| Pas de papier du tout | `:93-96` demande, puis enseigne sans remettre de feuille | fidèle (`PaperMissing` + `NoPaper` sur la passe) |
| Pas de tapis dans l'école | `InteractionValidatorInitializer.java:177-179` est une validation de **l'élève** ; le prof n'en voit que la conséquence (personne assis) | fidèle via `NoPupil`, et dit dans la doc |
| Pas de hutte du tout | `walkToBuilding()` rend `true` quand `building == null` (`AbstractEntityAIBasic.java:759-763`) | inatteignable et donc sans objet : `initSafetyChecks` refuse de quitter `INIT` sans bâtiment (`:448-451`), et `WorldFacts.building` est toujours rempli — `at_hut` sur une hutte absente n'a pas de sens dans ce modèle. Fidèle par construction, à re-visiter le jour où une scène pourra n'avoir aucune hutte |

---

## 7. Ce que j'ai gardé, et pourquoi

- **La machine unique et le raccord à cinq… devenu six.** `Machine<S, F>` est monomorphe,
  une machine d'éducation ne peut pas contenir la table de base (`MANQUANT.md` §1). Je n'ai
  pas touché à ce choix : j'ai seulement complété le raccord là où Java a deux sorties.
- **Les tirages comme faits** (`draw`, `pupil_draw`, `sit_roll`). Java tire trois fois
  (`:86`, `:110`, `:134`) ; un port qui tire ne se rejoue pas. Rien à corriger, et j'ai
  ajouté la seule nuance qui manquait : quand le siège disparaît en pleine leçon, Java
  **retire** la durée (`:134`), donc un appelant qui veut le comportement du jeu répond un
  nouveau `sit_roll`.
- **Le clamping des niveaux négatifs** (`mana_level.max(0)`, `knowledge_level.max(0)`).
  Java ne le fait pas ; le port s'en écarte volontairement pour qu'une donnée corrompue ne
  donne pas une expérience négative. Documenté comme un écart assumé, pas comme une règle.
  Je ne l'ai pas retiré : c'est une garantie d'API, et la valeur Java est identique pour
  tout niveau légal.
- **La garde `half <= 0` de `max_sitting_ticks`.** Java lèverait
  `IllegalArgumentException` dans `nextInt(0)` ; la branche exige `Mana > 99`, hors du
  plafond de compétence. Garde conservée, bornes testées.
- **`NoFactsForTrade`**, le seul refus qui n'est pas une branche Java (`state.rs:228` le dit
  en clair avec `port:` en préfixe). Conservé : il distingue « rien à étudier » de « ce port
  ne sait pas ce que fait ce métier ».
- **`InventoryDumpDue`** : aucun `decide` ne le produit (le vidage est déclenché par la
  table de base, `:225`). Variant conservé et documenté comme tel plutôt que supprimé, pour
  que le message joueur existe le jour où un appelant branche `dump_due`.

---

## 8. Ce que je n'ai pas pu vérifier

1. **Que ça compile.** Consigne de session, et l'hôte a gelé deux fois. Le module est prêt :
   aucune API nouvelle hors `crate::ai`, aucune dépendance, `dump_due` et
   `mana_after_offline` sont les seules signatures changées et aucun module extérieur ne les
   appelle (`grep -rn "ai_work_06::" src/` : zéro hors du dossier). **À recompiler par
   l'orchestrateur.**
2. **`crate::ai::worker::at_hut` porte la même erreur de rayon, et quatre modules avec lui.**
   `src/ai/worker.rs:796`, `:1116`, `:1217`, `:1239` utilisent `is_living_at_site(…,
   WOKR_IN_BUILDING_DIST)` pour ce que Java fait avec `BUILDING_REACH_DIST = 4`; idem
   `src/ai_gather/mod.rs:534`, `src/ai_work_09/mod.rs:468`, `src/ai_work_11/mod.rs:462`,
   `src/ai_work_12/mod.rs:705`. **Hors de ma frontière d'écriture** : la correction exacte est
   d'ajouter `BUILDING_REACH_DIST: i32 = 4` à côté de `WOKR_IN_BUILDING_DIST` (`:101-103`) et
   de remplacer l'appel par `dist_sqr(...) <= 16` dans les cinq `at_hut` — mais chaque module
   doit décider pour son propre métier, et `crate::ai::worker` sert aussi
   `EntityUtils.isLivingAtSite` (`:501-505`), qui est une **autre** fonction Java (stricte,
   rayon `DEFAULT_RANGE_FOR_DELAY` = 4). Mélanger les deux serait pire que l'écart actuel :
   c'est à l'orchestrateur de trancher, pas à moi de réécrire cinq dossiers.
3. **`BuildingUniversity.onColonyTick` n'est pas porté** (§2) : c'est une horloge de bâtiment
   (`Colony.java:409`, `:494`), pas une décision d'IA. Un appelant qui branche
   `Effect::Studied` sur `Progress::advance` **sans** brancher cet équivalent fera avancer la
   recherche plus lentement que le jeu (1/60 s au lieu de 1/25 s + 1/60 s quand la mana est
   pleine). C'est écrit dans `MANQUANT.md` §6.
4. **`getRandomBookShelf` décrémente.** `BuildingUniversity.java:126` retire l'étagère de la
   liste quand elle n'est plus un `BOOKSHELVES` — une **écriture** dans l'état du bâtiment,
   pas une lecture. Le port ne reçoit qu'une position ; un appelant qui cite le jeu doit
   faire ce `remove` lui-même, sinon il retirera la même étagère morte à chaque passe.
   Non porté : c'est une mutation du bâtiment, pas une décision du métier.
5. **Le tirage de `SittingEntity.sitDown` et sa position exacte.** Le port donne
   `Effect::Sit { at: worker.blockPosition(), ticks }` ; Java calcule en plus la hauteur
   (`minY` des `AABB` du bloc, `SittingEntity.java:227-246`), refuse la position si elle est
   déjà occupée (`:219-222`) et oriente le regard sur les escaliers (`:252-258`). Demandé à
   l'appelant, pas décidé par le métier — l'`Effect` ne porte donc pas assez pour reproduire
   ces trois détails, et c'est dit dans `MANQUANT.md` §5.
6. **La priorité de compétence du chercheur.** `UNIVERSITY_WORK` (`BuildingModules.java:419-422`)
   déclare `Skill.Knowledge` en primaire et `Skill.Mana` en secondaire. `JobResearch` lit
   `Skill.Mana` et `Skill.Knowledge` **directement**, pas par `getPrimarySkillLevel()`. Le
   port n'a donc pas de dépendance à ce module pour le chercheur — vérifié, rien à corriger,
   mais la coïncidence n'est pas garantie par le type : si le module changeait de
   compétences, `JobResearch` suivrait et pas ce commentaire.
7. **Les effets de bord cosmétiques** (`setVisibleStatus`, `queueSound`, l'échelle du
   passager assis, `setPos(y + 1)` au lever) : listés dans la table de `Effect`
   (`mod.rs:333-346`) avec la ligne Java de chacun, mais non portés — aucun n'est une
   décision et aucun n'a de variant. Un appelant qui les ignore ne divergera pas sur l'état,
   seulement sur ce que le joueur voit.
