# RAPPORT — `src/pathfinding_proxy`

Le proxy de recherche de chemin : **quelle route on demande à un corps de suivre**, et ce qui arrive
quand il ne peut pas simplement marcher.

Source Java : `src/main/java/com/minecolonies/core/entity/pathfinding/proxy/` —
`AbstractWalkToProxy.java` (320 lignes), `EntityCitizenWalkToProxy.java` (303),
`GeneralEntityWalkToProxy.java` (56), plus les règles d'arrivée qu'ils appellent dans
`api/util/EntityUtils.java` et la scanette de `api/util/BlockPosUtil.java`.

**État.** 46 tests, **tous verts** ; les deux rouges signalés à la reprise étaient deux attentes de
test inversées, tranchées contre le Java (§3). La crate entière ne compile pas pour une raison qui
n'est pas dans ce dossier (`src/raider_models/mesh.rs:574`, autre agent) : la mesure a donc été faite
sur une crate de sonde qui pointe sur ces trois modules (§8).

---

## 1. Ce que cette couche décide

Ces trois fichiers ne cherchent **jamais** de chemin : ils décident *comment* une cible est
atteinte. L'arithmétique de cette décision — le seuil de vingt blocs, la chaîne de points
intermédiaires, le choix pondéré du suivant — est déjà portée par
`entity_pathfinding::proxy_walk::waypoint` ; ce module **ne la répète pas** et fournit l'autre
moitié, celle qui a besoin du corps, du monde et de la colonie.

| Fichier | Lignes | Question | Java |
| --- | --- | --- | --- |
| `choose.rs` | 536 | quel proxy pour quel corps, quels points, quelle chaîne spécialisée | `EntityCitizenWalkToProxy:48-88`, `GeneralEntityWalkToProxy:30-55` |
| `arrival.rs` | 417 | il est là / il marche / il est **téléporté** / rien ne bouge | `EntityUtils:263-303`, `EntityCitizenWalkToProxy:269-302` |
| `spawn.rs` | 245 | où la scanette pose un corps téléporté, et dans quel ordre | `BlockPosUtil:1035-1120`, `EntityUtils:175-216` |
| `proxy.rs` | 777 | l'appel complet, son état entre ticks, ce que l'IA en fait | `AbstractWalkToProxy:84-141`, `AbstractEntityAIBasic:887-911` |
| `fake.rs` | 66 | un monde de test : les cellules où un corps tient debout | — |
| `mod.rs` | 79 | la carte du module et les réexports | — |
| `MANQUANT.md` | 183 | ce qui manque, nommé, avec son coût | — |

Point d'entrée :

```rust
let mut proxy = Proxy::new(Kind::Citizen);          // un par citoyen, gardé comme Java (:900-903)
let step = proxy.walk_to(&Scene { body, demand, world, colony });
let what = after(step);                             // After::Work | After::Delay { ticks: 10 }
```

`Step` est la réponse, et elle remplace le `bool` de Java :

| Variant | Sens | Ligne |
| --- | --- | --- |
| `Arrived` | c'est là (ou, hors déplacement, c'est *ailleurs* : voir §3) | `:201-222` |
| `Walk { to, range: 4, speed: 1.0 }` | `tryMoveLivingToXYZ` → `mob_move_to` | `EntityUtils:229-251` |
| `Busy { at }` | le navigateur n'a pas fini, rien ne démarre | `EntityCitizenWalkToProxy:295` |
| `Teleport { at }` | au-delà de 512 blocs, Java déplace au lieu de marcher | `EntityUtils:270-286` |
| `NotYet(Waiting)` | rien n'a bougé (`AtTheProxy`, `OffTheMove`, `NotOurs`, `Unwalked`) | `:122-131`, `:212-215`, `EntityUtils:246-250` |
| `Refused(Origin)` | cible `(0,0,0)` : « pas de cible » | `EntityUtils:265-268` |

## 2. Ce qui est porté, règle par règle

**`choose.rs` — le choix du proxy.**
`Kind::Citizen` / `Kind::General`, et les trois différences réelles : `careAboutY()` vrai pour un
citoyen (`EntityCitizenWalkToProxy:58-62`), faux sinon (`GeneralEntityWalkToProxy:44-48`) ; la porte
sur `navigation().isDone()` (`:295`) contre l'appel direct du parent
(`AbstractWalkToProxy:173-181`) ; et surtout **la source des points** : le citoyen lit *sa* colonie
sans regarder où il est (`:50-55`), l'entité générale lit la colonie la plus proche **puis** vérifie
`isCoordInColony` (`GeneralEntityWalkToProxy:34-39`, `ColonyManager:481-507`,
`Colony:1298-1308`). Une colonie absente, un corps dehors, un chunk déchargé ou une colonie sans
waypoint rendent un ensemble vide **nommé** (`NoPoints`), jamais un silence : c'est Java
(`Collections.emptySet()`), sauf `Unloaded` qui est un refus du port (§6).

