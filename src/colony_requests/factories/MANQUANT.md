# Ce qui manque pour finir `src/colony_requests/factories`

Aucune API Horizon ne manque : ce module n'importe que `crate::requests`,
`crate::inventory`, ses voisins de `colony_requests` et `mod_api::{Compound, Tag}`
(les types NBT que `requests/request.rs` utilise déjà). Ce qui manque est dans le
modèle du port et dans les fabriques Java non encore portées — du travail qui
n'est pas fait, pas une API manquante. Chaque manque est refusé par un nom
(`FactoryRefusal::NotPorted`, `::ColonyWide`, `::NoBuilding`), jamais contourné
par du code qui ferait semblant.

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

## 2. Les quatre fabriques de résolveurs à `ILocation` non portées

`StationRequestResolverFactory` (58), `WarehouseRequestResolverFactory` (17) et
`WarehouseConcreteRequestResolverFactory` (18) sont portées : construction
(location + jeton neuf), nom, type de sortie, serial, type servi, priorité et
aller-retour NBT (`Token`, puis `Location`) suivent leurs classes Java. Ce qui
n'est **pas** porté avec elles, parce que `Site` ne peut pas le dire, ce sont les
conditions du résolveur lui-même : pour la station, les modules du bâtiment
(`AbstractAssignedCitizenModule`, l'absence de `WorkerBuildingModule`) et les
citoyens assignés (`StationRequestResolver.java:33,65`) ; pour les entrepôts, la
somme du stock de **tous** les entrepôts, la validité de la chaîne de demande et,
pour la variante concrète, la règle `IConcreteDeliverable`
(`AbstractWarehouseRequestResolver.java:72`). Ces conditions sont la question du
côté offre (`chain::Supply`), pas de la fabrique : l'admission d'ici ne garde
que ce que le site peut prouver (un entrepôt n'est pas une hutte, un entrepôt ne
remplit pas ses propres demandes, une station n'est pas un entrepôt).

Restent non portées, avec le serial que `dispatch` continue de nommer :

| Fabrique | id | prio | Ce qu'il faudrait |
| --- | --- | --- | --- |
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

- **La forme paquet, et la dimension.** Les fabriques Java savent aussi écrire
  un `FriendlyByteBuf` (`BuildingRequestResolverFactory.java:69-82`) ; ici un
  résolveur est `chain::Resolver` — jeton, genre, type, position — et la forme
  sauvegardée est portée (`Factory::to_compound`/`from_compound` : `Token`
  (`Id_MSB`/`Id_LSB`) puis `Location` (trois ints `x`/`y`/`z`), relue par le
  serial de la fabrique). La `Location` ne porte pas de dimension : le modèle
  du port n'en a pas (`chain::Resolver::at` est un `[i32; 3]`), là où le
  `StaticLocation` de Java sérialise `Pos` et `Dim`. Écrire la forme paquet
  pour la même identité créerait deux sources de vérité que rien ne lit.
- **Aucun appel de jeu.** Le bâtiment, son rôle et son nombre de livreurs sont
  lus par l'appelant et passés dans `Site` : Java les cherche par le gestionnaire
  (`BuildingRequestResolver.java:186`), ce que ce module ne peut pas faire.
- **Aucune décision de métrique.** La métrique de convenance des résolveurs de
  livraison (`DeliverymenRequestResolver.java:68-76`) est déjà portée
  (`src/requests/resolver.rs:128-145`), y compris la division entière et la file
  d'attente ; elle n'est pas répétée ici.
