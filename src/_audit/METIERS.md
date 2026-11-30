# METIERS — les 39 métiers que `JobAi::for_job` ne porte pas

Mesure du **30/11/2026** sur l'arbre de `bureau/T-0079-chaque-m-tier-non-c-bl-a-sa-ligne-module`,
base `c33a06c1f71b`. Chaque ligne porte son `fichier:ligne` ou la commande `grep` qui la prouve
(quand elle rend **0**, c'est écrit « → 0 »). Le code n'a pas été compilé : cette mesure est une
lecture, la porte `hz-clone` reste le juge.

## 1. Ce que la mesure rend

```sh
awk 'NR>82 && /=> "/{n++} END{print n}' src/jobs/job.rs   # 50 variantes de Job (jobs! ouvre :82)
grep -n 'pub fn for_job'                 src/ai/worker.rs # 628
grep -n 'other => return Err(Unported'   src/ai/worker.rs # 648
```

Les 11 branches portées, une par ligne, `src/ai/worker.rs:631-647` :

| # | Métier | Branche |
| ---: | --- | --- |
| 1 | `Job::Composter` | `:631` |
| 2 | `Job::Builder` | `:635` |
| 3 | `Job::Farmer` | `:639` |
| 4 | `Job::Fisherman` | `:640` |
| 5 | `Job::Florist` | `:641` |
| 6 | `Job::SwineHerder` | `:642` |
| 7 | `Job::Cook` | `:643` |
| 8 | `Job::Deliveryman` | `:644` |
| 9 | `Job::Alchemist` | `:645` |
| 10 | `Job::Baker` | `:646` |
| 11 | `Job::Blacksmith` | `:647` |

`50 − 11 = 39` métiers à classer — le compte annoncé par le ticket, re-mesuré ici.

**La contrainte structurelle qui fabrique tous les « ce qui manque » ci-dessous.**
`JobAi` (`src/ai/worker.rs:485`) n'a que **trois** emplacements de machine de métier —
`agri` (`ai_work_08`), `trade` (`ai_work_11`), `work` (`ai_work_01`) — et `JobAi::tick`
(`:817`) n'a que trois passes correspondantes. Câbler un module qui n'est pas l'un de
ces trois-là demande donc : un champ, un `start_*` (modèle `start_work`, `:688`), une passe dans
`tick`, une branche `for_job`. `src/wire_tick/citizen.rs:467` n'a rien à changer : sa
branche `Ok` tique déjà n'importe quel `JobAi` ; elle ne connaît pas les modules.

Les états : **en vol** = module écrit, ticket ouvert ailleurs ; **pret** = module + machine
+ tests, le câblage est mécanique (aucune règle de métier à écrire) ; **partiel** = module
présent mais il manque la machine ou la clé `Trade`, donc le câblage demande d'abord du
code ; **absent** = aucun module.

Le ticket dit « seule la branche `for_job` manque » : c'est vrai des neuf branches
portées qui remplissent l'un des trois emplacements (`Farmer` à `Blacksmith`,
`:639-647`) ; `Composter` et `Builder` (`:631-638`) enregistrent dans la machine de base
`ai.machine` et n'ont donc pas eu besoin d'un champ. Pour tout autre module, `JobAi`
(`:485`) n'a aucun champ où poser la machine : « pret » veut donc dire « champ +
`start_*` + passe `tick` + branche », quatre lignes **mécaniques**, jamais une règle —
c'est le trio de dépendance que le ticket nomme lui-même (étape 4).

## 2. Le tableau — 39 lignes, une par métier non porté

Les numéros de la colonne « ticket suivant » après T-0079 sont des **propositions** : ils
nomment le lot à ouvrir (3 métiers par module, comme T-0069/T-0071), ils ne sont pas ouverts.

