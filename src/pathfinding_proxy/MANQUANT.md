# MANQUANT — `src/pathfinding_proxy`

Ce que ce module voudrait faire et que le port ne permet pas — ou n'aide pas à faire. Chaque entrée
dit **ce que je voulais faire** (avec la ligne Java), **ce que le port offre réellement**, **ce que
j'ai fait à la place**, et **ce que ça coûte**.

Déclarations citées : `.horizon/sdk/api/crates/horizon-mod-vocab/src/host/`, SDK épinglé
`4dc6455d` (`Cargo.toml`). Ce module n'importe pas `mod_api` du tout : il porte des décisions et des
valeurs, l'appelant fournit le monde et la colonie.

---

## 1. La chaîne de puits du mineur — `getMinerProxy`

**Voulu.** `EntityCitizenWalkToProxy.getMinerProxy` (`:99-231`) construit une suite de positions
*propre au mineur* : le nœud actif et ses parents (`MinerLevel.getNode`, `MineNode.getParent`), la
tête de puits à sept blocs de l'échelle (`ladderHeight.relative(facing, 7)`, `:134`), le milieu du
puits quand la hutte et le niveau sont séparés de plus de 25 blocs (`:162-169`), et de l'autre côté
du puits avec `OTHER_SIDE_OF_SHAFT = 6` (`:29`, `:146-148`). C'est une chaîne *différente* de celle
des waypoints de colonie, avec sa géométrie.

**Ce que le port offre.** Rien de la géométrie. `MinerLevel`, `MineNode`, `MinerLevelManagementModule`
et `BuildingMiner` n'existent pas dans le port : `jobs/kinds/mine.rs` porte les *règles* du métier
(durées, outils, produits) et `ai_gather/state.rs` les états `MINER_*` de l'IA, mais ni le niveau de
mine, ni le graphe de nœuds, ni `getLadderLocation()` / `getCobbleLocation()`.

**Fait à la place.** La **décision** est portée et testée : `choose::specialised` reproduit
`getSpecializedProxy` (`:65-88`) ligne par ligne — mineur dans une hutte de mineur, ou garde dont la
tâche est `PATROL_MINE` et dont la position de mine résout vers une hutte de mineur — et rend
`Specialisation::Miner { hut }`. La chaîne, elle, n'est pas inventée : `Proxy::walk_to` continue avec
les waypoints de colonie, ce qui est **exactement** ce que Java fait quand `getSpecializedProxy`
répond `null` (`AbstractWalkToProxy.java:237-240`).

**Coût.** Un mineur qui doit remonter le puits pour ressortir se voit proposer la chaîne de colonie :
il marche vers un waypoint de surface, ou droit vers sa cible, au lieu de longer l'échelle. Ce n'est
pas un plantage, c'est un citoyen qui se coince en bas — et `Proxy::specialised` le dit à l'appelant
au lieu de le taire. Pour brancher la chaîne il faut porter `MinerLevel` + `MineNode` (le graphe) et
les deux positions de la hutte ; c'est un travail du module `building`, pas de celui-ci.

**Aussi non porté, du même fichier** : `calculateNodes` (`:233-257`), `isWorkerAtSiteWithMove`
(`:290-302`, dont la seule partie qui compte est la porte `navigation().isDone()` — voir §5) et
`OTHER_SIDE_OF_SHAFT`. `BlockPosUtil.getXZFacing` (`BlockPosUtil.java:782-816`) n'est pas porté non
plus : il ne sert qu'à `:131`, `:202` et `:242`, c'est-à-dire uniquement dans cette chaîne.

---

## 2. La résolution `getMinePos()` → `BuildingMiner`

**Voulu.** `EntityCitizenWalkToProxy.java:77-83` : pour un garde en `PATROL_MINE`, Java prend
`guardbuilding.getMinePos()`, le fait résoudre par
`colony.getServerBuildingManager().getBuilding(minePos)`, et n'accepte que si le bâtiment trouvé est
un `BuildingMiner`.

**Ce que le port offre.** Pas de gestionnaire de bâtiments indexé par position :
`colony::colonie::Building` est un enregistrement `{ kind, at, level }` (`colonie.rs:153-157`) et le
module `building` porte les types de hutte, pas un index `pos → hutte`.

