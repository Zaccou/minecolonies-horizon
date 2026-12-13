# Paquets Java partiels — inventaire, verdicts, découpage

Base `a2d537c2e1b5` (celle du ticket T-0381). Mesure du 13/12 relue et
recomptée le 2026-12-13 sur `/workspace/minecolonies-src` (2105 fichiers
Java sous `src/main/java`) et sur `src/` de ce dépôt (1043 fichiers Rust,
comme `PORT_CONTEXT.md:14`).

## Méthode (définitions, pour que les compteurs se reproduisent)

- **Citée** : le nom exact de la classe Java apparaît comme mot entier dans
  au moins un fichier `.rs` de `src/`. Ce sont presque toujours des
  références documentaires au Java (ex. `src/job_views/buildings.rs:277`
  cite `IColonyEventDescription.toDisplayString`), pas des types Rust.
- **Plus gros consommateur Java** : fichier `.java` (hors la classe elle-même)
  comptant le plus d'occurrences du nom en mot entier ; l'import et le
  `implements` comptent, donc l'implémentation concrète arrive souvent
  première avec 2 occurrences. Le nombre entre parenthèses est ce compteur.
- **Primitive absente** : aucun `struct`/`trait` Rust de ce nom dans l'index
  `/data/tags/port-horizon.tags` (`grep -E '^Nom[[:space:]]'` = 0 ligne),
  et pas d'équivalent sous un autre nom dans le port.
- **Portable maintenant** : tous les types non-JDK de la signature ont un
  équivalent Rust existant (`Pos` `src/ai/facts.rs:31` pour `BlockPos`,
  `Colony` `src/colony/colonie.rs:300` pour `IColony`, `Building`
  `src/building/instance.rs:132` pour `IBuilding`, `Blueprint`
  `src/blueprint/format.rs:342`, `mod_api::{Compound, Tag}`
  `src/manager_07/visitors.rs:64` pour le NBT) et aucun objet Minecraft
  vivant (`Level`, `ServerPlayer`, `Mob`, entité) n'est requis.

## Reproduction des compteurs ETAT

| Paquet | Lignes Java (recomptées, `wc -l`) | Citées (recomptées) | ETAT du 13/12 |
|---|---|---|---|
| `api/colony/managers/interfaces` | 1909 (17 classes) | 7/17 | 1911 lignes, 7/17 |
| `api/entity/pathfinding` | 164 (5 classes) | 2/5 | 164 lignes, 2/5 |
| `api/colony/colonyEvents/descriptions` | 161 (3 classes) | 1/3 | 161 lignes, 1/3 |
| `core/compatibility/journeymap` (`package-info.java`) | 12 (1) | 0/1 | 12 lignes, 0/1 |

Écart total : 2246 lignes recomptées contre 2248 annoncées (Δ2, fichiers
sans saut de ligne final) ; les ratios de citation sont identiques.
Sous-paquets exclus du comptage ETAT (fichiers de premier niveau seuls) :
`managers/interfaces/views/IRegisteredStructureManagerView.java` (37 l.),
`entity/pathfinding/proxy/IWalkToProxy.java` (103 l.),
`entity/pathfinding/registry/IPathNavigateRegistry.java` (21 l.) — tous
trois déjà cités côté Rust (`src/job_views/structure.rs`,
`src/pathfinding_proxy/proxy.rs`, `src/registries/path_navigation.rs`).

## 1. `api/colony/managers/interfaces` — 10 classes jamais citées (680 l.)

Citées : `ICitizenManager`, `ICommonRegisteredStructureManager`,
`IEventManager`, `IManagedAnimal`, `IRaiderManager`,
`IRegisteredStructureManager`, `IStatisticsManager`.

