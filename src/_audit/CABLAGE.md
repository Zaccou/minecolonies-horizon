> Remplacé par `src/_audit/CABLAGE2.md` (mesure du 11/12/2026 sur `bureau/integration` `d3f334d37c`) — cette carte est périmée, ne pas la lire comme à jour.

# CABLAGE — les 32 modules du port que personne ne nomme

Mesure du 29/11/2026 sur la branche `bureau/T-0037-les-32-modules-invisibles-du-port-sont-c`,
base `a1c6c01`. Chaque ligne ci-dessous a été lue dans l'arbre, pas recopiée d'un `MANQUANT.md`.

## La mesure, et la commande qui la refait

`wiring_census.py` n'existe pas dans l'arbre (cherché sous `src/`, à la racine et sur l'hôte) :
la mesure est refaite avec la commande ci-dessous, qui est celle de la colonne « hors dossier ».

```sh
find src -name '*.rs' | xargs grep -nw '<module>' | grep -v '^src/<module>/'
```

- `grep -c '^pub mod ' src/lib.rs` → **162** ; cinq modules sont des fichiers et non des dossiers
  (`citizen`, `hire`, `hut`, `decisions`, `wiring`), donc **157** modules avec dossier ;
- la commande rend, pour chacun des 32 modules ci-dessous, **exactement une ligne** : sa propre
  déclaration `pub mod` dans `src/lib.rs`. Aucun commentaire, aucun `use`, aucun appel.
  (La commande est en `-w`, donc elle compterait aussi une mention en commentaire : les 32 sont
  invisibles même à ce niveau-là.)
- `colony_commands` est déclaré en vol par T-0027 : voir la ligne 9.
- `hook_placed/MANQUANT.md` §2 est faux depuis T-0034/T-0036 : `src/lib.rs:372` attache bien
  `Placed` (`registrar.item_part(town_hall_item, wire_founding::Placed)`), vérifié par lecture.
  La ligne 14 en tient compte.

## Le tableau

Colonnes : **entrée** = la fonction/le trait/la structure publique à appeler, `fichier:ligne` dans
le module ; **hors dossier** = ce que la commande rend hors du dossier ; **verdict** = un seul des
trois, avec le numéro de `DEMANDES_API.md` ou la ligne de `SPEC.md` ; **site / test** = seulement
pour `cablable`.

| # | module | entrée publique | hors dossier | verdict | site d'appel / test |
| ---: | --- | --- | --- | --- | --- |
| 1 | `advancements_api` | `trigger::Trigger` — `src/advancements_api/trigger.rs:52` | `src/lib.rs:177` | `cablable` | site : `src/wire_founding/place.rs:174` (`founding::found` → `structure_placed`). test : `founding_fires_structure_placed`, hôte factice qui enregistre `player_trigger_criterion` avec `Trigger::StructurePlaced.id()` |
| 2 | `ai_work_08` | `AgriAi::new` — `src/ai_work_08/mod.rs:190` | `src/lib.rs:45` | `cablable` | site : `src/ai/worker.rs:585` — le `match job` de `JobAi::for_job`, qui rend aujourd'hui `Unported` pour ces trois métiers. test : `farmer_fisher_florist_are_portable`, `for_job(Job::Farmer).is_ok()` |
| 3 | `ai_work_11` | `Trade::register` — `src/ai_work_11/mod.rs:221` | `src/lib.rs:48` | `cablable` | site : `src/ai/worker.rs:585` (mêmes branches). test : `cook_courier_swineherder_are_portable`, `for_job(Job::Cook).is_ok()` |
| 4 | `blueprint_iterators` | `walk` — `src/blueprint_iterators/mod.rs:166` | `src/lib.rs:192` | `cablable` | site : **non mesuré** — aucun appelant de `walk`. Le hook `structureStep` est `src/ai/builder.rs:541` et ne lit qu'un `Placement` déjà calculé (`src/ai/facts.rs:723`) ; rien ne le produit depuis un blueprint (`src/blueprint_iterators/RAPPORT.md:348`). test : `builder_walks_every_blueprint_cell` sur un blueprint 3×2×2 |
| 5 | `building_events_api` | `Classe` — `src/building_events_api/classe.rs:85` | `src/lib.rs:160` | `api-manquante` **#8** (bus d'événements ; `building_events_api:114`) | — |
| 6 | `building_utils` | `stacks_for` — `src/building_utils/bucket.rs:54` | `src/lib.rs:179` | `cablable` | site : `src/ui_window_06/resources.rs:92` (`Availability` y est déjà ; remplacer par le réexport). test : `warehouse_uses_building_utils_availability`, `ui_window_06::resources::Availability` = `building_utils::resource::Availability` |
| 7 | `buildings_api` | `Surface` — `src/buildings_api/surface.rs:123` | `src/lib.rs:176` | `cablable` | site : `src/hut.rs:72` (`Hut`). test : `hut_exposes_surface_level_and_seats`, un `Hut` répond `Surface::level()` |
| 8 | `client_models` | `Model` — `src/client_models/mod.rs:132` | `src/lib.rs:170` | `hors-perimetre` — **invérifiable** : `SPEC.md` absent de l'arbre (`git ls-tree -r --name-only HEAD` n'en rend aucun) ; la référence Java est `core/client/model/` (`src/client_models/mod.rs:3`), rendu client | — |
| 9 | `colony_commands` | `run` — `src/colony_commands/mod.rs:1307` | `src/lib.rs:171` | `cablable` | site : `src/wiring.rs:104` (`run`), T-0027 en vol. test : `colony_subcommand_reaches_colony_commands_run`, `/colony info` rend la ligne de `run`. **Après T-0027 il quitte la liste** ; les 31 autres restent |
| 10 | `compat_mods` | `Installation::scan` — `src/compat_mods/mod.rs:204` | `src/lib.rs:158` | `cablable` | site : `src/lib.rs:275` (`impl Hooks`, ajout de `add_server_reload_listeners`). test : `dynamictrees_presence_is_read_at_reload` |
| 11 | `entity_mobs_api` | `TypeShape` — `src/entity_mobs_api/typedecl.rs:70` | `src/lib.rs:137` | `api-manquante` **#18** (boîte et catégorie ; `entity_mobs_api:11`, `:40`) | — |
| 12 | `entity_other` | `Arrow` — `src/entity_other/arrow.rs:337` | `src/lib.rs:193` | `api-manquante` **#26** (`leftOwner` ; `entity_other:85`) | — |
| 13 | `goal_selector` | `Table` — `src/goal_selector/table.rs:193` | `src/lib.rs:186` | `cablable` | site : `src/lib.rs:297` (`register`, `EntityPart::register_goals`). test : `citizen_goals_are_selected_by_the_table` |
| 14 | `hook_placed` | `on_block_placed_by` — `src/hook_placed/adapter.rs:59` | `src/lib.rs:135` | `cablable` | site : `src/lib.rs:372` — la route `ItemPart` est **déjà** attachée (`wire_founding::Placed`) ; reste la porte libre `Hooks::on_block_placed_by` à `src/lib.rs:275`. test : `free_hook_founds_the_town_hall_once` (une seule fondation malgré les deux portes) |
| 15 | `interaction_registry` | `Registry` — `src/interaction_registry/validators.rs:110` | `src/lib.rs:182` | `cablable` | site : `src/misc_api/book.rs:136` (`Chat::answer`). test : `a_click_answer_is_validated_by_the_registry` |
| 16 | `jei_transfer` | `Window` — `src/jei_transfer/window.rs:184` | `src/lib.rs:145` | `hors-perimetre` — **invérifiable** : `SPEC.md` absent de l'arbre (même `git ls-tree`) ; la référence Java est `core/compatibility/jei/transfer/` (`src/jei_transfer/mod.rs:5`), écran client | — |
| 17 | `loot_supply` | `supply::inject` — `src/loot_supply/supply.rs:325` | `src/lib.rs:175` | `cablable` | site : `src/lib.rs:275` (`Hooks::container_loot_filled`). test : `supply_crate_is_appended_to_the_14_camp_tables` |
| 18 | `manager_views` | `ask` — `src/manager_views/wiring.rs:353` | `src/lib.rs:172` | `cablable` | site : `src/wiring.rs:211` (`summary`). test : `colony_summary_answers_through_manager_views` |
| 19 | `misc_behaviour` | `name_component` — `src/misc_behaviour/death_message.rs:279` | `src/lib.rs:196` | `api-manquante` **#12** (tags d'un type de dégât ; `misc_behaviour:11`) | — |
| 20 | `network_messages` | `CATALOGUE` — `src/network_messages/catalogue.rs:143` | `src/lib.rs:127` | `api-manquante` **#9** (identifiant d'écran ; `network_messages:134`) | — |
| 21 | `pathfinding_api` | `Navigator` — `src/pathfinding_api/navigator.rs:67` | `src/lib.rs:183` | `cablable` | site : `src/pathfinding/search.rs:240` (`plan`). test : `navigator_answers_with_the_pathfinding_plan` |
| 22 | `permissions_api` | `Rules` — `src/permissions_api/policy.rs:369` | `src/lib.rs:188` | `cablable` | site : `src/ui_window_15/permissions.rs:138` (`can_alter`). test : `permission_screen_uses_permissions_api_rules` |
| 23 | `quests_api` | `repondre` — `src/quests_api/reponse.rs:168` | `src/lib.rs:189` | `cablable` | site : `src/misc_api/book.rs:136` (`Chat::answer`). test : `dialogue_answer_closes_the_quest` |
| 24 | `recipe_utils` | `chain_needs_player` — `src/recipe_utils/chain.rs:100` | `src/lib.rs:194` | `cablable` | site : `src/crafting_api/recipes.rs:561` (`GenericRecipe`). test : `generic_recipe_carries_request_restrictions` |
| 25 | `recipes_custom` | `register` — `src/recipes_custom/mod.rs:155` | `src/lib.rs:198` | `cablable` | site : `src/lib.rs:297`, en remplacement de `src/crafting/register.rs:56-62`. test : `composting_and_zero_waste_are_registered_read_only` |
| 26 | `requestable_api` | `Kind` — `src/requestable_api/mod.rs:115` | `src/lib.rs:167` | `cablable` | site : `src/colony_requests/chain.rs:90` (`Type::supertypes`). test : `every_requestable_kind_maps_to_a_request_type` |
| 27 | `requestsystem_location` | `Location` — `src/requestsystem_location/address.rs:136` | `src/lib.rs:181` | `cablable` | site : `src/rs_management/requester.rs:85` (`pub struct Location` local, à remplacer par le `Location` partagé). test : `requester_address_uses_requestsystem_location` |
| 28 | `research_unlocks` | `Condition::evaluate` — `src/research_unlocks/condition.rs:176` | `src/lib.rs:195` | `cablable` | site : `src/lib.rs:275` (`impl Hooks for Mod`, méthode `Hooks::loot_condition`). test : `research_unlocked_condition_is_true_after_the_research` |
| 29 | `settings_factories` | `merge` (réexporté `settings_factories::merge`) — `src/settings_factories/view.rs:69` | `src/lib.rs:173` | `cablable` | site : `src/ui_window_16/settings.rs:263` (`Board::open`, le port de `SettingsModuleView.deserialize`, cf. `src/moduleviews/mod.rs:160` ; il apparie les cinq clés à la main — construire `Settings::of(ModuleKey::TownhallSettings)` puis appeler `merge`). test : `the_window_opens_on_the_value_the_server_sent_not_on_the_module_default` — `src/ui_window_16/settings.rs:429` |
| 30 | `wire_commands` | `Access::here` — `src/wire_commands/access.rs:149` | `src/lib.rs:131` | `cablable` | site : `src/wiring.rs:374` (`struct World`). test : `colony_info_names_the_refusal_that_fired` |
| 31 | `workorders_core` | `Order` — `src/workorders_core/order.rs:146` | `src/lib.rs:169` | `cablable` | site : `src/ai_build/order.rs:415` (`decide`). test : `work_order_drives_the_builder_decision` |
| 32 | `worldgen_workers` | `files` — `src/worldgen_workers/mod.rs:124` | `src/lib.rs:166` | `cablable` | site : **après** `src/generation/mod.rs:162` (à côté de `workers::mesh_recipes()`), insérer `pack.files.extend(crate::worldgen_workers::files());` — absent aujourd'hui. test : `the_intermediate_is_written_even_when_it_is_air` — `src/generation/workers.rs:352` : il asserte `air == 26` / `furnace == 0` sur les 26 fichiers actuels ; après l'ajout, l'attente passe à `air == 155` / `furnace == 6` et `air + furnace == 161` (les 161 fichiers de la datagen livrée) |

