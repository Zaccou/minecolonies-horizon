# Les booléens d'arrivée qui ferment une décision — verdict mesuré

Base mesurée : `c4d90725aaa50fe7ff358896ecd38d8d7792ea92` (`bureau/integration`, 12/12/2026).
Re-mesure, à recopier telle quelle avant de croire ce fichier :

```
rg -n 'if !.*\.at_[a-z_]*' src -g '*.rs' -g '!**/tests.rs' -g '!**/*_tests.rs'   # 64 portes relevées
rg -n 'pub at_[a-z_]*: bool' src -g '*.rs'          # 38 champs dans tout src, 31 dans */facts.rs
```

Méthode de comptage (le ticket ne la donne pas et ses comptes sont incohérents entre eux) :
un **écrivain** est une affectation `.at_x = …` ou un littéral `at_x: …` qui cible le champ
d'une struct nommée ; **prod** = hors `#[cfg(test)]` et hors `tests.rs`/`*_tests.rs`,
**test** = sous `#[cfg(test)]` ou dans ces fichiers. L'**initialiseur constant**
(`Default` manuelle, `new()`, `ready()`, `arrived()`) est compté dans les écrivains prod
mais nommé à part des **remplissages dérivés** ; un spread `..Default::default()` n'est pas
un site (la valeur est celle du `Default` cité). Les champs sont regroupés **par struct**,
pas par module de porte : plusieurs homonymes vivent dans des structs différentes et des
portes d'autres modules lisent `CraftFacts`/`SmelterFacts` (voir §1).

Écart avec la table du ticket, mesuré sur ce sha : le ticket annonce « 13 champs, 11 modules »
mais sa table liste 15 lignes ; la re-mesure donne **64 portes, 32 couples (module de porte,
nom), 31 champs booléens de struct** (§1), et plusieurs de ses comptes test ne
comptent que `tests.rs` sans le dire (ex. `at_construction_site`). Son exemple central est
faux sur ce sha (§2). En cas de désaccord, la re-mesure ci-dessous fait foi.

Verdicts (ticket §2) : **(1)** source dans `WorldFacts` → portable maintenant, fonction nommée ;
**(2)** cible = position de module/bâtiment/patient hors `WorldFacts` → `api-absente`, entrée
`DEMANDES_API.md` citée ou « aucune entrée dédiée » dit ; **(3)** initialiseur constant `true`
→ panne silencieuse (le métier se croit arrivé) ; **(4)** écrivain de production dérivé présent
→ pas un trou. Quand (3) et la source (1)/(2) coexistent, les deux sont écrits.

`WorldFacts` (`src/ai/facts.rs:1014-1024`) ne porte que `worker` (dont `at: Pos`), `inventory`,
`building` (`position`, `level`), `blocks` (`Blocks::at(pos)`, `src/ai/facts.rs:185` : lit le
bloc à une position **déjà connue**, ne la découvre pas) et `job`. Donc une arrivée à la
hutte — `worker.at` à portée de `building.position` — est calculable maintenant par le patron
`at_hut` là où le module le porte déjà, à copier/importer sinon (cas `CraftFacts.at_building`,
`SmelterFacts.at_building` au §1) ; toute cible dont la position n'est ni `building.position` ni
découvrable par `Blocks::at` est une position de module (`api-absente`).

## 1+2. Porte, écrivains, verdict — par champ de struct

