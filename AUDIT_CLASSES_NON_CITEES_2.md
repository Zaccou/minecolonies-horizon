# Audit — classes Java jamais citées, rangs 41 à 70 (moitié haute)

**Verdict général : mesuré, pas opiné.** Chaque ligne porte un compteur ou un
`fichier:ligne` vérifiable. Ce document ne porte aucune classe : carte pour les
vagues suivantes. Méthode recopiée de `AUDIT_CLASSES_NON_CITEES.md` (T-0116) :
règle de verdict dans l'ordre `portee ailleurs` (implémentation Rust citée,
pas un nom en table) > `API manquante` (`MANQUANT.md` nommant le primitif) >
`client hors SPEC` (`projects/port-horizon/SPEC.md:28`) > `a porter`.

## Mesure

- **SHA mesuré** : `8b6b2155bcb944a67e656f91c7eba40030ac164f`
  (`bureau/integration`, 10/12/2026 15:51 +0100) — recopié du ticket T-0136,
  non remesuré.
- **Résultat** : `1849/2062` classes citées, **213 jamais citées**.
- **Tranche** : rangs **41-70**, soit 30 classes, 2546 lignes Java.

## Les 30 classes (rangs 41-70)

| # | Classe | Paquet | Lig. | Verdict | Preuve |
|---|---|---|---|---|---|
| 41 | DefaultRecruitmentItemsProvider | core/generation/defaults | 114 | API manquante | `src/game_events/gather_data.rs:74` (nom en table seulement) ; primitif datagen absent `src/game_events/MANQUANT.md:187` ; Java `DataProvider` `:20`, `run` `:31` |
| 42 | SoundsJson | core/generation | 112 | API manquante | seul appelant Java `DefaultSoundProvider.java:23` (`createSoundJson`) ; même primitif absent `src/game_events/MANQUANT.md:187` ; Java `:13` (`IJsonSerializable`), `:38` ; 0 occurrence Rust dans `src/generation/` (grep `sound`) |
| 43 | WorldEventContext | core/client/render/worldevent | 103 | client hors SPEC | Java `:8` `Minecraft`, `:9` `ClientLevel`, `:15` `RenderLevelStageEvent`, `:3` `WorldRenderMacros` (Structurize) ; `projects/port-horizon/SPEC.md:28` |
| 44 | PublicWorkerCraftingRequestResolverFactory | core/colony/requestsystem/resolvers/factory | 98 | a porter | `Choice::Unported` explicite `src/colony_requests/factories/mod.rs:586` (serial 20) ; `Factory` ne porte que 3 factories `:128` |
| 45 | PrivateWorkerCraftingProductionResolverFactory | core/colony/requestsystem/resolvers/factory | 98 | a porter | `Choice::Unported` `src/colony_requests/factories/mod.rs:619` (serial 21) ; test `a_crafting_request_has_no_ported_factory...` `:1074` |
| 46 | AbstractConfiguration | api/configuration | 98 | API manquante | Java `:5` `ForgeConfigSpec.*`, `:18` `createCategory(Builder)` ; SDK sans lecture de config : `src/entity_pathfinding/MANQUANT.md:205` (« Aucune lecture de configuration… ni `ForgeConfigSpec` » `:206`) |
| 47 | StationRequestResolverFactory | core/colony/requestsystem/resolvers/factory | 91 | a porter | `Choice::Unported` `src/colony_requests/factories/mod.rs:566` (serial 58) ; besoin nommé `src/colony_requests/factories/MANQUANT.md:43` |
| 48 | WarehouseConcreteRequestResolverFactory | core/colony/requestsystem/resolvers/factory | 90 | a porter | `Choice::Unported` `src/colony_requests/factories/mod.rs:576` (serial 18) ; `src/colony_requests/factories/MANQUANT.md:45` |
| 49 | WarehouseRequestResolverFactory | core/colony/requestsystem/resolvers/factory | 90 | a porter | `Choice::Unported` `src/colony_requests/factories/mod.rs:571` (serial 17) ; `src/colony_requests/factories/MANQUANT.md:44` |
| 50 | CommandEntityTrack | core/commands | 89 | a porter | version citoyen portée (`Effect::TrackCitizen` `src/commands_citizen/mod.rs:549`) mais entité quelconque impossible : `src/commands_citizen/MANQUANT.md:26` ; fix nommé `:29` (`uuid: Option<u128>` dans `target.rs`) ; Java bascule `trackingMap` `:53-63`, `SyncPath` vide `:58` (message porté `src/network/debug.rs:49`) |
| 51 | EntityInBiomeTag | api/loot | 88 | a porter | crochet SDK disponible (`src/research_unlocks/MANQUANT.md:85`) mais genre sans auditeur : `:103-106` (« n'a pas d'écouteur… n'est le sujet d'aucun module », chaîne seule `src/generation/loot.rs:624`) ; Java `LootItemCondition` `:20` |
| 52 | IStateMachine | api/entity/ai/statemachine/basestatemachine | 87 | portee ailleurs | `Machine<S,F>` `src/ai/state.rs:527` : `add` `:577` (= Java `addTransition:23`), `add_group` `:591`, `state` `:639`, `reset` `:671`, `tick` `:712` ; historique `Component` Java `:78-85` non porté |
| 53 | RecipeTypeEntry | api/crafting/registry | 86 | portee ailleurs | la règle est `StorageType` `src/crafting/kinds.rs:470` (`for_outputs` `:493`) ; dit par le module : `src/crafting_api/MANQUANT.md:157` ; transport sérialisation §8 `:146` non porté |
| 54 | CitizenRenderData | core/client/render/worldevent/highlightmanager | 85 | client hors SPEC | Java `:14` `implements IHighlightRenderData`, `:36` `startRender(WorldEventContext)` (paquet `core/client/render`) ; `src/ui_window_13/MANQUANT.md:163` (« rien… demandent un rendu ») ; `projects/port-horizon/SPEC.md:28` |
| 55 | ColonyEventDescriptionTypeRegistryEntry | api/colony/colonyEvents/registry | 83 | API manquante | registre ouvert = enum fermée de 9 types (`src/manager_04/events.rs:100`) ; sortie SDK nommée `src/manager_04/MANQUANT.md:144` (« Un registre de types de mod dans le SDK ») ; manque `:132` |
| 56 | ImmutableItemStorageFactory | core/colony/crafting | 80 | a porter | le type existe (`ImmutableItemStorage` `src/crafting_api/storage.rs:215`) mais la fabrique de sérialisation non : `src/crafting_api/MANQUANT.md:148` (§8), dossiers internes requis `:162` ; nom seul en table `src/rs_factory/init.rs:172` (serial 45) |
| 57 | AbstractBuildingModule | api/colony/buildings/modules | 80 | a porter | Java `:15` drapeau `isDirty`, `:28` `markDirty()` propage au bâtiment `:33`, `:63` producer ; aucun type de base module en Rust (grep `dirty` dans `src/building/`, `src/colony_buildings/` : seuls compteurs de `src/buildings_core/builder_state.rs:185`, sans rapport) |
| 58 | Pathfinding | core/entity/pathfinding | 78 | API manquante | Java `:46` `ThreadPoolExecutor`, `:73` `enqueue` soumet au pool ; SDK sans thread : `src/path_results/MANQUANT.md:32` (« Rien, et c'est structurel : aucune déclaration `thread`… » `:33`, mod wasm `:35`) |
| 59 | IRecipeManager | api/crafting | 78 | a porter | « pas de jeton, donc pas de `IRecipeManager` » `src/crafting_api/MANQUANT.md:97` ; table dictionnaire sans règle `:107`, attend `crate::requests` d'abord `:110` (prérequis interne, pas un primitif SDK nommé) ; seul `same_recipe` porté `:106` |
| 60 | IAssignmentModuleView | api/colony/buildings/modules | 78 | portee ailleurs | règles de l'interface en fonctions : `may_assign` `src/moduleviews/assignment.rs:256` (= Java `canAssign:51`), `is_full` `:241` (:64), `max_inhabitants` `:218` (:58) ; les vues Java elles-mêmes sont du catalogue client (`src/client_gui/modules.rs:397` = nom seul) |
| 61 | SimpleNotificationInteraction | core/colony/interactionhandling | 77 | a porter | « aucune des sept classes… `SimpleNotificationInteraction` n'est portée » `src/manager_03/MANQUANT.md:74` (table seule `src/colony_modules/interaction.rs:169`) ; règle serveur Java `:33` + retrait `active=false` `:57-65` |
| 62 | VisitorSpawnedEvent | core/colony/eventhooks/citizenEvents | 77 | portee ailleurs | `Kind::VisitorSpawn` `src/manager_04/events.rs:103` (path `visitor_spawn` `:133`) ; record `Description` `:195` porte position `:197` + nom citoyen `:198`, écrits en NBT `:260-266` — les deux champs Java (`:34`) |
| 63 | IServerWorkOrder | api/colony/workorders | 76 | portee ailleurs | type `WorkOrder` `src/colony/ordre.rs:115` : NBT `to_compound:230`/`from_compound:268` (= Java `write:49`/`read:42`) ; `can_build` `src/manager_08/work.rs:302` (= Java `canBuild:74`) ; limite : records `serializeViewNetworkData` non portés (`src/network/MANQUANT.md:27`) |
| 64 | BuildingStatisticsModule | core/colony/buildings/modules | 75 | a porter | « Rien… ne la porte pas : c'est une table de noms » `src/colony_commands/MANQUANT.md:55-58` ; Java `:19` `StatisticsManager` neuf, `:22` NBT, `:34` vue réseau |
| 65 | RecipeCraftingType | api/crafting | 75 | API manquante | `findRecipes` non porté `src/crafting_api/MANQUANT.md:177` ; primitif nommé `:181` (« le hook de recettes chargées côté moteur ») ; Java `:23` `extends CraftingType`, `:45` `findRecipes(RecipeManager…)` |
| 66 | PlayerLeavingModEvent | api/eventbus/events/colony/permissions | 74 | portee ailleurs | variante `ColonieEvent::PlayerLeaving` `src/events/payload.rs:314` (colonie, joueur, `Notices` `:318`) ; les deux drapeaux veto Java sont le type `Notices` `:135` |
| 67 | IModuleContainerView | api/colony/buildings/views | 73 | client hors SPEC | paquet `views` (miroir client de `IModuleContainer`) ; « Le côté client » `src/buildings_api/MANQUANT.md:125`, question de fenêtre hors tranche `:127` ; `projects/port-horizon/SPEC.md:28` |
| 68 | IBuildingDataManager | api/colony/buildings/registry | 72 | portee ailleurs | `from_record` `src/manager_02/building_data.rs:118` (= Java `createFrom(compound):34`), `from_tile` `:151` (= `:43`), `view_kind` `:163` (1re moitié de `createViewFrom:63`) ; `openBuildingBrowser:70` = fenêtre client, rien à porter (`src/manager_02/MANQUANT.md:52`) |
| 69 | ColonyPlayerRankChangedModEvent | api/eventbus/events/colony | 71 | portee ailleurs | variante `ColonieEvent::ColonyPlayerRankChanged` `src/events/payload.rs:217` (joueur `:220`, nouveau rang `:221`, ancien `:222` — Java `:17/:22/:27`) |
| 70 | FieldDataModifier | core/colony | 70 | a porter | Java `:23` `isCanFarm(v)` remet `numberDaysInactive=0`, `:45` `increaseInactiveDays()` — modificateur de bonheur fermier (`src/graves/RAPPORT.md:75`) ; aucun équivalent Rust (grep `inactive` dans `src/` : seuls usages sans rapport) |

## Totaux par verdict (rangs 41-70)

| Verdict | Classes | Lignes Java | Détail |
|---|---|---|---|
| portee ailleurs | 8 | 621 | n° 52, 53, 60, 62, 63, 66, 68, 69 |
| API manquante | 6 | 560 | n° 41, 42, 46, 55, 58, 65 |
| client hors SPEC | 3 | 261 | n° 43, 54, 67 |
| a porter | 13 | 1104 | n° 44, 45, 47, 48, 49, 50, 51, 56, 57, 59, 61, 64, 70 |

- **Total `a porter` de la tranche : 1104 lignes** (13 classes ;
  somme vérifiée : 98+98+91+90+90+89+88+80+80+78+77+75+70).
  Contrôle : 621+560+261+1104 = **2546**, les 30 classes du ticket.
- Rappel du total général (mesure du ticket, non remesurée) :
  `1849/2062` citées, **213 jamais citées**, 15214 lignes ;
  cette tranche (rangs 41-70) en porte 2546.

## Les cinq prochaines `a porter`

Les cinq fabriques déjà écrites en lignes `Unported` du dispatch Rust —
même module, sérial/priorité déjà en place, besoin nommé au même endroit
(`src/colony_requests/factories/MANQUANT.md`) ; prérequis : les résolveurs
qu'elles construisent.

| Classe | Paquet | Lig. | MANQUANT |
|---|---|---|---|
| PublicWorkerCraftingRequestResolverFactory (n°44) | `core/colony/requestsystem/resolvers/factory` | 98 | `src/colony_requests/factories/MANQUANT.md:47` |
| PrivateWorkerCraftingProductionResolverFactory (n°45) | `core/colony/requestsystem/resolvers/factory` | 98 | `src/colony_requests/factories/MANQUANT.md:48` |
| StationRequestResolverFactory (n°47) | `core/colony/requestsystem/resolvers/factory` | 91 | `src/colony_requests/factories/MANQUANT.md:43` |
| WarehouseRequestResolverFactory (n°49) | `core/colony/requestsystem/resolvers/factory` | 90 | `src/colony_requests/factories/MANQUANT.md:44` |
| WarehouseConcreteRequestResolverFactory (n°48) | `core/colony/requestsystem/resolvers/factory` | 90 | `src/colony_requests/factories/MANQUANT.md:45` |
