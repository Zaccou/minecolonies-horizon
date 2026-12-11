# Ce que `/colony` ne peut pas faire, et pourquoi

`src/commands/` — l'arbre `/colony`, ses règles et ses phrases. Chaque entrée dit **ce que je
voulais faire**, **la ligne Java qui le fait**, et **ce que le port fait à la place**. Rien ici
n'est un oubli : ce sont les endroits où l'API, le record ou le périmètre du module ne portent pas
la donnée.

Les coûts qui ne sont *pas* des manques (`TextStyle` est écritable, `BlockPos` est résolu) sont
dans `RAPPORT_AUDIT.md` §4, pas ici.

---

## 1. La ligne « dernière visite » de `info`

**Java.** `CommandColonyInfo.java:56` :

```java
context.getSource().sendSuccess(() -> Component.literal(String.format(LAST_CONTACT_TEXT,
    colony.getLastContactInHours())), true);
```

`LAST_CONTACT_TEXT = "Last contact with Owner or Officer: %d hours ago!"` (`:27`).
`getLastContactInHours()` est calculé depuis `contactInHours`, un champ du record de colonie.

**Ce que je voulais faire.** La cinquième ligne de `info`, à sa place, avec la vraie valeur.

**Ce qui existe.** Rien : `crate::colony::Colony` n'a pas de champ de contact
(`colony/colonie.rs:211-228`), et `src/colony/MANQUANT.md:62` le dit déjà de son côté
(`packageManager.setLastContactInHours`, `NbtTagConstants.java:30`). Le port imprime quatre lignes
au lieu de cinq ; `src/commands/reply.rs` le déclare au-dessus de `info`.

**Ce qu'il faudrait.** Un `contact_in_hours` dans le record (module `colony`), alimenté par le
`PackageManager` au chargement du chunk de l'hôtel de ville.

## 2. Le dénominateur de `Citizens:`

**Java.** `CommandColonyInfo.java:51-52` : `Citizens: <count>/<max>`, où
`getMaxCitizens()` = `max(1, min(maxCitizens, min(maxCitizensFromResearch(), config.maxCitizenPerColony)))`
(`CitizenManager.java:503-506`).

**Ce qui existe.** `Citizens: <count>/<max>` : le plafond de logements est calculé sur
`colony.buildings` (`colony_buildings::housing::calculate_max_citizens`), puis borné par
`housing::max_citizens(housing, None, MAX_CITIZEN_PER_COLONY_DEFAULT)` — soit
`max(1, min(housing, 250))`, le défaut de `ServerConfiguration.java:129` (`reply.rs`, doc de
`citizen_max`).

**Ce qui reste.** La recherche : le record ne porte pas l'effet `CITIZEN_CAP`, donc `None` est
passé et la borne de recherche (`CitizenManager.java:515-519` :
`min(max(25, strength), config)`) ne s'applique pas. Elle change la réponse dès qu'une colonie
recherchée a un plafond de logements supérieur à cette borne — Java afficherait alors un maximum
plus bas. La configuration réelle (`server.toml`) n'est pas lue non plus : c'est le défaut 250
qui est appliqué et nommé dans la doc. Le record ne porte enfin ni le nombre de citoyens
assignés par bâtiment ni son mode d'embauche : `CountedBuilding` reçoit `0` et `Default`
(exact pour une résidence ou une taverne non verrouillée, pas pour les branches verrouillée ou
« work at home » de `calculateMaxCitizens`).

## 3. L'annuaire des joueurs, et qui est connecté

**Java, deux questions différentes.**

- `CommandAddOfficer.java:41` lit `GameProfileArgument.getGameProfiles(context, "playername")`,
  c'est-à-dire le cache de profils du serveur : `nom → uuid`, y compris pour un joueur
  **déconnecté**.
- `CommandAddOfficer.java:48` demande ensuite `getPlayerList().getPlayer(profile.getId())` : le
  joueur doit être **connecté**, sinon `COMMAND_PLAYER_NOT_FOUND` (`:51`).
