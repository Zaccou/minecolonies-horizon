# Rapport — `src/job_views`

Les vues : **ce qu'une fenêtre, une commande ou un journal a le droit de lire** sur un
métier, sur les bâtiments enregistrés d'une colonie, et sur son hôtel de ville — et ce
que chaque vue **refuse** de montrer, avec un nom.

Source Java, mesurée fichier par fichier :

| Fichier Java | Lignes | Ce qu'il porte |
| --- | --- | --- |
| `core/colony/jobs/views/DefaultJobView.java` | 93 | la vue de métier de base |
| `core/colony/jobs/views/CrafterJobView.java` | 59 | + le token du magasin de requêtes |
| `core/colony/jobs/views/DmanJobView.java` | 59 | idem, type de magasin différent |
| `api/colony/jobs/IJobView.java` | 42 | l'interface des trois |
| `core/colony/managers/views/RegisteredStructureManagerView.java` | 164 | les bâtiments côté client |
| `api/colony/managers/interfaces/views/IRegisteredStructureManagerView.java` | 37 | son interface |
| `api/colony/buildings/workerbuildings/ITownHallView.java` | 31 | les trois lecteurs de l'hôtel de ville |
| `api/colony/buildings/workerbuildings/ITownHall.java` | 22 | les deux écrivains serveur |
| `api/colony/buildings/workerbuildings/IBuildingDeliveryman.java` | 10 | le marqueur du livreur |
| **total** | **517** | **4 classes (375) + 5 interfaces (142)** |

## Les fichiers

| Fichier | Lignes | dont code | dont tests | dont doc | Tests | Question |
| --- | --- | --- | --- | --- | --- | --- |
| `mod.rs` | 166 | 16 | 70 | 80 | 4 | le module, ses renvois, et les compteurs de bout en bout |
| `job.rs` | 248 | 85 | 80 | 83 | 7 | `DefaultJobView` : l'entrée, le nom, les requêtes asynchrones |
| `kind.rs` | 290 | 166 | 76 | 48 | 6 | quelle des trois classes chaque métier reçoit (50 lignes de table) |
| `datastore.rs` | 324 | 139 | 100 | 85 | 7 | `CrafterJobView` + `DmanJobView`, un seul type, deux constantes |
| `structure.rs` | 443 | 177 | 151 | 115 | 8 | `RegisteredStructureManagerView` sur le registre du serveur |
| `buildings.rs` | 453 | 174 | 155 | 124 | 10 | `ITownHallView`, le journal de permissions, le marqueur livreur |
| **total** | **1 924** | **757** | **632** | **535** | **42** | |
| `MANQUANT.md` | — | — | — | — | — | ce que la tranche ne peut pas faire, avec les lignes |

**89 citations `fichier.java:ligne` sur 22 fichiers Java distincts.** Aucun `unwrap()`,
aucun `expect()`, aucun `panic!` hors des tests. Aucune API inventée : ce qui manque est
dans `MANQUANT.md`.

## État : 42 tests verts

```
test result: ok. 42 passed; 0 failed; 0 ignored; 0 measured; 7423 filtered out
```

Mesuré sur une **copie isolée** : l'arbre `HEAD` du dépôt + ce seul module
(`/home/zaccou/jv-check`, `cargo test -j 2 job_views` sous le verrou `flock`), parce que
l'arbre de travail ne compile pas — `src/api_impl/` et `src/colony_modules/`, écrits par
d'autres agents au même moment, ont trois erreurs (`mod_api::IdentifierError`,
`colony_modules/container.rs:291`). **Aucune erreur ni aucun avertissement ne cite
`src/job_views/`.** Copie supprimée après la mesure.

**Sur le budget de lignes.** Le brief vise 500–750 lignes. La colonne **code** en fait
**757**, à la borne haute. Le total est à 1 924 parce que 42 tests et les tables
d'accesseurs demandées pèsent 1 167 lignes à elles deux ; la tranche sœur
`workorders_view` est à 1 771 lignes pour 32 tests, donc la densité est la même. Je
préfère l'annoncer que rogner les tests ou les sources.

## Ce qui est couvert

### `DefaultJobView` → `job::JobView`

| Accesseur | Réponse | Java |
| --- | --- | --- |
| `entry()` | l'entrée du registre | `getEntry` `:62-66` |
| `name()` | la **clé** de traduction, `com.minecolonies.job.builder` | `getName` `:56-60` |
| `async_requests()` | les tokens dont le métier n'attend rien | `getAsyncRequests` `:82-86` |
| `colony()` | l'id de colonie (la méthode Java est `protected`) | `getColonyView` `:72-75` |
| `citizen()` | **rien**, refus nommé | l'argument est jeté `:39-42` |
| `set_entry()` | une entrée sur cette copie | `setEntry` `:88-92` |
| `decode()` | construit la vue d'un coup | `deserialize` `:44-54` |

