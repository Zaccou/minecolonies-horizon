# Les faits que le tick vivant laisse au défaut

**Base mesurée** : `79b9d4e7c3b2e21c0af48d3207bc455db7599cb4` (HEAD du jour
2026-12-13, branche `bureau/T-0369-les-trois-pages-de-faits-disent-l-integr`).
Re-mesure T-0369 de la page T-0285 (base `b76bd3d0`) : aucun code de production,
une page de mesure. Chaque `fichier:ligne` ci-dessous a été re-greppé le jour sur
cette base ; les lignes périmées sont retirées ou remplacées par la mesure du jour,
aucun verdict n'est recopié de l'ancienne base.

## Re-vérification (que les fichiers cités n'ont pas bougé)

```
git rev-parse --short HEAD
grep -n 'fn hut_facts\|fn facts_of\|fn host_facts' src/wire_tick/citizen.rs
grep -n 'pub at_hospital' src/ai_work_12/facts.rs
grep -n 'pub struct WorldFacts' src/ai/facts.rs
```
Sortie non vide ou ligne déplacée = relire les lignes citées avant de croire la table.

## Méthode et univers

- **Univers** : les champs de `WorldFacts` et sous-structs (`WorkerFacts`, `InventoryFacts`,
  `BuildingFacts`, `Blocks`, `JobFacts` — `src/ai/facts.rs:1018-1028`) **plus** les faits
  dérivés que les constructeurs de scène des branches vivantes posent à leur défaut
  (`building_level`, miroirs `primary_skill`/`secondary_skill`, …), groupés
  **par fait logique**, pas par branche : une ligne par champ (≈ 450 champs `*Facts` en
  39 structs) rendrait la page illisible, et `building_level` seul a 19 définitions.
  Recomptage du jour : les **35 faits logiques** de T-0285 se répartissent en
  **8 remplis**, **1 mort** (retiré) et **26 restés au défaut** (table ci-dessous).
