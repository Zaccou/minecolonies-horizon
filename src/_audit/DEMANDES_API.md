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
SDK dans `.horizon/sdk/api/crates/`. Les entrées de format de contenu (n° 16, 18, 22) vivent dans
`horizon-mod-package`, qui **n'est pas dans la release SDK** (`.horizon/sdk/api/crates/` ne porte
que `horizon-core`, `horizon-mod-api`, `horizon-mod-api-macros`, `horizon-mod-runtime`,
`horizon-mod-vocab`) : elles sont mesurées sur l'arbre du jeu (`horizon-se`), et signalées comme
telles.

**Convention de compte.** `n` = nombre de **dossiers** `src/<module>` qui nomment la demande, jamais
le nombre de sections : un module qui l'écrit dans trois sections compte **une** fois. La colonne
« modules » donne la liste, et c'est elle qui fait foi ; le script du §6 recalcule `n` à partir de
cette liste et refuse un écart.

---

## 1. Le résultat, et le passage depuis l'agrégat du 23/11

| | nombre |
| --- | ---: |
| fichiers lus (MANQUANT + RAPPORT) | **248** |
| sections parcourues | **1 897** |
| familles distinctes examinées (voir le passage ci-dessous) | **63** |
| **demandes encore ouvertes** | **28** (27 entrées) |
| **demandes retirées** — l'API existe déjà | **24** (25 lignes) |
| demandes **reclassées** — ce n'est pas une demande à Horizon | **11** (11 lignes) |

