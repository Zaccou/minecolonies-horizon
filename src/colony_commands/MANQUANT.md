# MANQUANT — `src/colony_commands/`

Ce que les 22 commandes de `core/commands/colonycommands/` font en Java et que le port ne
peut pas faire, avec la ligne qui le prouve et ce que coûte le trou. Rien ici n'est
« pas encore » : chaque entrée est une primitive qui n'existe pas dans cette crate, ou une
décision de périmètre assumée.

---

## 1. Le « chunk capability » n'existe pas, et le seuil compare un autre nombre

**Java.** `CommandClaimChunks.java:54-59` et `CommandReclaimChunks.java:46-50` lisent
`CHUNK_STORAGE_UPDATE_CAP` — une capacité du monde (`IChunkmanagerCapability`) qui met en
file les claims des chunks **non chargés** — et répondent `0` quand elle manque. Puis
`:61-65` compare `chunkManager.getAllChunkStorages().size()` à `CHUNKS_TO_CLAIM_THRESHOLD`
= 5 000 (`api/util/constant/Constants.java:68`) : c'est la **file d'attente**, pas le
nombre de chunks réclamés.

**Ce qui existe.** `crate::manager::claims::ClaimBook`, un dictionnaire
`(dimension, chunk) → ChunkClaims` sans file d'attente : un claim est écrit tout de suite.

**Ce que le port fait.** Il compare `ClaimBook::len()` — le nombre de chunks que le monde
suit — au même seuil. Ce sont **deux nombres différents** : sur un serveur où 4 999 chunks
sont réclamés et 6 sont en attente, Java refuse et le port accepte ; l'inverse existe
aussi. Le refus porte un nom (`Refusal::ClaimMaxChunks`) et affiche les deux valeurs, donc
l'écart est lisible, mais il n'est pas corrigeable sans la file.

**Ce qu'il faudrait.** Une `PendingClaims` dans `crate::manager`, alimentée par le hook de
chargement de chunk, et un `claims().pending()` à comparer.

---

## 2. `chunkstatus` ne peut pas lire les tickets de chunk

**Java.** `CommandColonyChunks.java:36-39` parcourt `colony.getLoadedChunks()` et lit
`context.getSource().getLevel().getChunkSource().chunkMap.getDistanceManager().tickets`
— un champ **privé** de Minecraft, indexé par `ChunkPos.asLong`. `:58` imprime les types
de ticket trouvés.

**Ce que le port fait.** Les deux premières lignes (identifiant, nom, nombre de chunks
réclamés) et rien d'autre. Le SDK n'expose aucun équivalent de `DistanceManager`, et aucune
ligne de `crates/` ne le fera sans une surface d'API neuve.

**Conséquence assumée.** La ligne `Ticket types: ` est absente. Java ne la traduit pas non
plus : ce n'est pas une clé du fichier de langue, donc le joueur lit le littéral.

---

## 3. `resetStats` : aucun gestionnaire de statistiques

**Java.** `CommandColonyResetStats.java:33` appelle `colony.getStatisticsManager().clear()`,
puis parcourt les modules de chaque bâtiment à la recherche d'un `BuildingStatisticsModule`
(`:36-57`) et vide son `BuildingStatisticsManager`.

**Ce qui existe.** Rien. `crate::colony::Colony` n'a pas de champ de statistiques, et
`crate::building::behaviour::modules` nomme bien la classe `BuildingStatisticsModule`
(`modules.rs:169`) mais ne la porte pas : c'est une table de noms de classes, pas un
gestionnaire. `src/ui_window_13` porte la **vue** de l'onglet, pas les données.

**Décision.** La commande est refusée avec `Refusal::Unsupported` et sa raison. Écrire un
gestionnaire de statistiques pour une commande que personne ne lance serait du code mort ;
l'ordre est nommé dans `RAPPORT.md` §2.

**Ce qu'il faudrait.** `colony/statistiques.rs` (un `BTreeMap<String, i64>` par colonie et
par bâtiment) plus un `Effect::ClearStatistics` pour que le port puisse l'écrire.

---

