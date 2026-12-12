# Les faits que le tick vivant laisse au défaut

**Base mesurée** : `bureau/integration` @ **b76bd3d0** (2026-12-12, branche
`bureau/T-0285-les-faits-que-le-tick-vivant-laisse-au-d`, HEAD = base au moment de la mesure).
Audit T-0285 : aucun code de production, une page de mesure.

## Re-vérification (que les fichiers cités n'ont pas bougé)

```
git rev-parse --short HEAD
git diff --stat b76bd3d0..HEAD -- src/ai/worker.rs src/wire_tick/citizen.rs src/ai/facts.rs src/ai_work_12 src/ai_work_10 src/ai_work_06 src/hut.rs src/jobs/tool.rs src/_audit/DEMANDES_API.md
grep -n 'fn hut_facts\|fn facts_of\|fn host_facts' src/wire_tick/citizen.rs
grep -n 'pub at_hospital' src/ai_work_12/facts.rs
```
Sortie non vide ou ligne déplacée = relire les lignes citées avant de croire la table.

## Méthode et univers

- **Univers** : les champs de `WorldFacts` et sous-structs (`WorkerFacts`, `InventoryFacts`,
  `BuildingFacts`, `Blocks`, `JobFacts` — `src/ai/facts.rs:1007-1015`) **plus** les faits
  dérivés que les constructeurs de scène des branches vivantes posent à leur défaut
  (`at_hospital`, `building_level`, miroirs `primary_skill`/`secondary_skill`, …), groupés
  **par fait logique**, pas par branche : une ligne par champ (≈ 450 champs `*Facts` en
  39 structs) rendrait la page illisible, et `building_level` seul a 19 définitions.
