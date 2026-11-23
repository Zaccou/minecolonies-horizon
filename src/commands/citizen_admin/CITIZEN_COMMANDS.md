# Postes 6, 7 et 8 — administration des citoyens, commandes générales, kill d'animaux

Rapport de portage de `src/commands/citizen_admin/`. **Le Java est la seule source de vérité** : chaque
règle ci-dessous porte son `fichier.java:ligne`, et le code aussi.

> **Relecture de fidélité du 17/11/2026** : `RAPPORT_AUDIT.md`, dans ce dossier. Chaque commande
> citoyen y est re-dérivée du Java puis comparée au Rust ; les divergences corrigées y sont listées
> avec la ligne Java et l'avant/après, et celles qui restent (parce qu'elles sont une décision du port
> ou d'un module voisin) y sont dites. Trois citations fausses ont été corrigées ici aussi :
> `CommandCitizenReload`, qui fait 61 lignes et non 180.

**Résultat mesuré :** `ssh deb '/home/zaccou/bin/port-check citizen_admin'` →
`test result: ok. 67 passed; 0 failed; 0 ignored` puis `port-check: VERT — tu peux terminer.`
(67 tests dans les quatre fichiers du dossier ; les 6 094 autres tests du crate ne sont pas filtrés).
La relecture de fidélité du 17/11/2026 ajoute 2 tests (69 au total) : ce compte-là est à re-mesurer.

Fichiers écrits (tous dans ce dossier) :

| Fichier | Ce qu'il porte |
| --- | --- |
| `mod.rs` | la table des 15 commandes, le parseur, la pipeline `run`, les 12 refus, les 7 effets |
| `target.rs` | résolution de la cible (colonie, citoyen, joueur) et la fiche `Sheet` |
| `reply.rs` | ce que le joueur lit, avec les clés de Java et les clics |
| `animals.rs` | les 6 filtres de `kill` et la raison de retrait |
| `MANQUANT.md` | les 9 manques, chacun avec sa sortie |

---

## 1. Ce qui est porté

### Poste 6 — les commandes de citoyen (`core/commands/citizencommands/`)

