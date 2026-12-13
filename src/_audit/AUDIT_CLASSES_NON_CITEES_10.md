# Audit — les dix dernières classes Java jamais citées sans verdict (rangs 21-30)

**Verdict général : mesuré, pas opiné.** Suite de `CLASSES_JAMAIS_CITEES.md`
(rangs 1-20 des 30 sans verdict, base `a2d537c2`) et de la série
`AUDIT_CLASSES_NON_CITEES.md` … `AUDIT_CLASSES_NON_CITEES_9.md` (rangs 1-201) :
ce document tranche les **dix derniers** noms jamais cités sans verdict, sur la
même mesure. La série se ferme ici : 207 noms jamais cités, 207 verdicts.
Aucun code touché, aucune compilation : mesures et lectures seules.

## Mesure (reproductible)

- **Base mesurée** : `4571c080d178` (ticket T-0389). Java lu en lecture seule
  dans `/workspace/minecolonies-src/src/main/java`.
- **Extraction** (Python pur, depuis le worktree) : noms distincts des `*.java`
  de l'arbre Java ; « citée » si `\b<Classe>\.java\b` apparaît dans un `*.rs`
  de `src/` (définition héritée de `port-etat.py`, cf. `CLASSES_JAMAIS_CITEES.md`
  § Mesure) ; lignes = nombre de `\n` du fichier **+ 1**.
- **Résultat** : **2062 noms distincts (2105 fichiers), 1855 cités, 207 jamais
  citées** — identique au compte du ticket et à celui de `CLASSES_JAMAIS_CITEES.md`.
- **Déjà tranchées** : 201 noms extraits des neuf pages `AUDIT_CLASSES_NON_CITEES*.md`
  + 20 de `CLASSES_JAMAIS_CITEES.md` = 221 noms ; croisés avec les 207 : 197 déjà
  tranchés, **10 sans verdict**. Les dix ci-dessous sont les rangs 21-30 de ces
  10 (lignes décroissantes, nom ascendant) : 34, 34, 34, 34, 26, 20, 20, 19, 17, 13.

## Méthode

- Même méthode que `CLASSES_JAMAIS_CITEES.md` § Méthode : plus gros consommateur
  Java = autre fichier Java (implémentation comprise) avec le plus d'occurrences
  du mot entier du nom ; égalité par chemin ascendant, ex æquo signalés. Verdicts
  dans le même ordre : `portee ailleurs` (implémentation Rust existante, type ou
  fonction), `API manquante` (primitif absent nommé qui bloque),
  `client hors SPEC` (rendu/GUI/vue réseau cliente), `a porter` sinon.
- **Census cités, pas refaits** : `docs/manager_views.md` (interfaces de
  gestionnaires, membre par membre) et `docs/pathfinding_api.md` (contrats de
  pathfinding), aux lignes citées dans chaque détail.
- **Collisions** : 2105 fichiers pour 2062 noms ; aucune des dix n'est un nom en double.
- **Limites** : même limite que `CLASSES_JAMAIS_CITEES.md:65-69` — le SDK est hors
  de portée dans ce conteneur (lien `.horizon` présent, cible absente) et aucun
  `SPEC.md` n'existe dans l'arbre (vérifié : `SPEC.md` = 0 fichier dans le worktree).
  Les verdicts « client seul » reposent sur la preuve Java de chaque classe.

## Récapitulatif

| # | Classe | Lig. | Plus gros consommateur Java | Verdict |
|---|---|---|---|---|
| 21 | AbstractRendererEgyptian | 34 | `RendererArcherMummy.java` (1, ex æquo ×3) | client hors SPEC |
| 22 | AbstractRendererPirate | 34 | `RendererArcherPirate.java` (1, ex æquo ×3) | client hors SPEC |
| 23 | IEventDescriptionManager | 34 | `Colony.java` (2, ex æquo) | API manquante |
| 24 | IWorkOrderView | 34 | `WorkOrderModuleWindow.java` (11) | API manquante |
| 25 | IStuckHandler | 26 | `MinecoloniesAdvancedPathNavigate.java` (4) | portee ailleurs |
| 26 | BuildingAddedModEvent | 20 | `RegisteredStructureManager.java` (2) | portee ailleurs |
| 27 | BuildingRemovedModEvent | 20 | `RegisteredStructureManager.java` (2) | portee ailleurs |
| 28 | IVisitorManager | 19 | `Colony.java` (2, ex æquo) | portee ailleurs |
| 29 | IReproductionManager | 17 | `Colony.java` (2, ex æquo) | portee ailleurs |
| 30 | IDynamicHeuristicNavigator | 13 | `AbstractPathJob.java` (5) | portee ailleurs (éclatée) |

