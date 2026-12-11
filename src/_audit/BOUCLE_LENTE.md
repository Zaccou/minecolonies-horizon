# BOUCLE_LENTE — les treize pas du tick lent d'une colonie, mesurés un par un

Base : `e32c25cebf8c`. Audit en lecture seule : chaque affirmation porte un
`fichier:ligne` lu dans cette base, ou la commande qui l'a produite. « Appelé en
jeu » se mesure statiquement : un appelant hors tests dans `src/loops/` (le slot
natif) ou dans une Part (`src/hut.rs`). Aucun lancement du jeu dans cet audit —
le comportement runtime n'est pas mesuré ici.

Java de référence : `Colony.worldTickSlow` (`Colony.java:486-516`, treize appels
dans l'ordre :488-497, :499-514). Port : enum `SlowStep`
(`src/wire_tick/mod.rs:77-105`, `ALL` :109-123, `module()` :126-142,
`source()` :145-160), qui recopie les mêmes treize lignes.

Hooks SDK cités (lus dans `.horizon/sdk/api/crates/horizon-mod-vocab/src/hooks/`) :

| Sigle | Hook | Déclaration |
| --- | --- | --- |
| BET | `block_entity_tick` | `hooks/block_entity_tick.rs:4-31` (fn `:31`) : tick serveur d'une block entity à `pos`, compound `nbt` lu/écrit |
| BETs | `block_entity_ticks` | `hooks/block_entity_ticks.rs:4-17` : « ce bloc tique » |
| ETP | `entity_tick_pre` (+ gate `entity_tick_listened`) | `hooks/entity_tick_pre.rs:4-22`, `hooks/entity_tick_listened.rs:4-16` : global, chaque entité qui tique, chaque tick |
| GET | `general_entity_tick` | `hooks/general_entity_tick.rs:3-26` : types généraux seulement (« vanilla families tick their own paths », `:19-21`) |
| ST | `server_tick` | `hooks/server_tick.rs:4-13` : global, sans niveau ni colonie (`:9-12`) |
| LTP | `level_tick_pre` | `hooks/level_tick_pre.rs:4-9` : un niveau, pas une colonie |

Hôte SDK cité : `host/levels.rs` du même crate — `level_entities_in:308`,
`level_online_players:322`, `level_block_state:330`, `level_spawn_mob:845`,
tickets de chunk `chunk_set_mod_forced:924` (doc `:906-923`).

## 1. Ce qui tourne aujourd'hui, mesuré

Un seul appelant de `SlowStep`/tick lent en jeu : le slot natif
`src/loops/hut_tick.rs`, règle `Rule::Hut` seulement. Il balaye les block
entities **chargées** du monde (`hut_tick.rs:143-178` : mairie si
`colonyStore` présent `:156-159`, tombes `:161-162`, taverne `:169-170`,
caserne détectée `:172-173`), puis appelle une fois par tick de hutte :

```
ported_minecolonies::tile_entities::slow::tick_slow(...)   // hut_tick.rs:198
```

`tick_slow` (`src/tile_entities/slow.rs:343`) appelle exactement quatre choses :

| Appel | Ligne | Définition | Rôle |
| --- | --- | --- | --- |
| `advance_town_hall` | `slow.rs:354` | `slow.rs:192` | porte de tranche 500 + machine de colonie (voir ci-dessous) |
| `tick_tavern` | `slow.rs:362` | `slow.rs:227` | sous-pas du pas **Buildings** (Java:494) |
| `tick_barracks` | `slow.rs:371` | `slow.rs:272` | sous-pas du pas **Buildings** (Java:494) |
| `tick_grave` | `slow.rs:380` | `slow.rs:210` | pas **Graves** (Java:495), une fois par tombe |

Mesure d'unicité : `grep -rn tick_slow src` = 22 occurrences, toutes dans
`slow.rs` (doc + tests `:697-976`), `hut_tick.rs:135,198` (commentaire + appel)
et un nom de test sans rapport (`game_events/event_handler.rs:1017`). Aucun
autre appelant, aucun appelant Part.

Conditions du tir (mesurées dans le code, pas supposées) :

- hutte de règle `Hut` tickée ce tick, et mairie **chargée** avec `colonyStore`
  (`hut_tick.rs:181` ; sans mairie chargée, aucune tranche — commentaire
  `:176-180`). La porte anti-double vit dans le compound de la mairie
  (`slowTick`, `slow.rs:199-201`), donc les huttes suivantes du même tick ne
  rejouent rien.
- `dues == 0` : les trois dispatchers sont sautés (`slow.rs:360,369,378`) et
  les compounds rendus sont des copies inchangées.
- Faits de colonie **neutres** : citoyens `0`, plafond `1`, visiteurs vivants
  toujours `true`, tirage `0` (`hut_tick.rs:193-208`, commentaire mesure à
  l'appui : « aucun lecteur dans le slot »). L'état caserne est le seul tenu
  entre ticks, champ du slot (`hut_tick.rs:23`, repris `:185,213`) — non
  persisté, comme `RaidManager` en Java ne sérialise pas `spiesEnabled`.

`advance_town_hall` n'est **pas** un des treize pas : elle fait avancer la
machine de colonie par `tick_town_hall` (`src/wire_tick/mod.rs:453`, appelé
`slow.rs:196`, `Plan` jeté en `_plan`) puis la porte de tranche
(`SlowGate`, `slow.rs:197-201`). La cadence `Step::Slow` vaut 500
(`src/wire_tick/cadence.rs:125`, test `:264`), mais le `Plan` qu'elle produit
n'est consommé par personne dans ce chemin : ce sont les `dues` de la porte
qui décident, pas le `Plan`.

## 2. Les treize pas, un par un

(a) appelé en jeu, (b) donnée lue, (c) où elle vit dans le port,
(d) hook qui peut porter le pas, (e) verdict.

| Pas (Java) | (a) Appelé en jeu ? | (b) Donnée lue | (c) Où elle vit dans le port | (d) Hook porteur | (e) Verdict |
| --- | --- | --- | --- | --- | --- |
| 1. `CleanUpBuildings` (`Colony.java:488` ; `RegisteredStructureManager.java:338`) | **NON** — aucun appelant : `grep cleanUpBuildings src` ne rend que `mod.rs:78,128` et `wire_tick/MANQUANT.md:120` | positions des bâtiments + extensions ; bloc chargé et `isMatchingBlock` au sol ; `isCoordInColony`, `isValidPlacement` | registre en mémoire seulement : `manager_05::registry::Registry` (`remove` :345, sérialisation :572/:607) ; **aucune instance tenue** par le slot ou une Part (`grep` types dans `src/loops/` = 0, hors commentaire `hut_tick.rs:19`) | BET sur la mairie (déclencheur) ; `level_block_state` (`host/levels.rs:330`) pour le bloc au sol | **bloqué par une donnée** — registre de colonie non tenu dans le chemin de jeu ; la balayage est à écrire dans le port, pas une API |
| 2. `Citizens` (`:489` ; `CitizenManager.java:585`) | **NON** — `Manager::on_tick` (`manager_04/citizens.rs:514`) n'a d'appelants que ses tests (`:788-920`) et la chaîne `mod.rs:129` | mairie présente, `MOVE_IN`, niveau de mairie, nombre de citoyens, femmes, `initialCitizenAmount` ; entités à rafraîchir | têtes en mémoire `Manager.heads` (`citizens.rs:303`, `Head.child:144` sous `Head:138`) ; **aucune persistance** (`grep to_compound\|read` dans `citizens.rs` = 0) et aucune instance slot ; `Phase` à fournir : `citizens.rs:240-250` | BET mairie ; effets `Refresh`/`Spawn` (`citizens.rs:252-256`) exécutables via `level_entities_in:308` / `level_spawn_mob:845` | **bloqué par une donnée** (`Phase` + instance persistée absents) |
| 3. `Visitors` (`:490` ; `VisitorManager.java:327`) | **NON** — `Visitors::tick_plan` (`manager_07/visitors.rs:511`) : appelants = tests (`:779-792`) ; les autres occurrences sont des doc-comments (`entity/visitor/`) | carte des visiteurs, entité vivante ou non dans un chunk chargé, mairie présente | records en mémoire `Visitors.records` (`visitors.rs:279-294`) ; `read(compound):423` existe, aucune instance tenue, aucun compound branché | BET mairie ; le `usable(id)` du plan = présence d'entité (`level_entities_in:308`) | **bloqué par une donnée** |
| 4. `Animals` (`:491` ; `AnimalManager.java:361-364`) | **NON, et rien à appeler** — Java : « No-Op scaffolding » (`:362-364`) ; aucun `on_colony_tick` animal dans le port (`grep` `manager_03/animal.rs` = 0 ; `Registry:313` y existe pour d'autres cadences) | rien | registre animaux en mémoire `manager_03::animal::Registry` (sans rapport avec ce pas) | aucun requis | **dispatchable tel quel** (pas vide — compté à part au §3) |
| 5. `AttackingPlayers` (`:492` ; `Colony.java:660-700`) | **NON** — `grep -i attacking_player src` = doc + `mod.rs:87,114,132,151` seulement ; aucune fonction | `visitingPlayers`, abonnés proches, `attackingPlayers` et leurs gardes (`refreshList`) | **nulle part** (`mod.rs:132` « visitingPlayers n'est pas porté » ; seul un compteur `Watch.close` existe, `gate.rs:32`) | BET mairie ; joueurs via `level_online_players:322`, gardes via `level_entities_in:308` | **bloqué par une donnée** (listes + assignation des gardes absentes du port) |
| 6. `Events` (`:493` ; `EventManager.java:184`) | **NON** — `EventBook` (`manager_05/events.rs:292`) n'a **aucune méthode de tick** : sa liste `pub fn` (`:292-418`) se termine à `read:418` ; occurrences hors fichier = chaînes de wiring (`manager_views/wiring.rs:216-225`) | statut de chaque événement (`DONE`/`STARTING`/`CANCELED`/update) et effets (`loadBackupForEvent`) | livre en mémoire + sérialisation `to_compound:402`/`read:418` ; le type `Event` (id/kind/payload) ne porte **aucun statut** ; aucune instance tenue | BET mairie | **bloqué par une donnée** — instance, persistance et statut absents ; le corps de tick lui-même est à écrire dans le port |
| 7. `Buildings` (`:494` ; `RegisteredStructureManager.java:292-310`) | **PARTIEL** — taverne (`slow.rs:362`) et caserne (`slow.rs:371`) tournent via `hut_tick.rs:198` ; les autres bâtiments n'ont aucun `onColonyTick` lent (leur règle de conteneur tourne chaque tick dans `tile_entities::tick`, autre cadence) | par bâtiment : compound (taverne : `novisit`/`visitors`), état espions (caserne), faits colonie neutres (`hut_tick.rs:204-207`) | compounds des BE chargées, balayées par le slot (`hut_tick.rs:169-173`) ; état caserne tenu par le slot (`:23`), non persisté | BET (équivalent natif déjà en service, slot ; la Part `Hut` ne souscrit pas BET : `hut.rs:147-167` ne déclare que `block_entity`/`block_entity_ticks`) | **dispatchable tel quel pour taverne+caserne** (déjà branché, faits neutres) ; le reste = bloqué par la donnée du pas 1 (registre) |
| 8. `Graves` (`:495` ; `GraveManager.java:109-133`) | **OUI** — `tick_slow` → `tick_grave` (`slow.rs:380`, def. `:210`, `Grave::on_colony_tick` une fois par tranche due) via `hut_tick.rs:198` ; tombes chargées ramassées `:161-162`, compounds recopiés sur écriture. Note : le wrapper `manager_05::graves::Graves::tick:604` n'est **pas** utilisé — le pas tourne par `Grave` directement | compound de chaque tombe chargée ; positions non chargées sautées (comme Java `:117`) | compound de la BE tombe (chargée seulement) | BET (équivalent natif déjà en service) | **dispatchable tel quel** (branché) |
| 9. `Reproduction` (`:496` ; `ReproductionManager.java:76-83`) | **NON** — `Clock::on_tick` (`manager_06/reproduction.rs:229`) et `decide:604` : appelants = tests du fichier (`:941+`) seulement | timer enfant, effectif/plafond, `MOVE_IN`, parents bio, maison avec lit libre et résidents assignés, naissance à écrire | `Clock{timer}` en mémoire, **aucune instance tenue** ; `Situation` (`reproduction.rs:562-586` : `Gate`, `Household`, `Candidate`…) à assembler — ses faits vivent dans les modules bâtiment, non reliés | BET mairie ; naissance via `level_spawn_mob:845` | **bloqué par une donnée** |
| 10. `Quests` (`:497` ; `QuestManager.java:117`) | **NON** — `QuestBook::tick` (`manager_09/quests.rs:418`) ; le trait `Actor` (`attempt_start:256`) n'est implémenté que dans les tests (`:880-881`, `:916-917`, sous `mod tests:842`) | templates globaux, cartes available/inProgress/finished, parents, validité monde des instances | `QuestBook` en mémoire (`read:677`) ; registry de templates et `Actor` monde non branchés ; aucune instance tenue | BET mairie (déclencheur) ; ETP/GET ne portent pas ce pas (65/66 : pas d'entité quête) | **bloqué par une donnée** |
| 11. `OfflineTime` (`:499-511`) | **NON** — aucun appelant ; `grep -rn last_online src/colony src/wire_founding` = 0 ; `System.currentTimeMillis` n'existe qu'en doc (`mod.rs:98`) | horloge murale deux passages, `lastOnlineTime` persisté, > 1 h ⇒ `processOfflineTime(secondes)` par bâtiment | `lastOnlineTime` **nulle part** dans le record colonie (`grep` ci-dessus) ; bâtiments = pas 1 | **aucun des cinq** : ST est global sans heure (`server_tick.rs:9-12`, `server_has_time` = budget, pas une horloge) ; LTP sans horloge ; `grep wall\|epoch` dans `host/*.rs` ne rend aucune horloge murale | **bloqué par une API** (horloge murale) + donnée `lastOnlineTime` à persister |
| 12. `ChildTime` (`:513` ; `Colony.java:616-626`) | **NON** — `update_child_time` (`wire_tick/child_time.rs:43`) : appelants = tests (`wire_tick/tests.rs:388-406`) ; le fichier le dit : « Ce fichier ne branche rien » (`child_time.rs:21-23`) | `hasChilds` (scan citoyens), `additionalChildTime`, plafond 70 000 | compteur **porté et persisté** : `Colony.additional_child_time` (`colony/colonie.rs:263`, écrit `:485`, relu `:544`). `has_children` **non persisté** : le record `Citizen` n'a pas de drapeau enfant (`child_time.rs:18-19`) ; seul `Head.child` mémoire (`citizens.rs:144`) | BET mairie | **bloqué par une donnée** (`has_children` seul manque ; le compteur est prêt — `wire_tick/MANQUANT.md:123` « pas portés » est périmé sur ce pas) |
| 13. `ChunkLoadTimer` (`:514` ; `Colony.java:531`, fn) | **NON** — aucune fonction `update_chunk*` de colonie ; `forceLoadTimer` n'existe que comme champ de `Watch` (`gate.rs:38`) lu par `updateState`, jamais tické ; `tick_town_hall` passe `Watch::none()` (`mod.rs:466`) | config force-load, abonnés proches avec rang, `forceLoadTimer`, listes `ticketedChunks`/`pendingToUnloadChunks`, tickets de région | compteurs en mémoire dans `Watch` (`gate.rs:29-40`) ; listes de chunks **nulle part** ; rien de persisté | BET mairie ; les tickets SDK **existent** : `chunk_set_mod_forced` (`host/levels.rs:924`) — c'est l'usage port qui manque, pas l'API | **bloqué par une donnée** (timers/listes non tenus ni persistés ; usage des tickets à brancher) |

## 3. Le compte honnête

Sur les treize pas de `worldTickSlow` :

- **1 pas tourne** : `Graves` (pas 8).
- **1 pas tourne partiellement** : `Buildings` (pas 7) — 2 modules sur N
  (taverne, caserne), avec des faits de colonie neutres (`0` citoyen,
  plafond `1`, tirage `0`, `hut_tick.rs:204-207`) : le dispatcher tourne,
  ses entrées attendent leur source (commentaire du slot lui-même,
  `hut_tick.rs:193-196`).
- **1 pas est vide** : `Animals` (pas 4) — no-op en Java, rien à brancher ;
  il ne compte ni comme succès ni comme manque.
- **10 pas sont absents** : 1, 2, 3, 5, 6, 9, 10, 11, 12, 13.

Soit, sur les 12 pas non vides : **1 plein + 1 partiel + 10 absents**.
Hors pas : la porte de tranche et la machine de colonie tournent
(`advance_town_hall`, `slow.rs:192-202`), mais le `Plan` de la machine est
jeté (`slow.rs:196`) — l'infrastructure de déclenchement est là, pas les pas.

Ce qui n'a pas pu être mesuré : le comportement runtime (aucun lancement du
jeu) — par exemple si l'arrivée de taverne avec tirage `0` et citoyens `0`
refuse ou arrive. « Appelé en jeu » ci-dessus est statique (appelants hors
tests), pas une observation en partie.

## 4. Ce que « absent » veut dire dans `SlowStep::module()`

`module()` (`src/wire_tick/mod.rs:126-142`) rend une **chaîne d'étiquette**
(`&'static str`), pas un dispatch : mesure `grep -rn "\.module()" src/wire_tick`
— les autres `.module()` sont ceux de `Step`/`HutOrder` ; `SlowStep::module()`
n'est appelé que par un test (`wire_tick/tests.rs:373`). Nommer un module ne branche rien — le pas 12
(`ChildTime`, `:139`) nomme un module réel, testé, jamais appelé en jeu ;
c'est le piège de lecture que ce tableau évite en séparant (a) de (c).

Les quatre bras cités au ticket ne disent pas la même chose :

- `:128` (`CleanUpBuildings`) — **pas** un « absent » : une pièce détachée
  existe (`Registry::remove`, `manager_05/registry.rs:345`), la boucle de
  balayage manque.
- `:132` (`AttackingPlayers`) — absent au sens strict : aucune donnée, aucune
  fonction. Sa référence « MANQUANT.md §3 » est fausse : le tableau des pas
  sans module est au **§6** (`wire_tick/MANQUANT.md:113-124`) ; le §3
  (`:64-82`) parle du tick par colonie.
- `:138` (`OfflineTime`) — absent par API : horloge murale, voir pas 11.
- `:140` (`ChunkLoadTimer`) — « absent : les tickets de chunk du SDK » est
  trompeur : les tickets existent (`host/levels.rs:924`), c'est leur usage
  dans le port qui est absent ; et la référence « §3 » y est également
  fausse (même remarque).

Deux autres péremptions relevées dans `wire_tick/MANQUANT.md` §6, à ne pas
recopier : le pas 12 y est dit non porté alors que le compteur est persisté
(`colony/colonie.rs:263,485,544`), et le pas 1 y dit le SDK sans tick par
colonie — vrai, mais sans conséquence ici puisque BET sur la mairie couvre
le déclenchement (§5).

## 5. Conclusion : les données qui manquent, et l'API classée

**Données qui manquent (9 des 10 pas absents)** — toutes port-side, aucune
n'est une API SDK :

1. registre des bâtiments de la colonie tenu dans le chemin de jeu (pas 1,
   et la part non branchée du pas 7) ;
2. instances + persistance des managers en mémoire : citoyens/`Phase`
   (pas 2), visiteurs (pas 3), livre d'événements + statut (pas 6),
   reproduction/`Clock` + `Situation` (pas 9), quêtes/`Actor` monde (pas 10) ;
3. listes joueurs visiteurs/attaquants et gardes (pas 5) ;
4. `has_children` persisté (pas 12 — le compteur, lui, existe) ;
5. timers et listes de chunks forcés persistés (pas 13 ; les compteurs
   `Watch` existent en mémoire) ;
6. `lastOnlineTime` persisté (pas 11, en plus de l'horloge).

**API, classée par nombre de pas débloqués** :

| Rang | Demande | Pas débloqués | Preuve du manque |
| --- | --- | --- | --- |
| 1 | **Horloge murale serveur** (millis/epoch réel, lisible puis persistable) | **1** — `OfflineTime` seul | aucun des cinq hooks ne la donne (`server_tick.rs:9-12` : ni niveau ni heure ; `server_has_time` = budget) ; `grep wall` sur `host/*.rs` = aucune horloge |
| — | **Tick par colonie** : **ne pas réclamer** | **0 strictement bloqué** | BET existe (`hooks/block_entity_tick.rs:4-31`) et le déclencheur « mairie tickée + porte dans son compound » est déjà prouvé en service par `Graves`/`Buildings` via le slot natif ; y adosser les 9 pas bloqués par une donnée ne débloque aucun d'eux à lui seul |
| — | `entity_tick_pre` / `general_entity_tick` pour le pas lent : **ne pas réclamer** | 0 | le pas lent est à 500 ticks, porté par la mairie ; ETP est global à chaque entité (`entity_tick_pre.rs:19-21`) et GET ne voit pas les familles vanilla (`general_entity_tick.rs:19-21`) — ce sont des sujets de cadence citoyenne, pas de `worldTickSlow` |
| — | Tickets de chunk, spawn, entités, joueurs, bloc au sol : **existent déjà** | — | `chunk_set_mod_forced` (`host/levels.rs:924`), `level_spawn_mob:845`, `level_entities_in:308`, `level_online_players:322`, `level_block_state:330` |

Et la souscription qui existe déjà, à ne pas reclamer comme « manquante » :
`block_entity_tick` est déclarée dans le SDK (`hooks/block_entity_tick.rs:4-31`,
déjà documentée en `wire_tick/MANQUANT.md` §1) ; c'est la Part `Hut` qui ne
l'implémente pas encore (`src/hut.rs:147-167` : `block_entity` +
`block_entity_ticks` seuls) pendant que le slot natif en joue l'équivalent
(`src/loops/hut_tick.rs:27-35,198` : le slot reçoit `pos`, `game_time` et le compound). Brancher la Part est du code du port,
pas une demande d'API amont.

**En une phrase pour la demande d'API amont** : sur 12 pas non vides du tick
lent, 1 tourne et 1 tourne partiellement ; 9 absents sont bloqués par des
données du port (instances/persistance/registres), 1 seul — `OfflineTime` —
par une API, l'horloge murale. Aucun nouveau hook de tick n'est requis :
`block_entity_tick` sur la mairie porte déjà les treize pas.
