# Ce qui manque au moteur pour brancher le tick, et ce que je voulais faire

Chaque ligne : **ce qui manque**, **où je l'ai rencontré** (fichier et ligne consultés), et **ce que
le code fait à la place**. Aucune de ces lignes n'est « pas eu le temps » : toutes sont une API
absente du SDK, ou une souscription qui vit hors de `src/wire_tick/`.

**Mesure du 11/12/2026** (arbre `bureau/integration` `e4a7487e`, revérifiée sur `e32c25ce`) :
les §§2, 3, 4 et 5 et la ligne `updateChildTime` du §6 affirmaient des manques fermés en jeu. Ils sont
retirés ci-dessous comme manques, chacun avec la ligne qui le ferme ; il reste quatre manques au
§6, chacun avec son API bloquante, et `ChildTime` — règle portée avec appelant
`tile_entities::slow::advance_child_time` (§6).

L'inventaire lu est `.horizon/sdk/api/crates/` (la copie que ce dépôt compile,
`.horizon/sdk/api/crates/horizon-mod-vocab/`).

---

## 1. Ce qui **existe**, et qui est la bonne réponse à la question posée

**`block_entity_tick` existe.** `.horizon/sdk/api/crates/horizon-mod-vocab/src/hooks/
block_entity_tick.rs:7-30` : `scope = "block_entity"`, `key = "entity"`, côté serveur, et l'événement
porte `pos`, le compound sauvegardé (`nbt`), les slots (`items`), les slots de menu (`data`) et une
réponse `Changed` / `Unchanged`. C'est exactement le hook qu'il faut pour une hutte, et il n'y a rien
à réclamer de ce côté.

Les deux autres hooks utiles existent aussi : `block_entity_ticks`
(`hooks/block_entity_ticks.rs:7-20`, la déclaration « ce bloc tique ») et `level_tick_pre`
(`hooks/level_tick_pre.rs:6-13`). Le tableau complet et ce que chacun donne est dans
`src/wire_tick/hook.rs`, variante `TickHook`.

## 2. La Part souscrit `block_entity_ticks` — manque retiré le 11/12/2026

**Fermé :** `src/hut.rs:167` implémente `fn block_entity_ticks`, et `:168-170` pose
`if BLOCK_IDS.contains(&event.block) { event.ticks = true; }`. L'ancien « `block_entity_ticks`
non plus » était faux.

La Part n'implémente toujours pas `block_entity_tick` (singulier ; grep à zéro dans `src/hut.rs`
hors le pluriel), mais ce n'est plus un manque du SDK : le **slot natif** route à sa place.
`src/loops/hut_tick.rs:46` clone `entity.nbt`, `:71` appelle
`ported_minecolonies::wire_tick::hut::route(...)`, `:107`/`:119` appliquent `AdoptColony` /
`ResolveColony` dans le compound, réécrit dans l'entité à `:271` (`entity.nbt = data`).

## 3. Pas de hook par colonie, mais `tick_colony` tourne en jeu — manque retiré le 11/12/2026

**Reste vrai :** aucun hook « la colonie X tique » n'existe — `server_tick`
(`hooks/server_tick.rs:6-18`) est global et sans niveau (`:9-12`), `level_tick_pre`/`_post`
(`hooks/level_tick_pre.rs:6-13`) donnent un niveau, pas une colonie, et rien dans
`host/services.rs`, `host/levels.rs` ni `host/block_entities.rs` n'énumère les huttes d'une colonie.

**Faux et retiré :** « donc `tick_colony` n'est appelée que dans ce dossier / à l'extérieur du
jeu ». La chaîne en jeu est, de l'appelant au plus profond :

1. `src/loops/hut_tick.rs:198` appelle `tile_entities::slow::tick_slow(...)` ;
2. `src/tile_entities/slow.rs:354`, dans `tick_slow` (déf. `:343`), appelle
   `advance_town_hall(...)` (déf. `:192`) ;
3. `src/tile_entities/slow.rs:196`, dans `advance_town_hall`, appelle
   `wire_tick::tick_town_hall(...)` (déf. `src/wire_tick/mod.rs:470`) ;
4. `src/wire_tick/mod.rs:487`, dans `tick_town_hall`, appelle `tick_colony(&mut colony, 1)`
   (traduction de `Colony.java:1211`, une fois par tick de niveau).

