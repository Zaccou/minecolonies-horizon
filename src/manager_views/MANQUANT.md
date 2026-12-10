# manager_views — ce qui manque, et ce que ça coûte

Les dix-sept interfaces déclarent **209 membres**. Le port en répond **155**,
refuse **10** nommément, et **44** n'ont ni l'un ni l'autre. Ce fichier ne parle
que des 44 : c'est la liste de ce qu'un appelant ne trouvera pas, avec la raison
et l'appel qui la lèverait.

Rien de tout ça n'est simulé : `wiring::ask` rend `Refusal::NoAnswer`, et ce
module n'ajoute aucune règle de gestionnaire — l'ajouter ici en ferait une
seconde réponse à une question qu'un module d'à côté possède déjà.

**Les 10 refus nommés ne sont pas ici** : ils sont dans `wiring.rs` avec leur
raison (`WIRE`, `HANDLE`, `ENTITY`) et un test les compte. Un refus n'est pas un
manque : c'est une réponse négative, motivée, définitive pour un mod wasm.

| § | Famille | Membres |
| --- | --- | ---: |
| 1 | les tirages aléatoires | 4 |
| 2 | « le meilleur bâtiment » | 6 |
| 3 | ce qui demande le monde ou l'entité | 13 |
| 4 | la boucle de tick de la colonie | 5 |
| 5 | les collections gardées en privé, et l'entité | 11 |
| 6 | les cinq sans cause commune | 5 |
| 8 | aucun site d'appel runtime dans l'arbre (transversal, hors des 44) | 0 |
| | **total** | **44** |

## 1. Les quatre tirages aléatoires — 4

`ICitizenManager.getRandomCitizen` (`:154`), `IRaiderManager.getRandomBuilding`
(`:143`), `IRegisteredStructureManager.getRandomLeisureSite` (`:235`),
`ICommonRegisteredStructureManager.getRandomBuilding` (`:161`).

Ce que je voulais faire : les brancher sur une source de hasard.
Pourquoi je ne l'ai pas fait : le dépôt a une règle constante — **le tirage est
donné par l'appelant**, jamais pris (`data_listeners/recruitment.rs:9`,
`visitors/mod.rs`). Une règle qui tire elle-même n'est pas rejouable, et un test
ne peut pas la tenir.
Ce qui les lèverait, et **où** : un paramètre `draw: u32` sur
`manager_04::citizens::Manager` (pour `getRandomCitizen`) et sur
`manager_05::registry::Registry` (pour les deux `getRandomBuilding` et le
`getRandomLeisureSite`). `manager_05/MANQUANT.md` §4 porte déjà la demande pour
l'échelle de loisirs (quatre jets et un test de pluie, `:344-408`). Ce n'est pas
à ce module de l'écrire : il n'a pas le registre.

## 2. Le calcul « le meilleur bâtiment » — 6

`ICommonRegisteredStructureManager.getBestBuilding` ×4 (`:95`, `:108`, `:120`,
`:133`), `getFirstBuildingMatching` (`:188`), `hasBuilding` (`:207`).

Ce que je voulais faire : les porter, ce sont de vraies règles (`:135-152` :
distance au carré, niveau > 0, chunk chargé, prédicat).
Pourquoi je ne l'ai pas fait : `manager_05::registry::Registry::closest_warehouse`
(`:373`) **est déjà** cette boucle, réduite aux entrepôts. En écrire une seconde
générale ici donnerait deux boucles à corriger au lieu d'une, et c'est exactement
ce que la règle « ne duplique pas » interdit.
Ce qui les lèverait : `Registry::best_building(pos, predicate) -> Option<[i32;3]>`
dans `src/manager_05/registry.rs`, que `closest_warehouse` appellerait ensuite.
`hasBuilding` (`:207`) est un cas à part : c'est une **somme de niveaux** filtrée
par un `ResourceLocation`, donc une question de `manager_02` (le registre de
types), pas du registre d'instances.

## 3. Ce qui demande le monde ou l'entité — 13

`ICitizenManager.spawnOrCreateCitizen` (`:22`), `resurrectCivilianData` (`:74`),
`checkCitizensForHappiness` (`:128`), `injectModifier` (`:161`),
`onCitizenSleep` (`:166`), `onWakeUp` (`:174`), `afterBuildingLoad` (`:179`),
`onFlagChange` (`:184`) ; `IEntityManager.spawnOrCreateCivilian` (`:84`) ;
`IRegisteredStructureManager.canPlaceAt` (`:205`), `onBuildingUpgradeComplete`
(`:228`), `addBuildingExtensionIfMissing` (`:273`) ;
`IAnimalManager.tickAnimalData` (`:87`).

