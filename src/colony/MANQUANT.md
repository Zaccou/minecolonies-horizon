# Ce que Java fait ici et que le port ne fait pas

Écrit pendant l'audit de fidélité de `src/colony` (voir `RAPPORT_AUDIT.md`).
Chaque entrée donne la ligne Java, ce que le port voulait faire, et ce qui
manque pour le faire. **Rien de cette liste n'est simulé dans le code** : là où
une règle n'est pas portée, le code ne prétend pas l'appliquer.

## 0. Où vit la forme sauvegardée (avant de dire qu'elle manque)

L'audit a d'abord conclu à tort que « le port aplatit la forme de Java ». C'est
faux : la forme de Java est écrite ailleurs, et ce module ne doit pas la doubler.

| Quoi | Où | Java |
| --- | --- | --- |
| Le **fichier** d'une colonie (`citizenManager`, `buildingManager`, `work` + `newsystem`, `data_version`, `ranks`, `owners`, `permissionMap`, `permissionVersion`, `ownerid`, `research`) | `src/persistence/format.rs`, `mod.rs`, `access.rs`, `roster.rs`, `workshop.rs` | `Colony.java:911-1005`, `:760-795`, `Permissions.java:560-621`, `WorkManager.java:230-277` |
| Le **monde** (`{colonies: […]}`, `chunkClaims`) et les deux clés que Java écrit par colonie (`abandoned`, `autoDelete`) | `src/manager/persist.rs:163-198` | `Colony.java:993`, `:996`, `ColonyManager.java:586-600` |
| Le **bâtiment** (pack, chemin, miroir, coins, hauteur, modules) | `src/building/instance.rs` | `AbstractSchematicProvider.java:163-186` |
| L'**enregistrement plat** d'une colonie : identité, niveau, citoyens, bâtiments, ordres, membres | `src/colony` (ce dossier) | mêmes clés feuilles que Java |

Conséquence pratique : une divergence de **format** se corrige dans
`src/persistence` ou `src/building`, pas ici. Ce module ne possède que les règles
du record (compteurs, claims, doublons, transitions, permissions).

## 1. Les masques de permissions de Java : comparés, jamais appliqués

`loadPermissions` applique au rang les `flags` relus (`rank.addPermission(...)`,
`Permissions.java:353-378`) : un owner qui a coché `ACCESS_HUTS` pour `Neutral`
dans la GUI retrouve ce droit au chargement. Le port lit ces `flags` et les
**compare** à sa table stock (`persistence/access.rs:195-231`), en signalant
`Repair::RanksDiffer` — il ne les adopte pas, parce que `Rank` ici est un `enum`
à masque calculé (`Rank::mask`), sans état modifiable.

**Ce qu'il faudrait faire** : `Rank` comme valeur (id + masque mutable) et
`alterPermission` / `canAlterPermission` (`Permissions.java:303-323`), ce qui
touche aussi `Rank::allows` et `Members::may`. Décision de modèle, à prendre avec
`src/persistence` ; non fait ici pour ne pas créer un second propriétaire des
masques.

## 2. Deux clés de permissions que le fichier n'écrit pas : `owner`, `fully_abandoned`

Java écrit le **nom** du propriétaire sous `owner` (`Permissions.java:610-613`,
relu `:420-423`) et l'état « entièrement abandonnée » sous `fully_abandoned`
(`:619`, relu `:438-445`). `persistence/access.rs::write` écrit `ranks`,
`owners`, `permissionMap`, `permissionVersion`, `ownerid` (`:97-144`) et s'arrête
là : ni l'un ni l'autre.

Conséquence : un fichier du port relu par MineColonies montre une colonie sans nom
de propriétaire (`getOwnerName` retombe alors sur la liste des joueurs,
`Permissions.java:894-907`) et une colonie jamais « abandonnée » au sens de Java,
donc sans l'effacement de permissions du §3.

## 3. L'état « abandonnée » et son effacement des permissions

`Permissions.hasPermission` accorde presque tout à tout le monde quand
`fullyAbandoned` est vrai (`Permissions.java:646-648`), avec un masque construit
une fois dans le bloc statique (`:60-74`) : tout sauf `EDIT_PERMISSIONS`,
`MANAGE_HUTS`, `TELEPORT_TO_COLONY`, `EXPLODE`, `RALLY_GUARDS`. L'état lui-même
vient de `checkFullyAbandoned` (`:438-445`) et repart à faux dès qu'un owner ou un
officier est ajouté (`:772-775`).

