# MANQUANT — ce que les contrats de conteneur et de registre demandent et que ce port n'a pas

Aucun manque n'est contourné : chaque entrée dit ce que je voulais faire, ce qui existe, et le
changement exact qui débloquerait. Rien n'a été ajouté à `.horizon/sdk/api/crates/` — cette tranche
n'appelle **aucune** primitive de l'hôte.

> **Garde (re-mesurée le 11/12/2026 sur `3faccba6`)** : trois pistes déjà fermées hors de ce fichier,
> ne pas les rouvrir — les deux fabriques de jetons sont portées (`src/rs_factory/factory.rs:458-466`
> `InitializedTokenFactory`, `src/rs_factory/factory.rs:538` `RandomSeededTokenFactory`) ;
> `src/colony_modules/minimum_stock.rs:82`, `:100` et `:110` portent déjà `add`/`remove`/`is_stocked` ;
> `src/tile_entities/colony_sign.rs:159` et `src/tile_entities/composted_dirt.rs:61` existent.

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

**Preuve (re-mesurée sur `3faccba6`)** : `src/colony_modules/interaction.rs:140` `Entry` ne porte que
clé, classe (`Handler`, `src/colony_modules/interaction.rs:70`, un enum `Copy`) et réponses ;
`create_from` (`src/colony_modules/interaction.rs:256`) rend `&Entry`. La fiche
`src/colony/colonie.rs:124-132` est un enregistrement (`id`, `name`, `entity: Option<u32>`), pas
l'entité vivante que les huit méthodes de Java lisent.

## 2. Un type de texte, pour `getInquiry` / `getPossibleResponses`

**Ce que je voulais faire** : `Entry::inquiry() -> Text` et `possible_responses() -> [Text]`, qui sont
les deux choses qu'une interaction montre.

**Ce qui existe** : `crate::ui::field::Value::Text` (`src/ui/field.rs:49`) est un **genre de
champ**, pas un texte — il dit « cet emplacement contient du texte construit par l'écran ». Dans
cette tranche, aucun type de texte n'est rendu : les libellés d'`Entry` sont des `&'static str`
(`src/colony_modules/interaction.rs:159`), et `crate::channel` porte des enveloppes de messages,
pas du chat de citoyen. `crate::ui` n'a d'ailleurs **aucun écran de citoyen** : ses treize écrans
sont des écrans de hutte (`crate::ui::screen::SCREENS`, `src/ui/screen.rs:504`).