`specialised` reproduit `getSpecializedProxy` (`:65-88`) dans l'ordre de Java : mineur dans une
hutte de mineur (`:68`), sinon garde dont la tâche est `PATROL_MINE` **et** dont la position de mine
résout vers une hutte de mineur (`:72-83`), sinon rien (`:87`). La décision est portée ; la chaîne
qu'elle déclenche ne l'est pas (voir §5 et `MANQUANT.md` §1).

**`arrival.rs` — atteindre une position.**
`within` = `distSqr < range²` (`EntityUtils:299-303`). `arrive` est la règle nue
(`:263-289`) : origine refusée (`:265-268`), puis **téléportation au-delà de 512** (`:270-286`) —
avec `getSpawnPoint` et repli sur la cible elle-même (`:272-277`) — puis la portée de l'appelant
(`:288`). `move_to` est la composition des deux surcharges (`AbstractWalkToProxy:173-181`,
`EntityCitizenWalkToProxy:269-278`) : on demande d'abord la règle nue, et c'est seulement si elle
répond « pas là » que `tryMoveLivingToXYZ` est appelé — donc **la téléportation l'emporte sur la
marche**, et un navigateur occupé l'emporte sur les deux.

**`spawn.rs` — où poser un corps téléporté.**
`spawn_near` = `EntityUtils.getSpawnPoint` (`:175-192`) : la cellule de départ, ses quatre voisins
horizontaux dans l'ordre du plan, puis un anneau par hauteur en alternance 0, +1, −1, +2, −2…
(`BlockPosUtil:1060-1113`). L'ordre est reproduit **avec ses bizarreries** : le coin de l'anneau est
décalé d'un cran et chaque côté fait `steps + 1` cellules, donc deux anneaux se recouvrent sur
l'arête +x/+z (`:1069-1110`) ; et la scanette s'arrête dès qu'une hauteur sort du monde
(`:1118-1121`). La règle « ce monde-ci accepte-t-il un corps ici » (`checkValidSpawn`, `:203-216`)
est une question posée à l'appelant (`SpawnWorld`) : elle demande des collisions de forme que le SDK
ne rend pas (`MANQUANT.md` §4).

**`proxy.rs` — l'appel.**
Nouvelle cible ⇒ la chaîne est jetée et reconstruite depuis les points du moment (`:86-90`,
`:232-248`). Ensuite `waypoint::Waypoints::walk_to` répond soit « tout droit », soit « ce saut » ;
la portée d'arrivée est celle de l'appelant sur le chemin direct et `PROXY_RANGE = 3` sur un saut
(`:134`). `after` traduit en `Work` / `Delay { ticks: DELAY_RECHECK = 10 }` comme
`AbstractEntityAIBasic.walkWithProxy` (`:887-911`), et `Demand::for_a_citizen` prend la portée
`DEFAULT_RANGE_FOR_DELAY = 4` (`CitizenConstants:156`, `:161`).

## 3. Les deux tests rouges : c'est le Java qui tranche, et les tests étaient faux

Les deux échecs venaient d'attentes inversées, pas du code. Preuves :

**(a) La borne de téléportation est exclusive à 512.** `EntityUtils.java:299-303` :
`distSqr(pos, x, y, z) < MathUtils.square(range)`, comparaison **stricte**, avec
`BlockPosUtil.distSqr` qui rend un **`int`** (`BlockPosUtil.java:530-539`) et `MathUtils.square` un
**`double`** (`MathUtils.java:31-34`). À exactement 512 blocs : `262 144 < 262 144.0` est **faux**,
donc `isLivingAtSite(…, 512)` est faux et `:270` part en téléportation. Le test affirmait
`NotThere` ; il a été réécrit pour exiger `Teleport` à 512, `NotThere` à 511 (`261 121 < 262 144`)
et `Teleport` à 513. Le code n'a pas bougé.

**(b) Hors du déplacement, « arrived » veut dire « ailleurs ».** `AbstractWalkToProxy.java:212-215` :
`arrived = !EntityUtils.isLivingAtSite(entity, x, y, z, range)`. Le booléen est **inversé par
construction** : un corps éloigné de la cible répond `true`. Le test avait échangé les deux cas
(`arrived` et `NotYet`). Réécrit : corps à 10 blocs avec portée 4 → `Arrived` ; corps à 10 blocs avec
portée 40 → `NotYet(OffTheMove)`. L'ordre des branches était déjà bon — `Proxy::direct` traite
`on_move` **avant** tout appel à `move_to`, ce qui est la seule façon d'être fidèle, puisque hors du
déplacement Java ne déplace rien.

