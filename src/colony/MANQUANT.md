# Ce que Java fait ici et que le port ne fait pas

Re-mesuré sur la base **6a937a41** (2026-12-11) : les onze sections (§1-§11)
et le tableau du §0 ont été revérifiés une par une sur cet arbre.
**3 tenaient** (§1, §10, §11 — seules les lignes ont bougé), **0 fermée**,
**8 reformulées** (§2, §3, §4, §5, §6, §7, §8, §9) : dans chaque cas la
règle, le chemin ou le périmètre avait bougé sous la section, sans que le
manque disparaisse. Chaque entrée donne la ligne Java, ce que le port fait,
et ce qui manque encore. **Là où une règle n'est pas portée, le code ne
prétend pas l'appliquer.**

## 0. Où vit la forme sauvegardée (avant de dire qu'elle manque)

L'audit avait d'abord conclu à tort que « le port aplatit la forme de Java ».
C'est faux : la forme de Java est écrite ailleurs, et ce module ne doit pas
la doubler.

| Quoi | Où | Java |
| --- | --- | --- |
| Le **fichier** d'une colonie (`citizenManager`, `buildingManager`, `work` + `newsystem`, `data_version`, `ranks`, `owners`, `permissionMap`, `permissionVersion`, `ownerid`, `research`) | `src/persistence/format.rs`, `src/persistence/mod.rs:318`, `src/persistence/access.rs`, `src/persistence/roster.rs`, `src/persistence/workshop.rs` | `Colony.java:911-1005`, `:760-795`, `Permissions.java:560-621`, `WorkManager.java:230-277` |
| Le **monde** (`{colonies: […]}`) et les deux clés que Java écrit par colonie (`abandoned`, `autoDelete`) | `src/manager/persist.rs:175` (`write`) | `Colony.java:993`, `:996`, `ColonyManager.java:586-600` |
| Le **bâtiment** (pack, chemin, miroir, coins, hauteur, modules) | `src/building/instance.rs:132` | `AbstractSchematicProvider.java:163-186` |
| L'**enregistrement plat** d'une colonie : identité, niveau, citoyens, bâtiments, ordres, membres | `src/colony` (ce dossier) | mêmes clés feuilles que Java |

Conséquence pratique : une divergence de **format** se corrige dans
`src/persistence` ou `src/building`, pas ici. Ce module ne possède que les
règles du record (compteurs, claims, doublons, transitions, permissions).

## 1. Les masques de permissions de Java : comparés, jamais appliqués

`loadPermissions` applique au rang les `flags` relus (`rank.addPermission(...)`,
`Permissions.java:353-378`). Le port lit ces `flags` et les **compare** à sa
table stock (`src/persistence/access.rs:220-244`, dans `read` à `:154`), en
signalant `Repair::RanksDiffer` (`src/persistence/access.rs:242`) — il ne
les adopte pas, parce que `Rank` ici est un `enum` à masque calculé
(`src/colony/permissions.rs:26`, `Rank::mask` `:83`), sans état modifiable.

**Ce qu'il faudrait faire** : `Rank` comme valeur (id + masque mutable) et
`alterPermission` / `canAlterPermission` (`Permissions.java:303-323`), ce qui
touche aussi `Rank::allows` (`src/colony/permissions.rs:104`) et
`Members::may` (`:298`). Décision de modèle, à prendre avec
`src/persistence` ; non fait ici pour ne pas créer un second propriétaire
des masques.

## 2. Deux clés de permissions que le fichier n'écrit pas : `owner`, `fully_abandoned`

Java écrit le **nom** du propriétaire sous `owner` (`Permissions.java:610-613`,
relu `:420-423`) et l'état « entièrement abandonnée » sous `fully_abandoned`
(`:619`, relu `:438-445`). `write`
(`src/persistence/access.rs:99`) écrit `ranks` (`:133`), `owners` (`:134`),
`permissionMap` (`:135`), `permissionVersion` (`:137`) et `ownerid` (`:142`)
et s'arrête là : ni l'un ni l'autre. La table des clés non lues de
`src/persistence/format.rs:627` nomme les deux (`:663-664`).

Conséquence : un fichier du port relu par MineColonies montre une colonie
sans nom de propriétaire (`getOwnerName` retombe alors sur la liste des
joueurs, `Permissions.java:894-907`) et une colonie jamais « abandonnée »
au sens de Java, donc sans l'effacement de permissions du §3.

## 3. L'état « abandonnée » : la condition existe, aucun appelant ne la donne

