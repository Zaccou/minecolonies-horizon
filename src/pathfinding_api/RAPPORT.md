# Rapport — les contrats de `api/entity/pathfinding` (23/11/2026)

Périmètre : `src/pathfinding_api/` uniquement. Aucun autre fichier touché, aucune
compilation lancée (`AGENTS.md` : les builds passent par `port-check` / les
wrappers `hz-*`, jamais par un agent).

## 1. La mesure, avant et après

Source : `minecolonies-src/src/main/java/com/minecolonies/api/entity/pathfinding/`
— **7 fichiers, 288 lignes** (34 + 76 + 25 + 17 + 12 + 21 + 103), vérifié par
`wc -l`.

État du port **avant** ce travail, mesuré par recherche de nom dans `src/` :

| Interface | Fichiers qui la citent (hors `pathfinding_api`) | Ce qu'on y trouve |
| --- | ---: | --- |
| `IPathJob` | 1 | **rien** — `path_results/RAPPORT.md`, un rapport |
| `IStuckHandler` | 4 | **aucune déclaration** : deux commentaires de code (`path_results/mod.rs:56` cite `IStuckHandlerEntity`, `entity_pathfinding/stuck.rs:85` cite `canBeStuck`) et deux rapports |
| `IMinecoloniesNavigator` | 3 | **rien** — trois documents |
| `IDynamicHeuristicNavigator` | 3 | **aucune déclaration** : `entity_pathfinding/job.rs:703` est un commentaire |
| `IWalkToProxy` | 3 | le portage réel, 10 membres sur 11, dans `pathfinding_proxy` |
| `IPathNavigateRegistry` | 7 | le portage complet, `registries/path_navigation.rs` |

Autrement dit : deux interfaces portées pour de vrai (`IWalkToProxy`,
`IPathNavigateRegistry`), quatre qui n'existaient **que comme citations dans des
rapports**. C'est le trou que ce module remplit.

Après : `src/pathfinding_api/` — 4 fichiers Rust (1 296 lignes, dont ~530 de
tests) + ce rapport + `MANQUANT.md` (171 lignes), **33 tests**. Mesure du code
seul, commentaires et lignes vides exclus : **247 lignes exécutables + 511 lignes
de tests** ; le reste est de la documentation, parce que chaque règle porte sa
ligne Java (convention du dépôt) — le brief visait 400-600 lignes, la matière y
est, la doc l'allonge.

## 2. Ce qui a été écrit, et pourquoi à cet endroit

| Fichier | Contrat | Java | Tests |
| --- | --- | --- | ---: |
| `job.rs` | `PathJob` (trait) + `WalkJob` (le seul job que la recherche du port sait exécuter) | `IPathJob.java:15-34` | 10 |
| `stuck.rs` | `StuckHandler` (3 membres + `is_stuck`) et `StuckHandlerEntity` (défaut `true`), implémentés pour `entity_pathfinding::StuckHandler` | `IStuckHandler.java:8-25`, `IStuckHandlerEntity.java:6-17` | 9 |
| `navigator.rs` | `Navigator` (8 membres + `is_stuck` + `heuristic_modifier`) et `Installed`, qui assemble l'admission et le gestionnaire de blocage | `IMinecoloniesNavigator.java:14-76`, `IDynamicHeuristicNavigator.java:6-12` | 12 |
| `mod.rs` | le tableau des 7 fichiers et des 288 lignes, avec la ligne de preuve de chaque réponse | — | 2 |

**Aucune règle n'est recopiée.** Chaque méthode est une délégation, et les tests
portent sur le **câblage** :

- `job::WalkJob` prend ses prix à `entity_pathfinding::Job::options` (`job.rs:586`)
  et son plafond à `Job::ceiling` (`:656`), puis appelle
  `pathfinding::plan_with` — un test vérifie que le plafond d'un walk-to est le
  couloir **plus la portée** (`708 + 30 = 738`, `PathJobMoveToLocation.java:43`),
  et un autre que le test de but du job (`Job::is_at_destination`) dit oui sur le
  nœud où la recherche s'est arrêtée ;
- `stuck::StuckHandler` est implémenté pour `entity_pathfinding::StuckHandler`
  sans changer un chiffre : les 2400 ticks, les 200 ticks par bloc et l'échelle
  -5..9 restent dans `entity_pathfinding/stuck.rs`, testés là-bas ;
- `navigator::Navigator` délègue à `navigation::Admission` et le seuil « stuck »
  reste `crate::navigation::is_stuck` (un seul endroit) ; `heuristic_modifier`
  garde le `1 +` de `AbstractPathJob.java:203-205`, et un test le compare à
  `HEURISTIC_MODIFIER = 2.0`.

## 3. Les deux renvois, avec leur ligne de preuve

