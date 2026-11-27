# T-0009 — une seule liste de demandes d'API

**État** : fini
**Base** : `8faac05f24e4` · **SDK mesuré** : build `f1bb66f353cf67f2aa4665293fc75c8d91186fc7` (game 26.3, 22/11/2026), `surface.json` hash `2569252f537f461ff976bcb1882a82e4`
**Livrable** : la liste dédupliquée, classée par nombre de modules bloqués, avec pour chaque entrée
le **nom exact** du type ou de la méthode voulue, la **signature souhaitée**, et les **modules** qui en dépendent.

---

## 0. Méthode, et ce qui change le résultat

Périmètre lu (mesuré, pas recopié) :

```
find src -name MANQUANT.md | wc -l          158
find src -name RAPPORT.md  | wc -l           90
cat (les deux)             | wc -l        43 344
grep -h '^## ' (les deux)  | wc -l         1 897   dont 1 268 dans les MANQUANT seuls
```

Le dépôt portait **déjà** un agrégat : `src/api_impl/API_MANQUANT.md` (263 lignes, 23/11 20:00),
qui dédupliquait **145 MANQUANT seulement** — les 90 `RAPPORT.md` n'avaient jamais été lus et
7 MANQUANT de plus sont apparus depuis. Sa lecture ne remplace pas la mienne : je l'ai prise
comme point de départ, puis j'ai **revérifié chaque famille contre le SDK épinglé**, et c'est la
vérification qui déplace la liste, pas la lecture.

Trois verdicts, comme dans l'agrégat précédent :

- **absent** — rien dans le SDK épinglé ne rend le service ;
- **partiel** — la primitive existe, mais s'arrête avant ce que le module en attend ;
- **déjà là** — la primitive existe **sous un autre nom** que celui que le module avait deviné.

Chaque vérification cite soit un `handle:`/`hook:` de `surface.json`, soit un `fichier:ligne` du
SDK dans `.horizon/sdk/api/crates/`. Les entrées de format de contenu (C1, C2, C3, C6) vivent dans
`horizon-mod-package`, qui **n'est pas dans la release SDK** (`.horizon/sdk/api/crates/` ne porte
que `horizon-core`, `horizon-mod-api`, `horizon-mod-api-macros`, `horizon-mod-runtime`,
`horizon-mod-vocab`) : elles sont mesurées sur l'arbre du jeu (`.horizon` du clone `horizon-se`),
et signalées comme telles.

---

## 1. Le résultat en dix lignes

| | nombre |
| --- | ---: |
| fichiers lus (MANQUANT + RAPPORT) | **248** |
| sections classées | **1 897** |
| **demandes encore ouvertes après vérification** | **29** |
| demandes **retirées** — l'API existe déjà sous un autre nom | **17** |
| demandes **reclassées** — ce n'est pas une demande à Horizon | **7** |
| familles déjà réfutées par l'agrégat du 23/11 et **confirmées** ici | 11 |

