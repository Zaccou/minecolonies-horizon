# CABLAGE3 — les fonctions publiques sans appelant hors de leur fichier, et le verdict des 80 plus grosses

Mesure du **11/12/2026**, arbre de cette branche à la base
`c99ad36461863e64e40393176b2a378dc2606ac3` (`git rev-parse HEAD` avant ce fichier).
Genre audit : lecture seule hors ce fichier, aucune compilation.
**OBSERVE** = sortie de commande ou ligne citée. **DEDUIT** = jugement dit comme tel.

## 1. Le compte, rejouable à l'identique

La mesure d'ouverture du ticket portait sur l'arbre fusionné
`a411cc73e85fb70db6e9b220ac0ae8a353b6cce6` (1 465 fonctions, 137 modules).
Le script ci-dessous, rejoué sur cet arbre, rend exactement ces nombres ;
rejoué ici (`c99ad3646186`), il rend **1 468** — l'écart est mesuré et expliqué
plus bas, pas recopié. À lancer depuis la racine du dépôt :

```python
import re, collections, pathlib
ROOT = pathlib.Path('.'); SRC = ROOT / 'src'
decl_files = [p for p in sorted(SRC.rglob('*.rs'))
              if p.name != 'tests.rs' and '/tests/' not in str(p)]
all_files = sorted(SRC.rglob('*.rs'))
texts = {p: p.read_text(errors='ignore') for p in all_files}
pub_re = re.compile(r'^(\s*)pub\s+(?:async\s+)?(?:const\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)')
decls = []
for p in decl_files:
    parts = p.relative_to(SRC).parts
    module = parts[0] if len(parts) > 1 else p.stem
    for i, line in enumerate(texts[p].splitlines(), 1):
        m = pub_re.match(line)
        if m:
            decls.append((m.group(2), str(p), i, module))
word_files = collections.defaultdict(set)
for p, t in texts.items():
    for w in set(re.findall(r'\b[A-Za-z_][A-Za-z0-9_]*\b', t)):
        word_files[w].add(p)
dead = [d for d in decls if not (word_files.get(d[0], set()) - {pathlib.Path(d[1])})]
print(f"all_rs={len(all_files)} decl_files={len(decl_files)} pub_fn={len(decls)} "
      f"dead={len(dead)} modules={len(set(d[3] for d in dead))}")
print(collections.Counter(d[3] for d in dead).most_common(15))
```

Sorties observées :

- sur `a411cc73…` : `all_rs=1042 decl_files=1001 pub_fn=10581 dead=1465 modules=137`,
  modules les plus chargés : `entity_ai` 71, `client_gui` 54, `util` 52,
  `ai_gather` 48, `util_api` 47, `tile_entities` 41, `colony_buildings` 35,
  `ui_window_12` 31, `ai_work_07` 31, `entity_mobs` 30, `ai` 27 — la liste du ticket,
  mot pour mot ;
- sur `c99ad3646186` (cette branche) : `all_rs=1044 decl_files=1003 pub_fn=10600
  dead=1468 modules=137`, mêmes 15 premiers modules dans le même ordre
  (la suite : `items` 26, `network_messages` 24, `research_api` 24, `ui_window_11` 24).

Définitions du script (celles de la mesure d'ouverture, retrouvées par re-jeu) :

- corpus d'occurrences : tous les `.rs` de `src/` (tests compris) ;
  déclarations comptées seulement dans les fichiers hors `tests.rs` et hors `/tests/` ;
- déclaration : ligne `^\s*pub\s+(?:async\s+)?(?:const\s+)?fn\s+<nom>` ;
- « sans appelant hors de leur fichier » : le mot entier du nom n'apparaît dans
  **aucun autre** `.rs` (comptage par nom, homonymes confondus — c'est le côté
  grossier de la mesure, assumé dès le ticket) ;
- module : premier composant du chemin sous `src/` (nom du fichier s'il est
  directement sous `src/`).

**Écart 1465 → 1468 entre les deux sha (OBSERVE).** Entre `a411cc73…` et
`c99ad3646186`, `git diff --stat` sur `src/` ne touche que 4 fichiers :
`src/building/behaviour/stats.rs` (+451), `src/citizen_handlers/speech.rs` (+469)
et les deux `mod.rs` (+2, +6). Rejouer le script sur les deux arbres donne,
en différence ensembliste des 1 465 : **exactement trois fonctions ajoutées,
aucune retirée** — `track_stat` (`src/building/behaviour/stats.rs:187`),
`track_stat_by_name` (`:206`) et `track_stat_by_stack` (`:230`), de 12 à 14 lignes
chacune (mesure §2) : elles n'entrent pas dans le top 80 (seuil : 24 lignes, §2),
donc l'échantillon du §2 est le même sur les deux sha. Les 6 `pub fn` de
`speech.rs` ont toutes des occurrences hors de leur fichier et n'entrent pas
dans le compte.

Ce compte reste grossier par construction : un nom employé ailleurs peut être
un homonyme (un autre `new`, `run`, `tick`…), et une fonction vivante dans son
fichier par une table ou un appel interne y figure quand même. C'est ce que le
§2 tranche, fonction par fonction, sur les 80 plus grosses.

## 2. Les 80 plus grosses : taille mesurée, verdict et preuve par ligne

### 2.1 Comment la taille et le verdict sont mesurés

**Taille.** Pour chaque `pub fn` des 1 468, le corps est délimité par accolades
sur le texte où commentaires, chaînes, chaînes brutes et littéraux de caractères
sont masqués (remplacés par des espaces) : ouverture = premier `{` à profondeur
nulle de parenthèses et de crochets après la signature ; un `;` à cette même
profondeur avant l'accolade vaudrait déclaration sans corps (les `;` des types
tableau `[T; N]` de la signature ne comptent pas — les ignorer change le top 80,
cf. §4 limite 3). `taille = ligne de l'accolade fermante − ligne de déclaration
+ 1` (signature incluse). Aucune des 1 468 n'est sans corps (0 ; vérifié :
aucune signature du pool ne se termine par un `;` à profondeur nulle avant son
accolade). Tri : taille décroissante, puis **fichier croissant, puis ligne
croissante** (arbitraire, dit comme tel — il décide seul du rang 80, cf. §2.3).
Seuil du top 80 : **24 lignes** ; la plus grosse fait 103 lignes
(`next_block_in_shaft`, `src/ai_gather/miner.rs:203-305`). Chaque `fichier:ligne-debut-fin`
du tableau se vérifie à l'œil : la ligne de fin est l'accolade fermante de la
fonction.

