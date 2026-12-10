# Ce qui manque au moteur pour brancher le tick, et ce que je voulais faire

Chaque ligne : **ce qui manque**, **où je l'ai rencontré** (fichier et ligne consultés), et **ce que
le code fait à la place**. Aucune de ces lignes n'est « pas eu le temps » : toutes sont une API
absente du SDK, ou une souscription qui vit hors de `src/wire_tick/`.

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

## 2. La Part de la hutte ne souscrit pas `block_entity_tick`

**Manque :** `src/hut.rs:104-114` n'implémente que `block_entity` (le compound initial). Le hook
`block_entity_tick` n'est pas implémenté, et `block_entity_ticks` non plus.

**Ce que je voulais faire :** que `Hut::block_entity_tick` appelle
`ported_minecolonies::wire_tick::hut::route(...)` avec `event.nbt` lu par
`BuildingEntity::from_compound`, puis applique les ordres, et que `block_entity_ticks` réponde
`event.ticks = true`.

**Ce que le code fait à la place :** `src/wire_tick/hut.rs` porte le corps complet de ce hook —
l'ordre des gestes, leur côté, la source de chacun — et se termine sur `Vec<Routed>`. La souscription
`block_entity_tick` (`src/hut.rs`) n'est toujours pas écrite ; c'est le **slot natif**
`src/loops/hut_tick.rs` qui appelle `route(...)` et applique `AdoptColony` / `ResolveColony` dans le
compound, un seul chemin par tick (la Part ne déclare que `block_entity_ticks`).

