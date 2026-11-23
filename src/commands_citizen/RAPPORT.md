# Poste « commandes de citoyens » — `src/commands_citizen/`

Portage des dix commandes de `core/commands/citizencommands/` (1 079 lignes de Java) comme **règles
testables** : leur nom, leurs arguments, qui a le droit, ce qu'elles refusent et avec quel message, et
leur effet exact.

---

## 1. Une prémisse fausse, dite avant le reste

La mission annonce « 10 fichiers, 1 079 lignes » à porter. **Six de ces dix fichiers étaient déjà
portés**, le 17/11/2026, dans `src/commands/citizen_admin/` (`mod.rs` 68 Ko, `target.rs` 24 Ko,
`reply.rs` 44 Ko, 69 tests au dernier compte) : `info`, `list`, `kill`, `teleport`, `spawnNew`,
`reload`. Ce dossier est un sous-dossier de `src/commands/` et il est déjà compilé et vert.

Donc je n'ai **pas** re-porté ces six-là : une seconde copie du même Java, c'est la copie qui dérive.
`src/commands_citizen/` est la **porte d'entrée du sous-arbre** et il possède les quatre commandes qui
manquaient :

| Mot | Où il tourne | Java |
| --- | --- | --- |
| `info`, `list`, `kill`, `teleport`, `spawnNew`, `reload` | `commands::citizen_admin` (réutilisé) | 6 fichiers |
| `modify` | `commands_citizen::modify` (**écrit ici**) | `CommandCitizenModify.java` |
| `walk`, `walk stop` | `commands_citizen::track` (**écrit ici**) | `CommandCitizenTriggerWalkTo.java` |
| `trackPath` | `commands_citizen::track` (**écrit ici**) | `CommandCitizenTrack.java` |
| `trackPathType` | `commands_citizen::track` (**écrit ici**) | `CommandTrackType.java` |

Les six mots portés par le voisin ne sont pas laissés dehors : `commands_citizen::parse` les reconnaît,
`Command::Ported` garde les mots **entiers et non analysés**, et `commands_citizen::run` appelle
`citizen_admin::run` avec `["citizens", …]`. Le parseur du voisin reste le seul à lire ces arguments, et
ses refus sortent avec **sa** phrase et **son** usage — deux tests le prouvent (`the_six_ported_commands_quote_the_siblings_own_usage`,
`a_ported_command_answers_with_the_siblings_words`). Les deux tables de usages sont comparées
automatiquement, donc une divergence de `getName()` casse un test.

Buffers vérifiés : `pub mod commands_citizen;` est déjà déclaré (`src/lib.rs:131`) ; je n'ai touché ni
`lib.rs`, ni `Cargo.toml`, ni un autre module, ni `data/`, ni `assets/`.

---

## 2. Ce qui est mesuré

| Fichier | Lignes | dont doc | Tests |
| --- | ---: | ---: | ---: |
| `mod.rs` | 1 432 | 228 | 24 |
| `modify.rs` | 538 | 82 | 13 |
| `track.rs` | 688 | 69 | 17 |
| `reply.rs` | 322 | 70 | 9 |
| `MANQUANT.md` | 195 | — | — |
| **Total code** | **2 980** | **449** | **63** |

Chaque commande porte sa provenance dans un champ **`Spec::source`** (`"CommandCitizenModify.java:91-136"`),
vérifié par un test qui refuse une entrée sans `.java:` ; les constantes (`MAX_SATURATION`,
`WALK_DEADLINE_TICKS`, `WALK_REACH`, `WALK_PAUSE_TICKS`, `DIRECT_SPEED`, `CLEAR`) portent leur ligne
Java en tête de doc.

**Ces chiffres sont plus hauts que la cible de 700-1 000 lignes** : la cible visait dix commandes, j'en
ai écrit quatre qui en portent dix (les six autres sont réutilisées), et chaque règle garde sa ligne
Java au-dessus d'elle et son test en dessous. Si le budget de revue est un vrai plafond, la coupe la
moins coûteuse est `mod.rs` §tests (24 tests, dont 8 sur la délégation) ; je ne l'ai pas faite parce
que ces huit tests sont exactement ceux qui empêchent la dérive avec le voisin.

