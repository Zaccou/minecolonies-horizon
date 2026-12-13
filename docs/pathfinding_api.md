# Contrats de pathfinding — census (ex-`pathfinding_api`)

Census recopié du module `src/pathfinding_api/` avant son retrait (T-0370) :
1 407 lignes Rust (+ `MANQUANT.md` 171 lignes, `RAPPORT.md` 134 lignes),
37 `#[test]` (job 10, navigator 16, stuck 9, mod 2), déclaré
`src/lib.rs:183`, verdict « mort par construction »
(`src/_audit/ORPHELINS.md:43`, §11 `:273-296`).

Le module se décrivait lui-même comme le contrat sans l'implémentation :
« Every one of them is an *interface*: no implementation lives in this
package, and the classes behind them are `core/entity/pathfinding/`
(already ported by `entity_pathfinding`, `navigation`, `pathfinding_proxy`
and `registries`) » (ex-`mod.rs:4-9`). Preuve d'orphelin dans le module :
« `grep -rnF 'pathfinding_api::' src` hors ce module ne rend que la
déclaration `src/lib.rs:184` : aucun site d'appel runtime » (ex-`navigator.rs:56-58`,
ticket T-0155 ; ligne renumérotée 183 à la base T-0370). Mesure refaite
pour T-0370 : `pathfinding_api::` hors `src/pathfinding_api/` = 0 (les
14 occurrences sont internes) ; hors dossier ne restent que la déclaration
et des citations en prose d'audit.

Raison de la mort, en deux volets (ORPHELINS §11) : (1) le membre central
`recalc()` « n'a pas de place dans ce port » — le contrat du port est un
chemin fini remis au moteur, rien ne replanifie derrière le dos du moteur
(ex-`MANQUANT.md:100` §4) ; (2) 4 membres sur 7 d'`IPathJob` n'ont aucun
équivalent direct (§2 ci-dessous). Une interface dont les implémentations
sont ailleurs et dont le membre central est explicitement sans objet
n'aura pas d'appelant : il faudrait porter un navigateur persistant, ce
que le port refuse par construction.

Référence Java : `api/entity/pathfinding/` — 7 fichiers, 288 lignes,
toutes des interfaces (ex-`mod.rs:1-9`).

## 1. Ce que le module portait (fichiers et les sept contrats)

| fichier ex- | lignes | contenu |
| --- | ---: | --- |
| `mod.rs` | 161 | tableau `CLASSES` des 7 fichiers (288 lignes Java), `ClassEntry`, 2 tests |
| `job.rs` | 336 | trait `PathJob` + `WalkJob` (`IPathJob`), 10 tests |
| `navigator.rs` | 546 | trait `Navigator` + `Installed` (`IMinecoloniesNavigator`, `IDynamicHeuristicNavigator`), 16 tests |
| `stuck.rs` | 364 | traits `StuckHandler`/`StuckHandlerEntity`, `STARTING_LEVEL`/`LAST_RESORT_LEVEL`, 9 tests |
| `MANQUANT.md` | 171 | §§1-6 : ce qui n'a pas pu être porté, et où |
| `RAPPORT.md` | 134 | mesure avant/après, prémisses contredites, divergences |

Les sept fichiers Java et leur réponse (repris d'ex-`mod.rs:12-20`,
`CLASSES:79-116` ; `CLASS_COUNT = 7`, `CLASS_LINES = 288`) :

| fichier Java | lignes | question | répondu par |
| --- | ---: | --- | --- |
| `IPathJob.java` | 34 | ce qu'un job expose, et la recherche qu'il lance | `job::PathJob` |
| `IMinecoloniesNavigator.java` | 76 | ce job peut-il partir, où va le corps, qui le juge | `navigator::Navigator` |
| `IStuckHandler.java` | 25 | bloqué ?, à quel niveau, oublier | `stuck::StuckHandler` |
| `IStuckHandlerEntity.java` | 17 | le handler peut-il agir sur ce corps | `stuck::StuckHandlerEntity` |
| `IDynamicHeuristicNavigator.java` | 12 | coût du terrain jusqu'ici | `Navigator::avg_heuristic_modifier` |
| `registry/IPathNavigateRegistry.java` | 21 | quel navigateur pour un corps | déjà porté : `registries::path_navigation` |
| `proxy/IWalkToProxy.java` | 103 | par où envoyer le corps, pas à pas | déjà porté : `pathfinding_proxy` |

