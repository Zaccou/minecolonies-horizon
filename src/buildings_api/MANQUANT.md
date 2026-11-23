# MANQUANT — `buildings_api`

Ce qui n'est **pas** porté, mesuré sur `minecolonies-src` et sur le port. Chaque entrée dit ce que
l'appelant ne peut pas faire et ce qu'il doit faire à la place. Aucun de ces manques n'est comblé par du
code fictif.

---

## M-1 — `IBuildingWorkerView.hasEnoughWorkers` : déclarée, jamais implémentée

**Mesure.** `grep -rn "hasEnoughWorkers" minecolonies-src` → **1 résultat**, la déclaration
`api/colony/buildings/IBuildingWorkerView.java:53`. Aucune classe de `core/` ne la surcharge.

**Conséquence.** Le port doit *choisir* un sens, et il choisit la comparaison que le reste du code fait
déjà : `assigned >= getModuleMax` (`core/colony/buildings/modules/AbstractAssignedCitizenModule.java:105-109`,
`isFull`). C'est `workers::has_enough_workers`, qui passe par `Hut::seats` et refuse par nom au lieu de
répondre `false`.

**Si le vrai sens diffère** (par exemple « au moins un ouvrier »), c'est une ligne de `workers.rs` à
changer et le test `enough_workers_compares_against_the_module_max` à retrancher contre la source.

## M-2 — la moitié client de `IBuildingWorkerView`

Non portés : `getWorkerId()` / `addWorkerId(int)` / `removeWorkerId(int)`
(`IBuildingWorkerView.java:16-46`), `getWindow()` / `openGui(boolean)` / `deserialize(FriendlyByteBuf)`
(`views/IBuildingView.java`), `setCustomName(String)`.

**Pourquoi.** La liste des ids d'ouvriers est remplie par un gestionnaire de paquets
(`AssignUnassignMessage`), et une fenêtre est un `BOWindow` — deux choses qu'un mod était censé n'avoir
qu'en un seul sens ici. Le port garde **un** côté : l'état est dans
`crate::colony_buildings::Hut` et `crate::buildings_core::Guard`, la vue n'existe pas.

**Ce qu'un appelant fait.** Il lit `Surface::assigned()` (l'ouvrier du record) et les sièges par module
(`Surface::seats`), et il dessine lui-même.

## M-3 — les 14 méthodes de requête de `IBuilding`

Non portés : `createRequest` (×2), `hasWorkerOpenRequests`, `getOpenRequests`,
`hasWorkerOpenRequestsFiltered`, `hasOpenSyncRequest`, `hasWorkerOpenRequestsOfType`,
`getOpenRequestsOfType`, `hasCitizenCompletedRequests`, `hasCitizenCompletedRequestsToPickup`,
`getCompletedRequestsOfCitizenOrBuilding`, `overruleNextOpenRequestWithStack`,
`isItemStackInRequest`, `createPickupRequest` (`IBuilding.java:282-369`).

**Pourquoi.** Elles demandent un gestionnaire de colonie (allocation de jetons, les neuf magasins de
données, le tick de résolution). `crate::requests` porte la requête, la file, le résolveur et son choix —
pas le gestionnaire. `RAPPORT_PORT_REQUESTS.md` §6 le dit déjà côté requêtes.

**Ce qu'un appelant fait.** Il construit un `crate::requests::Request` avec
`crate::manager_07::building_requester::BuildingRequester`, qui est le pont existant entre une hutte et le
système de requêtes, et il interroge la `Queue`.

## M-4 — l'entité de bloc et les capacités de `IBuildingContainer`

Non portés : `getTileEntity` / `setTileEntity`, `getCapability(Capability, Direction)`,
`registerBlockPosition(BlockState|Block, BlockPos, Level)` (`IBuildingContainer.java:68-97`).

**Pourquoi.** Ce sont des objets du moteur. `crate::buildings_core::container` modélise la **donnée** —
les positions de conteneurs, la priorité de ramassage, les piles gardées — pas le `BlockEntity` qui la
porte.

**Ce qu'un appelant fait.** Il lit `crate::buildings_core::Container` pour la donnée, et passe par les
hooks du vocabulaire pour le bloc.

## M-5 — `canEat` par type de hutte

`IBuilding.canEat` vaut `true` par défaut (`IBuilding.java:505-508`) et **huit** huttes d'ouvrier la
surchargent pour protéger leur propre production :