- `CommandColonyInfo.java:49` et `CommandListColonies.java:102` affichent `getOwnerName()`, donc un
  nom, jamais un uuid.

**Ce que je voulais faire.** Les trois, sans deviner.

**Ce qui existe.**

- **Nom → uuid** : `Fleet::names`, rempli par l'appelant (`Fleet::with_name`). L'API n'a pas de
  cache de profils : `Players::player_by_name` ne rend qu'un joueur **connecté**, et
  `Players::player(uuid)` documente « a real online player by UUID ». Un membre déconnecté n'a donc
  pas de nom, et `info` l'affiche par son uuid — un vrai valeur, pas une devinette.
- **Qui est connecté** : `Fleet::with_online`, et `Fleet::is_online` répond `None` tant que
  l'appelant ne l'a pas déclarée. `None` n'est pas « personne » : c'est « je ne sais pas », et la
  règle de `:48` ne peut alors pas se déclencher. **Le câblage doit appeler `with_online` avec les
  joueurs du serveur**, sinon la seule partie de la règle qui manque reste inactive
  (`RAPPORT_AUDIT.md` D9).

## 4. La sauvegarde avant suppression

**Java.** `CommandDeleteColony.java:172` : `BackUpHelper.backupColonyData();` puis `:173` la
suppression, puis `:174` la phrase « Created backup and deleted colony %s. »
(`manual_en_us.json:420`).

**Ce que je voulais faire.** Rien d'autre que rendre la phrase vraie : soit le port sauvegarde, soit
il ne dit pas qu'il l'a fait.

**Ce qui existe.** `Effect::Delete { colony, buildings }`, et **le contrat écrit sur le variant** :
la sauvegarde vient d'abord, et un hôte qui la saute envoie une ligne fausse
(`rules.rs`, doc de `Effect::Delete`). Le module ne peut pas la faire : écrire un fichier de
sauvegarde demande un accès disque que l'API n'expose pas.

## 5. Le gestionnaire de colonies

**Java.** `IColonyManager` : `getAllColonies()` pour `list` (`CommandListColonies.java:64`),
`getColonyByWorld` (`ColonyIdArgument.java:107`), `getIColony(level, pos)` pour `@here`
(`:139`), `getIColonyByOwner` (`:120`), et `deleteColonyByDimension`
(`CommandDeleteColony.java:173`).

**Ce que je voulais faire.** Les cinq, sur des données réelles.

**Ce qui existe.** Un **gestionnaire** vit dans `src/manager/` (un autre module, écrit en parallèle
de cet audit) : `manager::index::Manager` porte `colonies()`, `record(id)`, `record_in(dimension,
id)`, `owner_at(dim, pos)`, `record_at`, `owned_by(uuid)` et les claims (`manager::claims::
ClaimBook`). Ce module-ci ne s'en sert pas, et ne peut pas : `commands` est une **couche de données
pure** (aucun hôte, aucun monde) et son entrée est `Fleet`, **construite par l'appelant**. C'est donc
au câblage de remplir la flotte depuis le `Manager`.

Tant qu'il ne le fait pas (`wiring.rs:36-40` dit encore « No index. Nothing enumerates the colonies
of a world », une phrase que `src/manager/` rend périmée) :

- `list` ne montre que ce que la flotte tient ;
- `@here` répond juste pour la position que le câblage a enregistrée (`Fleet::with_here`), et
  « inconnue » pour toute autre — jamais une supposition ;
- `Effect::Delete` et `Effect::Teleport` sont rendus à l'hôte : la suppression d'une colonie
  (`Manager::release_colony`) et le déplacement d'un joueur ne sont pas des opérations de ce module.