## 4. `export`, `loadBackup`, `loadAllColoniesFromBackup` : pas de système de fichiers

**Java.** `BackUpHelper.exportColony` (`:487-540`) écrit un zip avec `java.nio`,
`loadColonyBackup` (`:404-461`) relit un `<world>/minecolonies/colony<id>.dat`, et
`loadAllBackups` (`:380-402`) liste le dossier des sauvegardes.

**Ce qui existe.** Un mod wasm n'a pas de `std::fs`. La sauvegarde du port est un
`Compound` dans le block entity de l'hôtel de ville (`crate::wiring`, *Where a colony
lives*).

**Décision.** Les trois sont refusées avec leur raison. Leur **syntaxe** et leur
**précondition** sont portées et testées : un opérateur qui tape `export 7` lit une phrase
qui explique pourquoi, pas un silence.

**Ce qu'il faudrait.** Une surface d'API d'écriture de fichier dans le SDK, ou un canal de
sauvegarde côté hôte (le launcher) — hors périmètre de cette crate.

---

## 5. `Citizens: n/max` : le dénominateur n'est pas dans le record

**Java.** `CommandColonyPrintStats.java:52-54` et `CommandColonyInfo.java:51-52` impriment
`n/max`, où `getMaxCitizens()` = `max(1, min(maxCitizens, min(maxCitizensFromResearch(),
config.maxCitizenPerColony)))` (`CitizenManager.java:503-506`).

**Ce qui existe.** Le nombre de citoyens (`Colony.citizens.len()`) et rien d'autre : le
terme « logement » vient du gestionnaire de citoyens, la recherche d'un arbre qui n'est pas
dans le record, et la config du serveur n'est pas lue ici.

**Décision.** `Citizens: n`, sans dénominateur — et c'est **la même décision que
`src/commands/reply.rs:262-269`**, qui l'a prise pour `info`. Un dénominateur réduit à la
seule config serait un chiffre faux avec un nom juste.

---

## 6. `printStats` imprime le **type** du bâtiment, Java imprime le nom du schéma

**Java.** `CommandColonyPrintStats.java:104` concatène `building.getSchematicName() +
building.getBuildingLevel() + " pos:" + building.getPosition().toShortString()`.
`getSchematicName()` est le nom du **blueprint** (`DefaultBuildingInstance.java:15`, `:46`),
pas le type.

**Ce qui existe.** `crate::colony::Building` a trois champs : `kind` (le type),
`at` et `level`. Le blueprint n'est pas dans le record.

**Conséquence.** La ligne est
`minecolonies:townhall3 pos:0, 70, 0` là où Java écrirait `townhall1` + `3`. Le lecteur
obtient le type et le niveau ; la concaténation sans espace est conservée.

---

## 7. `claiminfo` imprime le type du bâtiment, Java imprime sa clé de traduction

**Java.** `CommandShowClaim.java:103` : `Component.translatable(building.getBuildingDisplayName())`
— une **clé** (`com.minecolonies.coremod.gui.building.…`) que le fichier de langue traduit.

**Ce qui existe.** Le type (`Building.kind`). Le port n'a pas de table de noms d'affichage
par type.

**Conséquence.** La ligne `ID: 7 Building: minecolonies:townhall` remplace
`ID: 7 Building: Town Hall`. Le reste de la commande (identifiant, position, les deux
orthographes de « Unknown pos ») est fidèle.

---

## 8. Le rayon de claim d'une caserne dépend de ses tours

**Java.** `BuildingBarracks.getClaimRadius` (`:162-183`) rend **3** quand toutes ses tours
sont de niveau 4 ou plus, **2** sinon. `BuildingBarracksTower.getClaimRadius` rend 0 parce
que la caserne réclame pour elle (`:94-97`).

**Ce qui existe.** `crate::building::behaviour::claim_radius(Kind, level)` rend le 2
conservateur pour une caserne et 0 pour une tour, et
`claim_radius_with_towers(level, tower_levels)` prend la liste des niveaux de tours en
argument.