Cinq contrats écrits ici, deux renvois vers des modules vivants (le test
de la table comptait « five contracts here, two renvois »).

## 2. `IPathJob` → `job::PathJob` + `WalkJob` (ex-`job.rs`)

Java (`IPathJob.java:15-34`) : `Callable<Path>.call()` `:15`, `getResult`
`:21`, `getPathingOptions` `:27`, `getEntity` `:29`, `getActualWorld`
`:31`, `getStart` `:33`. Il n'expose **ni cible, ni état, ni refus, ni
annulation** : la cible est `AbstractPathJob.dest`, l'état/refus/
annulation sont `PathResult` (`:94-118`, `:343-352`, portés par
`path_results`) — les inventer sur le trait aurait été faux (ex-`mod.rs:23-34`).

| Java | ici (ex-`job.rs`) | pourquoi |
| --- | --- | --- |
| `getStart()` `:33` | `PathJob::start()` `:55` | une position, pas d'objet jeu |
| `getPathingOptions()` `:27` | `PathJob::options()` `:59` | `entity_pathfinding::Options`, valeur pour valeur |
| `Callable.call()` `:15` | `PathJob::run(world)` `:67` → `Result<Path, Refusal>` | le monde est un paramètre, la recherche est synchrone (`pathfinding::plan_with`) |
| `getResult()` `:21` | **hors trait** : `path_results::Progress` chez l'appelant | machine à états séparée (MANQUANT §1) |
| `getEntity()` `:29` | **hors trait** : `pathfinding_proxy::Body` chez l'appelant | un mod wasm tient un handle, pas un `Mob` |
| `getActualWorld()` `:31` | **hors trait** : paramètre `WorldView` de `run` | le module ne lit jamais le monde |

`WalkJob` (le seul des 14 jobs que la recherche sait exécuter —
`PathJobMoveToLocation.java:20-179` ; les 13 autres demandent un but
prédicat que `pathfinding::Request.goal: Pos` ne connaît pas, MANQUANT §2) :
champs `start`, `job: entity_pathfinding::Job`, `options`, `ceiling` ;
méthodes `new(start, target, range)` `:89` (plafond = couloir **plus**
portée, `:43`, piège conservé), `with_options` `:105`, `with_ceiling`
`:113`, `job()` `:120`, `ceiling()` `:125`, `request()` `:132`,
`target()` `:139` (méthode du type concret, pas du contrat — `dest` est
un champ Java), plus l'`impl PathJob` (`start`/`options`/`run` `:150-168`).
Prix et plafond délégués à `entity_pathfinding::Job::options`/`::ceiling`,
aucune règle recopiée.

## 3. `IMinecoloniesNavigator` + `IDynamicHeuristicNavigator` → `navigator::Navigator` + `Installed` (ex-`navigator.rs`)

Trait `Navigator` (ex-`navigator.rs:101-158`) — 8 membres + 2 défauts :

| Java (`IMinecoloniesNavigator.java`) | ici | règle chez |
| --- | --- | --- |
| `setPathJob(job,dest,speed,safe)` `:27-30` | `admit(&Demand, &Cells)` | `navigation::Admission::admit` (5 gardes, refus nommés) |
| `setPauseTicks` `:63` | `pause_ticks(ticks)` ; lecture `paused()` | `Admission::pause`, plafond `MAX_PAUSE` |
| `getSafeDestination()` `:49` | `safe_destination()` ; écriture `set_safe_destination(pos)` | `Admission::safe_destination` |
| `getStuckHandler()` `:70` (+ `checkStuck`) | `check_stuck(&Tick)` + `stuck_level()` | `entity_pathfinding::StuckHandler` |
| `stop()` (impl. `:1133-1152`) | `stop()` : vide le but puis reset des timers, pause intacte | `Admission::stop` + reset stuck |
| `getAvgHeuristicModifier()` (`IDynamicHeuristicNavigator:11`) | `avg_heuristic_modifier()` (1 au repos) | `Admission::heuristic` |
| — (défaut) | `is_stuck()` : niveau `>= 3` | `navigation::is_stuck` (`MinecoloniesAdvancedPathNavigate.java:1296-1297`) |
| — (défaut) | `heuristic_modifier()` : `1 + avg` (`AbstractPathJob.java:203-205`, donc 2 frais) | cf. `entity_pathfinding::HEURISTIC_MODIFIER = 2.0` |
| `getPathResult()` `:42` | **absent** : `path_results::Progress` chez l'appelant | MANQUANT §4 |
| `getOurEntity()` `:56` | **absent** : `pathfinding_proxy::Body` chez l'appelant | MANQUANT §4 |
| `recalc()` `:35` | **absent, refusé nommément** | MANQUANT §4, ci-dessous |
| `updateNodeReferences()` `:75` | **absent** : `navigation::follow`, l'index est dans le `Follower` | MANQUANT §4 |