- **Exclus** : les mémoires de scène (état propre à la scène, pas un fait du monde) et les
  tirages aléatoires (`coin`/`roll` `src/ai/facts.rs:269,273`, `*_roll`, `draw` : « Not a
  Java call », fournis par l'appelant).
- **Champ écrit seulement en tests = non rempli** : chaque lecteur cité est hors
  `#[cfg(test)]` (dernier `#[cfg(test)]` du fichier vérifié avant la ligne).
- **Verdicts** : `deja-la` = calculable depuis `WorldFacts` déjà porté (position citoyen,
  position hutte, plafond d'outil, onze niveaux) ; `compound` = vient de la colonie/hutte,
  le tick le pourrait depuis la block entity — le champ de `Saved`
  (`src/wire_tick/citizen.rs:569`) ou la clé de compound est nommé, avec ce qui manque ;
  `api-absente` = primitive nommée dans `src/_audit/DEMANDES_API.md` (numéro + ligne) ou
  décrite en une phrase + module qui l'attend. Opérationnalisation des cas limites :
  `compound` si la donnée existe en état persistant lisible sans nouvelle primitive SDK
  (seul le câblage manque) ; `api-absente` si aucune primitive SDK ne la sert.
- Les onze modules orphelins (`CONSTAT-ORPHELINS-20261211.md`, absent de cet arbre) sont
  cités ici seulement comme attente éventuelle, jamais rouverts.

## Ce que le tick vivant remplit réellement (rappel re-mesuré)

Sur `WorldFacts::default()`, `hut_facts` (`src/wire_tick/citizen.rs:1024-1103`)
remplit désormais, à chaque tick :

- les six champs inconditionnels : `hired` (`citizen.rs:1030`), `building.exists`
  (`:1031`), `deliveryman` (`:1032`), `inventory.actions_done` (`:1033`), `paused`
  (`:1034`), `should_restart` (`:1035`) ;
- les onze niveaux (`citizen.rs:1036-1038`, boucle `Skill::ALL`) ;
- la position de hutte depuis `Saved.hut_pos` (`:1040` ; champ `Saved.hut_pos:575`) ;
- `job_matches_building` conditionnel (`:1045-1046`, via `hut_job_matches:1599`,
  sinon défaut `true`) ;
- le plafond d'outil **et** le niveau de hutte : `facts.building.max_equipment_level`
  (`:1099`) et `facts.building.level` (`:1100`) depuis `Saved.hut_level`
  (`citizen.rs:580`, clé `KEY_HUT_LEVEL:431`) — deux champs, le niveau tel quel, sans
  passer par le plafond ;
- la position du citoyen : `facts_of` (`citizen.rs:2255` : `facts.worker.at =
  situation.at`), chemin `Situation` hors hook ; le chemin hook lit la position dans
  `host_facts` (`citizen.rs:2297`), qui pose aussi `navigation_done` (`:2326`).

Les branches dont le constructeur de scène reçoit `scene.facts.clone()` héritent de
ces valeurs ; tout le reste de `WorldFacts::default()` (inventaire, requêtes,
ramassage, blocs…) reste au défaut en production.

## Faits remplis ou retirés depuis T-0285 (re-mesure du jour, hors table)

- `at_hospital` (`src/ai_work_12/facts.rs:370`) : rempli à la création
  (`ServiceAi::scene_from`, `src/ai_work_12/mod.rs:697`) **et rafraîchi à chaque tick**
  (`ServiceAi::tick`, `mod.rs:779`, `facts.at_hospital = arrived`, `at_hut:800`) ;
  porte `src/ai_work_12/healer.rs:125`. L'ancienne ligne « jamais posé, non rafraîchi »
  est retirée.
- `hired` (`src/ai/facts.rs:241`) ← `citizen.rs:1030` ; `building.exists`
  (`src/ai/facts.rs:384`) ← `citizen.rs:1031` ; `deliveryman`
  (`src/ai/facts.rs:259`) ← `citizen.rs:1032` ; `inventory.actions_done`
  (`src/ai/facts.rs:321`) ← `citizen.rs:1033` (relu `:1190`, champ `Saved:697`, clé
  `KEY_ACTIONS_DONE:413`) ; `paused` (`src/ai/facts.rs:251`) ← `citizen.rs:1034`
  (champ `Saved.paused:680`, clé `KEY_PAUSED:464`, écrit `:766`) ; `should_restart`
  (`src/ai/facts.rs:253`) ← `citizen.rs:1035` (champ `Saved:687`, clé
  `KEY_SHOULD_RESTART:472`, posé `:776`). Lecteurs : `src/ai/worker/base.rs:511`
  (`hired`/`exists`), `:465` (`deliveryman`), `:429` (`paused`), `:493`
  (`should_restart`), `:463` (`actions_done`).
- `navigation_done` (`src/ai/facts.rs:256`) ← `host_facts` (`citizen.rs:2326`,
  repli défaut `true` documenté `:2287`) ; lecteur `src/ai/worker/base.rs:774`.
- `MinerFacts.at_building` (`src/ai_gather/facts.rs:406`) : **retirée** — aucun
  lecteur (`rg '\.at_building' src/ai_gather/miner.rs` vide hors `at_hut` :
  `miner.rs:377`, `:579`), aucun écrivain ; champ mort, pas un fait resté au défaut.

## Table des faits restés au défaut, par fait logique

| fait | champ (fichier:ligne) | branche qui le lit (fichier:ligne) | site Java | canal | verdict |
| --- | --- | --- | --- | --- | --- |
| arrivée à l'étagère (repli hutte) | `at_book_shelf` (`src/ai_work_06/facts.rs:95`, `src/ai_study/facts.rs:129`) | `src/ai_work_06/researcher.rs:132` ; écrivain vivant `StudyFacts::from_world` (`src/ai_study/facts.rs:173-178`, appelé `src/ai_study/mod.rs:337`) | `AbstractEntityAIBasic.java:800` ; `EntityAIWorkResearcher.java:68-75` | `worker.at` vs `building.position`, patron `at_hut` (`src/ai_work_12/mod.rs:800`) ; branche researcher encore au `Default` `true` (`src/ai_work_06/facts.rs:109`) | deja-la (partiel : étude remplie, researcher au défaut) |
| compétence primaire recopiée | `primary_skill` (`src/ai_gather/facts.rs:521`) | `src/ai_gather/farmer.rs:514` | `AbstractEntityAICrafting.java:736` | recopies faites branche par branche (`src/ai/worker/base.rs:58-63`, `src/ai_work_12/mod.rs:715,722`) mais **pas** farmer/pêcheur (`ai_gather` construit sa scène sans recopie) : `FarmerFacts.primary_skill` reste 0 | deja-la (partiel) |
| compétence secondaire recopiée | `secondary_skill` (`src/ai_gather/facts.rs:622`) | `src/ai_work_01/brewing.rs:1124` | idem | idem (`src/ai/worker/base.rs:59,63`, `src/ai_work_12/mod.rs:719,723`) | deja-la (partiel) |
| niveau de hutte | `building_level` (`src/ai_gather/facts.rs:384`, `:498`, 19 définitions au total) | `src/ai_gather/farmer.rs:334` | `building.getBuildingLevel()` (`BuildingMiner.java:177`, doc) | `hut_facts` pose `BuildingFacts.level` depuis `Saved.hut_level` (`citizen.rs:1100` ; `Saved.hut_level:580`, clé `KEY_HUT_LEVEL:431`) mais `GatherScene::new` (`src/ai_gather/facts.rs:794`) ne le recopie jamais vers `FarmerFacts`/`MinerFacts` — côté gather, reste 0 | deja-la (partiel : source remplie, recopie gather manquante) |
| métier = celui de la hutte | `job_matches_building` (`src/ai/facts.rs:245`) | `src/ai/worker/base.rs:536` | `AbstractEntityAIBasic.java:191` | posé conditionnel (`citizen.rs:1045-1046` via `hut_job_matches:1599`) seulement si hutte + hôte + blueprint lisibles, sinon défaut `true` | compound (conditionnel) |
| métier = cette IA | `job_is_this_ai` (`src/ai/facts.rs:249`) | `src/ai/worker/base.rs:515` | `AbstractEntityAIBasic.java:453` | aucun écrivain de production ; vrai par construction (doc `citizen.rs:961-963`) | compound |
| cible de travail courante | `working_at` (`src/ai/facts.rs:265`) | `src/ai/worker/base.rs:553` (seul effacement `= None`) | `currentWorkingLocation` (`AbstractEntityAIBasic.java:116`, doc) | `Saved.memory` porte le `walk_to` mais n'est jamais recopié vers `working_at` | compound |
| inventaire du citoyen (plein, slots, main vide, compostable, dump…) | `InventoryFacts` (`src/ai/facts.rs:313` ; `full:315`, `needed_count:325`, `empty_main_hand:328`, `compostable:331`, `has_space:333`) | `src/ai/worker/base.rs:462` (`full`), `src/ai/composter.rs:316` (`compostable`) | `worker.getInventoryCitizen()` (`:412,:1239-1255,:1683`, doc `facts.rs:309-313`) | primitive lecture d'inventaire d'entité : **DEMANDES n°30, ligne 167** (`entity_inventory`) ; `actions_done` sort de cette ligne (rempli, ci-dessus) | api-absente |
| outil en main / dans inventaire | `citizen_has_tool` (`src/ai/facts.rs:422`) | `src/entity_ai/guard.rs:243` (`from_world:229`) ; `src/ai/worker/base.rs:285` | `hasTool()` (doc `guard.rs:222`) | même primitive inventaire d'entité (**n°30 ligne 167**) | api-absente |
| outil en conteneur + requêtes d'outils | `container_has_tool`, `open_tool_requests`, `completed_tool_requests` (`src/ai/facts.rs:424,426,428`) | `src/ai/worker/base.rs:295,299-300` | `building.hasTool` / requêtes (`:997,:271`, doc) | contenu de conteneur hutte : **DEMANDES n°31, ligne 168** (`block_entity_slots`) ; compteurs de requêtes = état de bâtiment (**n°24 ligne 161**) | api-absente |
| requêtes ouvertes/complétées, coffre au needed | `has_open_sync_request`, `completed_requests/sync/async`, `chest_with_needed` (`src/ai/facts.rs:403,405,409,412,419`) | `src/ai/worker/base.rs:482,488,668,731` | `AbstractBuilding.java:1565-1579` | état des requêtes côté colonie : **DEMANDES n°24, ligne 161** (`colony_tick`) | api-absente |
| priorité de ramassage | `pickup_priority` (`src/ai/facts.rs:390`) | `src/ai/worker/base.rs:568,585` | `building.getPickUpPriority()` (`:1179`, doc) | réglage de bâtiment côté colonie : **DEMANDES n°24 ligne 161** | api-absente |
| ramassage : entité / items présents | `pickup_has_entity`, `pickup_items_present` (`src/ai/facts.rs:433,436`) | `src/ai/worker/base.rs:700,704` | `getPickUpEntity` / items (doc `facts.rs:433-436`) | scan d'entités/items au sol dans un rayon : **DEMANDES n°32, ligne 139** (`entities_within_radius`) | api-absente |
| blocs du monde (arbre, cultures, eau…) | `Blocks` (`src/ai/facts.rs:161`, `at()` `:187`) ; `tree_candidate` (`src/ai_gather/facts.rs:282`) | `src/ai_gather/miner.rs:216` (`facts.blocks.at`) | `world.getBlockState(pos)` (doc `Blocks::at`) | lecture **unitaire** `level_block_state` existante mais aucune lecture vrac : **`level_block_states` DEMANDES n°27, ligne 164** | api-absente |
| position de l'étagère | `book_shelf` (`src/ai_work_06/facts.rs:91`) | `src/ai_work_06/researcher.rs:114` | `BuildingSchool.getRandomBookShelf()` (`BuildingSchool.java:124`, doc ; `EntityAIWorkResearcher.java:71`) | scan des blocs de la hutte : **DEMANDES n°27 ligne 164** (l'arrivée, elle, est `deja-la` via le repli hutte) | api-absente |
| patients / malades proches | `sick_nearby`, `patients` (`src/ai_work_12/facts.rs:373,375`) | `src/ai_work_12/healer.rs:130,133` | `WorldUtil.getEntitiesWithinBuilding` (`EntityAIWorkHealer.java:112-115`) | citoyens malades du bâtiment : **DEMANDES n°32 ligne 139** (scan) + **n°24 ligne 161** (état colonie) | api-absente |
| menu / nourriture du cuisinier | `menu_empty`, `menu_has_minecolonies_food`, `food_in_inventory` (`src/ai_work_11/facts.rs:242,245,267`) | `src/ai_work_11/cook.rs:507,351,689` | `menuModule.getMenu().isEmpty()` (`:153`, doc) | menu = module de bâtiment côté colonie (**n°24 ligne 161**) ; valeur alimentaire : **`item_nutrition` DEMANDES n°4, ligne 150** | api-absente |
| animaux / montures proches | `animals` (`src/ai_work_10/facts.rs:267`), `nearby_horses` (`:280`), `ground_items` (`:282`), `mounts` (`:445`) | `src/ai_work_10/stablemaster.rs:373,281,187,343` | `EntityAIWorkStablemaster.java:640` (doc) | `animals`/`nearby_horses`/`ground_items` **remplis** par `pen_facts` (`citizen.rs:1361`, pose `:1416,1421`) → `JobFacts::Pen` → `HerdScene::new` (`src/ai_work_10/facts.rs:838`) ; `mounts` reste au défaut 0 : scan (**n°32 ligne 139**) | api-absente (partiel : animaux remplis, montures absentes) |
| saturation et effets actifs | `saturation` (`src/ai_work_07/facts.rs:425`) ; effets (aucun champ `WorldFacts`) | `src/ai_work_07/nether.rs:683` | `citizenData.getSaturation()` (`:963`, doc) | saturation d'entité : **DEMANDES n°33, ligne 169** (« les effets actifs se lisent déjà ») | api-absente |
| effets de recherche débloqués | `teaching_effect` (`src/ai_work_06/facts.rs:231`) | `src/ai_work_06/teacher.rs:216` | `getResearchEffects().getEffectStrength(TEACHING)` (`ResearchConstants.java:138`, doc) | recherche de colonie : **DEMANDES n°24 ligne 161** | api-absente |
| mortel / invisible | `worker_dead`, `worker_invisible` (`src/ai_work_07/facts.rs:413,411`) | `src/ai_work_07/nether.rs:428,583` | `CitizenData.java:980,:645` (doc) | état citoyen côté colonie : **n°24 ligne 161** | api-absente |
| arrivée arbre / eau (positions terrain) | `at_tree`, `at_water`, `ponds` (`src/ai_gather/facts.rs:310,606,588`) | `src/ai_gather/lumberjack.rs:360`, `src/ai_gather/fisherman.rs:190` | `walkToTree` / `walkToSafePos` (doc `facts.rs:310,606`) | la **position cible** (arbre, étang) vient du scan blocs (**n°27 ligne 164**) et du chemin (**n°11 ligne 148**) — contrairement à l'arrivée hutte, la cible n'est pas déjà portée | api-absente |
| postes de métier (tombe, champ, fourneau, poste de travail) | `at_grave` (`src/ai_work_12/facts.rs:456`), `at_field` (`src/ai_work_09/facts.rs:196`), `at_furnace` (`src/ai_work_03/facts.rs:231`), `at_work_pos` (`src/ai_work_01/facts.rs:321`) | `src/ai_work_12/undertaker.rs:196`, `src/ai_work_09/planter.rs:203`, `src/ai_work_03/smelter.rs:323` (via `at_chosen_furnace()`), `src/ai_work_01/brewing.rs:197` | `walkToSafePos(module.getPositionToWalkTo(world, actionPosition))` (doc `has_tool`, `src/ai_work_09/facts.rs:201`) | positions de postes = registres de modules de bâtiment côté colonie (**n°24 ligne 161**) et/ou scan blocs (**n°27**) | api-absente |
| extensions de hutte | `has_extensions` (`src/ai_gather/facts.rs:503`, `src/ai_work_09/facts.rs:184`) | `src/ai_gather/farmer.rs:358`, `src/ai_work_09/planter.rs:175` | modules d'extension du bâtiment (doc) | registre colonie des huttes annexes : **n°24 ligne 161** | api-absente |
| ordres de travail | `has_work_order` (`src/ai_gather/facts.rs:381`) ; `work_order` quarrier (`src/quarrier/facts.rs:136`) | `src/ai_gather/miner.rs:388` | `building.getWorkOrder()` (`:189,:789`, doc) | ordres côté colonie : **n°24 ligne 161** | api-absente |
| contenus des coffres de hutte | `compost_in_building` (`src/ai_work_08/facts.rs:136`), familles `*_in_building/*_in_hut` (fuel, seed, food…) | `src/ai_work_08/florist.rs:303` | `InventoryUtils` bâtiment (doc `facts.rs` work_08) | inventaires de conteneurs de hutte : **DEMANDES n°31 ligne 168** (`block_entity_slots`) | api-absente |

## Comptes et suite

- **35 faits logiques** re-comptés : **8 remplis** (section ci-dessus), **1 retiré**
  (mort, sans lecteur), **26 restés** : **4 `deja-la` partiels** (arrivée étagère,
  `primary_skill`, `secondary_skill`, `building_level`), **3 `compound`**
  (`job_matches_building` conditionnel, `job_is_this_ai` vrai par construction,
  `working_at` jamais recopié), **19 `api-absente`** (dont `animaux` partiel : animaux
  remplis, `mounts` absent).
- **Sans attendre le SDK**, la suite courte : recopier `building_level` et les
  compétences primaire/secondaire côté gather (la source `BuildingFacts.level` et
  `worker.skill_levels` sont déjà remplies), brancher `working_at` depuis
  `Saved.memory`, et poser `job_is_this_ai` à la construction de la scène ou accepter
  le défaut documenté.
- **Bloqués sur le SDK** : les 19 `api-absente`. Déjà nommés dans `DEMANDES_API.md` :
  n°27 `level_block_states` (164), n°11 `find_path` (148), n°24 `colony_tick` (161,
  hors liste), n°4 `item_nutrition` (150), n°30 `entity_inventory` (167),
  n°31 `block_entity_slots` (168), n°32 `entities_within_radius` (139),
  n°33 `entity_saturation` (169). Modules en attente principaux : `ai_work_12`
  (patients), `ai_gather` (arbres/étangs), `ai_work_10` (`mounts`), `ai_work_11`
  (menu), machine de base `src/ai/worker/base.rs` (inventaire, requêtes, ramassage).
- Hors table, mesuré au passage : `host_facts` lit déjà santé/heure/pluie pour
  `Situation` (`citizen.rs:2297` s.) — seule la scène du métier reste aux défauts
  pour les faits listés ci-dessus.
