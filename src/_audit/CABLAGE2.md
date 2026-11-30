# CABLAGE2 — les 22 modules du port que personne ne nomme encore

Mesure du **29/11/2026** sur l'arbre fusionné, base `980ac15eb593` (`fusion T-0044`).
Chaque ligne a été re-mesurée dans cet arbre : aucune n'est recopiée de `CABLAGE.md`
(qui est daté `a1c6c01` et dont trois entrées sont fausses, cf. §2).

**OBSERVE** = sortie de commande recopiée. **DEDUIT** = lecture qui engage un jugement,
dit comme tel. Aucune compilation : ce ticket n'écrit que dans `src/_audit/`.

## 1. La mesure, et ce qu'elle rend

```sh
find src -name '*.rs' | xargs grep -nw '<module>' | grep -v '^src/<module>/'
```

- `grep -c '^pub mod ' src/lib.rs` → **162** modules déclarés (inchangé depuis `a1c6c01`).
- La commande, passée sur les 162 noms, rend **22 modules avec exactement une ligne** : leur
  propre `pub mod` dans `src/lib.rs`. C'est la définition d'« invisible » du ticket.
- **10** des 32 entrées de `CABLAGE.md` ne sont plus dans la liste :
  `colony_commands`, `compat_mods`, `hook_placed`, `loot_supply`, `permissions_api`,
  `recipes_custom`, `research_unlocks`, `settings_factories`, `wire_commands`,
  `worldgen_workers`. Le brief en annonce douze ; la mesure en rend **dix** dans cette base
  (les deux autres ne sont pas identifiés par la mesure — **DEDUIT** : travail non fusionné).
- Aucun module nouveau n'entre dans la liste : les 22 sont un sous-ensemble strict des 32.

**Où le SDK a été lu.** Le `.horizon/` de ce worktree est vide (`.horizon` est ignoré par
git, et un worktree ne copie pas les fichiers ignorés). Les `grep` d'absence de §4 portent
sur `/workspace/port-minecolonies/.horizon/sdk` — le SDK épinglé du dépôt principal, même
`sdk.json` (`api/crates/`). C'est le seul `.horizon/sdk` présent sur la machine ; le chemin
est signalé ici pour que la preuve soit rejouable.

## 2. Les trois entrées de `CABLAGE.md` que la lecture contredit

| # | ce que disait `CABLAGE.md` | ce que l'arbre dit (OBSERVE) |
| ---: | --- | --- |
| 7 | `buildings_api` « site `src/hut.rs:72` (`Hut`) » | `grep -nw 'Building' src/hut.rs` → **0 ligne**. `Surface::new` exige `(&Building, Site, Schematic, Locations)` (`src/buildings_api/surface.rs:137-142`) ; `src/hut.rs` ne porte qu'un `Compound`. Site réel : `src/manager_07/building_requester/requester.rs:274`. |
| 21 | `pathfinding_api` « `Navigator::plan` » / site `src/pathfinding/search.rs:240` | `grep -n 'pub fn ' src/pathfinding_api/navigator.rs` → `new` `:139`, `with_stuck` `:148`, `after_calculation` `:170`, `tick` `:176`. Pas de `plan` ; `admit` est la méthode du trait `:188`, pas un `pub fn`. `search.rs:240` est `pathfinding::plan`, un planificateur statique qui ne lit aucun `Navigator`. |
| 18 | `manager_views` « site `src/wiring.rs:211` (`summary`) » | `summary` est `src/wiring.rs:307` et construit ses lignes par `commands::reply::render` (`:313`) ; `manager_views::ask` est `src/manager_views/wiring.rs:353`, une table de méthodes déclarées. Rien ne s'y raccorde. |

## 3. Le tableau — une ligne par module encore invisible

Colonne 3 = la sortie exacte de la commande pour ce module (une ligne = invisible).
Colonne 5 : `site` + `test` seulement pour `cablable` ; pour `api-manquante`, le symbole
exact cherché dans le SDK et le `fichier:ligne` lu, plus le n° de `DEMANDES_API.md`.