Trois faits que la source dit et que le brief ne dit pas :

1. **La vue ne sait pas de quel colon il s'agit.** Le constructeur reçoit un
   `ICitizenDataView` et ne garde que la colonie (`:39-42`). Ce n'est donc pas un
   `Option` manquant : la réponse n'existe pas, même en Java. `citizen()` rend
   `Refusal::NoCitizen`.
2. **`getName` rend la clé, pas le texte.** Un écran qui afficherait
   `Job::display()` montrerait de l'anglais à un joueur français.
3. **`entry` est `null` jusqu'à `deserialize`** (champ non initialisé `:32`,
   constructeur muet `:39-42`, déréférencement `:59`) : une vue lue avant son paquet
   lève une `NullPointerException`. Le port n'a pas de `null` : l'entrée est un
   argument de constructeur, et l'état qui plante n'existe pas. Ce qui est refusé par
   nom, c'est une **clé** qui ne nomme aucun métier (`Refusal::UnknownEntry`), ce que
   Java ne voit jamais puisque son fil porte un **indice** de registre (`:53`).

### `CrafterJobView` / `DmanJobView` → `datastore::DataStoreView`

Les deux classes Java sont **la même classe deux fois** : le diff tient en trois
lignes (le type du champ, le type de retour, la constante `TypeConstants`). Le port
garde **une** valeur avec un `DataStoreKind`, et les deux constructeurs
(`crafter`, `deliveryman`) vérifient la classe que l'initialiseur donne au métier.

`getDataStore` est une expression en Java (`:45-48`) et trois lectures dans le port,
chacune pouvant échouer : la colonie, le livre de magasins, le token. Java **crée un
magasin vide** quand le token est inconnu (`StandardDataStoreManager.java:48-54`) ; le
port refuse `UnknownStore`, parce qu'un magasin vide lu comme « le crafter n'a rien en
attente » est un mensonge qu'une fenêtre imprimerait.

### `RegisteredStructureManagerView` → `structure::StructureView`

| Accesseur | Réponse | Java |
| --- | --- | --- |
| `town_hall()` | le premier hôtel de ville, ou refus | `getTownHall` `:64-69` |
| `has_town_hall()` | le créneau est-il rempli | `:130-134` |
| `has_warehouse()` | un entrepôt a-t-il **jamais** été vu | `:142-146`, champ `:30` |
| `buildings()` | tous les bâtiments enregistrés | `getBuildings` `:148-153` |
| `get(at)` | un bâtiment, ou `NotRegistered` | `ICommonRegisteredStructureManager.java:48-51` |
| `get_as(at, kind)` | un bâtiment **d'un type** | `:75-86` |
| `first_matching(pred)` | le premier accepté | `:187-198` |
| `best_building(at, kind, loaded)` | le plus proche construit, ou refus | `:133-153` |
| `has_building(kind, level, single)` | une cabane au niveau, ou la somme | `:207-233` |
| `extensions()` / `extensions_matching()` | les champs et plantations | `:121-128` |
| `colony()` | la colonie de construction | `getColony` `:136-140` |

**Deux règles qu'un port propre perdrait, et que celui-ci garde :**