| Métier (`Job` / `path`) | État | Module | Preuve | Ce qui manque | Ticket suivant | Dépendance |
| --- | --- | --- | --- | --- | --- | --- |
| `Job::Chef` (`chef`) | en vol | `ai_work_02` | `src/ai_work_02/mod.rs:102` (`Trade::Chef`) ; `grep -n 'Job::Chef' src/ai/worker.rs` → 0 | la branche `for_job` ; T-0071 la tient | T-0071 | `ai/worker.rs` + `ai_work_02` |
| `Job::Dyer` (`dyer`) | en vol | `ai_work_02` | `src/ai_work_02/mod.rs:104` ; `grep -n 'Job::Dyer' src/ai/worker.rs` → 0 | idem | T-0071 | `ai/worker.rs` + `ai_work_02` |
| `Job::Crusher` (`crusher`) | en vol | `ai_work_02` | `src/ai_work_02/mod.rs:106` ; `grep -n 'Job::Crusher' src/ai/worker.rs` → 0 | idem | T-0071 | `ai/worker.rs` + `ai_work_02` |
| `Job::Planter` (`planter`) | en vol | `ai_work_09` | `src/ai_work_09/mod.rs:139` (`WorkTrade::Planter`) ; `grep -n 'Job::Planter' src/ai/worker.rs` → 0 | la branche `for_job` ; T-0069 la tient | T-0069 | `ai/worker.rs` + `ai_work_09` |
| `Job::ChickenHerder` (`chickenherder`) | en vol | `ai_work_09` | `src/ai_work_09/mod.rs:141` ; `grep -n 'Job::ChickenHerder' src/ai/worker.rs` → 0 | idem | T-0069 | `ai/worker.rs` + `ai_work_09` |
| `Job::Cowboy` (`cowboy`) | en vol | `ai_work_09` | `src/ai_work_09/mod.rs:143` ; `grep -n 'Job::Cowboy' src/ai/worker.rs` → 0 | idem | T-0069 | `ai/worker.rs` + `ai_work_09` |
| `Job::Fletcher` (`fletcher`) | pret | `ai_work_03` | `src/ai_work_03/facts.rs:261` (`Trade::Fletcher`) ; machine `src/ai_work_03/mod.rs:251` ; 73 `#[test]` dans `src/ai_work_03/` | 4ᵉ emplacement + `start_work03` + passe `tick` + branche `for_job` | T-0080 | `ai/worker.rs` + `wire_tick/citizen.rs` + `ai_work_03` |
| `Job::Glassblower` (`glassblower`) | pret | `ai_work_03` | `src/ai_work_03/facts.rs:263` ; tests `src/ai_work_03/tests.rs:159` | idem ; il est le seul des trois à atteindre les 4 états de four | T-0080 | idem |
| `Job::Mechanic` (`mechanic`) | pret | `ai_work_03` | `src/ai_work_03/facts.rs:265` ; `src/ai_work_03/tests.rs:290` | idem | T-0080 | idem |
| `Job::StoneMason` (`stonemason`) | pret | `ai_work_05` | `src/ai_work_05/mod.rs:129` ; machine `src/ai_work_05/crafting_shop.rs:800` (`machine()` rend `Some(bench_machine())`) ; 61 tests | 4ᵉ emplacement + `start_craft05` + `tick` + branche `for_job` | T-0081 | `ai/worker.rs` + `wire_tick/citizen.rs` + `ai_work_05` |
| `Job::Pupil` (`pupil`) | pret | `ai_work_05` | `src/ai_work_05/mod.rs:131` ; machine `src/ai_work_05/pupil.rs:626` (`ai() -> Machine<PupilState, PupilScene>`) ; tests `tests.rs:84` | idem | T-0081 | idem |
| `Job::StoneSmeltery` (`stonesmeltery`) | partiel | `ai_work_05` | `src/ai_work_05/mod.rs:127` — le métier **est** dans le `Trade` ; **pas de machine** : `src/ai_work_05/crafting_shop.rs:798-801`, `machine()` rend `Some` pour `Stonemason` et **`None` pour `StoneSmeltery`** ; `src/ai_work_05/MANQUANT.md:109` : « `Trade::StoneSmeltery` n'a pas de machine complète ici » ; 61 tests | la table de four (les sept cibles d'`AbstractEntityAIRequestSmelter`, portées en fonctions dans `ai_work_02/smelter.rs:73` et `ai_work_03/smelter.rs:588`) doit d'abord être composée dans une machine à états propre au métier ; ensuite 4ᵉ emplacement + `start_*` + `tick` + branche `for_job` | T-0081 | `ai/worker.rs` + `ai_work_05` + `wire_tick/citizen.rs` |
| `Job::Researcher` (`researcher`) | pret | `ai_work_06` | `src/ai_work_06/mod.rs:142` (`EducationTrade::Researcher`) ; machine `mod.rs:483` ; 58 tests | 4ᵉ emplacement + `start_edu` + `tick` + branche `for_job` | T-0082 | `ai/worker.rs` + `wire_tick/citizen.rs` + `ai_work_06` |
| `Job::Teacher` (`teacher`) | pret | `ai_work_06` | `src/ai_work_06/mod.rs:144` ; tests `tests.rs:208` | idem | T-0082 | idem |
| `Job::NetherWorker` (`netherworker`) | pret | `ai_work_07` | `src/ai_work_07/mod.rs:108` (`WorkTrade::Nether`) ; `job()` `mod.rs:146` ; machine `mod.rs:415` ; 75 tests | 4ᵉ emplacement + `start_work07` + `tick` + branche `for_job` | T-0083 | `ai/worker.rs` + `wire_tick/citizen.rs` + `ai_work_07` |
| `Job::Beekeeper` (`beekeeper`) | pret | `ai_work_07` | `src/ai_work_07/mod.rs:110` ; `job()` `mod.rs:147` ; tests `tests.rs:59` | idem | T-0083 | idem |
| `Job::RabbitHerder` (`rabbitherder`) | pret | `ai_work_10` | `src/ai_work_10/mod.rs:101` (`HerdTrade::RabbitHerder`) ; machine `mod.rs:252` ; 80 tests | 4ᵉ emplacement + `start_herd` + `tick` + branche `for_job` ; le module n'a aucun `fn job() -> Job` (`grep -c 'fn job(self)' src/ai_work_10/*.rs` → 0) | T-0084 | `ai/worker.rs` + `wire_tick/citizen.rs` + `ai_work_10` |
| `Job::Shepherd` (`shepherd`) | pret | `ai_work_10` | `src/ai_work_10/mod.rs:103` ; tests `tests.rs:256` | idem | T-0084 | idem |
| `Job::Stablemaster` (`stablemaster`) | pret | `ai_work_10` | `src/ai_work_10/mod.rs:105` ; tests `tests.rs:273` | idem | T-0084 | idem |
| `Job::Enchanter` (`enchanter`) | pret | `ai_work_12` | `src/ai_work_12/mod.rs:114` (`ServiceTrade::Enchanter`) ; machine `mod.rs:603` ; 83 tests | 4ᵉ emplacement + `start_service` + `tick` + branche `for_job` | T-0085 | `ai/worker.rs` + `wire_tick/citizen.rs` + `ai_work_12` |
| `Job::Healer` (`healer`) | pret | `ai_work_12` | `src/ai_work_12/mod.rs:116` ; tests `tests.rs:36` | idem | T-0085 | idem |
| `Job::Undertaker` (`undertaker`) | pret | `ai_work_12` | `src/ai_work_12/mod.rs:118` ; tests `tests.rs:91` | idem | T-0085 | idem |
| `Job::Lumberjack` (`lumberjack`) | pret | `ai_gather` | `src/ai_gather/mod.rs:109` (`GatherTrade::Lumberjack`) ; machine `mod.rs:428` ; 90 tests — **hors `src/ai_work_*`**, ce que le brief ne cherchait pas | 4ᵉ emplacement + `start_gather` + `tick` + branche `for_job` | T-0086 | `ai/worker.rs` + `wire_tick/citizen.rs` + `ai_gather` |
| `Job::Miner` (`miner`) | pret | `ai_gather` | `src/ai_gather/mod.rs:112` (`GatherTrade::Miner`) ; machine `mod.rs:428` ; tests `src/ai_gather/tests.rs` | idem ; Java l'appelle `EntityAIStructureMiner` (`mod.rs:110-111`), pas `EntityAIWorkMiner` | T-0086 | idem |
| `Job::Sawmill` (`sawmill`) | partiel | `ai_work_04` | `src/ai_work_04/sawmill.rs:112` (`machine()`) ; `grep -rn 'enum Trade' src/ai_work_04/*.rs` → 0 | pas de `Trade` : le métier n'est atteignable par aucune clé ; + `JobFacts` (4ᵉ variante) et tick à deux machines | T-0087 | `ai/facts.rs` + `ai/worker.rs` + `wire_tick/citizen.rs` |
| `Job::Sifter` (`sifter`) | partiel | `ai_work_04` | `src/ai_work_04/sifter.rs:369` (`ai()`) ; `enum Trade` → 0 | idem ; `MANQUANT.md` §1 décrit le raccord exact | T-0087 | idem |
| `Job::Smelter` (`smelter`) | partiel | `ai_work_04` | `src/ai_work_04/smelter.rs:867` (`ai()`) ; `enum Trade` → 0 | idem | T-0087 | idem |
| `Job::Knight` (`knight`) | partiel | `entity_ai` | `src/entity_ai/guard.rs:546` (`machine()`) ; `src/manager_02/guard_type.rs:103` (clé `Job::Knight`) ; `grep -rn 'enum Trade' src/entity_ai/*.rs` → 0 | pas de `Trade` : la table de garde est unique et non indexée par `Job` ; + `GuardFacts` dans un `JobAi` | T-0088 | `ai/worker.rs` + `entity_ai/guard.rs` + `wire_tick/citizen.rs` |
| `Job::Ranger` (`ranger`) | partiel | `entity_ai` | `guard.rs:546` ; `manager_02/guard_type.rs:113` ; 299 tests dans `entity_ai` | idem | T-0088 | idem |
| `Job::Marksman` (`marksman`) | partiel | `entity_ai` | `guard.rs:546` ; `manager_02/guard_type.rs:123` | idem ; `JobMarksman` hérite de `JobRanger` en Java (`JobMarksman.java:12`) | T-0088 | idem |
| `Job::Huscarl` (`huscarl`) | partiel | `entity_ai` | `guard.rs:546` ; `manager_02/guard_type.rs:133` | idem ; `JobHuscarl` hérite de `JobKnight` (`JobHuscarl.java:9`) | T-0088 | idem |
| `Job::Druid` (`druid`) | partiel | `entity_ai` | `guard.rs:546` ; `manager_02/guard_type.rs:143` | idem + les 3 surcharges propres d'`EntityAIDruid` (84 lignes ; `EntityAIDruid.java:35`, `:46`, `:66`) : aucune n'est portée | T-0088 | idem |
| `Job::Cavalry` (`cavalry`) | partiel | `entity_ai` + `cavalry` | `src/entity_ai/cavalry.rs:288` (`stable_machine()`) ; `src/cavalry/mod.rs` (cheval) ; `manager_02/guard_type.rs:153` | pas de `Trade` ; le cheval est porté, la table de garde montée n'est pas indexée par `Job` | T-0088 | `ai/worker.rs` + `entity_ai/cavalry.rs` |
| `Job::ArcherTraining` (`archertraining`) | partiel | `entity_ai` | `src/entity_ai/training.rs:368` (`archer_machine()`) ; `grep -rn 'enum Trade' src/entity_ai/*.rs` → 0 | pas de `Trade` : machine atteignable seulement par son nom | T-0089 | `ai/worker.rs` + `entity_ai/training.rs` |
| `Job::CombatTraining` (`combattraining`) | partiel | `entity_ai` | `src/entity_ai/training.rs:406` (`combat_machine()`) ; `enum Trade` → 0 | idem | T-0089 | idem |
| `Job::ConcreteMixer` (`concretemixer`) | absent | — | `grep -rn 'Job::ConcreteMixer' src/ai_work_* src/ai_gather src/entity_ai` → 0 | module à écrire ; Java `EntityAIConcreteMixer` (`EntityAIConcreteMixer.java:29`) étend `AbstractEntityAICrafting`, dont la table **est déjà portée** (`ai_build::crafter`) — le delta est mince, comme les deux métiers de la pierre | T-0090 | `ai/worker.rs` + nouveau module |
| `Job::Quarrier` (`quarrier`) | absent | — | `grep -rn 'Job::Quarrier' src/ai_work_* src/ai_gather src/entity_ai` → 0 | module à écrire ; Java `EntityAIQuarrier` (`EntityAIQuarrier.java:61`) étend `AbstractEntityAIStructureWithWorkOrder`, table portée par `ai_build::builder` et le mineur de structure par `ai_gather/miner.rs` | T-0090 | `ai/worker.rs` + nouveau module |
| `Job::Student` (`student`) | absent | — | `grep -rn 'Job::Student' src/ai_work_* src/ai_gather src/entity_ai` → 0 | module à écrire ; Java `EntityAIStudy` (204 lignes, `EntityAIStudy.java:34`) est un but de citoyen (`AbstractEntityAISkill`), pas une table de métier : ce n'est pas un `ai_work_XX` à câbler | T-0091 | `entity_ai` + nouveau module |
| `Job::Placeholder` (`placeholder`) | absent | — | `grep -rn 'Job::Placeholder' src/ai_work_* src/ai_gather src/entity_ai` → 0 | **rien à câbler** : `JobPlaceholder.generateAI()` rend `null` en Java (`JobPlaceholder.java:29-31`) ; la ligne est là pour que le compte tombe à 50 | aucun | — |

