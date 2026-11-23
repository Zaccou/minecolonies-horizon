# TRANCHE — le bloc de hut, son contenu, et un citoyen qui marche

**La plus petite chose qui se tienne debout contre l'API d'aujourd'hui, et ce qu'elle n'utilise pas.**

| | |
|---|---|
| Catalogue d'API mesuré | `/workspace/horizon-f` @ `1151e8d700` (15/11/2026) — `crates/horizon-mod-vocab/src/hooks/` : **720 fichiers**, `host/` : **43** |
| Réserve : l'arbre est **sale** | 18 fichiers modifiés non commités (branche `issue-3271-per-entity-tick`, travail #795/#3271 d'une autre session). Aucun hook cité ici n'est dans ce diff ; les lignes de `hooks/entity_tick_pre.rs` peuvent bouger, celles des autres non. |
| Contenu déjà écrit | `/workspace/port-minecolonies` (`ported_minecolonies`, 2 blocs de contenu pur, `README.md` + `TRI.md`) |
| Sources Java | `/workspace/minecolonies-src` @ `3438c06f` |
| Portée | Document de conception. Aucun code Rust, aucune compilation, aucun accès réseau. |

**Une phrase.** La tranche tient en **5 hooks** (`block_entity`, `right_click_block`, `register_commands`,
`run_mod_command`, `entity_join_level`) et **zéro hook de tick** : le bloc garde ses données dans son
compound sauvegardé, s'ouvre sur un conteneur que le moteur affiche déjà, et le citoyen est un
`minecraft:wandering_trader` déguisé qui reçoit un `mob_move_to` à son arrivée. Elle n'exerce **aucun**
des quatre verrous, et elle ne demande **aucune** surface d'API nouvelle.

---

## 0. Les cinq capacités, et où chacune atterrit

| Capacité du brief | Ce qui la porte | Coût par tick |
|---|---|---|
| **se pose** | bloc de contenu + type de block entity déclaré en code, `.blocks(&["hut"])` | 0 |
| **garde ses données** | `block_entity` (compound initial) puis écritures par handle (`block_entity_merge_data`) | 0 |
| **s'ouvre d'un clic droit** | `right_click_block` → `player_open_menu`, sur un conteneur déclaré (`block_container` + `menu/*.json`) | 0 |
| **un citoyen apparaît** | `run_mod_command` → `level_spawn_mob` (type de contenu copiant `minecraft:wandering_trader`) | 0 |
| **et marche** | `entity_join_level` → `mob_move_to` | 0 |

Aucune machine à états, aucun tick, donc **aucun coût par entité par tick** : c'est ce qui distingue cette
tranche du prototype décrit dans `/workspace/inventaire/TRANCHE_VERTICALE.md`, qui pilotait le citoyen depuis
`entity_tick_pre` global.

---

## 1. Ce qu'elle utilise de l'API existante, méthode par méthode

### 1.1 Les hooks

| Hook | `side` | `contract` / `out` | `scope` / `key` | Ce que la tranche en fait | `fichier:ligne` |
|---|---|---|---|---|---|
| `block_entity` | both | `replace` / `entity` (le `Compound` initial) | `block_entity` / `block` | données initiales du hut : `style`, `mirror`, `blueprint`, `level`, `hired` | `crates/horizon-mod-vocab/src/hooks/block_entity.rs:13-22` |
| `right_click_block` | both | `cancel` / `canceled` (+ `cancellation_result`) | global | clic droit main vide sur le hut → ouvrir le menu, `Success` pour consommer le clic | `crates/horizon-mod-vocab/src/hooks/right_click_block.rs:38-45` |
| `register_commands` | server | `collect` / `commands` | global | déclarer `/mcproto hire <pos>` — le levier *sans client* | `crates/horizon-mod-vocab/src/hooks/register_commands.rs:19-25` |
| `run_mod_command` | server | `cancel` / `ran` | global | exécuter `hire` : spawn + écriture du compound + nom | `crates/horizon-mod-vocab/src/hooks/run_mod_command.rs:11-17` |
| `entity_join_level` | server | `cancel` / `canceled` | global | à l'arrivée du citoyen : retirer les goals, persister, nommer, `mob_move_to` | `crates/horizon-mod-vocab/src/hooks/entity_join_level.rs:48-55` |

