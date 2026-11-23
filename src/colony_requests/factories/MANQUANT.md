# Ce qui manque pour finir `src/colony_requests/factories`

Aucune API Horizon ne manque : ce module n'importe que `crate::requests`,
`crate::inventory` et ses voisins de `colony_requests`. Ce qui manque est dans le
modèle du port et dans les fabriques Java non encore portées. Chaque manque est
refusé par un nom (`FactoryRefusal::NotPorted`, `::ColonyWide`, `::NoBuilding`),
jamais contourné par du code qui ferait semblant.

## 1. Une demande ne dit pas ce qu'elle est

**Ce que je voulais faire.** `construct` devrait prendre une demande **sortie de
la file** et rien d'autre : la file est ce qui reste quand une demande n'a pas de
résolveur, donc c'est exactement elle qu'il faut interroger. Java le peut :
`IRequest.getRequest()` rend l'`IRequestable` concret (`Stack`, `Delivery`,
`Pickup`…), donc sa classe, donc le type que `IRequestResolver.getRequestType()`
déclare.

**Ce qui bloque.** `requests::Request` ne porte pas de type
(`requests/request.rs:130-140` : id, item, deux comptes, requérant, priorité,
état, livré, assigné). `requests::Queue` ne peut donc pas répondre « c'est une
`Delivery` ». `Demand::from_queue(queue, id, kind)` prend le type **à côté** de la
demande au lieu de le deviner — un test le fait et le dit.

**Ce qu'il faudrait.** Un champ `kind: chain::Type` sur `Request`, écrit par
`to_compound`/`from_compound` (`requests/request.rs:302-367`) sous une clé
`requestable`, avec un refus nommé à la lecture si le nom est inconnu — exactement
ce que fait déjà `State::parse` (`:103-105`). Alors `Demand::from_queue(queue, id)`
suffirait, et une demande dont le type n'a pas de fabrique serait refusée **depuis
la file**, sans qu'un appelant ait à se souvenir du type.

**Ce qui est en place.** `Demand::new(&Request, Type)`, `Demand::from_queue` qui
vérifie l'existence de l'id (`UnknownDemand`) et laisse le type à l'appelant.
Aucune demande n'est perdue : le type est une donnée de l'appel, pas une
supposition.

## 2. Les six fabriques de résolveurs à `ILocation` non portées

Elles prennent la même entrée que les trois d'ici (`getFactoryInputType` =
`ILOCATION`) et manquent pour des raisons différentes :

| Fabrique | id | prio | Ce qu'il faudrait |
| --- | --- | --- | --- |
| `StationRequestResolverFactory` | 58 | 200 | les modules du bâtiment (`AbstractAssignedCitizenModule`, `WorkerBuildingModule`) et la liste des citoyens assignés (`StationRequestResolver.java:69-79`) |
| `WarehouseRequestResolverFactory` | 17 | 150 | la somme du stock de **tous** les entrepôts plus la validité de la chaîne de demande (`AbstractWarehouseRequestResolver.java:72-127`) |
| `WarehouseConcreteRequestResolverFactory` | 18 | 150 | idem, avec la variante « entrepôt concret » |
| `PrivateWorkerCraftingRequestResolverFactory` | 19 | 125 | un `JobEntry` dans le contexte (`:44-49`) et un `IRecipeStorage` |
| `PublicWorkerCraftingRequestResolverFactory` | 20 | 125 | idem |
| `PrivateWorkerCraftingProductionResolverFactory` | 21 | 100 | idem, pour une demande de production |
| `PublicWorkerCraftingProductionResolverFactory` | 22 | 100 | idem |

`dispatch` les nomme toutes avec leur id et leur priorité, dans l'ordre où Java
les demanderait : c'est `NotPorted`, avec le nom exact de la classe à porter.
Rien n'est silencieux.

## 3. Les deux fabriques qui ne prennent pas de bâtiment

`StandardPlayerRequestResolverFactory` (id 24, prio 0) et
`StandardRetryingRequestResolverFactory` (id 25, prio 50) ont pour entrée
`IRequestManager` (`:44-48`, `:40-44`), pas un `ILocation` : aucune `Site` ne peut
les demander, et `construct` rend `ColonyWide` en le disant. Les créer demande le
gestionnaire complet — magasin d'identités, carte des assignations, minuterie de
réessai, et pour le joueur un paquet réseau (`StandardPlayerRequestResolver:151-154`).
C'est le même manque que `MANQUANT.md` §1 du module : le port ne sait pas encore
poser un détenteur **sans position**.

## 4. Un plafond par résolveur que Java n'a pas

`ResolverFull` est le refus du port, pas de Java : `WarehouseRequestQueueModule.addRequest`
empile sans regarder (`:68-72`), `ServerConfiguration` n'a aucune clé de limite, et
aucun `canResolveRequest` ne compte. Il existe parce qu'un invité wasm doit borner
sa mémoire ; le plafond vit dans `bounds::Capacity` et son défaut
(`Capacity::unbounded`) est exactement Java. Un test vérifie qu'un site tenant un
million de demandes passe encore.

## 5. Ce que le module ne fait pas, volontairement

- **Aucune sérialisation.** Les fabriques Java savent écrire un `CompoundTag` et
  un `FriendlyByteBuf` (`BuildingRequestResolverFactory.java:47-82`) ; ici un
  résolveur est `chain::Resolver` — jeton, genre, type, position — et la
  sauvegarde des jetons est déjà `token::Token` (`Id_MSB`/`Id_LSB`). Écrire un
  second format pour la même identité créerait deux sources de vérité.
- **Aucun appel de jeu.** Le bâtiment, son rôle et son nombre de livreurs sont
  lus par l'appelant et passés dans `Site` : Java les cherche par le gestionnaire
  (`BuildingRequestResolver.java:186`), ce que ce module ne peut pas faire.
- **Aucune décision de métrique.** La métrique de convenance des résolveurs de
  livraison (`DeliverymenRequestResolver.java:68-76`) est déjà portée
  (`src/requests/resolver.rs:128-145`), y compris la division entière et la file
  d'attente ; elle n'est pas répétée ici.
