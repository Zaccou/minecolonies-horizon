# Audit T-0252 — les métiers qui tiquent sur une scène vide

Mesuré sur `bureau/integration`, commit **6ffe27e2** (`fusion T-0249`), le 11/12/2026.
Re-mesuré avant écriture, dans l'arbre d'intégration de ce ticket :

```
$ git rev-parse --short HEAD
6ffe27e2
$ git diff --stat 6ffe27e2..HEAD -- src/ai/worker.rs src/ai_work_03 src/ai_work_05
(vide)
```

Objet : chaque branche de `JobAi::tick` (`src/ai/worker.rs:1731`) construit une scène de
module puis la tique. Ce que la scène reçoit décide si la table peut décider ou si elle
décide sur du vide. Les métiers de chaque branche sont ceux de `JobAi::for_job`
(`src/ai/worker.rs:852-913`). Java se lit dans `/workspace/minecolonies-src` (lecture seule).

## Critères de verdict (adoptés pour cet audit, appliqués uniformément)

- **pleine** : la scène propre de l'appelant est passée entière au `tick` de la machine.
- **partielle** : les faits du monde de l'appelant (`WorldFacts`, ou champs extraits de
  `WorldFacts`, ou une variante `JobFacts` portée par `WorldFacts`) sont transmis, mais
  les faits propres au métier — et en général la mémoire — restent au défaut.
- **vide** : aucun fait du citoyen ni du monde n'est transmis (ni `WorldFacts` ni variante
  `JobFacts`). La mémoire conservée d'un tick à l'autre ne compte pas comme transmise :
  elle vient de la machine elle-même, pas de l'appelant.

## Lignes, dans l'ordre du `tick`