| # | module | entrée publique réelle (`fichier:ligne` + signature lue) | preuve d'invisibilité (commande) | verdict | site d'appel / test — ou API manquante |
| ---: | --- | --- | --- | --- | --- |
| 1 | `advancements_api` | `pub enum Trigger` — `src/advancements_api/trigger.rs:52` | `src/lib.rs:178:pub mod advancements_api;` | `cablable` | site : `src/wire_founding/place.rs:174` — `apply` branche `founding::found` → `Ok(founded)` ; c'est là que `Trigger::StructurePlaced` doit partir. test : `founding_fires_structure_placed` |
| 2 | `ai_work_08` | `pub fn new(trade: AgriTrade) -> AgriAi` — `src/ai_work_08/mod.rs:190` | `src/lib.rs:46:pub mod ai_work_08;` | `cablable` | site : `src/ai/worker.rs:585` — `JobAi::for_job`, `other => return Err(Unported { job: other })` ; les trois métiers n'ont pas de branche. test : `farmer_fisher_florist_are_portable` |
| 3 | `ai_work_11` | `pub fn register(self, machine: &mut Machine<TradeState, Scene>)` — `src/ai_work_11/mod.rs:221` | `src/lib.rs:49:pub mod ai_work_11;` | `cablable` | site : `src/ai/worker.rs:585` — même `for_job`, `other => Err(Unported)`. test : `cook_courier_swineherder_are_portable` |
| 4 | `blueprint_iterators` | `pub fn walk(next: &mut dyn FnMut() -> Advance, skip: &mut dyn FnMut(Pos) -> bool) -> Step` — `src/blueprint_iterators/mod.rs:166` | `src/lib.rs:193:pub mod blueprint_iterators;` | `cablable` | site : `src/ai/builder.rs:541` — `structure_step` reçoit `step_outcome(scene)` ; c'est la cellule à choisir. **DEDUIT** : aucun producteur d'itérateur depuis un blueprint n'existe (`grep -rnF 'blueprint_iterators::' src` → 0 hors dossier), donc l'appel est à écrire, pas seulement à déplacer. test : `builder_walks_every_blueprint_cell` |
| 5 | `building_events_api` | `pub enum Classe` — `src/building_events_api/classe.rs:85` | `src/lib.rs:161:pub mod building_events_api;` | `api-manquante` **#8** | symbole : `SubscriptionId` — `grep -rnF 'SubscriptionId' /workspace/port-minecolonies/.horizon/sdk` → **0 ligne**. Déclaration qui en a besoin : `src/building_events_api/auditeur.rs:55-56` (`POST_RETURNS_NOTHING`) |
| 6 | `building_utils` | `pub enum Availability` — `src/building_utils/resource.rs:71` | `src/lib.rs:180:pub mod building_utils;` | `cablable` | site : `src/ui_window_06/resources.rs:92` — second `enum Availability` aux cinq mêmes variantes dans le même ordre ; à remplacer par le réexport. test : `warehouse_uses_building_utils_availability` |
| 7 | `buildings_api` | `pub fn of(building: &Building, colony: Option<&Colony>) -> Identity` — `src/buildings_api/identity.rs:55` | `src/lib.rs:177:pub mod buildings_api;` | `cablable` | site : `src/manager_07/building_requester/requester.rs:274` — `display_name` lit `building.kind.as_str()` ; `Identity::of(building, colony).display` porte déjà la règle nom/kind. test : `the_display_name_is_the_hut_or_the_unknown_literal` (`:531`, **existant**) |
| 8 | `client_models` | `pub struct Model` — `src/client_models/mod.rs:132` | `src/lib.rs:171:pub mod client_models;` | `hors-perimetre` | rendu client : Java `core/client/model/` (`src/client_models/mod.rs:3`), 95 fichiers. `SPEC.md` absent : `git ls-tree -r --name-only HEAD \| grep -c 'SPEC\.md'` → **0**. |
| 9 | `entity_mobs_api` | `pub struct TypeShape` — `src/entity_mobs_api/typedecl.rs:70` | `src/lib.rs:138:pub mod entity_mobs_api;` | `api-manquante` **#18** | symbole : `GeneralEntityCategory::Monster` — `grep -rnF` dans le SDK → **0 ligne**. Lû : `parts/entity_types.rs:38-45`, l'enum n'a que `Misc` (déclaration lue ; les champs `width`/`height` existent, `:59-71`) |
| 10 | `entity_other` | `pub struct Arrow` — `src/entity_other/arrow.rs:337` | `src/lib.rs:194:pub mod entity_other;` | `api-manquante` **#26** | symbole : `projectile_left_owner` — `grep -rnF` dans le SDK → **0 ligne**. Le besoin est écrit en clair : `src/entity_other/arrow.rs:41` (« l'exclusion du lanceur par `leftOwner` ») |
| 11 | `goal_selector` | `pub struct Table` — `src/goal_selector/table.rs:193` | `src/lib.rs:187:pub mod goal_selector;` | `hors-perimetre` | table de référence (`EntityCitizen.initTasks`). Aucun `register_goals` dans l'arbre hors doc : `src/cavalry/mod.rs:84-86` le dit mesuré — « Aucune IA de but … c'est une tranche qui n'est pas faite ». Aucune entité instanciée, donc aucun site runtime. |
| 12 | `interaction_registry` | `pub struct Registry<V>` — `src/interaction_registry/validators.rs:110` | `src/lib.rs:183:pub mod interaction_registry;` | `cablable` | site : `src/network/citizens.rs:273` — `InteractionResponse` (« le joueur a cliqué la réponse `response_id` ») ; c'est l'entrée du clic à valider. test : `a_click_answer_is_validated_by_the_registry` |
| 13 | `jei_transfer` | `pub struct Window` — `src/jei_transfer/window.rs:184` | `src/lib.rs:146:pub mod jei_transfer;` | `hors-perimetre` | écran client : Java `core/compatibility/jei/transfer/` (`src/jei_transfer/mod.rs:5`). `SPEC.md` absent (même `git ls-tree` → 0). |
| 14 | `manager_views` | `pub fn ask(of: Iface, name: &str) -> Result<&'static Answer, Refusal>` — `src/manager_views/wiring.rs:353` | `src/lib.rs:173:pub mod manager_views;` | `hors-perimetre` | table de correspondance 209 membres → symboles ; aucun consommateur runtime. `src/wiring.rs:307` `summary` passe par `commands::reply::render` (`:313`), pas par `ask`. Correctif de l'entrée #18. |
| 15 | `misc_behaviour` | `pub fn name_component(citizen: &str, job: Option<Job>) -> Line` — `src/misc_behaviour/death_message.rs:279` | `src/lib.rs:197:pub mod misc_behaviour;` | `api-manquante` **#12** | symbole : `damage_type_in_tag` — `grep -rnF` dans le SDK → **0 ligne**. Le besoin est mesuré dans `src/misc_behaviour/MANQUANT.md:30-36` (tags `IS_FALL` / `ALWAYS_MOST_SIGNIFICANT_FALL`) |
| 16 | `network_messages` | `pub static CATALOGUE: [Row; 134]` — `src/network_messages/catalogue.rs:143` | `src/lib.rs:128:pub mod network_messages;` | `api-manquante` **#9** | symbole : `mod_screen_open_with` — `grep -rnF` dans le SDK → **0 ligne**. Le catalogue nomme le trou : `src/network_messages/effects.rs:354-363` |
| 17 | `pathfinding_api` | `pub trait Navigator` — `src/pathfinding_api/navigator.rs:67` (méthode `admit` `:188`) | `src/lib.rs:184:pub mod pathfinding_api;` | `hors-perimetre` | contrat de mod (7 interfaces) ; aucun consommateur runtime : `grep -rnF 'pathfinding_api::' src` hors dossier → **0**. Le moteur voisin (`navigation`) est consommé (`src/path_results/summary.rs:35`) mais ne passe pas par ce contrat. Correctif de l'entrée #21. |
| 18 | `quests_api` | `pub fn repondre(…) -> Result<Reponse, Refus>` — `src/quests_api/reponse.rs:168` | `src/lib.rs:190:pub mod quests_api;` | `cablable` | site : `src/quests/instance.rs:348` — `Instance::advance(next, today, player, template, holdings)` est l'étape que `repondre` doit précéder (résolution de la réponse, livraison, puis avance). test : `dialogue_answer_closes_the_quest` |
| 19 | `recipe_utils` | `pub fn chain_needs_player(tree: &dyn Tree, token: Token) -> bool` — `src/recipe_utils/chain.rs:100` | `src/lib.rs:195:pub mod recipe_utils;` | `hors-perimetre` | aucune chaîne de requêtes à interroger : `src/manager_07/requestmanager.rs:616-617` — « The port has no resolver and no children ». `Tree` n'a aucun implémenteur de production (`grep -rnF 'impl Tree for' src` → 1, `chain.rs:162`, dans les tests du module). |
| 20 | `requestable_api` | `pub enum Kind` — `src/requestable_api/mod.rs:115` (pont `family` `:165`) | `src/lib.rs:168:pub mod requestable_api;` | `hors-perimetre` (re-mesuré le 30/11/2026) | contrat sans consommateur : `impl Resolver for` → **1**, dans les tests (`src/rs_management/resolver.rs:279`) ; `family()` est le côté demandé, pas le type déclaré (`src/requestable_api/mod.rs:147-149`). |
| 21 | `requestsystem_location` | `pub enum Location` — `src/requestsystem_location/address.rs:136` | `src/lib.rs:182:pub mod requestsystem_location;` | `cablable` | site : `src/rs_management/requester.rs:85` — `pub struct Location { pub at, pub dimension }` local, à remplacer par le `Location` partagé. test : `requester_address_uses_requestsystem_location` |
| 22 | `workorders_core` | `pub struct Order` — `src/workorders_core/order.rs:146` | `src/lib.rs:170:pub mod workorders_core;` | `cablable` | site : `src/manager_08/work.rs:424` — `add(colony, building, at, work, target_level, site, journal)` fabrique un `colony::ordre::WorkOrder` sans la moitié `payload` que `Order` porte (`order.rs:146-152`). test : `the_work_manager_adds_an_order_with_its_payload` |

