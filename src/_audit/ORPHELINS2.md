# ORPHELINS2 — `job_views` et `path_results` : un verdict chacun, avec preuve

Audit daté du **13/12/2026**, base mesurée `a2d537c2`. Ticket T-0380.
Aucun code touché, aucune compilation : mesures et lectures seules, même
méthode que `src/_audit/ORPHELINS.md` (T-0310, base `27541d2e`) — ce fichier
tranche les deux modules que cette page laissait « à trier » (section
« Modules morts que la mesure rate », lignes `job_views` et `path_results`).

## Méthode, et ce qui n'a pas pu être mesuré ici

- **Taille re-mesurée** par comptage des fichiers `.rs` du dossier, tests en
  `#[test]` : `job_views` **1924 lignes / 42 tests** (6 fichiers),
  `path_results` **1463 lignes / 33 tests** (5 fichiers). Le ticket annonce
  1930 / 1468 : écart de **+6 / +5 lignes**, signalé, pas recopié — les
  totaux ci-dessus sont ceux que comptent aussi les `RAPPORT.md` des deux
  modules (`src/job_views/RAPPORT.md`, tableau des fichiers ;
  `src/path_results/RAPPORT.md`, tableau idem).
- **« Zéro appel »** : occurrence du mot entier du module hors de son dossier
  sur tout `src/**/*.rs`, chaque occurrence classée. Sur cette base il reste
  exactement la déclaration `pub mod` (`src/lib.rs:154` pour `job_views`,
  `src/lib.rs:177` pour `path_results`) — les commentaires que la mesure du
  12/12 voyait encore (`src/manager_views/api.rs:391`,
  `src/pathfinding_api/…`) ont disparu avec leurs modules voisins, déjà
  retirés. **0 appel réel pour les deux**, confirmé aussi par les symboles
  qualifiés : `StructureView`, `TownHallView`, `DataStoreView`,
  `JOB_VIEW_ROWS`, `TreeFound`, `WaterFound` font 0 occurrence hors dossier.
- **Java** lu dans `/workspace/minecolonies-src/src/main/java/com/minecolonies/`
  (lecture seule) : plus grosse classe du paquet source mesurée en lignes,
  consommateur cherché par nom de classe sur tout l'arbre Java.
- **SDK non re-vérifié dans ce conteneur** : `.horizon` est un lien vers un
  chemin absent ici (`ls .horizon/sdk` échoue), comme déjà signalé par
  ORPHELINS.md. Les absences d'API ci-dessous sont celles des `MANQUANT.md`
  des modules — épinglage SDK `4dc6455d` cité par
  `src/path_results/MANQUANT.md:8` et confirmé par `Cargo.toml:20` — croisées
  avec les imports réels des modules dans le port. Ce qui n'a pu être
  re-grepé dans le SDK est dit comme tel.

## Le tableau — deux modules, un verdict chacun

| module | lignes / tests (`src/lib.rs`) | verdict | preuve décisive (`fichier:ligne`) |
| --- | --- | --- | --- |
| `job_views` | 1924 / 42 (`src/lib.rs:154`) | `bloque par l API` (couche cliente) | `src/job_views/MANQUANT.md:21` §1, `:79` §4, `:110` §5 |
| `path_results` | 1463 / 33 (`src/lib.rs:177`) | `portable maintenant`, sans consommateur vivant | `src/path_results/MANQUANT.md:16` (« un seul des quatre points »), `src/path_results/summary.rs:169` |

Compte : `portable maintenant` **1**, `bloque par l API` **1**.
Aucun des deux n'est `mort par construction` : les deux sont des projections
pures sur des types du port déjà vivants, sans import SDK (détail ci-dessous).

## 1. `job_views` — 1924 lignes, 42 tests — `bloque par l API`

- **Ce qu'il porte** : les vues en lecture d'un métier, des bâtiments
  enregistrés d'une colonie et de son hôtel de ville — `JobView`,
  `StructureView` (projection `&Registry`), `TownHallView`,
  `DataStoreView` (`src/job_views/mod.rs:1`, `:54`).
- **Paquet Java** : `core/colony/jobs/views/` (3 fichiers, 211 lignes :
  `DefaultJobView.java:17`, 93 lignes ; `CrafterJobView`, `DmanJobView`,
  59) + `core/colony/managers/views/RegisteredStructureManagerView.java:25`
  (164 lignes, **plus grosse classe du paquet source**) + interfaces
  `IJobView` (42), `IRegisteredStructureManagerView` (37), `ITownHallView`
  (31), `ITownHall` (22), `IBuildingDeliveryman` (10) — total mesuré par le
  module : 517 lignes (`src/job_views/mod.rs:4`).