**Verdict.** Pour chaque fonction du top 80, les occurrences du nom dans son
**propre fichier** sont cherchées dans le code masqué (donc hors commentaires
et doc `///` — une mention [`nom`] en prose ne compte pas comme un appel, et
les `.md` ne comptent jamais). Hors fichier, il y en a zéro par construction
du pool (§1, corpus tous `.rs`). Une occurrence est **production** si elle est
hors de tout `#[cfg(test)] mod …` du fichier, **test** sinon. Priorité appliquée,
dans cet ordre :

- `table` : au moins une occurrence de production dans son fichier (preuve : mécanisme + ligne) ;
- `test` : aucune occurrence de production, au moins une occurrence en test (preuve : 1re ligne d'appel en test) ;
- `entree` : aucune occurrence de code, mais preuve d'un contrat d'appelant écrit dans le `.rs` ou le `MANQUANT.md` du module (doc nommant le site appelant et ce qu'il doit faire) ;
- `morte` : aucune occurrence de code ni preuve d'entrée — dans ce cas, et quand il n'y a pas même de mention en commentaire, le `grep` du mot entier dans `src/**/*.rs` ne rend que la déclaration (1 ligne) ;

**Élargissement dit tel quel.** Le ticket définit `table` par « une table ou un
`const` du même fichier ». La mesure trouve un cas que cette définition ne
nomme pas : l'**appel interne de production** dans le même fichier (28 des 51
`table`). Ces lignes sont rangées `table` parce que la fonction est appelée en
production dans son fichier — ni morte, ni entrée sans appelant, ni test — et
la preuve distingue toujours le mécanisme exact :

- *directe* (23) : macro `*_action!` qui génère l'enveloppe enregistrée dans la
  machine du même fichier — `service_action!` déf. `src/ai_work_12/mod.rs:722`,
  `gather_action!` déf. `src/ai_gather/mod.rs:579`, `work_action!` déf.
  `src/ai_work_09/mod.rs:463` et `src/ai_work_07/mod.rs:597`, `cook_action!` déf.
  `src/ai_work_11/cook.rs:708` —, ou `Action::Run(…)` (l'exemple du ticket),
  ou une branche d'un `match` de dispatch ;
- *interne* (28) : appel de production du même fichier — par une autre
  fonction de production (22), ou par une enveloppe elle-même enregistrée par
  une de ces macros (6, preuve cite l'enveloppe et sa macro).

**Corrections manuelles (2), relues ligne à ligne.** `tiles`
(`src/ui_window_11/map.rs:266`, rang 84, §2.3) : ses trois occurrences de
production (`:273,286,288`) sont la variable locale `tiles` de son propre
corps, pas des appels — reclassée `test` (son rang 84 et l'agrégat `ui_window_11`
du §3 en tiennent compte). `from_blueprint_with` (`src/blueprint/structure_nbt.rs:303`) :
une deuxième déclaration homonyme (`Conversion::from_blueprint_with`, `:255`)
vit dans le même fichier ; la preuve du #5 cite les appels qualifiés
`Structure::from_blueprint_with` (`:260`, `:299`).

### 2.2 Le tableau

| # | lignes | module | fonction | verdict | preuve (mécanisme, `fichier:ligne`) |
| ---: | ---: | --- | --- | --- | --- |
| 1 | 103 | ai_gather | `next_block_in_shaft` — `src/ai_gather/miner.rs:203-305` | table | appelée par `do_shaft_mining` `src/ai_gather/miner.rs:440` ; enveloppe `gather_action!(shaft_mining_action, …)` `miner.rs:654`, déposée `miner.rs:707` |
| 2 | 91 | ai_work_03 | `register_crafting` — `src/ai_work_03/mod.rs:321-411` | table | appelée par `register_targets` `src/ai_work_03/mod.rs:310` |
| 3 | 91 | entity_pathfinding | `modify_cost` — `src/entity_pathfinding/job.rs:1007-1097` | test | aucun appel de production ; 1er appel en test `src/entity_pathfinding/job.rs:1490` |
| 4 | 84 | ai_work_12 | `gather_and_drain` — `src/ai_work_12/enchanter.rs:247-330` | table | macro `service_action!` `src/ai_work_12/enchanter.rs:363` → enveloppe `gather_and_drain_action` (macro déf. `src/ai_work_12/mod.rs:722`) |
| 5 | 82 | blueprint | `from_blueprint_with` — `src/blueprint/structure_nbt.rs:303-384` | table | `Structure::from_blueprint_with` appelée par `Structure::from_blueprint` `src/blueprint/structure_nbt.rs:299` et par l'homonyme `Conversion::from_blueprint_with` `:260` |
| 6 | 74 | ai_gather | `work_at_field` — `src/ai_gather/farmer.rs:457-530` | table | appelée par `hoe_step`/`plant_step`/`harvest_step` `src/ai_gather/farmer.rs:598,603,608` ; enveloppes `gather_action!` `:613-615`, déposées `:636,645,654` |
| 7 | 70 | ai_work_11 | `serve_food_to_citizen` — `src/ai_work_11/cook.rs:576-645` | table | appelée par `serve_food_to_citizen_with_state` `src/ai_work_11/cook.rs:753` ; `cook_action!` `:736`, enveloppe déposée `:989` |
| 8 | 69 | ai_gather | `advance_ladder` — `src/ai_gather/miner.rs:461-529` | table | appelée par `do_shaft_mining` `src/ai_gather/miner.rs:449` ; macro `:654` (cf. #1) |
| 9 | 69 | entity_mobs | `equipment_for` — `src/entity_mobs/equipment.rs:200-268` | table | appelée par `equipment_with_roll` `src/entity_mobs/equipment.rs:292` |
| 10 | 68 | ai_work_09 | `work_field` — `src/ai_work_09/planter.rs:246-313` | table | macro `work_action!` `src/ai_work_09/planter.rs:485` → `work_field_action` (macro déf. `src/ai_work_09/mod.rs:463`) |
| 11 | 68 | entity_pathfinding | `end_score` — `src/entity_pathfinding/job.rs:923-990` | test | aucun appel de production ; 1er appel en test `src/entity_pathfinding/job.rs:1348` |
| 12 | 57 | manager_06 | `choose_parents` — `src/manager_06/reproduction.rs:339-395` | table | appelée par `decide` `src/manager_06/reproduction.rs:606` |
| 13 | 55 | ai_work_11 | `serve_food_to_player` — `src/ai_work_11/cook.rs:648-702` | table | appelée par `serve_food_to_player_with_state` `src/ai_work_11/cook.rs:762` ; `cook_action!` `:741`, enveloppe déposée `:998` |
| 14 | 52 | entity | `from_module` — `src/entity/worker.rs:233-284` | test | aucun appel de production ; 1er appel en test `src/entity/worker.rs:380` |
| 15 | 51 | structures | `resolve_named` — `src/structures/index.rs:276-326` | table | appelée par `resolve` `src/structures/index.rs:270` (`self.resolve_named`) |
| 16 | 50 | colony_requests | `construct` — `src/colony_requests/factories/mod.rs:699-748` | test | aucun appel de production ; 1er appel en test `src/colony_requests/factories/mod.rs:1352` |
| 17 | 48 | crafting | `expand_one` — `src/crafting/crafter.rs:522-569` | table | appelée par `expand` `src/crafting/crafter.rs:588` (`self.expand_one`) |
| 18 | 48 | entity_ai | `find_bed_and_try_to_sleep` — `src/entity_ai/sleep.rs:131-178` | table | appelée par `sleep` `src/entity_ai/sleep.rs:191` et `step` `:213` |
| 19 | 47 | buildings_core | `next_target` — `src/buildings_core/guards.rs:350-396` | test | aucun appel de production ; 1er appel en test `src/buildings_core/guards.rs:494` |
| 20 | 46 | advancements_api | `to_event` — `src/advancements_api/criterion.rs:155-200` | test | aucun appel de production ; 1er appel en test `src/advancements_api/criterion.rs:680` |
| 21 | 46 | ai_work_11 | `important_jobs` — `src/ai_work_11/cook.rs:343-388` | table | appelée par `start_working` `src/ai_work_11/cook.rs:464` |
| 22 | 44 | ai_gather | `sapling_step` — `src/ai_gather/lumberjack.rs:165-208` | table | appelée par `chop_tree` `src/ai_gather/lumberjack.rs:371` |
| 23 | 43 | crafting_api | `compact` — `src/crafting_api/recipes.rs:681-723` | test | aucun appel de production ; seul appel en test `src/crafting_api/recipes.rs:1096` |
| 24 | 41 | ai_work_12 | `request_cure` — `src/ai_work_12/healer.rs:250-290` | table | macro `service_action!` `src/ai_work_12/healer.rs:470` → `request_cure_action`, déposée `:529` |
| 25 | 41 | client_model | `shade` — `src/client_model/textures.rs:383-423` | test | aucun appel de production ; 1er appel en test `src/client_model/textures.rs:596` |
| 26 | 40 | ai_work_09 | `milk_cows` — `src/ai_work_09/cowboy.rs:125-164` | table | macro `work_action!` `src/ai_work_09/cowboy.rs:204` → `milk_cows_action` |
| 27 | 39 | entity_ai | `move_step` — `src/entity_ai/combat.rs:358-396` | table | `Action::Run(|scene| move_step(scene))` `src/entity_ai/combat.rs:477`, dans `machine` |
| 28 | 38 | ai_work_12 | `bury_citizen` — `src/ai_work_12/undertaker.rs:296-333` | table | macro `service_action!` `src/ai_work_12/undertaker.rs:340` → `bury_citizen_action` |
| 29 | 37 | ai_work_12 | `try_resurrect` — `src/ai_work_12/undertaker.rs:257-293` | table | macro `service_action!` `src/ai_work_12/undertaker.rs:339` → `try_resurrect_action` |
| 30 | 36 | ai_gather | `execute_node_mining` — `src/ai_gather/miner.rs:586-621` | table | macro `gather_action!` `src/ai_gather/miner.rs:658` → `node_action` (macro déf. `src/ai_gather/mod.rs:579`) |
| 31 | 35 | ai_work_09 | `milk_mooshrooms` — `src/ai_work_09/cowboy.rs:167-201` | table | macro `work_action!` `src/ai_work_09/cowboy.rs:205` → `milk_mooshrooms_action` |
| 32 | 35 | ai_work_12 | `empty_grave` — `src/ai_work_12/undertaker.rs:187-221` | table | macro `service_action!` `src/ai_work_12/undertaker.rs:337` → `empty_grave_action` |
| 33 | 35 | manager_05 | `find_site` — `src/manager_05/graves.rs:241-275` | test | aucun appel de production ; 1er appel en test `src/manager_05/graves.rs:723` |
| 34 | 34 | ai_gather | `repair_ladder` — `src/ai_gather/miner.rs:532-565` | table | macro `gather_action!` `src/ai_gather/miner.rs:655` → `repair_action` |
| 35 | 34 | ai_work_07 | `harvest_honey` — `src/ai_work_07/beekeeper.rs:482-515` | table | macro `work_action!` `src/ai_work_07/beekeeper.rs:538` → `harvest_action` (macro déf. `src/ai_work_07/mod.rs:597`) |
| 36 | 34 | ai_work_07 | `leave_for_nether` — `src/ai_work_07/nether.rs:365-398` | table | macro `work_action!` `src/ai_work_07/nether.rs:745` → `leave_action` |
| 37 | 34 | manager_03 | `job_named` — `src/manager_03/jobdata.rs:149-182` | table | appelée par `job_of` `src/manager_03/jobdata.rs:189` et `load_view` `:228` |
| 38 | 34 | ui_window_03 | `format_amount` — `src/ui_window_03/inventory.rs:248-281` | table | appelée par `quantity_text` `src/ui_window_03/inventory.rs:239` (+ auto-appel récursif `:259`) |
| 39 | 33 | generation | `checked_keys` — `src/generation/nbt.rs:167-199` | table | appelée par `row` `src/generation/nbt.rs:212` et `matching` `:235` |
| 40 | 33 | research | `cost_from_nbt` — `src/research/datapack.rs:164-196` | test | aucun appel de production ; 1er appel en test `src/research/datapack.rs:498` |
| 41 | 33 | ui_window_06 | `button_state` — `src/ui_window_06/research.rs:231-263` | test | aucun appel de production ; 1er appel en test `src/ui_window_06/research.rs:547` |
| 42 | 32 | entity_ai | `go_to_eating_place` — `src/entity_ai/eat.rs:235-266` | table | branche du `match` de dispatch de `step` : `EatState::GoToEatPos => …` `src/entity_ai/eat.rs:402` |
| 43 | 32 | game_events | `parse_file` — `src/game_events/colony_story.rs:298-329` | table | appelée par `apply` `src/game_events/colony_story.rs:240` |
| 44 | 32 | manager_01 | `apply_batch` — `src/manager_01/views.rs:216-247` | test | aucun appel de production ; 1er appel en test `src/manager_01/views.rs:360` |
| 45 | 31 | research | `requirement_from_nbt` — `src/research/datapack.rs:252-282` | test | aucun appel de production ; 1er appel en test `src/research/datapack.rs:623` |
| 46 | 30 | ai_gather | `next_valid_cell` — `src/ai_gather/farmer.rs:113-142` | table | appelée par `first_executable_cell` `src/ai_gather/farmer.rs:427` et `work_at_field` `:517` |
| 47 | 30 | ai_gather | `check_mine_shaft` — `src/ai_gather/miner.rs:403-432` | table | macro `gather_action!` `src/ai_gather/miner.rs:653` → `check_action` |
| 48 | 30 | manager_02 | `flush` — `src/manager_02/custom_recipes.rs:270-299` | table | appelée par `recipes` `src/manager_02/custom_recipes.rs:319` (`self.flush()`) |
| 49 | 29 | ai_work_02 | `retrieve_unrelated_product_from_furnace` — `src/ai_work_02/smelter.rs:369-397` | table | `Action::Run(retrieve_unrelated_product_from_furnace)` `src/ai_work_02/smelter.rs:88`, dans `register` |
| 50 | 29 | entity_ai | `attack_partner` — `src/entity_ai/training.rs:264-292` | table | `Action::Run(|scene| attack_partner(scene))` `src/entity_ai/training.rs:453`, dans `combat_machine` |
| 51 | 29 | entity_mobs | `texture_roll` — `src/entity_mobs/types.rs:310-338` | test | aucun appel de production ; seul appel en test `src/entity_mobs/types.rs:1925` |
| 52 | 29 | ui_window_12 | `move_row` — `src/ui_window_12/recipes.rs:674-702` | test | aucun appel de production ; 1er appel en test `src/ui_window_12/recipes.rs:1023` |
| 53 | 28 | ai_work_09 | `butcher_target` — `src/ai_work_09/herder.rs:230-257` | table | appelée par `butcher_animals` `src/ai_work_09/herder.rs:401` |
| 54 | 28 | ai_work_12 | `cure_player` — `src/ai_work_12/healer.rs:410-437` | table | macro `service_action!` `src/ai_work_12/healer.rs:473` → `cure_player_action` |
| 55 | 28 | ai_work_12 | `dig_grave` — `src/ai_work_12/undertaker.rs:227-254` | table | macro `service_action!` `src/ai_work_12/undertaker.rs:338` → `dig_grave_action` |
| 56 | 28 | client_gui | `quick_move` — `src/client_gui/containers.rs:389-416` | test | aucun appel de production ; 1er appel en test `src/client_gui/containers.rs:554` |
| 57 | 28 | entity_ai | `toggle_can_use` — `src/entity_ai/avoid.rs:261-288` | test | aucun appel de production ; 1er appel en test `src/entity_ai/avoid.rs:647` |
| 58 | 28 | manager | `dissolve` — `src/manager/index.rs:419-446` | test | aucun appel de production ; 1er appel en test `src/manager/index.rs:853` |
| 59 | 28 | util_api | `check_pond` — `src/util_api/pond.rs:201-228` | test | aucun appel de production ; 1er appel en test `src/util_api/pond.rs:297` |
| 60 | 27 | ai_work_09 | `pick_field` — `src/ai_work_09/planter.rs:163-189` | table | macro `work_action!` `src/ai_work_09/planter.rs:482` → `pick_field_action` |
| 61 | 27 | colony_buildings | `next_sitting_position` — `src/colony_buildings/cook.rs:103-129` | test | aucun appel de production ; 1er appel en test `src/colony_buildings/cook.rs:241` |
| 62 | 27 | requestable_api | `long_text` — `src/requestable_api/display.rs:191-217` | test | aucun appel de production ; 1er appel en test `src/requestable_api/display.rs:334` |
| 63 | 27 | util | `find_land` — `src/util/teleport.rs:117-143` | test | aucun appel de production ; 1er appel en test `src/util/teleport.rs:214` |
| 64 | 27 | wiring | `run_with` — `src/wiring.rs:143-169` | table | appelée par `run` `src/wiring.rs:137` |
| 65 | 26 | ai_gather | `try_different_angles` — `src/ai_gather/fisherman.rs:211-236` | table | macro `gather_action!` `src/ai_gather/fisherman.rs:359` → `angles_action` |
| 66 | 26 | ai_gather | `depth_limit` — `src/ai_gather/miner.rs:105-130` | table | appelée par `check_mine_shaft` `src/ai_gather/miner.rs:417`, elle-même en macro `check_action` `:653` (cf. #44) |
| 67 | 26 | ai_work_07 | `is_ready_for_breeding` — `src/ai_work_07/beekeeper.rs:278-303` | table | appelée par `decide_what_to_do` `src/ai_work_07/beekeeper.rs:442` et `breed_animals` `:465` |
| 68 | 26 | goal_selector | `flags_source` — `src/goal_selector/table.rs:142-167` | test | aucun appel de production ; seul appel en test `src/goal_selector/table.rs:711` |
| 69 | 26 | manager_04 | `long_keys` — `src/manager_04/building_events/direction.rs:71-96` | table | appelée par `long_joined` `src/manager_04/building_events/direction.rs:102` |
| 70 | 26 | manager_04 | `remove_gate_house` — `src/manager_04/connections.rs:926-951` | entree | aucun appel de code : `grep -w remove_gate_house` dans `src/**/*.rs` = 1 ligne (la déclaration `src/manager_04/connections.rs:926`) ; entrée de `Connections` (réexporté `src/manager_04/mod.rs:65`) dont le contrat d'appelant est écrit — les écritures distantes reviennent en données (`Vec<Reciprocal>`, doc `:922-925` ; `src/manager_04/MANQUANT.md:65-67` « l'appelant doit résoudre l'id ») ; site : le détenteur d'un `Connections` traitant la dépose d'une gate house, absent de l'arbre (aucun appelant `.rs`) |
| 71 | 26 | ui_window_11 | `apply_click` — `src/ui_window_11/builder.rs:399-424` | test | aucun appel de production ; 1er appel en test `src/ui_window_11/builder.rs:605` |
| 72 | 25 | crafting_api | `can_fulfill` — `src/crafting_api/recipes.rs:272-296` | test | aucun appel de production ; 1er appel en test `src/crafting_api/recipes.rs:979` |
| 73 | 25 | network_messages | `field_plot_radius` — `src/network_messages/bounds.rs:124-148` | test | aucun appel de production ; 1er appel en test `src/network_messages/bounds.rs:527` |
| 74 | 25 | ui_window_12 | `output_stacks` — `src/ui_window_12/recipes.rs:350-374` | table | appelée par `from_crafter` `src/ui_window_12/recipes.rs:277` |
| 75 | 24 | ai_gather | `set_random_water` — `src/ai_gather/fisherman.rs:261-284` | table | appelée par `find_water` `src/ai_gather/fisherman.rs:249` et `find_new_water` `:294` |
| 76 | 24 | ai_gather | `find_trees` — `src/ai_gather/lumberjack.rs:274-297` | table | macro `gather_action!` `src/ai_gather/lumberjack.rs:458` → `find_trees_action` |
| 77 | 24 | ai_work_07 | `return_from_nether` — `src/ai_work_07/nether.rs:491-514` | table | macro `work_action!` `src/ai_work_07/nether.rs:748` → `return_action` |
| 78 | 24 | buildings_core | `on_cancellation` — `src/buildings_core/builder_state.rs:495-518` | test | aucun appel de production ; 1er appel en test `src/buildings_core/builder_state.rs:806` |
| 79 | 24 | entity_ai | `melee_attack_damage` — `src/entity_ai/combat.rs:507-530` | table | appelée par `cavalry_attack_damage` `src/entity_ai/combat.rs:652` |
| 80 | 24 | game_events | `attack_goals` — `src/game_events/event_handler.rs:218-241` | test | aucun appel de production ; 1er appel en test `src/game_events/event_handler.rs:672` |
Comptes du tableau (OBSERVE, recalculés depuis les lignes ci-dessus) :
`table` **51** (directe 23 = macro `*_action!` 19 + `Action::Run` 3 + `match` 1 ;
interne 28 = enveloppe macro-enregistrée 6 + appel interne 22),
`test` **28**, `entree` **1** (`remove_gate_house`, #70), `morte` **0**. Total 80.

### 2.3 Le bord du tableau (OBSERVE)

Aux rangs 81-85, cinq fonctions font aussi 24 lignes et restent dehors par le
seul tie-break fichier/ligne du §2.1 : `requirement_from_json`
(`src/research/datapack.rs:220`, `test` dès `:572`), `parse_reset_cost`
(`src/research_api/global.rs:217`, `table` par pointeur `.map(…)` à `:194`),
`row_buttons` (`src/ui_window_03/hire.rs:349`, `table` interne dès `:496`),
`tiles` (`src/ui_window_11/map.rs:266`, `test` après correction §2.1, appels
dès `:589`), `slots_of` (`src/ui_window_12/recipes.rs:447`, `table` interne
dès `:307`). Toutes ont des occurrences de code dans leur fichier : aucun
autre départage des 24-lignes ne ferait entrer une `morte` au sens strict
(`grep` = 1 ligne) dans l'échantillon. Derrière elles, dix fonctions font
23 lignes (rangs 86-95, de `prepare_for_farming` `src/ai_gather/farmer.rs:327`
à `parse_button` `src/ui_window_06/research.rs:457`).

## 3. Les 15 modules les plus chargés

Pour chaque module : le compte §1 (sur 1 468), la répartition des verdicts
**dans le top 80** (§2), puis la même trichotomie appliquée à **toutes** les
fonctions mortes-par-nom du module (565 fonctions au total, occurrences de code
dans leur fichier, même masquage et même priorité qu'au §2.1 ; `grep1` =
mot entier présent sur une seule ligne de `src/**/*.rs`, la déclaration) :
`table` (production) / `test` (tests seulement) / sans occurrence de code.
Correction manuelle appliquée aussi ici : `tiles` reclassée de `table` en
`test` inventorie `ui_window_11` à 9/15 au lieu de 10/14 (§2.1). Hors top 80,
les homonymes et variables de même nom ne sont pas exclus un par un : ces
agrégats sont des comptes par nom, pas des verdicts relus fonction par fonction
(limite dite, §4). Parmi les 15, seul `network_messages` figure au tableau des
11 modules de `src/_audit/CABLAGE2.md:52` (verdict module `api-manquante`) ;
`tile_entities` y est cité comme site d'appel d'un autre module (`:67`) et
`client_gui` comme lieu d'une mention en doc (`:158`), sans verdict sur ces
modules. Au total des 15 modules : `table` 207, `test` 344, sans occurrence
de code 14 (toutes `grep1`), soit 565.

### `entity_ai` — 71 mortes-par-nom, top 80 : 6 (`table` 5, `test` 1)

Toutes : `table` 32, `test` 34, sans occurrence 5. La plus grosse du module est
dans le top 80 (`find_bed_and_try_to_sleep`, 48 lignes, `src/entity_ai/sleep.rs:131`).
Les 5 sans occurrence sont toutes `grep1` : `is_combat`
(`src/entity_ai/goals.rs:921`, 9 lignes), `look_rules` (`src/entity_ai/avoid.rs:231`),
`toggle_rules` (`:373`), `float_rules` (`:414`), `abort_table`
(`src/entity_ai/guard.rs:927`) — ces quatre dernières font 3 lignes chacune. CABLAGE2 ne statue pas sur
ce module (son `entity_ai/tests.rs:11` n'y sert qu'à un homonyme, `:144`).

### `client_gui` — 54, top 80 : 1 (`test` 1)

Toutes : `table` 9, `test` 45, sans occurrence 0. Module dominé par le
test-seul : 45 des 54 n'ont d'appel que dans leurs tests. La seule du top 80
est aussi la plus grosse du module : `quick_move`
(`src/client_gui/containers.rs:389`, 28 lignes, `test` dès `:554`).
CABLAGE2 `:158` ne cite `src/client_gui/mod.rs:6` que pour la doc d'un module
voisin (`ui_window_17`), pas pour celui-ci.

### `util` — 52, top 80 : 1 (`test` 1)

Toutes : `table` 7, `test` 45, sans occurrence 0. `find_land` (`src/util/teleport.rs:117`, 27 lignes) est la
plus grosse du module et la seule du top 80, en `test` (dès `:214`).

### `ai_gather` — 48, top 80 : 12 (`table` 12, `test` 0)

Le module le plus « vivant dans son fichier » des 15 : au total `table` 43,
`test` 3, sans occurrence 2 (`is_leaves` `src/ai_gather/facts.rs:107`,
`is_farmland` `:131`, 3 lignes chacune, `grep1`). Il fournit aussi la plus
grosse du top 80 (`next_block_in_shaft`, 103 lignes) et 11 autres lignes du
tableau, toutes `table` — les décisions y sont des étapes de machine
enregistrées par `gather_action!` dans le même fichier.

### `util_api` — 47, top 80 : 1 (`test` 1)

Toutes : `table` 11, `test` 36, sans occurrence 0. La seule du top 80 est la
plus grosse du module : `check_pond` (`src/util_api/pond.rs:201`, 28 lignes,
`test` dès `:297`).

### `tile_entities` — 41, top 80 : 0

Toutes : `table` 11, `test` 29, sans occurrence 1 (`fired_tranche`
`src/tile_entities/slow.rs:99`, 3 lignes, `grep1`). La plus grosse,
`on_contents_changed` (`src/tile_entities/stash.rs:83`, 23 lignes, rang 94),
est sous le seuil de 24 lignes. CABLAGE2 `:67` cite `src/tile_entities/slow.rs:49` comme
site d'appel réel de `visitors`, sans verdict sur ce module.

### `colony_buildings` — 35, top 80 : 1 (`test` 1)

Toutes : `table` 13, `test` 22, sans occurrence 0. La seule du top 80 est la
plus grosse du module : `next_sitting_position`
(`src/colony_buildings/cook.rs:103`, 27 lignes, `test` dès `:241`).

### `ui_window_12` — 31, top 80 : 2 (`table` 1, `test` 1)

Toutes : `table` 18, `test` 12, sans occurrence 1 (`alteration_allowed`
`src/ui_window_12/recipes.rs:570`, 3 lignes, `grep1`).
Top 80 : `move_row` (`test`, 29 lignes — la plus grosse du module) et
`output_stacks` (`table` interne, 25 lignes).

### `ai_work_07` — 31, top 80 : 4 (`table` 4, `test` 0)

Toutes : `table` 19, `test` 11, sans occurrence 1 (`asks_the_player`
`src/ai_work_07/state.rs:314`, 12 lignes ; le mot n'existe qu'à sa déclaration
dans les `.rs` — ses mentions dans `src/ai_work_07/MANQUANT.md:179` ne comptent
pas, §2.1). Top 80 : `harvest_honey`, `leave_for_nether`, `is_ready_for_breeding`,
`return_from_nether`, toutes `table` (macro `work_action!` ou appel interne).

### `entity_mobs` — 30, top 80 : 2 (`table` 1, `test` 1)

Toutes : `table` 13, `test` 15, sans occurrence 2 (`environment_mut`
`src/entity_mobs/life.rs:474`, `weapon_is_read_by_a_goal`
`src/entity_mobs/types.rs:674`, 3 lignes chacune, `grep1`).
Top 80 : `equipment_for` (`table`, 69 lignes) et
`texture_roll` (`test`, seul appel `:1925` de `src/entity_mobs/types.rs`).
À ne pas confondre avec `entity_mobs_api`, module distinct déjà au tableau de
CABLAGE2 (`src/_audit/CABLAGE2.md:62`).

### `ai` — 27, top 80 : 0

Toutes : `table` 9, `test` 18, sans occurrence 0. Que des petites fonctions :
la plus grosse, `placement_step` (`src/ai/builder.rs:282`), fait 11 lignes.

### `items` — 26, top 80 : 0

Toutes : `table` 9, `test` 17, sans occurrence 0. Plus grosse :
`reach_points` (`src/items/tools.rs:217`, 17 lignes).

### `network_messages` — 24, top 80 : 1 (`test` 1)

Toutes : `table` 2, `test` 21, sans occurrence 1 (`secondary_of`
`src/network_messages/effects.rs:706`, 6 lignes, `grep1`). La seule du top 80
est la plus grosse du module : `field_plot_radius`
(`src/network_messages/bounds.rs:124`, 25 lignes, `test` dès `:527`).
C'est le seul des 15 déjà au tableau module de CABLAGE2 :
`api-manquante`, entrée `CATALOGUE` (`src/network_messages/catalogue.rs:143`),
`src/_audit/CABLAGE2.md:52` et `:78`. La répartition fonction par fonction
(21 `test` sur 24) est cohérente avec un module dont aucun site de production
ne consomme encore les fonctions.

### `research_api` — 24, top 80 : 0

Toutes : `table` 2, `test` 21, sans occurrence 1 (`no_reset`
`src/research_api/build.rs:134`, 4 lignes, `grep1` dans les `.rs` ; mentionnée
dans `src/research_api/RAPPORT.md:216`, non comptée, §2.1). La plus grosse,
`parse_reset_cost` (`src/research_api/global.rs:217`, 24 lignes, `table` par
pointeur passé à `.map(…)` `:194`), est au rang 82 — juste dehors (§2.3).

### `ui_window_11` — 24, top 80 : 1 (`test` 1)

Toutes (corrigé `tiles`, §2.1) : `table` 9, `test` 15, sans occurrence 0.
Top 80 : `apply_click` (26 lignes, `test`, la plus grosse du module) ;
`tiles` (24 lignes, `test` après correction) est au rang 84 (§2.3).

## 4. Conclusion : combien de réellement mortes, sur cet échantillon

**Au sens strict du ticket** — aucune mention hors la déclaration, même dans
son fichier (`morte`) : **0 sur 80**. Une seule fonction du tableau a un
`grep` du mot entier dans `src/**/*.rs` qui ne rend que sa déclaration
(1 ligne) : `remove_gate_house` (#70) — classée `entree`, pas `morte`, parce
que son contrat d'appelant est écrit (§2.2) ; les 79 autres ont au moins une
occurrence de code dans leur fichier. Sur les quatre verdicts : `table` 51/80,
`test` 28/80, `entree` 1/80, `morte` 0/80.

**En production**, 29/80 (28 `test` + 1 `entree`) n'ont aucun appelant de
production, ni dans leur fichier ni ailleurs : à ce titre elles sont mortes
pour le programme, vivantes pour leurs tests (ou attendues par un appelant
écrit mais absent). Et les 51 `table` prouvent un appel de production
*dans le même fichier*, pas une chaîne câblée jusqu'à un point d'entrée du
programme (§2.1 : les enveloppes s'arrêtent à la `register` du même fichier,
dont les propres appelants n'ont pas été suivis). Le taux « réellement mortes »
vaut donc **0/80 au sens du ticket (`morte`), 1/80 au sens `grep` = 1 ligne
(mais `entree`), 29/80 au sens production**, et aucun des trois ne dit
« câblées au runtime ».

**Limites du taux** (toutes OBSERVE ou dites) :

1. **Échantillon pris par taille décroissante, pas au hasard** — le ticket le
   demande, il faut le répéter ici : les grosses fonctions sont surtout des
   étapes de machines à états (`ai_gather`, `ai_work_12`, `ai_work_09`…),
   structurellement appelées dans leur fichier par une enveloppe ou un
   dispatch. Le contraste mesuré dans les 15 modules du §3 le montre :
   sur leurs 565 mortes-par-nom, `test` vaut 344/565 (60,9 %) et sans
   occurrence de code 14/565 (2,5 %), contre 28/80 et 1/80 dans le top 80.
   Extrapoler le taux de l'échantillon aux 1 468 serait faux.
2. **Seuil et tie-break** : rang 80 à 24 lignes, cinq autres à 24 lignes juste
   derrière (§2.3) ; un autre départage changerait ≤ 5 lignes du tableau,
   sans y faire entrer de fonction à `grep` = 1 ligne (leurs occurrences
   sont citées au §2.3).
3. **Le `;` des types tableau** : compter le premier `;` de signature comme
   fin de corps (sans tenir compte de la profondeur de parenthèses/crochets)
   classe à tort « sans corps » des fonctions dont la signature contient un
   `[T; N]` — sept d'entre elles entrent dans le top 80 une fois corrigé
   (25 à 47 lignes, de `field_plot_radius` à `next_target` ; leurs signatures
   contiennent toutes un `[…; …]` avant l'accolade ouvrante). La mesure du
   §2.1 tient la profondeur ; un lecteur qui la simplifierait retrouverait
   un top 80 différent de 7 lignes. Aucune des 1 468 n'est sans corps à
   profondeur nulle (0 vérifié), donc pas de biais de périmètre de ce côté.
4. **Comptage par nom** : les homonymes comptent comme vivants (§1) ; hors les
   deux corrections relues du §2.1, les agrégats du §3 peuvent bouger de
   quelques unités. Les fonctions mortes-par-nom **hors** des 15 modules du §3
   (903 des 1 468) n'ont été classées ni toutes ni par échantillon autre que
   le top 80 : leur répartition `table`/`test`/sans occurrence n'est **pas
   mesurée** ici.
5. **`entree` cherchée seulement quand le contrat est écrit** : un cas dans
   le top 80 (`remove_gate_house`, contrat dans sa doc et
   `src/manager_04/MANQUANT.md:65-67`). Pour les 14 cas sans occurrence des
   15 modules du §3 (tous `grep1`), une intention d'entrée écrite dans un
   `MANQUANT.md` de module n'a pas été relevée fonction par fonction ; ces
   14 sont comptées sans occurrence, pas tranchées `morte` contre `entree`
   au-delà du `grep1`.

Le ticket suivant décidera du code ; celui-ci n'en supprime pas une ligne.
