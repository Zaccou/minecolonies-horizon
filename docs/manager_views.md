# Vues des gestionnaires — census (ex-`manager_views`)

Census recopié du module `src/manager_views/` avant son retrait (T-0370) :
2 353 lignes Rust (+ `MANQUANT.md` 172 lignes), 37 `#[test]` (tous dans
ex-`tests.rs`), déclaré `src/lib.rs:172`, verdict « mort par construction »
(`src/_audit/ORPHELINS.md:37`, §5 `:136-155`).

Le module se décrivait lui-même comme une table sans objet derrière :
« Le port ne rend pas d'objet gestionnaire — il n'en a pas, et il n'en veut
pas : il a des modules de règles. Ce module est donc la **table de
correspondance** entre les 209 membres et ces modules » (ex-`mod.rs:14-18`).
La preuve d'orphelin est dans le module : « Aucun site d'appel runtime,
mesuré le 10/12/2026 : hors ce dossier, rien n'appelle `ask`, `summon` ni
`offset_ticks` » (ex-`wiring.rs:34-53`, audit CABLAGE2 entrée 14/5).
Mesure refaite pour T-0370 : `manager_views::` hors `src/manager_views/`
= 0 occurrence ; hors dossier ne restent que la déclaration `src/lib.rs:172`
et des mentions en prose d'audit.