Signature du clic, telle que la page Hook notes la donne :
`right_click_block(click, use_block, use_item, cancellation_result, canceled)`, `click` étant un
`BlockClick` (`side`, `dimension`, `pos`, `hit`, `hand`, `stack`, `player`, `player_entity_id`) —
`crates/horizon-mod-vocab/src/hooks/notes.rs:436-443` et
`crates/horizon-mod-vocab/src/block/types.rs:423-440`.

Trois faits de contrat qui décident la conception :

- `right_click_block` tire **avant** l'usage du bloc et celui de l'item
  (`crates/horizon-mod-vocab/src/hooks/right_click_block.rs:5-11`). Annuler avec `Success` « ends it as used »
  (`crates/horizon-mod-vocab/src/hooks/right_click_block.rs:16-20`), donc le clic ne part pas ensuite vers un `useWithoutItem` du template.
- `entity_join_level` est un hook à `cancel`, mais la tranche ne l'annule jamais : elle s'en sert comme
  d'une **notification** d'arrivée, seule fenêtre où le mob est déjà dans les listes du niveau
  (`crates/horizon-mod-vocab/src/hooks/entity_join_level.rs:20-32`).
- `block_entity` est keyé sur le **bloc**, pas sur l'état : passer le hut de `facing: north` à
  `facing: east` change l'état et **garde l'entité** avec ses données
  (`docs/modding/src/how-to/world/machine-menu-data.md:18-20`). C'est ce qui rend `facing` compatible avec
  « garde ses données ».

### 1.2 Les méthodes d'hôte

Toutes sont `#[access(WorldOnly)]`, c'est-à-dire appelables depuis un hook qui tire dans un monde — ce que
font les cinq hooks ci-dessus.

**Déclaration des types (une fois, dans `Hooks::register`)**

| Méthode | Contrat | `fichier:ligne` |
|---|---|---|
| `Registrar::block_entity_type(id)` → `BlockEntityTypeBuilder` | type de block entity possédé par le mod ; **« Builds one mod block entity type during registration on native and wasm »** | `crates/horizon-mod-vocab/src/parts/block_entities.rs:141-148`, `crates/horizon-mod-vocab/src/block/block_entity_type.rs:124-126` |
| `.blocks(&["hut"])` | les blocs qui peuvent porter le type ; le bloc peut être déclaré plus tard | `crates/horizon-mod-vocab/src/block/block_entity_type.rs:133-139` |
| `.build()` | rend la clé typée, possède l'id de sauvegarde et le type réseau | `crates/horizon-mod-vocab/src/block/block_entity_type.rs:147-156` |
| `Registrar::block_entity_part(&kind, part)` | attache la `BlockEntityPart` (fabrique + `menu_button` plus tard) | `crates/horizon-mod-vocab/src/parts/block_entities.rs:151-157` |
| `DefaultCapabilitiesRegistrar::block_container(&block, ModContainer{…})` | déclare les slots, les faces, entrées/sorties **et le nom du menu** | `crates/horizon-mod-vocab/src/parts/default_capabilities.rs:32-47` |
| `ModContainer { slots, faces, inputs, outputs, menu }` | `menu : Option<String>` nomme le type de menu montré à l'usage | `crates/horizon-mod-vocab/src/item/containers.rs:200-215` |

**Lecture et écriture des données du hut**

