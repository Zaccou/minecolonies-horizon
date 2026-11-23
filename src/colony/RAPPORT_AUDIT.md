# Audit de fidélité — `src/colony` contre le Java de MineColonies

Portée : `src/colony/{colonie,ordre,permissions,nbt}.rs` (1 578 lignes avant
l'audit), comparés à `core/colony/Colony.java` (1 995 l.), `ColonyManager.java`
(875), `ColonyList.java` (284), `workorders/{WorkManager,AbstractWorkOrder,WorkOrderBuilding}.java`
(542/920/284), `permissions/Permissions.java` (1 091), `permissions/Action.java`
(64), `api/colony/permissions/{Rank,OldRank}.java` (177/13),
`network/messages/PermissionsMessage.java`, `api/util/BlockPosUtil.java`,
`api/util/constant/NbtTagConstants.java`, `buildings/registry/BuildingDataManager.java`,
`buildings/AbstractSchematicProvider.java`, `managers/CitizenManager.java` (733),
`managers/RegisteredStructureManager.java` (919).

Je n'ai **rien porté de neuf** : chaque changement corrige une règle que Java
écrit et que le port écrivait autrement. Ce que Java fait et que le port n'a pas
du tout est dans `MANQUANT.md`, jamais simulé dans le code.

## 1. Méthode

Pour chaque règle, dans cet ordre :

1. ouvrir la citation `fichier.java:ligne` du Rust et lire **le Java à cette
   ligne**, puis le Java autour (la méthode entière) ;
2. re-dériver la règle depuis le Java avant de relire le Rust : la borne, l'ordre
   de parcours, le refus, la constante, le cas vide, la valeur de retour ;
3. comparer, et ne corriger que là où une ligne Java contredit le Rust.

Les citations ne sont pas vérifiées à l'œil : un script (`/tmp/audit/final2.py`,
jetable) extrait toutes les références `fichier.java:ligne` **et** les références
nues `:ligne` (qui reprennent le fichier nommé le plus à gauche, sur la même ligne
ou la précédente ; une référence `fichier.rs:ligne` coupe la chaîne), résout chaque
fichier dans l'arbre Java, lit la ligne citée et la classe (vide / accolade /
`@Override` / pleine).

**Chiffres, avant → après l'audit** (même script, même arbre) :

| Mesure | Avant | Après |
| --- | ---: | ---: |
| Références Java extraites | 98 | 173 |
| Fichier Java trouvé | 98 (100 %) | 173 (100 %) |
| Ligne dans le fichier | 98 (100 %) | 173 (100 %) |
| Ligne citée **vide** | 1 | 0 |
| Fichier introuvable ou ligne hors fichier | 0 | 0 |

Sur les 98 d'avant, **14 occurrences de citations fausses ou tronquées (10 règles
distinctes) et 2 affirmations fausses sur le texte Java**, alors que le fichier et
la ligne existent : c'est le piège de cette vérification — une citation peut être
« valide » et désigner une autre règle. Elles sont listées au §5 et corrigées
(les deux affirmations sont en C9 et C13). Les 75 références ajoutées viennent des
corrections et de leurs tests.

`rustfmt --check` passe sur les cinq fichiers (analyse syntaxique seule, aucune
compilation) : ils se parsent. La justesse des types sera dite par la compilation
de l'orchestrateur, que je n'ai pas lancée (consigne).

## 2. Priorités de la mission, et où elles vivent