`Installed` (ex-`navigator.rs:163-263`) : la paire Java (navigateur +
handler installé, `:60-61`) sans l'entité ni le résultat : champs
`admission: Admission`, `stuck: entity_pathfinding::StuckHandler` ;
`new()` `:173` (handler `for_a_navigator()` :
`withTakeDamageOnStuck(0.2).withTeleportSteps(6).withTeleportOnFullStuck()`,
`:159`), `with_stuck(stuck)` `:182`, `admission()` `:191`, `stuck()`
`:196`, `after_calculation(&Calculated)` `:204`
(`processCompletedCalculationResult`, `:696-737`), `tick()` `:210`
(horloge de pause), `Default`, et `impl Navigator for Installed`
(`admit`/`pause_ticks`/`paused`/`safe_destination`/`set_safe_destination`/
`check_stuck`/`stuck_level`/`stop`/`avg_heuristic_modifier` `:221-260`).
Aucune règle nouvelle : chaque méthode délègue à `navigation` ou
`entity_pathfinding`, les tests vérifient le câblage, pas l'arithmétique.

**`recalc()` (MANQUANT §4, ex-`MANQUANT.md:100-117`)** : en Java il ne
planifie rien, il marque le résultat courant terminé pour que le tick
suivant replanifie (`MinecoloniesAdvancedPathNavigate.java:1155-1170`).
Le contrat du port est un chemin fini remis au moteur : `Navigator`
n'avait donc pas de `recalc` ; l'appelant demandait un nouveau job
(`admit`), et `path_results` clôt le résultat périmé. C'est la preuve
décisive de l'audit (ORPHELINS §11) : le membre central du navigateur
Java est sans objet dans le port.

**Appelant désigné, jamais branché (ex-`navigator.rs:56-91`, T-0155)** :
le tick citoyen réel (`entity_tick_pre` → `wire_tick::citizen::entity_tick`,
pas `JobAi` via `Saved::job_ai_reporting`, Java `CitizenAI.java:92-104`
tous les 5 ticks) ne pouvait pas construire la demande, faute de position/
destination (`Situation::worker([0,0,0])`), de `Cells`, d'`Installed`
persistant dans `Saved`, et de monde pour `WalkJob::run`. Le branchement
exigeait d'élargir le périmètre à `src/wire_tick/citizen.rs` — hors de ce
module, et les faits manquent toujours côté tick.

## 4. `IStuckHandler` / `IStuckHandlerEntity` → `stuck::StuckHandler` / `::StuckHandlerEntity` (ex-`stuck.rs`)

Constantes : `STARTING_LEVEL = -5` `:65` (`PathingStuckHandler.java:71` —
la Javadoc dit « 0-9 », le champ commence à -5, les rungs négatifs sont
la phase « saute un nœud » `:337-353`) et `LAST_RESORT_LEVEL = 9` `:69`
(`:421-425`, remise `Action::Complete`). `STARTING_LEVEL` dupliquait
`entity_pathfinding::STARTING_STUCK_LEVEL`, non ré-exporté (MANQUANT §3.1 :
la correction propre est un `pub use` dans `entity_pathfinding`, hors
périmètre de ce retrait).