| Méthode | Contrat | `fichier:ligne` |
|---|---|---|
| `Host::level(dimension) -> Option<LevelRef>` | la `LevelRef` à partir du nom de dimension | `crates/horizon-mod-vocab/src/host/entities.rs:39` |
| `Host::block_entity(level, pos) -> Option<BlockEntityRef>` | trouve l'entité d'un chunk chargé | `crates/horizon-mod-vocab/src/host/block_entities.rs:10-11` |
| `Host::block_entity_identity(level, pos)` | le même handle **y compris pendant le tick de l'entité**, quand `block_entity` ne lit plus | `crates/horizon-mod-vocab/src/host/block_entities.rs:12-18` |
| `BlockEntityRef::data(host)` | `saveWithoutMetadata` — relire ce qui est sauvegardé | `crates/horizon-mod-vocab/src/host/block_entities.rs:54-58` |
| `BlockEntityRef::merge_data(host, Compound)` | équivalent `/data merge block`, **`setChanged` + `sendBlockUpdated` compris** ; rollback en transaction | `crates/horizon-mod-vocab/src/host/block_entities.rs:107-120` |
| `BlockEntityRef::set_changed(host)` | marque le chunk + notifie les comparateurs | `crates/horizon-mod-vocab/src/host/block_entities.rs:131-139` |
| `BlockEntityRef::data_slots(host)` | instantané des data slots du menu (ce que lit un écran) | `crates/horizon-mod-vocab/src/host/block_entities.rs:79-83` |

**Le clic droit**

| Méthode | Contrat | `fichier:ligne` |
|---|---|---|
| `Players::acting_player()` | le joueur dont l'état est échangé **dans** `right_click_block` — c'est ainsi qu'on obtient un `PlayerRef` | `crates/horizon-mod-vocab/src/hooks/notes.rs:423-424` |
| `ServerHost::player_open_menu(player, entity)` | `ServerPlayer.openMenu` ; `Ok(false)` si le bloc n'est **pas un fournisseur de menu** | `crates/horizon-mod-vocab/src/host/players.rs:617-626` |
| `MenusServerHost::open_menu(uuid, rows, title, items, replace)` | variante « coffre » 1-6 rangées, items en valeur (pas adossée au bloc) | `crates/horizon-mod-vocab/src/host/menus.rs:4-27` |

Le nom de menu déclaré dans `ModContainer.menu` est résolu **côté moteur** par
`mod_menu()` : d'abord la table vanilla `MOD_MENUS`, puis le type de menu de contenu
(`horizon_client::containers::mod_menu_type`) — `crates/horizon-client/src/game/native_hooks/shared.rs:3433-3439`.
C'est ce qui fait qu'un fichier `data/minecolonies/horizon/menu/hut.json` suffit à nommer le menu ; le
dossier accepté est `menu/` et non `menu_type/`, avec la liste fermée des genres de contenu à
`crates/horizon-mod-package/src/content.rs:1178-1196`.

**Le citoyen**

| Méthode | Contrat | `fichier:ligne` |
|---|---|---|
| `ServerHost::level_spawn_mob(level, kind, pos, reason)` | `EntityType.spawn` avec raison ; `entity_constructing`, `finalize_spawn`, `entity_join_level` ; **non persistant**, comme un spawn naturel | `crates/horizon-mod-vocab/src/host/levels.rs:795-816` |
| `ServerHost::summon(dimension, kind, pos, nbt)` | `/summon` avec son compound (`PersistenceRequired`, `CustomName`, `Tags`) | `crates/horizon-mod-vocab/src/host/entities.rs:53-63` |
| `SpawnReason::Command` | la raison qui correspond à un `/summon` | `crates/horizon-mod-vocab/src/world/types.rs:836-837` |
| `Host::entity(id) -> Option<EntityRef>` | l'id rendu par `entity_join_level` devient un handle | `crates/horizon-mod-vocab/src/host/entities.rs:14` |
| `Host::mob(entity) -> Option<MobRef>` | le handle mob | `crates/horizon-mod-vocab/src/host/mobs.rs:12` |
| `MobRef::goals(host)` | tous les goals du sélecteur, priorité + id + actif | `crates/horizon-mod-vocab/src/host/mobs.rs:50-54` |
| `MobRef::remove_goal(host, id)` | `removeAllGoals` par genre ; un goal en cours est arrêté d'abord | `crates/horizon-mod-vocab/src/host/mobs.rs:278-287` |
| `MobRef::set_persistence_required(host)` | le mob ne despawne plus | `crates/horizon-mod-vocab/src/host/mobs.rs:401` |
| `EntityRef::set_custom_name(host, …)` | nom lisible, avec l'option de visibilité | `crates/horizon-mod-vocab/src/host/entities.rs:567-577` |
| `MobRef::move_to(host, at, speed)` | `PathNavigation.moveTo` : `true` si un chemin a démarré | `crates/horizon-mod-vocab/src/host/mobs.rs:296-300` |
| `EntityRef::position(host)` | la position de départ du citoyen, pour calculer la destination | `crates/horizon-mod-vocab/src/host/entities.rs:153` |