## 3. Les comptes, recalculés depuis le tableau

| Classe | Nombre | Lignes du tableau |
| --- | ---: | --- |
| portés (`for_job`) | 11 | absents du tableau, §1 |
| en vol | 6 | Chef, Dyer, Crusher, Planter, ChickenHerder, Cowboy |
| pret | 17 | Fletcher, Glassblower, Mechanic, StoneMason, Pupil, Researcher, Teacher, NetherWorker, Beekeeper, RabbitHerder, Shepherd, Stablemaster, Enchanter, Healer, Undertaker, Lumberjack, Miner |
| partiel | 12 | Sawmill, Sifter, Smelter, StoneSmeltery, Knight, Ranger, Marksman, Huscarl, Druid, Cavalry, ArcherTraining, CombatTraining |
| absent | 4 | ConcreteMixer, Quarrier, Student, Placeholder |
| **lignes du tableau** | **39** | 6 + 17 + 12 + 4 |

Les deux identités que la porte peut rejouer :

- `39 lignes + 11 branches portées = 50` variantes de `Job` ;
- `33 à câbler + 6 en vol + 11 portés = 50` — le « en vol » n'est pas du travail à rouvrir.

## 4. Les six lots « pret » sont mécaniques, dans cet ordre

Le même geste pour `ai_work_03`, `06`, `07`, `10`, `12` et `ai_gather` : un champ
dans `JobAi` (`:485`), un `start_*` copié sur `start_work` (`:688`), une passe dans
`tick` (`:817`), une branche `for_job` (`:628`). Rien dans `wire_tick/citizen.rs` : sa
branche `Ok` (`:467`) tique déjà le `JobAi` qu'on lui rend. C'est pour cela que ces
17 lignes sont « pret » et non « partiel ».

