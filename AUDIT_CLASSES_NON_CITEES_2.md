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