**Ce que j'ai fait** : les libellés des quatre réponses standard sont des `&'static str` de clés de
traduction (`com.minecolonies.coremod.gui.chat.okay` …), exactement comme Java les garde avant de les
traduire. `getInquiry` n'est pas porté : sans type de texte rendu dans cette tranche, il n'y a
rien à rendre.

**Ce qui débloquerait dans cette tranche** : rendre `inquiry()` / `possible_responses()` avec le
type de texte qui existe hors tranche (`mod_api::Text`, utilisé par exemple à
`src/interaction_registry/dispatch.rs:50`), et un écran de citoyen dans `crate::ui`. Sans lui, le
registre reste une table — ce qui est déjà la moitié utile, parce que la clé et les réponses sont
ce qui se sauvegarde.

**Preuve (re-mesurée sur `3faccba6`)** : aucune méthode `inquiry` dans
`src/colony_modules/interaction.rs` ; `possible_responses` y rend `&'static [&'static str]`
(`:159-161`) et `src/ui/screen.rs:678` compte treize écrans (`SCREENS.len() == 13`).

## 3. `IStat<N extends Number>` : le port n'a que `i32`

Java générique sur `Number`, le port sur `int`. Ce n'est pas une simplification gratuite : les **deux**
producteurs de cet arbre instancient `IStat<Integer>` (`HomeBuildingModule.java:19`,
`TavernBuildingModule.java:98`) et `IDefinesCoreBuildingStatsModule` ne déclare que celui-là. Une
généralisation serait un `trait Stat<N>` sans second instanciateur ; elle coûterait un paramètre de
type sur chaque appelant pour rien.

**Ce qui débloquerait** : un troisième producteur avec un autre `N` (`IStat<Double>` pour un
pourcentage, par exemple). Il n'en existe pas.

**Preuve (re-mesurée sur `3faccba6`)** : `src/colony_modules/stat.rs:35`
`apply(self, previous: i32, level: i32) -> i32`, `Rooms(i32)` à `:30`, et `STATS` (`:61-74`) ne
contient que les deux producteurs `home` et `tavern_visitor`, tous deux `IStat<Integer>`.

## 4. Les vues de module (40 fichiers) ne sont pas dans cette tranche

`IBuildingModuleContainer` a un miroir client (`AbstractBuildingView.registerModule`,
`getModuleViews(Class)`), et `crate::ui::table` sait déjà quelles huttes ouvrent quel écran. Ce que
`crate::ui` ne porte pas, c'est la vue **par module** (`api/colony/buildings/modules/*ModuleView*` et
`core/colony/buildings/moduleviews/`, 40 fichiers) : un `IBuildingModuleView` sait produire la ligne
d'un panneau et recevoir une mise à jour du serveur.

**Conséquence mesurée** : `interaction::Entry` n'a pas de `has_view`, et
`building_container::Producer` n'a que `has_server_module` — le `viewProducer != null` de
`BuildingEntry.java:252-256` n'a pas de port, parce que la moitié cliente n'existe pas.

**Preuve (re-mesurée sur `3faccba6`)** : `src/colony_modules/building_container.rs:28-32`
`Producer { key, id, has_server_module }` — aucun champ de vue ; `Entry`
(`src/colony_modules/interaction.rs:140-147`) n'a pas de `has_view` non plus.
`crate::ui::table` joint bien hutte et écran (`src/ui/table.rs:124`), mais pas de vue par module
dans `crate::ui`.

## 5. L'événement à usage unique est retiré par la machine — pas encore exercé par une IA portée

**Preuve (re-mesurée sur `3faccba6`) — ce qui est vrai** : la machine retire bien la transition après l'avoir
tirée. `Transition` porte `remove_after: bool` (`src/ai/state.rs:362`, documenté `:359-361` —
« the machine removes this transition right after it fires »), `Transition::one_time()` pose
`remove_after = true` (`src/ai/state.rs:414-415`), le tick lit le drapeau (`src/ai/state.rs:797`)
puis, s'il est posé, retire (`src/ai/state.rs:830`, `:835`). `Machine::remove`
(`src/ai/state.rs:629`) réécrit chaque liste — index retiré filtré, index supérieurs décrémentés
(`src/ai/state.rs:634-647`), `executed` avec elles (`src/ai/state.rs:648-652`). Deux tests le
prouvent : `a_one_time_event_fires_once_even_into_its_own_state` (`src/ai/state.rs:1230`) et
`transitions_registered_after_two_removed_one_time_ones_still_fire` (`src/ai/state.rs:1313`). La
documentation de `Blocking` le dit aussi (`src/ai/state.rs:73-76`).

**Ce qui reste à faire, précisément** : brancher la décision de cette tranche sur ce mécanisme, et
porter sa forme conditionnelle. `transition::Removal` (`src/colony_modules/transition.rs:97`)
calcule encore la décision seule (`should_remove`, `:108` ; `after`, `:118`) : `Removal::Always` /
`When` n'appellent jamais `Transition::one_time()` hors leurs propres tests
(`src/colony_modules/transition.rs:273-286`), et `.one_time()` n'apparaît dans `src/` qu'aux tests
de `src/ai/state.rs:1243`, `:1276`, `:1320`, `:1330` — aucune IA portée n'enregistre d'événement à
usage unique en production. De plus, le retrait conditionnel (`Removal::When(fn() -> bool)`,
`src/colony_modules/transition.rs:104`) n'a pas d'équivalent machine : `remove_after` est un
`bool` posé à l'enregistrement (`src/ai/state.rs:362`, `:415`), jamais réévalué au tir, alors que
`shouldRemove()` de Java l'est (`BasicStateMachine.java:215-217`).

**Ce que ça coûte aujourd'hui** : rien pour une IA déjà portée — aucune n'enregistre de `one_time`
en production (preuve ci-dessus) — mais une IA de garde qui le voudrait devrait poser le drapeau à
la main, sans passer par `Removal`. Les six sites Java mesurés restent
`transition::ONE_TIME_CALLERS` (`src/colony_modules/transition.rs:158-165`), dont les deux de garde
`AbstractEntityAIGuard.java:633` et `:795` (`src/colony_modules/transition.rs:159-160`).

## 6. `getName()` rend un `Component` coloré, construit par réflexion

`BasicTransition.getMethodName` (`:160-176`) passe par `writeReplace` et `SerializedLambda` pour
deviner le nom de la lambda, puis fabrique un `Component` à trois couleurs. Cette tranche n'a ni
réflexion (`SerializedLambda`) ni ce texte riche : le nom est `&'static str`, écrit à la
construction, et il **ne peut pas** changer (`withName`, `:149-155`, est donc sans équivalent). Un
log qui veut la couleur de Java ne l'aura pas.

**Preuve (re-mesurée sur `3faccba6`)** : `src/colony_modules/transition.rs:91-93` `name_of` rend
`transition.rule` en `&'static str` — « la règle, pas le `Component` » (`:90`) — et le champ est
`pub rule: &'static str` (`src/ai/state.rs:348`) ; le module le dit sans détour
(`src/colony_modules/transition.rs:14-18`).

## 7. Le registre général des extensions de bâtiment (208 lignes)

`IBuildingExtensionModule.getBuildingExtension()` rend une `IBuildingExtension`, dont
`BuildingExtensionRegistries` (208 lignes) tient le registre. Le port n'a **qu'une** famille
d'extensions — les champs d'une plantation, nommés par leur culture — donc
`container::Extension` est un tag et non un objet. Une seconde famille d'extensions (un futur mod)
demanderait le registre complet.

**Preuve (re-mesurée sur `3faccba6`)** : `src/colony_modules/container.rs:95-97`
`pub struct Extension { pub tag: &'static str }`, construit uniquement par `of_field`
(`src/colony_modules/container.rs:100-102`) ; aucun registre d'extensions dans
`src/colony_modules/`.

## 8. `createFrom` a besoin du citoyen et du `CompoundTag`

`IInteractionResponseHandlerDataManager.createFrom(citizen, compound)` prend les deux ; le port n'a
ni l'un ni l'autre dans cette tranche (`crate::persistence` porte des compounds, `crate::colony` une
fiche de citoyen, mais les relier est un autre sujet). `Registry::create_from` prend donc le **tag**
et rien d'autre, ce qui est exactement la décision que Java prend avant d'appeler le producteur.

**Preuve (re-mesurée sur `3faccba6`)** : `src/colony_modules/interaction.rs:256`
`create_from(&self, tag: Option<&str>) -> Result<&Entry, Refusal>` — ni citoyen, ni compound ;
`src/colony/colonie.rs:124-132` reste une fiche (voir §1).

## 9. `ChatPriority` : hors dossier, et une lecture qui lève

`api/colony/interactionhandling/ChatPriority.java` (19 lignes) et `IChatPriority.java` (11) sont dans
`interactionhandling/`, pas dans `registry/` : ils ne font donc pas partie des neuf classes de cette
tranche, et l'ordre des interactions n'est pas porté ici.

**Le fait qui reste à porter, et qui n'est pas anodin** : `ChatPriority` est un `enum` de cinq valeurs
dont `getPriority()` rend l'`ordinal()` (`:26-29`), et la relecture d'une sauvegarde fait
`ChatPriority.values()[compound.getInt(TAG_PRIORITY)]`
(`AbstractInteractionResponseHandler.java:139`). Un entier négatif ou supérieur à 4 dans un fichier
lève donc une `ArrayIndexOutOfBoundsException` — une entrée de sauvegarde corrompue fait tomber le
chargement du citoyen, sans refus nommé. Portée hors tranche, elle ne doit donc pas se relire par
un index : `priority_at` rend un `Result` nommé (`src/misc_api/book.rs:277-284`), comme
`TypeKey::from_path` rend un `Option` (`src/colony_modules/interaction.rs:41`).

Deux autres écarts mesurés dans les fichiers voisins, pour la même raison (hors dossier) :
`AbstractInteractionResponseHandler.serializeNBT` écrit `TAG_PRIORITY` en entier et `TAG_PRIMARY` en
booléen, et `getResponseResult` (`:78-82`) ne distingue pas « réponse absente » de « réponse sans
suite » — le second est porté, les deux premiers ne le sont pas.

**Preuve (re-mesurée sur `3faccba6`)** : aucun `ChatPriority` dans `src/colony_modules/*.rs` et
`Entry` sans champ de priorité (`src/colony_modules/interaction.rs:140-147`) ; le « second » est
`next_inquiry`, qui rend le `Option` de Java (`src/colony_modules/interaction.rs:154-157`), et
`TAG_PRIORITY` / `TAG_PRIMARY` n'apparaissent pas dans `src/colony_modules/*.rs`.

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

**Preuve (re-mesurée sur `3faccba6`)** : la liste reste `Vec<ItemName>` sans quantité
(`src/colony_modules/minimum_stock.rs:36-39`, dit sans détour à `:11-15`) ; `grep -rn 'nbt\|serial'
src/colony_modules/*.rs` rend toujours 0 (mesuré le 11/12/2026) et `Family::Persistent`
(`src/colony_modules/container.rs:54`) n'a aucun objet qui implémente ses deux méthodes dans ce
dossier. `add`/`remove`/`is_stocked` existent, eux (`src/colony_modules/minimum_stock.rs:82`,
`:100`, `:110`) — voir la garde en tête de fichier.