**Fait à la place.** `Hut::mine: Option<Pos>` est **déjà résolu** : l'appelant répond `Some(pos)` si
la hutte à cette position est une mine, `None` sinon. `specialised` ne fait donc que les tests de
Java qui ne demandent pas le monde : `job`, `work`, `patrols_a_mine`, présence de `mine`.

**Coût.** L'appelant doit faire la résolution lui-même, et s'il se trompe (il rend `Some` pour une
entrevue), le port croit qu'un garde patrouille une mine. La règle `instanceof BuildingMiner` est
citée au champ, donc l'erreur est imputable.

**Même chose pour le réglage de tâche.** `AbstractBuildingGuards.getTask()` rend un
`GuardTaskSetting` (`ui_window_12/guards.rs:75-96` porte déjà la valeur `PATROL_MINE` et ses quatre
clés) ; ce module ne le lit pas : il prend un `bool patrols_a_mine`. Un appelant qui a la clé
`com.minecolonies.core.guard.setting.patrol_mine` la compare là où il construit le `Hut`.

---

## 3. La colonie d'un corps : `getClosestColony`, `isCoordInColony`, `getWayPoints`

**Voulu.** `EntityCitizenWalkToProxy.java:48-56` lit `getColonyOrRegister().getWayPoints().keySet()`
— une `HashMap<BlockPos, BlockState>` (`Colony.java:130`) que le proxy ne lit jamais que par sa clé.
`GeneralEntityWalkToProxy.java:30-42` passe par `IColonyManager.getClosestColony(world, pos)`
(`ColonyManager.java:481-507`) **puis** `colony.isCoordInColony(world, pos)`
(`Colony.java:1298-1308`).

**Ce que le port offre.** Aucun index de colonies, et **aucune carte de waypoints**. Le module
`colony` porte la colonie (son enregistrement, ses permissions, ses ordres) mais
`colony/MANQUANT.md:188` note déjà que les waypoints du `:965-973` de Java n'y sont pas.

**Fait à la place.** `choose::Colony` est réduit à `way_points: &[Pos]`, et `ColonyFacts` porte les
deux réponses de Java : la colonie trouvée, et `inside`. L'ordre du tableau est **celui de
l'appelant** — Java itère une `HashMap`, donc son ordre est l'ordre de hachage, et le seul endroit
où il compte est une égalité de poids dans la chaîne (`AbstractWalkToProxy.java:283`) ; passer le
tableau trié rend la chaîne reproductible (c'est la demande du `MANQUANT.md` §6 de
`entity_pathfinding`).

**Coût.** Si l'appelant n'a pas les waypoints, la chaîne est vide et le corps marche droit : c'est le
comportement Java avec un ensemble vide (`:306`), donc rien n'est cassé, mais la finesse du proxy
(coloniaux qui se croisent sur des sentiers) est perdue tant que la carte n'est pas portée.

**Le monde déchargé, qui n'est pas une règle de Java.** `getClosestColony` commence par
`w.getChunkAt(pos)` (`:483`), qui **charge** le chunk. Un mod ne peut pas : `level_block_state`
rend `None` hors d'un chunk chargé (`host/levels.rs:324-330`) et `level_is_loaded` le dit
(`host/levels.rs:365-373`). Le port refuse donc par `NoPoints::Unloaded` au lieu de répondre
« dehors » : les deux ne sont pas le même fait, et « dehors » ferait disparaître les waypoints d'un
mercenaire en mouvement à la frontière d'un chunk.

---

## 4. `checkValidSpawn`, ou « ce monde-ci accepte-t-il un corps ici »

**Voulu.** `EntityUtils.checkValidSpawn(world, pos, 2)` (`:203-216`) : deux blocs au-dessus doivent
être non-liquides et sans collision (`ShapeUtil.hasCollision`) sauf s'ils portent le tag
`ModTags.validSpawn`, et le bloc en dessous **ou** celui deux en dessous doit être `WALKABLE`
(`SurfaceType.getSurfaceType`). `getSpawnPoint` exige en plus un voisin horizontal valide
(`:178-191`).

**Ce que le SDK offre.** `level_block_state` (`host/levels.rs:330`) rend une clé et des
propriétés ; **pas de `VoxelShape`**. Donc « le bloc a-t-il une collision sur cette face » n'est pas
exprimable exactement.

