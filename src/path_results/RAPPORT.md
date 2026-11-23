# RAPPORT — `src/path_results`

Les résultats d'un calcul de chemin, et ce que l'API publique expose d'un chemin.

| Fichier | Lignes | Dont code hors tests | Tests | Sujet |
| --- | --- | --- | --- | --- |
| `mod.rs` | 78 | 8 | — | positionnement, ce qui n'est pas refait, ce qui est refusé |
| `outcome.rs` | 513 | 169 | 11 | trouvé / partiel / impossible, et la raison |
| `summary.rs` | 388 | 96 | 9 | longueur, prochaine étape, arrivée, les nombres du navigateur |
| `payload.rs` | 326 | 115 | 8 | `TreePathResult`, `WaterPathResult` et leurs refus |
| `tests.rs` | 158 | 129 | 5 | les trois fichiers bout à bout, sur une vraie recherche |
| | **1 463** | **517** | **33** | |

Les 1 463 lignes comptent la documentation citée (chaque règle porte son
`fichier.java:ligne`) et les 33 tests ; **le code Rust hors tests fait 517 lignes**,
la fourchette demandée.

## 0. Vérification — faite, et verte

```
$ ssh deb 'cd ~/opencode-server/workspace/port-minecolonies && cargo test -j 2 --lib path_results'
running 33 tests
test result: ok. 33 passed; 0 failed; 0 ignored; 0 measured; 8983 filtered out
```

`port-check path_results` rend `VERT`. Aucun avertissement du compilateur ne cite
`src/path_results`. À la même minute, la suite complète de la caisse (9 015 tests)
avait deux échecs, `colony_commands::grant::tests::…` et
`colony_commands::reply::tests::…` — un autre agent, hors de ce dossier, en
cours d'écriture ; ils ne touchent rien ici.

**Un piège de mesure, pour la prochaine session.** `port-check <filtre>` a rendu
`VERT` deux fois avec `0 passed; 8587 filtered out` : la caisse était en
recompilation par un autre agent et le binaire listé n'était pas le bon. Un vert
avec `0 passed` ne prouve rien ; il faut lire la ligne `running N tests` et voir
`N` égal au nombre de tests du module.

---

## 1. Ce qui existait, et que ce module ne refait pas

| Ce qui existait | Ce que c'est | Ce que j'en fais |
| --- | --- | --- |
| `entity_pathfinding::result::Progress` | la machine à états de `PathResult.java` (calcul, suivi, calculé, complet, annulé) | **réutilisée** ; `Outcome::progress()` en fabrique un, et refuse le cas qu'elle ne peut pas porter |
| `pathfinding::Path` | le chemin fini, ses nœuds, `len`, `start`, `end` | **réutilisée** telle quelle ; `end()` **est** la cible de Java (§2.3) |
| `pathfinding::Refusal` | pourquoi aucune recherche n'a abouti | **réutilisée** comme cas `Impossible`, et `Why::of_refusal` la traduit en raison de partiel |
| `navigation::follow::Follower` | l'index du nœud courant, `current`, `next`, `advance` | **réutilisée** : `Summary::current`/`next` lui posent la question, il n'y a pas de second curseur |
| `navigation::Calculated` | les nombres que `processCompletedCalculationResult` transmet (`:707-729`) | **raccordé** : `Summary::to_calculated()` était le pont manquant entre un résultat et le navigateur |
| `navigation::Admission` | les règles d'admission, la pause, la destination sûre | **raccordée** : `to_calculated()` alimente `after_calculation`, et c'est testé |
| `util_api::pond::PondState` | `VALID`/`SUBOPTIMAL`/`INVALID`, déjà porté avec `check_pond` | **réutilisé** ; aucun second `PondState` dans ce module |
| `entity_pathfinding::Job`, `Options`, `StuckHandler` | les cibles de job, `PathingOptions`, le gestionnaire de blocage | **non touchés** ; voir §4 |

## 2. Ce que le Java m'a appris contre mon premier jet

### 2.1 `Progress` ne peut pas porter un chemin partiel — et c'est prouvé par Java