**Ce que ces deux rouges ont coûté, et la correction de fond.** Le paramètre de `Proxy::direct`
s'appelait `reached` alors qu'il transporte le booléen de Java, dont le **sens dépend de `on_move`**
(second disque de `:209` sur le déplacement, `!isLivingAtSite` hors du déplacement). Renommé
`arrived`, avec l'explication aux deux endroits (le commentaire du `match` dans `walk_to` et la doc
de `direct`) : c'est exactement le genre de double négation qui produit un test inversé.

## 4. Ce que le module refuse, et sur quoi il retombe

| Situation | Réponse | Ligne |
| --- | --- | --- |
| cible `(0,0,0)` | `Refused(Origin)`, **à l'entrée** | `EntityUtils:265-268` |
| corps à plus de 512 blocs | téléportation à la première place valide, pas de marche | `:270-286` |
| navigateur du citoyen occupé | `Busy`, rien ne démarre ce tick | `EntityCitizenWalkToProxy:295` |
| aucun waypoint utilisable | chaîne vide ⇒ marche droit sur la cible | `AbstractWalkToProxy:306` |
| point de pose introuvable | la cible elle-même | `EntityUtils:274-277` |
| corps qui n'est pas à nous | rien n'est déplacé, et Java répond quand même « pas arrivé » | `:246-250`, `:175-180` |

## 5. Ce qui va dans `MANQUANT.md`

Sept entrées, chacune avec « voulu / ce que le port offre / fait à la place / coût » :

1. **la chaîne de puits du mineur** (`:99-231`) : `MinerLevel`, `MineNode`, `getLadderLocation`,
   `getCobbleLocation`, `OTHER_SIDE_OF_SHAFT` n'existent pas — la décision est portée, la chaîne non,
   et la marche retombe sur les waypoints de colonie, c'est-à-dire sur le repli que Java prend
   lui-même quand `getSpecializedProxy` rend `null` (`:237-240`) ;
2. **`getMinePos()` → `BuildingMiner`** : pas d'index position → hutte dans le port, donc l'appelant
   résout et le `Hut` porte `Option<Pos>` déjà résolu ;
3. **la colonie** : `getClosestColony` / `isCoordInColony` / `getWayPoints` — pas de carte de
   waypoints dans le port, et surtout le **chunk déchargé**, que Java charge et qu'un mod ne peut pas ;
4. **`checkValidSpawn`** : deux blocs de dégagement + sol `WALKABLE` à un ou deux blocs dessous,
   inexprimable sans `VoxelShape` → une question à l'appelant ;
5. **`tryMoveLivingToXYZ` et la porte du navigateur** : `mob_move_to` suffit pour le verbe, rien ne
   dit si un chemin est fini → deux faits de l'appelant (`navigation_done`, `ours`) ;
6. **la téléportation** : le verbe existe (`entity_teleport_to`), la décision (où, quand) est ici,
   le `+0.5` est `MIDDLE_BLOCK_OFFSET` ;
7. **« pas de chemin »** n'est pas une réponse de ces trois fichiers : il appartient à
   `pathfinding::plan` / `proxy_walk::plan_through`, et le rapport le dit au lieu d'inventer un
   refus.

## 6. Écarts assumés avec Java

1. **L'origine est refusée à l'entrée.** Java répond `false` depuis le fond du test d'arrivée, après
   avoir construit la chaîne, et se le fait redemander à chaque tick ; le port refuse avant, parce
   qu'une demande sans cible est un défaut d'appelant et que la reconstruire chaque tick le cache.
2. **`NoPoints::Unloaded`** est un refus que Java n'a pas : son `getChunkAt` charge le chunk
   (`ColonyManager:483`), `level_block_state` rend `None` (`host/levels.rs:324-330`). « Déchargé »
   et « dehors » sont deux faits différents et ne doivent pas se confondre.
3. **Le `tryMoveLivingToXYZ` inutile est abandonné** quand le second disque du `||` (`:210`) a déjà
   conclu « arrivé » : Java déplace le corps puis `walkWithProxy` arrête le navigateur au même tick
   (`:909`). Le port garde la réponse, jette le mouvement.
4. **Les distances sont en `i64`**, là où Java compare un `int` (qui déborde au-delà de 46 340
   blocs) à un `double`. Sous 46 340 blocs les deux sont identiques ; au-delà, le port ne déborde
   pas.