Raison de la mort : sans objet `Colony.getCitizenManager()` (consommateur
Java cité par l'audit : `AbstractBuilding.java:1739`), aucun appelant ne
viendra ; le raccordement exigerait de porter cet objet, contre le design
énoncé (ex-`mod.rs:14`, ORPHELINS §5). Les règles, elles, ne meurent pas :
elles vivent dans les modules `manager_03` à `manager_07` et `advancements`
(§4 ci-dessous) — `ask` ne rendait que leurs symboles.

Référence Java : `api/colony/managers/interfaces/` — 17 fichiers, 1 909
lignes, 209 membres (191 abstraits, 17 `default`, 1 `static`)
(ex-`mod.rs:4-9`, ex-`methods.rs:1-27`). Implémentations Java : les
quatorze `*Manager` de `core/colony/managers/` plus `RaidManager`
(`core/colony/events/raid/`) ; deux interfaces n'ont pas de gestionnaire
(`IAnimalDataView` = vue client `AnimalDataView.java:13`, `IManagedAnimal`
= entité `CavalryHorseEntity.java:83`, ex-`mod.rs:107-122`).

## 1. Ce que le module portait (fichiers et surface)

| fichier ex- | lignes | contenu |
| --- | ---: | --- |
| `mod.rs` | 234 | doc/tableau des 17 interfaces, `offset_ticks`, `Delegation`/`DELEGATIONS` (7) |
| `api.rs` | 549 | fiches `Sheet` des 17 interfaces (`SHEETS`), `Iface`, `Implemented`, `Owner`, `State` |
| `methods.rs` | 403 | les 209 membres : `Method`, `Kind`, `Returns`, `METHODS` |
| `wiring.rs` | 436 | `ANSWERS` (165), `Home`, `Answer`, `Refusal`, `ask`/`summon`/`answer_at` |
| `tests.rs` | 731 | les 37 tests (comptages, partition des verdicts, symboles cités) |
| `MANQUANT.md` | 172 | les 44 membres ouverts, en 6 familles (§3 ci-dessous) |

Surface publique (ré-exports ex-`mod.rs:139-154`) :

- `Iface` (17 variantes, discriminant = indice dans `SHEETS`) : `AnimalData`,
  `AnimalManager`, `CitizenManager`, `ColonyPackage`, `CommonStructures`,
  `EntityManager`, `EventDescription`, `EventManager`, `EventStructure`,
  `GraveManager`, `ManagedAnimal`, `RaiderManager`, `RegisteredStructures`,
  `Reproduction`, `Statistics`, `Travelling`, `Visitor` ; `COUNT = 17`,
  `Iface::ALL`, `index`/`sheet`/`java_file`/`java_path`/`java_lines`/
  `declared`/`implemented_by`/`owner`/`extends`/`answered`/`refused`/`open`/
  `state`/`is_generic`/`has_manager`.
- `Sheet` : fichier Java, lignes, implémenté par (`Implemented::Manager` /
  `::Outside`, avec `file`/`at`/`is_manager`), `Owner::Module(&str)` ou
  `Owner::Chassis`, interface mère (`extends` : `CitizenManager` →
  `EntityManager`, `RegisteredStructures` → `CommonStructures`).
- `State` : `Covered` (« couvert »), `WireOnly` (« couvert sauf le fil »),
  `Partial` (« partiel ») — calculé depuis `wiring`, jamais écrit à la main.
- `NAMES_MENTIONED` (8) : noms d'interface présents dans `src/` hors module
  au 23/11/2026 (`CitizenManager`, `ColonyPackage`, `CommonStructures`,
  `EventManager`, `ManagedAnimal`, `RaiderManager`, `RegisteredStructures`,
  `Statistics`) — donnée figée par test, pas une règle (ex-`api.rs:395-404`).
  `total_java_lines()` = 1 909, `total_declared()` = 209.
- `Method { of, line, name, returns, kind }` ; `Kind::{Abstract, Default,
  Static}` ; `Returns::{Void, Bool, Int, Float, Double, Object(&str)}`
  (un seul `Float` : `IAnimalDataView.getCombatCooldown:38` ; un seul
  `Double` : `ICitizenManager.maxCitizensFromResearch:102`).
  `METHOD_COUNT = 209` ; `declares`/`at`/`find`/`overloads`/`count`.
- `Answer { of, line, home }` ; `Home::{Elsewhere(&str), Here(&str),
  Refused(&str)}` (`symbol()`, `answers()`) ; `ANSWER_COUNT = 165` ;
  `ask(of, name)` (remplacement de `colony.getCitizenManager().getMaxCitizens()`,
  ex-`wiring.rs:371`), `answer_at`, `summon` (`Owner::Module` ou
  `Refusal::NoOwner`), `answered`/`refused`/`open`, `total_answered` (155),
  `total_refused` (10), `total_open` (44).
- `Refusal::{NotDeclared, NoAnswer, Refused{why}, NoOwner}` avec nom stable
  `manager_views.refusal.*` (ex-`wiring.rs:331-353`).
- Les deux seules règles « d'ici » (ex-`mod.rs:136-148`) :
  `offset_ticks(tick_count, managed_animal_id)` =
  `tickCount + 7 * managedAnimalId` en `wrapping_*`, `OFFSET_TICK_MULTIPLIER
  = 7` (`CitizenConstants.java:109`, `IManagedAnimal:66-69`) ; et les 7
  `default` purement délégants (`Delegation { of, line, to, name }`,
  `DELEGATIONS`, `delegation(of, line)`, `Delegation::target`) : 2 dans
  `ICitizenManager` (`:31`, `:44` → `IEntityManager.spawnOrCreateCivilian`)
  et 5 dans `ITravellingManager` (`:20`, `:31`, `:50`, `:73`, `:98`).
  Les 10 autres `default` portent une vraie règle et étaient chez
  `manager_05::registry` / l'`offset_ticks` ci-dessus.
- Constantes de refus : `WIRE` = « aucun paquet client dans un mod wasm »,
  `HANDLE` = « EntityDataAccessor absent du SDK », `ENTITY` = « une poignée
  d'entité n'est pas une valeur », `DELEGATION` = `manager_views::delegation`
  (ex-`wiring.rs:124-135`).

Répartition des 165 `ANSWERS` : 147 `Home::Elsewhere` (un autre module porte
la règle), 8 `Home::Here` (les 7 délégations + `getOffsetTicks`), 10
`Home::Refused` (§3). Total : 155 répondus + 10 refusés + 44 ouverts = 209.

## 2. Les dix-sept interfaces

Tableau repris d'ex-`mod.rs:57-79` (Java = lignes du fichier interface ;
membres = déclarations ; verdicts : couvert 6 interfaces/39 membres,
couvert sauf le fil 3/21, partiel 8/149 — somme 17/209) :

