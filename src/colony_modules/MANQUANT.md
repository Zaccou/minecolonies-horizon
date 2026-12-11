# MANQUANT — ce que les contrats de conteneur et de registre demandent et que ce port n'a pas

Aucun manque n'est contourné : chaque entrée dit ce que je voulais faire, ce qui existe, et le
changement exact qui débloquerait. Rien n'a été ajouté à `.horizon/sdk/api/crates/` — cette tranche
n'appelle **aucune** primitive de l'hôte.

## 1. Un objet « handler », et non une clé

**Ce que je voulais porter** : `Function<ICitizen, IInteractionResponseHandler>` — le producteur que
`InteractionResponseHandlerEntry` stocke et que `InteractionResponseHandlerManager.createFrom`
appelle (`getProducer().apply(citizen)`, `:28`).

**Ce qui existe** : la clé, la classe, et les réponses ([`interaction::Entry`]). Un handler Java est un
objet vivant avec huit méthodes (`IInteractionResponseHandler`: `getInquiry`, `getPossibleResponses`,
`onServerResponseTriggered`, `isValid`, `isVisible`, `getPriority`, `genChildInteractions`,
`getType`).

**Pourquoi ce n'est pas là** : ces huit méthodes lisent un citoyen et un monde, et l'une d'elles
(`onClientResponseTriggered`) n'existe que côté client. Les porter demanderait le type d'un citoyen
*instance* (`crate::colony::Citizen` est une fiche, pas une entité) et une interface d'écran.
`Registry::create_from` s'arrête donc à l'entrée : un appelant qui a la fiche et le tag sait *quoi*
construire, pas *comment*.

## 2. Un type de texte, pour `getInquiry` / `getPossibleResponses`

**Ce que je voulais faire** : `Entry::inquiry() -> Text` et `possible_responses() -> [Text]`, qui sont
les deux choses qu'une interaction montre.

**Ce qui existe** : `crate::ui::field::Value::Text` est un **genre de champ**, pas un texte — il dit
« cet emplacement contient du texte construit par l'écran ». Il n'y a aucun type de texte dans le
port, et `crate::channel` porte des enveloppes de messages, pas du chat de citoyen. `crate::ui` n'a
d'ailleurs **aucun écran de citoyen** : ses treize écrans sont des écrans de hutte
(`crate::ui::screen::SCREENS`).