Le port n'a ni `fullyAbandoned`, ni la notion de colonie abandonnée
(`packageManager.setLastContactInHours`, `NbtTagConstants.java:30`) : `Rank::allows`
ne répond que sur le masque. **Conséquence** : une colonie abandonnée est traitée
comme une colonie vivante, donc plus fermée que Java.

## 4. Le compteur d'ids de citoyens

`CitizenManager.topCitizenId` n'est **pas** sauvegardé : il est recalculé au
chargement comme le maximum des ids relus (`CitizenManager.java:195`), et
`removeCivilian` ne le fait jamais reculer (`:377-407`). Le port laisse l'appelant
choisir l'id d'un `Citizen` (`Citizen::new(id, name)`) : rien n'empêche deux
citoyens du même id, et un id libéré peut être réutilisé, ce que Java ne fait
jamais.

**Ce qu'il faudrait faire** : un `last_citizen_id` recalculé à la lecture (comme
`last_order_id`) et un `add_citizen(name)` qui l'incrémente. Non fait ici parce
que le module ne crée aucun citoyen : la création vit dans la couche des
citoyens, qui doit posséder le compteur.

## 5. `clearWorkForCitizen` : un citoyen qui disparaît libère son ordre

Quand un citoyen est retiré, Java libère les ordres réclamés par **son bâtiment
de travail** (`WorkManager.java:207-219`, appelé par
`CitizenManager.removeCivilian:396`). Le port n'a pas cette règle : son `Citizen`
ne porte pas de bâtiment de travail (c'est `ICitizenData.getWorkBuilding()`,
absent de ce module).

**Ce qu'il faudrait faire** : une méthode
`Colony::release_claims_of(work_building: [i32; 3])` qui libère les ordres dont
`claimed_by() == work_building`, appelée par la couche citoyens au retrait. La
comparaison est celle de Java, seul le porteur du bâtiment manque.

## 6. La classe d'un ordre, et tout ce qu'elle entraîne

Java sauvegarde la **classe** de l'ordre sous `type` (`"building"`,
`"decoration"`, `"miner"`, `"plantationField"`, `AbstractWorkOrder.java:79-82`,
écrit `:713`, relu `:240-248`) et, avec elle :

| Champ | Clé | Java |
| --- | --- | --- |
| pack + chemin de structure | `structurePack`, `structurePath` | `:54-55`, écrit `:716-717` |
| rotation, miroir | `rotation`, `isMirrored` | `:59-60`, écrit `:721-722` |
| niveau courant | `currentLevel` | `:61`, écrit `:723` |
| nom personnalisé | `customName`, `customParentName`, `parentTranslationKey` | `WorkOrderBuilding.java:23-25` |

Le port n'a que le **type de travail** (build/upgrade/repair/remove) et un
`building: String` (le chemin de registre du bâtiment). Trois règles en dépendent :

1. **les doublons** : Java remplace un ordre seulement si position **et** chemin
   **et** pack coïncident (`WorkManager.java:294`) ; le port compare position et
   type de bâtiment, donc il écrase un upgrade posé sur un build au même hut que
   Java garderait ;
2. **`isValid`** : seuls les ordres de bâtiment meurent avec leur bâtiment
   (`WorkOrderBuilding.java:202-205`) ; un ordre de décoration ou de mineur est
   toujours valide (`AbstractWorkOrder.java:640-645`). C'est pourquoi
   `drop_orders_without_building` est documenté « ordres de bâtiment seulement » ;
3. **la lecture d'un type inconnu** : Java lève (`:681`, `:247`) et perd la
   colonie entière ; le port jette l'ordre et garde la colonie (divergence
   déclarée, gardée).

## 7. Le refus « hors de la colonie » (`OUT_OF_COLONY`)

Un ordre ajouté à la main hors du territoire de la colonie est **refusé** avec un
message au joueur (`WorkManager.java:301-305`) après avoir calculé les coins du
plan et l'appartenance de chaque chunk (`isWorkOrderWithinColony`, `:337-370`).
Le port n'a pas ce refus : `place_order` accepte toute position.

