# Audit — les vingt plus grosses classes Java jamais citées sans verdict

**Verdict général : mesuré, pas opiné.** Suite de la série `AUDIT_CLASSES_NON_CITEES.md`
… `AUDIT_CLASSES_NON_CITEES_9.md` (rangs 1-201, « Fin de série »
`AUDIT_CLASSES_NON_CITEES_9.md:204`) : ce document tranche les vingt plus grosses
classes encore jamais citées **sans** verdict dans ces pages, sur la même mesure.
Aucun code touché, aucune compilation : mesures et lectures seules.

## Mesure (reproductible)

- **Base mesurée** : `a2d537c2e1b5` (`git rev-parse --short HEAD` → `a2d537c2` dans ce
  worktree), ticket T-0382. Java lu en lecture seule dans
  `/workspace/minecolonies-src/src/main/java`.
- **Extraction** (Python pur, depuis le worktree) : noms distincts des `*.java` de
  l'arbre Java ; « citée » si `\b<Classe>\.java\b` apparaît dans un `*.rs` de `src/`
  (définition héritée de `port-etat.py`, cf. `AUDIT_CLASSES_NON_CITEES.md` § Méthode) ;
  lignes = nombre de `\n` du fichier **+ 1**.
- **Résultat** : **2062 noms distincts (2105 fichiers), 1855 cités, 207 jamais citées** —
  identique au compte du ticket (13/12, base `a2d537c2`).