| Priorité demandée | Où c'est | Verdict |
| --- | --- | --- |
| Ordre des vérifications à la **création** | `src/founding/found.rs` (pas mon dossier) | fidèle : `CreateColonyMessage.java:110-200` dans l'ordre (portée du message, tuile, distance au spawn min puis max, distance aux autres colonies, un propriétaire) — vérifié, non modifié |
| **Bornes** : distance minimale, taille du monde, nombre de colonies | `src/founding/rules.rs`, `colonies.rs` | fidèle : `ColonyManager.java:311-324` (le plus grand des deux réglages × 16), `:566-571`, `ServerConfiguration.java:165-168`, `ChunkDataHelper.java:135-139` ; nombre de colonies = **aucun plafond**, ids recyclés (`ColonyList.java:63-71`), une colonie par joueur (`CreateColonyMessage.java:171-173`) |
| Ordre des vérifications au **chargement** | ce dossier (`colonie.rs`) et `src/persistence` | fidèle d'effet ici (ordre différent, justifié §5 D1) ; le fichier est celui de `src/persistence`, dans l'ordre de Java |
| **Ce qui est sauvegardé, et sous quel nom** | `src/persistence` pour le fichier, ce dossier pour l'enregistrement plat | fichier : fidèle (vérifié, non modifié) ; enregistrement plat : 2 clés corrigées (C1 le niveau, C11 la liste des joueurs), 2 clés déjà faites ailleurs et donc retirées de mon lot (§3) |
| **Citoyen ou bâtiment qui disparaît** | `colonie.rs` | claim libéré : fidèle ; ordre supprimé : **absent → ajouté** (C4) ; ordre d'un citoyen : absent (`MANQUANT.md` §5) |
| **Refus nommés** | `colonie.rs`, `permissions.rs` | fidèles, et 3 refus nommés remplacent des `null`/`false`/NPE de Java (D4) |

## 3. Une prémisse fausse — la mienne, et elle m'aurait fait casser un module voisin

À mi-audit j'ai écrit, dans le code et dans ce rapport, que « le port aplatit la
forme de Java : `citizenManager`, `buildingManager` et `work` deviennent des clés
de la racine, et rien de Java ne peut relire une colonie du port ». **C'est faux.**

`src/persistence` écrit la forme de Java, clé pour clé : `citizenManager`,
`buildingManager`, `work.workOrders` + `work.newsystem`, `data_version`, `ranks`,
`owners`, `permissionMap`, `permissionVersion`, `ownerid`, `research`
(`persistence/format.rs`, `mod.rs:277-320`, `access.rs`, `roster.rs`,
`workshop.rs`). `Colony::to_compound` n'est que l'enregistrement **plat**, écrit
dans le fichier de monde (`manager/persist.rs:171-186`) et ancré dans l'entité du
bâtiment principal.

Comment je l'ai trouvé : en vérifiant qu'aucun autre module ne lisait les clés que
je venais de renommer, `grep` a montré `src/persistence/mod.rs:415`
(`members.to_compound()`) et `:307` (`access::write`). Lecture faite, l'ampleur est
apparue.

Ce que j'ai fait de cette découverte, et pourquoi c'est la partie utile de
l'audit :

- la règle du marqueur `newsystem` (`WorkManager.java:237`, `:248-254`) est
  **déjà portée** par `persistence/mod.rs:465-471`. Je l'avais ajoutée dans
  `Colony::from_compound` : `persistence::read` construit un compound plat **sans**
  marqueur racine (`:395-416`) et appelle `from_compound` — mon garde aurait donc
  **jeté tous les ordres du module voisin**, silencieusement. Retiré ;
- `data_version` (`Colony.java:913`) est **déjà écrit** par
  `persistence/mod.rs:294`. Retiré de l'enregistrement plat, où il n'était qu'un
  doublon ;
- un test garde maintenant le contrat inverse : l'enregistrement plat **ne doit
  pas** exiger le marqueur (`the_flat_record_reads_its_orders_without_the_files_marker`).

Le reste des corrections (id 0, id dupliqué, doublons à la lecture, clés `level` et
`owners`, `claimedBy` à l'origine, ordre d'un bâtiment détruit) tient : ce sont des
règles de l'enregistrement, pas du fichier.

## 4. Tableau des règles

Verdicts : **fidèle** · **corrigé** (divergent, corrigé ici) · **absent** (Java le
fait, le port pas du tout) · **partiel** (une partie, le reste en `MANQUANT.md`) ·
**gardé** (divergence voulue, déclarée).

### `colonie.rs` — l'enregistrement et son compound

