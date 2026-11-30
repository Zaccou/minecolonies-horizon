# SCENARIO — état mesuré au 29/11/2026

Base : `2a35406` (`bureau/integration`). Les douze lignes viennent de `SCENARIO.md` du projet
(`/home/zaccou/bureau/projects/port-horizon/SCENARIO.md`, 64 lignes, rédigé le 27/11) : ce fichier
n'est pas dans le dépôt, il est dans le dossier de projet ; le ticket le dit « lu », pas « recopié ».

Méthode : `grep -n` et `sed -n` sur l'arbre fusionné, aucun `cargo` (interdit par le ticket). Le
« filtre » est la sous-chaîne que `cargo test --lib -- <filtre>` sélectionnerait ; chaque nom est
unique dans `src/` (`grep -rn "fn <nom>" src/` rend 1) et son module de test est déclaré
(`#[cfg(test)] mod tests`). Les tests sont nommés, pas exécutés : voir §5.

## §1 — Les sept gestes

| geste | site `fichier:ligne` | test (nom + filtre) | verdict |
|---|---|---|---|
| 1. `/colony info` sans colonie | `src/commands/mod.rs:468` — `Some(reference) => match fleet.resolve(reference, actor)`, refus `Refusal::UnknownColony` (`src/commands/rules.rs:484`) | `commands::rules::tests::the_fleet_resolves_the_five_references_and_names_what_it_cannot` (`src/commands/rules.rs:784`, assert `:799`) ; filtre `commands::rules::tests::the_fleet_resolves` ; forme sans argument : `commands::syntax::tests::a_missing_argument_names_the_argument_and_quotes_its_usage` (`src/commands/syntax.rs:432`) | couvert |
| 2. `/give @s minecolonies:blockhuttownhall` | `src/lib.rs:403` — `let town_hall_item = registrar.item_key(wire_founding::TOWN_HALL_BLOCK);`, sur le bloc de `data/minecolonies/horizon/block/blockhuttownhall.json:1` (l'item de bloc est implicite, `src/wire_founding/mod.rs:93-96`) | aucun : `grep -rn "fn .*item_key" src/` ne rend aucune définition (3 occurrences, aucune n'en est une) ; `src/lib.rs:885` teste la porte de fondation, pas `/give` | branché sans test |
| 3. poser le bloc au sol | `src/wire_founding/place.rs:141` — `pub fn place(facts: &Facts<'_>) -> Placement` ; ligne `Line::Founded` (`:72`), texte `FOUNDED` (`src/wire_founding/messages.rs:119`) | `wire_founding::place::tests::a_town_hall_on_free_ground_founds_the_colony_and_writes_three_things` (`src/wire_founding/place.rs:326`) + `wire_founding::messages::tests::a_silent_placement_says_nothing_and_a_founded_one_names_the_colony` (`src/wire_founding/messages.rs:309`) ; filtre `wire_founding::place::tests::a_town_hall` | couvert |
| 4. `/colony info` | `src/commands/reply.rs:267` — `fn info(fleet: &Fleet, colony: &Colony) -> Vec<Text>`, appelé par `render` (`:229`) depuis `src/wiring.rs:313` | `commands::tests::an_owner_reads_the_summary_of_the_colony_he_stands_in` (`src/commands/mod.rs:629`) + `commands::reply::tests::info_prints_javas_four_lines_then_one_line_per_member` (`src/commands/reply.rs:614`) ; filtre `commands::tests::an_owner_reads` | couvert |
| 5. `/colony list` | `src/commands/reply.rs:298` — `fn list(fleet: &Fleet, page: i32) -> Vec<Text>`, appelé par `render` (`:221`) | `commands::reply::tests::list_shows_nine_colonies_a_page_and_clamps_a_page_that_does_not_exist` (`src/commands/reply.rs:640`) ; filtre `commands::reply::tests::list_shows` | couvert |
| 6. `/mcproto hire <pos>` | `src/hire.rs:133` — `fn hire(host: &mut dyn ServerHost, pos: [i32; 3]) -> Result<i32, Refusal>` (métier écrit avant le record de colonie, `:186-200`) | `hire::tests::a_hire_through_a_linked_hut_appends_the_citizen_to_the_colony` (`src/hire.rs:264`) ; filtre `hire::tests::a_hire_through` | couvert |
| 7. attendre 200 ticks | `src/wire_tick/citizen.rs:624` — `pub fn entity_tick(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>)`, branché par `src/lib.rs:478` (`fn entity_tick_pre`) ; la boucle de colonie `src/wire_tick/mod.rs:239` — `pub fn tick_colony(colony: &mut ColonyTick<'_>, delta: u32) -> Plan` n'a aucun hook (`:8-12`) | `wire_tick::citizen::tests::cent_ticks_en_working_donnent_vingt_tics_d_ia_et_aucun_rebond` (`src/wire_tick/citizen.rs:724`, 100 ticks) + `wire_tick::tests::cinq_cents_ticks_d_une_colonie_active_donnent_la_suite_de_java` (`src/wire_tick/tests.rs:27`, 500 ticks) ; filtre `wire_tick::citizen::tests::cent_ticks` | couvert |

## §2 — Les cinq refus

