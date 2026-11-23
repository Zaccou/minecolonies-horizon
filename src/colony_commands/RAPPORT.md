# RAPPORT — `src/colony_commands/` (les 22 commandes de colonie)

23/11/2026. Source : `/home/zaccou/opencode-server/workspace/minecolonies-src/src/main/java/com/minecolonies/core/commands/colonycommands/`
— **22 fichiers, 1 997 lignes**, plus `core/commands/commandTypes/` (les trois préconditions),
`CommandArgumentNames.java`, `arguments/{ColonyIdArgument,MultiColonyIdArgument}.java`, et
`entryPoint.java:42-66` pour l'ordre et les littéraux.

Sept fichiers de code, deux de documentation :

| Fichier | Lignes | Rôle |
| --- | ---: | --- |
| `mod.rs` | 2 256 | vocabulaire (`Refusal`, `Authority`, `Subcommand`, `Spec`), `Source`, `Session`, parseur, `run`, `home`, résolution de colonie |
| `grant.rs` | 494 | `setRank`, `setowner`, `setAbandoned` + `apply` (l'écriture de référence) |
| `chunk.rs` | 658 | `claim`, `reclaimchunks`, `claiminfo`, `chunkstatus` |
| `raids.rs` | 557 | `raid`, `raidhistory` |
| `reply.rs` | 632 | les phrases, clés de langue et littéraux de Java |
| `flags.rs` | 237 | `setDeleteable`, `canSpawnRaiders` |
| `report.rs` | 342 | `printStats` |
| `MANQUANT.md` | — | 13 primitives absentes, avec la ligne Java |
| `RAPPORT.md` | — | ce fichier |

**83 tests**, 5 176 lignes de Rust au total (doc de source et tests compris). Le brief visait
700 à 1 000 lignes : **ce n'est pas tenable avec la règle « chaque règle porte sa source »** —
chaque commande porte deux à six citations `fichier.java:ligne`, et 22 commandes × 35 lignes
de test font déjà 770 lignes de test. Je livre la mesure plutôt qu'un chiffre tenu en coupant
les sources.

---

## 1. Les prémisses fausses du brief

### P1 — « les commandes qui touchent les chunks doivent s'accorder avec `src/colony` »

**C'est faux : `src/colony` ne connaît aucun chunk.** Ce module porte le *record* — `Colony`,
`Building`, `Citizen`, `Members`, `Rank`, les ordres de travail — et son `MANQUANT.md` ne
nomme même pas les claims. Les claims vivent dans **`src/manager/claims.rs`** (`ClaimBook`,
`ChunkClaims`, `RemoveOutcome`) et les règles de distance dans
**`src/manager/proximity.rs`** (`Proximity`, `chunks_in_range`, `may_claim`, `Reach`).

Le port s'accorde donc avec `crate::manager::claims` et `crate::manager::proximity` — les
seuls endroits qui répondent « qui possède ce chunk ». Vérifié par lecture de
`src/manager/index.rs:281-395` (`claim_ground`, `release_ground`, `release_colony`,
`insert_claims`) et de `claims.rs:75-330`. Aucune primitive de claim n'a été réécrite : les
quatre commandes de chunk calculent **la boîte de chunks** (règle pure, testable) et rendent
un `Effect` que le wiring applique au `Manager`.

### P2 — « une dizaine seulement est nommée ailleurs »

**Exact pour cinq, pas une dizaine.** Les cinq déjà portées dans `src/commands/` sont
`info` (`Subcommand::Info`), `list` (`List`), `teleport` (`Teleport`, mot `tp` + alias),
`delete` (`Delete`) et `addOfficer` (`Add`, mot `add` + alias). Les 17 autres ne sont nommées
nulle part.

### P3 — « 22 fichiers »

Exact (`wc -l` = 1 997). Le sous-dossier `requestsystem/` (`CommandRSReset`,
`CommandRSResetAll`) n'est **pas** dans ces 22 lignes : ce sont deux nœuds de plus dans
`EntryPoint.java:63-64`, hors périmètre, et aucune commande du port ne les couvre.

### P4 — « le port doit refuser les 22 ou les couvrir »

Il y a une troisième issue, et c'est la bonne pour cinq : **déléguer**. `src/commands/` a déjà
porté ces cinq commandes avec leurs règles (son `RAPPORT_AUDIT.md` D2 a même corrigé le rang
demandé par `addOfficer`). Les re-porter aurait été une deuxième copie du même Java, et la
deuxième copie dérive toujours. `Subcommand::delegated()` nomme le module, `run` refuse avec
`Refusal::Delegated`, et un test tient les deux tables ensemble (`mod.rs`, test
`five_commands_are_the_sibling_modules_and_are_refused_with_its_name`).

---

## 2. Les 22 commandes, une par une

`C` = couverte ici (règle portée et testée), `D` = déléguée, `R` = refusée avec sa raison.

| # | Fichier Java | Mot | Verdict | Pourquoi / où |
| ---: | --- | --- | --- | --- |
| 1 | `CommandAddOfficer` | `addOfficer` | **D** | `src/commands/Subcommand::Add` (rang manager, liste des connectés, `OFFICER_RANK_ID`) |
| 2 | `CommandSetRank` | `setRank` | **C** | `grant::set_rank` — `IMCOPCommand`, joueur en ligne exigé, rang lu au 2ᵉ mot, `addPlayer` sans garde de propriété |
| 3 | `CommandChangeOwner` | `setowner` | **C** | `grant::set_owner` — `IMCColonyOfficerCommand`, l'ancien propriétaire **sort** de la liste (`Permissions.java:513`) |
| 4 | `CommandClaimChunks` | `claim` | **C** | `chunk::claim` — `IMCOPCommand`, `range` 0..=10, plafond `maxColonySize`, seuil de chunks, `forceOwnerChange = true` |
| 5 | `CommandShowClaim` | `claiminfo` | **C** | `chunk::claim_info` — `IMCOPCommand`, aucune colonie : lit un chunk et ses trois champs |
| 6 | `CommandTeleport` | `teleport` | **D** | `src/commands/Subcommand::Teleport` (interrupteur `canPlayerUseColonyTPCommand`) |
| 7 | `CommandDeleteColony` | `delete` | **D** | `src/commands/Subcommand::Delete` (les deux invites guidées, sauvegarde d'abord) |
| 8 | `CommandCanRaiderSpawn` | `canSpawnRaiders` | **C** | `flags::set_raider_events` — `IMCOPCommand`, écrit `RaidManager.setCanHaveRaiderEvents` |
| 9 | `CommandRaid` | `raid` | **C** | `raids::raid` — `IMCOPCommand`, `@all`, type validé sur les 8 événements, `now` → effet, `tonight` → écriture + une ligne par colonie |
| 10 | `CommandHomeTeleport` | `home` | **C** | `mod::home` — `IMCCommand`, **sans** contournement opérateur, la colonie que le joueur possède dans sa dimension |
| 11 | `CommandListColonies` | `list` | **D** | `src/commands/Subcommand::List` (9 par page, `startpage`) |
| 12 | `CommandSetDeletable` | `setDeleteable` | **C** | `flags::set_deletable` — `IMCOPCommand`, `Colony.canBeAutoDeleted`, et la commande est morte en Java (TODO `:16`) |
| 13 | `CommandReclaimChunks` | `reclaimchunks` | **C** | `chunk::reclaim` — `IMCOPCommand`, boîte de fondation + une boîte par bâtiment à son rayon de niveau |
| 14 | `CommandLoadBackup` | `loadBackup` | **R** | `BackUpHelper.loadColonyBackup` lit un fichier (`:404-461`) — pas de `std::fs` en wasm |
| 15 | `CommandLoadAllBackups` | `loadAllColoniesFromBackup` | **R** | idem, il **liste** le dossier des sauvegardes (`:380-402`) |
| 16 | `CommandColonyInfo` | `info` | **D** | `src/commands/Subcommand::Info` (interrupteur `canPlayerUseShowColonyInfoCommand`) |
| 17 | `CommandColonyPrintStats` | `printStats` | **C** | `report::print_stats` — `IMCOPCommand`, 10 à 11 lignes, dont `NaN` quand aucun bâtiment n'a de niveau |
| 18 | `CommandColonyResetStats` | `resetStats` | **R** | aucun gestionnaire de statistiques n'est porté (`:33`, `BuildingStatisticsModule`) |
| 19 | `CommandColonyRaidsInfo` | `raidhistory` | **C** | `raids::history` — `IMCOPCommand`, heures au centième puis `RaidHistory.toString` |
| 20 | `CommandColonyChunks` | `chunkstatus` | **C** | `chunk::chunk_status` — `IMCColonyOfficerCommand`, compte des claims statiques de la colonne ; la 3ᵉ ligne (tickets) est en `MANQUANT.md` §2 |
| 21 | `CommandSetAbandoned` | `setAbandoned` | **C** | `grant::set_abandoned` — `IMCColonyOfficerCommand`, deux écritures (abandon puis rang d'officier au lanceur) |
| 22 | `CommandExportColony` | `export` | **R** | `BackUpHelper.exportColony` écrit un zip (`:487-540`) — pas de système de fichiers |

**Bilan : 13 couvertes, 5 déléguées, 4 refusées.**

Une refusée a quand même ses règles portées et testées : sa syntaxe (`Subcommand::tail`), sa
précondition (`Authority::Operator`, testée sur les quatre) et l'ordre dans lequel elle
refuse (la précondition d'abord, la raison ensuite — `mod.rs`, test
`the_four_unsupported_commands_refuse_after_reading_the_precondition`).

---

## 3. `home` est enregistrée deux fois, et c'est la seule

`EntryPoint.java:51` ajoute `new CommandHomeTeleport().build()` au sous-arbre `colony`, et
`:65` l'ajoute **aussi** à la racine. `/minecolonies home` et
`/minecolonies colony home` sont donc une seule commande à deux adresses — et le sous-arbre
`mc` (`:96`) la porte encore une fois. Le port garde **une** entrée
(`Subcommand::Home`, dans la table à la position 10, celle du sous-arbre `colony`) :
`usages()` la rend une fois, et le wiring l'enregistre où il veut.

Conséquence à surveiller : un wiring qui enregistre `usages()` sous `colony` **et** à la
racine obtiendra le doublon que Java a. C'est le seul mot de la table dans ce cas.

---

## 4. Ce que chaque commande écrit, et pourquoi ce n'est pas dans `Colony`

`run` est **pur** : il rend un `Answer { success, lines, effect }` et n'appelle aucun host.
Toute écriture est un `Effect` que le caller applique. Neuf variantes :

| `Effect` | Écrit | Java | Appliqué par |
| --- | --- | --- | --- |
| `SetRank` | `Members::set` | `Permissions.setPlayerRank` → `addPlayer` (`:723-754`, `:854-868`) | `grant::apply` |
| `SetOwner` | la liste des membres, reconstruite | `setOwner` (`:499-517`) : l'ancien **sort** | `grant::apply` |
| `Abandon` | idem + l'uuid `[abandoned]` | `setOwnerAbandoned` (`:518-529`) | `grant::apply` |
| `SetDeletable` | `Manager::auto_deletable` | `Colony.canBeAutoDeleted` (`Colony.java:1361-1364`) | le `Manager` |
| `SetRaiderEvents` | `raid::Manager` | `RaidManager.setCanHaveRaiderEvents` (`:225-229`) | le `raid::Manager` |
| `ClaimChunks` | `ClaimBook`, boîte déjà calculée | `staticClaimInRange` (`:321-348`) | `Manager::claim_ground` / `release_ground` |
| `ReclaimChunks` | idem, deux boîtes | `BackUpHelper.reclaimChunks` (`:468-479`) | idem + `claim_building` |
| `StartRaid` | l'essai de raid | `raiderEvent` (`:254-460`) | `raid::Manager::raider_event` |
| `ScheduleRaid` | `next_raid` | `setRaidNextNight` (`:231-235`) | `raid::Manager::set_raid_next_night` |
| `TeleportToColony` | le joueur | `TeleportHelper.colonyTeleport` (`:135-153`) | le wiring |

**Trois de ces faits n'ont pas de champ dans `Colony`** : `canBeAutoDeleted` et
`lastContactInHours` sont dans `Manager` (c'est là que le port les range depuis le 17/11), et
`canHaveRaiderEvents` dans `manager_03::raid::Manager`. La `Session` les prend en entrée
(`with_raid_manager`, `with_research`, `with_proximity`, `with_now`) parce que le record ne
peut pas les porter — et `src/colony` n'est pas mon dossier.

**`grant::apply` est l'implémentation de référence de l'écriture**, pour le wiring et pour
les tests : trois des règles les plus acérées de Java (le propriétaire qu'on destitue, celui
qu'on sort de la liste, celui qu'on abandonne) ne sont démontrables qu'en regardant le record
d'après.

---

## 5. Les écarts, déclarés un par un

### 5.1 Le message de `claim` nomme un réglage que le code ne lit pas

`CommandClaimChunks.java:47` compare `range` à **`maxColonySize`**
(`ServerConfiguration.java:164`, défaut 20), et le message de `:49` dit « max size is config
**workingRangeTownHallChunks** * 2 ». Le port garde la phrase de Java **et** ajoute une
deuxième ligne avec les deux nombres comparés. Un admin qui lit la phrase de Java change la
mauvaise ligne de `server.toml`.

### 5.2 Le seuil de chunks compare deux nombres différents

Voir `MANQUANT.md` §1. `claimed > 5000` sur la **file d'attente** en Java, sur le **livre**
dans le port.

### 5.3 `claim` résout la colonie, Java ne le fait pas

`CommandClaimChunks.java:45` appelle `ColonyIdArgument.getColonyId`, pas `getColony` : Java
accepte `claim 999 5 true` et écrit des claims pour une colonie qui n'existe pas (état que
`crate::manager` nomme `StaleOwner` et refuse de créer). Le port résout et refuse avec
`UnknownColony`. **C'est un resserrement assumé** : un claim orphelin est un état que le livre
du port ne peut pas exprimer sans inventer un record fantôme, et Java lui-même le traite
comme une anomalie à réparer (`IColonyTagCapability.java:137-141`).

### 5.4 Cinq refus nommés là où Java est muet

`IMCCommand.java:73-78` attrape `Throwable`, journalise et répond `0` **sans phrase**. Le port
nomme chacun :

| Cas Java muet | Refus du port | Test |
| --- | --- | --- |
| nom de joueur inconnu (`CommandAddOfficer.java:48` déréférence `null`) | `Tree(UnknownPlayer)` | `grant.rs` |
| type de raid invalide (`:117-126` jette dans le handler) | `RaidTypeUnknown` | `raids.rs` |
| 3ᵉ mot de `raidtime` (`:167-171`, `default -> 0`) | `RaidTimeUnknown` | `mod.rs` |
| colonie absente dans `claim` | `Tree(UnknownColony)` | 5.3 |
| `home` sans colonie (`TeleportHelper.java:75` envoie la clé **sans argument**, donc le `%s` reste affiché) | `NoOwnedColony` | `mod.rs` |

### 5.5 `printStats` et `claiminfo` nomment le **type** du bâtiment

`MANQUANT.md` §6 et §7 : Java imprime le nom du blueprint (`printStats`) et la clé de
traduction du type (`claiminfo`). Le record du port n'a que `Building.kind`.

### 5.6 L'ordre précondition / interrupteur / colonie n'est pas un ordre unique

Java n'a **pas** un ordre, il en a cinq :

| Commande | Ordre | Ligne |
| --- | --- | --- |
| `delete` | interrupteur → rang → colonie | `CommandDeleteColony.java:148-162` |
| `info` | colonie → interrupteur | `CommandColonyInfo.java:40-41` |
| `raidhistory` | colonie → interrupteur | `CommandColonyRaidsInfo.java:30-33` |
| `teleport` | interrupteur → colonie | `CommandTeleport.java:33-43` |
| `addOfficer` | interrupteur → colonie | `CommandAddOfficer.java:30-36` |

`Spec::config_first` porte la distinction pour `delete` ; les quatre autres sont déléguées,
donc c'est le module voisin qui applique leur ordre. Pour les deux qui restent au port,
l'ordre tenu est celui de `info`/`raidhistory` (colonie puis interrupteur), et il est écrit
au-dessus du code dans `execute`. `home` est la sixième commande à interrupteur et la seule
qui ne résolve rien : elle n'a pas d'argument de colonie, donc l'ordre ne s'y pose pas.

**Et un interrupteur mort, gardé parce qu'il est dans le Java** :
`raidhistory` lit `canPlayerUseShowColonyInfoCommand` (`:33`) alors que la classe est un
`IMCOPCommand` — un source non-opérateur est déjà refusé avant, et le test de `:33` est
`!hasPermission(4) && !config`, donc un opérateur passe toujours. Le port garde la porte dans
la table (`gate() == ShowInfo`) et un test prouve qu'elle ne peut pas se fermer
(`raids.rs`, `the_showinfo_switch_of_raidhistory_cannot_fire`).

---

## 6. Mesures

- **22 / 22** commandes traitées : 13 couvertes, 5 déléguées, 4 refusées avec leur raison.
- **83 tests**, tous dans le module, tous sur la cible hôte (aucun host, aucune ressource).
- **0 `unwrap()`** sur une donnée venue d'un fichier. Les trois `expect` du code sont des
  invariants de table (`SPECS` couvre `Subcommand::ALL`, pris par un test).
- **0 API nouvelle** : tout ce qui est appelé existe dans
  `.horizon/sdk/api/crates/horizon-mod-api` (via `mod_api::Text`) ou dans la crate
  (`crate::colony`, `crate::manager`, `crate::manager_03::raid`, `crate::research`,
  `crate::building`, `crate::commands`, `crate::commands_general`).
- **Réutilisation, pas recopie** : `Actor`, `Config`, `Gate`, `Requirement`, `authorize`,
  `authorize_source`, `gate`, `owner`, `teleport_target` viennent de
  `crate::commands::rules` ; `Players` et `reply::resolve` de `crate::commands_general` ;
  `Msg`, `key`, `port_key` et `refusal` de `crate::commands::reply` ; `java_double` de
  `crate::commands_citizen::reply` ; `claim_radius` et `Kind` de `crate::building` ;
  `raid::{Manager, Settings, History, Point, Env, RAID_NAMESPACE}` de `crate::manager_03` ;
  `Progress` de `crate::research`. Les seules choses réécrites sont les neuf règles des 13
  commandes, et les trois fonctions du parseur (`arg`, `only`, `boolean`, `position`) qui
  sont privées dans `commands_general` — quatre lignes chacune.

---

## 7. Ce qui n'est pas prouvé ici

1. **Aucune compilation n'a été lancée depuis cette session** (consigne : l'orchestrateur
   compile). Les 83 tests sont écrits pour la cible hôte et n'attendent ni SDK ni réseau,
   mais je ne prétends pas qu'ils soient verts avant que l'orchestrateur le dise.
2. **Le rendu en jeu** : les lignes sont des `Text` comparés par `reply::resolve`, qui
   reconstruit le `String` à partir de la clé et du fallback. Un client qui n'a pas la clé
   affichera le fallback anglais, ce qui est le comportement voulu, mais seul un vrai client
   le montre.
3. **Le wiring** : `run` ne fait rien au monde. Un `Effect::StartRaid` non appliqué ne lance
   aucun raid ; un `Effect::ClaimChunks` non appliqué n'écrit aucun chunk. La chaîne
   `run → effect → Manager` n'est pas testée ici parce qu'elle appartient à `crate::wiring`,
   qui n'est pas mon dossier.
4. **La recherche d'un joueur par nom** dépend du cache de profils du serveur. Le port lit
   `Players`, que le caller remplit ; un nom absent est `UnknownPlayer`, jamais deviné.
5. **Le comportement de `home` dans une autre dimension** est testé (le joueur y possède
   peut-être une colonie, mais pas dans celle où il se tient), pas le téléport lui-même.

---

## 8. Corrections après la compilation de contrôle (23/11/2026)

Deux erreurs de résolution, les deux dans ce module, les deux corrigées en se raccordant à
ce qui existe :

| # | Erreur | Ligne | Correction |
| ---: | --- | --- | --- |
| C1 | `E0603: module kind is private` | `report.rs:30` (`use crate::building::kind::NAMESPACE;`) | `mod kind;` est privé (`src/building/mod.rs:44`, seul `pub use kind::Kind;` sort) → **constante locale** `pub const NAMESPACE: &str = "minecolonies"`, l'usage de la maison (`src/blocks/mod.rs:74`, `src/building_settings_api/value.rs:44`, `src/advancements_api/trigger.rs:46`), sourcée `Constants.java:13` + `LocalResearchTree.java:375` |
| C2 | `E0599: no associated function to_text for Members` | `mod.rs:1587` | `to_text` est dans `pub mod uuid` (`src/colony/permissions.rs:392`, `:400`), pas sur `Members` → `uuid::to_text(player)`, le module `uuid` étant déjà importé en `mod.rs:91`, et `player` est bien un `u128` (`rules::owner` rend `Option<u128>`) |

Rien d'autre n'a bougé : aucun fichier hors `src/colony_commands/`, aucune signature publique
changée, les 83 tests inchangés.

### Deux tests rouges après la compilation, et les deux attentes étaient fausses

| # | Test | Ce qu'il attendait | Ce que Java fait | Correction |
| ---: | --- | --- | --- | --- |
| C3 | `grant::a_two_word_rank_name_is_unreachable_because_java_keeps_the_second_word` | `setRank Cy Senior Officer` → `RankUnknown("Senior")` | `CommandSetRank.java:55` : `rankName.split(" ")[1]` garde le **deuxième** mot, donc `Officer` ; `:79` affiche « to rank:Officer ». Le mot jeté est le premier. | attente réécrite : `Senior Officer` → `SetRank{now: Officer}` + la ligne de `:79` ; le cas réellement inatteignable est **trois** mots, `1 Chief Officer` → `RankUnknown("Chief")` (le mot du milieu) |
| C4 | `reply::chunk_status_prints_two_lines_because_the_third_reads_a_private_field` | `lines[1].style.color == Some("yellow")` | `CommandColonyChunks.java:60` : `Component.literal("Loaded chunks:").append(Component.literal(" " + count).withStyle(YELLOW))` — le jaune est sur l'**enfant**, la racine reste nue | attente réécrite sur `children[0]`, avec les trois nœuds de la ligne `ID: ` vérifiés un par un (`:57`, `:59`) et la racine explicitement non colorée |

**Les deux fois, le code était fidèle et le test disait le contraire** : c'est l'attente qui a
été corrigée, pas l'implémentation, et chaque correction cite la ligne qui tranche
(`AGENTS.md`, *Un test qui échoue se tranche contre le Java*). La distinction est visible
dans le module : `printStats` colore la **racine** de sa ligne de coordonnées
(`.setStyle(GREEN)`, `CommandColonyPrintStats.java:65-68`) alors que `chunkstatus` colore des
**enfants** (`.withStyle(YELLOW)`, `CommandColonyChunks.java:57-60`) — deux arbres de
composants différents, deux assertions différentes.