**Le type de citoyen** est un fichier de contenu, pas du code :
`{"template": "minecraft:wandering_trader", "attributes": {"minecraft:max_health": 20.0, "minecraft:movement_speed": 0.25}}`
— le template est **obligatoire** (`crates/horizon-mod-package/src/content/entity_type.rs:15-16`) et
`minecraft:wandering_trader` est l'un des six templates vivants
(`crates/horizon-mod-package/src/content.rs:745-752`), celui « dont le comportement est entièrement fait
de goals » (`crates/horizon-mod-package/src/content.rs:741-742`). Les attributs ne peuvent surcharger que des clés que le template
possède déjà (`crates/horizon-mod-package/src/content/entity_type.rs:29-34`).

### 1.3 Ce que la tranche ne touche pas, volontairement

| Non utilisé | Pourquoi |
|---|---|
| `block_entity_tick` (`crates/horizon-mod-vocab/src/hooks/block_entity_tick.rs:24-31`) | rien en la tranche n'a besoin de ticker. C'est la différence de coût avec le prototype `entity_tick_pre`. |
| `block_entity_update_tag` (`crates/horizon-mod-vocab/src/hooks/block_entity_update_tag.rs:13-21`) | le client n'a rien à lire : le menu est **serveur**. Un GUI client (le vrai modèle de MineColonies) l'exigera. |
| `stateful_block_entity` (`crates/horizon-mod-vocab/src/hooks/stateful_block_entity.rs:9-17`) | la **création** ne dépend d'aucune propriété d'état : le compound initial est le même pour les quatre `facing`, donc la fabrique keyée sur le bloc (`block_entity`, `key = "block"`) suffit. |
| `menu_button` (`crates/horizon-mod-vocab/src/hooks/menu_button.rs:8-15`) | voir le manque **M1** : un bouton n'existe que dans un écran déclaré par `native_screen`. La tranche engage par commande. |
| `mod_container_viewers` (`crates/horizon-mod-vocab/src/hooks/mod_container_viewers.rs:14-19`) | compter les ouvreurs ne sert qu'à animer un couvercle. |
| `on_block_placed_by` (`crates/horizon-mod-vocab/src/hooks/on_block_placed_by.rs:25-39`) | c'est un hook d'**`ItemPart`** (`scope = "item"`, `key = "stack"`), pas du bloc : il faudrait une seconde Part pour écrire au moment de la pose. La fabrique `block_entity` écrit déjà les valeurs initiales. |

---

## 2. Ce qu'elle n'utilise pas, et pourquoi

Les quatre verrous du dossier d'inventaire. **Deux attendent un arbitrage qui n'arrivera peut-être
jamais** (le fork `arismoko/horizon` annonce l'arrêt de son développement et le report upstream dans
`horizon-rust/horizon#16941`) ; deux sont des manques ordinaires, plus anciens.

### 2.1 Le calcul hors thread serveur + l'instantané de chunks (#4416) — **arbitrage attendu**

Rien dans la tranche ne calcule : elle délègue tout chemin à la navigation vanilla, sur le thread
serveur. Ce qui manque est une paire : un pool de jobs possédé par le monde et une vue de chunks
immuable qu'un job lirait sans `Host`. État mesuré :