| Commande (`/minecolonies …`) | Autorité | Source Java | Rend | Effet |
| --- | --- | --- | --- | --- |
| `citizens info <colonie> <id>` | gérant | `CommandCitizenInfo.java:32`, `:39-150` | 6 à 10 lignes, dans l'ordre exact | aucun |
| `citizens list <colonie> [page]` | gérant | `CommandCitizenList.java:31`, `:59-149` | en-tête, 1 ou 2 lignes par citoyen, pied de page | aucun |
| `citizens kill <colonie> <id>` | gérant + switch | `CommandCitizenKill.java:27`, `:35-70` | 3 lignes | `KillCitizen` |
| `citizens teleport <colonie> <id> <x y z>` | gérant | `CommandCitizenTeleport.java:26`, `:35-65` | rien | `TeleportCitizen` |
| `citizens spawnNew <colonie>` | opérateur | `CommandCitizenSpawnNew.java:23`, `:31-39` | rien (le nom vient de l'hôte) | `SpawnCitizen` |
| `citizens reload <colonie> <id>` | gérant | `CommandCitizenReload.java:21`, `:29-43` | 1 ligne | `ReloadCitizen` |

`spawnNew` porte le nom `getName()` de Java (`:47`), pas `spawn` : un joueur qui tape `spawn` reçoit
un refus nommé, et un test le tient.

### Poste 7 — les commandes générales (`core/commands/generalcommands/`)

| Commande | Autorité | Source Java | Rend | Effet |
| --- | --- | --- | --- | --- |
| `ranks <joueur> [page]` | opérateur | `CommandGetRanks.java:27`, `:58-127` | en-tête, 1 ligne par colonie, pied de page | aucun |
| `backup` | opérateur | `CommandBackup.java:12`, `:20-32` | rien (succès/échec vient de l'hôte) | `Backup` |
| `help` | joueur | `CommandHelp.java:15`, `:27-41` | 4 lignes, 2 liens cliquables | aucun |

### Poste 8 — les kill d'animaux (`core/commands/killcommands/`)

`animals`, `chicken`, `cow`, `monster`, `pig`, `sheep` — tous `IMCOPCommand`, tous le même corps :
compter, retirer, répondre `N entities killed` (`CommandKillAnimal.java:21-35`). **`raider` n'est pas
porté** : il ferme un événement de colonie, que le port n'a pas (`MANQUANT.md` §2).

Ce que le filtre porte, et qui diffère d'un fichier à l'autre :

| Filtre | Sélection | Retrait | Ligne |
| --- | --- | --- | --- |
| `animals` | `forClass(Animal.class)` (`:25`) | `DISCARDED` (`:29`) | hôte |
| `chicken` | `EntityType.CHICKEN` (`CommandKillChicken.java:25`) | `DISCARDED` (`:27`) | type exact |
| `cow` | `EntityType.COW` (`CommandKillCow.java:24`) | `DISCARDED` (`:26`) | type exact |
| `monster` | `forClass(Monster.class)` (`:25`) | `DISCARDED` (`:29`) | hôte |
| `pig` | `EntityType.PIG` (`CommandKillPig.java:24`) | `DISCARDED` (`:26`) | type exact |
| `sheep` | `EntityType.SHEEP` (`CommandKillSheep.java:24`) | **`KILLED`** (`:26`) | type exact |

Le mouton est le seul `KILLED` : c'est une différence de Java, pas une coquille, et
`sheep_alone_is_killed_and_the_six_others_are_discarded` la tient.

---

## 2. La pipeline, et pourquoi l'ordre n'est pas un ordre

`execute` (`mod.rs`) fait cinq étapes numérotées :

1. **l'opérateur avant tout** — `IMCOPCommand.checkPreCondition` (`:20-38`) ne regarde que le niveau
   de permission : `citizens spawnNew 999` tapé par un non-op répond « Must be OP », jamais « colonie
   inconnue ». Un test le tient (`the_operator_clause_runs_before_the_colony_is_resolved`).
2. **la colonie** — `ColonyIdArgument.getColony` (`:103-117`) envoie son message **puis** lève, donc
   une colonie inconnue est toujours dite, même avalée par `IMCColonyOfficerCommand` (`:36-44`).
3. **le rang** — `getRank(sender).isColonyManager()` (`IMCColonyOfficerCommand.java:47`), après la
   colonie.
4. **le switch de config** — `canPlayerUseKillCitizensCommand` lu **dans** `onExecute`, après le rang
   et avant le citoyen (`CommandCitizenKill.java:37-43`), avec l'opérateur qui court-circuite.
5. **le travail** — la cible, puis les lignes.

---

## 3. La résolution de la cible

| Cible | Règle | Refus nommé |
| --- | --- | --- |
| colonie | `ColonyIdArgument` : `@here`, `@mine`, id, uuid, nom (les cinq options du module voisin) | `colony.command.unknown_colony` |
| citoyen | `getCivilian(id)` sur **le roster de cette colonie** (`CitizenManager.java:484-487`) | `citizen.command.unknown_citizen` |
| joueur | cache de profils (insensible à la casse), **puis** présence en ligne (`CommandGetRanks.java:60-75`) | `citizen.command.unknown_player` / `citizen.command.player_offline` |

Deux règles dérivées que le Java lit ailleurs et que le port calcule sur le record :

- **la position de maison** : résidence, sinon taverne **construite** (`niveau > 0`), sinon hôtel de
  ville, sinon centre de la colonie (`CitizenData.java:2126-2149`), testée dans les quatre cas ;
- **« ce bâtiment a-t-il un module de travail »** : `hasModule(WorkerBuildingModule.class)`
  (`CommandCitizenInfo.java:104`). Le port lit le discriminant déjà écrit dans
  `jobs::employment` : les trois modules qui ne sont **pas** des modules de travail ne déclarent aucune
  compétence (`employment.rs:647-651`), donc `has_worker_module` est « au moins un module qui déclare
  des compétences ». Une carrière ou un entrepôt n'affichent donc pas la ligne de métier, comme Java.

---

## 4. Les refus, tous nommés

| Refus | Nom | Source |
| --- | --- | --- |
| colonie inconnue / argument invalide / pas gérant | `colony.command.*` (réutilisé) | `ColonyIdArgument.java:103-117`, `IMCColonyOfficerCommand.java:47` |
| sous-commande absente | `citizen.command.missing_subcommand` | `CommandTree.java:25-29` |
| mot inconnu | `citizen.command.unknown_subcommand` | Brigadier |
| pas opérateur | `citizen.command.not_operator` | `IMCOPCommand.java:33-37` |
| switch de config | `citizen.command.disabled_in_config` | `CommandCitizenKill.java:39-43` |
| pas un joueur (`help`) | `citizen.command.not_a_player` | `CommandHelp.java:29-33` |
| citoyen inconnu | `citizen.command.unknown_citizen` | `CitizenManager.java:484-487` |
| entité non chargée | `citizen.command.citizen_not_loaded` | `CommandCitizenKill.java:55-59` |
| fiche absente (trou de l'appelant) | `citizen.command.no_facts` | — (port) |
| joueur inconnu / hors ligne | `citizen.command.unknown_player` / `player_offline` | `CommandGetRanks.java:61-75` |
| pas de point d'arrivée | `citizen.command.no_arrival_position` | `CitizenManager.java:239-243` + `CommandCitizenSpawnNew.java:34-35` |

---

## 5. Les prémisses fausses de la mission

1. **« colonie pleine » n'est pas un refus de `spawnNew`.** `CommandCitizenSpawnNew.java:34` passe
   `force = true`, et le bloc qui avertit « colonie pleine » est sous `!force`
   (`CitizenManager.java:281-287`) : **un spawn n'est jamais refusé pour cause de capacité**. Le vrai
   trou est l'absence de point d'arrivée : sans hôtel de ville, `spawnOrCreateCivilian` rend `null` et
   Java déréférence ce `null` (`:34-35`). C'est **ce** cas que le port refuse, sous
   `citizen.command.no_arrival_position`.
2. **« citoyen déjà mort » n'existe pas comme état.** `getEntity()` est vide pour un citoyen **mort,
   déchargé ou désenvoyé** — Java ne les distingue pas (`CommandCitizenKill.java:53-59`) et répond
   « Citizen entity not loaded! ». Le port fait pareil et le dit dans le refus.
3. **« une liste de trois citoyens rend les mêmes champs » n'est vrai que si les entités sont
   chargées.** `CommandCitizenList.java:110-115` n'ajoute la ligne de position que si
   `citizen.getEntity()` est présent : un citoyen non chargé n'a **qu'une** ligne. Les deux cas sont
   testés (`a_list_over_three_citizens_renders_the_three_with_javas_fields_in_order`, et la fiche
   absente laisse une seule ligne).
4. **`ranks` n'affiche aucune coordonnée.** `CommandGetRanks.java:30-31` déclare
   `COORDINATES_TEXT` et `COORDINATES_XYZ`… et ne s'en sert **jamais** (`:114` n'imprime que id, nom,
   rang). Imprimer des coordonnées aurait été un ajout, pas un portage.
5. **`citizens info` n'a aucun switch de config.** La clé `minecolonies.config.canplayerusecitizeninfocommand`
   existe encore dans `manual_en_us.json:151-152`, mais `ServerConfiguration.java` ne la déclare plus
   (seul `canPlayerUseKillCitizensCommand` est lu par ce poste, `:156`, défaut **faux**). Une ligne de
   langue orpheline n'est pas une règle.
6. **La ligne « Job: » de Java est un bug, reproduit.** `CommandCitizenInfo.java:108` passe la **clé**
   de traduction (`JobEntry.java:129-135`) comme argument `String`, donc le joueur lit
   `Job: com.minecolonies.job.builder`. Le port reproduit et documente (`MANQUANT.md` §4) : corriger
   ici serait diverger sans le dire.
7. **La ligne des aliments plante quand la liste est vide.** `substring(0, -2)` sur une chaîne de
   longueur 0 (`:139`) lève, `catch (Throwable)` (`IMCCommand.java:73-78`) rend 0, et la ligne n'est
   jamais envoyée. Le port n'émet rien dans ce cas (`MANQUANT.md` §5).
8. **Le crate *a bien* une dépendance `mod_api`.** L'orchestrateur a demandé de ne « pas référencer
   `mod_api` » : c'est une prémisse fausse, et la vérifier vaut mieux que la contourner. `Cargo.toml`
   dépend de `horizon-mod-api`, dont la bibliothèque s'appelle **`mod_api`**
   (`.horizon/sdk/api/crates/horizon-mod-api/Cargo.toml:14-15`, `[lib] name = "mod_api"`), et deux
   modules déjà en place s'en servent : `src/commands/mod.rs:37` (`use mod_api::Text;`) et
   `src/commands/reply.rs:23-24` (`mod_api::text::TextContent`, `mod_api::Text`). La **vraie** erreur
   était autre : `TextContent` est exporté sous `mod_api::text::`, pas à la racine — d'où
   `E0432 unresolved import mod_api::TextContent`. Corrigé en supprimant l'import redondant du module
   de test (le `use` de la ligne 28 le met déjà en portée via `super::*`), pas en changeant de
   représentation de texte.
9. **La phrase de `PLAYER_NOT_FOUND` du module voisin est une paraphrase.** `src/commands/reply.rs:101-104`
   donne à la clé `com.minecolonies.command.playernotfound` l'anglais « There is no player named %s »,
   alors que `manual_en_us.json:470` dit « Player %s could not be found. ». Un *fallback* est ce que le
   joueur lit tant que la clé n'est pas traduite : ce module porte donc **sa propre** copie de la clé
   avec la phrase de Java (`key::PLAYER_NOT_FOUND`) et un test la tient. `reply.rs` n'est pas modifié
   (hors de mon dossier).
10. **Le clic n'est pas impossible.** `src/commands/reply.rs:16-21` affirme que `TextStyle` « has no
   setter » et qu'un mod ne peut ni colorer ni attacher un clic. C'est faux dans le SDK de cet arbre :
   `TextStyle` implémente `Default` (`horizon-mod-vocab/src/text/mod.rs:295-299`) et ses champs sont
   publics, donc `text.style.click = Some(TextClick::RunCommand(..))` est permis. Le module s'en sert
   pour les trois styles que Java pose : le clic `/tp x y z` des positions d'`info`
   (`CommandCitizenInfo.java:158-161`), les boutons or/gras des pages (`:133-140`,
   `CommandGetRanks.java:117-121`) et les liens du `help` (`CommandHelp.java:36-38`). `reply.rs` n'est
   pas modifié (hors de mon dossier) — à corriger par son propriétaire.

---

## 6. Les tests

**`port-check citizen_admin` → `VERT` — `test result: ok. 67 passed; 0 failed`.** Chaque règle et
chaque refus a son test ; les noms ci-dessous sont ceux du binaire.

**`mod.rs` — 30 tests**

| Test | Ce qu'il tient |
| --- | --- |
| `the_tree_lists_every_command_once_and_every_usage_is_registrable` | 15 `SPECS`, 15 usages, chaque usage commence par ses mots |
| `the_arguments_are_read_the_way_the_usages_declare_them` | les 8 formes d'arguments |
| `a_root_alone_or_a_word_no_subcommand_answers_to_is_named` | `MissingSubcommand`, mot inconnu, `spawn`, `raider` |
| `an_argument_that_is_missing_surplus_or_not_of_its_kind_is_refused` | `MissingArgument`, `UnexpectedArgument`, `citizenID ≥ 1`, `startpage ≥ 1`, coordonnée |
| `a_ranks_page_of_zero_is_accepted_because_that_argument_has_no_lower_bound` | `IntegerArgumentType.integer()` sans borne |
| `a_decimal_coordinate_is_floored_the_way_a_block_position_is` | `1.9 → 1`, `-0.5 → -1`, `~` refusé |
| **`a_list_over_three_citizens_renders_the_three_with_javas_fields_in_order`** | **le test qui compte** : en-tête, 3 × (identité + position), pied, dans l'ordre |
| **`a_kill_on_an_unknown_id_is_refused_by_name_not_answered_with_an_empty_list`** | **l'autre moitié** : refus nommé avec les deux nombres, aucun effet |
| `info_answers_with_the_citizens_lines_and_changes_nothing` | les 7 lignes d'`info` dans l'ordre |
| `info_without_a_sheet_names_the_callers_gap_instead_of_inventing_a_position` | `NoFacts` |
| `a_friend_may_not_inspect_a_citizen_and_a_stranger_may_not_even_reach_the_colony` | `NotManager` (Friend, puis Neutral) |
| `an_officer_may_inspect_but_only_an_operator_may_spawn` | gérant vs `IMCOPCommand` |
| `the_operator_clause_runs_before_the_colony_is_resolved` | l'ordre de la pipeline |
| `the_kill_switch_stops_a_manager_unless_he_is_an_operator` | le switch, et l'opérateur qui le court-circuite |
| `kill_orders_the_death_and_prints_the_three_lines_before_it` | `Effect::KillCitizen` + 3 lignes |
| `a_citizen_whose_entity_is_not_loaded_cannot_be_killed` | `CitizenNotLoaded` + aucun effet |
| `teleport_moves_the_citizen_and_says_nothing` | l'effet, et le silence |
| `teleport_from_another_dimension_changes_nothing_and_still_ran` | dimension différente → aucun effet, succès |
| `teleport_refuses_a_citizen_with_no_entity` | `CitizenNotLoaded` |
| `spawn_orders_the_creation_and_only_names_the_citizen_once_the_host_answers` | l'effet + `reply::spawn` |
| `spawn_refuses_a_colony_with_no_arrival_position` | `NoArrivalPosition` |
| `reload_updates_the_entity_and_names_the_id` | `Effect::ReloadCitizen` + ligne |
| `ranks_lists_the_colonies_of_a_player_who_is_online` | les 3 champs de la ligne |
| `ranks_refuses_a_name_nobody_answers_to_and_a_player_who_is_offline` | les deux refus |
| `backup_orders_a_backup_and_leaves_the_line_to_the_host` | `Effect::Backup` + les deux lignes |
| `help_answers_a_player_and_refuses_the_console_by_name` | 4 lignes / `NotAPlayer` |
| `each_kill_sweep_orders_the_removal_of_its_own_filter` | les 6 filtres |
| `a_player_who_is_not_an_operator_cannot_sweep_the_level` | `NotOperator` |
| `every_refusal_has_its_own_namespaced_name` | les 12 refus, tous nommés et sans effet |
| `a_session_files_a_sheet_under_the_citizen_it_carries` | la fiche mal rangée n'est pas lue |

**`target.rs` — 13 tests** : `a_citizen_is_found_by_id_in_the_named_colony`,
`an_id_no_citizen_carries_is_refused_with_both_numbers`, `a_citizen_of_the_colony_next_door_is_not_found_here`,
`a_colony_reference_resolves_to_the_record_and_says_what_it_did_not_find`,
`a_name_resolves_case_insensitively_and_an_unknown_one_is_named`,
`a_known_player_who_is_offline_is_a_second_refusal`,
`the_home_falls_back_to_the_tavern_then_the_town_hall_then_the_centre`,
`an_unbuilt_tavern_does_not_take_the_home_over_the_town_hall`,
`the_work_hut_is_read_from_the_record_and_a_worker_module_is_needed_for_the_job_line`,
`a_work_position_that_no_building_holds_names_no_hut`, `a_fresh_sheet_has_no_entity_no_job_and_no_food`,
`a_sheet_built_with_its_facts_carries_all_of_them`, `a_stranger_resolving_a_colony_does_not_pick_a_rank`.

**`reply.rs` — 19 tests** : les 6 sur `info` (ordre, non chargé, sans métier, activité, aliments pleins
et vides, clic des positions), les 4 sur `list` (trois citoyens, pagination à neuf, clic de ligne,
boutons or/gras), les 3 lignes de `kill`, les 4 sur `ranks` (champs, Neutral filtré, pagination à dix
avec `max(1, …)`), `help` et ses liens, les deux réponses de `backup`, `spawn`/`reload`, les 12 refus
(texte + espace de noms), et les deux espaces de `ID:  %d  Name:  %s`.

**`animals.rs` — 5 tests** : les 6 mots, sélection par type exact, `None` pour une classe, le mouton
`KILLED` seul, la ligne de compte.

---

## 7. Ce qui n'est pas porté, et pourquoi

Voir `MANQUANT.md`, en détail. Résumé :

| Écarté | Pourquoi |
| --- | --- |
| `kill raider` | il ferme un événement de colonie (`CommandKillRaider.java:36-41`) : pas d'`EventManager` |
| `citizens modify` | créatif exigé (`:107-119`), grammaire à 5 littéraux, et la saturation n'est pas sur le roster de la colonie |
| `citizens track`, `trackType` | suivi client et état statique partagé : aucune règle de données |
| `citizens triggerWalkTo` | dépend de l'IA de citoyen, qui n'existe pas |
| `kill animals` / `monster` côté données | pas de table des classes d'entités : `selects` rend `None`, l'hôte décide |
| ligne d'activité d'`info` | aucune IA de citoyen : `Sheet::activity` n'a pas de source |
| drapeau de diffusion (`sendSuccess(…, true)`) | une réponse de mod va au demandeur ; pas de portée d'affichage |
