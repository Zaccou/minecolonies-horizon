# MANQUANT — `src/entity_pathfinding/proxy_walk`

Ce que ce module voudrait faire et que le SDK ne permet pas — ou n'aide pas à
faire. Chaque entrée dit **ce que je voulais faire** (avec la ligne Java), **ce
que le SDK offre réellement** (avec la déclaration), **ce que j'ai fait à la
place**, et **ce que ça coûte**.

Déclarations citées : `.horizon/sdk/api/crates/horizon-mod-vocab/src/host/`,
SDK épinglé `4dc6455d` (`Cargo.toml`). Le module n'importe pas `mod_api` : il
rend des valeurs, l'appelant écrit.

---

## 1. Ouvrir la porte moi-même

**Voulu.** `AbstractPathJob.isPassable` laisse entrer dans une `DoorBlock`
quand `canEnterDoors` est vrai (`:1445`), et
`MinecoloniesAdvancedPathNavigate.java:152-155` met `canPassDoors`,
`canOpenDoors` et `enterDoors` à `true` pour un citoyen. À l'exécution, c'est le
navigateur de vanilla qui pousse la porte quand l'entité arrive dessus.

**Ce que le SDK offre — les verbes existent.**
`level_set_block(level, pos, state, flags)` (`host/levels.rs:902-909`,
`Result<bool, LevelWriteError>`), `block_state_id("minecraft:oak_door[facing=north,half=lower,open=true]")`
(`host/block_states.rs:25-31`), et deux interrupteurs de navigation :
`mob_set_can_open_doors(mob, value)` (`host/mobs.rs:342`) et
`mob_set_can_pass_doors` (`:352`).

**Fait à la place.** Le module ne pose pas le bloc : il rend un
[`Opening`](../proxy_walk/mod.rs) — la cellule (la moitié basse d'une porte, la
barrière elle-même) et la propriété `open=true` à écrire. Deux raisons, pas une
contrainte : le module reste sans appel hôte (comme tout `entity_pathfinding`,
donc testable sans jeu ni wasm), et `mob_set_can_open_doors` ne dit **pas quelle
porte** la recherche a traversée.

**Coût.** L'appelant doit ajouter la clé de bloc qu'il a lue (`oak` ou `spruce`)
et les autres propriétés de l'état. S'il préfère laisser le moteur pousser la
porte, il ignore les `Opening` et paie une porte fermée entre le plan et le
premier pas.

---

## 2. La cellule de tête d'un déplacement

**Voulu.** Java évalue un déplacement deux fois : `isPassable(x, y, z, parent,
head)` pour les pieds puis pour la tête (`AbstractPathJob.java:1493-1504`), et
les règles de trappe lisent `parentY + 1` quand `head` est vrai (`:1399-1404`).
Une trappe ouverte par laquelle on ne passe qu'avec la tête est un cas réel.

**Ce que le SDK offre.** Rien de plus : `WorldView::is_solid(pos)` et
`Proxy::is_solid(pos)` répondent cellule par cellule, sans savoir de quel
déplacement il s'agit, donc sans `head`. `level_block_state` (`levels.rs:304`)
rend un état, pas un contexte de déplacement.

**Fait à la place.** Les règles sont écrites pour la cellule des pieds
(`traverse`, la ligne `dY = m.into[1] - m.from[1]`) et un appelant qui veut la
tête refait l'appel avec `dY + 1`, ce que `plan_through` ne fait pas.

**Coût.** Une trappe qui ne laisse passer que la tête est refusée. C'est le sens
de la restriction, et c'est un refus nommé (`Deny::TrapdoorFacing`), pas un
chemin faux.

---

## 3. Le proxy du mineur

**Voulu.** `EntityCitizenWalkToProxy.getMinerProxy` (`:99-231`, 133 lignes) :
envoyer le mineur du fond du puits vers la surface (ou l'inverse) par une chaîne
de nœuds de galerie et de positions d'échelle, avec
`OTHER_SIDE_OF_SHAFT = 6` (`:29`) et `calculateNodes` (`:233-257`).

**Ce que le SDK offre.** Rien à voir : ce n'est pas une API manquante mais une
dépendance de module. Il faut `BuildingMiner` (`getLadderLocation`,
`getCobbleLocation`, `getPosition`), `MinerLevelManagementModule`
(`getCurrentLevel`, `getActiveNode`) et `MineNode` (`getStyle`,
`NodeType.SHAFT`, `getParent`), qui appartiennent aux ports `building` et
`jobs`.

**Fait à la place.** Rien : `waypoint::Waypoints` porte la chaîne générique
(`getProxy`, `fillProxyList`) et `MANQUANT` nomme la moitié spécialisée. Le
point d'entrée de Java, lui, est bien `getSpecializedProxy` d'abord puis
`getProxy` (`AbstractWalkToProxy.java:234-240`) : un appelant qui a la géométrie
du puits peut pousser ses nœuds avec la même liste.

**Coût.** Un mineur rentre chez lui par la marche ordinaire, sans le raccourci
d'échelle. `getProxy` donnera souvent la même réponse, plus lentement.

---

## 4. Le `Set` de points de la colonie

**Voulu.** `getWayPoints().keySet()` (`EntityCitizenWalkToProxy.java:55`) : Java
itère un `Set`, donc sans ordre garanti.

**Ce que le SDK offre.** Aucune collection ordonnée n'est imposée, mais le
problème n'est pas là — c'est que l'ordre de `HashSet` en Java n'est pas stable
entre deux exécutions, alors que la mémoire du port exige des règles
déterministes (`entity_pathfinding/MANQUANT.md` §6).

**Fait à la place.** `Waypoints::new(points: Vec<Pos>, care_about_y)` prend
l'ordre de l'appelant et départage à poids égal sur le premier rencontré.

**Coût.** Deux recherches sur le même monde rendent la même chaîne ici, et Java
peut en rendre une autre. C'est voulu, et documenté en tête de
`waypoint.rs`.