Qui appelle quoi, dans cette chaîne : `advance_town_hall` jette le `Plan` rendu (`_plan`,
`slow.rs:196`) — l'horloge, l'état et la cadence sont rangés dans le compound de la mairie par
`tick_town_hall`, mais les modules nommés par le `Plan` ne sont pas dispatchés par ce chemin ;
`tick_slow` dispatch ensuite ses propres tranches dues (taverne `:362`, caserne `:371`, tombes
`:380`), voir §6. L'en-tête de `src/wire_tick/child_time.rs:21-23` dit encore l'inverse ; ce
fichier est hors périmètre de ce ticket, la chaîne ci-dessus le supersède.

## 4. Le tick par citoyen tourne en jeu — manque retiré le 11/12/2026

**Fermé :** `src/lib.rs:589` implémente `entity_tick_listened` (le mod demande les ticks) et
`:600` `entity_tick_pre`, qui filtre le type d'entité avant d'appeler `wire_tick::citizen::entity_tick`
(`src/wire_tick/citizen.rs:794`, qui compare le type d'abord et ne touche que les citoyens) ;
`src/lib.rs:16-19` le dit : la paire existe « for one entity type ».

**Reste vrai :** aucun hook ne donne directement **un** citoyen — `general_entity_tick`
(`hooks/general_entity_tick.rs:5-25`) ne voit que les lignes d'entité déclarées par un mod (« Told
only for general entity types: vanilla families tick their own paths », `:19-21`), et le citoyen du
port est un `minecraft:wandering_trader` (`src/lib.rs:31-33`). `entity_tick_pre`
(`hooks/entity_tick_pre.rs:7-26`) est global : il l'est pour **chaque** entité qui tique, chaque tick
(« so keep it cheap », `:19-23`), et il exige en plus `entity_tick_listened`
(`hooks/entity_tick_listened.rs:5-16`) pour être appelé du tout. C'est ce filtre, au `:600`, qui
donne le tick par citoyen.

**Ce que je voulais faire :** ticker les trois cadences de `CitizenAI` (`:65`, `:81-90`, `:92-104`)
depuis le tick de l'entité, comme `EntityCitizen.java:284-287` le fait.

**Ce que le code fait :** `src/wire_tick/citizen.rs` → `tick(&mut CitizenCadence, &mut Machine,
&Situation, Option<Job>)`, qui applique les trois transitions à la machine déjà portée
(`crate::citizens::state::Machine`) et dit lequel des trois pas a tiré. L'hôte l'appelle par citoyen,
à chaque tick de l'entité, via `entity_tick` depuis `src/lib.rs:600`.

## 5. La boucle native route avec position et compound — manque retiré le 11/12/2026

**Faux et retiré :** « la boucle ne garde qu'un compteur ». `src/loops/hut_tick.rs` reçoit un
`BlockEntityTick` et route : `:32` `let pos = tick.pos;`, `:46` `(rule, entity.nbt.clone())`
(la position et le compound sauvé), `:71` l'appel à `wire_tick::hut::route(...)`, `:107`/`:119`
l'application des ordres `AdoptColony`/`ResolveColony`, `:198` l'appel au tick lent, puis `:271`
la réécriture `entity.nbt = data`. Le compteur existe toujours (`:49`
`hut::note_mod_tick(self.dispatched)`), mais en plus du routage, pas à sa place.

## 6. Les pas du tick lent qui manquent encore (quatre), et `ChildTime` avec appelant

`worldTickSlow` (`Colony.java:486-516`) appelle treize choses, dans un ordre qui compte
(`src/wire_tick/mod.rs`, `SlowStep`). Huit ont un module nommé par `SlowStep::module()` et porté
comme règle (Citizens, Visitors, Animals, Events, Buildings, Graves, Reproduction, Quests) —
dans le chemin lent d'aujourd'hui, `tick_slow` ne dispatch que trois d'entre eux, bâtiments d'abord
(`slow.rs:362` taverne, `:371` caserne, `:380` tombes), après `advance_town_hall` (`:354`, §3).
Quatre manquent encore, chacun avec son API bloquante revérifiée le 11/12/2026 :