5. **L'ordre des waypoints est celui de l'appelant** : Java itère une `HashMap`, donc l'ordre de
   hachage, qui ne compte que pour une égalité de poids (`:283`). Trier le tableau rend la chaîne
   reproductible — c'est la demande de `entity_pathfinding` (`MANQUANT.md` §6).

Une précision qui n'est pas un écart mais qu'il faut écrire : **`Step::Teleport` n'est jamais
« arrivé »**. Le chemin direct n'est pris que sous vingt blocs (`MIN_RANGE_FOR_DIRECT_PATH = 400`,
`:22`) alors que la téléportation commence à 512 : elle n'est donc atteignable que sur un saut, où
Java rend `!onMove` quoi qu'il arrive (`:134-140`). Le « true » de Java pour une téléportation est
conservé là où il compte — `Arrival::arrived`, et les appelants de `EntityUtils` qui ne sont pas ce
proxy.

## 7. Tests

**46 tests**, tous des règles, aucun qui lise un monde réel : `fake::Floor` répond à la scanette.

| Fichier | Tests | Ce qu'ils fixent |
| --- | --- | --- |
| `choose.rs` | 14 | hauteur comptée ou non, porte du navigateur, points du citoyen même dehors, dehors/déchargé/sans waypoint, mineur, garde `PATROL_MINE`, garde d'une autre tâche, mine qui n'est pas une mine, entité générale sans spécialisation |
| `arrival.rs` | 10 | portée stricte, bornes 511/512/513, téléportation comptée comme arrivée, origine, point de pose trouvé ou replié, marche, téléportation prioritaire, citoyen occupé, corps qui n'est pas à nous |
| `spawn.rs` | 7 | départ, règle du voisin, ordre du plan, alternance des hauteurs, recouvrement des anneaux, sortie du monde, rayon nul |
| `proxy.rs` | 15 | direct sous vingt blocs, arrivée, premier saut, cible sans waypoint, téléportation sur un saut, chaîne qui avance, nouvelle cible, même cible, hors déplacement (les deux sens), saut hors déplacement, citoyen occupé, origine, sans colonie, `after`, mineur nommé |

## 8. Vérification

**Vert chez moi : 46 tests, 0 échec.** Mesuré sur une crate de sonde qui pointe par liens
symboliques sur les trois dossiers concernés (`pathfinding`, `entity_pathfinding`,
`pathfinding_proxy`) — ces trois modules n'importent **rien** du SDK ni du reste de la crate, donc la
sonde les compile tels quels, sans copie et sans rien modifier dans le dépôt :

```sh
mkdir -p ~/pp-probe/src && cd ~/pp-probe
printf '[package]\nname = "pp-probe"\nversion = "0.0.0"\nedition = "2024"\n' > Cargo.toml
printf 'pub mod entity_pathfinding;\npub mod pathfinding;\npub mod pathfinding_proxy;\n' > src/lib.rs
for d in pathfinding entity_pathfinding pathfinding_proxy; do
  ln -sfn ~/opencode-server/workspace/port-minecolonies/src/$d src/$d
done
flock -w 3600 ~/.port-build.lock bash -lc \
  'cd ~/pp-probe && PATH=$HOME/.cargo/bin:$PATH cargo test -j 2 --lib'
```

Résultat : `test result: ok. 227 passed; 0 failed; 0 ignored` — dont **les 46 de
`pathfinding_proxy`** (14 `choose`, 10 `arrival`, 7 `spawn`, 15 `proxy`).

**La crate entière est bloquée par un autre dossier.** `cargo test -j 2 --lib` sur
`port-minecolonies` ne passe pas, et **rien de l'erreur ne vient de ce module** :

```
src/raider_models/mesh.rs:574:58: error[E0609]: no field `name` on type `&mod_api::ModelPart`
```

`src/raider_models/` appartient à un autre agent et était encore en écriture pendant la vérification
(4 erreurs E0608/E0609 à 13:41, plus qu'une seule à 13:44). `rustc` rend **toutes** les erreurs de
la crate en une passe : aucune ne cite `pathfinding_proxy`, ce qui veut dire que ce module
type-check. Il suffira de relancer la commande du dépôt quand `raider_models` compilera :

```sh
ssh deb 'flock -w 3600 /home/zaccou/.port-build.lock bash -lc "cd
  /home/zaccou/opencode-server/workspace/port-minecolonies &&
  PATH=\$HOME/.cargo/bin:\$PATH cargo test -j 2 --lib pathfinding_proxy"'
```

La sonde `~/pp-probe` a été supprimée après la mesure : c'est un outil de diagnostic, pas un
artefact à garder, et son `target/` n'a rien à faire sur `/home`.