---

## 3. Les trois autorités, dans l'ordre où Java les lit

| Interface | Ordre | Ligne |
| --- | --- | --- |
| `IMCColonyOfficerCommand` | joueur → colonie → gestionnaire | `IMCColonyOfficerCommand.java:24-47` |
| `IMCOPCommand` | niveau 4, rien d'autre | `IMCOPCommand.java:22-38` |
| aucune (`walk stop`) | aucun contrôle | `CommandCitizenTriggerWalkTo.java:126` |

`officer_gate` implémente le premier : un **non-joueur sans niveau 4** est refusé avant la colonie
(`NotAPlayer`), puis la colonie est résolue (règle du voisin, `target::resolve_colony` — un numéro et
`@here` se résolvent **par dimension**), puis le rang. L'ordre est une règle et il est testé :
un inconnu qui tape `trackPath 999 1` reçoit « colonie 999 inconnue », jamais « pas gestionnaire »
(`an_unknown_colony_is_refused_before_the_rank`).

`modify` ajoute deux étages **dans son corps**, après la précondition :

1. le commutateur `canPlayerUseModifyCitizensCommand` (`:101-105`, faux par défaut), qu'un opérateur
   ignore ;
2. la source : console autorisée, joueur **en créatif** obligatoire, sinon `COMMAND_REQUIRES_CREATIVE`
   (`:107-119`).

Donc un ami qui tape `modify` s'entend dire « pas gestionnaire » et **jamais** « désactivé par la
config » — l'ordre inverse aurait été un piège, et c'est testé aussi.

---

## 4. Les quatre commandes, règle par règle

### `modify <colonie> <citoyen> saturation (=|+|-) <valeur>`

| Règle | Source | Test |
| --- | --- | --- |
| le champ est un **littéral**, l'opération aussi, seule la valeur est un argument | `:57-72` | `a_wrong_field_or_operation_is_a_named_refusal` |
| la valeur est bornée à `[0, 60]` par le type d'argument, donc refusée **au parsing** | `:59`, `ICitizenData.java:30` | `a_value_is_bounded_by_the_argument_type` |
| `=` écrit la valeur **sans écrêtage** (`setSaturation`) | `:61`, `CitizenData.java:1199-1202` | `setting_stores_the_value_without_clamping` |
| `+` ajoute la valeur **absolue**, écrêtée à 60 (`increaseSaturation`) | `:66`, `CitizenData.java:1158-1161` | `increasing_clamps_at_sixty` |
| `-` retranche `abs(valeur × foodModifier)`, plancher 0 (`decreaseSaturation`) | `:71`, `:135`, `CitizenData.java:1164-1171` | `decreasing_multiplies_by_the_food_modifier_and_floors_at_zero` |
| `-` ne fait **rien** sur une colonie inactive | `CitizenData.java:1166` | `decreasing_does_nothing_on_an_inactive_colony` |
| le message nomme le **champ**, pas l'opération (`getNodes().get(5)`) | `:84-86` | `the_modify_line_names_the_field_not_the_operation` |
| citoyen inconnu → `COMMAND_CITIZEN_NOT_FOUND` | `:123-127` | `an_unknown_citizen_and_a_missing_record_are_both_named` |

### `trackPath <colonie> <citoyen>`

| Règle | Source | Test |
| --- | --- | --- |
| **bascule** : suivre le citoyen déjà suivi l'arrête, suivre un **autre** l'écrase | `:66-77` | `track_path_enables_tracking_and_says_so`, `tracking_the_same_citizen_again_disables_it`, `tracking_another_citizen_overwrites_instead_of_stopping` |
| l'arrêt retire l'entrée **et** envoie le `SyncPathMessage` vide | `:69-71` | effet `UntrackCitizen` |
| l'entité doit être chargée | `:57-63` | `track_path_needs_a_loaded_entity` |
| une source sans entité répond 1 **sans rien dire** | `:42-46` | `track_path_from_the_console_answers_nothing` |

### `walk <colonie> <citoyen> <x y z>` et `walk stop`