| geste | site `fichier:ligne` | test (nom + filtre) | verdict |
|---|---|---|---|
| A. seconde mairie près de la première | `src/founding/placement.rs:117` — `return Err(Refusal::PositionTaken { at: site.at });`, rendu `ALREADY_PLACED` (`src/wire_founding/messages.rs:225`) | `founding::placement::tests::a_position_that_already_holds_a_building_is_refused` (`src/founding/placement.rs:291`) + `wire_founding::messages::tests::every_refusal_has_a_line_and_none_of_them_is_silent` (`src/wire_founding/messages.rs:392`) ; filtre `founding::placement::tests::a_position_that` | couvert |
| B. mairie trop près du spawn | `src/founding/found.rs:190` — `return Err(Refusal::TooCloseToSpawn {` | `founding::found::tests::a_place_outside_the_spawn_distances_is_refused` (`src/founding/found.rs:407`, assert `:416`) ; filtre `founding::found::tests::a_place_outside` | couvert |
| C. mairie trop loin du spawn | `src/founding/found.rs:196` — `return Err(Refusal::TooFarFromSpawn {` | même test (`:429`) ; filtre `founding::found::tests::a_place_outside` | couvert |
| D. `/colony delete` par un non-fondateur | `src/commands/rules.rs:235` — `Err(Refusal::NotManager { rank })` ; la spec `Delete` exige `Requirement::Manager` (`src/commands/mod.rs:367`) | `commands::tests::a_friend_is_refused_a_delete_by_a_named_rule_and_nothing_changes` (`src/commands/mod.rs:655`) ; filtre `commands::tests::a_friend_is_refused_a_delete` | couvert |
| E. poser dans un monde sans spawn | `src/wire_founding/place.rs:160` — `return Placement::refused(facts.at, Line::Refused(Refusal::NoSpawn { at: facts.at }));`, texte `NO_SPAWN` (`src/wire_founding/messages.rs:126`) | `wire_founding::place::tests::a_world_that_has_not_chosen_its_spawn_refuses_and_costs_the_block` (`src/wire_founding/place.rs:408`) ; filtre `wire_founding::place::tests::a_world_that` | couvert |

## §3 — Les comptes

| verdict | gestes | refus | lignes de tableau | `grep -c` sur ce fichier |
|---|---|---|---|---|
| couvert | 6 | 5 | 11 | 12 |
| branché sans test | 1 | 0 | 1 | 2 |
| absent | 0 | 0 | 0 | 1 |

Les douze lignes de tableau se recomptent à la main : §1 en a sept, §2 en a cinq. La colonne
`grep -c` ajoute la ligne de ce tableau qui porte le mot : 11 + 1, 1 + 1, 0 + 1.

## §4 — Ce qui doit exister avant de demander le run

1. **Un `.hmod` construit depuis cet arbre.** Celui de `~/partage-mc/` date du **25/11 18:21**,
   41 966 234 o, sha256 `f1af089aa163c38f95cc789b269c81153a9718c56e3a5ea4ae79e24c31633250`, et
   contient **1 001 `.rs`** sur 12 815 fichiers ; l'arbre en porte **1 008** et `src/` a reçu
   **98 commits** depuis le 25/11 (mesuré à `2a35406`, hors cet audit). Le binaire ne prouve donc pas la base `2a35406` : à refaire par
   `cargo horizon-mod build` (`BUILD.md:17`), puis re-sha.
2. **Le geste 2** : aucun test ne prouve que `registrar.item_key(TOWN_HALL_BLOCK)` donne l'item de
   `/give` ; à couvrir par un test d'enregistrement ou par l'étape 2 du run.
3. **Le refus A** : `ALREADY_PLACED` n'est émis que par `founding::placement` (enregistrement d'un
   bâtiment). Le hook de pose (`src/wire_founding/hook.rs:73`, store lu `:82`) fonde et ne lit que le store de la
   mairie posée : une seconde mairie voisine n'est donc pas refusée par ce message — elle fonde, ou
   rend `CREATE_FAILED` (`AlreadyOwns`, `src/lib.rs:885`) quand le store est injecté. À fermer par
   le store monde nommé dans `src/wire_founding/MANQUANT.md`.
4. **La boucle de colonie** : `tick_colony` n'a aucun hook (`src/wire_tick/mod.rs:8-12`) ; le citoyen
   tique par `entity_tick_pre`, la machine d'état de la colonie ne tourne pas en jeu. Câblage à faire.
5. **Monde créatif 26.3, client lancé sur le PC gaming, `.hmod` installé** : actions de Simon
   (pré-requis 1 à 3 de `SCENARIO.md`), non mesurables d'ici.

## §5 — Ce qui n'a pas pu être mesuré, et pourquoi

- **Aucun test exécuté, aucune compilation** : le ticket l'interdit (pas de verrou de build). Les
  quinze noms sont localisés et uniques, leur `#[test]` et leur module vérifiés ; le filtre est donné.
- **Launcher installé, monde 26.3 et sha du `.hmod` dans le jeu de Simon** : `~/.minecraft/saves`
  n'existe pas sur cet hôte et `~/partage-mc/` ne contient que le zip du launcher (27 119 729 o,
  24/11 18:40), les outils et le `.hmod` — le reste est sur le PC gaming, non mesurable sans Simon.
- **Le comportement en jeu** (lignes de chat, 200 ticks, déplacement du citoyen) : demande le run.
- **L'adéquation du `.hmod` à `2a35406`** : son contenu est mesuré (`unzip -l`), pas son commit de
  build ; c'est le nombre de `.rs` et la date qui le déclarent périmé, pas une lecture de manifeste.
- **Le refus A en jeu** : établi par lecture statique du chemin de pose, pas par une exécution.