- **`IPathNavigateRegistry` → `src/registries/path_navigation.rs`** :
  `Registry::register` (`:518`, un `put` qui remplace),
  `Registry::selection` (`:550`, ordre inversé comme `PathNavigateRegistry.java:33-37`),
  `Registration::{Added, Replaced}` (`:487`), `Refusal` (`:615`), `plan` (`:599`).
  Rien n'a été réécrit ici : la ligne du tableau de `mod.rs` suffit.
- **`IWalkToProxy` → `src/pathfinding_proxy/` + `entity_pathfinding::proxy_walk`** :
  `Proxy::walk_to` (`proxy.rs:331`), `Proxy::{target, current, list, reset}`
  (`:292-311`), `Proxy::specialised` (`:326`), `Kind::care_about_y`
  (`choose.rs:41`), `specialised` (`choose.rs:304`), `arrive`/`within`
  (`arrival.rs:178-189`), `Waypoints::walk_to`/`reached`/`reset`
  (`waypoint.rs:163-198`). **Un membre n'a pas d'équivalent** :
  `addToProxyList` (`:71`), dont les six appels sont tous dans la chaîne du
  mineur, refusée — `MANQUANT.md` §5 donne les lignes.

## 4. Trois prémisses de la mission que la source contredit

1. **« `IPathJob` expose cible, état, refus, annulation »** — faux. L'interface
   expose `getResult`, `getPathingOptions`, `getEntity`, `getActualWorld`,
   `getStart` et `Callable<Path>` (`IPathJob.java:15-34`). La cible est un champ
   d'implémentation (`AbstractPathJob.dest`), l'état et le refus sont `PathResult`
   (`:94-118`), l'annulation est `PathResult.cancel` (`:343-352`). Les écrire sur
   le trait aurait inventé quatre membres : `PathJob` garde les trois qui
   survivent, et `MANQUANT.md` §1 nomme les quatre autres avec leur maison.
2. **« `getStuckLevel` : 0-9 »** — le Javadoc le dit
   (`IStuckHandler.java:20-23`), le champ commence à **-5**
   (`PathingStuckHandler.java:71`) et les niveaux négatifs sont la phase « saute
   un nœud » (`:337-353`). Le seul seuil que le cœur teste est `>= 3`
   (`MinecoloniesAdvancedPathNavigate.java:1296-1297`). Un test épingle la plage
   réelle et le seuil.
3. **« `IPathNavigateRegistry` refuse doublon et type inconnu »** — faux.
   `registerNewPathNavigate` est un `put` (`PathNavigateRegistry.java:23-29`) : un
   second enregistrement **remplace** le premier, et `getNavigateFor` retombe sur
   `DEFAULT` (`:31-38`) sans refuser. Les refus nommés
   (`Registration::Replaced`, `Refusal::UnknownClass`) sont des ajouts du port,
   pas des règles de Java.

## 5. Trois divergences assumées, toutes dans `MANQUANT.md`

1. `PathJob::run` prend le monde en paramètre : Java le tient dans le job
   (`getActualWorld`). C'est ce qui rend un job testable sur une grille.
2. `StuckHandler::reset_global_stuck_timers` passe par le tick « rien à juger »,
   parce que le reset du port est privé (`entity_pathfinding/stuck.rs:539`). Un
   test prouve que les deux états sont identiques ; la correction propre est un
   `pub fn reset_global` (§3).
3. `STARTING_LEVEL = -5` est réécrit ici parce que `STARTING_STUCK_LEVEL`
   n'est pas exporté par `entity_pathfinding` (§3).

## 6. Ce qui n'a pas été fait, et ce qu'il reste au dessus

- **Aucune compilation** : le module n'est pas vérifié par un `cargo check`.
  À lancer par l'orchestrateur, dans le crate :
  `cargo test --lib pathfinding_api` (attendu : 33 tests, aucun réseau, aucune
  ressource du jeu — le module n'appelle pas l'hôte).
- **`src/path_results` n'est pas importé.** Le résultat de chemin est le sien et
  il est en cours d'écriture ; la seule dépendance du module est
  `pathfinding` + `entity_pathfinding` + `navigation`, tous stables. Un
  `PathJob::result()` pourra se brancher quand `path_results` sera figé (§1).
- **Les treize autres jobs** restent non exécutables : la recherche du port ne
  connaît qu'une destination exacte (`pathfinding/search.rs:101-110`). C'est le
  vrai chantier suivant pour cette API, et il appartient à `pathfinding`
  (`MANQUANT.md` §2).

## 7. Fichiers

```
src/pathfinding_api/mod.rs       161 lignes   2 tests
src/pathfinding_api/job.rs       336 lignes  10 tests
src/pathfinding_api/stuck.rs     364 lignes   9 tests
src/pathfinding_api/navigator.rs 435 lignes  12 tests
src/pathfinding_api/MANQUANT.md  171 lignes
src/pathfinding_api/RAPPORT.md   ce fichier
```