| Classe | L. | Plus gros consommateur Java | Verdict |
|---|---|---|---|
| `IAnimalDataView` | 40 | `core/colony/ColonyView.java` (4 occ., 5 fichiers) | **client seul** : vue réseau (`deserialize(FriendlyByteBuf)`, import l.7) ; à porter avec le paquet vues client, pas avec les managers serveur |
| `IAnimalManager` | 105 | `core/colony/managers/AnimalManager.java` (2 occ., 4 fichiers) | **bloqué** : `IAnimalData` (import l.9, 0 type Rust), `Animal` (0), `ServerPlayer` (0) |
| `IColonyPackageManager` | 98 | `core/colony/managers/ColonyPackageManager.java` (2 occ., 4 fichiers) | **bloqué** : `ServerPlayer` (import l.3, 0 type Rust) — abonnements et envois de paquets |
| `IEntityManager` | 116 | `managers/interfaces/IVisitorManager.java` (1 occ., 2 fichiers) | **bloqué** : `AbstractCivilianEntity` (l.5, 0), `ICivilianData` (l.3, 0 — 0 occurrence même en commentaire Rust), `ServerPlayer`, `Level` |
| `IEventDescriptionManager` | 33 | `core/colony/managers/EventDescriptionManager.java` (2 occ., 4 fichiers) | **bloqué** : étend `INBTSerializable<CompoundTag>` (l.6, 0 type Rust), `serialize(FriendlyByteBuf)` (l.5, 0) ; le comportement est déjà porté par `src/manager_04/events.rs:4` |
| `IEventStructureManager` | 43 | `core/colony/managers/EventStructureManager.java` (2 occ., 3 fichiers) | **portable maintenant** : `Blueprint` (l.3) → `src/blueprint/format.rs:342`, `BlockPos` → `Pos`, NBT → `mod_api::Compound` ; comportement déjà dans `src/manager_05/structure.rs:3` |
| `IGraveManager` | 94 | `core/colony/managers/GraveManager.java` (2 occ., 5 fichiers) | **bloqué** : `ICitizenData` (l.3, 0 struct/trait Rust), `Level` (l.7, aucun type `Level` du monde dans le port) |
| `IReproductionManager` | 16 | `core/colony/managers/ReproductionManager.java` (2 occ., 4 fichiers) | **portable maintenant** : méthode unique `onColonyTick(IColony)` (l.3) → `Colony` `src/colony/colonie.rs:300` |
| `ITravellingManager` | 117 | `core/colony/managers/TravellingManager.java` (2 occ., 3 fichiers) | **bloqué** : surcharges `ICitizenData`/`ICitizenDataView` (l.3-4, 0 type Rust) ; les méthodes par `int` seul seraient portables, le trait complet non |
| `IVisitorManager` | 18 | `core/colony/managers/VisitorManager.java` (2 occ., 4 fichiers) | **bloqué par parent** : étend `IEntityManager` (bloqué ci-dessus) ; `IVisitorData` (l.3) n'a pas de type Rust sous ce nom (`Visitor` existe, `src/manager_07/visitors.rs:93`) |

## 2. `api/entity/pathfinding` — 3 classes jamais citées (135 l.)

Citées : `IDynamicHeuristicNavigator`, `IStuckHandlerEntity`.

| Classe | L. | Plus gros consommateur Java | Verdict |
|---|---|---|---|
| `IMinecoloniesNavigator` | 76 | `core/entity/pathfinding/navigation/PathingStuckHandler.java` (3 occ., 4 fichiers) | **bloqué** : `AbstractPathJob` (l.4, 0), `PathResult` (l.5, 0 type — mentions en commentaires seulement, ex. `src/ai_gather/facts.rs:219`), `Mob` (l.7, aucun type entité) |
| `IPathJob` | 34 | `core/entity/pathfinding/navigation/AbstractAdvancedPathNavigate.java` (8 occ., 3 fichiers) | **bloqué** : `PathingOptions` (l.3, 0 type Rust), `PathResult` (l.4, 0), `Mob`/`Level` (l.6-7) ; `Path` seul existe (`src/pathfinding/search.rs:193`) |
| `IStuckHandler` | 25 | `core/entity/pathfinding/navigation/MinecoloniesAdvancedPathNavigate.java` (4 occ., 4 fichiers) | **bloqué** : borne générique `PathNavigation & IMinecoloniesNavigator` (l.3, 0 type Rust) ; le port a le concret `StuckHandler` (`src/entity_pathfinding/stuck.rs:194`), pas le trait |