| Hutte | Fichier | Ce qu'elle refuse |
| --- | --- | --- |
| paysan | `workerbuildings/BuildingFarmer.java:144-160` | ses graines et son blé |
| boulanger | `workerbuildings/BuildingBaker.java:91-…` | sa farine |
| berger | `workerbuildings/BuildingShepherd.java:82-…` | — |
| vacher | `workerbuildings/BuildingCowboy.java:107-…` | — |
| plantation | `workerbuildings/BuildingPlantation.java:175-…` | — |
| apiculteur | `workerbuildings/BuildingBeekeeper.java:134-…` | — |
| livreur | `workerbuildings/BuildingDeliveryman.java:52-…` | — |
| porcher | `workerbuildings/BuildingSwineHerder.java:55-…` | — |

**Où en est le port.** `Surface::can_eat` applique la règle **générale**
(`crate::items::food::citizen_can_eat`, `api/util/FoodUtils.java:50`) au niveau équivalent de la hutte.
Les exceptions ci-dessus ne sont pas portées : chacune a besoin de la liste d'items du module
(`getOwnedExtensions()` pour le paysan, l'inventaire de recettes pour le boulanger), qui n'est pas dans
cette tranche.

## M-6 — l'extraction des tags d'un blueprint

`Locations` est la **carte** que `getLocationsFromTag` lit (`AbstractBuildingContainer.java:196-204`,
source : `getCachedWorldTagNamePosMap()` de l'entité de bloc). Personne ne la remplit encore : le lecteur
de blueprints du port (`crate::blueprint`) lit les blocs, pas le composé de tags de Structurize.

**Conséquence.** `Surface::tag_all` / `tag_first` répondent correctement sur une carte vide (liste vide,
puis `NoLocationForTag`), donc **rien ne ment** — mais une hutte réelle n'a aucun tag tant que
l'extraction n'existe pas, et les règles qui en dépendent (le sommeil de l'artisan
`AbstractEntityAICrafting.java:197-222`, les deux chevaliers de la maison de garde
`BuildingGateHouse.java:118`) ne peuvent pas encore être exercées.

## M-7 — `IBuilding.getJobName`, déclarée, jamais implémentée

**Mesure.** `grep -rn "getJobName" minecolonies-src` → **2 résultats**, les deux déclarations
(`IBuildingWorker.java:66`, `IBuildingWorkerView.java:67`).

**Conséquence.** `workers::job_name` répond le chemin du métier (`builder`), ce que fait le frère
implémenté `getJobDisplayName` en lisant `jobEntry.getTranslationKey()`
(`WorkerBuildingModule.java:250-253`). Si Java un jour répond le nom traduit, c'est la même ligne à
changer.

## M-8 — les surcharges de `IBuilding` qui demandent le monde ou l'inventaire

Non portées dans cette tranche, et où chacune vit déjà quand elle est portée :

| Méthode | Ce qu'il lui faut | Où |
| --- | --- | --- |
| `calculatePrestige(Blueprint)` / `asyncPrestigeRecalc()` | `SchemAnalyzerUtil`, une lecture de blueprint | rien — la prestation est **portée**, jamais calculée (`crate::building::Building::prestige`) |
| `getRequiredItemsAndAmount()` | les règles « je garde N de ceci » par type, 20+ surcharges | partiellement `crate::buildings_core::container::Kept` |
| `canBeGathered()` | la règle de ramassage | `crate::building::behaviour::be_gathered` |
| `isMatchingBlock(Block)` | bloc → type | `crate::building::behaviour::kind_of_block` |
| `sort(CombinedItemHandler)` | l'ordre de tri de l'inventaire | rien — voir `crate::inventory` |
| `pickUp(Player)` | l'inventaire du joueur | rien |
| `processOfflineTime(long)` | l'horloge | rien |
| `onColonyTick(IColony)` | le tick | `crate::wire_tick` |

## M-9 — `IModuleContainerView` et `IBuildingView`

Le côté client : `getModuleViewByType`, `getModuleView(int)`, `hasModuleView`,
`getModuleViews(Class)`, `registerModule`, `getAllModuleViews`, `getOpenRequestsByCitizen`,
`getResolverIds`, `getBuildingDmPrio`, `getHoverWarningForLevel`. Toute la question « que montre la
fenêtre » est hors de cette tranche — le port a un seul côté, et
`crate::colony_buildings::MANQUANT.md` porte déjà les vues de module qui énoncent une règle à elles.
