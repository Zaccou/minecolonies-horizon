# Événements de bâtiment — census (ex-`building_events_api`)

Census recopié du module `src/building_events_api/` avant son retrait (T-0359) :
1 611 lignes, 38 `#[test]`, verdict « mort par construction »
(`src/_audit/ORPHELINS.md` §9). Le module se décrivait lui-même comme une table,
pas un écrivain : « It is a **table**, not a machine …
`manager_04::building_events::complete` already does the writing, and
`events::bus` already does the delivery » (ex-`mod.rs:40`).

Ce qui reste vivant : l'écrivain `manager_04::building_events::complete`
(`src/manager_04/building_events/complete.rs:252`) et le livreur `events::bus`.
Aucun site d'appel réel du module retiré n'existait
(`src/manager_04/building_events/MANQUANT.md` §12, T-0154).

Référence Java : `core/colony/eventhooks/buildingEvents/` (433 lignes, cinq
fichiers) et les trois classes de `api/eventbus/events/colony/buildings/`
postées au sujet d'une hutte, écrites par trois sites —
`AbstractEntityAIStructureWithWorkOrder.java:398-461`,
`RegisteredStructureManager.java:615` et `:680` (ex-`mod.rs:4-9`). Nom binaire
d'une classe = son paquet (§1) + son nom simple (§2).

## 1. Les deux couches

Le Java n'a pas un « événement de bâtiment » mais deux choses, qui se partagent
à peu près la liste bâtiment/colonie/niveau/position (ex-`mod.rs:17-29`) :