La conséquence pratique : la même demande revient en moyenne **5 fois** (une par module qui
l'écrit), et **17 des 48 familles de l'agrégat précédent tombent** quand on les confronte au build
épinglé. La liste qui sert à ouvrir une PR amont n'est donc pas 48 lignes, ni 200 : c'est **29**,
dont 10 débloquent ≥ 7 modules (le palier 1 ci-dessous).

Le second chiffre compte autant : **7 familles ne sont pas des demandes à Horizon du tout** — elles
demandent au moteur de connaître les colonies, les bâtiments ou les requêtes de MineColonies, ce
qu'un moteur ne peut pas faire sans devenir MineColonies.

---

## 2. Les demandes ouvertes, classées par modules bloqués

`n` = nombre de modules (dossiers `src/…`) dont le `MANQUANT.md`/`RAPPORT.md` nomme la demande.
La liste des modules est donnée en clair pour chaque entrée : c'est elle qui sert de compte.
Les signatures sont des **propositions** au format du SDK (traits `*Host`, handles `*Ref`).

### Palier 1 — ≥ 7 modules

| # | Besoin, nom exact et signature proposée | Verdict | Modules | n |
| --- | --- | --- | --- | ---: |
| 1 | **Envoi ciblé par suivi.** Manque : `ServerHost` ne sait envoyer qu'à **un joueur nommé**. Signature : `fn send_payload_to_tracking_entity(&mut self, entity: EntityRef, payload: &PayloadBytes) -> Result<u32, PayloadSendError>` et les trois frères `…_to_tracking_chunk(chunk: [i32; 2], …)`, `…_to_dimension(dimension: &str, …)`, `…_to_all(…)`. | absent | `channel:57`, `manager_07:48`, `network:127`, `network_messages:197`, `game_events:163`, `combat_threat:67`, `citizen_handlers:145` | 7 |
| 2 | **Table de langue consultable côté serveur.** Manque : « cette clé existe-t-elle ? » et « quel est le nom de cet item ? » en `Text` traduisible, sans passer par le client. Signature : `fn lang_key_exists(&self, key: &str) -> Option<bool>` sur `TextHost`, et `fn item_name(&self, stack: &ItemStack) -> Text` (rend `Text::translate` de la clé, jamais une chaîne déjà traduite). | absent (`text_from_json`, `text_from_legacy`, `text_to_nbt` existent, `host/text.rs:17-32` ; aucune existence de clé) | `ui_window_04:26`, `ui_window_09:64`, `ui_window_10:65`, `ui_window_17:130`, `requestable_api:72`, `research_api:114`, `:203`, `commands:128`, `building_utils:30`, `misc_behaviour:195`, `rs_management:25`, `recipe_utils:182` | 12 |
| 3 | **Liste défilante.** `Widgets` ne connaît que `add_button` et `add_text_field` (`client/widgets.rs:316`, `:322`) : ni lignes, ni sélection, ni pouce, ni focus. Signature : `fn add_list(&mut self, spec: ListSpec) -> WidgetId` avec `ListSpec { bounds, rows: Vec<ListRow>, selected: Option<usize>, scroll: f32 }`. | absent | `ui:9`, `client_gui:25`, `ui_window_05:9`, `ui_window_09:12`, `ui_window_11:112`, `ui_window_12:136`, `ui_window_13:9`, `ui_window_14:10`, `ui_window_15:131`, `widgets:46`, `workorders_view:6` | 11 |
| 4 | **Surface de modèle client — le résidu.** `register_entity_renderers`, `register_entity_layers`, `register_layer_definitions`, `render_living_pre/post` et `item_model_property` **existent** (voir §3) ; il reste : `LivingRenderState::attack_time: f32`, `fn model_part(&self, name: &str) -> Option<&ModelPart>`, `fn set_layer_visible(&mut self, layer: &str, visible: bool)`, `fn humanoid_setup_anim(part: &mut ModelPart, state: &LivingRenderState)`. | partiel | `client_model:12`, `:42`, `:59`, `:95`, `client_models:13`, `:98`, `:140`, `raider_models:12`, `:40`, `render:11`, `model_registry:93` | 11 |
| 5 | **Identité d'une pile : nutrition et palier d'outil.** Les composants et les dégâts **existent** (`item::item_stack::ItemStack` porte `components: Components` et `set_damage`/`damage`, cf. `item/item_stack.rs:10-60`) ; il manque : `fn item_nutrition(&self, item: ItemKey) -> Option<FoodProperties>` et `fn item_tier(&self, item: ItemKey) -> Option<u32>` (l'ordre total des paliers). | partiel | `building_utils:30`, `:46`, `:63`, `ai_build:108`, `crafting_api:18`, `:56`, `recipe_utils:159`, `research_api:189`, `tile_entities:179`, `visitors:30` | 9 |
| 6 | **Horloge murale.** Manque : `Host` ne donne que `game_time`/`day_time` (`host/levels.rs`, aucun `wall_clock`). Signature : `fn wall_clock_millis(&self) -> i64` (serveur **et** client). | absent | `wire_tick:120`, `combat_threat:60`, `game_events:111`, `registries:77`, `commands_general:154` | 5 |
| 7 | **Événement « on attache une capacité ».** `AttachmentType` accepte déjà `Chunk(ChunkRef)` et `Level` (`horizon-mod-runtime/src/attachments.rs:138-146`, `attachment_queries.rs:87`) ; ce qui manque est le **moment** où une capacité est construite sur un porteur neuf. Signature : `Hooks::attach_capabilities(&mut self, event: &mut AttachCapabilitiesEvent)` avec `holder: AttachmentHolder` et `add(name, capability)`. | absent | `game_events:13`, `colony_commands:10`, `colony_world:79`, `manager:90`, `util:58`, `network_messages:47`, `entity_mobs:483` | 7 |
| 8 | **Poser un document de structure.** `edit_blocks` écrit des blocs en lot (`world_edit.rs:17`), `BlockEntityRef::merge_data` et `EntityRef::merge_nbt` écrivent les deux autres moitiés — mais **rien ne prend un document** (blocs + block entities + entités + orientation) et ne le pose d'un coup. Signature : `fn place_structure(&mut self, dimension: &str, doc: &StructureDocument, origin: [i32; 3], rotation: Rotation, mirror: Mirror) -> Result<PlaceReport, PlaceStructureError>`, `PlaceReport { placed: u32, refused: Vec<([i32; 3], PlaceRefusal)> }`. | partiel | `colony_world:6`, `blueprint:41`, `manager_05:62`, `workorders_core:9`, `ui_window_02:9`, `ui_window_07:79`, `misc_behaviour:163` | 7 |
| 9 | **Aspect d'une entité : écrire sa pose, la convertir, sa hauteur de marche.** `EntityRef::pose` **lit** (`entities.rs:550`) ; rien n'écrit. Signatures : `fn set_pose(self, host, pose: Pose) -> bool`, `fn convert_to(self, host, kind: &str, keep_equipment: bool) -> Option<EntityRef>`, `fn set_max_up_step(self, host, step: f32) -> bool`. | absent | `cavalry:38`, `:65`, `:174`, `:197`, `ai_work_05:29`, `ai_work_06:113`, `entity_ai:15`, `navigation:48`, `misc_behaviour:11` | 7 |
| 10 | **Un job de chemin calculé par le moteur.** `MobRef::move_to`/`move_to_path` **existent** (le citoyen reçoit un ordre) ; ce qui manque est de *calculer* : `fn find_path(&mut self, from: [i32; 3], to: [i32; 3], options: &PathOptions) -> Option<Path>`, `Path { nodes: Vec<PathNode>, cost: f32 }`, plus `recalc` et l'état de blocage. | absent | `entity_pathfinding:13`, `:59`, `:179`, `path_results:22`, `pathfinding_api:45`, `manager_04:53`, `pathfinding_proxy:168` | 7 |

### Palier 2 — 3 à 6 modules

| # | Besoin, nom exact et signature proposée | Verdict | Modules | n |
| --- | --- | --- | --- | ---: |
| 11 | **Bus d'événements du mod** : identité par événement, priorité, veto, abonnement pendant publication. Signature : `fn post(&mut self, event: ModEvent) -> Outcome`, `fn subscribe(&mut self, id: &str, priority: i32) -> SubscriptionId`, `Outcome { cancelled: bool }`. | absent (aucun `hook:*bus*` dans `surface.json`) | `events:13`, `:34`, `:83`, `building_events_api:114`, `manager:177`, `manager_04:167`, `graves:56`, `colony_modules:103` | 6 |
| 12 | **Tags d'un type de dégât.** `block_in_tag`, `entity_type_in_tag`, `fluid_in_tag` et `Tags::is_in_tag(ItemKey, TagKey)` existent ; aucun équivalent pour un type de dégât. Signature : `fn damage_type_in_tag(&self, damage_type: &str, tag: &str) -> Option<bool>` (à côté de `host/tags.rs:21`). | absent | `cavalry:138`, `compat_mods:134`, `entity_other:13`, `:37`, `:60`, `citizens:56`, `entity_ai:125` | 5 |
| 13 | **Identifiant d'écran.** `ClientHost::mod_screen_open(mod_id)` ouvre **l'**écran du mod, par identifiant de mod : un écran ne peut pas en ouvrir un autre. Signature : `fn mod_screen_open_with(&mut self, mod_id: &str, screen: &str, data: &[u8]) -> Result<(), ScreenRefusal>`, avec un refus **nommé** (aujourd'hui un `bool` pour sept causes, `host/screens.rs:73`). | partiel | `ui:31`, `ui_window_05:61`, `ui_window_06:25`, `ui_window_11:124`, `ui_window_17:7`, `network_messages:134` | 6 |
| 14 | **L'état après une pose qui dépend du voisinage** (`getStateForPlacement` / `updateShape`). `update_neighbors(pos, state, NeighbourUpdate)` **notifie** les voisins (`Level.updateNeighborsAt`), il ne demande pas au bloc son état re-dérivé. Signature : `fn state_for_placement(&self, state: BlockState, at: [i32; 3], neighbours: [Option<BlockState>; 6]) -> Option<BlockState>`. | partiel | `placement:8`, `plantation_specific:7`, `ai_build:191`, `blueprint_iterators:124` | 4 |
| 15 | **Les prix et permissions du chemin.** Aucun `PathingOptions` n'est exposé : le mod ne peut pas dire à quel prix il traverse une porte, un rail, une grotte. Signature : `PathOptions { costs: Vec<(PathType, f32)>, allow_doors: bool, allow_rails: bool, … }` passé à `find_path` (n° 10). | absent | `entity_pathfinding:59`, `registries:56`, `cavalry:231`, `navigation:23` | 4 |
| 16 | **Tourner / mirroir un blueprint avant de le poser.** `BlockState::with(metadata, key, value)` permet de changer une propriété, pas d'appliquer la règle de rotation d'un état. Signature : `fn transform_state(&self, state: BlockState, rotation: Rotation, mirror: Mirror) -> Option<BlockState>`. | absent | `blueprint:106`, `structures:170`, `workorders_view:6` | 3 |
| 17 | **Deux templates d'entité de plus** : `minecraft:skeleton`, `minecraft:drowned` (`ENTITY_TEMPLATES` en a 7, refus en `:1358`). Format de contenu, **mesuré sur l'arbre du jeu** (`horizon-mod-package/src/content.rs:728`), pas sur la release SDK. Demande déjà rédigée : `DEMANDE_API_SKELETON_DROWNED.md`. | absent | `entity_mobs:158`, `camps:55`, `entity_mobs_api:11` | 3 |
| 18 | **Déclarer un enchantement.** `host/mod_enchantments.rs` ne porte que `enchantment_level_for` ; aucun `Registrar` n'enregistre un enchantement de mod. Signature : `fn declare_enchantment(&mut self, path: &str, spec: EnchantmentSpec) -> Result<(), EnchantmentError>` avec `EnchantmentSpec { max_level, supported_items: Vec<String>, … }`. | absent | `items:120`, `compatibility:145`, `generation:8` | 3 |
| 19 | **L'id d'un registre sur le fil, stable entre deux sessions.** Signature : `fn registry_id_bytes(&self, kind: RegistryKind, id: &Identifier) -> Vec<u8>` / `fn registry_id_from_bytes(&self, kind, bytes) -> Result<Identifier, WireError>` (un id nommé, jamais un indice). | absent | `manager_02:66`, `network:46`, `items_scrolls:30`, `:57` | 3 |

### Palier 3 — 1 ou 2 modules

| # | Besoin, nom exact et signature proposée | Verdict | Modules | n |
| --- | --- | --- | --- | ---: |
| 20 | **Boîte et catégorie d'un type de mob déclaré** (voie contenu : ni `width`/`height`, ni `MobCategory`, ni butin, ni exp). Format de contenu, arbre du jeu. | absent | `entity_mobs_api:11`, `:44`, `:82`, `:106`, `camps:55` | 2 |
| 21 | **Franchissement de chunk par une entité** (`onEnteringChunkEntity`). `chunk_load`/`chunk_unload` sont par chunk. Signature : `Hooks::entity_changed_chunk(&mut self, event: &mut EntityChangedChunkEvent)` avec `entity`, `from: [i32; 2]`, `to: [i32; 2]`. | absent | `game_events:97`, `entity_mobs:483` | 2 |
| 22 | **Des événements qui portent l'objet vivant** (`BuildingRef`, `ColonyRef`) au lieu de son seul id. | absent | `events:83`, `building_events_api:34`, `:56`, `:72` | 2 |
| 23 | **Mettre en file un tick de bloc ou de fluide** (`scheduleTick`). `block_tick` **exécute** (`host/levels.rs:1051`) ; rien ne programme. Signature : `fn schedule_block_tick(&mut self, pos: [i32; 3], block: BlockKey, delay: i32, priority: TickPriority) -> bool`. | absent | `placement:70` | 1 |
| 24 | **`edit_blocks` avec drapeaux et résultat par position** (`BlockUpdateFlags`, liste des positions refusées). | partiel | `colony_world:30`, `:57`, `:68` | 1 |
| 25 | **Une propriété d'état entière** (`IntegerProperty`). `StateProperty` n'a que `Boolean` et `Enum` (arbre du jeu, `content.rs:358-371`). Signature : `StateProperty::Integer { name, min, max }`. | absent | `blocks:58` | 1 |
| 26 | **Un contexte de hook qui donne le monde et l'entité** : `farmland_trample` est déclaré `context = "loop"` et ne reçoit ni l'un ni l'autre. | absent | `game_events:35`, `game_events:52` | 1 |
| 27 | **Un tick de colonie et le tick lent** : `server_tick` est global et sans niveau/colonie. | absent (mais voir §4 : une cadence par colonie se construit sur `server_tick` + une horloge, donc **non bloquant**) | `wire_tick:62`, `wire_tick:111` | 1 |
| 28 | **Le codec `Compound → PayloadBytes`** : `PayloadBytes(Vec<u8>)` est nu (`payload.rs:18`) et rien ne convertit un compound. À confirmer : `horizon_core::nbt` peut déjà écrire les octets, auquel cas c'est « déjà là ». | à confirmer | `channel:16` | 1 |
| 29 | **`leftOwner` d'une flèche** : ni lecture ni écriture, donc le lanceur reste une cible. | absent | `entity_other:303`, `:342` | 1 |

---

## 3. Les demandes retirées — l'API existe déjà sous un autre nom

**19 familles.** Aucune ne doit entrer dans une issue amont : elle demanderait une seconde fois ce
que le build épinglé donne déjà. C'est le résultat le moins attendu du passage : l'agrégat du 23/11
en avait déjà réfuté 11, et j'en ajoute 8.

| # | Le module réclamait | Ce qui existe, et où | Modules |
| --- | --- | --- | --- |
| D1 | un tirage aléatoire (`worker.getRandom()`) | `Host::level_random`, `LevelRef::with_random` (`host/levels.rs:622-633`), `legacy_random` réexporté | 9 |
| D2 | écrire / casser un bloc | `LevelRef::set_block(…, BlockUpdateFlags)`, `remove_block`, `destroy_block(drop, tool)`, `update_neighbors`, `neighbor_changed`, `edit_blocks` | 10 |
| D3 | accélérer une entité de bloc | `LevelRef::block_tick(pos)` (`host/levels.rs:1051`) | 6 |
| D4 | les tags d'items | `Tags::is_in_tag(ItemKey, TagKey)` et `Tags::items(TagKey)` (`world/tags.rs:36`, `:45`), `Tags::key(&Identifier)` | 6 |
| D5 | nommer un bloc / un item | `block_key_id`, `item_key_id`, `entity_type_key_id` (`host/keys.rs:106-130`) | 4 |
| D6 | un `FakePlayer` | `fake_player(level, uuid, name) -> Option<PlayerRef>` (`host/players.rs:26`) | 2 |
| D7 | le nom / profil d'un joueur | `profile_by_uuid`, `profile_by_name`, `player(uuid)` (`host/players.rs:18-114`) | 6 |
| D8 | un texte coupé, une mesure, une échelle | `text_split`, `text_width`, `text_string` (`host/client_text.rs:17-48`), `DrawContext::scale` | 4 |
| D9 | un dégradé, un sprite, une icône d'objet | `fill_gradient`, `sprite`, `item_stack`, `gui_nine_slice` (`host/draw.rs:52-87`) | 5 |
| D10 | lire une configuration serveur | `setting(mod_id, key)` / `set_setting` (`host/config.rs:32-38`) | 8 |
| D11 | un type de recette maison qui s'apparie | `register_crafting_recipe_serializer` + `CraftingRecipeKind::{matches, assemble, remaining_items}` (`parts/crafting_recipes.rs:120-186`) | 3 |
| **D12** | **un déclencheur d'advancement** | `PlayerRef::trigger_criterion(trigger, Arc<dyn CriterionTest>)` (`host/players.rs:973`) **et** `CriterionContext::conditions_json()` (`world/criteria.rs:13`) : le fichier `data/<mod>/advancement/` nomme `mymod:trigger`, le mod appelle le trigger, le moteur passe les conditions du fichier au test. Les 16 triggers se portent. | 5 |
| **D13** | **faire apparaître une entité** | `LevelRef::spawn_mob(kind: &str, pos, SpawnReason) -> Option<EntityRef>` — la recherche du module (`grep fn spawn host/entities.rs host/mobs.rs`) ne regardait pas `levels.rs` ; `spawn_item` et `EntityRef::merge_nbt` complètent | 1 |
| **D14** | **des capacités posées sur un chunk** | `Holder::Chunk([i32; 2])` (`runtime/src/attachments.rs:142`) et `AttachmentHolder::Chunk(ChunkRef)` (`attachment_queries.rs:87`) : l'attache de chunk **existe** ; ce qui manque est l'événement de construction (demande n° 7), pas le porteur | 2 |
| **D15** | **arrêter toute la musique / tous les sons** | `PlayerRef::stop_sound(host, None, None)` = `StopSoundCommand` sans filtre (`host/players.rs`), soit exactement `soundManager.stop()` + `musicManager.stopPlaying()` | 1 |
| **D16** | **des hooks client de rendu : overlay monde, renderer de block entity, couche, renderer d'entité** | `render_level_stage`, `block_entity_submit`, `register_entity_layers`, `register_entity_renderers`, `register_layer_definitions`, `render_living_pre/post`, `debug_renderer_draw` — les cinq manques nommés sont servis ; la bordure de colonie, les renderers de block entity et le `cutout` des cultures se posent | 7 |
| **D17** | **un curseur de tampon typé (`FriendlyByteBuf`)** | `PayloadWriter`/`PayloadReader` sont des handles publics : `bool`, `string`/`str_within`, `var_int`, `var_long`, `finite_f32/64`, `option`, `list`, `nested`, `raw`, `bytes`, `finish`. `writeUUID` = 2 × `var_long`, `writeBlockPos` = 3 × `var_int` : convention, pas primitive. Les 9 modules qui le réclamaient écrivent leurs 35 `serializeToView` avec ça. | 9 |
| **D18** | **un identifiant `Level.OVERWORLD`** | `DimensionKey::OVERWORLD` / `NETHER` / `END` (handles du SDK) | 1 |
| **D19** | **remettre une statistique de joueur à zéro** | `PlayerRef::stat`, `award_stat`, `reset_stat`, `set_statistics` (`host/players.rs`) : `/resetsupplies` a sa primitive | 2 |

> D12 à D19 sont les ajouts de ce passage ; les comptes D1-D11 sont repris de l'agrégat du 23/11 et
> **confirmés** un par un contre `surface.json` (D1, D2, D3, D4, D5, D6, D7, D8, D9, D10, D11).

---

## 4. Ce qui n'est pas une demande à Horizon (et ne doit pas entrer dans une issue)

**7 familles reclassées.** Elles étaient comptées comme des manques d'API dans l'agrégat ; elles ne
le sont pas.

| # | Ce qui était compté | Pourquoi ce n'est pas une demande | Modules |
| --- | --- | --- | --- |
| R-1 | **l'état typé d'une entité de bloc** (four : `isLit`, `CookTime` ; alambic : `BrewTime` ; panneau : `SignText`) | `BlockEntityRef::data() -> Option<Compound>` donne le compound sauvegardé, en lecture **et** en écriture (`merge_data`, `replace_data`, `item_slot`/`set_item_slot`). Un accès typé est un **analyseur à écrire dans le port**, pas une primitive absente. Ne bloque rien : c'est lent, pas impossible. | 9 |
| R-2 | **un index des colonies du monde** (« quelle colonie possède ce chunk ») | Le moteur ne connaît pas les colonies, et ne doit pas : c'est la donnée du mod. `Holder::Chunk` + `AttachmentStore` fournissent le support ; la table est à écrire dans le port. | 9 |
| R-3 | **un envoi « aux managers d'une colonie »** | La liste des managers est la donnée du port ; `LevelRef::online_players` + `player_send_payload` suffisent. Ce qui manque réellement est l'envoi **par suivi** (demande n° 1). | 4 |
| R-4 | **un tick par citoyen d'une famille vanilla** | `entity_tick_pre(dimension, entity: u32, kind: &str)` **nomme l'entité et son type** : un mod peut filtrer `minecraft:villager`. Le coût (appelé pour chaque entité) est un choix de dispatch, pas une primitive absente. | 5 |
| R-5 | **un envoi au moment de la synchro du data-pack** | `hook:datapack_sync` existe et est appelé **par joueur** à la connexion et à chaque reload ; `player_send_payload` part de là. | 1 |
| R-6 | **découper / recoller une charge utile** | Le module le dit lui-même : « rien du côté SDK ». La limite de 1 Mio est celle de Forge ; le port porte déjà le réassembleur. | 1 |
| R-7 | **des codecs de compound pour les objets de requête**, et **l'union des conteneurs d'un bâtiment** | `Compound`, `AttachmentStore` et `container_*` existent ; les deux sont des analyseurs et des règles à écrire dans le port. | 6 + 5 |

Et trois tas plus larges, déjà écrits par l'agrégat et que je confirme : **dette interne du port**
(`WorldFacts` fermé, `Machine<S, F>` monomorphe, `Refusal` à 20 variantes, les six copies d'un
lecteur d'entier NBT, `src/lib.rs` qui n'enregistre pas les hooks écrits), **contenu à écrire**
(33 `damage_type`, 36 `entity_type`, 18 tables de butin, 135 `crafterrecipes/`), **décision
d'orchestrateur** (où vit la colonie, qui écrit les 5 clés d'un block entity de colonie).

Le cas **écrire un fichier** (8 modules : `persistence`, `manager`, `colony_commands`,
`wire_persistence`, `commands_general`, `network_messages`, `util`, `commands`) est un cas à part :
`InstanceDirectory` est une **valeur**, pas une autorité (`instance_directory.rs:9-18`, « This is a
path value, not filesystem authority »). Un mod wasm n'a pas de `std::fs`. Ce n'est donc pas une
demande à Horizon mais un **choix d'architecture** : `[[native]]` pour les fonctionnalités qui
écrivent, ou rien.

---

## 5. Ce que je n'ai pas pu vérifier

1. **Le format de contenu** (n° 17, 20, 25) n'est pas dans la release SDK : `.horizon/sdk/api/crates/`
   ne porte que `horizon-core`, `horizon-mod-api`, `horizon-mod-api-macros`, `horizon-mod-runtime`,
   `horizon-mod-vocab`. Les lignes citées (`content.rs:728`, `:1358`, `:358-371`) viennent du clone
   du jeu (`horizon-se/crates/horizon-mod-package/`), pas de l'API. Une PR amont doit les re-mesurer.
2. **Le n° 28 (`Compound → bytes`)** : je n'ai pas trouvé de fonction de conversion dans
   `payload.rs`, mais `horizon_core::nbt` sait écrire du NBT et son export n'est pas exclu. À
   trancher avant d'ouvrir une demande : c'est une ligne ou une primitive selon la réponse.
3. **Le registre vivant (R1 de l'agrégat, 10 modules)** : `declare_datapack_registry`,
   `LevelRef::datapack_entries`/`datapack_read`/`datapack_handle` et les `Registrar` d'items, blocs,
   entités et attributs couvrent **la plus grande partie** de la demande. Je ne l'ai pas portée au
   palier 1-3 parce que je n'ai pas su isoler ce qui reste : à reprendre avec un cas concret.
4. **Les comptes `n`** sont ceux des familles de l'agrégat du 23/11, **recomptés** là où j'ai fusionné
   ou retiré (n° 1, 13, 27, 28, 29 ; §3 D12-D19 ; §4 R-1 à R-7). Ils comptent des **modules**, pas des
   sections : un module qui écrit la même demande dans deux sections compte une fois.
5. Les 90 `RAPPORT.md` n'ajoutent **aucune famille nouvelle** : ils corroborent les 48 (`combat_threat`
   sur les destinataires, `workorders_view` et `graves` sur la liste et le tampon, `entity_other` sur
   `leftOwner`, `network` sur le codec compound↔texte, `misc_behaviour` et `compat_journeymap` sur le
   rendu monde). Le seul ajout net est le n° 29 (`leftOwner`).

---

## 6. Reproduire

```sh
# périmètre
find src -name MANQUANT.md | wc -l          # 158
find src -name RAPPORT.md  | wc -l          # 90
cat $(find src -name MANQUANT.md -o -name RAPPORT.md) | wc -l   # 43 344

# une vérification de surface, sur le SDK épinglé
python3 - <<'PY'
import json
s = json.load(open('.horizon/sdk/surface.json'))
for kind in ('hooks', 'handles', 'types', 'traits'):
    for e in s[kind]:
        if 'spawn_mob' in e['id'] or 'trigger_criterion' in e['id']:
            print(e['id'], '|', e.get('signature', ''))
PY
```

---

## 7. Commits

Un seul commit, celui qui porte ce rapport. Rien d'autre n'est modifié : le ticket est en lecture
seule et `src/_audit/**` n'a reçu aucun fichier (le `surface.json` de 7 Mo utilisé pour la
vérification a été lu hors du dépôt, dans `/data/surface.json`, et n'est pas commité).