- `schedule_task` existe mais **le callback tourne sur le thread serveur**
  (`crates/horizon-mod-vocab/src/host/mod_state.rs:65`, `crates/horizon-mod-vocab/src/hooks/scheduled_task.rs:16`) :
  il achète un report, pas de la concurrence.
- les lectures de blocs existent et sont **vivantes** : `LevelsBackend::level_block_state`,
  `level_block`, `level_block_property` — `crates/horizon-mod-vocab/src/host/levels.rs:304-331` — et un
  `ChunkRef` gardé après déchargement « may be kept after unloading; reads resolve it again » 
  (`crates/horizon-mod-vocab/src/world/types.rs:440`). Aucune forme de lecture immuable.
- pas de `host/jobs.rs`, pas de `world/chunk_snapshot.rs` dans l'arbre.

**Ce que la tranche fait sans lui :** un `mob_move_to` de 8 blocs sur du plat. Pas de A*, pas de copie de
chunks, pas de budget, pas d'annulation.

### 2.2 Le type vivant avec physique, tracking et renderer (#4417) — **arbitrage attendu**

Le citoyen est la **classe du wandering trader**. Il a donc la physique, le tracking et le modèle du
template gratuitement — c'est exactement ce que le déguisement achète, et exactement ce qui trahit :

- `move_entity` d'un rang générique est « a plain displacement », sans gravité ni fluide ni collision
  (`crates/horizon-client/src/game/entities/general.rs:1034-1035`) et son `selector_target` répond `None`
  (`:1057`).
- les lignes génériques n'ont **aucune route de renderer** : `register_entity_renderers` dit qu'elles
  « will register the same way » plus tard (`crates/horizon-mod-vocab/src/hooks/register_entity_renderers.rs:69`,
  hook à `:75-80`).
- les données de classe et la synchro suivent le template, pas le type du mod
  (`crates/horizon-client/src/mobs/species.rs:6-18`).

**Ce que la tranche fait sans lui :** un type de contenu copié sur `minecraft:wandering_trader`
(`crates/horizon-mod-package/src/content.rs:745-752`), rendu et tracké comme son template, privé de ses
goals à l'arrivée. Pas de modèle de citoyen, pas de bras qui bougent, pas de nom propre en data
d'entité.

### 2.3 La navigation par type d'entité (#4410) — contourné par le plat, pas résolu

`crates/horizon-mod-vocab/src/host/mobs.rs` s'arrête à `move_to` (`:296-300`), `move_to_path`
(`:325-331`), `stop` (`:336`), `set_navigation_speed` (`:344`) : aucun fournisseur de
`PathNavigation` ni de `NodeEvaluator`.
Le jour où le citoyen doit monter une échelle, ouvrir une porte ou traverser de l'eau, la tranche
s'arrête net.

### 2.4 Le tick d'IA par entité côté serveur (#3271) — en cours, pas livré

`entity_tick_pre` est encore **global** côté serveur : « this runs for every ticking entity each tick, so
keep it cheap » (`crates/horizon-mod-vocab/src/hooks/entity_tick_pre.rs:19`), et la branche
`issue-3271-per-entity-tick` de cet arbre ne livre que la moitié client
(`RAPPORT_3271.md`, §« Résumé honnête »). `general_entity_tick` est par entité mais réservé aux rangs
génériques, pas aux mobs (`crates/horizon-mod-vocab/src/hooks/general_entity_tick.rs:19-26`).

**Ce que la tranche fait sans lui :** elle ne tick rien. Zéro hook dans la passe de tick. C'est plus
strict que « contourner » : elle n'a pas de boucle.

---

## 3. Ce qui manque quand même

Trois manques réels, aucun bloquant **maintenant**, chacun avec ce qu'il bloquerait plus tard.

### M1 — Un bouton dans un menu de mod n'a aucune déclaration de contenu