## Détail

### 21. `AbstractRendererEgyptian` (34 lig.) — `client hors SPEC`

`core/client/render/mobs/egyptians/AbstractRendererEgyptian.java` :
`extends HumanoidMobRenderer` (`:18`), couches `ItemInHandLayer`/`HumanoidArmorLayer`
(`:23-24`), override `render` (`:28`). Paquet `core/client/render/…`, nom nu =
0 occurrence dans les `*.rs` (seule trace : `CLASSES_JAMAIS_CITEES.md:60`) : un
renderer client, sans objet serveur à porter. Consommateur : ex æquo à 1 occ.,
`RendererArcherMummy.java` retenu par chemin ascendant (avec `RendererMummy.java`
et `RendererPharao.java`).

### 22. `AbstractRendererPirate` (34 lig.) — `client hors SPEC`

`core/client/render/mobs/pirates/AbstractRendererPirate.java` :
`extends HumanoidMobRenderer` (`:18`), couches (`:23-24`), override `render` (`:28`).
Paquet `core/client/render/…`, nom nu = 0 occurrence dans les `*.rs` (seule trace :
`CLASSES_JAMAIS_CITEES.md:61`). Consommateur : ex æquo à 1 occ.,
`RendererArcherPirate.java` retenu par chemin ascendant (avec
`RendererChiefPirate.java` et `RendererPirate.java`).

### 23. `IEventDescriptionManager` (34 lig.) — `API manquante` (bloque sur `serialize` seul)

`api/colony/managers/interfaces/IEventDescriptionManager.java` : 3 membres
(`addEventDescription:21`, `computeNews:26`, `serialize:32`). Census : état `fil`,
`docs/manager_views.md:112`, liste `:142` ; `serialize:32` refusé `WIRE` (`:168`,
définition `:89`). Rust : `manager_04::events::Events` (`src/manager_04/events.rs:401`)
— `push:452` (= `addEventDescription`), `summary:469`, `news:499` (= `computeNews`) ;
seul `serialize(FriendlyByteBuf)` manque, le paquet n'a pas de destination.
Consommateur : `core/colony/Colony.java` (2 occ., ex æquo l'implémentation
`EventDescriptionManager.java`, 2).

### 24. `IWorkOrderView` (34 lig.) — `API manquante` (bloque sur `deserialize` seul)

`api/colony/workorders/IWorkOrderView.java` : `extends IWorkOrder` (`:8`),
`shouldShowIn:16`, `deserialize:23`, `canBuildIgnoringDistance:32`. Rust :
`workorders_view::View` (`src/workorders_view/view.rs:133`) —
`can_build_ignoring_distance:239`, `shows_in:252` (= `shouldShowIn`). Le codec est
le primitif nommé absent : « Je n'ai **pas** écrit de codec : `FriendlyByteBuf`
n'est pas dans l'arbre » (`src/workorders_view/MANQUANT.md:54-60`).
Consommateur : `core/client/gui/modules/building/WorkOrderModuleWindow.java` (11 occ.).

### 25. `IStuckHandler` (26 lig.) — `portee ailleurs`

`api/entity/pathfinding/IStuckHandler.java` : `checkStuck:15`,
`resetGlobalStuckTimers:17`, `getStuckLevel:24`. Census :
`docs/pathfinding_api.md:51` (table §1) et `:153-155` (§4). Rust :
`entity_pathfinding::StuckHandler` (`src/entity_pathfinding/stuck.rs:194`) —
`tick:334` (= `checkStuck`, qui atteint le reset privé `reset_global:539`),
`level:316` (= `getStuckLevel`). Limite : le reset n'est pas une méthode publique,
il passe par `tick`. Consommateur :
`core/entity/pathfinding/navigation/MinecoloniesAdvancedPathNavigate.java` (4 occ.).

