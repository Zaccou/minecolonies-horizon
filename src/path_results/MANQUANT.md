# MANQUANT — `src/path_results`

Ce que ce module voudrait faire et que le SDK ne permet pas — **ou n'aide pas à
faire**. Chaque entrée dit **ce que je voulais faire** (avec la ligne Java), **ce
que le SDK offre réellement** (avec la déclaration), **ce que j'ai fait à la
place**, et **ce que ça coûte**.

Déclarations citées : `.horizon/sdk/api/crates/horizon-mod-vocab/src/host/`, SDK
épinglé `4dc6455d` (`Cargo.toml`). Le module n'importe pas `mod_api` du tout : il
rend des valeurs, l'appelant écrit.

**Ce qui existe et dont ce module n'a donc pas besoin** (vérifié, pour ne pas
gonfler cette liste) : `mob_move_to_path` (`mobs.rs:338`) pour faire suivre un
chemin fini, `level_block_state` (`levels.rs:330`) pour lire le monde pendant la
recherche, `player(uuid)` (`players.rs:18`), `player_tell` (`:648`) et
`player_action_bar` (`:652`) pour les watchers de debug — donc **un seul des
quatre points ci-dessous est un vrai trou du SDK** ; les trois autres sont des
renoncements de périmètre ou des limites du port, et je les nomme comme tels.

---

## 1. Le `Future` et l'executor — `PathResult.startJob`, `processCalculationResults`

**Voulu.** `PathResult.startJob(ExecutorService)` (`PathResult.java:215-222`)
soumet le job à un pool de threads et garde le `Future` ; `isCalculatingPath`
(`:316-319`) interroge son `isDone()`, `processCalculationResults` (`:274-309`)
récupère le chemin avec `pathCalculation.get()` et attrape au passage
`InterruptedException | ExecutionException`, et `cancel` (`:343-352`) appelle
`pathCalculation.cancel(true)`. C'est ce qui permet à un citoyen de continuer à
marcher pendant qu'un autre cherche son chemin.

**Ce que le SDK offre.** **Rien, et c'est structurel** : aucune déclaration
`thread`, `spawn`, `async`, `executor` ou `future` dans
`.horizon/sdk/api/crates/horizon-mod-vocab/src/host/` (grep sur les 48 fichiers).
Le mod est **wasm** (`Cargo.toml`, `lib.rs`) : il n'y a pas de thread à
soumettre, et `std` n'en fournit pas sur cette cible.

**Fait à la place.** La recherche tourne dans le hook qui la demande, sur le
thread de l'appelant — c'est déjà le contrat de `crate::pathfinding` (« the
search reads the world through whatever `WorldView` the caller has, on the
caller's thread »). Aucun état « en cours de calcul » n'est inventé :
`Progress::computing()` (`entity_pathfinding`) est vrai tant que l'appelant n'a
pas appelé `Progress::finished`.

**Coût.** Deux choses que Java a gratuitement et que le port n'a pas : un calcul
long bloque le tick du hook qui l'a lancé (une recherche qui touche son plafond
de 8 000 nœuds, pas une marche ordinaire), et `cancel` n'a plus rien à
interrompre — un `plan` va jusqu'au bout ou jusqu'à son plafond. La réponse
honnête est de découper la recherche par paquets de nœuds dans `pathfinding` (un
budget par appel, `Limits` existe déjà), pas de simuler un `Future`.

---

## 2. Les watchers de debug — `addTrackingPlayer`, `checkDebugging`, `syncDebug`

**Voulu.** `PathResult` garde une `List<UUID> debugWatchers` (`:69`), la remplit
depuis `PathfindingUtils.trackByType` et `trackingMap` (`:227-272`, avec le
filtre « le joueur est à moins de 400 blocs en Manhattan », `:242`), demande au
job d'initialiser son buffer de debug (`job.initDebug()`, `:206`, `:267`) et, au
calcul fini, envoie à chaque watcher le message `DebugOutputMessage` qui contient
le chemin (`:291-302`) — plus une ligne de log qui dit `reaches:` et la cible.

**Ce que le SDK offre.** **Tout ce qu'il faut** : `player(uuid) -> Option<PlayerRef>`
(`players.rs:18`) pour retrouver le joueur par son UUID, `player_tell(player,
line)` (`:648`) pour la ligne de chat, `player_action_bar` (`:652`) pour la barre
d'action, et `Text` (`text.rs`) pour composer le message. Ce n'est **pas** un
trou du SDK.

