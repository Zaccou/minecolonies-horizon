# AUDIT_SCENE — ce que l'IA du métier lit en jeu, et par quel canal chaque fait peut arriver

Mesuré sur `bureau/integration` `ff0b08ce507f2a4fe2df16f3cbf8896841e910b2` (sha épinglé : la
branche a bougé depuis, vers `36f9ab9b` — T-0191/T-0192 touchent `src/ai/facts.rs`,
`src/ai/builder.rs`, `src/ai/MANQUANT.md` et `src/crafting_api/` au-delà de ce sha ; les lignes
ci-dessous sont celles de `ff0b08ce`), branche de travail `bureau/T-0193-...` basée sur
`c99ad36461863e64e40393176b2a378dc2606ac3` (HEAD du dossier).
Différence entre les deux arbres épinglés, vérifiée par commande ci-dessous : seuls
`src/loops/hut_tick.rs` et `src/tile_entities/slow.rs` diffèrent ; toutes les autres lignes citées
valent donc sur les deux arbres, et les lignes de `hut_tick.rs` sont celles de l'intégration.
Audit en lecture seule : aucune compilation, aucun test lancé, aucun fichier de `src/` touché.

## Recompter (le compte du §4 se rejoue par ces commandes)

```sh
git log -1 --format=%H ff0b08ce507f2a4fe2df16f3cbf8896841e910b2   # ff0b08ce507f... (sha mesuré)
git diff --name-only c99ad3646186..ff0b08ce507f -- src
#   src/loops/hut_tick.rs / src/tile_entities/slow.rs  (2 fichiers, rien d'autre)
awk '/^jobs! \{/{f=1;next} f&&/^\}/{f=0} f&&/=> "/{n++} END{print n}' src/jobs/job.rs   # 50
sed -n '833,891p' src/ai/worker.rs | grep -c 'Job::[A-Za-z]* =>'                        # 49 bras
awk '/^## 2\. /,/^## 3\. /' AUDIT_SCENE.md | grep -c '^| `'                             # 50 lignes au §2
awk '/^## 4\. /,/^## 5\. /' AUDIT_SCENE.md | grep -c '^| F[0-9]'                        # 25 faits (N)
```

Résultat du §4 : **N = 25 faits distincts = 11 déjà atteignables (F01–F11) + 12 qui demandent
un ajout au compound (F12–F23) + 2 qui demandent une API (F24–F25)**. 11 + 12 + 2 = 25.
« Fait distinct » est défini au §4.0 : un fait est regroupé par **source** (d'où la vérité vient),
pas par nom de champ — les 803 entrées `pub <champ>` des structs `*Facts` extraites des fichiers
`src/ai/facts.rs`, `src/ai_build/crafter.rs`, `src/ai_gather/facts.rs`, `src/ai_study/facts.rs`,
`src/ai_work_*/facts.rs`, `src/entity_ai/facts.rs` (entier : les faits non-métier y sont écartés
au regroupement) et `src/quarrier/facts.rs` se ramènent à 25 sources. Chaque ligne du §4 cite un
champ réel en exemple ; chaque ligne du §2 cite la struct du métier.

Le fait de départ du ticket est confirmé sur l'arbre mesuré : en jeu, `job_ai_reporting`
(`src/wire_tick/citizen.rs:505`) construit `ai.scene(WorldFacts::default())` (`:518`), et
`JobAi::at(job, self.worker)` (`:512`) est le seul pont entre l'attachement et la table du métier.
Ce que ce document ajoute : (a) un canal que le commentaire de `citizen.rs:712-721` déclare absent
existe en fait dans le SDK — les *handles* (§1c) ; (b) même alimentée, `JobAi::tick` jette les
faits dans 13 branches sur 19 (§1e).

## 1. Les canaux, et ce que chacun donne aujourd'hui

### 1a. Attachement d'entité `minecolonies:citizen_tick` — l'état du citoyen persisté

`pub static CITIZEN` (`src/wire_tick/citizen.rs:534`), lu et réécrit à chaque tick du hook
(`CITIZEN.get_existing` `:694`, `CITIZEN.set` `:706`). Le compound ne porte que `Saved`
(`src/wire_tick/citizen.rs:362-385`) : `state`, `last`, `cadence` (trois compteurs),
`job` (sous la clé `jobType`, `:354`, écrite à `:575`), `worker` (l'état de la table du métier,
clé `worker` `:348`), `unported` (jamais sérialisé, `:593`). C'est F01, et rien d'autre :
aucune position, aucun inventaire, aucune hutte, aucune compétence dans ce compound aujourd'hui.

### 1b. Compound de la hutte, via le slot natif — ce que le slot voit, et ce qu'il écrit

Le slot `block_entities.tick` (`src/loops/hut_tick.rs` sur l'intégration) reçoit `tick.pos`
(`:32`), `tick.game.world.game_time` (`:34`), et le compound cloné de la block entity
(`entity.nbt.clone()`, `:40-46`) ; il lit les faits de hutte dans ce compound seul via
`ported_minecolonies::loops::facts_of` (`:69`, défini `src/loops/mod.rs:38-43` : deux booléens,
`has_blueprint` toujours faux, `colony_resolved` = la clé `type` présente). Il scanne aussi les
autres block entities du monde pour le magasin de la mairie (`store_in`, `:95`) et le record de
colonie (`record_in`, `:101`), définis `src/wire_tick/hut.rs:171-185`.

Le compound d'une hutte aujourd'hui : `BuildingEntity` ne lit que cinq champs — `colony`,
`mirror`, `pack`, `path`, `type` (`src/tile_entities/building.rs:75-93`, lus `:120-132`,
réécrits `:140-151`) — plus, écrits par `hut::initial_data`, `style`, `mirror`, `blueprint`,
`level`, `hired` (`src/hut.rs:107-121`, `:182-189`). Le slot voit en fait le monde entier
(`tick.game.world.block_entities` itéré `:90`, `tick.game.world.block(...)` `:290` sur
l'intégration) — mais aujourd'hui il ne s'en sert que pour l'aiguillage de hutte et, depuis
l'intégration, le tick lent (`tick_slow` `:198`). Aucun fait de métier n'est calculé ni écrit
dans un compound par le slot à ce jour.

### 1c. Hook `entity_tick_pre` — correction d'une prémisse du port

Le commentaire de `situation()` (`src/wire_tick/citizen.rs:712-721`) dit : « **Le host d'un hook
ne donne aucun fait de monde** », parce que `level_day_time` (`host/levels.rs:432`),
`level_is_raining` (`:604`) et `entity_block_position` (`host/entities.rs:173`) sont des méthodes
de *backend*. C'est vrai des traits backend — et faux comme conclusion, parce que le SDK ne
donne pas les traits aux mods, il donne des *handles* qui appellent le backend pour eux :
« hidden: a handle's backend, reached through `Backend`; mods call the handle, never this trait »
(`.horizon/sdk/api/crates/horizon-mod-vocab/src/host/levels.rs:20-23`).

La chaîne complète, depuis le hook du citoyen :

- l'événement donne `dimension`, `entity: u32`, `kind`
  (`.horizon/sdk/api/crates/horizon-mod-vocab/generated/mod_api_generated.rs:12054-12057`) ;
- `Host` (supertrait de `ServerHost`, `generated/mod_api_generated_host.rs:9`) inclut
  `EntitiesHost` (`entity(id)` `src/host/entities.rs:14`, `level(dimension)` `:39`),
  `LivingHost` (`living(entity)` `src/host/living.rs:15`), `MobsHost` (`mob(entity)`
  `src/host/mobs.rs:12`), `LevelsHost`, `BlockEntitiesHost` (`block_entity(level, pos)`
  `src/host/block_entities.rs:11`) ;
- les handles appellent ensuite le backend avec le host en argument : `EntityRef::block_position`
  (`generated/mod_api_generated_host.rs:534`), `EntityRef::level` (`:558`),
  `LevelRef::day_time` (`:1876`), `LevelRef::is_raining_at` (`:2000`),
  `LevelRef::block_state` (`:1796`), `LevelRef::is_loaded` (`:1826`),
  `LevelRef::entities_in` (`:1781`), `LevelRef::random` (`:2019`),
  `LivingRef::equipment` (`:2868`), `LivingRef::hand_item` (`:2875`),
  `LivingRef::health` (`:2750`), `MobRef::is_done` (`:3593`).

Le port utilise déjà cette voie en hook : `target.block_position(host)`
(`src/permissions_api/entities.rs:162-165`, depuis `entity_interact_specific` `:128-138`), et
`src/_audit/DEMANDES_API.md:180` (D1) vérifie que `level_random` existe dans la surface épinglée
pour les neuf modules qui l'avaient demandé. Réserve honnête : ce canal n'a pas été *exécuté* en
jeu pour ce ticket (audit lecture seule) ; les handles rendent `Option`, et un host double sans
backend rend `None` — la preuve disponible est le code du port qui compile contre cette surface
et la surface SDK épinglée elle-même. Conséquence : F02–F11 (§4) sont atteignables dans
`entity_tick` (`src/wire_tick/citizen.rs:689`) sans aucune API nouvelle et sans aucun compound
neuf. La phrase de `citizen.rs:712` (« aucun fait de monde ») est donc à corriger ; elle a
jusqu'ici valu renoncement (`situation()` rend `Situation::worker([0, 0, 0])`, `:721-723`).

### 1d. API manquante

Deux faits seulement (§3) : le calcul de chemin (F24) et la nutrition d'un item (F25), couverts
par `src/_audit/DEMANDES_API.md:147` (n° 11) et `:149` (n° 4) — cités, pas réécrits.

### 1e. Le dispatch interne : `JobAi::tick` jette les faits qu'on lui donne

Même avec un canal parfait, la scène n'arrive pas entière aux règles. `JobAi::tick`
(`src/ai/worker.rs:1694-1922`) a trois comportements, comptés bras par bras (49 bras, `for_job`
`:833-891`, `Placeholder` seul en `Err` `:891`) :

| Branche de `tick` | Comportement | Métiers (compte) |
|---|---|---|
| `herd:1696`, `agri:1708`, `gather:1720`, `trade11:1732`, `edu:1768`, `production:1780`, `service:1804`, `work07:1816`, `study:1884` (lignes du clone dans `src/ai/worker.rs`) | `WorldFacts` cloné, **faits propres reconstruits par défaut** (`trade.job_facts()` / `StudyFacts::default()`, ex. `src/ai_gather/mod.rs:435-437`) | rabbit/shepherd/stablemaster, farmer/fisherman/florist, lumberjack/miner, swine/cook/deliveryman, researcher/teacher, planter/chicken/cowboy, enchanter/healer/undertaker, nether/beekeeper, student = **22** |
| `work01:1744`, `work03:1756`, `craft02:1792`, `work05:1838` (`ai.tick()` sans argument), `concrete:1872`, `quarrier:1910` | **scène par défaut**, `WorldFacts` jamais reçu (`ai.scene()` : `src/ai_work_01/mod.rs:278-280`) | alchemist/baker/blacksmith, fletcher/glassblower/mechanic, chef/dyer/crusher, stonemason/stonesmeltery, concretemixer, quarrier = **13** |
| `work04:1828` | seul `scene.facts.job` (l'énum `JobFacts`) est passé ; en jeu il vaut `Unported` (défaut de `WorldFacts`, `src/ai/facts.rs:949-959`) | sawmill, sifter, smelter = **3** |
| `guard:1848`, `training:1860` (`scene_from`) | transfert partiel : garde = 4 champs (`src/entity_ai/guard.rs:210-222`), entraînement = 2 (`src/entity_ai/training.rs:496-505`, dont `setup` approximé par `citizen_has_tool`, doc `:487-495`) | knight/ranger/marksman/huscarl/druid/cavalry, archertraining/combattraining = **8** |
| `pupil:1896-1898` | `PupilFacts::default()`, mais `world` cloné | pupil = **1** |
| machine de base `:1922` (`self.machine.tick(scene)`) | `WorldFacts` utilisé tel quel | builder, composter = **2** |

Total : 22 + 13 + 3 + 8 + 1 + 2 = 49 ✓. Les portes de sortie existent déjà pour plusieurs
branches (`scene_with` chez `src/ai_work_01/mod.rs:283`, `src/ai_study/mod.rs:339`,
`src/quarrier/mod.rs:371`, `src/ai_work_13/mod.rs:164`) : le chantier du §5.1 est un câblage,
pas une API.

## 2. Tableau par métier — 50 lignes

Ordre de `Job::ALL` (`src/jobs/job.rs:82-133`). « Faits » = codes du §4, limités aux faits que
les règles du métier lisent distinctement ; dans les branches qui clonent `WorldFacts`, les faits
communs (`WorkerFacts` `src/ai/facts.rs:237-273`, `InventoryFacts` `:302-325`, `BuildingFacts`
`:371-417`, `Blocks` `:161-235`) s'y ajoutent — ils sont cités une fois ici plutôt que répétés 49
fois : F01, F02, F05, F06, F12, F13, F16, F17, F23 selon les champs, toujours par défaut en jeu
aujourd'hui (§1e). « Branche » = comportement de `JobAi::tick` au §1e (A cloné+défaut, B jetée,
C job seul, D partiel, E monde cloné+faits défaut, F base directe), ligne dans `src/ai/worker.rs`.

| Métier (`Job::…`, `src/jobs/job.rs:<l>`) | Module et faits propres lus (`fichier:ligne`) | Faits (§4) | Branche |
|---|---|---|---|
| `Placeholder` (`:83`) | aucun bras, `Err` `src/ai/worker.rs:891` | — | — |
| `Alchemist` (`:84`) | `ai_work_01`, `CraftFacts` `src/ai_build/crafter.rs:188-278` + `AlchemistFacts` `src/ai_work_01/facts.rs:282-336` | F02 `at_work_pos`, F08 blocs, F09 alambics, F12 ingrédients/potion, F17 blaze hutte, F16 requête carburant, F18 recette, F20 compétences, F06 tirages | B `:1744` |
| `ArcherTraining` (`:85`) | `entity_ai::training`, `TrainingFacts` `src/entity_ai/facts.rs:1082-1126` | F02 `at`, F07 `setup`, F10 mannequin/cible, F06 `roll`/`coin`, F13 `building_level` | D `:1860` |
| `Baker` (`:86`) | `ai_work_01`, `BakerFacts` `src/ai_work_01/facts.rs:404-463` + `CraftFacts` ci-dessus | F09 fours, F12/F17 carburant (inventaire/hutte), F16 requête, F18 recette de four, F20 compétences, F02 `at_work_pos` | B `:1744` |
| `Beekeeper` (`:87`) | `ai_work_07`, `BeekeeperFacts` `src/ai_work_07/facts.rs:491-549` | F09 ruches (BE), F10 abeilles, F12/F17 fleurs, F16 requête fleurs, F07 cisailles/bouteille, F15 `harvest_type`, F20 compétences, F06 colère | A `:1816` |
| `Blacksmith` (`:88`) | `ai_work_01`, `TradeFacts::Blacksmith` : « aucun fait propre » `src/ai_work_01/facts.rs:513-516`, seuls `CraftFacts` | F13 classe de hutte, F18 recette/tâche (`CraftFacts`), F20 `craft_speed_level` | B `:1744` |
| `Builder` (`:89`) | `ai`, `BuilderFacts` `src/ai/facts.rs:791-852` + `WorldFacts` | F19 ordre de chantier/stage/progrès/placement, F16 `requested`/`pickup_*`, F17 `needed_in_hut`, F12 ressources inventaire, F08 blocs à miner, F02 `at_construction_site` | F `:1922` |
| `Cavalry` (`:90`) | `entity_ai::guard` + `CavalryFacts` `src/entity_ai/facts.rs:1131-1167` (+ `GuardFacts`) | F10 cheval/cible, F02 `at`/`in_stable`, F04 santé, F14 stable/stall, F22 `reservation`, F03 `game_time` | D `:1848` |
| `Chef` (`:91`) | `ai_work_02`, `SmelterFacts` `src/ai_work_02/facts.rs:348-375` | F09 fours, F12/F17 carburant, F16 requête, F02 `walked_to_furnace`, F07 `empty_main_hand`, F20 `skills` | B `:1792` |
| `ChickenHerder` (`:92`) | `ai_work_09`, `HerdFacts` `src/ai_work_09/facts.rs:367-419` | F10 animaux/items au sol, F12 items d'élevage, F07 hache/main, F15 `breeding_setting`/`has_module`, F20 compétences, F06 tirages, F03 `game_time` | A `:1780` |
| `CombatTraining` (`:93`) | `entity_ai::training`, `TrainingFacts` ci-dessus | comme `ArcherTraining`, + F10 partenaire (distance) | D `:1860` |
| `Composter` (`:94`) | `ai`, `ComposterFacts` `src/ai/facts.rs:497-508` + `WorldFacts` | F09 barils (BE `at/done/working` `:451-459`), F12 `compostable`, F16 requêtes ouvrier, F20 `primary_skill` | F `:1922` |
| `ConcreteMixer` (`:95`) | `ai_work_13`, `ConcreteFacts` `src/ai_work_13/facts.rs:121-169` | F08 bloc à poser/miner, F12 slots recette/poudre, F17 poudre hutte, F02 `at_work_pos`, F18 recette, F19 bloc miné | B `:1872` |
| `Cook` (`:96`) | `ai_work_11`, `CookFacts` `src/ai_work_11/facts.rs:229-271` | F09 four, F15 menu, F10 citoyens/joueurs, F21 cibles désignées, F12 nourriture inventaire, F25 nutrition des piles (`:210-215`), F13 `building_level` | A `:1732` |
| `Cowboy` (`:97`) | `ai_work_09`, `CowboyFacts` `src/ai_work_09/facts.rs:493-519` | F10 troupeau/animal à traire, F12/F17 lait/bol (inventaire/hutte), F07 `equipped` | A `:1780` |
| `Crusher` (`:98`) | `ai_work_02`, `CrusherFacts` `src/ai_work_02/facts.rs:582-596` | F18 quantité/limite journalière, mode recette, F13 `building_level`, F20 `skills`, + `CraftFacts` | B `:1792` |
| `Deliveryman` (`:99`) | `ai_work_11` + `DeliveryFacts` `src/ai_build/delivery.rs:157-196` | F24 `unreachable`, F18 tâche/tâches, F12 inventaire (vide/plein/slots), F16 `request_priority`, F13/F09 entrepôt et hutte cible, F02 `at_warehouse`/`at_target`, F20 `secondary_level` | A `:1732` |
| `Druid` (`:100`) | `entity_ai::guard`, `GuardFacts` + scène druide `src/entity_ai/druid.rs:96` (compte de potions/tirages hors `WorldFacts`, `src/entity_ai/guard.rs:171-175`) | F10 cible, F04 santé, F06 tirages druide, F20 `research`/`adaptability` (`GuardFacts:1011-1017`) | D `:1848` |
| `Dyer` (`:101`) | `ai_work_02`, `SmelterFacts` `src/ai_work_02/facts.rs:348-375` | comme `Chef` | B `:1792` |
| `Enchanter` (`:102`) | `ai_work_12`, `EnchanterFacts` `src/ai_work_12/facts.rs:76-153` | F18 recette d'enchantement, F03 `past_six_thousand`, F12 livres/tomes inventaire, F17 hutte, F14 stations de drainage, F21 ouvriers, F07 livre en main, F20 compétences/coût mana, F06 tirages | A `:1804` |
| `Farmer` (`:103`) | `ai_gather` via `ai_work_08`, `FarmerFacts` `src/ai_gather/facts.rs:496-528`, `FieldFacts` `:465-481` | F14 champ, F13 niveau/extensions, F17 compost hutte, F12 compost/graines, F07 houe, F08 cultures, F20 `primary_skill`, F02 `at_cell` | A `:1708` |
| `Fisherman` (`:104`) | `ai_gather`, `FishermanFacts` `src/ai_gather/facts.rs:586-633` | F14 étangs, F08 eau, F24 `path`/`path_reaching`/`path_failed`, F11 sol d'étang/liquide, F07 canne, F20 compétences, F06 tirages | A `:1708` |
| `Fletcher` (`:105`) | `ai_work_03`, scène `src/ai_work_03/facts.rs:509-531` (`CraftFacts` + `skills` + `hut_right_class`) | F13 `hut_right_class`, F20 `skills`/`craft_speed_level`, F18 recette/tâche, F12 intrants | B `:1756` |
| `Florist` (`:106`) | `ai_work_08`, `FloristFacts` `src/ai_work_08/facts.rs:115-149` | F08 sol plantable, F07 cisailles/outil, F12/F17 compost, F15 `flower_to_grow`, F20 compétences + `max_equipment_level`, F13 niveau | A `:1708` |
| `Glassblower` (`:107`) | `ai_work_03`, `SmelterFacts` `src/ai_work_03/facts.rs:170-231` + scène ci-dessus | F09 fours, F12/F17 carburant et fondable, F16 requête, F02 `at_furnace`, F20 compétences | B `:1756` |
| `Healer` (`:108`) | `ai_work_12`, `HealerFacts` `src/ai_work_12/facts.rs:366-400` | F10 joueurs/patients présents, F21 `sick_nearby`/`patients` désignés, F20 soins recherchés/compétence, F13 niveau, F02 `at_hospital`/`at_target`, F06 `cure_roll` | A `:1804` |
| `Huscarl` (`:109`) | `entity_ai::guard`, `GuardFacts` `src/entity_ai/facts.rs:938-1029` | F04 santé/malade, F10 cible, F21 menace (table du port), F02 `at`/patrouille/rallye, F07 `has_tool`, F14 points de patrouille, F20 recherche, F06 tirages sommeil/armure | D `:1848` |
| `Knight` (`:110`) | `entity_ai::guard`, `GuardFacts` ci-dessus | comme `Huscarl` (mêmes champs, `task_is_guard`) | D `:1848` |
| `Lumberjack` (`:111`) | `ai_gather`, `LumberjackFacts` `src/ai_gather/facts.rs:276-323`, `TreeFacts` `:241-259` | F08 bûches/feuilles/blocs, F24 `path`, balayage d'arbres candidats (§3, hors N), F12 hache/pousses, F17 pousses hutte, F16 file de tâches, F02 `at_tree`, F06 `draw_100` | A `:1720` |
| `Marksman` (`:112`) | `entity_ai::guard`, `GuardFacts` ci-dessus | comme `Huscarl` | D `:1848` |
| `Mechanic` (`:113`) | `ai_work_03`, scène `:509-531` ci-dessus | comme `Fletcher` | B `:1756` |
| `Miner` (`:114`) | `ai_gather`, `MinerFacts` `src/ai_gather/facts.rs:362-427` | F19 ordre/niveaux/nœuds/blueprint, F08 bloc à miner, F13 niveau, F14 échelle/positions de nœuds, F02 `at_ladder`/`at_building` | A `:1720` |
| `NetherWorker` (`:115`) | `ai_work_07`, `NetherFacts` `src/ai_work_07/facts.rs:356-431` | F02 `at`/`travelling`, F14 portail, F08 blocs, F18 recette hutte/fulfillable, F12/F17 nourriture, F07 outils/épée, F04 santé/invisible/mort, F20 compétence + recherches saturation/régénération, F05 `walking` | A `:1816` |
| `Planter` (`:116`) | `ai_work_09`, `PlanterFacts` `src/ai_work_09/facts.rs:179-211`, `FieldFacts` `:159-169` | F14 champ/positions, F13 niveau/extensions, F07 outil, F12 plants/farine d'os, F16 `plants_to_request`, F02 `at_field`/`at_action` | A `:1780` |
| `Pupil` (`:117`) | `ai_work_05`, `PupilFacts` `src/ai_work_05/facts.rs:65-124` + `WorldFacts` | F02 `at_building`/`at_seat`, F05 `navigation_done`, F14 `sitting_tag`/`carpets`, F10 autre citoyen au siège, F12 `has_paper`, F20 effet d'enseignement, F06 tirages récréation | E `:1896` |
| `Quarrier` (`:118`) | `quarrier`, `QuarrierFacts` `src/quarrier/facts.rs:122-168`, `QuarryFacts` `:63-86` | F19 ordre/progrès/blueprint/puits, F13 niveau, F08 bloc à miner, F11 fluides autour, F02 `at_quarry`/`at_work_site` | B `:1910` |
| `RabbitHerder` (`:119`) | `ai_work_10`, `RabbitFacts` `src/ai_work_10/facts.rs:323-331` + `PenFacts` `:254-282` | F10 animaux/items au sol, F12 carottes, F07 main pleine, F20 `primary_skill` | A `:1696` |
| `Ranger` (`:120`) | `entity_ai::guard`, `GuardFacts` ci-dessus | comme `Huscarl` | D `:1848` |
| `Researcher` (`:121`) | `ai_work_06`, `ResearcherFacts` `src/ai_work_06/facts.rs:79-100` | F14 étagère, F02 `at_book_shelf`, F18 `in_progress`, F06 `draw` | A `:1768` |
| `Sawmill` (`:122`) | `ai_work_04`, `CraftFacts` via `JobFacts::Sawmill` (`src/ai/facts.rs:919-945`) | F18 recette/progrès d'atelier, F12 intrants, F20 vitesse d'artisanat | C `:1828` |
| `Shepherd` (`:123`) | `ai_work_10`, `ShepherdFacts` `src/ai_work_10/facts.rs:354-376` + `PenFacts` | F10 troupeau, F07 cisailles, F12 item d'élevage, F15 `shearing`/`dyeing`, F13 niveau, F20 compétences | A `:1696` |
| `Sifter` (`:124`) | `ai_work_04`, `SiftFacts` `src/ai_work_04/facts.rs:134-168` | F18 quantité journalière/recette/progrès, F14 mailles (positions), F20 `secondary_skill_level`, F12 `has_space`, F06 `roll` | C `:1828` |
| `Smelter` (`:125`) | `ai_work_04`, `SmelterFacts` `src/ai_work_04/facts.rs:354-444` | F09 fours, F12/F17 fondable et carburant, F16 requêtes, F02 `at_building`/`at_walk_target`, F20 `primary_skill_level`, F23 `actions_done` | C `:1828` |
| `Stablemaster` (`:126`) | `ai_work_10`, `StableFacts` `src/ai_work_10/facts.rs:432-466` + `PenFacts` | F10 montures/chevaux, F14 stall, F22 réservation, F15 `has_herding_module`, F12/F17 nourriture/cuir, F16 requête stacklist, F20 `primary_skill` | A `:1696` |
| `StoneMason` (`:127`) | `ai_work_05`, `CraftFacts::default()` dans `tick` (`src/ai_work_05/trade_ai.rs:173-182`) | F18 recette/tâche d'atelier, F20 vitesse d'artisanat (aucun fait propre) | B `:1838` |
| `StoneSmeltery` (`:128`) | `ai_work_05`, scène `chef(SmelterFacts::default())` (`src/ai_work_05/trade_ai.rs:183-188`) | F09 fours (par défaut), F12/F17 carburant par défaut | B `:1838` |
| `Student` (`:129`) | `ai_study`, `StudyFacts` `src/ai_study/facts.rs:114-137` | F14 étagère, F12 items tenus, F06 `item_draw`/`break_roll` | A `:1884` |
| `SwineHerder` (`:130`) | `ai_work_11`, `SwineFacts` `src/ai_work_11/facts.rs:45-56` | F10 troupeau, F12 carotte inventaire, F07 `main_hand_full` | A `:1732` |
| `Teacher` (`:131`) | `ai_work_06`, `TeacherFacts` `src/ai_work_06/facts.rs:180-231` | F12/F17 papier, F16 requête papier, F21 `pupils`, F02 `at_pupil`/`teacher_seated`, F20 mana/connaissance/intelligence/effet d'enseignement, F06 tirages | A `:1768` |
| `Undertaker` (`:132`) | `ai_work_12`, `UndertakerFacts` `src/ai_work_12/facts.rs:440-495` | F14 tombes, F09 tombe (BE), F07 pelle, F19 creusage/enterrement, F20 compétences/mana/recherches, F12 totems, F13 niveau, F02 `at_grave`/`at_burial`, F06 tirages | A `:1804` |

## 3. Ce qu'aucun canal existant ne donne

Deux faits seulement, après avoir essayé les quatre canaux pour chacun (attachement §1a,
compound via slot §1b, handles de hook §1c, demandes existantes §1d) :

| Fait | Pourquoi aucun canal ne le donne | Symbole SDK exact qui manque | Déjà demandé |
|---|---|---|---|
| F24 — un chemin *calculé* et son atteignabilité (`path`, `path_reaching`, `unreachable`, `idle_pos_reachable`, `rally_reachable`) | Le hook peut *ordonner* (`mob_move_to`/`mob_move_to_path` existent) et lire `isDone` une fois le chemin suivi, mais aucun handle ne rend les nœuds d'un chemin vers une cible, ni un booléen « atteignable » sans le marcher | `fn find_path(&mut self, from: [i32; 3], to: [i32; 3]) -> Option<Path>` (+ `recalc`, coût) ; les options complètes relèvent de `PathingOptions` (`fn pathing_options(&mut self) -> Option<&mut PathingOptions>`) | oui — `src/_audit/DEMANDES_API.md:147` (n° 11) et `:165` (n° 29) |
| F25 — la nutrition d'un stack de nourriture, pour convertir une quantité | Ni l'attachement, ni les compounds, ni `ItemsHost`/`ItemStack { damage, components }` ne donnent une valeur alimentaire ; le cook divise par elle (`src/ai_work_11/cook.rs:243-260`, pile `nutrition` `src/ai_work_11/facts.rs:210-215`) | `fn item_nutrition(&self, item: ItemKey) -> Option<FoodProperties>` | oui — `src/_audit/DEMANDES_API.md:149` (n° 4, avec `item_tier` dont aucun champ de scène n'a besoin : les checks d'outil sont déjà absorbés dans `citizen_has_tool`, `src/ai/facts.rs:403`) |

Essayés et **écartés** (pour ne pas les redemander) :

- **Inventaire du citoyen lu sur l'entité vanilla** : alternative à F12. `PlayerRef::inventory`
  n'existe que pour les joueurs (`generated/mod_api_generated_host.rs:4210`), l'équipement vivant
  seulement (`living_equipment`, `src/ai/MANQUANT.md:61-65`). Le port a déjà choisi un inventaire
  porté par le mod (`crate::inventory`, même section) : c'est donc un ajout au compound (F12),
  pas une demande d'API.
- **Lecture du monde en vrac** (`fn level_block_states`, `src/_audit/DEMANDES_API.md:163`, n° 27) :
  le fait « bloc à une position » existe par position (F08) ; le vrac n'est qu'un coût
  d'aller-retour pour les scans (`LumberjackFacts.tree_candidate`, `src/ai_gather/facts.rs:282`).
  Non bloquant, hors N.
- **Horloge murale** (`fn wall_clock_millis`, `src/_audit/DEMANDES_API.md:137`, n° 13) : aucun
  champ `*Facts` de métier ne lit une date machine ; les champs `game_time` sont F03.
- **Heightmap `_WG`** (`fn level_heightmap`, `src/_audit/DEMANDES_API.md:164`, n° 28) : lue par
  le worldgen, pas par un métier ; la hauteur de sol utile aux métiers est F11.
- **`place_structure`** (`src/_audit/DEMANDES_API.md:145`, n° 6), **`damage_type_in_tag`**
  (`:146`, n° 12), **`declare_enchantment`** (`:154`, n° 17) : ce sont des écritures ou des
  lectures hors scène ; aucun fait du §4 n'en dépend (l'enchanteur lit une recette disponible,
  F18, pas une déclaration).

## 4. Compte final — 25 faits distincts

### 4.0 Définition et méthode

Un « fait distinct » = une **source de vérité** que les règles lisent, regroupée à travers les
structs qui la recopient sous des noms différents (`at` dans `WorkerFacts:262`, `at_building`
dans `CraftFacts:192`, `at` dans `GuardFacts:940` sont un seul fait, F02). Le regroupement est
par source parce que c'est la source qui décide du canal : un fait se branche une fois. Les
champs de *mémoire* des scènes (`Scene.memory`, ex. `src/ai/worker.rs:690`) sont exclus — ce
n'est pas un fait du monde, c'est ce que l'IA retient, et elle le reconstruit à chaque tick
aujourd'hui (§1e). Verdicts : **E** = atteignable aujourd'hui par un canal existant (attachement
§1a, compound déjà écrit §1b, ou handles de hook §1c) sans clé neuve ni symbole neuf ;
**C** = donnée du port (colonie, hutte, citoyen) qu'il faut écrire dans un compound existant
(attachement du citoyen ou compound de hutte/colonie via le slot) — aucun symbole SDK ;
**API** = symbole SDK absent (§3).

### 4.1 L'inventaire

| Fait | Source (exemple mesuré) | Canal | Verdict | Preuve du canal ou de son absence |
|---|---|---|---|---|
| F01 Machine du citoyen : état, cadences, métier, état de table | `Saved` `src/wire_tick/citizen.rs:362-385` | attachement | E | `CITIZEN` `:534`, lu `:694`, réécrit `:706` |
| F02 Position (bloc) et orientation du citoyen | `WorkerFacts.at` `src/ai/facts.rs:262` | hook (handle) | E | `EntityRef::block_position` `generated/mod_api_generated_host.rs:534`, via `host.entity` `src/host/entities.rs:14` ; usage port `src/permissions_api/entities.rs:162-165` |
| F03 Temps du niveau et pluie (globale et au poste) | `CraftFacts.raining` `src/ai_build/crafter.rs:203` | hook (handle) | E | `LevelRef::day_time` `:1876`, `is_raining_at` `:2000`, niveau via `host.level` `src/host/entities.rs:39` |
| F04 Santé, effets, sommeil, invisibilité, mort du citoyen | `GuardFacts.health` `src/entity_ai/facts.rs:947` | hook (handle) | E | `host.living` `src/host/living.rs:15`, `LivingRef::health` `:2750`, `effects` `:2658` (la saturation, elle, est du port : F20) |
| F05 Navigation terminée (`isDone`) | `WorkerFacts.navigation_done` `src/ai/facts.rs:256` | hook (handle) | E | `host.mob` `src/host/mobs.rs:12`, `MobRef::is_done` `:3593` (« `PathNavigation.isDone` », `src/host/mobs.rs:62-64`) |
| F06 Tirages aléatoires rejouables (`coin`, `roll`, `draw`) | `WorkerFacts.roll` `src/ai/facts.rs:273` | hook (handle) | E | `LevelRef::random` `:2019` (`level_random` `src/host/levels.rs:633`) ; `src/_audit/DEMANDES_API.md:180` (D1) |
| F07 Main(s) et armure équipées (outil, livre, main vide) | `InventoryFacts.empty_main_hand` `src/ai/facts.rs:317` | hook (handle) | E | `LivingRef::equipment` `:2868`, `hand_item` `:2875` (`living_equipment` `src/host/living.rs:195`) |
| F08 Bloc, fluide et « chargé » à une position connue | `Blocks.at` `src/ai/facts.rs:161-235` | hook (handle) | E | `LevelRef::block_state` `:1796` (`src/host/levels.rs:330`), `is_loaded` `:1826` (`:373`) |
| F09 Block entity à une position connue : compound et slots d'items | `ComposterFacts.barrels` `src/ai/facts.rs:500` | hook (handle) / compound lu | E | `host.block_entity` `src/host/block_entities.rs:11`, `BlockEntityRef::data` `:50`, `item_slot` `:75` (`generated/mod_api_generated_host.rs:37-90`) |
| F10 Entités d'une zone : animaux, joueurs, items, autres citoyens, cible, véhicule | `HerdFacts.animals` `src/ai_work_09/facts.rs:377` | hook (handle) | E | `LevelRef::entities_in` `:1781`, `all_entities` `:1762`, `MobRef::target` `:3654`, `EntityRef::vehicle` `:795` |
| F11 Hauteur de sol, fluide au sol, bornes du monde | `FishermanFacts.pond_floor_solid` `src/ai_gather/facts.rs:618` | hook (handle) | E | `LevelRef::block_floor_height` `:1650`, `fluid_height` `:2092` |
| F12 Inventaire complet du citoyen (27 slots, comptes, piles à jeter) | `InventoryFacts.dump` `src/ai/facts.rs:325` | attachement (à ajouter) | C | absent de `Saved` `:362-385` ; inventaire vanilla illisible hors joueurs — `src/ai/MANQUANT.md:55-65` |
| F13 Hutte de travail : position, type, niveau, classe attendue | `BuildingFacts.position` `src/ai/facts.rs:411` | attachement + compound hutte (à ajouter) | C | `level` existe dans le compound de hutte (`src/hut.rs:110`, `:187`) et `type` (`building.rs:127`), mais aucune position de hutte dans `Saved` `:362-385`, et `BuildingEntity` ne lit pas `level` (`:120-132`) |
| F14 Positions balisées de la hutte (champs, étangs, sièges, lits, étagères, tombes, patrouilles, mailles) | `PupilFacts.carpets` `src/ai_work_05/facts.rs:84` | compound hutte (à ajouter) | C | le compound ne porte que 5 champs + `initial_data` (`building.rs:75-93`, `src/hut.rs:182-189`) ; `HutFacts` n'a que 2 booléens (`src/wire_tick/hut.rs:122-128`) |
| F15 Modules et réglages de hutte (extensions, type de récolte, réglages d'élevage, menu) | `BeekeeperFacts.harvest_type` `src/ai_work_07/facts.rs:500` | compound hutte/colonie (à ajouter) | C | même absence : `BuildingEntity` `:75-93` ne porte ni module ni réglage |
| F16 Requêtes de la colonie (ouvertes/complétées/pending, priorités, requêtes d'outil) | `BuildingFacts.has_open_sync_request` `src/ai/facts.rs:384` | compound colonie (à ajouter) | C | système du port (`crate::colony_requests`), aucun champ dans `Saved` ni `BuildingEntity` ; le module `ai` le dit fait détenu par l'appelant (`src/ai/MANQUANT.md:95-111`) |
| F17 Stock abstrait de la hutte (comptes « dans la hutte », coffre/outils du conteneur, entrepôt) | `FarmerFacts.compost_in_building` `src/ai_gather/facts.rs:506` | compound hutte (à ajouter) | C | le stock du port vit dans `crate::inventory`/`crate::colony` (choix acté `src/ai/MANQUANT.md:72-73`), pas dans le compound lu au §1b |
| F18 Tâches, recettes disponibles, limites et compteurs d'atelier du métier | `CraftFacts.has_recipe` `src/ai_build/crafter.rs:231` | compound hutte/colonie (à ajouter) | C | `task_queue`/`has_recipe`/`daily_quantity` sont des faits d'appelant (`crafter.rs:227-278`, `src/ai_work_04/facts.rs:140-143`) ; aucune clé dans les compounds du §1 |
| F19 Ordres de chantier et avancement de structure (blueprint, étapes, nœuds de mine/carrière, résultats de pose/minage) | `BuilderFacts.work_order` `src/ai/facts.rs:796` | compound colonie + attachement (à ajouter) | C | ordre du port (`crate::colony`), résultat de pas rapporté par l'appelant (`src/ai/MANQUANT.md:31-48`) |
| F20 Compétences, expérience, recherche (effets, mana, saturation du citoyen) | `TeacherFacts.teaching_effect` `src/ai_work_06/facts.rs:231` | attachement + compound colonie (à ajouter) | C | `skills` est un champ de scène fourni par l'appelant (`src/ai_work_03/facts.rs:517-519`) ; l'expérience n'a pas d'appelant (`src/ai_work_04/facts.rs:58-65`) ; saturation = donnée citoyenne du port |
| F21 Désignations de service du port (malades/patients, élèves, table de menaces, cibles à servir) | `HealerFacts.patients` `src/ai_work_12/facts.rs:373` | compound colonie (à ajouter) | C | présence des entités = F10 (E), mais « malade »/« patient »/« pupil » sont des désignations MineColonies, pas lisibles sur l'entité |
| F22 Réservations du port (cheval/stall, lit assigné) | `CavalryFacts.reservation` `src/entity_ai/facts.rs:1157` | compound hutte (à ajouter) | C | aucun champ de réservation dans `BuildingEntity` `:75-93` ni dans `Saved` `:362-385` |
| F23 Drapeaux de reprise du métier (pause, redémarrage, livreur, actions faites) | `WorkerFacts.paused` `src/ai/facts.rs:251` | attachement (à ajouter) | C | `paused`/`should_restart`/`deliveryman` `:251-259` absents de `Saved` `:362-385` ; `actions_done` (`InventoryFacts:310`) idem |
| F24 Chemin calculé et atteignabilité | `DeliveryFacts.unreachable` `src/ai_build/delivery.rs:186` | — | API | §3 : `find_path` / `PathingOptions` manquants (`src/_audit/DEMANDES_API.md:147` n° 11, n° 29) |
| F25 Nutrition d'un stack de nourriture | `Stack.nutrition` `src/ai_work_11/facts.rs:215` | — | API | §3 : `item_nutrition` manquant (`src/_audit/DEMANDES_API.md:149` n° 4) |

### 4.2 Les trois nombres

| | Faits | Détail |
|---|---:|---|
| Déjà atteignables par un canal existant (E) | **11** | F01–F11 |
| Demandent un ajout au compound (C) | **12** | F12–F23 |
| Demandent une API (API) | **2** | F24, F25 |
| **Total N** | **25** | 11 + 12 + 2 = 25 ✓ |

Non mesuré dans ce ticket : l'exécution réelle des handles en jeu (§1c, réserve), et le coût
d'appels par position pour F08/F10 en balayage (le vrac du §3, `DEMANDES_API.md:163` n° 27, est
une optimisation hors N).

## 5. Ce que ce document rend possible — classé par ce que chaque chantier débloque en jeu

Chaque chantier ci-dessous ne nomme que des faits du §4 ; aucun n'invente de ticket.

1. **Brancher le hook sur les handles et réparer le dispatch (F01–F11, aucun compound ni API
   neufs).** Remplir `WorldFacts` dans `entity_tick` par les handles du §1c, corriger la prémisse
   de `citizen.rs:712`, et passer les faits propres par les `scene_with` existants (§1e) au lieu
   des `scene()` par défaut. Débloque en jeu, pour les 49 métiers : pluie réelle dans les
   ateliers, arrivées au poste fondées sur la position, `navigation_done` des gardes/entraînement/
   écolier, santé et effets des gardes, blocs cibles lus à leur position. C'est le seul chantier
   qui ne demande ni donnée nouvelle ni API.
2. **Écrire l'état du port dans l'attachement du citoyen (F12, F13, F20, F22, F23).** Inventaire
   porté, position/niveau de hutte, compétences/recherche/saturation, réservations, drapeaux de
   reprise. Débloque en jeu : un inventaire qui existe (`full`, piles à jeter, comptes), des
   compétences qui comptent (vitesse d'artisanat, récoltes), et la lecture de la hutte par le hook
   via F09 puisque la position y sera.
3. **Écrire l'état de colonie dans le compound de hutte, lu au slot (F14, F15, F16, F17, F18,
   F19, F21).** Positions balisées, modules/réglages, requêtes, stock, tâches/recettes, ordres de
   chantier, désignations de service — écrits là où le slot voit déjà le monde (§1b), relus ensuite
   par le hook via `BlockEntityRef.data` (F09) une fois F13 en place. Débloque en jeu : les métiers
   spécialisés (éleveurs qui trouvent leurs animaux dans l'enclos balisé, guérisseur/enseignant qui
   connaissent leurs patients/élèves, builder/miner/quarrier qui avancent sur un ordre réel au lieu
   de repartir de zéro — le cas cité au ticket).
4. **API `find_path` (F24, `DEMANDES_API.md:147` n° 11).** Débloque en jeu : l'atteignabilité
   testée sans marcher — bûcheron et pêcheur qui choisissent une cible atteignable, livreur qui
   sait sa hutte cible injoignable, gardes dont le rallye est réellement joignable.
5. **API `item_nutrition` (F25, `DEMANDES_API.md:149` n° 4).** Débloque en jeu : le cook qui
   calcule une quantité de nourriture à servir par pile (`src/ai_work_11/cook.rs:243-260`) au lieu
   d'un nombre inventé par l'appelant.

Hors compte, à ne pas confondre avec les cinq : la lecture en vrac (`DEMANDES_API.md:163` n° 27)
n'optimise que le coût de F08/F10 ; elle ne débloque aucun fait nouveau.
