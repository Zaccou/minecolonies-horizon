# Ce qui manque à `api/entity/pathfinding` dans ce port

Mesure de départ : **7 fichiers, 288 lignes** dans
`minecolonies-src/src/main/java/com/minecolonies/api/entity/pathfinding/`.
Cinq contrats sont écrits dans ce module, deux sont déjà portés ailleurs
(`registries::path_navigation`, `pathfinding_proxy`) — le tableau de `mod.rs`
donne la ligne de preuve de chacun.

Ce fichier ne liste que ce qui **n'a pas pu être porté**, avec ce qu'il faudrait
exactement, et l'endroit du port qui devra changer. Rien de ce qui suit n'est
contourné en silence dans le code : chaque point est aussi nommé dans la doc de
l'item concerné.

---

## §1. `IPathJob` : quatre membres sur sept n'ont pas d'équivalent direct

`IPathJob.java:15-34` déclare `getResult`, `getPathingOptions`, `getEntity`,
`getActualWorld`, `getStart` et `Callable<Path>`. Trois sont dans
`job::PathJob` ; les quatre autres :

| Membre | Pourquoi il n'est pas dans le trait | Où c'est répondu |
| --- | --- | --- |
| `getResult()` `:21` | le porteur de résultat est une machine à états à part entière (`path_results/PathResult.java:94-118`), en cours d'écriture par un autre agent ; un trait qui le nommerait lierait ce module à une API en mouvement | `crate::path_results::Progress`, tenu par l'appelant à côté du job |
| `getEntity()` `:29` | Java rend un `Mob` ; un mod wasm tient un handle d'entité, et un trait qui rendrait un type du jeu rendrait chaque règle intestable hors du jeu | l'appelant (`pathfinding_proxy::Body` est la forme du port) |
| `getActualWorld()` `:31` | le module ne lit jamais le monde : il reçoit les quatre réponses qu'il a le droit de demander | paramètre de `PathJob::run` (`crate::pathfinding::WorldView`) |
| `Callable<Path>.call()` `:15` | Java l'exécute sur le fil de pathing et garde un `Future` dans `PathResult` ; la recherche du port est synchrone et rend `Result<Path, Refusal>` | `PathJob::run` |