| | description (`Layer::Log`) | événement posté (`Layer::Bus`) |
| --- | --- | --- |
| paquet | `core/colony/eventhooks/buildingEvents/` | `api/eventbus/events/colony/buildings/` |
| classes | 4 | 3 |
| colonie | **non** — implicite (l'anneau qui la contient) | oui, `AbstractColonyModEvent.java:16` |
| bâtiment | **non** — une copie de position | oui, l'`IBuilding` vivant |
| position | son champ `eventPos` | `building.getID()`, une recherche |
| niveau | **oui**, un `int` | **non** — lu sur le relevé |
| nom | oui, clé de traduction de l'ordre | **non** |
| jour | oui, estampillé à l'ajout | **non** |
| sauvegardé | oui | non, disparu quand `post` rend la main |
| qui l'entend | **personne** | chaque abonné de sa classe exacte |
| annulable | sans objet | **non**, et aucun événement du mod ne l'est |

Une description est un *relevé* : copies figées (position, nom, niveau, jour),
écrit dans l'anneau de la colonie (`EventDescriptionManager.java:53-69`),
survit à la sauvegarde (`:104-117`), sans aucun auditeur. Un événement posté
est un *avis* : il porte l'`IBuilding` vivant, sans niveau ni nom ni jour,
livré à chaque abonné de sa classe exacte (`DefaultEventBus.java:32`) et perdu
au retour de `post` (ex-`classe.rs:6-14`).

## 2. Les sept classes

Sept classes concrètes au total — quatre relevés, trois avis
(`CLASSES_IN_DOMAIN = 7`, ex-`mod.rs:102`). Ordre de registre pour les quatre
premières (`ModColonyEventDescriptionTypeInitializer.java:32-35` : built,
upgraded, repaired, deconstructed), ordre de paquet pour les trois autres
(`BuildingAddedModEvent.java:8`, `BuildingConstructionModEvent.java:9`,
`BuildingRemovedModEvent.java:8`) (ex-`classe.rs:79-82`).

| `Classe` | Java | déclarée | couche / audience | chemin de registre ou topic du port |
| --- | --- | --- | --- | --- |
| `Built` | `BuildingBuiltEvent` | `BuildingBuiltEvent.java:13` | Log / nobody | `building_built`, `Kind::Built` |
| `Upgraded` | `BuildingUpgradedEvent` | `BuildingUpgradedEvent.java:13` | Log / nobody | `building_upgraded`, `Kind::Upgraded` |
| `Repaired` | `BuildingRepairedEvent` | `BuildingRepairedEvent.java:13` | Log / nobody | `building_repaired`, `Kind::Repaired` |
| `Deconstructed` | `BuildingDeconstructedEvent` | `BuildingDeconstructedEvent.java:13` | Log / nobody | `building_deconstructed`, `Kind::Deconstructed` |
| `Added` | `BuildingAddedModEvent` | `BuildingAddedModEvent.java:8` | Bus / classe exacte | `Topic::BuildingAdded` |
| `Construction` | `BuildingConstructionModEvent` | `BuildingConstructionModEvent.java:9` | Bus / classe exacte | `Topic::BuildingConstruction` |
| `Removed` | `BuildingRemovedModEvent` | `BuildingRemovedModEvent.java:8` | Bus / classe exacte | `Topic::BuildingRemoved` |

Pour les quatre relevés, le port garde les chemins, les noms d'affichage et
« quel ordre fait quelle description » dans
`manager_04::building_events::Kind` (`java_name`, `from_work`, `level` ;
`mod.rs:149`, `:180`, `:198` de ce module). Pour les trois avis, les noms de
classes du bus vivent dans `events::topic::Topic`. Les avis ne sont jamais
enregistrés : aucun chemin de registre, aucune sauvegarde ne les nomme
(ex-`classe.rs:241-246`).

## 3. Ce que chacune porte

Neuf champs possibles, union des deux couches (ex-`charge.rs`) :

| champ Java | déclaré | sens |
| --- | --- | --- |
| `eventId` | `AbstractModEvent.java:15` | `UUID` donné à la construction |
| `colony` | `AbstractColonyModEvent.java:16` | la colonie, par référence |
| `building` | `AbstractBuildingModEvent.java:14` | l'`IBuilding` vivant |
| `eventPos` | `AbstractBuildingEvent.java:19` | copie de la position du bloc hutte |
| `buildingName` | `AbstractBuildingEvent.java:20` | **clé de traduction** du type d'ordre, pas le nom du joueur |
| `level` | `AbstractBuildingEvent.java:21` | le niveau, un `int` |
| `day` | `AbstractEvent.java:15` | estampillé par le gestionnaire à l'ajout, jamais par l'appelant |
| `includeInSummary` | `AbstractEvent.java:14` | `false` pour les quatre relevés (`super(false, …)`) |
| `workOrder` | `BuildingConstructionModEvent.java:14` | l'ordre terminé (seul `Construction`) |

Par classe :

- les quatre relevés portent les cinq d'en bas — `eventPos`, `buildingName`,
  `level`, `day`, `includeInSummary` (`AbstractBuildingEvent.java:19-21`, plus
  `AbstractEvent.java:37-38` puis `:62-64`, dans l'ordre de `serializeNBT`) ;
- `Added` et `Removed` portent `eventId`, `colony`, `building` ;
- `Construction` porte les trois mêmes plus `workOrder`.

**Position.** Sur un relevé, c'est le champ `eventPos`, écrit par l'appelant et
jamais rafraîchi. Sur un avis, c'est une recherche : `building.getID()`
(`AbstractBuildingModEvent.java:23-25`), lue au moment où l'auditeur tourne.

**Niveau.** Sur un relevé, un champ ; sur un avis, aucun — il se lit sur le
bâtiment, et l'état de ce bâtiment diffère (ex-`charge.rs:186-254`) :

| classe | d'où vient le nombre |
| --- | --- |
| `Built` | constante `1` écrite dans le constructeur (`BuildingBuiltEvent.java:36`) — pas l'ordre |
| `Upgraded` | `wo.getTargetLevel()` (`AbstractEntityAIStructureWithWorkOrder.java:409`) |
| `Repaired` | `wo.getCurrentLevel()` (`:414`) |
| `Deconstructed` | `wo.getCurrentLevel()` (`:419`) |
| `Construction` | aucun champ : valeur **post-écriture** du relevé vivant (écrite `:448-449`, postée `:456`) |
| `Added` | aucun champ : valeur post-écriture (`RegisteredStructureManager.java:573`, postée `:615`) |
| `Removed` | aucun champ, objet **détaché** : la map est remplacée `:636`, postée `:680` ; l'instance répond encore, une recherche par position dans la colonie ne trouve rien |

Le champ qui répond est `AbstractBuildingEvent.java:21` pour les quatre
relevés, `AbstractBuildingModEvent.java:14` pour les trois avis. Note :
`Construction` ne dit pas si c'était une construction ou un retrait — le bras
`REMOVE` (`:439-455`) ne fait que poser un drapeau (`setDeconstructed`,
`AbstractSchematicProvider.java:142-145`), le niveau lu est celui où la hutte
se tenait encore.

## 4. Ordre d'écriture relatif

Trois flux, un par site d'écriture, sans quatrième (ex-`ordre.rs`) :

**Complétion** (`executeSpecificCompleteActions`,
`AbstractEntityAIStructureWithWorkOrder.java:398` → `:456`) :

| pas | ligne | effet |
| --- | --- | --- |
| `MessageSent` | `:398` | le joueur est informé, avant tout relevé (le texte est `manager_04::building_events::message`) |
| `DescriptionWritten` | `:404` / `:409` / `:414` / `:419` | le relevé entre dans l'anneau, daté par le gestionnaire (`EventDescriptionManager.java:59`) — lequel des quatre dépend du type d'ordre, un `case` par ligne de `:400-422` |
| `OrderRemoved` | `:424` | l'ordre quitte le gestionnaire (`AbstractBuildingStructureBuilder.java:557-561`) |
| `BuildingResolved` | `:428` | recherche du bâtiment dans la colonie — **le seul pas qui peut arrêter le flux** |
| `LevelWritten` | `:439-455` | niveau (`onUpgradeComplete` + `setBuildingLevel`) ou dépose (`setDeconstructed`) |
| `ConstructionPosted` | `:456` | `BuildingConstructionModEvent` sur le bus |

Le point qui coûte : si `BuildingResolved` échoue (`:428-436` logue et passe),
`DescriptionWritten` a déjà eu lieu et `LevelWritten` n'aura jamais lieu — la
colonie retient « un ordre s'est terminé ici » sans le niveau. Le port garde
cette asymétrie (refus `UnknownBuilding` **après** la description). Le refus
de niveau est propre au port (`Refusal::Level`) ; Java borne en silence
(`AbstractSchematicProvider.java:480-490`). Avant tout pas, le port refuse un
ordre inconnu (`unknown_order`) là où Java déréférence `null` (`:375`).

**Addition** (`addNewBuilding`) et **retrait** (`removeBuilding`) : un seul
pas chacun, le `post` en dernière ligne — `AddedPosted`
(`RegisteredStructureManager.java:615`), `RemovedPosted` (`:680`). Rien ne
suit : l'avis n'est pas un « sur le point de », tout est déjà fait quand il
part, et pour `Removed` la map a déjà été remplacée (`:636`).

## 5. Ce qu'un auditeur peut annuler : rien

Mesuré, pas supposé (ex-`auditeur.rs`) :

| question | réponse | où |
| --- | --- | --- |
| un événement est-il `@Cancelable` ? | **non** — 0 occurrence dans tout l'arbre (`grep -rn '@Cancelable' src/main/java/com/minecolonies --include=*.java` → 0) | `CANCEL_MARKER_COUNT = 0` |
| un auditeur peut-il refuser ? | non : `EventHandler.apply` rend `void` | `EventBus.java:29-32` |
| `post` rapporte-t-il quelque chose ? | non : `void` aussi | `DefaultEventBus.java:30` |
| peut-il arrêter le suivant ? | non : chaque appel est dans son propre `try`/`catch` | `DefaultEventBus.java:42-50` |
| une priorité pour passer avant ? | non : ordre d'inscription seulement | `DefaultEventBus.java:26`, `:40` |

Donc `cancellable` rend `false` pour les sept classes, et aucun champ mutable
n'existe (tous `final` : `AbstractModEvent.java:15`,
`AbstractColonyModEvent.java:16`, `AbstractBuildingModEvent.java:14`,
`BuildingConstructionModEvent.java:14`). Le seul motif qui ressemble à un veto
est hors domaine : `PlayerEnteringModEvent.disableNotification` (`:61-64`),
relu **après** le post (`Colony.java:1640-1646`) — une lecture après
livraison, pas une annulation, et aucune classe de bâtiment n'a ce drapeau.

Ce qu'un auditeur peut réellement faire, par classe :

- les quatre relevés : **rien** — jamais postés, aucun auditeur ne tourne ;
- `Added`, `Construction` : poster un autre événement, muter le bâtiment
  vivant reçu — une seconde valeur à la place de la première, pas un veto
  (l'écriture a déjà eu lieu, cf. §4) ;
- `Removed` : poster seulement — l'objet reçu est détaché depuis `:636`,
  le muter changerait un relevé que plus rien ne lit.

## 6. Ce que la table nommait sans le produire

Dettes déjà écrites dans l'ex-`MANQUANT.md` du module, conservées ici :

- **`UUID`** : `AbstractModEvent.java:15`, `:22` donne un `UUID.randomUUID()`
  à chaque instance (`IModEvent.getEventId`, `:15`) ; le port nomme le champ,
  la valeur vient du bus — corrélation possible, identité Java non.
- **`IBuilding` vivant** : le payload du port porte une position, pas
  l'objet ; `MutateTheBuilding` n'est pas reproductible tel quel.
- **« Détaché » vs « introuvable »** : après un retrait, la position n'est
  plus dans la colonie ; Java garderait un objet qui répond encore.
- **Poste avec bâtiment `null`** : Java poste quand même (`:615` après
  `:568`, `:569-603`, `:606-609`) et le constructeur déréférence
  (`AbstractBuildingModEvent.java:23`) — `NullPointerException` en plein
  milieu ; le port ne le reproduit pas.
- **`buildingName` est une clé** : `wo.getTranslationKey()` (`:397`), le
  commentaire `:396` dit que le nom personnalisé n'est pas disponible.
- **Aucune priorité** : `EventBus.subscribe` (`:17`) prend une classe et un
  handler, sans priorité ; `post` (`:30`) ne peut pas être refusé (§5).
