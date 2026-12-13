# Les booléens d'arrivée qui ferment une décision — verdict mesuré

Base mesurée : `79b9d4e7c3b2e21c0af48d3207bc455db7599cb4` (`bureau/integration`, 13/12/2026, HEAD du jour).
Re-mesure T-0369 de l'ancienne page (base `c4d90725…`) : chaque ligne touchée est
recitée au `fichier:ligne` du jour ou retirée ; aucun verdict n'est recopié de
l'ancienne base. Re-mesure, à recopier telle quelle avant de croire ce fichier :

```
rg -n 'if !.*\.at_[a-z_]*' src -g '*.rs' -g '!**/tests.rs' -g '!**/*_tests.rs'   # 64 portes relevées
rg -n 'pub at_[a-z_]*: bool' src -g '*.rs'          # 38 champs dans tout src, 31 dans */facts.rs
```

Méthode de comptage (identique à la page d'origine) :
un **écrivain** est une affectation `.at_x = …` ou un littéral `at_x: …` qui cible le champ
d'une struct nommée ; **prod** = hors `#[cfg(test)]` et hors `tests.rs`/`*_tests.rs`,
**test** = sous `#[cfg(test)]` ou dans ces fichiers. L'**initialiseur constant**
(`Default` manuelle, `new()`, `ready()`, `arrived()`) est compté dans les écrivains prod
mais nommé à part des **remplissages dérivés** ; un spread `..Default::default()` n'est pas
un site (la valeur est celle du `Default` cité). Les champs sont regroupés **par struct**,
pas par module de porte : plusieurs homonymes vivent dans des structs différentes et des
portes d'autres modules lisent `CraftFacts`/`SmelterFacts` (voir §1).

Écart avec la table du ticket d'origine, inchangé sur ce sha : le ticket annonçait « 13 champs, 11 modules »
mais sa table listait 15 lignes ; la re-mesure donne **64 portes, 32 couples (module de porte,
nom), 31 champs booléens de struct** (§1) — recompté le jour, inchangé. En cas de désaccord,
la re-mesure ci-dessous fait foi.

Verdicts (ticket §2) : **(1)** source dans `WorldFacts` → portable maintenant, fonction nommée ;
**(2)** cible = position de module/bâtiment/patient hors `WorldFacts` → `api-absente`, entrée
`DEMANDES_API.md` citée ou « aucune entrée dédiée » dit ; **(3)** initialiseur constant `true`
→ panne silencieuse (le métier se croit arrivé) ; **(4)** écrivain de production dérivé présent
→ pas un trou. Quand (3) et la source (1)/(2) coexistent, les deux sont écrits.

`WorldFacts` (`src/ai/facts.rs:1018-1028`) ne porte que `worker` (dont `at: Pos`), `inventory`,
`building` (`position`, `level`), `blocks` (`Blocks::at(pos)`, `src/ai/facts.rs:187` : lit le
bloc à une position **déjà connue**, ne la découvre pas) et `job`. Donc une arrivée à la
hutte — `worker.at` à portée de `building.position` — est calculable maintenant par le patron
`at_hut` là où le module le porte déjà, à copier/importer sinon (cas `CraftFacts.at_building`,
`SmelterFacts.at_building` au §1) ; toute cible dont la position n'est ni `building.position` ni
découvrable par `Blocks::at` est une position de module (`api-absente`).

## 1+2. Porte, écrivains, verdict — par champ de struct

| Champ (déclaration) | Porte(s) `if !…` | Écrivains prod | Écrivains test | Verdict / source |
| --- | --- | --- | --- | --- |
| `BuilderFacts.at_construction_site` (`src/ai/facts.rs:875`) | `src/ai/builder.rs:239`, `:308` | 0 dérivé ; initialiseur `false` `src/ai/facts.rs:941` | 5 : `builder.rs:708`, `:784`, `:800`, `:863`, `src/ai/tests.rs:65` | **(2)** `walkToConstructionSite(block)` : le bloc du chantier (blueprint/work order) n'est pas dans `WorldFacts`. Plus proche : `DEMANDES_API.md` n°27 `level_block_states` (`:164`, lecture de blocs) ; **aucune entrée dédiée « position du chantier »**. |
| `CraftFacts.at_building` (`src/ai_build/crafter.rs:192`) | `crafter.rs:482` ; `src/ai_work_01/brewing.rs:718`, `:800` (`base: &CraftFacts`) ; `src/ai_work_02/crusher.rs:122`, `:166`, `:281` (`scene.craft`) ; `src/ai_work_04/sifter.rs:189` (`facts.craft`, `SiftFacts.craft` `src/ai_work_04/facts.rs:134-139`) | **dérivé vivant partiel** : scierie/tamisier via `citizen.rs:1071-1072` (mesure `:1041-1043`) ; brasserie (`Scene::new(CraftFacts::default())`, `src/ai_work_01/mod.rs:279` ; `scene_with_levels:300` ne remplit que les compétences) et concasseur (`CraftFacts::default()`, `src/ai_work_02/state.rs:479` ; `job_facts_with_levels` `src/ai_work_02/mod.rs:249` idem) restent au défaut ; initialiseur `true` `src/ai_build/crafter.rs:286` | 9 : `crafter.rs:994`, `brewing.rs:1228`, `:1616`, `src/ai_work_01/state.rs:854`, `crusher.rs:423`, `:457`, `:638`, `src/ai/worker.rs:3154`, `src/ai_work_04/sifter.rs:452` | **(4) partiel** (scierie/tamisier, écrivain vivant) + **(3)** (brasserie/concasseur au défaut `true`) ; **(1)** latent : cible = hutte = `building.position`, patron `at_hut` (`src/ai_work_12/mod.rs:800`) à créer/importer dans `ai_build`. |
| `CraftFacts.at_work_position` (`src/ai_build/crafter.rs:248`) | `src/ai_build/crafter.rs:701` | 0 dérivé ; initialiseur `true` `src/ai_build/crafter.rs:310` | 3 : `crafter.rs:1240`, `src/ai_work_01/state.rs:899`, `src/ai/worker.rs:3157` | **(3)** + **(2)** : position de travail du module, hors `WorldFacts` ; aucune entrée dédiée. |
| `DeliveryFacts.at_warehouse` (`src/ai_build/delivery.rs:169`) | `src/ai_build/delivery.rs:305`, `:537` | 0 dérivé ; initialiseur `true` `src/ai_build/delivery.rs:212` | 2 : `delivery.rs:730`, `:1047` | **(3)** + **(2)** : position de l'entrepôt hors `WorldFacts` ; plus proche n°31 `block_entity_slots` (`DEMANDES_API.md:168`, contenu d'un conteneur, pas sa position), aucune dédiée. |
| `DeliveryFacts.at_target` (`src/ai_build/delivery.rs:184`) | `src/ai_build/delivery.rs:377`, `:460`, `:503` | 0 dérivé ; initialiseur `true` `src/ai_build/delivery.rs:219` | 3 : `delivery.rs:857`, `:956`, `:1091` | **(3)** + **(2)** : cible de la livraison (position de tâche), hors `WorldFacts` ; aucune dédiée. |
| `FarmerFacts.at_cell` (`src/ai_gather/facts.rs:515`, doc `walkToSafePos(position.above())`) | `src/ai_gather/farmer.rs:471` | 0 écrivain de production ; `FarmerFacts` derive `Default` (`src/ai_gather/facts.rs:495`) → `false`, refus à chaque tick | 2 : `farmer.rs:1007`, `src/ai/worker.rs:2771` | **(2)** cellule du champ (`field` + `working_offset`, faits de module, pas `WorldFacts`) ; plus proche n°27 (`:164`), aucune dédiée. |
| `MinerFacts.at_ladder` (`src/ai_gather/facts.rs:386`, doc `walkToWorkPos(building.getLadderLocation())`) | `src/ai_gather/miner.rs:570` | 0 écrivain de production ; derive `Default` (`src/ai_gather/facts.rs:374`) → `false` | 0 | **(2)** position de l'échelle = registre du bâtiment mineur, hors `WorldFacts` ; aucune dédiée. |
| `FishermanFacts.at_water` (`src/ai_gather/facts.rs:606`, doc `walkToSafePos(job.getWater().getB())`) | `src/ai_gather/fisherman.rs:190` | 0 dérivé ; derive `Default` (`src/ai_gather/facts.rs:585`) → `false` | 2 : `fisherman.rs:444`, `:618` | **(2)** position de l'étang, découverte par scan de blocs ; plus proche n°27 `level_block_states` (`:164`), aucune dédiée « position de l'eau ». |
| `StudyFacts.at_book_shelf` (`src/ai_study/facts.rs:129`) | `src/ai_study/mod.rs:411` | **dérivé vivant** : `StudyFacts::from_world` `src/ai_study/facts.rs:173-178` (`book_shelf = world.building.position`, `at_book_shelf: !unreported && world.worker.at.is_within_reach(book_shelf, 4)`), appelé à chaque tick via `src/ai_study/mod.rs:337` ; initialiseur `false` `facts.rs:148` | 6 : `src/ai_study/tests.rs:104`, `:177`, `:206`, `:241`, `:280`, `:325` | **(4)** pas un trou : écrivain de production dérivé, branché chaque tick. **(1)** borne : l'étagère réelle, si elle diffère de la hutte, n'est pas portée — `from_world` confond volontairement les deux (doc `facts.rs:165-178`). |
| `AlchemistFacts.at_work_pos` (`src/ai_work_01/facts.rs:321`) | `src/ai_work_01/brewing.rs:197`, `:306`, `:338`, `:428`, `:499` ; `src/ai_work_01/harvest.rs:123`, `:176` | 0 dérivé ; initialiseur `true` `src/ai_work_01/facts.rs:359` (`scene_with_levels` remplit les compétences, pas `at_work_pos`) | 1 : `brewing.rs:1603` | **(3)** + **(2)** : poste de l'alchimiste (position de module), hors `WorldFacts` ; aucune dédiée. |
| `BakerFacts.at_work_pos` (`src/ai_work_01/facts.rs:453`) | `src/ai_work_01/furnace.rs:182`, `:245`, `:313`, `:387` | 0 dérivé ; initialiseur `true` `src/ai_work_01/facts.rs:482` | 1 : `furnace.rs:1063` | **(3)** + **(2)** : four du boulanger, idem ci-dessus. |
| `SmelterFacts.at_building` (`src/ai_work_04/facts.rs:356`) — **ai_work_04, pas `CraftFacts`** | `src/ai_work_04/smelter.rs:230` ; `src/ai_work_11/cook.rs:451` (`facts.furnace`, `CookFacts.furnace: SmelterFacts` `src/ai_work_11/facts.rs:235`) | **dérivé vivant partiel** : métier fondeur via `citizen.rs:1085` (mesure `:1041-1043`) ; initialiseur `true` dans **`new()`** `src/ai_work_04/facts.rs:452`, pas dans `Default` (derive `Default:353` → `false`). Chemin cook : `CookFacts::default()` (`src/ai_work_11/mod.rs:197`) → `SmelterFacts::default()` (`facts.rs:306`) = refus ; `CookFacts::new()` (`facts.rs:277-279`) → `new()` = `true` | 5 : `smelter.rs:1028`, `cook.rs:1748`, `:1755`, `src/ai_work_11/tests.rs:131`, `src/ai/worker_tests.rs:2389` | **(4) partiel** (fondeur, écrivain vivant) + **(3) par `new()`** + refus par `default()` sur le chemin cook ; **(1)** latent : cible hutte calculable par le patron `at_hut` (`src/ai_work_12/mod.rs:800`) à créer/importer dans `ai_work_04`. La porte `sifter.rs:189` lit `CraftFacts` (ligne ci-dessus). |
| `SmelterFacts.at_walk_target` (`src/ai_work_04/facts.rs:433`) | `src/ai_work_04/smelter.rs:509`, `:534`, `:605` | 0 dérivé ; initialiseur `true` dans `new()` `src/ai_work_04/facts.rs:472` (derive `Default` → `false`) | 3 : `smelter.rs:1336`, `:1484`, `:1596` | **(3) par `new()`** + **(2)** : cible de marche vers le four (position de module) ; aucune dédiée. |
| `PupilFacts.at_building` (`src/ai_work_05/facts.rs:74`) | `src/ai_work_05/pupil.rs:375` | 0 dérivé ; initialiseur `true` `src/ai_work_05/facts.rs:139` (`Default` manuelle `:129`). Chemin prod : `PupilScene::new(PupilFacts::default())` (`src/ai_work_05/trade_ai.rs:281`) | 3 : `pupil.rs:1014`, `src/ai_work_05/tests.rs:355`, `:383` | **(3)** panne silencieuse sur le chemin vivant ; **(1)** latent (hutte, même copie/import du patron `at_hut`). |
| `PupilFacts.at_seat` (`src/ai_work_05/facts.rs:77`) | `src/ai_work_05/pupil.rs:403` | 0 dérivé ; initialiseur `true` `src/ai_work_05/facts.rs:140` (même `Default`) | 2 : `pupil.rs:998`, `src/ai_work_05/tests.rs:393` | **(3)** + **(2)** : siège (position de module) ; aucune dédiée. |
| `ResearcherFacts.at_book_shelf` (`src/ai_work_06/facts.rs:95`) | `src/ai_work_06/researcher.rs:132` | 0 dérivé ; initialiseur `true` `src/ai_work_06/facts.rs:109` (`Default` manuelle, doc : repli hutte quand la liste d'étagères est vide) | 3 : `researcher.rs:316`, `:349`, `src/ai_work_06/tests.rs:181` | **(3)** + **(1)** partiel : le repli hutte est calculable (`at_hut` `src/ai_work_06/mod.rs:566`, déjà appelé `researcher.rs:108`), l'étagère réelle est une position de scan (**n°27**, `:164`). |
| `TeacherFacts.at_pupil` (`src/ai_work_06/facts.rs:212`) | `src/ai_work_06/teacher.rs:176` | 0 dérivé ; initialiseur `true` `src/ai_work_06/facts.rs:245` | 1 : `teacher.rs:495` | **(3)** + **(2)** : position de l'élève (entité) ; plus proche n°32 `entities_within_radius` (`DEMANDES_API.md:139`), pas d'entrée dédiée « position de l'élève ». |
| `GoalAnswers.at_target` (`src/ai_work_08/facts.rs:225`) | `src/ai_work_08/florist.rs:399`, `:471` | **dérivé vivant et branché** : `measured_answers` `src/ai_work_08/facts.rs:562-576` (calcul `:564`), appelé en production `src/ai/worker.rs:2043` (branche agri) et `:2523` (`tick_agri`) ; constructeur-réponse `arrived()` `:247` (initialiseur `:249`) | 0 littéral/affectation relevé (les tests passent par `arrived()`/`measured_answers`) | **(4)** pas un trou : écrivain dérivé branché en production. Reste non mesuré : `mined`/`transferred` (l'arrivée seule est portée). L'ancienne ligne « dérivé non branché » est retirée. |
| `PlanterFacts.at_field` (`src/ai_work_09/facts.rs:196`, doc `walkToSafePos(field.getPosition())`) | `src/ai_work_09/planter.rs:203` | 0 dérivé ; derive `Default` → `false` | 3 : `planter.rs:599`, `:710`, `src/ai_work_09/tests.rs:68` | **(2)** position du champ (module), hors `WorldFacts` ; plus proche n°27 (`:164`), aucune dédiée. |
| `ServeCitizen.at_work_pos` (`src/ai_work_11/facts.rs:134`) | `src/ai_work_11/cook.rs:601` | 0 dérivé ; initialiseur `true` dans **`ready()`** `src/ai_work_11/facts.rs:161` | 1 : `cook.rs:1461` | **(3) par `ready()`** + **(2)** : position du citoyen servi (entité) ; plus proche n°32 (`:139`), aucune dédiée. |
| `ServePlayer.at_work_pos` (`src/ai_work_11/facts.rs:185`) | `src/ai_work_11/cook.rs:674` | 0 dérivé ; initialiseur `true` dans `ready()` `src/ai_work_11/facts.rs:199` | 1 : `src/ai_work_11/tests.rs:363` | **(3) par `ready()`** + **(2)** : position du joueur ; plus proche n°32 (`:139`), aucune dédiée. |
| `EnchanterFacts.at_drain_building` (`src/ai_work_12/facts.rs:135`) | `src/ai_work_12/enchanter.rs:256` | **dérivé vivant** : `ServiceAi::tick` rafraîchit `facts.at_drain_building = arrived` (`src/ai_work_12/mod.rs:782`, sous `building.exists`, `at_hut:800`) ; derive `Default` → `false` avant le tick | 9 : `enchanter.rs:654`, `:664`, `:679`, `:695`, `:731`, `:766`, `src/ai_work_12/tests.rs:693`, `src/ai/worker.rs:3299`, `:3429` | **(4) partiel / (1)** : LA source calculable est la hutte (`building.position` via `at_hut`) ; si le drain vise un autre bâtiment, sa position reste hors `WorldFacts` ; aucune entrée dédiée. L'ancienne ligne « 0 dérivé, refus à convention seule » est périmée. |
| `HealerFacts.at_hospital` (`src/ai_work_12/facts.rs:370`) | `src/ai_work_12/healer.rs:125` | **dérivé vivant, rafraîchi chaque tick** : `ServiceAi::scene_from` (`src/ai_work_12/mod.rs:697`, `!unreported && at_hut(&world)`) **et** `ServiceAi::tick` (`mod.rs:779`, `facts.at_hospital = arrived` sous `building.exists`, `at_hut:800`) ; derive `Default` → `false` | 10 : `healer.rs:563`, `:596`, `:969`, `:1046`, `:1086`, `src/ai_work_12/tests.rs:207`, `:642`, `:675`, `src/ai/worker_tests.rs:2611`, `src/ai/worker.rs:3373` | **(4)** pas un trou : écrivain prod présent **et rafraîchi** à chaque tick (`tick:776-779`) ; **(1)** source `WorldFacts` (`worker.at` vs `building.position` via `at_hut`). L'ancienne ligne « non rafraîchi après création » est retirée. |
| `HealerFacts.at_target` (`src/ai_work_12/facts.rs:391`) | `src/ai_work_12/healer.rs:261`, `:304`, `:385`, `:433`, `:463` | 0 dérivé ; derive `Default` → `false` | 9 : `healer.rs:567`, `:798`, `:932`, `:968`, `:1011`, `:1045`, `src/ai_work_12/tests.rs:209`, `:643`, `:674` | **(2)** cible de l'état courant = patient (entité) ; entrée dédiée le scan : n°32 `entities_within_radius` (`DEMANDES_API.md:139`, champs `patients` `src/ai_work_12/facts.rs:375`) — mais la position du patient n'est portée nulle part dans `WorldFacts`. |
| `UndertakerFacts.at_grave` (`src/ai_work_12/facts.rs:456`, doc `walkWithProxy(gravePos, 3)`) | `src/ai_work_12/undertaker.rs:196`, `:237`, `:267` | 0 dérivé ; derive `Default` → `false` | 4 : `undertaker.rs:411`, `:573`, `src/ai_work_12/tests.rs:722`, `src/ai/worker_tests.rs:2651` | **(2)** `gravePos` = registre du cimetière (module), hors `WorldFacts` ; plus proche n°27 (`:164`), aucune dédiée « tombe ». |
| `UndertakerFacts.at_burial` (`src/ai_work_12/facts.rs:469`, doc `walkWithProxy(burialPos.getA(), 4)`) | `src/ai_work_12/undertaker.rs:314` | 0 dérivé ; derive `Default` → `false` | 3 : `undertaker.rs:412`, `:796`, `src/ai_work_12/tests.rs:723` | **(2)** `burialPos`, idem ci-dessus. |
| `ConcreteFacts.at_work_pos` (`src/ai_work_13/facts.rs:151`) | `src/ai_work_13/concrete_mixer.rs:224`, `:252` | 0 dérivé ; initialiseur `true` `src/ai_work_13/facts.rs:186` (`Default` manuelle). Chemin prod : `Scene::new(ConcreteFacts::default())` (`src/ai_work_13/mod.rs:159-160`) | 1 : `src/ai_work_13/tests.rs:125` | **(3)** + **(2)** : position de travail (module), hors `WorldFacts` ; aucune dédiée. |
| `sleep::Scene.at_bed` (`src/entity_ai/sleep.rs:85`, doc `walkToPosInBuilding(citizen, usedBed, home, 12)`) | `src/entity_ai/sleep.rs:162` | 0 dérivé ; derive `Default` → `false` | 3 : `sleep.rs:335`, `:346`, `:357` | **(2)** `usedBed`/lit de la hutte (position de module), hors `WorldFacts` ; plus proche n°27 (`:164`), aucune dédiée « lit ». Homonyme hors des 64 portes : `sick::Scene.at_bed` (`src/entity_ai/sick.rs:79`, tests `sick.rs:613`, `:635`). |
| `QuarrierFacts.at_quarry` (`src/quarrier/facts.rs:126`, doc `walkToBuilding(quarry)`) | `src/quarrier/mod.rs:458` | 0 dérivé ; derive `Default` → `false`, scène par défaut | 2 : `src/quarrier/tests.rs:32`, `:164` | **(2)** position de la carrière : le champ `quarry` existe dans les faits (`src/quarrier/facts.rs:124`) mais n'est rempli par aucun écrivain de production ; plus proche n°27 (`:164`), aucune dédiée. |
| `QuarrierFacts.at_work_site` (`src/quarrier/facts.rs:154`, doc `walkToConstructionSite(blockToMine)`) | `src/quarrier/mod.rs:662` | 0 dérivé ; derive `Default` → `false` (même chemin prod que ci-dessus) | 5 : `src/quarrier/tests.rs:534`, `:550`, `:590`, `:603`, `:618` | **(2)** bloc à miner (blueprint), hors `WorldFacts` ; plus proche n°27 (`:164`), aucune dédiée. |
| `SmelterFacts.at_furnace` (**champ** `pub at_furnace: bool`, `src/ai_work_03/facts.rs:231`), lu via la méthode `Scene::at_chosen_furnace` (`src/ai_work_03/facts.rs:585`) — hors croisement direct du ticket : les portes lisent la méthode, pas le champ | `src/ai_work_03/smelter.rs:323`, `:390`, `:484`, `:557` (`if !….at_chosen_furnace()`) | 0 écrivain de production ; derive `Default` (`src/ai_work_03/facts.rs:169`) → `false`, et `at_chosen_furnace` rend `false` sans four en mémoire | 11 : `src/ai_work_03/tests.rs:370`, `:485`, `:607`, `:629`, `:654`, `:669`, `:684`, `:703`, `:776`, `:879`, `:977` | **(2)** `furnacePos` = mémoire du module (`Memory::furnace_pos`), hors `WorldFacts` ; aucune dédiée. Module `ai_work_03` tenu par T-0262 : mesuré ici, aucun fix proposé. |

Bilan par famille (31 booléens, re-compté le jour) : **13 initialiseurs constants `true`**
sans remplissage dérivé (panne silencieuse), **12 refus** (`Default`/`false`, 0 écrivain
prod dérivé, dont `SmelterFacts.at_furnace` lu via `at_chosen_furnace`), **6 dérivés
vivants ou partiels** (`StudyFacts.at_book_shelf`, `HealerFacts.at_hospital` rafraîchi
chaque tick, `EnchanterFacts.at_drain_building` rafraîchi au tick, `GoalAnswers.at_target`
branché, `CraftFacts.at_building` et `SmelterFacts.at_building` partiels — vivants sur un
chemin, au défaut `true`/`false` sur l'autre). Total 13 + 12 + 6 = 31, inchangé en nombre,
déplacé en contenu par rapport à l'ancien bilan (15 / 13 / 2 / 1).

## 2 (suite). L'exemple `at_hut` du ticket est faux sur ce sha

Le ticket d'origine écrivait : `at_hut` non appelé par les métiers du module.
Mesuré sur `79b9d4e7` par `rg -n 'at_hut\(' src/ai_work_12 -g '*.rs'` : la définition
est `src/ai_work_12/mod.rs:800` ; `enchanter.rs:108` (`if !at_hut(facts)`) et
`undertaker.rs:157` (idem) l'appellent, `scene_from:697` et `tick:776-782` la
consomment pour `at_hospital`/`at_drain_building`. Seul `healer.rs` ne l'appelle pas
directement — il lit le champ `at_hospital` rempli par le tick. Les modules frères
portent la leur : `ai_work_06/mod.rs:566` → `researcher.rs:108`, `teacher.rs:98` ;
`ai_gather/mod.rs:486` ; `ai_work_11/mod.rs:521`.

## 3. Re-mesure des trois raccordements d'ORPHELINS, et les audits périmés

Numérotation : `ORPHELINS.md:336-365` classe 1=`building_events_api`, 2=`recipe_utils`,
3=`settings_factories` ; le ticket les appelle #1/#2/#3 dans un autre ordre. On suit les noms.

### Les deux raccordements écartés (aucun consommateur vivant)

- **`recipe_utils` — écarté.** Le point d'accroche proposé est `RecipeStorage::generic()`
  (`src/crafting_api/recipes.rs:1354` et suivants). `rg -n '\.generic\(\)' src -g '*.rs'`
  rend 4 sites (`recipes.rs:1354`, `:1371`, `:1381`, `:1393`) et `#[cfg(test)]` commence
  à `recipes.rs:1072` : **0 appelant de production**. Brancher `recipe_utils::create`
  là-dedans livrerait un modèle derrière une porte que personne ne franchit.
- **`settings_factories` — écarté, mort deux fois.** `install_in_scope`
  (`src/rs_factory/init.rs:250`) n'a que des appelants de test : `init.rs:563`, `:601`,
  `:625`, `:627`, `:638`, `:729` (après `#[cfg(test)]` `:463`) et `src/rs_factory/mod.rs:370`
  (après `#[cfg(test)]` `:268`). Et `Controller::new` n'est construit nulle part en production
  hors `src/rs_factory/` (tous ses sites dans le module sont sous ses `#[cfg(test)]` internes).
  L'adaptateur serait derrière un appelant de test **et** un constructeur jamais appelé en prod.

### Le troisième : `building_events_api` — déjà retiré, plus une décision en attente

L'ancienne page disait « décision Simon » (38 tests, retrait = −38 sur la page `/port`).
Re-mesure du jour : **le module a disparu de l'arbre**. `src/building_events_api/` est
absent, aucun `pub mod building_events_api` dans `src/lib.rs` ; retrait par les commits
`ea888a7d` (T-0359) et `051a63df` (T-0357, renvoi vers le census `docs/building_events_api.md`).
Le doublon vit désormais dans `manager_04::building_events::complete`
(`src/manager_04/building_events/`, `pub mod building_events` `src/manager_04/mod.rs:73`).
Compte de tests du module retiré : **0** (plus de module à compter). La section
« décision à porter à Simon » est retirée comme périmée.

### `FAITS_VIVANTS.md` re-mesurée (T-0369, même base) : ce qui a bougé

La page `FAITS_VIVANTS.md` a été re-mesurée ce jour sur `79b9d4e7` (voir sa propre
en-tête). Les anciennes lignes `compound` périmées y sont retirées : `hired`,
`deliveryman`, `paused`, `should_restart`, `building.exists`, `actions_done` sont
remplis par `hut_facts` (`FAITS_VIVANTS.md:77-86`, citations `citizen.rs:1030-1035`) ;
`building_level` est posé côté hutte mais pas recopié côté gather
(`FAITS_VIVANTS.md:100`) ; `job_matches_building` n'est rempli que conditionnellement
(`FAITS_VIVANTS.md:101`), `job_is_this_ai` reste vrai par construction sans écrivain
(`FAITS_VIVANTS.md:102`), `working_at` n'est jamais recopié depuis `Saved`
(`FAITS_VIVANTS.md:103`) ; `at_hospital` est rempli **et rafraîchi chaque tick**
(`FAITS_VIVANTS.md:72-74`) ; `MinerFacts.at_building` est retiré comme mort, sans
lecteur (`FAITS_VIVANTS.md:89`). Comptes FAITS du jour : 35 faits = 8 remplis +
1 retiré + 26 restés (4 `deja-la` partiels, 3 `compound`, 19 `api-absente`).

### `tick_colony` tourne — `SCENARIO_ETAT.md` §4 point 4 est périmé

`SCENARIO_ETAT.md:59` (« `tick_colony` n'a aucun hook … ne tourne pas en jeu ») reste
faux sur ce sha, à une nuance près. Chaîne mesurée : `tick_colony(&mut colony, 1)` à
`src/wire_tick/mod.rs:547`, dans `tick_town_hall_with` (`:530`, définition de
`tick_colony:326`) ← `advance_town_hall_with` (`src/tile_entities/slow.rs:218`,
appel `:735`) ← `tick_slow_with` (`slow.rs:720`) ← `tick_slow` (`slow.rs:835`) ←
le slot de boucle (`src/loops/hut_tick.rs:274`). Nuance à écrire : il n'y a toujours
pas de hook moteur dédié à la colonie, mais `tick_colony` tourne en jeu via le slot
de la mairie — ce n'est pas un câblage restant à faire.

### Les primitives déjà demandées dans `DEMANDES_API.md`

`entity_inventory` n°30 (`src/_audit/DEMANDES_API.md:167`), `block_entity_slots` n°31
(`:168`), `entity_saturation` n°33 (`:169`) — et `entities_within_radius` n°32 est à
**`:139`**, pas dans `:167-169`. `FAITS_VIVANTS.md` les cite désormais par numéro et
ligne du jour (n°24 `colony_tick` à `:161`, n°27 `level_block_states` à `:164`,
n°11 `find_path` à `:148`, n°4 `item_nutrition` à `:150`). Aucune de ces entrées ne
porte une position de poste/siège/tombe/lit — c'est pourquoi les verdicts (2) du §1
citent n°27 quand n°32 ne suffit pas.

## Annexe. Champs sans porte directe `if !….<champ>` (hors des 64, décompte corrigé)

6 champs nouveaux ici (+ `sick::at_bed` déjà cité §1 = 7 champs sans porte directe sur le
nom du champ) : leur lecteur est `if cond && !….at_…`, positif, ou absent. Ils ferment quand
même une décision quand un lecteur existe (tous sauf `MinerFacts.at_building`, sans lecteur) ;
on les mesure pour ne pas les rouvrir par ignorance du motif.

`SmelterFacts.at_furnace` n'est pas recompté ici : déjà au §1 (dernière ligne), lu via
`Scene::at_chosen_furnace` (`src/ai_work_03/facts.rs:585`), dont les portes
`if !scene.at_chosen_furnace()` entrent dans les 64 relevées au motif `at_` — ni nouveau, ni
hors des 64. Conclusion inchangée.

| Champ | Lecteur | Écrivains prod / test | Verdict |
| --- | --- | --- | --- |
| `LumberjackFacts.at_tree` (`src/ai_gather/facts.rs:310`, doc `walkToTree`, souche) | `src/ai_gather/lumberjack.rs:360` (`if work_left && !trade.at_tree` → refus `NotAtTree`) | prod 0 ; test 3 : `lumberjack.rs:735`, `:763`, `:899` | **(2)** souche découverte par scan ; plus proche n°27 (`DEMANDES_API.md:164`), aucune dédiée. |
| `MinerFacts.at_standing` (`src/ai_gather/facts.rs:404`, doc `walkWithProxy(standingPosition)`) | `src/ai_gather/miner.rs:617` (`… && !trade.at_standing`) | prod 0 ; test 1 : `miner.rs:1053` | **(2)** position de station du nœud ; plus proche n°27, aucune dédiée. |
| `MinerFacts.at_building` (`src/ai_gather/facts.rs:406`, doc `building.getPosition()`) | **aucun** relevé : `rg -n '\.at_building' src/ai_gather/miner.rs` est vide (le mineur passe par `at_hut`, `miner.rs:377`, `:579`) | prod 0, test 0 pour ce champ précis (ne pas confondre avec les homonymes `CraftFacts`/`PupilFacts`/`SmelterFacts`) | **(1) mort** : source `building.position` présente dans `WorldFacts`, champ jamais lu ni écrit — candidat à suppression, pas à branchement. Même retrait dans `FAITS_VIVANTS.md:89`. |
| `GoalAnswers.at_building` (`src/ai_work_08/facts.rs:227`) | `src/ai_work_08/florist.rs:296` (`&& !answers.at_building`) | prod : `measured_answers` `src/ai_work_08/facts.rs:562` (calcul `:572`), appelé `src/ai/worker.rs:2043`, `:2523` + `transferred()` `:263` + setter `with_at_building` `:272-273` ; test : assertions `src/ai_work_08/tests.rs:1351`, `:1391` (lignes de l'ancienne mesure, non re-comptées ici) | **(4)** pas un trou : branché en production comme `at_target` (§1). L'ancienne ligne « branchement absent » est retirée. |
| `PlanterFacts.at_action` (`src/ai_work_09/facts.rs:199`, doc `walkToSafePos(module.getPositionToWalkTo(…))`) | `src/ai_work_09/planter.rs:262` (`… && !trade.at_action`) | prod 0 ; test 3 : `planter.rs:600`, `:723`, `src/ai_work_09/tests.rs:69` | **(2)** position d'action du module ; aucune dédiée. |
| `eat::Scene.at_eat_pos` (`src/entity_ai/eat.rs:96`, doc `walkToPos(citizen, eatPos, 2)`) | `src/entity_ai/eat.rs:254` (`if eat_pos.is_some() && scene.at_eat_pos`, positif) | prod 0 ; test 0 relevé | **(2)** siège du restaurant (position de module), hors `WorldFacts` ; plus proche n°27, aucune dédiée. |

## Ce qui n'a pas pu être mesuré

- Les comptes test des homonymes (`at_building`, `at_work_pos`) sont exacts par struct seulement
  là où le receveur est explicite (`facts.craft.…`, `facts.furnace.…`, littéral dans le module
  déclarant) ; un site test qui écrase un champ homonyme d'une autre struct par un littéral non
  typé dans un module tiers n'est pas revendiqué. Les comptes prod, qui font le verdict, sont
  exhaustifs par construction (0 dérivé = aucun site producteur trouvé par la commande citée).
- La fraîcheur d'`at_hospital`/`at_drain_building` est mesurée au tick service
  (`mod.rs:776-782`, sous `building.exists`) ; hors branche service, aucun autre
  rafraîchissement n'a été relevé.
- Le module `building_events_api` retiré : son ancien compte de 38 tests ne préjuge
  pas de quels tests la page `/port` affiche aujourd'hui ; mesuré : module absent,
  donc 0 test dans ce module sur cette base.