| Règle | Source | Test |
| --- | --- | --- |
| citoyen **avec** métier → événement AI de 3 min, portée 4, pause 100 ticks | `:74-102` | `a_working_citizen_gets_the_three_minute_event` |
| citoyen **sans** métier → `moveTo(…, 1f)`, et la console y passe | `:104-107` | `an_idle_citizen_gets_a_plain_navigation_move_even_from_the_console` |
| console + citoyen avec métier → Java plante (`UUID.fromString("unknown")`), le port refuse | `:76` | `a_working_citizen_from_the_console_is_refused_instead_of_crashing` |
| une autre dimension → 1, sans message, sans rien faire | `:72` | `walk_in_another_dimension_answers_one_and_does_nothing` |
| `walk stop` n'a **aucune** précondition | `:126` | `walk_stop_needs_no_permission_and_no_colony` |
| `walk stop` depuis la console plante en Java, refusé ici | `:141` | `walk_stop_from_the_console_is_refused_instead_of_crashing` |
| le mot `stop` gagne sur une référence de colonie | `:126-131` | `walk_reads_a_position_or_the_stop_word` |

### `trackPathType <nom de job>`

| Règle | Source | Test |
| --- | --- | --- |
| opérateur seulement | `:15`, `IMCOPCommand.java:22-38` | `track_path_type_refuses_an_unoped_player` |
| niveau 4 sans entité → 1, sans message | `:25-28` | `track_path_type_from_the_console_answers_nothing` |
| `clear` retire **toutes** les clés du joueur | `:31-36` | `track_path_type_clear_says_it_removed_the_players_keys` |
| la comparaison est `equals`, donc `CLEAR` est un nom de classe | `:31` | `track_path_type_is_exact_about_the_word_clear` |
| un seul mot | `StringArgumentType.word()` (`:56`) | `track_path_type_takes_exactly_one_word` |
| les deux messages sont des **littéraux**, pas des clés | `:34`, `:39` | `the_two_track_path_type_lines_are_raw_literals` |

---

## 5. Les messages : les clés de Java, sans paraphrase

`reply.rs` porte quatre clés (`CommandTranslationConstants.java:11-73`) avec l'anglais exact de
`manual_en_us.json`, et `java_double` rétablit un détail visible :

- `COMMAND_CITIZEN_MODIFY_SUCCESS` reçoit la valeur en **chaîne** (`String.valueOf(double)`,
  `CommandCitizenModify.java:62`, `:67`, `:72`) : Java affiche `42.0`, `f64::to_string` afficherait
  `42`. Un test le tient (`java_prints_a_whole_double_with_its_point_zero`).
- `CITIZENTRACK_SUCCESS_ENABLE` / `DISABLE` (`Tracking enabled` / `Tracking disabled`).
- `COMMAND_REQUIRES_CREATIVE`, `COMMAND_REQUIRES_OP` pour les deux préconditions.
- Les deux lignes de `trackPathType` sont des `Component.literal(…)` : le port les écrit en
  `Text::literal`, sans clé — c'est ce que Java fait.

Les refus des six commandes voisines ne sont **pas** réécrits : `citizen_admin::reply::refusal` est
appelé tel quel (`a_ported_refusal_keeps_the_siblings_wording`).

---

## 6. Vérification : l'état réel, tour par tour

**Premier tour.** Je n'avais lancé aucune compilation (consigne de session). L'orchestrateur a compilé :
**le module compile**, et 5 tests sont sortis rouges. Ils sont réparés (§8), toujours sans compilation
de ma part — je ne prétends donc pas avoir vu « test result: ok », je dis ce que l'orchestrateur a
mesuré et ce que j'ai changé.

**Deuxième tour.** Les cinq corrections ont été faites en retournant au Java et au frère, jamais en
réécrivant une attente pour qu'elle passe.

**Commande, à lancer par l'orchestrateur :**

```sh
ssh deb '/home/zaccou/bin/port-check commands_citizen'
```

