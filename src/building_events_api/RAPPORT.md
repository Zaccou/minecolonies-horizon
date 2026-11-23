# Événements de bâtiment : le contrat (poste `building_events_api`)

**État : VERT.** `~/bin/module-check building_events_api` (l'outil d'isolation du contrôle : `lib.rs`
restauré à `HEAD`, seul ce module déclaré, verrou partagé avec `port-check`) rend
`test result: ok. 38 passed; 0 failed` puis `module-check: VERT (building_events_api)`.

Le rouge transmis à la session précédente (`java_name` sur `manager_04::events::Kind`, `tests.rs:84`)
était **déjà corrigé sur le disque** quand ce poste a repris le module — l'import prenait le `Kind` de
l'anneau au lieu de celui des quatre descriptions. Le détail, la mesure et les lignes Java qui
tranchent sont en §9 et §10.

Sources Java : `core/colony/eventhooks/buildingEvents/` — **433 lignes** en 5 fichiers, plus
`AbstractEvent.java` (86) dont ils héritent —, les **3** classes de
`api/eventbus/events/colony/buildings/` qui parlent d'une hutte, leurs deux ancêtres, les
interfaces qu'elles implémentent, et les **3** endroits qui les écrivent :
`AbstractEntityAIStructureWithWorkOrder.java:398-461`,
`RegisteredStructureManager.java:615` et `:680`.

Ce module ne réécrit rien de ce qui existe. Il répond à quatre questions qu'aucun module voisin ne
posait, et il **appelle** les réponses déjà portées au lieu de les recopier :

| Réponse | Déjà portée dans | Ce module ajoute |
| --- | --- | --- |
| les 4 chemins de registre, les 4 noms d'affichage, « quel ordre fait quelle description » | `crate::manager_04::building_events::Kind` | `Classe::kind` |
| les 20 classes du bus, leur paquet, leur famille | `crate::events::topic::Topic` | `Classe::topic` |
| la livraison : classe **exacte**, ordre d'inscription, échecs isolés | `crate::events::bus` | qui est concerné, et par quoi |
| les 6 écritures d'une complétion et ses 5 refus | `crate::manager_04::building_events::complete` | l'ordre comme `Flow` interrogeable |

Deux tables qui doivent dire la même chose sont deux tables qu'un test peut comparer : `tests.rs`
compare, classe par classe, `Classe::simple_name`/`java_class` à `Topic` et
`Classe::event_type_id` à `Kind::path`.

---

## 1. La prémisse du poste, et la moitié qui est fausse

Le poste décrit **un** « événement de bâtiment » qui porterait bâtiment, colonie, niveau et position.
Le Java en a **deux**, et chacun n'en porte que la moitié :

| | description (`Layer::Log`) | événement posté (`Layer::Bus`) |
| --- | --- | --- |
| paquet | `core/colony/eventhooks/buildingEvents/` | `api/eventbus/events/colony/buildings/` |
| classes | 4 | 3 |
| colonie | **non** — implicite, c'est la liste de la colonie qui la contient | oui, `AbstractColonyModEvent.java:16` |
| bâtiment | **non** — une copie de position | oui, l'`IBuilding` vivant |
| position | son champ `eventPos` | `building.getID()`, une recherche |
| niveau | **oui**, un `int` | **non** — se lit sur le relevé |
| nom | oui, la clé de traduction de l'ordre | **non** |
| jour | oui, estampillé à l'ajout | **non** |
| sauvegardé | oui | non, disparu quand `post` rend la main |
| qui l'entend | **personne** | chaque abonné de sa classe exacte |
| annulable | sans objet | **non**, et aucun événement du mod ne l'est |

Conséquence directe : « ce qu'un auditeur peut annuler » n'a pas une réponse mais deux. Sur les
quatre descriptions, **il n'y a pas d'auditeur** : elles ne sont jamais postées, seulement ajoutées à
un anneau sauvegardé (`EventDescriptionManager.java:53-69`). Sur les trois autres, il y en a un, et il
ne peut rien refuser. Le port garde cette séparation au lieu de la lisser.

## 2. Le registre : chaque classe du Java, et où elle est traitée