Ce que je voulais faire : les porter tels quels.
Pourquoi je ne l'ai pas fait : chacun commence par une question au monde —
« cette entité est-elle morte », « ce bloc peut-il être posé », « la colonie
est-elle active ». Le port n'a pas de monde ; ce qu'il a est un **fait donné par
l'appelant** (`Occupancy`, `Situation`, `Phase`). La partie « règle » de ces
méthodes vit donc dans le module du gestionnaire, et la partie « interrogation du
monde » reste chez l'appelant : c'est déjà ainsi que
`manager_04::citizens::Manager::on_tick` prend une `Phase` et que
`manager_05::registry` prend un `Occupancy`.
Ce qui les lèverait : rien côté SDK pour la plupart — c'est un **câblage**, pas un
manque d'API. Les trois qui demandent vraiment une capacité sont `canPlaceAt`
(« quel bloc est ici » et « ce joueur a-t-il le droit »), `onBuildingUpgradeComplete`
(le niveau d'un module vivant) et `afterBuildingLoad` (le chargement d'un
bâtiment, donc `manager_02`).

## 4. La boucle de tick de la colonie — 5

`IAnimalManager.onColonyTick` (`:80`), `IRegisteredStructureManager.onColonyTick`
(`:65`) et `cleanUpBuildings` (`:72`), `IEntityManager.read` (`:40`) et `write`
(`:47`).

Ce que je voulais faire : les brancher sur le tick de colonie.
Pourquoi je ne l'ai pas fait : le port n'a pas de tick de colonie à lui — c'est
un **hook global** (`crates/horizon-mod-vocab/src/hooks/`), et l'ordre des
gestionnaires dans ce tick est une décision d'orchestration, pas une règle de
gestionnaire. `read`/`write` d'`IEntityManager` sont, eux, les deux moitiés de la
liste des civils : `crate::persistence::roster` porte déjà le compound, et le
répéter ici le ferait diverger.
Ce qui les lèverait : un ordre de tick écrit une fois, dans le module qui possède
le hook — pas dans les dix-sept.

## 5. Les collections gardées en privé, et l'entité — 11

`ICommonRegisteredStructureManager.getColony` (`:247`) ;
`IRegisteredStructureManager.clearDirty` (`:50`) ;
`IStatisticsManager.getStatEntries` (`:91`) ;
`IRaiderManager.getLastSpawnPoints` (`:88`) et `canRaid` (`:129`) ;
`IManagedAnimal.setManagedAnimalId` (`:36`), `getColonyId` (`:41`),
`setColonyId` (`:46`), `getAnimalData` (`:51`), `getAnimalDataView` (`:56`),
`setAnimalData` (`:61`).

Ce que je voulais faire : rendre l'objet lui-même.
Pourquoi je ne l'ai pas fait :

- `getColony` n'a pas de réponse du tout : le `Registry` du port est une **valeur
  sans champ colonie**, là où Java le gestionnaire en tient une référence.
- `clearDirty` : le port compte les écritures (`writes()`) au lieu de lever un
  drapeau ; il n'y a rien à effacer.
- `getStatEntries` : `Stats` garde son `id → jour → quantité` privé et n'expose
  que `ids()`, `total(id)`, `in_period(id, …)`, `latest_day(id)`. Rendre la carte
  demanderait un itérateur `(jour, quantité)` dans `src/advancements/stats.rs` —
  trois lignes, mais dans un fichier qui n'est pas le mien.
- `getLastSpawnPoints` : `RaidManager` les tient (`:685`) ;
  `manager_03::raid::Manager` n'a pas le champ. L'ajouter est une ligne, et c'est
  un état de plus à sauver.
- `canRaid` (`:795`) est une conjonction de quatre tests déjà portés séparément
  (`can_have_raider_events`, `raid_this_night`, la difficulté, la présence d'un
  hôtel de ville) ; personne n'a encore écrit **cette** conjonction.
- `IManagedAnimal` : les six accesseurs restants sont l'état de l'entité
  (`colonyId`, `animalData`, `animalDataView`). Le port tient `Entry` et `Managed`
  comme deux valeurs séparées, sans lien réciproque — c'est le châssis neuf dont
  parle `mod.rs`, et il n'a pas de place tant qu'il n'y a pas d'entité à attacher.

## 6. Les cinq sans cause commune — 5

Trois ne sont que **pas encore écrits**, et deux demandent une capacité. Les voici
séparément parce que les ranger dans une famille serait mentir sur leur coût.

1. **`IAnimalManager.getAnimals` (`:46`)** — rend `List<IAnimalData>` de tous les
   animaux. `Registry` expose `ids()` et `get(id)` : c'est un fold de deux lignes
   côté appelant, ou un `Registry::animals()` dans `manager_03::animal`. Rien ne
   manque, personne ne l'a écrit.