**Ce qui manque.** Le lien caserne → tours : `crate::colony::Building` n'a pas de champ
`parent` (Java le garde dans `AbstractSchematicProvider`, un NBT absent du record).
`reclaimchunks` réclame donc 2 pour une caserne dont les tours sont hautes : cinq chunks de
rayon en moins sur quatre côtés.

**Ce qu'il faudrait.** Un `parent: Option<[i32; 3]>` sur `Building`, rempli au placement, et
un `claim_radius_with_towers` appelé avec les niveaux des tours.

---

## 9. Aucun `PackageManager` : ni « important players », ni `markDirty`

**Java.** `CommandAddOfficer.java:54` ajoute le nouveau gradé à
`colony.getPackageManager().addImportantColonyPlayer(...)` (le mécanisme qui garde les
chunks d'une colonie chargés autour de ses joueurs), et `CommandCanRaiderSpawn.java:41`
appelle `colony.markDirty()`.

**Ce qui existe.** Rien : ni gestionnaire de paquets, ni drapeau « dirty » (le
`raid::Manager` de `manager_03` en a un, `mark_dirty`, qui est sa propre affaire).

**Conséquence.** L'`Effect` de `canSpawnRaiders` porte la valeur et l'ancienne ; le
`markDirty` est au caller (`Effect::SetRaiderEvents`, doc). Pour `addOfficer`, c'est le
module délégué qui décide — et `src/commands/MANQUANT.md` §5 le nomme déjà.

---

## 10. `getLastContactInHours` vient du gestionnaire, pas du record

**Java.** `CommandColonyPrintStats.java:59` et `CommandColonyInfo.java:56` lisent
`colony.getLastContactInHours()`, un `int` du `PackageManager` (`ColonyPackageManager.java`).

**Ce qui existe.** `crate::manager::Manager::hours(id) -> Option<i32>`, alimenté par
`Attendance`. Le record `Colony` ne le porte pas.

**Conséquence.** `printStats` lit le gestionnaire (c'est la même valeur, à la même
granularité d'heure) et imprime `0` quand le gestionnaire n'a pas d'entrée — ce que Java
imprime pour une colonie jamais contactée.

---

## 11. Les drapeaux de diffusion ne sont pas modélisés

**Java.** `sendSuccess(supplier, true)` diffuse aux opérateurs, `false` ne le fait pas :
`printStats` envoie **toutes** ses lignes en `false` (`CommandColonyPrintStats.java:133`),
les douze autres commandes en `true`.

**Ce qui existe.** `Answer { success, lines, effect }` : pas de drapeau de diffusion.

**Conséquence.** Le wiring qui envoie `answer.lines` doit savoir que `printStats` ne se
diffuse pas. C'est une ligne de doc dans `report.rs` et une note ici, pas une règle
testable.

---

## 12. Les rangs personnalisés d'une colonie ne sont pas nommables

**Java.** `CommandSetRank.java:59-66` parcourt `colony.getPermissions().getRanks().values()`
— les cinq rangs de base **plus** ceux qu'une colonie peut ajouter
(`Permissions.java:1053-1069`).

**Ce qui existe.** `Rank::ALL`, les cinq rangs de base. `crate::colony::permissions` dit
explicitement que le port ne les ajoute pas (`Rank::ALL`, doc).

**Conséquence.** `setRank 7 Bo Architecte` refuse avec `RankUnknown` même si la colonie
Java avait créé ce rang. Le refus est nommé et le message de Java (« Rank does not exist »)
est conservé.

---

## 13. L'uuid du propriétaire abandonné est fixe, celui de Java est aléatoire

**Java.** `Permissions.setOwnerAbandoned` (`:523`) écrit `ownerUUID = UUID.randomUUID()` :
personne ne peut détenir l'identité, et elle change à chaque abandon.

**Ce qui existe.** `grant::ABANDONED_OWNER = u128::MAX`, une constante documentée.

**Conséquence.** Aucune règle ne lit cette valeur, sauf `owner_name`, qui rend
`[abandoned]` — le nom que Java stocke (`:522`) et que le record du port ne peut pas
stocker (`Members` ne garde que des rangs). Deux colonies abandonnées partagent donc le même
uuid dans le port, ce qui est sans effet observable.