**Comptes** (OBSERVE, recalculés depuis le tableau) : `cablable` **10**, `api-manquante` **5**
(#8, #9, #12, #18, #26), `hors-perimetre` **7**. Total **22**.

**Note (re-mesure du 30/11/2026).** Cabler `requestable_api` manque deux choses : un objet qui porte son
`Kind` — `Request` n'en a aucun (`src/requests/request.rs:130-140`) — et un appelant de `Resolver` en
production — `chain.pick` n'a qu'un appelant, dans un test, `src/requests_factory/progress.rs:555`.

## 4. Les preuves, ligne par ligne

### 4.1 `cablable` — le site a été ouvert

- **1 `advancements_api`** — `sed -n '166,182p' src/wire_founding/place.rs` : `match founding::found(&founding) { Ok(founded) => Placement::founded(founded), … }` (`:174`). C'est la sortie d'événement où `Trigger::StructurePlaced` (`trigger.rs:52`) part. Aucun `player_trigger` hors `advancements_api` : `grep` → 0.
- **2 `ai_work_08`** — `sed -n '585,596p' src/ai/worker.rs` : `pub fn for_job(job: Job) -> Result<JobAi, Unported> { … other => return Err(Unported { job: other }), }`. `AgriAi::new` (`mod.rs:190`) n'a aucune branche. **DEDUIT** : `JobAi` ne porte qu'un `Machine<WorkerState, Scene>` (`:471`) ; l'ajout demande un champ/variant, pas une ligne.
- **3 `ai_work_11`** — même `for_job` (`:585`). `Trade::register` (`mod.rs:221`) prend un `Machine<TradeState, Scene>` propre au module ; même remarque que la ligne 2.
- **4 `blueprint_iterators`** — `sed -n '540,543p' src/ai/builder.rs` : `fn structure_step(scene: &mut Scene, state: WorkerState) -> Option<WorkerState> { let step = step_outcome(scene); …`. **DEDUIT** : `walk` (`mod.rs:166`) n'a aucun appelant (`grep -rnF 'blueprint_iterators::' src` hors dossier → 0) ; le producteur de la cellule manque.
- **6 `building_utils`** — `sed -n '92,99p' src/ui_window_06/resources.rs` : `pub enum Availability { NotNeeded, InDelivery, DontHave, NeedMore, HaveEnough }`, identique à `src/building_utils/resource.rs:71-77`.
- **7 `buildings_api`** — `sed -n '274,278p' src/manager_07/building_requester/requester.rs` : `pub fn display_name(&mut self, colony: Option<&Colony>) -> &str { match self.building(colony) { Ok(building) => building.kind.as_str(), Err(_) => UNKNOWN_NAME, } }`. Le test `the_display_name_is_the_hut_or_the_unknown_literal` existe à `:531`.
- **12 `interaction_registry`** — `sed -n '273,281p' src/network/citizens.rs` : `/// … le joueur a cliqué la réponse `response_id` …` puis `pub struct InteractionResponse { colony_id, dimension, citizen_id, key, response_id }`. Aucun `interaction_registry::` hors dossier (`grep -rnF` → 0).
- **18 `quests_api`** — `sed -n '348,357p' src/quests/instance.rs` : `pub fn advance(&mut self, next: i32, today: i32, player: Option<[i32; 4]>, template: &Template, holdings: &dyn Holdings) -> Result<Advance, Refusal>`. `repondre` (`reponse.rs:168`) résout la réponse **avant** cet `advance` ; aucun appel de `Instance::advance` hors `src/quests/` (les 3 occurrences sont des commentaires de `quests_api`).
- **21 `requestsystem_location`** — `sed -n '85,89p' src/rs_management/requester.rs` : `pub struct Location { pub at: [i32; 3], pub dimension: String }`, doublon exact de `address.rs:136-149`.
- **22 `workorders_core`** — `sed -n '424,434p' src/manager_08/work.rs` : `pub fn add(colony: &mut Colony, building: &str, at: [i32; 3], work: WorkType, target_level: i32, site: &Site<'_>, journal: &mut impl Sink) -> Result<i32, AddRefusal>`. Le module ajoute `payload` (`order.rs:146-152`) que ce `add` ne reçoit pas.

### 4.2 `api-manquante` — le symbole exact, et où il manque

Commandes (toutes rendent **0 ligne**) :

```sh
cd /workspace/port-minecolonies/.horizon/sdk
find . -name '*.rs' -print0 | xargs -0 grep -nF 'SubscriptionId'            # 0
find . -name '*.rs' -print0 | xargs -0 grep -nF 'GeneralEntityCategory::Monster'  # 0
find . -name '*.rs' -print0 | xargs -0 grep -nF 'projectile_left_owner'     # 0
find . -name '*.rs' -print0 | xargs -0 grep -nF 'damage_type_in_tag'        # 0
find . -name '*.rs' -print0 | xargs -0 grep -nF 'mod_screen_open_with'      # 0
```

- **5** : `SubscriptionId` absent ; le module écrit lui-même que le bus n'existe pas (`auditeur.rs:55-56`). DEMANDES **#8**.
- **9** : `GeneralEntityCategory` **existe** (`parts/entity_types.rs:38`) mais n'a qu'un variant, `Misc` (`:44`). La variante `Monster` demandée est absente. DEMANDES **#18**.
- **10** : `projectile_left_owner` absent ; `arrow.rs:41` nomme `leftOwner` comme la règle qu'il ne peut pas lire. DEMANDES **#26**.
- **15** : `damage_type_in_tag` absent ; `MANQUANT.md:31-36` dit les deux tags et le refus. DEMANDES **#12**.
- **16** : `mod_screen_open_with` absent ; `effects.rs:354-363` nomme le refus `mod_screen_open` et la course. DEMANDES **#9**.

### 4.3 `hors-perimetre` — le site n'existe pas dans cet arbre

- **8 `client_models`** : `sed -n '3p' src/client_models/mod.rs` → `Java reference : core/client/model/`. Client. `SPEC.md` absent (0 au `ls-tree`).
- **11 `goal_selector`** : `sed -n '84,86p' src/cavalry/mod.rs` → « **Aucune IA de but** … c'est une tranche qui n'est pas faite ». Aucun `register_goals` hors docs (`grep -rn 'register_goals' src` → 3, tous des commentaires).
- **13 `jei_transfer`** : `sed -n '5p' src/jei_transfer/mod.rs` → `Java reference : core/compatibility/jei/transfer/`. Écran client ; `SPEC.md` absent.
- **14 `manager_views`** : `sed -n '307,314p' src/wiring.rs` → `pub fn summary(…)` puis `commands::reply::render(&fleet, Some(colony), &command)`. `manager_views::ask` n'est appelé nulle part (`grep -rnF 'manager_views::ask' src` hors dossier → 0).
- **17 `pathfinding_api`** : `grep -n 'pub fn ' src/pathfinding_api/navigator.rs` → 4 lignes, aucune n'est `plan`. `find src -name '*.rs' | xargs grep -nF 'pathfinding_api::' | grep -v '^src/pathfinding_api/'` → **0 ligne**. Le moteur voisin, lui, a un consommateur : `src/path_results/summary.rs:35` importe `navigation::{Calculated, Follower}`.
- **19 `recipe_utils`** : `sed -n '616,617p' src/manager_07/requestmanager.rs` → « The port has no resolver and no children ». `impl Tree` n'existe qu'en `chain.rs:162` (test).
- **20 `requestable_api`** : `grep -rn 'impl Resolver for' src` → **1**, `src/rs_management/resolver.rs:279` (`Stub`, « Not a resolver of the mod », `:246`), dans `mod tests` (`:234`) ; `grep -rn 'request_type' src` → `:72` (déclaration de trait), `:280` (le `Stub`), plus `src/requests_factory/kinds.rs:427` (nom de test). Seule référence hors du dossier : `src/lib.rs:168`. `Kind::family` dit elle-même n'être pas le type déclaré (`src/requestable_api/mod.rs:147-149`) ; le test `the_family_of_a_kind_is_the_supertype_table_of_chain` (`:588`) fixe `Type::Deliverable.accepts(famille)`.

## 5. Ce qui n'a pas pu être mesuré

- **Aucune compilation** : pas de `cargo` dans le conteneur, et le ticket l'interdit. Les
  signatures sont lues, pas typées ; les noms de test des lignes `cablable` sont des noms
  **proposés** sauf `the_display_name_is_the_hut_or_the_unknown_literal` (existant, `:531`).
- **Le SDK du worktree est vide** : les `grep` d'absence portent sur le `.horizon/sdk` du
  dépôt principal (§1). Un `sdk.json` différent changerait la réponse ; il n'y en a qu'un.
- **La preuve d'invisibilité compte les commentaires** (la commande est en `-w`, pas en
  code seul). Un module cité uniquement dans la doc d'un autre apparaît donc « visible » ;
  c'est la règle du ticket, et elle est plus stricte que « aucun appel » à la ligne près.