`Permissions.hasPermission` accorde presque tout à tout le monde quand
`fullyAbandoned` est vrai (`Permissions.java:646-648`), avec un masque
construit une fois dans le bloc statique (`:60-74`) : tout sauf
`EDIT_PERMISSIONS`, `MANAGE_HUTS`, `TELEPORT_TO_COLONY`, `EXPLODE`,
`RALLY_GUARDS`. L'état lui-même vient de `checkFullyAbandoned`
(`:438-445`) et repart à faux dès qu'un owner ou un officier est ajouté
(`:772-775`).

La **condition** et le **masque** sont portés, mais pas dans ce module :
`policy::fully_abandoned`
(`src/permissions_api/policy.rs:352`, propriétaire `[abandoned]` et aucun
officier), `policy::abandoned_allows` (`:299`, tout sauf cinq) et la clause
dans `Rules::may` (`:418-419`). Ce qui manque, c'est l'appelant qui calcule
le fait : les cinq points de câblage de `permissions_api` passent
`abandoned: false` en toutes lettres
(`src/permissions_api/gestures.rs:157`, `src/permissions_api/entities.rs:201`,
`src/permissions_api/clicks.rs:191`, `src/permissions_api/items.rs:143`,
`src/permissions_api/damage.rs:123`), faute de nom de propriétaire à lire
dans le record (§2) — `src/permissions_api/gestures.rs:25` le dit.

Côté colonie, `Rank::allows` et `Members::may` restent au seul masque
(`src/colony/permissions.rs:104`, `:298`), et le record ne porte ni l'état
ni la clé (§2). **Conséquence inchangée** : une colonie abandonnée est
traitée comme une colonie vivante, donc plus fermée que Java.

## 4. Le compteur d'ids de citoyens

`CitizenManager.topCitizenId` n'est **pas** sauvegardé : il est recalculé au
chargement comme le maximum des ids relus (`CitizenManager.java:195`), et
`removeCivilian` ne le fait jamais reculer (`:377-407`). Le record de
colonie n'a toujours **aucun compteur** : seul `last_order_id` existe
(`src/colony/colonie.rs:285`), et `Citizen::new(id, name)` laisse
l'appelant choisir l'id (`src/colony/colonie.rs:143`) — rien n'empêche deux
citoyens du même id dans le record.

Hors de ce module, l'embauche calcule l'id au fil de l'eau :
`wiring::next_citizen_id` (`src/wiring.rs:292`) rend `max(ids) + 1` sur la
liste **courante**, appelé par `src/hire.rs:212`. Ce n'est pas le compteur
de Java : recalculé à chaque embauche, il rend l'id du citoyen le plus
récemment retiré dès que c'est lui qui portait le maximum, là où le
compteur en mémoire de Java ne recule jamais pendant la session.

**Ce qu'il faudrait faire** : un `last_citizen_id` dans le record, recalculé
à la lecture (comme `last_order_id`, `src/colony/colonie.rs:575`) et
incrémenté par un `add_citizen(name)` qui ne lit jamais la liste. Non fait
ici parce que ce module ne crée aucun citoyen : la création vit dans la
couche des citoyens, qui doit posséder le compteur.

## 5. `clearWorkForCitizen` : la règle existe, l'appelant est client

Quand un citoyen est retiré, Java libère les ordres réclamés par **son
bâtiment de travail** (`WorkManager.java:207-219`, appelé par
`CitizenManager.removeCivilian:396`). **La règle est portée** :
`clear_work_for` (`src/manager_08/work.rs:502`) — sa doc (`:496-501`) cite
`WorkManager.java:205-218`, son corps filtre `order.claimed_by() != Some(hut)`
puis `order.release()`. Elle est réexportée (`src/manager_08/mod.rs:87`) et
testée (`src/manager_08/work.rs:871`, `:877`).

Ce qui manque, c'est **l'appelant** : `Worker::fire`
(`src/entity/worker.rs:213`) n'appelle rien d'autre que
`residents.remove`, et `clear_work_for` n'a **aucun appelant de production**
(la définition, le réexport et deux tests sont ses seules occurrences).
Le chemin de Java est le retrait d'un citoyen poussé par la fenêtre de
gestion de la hutte (`AbstractAssignedCitizenModule.removeCitizen`, `:41`) —
du client, donc hors SPEC (`SPEC.md:28`). Pas de ticket de port à ouvrir
pour la règle : elle est là, seule la fenêtre qui la déclencherait manque.

## 6. La classe d'un ordre, et tout ce qu'elle entraîne