| Pas | Java | Appelant dans le port | API bloquante — ce qui manque |
| --- | --- | --- | --- |
| `cleanUpBuildings` | `RegisteredStructureManager.java:338-369`, appelé `Colony.java:488` | aucun dans `tick_slow` | Le slot de boucle ne lit aucun état de bloc : le balayage exige `WorldUtil.isBlockLoaded` + `getBlockState(loc).getBlock()` contre `isMatchingBlock` (`:348`), les extensions (`:355`) et les sites de loisir sans `TileEntityDecorationController` (`:363`). Le port a `manager_05::registry::Registry::remove`, pas la boucle. |
| `updateAttackingPlayers` | `Colony.java:492` ; corps `:660-679` | aucun dans `tick_slow` | `visitingPlayers` (`Colony.java:272`), la liste des joueurs visiteurs, n'est portée nulle part : grep `visiting` dans `src/colony/` à zéro, aucun champ. La règle `combat_threat::AttackingPlayers::update_attacking_players` (`registry.rs:416`) prend les visiteurs et les abonnés proches (`:666` chez Java) en arguments — il manque le champ et son écrivain, pas la règle. |
| `processOfflineTime` | `Colony.java:499-511` | aucun dans `tick_slow` | `System.currentTimeMillis()` (`:499`) : une horloge murale absente du SDK. `host/levels.rs:425` (`level_game_time`) et `:432` (`level_day_time`) donnent des ticks de jeu ; le seul millis est `host/client_input.rs:80`, côté client ; aucun `wall_clock` dans `horizon-mod-vocab` (grep à zéro). |
| `updateChunkLoadTimer` | `Colony.java:514` ; corps `:531-570` | aucun dans `tick_slow` | Les tickets existent côté SDK — `host/levels.rs:924` `chunk_set_mod_forced`, `:941` `chunk_set_transient_forced` — et le port ne s'en sert pas (aucun appel `chunk_set_`/`level_tickets` dans `src/` ; seuls ce fichier et le libellé `mod.rs:156` les nomment). Il manque le câblage port : `checkChunkAndRegisterTicket`, `pendingToUnloadChunks`, `forceLoadTimer`. |

**`updateChildTime` — retiré des manques, règle portée, avec appelant en production.** L'ancien «
`additionalChildTime` non porté » était faux : le champ est
`src/colony/colonie.rs:263` (`additional_child_time`, relu/écrit en NBT `:544`/`:485`), la règle
est `src/wire_tick/child_time.rs:43` (`update_child_time`, Java `Colony.java:513` puis
`:616-620`). L'appelant est `tile_entities::slow::advance_child_time` (déf.
`src/tile_entities/slow.rs:230`, import `:55`) : `advance_town_hall` l'appelle à `slow.rs:213`
quand une tranche est due, et `:249`/`:270` appellent `update_child_time` sur le record de
colonie décodé (forme liste des records, puis forme plate). `tick_slow` (déf. `slow.rs:421`)
appelle `advance_town_hall` à `slow.rs:432`, donc le pas `ChildTime` tourne dans le tick lent
de la mairie. La table `SlowStep::module()` nomme cette chaîne dans sa chaîne :
« `tile_entities::slow::advance_child_time` (tick_slow) →
`wire_tick::child_time::update_child_time` ».

## 7. Le contenu des panneaux

**Manque :** `SignBlockEntity.setText` / `SignText`, et le découpage de texte
(`Minecraft.getInstance().font.getSplitter().splitLines(nameText, 60, Style.EMPTY)`,
`TileEntityColonyBuilding.java:485`).

**Où :** `:482-500`.

**Ce que le code fait :** `HutOrder::RefreshSigns` existe, est routé côté client (§8) et nomme son
module ; écrire les quatre lignes est dehors. C'est le même manque que `src/tile_entities/MANQUANT.md`
§14, vu depuis l'aiguillage.

## 8. Une prémisse fausse dans le port, corrigée ici

**`Step::RefreshSigns` n'est pas un pas de serveur.** `TileEntityColonyBuilding.java:470` le
conditionne à `colony instanceof IColonyView`, c'est-à-dire à la copie de **client**. Sur un serveur
dédié, `colony` est une `IColony` et la condition est fausse : un serveur ne rafraîchit jamais les
panneaux.

**Ce que le port disait :** `src/tile_entities/building.rs:66-67` présente `RefreshSigns` comme
« écrire le nom et le niveau du bâtiment sur les panneaux, une fois par seconde », sans le côté.

**Ce que `src/wire_tick/hut.rs` fait :** `HutOrder::RefreshSigns.side()` répond `Side::Client`, et
`route(..., Side::Server)` le retire. Le pas n'est pas supprimé : il est rangé du bon côté, et un
test le prouve dans les deux sens. *(Les deux citations voisines de `building.rs` sont aussi un peu
courtes : `:460-465` pour l'adoption, qui finit à `:467`, et `:513-519` pour le schéma, qui finit à
`:524`. Les lignes exactes sont dans `HutOrder::source()`.)*

