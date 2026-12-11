# METIERS — 3 métiers sans bras `for_job` sur 50 variantes de `Job`

mesure sur bureau/integration — commit 3c3e8ed5, le 11/12/2026
(`git log -1 --format=%h bureau/integration` → `3c3e8ed5`, revérifié à l'écriture).
Cette branche est basée sur `9cff416c` ; les fichiers mesurés sont inchangés entre
les deux commits, donc les numéros de ligne ci-dessous valent sur les deux arbres :
`git diff --stat 9cff416c..bureau/integration -- src/jobs/job.rs src/ai/worker.rs src/_audit/METIERS.md`
→ vide. Chaque affirmation porte son `fichier:ligne` ou la commande qui la rend
(quand elle rend 0 ou rien, le résultat est recopié). Aucune compilation, aucun
test lancé : ticket d'audit, lecture seule.

## 1. Les comptes, rejoués

```sh
git log -1 --format=%h bureau/integration                          # 3c3e8ed5
awk '/^jobs! \{/{f=1;next} f&&/^\}/{f=0} f&&/=> "/{n++} END{print n}' src/jobs/job.rs  # 50
grep -n '^jobs! {' src/jobs/job.rs                                 # 82, variantes :83-132
grep -n 'pub fn for_job' src/ai/worker.rs                          # 831
grep -n 'other => return Err(Unported' src/ai/worker.rs           # 887
sed -n '831,887p' src/ai/worker.rs | grep -c 'Job::[A-Za-z]* =>'   # 47
sed -n '831,887p' src/ai/worker.rs | grep -c 'Job::Placeholder'    # 0
sed -n '831,887p' src/ai/worker.rs | grep -c 'Job::Cavalry'        # 0
sed -n '831,887p' src/ai/worker.rs | grep -c 'Job::Druid'          # 0
sed -n '831,887p' src/ai/worker.rs | grep -c 'register(&mut ai.machine)'  # 2
```

Identité mesurée : **50 variantes = 47 bras + 3 sans bras**
(`Placeholder`, `Cavalry`, `Druid`). C'est le compte du jour qui remplace
l'ancien titre de cette page. Le bloc `jobs!` ouvre à `src/jobs/job.rs:82` et
ses 50 variantes occupent `:83-132` (fermeture `:133`) ; `JobAi::for_job`
(`src/ai/worker.rs:831`) se termine sur
`other => return Err(Unported { job: other })` (`src/ai/worker.rs:887`).

## 2. Le tableau — 50 lignes, une par variante de `Job`

Ordre de déclaration de `Job::ALL` (`src/jobs/job.rs:82-133`). Colonne
« bras » : ligne du bras dans `JobAi::for_job`, ou le `grep` qui rend 0.
Colonne « module » : le module dont la table porte le métier (celui nommé
par le bras), ou la raison mesurée de l'absence de bras. Dernière colonne :
voir §3.

| Métier (`Job::…`, `src/jobs/job.rs:<ligne>`) | Bras `for_job` (`src/ai/worker.rs:<ligne>`) | Module de la table | `JobAi::at` ignore l'état sauvegardé ? |
|---|---|---|---|
| `Job::Placeholder` (`placeholder`), `src/jobs/job.rs:83` | aucun, `grep -c` ci-dessus → 0 | aucun : `JobPlaceholder.java:29-31` rend `null` (`generateAI`) | n/a, pas de bras (`Err` :887) |
| `Job::Alchemist` (`alchemist`), `src/jobs/job.rs:84` | `src/ai/worker.rs:850` | `crate::ai_work_01` (`Trade::Alchemist`) | oui |
| `Job::ArcherTraining` (`archertraining`), `src/jobs/job.rs:85` | `src/ai/worker.rs:876` | `crate::entity_ai::training` (`Trade::ArcherTraining`) | oui |
| `Job::Baker` (`baker`), `src/jobs/job.rs:86` | `src/ai/worker.rs:851` | `crate::ai_work_01` (`Trade::Baker`) | oui |
| `Job::Beekeeper` (`beekeeper`), `src/jobs/job.rs:87` | `src/ai/worker.rs:871` | `crate::ai_work_07` (`WorkTrade::Beekeeper`) | oui |
| `Job::Blacksmith` (`blacksmith`), `src/jobs/job.rs:88` | `src/ai/worker.rs:852` | `crate::ai_work_01` (`Trade::Blacksmith`) | oui |
| `Job::Builder` (`builder`), `src/jobs/job.rs:89` | `src/ai/worker.rs:838` | `crate::ai::builder` (`register`, `src/ai/builder.rs:360`) | non, machine de base |
| `Job::Cavalry` (`cavalry`), `src/jobs/job.rs:90` | aucun, `grep -c` ci-dessus → 0 | pas de bras à ce commit : la machine existe (`stable_machine`, `src/entity_ai/cavalry.rs:288`) mais aucun `Trade::Cavalry` (`grep -rn 'Trade::Cavalry' src/entity_ai src/ai src/cavalry` → 0) ; `src/entity_ai/mod.rs:123-125` | n/a, pas de bras (`Err` :887) |
| `Job::Chef` (`chef`), `src/jobs/job.rs:91` | `src/ai/worker.rs:856` | `crate::ai_work_02` (`Trade::Chef`) | oui |
| `Job::ChickenHerder` (`chickenherder`), `src/jobs/job.rs:92` | `src/ai/worker.rs:854` | `crate::ai_work_09` (`WorkTrade::ChickenHerder`) | oui |
| `Job::CombatTraining` (`combattraining`), `src/jobs/job.rs:93` | `src/ai/worker.rs:877` | `crate::entity_ai::training` (`Trade::CombatTraining`) | oui |
| `Job::Composter` (`composter`), `src/jobs/job.rs:94` | `src/ai/worker.rs:834` | `crate::ai::composter` (`register`, `src/ai/composter.rs:81`) | non, machine de base |
| `Job::ConcreteMixer` (`concretemixer`), `src/jobs/job.rs:95` | `src/ai/worker.rs:883` | `crate::ai_work_13` (table dite à `src/ai/worker.rs:1136-1137`) | oui |
| `Job::Cook` (`cook`), `src/jobs/job.rs:96` | `src/ai/worker.rs:848` | `crate::ai_work_11` (`Trade::Cook`) | oui |
| `Job::Cowboy` (`cowboy`), `src/jobs/job.rs:97` | `src/ai/worker.rs:855` | `crate::ai_work_09` (`WorkTrade::Cowboy`) | oui |
| `Job::Crusher` (`crusher`), `src/jobs/job.rs:98` | `src/ai/worker.rs:858` | `crate::ai_work_02` (`Trade::Crusher`) | oui |
| `Job::Deliveryman` (`deliveryman`), `src/jobs/job.rs:99` | `src/ai/worker.rs:849` | `crate::ai_work_11` (`Trade::Deliveryman`) | oui |
| `Job::Druid` (`druid`), `src/jobs/job.rs:100` | aucun, `grep -c` ci-dessus → 0 | pas de bras à ce commit : `src/entity_ai/druid.rs:14` (« does not wire the trade », aucun `Trade::Druid` dans l'énum `src/entity_ai/mod.rs:126`) ; test `src/ai/worker.rs:3647` attend `Err` | n/a, pas de bras (`Err` :887) |
| `Job::Dyer` (`dyer`), `src/jobs/job.rs:101` | `src/ai/worker.rs:857` | `crate::ai_work_02` (`Trade::Dyer`) | oui |
| `Job::Enchanter` (`enchanter`), `src/jobs/job.rs:102` | `src/ai/worker.rs:864` | `crate::ai_work_12` (`ServiceTrade::Enchanter`) | oui |
| `Job::Farmer` (`farmer`), `src/jobs/job.rs:103` | `src/ai/worker.rs:844` | `crate::ai_work_08` (`AgriTrade::Farmer`) | oui |
| `Job::Fisherman` (`fisherman`), `src/jobs/job.rs:104` | `src/ai/worker.rs:845` | `crate::ai_work_08` (`AgriTrade::Fisherman`) | oui |
| `Job::Fletcher` (`fletcher`), `src/jobs/job.rs:105` | `src/ai/worker.rs:861` | `crate::ai_work_03` (`Trade::Fletcher`) | oui |
| `Job::Florist` (`florist`), `src/jobs/job.rs:106` | `src/ai/worker.rs:846` | `crate::ai_work_08` (`AgriTrade::Florist`) | oui |
| `Job::Glassblower` (`glassblower`), `src/jobs/job.rs:107` | `src/ai/worker.rs:862` | `crate::ai_work_03` (`Trade::Glassblower`) | oui |
| `Job::Healer` (`healer`), `src/jobs/job.rs:108` | `src/ai/worker.rs:865` | `crate::ai_work_12` (`ServiceTrade::Healer`) | oui |
| `Job::Huscarl` (`huscarl`), `src/jobs/job.rs:109` | `src/ai/worker.rs:875` | `crate::entity_ai::guard` (`Trade::Huscarl`) | oui |
| `Job::Knight` (`knight`), `src/jobs/job.rs:110` | `src/ai/worker.rs:872` | `crate::entity_ai::guard` (`Trade::Knight`) | oui |
| `Job::Lumberjack` (`lumberjack`), `src/jobs/job.rs:111` | `src/ai/worker.rs:842` | `crate::ai_gather` (`GatherTrade::Lumberjack`) | oui |
| `Job::Marksman` (`marksman`), `src/jobs/job.rs:112` | `src/ai/worker.rs:874` | `crate::entity_ai::guard` (`Trade::Marksman`) | oui |
| `Job::Mechanic` (`mechanic`), `src/jobs/job.rs:113` | `src/ai/worker.rs:863` | `crate::ai_work_03` (`Trade::Mechanic`) | oui |
| `Job::Miner` (`miner`), `src/jobs/job.rs:114` | `src/ai/worker.rs:843` | `crate::ai_gather` (`GatherTrade::Miner`) | oui |
| `Job::NetherWorker` (`netherworker`), `src/jobs/job.rs:115` | `src/ai/worker.rs:870` | `crate::ai_work_07` (`WorkTrade::Nether`) | oui |
| `Job::Planter` (`planter`), `src/jobs/job.rs:116` | `src/ai/worker.rs:853` | `crate::ai_work_09` (`WorkTrade::Planter`) | oui |
| `Job::Pupil` (`pupil`), `src/jobs/job.rs:117` | `src/ai/worker.rs:885` | `crate::ai_work_05::PupilAi` (table dite à `src/ai/worker.rs:1163-1164`) | oui |
| `Job::Quarrier` (`quarrier`), `src/jobs/job.rs:118` | `src/ai/worker.rs:886` | `crate::quarrier` (table dite à `src/ai/worker.rs:1178-1179`) | oui |
| `Job::RabbitHerder` (`rabbitherder`), `src/jobs/job.rs:119` | `src/ai/worker.rs:867` | `crate::ai_work_10` (`HerdTrade::RabbitHerder`) | oui |
| `Job::Ranger` (`ranger`), `src/jobs/job.rs:120` | `src/ai/worker.rs:873` | `crate::entity_ai::guard` (`Trade::Ranger`) | oui |
| `Job::Researcher` (`researcher`), `src/jobs/job.rs:121` | `src/ai/worker.rs:859` | `crate::ai_work_06` (`EducationTrade::Researcher`) | oui |
| `Job::Sawmill` (`sawmill`), `src/jobs/job.rs:122` | `src/ai/worker.rs:878` | `crate::ai_work_04` (`Trade::Sawmill`) | oui |
| `Job::Shepherd` (`shepherd`), `src/jobs/job.rs:123` | `src/ai/worker.rs:868` | `crate::ai_work_10` (`HerdTrade::Shepherd`) | oui |
| `Job::Sifter` (`sifter`), `src/jobs/job.rs:124` | `src/ai/worker.rs:879` | `crate::ai_work_04` (`Trade::Sifter`) | oui |
| `Job::Smelter` (`smelter`), `src/jobs/job.rs:125` | `src/ai/worker.rs:880` | `crate::ai_work_04` (`Trade::Smelter`) | oui |
| `Job::Stablemaster` (`stablemaster`), `src/jobs/job.rs:126` | `src/ai/worker.rs:869` | `crate::ai_work_10` (`HerdTrade::Stablemaster`) | oui |
| `Job::StoneMason` (`stonemason`), `src/jobs/job.rs:127` | `src/ai/worker.rs:881` | `crate::ai_work_05` (`Trade::Stonemason`) | oui |
| `Job::StoneSmeltery` (`stonesmeltery`), `src/jobs/job.rs:128` | `src/ai/worker.rs:882` | `crate::ai_work_05` (`Trade::StoneSmeltery`) | oui |
| `Job::Student` (`student`), `src/jobs/job.rs:129` | `src/ai/worker.rs:884` | `crate::ai_study` (table dite à `src/ai/worker.rs:1148-1149`) | oui |
| `Job::SwineHerder` (`swineherder`), `src/jobs/job.rs:130` | `src/ai/worker.rs:847` | `crate::ai_work_11` (`Trade::SwineHerder`) | oui |
| `Job::Teacher` (`teacher`), `src/jobs/job.rs:131` | `src/ai/worker.rs:860` | `crate::ai_work_06` (`EducationTrade::Teacher`) | oui |
| `Job::Undertaker` (`undertaker`), `src/jobs/job.rs:132` | `src/ai/worker.rs:866` | `crate::ai_work_12` (`ServiceTrade::Undertaker`) | oui |

Lectures des trois lignes sans bras, à ce commit :

- `Placeholder` : rien à câbler, `generateAI()` rend `null`
  (`JobPlaceholder.java:29-31`, lu dans l'arbre Java en lecture seule).
- `Cavalry` : aucun bras et aucun `Trade::Cavalry` (`grep` → 0 ci-dessus,
  énum des gardes `src/entity_ai/mod.rs:126`), alors que la machine de
  stable existe (`src/entity_ai/cavalry.rs:288`). Autrement dit, au commit
  mesuré le travail qui câblerait ce métier n'est pas dans cet arbre.
- `Druid` : aucun bras, aucun `Trade::Druid` ; le fichier du métier dit
  lui-même qu'il ne câble pas le métier (`src/entity_ai/druid.rs:14`) et un
  test attend le refus (`src/ai/worker.rs:3647`). Même conclusion : pas
  dans cet arbre au commit mesuré.

## 3. `JobAi::at` et l'état sauvegardé ignoré — compte re-mesuré : 45

`JobAi::at` (`src/ai/worker.rs:917-921`) construit l'AI par `for_job` puis
applique l'état sauvegardé à la seule machine de base :
`ai.machine.set_state(state)` (`src/ai/worker.rs:919`). C'est le seul
`set_state` du fichier (`grep -n 'set_state' src/ai/worker.rs` → `:919`
uniquement). L'appelant réel est `src/wire_tick/citizen.rs:512`
(`JobAi::at(job, self.worker)`).

Conséquence structurelle, rejouée bras par bras :

- **2 métiers reprennent l'état** : `Composter` et `Builder`, les deux
  seuls bras qui enregistrent leur table dans `ai.machine`
  (`register(&mut ai.machine)`, `src/ai/worker.rs:836` et `:840` ;
  signatures `src/ai/composter.rs:81`, `src/ai/builder.rs:360`). Le
  compteur du §1 rend 2 pour ce motif.
- **45 métiers ignorent l'état sauvegardé** : tous les autres bras
  appellent un `start_*` qui range la machine du métier dans un champ
  dédié de `JobAi` (jamais `ai.machine`), construite neuve à son état
  d'entrée par `for_job`. L'argument `state` de `at` ne lui est jamais
  appliqué. Liste complète, regroupée par le `start_*` qui pose le champ
  (les lignes sont celles du `fn start_*`) :
  - `start_agri` (`src/ai/worker.rs:931`, champ `agri`) : Farmer, Fisherman, Florist.
  - `start_gather` (`src/ai/worker.rs:944`, champ `gather`) : Lumberjack, Miner.
  - `start_trade` (`src/ai/worker.rs:957`, champ `trade`) : SwineHerder, Cook, Deliveryman.
  - `start_work` (`src/ai/worker.rs:970`, champ `work`) : Alchemist, Baker, Blacksmith.
  - `start_production` (`src/ai/worker.rs:983`, champ `production`) : Planter, ChickenHerder, Cowboy.
  - `start_craft` (`src/ai/worker.rs:995`, champ `craft`) : Chef, Dyer, Crusher.
  - `start_education` (`src/ai/worker.rs:1007`, champ `edu`) : Researcher, Teacher.
  - `start_work03` (`src/ai/worker.rs:1020`, champ `work03`) : Fletcher, Glassblower, Mechanic.
  - `start_service` (`src/ai/worker.rs:1033`, champ `service`) : Enchanter, Healer, Undertaker.
  - `start_herd` (`src/ai/worker.rs:1048`, champ `herd`) : RabbitHerder, Shepherd, Stablemaster.
  - `start_guard` (`src/ai/worker.rs:1064`, champ `guard`) : Knight, Ranger, Marksman, Huscarl.
  - `start_training` (`src/ai/worker.rs:1077`, champ `training`) : ArcherTraining, CombatTraining.
  - `start_work04` (`src/ai/worker.rs:1091`, champ `work04`) : Sawmill, Sifter, Smelter.
  - `start_work05` (`src/ai/worker.rs:1104`, champ `work05`) : StoneMason, StoneSmeltery.
  - `start_work07` (`src/ai/worker.rs:1116`, champ `work07`) : NetherWorker, Beekeeper.
  - `start_concrete` (`src/ai/worker.rs:1143`, champ `concrete`) : ConcreteMixer.
  - `start_study` (`src/ai/worker.rs:1150`, champ `study`) : Student.
  - `start_pupil` (`src/ai/worker.rs:1165`, champ `pupil`) : Pupil.
  - `start_quarrier` (`src/ai/worker.rs:1180`, champ `quarrier`) : Quarrier.

  Total de la liste : 3+2+3+3+3+3+2+3+3+3+4+2+3+2+2+1+1+1+1 = **45**.
- **3 métiers n'ont pas de bras** (§2) : `at` propage l'`Err` de `for_job`,
  il n'y a ni machine ni état à reprendre.

Identité de contrôle : **45 ignorés + 2 repris sur la machine de base
+ 3 sans bras = 50 variantes**.

Écart avec les commentaires du code, écrit pour qu'il ne se reproduise
pas : la doc de `at` annonce en toutes lettres « Thirty-nine trades
ignore `state` » (`src/ai/worker.rs:899`) et énumère trente-neuf métiers
(`src/ai/worker.rs:899-912`). La re-mesure structuelle ci-dessus donne
**45** : les trente-neuf énumérés, plus six métiers que l'énumération
oublie — `ArcherTraining`, `CombatTraining` (`start_training`,
`src/ai/worker.rs:1077`), `StoneMason`, `StoneSmeltery` (`start_work05`,
`src/ai/worker.rs:1104`), `Pupil` (`start_pupil`, `src/ai/worker.rs:1165`)
et `Quarrier` (`start_quarrier`, `src/ai/worker.rs:1180`) — dont les
`start_*` rangent eux aussi la machine dans un champ dédié. Un second
commentaire, plus ancien, annonce « Vingt-trois métiers repartent encore
de zéro » (`src/wire_tick/citizen.rs:468`) ; il est périmé de la même
façon. Les deux comptes du code sont donc faux sur cet arbre, et le
compte qui se rejoue est 45 (47 bras − 2 enregistrés sur `ai.machine`).

## 4. Ce qui n'a pas pu être mesuré

- **Aucune compilation, aucun test lancé** : ticket d'audit, lecture
  seule ; `src/_audit/` n'est pas compilé. Les `fichier:ligne` sont des
  lectures, la porte reste le juge du reste.
- **L'état des tickets de câblage en vol** n'est pas mesuré hors de cet
  arbre : pour `Cavalry` et `Druid`, seule l'absence de bras au commit
  `3c3e8ed5` est affirmée (preuves au §2), pas l'état d'une branche
  ailleurs.
- **`JobPlaceholder.java:29-31`** est lu dans l'arbre Java en lecture
  seule, pas dans ce dépôt ; c'est la seule citation externe de la page.
- Le commit `9cff416c..bureau/integration` a bougé pendant la mesure
  (intégration d'un autre ticket, fichiers hors périmètre) ; seuls les
  trois fichiers mesurés ont été revérifiés inchangés (commande en
  en-tête). Si `src/jobs/job.rs` ou `src/ai/worker.rs` bougent, cette
  page est à re-mesurer.