2. **`IRegisteredStructureManager.getMysticalSiteMaxBuildingLevel` (`:109`)** —
   le maximum des niveaux des sites mystiques. `Registry::mystical_sites()` donne
   les positions et `get()` le niveau : encore un fold. Même conclusion.
3. **`IRegisteredStructureManager.keepChunkColonyLoaded` (`:213`)** — Java
   demande si un chunk est réclamé par assez de bâtiments pour rester chargé. Le
   port a `ChunkBounds::holds` (la boîte) et `crate::manager::claims` (les
   réclamations) ; **la conjonction** n'est écrite nulle part. C'est une règle de
   `crate::manager`, pas de ce module.
4. **`IRaiderManager.calculateSpawnLocation` (`:81`)** — `RaidManager:484-500`
   cherche une surface, un chunk chargé, une distance minimale. Le port a le
   **test** (`raid::spawn_is_allowed`, `raid::min_spawn_distance`) et pas la
   **recherche**, qui demande des requêtes de blocs. C'est le seul des cinq qui
   demande le monde.
5. **`IRegisteredStructureManager.sendPackets` (`:58`)** — les paquets de vue
   d'un bâtiment. Ce n'est pas `WIRE` comme les trois `send…Packets` de
   `IColonyPackageManager` : la charge utile existe (`crate::job_views` porte la
   vue d'un bâtiment), c'est **l'envoi** qui n'a pas d'émetteur. Le refuser comme
   les autres aurait dit « impossible » là où la vérité est « le destinataire
   manque ».

## 7. Deux comptages qui ne sont pas des manques

`IReproductionManager` et `IVisitorManager` n'ont qu'un membre chacune et sont
couvertes : ce sont les deux interfaces les plus courtes du dossier (16 et 18
lignes) et elles sont portées en entier. Elles ne demandent rien.

`IEventDescriptionManager.computeNews` (`:26`) est répondu par
`manager_04::events::Events::news` — mais son `serialize` (`:32`) est refusé
(`WIRE`) : la description d'événement existe des deux côtés du fil, et le port
n'a que le côté serveur.

## 8. Aucun site d'appel runtime dans l'arbre (mesuré le 10/12/2026)

Ce module est déclaré (`src/lib.rs:173`) et ses 37 tests passent, mais **aucun
code runtime du port ne l'appelle** : `grep` de `manager_views::ask`,
`::summon`, `::offset_ticks`, `::delegation` et `answer_at` sur `src/` hors
`src/manager_views/` ne rend que des chaînes de documentation
(`src/_audit/CABLAGE2.md:38,117`). C'est le verdict déjà mesuré de l'audit
(`CABLAGE2.md:61`, entrée 14 : « hors-perimetre — aucun consommateur runtime »),
reconfirmé le 10/12/2026. Deux sites candidats ont été examinés :

1. **`ask` dans le résumé de colonie** — `src/wiring.rs:307` `summary` passe par
   `commands::reply::render` (`src/commands/reply.rs:272`), qui imprime
   `Citizens: <count>` seul. Java y met `getCurrentCitizenCount() + "/" +
   getMaxCitizens()` (`CommandColonyInfo.java:52`) et
   `getMaxCitizens() = max(1, min(maxCitizens, min(recherche, config)))`
   (`CitizenManager.java:503-506`) ; recherche et config ne sont pas dans le
   record (`src/commands/MANQUANT.md` §2). `ask` rendrait ici le nom du symbole
   (`manager_04::citizens::Manager::max`), pas la valeur : l'appeler ne
   changerait aucune sortie. Ce serait un appel creux, pas un branchement.
2. **`offset_ticks` dans le rafraîchissement client** — la seule règle portée
   ici-même (`IManagedAnimal.java:66-69`, `Home::Here`). Ses appelants Java sont
   côté client : `CavalryHorseEntity.java:252` et `VisitorCitizen.java:515`
   (`getOffsetTicks() % CitizenConstants.TICKS_20 == 0`). Le port n'a pas ces
   branches : `src/cavalry/transitions.rs:308` dit « Côté client, rien », et
   `src/cavalry/spec.rs:507` porte `OFFSET_TICK_MULTIPLIER = 7` sans aucun
   `aiStep` client pour l'appliquer.

**Ce qui débloquerait**, l'un ou l'autre : (a) un tick client cavalry/visitor
dans le port — l'appelant y écrirait alors une ligne
`offset_ticks(tick_count, managed_animal_id) % 20 == 0` ; (b) un périmètre
autorisant `src/commands/reply.rs` le jour où le max de citoyens deviendra
calculable depuis le record. D'ici là, rien n'appelle ce module en exécution, et
cette absence est la réponse — pas un appel à inventer pour la masquer.