Chaque ligne dit où la classe est traitée, ou pourquoi elle n'a pas d'entrée. Un test lit ce fichier
(`include_str!`) et échoue si un nom disparaît.

| Classe Java | Lignes | Entrée dans le port | Sinon, pourquoi |
| --- | --- | --- | --- |
| `BuildingBuiltEvent` | 76 | `Classe::Built` | — |
| `BuildingUpgradedEvent` | 77 | `Classe::Upgraded` | — |
| `BuildingRepairedEvent` | 78 | `Classe::Repaired` | — |
| `BuildingDeconstructedEvent` | 78 | `Classe::Deconstructed` | — |
| `AbstractBuildingEvent` | 124 | `Champ::Position`, `::BuildingName`, `::Level` (`AbstractBuildingEvent.java:19-21`) | pas d'entrée-propre : il ne porte aucun événement, il porte **les trois champs** que les quatre partagent |
| `AbstractEvent` | 86 | `Champ::Day`, `::Summary` (`AbstractEvent.java:14-15`) | idem : les deux champs du parent, pas un type d'événement |
| `IBuildingEventDescription` | 41 | `Champ` (les cinq champs d'une description) | interface : son `toDisplayString` est déjà dans `manager_04::building_events::message` |
| `IColonyEventDescription` | 93 | `Champ::Day`, `Champ::Position`, `event_type_id` | interface du contrat de sauvegarde ; la sérialisation est dans `manager_04::building_events::nbt` |
| `BuildingAddedModEvent` | 19 | `Classe::Added` | — |
| `BuildingConstructionModEvent` | 37 | `Classe::Construction` + `Champ::WorkOrder` | — |
| `BuildingRemovedModEvent` | 19 | `Classe::Removed` | — |
| `AbstractBuildingModEvent` | 36 | `Champ::Building` (`:14`) | pas d'entrée-propre : sa seule contribution est le champ que les trois partagent ; sa famille est déjà `Topic::family` |
| `AbstractColonyModEvent` | 36 | `Champ::Colony` (`:16`) | idem : un champ et une famille, déjà dans `events::topic::Family` |
| `AbstractModEvent` | 30 | `Champ::EventId` (`:15`) | idem ; l'identité `UUID` est portée par `events::payload::EventId` |
| `IModEvent` | 16 | `events::topic::Topic` (existant) | interface d'une méthode déjà portée ; rien à ajouter ici |
| `EventBus` | 36 | `auditeur::HANDLER_RETURNS_NOTHING` | son contrat est mesuré là où il compte : `apply` rend `void` |
| `DefaultEventBus` | 52 | `auditeur::{POST_RETURNS_NOTHING, HANDLER_ORDER, EXCEPTIONS_ARE_ISOLATED}` | 51 lignes déjà reproduites règle par règle dans `events::bus` |
| `EventDescriptionManager` | 150 | `ordre::Moment::DescriptionWritten` + `manager_04::events` | l'anneau, le plafond de 100 et l'estampillage du jour sont déjà portés ; ici on ne dit que **quand** il est appelé |

**7 classes concrètes** ont une entrée : les 4 descriptions et les 3 événements postés. Les 11 autres
sont des parents, des interfaces ou le bus — aucun n'est un événement, et chacun est malgré tout cité
avec la ligne exacte qui justifie sa place.

## 3. Ce que chaque classe porte

| | `Champ` | Ligne |
| --- | --- | --- |
| description (les 4) | `Position`, `BuildingName`, `Level`, `Day`, `Summary` | `AbstractBuildingEvent.java:19-21`, `AbstractEvent.java:14-15` |
| `BuildingAddedModEvent` | `EventId`, `Colony`, `Building` | `:15`, `:16`, `:14` |
| `BuildingRemovedModEvent` | idem | idem |
| `BuildingConstructionModEvent` | les trois + `WorkOrder` | `BuildingConstructionModEvent.java:14` |

Deux asymétries que le tableau rend visibles et qu'un test tient :

- **la position** est une copie dans une description et une **recherche** dans un événement posté :
  `getEventPos()` n'existe pas sur `BuildingAddedModEvent`, et un auditeur qui le cherche ne compile
  pas. `position_source` répond lequel des deux.
- **le niveau** est un champ dans une description et **absent** des trois postés. `level_source` dit
  d'où vient le nombre, et les quatre réponses sont quatre règles distinctes :

| Classe | Source du niveau | Ligne |
| --- | --- | --- |
| `Built` | constante `1`, écrite au constructeur | `BuildingBuiltEvent.java:36` |
| `Upgraded` | `wo.getTargetLevel()` | `:409` |
| `Repaired` | `wo.getCurrentLevel()` | `:414` |
| `Deconstructed` | `wo.getCurrentLevel()` — le niveau **avant** | `:419`, et le commentaire de `BuildingDeconstructedEvent.java:34` dit « before » quand `BuildingUpgradedEvent.java:33` dit « after » |
| `Added` | le relevé, **après** `upgradeBuildingLevelToSchematicData` | `RegisteredStructureManager.java:573` puis `:615` |
| `Construction` | le relevé, **après** l'écriture du niveau | `:448-449` puis `:456` |
| `Removed` | le relevé, mais **détaché** : la map a été remplacée | `:636` puis `:680` |

## 4. Qui l'écrit, et dans quel ordre

Trois sites, trois flux. Un flux est une liste ordonnée de moments, et chaque moment porte sa ligne.

**Complétion d'un ordre de travail** (`AbstractEntityAIStructureWithWorkOrder.java`) :

| # | Moment | Ligne |
| --- | --- | --- |
| 1 | la phrase au joueur | `:398` |
| 2 | **la description** (une, selon le type d'ordre) | `:404` / `:409` / `:414` / `:419` |
| 3 | l'ordre quitte le gestionnaire | `:424` |
| 4 | le bâtiment est cherché — **seul moment qui peut échouer** | `:428` |
| 5 | le niveau, ou la démolition | `:439-455` |
| 6 | `BuildingConstructionModEvent` | `:456` |

**Ajout** : `BuildingAddedModEvent` est la **dernière** ligne de `addNewBuilding`
(`RegisteredStructureManager.java:615`). **Retrait** : la dernière de `removeBuilding` (`:680`).

Ce que ça donne à un auditeur, et qui est testé :

- à `:456`, le niveau est déjà écrit et l'ordre est déjà parti — un auditeur peut lire le niveau, il
  ne peut pas empêcher l'écriture ;
- à `:680`, la map a été remplacée 44 lignes plus tôt (`:636`) : l'objet reçu est **détaché**, une
  recherche par position ne le trouve plus ;
- **le flux de complétion peut s'arrêter au milieu** : si la recherche de `:428` échoue, la
  description est écrite et le niveau ne l'est jamais. C'est l'asymétrie de Java, et
  `manager_04::building_events::complete` la garde (refus `unknown_building` **après** la description).

## 5. Ce qu'un auditeur peut annuler : rien, mesuré

| Question | Réponse | Preuve |
| --- | --- | --- |
| un événement est-il `@Cancelable` ? | **non**, 0 occurrence dans tout `src/main/java` | `CANCEL_MARKER_COUNT = 0` |
| un handler peut-il refuser ? | non, `EventHandler.apply` rend `void` | `EventBus.java:29-32` |
| `post` rend-il quelque chose ? | non, `void` | `DefaultEventBus.java:30` |
| un handler qui lève arrête-t-il les suivants ? | non, chaque appel est dans son `try`/`catch` | `DefaultEventBus.java:42-50` |
| une priorité existe-t-elle ? | pas sur ce bus, l'ordre est l'inscription | `DefaultEventBus.java:26`, `:40` |

Un auditeur est donc un **observateur**. Ce qu'il peut changer, c'est l'objet vivant qu'on lui tend
(`Effet::MutateTheBuilding`) — et c'est un second écrit, pas un veto : le premier a déjà eu lieu.
Pour `BuildingRemovedModEvent`, même ça ne porte pas, l'objet est sorti de la map.

**Le seul motif ressemblant à un veto, et qui n'en est pas un**, est hors du domaine :
`PlayerEnteringModEvent` porte un drapeau mutable et `Colony.addVisitingPlayer` le lit **après** le
post (`Colony.java:1640-1646`). Aucune des sept classes n'a un tel champ : tous les champs de
`AbstractModEvent` (`:15`), `AbstractColonyModEvent` (`:16`), `AbstractBuildingModEvent` (`:14`) et
`BuildingConstructionModEvent` (`:14`) sont `final`, et `mutable_field` rend `None` pour les sept.

## 6. Les prémisses du poste qui ne tiennent pas

1. **« Les événements de bâtiment » au singulier.** Il y a deux couches, avec deux charges, deux
   durées de vie et deux publics (§1). Un module qui les aurait fusionnées aurait perdu le niveau (que
   seul le journal porte) ou la colonie (que seul le bus porte).
2. **« qui l'emet »** : les quatre descriptions n'ont qu'**un** émetteur, la fin d'un ordre de travail.
   Les trois postés en ont **deux autres** (`RegisteredStructureManager`), qui ne produisent aucune
   description — un bâtiment ajouté ou retiré ne laisse **aucune trace** dans l'anneau de la colonie.
3. **« ce qu'un auditeur peut annuler »** : supposait qu'il y eût de quoi annuler. Il n'y a rien, et
   c'est structurel (§5), pas un oubli du port.
4. Le poste annonce **433 lignes** : c'est exact pour le paquet `buildingEvents/` (124+76+78+78+77).
   `AbstractEvent` en ajoute 86, les trois classes postées 75, et leurs trois ancêtres 102 — soit
   **696 lignes** pour le domaine réel, dont 433 seulement étaient annoncées.

## 7. Les tests : 38

Tous dans `src/building_events_api/tests.rs` ; aucun ailleurs.

| Groupe | Tests | Ce qu'ils tiennent |
| --- | --- | --- |
| classes | 9 | les 7 classes et les 3 flux ; la répartition journal/bus sans recouvrement ; chaque description est son `Kind` avec le même chemin ; chaque posté est son `Topic` avec le même nom binaire ; les 4 chemins font l'aller-retour et 5 non-chemins rendent `None` ; les 3 postés n'ont pas d'identifiant de registre ; les 4 n'ont pas de topic ; `fichier.java:ligne` de déclaration ; le nom binaire est paquet + nom simple ; seul le bus a un public |
| charge | 12 | les 5 champs d'une description et l'égalité des quatre ; pas de colonie, pas de bâtiment vivant, pas d'`eventId` ; les 3 postés n'ont ni niveau, ni position, ni nom, ni jour ; seul `Construction` porte un ordre de travail ; aucun champ en double ; chaque champ nomme sa ligne ; les noms sont les identifiants Java et pas les tags ; position copiée vs cherchée ; le niveau de `Built` est la constante ; `Upgrade` lit la cible, `Repair`/`Deconstructed` le niveau courant ; `Removed` est le seul détaché ; chaque source de niveau nomme sa ligne |
| ordre | 12 | les 6 écritures de la complétion ; la phrase avant l'écriture ; la description avant le départ de l'ordre ; le niveau avant le post ; l'échec de recherche arrête entre les deux ; les deux flux d'un pas finissent par leur post ; les 7 classes tombent dans 3 flux (5/1/1) ; `before`+`after`+1 = la longueur ; un moment d'un autre flux n'est ni avant ni après ; 8 moments nomment leur ligne ; deux refus nommés et l'entrée ; seuls les 3 posts produisent une classe |
| auditeur | 4 | rien des 7 n'est annulable ; le marqueur est mesuré et les trois signatures nommées ; une description n'a aucun effet et un retrait ne peut que poster ; aucun champ mutable |
| registre | 1 | **chaque classe Java du domaine est dans ce rapport** — `include_str!("RAPPORT.md")` |

Le test qui compte, tel que le poste le demandait, est
`every_java_class_of_the_domain_has_an_entry_or_a_line_in_the_report` : il lit ce fichier et échoue si
un des 18 noms du domaine en disparaît. Une classe ne peut donc pas être oubliée en silence.

**Taille, mesurée** (`grep -v '^\s*\(//\|$\)' | wc -l`) : **497 lignes de code** hors tests
(`mod.rs` 19, `classe.rs` 143, `charge.rs` 139, `ordre.rs` 150, `auditeur.rs` 46) — dans la fourchette
400-650 demandée ; `tests.rs` en ajoute 472, testées séparément.

## 8. Ce que je n'ai pas fait

- **Aucune compilation lancée par moi** : l'orchestrateur compile et renvoie les erreurs exactes.
- **Rien écrit hors de `src/building_events_api/`** : ni `lib.rs` (la ligne `pub mod building_events_api;`
  y était déjà, posée par l'orchestrateur), ni `Cargo.toml`, ni `data/`, ni `assets/`, ni le dossier
  d'un autre agent.
- **Aucun `unwrap()`** : le module ne lit aucun fichier et n'a aucune donnée à refuser ; les `expect`
  de `tests.rs` portent sur des scènes qu'il construit lui-même.
- **Aucune API inventée** : `crate::manager_04::building_events::{Kind, Refusal}`,
  `crate::events::topic::Topic` et `crate::building::LEVEL_MIN` sont appelés tels quels. Ce qui manque
  est dans `MANQUANT.md`.
- **Aucun écrivain** : ce module ne poste, ne sauvegarde et ne modifie rien. Écrire une complétion
  reste `manager_04::building_events::complete`, livrer reste `events::bus`.

## 9. Ce que le premier rouge a appris, et sur quelle ligne Java je me suis appuyé

**L'erreur.** `error[E0599]: no method named java_name found for enum manager_04::events::Kind`
(`tests.rs:84`). Une seule, et elle était de moi.

**La cause.** `classe.rs` importait `crate::manager_04::Kind`. Ce nom est le **ré-export** de
`manager_04::events::Kind` (`manager_04/mod.rs`, `pub use events::{… Kind …}`) : c'est le type de
**l'anneau**, neuf variantes (quatre de bâtiment, cinq de citoyen), qui a `path` (`events.rs:129-143`)
et `summary_key` (`:164`) mais **aucun nom d'affichage**. Le type qui porte le nom d'affichage est
`manager_04::building_events::Kind` (`manager_04/building_events/mod.rs:110-119`), quatre variantes,
`java_name` à `:149`. Deux types, deux modules, un nom qui se ressemble.

**Pourquoi l'attente était juste et le code faux — retour au Java.** Le nom d'affichage existe, il est
écrit littéralement dans les quatre classes :

| Ligne Java | Chaîne |
| --- | --- |
| `BuildingBuiltEvent.java:48` | `"Building Built"` |
| `BuildingUpgradedEvent.java:49` | `"Building Upgraded"` |
| `BuildingRepairedEvent.java:50` | `"Building Repaired"` |
| `BuildingDeconstructedEvent.java:50` | `"Building Deconstructed"` |

et le port l'a déjà : `manager_04/building_events/mod.rs:149-156`. L'assertion « une description du
port est son `Kind`, et ce `Kind` porte le nom de Java » est donc correcte ; c'est **l'import** qui
prenait l'autre type. J'ai changé l'import et les quatre variantes (`Kind::Built` et non
`Kind::BuildingBuilt`), pas l'attente — et j'ai écrit le piège en toutes lettres sur `Classe::kind`,
là où il se reposera.

**L'ordre du registre, revérifié au passage.** `Kind::ALL` (`manager_04/building_events/mod.rs:122-127`)
est `Built, Upgraded, Repaired, Deconstructed` : exactement l'ordre des quatre
`DEFERRED_REGISTER.register` de `ModColonyEventDescriptionTypeInitializer.java:32-35`. L'assertion sur
`Classe::LOGGED` n'a pas bougé, et `Classe::kind` rend maintenant le type qui porte les quatre chemins
**et** les quatre noms.

**Ce qui restait non prouvé en §9.** Rien d'autre n'a été touché : les autres appels (`Topic::simple_name`,
`Topic::java_class`, `topic.rs` pour les trois postés, `building::LEVEL_MIN`, les `static [Champ; N]`,
les slices `&'static` de `Flow::before`/`after`) n'étaient pas mis en cause par la sortie du contrôle.
Le passage suivant les a tous déclarés verts, tests compris : §10.

## 10. Le contrôle suivant : la correction était sur le disque avant ce poste

**La prémisse du poste, et la moitié qui est fausse.** Le poste arrive avec le rouge ci-dessus et
l'indice « `fn java_name` existe sur un type de `manager_04::building_events`, PAS sur
`manager_04::events::Kind` ». L'indice est **juste**, mais le rouge est **périmé** : quand ce poste a
ouvert `classe.rs`, l'import était déjà le bon (`classe.rs:25`, `use crate::manager_04::building_events::Kind;`)
et `Classe::kind` rendait déjà ce type. Rien n'a donc été réécrit — un module qui tient ne se
recommence pas.

**Les deux types, mesurés sur le disque** (pas sur la sortie d'un build) :

| Type | Ligne de déclaration | Variantes | Ce qu'il porte | Ce qu'il n'a pas |
| --- | --- | --- | --- | --- |
| `manager_04::events::Kind` — l'anneau | `src/manager_04/events.rs:100` | 9 (4 bâtiment + 5 citoyen) | `path` `:129`, `summary_key` `:164` | **aucun** `java_name` |
| `manager_04::building_events::Kind` — les 4 descriptions | `src/manager_04/building_events/mod.rs:110` | 4 | `path` `:133`, `java_name` `:149`, `ring`, `from_path`, `from_work`, `level` | les 5 citoyennes |

`tests.rs:84` appelle `kind.java_name()` sur le retour de `Classe::kind()`, qui est le second. L'appel
est donc typé, et le test passe.

**Les quatre noms, relus dans le Java par ce poste** (`grep -n 'return "Building'`) :

| Ligne Java | Chaîne |
| --- | --- |
| `BuildingBuiltEvent.java:48` | `"Building Built"` |
| `BuildingUpgradedEvent.java:49` | `"Building Upgraded"` |
| `BuildingRepairedEvent.java:50` | `"Building Repaired"` |
| `BuildingDeconstructedEvent.java:50` | `"Building Deconstructed"` |

C'est bien ce que `manager_04/building_events/mod.rs:149-156` porte, et c'est ce que `Classe::kind`
rend pour les quatre descriptions : l'attente du test est la bonne, la ligne Java la soutient.

**La preuve, et elle est verte.** Contrôle isolé lancé par ce poste avec l'outil du contrôle
lui-même — `ssh deb '/home/zaccou/bin/module-check building_events_api'` :

```
test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 7928 filtered out; finished in 0.00s
module-check: VERT (building_events_api)
```

38 tests, c'est le compte annoncé en §7, et le module **plus ses tests** compilent. Aucun code n'a été
modifié pour obtenir ce vert : seuls ce rapport et `MANQUANT.md` ont été relus.

**Ce qui est rouge dans un build du crate entier, et qui n'est pas de ce module.** `~/bin/port-check`
compile l'arbre de travail avec le `lib.rs` courant, où trois modules d'autres sessions sont déclarés
mais absents de `HEAD` : `research_api/build.rs:58` et `global.rs:43`, `:239` (`module cost is private`),
`navigation/ladder.rs:509` (`expected function, found LadderStep`),
`worldgen_workers/recipe.rs:380-399` (`temporary value dropped while borrowed`) et `:458`
(`no variant Stonemason`). Aucune ligne ne nomme `src/building_events_api/`. Ce sont les modules que
`lib.rs` déclare sans que `HEAD` les connaisse ; la règle 1 du poste interdit d'y toucher, et
`module-check` les écarte en restaurant `lib.rs` à `HEAD` — c'est exactement pour ça que son verdict
est celui qui compte ici.

**Taille, re-mesurée** (`grep -v '^\s*\(//\|$\)' | wc -l`) : `mod.rs` 19, `classe.rs` 143, `charge.rs`
139, `ordre.rs` 150, `auditeur.rs` 46 — **497 lignes de code** hors tests, `tests.rs` 472, inchangées.