## 9. `citizens::state::Machine` ne peut pas porter les deux écrivains de `CitizenAI`

**Manque :** un second écrivain d'état. `src/citizens/state.rs:383-403` (`Machine::decide`)
implémente `decideAiTask` (`CitizenAI.java:112-127`) et écrit `last` **à chaque changement
d'état**. Or `CitizenAI` a deux écrivains : `decideAiTask` écrit `state` **et** `lastState`
(`:124-126`), et `WORK → WORKING` (`:81-90`, un `AITarget` de plus) n'écrit que `state`.

**Conséquence mesurée, pas théorique.** Si `WORK → WORKING` passe par
`Machine::decide`, `last` devient `WORKING` ; la décision suivante rend `WORK`, qui n'est
plus égal à `last`, et le citoyen repart en `WORK` : rebond `WORK ↔ WORKING` toutes les dix
ticks. Java ne le fait pas — `next == lastState` (`:115`) rend `decideAiTask` nul et le
citoyen reste en `WORKING`. Sur cent ticks, le rebond donne **neuf** tics d'IA au lieu de
**vingt** ; c'est ce qu'un test de ce module a mesuré avant correction.

**Ce que je voulais faire :** `Machine::start_working()` (ou un `set_state` qui ne touche pas
`last`), pour que le routeur n'ait qu'un objet à tenir.

**Ce que le code fait :** `src/wire_tick/citizen.rs` → `Citizen`, deux champs (`state`,
`last`) qui sont ceux de `CitizenAI`, avec la **règle de légalité déléguée** à
`CitizenState::may_become` (`src/citizens/state.rs:289-302`). Rien n'est dupliqué d'autre que
le compteur de `lastState`.

## 10. `has_blueprint` n'a aucune clé dans le compound

**Manque :** le fait « un schéma asynchrone est arrivé » (`pendingBlueprintFuture.isDone()`,
`TileEntityColonyBuilding.java:513`). Un `Future` n'est pas une donnée sauvée : aucune clé NBT ne le
porte, ni dans `BuildingEntity::merge` (`src/tile_entities/building.rs`, cinq clés : `colony`,
`mirror`, `pack`, `path`, `type`), ni dans `hut::initial_data` (`src/hut.rs`, cinq autres : `style`,
`mirror`, `blueprint`, `level`, `hired`). La clé `blueprint` est un **nom de schéma par défaut**, pas
un drapeau « chargé » : la lire comme `has_blueprint` appliquerait un schéma à chaque tick.

**Ce que le slot fait :** `HutFacts::has_blueprint = false`, donc `ApplyBlueprint` n'est jamais routé.
Il faudra une clé de port (par exemple `blueprintReady: byte`) écrite par le chargeur asynchrone,
puis effacée par `ApplyBlueprint`.

## 11. Les panneaux n'ont pas de clé non plus

**Manque :** `SignBlockEntity.setText` / `SignText` (`:470-505`), et le texte découpé par la police
(`Minecraft.getInstance().font.getSplitter()`, `:485`). Le compound de la hutte ne porte ni les quatre
lignes, ni la position des panneaux (`getWorldTagNamePosMap()`, `:478`). `RefreshSigns` est de côté
`Side::Client` et n'est donc pas routé par `route(..., Side::Server)` ; il n'y a rien à écrire dans
`entity.nbt` même côté client.

**Ce que le port fait :** l'ordre reste routé et nommé (`HutOrder::RefreshSigns`), et
`src/tile_entities/MANQUANT.md` §14 porte le panneau. Aucune clé n'est inventée.

## 12. Ce que j'ai regardé et qui n'était pas nécessaire

- **`block_entity_client_tick`** (`hooks/block_entity_client_tick.rs`) : inutile ici, la colonie et
  ses règles sont côté serveur.
- **`random_tick`** (`hooks/random_tick.rs`) : le tick aléatoire d'un bloc n'est pas le tick d'une
  block entity ; `TileEntityCompostedDirt` (`:71`) s'en sert pour autre chose, et c'est
  `src/tile_entities/composted_dirt.rs` qui le porte.
- **`inventory_tick`** (`hooks/inventory_tick.rs`) : le tick d'un conteneur, pas d'une hutte.