`Progress::finished` (`entity_pathfinding/result.rs`) prend
`Result<Path, Refusal>` et marque `Reached::Yes` dès que c'est `Ok`. Or Java
produit des chemins `Ok` qui **ne** rejoignent pas leur cible : `search` se
termine par `return finalizePath(bestNode);` (`AbstractPathJob.java:506`) quand
le plafond de nœuds mord (`:373-379`) ou quand la frontière s'épuise (`:352`), et
`pathReachesDestination` reste faux (`:385` n'a jamais été atteint).

La preuve que Java ne se fie pas à son propre champ est à `PathResult.java:294` :
la ligne de debug affiche **`path.canReach()`**, pas `pathReachesDestination`.
Les deux peuvent diverger, et `Progress` ne sait exprimer que l'un des deux.

Je n'ai pas touché au module d'un autre agent. `Outcome` porte les trois cas, et
`Outcome::progress()` renvoie `None` pour un partiel, avec cette explication en
doc. **La correction d'une ligne**, pour qui possède ce fichier : un constructeur
`Progress::partial(path, why, nodes)`, ou un `finished` qui prend un `Reached` au
lieu de le déduire — deux appels existants à adapter (`entity_pathfinding` et
`navigation/admit.rs`).

### 2.2 `WaterPathResult.isEmpty` n'est jamais écrit, dans tout l'arbre Java

Le champ est déclaré (`WaterPathResult.java:30`), lu une fois —
`lastPathResult.isEmpty && !lastPathResult.isCancelled()`
(`EntityAIWorkFisherman.java:413`) — et **assigné nulle part** :
`grep -rn "isEmpty *=" src/main/java` sur les 2 105 fichiers ne rend rien, et
`WaterPathResult` n'a ni sous-classe ni constructeur qui le pose. Il vaut donc
`false` pour tous les résultats qui ont existé, et **la moitié de cette condition
est du code mort** : `WATER_TOO_FAR` ne peut se déclencher que par l'autre moitié
(`pathResult.failedToReachDestination() && lastPathResult == null`).

Le port garde le champ — un appelant le lit — mais il est posé explicitement par
`WaterFound::nothing()` et par rien d'autre, et `WaterFound::water()` refuse
`EmptyWithPond`, la seule combinaison que Java ne pouvait pas produire.

### 2.3 `path.getTarget()` est le dernier nœud, pas la destination demandée — j'avais tort

Mon premier jet en faisait la destination de la requête, donc un `Option` parce
que `walkToTree` passe `dest = null` (`MinecoloniesAdvancedPathNavigate.java:1191`).
Faux : `finalizePath` construit le `Path` avec
`new Path(Arrays.asList(points), new BlockPos(targetNode.x, …), reachesDestination)`
(`AbstractPathJob.java:1271`), donc `getTarget()` est le nœud d'arrivée — celui
qu'on a accepté, ou le meilleur trouvé si le chemin est partiel.

Conséquences dans le port : `Summary::target()` rend `Outcome::end()`, la ligne de
debug est exactement celle de Java, et il n'y a **pas** de champ « destination »
inventé dans le résultat : la destination demandée est
`navigation::Admission::safe_destination()`, une seule valeur pour une seule
question (`MANQUANT.md` §4).

Reste un vrai défaut, mais pas celui que je croyais : `:294` appelle
`path.canReach()` **sans garde**, et `path` peut être `null` quand la recherche a
été interrompue (`AbstractPathJob.java:355-358`) — le bloc de debug lève alors
une NPE, et seulement s'il y a un watcher. `Summary::report()` écrit
`reaches: false path target: none`.

### 2.4 `path_len` est lu sans garde dans le port, avec garde dans Java

`navigation::admit::Calculated` documente `path_len` comme
`pathResult.getPathLength()` (`:709`) et le lit inconditionnellement ; Java
n'appelle `getPathLength()` que sous `hasPath()` (`:707`), et n'utilise la
longueur que dans la branche « a atteint » (`:719-721`).
`Summary::to_calculated()` remplit `0` quand il n'y a pas de chemin et le
documente : la valeur n'est jamais lue, et un `Option` dans une structure `Copy`
construite à chaque tick coûterait plus qu'il ne rapporte. À corriger dans
`admit.rs` le jour où sa branche « non atteint » lira la longueur.

## 3. Ce que le module ajoute, en une phrase par fichier

- **`outcome`** — `Verdict` (trouvé / partiel / impossible), `Why` (plafond de
  nœuds avec ses deux nombres, ou frontière épuisée), `Outcome` (le chemin, la
  raison), `OutcomeDefect` (chemin vide, plafond qui n'a pas mordu) : les deux
  valeurs que Java garantit et qu'un `Outcome` peut contredire.
- **`summary`** — `Summary` : longueur (`getPathLength`), `has_path`,
  `reaches`/`failed` (`:107-118`), `searched` (`:64`), `cost_per_distance`
  (`:59`, `AbstractPathJob.java:1267`), `target` (dernier nœud, `:1271`), `done`
  (vanilla `Path.isDone()`), `current`/`next` (le piège de nom entre vanilla et
  MineColonies, documenté), `report` (la ligne de debug `:291-297`) et
  `to_calculated` (le pont vers `Admission::after_calculation`).
- **`payload`** — `TreeFound` (`TreePathResult.treeLocation`) et `WaterFound`
  (`pond`, `parent`, `pondState`, `isEmpty`), avec `demand()`/`water()` qui
  nomment les charges incohérentes au lieu de les laisser passer.

## 4. Les cinq interfaces de `api/entity/pathfinding` — où chacune vit

| Interface | Ce qu'elle demande | Où c'est porté |
| --- | --- | --- |
| `IPathJob` (`:15-34`) | `getResult`, `getPathingOptions`, `getEntity`, `getActualWorld`, `getStart`, et `Callable<Path>` | éclatée : `entity_pathfinding::Job` (la cible), `Options` (les prix), `pathfinding::plan` (le `call`), le monde/entité/départ fournis par l'appelant (`WorldView`, `Start`) |
| `IMinecoloniesNavigator` (`:14-76`) | `setPathJob`, `recalc`, `getPathResult`, `getSafeDestination`, `setPauseTicks`, `getStuckHandler`, `updateNodeReferences` | `navigation::Admission` pour les six règles d'admission et la destination sûre, `entity_pathfinding::Progress` pour le résultat, `entity_pathfinding::StuckHandler` pour le gestionnaire ; `recalc` n'existe pas (le moteur ne replanifie pas derrière le dos d'un mod, `#4443`) |
| `IStuckHandler` (`:8-25`) | `checkStuck`, `resetGlobalStuckTimers`, `getStuckLevel` | `entity_pathfinding::{StuckHandler, Unstuck}`, `navigation::admit::STUCK_LEVEL` |
| `IDynamicHeuristicNavigator` (`:6-12`) | `getAvgHeuristicModifier` | `navigation::Admission::heuristic()`, valeur initiale `entity_pathfinding::HEURISTIC_MODIFIER` |
| `IStuckHandlerEntity` (`:6-17`) | `canBeStuck`, défaut `true` | **non porté, volontairement** — `MANQUANT.md` §3 |

`IPathNavigateRegistry` (`registry/`) et `IWalkToProxy` (`proxy/`) sont hors
périmètre : le second est déjà `pathfinding_proxy::Proxy`, le premier est une
fabrique de navigateurs par entité, sans navigateur à fabriquer.

## 5. Divergences assumées

1. **Trois cas au lieu de deux booléens** (§2.1), avec `Outcome::defect()` pour
   les valeurs qu'aucune recherche Java ne produirait.
2. **Pas de champ « destination » dans le résultat** (§2.3) : la cible expose le
   dernier nœud comme Java, la destination demandée reste sur le navigateur.
3. **`TreeFound`/`WaterFound` composés, pas hérités** : Java fait
   `TreePathResult extends PathResult` ; en Rust, un type ne s'élargit pas sans
   recopier la machine à états, qui est `Progress`. La composition est aussi ce
   qui donne un sens à `demand()`/`water()` : elles ne valent qu'après
   `Summary::reaches()`.
4. **`cancelled` n'existe pas dans ce module** : c'est un état de `Progress`, pas
   du résultat. Java en a besoin dans `setRandomWater` (`:413`) parce que son
   `isEmpty` et son `isCancelled` vivent sur le même objet ; dans le port, le
   premier est dans `WaterFound`, le second dans `Progress`.

## 6. Ce que je n'ai pas fait

- **Rien hors de `src/path_results`** : ni `lib.rs` (le module y est déjà
  déclaré, ligne 170), ni `Cargo.toml`, ni un autre module. Les deux corrections
  proposées (§2.1, §2.4) appartiennent à `entity_pathfinding/result.rs` et
  `navigation/admit.rs`.
- **Aucun nœud de debug, aucune commande de suivi** : `MANQUANT.md` §2, avec ce
  qui existe déjà dans le SDK (`player(uuid)`, `player_tell`) pour que la
  prochaine session ne cherche pas un trou là où il n'y en a pas.
- **Aucun test d'API publique du SDK** : ce module ne fait aucun appel au
  `Host`, comme `pathfinding`, `entity_pathfinding`, `pathfinding_proxy` et
  `navigation`. C'est ce qui permet de tout vérifier sans jeu ni wasm.
