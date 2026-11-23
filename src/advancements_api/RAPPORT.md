# RAPPORT — les advancements déclenchés par l'API

Port de `com.minecolonies.api.advancements/` dans `src/advancements_api/`. Le moteur
(`src/advancements/`) n'est **pas** retouché : ce module déclare et se branche dessus, il ne remplace rien.

## 1. Ce que la source contient, mesuré

| Mesure | Valeur |
| --- | --- |
| fichiers `.java` | **45** |
| lignes | **1 995** |
| paquets de trigger | **16** (un par trigger) |
| classes à la racine du paquet | 3 (`AdvancementTriggers`, `CriterionListeners`, `AbstractCriterionTrigger`) |
| paquets à 3 classes (`Trigger` + `CriterionInstance` + `Listeners`) | 10 |
| paquets à 2 classes (`Trigger` + `CriterionInstance`, critère sans argument) | 6 : `all_towers`, `citizen_bury`, `citizen_resurrect`, `deep_mine`, `max_fields`, `undertaker_totem` |
| triggers construits et enregistrés | **16** (`AdvancementTriggers.java:27-42`, `:47-65`) |
| sites d'appel de `trigger(...)` dans tout `com/minecolonies/` | **18** |
| critères dans les données générées | **73**, sur 62 advancements (dont 2 critères vanilla) |

## 2. Ce qui est livré

Trois fichiers de code, **1 006 lignes hors tests et hors documentation**, **48 tests**.

| Fichier | Lignes de code | Ce qu'il répond |
| --- | --- | --- |
| `trigger.rs` | 346 | quel trigger est `minecolonies:…`, sa classe de critère, ses arguments, ses clés JSON, son nombre de critères |
| `criterion.rs` | 383 | l'objet `conditions` d'une ligne : lecture, écriture, et le `test(...)` qui décide |
| `site.rs` | 268 | où chaque trigger est appelé, pour qui, sous quelle garde, à quelle fréquence |
| `mod.rs` | 9 | compteurs et recoupement avec le moteur (`TREE`, `Event`, `Condition`) |

## 3. Les 16 triggers

| id (`Constants.java:73-88`) | `trigger(...)` | clés lues | critères | champ `AdvancementTriggers` |
| --- | --- | --- | --- | --- |
| `supply_placed` | aucun | — | 2 | `PLACE_SUPPLY` |
| `structure_placed` | `String` | `hut_name` | 1 | `PLACE_STRUCTURE` |
| `create_build_request` | `String, int` | `hut_name`, `level` | 1 | `CREATE_BUILD_REQUEST` |
| `open_gui_window` | `ResourceLocation` | `window_resource_location` | **0** | `OPEN_GUI_WINDOW` |
| `click_gui_button` | `String, ResourceLocation` | `button_id`, `window_resource_location` | 3 | `CLICK_GUI_BUTTON` |
| `citizen_eat_food` | `ItemStack` | `items` | 2 | `CITIZEN_EAT_FOOD` |
| `building_add_recipe` | `IRecipeStorage` | `items`, `crafting_size` | 7 | `BUILDING_ADD_RECIPE` |
| `complete_build_request` | `String, int` | `hut_name`, `level` | **41** | `COMPLETE_BUILD_REQUEST` |
| `colony_population` | `int` | `population_count` | 5 | `COLONY_POPULATION` |
| `army_population` | `int` | `population_count` | 3 | `ARMY_POPULATION` |
| `max_fields` | aucun | — | 1 | `MAX_FIELDS` |
| `deep_mine` | aucun | — | 1 | `DEEP_MINE` |
| `all_barracks_towers` | aucun | — | 1 | `ALL_TOWERS` |
| `citizen_bury` | aucun | — | 1 | `CITIZEN_BURY` |
| `citizen_resurrect` | aucun | — | 1 | `CITIZEN_RESURRECT` |
| `undertaker_totem` | aucun | — | 1 | `UNDERTAKER_TOTEM` |

Le nom du champ n'est pas l'id : `ALL_TOWERS` s'enregistre en `all_barracks_towers`
(`Constants.java:83`) et `PLACE_STRUCTURE` en `structure_placed` (`:74`).

## 4. Les 18 sites d'appel

| fichier:ligne | trigger | destinataire | garde | répétition |
| --- | --- | --- | --- | --- |
| `ClickGuiButtonTriggerMessage.java:66` | `click_gui_button` | expéditeur du message | aucune | par action |
| `OpenGuiWindowTriggerMessage.java:58` | `open_gui_window` | expéditeur du message | aucune | par action |
| `SurvivalHandler.java:192` | `structure_placed` | poseur | aucune (hôtel de ville, pas encore de colonie) | par action |
| `SurvivalHandler.java:196` | `structure_placed` | gestionnaires | aucune | par action |
| `SuppliesHandler.java:114` | `supply_placed` | poseur | stat `minecraft:used` du `supplychest` **< 1** | **une fois par joueur** |
| `ReproductionManager.java:208` | `colony_population` | gestionnaires | aucune (compte **pris avant** la naissance, `:207` vs `:211`) | par action |
| `BuildingBarracksTower.java:123` | `all_barracks_towers` | gestionnaires | niveau == max **et** toutes les tours au max (`:112-122`) | à chaque évaluation |
| `AddRemoveRecipeMessage.java:185` | `building_add_recipe` | gestionnaires | `addRecipe` a accepté (`:175-184`) | par action |
| `WorkOrderBuilding.java:256` | `complete_build_request` | gestionnaires | ordre ≠ `REMOVE` (`:251`) | par action |
| `WorkManager.java:323` | `create_build_request` | gestionnaires | aucune (ordre de bâtiment) | par action |
| `WorkManager.java:329` | `create_build_request` | gestionnaires | aucune (décoration, niveau retiré du nom de fichier) | par action |
| `ItemStackUtils.java:974` | `citizen_eat_food` | gestionnaires | repas terminé | par action |
| `CitizenJobHandler.java:116` | `army_population` | gestionnaires | nouveau métier = garde (`:112`) | par action |
| `EntityAIWorkUndertaker.java:371` | `citizen_resurrect` | gestionnaires | tirage réussi (`:357`) | par action |
| `EntityAIWorkUndertaker.java:418` | `undertaker_totem` | gestionnaires | recherche `USE_TOTEM` active **et** totem porté (`:411-417`) | à chaque évaluation |
| `EntityAIWorkUndertaker.java:492` | `citizen_bury` | gestionnaires | `buryCitizenHere` a réussi (`:486`) | par action |
| `EntityAIStructureMiner.java:417` | `deep_mine` | gestionnaires | échelle < `minBuildHeight + 8` (`SHAFT_BASE_DEPTH`, `:111`) | à chaque évaluation |
| `EntityAIWorkFarmer.java:221` | `max_fields` | gestionnaires | extensions == niveau max (5) | à chaque évaluation |