**Ce que j'ai fait** : les libellés des quatre réponses standard sont des `&'static str` de clés de
traduction (`com.minecolonies.coremod.gui.chat.okay` …), exactement comme Java les garde avant de les
traduire. `getInquiry` n'est pas porté : sans type de texte, il n'y a rien à rendre.

**Ce qui débloquerait** : un type de texte dans le SDK (ou dans `crate::ui`) et un écran de citoyen.
Sans lui, le registre reste une table — ce qui est déjà la moitié utile, parce que la clé et les
réponses sont ce qui se sauvegarde.

## 3. `IStat<N extends Number>` : le port n'a que `i32`

Java générique sur `Number`, le port sur `int`. Ce n'est pas une simplification gratuite : les **deux**
producteurs de cet arbre instancient `IStat<Integer>` (`HomeBuildingModule.java:19`,
`TavernBuildingModule.java:98`) et `IDefinesCoreBuildingStatsModule` ne déclare que celui-là. Une
généralisation serait un `trait Stat<N>` sans second instanciateur ; elle coûterait un paramètre de
type sur chaque appelant pour rien.

**Ce qui débloquerait** : un troisième producteur avec un autre `N` (`IStat<Double>` pour un
pourcentage, par exemple). Il n'en existe pas.

## 4. Les vues de module (40 fichiers) ne sont pas dans cette tranche

`IBuildingModuleContainer` a un miroir client (`AbstractBuildingView.registerModule`,
`getModuleViews(Class)`), et `crate::ui::table` sait déjà quelles huttes ouvrent quel écran. Ce que
`crate::ui` ne porte pas, c'est la vue **par module** (`api/colony/buildings/modules/*ModuleView*` et
`core/colony/buildings/moduleviews/`, 40 fichiers) : un `IBuildingModuleView` sait produire la ligne
d'un panneau et recevoir une mise à jour du serveur.

**Conséquence mesurée** : `interaction::Entry` n'a pas de `has_view`, et
`building_container::Producer` n'a que `has_server_module` — le `viewProducer != null` de
`BuildingEntry.java:252-256` n'a pas de port, parce que la moitié cliente n'existe pas.

## 5. L'événement à usage unique n'est pas branché sur la machine

`transition::Removal` porte la **décision** (`shouldRemove()` et l'ordre de
`BasicStateMachine.transitionToNext:207-216`), pas l'effet. `crate::ai::state::Machine` ne sait pas
retirer une transition : `Machine::add` pousse dans une `Vec` et les listes de passe gardent des
**index**, donc un retrait décalerait tous les index suivants.

**Ce qu'il faudrait, précisément** : `Machine::tick` rendrait `Fired<S>` **et** un `Removal` ; les
listes de passe passeraient d'index à identifiants stables, ou `Machine::remove(index)` réécrirait
toutes les listes. Le fichier à changer est `src/ai/state.rs`, qui n'est pas dans mon dossier.

**Ce que ça coûte aujourd'hui** : une IA portée qui enregistrerait un événement à usage unique le
verrait tirer à chaque tick, indéfiniment. Aucune IA portée ne le fait (`crate::ai::worker`,
`crate::ai_work_*` n'enregistrent que des `Transition::target` et `Transition::event`), donc le coût
est nul — mais la règle n'est pas exécutable.

**Et une prémisse fausse, mesurée** : la documentation de `crate::ai::Blocking` dit que le port « drops
the self-consumption (`AIOneTimeEventTarget`), which no worker AI in `core/entity/ai/workers/`
registers ». Deux IA de métier en enregistrent (`AbstractEntityAIGuard.java:633`, `:795`), plus quatre
sites hors des métiers (`transition::ONE_TIME_CALLERS`). Le retrait n'est donc pas une option qu'on
peut laisser de côté : c'est une règle de Java qu'une IA de garde utilise.

## 6. `getName()` rend un `Component` coloré, construit par réflexion

`BasicTransition.getMethodName` (`:160-176`) passe par `writeReplace` et `SerializedLambda` pour
deviner le nom de la lambda, puis fabrique un `Component` à trois couleurs. Le port n'a ni réflexion ni
texte riche : le nom est `&'static str`, écrit à la construction, et il **ne peut pas** changer
(`withName`, `:149-155`, est donc sans équivalent). Un log qui veut la couleur de Java ne l'aura pas.

## 7. Le registre général des extensions de bâtiment (208 lignes)

`IBuildingExtensionModule.getBuildingExtension()` rend une `IBuildingExtension`, dont
`BuildingExtensionRegistries` (208 lignes) tient le registre. Le port n'a **qu'une** famille
d'extensions — les champs d'une plantation, nommés par leur culture — donc
`container::Extension` est un tag et non un objet. Une seconde famille d'extensions (un futur mod)
demanderait le registre complet.

## 8. `createFrom` a besoin du citoyen et du `CompoundTag`

`IInteractionResponseHandlerDataManager.createFrom(citizen, compound)` prend les deux ; le port n'a
ni l'un ni l'autre dans cette tranche (`crate::persistence` porte des compounds, `crate::colony` une
fiche de citoyen, mais les relier est un autre sujet). `Registry::create_from` prend donc le **tag**
et rien d'autre, ce qui est exactement la décision que Java prend avant d'appeler le producteur.

## 9. `ChatPriority` : hors dossier, et une lecture qui lève

`api/colony/interactionhandling/ChatPriority.java` (19 lignes) et `IChatPriority.java` (11) sont dans
`interactionhandling/`, pas dans `registry/` : ils ne font donc pas partie des neuf classes de cette
tranche, et l'ordre des interactions n'est pas porté ici.

**Le fait qui reste à porter, et qui n'est pas anodin** : `ChatPriority` est un `enum` de cinq valeurs
dont `getPriority()` rend l'`ordinal()` (`:26-29`), et la relecture d'une sauvegarde fait
`ChatPriority.values()[compound.getInt(TAG_PRIORITY)]`
(`AbstractInteractionResponseHandler.java:139`). Un entier négatif ou supérieur à 4 dans un fichier
lève donc une `ArrayIndexOutOfBoundsException` — une entrée de sauvegarde corrompue fait tomber le
chargement du citoyen, sans refus nommé. Quand la priorité sera portée, elle doit se relire par une
fonction qui rend un `Option` (comme `TypeKey::from_path`), pas par un index.

Deux autres écarts mesurés dans les fichiers voisins, pour la même raison (hors dossier) :
`AbstractInteractionResponseHandler.serializeNBT` écrit `TAG_PRIORITY` en entier et `TAG_PRIMARY` en
booléen, et `getResponseResult` (`:78-82`) ne distingue pas « réponse absente » de « réponse sans
suite » — le second est porté, les deux premiers ne le sont pas.

## 10. Le module `min_stock` n'a pas de persistance : aucun contrat de module

**Ce que je voulais porter** : sauver la liste gardée par `minimum_stock::MinimumStock` comme Java
sauve la sienne (`MinimumStockModule.java:164,176-189`, `deserializeNBT`/`serializeNBT`, la clé
`minstock` `:39`, une entrée par objet avec sa quantité).

**Ce qui existe** : la liste en mémoire (`minimum_stock::MinimumStock`), et rien d'autre dans ce
dossier — `grep -rn 'nbt\|serial' src/colony_modules/*.rs` rend **0**. Le contrat qui porterait
cette sauvegarde est celui d'`IPersistentModule` (`Family::Persistent`, `container.rs:54`) : une
clé du conteneur, jamais citée comme classe portée, sans objet Rust qui en implémente les deux
méthodes.

**Ce que j'ai fait** : rien, à dessein. Inventer un encodage ici créerait un format que le futur
contrat de module devrait défaire ; l'état vit donc en mémoire tant que ce contrat n'existe pas,
et une hutte reconstruite repart d'une liste vide.

**Ce qui débloquerait** : un contrat de persistance de module dans ce dossier (qui reçoit le
compound, qui le rend), puis une entrée par objet gardé — quantité comprise, celle que Java range
à côté de l'objet (`Map<ItemStorage, Integer>`, `MinimumStockModule.java:49`) et que
`minimum_stock` ne tient pas encore.