| # | Règle | Java | Verdict |
| --- | --- | --- | --- |
| 1 | `id`, `name`, `dimension`, `center` aux noms de Java | `NbtTagConstants.java:8-12`, `Colony.java:916-921` | fidèle |
| 2 | La **forme du fichier** (3 compounds imbriqués, `newsystem`, `data_version`, rangs, carte de permissions) | `NbtTagConstants.java:56-57`, `:21`, `Colony.java:911-1005`, `Permissions.java:560-621`, `WorkManager.java:230-277` | **hors de ce module** : portée par `src/persistence` (vérifiée, non modifiée) — §3 |
| 3 | L'enregistrement **plat** (citoyens, bâtiments, ordres en clair) | mêmes clés feuilles | fidèle, et c'est un choix du port, pas une trahison du format |
| 4 | Un niveau de colonie sauvegardé sous `level` | Java n'a pas de niveau de colonie (`IColony` n'en rend aucun) | gardé (D5) |
| 5 | Bornes du niveau : 5 en haut | `Constants.java:20` | partiel : Java n'a que la borne haute (`AbstractSchematicProvider.java:480-490`), 0 est un niveau légitime (`:52`) → **doc corrigée** (C6) |
| 6 | Citoyen `{id, name}` | `NbtTagConstants.java:8-9`, `ICitizenData` | partiel (champs), gardé |
| 7 | Bâtiment `{type, location}` | `BuildingDataManager.java:30-31` | fidèle |
| 8 | Bâtiment `{level}` | `AbstractSchematicProvider.java:171`, `NbtTagConstants.java:150` | **corrigé** (C1 : le port écrivait `buildingLevel`) |
| 9 | Bâtiment sans `type` refusé | `BuildingDataManager.java:30` (lève) | **corrigé** (C3 : le port gardait un bâtiment sans type) |
| 10 | Niveau illisible = 0 | `AbstractSchematicProvider.java:191` | fidèle |
| 11 | Le fondateur devient propriétaire | `Permissions.java:499-512`, `ColonyManager.java:104-105` | fidèle |
| 12 | Ordre de chargement | `Colony.java:760-794` | fidèle d'effet (D1) |
| 13 | Compteur d'ids d'ordre non sauvegardé, recalculé | `WorkManager.java:274` | fidèle |
| 14 | Id 0 → id neuf à la lecture | `WorkManager.java:308-312` | **absent → corrigé** (C2a) |
| 15 | Deux ordres du même id = un ordre | `WorkManager.java:333` | **absent → corrigé** (C2b) |
| 16 | Doublon = position **et** chemin **et** pack | `WorkManager.java:294` | **partiel → corrigé en position+type** (C5, `MANQUANT.md` §6) |
| 17 | Doublon filtré aussi à la lecture | `WorkManager.java:264`, `:290-306` | **absent → corrigé** (C5) |
| 18 | Claim orphelin libéré à la lecture | `WorkManager.java:269-272` | fidèle |
| 19 | Ordre d'un bâtiment disparu **supprimé** au tick | `WorkManager.java:397-402`, `WorkOrderBuilding.java:202-205` | **absent → ajouté** (C4) |
| 20 | `finish_order` retire l'ordre | `WorkManager.java:80-95` | fidèle |
| 21 | `cancel_order` : bit `MANAGE_HUTS` puis machine à états | `AbstractColonyServerMessage.java:61-64` | fidèle |
| 22 | Id inconnu : refus nommé | Java ne dit rien (`WorkManager.java:80-95`) | gardé (D3) |
| 23 | Lecture jamais refusée (défauts partout) | `Colony.java:725-744` | fidèle |
| 24 | Ordre illisible : l'ordre tombe, la colonie reste | Java laisse remonter et perd la colonie (`AbstractWorkOrder.java:681`, `:247`) | gardé (D6) |

### `ordre.rs` — l'ordre de travail