| `Iface` (Java) | lignes | membres | implémentée par (Java) | portée par (port) | verdict |
| --- | ---: | ---: | --- | --- | --- |
| `AnimalData` (`IAnimalDataView`) | 40 | 4 | `AnimalDataView:13` (vue) | châssis | partiel |
| `AnimalManager` (`IAnimalManager`) | 105 | 13 | `AnimalManager:32` | `manager_03::animal` | partiel |
| `CitizenManager` (`ICitizenManager`) | 185 | 25 | `CitizenManager:59` | `manager_04::citizens` | partiel |
| `ColonyPackage` (`IColonyPackageManager`) | 98 | 14 | `ColonyPackageManager:29` | `manager_04::subscribers` | fil |
| `CommonStructures` (`ICommonRegisteredStructureManager`) | 248 | 15 | `RegisteredStructureManager:56` | `manager_05::registry` | partiel |
| `EntityManager` (`IEntityManager`) | 116 | 13 | `CitizenManager:59` et `VisitorManager:38` | `manager_04::citizens` + `manager_07::visitors` | partiel |
| `EventDescription` (`IEventDescriptionManager`) | 33 | 3 | `EventDescriptionManager:30` | `manager_04::events` | fil |
| `EventManager` (`IEventManager`) | 112 | 13 | `EventManager:32` | `manager_05::events` + `events::raid` | couvert |
| `EventStructure` (`IEventStructureManager`) | 43 | 4 | `EventStructureManager:43` | `manager_05::structure` | couvert |
| `GraveManager` (`IGraveManager`) | 94 | 10 | `GraveManager:41` | `manager_05::graves` | couvert |
| `ManagedAnimal` (`IManagedAnimal`) | 69 | 11 | `CavalryHorseEntity:83` (entité) | châssis | partiel |
| `RaiderManager` (`IRaiderManager`) | 208 | 25 | `RaidManager:76` | `manager_03::raid` | partiel |
| `RegisteredStructures` (`IRegisteredStructureManager`) | 286 | 35 | `RegisteredStructureManager:56` | `manager_05::registry` | partiel |
| `Reproduction` (`IReproductionManager`) | 16 | 1 | `ReproductionManager:33` | `manager_06::reproduction` | couvert |
| `Statistics` (`IStatisticsManager`) | 121 | 12 | `StatisticsManager:22` | `advancements::stats` | partiel |
| `Travelling` (`ITravellingManager`) | 117 | 10 | `TravellingManager:30` | `manager_06::travelling` | couvert |
| `Visitor` (`IVisitorManager`) | 18 | 1 | `VisitorManager:38` | `manager_07::visitors` | couvert |

Les deux « châssis » (`AnimalData`, `ManagedAnimal`) sont exactement les
deux interfaces non implémentées par un `*Manager` en Java, et exactement
celles que `summon` refusait (`Refusal::NoOwner`) : la règle « pas de
gestionnaire Java ⇒ pas de module » tenait sur les 17 (ex-`mod.rs:96-122`).

### Les 209 membres, interface par interface

Format : `nom:ligneJava`, `[d]` = `default`, `[s]` = `static` (les autres
sont abstraits). C'est la table ex-`methods.rs` (`METHODS`), recopiée
sans le type de retour (conservé seulement pour les deux cas uniques
Float/Double signalés au §1).

