# L'assembleur racine de l'API — état du port

Source Java : `src/main/java/com/minecolonies/apiimp/` — **`CommonMinecoloniesAPIImpl.java`
400 lignes** et **`ClientMinecoloniesAPIImpl.java` 22 lignes**, soit **422 lignes
d'implémentation**, pour 33 méthodes exposées. Autour d'elles, lues et citées ici :
`api/IMinecoloniesAPI.java` (107), `api/MinecoloniesAPIProxy.java` (245), les cinq interfaces
de `api/colony/requestsystem/management/` (405 avec `UpdateType.java`) et
`core/MineColonies.java` (312, dont les lignes 170-172 et 184-188 qui ordonnent le tout).
Le paquet `apiimp/` complet, initialiseurs inclus, fait **3 968 lignes** (422 + 3 546).

## 1. Ce qui est livré

| Fichier | Lignes | Contenu |
| --- | ---: | --- |
| `mod.rs` | 70 | la question, les trois ordres, les refus, les renvois |
| `slot.rs` | 333 | **33 lignes de table**, une par méthode de l'interface, avec `fichier.java:ligne` et le raccordement ; les **10 champs** dans l'ordre de déclaration ; les **12 étapes** d'exécution |
| `registries.rs` | 101 | les **19 registres** dans l'ordre de création, la clé par défaut effective de chacun, les trois drapeaux communs (`disableSaving`, `allowModification`, `setIDRange(0, MAX-1)`) |
| `api.rs` | 399 | l'objet (`Common` / `Client`), le proxy, **11 refus nommés**, la validation des 19 noms par `Identifier`, la preuve de compilation des modules cités |
| `tests.rs` | 443 | **32 tests** |
| `MANQUANT.md` | 107 | les six choses qui manquent, avec l'usage voulu |

**1 346 lignes de Rust.** La cible annoncée était 400 à 650 : voir §7, où le compte est
détaillé et où sont dites les deux coupes possibles — aucune ne se fait sans perdre une règle
du brief (une citation par règle, ou les 25 tests).

**Le câblage, dans le sens du brief.** `crate::colony` et `crate::requests` ne sont pas des
slots, et c'est une réponse : l'objet racine tient `crate::manager::Manager`, le port
d'`IColonyManager` (875 lignes, déjà fait dans `src/manager/`), et ce manager tient des
`crate::colony::Colony`. Le système de requêtes, lui, pend à la **colonie** (`§2`), sa file est
`crate::requests::Queue` sur des `crate::requests::Request`. Les quatre types sont nommés dans
`api::modules_the_table_names_exist`, donc la chaîne `Manager → Colony` et `Queue → Request`
est compilée, pas seulement écrite ici. `crate::rs_factory` et `crate::rs_management` sont
nommés par le même endroit, et `crate::registries` (qui porte depuis HEAD le registre de
navigation et le singleton de types de modèle) répond à deux slots de la table.

## 2. Une prémisse du brief qui ne tient pas

Le brief demande `api/colony/requestsystem/management/` « pour les interfaces qu'elle
implémente ». `CommonMinecoloniesAPIImpl` implémente **une seule** interface,
`IMinecoloniesAPI` (`:52`). `IRequestHandler`, `IProviderHandler`, `IResolverHandler`,
`ITokenHandler` et `IUpdateHandler` sont implémentés par le `RequestHandler` **d'une colonie**
(`core/colony/requestsystem/manager/`), atteint par `IRequestManager`, qui pend lui-même à la
colonie : `IColony.getRequestManager()` (`api/colony/IColony.java:138`, et `:263` sur la vue).

**Correction d'une première lecture.** J'ai d'abord écrit que `getRequestHandler` n'existe
nulle part ; c'est faux — il existe sur `IStandardRequestManager` et ses enveloppes
(`management/manager/StandardRequestManager.java:187`,
`management/manager/wrapped/AbstractWrappedRequestManager.java:124`). Ce qui est vrai, et
suffit, est plus étroit : il n'apparaît **ni dans `api/` ni dans `apiimp/`**
(`grep -rn getRequestHandler api apiimp` → vide), donc l'objet racine n'en rend jamais un et
n'est pas un de ses appelants.

Conséquence assumée : le système de requêtes n'est pas un slot de cette table, et il est porté
**entièrement**, en quatre moitiés commitées que `api.rs` nomme pour que leur existence soit
compilée : `crate::requests` (la requête, ses cinq états, la file), `crate::requests_factory`
(les douze résolveurs), `crate::rs_factory` (2 953 lignes : le contrôleur de fabriques et les 59
enregistrements de `StandardFactoryControllerInitializer.onPreInit`, `init.rs`), et
`crate::rs_management` (2 809 lignes : les **cinq interfaces de `management/`**, les magasins de
données, `IStandardRequestManager`, `UpdateType`). Ce qui reste vrai du brief : aucun de ces
quatre modules n'est atteignable depuis l'objet racine — ils pendent à la colonie.