| Champ (déclaration) | Porte(s) `if !…` | Écrivains prod | Écrivains test | Verdict / source |
| --- | --- | --- | --- | --- |
| `BuilderFacts.at_construction_site` (`src/ai/facts.rs:875`) | `src/ai/builder.rs:239`, `:308` | 0 dérivé ; initialiseur `false` `src/ai/facts.rs:941` (`Default` manuelle `:919`) | 5 : `builder.rs:708`, `:784`, `:800`, `:863`, `src/ai/tests.rs:65` | **(2)** `walkToConstructionSite(block)` : le bloc du chantier (blueprint/work order) n'est pas dans `WorldFacts`. Plus proche : `DEMANDES_API.md` n°27 `level_block_states` (`:164`, lecture de blocs) ; **aucune entrée dédiée « position du chantier »**. Ticket test=1 faux (méthode `tests.rs` seul). |
| `CraftFacts.at_building` (`src/ai_build/crafter.rs:192`) | `crafter.rs:482` ; `src/ai_work_01/brewing.rs:718`, `:800` (`base: &CraftFacts`) ; `src/ai_work_02/crusher.rs:122`, `:166`, `:281` (`scene.craft`) ; `src/ai_work_04/sifter.rs:189` (`facts.craft`, `SiftFacts.craft` `src/ai_work_04/facts.rs:134-139`) | 0 dérivé ; initialiseur `true` `src/ai_build/crafter.rs:286` (`Default` manuelle) | 7 : `crafter.rs:994`, `brewing.rs:1228`, `:1616`, `src/ai_work_01/state.rs:854`, `crusher.rs:423`, `:457`, `:638` | **(3)** panne silencieuse, et **(1)** latent : cible = hutte = `building.position`, calculable par le patron `at_hut` (`src/ai_work_12/mod.rs:749` et frères §2) **à créer/importer dans `ai_build`** — `ai_build` n'a aucun `at_hut` propre (mesuré : `rg -n 'at_hut' src/ai_build` vide) ; le défaut `true` court-circuite la mesure. |
| `CraftFacts.at_work_position` (`src/ai_build/crafter.rs:248`) | `src/ai_build/crafter.rs:701` | 0 dérivé ; initialiseur `true` `src/ai_build/crafter.rs:310` | 1 : `crafter.rs:1240` | **(3)** + **(2)** : position de travail du module, hors `WorldFacts` ; aucune entrée dédiée. |
| `DeliveryFacts.at_warehouse` (`src/ai_build/delivery.rs:169`) | `src/ai_build/delivery.rs:305`, `:537` | 0 dérivé ; initialiseur `true` `src/ai_build/delivery.rs:212` | 2 : `delivery.rs:730`, `:1047` | **(3)** + **(2)** : position de l'entrepôt hors `WorldFacts` ; plus proche n°31 `block_entity_slots` (`DEMANDES_API.md:168`, contenu d'un conteneur, pas sa position), aucune dédiée. |
| `DeliveryFacts.at_target` (`src/ai_build/delivery.rs:184`) | `src/ai_build/delivery.rs:377`, `:460`, `:503` | 0 dérivé ; initialiseur `true` `src/ai_build/delivery.rs:219` | 3 : `delivery.rs:857`, `:956`, `:1091` | **(3)** + **(2)** : cible de la livraison (position de tâche), hors `WorldFacts` ; aucune dédiée. |
| `FarmerFacts.at_cell` (`src/ai_gather/facts.rs:515`, doc `walkToSafePos(position.above())`) | `src/ai_gather/farmer.rs:471` | 0 écrivain de production, mesuré sur `c4d90725aaa50fe7ff358896ecd38d8d7792ea92` par `rg -n '\.at_cell\s*=\|at_cell\s*:' src/ai_gather -g '*.rs'` hors zone test ; `FarmerFacts` derive `Default` (`src/ai_gather/facts.rs:495`) → `false`, refus à chaque tick | 1 : `farmer.rs:1007` | **(2)** cellule du champ (`field` + `working_offset`, faits de module, pas `WorldFacts`) ; plus proche n°27 (`:164`), aucune dédiée. |
| `MinerFacts.at_ladder` (`src/ai_gather/facts.rs:386`, doc `walkToWorkPos(building.getLadderLocation())`) | `src/ai_gather/miner.rs:570` | 0 écrivain de production, mesuré sur `c4d90725aaa50fe7ff358896ecd38d8d7792ea92` par la même commande restreinte à `at_ladder` (0 site prod, 0 site test) ; derive `Default` (`src/ai_gather/facts.rs:374`) → `false` | 0 | **(2)** position de l'échelle = registre du bâtiment mineur, hors `WorldFacts` ; aucune dédiée. |
| `FishermanFacts.at_water` (`src/ai_gather/facts.rs:606`, doc `walkToSafePos(job.getWater().getB())`) | `src/ai_gather/fisherman.rs:190` | 0 dérivé ; derive `Default` (`src/ai_gather/facts.rs:585`) → `false` | 2 : `fisherman.rs:444`, `:618` | **(2)** position de l'étang, découverte par scan de blocs ; plus proche n°27 `level_block_states` (`:164`), aucune dédiée « position de l'eau ». |
| `StudyFacts.at_book_shelf` (`src/ai_study/facts.rs:127`) | `src/ai_study/mod.rs:411` | **dérivé vivant** : `StudyFacts::from_world` `src/ai_study/facts.rs:171-176` (`book_shelf = world.building.position`, `at_book_shelf: !unreported && world.worker.at.is_within_reach(book_shelf, 4)`), appelé à chaque tick par `src/ai/worker.rs:2109` (`ai.scene(scene.facts.clone())` → `src/ai_study/mod.rs:337`) ; initialiseur `false` `facts.rs:146` | 6 : `src/ai_study/tests.rs:104`, `:177`, `:206`, `:241`, `:280`, `:325` | **(4)** pas un trou : écrivain de production dérivé, branché chaque tick. **(1)** borne : l'étagère réelle, si elle diffère de la hutte, n'est pas portée — `from_world` confond volontairement les deux (doc `facts.rs:165-176`). |
| `AlchemistFacts.at_work_pos` (`src/ai_work_01/facts.rs:321`) | `src/ai_work_01/brewing.rs:197`, `:306`, `:338`, `:428`, `:499` ; `src/ai_work_01/harvest.rs:123`, `:176` | 0 dérivé ; initialiseur `true` `src/ai_work_01/facts.rs:359` | 1 : `brewing.rs:1603` | **(3)** + **(2)** : poste de l'alchimiste (position de module), hors `WorldFacts` ; aucune dédiée. |
| `BakerFacts.at_work_pos` (`src/ai_work_01/facts.rs:453`) | `src/ai_work_01/furnace.rs:182`, `:245`, `:313`, `:387` | 0 dérivé ; initialiseur `true` `src/ai_work_01/facts.rs:482` | 1 : `furnace.rs:1063` | **(3)** + **(2)** : four du boulanger, idem ci-dessus. |
| `SmelterFacts.at_building` (`src/ai_work_04/facts.rs:356`) — **ai_work_04, pas `CraftFacts`** | `src/ai_work_04/smelter.rs:230` ; `src/ai_work_11/cook.rs:451` (`facts.furnace`, `CookFacts.furnace: SmelterFacts` `src/ai_work_11/facts.rs:235`) | 0 dérivé ; initialiseur `true` dans **`new()`** `src/ai_work_04/facts.rs:452`, **pas** dans `Default` : la struct derive `Default` (`src/ai_work_04/facts.rs:353`) → `false`. Usages prod des deux : `CookFacts` en `new()` (`src/ai_work_11/facts.rs:279`) / `default()` (`:306`) | 4 : `smelter.rs:1028`, `cook.rs:1748`, `:1755`, `src/ai_work_11/tests.rs:131` | **(3) par `new()`** : panne silencieuse sur le chemin `new()`, refus sur le chemin `default()` — le ticket dit « Default = true », faux. **(1)** latent : cible hutte calculable par le patron `at_hut` **à créer/importer dans `ai_work_04`** (`ai_work_04` n'a aucun `at_hut` propre, mesuré `rg -n 'at_hut' src/ai_work_04` vide ; patron `src/ai_work_12/mod.rs:749`, §2 — la porte `cook.rs:451` d'`ai_work_11`, elle, peut utiliser l'`at_hut` propre d'`ai_work_11`, `src/ai_work_11/mod.rs:521`). La porte `sifter.rs:189` que le ticket lui attribue lit `CraftFacts` (ligne `CraftFacts.at_building` ci-dessus). |
| `SmelterFacts.at_walk_target` (`src/ai_work_04/facts.rs:433`) | `src/ai_work_04/smelter.rs:509`, `:534`, `:605` (le ticket omet `:605`) | 0 dérivé ; initialiseur `true` dans `new()` `src/ai_work_04/facts.rs:472` (derive `Default` → `false`) | 3 : `smelter.rs:1336`, `:1484`, `:1596` | **(3) par `new()`** + **(2)** : cible de marche vers le four (position de module) ; aucune dédiée. |
| `PupilFacts.at_building` (`src/ai_work_05/facts.rs:72`) | `src/ai_work_05/pupil.rs:375` | 0 dérivé ; initialiseur `true` `src/ai_work_05/facts.rs:137` (`Default` manuelle). Chemin prod : `src/ai/worker.rs:2120-2122` construit `PupilScene::new(PupilFacts::default())` à chaque tick | 3 : `pupil.rs:1014`, `src/ai_work_05/tests.rs:355`, `:383` | **(3)** panne silencieuse sur le chemin vivant ; **(1)** latent (hutte, même copie/import du patron `at_hut` — `ai_work_05` sans `at_hut` propre). |
| `PupilFacts.at_seat` (`src/ai_work_05/facts.rs:75`) | `src/ai_work_05/pupil.rs:403` | 0 dérivé ; initialiseur `true` `src/ai_work_05/facts.rs:138` (même `Default`) | 2 : `pupil.rs:998`, `src/ai_work_05/tests.rs:393` | **(3)** + **(2)** : siège (position de module, tapis portés par les faits mais siège choisi absent de `WorldFacts`) ; aucune dédiée. Ticket test=3 faux. |
| `ResearcherFacts.at_book_shelf` (`src/ai_work_06/facts.rs:95`) — **absent de la table du ticket** | `src/ai_work_06/researcher.rs:132` | 0 dérivé ; initialiseur `true` `src/ai_work_06/facts.rs:109` (`Default` manuelle, doc : repli hutte quand la liste d'étagères est vide) | 3 : `researcher.rs:316`, `:349`, `src/ai_work_06/tests.rs:181` | **(3)** + **(1)** partiel : le repli hutte est calculable (`at_hut` `src/ai_work_06/mod.rs:548`, déjà appelé `researcher.rs:108`), l'étagère réelle est une position de scan (**n°27**, `:164`). |
| `TeacherFacts.at_pupil` (`src/ai_work_06/facts.rs:212`) — **absent de la table du ticket** | `src/ai_work_06/teacher.rs:176` | 0 dérivé ; initialiseur `true` `src/ai_work_06/facts.rs:245` | 1 : `teacher.rs:495` | **(3)** + **(2)** : position de l'élève (entité) ; plus proche n°32 `entities_within_radius` (`DEMANDES_API.md:139`), pas d'entrée dédiée « position de l'élève ». |
| `GoalAnswers.at_target` (`src/ai_work_08/facts.rs:225`) | `src/ai_work_08/florist.rs:399`, `:471` | dérivé **non branché** : `measured_answers` `src/ai_work_08/facts.rs:562-568` (depuis `worker.at` vs cible de la scène) + constructeur-réponse `arrived()` `:249` ; 0 appelant de production de `measured_answers` (seuls `src/ai_work_08/tests.rs:1342` s.) — doc `facts.rs:562` : « l'arrivée, pas le branchement dans `worker.rs` » | 0 littéral/affectation relevé (les tests passent par `arrived()`/`measured_answers`) | **(1)** source dans `WorldFacts` via `measured_answers`, mais **branchement absent** : sur le chemin vivant le champ reste à son défaut (`false`) — ce n'est ni un (4) vivant ni un refus par défaut de struct, c'est un câblage manquant entre `worker.rs` et `measured_answers`. |
| `PlanterFacts.at_field` (`src/ai_work_09/facts.rs:196`, doc `walkToSafePos(field.getPosition())`) | `src/ai_work_09/planter.rs:203` | 0 dérivé ; derive `Default` → `false` | 3 : `planter.rs:599`, `:710`, `src/ai_work_09/tests.rs:68` | **(2)** position du champ (module), hors `WorldFacts` ; plus proche n°27 (`:164`), aucune dédiée. |
| `ServeCitizen.at_work_pos` (`src/ai_work_11/facts.rs:134`) | `src/ai_work_11/cook.rs:601` | 0 dérivé ; initialiseur `true` dans **`ready()`** `src/ai_work_11/facts.rs:161` (pas un `Default` : la struct ne derive pas `Default`) | 1 : `cook.rs:1461` | **(3) par `ready()`** + **(2)** : position du citoyen servi (entité) ; plus proche n°32 (`:139`), aucune dédiée. |
| `ServePlayer.at_work_pos` (`src/ai_work_11/facts.rs:185`) | `src/ai_work_11/cook.rs:674` | 0 dérivé ; initialiseur `true` dans `ready()` `src/ai_work_11/facts.rs:199` | 1 : `src/ai_work_11/tests.rs:363` | **(3) par `ready()`** + **(2)** : position du joueur ; plus proche n°32 (`:139`), aucune dédiée. |
| `EnchanterFacts.at_drain_building` (`src/ai_work_12/facts.rs:133`) | `src/ai_work_12/enchanter.rs:256` | 0 dérivé ; derive `Default` → `false` | 7 : `enchanter.rs:654`, `:664`, `:679`, `:695`, `:731`, `:766`, `src/ai_work_12/tests.rs:606` | **(2)**, conditionnel **(1)** : doc `facts.rs:126-133` — bâtiment drainé (`buildingWorker`), et « absent compte comme arrivé » (convention `at_drain_building: true` à poser par l'appelant). Si drain = `building.position` porté, `at_hut` (`src/ai_work_12/mod.rs:749`) le calcule ; sinon position d'un autre bâtiment hors `WorldFacts` ; aucune dédiée. |
| `HealerFacts.at_hospital` (`src/ai_work_12/facts.rs:368`) | `src/ai_work_12/healer.rs:125` | **dérivé prod non rafraîchi** : `ServiceAi::scene` `src/ai_work_12/mod.rs:666` (`facts.at_hospital = !unreported && at_hut(&world)`, `at_hut` `:749`) — le ticket annonce prod=0, faux. Appelé par `src/ai/worker.rs:1974` **à la création** de la scène ; la scène est ensuite conservée (faits du métier non recalculés, `worker.rs:1968-1976`), donc la valeur n'est pas rafraîchie chaque tick | 8 : `healer.rs:563`, `:596`, `:969`, `:1046`, `:1086`, `src/ai_work_12/tests.rs:120`, `:555`, `:588` (le site prod `mod.rs:666` est avant le `#[cfg(test)]` du fichier, pas un site test) | **(4) partiel** : écrivain prod présent mais **non rafraîchi** (figé à la création, `worker.rs:1974` ; scène conservée `worker.rs:1968-1976`) — pas un (4) plein ; **(1)** source `WorldFacts` (`worker.at` vs `building.position` via `at_hut`). |
| `HealerFacts.at_target` (`src/ai_work_12/facts.rs:389`) | `src/ai_work_12/healer.rs:261`, `:304`, `:385`, `:433`, `:463` (le ticket omet les trois dernières) | 0 dérivé ; derive `Default` → `false` | 9 : `healer.rs:567`, `:798`, `:932`, `:968`, `:1011`, `:1045`, `src/ai_work_12/tests.rs:122`, `:556`, `:587` | **(2)** cible de l'état courant = patient (entité) ; entrée dédiée le scan : n°32 `entities_within_radius` (`DEMANDES_API.md:139`, champs `patients` `src/ai_work_12/facts.rs:373`) — mais la position du patient n'est portée nulle part dans `WorldFacts`. |
| `UndertakerFacts.at_grave` (`src/ai_work_12/facts.rs:454`, doc `walkWithProxy(gravePos, 3)`) | `src/ai_work_12/undertaker.rs:196`, `:237`, `:267` (le ticket omet `:267`) | 0 dérivé ; derive `Default` → `false` | 3 : `undertaker.rs:411`, `:573`, `src/ai_work_12/tests.rs:635` | **(2)** `gravePos` = registre du cimetière (module), hors `WorldFacts` ; plus proche n°27 (`:164`), aucune dédiée « tombe ». |
| `UndertakerFacts.at_burial` (`src/ai_work_12/facts.rs:467`, doc `walkWithProxy(burialPos.getA(), 4)`) | `src/ai_work_12/undertaker.rs:314` | 0 dérivé ; derive `Default` → `false` | 3 : `undertaker.rs:412`, `:796`, `src/ai_work_12/tests.rs:636` | **(2)** `burialPos`, idem ci-dessus. |
| `ConcreteFacts.at_work_pos` (`src/ai_work_13/facts.rs:151`) — **absent de la table du ticket** | `src/ai_work_13/concrete_mixer.rs:224`, `:252` | 0 dérivé ; initialiseur `true` `src/ai_work_13/facts.rs:186` (`Default` manuelle). Chemin prod : `src/ai/worker.rs:2097` (`ai.scene()`) → `src/ai_work_13/mod.rs:159-161` (`Scene::new(ConcreteFacts::default())`) à chaque tick | 1 : `src/ai_work_13/tests.rs:125` | **(3)** + **(2)** : position de travail (module), hors `WorldFacts` ; aucune dédiée. |
| `sleep::Scene.at_bed` (`src/entity_ai/sleep.rs:85`, doc `walkToPosInBuilding(citizen, usedBed, home, 12)`) | `src/entity_ai/sleep.rs:162` | 0 dérivé ; derive `Default` (`src/entity_ai/sleep.rs:67`) → `false` | 3 : `sleep.rs:335`, `:346`, `:357` | **(2)** `usedBed`/lit de la hutte (position de module), hors `WorldFacts` ; plus proche n°27 (`:164`), aucune dédiée « lit ». Homonyme hors des 64 portes : `sick::Scene.at_bed` (`src/entity_ai/sick.rs:79`, lu positivement `sick.rs:230`, test `sick.rs:613`, `:635`). |
| `QuarrierFacts.at_quarry` (`src/quarrier/facts.rs:126`, doc `walkToBuilding(quarry)`) | `src/quarrier/mod.rs:458` | 0 dérivé ; derive `Default` → `false`. Chemin prod : `src/ai/worker.rs:2135` (`ai.scene()`) → `src/quarrier/mod.rs:366` (`Scene::default()`) | 2 : `src/quarrier/tests.rs:32`, `:164` | **(2)** position de la carrière : le champ `quarry` existe dans les faits (`src/quarrier/facts.rs:124`) mais n'est rempli par aucun écrivain de production (scène par défaut) ; plus proche n°27 (`:164`), aucune dédiée. |
| `QuarrierFacts.at_work_site` (`src/quarrier/facts.rs:154`, doc `walkToConstructionSite(blockToMine)`) | `src/quarrier/mod.rs:662` | 0 dérivé ; derive `Default` → `false` (même chemin prod que ci-dessus) | 5 : `src/quarrier/tests.rs:534`, `:550`, `:590`, `:603`, `:618` | **(2)** bloc à miner (blueprint), hors `WorldFacts` ; plus proche n°27 (`:164`), aucune dédiée. |
| `SmelterFacts.at_furnace` (**champ** `pub at_furnace: bool`, `src/ai_work_03/facts.rs:231`), lu via la méthode `Scene::at_chosen_furnace` (`src/ai_work_03/facts.rs:572-576`) — hors croisement direct du ticket : les portes lisent la méthode, pas le champ | `src/ai_work_03/smelter.rs:323`, `:390`, `:484`, `:557` (`if !….at_chosen_furnace()`) | 0 écrivain de production, mesuré sur `c4d90725aaa50fe7ff358896ecd38d8d7792ea92` par `rg -n '\.at_furnace\s*=' src/ai_work_03 -g '*.rs'` (0 site prod) ; derive `Default` (`src/ai_work_03/facts.rs:169`) → `false`, et `at_chosen_furnace` rend `false` sans four en mémoire | 11 : `src/ai_work_03/tests.rs:370`, `:485`, `:607`, `:629`, `:654`, `:669`, `:684`, `:703`, `:776`, `:879`, `:977` | **(2)** `furnacePos` = mémoire du module (`Memory::furnace_pos`), hors `WorldFacts` ; aucune dédiée. Module `ai_work_03` tenu par T-0262 : mesuré ici, aucun fix proposé. |

Bilan par famille (31 booléens) : **15 initialiseurs constants `true`** (panne
silencieuse), **13 refus** (`Default`/`false`, 0 écrivain prod dérivé, dont `at_drain_building`
à convention et `SmelterFacts.at_furnace` lu via `at_chosen_furnace`), **2 écrivains dérivés vivants** (`StudyFacts.at_book_shelf`,
`HealerFacts.at_hospital`, non rafraîchi après création — cf. §1), **1 dérivé non branché**
(`GoalAnswers.at_target`). Aucun des 15 initialiseurs `true` n'a un remplissage dérivé de production.

## 2 (suite). L'exemple `at_hut` du ticket est faux sur ce sha

Le ticket écrit en tête (§2) : `src/ai_work_12/mod.rs:749` porte `at_hut` et « aucun métier du
module ne l'appelle ». Mesuré sur `c4d90725aaa50fe7ff358896ecd38d8d7792ea92` par
`rg -n 'at_hut\(' src/ai_work_12 -g '*.rs'` : `enchanter.rs:108` (`if !at_hut(facts)`),
`undertaker.rs:157` (idem) et `mod.rs:666` (remplissage d'`at_hospital`, ci-dessus) l'appellent.
Seul `healer.rs` ne l'appelle pas directement — il lit le champ `at_hospital` rempli par
`scene()`. Les modules frères appellent bien la leur (liste du ticket incomplète mais direction
juste) : `ai_work_06/mod.rs:548` → `researcher.rs:108`, `teacher.rs:98` ;
`ai_gather/mod.rs:486` → `lumberjack.rs:213`, `:252`, `farmer.rs:305`, `fisherman.rs:158`,
`miner.rs:377`, `:579` ; `ai_work_09/mod.rs:481` → `herder.rs:388`, `cowboy.rs:135`, `:176`,
`planter.rs:329`, `:354` ; `ai_study/mod.rs:497` → `mod.rs:391` ;
`ai_work_07/mod.rs:566` → `nether.rs:337`, `:516`, `beekeeper.rs:374`.

## 3. Re-mesure des trois raccordements d'ORPHELINS, et les audits périmés

Numérotation : `ORPHELINS.md:336-365` classe 1=`building_events_api`, 2=`recipe_utils`,
3=`settings_factories` ; le ticket les appelle #1/#2/#3 dans un autre ordre. On suit les noms.

### Les deux raccordements écartés (aucun consommateur vivant)

- **`recipe_utils` — écarté.** Le point d'accroche proposé est `RecipeStorage::generic()`
  (`src/crafting_api/recipes.rs:196`). `rg -n '\.generic\(\)' src -g '*.rs'` rend 4 sites
  (`recipes.rs:1018`, `:1035`, `:1045`, `:1057`) et `#[cfg(test)]` commence à `recipes.rs:736` :
  **0 appelant de production**. Brancher `recipe_utils::create` (`src/recipe_utils/generic.rs:130`)
  là-dedans livrerait un modèle derrière une porte que personne ne franchit.
- **`settings_factories` — écarté, mort deux fois.** `install_in_scope`
  (`src/rs_factory/init.rs:250`) n'a que des appelants de test : `init.rs:563`, `:601`, `:625`,
  `:627`, `:638`, `:729` (après `#[cfg(test)]` `:463`) et `src/rs_factory/mod.rs:370` (après
  `#[cfg(test)]` `:268`). Et `Controller::new` n'est construit nulle part en production :
  `rg -n 'Controller::new' src -g '*.rs'` hors `src/rs_factory/` ne rend que
  `DecorationController` (`src/tile_entities/decoration.rs:240`, `:259`, `:294`), un autre type ;
  dans le module, tous ses sites sont sous les `#[cfg(test)]` internes
  (`src/rs_factory/controller.rs:385`, `factory.rs:982`, `init.rs:463`, `mod.rs:268`).
  L'adaptateur serait derrière un appelant de test **et** un constructeur jamais appelé en prod.

### Le troisième : retrait de `building_events_api` — décision Simon, pas un ticket d'agent

Le doublon est réel : le module avoue être une table (`src/building_events_api/mod.rs:40`,
« It is a **table**, not a machine ») et `manager_04::building_events::complete`
(`src/manager_04/building_events/complete.rs:252`) écrit déjà, `events::bus` livre.
`ORPHELINS.md:341-348` propose le retrait (~15 lignes). Mais le module compte **38 tests**
(`rg -c '#\[test\]'` sur `src/building_events_api`) : le retrait ferait baisser le compte de la
page `/port` de 38, et le SPEC veut que le compte monte. C'est une décision à porter à Simon.

### `FAITS_VIVANTS.md` (base `b76bd3d0`) : 7 lignes `compound` périmées (8 champs), pas 12

Le ticket annonce « douze lignes `compound` » fausses. Re-mesure : **7 lignes sur 10** sont
périmées — `building_level` (`FAITS_VIVANTS.md:71`), `hired` (`:72`), `deliveryman` (`:75`),
`paused` (`:76`), `should_restart` (`:77`), `building.exists` (`:78`), `actions_done` (`:80`) —
écrites en production par `Saved::hut_facts` (`src/wire_tick/citizen.rs:888-894` :
`hired`/`building.exists`/`deliveryman`/`actions_done`/`paused`/`should_restart`) et
`building.level`/`building.max_equipment_level` (`citizen.rs:919-920`, deux champs pour la seule ligne `building_level`, depuis `Saved.hut_level`,
sans passer par le plafond pour `level`). Restent vrais : `job_matches_building`
(`FAITS_VIVANTS.md:73`, défaut documenté voulu `citizen.rs:867-868`), `job_is_this_ai` (`:74`,
vrai par construction `citizen.rs:865`) et `working_at` (`:79`, jamais rempli depuis `Saved` —
seul `src/ai/worker.rs:2837` le pose à `None`). S'y ajoutent deux périmés du rappel :
« Quatre faits seulement » (`FAITS_VIVANTS.md:43`) — `hut_facts` est appelé en production
(`citizen.rs:946`, `ai.scene(self.hut_facts(facts))`) et aucun des 8 champs ci-dessus (7 lignes) n'est plus
« resté au défaut » ; et la ligne `at_hospital` (`FAITS_VIVANTS.md:66`, « `ServiceAi::scene` ne
le pose jamais `mod.rs:626` ») — faux : `mod.rs:666`, fonction à `:661`.

### `tick_colony` tourne — `SCENARIO_ETAT.md` §4 point 4 est périmé

`SCENARIO_ETAT.md:59` (« `tick_colony` n'a aucun hook … ne tourne pas en jeu ») est faux sur ce
sha, à une nuance près. Chaîne mesurée : `tick_colony(&mut colony, 1)` à
`src/wire_tick/mod.rs:490`, dans `tick_town_hall_with` (`:473`) ← `advance_town_hall_with`
(`src/tile_entities/slow.rs:208`, appel `:216`) ← `tick_slow_with` (`slow.rs:448`, appel `:461`)
← `tick_slow` (`slow.rs:525`) ← le slot de boucle (`slow.rs:42`, doc du module ; la chaîne
complète est documentée `src/wire_tick/mod.rs:19-21`). Nuance à écrire : il n'y a toujours pas de
hook moteur dédié à la colonie, mais `tick_colony` tourne en jeu via le slot de la mairie —
ce n'est pas un câblage restant à faire.

### Les quatre primitives sont déjà demandées dans `DEMANDES_API.md`

`entity_inventory` n°30 (`src/_audit/DEMANDES_API.md:167`), `block_entity_slots` n°31 (`:168`),
`entity_saturation` n°33 (`:169`) — et `entities_within_radius` n°32 est à **`:139`**, pas dans
`:167-169` (le ticket est imprécis sur ce point). `FAITS_VIVANTS.md` les dit « à demander » :
elles le sont. Aucune de ces quatre entrées ne porte une position de poste/siège/tombe/lit —
c'est pourquoi les verdicts (2) du §1 citent n°27 quand n°32 ne suffit pas — le n°24 `colony_tick` (`DEMANDES_API.md:161`, cadence de tick sans aucune position) n'est jamais cité comme « plus proche » d'une position.

## Annexe. Champs sans porte directe `if !….<champ>` (hors des 64, décompte corrigé)

6 champs nouveaux ici (+ `sick::at_bed` déjà cité §1:72 = 7 champs sans porte directe sur le
nom du champ) : leur lecteur est `if cond && !….at_…`, positif, ou absent. Ils ferment quand
même une décision quand un lecteur existe (tous sauf `MinerFacts.at_building`, sans lecteur) ;
on les mesure pour ne pas les rouvrir par ignorance du motif.

`SmelterFacts.at_furnace` n'est pas recompté ici : déjà au §1 (dernière ligne), lu via
`Scene::at_chosen_furnace` (`src/ai_work_03/facts.rs:572`), dont les portes
`if !scene.at_chosen_furnace()` entrent dans les 64 relevées au motif `at_` — ni nouveau, ni
hors des 64. Conclusion inchangée.

| Champ | Lecteur | Écrivains prod / test | Verdict |
| --- | --- | --- | --- |
| `LumberjackFacts.at_tree` (`src/ai_gather/facts.rs:310`, doc `walkToTree`, souche) | `src/ai_gather/lumberjack.rs:360` (`if work_left && !trade.at_tree` → refus `NotAtTree`) | prod 0 ; test 3 : `lumberjack.rs:735`, `:763`, `:899` | **(2)** souche découverte par scan ; plus proche n°27 (`DEMANDES_API.md:164`), aucune dédiée. |
| `MinerFacts.at_standing` (`src/ai_gather/facts.rs:404`, doc `walkWithProxy(standingPosition)`) | `src/ai_gather/miner.rs:617` (`… && !trade.at_standing`) | prod 0 ; test 1 : `miner.rs:1053` | **(2)** position de station du nœud ; plus proche n°27, aucune dédiée. |
| `MinerFacts.at_building` (`src/ai_gather/facts.rs:406`, doc `building.getPosition()`) | **aucun** relevé : `rg -n '\.at_building' src/ai_gather/miner.rs` est vide (le mineur passe par `at_hut`, `miner.rs:377`, `:579`) | prod 0, test 0 pour ce champ précis (ne pas confondre avec les homonymes `CraftFacts`/`PupilFacts`/`SmelterFacts`) | **(1) mort** : source `building.position` présente dans `WorldFacts`, champ jamais lu ni écrit — candidat à suppression, pas à branchement. |
| `GoalAnswers.at_building` (`src/ai_work_08/facts.rs:227`) | `src/ai_work_08/florist.rs:296` (`&& !answers.at_building`) | prod : `measured_answers` `src/ai_work_08/facts.rs:572` (depuis `WorldFacts`) + `transferred()` `:265` + setter `with_at_building` `:273`, mais 0 appelant prod de `measured_answers` ; test : assertions `src/ai_work_08/tests.rs:1351`, `:1391` | **(1)** source présente, branchement absent — même famille que `GoalAnswers.at_target` (§1). |
| `PlanterFacts.at_action` (`src/ai_work_09/facts.rs:199`, doc `walkToSafePos(module.getPositionToWalkTo(…))`) | `src/ai_work_09/planter.rs:262` (`… && !trade.at_action`) | prod 0 ; test 3 : `planter.rs:600`, `:723`, `src/ai_work_09/tests.rs:69` | **(2)** position d'action du module ; aucune dédiée. |
| `eat::Scene.at_eat_pos` (`src/entity_ai/eat.rs:96`, doc `walkToPos(citizen, eatPos, 2)`) | `src/entity_ai/eat.rs:254` (`if eat_pos.is_some() && scene.at_eat_pos`, positif) | prod 0 (derive `Default` `eat.rs:82`) ; test 0 relevé | **(2)** siège du restaurant (position de module), hors `WorldFacts` ; plus proche n°27, aucune dédiée. |

## Ce qui n'a pas pu être mesuré

- Les comptes test des homonymes (`at_building`, `at_work_pos`) sont exacts par struct seulement
  là où le receveur est explicite (`facts.craft.…`, `facts.furnace.…`, littéral dans le module
  déclarant) ; un site test qui écrase un champ homonyme d'une autre struct par un littéral non
  typé dans un module tiers n'est pas revendiqué. Les comptes prod, qui font le verdict, sont
  exhaustifs par construction (0 dérivé = aucun site producteur trouvé par la commande citée).
- La fraîcheur réelle d'`at_hospital` en partie (scène créée une fois) dépend des chemins qui
  recréent la scène `ServiceAi` ; mesuré : création `worker.rs:1974`, conservation `worker.rs:1968-1976`.
- Le nombre de 38 tests de `building_events_api` compte les `#[test]` du module ; il ne préjuge
  pas de quels tests la page `/port` affiche.