- **`IAnimalDataView`** (`AnimalData`, 4) : deserialize:16, getId:23, getHomeBuilding:31, getCombatCooldown:38.
- **`IAnimalManager`** (`AnimalManager`, 13) : getCurrentAnimalCount:26, registerAnimal:33, getAnimal:41, getAnimals:46, getAnimalsOfClassByHome:52, createAndRegisterAnimalData:59, read:66, write:73, onColonyTick:80, tickAnimalData:87, markDirty:92, clearDirty:97, sendPackets:105.
- **`ICitizenManager`** (`CitizenManager`, 25) : spawnOrCreateCitizen:22, spawnOrCreateCitizen:31[d], spawnOrCreateCitizen:44[d], getJoblessCitizen:55, calculateMaxCitizens:60, createAndRegisterCivilianData:63, resurrectCivilianData:74, getCitizens:81, getMaxCitizens:88, getPotentialMaxCitizens:95, maxCitizensFromResearch:102, getCurrentCitizenCount:109, setMaxCitizens:116, setPotentialMaxCitizens:123, checkCitizensForHappiness:128, tickCitizenData:133, updateCitizenMourn:140, updateCitizenSleep:147, getRandomCitizen:154, injectModifier:161, onCitizenSleep:166, getCivilian:169, onWakeUp:174, afterBuildingLoad:179, onFlagChange:184.
- **`IColonyPackageManager`** (`ColonyPackage`, 14) : getLastContactInHours:18, setLastContactInHours:25, getCloseSubscribers:32, updateSubscribers:37, updateAwayTime:42, sendColonyViewPackets:47, sendPermissionsPackets:52, sendWorkOrderPackets:57, setDirty:62, addCloseSubscriber:69, addImportantColonyPlayer:76, removeImportantColonyPlayer:83, removeCloseSubscriber:90, getImportantColonyPlayers:97.
- **`ICommonRegisteredStructureManager`** (`CommonStructures`, 15) : getTownHall:33, hasWarehouse:40, getBuilding:48[d], getBuildings:59, hasTownHall:66, getBuilding:75[d], getBestBuilding:95[d], getBestBuilding:108[d], getBestBuilding:120[d], getBestBuilding:133[d], getRandomBuilding:161[d], getFirstBuildingMatching:188[d], hasBuilding:207[d], getBuildingExtensions:241, getColony:247.
- **`IEntityManager`** (`EntityManager`, 13) : registerCivilian:26, unregisterCivilian:33, read:40, write:47, sendPackets:55, getCivilianDataMap:65, getCivilian:73, spawnOrCreateCivilian:84, createAndRegisterCivilianData:91, removeCivilian:98, markDirty:103, clearDirty:108, onColonyTick:115.
- **`IEventDescriptionManager`** (`EventDescription`, 3) : addEventDescription:21, computeNews:26, serialize:32.
- **`IEventManager`** (`EventManager`, 13) : addEvent:23, getAndTakeNextEventID:30, registerEntity:38, unregisterEntity:46, onEntityDeath:54, onNightFall:59, onTileEntityBreak:67, onColonyTick:75, getEventByID:83, getEvents:90, readFromNBT:97, writeToNBT:104, getStructureManager:111.
- **`IEventStructureManager`** (`EventStructure`, 4) : spawnTemporaryStructure:21, loadBackupForEvent:28, readFromNBT:35, writeToNBT:42.
- **`IGraveManager`** (`GraveManager`, 10) : read:22, write:29, onColonyTick:36, reserveGrave:44, unReserveGrave:51, reserveNextFreeGrave:58, createCitizenGrave:70, getGraves:78, addNewGrave:86, removeGrave:93.
- **`IManagedAnimal`** (`ManagedAnimal`, 11) : getEntity:16, getColonyIdAccessor:21, getAnimalIdAccessor:26, getManagedAnimalId:31, setManagedAnimalId:36, getColonyId:41, setColonyId:46, getAnimalData:51, getAnimalDataView:56, setAnimalData:61, getOffsetTicks:66[d].
- **`IRaiderManager`** (`RaiderManager`, 25) : canHaveRaiderEvents:32, willRaidTonight:39, setCanHaveRaiderEvents:46, setRaidNextNight:53, areSpiesEnabled:60, setSpiesEnabled:67, raiderEvent:74, calculateSpawnLocation:81, getLastSpawnPoints:88, calculateRaiderAmount:96, isRaided:103, onNightFall:108, getNightsSinceLastRaid:115, setNightsSinceLastRaid:122, canRaid:129, getColonyRaidLevel:136, getRandomBuilding:143, getRaidDifficultyModifier:150, onLostCitizen:156, write:162, read:168, getLostCitizen:175, onRaiderDeath:182, onRaidEventFinished:184, setPassThroughRaid:189.
- **`IRegisteredStructureManager`** (`RegisteredStructures`, 35) : read:38, write:45, clearDirty:50, sendPackets:58, onColonyTick:65, cleanUpBuildings:72, getLeisureSites:79, addLeisureSite:86, removeLeisureSite:93, getClosestWarehouseInColony:102, getMysticalSiteMaxBuildingLevel:109, hasMysticalSite:116, removeBuilding:124, markBuildingsDirty:129, markBuildingExtensionsDirty:134, addNewBuilding:144, hasGuardBuildingNear:152, guardBuildingChangedAt:160, setTownHall:167, removeWareHouse:174, getWareHouses:181, removeMysticalSite:188, getMysticalSites:195, canPlaceAt:205, keepChunkColonyLoaded:213, getHouseWithSpareBed:220, onBuildingUpgradeComplete:228, getRandomLeisureSite:235, getMatchingBuildingExtension:243, addBuildingExtension:252, removeBuildingExtension:259, getMatchingBuildingExtension:266, addBuildingExtensionIfMissing:273, clearPendingPrestigeCalc:279, getColonyPrestige:285.
- **`IReproductionManager`** (`Reproduction`, 1) : onColonyTick:15.
- **`IStatisticsManager`** (`Statistics`, 12) : increment:24, incrementBy:33, getStatTotal:40, getStatsInPeriod:49, serialize:57, deserialize:63, readFromNBT:70, writeToNBT:77, getStatTypes:84, getStatEntries:91, clear:97, aggregateStats:105[s].
- **`ITravellingManager`** (`Travelling`, 10) : isTravelling:20[d], isTravelling:31[d], isTravelling:42, getTravellingTargetFor:50[d], getTravellingTargetFor:61, startTravellingTo:73[d], startTravellingTo:88, finishTravellingFor:98[d], finishTravellingFor:111, recallAllTravellingCitizens:116.
- **`IVisitorManager`** (`Visitor`, 1) : getVisitor:17.

