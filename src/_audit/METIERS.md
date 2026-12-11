# METIERS — 1 métier sans bras `for_job` sur 50 variantes de `Job`

mesure sur bureau/integration — commit 45ac2068, le 11/12/2026
(`git log -1 --format=%h bureau/integration` → `45ac2068`, revérifié à l'écriture ;
`git rev-parse HEAD` dans ce worktree rend `45ac2068b399d94ba2e3f310fb1d93babdd61cd4`).
CHAQUE ligne ci-dessous a été re-mesurée sur ce commit : en-tête à jour, bras
`Job::Druid` et `Job::Cavalry` présents (`src/ai/worker.rs:878-879`), compte §3
recompté (47, voir §3). Chaque affirmation porte son `fichier:ligne` ou la commande qui la rend
(quand elle rend 0 ou rien, le résultat est recopié). Aucune compilation, aucun
test lancé : ticket d'audit, lecture seule.

## 1. Les comptes, rejoués

```sh
git log -1 --format=%h bureau/integration                          # 45ac2068
awk '/^jobs! \{/{f=1;next} f&&/^\}/{f=0} f&&/=> "/{n++} END{print n}' src/jobs/job.rs  # 50
grep -n '^jobs! {' src/jobs/job.rs                                 # 82, variantes :83-132
grep -n 'pub fn for_job' src/ai/worker.rs                          # 833
grep -n 'other => return Err(Unported' src/ai/worker.rs           # 891
sed -n '833,891p' src/ai/worker.rs | grep -c 'Job::[A-Za-z]* =>'   # 49
sed -n '833,891p' src/ai/worker.rs | grep -c 'Job::Placeholder'    # 0
sed -n '833,891p' src/ai/worker.rs | grep -c 'Job::Cavalry'        # 1
sed -n '833,891p' src/ai/worker.rs | grep -c 'Job::Druid'          # 1
sed -n '833,891p' src/ai/worker.rs | grep -c 'register(&mut ai.machine)'  # 2
```

Identité mesurée : **50 variantes = 49 bras + 1 sans bras**
(`Placeholder`). C'est le compte du jour qui remplace l'ancien titre de cette page
(« 3 métiers sans bras », mesure `3c3e8ed5`) : les bras `Druid` et `Cavalry`
existent désormais à `src/ai/worker.rs:878-879`. Le bloc `jobs!` ouvre à
`src/jobs/job.rs:82` et ses 50 variantes occupent `:83-132` (fermeture `:133`) ;
`JobAi::for_job` (`src/ai/worker.rs:833`) se termine sur
`other => return Err(Unported { job: other })` (`src/ai/worker.rs:891`).

## 2. Le tableau — 50 lignes, une par variante de `Job`

Ordre de déclaration de `Job::ALL` (`src/jobs/job.rs:82-133`). Colonne
« bras » : ligne du bras dans `JobAi::for_job`, ou le `grep` qui rend 0.
Colonne « module » : le module dont la table porte le métier (celui nommé
par le bras), ou la raison mesurée de l'absence de bras. Dernière colonne :
voir §3.