## Synthèse

**Comptes** : `cablable` **25**, `api-manquante` **5** (#8, #9, #12, #18, #26), `hors-perimetre` **2**.
Total **32**. `colony_commands` est le seul que T-0027 fera sortir : il restera 31 entrées, dont
`wire_commands` (l'accès réel que `colony_commands` lit) est le préalable mesuré.

**Les trois `cablable` au meilleur rapport effet/effort.**

1. **`worldgen_workers`** — 13 métiers, 135 fichiers de recettes, et le site est **une ligne**,
   absente aujourd'hui : à insérer **après** `src/generation/mod.rs:162`, à côté de
   `workers::mesh_recipes()`, `pack.files.extend(crate::worldgen_workers::files());`. Le test
   voisin `the_intermediate_is_written_even_when_it_is_air` (`src/generation/workers.rs:352`)
   asserte aujourd'hui `air == 26` / `furnace == 0` sur les 26 fichiers du pack ; après l'ajout il
   doit passer à `air == 155` / `furnace == 6` sur 161 (155 + 6 = 161, le compte de la datagen
   livrée). Aucune API ne manque : `files()` rend déjà des `File` du pack.
2. **`recipes_custom`** — les deux types de recette que MineColonies déclare lui-même
   (`composting`, `zero_waste`), et le site est **un appel** : `recipes_custom::register(registrar)`
   à `src/lib.rs:297`, en **remplacement** de `src/crafting/register.rs:56-62` qui déclare les deux
   mêmes noms en brut. Les deux branchés ensemble font refuser le démarrage par nom
   (`horizon-mod-api/src/parts/crafting_recipes.rs:12-17`, `:40-46`), donc le remplacement est la
   seule forme correcte ; sans lui aucun type n'est déclaré en jeu.
3. **`loot_supply`** — le butin du ravitaillement, qui couvre **14 + 9** tables vanilla
   (`src/loot_supply/supply.rs:11`, `CAMP_TABLES: [&str; 14]` à `:203`). Effort : une déclaration
   de hook (`Hooks::container_loot_filled` à `src/lib.rs:275`) et un `supply::inject` par caisse.
   Effet mesuré : une caisse de ravitaillement apparaît dans les tables que Java écoute, au lieu
   de nulle part ; `supply::inject` et `granted` portent déjà la règle complète (`:325`).

## Ce qui n'a pas pu être mesuré

- Aucun `cargo` dans le conteneur : les `fichier:ligne` sont lus, pas compilés ; la porte reste
  juge. Les numéros de `src/lib.rs` sont ceux de la base `a1c6c01`, pas d'une branche fusionnée.
- `network_messages` est classé sur **une** de ses huit sections (`ScreenData`, #9) ; les sept
  autres sont soit du client, soit sans demande d'API. Un relecteur qui prend ce
  module verra la citation `:134` de l'entrée #9, pas une couverture des 128 messages.
- `SPEC.md` est **absent** de l'arbre et de `git ls-tree -r --name-only HEAD` : les deux
  `hors-perimetre` (lignes 8 et 16) sont donc marqués **invérifiables** ; seule la référence Java
  client (`core/client/model/`, `core/compatibility/jei/transfer/`) est présente.
- Le site de `blueprint_iterators` est **non mesuré** : aucun appelant de `walk` n'existe. Le hook
  `structureStep` (`src/ai/builder.rs:541`) ne lit qu'un `Placement` déjà calculé
  (`src/ai/facts.rs:723`), et rien ne le produit depuis un blueprint ; `src/ai_build/order.rs:415`
  (`decide`) ne fait que consommer la cellule déjà choisie.