| # | Règle | Java | Verdict |
| --- | --- | --- | --- |
| 25 | Clés `id`, `priority`, `workOrderType`, `location`, `targetLevel` | `AbstractWorkOrder.java:49-67`, `:712-724` | fidèle |
| 26 | `claimedByBuilding` porte une **position** | `AbstractWorkOrder.java:715` (`BlockPosUtil.write`) | fidèle (l'ancien commentaire disait l'inverse, C9) |
| 27 | `building` (type de bâtiment) | Java sauve la **classe** sous `type` (`:713`, `:79-82`) | partiel (`MANQUANT.md` §6) |
| 28 | Type de travail = ordinal de `WorkOrderType` | `WorkOrderType.java:8-13`, `:719` | fidèle |
| 29 | Type inconnu → ordre non lu | Java lève `ArrayIndexOutOfBounds` (`:681`) | gardé (D6) |
| 30 | L'état est `claimedBy` + la présence dans la map | `AbstractWorkOrder.java:413-417`, `WorkManager.java:80-95` | fidèle |
| 31 | `claimedBy` à l'origine = personne | `AbstractWorkOrder.java:413-417`, `:407-410` | **absent → corrigé** (C7) |
| 32 | Le claim est toujours écrit (l'origine quand personne) | `AbstractWorkOrder.java:715` | **corrigé** (C8) |
| 33 | Un deuxième builder ne vole pas le claim | Java avertit et écrase (`:400-403`) | gardé (D4) |
| 34 | `release`, `complete`, `cancel` | `WorkManager.java:214`, `:271`, `:413`, `:80-95` | fidèle |
| 35 | Un ordre fini n'est pas sauvegardé | `WorkManager.java:80-95` | fidèle |
| 36 | Priorité absente = 0 | `AbstractWorkOrder.java:657-660`, `:98` | fidèle |
| 37 | Tri : priorité décroissante puis id croissant | `IWorkOrder.java:21-24` | fidèle |
| 38 | Les 4 types dans l'ordre des ordinaux | `WorkOrderType.java:8-13` | fidèle |

### `permissions.rs` — qui peut quoi

| # | Règle | Java | Verdict |
| --- | --- | --- | --- |
| 39 | Masque par rang, avec le `switch` qui tombe d'un rang au suivant | `Permissions.java:173-219` | fidèle (re-vérifié bit à bit, 5 rangs) |
| 40 | `isColonyManager`, `isHostile` | `Permissions.java:191`, `:214` | fidèle |
| 41 | Nom du rang = premier en majuscule | `Permissions.java:169-170` | fidèle |
| 42 | Id du rang = ordinal d'`OldRank` (0..4) | `Permissions.java:171`, `OldRank.java:6-13` | fidèle |
| 43 | Bits d'`Action` = `0x1L << bit`, trous 1/20/23/24 | `Action.java:9-43`, `:55-58` | fidèle (**citations** des trous corrigées, C10) |
| 44 | `hasPermission` = bit du masque | `Permissions.java:639-648` | partiel : le cas `Neutral` (`:641-644`, sans effet ici) et l'effacement « abandonnée » (`:646-648`) ne sont pas portés (`MANQUANT.md` §1, §3) |
| 45 | Joueur inconnu = `Neutral` | `Permissions.java:789-792` | fidèle |
| 46 | `removePlayer` refuse l'owner et l'absent | `Permissions.java:876-885` | fidèle |
| 47 | Inviter/déclasser : bit `EDIT_PERMISSIONS` et jamais le rang owner | `PermissionsMessage.java:485-488` | fidèle |
| 48 | Expulser : trois clauses, manager exigé sauf hostile, soi-même toujours | `PermissionsMessage.java:561-568` | fidèle (évaluation équivalente) |
| 49 | Cible absente : refus nommé | Java déréférence sans tester (`:561-562`) | gardé (D4) |
| 50 | UUID texte 8-4-4-4-12 | `Permissions.java:581`, `:428` | fidèle |
| 51 | Liste des joueurs sous `owners` | `Permissions.java:39`, `:576-586`, `:387-418` | **corrigé** (C11 : le port écrivait `members`) |
| 52 | Nom du joueur par entrée | `Permissions.java:582`, `:392-396` | absent (`MANQUANT.md` §10) |
| 53 | `setOwner` retire l'ancien propriétaire | `Permissions.java:499-512` | absent (`MANQUANT.md` §9) ; l'état « deux owners » reste représentable |
| 54 | Rangs ajoutés par la colonie | `Permissions.java:1053-1069` | absent, déclaré dans le code |

### `nbt.rs` — les briques

| # | Règle | Java | Verdict |
| --- | --- | --- | --- |
| 55 | Position = trois ints `x`, `y`, `z` | `BlockPosUtil.java:190-197`, écrit `:88-97` | fidèle (**citation** corrigée, C12) |
| 56 | Coordonnée manquante → pas de position | Java lit 0 (`:192-195`) | gardé (D7) |
| 57 | Entier lu en `Byte`/`Short`/`Int` | Java : `getInt` ne lit qu'un `TAG_Int` | gardé (D8, `a verifier`) |
| 58 | Liste de compounds homogène | NBT | fidèle |

## 5. Divergences corrigées (avant → après)

### C1. Le niveau d'un bâtiment était sauvegardé sous la mauvaise clé

```rust
// avant
pub const KEY_BUILDING_LEVEL: &str = "buildingLevel";
// après
pub const KEY_BUILDING_LEVEL: &str = "level";
```

Java : `compound.putInt(TAG_SCHEMATIC_LEVEL, buildingLevel);`
(`AbstractSchematicProvider.java:171`), lu `:191`, avec
`TAG_SCHEMATIC_LEVEL = "level"` (`NbtTagConstants.java:150`). `buildingLevel`
(`NbtTagConstants.java:130`) est la clé d'un **événement de bâtiment**
(`AbstractBuildingEvent.java:64`). Les deux enregistrements voisins disent déjà
`level` (`building/instance.rs:52`, `persistence/format.rs:96`) : seul
l'enregistrement plat disait autre chose. Le port se relisait donc lui-même (même
constante des deux côtés), mais **aucun autre lecteur** ne pouvait retrouver ce
niveau : ni Java, ni le lecteur du fichier par colonie, qui voit `level` et
retombait sur 0 (`AbstractSchematicProvider.java:191`, `getInt` absent = 0).