1. **`hasWarehouse` est un verrou, pas un fait.** Le champ passe à `true` quand une vue
   d'entrepôt arrive (`:104-107`) et n'est **jamais** remis à `false` : ni par
   `handleColonyViewRemoveBuildingMessage` (`:73-81`, qui ne vide que le créneau de
   l'hôtel de ville), ni par `deserializeFromView` (`:156-163`). Une session qui a vu
   un entrepôt puis l'a vu démoli répond encore `true`. Le port **capture** le drapeau
   à la construction (ce n'est pas une lecture à chaque appel), et il dit ce que la
   capture ne peut pas reproduire : la vue emprunte `&Registry`, donc le compilateur
   interdit d'observer la fenêtre périmée — un registre ne peut pas perdre son entrepôt
   pendant qu'une vue qui l'a vu est vivante. `Registry::warehouses()` reste la vérité
   qu'un appelant demande.
2. **Une nouvelle souscription garde les extensions.** `deserializeFromView` vide
   `townHall` et `buildings` (`:158-162`) et **ne touche pas** `fields` (`:47`) : un
   client qui change de colonie garde les champs de la précédente jusqu'au message
   suivant. Une vue bâtie sur le registre n'a pas cet historique ; le port le dit au
   lieu de le reproduire.

### `ITownHallView` → `buildings::TownHallView`

| Accesseur | Réponse | Java |
| --- | --- | --- |
| `permission_events()` | une **copie**, du plus ancien au plus récent | `:16`, `:290-293` |
| `colony_events()` | les événements, **du plus récent au plus ancien** | `:23`, `:294-300`, `:270` |
| `can_player_use_tp()` | le booléen que le serveur a envoyé | `:30`, `:304-307` |
| `add_permission_event()` | **rien** : refus nommé | `ITownHall.java:15` |
| `remove_permission_events()` | **rien** : refus nommé | `ITownHall.java:21` |

Quatre faits de la source :

1. **Les événements de colonie sont inversés côté client** :
   `Collections.reverse(tempEvents)` (`BuildingTownHall.java:270`), donc la fenêtre
   liste du plus récent au plus ancien. `colony_events()` rend cet ordre, pas celui de
   l'anneau.
2. **Le journal de permissions est une copie, les événements de colonie non** : le
   premier construit une `LinkedList` à chaque appel (`:292`), le second rend un
   `ImmutableList` (`:300`). Le port copie les deux.
3. **`canPlayerUseTP` est une config serveur recopiée dans chaque hôtel de ville**
   (`:157`) : deux hôtels de ville de deux colonies répondent toujours pareil.
4. **`IBuildingDeliveryman` est un marqueur sans méthode** (`:8-10`) porté par la
   seule hutte du livreur (`BuildingDeliveryman.java:22`) — l'entrepôt emploie des
   livreurs et **ne le porte pas** (`BuildingModules.java:390-392`).

Le journal lui-même (`PermissionLog`) porte les deux règles de `ITownHall` : doublon
refusé, plafond de cent avec éviction du plus ancien, et `markDirty` **seulement si
quelque chose a été écrit** (`BuildingTownHall.java:114-135`). Le compteur `writes()`
est ce `markDirty`, le même dispositif que `manager_05/registry.rs`.

## Les refus, nommés

| Vue | Variante | Nom | Ligne Java |
| --- | --- | --- | --- |
| `job` | `UnknownEntry` | `views.job.unknown_entry` | `:53` (indice, pas clé) |
| `job` | `NoCitizen` | `views.job.no_citizen` | `:39-42` |
| `datastore` | `NoToken` | `views.datastore.no_token` | `CrafterJobView.java:19` |
| `datastore` | `TokenTooWide` | `views.datastore.token_too_wide` | port seul (128 → 32 bits) |
| `datastore` | `UnknownStore` | `views.datastore.unknown_store` | `StandardDataStoreManager.java:48-54` |
| `datastore` | `NotACrafterJob` / `NotADeliverymanJob` | `…not_a_crafter_job` / `…not_a_deliveryman_job` | `ModJobsInitializer.java:23-333` |
| `structure` | `NoTownHall` | `views.structure.no_town_hall` | `:64-69` |
| `structure` | `NotRegistered` | `views.structure.not_registered` | `:48-51` |
| `structure` | `WrongKind` | `views.structure.wrong_kind` | `:75-86` |
| `structure` | `NoCandidate` | `views.structure.no_candidate` | `:133-153` |
| `buildings` | `NotATownHall` | `views.townhall.not_a_town_hall` | `BuildingTownHall.java:208` |
| `buildings` | `ViewDoesNotWrite` | `views.townhall.view_does_not_write` | `ITownHall.java:15`, `:21` |
| `kind` | `MissingView` | `views.kind.missing_row` | port seul (table incomplète) |

## Les chiffres du brief, vérifiés

| Affirmation du brief | Mesure | Verdict |
| --- | --- | --- |
| `jobs/views/` = 211 lignes | 93 + 59 + 59 = **211** | ✅ |
| quatre classes, dont `AbstractJobView` | 3 fichiers ; **`AbstractJobView` n'existe pas** | ❌ — `DefaultJobView` est la base (`:17`) |
| les trois interfaces de `workerbuildings/` = 105 lignes | 31 + 22 + 10 = **63** | ❌ |
| `RegisteredStructureManagerView` = 164 | **164** | ✅ |
| « objets en lecture seule » | `IJobView.setEntry` et quatre méthodes du gestionnaire écrivent | ❌ — mais elles n'écrivent que la **copie** du client |
| une vue de gestionnaire ne voit que les structures enregistrées | vrai : elle lit sa map (`:41`, `:150-153`) | ✅ |
| une vue de métier ne donne pas le colon | vrai, et pour une raison plus forte : elle ne l'a pas | ✅ |

## Ce qui n'est pas couvert

`MANQUANT.md` : les trois handlers du gestionnaire, le type de magasin non vérifiable,
le codec `FriendlyByteBuf` des six classes, le `mapDataList` de l'hôtel de ville, et le
tirage aléatoire de `getRandomBuilding`. Chaque entrée dit ce que je voulais faire, la
ligne Java et le coût.

**Aucune compilation lancée à la main** : la vérification passe par le wrapper du dépôt
(`~/bin/port-check`), qui tient le verrou global, et par une copie isolée de `HEAD` sous
le même verrou. Aucun `cargo` n'a tourné hors de ce verrou.