`MenuType` ne porte que `slots`, `data_slots`, `results`, `crafting`, `links`
(`crates/horizon-mod-package/src/content.rs:772-793`). Aucun champ « bouton ». Le moment serveur
`menu_button` existe (`crates/horizon-mod-vocab/src/hooks/menu_button.rs:8-15`) mais rien dans le contenu ne peut le déclencher :
`screen_click` est le seul chemin qui pose un id de bouton
(`docs/fabric-ledger.md:715`, entrée `screen_click`), et il n'est demandé que pour un écran de mod.

*Ce que ça bloquerait plus tard :* **toute** l'interface BlockUI de MineColonies — 47 fenêtres,
22 307 lignes (`/workspace/inventaire/INVENTAIRE_MINECOLONIES.md`, §2, ligne « Interface »). La tranche engage le
citoyen par `/mcproto hire <pos>` et ne paie donc rien. Le premier bouton coûtera le trio
`native_screen` + `screen_draw` + `screen_click`.

### M2 — La disposition des slots d'un menu de mod n'est pas déclarable

Le type de menu déclare un **nombre** de slots, pas des **positions**. Seul `native_screen` place les
slots (`docs/fabric-ledger.md:713`, entrée `screen` : « to return a `Screen` layout whose hidden slots
the server also honours »). Sans lui, le client montre l'écran conteneur du moteur
(`crates/horizon-client/src/game/network/lan_actions/menus.rs:96-97` puis `Slots::Block(pos)`).

*Ce que ça bloquerait plus tard :* un GUI de hut qui ressemble à une hut. La tranche montre un conteneur
9 slots anonyme et l'assume.

### M3 — Le write-back d'un `ModBlockEntity` mutable hors `block_entity_tick` n'est pas écrit

`block_entity_tick` a son contrat de retour explicite (`BlockEntityTickReply::Changed` / `Unchanged`,
`crates/horizon-mod-vocab/src/hooks/block_entity_tick.rs:8-16`) et c'est le seul endroit où il est écrit
que les éditions de `event.entity` sont reprises. Ailleurs, la mutation est montrée sans engagement :
`event.entity.data.push(9)` dans un `menu_button` de fixture
(`crates/horizon-mod-api-gen/dispatch-tests/src/fixtures/shared.rs:375-380`), sans phrase sur la
persistance.

*Ce que ça bloquerait plus tard :* rien, parce que la tranche **contourne** : elle écrit par le handle
(`block_entity_merge_data`, `crates/horizon-mod-vocab/src/host/block_entities.rs:107-120`, qui fait `setChanged` et
`sendBlockUpdated`), jamais par `event.entity`. **À vérifier** en jeu : qu'un `menu_button` écrivant
`event.entity.nbt` persiste — le jour où on voudra économiser l'appel au handle.

### Ce qui n'est pas un manque, et qu'il ne faut pas aller chercher

- **Ouvrir un menu de bloc depuis un clic** : le moteur le fait déjà tout seul pour un conteneur de mod
  qui déclare un `menu` (`open_mod_menu`, `crates/horizon-client/src/game/native_hooks/shared.rs:2916-2932`,
  appelé à `crates/horizon-client/src/game.rs:3954`). La tranche garde quand même `right_click_block`
  pour que le comportement soit **explicite et testable**, mais la simplification est possible. **À
  vérifier en jeu** : qu'un clic droit de joueur atteint réellement cette branche — les seuls appelants
  non-test trouvés dans l'arbre sont le verbe `use` du contrôleur d'agent
  (`crates/horizon-client/src/game/runtime/station_control.rs:108-114`).
- **Déclarer le type de block entity** : c'est du code (voir `PREREQUIS.md`), pas de la surface d'API.
  Les quatre primitives existent et sont **déjà** utilisées par des tests du dépôt :
  `crates/horizon-client/src/game/native_hooks/shared.rs:3754-3800`.
- **Sauvegarder les données du bloc** : `behaviour:block_entity_templates` garantit qu'un bloc dont le
  type est déclaré gagne son propre type, même si son template a un block entity vanilla
  (`crates/horizon-mod-vocab/behaviours/block_entity_templates.toml`, pinné par
  `block_entity_ticks.rs::vanilla_template_membership_creates_ticks_and_saves`).