- **Déjà tranchées** : noms extraits des neuf pages précédentes (tables `| n | Nom |`
  et listes de familles `` `Nom (n°NNN)` ``) = **201 noms**. Croisé avec les 207 :
  **177 déjà tranchés**, 24 tranchés désormais cités (hors des 207), et **30 jamais
  citées sans verdict**. Les vingt classes ci-dessous sont les rangs 1-20 de ces 30
  (lignes décroissantes, nom ascendant en cas d'égalité).
- **Les six classes nommées par le ticket sont déjà tranchées** — citées ici, pas
  re-tranchées :

  | Classe (lig.) | Rang et preuve dans la série précédente |
  |---|---|
  | MinecoloniesMinecart (411) | n°1, `AUDIT_CLASSES_NON_CITEES.md:60` |
  | PermissionsView (375) | n°3, `AUDIT_CLASSES_NON_CITEES.md:62` |
  | ICraftingBuildingModule (338) | n°4, `AUDIT_CLASSES_NON_CITEES.md:63` |
  | ChunkCache (312) | n°6, `AUDIT_CLASSES_NON_CITEES.md:65` |
  | InventoryFunctions (250) | n°8, `AUDIT_CLASSES_NON_CITEES.md:67` |
  | ICompatibilityManager (249) | n°9, `AUDIT_CLASSES_NON_CITEES.md:68` |

## Méthode

- **Plus gros consommateur Java** : autre fichier Java que le fichier propre de la
  classe (l'implémentation comprise), avec le plus d'occurrences du mot entier du nom
  de classe ; égalité tranchée par chemin ascendant, ex æquo signalés dans le détail.
  Le compteur est entre parenthèses.
- **Verdicts**, même ordre que celui d'`AUDIT_CLASSES_NON_CITEES.md` § Méthode :
  1. `portee ailleurs` seulement si une implémentation Rust du comportement existe
     (type, fonction) — une ligne de catalogue ne suffit pas ;
  2. `API manquante` si un `MANQUANT.md` (ou le census qui le recopie) nomme un
     primitif absent qui bloque (ligne citée) ;
  3. `client hors SPEC` si la nature Java est rendu/GUI/vue réseau cliente ;
  4. `a porter` sinon (résiduel).
  Correspondance avec les étiquettes du ticket : `a porter` = **portable maintenant**,
  `API manquante` = **bloque par primitive absente citée**, `client hors SPEC` =
  **client seul**. `portee ailleurs` est conservé de la série précédente : les trois
  étiquettes du ticket présupposent du travail restant, pas le cas quand le Rust porte
  déjà le comportement sous un autre nom.
- **Census existants cités, pas refaits** : les interfaces de gestionnaires ont leur
  census membre par membre dans `docs/manager_views.md` (ex-`manager_views`, retiré
  T-0370 ; états `couvert`/`partiel`/`fil` et familles d'ouverts au §3) ; les contrats
  de pathfinding dans `docs/pathfinding_api.md` (ex-`pathfinding_api`, retiré T-0370).
- **Seuil** : à 34 lignes, le rang 20 (`AbstractRendererDrownedPirate`) est retenu par
  nom ascendant ; les quatre ex æquo non retenus sont `AbstractRendererEgyptian`,
  `AbstractRendererPirate`, `IEventDescriptionManager`, `IWorkOrderView` (rangs 21-24
  des 30 sans verdict).
- **Collisions** : 2105 fichiers pour 2062 noms distincts ; aucune des vingt n'est un
  nom en double.
- **Limites** : le SDK est hors de portée dans ce conteneur (lien `.horizon` présent,
  cible absente — même limite que `src/_audit/ORPHELINS.md:21-24`) et aucun `SPEC.md`
  n'existe dans l'arbre (vérifié : `**/SPEC.md` = 0 fichier ; le `SPEC.md:28` cité par
  la série précédente n'a donc pas été rejoué). Les verdicts « client seul » ci-dessous
  reposent sur la preuve Java de chaque classe, pas sur la SPEC.

## Récapitulatif

| # | Classe | Lig. | Plus gros consommateur Java | Verdict |
|---|---|---|---|---|
| 1 | ITravellingManager | 118 | `TravellingManager.java` (2) | portee ailleurs |
| 2 | IEntityManager | 117 | `ICitizenManager.java` (1, ex æquo) | a porter (reste) |
| 3 | IEventManager | 113 | `Colony.java` (2, ex æquo) | portee ailleurs |
| 4 | IAnimalManager | 106 | `Colony.java` (2, ex æquo) | a porter (reste) |
| 5 | AnimalDataView | 100 | `ColonyView.java` (1) | client hors SPEC |
| 6 | IColonyPackageManager | 99 | `Colony.java` (2, ex æquo) | API manquante |
| 7 | IGraveManager | 95 | `Colony.java` (2, ex æquo) | portee ailleurs |
| 8 | IMinecoloniesNavigator | 77 | `PathingStuckHandler.java` (3) | portee ailleurs (éclatée) |
| 9 | IEventStructureManager | 44 | `EventManager.java` (2, ex æquo) | portee ailleurs |
| 10 | IWareHouse | 43 | `DeliverymenRequestResolver.java` (10) | a porter |
| 11 | ModContainerInitializers | 43 | `MineColonies.java` (1) | API manquante |
| 12 | BarracksStatisticsModule | 42 | `BuildingModules.java` (2) | API manquante |
| 13 | IAnimalDataView | 41 | `ColonyView.java` (4) | API manquante |
| 14 | CitizenDiedModEvent | 40 | `EntityCitizen.java` (2) | portee ailleurs |
| 15 | ModLootTables | 40 | `DefaultFishermanLootProvider.java` (13) | portee ailleurs |
| 16 | DefaultGlassblowerCraftingProvider | 35 | `GatherDataHandler.java` (1) | a porter (vide) |
| 17 | DefaultPlanterCraftingProvider | 35 | `GatherDataHandler.java` (1) | a porter (vide) |
| 18 | DefaultSawmillCraftingProvider | 35 | `GatherDataHandler.java` (1) | a porter (vide) |
| 19 | IPathJob | 35 | `AbstractAdvancedPathNavigate.java` (8) | portee ailleurs (éclatée) |
| 20 | AbstractRendererDrownedPirate | 34 | `RendererDrownedArcherPirate.java` (1, ex æquo ×3) | client hors SPEC |

## Détail

### 1. `ITravellingManager` (118 lig.) — `portee ailleurs`

`api/colony/managers/interfaces/ITravellingManager.java` : 10 membres (`:20,31,42,50,61,73,88,98,111,116`).
Census : `couvert`, tableau `docs/manager_views.md:121`, liste `:151`. Rust :
`manager_06::travelling::Book` (`src/manager_06/travelling.rs:234`) — `is_travelling:246`,
`target_for:254`, `start_to:264`, `finish:278`, `recall:320`. Consommateur :
`core/colony/managers/TravellingManager.java` (2 occ., l'implémentation).

### 2. `IEntityManager` (117 lig.) — `a porter` (reste, après `partiel` au census)

`api/colony/managers/interfaces/IEntityManager.java` : 13 membres (`:26,33,40,47,55,65,73,84,91,98,103,108,115`).
Census : `partiel`, `docs/manager_views.md:111`, liste `:141`. Porteur :
`manager_04::citizens::Manager` (`src/manager_04/citizens.rs:327`, `create:426`,
`register:437`). Ouverts au census : `spawnOrCreateCivilian:84` (§3 « demande le monde
ou l'entité (câblage, pas API) », `:179`) et `read:40`/`write:47` (§4 « boucle de tick /
persistance (hook global, orchestration) », `:180`) — aucun primitif SDK nommé absent :
le reste est du câblage dans le module porteur, donc portable maintenant. Consommateur :
`ICitizenManager.java` (1 occ., ex æquo `IVisitorManager.java`, 1).

### 3. `IEventManager` (113 lig.) — `portee ailleurs`

`api/colony/managers/interfaces/IEventManager.java` : 13 membres (`:23,30,38,46,54,59,67,75,83,90,97,104,111`).
Census : `couvert`, `docs/manager_views.md:113`, liste `:143`. Rust :
`manager_05::events::EventBook` (`src/manager_05/events.rs:285`) — `take_id:334` (= Java
`getAndTakeNextEventID:30`), `add_event:343`, `register_entity:363`,
`unregister_entity:372`, `entity_died:377`, `tile_entity_broken:383`, `night_fall:392`.
Consommateur : `core/colony/Colony.java` (2 occ., ex æquo l'implémentation
`EventManager.java`, 2).

### 4. `IAnimalManager` (106 lig.) — `a porter` (reste, après `partiel` au census)

`api/colony/managers/interfaces/IAnimalManager.java` : 13 membres (`:26,33,41,46,52,59,66,73,80,87,92,97,105`).
Census : `partiel`, `docs/manager_views.md:107`, liste `:137`. Porteur :
`manager_03::animal::Registry` (`src/manager_03/animal.rs:299`) sur `Entry:87` —
`register:361`, `create:403`, `send_plan:449`, `write:482`, `read:507`. Ouverts :
`getAnimals:46` (§6 « sans cause commune », `:182`), `onColonyTick:80` (§4, `:180`),
`tickAnimalData:87` (§3, `:179`) — demandes aux modules porteurs (`:184-188`), pas de
primitif nommé : portable maintenant. Consommateur : `Colony.java` (2 occ., ex æquo
l'implémentation `AnimalManager.java`, 2).

### 5. `AnimalDataView` (100 lig.) — `client hors SPEC`

`core/colony/AnimalDataView.java` : vue cliente de `IAnimalDataView` (`:13`), champ
`ColonyView:23`, construit sur `(id, ColonyView)` (`:47`), `deserialize(FriendlyByteBuf)`
(`:59-64`, lectures `:61-63`), gets `:72,84,95`. Census : « vue client
`AnimalDataView.java:13` » (`docs/manager_views.md:31`). Consommateur unique :
`core/colony/ColonyView.java` (1 occ.). Aucun objet Rust : la forme réseau cliente est
le pendant de la ligne 13 ci-dessous.

### 6. `IColonyPackageManager` (99 lig.) — `API manquante` (bloque)

`api/colony/managers/interfaces/IColonyPackageManager.java` : 14 membres
(`:18,25,32,37,42,47,52,57,62,69,76,83,90,97`). Census : état `fil`,
`docs/manager_views.md:109`, liste `:139` ; les trois envois `sendColonyViewPackets:47`,
`sendPermissionsPackets:52`, `sendWorkOrderPackets:57` sont refusés `WIRE` (`:168`),
`WIRE` = « aucun paquet client dans un mod wasm » (`:89`). Le comportement est porté
par `manager_04::subscribers::Subscribers` (`src/manager_04/subscribers.rs:199`,
`close:213`, `add_close:251`). Consommateur : `Colony.java` (2 occ., ex æquo
l'implémentation `ColonyPackageManager.java`, 2).

### 7. `IGraveManager` (95 lig.) — `portee ailleurs`

`api/colony/managers/interfaces/IGraveManager.java` : 10 membres (`:22,29,36,44,51,58,70,78,86,93`).
Census : `couvert`, `docs/manager_views.md:115`, liste `:145`. Rust :
`manager_05::graves::Graves` (`src/manager_05/graves.rs:455`) — `read:496`, `write:516`,
`add:532`, `remove:546`, `reserve:553`, `unreserve:567`, `reserve_next_free:580`,
`tick:604`, `fill:646`. Consommateur : `Colony.java` (2 occ., ex æquo `ColonyView.java`, 2).

### 8. `IMinecoloniesNavigator` (77 lig.) — `portee ailleurs` (éclatée)

`api/entity/pathfinding/IMinecoloniesNavigator.java` : `setPathJob:27-30`, `recalc:35`,
`getPathResult:42`, `getSafeDestination:49`, `getOurEntity:56`, `setPauseTicks:63`,
`getStuckHandler:70`, `updateNodeReferences:75`. Le trait porteur a été retiré comme
construction morte (T-0370) ; census `docs/pathfinding_api.md` §3 : admission chez
`navigation::Admission` (`src/navigation/admit.rs:260`, `admit:329`), blocage chez
`entity_pathfinding::StuckHandler` (`src/entity_pathfinding/stuck.rs:194`), jobs chez
`entity_pathfinding::Job` (`src/entity_pathfinding/job.rs:440`), recherche chez
`pathfinding::plan_with` (`src/pathfinding/search.rs:245`). Limite nommée, pas un
blocage : `recalc()` est « absent, refusé nommément » (`docs/pathfinding_api.md:106`,
§ `:123-127`) — le port ne replanifie pas, l'appelant demande un nouveau job.
Consommateur : `core/entity/pathfinding/navigation/PathingStuckHandler.java` (3 occ.).

### 9. `IEventStructureManager` (44 lig.) — `portee ailleurs`

`api/colony/managers/interfaces/IEventStructureManager.java` : 4 membres
(`spawnTemporaryStructure:21`, `loadBackupForEvent:28`, `readFromNBT:35`, `writeToNBT:42`).
Census : `couvert`, `docs/manager_views.md:114`, liste `:144`. Rust :
`manager_05::structure::Plan` (`src/manager_05/structure.rs:83`), `plan:247` (spawn),
`restore:277` (recharge le backup), `Backups:204`, `write_into:297`, `read_from_colony:334`.
Consommateur : `core/colony/managers/EventManager.java` (2 occ., ex æquo
l'implémentation `EventStructureManager.java`, 2).

### 10. `IWareHouse` (43 lig.) — `a porter`

`api/colony/buildings/workerbuildings/IWareHouse.java` : `canAccessWareHouse:18`,
`upgradeContainers:25`, `getTileEntity:33`, `hasContainerPosition:41` (impl.
`BuildingWareHouse.java:84,109,165`). Rust : les trois noms snake_case
(`can_access_warehouse`, `has_container_position`, `upgrade_containers`) = **0 fichier**
`.rs` ; seule trace du concept, le fait `Role::Warehouse`
(`src/colony_requests/factories/mod.rs:426`, commentaire `:420`) — pas les méthodes.
Aucun primitif absent nommé (citoyen, `Level`, positions en valeurs) : portable
maintenant. Consommateur : `DeliverymenRequestResolver.java` (10 occ. ; 45 occ. sur
10 fichiers au total).

### 11. `ModContainerInitializers` (43 lig.) — `API manquante` (bloque)

`apiimp/initializer/ModContainerInitializers.java` : `DeferredRegister<MenuType<?>>`
(`:19`), sept enregistrements (`:22-28`), `doClientStuff`/`MenuScreens.register`
(`:31-40`). Rust : « Il n'y a pas de `DeferredRegister` » (`src/research_unlocks/MANQUANT.md:129`) ;
`MenuType` = 0 occurrence dans les `*.rs`. L'audit du module conclut « non porté et
sans objet direct » (`src/api_impl/RAPPORT.md:129`) : `crate::menu` porte la
conséquence (ouvrir le menu), pas l'enregistrement Forge. Consommateur :
`core/MineColonies.java` (1 occ.).

### 12. `BarracksStatisticsModule` (42 lig.) — `API manquante` (bloque)

`core/colony/buildings/modules/BarracksStatisticsModule.java` : un seul membre,
l'override `serializeToView:24-39` (agrège les tours via `aggregateStats:35`, puis
`serialize:39`). Rust : entré au catalogue seul (`src/building/behaviour/modules.rs:170`) ;
l'agrégation existe (`advancements::stats::Stats::absorb`, `src/advancements/stats.rs:145`,
doc `:141` « Java's `aggregateStats` »), mais `serializeToView` n'est pas porté :
« The packet has no destination in this crate » (`src/building/behaviour/stats.rs:49-53`,
MANQUANT §1) — même famille `WIRE` que `IStatisticsManager.serialize:57`
(`docs/manager_views.md:168`). Consommateur : `BuildingModules.java` (2 occ.).

### 13. `IAnimalDataView` (41 lig.) — `API manquante` (bloque sur `deserialize` seul)

`api/colony/managers/interfaces/IAnimalDataView.java` : `deserialize:16`, `getId:23`,
`getHomeBuilding:31`, `getCombatCooldown:38`. Census : `partiel`,
`docs/manager_views.md:106`, liste `:136` ; `deserialize:16` refusé `WIRE`
(`:168`, définition `:89`). Les trois gets sont répondus par les champs de
`manager_03::animal::Entry` (`src/manager_03/animal.rs:87`) : `id:88`, `home:93`,
`combat_cooldown:101`. Consommateur : `core/colony/ColonyView.java` (4 occ.).

### 14. `CitizenDiedModEvent` (40 lig.) — `portee ailleurs`

`api/eventbus/events/colony/citizens/CitizenDiedModEvent.java` : construit sur
`(ICitizenData, DamageSource)` (`:23`), `getDamageSource:35`. Rust : la variante
`CitizenDied { id, colony, citizen, damage }` (`src/events/payload.rs:281-286`, doc
`:278-280` citant `EntityCitizen.java:1626`, `die`) et son topic
(`src/events/topic.rs:182-183`). Limite : aucune construction de production relevée —
seuls tests (`src/events/tests.rs:16`) et doctest (`src/events/mod.rs:29`) la
construisent (les `CitizenDied` de `src/ui_window_15/info.rs:57` sont un autre enum).
Consommateur : `core/entity/citizen/EntityCitizen.java` (2 occ.).

### 15. `ModLootTables` (40 lig.) — `portee ailleurs`

`api/loot/ModLootTables.java` : `FISHING_FISH:19`, `FISHING_JUNK:22`,
`FISHING_TREASURE:25`, `FISHERMAN_BONUS:28-35`. Rust : les ids vivent dans la
génération de loot — `fisherman/junk` (`src/generation/loot.rs:639`), `.../treasure`
(`:643`), `.../fish` (`:647`), `fisherman/bonus{level}` (`:687`) ; « les tables sont
du contenu » (`src/compatibility/RAPPORT_AUDIT.md:187`), clé de niveau relue en
`src/compatibility/recipes.rs:446`. Pas un type manquant : du contenu généré.
Consommateur : `core/generation/defaults/workers/DefaultFishermanLootProvider.java`
(13 occ.).

### 16-18. `DefaultGlassblowerCraftingProvider`, `DefaultPlanterCraftingProvider`, `DefaultSawmillCraftingProvider` (35 lig. chacun) — `a porter` (vide)

Chacun : `getName` + `registerRecipes` **au corps vide** (`:31-33` dans les trois,
vérifié sur les trois fichiers). Rust : absence délibérée et documentée — « There is
no table for the carpenter, the planter, the glassblower or the brickmaker »
(`src/worldgen_workers/tables.rs:9-18`) ; les trois noms sont déjà dans la table des
providers (`src/game_events/gather_data.rs:88,92,93`). Non bloqués par le primitif
datagen (`src/game_events/MANQUANT.md:187-188`) qui manque aux providers frères : un
corps vide n'écrit aucun fichier. Reste un résiduel sans comportement (l'entrée
provider vide), portable maintenant. Consommateur commun :
`core/event/GatherDataHandler.java` (1 occ. chacun).

### 19. `IPathJob` (35 lig.) — `portee ailleurs` (éclatée)

`api/entity/pathfinding/IPathJob.java` : `extends Callable<Path>` (`:15`),
`getResult:21`, `getPathingOptions:27`, `getEntity:29`, `getActualWorld:31`,
`getStart:33`. Census `docs/pathfinding_api.md` §2 (`:60-76`) : `getStart` →
`PathJob::start` (`:71`), options → `entity_pathfinding::Options`, exécution →
`plan_with` (`src/pathfinding/search.rs:245`) ; résultat/entité/monde restent chez
l'appelant (`Progress`, `Body`, `WorldView`). Le trait porteur a été retiré (T-0370) ;
les jobs vivent en `entity_pathfinding::Job` (`src/entity_pathfinding/job.rs:440`,
`options:586`). Limite héritée du census : 13 des 14 jobs concrets restent non
exécutables, la recherche ne connaissant qu'une destination exacte (`:79`, `:183`) —
dette des jobs, pas de cette interface. Consommateur :
`AbstractAdvancedPathNavigate.java` (8 occ.).

### 20. `AbstractRendererDrownedPirate` (34 lig.) — `client hors SPEC`

`core/client/render/mobs/drownedpirates/AbstractRendererDrownedPirate.java` :
`extends HumanoidMobRenderer` (`:18`), construit un `ItemInHandLayer` (`:20-23`),
override `render` (`:28-32`). Paquet `core/client/render/…`, 0 occurrence Rust :
un renderer client, sans objet serveur à porter. Consommateur : ex æquo à 1 occ.,
`RendererDrownedArcherPirate.java` retenu par chemin ascendant (avec
`RendererDrownedChiefPirate.java` et `RendererDrownedPirate.java`).