## 3. Répondus, refusés, ouverts — ce que la table disait

**Répondus (155)** : 147 renvoient à un symbole d'un module existant
(exemples ex-`wiring.rs`) — `manager_03::animal::Entry::{id,home,combat_cooldown}`,
`manager_04::citizens::Manager::*`, `manager_05::registry::Registry::*`
(25 réponses pour `RegisteredStructures`, le plus gros porteur),
`manager_06::travelling::Book::*`, `manager_07::visitors::Visitors::get`,
`advancements::stats::Stats::*`. Aucune règle de gestionnaire n'était
écrite dans ce module (ex-`mod.rs:131-133` : « pas une seconde réponse »).

**Refusés nommément (10)** — réponse négative motivée, pas un trou :

| refus | membres |
| --- | --- |
| `WIRE` (7) | `IAnimalDataView.deserialize:16` ; `IColonyPackageManager.sendColonyViewPackets:47`, `sendPermissionsPackets:52`, `sendWorkOrderPackets:57` ; `IEventDescriptionManager.serialize:32` ; `IStatisticsManager.serialize:57`, `deserialize:63` |
| `HANDLE` (2) | `IManagedAnimal.getColonyIdAccessor:21`, `getAnimalIdAccessor:26` (`EntityDataAccessor`) |
| `ENTITY` (1) | `IManagedAnimal.getEntity:16` |

**Ouverts (44)** — ni réponse ni refus ; `ask` rendait `Refusal::NoAnswer`.
Liste ex-`MANQUANT.md` (§§1-6), conservée ici :