| Métier (`Job::…`, `src/jobs/job.rs:<ligne>`) | Bras `for_job` (`src/ai/worker.rs:<ligne>`) | Module de la table | `JobAi::at` ignore l'état sauvegardé ? |
|---|---|---|---|
| `Job::Placeholder` (`placeholder`), `src/jobs/job.rs:83` | aucun, `grep -c` ci-dessus → 0 | aucun : `JobPlaceholder.java:29-31` rend `null` (`generateAI`) | n/a, pas de bras (`Err` :891) |
| `Job::Alchemist` (`alchemist`), `src/jobs/job.rs:84` | `src/ai/worker.rs:852` | `crate::ai_work_01` (`Trade::Alchemist`) | oui |
| `Job::ArcherTraining` (`archertraining`), `src/jobs/job.rs:85` | `src/ai/worker.rs:880` | `crate::entity_ai::training` (`Trade::ArcherTraining`) | oui |
| `Job::Baker` (`baker`), `src/jobs/job.rs:86` | `src/ai/worker.rs:853` | `crate::ai_work_01` (`Trade::Baker`) | oui |
| `Job::Beekeeper` (`beekeeper`), `src/jobs/job.rs:87` | `src/ai/worker.rs:873` | `crate::ai_work_07` (`WorkTrade::Beekeeper`) | oui |
| `Job::Blacksmith` (`blacksmith`), `src/jobs/job.rs:88` | `src/ai/worker.rs:854` | `crate::ai_work_01` (`Trade::Blacksmith`) | oui |
| `Job::Builder` (`builder`), `src/jobs/job.rs:89` | `src/ai/worker.rs:840` | `crate::ai::builder` (`register`, `src/ai/builder.rs:360`) | non, machine de base |
| `Job::Cavalry` (`cavalry`), `src/jobs/job.rs:90` | `src/ai/worker.rs:879` | `crate::entity_ai::guard` (`Trade::Cavalry`, `src/entity_ai/mod.rs:148` ; `start_guard` `src/ai/worker.rs:1068`) | oui |
| `Job::Chef` (`chef`), `src/jobs/job.rs:91` | `src/ai/worker.rs:858` | `crate::ai_work_02` (`Trade::Chef`) | oui |
| `Job::ChickenHerder` (`chickenherder`), `src/jobs/job.rs:92` | `src/ai/worker.rs:856` | `crate::ai_work_09` (`WorkTrade::ChickenHerder`) | oui |
| `Job::CombatTraining` (`combattraining`), `src/jobs/job.rs:93` | `src/ai/worker.rs:881` | `crate::entity_ai::training` (`Trade::CombatTraining`) | oui |
| `Job::Composter` (`composter`), `src/jobs/job.rs:94` | `src/ai/worker.rs:836` | `crate::ai::composter` (`register`, `src/ai/composter.rs:81`) | non, machine de base |
| `Job::ConcreteMixer` (`concretemixer`), `src/jobs/job.rs:95` | `src/ai/worker.rs:887` | `crate::ai_work_13` (table dite à `src/ai/worker.rs:1140-1146`) | oui |
| `Job::Cook` (`cook`), `src/jobs/job.rs:96` | `src/ai/worker.rs:850` | `crate::ai_work_11` (`Trade::Cook`) | oui |
| `Job::Cowboy` (`cowboy`), `src/jobs/job.rs:97` | `src/ai/worker.rs:857` | `crate::ai_work_09` (`WorkTrade::Cowboy`) | oui |
| `Job::Crusher` (`crusher`), `src/jobs/job.rs:98` | `src/ai/worker.rs:860` | `crate::ai_work_02` (`Trade::Crusher`) | oui |
| `Job::Deliveryman` (`deliveryman`), `src/jobs/job.rs:99` | `src/ai/worker.rs:851` | `crate::ai_work_11` (`Trade::Deliveryman`) | oui |
| `Job::Druid` (`druid`), `src/jobs/job.rs:100` | `src/ai/worker.rs:878` | `crate::entity_ai::guard` (`Trade::Druid`, `src/entity_ai/mod.rs:144` ; `start_guard` `src/ai/worker.rs:1068`) | oui |
| `Job::Dyer` (`dyer`), `src/jobs/job.rs:101` | `src/ai/worker.rs:859` | `crate::ai_work_02` (`Trade::Dyer`) | oui |
| `Job::Enchanter` (`enchanter`), `src/jobs/job.rs:102` | `src/ai/worker.rs:866` | `crate::ai_work_12` (`ServiceTrade::Enchanter`) | oui |
| `Job::Farmer` (`farmer`), `src/jobs/job.rs:103` | `src/ai/worker.rs:846` | `crate::ai_work_08` (`AgriTrade::Farmer`) | oui |
| `Job::Fisherman` (`fisherman`), `src/jobs/job.rs:104` | `src/ai/worker.rs:847` | `crate::ai_work_08` (`AgriTrade::Fisherman`) | oui |
| `Job::Fletcher` (`fletcher`), `src/jobs/job.rs:105` | `src/ai/worker.rs:863` | `crate::ai_work_03` (`Trade::Fletcher`) | oui |
| `Job::Florist` (`florist`), `src/jobs/job.rs:106` | `src/ai/worker.rs:848` | `crate::ai_work_08` (`AgriTrade::Florist`) | oui |
| `Job::Glassblower` (`glassblower`), `src/jobs/job.rs:107` | `src/ai/worker.rs:864` | `crate::ai_work_03` (`Trade::Glassblower`) | oui |
| `Job::Healer` (`healer`), `src/jobs/job.rs:108` | `src/ai/worker.rs:867` | `crate::ai_work_12` (`ServiceTrade::Healer`) | oui |
| `Job::Huscarl` (`huscarl`), `src/jobs/job.rs:109` | `src/ai/worker.rs:877` | `crate::entity_ai::guard` (`Trade::Huscarl`) | oui |
| `Job::Knight` (`knight`), `src/jobs/job.rs:110` | `src/ai/worker.rs:874` | `crate::entity_ai::guard` (`Trade::Knight`) | oui |
| `Job::Lumberjack` (`lumberjack`), `src/jobs/job.rs:111` | `src/ai/worker.rs:844` | `crate::ai_gather` (`GatherTrade::Lumberjack`) | oui |
| `Job::Marksman` (`marksman`), `src/jobs/job.rs:112` | `src/ai/worker.rs:876` | `crate::entity_ai::guard` (`Trade::Marksman`) | oui |
| `Job::Mechanic` (`mechanic`), `src/jobs/job.rs:113` | `src/ai/worker.rs:865` | `crate::ai_work_03` (`Trade::Mechanic`) | oui |
| `Job::Miner` (`miner`), `src/jobs/job.rs:114` | `src/ai/worker.rs:845` | `crate::ai_gather` (`GatherTrade::Miner`) | oui |
| `Job::NetherWorker` (`netherworker`), `src/jobs/job.rs:115` | `src/ai/worker.rs:872` | `crate::ai_work_07` (`WorkTrade::Nether`) | oui |
| `Job::Planter` (`planter`), `src/jobs/job.rs:116` | `src/ai/worker.rs:855` | `crate::ai_work_09` (`WorkTrade::Planter`) | oui |
| `Job::Pupil` (`pupil`), `src/jobs/job.rs:117` | `src/ai/worker.rs:889` | `crate::ai_work_05::PupilAi` (table dite à `src/ai/worker.rs:1167-1168`) | oui |
| `Job::Quarrier` (`quarrier`), `src/jobs/job.rs:118` | `src/ai/worker.rs:890` | `crate::quarrier` (table dite à `src/ai/worker.rs:1182-1183`) | oui |
| `Job::RabbitHerder` (`rabbitherder`), `src/jobs/job.rs:119` | `src/ai/worker.rs:869` | `crate::ai_work_10` (`HerdTrade::RabbitHerder`) | oui |
| `Job::Ranger` (`ranger`), `src/jobs/job.rs:120` | `src/ai/worker.rs:875` | `crate::entity_ai::guard` (`Trade::Ranger`) | oui |
| `Job::Researcher` (`researcher`), `src/jobs/job.rs:121` | `src/ai/worker.rs:861` | `crate::ai_work_06` (`EducationTrade::Researcher`) | oui |
| `Job::Sawmill` (`sawmill`), `src/jobs/job.rs:122` | `src/ai/worker.rs:882` | `crate::ai_work_04` (`Trade::Sawmill`) | oui |
| `Job::Shepherd` (`shepherd`), `src/jobs/job.rs:123` | `src/ai/worker.rs:870` | `crate::ai_work_10` (`HerdTrade::Shepherd`) | oui |
| `Job::Sifter` (`sifter`), `src/jobs/job.rs:124` | `src/ai/worker.rs:883` | `crate::ai_work_04` (`Trade::Sifter`) | oui |
| `Job::Smelter` (`smelter`), `src/jobs/job.rs:125` | `src/ai/worker.rs:884` | `crate::ai_work_04` (`Trade::Smelter`) | oui |
| `Job::Stablemaster` (`stablemaster`), `src/jobs/job.rs:126` | `src/ai/worker.rs:871` | `crate::ai_work_10` (`HerdTrade::Stablemaster`) | oui |
| `Job::StoneMason` (`stonemason`), `src/jobs/job.rs:127` | `src/ai/worker.rs:885` | `crate::ai_work_05` (`Trade::Stonemason`) | oui |
| `Job::StoneSmeltery` (`stonesmeltery`), `src/jobs/job.rs:128` | `src/ai/worker.rs:886` | `crate::ai_work_05` (`Trade::StoneSmeltery`) | oui |
| `Job::Student` (`student`), `src/jobs/job.rs:129` | `src/ai/worker.rs:888` | `crate::ai_study` (table dite à `src/ai/worker.rs:1152-1153`) | oui |
| `Job::SwineHerder` (`swineherder`), `src/jobs/job.rs:130` | `src/ai/worker.rs:849` | `crate::ai_work_11` (`Trade::SwineHerder`) | oui |
| `Job::Teacher` (`teacher`), `src/jobs/job.rs:131` | `src/ai/worker.rs:862` | `crate::ai_work_06` (`EducationTrade::Teacher`) | oui |
| `Job::Undertaker` (`undertaker`), `src/jobs/job.rs:132` | `src/ai/worker.rs:868` | `crate::ai_work_12` (`ServiceTrade::Undertaker`) | oui |

