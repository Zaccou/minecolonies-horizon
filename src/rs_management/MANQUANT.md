# Ce qui manque pour finir la gestion du système de requêtes

Chaque entrée : ce que je voulais faire, ce qui n'existe pas, et le repli tenu dans le
code. Rien de fictif n'a été écrit à la place.

## M-1 — Les deux magasins de tâches n'ont pas de propriétaire

`IRequestSystemCrafterJobDataStore` (`data/IRequestSystemCrafterJobDataStore.java:18-25`)
tient une `LinkedList<IToken>` de tâches à traiter et une `List<IToken>` de tâches
assignées ; son jumeau livreur
(`IRequestSystemDeliveryManJobDataStore.java:17-23`) tient une file et un `Set` de
livraisons en cours.

Repli : `Kind::carrier()` rend `Carrier::Nothing` pour les deux, et un test l'exige —
donc l'absence est vérifiée, pas oubliée. Écrire ici un `struct JobQueue { queue:
Vec<Token>, assigned: Vec<Token> }` aurait été un troisième conteneur de tokens à côté
de `requests::Queue` (des requêtes, pas des tokens) et de `colony_requests::Assignment`
(qui détient déjà « qui tient quoi »).

Ce qu'il faudrait : la structure de travail du job (`colony::jobs` ou l'équivalent du
`JobDeliveryman` Java) ; le magasin est alors deux champs de cette structure, pas un
type à part. `requests_factory::progress::RetryBook` a déjà la forme voisine côté
réessai, ce qui montre que le bon endroit est le job, pas ce module.

## M-2 — Le nom affiché d'un demandeur est un littéral, pas une traduction

`getRequesterDisplayName` (`BuildingBasedRequester.java:97-102`) délègue au
`getRequesterDisplayName` du bâtiment, qui rend une clé de traduction
(`TranslationConstants.COM_MINECOLONIES_COREMOD_JOB_DELIVERYMAN`, par exemple
`DeliverymenRequestResolver.java:170-176`).

Repli : `BuildingRequester::display_name` rend `Text::literal(<nom de registre du
bâtiment>)`, et `Text::literal("<UNKNOWN>")` quand il n'y a pas de bâtiment — ce
dernier est exactement `Component.literal("<UNKNOWN>")` de `:101`. Le type composant
existe dans l'API (`Text::translate`, `horizon-mod-vocab/src/text/mod.rs:223-229`),
donc ce n'est pas lui qui manque.

Ce qu'il faudrait : les clés de `assets/minecolonies/lang/`, que ce module ne possède
pas, et un `Requester` qui porte le nom de son bâtiment (aujourd'hui il ne porte que
son type de registre, `requests/request.rs:112-122`).

## M-3 — La moitié réseau du demandeur n'est pas portée

`BuildingBasedRequester` écrit aussi vers un `FriendlyByteBuf`
(`:59-70`), et sa fabrique a les deux méthodes correspondantes
(`BuildingBasedRequesterFactory.java:62-72`).

Repli : le NBT seulement (`to_compound`/`from_compound`). L'API sait envoyer des
payloads typés (`horizon-mod-vocab/src/payload/typed.rs`, `PayloadToken`), mais le
canal de ce stub est celui du jeu et il n'est déclaré nulle part dans ce mod : le
déclarer ici inventerait un canal.

Ce qu'il faudrait : un `PayloadDeclaration` enregistré pour le stub, et la question de
savoir qui l'envoie (le serveur au client lors d'un changement de bâtiment) — c'est un
choix de la couche réseau, pas du contrat.

## M-4 — `Pos` n'est pas le `long` compacté de vanilla

`StaticLocation.java:118` et `:156-157` écrivent la position avec
`BlockPos.asLong()` : x sur 26 bits, z sur 26, y sur 12.

Repli : `Location::to_tag` écrit `Pos` en trois ints `{x, y, z}`. La formule de
compactage est dans le `BlockPos` vanilla, absent de l'arbre de référence
(`minecolonies-src/`), et tout le reste du crate écrit les positions ainsi
(`requests/nbt.rs:22-25`).

Ce qu'il faudrait : soit le `BlockPos.asLong` de référence pour écrire les vrais bits,
soit la décision assumée que ce crate ne lit pas les sauvegardes écrites par Java pour
ce champ. Le second est l'état actuel, et `RAPPORT.md` §4 le dit.

## M-5 — Les retours de requête (enfants, suivi, nettoyage) n'ont pas de modèle

`IRequestHandler` (`management/IRequestHandler.java:60-119`) déclare
`onRequestResolved`, `onRequestCompleted`, `onRequestOverruled`, `onRequestCancelled`,
`onChildRequestCancelled`, `onRequestCancelledDirectly`, `processDirectCancellation*`,
`resolveRequest` et `cleanRequestData`.

Repli : `colony_requests::transition` porte la table des mouvements d'état et
`requests::Request` les cinq états ; `colony_requests::Refusal::HasChildren` nomme
déjà le refus « il reste des enfants ouverts » (`RequestHandler.java:546-549`), mais
aucune méthode de ce module ne rappelle un demandeur.

Ce qu'il faudrait : un lien parent→enfants sur une requête (aujourd'hui
`requests::Request` n'a pas de parent, `requests/mod.rs:28-32`) ; alors les cinq
callbacks deviennent une boucle sur ce lien, et pas un nouvel état.

## M-6 — « Résolveur en cours de suppression » n'existe pas comme état

`IResolverHandler.isBeingRemoved` (`IResolverHandler.java:167-172`, implémenté par
`ResolverHandler.java:434`) lit une `tempBlackList` remplie pendant une suppression.

Repli : `colony_requests::bounds::Attempt::blocklist` construit exactement cette liste
pour un réessai (`StandardRetryingRequestResolver.java:159`) et `Chain::pick` accepte
une liste d'exclusion ; `Providers::remove` rend au contraire les tokens des résolveurs
pour que l'appelant fasse la réaffectation (`Assignment::take_all`). Il n'y a donc pas
de booléen « en cours », mais l'effet — ne plus choisir ce résolveur — est atteignable.

Ce qu'il faudrait : rien d'urgent ; un drapeau posé sur `Assignment` si un appelant doit
distinguer « supprimé » de « exclu pour cet essai ».

## M-7 — La clé « requêtes ouvertes par type de requestable » n'a pas de type

`IRequestSystemBuildingDataStore.getOpenRequestsByRequestableType`
(`data/IRequestSystemBuildingDataStore.java:13`) indexe par `TypeToken<?>`, donc par la
classe du requestable.

Repli : `Book` porte les listes par citoyen (les trois autres accesseurs) et
`requests_factory::MANQUANT.md` M-1 dit déjà qu'une requête ne connaît pas son type de
requestable. La même cause produit la même absence, et elle est nommée une seule fois
là-bas.

Ce qu'il faudrait : un champ `kind: Type` sur `requests::Request`, sérialisé avec elle.
