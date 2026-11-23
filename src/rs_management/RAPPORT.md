# La gestion du système de requêtes — état du port

Source Java mesurée le 23/11/2026 (`wc -l`), pas estimée :

| Dossier | Fichiers | Lignes | Ce que c'est |
| --- | --- | --- | --- |
| `api/.../requestsystem/management/` | 5 | 405 | `IRequestHandler` 151, `IResolverHandler` 182, `IProviderHandler` 43, `ITokenHandler` 16, `IUpdateHandler` 13 |
| `api/.../requestsystem/management/update/` | 1 | 10 | `UpdateType` |
| `api/.../requestsystem/data/` | 13 | 224 | 8 magasins + 5 interfaces de base |
| `api/.../requestsystem/resolver/` | 4 | 202 | `IRequestResolver` 142, `IRequestResolverProvider` 27, `IQueuedRequestResolver` 20, `IRequestResolverFactory` 13 |
| `api/.../resolver/retrying/` + `player/` | 2 | 66 | `IRetryingRequestResolver` 57, `IPlayerRequestResolver` 9 |
| `core/.../requesters/` | 2 | 145 | `BuildingBasedRequester` 125, `IBuildingBasedRequester` 20 |
| `core/.../requesters/factories/` | 1 | 79 | `BuildingBasedRequesterFactory` |
| `core/.../management/IStandardRequestManager.java` | 1 | 43 | le contrat du gestionnaire |
| `core/.../management/handlers/UpdateHandler.java` | 1 | 58 | l'échelle de versions |
| `core/.../handlers/update/` | 5 | 109 | `IUpdateStep` 20 + `InitialUpdate` 28 + 3 × 27 |
| **Total entrant dans le périmètre** | **35** | **1 341** | |

Contexte lu sans être porté (il donne les règles, pas les contrats) :
`data/StandardDataStoreManager.java` 152, `management/handlers/{ProviderHandler,TokenHandler}.java`,
`resolvers/StandardRetryingRequestResolver.java` 316 (les constantes et la règle de réessai),
`locations/StaticLocation.java`, `requester/IRequester.java`, `location/ILocation.java`,
`requestable/IRetryable.java`.

## 1. Ce qui est porté

