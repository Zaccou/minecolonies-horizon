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