Java sauvegarde la **classe** de l'ordre sous `type` (`"building"`,
`"decoration"`, `"miner"`, `"plantationField"`,
`AbstractWorkOrder.java:79-82`, écrit `:713`, relu `:240-248`) et, avec elle :

| Champ | Clé | Java |
| --- | --- | --- |
| pack + chemin de structure | `structurePack`, `structurePath` | `:54-55`, écrit `:716-717` |
| rotation, miroir | `rotation`, `isMirrored` | `:59-60`, écrit `:721-722` |
| niveau courant | `currentLevel` | `:61`, écrit `:723` |
| nom personnalisé | `customName`, `customParentName`, `parentTranslationKey` | `WorkOrderBuilding.java:23-25` |

La **classe** est désormais portée par le record de colonie :
`WorkOrder.payload` (`src/colony/ordre.rs:137`), écrit sous `type` par
`write_payload` (`src/workorders_core/order.rs:153`) ; le payload
`Building` porte les trois noms (`Names`,
`src/workorders_core/order.rs:223`). Le reste ne l'est **pas** dans ce
record : `pack`, `path`, `rotation`, `mirrored`, `current_level` vivent sur
`workorders_core::Order` (`src/workorders_core/order.rs:237`, champs
`:248-253`), et le pont depuis le record de colonie les laisse à leur
défaut — pack et chemin vides, `rotation: 0`, `mirrored: false`,
`current_level: 0` (`src/workorders_core/order.rs:369-381`).

Trois règles en dépendent toujours :

1. **les doublons** : Java remplace un ordre seulement si position **et**
   chemin **et** pack coïncident (`WorkManager.java:294`) ; le port compare
   position et type de bâtiment (`src/colony/colonie.rs:384`, divergence
   nommée dans sa doc `:365-375`), donc il écrase un upgrade posé sur un
   build au même hut que Java garderait ;
2. **`isValid`** : seuls les ordres de bâtiment meurent avec leur bâtiment
   (`WorkOrderBuilding.java:202-205`) ; un ordre de décoration ou de mineur
   est toujours valide (`AbstractWorkOrder.java:640-645`).
   `drop_orders_without_building` (`src/colony/colonie.rs:472`) applique le
   test à **tous** les ordres, sans regarder le payload — sa doc (`:465-469`)
   dit encore « le modèle ne porte aucune classe », ce que le payload
   dément sur la forme, pas sur le geste ;
3. **la lecture d'un type inconnu** : Java lève (`:681`, `:247`) et perd la
   colonie entière ; le port jette l'ordre et garde la colonie
   (`src/colony/ordre.rs:256-269`, divergence déclarée, gardée).

## 7. Le refus « hors de la colonie » (`OUT_OF_COLONY`) : porté, non câblé

Un ordre ajouté à la main hors du territoire de la colonie est **refusé**
avec un message au joueur (`WorkManager.java:301-305`) après avoir calculé
les coins du plan et l'appartenance de chaque chunk
(`isWorkOrderWithinColony`, `:337-370`).

Le refus **existe** : `manager_08::work::add`
(`src/manager_08/work.rs:424`) refuse `AddRefusal::OutOfColony` (`:270`,
`:435-436`) via `within_colony` (`:383`), coins et propriétaire de chunk
fournis par l'appelant (`Site`, `:288`) — `Footprint` et `ClaimBook`
répondent là où l'ancien texte disait « rien dans l'API de mod ». Mais il
n'a **aucun appelant de production** (seuls les tests de
`src/manager_08/mod.rs:215` et `:222` l'appellent), et le chemin que la
production emprunte, `Colony::place_order`
(`src/colony/colonie.rs:376-393`), continue d'accepter toute position et
de rendre un `i32`, pas un `Result`.

**Ce qu'il faudrait faire** : brancher un appelant de production sur
`work::add` avec les coins du plan, ou porter le refus dans `place_order`.
Tant que ni l'un ni l'autre n'est fait, un ordre hors territoire passe dès
qu'il ne transite pas par `manager_08`.

## 8. Le registre des bâtiments : tenu côté persistence, pas côté colonie

Java crée un bâtiment à partir de son nom de registre et **jette** celui
dont le nom est inconnu (`BuildingDataManager.java:30-38`). Le port tient
maintenant ce registre, mais pas ici : `Kind::from_path` dans
`src/building/instance.rs:451` rend `None` sur un type inconnu, et la
lecture persistence jette l'entrée en la nommant
(`Repair::BuildingDropped`, `src/persistence/workshop.rs:83`, testé
`:250`). La liste légère de ce module reste aveugle en lecture autonome :
`Building::from_compound` (`src/colony/colonie.rs:235`) garde tout
bâtiment dont le `type` est présent, sans registre pour trancher ; c'est
`check_identity` (`src/persistence/workshop.rs:157`), côté fichier, qui
refuse ensuite un écart de kind ou de niveau entre les deux listes.

