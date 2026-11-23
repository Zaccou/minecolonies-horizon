# Ce que cette tranche ne fait pas

Chaque entrée dit **ce que je voulais faire**, la ligne Java qui le fait, et le coût de
l'absence. Rien ici n'est simulé dans le code : ce qui n'existe pas est nommé.

## 1. Les trois handlers du gestionnaire de structures

`RegisteredStructureManagerView` a quatre méthodes qui **écrivent** sa cache cliente, et
le port n'en porte aucune :

| Méthode | Ligne | Ce qu'elle fait |
| --- | --- | --- |
| `handleColonyViewRemoveBuildingMessage` | `:73-81` | retire un bâtiment de la map et vide le créneau de l'hôtel de ville si c'était lui |
| `handleColonyBuildingViewMessage` | `:85-112` | **remplace** le bâtiment (le commentaire de l'interface, `:26`, dit « full-replacement »), ou en crée un par `IBuildingDataManager.createViewFrom` |
| `handleColonyBuildingExtensionViewUpdateMessage` | `:115-119` | vide puis remplit le set d'extensions |
| `deserializeFromView` | `:156-163` | sur une nouvelle souscription, vide l'hôtel de ville et la map |

**Ce que je voulais faire.** Les porter comme des méthodes de [`StructureView`] qui
prennent `&mut self` et modifient une map possédée.

**Pourquoi non.** Ce port n'a **qu'un côté** : `crate::manager_05::registry::Registry`
*est* la vérité, il n'en existe pas de copie cliente. Une vue qui muterait sa propre
copie serait une seconde vérité, et `handleColonyBuildingViewMessage` (remplacement
complet) écraserait une entrée du registre serveur avec des octets de paquet. La vue est
donc un emprunt `&Registry` : elle lit, elle ne patche pas.

**Coût.** Un client qui recevrait ces trois messages n'a pas de porte où les poser. Ce
qu'il faudrait : un `StructureCache` possédé, alimenté par les trois handlers, et une
`StructureView` qui l'emprunte — c'est-à-dire la moitié cliente du mod, qui n'existe pas
encore (`src/network/views.rs:26-46` porte les paquets, pas les vues).

## 2. `getRandomBuilding` et le tirage aléatoire

`ICommonRegisteredStructureManager.getRandomBuilding` (`:161-179`) tire un bâtiment au
hasard avec `MathUtils.RANDOM` et exclut `stash` et `postBox` (`:166`). Le port ne le
porte pas.

**Ce que je voulais faire.** Une méthode `random_building(pred) -> Option<[i32; 3]>` avec
un `rng: impl FnMut(usize) -> usize` fourni par l'appelant, comme `manager_05` le fait
déjà pour son `Occupancy`.

**Pourquoi non.** Le registre lui-même a déjà tranché pour la même raison : son
`prestige_tick` garde l'ordre des positions au lieu de mélanger
(`manager_05/registry.rs:407-412`), et `MANQUANT.md` de ce module y range le tirage des
loisirs (`:344-408`). Ajouter un second tirage ici, avec un second générateur, aurait
créé deux façons de répondre « au hasard » dans la même colonie.

**Coût.** Un appelant qui veut un site au hasard doit passer par le registre, qui ne
l'offre pas non plus. La fonction est nommée des deux côtés, et c'est un seul trou.

## 3. Le type du magasin de requêtes n'est pas vérifiable

Java : `getDataStoreManager().get(rsDataStoreToken, TypeConstants.REQUEST_SYSTEM_CRAFTER_JOB_DATA_STORE)`
(`CrafterJobView.java:45-48`). Le second argument est un `TypeToken`, et c'est lui qui
fait que le contrôleur de fabriques rend **la bonne classe** de magasin.

**Ce que je voulais faire.** Refuser un token qui désigne un magasin d'un autre type —
`Refusal::WrongStoreType { expected, found }`.

**Pourquoi non.** `crate::manager_07::datastores::Store` est un corps **opaque** : le
livre garde un `Token` et un `Compound`, sans type (`manager_07/datastores.rs:96-101`).
Il n'y a donc rien à comparer. `DataStoreKind::type_constant()` garde la **chaîne** que
Java passerait, pour que la valeur soit nommée et testable, mais aucun code ne peut la
vérifier contre un magasin.

**Coût.** Une vue de crafter à qui on donne le token du livreur trouve *un* magasin et
ne peut pas dire qu'il est du mauvais type. C'est la seule des douze refus de la tranche
qui ne peut pas être nommée faute de donnée, et non faute de règle.

## 4. Aucun codec `FriendlyByteBuf`

Les six classes lisent leur état d'un `FriendlyByteBuf` : `DefaultJobView.deserialize`
(`:44-54`, un `int` puis N tokens puis un indice de registre), `CrafterJobView` et
`DmanJobView` (`:31-36`, le parent puis le token), `BuildingTownHall.View.deserialize`
(`:238-277`, un booléen, N `PermissionEvent`, les événements de colonie, N cartes).

**Ce que je voulais faire.** Un `decode(buf)` par vue, dans l'ordre exact des lectures.

**Pourquoi non.** La crate n'a pas de tampon de paquet. Les messages qui portent ces
octets les portent **opaques** (`src/network/views.rs:26-46` : `colony_data`,
`building_data`, `citizen_data` sont des `bytes`), et l'encodeur de chaque vue est un
port à part entière (`IBuilding.serializeToView`, `ICitizenData.serializeViewNetworkData`).
Inventer un lecteur ici serait de l'API fictive.

**Coût, et ce qu'il faudra faire.** Trois détails de la source sont perdus avec le codec,
et ils sont notés pour celui qui l'écrira :

1. **`PermissionEvent` a un UUID sentinelle.** Pas de `null` sur le fil : « aucun
   joueur » voyage comme `UUID.fromString("1-2-3-4-5")` et redevient `null` à la lecture
   (`PermissionEvent.java:60-68`). Le port garde `player: Option<u128>` et laisse le
   sentinelle au codec.
2. **L'action est un `Action.valueOf(buf.readUtf(32767))`** (`:70`) : une chaîne, et une
   exception si elle ne correspond à aucune constante. `crate::colony::permissions::Action`
   n'a pas de `from_name` — c'est le codec qui devra l'ajouter, pas la vue.
3. **Les événements de colonie sont lus par type** : `new ResourceLocation(MOD_ID, buf.readUtf())`
   puis le registre, et un type inconnu est **sauté** avec un avertissement
   (`BuildingTownHall.java:258-266`). Le port n'a pas ce registre côté vue ; il lit
   l'anneau de `manager_04::events`, qui a déjà sa propre règle de saut (`Skipped`).

## 5. Le `mapDataList` de l'hôtel de ville

`BuildingTownHall.View` porte une quatrième liste que `ITownHallView` **ne déclare pas** :
`getMapDataList()` (`:308-312`), remplie de `MapItemSavedData` lues dans les cartes
remplies de l'inventaire du bâtiment (`:186-211`).

**Ce que je voulais faire.** Rien dans la vue : c'est une méthode de la classe concrète,
pas de l'interface. Je le note pour que l'absence soit un choix.

**Pourquoi non.** `MapItemSavedData` est un objet de rendu vanilla (l'image d'une carte) ;
le SDK n'a ni carte ni `ItemStack` d'inventaire de bâtiment. La vue porte les trois
lecteurs de l'interface, ce que le brief demande, et rien de plus.

**Coût.** La page « cartes » d'un hôtel de ville ne peut pas être alimentée. Ce n'est pas
une règle de colonie : c'est un rendu.

## 6. La colonie derrière la vue de gestionnaire, réduite à un id

`RegisteredStructureManagerView` garde la `ColonyView` (`:35`, `:59-62`) et `getColony()`
la rend (`:136-140`) ; c'est par elle que la fenêtre lit les permissions et les ordres.

**Ce que je voulais faire.** `StructureView::new(&Colony, &Registry)` et un `colony()`
rendant la colonie entière.

**Pourquoi non, et pourquoi ce n'est pas gratuit.** Le registre ne sait pas à quelle
colonie il appartient : `crate::colony::Colonie` porte une liste **plate** de bâtiments
et le registre est une collection séparée (`manager_05/mod.rs:33-36`). Joindre les deux
demanderait que `Registry` porte un id de colonie — une modification hors de mon dossier
(`manager_05`), donc interdite ici.

**Coût.** `StructureView::new(colony, &registry)` prend l'id que l'appelant possède, et
**rien ne vérifie que le registre est celui de cette colonie**. Java ne le vérifie pas
non plus — son constructeur reçoit la colonie et le registre est le sien par
construction — mais Java ne peut pas se tromper, alors qu'ici un appelant distrait le
peut. C'est le prix d'un champ `i32` au lieu d'un emprunt de colonie, et il est écrit
dans la doc de `StructureView::new`.

## 7. Les accesseurs de `IBuildingView` que la vue d'hôtel de ville hérite

`ITownHallView extends IBuildingView` (243 lignes d'interface). La vue du port expose le
`crate::building::Building` dont elle est la vue (`building()`), et les accesseurs qui
sont déjà des données du bâtiment — `getID`, `getBuildingLevel`, `getCustomName`,
`getBuildingDisplayName`, `getRotation`, `isMirrored`, `getClaimRadius` — se lisent là,
sans être recopiés (règle 6).

**Ce qui n'a pas d'équivalent, et n'en aura pas ici** : `openGui(boolean)` (`:149`),
`getWindow()` (`:157`), `deserialize(buf)` (`:164`), les quatre `getOpenRequests*`
(`:166-183`), `getResolverIds` (`:195`), `setCustomName` (`:202`), `setBuildingType`
(`:215`). Les trois premiers demandent un client ; les requêtes demandent
`crate::requests` et le système de résolution (`manager_07`), qui existent mais n'ont pas
de vue ; les deux derniers sont des écritures serveur, et le port les refuse par principe
dans une vue.

**Coût.** Une fenêtre d'hôtel de ville ne peut pas encore lister les requêtes ouvertes du
bâtiment. C'est le même trou que `src/ui/MANQUANT.md` nomme pour les treize écrans.