`ai_work_05` est scindé pour la même raison : `StoneMason` et `Pupil` ont leur machine
(`crafting_shop.rs:800`, `pupil.rs:626`) et restent « pret » ; `StoneSmeltery` ne l'a
pas (`machine()` → `None`, `crafting_shop.rs:801`) et passe « partiel ».

## 5. Ce qui n'a pas pu être mesuré, et les réserves lues

- **Aucune compilation, aucun test lancé** : le ticket l'interdit et `src/_audit` n'est pas
  déclaré dans `src/lib.rs`. Les `grep -c '#[test]'` comptent des attributs, pas des tests
  qui passent.
- **`Stablemaster`** : la surcharge `EntityAIWorkStablemaster.tick()` (`:120-136`) n'est
  pas portée (`src/ai_work_10/MANQUANT.md:191`). Elle ne bloque pas le câblage (aucun état
  rendu), mais sans elle la laisse d'une monture survit à une sortie de
  `HERDER_GATHER_MOUNTS` : c'est une réserve du métier, pas du câblage.
- **T-0069 / T-0071 en vol** : je n'ai pas lu leur diff, seulement constaté à `c33a06c1f71b`
  que `src/ai/worker.rs` ne contient aucune des six branches (`grep` → 0 sur les six noms).
- **T-0066 (reprise d'état)** n'est pas mesuré : il ne change pas la liste des métiers.
- **`Druid`** : le partage entre `AbstractEntityAIGuard` (porté) et les 84 lignes
  d'`EntityAIDruid` est **DEDUIT** de trois `@Override` lus, pas d'une exécution.
- `AGENTS.md` était déjà modifié (ligne de base) avant mon premier commit : ce n'est pas
  mon diff de code, il ne doit pas compter comme « fichier de code touché ».