Il manque aussi tout le reste du NBT d'un bâtiment (`serializeNBT`,
`AbstractSchematicProvider.java:163-186`) : pack, chemin, miroir,
`corner1`, `corner2`, `height`, rotation. Le parent, lui, est porté
(`src/building/instance.rs:132`). Ces données vivent dans
`crate::building`, pas ici.

## 9. `setOwner` et `setOwnerAbandoned` : la règle est dans les commandes

Le propriétaire d'une colonie change en un seul endroit :
`Permissions.setOwner` retire l'ancien (`players.remove(getOwner())`,
`Permissions.java:501`) avant d'installer le nouveau (`:506`), ce qui
garantit **un** propriétaire. `setOwnerAbandoned` (`:517-529`) en installe
un au hasard et marque la colonie abandonnée.

Côté record, rien n'a bougé : `Members::set` (`src/colony/permissions.rs:270`)
reste sans garde — deux `Owner` sont représentables dans le type, état que
Java ne produit jamais, et aucun `Members::set_owner` n'existe dans ce
module. La règle **est** appliquée, mais un étage plus haut, dans les
commandes : `grant::set_owner` (`src/colony_commands/grant.rs:90`) émet
l'effet, et l'écriture reconstruit la liste sans l'ancien propriétaire
(bras `SetOwner`, `src/colony_commands/grant.rs:144-155`), appliquée par le
câblage (`src/wiring.rs:812`). Le cas « abandonné » suit le même chemin
(`Effect::Abandon`, `src/colony_commands/grant.rs:157-172`).

**Ce qui reste à faire ici** : `Members::set_owner(player)` qui retire
l'owner courant puis pose le nouveau, avec un test que deux owners
n'existent pas — pour que le record lui-même ne puisse pas représenter ce
que Java interdit, au lieu de compter sur chaque appelant pour reconstruire
la liste à la main.

## 10. Le nom du joueur dans la liste des membres

Java écrit `{id, name, rank}` par joueur (`Permissions.java:580-584`) et
lit le nom pour l'avoir quand le cache de profils n'en donne pas
(`:392-396`). Le port écrit `{id, rank}` — ici (`Members::to_compound`,
`src/colony/permissions.rs:354`) comme dans
`src/persistence/access.rs:123-132` : un `u128` n'a pas de nom, et le cache
de profils est un appel hôte qui n'existe pas dans l'API de mod.

**Ce qu'il faudrait faire** : porter le nom avec l'id (une `Members` dont la
valeur est `(rang, nom)`), ou accepter qu'un joueur sans profil en cache
soit anonyme jusqu'à ce qu'il se connecte.

(Le rang écrit **par nom** avant `permissionVersion` 3,
`Permissions.java:398-406`, lui, est déjà lu :
`src/persistence/access.rs:259`.)

## 11. Ce qui reste de la colonie dans `Colony.write`

Écrit par `src/persistence` (`write`, `src/persistence/mod.rs:318`) :
`data_version` et l'identité (`:335-349`), les rangs, la liste des joueurs
et la carte de permissions (`src/persistence/access.rs:99`), les citoyens
(`roster::write`, `src/persistence/roster.rs:56`), les bâtiments
(`workshop::write`, `src/persistence/workshop.rs:38`), les ordres et
`newsystem` (`written_work`, `src/persistence/mod.rs:550`), la recherche
(`written_research`, `src/persistence/mod.rs:621`). Écrit par
`src/manager/persist.rs:175` : `abandoned` (Java `Colony.java:993`) et
`autoDelete` (`:996`).

**Non porté, et hors du périmètre de ce module** (chacun est un gestionnaire
à part) : `pack`/style (`:995`), la couleur d'équipe et le drapeau
(`:997-998`), `lastOnlineTime` (`:999`), le style de texture et de nom
(`:1000-1001`), `day` (`:1002`), les *waypoints* (`:965-973`), les blocs et
positions libres (`:976-991`), le `requestManager` (`:994`), les événements
et statistiques (`:953-954`), les quêtes (`:956`), les raids, les tombes
(`:946`), les visiteurs (`:938`), les animaux (`:942`), les connexions
(`:1009`), le temps de mercenaire et d'enfant (`:923-925`), et
`fully_abandoned` / `owner` (le nom) côté permissions (`:619`, `:610-613`).
