# Resolveurs de requêtes — état du port

Source Java : `core/colony/requestsystem/resolvers/factory/` (12 fichiers, 1 223
lignes) **et** les 12 classes qu'ils construisent
(`core/colony/requestsystem/resolvers/`). Les fichiers de la factory ne portent
aucune règle — ce sont 12 fois les mêmes `serialize` / `getFactoryInputType` —,
d'où les deux moitiés ci-dessous.

## Ce qui est porté

| Fichier | Contenu |
| --- | --- |
| `kinds.rs` | les 12 resolveurs : classe, factory, id de sérialisation (15–25 et 58), `getRequestType`, priorité (200/150/125/100/50/0), entrée (`ILocation` / `IRequestManager`), lieu, `JobEntry`, `isPublicCrafter`, paire warehouse `Loose`/`Concrete` |
| `attempt.rs` | `attemptResolveRequest` → `Step::{Satisfied, Needs, Refused}` ; la règle du reliquat (hut, station, warehouse), la règle du porteur (delivery/pickup), la porte du craft (niveau, ouvrier, recette, four, cycle) ; `batches()` (découpage en lots d'exécutions, 24 rangées utiles sur 27) et `materials()` (secondaire, outil à durabilité, contenant, ×exécutions) |
| `progress.rs` | `settle()` → `Effect::{Nothing, Enqueue, Hold, Park, Craft, HandToWorker}` ; `followup()` (une livraison par étagère, priorité 13) ; `RetryBook` (3 stationnements de 1 200 ticks, oubli sur succès / annulation / reset) |
| `mod.rs` | `Refusal` à 17 variantes nommées, chacune avec ses lignes Java |

Raccordé, pas dupliqué : `colony_requests::factories` (table des factories et
`INPUT`/`MANAGER_INPUT`), `bounds::Attempt` (horloge de réessai), `chain::{pick,
creates_cycle}`, `transition` (les changements d'état), `requests::Request`.

## Tests

**46 tests** dans le module : 21 dans `attempt.rs`, 13 dans `progress.rs`, 9 dans
`kinds.rs`, 3 dans `mod.rs`.

## Ce qui n'est **pas** vérifié

- **Aucune compilation lancée** par moi (la compilation est sérialisée et lancée
  par l'orchestrateur). Le module a été relu ligne à ligne contre le Java, mais
  rien n'est prouvé vert : à faire avec `port-check requests_factory`.
- Non porté, faute d'API (détail et repli dans `MANQUANT.md`) : le type de
  requestable sur une requête (M-1), le `leftOver` d'un `MinimumStack` (M-2), les
  livraisons groupées par `ItemStack` (M-3), l'export de
  `DEFAULT_DELIVERY_PRIORITY` (M-4), la table de taille de pile (M-5), la
  persistance d'un resolveur (M-6), les noms affichables (M-7), la réassignation
  sur événement de colonie (M-8), `creativeResolve` (M-9).

## Trois prémisses du Java corrigées, pas copiées

1. `StandardRetryingRequestResolver.tick:151-154` écrit dans une map en parcourant
   les clés de l'autre (NPE possible) → une entrée par requête.
2. `DeliverymenRequestResolver.resolveRequest:101-109` retourne en silence sans
   coffre ni porteur (requête assignée à personne, pour toujours) →
   `Cancelled { NoCourier }`.
3. `AbstractCraftingRequestResolver.createRequestsForRecipe:517-547` a deux boucles
   sans garde (inventaire < 1 rangée, lot réduit à zéro) → `NoRoom { needed, room }`.