**Fait à la place.** `spawn::SpawnWorld::is_valid_spawn(pos)` est une question unique posée à
l'appelant, qui la répond avec ses lectures et les règles de surface déjà portées
(`entity_pathfinding::classify::{surface_of, BlockFacts}`).

**Coût.** Un appelant pressé répondra avec `Surface::is_walkable` sur le bloc du dessous seul et
oubliera les deux blocs de dégagement : la scanette posera le corps dans un plafond. La règle exacte
est citée au point d'appel de la trait, avec ses lignes.

---

## 5. `tryMoveLivingToXYZ` et la porte du navigateur

**Voulu.** `EntityUtils.tryMoveLivingToXYZ` (`:229-251`) : pour une `AbstractFastMinecoloniesEntity`,
`EntityNavigationUtils.walkToPos(entity, pos, 4, true, speedFactor = 1.0)` ; pour tout autre mob,
`return true` sans rien faire. Et la porte de `EntityCitizenWalkToProxy:295` :
`worker.getNavigation().isDone()`.

**Ce que le SDK offre.** `mob_move_to(mob, at, speed)` (`host/mobs.rs:312`) et `mob_stop`
(`:348`) : Java's `walkToPos` se réécrit avec ces deux-là, et c'est ce que rend `Step::Walk`
(position, portée, vitesse). **Aucune question sur l'état du navigateur** : rien ne dit si un
`mob_move_to_path` est fini (`entity_pathfinding/MANQUANT.md` §1).

**Fait à la place.** `Body::navigation_done` et `Body::ours` sont des **faits de l'appelant** :
c'est lui qui sait s'il a tendu un chemin et s'il a le droit de déplacer cette entité. Le module
nomme les trois réponses que Java en tire — `Step::Busy` (la porte est fermée), `Step::Walk` (partir
maintenant), `Waiting::NotOurs` (ce n'est pas à nous de la bouger).

**Coût.** Un appelant qui pose `navigation_done: true` en permanence retrouve le parent
`AbstractWalkToProxy:177` et non le citoyen `:295` : le corps peut être relancé à chaque tick. Le
champ est documenté avec sa ligne et `Kind::gate` rappelle lequel des deux le port applique.

---

## 6. Téléporter — le verbe existe, la décision est ici

**Voulu.** `EntityUtils.java:270-286` : au-delà de `TELEPORT_RANGE = 512`, `entity.moveTo(spawn.x +
0.5, spawn.y, spawn.z + 0.5, yRot, xRot)`.

**Ce que le SDK offre.** `entity_teleport_to(entity, pos, rotation)`
(`host/entities.rs:709-715`), qui place l'entité et la tourne comme `/tp`. La rotation vient de
l'entité elle-même (`entity.getYRot()`, `getXRot()`).

**Fait à la place.** `Arrival::Teleport { at }` / `Step::Teleport { at }` : le module calcule **où**
(la scanette de `spawn`) et **quand** (au-delà de 512), l'appelant appelle le verbe. Le `+0.5` est
`MIDDLE_BLOCK_OFFSET`, exporté.

**Coût.** Aucun, sauf que deux appelants qui téléportent sans lire `MIDDLE_BLOCK_OFFSET` posent le
corps sur l'arête du bloc.

---

## 7. `PathResult` : « pas de chemin » n'est pas une réponse de ces trois fichiers

**Voulu.** La mission parle de refuser « pas de chemin ». **Ce n'est pas dans ces trois fichiers** :
le proxy ne cherche jamais de route, il demande au navigateur d'aller à une position
(`tryMoveLivingToXYZ`) et n'obtient qu'un booléen. Le « pas de chemin » est
`PathResult.failedToReachDestination` (`pathresults/PathResult.java:107-110`), qui appartient au
navigateur.

**Fait à la place.** Rien n'est inventé : `Step::Refused` ne porte que `Refused::Origin`, la seule
cible invalide de ces fichiers (`EntityUtils.java:265-268`). Un appelant qui veut une route appelle
`crate::pathfinding::plan` et reçoit son `Refusal` (`Unreachable`, `NodeLimit`, `StartBlocked`), ou
`proxy_walk::plan_through` et reçoit `Barred { at, why }` — les deux couches ne se parlent que par
la position.

**Coût.** Un rapport qui attendrait un refus « pas de chemin » de ce module ne le trouvera pas ; il
est dans `pathfinding`, avec le nom du mur.
