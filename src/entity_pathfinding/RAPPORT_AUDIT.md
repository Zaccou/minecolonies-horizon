# Relecture de fidélité — `src/entity_pathfinding` contre le Java

Périmètre : `src/entity_pathfinding/` (10 fichiers Rust + `proxy_walk/`, 7 165 lignes au départ).
Référence : `minecolonies-src/src/main/java/com/minecolonies/core/entity/pathfinding/` (39 fichiers,
10 243 lignes) et `api/entity/pathfinding/` (5 interfaces), plus `api/util/{BlockPosUtil,EntityUtils,
PathingConstants,Pond}.java`.

Aucune compilation lancée (règle de la mission) : l'arbre est rendu à l'orchestrateur, qui compile.

---

## 1. Méthode

Pour chaque règle, dans cet ordre :

1. ouvrir la ligne `fichier.java:ligne` citée par le commentaire Rust, **puis le Java à cette ligne** ;
2. re-dériver la règle depuis le Java seul (borne, ordre de parcours, refus nommé, constante, cas vide,
   valeur de retour) ;
3. comparer le Rust sur ces points précis ;
4. corriger **seulement** là où une ligne Java contredit le Rust, et citer la ligne.

Deux passes de vérification, indépendantes :

- **la lecture** : ~60 règles comparées une par une (tout `end_score`, `modify_cost`, `stopOnNodeLimit`,
  `isAtDestination`, les six règles de `prepareStart`, la cascade de `isPassable`/`canLeaveBlock`/
  `getGroundHeight`, les 14 valeurs de `PathingOptions`, les 12 constantes du `PathingStuckHandler`,
  `walkToBlock`/`getProxy`/`takeTheDirectPath`) ;
- **le script** (`cite_final.py`, décrit en §6) : extrait toutes les citations `Fichier.java:N[-M]` et
  `` `:N` ``, résout les relatives contre le fichier nommé dans le bloc de commentaire, et dit si le
  numéro tombe dans le fichier.

Un test vert ne tranche rien ici : quatre attentes de test étaient fausses au regard du Java et ont été
corrigées (liste et lignes en §7), jamais en réécrivant l'implémentation.

### Prémisses de la mission qui sont fausses

La mission nommait sept fichiers qui **n'existent pas** sous ces noms dans ce dépôt de référence :

| Nommé dans la mission | Fichier réel |
| --- | --- |
| `PathJob.java` | `pathjobs/AbstractPathJob.java` (1 976 l.) + 15 `pathjobs/PathJob*.java` |
| `PathFinding.java` | `Pathfinding.java` (77 l., le pool de threads) — les règles sont dans `AbstractPathJob` |
| `PathResult.java` | `pathresults/PathResult.java` |
| `PathingUtils.java` | `PathfindingUtils.java` |
| `WalkToProxy.java` | `proxy/AbstractWalkToProxy.java` + `proxy/EntityCitizenWalkToProxy.java` + `proxy/GeneralEntityWalkToProxy.java` |
| `core/entity/pathfinding/checks/` | **n'existe pas** : les conditions de passage sont dans `SurfaceType.java`, `PathfindingUtils.java` et `AbstractPathJob.isPassable/canLeaveBlock/getGroundHeight` |
| `MinecoloniesAdvancedPathNavigate.java` sous `api/entity/ai/navigation/` | il est sous `core/entity/pathfinding/navigation/` |

Conséquence pour le port : `proxy_walk/` porte **deux** choses distinctes — la cascade de passage
(`traverse`, `Sort`) **et** la chaîne d'intermédiaires (`waypoint`), qui est le vrai sujet de
`AbstractWalkToProxy`. Les deux sont dans le périmètre et ont été auditées séparément.

Deuxième prémisse fausse : « `src/entity_ai` a déjà eu son audit ». Vérifié : `entity_ai` **n'appelle
jamais** `entity_pathfinding` (aucun import, aucune fonction) — il n'y a donc rien à y signaler.

---

## 2. Tableau de fidélité

Verdicts : **fidèle** (règle et valeurs identiques), **divergent-corrigé** (le Rust divergeait, corrigé
ici), **absent** (règle Java non portée, nommée), **partiel** (portée avec une perte nommée).