**La ligne exacte à ajouter** (elle n'est pas posée ici parce qu'elle n'est pas dans mon dossier) :

```rust
#[mod_api::horizon_part]
impl BlockEntityPart for Hut {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let entity = BuildingEntity::from_compound(&event.entity.data_nbt()); // lecture à adapter
        for routed in wire_tick::route(&entity, host.level_game_time(), facts, Side::Server) {
            // appliquer selon routed.order
        }
    }
}
```

La lecture du compound dans l'événement est la seule inconnue : `BlockEntityTickEvent` porte
`entity: ModBlockEntityView` (`generated/mod_api_generated.rs:9650-9654`) et c'est cette vue qui
donne `nbt` / `items` / `data` ; je ne l'ai pas appelée depuis `src/wire_tick/` pour ne pas dépendre
de `mod_api` dans un module de règles.

## 3. Pas de tick par colonie, donc `tick_colony` est une fonction

**Manque :** un hook « la colonie X tique ». Il n'y en a aucun.

- `server_tick` (`hooks/server_tick.rs:6-18`) est global et **sans niveau** : « which level
  `self.world` holds here is not defined » (`:9-12`).
- `level_tick_pre` / `level_tick_post` (`hooks/level_tick_pre.rs:6-13`) donnent un niveau, pas une
  colonie.
- Rien dans `host/services.rs`, `host/levels.rs` ni `host/block_entities.rs` n'énumère « les block
  entities d'une colonie ».

**Ce que je voulais faire :** un hook par colonie, ou au moins une requête « les huttes de cette
colonie » pour que la colonie puisse se ticker elle-même.

**Ce que le code fait :** `src/wire_tick/mod.rs` → `tick_colony(&mut ColonyTick, delta)`, appelable
par un hôte, qui avance l'horloge, fait tirer la cadence et rend un `Plan` (les pas qui ont tiré, le
module à appeler pour chacun, et l'état final). C'est la traduction de
`Colony.java:1211` (`colonyStateMachine.tick()`, une fois par tick de niveau).

## 4. Pas de tick par citoyen

**Manque :** un hook qui donne **un** citoyen.

- `general_entity_tick` (`hooks/general_entity_tick.rs:5-25`) ne voit que les lignes d'entité
  déclarées par un mod : « Told only for general entity types: vanilla families tick their own paths »
  (`:19-21`). Le citoyen du port est un `minecraft:wandering_trader` (`src/lib.rs:31-33`).
- `entity_tick_pre` (`hooks/entity_tick_pre.rs:7-26`) est global : il l'est pour **chaque** entité qui
  tique, chaque tick (« so keep it cheap », `:19-23`), et il exige en plus
  `entity_tick_listened` (`hooks/entity_tick_listened.rs:5-16`) pour être appelé du tout.

**Ce que je voulais faire :** ticker les trois cadences de `CitizenAI` (`:65`, `:81-90`, `:92-104`)
depuis le tick de l'entité, comme `EntityCitizen.java:284-287` le fait.

**Ce que le code fait :** `src/wire_tick/citizen.rs` → `tick(&mut CitizenCadence, &mut Machine,
&Situation, Option<Job>)`, qui applique les trois transitions à la machine déjà portée
(`crate::citizens::state::Machine`) et dit lequel des trois pas a tiré. L'hôte l'appelle par citoyen,
quand il veut.

## 5. La boucle native ne donne pas la block entity

**Manque :** `src/loops/hut_tick.rs:15-24` reçoit un `BlockEntityTick` mais n'en garde qu'un
compteur (`hut::note_mod_tick(self.seen)`). Le slot ne dit ni la position ni le type.

**Ce que je voulais faire :** router dans le slot.

**Ce que le code fait :** rien de plus ici — `src/loops/` n'est pas mon dossier. Mais ce n'est plus
un manque du SDK : `block_entity_tick` (§1) donne la position et le compound, donc la boucle native
n'a plus besoin de porter l'aiguillage. Le point 2 est la vraie action.

## 6. Les huit pas du tick lent qui n'ont pas de module

`worldTickSlow` (`Colony.java:486-516`) appelle treize choses, dans un ordre qui compte
(`src/wire_tick/mod.rs`, `SlowStep`). Cinq n'ont pas de module dans le port :

| Pas | Ligne | Ce qui manque |
| --- | --- | --- |
| `cleanUpBuildings` | `:488` | le balayage complet de `RegisteredStructureManager.cleanUpBuildings:338` (le port a `manager_05::registry::Registry::remove`, pas la boucle de nettoyage) |
| `updateAttackingPlayers` | `:492` | `Colony.visitingPlayers` et `Colony.java:660-700` : la liste des joueurs visiteurs n'est portée nulle part |
| `processOfflineTime` | `:499-511` | `System.currentTimeMillis()` : une horloge murale. Le port a `level_day_time` et rien d'autre ; le SDK ne donne pas l'heure de la machine (`host/levels.rs`, aucun `wall_clock`) |
| `updateChildTime` | `:513` | `additionalChildTime` / `maxAdditionalChildTime` (`Colony.java:616-620`) ne sont pas portés |
| `updateChunkLoadTimer` | `:514` | `checkChunkAndRegisterTicket` / `pendingToUnloadChunks` (`Colony.java:527-570`). Le SDK a des tickets (`host/players.rs:933-945`, `level_tickets`), le port ne les utilise pas encore |

Les huit autres ont un module, nommé par `SlowStep::module()`.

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

## 13. `pathfinding_api::navigator::Installed` n'a aucun appelant : le tick citoyen désigné, et les faits qui manquent pour y brancher `admit` (T-0155)

**Appelant désigné.** Le seul tick citoyen réel du port : `lib.rs:519-525`
(`entity_tick_pre` → `wire_tick::citizen::entity_tick`, `citizen.rs:689`), dont le pas
`JobAi` (`CitizenAI.java:92-104`, tous les 5 ticks) passe par
`Saved::job_ai_reporting` (`citizen.rs:505-522`). C'est là que Java atteint le
navigateur : les IA de métier appellent `EntityNavigationUtils.walkToPos`
(`EntityNavigationUtils.java:154-184`, `nav.walkTo(...)` `:180`), et
`MinecoloniesAdvancedPathNavigate.walkTo` (`:552-562`) construit un
`PathJobMoveToLocation(start, desiredPos)` puis appelle
`setPathJob(job, desiredPos, speed, safe)` (`:273-278`, départ lu `job.getStart()`
`:310`, exécution remise à l'exécuteur `:348-349`).

**Le manque, mesuré.** `grep -rnF 'pathfinding_api::' src` hors `src/pathfinding_api/`
ne rend que la déclaration `src/lib.rs:184` (`pub mod pathfinding_api;`) : aucun
appelant runtime. Et ce tick-ci ne peut pas en devenir un aujourd'hui, faute des
quatre faits que `admit` exige :

1. **Ni position, ni destination.** Un hook n'a que `ServerHost` :
   `entity_block_position` est une méthode de backend, pas de l'API remise à un mod
   (doc de `situation()`, `citizen.rs:708-721` ; le tick lit
   `Situation::worker([0, 0, 0])`). L'`Outcome` du pas de métier
   (`ai/worker.rs:693-700`) ne porte que `state`/`fired`/`refusal` — aucun `Pos`
   de marche : le `walkTo` des faits (`ai/facts.rs`) reste un booléen par défaut.
2. **Pas de `Cells`.** Les gardes d'admission lisent les chunks chargés du départ
   et de la destination (`navigation::Admission::admit`) ; le tick n'a aucun fait
   de monde (`WorldFacts::default()`, `citizen.rs:518`).
3. **Aucun `Installed` persistant.** `Saved` (`citizen.rs:362-381`) tient
   `state`/`last`/`cadence`/`job`/`worker`/`unported` dans l'attachement
   `CITIZEN` ; ni l'`Admission` (pause, goal sûr, heuristique) ni l'échelle de
   blocage n'y ont de champ, et aucun codec ne les sérialise.
4. **Pas de monde à passer au job.** `WalkJob::run` exige le `WorldView` de
   l'appelant (l'`IPathJob` du port ne lit jamais le monde) ; le tick n'en a pas.

**Ce qu'il faudrait (ticket de branchement, `owns` à élargir).**
`src/wire_tick/citizen.rs` (l'appelant et `Saved`), plus `src/lib.rs` seulement si
les faits de position/monde deviennent lisibles depuis `ServerHost`. `pathfinding_api`
n'a **rien à ajouter** : pas de nouvel API — l'appelant construit la demande depuis
son job (`Demand { start: job.start(), destination, speed, standing, home,
safe_destination }`, `job.getStart()`=`IPathJob.java:33`) et appelle le `Navigator::admit`
existant, puis court `WalkJob::run` (synchrone, là où Java remet le job à
l'exécuteur `:348-349`) et rend le `Calculated` à `after_calculation`.

**Ce que le code fait à la place.** Rien, et c'est voulu : aucun appel inventé
avec des faits fabriqués (`[0, 0, 0]` comme départ serait un appel creux). T-0155
se termine donc par le fallback de son ticket (`TICKET.md:19`) : ce manque est
inscrit ici, l'effet en jeu n'est pas constatable tant que ce tick n'a pas les
faits 1–4, et `nomme_dehors` de `pathfinding_api` reste à 0.
