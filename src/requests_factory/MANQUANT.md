# Ce qui manque pour finir les resolveurs

Chaque entrée : ce que je voulais faire, l'API qui n'existe pas, et le repli tenu
dans le code. Rien de fictif n'a été écrit à la place.

## M-1 — Une requête ne dit pas de quel *type de requestable* elle est

`requests::Request` porte un `ItemName`, deux comptes, un demandeur, une priorité
et un état (`src/requests/request.rs:130-140`). En Java, `IRequest` connaît son
`IRequestable`, donc `request.getRequest() instanceof IConcreteDeliverable`
(`WarehouseConcreteRequestResolver.java:31`) et `instanceof Food`
(`AbstractCraftingRequestResolver.java:330`) sont des tests directs.

Repli : `attempt::Site::concrete()` et `attempt::Site::is_food()` — le demandeur
répond à la place de la requête, exactement comme `colony_requests::factories::Demand`
reçoit déjà son `Type` de l'extérieur (`factories/mod.rs:80-95`).

Ce qu'il faudrait : un champ `kind: Type` (ou un enum `Requestable`) sur `Request`,
sérialisé avec elle.

## M-2 — Pas de `INonExhaustiveDeliverable.getLeftOver()`

Un `MinimumStack` demande « au moins N », et le warehouse doit **en garder** un
certain nombre sur l'étagère (`AbstractWarehouseRequestResolver.java:180-214` pour
la somme, `:256-283` pour la livraison). Le port n'a pas ce requestable, donc
`from_the_shelves` sert le compte demandé sans réserve.

Ce qu'il faudrait : un `left_over: u32` sur la requête (0 par défaut), lu aux deux
endroits cités. Le calcul est déjà écrit ligne par ligne dans le Java
(`toKeep`/`keep`), c'est une projection directe une fois le champ là.

## M-3 — Les livraisons sont groupées par compte, pas par `ItemStack`

`AbstractWarehouseRequestResolver.getFollowupRequestForCompletion` crée un
`Delivery` **par ItemStack livré** (`:289-297`), avec la position de l'étagère.
`requests::Request` ne garde que `delivered: u32`
(`src/requests/request.rs:196-198`), donc la taille de bloc du côté crafter est
celle de la pile de sortie de la recette, et le compte entier quand rien ne la
donne. Le nombre d'objets livrés est identique ; seul le regroupement l'est moins.

Ce qu'il faudrait : `delivered_stacks: Vec<(ItemName, u32, [i32; 3])>` sur la
requête, ou un `Delivery` construit au moment du `resolve` et gardé par l'appelant.

## M-4 — `bounds::DEFAULT_DELIVERY_PRIORITY` n'est pas exporté

`colony_requests::bounds` est un module privé, et son `pub use`
(`colony_requests/mod.rs:65-68`) ne reprend pas la constante alors qu'elle est
`pub` dans `bounds.rs:52`. D'où `progress::DELIVERY_PRIORITY = 13`, avec sa source
(`AbstractDeliverymanRequestable.java:16`).

Ce qu'il faudrait : une ligne de plus dans le `pub use` de `colony_requests` —
c'est un changement d'une ligne dans un fichier qui n'est pas à moi.

## M-5 — Aucune table de taille de pile d'objet

`inventory::ItemLimits` est une table **par inventaire** (fournie par l'appelant
pour ce conteneur précis), il n'y a pas de registre global
`getMaxStackSize(item)`. Or la somme de lots en a besoin
(`AbstractCraftingRequestResolver.java:518-531`).

Repli : `Formula::output_stack` et `Part::stack`, remplis par l'appelant.

Ce qu'il faudrait : un accès au registre d'objets de l'hôte (`items.rs` de
`horizon-mod-vocab` expose déjà des noms et des propriétés — vérifier s'il y a une
taille de pile avant de l'ajouter).

## M-6 — Aucune persistance de resolveur

Les douze factories Java existent pour une raison : écrire un resolveur dans le
`CompoundTag` du système de requêtes (`Token`, `Location`, `Job`), et le relire au
chargement (les douze `serialize`/`deserialize`). Le port n'a pas encore de
resolveur persistant — `colony_requests::token::Token` sait déjà écrire
`Id_MSB`/`Id_LSB` (`token.rs:44-46`) mais rien n'écrit la carte
`assignedRequests`/`delays` du resolveur qui réessaie
(`StandardRetryingRequestResolverFactory.java:69-88`).

Ce qu'il faudrait : un emplacement de sauvegarde par colonie (le pendant de
`StandardRequestIdentitiesDataStore`) ; alors `RetryBook` s'écrit en deux listes de
`{Token, Value}` comme le Java.

## M-7 — `getRequesterDisplayName` n'est pas porté

Les douze resolveurs rendent un composant traduisible (`Component.translatable(
TranslationConstants.COM_MINECOLONIES_COREMOD_JOB_DELIVERYMAN)`,
`DeliverymenRequestResolver.java:170-176`). Les clés vivent dans
`assets/minecolonies/lang/`, que ce module ne possède pas.

Repli : rien n'est rendu. `Refusal::name()` donne un nom de journal, pas une phrase.

## M-8 — Pas de réassignation sur événement de colonie

`onColonyUpdate(manager, shouldTriggerReassign)` (`StandardPlayerRequestResolver.java:181-223`,
`StandardRetryingRequestResolver.java:266-308`) réassigne une requête quand un
bâtiment change. Le port n'a pas ce déclencheur : il n'y a pas de bus d'événement
de colonie dans `RequestsFactory`.

Repli : l'appelant peut toujours vider le `RetryBook` (`reset`) et rappeler le
`Chain::pick`, mais il le fait à la main.

## M-9 — `creativeResolve` n'est pas porté

`StandardPlayerRequestResolver.resolveRequest:107-134` remplit directement
l'inventaire d'un citoyen quand la configuration serveur `creativeResolve` est
active. C'est une option de serveur et une écriture d'inventaire : hors du module.

Repli : le resolveur joueur répond toujours `Effect::Hold`.