**Ce que ça coûte.** Un job n'est plus un objet qui *possède* son résultat : le
couple (job, résultat) est à l'appelant. C'est la même séparation que
`navigation::Admission` (« le résultat et les minuteries du blocage sont les
moitiés de l'appelant »). Si un jour `path_results` stabilise son API, la couture
naturelle est un `PathJob::result(&self) -> &crate::path_results::Progress` et un
`WalkJob` qui le détient — pas avant.

**Ce que la mission demandait et que la source ne contient pas.** « cible,
état, refus, annulation » ne sont pas des membres de `IPathJob` : la cible est
`AbstractPathJob.dest` (un champ), l'état et le refus sont `PathResult`
(`:94-118`), l'annulation est `PathResult.cancel` (`:343-352`). Les écrire sur le
trait aurait inventé quatre membres. `WalkJob::target()` existe donc comme
méthode du type concret, pas du contrat.

---

## §2. Les treize autres jobs ne peuvent pas être exécutés

`entity_pathfinding::Job` porte les quatorze classes de `pathjobs/` avec, pour
chacune, son test de but (`Job::is_at_destination`, `job.rs:778-923`) et son
plafond (`Job::ceiling`, `:656-688`). La recherche du port ne connaît **qu'une
seule destination exacte** : `pathfinding::Request.goal: Pos`
(`pathfinding/search.rs:101-110`).

Conséquence : `PathJob::run` ne peut être répondu que pour
`PathJobMoveToLocation` — c'est `job::WalkJob`. Un job à prédicat de but
(`FindTree`, `MoveAway`, `EscapeWater`, `CanSee`…) devrait écrire sa propre
recherche, que le port n'a pas.

**Ce qu'il faudrait.** Un but interrogeable dans `pathfinding::Request`, par
exemple `goal: &dyn Fn(&W, Pos) -> bool` ou un `enum Goal { At(Pos), Reaches(Job) }`,
pour que `Job::is_at_destination` soit ce que la recherche demande au lieu d'être
une valeur que seul un test appelle. Coût estimé : la fin de `Search::run`
(`search.rs:505-560`) et la reconstruction du chemin, qui doit garder le nœud
retenu. **Hors de ce module** : `pathfinding` n'est pas à moi.

Tant que ce n'est pas fait, un mod qui veut un job à prédicat doit rendre son
propre `impl PathJob` avec un `run` qui n'appelle pas `plan_with`.

---

## §3. Deux trous dans `entity_pathfinding` que ce module comble par une constante et un tick

1. **`STARTING_STUCK_LEVEL` n'est pas ré-exporté.** La constante existe
   (`entity_pathfinding/stuck.rs:41`, valeur `-5`,
   `PathingStuckHandler.java:71`) mais `entity_pathfinding/mod.rs:67-69` ne
   l'exporte pas, et `stuck` est un module privé. Or la borne basse du niveau
   fait partie du contrat que `IStuckHandler.getStuckLevel` publie : un appelant
   doit pouvoir la nommer. D'où `pathfinding_api::stuck::STARTING_LEVEL = -5`,
   avec sa source. **Ce qu'il faudrait** : ajouter `STARTING_STUCK_LEVEL` à la
   liste `pub use stuck::{…}` de `entity_pathfinding/mod.rs` et supprimer la
   constante d'ici.
2. **`resetGlobalStuckTimers` n'a pas d'accès public.** Java le déclare public
   (`IStuckHandler.java:17`) et `stop()` l'appelle
   (`MinecoloniesAdvancedPathNavigate.java:1149`) ; le port le garde privé
   (`entity_pathfinding/stuck.rs:539`, `fn reset_global`). Le contrat le rend
   donc par le seul tick qui commence par ce reset — `checkStuck` sans résultat
   (`PathingStuckHandler.java:162-166` → `stuck.rs:334-348`) — et un test prouve
   que les deux états sont identiques. **Ce qu'il faudrait** :
   `pub fn reset_global(&mut self)` sur `entity_pathfinding::StuckHandler` ; la
   méthode du contrat deviendrait une ligne.
3. **`IStuckHandlerEntity` n'existe que comme un `bool`.** Le port lit la
   réponse depuis `Tick::can_be_stuck` (`stuck.rs:86`), ce qui suffit à la
   décision mais ne donne aucun endroit où un mod *déclare* son veto. Le trait
   `stuck::StuckHandlerEntity` (défaut `true`) et `may_be_stuck` sont cette
   déclaration ; le pont vers le `bool` est
   `can_be_stuck: may_be_stuck(entity)`. Rien ne manque côté moteur : c'est une
   commodité d'API, et elle est testée.

---

## §4. `IMinecoloniesNavigator` : `recalc()` n'a pas de place dans ce port

`recalc` (`:35`) ne planifie rien : il marque le résultat courant comme terminé
pour que le tick suivant replanifie (`MinecoloniesAdvancedPathNavigate.java:1155-1170`).
Le contrat du port est un chemin **fini** remis au moteur
(`arismoko/horizon#4443`) : rien ici ne replanifie derrière le dos du moteur, et
le porteur à marquer est `crate::path_results`, pas le navigateur.

`navigator::Navigator` n'a donc pas de `recalc`. **Ce qu'un appelant fait à la
place** : il demande un nouveau job (`admit`) ; le résultat périmé, c'est
`path_results` qui le clôt.

Les trois autres membres absents du trait, et leur maison :

| Membre | Maison |
| --- | --- |
| `getPathResult()` `:42` | `crate::path_results::Progress`, tenu par l'appelant |
| `getOurEntity()` `:56` | l'appelant (`pathfinding_proxy::Body`) |
| `updateNodeReferences()` `:75` | `navigation::follow` : `Path` est immuable (`pathfinding::Path`), c'est le `Follower` qui tient l'index — Java le stocke dans le nœud, le port dans le suiveur |

Si un `invalidate()` générique devient nécessaire, il appartient à
`path_results` (un état « annulé » existe déjà : `Status::Cancelled`).

---

## §5. `IWalkToProxy` : `addToProxyList` n'a de client que dans la tranche refusée

Les onze membres de `IWalkToProxy.java:14-103` sont portés — voir la ligne du
tableau dans `mod.rs` et les preuves dans `RAPPORT.md`. Un seul n'a pas
d'équivalent : `addToProxyList(BlockPos)` (`:71`).

Ses **six** appels dans tout `minecolonies-src` sont dans
`EntityCitizenWalkToProxy` (`:138`, `:144`, `:164`, `:172`, `:212`, `:255`), et
sa seule lecture hors de la classe est `getProxyList().get(0)` (`:222-224`) —
c'est-à-dire la chaîne du mineur, refusée nommément par
`entity_pathfinding/MANQUANT.md` §3 et `pathfinding_proxy/MANQUANT.md` §1. Le
proxy générique ne modifie jamais sa liste après construction :
`pathfinding_proxy::Proxy::new` (`proxy.rs:278`) la fixe, `walk_to` la parcourt.

**Ce qu'il faudrait** pour porter `addToProxyList` : `BuildingMiner`,
`MinerLevel` et `MineNode` (donc les ports `building` et `jobs`), plus une
décision sur ce qu'une liste mutée signifie quand le port reconstruit sa chaîne
à chaque `reset`. Rien à faire avant que le proxy du mineur soit porté.

**Une divergence mineure, à noter** : `getProxyList()` rend une **copie**
(`new ArrayList<>(proxyList)`, `AbstractWalkToProxy.java:148-151`) ; le port rend
une tranche en lecture seule (`Proxy::list`, `proxy.rs:303`). Une tranche ne
peut pas être modifiée par l'appelant, ce qui est l'intention de la copie.

---

## §6. `IPathNavigateRegistry.getInstance()` n'a pas d'équivalent, et c'est voulu

Le registre est porté (`registries/path_navigation.rs`) : `Registry::register`
(`:518`), `Registry::selection` (`:550`), `Registration::{Added, Replaced}`
(`:487`) et `Refusal::{EmptyClass, UnknownClass}` (`:615`).

Deux choses manquent, toutes deux par construction :

1. **`getInstance()` (`:13-16`)** — un singleton global lu par un static. Un mod
   wasm reçoit des valeurs ; il n'y a pas de registre global mutable dans ce
   contrat. Un mod s'enregistre en construisant son `Registry` et en le passant à
   `plan`.
2. **La clé `Predicate<Mob>` (`:18`)** — une closure du moteur ne peut pas
   traverser la frontière wasm : la clé du port est le **nom de la classe** dont
   `getNavigation()` demande (`registries/path_navigation.rs:27-36`). C'est une
   divergence assumée, documentée là-bas, et elle change ce qu'un mod peut
   distinguer (une classe, pas une instance).

**Ce qu'il faudrait** si un mod devait un jour enregistrer sa règle : un point
d'entrée déclaratif au chargement du mod (un `[[native.module]]` ou une entrée
de manifeste), pas un static. Hors périmètre de ce module.