## 3. `api/colony/colonyEvents/descriptions` — 2 classes jamais citées (68 l.)

Citée : `IColonyEventDescription` (93 l., `src/job_views/buildings.rs:277`).

| Classe | L. | Plus gros consommateur Java | Verdict |
|---|---|---|---|
| `IBuildingEventDescription` | 41 | `core/client/gui/townhall/WindowInfoPage.java` (4 occ., 2 fichiers) | **bloqué par parent** : méthodes propres pures (`String`/`int`, `toDisplayString` par défaut), mais étend `IColonyEventDescription` dont `serialize`/`deserialize(FriendlyByteBuf)` et `INBTSerializable<CompoundTag>` n'ont pas de type Rust ; second consommateur `AbstractBuildingEvent.java` (2 occ.) |
| `ICitizenEventDescription` | 27 | `core/client/gui/townhall/WindowInfoPage.java` (3 occ., 2 fichiers) | **bloqué par parent** : même raison ; second consommateur `AbstractCitizenEvent.java` (2 occ.) |

## 4. JourneyMap — clos sans ticket

`core/compatibility/journeymap/package-info.java` (12 l., 0/1 citée) est une
note de package : intégration optionnelle à un mod client de minimap,
interdite d'appel hors du paquet. **Client seul — clos.** Les
implémentations `v5/`/`v6/` (~1200 l.) dépendent de l'API JourneyMap,
absente du port et du SDK visible ; aucun ticket de portage à ouvrir.

## Découpage proposé (chaque ticket < 3000 lignes Java)

- **T-A — portable maintenant (59 l. Java)** : `IReproductionManager` +
  `IEventStructureManager` en un seul ticket « managers interfaces
  portables ». Primitives déjà présentes (`Colony`, `Blueprint`, `Pos`,
  `mod_api::Compound`) ; aucun bloquant cité.
- **T-B — descriptions (161 l. Java), à ouvrir quand le parent est débloqué** :
  les 3 interfaces ensemble, condition = décider l'équivalent Rust de
  `INBTSerializable<CompoundTag>` et de `FriendlyByteBuf` pour
  `IColonyEventDescription.serialize/deserialize`. Ne pas ouvrir avant.
- **T-C — pathfinding (135 l. jamais citées), à ouvrir quand les primitives
  arrivent** : condition = types Rust `PathResult`, `PathingOptions`,
  `AbstractPathJob`/`PathJob`, `PathNavigation`. Le concret `StuckHandler`
  et `Path` existent déjà ; le trait générique attend les bornes.
- **T-D — managers bloqués par `ServerPlayer`/paquets (IColonyPackageManager
  98 l., IAnimalManager 105 l. en partie)** : condition = primitive joueur
  réseau dans le port ou le SDK. `IAnimalManager` reste en plus bloqué par
  `IAnimalData`/`Animal`.
- **T-E — managers bloqués par les types données (IEntityManager 116 l.,
  IVisitorManager 18 l. par parent, IGraveManager 94 l., ITravellingManager
  117 l.)** : condition = types Rust `ICivilianData`/`ICitizenData`/
  `ICitizenDataView` et un `Level` monde. Le comportement de
  `TravellingManager`/`VisitorManager`/`GraveManager` est déjà porté en
  modules (`src/manager_06/travelling.rs:3`, `src/manager_07/visitors.rs:4`) ;
  seul le trait Java manque.
- **Clos** : `IAnimalDataView` avec le paquet vues client (client seul) ;
  JourneyMap (client seul). Aucun ticket, reliquat soldé.

Total soldé par ce document : 15 classes jamais citées
(680 + 135 + 68 + 12 = 895 lignes) — 2 classes (59 l.) portables en un
ticket, 1 paquet clos côté client (52 l. avec `IAnimalDataView`),
12 classes bloquées par des primitives nommées ci-dessus, chacune avec sa
condition de réouverture.