- **`blueprint_iterators`** : le site est réel (`structure_step`) mais le producteur de
  l'itérateur n'existe pas — l'appel est à écrire. C'est le seul `cablable` dont le site
  n'appelle encore rien du module.
- **`recipe_utils`, `manager_views`, `pathfinding_api`, `goal_selector`, `requestable_api`** sont
  classés `hors-perimetre` faute de consommateur runtime dans cet arbre, pas parce que le module
  serait hors du port : la justification est donnée ligne par ligne en §4.3.

## 6. La liste brute de la commande (22 lignes)

```text
src/lib.rs:178:pub mod advancements_api;
src/lib.rs:46:pub mod ai_work_08;
src/lib.rs:49:pub mod ai_work_11;
src/lib.rs:193:pub mod blueprint_iterators;
src/lib.rs:161:pub mod building_events_api;
src/lib.rs:180:pub mod building_utils;
src/lib.rs:177:pub mod buildings_api;
src/lib.rs:171:pub mod client_models;
src/lib.rs:138:pub mod entity_mobs_api;
src/lib.rs:194:pub mod entity_other;
src/lib.rs:187:pub mod goal_selector;
src/lib.rs:183:pub mod interaction_registry;
src/lib.rs:146:pub mod jei_transfer;
src/lib.rs:173:pub mod manager_views;
src/lib.rs:197:pub mod misc_behaviour;
src/lib.rs:128:pub mod network_messages;
src/lib.rs:184:pub mod pathfinding_api;
src/lib.rs:190:pub mod quests_api;
src/lib.rs:195:pub mod recipe_utils;
src/lib.rs:168:pub mod requestable_api;
src/lib.rs:182:pub mod requestsystem_location;
src/lib.rs:170:pub mod workorders_core;
```