**Fait à la place.** Rien : c'est un **renoncement de périmètre**, dit franchement.
Deux moitiés manqueraient, et aucune n'est dans ce module :
(a) la recherche ne conserve aucun nœud de debug — `pathfinding` jette ses
`records` en sortant, là où `AbstractPathJob` accumule `debugNodes` et
`debugNodesExtra` (`:1495`, `PathJobFindWater.java:110`) ;
(b) il n'y a pas de spectateur : `trackByType` est une `Map<String, UUID>`
statique alimentée par une commande, et rien dans le port n'expose cette
commande.

**Ce qui est fait, et qui sert de fondation.** La ligne que Java envoie est
exactement `Summary::report` (`reaches: <bool> path target: <pos>`,
`PathResult.java:291-297`), et la cible qu'elle imprime est le **dernier nœud** du
chemin (`AbstractPathJob.java:1271`), que le port lit par `Outcome::end()`. Il
manque le buffer et la commande, pas la valeur.

**Coût.** Un joueur qui débogue un citoyen bloqué n'a rien à regarder : il faut
un `MANQUANT` du module `pathfinding` pour les nœuds, puis un hook de commande.
À noter que la ligne Java **crashe** sur un résultat sans chemin :
`path = pathCalculation.get()` peut valoir `null` (`AbstractPathJob.java:355-358`,
recherche interrompue) et `:294` appelle `path.canReach()` sans garde — le port
écrit `reaches: false path target: none`.

---

## 3. `IStuckHandlerEntity.canBeStuck` — une méthode par défaut sans implémenteur

**Voulu.** `IStuckHandlerEntity` (`IStuckHandlerEntity.java:6-17`) est
l'interface qu'implémente une entité pour **interdire** au gestionnaire de blocage
d'agir sur elle : `canBeStuck()` par défaut `true`, et les entités qui répondent
`false` (« je suis en train de faire quelque chose, ne me téléporte pas ») ne sont
jamais jugées bloquées.

**Ce que le SDK offre.** La question ne se pose pas au SDK : c'est une interface
Java à implémenter côté mod. Ce qui manque est **une entité du port qui en ait
besoin**.

**Fait à la place.** Rien, et c'est volontaire.
`crate::entity_pathfinding::StuckHandler` reçoit déjà ses faits de l'appelant
(`stuck::Tick`) et ne décide jamais à la place de l'entité : un appelant qui veut
« ne me juge pas » n'appelle simplement pas `check`. Ajouter un trait
`CanBeStuck` avec un défaut `true` pour zéro implémenteur serait de l'API morte.

**Coût.** Le jour où un métier du port a une action non interruptible (le
constructeur qui pose un bloc, le pêcheur qui ferre), il devra se souvenir de ne
pas appeler le gestionnaire, au lieu de répondre `false` et de laisser le
gestionnaire décider. C'est une règle de discipline, pas une garantie du type.

---

## 4. La destination demandée n'est pas dans le résultat

**Voulu.** `setPathJob(job, dest, speed, safeDestination)`
(`IMinecoloniesNavigator.java:27-30`) reçoit la destination que l'entité veut
atteindre, et Java la garde sur le **navigateur**, pas sur le résultat :
`safeDestinationPos`, lu par `getSafeDestination` (`:49`) et par le gestionnaire
de blocage (`PathingStuckHandler.java:175`).

**Ce que le SDK offre.** Sans objet : ni le SDK ni `PathResult` ne portent cette
valeur. `PathResult` ne garde **que** le chemin, et `path.getTarget()`
(`PathResult.java:294`) est le dernier nœud de ce chemin
(`AbstractPathJob.java:1271`) — pas la destination demandée.

**Fait à la place.** La destination demandée est déjà
`crate::navigation::Admission::safe_destination()`, posée par les règles
d'admission de `setPathJob` (`navigation/admit.rs`), et ce module ne la recopie
pas : `Outcome` porte le chemin, `Summary::target()` rend son dernier nœud. Une
seule valeur pour une seule question.

**Coût.** Pour un job de type « cherche une place » (`walkToTree` passe `dest =
null`, `MinecoloniesAdvancedPathNavigate.java:1191`), il n'y a donc **aucune**
destination dans le résultat — et c'est bien ce que Java fait : la cible d'un
`TreePathResult` est l'arbre dans `treeLocation` (`PathJobFindTree.java:175`),
pas un `dest` qui n'a jamais existé.
