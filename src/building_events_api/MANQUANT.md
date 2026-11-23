# MANQUANT — le contrat des événements de bâtiment : ce que le port ne peut pas exprimer

Chaque entrée dit **ce qui manque, d'où ça vient, ce que le port fait à la place, ce que ça coûte**.
Le module est une table : il ne poste rien, ne sauvegarde rien, n'appelle pas l'hôte. Tout ce qui
suit est donc un fait qui doit venir du dehors, et aucun n'est contourné par du code fictif.

**État au passage du 23/11/2026 (contrôle isolé vert, 38 tests) : aucune entrée nouvelle.** Le contrat
ne fait que *nommer* des champs et des moments déjà portés ailleurs — il n'a besoin d'aucune primitive
que le SDK ne donne pas. Les six dettes ci-dessous sont celles du domaine, pas de ce passage ; la
première (`UUID`) et la deuxième (l'`IBuilding` vivant) sont les seules qu'un auditeur sentirait.

---

## 1. `UUID` : l'identité d'un événement posté est aléatoire, pas comptée

**Ce qui manque.** `AbstractModEvent` (`:15`, `:22`) donne à chaque instance un
`UUID.randomUUID()`, et `IModEvent.getEventId` (`:15`) le rend. Deux auditeurs peuvent donc corréler
deux réceptions du **même** objet ; un auditeur peut aussi reconnaître un identifiant déjà vu.

**D'où ça vient.** Aucune source d'aléa dans le SDK (`mod_api` n'expose ni `rand` ni horloge), et
`events::payload::EventId` est un compteur attribué par le bus au moment du post
(`events::bus::post_into`), pas une identité née avec l'événement.

**Ce que fait le port.** `Champ::EventId` **nomme** le champ et sa ligne, sans prétendre en produire
un : le module dit que la classe le porte, la valeur vient de `events`. La corrélation tient
(le compteur est unique par bus) ; l'identité Java, non.

**Ce que ça coûte.** Deux bus différents ne peuvent pas échanger un identifiant ; et un identifiant
n'est pas stable entre deux exécutions, là où un `UUID` persisté le serait. Voir
`crate::events` → `MANQUANT.md` §1, qui porte la même dette côté bus.

---

## 2. L'`IBuilding` vivant des trois événements postés

**Ce qui manque.** `AbstractBuildingModEvent.building` (`:14`) est l'objet de la colonie, par
référence : un auditeur appelle `building.getBuildingLevel()`, `building.getBuildingType()`,
`building.getModules()`… et `BuildingConstructionModEvent.workOrder` (`:14`) est l'ordre complet.

**D'où ça vient.** `events::payload::ColonieEvent` ne peut pas transporter une référence
(`BuildingAdded { colony, building: [i32; 3] }` : une **position**). Le modèle du port est
`crate::building::Building`, une valeur qu'un auditeur n'a pas.

**Ce que fait le port.** `Champ::Building` dit que le champ existe et où il est déclaré ; `Effet`
nomme les deux seuls verbes qu'il autorise en Java. Aucun accès n'est simulé.

**Ce que ça coûte.** `Effet::MutateTheBuilding` n'est **pas** reproductible : un auditeur du port doit
passer par `crate::building` sur la position reçue, dans son propre contexte, et écrire là. La
conséquence est asymétrique et va dans le sens sûr : le port ne peut pas muter ce qu'il n'a pas, donc
il ne peut pas non plus muter *par erreur*.

---

## 3. « Détaché » devient « introuvable » pour un retrait

**Ce qui manque.** `RegisteredStructureManager.removeBuilding` poste
`BuildingRemovedModEvent` **après** avoir remplacé la map (`:636` puis `:680`). L'auditeur reçoit donc
un objet toujours capable de répondre `getBuildingLevel()` **et** une colonie qui ne le contient plus.

**D'où ça vient.** Le payload ne porte qu'une position, et `crate::colony::Colony::buildings` est la
liste légère : après un retrait, la position n'y est plus. Il n'existe aucune poignée détachée.

**Ce que fait le port.** `LevelSource::DetachedRecord` **nomme** la situation et sa ligne, et
`tests.rs` vérifie que c'est le seul des sept dans ce cas.

**Ce que ça coûte.** Un auditeur du port ne peut pas lire le niveau d'un bâtiment détruit sans l'avoir
capturé avant ; Java, si — sur un objet déjà sorti de la map. C'est la différence entre « ne trouve
rien » et « trouve un objet que la colonie a oublié ».

---

## 4. Le post avec un bâtiment `null`, que Java fait et que le port ne peut pas

**Ce qui manque.** Dans `addNewBuilding`, `IBuildingDataManager.createFrom` peut rendre `null`
(`:568`), le bloc `if (building != null)` est alors sauté (`:569-603`), et la ligne `:615` poste
**quand même** `new BuildingAddedModEvent(building)` — dont le constructeur appelle
`building.getColony()` (`AbstractBuildingModEvent.java:23`). C'est un `NullPointerException` au milieu
de la méthode, après le log d'erreur de `:606-609`.

**D'où ça vient.** C'est un défaut de Java, pas une règle à porter. Le port n'a pas d'émetteur ici : le
contrat dit seulement que la classe **exige** un bâtiment (`Champ::Building` est obligatoire).

**Ce que fait le port.** Rien à faire, et c'est le bon comportement : `Classe::Added` ne peut pas être
produite sans relevé. Un émetteur qui aurait un `Option<Building>` n'aurait pas de chemin pour
reproduire la panne.

**Ce que ça coûte.** Un pack qui s'attend à ce que l'ajout d'un type de bâtiment inconnu laisse la
colonie sans notice a raison ; un pack qui compte sur le `NPE` pour interrompre `addNewBuilding`, non —
et ce pack-là n'a rien à faire dans un port.

---

## 5. Le nom de bâtiment d'une description est une clé de traduction, pas un nom

**Ce qui manque.** `Champ::BuildingName` est `String workOrderName = wo.getTranslationKey()`
(`:397`), c'est-à-dire une **clé** (`com.minecolonies.building.builder`), et le commentaire `:396` dit
lui-même que le nom personnalisé de la hutte n'est pas disponible : « this will require an event rework
so it stores text components rather than strings ».

**D'où ça vient.** `crate::colony::WorkOrder` porte `building: String` (le type), pas de nom
personnalisé ni de composant de texte.

**Ce que fait le port.** `Champ::BuildingName` nomme le champ et sa ligne ; la valeur reste la clé du
type. La divergence est déjà décrite dans
`crate::manager_04::building_events` → `BUILDING_EVENTS.md` §1 (divergence 2), et ce module ne la
redouble pas.

**Ce que ça coûte.** Un journal du port nomme « le type de hutte » là où Java nommerait aussi le type
de hutte — donc, en pratique, rien ; ce qui manque est le nom personnalisé que Java ne sait pas
transporter non plus.

---

## 6. Aucun ordre d'exécution des auditeurs, aucune priorité, aucun veto à porter

**Ce qui manque.** Rien en Java : `EventBus.subscribe` (`:17`) prend une classe et un handler, sans
priorité ; `DefaultEventBus.post` (`:30`) rend `void` et ne peut pas être refusé.

**D'où ça vient.** Ce n'est pas un manque d'API, c'est une **absence** de fonctionnalité côté Java —
et c'est la réponse principale du module. Le seul motif qui s'en approche est hors du domaine
(`PlayerEnteringModEvent.disableNotification`, lu après le post à `Colony.java:1643`).

**Ce que fait le port.** `auditeur` porte les cinq mesures (`CANCEL_MARKER_COUNT = 0`, les deux
signatures `void`, l'ordre d'inscription, l'isolation des exceptions) et `cancellable` rend `false`
pour les sept classes. `crate::events::bus` va plus loin et **refuse nommément** ce que Java laisse
planter : ré-entrance (`Refusal::Reentered`) et profondeur (`Refusal::TooDeep`).

**Ce que ça coûte.** Une priorité demandée sur ce bus est refusée (`Refusal::WrongBus`) là où Java
l'ignorerait silencieusement. C'est plus strict que Java sur un point qui n'existe pas dans Java : à
assumer, et c'est déjà écrit dans `crate::events` → `MANQUANT.md`.