| branche | métier(s) | scène construite | transmis (réellement, depuis l'appelant) | reste au défaut | site Java qui exige le fait | verdict |
| --- | --- | --- | --- | --- | --- | --- |
| `src/ai/worker.rs:1732` (herd) | RabbitHerder, Shepherd, Stablemaster (`worker.rs:888-890`) | `ai.scene(scene.facts.clone())` → `src/ai_work_10/mod.rs:277-279`, puis `HerdScene::new` `src/ai_work_10/facts.rs:770-781` | `WorldFacts` entier de l'appelant | `pen: PenFacts::default()`, `draws: Draws::default()` (`facts.rs:774-775`), `job: trade.job_facts()` = faits métier par défaut (`src/ai_work_10/mod.rs:160-166`), `memory: HerdMemory::default()` à neuf (`facts.rs:777`) | `AbstractEntityAIHerder.java:675` (`building.getBuildingLevel()`) | **partielle** |
| `src/ai/worker.rs:1745` (agri) | Farmer, Fisherman, Florist (`worker.rs:865-867`) | `trade.scene(scene.facts.clone())` → `src/ai_work_08/mod.rs:137-143`, puis `AgriScene::farmer/fisherman/florist` `src/ai_work_08/facts.rs:358-376` | `WorldFacts` entier | `FarmerFacts::default()` / `FishermanFacts::default()` (`facts.rs:361`, `:369`), `FloristFacts::default()` via `FloristScene::new`, mémoire neuve, et `GoalAnswers::default()` passé au tick (`worker.rs:1747`) | `EntityAIWorkFarmer.java:212` (`building.getBuildingLevel() < 1`) | **partielle** |
| `src/ai/worker.rs:1757` (gather) | Lumberjack, Miner (`worker.rs:863-864`) | `ai.scene(scene.facts.clone())` → `src/ai_gather/mod.rs:435-437`, puis `GatherScene::new` `src/ai_gather/facts.rs:794-800` | `WorldFacts` entier | `job: trade.job_facts()` = `LumberjackFacts::default()` / `MinerFacts::default()` (`src/ai_gather/mod.rs:194-200`), `memory: GatherMemory::default()` à neuf | `EntityAIStructureMiner.java:224` (`building.getBuildingLevel() * MAX_BLOCKS_MINED`) | **partielle** |
| `src/ai/worker.rs:1771` (trade) | SwineHerder, Cook, Deliveryman (`worker.rs:868-870`) | scène conservée sur `JobAi` (`trade_scene`), rafraîchie en faits du monde à `worker.rs:1779` : `trade_scene.facts = scene.facts.clone()` ; au premier tick `ai.scene(WorldFacts::default())` (`worker.rs:1777`) | `WorldFacts` de l'appelant recopié à chaque tick ; mémoire et faits métier conservés entre ticks | au départ : `WorldFacts::default()` (`worker.rs:987`, dans `start_trade`), `job: trade.job_facts()` par défaut (`src/ai_work_11/mod.rs:194-202`), `memory: TradeMemory::default()` (`src/ai_work_11/facts.rs:497-505`) ; jamais re-remplis ensuite côté métier | `EntityAIWorkCook.java:143` (`building.getBuildingLevel()`) | **partielle** |
| `src/ai/worker.rs:1800` (work) | Alchemist, Baker, Blacksmith (`worker.rs:871-873`) | scène conservée (`work_scene`), créée une fois dans `start_work` : `ai.scene()` (`worker.rs:1001`) → `src/ai_work_01/mod.rs:279-281` | **rien du tick** : ni `WorldFacts` ni hutte ni position ne sont jamais recopiés dans la scène gardée (contrairement à trade, `worker.rs:1779`) | `base: CraftFacts::default()` et `job: trade.facts()` par défaut (`mod.rs:280`, `:209-215`) ; seule la mémoire survit entre ticks (`Scene::new`, `src/ai_work_01/state.rs:387-394`) | `AbstractEntityAICrafting.java:736` (niveau de compétence, vitesse d'artisanat) et `:340` (recette remplissable) | **vide** |
| `src/ai/worker.rs:1823` (work03) | Fletcher, Glassblower, Mechanic (`worker.rs:882-884`) | `ai.scene()` → `src/ai_work_03/mod.rs:258-260` → `Scene::new(trade)` `src/ai_work_03/facts.rs:539-554` | **rien** : l'appel ne prend ni `WorldFacts` ni la scène de l'appelant | `base: CraftFacts::default()` (`facts.rs:542`), `smelter: SmelterFacts::default()` ou `None` (`:543-547`), `skills: Skills::new()` — onze compétences à zéro (`:548`), `memory: Memory::default()` (`:550`) | `AbstractEntityAICrafting.java:736` ; pour le souffleur, `AbstractEntityAIRequestSmelter.java:675` (fours selon le niveau primaire) | **vide** |
| `src/ai/worker.rs:1835` (edu) | Researcher, Teacher (`worker.rs:880-881`) | `ai.scene(scene.facts.clone())` → `src/ai_work_06/mod.rs:490-492`, puis `EduScene::new` `src/ai_work_06/facts.rs:383-391` | `WorldFacts` entier | `job: trade.job_facts()` = `ResearcherFacts::default()` / `TeacherFacts::default()` (`src/ai_work_06/mod.rs:193-198`), `memory: EduMemory::default()` à neuf | `EntityAIWorkTeacher.java:163` (niveau `Intelligence` dans le calcul d'XP) | **partielle** |
| `src/ai/worker.rs:1847` (production) | Planter, ChickenHerder, Cowboy (`worker.rs:874-876`) | `ai.scene(scene.facts.clone())` → `src/ai_work_09/mod.rs:368-370`, puis `WorkScene::new` `src/ai_work_09/facts.rs:604-611` | `WorldFacts` entier | `job: trade.job_facts()` par défaut (`src/ai_work_09/mod.rs:183-189`), `memory: WorkMemory::default()` à neuf | `EntityAIWorkPlanter.java:105` (`building.getBuildingLevel() < 1`) | **partielle** |
| `src/ai/worker.rs:1860` (craft) | Chef, Dyer, Crusher (`worker.rs:877-879`) | `Scene::new(trade.job_facts())` directement à `worker.rs:1861` → `src/ai_work_02/state.rs:477-484` | **rien** : même les `scene.facts` de l'appelant ne sont pas passés | `craft: CraftFacts::default()` (`state.rs:479`), `available: None` — donc aucune recette (`state.rs:482`), `job` = `SmelterFacts::default()` / `CrusherFacts::default()` (`src/ai_work_02/mod.rs:167-173`), `memory: TradeMemory::default()` | `AbstractEntityAIRequestSmelter.java:675` et `:122` (niveaux primaire/secondaire) ; `AbstractEntityAICrafting.java:340` (recette) | **vide** |
| `src/ai/worker.rs:1873` (service) | Enchanter, Healer, Undertaker (`worker.rs:885-887`) | `ai.scene(scene.facts.clone())` → `src/ai_work_12/mod.rs:616-618`, puis `ServiceScene::new` `src/ai_work_12/facts.rs:638-646` | `WorldFacts` entier | `job: trade.job_facts()` par défaut (`src/ai_work_12/mod.rs:212-218`), `memory: ServiceMemory::default()` à neuf | `EntityAIWorkEnchanter.java:141` (niveau primaire contre `building.getBuildingLevel()`) | **partielle** |
| `src/ai/worker.rs:1885` (work07) | NetherWorker, Beekeeper (`worker.rs:891-892`) | `ai.scene(scene.facts.clone())` → `src/ai_work_07/mod.rs:441-443`, puis `WorkScene::new` `src/ai_work_07/facts.rs:787-794` | `WorldFacts` entier (l'expérience est recopiée en sortie, `worker.rs:1888`, pas en entrée) | `job: self.blank.clone()` où `blank` vaut `trade.job_facts()` par défaut (`src/ai_work_07/mod.rs:430-432`), `memory: WorkMemory::default()` à neuf | `EntityAIWorkNether.java:263` (`getFirstFulfillableRecipe`) | **partielle** |
| `src/ai/worker.rs:1898` (work04) | Sawmill, Sifter, Smelter (`worker.rs:901-903`) | branche à trois sous-cas : `Scene::new(sift)` / `Scene::new(smelt)` sur la variante `scene.facts.job` si présente, sinon défaut (`worker.rs:1906-1925`) ; sawmill via `ai.tick(&scene.facts.job)` (`:1928`) → `src/ai_work_04/trade_ai.rs:155-187` | structurellement : la variante `JobFacts::Sawmill/Sifter/Smelter` portée par `WorldFacts` (`src/ai/facts.rs:971-976`) — **mais aucun appelant de production ne la remplit** (voir § appelant amont) | sinon `CraftFacts::default()` / `SiftFacts::default()` / `SmelterFacts::new()` (`trade_ai.rs:160-182`) ; mémoire toujours neuve et jetée à la fin du tick | `EntityAIWorkSifter.java:128` (`getFirstFulfillableRecipe`) ; `AbstractEntityAICrafting.java:340` | **partielle** (canal prévu, jamais alimenté en production) |
| `src/ai/worker.rs:1940` (work05) | StoneMason, StoneSmeltery (`worker.rs:904-905`) | `ai.tick()` sans argument → `src/ai_work_05/trade_ai.rs:173-184` construit sa scène seul | **rien** : ni `WorldFacts`, ni variante `JobFacts` | `CraftFacts::default()` (`trade_ai.rs:177`) pour le tailleur ; `Scene::chef(SmelterFacts::default())` (`:182`) pour le four à pierre | classes filles de `AbstractEntityAICrafting` / `AbstractEntityAIRequestSmelter` : `:340` (recette), `AbstractEntityAIRequestSmelter.java:675` | **vide** |
| `src/ai/worker.rs:1950` (guard) | Knight, Ranger, Marksman, Huscarl, Druid, Cavalry (`worker.rs:893-898`) | `ai.scene_from(&scene.facts)` → `src/entity_ai/guard.rs:682-684`, puis `Scene::from_world` `src/entity_ai/guard.rs:210-226` | extraits de `WorldFacts` : `at: world.worker.at`, positions de hutte, `has_tool: world.building.citizen_has_tool` (`guard.rs:217-220`) | tout le reste de `GuardFacts::default()` (`src/entity_ai/facts.rs:938` : santé, maladie, timers, cible, rallye…) ; mémoire au défaut sauf `last_action_pos` (`guard.rs:212-215`) | `AbstractEntityAIGuard.java:278` (niveau `Adaptability`) | **partielle** |
| `src/ai/worker.rs:1963` (training) | ArcherTraining, CombatTraining (`worker.rs:899-900`) | `ai.scene_from(&scene.facts)` → `src/entity_ai/training.rs:496-505` | extraits de `WorldFacts` : `at: world.worker.at` et `setup: world.building.citizen_has_tool` (`training.rs:499-500`) | le reste de `TrainingFacts::default()` et `Scene::default()` (`training.rs:501-503`) | `EntityAICombatTraining.java:219` (`building.getBuildingLevel()`) | **partielle** |
| `src/ai/worker.rs:1976` (concrete) | ConcreteMixer (`worker.rs:906`) | `ai.scene()` → `src/ai_work_13/mod.rs:159-161` → `Scene::new(ConcreteFacts::default())` `src/ai_work_13/facts.rs:273-281` | **rien** | `facts: ConcreteFacts::default()` (recette, hutte, position…), `memory: Memory::default()`, `parent_answer: None` (`facts.rs:274-280`) | `AbstractEntityAICrafting.java:340` (`getFirstFulfillableRecipe`) | **vide** |
| `src/ai/worker.rs:1988` (study) | Student (`worker.rs:907`) | `ai.scene(scene.facts.clone())` → `src/ai_study/mod.rs:334-336` | `WorldFacts` entier | `job: StudyFacts::default()` (`mod.rs:335`) : étagère à l'origine, aucun objet d'étude, tirages à zéro (`src/ai_study/facts.rs:140-143`), mémoire neuve | `EntityAIStudy.java:161` (`tryLevelUpIntelligence` lit le niveau d'`Intelligence`) | **partielle** |
| `src/ai/worker.rs:2000` (pupil) | Pupil (`worker.rs:908`) | `PupilScene::new(PupilFacts::default())` puis `pupil_scene.world = scene.facts.clone()` (`worker.rs:2001-2003`) → `src/ai_work_05/facts.rs:234-242` | `WorldFacts` recopié après construction (`worker.rs:2003`) | `facts: PupilFacts::default()` (tapis, papier, tirage) passé à `worker.rs:2002`, `memory: PupilMemory::default()` (`facts.rs:238`) | `EntityAIWorkPupil.java:181` (niveau `Intelligence`) | **partielle** |
| `src/ai/worker.rs:2014` (quarrier) | Quarrier (`worker.rs:909`) | `ai.scene()` → `src/quarrier/mod.rs:366-368` (`Scene::default()`) → `src/quarrier/facts.rs:219-226` | **rien** | `facts: QuarrierFacts::default()` : `quarry: None` (`facts.rs:124`), `miner_hut` à l'origine (`:134`), `work_order: None` (`:136`), blueprint et progression au défaut ; `memory: QuarrierMemory::default()` | `EntityAIQuarrier.java:142` (`building.getPosition()` dans le work order du puits) | **vide** |
| `src/ai/worker.rs:2027` (fallback) | Composter, Builder (`worker.rs:855-862`) | `self.machine.tick(scene)` (`worker.rs:2027`) : la scène de l'appelant elle-même | la scène propre de l'appelant, entière (`scene.memory` comprise, remise à `None` pour le refus à `worker.rs:2026`) | rien au niveau de la branche ; ce que l'appelant y a mis (variantes `JobFacts::Composter/Builder`, `src/ai/facts.rs:966-968`) | `AbstractEntityAIBasic.java:191` (hutte de la bonne classe) | **pleine** |

`Job::Placeholder` n'a aucune branche : `for_job` le rend en `Err(Unported)`
(`worker.rs:910`), il ne tique jamais.

## Les trois comptes

- **Branches** : 20 au total (19 `if let` + le fallback) = **1 pleine, 13 partielles, 6 vides**.
- **Métiers** derrière chacune : **2 pleines** (Composter, Builder) ;
  **34 partielles** ; **13 vides**. Total 49 métiers portés, + `Placeholder` non porté = 50
  variantes de `Job` (vérifié sur l'énumération `src/jobs/job.rs:45`, bloc `jobs!`).
- **File des métiers vides** (13) : Alchemist, Baker, Blacksmith (work),
  Fletcher, Glassblower, Mechanic (work03), Chef, Dyer, Crusher (craft),
  StoneMason, StoneSmeltery (work05), ConcreteMixer (concrete), Quarrier (quarrier).

## Caveat : ce que l'appelant amont met réellement dans `WorldFacts`

« Transmis » ci-dessus décrit la branche. En production, l'appelant de `JobAi::tick` est
`Saved::job_ai_reporting` (`src/wire_tick/citizen.rs:649`), qui reconstruit
`ai.scene(self.hut_facts(facts))` :

- hors hook, `Saved::job_ai` passe `WorldFacts::default()` (`citizen.rs:613-617`) ;
- dans le hook, `host_facts`/`facts_of` ne mettent que `worker.at`
  (`citizen.rs:997-1001`, `:1035-1056`) — aucune variante `JobFacts` n'y est jamais
  écrite, et `WorldFacts` n'a de toute façon aucun champ de métier hors `job`
  (`src/ai/facts.rs:994-1005`) ;
- `hut_facts` (`citizen.rs:634-644`) ajoute la position de hutte portée par le citoyen
  et le plafond d'outil dérivé du niveau de hutte.

Donc pour les branches partielles, le `WorldFacts` réellement reçu en production se
réduit à la position, à la hutte et au plafond d'outil ; et pour work04, la variante
`JobFacts` reste toujours au défaut (`Unported`), faute d'appelant qui la remplisse.
Pour les branches vides, même ces trois faits sont jetés ou jamais recopiés (cas work,
scène gardée dès `start_work`).

## Deuxième question : `Saved::skills` est-il lu par une règle d'IA ?

La feuille persistante (`Saved::skills`, `src/wire_tick/citizen.rs:444`) est créditée à
chaque tick (`credit_scene_experience`, `citizen.rs:702-727` : lecture du contexte à
`:717`, écriture `&mut self.skills` à `:722`). Est-elle lue par une règle ?

Comptage sur tout `src/`, commande du ticket puis exclusion des tests
(`tests.rs` et tout ce qui suit un `#[cfg(test)]` dans le même fichier) :

```
$ grep -rn '\.skills' src --include='*.rs' | wc -l
51
(22 lectures hors tests ; 29 lignes écartées : 8 dans src/ai_work_03/tests.rs,
21 après #[cfg(test)])
```

Les 22 lignes hors tests se décomposent ainsi :

- **12 lectures de règles, mais de la `Skills` locale à la scène, jamais de la feuille
  persistante** : `src/ai_work_02/crusher.rs:203`, `src/ai_work_02/facts.rs:471`, `:487`,
  `:723`, `:724`, `src/ai_work_02/smelter.rs:579`, `src/ai_work_02/state.rs:516`, `:832`
  (champs `skills` de `SmelterFacts`/`CrusherFacts`, `src/ai_work_02/facts.rs:368`, `:596`,
  toujours au défaut sur la branche craft) ; `src/ai_work_03/facts.rs:560`,
  `src/ai_work_03/smelter.rs:281`, `:476`, `:663` (`scene.skills`, toujours
  `Skills::new()` à zéro sur la branche work03, `src/ai_work_03/facts.rs:548`).
- **5 faux positifs** : `src/ai_work_03/facts.rs:383`, `:394` et
  `src/entity/derived.rs:121`, `src/commands/citizen_admin/target.rs:365` appellent
  `employment.skills()` (la paire primaire/secondaire d'un module de hutte, pas une
  feuille) ; `src/ai_work_03/mod.rs:68` est un exemple dans la doc du module.
- **5 accès à la feuille persistée, hors règles d'IA** : contexte XP et écriture du
  crédit (`src/wire_tick/citizen.rs:717`, `:722`), sérialisation
  (`src/wire_tick/citizen.rs:798`, `src/entity/data.rs:382`), et vitesse de marche du
  citoyen (`src/entity/derived.rs:98`, `citizen.skills.level(...)` dans le calcul de
  bonus de `JobLumberjack`/`JobDeliveryman`/`JobHealer` — pas une décision d'IA métier).

**Réponse : aucune règle d'IA ne lit `Saved::skills`.** Le compte des lectures de la
feuille persistante par des règles est **zéro** — il n'existe d'ailleurs aucun canal pour
le faire : `WorldFacts` n'a pas de champ `skills` (`src/ai/facts.rs:994-1005`), et aucun
appelant ne recopie `Saved::skills` dans une scène. Les deux familles qui lisent des
compétences (work02, work03) lisent un champ local laissé au défaut (zéros) par leurs
branches vides ci-dessus. La feuille est lue pour créditer l'XP (`citizen.rs:717`),
écrire le crédit (`:722`), la sérialiser (`:798`) et dériver la vitesse de marche
(`derived.rs:98`) — jamais injectée dans une scène.