**Une conséquence sur les fixtures, qui n'est pas cosmétique.** Java enregistre un bâtiment par son
**type** (`AbstractBuilding.java:379` : `getBuildingType().getRegistryName().toString()`), et
l'hôtel de ville s'appelle `minecolonies:townhall` (`ModBuildings.java:37`). Les fixtures de ce
port écrivent `minecolonies:blockhuttownhall`, qui est le **bloc** de la hutte. `rules::is_town_hall`
lit les deux pour que la téléportation atterrisse quand même, mais une fixture qui dit `blockhut…`
n'est pas ce que Java aurait écrit : c'est aux modules qui les produisent (`colony/colonie.rs`,
`src/persistence/format.rs`, `src/building/instance.rs`) de trancher, pas à celui-ci.

## 6. La diffusion aux opérateurs

**Java.** `sendSuccess(supplier, true)` — le `true` est « broadcast to ops ». Presque toutes les
lignes de `info`, `list`, `delete`, `addOfficer` et de la téléportation passent par là.

**Ce qui existe.** `CommandResult.feedback`, documenté comme « messages received by the **source** »
(`crates/horizon-mod-vocab/src/command/mod.rs:199-208`). Il n'y a pas de canal de diffusion : un
opérateur ne lit pas ce qu'un autre joueur a tapé. C'est une absence du vocabulaire, pas un choix du
port.

## 7. Le fichier de langue

**Java.** Les clés `com.minecolonies.command.*` sont dans
`assets/minecolonies/lang/manual_en_us.json` (`:393-471`), et le client les traduit.

**Ce qui existe.** Chaque `Msg` porte sa clé **et** l'anglais de Java, recopié ligne à ligne
(`reply.rs`, `key::`) : c'est le seul texte qu'un joueur lira tant que les clés ne sont pas dans un
fichier de langue, et `src/commands/` n'a pas le droit d'en écrire un. Les clés du port
(`port_key::`) n'ont pas d'équivalent Java et attendent une traduction.

## 8. `Action` n'a pas de nom

**Java.** `Action` est un enum, et une ligne de refus nomme rarement l'action.

**Ce qui existe.** `colony::Action` n'a pas de `name()`, donc la ligne « Your rank (Friend) is not
allowed to %s here » écrit le `Debug` du variant (`EditPermissions`, `ManageHuts`). Le `Debug` d'un
enum est stable en pratique, mais c'est une dépendance de fait ; un `Action::name()` dans
`src/colony/permissions.rs` la supprimerait.

## 9. Les vingt-quatre sous-commandes que l'arbre n'a pas

**Java.** `EntryPoint.java:42-66` enregistre vingt-quatre nœuds dans `colony` : `addOfficer`,
`setRank`, `changeOwner`, `claim`, `showClaim`, `teleport`, `delete`, `canRaiderSpawn`, `raid`,
`home`, `list`, `setDeletable`, `reclaim`, `loadBackup`, `loadAllBackups`, `info`, `printStats`,
`resetStats`, `raidsInfo`, `chunks`, `rsReset`, `rsResetAll`, `setAbandoned`, `export`.

**Ce qui existe.** Les huit de `Subcommand::ALL`. Les autres ne sont pas des oublis du module mais
des modules absents : `claim` demande la carte de chunks, `raid` le gestionnaire de raids,
`rsReset` le système de requêtes, `loadBackup` le disque, `setRank` la résolution d'un rang par nom
**et** un opérateur (`CommandSetRank.java:23`, `:45-50`), `export` un fichier. `RAPPORT_AUDIT.md`
§7 liste ce que coûterait le plus proche d'entre eux.

## 10. Les rangs que la colonie ajoute

**Java.** `Permissions.addRank` (`:1053-1069`) laisse une colonie créer ses propres rangs, et
`CommandSetRank` les propose en suggestion (`:99-102`).

**Ce qui existe.** Les cinq rangs de `Rank::ALL` (`colony/permissions.rs`), et rien pour en créer :
`ChangePlayerRank` refuse déjà l'owner, mais un rang sur mesure demanderait un masque éditable, ce
que `colony` ne porte pas.