**Ce qu'il faudrait faire** : un `Result` qui refuse, et une source pour les coins
du plan (`StructurePacks.getBlueprint`) et l'owner d'un chunk
(`ColonyUtils.getOwningColony`) — deux choses qui n'existent pas dans l'API de
mod (`a verifier` : rien dans `.horizon/sdk/api/crates/` ne donne les coins d'un
plan ni le propriétaire d'un chunk sur le serveur).

## 8. Le registre des bâtiments

Java crée un bâtiment à partir de son nom de registre et **jette** celui dont le
nom est inconnu (`BuildingDataManager.java:30-38`) ; un bâtiment sans `type`
lève même avant, à la construction de la `ResourceLocation`. Le port, sans
registre, ne peut pas distinguer un type inconnu d'un type connu : il garde tout
bâtiment qui a un `type` (chaîne non vide) et une `location`.

Il manque aussi tout le reste du NBT d'un bâtiment (`serializeNBT`,
`AbstractSchematicProvider.java:163-186`) : pack, chemin, miroir, `corner1`,
`corner2`, `height`, rotation, parent. Ces données vivent dans `crate::building`,
pas ici.

## 9. `setOwner` et `setOwnerAbandoned`

Le propriétaire d'une colonie change en un seul endroit :
`Permissions.setOwner` retire l'ancien (`players.remove(getOwner())`,
`Permissions.java:501`) avant d'installer le nouveau (`:506`), ce qui garantit
**un** propriétaire. `setOwnerAbandoned` (`:517-529`) en installe un au hasard et
marque la colonie abandonnée.

Le port n'a que `Members::set(player, Rank::Owner)`, sans garde : deux `Owner`
sont représentables, état que Java ne produit jamais. **Ce qu'il faudrait
faire** : `Members::set_owner(player)` qui retire l'owner courant puis pose le
nouveau, avec un test que deux owners n'existent pas. Non ajouté ici (ce serait
une API neuve d'un module qui n'en a pas l'appelant) ; la règle et la ligne sont
prêtes.

## 10. Le nom du joueur dans la liste des membres

Java écrit `{id, name, rank}` par joueur (`Permissions.java:580-584`) et lit le
nom pour l'avoir quand le cache de profils n'en donne pas (`:392-396`). Le port
écrit `{id, rank}` — ici (`Members::to_compound`) comme dans
`persistence/access.rs:121-131` : un `u128` n'a pas de nom, et le cache de profils
est un appel hôte qui n'existe pas dans l'API de mod.

**Ce qu'il faudrait faire** : porter le nom avec l'id (une `Members` dont la
valeur est `(rang, nom)`), ou accepter qu'un joueur sans profil en cache soit
anonyme jusqu'à ce qu'il se connecte.

(Le rang écrit **par nom** avant `permissionVersion` 3, `Permissions.java:398-406`,
lui, est déjà lu : `persistence/access.rs:234-280`.)

## 11. Ce qui reste de la colonie dans `Colony.write`

Écrit par `src/persistence` : `data_version` (`:913`), l'identité (`:916-921`),
la liste des joueurs, les rangs et la carte de permissions (`:928`), les citoyens
(`:936`), les bâtiments (`:932`), les ordres et `newsystem` (`:951`), la
recherche (`:962`). Écrit par `src/manager/persist.rs` : `abandoned` (`:993`) et
`autoDelete` (`:996`).

**Non porté, et hors du périmètre de ce module** (chacun est un gestionnaire à
part) : `pack`/style (`:995`), la couleur d'équipe et le drapeau (`:997-998`),
`lastOnlineTime` (`:999`), le style de texture et de nom (`:1000-1001`), `day`
(`:1002`), les *waypoints* (`:965-973`), les blocs et positions libres
(`:976-991`), le `requestManager` (`:994`), les événements et statistiques
(`:953-954`), les quêtes (`:956`), les raids, les tombes (`:946`), les visiteurs
(`:938`), les animaux (`:942`), les connexions (`:1009`), le temps de mercenaire
et d'enfant (`:923-925`), et `fully_abandoned` / `owner` (le nom) côté
permissions (`:619`, `:610-613`).