**Ce qui a été vérifié à la place d'une compilation :** chaque symbole croisé contre les modules
existants (`Actor`, `Fleet`, `Colony`, `Sheet`, `Loaded`, `Job::Builder`, `citizen_admin::*`,
`commands::reply::Msg`), équilibre des accolades/parenthèses/crochets sur les quatre fichiers, zéro
`unwrap()`, zéro API inventée.

---

## 7. Ce que ce rapport ne dit pas

- Il ne dit pas que la fonctionnalité est disponible en jeu : rien n'enregistre ces mots
  (`MANQUANT.md` §10, `wiring.rs:75-99` ne couvre que `/colony`).
- Il ne dit pas que `walk` fait marcher un citoyen : l'AI n'existe pas (`MANQUANT.md` §6).
- Il ne dit pas que le suivi de `trackPath` dessine un chemin : le message client appartient à
  `src/network` (`MANQUANT.md` §7).
- Il ne prétend pas que les neuf manques sont des détails : trois d'entre eux (§3, §4, §6) seraient
  nécessaires à un `walk`/`modify` réellement jouable.

---

## 8. Les cinq tests rouges du premier tour, et pourquoi ils l'étaient

### Cause 1 — un refus qui passe par le frère gardait `Ported(None)` (4 tests)

| Test | Fichier |
| --- | --- |
| `a_ported_command_answers_with_the_siblings_words` | `mod.rs` |
| `a_ported_command_keeps_the_siblings_rank_rule` | `mod.rs` |
| `spawn_new_stays_operator_only` | `mod.rs` |
| `the_kill_switch_is_forwarded_to_the_sibling` | `mod.rs` |

`citizen_admin::run` ne rend jamais d'erreur : il rend une `Answer` dont `success` vaut `false` et dont
**l'effet est son propre `Effect::None`** (`citizen_admin::Answer::refused`, déjà vert et déjà relu).
Mon bras `Command::Ported` enveloppait cet effet tel quel :

```rust
effect: Effect::Ported(answer.effect),   // → Ported(None)
```

alors que `Answer::refused` construit `Effect::None`. Deux formes pour le même fait : un refus n'a rien
changé, ni au monde ni à l'enregistrement. C'est la forme du frère qui est juste ; le correctif s'aligne
sur elle **à un seul endroit** (`ported_effect`), et les effets qui font vraiment quelque chose
(`KillCitizen`, `TeleportCitizen`, …) restent enveloppés — `a_ported_kill_carries_the_siblings_effect`
le vérifie toujours.

### Cause 2 — le test de dimension était faux, pas le code (1 test)

| Test | Fichier |
| --- | --- |
| `walk_in_another_dimension_answers_one_and_does_nothing` | `track.rs` |

Le test demandait un **succès** pour `walk 7 …` tapé depuis le nether, colonie 7 en overworld. Le Java
dit l'inverse, et il le dit en deux endroits qui se complètent :

1. `CommandCitizenTriggerWalkTo.java:72` — `if (context.getSource().getLevel() == entityCitizen.level)`
   : le corps est sauté, la commande rend 1 sans message. C'est bien la règle que le test voulait
   couvrir.
2. Mais avant d'y arriver, `IMCColonyOfficerCommand.checkPreCondition` appelle
   `ColonyIdArgument.getColony` (`:39`), qui résout un **numéro** par
   `getColonyByWorld(colonyId, source.getLevel())` (`ColonyIdArgument.java:107`) et lève
   `COMMAND_COLONY_ID_NOT_FOUND` si la colonie n'est pas dans **ce** monde (`:109-113`) ; la capacité
   lue est celle du monde (`ColonyManager.java:233-243`).

Donc `walk 7 …` depuis le nether est refusé par **l'argument de colonie**, avant `:72`. Les options
« propriétaire » (`@mine`, uuid, nom) passent par `resolveByOwner` (`ColonyIdArgument.java:122-128`) →
`getIColonyByOwner(w, uuid)` → `getColonyByOwner(owner)` côté serveur
(`ColonyManager.java:518-521`), qui ignore le monde : **c'est par là que `:72` est atteignable**.

Le test est donc corrigé (pas l'attente) : il tape `@mine` et vérifie le succès silencieux, puis
vérifie que le même `7` est refusé — les deux moitiés de la même règle Java, dans le même test.