- **Consommateur Java absent du port** — le plus gros par nom :
  `core/colony/ColonyView.java` (**1397 lignes**) construit et expose la vue
  de structures cliente (`:235`
  `new RegisteredStructureManagerView(this)`, `:1387` `getClientBuildingManager`) ;
  `core/colony/CitizenDataView.java` (674 lignes) tient l'`IJobView`
  (`:80`, rendu par `getJobView()` `:440`) ; `ModJobsInitializer.java`
  (347 lignes) enregistre les 51 producteurs de vues de métier
  (`setJobViewProducer`, ex. `:30` `DefaultJobView::new`, `:54`
  `CrafterJobView::new`) ; `StandardRequests.java` (860 lignes) lit la file
  du magasin à travers la vue (`:839` `instanceof CrafterJobView`, `:841`
  `getDataStore().getQueue()`).
- **Sous un autre nom dans le port** : non, malgré les homonymes —
  `moduleviews::tasks::JobView` (`src/moduleviews/tasks.rs:69`, citoyen +
  classe + file) est un autre type, dont `gather` (`:105`) fait lui-même
  **0 appel hors `moduleviews`** (mesuré) ; la carte générique de vues
  citoyennes `manager_01::views::Views<T>` (`src/manager_01/views.rs:118`)
  fait **0 occurrence qualifiée hors `manager_01`** (mesuré). Les lectures
  du port sur les mêmes données passent par les types sources directs
  (`crate::jobs::Job`, `crate::manager_05::registry::Registry`,
  `crate::manager_07::datastores::Book` — `src/job_views/mod.rs:54`),
  jamais par ce module.
- **`MANQUANT.md` contre le SDK** (154 lignes, 7 sections ; relu contre les
  imports du module, SDK non re-vérifié dans ce conteneur) :
  - §1 (`src/job_views/MANQUANT.md:21`) : les handlers qui alimentent la
    copie cliente (`handleColonyBuildingViewMessage`…) ne sont pas portés —
    le port n'a qu'un côté, `Registry` est la vérité et la vue l'emprunte
    (`:25` « elle lit, elle ne patche pas »). Il faudrait un `StructureCache`
    possédé et « la moitié cliente du mod, qui n'existe pas encore » (`:29`).
  - §4 (`:79`) : aucun codec `FriendlyByteBuf` — les six classes Java
    désérialisent (`:72`), le port n'a pas de tampon de paquet et les vues
    réseau portent des octets opaques : `pub colony_data: Vec<u8>`
    (`src/network/views.rs:131`), `pub building_data: Vec<u8>` (`:161`),
    « the port carries the payload as **bytes** » (`src/network/views.rs:32`).
  - §5 (`:110`) : seul vrai trou SDK nommé — « le SDK n'a ni carte ni
    `ItemStack` d'inventaire de bâtiment » pour `getMapDataList` de la
    classe concrète `BuildingTownHall.View`, hors interface.
  - §3 (`:60`) : le type d'un magasin de requêtes n'est pas vérifiable
    (`Store` opaque dans `manager_07`) ; §7 (`:145`) : `openGui`, `getWindow`,
    `deserialize` et les `getOpenRequests*` demandent client et vue de
    requêtes, absents. Le module n'importe que des types internes
    (`src/job_views/job.rs:42`, `src/job_views/structure.rs:64`) : aucune
    entrée SDK n'est utilisée, trois couches manquent avant le consommateur.
- **Verdict** : `bloque par l API`, au sens précis d'une **couche cliente
  absente** (cache possédé §1 + codec §4 + fenêtre §7, plus le trou SDK §5).
  Pas `mort par construction` : les lectures pures sur `Job`/`Registry`/
  `Book`/`Token`/`Events` sont écrites et testées, seul leur consommateur
  Java — la copie cliente de `ColonyView`/`CitizenDataView` — n'a pas
  d'équivalent vivant dans le port. **Aucun consommateur vivant**, donc
  même les lectures ne sont branchées nulle part aujourd'hui.
- **Plus petit raccordement** (ticket suivant, pas celui-ci) : porter le
  `StructureCache` du §1 et le codec du §4 sur les payloads opaques de
  `network::views`, puis brancher `StructureView`/`JobView` sur cette copie
  — ou décider explicitement de garder des lectures serveur sans équivalent
  Java. Non chiffrable avant ce choix.

## 2. `path_results` — 1463 lignes, 33 tests — `portable maintenant`

- **Ce qu'il porte** : le résultat fini d'une recherche de chemin —
  `Outcome` (trouvé / partiel / impossible et sa raison), `Summary` (longueur,
  prochain nœud, arrivée, pont vers `navigation::Calculated`) et les
  payloads `TreeFound`/`WaterFound` (`src/path_results/mod.rs:8`).
- **Paquet Java** : `core/entity/pathfinding/pathresults/` (3 fichiers,
  422 lignes) ; plus grosse classe `PathResult.java:24` (**377 lignes**) ;
  `TreePathResult.java:8` (14), `WaterPathResult.java:10` (31).