| Java | ici (ex-`stuck.rs`) |
| --- | --- |
| `checkStuck(navigator)` `IStuckHandler:15` | `StuckHandler::check_stuck(&Tick)` `:106` — les 5 lectures Java du navigateur sont les champs de `Tick`, pas un paramètre navigator |
| `resetGlobalStuckTimers()` `:17` | `reset_global_stuck_timers()` `:110`, atteint via le tick `nothing_to_judge()` (le reset du port est privé, `entity_pathfinding/stuck.rs:539`, MANQUANT §3.2) |
| `getStuckLevel()` `:24` | `stuck_level()` `:114`, plage `-5..=9` |
| — (seuil du cœur `:1296-1297`) | `is_stuck()` (défaut) `:118` : `>= 3`, via `navigation::is_stuck` |
| `canBeStuck()` `IStuckHandlerEntity:13-16` | trait `StuckHandlerEntity::can_be_stuck()` (défaut `true`) `:156-161` + pont `may_be_stuck(entity)` `:166` vers `Tick::can_be_stuck` |

Implémenté pour `entity_pathfinding::StuckHandler` (`Ported`) en délégations
d'une ligne `:123-139` : l'échelle -5..9, le délai 100 ticks, le timeout
global 2400 ticks (+200/bloc, règle `>` stricte) et les 3 rungs écrivant
le monde restent dans `entity_pathfinding/stuck.rs` (712 lignes Java portées
là-bas) — jamais recopiés ici.

## 5. Les deux renvois et les dettes conservées

- **`IPathNavigateRegistry` → `registries::path_navigation`** (vivant) :
  `Registry::register` (un `put` qui **remplace**, `PathNavigateRegistry.java:23-29`,
  pas un refus de doublon), `selection` (repli `DEFAULT`), `Registration`,
  `Refusal`, `plan`. Sans équivalent, voulu : `getInstance()` singleton et
  clé `Predicate<Mob>` (MANQUANT §6 — un mod wasm reçoit des valeurs, pas
  de registre global mutable ni de closure moteur).
- **`IWalkToProxy` → `pathfinding_proxy`** (+ `entity_pathfinding::proxy_walk`,
  vivants) : 10 membres sur 11 portés là-bas ; seul absent
  `addToProxyList(BlockPos)` `:71`, dont les 6 appels Java sont dans la
  chaîne du mineur refusée (MANQUANT §5). Divergence mineure conservée :
  Java rend une copie de la liste, le port une tranche en lecture seule.

Dettes écrites dans l'ex-`MANQUANT.md`, conservées ici :

- **§1** 4 membres `IPathJob` sans équivalent direct (§2 ci-dessus) :
  couple (job, résultat) à l'appelant, comme `navigation::Admission`.
- **§2** les 13 autres jobs non exécutables : la recherche ne connaît
  qu'une destination exacte ; il faudrait un but interrogeable dans
  `pathfinding::Request`. Chantier de `pathfinding`, pas de ce module.
- **§3** deux trous d'`entity_pathfinding` que ce module comblait par une
  constante et un tick (§4) ; `IStuckHandlerEntity` n'existait que comme
  `bool` dans `Tick::can_be_stuck` — le trait était la déclaration du veto.
- **§4** `recalc()` sans place (§3) ; si un `invalidate()` générique
  devient nécessaire, il appartient à `path_results` (`Status::Cancelled`).
- **§5-§6** ci-dessus. Le rapport ex-`RAPPORT.md` mesurait avant ce module :
  4 interfaces sur 7 n'existaient que comme citations dans des rapports ;
  c'est ce trou que le contrat remplissait — un contrat, pas un appelant.

## 6. Ce qui reste vivant, et condition de retour

Les règles n'ont jamais vécu ici : `entity_pathfinding` (jobs, échelle de
blocage), `navigation` (`Admission`, `is_stuck`, `follow`), `pathfinding`
(`plan_with`, `WorldView`, `Request`), `path_results` (`Progress`),
`pathfinding_proxy` (`Body`, `Proxy`), `registries::path_navigation` —
tous vivants indépendamment, aucun import de `pathfinding_api` hors de lui.

Le module ne reviendrait que si le tick citoyen porte un jour position,
destination, `Cells`, monde et un `Installed` persistant (§3) **et** si le
port accepte un navigateur qui replanifie — c'est-à-dire exactement les
deux refus qui l'ont tué. À défaut, lire les contrats Java dans ce census
et coder contre les modules vivants ci-dessus.