Lecture de l'unique ligne sans bras, à ce commit :

- `Placeholder` : rien à câbler, `generateAI()` rend `null`
  (`JobPlaceholder.java:29-31`, lu dans l'arbre Java en lecture seule).
- `Cavalry` et `Druid` ont désormais un bras (`src/ai/worker.rs:879` et `:878`,
  `start_guard`) et des variantes `Trade` (`src/entity_ai/mod.rs:144` Druid,
  `:148` Cavalry ; correspondance `Job` aux `:182-183`). La doc de
  `src/entity_ai/druid.rs:14` (« does not wire the trade ») est donc périmée
  dans le code lui-même ; ce rapport ne la corrige pas (audit, lecture seule).

## 3. `JobAi::at` et l'état sauvegardé ignoré — compte re-mesuré : 47

`JobAi::at` (`src/ai/worker.rs:921-925`) construit l'AI par `for_job` puis
applique l'état sauvegardé à la seule machine de base :
`ai.machine.set_state(state)` (`src/ai/worker.rs:923`). C'est le seul
`set_state` du fichier (`grep -n 'set_state' src/ai/worker.rs` → `:923`
uniquement, 1 occurrence). L'appelant réel est `src/wire_tick/citizen.rs:600`
(`match JobAi::at(job, self.worker)`).

Conséquence structurelle, rejouée bras par bras :

- **2 métiers reprennent l'état** : `Composter` et `Builder`, les deux
  seuls bras qui enregistrent leur table dans `ai.machine`
  (`register(&mut ai.machine)`, `src/ai/worker.rs:838` et `:842` ;
  signatures `src/ai/composter.rs:81`, `src/ai/builder.rs:360`). Le
  compteur du §1 rend 2 pour ce motif.
- **47 métiers ignorent l'état sauvegardé** : tous les autres bras
  appellent un `start_*` qui range la machine du métier dans un champ
  dédié de `JobAi` (jamais `ai.machine`), construite neuve à son état
  d'entrée par `for_job`. L'argument `state` de `at` ne lui est jamais
  appliqué. Liste complète, regroupée par le `start_*` qui pose le champ
  (les lignes sont celles du `fn start_*`) :
  - `start_agri` (`src/ai/worker.rs:935`, champ `agri`) : Farmer, Fisherman, Florist.
  - `start_gather` (`src/ai/worker.rs:948`, champ `gather`) : Lumberjack, Miner.
  - `start_trade` (`src/ai/worker.rs:961`, champ `trade`) : SwineHerder, Cook, Deliveryman.
  - `start_work` (`src/ai/worker.rs:974`, champ `work`) : Alchemist, Baker, Blacksmith.
  - `start_production` (`src/ai/worker.rs:987`, champ `production`) : Planter, ChickenHerder, Cowboy.
  - `start_craft` (`src/ai/worker.rs:999`, champ `craft`) : Chef, Dyer, Crusher.
  - `start_education` (`src/ai/worker.rs:1011`, champ `edu`) : Researcher, Teacher.
  - `start_work03` (`src/ai/worker.rs:1024`, champ `work03`) : Fletcher, Glassblower, Mechanic.
  - `start_service` (`src/ai/worker.rs:1037`, champ `service`) : Enchanter, Healer, Undertaker.
  - `start_herd` (`src/ai/worker.rs:1052`, champ `herd`) : RabbitHerder, Shepherd, Stablemaster.
  - `start_guard` (`src/ai/worker.rs:1068`, champ `guard`) : Knight, Ranger, Marksman, Huscarl, Druid, Cavalry.
  - `start_training` (`src/ai/worker.rs:1081`, champ `training`) : ArcherTraining, CombatTraining.
  - `start_work04` (`src/ai/worker.rs:1095`, champ `work04`) : Sawmill, Sifter, Smelter.
  - `start_work05` (`src/ai/worker.rs:1108`, champ `work05`) : StoneMason, StoneSmeltery.
  - `start_work07` (`src/ai/worker.rs:1120`, champ `work07`) : NetherWorker, Beekeeper.
  - `start_concrete` (`src/ai/worker.rs:1147`, champ `concrete`) : ConcreteMixer.
  - `start_study` (`src/ai/worker.rs:1154`, champ `study`) : Student.
  - `start_pupil` (`src/ai/worker.rs:1169`, champ `pupil`) : Pupil.
  - `start_quarrier` (`src/ai/worker.rs:1184`, champ `quarrier`) : Quarrier.

  Total de la liste : 3+2+3+3+3+3+2+3+3+3+6+2+3+2+2+1+1+1+1 = **47**.
- **1 métier n'a pas de bras** (§2) : `at` propage l'`Err` de `for_job`,
  il n'y a ni machine ni état à reprendre.

Identité de contrôle : **47 ignorés + 2 repris sur la machine de base
+ 1 sans bras = 50 variantes** (49 bras − 2 enregistrés sur `ai.machine` = 47 ignorés).

Écart avec les commentaires du code, écrit pour qu'il ne se reproduise
pas : la doc de `at` annonce en toutes lettres « Thirty-nine trades
ignore `state` » (`src/ai/worker.rs:903`) et énumère trente-neuf métiers.
La re-mesure structurelle ci-dessus donne **47** : les trente-neuf
énumérés, plus huit métiers que l'énumération oublie — `ArcherTraining`,
`CombatTraining` (`start_training`, `src/ai/worker.rs:1081`),
`StoneMason`, `StoneSmeltery` (`start_work05`, `src/ai/worker.rs:1108`),
`Pupil` (`start_pupil`, `src/ai/worker.rs:1169`), `Quarrier`
(`start_quarrier`, `src/ai/worker.rs:1184`), `Druid` et `Cavalry`
(`start_guard`, `src/ai/worker.rs:1068`) — dont les `start_*` rangent
eux aussi la machine dans un champ dédié. La doc de `for_job` annonce
encore « the 9 jobs » (`src/ai/worker.rs:831`), périmée également.
Un second commentaire, plus ancien, annonce « Vingt-trois métiers
repartent encore de zéro » (`src/wire_tick/citizen.rs:522`) ; il est
périmé de la même façon. Les comptes du code sont donc faux sur cet
arbre, et le compte qui se rejoue est 47 (49 bras − 2 sur `ai.machine`).

## 4. Ce qui n'a pas pu être mesuré

- **Aucune compilation, aucun test lancé** : ticket d'audit, lecture
  seule ; `src/_audit/` n'est pas compilé. Les `fichier:ligne` sont des
  lectures, la porte reste le juge du reste.
- **L'état des tickets de câblage en vol** n'est pas mesuré hors de cet
  arbre : pour `Cavalry` et `Druid`, seuls les bras présents au commit
  `45ac2068` sont affirmés (preuves au §2), pas l'état d'une branche
  ailleurs.
- **`JobPlaceholder.java:29-31`** est lu dans l'arbre Java en lecture
  seule, pas dans ce dépôt ; c'est la seule citation externe de la page.
- Deux tickets de code tournent en parallèle (`src/ai_work_04/`,
  `src/ai/composter.rs`) : les lignes mesurées ici (`src/jobs/job.rs`,
  `src/ai/worker.rs`, `src/entity_ai/mod.rs`) valent sur `45ac2068`.
  Si `src/jobs/job.rs` ou `src/ai/worker.rs` bougent, cette page est à
  re-mesurer. Bilan au sens page `/port` : ce fichier ne nourrit pas le
  compteur divergent (c'est `AUDIT_DOUBLONS.md` qui le nourrit, voir sa
  note de bilan) ; il porte seulement le compte des bras et de l'état ignoré.