- **Consommateur Java absent du port** — le plus gros par nom :
  `core/entity/pathfinding/pathjobs/AbstractPathJob.java` (**1976 lignes**)
  possède le résultat (`:97` `protected final PathResult result`, reçu au
  constructeur `:181`) ; `MinecoloniesAdvancedPathNavigate.java` (1387
  lignes) le tient et le rend (`:61`, `:163`, arbre `:1169`) ;
  `EntityAIWorkFisherman.java` (733 lignes) tient le `WaterPathResult`
  (`:141`, `:389`). Au total, `PathResult` est cité dans 34 fichiers Java
  hors paquet source (mesuré).
- **Sous un autre nom dans le port** : les pièces voisines vivent déjà, et
  ce module s'y accorde sans les recopier — la machine à états
  `entity_pathfinding::Progress` (`src/path_results/outcome.rs:52`,
  `Outcome::progress` `:292`), le chemin `pathfinding::Path`, le curseur
  `navigation::Follower` et les nombres `navigation::Calculated`
  (`src/path_results/summary.rs:33`), l'état de mare
  `util_api::pond::PondState` (`src/path_results/mod.rs:21`). Les
  homonymes `Outcome`/`Summary` hors dossier sont d'autres modules'
  types : aucune occurrence qualifiée `path_results::` hors dossier
  (mesuré).
- **`MANQUANT.md` contre le SDK** (141 lignes, 4 sections ; épinglage
  `4dc6455d` en tête `:8`, confirmé `Cargo.toml:20`) : le module
  « n'importe pas `mod_api` du tout » (`:9`) et « **No host call anywhere** »
  (`src/path_results/mod.rs:63`). Sur les quatre points, « **un seul …
  est un vrai trou du SDK** » (`:16`) :
  - §1 (`:32`) : ni `Future`, ni executor, ni thread dans le SDK — trou
    **structurel** (mod wasm), mais refusé par design : la recherche tourne
    chez l'appelant et `Progress::computing()` tient lieu d'état en cours
    (`src/path_results/mod.rs:39`), donc ce trou ne bloque pas le module
    tel qu'écrit.
  - §2 (`:63`) : le SDK offre tout pour les watchers de debug
    (`player(uuid)`, `player_tell`) — « Ce n'est **pas** un trou du SDK » ;
    il manque le buffer de nœuds (`pathfinding`) et la commande, internes.
  - §3 (`:101`) : `canBeStuck` sans entité implémenteuse du port.
  - §4 (`:131`) : la destination demandée est déjà
    `navigation::Admission::safe_destination()`, pas une absence SDK.
- **Verdict** : `portable maintenant` — **sans consommateur vivant**, et ce
  ticket ne câble rien. Le pont prévu existe (`Summary::to_calculated`,
  `src/path_results/summary.rs:169`, vers
  `navigation::Admission::after_calculation`, `src/navigation/admit.rs:411`),
  mais mesuré : `after_calculation` n'a **aucun appelant de production**
  (16 occurrences, toutes dans des tests `admit.rs` et `path_results`) et
  le producteur naturel `entity_pathfinding::proxy_walk::plan_through`
  (`src/entity_pathfinding/proxy_walk/mod.rs:925`, appel `plan_with` `:946`)
  n'a lui-même aucun appelant hors documentation
  (`src/pathfinding_proxy/mod.rs:47`, module sans appelant d'après
  ORPHELINS.md). Câbler `path_results` seul dans un consommateur test-only
  serait un faux câblage : le ticket suivant branche la chaîne entière
  (producteur de chemin → `Outcome`/`Summary` → `Calculated` →
  `after_calculation`).
- **Plus petit raccordement** (ticket suivant) : au site qui appellera
  `plan_through`, envelopper le `Route`/`Path` fini dans `Outcome`/
  `Summary` et nourrir `Admission::after_calculation` par
  `Summary::to_calculated()` — aucun ajout SDK requis (§§2–4 du MANQUANT
  sont internes ou déjà portés).

## Ce que le ticket suivant doit câbler, dans cet ordre

1. **`path_results` d'abord** : c'est le seul des deux sans trou SDK
   bloquant pour son périmètre écrit. Le ticket câble producteur et
   consommateur ensemble (`plan_through` `src/entity_pathfinding/proxy_walk/mod.rs:925`
   → `Outcome::progress` `src/path_results/outcome.rs:292` et
   `Summary::to_calculated` `src/path_results/summary.rs:169` →
   `after_calculation` `src/navigation/admit.rs:411`), faute de quoi le
   module reste un pont entre deux modules test-only.
2. **`job_views` ensuite, et seulement avec la couche cliente** : cache
   possédé + codec (§§1/4 du MANQUANT du module) sur les payloads opaques
   de `src/network/views.rs:131`, `:161`. Brancher les lectures pures sur
   le seul registre serveur serait un raccordement sans équivalent Java —
   à écrire comme décision, pas comme câblage.