- **Exclus** : les mémoires de scène (état propre à la scène, pas un fait du monde) et les
  tirages aléatoires (`coin`/`roll` `src/ai/facts.rs:269,273`, `*_roll`, `draw` : « Not a
  Java call », fournis par l'appelant).
- **Champ écrit seulement en tests = non rempli** : chaque lecteur cité est hors
  `#[cfg(test)]` (dernier `#[cfg(test)]` du fichier vérifié avant la ligne).
- **Verdicts** : `deja-la` = calculable depuis `WorldFacts` déjà porté (position citoyen,
  position hutte, plafond d'outil, onze niveaux) ; `compound` = vient de la colonie/hutte,
  le tick le pourrait depuis la block entity — le champ de `Saved`
  (`src/wire_tick/citizen.rs:491`) ou la clé de compound est nommé, avec ce qui manque ;
  `api-absente` = primitive nommée dans `src/_audit/DEMANDES_API.md` (numéro + ligne) ou
  décrite en une phrase + module qui l'attend. Opérationnalisation des cas limites :
  `compound` si la donnée existe en état persistant lisible sans nouvelle primitive SDK
  (seul le câblage manque) ; `api-absente` si aucune primitive SDK ne la sert.
- Les onze modules orphelins (`CONSTAT-ORPHELINS-20261211.md`, absent de cet arbre) sont
  cités ici seulement comme attente éventuelle, jamais rouverts.

## Ce que le tick vivant remplit réellement (rappel mesuré)

Quatre faits seulement, sur `WorldFacts::default()` :

- les onze niveaux : `facts.worker.skill_levels[…]` dans `hut_facts`
  (`src/wire_tick/citizen.rs:763`, fonction `citizen.rs:761-773`) ;
- la position de hutte : `facts.building.position` depuis `Saved.hut_pos`
  (`citizen.rs:766-767` ; champ `Saved.hut_pos:507`) ;
- le plafond d'outil : `facts.building.max_equipment_level` depuis `Saved.hut_level`
  (`citizen.rs:768-772` ; `Saved.hut_level:512`) ;
- la position du citoyen : `facts_of` (`citizen.rs:1301-1305` : `facts.worker.at =
  situation.at`), chemin `Situation` hors hook ; le chemin hook lit la position dans
  `host_facts` (`citizen.rs:1339`).

`host_facts` le documente lui-même : « Les autres faits restent aux défauts — effets,
inventaire, repas, maladie, deuil, raid » (`citizen.rs:1337-1338` ; le ticket citait
1345-1347, décalage constaté sur cette base). Tout le reste de `WorldFacts::default()`
reste donc au défaut en production — y compris les branches dont le constructeur de scène
reçoit bien `scene.facts.clone()` (ex. herd `src/ai/worker.rs:1760`, service
`worker.rs:1903`) : elles héritent des mêmes défauts.

## Table des faits restés au défaut, par fait logique

| fait | champ (fichier:ligne) | branche qui le lit (fichier:ligne) | site Java | canal | verdict |
| --- | --- | --- | --- | --- | --- |
| arrivée à l'hôpital | `at_hospital` (`src/ai_work_12/facts.rs:368`) | `healer::decide` refuse sinon (`src/ai_work_12/healer.rs:125`) ; `ServiceAi::scene` ne le pose jamais (`src/ai_work_12/mod.rs:626`) | `EntityAIWorkHealer.java:104-106` (`walkToBuilding()`, vérifié dans `/workspace/minecolonies-src`) | `worker.at` vs `building.position`, patron `arrived` (`src/ai_work_10/facts.rs:54`) | deja-la |
| arrivée à l'étagère (repli hutte) | `at_book_shelf` (`src/ai_work_06/facts.rs:95`, `src/ai_study/facts.rs:127`) | `src/ai_work_06/researcher.rs:132` | `AbstractEntityAIBasic.java:800` (doc `facts.rs` work_06) ; `EntityAIWorkResearcher.java:68-75` vérifié | `worker.at` vs `building.position` (repli hutte quand pas d'étagère), patron `arrived:54` | deja-la |
| arrivée à la hutte (générique) | `at_building` (`src/ai_gather/facts.rs:406`) | `src/ai_work_01/brewing.rs:718` | `walkToBuilding` (même famille, `EntityAIWorkHealer.java:106`) | `worker.at` vs `building.position`, `arrived:54` | deja-la |
| compétence primaire recopiée | `primary_skill` (`src/ai_gather/facts.rs:521`) | `src/ai_gather/farmer.rs:514` | `AbstractEntityAICrafting.java:736` (doc `src/ai/facts.rs:282`) | `worker.skill_levels` déjà porté (`citizen.rs:763`) : recopie branche par branche (déjà faite herd/agri/craft, pas partout) | deja-la |
| compétence secondaire recopiée | `secondary_skill` (`src/ai_gather/facts.rs:622`) | `src/ai_work_01/brewing.rs:1124` | idem | idem | deja-la |
| niveau de hutte | `building_level` (`src/ai_gather/facts.rs:384`, 19 définitions au total) | `src/ai_gather/farmer.rs:334` | `building.getBuildingLevel()` (`BuildingMiner.java:177`, doc) | `Saved.hut_level` (`citizen.rs:512`, clé `KEY_HUT_LEVEL:379` / hut `KEY_LEVEL` `src/hut.rs:110`) — aujourd'hui converti en plafond seul (`citizen.rs:768-772`) et la conversion n'est pas injective (`src/jobs/tool.rs:206-214` : 0/1→1, ≥ max→`i32::MAX`) : recopier `hut_level` tel quel | compound |
| embauché | `hired` (`src/ai/facts.rs:241`, défaut `true` `:291`) | machine de base (`src/ai/worker.rs:2655`) | `AbstractEntityAIBasic.java:448` | `Saved.hut_pos.is_some()` + `Saved.job` (`citizen.rs:507,501`) ; manque le câblage (le défaut `true` fait foi aujourd'hui) | compound |
| métier = celui de la hutte | `job_matches_building` (`src/ai/facts.rs:245`) | `src/ai/worker.rs:2680` | `AbstractEntityAIBasic.java:191` | `Saved.job` (`citizen.rs:501`) vs **kind de hutte absent de `Saved`** (seuls pos+level y sont) : manque le kind (lisible `core/blocks kind_of`, cf. `src/hut.rs:202` zone `jobs_of_block`) | compound |
| métier = cette IA | `job_is_this_ai` (`src/ai/facts.rs:249`) | `src/ai/worker.rs:2659` | `AbstractEntityAIBasic.java:453` | `Saved.job == JobAi` courant (`citizen.rs:501`) | compound |
| livreur | `deliveryman` (`src/ai/facts.rs:259`) | `src/ai/worker.rs:2609` | `AbstractEntityAIBasic.java:415` (`job instanceof JobDeliveryman`) | `Saved.job == Deliveryman` (`citizen.rs:501`) | compound |
| en pause | `paused` (`src/ai/facts.rs:251`) | `src/ai/worker.rs:2573` | `citizenData.isPaused()` (`AbstractEntityAIBasic.java:1833`, doc) | **aucun champ `Saved`** : manque `Saved.paused` (+ clé compound citoyen) à créer | compound |
| redémarrage demandé | `should_restart` (`src/ai/facts.rs:253`) | `src/ai/worker.rs:2637` | `citizenData.shouldRestart()` (`:1879`, doc) | idem : manque `Saved.should_restart` | compound |
| hutte existe | `building.exists` (`src/ai/facts.rs:384`) | `src/ai/worker.rs:2655` | `citizenData.getWorkBuilding() != null` (`:191`, doc) | `Saved.hut_pos.is_some()` (`citizen.rs:507`) | compound |
| cible de travail courante | `working_at` (`src/ai/facts.rs:265`) | `src/ai/worker.rs:2697` | `currentWorkingLocation` (`AbstractEntityAIBasic.java:116`, doc) | mémoire persistée du tick précédent : `Saved.memory` (`citizen.rs:525`) — le `walk_to` y est déjà | compound |
| actions faites (seuil de vidage) | `actions_done` (`src/ai/facts.rs:321`) | `src/ai/worker.rs:2607` | `job.getActionsDone()` (`:413`, doc) | compteur produit par la machine elle-même : **aucun champ `Saved`** — manque un compteur persisté | compound |
| inventaire du citoyen (plein, slots, main vide, compostable, dump…) | `InventoryFacts` (`src/ai/facts.rs:315,317,319,325,328,331,333,336`) | `src/ai/worker.rs:2606` (`full`), `src/ai/composter.rs:316` (`compostable`) | `worker.getInventoryCitizen()` (`:412,:1239-1255,:1683`, doc `facts.rs:309-313`) | primitive **lecture d'inventaire d'entité** absente de la surface SDK et de `DEMANDES_API.md` (seul R-13 identité de stack, ligne 227, est interne au port) : `entity_inventory(entity) -> slots`, attendue par `ai_work_12`, `ai_gather`, `ai_work_08` | api-absente |
| outil en main / dans inventaire | `citizen_has_tool` (`src/ai/facts.rs:414`) | `src/entity_ai/guard.rs:224` (`from_world` le recopie :209) | `hasTool()` (doc `guard.rs:209-214`) | même primitive inventaire d'entité (ci-dessus) | api-absente |
| outil en conteneur + requêtes d'outils | `container_has_tool`, `open_tool_requests`, `completed_tool_requests` (`src/ai/facts.rs:416-420`) | `src/ai/worker.rs:2439,2443,2444` | `building.hasTool` / requêtes (`:997,:271`, doc) | contenu de conteneur hutte : les clés BE lues (`src/hut.rs:107-121` : style/mirror/blueprint/level/hired/colony/main) ne portent **aucun** inventaire ; primitive lecture conteneur absente, attendue par `worker.rs` (base) et guard | api-absente |
| requêtes ouvertes/complétées, coffre au needed | `has_open_sync_request`, `completed_requests/sync/async`, `chest_with_needed` (`src/ai/facts.rs:395-411`) | `src/ai/worker.rs:2626,2632,2875` | `AbstractBuilding.java:1565-1579` (doc `facts.rs:401`) | état des requêtes côté colonie : `colony_tick` **DEMANDES n°24, ligne 160** (hors liste, non bloquant — se construit sur `server_tick`+horloge) ; aucune clé requête dans le compound hutte | api-absente |
| priorité de ramassage | `pickup_priority` (`src/ai/facts.rs:390`) | `src/ai/worker.rs:2712` | `building.getPickUpPriority()` (`:1179`, doc) | réglage de bâtiment côté colonie : **DEMANDES n°24 ligne 160** | api-absente |
| ramassage : entité / items présents | `pickup_has_entity`, `pickup_items_present` (`src/ai/facts.rs:425,428`) | `src/ai/worker.rs:2844,2848` | `getPickUpEntity` / items (doc `facts.rs:425-428`) | scan d'entités/items au sol dans un rayon : primitive absente (à demander), module attente = machine de base `worker.rs` | api-absente |
| navigation terminée / chemins | `navigation_done` (`src/ai/facts.rs:256`) ; `path`, `path_reaching`, `path_failed` (`src/ai_gather/facts.rs:280,592-596`) | `src/ai/worker.rs:2918` ; `src/ai_gather/fisherman.rs:266` | `getNavigation().isDone()` (`:1853`, doc) | **`find_path` DEMANDES n°11, ligne 147** (+ `recalc`/blocage) | api-absente |
| blocs du monde (arbre, cultures, eau…) | `Blocks` (`src/ai/facts.rs:161`, `at()` `:185`) ; `tree_candidate` (`src/ai_gather/facts.rs:282`) | `src/ai_gather/lumberjack.rs:302` | `world.getBlockState(pos)` (doc `Blocks::at`) | lecture **unitaire** `level_block_state` existante (`host/levels.rs:330` per DEMANDES) mais aucune lecture vrac : **`level_block_states` DEMANDES n°27, ligne 163** | api-absente |
| position de l'étagère | `book_shelf` (`src/ai_work_06/facts.rs:91`) | `src/ai_work_06/researcher.rs:114` | `BuildingSchool.getRandomBookShelf()` (`BuildingSchool.java:124`, doc ; `EntityAIWorkResearcher.java:71` vérifié) | scan des blocs de la hutte : **DEMANDES n°27 ligne 163** (l'arrivée, elle, est `deja-la` via le repli hutte) | api-absente |
| patients / malades proches | `sick_nearby`, `patients` (`src/ai_work_12/facts.rs:371,373`) | `src/ai_work_12/healer.rs:130,133` | `WorldUtil.getEntitiesWithinBuilding` (`EntityAIWorkHealer.java:112-115`, vérifié) | citoyens malades du bâtiment : **DEMANDES n°24 ligne 160** (état colonie) + scan borné au bâtiment | api-absente |
| menu / nourriture du cuisinier | `menu_empty`, `menu_has_minecolonies_food`, `food_in_inventory` (`src/ai_work_11/facts.rs:242,245,267`) | `src/ai_work_11/cook.rs:507` | `menuModule.getMenu().isEmpty()` (`:153`, doc) | menu = module de bâtiment côté colonie (**n°24 ligne 160**) ; valeur alimentaire : **`item_nutrition` DEMANDES n°4, ligne 149** | api-absente |
| animaux / montures proches | `animals` (`src/ai_work_10/facts.rs:267`), `mounts` (`:445`) | `src/ai_work_10/stablemaster.rs:187,343` | `EntityAIWorkStablemaster.java:640` (doc) | scan d'entités dans un rayon : primitive absente (à demander), modules en attente `ai_work_10`, `ai_work_09` | api-absente |
| saturation et effets actifs | `saturation` (`src/ai_work_07/facts.rs:425`) ; effets (aucun champ `WorldFacts`) | `src/ai_work_07/nether.rs:683` | `citizenData.getSaturation()` (`:963`, doc) ; effets cités `citizen.rs:1337` | `host.living().health` **existe** et `host_facts` lit déjà la santé pour `Situation` (`citizen.rs:1339` s.), mais ni saturation ni liste d'effets en lecture entité : primitive à demander, module `ai_work_07` | api-absente |
| effets de recherche débloqués | `teaching_effect` (`src/ai_work_06/facts.rs:231`) | `src/ai_work_06/teacher.rs:216` | `getResearchEffects().getEffectStrength(TEACHING)` (`ResearchConstants.java:138`, doc) | recherche de colonie : **DEMANDES n°24 ligne 160** | api-absente |
| mortel / invisible | `worker_dead`, `worker_invisible` (`src/ai_work_07/facts.rs:413,411`) | `src/ai_work_07/nether.rs:428,583` | `CitizenData.java:980,:645` (doc) | état citoyen côté colonie (un mort quitte les citoyens) : **n°24 ligne 160** | api-absente |
| arrivée arbre / eau (positions terrain) | `at_tree`, `at_water`, `ponds` (`src/ai_gather/facts.rs:310,606,588`) | `src/ai_gather/lumberjack.rs:360`, `src/ai_gather/fisherman.rs:190` | `walkToTree` / `walkToSafePos` (doc `facts.rs:310,606`) | la **position cible** (arbre, étang) vient du scan blocs (**n°27 ligne 163**) et du chemin (**n°11 ligne 147**) — contrairement à `at_building`, la cible n'est pas déjà portée | api-absente |
| postes de métier (tombe, champ, fourneau, poste de travail) | `at_grave` (`src/ai_work_12/facts.rs:454`), `at_field` (`src/ai_work_09/facts.rs:196`), `at_furnace` (`src/ai_work_03/facts.rs:231`), `at_work_pos` (`src/ai_work_01/facts.rs:321`) | `src/ai_work_12/undertaker.rs:196`, `src/ai_work_09/planter.rs:203` | `walkToSafePos(module.getPositionToWalkTo(world, actionPosition))` (doc `has_tool`, `src/ai_work_09/facts.rs:201`) | positions de postes = registres de modules de bâtiment côté colonie (**n°24 ligne 160**) et/ou scan blocs (**n°27**) ; `at_furnace` mesuré seulement (module tenu par T-0262, aucun fix proposé ici) | api-absente |
| extensions de hutte | `has_extensions` (`src/ai_gather/facts.rs:503`, `src/ai_work_09/facts.rs:184`) | `src/ai_gather/farmer.rs:358`, `src/ai_work_09/planter.rs:175` | modules d'extension du bâtiment (doc) | registre colonie des huttes annexes : **n°24 ligne 160** (la clé `main` (`src/hut.rs:121`) lie une hutte à sa principale, sans énumérer les extensions) | api-absente |
| ordres de travail | `has_work_order` (`src/ai_gather/facts.rs:381`) ; `work_order` quarrier (`src/quarrier/facts.rs:136`) | `src/ai_gather/miner.rs:388` | `building.getWorkOrder()` (`:189,:789`, doc) | ordres côté colonie : **n°24 ligne 160** | api-absente |
| contenus des coffres de hutte | `compost_in_building` (`src/ai_work_08/facts.rs:136`), familles `*_in_building/*_in_hut` (fuel, seed, food…) | `src/ai_work_08/florist.rs:303` | `InventoryUtils` bâtiment (doc `facts.rs` work_08) | inventaires de conteneurs de hutte : aucune clé dans le compound (`src/hut.rs:107-121`) ; primitive lecture conteneur absente (cf. ligne outil-conteneur) | api-absente |

## Comptes et suite

- **35 faits logiques** : **5 `deja-la`**, **10 `compound`**, **20 `api-absente`**.
- **Sans attendre le SDK**, la prochaine vague peut traiter les 15 premiers :
  les 5 `deja-la` (arrivées hutte/hôpital/étagère-en-repli par `arrived`, recopies des
  compétences primaire/secondaire là où elles manquent) et les 10 `compound`
  (`building_level` recopié depuis `Saved.hut_level` sans passer par le plafond,
  `hired`/`job_matches_building`/`job_is_this_ai`/`deliveryman`/`building.exists`
  depuis `Saved.job`+`Saved.hut_pos`, `working_at` depuis `Saved.memory`, plus les trois
  champs `Saved` à créer : `paused`, `should_restart`, compteur `actions_done`).
  `paused`/`should_restart`/`actions_done` demandent un champ `Saved` nouveau, pas une
  primitive SDK.
- **Bloqués sur le SDK** : les 20 `api-absente`. Déjà nommés dans `DEMANDES_API.md` :
  n°27 `level_block_states` (163), n°11 `find_path` (147), n°24 `colony_tick` (160,
  hors liste), n°4 `item_nutrition` (149). **À demander** (aucune entrée DEMANDES) :
  lecture d'inventaire d'entité, lecture de conteneur de hutte, scan d'entités/items
  dans un rayon, saturation + effets actifs en lecture entité. Modules en attente
  principaux : `ai_work_12` (patients), `ai_gather` (arbres/étangs), `ai_work_10`
  (animaux), `ai_work_11` (menu), machine de base `ai/worker.rs` (inventaire, requêtes,
  ramassage).
- Hors table, mesuré au passage : `host_facts` lit déjà santé/heure/pluie pour
  `Situation` (`citizen.rs:1339` s.) — seule la scène du métier reste aux défauts ;
  les branches craft (niveaux, `src/ai/worker.rs:1887` zone) et work05 (faits reçus,
  `worker.rs:1970`) ont progressé depuis T-0252, et `work04` construit une scène
  sans faits monde (défauts `SiftFacts`/`SmelterFacts::new()`, `src/ai/worker.rs:1939,1950`)
  — ce sont des faits de scène, pas des faits monde portés par le tick.