| § | famille | n | membres (interface:nom:ligne) |
| --- | --- | ---: | --- |
| 1 | tirages aléatoires (le tirage est donné par l'appelant, jamais pris) | 4 | `CitizenManager.getRandomCitizen:154`, `RaiderManager.getRandomBuilding:143`, `RegisteredStructures.getRandomLeisureSite:235`, `CommonStructures.getRandomBuilding:161` |
| 2 | « le meilleur bâtiment » (déjà `manager_05::registry::closest_warehouse`, à généraliser là-bas) | 6 | `CommonStructures.getBestBuilding:95/:108/:120/:133`, `getFirstBuildingMatching:188`, `hasBuilding:207` |
| 3 | demande le monde ou l'entité (câblage, pas API) | 13 | `CitizenManager.spawnOrCreateCitizen:22`, `resurrectCivilianData:74`, `checkCitizensForHappiness:128`, `injectModifier:161`, `onCitizenSleep:166`, `onWakeUp:174`, `afterBuildingLoad:179`, `onFlagChange:184` ; `EntityManager.spawnOrCreateCivilian:84` ; `RegisteredStructures.canPlaceAt:205`, `onBuildingUpgradeComplete:228`, `addBuildingExtensionIfMissing:273` ; `AnimalManager.tickAnimalData:87` |
| 4 | boucle de tick de colonie / persistance des civils (hook global, orchestration) | 5 | `AnimalManager.onColonyTick:80` ; `RegisteredStructures.onColonyTick:65`, `cleanUpBuildings:72` ; `EntityManager.read:40`, `write:47` |
| 5 | collections privées et état d'entité (pas de champ colonie/poignée dans le port) | 11 | `CommonStructures.getColony:247` ; `RegisteredStructures.clearDirty:50` ; `Statistics.getStatEntries:91` ; `RaiderManager.getLastSpawnPoints:88`, `canRaid:129` ; `ManagedAnimal.setManagedAnimalId:36`, `getColonyId:41`, `setColonyId:46`, `getAnimalData:51`, `getAnimalDataView:56`, `setAnimalData:61` |
| 6 | sans cause commune (non écrits, ou conjonction manquante) | 5 | `AnimalManager.getAnimals:46`, `RegisteredStructures.getMysticalSiteMaxBuildingLevel:109`, `keepChunkColonyLoaded:213`, `sendPackets:58` ; `RaiderManager.calculateSpawnLocation:81` |

Le §6 de l'ex-`MANQUANT.md` détaille membre par membre ce qui lèverait
chaque point (paramètre `draw: u32`, `Registry::best_building`, itérateur
stats, champ `Manager` raid, conjonction `crate::manager`, etc.) — tout
est hors de ce module : ce sont des demandes aux modules porteurs (§4),
pas des pertes du retrait de la table.

Les deux sites candidats examinés et écartés par le module lui-même
(ex-`wiring.rs:44-53`) : `ask` dans `wiring::summary` via
`commands::reply::render` (recherche/config absentes du record, `ask`
rend un symbole pas une valeur — appel creux refusé) et `offset_ticks`
(appelants Java client `CavalryHorseEntity.java:252`,
`VisitorCitizen.java:515`, branches absentes du port). Déblocage noté à
l'époque : un tick client cavalry/visitor, ou un périmètre autorisant
`src/commands/reply.rs`.

## 4. Ce qui reste vivant

Les règles répondent toujours là où `Home::Elsewhere` les citait :
`manager_03::animal` / `manager_03::raid`, `manager_04::{citizens, events,
subscribers}`, `manager_05::{registry, events, structure, graves}`,
`manager_06::{reproduction, travelling}`, `manager_07::visitors`,
`advancements::stats` — plus `events::raid` et, pour les 8 réponses
`Home::Here`, les deux formules du §1 (`offset_ticks`, les 7 délégations),
à re-loger chez un vrai appelant le jour où un tick client ou un objet
gestionnaire existe. Rien d'autre ne dépendait du module : aucun
`manager_views::` hors de son dossier (mesure T-0370, §intro).

## 5. Condition de retour

Recréer l'objet gestionnaire (`colony.getCitizenManager()`…) serait la
seule façon de rendre la table appelable — c'est précisément ce que le
port refuse par construction (ex-`mod.rs:14`). À défaut, les questions
« qui répond de ce membre ? » se lisent dans ce census et se règlent
dans les modules porteurs (§3, §4).