### 26. `BuildingAddedModEvent` (20 lig.) — `portee ailleurs`

`api/eventbus/events/colony/buildings/BuildingAddedModEvent.java` :
`extends AbstractBuildingModEvent` (`:8`), constructeur sur `IBuilding` (`:15`).
Rust : la variante `ColonieEvent::BuildingAdded` (`src/events/payload.rs:234`,
doc `:231-233` citant `RegisteredStructureManager.java:615`) et son topic
(`src/events/topic.rs:173-174`), construite en production par
`manager_05::registry` (`src/manager_05/registry.rs:405`, `add_posted`). Le nom
Java n'est cité qu'en chaîne de topic, pas en `\b…\.java\b` — d'où le non-cité.
Consommateur : `core/colony/managers/RegisteredStructureManager.java` (2 occ.).

### 27. `BuildingRemovedModEvent` (20 lig.) — `portee ailleurs`

`api/eventbus/events/colony/buildings/BuildingRemovedModEvent.java` :
`extends AbstractBuildingModEvent` (`:8`), constructeur sur `IBuilding` (`:15`).
Rust : la variante `ColonieEvent::BuildingRemoved` (`src/events/payload.rs:251`,
doc `:249-250` citant `RegisteredStructureManager.java:680`) et son topic
(`src/events/topic.rs:177-178`), construite en production par
`manager_05::registry` (`src/manager_05/registry.rs:460`, `remove_posted`).
Consommateur : `core/colony/managers/RegisteredStructureManager.java` (2 occ.).

### 28. `IVisitorManager` (19 lig.) — `portee ailleurs`

`api/colony/managers/interfaces/IVisitorManager.java` : `extends IEntityManager`
(`:8`), seul membre propre `getVisitor:17`. Census : `couvert`,
`docs/manager_views.md:122`, liste `:152`. Rust : `manager_07::visitors::Visitors`
(`src/manager_07/visitors.rs:279`) — `get:310` (= `getVisitor`), plus `create:358`,
`register:380`, `read:423`, `write:454`, `send_plan:478`, `spawn:547`. Limite :
les membres hérités d'`IEntityManager` restent sous le verdict n°2 de
`CLASSES_JAMAIS_CITEES.md` (`a porter` reste), non rouvert ici.
Consommateur : `core/colony/Colony.java` (2 occ., ex æquo `VisitorManager.java`, 2).

### 29. `IReproductionManager` (17 lig.) — `portee ailleurs`

`api/colony/managers/interfaces/IReproductionManager.java` : seul membre
`onColonyTick:15`. Census : `couvert`, `docs/manager_views.md:119`, liste `:149`.
Rust : `manager_06::reproduction::decide` (`src/manager_06/reproduction.rs:604`),
`Gate::admit:180`, `Clock::on_tick:233`. Limite : aucun appelant de production —
« Situation jamais assemblée en jeu » (`src/wire_tick/mod.rs:166-167`).
Consommateur : `core/colony/Colony.java` (2 occ., ex æquo `ReproductionManager.java`, 2).

### 30. `IDynamicHeuristicNavigator` (13 lig.) — `portee ailleurs` (éclatée)

`api/entity/pathfinding/IDynamicHeuristicNavigator.java` : seul membre
`getAvgHeuristicModifier:11`. Census : `docs/pathfinding_api.md:53` (§1) et `:101`
(le trait porteur a été retiré en T-0370, la règle vit chez `Admission`). Rust :
`navigation::Admission::heuristic` (`src/navigation/admit.rs:299`, doc `:297-298`),
mise à jour `src/navigation/admit.rs:427-428`. Consommateur :
`core/entity/pathfinding/pathjobs/AbstractPathJob.java` (5 occ.).

**Clôture** : 6 `portee ailleurs` (dont 1 éclatée), 2 `API manquante`,
2 `client hors SPEC`, 0 `a porter` — donc aucun module Rust receveur à nommer.
Les 207 jamais citées ont leur verdict ; la série est fermée.