**14 des 18 sites ne parlent qu'aux gestionnaires de colonie** :
`AdvancementUtils.TriggerAdvancementPlayersForColony` filtre sur
`Rank::isColonyManager` (`AdvancementUtils.java:18-19`). Un simple colon n'obtient jamais
`complete_build_request`.

## 5. Trois prémisses du brief, corrigées

1. **« 18 paquets »** → **16**. Deux triggers par paquet n'existe pas ; les trois classes
   racine ne sont pas un paquet de trigger.
2. **« ce qui le déclenche une seule fois »** → vrai pour **un seul** trigger,
   `supply_placed` (stat d'utilisation < 1, `SuppliesHandler.java:111`). Les 17 autres se
   déclenchent à chaque action, et **quatre** se re-déclenchent à chaque évaluation d'un fait
   permanent (`all_barracks_towers`, `undertaker_totem`, `deep_mine`, `max_fields`). Ce n'est
   pas un défaut : c'est `PlayerAdvancements.award` qui déduplique côté jeu, et
   `AbstractCriterionTrigger.removePlayerListener` (`:62-74`) qui retire l'écouteur une fois le
   critère acquis. Le port ne réinvente pas cette déduplication : `Progress::unlock` est
   idempotent.
3. **« chaque advancement débloque quelque chose »** → un trigger **n'est pas** un advancement.
   Un seul porte 41 critères ; un seul (`open_gui_window`) n'en porte aucun alors qu'il est
   enregistré (`AdvancementTriggers.java:30`, `:52`) ; et deux critères de
   `production/post_and_stash` utilisent `minecraft:placed_block`, un trigger **vanilla**.

## 6. Trois asymétries de Java, conservées et testées

Elles ne sont pas des bugs à corriger : ce sont des comportements que la donnée peut atteindre.

1. `click_gui_button` lit `window_resource_location` **à l'intérieur** du bloc `button_id`
   (`ClickGuiButtonCriterionInstance.java:74-82`). Une ligne avec une fenêtre et sans bouton
   devient l'instance par défaut : elle accepte **tous** les clics.
2. `building_add_recipe` lit `crafting_size` à l'intérieur du bloc `items` (`:86-95`), mais
   l'écrit indépendamment (`:113-116`). Une taille de grille sans liste d'objets n'est jamais lue.
3. `open_gui_window` compare avec `Objects.equals` (`:45`), pas avec un test de nullité :
   l'instance par défaut (`windowResource == null`) n'accepte **aucune** fenêtre réelle, car le
   trigger en passe toujours une. C'est l'exact opposé des autres, et cela rend mort toute ligne
   `open_gui_window` sans `window_resource_location`.

Le sentinelle `-1` (`level`, `crafting_size`) est porté tel quel, y compris son asymétrie :
`level: -1` est accepté à la lecture mais **disparaît** à l'écriture (`:97-100`), et un `level`
sans `hut_name` est écrit alors qu'il n'est jamais lu.

## 7. Ce qui n'est pas réinventé

| Réponse | Déjà dans | Ce module ajoute |
| --- | --- | --- |
| `equalsIgnoreCase`, `requis <= atteint` | `advancements::state::Event::accepts` | quel événement attendu décrit une ligne |
| condition d'une ligne de `TREE` | `advancements::condition::Condition::met` | rien (c'est l'autre sens) |
| ensemble accordé, idempotent, sauvé sous `advancements` | `advancements::unlock::Progress` | rien |
| compteurs (`death`, `build_built`, …) | `advancements::stats::Stats` | rien (aucun trigger ne lit un compteur) |

Recoupement vérifié par test : le nombre de critères porté par chaque trigger dans
`trigger::TRIGGERS` est **recalculé** à partir des 62 lignes de `TREE` (`mod.rs`,
`the_criteria_of_the_generated_data_are_too`), et il vaut 41 pour `complete_build_request`,
7 pour `building_add_recipe`, 0 pour `open_gui_window`, 73 au total.

## 8. Vérification

- **Aucune compilation lancée par cet agent** (règle 2). Le module est à compiler par
  l'orchestrateur ; les erreurs doivent revenir ici.
- 48 tests, dont un au moins par trigger (`criterion.rs` a une assertion par trigger, plus les
  trois sentinelles, les trois refus et l'aller-retour de sérialisation).
- Aucune API inventée : le module n'appelle que `crate::advancements` et n'utilise aucun type
  `mod_api`. Les six primitives qui manquent sont dans `MANQUANT.md`, pas dans du code fictif.