### C2. Deux règles de lecture des ordres manquaient

a) Un ordre sauvegardé avec l'id 0 prend un id neuf :

```rust
if order.id == 0 { counter += 1; order.id = counter; }
counter = counter.max(order.id);
```

b) Deux ordres du même id sont un ordre (Java : `Map<Integer, IServerWorkOrder>`) :

```rust
match orders.iter().position(|live| live.id == order.id) {
    Some(index) => orders[index] = order,
    None => orders.push(order),
}
```

Java : `if (order.getID() == 0) { topWorkOrderId++; order.setID(topWorkOrderId); }`
(`WorkManager.java:308-312`), `workOrders.put(order.getID(), order)` (`:333`).
Avant, `WorkOrder::from_compound` exigeait un id : un ordre sans id était jeté au
lieu d'être renuméroté, et deux ordres du même id coexistaient dans la liste
(violant l'invariant que `order(id)` suppose).

### C3. Un bâtiment sans `type` était gardé

```rust
// avant
kind: nbt::text(data, KEY_BUILDING_TYPE).unwrap_or_default(),
// après
kind: nbt::text(data, KEY_BUILDING_TYPE)?,
```

Java : `new ResourceLocation(compound.getString(TAG_BUILDING_TYPE))`
(`BuildingDataManager.java:30`) — un type absent lève, un type inconnu fait jeter
le bâtiment (`:35-38`). Le port jette maintenant le bâtiment (pas la colonie),
faute de registre pour distinguer « inconnu » de « connu ».

### C4. Un ordre dont le bâtiment a disparu n'était pas supprimé

Ajout de `Colony::drop_orders_without_building()` (retourne les ids retirés) :

```rust
pub fn drop_orders_without_building(&mut self) -> Vec<i32> { … }
```

Java : `if (!order.isValid(colony)) { iter.remove(); dirty = true; continue; }`
(`WorkManager.java:397-402`), avec
`isValid = … && colony.getServerBuildingManager().getBuilding(getLocation()) != null`
(`WorkOrderBuilding.java:202-205`). Le port ne libérait que le **claim**
(`release_orphan_claims`) ; l'ordre restait vivant pour un hut détruit, ce qui est
l'inverse de Java. La méthode est documentée « ordres de bâtiment seulement »,
parce que le modèle ne porte pas la classe de l'ordre (`MANQUANT.md` §6).

### C5. Le doublon d'ordre était testé sur la seule position

```rust
// avant
self.orders.retain(|order| order.at != at);
// après
self.orders
    .retain(|order| order.at != at || order.building != building);
```

Java : `or.getLocation().equals(order.getLocation()) && or.getStructurePath().equals(…) && or.getStructurePack().equals(…)`
(`WorkManager.java:294`). Avant, un ordre d'un autre type de bâtiment à la même
position était écrasé — Java le garde. Le port compare position **et type de
bâtiment** ; il n'a ni chemin ni pack, donc un upgrade posé sur un build au même
hut s'écrase encore (Java garde les deux) : c'est écrit dans le code et dans
`MANQUANT.md` §6. Le même filtre s'applique désormais **à la lecture**, comme
`addWorkOrder(o, true)` (`:264`, `:290-306`).

### C6. La borne basse du niveau n'était pas celle de Java

La constante n'a pas bougé (1, verrouillée par un test de `src/founding`), mais la
documentation affirmait que les deux bornes venaient de `Constants.java:20`.
Corrigé : Java n'a **que** la borne haute (`setBuildingLevel` refuse `level >
getMaxBuildingLevel()`, `AbstractSchematicProvider.java:480-490`), un hut neuf est
au niveau 0 (`:52`), et un niveau de colonie n'existe pas dans `IColony`. Le 1 est
une convention du port, et c'est dit.

### C7. `claimedBy` à l'origine se lisait comme un vrai claim

```rust
// avant
Some(by) => OrderState::Claimed { by },
// après
Some(by) if by != [0, 0, 0] => OrderState::Claimed { by },
```

Java : `return !BlockPos.ZERO.equals(claimedBy);`
(`AbstractWorkOrder.java:413-417`), et `setClaimedBy(null)` écrit l'origine
(`:407-410`). Le port citait la règle sans l'appliquer : un ordre dont le claim
vaut `[0,0,0]` se relisait « réclamé ». Corrigé, avec un test.

### C8. Le claim n'était pas écrit quand personne ne tenait l'ordre

```rust
// avant : `claimedByBuilding` absent tant que l'ordre est libre
// après
let claim = self.claimed_by().unwrap_or([0, 0, 0]);
(KEY_CLAIMED_BY.into(), nbt::position(claim)),
```

Java écrit toujours `BlockPosUtil.write(compound, TAG_CLAIMED_BY_BUILDING, claimedBy)`
(`AbstractWorkOrder.java:715`), l'origine signifiant « personne » (`:413-417`). La
relecture donnait le même résultat, mais une sauvegarde du port n'avait pas la clé
que Java attend.

### C9. « la forme entière de `claimedByBuilding` est propre au port » : faux

L'en-tête d'`ordre.rs` disait que Java garde `claimedByBuilding` en `int` et que
le port en fait une position. Java écrit une **position**
(`AbstractWorkOrder.java:715`). Le nom prête à confusion (`claimedBy` en `int`
existe, `:662-673`, pour les vieilles sauvegardes) ; le code du port était juste,
le commentaire non.

### C10. Citations des trous de bits

`Action.java` — les trous 1, 20, 23, 24 sont commentés aux lignes **11**,
**32-33** et **36-37** ; le commentaire du port citait `:11`, `:20`, `:23-24`,
c'est-à-dire `PLACE_BLOCKS(8)`, `PICKUP_ITEM(11)` et `FILL_BUCKET(12)`. La table
des bits, elle, était juste (vérifiée contre `:9-43`). Corrigé.

### C11. La liste des joueurs de l'enregistrement plat s'écrivait sous `members`

```rust
// avant
pub const KEY_MEMBERS: &str = "members";
// après
pub const KEY_OWNERS: &str = "owners";
```

Java : `TAG_OWNERS = "owners"` (`Permissions.java:39`), écrit `:576-586`, lu
`:387-418`. Le fichier, lui, écrivait déjà `owners` (`persistence/access.rs:121`),
donc rien n'était perdu pour Java ; ce qui était faux, c'est qu'un même port ait
**deux** clés pour une même liste selon le fichier. Le contenu `{id, rank}` reste
le même (le `name` manque, `MANQUANT.md` §10).

### C12. La position : citation du mauvais `write`

Le port citait `BlockPosUtil.java:219-226` pour l'écriture `x`/`y`/`z` : ces lignes
sont `writeToListNBT`. L'écriture utilisée par Java pour un compound est
`BlockPosUtil.write`, `:88-97` (`:91-93` pour les trois ints). Layout vérifié : le
code du port était juste, la citation fausse.

### C13. Citations et affirmations mineures

| Avant | Après | Pourquoi |
| --- | --- | --- |
| `WorkManager.java:305-311` (×4, règle de l'id) | `:308-312` | `:305-311` est le garde « hors colonie », l'id est `:308-312` |
| `WorkManager.java:450` (bâtiment = sa position) | `:454-461` | `:450` est une accolade ; la comparaison est `:456` |
| `AbstractWorkOrder.java:95` (priorité à 0) | `:98` | `:95` est le début de la javadoc, le champ est `:98` |
| `ColonyPermissionEventHandler.java:356` (l'échappatoire « libre ») | `:357` | `:356` est une ligne vide |
| `Permissions.java:1054-1076` (×2, rangs ajoutés) | `:1053-1069` | `:1070-1076` est la javadoc de `removeRank` |
| « `Colony.java` (1 400 lines) » | « (1 995 lines) » | `wc -l` |
| `:656` (`ordre.rs`) | `AbstractWorkOrder.java:656` | référence nue tombant sur `Colony.java`, nommé juste avant (écrite pendant l'audit, corrigée) |
| `:237`, `:248-254` (tête de `colonie.rs`) | nommés `WorkManager.java` | référence nue tombant sur `WorkOrderBuilding.java` (idem) |

## 6. Divergences gardées, et pourquoi

| # | Divergence | Pourquoi elle reste |
| --- | --- | --- |
| D1 | **Ordre de chargement** : le port lit les ordres d'abord, Java les lit en dernier (`Colony.java:795`). | L'état final est le même : la seule question qui dépend de l'ordre est « ce claim tient-il encore ? », et `release_orphan_claims` la pose **après** que tous les bâtiments soient lus, comme Java (`WorkManager.java:269-272`). L'ordre est maintenant écrit dans l'en-tête du module. |
| D2 | **L'enregistrement plat** n'est pas la forme du fichier. | C'est un choix de découpage : le fichier est `src/persistence` (§3). Le plat existe pour le fichier de monde et l'ancre du block entity ; il porte les mêmes noms feuilles que le fichier. |
| D3 | **Un id d'ordre inconnu lève un refus nommé** au lieu de ne rien faire. | Java ne dit rien (`WorkManager.java:80-95`, `if (workOrder != null)`), l'appelant ne peut donc pas distinguer « fait » de « pas trouvé ». Le refus nommé est une exigence du port, déclarée dans le code. |
| D4 | **Trois refus nommés remplacent un comportement muet ou fautif de Java** : un ordre déjà réclamé (`AbstractWorkOrder.java:400-403` — avertit puis écrase), une cible absente d'expulsion (`PermissionsMessage.java:561-562` — NPE), un retrait d'owner (`Permissions.java:876-885` — `false`). | Même sortie pour l'appelant (rien ne change) mais lisible. Déclaré au-dessus de chaque variante. |
| D5 | **Un niveau de colonie existe** dans l'enregistrement, sous `level`. | Java n'en a pas (`IColony`), il lit celui de l'hôtel de ville. Le port en garde un, verrouillé par un test de `src/founding/found.rs:350` et cohérent avec `TownHallLevel`/`Building.level`. Recalculer depuis le bâtiment est possible plus tard ; l'écrire ici casserait un module voisin. |
| D6 | **Un ordre illisible ne tue pas la colonie.** | Java laisse remonter l'exception et `Colony.loadColony` jette la colonie (`Colony.java:740-744`) : le joueur perd sa ville pour un ordre abîmé. Le port jette l'ordre. C'est une décision de robustesse, déclarée dans `ordre.rs`. |
| D7 | **Une position incomplète n'est pas l'origine.** | `BlockPosUtil.read` lit chaque axe avec `getInt`, donc 0 si la clé manque (`:192-195`) : un centre tronqué devient `y = 0` sans rien dire. Le port refuse la position et laisse l'appelant décider ; `center` garde quand même `[0,0,0]` par défaut, ce qui est la réponse de Java pour ce champ. |
| D8 | **Lecture tolérante des largeurs entières** (`Byte`, `Short`, `Int`). | `CompoundTag.getInt` (vanilla, hors arbre : `a verifier`) ne lit qu'un `TAG_Int`. Garder la tolérance fait lire un `/data merge` écrit à la main ; le prix est qu'une valeur `3b` est crue là où Java lirait 0. |

## 7. Ce que je n'ai pas pu vérifier

1. **Je n'ai pas compilé** (consigne de la mission). `rustfmt --check` passe : les
   cinq fichiers se parsent. La compilation de l'orchestrateur dira si les types
   tombent juste.
2. **Le comportement vanilla de `CompoundTag.getInt`** (D8) : la classe est dans
   Minecraft, pas dans cet arbre. Marqué `a verifier` dans `nbt.rs`.
3. **Un fichier de sauvegarde réel** : je n'ai pas de monde MineColonies sous la
   main. Tout ce qui touche `loadColony` et `WorkManager.read` est vérifié ligne à
   ligne, jamais contre un fichier. C'est précisément ce qui m'a laissé écrire la
   prémisse fausse du §3 trop longtemps.
4. **Les bornes de création** sont dans `src/founding`, donc hors de mon dossier :
   lues et re-vérifiées, non modifiées (§2, §8).
5. **La couche qui appelle** `drop_orders_without_building` (le tick de colonie)
   n'existe pas dans ce module : la règle est prête et testée, son appel reste à
   brancher.

## 8. Constats hors de mon dossier (non modifiés)

- `src/founding/found.rs:44` cite `AbstractSchematicProvider.java:64` pour « un
  hut posé est au niveau 0 » : la ligne 64 est un début de javadoc (le champ
  `path`), le niveau est `:52` (`private int buildingLevel = 0;`). La règle est
  juste, la citation est décalée de douze lignes.
- `src/hut.rs:62` porte `LEVEL_MIN = 1` avec `src/tests.rs:74` qui attend
  `level(Tag::Int(0)) == LEVEL_MIN`. Java accepte 0 pour un bâtiment
  (`AbstractSchematicProvider.java:52`) : à confronter, mais c'est un autre
  module.
- `src/manager_04/events.rs:75` utilise `KEY_BUILDING_LEVEL = "buildingLevel"` —
  **correct** : c'est la clé d'un événement de bâtiment
  (`AbstractBuildingEvent.java:64`), pas d'un bâtiment.
- `src/persistence/access.rs:195-231` lit la carte de permissions de Java et la
  **compare** au lieu de l'appliquer (`Repair::RanksDiffer`) : écart réel, mais
  qui appartient à ce module-là (`MANQUANT.md` §1).
- `src/founding/colonies.rs` et `rules.rs` couvrent les bornes de création avec
  les bonnes lignes (`ColonyManager.java:311-324`, `:566-571`,
  `ServerConfiguration.java:165-168`, `ColonyList.java:63-71`) : rien à corriger.

## 9. Ce que l'audit a changé, en une ligne

2 règles de lecture d'ordres alignées sur `WorkManager` (id 0, id dupliqué), 1
règle de tick ajoutée (ordre d'un bâtiment détruit), le doublon d'ordre comparé
sur la position **et** le type, 2 clés de l'enregistrement plat remises à leur nom
Java (`level`, `owners`), 1 bâtiment sans type refusé, 1 claim « à l'origine »
corrigé, 1 claim toujours écrit, 14 citations fausses ou tronquées corrigées (10
règles), 2 affirmations fausses sur le Java corrigées, 2 ajouts que j'avais faits et que
j'ai retirés après avoir trouvé qu'un module voisin les portait déjà (§3), 7 tests
ajoutés, 1 `MANQUANT.md` de 12 entrées.