## 3. La table, et son arithmétique

33 slots = **3 tenus** (`IColonyManager`, `EventBus`, `IGlobalResearchTree`) + **19 registres**
+ **7 portés ailleurs** (`manager_01`, `manager_02` ×2, `jobs`, `colony_modules`,
`util::furnace`, `registries`) + **2 non portés** (`mobAIRegistry`, `config`) + **1 nul côté
serveur** + **1 méthode**.

`Api::absents()` rend la liste, et les deux tests la figent :

- **avant** `onRegistryNewRegistry` : **30** slots sur 33 (les 19 registres refusent avec
  `api.refusal.registry_not_created` et le nom du registre) ;
- **après** : **11**, dans l'ordre de l'interface — `citizenDataManager`, `mobAIRegistry`,
  `pathNavigateRegistry`, `buildingDataManager`, `jobDataManager`, `guardTypeDataManager`,
  `modelTypeRegistry`, `config`, `furnaceRecipes`, `onRegistryNewRegistry` (une méthode, pas
  une valeur).

Les trois ordres, qui sont trois listes différentes et le restent :

1. **exposition** — `IMinecoloniesAPI.java:42-106` (`slot::ENTRIES`) ;
2. **construction** — `:54-57`, `:61-63`, `:67`, `:70`, `:83`, le `static` remonté en tête
   parce qu'un `static` est posé à l'initialisation de la classe, avant tout `new`
   (`slot::FIELDS`, `slot::EXECUTION_ORDER`) ;
3. **création des registres** — `:209-325` (`registries::REGISTRIES`), qui commence par
   `equipmenttypes` alors que l'interface expose ce registre en avant-dernier (`:104`).

## 4. Les quatre écarts assumés avec le Java

1. **Un refus nommé là où Java lève une `NullPointerException`.** `apiInstance` est un champ
   nu (`MinecoloniesAPIProxy.java:38`), chaque getter le déréférence (`:55-244`) : lire avant
   `setApiInstance` est une NPE sans nom. Ici : `Refusal::NotInitialised`, un test par slot.
2. **Le second `setApiInstance` est refusé** (`Refusal::AlreadyInitialised`) alors que Java
   écrase en silence (`:49-52`). Écraser rendrait un second jeu de fabriques à un mod qui tient
   déjà le premier.
3. **L'arbre de recherche est par assembleur, pas par JVM.** `globalResearchTree` est
   `static` (`:70`) ; le port en charge un par `Api`. La différence est inobservable
   aujourd'hui : Java remplit ce `static` depuis un data-pack (`ResearchListener:564-620`) et le
   mute, alors que `crate::research::Tree::load()` lit une table `const` et ne s'écrit plus. Si
   une écriture apparaît, la cellule partagée devra aller là où `MANQUANT.md` M-4 dit que les
   registres manquent.
4. **Un registre est une spécification, pas un objet vivant.** `IForgeRegistry` n'existe pas
   dans le SDK (M-4) : `Handle::Registry` rend la spécification de `RegistryBuilder` et
   `onRegistryNewRegistry` valide les 19 noms comme le ferait `new ResourceLocation(MOD_ID, …)`.
   Un mod tiers peut lire, pas enregistrer.

## 5. Les 24 classes de `apiimp/initializer/`, une ligne chacune

Aucune n'est un slot ; toutes sont hors de ce module et **chacune a sa ligne**, avec la preuve
`grep` quand le port existe ailleurs. Total mesuré : 3 546 lignes.