| # | Rust | Java | Verdict |
| --- | --- | --- | --- |
| 1 | `job::Job::heuristic_modifier` | `AbstractPathJob.java:155`, `:203-206` (`heuristicMod = 2`), `PathJobRaiderPathing.java:57` | **divergent-corrigé** (valait 1, vaut 2) |
| 2 | `job::Job::heuristic` (14 bras) | `computeHeuristic` de chaque job | fidèle (12 citations de ligne corrigées) |
| 3 | `job::Job::is_at_destination` (14 bras) | `isAtDestination` de chaque job | fidèle, sauf `MoveToLocation` : le « slack » est déduit de la surface du but au lieu de `getGroundHeight(null, dest)` (partiel, nommé) |
| 4 | `job::Job::end_score` | `getEndNodeScore` (`AbstractPathJob:1001-1004` + 7 overrides) | **divergent-corrigé** (signature + 4 bras) |
| 5 | `job::Job::modify_cost` | `modifyCost` (`MoveAway:92-98`, `Pathway:113-125`, `FindWater:126-133`, `Raider:151-175`, `FindTree:194-227`) | **divergent-corrigé** (Raider réécrit, FindTree absent, doublon retiré) |
| 6 | `job::Job::ceiling` + `Job::extra_nodes` + `Job::stop_policy` | `AbstractPathJob:190-193`, `:271-283` ; `PathJobMoveToLocation:43-46`, `PathJobMoveCloseToXNearY:46`, `PathJobWalkRandomEdge:37-38`, `PathJobRaiderPathing:56`, `PathJobSignConnection:18`, `PathJobRandomPos:165` | fidèle ; le multiplicateur de config (`:208`) est **partiel** (`Ceiling::scaled` fourni, non appliqué d'office) |
| 7 | `ceiling::Ceiling::of_range/of_corridor/plus/limit/grant/spent` | `AbstractPathJob:190-193`, `:271-283`, `:373`, `:889-891` | fidèle (plancher `max(10, range)`, troncature, `>` strict) |
| 8 | `ceiling::StopPolicy::decide` | `PathJobMoveToLocation:135-151`, `PathJobMoveCloseToXNearY:90-101`, `AbstractPathJob:517-520` | fidèle (1000/500/200, `nextInt(100) <= 20`, `MAX_NODES*2`) |
| 9 | `classify::surface_of` | `SurfaceType.java:56-132` | fidèle : 11 branches, ordre identique (danger → clôture → porte → sol plat sur danger → trappe fermée → hauteur → eau → lave → panneau → pleine largeur → DROPABLE) |
| 10 | `classify::is_water/is_lava/is_ladder/is_dangerous/passes` | `PathfindingUtils.java:262-265`, `:286-322`, `:332-358`, `:367-376` ; `AbstractPathJob:1445-1455` | fidèle ; doc de `refuses_waterlogging` corrigée (voir §3 #10) |
| 11 | `classify::has_any_collision_along` | `PathfindingUtils.java:472-569` + `doubleEquals:571-579` | fidèle, **y compris le bug Java** (le test de coin ne tourne jamais) ; offert en option `clearance` |
| 12 | `start::prepare_start` | `PathfindingUtils.java:87-197` | fidèle sur 5 règles ; deux replis nommés (MANQUANT §4) et une divergence gardée (`bs` périmé, §4) |
| 13 | `result::{Status, Reached, Progress}` | `PathResult.java`, `PathFindingStatus.java` | fidèle, sauf `failed()` après annulation (divergence gardée, §4) |
| 14 | `recent::RecentTargets` | `RecentTargetCache.java:27-91` | fidèle (TTL 200 000 ms, 64 retraits, arrêt au premier vivant, `add(..., 50)`) |
| 15 | `stuck::StuckHandler::tick` | `PathingStuckHandler.java:160-258` | **divergent-corrigé** (Manhattan au lieu d'Euclide, `:183`) |
| 16 | `stuck::Action::Complete` | `PathingStuckHandler.java:274-324` | **divergent-corrigé** (`damagePct` et `completeStuckBlockBreakRange` perdus) |
| 17 | `stuck::try_unstuck` + `climb` | `PathingStuckHandler.java:331-439` | fidèle (niveaux −5..9, délais 50/30/200/100, `1.5 × range × 7`) |
| 18 | `stuck::StuckHandler::default` | `PathingStuckHandler.java:86-117` **et** `MinecoloniesAdvancedPathNavigate.java:159` | **absent-corrigé** : le défaut du navigateur n'était pas le défaut de la classe → `for_a_navigator()` |
| 19 | `proxy_walk::{traverse, Sort, Move, Opening}` | `AbstractPathJob:1378-1481` (`isPassable`), `:1679-1736` (`canLeaveBlock`), `:1280-1314` (`getGroundHeight`) | fidèle : cascade et ordre (clôture → trappe → porte → porte de fer → barrière → échelle → marche), refus nommés ; cellule de tête non modélisée (MANQUANT §2) |
| 20 | `proxy_walk::{plan_through, Proxy, Route}` | `AbstractPathJob:300-507` (recherche + `bestNode`) | fidèle ; le chemin partiel de Java est remplacé par un refus nommé `Barred` (documenté) |
| 21 | `proxy_walk::waypoint::walk_to` | `AbstractWalkToProxy.java:84-141` | **divergent-corrigé** (tolérance d'arrivée, distances 3D) |
| 22 | `proxy_walk::waypoint::chain` | `AbstractWalkToProxy.java:232-307` | **divergent-corrigé** (poids remis à `MAX` à chaque niveau) |
| 23 | `proxy_walk::waypoint::direct` | `AbstractWalkToProxy.java:201-222` | **divergent-corrigé** (`range` de l'appelant) |
| 24 | `proxy_walk::waypoint` (proxy du mineur) | `EntityCitizenWalkToProxy.java:99-231` | absent (MANQUANT §3) |
| 25 | `mod.rs` (doc, ré-exports) | — | corrigé : la doc listait le proxy comme « pas ici » alors que `proxy_walk` le porte |

---

## 3. Divergences corrigées (avant / après, ligne Java)

### #1 — Le multiplicateur d'heuristique valait 1, Java dit 2

`AbstractPathJob.java:155` : `protected double heuristicMod = 2;` — puis `:203-206` le remplace par
`1 + navigator.getAvgHeuristicModifier()` **seulement** si le navigateur est un
`IDynamicHeuristicNavigator`, dont la moyenne démarre à `1`
(`MinecoloniesAdvancedPathNavigate.java:91`) : un citoyen obtient donc **2** lui aussi. Un job sans
entité garde 2.

```diff
-            _ => 1.0,
+            _ => HEURISTIC_MODIFIER,      // = 2.0
```

Effet : toutes les heuristiques par défaut doublent, donc l'A\* du port est pondéré comme celui de
Java au lieu d'être admissible. Deux attentes de test suivaient l'ancien 1 et ont été corrigées en
citant `:155` : `EscapeWater` (`dist × 2` puis `× heuristicMod`) passe de 20 à 40, `Pathway` de 10/2
à 20/4. **C'était le test qui était faux, pas la règle.**

### #2 — `getEndNodeScore` du `MoveToLocation` manquait ses deux surcharges

`PathJobMoveToLocation.java:113-132`, hérité par `PathJobMoveToWithPassable` et
`PathJobSignConnection` : `+30` si un liquide est sous le nœud, sinon `+10` si le nœud a une forme de
collision, sinon la distance de Manhattan. Le port tombait sur le défaut (`heuristic`).

```diff
-            _ => self.heuristic(view, start, at),
+            Job::MoveToLocation { destination, .. }
+            | Job::MoveToWithPassable { destination, .. }
+            | Job::SignConnection { destination, .. } => {
+                let d = manhattan(*destination, at);
+                if view.is_liquid(down(at)) { d + 30.0 }
+                else if view.is_solid(at) { d + 10.0 }
+                else { d }
+            }
```

Nouveau fait au passage : `GoalFacts::is_liquid`, plus large que `is_water`
(`PathfindingUtils.java:262-265` : tout fluide, lave comprise).

### #3 — `Pathway` : sous quinze blocs, Java rend le coût du nœud, pas la distance

`PathJobPathway.java:73-82` : `if (dist < 15) return n.getCost();`. Le port rendait toujours la
distance, en notant que « c'est à l'appelant de substituer » — c'est-à-dire en ne le faisant jamais.

```diff
-            Job::Pathway { end, .. } => distance(*end, at),
+            Job::Pathway { end, .. } => {
+                let d = distance(*end, at);
+                if d < 15.0 { cost } else { d }
+            }
```

`end_score` prend donc désormais `reach: Reach` **et** `cost: f64`.

### #4 — `CloseTo` : le `+50` se déclenche aussi sur un nœud nageur

`PathJobMoveCloseToXNearY.java:77-84` : `if (n.isSwimming()) dist += 50; else if (below ==
WATER.defaultBlockState()) dist += 50;`. Le port ne testait que l'eau sous le nœud, jamais le drapeau
`isSwimming` — un nœud en pleine eau sans eau dessous (rare, mais c'est le cas que Java traite en
premier) ne payait rien.

```diff
-                    let wet = if view.is_water(down(at)) { 50.0 } else { 0.0 };
+                    let wet = if reach.swimming || view.is_water(down(at)) { 50.0 } else { 0.0 };
```

### #5 — Le raider : `addCost` (0,5 / 3,5) manquait, et une condition était écrite deux fois

`PathJobRaiderPathing.java:130-149` (`getGroundHeight` pose `addCost`) et `:151-175` (`modifyCost`
multiplie par `addCost`, puis l'écrase par `THROUGH_BLOCK_COST`). Le port ne connaissait que le 30 :

```diff
-            Job::Raider { .. } => {
-                if !step.passable
-                    || !view.surface(down(reach.at)).is_walkable()
-                    || !view.surface(down(reach.at)).is_walkable()   // ← doublon
-                    || !step.on_ground
-                { cost * 30.0 } else { cost }
-            }
+            Job::Raider { .. } => {
+                let Some(from) = reach.from else { return cost };   // le départ n'a pas de pas à taxer
+                let mut modifier = if from[1] != reach.at[1] { 0.5 } else { 1.0 };      // :134-137
+                let walkable_below = view.surface(down(reach.at)).is_walkable();
+                let unchanged_column = from[0] == reach.at[0] && from[2] == reach.at[2];
+                let drop_over_one = (from[1] - reach.at[1]).abs() > 1;
+                if unchanged_column || (drop_over_one && walkable_below) { modifier = 3.5; }  // :139-146
+                if !step.passable || !walkable_below { modifier = THROUGH_BLOCK_COST; }       // :164-172
+                cost * modifier
+            }
```

Trois écarts : `!step.on_ground` était une condition **en plus** de Java (`:169-172` ne teste que la
surface sous la cellule) ; le facteur `0,5` d'un pas vertical et le `3,5` d'une descente dans sa propre
colonne manquaient ; et la ligne du `walkable_below` était copiée deux fois.

Le décor du test de ce bras était faux lui aussi : dans un monde où le sol n'est solide que sous
`y = 0`, **toute** cellule à `y ≥ 0` a une surface non `WALKABLE`, donc Java répond 30 — c'est ce que
le test recevait (`left: 30.0`). Le test a été corrigé avec un monde « terrasse » (`is_solid: y <= 0`)
et la ligne `:164-172` citée, pas la règle.

### #6 — Le bûcheron : `modifyCost` n'était pas porté du tout

`PathJobFindTree.java:194-227` : `× PASSING_COST (3)` si la cellule entrée **ou** celle du dessus est
une feuille non-air (`:198-213`), et `× 2` si la cellule est hors de la boîte de restriction
(`:211-214`). Absent du port.

```diff
+            Job::FindTree { boxed, .. } => {
+                let mut total = cost;
+                let leaf = |pos: Pos| !view.is_air(pos) && view.is_leaf_like(pos);
+                if leaf(reach.at) || leaf(up(reach.at)) { total *= 3.0; }
+                if let Some(box3) = boxed && !box3.holds(reach.at) { total *= 2.0; }
+                total
+            }
```

Nouveau fait `GoalFacts::is_leaf_like` (`:227-231` : feuilles, coque de tronc dynamique, blocks de
champignon géant). **Le test associé tombait au premier essai** (`left: 1.0`, attendu `3.0`) : le
double de test répondait `is_air = true` sur les feuilles, donc `!is_air && isLeafLike` était faux
alors que Java lit `!state.isAir() && isLeafLike`. C'est le décor qui était faux ; il est corrigé et la
contrainte est écrite dans la doc du fait (`:198`).

### #7 — `FindTree` : le score de fin se mesure vers le centre de la boîte

`PathJobFindTree.java:182-186` : `distManhattan(searchTowards, n)` — `searchTowards` est le centre de
la boîte (`:122`), pas le départ.

```diff
-            Job::CanSee { .. } | Job::RandomPos { .. } | Job::FindTree { .. } => manhattan(start, at),
+            Job::FindTree { towards, .. } => manhattan(towards.unwrap_or(start), at),
+            Job::CanSee { .. } | Job::RandomPos { .. } => manhattan(start, at),
```

### #8 — `PathingStuckHandler` : le garde-temps compte en Manhattan

`PathingStuckHandler.java:183` :
`Math.max(MIN_DIST_FOR_TP, BlockPosUtil.distManhattan(safeDestination, blockPosition()))`. Le port
prenait la distance **euclidienne**, ce qui accordait moins de temps à un objectif en diagonale
(9,9 blocs au lieu de 14 pour `(7, 0, 7)`).

```diff
-                        let blocks = (distance(destination, tick.position) as i32).max(MIN_DIST_FOR_TP);
+                        let blocks = manhattan(destination, tick.position).max(MIN_DIST_FOR_TP);
```

Test ajouté sur `(7,0,7)` : 2 210 ticks ne suffisent pas, 2 810 suffisent.

### #9 — Le dernier recours perdait deux effets sur trois

`PathingStuckHandler.java:274-324` : téléport sur l'objectif (`:287-297`), **blessure d'un
pourcentage de vie** (`:299-302`, `damagePct = 0.2f` en `:107`), **casse de
`completeStuckBlockBreakRange` blocs devant** (`:304-320`). `Action::Complete` ne portait qu'un
booléen de dégâts et rien de la casse.

```diff
     Complete {
         teleport: bool,
-        damage: bool,
+        damage: Option<f32>,
+        break_ahead: Option<u32>,
     },
```

`with_damage(health_share: f32)` remplace `with_damage(bool)`, `with_complete_break_range(u32)` est
ajouté, et la constante `DAMAGE_PCT = 0.2` porte sa ligne.

### #10 — Le défaut du `StuckHandler` n'est pas celui d'un citoyen

`PathingStuckHandler.createStuckHandler()` (`:149-152`) rend un handler sans aucun cran monde ; **le
navigateur en rallume trois** (`MinecoloniesAdvancedPathNavigate.java:159`) :
`withTakeDamageOnStuck(0.2f).withTeleportSteps(6).withTeleportOnFullStuck()`. La doc du port disait
« the handler Java creates » du défaut nu : c'était faux pour tout citoyen.

```diff
+    pub fn for_a_navigator() -> StuckHandler {
+        StuckHandler::new()
+            .with_damage(DAMAGE_PCT)
+            .with_teleport_range(NAVIGATOR_TELEPORT_RANGE)   // 6
+            .with_goal_teleport(true)
+    }
```

Testé, avec la différence explicite entre `new()` et `for_a_navigator()`.

### #11 — `walkToBlock` : la tolérance d'arrivée est un argument, pas `PROXY_RANGE`

`AbstractWalkToProxy.java:209` et `:214` passent le `range` **de l'appelant** à
`isLivingAtSite(entity, x, y, z, range)` (`EntityUtils.java:301-305` : `distSqr < range²` strict). Le
port utilisait `PROXY_RANGE = 3` partout, et `walk_to` n'avait même pas de paramètre `range`.

```diff
-    pub fn walk_to(&mut self, at: Pos, target: Pos, on_move: bool) -> Next {
+    pub fn walk_to(&mut self, at: Pos, target: Pos, range: i32, on_move: bool) -> Next {
...
-    pub fn reached(&self, at: Pos, pos: Pos) -> bool {
-        let range = f64::from(PROXY_RANGE);
+    pub fn reached(&self, at: Pos, pos: Pos, range: i32) -> bool {
+        let range = f64::from(range);
```

`PROXY_RANGE` ne reste que là où Java l'utilise : l'arrivée sur un *intermédiaire* (`:134`). L'ancien
test (« 2 blocs = arrivé ») supposait 3 ; il est réécrit avec deux portées explicites et `:209`.

### #12 — Les trois distances de `:116-120` sont en 3D, quoi que dise `careAboutY()`

`AbstractWalkToProxy.java:116-120` appelle `getDistanceSquared` (3D) sans condition ; seuls
`distanceToPath` (`:93-94`) et le poids de `getProxy` (`:276-277`) sont optionnels en hauteur. Le port
appliquait `careAboutY()` partout.

Effet mesurable : un intermédiaire choisi en 2D parce qu'il est proche à l'horizontale est **écarté
dans le même appel** dès qu'il est loin en hauteur (`distanceToNextProxy < distanceProxyNextProxy`).
L'ancien test `a_citizen_cares_about_its_height` attendait `Next::Proxy` sur ce point : il attend
maintenant `Next::Direct` avec `:116-120` cité. **C'était le test qui était faux.**

### #13 — Chaque niveau de la chaîne repart d'un poids neuf

`AbstractWalkToProxy.java:270` : `double weight = Double.MAX_VALUE;` — la récursion de `getProxy`
(`:296-303`) réinitialise le poids à chaque appel. La boucle du port gardait le poids du niveau
précédent, si bien qu'un second relais plus « lourd » en absolu mais meilleur pour sa borne courte
était refusé. Corrigé (poids déclaré dans la boucle), avec un test `[10, 40]` qui n'aurait pas passé
avant (810 200 contre 13 200).

### #14 — Citations fausses

Voir §6. Les plus visibles, toutes dans `job.rs` : `PathJobFindWater.java:129-307` (le fichier fait
209 lignes), `:238-239` pour `swimCost` (réel : `:139-140`), `:244` pour `getEndNodeScore` (`:143-147`),
`:187` pour la séparation des étangs (`:88`), `:131` pour `MAX_RANGE` (`:32`) ;
`PathJobWalkRandomEdge.java:238/251/275-278` (fichier de 78 lignes) ;
`PathJobCanSee.java:226/249-251/254-259` (fichier de 81 lignes) ; `PathJobSignConnection.java:17-31`
(fichier de 27 lignes) ; `AbstractPathJob.java:492-501` pour `stopOnNodeLimit` (réel : `:517-520`) ;
`AbstractPathJob.java:992-995` pour le `getEndNodeScore` par défaut (`:1001-1004`).
Dans `stuck.rs`, les douze constantes étaient décalées de 4 à 13 lignes ; dans `result.rs`,
`PathResult.java:76` pour `pathReachesDestination` (`:34`) et `:296-305` pour `cancel` (`:343-352`).

### #15 — Deux retouches de doc qui n'étaient pas cosmétiques

- `classify::WaterFacts::refuses_waterlogging` : Java écrit
  `state.getBlock() instanceof TrapdoorBlock || state.getBlock() instanceof PanelBlock && (!OPEN && HALF == TOP)`
  (`PathfindingUtils.java:314-318`) — le `&&` lie plus fort que le `||`, donc **toute** trappe Domum
  refuse l'eau, ouverte ou fermée, haut ou bas ; seule une *panel* doit être fermée et haute. Le champ
  s'appelait `waterlogged_top_trapdoor` avec une doc qui ne parlait que du second cas : renommé et
  documenté avec la précédence.
- `GoalFacts::has_space_above` : Java répond **vrai quand il y a un solide au-dessus** (boucle
  `y+2 .. y+5`, `PathJobRandomPos.java:175-185`), et `isAtDestination` refuse alors la cellule.
  La doc du port disait « there is room above this cell » — l'inverse. Un appelant qui l'aurait
  implémentée telle quelle inversait la règle.

---

## 4. Divergences gardées, et pourquoi

| Divergence | Java | Pourquoi elle reste |
| --- | --- | --- |
| `Progress::failed()` est faux après `cancel` | `PathResult.cancel` (`:343-352`) laisse `pathReachesDestination` faux, donc `failedToReachDestination()` répond **vrai** | Java ne distingue pas « je l'ai arrêté » de « il n'y arrivait pas ». Le port garde la distinction et le dit dans la doc de `failed()` et de `cancel()`. |
| `cancel` ne fabrique pas de refus | — | Avant, `cancel` posait `Reached::No(Unreachable)` : un refus inventé. Il pose maintenant `None`. |
| Chemin partiel (`bestNode`) jamais rendu | `AbstractPathJob.search` finit toujours par `finalizePath(bestNode)` (`:505-506`) | Le port rend `Err(Refusal::{Unreachable, NodeLimit})`. La décision appartient à `crate::pathfinding` (hors dossier) et y est documentée : « un mod ne peut pas replanifier derrière le dos du moteur, donc rendre un chemin qui n'atteint pas serait mentir sur ce qui a été calculé ». `proxy_walk` la remplace par un refus nommé `Barred` (la muraille la plus proche du but), ce qui garde l'information utile. |
| `prepare_start` règle 3 relit la colonne choisie | `AbstractPathJob`… non : `PathfindingUtils.java:131-133` utilise `bs`, lu en `:93`, donc l'état du bloc **avant** le déplacement de la règle 2 | Reproduire la lecture périmée facturerait la nouvelle colonne avec le type de l'ancienne. Documenté au point d'appel. |
| `Options::imported` copie les 24 champs | `importFrom` (`PathingOptions.java:370-392`) en **oublie deux** (`walkInShapesCost`, `badDirectionCost`) | Un job qui hérite des options d'un autre ne doit pas perdre silencieusement un prix. Testé. |
| Un pas vertical coûte `nonLadderClimbableCost` dès qu'il y a une échelle | `computeCost:1099-1101` ne le facture que si le bloc **n'est pas** un `LadderBlock` | La première version ne distingue pas échelle et vigne (`Costs::climb`) ; c'est mesuré par `parity` et laissé à la première version. |
| Le tick s'arrête après `Complete` | Java continue après `completeStuckAction` (`:186`, `:423-424`) | Le reste du tick verrait un niveau remis à −5 et un délai neuf, donc prendrait un cran juste après la remise à zéro : du bruit, pas une règle. Documenté sur `tick`. |
| Le poids de `getProxy` sur un ensemble non ordonné | `getWayPoints().keySet()` (`:55`) est un `Set` : deux exécutions peuvent choisir deux intermédiaires à poids égal | Le port prend les points dans l'ordre reçu et départage au premier ; trié, il est reproductible. Nommé dans la doc de `waypoint`. |

---

## 5. Ce que je n'ai pas pu vérifier

1. **`PathingStuckHandler` : `navigator.isDone()` vs `path.done`.** Java teste
   `navigator.getPath() != null && !navigator.isDone() && getNextNodeIndex() < getNodeCount() - 1`
   (`:339`). `IMinecoloniesNavigator.isDone()` (`MinecoloniesAdvancedPathNavigate.java:381-384`)
   combine l'état du `pathResult` **et** celui du chemin vanilla ; le port n'a que `PathFacts::done`.
   Avec un `pathResult` encore en `CALCULATION_COMPLETE`, Java refuserait le saut là où le port
   l'accorde. **À vérifier** contre un vrai navigateur ; impossible ici, le navigateur n'est pas porté.
2. **`getGroundHeight` complet** (`AbstractPathJob:1280-1314`) n'est pas porté comme tel : le port en
   garde les deux issues utiles (`handleTargetNotPassable:1516-1570` → `y + 1`, la chute
   `checkDrop:1609-1643`). Les deux tests de hauteur de tête (`checkHeadBlock:1325-1370`, deux
   comparaisons de `VoxelShape` à 1,75 et 2,0 blocs) sont hors de portée d'un monde « solide ou non »
   — MANQUANT §4. Les valeurs 1,75 et 2,0 ne sont donc **pas** vérifiées par le port.
3. **Ce qui n'est pas porté ne peut pas être audité** : `AbstractPathJob.reevaluteHeuristic`
   (`:529-652`, la ré-estimation dynamique de l'heuristique), le `ChunkCache`/`CachingBlockLookup`
   (`world/*.java`) et le navigateur (1 387 lignes) n'ont pas d'équivalent ici ; leurs règles sont
   nommées (MANQUANT §1, §5, §10), pas vérifiées.
4. **Le comportement « quand le but bouge »** : côté Java, c'est `walkToBlock` qui jette la chaîne
   (`:86-90`) et le `RecentTargetCache` qui décale les objectifs récents ; les deux sont portés et
   testés. Mais la décision de *recalculer* appartient au navigateur (`recalc`, `:356-363`) : le port
   la nomme (`Action::ClearPath`), il ne la prend pas. Non vérifiable sans navigateur.
5. **Les identités de blocs** : aucun test ne peut prouver qu'un `BlockState` donné est classé comme
   Java le ferait (clôture, porte, trappe) sans le jeu ; les faits (`BlockFacts`, `WaterFacts`,
   `ClimbFacts`) sont testés, pas leur remplissage.

---

## 6. Compte des citations

Script `cite_final.py` (reproductible ; il lit le dossier Rust, indexe les `.java` par nom, résout
`Fichier.java:N[-M]` puis les `` `:N` `` contre le fichier nommé dans le bloc de commentaire, et teste
`1 <= N <= lignes`) :

```
citations Java: 652
  ok             652
  hors fichier   0
  non resolu     0
  pleines 292, relatives 360 (dont 72 resolues par bloc)
```

Même script sur l'état **reçu** (commit `33ea4f8f`) :

```
citations Java: 620
  ok             588
  hors fichier   30
  non resolu     2
  pleines 243, relatives 377 (dont 67 resolues par bloc)
```

- **620 références, dont 32 fausses au sens mécanique (5,2 %)** : 30 tombaient hors du fichier cité et
  2 n'avaient aucun fichier résoluble. Toutes étaient dans `job.rs`, et toutes visaient les trois
  fichiers Java de ce snapshot plus courts que la version contre laquelle le port a été écrit
  (`PathJobCanSee` 81 l. contre ~260, `PathJobWalkRandomEdge` 78 contre ~279, `PathJobFindWater` 209
  contre ~307).
- **Dans le fichier mais sur la mauvaise ligne (contenu faux)** : 22 cibles pleinement qualifiées
  (`git diff` : 22 `Fichier.java:N` retirées, 71 ajoutées) plus les relatives de même nature, listées
  en §3 #14. Elles ne sont pas détectables par script — il faudrait comparer le contenu — elles l'ont
  été à la lecture, une par une.
- **Après : 652 références, 652 dans le fichier cité, 0 hors fichier, 0 non résolue.** Les relatives
  qui dépendaient d'un fichier nommé plus haut dans le même bloc ont en plus été nommées
  explicitement quand le fichier n'était pas celui de la phrase (12 cas), pour qu'un script les
  résolve aussi.

Une citation qui tombe dans le fichier n'est pas une citation juste : la §3 liste les cas où j'ai
trouvé la bonne ligne ailleurs.

---

## 7. État des tests touchés

Aucun test n'a été réécrit pour faire passer une implémentation. Quatre attentes étaient fausses au
regard du Java et sont corrigées en citant la ligne :

| Test | Attente avant | Attente après | Java |
| --- | --- | --- | --- |
| `an_escape_from_water_costs_a_token_and_doubles_the_pull` | 20,0 | 40,0 | `AbstractPathJob.java:155` |
| `a_pathway_is_cheaper_to_walk_inside_the_colony` | 10,0 / 2,0 | 20,0 / 4,0 | `AbstractPathJob.java:155` |
| `a_citizen_cares_about_its_height` → `a_proxy_a_hundred_blocks_up_is_weighed_in_2d_and_dropped_in_3d` | `Proxy` sur l'intermédiaire | `Direct` sur le but | `AbstractWalkToProxy.java:116-120` |
| `the_charges_of_the_four_jobs_that_have_one` (bras raider) | 0,5 sur un monde sans sol sous la cellule | 0,5 sur une terrasse, 30 sur l'ancien monde | `PathJobRaiderPathing.java:169-172` |

Assertions et tests ajoutés : **7 nouveaux tests** (`a_pathway_prefers_the_cheapest_body_under_fifteen_blocks`,
`walking_to_a_place_prices_the_water_and_the_wall_it_ends_in`,
`a_lumberjack_pays_three_times_to_walk_into_leaves_and_twice_outside_its_box`,
`the_timeout_counts_blocks_the_manhattan_way`,
`the_handlers_a_navigator_installs_are_the_three_switches_it_sets`,
`each_level_of_the_chain_weighs_its_points_from_scratch`,
`a_server_may_scale_every_cap_but_java_does_not_by_default`), **3 tests réécrits** (le dernier recours
porte trois drapeaux et non deux ; l'arrivée dépend d'un `range` et non de `PROXY_RANGE` ; un
intermédiaire à 100 blocs de haut est choisi en 2D et écarté en 3D) et des assertions ajoutées dans 6
tests existants (prix du raider, charges du bûcheron, `end_score` du bûcheron, surcharges de
`MoveToLocation` dans `CloseTo`, `heuristic_modifier` de l'évasion, refus de `cancel`).