| Fichier | Contenu | Java |
| --- | --- | --- |
| `store.rs` | `Kind` (les 8 magasins + `carrier()` qui dit qui les porte), `Shape` (3 formes de base), `Assignments<K, V>` (multi-map avec la règle « une valeur, une clé »), `Store` (`getId`/`setId`), `Registry` (`IDataStoreManager`, dont le `get` qui crée) | `data/*.java`, `StandardDataStoreManager.java:27-69` |
| `resolver.rs` | `Resolver` (13 méthodes, dont les 4 corps par défaut de Java), `Queued`, `RetryingResolver` (le budget, le délai, la réattribution), `PlayerResolver` (marqueur), `Provider` | `resolver/*.java`, `retrying/`, `player/` |
| `requester.rs` | `Location` (`ILocation`, `isReachableFromLocation`), `BuildingRequester` (le stub : id, lieu, bâtiment mis en cache), `Reach` (joindre ou personne), la fabrique, le NBT | `BuildingBasedRequester.java`, `IBuildingBasedRequester.java`, `factories/`, `locations/StaticLocation.java` |
| `manager.rs` | `Handler` (5 accès + table « où le port répond »), `MANAGER_STORES` (les 5 magasins de `setup`), `Providers` (`IProviderHandler`), `Update`/`Step`/`STEPS`/`UpdateType`/`Action` (l'échelle 0-13-14-15), `Manager` (version, `updateIfRequired`) | `IStandardRequestManager.java`, `IUpdateHandler.java`, `UpdateHandler.java`, `update/` |
| `mod.rs` | `Refusal` à 11 variantes nommées, chacune avec ses lignes Java | — |

**Raccordé, pas dupliqué** — le contraire aurait été une deuxième réponse à une question déjà tranchée :

- `IAssignmentDataStore` en token→token = `colony_requests::Assignment` (`assignment.rs:44-330`),
  déjà écrit avec la même règle (un seul détenteur) ; `Kind::carrier()` le nomme.
- `IIdentitiesDataStore` : les deux instances sont `requests::Queue` (token→requête,
  `Queue::push` refuse un id répété, `queue.rs:88-94`) et `colony_requests::Chain`
  (les résolveurs enregistrés). Aucun nouveau type.
- `IRequestSystemBuildingDataStore` = `colony_requests::assignment::Book`
  (citoyen→requêtes, le sentinelle `-1`), déjà porté.
- `IRequestResolverFactory` = `colony_requests::factories::Factory` ; seule la fabrique
  **non-lieu** de ce module est ici (`requester::SERIAL = 14`).
- La règle de réessai : `colony_requests::bounds::{Attempt, Retries, MAX_TRIES,
  RETRY_DELAY_TICKS}`. `RetryingResolver` ne réénonce aucun nombre.

## 2. Chaque classe du Java a son entrée

Les 35 fichiers du périmètre, un par ligne. « Porté » renvoie à un type d'ici ; « porté
ailleurs » renvoie au module qui le tenait déjà ; « rien » renvoie à `MANQUANT.md`.

| Classe Java | Où |
| --- | --- |
| `management/IRequestHandler` | porté ailleurs : `colony_requests::transition` (la table des mouvements) + `requests::Queue` ; les callbacks d'enfants → M-5 |
| `management/IResolverHandler` | porté ailleurs : `colony_requests::Assignment` (le livre) + `Chain` (l'enregistrement) ; `onColonyUpdate` = `Resolver::on_colony_update` ; `isBeingRemoved`/`processResolverForRemoval` → M-6 |
| `management/IProviderHandler` | `manager::Providers` |
| `management/ITokenHandler` | porté ailleurs : `colony_requests::token::Tokens::take` |
| `management/IUpdateHandler` | `manager::Update` |
| `management/update/UpdateType` | `manager::UpdateType` |
| `data/IDataStore` | `store::Store` (`id`, `stamp`) |
| `data/IDataStoreManager` | `store::Registry` |
| `data/IAssignmentDataStore` | `store::Assignments` (les 2 formes non token-token) + `colony_requests::Assignment` (token-token) |
| `data/IIdentitiesDataStore` | porté ailleurs : `requests::Queue`, `colony_requests::Chain` |
| `data/ITokenTokenAssignmentDataStore` | porté ailleurs : `colony_requests::Assignment` |
| `data/IProviderResolverAssignmentDataStore` | `store::Body::Providers` |
| `data/IRequestResolverRequestAssignmentDataStore` | porté ailleurs : `colony_requests::Assignment` |
| `data/IRequestableTypeRequestResolverAssignmentDataStore` | `store::Body::Types` |
| `data/IRequestIdentitiesDataStore` | porté ailleurs : `requests::Queue` |
| `data/IRequestResolverIdentitiesDataStore` | porté ailleurs : `colony_requests::Chain` |
| `data/IRequestSystemBuildingDataStore` | porté ailleurs : `colony_requests::assignment::Book` ; la clé « par type de requestable » → M-7 |
| `data/IRequestSystemCrafterJobDataStore` | rien — M-1 |
| `data/IRequestSystemDeliveryManJobDataStore` | rien — M-1 |
| `resolver/IRequestResolver` | `resolver::Resolver` |
| `resolver/IQueuedRequestResolver` | `resolver::Queued` |
| `resolver/IRequestResolverProvider` | `resolver::Provider` |
| `resolver/IRequestResolverFactory` | porté ailleurs : `colony_requests::factories::Factory` |
| `resolver/retrying/IRetryingRequestResolver` | `resolver::RetryingResolver` |
| `resolver/player/IPlayerRequestResolver` | `resolver::PlayerResolver` |
| `requesters/BuildingBasedRequester` | `requester::BuildingRequester` |
| `requesters/IBuildingBasedRequester` | `requester::BuildingRequester::resolve` (sa seule méthode) |
| `requesters/factories/BuildingBasedRequesterFactory` | `requester::BuildingRequester::for_building` + `SERIAL` (`= 14`) |
| `management/IStandardRequestManager` | `manager::Manager` + `manager::Handler` (table des 5 accès) |
| `management/handlers/UpdateHandler` | `manager::{STEPS, Update::top, Update::due, Update::handle}` |
| `management/handlers/update/IUpdateStep` | `manager::Step` (`to`, `resets`, `readds_providers`) |
| `update/implementation/InitialUpdate` | `manager::STEPS[0]` + `Action::ResetThenReaddProviders` |
| `update/implementation/ResetRSToStoreJobInResolvers` | `manager::STEPS[1]` + `Action::ResetOnLoad` |
| `update/implementation/ResetRSToUpdateRestaurantResolver` | `manager::STEPS[2]` |
| `update/implementation/ResetRSToRemoveAssistantCookResolver` | `manager::STEPS[3]` |

## 3. Tests

**51 tests** dans le module, tous verts : 13 dans `store.rs`, 12 dans `resolver.rs`, 11
dans `requester.rs`, 12 dans `manager.rs`, 3 dans `mod.rs`.

Mesure des fichiers (`wc -l`) : 2 809 lignes au total, dont **758 lignes de code** (hors
commentaires et hors blancs), **855 lignes de documentation** et **1 046 lignes de
tests**. Le budget demandé (900–1 300) se lit sur le code porté : 758 lignes de
déclarations et de corps, et la documentation est ce qui fait grossir le fichier parce
que chaque règle porte sa ligne Java — c'est la règle du dépôt, pas un remplissage.
Deux tests ont d'abord échoué et ont été tranchés contre le Java : `IProviderResolver…`
ne commence pas par `IRequest` (mon attente était fausse, pas le code), et un stub du
Nether n'a pas de hutte dans une colonie de l'Overworld (le test demandait au cache de
répondre sans avoir jamais résolu).

Ce qu'ils tranchent, et qui n'est pas décoratif :

- l'ordre de `Assignments` est l'ordre d'insertion (Java : `HashMap`) ;
- une valeur sous deux clés est refusée avec les deux bouts nommés ;
- `Registry::get_or_create` construit à la demande, garde le contenu, et refuse l'autre
  livre sous le même id ;
- `Registry::providers` sur le token du livre des types rend `WrongStore{id, wanted, found}` ;
- un magasin re-stampé sous un autre id est refusé ;
- `can_resolve_retryable` ne peut que dire oui, et c'est `Attempt::accepts_more` qui bloque ;
  `reassignment_attempt()` rend `Some(-1)` pendant une réattribution ;
- le cache de `BuildingRequester` ne s'invalide **pas** (règle Java) ;
- un lieu sans dimension est refusé ; la joignabilité ne compare que la dimension ;
- `STEPS` vaut `[0, 13, 14, 15]`, `LOAD` depuis -1 rend `[0,13,14,15]`, depuis 14 rend `[15]`,
  et aucun pas ne « reset » sur un passage `RESET` ;
- un client est refusé même en retard ; une sauvegarde v16 est nommée `FromTheFuture` ;
- un fournisseur enregistré deux fois est refusé (Java : `put` silencieux).

## 4. Trois écarts assumés, dits au lieu d'être contournés

1. **`Pos` n'est pas un `long` compacté.** Java écrit `BlockPos.asLong()` sous `Pos`
   (`StaticLocation.java:118`, `:156-157`) ; le port écrit `{x, y, z}` en trois ints,
   comme tout le reste du crate (`requests/nbt.rs:22-25`). La règle de compactage est
   dans le `BlockPos` vanilla, absent de l'arbre de référence. Conséquence : un `Pos`
   écrit ici n'est pas lisible par Java, et réciproquement. Aucune règle ne dépend de
   l'encodage.
2. **Les identifiants de requête sont des `i32`, pas des `Token`.** Java rend des
   `IToken` (`IRequestResolver.attemptResolveRequest`) ; le port rend des ids, la clé
   que `requests::Queue` et `Request` utilisent déjà (`request.rs:130-146`).
3. **Aucune méthode ne prend de gestionnaire.** Java passe un `IRequestManager` à
   presque tout ; le port n'a pas d'objet gestionnaire à tendre (même raison que
   `requests::resolver`, qui reçoit ses candidats). Un résolveur qui a besoin de la
   colonie en cours d'appel est exactement celui que ce port ne sait pas faire.

## 5. Cinq prémisses du Java qui sont fausses, corrigées ou nommées

1. **`canResolveRequest` du résolveur de réessai ne peut jamais refuser.**
   `getCurrentReassignmentAttempt()` rend **-1** pendant une réattribution
   (`StandardRetryingRequestResolver.java:74-77`), donc le troisième terme de `:93-96`
   est `-1 < 3` : toujours vrai. Ce qui arrête le quatrième essai est l'auto-blacklist
   de `:159`. Le port le dit dans le contrat et renvoie la décision à `Attempt`.
2. **`getCurrentReassignmentAttempt()` lève une NPE hors réattribution.**
   `assignedRequests.get(null) + 1` déboîte un `null`. `RetryingResolver::reassignment_attempt`
   rend `Option<i32>`, donc l'appelant ne peut pas tomber dedans.
3. **`ProviderHandler.registerProvider` écrase avec `put`** (`:58`) : les résolveurs de
   la première liste restent enregistrés et plus rien ne les retire.
   `Refusal::DuplicateProvider` / `AlreadyProvided` à la place.
4. **`StandardDataStoreManager.get` caste sans vérifier** (`:56`) et **jette le
   deuxième magasin** d'un id déjà pris (`:48-54`). `Refusal::WrongStore` (les deux
   kinds) et `Refusal::DuplicateStore`.
5. **`getRegisteredResolvers` documente une exception qu'il ne lève pas.**
   `IProviderHandler.java:18-19` annonce `IllegalArgumentException` ; `:120-130` rend
   une liste vide. La lecture garde le comportement du code, l'écriture
   (`Providers::remove`) garde la promesse du javadoc — et c'est écrit là.

Deux trouvailles de plus, plus discrètes : `deserialize` du gestionnaire de magasins
avale l'exception par magasin et abandonne le magasin (`:128-131`), qui sera ensuite
recréé **vide** au prochain `get` — une perte de données silencieuse, impossible ici
puisqu'il n'y a pas de lecture de sauvegarde dans ce module ; et
`UpdateHandler.getCurrentVersion` fait `.get()` sur un `max` (`:56`), donc une échelle
vide lève : `Update::top()` rend `VERSION_NONE` à la place.

## 6. Ce qui est vérifié, et comment

Les 51 tests tournent et passent : `51 passed; 0 failed`. Mesure faite de deux façons.

1. **Dans une copie isolée du crate** (`/tmp/rs_scratch` sur la Debian : `requests`,
   `colony_requests`, `colony`, `inventory` et `rs_management`, même dépendance
   `horizon-mod-api` par chemin), sous le **même verrou** que `port-check`
   (`flock /home/zaccou/.port-build.lock`) : c'est ce qui a permis de faire tourner les
   tests pendant que le crate entier ne compilait pas, plusieurs agents écrivant en même
   temps dans d'autres dossiers. Aucun warning ne vient de `rs_management`.
2. **`port-check rs_management` sur le vrai dépôt** : la compilation du module passe
   (aucune erreur ne le cite) ; le résultat global dépend des autres dossiers, en cours
   d'écriture, et c'est normal tant que les cinq agents travaillent. Le détail de l'état
   est dans le rapport de session.

Le module ne lit aucun fichier de sauvegarde : la seule entrée non fiable est un
`CompoundTag`, et les lectures y répondent `None` ou un `Refusal` nommé, jamais un
`unwrap`.