| Initialiseur | Lignes | Verdict |
| --- | ---: | --- |
| `ModItemsInitializer` | 497 | porté : `crate::items` (`materials`, `food`, `tools`, `enchant`) |
| `ModBuildingsInitializer` | 691 | porté : `crate::building`, `crate::colony_buildings`, `crate::manager_02::building_data` |
| `EntityInitializer` | 377 | porté : `crate::entity_mobs_api`, `crate::tile_entities`, `crate::render::entities` |
| `InteractionValidatorInitializer` | 376 | **non porté** — `MANQUANT.md` M-3 |
| `ModJobsInitializer` | 347 | porté : `crate::jobs::kinds`, `crate::manager_03::jobdata`, `crate::citizens::employment` |
| `ModBlocksInitializer` | 269 | porté : `crate::blocks`, `crate::client_model` |
| `ModModelTypeInitializer` | 149 | porté : `crate::model_registry`, `crate::render::models` |
| `ModGuardTypesInitializer` | 92 | porté : `crate::manager_02::guard_type` |
| `ModBuildingExtensionsInitializer` | 84 | porté : `crate::manager_02::building_extension`, `crate::plantation_specific` |
| `ModQuestInitializer` | 73 | porté : `crate::quests::{objective,trigger,reward}` |
| `ModInteractionsInitializer` | 56 | porté : `crate::colony_modules::interaction`, `crate::manager_03::interaction` |
| `ModParticleTypesInitializer` | 54 | porté : `crate::network::particles` |
| `ModHappinessFactorTypeInitializer` | 53 | porté : `crate::citizens::happiness::factors` |
| `ModResearchRequirementInitializer` | 49 | **non porté pour la lecture d'un data-pack** — les quatre types et les champs des deux lecteurs sont déclarés, pas lus depuis un JSON/compound ; les quatre types et leur ordre sont aussi déjà là — les quatre entrées de `ModResearchRequirementInitializer.java:23-25,27` (`building`, `alternate-building`, `single-building`, `research` ; `ModResearchRequirements.java:15-18`) sont `RequirementKind::{Building, AlternateBuilding, SingleBuilding, Research}` dans cet ordre (`research_api/registry.rs:149-177`), que `dispatch` résout (`:250-266`) ; `research::Requirement` porte les mêmes quatre variantes (`cost.rs:61-82`) et `tree::parse_requirement` les lit (`tree.rs:794-825`). `research` est déclarée et lue, mais **0 des 186 exigences livrées** ne l'emploie : le test panique si une ligne en ajoute une (`tree.rs:1046-1061`). Ce qui manque n'est pas la déclaration des deux lecteurs mais leur construction : chaque `RequirementKind` nomme ses champs JSON et ses clés NBT (`research_api/registry.rs:196-232`) et les règles de quantité sont portées (`:275-297`, test `:496-519`), mais aucune fonction ne construit un `Requirement` depuis un objet JSON ou un compound ; le port lit la table compilée (`tree.rs:1-20`), jamais un data-pack. Refus nommé : `src/research/MANQUANT.md` §13 ; l'écart est payé par `src/research/`, un pack tiers qui ajoute un type d'exigence n'est pas lu. Le registre `researchrequirementtypes` est `api_impl/registries.rs:87` |
| `TileEntityInitializer` | 48 | porté : `crate::tile_entities` |
| `ModResearchCostInitializer` | 44 | **non porté pour la lecture d'un data-pack** — la déclaration des lecteurs est là, leur construction non ; les trois types et le registre sont déjà là — les trois entrées de `ModResearchCostInitializer.java:23-25`, dans l'ordre, sont `item_simple` → `CostKind::SimpleItem` / `Cost::Item`, `item_list` → `CostKind::ListItem` / `Cost::Any`, `item_tag` → `CostKind::TagItem` / `Cost::Tag` (`research_api/registry.rs:85-108`, `cost.rs:44-56`) ; `research_unlocks::initializers::{COST_REGISTRY, Table::costs}` construit `researchcosttypes` avec ces trois entrées et déclare les deux lecteurs (`Readers { nbt: true, json: true }`, `initializers.rs:98`, `:167-176`, `:218-223`, test `:490-496` ; `research_unlocks/RAPPORT.md:276` le dit déjà : « porté par ce module pour sa règle »), et `tree::parse_cost` lit la table compilée (`tree.rs:735-767`). `item_list` = `Any` n'est employé par **0 des 247** coûts (`src/research/MANQUANT.md` §9:117), `item_tag` = `Tag` par **7** (§6:83). Ce qui manque n'est pas la déclaration des deux lecteurs mais leur construction : `CostKind` nomme ses champs JSON et ses clés NBT (`research_api/registry.rs:114-134`) et les règles de quantité sont portées (`:275-297`, test `:496-519`), mais aucune fonction ne construit un `Cost` depuis un objet JSON ou un compound ; le port lit la table compilée (`tree.rs:1-20`), jamais un data-pack. Refus nommé : `src/research/MANQUANT.md` §13 ; l'écart est payé par `src/research/`, un pack tiers qui ajoute un type de coût n'est pas lu. Le registre `researchcosttypes` est `api_impl/registries.rs:89` |
| `ModContainerInitializers` | 42 | **non porté et sans objet direct** : enregistre des `MenuType` Forge ; `crate::menu` porte la conséquence (le clic ouvre le menu par l'événement de niveau), pas l'enregistrement |
| `ModResearchEffectInitializer` | 41 | contenu porté depuis le datagen (`crate::research::effect`, 106 catégories) ; le fichier lui-même n'est pas cité |
| `ModColonyEventTypeInitializer` | 39 | porté : `crate::manager_05::events` |
| `ModCraftingTypesInitializer` | 39 | porté : `crate::crafting::kinds` |
| `ModColonyEventDescriptionTypeInitializer` | 37 | porté : `crate::manager_04::events` |
| `ModRecipeTypesInitializer` | 32 | non cité ; `recipes_content` / `crafting` sont les candidats — **à trancher** |
| `ModRecipeSerializerInitializer` | 31 | porté : `crate::recipes_custom`, `crate::crafting::zero_waste` |
| `ModEnchantInitializer` | 26 | porté : `crate::items::enchant` |

Les deux classes du brief :

- `CommonMinecoloniesAPIImpl` → **33 lignes de table** (`slot::ENTRIES`), plus la construction
  (`slot::FIELDS`, `slot::EXECUTION_ORDER`) et les 19 registres (`registries::REGISTRIES`) ;
- `ClientMinecoloniesAPIImpl` → une entrée : `Flavor::Client`, et la seule ligne de la table qui
  change (`modelTypeRegistry`, `:9,11-15` contre `:167`).

## 6. Les tests — 32

- **la table** (10) : 33 lignes = 32 getters + 1 méthode ; une ligne par slot et l'index
  cohérent ; noms uniques ; `fichier.java:ligne` partout ; 19 registres des deux côtés ; les
  deux ordres de registres diffèrent ; chaque slot de registre trouve sa spécification ; le
  seul slot nul côté serveur est `modelTypeRegistry` ; deux sections `MANQUANT` distinctes ;
  six modules `crate::…` distincts (sept slots), ensemble exact.
- **les registres** (6) : l'ordre de création contre les 19 noms du Java ; 13 `null` + 1
  `classic` + 1 `knight` + 4 sans clé ; `guardtypes` garde sa **seconde** clé (`:242`) ; chaque
  clé est un identifiant `minecolonies` ; chaque nom est un `ResourceLocation` valide ;
  `disableSaving` / `allowModification` / intervalle d'ids.
- **l'ordre** (3) : le journal de construction, les 10 champs dans l'ordre, le `static` en
  premier, `onRegistryNewRegistry` en douzième étape.
- **ce que l'objet rend et refuse** (9) : les trois valeurs tenues ; un registre lu avant
  l'événement, refusé avec son nom ; les 19 ouverts après ; pas deux fois ; `null` serveur /
  `crate::model_registry` client ; un slot non porté avec sa section ; un slot porté avec son
  module ; la liste des 30 puis 11 ; une méthode n'est pas une valeur.
- **le proxy** (3) : refus des 33 slots avant `setApiInstance` ; refus du second ; le client
  répond comme le commun là où il ne diffère pas.
- **les refus** (1) : 11 codes, tous distincts, chacun ouvrant son propre message.

Le test qui compte pour le brief — « chaque classe du Java a son entrée » — est ici **dans le
rapport** (§5) pour les 24 initialiseurs, et **dans la table** pour les deux classes de
`apiimp/` : aucun des deux n'est laissé sans ligne.

## 7. Le compte de lignes, et ce que coûterait la cible

**1 346 lignes de Rust** (399 + 70 + 101 + 333 + 443), contre 400 à 650 demandées. Le détail :

| Poste | Lignes | Ce que la cible obligerait à retirer |
| --- | ---: | --- |
| 32 tests | 443 | descendre à 25 ≈ −95, en perdant sept règles du §6 |
| `api.rs` hors tests | 399 | les 11 refus avec leur message (110) sont la moitié de la valeur ; −40 possible en doc seulement |
| `slot.rs` | 333 | les 52 lignes de données citées (33 slots + 19 registres) sont la règle 3 du brief ; les `match` exhaustifs de `name`/`registry_path` (61) sont un contrôle de complétude que le compilateur vérifie et qu'une table de chaînes ne donne pas |
| `registries.rs` | 101 | déjà un fichier de données nu |
| `mod.rs` | 70 | la question et les trois ordres |

Une version à 650 lignes existe : elle supprime les `match` typés (61), les 32 tests ramenés à
25 (−95), et surtout les citations par ligne (`−52`) — c'est-à-dire précisément les deux
choses que le brief exige par ailleurs. Je n'ai pas fait ce choix sans le dire.

## 8. Ce qui n'est pas vérifié ici

- **Compilation** : le module est compilé et testé seul contre HEAD par
  `ssh deb /home/zaccou/bin/module-check api_impl` (verrou partagé). La première passe a rendu
  un seul défaut, `mod_api::IdentifierError` inexistant (corrigé : M-5), et ce qu'elle a rendu
  est reporté ici, pas deviné.
- `ModRecipeTypesInitializer`, encore marqué **à trancher** (§5) : hors de
  `src/research/`, je n'ai pas trouvé de citation de lui dans `src/`.
- `IForgeRegistry` et l'enregistrement à l'exécution : M-4. Un mod tiers ne peut pas ajouter
  d'entrée à un registre du port, et ce n'est pas contournable en l'état du SDK.
- `IdentifierError` n'est pas exporté par le SDK (M-5) : le refus `bad_registry_name` porte le
  message de l'erreur, pas son type.
