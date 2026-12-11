# CABLAGE2 — les 11 modules du port que personne ne nomme encore en code

Mesure du **11/12/2026** sur `bureau/integration`, commit
`d3f334d37c410696149e601a319d610b499ac21a`
(`git rev-parse bureau/integration` au moment de la mesure ; les comptes du §2 ont été
re-vérifiés sur ce commit : inchangés depuis la base `9cff416c6781` du ticket).
Ce document remplace l'ancienne carte du 29/11/2026 (base `980ac15e`, titre
« les 22 modules… ») : le compte ci-dessous est mesuré, pas recopié.
**OBSERVE** = sortie de commande. **DEDUIT** = jugement dit comme tel.
Aucune compilation : ticket audit, lecture seule hors `src/_audit/`.

## 1. La mesure, et comment les deux comptes se lisent

Commande du ticket (celle de l'ancienne carte), rejouée par module :

```sh
git grep -n -E -e "crate::<mod>\b" bureau/integration -- src | grep -v "src/<mod>/"
```

Recoupement systématique (ancien `CABLAGE.md`, commande en mot entier sur les `.rs`) :

```sh
git grep -n -w -e "<mod>" bureau/integration -- "src/*.rs" "src/**/*.rs" | grep -v "src/<mod>/"
```

- `grep -c '^pub mod ' src/lib.rs` → **165** modules déclarés (OBSERVE).
- La commande `crate::`, passée sur les 165 noms, rend **≤1 ligne pour 26 modules**
  (14 à 0, 12 à 1 ; annexe §4). Le mot entier sur les `.rs` rend **exactement 1 ligne**
  (la `pub mod` de `src/lib.rs`, rien d'autre) pour **11 modules** : ce sont les 11 du
  tableau §2, et ce sont les seuls pour lesquels aucun appel de code n'existe, même par
  chemin court (`<mod>::`, `use <mod>`, homonyme exclu — §4 donne la disposition des 15 autres).
- Le titre d'un ticket fusionné ne prouve rien, seul `git show --stat` juge (OBSERVE) :
  - `f83f1bd7` (fusion T-0155, `pathfinding_api`) : **1 fichier**,
    `src/pathfinding_api/navigator.rs` (+117/−6). Aucun appelant écrit hors du module.
  - `88fa213a` (fusion T-0145, `network_messages`) : **2 fichiers** internes,
    `src/network_messages/catalogue.rs` et `fragments.rs` (+70/−4). Idem.
  C'est pourquoi ces deux modules sont toujours à 0 `crate::` dehors (§2).

**Où le SDK a été lu.** `.horizon` de ce worktree est un lien vers
`/home/zaccou/opencode-server/workspace/port-minecolonies/.horizon` ; les citations
SDK ci-dessous sont relatives à `.horizon/sdk/api/crates/`
(`sdk.json` : build `f1bb66f353cf67f2aa4665293fc75c8d91186fc7`, daté 2026-11-22, lu sur place).

## 2. Le tableau — 11 modules, un compte et un verdict chacun

Colonnes : `crate::` = lignes de la commande du ticket hors dossier (tous fichiers de `src/`) ;
`mot .rs` = lignes du mot entier dans les `.rs` hors dossier (1 = la seule `pub mod` de `src/lib.rs`) ;
verdict ∈ {`client hors SPEC`, `api-manquante`, `cablable`} au sens du ticket T-0175.

| # | module | `crate::` | `mot .rs` | entrée publique (`fichier:ligne`) | verdict | preuve |
| ---: | --- | ---: | ---: | --- | --- | --- |
| 1 | `network_messages` | 0 | 1 (`src/lib.rs:128`) | `CATALOGUE` — `src/network_messages/catalogue.rs:143` | `api-manquante` | `src/network_messages/MANQUANT.md:134` §6 `ScreenData` : pas de `mod_screen_open_with` ; SDK : `host/screens.rs:73` `mod_screen_open(mod_id)` par identifiant seul ; `grep mod_screen_open_with` dans `.horizon/sdk/api/crates` → **0 ligne** |
| 2 | `requestable_api` | 0 | 1 (`src/lib.rs:168`) | `Kind` — `src/requestable_api/mod.rs:137` | `cablable` | site à écrire : `src/requests/request.rs:130` (`pub struct Request`, `new` `:145` sans `kind`) — cf. `src/requestable_api/MANQUANT.md:72` (M-6) et le stub `src/requests_factory/attempt.rs:391` (`is_food`, doc `:380` : « The port's `Request` does not carry its requestable ») ; SDK qui permet : `crates/horizon-core/src/nbt.rs:35` (`pub type Compound`), `:42` (`Tag`) ; raison d'absence : aucun champ `kind`, donc `Deliverable::matches` (`src/requestable_api/mod.rs:425`) n'a rien à lire sur une `Request` réelle |
| 3 | `entity_other` | 0 | 1 (`src/lib.rs:194`) | `Arrow` — `src/entity_other/arrow.rs:337` | `api-manquante` | `src/entity_other/MANQUANT.md:85` M-4 (`leftOwner`) ; SDK : `host/projectiles.rs:106` `projectile_set_owner`, doc `:104` « Does not touch `leftOwner` » ; `grep projectile_left_owner` dans le SDK → **0 ligne** |
| 4 | `client_models` | 0 | 1 (`src/lib.rs:171`) | `Model` — `src/client_models/mod.rs:157` | `client hors SPEC` | doc du module : `src/client_models/mod.rs:3` « Java reference : `core/client/model/` — 95 fichiers » (rendu client) ; `SPEC.md` absent de l'arbre mesuré : `git ls-tree -r --name-only bureau/integration \| grep -c SPEC.md` → **0** (voir §5) |
| 5 | `manager_views` | 0 | 1 (`src/lib.rs:173`) | `ask` — `src/manager_views/wiring.rs:371` | `api-manquante` | `src/manager_views/MANQUANT.md:61` §3 (13 membres qui demandent le monde ou l'entité : « Le port n'a pas de monde », `:70-76`) et `:26` §1 (tirages : hasard donné par l'appelant) ; nuance du même §3 (`:80-83`) : pour la plupart « c'est un câblage », trois capacités SDK nommées (`canPlaceAt`, `onBuildingUpgradeComplete`, `afterBuildingLoad`) |
| 6 | `jei_transfer` | 0 | 1 (`src/lib.rs:146`) | `Window` — `src/jei_transfer/window.rs:186` | `client hors SPEC` | doc du module : `src/jei_transfer/mod.rs:1-5` (« raccordement des recettes à l'écran », Java `core/compatibility/jei/transfer/`) ; `src/jei_transfer/MANQUANT.md:88` §3 : le clic se prend, **l'ouverture** de catégorie n'existe pas côté SDK — écran client |
| 7 | `misc_behaviour` | 0 | 1 (`src/lib.rs:197`) | `name_component` — `src/misc_behaviour/death_message.rs:279` | `api-manquante` | `src/misc_behaviour/MANQUANT.md:11` M-1 (requête de tag de type de dégâts absente, `:26-36`) ; `grep damage_type_in_tag` dans le SDK → **0 ligne** |
| 8 | `recipe_utils` | 0 | 1 (`src/lib.rs:195`) | `create` — `src/recipe_utils/generic.rs:130` | `cablable` | site à écrire : `src/crafting_api/recipes.rs:561` (`pub struct GenericRecipe`, sans champ `restrictions` — `src/recipe_utils/MANQUANT.md:46` §2) et sa conversion `:196` (`RecipeStorage::generic()`, qui ne reçoit ni `CrafterRecipe` ni arbre de recherche) ; SDK qui permet la moitié prédicat : `host/block_states.rs:56` `Host::item_block` (MANQUANT §1 `:20-23`, route table de contenu) ; raison d'absence : `Restricted`/`filter_inputs` n'ont ni champ où ranger les restrictions ni appelant de production — `grep -E '\.generic\(\)'` hors `crafting_api/recipes.rs` → **0 ligne** |
| 9 | `pathfinding_api` | 0 | 1 (`src/lib.rs:184`) | `Navigator` — `src/pathfinding_api/navigator.rs:101` (`Installed::new` `:173`) | `api-manquante` | `src/pathfinding_api/MANQUANT.md:100` §4 : `recalc()` « n'a pas de place dans ce port » (chemin fini remis au moteur) et `:16` §1 : 4 membres d'`IPathJob` sur 7 sans équivalent direct ; la fusion T-0155 (`f83f1bd7`, §1) n'a écrit aucun site hors module |
| 10 | `building_events_api` | 1 | 1 (`src/lib.rs:161`) | `Classe` — `src/building_events_api/classe.rs:85` | `api-manquante` | sa ligne `crate::` dehors est de la prose : `src/manager_04/building_events/MANQUANT.md:255` ; `src/building_events_api/MANQUANT.md:34` §2 (l'`IBuilding` vivant ne peut pas voyager : `ColonieEvent` ne porte qu'une position) et `:14` §1 (aucune source d'aléa/`UUID` dans le SDK) ; `grep SubscriptionId` dans le SDK → **0 ligne** |
| 11 | `entity_mobs_api` | 2 | 1 (`src/lib.rs:138`) | `TypeShape` — `src/entity_mobs_api/typedecl.rs:70` | `api-manquante` | ses 2 lignes `crate::` dehors sont de la prose `.md`, pas du code : `src/api_impl/MANQUANT.md:34`, `src/api_impl/RAPPORT.md:115` ; `src/entity_mobs_api/MANQUANT.md:40` M-2 ; SDK : `parts/entity_types.rs:38-41` `GeneralEntityCategory { Misc }` seul variant déclarable (le `Monster` lisible existe : `world/types.rs:722`) ; `grep GeneralEntityCategory::Monster` dans le SDK → **0 ligne** |

**Comptes** (OBSERVE, recalculés depuis le tableau) : `api-manquante` **7** (lignes 1, 3, 5, 7, 9, 10, 11),
`client hors SPEC` **2** (4, 6), `cablable` **2** (2, 8). Total **11**.
Hors tableau, à dessein : `visitors` (`crate::` = 2 — prose `src/interaction_registry/MANQUANT.md:67`
et code réel `src/tile_entities/slow.rs:49` `use crate::visitors::tavern::…`) est déjà branché (T-0159) ;
le comptage `crate::` (2) et le comptage de code (1 ligne `use`) disent la même chose ici.

## 3. Les preuves, verdict par verdict

### 3.1 `api-manquante` — le paragraphe du MANQUANT et le symbole absent du SDK

Absences mesurées dans `.horizon/sdk/api/crates/` (chacune **0 ligne**) :
`mod_screen_open_with`, `projectile_left_owner`, `damage_type_in_tag`,
`SubscriptionId`, `GeneralEntityCategory::Monster`, `IMateriallyTexturedBlock`.

- **1 `network_messages`** — MANQUANT §6 (`:134`) : `mod_screen_open` n'ouvre que par
  identifiant (`host/screens.rs:73`) ; les données passent par une charge séparée
  (« deux appels au lieu d'un, et une course », `:146-149`).
- **3 `entity_other`** — MANQUANT M-4 (`:85`) : `projectile_set_owner` dit lui-même
  « Does not touch `leftOwner` » (`host/projectiles.rs:104-106`) ; coût mesuré : la flèche
  peut frapper son lanceur (`:100-103`).
- **11 `entity_mobs_api`** — MANQUANT M-2 (`:40`) : `GeneralEntityCategory` n'a que `Misc`
  (`parts/entity_types.rs:38-41`) ; la catégorie survit par le template zombie, pas déclarée (`:50-55`).
- **7 `misc_behaviour`** — MANQUANT M-1 (`:11`) : deux branches de `getDeathMessage`
  (`IS_FALL`, `ALWAYS_MOST_SIGNIFICANT_FALL`) exigent une requête de tag que le SDK n'offre pas (`:26-36`).
- **10 `building_events_api`** — MANQUANT §2 (`:34`) : aucun transport d'`IBuilding` vivant
  (`ColonieEvent` porte une position) ; §1 (`:14`) : aucun aléa pour un `UUID` d'événement.
  Corroboration mesurée le 10/12 : `src/manager_04/building_events/MANQUANT.md:255-282`
  (« le module est un contrat (table), pas un écrivain » ; câbler le contrat dans
  `complete`/`payload` ne ferait « qu'un `assert` creux »).
- **9 `pathfinding_api`** — MANQUANT §4 (`:100`) : `recalc()` sans place (le port remet un
  chemin fini au moteur) ; §1 (`:16`) : `getResult`/`getEntity`/`getActualWorld`/`Callable`
  sans équivalent direct. `Installed` délègue à `navigation::Admission`
  (`src/pathfinding_api/navigator.rs:91`, `:222`), lui-même sans appelant de production
  hors tests (mesuré : `admit(`/`after_calculation(` hors `src/navigation` → tests seuls).
- **5 `manager_views`** — MANQUANT §3 (`:61`) : 13 membres commencent par une question au
  monde que le port ne peut pas poser (`:70-76`) ; §1 (`:26`) : les tirages sont donnés par
  l'appelant, jamais pris. **DEDUIT** (dit comme tel) : `ask` ne rend qu'un symbole
  (`src/manager_views/wiring.rs:371`), et le seul site de texte plausible,
  `src/wiring.rs:338` (`summary`), rend déjà via `commands::reply::render` (`:344`) —
  brancher `ask` là ne produirait aucun texte nouveau. La nuance du §3 (`:80-83`,
  « la plupart = câblage », trois capacités SDK nommées) est recopiée dans le tableau (§2, ligne 5).

### 3.2 `client hors SPEC` — la doc du module, pas l'intuition

- **4 `client_models`** — `src/client_models/mod.rs:3` : Java `core/client/model/`,
  95 fichiers de modèles rendus. Son MANQUANT parle de `render::states::Condition`
  (`src/client_models/MANQUANT.md:13`) : le manque est dans la couche de rendu.
- **6 `jei_transfer`** — `src/jei_transfer/mod.rs:1-5` : raccordement à **l'écran** du
  lecteur de recettes (Java `core/compatibility/jei/transfer/`) ; MANQUANT §3 (`:88`) :
  le clic (`screen_click`, côté client) est pris, l'ouverture de catégorie n'existe pas.

### 3.3 `cablable` — le site, l'API SDK, la raison d'absence

- **2 `requestable_api`** — site : champ `kind` à ajouter sur `Request`
  (`src/requests/request.rs:130`, constructeur `:145`) ; le besoin est écrit par le module
  lui-même (MANQUANT M-6, `src/requestable_api/MANQUANT.md:72`) et la demande côté
  résolveurs existe déjà en stub (`src/requests_factory/attempt.rs:391` `is_food` rend
  `false`, doc `:380`). API SDK : sérialisation par `Compound`/`Tag`
  (`crates/horizon-core/src/nbt.rs:35`, `:42`) — la pièce existe, l'analyseur est à écrire
  dans le port. Raison d'absence : `Request::new` ne prend aucun `kind`, donc
  `Deliverable::matches` (`src/requestable_api/mod.rs:425`) n'a aucune `Request` réelle à lire.
- **8 `recipe_utils`** — site : `GenericRecipe` (`src/crafting_api/recipes.rs:561`) doit
  recevoir le champ `restrictions` (MANQUANT §2, `src/recipe_utils/MANQUANT.md:46`, qui
  dit « ce n'est pas une demande d'API nouvelle »), et la conversion
  `RecipeStorage::generic()` (`src/crafting_api/recipes.rs:196`) doit passer par
  `recipe_utils::create` (`src/recipe_utils/generic.rs:130`) au lieu de
  `GenericRecipe::from_storage` seul. API SDK : `Host::item_block`
  (`host/block_states.rs:56`) pour le prédicat Domum (§1 du MANQUANT, `:20-23`).
  Raison d'absence : `.generic()` n'a **0** appelant de production hors
  `crafting_api/recipes.rs` (grep mesuré), et `generic()` ne reçoit ni le `CrafterRecipe`
  ni l'arbre de recherche que `create` exige (`generic.rs:134-141`).

## 4. Annexe — réconciliation des 26 modules à `crate::` ≤ 1

La commande du ticket, sur les 165 `pub mod`, rend ≤1 ligne pour 26 modules (OBSERVE, §1).
Les 11 du tableau §2 sont ceux sans aucun appel de code. Les 15 autres, et pourquoi ils
n'y sont pas (une ligne chacun, compte `crate::` puis disposition mesurée) :

| module | `crate::` | disposition (mesurée) |
| --- | ---: | --- |
| `cavalry` | 0 | homonyme : `crate::entity_ai::cavalry::stable_machine` (`src/entity_ai/tests.rs:11`) est un autre module ; `src/cavalry/` sans appel de code — hors liste du ticket, verdict non tranché ici |
| `graves` | 0 | homonyme : `pub use graves::{…}` de `src/manager_05/mod.rs:82` vise le sous-module `manager_05::graves` ; `src/graves/` sans appel de code |
| `loops` | 0 | appelé hors `src/` : `horizon-mod.toml:25` `helper = "src/loops/hut_tick.rs"` (boucle native compilée par le lanceur) |
| `widgets` | 0 | aucun `widgets::` de code hors dossier ; le mot est ordinaire (`src/ui/mod.rs:69-70` parle des widgets du SDK) |
| `settings_factories` | 0 | aucun appel de code ; dit invisible par un voisin : `src/permissions_api/explosions.rs:154` |
| `worldgen` | 0 | aucun `worldgen::` de code ; le mot ne désigne que des chemins de tags (`src/generation/constants.rs:102`) |
| `camps` | 1 | appelé en code : `src/entity_mobs/spawn.rs:590` `crate::camps::camp::camp_stats_du_kind(…)` |
| `colony_commands` | 1 | appelé (chemin court) : `src/wiring.rs:58` `use crate::colony_commands;`, `:219` `colony_commands::run(…)` |
| `crafter_recipes` | 1 | homonyme : `pub mod crafter_recipes;` de `src/data_listeners/mod.rs:52` est un fichier `data_listeners/crafter_recipes.rs` distinct ; `src/crafter_recipes/` sans `crafter_recipes::` de code |
| `hire` | 1 | appelé (chemin court) : `src/lib.rs:486` `hire::register_commands(…)`, `:498` `hire::run(…)` |
| `hook_placed` | 1 | appelé en code : `src/lib.rs:889` `use crate::hook_placed::{Outcome, PlacedFacts, StoreFacts, commit, placed}` |
| `items_scrolls` | 1 | doc seule : `src/entity_other/potion.rs:217` (« la même frontière que [`crate::items_scrolls::Effect`] ») ; aucun appel de code |
| `job_views` | 1 | prose seule : `src/manager_views/MANQUANT.md:158` ; aucun appel de code |
| `quests_api` | 1 | appelé en code : `src/manager_09/quests.rs:83` `use crate::quests_api::{Refus, Reponse, Tour, repondre, tenue, verifier_index}` |
| `ui_window_17` | 1 | doc seule : `src/client_gui/mod.rs:6` ; aucun appel de code |

**DEDUIT** (dit comme tel) : sur ces 15, `camps`, `colony_commands`, `hire`, `hook_placed`,
`quests_api` et `loops` ont un site réel et sortent de la liste à juste titre ; les 9 autres
(`cavalry`, `graves`, `widgets`, `settings_factories`, `worldgen`, `crafter_recipes`,
`items_scrolls`, `job_views`, `ui_window_17`) n'ont pas d'appel de code non plus, mais ne
figurent pas dans la liste mesurée du ticket T-0175 — leurs verdicts ne sont pas tranchés
dans ce document, seulement leurs comptes (§5).

## 5. Ce qui n'a pas pu être mesuré

- **`SPEC.md` absent** : `git ls-tree -r --name-only bureau/integration | grep -c 'SPEC\.md'`
  → **0** (OBSERVE). Le verdict `client hors SPEC` est donc prouvé par la doc des modules
  (`src/client_models/mod.rs:3`, `src/jei_transfer/mod.rs:1-5`), pas par une ligne de SPEC
  lue dans l'arbre — il n'y en a pas à lire.
- **Aucune compilation** : ticket audit, lecture seule. Les signatures sont lues, pas
  typées ; aucun `fichier:ligne` ci-dessus n'a été vérifié par `cargo check`.
- **Le SDK du worktree** est un lien vers celui du dépôt principal (§1) : un `sdk.json`
  différent changerait les greps d'absence de §3.1 ; il n'y en a qu'un sur la machine.
- **Les comptes incluent commentaires et prose** pour la commande `crate::` (c'est sa
  définition) ; c'est le recoupement « mot .rs = 1 » (§1) qui établit « aucun appel de code »
  pour les 11 du tableau. Les homonymes (`graves`, `cavalry`, `crafter_recipes`, §4) sont
  le piège symétrique : un nom qui apparaît ne désigne pas toujours ce module-là.
- **`manager_views` (ligne 5)** : le §3 de son MANQUANT (`:80-83`) dit que la plupart de ses
  membres manquants relèvent d'un câblage, pas d'une API — le verdict `api-manquante`
  retient les paragraphes (§1, §3) qui nomment ce qui manque à l'appelant (hasard, monde,
  entité) ; un relecteur peut le reclasser `cablable` sur la foi du `:80-83`, mais le site
  (`src/wiring.rs:338`) ne consomme pas `ask` (§3.1).