La même demande revient en moyenne **5 fois** (une par module qui l'écrit). La liste qui sert à
ouvrir une PR amont n'est donc ni 200 lignes ni 48 : c'est **27 entrées**, dont **6 débloquent
≥ 7 modules** (le palier 1 ci-dessous). Le second chiffre compte autant : **11 familles ne sont pas
des demandes à Horizon du tout** — elles demandent au moteur de connaître les colonies, les bâtiments
ou les requêtes de MineColonies, ce qu'un moteur ne peut pas faire sans devenir MineColonies.

### 1.1 Les 48 familles ouvertes de l'agrégat, et ce qu'elles sont devenues

Une famille, une sortie. `src/api_impl/API_MANQUANT.md:41` en compte 48 ouvertes ; le total est
vérifiable à la main, et le §6 le recalcule.

| Surface | familles | restent ouvertes (§2) | retirées (§3) | reclassées (§4) |
| --- | ---: | --- | --- | --- |
| Hooks | 11 | H1, H3, H5, H6, H8 (5) | H4, H9, H10 (3) | H2, H7, H11 (3) |
| Opérations d'hôte | 14 | O1, O2, O3, O4, O6, O7, O8, O9, O11, O14 (10) | O12 (1) | O5, O10, O13 (3) |
| Types de wire | 5 | W1, W2 (2) | W3, W5 (2) | W4 (1) |
| Écrans et modèles client | 5 | S1, S3, S4, S5 (4) | — | S2 (1) |
| Contenu et données | 5 | C1, C2, C5, C6 (4) | C3 (1) | — |
| Attachements et sauvegarde | 2 | — | — | A1, A2 (2) |
| Pathfinding | 4 | P1, P3 (2) | P2, P4 (2) | — |
| Registres et dispatch | 2 | — | R1 (1) | R2 (1) |
| **total** | **48** | **27** | **10** | **11** |

27 + 10 + 11 = **48** ✓

### 1.2 Ce que l'agrégat n'avait pas, et le total qui somme

| | nombre |
| --- | ---: |
| familles ouvertes de l'agrégat du 23/11 | 48 |
| familles déjà réfutées par cet agrégat, **confirmées** ici (§3, D1-D11) | 11 |
| demandes trouvées **hors** agrégat : `leftOwner` (ouverte, n° 26), `spawnMob`, arrêt du son, `DimensionKey::OVERWORLD` (retirées) | 4 |
| **total examiné** | **63** |

| sortie | familles | lignes du document |
| --- | ---: | --- |
| ouvertes | 28 (27 familles + `leftOwner`) → **27 entrées** (W2 et O8 se confondent en n° 3) | §2 |
| retirées | 24 (10 de cette passe + 11 déjà réfutées + 3 hors agrégat) | §3, 25 lignes : D18 (partie de O9) et D21 (partie de C2) réfutent une *partie* d'une famille comptée ouverte |
| reclassées | 11 | §4, 11 lignes : R-7 en couvre deux, et R-3 est la *partie* non demandable de O8 |
| **total** | **63** | |

28 + 24 + 11 = **63** ✓ · et 48 = 27 + 10 + 11 ✓

Les lignes « partie » sont dites séparément parce qu'elles ne comptent pas comme familles :
O8 (destinataires), O9 (statistiques, disque) et C2 (butin, exp) ont une part vivante — l'envoi
par suivi pour O8, l'horloge murale pour O9, la boîte et la catégorie pour C2 — et une part qui
n'est pas une demande à Horizon.

---

## 2. Les demandes ouvertes, classées par modules bloqués

`n` = nombre de dossiers modules (voir §0). La liste des modules est donnée en clair : c'est elle
qui fait le compte. Les signatures sont des **propositions** au format du SDK (traits `*Host`,
handles `*Ref`).

### Palier 1 — ≥ 7 modules

| # | Besoin, nom exact et signature proposée | Verdict | Modules | n |
| --- | --- | --- | --- | ---: |
| 1 | **Table de langue consultable côté serveur.** Manque : « cette clé existe-t-elle ? » et « quel est le nom de cet item ? » en `Text` traduisible, sans passer par le client. Signature : `fn lang_key_exists(&self, key: &str) -> Option<bool>` sur `TextHost`, et `fn item_name(&self, stack: &ItemStack) -> Text` (rend `Text::translate` de la clé, jamais une chaîne déjà traduite). | absent (`text_from_json`, `text_from_legacy`, `text_to_nbt` existent, `host/text.rs:17-32` ; aucune existence de clé ; `text_string` résout côté client, `host/client_text.rs:17`) | `ui_window_04:26`, `ui_window_09:64`, `ui_window_10:65`, `ui_window_17:130`, `requestable_api:72`, `research_api:114`, `commands:128`, `building_utils:30`, `misc_behaviour:195`, `rs_management:25`, `recipe_utils:182` | 11 |
| 2 | **Liste défilante.** `Widgets` ne connaît que `add_button` et `add_text_field` (`client/widgets.rs:316`, `:322`) : ni lignes, ni sélection, ni pouce, ni focus. Signature : `fn add_list(&mut self, spec: ListSpec) -> WidgetId` avec `ListSpec { bounds: Rect, rows: Vec<ListRow>, selected: Option<usize>, scroll: f32 }`. | absent | `ui:9`, `client_gui:25`, `ui_window_05:9`, `ui_window_09:12`, `ui_window_11:112`, `ui_window_12:136`, `ui_window_13:9`, `ui_window_14:10`, `ui_window_15:131`, `widgets:46`, `workorders_view:6` | 11 |
| 3 | **Envoi ciblé par suivi.** `ServerHost` ne sait envoyer qu'à **un joueur nommé** ; un client qui suit une entité, un chunk ou une dimension n'est pas joignable. Signature : `fn send_payload_to_tracking_entity(&mut self, entity: EntityRef, payload: &PayloadBytes) -> Result<u32, PayloadSendError>` et les trois frères `…_to_tracking_chunk(chunk: [i32; 2], …)`, `…_to_dimension(dimension: &str, …)`, `…_to_all(…)`. | absent | `channel:57`, `manager_07:48`, `network:127`, `network_messages:197`, `game_events:163`, `combat_threat:67`, `citizen_handlers:145` | 7 |
| 4 | **Identité d'une pile : composants, nutrition et palier d'outil.** Les composants et les dégâts **existent** (`ItemStack { damage, components }`, `item/item_stack.rs:62-67` ; `item_resource_*`, `host/items.rs:172-233`) ; il manque : `fn item_nutrition(&self, item: ItemKey) -> Option<FoodProperties>` et `fn item_tier(&self, item: ItemKey) -> Option<u32>` (l'ordre total des paliers). | partiel | `building_utils:30`, `:46`, `:63`, `ai_build:108`, `crafting_api:18`, `:39`, `recipe_utils:159`, `research_api:189`, `tile_entities:179`, `visitors:30` | 7 |
| 5 | **Événement « on attache une capacité ».** Le porteur existe déjà (`Holder::Chunk`, `Holder::Level`, `horizon-mod-runtime/src/attachments.rs:139-140` ; `AttachmentHolder::Chunk`, `attachment_queries.rs:87`) ; ce qui manque est le **moment** où une capacité est construite sur un porteur neuf. Signature : `Hooks::attach_capabilities(&mut self, event: &mut AttachCapabilitiesEvent)` avec `holder: AttachmentHolder` et `add(name, capability)`. | absent | `game_events:13`, `colony_commands:10`, `colony_world:79`, `manager:90`, `util:58`, `network_messages:47`, `entity_mobs:483` | 7 |
| 6 | **Poser un document de structure.** `edit_blocks` écrit des blocs en lot (`host/world_edit.rs:17`), `structure_template` rend un **instantané en lecture** (`:97`), `BlockEntityRef::merge_data` et `EntityRef::merge_nbt` écrivent les deux autres moitiés — mais **rien ne prend un document** (blocs + block entities + entités + orientation) et ne le pose d'un coup. Signature : `fn place_structure(&mut self, dimension: &str, doc: &StructureDocument, origin: [i32; 3], rotation: Rotation, mirror: Mirror) -> Result<PlaceReport, PlaceStructureError>`, `PlaceReport { placed: u32, refused: Vec<([i32; 3], PlaceRefusal)> }`. | partiel | `colony_world:6`, `blueprint:41`, `manager_05:62`, `workorders_core:9`, `ui_window_02:9`, `ui_window_07:79`, `misc_behaviour:163` | 7 |

### Palier 2 — 3 à 6 modules

| # | Besoin, nom exact et signature proposée | Verdict | Modules | n |
| --- | --- | --- | --- | ---: |
| 7 | **Aspect d'une entité : écrire sa pose, la convertir, sa hauteur de marche.** `entity_pose` **lit** (`host/entities.rs:550`) ; rien n'écrit. Signatures : `fn set_pose(self, host, pose: Pose) -> bool`, `fn convert_to(self, host, kind: &str, keep_equipment: bool) -> Option<EntityRef>`, `fn set_max_up_step(self, host, step: f32) -> bool`. | absent | `cavalry:38`, `:65`, `:174`, `:197`, `ai_work_05:29`, `ai_work_06:113`, `entity_ai:15`, `navigation:48`, `misc_behaviour:11` | 6 |
| 8 | **Bus d'événements du mod** : identité par événement, priorité, veto, abonnement pendant publication. Signature : `fn post(&mut self, event: ModEvent) -> Outcome`, `fn subscribe(&mut self, id: &str, priority: i32) -> SubscriptionId`, `Outcome { cancelled: bool }`. | absent (aucun `hook:*bus*` dans `surface.json`) | `events:13`, `:34`, `:83`, `building_events_api:114`, `manager:177`, `manager_04:167`, `graves:56`, `colony_modules:103` | 6 |
| 9 | **Identifiant d'écran.** `ClientHost::mod_screen_open(mod_id)` ouvre **l'**écran du mod, par identifiant de mod : un écran ne peut pas en ouvrir un autre. Signature : `fn mod_screen_open_with(&mut self, mod_id: &str, screen: &str, data: &[u8]) -> Result<(), ScreenRefusal>`, avec un refus **nommé** (aujourd'hui un `bool` pour sept causes, `host/screens.rs:73`). | partiel | `ui:31`, `ui_window_05:61`, `ui_window_06:25`, `ui_window_11:124`, `ui_window_17:7`, `network_messages:134` | 6 |
| 10 | **Surface de modèle client — le résidu.** `register_entity_renderers`, `register_entity_layers`, `register_layer_definitions`, `render_living_pre/post` et `item_model_property` **existent** (§3 D15) ; il reste : `LivingRenderState::attack_time: f32`, `fn model_part(&self, name: &str) -> Option<&ModelPart>`, `fn set_layer_visible(&mut self, layer: &str, visible: bool)`, `fn humanoid_setup_anim(part: &mut ModelPart, state: &LivingRenderState)`. | partiel | `client_model:12`, `:42`, `:59`, `:95`, `client_models:13`, `:98`, `:140`, `raider_models:12`, `:34`, `render:11`, `model_registry:93` | 5 |
| 11 | **Un job de chemin calculé par le moteur.** `mob_move_to`/`mob_move_to_path` **existent** (`host/mobs.rs:312`, `:338`) : le citoyen reçoit un ordre. Ce qui manque est de *calculer* : `fn find_path(&mut self, from: [i32; 3], to: [i32; 3]) -> Option<Path>`, `Path { nodes: Vec<PathNode>, cost: f32 }`, plus `recalc` et l'état de blocage. Le coût par appel manque aussi ; les prix **par type de nœud**, eux, existent (voir D22). | absent | `entity_pathfinding:13`, `:59`, `:179`, `path_results:22`, `pathfinding_api:45`, `manager_04:53`, `pathfinding_proxy:168` | 5 |
| 12 | **Tags d'un type de dégât.** `block_in_tag`, `entity_type_in_tag`, `fluid_in_tag` et `Tags::is_in_tag(ItemKey, TagKey)` existent ; aucun équivalent pour un type de dégât. Signature : `fn damage_type_in_tag(&self, damage_type: &str, tag: &str) -> Option<bool>` (à côté de `host/tags.rs:21`). | absent | `cavalry:138`, `compat_mods:134`, `entity_other:13`, `:40`, `:61`, `citizens:56`, `entity_ai:125` | 5 |
| 13 | **Horloge murale.** `Host` ne donne que le temps **du jeu** (`host/levels.rs:425` `game_time`, `:432` `day_time`, `:439` `clock_time`, tous en ticks) ; le seul milliseconde est `ClientInputHost::millis` (`host/client_input.rs:80`), côté client et depuis le démarrage du jeu. Signature : `fn wall_clock_millis(&self) -> i64` (serveur **et** client). **Un cinquième module la refuse** (`game_events:111` : elle casserait la reproductibilité d'un tick rejoué), c'est pourquoi il ne figure pas dans la liste : 4 modules, pas 5. | absent | `wire_tick:111`, `combat_threat:46`, `registries:75`, `commands_general:152` | 4 |
| 14 | **L'état d'un bloc arbitraire après une pose.** `hook:state_for_placement` existe (`hooks/state_for_placement.rs:35`) mais **ne répond que pour les blocs du mod** (« Answer only for your blocks ») et n'a pas de pendant `updateShape` : la re-dérivation au changement d'un voisin n'est offerte à personne. Signature : `fn state_for_neighbours(&self, block: BlockKey, at: [i32; 3], neighbours: [Option<BlockState>; 6]) -> Option<BlockState>`. | partiel | `placement:8`, `plantation_specific:7`, `ai_build:191`, `blueprint_iterators:124` | 4 |
| 15 | **Tourner / mirroir un état avant de le poser.** `BlockState::with(...)` change une propriété, pas d'appliquer la règle de rotation d'un état. Signature : `fn transform_state(&self, state: BlockState, rotation: Rotation, mirror: Mirror) -> Option<BlockState>`. | absent | `blueprint:106`, `structures:170`, `workorders_view:6` | 3 |
| 16 | **Deux templates d'entité de plus** : `minecraft:skeleton`, `minecraft:drowned`. Format de contenu, **mesuré sur l'arbre du jeu** : `ENTITY_TEMPLATES` en a 7 (`horizon-mod-package/src/content.rs:728-736`) et le refus est à `:1357`. Signature : `const ENTITY_TEMPLATES: [&str; 9]` (+ les deux dans `LIVING_TEMPLATES`, `:745`), le champ restant `EntityType { template: String }` (`content/entity_type.rs:16`). | absent | `entity_mobs:158`, `camps:55`, `entity_mobs_api:11` | 3 |
| 17 | **Déclarer un enchantement.** `host/mod_enchantments.rs:13` ne porte que `enchantment_level_for` ; aucun `Registrar` n'enregistre un enchantement de mod. Signature : `fn declare_enchantment(&mut self, path: &str, spec: EnchantmentSpec) -> Result<(), EnchantmentError>` avec `EnchantmentSpec { max_level: u32, supported_items: Vec<String>, … }`. | absent | `items:120`, `compatibility:145`, `generation:8` | 3 |

### Palier 3 — 1 ou 2 modules

| # | Besoin, nom exact et signature proposée | Verdict | Modules | n |
| --- | --- | --- | --- | ---: |
| 18 | **Boîte et catégorie d'un type de mob déclaré.** La voie générale porte `width`/`height` mais sa catégorie n'a qu'un variant, `Misc` (`parts/entity_types.rs:38-45`, refus « after the registry froze » `:148`) ; la voie contenu n'a **ni** boîte **ni** catégorie (`content/entity_type.rs:10-41`, `deny_unknown_fields`). Signature : `enum GeneralEntityCategory { Monster, Creature, Ambient, WaterCreature, Misc }` et `EntityType { width: f32, height: f32, category: GeneralEntityCategory }`. Le butin et l'exp des mêmes sections sont servis (D21). | absent | `entity_mobs_api:11`, `:40`, `camps:55` | 2 |
| 19 | **Franchissement de chunk par une entité** (`onEnteringChunkEntity`). `chunk_load`/`chunk_unload` sont par chunk, et `entity_entering_section` parle de section 16³. Signature : `Hooks::entity_changed_chunk(&mut self, event: &mut EntityChangedChunkEvent)` avec `entity`, `from: [i32; 2]`, `to: [i32; 2]`. | absent | `game_events:97`, `entity_mobs:483` | 2 |
| 20 | **Mettre en file un tick de bloc ou de fluide** (`scheduleTick`). `block_tick` **exécute** (`host/levels.rs:1051`) ; rien ne programme. Signature : `fn schedule_block_tick(&mut self, pos: [i32; 3], block: BlockKey, delay: i32, priority: TickPriority) -> bool`. | absent | `placement:70` | 1 |
| 21 | **`edit_blocks` avec drapeaux et résultat par position.** La signature actuelle est `fn edit_blocks(&mut self, dimension: &str, edit: &BlockEdit) -> Result<u64, String>` (`host/world_edit.rs:17`) : ni `BlockUpdateFlags`, ni liste des positions refusées. Signature : `fn edit_blocks_with(&mut self, dimension: &str, edits: &[BlockEdit], flags: BlockUpdateFlags) -> EditReport`, `EditReport { written: u64, refused: Vec<([i32; 3], EditRefusal)> }`. | partiel | `colony_world:30`, `:57`, `:68` | 1 |
| 22 | **Une propriété d'état entière** (`IntegerProperty`). `StateProperty` n'a que `Boolean` et `Enum` (arbre du jeu, `content.rs:358-371`). Signature : `StateProperty::Integer { name: String, min: i32, max: i32 }`. | absent | `blocks:58` | 1 |
| 23 | **Un contexte de hook qui donne le monde et l'entité** : `farmland_trample` est déclaré `context = "loop"` et ne reçoit ni l'un ni l'autre (`hooks/farmland_trample.rs:7-19`) — alors que le pont natif, lui, reçoit déjà `native_trample(dimension, entity, kind, pos, fall_distance, cancel)` (même fichier, `UpstreamNotes`). Signature : `context = "entity"` avec `FarmlandTrampleEvent { level: LevelRef, entity: EntityRef, pos: [i32; 3], fall_distance: f64, cancel: bool }`. | absent (sur la route mod ; la route native l'a) | `game_events:35`, `:52` | 1 |
| 24 | **Un tick de colonie et le tick lent** : `server_tick` est global et sans niveau ni colonie (`hooks/server_tick.rs:6-18`). Signature : `fn colony_tick(&mut self, id: u64, level: LevelRef, slow: bool)`. **Non bloquant** : une cadence par colonie se construit sur `server_tick` + une horloge (n° 13). | absent | `wire_tick:62`, `:111` | 1 |
| 25 | **Le codec `Compound → PayloadBytes`.** `PayloadBytes(Vec<u8>)` est nu (`payload.rs:18`) et `horizon_core::nbt` **sait** écrire et relire les octets (`write_named`, `nbt.rs:1070` ; `read_named`, `:787`), mais la surface du mod ne ré-exporte que `Compound`, `Tag`, `NbtError` et `NETWORK_NBT_QUOTA` (`exports/horizon_core.rs`). Signature : `pub use horizon_core::nbt::{read_named, write_named};` ou, côté hôte, `fn payload_from_nbt(&self, compound: &Compound) -> Result<PayloadBytes, NbtError>` / `fn nbt_from_payload(&self, bytes: &PayloadBytes) -> Result<Compound, NbtError>`. | partiel (un ré-export) | `channel:16` | 1 |
| 26 | **`leftOwner` d'une flèche** : `projectile_set_owner` dit « Does not touch `leftOwner` » (`host/projectiles.rs:96-105`), et rien ne lit ni n'écrit le drapeau, donc le moteur peut livrer le lanceur comme cible (`entity_other:85`). Signatures : `fn projectile_left_owner(&self, projectile: ProjectileRef) -> Option<bool>` et `fn projectile_set_left_owner(&mut self, projectile: ProjectileRef, value: bool) -> bool`. | absent | `entity_other:85` | 1 |
| 27 | **Lire le monde en vrac pour un A\*** (instantané de chunks, cache de blocs). Chaque lecture est un aller-retour : `level_block_state` par position (`host/levels.rs:330`), `ChunkRef` ne porte que `pos`/`level` (`world/types.rs:450-465`), et `structure_template` lit un **template nommé**, pas une région du monde (`host/world_edit.rs:97`). Signature : `fn level_block_states(&self, level: LevelRef, min: [i32; 3], max: [i32; 3]) -> Option<Vec<BlockState>>`. | absent | `entity_pathfinding:99`, `:121` | 1 |

---

## 3. Les demandes retirées — l'API existe déjà sous un autre nom

**25 lignes, 24 familles.** Aucune ne doit entrer dans une issue amont : elle demanderait une
seconde fois ce que le build épinglé donne déjà. D1-D11 sont les réfutations de l'agrégat du 23/11,
**confirmées** une par une ; D12-D25 sont celles de cette passe — et deux d'entre elles ne sont pas
des familles entières : D18 réfute une partie de O9 (les statistiques), D21 réfute C3 **et** la part
« expérience » de C2. Le compte de modules de D1-D11 est celui de l'agrégat (même convention) ; il
ne sert à aucun classement ici.

| # | Le module réclamait | Ce qui existe, et où | Modules |
| --- | --- | --- | --- |
| D1 | un tirage aléatoire (`worker.getRandom()`) | `Host::level_random`, `LevelRef::with_random` (`host/levels.rs:622-633`), `legacy_random` réexporté (`exports/horizon_core.rs`) | 9 : ai, ai_work_04, ai_work_08, entity_ai, data_listeners, visitors, loops, tile_entities, ai_work_12 |
| D2 | écrire / casser un bloc | `LevelRef::set_block(…, BlockUpdateFlags)`, `remove_block`, `destroy_block(drop, tool)`, `update_neighbors`, `neighbor_changed`, `edit_blocks` | 9 : ai, ai_build, ai_work_05, ai_work_07, ai_work_08, colony_world, entity_mobs_behaviour, entity_ai, pathfinding |
| D3 | accélérer une entité de bloc | `LevelRef::block_tick(pos)` (`host/levels.rs:1051`) | 6 : ai, ai_work_02, ai_work_03, ai_work_04, tile_entities, loops |
| D4 | les tags d'items | `Tags::is_in_tag(ItemKey, TagKey)` et `Tags::items(TagKey)` (`world/tags.rs:36`, `:45`), `Tags::key(&Identifier)` | 6 : blueprint_iterators, crafter_recipes, items, research, ai_gather, manager_04 |
| D5 | nommer un bloc / un item | `block_key_id`, `item_key_id`, `entity_type_key_id` (`host/keys.rs:106-130`) | 4 : hook_placed, wire_click, research_api, compat_mods |
| D6 | un `FakePlayer` | `fake_player(level, uuid, name) -> Option<PlayerRef>` (`host/players.rs:26`) | 2 : compat_mods, permissions_api |
| D7 | le nom / profil d'un joueur | `profile_by_uuid`, `profile_by_name`, `player(uuid)` (`host/players.rs:18-114`) | 6 : permissions_api, colony, commands, persistence, manager_01, quests |
| D8 | un texte coupé, une mesure, une échelle | `text_split`, `text_width`, `text_string` (`host/client_text.rs:17-48`), `DrawContext::scale` | 4 : widgets, client_gui, ui_window_04, ui_window_13 |
| D9 | un dégradé, un sprite, une icône d'objet | `fill_gradient`, `sprite`, `item_stack`, `gui_nine_slice` (`host/draw.rs:52-87`) | 5 : widgets, ui_window_04, ui_window_09, ui_window_13, visitors |
| D10 | lire une configuration serveur | `setting(mod_id, key)` / `set_setting` (`host/config.rs:32-38`) | 8 : api_impl, blueprint_iterators, entity_pathfinding, research, research_api, colony_commands, visitors, ui_window_17 |
| D11 | un type de recette maison qui s'apparie | `register_crafting_recipe_serializer` + `CraftingRecipeKind::{matches, assemble, remaining_items}` (`parts/crafting_recipes.rs:120-186`) | 3 : crafting, recipes_content, recipes_custom |
| **D12** | **un déclencheur d'advancement** (H10) | `PlayerRef::trigger_criterion(trigger, Arc<dyn CriterionTest>)` (`host/players.rs:973`) **et** `CriterionContext::conditions_json()` (`world/criteria.rs:13`) : le fichier `data/<mod>/advancement/` nomme `mymod:trigger`, le mod appelle le trigger, le moteur passe les conditions du fichier au test. Les 16 triggers se portent. | 4 : advancements_api, network_messages, workorders_core, ui_window_04 |
| **D13** | **faire apparaître une entité** (hors agrégat) | `LevelRef::spawn_mob(kind, pos, SpawnReason) -> Option<EntityRef>` (`host/levels.rs:845`) — la recherche du module (`grep fn spawn host/entities.rs host/mobs.rs`) ne regardait pas `levels.rs` ; `spawn_item` et `EntityRef::merge_nbt` complètent | 1 : entity_other |
| **D14** | **arrêter toute la musique / tous les sons** (hors agrégat) | `PlayerRef::stop_sound(host, None, None)` = `StopSoundCommand` sans filtre (`host/players.rs:1144`), soit exactement `soundManager.stop()` + `musicManager.stopPlaying()` | 1 : network_messages (`:160`) |
| **D15** | **des hooks client de rendu : overlay monde, renderer de block entity, couche, renderer d'entité** (H9) | `render_level_stage`, `block_entity_submit`, `register_entity_layers`, `register_entity_renderers`, `register_layer_definitions`, `render_living_pre/post`, `debug_renderer_draw` — les cinq manques nommés sont servis ; la bordure de colonie, les renderers de block entity et le `cutout` des cultures se posent | 7 : game_events, manager_01, render, client_model, model_registry, compat_journeymap, misc_behaviour |
| **D16** | **un curseur de tampon typé (`FriendlyByteBuf`)** (W5) | `PayloadWriter`/`PayloadReader` sont des handles publics : `bool`, `string`/`str_within`, `var_int`, `var_long`, `finite_f32/64`, `option`, `list`, `nested`, `raw`, `bytes`, `finish`. `writeUUID` = 2 × `var_long`, `writeBlockPos` = 3 × `var_int` : convention, pas primitive. | 9 : graves, job_views, moduleviews, workorders_view, requestsystem_location, rs_factory, manager_07, settings_factories, network |
| **D17** | **un identifiant `Level.OVERWORLD`** (hors agrégat) | `handle:DimensionKey::OVERWORLD` / `::NETHER` / `::END` et `handle:LevelKey::OVERWORLD` dans `surface.json` | 2 : requestsystem_location (`:107`), wire_persistence (`:103`) |
| **D18** | **remettre une statistique de joueur à zéro** (partie de O9) | `player_stat` (`host/players.rs:512`), `player_reset_stat` (`:1110`), `player_set_statistics` (`:1394`) : `/resetsupplies` a sa primitive | 2 : commands_general, colony_commands |
| **D19** | **un tick d'entité de bloc qui porte position et type** (H4) | `block_entity_tick` (`hooks/block_entity_tick.rs`) : il tique **l'entité de bloc à `pos`**, quand son `id` est celui du mod, et donne `nbt`, `items` et `data` (`scope = "block_entity"`, `key = "entity"`). Ce qui manquait est le câblage du **port** (`src/loops/hut_tick.rs:15-24` ne garde qu'un compteur), pas une primitive. | 3 : blocks, wire_tick, loops |
| **D20** | **l'attribut d'un type de mob déclaré** (O12) | `Registrar::declare_attribute` (`parts/attributes.rs:82`, attribut neuf, bornes, sync), `declare_entity_attributes` (`parts/entity_attributes.rs:63`, jeu d'attributs d'un type) et `modify_entity_attributes` (`:90`, ajout à un type existant) : `minecolonies:mc_mob_damage` se déclare, et se pose sur le type. | 2 : entity_mobs, camps |
| **D21** | **une table de butin déclarable** (C3), et **une récompense d'expérience par type** (partie de C2) | Un paquet peut livrer `data/<ns>/loot_table/*.json` : `server_only_refusal` nomme explicitement « recipes, loot, tags » comme données que vanilla synchronise elle-même et **autorise** (`horizon-mod-package/src/content.rs:1105-1107`) ; les 18 tables se copient telles quelles, et `hooks/living_drops.rs` tranche le cas dynamique. L'exp a son hook : `living_experience_drop` (`hooks/living_experience_drop.rs:15`, « about to drop `original` points… change `amount`, or set `cancel` »). | 5 : entity_mobs_api, manager_09, crafting_api, generation, research_unlocks |
| **D22** | **les prix et permissions du chemin** (P2) | `mob_set_pathfinding_malus(mob, PathType, f32)` (`host/mobs.rs:391`) règle **le prix par type de nœud** — `PathType` porte `DoorOpen`, `WalkableDoor`, `Rail`, `Breach`, `Damaging`, `Water`… (`entity/mobs.rs:22-50`) ; les permissions ont leurs trois écrivains : `mob_set_can_open_doors` (`:365`), `mob_set_can_pass_doors` (`:374`), `mob_set_can_float` (`:383`), et leurs lecteurs (`:78`, `:85`, `:92`, `:110`). Le profil en dix champs de MineColonies est un **objet du port** qui applique ces réglages, pas une primitive absente. | 2 : entity_pathfinding, cavalry |
| **D23** | **les témoins de débogage d'un chemin** (P4) | `register_debug_renderers` (`hooks/register_debug_renderers.rs:39`) + `debug_renderer_draw` (`hooks/debug_renderer_draw.rs:15`) : un renderer de mod actif est appelé pour chaque vue d'un monde. Le chemin à dessiner vient de P1 (n° 11), pas d'une API de dessin. | 4 : path_results, navigation, commands_citizen, manager_09 |
| **D24** | **un registre vivant : chercher par id, lister, distinguer un id inconnu** (R1) | `KeysHost::registry_entry(registry, id) -> Option<RegistryEntry>` (`host/keys.rs:33`), `registry_entries(registry) -> Option<Vec<Identifier>>` (`:38`), `registry_entry_in_tag` (`:43`), `registry_protocol_id` (`:88`), plus les `Registrar` d'items, blocs, entités et attributs et `declare_datapack_registry` (`parts/datapack_registries.rs:57`) avec `level_datapack_entries`/`_read`/`_handle` (`host/levels.rs:117`, `:125`, `:137`). Les quatre sont `wasm: true` dans `surface.json`. Ce qui reste — « figer » — est le refus de déclarer après la phase d'enregistrement (`parts/entity_types.rs:148`). | 10 : api_impl, data_listeners, quests, research_api, ui_window_15, colony, colony_modules, buildings_api, interaction_registry, research_unlocks |
| **D25** | **l'encodage d'un id de registre sur le fil** (W3) | `RegistryEntry { registry: Identifier, id: Identifier }` est un type **`Wire`** (`content/registry_entry.rs:4-20`), construit par `handle:RegistryEntry::new` ; le test `named_entries_roundtrip_without_live_registries` (`:28`) encode deux noms sans registre vivant. C'est exactement « un id nommé, jamais un indice ». Et si un paquet doit rester compatible avec un indice, `registry_protocol_id` le donne **avec son avertissement** : l'indice ne vaut que pour une connexion et un reload (`host/keys.rs:78-86`) — donc jamais pour un id gardé. | 3 : manager_02, network, items_scrolls |

---

## 4. Ce qui n'est pas une demande à Horizon (et ne doit pas entrer dans une issue)

**11 lignes, 11 familles (R-7 en couvre deux) + 1 partie.** Elles étaient comptées comme des manques d'API dans
l'agrégat ; elles ne le sont pas.

| # | Ce qui était compté | Pourquoi ce n'est pas une demande | Modules |
| --- | --- | --- | --- |
| R-1 | **l'état typé d'une entité de bloc** (four : `isLit`, `CookTime` ; alambic : `BrewTime` ; panneau : `SignText`) | `BlockEntityRef::data() -> Option<Compound>` donne le compound sauvegardé, en lecture **et** en écriture (`merge_data`, `replace_data`, `item_slot`/`set_item_slot`). Un accès typé est un **analyseur à écrire dans le port**, pas une primitive absente. Ne bloque rien : c'est lent, pas impossible. | 9 : ai_work_01, ai_work_02, ai_work_03, ai_work_07, ai_work_08, entity_ai, tile_entities, wire_tick, graves |
| R-2 | **un index des colonies du monde** (« quelle colonie possède ce chunk ») | Le moteur ne connaît pas les colonies, et ne doit pas : c'est la donnée du mod. `Holder::Chunk` + `AttachmentStore` fournissent le support ; la table est à écrire dans le port. | 9 : wire_founding, wire_commands, loops, tile_entities, manager, colony_world, manager_04, interaction_registry, research_unlocks |
| R-3 | **un envoi « aux managers d'une colonie »** (partie de O8) | La liste des managers est la donnée du port ; `LevelRef::online_players` + `player_send_payload` suffisent. Ce qui manque réellement est l'envoi **par suivi** (n° 3). | 4 : manager_04, manager_06, manager_01, visitors |
| R-4 | **un tick par citoyen d'une famille vanilla** (H2) | `entity_tick_pre(dimension, entity: u32, kind: &str)` **nomme l'entité et son type** : un mod peut filtrer `minecraft:villager`. Le coût (appelé pour chaque entité) est un choix de dispatch, pas une primitive absente. | 5 : entity, ai_work_03, wire_tick, visitors, ai_work_11 |
| R-5 | **un envoi au moment de la synchro du data-pack** (H11) | `hook:datapack_sync` existe et est appelé **par joueur** à la connexion et à chaque reload ; `player_send_payload` part de là. | 1 : game_events |
| R-6 | **découper / recoller une charge utile** (W4) | Le module le dit lui-même : « rien du côté SDK ». La limite de 1 Mio est celle de Forge ; le port porte déjà le réassembleur. | 1 : network_messages |
| R-7 | **des codecs de compound pour les objets de requête** (A1) et **l'union des conteneurs d'un bâtiment** (O10) | `Compound`, `AttachmentStore` et `container_*` existent ; les deux sont des analyseurs et des règles à écrire dans le port. | 6 (A1) : entity, requestable_api, citizen_handlers, jobs, misc_api, graves · 5 (O10) : colony_buildings, util_api, buildings_core, tile_entities, ui_window_03 |
| R-8 | **la grille d'un écran de conteneur et sa barre d'onglets** (S2) | Le format de contenu `menu` déclare `slots`, `data_slots`, `results`, `crafting` et `links` (`horizon-mod-package/src/content.rs:767-830`) et le dit : « the slots come first in the menu, then the player's 36, and a mod **`native_screen` places them** » (`:768-769`). Le port est un mod natif : l'écran est à écrire, pas l'API. | 4 : ui, ui_window_08, ui_window_10, client_gui |
| R-9 | **écrire un fichier** (A2 ; aussi la part « disque » de O9) | `InstanceDirectory` est une **valeur**, pas une autorité (`instance_directory.rs:9-18`, « This is a path value, not filesystem authority »). Un mod wasm n'a pas de `std::fs` : c'est un **choix d'architecture** — `[[native]]` pour les fonctionnalités qui écrivent, ou rien. | 8 : persistence, manager, colony_commands, wire_persistence, commands_general, network_messages, util, commands |
| R-10 | **faire traverser la frontière wasm à un objet et à une fermeture** (`Mob`, `Predicate<Mob>`, `Function<Mob, …>`, `BlockItem`) (R2) | La surface a **deux routes** et le dit : les buts se déclarent (`GoalSpec`, `mob_add_goal`) sur wasm, et `attach_entity_part` — dont `register_goals` reçoit l'objet et les fermetures — est réservé au natif : « Not on wasm: the goal surface a part's `register_goals` hands the game does not cross; entity parts are a native mod's » (`parts/entities.rs:205-213`). Le port est natif. | 5 : api_impl, registries, colony_modules, settings_factories, compat_mods |
| R-11 | **des événements qui portent l'objet vivant** (`IBuilding`, `IColony`, `ICitizenData`) (H7). Voulu : un payload qui donne `building.getBuildingLevel()`, `getModules()`, `colony.getName()` à l'auditeur | Le payload (`ColonieEvent { colony, building: [i32; 3] }`) et l'auditeur sont **du port** (`events::payload`, `crate::building`) ; le moteur ne peut pas transporter un `IBuilding` qu'il ne connaît pas, exactement comme R-2. Porter la valeur ou la position est un choix du bus du port (n° 8), pas une API Horizon. | 2 : events, building_events_api |

Et trois tas plus larges, déjà écrits par l'agrégat et que je confirme : **dette interne du port**
(`WorldFacts` fermé, `Machine<S, F>` monomorphe, `Refusal` à 20 variantes, les six copies d'un
lecteur d'entier NBT, `src/lib.rs` qui n'enregistre pas les hooks écrits), **contenu à écrire**
(33 `damage_type`, 36 `entity_type`, 18 tables de butin — à livrer en fichiers, voir D21 —,
135 `crafterrecipes/`), **décision d'orchestrateur** (où vit la colonie, qui écrit les 5 clés d'un
block entity de colonie).

---

## 5. Ce que je n'ai pas pu vérifier

1. **Le format de contenu** (n° 16, 18, 22) n'est pas dans la release SDK : `.horizon/sdk/api/crates/`
   ne porte que `horizon-core`, `horizon-mod-api`, `horizon-mod-api-macros`, `horizon-mod-runtime`,
   `horizon-mod-vocab`. Les lignes citées (`content.rs:728`, `:1357`, `:358-371`, `:767-830`)
   viennent du clone du jeu (`horizon-se/crates/horizon-mod-package/`), pas de l'API. Une PR amont
   doit les re-mesurer.
2. **L'horloge murale** : quatre modules la demandent, un la refuse explicitement (`game_events:111`
   : « aucune n'est souhaitable », une date de machine casse un tick rejoué). Le ticket tranche :
   soit la primitive, soit un réglage serveur `holiday_mode`. Je ne tranche pas à la place du port.
3. **Le registre vivant (R1 de l'agrégat, 10 modules)** : il est maintenant **classé** — réfuté en
   D24, preuve à l'appui (`registry_entry`/`registry_entries` sont `wasm: true`). La passe
   précédente l'avait laissé hors classement ; c'était le trou le plus gros, il est fermé.
4. **Les comptes `n`** sont des **dossiers**, jamais des sections (`§0`), et le script du §6 les
   recalcule depuis la colonne « modules ». Un module qui cite la même demande dans deux sections
   compte une fois ; un module qui cite deux demandes différentes compte dans les deux.
5. Les 90 `RAPPORT.md` n'ajoutent **aucune famille nouvelle** : ils corroborent les 48
   (`combat_threat` sur les destinataires, `workorders_view` et `graves` sur la liste et le tampon,
   `entity_other` sur `leftOwner`, `network` sur le codec compound↔texte, `misc_behaviour` et
   `compat_journeymap` sur le rendu monde). Le seul ajout net est le n° 26 (`leftOwner`).

---

## 6. Reproduire

```sh
# périmètre
find src -name MANQUANT.md | wc -l          # 158
find src -name RAPPORT.md  | wc -l           # 90
cat $(find src -name MANQUANT.md -o -name RAPPORT.md) | wc -l   # 43 344

# n = dossiers, recalculé depuis la colonne « modules » du §2
python3 - <<'PY'
import re
rows = [l for l in open('src/_audit/DEMANDES_API.md')
        if re.match(r'^\| \d+ \|', l)]
for row in rows:
    cells = [c.strip() for c in row.strip().strip('|').split('|')]
    mods, n = cells[-2], int(cells[-1])
    seen, last = [], None
    for tok in re.findall(r'[a-z_0-9]+:\d+|:\d+', mods):
        mod = tok.split(':')[0] or last
        last = mod
        if mod not in seen:
            seen.append(mod)
    print(f"n°{cells[0]:>3}  n={n:>2}  dossiers={len(seen):>2}  {'OK' if n == len(seen) else 'ECART ' + ','.join(seen)}")
PY

# chaque `module:ligne` tombe sur un titre de section
python3 - <<'PY'
import re, os
bad, total = [], 0
for l in open('src/_audit/DEMANDES_API.md'):
    if not l.startswith('| '):
        continue
    for cell in l.strip().strip('|').split('|'):
        last = None
        for mod, num in re.findall(r'`([a-z_0-9]*):(\d+)`', cell):
            mod, num = mod or last, int(num)
            last = mod
            if not mod:
                continue
            total += 1
            ok = False
            for f in (f'src/{mod}/MANQUANT.md', f'src/{mod}/RAPPORT.md'):
                if os.path.exists(f):
                    ls = open(f, errors='replace').read().splitlines()
                    if num <= len(ls) and ls[num-1].startswith('#'):
                        ok = True
                        break
            if not ok:
                bad.append((mod, num))
print(total, 'citations,', len(bad), 'suspectes', bad)
PY

# une vérification de surface, sur le SDK épinglé
python3 - <<'PY'
import json
s = json.load(open('.horizon/sdk/surface.json'))
for kind in ('hooks', 'handles', 'types', 'traits'):
    for e in s[kind]:
        if 'spawn_mob' in e['id'] or 'registry_entry' in e['id']:
            print(e['id'], '|', e.get('signature', ''))
PY
```

---

## 7. Commits

Le diff de la branche contre la base `8faac05` ne touche **que** `src/_audit/**` : trois commits,
le premier qui porte la liste, les suivants qui la corrigent (recompte des `n` par dossier, retrait
des familles réfutables, passage 48 → 63 qui somme, citations de sections vérifiées). Le
`AGENTS.md` du worktree, entré par accident dans un commit intermédiaire, a été **remis à sa
version de base** : il ne fait plus partie du diff.

Ce ticket ne livre pas de code Rust : la porte n'a donc aucun test `audit_api` à lancer et rend
VERT sur `true` (`.bureau/gate.log`). Le diff se contrôle à la main, et les deux scripts du §6 le
font : 27 entrées dont le `n` égale le nombre de dossiers, et 138 citations `module:ligne` qui
tombent toutes sur une section `## `.

---

## 8. Corrections de cette passe

La relecture a porté sur neuf points ; voici ce que chacun a changé, et pourquoi.

1. **`n` comptait des sections.** Recomputé par **dossier** pour les 27 entrées (`§0`, §6), et les
   paliers suivent : le palier 1 passe de 10 à **6** entrées, et la phrase « 10 débloquent ≥ 7 »
   devient « 6 ». Entrées descendues au palier 2 : surface de modèle client (11 → 5), job de
   chemin (7 → 5), aspect d'une entité (7 → 6), horloge murale (5, elle était au palier 1) ; la
   table de langue passe de 12 à 11 et reste au palier 1.
2. **« Aucun `PathingOptions` n'est exposé » était faux.** Retiré et remplacé par D22 :
   `mob_set_pathfinding_malus` (`host/mobs.rs:391`) règle le prix par `PathType`, et les trois
   permissions ont leurs écrivains. Le profil en dix champs est un objet du port. Le résidu « coût
   par appel » est reporté sur n° 11.
3. **Horloge murale au palier 1.** Elle est à 4 modules (un cinquième la refuse), donc palier 2.
4. **Les totaux ne bouclaient pas.** Le §1 publie maintenant le passage complet : 48 familles
   (27 ouvertes + 10 retirées + 11 reclassées) + 11 déjà réfutées + 4 hors agrégat = **63** =
   28 ouvertes + 24 retirées + 11 reclassées. Plus de « 29 + 19 + 7 ».
5. **Le registre vivant (10 modules) était hors classement.** Il est **réfuté** (D24) : chercher par
   id, lister et distinguer un inconnu se font avec `registry_entry`/`registry_entries`, `wasm: true`
   sur le build épinglé.
6. **`state_for_placement` demandé alors que le hook existe.** L'entrée n° 14 cite le hook
   (`hooks/state_for_placement.rs:35`), dit ce qu'il ne fait pas (les blocs qui ne sont pas du mod,
   et pas d'`updateShape`) et propose une signature bornée à ce résidu.
7. **Huit demandes sans signature.** Les n° 16, 18, 21, 23, 24, 25, 26 portent maintenant un nom
   exact, une signature proposée et leurs modules, sans renvoi à un brouillon externe ; la
   huitième (H7, « des événements qui portent l'objet vivant ») est reclassée en R-11, avec ce
   qu'elle voulait, parce que l'objet est celui du port et non du moteur.
8. **Le n° 28 restait « à confirmer »** (devenu n° 25). Tranché : `horizon_core::nbt::write_named`/`read_named`
   existent mais ne sont pas ré-exportés → **partiel**, c'est un ré-export (n° 25).
9. **`AGENTS.md` hors périmètre.** Remis à la version de base ; le diff de la branche ne porte plus
   que `src/_audit/**`.
